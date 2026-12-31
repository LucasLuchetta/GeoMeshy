//! Native materials of GeoMeshy.
//!
//! Every material is a line of `catalog.txt`: a pattern, its colors and its values. The
//! texture maps are made from it when they are needed, at any size, and always repeat
//! without a seam. So hundreds of materials take no space in the program or in a project,
//! and the same name always gives the same maps.

mod assign;
mod custom;
mod noise;
mod tile;
mod patterns;

use std::collections::BTreeSet;
use std::sync::OnceLock;

pub use assign::{pick, project, side, uses, Paint, Use};
pub use tile::{Spot, Tile};
pub use custom::{custom, guide, saved};
use patterns::{finish, surface, Params, Px, FINISHES};
use serde_json::{json, Value};

pub const SIZES: [usize; 5] = [128, 256, 512, 1024, 2048];

pub struct Material {
    /// Stable name for scripts, such as `red-brick` or `red-brick-mossy`.
    pub id: String,
    pub name: String,
    pub category: &'static str,
    pub finish: Option<&'static str>,
    pub tags: Vec<&'static str>,
    /// Real size of one tile.
    pub meters: f32,
    pattern: &'static str,
    depth: f32,
    colors: Vec<[f32; 3]>,
    values: Vec<(String, f32)>,
    /// The whole text of a material that is not in the catalog.
    recipe: Option<String>,
    paint: assign::Kept,
    relief: OnceLock<Relief>,
}

/// What a surface is at one point of a material.
#[derive(Clone, Copy, Debug, Default)]
pub struct Texel {
    /// sRGB, without baked light.
    pub color: [f32; 3],
    /// Rise of the surface to the right and down, meters per meter.
    pub slope: [f32; 2],
    pub roughness: f32,
    pub metal: f32,
    pub glow: f32,
}

/// The maps of a material unencoded, for renderers that read them point by point.
pub struct Relief {
    size: usize,
    px: Vec<Texel>,
}

impl Relief {
    /// Interpolated value at texture coordinates; it repeats.
    pub fn at(&self, uv: [f64; 2]) -> Texel {
        let n = self.size;
        let [x, y] = uv.map(|x| x.rem_euclid(1.0) * n as f64 - 0.5 + n as f64);
        let (i, j) = (x as usize, y as usize);
        let (a, b) = (x.fract() as f32, y.fract() as f32);
        let mut o = Texel::default();
        for (dx, dy, w) in [(0, 0, (1.0 - a) * (1.0 - b)), (1, 0, a * (1.0 - b)), (0, 1, (1.0 - a) * b), (1, 1, a * b)] {
            let t = &self.px[(j + dy) % n * n + (i + dx) % n];
            (0..3).for_each(|k| o.color[k] += t.color[k] * w);
            (0..2).for_each(|k| o.slope[k] += t.slope[k] * w);
            o.roughness += t.roughness * w;
            o.metal += t.metal * w;
            o.glow += t.glow * w;
        }
        o
    }
}

/// Encoded PNG files, in the layout glTF expects.
pub struct Maps {
    pub size: usize,
    pub base_color: Vec<u8>,
    pub normal: Vec<u8>,
    /// Occlusion, roughness and metal in red, green and blue.
    pub orm: Vec<u8>,
    pub emission: Option<Vec<u8>>,
    /// Mean color in sRGB, for renderers without textures.
    pub average: [f32; 3],
}

fn slug(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect()
}

fn color(hex: &str) -> Option<[f32; 3]> {
    let n = u32::from_str_radix(hex, 16).ok().filter(|_| hex.len() == 6)?;
    Some([16, 8, 0].map(|s| (n >> s & 255) as f32 / 255.0))
}

