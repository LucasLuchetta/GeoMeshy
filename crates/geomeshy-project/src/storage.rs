//! What the history costs on disk, and a trash to take things out of it.
//!
//! Deleting moves records to `trash/` and frees nothing, so it can be undone. Emptying the
//! trash removes them and every object that no remaining version uses. Only files inside
//! `.geomeshy/` are touched: never a model file or an exported result.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::files::{io, millis, read_json, rfc3339, write_json};
use crate::store::Store;

fn is_sha(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Every object a record mentions, wherever it mentions it.
fn mentions(v: &Value, out: &mut HashSet<String>) {
    match v {
        Value::String(s) if is_sha(s) => {
            out.insert(s.clone());
        }
        Value::Array(a) => a.iter().for_each(|x| mentions(x, out)),
        Value::Object(o) => o.values().for_each(|x| mentions(x, out)),
        _ => {}
    }
}

fn objects_of<'a>(versions: impl IntoIterator<Item = &'a Value>) -> HashSet<String> {
    let mut s = HashSet::new();
    versions.into_iter().for_each(|v| mentions(v, &mut s));
    s
}

fn id(v: &Value) -> &str {
    v["id"].as_str().unwrap_or_default()
}

fn remove(p: &Path) -> Result<(), String> {
    match std::fs::remove_file(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(p)(e)),
        _ => Ok(()),
    }
}

impl Store {
    /// A folder of the store that may be missing, but may not be a link to another place.
    fn own(&self, name: &str) -> Result<PathBuf, String> {
        let p = self.dir().join(name);
        match std::fs::canonicalize(&p) {
            Ok(real) if real != std::fs::canonicalize(self.dir()).map_err(io(self.dir()))?.join(name) => {
                Err(format!("{name} is a link to another place"))
            }
            _ => Ok(p),
        }
    }

    fn check_layout(&self) -> Result<(), String> {
        ["assets", "versions", "objects", "previews", "trash", "trash/assets", "trash/versions"]
            .iter()
            .try_for_each(|d| self.own(d).map(drop))
    }

    fn sizes(&self) -> HashMap<String, (PathBuf, u64)> {
        let mut m = HashMap::new();
        for d in std::fs::read_dir(self.dir().join("objects")).into_iter().flatten().flatten() {
            // `file_type` does not follow links.
            if !d.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            for f in std::fs::read_dir(d.path()).into_iter().flatten().flatten() {
                let name = f.file_name().to_string_lossy().into_owned();
                if let (true, Ok(meta)) = (is_sha(&name), f.metadata()) {
                    m.insert(name, (f.path(), meta.len()));
                }
            }
        }
        m
    }

    fn preview_files(&self) -> Vec<(PathBuf, u64)> {
        let working: HashSet<String> = self
            .operations()
            .iter()
            .filter(|o| matches!(o["state"].as_str(), Some("queued" | "running")))
            .map(|o| id(o).to_string())
            .collect();
        std::fs::read_dir(self.dir().join("previews"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "glb"))
            .filter(|p| !p.file_stem().is_some_and(|s| working.contains(&*s.to_string_lossy())))
            .filter_map(|p| Some((p.clone(), std::fs::metadata(&p).ok()?.len())))
            .collect()
    }

    /// Bytes for each asset, the trash and the finished previews. Largest asset first.
    pub fn storage(&self) -> Value {
        let sizes = self.sizes();
        let bytes = |s: &HashSet<String>| s.iter().filter_map(|k| sizes.get(k)).map(|x| x.1).sum::<u64>();
        let versions = self.records("versions", usize::MAX);
        let mut live = self.assets();
        let everything = objects_of(&versions);
        let mut rows: Vec<Value> = live
            .iter()
            .map(|a| {
                let (mine, others): (Vec<&Value>, Vec<&Value>) = versions.iter().partition(|v| v["asset"] == a["id"]);
                let (now, old): (Vec<&Value>, Vec<&Value>) = mine.iter().partition(|v| v["id"] == a["current"]);
                let kept = objects_of(others.into_iter().chain(now));
                let freed = objects_of(old.iter().copied()).difference(&kept).cloned().collect();
                json!({"asset": a["id"], "name": a["name"], "model": a["model"], "versions": mine.len(),
                    "bytes": bytes(&objects_of(mine.iter().copied())), "old_versions": old.len(), "old_bytes": bytes(&freed)})
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r["bytes"].as_u64()));

        let deleted = self.records("trash/assets", usize::MAX);
        let whole: HashSet<String> = deleted.iter().map(|a| id(a).to_string()).collect();
        live.extend(deleted);
        let mut groups: BTreeMap<String, Vec<Value>> = whole.iter().map(|a| (a.clone(), vec![])).collect();
        for v in self.records("trash/versions", usize::MAX) {
            groups.entry(v["asset"].as_str().unwrap_or_default().into()).or_default().push(v);
        }
        let trash: Vec<Value> = groups
            .iter()
            .map(|(a, vs)| {
                let named = live.iter().find(|x| id(x) == a);
                let freed = objects_of(vs).difference(&everything).cloned().collect();
                json!({"asset": a, "name": named.map(|x| &x["name"]), "model": named.map(|x| &x["model"]), "whole": whole.contains(a),
                    "versions": vs.len(), "bytes": bytes(&freed)})
            })
            .collect();
        let freed: u64 = sizes.iter().filter(|(k, _)| !everything.contains(*k)).map(|(_, x)| x.1).sum();
        json!({"total": self.disk_usage(), "assets": rows, "trash": trash, "trash_bytes": freed,
            "previews_bytes": self.preview_files().iter().map(|p| p.1).sum::<u64>()})
    }

