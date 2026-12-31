//! Texture baking on the CPU: color, ambient occlusion, tangent-space normals, roughness,
//! metal and light from a model, or from a detailed version of it, into one atlas, plus the
//! textured GLB.
//!
//! The caller describes the model as [`Part`]s, in the order of the primitives of the
//! GLB it already exports. [`bake`] unwraps them, fills the [`Maps`] and
//! [`textured_glb`] swaps the vertex streams of that GLB for textured ones.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use geomeshy_core::{Rgb, Vec3};
use geomeshy_mesh::uv::{unwrap, UvMap, UvOptions, UvReport};
use geomeshy_mesh::{spatial::Bvh, Group, Mesh};
use geomeshy_render::photo::Rays;

mod glb;
mod image;
mod light;

pub use glb::{lit_glb, textured_glb};
pub use image::{layout, Glow, Map};
pub use light::{Kind, Lamp, Light};

pub type Result<T> = std::result::Result<T, String>;

/// A material at one place of a surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Linear color.
    pub color: Rgb,
    /// Along the first direction of the skin, along the second, and out of the surface.
    pub relief: Vec3,
    /// The two directions of the picture in space: right and up.
    pub axes: [Vec3; 2],
    /// 1 is open, less is inside of a joint.
    pub open: f64,
    pub roughness: f64,
    pub metal: f64,
    /// Linear light it gives off.
    pub glow: Rgb,
}

/// A material that changes from point to point: position, face normal and size of the
/// sample in meters to a [`Look`].
#[derive(Clone)]
pub struct Skin(pub Arc<dyn Fn(Vec3, Vec3, f64) -> Look + Send + Sync>);

impl std::fmt::Debug for Skin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Skin")
    }
}

/// One GLB primitive: triangles with their own corners.
#[derive(Clone, Debug)]
pub struct Part {
    /// Pairs a part with the detailed parts of the same name.
    pub name: String,
    /// Material slot: detail in one slot never colors another. Detail in a slot the
    /// model does not use goes to every part of that name.
    pub slot: String,
    /// Parts only shade others of the same space (one per movable object).
    pub space: usize,
    pub p: Vec<[Vec3; 3]>,
    pub n: Vec<[Vec3; 3]>,
    /// Linear color of each corner, without occlusion.
    pub c: Vec<[Rgb; 3]>,
    /// Linear material color multiplied into the texture.
    pub tint: Rgb,
    /// Occlusion strength.
    pub ao: f64,
    pub roughness: f64,
    pub metal: f64,
    /// Linear light it gives off.
    pub glow: Rgb,
    /// Takes the place of the colors, roughness, metal and glow above.
    pub skin: Option<Skin>,
}

impl Default for Part {
    fn default() -> Self {
        Part {
            name: String::new(),
            slot: String::new(),
            space: 0,
            p: Vec::new(),
            n: Vec::new(),
            c: Vec::new(),
            tint: [1.0; 3],
            ao: 1.0,
            roughness: 0.8,
            metal: 0.0,
            glow: [0.0; 3],
            skin: None,
        }
    }
}

