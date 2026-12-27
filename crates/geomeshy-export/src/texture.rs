//! Library materials on the parts of a finished GLB.
//!
//! Works on the file, not on the mesh, so it is the same for plain models, assets with
//! named materials, rigs and skins. Texture coordinates come from the position: each
//! triangle is painted from the side of a box it looks at, in meters. Maps are stored once
//! for each material, however many parts use it.

use std::collections::{BTreeMap, HashMap};

use geomeshy_materials::{pick, side, Use};
use serde_json::{json, Map, Value};

use crate::{pack_glb, unpack_glb, ExportError, Result};

fn bad(m: &str) -> ExportError {
    ExportError::Invalid(m.into())
}

/// Bytes of one element of an accessor, and all elements next to each other.
fn read(doc: &Value, bin: &[u8], index: usize) -> Result<(usize, Vec<u8>)> {
    let a = &doc["accessors"][index];
    let view = &doc["bufferViews"][a["bufferView"].as_u64().ok_or_else(|| bad("accessor without data"))? as usize];
    let parts = match a["type"].as_str() {
        Some("SCALAR") => 1,
        Some("VEC2") => 2,
        Some("VEC3") => 3,
        Some("VEC4") => 4,
        _ => return Err(bad("unexpected accessor type")),
    };
    let each = parts * match a["componentType"].as_u64() {
        Some(5120 | 5121) => 1,
        Some(5122 | 5123) => 2,
        _ => 4,
    };
    let n = |v: &Value| v.as_u64().unwrap_or(0) as usize;
    let (from, step, count) = (n(&view["byteOffset"]) + n(&a["byteOffset"]), n(&view["byteStride"]).max(each), n(&a["count"]));
    let mut out = Vec::with_capacity(each * count);
    for i in 0..count {
        out.extend(bin.get(from + i * step..from + i * step + each).ok_or_else(|| bad("accessor outside of the file"))?);
    }
    Ok((each, out))
}

fn vec3(b: &[u8], i: usize) -> [f64; 3] {
    [0, 4, 8].map(|k| f64::from(f32::from_le_bytes([b[i * 12 + k], b[i * 12 + k + 1], b[i * 12 + k + 2], b[i * 12 + k + 3]])))
}

struct File {
    doc: Value,
    bin: Vec<u8>,
}

impl File {
    fn push(&mut self, list: &str, v: Value) -> usize {
        if !self.doc[list].is_array() {
            self.doc[list] = json!([]);
        }
        let a = self.doc[list].as_array_mut().expect("list");
        a.push(v);
        a.len() - 1
    }

    fn view(&mut self, bytes: &[u8]) -> usize {
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        let at = self.bin.len();
        self.bin.extend(bytes);
        self.push("bufferViews", json!({"buffer": 0, "byteOffset": at, "byteLength": bytes.len()}))
    }

