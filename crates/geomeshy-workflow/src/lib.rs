//! Build pipeline and persistent modeling runs.
//!
//! `build` turns a model file into `<name>.glb/.obj/.stl`, `<name>.html` (viewer),
//! `<name>.png` (contact sheet) and `<name>.json` (checks). The agent looks at the
//! PNG and JSON, then edits. Port of `__main__.py`, `workflow.py` and `studio.py`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use geomeshy_lang::Model;
use geomeshy_materials::{pick, Use};
use geomeshy_render::photo::{Look, Scene};
use geomeshy_render::{sheet, Image, SheetOptions, Style};
use geomeshy_validation::{check, quality};
use serde_json::{json, Value};

pub mod bake;
pub mod run;
pub mod studio;
pub mod deliver;
pub mod tracked;

pub use geomeshy_project::{read_json, write_json};
pub use run::Run;

/// Longest a model script may run in a build.
pub const BUILD_LIMIT: Duration = Duration::from_secs(900);

fn io(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

/// File stem used for every output of a model.
pub fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "model".into())
}

/// What a build is about to do, or has just finished.
pub enum Stage<'a> {
    /// The script is about to run.
    Geometry,
    /// The GLB is ready and can be shown.
    Exported(&'a [u8]),
    /// The contact sheet is about to be drawn.
    Render,
    /// Checks are about to run.
    Validate,
}

/// Build a model file and write exports, renders and the report into `out`.
pub fn build(path: &Path, out: &Path) -> Result<(Model, Value), String> {
    build_observed(path, out, &mut |_| {})
}

/// [`build`], telling `observe` about each stage.
pub fn build_observed(path: &Path, out: &Path, observe: &mut dyn FnMut(Stage)) -> Result<(Model, Value), String> {
    build_loading(path, out, observe, || geomeshy_lang::load_model_limited(path, Some(BUILD_LIMIT)))
}

fn build_loading(
    path: &Path,
    out: &Path,
    observe: &mut dyn FnMut(Stage),
    load: impl FnOnce() -> Result<Model, String>,
) -> Result<(Model, Value), String> {
    observe(Stage::Geometry);
    let t = Instant::now();
    let mut model = load()?;
    let secs = t.elapsed().as_secs_f64();
    let name = stem(path);
    if model.mesh.name.is_empty() {
        model.mesh.name = name.clone();
    }
    if model.mesh.is_empty() {
        return Err(format!(
            "{}: build() returned an empty mesh",
            path.display()
        ));
    }
    write_observed(&model, &name, out, secs, observe)
}

/// GLB of a built model, as `build` exports it.
pub fn model_glb(model: &Model) -> Result<Vec<u8>, String> {
    model_glb_at(model, usize::MAX)
}

/// [`model_glb`] with textures of at most `limit` pixels.
pub fn model_glb_at(model: &Model, limit: usize) -> Result<Vec<u8>, String> {
    geomeshy_export::texture_glb_at(&plain_glb(model)?, &model.meta.textures, limit).map_err(|e| e.to_string())
}

pub(crate) fn plain_glb(model: &Model) -> Result<Vec<u8>, String> {
    let (m, meta) = (&model.mesh, &model.meta);
    if let Some(a) = &model.asset {
        Ok(a.glb())
    } else if meta.materials.is_some() || meta.rig.is_some() {
        geomeshy_export::enrich_glb(m, meta.materials.as_ref(), meta.rig.as_ref()).map_err(|e| e.to_string())
    } else {
        Ok(geomeshy_export::to_glb(m))
    }
}

/// Write every output for an already-built model.
pub fn write_outputs(
    model: &Model,
    name: &str,
    out: &Path,
    build_seconds: f64,
) -> Result<(Model, Value), String> {
    write_observed(model, name, out, build_seconds, &mut |_| {})
}

