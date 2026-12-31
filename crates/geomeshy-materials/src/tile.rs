//! A material read point by point, for baking it into the texture of a model.

use crate::{blur, Material, Use};

/// What a material is at one place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    /// Linear color, without the relief shaded in.
    pub color: [f32; 3],
    /// Right, up and out of the surface.
    pub normal: [f32; 3],
    /// 1 is open, less is inside of a joint.
    pub open: f32,
    pub roughness: f32,
    pub metal: f32,
    /// Linear light it gives off.
    pub glow: [f32; 3],
}

const CHANNELS: usize = 12;

/// The tile with coarser copies, for texels larger than its own.
pub struct Tile {
    levels: Vec<(usize, Vec<[f32; CHANNELS]>)>,
}

fn linear(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
}

impl Material {
    /// The same surface as [`Material::maps`], as numbers.
    pub fn tile(&self, size: usize) -> Tile {
        let p = self.pixels(size);
        let k = self.depth / self.meters * size as f32;
        let low = blur(&p, size, (size / 40).max(1));
        let h = |x: usize, y: usize| p[(y % size) * size + x % size].h;
        let top: Vec<[f32; CHANNELS]> = (0..size * size)
            .map(|i| {
                let (x, y, q) = (i % size, i / size, p[i]);
                let dx = (h(x + 1, y) - h(x + size - 1, y)) * 0.5 * k;
                let dy = (h(x, y + 1) - h(x, y + size - 1)) * 0.5 * k;
                let l = (dx * dx + dy * dy + 1.0).sqrt();
                let hidden = ((low[i] - q.h) * k * 40.0 / size as f32 * 1.6).clamp(0.0, 0.75);
                let (c, e) = (q.c.map(linear), q.e.map(linear));
                // Rows go down and +Y is up, as in the normal map.
                [c[0], c[1], c[2], -dx / l, dy / l, 1.0 / l, 1.0 - hidden, q.r.clamp(0.04, 1.0), q.m.clamp(0.0, 1.0), e[0], e[1], e[2]]
            })
            .collect();
        let mut levels = vec![(size, top)];
        while let Some((s, last)) = levels.last().filter(|l| l.0 > 1) {
            let half = s / 2;
            let next = (0..half * half)
                .map(|i| {
                    let (x, y) = (i % half * 2, i / half * 2);
                    let four = [y * s + x, y * s + x + 1, (y + 1) * s + x, (y + 1) * s + x + 1];
                    std::array::from_fn(|c| four.iter().map(|j| last[*j][c]).sum::<f32>() / 4.0)
                })
                .collect();
            levels.push((half, next));
        }
        Tile { levels }
    }
}

impl Tile {
    /// The material at a texture coordinate, for a sample that covers `width` tiles.
    pub fn at(&self, uv: [f64; 2], width: f64) -> Spot {
        let want = 1.0 / width.max(1e-6);
        // The first copy that is not finer than the sample; the finest when it is coarser.
        let (n, px) = self.levels.iter().find(|l| l.0 as f64 <= want * 1.5).unwrap_or(&self.levels[self.levels.len() - 1]);
        let at = |x: f64| {
            let x = x.rem_euclid(1.0) * *n as f64 - 0.5;
            let a = x.floor();
            (a.rem_euclid(*n as f64) as usize % n, (a + 1.0).rem_euclid(*n as f64) as usize % n, (x - a) as f32)
        };
        let ((x0, x1, fx), (y0, y1, fy)) = (at(uv[0]), at(uv[1]));
        let v: [f32; CHANNELS] = std::array::from_fn(|c| {
            let row = |y: usize| px[y * n + x0][c] * (1.0 - fx) + px[y * n + x1][c] * fx;
            row(y0) * (1.0 - fy) + row(y1) * fy
        });
        let l = (v[3] * v[3] + v[4] * v[4] + v[5] * v[5]).sqrt().max(1e-6);
        Spot {
            color: [v[0], v[1], v[2]],
            normal: [v[3] / l, v[4] / l, v[5] / l],
            open: v[6],
            roughness: v[7],
            metal: v[8],
            glow: [v[9], v[10], v[11]],
        }
    }
}

impl Use {
    /// Right and up of the picture on the side a normal looks at, turned like the tile.
    pub fn axes(&self, n: [f64; 3]) -> [[f64; 3]; 2] {
        let (right, up): ([f64; 3], [f64; 3]) = match crate::side(n) {
            0 => ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
            1 => ([0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
            2 => ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
            3 => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            4 => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            _ => ([-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        };
        if self.turned { [up.map(|x| -x), right] } else { [right, up] }
    }

    /// Side of the tile in meters, scale included.
    pub fn meters(&self) -> f64 {
        f64::from(self.material.meters) * self.scale
    }
}

#[cfg(test)]
mod tests {
    use crate::{find, uses};
    use serde_json::json;

    #[test]
    fn a_tile_repeats_and_keeps_its_mean_when_coarse() {
        let m = find("red-brick").unwrap();
        let t = m.tile(128);
        let (a, b) = (t.at([0.3, 0.7], 0.005), t.at([1.3, -0.3], 0.005));
        for (x, y) in a.color.iter().zip(b.color) {
            assert!((x - y).abs() < 1e-4);
        }
        let whole = t.at([0.1, 0.2], 1.0);
        let n = 32;
        let mean = (0..n * n).map(|i| t.at([(i % n) as f64 / n as f64, (i / n) as f64 / n as f64], 1.0 / n as f64).color[0]).sum::<f32>() / (n * n) as f32;
        assert!((whole.color[0] - mean).abs() < 0.02, "{} {mean}", whole.color[0]);
        assert!(whole.normal[2] > 0.95 && a.roughness > 0.0);
    }

    #[test]
    fn axes_follow_the_texture_coordinates() {
        for turned in [false, true] {
            let u = &uses(&json!({"a": {"material": "red-brick", "turned": turned, "scale": 2.0}})).unwrap()[0];
            for n in [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]] {
                let [right, up] = u.axes(n);
                let zero = u.uv([0.0; 3], n);
                let (r, t) = (u.uv(right, n), u.uv(up, n));
                let k = 1.0 / u.meters();
                assert!((r[0] - zero[0] - k).abs() < 1e-9 && (r[1] - zero[1]).abs() < 1e-9, "{n:?}");
                assert!((t[1] - zero[1] + k).abs() < 1e-9 && (t[0] - zero[0]).abs() < 1e-9, "{n:?}");
                // Right, up and out are a right-handed set, so the relief is never inside out.
                let c = [right[1] * up[2] - right[2] * up[1], right[2] * up[0] - right[0] * up[2], right[0] * up[1] - right[1] * up[0]];
                assert!((c[0] * n[0] + c[1] * n[1] + c[2] * n[2] - 1.0).abs() < 1e-9);
            }
        }
    }
}
