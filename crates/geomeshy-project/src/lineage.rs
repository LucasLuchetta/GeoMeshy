//! Copies of a version, and going back to one.

use std::io::Write;
use std::path::PathBuf;

use serde_json::{json, Value};

use crate::files::{io, millis, rfc3339, scoped, sha256_hex, write_atomic, write_json};
use crate::store::{Actor, Store};
use crate::Operation;

/// Create a file that must not exist yet.
fn create(p: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(p).map_err(io(p))?;
    f.write_all(bytes).map_err(io(p))
}

fn split(model: &str) -> (&str, &str, &str) {
    let (dir, file) = model.rsplit_once('/').map_or(("", model), |(d, f)| (d, f));
    let (stem, ext) = file.rsplit_once('.').unwrap_or((file, ""));
    (dir, stem, ext)
}

fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() { name.into() } else { format!("{dir}/{name}") }
}

impl Store {
    /// Records may come with a project from somewhere else: a path in them is only used
    /// if it is a model inside this project.
    pub(crate) fn source_file(&self, rel: &str) -> Result<PathBuf, String> {
        if !matches!(split(rel).2, "rhai" | "geo") || rel.split('/').any(|c| c.eq_ignore_ascii_case(crate::DIR)) {
            return Err(format!("not a model file: {rel}"));
        }
        scoped(self.root(), rel)
    }

    /// First `<dir>/<stem>_<word><n>` that nothing uses, not even a deleted asset.
    fn free(&self, model: &str, word: &str, folder: bool) -> Result<String, String> {
        let (dir, stem, ext) = split(model);
        let taken: Vec<Value> = self.assets().into_iter().chain(self.deleted_assets()).map(|a| a["model"].clone()).collect();
        for n in 1..1000 {
            let name = if n == 1 { format!("{stem}_{word}") } else { format!("{stem}_{word}{n}") };
            let rel = if folder { join(dir, &format!("{name}/{name}.{ext}")) } else { join(dir, &format!("{name}.{ext}")) };
            let probe = if folder { join(dir, &name) } else { rel.clone() };
            if !taken.contains(&json!(rel)) && self.root().join(&probe).symlink_metadata().is_err() {
                return Ok(rel);
            }
        }
        Err("no free file name".into())
    }

    /// The model file and what it imports are on disk exactly as this version recorded them.
    pub fn untouched(&self, version: &Value) -> Result<bool, String> {
        let asset = self.asset(version["asset"].as_str().unwrap_or_default())?;
        let same = |rel: &Value, sha: &Value| -> Result<bool, String> {
            let p = self.source_file(rel.as_str().unwrap_or_default())?;
            Ok(std::fs::read(p).is_ok_and(|b| *sha == json!(sha256_hex(&b))))
        };
        let mut ok = same(&asset["model"], &version["source"])?;
        for i in version["imports"].as_array().into_iter().flatten() {
            ok &= same(&i["path"], &i["object"])?;
        }
        Ok(ok)
    }

    /// A build that may end in a new current version is waiting or running.
    pub fn busy(&self, model: &Value) -> bool {
        self.operations().iter().any(|o| o["model"] == *model && matches!(o["type"].as_str(), Some("build" | "adjust")) && matches!(o["state"].as_str(), Some("queued" | "running")))
    }

