//! `geomeshy bake` and `geomeshy uv`: a model file to a textured GLB, its maps and a report.
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use geomeshy_asset::{to_linear, Material};
use geomeshy_bake::{atlas, bake, lit_glb, textured_glb, BakeOptions, Light, Look, Part, Skin, Space};
use geomeshy_core::Vec3;
use geomeshy_lang::{Asset, Model};
use geomeshy_mesh::hidden::HiddenOptions;
use geomeshy_mesh::uv::UvOptions;
use geomeshy_mesh::Mesh;
use geomeshy_materials::{pick, Tile, Use};
use serde_json::{json, Value};

use crate::{io, stem, write_json, BUILD_LIMIT};

fn threes<T: Copy>(v: &[T]) -> Vec<[T; 3]> {
    v.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect()
}

/// Library materials of a model as skins; each tile is made once.
struct Skins<'a> {
    uses: &'a [Use],
    tiles: HashMap<(String, usize), Arc<Tile>>,
}

impl Skins<'_> {
    fn of(&mut self, layer: &str) -> Option<Skin> {
        let u = pick(self.uses, layer)?.clone();
        // The atlas is often finer than the usual tile, and the tile is not stored.
        let size = u.size.max(1024);
        let tile = self.tiles.entry((u.material.key().to_string(), size)).or_insert_with(|| Arc::new(u.material.tile(size))).clone();
        let tint = u.tint.map(|x| to_linear(f64::from(x)));
        Some(Skin(Arc::new(move |p, n, width| {
            let n = n.to_array();
            let s = tile.at(u.uv(p.to_array(), n), width / u.meters());
            let wide = |v: [f32; 3]| v.map(f64::from);
            let vec = |v: [f64; 3]| Vec3::new(v[0], v[1], v[2]);
            Look {
                color: std::array::from_fn(|k| f64::from(s.color[k]) * tint[k]),
                relief: vec(wide(s.normal)),
                axes: u.axes(n).map(vec),
                open: s.open.into(),
                roughness: s.roughness.into(),
                metal: s.metal.into(),
                glow: wide(s.glow),
            }
        })))
    }
}

/// One part per layer, in GLB order.
fn mesh_parts(m: &Mesh, materials: Option<&Value>, skins: &mut Skins) -> Vec<Part> {
    m.layers()
        .into_iter()
        .map(|(name, idx)| {
            let (p, n, c) = geomeshy_export::corner_arrays(m, &name, &idx);
            // glTF factors are linear already.
            let look = materials.and_then(|m| m.get(&name)).unwrap_or(&Value::Null);
            let rgb = |k: &str, usual: f64| match look[k].as_array() {
                Some(a) => std::array::from_fn(|i| a.get(i).and_then(Value::as_f64).unwrap_or(1.0)),
                None => [usual; 3],
            };
            let part = Part::default();
            Part {
                p: threes(&p),
                n: threes(&n),
                c: threes(&c),
                tint: rgb("base_color", 1.0),
                roughness: look["roughness"].as_f64().unwrap_or(0.85),
                metal: look["metallic"].as_f64().unwrap_or(part.metal),
                glow: rgb("emissive", 0.0),
                skin: skins.of(&name),
                name,
                ..part
            }
        })
        .collect()
}

/// One part per object and used material, in GLB order.
fn asset_parts(a: &Asset, skins: &mut Skins) -> Vec<Part> {
    let mut out = Vec::new();
    for (space, o) in a.objects.iter().enumerate() {
        for (mi, mat) in o.mats.iter().enumerate() {
            let own: Vec<usize> = (0..o.f.len()).filter(|&t| o.mat[t] as usize == mi).collect();
            if own.is_empty() {
                continue;
            }
            let look = a.materials.iter().find(|m| &m.name == mat).cloned().unwrap_or_else(|| Material::named(mat));
            let tint = look.color.map(to_linear);
            let scale = o.finish.ao_scale.iter().find(|x| &x.0 == mat).map_or(1.0, |x| x.1);
            out.push(Part {
                name: o.name.clone(),
                slot: mat.clone(),
                space,
                p: own.iter().map(|&t| o.f[t].map(|i| o.v[i as usize])).collect(),
                n: own.iter().map(|&t| o.n[t]).collect(),
                c: own.iter().map(|&t| o.f[t].map(|i| o.albedo[i as usize])).collect(),
                tint,
                ao: (o.finish.ao * scale).clamp(0.0, 1.0),
                roughness: look.roughness,
                metal: look.metallic,
                glow: tint.map(|x| x * look.glow),
                skin: skins.of(&format!("{}/{mat}", o.name)),
            });
        }
    }
    out
}

