//! Quality report and export of a stored version, with one profile for each destination.
//!
//! A profile changes real things: which files are written, how they are named, what is put
//! inside the GLB, and which rules the destination adds. Nothing here talks to an engine.

use std::path::Path;

use geomeshy_export::{audit::audit, pack_glb, unpack_glb};
use geomeshy_project::{scoped, sha256_hex, write_atomic, Actor, Operation, Store};
use serde_json::{json, Value};

use crate::{stem, tracked};

pub const PROFILES: [&str; 7] = ["glb", "gltf", "obj", "stl", "godot", "unity", "unreal"];

/// Profiles made from the mesh, which means that the script runs again.
pub fn needs_build(profile: &str) -> bool {
    matches!(profile, "obj" | "stl")
}

fn check(id: &str, items: Vec<Value>, applies: bool) -> Value {
    let level = ["error", "warning", "info"].into_iter().find(|l| items.iter().any(|i| i["level"] == json!(l)));
    json!({"id": id, "level": if applies { level.unwrap_or("ok") } else { "na" }, "items": items})
}
fn item(level: &str, code: &str, data: Value) -> Value {
    json!({"level": level, "code": code, "data": data})
}

fn files(v: &Value, prefix: &str) -> Vec<(String, String)> {
    let mut f: Vec<(String, String)> =
        v["files"].as_object().into_iter().flatten().filter(|(k, _)| k.starts_with(prefix)).filter_map(|(k, x)| Some((k.clone(), x.as_str()?.to_string()))).collect();
    f.sort();
    f
}

fn object(store: &Store, v: &Value, key: &str) -> Result<Vec<u8>, String> {
    store.object(v["files"][key].as_str().ok_or_else(|| format!("this version has no {key}"))?)
}

/// Everything known about a version: what the build measured, and what is in its files.
pub fn quality(store: &Store, version: &str) -> Result<Value, String> {
    let v = store.version(version)?;
    let mut r = audit(&object(store, &v, "glb")?);
    let (mut topology, mut size) = (Vec::new(), Vec::new());
    for i in v["validation"]["items"].as_array().into_iter().flatten() {
        match i["code"].as_str() {
            // The file check counts these with the precision an engine sees.
            Some("degenerate_tris") => {}
            Some("expectation_failed" | "no_expectations") => size.push(i.clone()),
            _ => topology.push(i.clone()),
        }
    }
    let longest = r["facts"]["mesh_size"].as_array().into_iter().flatten().filter_map(Value::as_f64).fold(0.0, f64::max);
    if longest > 0.0 && !(0.01..=1000.0).contains(&longest) {
        size.push(item("warning", "unusual_size", json!(longest)));
    }
    let mut extra = vec![check("topology", topology, true), check("dimensions", size, true)];
    let mut lods = Vec::new();
    let levels = files(&v, "lod");
    let mut before = r["facts"]["triangles"].as_u64().unwrap_or(0);
    let mut counts = Vec::new();
    for (key, sha) in &levels {
        let a = audit(&store.object(sha)?);
        let n = a["facts"]["triangles"].as_u64().unwrap_or(0);
        if a["ok"] != json!(true) {
            lods.push(item("error", "damaged_file", json!(key)));
        }
        if n >= before {
            lods.push(item("warning", "lod_not_lighter", json!(key)));
        }
        before = n;
        counts.push(n);
    }
    extra.push(check("lods", lods, !levels.is_empty()));
    let mut collision = Vec::new();
    let has = v["files"]["collision"].is_string();
    if has {
        let a = audit(&object(store, &v, "collision")?);
        let n = a["facts"]["triangles"].as_u64().unwrap_or(0);
        if a["ok"] != json!(true) {
            collision.push(item("error", "damaged_file", json!("collision")));
        }
        if n > r["facts"]["triangles"].as_u64().unwrap_or(0) {
            collision.push(item("warning", "collision_heavy", json!(n)));
        }
        r["facts"]["collision_triangles"] = json!(n);
    }
    extra.push(check("collision", collision, has));
    r["facts"]["lods"] = json!(counts);
    if let Some(c) = r["checks"].as_array_mut() {
        c.splice(1..1, extra);
    }
    let has = |l: &str| r["checks"].as_array().into_iter().flatten().any(|c| c["level"] == json!(l));
    let state = if has("error") { "failed" } else if has("warning") { "warnings" } else { "passed" };
    r["ok"] = json!(state != "failed");
    r["state"] = json!(state);
    r["version"] = v["id"].clone();
    Ok(r)
}

