//! Materials given to the parts of a model, and how a tile lies on a surface.

use std::sync::OnceLock;

use serde_json::{json, Value};

use crate::{custom, find, search, Material, SIZES};

/// One entry of `const TEXTURES`.
#[derive(Clone)]
pub struct Use {
    /// A part, `object/material`, or a whole object.
    pub part: String,
    pub material: &'static Material,
    /// 2 makes the pattern twice as large.
    pub scale: f64,
    /// Turned by 90 degrees, for planks that lie down.
    pub turned: bool,
    /// sRGB factor over the base color.
    pub tint: [f32; 3],
    pub size: usize,
}

impl std::fmt::Debug for Use {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} x{}", self.part, self.material.id, self.scale)
    }
}

impl Use {
    pub fn covers(&self, layer: &str) -> bool {
        layer.strip_prefix(self.part.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }

    /// The entry as it is written, without options that have their usual value.
    pub fn json(&self) -> Value {
        let mut v = json!({"material": self.material.key(), "scale": self.scale});
        if self.turned {
            v["turned"] = json!(true);
        }
        if self.tint != [1.0; 3] {
            v["tint"] = json!(self.tint.iter().fold(0u32, |a, x| a << 8 | (x * 255.0).round() as u32));
        }
        if self.size != USUAL {
            v["resolution"] = json!(self.size);
        }
        v
    }

    /// Mean color in sRGB, as renderers without textures show it.
    pub fn color(&self) -> [f64; 3] {
        let a = self.material.paint().average;
        [0, 1, 2].map(|k| f64::from(a[k] * self.tint[k]))
    }

    /// Texture coordinates of a point on a triangle with this normal.
    pub fn uv(&self, p: [f64; 3], n: [f64; 3]) -> [f64; 2] {
        let k = 1.0 / (f64::from(self.material.meters) * self.scale);
        let [u, v] = project(p, side(n)).map(|x| x * k);
        if self.turned { [v, -u] } else { [u, v] }
    }
}

/// The most exact entry for a layer: a part wins over its whole object.
pub fn pick<'a>(uses: &'a [Use], layer: &str) -> Option<&'a Use> {
    uses.iter().filter(|u| u.covers(layer)).max_by_key(|u| u.part.len())
}

/// Side of a box a normal looks at: +X, -X, +Y, -Y, +Z, -Z.
pub fn side(n: [f64; 3]) -> usize {
    let a = n.map(f64::abs);
    let k = if a[0] > a[1] && a[0] > a[2] { 0 } else if a[1] > a[2] { 1 } else { 2 };
    k * 2 + usize::from(n[k] < 0.0)
}

/// Position on a side in meters: right, and down as glTF counts it. Seen from outside the
/// picture is never mirrored, so normal maps stay right.
pub fn project(p: [f64; 3], side: usize) -> [f64; 2] {
    let [x, y, z] = p;
    match side {
        0 => [-z, -y],
        1 => [z, -y],
        2 => [x, z],
        3 => [x, -z],
        4 => [x, -y],
        _ => [-x, -y],
    }
}

/// Read `TEXTURES`: `#{ wall: "red-brick", floor: #{ material: "oak-planks", scale: 2.0 } }`.
pub fn uses(v: &Value) -> Result<Vec<Use>, String> {
    let map = v.as_object().ok_or("TEXTURES must be a map: #{ part: #{ material: \"red-brick\" } }")?;
    let mut out = Vec::new();
    for (part, spec) in map {
        let at = |e: String| format!("TEXTURES, {part}: {e}");
        let id = spec.as_str().or(spec["material"].as_str()).ok_or_else(|| at("give the material name".into()))?;
        let known = if id.contains('|') { Some(custom(id).map_err(at)?) } else { find(id) };
        let material = known.ok_or_else(|| {
            let mut near: Vec<_> = search(&id.replace('-', " "), None, None).into_iter().take(5).map(|m| m.id.as_str()).collect();
            if near.is_empty() {
                let common = |a: &str| (4..=id.len()).rev().find(|n| (0..=id.len() - n).any(|i| id.get(i..i + n).is_some_and(|w| a.contains(w)))).unwrap_or(0);
                let mut by: Vec<_> = search("", None, Some("plain")).into_iter().map(|m| (common(&m.id), m.id.as_str())).filter(|m| m.0 > 0).collect();
                by.sort_by_key(|m| std::cmp::Reverse(m.0));
                near = by.into_iter().take(5).map(|m| m.1).collect();
            }
            at(format!("there is no material \"{id}\"{}; list them with `geomeshy materials` or search_materials", if near.is_empty() { String::new() } else { format!("; similar: {}", near.join(", ")) }))
        })?;
        let mut u = Use { part: part.clone(), material, scale: 1.0, turned: false, tint: [1.0; 3], size: USUAL };
        for (k, x) in spec.as_object().into_iter().flatten() {
            match k.as_str() {
                "material" => {}
                "scale" => u.scale = x.as_f64().filter(|s| (0.01..=1000.0).contains(s)).ok_or_else(|| at("scale must be a number from 0.01 to 1000".into()))?,
                "turned" => u.turned = x.as_bool().ok_or_else(|| at("turned must be true or false".into()))?,
                "tint" => {
                    let c = x.as_u64().filter(|c| *c <= 0xFFFFFF).ok_or_else(|| at("tint must be a color such as 0xFF8800".into()))?;
                    u.tint = [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0);
                }
                "resolution" => u.size = x.as_u64().map(|s| s as usize).filter(|s| SIZES.contains(s)).ok_or_else(|| at(format!("resolution must be one of {SIZES:?}")))?,
                other => return Err(at(format!("unknown option \"{other}\"; options: material, scale, turned, tint, resolution"))),
            }
        }
        out.push(u);
    }
    Ok(out)
}

