//! Procedural scenery: islands, vegetation, rocks, villages (port of `scenery.py`).
//!
//! Low-poly cushions of foliage, layered stone cliffs, flat painted ground, warm sun.
//! Units are meters, Y up.

use std::f64::consts::PI;
use std::sync::OnceLock;

use geomeshy_core::noise::fbm;
use geomeshy_core::{hx, mix, Rgb, Rng, Vec3};
use geomeshy_mesh::prims::{self as p, icosphere_raw};
use geomeshy_mesh::{Axis, Mesh};

fn ico() -> &'static (Vec<Vec3>, Vec<[u32; 3]>) {
    static ICO: OnceLock<(Vec<Vec3>, Vec<[u32; 3]>)> = OnceLock::new();
    ICO.get_or_init(|| icosphere_raw(1))
}

/// Faceted cushion (foliage, rock, cloud). Colors by facing: dark below, light on top.
pub fn blob(
    c: Vec3,
    r: Vec3,
    palette: [Rgb; 3],
    rng: &mut Rng,
    speckle: Option<(Rgb, f64)>,
    jitter: f64,
) -> Mesh {
    let (v, f) = ico();
    let v: Vec<Vec3> = v
        .iter()
        .map(|q| (*q * (1.0 + rng.range(-jitter, jitter))).mul_elem(r) + c)
        .collect();
    let mut m = Mesh::new(v, f.clone(), palette[1]);
    let ny: Vec<f64> = m.face_normals().iter().map(|n| n.y).collect();
    for (i, &y) in ny.iter().enumerate() {
        m.c[i] = if y > 0.45 {
            palette[2]
        } else if y > -0.2 {
            palette[1]
        } else {
            palette[0]
        };
    }
    if let Some((col, prob)) = speckle {
        for (i, &y) in ny.iter().enumerate() {
            if rng.next_f64() < prob && y > 0.0 {
                m.c[i] = col;
            }
        }
    }
    m
}

/// Cubic Bezier through 4 control points, `n` segments (n + 1 points).
pub fn bezier(c: &[Vec3; 4], n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let u = 1.0 - t;
            c[0] * (u * u * u)
                + c[1] * (3.0 * u * u * t)
                + c[2] * (3.0 * u * t * t)
                + c[3] * (t * t * t)
        })
        .collect()
}

fn linspace(a: f64, b: f64, n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| {
            if n == 1 {
                a
            } else {
                a + (b - a) * i as f64 / (n - 1) as f64
            }
        })
        .collect()
}

