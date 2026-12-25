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

impl Map {
    /// Write texels and extend them outward, so filtering at chart borders finds no gaps.
    pub(crate) fn spread(size: usize, channels: usize, texels: impl Iterator<Item = (usize, [f64; 3])>, grow: usize) -> Map {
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
