//! Fire in the air of a stage: licks that tear, holes, see-through edges. A mesh part only says
//! where each flame stands, how large it is and which way it leans; it is not drawn.
use crate::each;
use geomeshy_core::{Rgb, Vec3};
use geomeshy_mesh::Mesh;

/// One entry of `STAGE.fires`.
pub(crate) struct Fire {
    pub on: String,
    pub core: Rgb,
    pub color: Rgb,
    pub tip: Rgb,
    pub power: f64,
    pub light: f64,
    pub height: f64,
    pub width: f64,
    pub speed: f64,
    /// Width of one lick, as a share of what suits the flame.
    pub lick: f64,
    pub sparks: usize,
    pub seed: u64,
}

pub(crate) struct Flame<'a> {
    pub fire: &'a Fire,
    base: Vec3,
    up: Vec3,
    /// How far the middle stands beside the straight axis.
    mid: Vec3,
    pub h: f64,
    r: f64,
    lick: f64,
    seed: u64,
}

fn hash(x: i64, y: i64, z: i64, s: u64) -> f64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (z as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93) ^ s.wrapping_mul(0x1656_67B1_9E37_79F9);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((h ^ (h >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Smooth random field from 0 to 1.
fn noise(p: Vec3, s: u64) -> f64 {
    let (i, j, k) = (p.x.floor(), p.y.floor(), p.z.floor());
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v, w) = (ease(p.x - i), ease(p.y - j), ease(p.z - k));
    let at = |a: i64, b: i64, c: i64| hash((i as i64).wrapping_add(a), (j as i64).wrapping_add(b), (k as i64).wrapping_add(c), s);
    let row = |b, c| at(0, b, c) + (at(1, b, c) - at(0, b, c)) * u;
    let sheet = |c| row(0, c) + (row(1, c) - row(0, c)) * v;
    sheet(0) + (sheet(1) - sheet(0)) * w
}
fn tint(f: &Fire, heat: f64) -> Rgb {
    let mix = |a: Rgb, b: Rgb, t: f64| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
    if heat < 0.52 { mix(f.tip, f.color, smooth(0.10, 0.52, heat)) } else { mix(f.color, f.core, smooth(0.55, 1.0, heat)) }
}

/// Faces that only place a fire.
pub(crate) fn hidden(m: &Mesh, fires: &[Fire]) -> Vec<bool> {
    let mut out = vec![false; m.f.len()];
    for g in m.grp() {
        if fires.iter().any(|f| crate::layer_matches(&g.name, &f.on)) {
            out[g.start..g.end].iter_mut().for_each(|x| *x = true);
        }
    }
    out
}

/// Pieces of the named parts that touch make one flame.
pub(crate) fn flames<'a>(m: &Mesh, fires: &'a [Fire]) -> Vec<Flame<'a>> {
    let mut out = Vec::new();
    let mut names: Vec<String> = m.grp().into_iter().map(|g| g.name).collect();
    names.sort();
    names.dedup();
    // The first entry that names a part has it.
    for (layer, fire) in names.iter().filter_map(|n| Some((n, fires.iter().find(|f| crate::layer_matches(n, &f.on))?))) {
        let layer = layer.as_str();
        // Pieces by shared points, then by touching boxes.
        let mut parent = vec![u32::MAX; m.v.len()];
        fn root(p: &mut [u32], mut i: u32) -> u32 {
            loop {
                let up = p[i as usize];
                if up == u32::MAX {
                    p[i as usize] = i;
                    return i;
                }
                if up == i {
                    return i;
                }
                let over = p[up as usize];
                p[i as usize] = over;
                i = over;
            }
        }
        for g in m.grp().iter().filter(|g| g.name == layer) {
            for t in &m.f[g.start..g.end] {
                for k in 1..3 {
                    let (a, b) = (root(&mut parent, t[0]), root(&mut parent, t[k]));
                    parent[a.max(b) as usize] = a.min(b);
                }
            }
        }
        let mut pieces: std::collections::BTreeMap<u32, Vec<Vec3>> = Default::default();
        for i in (0..parent.len() as u32).filter(|&i| parent[i as usize] != u32::MAX).collect::<Vec<_>>() {
            let r = root(&mut parent, i);
            pieces.entry(r).or_default().push(m.v[i as usize]);
        }
        let bounds = |v: &[Vec3]| v.iter().fold((v[0], v[0]), |(a, b), p| (a.min(*p), b.max(*p)));
        let mut groups: Vec<(Vec3, Vec3, Vec<Vec3>, u32)> = Vec::new();
        for (mut first, v) in pieces {
            let (mut lo, mut hi) = bounds(&v);
            let mut all = v;
            // A piece can join groups that were apart.
            while let Some(k) = groups.iter().position(|g| lo.x <= g.1.x && g.0.x <= hi.x && lo.y <= g.1.y && g.0.y <= hi.y && lo.z <= g.1.z && g.0.z <= hi.z) {
                let g = groups.swap_remove(k);
                (lo, hi) = (lo.min(g.0), hi.max(g.1));
                all.extend(g.2);
                first = first.min(g.3);
            }
            groups.push((lo, hi, all, first));
        }
        let tallest = groups.iter().map(|g| g.1.y - g.0.y).fold(0.0, f64::max);
        // Neighbors differ, and each keeps its number while it moves or comes out of the floor.
        groups.sort_by_key(|g| g.3);
        for (n, (lo, hi, v, _)) in groups.into_iter().enumerate() {
            let tall = hi.y - lo.y;
            // Loose drops are left out: the fire makes its own sparks.
            if tall <= (0.2 * tallest).max(1e-6) || lo.y + tall * fire.height.max(1.0) <= 0.0 {
                continue;
            }
            let tall = tall.max(1e-4);
            let center = |a: f64, b: f64| {
                let band: Vec<Vec3> = v.iter().copied().filter(|p| (a..=b).contains(&((p.y - lo.y) / tall))).collect();
                let (lo, hi) = if band.is_empty() { (lo, hi) } else { bounds(&band) };
                (lo + hi) * 0.5
            };
            let r = (0.25 * (hi.x - lo.x + hi.z - lo.z)).max(0.01 * tall);
            let mut base = center(0.0, 0.12);
            base.y = lo.y;
            // A wide bed of fire stands straight.
            let bend = smooth(1.1, 0.6, r / tall);
            let axis = (center(0.85, 1.0) - base) * bend + Vec3::Y * (tall * (1.0 - bend));
            let up = axis.normalize();
            let beside = |p: Vec3| (p - base) - up * (p - base).dot(up);
            let h = axis.length() * fire.height;
            let r = r * fire.width;
            out.push(Flame { fire, base, up, mid: beside(center(0.4, 0.6)) * bend, h, r, lick: (0.62 * r).min(0.26 * h) * fire.lick, seed: fire.seed + 97 * n as u64 });
        }
    }
    out
}