/// Raised scute boundaries following the turtle's ellipsoidal shell surface.
pub fn shell_scutes() -> Mesh {
    let (base, rx, ry, rz) = (0.428, 0.695, 0.645, 0.843);
    let center_z = -0.105;
    let mut seeds: Vec<(f64, f64)> = vec![(0.0, -0.40), (0.012, 0.0), (-0.015, 0.40)];
    for s in [-1.0, 1.0] {
        seeds.extend([
            (s * 0.43, -0.65),
            (s * 0.60, -0.20),
            (s * 0.56, 0.30),
            (s * 0.34, 0.75),
        ]);
    }
    seeds.extend([(0.0, -0.91), (0.0, 0.94)]);

    let surface = |x: f64, z: f64, lift: f64| {
        let r = x.hypot(z).min(1.0);
        let t = r * PI * 0.5;
        let scale = if r > 1e-12 { t.sin() / r } else { PI * 0.5 };
        Vec3::new(
            (rx + lift) * x * scale,
            base + (ry + lift) * t.cos(),
            center_z + (rz + lift) * z * scale,
        )
    };

    let mut plates = Vec::new();
    for (index, &seed) in seeds.iter().enumerate() {
        let mut polygon: Vec<(f64, f64)> = (0..96)
            .map(|i| {
                let a = i as f64 * 2.0 * PI / 96.0;
                (a.cos(), a.sin())
            })
            .collect();
        for &other in &seeds {
            let normal = (other.0 - seed.0, other.1 - seed.1);
            if normal.0.hypot(normal.1) < 1e-8 {
                continue;
            }
            let mid = ((other.0 + seed.0) * 0.5, (other.1 + seed.1) * 0.5);
            let mut clipped = Vec::new();
            for i in 0..polygon.len() {
                let a = polygon[i];
                let b = polygon[(i + 1) % polygon.len()];
                let av = (a.0 - mid.0) * normal.0 + (a.1 - mid.1) * normal.1;
                let bv = (b.0 - mid.0) * normal.0 + (b.1 - mid.1) * normal.1;
                if av <= 0.0 {
                    clipped.push(a);
                }
                if (av < 0.0) != (bv < 0.0) {
                    let t = av / (av - bv);
                    clipped.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
                }
            }
            polygon = clipped;
        }
        if polygon.len() < 3 {
            continue;
        }
        let mut contour = Vec::new();
        for i in 0..polygon.len() {
            let a = polygon[i];
            let b = polygon[(i + 1) % polygon.len()];
            let n = (((b.0 - a.0).hypot(b.1 - a.1) / 0.078).ceil() as usize).max(1);
            for step in 0..n {
                let t = step as f64 / n as f64;
                contour.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            }
        }
        let center = polygon
            .iter()
            .fold((0.0, 0.0), |sum, p| (sum.0 + p.0, sum.1 + p.1));
        let center = (
            center.0 / polygon.len() as f64,
            center.1 / polygon.len() as f64,
        );
        let mut vertices = vec![surface(center.0, center.1, 0.027)];
        let mut faces = Vec::new();
        let n = contour.len();
        for (j, (factor, lift)) in [
            (0.37, 0.026),
            (0.72, 0.023),
            (0.90, 0.019),
            (0.962, 0.009),
            (0.976, 0.001),
        ]
        .into_iter()
        .enumerate()
        {
            for i in 0..n {
                let p = contour[i];
                let x = center.0 + (p.0 - center.0) * factor;
                let z = center.1 + (p.1 - center.1) * factor;
                vertices.push(surface(x, z, lift));
                let k = 1 + j * n + i;
                let l = 1 + j * n + (i + 1) % n;
                if j == 0 {
                    faces.push([0, l as u32, k as u32]);
                } else {
                    faces.push([(k - n) as u32, l as u32, k as u32]);
                    faces.push([(k - n) as u32, (l - n) as u32, l as u32]);
                }
            }
        }
        let shade = 0.97 + 0.045 * (index as f64).cos();
        let tone = hx(0x734023).map(|c| c * shade);
        plates.push(Mesh::new(vertices, faces, tone));
    }
    Mesh::join(&plates)
}

