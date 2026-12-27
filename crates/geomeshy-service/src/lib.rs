//! Local service behind GeoMeshy Studio.
//!
//! One function, [`Service::call`], answers every request of the interface; [`Service::blob`]
//! returns geometry and images. The desktop application calls them in process. The optional
//! `http` feature serves the same two functions on the loopback interface.
//!
//! The service never loads the engine: builds run in a separate `geomeshy` process, so a
//! model that crashes or never ends cannot take the Studio with it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use geomeshy_project::{discover, knobs, nonce_hex, sample, scoped, Actor, Operation, Store, PROTOCOL};
use serde_json::{json, Value};

mod clients;
mod config;
#[cfg(feature = "http")]
pub mod http;
mod workers;

use config::Config;
use workers::Workers;

/// How often a waiting reader looks at the journal. One `stat`, no file watcher.
const TICK: Duration = Duration::from_millis(80);
const MOST_VARIANTS: u64 = 12;
const LONGEST_WAIT: Duration = Duration::from_secs(25);

/// An error the interface can react to.
#[derive(Debug, Clone, PartialEq)]
pub struct Fault {
    /// `permission`, `not_found`, `engine_missing`, `busy` or `error`.
    pub code: &'static str,
    pub message: String,
}

impl Fault {
    fn new(code: &'static str, message: impl Into<String>) -> Fault {
        Fault { code, message: message.into() }
    }
    pub fn json(&self) -> Value {
        json!({"code": self.code, "message": self.message})
    }
}
impl From<String> for Fault {
    fn from(m: String) -> Fault {
        Fault::new("error", m)
    }
}
impl From<&str> for Fault {
    fn from(m: &str) -> Fault {
        Fault::new("error", m)
    }
}
type Answer<T> = Result<T, Fault>;

pub struct Service {
    engine: Option<PathBuf>,
    config: Config,
    open: Mutex<HashMap<String, Store>>,
    workers: Workers,
}

fn text<'a>(p: &'a Value, k: &str) -> Answer<&'a str> {
    p[k].as_str().ok_or_else(|| Fault::from(format!("missing \"{k}\"")))
}

/// The `geomeshy` program: `GEOMESHY_ENGINE`, next to this program, or on `PATH`.
pub fn find_engine() -> Option<PathBuf> {
    let name = if cfg!(windows) { "geomeshy.exe" } else { "geomeshy" };
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join(name)));
    std::env::var_os("GEOMESHY_ENGINE")
        .map(PathBuf::from)
        .into_iter()
        .chain(beside)
        .chain(std::env::var_os("PATH").iter().flat_map(std::env::split_paths).map(|d| d.join(name)))
        .find(|p| p.is_file())
}

impl Service {
    /// `config` is the folder for recent projects and permissions; `None` uses the user's.
    pub fn new(engine: Option<PathBuf>, config: Option<PathBuf>) -> Service {
        Service {
            engine,
            config: Config::load(config.or_else(config::default_dir)),
            open: Mutex::new(HashMap::new()),
            workers: Workers::default(),
        }
    }

    fn store(&self, p: &Value) -> Answer<Store> {
        let id = text(p, "project")?;
        let open = self.open.lock().unwrap_or_else(|e| e.into_inner());
        open.get(id).cloned().ok_or_else(|| Fault::new("not_found", "this project is not open"))
    }

