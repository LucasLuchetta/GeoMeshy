use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Mutex;

use fs4::FileExt;
use serde_json::{json, Map, Value};

use crate::files::{io, millis, nonce_hex, read_json, rfc3339, sha256_hex, write_atomic, write_json};
use crate::operation::{live, settle};
use crate::{DIR, PROTOCOL, SCHEMA};

/// A journal larger than this is closed when the project is opened next.
const JOURNAL_LIMIT: u64 = 8 << 20;
/// Most events returned at once; the reader asks again with the new cursor.
const EVENT_BATCH: usize = 500;
/// Preview files kept on disk.
const PREVIEWS: usize = 12;
/// Operations returned by `state`.
const RECENT: usize = 60;

/// Who does the work.
#[derive(Clone, Debug)]
pub struct Actor {
    /// Name reported by the MCP client, `cli` or `studio`.
    pub name: String,
    /// `mcp`, `cli` or `studio`.
    pub via: &'static str,
    pub session: Option<String>,
}

impl Actor {
    pub fn new(name: &str, via: &'static str) -> Actor {
        Actor { name: name.into(), via, session: None }
    }
    pub(crate) fn json(&self) -> Value {
        json!({"name": self.name, "via": self.via, "session": self.session})
    }
}

/// A finished build, ready to become a version.
pub struct VersionInput {
    /// Model file, relative to the project, with `/` separators.
    pub model: String,
    pub title: String,
    pub source: Vec<u8>,
    /// Imported files the source depends on: project-relative path and content.
    pub imports: Vec<(String, Vec<u8>)>,
    /// `glb`, `sheet`, `report`, `lod1`, `collision`...
    pub files: BTreeMap<String, Vec<u8>>,
    pub report: Value,
    pub parent: Option<String>,
    pub operation: String,
    pub agent: Actor,
    /// Extra facts, for example the guarded run and revision this came from.
    pub extra: Map<String, Value>,
    /// Keep it in the history without making it the current version.
    pub aside: bool,
    /// The source was derived from the parent version: write it to the model file too. If
    /// that file changed meanwhile it is left alone and this version is kept aside.
    pub adjusts: bool,
}

#[derive(Clone, Debug)]
pub struct Store {
    root: PathBuf,
    dir: PathBuf,
}

/// Sortable by creation time, also within one process and millisecond.
pub(crate) fn new_id(prefix: &str) -> String {
    static NEXT: AtomicU16 = AtomicU16::new(0);
    static LAST: Mutex<u64> = Mutex::new(0);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    *last = millis().max(*last);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    if n == u16::MAX {
        *last += 1;
    }
    format!("{prefix}-{:011x}{n:04x}{}", *last, nonce_hex(3))
}

