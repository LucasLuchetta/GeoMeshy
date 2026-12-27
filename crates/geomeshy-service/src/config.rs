//! Recent projects and permissions. They live in the user's configuration folder, not in
//! the project: an agent that can write project files must not be able to grant itself more.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use geomeshy_project::{read_json, write_json, Store};
use serde_json::{json, Value};

const RECENT: usize = 12;
/// Everything the user can grant. Reading is implied by opening the project.
const PERMISSIONS: [&str; 1] = ["build"];

pub(crate) struct Config {
    file: Option<PathBuf>,
    data: Mutex<Value>,
}

pub(crate) fn default_dir() -> Option<PathBuf> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(d) = var("GEOMESHY_CONFIG_DIR") {
        return Some(d);
    }
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))
    };
    base.map(|b| b.join("geomeshy"))
}

impl Config {
    pub fn load(dir: Option<PathBuf>) -> Config {
        let file = dir.map(|d| d.join("studio.json"));
        let data = file.as_deref().and_then(|f| read_json(f).ok()).filter(Value::is_object).unwrap_or(json!({}));
        Config { file, data: Mutex::new(data) }
    }

    fn change(&self, f: impl FnOnce(&mut Value)) -> Result<(), String> {
        let mut d = self.data.lock().unwrap_or_else(|e| e.into_inner());
        // Another Studio may have written since; keep its changes.
        if let Some(now) = self.file.as_deref().and_then(|f| read_json(f).ok()).filter(Value::is_object) {
            *d = now;
        }
        f(&mut d);
        let Some(file) = &self.file else { return Ok(()) };
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        write_json(file, &d)
    }

    pub fn recent(&self) -> Value {
        let d = self.data.lock().unwrap_or_else(|e| e.into_inner());
        let list = d["recent"].as_array().cloned().unwrap_or_default();
        json!(list
            .into_iter()
            .map(|mut r| {
                r["exists"] = json!(Store::exists(Path::new(r["root"].as_str().unwrap_or_default())));
                r
            })
            .collect::<Vec<_>>())
    }

    pub fn remember(&self, root: &Path, name: &str) -> Result<(), String> {
        let root = root.display().to_string();
        self.change(|d| {
            let mut list = d["recent"].as_array().cloned().unwrap_or_default();
            list.retain(|r| r["root"] != json!(root));
            list.insert(0, json!({"root": root, "name": name}));
            list.truncate(RECENT);
            d["recent"] = json!(list);
        })
    }

    pub fn forget(&self, root: &str) -> Result<(), String> {
        self.change(|d| {
            if let Some(l) = d["recent"].as_array_mut() {
                l.retain(|r| r["root"] != json!(root));
            }
            if let Some(p) = d["permissions"].as_object_mut() {
                p.remove(root);
            }
        })
    }

    pub fn permissions(&self, root: &Path) -> Value {
        let d = self.data.lock().unwrap_or_else(|e| e.into_inner());
        let p = &d["permissions"][root.display().to_string()];
        PERMISSIONS.iter().map(|k| (k.to_string(), json!(p[*k] == json!(true)))).collect::<serde_json::Map<_, _>>().into()
    }

    pub fn permit(&self, root: &Path, permission: &str, allow: bool) -> Result<(), String> {
        if !PERMISSIONS.contains(&permission) {
            return Err(format!("unknown permission {permission}"));
        }
        self.change(|d| d["permissions"][root.display().to_string()][permission] = json!(allow))
    }
}
