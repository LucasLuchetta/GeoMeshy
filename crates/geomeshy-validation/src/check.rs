//! Geometric checks: numbers the agent reads next to the renders.

use std::collections::{HashMap, HashSet};

use geomeshy_core::Vec3;
use geomeshy_mesh::Mesh;
use serde_json::{json, Map, Value};

use crate::round;

/// Topology facts about a mesh, welded by position (1e-5 m).
#[derive(Clone, Debug, PartialEq)]
pub struct Topology {
    pub open_edges: usize,
    pub nonmanifold_edges: usize,
    pub parts: usize,
    pub degenerate_tris: usize,
}

pub fn topology(m: &Mesh) -> Topology {
    let (weld, n) = m.weld_map();
    let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
    let mut parent: Vec<u32> = (0..n as u32).collect();
    fn find(p: &mut [u32], mut x: u32) -> u32 {
        while p[x as usize] != x {
            p[x as usize] = p[p[x as usize] as usize];
            x = p[x as usize];
        }
        x
    }
    let mut used = HashSet::new();
    for t in &m.f {
        let w = t.map(|i| weld[i as usize]);
        for (a, b) in [(w[0], w[1]), (w[1], w[2]), (w[2], w[0])] {
            *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
        let ra = find(&mut parent, w[0]);
        let rb = find(&mut parent, w[1]);
        parent[rb as usize] = ra;
        let rc = find(&mut parent, w[2]);
        parent[rc as usize] = ra;
        used.extend(w);
    }
    let roots: HashSet<u32> = used.iter().map(|&x| find(&mut parent, x)).collect();
    let degenerate = (0..m.f.len())
        .filter(|&i| m.face_cross(i).length() / 2.0 < 1e-10)
        .count();
    Topology {
        open_edges: edges.values().filter(|&&c| c == 1).count(),
        nonmanifold_edges: edges.values().filter(|&&c| c > 2).count(),
        parts: roots.len(),
        degenerate_tris: degenerate,
    }
}

/// Facts about a mesh, plus pass/fail for expected ranges.
///
/// `expect`: `{"height": [1.6, 1.9], "width": [0.4, 0.8], ...}` in meters; keys may also
/// name top-level facts such as `triangles` or `parts`.
pub fn report(m: &Mesh, expect: Option<&Value>) -> crate::Result<Value> {
    let (lo, hi) = m.bounds();
    let dims = hi - lo;
    let t = topology(m);
    let colors: HashSet<[i64; 3]> =
        m.c.iter()
            .map(|c| c.map(|x| (x * 1000.0).round() as i64))
            .collect();
    let mut r = json!({
        "triangles": m.f.len(),
        "size_m": {"width": round(dims.x, 3), "height": round(dims.y, 3), "depth": round(dims.z, 3)},
        "ground_y": round(lo.y, 3),
        "open_edges": t.open_edges,
        "nonmanifold_edges": t.nonmanifold_edges,
        "parts": t.parts,
        "degenerate_tris": t.degenerate_tris,
        "colors": colors.len(),
        "checks": {},
    });
    let mut checks = Map::new();
    if let Some(exp) = expect.and_then(Value::as_object) {
        for (k, range) in exp {
            let ab: Vec<f64> = range
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_f64).collect())
                .unwrap_or_default();
            if ab.len() != 2 {
                return Err(format!("expect.{k}: use [min, max]"));
            }
            let val = r["size_m"]
                .get(k)
                .or_else(|| r.get(k))
                .cloned()
                .ok_or_else(|| format!("expect.{k}: unknown metric"))?;
            let v = val
                .as_f64()
                .ok_or_else(|| format!("expect.{k}: not a number"))?;
            checks.insert(
                k.clone(),
                json!({"value": val, "range": [ab[0], ab[1]], "ok": ab[0] <= v && v <= ab[1]}),
            );
        }
    }
    r["checks"] = Value::Object(checks);
    Ok(r)
}