    fn mv(&self, folder: &str, from: &str, to: &str, id: &str, prefix: &str) -> Result<(), String> {
        let a = self.record_path(&format!("{from}{folder}"), id, prefix)?;
        let b = self.record_path(&format!("{to}{folder}"), id, prefix)?;
        if let Some(d) = b.parent() {
            std::fs::create_dir_all(d).map_err(io(d))?;
        }
        std::fs::rename(&a, &b).map_err(io(&a))
    }

    /// Move an asset to the trash, or only the versions before its current one.
    pub fn trash(&self, asset: &str, only_old: bool) -> Result<(), String> {
        self.check_layout()?;
        let _lock = self.lock()?;
        let mut a = self.asset(asset)?;
        let busy = |o: &Value| o["model"] == a["model"] && matches!(o["state"].as_str(), Some("queued" | "running"));
        if self.operations().iter().any(busy) {
            return Err("this model is being built; wait for it to finish".into());
        }
        let versions = self.versions(asset);
        let current = a["current"].clone();
        if only_old {
            if !versions.iter().any(|v| v["id"] == current) {
                return Err("the current version is missing; nothing was deleted".into());
            }
            a["modified"] = json!(rfc3339(millis()));
            write_json(&self.record_path("assets", asset, "ast")?, &a)?;
        } else {
            // First, so that a crash never leaves an asset without its current version.
            self.mv("assets", "", "trash/", asset, "ast")?;
        }
        let gone: Vec<&Value> = versions.iter().filter(|v| !only_old || v["id"] != current).collect();
        for v in &gone {
            self.mv("versions", "", "trash/", id(v), "ver")?;
        }
        self.emit("asset.trashed", json!({"asset": asset}), json!({"versions": gone.len(), "whole": !only_old}))
    }

    /// Bring back everything of one asset that is in the trash.
    pub fn restore(&self, asset: &str) -> Result<(), String> {
        self.check_layout()?;
        let _lock = self.lock()?;
        let versions: Vec<Value> = self.records("trash/versions", usize::MAX).into_iter().filter(|v| v["asset"] == json!(asset)).collect();
        let deleted = self.record_path("trash/assets", asset, "ast")?;
        if versions.is_empty() && !deleted.is_file() {
            return Err("this is no longer in the trash".into());
        }
        for v in &versions {
            self.mv("versions", "trash/", "", id(v), "ver")?;
        }
        let live = self.record_path("assets", asset, "ast")?;
        if live.is_file() {
            remove(&deleted)?;
        } else {
            self.mv("assets", "trash/", "", asset, "ast")?;
        }
        let mut a = self.asset(asset)?;
        a["modified"] = json!(rfc3339(millis()));
        write_json(&live, &a)?;
        self.emit("asset.restored", json!({"asset": asset, "version": a["current"]}), json!({"versions": versions.len()}))
    }

    /// The record of a deleted asset, if its model is built again: it keeps its name, its id
    /// and its numbering, so that restoring the older versions never conflicts.
    pub(crate) fn deleted_asset_of(&self, model: &str) -> Option<Value> {
        self.deleted_assets().into_iter().find(|a| a["model"] == json!(model))
    }

    pub(crate) fn deleted_assets(&self) -> Vec<Value> {
        self.records("trash/assets", usize::MAX)
    }

    /// Forget the deleted record of an asset that is in use again.
    pub(crate) fn revived(&self, asset: &str) -> Result<(), String> {
        remove(&self.record_path("trash/assets", asset, "ast")?)
    }

    /// Delete what is in the trash for good. Returns the bytes freed.
    pub fn empty_trash(&self) -> Result<u64, String> {
        self.check_layout()?;
        // Builds store objects and their version under this lock, so an object without a
        // version here is not one that is about to get it.
        let _lock = self.lock()?;
        let folder = |name: &str| -> Vec<PathBuf> {
            let d = std::fs::read_dir(self.dir().join(name)).into_iter().flatten().flatten();
            d.map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect()
        };
        let gone: HashSet<String> = self.records("trash/assets", usize::MAX).iter().map(|a| id(a).to_string()).collect();
        let mut records = folder("trash/versions");
        let mut kept = HashSet::new();
        for p in folder("versions") {
            // A record that cannot be read could need any object.
            let v = read_json(&p).map_err(|e| format!("nothing was deleted, because a version record is damaged: {e}"))?;
            let asset = v["asset"].as_str().unwrap_or_default();
            // Left behind by a deletion that was cut short.
            if gone.contains(asset) && self.asset(asset).is_err() {
                records.push(p);
            } else {
                mentions(&v, &mut kept);
            }
        }
        records.extend(folder("trash/assets"));
        for p in &records {
            remove(p)?;
        }
        let mut freed = 0;
        for (sha, (p, n)) in self.sizes() {
            // One that is in use, for example on Windows, goes the next time.
            if !kept.contains(&sha) && std::fs::remove_file(&p).is_ok() {
                freed += n;
            }
        }
        self.emit("trash.emptied", json!({}), json!({"bytes": freed}))?;
        Ok(freed)
    }

    /// Delete the previews of finished operations. Returns the bytes freed.
    pub fn clear_previews(&self) -> Result<u64, String> {
        self.check_layout()?;
        Ok(self.preview_files().iter().filter(|(p, _)| std::fs::remove_file(p).is_ok()).map(|x| x.1).sum())
    }
}
