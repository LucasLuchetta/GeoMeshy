//! Builds that also report to a GeoMeshy project.
//!
//! Only folders that were made a project are tracked; everywhere else these functions do
//! exactly what the plain ones do and write nothing extra.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use geomeshy_lang::Model;
use geomeshy_project::{imports, knobs, read_json, set_knobs, Actor, Operation, Store, VersionInput};
use geomeshy_validation::{check, quality};
use serde_json::{json, Map, Value};

use crate::{build_observed, components, model_glb, model_glb_at, stem, Run, Stage};

/// Start tracking work on a model. `None` when there is no project, the file is outside of
/// it, or the store cannot be written: the work itself must go on.
pub fn begin(store: Option<&Store>, actor: &Actor, kind: &str, model: Option<&Path>) -> Option<Operation> {
    let store = store?;
    let rel = match model {
        Some(p) => Some(store.relative(p).ok()?),
        None => None,
    };
    Operation::begin(store, actor, kind, rel.as_deref())
        .map_err(|e| eprintln!("geomeshy project: {e}"))
        .ok()
}

fn follow(op: Option<&Operation>) -> impl FnMut(Stage) + '_ {
    move |s| {
        let Some(op) = op else { return };
        match s {
            Stage::Geometry => op.stage("geometry"),
            Stage::Exported(glb) => op.preview(glb),
            Stage::Render => op.stage("render"),
            Stage::Validate => op.stage("validate"),
        }
    }
}

/// [`crate::build`], recorded as a new version of the model's asset.
pub fn build(op: Option<Operation>, path: &Path, out: &Path) -> Result<(Model, Value), String> {
    let before = std::fs::read(path).ok();
    let built = build_observed(path, out, &mut follow(op.as_ref()));
    let Some(op) = op else { return built };
    let (model, mut report) = match built {
        Ok(b) => b,
        Err(e) => {
            op.fail(&e);
            return Err(e);
        }
    };
    let after = std::fs::read(path).ok();
    match before {
        Some(source) if after.as_deref() == Some(&source) => {
            let title = model.meta.title.clone().unwrap_or_else(|| stem(path));
            if let Some(v) = record(op, source, None, &title, out, &stem(path), Map::new()) {
                report["project"] = v;
            }
        }
        // The artifacts belong to a source nobody has any more.
        _ => op.fail("the model file changed while it was being built; build it again"),
    }
    Ok((model, report))
}

/// Parts of `locked` that differ between two reports. A lock is the name the Studio shows,
/// which leaves out a material that is called like its object.
fn broken(locked: &[String], before: &Value, after: &Value) -> Vec<String> {
    let Ok(diff) = quality::compare_reports(&before["quality"], &after["quality"], &quality::Scope::default()) else {
        // What cannot be checked is not promised.
        return locked.to_vec();
    };
    let touched: Vec<&str> = ["changed", "removed"].iter().flat_map(|k| diff[*k].as_array().into_iter().flatten()).filter_map(Value::as_str).collect();
    locked.iter().filter(|l| touched.iter().any(|t| t == l || *t == format!("{l}/{l}"))).cloned().collect()
}

/// The sources of a stored version, with other values, written to a folder of their own.
struct Sources {
    path: PathBuf,
    text: String,
    imports: Vec<(String, Vec<u8>)>,
}

/// What the Studio changes in a stored version.
#[derive(Clone, Copy, Default)]
pub struct Edits<'a> {
    pub values: &'a [(String, f64)],
    /// The whole `TEXTURES` map.
    pub textures: Option<&'a Value>,
    /// One view of `REFERENCE`; see `geomeshy_project::set_reference`.
    pub reference: Option<&'a Value>,
}

