//! Optional PBR materials and rigid pivot animation for GLB exports (port of `assets.py`).
//!
//! `materials`: `{part: {"metallic", "roughness", "base_color": [r,g,b,a], "emissive": [r,g,b]}}`
//! `rig`: `{"joints": {part: {"parent", "pivot": [x,y,z]}},
//!          "animations": [{"name", "tracks": [{"part", "axis": [x,y,z], "keys": [[t, deg], ...]}]}]}`

use std::collections::{HashMap, HashSet};

use geomeshy_mesh::Mesh;
use serde_json::{json, Value};

use crate::{to_glb, ExportError, Result};

const MAGIC: u32 = 0x4654_6C67;
const JSON: u32 = 0x4E4F_534A;
const BIN: u32 = 0x004E_4942;

fn bad(msg: impl Into<String>) -> ExportError {
    ExportError::Invalid(msg.into())
}

fn u32_at(raw: &[u8], at: usize) -> Result<u32> {
    raw.get(at..at + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .ok_or_else(|| bad("truncated GLB"))
}

pub fn unpack_glb(raw: &[u8]) -> Result<(Value, Vec<u8>)> {
    if u32_at(raw, 0)? != MAGIC || u32_at(raw, 4)? != 2 || u32_at(raw, 8)? as usize != raw.len() {
        return Err(bad("expected GLB 2.0"));
    }
    let length = u32_at(raw, 12)? as usize;
    if u32_at(raw, 16)? != JSON {
        return Err(bad("expected JSON chunk"));
    }
    let doc: Value = serde_json::from_slice(
        raw.get(20..20 + length)
            .ok_or_else(|| bad("truncated GLB"))?,
    )
    .map_err(|e| bad(e.to_string()))?;
    let offset = 20 + length;
    let blen = u32_at(raw, offset)? as usize;
    if u32_at(raw, offset + 4)? != BIN || offset + 8 + blen != raw.len() {
        return Err(bad("expected one BIN chunk"));
    }
    Ok((doc, raw[offset + 8..].to_vec()))
}

pub fn pack_glb(mut doc: Value, mut binary: Vec<u8>) -> Vec<u8> {
    doc["buffers"][0]["byteLength"] = json!(binary.len());
    let mut js = serde_json::to_vec(&doc).expect("finite JSON");
    js.resize(js.len().next_multiple_of(4), b' ');
    binary.resize(binary.len().next_multiple_of(4), 0);
    let total = 12 + 8 + js.len() + 8 + binary.len();
    let mut out = Vec::with_capacity(total);
    for x in [MAGIC, 2, total as u32, js.len() as u32, JSON] {
        out.extend(x.to_le_bytes());
    }
    out.extend(js);
    out.extend((binary.len() as u32).to_le_bytes());
    out.extend(BIN.to_le_bytes());
    out.extend(binary);
    out
}

fn vector(v: Option<&Value>, default: &[f64], label: &str) -> Result<Vec<f64>> {
    let Some(v) = v else {
        return Ok(default.to_vec());
    };
    let a = v
        .as_array()
        .ok_or_else(|| bad(format!("invalid {label}")))?;
    let out: Vec<f64> = a.iter().filter_map(Value::as_f64).collect();
    if out.len() != default.len() || a.len() != default.len() || !out.iter().all(|x| x.is_finite())
    {
        return Err(bad(format!("invalid {label}")));
    }
    Ok(out)
}

fn factor(v: Option<&Value>, default: f64, label: &str) -> Result<f64> {
    let x = match v {
        None => default,
        Some(v) => v.as_f64().ok_or_else(|| bad(format!("invalid {label}")))?,
    };
    if !(0.0..=1.0).contains(&x) {
        return Err(bad(format!("invalid {label}")));
    }
    Ok(x)
}

/// GLB of `mesh` with optional materials and rig applied.
pub fn enrich_glb(mesh: &Mesh, materials: Option<&Value>, rig: Option<&Value>) -> Result<Vec<u8>> {
    let (mut doc, mut binary) = unpack_glb(&to_glb(mesh))?;
    let names: Vec<String> = doc["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["name"].as_str().unwrap_or("").to_string())
        .collect();
    let nodes: HashMap<String, usize> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (n.clone(), i))
        .collect();
    if nodes.len() != names.len() {
        return Err(bad("duplicate GLB node names"));
    }
    if let Some(mats) = materials.and_then(Value::as_object) {
        for (name, spec) in mats {
            let &ni = nodes
                .get(name)
                .ok_or_else(|| bad(format!("unknown material part: {name}")))?;
            let color = vector(spec.get("base_color"), &[1.0, 1.0, 1.0, 1.0], "base color")?;
            let emission = vector(spec.get("emissive"), &[0.0, 0.0, 0.0], "emissive")?;
            if !color
                .iter()
                .chain(&emission)
                .all(|x| (0.0..=1.0).contains(x))
            {
                return Err(bad("material factors must lie in [0,1]"));
            }
            let material = json!({"name": name, "pbrMetallicRoughness": {
                "metallicFactor": factor(spec.get("metallic"), 0.0, "metallic")?,
                "roughnessFactor": factor(spec.get("roughness"), 0.85, "roughness")?,
                "baseColorFactor": color}, "emissiveFactor": emission});
            let idx = doc["materials"].as_array().unwrap().len();
            doc["materials"].as_array_mut().unwrap().push(material);
            let mi = doc["nodes"][ni]["mesh"].as_u64().unwrap() as usize;
            for prim in doc["meshes"][mi]["primitives"].as_array_mut().unwrap() {
                prim["material"] = json!(idx);
            }
        }
    }
    let Some(rig) = rig.filter(|r| !r.is_null()) else {
        return Ok(pack_glb(doc, binary));
    };

    let empty = serde_json::Map::new();
    let joints = rig
        .get("joints")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    if joints.keys().any(|k| !nodes.contains_key(k)) {
        return Err(bad("unknown rig component"));
    }
    let mut pivots: HashMap<&str, Vec<f64>> = HashMap::new();
    let mut parents: HashMap<&str, Option<String>> = HashMap::new();
    for name in &names {
        let spec = joints.get(name);
        pivots.insert(
            name,
            vector(spec.and_then(|s| s.get("pivot")), &[0.0; 3], "pivot")?,
        );
        let parent = spec
            .and_then(|s| s.get("parent"))
            .and_then(Value::as_str)
            .map(str::to_string);
        if let Some(p) = &parent {
            if !nodes.contains_key(p) {
                return Err(bad("unknown rig parent"));
            }
        }
        parents.insert(name, parent);
    }
    for name in &names {
        let mut seen = HashSet::new();
        let mut cur = Some(name.clone());
        while let Some(c) = cur {
            if !seen.insert(c.clone()) {
                return Err(bad("cyclic rig"));
            }
            cur = parents[c.as_str()].clone();
        }
    }
    let mut wrappers: HashMap<String, usize> = HashMap::new();
    for name in &names {
        let i = nodes[name];
        let pivot = &pivots[name.as_str()];
        let origin = match &parents[name.as_str()] {
            Some(p) => pivots[p.as_str()].clone(),
            None => vec![0.0; 3],
        };
        doc["nodes"][i]["translation"] = json!(pivot.iter().map(|x| -x).collect::<Vec<_>>());
        let w = doc["nodes"].as_array().unwrap().len();
        wrappers.insert(name.clone(), w);
        let t: Vec<f64> = (0..3).map(|k| pivot[k] - origin[k]).collect();
        doc["nodes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"name": format!("{name}_pivot"), "translation": t, "children": [i]}));
    }
    let mut roots = Vec::new();
    for name in &names {
        let w = wrappers[name];
        match &parents[name.as_str()] {
            None => roots.push(w),
            Some(p) => doc["nodes"][wrappers[p]]["children"]
                .as_array_mut()
                .unwrap()
                .push(json!(w)),
        }
    }
    doc["scenes"][0]["nodes"] = json!(roots);

    let mut accessor = |doc: &mut Value, values: &[f32], kind: &str, count: usize| -> usize {
        let off = binary.len();
        for v in values {
            binary.extend(v.to_le_bytes());
        }
        let idx = doc["bufferViews"].as_array().unwrap().len();
        doc["bufferViews"]
            .as_array_mut()
            .unwrap()
            .push(json!({"buffer": 0, "byteOffset": off, "byteLength": values.len() * 4}));
        let mut a = json!({"bufferView": idx, "componentType": 5126, "count": count, "type": kind});
        if kind == "SCALAR" {
            let lo = values.iter().cloned().fold(f32::INFINITY, f32::min) as f64;
            let hi = values.iter().cloned().fold(f32::NEG_INFINITY, f32::max) as f64;
            a["min"] = json!([lo]);
            a["max"] = json!([hi]);
        }
        doc["accessors"].as_array_mut().unwrap().push(a);
        doc["accessors"].as_array().unwrap().len() - 1
    };

    let mut animations = Vec::new();
    for clip in rig
        .get("animations")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let (mut samplers, mut channels) = (Vec::new(), Vec::new());
        let mut seen = HashSet::new();
        for track in clip["tracks"]
            .as_array()
            .ok_or_else(|| bad("invalid tracks"))?
        {
            let part = track["part"].as_str().unwrap_or("");
            if !wrappers.contains_key(part) || !seen.insert(part.to_string()) {
                return Err(bad("unknown or repeated animation part"));
            }
            let axis = vector(track.get("axis"), &[0.0; 3], "rotation axis")?;
            let norm = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
            if norm == 0.0 {
                return Err(bad("zero rotation axis"));
            }
            let keys: Vec<(f64, f64)> = track["keys"]
                .as_array()
                .ok_or_else(|| bad("invalid rotation keys"))?
                .iter()
                .map(|k| {
                    match k
                        .as_array()
                        .map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<_>>())
                    {
                        Some(a) if a.len() == 2 && a.iter().all(|x| x.is_finite()) => {
                            Ok((a[0], a[1]))
                        }
                        _ => Err(bad("invalid rotation keys")),
                    }
                })
                .collect::<Result<_>>()?;
            if keys.is_empty() {
                return Err(bad("invalid rotation keys"));
            }
            let times: Vec<f32> = keys.iter().map(|k| k.0 as f32).collect();
            if times[0] < 0.0 || times.windows(2).any(|w| w[1] <= w[0]) {
                return Err(bad("key times must increase"));
            }
            let quat: Vec<f32> = keys
                .iter()
                .flat_map(|&(_, deg)| {
                    let h = deg.to_radians() / 2.0;
                    let s = h.sin();
                    [
                        axis[0] / norm * s,
                        axis[1] / norm * s,
                        axis[2] / norm * s,
                        h.cos(),
                    ]
                    .map(|x| x as f32)
                })
                .collect();
            let input = accessor(&mut doc, &times, "SCALAR", times.len());
            let output = accessor(&mut doc, &quat, "VEC4", keys.len());
            samplers.push(json!({"input": input, "output": output, "interpolation": "LINEAR"}));
            channels.push(json!({"sampler": samplers.len() - 1, "target": {"node": wrappers[part], "path": "rotation"}}));
        }
        if !channels.is_empty() {
            animations
                .push(json!({"name": clip["name"], "samplers": samplers, "channels": channels}));
        }
    }
    if !animations.is_empty() {
        doc["animations"] = json!(animations);
    }
    Ok(pack_glb(doc, binary))
}