/// Bonsai-like tree: S-curved trunk, roots, 3-4 branches, foliage cushions.
pub fn tree(seed: u64, cherry: bool) -> Mesh {
    let mut r = Rng::new(seed);
    let bark = if cherry { hx(0x6e4a3a) } else { hx(0x7a5232) };
    let leaf = if cherry {
        [hx(0xb0607e), hx(0xcf8aa2), hx(0xe8b9c6)]
    } else {
        [hx(0x2b4220), hx(0x41592a), hx(0x5f7a35)]
    };
    let spk = if cherry {
        Some((hx(0xffffff), 0.12))
    } else {
        None
    };
    let h = r.range(2.4, 3.2);
    let s = if r.next_f64() < 0.5 { -1.0 } else { 1.0 };
    let ctrl = [
        Vec3::ZERO,
        Vec3::new(s * r.range(0.3, 0.6), h * 0.35, r.range(-0.3, 0.3)),
        Vec3::new(-s * r.range(0.3, 0.7), h * 0.7, r.range(-0.3, 0.3)),
        Vec3::new(r.range(-0.3, 0.3), h, r.range(-0.3, 0.3)),
    ];
    let spine = bezier(&ctrl, 8);
    let mut parts = vec![p::tube(&spine, &linspace(0.32, 0.13, spine.len()), 7, bark)];
    for k in 0..3 {
        let a = k as f64 / 3.0 * 2.0 * PI + r.next_f64();
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        parts.push(p::tube(
            &[
                Vec3::new(0.0, 0.35, 0.0),
                d * 0.45 + Vec3::new(0.0, 0.1, 0.0),
                d * 0.75 - Vec3::new(0.0, 0.05, 0.0),
            ],
            &[0.14, 0.09, 0.05],
            5,
            bark,
        ));
    }
    let cushion = |parts: &mut Vec<Mesh>, r: &mut Rng, c: Vec3, rx: f64| {
        for _ in 0..6 {
            let (a, d) = (r.next_f64() * 2.0 * PI, r.range(0.2, 0.6) * rx);
            let sz = r.range(0.45, 0.7) * rx;
            let off = Vec3::new(a.cos() * d, r.range(-0.1, 0.2), a.sin() * d);
            parts.push(blob(
                c + off,
                Vec3::new(sz, sz * 0.5, sz),
                leaf,
                r,
                spk,
                0.18,
            ));
        }
    };
    cushion(
        &mut parts,
        &mut r,
        *spine.last().unwrap() + Vec3::new(0.0, 0.3, 0.0),
        1.6,
    );
    let nb = 3 + (r.next_f64() * 2.0) as usize;
    let fine = bezier(&ctrl, 100);
    for g in 0..nb {
        let t = r.range(0.5, 0.85);
        let base = fine[(t * 100.0) as usize];
        let a = g as f64 / nb as f64 * 2.0 * PI + r.next_f64() * 0.8;
        let tip = base
            + Vec3::new(
                a.cos() * r.range(1.2, 1.8),
                r.range(0.2, 0.6),
                a.sin() * r.range(1.2, 1.8),
            );
        parts.push(p::tube(
            &[base, (base + tip) * 0.5 + Vec3::new(0.0, 0.25, 0.0), tip],
            &[0.11, 0.08, 0.05],
            5,
            bark,
        ));
        let rx = r.range(0.9, 1.25);
        cushion(&mut parts, &mut r, tip + Vec3::new(0.0, 0.15, 0.0), rx);
    }
    Mesh::join(&parts)
}

/// Tall conifer: stacked cones, slightly leaning.
pub fn pine(seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let h = r.range(4.0, 6.0);
    let mut parts = vec![p::cylinder(0.16, h * 0.4, 6, hx(0x5a3a22))];
    let greens = [hx(0x1f3a2a), hx(0x2c4d34), hx(0x3d6340)];
    for i in 0..4 {
        let y = h * (0.22 + 0.19 * i as f64);
        let w = (1.5 - 0.3 * i as f64) * r.range(0.9, 1.1);
        let rot = r.range(0.0, 60.0);
        parts.push(
            p::cone(w, h * 0.32, 7, greens[i % 3])
                .rotate(Axis::Y, rot)
                .move_by(0.0, y, 0.0),
        );
    }
    let lean = r.range(-4.0, 4.0);
    Mesh::join(&parts).rotate(Axis::Z, lean)
}

pub fn bamboo(seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let mut parts = Vec::new();
    for _ in 0..9 {
        let base = Vec3::new(r.range(-1.0, 1.0), 0.0, r.range(-1.0, 1.0));
        let h = r.range(4.0, 6.5);
        let inc = Vec3::new(r.range(-0.12, 0.12), 1.0, r.range(-0.12, 0.12)).normalize() * h;
        let n = (h / 0.5) as usize;
        for k in 0..n {
            let (a, b) = (
                base + inc * (k as f64 / n as f64),
                base + inc * ((k + 1) as f64 / n as f64),
            );
            let col = if k % 2 == 1 {
                hx(0x93b23c)
            } else {
                hx(0x6f8a2a)
            };
            parts.push(p::tube(
                &[a, b],
                &[0.07 - 0.02 * k as f64 / n as f64],
                6,
                col,
            ));
        }
        for _ in 0..10 {
            let pt = base + inc * r.range(0.45, 1.0);
            let a = r.next_f64() * 2.0 * PI;
            let d = Vec3::new(a.cos(), r.range(-0.5, 0.1), a.sin());
            let side = d.cross(Vec3::Y);
            let side = side / (side.length() + 1e-9) * 0.08;
            let col = if r.next_f64() < 0.5 {
                hx(0x7aa830)
            } else {
                hx(0xa8c94a)
            };
            let tip = pt + d * r.range(0.5, 0.8);
            parts.push(Mesh::new(
                vec![pt + side, pt - side, tip],
                vec![[0, 1, 2], [0, 2, 1]],
                col,
            ));
        }
    }
    Mesh::join(&parts)
}

