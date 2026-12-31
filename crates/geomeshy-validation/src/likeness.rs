//! A model against its reference at the same scale: side by side, overlaid, as silhouettes, with
//! height lines and close-ups of the parts that differ most.
//!
//! The reference is measured once, in pixels, in the model's `const REFERENCE` (docs/likeness.md).
use std::path::{Path, PathBuf};

use geomeshy_core::Vec3;
use geomeshy_mesh::Mesh;
use geomeshy_render::{render, view_angles, Image, RenderOptions, Style};
use serde_json::{json, Map, Value};

use crate::{round, Result};

/// Pixels of one flat view of a reference, to meters.
#[derive(Clone, Copy, Debug)]
pub struct Drawing {
    yaw: f64,
    pitch: f64,
    /// Column of the body axis.
    pub center: f64,
    /// Row of the ground.
    pub floor: f64,
    /// Meters per pixel.
    pub scale: f64,
    pub origin: Vec3,
}

impl Drawing {
    /// `view` as in renders: front, side (seen from +X), back or "YAW,PITCH".
    pub fn new(view: &str, center: f64, floor: f64, top: f64, height: f64, origin: Vec3) -> Result<Drawing> {
        let (yaw, pitch) = view_angles(view).ok_or_else(|| format!("drawing: view is front, side, back or \"YAW,PITCH\", not \"{view}\""))?;
        let scale = height / (floor - top);
        if !(scale.is_finite() && scale > 0.0 && center.is_finite()) {
            return Err("drawing: floor must be a row below top, and height above 0".into());
        }
        Ok(Drawing { yaw, pitch, center, floor, scale, origin })
    }
    /// Image right in the scene.
    fn right(&self) -> Vec3 {
        let (s, c) = match self.yaw {
            y if y == 90.0 => (1.0, 0.0),
            y if y == 180.0 => (0.0, -1.0),
            y => y.to_radians().sin_cos(),
        };
        Vec3::new(c, 0.0, -s)
    }
    /// `depth` is the coordinate that the view does not show: x for the side, z for the others.
    pub fn at(&self, x: f64, y: f64, depth: f64) -> Vec3 {
        let r = self.right();
        let away = if r.x.abs() < 0.5 { Vec3::X } else { Vec3::Z };
        self.origin + r * ((x - self.center) * self.scale) + Vec3::Y * ((self.floor - y) * self.scale) + away * depth
    }
    /// Meters right of the axis and above the ground.
    fn local(&self, p: (f64, f64)) -> (f64, f64) {
        ((p.0 - self.center) * self.scale, (self.floor - p.1) * self.scale)
    }
}

fn numbers<const N: usize>(v: &Value, what: &str) -> Result<[f64; N]> {
    let a = v.as_array().filter(|a| a.len() == N).ok_or_else(|| format!("REFERENCE: {what} must be a list of {N} numbers"))?;
    let mut out = [0.0; N];
    for (o, x) in out.iter_mut().zip(a) {
        *o = x.as_f64().ok_or_else(|| format!("REFERENCE: {what} must be a list of {N} numbers"))?;
    }
    Ok(out)
}
fn keys(m: &Map<String, Value>, what: &str, all: &[&str]) -> Result<()> {
    match m.keys().find(|k| !all.contains(&k.as_str())) {
        Some(k) => Err(format!("REFERENCE: unknown {what} \"{k}\"; use {}", all.join(", "))),
        None => Ok(()),
    }
}

struct View {
    name: String,
    image: String,
    mask: Option<String>,
    /// Polygons in pixels around the figure, when the background is busy.
    outline: Vec<Vec<[f64; 2]>>,
    /// Left, top, right, bottom in pixels of the image.
    region: Option<[f64; 4]>,
    ignore: Vec<[f64; 4]>,
    drawing: Drawing,
}

/// `const REFERENCE`, checked.
pub struct Reference {
    views: Vec<View>,
    height: f64,
    tolerance: f64,
    levels: Vec<(String, f64)>,
    hide: Vec<String>,
    /// Name, view, middle and size in pixels of the image.
    details: Vec<(String, String, [f64; 3])>,
}

/// Calibration of one view, for `drawing(view, REFERENCE)` in scripts.
pub fn drawing_of(reference: &Value, view: &str) -> Result<Drawing> {
    let r = Reference::parse(reference)?;
    let names: Vec<_> = r.views.iter().map(|v| v.name.clone()).collect();
    r.views.into_iter().find(|v| v.name == view).map(|v| v.drawing).ok_or_else(|| format!("REFERENCE has no view \"{view}\"; it has {}", names.join(", ")))
}

