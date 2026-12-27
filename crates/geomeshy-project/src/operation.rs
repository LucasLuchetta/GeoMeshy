//! Running work and live agents. Both keep a heartbeat on disk, so a process that dies is
//! noticed by any reader without a daemon.

use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;

use serde_json::{json, Value};

use crate::files::{millis, read_json, rfc3339, write_json};
use crate::store::{new_id, Actor, Store};

const BEAT: Duration = Duration::from_secs(5);
/// Silence after which the owner is considered dead.
const DEAD_MS: u64 = 30_000;

fn active(op: &Value) -> bool {
    matches!(op["state"].as_str(), Some("queued" | "running"))
}

pub(crate) fn live(v: &Value) -> bool {
    millis().saturating_sub(v["beat"].as_u64().unwrap_or(0)) < DEAD_MS
}

pub(crate) fn settle(mut op: Value) -> Value {
    if active(&op) && !live(&op) {
        op["state"] = json!("interrupted");
        op["error"] = json!("the process stopped before finishing");
    }
    op
}

fn guard<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Rewrites a record every few seconds until dropped.
struct Beat {
    stop: Arc<(Mutex<bool>, Condvar)>,
    thread: Option<JoinHandle<()>>,
}

impl Beat {
    fn start(write: impl Fn() + Send + 'static) -> Beat {
        let stop = Arc::new((Mutex::new(false), Condvar::new()));
        let seen = stop.clone();
        let thread = std::thread::Builder::new()
            .name("heartbeat".into())
            .spawn(move || {
                let mut done = guard(&seen.0);
                while !*done {
                    let (d, t) = seen.1.wait_timeout(done, BEAT).unwrap_or_else(|e| e.into_inner());
                    done = d;
                    if !*done && t.timed_out() {
                        write();
                    }
                }
            })
            .ok();
        Beat { stop, thread }
    }
}