    /// Answer one request.
    pub fn call(&self, method: &str, p: &Value) -> Answer<Value> {
        match method {
            "app.info" => Ok(json!({"version": env!("CARGO_PKG_VERSION"), "protocol": PROTOCOL,
                "engine": self.engine.as_ref().map(|e| e.display().to_string())})),
            "projects.recent" => Ok(self.config.recent()),
            "projects.forget" => {
                self.config.forget(text(p, "root")?)?;
                Ok(self.config.recent())
            }
            "project.open" => self.open_project(text(p, "root")?, p["create"] == json!(true)),
            "project.state" => {
                let s = self.store(p)?;
                let mut state = s.state()?;
                state["permissions"] = self.config.permissions(s.root());
                state["cancellable"] = json!(self.workers.active());
                Ok(state)
            }
            "project.models" => Ok(json!(discover(&self.store(p)?))),
            "project.permit" => {
                let s = self.store(p)?;
                self.config.permit(s.root(), text(p, "permission")?, p["allow"] == json!(true))?;
                Ok(self.config.permissions(s.root()))
            }
            "project.usage" => Ok(json!({"store": self.store(p)?.disk_usage(), "service": resident_memory()})),
            "storage.list" => Ok(self.store(p)?.storage()),
            "storage.trash" => {
                let only_old = match text(p, "what")? {
                    "old" => true,
                    "all" => false,
                    _ => return Err("\"what\" is \"old\" or \"all\"".into()),
                };
                self.store(p)?.trash(text(p, "asset")?, only_old)?;
                Ok(json!(true))
            }
            "storage.restore" => {
                self.store(p)?.restore(text(p, "asset")?)?;
                Ok(json!(true))
            }
            "storage.empty_trash" => Ok(json!(self.store(p)?.empty_trash()?)),
            "storage.clear_previews" => Ok(json!(self.store(p)?.clear_previews()?)),
            "events.wait" => self.wait(p),
            "asset.versions" => Ok(json!(self.store(p)?.versions(text(p, "asset")?))),
            "asset.update" => Ok(self.store(p)?.update_asset(text(p, "asset")?, p["name"].as_str(), p["category"].as_str())?),
            "version.report" => {
                let s = self.store(p)?;
                Ok(s.report(&s.version(text(p, "version")?)?)?)
            }
            "version.knobs" => {
                let s = self.store(p)?;
                Ok(json!(source_knobs(&s, &s.version(text(p, "version")?)?)?.iter().map(|k| k.json()).collect::<Vec<_>>()))
            }
            "version.duplicate" => Ok(self.store(p)?.duplicate(text(p, "version")?, p["name"].as_str(), &me())?),
            "version.continue" => Ok(self.store(p)?.continue_from(text(p, "version")?, &me())?),
            "asset.lock" => {
                let parts = p["parts"].as_array().ok_or("missing \"parts\"")?.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                Ok(self.store(p)?.lock_parts(text(p, "asset")?, parts)?)
            }
            "variants.create" => self.variants(p),
            "model.build" => self.build(p),
            "operation.cancel" => {
                if self.workers.cancel(text(p, "operation")?) {
                    Ok(json!(true))
                } else {
                    Err("only work started from the Studio can be cancelled here".into())
                }
            }
            "clients.setup" => {
                let engine = self.engine.as_deref().unwrap_or(Path::new("geomeshy"));
                Ok(clients::setup(engine, self.store(p)?.root(), p["build"] != json!(false)))
            }
            _ => Err(Fault::new("not_found", format!("unknown method {method}"))),
        }
    }

    /// Bytes of an `object`, an operation `preview`, or a GLB `file` of the project.
    pub fn blob(&self, project: &str, kind: &str, id: &str) -> Answer<Vec<u8>> {
        let s = self.store(&json!({"project": project}))?;
        match kind {
            "object" => Ok(s.object(id)?),
            "preview" => Ok(s.preview(id)?),
            "file" if id.to_ascii_lowercase().ends_with(".glb") => {
                let p = scoped(s.root(), id)?;
                std::fs::read(&p).map_err(|e| Fault::from(format!("{id}: {e}")))
            }
            _ => Err(Fault::new("not_found", "unknown content")),
        }
    }

    fn open_project(&self, root: &str, create: bool) -> Answer<Value> {
        let path = std::fs::canonicalize(root.trim()).map_err(|_| Fault::new("not_found", format!("folder not found: {root}")))?;
        if !path.is_dir() {
            return Err("choose a folder".into());
        }
        if !Store::exists(&path) && !create {
            return Ok(json!({"needs_init": true, "root": path.display().to_string()}));
        }
        let s = Store::init(&path, None)?;
        s.recover()?;
        s.rotate_journal()?;
        let project = s.project()?;
        s.emit("project.opened", json!({}), json!({}))?;
        self.config.remember(s.root(), project["name"].as_str().unwrap_or_default())?;
        let id = project["id"].as_str().ok_or("damaged project.json")?.to_string();
        self.open.lock().unwrap_or_else(|e| e.into_inner()).insert(id, s);
        Ok(json!({"needs_init": false, "project": project, "root": path.display().to_string()}))
    }