#[cfg(test)]
mod tests {
    use super::*;
    use geomeshy_mesh::prims::box_;

    fn arm() -> Mesh {
        Mesh::join([
            &box_(0.6, 0.2, 0.5, [0.8; 3])
                .move_by(0.0, 0.1, 0.0)
                .named("base"),
            &box_(0.2, 0.6, 0.2, [0.3, 0.5, 0.8])
                .move_by(0.0, 0.5, 0.0)
                .named("arm"),
        ])
    }

    #[test]
    fn materials_and_rig() {
        let mats = json!({"arm": {"metallic": 0.4, "roughness": 0.45}});
        let rig = json!({"joints": {"arm": {"parent": "base", "pivot": [0, 0.2, 0]}},
            "animations": [{"name": "wave", "tracks": [{"part": "arm", "axis": [0, 0, 1], "keys": [[0, 0], [1, 40]]}]}]});
        let raw = enrich_glb(&arm(), Some(&mats), Some(&rig)).unwrap();
        let (doc, _) = unpack_glb(&raw).unwrap();
        assert_eq!(doc["materials"].as_array().unwrap().len(), 2);
        assert_eq!(doc["scenes"][0]["nodes"], json!([2]));
        assert_eq!(doc["nodes"][2]["children"], json!([0, 3]));
        assert_eq!(
            doc["animations"][0]["channels"][0]["target"]["node"],
            json!(3)
        );
    }

    #[test]
    fn rejects_bad_specs() {
        assert!(enrich_glb(&arm(), Some(&json!({"nope": {}})), None).is_err());
        assert!(enrich_glb(&arm(), Some(&json!({"arm": {"metallic": 2}})), None).is_err());
        let cyc = json!({"joints": {"arm": {"parent": "base"}, "base": {"parent": "arm"}}});
        assert!(enrich_glb(&arm(), None, Some(&cyc)).is_err());
        let keys = json!({"animations": [{"name": "x", "tracks": [{"part": "arm", "axis": [0, 1, 0], "keys": [[1, 0], [0, 1]]}]}]});
        assert!(enrich_glb(&arm(), None, Some(&keys)).is_err());
    }
}
