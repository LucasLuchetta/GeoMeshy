//! Reads a finished GLB the way a game engine would and lists what is wrong with it.
//!
//! This looks at the file, not at the mesh it was made from, so it also covers what the
//! exporter did. Every check says `ok`, `error`, `warning`, `info` or `na` (the model has
//! nothing this check could look at). It is not a verdict on whether an asset is game ready.

use std::collections::HashSet;

use serde_json::{json, Map, Value};

use crate::assets::unpack_glb;

/// Problems found by one check, by code. `na` until something was looked at.
#[derive(Default)]
struct Check {
    seen: bool,
    items: Vec<(&'static str, &'static str, Value)>,
}

impl Check {
    fn add(&mut self, level: &'static str, code: &'static str, n: usize) {
        self.seen = true;
        if n > 0 {
            self.items.push((level, code, json!(n)));
        }
    }
    fn say(&mut self, level: &'static str, code: &'static str, data: Value) {
        self.seen = true;
        self.items.push((level, code, data));
    }
    fn json(&self, id: &str) -> Value {
        let level = ["error", "warning", "info"].into_iter().find(|l| self.items.iter().any(|i| i.0 == *l));
        let level = if self.seen { level.unwrap_or("ok") } else { "na" };
        json!({"id": id, "level": level, "items": self.items.iter().map(|(l, c, d)| json!({"level": l, "code": c, "data": d})).collect::<Vec<_>>()})
    }
}

struct Doc<'a> {
    j: &'a Value,
    bin: &'a [u8],
}

fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v[k].as_array().map_or(&[], Vec::as_slice)
}
fn index(v: &Value) -> Option<usize> {
    v.as_u64().map(|x| x as usize)
}

impl Doc<'_> {
    /// Rows of an accessor as numbers; normalized integers become 0 to 1. `Err` when it
    /// points outside of the file.
    fn rows(&self, at: &Value) -> Result<Vec<Vec<f64>>, String> {
        let a = index(at).and_then(|i| list(self.j, "accessors").get(i)).ok_or("missing accessor")?;
        let (size, kind) = match a["componentType"].as_u64() {
            Some(5120) => (1, 'b'),
            Some(5121) => (1, 'B'),
            Some(5122) => (2, 'h'),
            Some(5123) => (2, 'H'),
            Some(5125) => (4, 'I'),
            Some(5126) => (4, 'f'),
            _ => return Err("unknown component type".into()),
        };
        let width = match a["type"].as_str() {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            Some("MAT4") => 16,
            _ => return Err("unknown accessor type".into()),
        };
        let count = index(&a["count"]).ok_or("accessor without a count")?;
        let Some(v) = index(&a["bufferView"]) else {
            // Valid glTF: all zeros. Sparse accessors are not written by this engine.
            return if count > 1 << 26 { Err("accessor is too large".into()) } else { Ok(vec![vec![0.0; width]; count]) };
        };
        let v = list(self.j, "bufferViews").get(v).ok_or("missing buffer view")?;
        let (from, len) = (index(&v["byteOffset"]).unwrap_or(0), index(&v["byteLength"]).ok_or("buffer view without a length")?);
        let view = from.checked_add(len).and_then(|to| self.bin.get(from..to)).ok_or("a buffer view ends outside of the file")?;
        let stride = index(&v["byteStride"]).unwrap_or(size * width);
        let start = index(&a["byteOffset"]).unwrap_or(0);
        let end = count.checked_sub(1).map_or(Some(start), |n| n.checked_mul(stride)?.checked_add(start)?.checked_add(size * width));
        if stride < size * width || end.is_none_or(|e| e > view.len()) {
            return Err("an accessor ends outside of its buffer view".into());
        }
        let whole = a["normalized"] == json!(true);
        Ok((0..count)
            .map(|r| {
                (0..width)
                    .map(|c| {
                        let b = &view[start + r * stride + c * size..];
                        let (x, top) = match kind {
                            'b' => (f64::from(b[0] as i8), 127.0),
                            'B' => (f64::from(b[0]), 255.0),
                            'h' => (f64::from(i16::from_le_bytes([b[0], b[1]])), 32767.0),
                            'H' => (f64::from(u16::from_le_bytes([b[0], b[1]])), 65535.0),
                            'I' => (f64::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]])), 1.0),
                            _ => (f64::from(f32::from_le_bytes([b[0], b[1], b[2], b[3]])), 1.0),
                        };
                        if whole { (x / top).max(-1.0) } else { x }
                    })
                    .collect()
            })
            .collect())
    }

    /// Bytes of an image that is stored in the file.
    fn image(&self, i: &Value) -> Option<&[u8]> {
        let v = list(self.j, "bufferViews").get(index(&i["bufferView"])?)?;
        let from = index(&v["byteOffset"]).unwrap_or(0);
        self.bin.get(from..from.checked_add(index(&v["byteLength"])?)?)
    }
}

