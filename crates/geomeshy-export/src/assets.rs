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
    if rig.get("skin").and_then(Value::as_bool) == Some(true) {
        apply_rigid_skin(&mut doc, &mut binary, &names, &nodes, &wrappers, &pivots)?;
    }
    Ok(pack_glb(doc, binary))
}

/// Convert pivot-animated rigid parts into one glTF skin. Each vertex follows
/// exactly one joint. Positions remain in world bind coordinates; inverse
/// bind matrices cancel the rest-pose pivot. No smooth weights are inferred.
fn apply_rigid_skin(
    doc: &mut Value,
    binary: &mut Vec<u8>,
    names: &[String],
    nodes: &HashMap<String, usize>,
    wrappers: &HashMap<String, usize>,
    pivots: &HashMap<&str, Vec<f64>>,
) -> Result<()> {
    if names.is_empty() || names.len() > u16::MAX as usize + 1 {
        return Err(bad("rigid skin requires 1..65536 joints"));
    }
    let roots = doc["scenes"][0]["nodes"].as_array().unwrap().clone();
    let root = doc["nodes"].as_array().unwrap().len();
    doc["nodes"].as_array_mut().unwrap().push(json!({
        "name": "skeleton_root", "children": roots
    }));
    let mut inverse = Vec::with_capacity(names.len() * 64);
    for name in names {
        let p = &pivots[name.as_str()];
        let mat = [
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            -(p[0] as f32), -(p[1] as f32), -(p[2] as f32), 1.0,
        ];
        inverse.extend(mat.iter().flat_map(|x| x.to_le_bytes()));
    }
    let ibm = append_skin_accessor(doc, binary, &inverse, 5126, "MAT4", names.len());
    let joints: Vec<usize> = names.iter().map(|n| wrappers[n]).collect();
    doc["skins"] = json!([{"name": "Rigid parts", "joints": joints,
        "inverseBindMatrices": ibm, "skeleton": root}]);
    let mut scene_roots = vec![root];
    for (joint, name) in names.iter().enumerate() {
        let ni = nodes[name];
        let wi = wrappers[name];
        let children = doc["nodes"][wi]["children"].as_array_mut().unwrap();
        children.retain(|c| c.as_u64() != Some(ni as u64));
        if children.is_empty() {
            doc["nodes"][wi].as_object_mut().unwrap().remove("children");
        }
        doc["nodes"][ni].as_object_mut().unwrap().remove("translation");
        doc["nodes"][ni]["skin"] = json!(0);
        scene_roots.push(ni);
        let mi = doc["nodes"][ni]["mesh"].as_u64().unwrap() as usize;
        let nprim = doc["meshes"][mi]["primitives"].as_array().unwrap().len();
        for pi in 0..nprim {
            let pos = doc["meshes"][mi]["primitives"][pi]["attributes"]["POSITION"]
                .as_u64().unwrap() as usize;
            let count = doc["accessors"][pos]["count"].as_u64().unwrap() as usize;
            let mut indices = Vec::with_capacity(count * 8);
            let mut weights = Vec::with_capacity(count * 16);
            for _ in 0..count {
                for j in [joint as u16, 0, 0, 0] {
                    indices.extend(j.to_le_bytes());
                }
                for w in [1.0f32, 0.0, 0.0, 0.0] {
                    weights.extend(w.to_le_bytes());
                }
            }
            let j = append_skin_accessor(doc, binary, &indices, 5123, "VEC4", count);
            let w = append_skin_accessor(doc, binary, &weights, 5126, "VEC4", count);
            let a = &mut doc["meshes"][mi]["primitives"][pi]["attributes"];
            a["JOINTS_0"] = json!(j);
            a["WEIGHTS_0"] = json!(w);
        }
    }
    doc["scenes"][0]["nodes"] = json!(scene_roots);
    Ok(())
}

fn append_skin_accessor(
    doc: &mut Value,
    binary: &mut Vec<u8>,
    data: &[u8],
    component: u32,
    kind: &str,
    count: usize,
) -> usize {
    binary.resize(binary.len().next_multiple_of(4), 0);
    let offset = binary.len();
    binary.extend_from_slice(data);
    let view = doc["bufferViews"].as_array().unwrap().len();
    doc["bufferViews"].as_array_mut().unwrap().push(json!({
        "buffer": 0, "byteOffset": offset, "byteLength": data.len()
    }));
    let acc = doc["accessors"].as_array().unwrap().len();
    doc["accessors"].as_array_mut().unwrap().push(json!({
        "bufferView": view, "componentType": component, "count": count, "type": kind
    }));
    acc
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
    fn rigid_skin_exports_joint_weights_and_bind_matrices() {
        let rig = json!({"skin": true, "joints": {
            "arm": {"parent": "base", "pivot": [0, 0.2, 0]}
        }, "animations": [{"name": "wave", "tracks": [
            {"part": "arm", "axis": [0, 0, 1], "keys": [[0, 0], [1, 40]]}
        ]}]});
        let (doc, bin) = unpack_glb(&enrich_glb(&arm(), None, Some(&rig)).unwrap()).unwrap();
        assert_eq!(doc["skins"][0]["joints"], json!([2, 3]));
        assert_eq!(doc["skins"][0]["skeleton"], json!(4));
        assert_eq!(doc["scenes"][0]["nodes"], json!([4, 0, 1]));
        assert_eq!(doc["nodes"][1]["skin"], json!(0));
        assert!(doc["nodes"][1].get("translation").is_none());
        assert_eq!(doc["nodes"][2]["children"], json!([3]));
        assert!(doc["nodes"][3].get("children").is_none());
        let attr = &doc["meshes"][1]["primitives"][0]["attributes"];
        let accessor_offset = |idx: &Value| {
            let a = &doc["accessors"][idx.as_u64().unwrap() as usize];
            doc["bufferViews"][a["bufferView"].as_u64().unwrap() as usize]["byteOffset"]
                .as_u64().unwrap() as usize
        };
        let j = accessor_offset(&attr["JOINTS_0"]);
        let w = accessor_offset(&attr["WEIGHTS_0"]);
        assert_eq!(&bin[j..j + 8], &[1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(f32::from_le_bytes(bin[w..w+4].try_into().unwrap()), 1.0);
        let i = accessor_offset(&doc["skins"][0]["inverseBindMatrices"]) + 64 + 13 * 4;
        assert!((f32::from_le_bytes(bin[i..i+4].try_into().unwrap()) + 0.2).abs() < 1e-6);
        assert_eq!(doc["animations"][0]["channels"][0]["target"]["node"], json!(3));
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