pub fn rocks(seed: u64, standing: bool) -> Mesh {
    let mut r = Rng::new(seed);
    let tones = [hx(0x5f5d52), hx(0x75735f), hx(0x939080)];
    let mut parts = Vec::new();
    if standing {
        parts.push(blob(
            Vec3::new(0.0, 0.9, 0.0),
            Vec3::new(0.38, 0.95, 0.28),
            tones,
            &mut r,
            None,
            0.12,
        ));
    }
    let n = if standing {
        1
    } else {
        2 + (r.next_f64() * 2.0) as usize
    };
    for _ in 0..n {
        let s = r.range(0.35, 0.8);
        let c = Vec3::new(r.range(-0.6, 0.6), s * 0.35, r.range(-0.6, 0.6));
        parts.push(blob(
            c,
            Vec3::new(s, s * 0.7, s * 0.85),
            tones,
            &mut r,
            None,
            0.18,
        ));
    }
    Mesh::join(&parts)
}

pub fn cloud(seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let pal = [hx(0xd9dfe6), hx(0xeef2f6), hx(0xffffff)];
    let parts: Vec<Mesh> = (0..7)
        .map(|_| {
            let c = Vec3::new(r.range(-3.0, 3.0), r.range(-0.3, 0.5), r.range(-1.2, 1.2));
            let s = r.range(1.2, 2.2);
            blob(c, Vec3::new(s, s * 0.6, s), pal, &mut r, None, 0.1)
        })
        .collect();
    Mesh::join(&parts)
}

/// Hip roof with upturned eaves (a 4-sided lathe stretched to w x d).
pub fn roof(w: f64, d: f64, h: f64, color: Rgb, segs: usize, curve: f64) -> Mesh {
    let prof = [
        (1.0, curve * 0.35),
        (0.97, 0.0),
        (0.8, 0.18),
        (0.5, 0.55),
        (0.22, 0.85),
        (0.0, 1.0),
    ];
    p::lathe(&prof, segs, color, true)
        .rotate(Axis::Y, 45.0)
        .scale(w * 0.72, h, d * 0.72)
}

/// Village house: stone plinth, red pillars, plaster walls, grey or green tiled roof.
pub fn house(seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let (w, d) = (r.range(2.6, 3.6), r.range(2.2, 2.8));
    let hw = r.range(1.4, 1.8);
    let tile = *r.pick(&[hx(0x5a5f63), hx(0x4b5052), hx(0x3f6b45)]);
    let mut parts = vec![
        p::box_(w + 0.5, 0.3, d + 0.5, hx(0x8d8a80)).move_by(0.0, 0.15, 0.0),
        p::box_(w, hw, d, hx(0xe3dcc8)).move_by(0.0, 0.3 + hw / 2.0, 0.0),
        p::box_(0.7, 1.1, 0.06, hx(0x5a2a1e)).move_by(0.0, 0.85, d / 2.0 + 0.01),
    ];
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            parts.push(p::cylinder(0.09, hw, 8, hx(0x9b2a20)).move_by(
                sx * w / 2.0,
                0.3,
                sz * d / 2.0,
            ));
        }
        parts.push(p::box_(0.6, 0.5, 0.05, hx(0x6e3b2a)).move_by(
            sx * w * 0.28,
            0.3 + hw * 0.6,
            d / 2.0 + 0.01,
        ));
    }
    let rh = r.range(1.1, 1.5);
    parts.push(roof(w + 1.1, d + 1.1, rh, tile, 4, 0.25).move_by(0.0, 0.3 + hw - 0.05, 0.0));
    Mesh::join(&parts)
}

