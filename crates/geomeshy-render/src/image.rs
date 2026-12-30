//! Minimal RGB image: PNG I/O, Lanczos resize, Gaussian blur, lines and bitmap text.
//! Enough for contact sheets without Pillow or system fonts.

use std::io::{BufWriter, Read};
use std::path::Path;

/// RGB image with f64 channels in 0..1, row-major.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f64; 3]>,
}

impl Image {
    pub fn new(w: usize, h: usize, fill: [f64; 3]) -> Image {
        Image {
            w,
            h,
            px: vec![fill; w * h],
        }
    }

    /// From 0..255 color.
    pub fn new_u8(w: usize, h: usize, rgb: [u8; 3]) -> Image {
        Image::new(w, h, rgb.map(|c| c as f64 / 255.0))
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize) -> [f64; 3] {
        self.px[y * self.w + x]
    }
    #[inline]
    pub fn set(&mut self, x: usize, y: usize, c: [f64; 3]) {
        self.px[y * self.w + x] = c;
    }
    /// Set if inside the image.
    pub fn put(&mut self, x: i64, y: i64, c: [f64; 3]) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.set(x as usize, y as usize, c);
        }
    }

    pub fn to_rgb8(&self) -> Vec<u8> {
        self.px
            .iter()
            .flat_map(|p| p.map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8))
            .collect()
    }

    pub fn from_rgb8(w: usize, h: usize, data: &[u8]) -> Image {
        let px = data
            .chunks(3)
            .map(|c| {
                [
                    c[0] as f64 / 255.0,
                    c[1] as f64 / 255.0,
                    c[2] as f64 / 255.0,
                ]
            })
            .collect();
        Image { w, h, px }
    }

    /// Quantize to 8 bits like a PIL round-trip (truncation, like numpy `astype(uint8)`).
    pub fn quantized(&self) -> Image {
        Image::from_rgb8(self.w, self.h, &self.to_rgb8())
    }

    pub fn encode_png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(BufWriter::new(&mut out), self.w as u32, self.h as u32);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_compression(png::Compression::Default);
            let mut wr = enc.write_header().expect("png header");
            wr.write_image_data(&self.to_rgb8()).expect("png data");
        }
        out
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(d) = path.parent() {
            if !d.as_os_str().is_empty() {
                std::fs::create_dir_all(d)?;
            }
        }
        std::fs::write(path, self.encode_png())
    }

    /// Decode a PNG (any 8/16-bit color type) to RGB; see [`Image::load_cutout`] for alpha.
    pub fn decode_png(bytes: &[u8]) -> Result<Image, String> {
        Ok(Self::decode_png_alpha(bytes)?.0)
    }

    fn decode_png_alpha(bytes: &[u8]) -> Result<(Image, Option<Vec<u8>>), String> {
        let mut dec = png::Decoder::new(bytes);
        dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = dec.read_info().map_err(|e| e.to_string())?;
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
        let (w, h) = (info.width as usize, info.height as usize);
        let ch = info.color_type.samples();
        let data = &buf[..info.buffer_size()];
        let mut rgb = Vec::with_capacity(w * h * 3);
        for p in data.chunks(ch) {
            match ch {
                1 | 2 => rgb.extend([p[0]; 3]),
                _ => rgb.extend(&p[..3]),
            }
        }
        let alpha = (ch == 2 || ch == 4).then(|| data.chunks(ch).map(|p| p[ch - 1]).collect());
        Ok((Image::from_rgb8(w, h, &rgb), alpha))
    }

    /// A picture on white, and which pixels are solid when parts of it are transparent.
    pub fn load_cutout(path: &Path) -> Result<(Image, Option<Vec<bool>>), String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if !bytes.starts_with(b"\x89PNG") {
            return Ok((Image::load(path)?, None));
        }
        let (mut im, alpha) = Self::decode_png_alpha(&bytes)?;
        let Some(alpha) = alpha.filter(|a| a.iter().any(|&x| x < 128)) else {
            return Ok((im, None));
        };
        for (c, &a) in im.px.iter_mut().zip(&alpha) {
            let a = a as f64 / 255.0;
            *c = c.map(|x| x * a + 1.0 - a);
        }
        Ok((im, Some(alpha.into_iter().map(|a| a >= 128).collect())))
    }

    /// Decode a baseline or progressive JPEG to RGB.
    pub fn decode_jpeg(bytes: &[u8]) -> Result<Image, String> {
        let mut dec = jpeg_decoder::Decoder::new(bytes);
        let data = dec.decode().map_err(|e| e.to_string())?;
        let info = dec.info().ok_or("empty JPEG")?;
        let rgb: Vec<u8> = match info.pixel_format {
            jpeg_decoder::PixelFormat::RGB24 => data,
            jpeg_decoder::PixelFormat::L8 => data.iter().flat_map(|&x| [x; 3]).collect(),
            f => return Err(format!("JPEG format {f:?} is not supported; save it as RGB")),
        };
        Ok(Image::from_rgb8(info.width as usize, info.height as usize, &rgb))
    }

    /// PNG or JPEG, told apart by the content.
    pub fn load(path: &Path) -> Result<Image, String> {
        let mut bytes = Vec::new();
        std::fs::File::open(path)
            .and_then(|mut f| f.read_to_end(&mut bytes))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        match bytes.get(..4) {
            Some([0xff, 0xd8, ..]) => Image::decode_jpeg(&bytes),
            Some(b"RIFF") => Err("WebP is not supported; save it as PNG".into()),
            _ => Image::decode_png(&bytes),
        }
    }

    /// PIL "L" conversion (ITU-R 601-2 luma), 0..255.
    pub fn luma8(&self) -> Vec<u8> {
        self.to_rgb8()
            .chunks(3)
            .map(|c| ((c[0] as u32 * 299 + c[1] as u32 * 587 + c[2] as u32 * 114) / 1000) as u8)
            .collect()
    }

    pub fn paste(&mut self, src: &Image, x0: i64, y0: i64) {
        for y in 0..src.h {
            for x in 0..src.w {
                self.put(x0 + x as i64, y0 + y as i64, src.get(x, y));
            }
        }
    }

    pub fn crop(&self, x0: usize, y0: usize, w: usize, h: usize) -> Image {
        let mut o = Image::new(w, h, [0.0; 3]);
        for y in 0..h.min(self.h.saturating_sub(y0)) {
            for x in 0..w.min(self.w.saturating_sub(x0)) {
                o.set(x, y, self.get(x0 + x, y0 + y));
            }
        }
        o
    }

    /// Separable Lanczos-3 resampling (like PIL `Image.LANCZOS`).
    pub fn resize(&self, w: usize, h: usize) -> Image {
        if w == self.w && h == self.h {
            return self.clone();
        }
        let horiz = resample_axis(self, w, true);
        resample_axis(&horiz, h, false)
    }

    /// Gaussian blur with standard deviation `sigma` pixels.
    pub fn blur(&self, sigma: f64) -> Image {
        if sigma <= 0.0 {
            return self.clone();
        }
        let r = (sigma * 3.0).ceil() as i64;
        let k: Vec<f64> = (-r..=r)
            .map(|i| (-(i * i) as f64 / (2.0 * sigma * sigma)).exp())
            .collect();
        let s: f64 = k.iter().sum();
        let k: Vec<f64> = k.iter().map(|x| x / s).collect();
        // Black pixels add nothing: only rows and columns within reach of a lit one matter.
        let lit = |i: usize| self.px[i] != [0.0; 3];
        let rows: Vec<usize> = (0..self.h)
            .filter(|y| (y * self.w..(y + 1) * self.w).any(lit))
            .collect();
        let (Some(&y0), Some(&y1)) = (rows.first(), rows.last()) else {
            return self.clone();
        };
        let cols: Vec<usize> = (0..self.w)
            .filter(|x| rows.iter().any(|y| lit(y * self.w + x)))
            .collect();
        let reach = r as usize;
        let xs = cols[0].saturating_sub(reach)..(cols[cols.len() - 1] + reach + 1).min(self.w);
        let pass = |img: &Image, horizontal: bool, ys: std::ops::Range<usize>| {
            let mut o = Image::new(img.w, img.h, [0.0; 3]);
            for y in ys {
                for x in xs.clone() {
                    let mut acc = [0.0; 3];
                    for (i, kv) in k.iter().enumerate() {
                        let d = i as i64 - r;
                        let (sx, sy) = if horizontal {
                            ((x as i64 + d).clamp(0, img.w as i64 - 1) as usize, y)
                        } else {
                            (x, (y as i64 + d).clamp(0, img.h as i64 - 1) as usize)
                        };
                        let p = img.px[sy * img.w + sx];
                        for c in 0..3 {
                            acc[c] += p[c] * kv;
                        }
                    }
                    o.px[y * img.w + x] = acc;
                }
            }
            o
        };
        let tall = y0.saturating_sub(reach)..(y1 + reach + 1).min(self.h);
        pass(&pass(self, true, y0..y1 + 1), false, tall)
    }

    /// Thick line between two points (round caps).
    pub fn line(&mut self, a: (f64, f64), b: (f64, f64), color: [f64; 3], width: f64) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let steps = (dx.abs().max(dy.abs()).ceil() as usize).max(1);
        let r = (width / 2.0).max(0.5);
        for s in 0..=steps {
            let t = s as f64 / steps as f64;
            let (cx, cy) = (a.0 + dx * t, a.1 + dy * t);
            let ri = r.ceil() as i64;
            for oy in -ri..=ri {
                for ox in -ri..=ri {
                    let (px, py) = ((cx + ox as f64).floor(), (cy + oy as f64).floor());
                    if (px + 0.5 - cx).powi(2) + (py + 0.5 - cy).powi(2) <= r * r {
                        self.put(px as i64, py as i64, color);
                    }
                }
            }
        }
    }

    /// Draw text with the embedded 8x8 font, anti-aliased by area coverage.
    /// `size` is the line height in pixels (cap height is about 0.7 of it).
    /// `anchor`: "la" (left, top), "ra" (right, top), "ma" (middle, top), "rm" (right, middle).
    pub fn text(&mut self, x: f64, y: f64, s: &str, color: [f64; 3], size: f64, anchor: &str) {
        let scale = size / 11.0;
        let adv = 7.0 * scale;
        let width = s.chars().count() as f64 * adv;
        let x0 = match anchor.as_bytes().first() {
            Some(b'r') => x - width,
            Some(b'm') => x - width / 2.0,
            _ => x,
        };
        let top = y + 1.5 * scale;
        let y0 = if anchor.as_bytes().get(1) == Some(&b'm') {
            top - 4.0 * scale
        } else {
            top
        };
        for (i, ch) in s.chars().enumerate() {
            let g = glyph(ch);
            let gx = x0 + i as f64 * adv;
            let (px0, py0) = (gx.floor() as i64, y0.floor() as i64);
            let (px1, py1) = (
                (gx + 8.0 * scale).ceil() as i64,
                (y0 + 8.0 * scale).ceil() as i64,
            );
            for py in py0..py1 {
                for px in px0..px1 {
                    // footprint of this pixel in glyph cells
                    let (u0, u1) = ((px as f64 - gx) / scale, (px as f64 + 1.0 - gx) / scale);
                    let (v0, v1) = ((py as f64 - y0) / scale, (py as f64 + 1.0 - y0) / scale);
                    let mut cov = 0.0;
                    for gy in (v0.floor().max(0.0) as usize)..(v1.ceil().min(8.0) as usize) {
                        let oy = (v1.min(gy as f64 + 1.0) - v0.max(gy as f64)).max(0.0);
                        for gxx in (u0.floor().max(0.0) as usize)..(u1.ceil().min(8.0) as usize) {
                            if (g[gy] >> gxx) & 1 == 1 {
                                cov +=
                                    oy * (u1.min(gxx as f64 + 1.0) - u0.max(gxx as f64)).max(0.0);
                            }
                        }
                    }
                    let a = (cov / ((u1 - u0) * (v1 - v0))).clamp(0.0, 1.0);
                    if a > 0.0
                        && px >= 0
                        && py >= 0
                        && (px as usize) < self.w
                        && (py as usize) < self.h
                    {
                        let b = self.get(px as usize, py as usize);
                        self.set(
                            px as usize,
                            py as usize,
                            [0, 1, 2].map(|c| b[c] * (1.0 - a) + color[c] * a),
                        );
                    }
                }
            }
        }
    }
}

