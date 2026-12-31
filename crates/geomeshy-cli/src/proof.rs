//! `prove` and `verify`: a record of what a command made, and whether it makes the same again.
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use geomeshy_project::sha256_hex;
use serde_json::{json, Value};

type Result<T> = std::result::Result<T, String>;

/// Commands whose files depend only on what they read. `beauty` needs a browser.
const COMMANDS: [&str; 10] = ["build", "render", "look", "photo", "turntable", "vary", "stage", "film", "skin", "bake"];
/// Options that name a file to read.
const READS: [&str; 1] = ["hdri"];
/// Set while `verify` runs a command, so that a build does not become a version of the project.
pub const QUIET: &str = "GEOMESHY_VERIFYING";
const MOST: usize = 100_000;

/// A path of a proof: below the folder it is used in, with `/`.
fn inside(p: &str) -> Result<PathBuf> {
    let path = Path::new(p);
    let plain = !p.is_empty() && !p.contains(['\\', ':']) && path.components().all(|c| matches!(c, Component::Normal(_)));
    if plain { Ok(path.to_path_buf()) } else { Err(format!("proof: \"{p}\" must be a path below the current folder")) }
}

/// `p` as seen from `root`, both existing.
fn below(root: &Path, p: &Path) -> Result<String> {
    let full = p.canonicalize().map_err(|e| format!("{}: {e}", p.display()))?;
    let rel = full.strip_prefix(root).map_err(|_| format!("prove: {} is outside the current folder; run it from a folder that holds every file", p.display()))?;
    Ok(rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))
}

fn read(p: &Path) -> Result<Vec<u8>> {
    std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))
}

/// Times are the only part of a report that changes from run to run.
fn untimed(v: &mut Value) {
    match v {
        Value::Object(m) => {
            m.retain(|k, _| !["seconds", "build_seconds"].contains(&k.as_str()));
            m.values_mut().for_each(untimed);
        }
        Value::Array(a) => a.iter_mut().for_each(untimed),
        _ => {}
    }
}

fn hash(name: &str, bytes: &[u8]) -> String {
    if name.ends_with(".json") {
        if let Ok(mut v) = serde_json::from_slice::<Value>(bytes) {
            untimed(&mut v);
            return sha256_hex(v.to_string().as_bytes());
        }
    }
    sha256_hex(bytes)
}

/// Every file below a folder, by its path in it.
fn files(dir: &Path) -> Result<BTreeMap<String, String>> {
    let (mut out, mut todo) = (BTreeMap::new(), vec![(dir.to_path_buf(), String::new())]);
    while let Some((d, at)) = todo.pop() {
        for e in std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))? {
            let e = e.map_err(|e| e.to_string())?;
            let name = format!("{at}{}", e.file_name().to_string_lossy());
            if e.file_type().map_err(|e| e.to_string())?.is_dir() {
                todo.push((e.path(), format!("{name}/")));
            } else {
                out.insert(name.clone(), hash(&name, &read(&e.path())?));
            }
            if out.len() > MOST {
                return Err("proof: too many files".into());
            }
        }
    }
    Ok(out)
}

/// The model and the modules it imports, which are looked up from the folder of the model.
/// Only names written as text are seen; others still show as a different result.
fn sources(root: &Path, model: &str) -> Result<BTreeMap<String, String>> {
    let base = Path::new(model).parent().unwrap_or(Path::new("")).to_path_buf();
    let (mut out, mut todo) = (BTreeMap::new(), vec![model.to_string()]);
    while let Some(p) = todo.pop() {
        if out.contains_key(&p) {
            continue;
        }
        let bytes = read(&root.join(&p))?;
        let text = String::from_utf8_lossy(&bytes);
        for part in text.split("import").skip(1) {
            let Some(name) = part.trim_start().strip_prefix('"').and_then(|r| r.split_once('"')).map(|r| r.0) else { continue };
            let file = root.join(&base).join(format!("{name}.rhai"));
            if file.is_file() {
                todo.push(below(root, &file)?);
            }
        }
        out.insert(p, sha256_hex(&bytes));
    }
    Ok(out)
}