pub fn tower(seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let h = r.range(4.5, 6.0);
    let body = p::lathe(
        &[(1.0, 0.0), (0.92, h * 0.5), (0.85, h)],
        10,
        hx(0x8f9089),
        true,
    );
    Mesh::join(&[
        body,
        p::cylinder(1.05, 0.25, 10, hx(0x6e7268)).move_by(0.0, h, 0.0),
        roof(2.8, 2.8, 1.6, hx(0x3f6b45), 8, 0.3).move_by(0.0, h + 0.2, 0.0),
    ])
}

pub fn pagoda(tiers: usize, base: f64, taper: f64, story: f64) -> Mesh {
    let mut parts =
        vec![p::box_(base * 1.35, 0.5, base * 1.35, hx(0x9e9b92)).move_by(0.0, 0.25, 0.0)];
    let (mut y, mut w) = (0.5, base);
    for _ in 0..tiers {
        let core = w * 0.7;
        parts.push(p::box_(core, story * 0.75, core, hx(0xe3dcc8)).move_by(
            0.0,
            y + story * 0.375,
            0.0,
        ));
        for sx in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                parts.push(p::cylinder(0.1, story * 0.75, 8, hx(0x9b2a20)).move_by(
                    sx * core / 2.0,
                    y,
                    sz * core / 2.0,
                ));
            }
        }
        parts.push(
            roof(w * 1.15, w * 1.15, 0.75, hx(0x3f6b45), 4, 0.25).move_by(
                0.0,
                y + story * 0.76,
                0.0,
            ),
        );
        y += story * 0.95;
        w *= taper;
    }
    let spire = [
        (0.1, 0.0),
        (0.2, 0.3),
        (0.05, 0.45),
        (0.15, 0.6),
        (0.04, 0.8),
        (0.0, 1.4),
    ];
    parts.push(p::lathe(&spire, 10, hx(0xd8a63c), true).move_by(0.0, y + 0.1, 0.0));
    Mesh::join(&parts)
}

// ------------------------------------------------------------------- island
/// A seeded island: border, height, ground colors, paths, ponds, cliffs.
/// Sea level is y = 0.
#[derive(Clone, Debug)]
pub struct Island {
    pub seed: i64,
    pub radius: f64,
    pub rings: usize,
    pub slices: usize,
    pub rng: Rng,
    pub paths: Vec<Vec<(f64, f64)>>,
    /// (center x/z, radius)
    pub ponds: Vec<((f64, f64), f64)>,
    /// Building pads: (center x/z, radius)
    pub flat: Vec<((f64, f64), f64)>,
}

impl Island {
    pub fn new(seed: i64, radius: f64, rings: usize, slices: usize) -> Island {
        Island {
            seed,
            radius,
            rings,
            slices,
            rng: Rng::new(seed as u64),
            paths: vec![],
            ponds: vec![],
            flat: vec![],
        }
    }

    pub fn border(&self, a: f64) -> f64 {
        let s = self.seed as f64;
        self.radius
            * (0.9
                + 0.22 * (fbm(a.cos() * 1.6 + 7.0 + s, a.sin() * 1.6 + 7.0, 0, 5) - 0.45)
                + 0.09 * (fbm(a.cos() * 5.0 + 31.0, a.sin() * 5.0 + 31.0 + s, 0, 5) - 0.5))
    }

    pub fn inside(&self, x: f64, z: f64, margin: f64) -> bool {
        x.hypot(z) < self.border(z.atan2(x)) - margin
    }

