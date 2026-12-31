//! What the user asks for in the Studio, waiting for an agent to take it.
//!
//! The Studio cannot wake an agent. A request stays here until one asks for it through the
//! MCP tool `next_request`, and goes back in the queue if that agent disappears.

use std::path::PathBuf;

use serde_json::{json, Value};

use crate::files::{millis, rfc3339, scoped, write_atomic, write_json};
use crate::store::{new_id, Actor, Store};

/// Requests kept, closed ones included.
const KEPT: usize = 40;
const MOST_OPEN: usize = 20;
const LONGEST: usize = 4000;

pub struct NewRequest {
    pub text: String,
    /// The version on the user's screen. Without one it asks for something new.
    pub version: Option<String>,
    /// A model of another program on the user's screen, when there is no version.
    pub file: Option<String>,
    pub parts: Vec<String>,
    /// `{part, position, normal}` in model coordinates.
    pub point: Option<Value>,
    /// PNG of what the user sees.
    pub picture: Option<Vec<u8>>,
    /// A PNG or JPEG to make something new from, and its extension.
    pub reference: Option<(Vec<u8>, &'static str)>,
    /// Name of the only agent that may take it. By name, so that it survives a restart.
    pub to: Option<String>,
}

/// It waits, and for this agent or for anyone.
fn waits_for(r: &Value, agent: &Actor) -> bool {
    r["state"] == json!("waiting") && r["to"].as_str().is_none_or(|to| to == agent.name)
}

fn addressee(to: Option<&str>) -> Result<(), String> {
    match to {
        Some(n) if n.is_empty() || n.len() > 200 || n.chars().any(char::is_control) => Err("invalid agent name".into()),
        _ => Ok(()),
    }
}

fn open(r: &Value) -> bool {
    matches!(r["state"].as_str(), Some("waiting" | "working"))
}

/// Text for a person: line breaks stay, other control characters do not.
fn clean(s: &str) -> Result<String, String> {
    let s: String = s.trim().chars().filter(|c| *c == '\n' || !c.is_control()).collect();
    if s.is_empty() || s.chars().count() > LONGEST {
        return Err(format!("write 1 to {LONGEST} characters"));
    }
    Ok(s)
}

impl Store {
    fn request_picture(&self, id: &str) -> Result<PathBuf, String> {
        Ok(self.record_path("requests", id, "req")?.with_extension("png"))
    }

    /// Requests, oldest first. One whose agent is gone waits again.
    pub fn requests(&self) -> Vec<Value> {
        let live: Vec<Value> = self.agents().into_iter().map(|a| a["id"].clone()).collect();
        let mut all = self.records("requests", KEPT);
        for r in &mut all {
            if r["state"] == json!("working") && !live.contains(&r["agent"]["session"]) {
                r["state"] = json!("waiting");
            }
        }
        all
    }

    pub fn request(&self, id: &str) -> Result<Value, String> {
        self.record_path("requests", id, "req")?;
        self.requests().into_iter().find(|r| r["id"] == json!(id)).ok_or_else(|| "request not found".into())
    }

    fn save_request(&self, r: &Value) -> Result<(), String> {
        let id = r["id"].as_str().unwrap_or_default();
        write_json(&self.record_path("requests", id, "req")?, r)?;
        self.emit("request.updated", json!({"asset": r["asset"], "version": r["version"], "state": r["state"]}), json!({"request": id}))
    }

    pub fn ask(&self, new: NewRequest) -> Result<Value, String> {
        let text = clean(&new.text)?;
        if new.parts.len() > 100 || new.parts.iter().any(|p| p.is_empty() || p.len() > 400) {
            return Err("invalid list of parts".into());
        }
        addressee(new.to.as_deref())?;
        if new.reference.is_some() && (new.version.is_some() || new.file.is_some()) {
            return Err("a reference picture asks for a new model, not for a change of one".into());
        }
        let _lock = self.lock()?;
        let v = new.version.as_deref().map_or(Ok(Value::Null), |v| self.version(v))?;
        let a = v["asset"].as_str().map_or(Ok(Value::Null), |a| self.asset(a))?;
        let file = match new.file.filter(|_| v.is_null()) {
            Some(f) if scoped(self.root(), &f)?.is_file() => json!(f),
            Some(_) => return Err("the file is not there any more".into()),
            None => Value::Null,
        };
        let known = self.requests();
        if known.iter().filter(|r| open(r)).count() >= MOST_OPEN {
            return Err(format!("{MOST_OPEN} requests are already open"));
        }
        // Projects made before requests existed have no folder for them.
        let dir = self.dir().join("requests");
        std::fs::create_dir_all(&dir).map_err(crate::files::io(&dir))?;
        for old in known.iter().filter(|r| !open(r)).take((known.len() + 1).saturating_sub(KEPT)) {
            let id = old["id"].as_str().unwrap_or_default();
            let _ = std::fs::remove_file(self.request_picture(id)?);
            let _ = std::fs::remove_file(self.record_path("requests", id, "req")?);
        }
        let id = new_id("req");
        if let Some(png) = &new.picture {
            write_atomic(&self.request_picture(&id)?, png)?;
        }
        let reference = new.reference.map(|(bytes, kind)| self.keep_reference(&bytes, kind)).transpose()?;
        let r = json!({"id": id, "created": rfc3339(millis()), "state": "waiting", "text": text, "asset": a["id"], "model": a["model"],
            "version": v["id"], "number": v["number"], "file": file, "parts": new.parts, "point": new.point, "picture": new.picture.is_some(), "reference": reference,
            "to": new.to, "agent": null, "taken": null, "reply": null, "result_version": null, "ended": null});
        self.save_request(&r)?;
        Ok(r)
    }