    /// The same primitive with texture coordinates, and without vertex colors.
    fn dress(&mut self, prim: &Value, u: &Use) -> Result<Value> {
        let index = |v: &Value| v.as_u64().map(|x| x as usize);
        let (_, pos) = read(&self.doc, &self.bin, index(&prim["attributes"]["POSITION"]).ok_or_else(|| bad("primitive without positions"))?)?;
        let indexed = index(&prim["indices"]);
        let order: Vec<usize> = match indexed {
            Some(i) => {
                let (each, b) = read(&self.doc, &self.bin, i)?;
                b.chunks(each).map(|c| c.iter().rev().fold(0usize, |a, x| a << 8 | usize::from(*x))).collect()
            }
            None => (0..pos.len() / 12).collect(),
        };
        if order.iter().any(|i| *i * 12 + 12 > pos.len()) {
            return Err(bad("index outside of the primitive"));
        }
        // A corner shared by two sides of the box needs two texture positions.
        let mut seen: HashMap<(usize, usize), u32> = HashMap::new();
        let (mut from, mut uv, mut tris) = (Vec::new(), Vec::new(), Vec::new());
        for t in order.chunks_exact(3) {
            let p = [vec3(&pos, t[0]), vec3(&pos, t[1]), vec3(&pos, t[2])];
            let e = |k: usize| [0, 1, 2].map(|c| p[k][c] - p[0][c]);
            let (a, b) = (e(1), e(2));
            let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            for (k, i) in t.iter().enumerate() {
                let id = if indexed.is_some() { *seen.entry((*i, side(n))).or_insert(from.len() as u32) } else { from.len() as u32 };
                if id as usize == from.len() {
                    from.push(*i);
                    uv.push(u.uv(p[k], n));
                }
                tris.push(id);
            }
        }
        let again = |f: &mut File, set: &Value| -> Result<Map<String, Value>> {
            let mut out = Map::new();
            for (name, x) in set.as_object().into_iter().flatten().filter(|(n, _)| !n.starts_with("COLOR_") && !n.starts_with("TEXCOORD_") && *n != "TANGENT") {
                let i = index(x).ok_or_else(|| bad("broken attribute"))?;
                let (each, b) = read(&f.doc, &f.bin, i)?;
                let bytes: Vec<u8> = from.iter().flat_map(|k| b[k * each..(k + 1) * each].iter().copied()).collect();
                let view = f.view(&bytes);
                let mut a = f.doc["accessors"][i].clone();
                a["bufferView"] = json!(view);
                a["count"] = json!(from.len());
                a.as_object_mut().map(|a| a.remove("byteOffset"));
                out.insert(name.clone(), json!(f.push("accessors", a)));
            }
            Ok(out)
        };
        let mut attributes = again(self, &prim["attributes"])?;
        let targets = prim["targets"].as_array().into_iter().flatten().map(|t| again(self, t)).collect::<Result<Vec<_>>>()?;
        let bytes: Vec<u8> = uv.iter().flatten().flat_map(|x| (*x as f32).to_le_bytes()).collect();
        let view = self.view(&bytes);
        attributes.insert("TEXCOORD_0".into(), json!(self.push("accessors", json!({"bufferView": view, "componentType": 5126, "count": uv.len(), "type": "VEC2"}))));
        let mut out = prim.clone();
        out["attributes"] = Value::Object(attributes);
        if !targets.is_empty() {
            out["targets"] = json!(targets);
        }
        if indexed.is_some() {
            let bytes: Vec<u8> = tris.iter().flat_map(|x| x.to_le_bytes()).collect();
            let view = self.view(&bytes);
            out["indices"] = json!(self.push("accessors", json!({"bufferView": view, "componentType": 5125, "count": tris.len(), "type": "SCALAR"})));
        }
        Ok(out)
    }

    /// Drop everything no node, skin or animation leads to, so replaced data costs nothing.
    fn compact(self) -> Vec<u8> {
        let File { mut doc, bin } = self;
        let keep = |doc: &mut Value, list: &str, refs: &mut dyn FnMut(&mut Value, &mut dyn FnMut(&mut Value))| {
            let mut map: BTreeMap<u64, u64> = BTreeMap::new();
            refs(doc, &mut |x| {
                if let Some(i) = x.as_u64() {
                    let n = map.len() as u64;
                    *x = json!(*map.entry(i).or_insert(n));
                }
            });
            let old = doc[list].as_array().cloned().unwrap_or_default();
            let mut new = vec![Value::Null; map.len()];
            map.iter().for_each(|(i, n)| new[*n as usize] = old.get(*i as usize).cloned().unwrap_or_default());
            if new.is_empty() {
                doc.as_object_mut().map(|d| d.remove(list));
            } else {
                doc[list] = json!(new);
            }
        };
        fn each<'a>(v: &'a mut Value, list: &str) -> impl Iterator<Item = &'a mut Value> {
            v.get_mut(list).and_then(Value::as_array_mut).into_iter().flatten()
        }
        keep(&mut doc, "meshes", &mut |d, f| each(d, "nodes").filter_map(|n| n.get_mut("mesh")).for_each(&mut *f));
        keep(&mut doc, "materials", &mut |d, f| each(d, "meshes").flat_map(|m| each(m, "primitives")).filter_map(|p| p.get_mut("material")).for_each(&mut *f));
        keep(&mut doc, "accessors", &mut |d, f| {
            for p in each(d, "meshes").flat_map(|m| each(m, "primitives")) {
                p.get_mut("indices").into_iter().for_each(&mut *f);
                p.get_mut("attributes").and_then(Value::as_object_mut).into_iter().flatten().for_each(|(_, x)| f(x));
                each(p, "targets").filter_map(Value::as_object_mut).flatten().for_each(|(_, x)| f(x));
            }
            each(d, "skins").filter_map(|s| s.get_mut("inverseBindMatrices")).for_each(&mut *f);
            for s in each(d, "animations").flat_map(|a| each(a, "samplers")) {
                for k in ["input", "output"] {
                    s.get_mut(k).into_iter().for_each(&mut *f);
                }
            }
        });
        keep(&mut doc, "bufferViews", &mut |d, f| {
            for list in ["accessors", "images"] {
                each(d, list).filter_map(|a| a.get_mut("bufferView")).for_each(&mut *f);
            }
        });
        let mut out = Vec::with_capacity(bin.len());
        for v in each(&mut doc, "bufferViews") {
            let n = |k: &str| v[k].as_u64().unwrap_or(0) as usize;
            let bytes = bin.get(n("byteOffset")..n("byteOffset") + n("byteLength")).unwrap_or_default();
            out.resize(out.len().next_multiple_of(4), 0);
            v["byteOffset"] = json!(out.len());
            out.extend(bytes);
        }
        pack_glb(doc, out)
    }
}

