//! Triangle mesh with per-face colors, named layers and transforms.
//!
//! Port of `meshcraft/mesh.py` and `meshcraft/prims.py`.
//! Conventions: Y is up, models face +Z, units are meters.

use std::collections::{BTreeSet, HashMap};

pub use geomeshy_core::{hx, mix, Axis, Rgb, Transform, Vec3};
use geomeshy_core::{Aabb, Mat3};

pub mod sewing;
pub mod kit;
pub mod modifiers;
pub mod prims;
pub mod surface;
pub mod topology;
pub mod remesh;
pub mod stitch;
pub mod sculpt;
pub mod patch;
pub mod weld;
pub mod quad;
pub mod fill;
pub mod spatial;
pub mod projection;
pub mod edge_edit;
pub mod isotropic;
pub mod analysis;
pub mod deform;
pub mod rig;
pub mod cloth;
pub mod surface_net;
pub mod facial;
pub mod facial_edit;
pub mod refine;
pub mod repair;
pub mod uv;
pub mod text;
pub mod hidden;

pub const DEFAULT_COLOR: Rgb = [0.8, 0.8, 0.8];

/// Named range of faces `[start, end)`: one node (layer) in the GLB.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub name: String,
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub v: Vec<Vec3>,
    pub f: Vec<[u32; 3]>,
    /// One color per face.
    pub c: Vec<Rgb>,
    pub name: String,
    pub groups: Option<Vec<Group>>,
    /// Layers exported with smooth normals and blended colors.
    pub smooth: BTreeSet<String>,
    /// Layers that get a specular band in the toon renderer.
    pub metal: BTreeSet<String>,
    /// Layers that emit light: unshaded, never in shadow, with a halo.
    pub glow: BTreeSet<String>,
    /// Layers whose light is already in their color: toon styles keep them fully lit.
    pub painted: BTreeSet<String>,
}

impl Mesh {
    pub fn new(v: Vec<Vec3>, f: Vec<[u32; 3]>, color: Rgb) -> Mesh {
        let c = vec![color; f.len()];
        Mesh {
            v,
            f,
            c,
            ..Default::default()
        }
    }