impl Flame<'_> {
    /// How hard it burns now, about 1.
    fn flicker(&self, t: f64) -> f64 {
        0.80 + 0.40 * noise(Vec3::new(t * 7.0, 0.5, 0.5), self.seed + 3)
    }
    /// Middle of the glow, its color and how far it reaches.
    pub fn lamp(&self, t: f64) -> (Vec3, Rgb, f64) {
        // Only what stands above the floor gives light.
        let out = (1.0 + self.base.y / (self.h * self.up.y)).clamp(0.0, 1.0);
        let k = self.fire.light * self.flicker(t) * out;
        (self.base + self.up * (0.45 * self.h), self.fire.color.map(|c| c * k), 0.9 * self.h + self.r)
    }
    /// Place, size and strength of the sparks it throws.
    pub fn sparks(&self, t: f64) -> impl Iterator<Item = (Vec3, f64, f64)> + '_ {
        (0..self.fire.sparks as i64).map(move |i| {
            let r = |k: i64| hash(i, k, 0, self.seed + 11);
            let life = t * (0.5 + 0.7 * r(1)) * self.fire.speed + r(2);
            let (turn, age) = (life.floor() as i64, life.rem_euclid(1.0));
            let q = |k: i64| hash(i, k, turn, self.seed + 12) - 0.5;
            let sway = |k: i64| 0.10 * self.h * age * (6.0 * age + 6.3 * q(k)).sin();
            let out = Vec3::new(q(3) * self.r + q(4) * self.h * age * 0.5 + sway(5), self.h * (0.45 + 1.35 * age * (0.6 + 0.8 * r(6))), q(7) * self.r + q(8) * self.h * age * 0.5 + sway(9));
            (self.base + out, self.h.min(0.6) * (0.006 + 0.010 * r(10)) * (1.0 - 0.6 * age), smooth(0.0, 0.15, age) * smooth(1.0, 0.55, age))
        })
    }
    /// Nothing burns farther from the axis than this.
    fn widest(&self) -> f64 {
        let h = 1.4;
        self.r * (1.08 + 0.5 * (0.35 + 1.25 * h)) + self.lick * (1.13 * (0.30 + 0.95 * h) + 1.07 * (0.12 + 0.55 * h)) * 0.72 + self.mid.length()
    }
    /// Whether it stands before the distance where things blur.
    fn near(&self, from: Vec3, toward: Vec3, focus: f64) -> f64 {
        1.0 - smooth(focus, focus * 1.6, (self.base - from).dot(toward))
    }
    /// Thickness of the fire at a point, 0 outside, and its heat.
    fn at(&self, p: Vec3, t: f64) -> (f64, f64) {
        if p.y < 0.0 {
            return (0.0, 0.0);
        }
        let d = p - self.base;
        let y = d.dot(self.up);
        let h = y / self.h;
        if !(-0.04..1.4).contains(&h) {
            return (0.0, 0.0);
        }
        let mut q = d - self.up * y - self.mid * (4.0 * h * (1.0 - h)).max(-0.5);
        let l = self.lick;
        let (sway, curl) = (l * (0.30 + 0.95 * h).max(0.0), l * (0.12 + 0.55 * h).max(0.0));
        // As far as the swings and the rough edge can carry it.
        let rim = 0.5 * (0.35 + 1.25 * h);
        if q.length() > self.r * (1.08 + rim) + 1.13 * sway + 1.07 * curl {
            return (0.0, 0.0);
        }
        // Everything climbs, faster in a taller fire.
        let climb = t * self.fire.speed * 1.6 * self.h.sqrt();
        let n = |v: Vec3, rise: f64, long: f64, size: f64, s: u64| noise(Vec3::new(v.x, (y - climb * rise) / long, v.z) / (l * size), self.seed + s);
        // Slow swings first, then the curls that tear the edge.
        q.x += sway * (n(q, 0.8, 2.4, 2.1, 21) - 0.5) * 1.6;
        q.z += sway * (n(q, 0.8, 2.4, 2.1, 22) - 0.5) * 1.6;
        q.x += curl * (n(q, 1.0, 1.8, 0.75, 23) - 0.5) * 1.5;
        q.z += curl * (n(q, 1.0, 1.8, 0.75, 24) - 0.5) * 1.5;
        // Each lick has its own height.
        // In a wide bed they stand apart.
        let bed = smooth(0.5, 1.2, self.r / self.h);
        let tall = 0.50 - 0.34 * bed + (0.95 + 0.45 * bed) * n(q, 0.35, 5.0, 1.15 + 0.5 * bed, 25);
        let e = (h / tall).max(0.0);
        if e >= 1.35 {
            return (0.0, 0.0);
        }
        let profile = (0.62 + 0.38 * smooth(0.0, 0.22, h)) * (1.0 - e.min(1.0)).powf(0.55) * 1.08;
        if profile + rim < q.length() / self.r {
            return (0.0, 0.0);
        }
        let rough = 0.74 * n(q, 1.0, 2.6, 0.58, 26) + 0.26 * n(q, 1.15, 2.2, 0.28, 27) - 0.5;
        let inside = profile - q.length() / self.r + rough * (0.35 + 1.25 * h) - 0.30 * smooth(0.75, 1.3, e);
        // Hollows between the licks.
        let hollow = smooth(0.50, 0.80, n(q, 0.9, 3.2, 0.62, 28)) * (0.25 + 0.55 * h);
        let k = inside - hollow * 0.55;
        let body = smooth(0.0, 0.13, k) * smooth(-0.04, 0.10, h);
        (body, (k * 1.65).clamp(0.0, 1.0) * (1.15 - 0.80 * h).clamp(0.0, 1.0) + body * (0.06 + 0.42 * (1.0 - e.min(1.0)).powi(2)))
    }
}

