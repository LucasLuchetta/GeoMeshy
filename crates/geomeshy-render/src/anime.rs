//! Soft anime shading: gradients instead of flat bands, soft shadows and thin colored lines.
//! Light is computed per pixel from welded normals, so curved parts never show triangles.

use crate::{basis, dilate, layer_mask, raster, scale_rgb};
use geomeshy_core::{Mat3, Rgb, Vec3};
use geomeshy_mesh::Mesh;
use std::collections::HashMap;

pub(crate) struct Scene<'a> {
    pub m: &'a Mesh,
    /// View to world.
    pub back: Mat3,
    /// World direction to the light.
    pub light: Vec3,
    /// World direction to the camera.
    pub eye: Vec3,
    /// Screen coordinates of the vertices and depth in meters.
    pub screen: (&'a [f64], &'a [f64], &'a [f64]),
    pub size: (usize, usize),
    /// Pixels per meter and the view position of the image center.
    pub scale: f64,
    pub center: Vec3,
    pub zbuf: &'a [f64],
    pub fid: &'a [i64],
    pub outline: bool,
    /// Line width in raster pixels.
    pub line: f64,
    pub ink: f64,
}

/// One normal per face corner: neighbors within 55 degrees blend, sharper edges stay.
fn corner_normals(m: &Mesh) -> Vec<[Vec3; 3]> {
    let mut ids: HashMap<[i64; 3], u32> = HashMap::new();
    let weld: Vec<u32> = m
        .v
        .iter()
        .map(|p| {
            let next = ids.len() as u32;
            *ids.entry([p.x, p.y, p.z].map(|x| (x * 2e5).round() as i64)).or_insert(next)
        })
        .collect();
    let raw: Vec<Vec3> = m
        .f
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| m.v[i as usize]);
            (b - a).cross(c - a)
        })
        .collect();
    let mut start = vec![0usize; ids.len() + 1];
    for i in m.f.iter().flatten() {
        start[weld[*i as usize] as usize + 1] += 1;
    }
    for i in 1..start.len() {
        start[i] += start[i - 1];
    }
    let (mut fill, mut around) = (start.clone(), vec![0u32; m.f.len() * 3]);
    for (f, t) in m.f.iter().enumerate() {
        for i in t {
            let w = weld[*i as usize] as usize;
            around[fill[w]] = f as u32;
            fill[w] += 1;
        }
    }
    let unit: Vec<Vec3> = raw.iter().map(|n| n.normalize()).collect();
    m.f.iter()
        .enumerate()
        .map(|(f, t)| {
            t.map(|i| {
                let w = weld[i as usize] as usize;
                let sum = around[start[w]..start[w + 1]]
                    .iter()
                    .filter(|&&g| unit[g as usize].dot(unit[f]) > 0.57)
                    .fold(Vec3::ZERO, |s, &g| s + raw[g as usize]);
                if sum.length() > 0.0 { sum.normalize() } else { unit[f] }
            })
        })
        .collect()
}

