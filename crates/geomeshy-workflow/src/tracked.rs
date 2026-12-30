//! Builds that also report to a GeoMeshy project.
//!
//! Only folders that were made a project are tracked; everywhere else these functions do
//! exactly what the plain ones do and write nothing extra.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use geomeshy_lang::Model;
use geomeshy_project::{complete_imports, imports, knobs, read_json, set_knobs, Actor, Operation, Store, VersionInput};
use geomeshy_validation::{check, quality};
use serde_json::{json, Map, Value};

use crate::{build_loading, build_observed, components, model_glb, model_glb_at, stem, Run, Stage};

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
    let Some(op) = op else { return crate::build(path, out) };
    let mut source = String::new();
    let mut captured = BTreeMap::new();
    let built = build_loading(path, out, &mut follow(Some(&op)), || {
        source = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (model, imports) =
            geomeshy_lang::load_model_with_imports(path, &source, Some(crate::BUILD_LIMIT))?;
        captured = imports;
        Ok(model)
    });
    let (model, mut report) = match built {
        Ok(b) => b,
        Err(e) => {
            op.fail(&e);
            return Err(e);
        }
    };
    let after = std::fs::read(path).ok();
    if after.as_deref() != Some(source.as_bytes()) {
        not_recorded(op, &mut report, "the model file changed while it was being built; build it again");
        return Ok((model, report));
    }
    match replay_imports(&op, source.as_bytes(), captured) {
        Ok(used) => {
            let title = model.meta.title.clone().unwrap_or_else(|| stem(path));
            if let Some(v) = record(op, source.into_bytes(), Some(used), &title, out, &stem(path), Map::new()) {
                report["project"] = v;
            }
        }
        Err(e) => not_recorded(op, &mut report, &format!("built, but not recorded: {e}")),
    }
    Ok((model, report))
}

/// Say on the terminal and in the reply, not only in the operation, that a successful build
/// did not become a version.
fn not_recorded(op: Operation, report: &mut Value, why: &str) {
    eprintln!("geomeshy project: {why}");
    report["project"] = json!({"not_recorded": why});
    op.fail(why);
}