    pub fn with_colors(v: Vec<Vec3>, f: Vec<[u32; 3]>, c: Vec<Rgb>) -> Mesh {
        assert_eq!(f.len(), c.len(), "one color per face");
        Mesh {
            v,
            f,
            c,
            ..Default::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.f.is_empty()
    }

    /// Groups, or a single group spanning every face.
    pub fn grp(&self) -> Vec<Group> {
        match &self.groups {
            Some(g) => g.clone(),
            None => vec![Group {
                name: if self.name.is_empty() {
                    "part".into()
                } else {
                    self.name.clone()
                },
                start: 0,
                end: self.f.len(),
            }],
        }
    }

    fn own_layer(&self) -> String {
        if self.name.is_empty() {
            "part".into()
        } else {
            self.name.clone()
        }
    }

    /// Append another mesh (Python `a + b`).
    pub fn add(&self, o: &Mesh) -> Mesh {
        let base = self.v.len() as u32;
        let n = self.f.len();
        let mut m = self.clone();
        m.v.extend_from_slice(&o.v);
        m.f.extend(o.f.iter().map(|t| [t[0] + base, t[1] + base, t[2] + base]));
        m.c.extend_from_slice(&o.c);
        let mut groups = self.grp();
        groups.extend(o.grp().into_iter().map(|g| Group {
            start: g.start + n,
            end: g.end + n,
            ..g
        }));
        m.groups = Some(groups);
        m.smooth.extend(o.smooth.iter().cloned());
        m.metal.extend(o.metal.iter().cloned());
        m.glow.extend(o.glow.iter().cloned());
        m.painted.extend(o.painted.iter().cloned());
        m
    }

    /// Join meshes, skipping empty ones. Returns an empty mesh for no input.
    pub fn join<'a, I: IntoIterator<Item = &'a Mesh>>(parts: I) -> Mesh {
        let parts: Vec<&Mesh> = parts.into_iter().filter(|p| !p.is_empty()).collect();
        let Some(first) = parts.first() else {
            return Mesh::default();
        };
        // Build in one pass instead of quadratic repeated `add`.
        let mut out = (*first).clone();
        let mut groups = first.grp();
        for p in &parts[1..] {
            let base = out.v.len() as u32;
            let n = out.f.len();
            out.v.extend_from_slice(&p.v);
            out.f
                .extend(p.f.iter().map(|t| [t[0] + base, t[1] + base, t[2] + base]));
            out.c.extend_from_slice(&p.c);
            groups.extend(p.grp().into_iter().map(|g| Group {
                start: g.start + n,
                end: g.end + n,
                ..g
            }));
            out.smooth.extend(p.smooth.iter().cloned());
            out.metal.extend(p.metal.iter().cloned());
            out.glow.extend(p.glow.iter().cloned());
            out.painted.extend(p.painted.iter().cloned());
        }
        if parts.len() > 1 {
            out.groups = Some(groups);
        }
        out
    }

    pub fn glowing(&self) -> Mesh {
        let mut m = self.clone();
        m.glow.insert(m.own_layer());
        m
    }
    pub fn metallic(&self) -> Mesh {
        let mut m = self.clone();
        m.metal.insert(m.own_layer());
        m
    }
    pub fn shade_smooth(&self) -> Mesh {
        let mut m = self.clone();
        m.smooth.insert(m.own_layer());
        m
    }

    /// Name this mesh: it becomes its own node (layer) in the GLB.
    pub fn named(&self, name: &str) -> Mesh {
        let mut m = self.clone();
        m.name = name.to_string();
        m.groups = None;
        m
    }

    /// Faces of the first group with this name.
    pub fn layer(&self, name: &str) -> Option<Mesh> {
        self.grp().into_iter().find(|g| g.name == name).map(|g| {
            let mut m = Mesh::with_colors(
                self.v.clone(),
                self.f[g.start..g.end].to_vec(),
                self.c[g.start..g.end].to_vec(),
            );
            m.name = g.name;
            m
        })
    }

    pub fn paint(&self, color: Rgb) -> Mesh {
        let mut m = self.clone();
        m.c.iter_mut().for_each(|c| *c = color);
        m
    }

    pub fn centroid(&self, i: usize) -> Vec3 {
        let [a, b, c] = self.f[i];
        (self.v[a as usize] + self.v[b as usize] + self.v[c as usize]) / 3.0
    }

    /// Recolor faces whose centroid satisfies `mask`.
    pub fn paint_where(&self, mut mask: impl FnMut(Vec3) -> bool, color: Rgb) -> Mesh {
        let mut m = self.clone();
        for i in 0..m.f.len() {
            if mask(m.centroid(i)) {
                m.c[i] = color;
            }
        }
        m
    }

    /// Remove faces whose centroid satisfies `mask`. Like Python, the result keeps the name
    /// but drops groups and layer flags.
    pub fn drop_where(&self, mut mask: impl FnMut(Vec3) -> bool) -> Mesh {
        let keep: Vec<usize> = (0..self.f.len())
            .filter(|&i| !mask(self.centroid(i)))
            .collect();
        let mut m = Mesh::with_colors(
            self.v.clone(),
            keep.iter().map(|&i| self.f[i]).collect(),
            keep.iter().map(|&i| self.c[i]).collect(),
        );
        m.name = self.name.clone();
        m
    }

    /// Apply an affine transform; flips winding for mirroring transforms.
    pub fn transform(&self, t: &Transform) -> Mesh {
        let mut m = self.clone();
        m.v.iter_mut().for_each(|p| *p = t.apply(*p));
        if t.flips_winding() {
            m.f.iter_mut().for_each(|f| f.reverse());
        }
        m
    }

    pub fn move_by(&self, x: f64, y: f64, z: f64) -> Mesh {
        self.transform(&Transform::translate(Vec3::new(x, y, z)))
    }
    pub fn scale(&self, sx: f64, sy: f64, sz: f64) -> Mesh {
        self.transform(&Transform::scale(Vec3::new(sx, sy, sz)))
    }
    pub fn rotate(&self, axis: Axis, deg: f64) -> Mesh {
        self.rotate_about(axis, deg, Vec3::ZERO)
    }
    pub fn rotate_about(&self, axis: Axis, deg: f64, about: Vec3) -> Mesh {
        self.transform(&Transform::rotate_about(axis, deg, about))
    }
    pub fn mirror_x(&self) -> Mesh {
        self.scale(-1.0, 1.0, 1.0)
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        let b = Aabb::from_points(&self.v).unwrap_or(Aabb {
            min: Vec3::ZERO,
            max: Vec3::ZERO,
        });
        (b.min, b.max)
    }

    /// Bounds of the vertices referenced by faces only.
    pub fn used_bounds(&self) -> (Vec3, Vec3) {
        let pts: Vec<Vec3> = self
            .f
            .iter()
            .flat_map(|t| t.iter().map(|&i| self.v[i as usize]))
            .collect();
        let b = Aabb::from_points(&pts).unwrap_or(Aabb {
            min: Vec3::ZERO,
            max: Vec3::ZERO,
        });
        (b.min, b.max)
    }

    pub fn tri(&self, i: usize) -> [Vec3; 3] {
        let [a, b, c] = self.f[i];
        [self.v[a as usize], self.v[b as usize], self.v[c as usize]]
    }

    /// Unnormalized (area-weighted, 2x area) face normal.
    pub fn face_cross(&self, i: usize) -> Vec3 {
        let [a, b, c] = self.tri(i);
        (b - a).cross(c - a)
    }

    pub fn face_normals(&self) -> Vec<Vec3> {
        (0..self.f.len())
            .map(|i| {
                let n = self.face_cross(i);
                n / n.length().max(1e-12)
            })
            .collect()
    }

    pub fn volume(&self) -> f64 {
        (0..self.f.len())
            .map(|i| {
                let [a, b, c] = self.tri(i);
                a.dot(b.cross(c))
            })
            .sum::<f64>()
            / 6.0
    }

    /// Flip winding if the (closed) mesh is inside-out.
    pub fn outward(mut self) -> Mesh {
        if self.volume() < 0.0 {
            self.f.iter_mut().for_each(|f| f.reverse());
        }
        self
    }

    /// Weld vertices by position rounded to 1e-5 m. Returns (index map, welded count).
    pub fn weld_map(&self) -> (Vec<u32>, usize) {
        let mut ids: HashMap<[i64; 3], u32> = HashMap::new();
        let map = self
            .v
            .iter()
            .map(|p| {
                let k = [q5(p.x), q5(p.y), q5(p.z)];
                let n = ids.len() as u32;
                *ids.entry(k).or_insert(n)
            })
            .collect();
        (map, ids.len())
    }

    /// Faces in a set of groups, compacted to referenced vertices.
    pub fn subset(&self, faces: &[usize], name: &str) -> Mesh {
        let mut remap: HashMap<u32, u32> = HashMap::new();
        let mut v = Vec::new();
        let mut f = Vec::with_capacity(faces.len());
        for &i in faces {
            let t = self.f[i].map(|ix| {
                *remap.entry(ix).or_insert_with(|| {
                    v.push(self.v[ix as usize]);
                    (v.len() - 1) as u32
                })
            });
            f.push(t);
        }
        let mut m = Mesh::with_colors(v, f, faces.iter().map(|&i| self.c[i]).collect());
        m.name = name.to_string();
        m
    }

    /// Face indices per layer name, merging repeated names in first-seen order.
    pub fn layers(&self) -> Vec<(String, Vec<usize>)> {
        let mut order: Vec<(String, Vec<usize>)> = Vec::new();
        for g in self.grp() {
            match order.iter_mut().find(|(n, _)| *n == g.name) {
                Some((_, ix)) => ix.extend(g.start..g.end),
                None => order.push((g.name, (g.start..g.end).collect())),
            }
        }
        order
    }
}

/// Round to 1e-5 the way `np.round(x, 5)` keys vertices.
pub fn q5(x: f64) -> i64 {
    (x * 1e5).round() as i64
}

/// Rotation matrix helper re-exported for callers that work with raw points.
pub fn rot(axis: Axis, deg: f64) -> Mat3 {
    Mat3::rotation(axis, deg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_tracks_groups_and_flags() {
        let a = prims::box_(1.0, 1.0, 1.0, DEFAULT_COLOR)
            .named("a")
            .metallic();
        let b = prims::box_(1.0, 1.0, 1.0, DEFAULT_COLOR)
            .named("b")
            .glowing();
        let m = Mesh::join([&a, &b]);
        let g = m.grp();
        assert_eq!(g.len(), 2);
        assert_eq!((g[1].name.as_str(), g[1].start, g[1].end), ("b", 12, 24));
        assert!(m.metal.contains("a") && m.glow.contains("b"));
        assert_eq!(m.layer("b").unwrap().f.len(), 12);
    }

    #[test]
    fn mirror_keeps_volume_positive() {
        let m = prims::box_(1.0, 2.0, 3.0, DEFAULT_COLOR).mirror_x();
        assert!((m.volume() - 6.0).abs() < 1e-9);
        let r = prims::box_(1.0, 2.0, 3.0, DEFAULT_COLOR).rotate(Axis::Y, 37.0);
        assert!((r.volume() - 6.0).abs() < 1e-9);
    }

    #[test]
    fn paint_and_drop_where() {
        let m = prims::box_(1.0, 1.0, 1.0, DEFAULT_COLOR);
        let p = m.paint_where(|c| c.y > 0.4, [1.0, 0.0, 0.0]);
        assert_eq!(p.c.iter().filter(|c| **c == [1.0, 0.0, 0.0]).count(), 2);
        assert_eq!(m.drop_where(|c| c.y > 0.4).f.len(), 10);
    }
}