/// Occlusion settings of one space. `None` distance is 15% of its diagonal.
#[derive(Clone, Copy, Debug, Default)]
pub struct Space {
    pub ao_distance: Option<f64>,
    pub ground: Option<f64>,
    /// Place in the scene. Only light crosses from one space to another.
    pub at: Vec3,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BakeOptions {
    pub uv: UvOptions,
    pub color: bool,
    pub ao: bool,
    /// Only written when there is a detailed model or a skin: without them it would be flat.
    pub normal: bool,
    /// Occlusion, roughness and metal in one map. `None` writes it when there is a skin.
    pub orm: Option<bool>,
    /// Light to bake into a map of its own.
    pub light: Option<Light>,
    /// Side of the light map; `None` is half of the others.
    pub light_size: Option<usize>,
    /// Directions each texel of the light map looks at.
    pub light_rays: usize,
    /// Multiply occlusion into the color instead of writing its own map.
    pub ao_in_color: bool,
    /// Occlusion directions over the hemisphere.
    pub rays: usize,
    /// Occlusion reach in meters, instead of the setting of each space.
    pub ao_distance: Option<f64>,
    /// Farthest distance between the model and its detailed version, in meters.
    /// `None` is 3% of the diagonal of each part.
    pub cage: Option<f64>,
    /// Color and normal samples per texel side.
    pub samples: usize,
}

impl Default for BakeOptions {
    fn default() -> Self {
        BakeOptions {
            uv: UvOptions::default(),
            color: true,
            ao: true,
            normal: true,
            orm: None,
            light: None,
            light_size: None,
            light_rays: 256,
            ao_in_color: false,
            rays: 64,
            ao_distance: None,
            cage: None,
            samples: 2,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Maps {
    pub color: Option<Map>,
    pub ao: Option<Map>,
    pub normal: Option<Map>,
    /// Occlusion, roughness and metal in red, green and blue.
    pub orm: Option<Map>,
    /// Light of glowing skins and materials, sRGB.
    pub glow: Option<Map>,
    /// Linear light. Texture color times light is the lit surface.
    pub light: Option<Glow>,
    /// Color with the light in it, sRGB, for a look at the result.
    pub lit: Option<Map>,
}

#[derive(Clone, Debug)]
pub struct Bake {
    pub uv: UvMap,
    pub report: UvReport,
    pub maps: Maps,
    /// Unit tangent of each corner, in face order. The bitangent is `n x t`.
    pub tangents: Vec<[Vec3; 3]>,
    /// Texels baked, and how many of them found no detailed surface within the cage.
    pub texels: usize,
    pub missed: usize,
    /// Texels of the light map, and how many of them lie inside of the model.
    pub lit: (usize, usize),
}

impl Bake {
    /// Charts in distinct colors, for a look at the layout.
    pub fn layout(&self) -> Map {
        image::layout(&self.uv)
    }
}

/// Atlas of the parts. Triangles are numbered part after part.
pub fn atlas(parts: &[Part], o: &UvOptions) -> Result<(UvMap, UvReport)> {
    let mut m = Mesh { groups: Some(Vec::new()), ..Default::default() };
    for (i, part) in parts.iter().enumerate() {
        let start = m.f.len();
        for t in &part.p {
            let k = m.v.len() as u32;
            // Spaces overlap at their origins; a seam between parts keeps them apart.
            m.v.extend(t);
            m.f.push([k, k + 1, k + 2]);
            m.c.push([1.0; 3]);
        }
        m.groups.as_mut().unwrap().push(Group { name: format!("{i}"), start, end: m.f.len() });
    }
    let map = unwrap(&m, o)?;
    let report = map.report(&m)?;
    Ok((map, report))
}

/// Triangles with area, ready for rays.
struct Surface {
    bvh: Bvh,
    /// (part, triangle) of each BVH face.
    face: Vec<(usize, usize)>,
    high: bool,
}

impl Surface {
    fn new(low: &[Part], high: &[Part], from: &[(bool, usize)]) -> Result<Option<Surface>> {
        let mut m = Mesh::default();
        let mut face = Vec::new();
        for &(h, i) in from {
            for (t, p) in if h { &high[i] } else { &low[i] }.p.iter().enumerate() {
                if (p[1] - p[0]).cross(p[2] - p[0]).length() <= 1e-18 {
                    continue;
                }
                let k = m.v.len() as u32;
                m.v.extend(p);
                m.f.push([k, k + 1, k + 2]);
                m.c.push([1.0; 3]);
                face.push((i, t));
            }
        }
        if face.is_empty() {
            return Ok(None);
        }
        // Three corners per triangle would hit the vertex limit of the BVH first.
        Ok(Some(Surface { bvh: Bvh::new(&weld(&m)).map_err(|e| format!("bake: {e}"))?, face, high: from.iter().all(|f| f.0) }))
    }
}

/// Join corners at identical positions; faces keep their order.
fn weld(m: &Mesh) -> Mesh {
    let mut ids: HashMap<[u64; 3], u32> = HashMap::with_capacity(m.v.len() / 2);
    let mut v = Vec::new();
    let slot: Vec<u32> = m
        .v
        .iter()
        .map(|p| {
            *ids.entry(p.to_array().map(f64::to_bits)).or_insert_with(|| {
                v.push(*p);
                v.len() as u32 - 1
            })
        })
        .collect();
    Mesh::with_colors(v, m.f.iter().map(|t| t.map(|i| slot[i as usize])).collect(), m.c.clone())
}

/// Detailed parts for every low part: by name when names match, otherwise all of them,
/// and by material slot within a name. Parts without detail stand for themselves.
fn sources(low: &[Part], high: &[Part]) -> Result<Vec<Vec<(bool, usize)>>> {
    let names: BTreeSet<&str> = low.iter().map(|p| p.name.as_str()).collect();
    let known = high.iter().filter(|p| names.contains(p.name.as_str())).count();
    let quote = |v: BTreeSet<&str>| v.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", ");
    let any = known == 0;
    if any && !high.is_empty() && low.iter().any(|p| p.space != low[0].space) {
        return Err(format!("build_high() must use the object names of build(): {}", quote(names)));
    }
    if !any && known < high.len() {
        let lost = high.iter().map(|p| p.name.as_str()).filter(|n| !names.contains(n)).collect();
        return Err(format!("build_high() has parts that build() does not: {}; the names are {}", quote(lost), quote(names)));
    }
    let same = |a: &Part, b: &Part| any || a.name == b.name;
    Ok(low
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let own: Vec<_> = high
                .iter()
                .enumerate()
                .filter(|(_, h)| same(h, l) && (h.slot == l.slot || !low.iter().any(|x| same(h, x) && x.slot == h.slot)))
                .map(|(h, _)| (true, h))
                .collect();
            if own.is_empty() { vec![(false, i)] } else { own }
        })
        .collect())
}

fn diagonal(parts: &[&Part]) -> f64 {
    let mut it = parts.iter().flat_map(|p| p.p.iter().flatten());
    let Some(&first) = it.next() else { return 0.0 };
    let (lo, hi) = it.fold((first, first), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    (hi - lo).length()
}

/// Shared by corners that meet smoothly inside a chart, so the GLB can reuse vertices.
fn tangents(parts: &[Part], uv: &UvMap) -> Vec<[Vec3; 3]> {
    let key = |f: usize, p: Vec3, n: Vec3| {
        (uv.chart[f], p.to_array().map(|x| (x * 1e5).round() as i64), n.to_array().map(|x| (x * 1e3).round() as i32))
    };
    let faces = || parts.iter().flat_map(|q| q.p.iter().zip(&q.n)).enumerate();
    let mut sum: HashMap<_, Vec3> = HashMap::new();
    for (f, (p, n)) in faces() {
        let t = uv.uv[f];
        let (a, b) = ([t[1][0] - t[0][0], t[1][1] - t[0][1]], [t[2][0] - t[0][0], t[2][1] - t[0][1]]);
        let det = a[0] * b[1] - a[1] * b[0];
        if det == 0.0 {
            continue;
        }
        let along = ((p[1] - p[0]) * b[1] - (p[2] - p[0]) * a[1]) / det;
        // Weighted by the surface, not by the density of the atlas.
        let along = along / along.length().max(1e-300) * (p[1] - p[0]).cross(p[2] - p[0]).length();
        for k in 0..3 {
            *sum.entry(key(f, p[k], n[k])).or_insert(Vec3::ZERO) += along;
        }
    }
    faces()
        .map(|(f, (p, n))| {
            std::array::from_fn(|k| {
                let s = sum.get(&key(f, p[k], n[k])).copied().unwrap_or(Vec3::ZERO);
                let t = s - n[k] * n[k].dot(s);
                if t.length() > s.length() * 1e-6 && t.length() > 0.0 {
                    return t.normalize();
                }
                let side = if n[k].x.abs() < 0.8 { Vec3::X } else { Vec3::Y };
                side.cross(n[k]).normalize()
            })
        })
        .collect()
}

fn blend(v: &[Vec3; 3], w: [f64; 3]) -> Vec3 {
    v[0] * w[0] + v[1] * w[1] + v[2] * w[2]
}

/// Bake `low`, taking detail from `high` when it is not empty.
pub fn bake(low: &[Part], high: &[Part], spaces: &[Space], o: &BakeOptions) -> Result<Bake> {
    if !(1..=4).contains(&o.samples) || !(1..=1024).contains(&o.rays) {
        return Err("bake: samples must be 1 to 4 and rays 1 to 1024".into());
    }
    if o.uv.size > 4096 {
        return Err("bake: size must be at most 4096".into());
    }
    if [o.cage, o.ao_distance].iter().flatten().any(|x| !x.is_finite() || *x <= 0.0) {
        return Err("bake: cage and ao distance must be positive".into());
    }
    if low.iter().any(|p| p.space >= spaces.len()) {
        return Err("bake: part without a space".into());
    }
    let light_size = o.light_size.unwrap_or((o.uv.size / 2).max(64));
    if o.light.is_some() && !((64..=4096).contains(&light_size) && (1..=4096).contains(&o.light_rays)) {
        return Err("bake: light size must be 64 to 4096 and light rays 1 to 4096".into());
    }
    let sources = sources(low, high)?;
    let (uv, report) = atlas(low, &o.uv)?;
    // World size of a texel.
    let texel = 1.0 / report.density[0].max(1e-300);
    let tangents = tangents(low, &uv);

    // One search structure per distinct set of parts.
    let mut built: BTreeMap<Vec<(bool, usize)>, Option<Surface>> = BTreeMap::new();
    let mut shade: Vec<(Vec<(bool, usize)>, f64)> = Vec::new();
    for (s, space) in spaces.iter().enumerate() {
        let all: BTreeSet<(bool, usize)> =
            low.iter().zip(&sources).filter(|(p, _)| p.space == s).flat_map(|(_, f)| f.iter().copied()).collect();
        let reach = o.ao_distance.or(space.ao_distance).unwrap_or_else(|| {
            0.15 * diagonal(&low.iter().filter(|p| p.space == s).collect::<Vec<_>>())
        });
        shade.push((all.into_iter().collect(), reach));
    }
    let wanted = sources.iter().filter(|f| f.iter().any(|x| x.0)).chain(shade.iter().filter(|_| o.ao).map(|s| &s.0));
    for from in wanted {
        if !built.contains_key(from) {
            built.insert(from.clone(), Surface::new(low, high, from)?);
        }
    }
    let part_of: Vec<(usize, usize)> =
        low.iter().enumerate().flat_map(|(i, p)| (0..p.p.len()).map(move |t| (i, t))).collect();
    let cages: Vec<f64> = low.iter().map(|p| o.cage.unwrap_or_else(|| 0.03 * diagonal(&[p]))).collect();
    let dirs: Vec<Vec3> = (0..o.rays * 2)
        .map(|i| {
            let y = 1.0 - (i as f64 + 0.5) / o.rays as f64;
            let (a, q) = (i as f64 * 2.399963, (1.0 - y * y).sqrt());
            Vec3::new(a.cos() * q, y, a.sin() * q).normalize()
        })
        .collect();

    // Blocked and total weight of the directions `start, start + step, ...`.
    let occlusion = |t: &Texel, start: usize, step: usize| -> (f64, f64) {
        let (from, reach) = &shade[t.space as usize];
        let Some(s) = built.get(from).and_then(Option::as_ref) else { return (0.0, 0.0) };
        let (n, flat, ground) = (wide(t.n), wide(t.flat), spaces[t.space as usize].ground);
        let from = wide(t.at) + flat * (reach * 0.004);
        let (mut hit, mut total) = (0.0, 0.0);
        for d in dirs.iter().skip(start).step_by(step) {
            let w = d.dot(n);
            if w <= 0.02 {
                continue;
            }
            total += w;
            // Directions under the real face only exist because of its smooth normal.
            if d.dot(flat) <= 0.01 {
                continue;
            }
            if let Some(x) = s.bvh.first_hit(from, *d, *reach) {
                hit += w * (1.0 - x / reach);
            } else if ground.is_some_and(|g| d.y < 0.0 && (from.y - g) / -d.y < *reach) {
                hit += w * 0.7;
            }
        }
        (hit, total)
    };

    /// What one sample sees.
    struct Seen {
        c: Rgb,
        /// Tangent-space normal.
        local: Vec3,
        at: Vec3,
        n: Vec3,
        flat: Vec3,
        open: f64,
        /// Roughness and metal.
        rm: [f64; 2],
        glow: Rgb,
        missed: bool,
    }
    let look = |f: usize, w: [f64; 3], width: f64| -> Seen {
        let (pi, t) = part_of[f];
        let part = &low[pi];
        let at = blend(&part.p[t], w);
        let n = blend(&part.n[t], w).normalize();
        let tan = blend(&tangents[f], w).normalize();
        // Interpolated corner bitangents, as a viewer computes them.
        let bit = blend(&std::array::from_fn(|k| part.n[t][k].cross(tangents[f][k])), w).normalize();
        let color = |p: &Part, t: usize, w: [f64; 3]| -> Rgb {
            std::array::from_fn(|k| (0..3).map(|i| p.c[t][i][k] * w[i]).sum::<f64>() * p.tint[k])
        };
        let mut hit = None;
        let from = &sources[pi];
        if let Some(s) = built.get(from).and_then(Option::as_ref).filter(|s| s.high) {
            let cage = cages[pi];
            hit = s
                .bvh
                .raycast(at + n * cage, -n, cage * 2.0, true)
                .ok()
                .flatten()
                .or_else(|| s.bvh.nearest(at, cage).ok().flatten().filter(|h| h.normal.dot(n) > 0.0))
                .map(|h| (h, s.face[h.face]));
        }
        let missed = hit.is_none() && from[0].0;
        let (of, mut c, mut normal, at, flat) = match hit {
            Some((h, (i, t))) => {
                (&high[i], color(&high[i], t, h.barycentric), blend(&high[i].n[t], h.barycentric).normalize(), h.point, h.normal)
            }
            None => {
                let p = &part.p[t];
                (part, color(part, t, w), n, at, (p[1] - p[0]).cross(p[2] - p[0]).normalize())
            }
        };
        let (mut open, mut rm, mut glow) = (1.0, [of.roughness, of.metal], of.glow);
        let smooth = normal;
        if let Some(skin) = &of.skin {
            let l = skin.0(at, flat, width);
            (c, open, rm, glow) = (l.color, l.open, [l.roughness, l.metal], l.glow);
            // The relief lies on the smooth surface, turned as little as possible.
            let along = l.axes.map(|a| a - normal * a.dot(normal)).map(|a| a / a.length().max(1e-9));
            let bent = along[0] * l.relief.x + along[1] * l.relief.y + normal * l.relief.z;
            normal = if bent.length() > 1e-9 { bent.normalize() } else { normal };
        }
        // Exact inverse of `t x + b y + n z`, also where the three are not square.
        let det = tan.dot(bit.cross(n));
        let mut local = if det.abs() > 1e-9 {
            Vec3::new(normal.dot(bit.cross(n)), normal.dot(n.cross(tan)), normal.dot(tan.cross(bit))) / det
        } else {
            Vec3::Z
        };
        local.z = local.z.max(0.0);
        local = if local.length() > 1e-9 { local.normalize() } else { Vec3::Z };
        Seen { c, local, at, n: smooth, flat, open, rm, glow, missed }
    };

    let size = o.uv.size;
    let width = texel / o.samples as f64;
    let mut texels = raster(&uv, size, o.samples, |i, under| {
        let (mut c, mut n, mut count, mut missed) = ([0.0; 3], Vec3::ZERO, 0.0, false);
        let (mut open, mut rm, mut glow) = (0.0, [0.0; 2], [0.0; 3]);
        let mut first = None;
        for &(f, w) in under.iter().filter(|u| u.0 != u32::MAX) {
            let s = look(f as usize, w, width);
            count += 1.0;
            n += s.local;
            missed |= s.missed;
            open += s.open;
            (0..2).for_each(|k| rm[k] += s.rm[k]);
            (0..3).for_each(|k| (c[k], glow[k]) = (c[k] + s.c[k], glow[k] + s.glow[k]));
            first.get_or_insert((f as usize, s));
        }
        let (f, s) = first?;
        let part = part_of[f].0;
        Some(Texel {
            i: i as u32,
            chart: uv.chart[f],
            space: low[part].space as u32,
            strength: low[part].ao as f32,
            c: c.map(|v| (v / count) as f32),
            local: narrow(n.normalize()),
            at: narrow(s.at),
            n: narrow(s.n),
            flat: narrow(s.flat),
            open: (open / count) as f32,
            rm: rm.map(|v| (v / count) as f32),
            glow: glow.map(|v| (v / count) as f32),
            missed,
        })
    })?;
    texels.sort_unstable_by_key(|t| t.i);
    let missed = texels.iter().filter(|t| t.missed).count();
    // Neighbors farther apart lie across a step in the surface.
    let mut ao = if o.ao { filtered(&texels, size, 4.0 * texel, &occlusion) } else { Vec::new() };
    ao.iter_mut().zip(&texels).for_each(|(a, t)| *a *= t.open as f64);
    let shaded = |k: usize, x: f32| if o.ao_in_color && o.ao { x as f64 * ao[k] } else { x as f64 };
    let write = |channels: usize, get: &dyn Fn(usize) -> [f64; 3]| {
        image::Map::spread(size, channels, texels.iter().enumerate().map(|(k, t)| (t.i as usize, get(k))), o.uv.padding.max(1))
    };
    let skins = low.iter().enumerate().any(|(i, p)| {
        sources[i].iter().any(|&(h, k)| if h { &high[k] } else { &low[k] }.skin.is_some()) || p.skin.is_some()
    });
    let grow = o.uv.padding.max(1);
    let (light, lit) = match &o.light {
        Some(l) => {
            let (map, count) = lighting(low, spaces, &uv, l, light_size, o.light_rays, texel, &part_of, &|f, w, width| {
                let s = look(f, w, width);
                (s.c, s.glow)
            })?;
            (Some(map), count)
        }
        None => (None, (0, 0)),
    };
    let sun = |t: &Texel| -> [f64; 3] {
        let at = [t.i as usize % size, t.i as usize / size].map(|x| (x as f64 + 0.5) / size as f64);
        let l = light.as_ref().map_or([1.0; 3], |l| l.at(at));
        let own = o.light.as_ref().map_or(1.0, |l| l.glow);
        std::array::from_fn(|k| image::srgb(t.c[k] as f64 * l[k] + t.glow[k] as f64 * own))
    };
    let apart = o.ao && !(o.ao_in_color && o.color);
    let maps = Maps {
        color: o.color.then(|| write(3, &|k| texels[k].c.map(|x| image::srgb(shaded(k, x))))),
        ao: apart.then(|| write(1, &|k| [ao[k]; 3])),
        normal: (o.normal && (!high.is_empty() || skins)).then(|| write(3, &|k| texels[k].local.map(|x| x as f64 * 0.5 + 0.5))),
        orm: o.orm.unwrap_or(skins).then(|| {
            write(3, &|k| [if apart { ao[k] } else { 1.0 }, texels[k].rm[0] as f64, texels[k].rm[1] as f64])
        }),
        // A plain glowing material is one color, which the file holds without a map.
        glow: (skins && o.color && texels.iter().any(|t| t.glow.iter().any(|x| *x > 0.0)))
            .then(|| write(3, &|k| texels[k].glow.map(|x| image::srgb(x as f64)))),
        lit: light.is_some().then(|| image::Map::spread(size, 3, texels.iter().map(|t| (t.i as usize, sun(t))), grow)),
        light,
    };
    Ok(Bake { uv, report, maps, tangents, texels: texels.len(), missed, lit })
}

/// Color and own light of a face at a point, for a sample of a size in meters.
type Shade<'a> = &'a (dyn Fn(usize, [f64; 3], f64) -> (Rgb, Rgb) + Sync);

/// The light map, its texels and how many of them are buried.
#[allow(clippy::too_many_arguments)]
fn lighting(low: &[Part], spaces: &[Space], uv: &UvMap, l: &Light, size: usize, rays: usize, texel: f64, part_of: &[(usize, usize)], shade: Shade) -> Result<(Glow, (usize, usize))> {
    let parts = light::placed(low, spaces);
    let all = Rays::new(parts.iter().flat_map(|p| p.p.iter().copied()));
    let step = texel * uv.options.size as f64 / size as f64;
    const FINE: usize = 4;
    let mut texels = raster(uv, size, FINE, |i, under| {
        // The covered sample closest to the middle; thin charts often miss the middle itself.
        let off = |k: usize| [k % FINE, k / FINE].map(|x| (2 * x + 1).abs_diff(FINE)).iter().sum::<usize>();
        let (_, &(f, w)) = under.iter().enumerate().filter(|(_, u)| u.0 != u32::MAX).min_by_key(|(k, _)| off(*k))?;
        let (pi, t) = part_of[f as usize];
        let p = &parts[pi].p[t];
        let (color, glow) = shade(f as usize, w, step);
        let flat = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
        let n = blend(&parts[pi].n[t], w).normalize();
        Some(light::lit(i, uv.chart[f as usize], blend(p, w), n, flat, color, glow.map(|x| x * l.glow)))
    })?;
    texels.sort_unstable_by_key(|t| t.i);
    let lift = (diagonal(&parts.iter().collect::<Vec<_>>()) * 1e-5).max(1e-5);
    let scene = light::Scene { light: l, rays: &all, uv, size, step, lift };
    let solved = scene.solve(&texels, rays);
    let buried = solved.iter().filter(|x| x.is_none()).count();
    let open = texels.iter().zip(&solved).filter_map(|(t, x)| x.map(|x| (t.i as usize, x.map(f64::from))));
    // Light goes on under walls and furniture, so nothing dark bleeds out at their feet.
    Ok((Glow::spread(size, open, 16), (texels.len(), buried)))
}

/// Calls `f` for every texel a chart covers, with the face and weights under each of its
/// samples (`u32::MAX` where there is none). In no particular order.
fn raster<T: Send>(uv: &UvMap, size: usize, samples: usize, f: impl Fn(usize, &[(u32, [f64; 3])]) -> Option<T> + Sync) -> Result<Vec<T>> {
    let fine = size * samples;
    const BAND: usize = 8;
    let bands = size.div_ceil(BAND);
    let px: Vec<[[f64; 2]; 3]> = uv.uv.iter().map(|t| t.map(|p| p.map(|x| x * fine as f64))).collect();
    let mut bins: Vec<Vec<u32>> = vec![Vec::new(); bands];
    let row = |y: f64| ((y / (BAND * samples) as f64).max(0.0) as usize).min(bands - 1);
    for (f, t) in px.iter().enumerate().filter(|(f, _)| uv.chart[*f] != u32::MAX) {
        let (lo, hi) = (t[0][1].min(t[1][1]).min(t[2][1]), t[0][1].max(t[1][1]).max(t[2][1]));
        (row(lo)..=row(hi)).for_each(|b| bins[b].push(f as u32));
    }
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<T>> = Mutex::new(Vec::new());
    let work = || loop {
        let b = next.fetch_add(1, Ordering::Relaxed);
        if b >= bands {
            break;
        }
        // Face under every sample of this band of rows.
        let top = b * BAND * samples;
        let rows = (BAND * samples).min(fine - top);
        let mut under: Vec<(u32, [f64; 3])> = vec![(u32::MAX, [0.0; 3]); rows * fine];
        for &f in &bins[b] {
            let t = &px[f as usize];
            let area = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0]);
            let span = |k: usize, lo: f64, hi: f64| {
                let (a, z) = (t[0][k].min(t[1][k]).min(t[2][k]), t[0][k].max(t[1][k]).max(t[2][k]));
                ((a - 0.5).ceil().max(lo) as usize)..((z - 0.5).floor().min(hi) + 1.0).max(0.0) as usize
            };
            for y in span(1, top as f64, (top + rows) as f64 - 1.0) {
                for x in span(0, 0.0, fine as f64 - 1.0) {
                    let c = [x as f64 + 0.5, y as f64 + 0.5];
                    let side = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                    let w = [side(t[1], t[2]) / area, side(t[2], t[0]) / area, side(t[0], t[1]) / area];
                    if w.iter().all(|x| *x >= -1e-9) {
                        under[(y - top) * fine + x] = (f, w.map(|x| x.max(0.0)));
                    }
                }
            }
        }
        let mut out = Vec::new();
        let mut own = vec![(u32::MAX, [0.0; 3]); samples * samples];
        for y in 0..rows / samples {
            for x in 0..size {
                for (i, u) in own.iter_mut().enumerate() {
                    *u = under[(y * samples + i / samples) * fine + x * samples + i % samples];
                }
                out.extend(f((top / samples + y) * size + x, &own));
            }
        }
        if let Ok(mut d) = done.lock() {
            d.extend(out);
        }
    };
    std::thread::scope(|sc| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            sc.spawn(work);
        }
    });
    done.into_inner().map_err(|e| e.to_string())
}

