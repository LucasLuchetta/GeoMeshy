//! Finished anime pictures from `const STAGE`: perspective camera, colored lights, a night
//! sky with aurora, a wet floor that mirrors the scene, fog, sparks and bloom. CPU only.

use crate::{anime::{self, Smooth}, basis, fire::{self, Fire}, each, layer_mask, mat_t, pairs, raster, scale_rgb, share, tweak, Image};
use geomeshy_core::{Mat3, Rgb, Vec3};
use geomeshy_mesh::Mesh;
use serde_json::Value;

struct Curtain {
    color: Rgb,
    tip: Rgb,
    /// Azimuth of the middle, half width, base elevation and height, in degrees.
    at: f64,
    width: f64,
    base: f64,
    height: f64,
    power: f64,
    seed: f64,
}
struct Rim {
    dir: Vec3,
    color: Rgb,
}
struct Lamp {
    at: Vec3,
    color: Rgb,
    reach: f64,
}

/// Everything `STAGE` declares. See docs/stage.md.
pub struct Stage {
    pub size: (usize, usize),
    /// Seconds; moves the sparks, the ripples and the aurora.
    time: f64,
    from: Vec3,
    to: Vec3,
    fov: f64,
    key: Vec3,
    key_color: Rgb,
    ambient: Rgb,
    rims: Vec<Rim>,
    lamps: Vec<Lamp>,
    fires: Vec<Fire>,
    top: Rgb,
    horizon: Rgb,
    stars: f64,
    aurora: Vec<Curtain>,
    /// Color, power, size and seed of drifting smoke.
    smoke: (Rgb, f64, f64, f64),
    eclipse: Option<Eclipse>,
    floor: Rgb,
    mirror: f64,
    ripple: f64,
    cracks: Option<(Rgb, f64, f64, Vec3, f64)>,
    fog: (Rgb, f64, f64),
    sparks: (usize, Rgb, f64, Vec3, Vec3, u64),
    bloom: f64,
    blur: (f64, f64),
    vignette: f64,
    line: f64,
    /// Shadows and the mirrored picture at half their size: for previews and quick films.
    pub draft: bool,
}

/// Reads one map and names the keys it does not know.
struct Fields<'a>(&'static str, &'a Value);

impl<'a> Fields<'a> {
    fn new(name: &'static str, v: &'a Value, keys: &[&str]) -> Result<Self, String> {
        let m = v.as_object().ok_or(format!("{name} must be a map"))?;
        match m.keys().find(|k| !keys.contains(&k.as_str())) {
            Some(k) => Err(format!("{name}: unknown key \"{k}\"; use {}", keys.join(", "))),
            None => Ok(Fields(name, v)),
        }
    }
    fn num(&self, k: &str, default: f64) -> Result<f64, String> {
        match self.1.get(k) {
            None => Ok(default),
            Some(v) => v.as_f64().filter(|x| x.is_finite()).ok_or(format!("{}.{k} must be a number", self.0)),
        }
    }
    fn list(&self, k: &str, default: [f64; 3]) -> Result<[f64; 3], String> {
        let bad = || format!("{}.{k} must be [x, y, z]", self.0);
        match self.1.get(k) {
            None => Ok(default),
            Some(v) => {
                let a: Vec<f64> = v.as_array().ok_or_else(bad)?.iter().filter_map(Value::as_f64).collect();
                <[f64; 3]>::try_from(a).map_err(|_| bad())
            }
        }
    }
    fn color(&self, k: &str, default: Rgb) -> Result<Rgb, String> {
        match self.1.get(k).and_then(Value::as_i64) {
            Some(c) if (0..=0xffffff).contains(&c) => Ok([16, 8, 0].map(|s| ((c >> s) & 255) as f64 / 255.0)),
            Some(_) => Err(format!("{}.{k} must be 0xRRGGBB or [r, g, b]", self.0)),
            None => self.list(k, default),
        }
    }
    fn point(&self, k: &str, default: [f64; 3]) -> Result<Vec3, String> {
        self.list(k, default).map(|[x, y, z]| Vec3::new(x, y, z))
    }
    fn each<T>(&self, k: &str, f: impl Fn(&Value) -> Result<T, String>) -> Result<Vec<T>, String> {
        match self.1.get(k) {
            None => Ok(Vec::new()),
            Some(v) => v.as_array().ok_or(format!("{}.{k} must be a list", self.0))?.iter().map(f).collect(),
        }
    }
}

