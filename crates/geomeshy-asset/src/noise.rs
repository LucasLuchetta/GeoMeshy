//! Gradient and cellular noise for sculpting (same roles as `mathutils.noise`).
use geomeshy_core::Vec3;

fn hash(x: i64, y: i64, z: i64, w: u64) -> u64 {
    let mut h = (x as u64)
        .wrapping_mul(0x9e3779b97f4a7c15)
        ^ (y as u64).wrapping_mul(0xc2b2ae3d27d4eb4f)
        ^ (z as u64).wrapping_mul(0x165667b19e3779f9)
        ^ w.wrapping_mul(0xd6e8feb86659fd93);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d049bb133111eb);
    h ^ (h >> 31)
}

/// Perlin gradient noise, about -1 to 1, zero at whole coordinates.
pub fn perlin(p: Vec3) -> f64 {
    let c = p.to_array().map(f64::floor);
    let d = [p.x - c[0], p.y - c[1], p.z - c[2]];
    let s = d.map(|t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0));
    let mut sum = 0.0;
    for i in 0..8usize {
        let o = [i & 1, i >> 1 & 1, i >> 2 & 1];
        let q: [f64; 3] = std::array::from_fn(|k| d[k] - o[k] as f64);
        // One of the 12 cube-edge gradients.
        let h = hash(c[0] as i64 + o[0] as i64, c[1] as i64 + o[1] as i64, c[2] as i64 + o[2] as i64, 0) % 12;
        let (a, b) = [(0, 1), (0, 2), (1, 2)][(h / 4) as usize];
        let g = (if h & 1 == 0 { q[a] } else { -q[a] }) + (if h & 2 == 0 { q[b] } else { -q[b] });
        sum += g * (0..3).map(|k| if o[k] == 1 { s[k] } else { 1.0 - s[k] }).product::<f64>();
    }
    sum
}

#[derive(Clone, Copy, Debug)]
pub struct Cell {
    /// Distance to the nearest and second nearest feature points.
    pub d1: f64,
    pub d2: f64,
    /// Nearest feature point: constant inside a cell.
    pub cell: Vec3,
}

pub fn voronoi(p: Vec3) -> Cell {
    let c = p.to_array().map(|x| x.floor() as i64);
    let mut out = Cell { d1: f64::INFINITY, d2: f64::INFINITY, cell: p };
    for i in 0..27 {
        let g = [c[0] + i % 3 - 1, c[1] + i / 3 % 3 - 1, c[2] + i / 9 - 1];
        let q = Vec3::from_fn(|k| g[k] as f64 + (hash(g[0], g[1], g[2], k as u64 + 1) >> 11) as f64 / (1u64 << 53) as f64);
        let d = (q - p).length();
        if d < out.d1 {
            out = Cell { d1: d, d2: out.d1, cell: q };
        } else if d < out.d2 {
            out.d2 = d;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranges() {
        let (mut lo, mut hi) = (0.0f64, 0.0f64);
        for i in 0..4000 {
            let p = Vec3::new(i as f64 * 0.137, i as f64 * -0.071, i as f64 * 0.053);
            let v = perlin(p);
            (lo, hi) = (lo.min(v), hi.max(v));
            assert!((perlin(p + Vec3::splat(1e-6)) - v).abs() < 1e-4);
            let c = voronoi(p);
            assert!(c.d1 <= c.d2 && c.d1 < 1.8);
        }
        assert!(lo < -0.5 && hi > 0.5 && lo > -1.2 && hi < 1.2, "{lo} {hi}");
    }
}
