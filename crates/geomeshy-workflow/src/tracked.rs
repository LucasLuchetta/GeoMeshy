//! Builds that also report to a GeoMeshy project.
//!
//! Only folders that were made a project are tracked; everywhere else these functions do
//! exactly what the plain ones do and write nothing extra.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use geomeshy_lang::Model;
use geomeshy_project::{imports, read_json, set_knobs, Actor, Operation, Store, VersionInput};
use geomeshy_validation::quality;
use serde_json::{json, Map, Value};

use crate::{build_observed, model_glb, stem, Run, Stage};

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

/// Build the variant described by a queued operation: a stored version with other values
/// for its knobs. The model file of the project is neither read nor written.
pub fn variant(op: Operation, scratch: &Path) -> Result<(), String> {
    let r = op.record();
    type Made = (String, Vec<(String, Vec<u8>)>, String, String);
    let made = (|| -> Result<Made, String> {
        let store = op.store();
        let from = store.version(r["variant"]["from"].as_str().ok_or("the variant has no origin")?)?;
        let text = String::from_utf8(store.object(from["source"].as_str().unwrap_or_default())?).map_err(|e| e.to_string())?;
        let values: Vec<(String, f64)> = r["variant"]["values"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_f64()?))).collect();
        let source = set_knobs(&text, &values)?;
        let root = scratch.join("source");
        let put = |rel: &str, bytes: &[u8]| -> Result<PathBuf, String> {
            std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
            let p = geomeshy_project::scoped(&std::fs::canonicalize(&root).map_err(|e| e.to_string())?, rel)?;
            std::fs::create_dir_all(p.parent().unwrap_or(&root)).map_err(|e| e.to_string())?;
            std::fs::write(&p, bytes).map_err(|e| format!("{}: {e}", p.display()))?;
            Ok(p)
        };
        let mut used = Vec::new();
        for i in from["imports"].as_array().into_iter().flatten() {
            let (rel, bytes) = (i["path"].as_str().unwrap_or_default(), store.object(i["object"].as_str().unwrap_or_default())?);
            put(rel, &bytes)?;
            used.push((rel.to_string(), bytes));
        }
        let path = put(r["model"].as_str().unwrap_or_default(), source.as_bytes())?;
        let (model, _) = build_observed(&path, &scratch.join("out"), &mut follow(Some(&op)))?;
        Ok((source, used, model.meta.title.unwrap_or_else(|| stem(&path)), stem(&path)))
    })();
    let (source, used, title, name) = match made {
        Ok(m) => m,
        Err(e) => {
            op.fail(&e);
            return Err(e);
        }
    };
    let mut extra = Map::new();
    extra.insert("variant".into(), r["variant"].clone());
    record(op, source.into_bytes(), Some(used), &title, &scratch.join("out"), &name, extra).map(drop).ok_or_else(|| "the variant could not be recorded".to_string())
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
        let locked: Vec<String> = asset["locked"].as_array().into_iter().flatten().filter_map(|l| l.as_str().map(String::from)).collect();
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
            aside: variant.is_some() || extra.contains_key("broken_locks"),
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
