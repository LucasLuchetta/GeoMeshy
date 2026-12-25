//! Faces nobody can see: buried where parts overlap or sealed inside closed shells.
//!
//! A face is kept as soon as one ray from one sample point escapes the model, so the
//! test can only err on openings narrower than the sampling. See [`HiddenOptions`].
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::spatial::Bvh;
use crate::uv::degenerate;
use crate::{Group, Mesh, Vec3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HiddenOptions {
    /// Directions tested from each sample point and side.
    pub rays: usize,
    /// Distance between sample points, in meters; 0 is 1/64 of the model diagonal.
    pub spacing: f64,
    /// Height of an opaque ground: what can only be seen from below counts as hidden.
    pub ground: Option<f64>,
    /// Also keep faces whose back is visible, as in open cups and sheets.
    pub backfaces: bool,
}

impl Default for HiddenOptions {
    fn default() -> Self {
        HiddenOptions { rays: 64, spacing: 0.0, ground: None, backfaces: true }
    }
}

/// Indices of the hidden faces of a triangle list, ascending.
pub fn hidden_faces(m: &Mesh, o: &HiddenOptions) -> Result<Vec<usize>, String> {
    if !(8..=1024).contains(&o.rays) {
        return Err("hidden faces: rays must be 8 to 1024".into());
    }
    if !o.spacing.is_finite() || o.spacing < 0.0 || o.ground.is_some_and(|g| !g.is_finite()) {
        return Err("hidden faces: spacing must be positive and ground finite".into());
    }
    // Slivers neither block nor count.
    let solid: Vec<usize> = (0..m.f.len()).filter(|&i| m.f[i].iter().all(|&v| (v as usize) < m.v.len()) && !degenerate(m.tri(i))).collect();
    if solid.is_empty() {
        return Ok(Vec::new());
    }
    let mesh = Mesh::new(m.v.clone(), solid.iter().map(|&i| m.f[i]).collect(), [1.0; 3]);
    let bvh = Bvh::new(&mesh)?;
    let (lo, hi) = mesh.used_bounds();
    let size = (hi - lo).length();
    let spacing = if o.spacing > 0.0 { o.spacing } else { size / 64.0 };
    // Touching parts are blocked by the surface they touch: step off by more than rounding.
    let lift = size * 1e-6;
    let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    let escapes = |from: Vec3, n: Vec3, turn: f64| {
        if o.ground.is_some_and(|g| from.y < g) {
            return false;
        }
        let side = if n.x.abs() < 0.8 { Vec3::X } else { Vec3::Y };
        let u = side.cross(n).normalize();
        let v = n.cross(u);
        (0..o.rays).any(|i| {
            // From the normal down to the horizon: open faces leave on the first ray.
            let z = 1.0 - (i as f64 + 0.5) / o.rays as f64;
            let (r, a) = ((1.0 - z * z).sqrt(), i as f64 * golden + turn);
            let d = (n * z + u * (r * a.cos()) + v * (r * a.sin())).normalize();
            !(o.ground.is_some() && d.y < 0.0) && bvh.first_hit(from, d, size * 2.0).is_none()
        })
    };
    let visible = |f: usize| {
        let p = mesh.tri(f);
        let c = (p[1] - p[0]).cross(p[2] - p[0]);
        let n = c / c.length();
        let longest = (0..3).map(|k| (p[(k + 1) % 3] - p[k]).length()).fold(0.0, f64::max);
        let cuts = ((longest / spacing).ceil() as usize).clamp(3, 24);
        let mut turn = 0.0;
        for i in 0..cuts {
            for j in 0..2 * (cuts - i) - 1 {
                // Centers of the small triangles of an even subdivision.
                let (odd, h) = (j % 2, j / 2);
                let step = 1.0 / cuts as f64;
                let k = if odd == 0 { 1.0 / 3.0 } else { 2.0 / 3.0 };
                let (a, b) = ((i as f64 + k) * step, (h as f64 + k) * step);
                let q = p[0] * (1.0 - a - b) + p[1] * a + p[2] * b;
                turn += 1.0;
                if escapes(q + n * lift, n, turn) || o.backfaces && escapes(q - n * lift, -n, turn) {
                    return true;
                }
            }
        }
        false
    };
    let next = AtomicUsize::new(0);
    let found = Mutex::new(Vec::new());
    const CHUNK: usize = 64;
    std::thread::scope(|sc| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            sc.spawn(|| loop {
                let start = next.fetch_add(CHUNK, Ordering::Relaxed);
                if start >= solid.len() {
                    break;
                }
                let part: Vec<usize> =
                    (start..(start + CHUNK).min(solid.len())).filter(|&f| !visible(f)).map(|f| solid[f]).collect();
                if let Ok(mut all) = found.lock() {
                    all.extend(part);
                }
            });
        }
    });
    let mut out = found.into_inner().map_err(|e| e.to_string())?;
    out.sort_unstable();
    Ok(out)
}