fn parts(m: &Model, skins: &mut Skins) -> (Vec<Part>, Vec<Space>) {
    match &m.asset {
        Some(a) => (
            asset_parts(a, skins),
            a.objects
                .iter()
                .map(|o| Space { ao_distance: Some(o.finish.ao_distance), ground: o.finish.ground, at: o.place })
                .collect(),
        ),
        None => (mesh_parts(&m.mesh, m.meta.materials.as_ref(), skins), vec![Space::default()]),
    }
}

/// Load a model, optionally without its hidden faces. Returns how many are gone, those
/// the script removed from its objects included.
fn load(path: &Path, hidden: Option<&HiddenOptions>) -> Result<(Model, usize), String> {
    let mut m = geomeshy_lang::load_model_limited(path, Some(BUILD_LIMIT))?;
    if m.mesh.is_empty() {
        return Err(format!("{}: build() returned an empty mesh", path.display()));
    }
    if m.mesh.name.is_empty() {
        m.mesh.name = stem(path);
    }
    let mut removed = 0;
    if let Some(o) = hidden {
        match &mut m.asset {
            Some(a) => {
                for b in &mut a.objects {
                    b.remove_hidden(o)?;
                }
            }
            None => {
                let before = m.mesh.f.len();
                m.mesh = m.mesh.remove_hidden(o)?;
                removed = before - m.mesh.f.len();
            }
        }
    }
    if let Some(a) = &m.asset {
        removed = a.objects.iter().map(|b| b.removed).sum();
    }
    Ok((m, removed))
}

fn save(path: &Path, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(io(path))
}