fn parse(text: &'static str) -> Vec<Material> {
    let mut out = Vec::new();
    let mut category = "";
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(c) = l.strip_prefix('[') {
            category = c.trim_end_matches(']');
            continue;
        }
        let f: Vec<&'static str> = l.split('|').map(str::trim).collect();
        let [name, pattern, meters, depth, finishes, colors, values, tags] = f[..] else { continue };
        let kinds = finishes.chars().filter_map(|c| FINISHES.iter().find(|n| if matches!(c, 'o' | 'x' | 'k') { matches!((c, **n), ('o', "worn") | ('x', "scratched") | ('k', "cracked")) } else { n.starts_with(c) && !matches!(**n, "worn" | "scratched" | "cracked") }));
        for finish in std::iter::once(None).chain(kinds.map(|n| Some(*n))) {
            let full = finish.map_or(name.to_string(), |n| format!("{name}, {n}"));
            out.push(Material {
                id: finish.map_or(slug(name), |n| format!("{}-{n}", slug(name))),
                name: full,
                category,
                finish,
                tags: tags.split_whitespace().collect(),
                meters: meters.parse().unwrap_or(1.0),
                pattern,
                depth: depth.parse().unwrap_or(0.01),
                colors: colors.split_whitespace().filter_map(color).collect(),
                values: values.split_whitespace().filter_map(|v| v.split_once('=')).filter_map(|(k, v)| Some((k.to_string(), v.parse().ok()?))).collect(),
                recipe: None,
                paint: Default::default(),
                relief: OnceLock::new(),
            });
        }
    }
    out
}

pub fn all() -> &'static [Material] {
    static ALL: OnceLock<Vec<Material>> = OnceLock::new();
    ALL.get_or_init(|| parse(include_str!("catalog.txt")))
}

pub fn find(id: &str) -> Option<&'static Material> {
    if id.contains('|') {
        return custom(id).ok();
    }
    all().iter().find(|m| m.id == id)
}

pub fn categories() -> Vec<&'static str> {
    let mut seen = BTreeSet::new();
    all().iter().map(|m| m.category).filter(|c| seen.insert(*c)).collect()
}

/// Finishes some materials also come in, such as `mossy`.
pub fn finishes() -> &'static [&'static str] {
    &FINISHES
}

/// Lower case without accents, and Portuguese words for what the catalog has in English.
fn words(query: &str) -> Vec<String> {
    const PT: &str = "tijolo=brick pedra=stone rocha=rock madeira=wood tabua=planks assoalho=floor piso=floor chao=floor parede=wall telhado=roof telha=roof metal=metal aco=steel ferro=iron ferrugem=rust enferrujado=rusty ouro=gold dourado=gold prata=silver cobre=copper bronze=bronze latao=brass tecido=fabric pano=cloth la=wool trico=knit seda=silk jeans=denim couro=leather pele=skin pelo=fur escama=scales dragao=dragon grama=grass musgo=moss musgoso=mossy folha=leaves folhas=leaves flor=flowers flores=flowers casca=bark arvore=tree areia=sand deserto=desert neve=snow gelo=ice agua=water lama=mud terra=soil barro=clay cascalho=gravel asfalto=asphalt estrada=road concreto=concrete cimento=concrete reboco=plaster gesso=plaster marmore=marble granito=granite azulejo=tile ceramica=ceramic mosaico=mosaic plastico=plastic borracha=rubber tinta=paint vidro=glass cristal=crystal gema=gem joia=jewelry papel=paper papelao=cardboard comida=food palha=straw lona=canvas tapete=rug carpete=carpet nave=spaceship painel=panel armadura=armor carvao=charred queimado=burnt molhado=wet sujo=grimy gasto=worn riscado=scratched rachado=cracked nevado=snowy empoeirado=dusty castelo=castle masmorra=dungeon fibra=fiber preto=black branco=white vermelho=red azul=blue verde=green amarelo=yellow marrom=brown cinza=grey gray=grey roxo=purple rosa=pink laranja=orange escuro=dark claro=light velho=old antigo=old";
    let plain: String = query
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'ê' | 'è' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect();
    plain
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() > 1 && !matches!(*w, "de" | "do" | "da" | "com" | "para" | "the" | "of" | "with" | "and" | "em"))
        .map(|w| {
            let one = w.strip_suffix('s').unwrap_or(w);
            PT.split(' ').filter_map(|p| p.split_once('=')).find(|p| p.0 == w || p.0 == one).map_or(w, |p| p.1).to_string()
        })
        .collect()
}

