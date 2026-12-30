//! Parts for [`Object`]: chamfered boxes, lathes, tubes, plates, grids, crystals, feathers.
use std::f64::consts::{PI, TAU};

use geomeshy_core::{Mat3, Rgb, Vec3};
use geomeshy_mesh::Mesh;
use geomeshy_sdf::{self as sdf, MeshOptions, Sdf};

use crate::{polygon, Colors, Object, Place, Result};

fn shade(c: Rgb, k: f64) -> Rgb {
    c.map(|x| (x * k).min(1.0))
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn unit(v: Vec3, what: &str) -> Result<Vec3> {
    let l = v.length();
    if !l.is_finite() || l < 1e-12 {
        return Err(format!("{what}: direction cannot be zero"));
    }
    Ok(v / l)
}

fn sides(n: usize, what: &str) -> Result<()> {
    if (3..=512).contains(&n) {
        Ok(())
    } else {
        Err(format!("{what}: sides must be between 3 and 512, got {n}"))
    }
}

/// Which way the faces of an open surface should look.
#[derive(Clone, Copy, Debug)]
pub enum Facing {
    /// As given.
    Keep,
    AwayFrom(Vec3),
    Toward(Vec3),
    Along(Vec3),
}

/// One ellipsoid of a [`blob`].
#[derive(Clone, Copy, Debug)]
pub struct Ball {
    pub center: Vec3,
    pub radii: Vec3,
    pub rot: Mat3,
}

impl Object {
    /// Box centered on `place.at`. `bevel` chamfers every edge, `taper` scales the top,
    /// `jitter` moves each corner by up to that many meters.
    #[allow(clippy::too_many_arguments)]
    pub fn cuboid(
        &mut self,
        size: Vec3,
        mat: &str,
        color: Rgb,
        bevel: f64,
        jitter: f64,
        taper: f64,
        place: &Place,
    ) -> Result<()> {
        let s = size.to_array();
        if s.iter().any(|x| !x.is_finite() || *x <= 0.0) {
            return Err(format!("box: size must be positive, got {s:?}"));
        }
        if !(bevel >= 0.0 && jitter >= 0.0 && taper >= 0.0) {
            return Err("box: bevel, jitter and taper cannot be negative".into());
        }
        let sign = |c: usize, a: usize| if c >> a & 1 == 1 { 1.0 } else { -1.0 };
        let mut corner = [Vec3::ZERO; 8];
        for (c, p) in corner.iter_mut().enumerate() {
            let k = if sign(c, 1) > 0.0 { taper.max(1e-6) } else { 1.0 };
            *p = Vec3::new(
                sign(c, 0) * s[0] / 2.0 * k,
                sign(c, 1) * s[1] / 2.0,
                sign(c, 2) * s[2] / 2.0 * k,
            );
            if jitter > 0.0 {
                let mut r = || self.rng.range(-jitter, jitter);
                *p += Vec3::new(r(), r(), r());
            }
        }
        // Counter-clockwise corner loops of the six faces: (axis, positive side).
        let loops: Vec<(usize, [usize; 4])> = (0..3)
            .flat_map(|a| {
                let (u, w) = (1 << ((a + 1) % 3), 1 << ((a + 2) % 3));
                let hi = 1 << a;
                [(a, [0, w, u | w, u]), (a, [hi, hi | u, hi | u | w, hi | w])]
            })
            .collect();
        let b = bevel.min(s.iter().copied().fold(f64::INFINITY, f64::min) * 0.4);
        if b <= 1e-9 {
            let faces: Vec<Vec<u32>> = loops
                .iter()
                .map(|(_, l)| l.iter().map(|&i| i as u32).collect())
                .collect();
            return self.raw(&corner, &faces, mat, &Colors::One(color), place);
        }
        // Three vertices per corner, one on each face that meets there.
        let id = |c: usize, a: usize| (c * 3 + a) as u32;
        let mut v = Vec::with_capacity(24);
        for c in 0..8 {
            for a in 0..3 {
                let mut p = corner[c];
                for other in (0..3).filter(|x| *x != a) {
                    let e = corner[c ^ (1 << other)] - corner[c];
                    p += e * (b / e.length().max(1e-9)).min(0.45);
                }
                v.push(p);
            }
        }
        let mut faces: Vec<Vec<u32>> = loops
            .iter()
            .map(|(a, l)| l.iter().map(|&c| id(c, *a)).collect())
            .collect();
        for (a, l) in &loops {
            for i in 0..4 {
                let (c, d) = (l[i], l[(i + 1) % 4]);
                // Neighbor face across this edge: the axis both corners share besides `a`.
                let along = (c ^ d).trailing_zeros() as usize;
                let n = 3 - a - along;
                if *a < n {
                    faces.push(vec![id(d, *a), id(c, *a), id(c, n), id(d, n)]);
                }
            }
        }
        for c in 0..8usize {
            let even = c.count_ones() % 2 == 1;
            faces.push(if even {
                vec![id(c, 0), id(c, 1), id(c, 2)]
            } else {
                vec![id(c, 2), id(c, 1), id(c, 0)]
            });
        }
        self.raw(&v, &faces, mat, &Colors::One(color), place)
    }

    /// Surface of revolution around Y from `(radius, y)` pairs, bottom to top. A radius
    /// of 0 closes the end. `colors` may give one color per profile point.
    pub fn lathe(
        &mut self,
        profile: &[(f64, f64)],
        mat: &str,
        colors: &Colors,
        segs: usize,
        wobble: f64,
        place: &Place,
    ) -> Result<()> {
        sides(segs, "lathe")?;
        if profile.len() < 2 || profile.iter().any(|p| p.0.is_nan() || p.0 < 0.0) {
            return Err("lathe: needs at least 2 [radius, y] points with radius >= 0".into());
        }
        colors.expect_len(profile.len(), "lathe")?;
        // Upward along the outside gives outward faces. A profile written downward is
        // turned, unless the caller did so with `flip`.
        let around = |p: &[(f64, f64)]| p.iter().zip(p.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum::<f64>();
        let (first, last) = (profile[0], profile[profile.len() - 1]);
        // Close open ends along the axis, where they are filled or left open.
        let mut closed = profile.to_vec();
        closed.extend([(0.0, last.1), (0.0, first.1)]);
        let down = around(&closed) < 0.0;
        let (mut v, mut c, mut rows) = (Vec::new(), Vec::new(), Vec::new());
        for (k, &(r, y)) in profile.iter().enumerate() {
            let n = if r <= 1e-6 { 1 } else { segs };
            rows.push((v.len() as u32, n));
            for i in 0..n {
                let a = TAU * i as f64 / segs as f64;
                let q = if wobble > 0.0 {
                    r * (1.0 + self.rng.range(-wobble, wobble))
                } else {
                    r
                };
                v.push(Vec3::new(a.cos() * q, y, a.sin() * q));
                c.push(colors.at(k));
            }
        }
        let mut faces = Vec::new();
        for w in rows.windows(2) {
            let ((a, na), (b, nb)) = (w[0], w[1]);
            for i in 0..segs as u32 {
                let j = (i + 1) % segs as u32;
                match (na, nb) {
                    (1, 1) => break,
                    (1, _) => faces.push(vec![a, b + i, b + j]),
                    (_, 1) => faces.push(vec![a + i, b, a + j]),
                    _ => faces.push(vec![a + i, b + i, b + j, a + j]),
                }
            }
        }
        if down && !place.flip {
            faces.iter_mut().for_each(|f| f.reverse());
        }
        self.raw(&v, &faces, mat, &Colors::Each(c), place)
    }

    /// Tube through `points`, one radius or one per point.
    #[allow(clippy::too_many_arguments)]
    pub fn tube(
        &mut self,
        points: &[Vec3],
        radii: &[f64],
        mat: &str,
        colors: &Colors,
        segs: usize,
        cap: bool,
        place: &Place,
    ) -> Result<()> {
        sides(segs, "tube")?;
        let n = points.len();
        if n < 2 || (radii.len() != 1 && radii.len() != n) {
            return Err(format!(
                "tube: {n} points need 1 radius or {n}, got {}",
                radii.len()
            ));
        }
        colors.expect_len(n, "tube")?;
        let (mut v, mut c) = (Vec::new(), Vec::new());
        let mut up: Option<Vec3> = None;
        for k in 0..n {
            let d = unit(points[(k + 1).min(n - 1)] - points[k.saturating_sub(1)], "tube").map_err(|e| format!("{e}: points {} and {} of {n} are the same", k.saturating_sub(1), (k + 1).min(n - 1)))?;
            let r = up.unwrap_or(if d.y.abs() < 0.9 { Vec3::Y } else { Vec3::X });
            let mut u = d.cross(r);
            if u.length() < 1e-6 {
                u = d.cross(if d.x.abs() < 0.9 { Vec3::X } else { Vec3::Z });
            }
            let u = u.normalize();
            let w = u.cross(d).normalize();
            up = Some(w);
            for i in 0..segs {
                let a = TAU * i as f64 / segs as f64;
                v.push(points[k] + (u * a.cos() + w * a.sin()) * radii[if radii.len() == 1 { 0 } else { k }]);
                c.push(colors.at(k));
            }
        }
        let s = segs as u32;
        let mut faces: Vec<Vec<u32>> = Vec::new();
        for k in 0..n as u32 - 1 {
            for i in 0..s {
                let j = (i + 1) % s;
                faces.push(vec![(k + 1) * s + i, (k + 1) * s + j, k * s + j, k * s + i]);
            }
        }
        if cap {
            faces.push((0..s).collect());
            faces.push(((n as u32 - 1) * s..n as u32 * s).rev().collect());
        }
        self.raw(&v, &faces, mat, &Colors::Each(c), place)
    }

    /// Plate: a simple 2D outline in XY, extruded along Z and centered on it.
    pub fn plate(
        &mut self,
        outline: &[[f64; 2]],
        depth: f64,
        bevel: f64,
        mat: &str,
        color: Rgb,
        place: &Place,
    ) -> Result<()> {
        if outline.len() < 3 || depth.is_nan() || depth <= 0.0 || bevel.is_nan() || bevel < 0.0 {
            return Err("plate: needs 3 or more [x, y] points, depth > 0 and bevel >= 0".into());
        }
        let mut p = outline.to_vec();
        let area = polygon::area2(&p);
        if area.abs() < 1e-12 {
            return Err("plate: outline has no area".into());
        }
        if area < 0.0 {
            p.reverse();
        }
        let b = bevel.min(depth * 0.45);
        let inner = if b > 0.0 { polygon::inset(&p, b) } else { p.clone() };
        if polygon::area2(&inner) <= 0.0 {
            return Err("plate: bevel is larger than the outline".into());
        }
        let h = depth / 2.0;
        let rings: Vec<(&[[f64; 2]], f64)> = if b > 0.0 {
            vec![(&inner, -h), (&p, b - h), (&p, h - b), (&inner, h)]
        } else {
            vec![(&p, -h), (&p, h)]
        };
        let v: Vec<Vec3> = rings
            .iter()
            .flat_map(|(r, z)| r.iter().map(|q| Vec3::new(q[0], q[1], *z)))
            .collect();
        let n = p.len() as u32;
        let last = (rings.len() as u32 - 1) * n;
        let mut faces = vec![(0..n).rev().collect(), (last..last + n).collect()];
        for k in 0..rings.len() as u32 - 1 {
            for i in 0..n {
                let j = (i + 1) % n;
                faces.push(vec![k * n + i, k * n + j, (k + 1) * n + j, (k + 1) * n + i]);
            }
        }
        self.raw(&v, &faces, mat, &Colors::One(color), place)
    }

    /// Surface through rows of points (all the same length).
    pub fn grid(
        &mut self,
        rows: &[Vec<Vec3>],
        mat: &str,
        colors: &Colors,
        facing: Facing,
        place: &Place,
    ) -> Result<()> {
        let n = rows.first().map_or(0, Vec::len);
        if rows.len() < 2 || n < 2 || rows.iter().any(|r| r.len() != n) {
            return Err("grid: needs 2 or more rows with the same number of points (>= 2)".into());
        }
        let v: Vec<Vec3> = rows.iter().flatten().copied().collect();
        let n = n as u32;
        let mut faces = Vec::new();
        for i in 0..rows.len() as u32 - 1 {
            for j in 0..n - 1 {
                let (a, b) = (i * n + j, (i + 1) * n + j);
                faces.push(vec![a, a + 1, b + 1, b]);
            }
        }
        for f in &mut faces {
            let q: Vec<Vec3> = f.iter().map(|&i| v[i as usize]).collect();
            let m = (q[0] + q[1] + q[2] + q[3]) / 4.0;
            let want = match facing {
                Facing::Keep => continue,
                Facing::AwayFrom(p) => m - p,
                Facing::Toward(p) => p - m,
                Facing::Along(d) => d,
            };
            if polygon::newell(&q).dot(want) < 0.0 {
                f.reverse();
            }
        }
        self.raw(&v, &faces, mat, colors, place)
    }

    /// Faceted crystal standing on `place.at`, narrow at the base, off-center tip.
    pub fn crystal(
        &mut self,
        radius: f64,
        height: f64,
        mat: &str,
        color: Rgb,
        n: usize,
        place: &Place,
    ) -> Result<()> {
        sides(n, "crystal")?;
        if !(radius > 0.0 && height > 0.0) {
            return Err("crystal: radius and height must be positive".into());
        }
        let (mut v, mut c) = (Vec::new(), Vec::new());
        for (y, q, k) in [(0.0, 0.72, 0.55), (0.18, 1.0, 0.75), (0.68, 0.88, 1.0)] {
            for i in 0..n {
                let a = TAU * i as f64 / n as f64;
                let lift = if y > 0.0 { 0.05 * (a * 2.0 + 1.0).sin() } else { 0.0 };
                v.push(Vec3::new(a.cos() * radius * q, (y + lift) * height, a.sin() * radius * q));
                c.push(shade(color, k));
            }
        }
        v.push(Vec3::new(radius * 0.2, height, radius * 0.1));
        c.push(color);
        let n = n as u32;
        let mut faces: Vec<Vec<u32>> = vec![(0..n).collect()];
        for i in 0..n {
            let j = (i + 1) % n;
            for k in 0..2 {
                faces.push(vec![k * n + i, (k + 1) * n + i, (k + 1) * n + j, k * n + j]);
            }
            faces.push(vec![2 * n + i, 3 * n, 2 * n + j]);
        }
        let place = Place {
            flat: true,
            ..place.clone()
        };
        self.raw(&v, &faces, mat, &Colors::Each(c), &place)
    }

    /// Feather or leaf: raised midrib, rounded tip, color from `c0` to `c1`.
    #[allow(clippy::too_many_arguments)]
    pub fn feather(
        &mut self,
        dir: Vec3,
        up: Vec3,
        length: f64,
        width: f64,
        mat: &str,
        c0: Rgb,
        c1: Rgb,
        tip: Option<Rgb>,
        droop: f64,
        camber: f64,
        steps: usize,
        place: &Place,
    ) -> Result<()> {
        if !(length > 0.0 && width > 0.0 && (1..=256).contains(&steps)) {
            return Err("feather: length and width must be positive, steps 1 to 256".into());
        }
        let d = unit(dir, "feather")?;
        let side = unit(d.cross(up), "feather (dir and up are parallel)")?;
        let up = side.cross(d);
        let (mut v, mut c, mut faces) = (Vec::new(), Vec::new(), Vec::new());
        for k in 0..=steps {
            let t = k as f64 / steps as f64;
            let w = width
                * (0.35 + 0.65 * ((t * 1.55).min(1.0) * PI / 2.0).sin())
                * (1.0 - smooth(0.72, 1.04, t) * 0.93)
                * 0.5;
            let p = d * (length * t) - up * (droop * length * t * t);
            let col = match tip {
                Some(x) if t > 0.7 => x,
                _ => geomeshy_core::mix(c0, c1, smooth(0.1, 0.95, t)),
            };
            let back = d * (-w * 0.35);
            v.extend([p + side * w + back, p + up * (camber * w), p - side * w + back]);
            c.extend([shade(col, 0.86), shade(col, 1.08), shade(col, 0.86)]);
        }
        for k in 0..steps as u32 {
            let a = k * 3;
            faces.push(vec![a, a + 1, a + 4, a + 3]);
            faces.push(vec![a + 1, a + 2, a + 5, a + 4]);
        }
        self.raw(&v, &faces, mat, &Colors::Each(c), place)
    }

    /// Add a triangle mesh. `color(position, normal)` paints each vertex; `None` keeps
    /// the mesh colors.
    pub fn mesh(
        &mut self,
        m: &Mesh,
        mat: &str,
        color: Option<&mut dyn FnMut(Vec3, Vec3) -> Result<Rgb>>,
        place: &Place,
    ) -> Result<()> {
        if m.is_empty() {
            return Err("mesh: the mesh is empty".into());
        }
        if let Some(color) = color {
            let normals = geomeshy_mesh::surface::vertex_normals(m);
            let c = m
                .v
                .iter()
                .zip(&normals)
                .map(|(p, n)| color(*p, *n))
                .collect::<Result<Vec<_>>>()?;
            let f: Vec<Vec<u32>> = m.f.iter().map(|t| t.to_vec()).collect();
            return self.raw(&m.v, &f, mat, &Colors::Each(c), place);
        }
        // Face colors: split vertices only where the color changes.
        let mut ids = std::collections::HashMap::new();
        let (mut v, mut c, mut f) = (Vec::new(), Vec::new(), Vec::new());
        for (t, col) in m.f.iter().zip(&m.c) {
            f.push(
                t.iter()
                    .map(|&i| {
                        *ids.entry((i, col.map(f64::to_bits))).or_insert_with(|| {
                            v.push(m.v[i as usize]);
                            c.push(*col);
                            v.len() as u32 - 1
                        })
                    })
                    .collect(),
            );
        }
        self.raw(&v, &f, mat, &Colors::Each(c), place)
    }

    /// Remove everything on the side `normal` points to. The cut is left open.
    pub fn cut(&mut self, point: Vec3, normal: Vec3) -> Result<()> {
        let n = unit(normal, "cut")?;
        let side: Vec<f64> = self.v.iter().map(|p| (*p - point).dot(n)).collect();
        let mut made = std::collections::HashMap::new();
        let faces = std::mem::take(&mut self.f);
        for mut face in faces {
            if face.v.iter().all(|&i| side[i as usize] <= 1e-9) {
                self.f.push(face);
                continue;
            }
            let mut out: Vec<u32> = Vec::new();
            for i in 0..face.v.len() {
                let (a, b) = (face.v[i], face.v[(i + 1) % face.v.len()]);
                let (da, db) = (side[a as usize], side[b as usize]);
                if da <= 1e-9 {
                    out.push(a);
                }
                if (da < -1e-9 && db > 1e-9) || (da > 1e-9 && db < -1e-9) {
                    let id = *made.entry((a.min(b), a.max(b))).or_insert_with(|| {
                        let t = da / (da - db);
                        let (p, q) = (self.v[a as usize], self.v[b as usize]);
                        let (c, d) = (self.c[a as usize], self.c[b as usize]);
                        self.v.push(p + (q - p) * t);
                        self.c.push(geomeshy_core::mix(c, d, t));
                        self.v.len() as u32 - 1
                    });
                    out.push(id);
                }
            }
            if out.len() >= 3 {
                face.v = out;
                self.f.push(face);
            }
        }
        Ok(())
    }
}

/// One continuous skin around overlapping ellipsoids: voxel surface, smoothing and
/// decimation to about `triangles` (0 keeps the full density).
pub fn blob(balls: &[Ball], voxel: f64, iterations: usize, triangles: usize) -> Result<Mesh> {
    if balls.is_empty() || balls.len() > 512 {
        return Err("blob: 1 to 512 balls".into());
    }
    if balls.iter().any(|b| b.radii.to_array().iter().any(|r| r.is_nan() || *r <= 0.0)) {
        return Err("blob: radii must be positive".into());
    }
    let (mut lo, mut hi) = (Vec3::ZERO, Vec3::ZERO);
    for (i, b) in balls.iter().enumerate() {
        // Exact extent of a rotated ellipsoid.
        let e = Vec3::from_fn(|a| {
            (0..3)
                .map(|k| (b.rot.0[a][k] * b.radii.to_array()[k]).powi(2))
                .sum::<f64>()
                .sqrt()
        });
        lo = if i == 0 { b.center - e } else { lo.min(b.center - e) };
        hi = if i == 0 { b.center + e } else { hi.max(b.center + e) };
    }
    let size = hi - lo;
    let cells = size.to_array().iter().map(|s| s / voxel + 8.0).product::<f64>();
    if voxel.is_nan() || voxel <= 0.0 || cells > 3e7 {
        return Err(format!(
            "blob: voxel {voxel} is out of range; use at least {:.4} for this size",
            (size.x * size.y * size.z / 2e7).cbrt()
        ));
    }
    let list = balls.to_vec();
    let field = Sdf::new(move |p| {
        let mut best = f64::INFINITY;
        for b in &list {
            let (q, m) = (p - b.center, &b.rot.0);
            // Transpose of the rotation brings the point into the ellipsoid frame.
            let l = Vec3::from_fn(|k| m[0][k] * q.x + m[1][k] * q.y + m[2][k] * q.z);
            let r = b.radii;
            let k0 = Vec3::new(l.x / r.x, l.y / r.y, l.z / r.z).length();
            let k1 = Vec3::new(l.x / r.x / r.x, l.y / r.y / r.y, l.z / r.z / r.z).length();
            let d = if k1 < 1e-12 {
                -r.x.min(r.y).min(r.z)
            } else {
                k0 * (k0 - 1.0) / k1
            };
            best = best.min(d);
        }
        best
    });
    let pad = Vec3::from_fn(|_| voxel * 4.0);
    let mut m = sdf::mesh_closed(
        &field,
        &MeshOptions {
            lo: lo - pad,
            hi: hi + pad,
            res: voxel,
            color: Some([1.0; 3]),
            smooth_iter: 0,
        },
    );
    if m.is_empty() {
        return Err("blob: voxel is too coarse for these radii".into());
    }
    drop_voids(&mut m);
    let mut near: Vec<Vec<u32>> = vec![Vec::new(); m.v.len()];
    for t in &m.f {
        for k in 0..3 {
            near[t[k] as usize].extend([t[(k + 1) % 3], t[(k + 2) % 3]]);
        }
    }
    for l in &mut near {
        l.sort_unstable();
        l.dedup();
    }
    for _ in 0..iterations.min(200) {
        m.v = (0..m.v.len())
            .map(|i| {
                if near[i].is_empty() {
                    return m.v[i];
                }
                let s = near[i].iter().fold(Vec3::ZERO, |a, &j| a + m.v[j as usize]);
                m.v[i] * 0.5 + s * (0.5 / near[i].len() as f64)
            })
            .collect();
    }
    if triangles > 0 && m.f.len() > triangles {
        m = m
            .decimate_qem(triangles)
            .map_err(|e| format!("blob: {e}"))?;
    }
    Ok(m)
}

/// Remove closed shells that face inward: air pockets nobody can see.
fn drop_voids(m: &mut Mesh) {
    fn root(p: &mut [u32], mut i: u32) -> u32 {
        while p[i as usize] != i {
            p[i as usize] = p[p[i as usize] as usize];
            i = p[i as usize];
        }
        i
    }
    let mut parent: Vec<u32> = (0..m.v.len() as u32).collect();
    for t in &m.f {
        for k in [t[1], t[2]] {
            let (a, b) = (root(&mut parent, t[0]), root(&mut parent, k));
            parent[a as usize] = b;
        }
    }
    let mut volume = vec![0.0; m.v.len()];
    let shell: Vec<usize> = m.f.iter().map(|t| root(&mut parent, t[0]) as usize).collect();
    for (t, &s) in m.f.iter().zip(&shell) {
        let [a, b, c] = t.map(|i| m.v[i as usize]);
        volume[s] += a.dot(b.cross(c));
    }
    if shell.iter().any(|&s| volume[s] < 0.0) {
        let keep: Vec<usize> = (0..m.f.len()).filter(|&i| volume[shell[i]] >= 0.0).collect();
        let name = m.name.clone();
        *m = m.subset(&keep, &name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bake, rot, to_glb, Material};

    const W: Rgb = [1.0; 3];

    /// Balls that barely touch used to pinch into non-manifold edges.
    #[test]
    fn blob_is_always_closed() {
        for n in 0..12 {
            let balls: Vec<Ball> = (0..14)
                .map(|i| {
                    let a = (i * (n + 3)) as f64 * 1.7;
                    Ball {
                        center: Vec3::new(a.cos() * 2.0, (a * 0.7).sin() * 0.6, a.sin() * 2.0),
                        radii: Vec3::new(0.7, 0.5 + 0.1 * (i % 4) as f64, 0.6),
                        rot: Mat3::IDENTITY,
                    }
                })
                .collect();
            let m = blob(&balls, 0.12, 3, 900).unwrap();
            assert!(m.boundary_loops().unwrap().is_empty(), "case {n}");
            assert!(m.f.len() <= 960 && m.volume() > 0.0, "case {n}");
        }
    }

    #[test]
    fn blob_drops_hidden_voids() {
        // Balls on a sphere enclose an empty middle.
        let balls: Vec<Ball> = (0..60)
            .map(|i| {
                let y = 1.0 - 2.0 * (i as f64 + 0.5) / 60.0;
                let (r, a) = ((1.0 - y * y).sqrt(), i as f64 * 2.39996);
                Ball {
                    center: Vec3::new(a.cos() * r, y, a.sin() * r) * 2.0,
                    radii: Vec3::splat(0.8),
                    rot: Mat3::IDENTITY,
                }
            })
            .collect();
        let m = blob(&balls, 0.15, 0, 0).unwrap();
        assert!(m.f.iter().flatten().all(|&i| m.v[i as usize].length() > 1.9), "inner shell left");
    }

    /// Closed, consistently wound and facing outward.
    fn solid(o: &Object) -> f64 {
        let b = bake(o).unwrap();
        let mut e = std::collections::HashMap::new();
        for t in &b.f {
            for k in 0..3 {
                *e.entry((t[k], t[(k + 1) % 3])).or_insert(0) += 1;
            }
        }
        for (&(a, c), n) in &e {
            assert_eq!(*n, 1);
            assert_eq!(e.get(&(c, a)), Some(&1), "open edge {a}-{c}");
        }
        Mesh::new(b.v, b.f, W).volume()
    }

    #[test]
    fn solids_are_closed_and_outward() {
        let p = Place::default();
        let near = |a: f64, b: f64| assert!((a - b).abs() < b * 0.06, "{a} vs {b}");
        let mut o = Object::new("a").unwrap();
        o.cuboid(Vec3::new(1.0, 2.0, 3.0), "m", W, 0.0, 0.0, 1.0, &p).unwrap();
        near(solid(&o), 6.0);
        let mut o = Object::new("a").unwrap();
        o.cuboid(Vec3::new(1.0, 2.0, 3.0), "m", W, 0.05, 0.0, 1.0, &p).unwrap();
        assert_eq!(o.triangles(), 44);
        near(solid(&o), 6.0);
        let mut o = Object::new("a").unwrap();
        o.lathe(&[(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.0, 2.0)], "m", &Colors::One(W), 48, 0.0, &p).unwrap();
        near(solid(&o), TAU);
        let mut o = Object::new("a").unwrap();
        o.tube(&[Vec3::ZERO, Vec3::Y, Vec3::new(0.0, 2.0, 0.0)], &[1.0], "m", &Colors::One(W), 48, true, &p).unwrap();
        near(solid(&o), TAU);
        // Concave outline, clockwise on purpose.
        let l = [[0.0, 0.0], [0.0, 2.0], [1.0, 2.0], [1.0, 1.0], [2.0, 1.0], [2.0, 0.0]];
        for bevel in [0.0, 0.02] {
            let mut o = Object::new("a").unwrap();
            o.plate(&l, 1.0, bevel, "m", W, &p).unwrap();
            near(solid(&o), 3.0);
        }
        let mut o = Object::new("a").unwrap();
        o.crystal(1.0, 3.0, "m", W, 6, &p).unwrap();
        assert!(solid(&o) > 0.0);
        let ball = Ball { center: Vec3::X, radii: Vec3::new(1.0, 0.5, 0.5), rot: rot(0.0, 0.0, 40.0) };
        let m = blob(&[ball], 0.06, 2, 600).unwrap();
        assert!(m.f.len() <= 600);
        near(m.volume(), 4.0 / 3.0 * PI * 0.25);
    }

    #[test]
    fn mirrored_and_cut() {
        let mut a = Object::new("a").unwrap();
        a.cuboid(Vec3::new(1.0, 1.0, 1.0), "m", W, 0.0, 0.0, 1.0, &Place::default()).unwrap();
        let mut b = Object::new("b").unwrap();
        b.add(&a, Vec3::ZERO, &Mat3::scale(Vec3::new(-2.0, 1.0, 1.0))).unwrap();
        assert!((solid(&b) - 2.0).abs() < 1e-9);
        b.cut(Vec3::ZERO, Vec3::X).unwrap();
        let (lo, hi) = b.bounds().unwrap();
        assert!((lo.x + 1.0).abs() < 1e-9 && hi.x.abs() < 1e-9);
    }

    #[test]
    fn occlusion_normals_and_named_materials() {
        let mut o = Object::new("chest").unwrap();
        let p = Place::default();
        o.cuboid(Vec3::new(4.0, 0.2, 4.0), "wood", W, 0.0, 0.0, 1.0, &p).unwrap();
        o.lathe(&[(0.5, 0.1), (0.5, 2.0), (0.0, 2.0)], "gold", &Colors::One(W), 16, 0.0, &p).unwrap();
        o.finish.ao_distance = 2.0;
        let b = bake(&o).unwrap();
        // The foot of the post is darker than its top.
        assert!(b.c[8][0] < b.c[8 + 16][0] - 0.1, "{:?} {:?}", b.c[8], b.c[8 + 16]);
        // 90 degree box edges stay hard.
        assert!(b.n[0].iter().all(|n| (n.to_array().iter().map(|x| x.abs()).fold(0.0, f64::max) - 1.0).abs() < 1e-9));
        let mut gold = Material::named("gold");
        gold.metallic = 1.0;
        let (doc, _) = geomeshy_export::unpack_glb(&to_glb(&[b], &[gold])).unwrap();
        assert_eq!(doc["nodes"][0]["name"], "chest");
        assert_eq!(doc["meshes"][0]["primitives"].as_array().unwrap().len(), 2);
        assert_eq!(doc["materials"][0]["name"], "wood");
        assert_eq!(doc["materials"][1]["pbrMetallicRoughness"]["metallicFactor"], 1.0);
    }

    #[test]
    fn mistakes_are_explained() {
        let mut o = Object::new("a").unwrap();
        assert!(bake(&o).unwrap_err().contains("no visible faces"));
        let e = o.raw(&[Vec3::ZERO], &[vec![0, 1, 2]], "m", &Colors::One(W), &Place::default()).unwrap_err();
        assert!(e.contains("uses vertex 1"), "{e}");
        assert!(o.lathe(&[(1.0, 0.0)], "m", &Colors::One(W), 8, 0.0, &Place::default()).is_err());
    }
}
