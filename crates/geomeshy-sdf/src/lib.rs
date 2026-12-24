//! Signed distance fields: the organic side of GeoMeshy (port of `sdf.py`).
//!
//! A shape is a function `p -> distance`: negative inside, positive outside.
//! Combine shapes with `union`, `smooth`, `cut`, group colored parts in a
//! [`Scene`], then polygonize with [`mesh`] (surface nets).

mod anatomy;
mod anatomical_face;
mod implicit_polish;
pub use implicit_polish::implicit_surface_polish;
pub use anatomical_face::{body_continuity_mask,topographic_body_continuity,topographic_human_body_v3,topographic_human_body_v2, TopographicBodyOptions, topographic_body_landmarks, topographic_human_body, topographic_face_study, primary_face_cage, AnatomicalFaceOptions, anatomical_face_field, anatomical_face_v3, anatomical_face_v3_landmarks, anatomical_face_v4, anatomical_face_v4_field, FacialDetailOptions, FacialFitResult, anatomical_face_v5, anatomical_face_v5_field, anatomical_face_v5_landmarks, facial_preset_v5, fit_facial_landmarks_v5, FacialCamera, FacialObservation, FacialView, MultiviewFitOptions, MultiviewFitResult, project_facial_landmarks, triangulate_facial_point, fit_facial_multiview, FacialCalibration, calibrate_facial_orthographic, SilhouetteRaster, FacialSilhouette, SilhouetteMetrics, silhouette_from_rows, render_facial_silhouette, compare_facial_silhouettes, FacialContourView, ContourFitOptions, ContourFitResult, fit_facial_contours};
mod grid;
mod volume;
pub use volume::*;
pub use grid::VolumeGrid;
pub use anatomy::{muscle_volume, gaussian_offset};

use std::collections::HashMap;
use std::rc::Rc;

use geomeshy_core::{Rgb, Vec3};
use geomeshy_mesh::{Mesh, DEFAULT_COLOR};

/// A distance field. Cheap to clone. A field built from a [`Scene`] keeps the
/// scene so meshing can color faces per part.
#[derive(Clone)]
pub struct Sdf {
    f: Rc<dyn Fn(Vec3) -> f64>,
    scene: Option<Rc<Scene>>,
}

impl Sdf {
    pub fn new(f: impl Fn(Vec3) -> f64 + 'static) -> Sdf {
        Sdf {
            f: Rc::new(f),
            scene: None,
        }
    }
    #[inline]
    pub fn eval(&self, p: Vec3) -> f64 {
        (self.f)(p)
    }
    pub fn scene(&self) -> Option<&Scene> {
        self.scene.as_deref()
    }
}

impl std::fmt::Debug for Sdf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.scene.is_some() {
            "Sdf(scene)"
        } else {
            "Sdf"
        })
    }
}

// ------------------------------------------------------------ primitives
pub fn sphere(c: Vec3, r: f64) -> Sdf {
    Sdf::new(move |p| (p - c).length() - r)
}

/// Good approximation of the ellipsoid distance (Inigo Quilez).
pub fn ellipsoid(c: Vec3, radii: Vec3) -> Sdf {
    Sdf::new(move |p| {
        let q = p - c;
        let k0 = Vec3::new(q.x / radii.x, q.y / radii.y, q.z / radii.z).length();
        let k1 = Vec3::new(
            q.x / (radii.x * radii.x),
            q.y / (radii.y * radii.y),
            q.z / (radii.z * radii.z),
        )
        .length();
        k0 * (k0 - 1.0) / k1.max(1e-9)
    })
}

/// Segment a-b with radius `ra` at a and `rb` at b (a tapered limb).
pub fn capsule(a: Vec3, b: Vec3, ra: f64, rb: f64) -> Sdf {
    let ab = b - a;
    let l2 = ab.dot(ab).max(1e-18);
    Sdf::new(move |p| {
        let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
        (p - (a + ab * t)).length() - (ra + (rb - ra) * t)
    })
}

/// Rounded box: center, half sizes, corner radius.
pub fn box_(c: Vec3, half: Vec3, round: f64) -> Sdf {
    let h = half - Vec3::new(round, round, round);
    Sdf::new(move |p| {
        let d = p - c;
        let q = Vec3::new(d.x.abs() - h.x, d.y.abs() - h.y, d.z.abs() - h.z);
        q.max(Vec3::ZERO).length() + q.x.max(q.y).max(q.z).min(0.0) - round
    })
}