fn glyph(ch: char) -> [u8; 8] {
    use font8x8::legacy::{BASIC_LEGACY, LATIN_LEGACY};
    let c = ch as u32;
    match c {
        0..=127 => BASIC_LEGACY[c as usize],
        0xA0..=0xFF => LATIN_LEGACY[(c - 0xA0) as usize],
        0x2014 | 0x2013 => BASIC_LEGACY[b'-' as usize],
        _ => BASIC_LEGACY[b'?' as usize],
    }
}

fn lanczos(x: f64) -> f64 {
    let x = x.abs();
    if x < 1e-12 {
        1.0
    } else if x < 3.0 {
        let px = std::f64::consts::PI * x;
        3.0 * px.sin() * (px / 3.0).sin() / (px * px)
    } else {
        0.0
    }
}

fn resample_axis(src: &Image, out_len: usize, horizontal: bool) -> Image {
    let in_len = if horizontal { src.w } else { src.h };
    let scale = in_len as f64 / out_len as f64;
    let fscale = scale.max(1.0);
    let support = 3.0 * fscale;
    let (ow, oh) = if horizontal {
        (out_len, src.h)
    } else {
        (src.w, out_len)
    };
    let mut out = Image::new(ow, oh, [0.0; 3]);
    for o in 0..out_len {
        let center = (o as f64 + 0.5) * scale;
        let lo = ((center - support).floor().max(0.0)) as usize;
        let hi = ((center + support).ceil() as usize).min(in_len);
        let ws: Vec<(usize, f64)> = (lo..hi)
            .map(|i| (i, lanczos((i as f64 + 0.5 - center) / fscale)))
            .collect();
        let total: f64 = ws.iter().map(|w| w.1).sum();
        let other = if horizontal { src.h } else { src.w };
        for k in 0..other {
            let mut acc = [0.0; 3];
            for &(i, w) in &ws {
                let p = if horizontal {
                    src.get(i, k)
                } else {
                    src.get(k, i)
                };
                for c in 0..3 {
                    acc[c] += p[c] * w;
                }
            }
            let v = acc.map(|a| (a / total).clamp(0.0, 1.0));
            if horizontal {
                out.set(o, k, v);
            } else {
                out.set(k, o, v);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_roundtrip() {
        let mut im = Image::new(5, 3, [0.2, 0.4, 0.6]);
        im.set(1, 1, [1.0, 0.0, 0.0]);
        let back = Image::decode_png(&im.encode_png()).unwrap();
        assert_eq!(back, im.quantized());
    }

    #[test]
    fn resize_keeps_flat_color() {
        let im = Image::new(40, 20, [0.5, 0.25, 0.75]);
        let r = im.resize(10, 5);
        for p in &r.px {
            assert!((p[0] - 0.5).abs() < 1e-9 && (p[2] - 0.75).abs() < 1e-9);
        }
    }

    #[test]
    fn text_draws_pixels() {
        let mut im = Image::new(100, 20, [0.0; 3]);
        im.text(2.0, 2.0, "Ação 1.5 m", [1.0; 3], 14.0, "la");
        assert!(im.px.iter().filter(|p| p[0] > 0.5).count() > 50);
    }
}