impl Reference {
    pub fn parse(v: &Value) -> Result<Reference> {
        let m = v.as_object().ok_or("REFERENCE must be a map")?;
        keys(m, "key", &["image", "mask", "height", "views", "levels", "details", "hide", "tolerance"])?;
        let num = |m: &Map<String, Value>, k: &str| m.get(k).map(|x| x.as_f64().ok_or_else(|| format!("REFERENCE: {k} must be a number"))).transpose();
        let text = |m: &Map<String, Value>, k: &str| m.get(k).map(|x| x.as_str().map(String::from).ok_or_else(|| format!("REFERENCE: {k} must be text"))).transpose();
        let height = num(m, "height")?.filter(|h| *h > 0.0).ok_or("REFERENCE needs height, the meters between floor and top")?;
        let (image, mask) = (text(m, "image")?, text(m, "mask")?);
        let mut views = Vec::new();
        for w in m.get("views").and_then(Value::as_array).ok_or("REFERENCE needs views, a list of maps")? {
            let w = w.as_object().ok_or("REFERENCE: a view must be a map")?;
            keys(w, "view option", &["view", "image", "mask", "outline", "box", "ignore", "center", "floor", "top", "height"])?;
            let name = text(w, "view")?.ok_or("REFERENCE: a view needs view, such as \"front\"")?;
            let need = |k: &str| num(w, k)?.ok_or_else(|| format!("REFERENCE: view {name} needs {k}, in pixels; center is the column of the body axis, floor and top are rows"));
            let drawing = Drawing::new(&name, need("center")?, need("floor")?, need("top")?, num(w, "height")?.unwrap_or(height), Vec3::ZERO)?;
            views.push(View {
                image: text(w, "image")?.or(image.clone()).ok_or("REFERENCE needs image, a PNG or JPEG next to the script")?,
                mask: text(w, "mask")?.or(mask.clone()),
                outline: match w.get("outline").and_then(Value::as_array) {
                    None if w.contains_key("outline") => return Err("REFERENCE: outline is a list of points [x, y], or a list of such lists".into()),
                    None => Vec::new(),
                    // One polygon may stand alone.
                    Some(l) => {
                        let one = l.first().and_then(|p| p.get(0)).is_some_and(Value::is_number);
                        let lists = if one { vec![l] } else { l.iter().filter_map(Value::as_array).collect() };
                        lists.into_iter().map(|p| p.iter().map(|q| numbers(q, "outline point")).collect()).collect::<Result<_>>()?
                    }
                },
                region: w.get("box").map(|b| numbers(b, "box")).transpose()?,
                ignore: match w.get("ignore") {
                    None => Vec::new(),
                    Some(l) => l.as_array().ok_or("REFERENCE: ignore is a list of boxes")?.iter().map(|b| numbers(b, "ignore box")).collect::<Result<_>>()?,
                },
                drawing,
                name,
            });
        }
        if views.is_empty() {
            return Err("REFERENCE needs at least one view".into());
        }
        let mut details = Vec::new();
        for (name, d) in m.get("details").map(|d| d.as_object().ok_or("REFERENCE: details is a map")).transpose()?.into_iter().flatten() {
            let d = d.as_object().ok_or_else(|| format!("REFERENCE: detail {name} must be a map"))?;
            keys(d, "detail option", &["view", "at", "size"])?;
            let view = text(d, "view")?.unwrap_or_else(|| views[0].name.clone());
            if !views.iter().any(|v| v.name == view) {
                return Err(format!("REFERENCE: detail {name} asks for a view \"{view}\" that is not listed"));
            }
            let [x, y] = numbers(d.get("at").ok_or_else(|| format!("REFERENCE: detail {name} needs at, [x, y] in pixels"))?, "at")?;
            let size = num(d, "size")?.filter(|s| *s > 1.0).ok_or_else(|| format!("REFERENCE: detail {name} needs size, its width in pixels"))?;
            details.push((name.clone(), view, [x, y, size]));
        }
        let levels = m.get("levels").map(|l| l.as_object().ok_or("REFERENCE: levels is a map of names to meters")).transpose()?.into_iter().flatten()
            .map(|(k, y)| Ok((k.clone(), y.as_f64().ok_or_else(|| format!("REFERENCE: level {k} must be meters"))?))).collect::<Result<_>>()?;
        let hide = m.get("hide").map(|l| l.as_array().ok_or("REFERENCE: hide is a list of part names")).transpose()?.into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
        Ok(Reference { views, height, tolerance: num(m, "tolerance")?.unwrap_or(0.09), levels, hide, details })
    }
}

fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).abs()).fold(0.0, f64::max)
}

/// Regions of `inside`, largest first.
fn regions(w: usize, h: usize, inside: impl Fn(usize) -> bool) -> Vec<Vec<usize>> {
    let mut seen = vec![false; w * h];
    let mut out = Vec::new();
    for s in 0..w * h {
        if seen[s] || !inside(s) {
            continue;
        }
        seen[s] = true;
        let (mut list, mut k) = (vec![s], 0);
        while k < list.len() {
            let i = list[k];
            k += 1;
            let x = i % w;
            for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (i >= w, i.wrapping_sub(w)), (i + w < w * h, i + w)] {
                if ok && !seen[j] && inside(j) {
                    seen[j] = true;
                    list.push(j);
                }
            }
        }
        out.push(list);
    }
    out.sort_by_key(|l| std::cmp::Reverse(l.len()));
    out
}

/// The figure on a plain background. The background may fade: its color is followed from the
/// borders inward. Gaps that show it, such as the one under an arm, are left out too.
fn figure(im: &Image, tolerance: f64) -> Vec<bool> {
    let (w, h) = (im.w, im.h);
    let mut border: Vec<usize> = (0..w).chain((0..w).map(|x| (h - 1) * w + x)).chain((0..h).flat_map(|y| [y * w, y * w + w - 1])).collect();
    border.sort_unstable();
    border.dedup();
    let middle = |k: usize| {
        let mut v: Vec<f64> = border.iter().map(|&i| im.px[i][k]).collect();
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let base = [middle(0), middle(1), middle(2)];
    let mut ground: Vec<Option<[f64; 3]>> = vec![None; w * h];
    let mut list: Vec<usize> = border.into_iter().filter(|&i| far(im.px[i], base) < 2.5 * tolerance).collect();
    for &i in &list {
        ground[i] = Some(im.px[i]);
    }
    let mut k = 0;
    while k < list.len() {
        let i = list[k];
        k += 1;
        let near = ground[i].unwrap_or(base);
        let x = i % w;
        for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (i >= w, i.wrapping_sub(w)), (i + w < w * h, i + w)] {
            if ok && ground[j].is_none() && far(im.px[j], near) < tolerance {
                ground[j] = Some(std::array::from_fn(|c| 0.94 * near[c] + 0.06 * im.px[j][c]));
                list.push(j);
            }
        }
    }
    let mut mask: Vec<bool> = ground.iter().map(Option::is_none).collect();
    let all = mask.iter().filter(|m| **m).count();
    // What is left compares with the background nearest to it.
    let (mut near, mut k) = (ground, 0);
    while k < list.len() {
        let i = list[k];
        k += 1;
        let x = i % w;
        for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (i >= w, i.wrapping_sub(w)), (i + w < w * h, i + w)] {
            if ok && near[j].is_none() {
                near[j] = near[i];
                list.push(j);
            }
        }
    }
    for hole in regions(w, h, |i| mask[i] && (far(im.px[i], base) < 0.3 * tolerance || near[i].is_some_and(|n| far(im.px[i], n) < 0.5 * tolerance))) {
        if hole.len() * 400 > all {
            hole.into_iter().for_each(|i| mask[i] = false);
        }
    }
    without_specks(w, h, mask)
}

fn without_specks(w: usize, h: usize, mut mask: Vec<bool>) -> Vec<bool> {
    let parts = regions(w, h, |i| mask[i]);
    let most = parts.first().map_or(0, Vec::len);
    for p in parts.into_iter().filter(|p| p.len() * 100 < most) {
        p.into_iter().for_each(|i| mask[i] = false);
    }
    mask
}

/// Name of the nearest layer at every pixel.
struct Seen {
    layer: Vec<u16>,
    names: Vec<String>,
}

