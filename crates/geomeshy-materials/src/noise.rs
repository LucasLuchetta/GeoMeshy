//! Noise that repeats exactly after one tile. Coordinates go from 0 to 1 and every period
//! is a whole number of cells.

pub type V3 = [f32; 3];

pub fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn mix3(a: V3, b: V3, t: f32) -> V3 {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}
pub fn mul(a: V3, k: f32) -> V3 {
    a.map(|x| x * k)
}
/// 0 below `a`, 1 above `b`, smooth between.
pub fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Gradient noise from 0 to 1 with `px` by `py` cells in a tile.
pub fn noise(u: f32, v: f32, px: i32, py: i32, seed: u32) -> f32 {
    let (x, y) = (u * px as f32, v * py as f32);
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (ix, iy) = (ix as i32, iy as i32);
    let g = |dx: i32, dy: i32| {
        let a = hash((ix + dx).rem_euclid(px), (iy + dy).rem_euclid(py), seed);
        // Eight directions are enough and need no sine.
    const H: f32 = std::f32::consts::FRAC_1_SQRT_2;
        const D: [(f32, f32); 8] = [(1.0, 0.0), (H, H), (0.0, 1.0), (-H, H), (-1.0, 0.0), (-H, -H), (0.0, -1.0), (H, -H)];
        let d = D[(a * 7.999) as usize];
        d.0 * (fx - dx as f32) + d.1 * (fy - dy as f32)
    };
    let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (sx, sy) = (s(fx), s(fy));
    (mix(mix(g(0, 0), g(1, 0), sx), mix(g(0, 1), g(1, 1), sx), sy) * 0.72 + 0.5).clamp(0.0, 1.0)
}

/// Several octaves of [`noise`], from 0 to 1.
pub fn fbm2(u: f32, v: f32, px: i32, py: i32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut total, mut k) = (0.0, 1.0, 0.0, 1);
    for o in 0..octaves {
        sum += noise(u, v, px * k, py * k, seed.wrapping_add(o * 17)) * amp;
        total += amp;
        amp *= 0.5;
        k *= 2;
    }
    sum / total
}
pub fn fbm(u: f32, v: f32, p: i32, octaves: u32, seed: u32) -> f32 {
    fbm2(u, v, p, p, octaves, seed)
}
/// Sharp crests, for rock and bark.
pub fn ridge(u: f32, v: f32, px: i32, py: i32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut total, mut k) = (0.0, 1.0, 0.0, 1);
    for o in 0..octaves {
        sum += (1.0 - (noise(u, v, px * k, py * k, seed.wrapping_add(o * 31)) * 2.0 - 1.0).abs()) * amp;
        total += amp;
        amp *= 0.5;
        k *= 2;
    }
    sum / total
}

pub struct Cell {
    /// Distance to the nearest point, in cells.
    pub f1: f32,
    /// Distance to the border with the next cell.
    pub edge: f32,
    /// A random number that belongs to the cell.
    pub id: f32,
    pub dx: f32,
    pub dy: f32,
}

/// The nearest of `cx` by `cy` points. `jitter` 0 is a grid; `stagger` shifts odd rows by
/// half a cell, which with an even `cy` gives hexagons.
pub fn cells(u: f32, v: f32, cx: i32, cy: i32, jitter: f32, stagger: bool, seed: u32) -> Cell {
    let (x, y) = (u * cx as f32, v * cy as f32);
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let squash = if stagger { 0.866 } else { 1.0 };
    let mut near = [(f32::MAX, 0.0, 0.0, 0.0); 9 + 6];
    let mut n = 0;
    let wide = if stagger { 2 } else { 1 };
    for j in -1..=1 {
        for i in -wide..=wide {
            let (cxi, cyi) = ((ix + i).rem_euclid(cx), (iy + j).rem_euclid(cy));
            let shift = if stagger && cyi % 2 == 1 { 0.5 } else { 0.0 };
            let px = (ix + i) as f32 + 0.5 + shift + (hash(cxi, cyi, seed) - 0.5) * jitter - x;
            let py = ((iy + j) as f32 + 0.5 + (hash(cxi, cyi, seed ^ 0x55) - 0.5) * jitter - y) * squash;
            near[n] = (px * px + py * py, px, py, hash(cxi, cyi, seed ^ 0xAA));
            n += 1;
        }
    }
    let best = near[..n].iter().copied().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or(near[0]);
    let mut edge = f32::MAX;
    for p in &near[..n] {
        let (ax, ay) = (p.1 - best.1, p.2 - best.2);
        let l = (ax * ax + ay * ay).sqrt();
        if l > 1e-4 {
            edge = edge.min(((p.1 + best.1) * ax + (p.2 + best.2) * ay) * 0.5 / l);
        }
    }
    Cell { f1: best.0.sqrt(), edge: edge.max(0.0), id: best.3, dx: -best.1, dy: -best.2 }
}
