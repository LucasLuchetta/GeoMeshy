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

/// Formats of other programs that the Studio can show.
const OUTSIDE: [&str; 5] = ["glb", "gltf", "obj", "stl", "fbx"];
/// What such a model may bring along.
const BESIDE: [&str; 6] = ["bin", "mtl", "png", "jpg", "jpeg", "webp"];
/// The whole file goes to the interface.
const LARGEST_OUTSIDE: u64 = 512 << 20;

fn extension(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// Model files of a project, as `{path, built}`. `built` is a GLB from an earlier
/// `geomeshy build`, in the default `out` folder next to the model. Models of other
/// programs have `modified` instead.
pub fn discover(store: &Store) -> Vec<Value> {
    let (mut found, mut outside) = walk(store.root());
    found.sort();
    outside.sort();
    let outside = outside.into_iter().filter_map(|p| {
        let time = std::fs::metadata(&p).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        Some(json!({"path": store.relative(&p).ok()?, "built": null, "modified": time}))
    });
    found
        .into_iter()
        .filter_map(|p| {
            let rel = store.relative(&p).ok()?;
            let glb = p.with_file_name("out").join(format!("{}.glb", p.file_stem()?.to_string_lossy()));
            let built = glb.is_file().then(|| store.relative(&glb).ok()).flatten();
            Some(json!({"path": rel, "built": built}))
        })
        .chain(outside)
        .collect()
}

/// Every subfolder, however deep. The nearest ones come first, so a limit cuts the deepest.
fn walk(root: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut out, mut outside) = (Vec::new(), Vec::new());
    let mut todo = VecDeque::from([root.to_path_buf()]);
    let mut folders = 1;
    while let Some(dir) = todo.pop_front() {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if out.len() >= MOST {
                return (out, outside);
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
            } else if t.is_file() && outside.len() < MOST && OUTSIDE.contains(&extension(&e.path()).as_str()) {
                outside.push(e.path());
            }
        }
    }
    (out, outside)
}

/// A model of another program, or a file one uses.
pub fn outside_file(store: &Store, path: &str) -> Result<Vec<u8>, String> {
    let p = scoped(store.root(), path)?;
    let x = extension(&p);
    if !OUTSIDE.contains(&x.as_str()) && !BESIDE.contains(&x.as_str()) {
        return Err(format!("{path}: not a model or a texture"));
    }
    let size = std::fs::metadata(&p).map_err(|e| format!("{path}: {e}"))?.len();
    if size > LARGEST_OUTSIDE {
        return Err(format!("{path}: larger than {} MB", LARGEST_OUTSIDE >> 20));
    }
    std::fs::read(&p).map_err(|e| format!("{path}: {e}"))
}

/// Where the files a model names are. Models often hold a path of the computer that made
/// them, so the name alone is also looked for next to the model and in the usual folders.
/// Letter case does not matter. Nothing outside the project is found.
pub fn beside(store: &Store, model: &str, names: &[String]) -> Value {
    let dir = model.rsplit_once('/').map_or("", |p| p.0);
    let stem = Path::new(model).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let look = |folder: &str, name: &str| -> Option<String> {
        // `..` is fine while it stays in the project.
        let mut at: Vec<&str> = Vec::new();
        for part in dir.split('/').chain(folder.split('/')).filter(|p| !p.is_empty() && *p != ".") {
            if part == ".." { at.pop()?; } else { at.push(part) }
        }
        let mut hit = store.root().to_path_buf();
        for part in at.into_iter().chain([name]) {
            let exact = hit.join(part);
            hit = if exact.exists() { exact } else { std::fs::read_dir(&hit).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(part))?.path() };
        }
        let rel = store.relative(&hit).ok()?;
        (hit.is_file() && BESIDE.contains(&extension(&hit).as_str())).then_some(rel)
    };
    let find = |raw: &str| {
        let clean = raw.replace('\\', "/");
        let (folder, name) = clean.rsplit_once('/').unwrap_or(("", &clean));
        let whole = !folder.starts_with('/') && !folder.contains(':');
        let bake = format!("{stem}.fbm");
        whole.then(|| look(folder, name)).flatten().or_else(|| ["", "textures", &bake, "../textures"].iter().find_map(|f| look(f, name)))
    };
    let all = names.iter().map(|n| (n.clone(), json!(find(n).or_else(|| find(&percent(n))))));
    Value::Object(all.collect())
}

/// `a%20b` as glTF writes it.
fn percent(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| b.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        out.push(hex.unwrap_or(b[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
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
    complete_imports(store, model, source, Vec::new())
}

/// [`imports`], starting from the modules a build is known to have read. Their content is
/// kept; the scan adds what they or the source name but the build did not reach, such as
/// an import in a branch that another value would take.
pub fn complete_imports(store: &Store, model: &str, source: &[u8], captured: Vec<(String, Vec<u8>)>) -> Vec<(String, Vec<u8>)> {
    let base = model.rsplit_once('/').map_or("", |p| p.0);
    let mut seen: BTreeSet<String> = captured.iter().map(|c| c.0.clone()).collect();
    let mut todo = vec![String::from_utf8_lossy(source).into_owned()];
    todo.extend(captured.iter().map(|c| String::from_utf8_lossy(&c.1).into_owned()));
    let mut out = captured;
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