impl Stage {
    pub fn parse(v: &Value) -> Result<Stage, String> {
        let none = Value::Object(Default::default());
        let s = Fields::new(
            "STAGE",
            v,
            &["size", "time", "camera", "key", "ambient", "rims", "lamps", "fires", "sky", "floor", "fog", "sparks", "post"],
        )?;
        let part = |k: &str| v.get(k).unwrap_or(&none);
        let size = match v.get("size") {
            None => (1200, 1600),
            Some(x) => {
                let a: Vec<u64> = x.as_array().into_iter().flatten().filter_map(Value::as_u64).collect();
                match a[..] {
                    [w, h] if (16..=4096).contains(&w) && (16..=4096).contains(&h) => (w as usize, h as usize),
                    _ => return Err("STAGE.size must be [width, height], 16 to 4096".into()),
                }
            }
        };
        let c = Fields::new("STAGE.camera", part("camera"), &["from", "to", "fov"])?;
        let k = Fields::new("STAGE.key", part("key"), &["dir", "color", "power"])?;
        let sky = Fields::new("STAGE.sky", part("sky"), &["top", "horizon", "stars", "smoke", "eclipse", "aurora"])?;
        let f = Fields::new("STAGE.floor", part("floor"), &["color", "mirror", "ripple", "cracks"])?;
        let fog = Fields::new("STAGE.fog", part("fog"), &["color", "near", "far"])?;
        let e = Fields::new("STAGE.sparks", part("sparks"), &["count", "color", "size", "low", "high", "seed"])?;
        let p = Fields::new("STAGE.post", part("post"), &["bloom", "blur", "focus", "vignette", "line"])?;
        let cracks = match part("floor").get("cracks") {
            None => None,
            Some(v) => {
                let c = Fields::new("STAGE.floor.cracks", v, &["color", "cell", "width", "at", "reach"])?;
                Some((
                    c.color("color", [1.0, 0.4, 0.1])?,
                    c.num("cell", 0.8)?.max(0.01),
                    c.num("width", 0.01)?.max(1e-4),
                    c.point("at", [0.0; 3])?,
                    c.num("reach", 3.0)?.max(0.01),
                ))
            }
        };
        let out = Stage {
            size,
            time: s.num("time", 0.0)?,
            from: c.point("from", [0.0, 1.0, 5.0])?,
            to: c.point("to", [0.0, 1.0, 0.0])?,
            fov: c.num("fov", 28.0)?,
            key: k.point("dir", [-0.4, 0.7, 0.8])?,
            key_color: scale_rgb(k.color("color", [1.0; 3])?, k.num("power", 1.0)?),
            ambient: s.color("ambient", [0.6, 0.6, 0.7])?,
            rims: s.each("rims", |v| {
                let r = Fields::new("STAGE.rims", v, &["dir", "color", "power"])?;
                Ok(Rim {
                    dir: r.point("dir", [1.0, 0.3, -0.6])?.normalize(),
                    color: scale_rgb(r.color("color", [1.0; 3])?, r.num("power", 1.0)?),
                })
            })?,
            lamps: s.each("lamps", |v| {
                let r = Fields::new("STAGE.lamps", v, &["at", "color", "power", "reach"])?;
                Ok(Lamp {
                    at: r.point("at", [0.0; 3])?,
                    color: scale_rgb(r.color("color", [1.0; 3])?, r.num("power", 1.0)?),
                    reach: r.num("reach", 1.0)?.max(1e-3),
                })
            })?,
            fires: s.each("fires", |v| {
                let r = Fields::new("STAGE.fires", v, &["on", "core", "color", "tip", "power", "light", "height", "width", "speed", "lick", "sparks", "seed"])?;
                Ok(Fire {
                    on: v.get("on").and_then(Value::as_str).filter(|n| !n.is_empty()).ok_or("STAGE.fires needs on, the name of the part that burns")?.to_string(),
                    core: r.color("core", [1.0, 0.88, 0.46])?,
                    color: r.color("color", [1.0, 0.42, 0.05])?,
                    tip: r.color("tip", [0.82, 0.08, 0.02])?,
                    power: r.num("power", 1.0)?.max(0.0),
                    light: r.num("light", 1.0)?.max(0.0),
                    height: r.num("height", 1.0)?.max(0.05),
                    width: r.num("width", 1.0)?.max(0.05),
                    speed: r.num("speed", 1.0)?.max(0.0),
                    lick: r.num("lick", 1.0)?.clamp(0.2, 5.0),
                    sparks: r.num("sparks", 10.0)?.clamp(0.0, 500.0) as usize,
                    seed: r.num("seed", 1.0)?.abs().min(1e9) as u64,
                })
            })?,
            top: sky.color("top", [0.03, 0.03, 0.08])?,
            horizon: sky.color("horizon", [0.16, 0.12, 0.24])?,
            stars: sky.num("stars", 0.0)?,
            smoke: {
                let c = Fields::new("STAGE.sky.smoke", part("sky").get("smoke").unwrap_or(&none), &["color", "power", "size", "seed"])?;
                (c.color("color", [0.5, 0.2, 0.15])?, c.num("power", 0.0)?, c.num("size", 1.0)?.max(0.05), c.num("seed", 1.0)?)
            },
            eclipse: match part("sky").get("eclipse") {
                None => None,
                Some(v) => {
                    let e = Fields::new("STAGE.sky.eclipse", v, &["at", "size", "color", "disk", "power"])?;
                    let place = v.get("at").map_or(Some(vec![0.0, 10.0]), |a| a.as_array()?.iter().map(Value::as_f64).collect());
                    let Some([az, el]) = place.as_deref().and_then(|a| <[f64; 2]>::try_from(a).ok()) else {
                        return Err("STAGE.sky.eclipse.at must be [azimuth, elevation] in degrees".into());
                    };
                    Some(Eclipse {
                        at: (az, el),
                        size: e.num("size", 3.0)?.max(0.1),
                        color: e.color("color", [1.0, 0.62, 0.30])?,
                        disk: e.color("disk", [0.02, 0.01, 0.02])?,
                        power: e.num("power", 1.0)?,
                    })
                }
            },
            aurora: sky.each("aurora", |v| {
                let keys = ["color", "tip", "at", "width", "base", "height", "power", "seed"];
                let r = Fields::new("STAGE.sky.aurora", v, &keys)?;
                Ok(Curtain {
                    color: r.color("color", [0.2, 0.9, 0.6])?,
                    tip: r.color("tip", [0.4, 0.2, 0.8])?,
                    at: r.num("at", 0.0)?,
                    width: r.num("width", 40.0)?.max(1.0),
                    base: r.num("base", 12.0)?,
                    height: r.num("height", 25.0)?.max(0.5),
                    power: r.num("power", 1.0)?,
                    seed: r.num("seed", 1.0)?,
                })
            })?,
            floor: f.color("color", [0.05, 0.05, 0.07])?,
            mirror: f.num("mirror", 0.4)?.clamp(0.0, 1.0),
            ripple: f.num("ripple", 0.3)?.clamp(0.0, 4.0),
            cracks,
            fog: (fog.color("color", [0.1, 0.1, 0.18])?, fog.num("near", 6.0)?, fog.num("far", 40.0)?.max(0.1)),
            sparks: (
                e.num("count", 0.0)?.clamp(0.0, 5000.0) as usize,
                e.color("color", [1.0, 0.6, 0.2])?,
                e.num("size", 0.006)?.max(1e-5),
                e.point("low", [-2.0, 0.0, -2.0])?,
                e.point("high", [2.0, 2.5, 1.0])?,
                e.num("seed", 1.0)?.abs() as u64,
            ),
            bloom: p.num("bloom", 0.6)?.max(0.0),
            blur: (p.num("blur", 0.0)?.max(0.0), p.num("focus", 8.0)?),
            vignette: p.num("vignette", 0.25)?.clamp(0.0, 1.0),
            line: p.num("line", 1.4)?.clamp(0.0, 4.0),
            draft: false,
        };
        if !(5.0..=120.0).contains(&out.fov) {
            return Err("STAGE.camera.fov must be from 5 to 120 degrees".into());
        }
        if (out.from - out.to).length() < 1e-6 || out.key.length() < 1e-9 {
            return Err("STAGE: camera.from and camera.to must differ and key.dir needs a length".into());
        }
        if out.from.y <= 0.0 {
            return Err("STAGE.camera.from must be above the floor, y > 0".into());
        }
        Ok(out)
    }
}