fn unpack(store: &Store, from: &Value, edits: Edits, root: &Path) -> Result<Sources, String> {
    let asset = store.asset(from["asset"].as_str().unwrap_or_default())?;
    let text = String::from_utf8(store.object(from["source"].as_str().unwrap_or_default())?).map_err(|e| e.to_string())?;
    let mut text = set_knobs(&text, edits.values)?;
    if let Some(t) = edits.textures {
        text = geomeshy_project::set_textures(&text, t)?;
    }
    if let Some(r) = edits.reference {
        text = geomeshy_project::set_reference(&text, r)?;
    }
    let put = |rel: &str, bytes: &[u8]| -> Result<PathBuf, String> {
        std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
        let p = geomeshy_project::scoped(&std::fs::canonicalize(root).map_err(|e| e.to_string())?, rel)?;
        std::fs::create_dir_all(p.parent().unwrap_or(root)).map_err(|e| e.to_string())?;
        std::fs::write(&p, bytes).map_err(|e| format!("{}: {e}", p.display()))?;
        Ok(p)
    };
    let mut imports = Vec::new();
    for i in from["imports"].as_array().into_iter().flatten() {
        let (rel, bytes) = (i["path"].as_str().unwrap_or_default(), store.object(i["object"].as_str().unwrap_or_default())?);
        put(rel, &bytes)?;
        imports.push((rel.to_string(), bytes));
    }
    let path = put(asset["model"].as_str().unwrap_or_default(), text.as_bytes())?;
    Ok(Sources { path, text, imports })
}

fn numbers(v: &Value) -> Vec<(String, f64)> {
    v.as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_f64()?))).collect()
}

/// Build the `variant` or `adjust` operation that was queued: a stored version with other
/// values. A variant neither reads nor writes the model file of the project. An adjustment
/// writes it only once the build succeeded.
pub fn variant(op: Operation, scratch: &Path) -> Result<(), String> {
    let r = op.record();
    type Made = (Sources, String, String);
    let made = (|| -> Result<Made, String> {
        let from = op.store().version(r["variant"]["from"].as_str().ok_or("the variant has no origin")?)?;
        let s = unpack(op.store(), &from, Edits { values: &numbers(&r["variant"]["values"]), textures: r["variant"].get("textures"), reference: r["variant"].get("reference") }, &scratch.join("source"))?;
        let (model, _) = build_observed(&s.path, &scratch.join("out"), &mut follow(Some(&op)))?;
        let name = stem(&s.path);
        Ok((s, model.meta.title.unwrap_or_else(|| name.clone()), name))
    })();
    let (s, title, name) = match made {
        Ok(m) => m,
        Err(e) => {
            op.fail(&e);
            return Err(e);
        }
    };
    let mut extra = Map::new();
    if r["type"] != json!("adjust") {
        extra.insert("variant".into(), r["variant"].clone());
    }
    record(op, s.text.into_bytes(), Some(s.imports), &title, &scratch.join("out"), &name, extra).map(drop).ok_or_else(|| "the variant could not be recorded".to_string())
}

/// Longest a script may run while the user waits for a slider.
const TRIAL_LIMIT: Duration = Duration::from_secs(60);
/// Largest texture of a trial, which is made again on every change.
const TRIAL_TEXTURE: usize = 512;

fn geometry(s: &Sources) -> Result<Model, String> {
    let m = geomeshy_lang::load_model_limited(&s.path, Some(TRIAL_LIMIT))?;
    if m.mesh.is_empty() {
        return Err("build() returned an empty mesh".into());
    }
    Ok(m)
}

/// A stored version, built again as it was.
pub fn stored_model(store: &Store, version: &Value, scratch: &Path) -> Result<Model, String> {
    geometry(&unpack(store, version, Edits::default(), scratch)?)
}

/// Geometry of a version with other values, and nothing else: no exports, no pictures, no
/// record. Returns the GLB and what differs from the version.
pub fn trial(store: &Store, version: &str, values: &Value, textures: Option<&Value>, scratch: &Path) -> Result<(Vec<u8>, Value), String> {
    let from = store.version(version)?;
    let model = geometry(&unpack(store, &from, Edits { values: &numbers(values), textures, reference: None }, scratch)?)?;
    let (before, after) = (store.report(&from)?, json!({"quality": components(&model)}));
    let parts = quality::compare_reports(&before["quality"], &after["quality"], &quality::Scope::default())?;
    let locked = locks(&store.asset(from["asset"].as_str().unwrap_or_default())?);
    let size = check::report(&model.mesh, None)?;
    let info = json!({"changed": parts["changed"], "added": parts["added"], "removed": parts["removed"],
        "broken_locks": broken(&locked, &before, &after), "triangles": size["triangles"], "size_m": size["size_m"]});
    Ok((model_glb_at(&model, TRIAL_TEXTURE)?, info))
}