/// A new folder of our own, removed at the end.
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Result<Scratch> {
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("geomeshy-proof-{}-{at}", std::process::id()));
        std::fs::create_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Scratch(dir))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn engine() -> Result<Value> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(json!({ "version": env!("CARGO_PKG_VERSION"), "sha256": sha256_hex(&read(&exe)?), "system": format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH) }))
}

/// Run a command with its files in `dir`. A failed check of the model is an exit code of 1.
fn run(root: &Path, command: &str, args: &[String], name: &str, dir: &Path, quiet: bool) -> Result<bool> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut c = Command::new(exe);
    c.arg(command).args(args).arg("--out").arg(dir.join(name)).current_dir(root).stdin(Stdio::null()).stdout(Stdio::null());
    if quiet {
        c.env(QUIET, "1");
    }
    match c.status().map_err(|e| e.to_string())?.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!("{command} failed")),
    }
}

/// `prove <proof.json> <command> <arguments...>`
pub fn prove(raw: &[String]) -> Result<Value> {
    let [proof, command, rest @ ..] = raw else { return Err("prove: geomeshy prove <proof.json> <command> <model> -o <file> ...".into()) };
    if !proof.ends_with(".json") {
        return Err("prove: the first argument is the .json file to write".into());
    }
    if !COMMANDS.contains(&command.as_str()) {
        return Err(format!("prove: give one of {}", COMMANDS.join(", ")));
    }
    let root = std::env::current_dir().and_then(|d| d.canonicalize()).map_err(|e| e.to_string())?;
    let (mut args, mut out, mut model) = (Vec::new(), None, None);
    let mut inputs = BTreeMap::new();
    let mut it = rest.iter();
    let switches = super::switches(command);
    while let Some(a) = it.next() {
        let Some(flag) = a.strip_prefix("--").or((a == "-o").then_some("out")) else {
            if model.is_some() {
                return Err("prove: one model at a time".into());
            }
            let m = below(&root, Path::new(a))?;
            inputs.extend(sources(&root, &m)?);
            args.push(m.clone());
            model = Some(m);
            continue;
        };
        let (flag, joined) = flag.split_once('=').map_or((flag, None), |(f, v)| (f, Some(v.to_string())));
        if switches.contains(&flag) {
            args.push(format!("--{flag}"));
            continue;
        }
        let v = joined.or_else(|| it.next().cloned()).ok_or(format!("--{flag} needs a value"))?;
        if flag == "out" {
            out = Some(PathBuf::from(v));
        } else if READS.contains(&flag) {
            let p = below(&root, Path::new(&v))?;
            inputs.insert(p.clone(), sha256_hex(&read(&root.join(&p))?));
            args.push(format!("--{flag}={p}"));
        } else {
            args.push(format!("--{flag}={v}"));
        }
    }
    if model.is_none() {
        return Err("prove: give a model file".into());
    }
    let out = out.ok_or("prove: say where the files go with -o")?;
    if command == "film" && out.extension().is_some() {
        return Err("prove: the bytes of an MP4 depend on ffmpeg; give a folder, which gets PNG frames".into());
    }
    let name = out.file_name().and_then(|n| n.to_str()).ok_or("prove: -o needs a file or folder name")?.to_string();
    let to = out.parent().unwrap_or(Path::new("")).to_path_buf();
    let dir = Scratch::new()?;
    let checks = run(&root, command, &args, &name, &dir.0, false)?;
    let made = files(&dir.0)?;
    if made.is_empty() {
        return Err("prove: the command wrote no file".into());
    }
    for f in made.keys() {
        let p = to.join(f);
        std::fs::create_dir_all(p.parent().unwrap_or(Path::new(""))).and_then(|_| std::fs::copy(dir.0.join(f), &p)).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    let folder = if to.as_os_str().is_empty() { String::new() } else { below(&root, &to)? };
    let record = json!({ "geomeshy_proof": 1, "engine": engine()?, "command": command, "arguments": args, "output": name, "folder": folder, "checks": checks, "inputs": inputs, "files": made });
    std::fs::write(proof, format!("{record:#}\n")).map_err(|e| format!("{proof}: {e}"))?;
    Ok(json!({ "proof": proof, "files": made.keys().map(|f| if folder.is_empty() { f.clone() } else { format!("{folder}/{f}") }).collect::<Vec<_>>(), "checks": checks }))
}

/// `verify <proof.json>`, in the folder where `prove` ran.
pub fn verify(proof: &str) -> Result<Value> {
    let v: Value = serde_json::from_slice(&read(Path::new(proof))?).map_err(|e| format!("{proof}: {e}"))?;
    if v["geomeshy_proof"] != json!(1) {
        return Err(format!("{proof}: not a proof of this version of geomeshy"));
    }
    let bad = || format!("{proof}: the proof is damaged");
    let root = std::env::current_dir().and_then(|d| d.canonicalize()).map_err(|e| e.to_string())?;
    // The file may come from anyone: only known commands, and only paths below this folder.
    let command = v["command"].as_str().filter(|c| COMMANDS.contains(c)).ok_or_else(bad)?;
    let args: Vec<String> = v["arguments"].as_array().ok_or_else(bad)?.iter().map(|a| a.as_str().map(String::from)).collect::<Option<_>>().ok_or_else(bad)?;
    for a in &args {
        match a.strip_prefix("--") {
            Some(f) => {
                let (flag, value) = f.split_once('=').map_or((f, None), |(f, v)| (f, Some(v)));
                if flag == "out" || (value.is_none() && !super::switches(command).contains(&flag)) {
                    return Err(bad());
                }
                if READS.contains(&flag) {
                    inside(value.unwrap_or(""))?;
                }
            }
            None if a.starts_with('-') => return Err(bad()),
            None => drop(inside(a)?),
        }
    }
    let list = |k: &str| -> Result<BTreeMap<String, String>> {
        let m = v[k].as_object().ok_or_else(bad)?;
        m.iter().map(|(p, h)| inside(p).and_then(|_| Ok((p.clone(), h.as_str().ok_or_else(bad)?.to_string())))).collect()
    };
    let (inputs, want) = (list("inputs")?, list("files")?);
    let name = v["output"].as_str().filter(|n| inside(n).is_ok_and(|p| p.components().count() == 1)).ok_or_else(bad)?;
    let folder = match v["folder"].as_str().ok_or_else(bad)? {
        "" => PathBuf::new(),
        f => inside(f)?,
    };
    let changed: Vec<&String> = inputs.iter().filter(|(p, h)| std::fs::read(root.join(p)).map_or(true, |b| sha256_hex(&b) != **h)).map(|x| x.0).collect();
    // Files that were moved away or deleted are not needed: the command makes them again.
    let state = |p: &String, h: &String| match std::fs::read(root.join(&folder).join(p)) {
        Ok(b) if hash(p, &b) == *h => "same",
        Ok(_) => "different",
        Err(_) => "not here",
    };
    let kept: BTreeMap<&String, &str> = want.iter().map(|(p, h)| (p, state(p, h))).collect();
    let now = engine()?;
    let mut notes = Vec::new();
    for (k, what) in [("system", "another kind of computer; the last bits of sine and cosine may differ there"), ("version", "another version of geomeshy")] {
        if v["engine"][k] != now[k] {
            notes.push(format!("made on {what}: {} then, {} now", v["engine"][k], now[k]));
        }
    }
    if notes.is_empty() && v["engine"]["sha256"] != now["sha256"] {
        notes.push("made by another build of the same version".into());
    }
    if !changed.is_empty() {
        return Ok(json!({ "ok": false, "changed_inputs": changed, "files": kept, "again": Value::Null, "notes": notes, "reading": "the sources are not those of the proof, so nothing was run" }));
    }
    let dir = Scratch::new()?;
    let checks = run(&root, command, &args, name, &dir.0, true)?;
    let made = files(&dir.0)?;
    let names: std::collections::BTreeSet<&String> = want.keys().chain(made.keys()).collect();
    let again: BTreeMap<&String, &str> = names
        .into_iter()
        .map(|p| (p, match (want.get(p), made.get(p)) {
            (Some(a), Some(b)) if a == b => "same",
            (Some(_), Some(_)) => "different",
            (Some(_), None) => "not made",
            _ => "new",
        }))
        .collect();
    let ok = again.values().all(|s| *s == "same") && kept.values().all(|s| *s != "different") && v["checks"] == json!(checks);
    Ok(json!({ "ok": ok, "changed_inputs": changed, "files": kept, "again": again, "notes": notes }))
}
