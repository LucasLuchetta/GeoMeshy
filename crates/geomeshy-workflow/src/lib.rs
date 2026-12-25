//! Build pipeline and persistent modeling runs.
//!
//! `build` turns a model file into `<name>.glb/.obj/.stl`, `<name>.html` (viewer),
//! `<name>.png` (contact sheet) and `<name>.json` (checks). The agent looks at the
//! PNG and JSON, then edits. Port of `__main__.py`, `workflow.py` and `studio.py`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use geomeshy_lang::Model;
use geomeshy_render::photo::{Look, Scene};
use geomeshy_render::{sheet, Image, SheetOptions, Style};
use geomeshy_validation::{check, quality};
use serde_json::{json, Value};

pub mod bake;
pub mod run;
pub mod studio;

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

/// Build a model file and write exports, renders and the report into `out`.
pub fn build(path: &Path, out: &Path) -> Result<(Model, Value), String> {
    let t = Instant::now();
    let mut model = geomeshy_lang::load_model_limited(path, Some(BUILD_LIMIT))?;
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
    write_outputs(&model, &name, out, secs)
}

/// Write every output for an already-built model.
pub fn write_outputs(
    model: &Model,
    name: &str,
    out: &Path,
    build_seconds: f64,
) -> Result<(Model, Value), String> {
    std::fs::create_dir_all(out).map_err(io(out))?;
    let m = &model.mesh;
    let meta = &model.meta;
    let glb = if let Some(a) = &model.asset {
        Some(a.glb())
    } else if meta.materials.is_some() || meta.rig.is_some() {
        Some(
            geomeshy_export::enrich_glb(m, meta.materials.as_ref(), meta.rig.as_ref())
                .map_err(|e| e.to_string())?,
        )
    } else {
        None
    };
    let file = |ext: &str| out.join(format!("{name}.{ext}"));
    match &glb {
        Some(b) => std::fs::write(file("glb"), b).map_err(io(&file("glb")))?,
        None => geomeshy_export::export(m, &file("glb")).map_err(|e| e.to_string())?,
    }
    for ext in ["obj", "stl"] {
        geomeshy_export::export(m, &file(ext)).map_err(|e| e.to_string())?;
    }
    let title = meta.title.clone().unwrap_or_else(|| name.to_string());
    geomeshy_export::html(m, &file("html"), &title, glb.as_deref()).map_err(|e| e.to_string())?;
    let style = match &meta.style {
        None => Style::Studio,
        Some(s) => Style::parse(s)
            .ok_or_else(|| format!("STYLE must be \"studio\", \"toon\" or \"toon-advanced\", not \"{s}\""))?,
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
    sheet_of(model, &so)?
        .save(&file("png"))
        .map_err(io(&file("png")))?;

    let mut rep = check::report(m, meta.expect.as_ref())?;
    if let Some(extra) = &model.extra {
        rep["extra"] = extra.clone();
    }
    let mut q = quality::component_report(m);
    if let Some(comps) = q["components"].as_object_mut() {
        for (part, info) in comps.iter_mut() {
            if let Some(mat) = meta.materials.as_ref().and_then(|mm| mm.get(part)) {
                info["material"] = mat.clone();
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
    rep["quality"] = q;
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
        geomeshy_export::export(lod, &out.join(&f)).map_err(|e| e.to_string())?;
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
                    scene.look(m.map_or(Look::default(), |m| Look {
                        tint: m.color.map(|x| x.powf(2.2)),
                        metallic: m.metallic,
                        roughness: m.roughness,
                        glow: m.glow,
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
        let m = mats?.get(part)?;
        let f = |k: &str, d: f64| m.get(k).and_then(Value::as_f64).unwrap_or(d);
        let rgb = |k: &str| -> Option<Vec<f64>> { m.get(k)?.as_array().map(|a| a.iter().filter_map(Value::as_f64).collect()) };
        let tint = rgb("base_color").filter(|c| c.len() >= 3).map_or([1.0; 3], |c| [c[0], c[1], c[2]]);
        let glow = rgb("emissive").map_or(0.0, |c| c.iter().copied().fold(0.0, f64::max));
        Some(Look {
            tint,
            metallic: f("metallic", 0.0),
            roughness: f("roughness", 0.85),
            glow: if model.mesh.glow.contains(part) { glow.max(1.0) } else { glow },
        })
    });
    Ok(scene)
}

/// Contact sheet of a model. An asset with a few objects gets one row for each.
pub fn sheet_of(model: &Model, o: &SheetOptions) -> Result<Image, String> {
    let rows = match &model.asset {
        Some(a) if (2..=6).contains(&a.objects.len()) => a.previews(),
        _ => return sheet(&model.mesh, o),
    };
    let mut images = Vec::new();
    for (name, mesh) in &rows {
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

/// Pretty JSON with a trailing newline, written atomically.
pub fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let tmp = dir.join(format!(
        ".write-{}-{}",
        std::process::id(),
        run::nonce_hex(8)
    ));
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())? + "\n";
    std::fs::write(&tmp, text).map_err(io(&tmp))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })
}

pub fn read_json(path: &Path) -> Result<Value, String> {
    let s = std::fs::read_to_string(path).map_err(io(path))?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", path.display()))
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
