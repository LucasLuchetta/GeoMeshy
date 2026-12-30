//! Exporters: GLB 2.0 (one node per named layer), OBJ with vertex colors, binary STL,
//! PBR materials and rigid pivot animation, and a self-contained HTML viewer.
//!
//! Port of the export half of `mesh.py`, plus `assets.py` and `viewer.py`.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use geomeshy_core::Vec3;
use geomeshy_mesh::{q5, Mesh};
use serde_json::{json, Map, Value};

pub mod assets;
pub mod audit;
pub mod texture;
pub mod viewer;
pub mod skin;
mod weld;
mod atlas;
pub use atlas::{to_textured_glb, Atlas};
pub use weld::weld_glb;
pub use skin::{to_skinned_glb,to_animated_glb};

pub use assets::{enrich_glb, pack_glb, unpack_glb};
pub use texture::{texture_glb, texture_glb_at};
pub use viewer::html;

#[derive(Debug)]
pub enum ExportError {
    Io(std::io::Error),
    Format(String),
    Invalid(String),
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExportError::Io(e) => write!(f, "{e}"),
            ExportError::Format(e) => write!(f, "unknown format {e}"),
            ExportError::Invalid(e) => f.write_str(e),
        }
    }
}
impl std::error::Error for ExportError {}
impl From<std::io::Error> for ExportError {
    fn from(e: std::io::Error) -> Self {
        ExportError::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, ExportError>;

/// Write `.glb`, `.obj` or `.stl` by extension, creating parent folders.
pub fn export(m: &Mesh, path: &Path) -> Result<()> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir)?;
        }
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let bytes = match ext.as_str() {
        "glb" => to_glb(m),
        "obj" => to_obj(m).into_bytes(),
        "stl" => to_stl(m),
        _ => return Err(ExportError::Format(format!(".{ext}"))),
    };
    std::fs::write(path, bytes)?;
    Ok(())
}

/// OBJ with colors per (unwelded) vertex so any viewer shows them.
pub fn to_obj(m: &Mesh) -> String {
    let mut s = String::with_capacity(m.f.len() * 120);
    let _ = writeln!(s, "# GeoMeshy  {} triangles", m.f.len());
    for (i, c) in m.c.iter().enumerate() {
        for p in m.tri(i) {
            let _ = writeln!(
                s,
                "v {:.5} {:.5} {:.5} {:.3} {:.3} {:.3}",
                p.x, p.y, p.z, c[0], c[1], c[2]
            );
        }
    }
    for i in 0..m.f.len() {
        let _ = writeln!(s, "f {} {} {}", 3 * i + 1, 3 * i + 2, 3 * i + 3);
    }
    s
}

/// Binary STL.
pub fn to_stl(m: &Mesh) -> Vec<u8> {
    let mut out = Vec::with_capacity(84 + m.f.len() * 50);
    let mut head = b"GeoMeshy".to_vec();
    head.resize(80, b' ');
    out.extend(head);
    out.extend((m.f.len() as u32).to_le_bytes());
    for (i, n) in m.face_normals().iter().enumerate() {
        for v in std::iter::once(*n).chain(m.tri(i)) {
            for x in v.to_array() {
                out.extend((x as f32).to_le_bytes());
            }
        }
        out.extend(0u16.to_le_bytes());
    }
    out
}

/// sRGB palette -> linear vertex colors, as glTF expects.
fn linear(c: [f64; 3]) -> [f64; 3] {
    c.map(|x| x.clamp(0.0, 1.0).powf(2.2))
}

/// A direction of length 1. A face without area has none, and glTF does not allow zero: up.
fn unit(v: Vec3) -> Vec3 {
    let l = v.length();
    if l < 1e-12 { Vec3::new(0.0, 1.0, 0.0) } else { v / l }
}

/// Welded, area-weighted normals and color blending for a smooth layer.
fn smooth_arrays(m: &Mesh, idx: &[usize]) -> (Vec<Vec3>, Vec<Vec3>, Vec<[f64; 3]>) {
    let mut ids: HashMap<[i64; 3], usize> = HashMap::new();
    let mut first: Vec<Vec3> = Vec::new();
    let weld: Vec<usize> =
        m.v.iter()
            .map(|p| {
                let k = [q5(p.x), q5(p.y), q5(p.z)];
                let n = ids.len();
                *ids.entry(k).or_insert_with(|| {
                    first.push(*p);
                    n
                })
            })
            .collect();
    let nv = ids.len();
    let mut nrm = vec![Vec3::ZERO; nv];
    let mut col = vec![[0.0f64; 3]; nv];
    let mut w = vec![0.0f64; nv];
    for &i in idx {
        let fn_ = m.face_cross(i);
        let area = fn_.length();
        for &vi in &m.f[i] {
            let k = weld[vi as usize];
            nrm[k] += fn_;
            for ch in 0..3 {
                col[k][ch] += m.c[i][ch] * area;
            }
            w[k] += area;
        }
    }
    // Python keeps the position of the last vertex that maps to a welded id; positions within
    // a weld differ by < 1e-5 m, so keep the last one too for identical output.
    let mut pos = first;
    for (vi, &k) in weld.iter().enumerate() {
        pos[k] = m.v[vi];
    }
    let (mut p, mut n, mut c) = (Vec::new(), Vec::new(), Vec::new());
    for &i in idx {
        for &vi in &m.f[i] {
            let k = weld[vi as usize];
            p.push(pos[k]);
            n.push(unit(nrm[k]));
            let ww = w[k].max(1e-12);
            c.push(linear([col[k][0] / ww, col[k][1] / ww, col[k][2] / ww]));
        }
    }
    (p, n, c)
}

