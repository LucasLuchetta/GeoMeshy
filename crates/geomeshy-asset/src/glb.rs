//! GLB writer: one node per object, one indexed primitive per named material.
use std::collections::HashMap;

use geomeshy_core::{Rgb, Vec3};
use geomeshy_export::pack_glb;
use serde_json::{json, Value};

use crate::Baked;

/// Look of a named material. Engines may replace it by name; other viewers use it.
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub name: String,
    /// sRGB, multiplied by the vertex colors.
    pub color: Rgb,
    pub metallic: f64,
    pub roughness: f64,
    /// 0 to 1, emits `color`.
    pub glow: f64,
    /// 0 to 1: water, glass and gems. 1 lets light through without losing any with depth.
    pub clear: f64,
    /// Light is already in the colors; toon renders add no shading or shadow.
    pub painted: bool,
    pub double_sided: bool,
}

impl Material {
    pub fn named(name: &str) -> Material {
        Material {
            name: name.into(),
            color: [1.0; 3],
            metallic: 0.0,
            roughness: 0.8,
            glow: 0.0,
            clear: 0.0,
            painted: false,
            double_sided: true,
        }
    }
}

struct Buffer {
    bin: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Buffer {
    fn push(&mut self, data: Vec<u8>, target: u32, mut accessor: Value) -> usize {
        while self.bin.len() % 4 != 0 {
            self.bin.push(0);
        }
        accessor["bufferView"] = json!(self.views.len());
        self.views.push(json!({"buffer": 0, "byteOffset": self.bin.len(),
                               "byteLength": data.len(), "target": target}));
        self.bin.extend(data);
        self.accessors.push(accessor);
        self.accessors.len() - 1
    }
}

pub fn to_glb(objects: &[Baked], materials: &[Material]) -> Vec<u8> {
    let mut b = Buffer {
        bin: Vec::new(),
        views: Vec::new(),
        accessors: Vec::new(),
    };
    let mut names: Vec<&str> = Vec::new();
    let (mut meshes, mut nodes) = (Vec::new(), Vec::new());
    for o in objects {
        let mut primitives = Vec::new();
        for (mi, mat) in o.mats.iter().enumerate() {
            let (mut pos, mut nrm, mut col) = (Vec::new(), Vec::new(), Vec::new());
            let mut index: Vec<u32> = Vec::new();
            let mut seen: HashMap<(u32, [i32; 3]), u32> = HashMap::new();
            let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
            for (t, tri) in o.f.iter().enumerate() {
                if o.mat[t] as usize != mi {
                    continue;
                }
                for k in 0..3 {
                    let n = o.n[t][k].to_array();
                    let key = (tri[k], n.map(|x| (x * 1e4).round() as i32));
                    let next = seen.len() as u32;
                    let id = *seen.entry(key).or_insert_with(|| {
                        let p = o.v[tri[k] as usize].to_array().map(|x| x as f32);
                        for a in 0..3 {
                            lo[a] = lo[a].min(p[a]);
                            hi[a] = hi[a].max(p[a]);
                            pos.extend(p[a].to_le_bytes());
                        }
                        for x in n {
                            nrm.extend((x as f32).to_le_bytes());
                        }
                        let c = o.c[tri[k] as usize];
                        for x in [c[0], c[1], c[2], 1.0] {
                            let q = (x.clamp(0.0, 1.0) * 65535.0).round() as u16;
                            col.extend(q.to_le_bytes());
                        }
                        next
                    });
                    index.push(id);
                }
            }
            if index.is_empty() {
                continue;
            }
            let material = names.iter().position(|n| n == mat).unwrap_or_else(|| {
                names.push(mat);
                names.len() - 1
            });
            let count = seen.len();
            let f = |v: [f32; 3]| v.map(|x| x as f64);
            let p = b.push(
                pos,
                34962,
                json!({"componentType": 5126, "count": count, "type": "VEC3", "min": f(lo), "max": f(hi)}),
            );
            let n = b.push(
                nrm,
                34962,
                json!({"componentType": 5126, "count": count, "type": "VEC3"}),
            );
            let c = b.push(
                col,
                34962,
                json!({"componentType": 5123, "normalized": true, "count": count, "type": "VEC4"}),
            );
            let small = count < 65535;
            let bytes = if small {
                index
                    .iter()
                    .flat_map(|&i| (i as u16).to_le_bytes())
                    .collect()
            } else {
                index.iter().flat_map(|i| i.to_le_bytes()).collect()
            };
            let i = b.push(
                bytes,
                34963,
                json!({"componentType": if small { 5123 } else { 5125 },
                       "count": index.len(), "type": "SCALAR"}),
            );
            primitives.push(json!({"attributes": {"POSITION": p, "NORMAL": n, "COLOR_0": c},
                                   "indices": i, "material": material}));
        }
        let mut node = json!({"mesh": meshes.len(), "name": o.name});
        if o.place != Vec3::ZERO {
            node["translation"] = json!(o.place.to_array());
        }
        nodes.push(node);
        meshes.push(json!({"name": o.name, "primitives": primitives}));
    }
    let mats: Vec<Value> = names
        .iter()
        .map(|name| {
            let m = materials
                .iter()
                .find(|m| m.name == *name)
                .cloned()
                .unwrap_or_else(|| Material::named(name));
            let c = m.color.map(crate::bake::to_linear);
            let mut v = json!({"name": name, "doubleSided": m.double_sided, "pbrMetallicRoughness": {
                "baseColorFactor": [c[0], c[1], c[2], 1.0],
                "metallicFactor": m.metallic, "roughnessFactor": m.roughness}});
            if m.glow > 0.0 {
                v["emissiveFactor"] = json!(c.map(|x| x * m.glow));
            }
            if m.clear > 0.0 {
                v["extensions"] = json!({"KHR_materials_transmission": {"transmissionFactor": m.clear}, "KHR_materials_ior": {"ior": 1.33}});
            }
            v
        })
        .collect();
    while b.bin.len() % 4 != 0 {
        b.bin.push(0);
    }
    let mut doc = json!({
        "asset": {"version": "2.0", "generator": "GeoMeshy"},
        "scene": 0, "scenes": [{"nodes": (0..nodes.len()).collect::<Vec<_>>()}],
        "nodes": nodes, "meshes": meshes, "materials": mats,
        "buffers": [{"byteLength": b.bin.len()}],
        "bufferViews": b.views, "accessors": b.accessors,
    });
    if doc["materials"].as_array().is_some_and(|m| m.iter().any(|m| m.get("extensions").is_some())) {
        doc["extensionsUsed"] = json!(["KHR_materials_ior", "KHR_materials_transmission"]);
    }
    pack_glb(doc, b.bin)
}