/// Bake a model file into `out`: `<name>_baked.glb` and `.html`, `<name>_color.png`,
/// `_ao.png`, `_normal.png`, the layout `_uv.png` and the report `_bake.json`. Models with
/// `TEXTURES` also get `_orm.png`, those with `LIGHT` the light map `_light.hdr` and
/// `_lit.glb`, which shows it.
pub fn bake_model(path: &Path, out: &Path, o: &BakeOptions, light: bool, hidden: Option<&HiddenOptions>) -> Result<Value, String> {
    let start = Instant::now();
    let (model, removed) = load(path, hidden)?;
    let high = geomeshy_lang::load_high(path, Some(BUILD_LIMIT))?;
    let mut skins = Skins { uses: &model.meta.textures, tiles: HashMap::new() };
    let (low, spaces) = parts(&model, &mut skins);
    let detail = match &high {
        None => Vec::new(),
        Some((_, Some(a))) => asset_parts(a, &mut skins),
        Some((m, None)) => mesh_parts(m, model.meta.materials.as_ref().filter(|_| model.asset.is_none()), &mut skins),
    };
    if high.is_some() && detail.iter().all(|p| p.p.is_empty()) {
        return Err(format!("{}: build_high() returned an empty mesh", path.display()));
    }
    let mut o = o.clone();
    if let (None, true, Some(l)) = (&o.light, light, &model.meta.light) {
        o.light = Some(Light::parse(l)?);
    }
    let b = bake(&low, &detail, &spaces, &o)?;
    // The atlas takes the place of repeating textures.
    let base = crate::plain_glb(&model)?;
    let glb = textured_glb(&base, &low, &b)?;
    std::fs::create_dir_all(out).map_err(io(out))?;
    let name = stem(path);
    let mut files = serde_json::Map::new();
    let mut put = |key: &str, file: String, bytes: &[u8]| -> Result<(), String> {
        save(&out.join(&file), bytes)?;
        files.insert(key.into(), json!(file));
        Ok(())
    };
    put("glb", format!("{name}_baked.glb"), &glb)?;
    let title = model.meta.title.clone().unwrap_or_else(|| name.clone());
    put("viewer", format!("{name}_baked.html"), geomeshy_export::viewer::render_html(&model_mesh(&model), &title, Some(&glb)).as_bytes())?;
    for (key, map) in [("color", &b.maps.color), ("ao", &b.maps.ao), ("normal", &b.maps.normal), ("orm", &b.maps.orm), ("glow", &b.maps.glow), ("uv", &Some(b.layout()))] {
        if let Some(m) = map {
            put(key, format!("{name}_{key}.png"), &m.png()?)?;
        }
    }
    if let Some(l) = &b.maps.light {
        put("light", format!("{name}_light.hdr"), &l.hdr())?;
        put("lit", format!("{name}_lit.glb"), &lit_glb(&base, &low, &b)?)?;
    }
    let count = |p: &[Part]| p.iter().map(|p| p.p.len()).sum::<usize>();
    let mut warnings = b.report.warnings.clone();
    warnings.extend(model.asset.iter().flat_map(|a| a.report().1));
    // An inward shell in the detail is invisible to the bake.
    warnings.extend(high.iter().filter_map(|h| h.1.as_ref()).flat_map(|a| a.report().1).map(|w| format!("build_high: {w}")));
    let missed = b.missed as f64 / b.texels.max(1) as f64;
    if missed > 0.01 {
        warnings.push(format!("{:.1}% of the texels found no detailed surface; raise the cage or move build_high() closer", missed * 100.0));
    }
    let mut rep = json!({
        "schema": 1, "model": name, "triangles": count(&low), "hidden_removed": removed,
        "high_triangles": high.as_ref().map(|_| count(&detail)),
        "size": o.uv.size, "texels": b.texels, "texels_without_detail": b.missed,
        "uv": geomeshy_validation::check::uv_report(&b.report), "warnings": warnings, "files": files,
        "seconds": (start.elapsed().as_secs_f64() * 100.0).round() / 100.0,
    });
    if let Some(l) = &b.maps.light {
        let top = l.data.iter().flatten().fold(0.0f32, |a, x| a.max(*x));
        let mean = l.data.iter().flatten().map(|x| f64::from(*x)).sum::<f64>() / (l.data.len() * 3) as f64;
        let share = l.size as f64 / o.uv.size as f64;
        rep["light"] = json!({"size": l.size, "texels": b.lit.0, "texels_inside": b.lit.1, "rays": o.light_rays,
            "bounces": o.light.as_ref().map(|l| l.bounces), "mean": (mean * 1e4).round() / 1e4, "max": (f64::from(top) * 1e4).round() / 1e4});
        if b.report.gutter.is_some_and(|g| (g as f64) * share < 2.0) {
            rep["warnings"].as_array_mut().map(|w| w.push(json!(format!("light map: charts are less than 2 of its texels apart and may bleed; use --padding {}", (2.0 / share).ceil() as usize))));
        }
    }
    write_json(&out.join(format!("{name}_bake.json")), &rep)?;
    Ok(rep)
}

/// Triangles as exported, for the count in the viewer.
fn model_mesh(m: &Model) -> Mesh {
    m.asset.as_ref().map_or_else(|| m.mesh.clone(), Asset::assembled)
}

