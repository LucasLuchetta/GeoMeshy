//! Light from a photographed surrounding: a Radiance `.hdr` picture of every direction.
//!
//! Each texel is split in two. Bounced rays see the part below a limit; what is above it, the sun
//! or a lamp, is aimed at on purpose, or it would only be found by luck and leave bright dots.
use std::path::Path;

use super::{Rand, V};

const LARGEST: usize = 2048;

/// A map with the width twice the height: middle of the picture is -Z, top is up.
pub struct Hdri {
    w: usize,
    h: usize,
    low: Vec<V>,
    high: Vec<V>,
    /// Running sums of the light above the limit: of the rows, then along each row.
    rows: Vec<f64>,
    cols: Vec<f32>,
    /// Light on a level floor, divided by pi: from the part below the limit, and from the rest.
    pub(super) floor: (V, V),
}

impl std::fmt::Debug for Hdri {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Hdri({} x {})", self.w, self.h)
    }
}

fn lum(c: V) -> f32 {
    c.dot(V(0.2126, 0.7152, 0.0722))
}

/// Width, height and linear pixels of a Radiance picture.
fn decode(bytes: &[u8]) -> Result<(usize, usize, Vec<V>), String> {
    let bad = |m: &str| format!("hdri: {m}");
    if !bytes.starts_with(b"#?") {
        return Err(bad("expected a Radiance .hdr file"));
    }
    let mut at = 0;
    let mut line = || -> Result<String, String> {
        let rest = bytes.get(at..).unwrap_or_default();
        let n = rest.iter().take(4096).position(|b| *b == b'\n').ok_or_else(|| bad("the header does not end"))?;
        at += n + 1;
        Ok(String::from_utf8_lossy(&rest[..n]).trim().to_string())
    };
    loop {
        let l = line()?;
        if l.is_empty() {
            break;
        }
        if l.strip_prefix("FORMAT=").is_some_and(|f| f != "32-bit_rle_rgbe") {
            return Err(bad("only the format 32-bit_rle_rgbe is read"));
        }
    }
    let size = line()?;
    let (w, h) = match size.split_whitespace().collect::<Vec<_>>()[..] {
        ["-Y", h, "+X", w] => (w.parse::<usize>().ok(), h.parse::<usize>().ok()),
        _ => return Err(bad("only pictures stored from the top left are read (-Y H +X W)")),
    };
    let (Some(w), Some(h)) = (w, h) else { return Err(bad("bad size")) };
    if !(8..=16384).contains(&w) || !(4..=8192).contains(&h) || w != 2 * h {
        return Err(bad(&format!("the picture is {w} x {h}; a full surrounding is twice as wide as high, up to 16384 x 8192")));
    }
    let mut rest = &bytes[at..];
    let mut take = |n: usize| -> Result<&[u8], String> {
        if rest.len() < n {
            return Err(bad("the file is cut off"));
        }
        let (a, b) = rest.split_at(n);
        rest = b;
        Ok(a)
    };
    let mut out = Vec::new();
    let mut row = vec![0u8; w * 4];
    for _ in 0..h {
        let head: [u8; 4] = take(4)?.try_into().map_err(|_| bad("the file is cut off"))?;
        if head[0] == 2 && head[1] == 2 && head[2] < 128 {
            if (usize::from(head[2]) << 8 | usize::from(head[3])) != w {
                return Err(bad("a row has another length"));
            }
            // Each channel on its own, in runs.
            for c in 0..4 {
                let mut x = 0;
                while x < w {
                    let n = usize::from(take(1)?[0]);
                    let (len, run) = if n > 128 { (n - 128, true) } else { (n, false) };
                    if len == 0 || x + len > w {
                        return Err(bad("a run leaves its row"));
                    }
                    let data = take(if run { 1 } else { len })?;
                    (0..len).for_each(|k| row[(x + k) * 4 + c] = data[if run { 0 } else { k }]);
                    x += len;
                }
            }
        } else {
            if head[0] == 1 && head[1] == 1 && head[2] == 1 {
                return Err(bad("the old run-length form is not read; save the file again"));
            }
            row[..4].copy_from_slice(&head);
            row[4..].copy_from_slice(take(w * 4 - 4)?);
        }
        out.extend(row.chunks_exact(4).map(|p| {
            let k = if p[3] == 0 { 0.0 } else { 2f32.powi(i32::from(p[3]) - 136) };
            V((f32::from(p[0]) + 0.5) * k, (f32::from(p[1]) + 0.5) * k, (f32::from(p[2]) + 0.5) * k)
        }));
    }
    Ok((w, h, out))
}