/// Only the body of a version with other values: enough to follow a slider, because the clothes
/// of a character can take half a minute.
pub fn body(store: &Store, version: &str, values: &Value, scratch: &Path) -> Result<(Vec<u8>, Value), String> {
    let s = unpack(store, &store.version(version)?, Edits { values: &numbers(values), ..Edits::default() }, scratch)?;
    let mesh = geomeshy_lang::load_body(&s.path, Some(TRIAL_LIMIT))?;
    let size = check::report(&mesh, None)?;
    Ok((geomeshy_export::to_glb(&mesh), json!({"body": true, "triangles": size["triangles"], "size_m": size["size_m"]})))
}

/// Which parts each value changes, found by building the model with that value moved a
/// little. `found` gets the result so far after every value, so a slow model still says
/// something when `budget` ends.
pub fn influence(store: &Store, version: &str, scratch: &Path, budget: Duration, mut found: impl FnMut(&Value) -> Result<(), String>) -> Result<(), String> {
    let start = Instant::now();
    let from = store.version(version)?;
    let report = |values: &[(String, f64)]| -> Result<Value, String> { Ok(components(&geometry(&unpack(store, &from, Edits { values, ..Edits::default() }, scratch)?)?)) };
    let base = report(&[])?;
    let text = String::from_utf8_lossy(&store.object(from["source"].as_str().unwrap_or_default())?).into_owned();
    let mut out = Map::new();
    for k in knobs(&text).into_iter().filter(|k| k.editable) {
        if start.elapsed() > budget {
            break;
        }
        let step = if k.whole { 1.0 } else { (k.value.abs() * 0.05).max(0.001) };
        let near = if k.color { vec![((k.value as u32) ^ 0x101010) as f64] } else { vec![k.value + step, k.value - step] };
        // A step that the model refuses says nothing; try the other side.
        let Some(after) = near.into_iter().find_map(|v| report(&[(k.name.clone(), v)]).ok()) else { continue };
        let d = quality::compare_reports(&base, &after, &quality::Scope::default())?;
        let parts: Vec<&Value> = ["changed", "added", "removed"].iter().flat_map(|w| d[*w].as_array().into_iter().flatten()).collect();
        out.insert(k.name, json!(parts));
        found(&json!(out))?;
    }
    Ok(())
}

fn locks(asset: &Value) -> Vec<String> {
    asset["locked"].as_array().into_iter().flatten().filter_map(|l| l.as_str().map(String::from)).collect()
}