    /// Long poll: returns as soon as there is something after `cursor`.
    fn wait(&self, p: &Value) -> Answer<Value> {
        let (s, cursor) = (self.store(p)?, text(p, "cursor")?);
        let limit = Duration::from_millis(p["timeout_ms"].as_u64().unwrap_or(0)).min(LONGEST_WAIT);
        let start = Instant::now();
        loop {
            let r = s.events_after(cursor)?;
            if r["reset"] == json!(true) || r["events"].as_array().is_some_and(|e| !e.is_empty()) || start.elapsed() >= limit {
                return Ok(r);
            }
            std::thread::sleep(TICK);
        }
    }

    /// Building runs the script, so the user decides once for each project.
    fn builder(&self, s: &Store) -> Answer<PathBuf> {
        if self.config.permissions(s.root())["build"] != json!(true) {
            return Err(Fault::new("permission", "building runs the model script; allow it for this project first"));
        }
        self.engine.clone().ok_or_else(|| Fault::new("engine_missing", "the geomeshy program was not found"))
    }

    /// Queue builds of one version with other values, spread over the given limits.
    fn variants(&self, p: &Value) -> Answer<Value> {
        let s = self.store(p)?;
        let engine = self.builder(&s)?;
        let v = s.version(text(p, "version")?)?;
        let asset = s.asset(v["asset"].as_str().unwrap_or_default())?;
        let model = asset["model"].as_str().unwrap_or_default();
        let count = p["count"].as_u64().filter(|n| (1..=MOST_VARIANTS).contains(n)).ok_or_else(|| Fault::from(format!("count: 1 to {MOST_VARIANTS}")))?;
        let mut ranges = Vec::new();
        for (name, r) in p["ranges"].as_object().into_iter().flatten() {
            let (Some(lo), Some(hi)) = (r[0].as_f64(), r[1].as_f64()) else { return Err(format!("{name}: give two limits").into()) };
            ranges.push((name.clone(), lo, hi));
        }
        let sets = sample(&source_knobs(&s, &v)?, &ranges, count as usize)?;
        let set = nonce_hex(6);
        let mut started = Vec::new();
        for values in sets {
            let op = Operation::queue(&s, &me(), "variant", Some(model))?;
            let values: serde_json::Map<String, Value> = values.into_iter().map(|(k, x)| (k, json!(x))).collect();
            op.annotate("variant", json!({"from": v["id"], "number": v["number"], "set": set, "values": values}));
            started.push(op.id().to_string());
            self.workers.start(engine.clone(), s.root().join(model), op)?;
        }
        Ok(json!({"set": set, "operations": started}))
    }

    fn build(&self, p: &Value) -> Answer<Value> {
        let s = self.store(p)?;
        let model = text(p, "model")?;
        let engine = self.builder(&s)?;
        let path = scoped(s.root(), model)?;
        if !path.is_file() || !["rhai", "geo"].iter().any(|e| path.extension().is_some_and(|x| x == *e)) {
            return Err(Fault::new("not_found", format!("not a model file: {model}")));
        }
        let rel = s.relative(&path)?;
        if s.operations().iter().any(|o| o["model"] == json!(rel) && o["type"] == json!("build") && matches!(o["state"].as_str(), Some("queued" | "running"))) {
            return Err(Fault::new("busy", "this model is already being built"));
        }
        let op = Operation::queue(&s, &me(), "build", Some(&rel))?;
        let id = op.id().to_string();
        self.workers.start(engine, path, op)?;
        Ok(json!({"operation": id}))
    }
}

fn me() -> Actor {
    Actor::new("GeoMeshy Studio", "studio")
}

fn source_knobs(s: &Store, v: &Value) -> Result<Vec<geomeshy_project::Knob>, String> {
    Ok(knobs(&String::from_utf8_lossy(&s.object(v["source"].as_str().unwrap_or_default())?)))
}

/// Resident memory of this process. Only Linux reports it without extra dependencies.
fn resident_memory() -> Option<u64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    let kb = s.lines().find_map(|l| l.strip_prefix("VmRSS:"))?.trim().trim_end_matches(" kB").trim().parse::<u64>().ok()?;
    Some(kb * 1024)
}

#[cfg(test)]
mod tests;
