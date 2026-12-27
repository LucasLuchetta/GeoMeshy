//! Find model files and what they import, without running them.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use crate::files::scoped;
use crate::store::Store;

const DEPTH: usize = 6;
const MOST: usize = 2000;
const LARGEST: u64 = 2 << 20;
const SKIP: [&str; 5] = ["target", "node_modules", "out", "dist", "build"];

/// Model files of a project, as `{path, built}`. `built` is a GLB from an earlier
/// `geomeshy build`, in the default `out` folder next to the model.
pub fn discover(store: &Store) -> Vec<Value> {
    let mut found = Vec::new();
    walk(store.root(), DEPTH, &mut found);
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

fn walk(dir: &Path, depth: usize, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if out.len() >= MOST {
            return;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        // Links are not followed: they may loop or leave the project.
        let Ok(t) = e.file_type() else { continue };
        if name.starts_with('.') {
            continue;
        }
        if t.is_dir() {
            if depth > 0 && !SKIP.contains(&name.as_str()) {
                walk(&e.path(), depth - 1, out);
            }
        } else if t.is_file() && e.metadata().is_ok_and(|m| m.len() <= LARGEST) {
            let model = match e.path().extension().and_then(|x| x.to_str()) {
                Some("geo") => true,
                Some("rhai") => std::fs::read_to_string(e.path()).is_ok_and(|s| {
                    s.lines().any(|l| l.trim_start().starts_with("fn build()"))
                }),
                _ => false,
            };
            if model {
                out.push(e.path());
            }
        }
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
