//! `Kit`: triangle soup with per-face color and guaranteed outward winding.
//! The building block of the architecture generators (port of `arch.Kit`).

use std::f64::consts::PI;

use geomeshy_core::{mix, Rng};

use crate::{Mesh, Rgb, Vec3};

/// Color for a tube quad: fixed, or computed from (segment index, outward direction).
pub enum Paint<'a> {
    Solid(Rgb),
    By(&'a dyn Fn(usize, Vec3) -> Rgb),
}

impl From<Rgb> for Paint<'_> {
    fn from(c: Rgb) -> Self {
        Paint::Solid(c)
    }
}

#[derive(Default)]
pub struct Kit {
    p: Vec<Vec3>,
    c: Vec<Rgb>,
}

impl Kit {
    pub fn new() -> Kit {
        Kit::default()
    }

    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: Rgb, out: Vec3) {
        let (b, c) = if (b - a).cross(c - a).dot(out) < 0.0 {
            (c, b)
        } else {
            (b, c)
        };
        self.p.extend([a, b, c]);
        self.c.push(col);
    }

    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: Rgb, out: Vec3) {
        self.tri(a, b, c, col, out);
        self.tri(a, c, d, col, out);
    }

    /// Box in a local frame (origin `o`, axes `eu`/`ev`, Y up): `u`, `v`, `z` are (min, max).
    #[allow(clippy::too_many_arguments)]
    pub fn box_(
        &mut self,
        o: Vec3,
        eu: Vec3,
        ev: Vec3,
        u: (f64, f64),
        v: (f64, f64),
        z: (f64, f64),
        col: Rgb,
        dark: Rgb,
    ) {
        let p = |a: f64, b: f64, h: f64| o + eu * a + ev * b + Vec3::Y * h;
        let ((u0, u1), (v0, v1), (z0, z1)) = (u, v, z);
        let top = mix(col, [1.0; 3], 0.12);
        self.quad(
            p(u0, v0, z1),
            p(u1, v0, z1),
            p(u1, v1, z1),
            p(u0, v1, z1),
            top,
            Vec3::Y,
        );
        self.quad(
            p(u0, v0, z0),
            p(u1, v0, z0),
            p(u1, v1, z0),
            p(u0, v1, z0),
            dark,
            -Vec3::Y,
        );
        self.quad(
            p(u1, v0, z0),
            p(u1, v1, z0),
            p(u1, v1, z1),
            p(u1, v0, z1),
            col,
            eu,
        );
        self.quad(
            p(u0, v0, z0),
            p(u0, v1, z0),
            p(u0, v1, z1),
            p(u0, v0, z1),
            dark,
            -eu,
        );
        self.quad(
            p(u0, v1, z0),
            p(u1, v1, z0),
            p(u1, v1, z1),
            p(u0, v1, z1),
            col,
            ev,
        );
        self.quad(
            p(u0, v0, z0),
            p(u1, v0, z0),
            p(u1, v0, z1),
            p(u0, v0, z1),
            dark,
            -ev,
        );
    }

    /// Open tube through `pts`, radius tapering r0 -> r1, `n` sides.
    pub fn tube<'a>(
        &mut self,
        pts: &[Vec3],
        r0: f64,
        r1: f64,
        n: usize,
        colors: impl Into<Paint<'a>>,
    ) {
        let colors = colors.into();
        let m = pts.len();
        let rings: Vec<Vec<Vec3>> = (0..m)
            .map(|k| {
                let q = pts[k];
                let d = if k + 1 < m {
                    pts[k + 1] - q
                } else {
                    q - pts[k - 1]
                };
                let d = d / (d.length() + 1e-12);
                let refv = if d.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
                let a = d.cross(refv).normalize();
                let b = d.cross(a);
                let r = r0 + (r1 - r0) * k as f64 / (m - 1) as f64;
                (0..n)
                    .map(|i| {
                        let t = 2.0 * PI * i as f64 / n as f64;
                        q + (a * t.cos() + b * t.sin()) * r
                    })
                    .collect()
            })
            .collect();
        for k in 0..m - 1 {
            let mid = (pts[k] + pts[k + 1]) * 0.5;
            for i in 0..n {
                let j = (i + 1) % n;
                let (a, b, c, d) = (rings[k][i], rings[k][j], rings[k + 1][j], rings[k + 1][i]);
                let out = (a + c) * 0.5 - mid;
                let col = match &colors {
                    Paint::Solid(c) => *c,
                    Paint::By(f) => f(k, out),
                };
                self.quad(a, b, c, d, col, out);
            }
        }
    }

    /// Faceted ellipsoid colored by facing (`tones`: below, side, top), with optional speckles.
    pub fn blob(
        &mut self,
        c: Vec3,
        radii: Vec3,
        tones: [Rgb; 3],
        rng: &mut Rng,
        speckle: Option<(Rgb, f64)>,
    ) {
        let (lat, lon) = (5usize, 8usize);
        let mut v = vec![[Vec3::ZERO; 8]; lat + 1];
        for (i, row) in v.iter_mut().enumerate() {
            let th = i as f64 / lat as f64 * PI;
            for (j, cell) in row.iter_mut().enumerate() {
                let ph = j as f64 / lon as f64 * 2.0 * PI;
                let k = if i == 0 || i == lat {
                    1.0
                } else {
                    rng.range(0.85, 1.12)
                };
                *cell = c + Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin())
                    .mul_elem(radii)
                    * k;
            }
        }
        for i in 0..lat {
            for j in 0..lon {
                let jj = (j + 1) % lon;
                let (a, b, cc, d) = (v[i][j], v[i][jj], v[i + 1][jj], v[i + 1][j]);
                let out = (a + cc) * 0.5 - c;
                let ny = out.y / (out.length() + 1e-12);
                let mut t = if ny > 0.45 {
                    tones[2]
                } else if ny > -0.25 {
                    tones[1]
                } else {
                    tones[0]
                };
                if let Some((col, p)) = speckle {
                    if rng.next_f64() < p {
                        t = col;
                    }
                }
                if i == 0 {
                    self.tri(a, cc, d, t, out);
                } else if i == lat - 1 {
                    self.tri(a, b, cc, t, out);
                } else {
                    self.quad(a, b, cc, d, t, out);
                }
            }
        }
    }

    pub fn len(&self) -> usize {
        self.c.len()
    }
    pub fn is_empty(&self) -> bool {
        self.c.is_empty()
    }

    pub fn mesh(self, name: &str) -> Mesh {
        let f = (0..self.c.len() as u32)
            .map(|i| [3 * i, 3 * i + 1, 3 * i + 2])
            .collect();
        let mut m = Mesh::with_colors(self.p, f, self.c);
        m.name = name.to_string();
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_is_outward() {
        let mut k = Kit::new();
        k.box_(
            Vec3::ZERO,
            Vec3::X,
            Vec3::Z,
            (-1.0, 1.0),
            (-1.0, 1.0),
            (0.0, 2.0),
            [1.0; 3],
            [0.5; 3],
        );
        let m = k.mesh("b");
        assert_eq!(m.f.len(), 12);
        assert!((m.volume() - 8.0).abs() < 1e-9);
    }

    #[test]
    fn blob_is_deterministic() {
        let mk = || {
            let mut k = Kit::new();
            k.blob(
                Vec3::Y,
                Vec3::new(1.0, 0.5, 1.0),
                [[0.1; 3], [0.5; 3], [0.9; 3]],
                &mut Rng::new(3),
                None,
            );
            k.mesh("x").v
        };
        assert_eq!(mk(), mk());
    }
}