/// What a version needs to be built again: the modules the build read, and those that only
/// other values would reach.
fn replay_imports(op: &Operation, source: &[u8], captured: BTreeMap<PathBuf, Vec<u8>>) -> Result<Vec<(String, Vec<u8>)>, String> {
    let row = op.record();
    let model = row["model"].as_str().ok_or("the build has no model path")?;
    let base = Path::new(model).parent().unwrap_or_else(|| Path::new(""));
    let captured = captured.into_iter().map(|(path, bytes)| {
        let rel = base.join(&path);
        let rel = rel.to_str().ok_or("import path is not UTF-8")?.replace(std::path::MAIN_SEPARATOR, "/");
        geomeshy_project::scoped(op.store().root(), &rel)
            .map_err(|e| format!("cannot replay import '{}': {e}", path.display()))?;
        Ok((rel, bytes))
    }).collect::<Result<Vec<_>, String>>()?;
    Ok(complete_imports(op.store(), model, source, captured))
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

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);
    impl Folder {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!("geomeshy-tracked-{}", geomeshy_project::nonce_hex(8))))
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Build `model.rhai` of a new project that has these files.
    fn tracked(at: &Folder, files: &[(&str, &str)]) -> (Store, Value) {
        let root = at.0.join("project");
        for (rel, text) in files {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        let store = Store::init(&root, None).unwrap();
        let model = root.join("models/model.rhai");
        let op = begin(Some(&store), &Actor::new("replay-test", "cli"), "build", Some(&model)).unwrap();
        let (_, report) = build(Some(op), &model, &at.0.join("out")).unwrap();
        (store, report)
    }

    #[test]
    fn versions_keep_imports_that_only_other_values_reach() {
        let at = Folder::new();
        // One import waits in the model, the other in a module that the build did read.
        let (store, report) = tracked(&at, &[
            ("models/model.rhai", r#"const MODE = 0; import "base" as base;
fn build() {
    if MODE > 0 {
        import "shape" as shape;
        return shape::part();
    }
    base::part(MODE)
}"#),
            ("models/base.rhai", r#"fn part(mode) {
    if mode < 0 {
        import "deep" as deep;
        return deep::part();
    }
    box(1, 1, 1).named("part")
}"#),
            ("models/shape.rhai", r#"fn part() { box(2, 1, 1).named("part") }"#),
            ("models/deep.rhai", r#"fn part() { box(3, 1, 1).named("part") }"#),
        ]);
        let version = store.version(report["project"]["version"].as_str().unwrap()).unwrap();
        let paths: Vec<_> = version["imports"].as_array().unwrap().iter().map(|i| i["path"].as_str().unwrap()).collect();
        assert_eq!(paths, ["models/base.rhai", "models/deep.rhai", "models/shape.rhai"]);
        for (mode, width) in [(0.0, 1.0), (1.0, 2.0), (-1.0, 3.0)] {
            let s = unpack(&store, &version, Edits { values: &[("MODE".into(), mode)], ..Default::default() }, &at.0.join("replay")).unwrap();
            let size = check::report(&geometry(&s).unwrap().mesh, None).unwrap()["size_m"].clone();
            assert!((size["width"].as_f64().unwrap() - width).abs() < 1e-4, "MODE {mode}: {size}");
        }
    }

    #[test]
    fn a_build_that_cannot_be_recorded_says_so() {
        let at = Folder::new();
        let (_, report) = tracked(&at, &[
            ("models/model.rhai", "import \"../lib/shape\" as shape;\nfn build() { shape::part() }"),
            ("lib/shape.rhai", r#"fn part() { box(1, 1, 1).named("part") }"#),
        ]);
        let why = report["project"]["not_recorded"].as_str().unwrap();
        assert!(why.contains("../lib/shape"), "{why}");
    }

    #[test]
    fn tracked_build_replays_inline_and_nested_imports() {
        struct Scratch(PathBuf);
        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let scratch = Scratch(std::env::temp_dir().join(format!("geomeshy-replay-{}", geomeshy_project::nonce_hex(8))));
        let root = scratch.0.join("project");
        let dir = root.join("models");
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::init(&root, None).unwrap();
        let model = dir.join("model.rhai");
        let dimensions = dir.join("dimensions.rhai");
        std::fs::write(&model, r#"const TITLE = "Replay"; import "shape" as shape;
fn build() { shape::part() }"#).unwrap();
        std::fs::write(dir.join("shape.rhai"), r#"import "dimensions" as dim;
fn part() { box(dim::width(), 1, 1).named("part") }"#).unwrap();
        let original = "fn width() { 1 }\n";
        std::fs::write(&dimensions, original).unwrap();

        let actor = Actor::new("replay-test", "cli");
        let op = begin(Some(&store), &actor, "build", Some(&model)).unwrap();
        let (initial, report) = build(Some(op), &model, &scratch.0.join("out")).unwrap();
        let version = store.version(report["project"]["version"].as_str().unwrap()).unwrap();
        let imports = version["imports"].as_array().unwrap();
        let paths: Vec<_> = imports.iter().map(|entry| entry["path"].as_str().unwrap()).collect();
        assert_eq!(paths, ["models/dimensions.rhai", "models/shape.rhai"]);
        let stored = store.object(imports[0]["object"].as_str().unwrap()).unwrap();
        assert_eq!(stored, original.as_bytes());

        std::fs::write(dimensions, "fn width() { 2 }\n").unwrap();
        let edited = geomeshy_lang::load_model(&model).unwrap();
        assert_ne!(components(&edited), components(&initial));
        let replay = stored_model(&store, &version, &scratch.0.join("replay")).unwrap();
        assert_eq!(components(&replay), components(&initial));
    }
}