/// What a destination adds to the report.
fn rules(profile: &str, facts: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    let colors = facts["vertex_colors"] == json!(true) && facts["images"] == json!(0);
    let lods = facts["lods"].as_array().is_some_and(|l| !l.is_empty());
    let collision = facts["collision_triangles"].is_u64();
    match profile {
        "godot" => {
            if collision {
                out.push(item("info", "godot_collision", json!(null)));
            }
            if lods {
                out.push(item("info", "godot_lods", json!(null)));
            }
        }
        "unity" => out.push(item("info", "unity_package", json!(null))),
        "unreal" if colors => out.push(item("warning", "unreal_vertex_colors", json!(null))),
        "obj" | "stl" => {
            if facts["joints"].as_u64().unwrap_or(0) > 0 || facts["clips"].as_array().is_some_and(|c| !c.is_empty()) {
                out.push(item("warning", "no_animation", json!(null)));
            }
            if profile == "stl" {
                out.push(item("info", "stl_plain", json!(null)));
            }
        }
        _ => {}
    }
    if matches!(profile, "unity" | "unreal") && (lods || collision) {
        out.push(item("info", "separate_files", json!(null)));
    }
    out
}

/// Move every index of `v` that points into `lists` by the length they already have.
fn shift(v: &mut Value, base: &dyn Fn(&str) -> u64) {
    let add = |x: &mut Value, k: &str| {
        if let Some(n) = x.as_u64() {
            *x = json!(n + base(k));
        }
    };
    for a in v["accessors"].as_array_mut().into_iter().flatten() {
        if let Some(x) = a.get_mut("bufferView") {
            add(x, "bufferViews");
        }
    }
    for p in v["meshes"].as_array_mut().into_iter().flatten().flat_map(|m| m["primitives"].as_array_mut().into_iter().flatten()) {
        if let Some(x) = p.get_mut("indices") {
            add(x, "accessors");
        }
        for (_, x) in p["attributes"].as_object_mut().into_iter().flatten() {
            add(x, "accessors");
        }
        // A collider is never drawn.
        p.as_object_mut().map(|p| p.remove("material"));
    }
    for n in v["nodes"].as_array_mut().into_iter().flatten() {
        if let Some(x) = n.get_mut("mesh") {
            add(x, "meshes");
        }
        for c in n.get_mut("children").and_then(Value::as_array_mut).into_iter().flatten() {
            add(c, "nodes");
        }
    }
}

/// `main` with the meshes of `other` as extra nodes. Godot makes a collider of a node whose
/// name ends in `-colonly` and does not draw it.
fn with_collider(main: &[u8], other: &[u8], name: &str) -> Result<Vec<u8>, String> {
    let (mut a, mut bin) = unpack_glb(main).map_err(|e| e.to_string())?;
    let (mut b, extra) = unpack_glb(other).map_err(|e| e.to_string())?;
    bin.resize(bin.len().next_multiple_of(4), 0);
    let len = |k: &str| a[k].as_array().map_or(0, Vec::len) as u64;
    let bases: Vec<(&str, u64)> = ["bufferViews", "accessors", "meshes", "nodes"].iter().map(|k| (*k, len(k))).collect();
    shift(&mut b, &|k| bases.iter().find(|x| x.0 == k).map_or(0, |x| x.1));
    for v in b["bufferViews"].as_array_mut().into_iter().flatten() {
        v["byteOffset"] = json!(v["byteOffset"].as_u64().unwrap_or(0) + bin.len() as u64);
    }
    for (i, n) in b["nodes"].as_array_mut().into_iter().flatten().enumerate() {
        n["name"] = json!(if i == 0 { format!("{name}-colonly") } else { format!("{name}{i}-colonly") });
    }
    bin.extend(extra);
    for (k, _) in &bases {
        let more = b[*k].as_array().cloned().unwrap_or_default();
        match a[*k].as_array_mut() {
            Some(l) => l.extend(more),
            None => a[*k] = json!(more),
        }
    }
    let first = bases[3].1;
    let scene = |v: &Value| v["scene"].as_u64().unwrap_or(0) as usize;
    let roots: Vec<Value> = b["scenes"][scene(&b)]["nodes"].as_array().into_iter().flatten().filter_map(Value::as_u64).map(|n| json!(n + first)).collect();
    let s = scene(&a);
    a["scenes"][s]["nodes"].as_array_mut().ok_or("the GLB has no scene")?.extend(roots);
    Ok(pack_glb(a, bin))
}

/// `.gltf` with its buffer and images as separate files.
fn split(glb: &[u8], name: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let (mut j, bin) = unpack_glb(glb).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    let views = j["bufferViews"].clone();
    for (i, img) in j.get_mut("images").and_then(Value::as_array_mut).into_iter().flatten().enumerate() {
        let Some(v) = img["bufferView"].as_u64().map(|v| &views[v as usize]) else { continue };
        let from = v["byteOffset"].as_u64().unwrap_or(0) as usize;
        let bytes = bin.get(from..from + v["byteLength"].as_u64().unwrap_or(0) as usize).ok_or("damaged image")?.to_vec();
        let file = format!("{name}_{i}.{}", if img["mimeType"] == json!("image/jpeg") { "jpg" } else { "png" });
        if let Some(o) = img.as_object_mut() {
            o.remove("bufferView");
            // `uri` and `mimeType` may stay together; `bufferView` may not.
            o.insert("uri".into(), json!(file));
        }
        out.push((file, bytes));
    }
    j["buffers"][0]["uri"] = json!(uri(&format!("{name}.bin")));
    out.push((format!("{name}.bin"), bin));
    out.insert(0, (format!("{name}.gltf"), serde_json::to_vec_pretty(&j).map_err(|e| e.to_string())?));
    Ok(out)
}

