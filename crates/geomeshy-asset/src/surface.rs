//! Parts that follow a path or a surface: sweeps, straps, rings and sheets with thickness.
use geomeshy_core::{Mat3, Vec3};

use crate::{Colors, Facing, Object, Place, Result};

/// Rotation that turns local Y to `up` and local Z as close as possible to `front`.
pub fn facing(up: Vec3, front: Vec3) -> Result<Mat3> {
    let y = up.normalize();
    let x = y.cross(front);
    if !(y.length() > 0.5 && x.length() > 1e-9 * front.length().max(1e-9)) {
        return Err("facing: up and front must be different directions".into());
    }
    let x = x.normalize();
    let z = x.cross(y);
    Ok(Mat3([[x.x, y.x, z.x], [x.y, y.y, z.y], [x.z, y.z, z.z]]))
}

/// Path with the jitter averaged out; its ends stay.
pub fn smooth_path(points: &[Vec3], passes: usize) -> Vec<Vec3> {
    let mut p = points.to_vec();
    for _ in 0..passes {
        let q = p.clone();
        for i in 1..p.len().saturating_sub(1) {
            p[i] = q[i] * 0.5 + (q[i - 1] + q[i + 1]) * 0.25;
        }
    }
    p
}

fn heading(p: &[Vec3], k: usize, closed: bool, what: &str) -> Result<Vec3> {
    let n = p.len();
    let (a, b) = if closed { ((k + n - 1) % n, (k + 1) % n) } else { (k.saturating_sub(1), (k + 1).min(n - 1)) };
    let d = p[b] - p[a];
    if !(d.length() > 1e-12) {
        return Err(format!("{what}: points {a} and {b} are the same"));
    }
    Ok(d.normalize())
}

impl Object {
    /// Elliptic skin over a path. `sizes` holds the half width to the side and toward `front`
    /// for each point; `square` below 1 makes the section boxier.
    #[allow(clippy::too_many_arguments)]
    pub fn sweep(&mut self, path: &[Vec3], sizes: &[(f64, f64)], mat: &str, colors: &Colors, front: Vec3, segs: usize, square: f64, cap: bool, place: &Place) -> Result<()> {
        if path.len() < 2 || (sizes.len() != 1 && sizes.len() != path.len()) {
            return Err(format!("sweep: {} points need 1 pair [side, front] or {0}, got {}", path.len(), sizes.len()));
        }
        if !(3..=512).contains(&segs) || !(square > 0.0 && square <= 4.0) {
            return Err("sweep: segs goes from 3 to 512 and square from 0 to 4".into());
        }
        let mut rows = Vec::with_capacity(path.len());
        let mut last = Vec3::ZERO;
        for (k, &p) in path.iter().enumerate() {
            let d = heading(path, k, false, "sweep")?;
            let mut side = d.cross(front);
            if side.length() < 1e-6 * front.length().max(1e-9) {
                // The path runs along `front` here: keep the last side.
                side = if last.length() > 0.5 { last - d * last.dot(d) } else { d.cross(if d.x.abs() < 0.9 { Vec3::X } else { Vec3::Y }) };
            }
            let side = side.normalize();
            last = side;
            let up = side.cross(d);
            let (w, h) = sizes[if sizes.len() == 1 { 0 } else { k }];
            let bend = |x: f64| x.abs().powf(square).copysign(x);
            rows.push((0..segs).map(|i| {
                let (s, c) = (std::f64::consts::TAU * i as f64 / segs as f64).sin_cos();
                p + side * (bend(c) * w) + up * (bend(s) * h)
            }).collect());
        }
        self.rings(&rows, mat, colors, cap, place)
    }

