//! Light baked into a map: sun, lamps, sky and glowing surfaces, with bounces.
//!
//! The map holds light in the unit `texture color x light = what the eye sees`: a white
//! surface under a full white sky of power 1 has the value 1. Powers are those of Blender:
//! watts for lamps, watts per square meter for the sun.
use geomeshy_core::{Rgb, Vec3};
use geomeshy_mesh::uv::UvMap;
use geomeshy_render::photo::{Hit, Rays};
use serde_json::Value;

use crate::{narrow, parallel, wide, Part, Result, Space};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// `dir` points to the sun; `spread` is the tangent of half its apparent angle.
    Sun { dir: Vec3, spread: f64 },
    Point { at: Vec3, radius: f64 },
    /// `cone` and `soft` are cosines: no light outside of the first, all of it inside the second.
    Spot { at: Vec3, dir: Vec3, radius: f64, cone: f64, soft: f64 },
    /// Shines along `dir`; the two sides are halves of the rectangle.
    Area { at: Vec3, dir: Vec3, side: Vec3, up: Vec3 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub kind: Kind,
    /// Linear color times power.
    pub power: Rgb,
}

/// The `LIGHT` of a model.
#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    /// Linear color times power of the light from every direction that hits nothing.
    pub sky: Rgb,
    pub lamps: Vec<Lamp>,
    pub bounces: usize,
    /// Light of glowing materials, times their color.
    pub glow: f64,
}

const MAX_LAMPS: usize = 64;

/// `0xRRGGBB` and `"#rrggbb"` are sRGB, `[r, g, b]` is linear, as in `SCENE`.
fn color(v: &Value) -> Option<Rgb> {
    let hex = |n: u64| (n <= 0xFFFFFF).then(|| [16, 8, 0].map(|s| crate::image::linear((n >> s & 255) as f64 / 255.0)));
    match v {
        Value::Number(n) => hex(n.as_u64()?),
        Value::String(s) => hex(u64::from_str_radix(s.strip_prefix('#').filter(|s| s.len() == 6)?, 16).ok()?),
        _ => vector(v).map(Vec3::to_array).filter(|c| c.iter().all(|x| *x >= 0.0)),
    }
}

fn vector(v: &Value) -> Option<Vec3> {
    let a = v.as_array().filter(|a| a.len() == 3)?;
    let n = |k: usize| a[k].as_f64().filter(|x| x.is_finite() && x.abs() < 1e6);
    Some(Vec3::new(n(0)?, n(1)?, n(2)?))
}

/// Two directions across `n`.
fn across(n: Vec3) -> (Vec3, Vec3) {
    let side = if n.y.abs() < 0.999 { Vec3::Y } else { Vec3::Z };
    let x = side.cross(n).normalize();
    (x, n.cross(x))
}