/// Adds the fire in front of what a picture shows, and to `cover` how much of it hides. `ray(x, y)`
/// has length 1 along the view axis. One ray serves a block of `coarse` pixels: fire is soft, and
/// the edges of things in front of it stay sharp, since each pixel keeps its own distance.
#[allow(clippy::too_many_arguments)]
pub(crate) fn burn(flames: &[Flame], t: f64, from: Vec3, ray: &(impl Fn(f64, f64) -> Vec3 + Sync), toward: Vec3, focus: f64, (w, h): (usize, usize), coarse: usize, steps: usize, far: &[f64], color: &mut [Rgb], light: &mut [Rgb], cover: &mut [f64]) {
    let mut order: Vec<&Flame> = flames.iter().collect();
    order.sort_by(|a, b| (b.base - from).dot(toward).total_cmp(&(a.base - from).dot(toward)));
    let side = [ray(0.0, 0.0), ray(w as f64, 0.0), ray(0.0, h as f64)];
    let (ex, ey) = ((side[1] - side[0]) / w as f64, (side[2] - side[0]) / h as f64);
    for f in order {
        let middle = f.base + f.up * (0.62 * f.h) - from;
        let reach = 0.80 * f.h + 1.3 * f.r + f.lick + f.mid.length();
        let z = middle.dot(toward);
        if z < -reach {
            continue;
        }
        // Box on the picture, in blocks; all of it when the camera stands in the fire.
        let (cw, ch) = (w.div_ceil(coarse), h.div_ceil(coarse));
        let (x0, x1, y0, y1) = if z > reach * 1.05 {
            let c = middle / z - side[0];
            let (cx, cy) = (c.dot(ex) / ex.dot(ex), c.dot(ey) / ey.dot(ey));
            // A ball beside the middle of the picture looks wider.
            let r = reach / (z - reach).max(0.05 * z) * (middle.length() / z) / ex.length();
            let clip = |v: f64, top: usize| (v / coarse as f64).clamp(0.0, top as f64) as usize;
            let past = coarse as f64;
            (clip(cx - r, cw), clip(cx + r + past, cw), clip(cy - r, ch), clip(cy + r + past, ch))
        } else {
            (0, cw, 0, ch)
        };
        if x1 <= x0 || y1 <= y0 {
            continue;
        }
        let bw = x1 - x0;
        let power = f.fire.power * f.flicker(t);
        let wide = f.widest();
        let step = 2.0 * wide / steps as f64;
        let lit = each(bw * (y1 - y0), |i| {
            let (x, y) = (x0 + i % bw, y0 + i / bw);
            let none = ([0.0; 3], 0.0, f64::INFINITY);
            let d = ray((x as f64 + 0.5) * coarse as f64, (y as f64 + 0.5) * coarse as f64);
            let long = d.length();
            let d = d / long;
            // Between the ball around the flame and the pipe around its axis.
            let half = |b: f64, a: f64, c: f64| (b * b - a * c > 0.0 && a > 1e-12).then(|| ((b - (b * b - a * c).sqrt()) / a, (b + (b * b - a * c).sqrt()) / a));
            let Some(ball) = half(middle.dot(d), 1.0, middle.dot(middle) - reach * reach) else { return none };
            let (o, e) = (from - f.base, f.up);
            let (oo, dd) = (o - e * o.dot(e), d - e * d.dot(e));
            let pipe = if dd.dot(dd) > 1e-9 {
                let Some(q) = half(-oo.dot(dd), dd.dot(dd), oo.dot(oo) - wide * wide) else { return none };
                q
            } else {
                ball
            };
            let mut open: f64 = 0.0;
            for b in y * coarse..((y + 1) * coarse).min(h) {
                for a in x * coarse..((x + 1) * coarse).min(w) {
                    open = open.max(far[b * w + a]);
                }
            }
            let (near, end) = (ball.0.max(pipe.0).max(0.02), ball.1.min(pipe.1).min(open * long));
            let thick = step / f.r.min(0.5 * f.h);
            let (mut sum, mut seen, mut first) = ([0.0; 3], 1.0, f64::INFINITY);
            let mut s = near + step * (0.35 + 0.3 * hash(x as i64, y as i64, 5, 9));
            while s < end && seen > 0.02 {
                let (body, heat) = f.at(from + d * s, t);
                if body > 0.0 {
                    let c = tint(f.fire, heat);
                    let hides = 1.0 - (-body * thick * (1.2 + 3.2 * heat)).exp();
                    sum = [0, 1, 2].map(|k| sum[k] + c[k] * hides * seen * power * (0.80 + 0.45 * heat));
                    seen *= 1.0 - hides * 0.92;
                    first = first.min(s / long);
                }
                s += step;
            }
            (sum, 1.0 - seen, first)
        });
        let near = f.near(from, toward, focus);
        let bh = y1 - y0;
        for y in y0 * coarse..(y1 * coarse).min(h) {
            for x in x0 * coarse..(x1 * coarse).min(w) {
                // Smoothly between the middles of the blocks.
                let place = |v: usize, low: usize, n: usize| {
                    let v = ((v as f64 + 0.5) / coarse as f64 - 0.5 - low as f64).clamp(0.0, (n - 1) as f64);
                    (v as usize, (v as usize + 1).min(n - 1), v.fract())
                };
                let ((a, b, u), (c, d, v)) = (place(x, x0, bw), place(y, y0, bh));
                let k = y * w + x;
                let (mut sum, mut hides) = ([0.0; 3], 0.0);
                for (i, share) in [(c * bw + a, (1.0 - u) * (1.0 - v)), (c * bw + b, u * (1.0 - v)), (d * bw + a, (1.0 - u) * v), (d * bw + b, u * v)] {
                    let q = &lit[i];
                    if q.2 < far[k] {
                        sum = [0, 1, 2].map(|j| sum[j] + q.0[j] * share);
                        hides += q.1 * share;
                    }
                }
                if hides > 0.0 {
                    color[k] = [0, 1, 2].map(|j| color[k][j] * (1.0 - hides) + sum[j]);
                    light[k] = [0, 1, 2].map(|j| light[k][j] * (1.0 - hides) + sum[j]);
                    cover[k] = 1.0 - (1.0 - cover[k]) * (1.0 - hides * near);
                }
            }
        }
    }
}