impl Hdri {
    pub fn load(path: &Path) -> Result<Hdri, String> {
        Hdri::decode(&std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn decode(bytes: &[u8]) -> Result<Hdri, String> {
        let (mut w, mut h, mut px) = decode(bytes)?;
        while w > LARGEST {
            // Averages of four keep the light of a small sun.
            let (a, b) = (w / 2, h / 2);
            px = (0..a * b).map(|i| {
                let k = i / a * 2 * w + i % a * 2;
                (px[k] + px[k + 1] + px[k + w] + px[k + w + 1]) * 0.25
            }).collect();
            (w, h) = (a, b);
        }
        // Solid angle of a texel of each row.
        let angle: Vec<f64> = (0..h)
            .map(|y| {
                let edge = |y: usize| (y as f64 / h as f64 * std::f64::consts::PI).cos();
                (edge(y) - edge(y + 1)) * std::f64::consts::TAU / w as f64
            })
            .collect();
        let mean = |top: f64| px.iter().enumerate().map(|(i, c)| f64::from(lum(*c)).min(top) * angle[i / w]).sum::<f64>() / (4.0 * std::f64::consts::PI);
        // The sun may hold most of the light, so the mean is taken again without it.
        let limit = 4.0 * mean(4.0 * mean(f64::MAX));
        if limit.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) || !limit.is_finite() {
            return Err("hdri: the picture is black".into());
        }
        let low: Vec<V> = px.iter().map(|c| *c * (limit as f32 / lum(*c).max(1e-30)).min(1.0)).collect();
        let high: Vec<V> = px.iter().zip(&low).map(|(c, l)| *c - *l).collect();
        let (mut rows, mut cols, mut all) = (Vec::with_capacity(h), Vec::with_capacity(w * h), 0.0);
        for y in 0..h {
            let mut sum = 0.0f64;
            let from = cols.len();
            for x in 0..w {
                sum += f64::from(lum(high[y * w + x]).max(0.0));
                cols.push(sum as f32);
            }
            cols[from..].iter_mut().for_each(|c| *c /= sum.max(1e-30) as f32);
            all += sum * angle[y];
            rows.push(all);
        }
        let onto = |l: &[V]| {
            let mut e = [0.0f64; 3];
            for (i, c) in l.iter().enumerate().take(w * h / 2) {
                let k = angle[i / w] * (((i / w) as f64 + 0.5) * std::f64::consts::PI / h as f64).cos() / std::f64::consts::PI;
                (e[0], e[1], e[2]) = (e[0] + f64::from(c.0) * k, e[1] + f64::from(c.1) * k, e[2] + f64::from(c.2) * k);
            }
            V(e[0] as f32, e[1] as f32, e[2] as f32)
        };
        let floor = (onto(&low), onto(&high));
        Ok(Hdri { w, h, low, high, rows, cols, floor })
    }

    /// Brightness that makes a level floor as light as `want`.
    pub(super) fn fit(&self, want: V) -> f32 {
        let e = lum(self.floor.0 + self.floor.1);
        // Light from below only: compare the whole surrounding.
        let mean = self.low.iter().map(|c| lum(*c)).sum::<f32>() / self.low.len() as f32;
        lum(want) / e.max(mean * 0.25).max(1e-20)
    }

    fn look(&self, map: &[V], d: V) -> V {
        let u = (d.0.atan2(-d.2) / std::f32::consts::TAU + 0.5) * self.w as f32 - 0.5;
        let v = d.1.clamp(-1.0, 1.0).acos() / std::f32::consts::PI * self.h as f32 - 0.5;
        let (fu, fv) = (u - u.floor(), v - v.floor());
        let get = |x: f32, y: f32| map[y.clamp(0.0, (self.h - 1) as f32) as usize * self.w + (x as i64).rem_euclid(self.w as i64) as usize];
        let (x, y) = (u.floor(), v.floor());
        get(x, y).mix(get(x + 1.0, y), fu).mix(get(x, y + 1.0).mix(get(x + 1.0, y + 1.0), fu), fv)
    }

    /// Light from a direction, below the limit.
    pub(super) fn soft(&self, d: V) -> V {
        self.look(&self.low, d)
    }

    /// Everything that comes from a direction, for a visible background.
    pub(super) fn whole(&self, d: V) -> V {
        self.look(&self.low, d) + self.look(&self.high, d)
    }

    /// A direction towards the light above the limit, and its color over the chance to pick it.
    pub(super) fn aim(&self, r: &mut Rand) -> Option<(V, V)> {
        let all = *self.rows.last()?;
        if all <= 0.0 {
            return None;
        }
        let pick = f64::from(r.f()) * all;
        let y = self.rows.partition_point(|s| *s <= pick).min(self.h - 1);
        let row = &self.cols[y * self.w..(y + 1) * self.w];
        let at = r.f();
        let x = row.partition_point(|s| *s <= at).min(self.w - 1);
        let c = self.high[y * self.w + x];
        let l = lum(c);
        if l <= 0.0 {
            return None;
        }
        let a = ((x as f32 + r.f()) / self.w as f32 - 0.5) * std::f32::consts::TAU;
        let b = (y as f32 + r.f()) / self.h as f32 * std::f32::consts::PI;
        Some((V(a.sin() * b.sin(), b.cos(), -a.cos() * b.sin()), c * (all as f32 / l)))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Even light everywhere, and a sun of 4 x 4 texels in the row and column given.
    pub fn map(even: u8, sun: Option<(usize, usize)>, packed: bool) -> Vec<u8> {
        let (w, h) = (128usize, 64usize);
        let mut out = format!("#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y {h} +X {w}\n").into_bytes();
        for y in 0..h {
            let row: Vec<[u8; 4]> = (0..w)
                .map(|x| match sun {
                    Some((sx, sy)) if x.abs_diff(sx) < 2 && y.abs_diff(sy) < 2 => [255, 255, 255, 138],
                    _ => [even, even, even, 128],
                })
                .collect();
            if packed {
                out.extend([2, 2, 0, w as u8]);
                for c in 0..4 {
                    for part in row.chunks(16) {
                        if part.iter().all(|p| p[c] == part[0][c]) {
                            out.extend([128 + 16, part[0][c]]);
                        } else {
                            out.push(16);
                            out.extend(part.iter().map(|p| p[c]));
                        }
                    }
                }
            } else {
                out.extend(row.concat());
            }
        }
        out
    }

    #[test]
    fn reads_both_forms_and_splits_the_sun() {
        let (a, b) = (decode(&map(128, Some((30, 20)), true)).unwrap(), decode(&map(128, Some((30, 20)), false)).unwrap());
        assert_eq!(a, b);
        assert!((a.2[0].0 - 0.5).abs() < 0.01 && a.2[20 * 128 + 30].0 > 900.0);
        let m = Hdri::decode(&map(128, Some((30, 20)), true)).unwrap();
        let mut r = Rand::new(1, 2, 3);
        let mut sum = V::default();
        for _ in 0..4000 {
            let (d, c) = m.aim(&mut r).unwrap();
            // Every pick is the sun, and it is there in the picture.
            assert!((d.len() - 1.0).abs() < 1e-4 && m.whole(d).0 > 100.0, "{d:?}");
            sum = sum + c * (d.1.max(0.0) / std::f32::consts::PI / 4000.0);
        }
        // What the picks bring to a floor is what the picture holds.
        assert!((sum.0 / m.floor.1 .0 - 1.0).abs() < 0.02, "{sum:?} {:?}", m.floor);
        let flat = Hdri::decode(&map(128, None, true)).unwrap();
        assert!(flat.aim(&mut r).is_none() && (flat.floor.0 .0 - 0.5).abs() < 0.01, "{:?}", flat.floor);
    }

    #[test]
    fn broken_files_are_errors() {
        let ok = map(128, Some((30, 20)), true);
        assert!(Hdri::decode(b"\x89PNG").unwrap_err().contains("Radiance"));
        assert!(Hdri::decode(&map(0, None, true)[..200]).unwrap_err().contains("cut off"));
        for n in (0..ok.len()).step_by(97) {
            assert!(Hdri::decode(&ok[..n]).is_err());
        }
        assert!(Hdri::decode(b"#?RADIANCE\n\n-Y 10 +X 90\n").unwrap_err().contains("twice"));
    }
}