    /// Put a picture in `references/`, where the model made from it can name it. Nothing is
    /// replaced; the same picture is not copied twice.
    fn keep_reference(&self, bytes: &[u8], kind: &str) -> Result<String, String> {
        for n in 1..1000 {
            let rel = if n == 1 { format!("references/reference.{kind}") } else { format!("references/reference_{n}.{kind}") };
            let path = scoped(self.root(), &rel)?;
            match std::fs::read(&path) {
                Ok(old) if old == bytes => return Ok(rel),
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    let dir = path.parent().unwrap_or(self.root());
                    std::fs::create_dir_all(dir).map_err(crate::files::io(dir))?;
                    write_atomic(&path, bytes)?;
                    return Ok(rel);
                }
                Err(e) => return Err(format!("{rel}: {e}")),
            }
        }
        Err("too many pictures in references/".into())
    }

    /// Hand the oldest request that waits for this agent to it, with its picture: the reference
    /// to work from, or else what was on screen.
    pub fn take_request(&self, agent: &Actor) -> Result<Option<(Value, Option<Vec<u8>>)>, String> {
        // Looking is cheap and needs no lock.
        if self.waiting_requests(agent) == 0 {
            return Ok(None);
        }
        let _lock = self.lock()?;
        let Some(mut r) = self.requests().into_iter().find(|r| waits_for(r, agent)) else { return Ok(None) };
        r["state"] = json!("working");
        r["agent"] = agent.json();
        r["taken"] = json!(rfc3339(millis()));
        self.save_request(&r)?;
        let picture = match r["reference"].as_str() {
            Some(rel) => std::fs::read(scoped(self.root(), rel)?).ok(),
            None => std::fs::read(self.request_picture(r["id"].as_str().unwrap_or_default())?).ok(),
        };
        Ok(Some((r, picture)))
    }

    pub fn waiting_requests(&self, agent: &Actor) -> usize {
        self.requests().iter().filter(|r| waits_for(r, agent)).count()
    }

    /// Give a request nobody has taken to another agent, or to anyone.
    pub fn direct_request(&self, id: &str, to: Option<&str>) -> Result<(), String> {
        addressee(to)?;
        let _lock = self.lock()?;
        let mut r = self.request(id)?;
        if r["state"] != json!("waiting") {
            return Err("an agent has already taken this request".into());
        }
        r["to"] = json!(to);
        self.save_request(&r)
    }

    /// The agent is done, or cannot do it. The result is the last version it built since it
    /// took the request, whichever asset that belongs to.
    pub fn finish_request(&self, id: &str, agent: &Actor, done: bool, reply: &str) -> Result<Value, String> {
        let reply = clean(reply)?;
        let _lock = self.lock()?;
        let mut r = self.request(id)?;
        match r["state"].as_str() {
            Some("cancelled") => return Err("the user withdrew this request".into()),
            Some("working") if r["agent"]["session"] == json!(agent.session) => {}
            Some("waiting" | "working") => return Err("take this request with next_request first".into()),
            _ => return Err("this request is already closed".into()),
        }
        let taken = r["taken"].as_str().unwrap_or_default().to_string();
        let made = self.records("versions", usize::MAX).into_iter().rfind(|v| {
            v["agent"]["session"] == json!(agent.session) && v["created"].as_str().is_some_and(|c| c >= taken.as_str())
        });
        r["state"] = json!(if done { "done" } else { "declined" });
        r["reply"] = json!(reply);
        r["result_version"] = made.as_ref().map_or(Value::Null, |v| v["id"].clone());
        r["result_asset"] = made.as_ref().map_or(Value::Null, |v| v["asset"].clone());
        r["ended"] = json!(rfc3339(millis()));
        self.save_request(&r)?;
        Ok(r)
    }

    /// The user no longer wants it. An agent that already works on it is told when it answers.
    pub fn withdraw_request(&self, id: &str) -> Result<(), String> {
        let _lock = self.lock()?;
        let mut r = self.request(id)?;
        if !open(&r) {
            return Err("this request is already closed".into());
        }
        r["state"] = json!("cancelled");
        r["ended"] = json!(rfc3339(millis()));
        self.save_request(&r)
    }
}