    pub fn height(&self, x: f64, z: f64) -> f64 {
        let rr = x.hypot(z) / self.border(z.atan2(x)).max(1e-6);
        let mut h = 0.6
            + 2.6
                * fbm(x * 0.025, z * 0.025, self.seed + 5, 4)
                * (1.0 - rr.clamp(0.0, 1.0).powi(4));
        let pads = self
            .flat
            .iter()
            .copied()
            .chain(self.ponds.iter().map(|&(c, r)| (c, r * 1.4)));
        for (c, rad) in pads {
            let d = (x - c.0).hypot(z - c.1);
            let t = ((d - rad) / 4.0).clamp(0.0, 1.0);
            let target = 0.6 + 2.6 * fbm(c.0 * 0.025, c.1 * 0.025, self.seed + 5, 4) * 0.9;
            h = h * t + target * (1.0 - t);
        }
        for &(c, rad) in &self.ponds {
            let d = (x - c.0).hypot(z - c.1);
            h -= 0.6 * (1.0 - d / rad).clamp(0.0, 1.0).sqrt();
        }
        h
    }

    pub fn path_dist(&self, x: f64, z: f64) -> f64 {
        let mut d = f64::INFINITY;
        for pl in &self.paths {
            for w in pl.windows(2) {
                let (a, b) = (w[0], w[1]);
                let ab = (b.0 - a.0, b.1 - a.1);
                let l2 = ab.0 * ab.0 + ab.1 * ab.1;
                let t = if l2 > 0.0 {
                    (((x - a.0) * ab.0 + (z - a.1) * ab.1) / l2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                d = d.min((x - a.0 - t * ab.0).hypot(z - a.1 - t * ab.1));
            }
        }
        d
    }

    /// Smooth path through control points (x, z): Catmull-Rom.
    pub fn add_path(&mut self, pts: &[(f64, f64)], n: usize) {
        let mut p = vec![pts[0]];
        p.extend_from_slice(pts);
        p.push(*pts.last().unwrap());
        let mut out = Vec::new();
        for i in 1..p.len() - 2 {
            for s in 0..n {
                let t = s as f64 / n as f64;
                let (t2, t3) = (t * t, t * t * t);
                let f = |k: fn(&(f64, f64)) -> f64| {
                    let (p0, p1, p2, p3) = (k(&p[i - 1]), k(&p[i]), k(&p[i + 1]), k(&p[i + 2]));
                    0.5 * (2.0 * p1
                        + (-p0 + p2) * t
                        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
                };
                out.push((f(|q| q.0), f(|q| q.1)));
            }
        }
        out.push(p[p.len() - 2]);
        self.paths.push(out);
    }

    pub fn occupied(&self, x: f64, z: f64, clearance: f64) -> bool {
        if self.path_dist(x, z) < clearance + 1.2 {
            return true;
        }
        self.ponds
            .iter()
            .chain(&self.flat)
            .any(|&(c, r)| (x - c.0).hypot(z - c.1) < r + clearance)
    }

    pub fn ground(&self) -> Mesh {
        let s = self.slices;
        let mut v = Vec::with_capacity((self.rings + 1) * s);
        let rb: Vec<f64> = (0..s)
            .map(|j| self.border(2.0 * PI * j as f64 / s as f64))
            .collect();
        for i in 0..=self.rings {
            let t = (i as f64 / self.rings as f64).powf(0.85);
            for j in 0..s {
                let a = 2.0 * PI * j as f64 / s as f64;
                let (x, z) = (t * a.cos() * rb[j], t * a.sin() * rb[j]);
                v.push(Vec3::new(x, self.height(x, z), z));
            }
        }
        let mut f = Vec::new();
        for i in 0..self.rings {
            for j in 0..s {
                let (a, b) = ((i * s + j) as u32, (i * s + (j + 1) % s) as u32);
                let (c, d) = (b + s as u32, a + s as u32);
                if i > 0 {
                    f.push([a, c, b]);
                    f.push([a, d, c]);
                } else {
                    f.push([a, c, d]);
                }
            }
        }
        let mut m = Mesh::new(v, f, [0.8; 3]).outward();
        for i in 0..m.f.len() {
            let cen = m.centroid(i);
            m.c[i] = self.ground_color(cen.x, cen.z, cen.y);
        }
        m.named("ground").shade_smooth()
    }

    pub fn ground_color(&self, x: f64, z: f64, _y: f64) -> Rgb {
        let s = self.seed;
        let greens = [hx(0x55782a), hx(0x6b8c32), hx(0x86a33e), hx(0xa3b452)];
        let n = fbm(x * 0.12, z * 0.12, s + 9, 5);
        let k = ((n - 0.25) / 0.5).clamp(0.0, 0.999) * 3.0;
        let i = k as usize;
        let mut c = mix(greens[i], greens[(i + 1).min(3)], (k - i as f64).powi(2));
        c = mix(
            c,
            hx(0xb2a85a),
            (fbm(x * 0.05 + 40.0, z * 0.05, s + 11, 5) - 0.55) * 2.0,
        );
        if fbm(x * 1.7, z * 1.7, s + 13, 5) > 0.8 {
            c = mix(c, hx(0xf0e6c8), 0.3); // flowers
        }
        // paths: packed earth with stones
        let pd = self.path_dist(x, z);
        let dirt = if fbm(x * 2.2, z * 2.2, s + 17, 5) > 0.5 {
            hx(0xb9ab8a)
        } else {
            hx(0x9c8a66)
        };
        if pd < 1.1 {
            c = dirt;
        } else if pd < 1.6 {
            c = mix(c, hx(0xb5a271), 0.6);
        }
        for &(pc, pr) in &self.ponds {
            let d = (x - pc.0).hypot(z - pc.1);
            if d > pr && d < pr + 1.0 {
                c = hx(0xd8cba0);
            }
        }
        if x.hypot(z) / self.border(z.atan2(x)) > 0.965 {
            c = hx(0xd9c99a); // beach near the edge
        }
        c
    }

    pub fn cliffs(&self) -> Mesh {
        let s = self.slices;
        let top: Vec<Vec3> = (0..=s)
            .map(|j| {
                let a = 2.0 * PI * j as f64 / s as f64;
                let rb = self.border(a);
                let (x, z) = (a.cos() * rb, a.sin() * rb);
                Vec3::new(x, self.height(x, z), z)
            })
            .collect();
        let mut parts = Vec::with_capacity(s * 3);
        let mut rng = Rng::new((self.seed + 3) as u64);
        for j in 0..s {
            let (a, b) = (top[j], top[j + 1]);
            let ha = 3.0 + rng.next_f64() * 1.5;
            let _hb = 3.0 + rng.next_f64() * 1.5;
            let out = Vec3::new(a.x + b.x, 0.0, a.z + b.z) * 0.04;
            let mid = if j % 2 == 1 {
                hx(0x9a9d90)
            } else {
                hx(0x8c8f84)
            };
            for (y0, y1, col) in [
                (0.0, 0.8, hx(0x5f7d2c)),
                (0.8, 0.45 * ha, mid),
                (0.45 * ha, ha + 0.6, hx(0x6e7268)),
            ] {
                let (o0, o1) = (out * (y0 / 4.0), out * (y1 / 4.0));
                let q = vec![
                    a - Vec3::Y * y0 + o0,
                    b - Vec3::Y * y0 + o0,
                    b - Vec3::Y * y1 + o1,
                    a - Vec3::Y * y1 + o1,
                ];
                parts.push(Mesh::new(q, vec![[0, 1, 2], [0, 2, 3]], col));
            }
        }
        let mut m = Mesh::join(&parts);
        // make sure faces look outward
        let normals = m.face_normals();
        for i in 0..m.f.len() {
            let cen = m.centroid(i);
            if normals[i].x * cen.x + normals[i].z * cen.z < 0.0 {
                m.f[i].reverse();
            }
        }
        m
    }

    /// Sea disc and pond surfaces. Shallow water near the coast is lighter.
    pub fn water(&self) -> Mesh {
        let na = 240;
        // Keep the sea as a framing shelf around the island. The Python source
        // extended this to 8x the island radius, which made every auto-framed
        // preview render the island as a tiny dot and broke the size check.
        let rings = [0.0, 0.85, 0.97, 1.02, 1.12, 1.22, 1.3];
        let mut v = Vec::with_capacity(rings.len() * na);
        for r in rings {
            for j in 0..na {
                let a = 2.0 * PI * j as f64 / na as f64;
                v.push(Vec3::new(
                    r * a.cos() * self.radius,
                    -0.9,
                    r * a.sin() * self.radius,
                ));
            }
        }
        let s = na as u32;
        let mut f = Vec::new();
        for i in 0..(rings.len() - 1) as u32 {
            for j in 0..s {
                let (a, b) = (i * s + j, i * s + (j + 1) % s);
                f.push([a, b + s, b]);
                f.push([a, a + s, b + s]);
            }
        }
        let mut m = Mesh::new(v, f, [0.8; 3]);
        for i in 0..m.f.len() {
            let cen = m.centroid(i);
            let d = cen.x.hypot(cen.z) / self.border(cen.z.atan2(cen.x));
            let c = mix(
                hx(0x3fa6b5),
                hx(0x1f5e78),
                ((d - 1.0) / 0.6).clamp(0.0, 1.0),
            );
            m.c[i] = mix(c, hx(0x2f6f8a), ((d - 2.0) / 3.0).clamp(0.0, 1.0));
        }
        let mut parts = vec![m.named("sea").shade_smooth()];
        for &(c, r) in &self.ponds {
            let disc = p::lathe(&[(r * 1.02, 0.0), (0.0, 0.0)], 28, hx(0x7cc6d6), false);
            parts.push(disc.move_by(c.0, self.pond_level(c, r), c.1));
        }
        let mut w = Mesh::join(&parts);
        let normals = w.face_normals();
        for i in 0..w.f.len() {
            if normals[i].y < 0.0 {
                w.f[i].reverse();
            }
        }
        w
    }

    fn pond_level(&self, c: (f64, f64), r: f64) -> f64 {
        self.height(c.0 + r * 1.05, c.1) - 0.12
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generators_are_deterministic_and_nonempty() {
        for (a, b) in [
            (tree(3, false), tree(3, false)),
            (tree(4, true), tree(4, true)),
            (pine(1), pine(1)),
            (rocks(2, true), rocks(2, true)),
            (house(5), house(5)),
        ] {
            assert!(!a.is_empty());
            assert_eq!(a.v, b.v);
            assert_eq!(a.c, b.c);
        }
        assert!(!bamboo(1).is_empty() && !cloud(1).is_empty() && !tower(1).is_empty());
        assert!(pagoda(5, 4.2, 0.82, 1.55).bounds().1.y > 6.0);
    }

    #[test]
    fn island_layers() {
        let mut isl = Island::new(1, 30.0, 30, 90);
        isl.add_path(&[(0.0, 0.0), (10.0, 5.0), (15.0, -5.0)], 10);
        isl.ponds.push(((-8.0, 4.0), 3.0));
        isl.flat.push(((5.0, -10.0), 4.0));
        assert!(isl.path_dist(10.0, 5.0) < 1e-9);
        assert!(isl.occupied(0.0, 0.0, 0.5));
        let g = isl.ground();
        assert_eq!(g.f.len(), 90 + 29 * 90 * 2);
        assert!(g.smooth.contains("ground"));
        assert_eq!(isl.cliffs().f.len(), 90 * 3 * 2);
        let w = isl.water();
        assert!(w.face_normals().iter().all(|n| n.y >= 0.0));
    }

    #[test]
    fn island_height_matches_python() {
        // python: Island(seed=1, radius=60).height(10, -5) and border(0.7)
        let isl = Island::new(1, 60.0, 170, 560);
        assert!(
            (isl.border(0.7) - 52.22162935120844).abs() < 1e-9,
            "{}",
            isl.border(0.7)
        );
        assert!(
            (isl.height(10.0, -5.0) - 1.9786808355517724).abs() < 1e-9,
            "{}",
            isl.height(10.0, -5.0)
        );
    }
}
