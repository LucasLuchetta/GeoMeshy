//! Rebuilds an exported GLB with textured vertex streams. Nodes, names, pivots, material
//! factors and rigid animations are those of the original file.
use std::collections::HashMap;

use geomeshy_core::Vec3;
use geomeshy_export::{pack_glb, unpack_glb};
use serde_json::{json, Value};

use crate::{Bake, Part, Result};

#[derive(Default)]
struct Buffer {
    bin: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Buffer {
    fn view(&mut self, data: &[u8], target: Option<u32>) -> usize {
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        let mut v = json!({"buffer": 0, "byteOffset": self.bin.len(), "byteLength": data.len()});
        if let Some(t) = target {
            v["target"] = json!(t);
        }
        self.bin.extend_from_slice(data);
        self.views.push(v);
        self.views.len() - 1
    }
    fn accessor(&mut self, data: &[u8], target: Option<u32>, mut a: Value) -> usize {
        a["bufferView"] = json!(self.view(data, target));
        self.accessors.push(a);
        self.accessors.len() - 1
    }
    fn floats(&mut self, v: &[f32], count: usize, kind: &str, bounds: bool) -> usize {
        let mut a = json!({"componentType": 5126, "count": count, "type": kind});
        if bounds && count > 0 {
            let n = v.len() / count;
            let of = |k: usize| v.iter().skip(k).step_by(n).copied();
            a["min"] = (0..n).map(|k| of(k).fold(f32::INFINITY, f32::min) as f64).collect();
            a["max"] = (0..n).map(|k| of(k).fold(f32::NEG_INFINITY, f32::max) as f64).collect();
        }
        let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
        self.accessor(&bytes, Some(34962), a)
    }
}

/// The model with its light in the color, shown as it is: no other light changes it.
pub fn lit_glb(base: &[u8], parts: &[Part], bake: &Bake) -> Result<Vec<u8>> {
    let maps = crate::Maps { color: bake.maps.lit.clone(), ..Default::default() };
    let raw = textured_glb(base, parts, &Bake { maps, ..bake.clone() })?;
    let (mut doc, bin) = unpack_glb(&raw).map_err(|e| e.to_string())?;
    for m in doc.get_mut("materials").and_then(Value::as_array_mut).into_iter().flatten() {
        m["extensions"]["KHR_materials_unlit"] = json!({});
        m.as_object_mut().map(|m| m.remove("emissiveFactor"));
    }
    let used = doc["extensionsUsed"].as_array().cloned().unwrap_or_default();
    doc["extensionsUsed"] = used.into_iter().filter(|x| x != "KHR_materials_unlit").chain([json!("KHR_materials_unlit")]).collect();
    Ok(pack_glb(doc, bin))
}

/// `base` is the vertex-colored GLB of the same model: its primitives, in order, are
/// `parts`, the model given to [`crate::bake`].
pub fn textured_glb(base: &[u8], parts: &[Part], bake: &Bake) -> Result<Vec<u8>> {
    let (mut doc, old) = unpack_glb(base).map_err(|e| e.to_string())?;
    let mut b = Buffer::default();
    let mut first = 0;
    let mut left = parts.iter();
    for prim in doc["meshes"]
        .as_array_mut()
        .into_iter()
        .flatten()
        .flat_map(|m| m["primitives"].as_array_mut().into_iter().flatten())
    {
        let part = left.next().ok_or("textured glb: the file has more primitives than the model")?;
        let (mut pos, mut nrm, mut tan, mut uv, mut col) = (vec![], vec![], vec![], vec![], vec![]);
        let mut seen: HashMap<[u32; 15], u32> = HashMap::new();
        let mut index: Vec<u32> = Vec::with_capacity(part.p.len() * 3);
        for t in 0..part.p.len() {
            for k in 0..3 {
                let f = |v: Vec3| v.to_array().map(|x| x as f32);
                let (p, n, g) = (f(part.p[t][k]), f(part.n[t][k]), f(bake.tangents[first + t][k]));
                let (q, c) = (bake.uv.uv[first + t][k].map(|x| x as f32), part.c[t][k].map(|x| x as f32));
                // Corners merge when nothing a shader could tell apart differs.
                let round = |x: f32| (x * 1e4).round() as i32 as u32;
                let mut key = [0u32; 15];
                for (slot, x) in key.iter_mut().zip(p.map(f32::to_bits).into_iter()
                    .chain(n.map(round)).chain(g.map(round)).chain(q.map(f32::to_bits)).chain(c.map(f32::to_bits)))
                {
                    *slot = x;
                }
                key[14] = 0;
                let next = seen.len() as u32;
                index.push(*seen.entry(key).or_insert_with(|| {
                    pos.extend(p);
                    nrm.extend(n);
                    tan.extend([g[0], g[1], g[2], 1.0]);
                    uv.extend(q);
                    col.extend(c);
                    next
                }));
            }
        }
        first += part.p.len();
        let count = seen.len();
        let mut a = json!({
            "POSITION": b.floats(&pos, count, "VEC3", true),
            "NORMAL": b.floats(&nrm, count, "VEC3", false),
            "TANGENT": b.floats(&tan, count, "VEC4", false),
            "TEXCOORD_0": b.floats(&uv, count, "VEC2", false),
        });
        if bake.maps.color.is_none() {
            a["COLOR_0"] = json!(b.floats(&col, count, "VEC3", false));
        }
        prim["attributes"] = a;
        let small = count < 65535;
        let bytes: Vec<u8> = if small {
            index.iter().flat_map(|&i| (i as u16).to_le_bytes()).collect()
        } else {
            index.iter().flat_map(|i| i.to_le_bytes()).collect()
        };
        let kind = if small { 5123 } else { 5125 };
        prim["indices"] =
            json!(b.accessor(&bytes, Some(34963), json!({"componentType": kind, "count": index.len(), "type": "SCALAR"})));
    }
    if left.next().is_some() {
        return Err("textured glb: the file has fewer primitives than the model".into());
    }
    // Animation keys are the only other data in these files.
    let (views, accessors) = (doc["bufferViews"].clone(), doc["accessors"].clone());
    for clip in doc.get_mut("animations").and_then(Value::as_array_mut).into_iter().flatten() {
        for s in clip["samplers"].as_array_mut().into_iter().flatten() {
            for end in ["input", "output"] {
                let mut a = accessors[s[end].as_u64().unwrap_or(u64::MAX) as usize].clone();
                let v = &views[a["bufferView"].as_u64().unwrap_or(u64::MAX) as usize];
                let (at, len) = (v["byteOffset"].as_u64().unwrap_or(0) as usize, v["byteLength"].as_u64().unwrap_or(0) as usize);
                let data = old.get(at..at + len).ok_or("textured glb: bad animation data")?;
                a["byteOffset"] = json!(0);
                s[end] = json!(b.accessor(data, None, a));
            }
        }
    }
    let mut images = Vec::new();
    let mut texture = |map: &Option<crate::Map>, name: &str| -> Result<Option<Value>> {
        let Some(map) = map else { return Ok(None) };
        images.push(json!({"name": name, "mimeType": "image/png", "bufferView": b.view(&map.png()?, None)}));
        Ok(Some(json!({"index": images.len() - 1})))
    };
    let (color, normal) = (texture(&bake.maps.color, "color")?, texture(&bake.maps.normal, "normal")?);
    // Occlusion has its place in the red of the shared map.
    let orm = texture(&bake.maps.orm, "occlusion_roughness_metal")?;
    let ao = if bake.maps.ao.is_some() && orm.is_some() { orm.clone() } else { texture(&bake.maps.ao, "occlusion")? };
    let glow = texture(&bake.maps.glow, "glow")?;
    for m in doc.get_mut("materials").and_then(Value::as_array_mut).into_iter().flatten() {
        if let Some(t) = &color {
            let pbr = &mut m["pbrMetallicRoughness"];
            let alpha = pbr["baseColorFactor"][3].as_f64().unwrap_or(1.0);
            // The material color is already in the texture.
            pbr["baseColorFactor"] = json!([1.0, 1.0, 1.0, alpha]);
            pbr["baseColorTexture"] = t.clone();
        }
        if let Some(t) = &orm {
            let pbr = &mut m["pbrMetallicRoughness"];
            (pbr["metallicFactor"], pbr["roughnessFactor"]) = (json!(1.0), json!(1.0));
            pbr["metallicRoughnessTexture"] = t.clone();
        }
        if let Some(t) = &glow {
            m["emissiveFactor"] = json!([1.0, 1.0, 1.0]);
            m["emissiveTexture"] = t.clone();
        }
        if let Some(t) = &normal {
            m["normalTexture"] = t.clone();
        }
        if let Some(t) = &ao {
            m["occlusionTexture"] = t.clone();
        }
    }
    if !images.is_empty() {
        doc["textures"] = (0..images.len()).map(|i| json!({"source": i, "sampler": 0})).collect();
        // Trilinear, clamped: the atlas does not tile.
        doc["samplers"] = json!([{"magFilter": 9729, "minFilter": 9987, "wrapS": 33071, "wrapT": 33071}]);
        doc["images"] = json!(images);
    }
    doc["bufferViews"] = json!(b.views);
    doc["accessors"] = json!(b.accessors);
    Ok(pack_glb(doc, b.bin))
}
