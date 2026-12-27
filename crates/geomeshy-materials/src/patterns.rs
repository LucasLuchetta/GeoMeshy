//! What a surface looks like at each point of its tile: color, height, roughness and metal.

use super::noise::*;

#[derive(Clone, Copy)]
pub struct Px {
    /// sRGB, 0 to 1.
    pub c: V3,
    pub h: f32,
    pub r: f32,
    pub m: f32,
    pub e: V3,
}

pub struct Params<'a> {
    pub colors: Vec<V3>,
    pub values: &'a [(String, f32)],
    pub seed: u32,
}

impl Params<'_> {
    fn get(&self, k: &str, default: f32) -> f32 {
        self.values.iter().find(|v| v.0 == k).map_or(default, |v| v.1)
    }
    fn int(&self, k: &str, default: i32) -> i32 {
        self.get(k, default as f32) as i32
    }
}

pub type Surface<'a> = Box<dyn Fn(f32, f32) -> Px + Sync + Send + 'a>;

fn px(c: V3, h: f32, r: f32) -> Px {
    Px { c, h, r, m: 0.0, e: [0.0; 3] }
}
fn metal(c: V3, h: f32, r: f32) -> Px {
    Px { m: 1.0, ..px(c, h, r) }
}

/// Position along a list of colors.
fn ramp(colors: &[V3], t: f32) -> V3 {
    let t = t.clamp(0.0, 1.0) * (colors.len() - 1) as f32;
    let i = (t as usize).min(colors.len().saturating_sub(2));
    if colors.len() < 2 { colors[0] } else { mix3(colors[i], colors[i + 1], t - i as f32) }
}
/// One of the colors, for a whole brick or cell.
fn pick(colors: &[V3], id: f32) -> V3 {
    colors[((id * colors.len() as f32) as usize).min(colors.len() - 1)]
}

/// A rectangle of a layout: position inside it (0 to 1), its size in tiles, and its number.
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    id: f32,
}
impl Rect {
    fn edge(&self) -> f32 {
        (self.x.min(1.0 - self.x) * self.w).min(self.y.min(1.0 - self.y) * self.h)
    }
}

/// 0 running bond, 1 stack, 2 third bond, 3 herringbone, 4 basket weave, 5 random lengths.
fn layout(kind: i32, u: f32, v: f32, cols: i32, rows: i32, seed: u32) -> Rect {
    if matches!(kind, 3 | 4) {
        let n = (cols * 2).next_multiple_of_4();
        let (x, y) = (u * n as f32, v * n as f32);
        let (ix, iy) = (x.floor() as i32, y.floor() as i32);
        let (fx, fy, s) = (x - ix as f32, y - iy as f32, 1.0 / n as f32);
        // Which half of a horizontal or vertical brick this square is.
        let (across, second) = if kind == 3 {
            match (ix - iy).rem_euclid(4) {
                0 => (true, false),
                1 => (true, true),
                3 => (false, false),
                _ => (false, true),
            }
        } else if (ix.div_euclid(2) + iy.div_euclid(2)) % 2 == 0 {
            (true, ix.rem_euclid(2) == 1)
        } else {
            (false, iy.rem_euclid(2) == 1)
        };
        let k = second as i32;
        let (ox, oy) = if across { (ix - k, iy) } else { (ix, iy - k) };
        let id = hash(ox.rem_euclid(n), oy.rem_euclid(n), seed);
        return if across {
            Rect { x: (fx + k as f32) / 2.0, y: fy, w: 2.0 * s, h: s, id }
        } else {
            Rect { x: fx, y: (fy + k as f32) / 2.0, w: s, h: 2.0 * s, id }
        };
    }
    let y = v * rows as f32;
    let row = y.floor() as i32;
    let shift = match kind {
        0 => (row % 2) as f32 * 0.5,
        2 => (row % 3) as f32 / 3.0,
        5 => hash(row.rem_euclid(rows), 7, seed),
        _ => 0.0,
    };
    let x = u * cols as f32 + shift;
    let col = x.floor() as i32;
    let id = hash(col.rem_euclid(cols), row.rem_euclid(rows), seed);
    let mut r = Rect { x: x - col as f32, y: y - row as f32, w: 1.0 / cols as f32, h: 1.0 / rows as f32, id };
    if kind == 5 {
        // Move the joint between two neighbors, so that lengths differ.
        let cut = |c: i32| (hash(c.rem_euclid(cols), row.rem_euclid(rows), seed ^ 9) - 0.5) * 0.7;
        let (a, b) = (cut(col), 1.0 + cut(col + 1));
        let (from, to, c) = if r.x < a { (cut(col - 1) - 1.0, a, col - 1) } else if r.x > b { (b, 2.0 + cut(col + 2), col + 1) } else { (a, b, col) };
        r = Rect { x: ((r.x - from) / (to - from)).clamp(0.0, 1.0), w: (to - from) / cols as f32, id: hash(c.rem_euclid(cols), row.rem_euclid(rows), seed), ..r };
    }
    r
}

trait Four {
    fn next_multiple_of_4(self) -> i32;
}
impl Four for i32 {
    fn next_multiple_of_4(self) -> i32 {
        (self + 3) / 4 * 4
    }
}

/// Wood fibers along v. Returns a tone and a height.
fn grain(u: f32, v: f32, bands: i32, knots: f32, seed: u32) -> (f32, f32) {
    let warp = fbm2(u, v, 3, 1, 3, seed);
    let mut x = u * bands as f32 + (warp - 0.5) * 5.0;
    if knots > 0.0 {
        let k = cells(u, v, 2, 1, 0.8, false, seed ^ 77);
        let d = (k.dx * k.dx * 6.0 + k.dy * k.dy * 1.6).sqrt();
        x += knots * 2.2 * (-d * 5.0).exp() * if k.id > 0.35 { 1.0 } else { 0.0 } * 4.0;
    }
    let ring = 0.5 + 0.5 * (x * std::f32::consts::TAU).sin();
    let fiber = noise(u, v, 160, 5, seed ^ 3) * 0.6 + noise(u, v, 60, 2, seed ^ 4) * 0.4;
    (ring * 0.45 + fiber * 0.35 + warp * 0.2, fiber)
}

/// Fine lines in random directions.
fn scratches(u: f32, v: f32, seed: u32) -> f32 {
    let mut s = 0.0f32;
    for (k, (a, b)) in [(1, 0), (1, 1), (0, 1), (2, -1), (1, -2)].into_iter().enumerate() {
        let t = u * a as f32 + v * b as f32;
        let w = -u * b as f32 + v * a as f32;
        let (t, w) = (t.rem_euclid(1.0), w.rem_euclid(1.0));
        let n = noise(t, w, 3, 220, seed + k as u32 * 5);
        s = s.max(step(0.74, 0.8, n) * step(0.45, 0.65, noise(t, w, 5, 9, seed + 40 + k as u32)));
    }
    s
}