fn look_through(m: &Mesh, d: &Drawing, w: usize, h: usize, pixel: impl Fn(Vec3) -> (f64, f64)) -> Seen {
    let (s, c) = d.yaw.to_radians().sin_cos();
    let toward = Vec3::new(s, 0.0, c);
    let mut depth = vec![f64::MIN; w * h];
    let mut layer = vec![u16::MAX; w * h];
    let mut names = Vec::new();
    for g in m.grp() {
        let id = names.len() as u16;
        names.push(g.name.clone());
        for f in &m.f[g.start..g.end] {
            let p = f.map(|i| m.v[i as usize]);
            let q = p.map(&pixel);
            let area = (q[1].0 - q[0].0) * (q[2].1 - q[0].1) - (q[1].1 - q[0].1) * (q[2].0 - q[0].0);
            if area.abs() < 1e-12 {
                continue;
            }
            let span = |a: [f64; 3], n: usize| {
                let (lo, hi) = (a.iter().copied().fold(f64::MAX, f64::min), a.iter().copied().fold(f64::MIN, f64::max));
                (lo.floor().max(0.0) as usize)..(hi.ceil().clamp(0.0, n as f64) as usize)
            };
            for y in span(q.map(|q| q.1), h) {
                for x in span(q.map(|q| q.0), w) {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    let side = |a: usize, b: usize| ((q[b].0 - q[a].0) * (py - q[a].1) - (q[b].1 - q[a].1) * (px - q[a].0)) / area;
                    let t = [side(1, 2), side(2, 0), side(0, 1)];
                    if t.iter().all(|t| *t >= -1e-9) {
                        let z = (0..3).map(|k| p[k].dot(toward) * t[k]).sum::<f64>();
                        if z > depth[y * w + x] {
                            (depth[y * w + x], layer[y * w + x]) = (z, id);
                        }
                    }
                }
            }
        }
    }
    Seen { layer, names }
}

const MISSING: [f64; 3] = [0.90, 0.22, 0.18];
const EXTRA: [f64; 3] = [0.16, 0.42, 0.95];
const OTHER: [f64; 3] = [0.97, 0.76, 0.10];
const INK: [f64; 3] = [0.15, 0.15, 0.18];
const LINE: [f64; 3] = [0.10, 0.62, 0.52];

/// One picture of a region: reference, model, both, silhouettes.
struct Panel {
    /// Region of the reference in pixels of its image, and output pixels per pixel.
    corner: (f64, f64),
    zoom: f64,
    w: usize,
    h: usize,
    reference: Image,
    figure: Vec<bool>,
    model: Image,
    /// The model in one gray material: relief and planes without colors.
    clay: Image,
    seen: Seen,
}

struct Scene<'a> {
    mesh: &'a Mesh,
    clay: Mesh,
    style: Style,
}

impl Panel {
    /// `picture` and `mask` are the whole image of the view; `region` is what to show.
    fn new(s: &Scene, d: &Drawing, picture: &Image, mask: &[bool], region: [f64; 4], zoom: f64) -> Panel {
        let (w, h) = ((((region[2] - region[0]) * zoom).round() as usize).max(8), (((region[3] - region[1]) * zoom).round() as usize).max(8));
        let source = |x: usize, y: usize| (region[0] + (x as f64 + 0.5) / zoom, region[1] + (y as f64 + 0.5) / zoom);
        let paper = [1.0; 3];
        let (mut reference, mut figure) = (Image::new(w, h, paper), vec![false; w * h]);
        // Averages when it shrinks and blends when it grows.
        let n = (1.0 / zoom).ceil().clamp(1.0, 6.0) as usize;
        for y in 0..h {
            for x in 0..w {
                let (sx, sy) = source(x, y);
                let (mut sum, mut hits) = ([0.0; 3], 0);
                for j in 0..n * n {
                    let shift = |k: usize| ((k as f64 + 0.5) / n as f64 - 0.5) / zoom;
                    let (u, v) = (sx + shift(j % n) - 0.5, sy + shift(j / n) - 0.5);
                    let get = |x: f64, y: f64| {
                        let (x, y) = (x.max(0.0) as usize, y.max(0.0) as usize);
                        if x < picture.w && y < picture.h { picture.px[y * picture.w + x] } else { paper }
                    };
                    let (fu, fv) = (u - u.floor(), v - v.floor());
                    for (q, k) in [(get(u.floor(), v.floor()), (1.0 - fu) * (1.0 - fv)), (get(u.floor() + 1.0, v.floor()), fu * (1.0 - fv)), (get(u.floor(), v.floor() + 1.0), (1.0 - fu) * fv), (get(u.floor() + 1.0, v.floor() + 1.0), fu * fv)] {
                        (0..3).for_each(|c| sum[c] += q[c] * k);
                    }
                    let (mx, my) = ((u + 0.5) as usize, (v + 0.5) as usize);
                    hits += usize::from(u > -0.5 && v > -0.5 && mx < picture.w && my < picture.h && mask[my * picture.w + mx]);
                }
                reference.px[y * w + x] = sum.map(|c| c / (n * n) as f64);
                figure[y * w + x] = hits * 2 > n * n;
            }
        }
        let middle = d.at(0.5 * (region[0] + region[2]), 0.5 * (region[1] + region[3]), 0.0);
        let half = 0.5 * h as f64 / zoom * d.scale;
        let shot = |mesh: &Mesh, style| render(mesh, &RenderOptions {
            view: (d.yaw, d.pitch),
            size: (w, h),
            frame: Some((middle, half)),
            style,
            bg: Some([1.0; 3]),
            line: 1.0,
            ..Default::default()
        });
        let (model, clay) = (shot(s.mesh, s.style), shot(&s.clay, Style::Studio));
        // The same projection as the renderer, so silhouette and picture agree.
        let (r, (sp, cp)) = (d.right(), d.pitch.to_radians().sin_cos());
        let toward = Vec3::new(d.yaw.to_radians().sin(), 0.0, d.yaw.to_radians().cos());
        let k = zoom / d.scale;
        let seen = look_through(s.mesh, d, w, h, |p| {
            let q = p - middle;
            (w as f64 / 2.0 + q.dot(r) * k, h as f64 / 2.0 - (q.y * cp + q.dot(toward) * sp) * k)
        });
        Panel { corner: (region[0], region[1]), zoom, w, h, reference, figure, model, clay, seen }
    }
    fn drawn(&self, i: usize) -> bool {
        self.seen.layer[i] != u16::MAX
    }
    /// Row and column of the output for meters.
    fn row(&self, d: &Drawing, y: f64) -> f64 {
        (d.floor - y / d.scale - self.corner.1) * self.zoom
    }
    fn column(&self, d: &Drawing, x: f64) -> f64 {
        (d.center + x / d.scale - self.corner.0) * self.zoom
    }
    fn meters(&self, d: &Drawing, x: f64, y: f64) -> (f64, f64) {
        d.local((self.corner.0 + x / self.zoom, self.corner.1 + y / self.zoom))
    }