/// Paint the parts of a GLB. Parts that the file does not have are left out: a coarse level
/// of detail may lack some.
pub fn texture_glb(raw: &[u8], uses: &[Use]) -> Result<Vec<u8>> {
    texture_glb_at(raw, uses, usize::MAX)
}

/// [`texture_glb`] with maps of at most `limit` pixels.
pub fn texture_glb_at(raw: &[u8], uses: &[Use], limit: usize) -> Result<Vec<u8>> {
    if uses.is_empty() {
        return Ok(raw.to_vec());
    }
    let (doc, bin) = unpack_glb(raw)?;
    let mut f = File { doc, bin };
    let mut maps: HashMap<(&str, usize), Value> = HashMap::new();
    let mut looks: HashMap<String, usize> = HashMap::new();
    let mut done: HashMap<(u64, Vec<Option<String>>), usize> = HashMap::new();
    for ni in 0..f.doc["nodes"].as_array().map_or(0, Vec::len) {
        let node = f.doc["nodes"][ni].clone();
        let (Some(mesh), name) = (node["mesh"].as_u64(), node["name"].as_str().unwrap_or("")) else { continue };
        let mut m = f.doc["meshes"][mesh as usize].clone();
        let prims = m["primitives"].as_array().cloned().unwrap_or_default();
        let old = |p: &Value| p["material"].as_u64().map_or(Value::Null, |i| f.doc["materials"][i as usize].clone());
        let named = |p: &Value| old(p)["name"].as_str().filter(|n| *n != name).map(String::from);
        let plan: Vec<(Value, String, Option<&Use>)> = prims
            .iter()
            .map(|p| {
                let label = named(p).unwrap_or_else(|| name.into());
                let key = if label == name { label.clone() } else { format!("{name}/{label}") };
                // The report calls it `object/material` even when both are the same word.
                (old(p), label.clone(), pick(uses, &key).or_else(|| pick(uses, &format!("{name}/{label}"))))
            })
            .collect();
        if plan.iter().all(|p| p.2.is_none()) {
            continue;
        }
        let same = (mesh, plan.iter().map(|p| p.2.map(|u| format!("{}/{}", u.part, p.1))).collect::<Vec<_>>());
        if let Some(i) = done.get(&same) {
            f.doc["nodes"][ni]["mesh"] = json!(i);
            continue;
        }
        let mut new = Vec::new();
        for (p, (was, label, u)) in prims.iter().zip(&plan) {
            let Some(u) = u else {
                new.push(p.clone());
                continue;
            };
            let size = u.size.min(limit);
            let mut look = match maps.get(&(u.material.id.as_str(), size)) {
                Some(v) => v.clone(),
                None => {
                    let v = store(&mut f, u, size);
                    maps.insert((&u.material.id, size), v.clone());
                    v
                }
            };
            look["name"] = json!(label);
            // For lists that show one color for a part.
            look["extras"]["geomeshy_color"] = json!(u.color().iter().fold("#".to_string(), |a, x| a + &format!("{:02x}", (x * 255.0).round() as u8)));
            if was["doubleSided"] == json!(true) {
                look["doubleSided"] = json!(true);
            }
            if u.tint != [1.0; 3] {
                let c = u.tint.map(|x| f64::from(x).powf(2.2));
                look["pbrMetallicRoughness"]["baseColorFactor"] = json!([c[0], c[1], c[2], 1.0]);
            }
            let id = look.to_string();
            let at = match looks.get(&id) {
                Some(i) => *i,
                None => {
                    let i = f.push("materials", look);
                    looks.insert(id, i);
                    i
                }
            };
            let mut q = f.dress(p, u)?;
            q["material"] = json!(at);
            new.push(q);
        }
        m["primitives"] = json!(new);
        let at = f.push("meshes", m);
        done.insert(same, at);
        f.doc["nodes"][ni]["mesh"] = json!(at);
    }
    Ok(f.compact())
}

