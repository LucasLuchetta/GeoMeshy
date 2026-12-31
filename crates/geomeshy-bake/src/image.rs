//! 8-bit texture maps.
use geomeshy_mesh::uv::{layout_ids, UvMap};

#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    pub size: usize,
    /// 1 (gray) or 3 (RGB).
    pub channels: usize,
    pub data: Vec<u8>,
}

pub(crate) fn srgb(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    if x > 0.0031308 { 1.055 * x.powf(1.0 / 2.4) - 0.055 } else { x * 12.92 }
}

pub(crate) fn linear(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    if x > 0.04045 { ((x + 0.055) / 1.055).powf(2.4) } else { x / 12.92 }
}

/// Light in linear floats, without an upper limit.
#[derive(Clone, Debug, PartialEq)]
pub struct Glow {
    pub size: usize,
    pub data: Vec<[f32; 3]>,
}

impl Glow {
    pub(crate) fn spread(size: usize, texels: impl Iterator<Item = (usize, [f64; 3])>, grow: usize) -> Glow {
        let (v, set, rest) = spread(size, texels, grow);
        Glow { size, data: v.into_iter().zip(set).map(|(c, s)| if s { c } else { rest }).collect() }
    }

    /// Smoothly between texels, at a texture coordinate from 0 to 1.
    pub fn at(&self, uv: [f64; 2]) -> [f64; 3] {
        let last = self.size - 1;
        let at = |x: f64| {
            let x = (x * self.size as f64 - 0.5).clamp(0.0, last as f64);
            (x as usize, (x as usize + 1).min(last), x.fract())
        };
        let ((x0, x1, fx), (y0, y1, fy)) = (at(uv[0]), at(uv[1]));
        std::array::from_fn(|c| {
            let v = |x: usize, y: usize| f64::from(self.data[y * self.size + x][c]);
            (v(x0, y0) * (1.0 - fx) + v(x1, y0) * fx) * (1.0 - fy) + (v(x0, y1) * (1.0 - fx) + v(x1, y1) * fx) * fy
        })
    }

    /// Radiance picture (`.hdr`), which engines and image programs read.
    pub fn hdr(&self) -> Vec<u8> {
        let n = self.size;
        let mut out = format!("#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y {n} +X {n}\n").into_bytes();
        for row in self.data.chunks(n) {
            let px: Vec<[u8; 4]> = row.iter().map(|c| rgbe(*c)).collect();
            out.extend([2, 2, (n >> 8) as u8, n as u8]);
            for c in 0..4 {
                let mut x = 0;
                while x < n {
                    let run = (x..n.min(x + 127)).take_while(|i| px[*i][c] == px[x][c]).count();
                    if run >= 3 {
                        out.extend([128 + run as u8, px[x][c]]);
                        x += run;
                        continue;
                    }
                    // Up to the next run worth writing as one.
                    let same = |i: usize| i + 2 < n && px[i][c] == px[i + 1][c] && px[i][c] == px[i + 2][c];
                    let end = (x + 1..n.min(x + 128)).find(|i| same(*i)).unwrap_or(n.min(x + 128));
                    out.push((end - x) as u8);
                    out.extend((x..end).map(|i| px[i][c]));
                    x = end;
                }
            }
        }
        out
    }
}

/// Three mantissas with a common exponent.
fn rgbe(c: [f32; 3]) -> [u8; 4] {
    let c = c.map(|x| if x.is_finite() { x.max(0.0) } else { 0.0 });
    let top = c[0].max(c[1]).max(c[2]);
    if top < 1e-32 {
        return [0; 4];
    }
    let mut e = top.log2().floor() as i32 + 1;
    // Rounding may reach the next power of two.
    if top * 2f32.powi(8 - e) >= 255.5 {
        e += 1;
    }
    let k = 2f32.powi(8 - e);
    let m = c.map(|x| (x * k).round().min(255.0) as u8);
    [m[0], m[1], m[2], (e + 128).clamp(1, 255) as u8]
}