fn valid_id(id: &str, prefix: &str) -> Result<(), String> {
    let ok = id
        .strip_prefix(prefix)
        .and_then(|r| r.strip_prefix('-'))
        .is_some_and(|r| r.len() == 21 && r.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
    if ok { Ok(()) } else { Err(format!("invalid {prefix} id")) }
}

fn journal_number(name: &str) -> Option<u64> {
    name.strip_suffix(".jsonl")?.parse().ok()
}

impl Store {
    fn at(root: &Path) -> Result<Store, String> {
        let root = std::fs::canonicalize(root).map_err(io(root))?;
        let dir = root.join(DIR);
        Ok(Store { root, dir })
    }

    pub fn exists(root: &Path) -> bool {
        root.join(DIR).join("project.json").is_file()
    }

    /// Open the project whose folder is exactly `root`.
    pub fn open(root: &Path) -> Result<Store, String> {
        let s = Store::at(root)?;
        let schema = s.project()?["schema"].as_u64().unwrap_or(0);
        if schema != SCHEMA {
            return Err(format!("project schema {schema} is not supported by this version (expected {SCHEMA})"));
        }
        // `.geomeshy` may have been replaced by a link that points elsewhere.
        if !std::fs::canonicalize(&s.dir).map_err(io(&s.dir))?.starts_with(&s.root) {
            return Err("the .geomeshy folder leaves the project".into());
        }
        Ok(s)
    }

    /// The closest project that contains `path`.
    pub fn find(path: &Path) -> Option<Store> {
        let path = std::fs::canonicalize(path).ok()?;
        path.ancestors()
            .find(|p| Store::exists(p))
            .and_then(|p| Store::open(p).ok())
    }

    /// Make `root` a project. Opening an existing one is not an error.
    pub fn init(root: &Path, name: Option<&str>) -> Result<Store, String> {
        let s = Store::at(root)?;
        if Store::exists(&s.root) {
            return Store::open(root);
        }
        for d in ["assets", "versions", "operations", "agents", "requests", "objects", "previews", "journal"] {
            let p = s.dir.join(d);
            std::fs::create_dir_all(&p).map_err(io(&p))?;
        }
        // Artifacts are reproducible from the sources; keep them out of Git by default.
        write_atomic(&s.dir.join(".gitignore"), b"*\n")?;
        let name = name.map(str::trim).filter(|n| !n.is_empty()).map(String::from).unwrap_or_else(|| {
            s.root.file_name().map_or("Project".into(), |n| n.to_string_lossy().into_owned())
        });
        let _lock = s.lock()?;
        if !Store::exists(&s.root) {
            write_json(
                &s.dir.join("project.json"),
                &json!({"schema": SCHEMA, "id": new_id("prj"), "name": name, "created": rfc3339(millis())}),
            )?;
        }
        Ok(s)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn project(&self) -> Result<Value, String> {
        read_json(&self.dir.join("project.json"))
    }

    /// Exclusive between processes; the system releases it if the holder dies.
    pub(crate) fn lock(&self) -> Result<File, String> {
        let p = self.dir.join("lock");
        let f = OpenOptions::new().create(true).truncate(false).write(true).open(&p).map_err(io(&p))?;
        FileExt::lock(&f).map_err(io(&p))?;
        Ok(f)
    }

    /// `/`-separated path of a file inside the project.
    pub fn relative(&self, path: &Path) -> Result<String, String> {
        let full = std::fs::canonicalize(path).map_err(io(path))?;
        let rel = full.strip_prefix(&self.root).map_err(|_| "the file is outside the project".to_string())?;
        Ok(rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))
    }

    // Events

    fn journal(&self) -> Result<u64, String> {
        let d = self.dir.join("journal");
        Ok(std::fs::read_dir(&d)
            .map_err(io(&d))?
            .flatten()
            .filter_map(|e| journal_number(&e.file_name().to_string_lossy()))
            .max()
            .unwrap_or(1))
    }

    fn journal_path(&self, n: u64) -> PathBuf {
        self.dir.join("journal").join(format!("{n:06}.jsonl"))
    }

    /// Start a new journal when the current one is large. Readers with an old cursor are
    /// told to reload the state.
    pub fn rotate_journal(&self) -> Result<(), String> {
        let _lock = self.lock()?;
        let n = self.journal()?;
        if std::fs::metadata(self.journal_path(n)).is_ok_and(|m| m.len() > JOURNAL_LIMIT) {
            let p = self.journal_path(n + 1);
            File::create(&p).map_err(io(&p))?;
        }
        Ok(())
    }

    /// Append one event. `refs` holds `asset`, `version`, `operation` and `state`.
    pub fn emit(&self, kind: &str, refs: Value, data: Value) -> Result<(), String> {
        let mut e = json!({"protocol": PROTOCOL, "id": new_id("evt"), "time": rfc3339(millis()), "type": kind,
            "project": self.project()?["id"], "asset": null, "version": null, "operation": null, "state": null});
        for (k, v) in refs.as_object().into_iter().flatten() {
            e[k] = v.clone();
        }
        e["data"] = data;
        let p = self.journal_path(self.journal()?);
        let mut f = OpenOptions::new().create(true).append(true).read(true).open(&p).map_err(io(&p))?;
        // One append per event keeps lines whole across processes. A writer that died in
        // the middle of a line must not swallow the next event.
        let mut line = String::new();
        if f.seek(SeekFrom::End(-1)).is_ok() {
            let mut last = [0u8];
            if f.read_exact(&mut last).is_ok() && last[0] != b'\n' {
                line.push('\n');
            }
        }
        line += &format!("{e}\n");
        f.write_all(line.as_bytes()).map_err(io(&p))
    }

    /// Cursor for "everything from now on".
    pub fn cursor(&self) -> Result<String, String> {
        let n = self.journal()?;
        let len = std::fs::metadata(self.journal_path(n)).map_or(0, |m| m.len());
        Ok(format!("{n}:{len}"))
    }

    /// Whole events after `cursor`. `reset` means the cursor is no longer valid: load
    /// `state` again and continue from its cursor.
    pub fn events_after(&self, cursor: &str) -> Result<Value, String> {
        let (n, at) = cursor
            .split_once(':')
            .and_then(|(a, b)| Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()?)))
            .ok_or("invalid cursor")?;
        let p = self.journal_path(n);
        let len = std::fs::metadata(&p).map_or(0, |m| m.len());
        if at > len || self.journal_path(n.saturating_add(1)).exists() {
            return Ok(json!({"events": [], "cursor": self.cursor()?, "reset": true}));
        }
        let (mut events, mut end) = (Vec::new(), at);
        if len > at {
            let mut f = File::open(&p).map_err(io(&p))?;
            f.seek(SeekFrom::Start(at)).map_err(io(&p))?;
            let mut buf = Vec::with_capacity((len - at) as usize);
            f.take(len - at).read_to_end(&mut buf).map_err(io(&p))?;
            for line in buf.split_inclusive(|b| *b == b'\n') {
                // The last line may still be on its way.
                if line.last() != Some(&b'\n') || events.len() == EVENT_BATCH {
                    break;
                }
                end += line.len() as u64;
                events.extend(serde_json::from_slice::<Value>(line).ok());
            }
        }
        Ok(json!({"events": events, "cursor": format!("{n}:{end}"), "reset": false}))
    }

    // Objects

    fn object_path(&self, sha: &str) -> Result<PathBuf, String> {
        if sha.len() != 64 || !sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err("invalid object id".into());
        }
        Ok(self.dir.join("objects").join(&sha[..2]).join(sha))
    }

    /// Store content once; equal content shares one file.
    pub(crate) fn put_object(&self, bytes: &[u8]) -> Result<String, String> {
        let sha = sha256_hex(bytes);
        let p = self.object_path(&sha)?;
        if !p.is_file() {
            let d = p.parent().unwrap_or(&self.dir);
            std::fs::create_dir_all(d).map_err(io(d))?;
            write_atomic(&p, bytes)?;
        }
        Ok(sha)
    }

    pub fn object(&self, sha: &str) -> Result<Vec<u8>, String> {
        let p = self.object_path(sha)?;
        std::fs::read(&p).map_err(io(&p))
    }

    // Records

    pub(crate) fn record_path(&self, folder: &str, id: &str, prefix: &str) -> Result<PathBuf, String> {
        valid_id(id, prefix)?;
        Ok(self.dir.join(folder).join(format!("{id}.json")))
    }

    /// Every readable record of a folder, oldest first. A damaged file does not hide the rest.
    pub(crate) fn records(&self, folder: &str, newest: usize) -> Vec<Value> {
        let mut names: Vec<PathBuf> = std::fs::read_dir(self.dir.join(folder))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        names.sort();
        names[names.len().saturating_sub(newest)..].iter().filter_map(|p| read_json(p).ok()).collect()
    }

    pub fn assets(&self) -> Vec<Value> {
        self.records("assets", usize::MAX)
    }

    pub fn asset(&self, id: &str) -> Result<Value, String> {
        read_json(&self.record_path("assets", id, "ast")?).map_err(|_| format!("unknown asset {id}"))
    }

    pub fn version(&self, id: &str) -> Result<Value, String> {
        read_json(&self.record_path("versions", id, "ver")?).map_err(|_| format!("unknown version {id}"))
    }

    /// Versions of one asset, oldest first.
    pub fn versions(&self, asset: &str) -> Vec<Value> {
        self.records("versions", usize::MAX).into_iter().filter(|v| v["asset"] == json!(asset)).collect()
    }

    /// Geometry report stored with a version.
    pub fn report(&self, version: &Value) -> Result<Value, String> {
        let sha = version["files"]["report"].as_str().ok_or("this version has no report")?;
        serde_json::from_slice(&self.object(sha)?).map_err(|e| e.to_string())
    }

    pub fn asset_of(&self, model: &str) -> Option<Value> {
        self.assets().into_iter().find(|a| a["model"] == json!(model))
    }

    /// Change the name or category shown to the user.
    pub fn update_asset(&self, id: &str, name: Option<&str>, category: Option<&str>) -> Result<Value, String> {
        let _lock = self.lock()?;
        let mut a = self.asset(id)?;
        for (key, value) in [("name", name), ("category", category)] {
            if let Some(v) = value.map(str::trim) {
                if v.chars().count() > 80 || v.chars().any(char::is_control) {
                    return Err(format!("{key}: at most 80 characters on one line"));
                }
                if key == "name" && v.is_empty() {
                    return Err("name cannot be empty".into());
                }
                a[key] = json!(v);
            }
        }
        a["modified"] = json!(rfc3339(millis()));
        write_json(&self.record_path("assets", id, "ast")?, &a)?;
        self.emit("asset.updated", json!({"asset": id, "version": a["current"]}), json!({"reason": "renamed"}))?;
        Ok(a)
    }

    /// Record a build. A build identical to the current version returns that version and
    /// `false`: rebuilding does not add noise to the history.
    pub fn record_version(&self, input: VersionInput) -> Result<(Value, bool), String> {
        // Also around the objects: emptying the trash removes those without a version.
        let lock = self.lock()?;
        let source = self.put_object(&input.source)?;
        let mut files = Map::new();
        for (k, bytes) in &input.files {
            files.insert(k.clone(), json!(self.put_object(bytes)?));
        }
        let mut imports = Vec::new();
        for (path, bytes) in &input.imports {
            imports.push(json!({"path": path, "object": self.put_object(bytes)?}));
        }
        if let Some(a) = self.asset_of(&input.model) {
            let same = |v: &Value| v["source"] == json!(source) && v["imports"] == json!(imports) && v["files"]["glb"] == files.get("glb").cloned().unwrap_or_default();
            let known = if input.aside {
                self.versions(a["id"].as_str().unwrap_or_default())
            } else {
                a["current"].as_str().and_then(|c| self.version(c).ok()).into_iter().collect()
            };
            if let Some(v) = known.into_iter().find(same) {
                return Ok((v, false));
            }
        }
        let mut body = input.extra;
        if let Some(before) = input.parent.as_ref().and_then(|p| self.object(self.version(p).ok()?["source"].as_str()?).ok()) {
            let diff = crate::knobs::changes(&String::from_utf8_lossy(&before), &String::from_utf8_lossy(&input.source));
            if diff.as_object().is_some_and(|d| !d.is_empty()) {
                body.insert("parameters".into(), diff);
            }
        }
        for (k, v) in [
            ("parent", json!(input.parent)),
            ("agent", input.agent.json()),
            ("operation", json!(input.operation)),
            ("source", json!(source)),
            ("imports", json!(imports)),
            ("files", json!(files)),
            ("triangles", input.report["triangles"].clone()),
            ("size_m", input.report["size_m"].clone()),
            ("validation", crate::findings(&input.report)),
        ] {
            body.insert(k.into(), v);
        }
        let mut aside = input.aside;
        if input.adjusts && !aside {
            let parent = self.version(input.parent.as_deref().unwrap_or_default())?;
            if self.asset(parent["asset"].as_str().unwrap_or_default())?["current"] == parent["id"] && self.untouched(&parent)? {
                write_atomic(&self.source_file(&input.model)?, &input.source)?;
            } else {
                aside = true;
                body.insert("conflict".into(), json!(true));
            }
        }
        Ok((self.append(&lock, &input.model, json!({"name": input.title}), body, aside)?, true))
    }

    /// Add a version whose objects are stored. `start` holds the first values of the asset,
    /// if this creates it. `aside` keeps the current version of an existing asset.
    pub(crate) fn append(&self, _lock: &File, model: &str, start: Value, mut v: Map<String, Value>, aside: bool) -> Result<Value, String> {
        let now = rfc3339(millis());
        let known = self.asset_of(model).or_else(|| self.deleted_asset_of(model));
        let created = known.is_none();
        let mut asset = known.unwrap_or_else(|| {
            let mut a = json!({"id": new_id("ast"), "name": "", "category": "", "model": model, "created": now,
                "modified": now, "current": null, "versions": 0, "origin": null, "locked": []});
            for (k, x) in start.as_object().into_iter().flatten() {
                a[k] = x.clone();
            }
            a
        });
        let id = new_id("ver");
        let number = asset["versions"].as_u64().unwrap_or(0) + 1;
        for (k, x) in [("id", json!(id)), ("asset", asset["id"].clone()), ("number", json!(number)), ("created", json!(now))] {
            v.insert(k.into(), x);
        }
        let v = Value::Object(v);
        // The version is complete on disk before anything points to it.
        write_json(&self.record_path("versions", &id, "ver")?, &v)?;
        if !aside || asset["current"].is_null() {
            asset["current"] = json!(id);
        }
        asset["versions"] = json!(number);
        asset["modified"] = json!(now);
        let asset_id = asset["id"].as_str().unwrap_or_default().to_string();
        write_json(&self.record_path("assets", &asset_id, "ast")?, &asset)?;
        self.revived(&asset_id)?;
        let refs = json!({"asset": asset_id, "version": id, "operation": v["operation"]});
        let kind = match () {
            _ if !v["variant"].is_null() => "asset.variant.created",
            _ if !created => "asset.updated",
            _ if !asset["origin"].is_null() => "asset.duplicated",
            _ => "asset.created",
        };
        self.emit(kind, refs.clone(), json!({"model": model, "number": number, "aside": aside}))?;
        self.emit("asset.validation.completed", refs, v["validation"].clone())?;
        Ok(v)
    }

    // Previews

    fn preview_path(&self, op: &str) -> Result<PathBuf, String> {
        valid_id(op, "op")?;
        Ok(self.dir.join("previews").join(format!("{op}.glb")))
    }

    pub(crate) fn put_preview(&self, op: &str, glb: &[u8]) -> Result<String, String> {
        write_atomic(&self.preview_path(op)?, glb)?;
        let mut old: Vec<PathBuf> = std::fs::read_dir(self.dir.join("previews"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "glb"))
            .collect();
        old.sort();
        for p in &old[..old.len().saturating_sub(PREVIEWS)] {
            let _ = std::fs::remove_file(p);
        }
        Ok(sha256_hex(glb))
    }

    pub fn preview(&self, op: &str) -> Result<Vec<u8>, String> {
        let p = self.preview_path(op)?;
        std::fs::read(&p).map_err(|_| "this preview is no longer stored".into())
    }

    pub(crate) fn clear_scratch(&self, dead: impl Fn(&str) -> bool) {
        for e in std::fs::read_dir(self.dir.join("tmp")).into_iter().flatten().flatten() {
            let id = e.file_name().to_string_lossy().into_owned();
            if valid_id(&id, "op").is_ok() && dead(&id) {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }

    // State

    /// Recent operations, oldest first. One whose process died shows as `interrupted`.
    pub fn operations(&self) -> Vec<Value> {
        self.records("operations", RECENT).into_iter().map(settle).collect()
    }

    /// The operation that built a revision of a guarded run.
    pub fn operation_of_revision(&self, revision: &str) -> Option<Value> {
        self.records("operations", usize::MAX).into_iter().rev().find(|o| o["revision"] == json!(revision))
    }

    /// Private folder for the outputs of one operation. The caller removes it.
    pub fn scratch(&self, op: &str) -> Result<PathBuf, String> {
        valid_id(op, "op")?;
        let d = self.dir.join("tmp").join(op);
        std::fs::create_dir_all(&d).map_err(io(&d))?;
        Ok(d)
    }

    /// Private folder for work that leaves no record. The caller removes it.
    pub fn scratch_once(&self) -> Result<PathBuf, String> {
        self.scratch(&new_id("op"))
    }

    pub fn agents(&self) -> Vec<Value> {
        self.records("agents", usize::MAX).into_iter().filter(live).collect()
    }

    /// Everything a reader needs, and the cursor to continue from. The cursor is taken
    /// first: an event may be seen twice, never missed.
    pub fn state(&self) -> Result<Value, String> {
        let cursor = self.cursor()?;
        let assets: Vec<Value> = self
            .assets()
            .into_iter()
            .map(|mut a| {
                let v = a["current"].as_str().and_then(|c| self.version(c).ok());
                a["version"] = json!(v);
                a
            })
            .collect();
        Ok(json!({"protocol": PROTOCOL, "cursor": cursor, "root": self.root.display().to_string(), "project": self.project()?,
            "assets": assets, "operations": self.operations(), "agents": self.agents(), "requests": self.requests()}))
    }

    /// Bytes used by the project store.
    pub fn disk_usage(&self) -> u64 {
        fn walk(d: &Path) -> u64 {
            std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| match e.metadata() {
                Ok(m) if m.is_dir() => walk(&e.path()),
                Ok(m) => m.len(),
                Err(_) => 0,
            }).sum()
        }
        walk(&self.dir)
    }
}