fn store(f: &mut File, u: &Use, size: usize) -> Value {
    let maps = u.material.maps(size);
    if f.doc["samplers"].as_array().is_none_or(Vec::is_empty) {
        f.push("samplers", json!({}));
    }
    // Repeats, and is filtered with mipmaps.
    let sampler = f.push("samplers", json!({"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497}));
    if sampler == 1 && f.doc["samplers"][0] == json!({}) {
        f.doc["samplers"].as_array_mut().expect("list").remove(0);
    }
    let sampler = f.doc["samplers"].as_array().map_or(0, Vec::len) - 1;
    let mut map = |kind: &str, png: &[u8]| {
        let view = f.view(png);
        let image = f.push("images", json!({"bufferView": view, "mimeType": "image/png", "name": format!("{}_{kind}", u.material.id)}));
        json!({"index": f.push("textures", json!({"source": image, "sampler": sampler}))})
    };
    let orm = map("orm", &maps.orm);
    let mut look = json!({"name": "", "extras": {"geomeshy_material": u.material.id},
        "pbrMetallicRoughness": {"baseColorTexture": map("base_color", &maps.base_color), "metallicRoughnessTexture": orm, "metallicFactor": 1.0, "roughnessFactor": 1.0},
        "normalTexture": map("normal", &maps.normal), "occlusionTexture": orm});
    if let Some(e) = &maps.emission {
        look["emissiveTexture"] = map("emission", e);
        look["emissiveFactor"] = json!([1.0, 1.0, 1.0]);
    }
    look
}

#[cfg(test)]
mod tests {
    use super::*;
    use geomeshy_mesh::Mesh;

    fn cube(name: &str, x: f64) -> Mesh {
        geomeshy_mesh::prims::box_(1.0, 1.0, 1.0, [0.5; 3]).move_by(x, 0.0, 0.0).named(name)
    }

    fn uses(v: Value) -> Vec<Use> {
        geomeshy_materials::uses(&v).unwrap()
    }

    #[test]
    fn parts_get_maps_once_and_the_rest_stays() {
        let m = cube("wall", 0.0).add(&cube("floor", 2.0)).add(&cube("lamp", 4.0));
        let raw = crate::to_glb(&m);
        let u = uses(json!({"wall": {"material": "red-brick", "resolution": 128}, "floor": {"material": "red-brick", "resolution": 128, "scale": 2.0}, "elsewhere": "gold"}));
        let glb = texture_glb(&raw, &u).unwrap();
        let (doc, bin) = unpack_glb(&glb).unwrap();
        assert_eq!(doc["images"].as_array().unwrap().len(), 3, "color, normal and orm, shared by both parts");
        let prim = |i: usize| doc["meshes"][doc["nodes"][i]["mesh"].as_u64().unwrap() as usize]["primitives"][0].clone();
        assert!(prim(0)["attributes"]["COLOR_0"].is_null() && prim(2)["attributes"]["COLOR_0"].is_u64(), "{doc}");
        let name = |i: usize| doc["materials"][prim(i)["material"].as_u64().unwrap() as usize]["name"].clone();
        assert_eq!((name(0), name(1), name(2)), (json!("wall"), json!("floor"), Value::Null));
        // Scale 2 covers half as many tiles.
        let span = |i: usize| {
            let (_, b) = read(&doc, &bin, prim(i)["attributes"]["TEXCOORD_0"].as_u64().unwrap() as usize).unwrap();
            let v: Vec<f32> = b.chunks(8).map(|c| f32::from_le_bytes([c[4], c[5], c[6], c[7]])).collect();
            v.iter().fold(f32::MIN, |a, x| a.max(*x)) - v.iter().fold(f32::MAX, |a, x| a.min(*x))
        };
        assert!((span(0) / span(1) - 2.0).abs() < 1e-3);
        assert_eq!(crate::audit::audit(&glb)["ok"], json!(true), "{}", crate::audit::audit(&glb));
        // Nothing of the replaced data is left behind.
        let used: usize = doc["bufferViews"].as_array().unwrap().iter().map(|v| v["byteLength"].as_u64().unwrap() as usize).sum();
        assert!(bin.len() - used < 64);
        assert_eq!(texture_glb(&raw, &[]).unwrap(), raw);
    }

    #[test]
    fn pictures_are_not_mirrored() {
        let u = &uses(json!({"a": "red-brick"}))[0];
        for n in [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]] {
            for turned in [false, true] {
                let u = Use { turned, ..u.clone() };
                // Direction of growing u, and of falling v, from the change along each axis.
                let zero = u.uv([0.0; 3], n);
                let grad = |k: usize| [0, 1, 2].map(|a| { let mut p = [0.0; 3]; p[a] = 1.0; u.uv(p, n)[k] - zero[k] });
                let (t, b) = (grad(0), grad(1).map(|x| -x));
                let c = [t[1] * b[2] - t[2] * b[1], t[2] * b[0] - t[0] * b[2], t[0] * b[1] - t[1] * b[0]];
                assert!((0..3).map(|k| c[k] * n[k]).sum::<f64>() > 0.0, "{n:?} {turned}");
            }
        }
    }
}
