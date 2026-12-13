//! Implicit skin from a graph, rather than overlapping capped limb meshes.
//! Uses existing CPU surface nets. The field is an approximate signed distance,
//! not a curvature-aligned remesher or a skeletal skinning implementation.

use crate::{Interp, SkeletonGraph};
use geomeshy_core::{Rgb, Vec3};
use geomeshy_curves::catmull_rom;
use geomeshy_mesh::{Mesh, DEFAULT_COLOR};
use geomeshy_sdf::{self as sdf, MeshOptions, Sdf};

#[derive(Clone, Debug)]
pub struct SkinOptions {
    pub resolution: f64,
    pub smoothness: f64,
    pub offset: f64,
    pub samples: usize,
    pub interpolation: Interp,
    pub relax: usize,
    pub max_triangles: usize,
    pub color: Rgb,
}

impl Default for SkinOptions {
    fn default() -> Self {
        Self {
            resolution: 0.025,
            smoothness: 0.025,
            offset: 0.0,
            samples: 3,
            interpolation: Interp::CatmullRom,
            relax: 1,
            max_triangles: 250_000,
            color: DEFAULT_COLOR,
        }
    }
}

#[derive(Clone, Copy)]
struct Segment {
    a: Vec3,
    b: Vec3,
    // Width, longitudinal cap radius, depth at each end.
    ra: Vec3,
    rb: Vec3,
    axis: Vec3,
    width: Vec3,
    depth: Vec3,
    length: f64,
}

fn finite(v: Vec3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}

fn radii(n: &crate::Node) -> Vec3 {
    Vec3::new(n.radius * n.width, n.radius, n.radius * n.depth)
}

fn lerp(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    a + (b - a) * t
}

impl Segment {
    fn new(a: Vec3, b: Vec3, ra: Vec3, rb: Vec3) -> Self {
        let delta = b - a;
        let length = delta.length();
        let axis = if length > 1e-10 { delta / length } else { Vec3::Y };
        // For a vertical or frontal-plane limb, depth is +Z and width is X.
        // A fallback avoids a singular frame for limbs parallel to Z.
        let reference = if axis.dot(Vec3::Z).abs() < 0.999 { Vec3::Z } else { Vec3::X };
        let width = axis.cross(reference).normalize();
        let depth = width.cross(axis).normalize();
        Self { a, b, ra, rb, axis, width, depth, length }
    }