    fn both(&self) -> Image {
        let mut o = Image::new(self.w, self.h, [1.0; 3]);
        for i in 0..self.w * self.h {
            o.px[i] = std::array::from_fn(|c| 0.5 * (self.reference.px[i][c] + self.model.px[i][c]));
        }
        for i in 0..self.w * self.h {
            let x = i % self.w;
            let edge = self.drawn(i) && ((x > 0 && !self.drawn(i - 1)) || (x + 1 < self.w && !self.drawn(i + 1)) || (i >= self.w && !self.drawn(i - self.w)) || (i + self.w < self.w * self.h && !self.drawn(i + self.w)));
            if edge {
                o.px[i] = [0.92, 0.0, 0.62];
            }
        }
        o
    }
    /// Places inside both silhouettes where the reference has a color that the model does not have
    /// close by: hair taken for neck, a hem at another height. `unit` is the size of a cell, in pixels;
    /// ink, thin strokes and shifts up to two cells do not count.
    fn other_color(&self, unit: f64) -> Vec<bool> {
        let unit = unit.max(1.0);
        let (cw, ch) = ((self.w as f64 / unit).ceil() as usize, (self.h as f64 / unit).ceil() as usize);
        let cell = |i: usize| ((i / self.w) as f64 / unit) as usize * cw + ((i % self.w) as f64 / unit) as usize;
        let mut sums = vec![([0.0; 3], [0.0; 3], 0.0, 0.0); cw * ch];
        for i in 0..self.w * self.h {
            let q = &mut sums[cell(i)];
            if self.figure[i] {
                q.2 += 1.0;
                (0..3).for_each(|c| q.0[c] += self.reference.px[i][c]);
            }
            if self.drawn(i) {
                q.3 += 1.0;
                (0..3).for_each(|c| q.1[c] += self.model.px[i][c]);
            }
        }
        let near = |k: usize, r: i64| {
            let (x, y) = ((k % cw) as i64, (k / cw) as i64);
            (y - r..=y + r).flat_map(move |y| (x - r..=x + r).map(move |x| (x, y))).filter(|&(x, y)| x >= 0 && y >= 0 && x < cw as i64 && y < ch as i64).map(|(x, y)| y as usize * cw + x as usize)
        };
        let raw: Vec<bool> = (0..cw * ch).map(|k| {
            let q = &sums[k];
            q.2 > 0.0 && q.3 > 0.0 && near(k, 2).filter(|&n| sums[n].3 > 0.0).all(|n| far(q.0.map(|c| c / q.2), sums[n].1.map(|c| c / sums[n].3)) > 0.2)
        }).collect();
        // Only spots at least two cells wide both ways.
        let mut kept = vec![false; cw * ch];
        for k in (0..cw * ch).filter(|k| k % cw + 1 < cw && k / cw + 1 < ch) {
            let block = [k, k + 1, k + cw, k + cw + 1];
            if block.iter().all(|&n| raw[n]) {
                block.iter().for_each(|&n| kept[n] = true);
            }
        }
        (0..self.w * self.h).map(|i| self.figure[i] && self.drawn(i) && kept[cell(i)]).collect()
    }
    fn silhouettes(&self, other: &[bool]) -> Image {
        let mut o = Image::new(self.w, self.h, [1.0; 3]);
        for i in 0..self.w * self.h {
            o.px[i] = match (self.figure[i], self.drawn(i)) {
                (true, true) if other[i] => OTHER,
                (true, true) => [0.72, 0.72, 0.74],
                (true, false) => MISSING,
                (false, true) => EXTRA,
                _ => [1.0; 3],
            };
        }
        o
    }
    fn row_of_four(&self, other: &[bool]) -> [Image; 4] {
        [self.reference.clone(), self.model.clone(), self.both(), self.silhouettes(other)]
    }
    /// The reference without its colors, the clay, and the clay with the edge of the reference in
    /// pink: what is still wrong here is shape.
    fn row_of_clay(&self) -> [Image; 3] {
        let mut gray = self.reference.clone();
        for c in &mut gray.px {
            *c = [c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114; 3];
        }
        let mut edged = self.clay.clone();
        for i in (0..self.w * self.h).filter(|&i| self.figure[i]) {
            let x = i % self.w;
            if (x > 0 && !self.figure[i - 1]) || (x + 1 < self.w && !self.figure[i + 1]) || (i >= self.w && !self.figure[i - self.w]) || (i + self.w < self.w * self.h && !self.figure[i + self.w]) {
                edged.px[i] = [0.92, 0.0, 0.62];
            }
        }
        [gray, self.clay.clone(), edged]
    }
    /// Scale around the feet and move to the right (meters) of the whole model that overlap best,
    /// and that overlap: tells a wrong calibration from wrong proportions.
    fn best_fit(&self, d: &Drawing) -> (f64, f64, f64) {
        let step = (self.h / 180).max(1);
        let (ox, oy) = (self.column(d, 0.0), self.row(d, 0.0));
        let mut best = (1.0, 0.0, 0.0);
        for k in 0..=30 {
            for m in -6..=6 {
                let (scale, shift) = (0.85 + 0.01 * k as f64, 0.01 * m as f64);
                let (mut common, mut either) = (0, 0);
                for y in (0..self.h).step_by(step) {
                    for x in (0..self.w).step_by(step) {
                        let (u, v) = (ox + (x as f64 - ox - shift / d.scale * self.zoom) / scale, oy + (y as f64 - oy) / scale);
                        let b = u >= 0.0 && v >= 0.0 && (u as usize) < self.w && (v as usize) < self.h && self.drawn(v as usize * self.w + u as usize);
                        let a = self.figure[y * self.w + x];
                        common += usize::from(a && b);
                        either += usize::from(a || b);
                    }
                }
                let o = common as f64 / either.max(1) as f64;
                // Ties go to the smallest change.
                if o - 0.02 * ((scale - 1.0).abs() + shift.abs()) > best.2 - 0.02 * ((best.0 - 1.0_f64).abs() + f64::abs(best.1)) {
                    best = (scale, shift, o);
                }
            }
        }
        best
    }
    /// Left and right end of a row, and how much of it is filled, in meters.
    fn extent(&self, d: &Drawing, y: usize, inside: impl Fn(usize) -> bool) -> Option<[f64; 3]> {
        let row: Vec<usize> = (0..self.w).filter(|x| inside(y * self.w + x)).collect();
        let (a, b) = (*row.first()?, *row.last()?);
        Some([self.meters(d, a as f64, 0.0).0, self.meters(d, b as f64 + 1.0, 0.0).0, row.len() as f64 / self.zoom * d.scale])
    }
}