impl Light {
    pub fn parse(v: &Value) -> Result<Light> {
        let bad = |what: &str| format!("LIGHT: {what}");
        let map = v.as_object().ok_or_else(|| bad("must be a map: #{ sky: #{ color, power }, lights: [...], bounces, glow }"))?;
        if let Some(k) = map.keys().find(|k| !["sky", "lights", "bounces", "glow"].contains(&k.as_str())) {
            return Err(bad(&format!("unknown key \"{k}\"; keys: sky, lights, bounces, glow")));
        }
        let number = |m: &Value, k: &str, default: f64, what: &str| -> Result<f64> {
            match m.get(k) {
                None => Ok(default),
                Some(x) => x.as_f64().filter(|x| (0.0..=1e9).contains(x)).ok_or_else(|| bad(&format!("{what}: {k} must be a number from 0"))),
            }
        };
        let shine = |m: &Value, what: &str| -> Result<Rgb> {
            let c = match m.get("color") {
                None => [1.0; 3],
                Some(c) => color(c).ok_or_else(|| bad(&format!("{what}: color must be 0xRRGGBB, \"#rrggbb\" or linear [r, g, b]")))?,
            };
            let p = number(m, "power", 1.0, what)?;
            Ok(c.map(|x| x * p))
        };
        let keys = |m: &Value, all: &[&str], what: &str| -> Result<()> {
            let m = m.as_object().ok_or_else(|| bad(&format!("{what} must be a map")))?;
            match m.keys().find(|k| !all.contains(&k.as_str())) {
                Some(k) => Err(bad(&format!("{what}: unknown key \"{k}\"; keys: {}", all.join(", ")))),
                None => Ok(()),
            }
        };
        let sky = match map.get("sky") {
            None => [0.0; 3],
            Some(s) => {
                keys(s, &["color", "power"], "sky")?;
                shine(s, "sky")?
            }
        };
        let mut lamps = Vec::new();
        for (i, m) in map.get("lights").map_or(Ok(&[][..]), |l| l.as_array().map(Vec::as_slice).ok_or_else(|| bad("lights must be a list")))?.iter().enumerate() {
            let kind = m["kind"].as_str().unwrap_or("");
            let what = format!("light {} ({})", i + 1, if kind.is_empty() { "no kind" } else { kind });
            let place = |k: &str| vector(&m[k]).ok_or_else(|| bad(&format!("{what}: {k} must be [x, y, z]")));
            let toward = |d: Vec3, k: &str| (d.length() > 1e-9).then(|| d.normalize()).ok_or_else(|| bad(&format!("{what}: {k} gives no direction")));
            let kind = match kind {
                "sun" => {
                    keys(m, &["kind", "dir", "angle", "color", "power"], &what)?;
                    let angle = number(m, "angle", 0.53, &what)?.min(170.0);
                    Kind::Sun { dir: toward(place("dir")?, "dir")?, spread: (angle.to_radians() / 2.0).tan() }
                }
                "point" => {
                    keys(m, &["kind", "at", "radius", "color", "power"], &what)?;
                    Kind::Point { at: place("at")?, radius: number(m, "radius", 0.05, &what)? }
                }
                "spot" => {
                    keys(m, &["kind", "at", "target", "angle", "blend", "radius", "color", "power"], &what)?;
                    let (at, half) = (place("at")?, number(m, "angle", 45.0, &what)?.clamp(1.0, 178.0).to_radians() / 2.0);
                    let blend = number(m, "blend", 0.15, &what)?.min(1.0);
                    Kind::Spot {
                        at,
                        dir: toward(place("target")? - at, "target")?,
                        radius: number(m, "radius", 0.05, &what)?,
                        cone: half.cos(),
                        soft: (half * (1.0 - blend)).cos(),
                    }
                }
                "area" => {
                    keys(m, &["kind", "at", "target", "size", "color", "power"], &what)?;
                    let at = place("at")?;
                    let dir = toward(place("target")? - at, "target")?;
                    let size = m["size"].as_array().filter(|a| a.len() == 2).and_then(|a| Some([a[0].as_f64()?, a[1].as_f64()?]));
                    let [w, h] = size.filter(|s| s.iter().all(|x| *x > 0.0 && *x < 1e6)).ok_or_else(|| bad(&format!("{what}: size must be [width, height]")))?;
                    let (x, y) = across(dir);
                    Kind::Area { at, dir, side: x * (w / 2.0), up: y * (h / 2.0) }
                }
                _ => return Err(bad(&format!("{what}: kind must be \"sun\", \"point\", \"spot\" or \"area\""))),
            };
            lamps.push(Lamp { kind, power: shine(m, &what)? });
        }
        if lamps.len() > MAX_LAMPS {
            return Err(bad(&format!("at most {MAX_LAMPS} lights")));
        }
        let bounces = match map.get("bounces") {
            None => 3,
            Some(b) => b.as_u64().filter(|b| (1..=8).contains(b)).ok_or_else(|| bad("bounces must be a whole number from 1 to 8"))? as usize,
        };
        Ok(Light { sky, lamps, bounces, glow: number(v, "glow", 1.0, "glow")? })
    }
}

/// One texel of the light map: a place on the model, in the scene.
#[derive(Clone, Copy)]
pub(crate) struct Lit {
    pub i: u32,
    pub chart: u32,
    pub at: [f32; 3],
    pub n: [f32; 3],
    pub flat: [f32; 3],
    /// Linear color the surface gives back.
    pub color: [f32; 3],
    /// Linear light of its own.
    pub glow: [f32; 3],
}

/// Repeatable number from 0 to 1 for a texel.
fn hash(i: u32, k: u32) -> f64 {
    let mut x = i.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA77);
    for m in [0x7FED_7FD5u32, 0x3196_9A1B] {
        x = (x ^ x >> 15).wrapping_mul(m);
    }
    f64::from(x ^ x >> 16) / 4294967296.0
}

/// Evenly spread pairs, moved by a random amount for each texel.
fn pair(j: usize, shift: [f64; 2]) -> [f64; 2] {
    [(j as f64 * 0.754_877_666 + shift[0]).fract(), (j as f64 * 0.569_840_291 + shift[1]).fract()]
}

/// Point of a unit disc.
fn disc(u: [f64; 2]) -> [f64; 2] {
    let (r, a) = (u[0].sqrt(), u[1] * std::f64::consts::TAU);
    [r * a.cos(), r * a.sin()]
}

pub(crate) struct Scene<'a> {
    pub light: &'a Light,
    /// The triangles in the numbering of the atlas.
    pub rays: &'a Rays,
    pub uv: &'a UvMap,
    pub size: usize,
    /// How far a texel reaches in the scene, in meters.
    pub step: f64,
    /// Distance a ray starts from its surface.
    pub lift: f64,
}

