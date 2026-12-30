//! Smooth normals and shared vertices for a GLB made of loose triangles.
use crate::skin::append;
use crate::{pack_glb, unpack_glb, ExportError, Result};
use geomeshy_mesh::Vec3;
use serde_json::{json, Value};
use std::collections::HashMap;

/// Bytes of one accessor, and the size of one element.
fn read<'a>(doc: &Value, bin: &'a [u8], id: usize) -> Option<(&'a [u8], usize)> {
    let a = &doc["accessors"][id];
    let part = match a["componentType"].as_u64()? {
        5120 | 5121 => 1,
        5122 | 5123 => 2,
        5125 | 5126 => 4,
        _ => return None,
    };
    let size = part * match a["type"].as_str()? { "SCALAR" => 1, "VEC2" => 2, "VEC3" => 3, "VEC4" => 4, "MAT4" => 16, _ => return None };
    let view = &doc["bufferViews"][a["bufferView"].as_u64()? as usize];
    if view.get("byteStride").is_some() {
        return None;
    }
    let start = (view["byteOffset"].as_u64().unwrap_or(0) + a["byteOffset"].as_u64().unwrap_or(0)) as usize;
    Some((bin.get(start..start + size * a["count"].as_u64()? as usize)?, size))
}

/// Blends the normals of neighbors that meet at less than `crease` degrees, across all meshes, and
/// their colors when they are close, so prints keep crisp borders. Stores equal corners once. Skins, animations and materials stay. Indexed meshes keep their shape.
pub fn weld_glb(raw: &[u8], crease: f64) -> Result<Vec<u8>> {
    let bad = || ExportError::Invalid("weld: unsupported GLB layout".into());
    let (mut doc, bin) = unpack_glb(raw)?;
    if doc.get("images").is_some() {
        return Err(ExportError::Invalid("weld: a GLB with textures is not supported".into()));
    }
    let mut loose = Vec::new();
    for (i, m) in doc["meshes"].as_array().ok_or_else(bad)?.iter().enumerate() {
        for (j, p) in m["primitives"].as_array().ok_or_else(bad)?.iter().enumerate() {
            if p.get("indices").is_none() {
                loose.push((i, j));
            }
        }
    }
    // Corners of all loose triangles, one mesh after the other.
    let mut points = Vec::new();
    let mut paint: Vec<Option<[f64; 3]>> = Vec::new();
    for &(i, j) in &loose {
        let id = doc["meshes"][i]["primitives"][j]["attributes"]["POSITION"].as_u64().ok_or_else(bad)? as usize;
        let (bytes, size) = read(&doc, &bin, id).filter(|r| r.1 == 12).ok_or_else(bad)?;
        for p in bytes.chunks_exact(size) {
            let [x, y, z] = [0, 4, 8].map(|k| f32::from_le_bytes([p[k], p[k + 1], p[k + 2], p[k + 3]]) as f64);
            points.push(Vec3::new(x, y, z));
        }
        let color = doc["meshes"][i]["primitives"][j]["attributes"]["COLOR_0"].as_u64().and_then(|id| read(&doc, &bin, id as usize)).filter(|r| r.1 == 12);
        match color {
            Some((bytes, _)) => paint.extend(bytes.chunks_exact(12).map(|p| Some([0, 4, 8].map(|k| f32::from_le_bytes([p[k], p[k + 1], p[k + 2], p[k + 3]]) as f64)))),
            None => paint.resize(points.len(), None),
        }
    }
    let area: Vec<Vec3> = points.chunks_exact(3).map(|t| (t[1] - t[0]).cross(t[2] - t[0])).collect();
    let unit: Vec<Vec3> = area.iter().map(|n| n.normalize()).collect();
    let key = |p: Vec3| [p.x, p.y, p.z].map(|x| (x * 1e5).round() as i64);
    let mut around: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
    for (i, p) in points.iter().enumerate() {
        around.entry(key(*p)).or_default().push(i as u32);
    }
    let least = crease.to_radians().cos();
    let normal = |i: usize| {
        let own = unit[i / 3];
        let sum = around[&key(points[i])].iter().filter(|&&c| unit[c as usize / 3].dot(own) > least).fold(Vec3::ZERO, |s, &c| s + area[c as usize / 3]);
        if sum.length() > 0.0 { sum.normalize() } else if own.length() > 0.5 { own } else { Vec3::Y }
    };
    let blend = |i: usize| {
        let own = paint[i]?;
        let (mut sum, mut n) = ([0.0; 3], 0.0f64);
        for c in around[&key(points[i])].iter().filter_map(|&c| paint[c as usize].filter(|_| unit[c as usize / 3].dot(unit[i / 3]) > least)) {
            if (0..3).all(|k| (c[k] - own[k]).abs() < 0.07) {
                (0..3).for_each(|k| sum[k] += c[k]);
                n += 1.0;
            }
        }
        // Sixteen bits per channel, in steps that merge equal looks.
        Some([0, 1, 2].map(|k| ((sum[k] / n.max(1.0)).clamp(0.0, 1.0) * 511.0).round() / 511.0 * 65535.0))
    };
    // A new buffer: everything that is not a loose corner moves over as it is.
    let old = doc.clone();
    let mut out = Vec::new();
    doc["bufferViews"] = json!([]);
    doc["accessors"] = json!([]);
    let mut moved: HashMap<usize, usize> = HashMap::new();
    let mut carry = |doc: &mut Value, out: &mut Vec<u8>, slot: &Value| -> Result<Value> {
        let id = slot.as_u64().ok_or_else(bad)? as usize;
        if let Some(n) = moved.get(&id) {
            return Ok(json!(n));
        }
        let a = &old["accessors"][id];
        let (bytes, size) = read(&old, &bin, id).ok_or_else(bad)?;
        let target = old["bufferViews"][a["bufferView"].as_u64().ok_or_else(bad)? as usize].get("target").and_then(Value::as_u64);
        let n = append(doc, out, bytes, a["componentType"].as_u64().ok_or_else(bad)? as u32, bytes.len() / size, a["type"].as_str().ok_or_else(bad)?, target.map(|t| t as u32));
        for k in ["min", "max", "normalized"] {
            if let Some(v) = a.get(k) {
                doc["accessors"][n][k] = v.clone();
            }
        }
        moved.insert(id, n);
        Ok(json!(n))
    };
    let mut first = 0;
    for i in 0..old["meshes"].as_array().ok_or_else(bad)?.len() {
        for j in 0..old["meshes"][i]["primitives"].as_array().ok_or_else(bad)?.len() {
            let p = &old["meshes"][i]["primitives"][j];
            let attributes = p["attributes"].as_object().ok_or_else(bad)?;
            if let Some(slot) = p.get("indices") {
                doc["meshes"][i]["primitives"][j]["indices"] = carry(&mut doc, &mut out, slot)?;
                for (k, slot) in attributes {
                    doc["meshes"][i]["primitives"][j]["attributes"][k] = carry(&mut doc, &mut out, slot)?;
                }
                for (n, slot) in p["targets"].as_array().into_iter().flatten().enumerate() {
                    for (k, slot) in slot.as_object().ok_or_else(bad)? {
                        doc["meshes"][i]["primitives"][j]["targets"][n][k] = carry(&mut doc, &mut out, slot)?;
                    }
                }
                continue;
            }
            let mut layers = Vec::new();
            for (k, slot) in attributes.iter().filter(|(k, _)| *k != "NORMAL") {
                if k == "COLOR_0" && paint[first].is_some() {
                    continue;
                }
                let id = slot.as_u64().ok_or_else(bad)? as usize;
                let (bytes, size) = read(&old, &bin, id).ok_or_else(bad)?;
                layers.push((None, k, id, bytes, size));
            }
            // Shapes move with their vertex.
            for (n, slot) in p["targets"].as_array().into_iter().flatten().enumerate() {
                for (k, slot) in slot.as_object().ok_or_else(bad)? {
                    let id = slot.as_u64().ok_or_else(bad)? as usize;
                    let (bytes, size) = read(&old, &bin, id).ok_or_else(bad)?;
                    layers.push((Some(n), k, id, bytes, size));
                }
            }
            let count = old["accessors"][attributes["POSITION"].as_u64().ok_or_else(bad)? as usize]["count"].as_u64().ok_or_else(bad)? as usize;
            let mut known: HashMap<Vec<u8>, u32> = HashMap::new();
            let (mut index, mut keep, mut normals, mut colors) = (Vec::with_capacity(count * 4), Vec::new(), Vec::new(), Vec::new());
            for c in 0..count {
                // Rounded, so that sums in another order still count as equal.
                let n = normal(first + c).to_array().map(|x| ((x * 1e4).round() / 1e4) as f32);
                let mut id = Vec::with_capacity(64);
                n.iter().for_each(|x| id.extend((x + 0.0).to_le_bytes()));
                layers.iter().for_each(|(_, _, _, bytes, size)| id.extend(&bytes[c * size..(c + 1) * size]));
                let color: Option<Vec<u8>> = blend(first + c).map(|c| [c[0], c[1], c[2], 65535.0].iter().flat_map(|x| (*x as u16).to_le_bytes()).collect());
                id.extend(color.iter().flatten());
                let next = known.len() as u32;
                let v = *known.entry(id).or_insert_with(|| {
                    keep.push(c);
                    colors.extend(color.into_iter().flatten());
                    let l = n.iter().map(|x| x * x).sum::<f32>().sqrt();
                    n.iter().for_each(|x| normals.extend((x / l).to_le_bytes()));
                    next
                });
                index.extend(v.to_le_bytes());
            }
            for (shape, k, id, bytes, size) in layers {
                let mut data: Vec<u8> = keep.iter().flat_map(|c| &bytes[c * size..(c + 1) * size]).copied().collect();
                let a = &old["accessors"][id];
                let mut kind = a["componentType"].as_u64().ok_or_else(bad)? as u32;
                let short = k.starts_with("WEIGHTS") && kind == 5126;
                if short {
                    // Halves the size; what rounding loses goes to the largest weight, so the sum stays 1.
                    data = data.chunks_exact(16).flat_map(|w| {
                        let mut w = [0, 4, 8, 12].map(|k| (f32::from_le_bytes([w[k], w[k + 1], w[k + 2], w[k + 3]]) * 65535.0).round() as i64);
                        let top = (0..4).max_by_key(|&k| w[k]).unwrap_or(0);
                        w[top] += 65535 - w.iter().sum::<i64>();
                        w.map(|x| (x as u16).to_le_bytes())
                    }).flatten().collect();
                    kind = 5123;
                }
                let n = append(&mut doc, &mut out, &data, kind, keep.len(), a["type"].as_str().ok_or_else(bad)?, Some(34962));
                for f in ["min", "max", "normalized"] {
                    if let Some(v) = a.get(f) {
                        doc["accessors"][n][f] = v.clone();
                    }
                }
                if short {
                    doc["accessors"][n]["normalized"] = json!(true);
                }
                match shape {
                    Some(s) => doc["meshes"][i]["primitives"][j]["targets"][s][k] = json!(n),
                    None => doc["meshes"][i]["primitives"][j]["attributes"][k] = json!(n),
                }
            }
            if !colors.is_empty() {
                let n = append(&mut doc, &mut out, &colors, 5123, keep.len(), "VEC4", Some(34962));
                doc["accessors"][n]["normalized"] = json!(true);
                doc["meshes"][i]["primitives"][j]["attributes"]["COLOR_0"] = json!(n);
            }
            let n = append(&mut doc, &mut out, &normals, 5126, keep.len(), "VEC3", Some(34962));
            doc["meshes"][i]["primitives"][j]["attributes"]["NORMAL"] = json!(n);
            first += count;
            let n = append(&mut doc, &mut out, &index, 5125, count, "SCALAR", Some(34963));
            doc["meshes"][i]["primitives"][j]["indices"] = json!(n);
        }
    }
    for k in 0..old["skins"].as_array().map_or(0, Vec::len) {
        if let Some(slot) = old["skins"][k].get("inverseBindMatrices") {
            doc["skins"][k]["inverseBindMatrices"] = carry(&mut doc, &mut out, slot)?;
        }
    }
    for k in 0..old["animations"].as_array().map_or(0, Vec::len) {
        for q in 0..old["animations"][k]["samplers"].as_array().map_or(0, Vec::len) {
            for side in ["input", "output"] {
                doc["animations"][k]["samplers"][q][side] = carry(&mut doc, &mut out, &old["animations"][k]["samplers"][q][side])?;
            }
        }
    }
    Ok(pack_glb(doc, out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use geomeshy_mesh::{prims, rig::{Rig, Skin}};

    fn skinned(m: &geomeshy_mesh::Mesh) -> Vec<u8> {
        let mut r = Rig::new();
        r.add("root", None, Vec3::ZERO, Vec3::Y).unwrap();
        crate::to_skinned_glb(&Skin::bind_distance(m, &r, 0.05, 4.0).unwrap()).unwrap()
    }

    #[test]
    fn a_ball_gets_shared_smooth_vertices_and_a_box_keeps_its_edges() {
        let raw = skinned(&prims::icosphere(1.0, 3, [0.5; 3]).named("ball"));
        let small = weld_glb(&raw, 55.0).unwrap();
        assert!(small.len() * 2 < raw.len(), "{} {}", small.len(), raw.len());
        let (doc, bin) = unpack_glb(&small).unwrap();
        let p = &doc["meshes"][0]["primitives"][0];
        let get = |k: &str| read(&doc, &bin, p["attributes"][k].as_u64().unwrap() as usize).unwrap().0;
        for (a, n) in get("POSITION").chunks_exact(4).zip(get("NORMAL").chunks_exact(4)) {
            let f = |b: &[u8]| f32::from_le_bytes(b.try_into().unwrap());
            assert!((f(a) - f(n)).abs() < 0.05, "the normal of a unit ball is its position");
        }
        assert!(read(&doc, &bin, doc["skins"][0]["inverseBindMatrices"].as_u64().unwrap() as usize).unwrap().0.len() == 64);
        let (doc, _) = unpack_glb(&weld_glb(&skinned(&prims::box_(1.0, 1.0, 1.0, [0.5; 3]).named("b")), 55.0).unwrap()).unwrap();
        let p = &doc["meshes"][0]["primitives"][0];
        assert_eq!(doc["accessors"][p["attributes"]["POSITION"].as_u64().unwrap() as usize]["count"], 24);
        assert_eq!(doc["accessors"][p["indices"].as_u64().unwrap() as usize]["count"], 36);
    }
}
