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

use geomeshy_project::{config_dir, discover, knobs, nonce_hex, read_json, sample, scoped, set_knobs, sha256_hex, Actor, NewRequest, Operation, Store, PROTOCOL};
use geomeshy_materials::Material;
use serde_json::{json, Value};

mod clients;
mod demo;
mod config;
#[cfg(feature = "http")]
pub mod http;
mod workers;

use config::Config;
use workers::{Trials, Workers};

/// How often a waiting reader looks at the journal. One `stat`, no file watcher.
const TICK: Duration = Duration::from_millis(80);
const MOST_VARIANTS: u64 = 12;
const LONGEST_WAIT: Duration = Duration::from_secs(25);

/// An error the interface can react to.
#[derive(Debug, Clone, PartialEq)]
pub struct Fault {
    /// `permission`, `not_found`, `engine_missing`, `busy` `superseded` or `error`.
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
    trials: Trials,
    /// Geometry of the last trial of each project, until the interface fetches it.
    tried: Mutex<HashMap<String, (String, Vec<u8>)>>,
}

fn text<'a>(p: &'a Value, k: &str) -> Answer<&'a str> {
    p[k].as_str().ok_or_else(|| Fault::from(format!("missing \"{k}\"")))
}

/// An AppImage runs from a folder that disappears when it closes, but the configuration of an
/// agent names the engine by path. So the engine is copied to the user's folder once.
fn lasting(engine: PathBuf, config: Option<PathBuf>) -> PathBuf {
    let inside = std::env::var_os("APPDIR").is_some_and(|d| !d.is_empty() && engine.starts_with(d));
    let (true, Some(dir)) = (inside, config) else { return engine };
    let copy = dir.join("bin").join("geomeshy");
    let place = || -> std::io::Result<()> {
        let new = std::fs::read(&engine)?;
        if std::fs::read(&copy).is_ok_and(|old| old == new) {
            return Ok(());
        }
        std::fs::create_dir_all(dir.join("bin"))?;
        // Renamed into place: an agent may be running the old one.
        let part = dir.join("bin").join(format!("geomeshy.{}", std::process::id()));
        std::fs::copy(&engine, &part)?;
        std::fs::rename(&part, &copy)
    };
    if place().is_ok() { copy } else { engine }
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
        let engine = engine.map(|e| lasting(e, config.clone().or_else(config_dir)));
        Service {
            engine,
            config: Config::load(config.or_else(config_dir)),
            open: Mutex::new(HashMap::new()),
            workers: Workers::default(),
            trials: Trials::default(),
            tried: Mutex::new(HashMap::new()),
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
            "model.files" => {
                let names: Vec<String> = p["names"].as_array().into_iter().flatten().filter_map(|n| Some(n.as_str()?.to_string())).take(500).collect();
                Ok(geomeshy_project::beside(&self.store(p)?, text(p, "model")?, &names))
            }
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
            "version.character" => {
                let s = self.store(p)?;
                let v = s.version(text(p, "version")?)?;
                let source = source(&s, &v)?;
                Ok(json!({"measures": geomeshy_project::measures(&source).iter().map(|k| k.json()).collect::<Vec<_>>(), "reference": geomeshy_project::reference(&source)}))
            }
            "reference.save" => self.save_reference(p),
            "picture.save" => self.save_picture(p),
            "version.duplicate" => Ok(self.store(p)?.duplicate(text(p, "version")?, p["name"].as_str(), &me())?),
            "version.continue" => Ok(self.store(p)?.continue_from(text(p, "version")?, &me())?),
            "asset.lock" => {
                let parts = p["parts"].as_array().ok_or("missing \"parts\"")?.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                Ok(self.store(p)?.lock_parts(text(p, "asset")?, parts)?)
            }
            "materials.list" => materials(p, &self.saved()),
            "materials.get" => geomeshy_materials::find(text(p, "id")?).map(|m| about(m, &self.saved())).ok_or_else(|| Fault::new("not_found", "no such material")),
            "materials.save" => {
                let m = geomeshy_materials::custom(text(p, "id")?)?;
                self.config.save_material(m.key(), p["save"] == json!(true))?;
                Ok(about(m, &self.saved()))
            }
            "version.try" => self.try_values(p),
            "version.try_stop" => {
                self.trials.stop(&format!("{}/try", text(p, "project")?));
                self.tried.lock().unwrap_or_else(|e| e.into_inner()).remove(text(p, "project")?);
                Ok(json!(true))
            }
            "version.influence" => self.influence(p),
            "version.adjust" => self.adjust(p),
            "version.quality" => {
                let s = self.store(p)?;
                let v = s.version(text(p, "version")?)?;
                self.tool(&s, &["quality", "--version", v["id"].as_str().unwrap_or_default()])
            }
            "version.export" => self.export(p),
            "request.create" => self.ask(p),
            "request.withdraw" => {
                self.store(p)?.withdraw_request(text(p, "request")?)?;
                Ok(json!(true))
            }
            "request.direct" => {
                self.store(p)?.direct_request(text(p, "request")?, p["to"].as_str())?;
                Ok(json!(true))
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
            "clients.write" | "clients.remove" => {
                let s = self.store(p)?;
                let engine = self.engine.as_deref().ok_or_else(|| Fault::new("engine_missing", "the geomeshy program was not found"))?;
                let build = (method == "clients.write").then_some(p["build"] == json!(true));
                Ok(clients::write(text(p, "client")?, engine, s.root(), build)?)
            }
            "clients.test" => {
                let engine = self.engine.as_deref().ok_or_else(|| Fault::new("engine_missing", "the geomeshy program was not found"))?;
                Ok(clients::test(engine, self.store(p)?.root())?)
            }
            "demo.folder" => Ok(json!(demo::folder()?.display().to_string())),
            "demo.create" => Ok(json!(demo::create()?.display().to_string())),
            _ => Err(Fault::new("not_found", format!("unknown method {method}"))),
        }
    }

    fn saved(&self) -> Vec<&'static Material> {
        self.config.library().map(|f| geomeshy_materials::saved(&f)).unwrap_or_default()
    }

    /// Bytes of an `object`, an operation `preview`, or a `file` of a model from another program.
    pub fn blob(&self, project: &str, kind: &str, id: &str) -> Answer<Vec<u8>> {
        let s = self.store(&json!({"project": project}))?;
        match kind {
            "object" => Ok(s.object(id)?),
            "preview" => Ok(s.preview(id)?),
            "material" => material_picture(id),
            "reference" => {
                let (version, image) = id.split_once('/').ok_or("reference: give a version and a picture")?;
                let v = s.version(version)?;
                // Only what the model itself names.
                let named = geomeshy_project::reference(&source(&s, &v)?).unwrap_or_default();
                if !geomeshy_project::pictures(&named).contains(&image) {
                    return Err(Fault::new("not_found", "REFERENCE does not name this picture"));
                }
                let bytes = std::fs::read(beside(&s, &v, image)?).map_err(|e| Fault::new("not_found", format!("{image}: {e}")))?;
                picture_kind(&bytes).ok_or("the reference is not a PNG or a JPEG")?;
                Ok(bytes)
            }
            // Handed over, not copied: it can be large and is asked for once.
            "try" => match self.tried.lock().unwrap_or_else(|e| e.into_inner()).remove(project) {
                Some((sha, glb)) if sha == id => Ok(glb),
                _ => Err(Fault::new("superseded", "a newer preview replaced this one")),
            },
            "file" => Ok(geomeshy_project::outside_file(&s, id)?),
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

    /// Geometry of a version with other values. Nothing is recorded and no file changes.
    fn try_values(&self, p: &Value) -> Answer<Value> {
        let s = self.store(p)?;
        let engine = self.builder(&s)?;
        let (project, version) = (text(p, "project")?, s.version(text(p, "version")?)?);
        let values = checked_values(&s, &version, p)?.to_string();
        let textures = p.get("textures").map(Value::to_string);
        let mut args = vec!["try", "--version", version["id"].as_str().unwrap_or_default(), "--values", &values];
        if p["body"] == json!(true) {
            args.push("--body");
        }
        args.extend(textures.iter().flat_map(|t| ["--textures", t.as_str()]));
        let done = self.trials.run(&format!("{project}/try"), &engine, &s, &args, |out| {
            let glb = std::fs::read(out.join("model.glb")).map_err(|e| e.to_string())?;
            Ok((glb, read_json(&out.join("info.json"))?))
        })?;
        let Some((glb, mut info)) = done else { return Err(Fault::new("superseded", "newer values replaced these")) };
        let sha = sha256_hex(&glb);
        info["glb"] = json!(sha);
        self.tried.lock().unwrap_or_else(|e| e.into_inner()).insert(project.into(), (sha, glb));
        Ok(info)
    }

    /// Work that reads a stored version and runs no script of the project.
    fn tool(&self, s: &Store, args: &[&str]) -> Answer<Value> {
        let engine = self.engine.clone().ok_or_else(|| Fault::new("engine_missing", "the geomeshy program was not found"))?;
        let done = self.trials.run(&nonce_hex(6), &engine, s, args, |out| read_json(&out.join("info.json")))?;
        done.ok_or_else(|| "cancelled".into())
    }

    fn export(&self, p: &Value) -> Answer<Value> {
        let s = self.store(p)?;
        let (version, profile) = (s.version(text(p, "version")?)?, text(p, "profile")?);
        // These two are made from the mesh, so the script runs again.
        if matches!(profile, "obj" | "stl") {
            self.builder(&s)?;
        }
        let mut args = vec!["export", "--version", version["id"].as_str().unwrap_or_default(), "--profile", profile];
        if let Some(folder) = p["folder"].as_str().map(str::trim).filter(|f| !f.is_empty()) {
            scoped(s.root(), folder)?;
            if folder.starts_with('-') {
                return Err("folder: cannot start with -".into());
            }
            args.extend(["--to", folder]);
        }
        for (k, flag) in [("overwrite", "--overwrite"), ("force", "--force")] {
            if p[k] == json!(true) {
                args.push(flag);
            }
        }
        self.tool(&s, &args)
    }

    /// Which parts each value of a version changes.
    fn influence(&self, p: &Value) -> Answer<Value> {
        let s = self.store(p)?;
        let engine = self.builder(&s)?;
        let version = s.version(text(p, "version")?)?;
        let args = ["try", "--version", version["id"].as_str().unwrap_or_default()];
        // A model without a single working value writes nothing.
        let done = self.trials.run(&format!("{}/influence", text(p, "project")?), &engine, &s, &args, |out| Ok(read_json(&out.join("info.json")).unwrap_or(json!({}))))?;
        done.ok_or_else(|| Fault::new("superseded", "another version is being measured"))
    }

    /// Build the current version with other values. The model file gets them when the build
    /// succeeds and respects the locked parts.
    fn adjust(&self, p: &Value) -> Answer<Value> {
        let s = self.store(p)?;
        let engine = self.builder(&s)?;
        let v = s.version(text(p, "version")?)?;
        let asset = s.asset(v["asset"].as_str().unwrap_or_default())?;
        let model = asset["model"].as_str().unwrap_or_default();
        let values = checked_values(&s, &v, p)?;
        if asset["current"] != v["id"] {
            return Err(Fault::new("stale", "this is not the current version; continue from it first"));
        }
        if !s.untouched(&v)? {
            return Err(Fault::new("stale", "the model file has changes that were not built; build it first"));
        }
        if s.busy(&asset["model"]) {
            return Err(Fault::new("busy", "this model is already being built"));
        }
        let op = Operation::queue(&s, &me(), "adjust", Some(model))?;
        let mut plan = json!({"from": v["id"], "number": v["number"], "values": values});
        if let Some(t) = p.get("textures") {
            plan["textures"] = t.clone();
        }
        if let Some(r) = p.get("reference") {
            plan["reference"] = r.clone();
        }
        op.annotate("variant", plan);
        let id = op.id().to_string();
        self.workers.start(engine, s.root().join(model), op)?;
        Ok(json!({"operation": id}))
    }

    /// Put a picture next to the model file. Nothing is replaced; the same picture is not copied twice.
    fn save_reference(&self, p: &Value) -> Answer<Value> {
        let s = self.store(p)?;
        let v = s.version(text(p, "version")?)?;
        let bytes = unbase64(text(p, "picture")?).ok_or("picture: not base64")?;
        let kind = picture_kind(&bytes).ok_or("choose a PNG or a JPEG picture")?;
        let asset = s.asset(v["asset"].as_str().unwrap_or_default())?;
        let stem = Path::new(asset["model"].as_str().unwrap_or_default()).file_stem().unwrap_or_default().to_string_lossy().into_owned();
        for n in 1..1000 {
            let name = if n == 1 { format!("{stem}_reference.{kind}") } else { format!("{stem}_reference_{n}.{kind}") };
            let path = beside(&s, &v, &name)?;
            match std::fs::read(&path) {
                Ok(old) if old == bytes => return Ok(json!(name)),
                Ok(_) => {}
                Err(_) => {
                    geomeshy_project::write_atomic(&path, &bytes)?;
                    return Ok(json!(name));
                }
            }
        }
        Err("too many reference pictures next to this model".into())
    }

    /// Save what is on screen, in the folder of the exports.
    fn save_picture(&self, p: &Value) -> Answer<Value> {
        let s = self.store(p)?;
        let v = s.version(text(p, "version")?)?;
        let bytes = unbase64(text(p, "picture")?).filter(|b| picture_kind(b) == Some("png")).ok_or("picture: not a PNG")?;
        let asset = s.asset(v["asset"].as_str().unwrap_or_default())?;
        let stem = Path::new(asset["model"].as_str().unwrap_or_default()).file_stem().unwrap_or_default().to_string_lossy().into_owned();
        for n in 1..10_000 {
            let rel = format!("exports/{stem}/{stem}_v{}_{n}.png", v["number"]);
            let path = scoped(s.root(), &rel)?;
            if !path.exists() {
                std::fs::create_dir_all(path.parent().unwrap_or(s.root())).map_err(|e| e.to_string())?;
                geomeshy_project::write_atomic(&path, &bytes)?;
                return Ok(json!(rel));
            }
        }
        Err("too many pictures of this version".into())
    }

    fn ask(&self, p: &Value) -> Answer<Value> {
        let s = self.store(p)?;
        let point = &p["point"];
        let place = |k: &str| -> Answer<Vec<f64>> {
            let v: Vec<f64> = point[k].as_array().into_iter().flatten().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect();
            if v.len() == 3 { Ok(v) } else { Err("point: three numbers".into()) }
        };
        let point = match point.is_null() {
            true => None,
            false => Some(json!({"part": point["part"].as_str().map(|s| s.chars().take(400).collect::<String>()), "position": place("position")?, "normal": place("normal")?})),
        };
        let picture = p["picture"].as_str().map(|b| unbase64(b).filter(|b| b.starts_with(b"\x89PNG\r\n")).ok_or("picture: not a PNG")).transpose()?;
        let reference = match p["reference"].as_str() {
            Some(b) => {
                let bytes = unbase64(b).ok_or("reference: not base64")?;
                let kind = picture_kind(&bytes).ok_or("choose a PNG or a JPEG picture")?;
                Some((bytes, kind))
            }
            None => None,
        };
        let parts = p["parts"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
        Ok(s.ask(NewRequest { text: text(p, "text")?.into(), version: p["version"].as_str().map(String::from), file: p["file"].as_str().map(String::from), parts, point, picture, reference, to: p["to"].as_str().map(String::from) })?)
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
        if s.busy(&json!(rel)) {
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

/// `values` of a request, checked against the source before any process starts.
fn about(m: &Material, saved: &[&'static Material]) -> Value {
    let mut v = m.json();
    v["saved"] = json!(saved.iter().any(|s| s.key() == m.key()));
    v
}

/// A page of the library. What the user saved comes first; `Mine` is only that.
fn materials(p: &Value, saved: &[&'static Material]) -> Answer<Value> {
    use geomeshy_materials as lib;
    let get = |k: &str| p[k].as_str().filter(|v| !v.is_empty());
    let query: String = get("query").unwrap_or("").chars().take(200).collect();
    let (category, finish) = (get("category"), get("finish"));
    let mine = category == Some("Mine");
    let mut found = lib::search_in(saved.iter().copied(), &query, category.filter(|_| !mine), finish.filter(|_| !mine));
    if !mine {
        found.extend(lib::search(&query, category, finish));
    }
    let (from, count) = (p["offset"].as_u64().unwrap_or(0) as usize, p["limit"].as_u64().unwrap_or(60).clamp(1, 200) as usize);
    Ok(json!({"total": found.len(), "library": lib::all().len(), "categories": lib::categories(), "finishes": lib::finishes(),
        "items": found.iter().skip(from).take(count).map(|m| about(m, saved)).collect::<Vec<_>>()}))
}

/// `red-brick` is its thumbnail, `red-brick/normal` one of its maps, small.
fn material_picture(id: &str) -> Answer<Vec<u8>> {
    let (name, map) = id.split_once('/').map_or((id, None), |(a, b)| (a, Some(b)));
    let m = geomeshy_materials::find(name).ok_or_else(|| Fault::new("not_found", "no such material"))?;
    let Some(map) = map else { return Ok(m.thumbnail(144)) };
    let maps = m.maps(256);
    match map {
        "base_color" => Some(maps.base_color),
        "normal" => Some(maps.normal),
        "orm" => Some(maps.orm),
        "emission" => maps.emission,
        _ => None,
    }
    .ok_or_else(|| Fault::new("not_found", "no such map"))
}

/// The numbers and materials of a request, if the model can take them.
fn checked_values(s: &Store, v: &Value, p: &Value) -> Answer<Value> {
    let given = p["values"].as_object();
    let map = given.cloned().or_else(|| p.get("textures").or(p.get("reference")).map(|_| Default::default())).ok_or("missing \"values\"")?;
    let list: Vec<(String, f64)> = map.iter().map(|(k, x)| Some((k.clone(), x.as_f64()?))).collect::<Option<_>>().ok_or("values: numbers only")?;
    let source = set_knobs(&String::from_utf8_lossy(&s.object(v["source"].as_str().unwrap_or_default())?), &list)?;
    if let Some(t) = p.get("textures") {
        if s.asset(v["asset"].as_str().unwrap_or_default())?["model"].as_str().is_some_and(|m| m.ends_with(".geo")) {
            return Err(Fault::new("no_textures", "a .geo file cannot hold materials; use a .rhai model"));
        }
        geomeshy_materials::uses(t)?;
        geomeshy_project::set_textures(&source, t)?;
    }
    if let Some(r) = p.get("reference") {
        geomeshy_project::set_reference(&source, r)?;
        let image = r["image"].as_str().unwrap_or_default();
        if !beside(s, v, image)?.is_file() {
            return Err(Fault::new("not_found", format!("{image}: there is no such picture next to the model")));
        }
    }
    Ok(json!(map))
}

fn unbase64(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let (mut bits, mut n) = (0u32, 0);
    for b in s.trim_end_matches('=').bytes() {
        let x = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        (bits, n) = (bits << 6 | u32::from(x), n + 6);
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
        }
    }
    Some(out)
}

fn source(s: &Store, v: &Value) -> Result<String, String> {
    Ok(String::from_utf8_lossy(&s.object(v["source"].as_str().unwrap_or_default())?).into_owned())
}
fn source_knobs(s: &Store, v: &Value) -> Result<Vec<geomeshy_project::Knob>, String> {
    Ok(knobs(&source(s, v)?))
}

fn picture_kind(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG\r\n") { Some("png") } else { b.starts_with(&[0xFF, 0xD8, 0xFF]).then_some("jpg") }
}

/// A file named by a model, from the folder of the model. `..` is fine while it stays in the project.
fn beside(s: &Store, v: &Value, name: &str) -> Result<PathBuf, String> {
    let model = s.asset(v["asset"].as_str().unwrap_or_default())?["model"].as_str().unwrap_or_default().to_string();
    let mut at: Vec<&str> = Vec::new();
    for part in model.rsplit_once('/').map_or("", |m| m.0).split('/').chain(name.split(['/', '\\'])).filter(|p| !p.is_empty() && *p != ".") {
        if part == ".." {
            at.pop().ok_or_else(|| format!("{name}: outside of the project"))?;
        } else {
            at.push(part);
        }
    }
    scoped(s.root(), &at.join("/"))
}

/// Resident memory of this process. Only Linux reports it without extra dependencies.
fn resident_memory() -> Option<u64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    let kb = s.lines().find_map(|l| l.strip_prefix("VmRSS:"))?.trim().trim_end_matches(" kB").trim().parse::<u64>().ok()?;
    Some(kb * 1024)
}

#[cfg(test)]
mod tests;