/// Texels extended outward by `grow`, which places have a value, and the mean of the given ones.
fn spread(size: usize, texels: impl Iterator<Item = (usize, [f64; 3])>, grow: usize) -> (Vec<[f32; 3]>, Vec<bool>, [f32; 3]) {
    let mut v = vec![[0.0f32; 3]; size * size];
    let mut set = vec![false; size * size];
    let (mut mean, mut count) = ([0.0; 3], 0.0);
    let mut ring = Vec::new();
    for (i, c) in texels {
        v[i] = c.map(|x| x as f32);
        set[i] = true;
        (0..3).for_each(|k| mean[k] += c[k]);
        count += 1.0;
        ring.push(i);
    }
    let near = |i: usize| {
        let (x, y) = ((i % size) as isize, (i / size) as isize);
        (0..9).filter(|k| *k != 4).filter_map(move |k| {
            let (a, b) = (x + k % 3 - 1, y + k / 3 - 1);
            (a >= 0 && b >= 0 && a < size as isize && b < size as isize).then(|| b as usize * size + a as usize)
        })
    };
    ring.sort_unstable();
    for _ in 0..grow {
        let mut edge: Vec<usize> = ring.iter().flat_map(|&i| near(i)).filter(|&j| !set[j]).collect();
        edge.sort_unstable();
        edge.dedup();
        let colors: Vec<[f32; 3]> = edge
            .iter()
            .map(|&j| {
                let (mut s, mut n) = ([0.0; 3], 0.0);
                for i in near(j).filter(|&i| set[i]) {
                    (0..3).for_each(|k| s[k] += v[i][k]);
                    n += 1.0;
                }
                s.map(|x| x / n)
            })
            .collect();
        for (&j, c) in edge.iter().zip(colors) {
            (v[j], set[j]) = (c, true);
        }
        ring = edge;
    }
    // Small mip levels average the empty rest too.
    let rest = mean.map(|x| (x / f64::max(count, 1.0)) as f32);
    (v, set, rest)
}

impl Map {
    /// Write texels and extend them outward, so filtering at chart borders finds no gaps.
    pub(crate) fn spread(size: usize, channels: usize, texels: impl Iterator<Item = (usize, [f64; 3])>, grow: usize) -> Map {
        let (v, set, rest) = spread(size, texels, grow);
        let data = v
            .iter()
            .zip(&set)
            .flat_map(|(c, s)| if *s { *c } else { rest }.into_iter().take(channels))
            .map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8)
            .collect();
        Map { size, channels, data }
    }

    pub fn png(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, self.size as u32, self.size as u32);
        e.set_color(if self.channels == 1 { png::ColorType::Grayscale } else { png::ColorType::Rgb });
        e.set_depth(png::BitDepth::Eight);
        e.set_filter(png::FilterType::Paeth);
        e.write_header().and_then(|mut w| w.write_image_data(&self.data)).map_err(|e| format!("png: {e}"))?;
        Ok(out)
    }

    /// First channels of one texel.
    pub fn at(&self, x: usize, y: usize) -> &[u8] {
        &self.data[(y * self.size + x) * self.channels..][..self.channels]
    }
}

/// Charts of an atlas in distinct colors, brighter along their borders.
pub fn layout(map: &UvMap) -> Map {
    let size = map.options.size;
    let (ids, ..) = layout_ids(map, size);
    let data = (0..ids.len())
        .flat_map(|i| {
            let id = ids[i];
            if id == u32::MAX {
                return [24, 26, 32];
            }
            let edge = i % size == 0 || i < size || ids[i - 1] != id || ids[i - size] != id
                || ids.get(i + 1) != Some(&id) || ids.get(i + size) != Some(&id);
            // Golden-angle hues: neighbors in the list never look alike.
            let h = id as f64 * 0.618034;
            let k = if edge { 1.0 } else { 0.72 };
            [0.0, 1.0 / 3.0, 2.0 / 3.0].map(|p| {
                let c = 0.62 + 0.38 * ((h + p) * std::f64::consts::TAU).cos();
                (c * k * 255.0) as u8
            })
        })
        .collect();
    Map { size, channels: 3, data }
}