/// Layer check: vertices of an outer layer (clothes) that sit inside an inner one
/// (body). Any hit means the body pokes through the cloth.
pub fn penetration(outer: &Mesh, inner: impl Fn(Vec3) -> f64, tol: f64) -> Value {
    let used: Vec<u32> = {
        let mut s: Vec<u32> = outer.f.iter().flatten().copied().collect();
        s.sort_unstable();
        s.dedup();
        s
    };
    let pts: Vec<(Vec3, f64)> = used
        .iter()
        .map(|&i| outer.v[i as usize])
        .map(|p| (p, inner(p)))
        .collect();
    let bad: Vec<&(Vec3, f64)> = pts.iter().filter(|(_, d)| *d < -tol).collect();
    let mut r = json!({"vertices": pts.len(), "inside": bad.len(), "worst_mm": 0.0});
    if !bad.is_empty() {
        let worst = pts.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
        r["worst_mm"] = json!(round(-worst * 1000.0, 1));
        let (mut lo, mut hi) = (bad[0].0, bad[0].0);
        for (p, _) in &bad {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        let a = |v: Vec3| [round(v.x, 3), round(v.y, 3), round(v.z, 3)];
        r["where"] = json!({"from": a(lo), "to": a(hi)});
    }
    r
}

/// UV atlas quality as JSON, rounded for reading.
pub fn uv_report(r: &geomeshy_mesh::uv::UvReport) -> Value {
    let r3 = |x: f64| (x * 1000.0).round() / 1000.0;
    json!({
        "ok": r.errors.is_empty(), "size": r.size, "faces": r.faces, "charts": r.charts,
        "coverage": r3(r.coverage), "gutter_texels": r.gutter,
        "texels_per_meter": {"mean": r3(r.density[0]), "p2": r3(r.density[1]), "p98": r3(r.density[2])},
        "stretch": {"mean": r3(r.stretch[0]), "p95": r3(r.stretch[1]), "max": r3(r.stretch[2])},
        "overlap_texels": r.overlap_texels, "flipped_faces": r.flipped, "outside_faces": r.outside,
        "collapsed_faces": r.collapsed, "faces_below_a_texel": r.below_texel,
        "errors": r.errors, "warnings": r.warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use geomeshy_mesh::prims::box_;

    #[test]
    fn closed_box_report() {
        let m = box_(1.0, 2.0, 0.5, [0.5; 3]).move_by(0.0, 1.0, 0.0);
        let r = report(&m, Some(&json!({"height": [1.5, 2.5], "width": [2, 3]}))).unwrap();
        assert_eq!(r["triangles"], json!(12));
        assert_eq!(r["open_edges"], json!(0));
        assert_eq!(r["parts"], json!(1));
        assert_eq!(r["size_m"]["height"], json!(2.0));
        assert_eq!(r["checks"]["height"]["ok"], json!(true));
        assert_eq!(r["checks"]["width"]["ok"], json!(false));
        assert!(report(&m, Some(&json!({"nope": [0, 1]}))).is_err());
    }

    #[test]
    fn capsule_topology_is_manifold_without_degenerate_faces() {
        let capsule = geomeshy_mesh::prims::capsule(0.2, 1.0, 24, 8, [0.7; 3]);
        let topo = topology(&capsule);
        assert_eq!(topo.open_edges, 0);
        assert_eq!(topo.nonmanifold_edges, 0);
        assert_eq!(topo.degenerate_tris, 0);
    }

    #[test]
    fn open_and_split() {
        let a = box_(1.0, 1.0, 1.0, [0.5; 3]);
        let mut open = a.clone();
        open.f.pop();
        open.c.pop();
        assert_eq!(topology(&open).open_edges, 3);
        let two = Mesh::join([&a, &a.move_by(3.0, 0.0, 0.0)]);
        assert_eq!(topology(&two).parts, 2);
    }

    #[test]
    fn penetration_finds_inside_vertices() {
        let cloth = box_(1.0, 1.0, 1.0, [0.5; 3]);
        let body = |p: Vec3| p.length() - 2.0;
        let r = penetration(&cloth, body, 0.001);
        assert_eq!(r["inside"], json!(8));
        assert!(r["where"].is_object());
    }
}