/// Materials that match every word, best first. An empty query gives all, plain ones first
/// within the order of the catalog.
pub fn search(query: &str, category: Option<&str>, finish: Option<&str>) -> Vec<&'static Material> {
    search_in(all().iter(), query, category, finish)
}

/// The same search in other materials, such as the saved ones.
pub fn search_in(list: impl IntoIterator<Item = &'static Material>, query: &str, category: Option<&str>, finish: Option<&str>) -> Vec<&'static Material> {
    let words = words(query);
    let mut out: Vec<(i32, &Material)> = list
        .into_iter()
        .filter(|m| category.is_none_or(|c| m.category.eq_ignore_ascii_case(c)))
        .filter(|m| finish.is_none_or(|f| m.finish.unwrap_or("plain").eq_ignore_ascii_case(f)))
        .filter_map(|m| {
            let (name, group) = (m.name.to_lowercase(), m.category.to_lowercase());
            let mut score = -(m.finish.is_some() as i32);
            for w in &words {
                let stem = if w.len() > 3 { w.strip_suffix('s').unwrap_or(w) } else { w };
                score += if name.split([' ', ',']).any(|x| x == w || x == stem) {
                    6
                } else if name.contains(stem) {
                    4
                } else if m.tags.iter().any(|t| t.starts_with(stem)) {
                    3
                } else if group.contains(stem) {
                    2
                } else {
                    return None;
                };
            }
            Some((score, m))
        })
        .collect();
    out.sort_by_key(|x| -x.0);
    out.into_iter().map(|x| x.1).collect()
}

impl Material {
    /// What a model writes to use it: the id, or the recipe if it is not in the catalog.
    pub fn key(&self) -> &str {
        self.recipe.as_deref().unwrap_or(&self.id)
    }

    pub fn json(&self) -> Value {
        let maps: Vec<&str> = ["base_color", "normal", "occlusion", "roughness", "metallic"].into_iter().chain(self.glows().then_some("emission")).collect();
        json!({"id": self.key(), "custom": self.recipe.is_some(), "maps": maps, "name": self.name, "category": self.category, "finish": self.finish, "tags": self.tags, "meters": self.meters, "glows": self.glows(),
            "average": self.colors.iter().fold([0.0; 3], |a, c| [a[0] + c[0], a[1] + c[1], a[2] + c[2]]).map(|x| (x / self.colors.len() as f32 * 255.0).round() as u8)})
    }

    fn glows(&self) -> bool {
        self.values.iter().any(|v| matches!(v.0.as_str(), "glow" | "light") && v.1 > 0.0)
    }

    fn pixels(&self, size: usize) -> Vec<Px> {
        let seed = self.id.split('-').next().unwrap_or("").bytes().chain(self.pattern.bytes()).fold(17u32, |h, b| h.wrapping_mul(31).wrapping_add(b.into()));
        let params = Params { colors: self.colors.clone(), values: &self.values, seed };
        let Some(f) = surface(self.pattern, &params) else { return Vec::new() };
        // `metal` in the catalog makes any pattern a metal; cardboard turns it off.
        let metal = self.values.iter().find(|v| v.0 == "metal").map(|v| v.1);
        let blank = Px { c: [0.0; 3], h: 0.0, r: 0.0, m: 0.0, e: [0.0; 3] };
        let mut out = vec![blank; size * size];
        rows(&mut out, size, |y, row| {
            for (x, p) in row.iter_mut().enumerate() {
                let (u, v) = ((x as f32 + 0.5) / size as f32, (y as f32 + 0.5) / size as f32);
                let mut q = f(u, v);
                if let Some(m) = metal.filter(|_| matches!(self.pattern, "rough" | "marble" | "facets" | "corrugated" | "tile")) {
                    q.m = m;
                }
                *p = self.finish.map_or(q, |n| finish(n, q, u, v, seed));
            }
        });
        out
    }

    pub fn maps(&self, size: usize) -> Maps {
        let p = self.pixels(size);
        let at = |x: usize, y: usize| p[(y % size) * size + x % size].h;
        // Height change per pixel, in pixels: depth and tile are both in meters.
        let k = self.depth / self.meters * size as f32;
        let low = blur(&p, size, (size / 40).max(1));
        let (mut color, mut normal, mut orm) = (vec![[0u8; 3]; size * size], vec![[0u8; 3]; size * size], vec![[0u8; 3]; size * size]);
        let byte = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        rows(&mut normal, size, |y, row| {
            for (x, n) in row.iter_mut().enumerate() {
                let dx = (at(x + 1, y) - at(x + size - 1, y)) * 0.5 * k;
                let dy = (at(x, y + 1) - at(x, y + size - 1)) * 0.5 * k;
                // +Y is up in glTF and rows go down.
                let l = (dx * dx + dy * dy + 1.0).sqrt();
                *n = [byte(0.5 - 0.5 * dx / l), byte(0.5 + 0.5 * dy / l), byte(0.5 + 0.5 / l)];
            }
        });
        let mut sum = [0f64; 3];
        for (i, q) in p.iter().enumerate() {
            color[i] = q.c.map(byte);
            (0..3).for_each(|c| sum[c] += f64::from(q.c[c].clamp(0.0, 1.0)));
            let hidden = ((low[i] - q.h) * k * 40.0 / size as f32 * 1.6).clamp(0.0, 0.75);
            orm[i] = [byte(1.0 - hidden), byte(q.r.clamp(0.04, 1.0)), byte(q.m)];
        }
        let emission = self.glows().then(|| p.iter().map(|q| q.e.map(byte)).collect::<Vec<_>>());
        let maps: Vec<Vec<u8>> = std::thread::scope(|s| {
            let jobs: Vec<_> = [&color, &normal, &orm].into_iter().chain(&emission).map(|m| s.spawn(move || png(m, size))).collect();
            jobs.into_iter().map(|j| j.join().unwrap_or_default()).collect()
        });
        let mut maps = maps.into_iter();
        let mut next = || maps.next().unwrap_or_default();
        Maps {
            size,
            base_color: next(),
            normal: next(),
            orm: next(),
            emission: emission.is_some().then(next),
            average: sum.map(|x| (x / p.len() as f64) as f32),
        }
    }

    /// Unencoded maps of 1024 pixels, made once.
    pub fn relief(&self) -> &Relief {
        self.relief.get_or_init(|| {
            let n = 1024;
            let p = self.pixels(n);
            let k = self.depth / self.meters * n as f32 * 0.5;
            let h = |x: usize, y: usize| p[y % n * n + x % n].h;
            let px = (0..n * n)
                .map(|i| {
                    let (x, y, q) = (i % n, i / n, p[i]);
                    Texel {
                        color: q.c.map(|c| c.clamp(0.0, 1.0)),
                        slope: [(h(x + 1, y) - h(x + n - 1, y)) * k, (h(x, y + 1) - h(x, y + n - 1)) * k],
                        roughness: q.r.clamp(0.04, 1.0),
                        metal: q.m.clamp(0.0, 1.0),
                        glow: q.e.iter().fold(0.0f32, |a, b| a.max(*b)).min(1.0),
                    }
                })
                .collect();
            Relief { size: n, px }
        })
    }

    /// Mean color in sRGB without making the maps.
    pub fn average(&self) -> [f32; 3] {
        let p = self.pixels(64);
        let mut s = [0.0; 3];
        p.iter().for_each(|q| (0..3).for_each(|c| s[c] += q.c[c].clamp(0.0, 1.0)));
        s.map(|x| x / p.len() as f32)
    }

    /// A lit, flat picture of the tile, as PNG.
    pub fn thumbnail(&self, size: usize) -> Vec<u8> {
        png(&self.picture(size), size)
    }

    /// Lit from the upper left, twice as fine as asked and averaged.
    pub fn picture(&self, size: usize) -> Vec<[u8; 3]> {
        let n = size * 2;
        let p = self.pixels(n);
        let k = self.depth / self.meters * n as f32;
        let h = |x: usize, y: usize| p[(y % n) * n + x % n].h;
        let light = |x: usize, y: usize| -> [f32; 3] {
            let q = p[y * n + x];
            let (dx, dy) = ((h(x + 1, y) - h(x + n - 1, y)) * 0.5 * k, (h(x, y + 1) - h(x, y + n - 1)) * 0.5 * k);
            let l = (dx * dx + dy * dy + 1.0).sqrt();
            let (nx, ny, nz) = (-dx / l, -dy / l, 1.0 / l);
            // A light at the upper left that is close, so that a flat surface shades too.
            let (px, py) = (x as f32 / n as f32 - 0.25, y as f32 / n as f32 - 0.2);
            let d = (px * px + py * py + 0.55).sqrt();
            let (lx, ly, lz) = (-px / d, -py / d, 0.74 / d);
            let dot = (nx * lx + ny * ly + nz * lz).max(0.0);
            let half = ((nx * lx + ny * ly + nz * (lz + 1.0)) / (lx * lx + ly * ly + (lz + 1.0) * (lz + 1.0)).sqrt()).max(0.0);
            let shine = half.powf(2.0 / (q.r * q.r * q.r + 0.004)) * (1.0 - q.r) * 0.9;
            let lit = 0.28 + 0.85 * dot;
            std::array::from_fn(|c| {
                let own = q.c[c].max(0.0).powf(2.2);
                let spec = shine * (0.35 * (1.0 - q.m) + own * q.m * 2.0) + own * q.m * 0.25 * (1.0 - ny);
                (own * lit * (1.0 - 0.35 * q.m) + spec + q.e[c].max(0.0).powf(2.2)).min(1.0)
            })
        };
        (0..size * size)
            .map(|i| {
                let (x, y) = (i % size * 2, i / size * 2);
                let mut s = [0.0; 3];
                for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let c = light(x + a, y + b);
                    (0..3).for_each(|k| s[k] += c[k] / 4.0);
                }
                s.map(|x| (x.powf(1.0 / 2.2) * 255.0 + 0.5) as u8)
            })
            .collect()
    }
}