/// Text on white, so it reads over any picture.
fn label(im: &mut Image, x: f64, y: f64, s: &str, color: [f64; 3], size: f64) {
    let w = s.chars().count() as f64 * 7.0 * size / 11.0;
    for py in y as i64..(y + size) as i64 {
        for px in x as i64 - 2..(x + w) as i64 + 2 {
            im.put(px, py, [1.0; 3]);
        }
    }
    im.text(x, y, s, color, size, "la");
}
fn frame(im: &mut Image, a: (f64, f64), b: (f64, f64), color: [f64; 3]) {
    for (p, q) in [(a, (b.0, a.1)), ((b.0, a.1), b), (b, (a.0, b.1)), ((a.0, b.1), a)] {
        im.line(p, q, color, 2.0);
    }
}
/// Whether two colors differ in hue, which only a material can, or mostly in how light they are.
fn cause(a: [f64; 3], b: [f64; 3]) -> &'static str {
    let (la, lb) = ((a[0] + a[1] + a[2]) / 3.0, (b[0] + b[1] + b[2]) / 3.0);
    let hue = (0..3).map(|c| ((a[c] - la) - (b[c] - lb)).powi(2)).sum::<f64>().sqrt();
    if hue > 0.6 * 3f64.sqrt() * (la - lb).abs() { "another hue: material or part" } else { "lighter or darker: compare the clay, it may be shape or shadow" }
}
fn hex(c: [f64; 3]) -> String {
    c.iter().map(|x| format!("{:02x}", (x.clamp(0.0, 1.0) * 255.0).round() as u8)).collect()
}

/// A square of the panel where many pixels are wrong.
struct Window {
    corner: (usize, usize),
    /// Wrong pixels, and those of them that only the reference has.
    area: f64,
    missing: f64,
    middle: (f64, f64),
    parts: Vec<String>,
    /// Average of the wrong pixels in the reference and in the model.
    colors: ([f64; 3], [f64; 3]),
}

/// The three squares with most wrong pixels, largest first; none with less than `least` of its area.
fn windows(p: &Panel, mut wrong: Vec<bool>, size: usize, least: f64) -> Vec<Window> {
    let mut out = Vec::new();
    for _ in 0..3 {
        let mut sums = vec![0.0; (p.w + 1) * (p.h + 1)];
        for y in 0..p.h {
            for x in 0..p.w {
                sums[(y + 1) * (p.w + 1) + x + 1] = f64::from(wrong[y * p.w + x]) + sums[y * (p.w + 1) + x + 1] + sums[(y + 1) * (p.w + 1) + x] - sums[y * (p.w + 1) + x];
            }
        }
        let mut best = (0.0, 0, 0);
        for y in 0..=p.h.saturating_sub(size) {
            for x in 0..=p.w.saturating_sub(size) {
                let s = |x: usize, y: usize| sums[y.min(p.h) * (p.w + 1) + x.min(p.w)];
                let a = s(x + size, y + size) + s(x, y) - s(x, y + size) - s(x + size, y);
                if a > best.0 + 1e-9 {
                    best = (a, x, y);
                }
            }
        }
        let (area, x0, y0) = best;
        if area < least * (size * size) as f64 || area < 1.0 {
            break;
        }
        let mut parts = std::collections::BTreeMap::<&str, usize>::new();
        let mut w = Window { corner: (x0, y0), area, missing: 0.0, middle: (0.0, 0.0), parts: Vec::new(), colors: ([0.0; 3], [0.0; 3]) };
        for (x, y) in (y0..(y0 + size).min(p.h)).flat_map(|y| (x0..(x0 + size).min(p.w)).map(move |x| (x, y))) {
            let i = y * p.w + x;
            if p.drawn(i) {
                *parts.entry(p.seen.names[p.seen.layer[i] as usize].as_str()).or_default() += if wrong[i] { 8 } else { 1 };
            }
            if std::mem::take(&mut wrong[i]) {
                w.missing += f64::from(p.figure[i] && !p.drawn(i));
                w.middle = (w.middle.0 + (x as f64 + 0.5) / area, w.middle.1 + (y as f64 + 0.5) / area);
                (0..3).for_each(|c| {
                    w.colors.0[c] += p.reference.px[i][c] / area;
                    w.colors.1[c] += p.model.px[i][c] / area;
                });
            }
        }
        let mut near: Vec<_> = parts.into_iter().collect();
        near.sort_by_key(|q| std::cmp::Reverse(q.1));
        w.parts = near.into_iter().take(2).map(|q| q.0.to_string()).collect();
        out.push(w);
    }
    out
}

const GAP: usize = 12;
const HEAD: usize = 30;