impl Drop for Beat {
    fn drop(&mut self) {
        *guard(&self.stop.0) = true;
        self.stop.1.notify_all();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// One tracked piece of work. Dropping it unfinished marks it failed.
///
/// Tracking never breaks the work itself: a full disk or a damaged store is reported on
/// stderr and the build goes on.
pub struct Operation {
    store: Store,
    id: String,
    record: Arc<Mutex<Value>>,
    beat: Option<Beat>,
    actor: Actor,
    open: bool,
}

fn warn(r: Result<(), String>) {
    if let Err(e) = r {
        eprintln!("geomeshy project: {e}");
    }
}

impl Operation {
    /// `kind`: `build`, `preview`, `bake` or `candidate`. `model` is project-relative.
    pub fn begin(store: &Store, actor: &Actor, kind: &str, model: Option<&str>) -> Result<Operation, String> {
        Operation::create(store, actor, kind, model, "running")
    }

    /// Register work that waits for a free worker.
    pub fn queue(store: &Store, actor: &Actor, kind: &str, model: Option<&str>) -> Result<Operation, String> {
        Operation::create(store, actor, kind, model, "queued")
    }

    fn create(store: &Store, actor: &Actor, kind: &str, model: Option<&str>, state: &str) -> Result<Operation, String> {
        let asset = model.and_then(|m| store.asset_of(m));
        let now = millis();
        let id = new_id("op");
        let record = json!({"id": id, "type": kind, "state": state, "stage": null, "agent": actor.json(),
            "asset": asset.as_ref().map(|a| a["id"].clone()), "model": model,
            "base_version": asset.as_ref().map(|a| a["current"].clone()), "result_version": null, "preview": null,
            "started": rfc3339(now), "ended": null, "error": null, "beat": now});
        write_json(&store.record_path("operations", &id, "op")?, &record)?;
        let op = Operation::own(store, actor, id, record);
        op.event(if state == "queued" { "operation.queued" } else { "operation.started" }, json!({"type": kind, "model": model}));
        Ok(op)
    }

    /// Continue an operation queued by another process.
    pub fn adopt(store: &Store, actor: &Actor, id: &str) -> Result<Operation, String> {
        let path = store.record_path("operations", id, "op")?;
        let mut record = read_json(&path)?;
        if record["state"] != json!("queued") {
            return Err(format!("operation {id} is not waiting"));
        }
        record["state"] = json!("running");
        record["beat"] = json!(millis());
        write_json(&path, &record)?;
        let op = Operation::own(store, actor, id.to_string(), record);
        let (kind, model) = { let r = op.record(); (r["type"].clone(), r["model"].clone()) };
        op.event("operation.started", json!({"type": kind, "model": model}));
        Ok(op)
    }

    fn own(store: &Store, actor: &Actor, id: String, record: Value) -> Operation {
        let record = Arc::new(Mutex::new(record));
        let (shared, path) = (record.clone(), store.record_path("operations", &id, "op"));
        let beat = Beat::start(move || {
            if let Ok(p) = &path {
                let mut r = guard(&shared);
                r["beat"] = json!(millis());
                let _ = write_json(p, &r);
            }
        });
        Operation { store: store.clone(), id, record, beat: Some(beat), actor: actor.clone(), open: true }
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn actor(&self) -> &Actor {
        &self.actor
    }
    pub fn store(&self) -> &Store {
        &self.store
    }
    pub fn record(&self) -> Value {
        guard(&self.record).clone()
    }

    fn save(&self, change: impl FnOnce(&mut Value)) {
        let mut r = guard(&self.record);
        change(&mut r);
        r["beat"] = json!(millis());
        warn(self.store.record_path("operations", &self.id, "op").and_then(|p| write_json(&p, &r)));
    }

    fn event(&self, kind: &str, data: Value) {
        let r = self.record();
        let refs = json!({"operation": self.id, "asset": r["asset"], "version": r["result_version"], "state": r["state"]});
        warn(self.store.emit(kind, refs, data));
    }

    /// Enter a stage: `geometry`, `export`, `render`, `validate`...
    pub fn stage(&self, stage: &str) {
        self.save(|r| r["stage"] = json!(stage));
        self.event("operation.progress", json!({"stage": stage}));
    }

    /// Geometry that can already be shown.
    pub fn preview(&self, glb: &[u8]) {
        match self.store.put_preview(&self.id, glb) {
            Ok(sha) => {
                self.save(|r| r["preview"] = json!(sha));
                self.event("operation.progress", json!({"stage": self.record()["stage"], "preview": sha}));
            }
            Err(e) => warn(Err(e)),
        }
    }

    /// Attach a fact to the record.
    pub fn annotate(&self, key: &str, value: Value) {
        self.save(|r| r[key] = value);
    }

    pub fn complete(mut self, asset: Option<&str>, version: Option<&str>) {
        self.save(|r| {
            r["state"] = json!("completed");
            r["ended"] = json!(rfc3339(millis()));
            if asset.is_some() {
                r["asset"] = json!(asset);
            }
            r["result_version"] = json!(version);
        });
        self.open = false;
        self.event("operation.completed", json!({}));
    }

    pub fn fail(self, error: &str) {
        self.end("failed", error);
    }

    fn end(mut self, state: &str, error: &str) {
        self.close(state, error);
    }

    fn close(&mut self, state: &str, error: &str) {
        self.open = false;
        let error: String = error.chars().take(4000).collect();
        self.save(|r| {
            r["state"] = json!(state);
            r["ended"] = json!(rfc3339(millis()));
            r["error"] = json!(error);
        });
        self.event(&format!("operation.{state}"), json!({"error": error}));
    }

    pub fn cancel(self) {
        self.end("cancelled", "cancelled");
    }

    /// Stop owning the record so that a worker can [`adopt`](Operation::adopt) it.
    pub fn hand_over(mut self) -> String {
        self.open = false;
        self.beat = None;
        self.id.clone()
    }

    /// Close the record of a worker that is known to be dead. Does nothing if it finished.
    pub fn close_dead(store: &Store, id: &str, state: &str, error: &str) -> Result<(), String> {
        let path = store.record_path("operations", id, "op")?;
        let record = read_json(&path)?;
        if active(&record) {
            let mut op = Operation::own(store, &Actor::new("studio", "studio"), id.into(), record);
            op.close(state, error);
        }
        Ok(())
    }
}

impl Drop for Operation {
    fn drop(&mut self) {
        // The heartbeat must not write after the final state.
        if self.open {
            self.close("failed", "stopped before finishing");
        }
        self.beat = None;
    }
}

impl Store {
    /// Persist the end of operations whose process died, and forget dead agents.
    /// Returns how many operations were closed.
    pub fn recover(&self) -> Result<usize, String> {
        let _lock = self.lock()?;
        let mut n = 0;
        for op in self.operations() {
            if op["state"] == json!("interrupted") && op["ended"].is_null() {
                let id = op["id"].as_str().unwrap_or_default();
                let mut op = op.clone();
                op["ended"] = json!(rfc3339(millis()));
                write_json(&self.record_path("operations", id, "op")?, &op)?;
                let refs = json!({"operation": id, "asset": op["asset"], "state": "interrupted"});
                self.emit("operation.interrupted", refs, json!({"error": op["error"]}))?;
                n += 1;
            }
        }
        let active: Vec<Value> = self.operations().into_iter().filter(active).map(|o| o["id"].clone()).collect();
        self.clear_scratch(|id| !active.contains(&json!(id)));
        for a in self.records("agents", usize::MAX) {
            if !live(&a) {
                if let Ok(p) = self.record_path("agents", a["id"].as_str().unwrap_or_default(), "ses") {
                    let _ = std::fs::remove_file(p);
                }
            }
        }
        Ok(n)
    }
}

/// An agent connected through MCP. Dropping it disconnects.
pub struct Session {
    store: Store,
    record: Arc<Mutex<Value>>,
    beat: Option<Beat>,
}

impl Session {
    pub fn connect(store: &Store, name: &str, version: &str) -> Result<Session, String> {
        let clean = |s: &str| -> String { s.chars().filter(|c| !c.is_control()).take(80).collect() };
        let id = new_id("ses");
        let path = store.record_path("agents", &id, "ses")?;
        let now = millis();
        let record = json!({"id": id, "name": clean(name), "version": clean(version), "connected": rfc3339(now), "beat": now});
        write_json(&path, &record)?;
        store.emit("agent.connected", json!({"state": "connected"}), json!({"session": id, "name": record["name"]}))?;
        let record = Arc::new(Mutex::new(record));
        let r = record.clone();
        let beat = Beat::start(move || {
            let mut r = guard(&r);
            r["beat"] = json!(millis());
            let _ = write_json(&path, &*r);
        });
        Ok(Session { store: store.clone(), record, beat: Some(beat) })
    }

    pub fn actor(&self) -> Actor {
        let r = guard(&self.record);
        let s = |k: &str| r[k].as_str().unwrap_or_default().to_string();
        Actor { name: s("name"), via: "mcp", session: Some(s("id")) }
    }

    /// The agent asked for requests of the user: show that somebody is listening.
    pub fn listening(&self) {
        let mut r = guard(&self.record);
        let (now, before) = (millis(), r["listening"].as_u64().unwrap_or(0));
        r["listening"] = json!(now);
        r["beat"] = json!(now);
        let id = r["id"].as_str().unwrap_or_default().to_string();
        warn(self.store.record_path("agents", &id, "ses").and_then(|p| write_json(&p, &*r)));
        if now.saturating_sub(before) > 60_000 {
            warn(self.store.emit("agent.listening", json!({"state": "connected"}), json!({"session": id, "name": r["name"]})));
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.beat = None;
        let r = guard(&self.record).clone();
        let id = r["id"].as_str().unwrap_or_default();
        if let Ok(p) = self.store.record_path("agents", id, "ses") {
            let _ = std::fs::remove_file(p);
        }
        warn(self.store.emit("agent.disconnected", json!({"state": "disconnected"}), json!({"session": id, "name": r["name"]})));
    }
}