/// Extruded 2D polygon in the XY plane, centered on z.
pub fn polygon_extrusion(
    points: &[(f64, f64)],
    z: f64,
    half_depth: f64,
    curvature: f64,
    wave: f64,
    frequency: f64,
) -> Sdf {
    let points = points.to_vec();
    Sdf::new(move |p| {
        let mut inside = false;
        let mut edge_distance = f64::INFINITY;
        for i in 0..points.len() {
            let (ax, ay) = points[i];
            let (bx, by) = points[(i + 1) % points.len()];
            if (ay > p.y) != (by > p.y) && p.x < (bx - ax) * (p.y - ay) / (by - ay) + ax {
                inside = !inside;
            }
            let (dx, dy) = (bx - ax, by - ay);
            let t = (((p.x - ax) * dx + (p.y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            edge_distance = edge_distance.min((p.x - ax - t * dx).hypot(p.y - ay - t * dy));
        }
        let dxy = if inside {
            -edge_distance
        } else {
            edge_distance
        };
        let surface = z - curvature * p.x * p.x + wave * (p.x * frequency).sin();
        let dz = (p.z - surface).abs() - half_depth;
        dxy.max(dz).min(0.0) + dxy.max(0.0).hypot(dz.max(0.0))
    })
}

/// Capped cone along +Y from the base center: radius r0 at the bottom, r1 at the top.
pub fn cone_y(base: Vec3, r0: f64, r1: f64, h: f64) -> Sdf {
    let slope = 1.0f64.hypot((r0 - r1) / h);
    Sdf::new(move |p| {
        let q = p - base;
        let rr = q.x.hypot(q.z);
        let t = (q.y / h).clamp(0.0, 1.0);
        let side = (rr - (r0 + (r1 - r0) * t)) / slope;
        side.max((-q.y).max(q.y - h))
    })
}

/// Torus in the XZ plane.
pub fn torus(c: Vec3, big_r: f64, r: f64) -> Sdf {
    Sdf::new(move |p| {
        let q = p - c;
        (q.x.hypot(q.z) - big_r).hypot(q.y) - r
    })
}

// ------------------------------------------------------------ operations
pub fn union(fs: &[Sdf]) -> Sdf {
    let fs = fs.to_vec();
    Sdf::new(move |p| fs.iter().map(|f| f.eval(p)).fold(f64::INFINITY, f64::min))
}

/// Polynomial smooth minimum with blend radius `k`.
pub fn smin(a: f64, b: f64, k: f64) -> f64 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

pub fn smooth(fs: &[Sdf], k: f64) -> Sdf {
    let fs = fs.to_vec();
    Sdf::new(move |p| {
        let mut d = fs[0].eval(p);
        for g in &fs[1..] {
            d = smin(d, g.eval(p), k);
        }
        d
    })
}

/// `f` minus `g`.
pub fn cut(f: &Sdf, g: &Sdf) -> Sdf {
    let (f, g) = (f.clone(), g.clone());
    Sdf::new(move |p| f.eval(p).max(-g.eval(p)))
}

/// `f` intersected with `g`.
pub fn intersect(f: &Sdf, g: &Sdf) -> Sdf {
    let (f, g) = (f.clone(), g.clone());
    Sdf::new(move |p| f.eval(p).max(g.eval(p)))
}

/// Make `f` symmetric across X: model the +X side only.
pub fn mirror_x(f: &Sdf) -> Sdf {
    let f = f.clone();
    Sdf::new(move |p| f.eval(Vec3::new(p.x.abs(), p.y, p.z)))
}

/// Evaluate `f` at `fun(p)`: bends, twists, noise.
pub fn warp(f: &Sdf, fun: impl Fn(Vec3) -> Vec3 + 'static) -> Sdf {
    let f = f.clone();
    Sdf::new(move |p| f.eval(fun(p)))
}

/// Grow `f` by `gap` meters: the base for clothes that follow the body.
pub fn shell(f: &Sdf, gap: f64) -> Sdf {
    let f = f.clone();
    Sdf::new(move |p| f.eval(p) - gap)
}

/// Keep only `y0 <= y <= y1` (flat cut, e.g. a sleeve or a neckline).
pub fn slab_y(f: &Sdf, y0: f64, y1: f64) -> Sdf {
    let f = f.clone();
    Sdf::new(move |p| f.eval(p).max((y0 - p.y).max(p.y - y1)))
}

/// Translate a field.
pub fn translate(f: &Sdf, t: Vec3) -> Sdf {
    let f = f.clone();
    Sdf::new(move |p| f.eval(p - t))
}

// ----------------------------------------------------------------- scene
#[derive(Clone, Debug)]
pub struct Part {
    pub f: Sdf,
    pub color: Rgb,
    pub name: String,
    /// Blend radius with what came before; `None` uses the scene's.
    pub k: Option<f64>,
}

pub fn part(f: Sdf, color: Rgb, name: &str, k: Option<f64>) -> Part {
    Part {
        f,
        color,
        name: name.to_string(),
        k,
    }
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub parts: Vec<Part>,
    pub k: f64,
}

impl Scene {
    pub fn new(parts: Vec<Part>, k: f64) -> Scene {
        assert!(!parts.is_empty(), "scene needs at least one part");
        Scene { parts, k }
    }

    pub fn eval(&self, p: Vec3) -> f64 {
        let mut d = self.parts[0].f.eval(p);
        for pt in &self.parts[1..] {
            let k = pt.k.unwrap_or(self.k);
            let e = pt.f.eval(p);
            d = if k > 0.0 { smin(d, e, k) } else { d.min(e) };
        }
        d
    }

    /// Color of the nearest part; nested scenes keep their own colors.
    pub fn color(&self, p: Vec3) -> Rgb {
        let mut best = (f64::INFINITY, 0);
        for (i, pt) in self.parts.iter().enumerate() {
            let d = pt.f.eval(p);
            if d < best.0 {
                best = (d, i);
            }
        }
        let pt = &self.parts[best.1];
        match pt.f.scene() {
            Some(inner) => inner.color(p),
            None => pt.color,
        }
    }

    pub fn to_sdf(self) -> Sdf {
        let sc = Rc::new(self);
        let s2 = sc.clone();
        Sdf {
            f: Rc::new(move |p| s2.eval(p)),
            scene: Some(sc),
        }
    }

    /// Mirror every part across X (keeps colors).
    pub fn mirrored(&self) -> Scene {
        Scene {
            parts: self
                .parts
                .iter()
                .map(|p| Part {
                    f: mirror_x(&p.f),
                    ..p.clone()
                })
                .collect(),
            k: self.k,
        }
    }
}

// ----------------------------------------------------------- meshing
const EDGES: [(usize, usize); 12] = [
    (0, 1),
    (2, 3),
    (4, 5),
    (6, 7),
    (0, 2),
    (1, 3),
    (4, 6),
    (5, 7),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

fn corner(i: usize) -> [usize; 3] {
    [i & 1, (i >> 1) & 1, (i >> 2) & 1]
}

/// `np.arange(lo, hi + res, res)` along one axis.
fn axis(lo: f64, hi: f64, res: f64) -> Vec<f64> {
    let n = ((hi + res - lo) / res).ceil().max(1.0) as usize;
    (0..n).map(|i| lo + i as f64 * res).collect()
}

/// Shrink a search box to where `f` is negative (coarse scan).
pub fn bounds_of(f: &Sdf, lo: Vec3, hi: Vec3, res: f64, pad: f64) -> Option<(Vec3, Vec3)> {
    let (ax, ay, az) = (
        axis(lo.x, hi.x, res),
        axis(lo.y, hi.y, res),
        axis(lo.z, hi.z, res),
    );
    let mut b: Option<(Vec3, Vec3)> = None;
    for &x in &ax {
        for &y in &ay {
            for &z in &az {
                let p = Vec3::new(x, y, z);
                if f.eval(p) < res {
                    b = Some(match b {
                        None => (p, p),
                        Some((a, c)) => (a.min(p), c.max(p)),
                    });
                }
            }
        }
    }
    let pad = Vec3::new(pad, pad, pad);
    b.map(|(a, c)| (a - pad, c + pad))
}

pub fn gradient(f: &Sdf, p: Vec3, h: f64) -> Vec3 {
    let e = |v: Vec3| f.eval(p + v * h) - f.eval(p - v * h);
    Vec3::new(e(Vec3::X), e(Vec3::Y), e(Vec3::Z)) / (2.0 * h)
}

/// Options for [`mesh`].
#[derive(Clone, Debug)]
pub struct MeshOptions {
    pub lo: Vec3,
    pub hi: Vec3,
    /// Cell size in meters. 0.01 = 1 cm.
    pub res: f64,
    /// Fixed color; `None` uses scene colors (or the default gray).
    pub color: Option<Rgb>,
    pub smooth_iter: usize,
}

impl Default for MeshOptions {
    fn default() -> Self {
        MeshOptions {
            lo: Vec3::new(-1.0, -0.05, -1.0),
            hi: Vec3::new(1.0, 2.1, 1.0),
            res: 0.01,
            color: None,
            smooth_iter: 1,
        }
    }
}

/// Polygonize a field with surface nets. Returns an empty mesh when the
/// search box contains no surface.
pub fn mesh(f: &Sdf, o: &MeshOptions) -> Mesh {
    extract(f, o, false)
}

/// Like [`mesh`], but the result is always a closed manifold with consistent winding,
/// ready for decimation. Gaps thinner than one cell, where sheets would pinch, are filled.
pub fn mesh_closed(f: &Sdf, o: &MeshOptions) -> Mesh {
    extract(f, o, true)
}

/// Fill grid corners until no cell or face separates two diagonal corners.
fn fill_pinches(d: &mut [f64], dims: [usize; 3], tiny: f64) {
    let [nx, ny, nz] = dims;
    let idx = |i: usize, j: usize, k: usize| (i * ny + j) * nz + k;
    // Corners reachable from the first one with the same sign, along cell edges.
    let split = |cv: &[f64; 8], inside: bool| {
        let same = |c: usize| (cv[c] < 0.0) == inside;
        let Some(first) = (0..8).find(|&c| same(c)) else {
            return false;
        };
        let mut seen = 1u8 << first;
        for _ in 0..7 {
            for &(a, b) in &EDGES {
                if same(a) && same(b) && (seen >> a | seen >> b) & 1 == 1 {
                    seen |= 1 << a | 1 << b;
                }
            }
        }
        (0..8).any(|c| same(c) && seen >> c & 1 == 0)
    };
    loop {
        let mut changed = false;
        for i in 0..nx - 1 {
            for j in 0..ny - 1 {
                for k in 0..nz - 1 {
                    let at: [usize; 8] = std::array::from_fn(|c| {
                        let [a, b, e] = corner(c);
                        idx(i + a, j + b, k + e)
                    });
                    let cv = at.map(|x| d[x]);
                    if cv.iter().all(|x| *x < 0.0) || cv.iter().all(|x| *x >= 0.0) {
                        continue;
                    }
                    let checker = (0..8).any(|a| {
                        (a + 1..8).any(|b| {
                            let (p, q) = (corner(a), corner(b));
                            let diff: Vec<usize> = (0..3).filter(|&x| p[x] != q[x]).collect();
                            if diff.len() != 2 || (cv[a] < 0.0) != (cv[b] < 0.0) {
                                return false;
                            }
                            let mix = |x: usize| {
                                (0..8).find(|&c| {
                                    let r = corner(c);
                                    (0..3).all(|y| r[y] == if y == x { q[y] } else { p[y] })
                                })
                            };
                            diff.iter().all(|&x| mix(x).is_some_and(|c| (cv[c] < 0.0) != (cv[a] < 0.0)))
                        })
                    });
                    if checker || split(&cv, true) || split(&cv, false) {
                        let fill = (0..8)
                            .filter(|&c| cv[c] >= 0.0)
                            .min_by(|&a, &b| cv[a].total_cmp(&cv[b]))
                            .map(|c| at[c]);
                        if let Some(x) = fill {
                            d[x] = -tiny;
                            changed = true;
                        }
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn extract(f: &Sdf, o: &MeshOptions, closed: bool) -> Mesh {
    let res = o.res;
    let Some((lo, hi)) = bounds_of(f, o.lo, o.hi, (res * 3.0).max(0.015), res * 3.0) else {
        return Mesh::default();
    };
    let (ax, ay, az) = (
        axis(lo.x, hi.x, res),
        axis(lo.y, hi.y, res),
        axis(lo.z, hi.z, res),
    );
    let (nx, ny, nz) = (ax.len(), ay.len(), az.len());
    if nx < 2 || ny < 2 || nz < 2 {
        return Mesh::default();
    }
    let idx = |i: usize, j: usize, k: usize| (i * ny + j) * nz + k;
    let mut d = vec![0.0; nx * ny * nz];
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                d[idx(i, j, k)] = f.eval(Vec3::new(ax[i], ay[j], az[k]));
            }
        }
    }
    if closed {
        fill_pinches(&mut d, [nx, ny, nz], res * 0.05);
    }
    let org = Vec3::new(ax[0], ay[0], az[0]);
    let (cx, cy, cz) = (nx - 1, ny - 1, nz - 1);
    let cidx = |i: usize, j: usize, k: usize| (i * cy + j) * cz + k;
    let mut ids = vec![-1i64; cx * cy * cz];
    let mut verts: Vec<Vec3> = Vec::new();
    for i in 0..cx {
        for j in 0..cy {
            for k in 0..cz {
                let cv: [f64; 8] = std::array::from_fn(|c| {
                    let [a, b, e] = corner(c);
                    d[idx(i + a, j + b, k + e)]
                });
                let (mut acc, mut cnt) = (Vec3::ZERO, 0.0);
                for &(a, b) in &EDGES {
                    let (va, vb) = (cv[a], cv[b]);
                    if (va < 0.0) != (vb < 0.0) {
                        let t = va / (va - vb);
                        let (pa, pb) = (corner(a), corner(b));
                        let pa = Vec3::new(pa[0] as f64, pa[1] as f64, pa[2] as f64);
                        let pb = Vec3::new(pb[0] as f64, pb[1] as f64, pb[2] as f64);
                        acc += pa + (pb - pa) * t;
                        cnt += 1.0;
                    }
                }
                if cnt > 0.0 {
                    ids[cidx(i, j, k)] = verts.len() as i64;
                    verts.push(org + (Vec3::new(i as f64, j as f64, k as f64) + acc / cnt) * res);
                }
            }
        }
    }

    let dims = [nx, ny, nz];
    let mut tris: Vec<[u32; 3]> = Vec::new();
    for ax_i in 0..3 {
        let (u, w) = match ax_i {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        let mut lim = dims;
        lim[ax_i] -= 1;
        for i in 0..lim[0] {
            for j in 0..lim[1] {
                for k in 0..lim[2] {
                    let e = [i, j, k];
                    let mut e1 = e;
                    e1[ax_i] += 1;
                    let a_in = d[idx(e[0], e[1], e[2])] < 0.0;
                    if a_in == (d[idx(e1[0], e1[1], e1[2])] < 0.0) {
                        continue;
                    }
                    if e[u] == 0 || e[w] == 0 || e[u] >= dims[u] - 1 || e[w] >= dims[w] - 1 {
                        continue;
                    }
                    let c = |du: usize, dw: usize| {
                        let mut q = e;
                        q[u] -= du;
                        q[w] -= dw;
                        ids[cidx(q[0], q[1], q[2])]
                    };
                    let q = [c(1, 1), c(0, 1), c(0, 0), c(1, 0)];
                    if q.iter().any(|&x| x < 0) {
                        continue;
                    }
                    let mut q = q.map(|x| x as u32);
                    // Corner order faces +axis, except for y; outward is from inside to outside.
                    if closed && a_in == (ax_i == 1) {
                        q.reverse();
                    }
                    tris.push([q[0], q[1], q[2]]);
                    tris.push([q[0], q[2], q[3]]);
                }
            }
        }
    }

    for _ in 0..o.smooth_iter {
        verts = relax(&verts, &tris, f, res);
    }

    // orient outward with the field gradient, color from the scene
    let mut cols = Vec::with_capacity(tris.len());
    for t in tris.iter_mut() {
        let [a, b, c] = t.map(|i| verts[i as usize]);
        let cen = (a + b + c) / 3.0;
        let n = (b - a).cross(c - a);
        if !closed && n.dot(gradient(f, cen, res * 0.5)) < 0.0 {
            t.reverse();
        }
        cols.push(match (o.color, f.scene()) {
            (Some(c), _) => c,
            (None, Some(sc)) => sc.color(cen),
            (None, None) => DEFAULT_COLOR,
        });
    }
    Mesh::with_colors(verts, tris, cols)
}

/// Laplacian smoothing, then project back onto the surface.
fn relax(v: &[Vec3], t: &[[u32; 3]], f: &Sdf, res: f64) -> Vec<Vec3> {
    let mut acc = vec![Vec3::ZERO; v.len()];
    let mut cnt = vec![0.0f64; v.len()];
    for tri in t {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            acc[tri[a] as usize] += v[tri[b] as usize];
            cnt[tri[a] as usize] += 1.0;
        }
    }
    let mut out: Vec<Vec3> = v
        .iter()
        .zip(&acc)
        .zip(&cnt)
        .map(|((p, a), c)| *p * 0.5 + *a / c.max(1.0) * 0.5)
        .collect();
    for _ in 0..2 {
        for p in out.iter_mut() {
            let dd = f.eval(*p);
            let g = gradient(f, *p, res * 0.25);
            *p = *p - g * (dd / g.dot(g).max(1e-12));
        }
    }
    out
}

/// Stable per-name lookup used by callers that build scenes from named parts.
pub fn part_names(sc: &Scene) -> HashMap<String, usize> {
    sc.parts
        .iter()
        .enumerate()
        .map(|(i, p)| (p.name.clone(), i))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_mesh_is_closed_and_round() {
        let s = sphere(Vec3::new(0.0, 0.5, 0.0), 0.3);
        let m = mesh(
            &s,
            &MeshOptions {
                res: 0.02,
                ..Default::default()
            },
        );
        assert!(m.f.len() > 500);
        let v = m.volume();
        let exact = 4.0 / 3.0 * std::f64::consts::PI * 0.027;
        assert!((v - exact).abs() / exact < 0.03, "volume {v} vs {exact}");
        for p in &m.v {
            assert!(((*p - Vec3::new(0.0, 0.5, 0.0)).length() - 0.3).abs() < 0.01);
        }
    }

    #[test]
    fn scene_colors_follow_parts() {
        let red = [1.0, 0.0, 0.0];
        let blue = [0.0, 0.0, 1.0];
        let sc = Scene::new(
            vec![
                part(sphere(Vec3::new(-0.2, 0.5, 0.0), 0.15), red, "l", None),
                part(sphere(Vec3::new(0.2, 0.5, 0.0), 0.15), blue, "r", None),
            ],
            0.02,
        )
        .to_sdf();
        let m = mesh(
            &sc,
            &MeshOptions {
                res: 0.02,
                ..Default::default()
            },
        );
        for i in 0..m.f.len() {
            let c = m.centroid(i);
            assert_eq!(m.c[i], if c.x < 0.0 { red } else { blue });
        }
    }

    #[test]
    fn empty_region_gives_empty_mesh() {
        let s = sphere(Vec3::new(10.0, 0.0, 0.0), 0.1);
        assert!(mesh(&s, &MeshOptions::default()).is_empty());
    }

    #[test]
    fn ops() {
        let a = box_(Vec3::ZERO, Vec3::new(0.5, 0.5, 0.5), 0.0);
        assert!((a.eval(Vec3::new(1.0, 0.0, 0.0)) - 0.5).abs() < 1e-12);
        let c = cut(&a, &sphere(Vec3::ZERO, 0.2));
        assert!(c.eval(Vec3::ZERO) > 0.0);
        assert!(smin(0.0, 0.0, 0.1) < 0.0);
        let m = mirror_x(&sphere(Vec3::new(1.0, 0.0, 0.0), 0.1));
        assert!(m.eval(Vec3::new(-1.0, 0.0, 0.0)) < 0.0);
    }
}

#[cfg(test)]
mod parity {
    use super::*;
    #[test]
    fn sphere_counts_match_python() {
        let m = mesh(
            &sphere(Vec3::new(0.0, 0.5, 0.0), 0.3),
            &MeshOptions {
                res: 0.02,
                ..Default::default()
            },
        );
        // reference: python meshcraft.sdf.mesh(sphere((0,.5,0),.3), res=0.02)
        assert_eq!((m.f.len(), m.v.len()), (8372, 4188));
        assert!((m.volume() - 0.1129056345456297).abs() < 1e-12);
    }
}