fn step(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
// Written out: `map` over an array is not always inlined, and these run hundreds of times per pixel.
#[inline]
fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
#[inline]
fn add(a: Rgb, b: Rgb, k: f64) -> Rgb {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn hash(x: i64, y: i64, s: u64) -> f64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ s.wrapping_mul(0x1656_67B1_9E37_79F9);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((h ^ (h >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}
fn noise(x: f64, y: f64, s: u64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (step(0.0, 1.0, x - i), step(0.0, 1.0, y - j));
    let at = |a: i64, b: i64| hash(i as i64 + a, j as i64 + b, s);
    let (p, q) = (at(0, 0) + (at(1, 0) - at(0, 0)) * u, at(0, 1) + (at(1, 1) - at(0, 1)) * u);
    p + (q - p) * v
}
fn cloudy(x: f64, y: f64, s: u64) -> f64 {
    (0..4).map(|o| noise(x * (1 << o) as f64, y * (1 << o) as f64, s + o) * 0.5333 / (1 << o) as f64).sum()
}
/// Distance to the nearest border between random cells of size 1, and a value of the border.
fn border(x: f64, y: f64, s: u64) -> (f64, f64) {
    let (i, j) = (x.floor() as i64, y.floor() as i64);
    let mut best = [(f64::MAX, 0.0, 0.0, (0, 0)); 2];
    for a in -2..=2 {
        for b in -2..=2 {
            let (p, q) = (i + a, j + b);
            let (cx, cy) = (p as f64 + hash(p, q, s), q as f64 + hash(p, q, s + 1));
            let d = (cx - x) * (cx - x) + (cy - y) * (cy - y);
            if d < best[0].0 {
                best[1] = best[0];
                best[0] = (d, cx, cy, (p, q));
            } else if d < best[1].0 {
                best[1] = (d, cx, cy, (p, q));
            }
        }
    }
    let [a, b] = best;
    let value = |(p, q)| hash(p, q, s + 2);
    let (dx, dy) = (b.1 - a.1, b.2 - a.2);
    let l = dx.hypot(dy).max(1e-9);
    ((((a.1 + b.1) * 0.5 - x) * dx + ((a.2 + b.2) * 0.5 - y) * dy) / l, (value(a.3) + value(b.3)).fract())
}

/// Gaussian blur of a linear buffer. Empty rows and margins cost nothing: light is rare.
fn soften<const N: usize>(px: &[[f64; N]], w: usize, h: usize, sigma: f64) -> Vec<[f64; N]> {
    if sigma < 0.2 {
        return px.to_vec();
    }
    let r = (sigma * 2.6).ceil() as usize;
    let k: Vec<f64> = (0..=2 * r).map(|i| (-0.5 * ((i as f64 - r as f64) / sigma).powi(2)).exp()).collect();
    let sum: f64 = k.iter().sum();
    let k: Vec<f64> = k.iter().map(|g| g / sum).collect();
    let more = |c: &mut [f64; N], p: &[f64; N], g: f64| c.iter_mut().zip(p).for_each(|(c, p)| *c += p * g);
    // Columns that the blur of each row can reach, `from..to`.
    let reach: Vec<(usize, usize)> = px.chunks(w.max(1)).map(|row| {
        let lit = |p: &[f64; N]| p.iter().any(|x| *x != 0.0);
        match (row.iter().position(lit), row.iter().rposition(lit)) {
            (Some(a), Some(b)) => (a.saturating_sub(r), (b + r + 1).min(w)),
            _ => (0, 0),
        }
    }).collect();
    let mut across = vec![[0.0; N]; w * h];
    share(across.chunks_mut(w.max(1)), |y, out| {
        let (from, to) = reach[y];
        if from == to {
            return;
        }
        // Pixels past the edge repeat the last one.
        let src = &px[y * w..(y + 1) * w];
        let mut long = vec![src[0]; w + 2 * r];
        long[r..r + w].copy_from_slice(src);
        long[r + w..].fill(src[w - 1]);
        for (x, c) in out.iter_mut().enumerate().take(to).skip(from) {
            for (p, g) in long[x..=x + 2 * r].iter().zip(&k) {
                more(c, p, *g);
            }
        }
    });
    let mut out = vec![[0.0; N]; w * h];
    share(out.chunks_mut(w.max(1)), |y, out| {
        for (q, g) in k.iter().enumerate() {
            let j = (y + q).saturating_sub(r).min(h - 1);
            let (from, to) = reach[j];
            for (c, p) in out[from..to].iter_mut().zip(&across[j * w + from..j * w + to]) {
                more(c, p, *g);
            }
        }
    });
    out
}
/// Blur of any width: large ones work on a smaller copy.
fn wide<const N: usize>(px: &[[f64; N]], w: usize, h: usize, sigma: f64) -> Vec<[f64; N]> {
    let k = (sigma / 3.0).floor().clamp(1.0, 16.0) as usize;
    if k == 1 {
        return soften(px, w, h, sigma);
    }
    let (sw, sh) = (w.div_ceil(k), h.div_ceil(k));
    let mut small = vec![[0.0; N]; sw * sh];
    tweak(&mut small, |i, out| {
        let (x, y) = (i % sw * k, i / sw * k);
        let (x1, y1) = ((x + k).min(w), (y + k).min(h));
        let mut c = [0.0; N];
        for b in y..y1 {
            for p in &px[b * w + x..b * w + x1] {
                c.iter_mut().zip(p).for_each(|(c, p)| *c += p);
            }
        }
        let part = 1.0 / ((x1 - x) * (y1 - y)) as f64;
        *out = c.map(|c| c * part);
    });
    let small = soften(&small, sw, sh, sigma / k as f64);
    let at = |v: usize, n: usize| {
        let q = ((v as f64 + 0.5) / k as f64 - 0.5).clamp(0.0, (n - 1) as f64);
        (q as usize, (q as usize + 1).min(n - 1), q.fract())
    };
    let columns: Vec<_> = (0..w).map(|x| at(x, sw)).collect();
    let blank: Vec<bool> = small.chunks(sw.max(1)).map(|row| row.iter().flatten().all(|x| *x == 0.0)).collect();
    let mut out = vec![[0.0; N]; w * h];
    share(out.chunks_mut(w.max(1)), |y, out| {
        let (y0, y1, v) = at(y, sh);
        if blank[y0] && blank[y1] {
            return;
        }
        let (a, b) = (&small[y0 * sw..][..sw], &small[y1 * sw..][..sw]);
        for (c, &(x0, x1, u)) in out.iter_mut().zip(&columns) {
            for (i, c) in c.iter_mut().enumerate() {
                let (p, q) = (a[x0][i] + (a[x1][i] - a[x0][i]) * u, b[x0][i] + (b[x1][i] - b[x0][i]) * u);
                *c = p + (q - p) * v;
            }
        }
    });
    out
}

fn sky(s: &Stage, d: Vec3) -> Rgb {
    let up = d.y.max(0.0);
    let mut c = mix(s.horizon, s.top, 1.0 - (-up * 4.5).exp());
    let el = d.y.asin().to_degrees();
    // Degrees from -Z, positive toward +X, so the sky stays in place when the camera moves.
    let az = d.x.atan2(-d.z).to_degrees();
    if s.stars > 0.0 && el > 0.0 {
        let (x, y) = (az * 2.2, el * 2.2);
        let (i, j) = (x.floor() as i64, y.floor() as i64);
        let bright = hash(i, j, 7);
        if bright > 0.80 {
            let r = (x - i as f64 - 0.2 - 0.6 * hash(i, j, 8)).hypot(y - j as f64 - 0.2 - 0.6 * hash(i, j, 9));
            let k = s.stars * ((bright - 0.80) * 5.0).powi(2) * (-(r / 0.07).powi(2)).exp() * step(2.0, 20.0, el);
            c = add(c, [0.9, 0.9, 1.0], k);
        }
    }
    if let Some(e) = &s.eclipse {
        let (x, y) = (az - e.at.0, el - e.at.1);
        let (r, a) = (x.hypot(y) / e.size, x.atan2(y));
        // Streamers: a few long ones and many fine ones, slowly turning; the ring never closes evenly.
        let long = noise(3.0 + 1.6 * a.cos(), 3.0 + 1.6 * a.sin() + 0.05 * s.time, 31);
        let fine = noise(40.0 + 9.0 * a.cos(), 40.0 + 9.0 * a.sin() + 0.12 * s.time, 32);
        let out = (r - 1.0).max(0.0);
        let k = 1.1 * (-out * 26.0).exp() + (0.30 + 0.55 * fine) * (-out * (7.5 - 5.5 * long)).exp() + 0.16 * (-out * 0.9).exp();
        c = add(c, e.color, e.power * k);
        // One bead of light on the edge.
        let bead = (x / e.size - 0.72).hypot(y / e.size - 0.70);
        c = add(mix(e.disk, c, step(0.985, 1.005, r)), [1.0, 0.9, 0.75], e.power * 1.6 * (-(bead / 0.10).powi(2)).exp());
    }
    let (tint, power, size, seed) = s.smoke;
    if power > 0.0 {
        // Long banks, thicker and brighter near the horizon, with a lit lower side.
        let (x, y) = (az * 0.045 / size + seed * 9.1 + 0.02 * s.time, el * 0.17 / size + seed * 3.7);
        let thick = |y: f64| step(0.40, 0.74, cloudy(x + 0.5 * cloudy(x * 1.3, y * 1.3, 15), y, 11));
        let (a, below) = (thick(y), thick(y - 0.22));
        let k = a * (-up * 2.2).exp();
        c = mix(c, scale_rgb(tint, 0.35), 0.75 * k * power.min(1.0));
        c = add(c, tint, 0.65 * power * k * (1.0 - below));
    }
    for (n, a) in s.aurora.iter().enumerate() {
        let u = (az - a.at) / a.width;
        if u.abs() > 1.0 {
            continue;
        }
        let q = a.seed * 13.7;
        // A folded curtain: a wavy lower edge, rays that rise from it, a slow fade upward.
        let t = s.time;
        let edge = a.base + a.height * (0.34 * (u * 5.0 + q + 0.35 * t).sin() + 0.5 * (cloudy(u * 3.0 + q + 0.12 * t, q, n as u64) - 0.5));
        let e = (el - edge) / a.height;
        if e <= -0.12 {
            continue;
        }
        let rays = 0.45 + 0.75 * noise(az * 0.9 + q + 0.5 * t, e * 0.35, 21) * noise(az * 0.28 + q - 0.2 * t, 0.0, 22) + 0.25 * noise(az * 3.1 - 0.7 * t, e * 0.3, 23);
        let k = a.power * step(-0.12, 0.10, e) * (-2.1 * e.max(0.0)).exp() * rays * (1.0 - u * u).powi(2);
        c = add(c, mix(a.color, a.tip, step(0.05, 0.95, e)), k);
    }
    c
}

struct Eclipse {
    /// Azimuth and elevation, degrees.
    at: (f64, f64),
    /// Radius, degrees.
    size: f64,
    color: Rgb,
    disk: Rgb,
    power: f64,
}

struct Pass {
    color: Vec<Rgb>,
    light: Vec<Rgb>,
    /// Distance along the view axis; infinite where there is no mesh.
    far: Vec<f64>,
}

#[derive(Clone, Copy)]
struct View<'a> {
    m: &'a Mesh,
    s: &'a Stage,
    axes: Mat3,
    back: Mat3,
    w: usize,
    h: usize,
    focal: f64,
    ss: f64,
    corners: &'a [[Vec3; 3]],
    masks: [&'a [bool]; 3],
    /// Faces that only place a fire.
    hidden: Option<&'a [bool]>,
    /// Of the stage and of its fires.
    lamps: &'a [Lamp],
    flames: &'a [fire::Flame<'a>],
}

impl View<'_> {
    fn ray(&self, x: f64, y: f64) -> Vec3 {
        self.back.mul_vec(Vec3::new((x - self.w as f64 / 2.0) / self.focal, (self.h as f64 / 2.0 - y) / self.focal, -1.0))
    }

    /// Draws the scene, or its image in the floor.
    /// `need` leaves out pixels nobody looks at: they come back black and at distance 0.
    fn draw(&self, mirrored: bool, need: Option<&[bool]>, open: impl Fn(Vec3, Vec3) -> f64 + Sync) -> Pass {
        let (m, s, w, h) = (self.m, self.s, self.w, self.h);
        let flip = |p: Vec3| if mirrored { Vec3::new(p.x, -p.y, p.z) } else { p };
        let near = 0.05;
        let v: Vec<Vec3> = m.v.iter().map(|p| self.axes.mul_vec(flip(*p) - s.from)).collect();
        let sx: Vec<f64> = v.iter().map(|p| w as f64 / 2.0 + self.focal * p.x / (-p.z).max(near)).collect();
        let sy: Vec<f64> = v.iter().map(|p| h as f64 / 2.0 - self.focal * p.y / (-p.z).max(near)).collect();
        let sz: Vec<f64> = v.iter().map(|p| 1.0 / (-p.z).max(near)).collect();
        // Whole triangles leave at the near plane, and the mirror shows only what is above it.
        let keep: Vec<bool> = m
            .f
            .iter()
            .map(|t| t.iter().all(|&i| -v[i as usize].z > near) && (!mirrored || t.iter().any(|&i| m.v[i as usize].y > 0.0)))
            .zip(0..)
            .map(|(seen, f): (bool, usize)| seen && !self.hidden.is_some_and(|h| h[f]))
            .collect();
        let (z, mut fid) = raster(&sx, &sy, &sz, &m.f, w, h, Some(&keep));
        let mut far: Vec<f64> = z.iter().map(|z| if *z > 0.0 { 1.0 / z } else { f64::INFINITY }).collect();
        if let Some(need) = need {
            for i in (0..w * h).filter(|&i| !need[i]) {
                (fid[i], far[i]) = (-1, 0.0);
            }
        }
        let spots = each(w * h, |i| {
            if fid[i] < 0 {
                return (Vec3::ZERO, Vec3::ZERO);
            }
            let (x, y) = ((i % w) as f64 + 0.5, (i / w) as f64 + 0.5);
            let p = flip(s.from + self.ray(x, y) * far[i]);
            let f = fid[i] as usize;
            let [a, b, c] = m.f[f].map(|q| (sx[q as usize], sy[q as usize]));
            let area = (b.1 - c.1) * (a.0 - c.0) + (c.0 - b.0) * (a.1 - c.1);
            let (u, v) = if area.abs() > 1e-12 {
                (
                    (((b.1 - c.1) * (x - c.0) + (c.0 - b.0) * (y - c.1)) / area).clamp(0.0, 1.0),
                    (((c.1 - a.1) * (x - c.0) + (a.0 - c.0) * (y - c.1)) / area).clamp(0.0, 1.0),
                )
            } else {
                (1.0, 0.0)
            };
            let n = self.corners[f];
            (p, (n[0] * u + n[1] * v + n[2] * (1.0 - u - v).max(0.0)).normalize())
        });
        let from = flip(s.from);
        let (mut color, light) = pairs(w * h, |i| {
            if fid[i] < 0 {
                return ([0.0; 3], [0.0; 3]);
            }
            let (p, n) = spots[i];
            self.shade(fid[i] as usize, p, n, (from - p).normalize(), open(p, n))
        });
        if s.line > 0.0 && !mirrored {
            let gap = |i: usize| (3.0 * far[i] / self.focal).max(0.0016);
            anime::lines((w, h), s.line * self.ss, 0.75, m, &z, &fid, gap, |i| spots[i], &mut color);
        }
        tweak(&mut color, |i, c| if fid[i] >= 0 { *c = self.haze(*c, far[i]) });
        Pass { color, light, far }
    }

    /// Fire in front of a picture, or of its image in the floor.
    fn burn(&self, mirrored: bool, far: &[f64], color: &mut [Rgb], light: &mut [Rgb]) -> Vec<f64> {
        let mut cover = vec![0.0; color.len()];
        let flip = |p: Vec3| if mirrored { Vec3::new(p.x, -p.y, p.z) } else { p };
        let ray = |x: f64, y: f64| flip(self.ray(x, y));
        let toward = flip(self.back.mul_vec(-Vec3::Z));
        fire::burn(self.flames, self.s.time, flip(self.s.from), &ray, toward, self.s.blur.1, (self.w, self.h), self.ss as usize, if mirrored { 20 } else { 44 }, far, color, light, &mut cover);
        cover
    }

    fn haze(&self, c: Rgb, far: f64) -> Rgb {
        let (fog, near, reach) = self.s.fog;
        mix(c, fog, 1.0 - (-((far - near).max(0.0) / reach)).exp())
    }

    /// Color of a surface point and the light that it gives off.
    fn shade(&self, f: usize, p: Vec3, n: Vec3, eye: Vec3, open: f64) -> (Rgb, Rgb) {
        let s = self.s;
        let c = self.m.c[f];
        let [metal, glow, painted] = self.masks;
        let facing_eye = n.dot(eye).abs();
        if glow[f] {
            let hot = scale_rgb(anime::hot(c, facing_eye), 1.12);
            return (hot, scale_rgb(hot, 1.0 / (1.0 + ((p - s.from).length() / 14.0).powi(2))));
        }
        let mut lamp = [0.0; 3];
        for l in self.lamps {
            let d = l.at - p;
            let r = d.length();
            let wrap = ((n.dot(d) / r.max(1e-6) + 0.35) / 1.35).max(0.0);
            lamp = add(lamp, l.color, wrap.powf(1.4) / (1.0 + (r / l.reach).powi(2)));
        }
        let key = s.key.normalize();
        if painted[f] {
            // Faces stay clean, but take the color of the place.
            let light = add(add(scale_rgb(s.ambient, 0.30), s.key_color, 0.78), lamp, 0.45);
            return ([0, 1, 2].map(|k| c[k] * light[k]), [0.0; 3]);
        }
        let facing = n.dot(key);
        let band = 0.55 * step(-0.25, 0.85, facing) + 0.45 * step(0.12, 0.34, facing);
        let lit = band.min(0.25 + 0.75 * open) * (0.72 + 0.28 * open);
        let half = (key + eye).normalize();
        let shine = n.dot(half).max(0.0);
        let low = anime::dark(c);
        let edge = 1.0 - facing_eye;
        let mut q = if metal[f] {
            let r = n * (2.0 * n.dot(eye)) - eye;
            let env = if r.y > 0.0 { sky(s, r) } else { scale_rgb(s.floor, 1.4) };
            let base = mix(scale_rgb(c, 0.32), scale_rgb(c, 0.95), step(0.2, 0.85, 0.5 + 0.5 * n.y * 0.7 + 0.3 * (lit - 0.5)));
            let body = [0, 1, 2].map(|k| base[k] * (s.ambient[k] * 0.55 + s.key_color[k] * 0.55 * (0.4 + 0.6 * lit)));
            let q = [0, 1, 2].map(|k| body[k] + c[k] * env[k] * 1.1);
            add(q, s.key_color, 0.65 * step(0.90, 0.985, shine) * open)
        } else {
            let q = [0, 1, 2].map(|k| low[k] * s.ambient[k] * (1.0 - lit) + c[k] * 1.06 * s.key_color[k] * lit);
            let gloss = (0.10 * shine.powi(14) + 0.14 * shine.powi(60)) * open;
            [0, 1, 2].map(|k| q[k] + gloss * s.key_color[k] * (0.35 + 0.65 * c[k]) * (1.15 - q[k]).clamp(0.0, 1.0))
        };
        q = [0, 1, 2].map(|k| q[k] + lamp[k] * c[k]);
        for r in &s.rims {
            let side = (n.dot(r.dir) * 0.7 + 0.45).clamp(0.0, 1.0);
            let k = step(0.42, 0.88, edge) * side * side;
            q = [0, 1, 2].map(|i| q[i] + r.color[i] * k * (0.22 + 0.78 * c[i].max(0.0).sqrt()));
        }
        (q, [0.0; 3])
    }
}

/// Renders a mesh on its stage.
pub fn render_stage(m: &Mesh, s: &Stage, ss: usize) -> Image {
    render_posed(m, &Smooth::of(m), s, ss)
}

/// The same with creases found before, for the many frames of one model.
pub fn render_posed(m: &Mesh, smooth: &Smooth, s: &Stage, ss: usize) -> Image {
    let ss = ss.clamp(1, 4);
    let flames = fire::flames(m, &s.fires);
    let mut lamps: Vec<Lamp> = s.lamps.iter().map(|l| Lamp { ..*l }).collect();
    lamps.extend(flames.iter().filter(|f| f.fire.light > 0.0).map(|f| {
        let (at, color, reach) = f.lamp(s.time);
        Lamp { at, color, reach }
    }));
    let hidden = (!s.fires.is_empty()).then(|| fire::hidden(m, &s.fires));
    let hidden = hidden.as_deref();
    let (wo, ho) = s.size;
    let (w, h) = (wo * ss, ho * ss);
    let axes = basis(s.from - s.to);
    let corners = smooth.normals(m, hidden);
    let [metal, glow, painted] = [&m.metal, &m.glow, &m.painted].map(|x| layer_mask(m, x));
    let view = View {
        m,
        s,
        axes,
        back: mat_t(&axes),
        w,
        h,
        focal: h as f64 / 2.0 / (s.fov.to_radians() / 2.0).tan(),
        ss: ss as f64,
        corners: &corners,
        masks: [&metal, &glow, &painted],
        hidden,
        lamps: &lamps,
        flames: &flames,
    };
    // Shadows matter around the subject; far things only get fog.
    let around = Some((s.to, 0.45 * (s.from - s.to).length() * (s.fov.to_radians() / 2.0).tan() * 2.0 + 0.6));
    let key = s.key.normalize();
    let map = anime::Shadows::new(m, key, around, hidden, if s.draft { anime::MAP / 2 } else { anime::MAP });
    let shade = |p: Vec3, n: Vec3| map.as_ref().map_or(1.0, |q| q.open(p, n));
    let mut front = view.draw(false, None, shade);
    let lamps_on = |p: Vec3| {
        lamps.iter().fold([0.0; 3], |c, l| {
            let d = l.at - p;
            let r = d.length();
            add(c, l.color, (d.y / r.max(1e-6)).max(0.0) / (1.0 + (r / l.reach).powi(2)))
        })
    };
    // Floor and sky behind the scene. The floor's own shadow comes from the key light.
    // Distance to the visible floor, infinite elsewhere.
    let floor = each(w * h, |i| {
        let d = view.ray((i % w) as f64 + 0.5, (i / w) as f64 + 0.5);
        let t = if d.y < -1e-6 { -s.from.y / d.y } else { f64::INFINITY };
        if t < 400.0 && t < front.far[i] { t } else { f64::INFINITY }
    });
    let mut need = mirrored_part(&view, &floor);
    // The mirrored picture has one pixel for `half` by `half` of the front one.
    let half = if s.draft { 2 } else { 1 };
    let back = View { w: w.div_ceil(half), h: h.div_ceil(half), focal: view.focal / half as f64, ..view };
    if half > 1 {
        need = (0..back.w * back.h).map(|i| need[i / back.w * half * w + i % back.w * half]).collect();
    }
    let mut below = back.draw(true, Some(&need), shade);
    let burning = !flames.is_empty();
    // With all of its sky drawn, the floor reads one color instead of seven skies.
    let whole = burning || s.draft;
    if whole {
        let far = &below.far;
        tweak(&mut below.color, |i, c| {
            if far[i].is_infinite() {
                let r = back.ray((i % back.w) as f64 + 0.5, (i / back.w) as f64 + 0.5).normalize();
                *c = sky(s, Vec3::new(r.x, r.y.abs(), r.z));
            }
        });
    }
    if burning {
        back.burn(true, &below.far, &mut below.color, &mut below.light);
    }
    let (mut color, mut light) = pairs(w * h, |i| {
        let (x, y) = ((i % w) as f64 + 0.5, (i / w) as f64 + 0.5);
        let far = floor[i];
        if far.is_infinite() {
            return if front.far[i].is_finite() { (front.color[i], front.light[i]) } else { (sky(s, view.ray(x, y).normalize()), [0.0; 3]) };
        }
        let d = view.ray(x, y);
        let (p, d) = (s.from + d * far, d.normalize());
        let open = shade(p, Vec3::Y);
        let foot = far / view.focal;
        // Slow swell and fine ripples bend the image; both calm down in the distance.
        let calm = 1.0 / (1.0 + foot * 900.0);
        let bend = |a: f64, b: f64, seed: u64| (noise(p.x * a + 0.35 * s.time, p.z * b + 0.8 * s.time, seed) - 0.5) + 0.5 * calm * (noise(p.x * a * 5.0 - s.time, p.z * b * 4.0 + 1.6 * s.time, seed + 5) - 0.5);
        let (nx, ny) = (bend(3.0, 7.0, 31), bend(2.4, 9.0, 32));
        let reach = bend_reach(&view, far);
        let wet = 0.55 + 0.45 * step(0.38, 0.62, cloudy(p.x * 0.7, p.z * 0.7, 41));
        let mut image = [0.0; 3];
        let mut shine = [0.0; 3];
        for k in 0..7 {
            // A rough mirror streaks along the view, so the taps spread vertically.
            let t = (k as f64 - 3.0) / 3.0 + 0.3 * (hash(i as i64, k, 3) - 0.5);
            let (qx, qy) = (x + reach * nx + 0.12 * reach * t, y + reach * (0.8 * ny + 0.9 * t));
            let j = qy.clamp(0.0, h as f64 - 1.0) as usize / half * back.w + qx.clamp(0.0, w as f64 - 1.0) as usize / half;
            let c = if whole || below.far[j].is_finite() {
                shine = add(shine, below.light[j], 1.0 / 7.0);
                below.color[j]
            } else {
                let r = view.ray(qx, qy).normalize();
                sky(s, Vec3::new(r.x, r.y.abs(), r.z))
            };
            image = add(image, c, 1.0 / 7.0);
        }
        let grazing = (1.0 - (-d.y).clamp(0.0, 1.0)).powi(4);
        let k = (s.mirror + (1.0 - s.mirror) * grazing * 0.85) * wet;
        let grain = 0.82 + 0.36 * cloudy(p.x * 5.0, p.z * 5.0, 51);
        let lamp = lamps_on(p);
        let lit = [0, 1, 2].map(|c| s.ambient[c] * 0.5 + s.key_color[c] * 0.5 * key.y * open + lamp[c]);
        let base = [0, 1, 2].map(|c| s.floor[c] * lit[c] * grain);
        let mut c = add(scale_rgb(base, 1.0 - 0.5 * k), image, k);
        let mut light = scale_rgb(shine, 0.6 * k);
        c = view.haze(c, far * 0.8);
        // Out of reach they are too faint to see.
        let near = |at: Vec3, range: f64| (-((p.x - at.x).powi(2) + (p.z - at.z).powi(2)) / (range * range)).exp();
        if let Some((color, cell, width, near)) = s.cracks.map(|(color, cell, width, at, range)| (color, cell, width, near(at, range))).filter(|q| q.3 > 1e-4) {
            let warp = 0.35 * (cloudy(p.x / cell * 1.7, p.z / cell * 1.7, 61) - 0.5);
            let (e, id) = border(p.x / cell + warp, p.z / cell - warp, 71);
            let (e2, id2) = border(p.x / cell * 2.7 + warp, p.z / cell * 2.7, 81);
            let line = |e: f64, cell: f64, width: f64| {
                let (d, edge) = (e * cell, width.max(foot * 0.8));
                ((-(d / edge).powi(2)).exp() * width / edge, (-d / (width * 9.0)).exp())
            };
            let (a, b) = (line(e, cell, width), line(e2, cell / 2.7, width * 0.45));
            let on = near * (0.35 + 0.65 * step(0.25, 0.7, id));
            let on2 = near * near * step(0.45, 0.8, id2);
            let core = a.0 * on + 0.8 * b.0 * on2;
            let glow = 0.20 * a.1 * on + 0.10 * b.1 * on2;
            let hot = anime::hot(color, 0.95);
            c = add(mix(c, hot, core.min(1.0)), color, glow);
            light = add(light, color, core);
        }
        (c, light)
    });
    let mut depth = std::mem::take(&mut front.far);
    drop((front, below));
    tweak(&mut depth, |i, d| *d = d.min(floor[i]));
    let cover = view.burn(false, &depth, &mut color, &mut light);
    embers(s, &view, &depth, &mut color, &mut light);
    if s.blur.0 > 0.0 {
        // Far things lose focus. The mask is blurred too, so near things do not smear.
        let far = each(w * h, |i| {
            let k = step(s.blur.1, s.blur.1 * 1.6, depth[i]) * (1.0 - cover[i]);
            let c = color[i];
            [c[0] * k, c[1] * k, c[2] * k, k]
        });
        let soft = wide(&far, w, h, s.blur.0 * h as f64 / 1000.0);
        tweak(&mut color, |i, c| {
            let ([.., k], [r, g, b, mask]) = (far[i], soft[i]);
            if k > 0.0 && mask > 1e-3 {
                *c = mix(*c, scale_rgb([r, g, b], 1.0 / mask), k);
            }
        });
    }
    // Down to the output size, then bloom in three widths.
    let shrink = |px: &[Rgb], top: f64| {
        each(wo * ho, |i| {
            let (x, y) = (i % wo * ss, i / wo * ss);
            let mut c = [0.0; 3];
            for b in 0..ss {
                for a in 0..ss {
                    c = add(c, px[(y + b) * w + x + a].map(|v| v.min(top)), 1.0 / (ss * ss) as f64);
                }
            }
            c
        })
    };
    let (color, light) = (shrink(&color, 1.6), shrink(&light, 1.6));
    let unit = ho as f64;
    let halos = [(0.0035, 0.55), (0.014, 0.50), (0.050, 0.42)].map(|(r, k)| (wide(&light, wo, ho, r * unit), k * s.bloom));
    let glare = |x: f64| if x == 0.0 { 1.0 } else { (-x).exp() };
    let px = each(wo * ho, |i| {
        let mut c = color[i];
        for (halo, k) in &halos {
            c = [0, 1, 2].map(|j| 1.0 - (1.0 - c[j]).max(0.0) * glare(halo[i][j] * k) + (c[j] - 1.0).max(0.0));
        }
        let (u, v) = ((i % wo) as f64 / wo as f64 * 2.0 - 1.0, (i / wo) as f64 / ho as f64 * 2.0 - 1.0);
        let dim = 1.0 - s.vignette * step(0.55, 1.45, u.hypot(v));
        // Soft shoulder: bright colors bend instead of clipping.
        c.map(|x| {
            let x = (x * dim).max(0.0);
            if x < 0.8 { x } else { 1.0 - 0.2 * (-(x - 0.8) / 0.2).exp() }
        })
    });
    let px = if s.draft && ss == 1 { smooth_edges(&px, wo, ho) } else { px };
    Image { w: wo, h: ho, px }.quantized()
}

/// Softens the stairs of a picture drawn with one sample per pixel: where brightness jumps, it
/// averages along the edge, after FXAA. Everything else stays as it is.
fn smooth_edges(px: &[Rgb], w: usize, h: usize) -> Vec<Rgb> {
    let luma: Vec<f64> = px.iter().map(|c| 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]).collect();
    let at = |x: i64, y: i64| y.clamp(0, h as i64 - 1) as usize * w + x.clamp(0, w as i64 - 1) as usize;
    let read = |x: f64, y: f64| {
        let (i, j, u, v) = (x.floor() as i64, y.floor() as i64, x - x.floor(), y - y.floor());
        let row = |j| mix(px[at(i, j)], px[at(i + 1, j)], u);
        mix(row(j), row(j + 1), v)
    };
    each(w * h, |i| {
        let (x, y) = ((i % w) as i64, (i / w) as i64);
        let l = |a, b| luma[at(x + a, y + b)];
        let (n, s, e, o) = (l(0, -1), l(0, 1), l(1, 0), l(-1, 0));
        let (low, high) = (luma[i].min(n).min(s).min(e).min(o), luma[i].max(n).max(s).max(e).max(o));
        if high - low < (0.10 * high).max(0.02) {
            return px[i];
        }
        let (nw, ne, sw, se) = (l(-1, -1), l(1, -1), l(-1, 1), l(1, 1));
        // Along the edge, across the slope of the brightness.
        let (dx, dy) = ((sw + se) - (nw + ne) + 2.0 * (s - n), (nw + sw) - (ne + se) + 2.0 * (o - e));
        let k = 1.0 / (dx.abs().min(dy.abs()) + (0.03 * (nw + ne + sw + se)).max(0.008));
        // Short steps: a small eye or a spark is all edge, and long ones would smear it.
        let (dx, dy) = ((dx * k).clamp(-2.0, 2.0), (dy * k).clamp(-2.0, 2.0));
        let tap = |t: f64| read(x as f64 + dx * t, y as f64 + dy * t);
        // The pixel itself counts, so lines one pixel wide stay.
        mix(px[i], mix(tap(-0.4), tap(0.4), 0.5), 0.6)
    })
}

/// Pixels of the mirrored picture that the visible floor can show, in whole tiles. The rest is
/// behind the scene or too high, often more than half.
fn mirrored_part(view: &View, floor: &[f64]) -> Vec<bool> {
    // Tiles hold whole blocks of `fire::burn`.
    let (w, h, side) = (view.w, view.h, 8 * view.ss as usize);
    let (tw, th) = (w.div_ceil(side), h.div_ceil(side));
    let mut tiles = vec![false; tw * th];
    for ty in 0..th {
        for tx in 0..tw {
            let (x1, y1) = (((tx + 1) * side).min(w), ((ty + 1) * side).min(h));
            let near = (ty * side..y1)
                .flat_map(|y| &floor[y * w + tx * side..y * w + x1])
                .copied()
                .fold(f64::INFINITY, f64::min);
            if near.is_finite() {
                // Largest shift of the taps over the ripples, across and down.
                let reach = bend_reach(view, near).abs();
                let past = |k: f64| (reach * k + 1.0) as usize;
                let (dx, dy) = (past(0.9), past(1.65));
                for b in (ty * side).saturating_sub(dy) / side..=((y1 - 1 + dy).min(h - 1)) / side {
                    tiles[b * tw + (tx * side).saturating_sub(dx) / side..=b * tw + (x1 - 1 + dx).min(w - 1) / side].fill(true);
                }
            }
        }
    }
    (0..w * h).map(|i| tiles[i / w / side * tw + i % w / side]).collect()
}
/// Pixels that the ripples can move the mirrored picture at a distance.
fn bend_reach(view: &View, far: f64) -> f64 {
    view.focal / far.max(0.5) * 0.05 * view.s.ripple
}

/// Floating sparks: small bright dots near the focus, soft discs in front of it.
fn embers(s: &Stage, view: &View, depth: &[f64], color: &mut [Rgb], light: &mut [Rgb]) {
    let (count, tint, size, lo, hi, seed) = s.sparks;
    let mut dot = |p, body, power, lean| spark(s, view, depth, (p, body, power, lean), tint, color, light);
    for n in 0..count as i64 {
        let r = |k: i64| hash(n, k, seed + 100);
        // Each one climbs at its own speed, sways, and starts again from below.
        let t = s.time;
        let up = r(2).powf(1.3) + t * (0.12 + 0.30 * r(7)) / (hi.y - lo.y).max(0.1);
        let sway = 0.05 * (t * (1.0 + 2.0 * r(8)) + 6.3 * r(9)).sin() * t.min(1.0);
        let p = Vec3::new(lo.x + (hi.x - lo.x) * r(1) + sway, lo.y + (hi.y - lo.y) * up.rem_euclid(1.0), lo.z + (hi.z - lo.z) * r(3));
        // Sparks rise, so they lean.
        dot(p, size * (0.35 + 1.2 * r(4) * r(4)), 0.5 + 0.8 * r(5), 0.6 * (r(6) - 0.5));
    }
    for f in view.flames {
        for (p, body, power) in f.sparks(s.time) {
            spark(s, view, depth, (p, body, power, 0.0), f.fire.color, color, light);
        }
    }
}

/// `p`, radius in meters, strength and lean of one spark.
fn spark(s: &Stage, view: &View, depth: &[f64], (p, body, power, lean): (Vec3, f64, f64, f64), tint: Rgb, color: &mut [Rgb], light: &mut [Rgb]) {
    let focus = (s.from - s.to).length();
    let q = view.axes.mul_vec(p - s.from);
    let far = -q.z;
    if far < 0.3 {
        return;
    }
    let (x, y) = (view.w as f64 / 2.0 + view.focal * q.x / far, view.h as f64 / 2.0 - view.focal * q.y / far);
    let body = body * view.focal / far;
    let open = (0.010 * view.focal * (1.0 / far - 1.0 / focus).abs()).min(view.h as f64 * 0.03);
    let radius = body.max(0.7 * view.ss) + open;
    let power = (body * body / (radius * radius)).clamp(0.06, 1.0) * power;
    let reach = (radius * 2.2).ceil() as i64;
    for j in (y as i64 - reach).max(0)..(y as i64 + reach + 1).min(view.h as i64) {
        for i in (x as i64 - reach).max(0)..(x as i64 + reach + 1).min(view.w as i64) {
            let k = j as usize * view.w + i as usize;
            if depth[k] < far {
                continue;
            }
            // A little taller than wide.
            let dy = (j as f64 + 0.5 - y) / 1.7;
            let dx = i as f64 + 0.5 - x + lean * dy;
            let a = power * step(1.0, 0.72, dx.hypot(dy) / radius);
            if a > 0.0 {
                color[k] = add(color[k], anime::hot(tint, power.sqrt()), a);
                light[k] = add(light[k], tint, a * 0.9);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geomeshy_mesh::prims;
    use serde_json::json;

    fn lit(p: Rgb) -> f64 {
        p[0] + p[1] + p[2]
    }

    #[test]
    fn floor_mirrors_what_stands_on_it() {
        let lamp = prims::box_(0.4, 0.6, 0.4, [1.0, 0.5, 0.1]).move_by(0.0, 0.5, 0.0).named("lamp").glowing();
        let v = json!({
            "size": [80, 100], "camera": { "from": [0, 0.6, 5], "to": [0, 0.3, 0], "fov": 24 },
            "floor": { "mirror": 0.8, "ripple": 0.0 }, "post": { "vignette": 0, "bloom": 0 },
        });
        let s = Stage::parse(&v).unwrap();
        let im = render_stage(&lamp, &s, 1);
        assert_eq!((im.w, im.h), (80, 100));
        // Floor at x = 0 where the image of the lamp is, against the same row at the side.
        let (inside, side) = (lit(im.px[72 * 80 + 40]), lit(im.px[72 * 80 + 4]));
        assert!(inside > side + 0.3, "{inside} {side}");
        assert_eq!(im.encode_png(), render_stage(&lamp, &s, 1).encode_png());
        let mut dull = v.clone();
        dull["floor"]["mirror"] = json!(0.0);
        let dull = render_stage(&lamp, &Stage::parse(&dull).unwrap(), 1);
        assert!(lit(dull.px[72 * 80 + 40]) < inside - 0.2);
    }

    #[test]
    fn an_empty_stage_and_every_effect_render() {
        let v = json!({
            "size": [48, 64], "camera": { "from": [0, 1, 4] },
            "sky": { "stars": 1, "smoke": { "power": 1 }, "eclipse": { "at": [2, 8] }, "aurora": [{ "base": 4, "height": 8, "color": 0xff4020 }] },
            "floor": { "cracks": { "cell": 0.4 } }, "sparks": { "count": 40 }, "lamps": [{ "at": [0, 1, 0] }],
            "rims": [{ "dir": [1, 0, -1] }], "post": { "blur": 3, "focus": 2 },
        });
        let im = render_stage(&Mesh::default(), &Stage::parse(&v).unwrap(), 2);
        assert!(im.px.iter().flatten().all(|c| c.is_finite() && (0.0..=1.0).contains(c)));
    }

    #[test]
    fn the_draft_and_the_number_of_threads_keep_the_picture() {
        let m = prims::box_(0.4, 0.6, 0.4, [1.0, 0.5, 0.1]).move_by(0.0, 0.5, 0.0).named("box");
        let v = json!({
            "size": [97, 121], "camera": { "from": [0, 0.6, 5], "to": [0, 0.3, 0], "fov": 24 },
            "sky": { "stars": 1, "smoke": { "power": 1 } }, "floor": { "mirror": 0.8, "ripple": 1 }, "post": { "blur": 3, "focus": 4 },
        });
        let mut s = Stage::parse(&v).unwrap();
        for ss in [1, 3] {
            let full = render_stage(&m, &s, ss);
            assert_eq!(full.px, crate::with_threads(1, || render_stage(&m, &s, ss)).px);
            s.draft = true;
            let quick = render_stage(&m, &s, ss);
            s.draft = false;
            let gap: f64 = full.px.iter().flatten().zip(quick.px.iter().flatten()).map(|(a, b)| (a - b).abs()).sum::<f64>() / (97.0 * 121.0 * 3.0);
            assert!(gap > 0.0 && gap < 0.01, "{gap}");
        }
    }

    /// A green shape 0.6 tall with its foot at the point.
    fn egg(x: f64, y: f64, z: f64) -> Mesh {
        prims::lathe(&[(0.0, 0.0), (0.2, 0.15), (0.0, 0.6)], 10, [0.0, 1.0, 0.0], true).move_by(x, y, z).named("camp/fire")
    }
    fn camp(m: &Mesh, change: impl Fn(&mut Value)) -> Image {
        let mut v = json!({
            "size": [60, 60], "time": 1.0, "camera": { "from": [0, 0.4, 3], "to": [0, 0.4, 0], "fov": 24 }, "sky": { "top": [0, 0, 0], "horizon": [0, 0, 0] },
            "fires": [{ "on": "/fire" }], "post": { "vignette": 0 },
        });
        change(&mut v);
        let im = render_stage(m, &Stage::parse(&v).unwrap(), 1);
        assert!(im.px.iter().flatten().all(|c| c.is_finite() && (0.0..=1.0).contains(c)));
        im
    }

    #[test]
    fn a_fire_takes_the_place_of_its_part() {
        let (m, mid) = (egg(0.0, 0.1, 0.0), 31 * 60 + 30);
        let (burns, solid) = (camp(&m, |_| ()), camp(&m, |v| v["fires"] = json!([])));
        assert!(solid.px[mid][1] > solid.px[mid][0] + 0.3, "{:?}", solid.px[mid]);
        assert!(burns.px[mid][0] > 0.7 && burns.px[mid][0] > burns.px[mid][2] + 0.3, "{:?}", burns.px[mid]);
        assert!(burns.px.iter().all(|p| p[1] <= p[0] + 0.01), "the solid shows");
        assert!(burns.px == camp(&m, |_| ()).px);
        assert!(burns.px != camp(&m, |v| v["time"] = json!(1.1)).px);
        // What stands in front hides it, what stands behind does not.
        let wall = |z: f64| prims::box_(0.8, 0.9, 0.1, [0.2, 0.2, 0.9]).move_by(0.0, 0.45, z).named("wall");
        let shut = |v: &mut Value| v["fires"][0] = json!({ "on": "/fire", "light": 0, "sparks": 0 });
        assert_eq!(camp(&m.add(&wall(1.0)), shut).px[mid], camp(&wall(1.0), shut).px[mid]);
        assert!(camp(&m.add(&wall(-1.0)), shut).px[mid][0] > 0.7);
        // A drawn face keeps the points it shares with the fire.
        let mut shared = wall(0.0);
        let half = shared.f.len() / 2;
        shared.f.extend_from_within(..half);
        shared.c.extend_from_within(..half);
        let group = |name: &str, start, end| geomeshy_mesh::Group { name: name.into(), start, end };
        shared.groups = Some(vec![group("wall", 0, 2 * half), group("camp/fire", 2 * half, 3 * half)]);
        let dark = |v: &mut Value| v["fires"][0] = json!({ "on": "/fire", "light": 0, "sparks": 0, "height": 0.05, "width": 0.05 });
        assert_eq!(camp(&shared, dark).px[mid], camp(&wall(0.0), dark).px[mid]);
    }

    #[test]
    fn flames_join_and_keep_their_number() {
        let s = Stage::parse(&json!({ "fires": [{ "on": "fire" }] })).unwrap();
        let lamps = |m: &Mesh| fire::flames(m, &s.fires).iter().map(|f| f.lamp(1.0)).collect::<Vec<_>>();
        assert_eq!(lamps(&egg(0.0, 0.0, 0.0).add(&egg(0.1, 0.0, 0.0))).len(), 1);
        let near = lamps(&egg(-1.0, 0.0, 0.0).add(&egg(1.0, 0.0, 0.0)));
        // They pass each other, then the first one is under the floor.
        let crossed = lamps(&egg(1.0, 0.0, 0.0).add(&egg(-1.0, 0.0, 0.0)));
        assert_eq!((near[0].1, near[1].1), (crossed[0].1, crossed[1].1));
        assert_ne!(near[0].1, near[1].1);
        let one = lamps(&egg(-1.0, -2.0, 0.0).add(&egg(1.0, 0.0, 0.0)));
        assert_eq!((one.len(), one[0].1), (1, near[1].1));
        // Half out of the floor gives half the light.
        assert!((lamps(&egg(0.0, -0.3, 0.0))[0].1[0] / lamps(&egg(0.0, 0.0, 0.0))[0].1[0] - 0.5).abs() < 0.05);
        // A long strip whose points are numbered backward.
        let mut strip = Mesh::default();
        strip.v = (0..60_000).map(|i| Vec3::new((i % 2) as f64 * 0.1, i as f64 * 1e-5, 0.0)).collect();
        strip.f = (0..59_998).rev().map(|i| [i + 2, i + 1, i]).collect();
        assert_eq!(lamps(&strip.named("fire")).len(), 1);
    }

    #[test]
    fn odd_fires_do_not_break_the_picture() {
        let still = |v: &mut Value| v["fires"][0]["light"] = json!(0);
        let empty = camp(&Mesh::default(), still);
        let point = |x: f64, y: f64, z: f64| {
            let mut m = egg(0.0, 0.0, 0.0);
            m.v.iter_mut().for_each(|p| *p = Vec3::new(p.x * x, 0.2 + p.y * y, p.z * z));
            m
        };
        for m in [egg(0.0, -0.7, 0.0), egg(0.0, 0.1, 9.0), point(0.0, 0.0, 0.0), point(1.0, 0.0, 1.0)] {
            assert!(camp(&m, still).px == empty.px, "{:?}", m.bounds());
        }
        // Inside the fire, above it, very thin, almost flat, a wide bed, bent far to the side.
        let mut bent = egg(0.0, 0.1, 0.0);
        bent.v.iter_mut().for_each(|p| p.x += 4.0 * (p.y - 0.1) * (0.7 - p.y));
        for m in [egg(0.0, 0.1, 3.0), egg(0.0, 0.1, 2.9), point(0.0, 1.0, 0.0), point(1.0, 1e-5, 1.0), point(9.0, 0.3, 9.0), bent] {
            assert!(camp(&m, still).px != empty.px, "{:?}", m.bounds());
            camp(&m, |v| v["camera"] = json!({ "from": [0, 2, 0.001], "to": [0, 0, 0], "fov": 100 }));
        }
        for (key, x) in [("seed", 1e30), ("height", 1e-9), ("width", 1e-9), ("height", 50.0), ("width", 50.0), ("lick", 99.0), ("speed", 1e30), ("sparks", -4.0), ("power", -1.0)] {
            camp(&egg(0.0, 0.1, 0.0), |v| v["fires"][0][key] = json!(x));
        }
        camp(&egg(0.0, 0.1, 0.0), |v| v["time"] = json!(-2.5));
        // Sizes that the blocks of the fire do not divide.
        let v = json!({ "size": [47, 31], "camera": { "from": [0, 0.4, 3], "to": [0, 0.4, 0] }, "fires": [{ "on": "fire" }], "post": { "blur": 3, "focus": 0 } });
        for ss in 1..=4 {
            assert_eq!(render_stage(&egg(0.0, 0.1, 0.0), &Stage::parse(&v).unwrap(), ss).px.len(), 47 * 31);
        }
    }

    #[test]
    fn mistakes_name_the_field() {
        for (v, word) in [
            (json!({ "fires": [{ "on": "fire", "heat": 2 }] }), "STAGE.fires: unknown key \"heat\""),
            (json!({ "fires": [{ "power": 2 }] }), "STAGE.fires needs on"),
            (json!({ "fires": [{ "on": "fire", "lick": "big" }] }), "STAGE.fires.lick"),
            (json!({ "flor": {} }), "floor"),
            (json!({ "camera": { "from": [0, 1] } }), "STAGE.camera.from"),
            (json!({ "camera": { "from": [0, -1, 3] } }), "above the floor"),
            (json!({ "camera": { "fov": 200 } }), "fov"),
            (json!({ "size": [0, 5] }), "size"),
            (json!({ "key": { "color": "red" } }), "STAGE.key.color"),
        ] {
            let e = Stage::parse(&v).err().expect("must fail");
            assert!(e.contains(word), "{e}");
        }
    }
}