/// Width and height in the header of a PNG or JPEG.
fn image_size(b: &[u8]) -> Option<(u32, u32)> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        let n = |i: usize| Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?));
        return Some((n(16)?, n(20)?));
    }
    if !b.starts_with(&[0xff, 0xd8]) {
        return None;
    }
    let mut i = 2;
    while let Some(&[0xff, kind, h, l]) = b.get(i..i + 4) {
        if matches!(kind, 0xc0..=0xcf) && !matches!(kind, 0xc4 | 0xc8 | 0xcc) {
            let s = b.get(i + 5..i + 9)?;
            return Some((u32::from(s[2]) << 8 | u32::from(s[3]), u32::from(s[0]) << 8 | u32::from(s[1])));
        }
        i += 2 + (usize::from(h) << 8 | usize::from(l));
    }
    None
}

/// Every texture reference of a material.
fn textures(m: &Value) -> Vec<&Value> {
    ["baseColorTexture", "metallicRoughnessTexture"]
        .iter()
        .map(|k| &m["pbrMetallicRoughness"][*k])
        .chain(["normalTexture", "occlusionTexture", "emissiveTexture"].iter().map(|k| &m[*k]))
        .filter(|t| t.is_object())
        .collect()
}

/// `{ok, checks: [{id, level, items: [{level, code, data}]}], facts}`.
pub fn audit(raw: &[u8]) -> Value {
    let mut file = Check::default();
    let (j, bin) = match unpack_glb(raw) {
        Ok(x) => x,
        Err(e) => {
            file.say("error", "unreadable", json!(e.to_string()));
            return json!({"ok": false, "checks": [file.json("file")], "facts": {}});
        }
    };
    let d = Doc { j: &j, bin: &bin };
    let [mut geometry, mut normals, mut uvs, mut materials, mut images, mut hierarchy, mut skeleton, mut weights, mut animation, mut compat]: [Check; 10] = Default::default();
    file.seen = true;
    if j["asset"]["version"] != json!("2.0") {
        file.say("error", "version", j["asset"]["version"].clone());
    }
    let mut broken: Vec<String> = Vec::new();
    let nodes = list(&j, "nodes");
    let mats = list(&j, "materials");

    // Meshes
    let (mut triangles, mut vertices, mut primitives, mut colored) = (0usize, 0usize, 0usize, false);
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    let (mut nan, mut range, mut degenerate, mut no_normals, mut bad_normals) = (0, 0, 0, 0, 0);
    let (mut textured, mut no_uv, mut bad_uv, mut plain, mut lost_material) = (0, 0, 0, 0, 0);
    let mut used = HashSet::new();
    let mut skinned_joints = 0;
    let (mut bad_weights, mut bad_joints) = (0, 0);
    let mut skins_of_mesh: Vec<Option<usize>> = vec![None; list(&j, "meshes").len()];
    for n in nodes {
        if let (Some(m), Some(s)) = (index(&n["mesh"]), index(&n["skin"])) {
            if let Some(slot) = skins_of_mesh.get_mut(m) {
                *slot = Some(s);
            }
        }
    }
    for (mi, mesh) in list(&j, "meshes").iter().enumerate() {
        for p in list(mesh, "primitives") {
            primitives += 1;
            geometry.seen = true;
            let a = &p["attributes"];
            let mut read = |k: &str| -> Vec<Vec<f64>> {
                if a[k].is_null() {
                    return Vec::new();
                }
                d.rows(&a[k]).map_err(|e| broken.push(format!("{k}: {e}"))).unwrap_or_default()
            };
            let (pos, nor, uv, w, js) = (read("POSITION"), read("NORMAL"), read("TEXCOORD_0"), read("WEIGHTS_0"), read("JOINTS_0"));
            colored |= !a["COLOR_0"].is_null();
            vertices += pos.len();
            nan += pos.iter().filter(|v| v.iter().any(|x| !x.is_finite())).count();
            for v in &pos {
                for k in 0..3 {
                    (lo[k], hi[k]) = (lo[k].min(v[k]), hi[k].max(v[k]));
                }
            }
            let ix: Vec<usize> = match p["indices"].is_null() {
                true => (0..pos.len()).collect(),
                false => d.rows(&p["indices"]).map_err(|e| broken.push(format!("indices: {e}"))).unwrap_or_default().iter().map(|r| r[0] as usize).collect(),
            };
            triangles += ix.len() / 3;
            for t in ix.chunks_exact(3) {
                let (Some(a), Some(b), Some(c)) = (pos.get(t[0]), pos.get(t[1]), pos.get(t[2])) else {
                    range += 1;
                    continue;
                };
                let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
                let cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                degenerate += usize::from(cross.iter().map(|x| x * x).sum::<f64>().sqrt() < 1e-12);
            }
            normals.seen = true;
            if nor.len() != pos.len() {
                no_normals += 1;
            }
            bad_normals += nor.iter().filter(|n| (n.iter().map(|x| x * x).sum::<f64>().sqrt() - 1.0).abs() > 0.02).count();
            // Materials and textures
            let m = match index(&p["material"]) {
                None => {
                    plain += 1;
                    None
                }
                Some(i) => {
                    used.insert(i);
                    lost_material += usize::from(i >= mats.len());
                    mats.get(i)
                }
            };
            if m.is_some_and(|m| !textures(m).is_empty()) {
                textured += 1;
                no_uv += usize::from(uv.len() != pos.len());
            }
            if !uv.is_empty() {
                uvs.seen = true;
                bad_uv += uv.iter().filter(|v| v.iter().any(|x| !x.is_finite())).count();
            }
            // Skin
            if !w.is_empty() || !js.is_empty() {
                weights.seen = true;
                let joints = skins_of_mesh[mi].and_then(|s| list(&j, "skins").get(s)).map_or(0, |s| list(s, "joints").len());
                skinned_joints = skinned_joints.max(joints);
                bad_weights += w.iter().filter(|r| (r.iter().sum::<f64>() - 1.0).abs() > 0.01 || r.iter().any(|x| *x < -1e-6)).count();
                bad_weights += pos.len().abs_diff(w.len());
                bad_joints += js.iter().zip(&w).filter(|(j, w)| j.iter().zip(*w).any(|(j, w)| *w > 0.0 && *j as usize >= joints)).count();
            }
        }
    }
    if primitives == 0 {
        geometry.say("error", "empty", json!(0));
    }
    geometry.add("error", "not_finite", nan);
    geometry.add("error", "index_out_of_range", range);
    geometry.add("warning", "degenerate", degenerate);
    normals.add("warning", "missing_normals", no_normals);
    normals.add("warning", "normal_length", bad_normals);
    if uvs.seen || textured > 0 {
        uvs.add("error", "uv_not_finite", bad_uv);
        uvs.add("error", "texture_without_uv", no_uv);
    }
    materials.add("info", "no_material", plain);
    materials.add("error", "missing_material", lost_material);
    materials.add("info", "unused_material", mats.len().saturating_sub(used.len()));
    let mut names = HashSet::new();
    materials.add("warning", "same_material_name", mats.iter().filter(|m| m["name"].as_str().is_some_and(|n| !names.insert(n))).count());
    if colored && textured == 0 {
        materials.say("info", "vertex_colors", json!(1));
    }

    // Textures
    let mut largest = 0;
    let (mut lost, mut unreadable, mut odd, mut large, mut outside) = (0, 0, 0, 0, 0);
    for t in mats.iter().flat_map(textures) {
        images.seen = true;
        let source = index(&t["index"]).and_then(|i| list(&j, "textures").get(i)).and_then(|t| index(&t["source"]));
        lost += usize::from(source.is_none_or(|s| s >= list(&j, "images").len()));
    }
    for i in list(&j, "images") {
        images.seen = true;
        if i["bufferView"].is_null() {
            outside += 1;
            continue;
        }
        match d.image(i).and_then(image_size) {
            None => unreadable += 1,
            Some((w, h)) => {
                largest = largest.max(w.max(h));
                odd += usize::from(!w.is_power_of_two() || !h.is_power_of_two());
                large += usize::from(w.max(h) > 4096);
            }
        }
    }
    if images.seen {
        images.add("error", "missing_texture", lost);
        images.add("error", "unreadable_image", unreadable);
        images.add("warning", "external_image", outside);
        images.add("warning", "not_power_of_two", odd);
        images.add("warning", "very_large_image", large);
    }

    // Nodes
    let mut parents = vec![0usize; nodes.len()];
    let mut lost_nodes = 0;
    for c in nodes.iter().flat_map(|n| list(n, "children")) {
        match index(c).and_then(|c| parents.get_mut(c)) {
            Some(p) => *p += 1,
            None => lost_nodes += 1,
        }
    }
    hierarchy.seen = !nodes.is_empty();
    if hierarchy.seen {
        hierarchy.add("error", "missing_node", lost_nodes + nodes.iter().filter(|n| index(&n["mesh"]).is_some_and(|m| m >= skins_of_mesh.len())).count());
        hierarchy.add("error", "several_parents", parents.iter().filter(|p| **p > 1).count());
        // With one parent each, whatever the roots do not reach is a loop.
        let mut stack: Vec<usize> = (0..nodes.len()).filter(|i| parents[*i] == 0).collect();
        let mut reached = HashSet::new();
        while let Some(i) = stack.pop() {
            if reached.insert(i) {
                stack.extend(list(&nodes[i], "children").iter().filter_map(index).filter(|c| *c < nodes.len()));
            }
        }
        hierarchy.add("error", "node_loop", nodes.len() - reached.len());
        let mut names = HashSet::new();
        hierarchy.add("warning", "same_node_name", nodes.iter().filter(|n| n["name"].as_str().is_some_and(|n| !names.insert(n))).count());
        hierarchy.add("info", "unnamed_node", nodes.iter().filter(|n| n["name"].as_str().is_none_or(str::is_empty)).count());
        hierarchy.add("warning", "negative_scale", nodes.iter().filter(|n| list(n, "scale").iter().filter_map(Value::as_f64).product::<f64>() < 0.0).count());
    }

    // Skins and animations
    for s in list(&j, "skins") {
        let joints = list(s, "joints");
        skeleton.add("error", "missing_joint", joints.iter().filter(|x| index(x).is_none_or(|i| i >= nodes.len())).count());
        if !s["inverseBindMatrices"].is_null() {
            match d.rows(&s["inverseBindMatrices"]) {
                Ok(m) => skeleton.add("error", "bind_matrices", joints.len().abs_diff(m.len())),
                Err(e) => broken.push(format!("inverseBindMatrices: {e}")),
            }
        }
        if joints.len() > 255 {
            skeleton.say("warning", "many_joints", json!(joints.len()));
        }
    }
    if weights.seen {
        weights.add("error", "weights_sum", bad_weights);
        weights.add("error", "joint_out_of_range", bad_joints);
    }
    let mut clips = Vec::new();
    for a in list(&j, "animations") {
        animation.seen = true;
        let mut length = 0f64;
        for c in list(a, "channels") {
            let Some(s) = index(&c["sampler"]).and_then(|i| list(a, "samplers").get(i)) else {
                animation.say("error", "missing_sampler", a["name"].clone());
                continue;
            };
            if index(&c["target"]["node"]).is_none_or(|n| n >= nodes.len()) {
                animation.say("error", "missing_target", a["name"].clone());
            }
            let (Ok(times), Ok(values)) = (d.rows(&s["input"]), d.rows(&s["output"])) else {
                broken.push("animation data".into());
                continue;
            };
            if times.windows(2).any(|w| w[1][0] <= w[0][0]) {
                animation.say("error", "key_order", a["name"].clone());
            }
            let per_key = if s["interpolation"] == json!("CUBICSPLINE") { 3 } else { 1 };
            // Weights come one per shape of the mesh.
            let shapes = (c["target"]["path"] == json!("weights"))
                .then(|| nodes.get(index(&c["target"]["node"])?))
                .flatten()
                .and_then(|n| list(list(&j, "meshes").get(index(&n["mesh"])?)?, "primitives").first())
                .map(|p| list(p, "targets").len());
            let per_key = per_key * shapes.unwrap_or(1);
            if values.len() != times.len() * per_key {
                animation.say("error", "key_count", a["name"].clone());
            }
            length = length.max(times.last().map_or(0.0, |t| t[0]));
        }
        clips.push(json!({"name": a["name"], "seconds": (length * 1000.0).round() / 1000.0}));
    }

    // Compatibility
    compat.seen = true;
    for e in list(&j, "extensionsRequired") {
        compat.say("warning", "required_extension", e.clone());
    }
    for b in broken {
        file.say("error", "damaged_data", json!(b));
    }
    let size = if vertices > 0 && nan == 0 { json!([hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]) } else { Value::Null };
    let checks: Vec<Value> = [
        ("file", &file), ("geometry", &geometry), ("normals", &normals), ("uvs", &uvs), ("materials", &materials), ("textures", &images),
        ("hierarchy", &hierarchy), ("skeleton", &skeleton), ("weights", &weights), ("animation", &animation), ("compatibility", &compat),
    ]
    .into_iter()
    .map(|(id, c)| c.json(id))
    .collect();
    let mut facts = Map::new();
    for (k, v) in [
        ("bytes", json!(raw.len())), ("triangles", json!(triangles)), ("vertices", json!(vertices)), ("draw_calls", json!(primitives)),
        ("materials", json!(mats.len())), ("images", json!(list(&j, "images").len())), ("largest_image", json!(largest)), ("nodes", json!(nodes.len())),
        ("joints", json!(list(&j, "skins").iter().map(|s| list(s, "joints").len()).max().unwrap_or(0).max(skinned_joints))), ("clips", json!(clips)),
        ("vertex_colors", json!(colored)), ("mesh_size", size),
    ] {
        facts.insert(k.into(), v);
    }
    json!({"ok": checks.iter().all(|c| c["level"] != json!("error")), "checks": checks, "facts": facts})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::pack_glb, to_glb};
    use geomeshy_mesh::Mesh;

    fn triangle() -> Vec<u8> {
        let v = |x: f64, y: f64| geomeshy_core::Vec3::new(x, y, 0.0);
        to_glb(&Mesh::new(vec![v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0)], vec![[0, 1, 2]], [0.5; 3]))
    }
    fn level(a: &Value, id: &str) -> String {
        a["checks"].as_array().unwrap().iter().find(|c| c["id"] == json!(id)).unwrap()["level"].as_str().unwrap().into()
    }
    fn with(change: impl Fn(&mut Value, &mut Vec<u8>)) -> Value {
        let (mut j, mut b) = unpack_glb(&triangle()).unwrap();
        change(&mut j, &mut b);
        audit(&pack_glb(j, b))
    }

    #[test]
    fn a_good_file_passes_and_says_what_does_not_apply() {
        let a = audit(&triangle());
        assert_eq!(a["ok"], json!(true), "{a}");
        assert_eq!((a["facts"]["triangles"].clone(), a["facts"]["mesh_size"].clone()), (json!(1), json!([1.0, 1.0, 0.0])));
        for id in ["uvs", "textures", "skeleton", "weights", "animation"] {
            assert_eq!(level(&a, id), "na", "{id}");
        }
    }

    #[test]
    fn damage_is_found() {
        assert_eq!(audit(b"glTF")["ok"], json!(false));
        assert_eq!(audit(&triangle()[..60])["ok"], json!(false));
        assert_eq!(level(&with(|j, _| j["accessors"][0]["count"] = json!(4000000000u64)), "file"), "error");
        assert_eq!(level(&with(|j, _| j["bufferViews"][0]["byteOffset"] = json!(u64::MAX)), "file"), "error");
        assert_eq!(level(&with(|j, _| j["meshes"][0]["primitives"][0]["material"] = json!(9)), "materials"), "error");
        assert_eq!(level(&with(|j, _| j["nodes"][0]["children"] = json!([0])), "hierarchy"), "error");
        assert_eq!(level(&with(|j, _| j["meshes"] = json!([])), "geometry"), "error");
        assert_eq!(level(&with(|j, _| j["extensionsRequired"] = json!(["X"])), "compatibility"), "warning");
        let tex = |j: &mut Value, _: &mut Vec<u8>| {
            j["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({"index": 0});
            j["meshes"][0]["primitives"][0]["material"] = json!(0);
        };
        assert_eq!((level(&with(tex), "uvs"), level(&with(tex), "textures")), ("error".into(), "error".into()));
        // A NaN in the first position.
        let at = |j: &Value| j["bufferViews"][index(&j["accessors"][index(&j["meshes"][0]["primitives"][0]["attributes"]["POSITION"]).unwrap()]["bufferView"]).unwrap()]["byteOffset"].as_u64().unwrap_or(0) as usize;
        assert_eq!(level(&with(|j, b| b[at(j)..at(j) + 4].copy_from_slice(&f32::NAN.to_le_bytes())), "geometry"), "error");
    }

    #[test]
    fn image_headers() {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend([0, 0, 1, 0, 0, 0, 0, 100]);
        assert_eq!(image_size(&png), Some((256, 100)));
        assert_eq!(image_size(&[0xff, 0xd8, 0xff, 0xe0, 0, 4, 0, 0, 0xff, 0xc0, 0, 11, 8, 0, 100, 1, 0, 3]), Some((256, 100)));
        assert_eq!(image_size(b"\xff\xd8\xff"), None);
    }
}