impl Scene<'_> {
    /// Light straight from the lamps.
    fn direct(&self, t: &Lit, samples: usize) -> [f32; 3] {
        let (n, flat) = (wide(t.n), wide(t.flat));
        let from = wide(t.at) + flat * self.lift;
        let mut sum = [0.0; 3];
        for (k, lamp) in self.light.lamps.iter().enumerate() {
            let shift = [hash(t.i, 2 * k as u32), hash(t.i, 2 * k as u32 + 1)];
            let hard = match lamp.kind {
                Kind::Sun { spread, .. } => spread == 0.0,
                Kind::Point { radius, .. } | Kind::Spot { radius, .. } => radius == 0.0,
                Kind::Area { .. } => false,
            };
            let count = if hard { 1 } else { samples };
            let mut got = 0.0;
            for j in 0..count {
                let u = pair(j, shift);
                // Direction, distance and strength before the angle of the surface.
                let (d, far, power) = match lamp.kind {
                    Kind::Sun { dir, spread } => {
                        let ((x, y), q) = (across(dir), disc(u));
                        ((dir + (x * q[0] + y * q[1]) * spread).normalize(), 1e9, 1.0 / PI)
                    }
                    Kind::Point { at, radius } | Kind::Spot { at, radius, .. } => {
                        let to = at - from;
                        if to.length() <= radius.max(1e-9) {
                            continue;
                        }
                        let ((x, y), q) = (across(to.normalize()), disc(u));
                        let to = to + (x * q[0] + y * q[1]) * radius;
                        let (d, far) = (to.normalize(), to.length());
                        let part = match lamp.kind {
                            Kind::Spot { dir, cone, soft, .. } => {
                                let x = ((-d.dot(dir) - cone) / (soft - cone).max(1e-9)).clamp(0.0, 1.0);
                                x * x * (3.0 - 2.0 * x)
                            }
                            _ => 1.0,
                        };
                        (d, far, part / (4.0 * PI * PI * far * far))
                    }
                    Kind::Area { at, dir, side, up } => {
                        let to = at + side * (2.0 * u[0] - 1.0) + up * (2.0 * u[1] - 1.0) - from;
                        let (d, far) = (to.normalize(), to.length());
                        (d, far, (-d.dot(dir)).max(0.0) / (PI * PI * far * far).max(1e-9))
                    }
                };
                let slope = d.dot(n);
                if slope > 0.0 && d.dot(flat) > 1e-4 && power > 0.0 && !self.rays.blocked(from, d, far - self.lift) {
                    got += slope * power;
                }
            }
            (0..3).for_each(|c| sum[c] += got / count as f64 * lamp.power[c]);
        }
        sum.map(|x| x as f32)
    }

    /// Texel of the map at a hit. Thin charts can miss every texel center, so neighbors count.
    fn texel(&self, slot: &[u32], texels: &[Lit], h: &Hit) -> Option<usize> {
        let f = h.triangle;
        let uv: [f64; 2] = std::array::from_fn(|k| (0..3).map(|i| self.uv.uv[f][i][k] * h.barycentric[i]).sum::<f64>() * self.size as f64);
        let at = uv.map(|x| (x.max(0.0) as usize).min(self.size - 1));
        let own = |x: usize, y: usize| {
            let s = slot[y * self.size + x];
            (s != u32::MAX && texels[s as usize].chart == self.uv.chart[f]).then_some(s as usize)
        };
        own(at[0], at[1]).or_else(|| {
            let near = |x: usize| x.saturating_sub(1)..(x + 2).min(self.size);
            near(at[1]).flat_map(|y| near(at[0]).map(move |x| (x, y))).find_map(|(x, y)| own(x, y))
        })
    }

    /// Light from the sky and from what the surface sees, and whether the texel is buried:
    /// most of its rays then meet the inside of a solid.
    fn gather(&self, t: &Lit, rays: usize, slot: &[u32], texels: &[Lit], total: &[[f32; 3]]) -> ([f32; 3], bool) {
        let (n, flat) = (wide(t.n), wide(t.flat));
        let from = wide(t.at) + flat * self.lift;
        let (x, y) = across(n);
        let shift = [hash(t.i, 1001), hash(t.i, 1002)];
        let (mut sum, mut inside) = ([0.0f64; 3], 0);
        for j in 0..rays {
            // Spread like the cosine, so every ray weighs the same.
            let u = pair(j, shift);
            let q = disc(u);
            let mut d = (x * q[0] + y * q[1] + n * (1.0 - u[0]).max(0.0).sqrt()).normalize();
            // Under the real face there is only the solid itself: a smooth normal put it there.
            let under = d.dot(flat);
            if under <= 1e-4 {
                d = (d - flat * (2.0 * under - 2e-4)).normalize();
            }
            match self.rays.trace(from, d, 1e9) {
                None => (0..3).for_each(|c| sum[c] += self.light.sky[c]),
                Some(h) if !h.front => inside += 1,
                Some(h) => {
                    if let Some(k) = self.texel(slot, texels, &h) {
                        let s = &texels[k];
                        (0..3).for_each(|c| sum[c] += f64::from(s.glow[c] + s.color[c] * total[k][c]));
                    }
                }
            }
        }
        (sum.map(|v| (v / rays as f64) as f32), inside * 2 > rays)
    }

    /// Smooth the noise of a map along each surface. Contacts and creases keep their edge.
    fn smooth(&self, map: &mut Vec<[f32; 3]>, buried: &[bool], slot: &[u32], texels: &[Lit], spread: &[usize]) {
        for &gap in spread {
            let mut out = vec![[0.0f32; 3]; map.len()];
            parallel(&mut out, |k| {
                let t = &texels[k];
                let (x, y) = (t.i as usize % self.size, t.i as usize / self.size);
                let (mut sum, mut weight) = ([0.0f32; 3], 0.0f32);
                for j in 0..25usize {
                    let (dx, dy) = (j % 5, j / 5);
                    let (Some(px), Some(py)) = ((x + dx * gap).checked_sub(2 * gap), (y + dy * gap).checked_sub(2 * gap)) else { continue };
                    if px >= self.size || py >= self.size {
                        continue;
                    }
                    let s = slot[py * self.size + px] as usize;
                    let Some(o) = texels.get(s).filter(|o| o.chart == t.chart && !buried[s]) else { continue };
                    let bend = wide(o.n).dot(wide(t.n)) as f32;
                    let away = (wide(o.at) - wide(t.at)).length() > self.step * 4.0 * gap as f64;
                    if bend < 0.9 || away {
                        continue;
                    }
                    let w = [1.0, 4.0, 6.0, 4.0, 1.0][dx] * [1.0, 4.0, 6.0, 4.0, 1.0][dy];
                    (0..3).for_each(|c| sum[c] += map[s][c] * w);
                    weight += w;
                }
                if weight > 0.0 { sum.map(|v| v / weight) } else { map[k] }
            });
            *map = out;
        }
    }

    /// Light of every texel; `None` where the model covers itself.
    pub(crate) fn solve(&self, texels: &[Lit], rays: usize) -> Vec<Option<[f32; 3]>> {
        let mut slot = vec![u32::MAX; self.size * self.size];
        texels.iter().enumerate().for_each(|(k, t)| slot[t.i as usize] = k as u32);
        let soft = (rays / 4).clamp(8, 64);
        let mut direct = vec![[0.0f32; 3]; texels.len()];
        parallel(&mut direct, |k| self.direct(&texels[k], soft));
        let mut total = direct.clone();
        let mut buried = vec![false; texels.len()];
        for b in 1..=self.light.bounces {
            // Early bounces are averaged again by the next one: a quarter of the rays will do.
            let last = b == self.light.bounces;
            let mut seen = vec![([0.0f32; 3], false); texels.len()];
            parallel(&mut seen, |k| self.gather(&texels[k], if last { rays } else { (rays / 4).max(8) }, &slot, texels, &total));
            buried = seen.iter().map(|s| s.1).collect();
            let mut far: Vec<[f32; 3]> = seen.into_iter().map(|s| s.0).collect();
            self.smooth(&mut far, &buried, &slot, texels, &[1, 2]);
            total = direct.iter().zip(&far).map(|(a, b)| [a[0] + b[0], a[1] + b[1], a[2] + b[2]]).collect();
        }
        total.into_iter().zip(buried).map(|(t, b)| (!b).then_some(t)).collect()
    }
}

const PI: f64 = std::f64::consts::PI;

/// The parts at their places in the scene, for rays between objects.
pub(crate) fn placed(parts: &[Part], spaces: &[Space]) -> Vec<Part> {
    parts
        .iter()
        .map(|p| Part { p: p.p.iter().map(|t| t.map(|v| v + spaces[p.space].at)).collect(), ..p.clone() })
        .collect()
}

pub(crate) fn lit(i: usize, chart: u32, at: Vec3, n: Vec3, flat: Vec3, color: Rgb, glow: Rgb) -> Lit {
    let f = |c: Rgb| c.map(|x| x as f32);
    Lit { i: i as u32, chart, at: narrow(at), n: narrow(n), flat: narrow(flat), color: f(color), glow: f(glow) }
}