/// Unwrap a model file, save the layout image and return the quality report.
pub fn uv_model(path: &Path, image: &Path, o: &UvOptions) -> Result<Value, String> {
    let (model, _) = load(path, None)?;
    let (map, report) = atlas(&parts(&model, &mut Skins { uses: &[], tiles: HashMap::new() }).0, o)?;
    if let Some(d) = image.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(d).map_err(io(d))?;
    }
    save(image, &geomeshy_bake::layout(&map).png()?)?;
    Ok(geomeshy_validation::check::uv_report(&report))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small() -> BakeOptions {
        BakeOptions { uv: UvOptions { size: 128, padding: 1, ..Default::default() }, rays: 8, samples: 1, ..Default::default() }
    }

    fn run(tag: &str, src: &str, o: &BakeOptions, hidden: bool) -> (std::path::PathBuf, Result<Value, String>) {
        let dir = std::env::temp_dir().join(format!("gm-bake-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("m.rhai"), src).unwrap();
        let hidden = hidden.then(HiddenOptions::default);
        let r = bake_model(&dir.join("m.rhai"), &dir.join("out"), o, true, hidden.as_ref());
        (dir, r)
    }

    #[test]
    fn object_with_detail_writes_every_map() {
        let src = r#"
            const MATERIALS = #{ wood: #{ color: 0xb07a4c } };
            fn block(bevel) {
                let o = object("crate");
                o.box([0, 0.5, 0], [1, 1, 1], "wood", #{ bevel: bevel });
                o.box([0, 0.5, 0], [0.2, 0.2, 0.2], "wood");
                o
            }
            fn build() { block(0.0) }
            fn build_high() { block(0.05) }
        "#;
        let (dir, r) = run("object", src, &small(), true);
        let r = r.unwrap();
        assert_eq!((&r["triangles"], &r["hidden_removed"]), (&json!(12), &json!(12)), "{r}");
        assert_eq!(r["uv"]["ok"], json!(true));
        let files = r["files"].as_object().unwrap();
        assert_eq!(files.len(), 6, "{r}");
        for f in files.values() {
            assert!(dir.join("out").join(f.as_str().unwrap()).metadata().unwrap().len() > 0);
        }
        assert!(dir.join("out/m_bake.json").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn plain_rigged_mesh_has_no_normal_map() {
        let src = r#"
            const RIG = #{ joints: #{ arm: #{ parent: "base", pivot: [0, 1, 0] } }, animations: [] };
            fn build() { join([box(1, 1, 1).named("base"), box(0.2, 1, 0.2).move(0, 1, 0).named("arm")]) }
        "#;
        let (dir, r) = run("mesh", src, &small(), false);
        let r = r.unwrap();
        assert!(r["files"]["normal"].is_null() && r["high_triangles"].is_null(), "{r}");
        assert!(r["files"]["color"].is_string() && r["files"]["ao"].is_string());
        let uv = uv_model(&dir.join("m.rhai"), &dir.join("new/uv.png"), &small().uv).unwrap();
        assert_eq!(uv["faces"], json!(24));
        assert!(dir.join("new/uv.png").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn library_materials_and_light_reach_the_files() {
        let src = r#"
            const MATERIALS = #{ stone: #{}, lamp: #{ color: 0xffcc88, glow: 1.0 } };
            const TEXTURES = #{ "room/stone": "red-brick" };
            const LIGHT = #{ sky: #{ power: 0.2 }, lights: [#{ kind: "point", at: [0, 1, 0.6], power: 20 }] };
            fn build() {
                let o = object("room");
                o.box([0, -0.05, 0], [2, 0.1, 2], "stone");
                o.box([0, 0.5, -0.9], [2, 1, 0.1], "stone");
                let sign = object("sign");
                sign.mesh(text("A", #{ size: 0.4 }), "lamp");
                sign.place([0, 0.2, 0]);
                [o, sign]
            }
        "#;
        let o = BakeOptions { light_rays: 16, ..small() };
        let (dir, r) = run("light", src, &o, false);
        let r = r.unwrap();
        for k in ["color", "ao", "normal", "orm", "light", "lit"] {
            let f = dir.join("out").join(r["files"][k].as_str().unwrap_or_else(|| panic!("{k}: {r}")));
            assert!(f.metadata().unwrap().len() > 0);
        }
        assert_eq!((&r["light"]["size"], &r["light"]["bounces"]), (&json!(64), &json!(3)));
        assert!(r["light"]["mean"].as_f64().unwrap() > 0.05, "{r}");
        let (doc, _) = geomeshy_export::unpack_glb(&std::fs::read(dir.join("out/m_baked.glb")).unwrap()).unwrap();
        // Color, normal, orm and glow: the atlas replaces the repeating maps of the library.
        assert_eq!(doc["images"].as_array().unwrap().len(), 4, "{doc}");
        std::fs::remove_dir_all(dir).unwrap();
        let (dir, r) = run("no-light", &src.replace("point", "bulb"), &o, false);
        assert!(r.unwrap_err().contains("kind must be"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn empty_detail_is_an_error() {
        let (dir, r) = run("empty", "fn build() { box(1, 1, 1) } fn build_high() { mesh([], [], [1, 1, 1]) }", &small(), false);
        let e = r.unwrap_err();
        assert!(e.contains("build_high"), "{e}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