pub fn surface<'a>(kind: &str, p: &'a Params<'a>) -> Option<Surface<'a>> {
    let c = &p.colors;
    let s = p.seed;
    let rough = p.get("rough", 0.8);
    let last = c[c.len() - 1];
    let body = &c[..c.len().saturating_sub(1).max(1)];
    Some(match kind {
        // The last color is the mortar.
        "brick" => {
            let (cols, rows, kind) = (p.int("cols", 4), p.int("rows", 12), p.int("layout", 0));
            let (gap, rag, bevel) = (p.get("gap", 0.012), p.get("rag", 0.006), p.get("bevel", 0.012));
            let pits = p.get("pits", 0.5);
            Box::new(move |u, v| {
                let wu = u + (fbm(u, v, 16, 3, s ^ 1) - 0.5) * rag;
                let wv = v + (fbm(u, v, 16, 3, s ^ 2) - 0.5) * rag;
                let b = layout(kind, wu, wv, cols, rows, s);
                let inside = step(gap * 0.5, gap * 0.5 + bevel, b.edge());
                let n = fbm(u + b.id, v + b.id * 3.7, 8, 5, s ^ 5);
                let fine = fbm(u, v, 64, 3, s ^ 6);
                let pit = step(0.62, 0.75, fbm(u, v, 40, 2, s ^ 7)) * pits;
                let face = mul(pick(body, b.id), 0.72 + 0.3 * n + 0.16 * fine - pit * 0.16);
                let joint = mul(last, 0.75 + 0.4 * fine);
                px(mix3(joint, face, inside), mix(0.12 + 0.12 * fine, 0.72 + 0.12 * n + 0.1 * (b.id - 0.5) - pit * 0.18, inside), mix(0.95, rough + 0.12 * (fine - 0.5), inside))
            })
        }
        // Glazed or cut tiles. The last color is the grout.
        "tile" => {
            let (cols, rows, kind) = (p.int("cols", 4), p.int("rows", 4), p.int("layout", 1));
            let (gap, bevel, stain, vein) = (p.get("gap", 0.008), p.get("bevel", 0.01), p.get("stain", 0.1), p.get("vein", 0.0));
            let check = p.get("checker", 0.0) > 0.0;
            Box::new(move |u, v| {
                let b = layout(kind, u, v, cols, rows, s);
                let inside = step(gap * 0.5, gap * 0.5 + bevel, b.edge());
                let id = if check { ((u * cols as f32) as i32 + (v * rows as f32) as i32) as f32 % 2.0 * 0.6 + 0.1 } else { b.id };
                let n = fbm(u + b.id, v - b.id, 5, 5, s ^ 5);
                let w = step(0.9, 0.99, ridge(u + b.id * 0.7, v + b.id, 3, 3, 4, s ^ 8)) * vein;
                let face = mix3(mul(pick(body, id), 1.0 - stain * 0.5 + stain * n), last, w * 0.5);
                let fine = fbm(u, v, 80, 2, s ^ 6);
                px(mix3(mul(last, 0.7 + 0.4 * fine), face, inside), mix(0.25 + 0.1 * fine, 0.8 + 0.03 * (b.id - 0.5) + 0.01 * n, inside), mix(0.9, rough + stain * 0.3 * (n - 0.5), inside))
            })
        }
        "hex" => {
            let (n, gap, dome) = (p.int("cols", 6), p.get("gap", 0.05), p.get("dome", 0.0));
            let shine = p.get("metal", 0.0);
            Box::new(move |u, v| {
                let k = cells(u, v, n, (n as f32 * 1.1547 / 2.0).round() as i32 * 2, 0.0, true, s);
                let inside = step(gap, gap + 0.06, k.edge);
                let f = fbm(u + k.id, v, 6, 4, s ^ 4);
                let face = mul(pick(body, k.id), 0.88 + 0.22 * f);
                Px { m: shine * inside, ..px(mix3(last, face, inside), mix(0.2, 0.7 + dome * (0.5 - k.f1) * 0.6 + 0.04 * f, inside), mix(0.9, rough + 0.1 * (f - 0.5), inside)) }
            })
        }
        // Hollow cells, such as honeycomb. The last color is the inside.
        "comb" => {
            let n = p.int("cols", 7);
            let wall = p.get("wall", 0.09);
            Box::new(move |u, v| {
                let k = cells(u, v, n, (n as f32 * 1.1547 / 2.0).round() as i32 * 2, p.get("jitter", 0.12), true, s);
                let w = 1.0 - step(wall, wall + 0.12, k.edge);
                let f = fbm(u, v, 12, 4, s ^ 4);
                px(mix3(mul(last, 0.7 + 0.5 * f), mul(ramp(body, f), 0.9 + 0.2 * f), w), 0.15 + 0.7 * w + 0.08 * f, mix(rough * 0.6, rough, w))
            })
        }
        // Irregular stones. The last color is what lies between them.
        "stones" => {
            let (n, gap, round, jitter) = (p.int("cols", 5), p.get("gap", 0.07), p.get("round", 0.25), p.get("jitter", 0.85));
            let rows = p.int("rows", n);
            let detail = p.get("detail", 0.5);
            Box::new(move |u, v| {
                let (wu, wv) = (u + (fbm(u, v, 6, 3, s ^ 1) - 0.5) * 0.05, v + (fbm(u, v, 6, 3, s ^ 2) - 0.5) * 0.05);
                let k = cells(wu, wv, n, rows, jitter, false, s);
                let inside = step(gap, gap + round, k.edge);
                let f = fbm(u + k.id, v + k.id * 2.0, 6, 5, s ^ 5);
                let r = ridge(u + k.id, v, 5, 5, 4, s ^ 6);
                let fine = fbm(u, v, 48, 3, s ^ 7);
                let face = mul(pick(body, k.id), 0.62 + 0.4 * f + 0.22 * fine - (r - 0.6).max(0.0) * detail * 0.5);
                let h = 0.2 + inside * (0.42 + 0.16 * (k.id - 0.5)) + detail * 0.2 * inside * (f - 0.5) + 0.05 * fine;
                px(mix3(mul(last, 0.65 + 0.5 * fine), face, step(gap * 0.5, gap + round * 0.35, k.edge)), h, mix(0.96, rough, inside))
            })
        }
        // Loose pebbles of two sizes over soil.
        "gravel" => {
            let n = p.int("cols", 9);
            Box::new(move |u, v| {
                let soil = fbm(u, v, 24, 4, s ^ 9);
                let mut out = px(mul(last, 0.55 + 0.6 * soil), 0.1 + 0.12 * soil, 0.98);
                for (m, size, lift) in [(n * 2, 0.40, 0.25), (n, 0.46, 0.42)] {
                    let k = cells(u, v, m, m, 0.75, false, s ^ m as u32);
                    let d = 1.0 - k.f1 / (size * (0.72 + 0.28 * k.id));
                    if d > 0.0 && k.id > 0.12 {
                        let f = fbm(u + k.id, v, 20, 3, s ^ 3);
                        let h = 0.12 + lift * (d * (2.0 - d)).sqrt() + 0.04 * f;
                        if h > out.h {
                            out = px(mul(pick(body, (k.id * 7.3).fract()), (0.62 + 0.45 * f) * (0.55 + 0.45 * step(0.0, 0.35, d))), h, rough);
                        }
                    }
                }
                out
            })
        }
        // Rock, concrete, plaster, soil, sand: one ramp of colors over broken noise.
        "rough" => {
            let (n, oct, ridged) = (p.int("scale", 4), p.int("detail", 6) as u32, p.get("ridge", 0.0));
            let (contrast, pits, speck) = (p.get("contrast", 1.0), p.get("pits", 0.0), p.get("speck", 0.0));
            let layers = p.int("layers", 0);
            Box::new(move |u, v| {
                let (wu, wv) = (u + (fbm(u, v, n, 3, s ^ 1) - 0.5) * 0.12, v + (fbm(u, v, n, 3, s ^ 2) - 0.5) * 0.12);
                let mut h = mix(fbm(wu, wv, n, oct, s ^ 3), ridge(wu, wv, n, n, oct, s ^ 4) * 0.9, ridged);
                if layers > 0 {
                    let t = (v + (fbm(u, v, 3, 4, s ^ 11) - 0.5) * 0.16) * layers as f32;
                    let id = hash((t.floor() as i32).rem_euclid(layers), 1, s);
                    h = h * 0.45 + 0.4 * id + 0.12 * step(0.0, 0.25, t.fract());
                }
                let pit = step(0.60, 0.72, noise(u, v, n * 9, n * 9, s ^ 5)) * step(0.4, 0.6, noise(u, v, n * 3, n * 3, s ^ 6)) * pits;
                let grit = noise(u, v, 200, 200, s ^ 7);
                let t = (0.5 + (h - 0.5) * 1.9 * contrast + (grit - 0.5) * 0.18).clamp(0.0, 1.0);
                let col = mix3(ramp(c, t), mul(last, 1.15), step(0.70, 0.78, grit) * speck);
                px(mul(col, 1.0 - pit * 0.45), (h - pit * 0.35 + (grit - 0.5) * 0.05).clamp(0.0, 1.0), (rough + (grit - 0.5) * 0.1).min(1.0))
            })
        }
        // Wind ripples in sand or snow.
        "ripple" => {
            let n = p.get("waves", 9.0).round();
            Box::new(move |u, v| {
                let w = (fbm(u, v, 3, 4, s) - 0.5) * p.get("bend", 0.35);
                let x = ((v + w) * n).rem_euclid(1.0);
                let wave = if x < 0.7 { x / 0.7 } else { (1.0 - x) / 0.3 };
                let wave = wave * wave * (3.0 - 2.0 * wave);
                let f = fbm(u, v, 5, 5, s ^ 2);
                let grit = noise(u, v, 256, 256, s ^ 3);
                px(ramp(c, 0.55 * wave + 0.3 * f + 0.25 * (grit - 0.3)), 0.2 + 0.5 * wave * (0.6 + 0.4 * f) + 0.05 * grit, rough)
            })
        }
        // Dry plates with gaps. The last color is the gap.
        "cracked" => {
            let (n, gap, glow) = (p.int("cols", 6), p.get("gap", 0.05), p.get("glow", 0.0));
            Box::new(move |u, v| {
                let (wu, wv) = (u + (fbm(u, v, 9, 4, s ^ 1) - 0.5) * 0.08, v + (fbm(u, v, 9, 4, s ^ 2) - 0.5) * 0.08);
                let k = cells(wu, wv, n, n, 0.95, false, s);
                let k2 = cells(wu, wv, n * 3, n * 3, 0.95, false, s ^ 8);
                let inside = step(gap * 0.4, gap + 0.05, k.edge);
                let small = step(0.0, 0.05, k2.edge);
                let f = fbm(u, v, 8, 6, s ^ 3);
                let face = mul(ramp(body, 0.25 + 0.5 * f + 0.25 * k.id), 0.72 + 0.2 * f + 0.12 * small);
                let heat = (1.0 - step(0.0, gap + 0.10 + 0.08 * f, k.edge)) * glow;
                Px { e: mul(last, heat), ..px(mix3(if glow > 0.0 { last } else { mul(last, 0.7) }, face, inside), 0.12 + inside * (0.5 + 0.16 * f + 0.1 * k.id) + 0.05 * small * inside, mix(if glow > 0.0 { 0.5 } else { 0.97 }, rough, inside)) }
            })
        }
        // Blades or moss: many short strokes, brighter on top.
        "grass" => {
            let (n, long) = (p.int("cols", 34), p.get("long", 2.2));
            let flowers = p.get("flowers", 0.0);
            Box::new(move |u, v| {
                let mut out = px(mul(c[0], 0.45), 0.05, 1.0);
                for layer in 0..5 {
                    let k = s.wrapping_add(layer * 101);
                    let (a, b) = (u + hash(layer as i32, 3, s), v + hash(layer as i32, 4, s));
                    let bend = (noise(a, b, 6, 6, k) - 0.5) * 0.10;
                    let (x, y) = ((a + bend) * n as f32, b * n as f32 / long);
                    let rows = (n as f32 / long).round() as i32;
                    let y = y * rows as f32 / (n as f32 / long);
                    let col = x.floor() as i32;
                    let y = y + hash(col.rem_euclid(n), 1, k);
                    let row = y.floor() as i32;
                    let id = hash(col.rem_euclid(n), row.rem_euclid(rows), k ^ 5);
                    let (fx, fy) = (x - col as f32 - 0.5, y - row as f32);
                    let width = 0.42 * (fy * 1.6).min(1.0) * (0.6 + 0.4 * id);
                    if fx.abs() < width {
                        let h = 0.15 + layer as f32 * 0.13 + (1.0 - fy) * 0.25 * id;
                        if h > out.h {
                            let t = 0.15 * layer as f32 + 0.35 * (1.0 - fy) + 0.25 * id;
                            out = px(mul(ramp(body, t), 0.75 + 0.3 * (1.0 - (fx.abs() / width))), h, rough);
                        }
                    }
                }
                if flowers > 0.0 {
                    let k = cells(u, v, 7, 7, 0.9, false, s ^ 66);
                    let petal = 0.17 + 0.05 * (k.dy.atan2(k.dx) * 5.0).cos();
                    if k.id < flowers && k.f1 < petal {
                        out = px(if k.f1 < 0.06 { [0.95, 0.75, 0.2] } else { mul(last, 1.0 - k.f1) }, 0.95 - k.f1, 0.7);
                    }
                }
                let patch = fbm(u, v, 3, 4, s ^ 12);
                out.c = mul(out.c, 0.78 + 0.44 * patch);
                out
            })
        }
        // Fallen leaves or petals. The last color is the ground.
        "leaves" => {
            let n = p.int("cols", 7);
            Box::new(move |u, v| {
                let soil = fbm(u, v, 20, 4, s ^ 9);
                let mut out = px(mul(last, 0.5 + 0.6 * soil), 0.05 + 0.1 * soil, 0.95);
                for layer in 0..5 {
                    let k = cells(u + layer as f32 * 0.137, v + layer as f32 * 0.271, n, n, 0.9, false, s ^ (layer * 7 + 1));
                    let a = k.id * 40.0;
                    let (x, y) = (k.dx * a.cos() + k.dy * a.sin(), -k.dx * a.sin() + k.dy * a.cos());
                    let t = (x / 0.52 + 1.0) / 2.0;
                    if !(0.0..1.0).contains(&t) {
                        continue;
                    }
                    let width = 0.30 * (t * std::f32::consts::PI).sin().powf(0.8) * (1.15 - 0.5 * t);
                    if y.abs() < width {
                        let vein = 1.0 - step(0.0, 0.02, y.abs()).min(step(0.0, 0.06, ((x * 11.0 + y.abs() * 9.0).fract() - 0.5).abs()) * 0.4 + 0.6);
                        let f = fbm(u, v, 24, 3, s ^ 3);
                        out = px(mul(pick(body, (k.id * 9.7).fract()), 0.72 + 0.3 * f + 0.05 * layer as f32 + 0.15 * vein), 0.2 + 0.13 * layer as f32 + 0.05 * (1.0 - y.abs() / width) - 0.03 * vein, rough);
                    }
                }
                out
            })
        }
        "water" => Box::new(move |u, v| {
            let n = p.int("scale", 5);
            let (a, b) = (u + (fbm(u, v, n, 3, s) - 0.5) * 0.15, v + (fbm(u, v, n, 3, s ^ 2) - 0.5) * 0.15);
            let k = cells(a, b, n, n, 0.9, false, s);
            let crest = 1.0 - step(0.0, 0.35, k.edge);
            let f = fbm(a, b, n, 4, s ^ 5);
            let glow = p.get("glow", 0.0);
            let col = ramp(c, 0.55 * f + 0.6 * crest * crest);
            Px { e: mul(col, glow * (0.35 + 0.65 * crest)), ..px(col, 0.35 + 0.35 * f + 0.2 * crest, rough) }
        }),
        // Boards. The last color is the gap.
        "planks" => {
            let (cols, rows, kind) = (p.int("cols", 5), p.int("rows", 1), p.int("layout", 0));
            let (gap, knots, wear) = (p.get("gap", 0.008), p.get("knots", 0.4), p.get("wear", 0.3));
            let bands = p.int("bands", 9);
            Box::new(move |u, v| {
                let b = if matches!(kind, 3 | 4) { layout(kind, u, v, cols, cols, s) } else { let r = layout(if rows > 1 { 5 } else { 1 }, v, u, rows, cols, s); Rect { x: r.y, y: r.x, w: r.h, h: r.w, id: r.id } };
                let edge = if rows == 1 && kind == 0 { b.x.min(1.0 - b.x) * b.w } else { b.edge() };
                let inside = step(gap * 0.5, gap * 0.5 + 0.006, edge);
                let (gu, gv) = if b.w > b.h { (v, u) } else { (u, v) };
                let (tone, fiber) = grain(gu + b.id * 5.0, gv + b.id * 3.0, bands, knots, s ^ (b.id * 900.0) as u32);
                let f = fbm(u, v, 4, 4, s ^ 5);
                let face = mul(ramp(body, 0.15 + 0.7 * tone + 0.25 * (b.id - 0.5)), 0.86 + 0.22 * b.id + wear * 0.35 * (f - 0.5));
                px(mix3(mul(last, 0.6), face, inside), inside * (0.6 + 0.14 * fiber + 0.08 * (b.id - 0.5)) + 0.05, mix(0.95, rough + 0.2 * (fiber - 0.5), inside))
            })
        }
        "wood" => {
            let (bands, knots) = (p.int("bands", 12), p.get("knots", 0.6));
            Box::new(move |u, v| {
                let (tone, fiber) = grain(u, v, bands, knots, s);
                px(ramp(c, tone * 1.1 - 0.05), 0.4 + 0.25 * fiber + 0.15 * tone, rough + 0.15 * (fiber - 0.5))
            })
        }
        "bark" => {
            let n = p.int("cols", 7);
            Box::new(move |u, v| {
                let wu = u + (fbm2(u, v, 4, 3, 4, s) - 0.5) * 0.16;
                let k = cells(wu, v, n, (n / 3).max(2), 0.95, false, s ^ 2);
                let r = ridge(wu, v, n, 2, 5, s ^ 3);
                let e = step(0.0, 0.3, k.edge);
                let fine = fbm2(u, v, 50, 14, 3, s ^ 4);
                let h = 0.1 + 0.5 * e * (0.5 + 0.5 * r) + 0.2 * fine;
                px(mul(ramp(c, h * 1.15), 0.8 + 0.35 * fine), h, rough)
            })
        }
        // End grain of cut logs.
        "logs" => {
            let n = p.int("cols", 4);
            Box::new(move |u, v| {
                let k = cells(u, v, n, (n as f32 * 1.1547 / 2.0).round() as i32 * 2, 0.12, true, s);
                let size = 0.47;
                let f = fbm(u, v, 10, 4, s ^ 3);
                let d = k.f1 / size + (f - 0.5) * 0.08;
                let ring = 0.5 + 0.5 * (d * (24.0 + 10.0 * k.id)).sin();
                let split = 1.0 - step(0.0, 0.05, (k.dy.atan2(k.dx) + k.id * 6.0).sin().abs() * d) * 1.0;
                let wood = mul(ramp(body, 0.2 + 0.5 * ring + 0.3 * f), 0.8 + 0.3 * k.id - split * 0.3);
                let bark = step(0.88, 0.93, d);
                let out = step(0.98, 1.04, d);
                px(mix3(mix3(wood, mul(last, 1.2), bark), mul(last, 0.35), out), mix(0.75 + 0.06 * ring - split * 0.2 + 0.06 * bark, 0.05, out), rough)
            })
        }
        // Veined stone. The last color is the vein.
        "marble" => {
            let (n, amount) = (p.int("scale", 3), p.get("veins", 0.8));
            Box::new(move |u, v| {
                let (wu, wv) = (u + (fbm(u, v, n, 5, s ^ 1) - 0.5) * 0.35, v + (fbm(u, v, n, 5, s ^ 2) - 0.5) * 0.35);
                let line = |k: i32, seed: u32, w: f32| 1.0 - step(0.0, w, (fbm(wu, wv, k, 3, seed) - 0.5).abs());
                let vein = (line(n, s ^ 3, 0.035).powi(2) + 0.45 * line(n * 2, s ^ 4, 0.025) * noise(u, v, 4, 4, s ^ 7)) * amount;
                let f = fbm(wu, wv, n, 5, s ^ 5);
                px(mix3(ramp(body, 0.15 + 0.75 * f), last, vein.min(1.0)), 0.6 - vein * 0.03, rough + vein * 0.06)
            })
        }
        // Chips of stone in a base. The last color is the base.
        "speckle" => {
            let (n, size) = (p.int("cols", 18), p.get("size", 0.42));
            Box::new(move |u, v| {
                let f = fbm(u, v, 30, 3, s ^ 8);
                let mut out = px(mul(last, 0.88 + 0.22 * f), 0.6, rough);
                for (m, seed) in [(n * 2, 5u32), (n, 9)] {
                    let k = cells(u + (f - 0.5) * 0.02, v, m, m, 0.9, false, s ^ seed);
                    if k.id < size * 1.6 && k.edge > 0.06 && k.f1 < size {
                        out = px(mul(pick(body, (k.id * 11.3).fract()), 0.85 + 0.25 * f), 0.61, rough * 0.92);
                    }
                }
                out
            })
        }
        "brushed" => {
            let circular = p.get("circular", 0.0) > 0.0;
            Box::new(move |u, v| {
                let l = if circular {
                    let k = cells(u, v, 4, 4, 0.0, false, s);
                    noise((k.f1 * 1.2).fract(), 0.5, 90, 1, s) * 0.8 + 0.2 * noise(u, v, 200, 200, s)
                } else {
                    noise(u, v, 2, 256, s) * 0.5 + noise(u, v, 4, 128, s ^ 1) * 0.3 + noise(u, v, 1, 64, s ^ 2) * 0.2
                };
                let f = fbm(u, v, 3, 4, s ^ 3);
                metal(mul(ramp(c, l), 0.93 + 0.12 * f), 0.5 + 0.12 * l, rough + 0.25 * (l - 0.5) + 0.12 * (f - 0.5))
            })
        }
        "metal" => {
            let (scratch, dents, grime) = (p.get("scratch", 0.5), p.get("dents", 0.2), p.get("grime", 0.2));
            Box::new(move |u, v| {
                let f = fbm(u, v, 3, 5, s);
                let sc = scratches(u, v, s ^ 7) * scratch;
                let d = fbm(u, v, 5, 2, s ^ 3) * dents;
                let g = step(0.5, 0.8, fbm(u, v, 5, 5, s ^ 4)) * grime;
                metal(mul(ramp(c, 0.4 + 0.5 * f + 0.3 * sc), 1.0 - 0.35 * g), 0.5 + 0.3 * d - 0.06 * sc, rough + 0.2 * (f - 0.5) + 0.12 * sc + 0.3 * g)
            })
        }
        "hammered" => {
            let n = p.int("cols", 9);
            Box::new(move |u, v| {
                let k = cells(u, v, n, n, 0.8, false, s);
                let f = fbm(u, v, 5, 4, s ^ 3);
                let bowl = (k.f1 * 1.3).min(1.0);
                metal(mul(ramp(c, 0.25 + 0.4 * bowl + 0.4 * f), 0.95), 0.2 + 0.6 * bowl * bowl, rough + 0.15 * (f - 0.5))
            })
        }
        // Painted or bare metal that rusts. The first color is the paint, then bare metal, then rust.
        "rust" => {
            let (amount, bare) = (p.get("amount", 0.5), p.get("bare", 0.0));
            Box::new(move |u, v| {
                let n = fbm(u, v, 4, 6, s);
                let fine = fbm(u, v, 32, 4, s ^ 2);
                let t = n * 0.75 + fine * 0.25;
                let edge = 0.72 - amount * 0.45;
                let rust = step(edge, edge + 0.05, t);
                let halo = step(edge - 0.07, edge, t);
                let rc = ramp(&c[2.min(c.len() - 1)..], 0.2 + 0.9 * (fine - 0.2));
                let paint = mul(c[0], 0.88 + 0.2 * fbm(u, v, 5, 4, s ^ 5));
                let shell = mix3(paint, c[1.min(c.len() - 1)], if bare > 0.0 { 1.0 } else { (halo - rust).max(0.0) * 0.6 });
                Px { m: (1.0 - rust) * if bare > 0.0 { 1.0 } else { (halo - rust).max(0.0) }, ..px(mix3(shell, rc, rust), 0.55 - 0.12 * rust + 0.22 * rust * fine, mix(rough, 0.92, rust)) }
            })
        }
        "plate" => {
            // Raised lozenges in alternate directions.
            let n = p.int("cols", 6) * 2;
            Box::new(move |u, v| {
                let (x, y) = (u * n as f32, v * n as f32);
                let (i, j) = (x.floor() as i32, y.floor() as i32);
                let (a, b) = (x.fract() - 0.5, y.fract() - 0.5);
                let (a, b) = if (i + j) % 2 == 0 { (a + b, a - b) } else { (a - b, a + b) };
                let d = 1.0 - ((a / 0.62).powi(2) + (b / 0.17).powi(2));
                let bump = step(0.0, 0.5, d);
                let f = fbm(u, v, 5, 5, s);
                let sc = scratches(u, v, s ^ 4);
                metal(mul(ramp(c, 0.25 + 0.35 * f + 0.4 * bump + 0.1 * sc), 1.0), 0.3 + 0.5 * bump + 0.02 * f, rough + 0.25 * (f - 0.5) - 0.12 * bump)
            })
        }
        "corrugated" => {
            let n = p.get("cols", 10.0).round();
            Box::new(move |u, v| {
                let w = 0.5 + 0.5 * (u * n * std::f32::consts::TAU).cos();
                let f = fbm(u, v, 4, 5, s);
                let drip = noise(u, v, 60, 2, s ^ 3);
                metal(mul(ramp(c, 0.6 * f + 0.4 * drip), 0.9 + 0.1 * w), 0.1 + 0.8 * w, rough + 0.3 * (f - 0.5))
            })
        }
        // Holes or bars. The last color is what is behind.
        "grate" => {
            let (n, round, hole) = (p.int("cols", 8), p.get("round", 1.0) > 0.0, p.get("hole", 0.3));
            Box::new(move |u, v| {
                let k = cells(u, v, n, if round { (n as f32 * 1.1547 / 2.0).round() as i32 * 2 } else { n }, 0.0, round, s);
                let d = if round { k.f1 } else { k.dx.abs().max(k.dy.abs()) };
                let solid = step(hole, hole + 0.05, d);
                let f = fbm(u, v, 5, 5, s ^ 2);
                Px { m: solid, ..px(mix3(mul(last, 0.5), mul(ramp(body, f), 0.95), solid), 0.05 + 0.8 * solid, mix(0.95, rough + 0.2 * (f - 0.5), solid)) }
            })
        }
        // Panels with seams, bolts and lights. The last color is the light.
        "panel" => {
            let (n, light, bolts) = (p.int("cols", 2), p.get("light", 0.0), p.get("bolts", 1.0));
            let shine = p.get("metal", 0.6);
            Box::new(move |u, v| {
                let big = layout(5, u, v, n, n, s);
                let split = hash((big.id * 1e6) as i32, 1, s);
                let (kx, ky) = if split < 0.35 { (2.0, 1.0) } else if split < 0.7 { (1.0, 2.0) } else if split < 0.85 { (3.0, 2.0) } else { (1.0, 1.0) };
                let (x, y) = (big.x * kx, big.y * ky);
                let sub = Rect { x: x.fract(), y: y.fract(), w: big.w / kx, h: big.h / ky, id: hash((big.id * 1e6) as i32 + x as i32 * 7, y as i32, s ^ 3) };
                let (e1, e2) = (big.edge(), sub.edge());
                let seam = step(0.003, 0.008, e1).min(0.35 + 0.65 * step(0.0015, 0.004, e2));
                let plate = step(0.012, 0.018, e2);
                let (cx, cy) = (sub.x.min(1.0 - sub.x) * sub.w - 0.03, sub.y.min(1.0 - sub.y) * sub.h - 0.03);
                let bolt = (1.0 - step(0.006, 0.009, (cx * cx + cy * cy).sqrt())) * bolts;
                let strip = if light > 0.0 && sub.id > 0.62 { let t = (sub.y - 0.5).abs() * sub.h; (1.0 - step(0.006, 0.009, t)) * step(0.05, 0.06, sub.x.min(1.0 - sub.x) * sub.w) } else { 0.0 };
                let vent = if sub.id < 0.18 && e2 > 0.035 { step(0.25, 0.4, ((v * 60.0).fract() - 0.5).abs()) } else { 1.0 };
                let f = fbm(u, v, 4, 5, s ^ 4);
                let wear = step(0.62, 0.75, fbm(u, v, 14, 4, s ^ 5)) * (1.0 - step(0.0, 0.03, e2)) * 0.5;
                let col = mul(pick(body, sub.id), (0.86 + 0.2 * f) * (0.35 + 0.65 * seam) * (0.45 + 0.55 * vent) + wear * 0.4);
                Px { c: mix3(col, last, strip), h: 0.15 + 0.4 * seam + 0.12 * plate * (0.4 + sub.id) + 0.08 * bolt - 0.05 * strip - 0.15 * (1.0 - vent), r: rough + 0.2 * (f - 0.5) + wear * 0.1, m: shine * (1.0 - strip), e: mul(last, strip * light) }
            })
        }
        "circuit" => Box::new(move |u, v| {
            let n = 28;
            let (x, y) = (u * n as f32, v * n as f32);
            let (i, j) = (x.floor() as i32, y.floor() as i32);
            let on = |i: i32, j: i32, k: i32| hash(i.div_euclid(if k == 0 { 4 } else { 1 }).rem_euclid(if k == 0 { n / 4 } else { n }), j.div_euclid(if k == 0 { 1 } else { 4 }).rem_euclid(if k == 0 { n } else { n / 4 }), s ^ k as u32) > 0.52;
            let (a, b) = ((x.fract() - 0.5).abs(), (y.fract() - 0.5).abs());
            let line = |d: f32| 1.0 - step(0.12, 0.18, d);
            let mut t = 0.0f32;
            if on(i, j, 0) { t = t.max(line(b)); }
            if on(i, j, 1) { t = t.max(line(a)); }
            let pad = hash(i.rem_euclid(n), j.rem_euclid(n), s ^ 9) > 0.9;
            let d = (a * a + b * b).sqrt();
            let p1 = if pad { 1.0 - step(0.34, 0.40, d) } else { 0.0 };
            let hole = if pad { 1.0 - step(0.14, 0.18, d) } else { 0.0 };
            let f = fbm(u, v, 40, 3, s ^ 3);
            let glow = p.get("glow", 0.0);
            let base = mul(c[0], 0.85 + 0.25 * f);
            let gold = p1 * (1.0 - hole);
            Px { c: mix3(mix3(base, c[1], t * 0.8), if hole > 0.5 { [0.05; 3] } else { last }, p1), h: 0.4 + 0.12 * t + 0.2 * gold - 0.3 * hole, r: mix(rough, 0.3, gold), m: gold, e: mul(last, (t * 0.6 + gold) * glow) }
        }),
        // Woven threads. kind 0 plain, 1 twill, 2 satin, 3 basket.
        "weave" => {
            let (n, kind, fuzz) = (p.int("cols", 40).next_multiple_of_4(), p.int("kind", 0), p.get("fuzz", 0.3));
            let shine = p.get("metal", 0.0);
            Box::new(move |u, v| {
                let (x, y) = (u * n as f32, v * n as f32);
                let (i, j) = (x.floor() as i32, y.floor() as i32);
                let over = match kind {
                    0 => (i + j) % 2 == 0,
                    1 => (i + j).rem_euclid(4) < 2,
                    2 => (i + j * 3).rem_euclid(4) != 0,
                    _ => (i / 2 + j / 2) % 2 == 0,
                };
                let (a, along, id) = if over { (x.fract() - 0.5, y.fract() - 0.5, hash(i.rem_euclid(n), 0, s)) } else { (y.fract() - 0.5, x.fract() - 0.5, hash(0, j.rem_euclid(n), s ^ 5)) };
                let round = (1.0 - 4.0 * a * a).max(0.0).sqrt();
                let arch = if matches!(kind, 0) { 1.0 - 2.2 * along * along } else { 0.9 };
                let strand = noise(u, v, if over { n * 6 } else { n }, if over { n } else { n * 6 }, s ^ 6);
                let f = fbm(u, v, 5, 4, s ^ 7);
                let col = if over { c[0] } else { last };
                Px { m: shine, ..px(mul(mix3(col, c[c.len() / 2], fuzz * 0.5 * f), (0.55 + 0.45 * round * arch) * (0.85 + 0.25 * strand) * (0.92 + 0.14 * id) * (0.9 + 0.2 * f)), 0.1 + 0.75 * round * arch + 0.08 * strand * fuzz, rough) }
            })
        }
        "knit" => {
            let n = p.int("cols", 16);
            Box::new(move |u, v| {
                let x = u * n as f32;
                let i = x.floor() as i32;
                let a = x.fract() - 0.5;
                let rows = n * 5 / 4;
                let y = v * rows as f32 - a.abs() * 1.3 + 1.0;
                let j = y.floor() as i32;
                let across = ((a.abs() - 0.25) / 0.25).abs();
                let b = y.fract() - 0.5;
                let round = ((1.0 - across * across).max(0.0) * (1.0 - 3.6 * b * b).max(0.0)).sqrt();
                let stripes = p.int("stripes", 0);
                let col = if stripes > 0 { pick(c, ((j.rem_euclid(rows) * stripes / rows) % c.len() as i32) as f32 / c.len() as f32 + 0.01) } else { ramp(c, hash(i.rem_euclid(n), j.rem_euclid(rows), s) * 0.4 + 0.3) };
                let fuzz = noise(u, v, 256, 128, s ^ 3);
                px(mul(col, (0.42 + 0.6 * round) * (0.85 + 0.3 * fuzz)), 0.08 + 0.75 * round + 0.08 * fuzz, rough)
            })
        }
        // Pile, fur, felt.
        "pile" => {
            let n = p.int("cols", 90);
            let long = p.int("long", 1);
            Box::new(move |u, v| {
                let w = (fbm(u, v, 4, 3, s) - 0.5) * 0.08 * long as f32;
                let a = fbm2(u + w, v, n, (n / long).max(1), 2, s ^ 1);
                let f = fbm(u, v, 4, 4, s ^ 2);
                let k = cells(u, v, (n / 4).max(4), (n / 4 / long).max(3), 0.9, false, s ^ 3);
                let tuft = 1.0 - k.f1.min(1.0) * 0.6;
                px(mul(ramp(c, 0.15 + 0.4 * f + 0.55 * (a - 0.2)), 0.6 + 0.3 * a + 0.2 * tuft), 0.15 + 0.5 * a + 0.3 * tuft, rough)
            })
        }
        "leather" => {
            let (n, crease) = (p.int("cols", 34), p.get("crease", 0.5));
            Box::new(move |u, v| {
                let (wu, wv) = (u + (fbm(u, v, 6, 3, s) - 0.5) * 0.03, v + (fbm(u, v, 6, 3, s ^ 1) - 0.5) * 0.03);
                let k = cells(wu, wv, n, n, 0.95, false, s ^ 2);
                let bump = step(0.0, 0.32, k.edge);
                let fold = step(0.86, 0.99, ridge(u, v, 4, 4, 3, s ^ 3)) * crease;
                let f = fbm(u, v, 4, 5, s ^ 4);
                px(mul(ramp(c, 0.2 + 0.7 * f), 0.72 + 0.3 * bump - 0.22 * fold), 0.35 + 0.35 * bump - 0.3 * fold + 0.1 * f, rough + 0.12 * (1.0 - bump) + 0.1 * (f - 0.5))
            })
        }
        // Overlapping scales or roof tiles. shape 0 round, 1 pointed, 2 square.
        "scales" => {
            let (n, shape, shine) = (p.int("cols", 9), p.int("shape", 0), p.get("metal", 0.0));
            let rows = p.int("rows", (n as f32 * 1.4) as i32).next_multiple_of_4();
            let keel = p.get("keel", 0.3);
            Box::new(move |u, v| {
                let y = v * rows as f32;
                let row = y.floor() as i32;
                let fy = y - row as f32;
                let at = |r: i32| {
                    let x = u * n as f32 + if r.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
                    let i = x.floor() as i32;
                    (x - i as f32 - 0.5, hash(i.rem_euclid(n), r.rem_euclid(rows), s))
                };
                // The row above hangs over this one.
                let (x, id) = at(row - 1);
                let q = (x.abs() * 2.0).min(1.0);
                let reach = match shape {
                    0 => 0.9 * (1.0 - q * q).sqrt(),
                    1 => 0.95 * (1.0 - q),
                    _ => if q > 0.96 { 0.0 } else { 0.18 + 0.1 * id },
                };
                let (x, id, t, rim) = if fy < reach { (x, id, (1.0 + fy) / (1.0 + reach), reach - fy) } else { let (x, id) = at(row); (x, id, fy * 0.5, 1.0) };
                let f = fbm(u + id, v, 10, 4, s ^ 4);
                let line = noise(u, v, n * 10, rows, s ^ 5);
                let edge = 1.0 - step(0.0, 0.12, rim);
                let ridge = (1.0 - (x.abs() * 5.0).min(1.0)) * keel;
                let shade = 0.55 + 0.45 * step(0.0, 0.5, t);
                Px { m: shine, ..px(mul(ramp(c, 0.15 + 0.5 * id + 0.4 * f), shade * (0.9 + 0.15 * line) + 0.15 * edge), 0.15 + 0.6 * t + 0.1 * ridge + 0.03 * line, rough + 0.15 * (f - 0.5)) }
            })
        }
        // Flat patterns: 0 stripes, 1 checks, 2 tartan, 3 dots, 4 zigzag, 5 camouflage, 6 argyle.
        "print" => {
            let (n, kind) = (p.int("cols", 8), p.int("kind", 0));
            let weave = p.get("weave", 0.5);
            Box::new(move |u, v| {
                let (x, y) = (u * n as f32, v * n as f32);
                let col = match kind {
                    0 => pick(c, (x.floor() % c.len() as f32 + 0.1) / c.len() as f32),
                    1 => pick(c, ((x.floor() + y.floor()) % 2.0 + 0.1) / 2.0),
                    2 => {
                        let band = |t: f32| { let t = t.fract(); if t < 0.45 { c[0] } else if t < 0.55 { last } else if t < 0.9 { c[1 % c.len()] } else { c[0] } };
                        let (a, b) = (band(x / 2.0), band(y / 2.0));
                        if ((u * 256.0) as i32 + (v * 256.0) as i32) % 4 < 2 { a } else { b }
                    }
                    3 => { let k = cells(u, v, n, (n as f32 * 1.1547 / 2.0).round() as i32 * 2, 0.0, true, s); mix3(last, pick(body, k.id), 1.0 - step(0.27, 0.30, k.f1)) }
                    4 => pick(c, ((y + (x.fract() - 0.5).abs() * 2.0).rem_euclid(c.len() as f32)) / c.len() as f32),
                    5 => {
                        let mut o = c[0];
                        for (i, k) in c.iter().enumerate().skip(1) {
                            if fbm(u, v, 3, 4, s + i as u32 * 13) > 0.53 { o = *k; }
                        }
                        o
                    }
                    _ => { let (a, b) = (x + y, x - y + n as f32); let line = (a.fract() - 0.5).abs().min((b.fract() - 0.5).abs()); if line < 0.03 { last } else { pick(body, ((a.floor() + b.floor()) % 2.0 + 0.1) / 2.0) } }
                };
                let t = noise(u, v, 256, 256, s ^ 8) * 0.5 + 0.25 * (((u * 128.0) as i32 + (v * 128.0) as i32) % 2) as f32;
                let f = fbm(u, v, 5, 4, s ^ 9);
                px(mul(col, 1.0 - weave * 0.28 + weave * 0.35 * t + 0.08 * (f - 0.5)), 0.5 + weave * 0.25 * t, rough)
            })
        }
        // Smooth finishes: plastic, paint, rubber, ceramic, glass-like coats.
        "smooth" => {
            let (peel, flake, shine) = (p.get("peel", 0.1), p.get("flake", 0.0), p.get("metal", 0.0));
            Box::new(move |u, v| {
                let f = fbm(u, v, 3, 4, s);
                let o = noise(u, v, 48, 48, s ^ 1);
                let k = cells(u, v, 90, 90, 0.9, false, s ^ 2);
                let spark = if k.id > 0.55 { (k.id - 0.5) * flake } else { 0.0 };
                Px { m: shine, ..px(mix3(mul(ramp(c, 0.2 + 0.6 * f), 0.98 + 0.04 * o), [1.0; 3], spark * 0.5), 0.5 + peel * 0.3 * o, rough + 0.06 * (f - 0.5)) }
            })
        }
        // Facets, for crystals and ice.
        "facets" => {
            let (n, glow) = (p.int("cols", 6), p.get("glow", 0.0));
            Box::new(move |u, v| {
                let k = cells(u, v, n, n, 0.95, false, s);
                let j = cells(u, v, n * 2, n * 2, 0.95, false, s ^ 3);
                let slope = k.dx * (k.id - 0.5) * 1.6 + k.dy * ((k.id * 7.0).fract() - 0.5) * 1.6;
                let line = 1.0 - step(0.0, 0.05, k.edge);
                let f = fbm(u, v, 6, 5, s ^ 4);
                let col = mix3(ramp(c, 0.2 + 0.5 * k.id + slope * 0.5 + 0.2 * f), mul(last, 1.1), line * 0.6 + 0.12 * (1.0 - step(0.0, 0.05, j.edge)));
                Px { e: mul(col, glow * (0.4 + 0.6 * line)), ..px(col, 0.45 + slope * 0.7 + 0.03 * f, rough + 0.2 * line) }
            })
        }
        // Bubbles, warts, cheese, foam: domes or holes. The last color is the other level.
        "bubbles" => {
            let (n, deep) = (p.int("cols", 7), p.get("holes", 0.0) > 0.0);
            Box::new(move |u, v| {
                let f = fbm(u, v, 12, 4, s ^ 9);
                let mut best = 0.0f32;
                let mut id = 0.0;
                for (m, size) in [(n, 0.48), (n * 2, 0.42)] {
                    let k = cells(u, v, m, m, 0.8, false, s ^ m as u32);
                    let d = 1.0 - k.f1 / (size * (0.45 + 0.55 * k.id));
                    if d > best {
                        (best, id) = (d, k.id);
                    }
                }
                let dome = (best * (2.0 - best)).max(0.0).sqrt();
                let col = mix3(mul(last, 0.88 + 0.2 * f), mul(ramp(body, id), 0.8 + 0.25 * dome), step(0.0, 0.12, best));
                px(col, if deep { 0.85 - 0.7 * dome + 0.05 * f } else { 0.15 + 0.7 * dome + 0.05 * f }, rough)
            })
        }
        // Layers of straw, reed or feathers. The last color is the shadow.
        "thatch" => {
            let (n, rows) = (p.int("cols", 60), p.int("rows", 5));
            Box::new(move |u, v| {
                let y = v * rows as f32 + (noise(u, v, 40, 2, s) - 0.5) * 0.7;
                let t = y.rem_euclid(1.0);
                let row = (y.floor() as i32).rem_euclid(rows);
                let w = u + (noise(u, v, 8, rows * 2, s ^ row as u32) - 0.5) * 0.04;
                let a = noise(w, v, n * 2, 3, s ^ (row * 3 + 1) as u32);
                let b = noise(w, v, n * 4, 6, s ^ 9);
                let h = 0.6 * t + 0.4 * a;
                px(mix3(mul(last, 0.8), ramp(body, 0.2 + 0.5 * a + 0.4 * (b - 0.3)), step(0.05, 0.4, h)), h * 0.85 + 0.1 * b, rough)
            })
        }
        _ => return None,
    })
}