    /// An independent asset that starts as `version`. Its model is a new file. A model that
    /// imports others gets a folder with its own copies, so that no later edit is shared.
    /// Geometry is not built again and takes no extra space.
    pub fn duplicate(&self, version: &str, name: Option<&str>, actor: &Actor) -> Result<Value, String> {
        let lock = self.lock()?;
        let v = self.version(version)?;
        let from = self.asset(v["asset"].as_str().unwrap_or_default())?;
        let old = from["model"].as_str().unwrap_or_default();
        self.source_file(old)?;
        let source = self.object(v["source"].as_str().unwrap_or_default())?;
        let imports = v["imports"].as_array().cloned().unwrap_or_default();
        let model = self.free(old, "copy", !imports.is_empty())?;
        let path = self.source_file(&model)?;
        let mut copied = Vec::new();
        for i in &imports {
            let (rel, sha) = (i["path"].as_str().unwrap_or_default(), i["object"].as_str().unwrap_or_default());
            let inner = match split(old).0 {
                "" => rel,
                d => rel.strip_prefix(d).and_then(|r| r.strip_prefix('/')).ok_or("an imported file is outside the model's folder")?,
            };
            let to = join(split(&model).0, inner);
            copied.push((self.source_file(&to)?, self.object(sha)?, json!({"path": to, "object": sha})));
        }
        let title = name.map(str::trim).filter(|n| !n.is_empty()).map_or_else(|| format!("{} copy", from["name"].as_str().unwrap_or_default()), String::from);
        if title.chars().count() > 80 || title.chars().any(char::is_control) {
            return Err("name: at most 80 characters on one line".into());
        }
        let op = Operation::begin(self, actor, "duplicate", Some(&model))?;
        let done = (|| {
            for (p, bytes, _) in &copied {
                let d = p.parent().unwrap_or(self.root());
                std::fs::create_dir_all(d).map_err(io(d))?;
                create(p, bytes)?;
            }
            create(&path, &source)?;
            let mut body = v.as_object().cloned().unwrap_or_default();
            for k in ["variant", "broken_locks", "revision", "evidence", "note", "parameters"] {
                body.remove(k);
            }
            body.insert("parent".into(), Value::Null);
            body.insert("agent".into(), actor.json());
            body.insert("operation".into(), json!(op.id()));
            body.insert("imports".into(), copied.iter().map(|c| c.2.clone()).collect());
            let start = json!({"name": title, "category": from["category"], "locked": from["locked"],
                "origin": {"asset": from["id"], "version": v["id"], "name": from["name"], "number": v["number"]}});
            self.append(&lock, &model, start, body, false)
        })();
        match done {
            Ok(new) => {
                op.complete(new["asset"].as_str(), new["id"].as_str());
                Ok(json!({"asset": new["asset"], "version": new["id"], "model": model}))
            }
            Err(e) => {
                op.fail(&e);
                Err(e)
            }
        }
    }

    /// Make `version` the current one of its asset and write its source to the model file.
    /// Later versions stay, so the next build starts a branch. An edit of the model file
    /// that was never built is copied to a new file first; its path is `kept`.
    pub fn continue_from(&self, version: &str, actor: &Actor) -> Result<Value, String> {
        let _lock = self.lock()?;
        let v = self.version(version)?;
        let id = v["asset"].as_str().unwrap_or_default();
        let mut a = self.asset(id)?;
        if self.busy(&a["model"]) {
            return Err("this model is being built; wait for it to finish".into());
        }
        let model = a["model"].as_str().unwrap_or_default().to_string();
        let path = self.source_file(&model)?;
        let source = self.object(v["source"].as_str().unwrap_or_default())?;
        let mut missing = Vec::new();
        for i in v["imports"].as_array().into_iter().flatten() {
            let (rel, sha) = (i["path"].as_str().unwrap_or_default(), i["object"].as_str().unwrap_or_default());
            let p = self.source_file(rel)?;
            match std::fs::read(&p) {
                Ok(now) if sha256_hex(&now) == sha => {}
                // Other models may use it: never change a shared file behind their back.
                Ok(_) => return Err(format!("this version used an older {rel}, which other models may share; duplicate the version instead")),
                Err(_) => missing.push((p, self.object(sha)?)),
            }
        }
        let mut kept = Value::Null;
        if let Ok(now) = std::fs::read(&path) {
            let sha = json!(sha256_hex(&now));
            if !self.versions(id).iter().any(|x| x["source"] == sha) {
                let rel = self.free(&model, "unsaved", false)?;
                create(&self.source_file(&rel)?, &now)?;
                kept = json!(rel);
            }
        }
        for (p, bytes) in missing {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d).map_err(io(d))?;
            }
            create(&p, &bytes)?;
        }
        write_atomic(&path, &source)?;
        let before = std::mem::replace(&mut a["current"], v["id"].clone());
        a["modified"] = json!(rfc3339(millis()));
        write_json(&self.record_path("assets", id, "ast")?, &a)?;
        let op = Operation::begin(self, actor, "continue", Some(&model))?;
        op.annotate("base_version", before);
        op.complete(Some(id), v["id"].as_str());
        self.emit("history.changed", json!({"asset": id, "version": v["id"]}), json!({"reason": "continue", "kept": kept}))?;
        Ok(json!({"asset": id, "version": v["id"], "kept": kept}))
    }

    /// Parts that a build may not change. A build that does is kept, but does not become
    /// the current version.
    pub fn lock_parts(&self, asset: &str, parts: Vec<String>) -> Result<Value, String> {
        if parts.len() > 1000 || parts.iter().any(|p| p.is_empty() || p.len() > 400) {
            return Err("invalid list of parts".into());
        }
        let _lock = self.lock()?;
        let mut a = self.asset(asset)?;
        a["locked"] = json!(parts);
        a["modified"] = json!(rfc3339(millis()));
        write_json(&self.record_path("assets", asset, "ast")?, &a)?;
        self.emit("asset.updated", json!({"asset": asset, "version": a["current"]}), json!({"reason": "locked"}))?;
        Ok(a)
    }
}