/// What each part is made of: geometry, material, texture, joint and motion. Builds and
/// trials use the same, so they can be compared.
pub fn components(model: &Model) -> Value {
    let (m, meta) = (&model.mesh, &model.meta);
    let mut q = quality::component_report(m);
    if let Some(comps) = q["components"].as_object_mut() {
        for (part, info) in comps.iter_mut() {
            if let Some(mat) = meta.materials.as_ref().and_then(|mm| mm.get(part)) {
                info["material"] = mat.clone();
            }
            if let Some(u) = pick(&meta.textures, part) {
                info["texture"] = json!({"material": u.material.key(), "scale": u.scale, "turned": u.turned, "tint": u.tint, "resolution": u.size});
            }
            if let Some(rig) = &meta.rig {
                if let Some(j) = rig.get("joints").and_then(|j| j.get(part)) {
                    info["joint"] = j.clone();
                }
                let tracks: Vec<Value> = rig
                    .get("animations")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .flat_map(|clip| {
                        clip["tracks"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter(|t| t["part"] == json!(part))
                            .map(move |t| json!({"clip": clip["name"], "track": t}))
                    })
                    .collect();
                if !tracks.is_empty() {
                    info["animation_tracks"] = json!(tracks);
                }
            }
        }
    }
    q
}

fn write_observed(
    model: &Model,
    name: &str,
    out: &Path,
    build_seconds: f64,
    observe: &mut dyn FnMut(Stage),
) -> Result<(Model, Value), String> {
    std::fs::create_dir_all(out).map_err(io(out))?;
    let m = &model.mesh;
    let meta = &model.meta;
    let glb = model_glb(model)?;
    let file = |ext: &str| out.join(format!("{name}.{ext}"));
    std::fs::write(file("glb"), &glb).map_err(io(&file("glb")))?;
    observe(Stage::Exported(&glb));
    for ext in ["obj", "stl"] {
        geomeshy_export::export(m, &file(ext)).map_err(|e| e.to_string())?;
    }
    let title = meta.title.clone().unwrap_or_else(|| name.to_string());
    geomeshy_export::html(m, &file("html"), &title, Some(&glb)).map_err(|e| e.to_string())?;
    let style = match &meta.style {
        None => Style::Studio,
        Some(s) => Style::parse(s)
            .ok_or_else(|| format!("STYLE must be \"studio\", \"toon\", \"toon-advanced\" or \"anime\", not \"{s}\""))?,
    };
    let mut so = SheetOptions {
        title: title.clone(),
        notes: meta.notes.clone(),
        ruler: meta.ruler,
        style,
        ..Default::default()
    };
    if let Some(v) = &meta.views {
        so.views = v.clone();
    }
    observe(Stage::Render);
    sheet_of(model, &so)?
        .save(&file("png"))
        .map_err(io(&file("png")))?;

    observe(Stage::Validate);
    let mut rep = check::report(m, meta.expect.as_ref())?;
    if let Some(extra) = &model.extra {
        rep["extra"] = extra.clone();
    }
    rep["quality"] = components(model);
    if !meta.textures.is_empty() {
        rep["textures"] = meta.textures.iter().map(|u| (u.part.clone(), u.json())).collect::<serde_json::Map<_, _>>().into();
    }
    if let Some(a) = &model.asset {
        let (objects, warnings) = a.report();
        rep["objects"] = objects;
        rep["warnings"] = json!(warnings);
    }
    if let Some(d) = &model.data {
        write_json(&file("data.json"), d)?;
    }
    let mut exports = serde_json::Map::new();
    for (level, lod) in &model.lods {
        let f = format!("{name}_lod{level}.glb");
        let lod_glb = geomeshy_export::texture_glb(&geomeshy_export::to_glb(lod), &meta.textures).map_err(|e| e.to_string())?;
        std::fs::write(out.join(&f), lod_glb).map_err(io(&out.join(&f)))?;
        exports.insert(
            format!("lod{level}"),
            json!({"file": f, "triangles": lod.f.len()}),
        );
    }
    if let Some(c) = &model.collision {
        let f = format!("{name}_collision.glb");
        geomeshy_export::export(c, &out.join(&f)).map_err(|e| e.to_string())?;
        exports.insert(
            "collision".into(),
            json!({"file": f, "triangles": c.f.len()}),
        );
    }
    rep["asset_exports"] = Value::Object(exports);
    rep["build_seconds"] = json!((build_seconds * 100.0).round() / 100.0);
    write_json(&file("json"), &rep)?;
    Ok((model.clone(), rep))
}

/// Scene for presentation renders, using the materials the model declares.
pub fn photo_scene(model: &Model, only: Option<&str>) -> Result<Scene, String> {
    let mut scene = Scene::new();
    if let Some(a) = &model.asset {
        let keep: Vec<_> = a.objects.iter().filter(|o| only.is_none_or(|n| o.name == n)).collect();
        if keep.is_empty() {
            let names: Vec<_> = a.objects.iter().map(|o| o.name.as_str()).collect();
            return Err(format!("no object named \"{}\"; objects: {}", only.unwrap_or(""), names.join(", ")));
        }
        for o in keep {
            let looks: Vec<u32> = o
                .mats
                .iter()
                .map(|name| {
                    let m = a.materials.iter().find(|m| &m.name == name);
                    let clear = m.map_or(0.0, |m| m.clear);
                    if let Some(u) = pick(&model.meta.textures, &format!("{}/{name}", o.name)) {
                        let mut look = textured(u);
                        if let Some(m) = m.filter(|m| m.clear > 0.0) {
                            // The material keeps its color; the texture gives the ripples.
                            (look.clear, look.tint, look.roughness) = (clear, m.color.map(|x| x.powf(2.2)), m.roughness);
                        }
                        return scene.look(look);
                    }
                    scene.look(m.map_or(Look::default(), |m| Look {
                        tint: m.color.map(|x| x.powf(2.2)),
                        metallic: m.metallic,
                        roughness: m.roughness,
                        glow: m.glow,
                        clear,
                        texture: None,
                    }))
                })
                .collect();
            for (t, tri) in o.f.iter().enumerate() {
                scene.push(
                    tri.map(|i| o.v[i as usize] + o.place),
                    o.n[t],
                    tri.map(|i| o.c[i as usize]),
                    looks[o.mat[t] as usize],
                );
            }
        }
        return Ok(scene);
    }
    if only.is_some() {
        return Err("--object needs a model that returns objects".into());
    }
    let mats = model.meta.materials.as_ref();
    scene.add_mesh(&model.mesh, |part| {
        if let Some(u) = pick(&model.meta.textures, part) {
            return Some(textured(u));
        }
        let m = mats?.get(part)?;
        let f = |k: &str, d: f64| m.get(k).and_then(Value::as_f64).unwrap_or(d);
        let rgb = |k: &str| -> Option<Vec<f64>> { m.get(k)?.as_array().map(|a| a.iter().filter_map(Value::as_f64).collect()) };
        let tint = rgb("base_color").filter(|c| c.len() >= 3).map_or([1.0; 3], |c| [c[0], c[1], c[2]]);
        let glow = rgb("emissive").map_or(0.0, |c| c.iter().copied().fold(0.0, f64::max));
        Some(Look {
            tint,
            metallic: f("metallic", 0.0),
            clear: 0.0,
            roughness: f("roughness", 0.85),
            glow: if model.mesh.glow.contains(part) { glow.max(1.0) } else { glow },
            texture: None,
        })
    });
    Ok(scene)
}

fn textured(u: &Use) -> Look {
    let p = u.material.paint();
    Look { tint: u.tint.map(|x| f64::from(x).powf(2.2)), metallic: p.metal.into(), roughness: p.roughness.into(), glow: 0.0, clear: 0.0, texture: Some(u.clone()) }
}

/// Compare a model with the pictures of its `const REFERENCE`. Writes sheets and likeness.json
/// in `out`; each view also says what the last run there found. `inside` limits where pictures are read.
pub fn likeness(file: &Path, inside: Option<&Path>, out: &Path, view: Option<&str>) -> Result<Value, String> {
    let m = geomeshy_lang::load_model_limited(file, Some(BUILD_LIMIT))?;
    let r = m.meta.reference.as_ref().ok_or("likeness: the model needs a const REFERENCE; see docs/likeness.md")?;
    let style = m.meta.style.as_deref().map(|s| Style::parse(s).ok_or("STYLE must be studio, toon, toon-advanced or anime")).transpose()?.unwrap_or(Style::Studio);
    let mesh = m.asset.as_ref().map_or_else(|| m.mesh.clone(), |a| if matches!(style, Style::ToonAdvanced | Style::Anime) { a.shaded() } else { a.assembled() });
    let find = |name: &str| {
        let p = file.parent().unwrap_or(Path::new("")).join(name);
        match inside {
            Some(root) if !p.canonicalize().is_ok_and(|p| p.starts_with(root)) => Err(format!("{name}: no such picture inside the workspace")),
            _ => Ok(p),
        }
    };
    let mut report = geomeshy_validation::likeness::compare(&mesh, style, r, &find, out, view)?;
    let kept = out.join("likeness.json");
    let mut all = read_json(&kept).ok().filter(|v| v["views"].is_array()).unwrap_or(json!({ "views": [] }));
    for v in report["views"].as_array_mut().into_iter().flatten() {
        let Some(known) = all["views"].as_array_mut() else { continue };
        match known.iter_mut().find(|k| k["view"] == v["view"]) {
            Some(k) => {
                v["overlap_before"] = k["overlap"].clone();
                *k = v.clone();
            }
            None => known.push(v.clone()),
        }
    }
    std::fs::write(&kept, all.to_string()).map_err(|e| format!("{}: {e}", kept.display()))?;
    Ok(report)
}

/// Contact sheet of a model. An asset with a few objects gets one row for each.
pub fn sheet_of(model: &Model, o: &SheetOptions) -> Result<Image, String> {
    let o = &SheetOptions { textures: model.meta.textures.clone(), ..o.clone() };
    let mut rows = match &model.asset {
        Some(a) if (2..=6).contains(&a.objects.len()) => a.previews(),
        _ => return sheet(&model.mesh, o),
    };
    let mut images = Vec::new();
    for (name, mesh) in &mut rows {
        geomeshy_lang::dress(mesh, &model.meta.textures);
        // A focused layer may exist in only some of the objects.
        if o.focus.as_ref().is_some_and(|f| !geomeshy_render::has_layer(mesh, f)) {
            continue;
        }
        let title = if o.title.is_empty() { name.clone() } else { format!("{} · {name}", o.title) };
        images.push(sheet(mesh, &SheetOptions { title, ..o.clone() })?);
    }
    if images.is_empty() {
        return sheet(&model.mesh, o);
    }
    let mut out = Image::new(images[0].w, images.iter().map(|i| i.h).sum(), [0.0; 3]);
    let mut y = 0;
    for im in &images {
        out.paste(im, 0, y as i64);
        y += im.h;
    }
    Ok(out)
}

/// One summary line per build, like the Python CLI.
pub fn summary(path: &Path, rep: &Value, out: &Path) -> String {
    let checks = rep["checks"].as_object();
    let ok = checks.is_none_or(|c| c.values().all(|v| v["ok"] == json!(true)));
    let mut s = format!(
        "{}: {} tris, {}, parts={}, open_edges={}, checks={} -> {}",
        path.file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default(),
        geomeshy_export::viewer::thousands(rep["triangles"].as_u64().unwrap_or(0) as usize),
        rep["size_m"],
        rep["parts"],
        rep["open_edges"],
        if ok { "OK" } else { "FAIL" },
        out.display()
    );
    for w in rep["warnings"].as_array().into_iter().flatten() {
        s += &format!("\n  WARNING {}", w.as_str().unwrap_or_default());
    }
    if let Some(extra) = rep["extra"].as_object() {
        for (k, v) in extra {
            s += &format!("\n  {k}: {v}");
        }
    }
    for (k, c) in checks.into_iter().flatten() {
        if c["ok"] != json!(true) {
            s += &format!("\n  FAIL {k}: {} not in {}", c["value"], c["range"]);
        }
    }
    s
}

/// Default output folder: `<model dir>/out`.
pub fn default_out(model: &Path) -> PathBuf {
    model
        .parent()
        .map(|p| p.join("out"))
        .unwrap_or_else(|| PathBuf::from("out"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(src: &str) -> Result<Model, String> {
        geomeshy_lang::run_model(src, None)
    }

    /// Materials, by node, and the problems the audit found.
    fn looks(m: &Model) -> (Vec<(String, Vec<String>)>, Value) {
        let raw = model_glb_at(m, 128).unwrap();
        let (doc, _) = geomeshy_export::unpack_glb(&raw).unwrap();
        let of = |n: &Value| {
            let mesh = &doc["meshes"][n["mesh"].as_u64()? as usize];
            let used = mesh["primitives"].as_array()?.iter().map(|p| doc["materials"][p["material"].as_u64().unwrap() as usize]["extras"]["geomeshy_material"].as_str().unwrap_or("-").to_string());
            Some((n["name"].as_str()?.to_string(), used.collect()))
        };
        (doc["nodes"].as_array().unwrap().iter().filter_map(of).collect(), geomeshy_export::audit::audit(&raw))
    }

    const RIG: &str = r#"
const RIG = #{ joints: #{ arm: #{ parent: "base", pivot: [0, 1, 0] } }, animations: [#{ name: "wave", duration: 1.0, tracks: [#{ part: "arm", axis: [0, 0, 1], keys: [[0, 0], [1, 30]] }] }] };
const TEXTURES = #{ arm: #{ material: "brushed-steel", scale: 0.5 } };
fn build() { box(1, 1, 1).move(0, 0.5, 0).named("base") + box(0.2, 1, 0.2).move(0, 1.5, 0).named("arm") }"#;

    #[test]
    fn textures_work_on_rigs_and_count_as_a_change() {
        let m = model(RIG).unwrap();
        let (list, audit) = looks(&m);
        assert!(list.contains(&("arm".into(), vec!["brushed-steel".into()])) && list.contains(&("base".into(), vec!["-".into()])), "{list:?}");
        assert_eq!(audit["ok"], json!(true), "{audit}");
        let plain = model(&RIG.replace("const TEXTURES", "const OTHER")).unwrap();
        let bigger = model(&RIG.replace("scale: 0.5", "scale: 0.6")).unwrap();
        for other in [&plain, &bigger] {
            let d = quality::compare_reports(&components(&m), &components(other), &quality::Scope::default()).unwrap();
            assert_eq!((&d["changed"], &d["unchanged"]), (&json!(["arm"]), &json!(["base"])));
        }
    }

    #[test]
    fn textures_work_on_objects_with_materials() {
        let src = r#"
const MATERIALS = #{ wood: #{ color: 0x8a5a33 }, iron: #{ color: 0x444444, metallic: 1.0 } };
const TEXTURES = #{ "crate/wood": "oak-planks", barrel: "rusted-iron" };
fn build() {
    let c = object("crate");
    c.box([0, 0, 0], [1, 1, 1], "wood");
    c.box([0, 0.5, 0], [1.1, 0.1, 1.1], "iron");
    let b = object("barrel");
    b.box([0, 0, 0], [1, 1, 1], "wood");
    [c, b]
}"#;
        let m = model(src).unwrap();
        let (list, audit) = looks(&m);
        let of = |n: &str| list.iter().find(|x| x.0 == n).unwrap().1.clone();
        assert!(of("crate").contains(&"oak-planks".to_string()) && of("crate").contains(&"-".to_string()), "{list:?}");
        assert_eq!(of("barrel"), ["rusted-iron"]);
        assert_eq!(audit["ok"], json!(true), "{audit}");
        assert!(sheet_of(&m, &SheetOptions { size: 64, ..Default::default() }).is_ok());
    }

    #[test]
    fn mistakes_in_textures_say_what_to_write() {
        let e = |t: &str| model(&format!("const TEXTURES = {t};\nfn build() {{ box(1, 1, 1).named(\"wall\") }}")).unwrap_err();
        assert!(e("#{ wal: \"red-brick\" }").contains("no part \"wal\"; parts: wall"));
        assert!(e("#{ wall: \"red-bric\" }").contains("red-brick"));
        assert!(e("#{ wall: #{ material: \"red-brick\", size: 2 } }").contains("options: material, scale"));
        assert!(e("#{ wall: #{ material: \"red-brick\", scale: 0 } }").contains("scale"));
        assert!(e("3").contains("must be a map"));
    }
}