/// Writes `<view>.png` and `details_<n>.png` in `out` and returns the report.
/// `find` turns the picture names of the script into paths, `only` picks one view.
pub fn compare(mesh: &Mesh, style: Style, reference: &Value, find: &dyn Fn(&str) -> Result<PathBuf>, out: &Path, only: Option<&str>) -> Result<Value> {
    let r = Reference::parse(reference)?;
    let mut mesh = mesh.clone();
    if !r.hide.is_empty() {
        let hidden = |n: &str| r.hide.iter().any(|h| n.to_lowercase().contains(&h.to_lowercase()));
        for g in mesh.grp().into_iter().filter(|g| hidden(&g.name)) {
            for f in &mut mesh.f[g.start..g.end] {
                *f = [f[0]; 3];
            }
        }
    }
    let mut clay = mesh.clone();
    clay.c.iter_mut().for_each(|c| *c = [0.72; 3]);
    clay.glow.clear();
    clay.painted.clear();
    let scene = Scene { mesh: &mesh, clay, style };
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let save = |im: &Image, name: &str| -> Result<String> {
        let p = out.join(name);
        im.save(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        Ok(p.display().to_string())
    };
    let mut reports = Vec::new();
    let mut closeups: Vec<(String, Panel, Vec<bool>)> = Vec::new();
    for v in r.views.iter().filter(|v| only.is_none_or(|o| o == v.name)) {
        let d = &v.drawing;
        let (picture, solid) = Image::load_cutout(&find(&v.image)?).map_err(|e| format!("{}: {e}", v.image))?;
        let whole = [0.0, 0.0, picture.w as f64, picture.h as f64];
        let region = v.region.unwrap_or(whole);
        let region = [region[0].max(0.0), region[1].max(0.0), region[2].min(whole[2]), region[3].min(whole[3])];
        if region[2] - region[0] < 16.0 || region[3] - region[1] < 16.0 {
            return Err(format!("REFERENCE: box of {} is [left, top, right, bottom] inside the {} by {} image", v.name, picture.w, picture.h));
        }
        let mut notes = Vec::new();
        let mask = {
            let [x0, y0, x1, y1] = region.map(|x| x as usize);
            let (w, h) = (x1 - x0, y1 - y0);
            let part = match &v.mask {
                Some(m) => {
                    let m = Image::load(&find(m)?).map_err(|e| format!("{m}: {e}"))?;
                    if (m.w, m.h) != (picture.w, picture.h) {
                        return Err("REFERENCE: a mask needs the size of its image, white on the figure".into());
                    }
                    m.crop(x0, y0, w, h).luma8().into_iter().map(|l| l >= 128).collect()
                }
                None if !v.outline.is_empty() => (0..w * h).map(|i| {
                    let (x, y) = ((i % w + x0) as f64 + 0.5, (i / w + y0) as f64 + 0.5);
                    v.outline.iter().any(|p| (0..p.len()).filter(|&k| {
                        let (a, b) = (p[k], p[(k + 1) % p.len()]);
                        (a[1] > y) != (b[1] > y) && x < a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1])
                    }).count() % 2 == 1)
                }).collect(),
                None => {
                    let mut cut = picture.crop(x0, y0, w, h);
                    let paper = if solid.is_some() { [1.0; 3] } else { cut.px[0] };
                    let mut opaque: Option<Vec<bool>> = solid.as_ref().map(|s| (0..w * h).map(|i| s[(i / w + y0) * picture.w + i % w + x0]).collect());
                    for b in &v.ignore {
                        for y in (b[1].max(0.0) as usize).max(y0)..(b[3].max(0.0) as usize).min(y1) {
                            for x in (b[0].max(0.0) as usize).max(x0)..(b[2].max(0.0) as usize).min(x1) {
                                cut.px[(y - y0) * w + x - x0] = paper;
                                if let Some(o) = &mut opaque {
                                    o[(y - y0) * w + x - x0] = false;
                                }
                            }
                        }
                    }
                    opaque.map_or_else(|| figure(&cut, r.tolerance), |o| without_specks(w, h, o))
                }
            };
            let part: Vec<bool> = part;
            let share = part.iter().filter(|m| **m).count() as f64 / part.len() as f64;
            if !(0.01..0.92).contains(&share) {
                notes.push(format!("the figure covers {:.0}% of the box: the background was not told apart. Give a tighter box, tolerance (now {}), an outline or a mask image", share * 100.0, r.tolerance));
            }
            let rows: Vec<usize> = (0..h).filter(|y| part[y * w..(y + 1) * w].iter().filter(|m| **m).count() > 1).collect();
            if let (Some(a), Some(b)) = (rows.first(), rows.last()) {
                let (a, b) = (a + y0, b + y0 + 1);
                let slack = 0.02 * (r.height / d.scale);
                let top = d.floor - r.height / d.scale;
                if (b as f64 - d.floor).abs() > slack || (a as f64 - top).abs() > slack {
                    notes.push(format!("the figure goes from row {a} to row {b}, the calibration says top {top:.0} and floor {:.0}. Right if horns, hair or a shadow stick out; otherwise measure again", d.floor));
                }
            }
            let mut mask = vec![false; picture.w * picture.h];
            for y in 0..h {
                mask[(y + y0) * picture.w + x0..(y + y0) * picture.w + x1].copy_from_slice(&part[y * w..(y + 1) * w]);
            }
            mask
        };
        let tall = r.height / d.scale;
        let zoom = (900.0 / tall).min(1960.0 / 4.0 / (region[2] - region[0]).max(1.0)).min(1500.0 / (region[3] - region[1]));
        let p = Panel::new(&scene, d, &picture, &mask, region, zoom);
        let count = |f: &dyn Fn(bool, bool) -> bool| (0..p.w * p.h).filter(|&i| f(p.figure[i], p.drawn(i))).count() as f64;
        let (common, either) = (count(&|a, b| a && b), count(&|a, b| a || b).max(1.0));
        if common == 0.0 {
            notes.push("the silhouettes do not touch: check center, floor and top, and that the model stands on y = 0".into());
        }

        let fit = p.best_fit(d);
        if common > 0.0 && fit.2 > common / either + 0.03 {
            notes.push(format!("scaling the whole model by {:.2} and moving it {:+.2} m would raise the overlap from {:.2} to {:.2}. Check height, center and floor before you change any part", fit.0, fit.1, common / either, fit.2));
        }

        let size = ((0.10 * tall * zoom) as usize).clamp(8, p.w.min(p.h));
        let shape = (0..p.w * p.h).map(|i| p.figure[i] != p.drawn(i)).collect();
        let spots: Vec<_> = windows(&p, shape, size, 0.03).into_iter().map(|w| {
            let (mx, my) = p.meters(d, w.middle.0, w.middle.1);
            (w.corner, json!({
                "at": [round(mx, 3), round(my, 3)],
                "what": if w.missing > 0.65 * w.area { "the reference has more here" } else if w.missing < 0.35 * w.area { "the model has more here" } else { "same amount, other place" },
                "area_cm2": round(w.area / (zoom * zoom) * d.scale * d.scale * 1e4, 1),
                "near": w.parts,
            }))
        }).collect();
        // The same inside the silhouette, by color.
        let unit = 0.003 * tall * zoom;
        let other = p.other_color(unit);
        let small = (size / 2).max(8);
        let inside: Vec<_> = windows(&p, other.clone(), small, 0.02).into_iter().map(|w| {
            let (mx, my) = p.meters(d, w.middle.0, w.middle.1);
            (w.corner, json!({ "at": [round(mx, 3), round(my, 3)], "reference": hex(w.colors.0), "model": hex(w.colors.1), "cause": cause(w.colors.0, w.colors.1), "area_cm2": round(w.area / (zoom * zoom) * d.scale * d.scale * 1e4, 1), "part": w.parts.first() }))
        }).collect();

        // Average color of the same places.
        let cell = ((0.05 * tall * zoom) as usize).max(4);
        let mut colors = Vec::new();
        for cy in 0..p.h / cell {
            for cx in 0..p.w / cell {
                let (mut a, mut b, mut n) = ([0.0; 3], [0.0; 3], 0.0);
                for i in (cy * cell..(cy + 1) * cell).flat_map(|y| (cx * cell..(cx + 1) * cell).map(move |x| y * p.w + x)).filter(|&i| p.figure[i] && p.drawn(i)) {
                    n += 1.0;
                    (0..3).for_each(|c| (a[c], b[c]) = (a[c] + p.reference.px[i][c], b[c] + p.model.px[i][c]));
                }
                if n > 0.7 * (cell * cell) as f64 {
                    let (a, b) = (a.map(|x| x / n), b.map(|x| x / n));
                    let (mx, my) = p.meters(d, (cx as f64 + 0.5) * cell as f64, (cy as f64 + 0.5) * cell as f64);
                    let i = (cy * cell + cell / 2) * p.w + cx * cell + cell / 2;
                    let part = p.seen.names.get(p.seen.layer[i] as usize).cloned().unwrap_or_default();
                    colors.push((far(a, b), part.clone(), json!({ "at": [round(mx, 2), round(my, 2)], "part": part, "reference": hex(a), "model": hex(b) })));
                }
            }
        }
        colors.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut named: Vec<String> = Vec::new();
        colors.retain(|c| c.0 > 0.12 && !named.contains(&c.1) && { named.push(c.1.clone()); true });

        let mut lines: Vec<(String, f64)> = r.levels.clone();
        if lines.is_empty() {
            lines = (1..8).map(|k| (String::new(), r.height * k as f64 / 8.0)).collect();
        }
        lines.push(("top".into(), r.height));
        lines.push(("floor".into(), 0.0));
        lines.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut widths = Vec::new();
        for (name, y) in &lines {
            let row = p.row(d, *y);
            if row < 0.0 || row >= p.h as f64 {
                continue;
            }
            let (a, b) = (p.extent(d, row as usize, |i| p.figure[i]), p.extent(d, row as usize, |i| p.drawn(i)));
            let list = |e: Option<[f64; 3]>| e.map_or(Value::Null, |e| json!(e.map(|x| round(x, 3))));
            widths.push(json!({ "level": name, "y": round(*y, 3), "reference": list(a), "model": list(b) }));
        }

        let margin = 104;
        let mut sheet = Image::new(margin + 4 * p.w + 5 * GAP, HEAD + p.h + GAP, [1.0; 3]);
        for (k, (im, title)) in p.row_of_four(&other).iter().zip(["reference", "model", "both, model edge in pink", "red missing, blue extra, yellow color"]).enumerate() {
            let x0 = margin + GAP + k * (p.w + GAP);
            sheet.paste(im, x0 as i64, HEAD as i64);
            sheet.text(x0 as f64, 8.0, title, INK, 15.0, "la");
            for (_, y) in &lines {
                let row = HEAD as f64 + p.row(d, *y);
                if row > HEAD as f64 && row < (HEAD + p.h) as f64 {
                    for x in (x0..x0 + p.w).filter(|x| x % 8 < 5) {
                        sheet.put(x as i64, row as i64, LINE);
                    }
                }
            }
            let axis = p.column(d, 0.0);
            for y in (HEAD..HEAD + p.h).filter(|y| y % 14 < 4 && axis > 0.0 && axis < p.w as f64) {
                sheet.put(x0 as i64 + axis as i64, y as i64, LINE);
            }
            if k == 3 {
                for (n, ((x, y), _)) in spots.iter().enumerate() {
                    let (a, b) = ((x0 + x) as f64, (HEAD + y) as f64);
                    frame(&mut sheet, (a, b), (a + size as f64, b + size as f64), INK);
                    label(&mut sheet, a + 4.0, b + 3.0, &format!("{}", n + 1), INK, 17.0);
                }
                for (((x, y), _), name) in inside.iter().zip(["A", "B", "C"]) {
                    let (a, b) = ((x0 + x) as f64, (HEAD + y) as f64);
                    frame(&mut sheet, (a, b), (a + small as f64, b + small as f64), INK);
                    label(&mut sheet, a + small as f64 - 14.0, b + 3.0, name, INK, 14.0);
                }
            }
        }
        for (name, y) in &lines {
            let row = HEAD as f64 + p.row(d, *y);
            if row > HEAD as f64 && row < (HEAD + p.h) as f64 {
                sheet.text(margin as f64 + 6.0, row - 5.0, &format!("{y:.2}"), LINE, 11.0, "ra");
                sheet.text(margin as f64 - 26.0, row - 5.0, name, INK, 10.0, "ra");
            }
        }
        let file = save(&sheet, &format!("{}.png", v.name.replace([',', ' '], "_")))?;

        let mut sheet = Image::new(3 * p.w + 4 * GAP, HEAD + p.h + GAP, [1.0; 3]);
        for (k, (im, title)) in p.row_of_clay().iter().zip(["reference in gray", "clay", "clay, reference edge in pink"]).enumerate() {
            let x0 = GAP + k * (p.w + GAP);
            sheet.paste(im, x0 as i64, HEAD as i64);
            sheet.text(x0 as f64, 8.0, title, INK, 15.0, "la");
        }
        let clay = save(&sheet, &format!("{}_clay.png", v.name.replace([',', ' '], "_")))?;

        let mut zooms: Vec<(String, [f64; 3])> = r.details.iter().filter(|x| x.1 == v.name).map(|x| (x.0.clone(), x.2)).collect();
        zooms.extend(spots.iter().enumerate().map(|(n, ((x, y), _))| {
            let k = size as f64 / 2.0;
            (format!("difference {}", n + 1), [region[0] + (*x as f64 + k) / zoom, region[1] + (*y as f64 + k) / zoom, 2.0 * size as f64 / zoom])
        }));
        for (name, [x, y, s]) in zooms {
            let s = s / 2.0;
            let close = Panel::new(&scene, d, &picture, &mask, [x - s, y - s, x + s, y + s], 400.0 / (2.0 * s));
            let other = close.other_color(0.003 * tall * close.zoom);
            closeups.push((format!("{} {name}", v.name), close, other));
        }
        reports.push(json!({
            "view": v.name,
            "picture": file,
            "clay": clay,
            "overlap": round(common / either, 3),
            "missing": round(count(&|a, b| a && !b) / count(&|a, _| a).max(1.0), 3),
            "extra": round(count(&|a, b| b && !a) / count(&|_, b| b).max(1.0), 3),
            "differences": spots.into_iter().map(|s| s.1).collect::<Vec<_>>(),
            "inside": inside.into_iter().map(|s| s.1).collect::<Vec<_>>(),
            "colors": colors.into_iter().take(3).map(|c| c.2).collect::<Vec<_>>(),
            "widths": widths,
            "notes": notes,
        }));
    }
    if reports.is_empty() {
        return Err(format!("likeness: REFERENCE has no view \"{}\"; it has {}", only.unwrap_or(""), r.views.iter().map(|v| v.name.as_str()).collect::<Vec<_>>().join(", ")));
    }
    let mut details = Vec::new();
    for (n, part) in closeups.chunks(4).enumerate() {
        let mut sheet = Image::new(5 * 400 + 6 * GAP, part.len() * (400 + HEAD) + GAP, [1.0; 3]);
        for (k, (name, p, other)) in part.iter().enumerate() {
            let y0 = k * (400 + HEAD);
            sheet.text(GAP as f64, y0 as f64 + 8.0, &format!("{name}: reference, model, both, silhouettes, clay"), INK, 15.0, "la");
            for (j, im) in p.row_of_four(other).iter().chain([&p.clay]).enumerate() {
                sheet.paste(im, (GAP + j * (400 + GAP)) as i64, (y0 + HEAD) as i64);
            }
        }
        details.push(save(&sheet, &format!("details_{}.png", n + 1))?);
    }
    Ok(json!({ "views": reports, "details": details,
        "reading": "at and widths are meters: right of the axis in the picture, then height. widths rows are [left end, right end, filled]. Look at every picture; overlap says nothing about faces, folds or materials." }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use geomeshy_mesh::prims;

    #[test]
    fn finds_the_figure_on_a_fading_background_with_a_gap() {
        let mut im = Image::new(120, 160, [0.0; 3]);
        for y in 0..160 {
            for x in 0..120 {
                let ring = (20..100).contains(&x) && (20..140).contains(&y) && !((45..75).contains(&x) && (50..110).contains(&y));
                im.set(x, y, if ring { [0.2, 0.3, 0.6] } else { [0.95 - 0.15 * y as f64 / 160.0; 3] });
            }
        }
        // The gap shows the average color of the background here.
        for y in 50..110 {
            for x in 45..75 {
                im.set(x, y, [0.875; 3]);
            }
        }
        let m = figure(&im, 0.09);
        assert!(m[30 * 120 + 30] && !m[5 * 120 + 5] && !m[155 * 120 + 60] && !m[80 * 120 + 60]);
        assert_eq!(m.iter().filter(|x| **x).count(), 80 * 120 - 30 * 60);
    }

    #[test]
    fn a_drawing_reads_every_view_from_the_same_side_as_the_renderer() {
        let d = |v: &str| Drawing::new(v, 100.0, 500.0, 100.0, 2.0, Vec3::ZERO).unwrap();
        assert_eq!(d("front").at(120.0, 300.0, 0.5), Vec3::new(0.1, 1.0, 0.5));
        assert_eq!(d("back").at(120.0, 300.0, 0.0), Vec3::new(-0.1, 1.0, 0.0));
        assert_eq!(d("side").at(120.0, 300.0, 0.3), Vec3::new(0.3, 1.0, -0.1));
    }

    #[test]
    fn reports_where_the_model_differs_in_meters() {
        let dir = std::env::temp_dir().join(format!("gm-likeness-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // A post 2 m tall and 0.4 m wide with an arm to the right, 200 pixels per meter.
        let mut im = Image::new(400, 500, [1.0; 3]);
        for y in 40..440 {
            for x in 160..240 {
                im.set(x, y, [0.8, 0.2, 0.2]);
            }
        }
        for y in 100..140 {
            for x in 240..300 {
                im.set(x, y, [0.8, 0.2, 0.2]);
            }
        }
        im.save(&dir.join("ref.png")).unwrap();
        let spec = json!({ "image": "ref.png", "height": 2.0, "views": [{ "view": "front", "center": 200, "floor": 440, "top": 40 }],
            "levels": { "arm": 1.6 }, "details": { "arm": { "at": [270, 120], "size": 100 } } });
        let post = prims::box_(0.4, 2.0, 0.4, [0.2, 0.2, 0.8]).move_by(0.0, 1.0, 0.0).named("post");
        let find = |n: &str| Ok(dir.join(n));
        let r = compare(&post, Style::Studio, &spec, &find, &dir.join("out"), None).unwrap();
        let v = &r["views"][0];
        assert!(v["notes"].as_array().unwrap().is_empty(), "{v}");
        assert!((v["overlap"].as_f64().unwrap() - 0.93).abs() < 0.01 && v["extra"].as_f64().unwrap() < 0.005, "{v}");
        let first = &v["differences"][0];
        assert_eq!(first["what"], "the reference has more here");
        assert!((first["at"][0].as_f64().unwrap() - 0.33).abs() < 0.06 && (first["at"][1].as_f64().unwrap() - 1.6).abs() < 0.03, "{first}");
        let arm = v["widths"].as_array().unwrap().iter().find(|w| w["level"] == "arm").unwrap();
        assert!((arm["reference"][1].as_f64().unwrap() - 0.5).abs() < 0.01 && (arm["model"][1].as_f64().unwrap() - 0.2).abs() < 0.01);
        assert_eq!(v["colors"][0]["part"], "post");
        assert!(dir.join("out/front.png").exists() && dir.join("out/details_1.png").exists());
        // The clay has the shape of the model and none of its color.
        let clay = Image::load(&dir.join("out/front_clay.png")).unwrap();
        assert!(clay.px.iter().all(|c| (c[0] - c[1]).abs() < 0.04 || c[0] - c[1] > 0.3), "gray or the pink edge");
        assert!(v["inside"][0]["cause"].as_str().unwrap().contains("hue"), "{v}");
        assert!(cause([0.8, 0.6, 0.4], [0.5, 0.38, 0.25]).contains("clay") && cause([0.8, 0.2, 0.2], [0.2, 0.2, 0.8]).contains("hue"));
        // Inside the post the color is another one.
        assert!(v["inside"].as_array().unwrap().iter().all(|i| i["reference"].as_str().unwrap().starts_with("cc3") && i["part"] == "post") && v["inside"][0]["area_cm2"].as_f64().unwrap() > 20.0, "{v}");
        let red = prims::box_(0.4, 2.0, 0.4, [0.8, 0.2, 0.2]).move_by(0.0, 1.0, 0.0).named("post");
        let r = compare(&red, Style::Studio, &spec, &find, &dir.join("out"), None).unwrap();
        assert!(r["views"][0]["inside"].as_array().unwrap().is_empty(), "{r}");
        // On a busy background, polygons in pixels say where the figure is.
        let drawn = json!({ "image": "ref.png", "height": 2.0, "views": [{ "view": "front", "center": 200, "floor": 440, "top": 40,
            "outline": [[[160, 40], [240, 40], [240, 440], [160, 440]]] }] });
        let r = compare(&post, Style::Studio, &drawn, &find, &dir.join("out"), None).unwrap();
        assert!(r["views"][0]["overlap"].as_f64().unwrap() > 0.99, "{r}");
        let bad = |v: Value| compare(&post, Style::Studio, &v, &find, &dir, None).unwrap_err();
        assert!(bad(json!({ "image": "ref.png", "height": 2.0, "views": [{ "view": "front", "center": 200, "floor": 440 }] })).contains("needs top"));
        assert!(bad(json!({ "image": "ref.png", "height": 2.0, "view": [] })).contains("unknown key"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