    /// Tube through rings of points (all the same length), closed around and turned outside out.
    /// Colors: one, one per ring or one per point.
    pub fn rings(&mut self, rows: &[Vec<Vec3>], mat: &str, colors: &Colors, cap: bool, place: &Place) -> Result<()> {
        let n = rows.first().map_or(0, Vec::len);
        if rows.len() < 2 || n < 3 || rows.iter().any(|r| r.len() != n) {
            return Err("rings: needs 2 or more rings with the same number of points (>= 3)".into());
        }
        let colors = match colors {
            Colors::Each(c) if c.len() == rows.len() => Colors::Each(c.iter().flat_map(|c| std::iter::repeat_n(*c, n)).collect()),
            Colors::Each(c) if c.len() != rows.len() * n => {
                return Err(format!("colors has {} entries, expected {} (one per ring) or {} (one per point)", c.len(), rows.len(), rows.len() * n));
            }
            c => c.clone(),
        };
        let v: Vec<Vec3> = rows.iter().flatten().copied().collect();
        let (n, last) = (n as u32, rows.len() as u32 - 1);
        let mut faces = Vec::new();
        for i in 0..last {
            for k in 0..n {
                let b = (k + 1) % n;
                faces.push(vec![i * n + k, (i + 1) * n + k, (i + 1) * n + b, i * n + b]);
            }
        }
        let caps = [(0..n).collect::<Vec<u32>>(), (0..n).rev().map(|k| last * n + k).collect()];
        let mid = v.iter().fold(Vec3::ZERO, |s, p| s + *p) / v.len() as f64;
        let volume: f64 = faces.iter().chain(&caps).flat_map(|f| (1..f.len() - 1).map(move |i| [f[0], f[i], f[i + 1]])).map(|t| {
            let [a, b, c] = t.map(|i| v[i as usize] - mid);
            a.dot(b.cross(c))
        }).sum();
        if cap {
            faces.extend(caps);
        }
        if volume < 0.0 {
            faces.iter_mut().for_each(|f| f.reverse());
        }
        self.raw(&v, &faces, mat, &colors, place)
    }

    /// Flat band along a path; `normals` point out of the surface it lies on and `gap` lifts it.
    #[allow(clippy::too_many_arguments)]
    pub fn strap(&mut self, path: &[Vec3], normals: &[Vec3], width: f64, thickness: f64, mat: &str, colors: &Colors, gap: f64, closed: bool, place: &Place) -> Result<()> {
        let n = path.len();
        if n < if closed { 3 } else { 2 } || (normals.len() != 1 && normals.len() != n) {
            return Err(format!("strap: {n} points need 1 normal or {n}, got {}", normals.len()));
        }
        let normal = |k: usize| normals[if normals.len() == 1 { 0 } else { k }].normalize();
        let path: Vec<Vec3> = (0..n).map(|k| path[k] + normal(k) * gap).collect();
        let mut v = Vec::with_capacity(n * 4);
        for k in 0..n {
            let d = heading(&path, k, closed, "strap")?;
            let side = d.cross(normal(k)).normalize();
            let up = side.cross(d);
            for (x, y) in [(-0.5, 0.0), (-0.42, 1.0), (0.42, 1.0), (0.5, 0.0)] {
                v.push(path[k] + side * (x * width) + up * (y * thickness));
            }
        }
        let colors = match colors {
            Colors::Each(c) if c.len() == n => Colors::Each(c.iter().flat_map(|c| [*c; 4]).collect()),
            c => c.clone(),
        };
        let mut faces: Vec<Vec<u32>> = Vec::new();
        for k in 0..if closed { n } else { n - 1 } as u32 {
            let next = (k + 1) % n as u32;
            for i in 0..4 {
                let j = (i + 1) % 4;
                faces.push(vec![k * 4 + i, k * 4 + j, next * 4 + j, next * 4 + i]);
            }
        }
        if !closed {
            let e = (n as u32 - 1) * 4;
            faces.extend([vec![3, 2, 1, 0], vec![e, e + 1, e + 2, e + 3]]);
        }
        self.raw(&v, &faces, mat, &colors, place)
    }