fn f32s(values: &[Vec3]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|v| v.to_array())
        .flat_map(|x| (x as f32).to_le_bytes())
        .collect()
}

fn f32v(x: f64) -> Value {
    json!(x as f32 as f64)
}

/// Position, normal and linear color of every corner of the faces of one layer, as exported.
pub fn corner_arrays(m: &Mesh, layer: &str, idx: &[usize]) -> (Vec<Vec3>, Vec<Vec3>, Vec<[f64; 3]>) {
    if m.smooth.contains(layer) {
        return smooth_arrays(m, idx);
    }
    let (mut p, mut n, mut c) = (Vec::new(), Vec::new(), Vec::new());
    for &i in idx {
        let cross = m.face_cross(i);
        for v in m.tri(i) {
            p.push(v);
            n.push(unit(cross));
            c.push(linear(m.c[i]));
        }
    }
    (p, n, c)
}

/// Flat-shaded GLB with vertex colors (unwelded triangles); smooth layers are welded.
pub fn to_glb(m: &Mesh) -> Vec<u8> {
    let (mut blobs, mut views, mut accs, mut meshes, mut nodes) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut off = 0usize;
    for (gi, (g, idx)) in m.layers().into_iter().enumerate() {
        let smooth = m.smooth.contains(&g);
        let (pos, nrm, col) = corner_arrays(m, &g, &idx);
        let count = pos.len();
        let cols: Vec<Vec3> = col.iter().map(|c| Vec3::new(c[0], c[1], c[2])).collect();
        for (k, arr) in [&pos, &nrm, &cols].into_iter().enumerate() {
            let b = f32s(arr);
            views.push(json!({"buffer": 0, "byteOffset": off, "byteLength": b.len()}));
            let mut acc = Map::new();
            acc.insert("bufferView".into(), json!(views.len() - 1));
            acc.insert("componentType".into(), json!(5126));
            acc.insert("count".into(), json!(count));
            acc.insert("type".into(), json!("VEC3"));
            if k == 0 && count > 0 {
                let f = |v: &Vec3| v.to_array().map(|x| x as f32);
                let mut lo = f(&pos[0]);
                let mut hi = lo;
                for p in &pos {
                    let q = f(p);
                    for a in 0..3 {
                        lo[a] = lo[a].min(q[a]);
                        hi[a] = hi[a].max(q[a]);
                    }
                }
                acc.insert(
                    "min".into(),
                    Value::Array(lo.iter().map(|&x| f32v(x as f64)).collect()),
                );
                acc.insert(
                    "max".into(),
                    Value::Array(hi.iter().map(|&x| f32v(x as f64)).collect()),
                );
            }
            accs.push(Value::Object(acc));
            off += b.len();
            blobs.push(b);
        }
        let a0 = accs.len() - 3;
        meshes.push(
            json!({"name": g, "extras": {"smooth": smooth}, "primitives": [{"attributes": {
            "POSITION": a0, "NORMAL": a0 + 1, "COLOR_0": a0 + 2}, "material": 0}]}),
        );
        nodes.push(json!({"mesh": gi, "name": g}));
    }
    let doc = json!({
        "asset": {"version": "2.0", "generator": "GeoMeshy"},
        "scene": 0, "scenes": [{"nodes": (0..nodes.len()).collect::<Vec<_>>()}],
        "nodes": nodes, "meshes": meshes,
        "materials": [{"pbrMetallicRoughness": {"metallicFactor": 0.0, "roughnessFactor": 0.85}}],
        "buffers": [{"byteLength": off}],
        "bufferViews": views,
        "accessors": accs,
    });
    pack_glb(doc, blobs.concat())
}

/// Minimal standard base64 (no dependency).
pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for ch in data.chunks(3) {
        let b = [ch[0], *ch.get(1).unwrap_or(&0), *ch.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        for i in 0..4 {
            if i <= ch.len() {
                s.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use geomeshy_mesh::prims;

    #[test]
    fn glb_roundtrip_structure() {
        let m = Mesh::join([
            &prims::box_(1.0, 1.0, 1.0, [0.5; 3]).named("a"),
            &prims::sphere(0.5, 8, 6, [0.2; 3]).named("b").shade_smooth(),
        ]);
        let raw = to_glb(&m);
        let (doc, bin) = unpack_glb(&raw).unwrap();
        assert_eq!(doc["nodes"].as_array().unwrap().len(), 2);
        assert_eq!(
            doc["buffers"][0]["byteLength"].as_u64().unwrap() as usize,
            bin.len()
        );
        assert_eq!(doc["meshes"][1]["extras"]["smooth"], json!(true));
        assert_eq!(raw.len() % 4, 0);
    }

    #[test]
    fn stl_and_obj_sizes() {
        let m = prims::box_(1.0, 1.0, 1.0, [0.5; 3]);
        assert_eq!(to_stl(&m).len(), 84 + 12 * 50);
        assert_eq!(
            to_obj(&m).lines().filter(|l| l.starts_with("f ")).count(),
            12
        );
    }

    #[test]
    fn base64_matches_rfc() {
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"f"), "Zg==");
    }
}