/// One baked texel. Single precision: a 4096 atlas has sixteen million of them.
struct Texel {
    i: u32,
    chart: u32,
    space: u32,
    strength: f32,
    /// Linear color.
    c: [f32; 3],
    /// Tangent-space normal.
    local: [f32; 3],
    /// Where occlusion is measured: position, shading normal and face normal.
    at: [f32; 3],
    n: [f32; 3],
    flat: [f32; 3],
    /// Occlusion of the skin itself.
    open: f32,
    rm: [f32; 2],
    glow: [f32; 3],
    missed: bool,
}

fn narrow(v: Vec3) -> [f32; 3] {
    v.to_array().map(|x| x as f32)
}
fn wide(v: [f32; 3]) -> Vec3 {
    Vec3::new(v[0] as f64, v[1] as f64, v[2] as f64)
}

/// Remaining light of each texel. Inside smooth areas every texel of a 2x2 block casts a
/// different quarter of the directions, and a 1-2-1 kernel, which weighs the four quarters
/// equally, puts them together. Borders and steps cast all of them.
fn filtered(texels: &[Texel], size: usize, step: f64, cast: &(dyn Fn(&Texel, usize, usize) -> (f64, f64) + Sync)) -> Vec<f64> {
    let mut slot = vec![u32::MAX; size * size];
    texels.iter().enumerate().for_each(|(k, t)| slot[t.i as usize] = k as u32);
    let quarter = |t: &Texel| (t.i as usize % size % 2) + 2 * (t.i as usize / size % 2);
    // The nine texels around one, when all of them continue its surface.
    let around = |t: &Texel| -> Option<[usize; 9]> {
        let (x, y) = (t.i as usize % size, t.i as usize / size);
        if x == 0 || y == 0 || x + 1 == size || y + 1 == size {
            return None;
        }
        let mut out = [0; 9];
        for (k, o) in out.iter_mut().enumerate() {
            let s = slot[(y + k / 3 - 1) * size + x + k % 3 - 1];
            let n = texels.get(s as usize)?;
            if n.chart != t.chart || (wide(n.at) - wide(t.at)).length() > step || wide(n.n).dot(wide(t.n)) < 0.95 {
                return None;
            }
            *o = s as usize;
        }
        Some(out)
    };
    let mut sums = vec![(0.0, 0.0); texels.len()];
    parallel(&mut sums, |k| cast(&texels[k], quarter(&texels[k]), 4));
    let mut out = vec![0.0; texels.len()];
    parallel(&mut out, |k| {
        let t = &texels[k];
        let (hit, total) = match around(t) {
            Some(near) => near.iter().enumerate().fold((0.0, 0.0), |(h, n), (j, &s)| {
                let w = [1.0, 2.0, 1.0][j % 3] * [1.0, 2.0, 1.0][j / 3];
                (h + w * sums[s].0, n + w * sums[s].1)
            }),
            None => (0..4).fold(sums[k], |(h, n), q| {
                if q == quarter(t) {
                    return (h, n);
                }
                let (a, b) = cast(t, q, 4);
                (h + a, n + b)
            }),
        };
        1.0 - t.strength as f64 * (hit / f64::max(total, 1e-6) * 1.25).min(1.0)
    });
    out
}

/// Fill a slice from its indices on every core.
fn parallel<T: Send>(out: &mut [T], f: impl Fn(usize) -> T + Sync) {
    const CHUNK: usize = 1024;
    let queue = Mutex::new(out.chunks_mut(CHUNK).enumerate());
    std::thread::scope(|sc| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            sc.spawn(|| loop {
                let Some((j, part)) = queue.lock().ok().and_then(|mut q| q.next()) else { break };
                part.iter_mut().enumerate().for_each(|(i, x)| *x = f(j * CHUNK + i));
            });
        }
    });
}

#[cfg(test)]
mod tests;
