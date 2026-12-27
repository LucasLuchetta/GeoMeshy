//! Find model files and what they import, without running them.

use std::collections::{BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::files::scoped;
use crate::store::Store;

/// Folders read in one search, so that opening a whole disk still answers.
const FOLDERS: usize = 20_000;
const MOST: usize = 2000;
const LARGEST: u64 = 2 << 20;
const SKIP: [&str; 5] = ["target", "node_modules", "out", "dist", "build"];

/// Model files of a project, as `{path, built}`. `built` is a GLB from an earlier
/// `geomeshy build`, in the default `out` folder next to the model.
pub fn discover(store: &Store) -> Vec<Value> {
    let mut found = walk(store.root());
    found.sort();
    found
        .into_iter()
        .filter_map(|p| {
            let rel = store.relative(&p).ok()?;
            let glb = p.with_file_name("out").join(format!("{}.glb", p.file_stem()?.to_string_lossy()));
            let built = glb.is_file().then(|| store.relative(&glb).ok()).flatten();
            Some(json!({"path": rel, "built": built}))
        })
        .collect()
}

/// Every subfolder, however deep. The nearest ones come first, so a limit cuts the deepest.
fn walk(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut todo = VecDeque::from([root.to_path_buf()]);
    let mut folders = 1;
    while let Some(dir) = todo.pop_front() {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if out.len() >= MOST {
                return out;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            // Links are not followed: they may loop or leave the project.
            let Ok(t) = e.file_type() else { continue };
            if name.starts_with('.') {
                continue;
            }
            if t.is_dir() {
                if folders < FOLDERS && !SKIP.contains(&name.as_str()) {
                    folders += 1;
                    todo.push_back(e.path());
                }
            } else if t.is_file() && e.metadata().is_ok_and(|m| m.len() <= LARGEST) && is_model(&e.path()) {
                out.push(e.path());
            }
        }
    }
    out
}

fn is_model(p: &Path) -> bool {
    match p.extension().and_then(|x| x.to_str()) {
        Some("geo") => true,
        Some("rhai") => std::fs::read_to_string(p).is_ok_and(|s| s.lines().any(|l| l.trim_start().starts_with("fn build()"))),
        _ => false,
    }
}

/// Files a Rhai source reaches through `import "name"`, transitively, as project-relative
/// path and content. Only literal names are seen; the engine resolves every import from
/// the folder of the main model.
pub fn imports(store: &Store, model: &str, source: &[u8]) -> Vec<(String, Vec<u8>)> {
    let base = model.rsplit_once('/').map_or("", |p| p.0);
    let mut seen = BTreeSet::new();
    let mut todo = vec![String::from_utf8_lossy(source).into_owned()];
    let mut out = Vec::new();
    while let Some(text) = todo.pop() {
        for line in text.lines() {
            let Some(name) = line
                .trim_start()
                .strip_prefix("import")
                .and_then(|r| r.trim_start().strip_prefix('"'))
                .and_then(|r| r.split_once('"'))
                .map(|r| r.0)
            else {
                continue;
            };
            let rel = if base.is_empty() { format!("{name}.rhai") } else { format!("{base}/{name}.rhai") };
            if !seen.insert(rel.clone()) {
                continue;
            }
            if let Ok(bytes) = scoped(store.root(), &rel).and_then(|p| std::fs::read(p).map_err(|e| e.to_string())) {
                todo.push(String::from_utf8_lossy(&bytes).into_owned());
                out.push((rel, bytes));
            }
        }
    }
    out.sort();
    out
}