    /// Plate or leather of some thickness: `rows` is its outer face, the inner one follows.
    #[allow(clippy::too_many_arguments)]
    pub fn sheet(&mut self, rows: &[Vec<Vec3>], thickness: f64, mat: &str, colors: &Colors, lining: Option<geomeshy_core::Rgb>, facing: Facing, place: &Place) -> Result<()> {
        let (nu, nv) = (rows.len(), rows.first().map_or(0, Vec::len));
        if nu < 2 || nv < 2 || rows.iter().any(|r| r.len() != nv) || !(thickness > 0.0) {
            return Err("sheet: needs 2 or more rows with the same number of points (>= 2) and thickness > 0".into());
        }
        colors.expect_len(nu * nv, "sheet")?;
        let mut normals = Vec::with_capacity(nu * nv);
        let mut want = 0.0;
        for i in 0..nu {
            for j in 0..nv {
                let du = rows[(i + 1).min(nu - 1)][j] - rows[i.saturating_sub(1)][j];
                let dv = rows[i][(j + 1).min(nv - 1)] - rows[i][j.saturating_sub(1)];
                let n = du.cross(dv).normalize();
                want += match facing {
                    Facing::Keep => 1.0,
                    Facing::AwayFrom(p) => n.dot(rows[i][j] - p),
                    Facing::Toward(p) => n.dot(p - rows[i][j]),
                    Facing::Along(d) => n.dot(d),
                };
                normals.push(n);
            }
        }
        let turn = want < 0.0;
        let mut v: Vec<Vec3> = rows.iter().flatten().copied().collect();
        for k in 0..nu * nv {
            v.push(v[k] - normals[k] * if turn { -thickness } else { thickness });
        }
        let outer = |k: usize| colors.at(k);
        let c = (0..nu * nv).map(outer).chain((0..nu * nv).map(|k| lining.unwrap_or_else(|| outer(k)))).collect();
        let (nu, nv, m) = (nu as u32, nv as u32, (nu * nv) as u32);
        let mut faces: Vec<Vec<u32>> = Vec::new();
        for i in 0..nu - 1 {
            for j in 0..nv - 1 {
                let a = i * nv + j;
                faces.push(vec![a, a + nv, a + nv + 1, a + 1]);
                faces.push(vec![m + a, m + a + 1, m + a + nv + 1, m + a + nv]);
            }
        }
        let rim: Vec<u32> = (0..nu).map(|i| i * nv)
            .chain((1..nv).map(|j| (nu - 1) * nv + j))
            .chain((0..nu - 1).rev().map(|i| i * nv + nv - 1))
            .chain((1..nv - 1).rev())
            .collect();
        for k in 0..rim.len() {
            let (a, b) = (rim[k], rim[(k + 1) % rim.len()]);
            faces.push(vec![b, a, m + a, m + b]);
        }
        if turn {
            faces.iter_mut().for_each(|f| f.reverse());
        }
        self.raw(&v, &faces, mat, &Colors::Each(c), place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(build: impl Fn(&mut Object) -> Result<()>) -> crate::bake::Audit {
        let mut o = Object::new("part").unwrap();
        build(&mut o).unwrap();
        crate::bake(&o).unwrap().audit()
    }

    #[test]
    fn parts_along_a_path_are_closed_and_face_out() {
        let p = Place::default();
        let white = Colors::One([1.0; 3]);
        let path: Vec<Vec3> = (0..12).map(|i| Vec3::new((i as f64 * 0.4).sin() * 0.3, i as f64 * 0.1, 0.0)).collect();
        let ring: Vec<Vec3> = (0..24).map(|i| { let a = i as f64 / 24.0 * std::f64::consts::TAU; Vec3::new(a.sin(), 0.0, a.cos()) }).collect();
        let back: Vec<Vec3> = ring.iter().rev().copied().collect();
        let dome: Vec<Vec<Vec3>> = (0..6).map(|i| (0..8).map(|j| {
            let (a, b) = (0.2 + i as f64 * 0.2, j as f64 * 0.2);
            Vec3::new(a.sin() * b.sin(), a.cos(), a.sin() * b.cos())
        }).collect()).collect();
        let audits = [
            part(|o| o.sweep(&path, &[(0.05, 0.02)], "m", &white, Vec3::Z, 10, 1.0, true, &p)),
            part(|o| o.rings(&[ring.clone(), ring.iter().map(|q| *q + Vec3::Y).collect()], "m", &white, true, &p)),
            part(|o| o.rings(&[back.clone(), back.iter().map(|q| *q + Vec3::Y).collect()], "m", &white, true, &p)),
            part(|o| o.strap(&path, &[Vec3::Z], 0.04, 0.01, "m", &white, 0.0, false, &p)),
            part(|o| o.strap(&ring, &ring, 0.1, 0.02, "m", &white, 0.01, true, &p)),
            part(|o| o.sheet(&dome, 0.03, "m", &white, None, Facing::AwayFrom(Vec3::ZERO), &p)),
            part(|o| o.sheet(&dome.iter().rev().cloned().collect::<Vec<_>>(), 0.03, "m", &white, None, Facing::AwayFrom(Vec3::ZERO), &p)),
        ];
        for (i, a) in audits.iter().enumerate() {
            assert!(a.open_edges == 0 && a.inverted.is_empty(), "part {i}: {} open, inverted {:?}", a.open_edges, a.inverted);
        }
    }

    #[test]
    fn facing_turns_a_part_to_its_surface() {
        let m = facing(Vec3::new(0.0, 2.0, 0.0), Vec3::new(1.0, 0.5, 0.0)).unwrap();
        assert!((m.mul_vec(Vec3::Z) - Vec3::X).length() < 1e-12 && (m.mul_vec(Vec3::Y) - Vec3::Y).length() < 1e-12);
        assert!((m.determinant() - 1.0).abs() < 1e-12);
        assert!(facing(Vec3::Y, Vec3::Y).is_err());
    }
}