fn step(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

/// Shadow keeps the hue: the power saturates light colors and the offset cools dark ones.
fn dark(c: Rgb) -> Rgb {
    let tint = [0.80, 0.74, 0.82];
    [0, 1, 2].map(|k| c[k].max(0.0).powf(1.22) * tint[k] + [0.012, 0.008, 0.020][k])
}

/// Share of light that reaches each visible pixel, blurred at the shadow's edge.
fn shadows(s: &Scene, world: &[Vec3], normal: &[Vec3]) -> Vec<f64> {
    let rl = basis(s.light);
    let v: Vec<Vec3> = s.m.v.iter().map(|p| rl.mul_vec(*p)).collect();
    let (lo, hi) = v.iter().fold((v[0], v[0]), |(a, b), p| (a.min(*p), b.max(*p)));
    const MAP: usize = 4096;
    let k = (MAP - 9) as f64 / (hi.x - lo.x).max(hi.y - lo.y).max(1e-9);
    let x: Vec<f64> = v.iter().map(|p| (p.x - lo.x) * k + 4.0).collect();
    let y: Vec<f64> = v.iter().map(|p| (hi.y - p.y) * k + 4.0).collect();
    let z: Vec<f64> = v.iter().map(|p| p.z).collect();
    let (map, _) = raster(&x, &y, &z, &s.m.f, MAP, MAP, None);
    // Blur of about half a percent of the model.
    let reach = ((hi - lo).length() * 0.0022 * k).clamp(1.0, 14.0);
    let ring: Vec<(f64, f64)> = (0..16)
        .map(|i| {
            let (a, r) = (i as f64 * 2.399963, ((i as f64 + 0.5) / 16.0).sqrt() * reach);
            (a.cos() * r, a.sin() * r)
        })
        .collect();
    let lift = (reach + 2.0) / k;
    world
        .iter()
        .zip(normal)
        .enumerate()
        .map(|(i, (p, n))| {
            if s.fid[i] < 0 {
                return 1.0;
            }
            // Moved off the surface, so curved parts do not shade themselves.
            let q = rl.mul_vec(*p + *n * lift);
            let (cx, cy) = ((q.x - lo.x) * k + 4.0, (hi.y - q.y) * k + 4.0);
            let open = ring
                .iter()
                .filter(|(dx, dy)| {
                    let at = |c: f64| (c.max(0.0) as usize).min(MAP - 1);
                    q.z >= map[at(cy + dy) * MAP + at(cx + dx)] - 0.4 * lift
                })
                .count();
            open as f64 / ring.len() as f64
        })
        .collect()
}

pub(crate) fn paint(s: &Scene, out: &mut [Rgb]) {
    let (w, h) = s.size;
    if s.m.f.is_empty() {
        return;
    }
    let corners = corner_normals(s.m);
    let [metal, glow, painted] = [&s.m.metal, &s.m.glow, &s.m.painted].map(|x| layer_mask(s.m, x));
    let (sx, sy, _) = s.screen;
    let mut world = vec![Vec3::ZERO; w * h];
    let mut normal = vec![Vec3::ZERO; w * h];
    for i in (0..w * h).filter(|&i| s.fid[i] >= 0) {
        let (x, y) = ((i % w) as f64 + 0.5, (i / w) as f64 + 0.5);
        let view = Vec3::new(
            (x - w as f64 / 2.0) / s.scale + s.center.x,
            (h as f64 / 2.0 - y) / s.scale + s.center.y,
            s.zbuf[i],
        );
        world[i] = s.back.mul_vec(view);
        let f = s.fid[i] as usize;
        let [a, b, c] = s.m.f[f].map(|v| (sx[v as usize], sy[v as usize]));
        let area = (b.1 - c.1) * (a.0 - c.0) + (c.0 - b.0) * (a.1 - c.1);
        let (u, v) = if area.abs() > 1e-12 {
            (
                (((b.1 - c.1) * (x - c.0) + (c.0 - b.0) * (y - c.1)) / area).clamp(0.0, 1.0),
                (((c.1 - a.1) * (x - c.0) + (a.0 - c.0) * (y - c.1)) / area).clamp(0.0, 1.0),
            )
        } else {
            (1.0, 0.0)
        };
        let n = corners[f];
        normal[i] = (n[0] * u + n[1] * v + n[2] * (1.0 - u - v).max(0.0)).normalize();
    }
    let open = shadows(s, &world, &normal);
    let half = (s.light + s.eye).normalize();
    for i in (0..w * h).filter(|&i| s.fid[i] >= 0) {
        let f = s.fid[i] as usize;
        let c = s.m.c[f];
        if glow[f] || painted[f] {
            out[i] = c;
            continue;
        }
        let n = normal[i];
        let facing = n.dot(s.light);
        // Half gradient, half soft band: volume and a readable shadow shape.
        let band = 0.55 * step(-0.25, 0.85, facing) + 0.45 * step(0.12, 0.34, facing);
        let lit = band.min(0.25 + 0.75 * open[i]) * (0.72 + 0.28 * open[i]);
        let mut q = mix(dark(c), scale_rgb(c, 1.06), lit);
        let shine = n.dot(half).max(0.0);
        let rim = (1.0 - n.dot(s.eye).abs()).powi(3);
        if metal[f] {
            // Polished metal: a dark horizon and a warm glint.
            let up = 0.5 + 0.5 * n.y;
            q = mix(scale_rgb(c, 0.50), scale_rgb(c, 1.12), step(0.25, 0.75, up * 0.6 + lit * 0.4));
            q = mix(q, mix(c, [1.0, 0.97, 0.88], 0.72), step(0.90, 0.985, shine) * open[i]);
        } else {
            let gloss = (0.10 * shine.powi(14) + 0.10 * shine.powi(60)) * open[i];
            // Light colors have little room left: the shine must not burn skin to white.
            q = [0, 1, 2].map(|k| q[k] + gloss * (0.35 + 0.65 * c[k]) * (1.15 - q[k]).clamp(0.0, 1.0));
        }
        out[i] = [0, 1, 2].map(|k| q[k] + rim * 0.10 * (1.15 - q[k]).clamp(0.0, 1.0) * (0.25 + c[k]) * (0.4 + 0.6 * step(-0.4, 0.6, n.y)));
    }
    if s.outline && s.line > 0.0 {
        lines(s, &world, &normal, out);
    }
}

/// Outer line in dark ink, inner lines in the color of the part they cross.
fn lines(s: &Scene, world: &[Vec3], normal: &[Vec3], out: &mut [Rgb]) {
    let (w, h) = s.size;
    let gap = (3.0 / s.scale).max(0.0016);
    let (mut outer, mut inner) = (vec![false; w * h], vec![false; w * h]);
    for (dy, dx) in [(0usize, 1usize), (1, 0)] {
        for y in 0..h - dy {
            for x in 0..w - dx {
                let (a, b) = (y * w + x, (y + dy) * w + x + dx);
                match (s.fid[a] >= 0, s.fid[b] >= 0) {
                    (true, true) => {}
                    (false, false) => continue,
                    (seen, _) => {
                        outer[if seen { a } else { b }] = true;
                        continue;
                    }
                }
                // Distance of each point to the plane of the other: grazing surfaces are not steps.
                let d = world[b] - world[a];
                let far = d.dot(normal[a]).abs().min(d.dot(normal[b]).abs());
                if far > gap {
                    inner[if s.zbuf[a] > s.zbuf[b] { a } else { b }] = true;
                }
            }
        }
    }
    // Specks where two surfaces cross are noise; a line has neighbors along it.
    let seen = inner.clone();
    let reach = (s.line * 1.5).ceil().max(2.0) as usize;
    for i in (0..w * h).filter(|&i| seen[i]) {
        let (x, y) = (i % w, i / w);
        let count: usize = (y.saturating_sub(reach)..(y + reach + 1).min(h))
            .map(|q| (x.saturating_sub(reach)..(x + reach + 1).min(w)).filter(|p| seen[q * w + p]).count())
            .sum();
        inner[i] = count > 2 * reach;
    }
    let radius = |k: f64| (s.line * k).round() as i64;
    let outer = dilate(&outer, w, h, radius(0.5));
    let inner = dilate(&inner, w, h, radius(0.22));
    for i in 0..w * h {
        if !(outer[i] || inner[i]) {
            continue;
        }
        let c = if s.fid[i] >= 0 { s.m.c[s.fid[i] as usize] } else { [0.15, 0.08, 0.10] };
        let ink = [0, 1, 2].map(|k| c[k].max(0.0).powf(1.3) * 0.34 + [0.050, 0.025, 0.040][k]);
        let amount = s.ink * if outer[i] { 1.0 } else { 0.85 };
        out[i] = mix(out[i], ink, amount.min(1.0));
    }
}