pub const FINISHES: [&str; 10] = ["mossy", "snowy", "wet", "dusty", "grimy", "worn", "rusty", "scratched", "burnt", "cracked"];

/// Weather and use on top of any surface. Things settle where the surface is low.
pub fn finish(name: &str, b: Px, u: f32, v: f32, s: u32) -> Px {
    let n = fbm(u, v, 4, 6, s ^ 0x111);
    let fine = fbm(u, v, 40, 3, s ^ 0x222);
    let over = |t: f32, c: V3, h: f32, r: f32| Px { c: mix3(b.c, c, t), h: mix(b.h, h, t), r: mix(b.r, r, t), m: b.m * (1.0 - t), e: mul(b.e, 1.0 - t) };
    match name {
        "mossy" => over(step(0.42, 0.62, n + (0.5 - b.h) * 0.35 + (fine - 0.5) * 0.35), mix3([0.13, 0.19, 0.05], [0.38, 0.47, 0.16], fine * 1.3 - 0.15), (b.h + 0.12 + 0.25 * fine).min(1.0), 0.96),
        "snowy" => over(step(0.40, 0.56, n + (0.55 - b.h) * 0.25 + (fine - 0.5) * 0.12), mul([0.93, 0.95, 0.99], 0.95 + 0.06 * fine), 0.72 + 0.2 * n, 0.65),
        "wet" => {
            let pool = step(0.40, 0.52, n + (0.5 - b.h) * 0.5);
            Px { c: mul(b.c, mix(0.72, 0.5, pool)), h: mix(b.h, 0.42, pool), r: mix(b.r * 0.55, 0.05, pool), ..b }
        }
        "dusty" => over(0.75 * step(0.35, 0.75, n * 0.7 + (0.6 - b.h) * 0.7), mul([0.66, 0.58, 0.46], 0.9 + 0.2 * fine), b.h + 0.04, 0.97),
        "grimy" => over(0.8 * step(0.38, 0.72, n * 0.75 + (0.62 - b.h) * 0.6 + 0.12 * fine), mul([0.12, 0.09, 0.06], 0.7 + 0.8 * fine), b.h, 0.8),
        "worn" => {
            let t = 0.7 * step(0.48, 0.7, n * 0.6 + b.h * 0.45 + (fine - 0.5) * 0.4);
            let g = (b.c[0] + b.c[1] + b.c[2]) / 3.0;
            Px { c: mix3(b.c, mix3([g; 3], [0.86, 0.82, 0.76], 0.5), t * 0.65), h: b.h - 0.08 * t * fine, r: mix(b.r, (b.r + 0.12).min(1.0), t), ..b }
        }
        "rusty" => {
            let t = step(0.46, 0.60, n + (fine - 0.5) * 0.35);
            over(t, mix3([0.22, 0.09, 0.04], [0.68, 0.32, 0.11], fine * 1.5 - 0.25), b.h - 0.04 + 0.14 * fine, 0.93)
        }
        "scratched" => {
            let t = scratches(u, v, s ^ 0x77).max(scratches(v, u, s ^ 0x99) * 0.8);
            Px { c: mix3(b.c, mix3(b.c, [0.85; 3], 0.6), t), h: b.h - 0.10 * t, r: mix(b.r, 0.45, t * 0.5), ..b }
        }
        "burnt" => {
            let t = step(0.38, 0.62, n + (fine - 0.5) * 0.25);
            let k = cells(u, v, 22, 22, 0.95, false, s ^ 5);
            let crack = 1.0 - step(0.0, 0.10, k.edge);
            over(t * 0.95, mul(mix3([0.05, 0.045, 0.04], [0.24, 0.23, 0.22], fine * 0.9 - 0.2), 1.0 - 0.5 * crack), b.h - 0.12 * crack, 0.95)
        }
        "cracked" => {
            let (wu, wv) = (u + (fine - 0.5) * 0.05, v + (n - 0.5) * 0.12);
            let k = cells(wu, wv, 4, 4, 0.95, false, s ^ 6);
            let t = (1.0 - step(0.0, 0.035, k.edge)) * step(0.36, 0.5, fbm(u, v, 3, 3, s ^ 8));
            Px { c: mul(b.c, 1.0 - 0.75 * t), h: b.h - 0.45 * t, r: mix(b.r, 0.95, t), m: b.m * (1.0 - t), e: mul(b.e, 1.0 - t) }
        }
        _ => b,
    }
}