    fn distance(&self, p: Vec3) -> f64 {
        let along = (p - self.a).dot(self.axis);
        let t = if self.length > 1e-10 {
            (along / self.length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let q = p - lerp(self.a, self.b, t);
        let r = lerp(self.ra, self.rb, t);
        let x = q.dot(self.width) / r.x;
        let y = q.dot(self.axis) / r.y;
        let z = q.dot(self.depth) / r.z;
        // Scale the normalized elliptical capsule distance into meters.
        ((x*x + y*y + z*z).sqrt() - 1.0) * r.x.min(r.y).min(r.z)
    }
}

struct Prepared {
    limbs: Vec<Vec<Segment>>,
    lo: Vec3,
    hi: Vec3,
    segments: usize,
}

fn prepare(g: &SkeletonGraph, o: &SkinOptions) -> Result<Prepared, String> {
    if g.nodes.is_empty() {
        return Err("skin: graph is empty".into());
    }
    if !o.smoothness.is_finite() || o.smoothness < 0.0
        || !o.offset.is_finite() || o.samples == 0 || o.samples > 64
    {
        return Err("skin: invalid smoothness, offset or samples (1..64)".into());
    }
    if g.nodes.len() > 4096 || g.edges.len() > 4096
        || g.edges.len().saturating_mul(o.samples) > 8192
    {
        return Err("skin: graph exceeds segment budget".into());
    }
    for n in &g.nodes {
        let r = radii(n);
        if !finite(n.pos) || !finite(r) || r.x <= 1e-8 || r.y <= 1e-8 || r.z <= 1e-8 {
            return Err(format!("skin: invalid position or radii at '{}'", n.name));
        }
    }
    let mut connected = vec![false; g.nodes.len()];
    for &(a,b) in &g.edges {
        if a >= g.nodes.len() || b >= g.nodes.len() || a == b
            || (g.nodes[a].pos - g.nodes[b].pos).length() < 1e-8
        {
            return Err("skin: invalid or zero-length graph edge".into());
        }
        connected[a] = true;
        connected[b] = true;
    }

    let mut limbs = Vec::new();
    for chain in g.limbs() {
        let points: Vec<_> = chain.iter().map(|&i| g.nodes[i].pos).collect();
        let path = match o.interpolation {
            Interp::CatmullRom => catmull_rom(&points, o.samples)?,
            Interp::Linear => {
                let mut path = Vec::new();
                for w in points.windows(2) {
                    for j in 0..o.samples {
                        path.push(lerp(w[0], w[1], j as f64 / o.samples as f64));
                    }
                }
                path.push(*points.last().unwrap());
                path
            }
        };
        let scale: Vec<_> = (0..path.len()).map(|i| {
            let seg = (i / o.samples).min(chain.len() - 2);
            let t = (i - seg * o.samples) as f64 / o.samples as f64;
            lerp(radii(&g.nodes[chain[seg]]), radii(&g.nodes[chain[seg+1]]), t)
        }).collect();
        let mut segments = Vec::new();
        for i in 0..path.len()-1 {
            if !finite(path[i]) || !finite(path[i+1]) {
                return Err("skin: non-finite interpolated path".into());
            }
            if (path[i+1]-path[i]).length() > 1e-10 {
                segments.push(Segment::new(path[i], path[i+1], scale[i], scale[i+1]));
            }
        }
        if !segments.is_empty() {
            limbs.push(segments);
        }
    }
    for (i,n) in g.nodes.iter().enumerate() {
        if !connected[i] {
            limbs.push(vec![Segment::new(n.pos, n.pos, radii(n), radii(n))]);
        }
    }
    let mut lo = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let mut hi = -lo;
    let mut count = 0;
    for s in limbs.iter().flatten() {
        let r = s.ra.max(s.rb);
        let min_r = s.ra.min(s.rb);
        let aspect = r.x.max(r.y).max(r.z) / min_r.x.min(min_r.y).min(min_r.z);
        // Approximate distances can underestimate the true distance by this ratio.
        let margin = r.x.max(r.y).max(r.z)
            + (o.offset.max(0.0) + o.smoothness) * aspect;
        let pad = Vec3::new(margin,margin,margin);
        lo = lo.min(s.a.min(s.b)-pad);
        hi = hi.max(s.a.max(s.b)+pad);
        count += 1;
    }
    if count == 0 || !finite(lo) || !finite(hi) {
        return Err("skin: invalid field bounds".into());
    }
    Ok(Prepared { limbs, lo, hi, segments: count })
}

fn make_field(limbs: Vec<Vec<Segment>>, smoothness: f64, offset: f64) -> Sdf {
    Sdf::new(move |p| {
        let mut first = f64::INFINITY;
        let mut second = f64::INFINITY;
        for limb in &limbs {
            // Hard minimum within a sampled chain prevents inflation when the
            // interpolation density changes. Blend only distinct limbs.
            let d = limb.iter().map(|s| s.distance(p)).fold(f64::INFINITY, f64::min);
            if d < first {
                second = first;
                first = d;
            } else if d < second {
                second = d;
            }
        }
        let d = if smoothness > 0.0 && second.is_finite() {
            sdf::smin(first, second, smoothness)
        } else {
            first
        };
        d - offset
    })
}

impl SkeletonGraph {
    /// Reusable approximate implicit field. Can be cut, intersected or combined
    /// with other SDF primitives before meshing (eyes, musculature, clothing).
    pub fn skin_field(&self, o: &SkinOptions) -> Result<Sdf, String> {
        let prepared = prepare(self, o)?;
        Ok(make_field(prepared.limbs, o.smoothness, o.offset))
    }

    /// Extract the exterior zero-isosurface; no internal caps at joints.
    /// Resolution is explicit. The triangle ceiling rejects rather than silently
    /// reducing quality, and is not a target-count remesher.
    pub fn skin_wrap(&self, o: &SkinOptions) -> Result<Mesh, String> {
        if !o.resolution.is_finite() || o.resolution <= 0.0
            || o.relax > 8 || o.max_triangles == 0 || o.max_triangles > 2_000_000
            || o.color.iter().any(|x| !x.is_finite() || *x < 0.0 || *x > 1.0)
        {
            return Err("skin: invalid resolution, relax (0..8), color or triangle limit".into());
        }
        let prepared = prepare(self, o)?;
        let pad = Vec3::new(1.0,1.0,1.0) * (o.resolution * 8.0 + 0.03);
        let lo = prepared.lo-pad;
        let hi = prepared.hi+pad;
        let size = hi-lo;
        // Conservative preflight includes extra padding in sdf::mesh's
        // coarse bounds scan. Avoid unbounded native calls from scripts.
        let cells = (size.x/o.resolution + 12.0).ceil()
            * (size.y/o.resolution + 12.0).ceil()
            * (size.z/o.resolution + 12.0).ceil();
        if !cells.is_finite() || cells > 2_000_000.0
            || cells * prepared.segments as f64 * (1.0 + o.relax as f64) > 150_000_000.0
        {
            return Err("skin: sampling budget exceeded; increase resolution or reduce samples".into());
        }
        let field = make_field(prepared.limbs, o.smoothness, o.offset);
        let mesh = sdf::mesh(&field, &MeshOptions {
            lo, hi, res: o.resolution, color: Some(o.color), smooth_iter: o.relax,
        });
        if mesh.is_empty() {
            return Err("skin: no surface found; check resolution and offset".into());
        }
        if mesh.f.len() > o.max_triangles {
            return Err(format!("skin: {} triangles exceeds max_triangles {}; increase resolution or use a remesher",
                mesh.f.len(), o.max_triangles));
        }
        Ok(mesh.named("skin").shade_smooth())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    fn graph() -> SkeletonGraph {
        let mut g = SkeletonGraph::new();
        for (name,pos,r) in [
            ("root",Vec3::new(0.,0.,0.),0.12),
            ("joint",Vec3::new(0.,0.28,0.),0.12),
            ("tip",Vec3::new(0.,0.55,0.),0.09),
            ("branch",Vec3::new(0.28,0.35,0.),0.08),
        ] {
            g.add_node(name,pos,r).unwrap();
        }
        g.chain(&["root".into(),"joint".into(),"tip".into()]).unwrap();
        g.add_edge("joint","branch").unwrap();
        g
    }

    #[test]
    fn branch_field_contains_all_nodes_and_is_finite() {
        let g = graph();
        let f = g.skin_field(&SkinOptions::default()).unwrap();
        for n in &g.nodes {
            assert!(f.eval(n.pos) < 0.0);
        }
        assert!(f.eval(Vec3::new(2.,2.,2.)) > 0.0);
    }

    #[test]
    fn branch_mesh_is_one_closed_component() {
        let g = graph();
        let o = SkinOptions { resolution: 0.035, ..Default::default() };
        let m = g.skin_wrap(&o).unwrap();
        let mut edges = BTreeMap::new();
        let mut adjacency = vec![Vec::new();m.v.len()];
        for t in &m.f {
            for (a,b) in [(t[0],t[1]),(t[1],t[2]),(t[2],t[0])] {
                *edges.entry((a.min(b),a.max(b))).or_insert(0) += 1;
                adjacency[a as usize].push(b as usize);
                adjacency[b as usize].push(a as usize);
            }
        }
        assert!(edges.values().all(|&n| n == 2));
        let mut seen = BTreeSet::new();
        let mut stack = vec![m.f[0][0] as usize];
        while let Some(v) = stack.pop() {
            if seen.insert(v) { stack.extend(adjacency[v].iter().copied()); }
        }
        assert!(m.f.iter().flatten().all(|&v| seen.contains(&(v as usize))));
        assert!(m.volume() > 0.0);
        assert_eq!(m.v, g.skin_wrap(&o).unwrap().v);
    }

    #[test]
    fn width_and_depth_change_field() {
        let mut g = SkeletonGraph::new();
        g.add_node("a",Vec3::ZERO,0.1).unwrap();
        g.set_profile("a",2.0,0.5).unwrap();
        let f = g.skin_field(&SkinOptions::default()).unwrap();
        assert!(f.eval(Vec3::new(0.15,0.,0.)) < 0.0);
        assert!(f.eval(Vec3::new(0.,0.,0.075)) > 0.0);
        let expanded = g.skin_field(&SkinOptions { offset:0.03,..Default::default() }).unwrap();
        assert!(expanded.eval(Vec3::new(0.,0.,0.075)) < 0.0);
    }

    #[test]
    fn rejects_empty_invalid_and_over_budget() {
        assert!(SkeletonGraph::new().skin_wrap(&SkinOptions::default()).is_err());
        let g = graph();
        assert!(g.skin_wrap(&SkinOptions { resolution:0.0,..Default::default() }).is_err());
        assert!(g.skin_wrap(&SkinOptions { resolution:1e-6,..Default::default() }).is_err());
        assert!(g.skin_wrap(&SkinOptions { max_triangles:1,..Default::default() }).unwrap_err().contains("exceeds max_triangles"));
    }
}