/// Relative reference to a file: everything but plain characters is escaped.
fn uri(name: &str) -> String {
    name.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub struct Export<'a> {
    pub version: &'a str,
    pub profile: &'a str,
    /// Folder inside the project. `None` is `exports/<model>/<profile>`.
    pub folder: Option<&'a str>,
    /// Replace files that exist and are different.
    pub overwrite: bool,
    /// Write files although a check found errors.
    pub force: bool,
}

/// Write a version for a destination. Nothing is written when a check fails or a file would
/// be replaced: the answer then has `state` `failed` or `conflict`.
pub fn export(store: &Store, actor: &Actor, e: &Export, scratch: &Path) -> Result<Value, String> {
    if !PROFILES.contains(&e.profile) {
        return Err(format!("profile: one of {}", PROFILES.join(", ")));
    }
    let v = store.version(e.version)?;
    let asset = store.asset(v["asset"].as_str().unwrap_or_default())?;
    let model = asset["model"].as_str().unwrap_or_default();
    let name = stem(Path::new(model));
    let glb = object(store, &v, "glb")?;
    let mut report = quality(store, e.version)?;
    let rules = rules(e.profile, &report["facts"]);
    let id = e.profile;
    if let Some(c) = report["checks"].as_array_mut() {
        c.push(check("profile", rules, true));
    }
    let mut out: Vec<(String, Vec<u8>)> = match id {
        "gltf" => split(&glb, &name)?,
        "godot" if v["files"]["collision"].is_string() => vec![(format!("{name}.glb"), with_collider(&glb, &object(store, &v, "collision")?, &name)?)],
        "obj" | "stl" => {
            let mesh = tracked::stored_model(store, &v, scratch)?.mesh;
            vec![(format!("{name}.{id}"), if id == "obj" { geomeshy_export::to_obj(&mesh).into_bytes() } else { geomeshy_export::to_stl(&mesh) })]
        }
        _ => vec![(format!("{name}.glb"), glb)],
    };
    if matches!(id, "unity" | "unreal") {
        for (key, sha) in files(&v, "lod") {
            out.push((format!("{name}_LOD{}.glb", key.trim_start_matches("lod")), store.object(&sha)?));
        }
        if v["files"]["collision"].is_string() {
            out.push((format!("{name}_collision.glb"), object(store, &v, "collision")?));
        }
    }
    // Check what is written, not only what it was made from.
    if out[0].0.ends_with(".glb") && audit(&out[0].1)["ok"] != json!(true) && !e.force {
        report["ok"] = json!(false);
    }
    if report["ok"] != json!(true) && !e.force {
        return Ok(json!({"state": "failed", "profile": id, "report": report}));
    }
    let folder = e.folder.map(str::trim).filter(|f| !f.is_empty()).map_or_else(|| format!("exports/{name}/{id}"), |f| f.replace('\\', "/"));
    if folder.split('/').any(|c| c.eq_ignore_ascii_case(geomeshy_project::DIR)) {
        return Err("the .geomeshy folder is managed by GeoMeshy".into());
    }
    let mut targets = Vec::new();
    for (file, bytes) in &out {
        let rel = format!("{folder}/{file}");
        targets.push((rel.clone(), scoped(store.root(), &rel)?, bytes));
    }
    let clash: Vec<&String> = targets.iter().filter(|t| std::fs::read(&t.1).map_or(t.1.exists(), |old| sha256_hex(&old) != sha256_hex(t.2))).map(|t| &t.0).collect();
    if !clash.is_empty() && !e.overwrite {
        return Ok(json!({"state": "conflict", "profile": id, "files": clash, "report": report}));
    }
    let op = Operation::begin(store, actor, "export", Some(model))?;
    for (rel, path, bytes) in &targets {
        let done = path.parent().map_or(Ok(()), std::fs::create_dir_all).map_err(|e| e.to_string()).and_then(|()| write_atomic(path, bytes));
        if let Err(e) = done {
            op.fail(&format!("{rel}: {e}"));
            return Err(e);
        }
    }
    let written: Vec<Value> = targets.iter().map(|t| json!({"file": t.0, "bytes": t.2.len()})).collect();
    op.annotate("export", json!({"version": v["id"], "number": v["number"], "profile": id, "folder": folder, "files": written, "replaced": clash}));
    op.complete(v["asset"].as_str(), None);
    store.emit("asset.exported", json!({"asset": v["asset"], "version": v["id"]}), json!({"profile": id, "folder": folder}))?;
    Ok(json!({"state": "exported", "profile": id, "folder": folder, "files": written, "report": report}))
}

/// The report of a file that is not part of a project.
pub fn check_file(path: &Path) -> Result<Value, String> {
    Ok(audit(&std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?))
}