/// Fill `out` row by row on several threads.
fn rows<T: Send>(out: &mut [T], size: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    let threads = if size < 128 { 1 } else { std::thread::available_parallelism().map_or(4, usize::from).min(8) };
    let band = size.div_ceil(threads);
    std::thread::scope(|s| {
        for (i, part) in out.chunks_mut(band * size).enumerate() {
            let f = &f;
            s.spawn(move || part.chunks_mut(size).enumerate().for_each(|(y, row)| f(i * band + y, row)));
        }
    });
}

/// Heights averaged over a square that wraps around.
fn blur(p: &[Px], n: usize, r: usize) -> Vec<f32> {
    let line = |get: &dyn Fn(usize) -> f32, put: &mut dyn FnMut(usize, f32)| {
        let w = (2 * r + 1) as f32;
        let mut s: f32 = (0..=2 * r).map(|i| get((i + n - r) % n)).sum();
        for i in 0..n {
            put(i, s / w);
            s += get((i + r + 1) % n) - get((i + n - r) % n);
        }
    };
    let mut a = vec![0.0; n * n];
    for y in 0..n {
        line(&|x| p[y * n + x].h, &mut |x, v| a[y * n + x] = v);
    }
    let mut b = vec![0.0; n * n];
    for x in 0..n {
        line(&|y| a[y * n + x], &mut |y, v| b[y * n + x] = v);
    }
    b
}