/// A material for renderers that shade by point: small, with coarser copies for far away.
pub struct Paint {
    /// Color in sRGB with the relief shaded in, and how much the point shines by itself.
    levels: Vec<(usize, Vec<[f32; 4]>)>,
    pub average: [f32; 3],
    pub roughness: f32,
    pub metal: f32,
}

/// Map size when the model does not ask for one: a few hundred kB for each map.
const USUAL: usize = 512;
const PAINT: usize = 256;

impl Material {
    /// Made on first use and kept.
    pub fn paint(&self) -> &Paint {
        self.paint.get_or_init(|| {
            let n = PAINT;
            let p = self.pixels(n);
            let k = self.depth / self.meters * n as f32;
            let h = |x: usize, y: usize| p[(y % n) * n + x % n].h;
            let mut top = Vec::with_capacity(n * n);
            let (mut sum, mut rough, mut metal) = ([0.0f32; 3], 0.0, 0.0);
            for y in 0..n {
                for x in 0..n {
                    let q = p[y * n + x];
                    let (dx, dy) = ((h(x + 1, y) - h(x + n - 1, y)) * 0.5 * k, (h(x, y + 1) - h(x, y + n - 1)) * 0.5 * k);
                    let relief = ((0.75 + 0.4 * dx + 0.5 * dy) / (dx * dx + dy * dy + 1.0).sqrt() / 0.75).clamp(0.45, 1.5);
                    let c = q.c.map(|c| c.clamp(0.0, 1.0));
                    (0..3).for_each(|i| sum[i] += c[i]);
                    rough += q.r;
                    metal += q.m;
                    let e = q.e.iter().fold(0.0f32, |a, b| a.max(*b)).min(1.0);
                    let lit = |i: usize| (c[i] * relief + q.e[i]).clamp(0.0, 1.0);
                    top.push([lit(0), lit(1), lit(2), e]);
                }
            }
            let mut levels = vec![(n, top)];
            while let Some((s, last)) = levels.last().filter(|l| l.0 > 1) {
                let half = s / 2;
                let next = (0..half * half)
                    .map(|i| {
                        let (x, y) = (i % half * 2, i / half * 2);
                        [0, 1, 2, 3].map(|c| (last[y * s + x][c] + last[y * s + x + 1][c] + last[(y + 1) * s + x][c] + last[(y + 1) * s + x + 1][c]) / 4.0)
                    })
                    .collect();
                levels.push((half, next));
            }
            let n = (n * n) as f32;
            Paint { levels, average: sum.map(|x| x / n), roughness: rough / n, metal: metal / n }
        })
    }
}

impl Paint {
    /// Color at a place, when one pixel of the picture covers `width` tiles.
    pub fn at(&self, uv: [f64; 2], width: f64) -> [f32; 4] {
        let want = (1.0 / width.max(1e-6)) as usize;
        let (n, px) = self.levels.iter().find(|l| l.0 <= want.max(1)).unwrap_or(&self.levels[self.levels.len() - 1]);
        let i = |x: f64| ((x.rem_euclid(1.0) * *n as f64) as usize).min(n - 1);
        px[i(uv[1]) * n + i(uv[0])]
    }
}

pub(crate) type Kept = OnceLock<Paint>;