/// Turn the outputs of a build into a version and finish the operation.
fn record(op: Operation, source: Vec<u8>, used: Option<Vec<(String, Vec<u8>)>>, title: &str, dir: &Path, name: &str, mut extra: Map<String, Value>) -> Option<Value> {
    let r = op.record();
    let model = r["model"].as_str()?.to_string();
    let result = (|| {
        let report = read_json(&dir.join(format!("{name}.json")))?;
        let mut files = BTreeMap::new();
        let mut add = |key: &str, file: &str| -> Result<(), String> {
            let p = dir.join(file);
            files.insert(key.to_string(), std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?);
            Ok(())
        };
        add("glb", &format!("{name}.glb"))?;
        add("sheet", &format!("{name}.png"))?;
        add("report", &format!("{name}.json"))?;
        for (key, x) in report["asset_exports"].as_object().into_iter().flatten() {
            add(key, x["file"].as_str().unwrap_or_default())?;
        }
        let variant = r["variant"]["from"].as_str();
        let asset = op.store().asset_of(&model).unwrap_or_default();
        let locked = locks(&asset);
        let adjusts = r["type"] == json!("adjust");
        // Variants answer to the version they came from, builds to the current one.
        if let (false, Some(base)) = (locked.is_empty(), variant.or(asset["current"].as_str())) {
            let bad = broken(&locked, &op.store().version(base).and_then(|v| op.store().report(&v)).unwrap_or_default(), &report);
            if !bad.is_empty() {
                extra.insert("broken_locks".into(), json!(bad));
            }
        }
        if r["note"].is_string() {
            extra.insert("note".into(), r["note"].clone());
        }
        op.store().record_version(VersionInput {
            aside: (variant.is_some() && !adjusts) || extra.contains_key("broken_locks"),
            imports: used.unwrap_or_else(|| imports(op.store(), &model, &source)),
            model,
            title: title.into(),
            source,
            files,
            report,
            parent: variant.or(r["base_version"].as_str()).map(String::from),
            operation: op.id().into(),
            agent: op.actor().clone(),
            extra,
            adjusts,
        })
    })();
    match result {
        Ok((v, new)) => {
            op.complete(v["asset"].as_str(), v["id"].as_str());
            let mut out = json!({"asset": v["asset"], "version": v["id"], "number": v["number"], "new_version": new});
            if let Some(parts) = v.get("broken_locks") {
                out["kept_aside"] = json!("The user locked these parts and this build changed or moved them, so it did not become the current version. Leave them exactly as in the current version and build again.");
                out["locked_parts_changed"] = parts.clone();
            }
            Some(out)
        }
        Err(e) => {
            eprintln!("geomeshy project: {e}");
            op.fail(&format!("built, but not recorded: {e}"));
            None
        }
    }
}

/// Show geometry that is not a version: agent previews and bakes.
pub fn show(op: Option<Operation>, model: &Model) {
    let Some(op) = op else { return };
    match model_glb(model) {
        Ok(glb) => {
            op.preview(&glb);
            op.complete(None, None);
        }
        Err(e) => op.fail(&e),
    }
}

/// [`Run::candidate`]. The candidate is shown but becomes a version only when accepted.
pub fn candidate(
    op: Option<Operation>,
    run: &Run,
    model: &Path,
    changes: Option<Vec<String>>,
    removals: Vec<String>,
) -> Result<Value, String> {
    let r = run.candidate_observed(model, changes, removals, &mut follow(op.as_ref()));
    if let Some(op) = op {
        match &r {
            Err(e) => op.fail(e),
            Ok(meta) => {
                op.annotate("revision", meta["id"].clone());
                if meta["ok"] == json!(true) {
                    op.complete(None, None);
                } else {
                    op.fail("the candidate did not pass its checks; see the run report");
                }
            }
        }
    }
    r
}

/// [`Run::decide`]. Accepting records the revision as a version.
pub fn decide(store: Option<&Store>, run: &Run, accept: bool, evidence: &str) -> Result<Value, String> {
    let pending = run.status()?["pending"].as_str().map(String::from);
    let state = run.decide(accept, evidence)?;
    if let (Some(store), Some(rev), true) = (store, pending, accept) {
        if let Err(e) = accepted(store, run, &rev, evidence) {
            eprintln!("geomeshy project: {e}");
        }
    }
    Ok(state)
}

fn accepted(store: &Store, run: &Run, rev: &str, evidence: &str) -> Result<(), String> {
    let origin = store.operation_of_revision(rev).ok_or("the candidate was built before this folder was a project")?;
    let model = origin["model"].as_str().ok_or("the candidate has no model")?;
    let (meta, dir) = (run.metadata(rev)?, run.revision(rev)?);
    let name = meta["model"].as_str().ok_or("revision has no model")?;
    let source = std::fs::read(dir.join(meta["source"].as_str().unwrap_or_default())).map_err(|e| e.to_string())?;
    let actor = Actor {
        name: origin["agent"]["name"].as_str().unwrap_or("cli").into(),
        via: if origin["agent"]["via"] == json!("mcp") { "mcp" } else { "cli" },
        session: origin["agent"]["session"].as_str().map(String::from),
    };
    let op = Operation::begin(store, &actor, "accept", Some(model))?;
    let mut extra = Map::new();
    extra.insert("revision".into(), json!(rev));
    extra.insert("evidence".into(), json!(evidence));
    record(op, source, None, name, &dir, name, extra);
    Ok(())
}