impl Mesh {
    /// Drop hidden faces and unused vertices. Names, colors and shading flags stay; a layer
    /// that is hidden completely disappears.
    pub fn remove_hidden(&self, o: &HiddenOptions) -> Result<Mesh, String> {
        let hidden = hidden_faces(self, o)?;
        if hidden.is_empty() {
            return Ok(self.clone());
        }
        if hidden.len() == self.f.len() {
            return Err("remove_hidden: no face is visible; check the ground height".into());
        }
        let mut keep = vec![true; self.f.len()];
        hidden.iter().for_each(|&f| keep[f] = false);
        let mut m = Mesh { v: Vec::new(), f: Vec::new(), c: Vec::new(), ..self.clone() };
        let mut slot = vec![u32::MAX; self.v.len()];
        let mut groups = Vec::new();
        for g in self.grp() {
            let start = m.f.len();
            for i in (g.start..g.end).filter(|&i| keep[i]) {
                m.f.push(self.f[i].map(|v| {
                    if slot[v as usize] == u32::MAX {
                        slot[v as usize] = m.v.len() as u32;
                        m.v.push(self.v[v as usize]);
                    }
                    slot[v as usize]
                }));
                m.c.push(self.c[i]);
            }
            if m.f.len() > start {
                groups.push(Group { start, end: m.f.len(), ..g });
            }
        }
        m.groups = self.groups.as_ref().map(|_| groups);
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims::{box_, cylinder, icosphere};

    fn left(m: &Mesh) -> usize {
        m.remove_hidden(&HiddenOptions::default()).unwrap().f.len()
    }

    #[test]
    fn buried_and_touching_faces_go() {
        let c = [0.5; 3];
        let base = box_(2.0, 1.0, 2.0, c).named("base");
        // Sunk into the base: only its bottom is hidden.
        let sunk = box_(0.5, 1.0, 0.5, c).move_by(0.0, 0.8, 0.0).named("post");
        assert_eq!(left(&Mesh::join([&base, &sunk])), 22);
        // Resting exactly on it gives the same answer.
        let rest = box_(0.5, 1.0, 0.5, c).move_by(0.0, 1.0, 0.0).named("post");
        assert_eq!(left(&Mesh::join([&base, &rest])), 22);
        // A core sealed inside disappears with its layer.
        let core = icosphere(0.3, 1, c).named("core").shade_smooth();
        let m = Mesh::join([&base, &core]).remove_hidden(&HiddenOptions::default()).unwrap();
        assert_eq!((m.f.len(), m.v.len(), m.grp().len()), (12, base.v.len(), 1));
    }

    #[test]
    fn visible_shapes_are_untouched() {
        let c = [0.5; 3];
        for m in [box_(1.0, 1.0, 1.0, c), icosphere(1.0, 3, c), cylinder(0.2, 3.0, 12, c)] {
            assert_eq!(left(&m), m.f.len());
        }
        // The inside of an open cup shows, front or back.
        let cup = cylinder(0.5, 1.0, 16, c).drop_where(|p| p.y > 0.99);
        assert_eq!(left(&cup), cup.f.len());
        assert_eq!(left(&Mesh::new(vec![Vec3::ZERO, Vec3::X, Vec3::Y], vec![[0, 1, 2]], c)), 1);
    }

    #[test]
    fn ground_hides_the_underside() {
        let m = box_(1.0, 1.0, 1.0, [0.5; 3]).move_by(0.0, 0.5, 0.0);
        let o = HiddenOptions { ground: Some(0.0), ..Default::default() };
        assert_eq!(m.remove_hidden(&o).unwrap().f.len(), 10);
        assert!(m.remove_hidden(&HiddenOptions { ground: Some(5.0), ..o }).is_err());
        assert!(m.remove_hidden(&HiddenOptions { rays: 1, ..o }).is_err());
    }
}
