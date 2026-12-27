//! Builds that also report to a GeoMeshy project.
//!
//! Only folders that were made a project are tracked; everywhere else these functions do
//! exactly what the plain ones do and write nothing extra.

use std::collections::BTreeMap;
use std::path::Path;

use geomeshy_lang::Model;
use geomeshy_project::{imports, read_json, Actor, Operation, Store, VersionInput};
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
            if let Some(v) = record(op, source, &title, out, &stem(path), Map::new()) {
                report["project"] = v;
            }
        }
        // The artifacts belong to a source nobody has any more.
        _ => op.fail("the model file changed while it was being built; build it again"),
    }
    Ok((model, report))
}

/// Turn the outputs of a build into a version and finish the operation.
fn record(op: Operation, source: Vec<u8>, title: &str, dir: &Path, name: &str, extra: Map<String, Value>) -> Option<Value> {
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
        op.store().record_version(VersionInput {
            imports: imports(op.store(), &model, &source),
            model,
            title: title.into(),
            source,
            files,
            report,
            parent: r["base_version"].as_str().map(String::from),
            operation: op.id().into(),
            agent: op.actor().clone(),
            extra,
        })
    })();
    match result {
        Ok((v, new)) => {
            op.complete(v["asset"].as_str(), v["id"].as_str());
            Some(json!({"asset": v["asset"], "version": v["id"], "number": v["number"], "new_version": new}))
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
    record(op, source, name, &dir, name, extra);
    Ok(())
}