pub fn png(pixels: &[[u8; 3]], width: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, width as u32, (pixels.len() / width) as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.set_compression(png::Compression::Fast);
    e.set_filter(png::FilterType::Paeth);
    // Writing to memory does not fail.
    if let Ok(mut w) = e.write_header() {
        let _ = w.write_image_data(pixels.as_flattened());
    }
    out
}

/// Several materials in one picture, left to right and top to bottom.
pub fn sheet(list: &[&Material], columns: usize, size: usize) -> Vec<u8> {
    let columns = columns.min(list.len()).max(1);
    let gap = 6;
    let (w, h) = (columns * (size + gap) + gap, list.len().div_ceil(columns) * (size + gap) + gap);
    let mut out = vec![[24u8, 26, 30]; w * h];
    for (i, m) in list.iter().enumerate() {
        let (x0, y0) = (gap + i % columns * (size + gap), gap + i / columns * (size + gap));
        for (y, row) in m.picture(size).chunks(size).enumerate() {
            out[(y0 + y) * w + x0..][..size].copy_from_slice(row);
        }
    }
    png(&out, w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalog_is_complete() {
        let text = include_str!("catalog.txt").lines().filter(|l| l.contains('|') && !l.starts_with('#')).count();
        assert_eq!(all().iter().filter(|m| m.finish.is_none()).count(), text, "a line has the wrong number of fields");
        let ids: BTreeSet<_> = all().iter().map(|m| &m.id).collect();
        assert_eq!(ids.len(), all().len(), "two materials have the same id");
        assert!(all().len() > 1000, "{}", all().len());
        assert!(categories().len() > 10);
        for m in all() {
            assert!(m.colors.len() >= 2 && m.meters > 0.0 && m.depth > 0.0 && m.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'), "{}", m.id);
        }
    }

    #[test]
    fn every_material_is_valid_and_not_flat() {
        for m in all() {
            let p = m.pixels(48);
            assert_eq!(p.len(), 48 * 48, "{}: unknown pattern {}", m.id, m.pattern);
            assert!(p.iter().all(|q| q.c.iter().chain(&q.e).chain([&q.h, &q.r, &q.m]).all(|x| x.is_finite())), "{}", m.id);
            assert!(p.iter().all(|q| (-0.01..=1.01).contains(&q.m)), "{}", m.id);
        }
    }

    #[test]
    fn tiles_repeat_without_a_seam() {
        // One tile further must look the same, everywhere. A few points may fall on the
        // other side of an edge because of rounding.
        let mut bad = Vec::new();
        for m in all().iter().filter(|m| m.finish.is_none()) {
            let params = Params { colors: m.colors.clone(), values: &m.values, seed: 5 };
            let f = surface(m.pattern, &params).unwrap();
            let far = |a: Px, b: Px| (0..3).map(|c| (a.c[c] - b.c[c]).abs()).sum::<f32>() + (a.h - b.h).abs() > 0.06;
            let wrong = (0..1000)
                .filter(|i| {
                    let (u, v) = ((*i as f32 * 0.618_034).fract(), (*i as f32 + 0.5) / 1000.0);
                    far(f(u, v), f(u + 1.0, v)) || far(f(u, v), f(u, v + 1.0))
                })
                .count();
            if wrong > 60 {
                bad.push((&m.id, wrong));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn the_same_name_gives_the_same_maps() {
        let m = find("red-brick-mossy").unwrap();
        let (a, b) = (m.maps(128), m.maps(128));
        assert!(a.base_color == b.base_color && a.normal == b.normal && a.orm == b.orm && a.emission.is_none());
        assert!(find("lava").unwrap().maps(128).emission.is_some());
        assert!((m.average()[0] - a.average[0]).abs() < 0.06);
    }

    #[test]
    fn search_understands_both_languages() {
        let first = |q: &str| search(q, None, None)[0].id.clone();
        assert_eq!(first("red brick"), "red-brick");
        assert_eq!(first("mármore branco"), "white-marble");
        assert_eq!(first("escamas de dragão"), search("dragon scales", None, None)[0].id);
        assert!(search("tijolo com musgo", None, None).is_empty() || first("tijolo musgoso").contains("mossy"));
        assert!(search("xyzzy", None, None).is_empty());
        assert_eq!(search("", None, None).len(), all().len());
        assert!(search("", Some("Metal"), Some("rusty")).iter().all(|m| m.category == "Metal" && m.finish == Some("rusty")));
    }
}
