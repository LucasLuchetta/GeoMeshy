//! CPU renderer: the agent's eyes (port of `render.py`).
//!
//! No GPU, no Blender. Orthographic views with a key light, ink outlines from
//! depth/normal breaks, a toon style, sun shadows, glow halos and contact sheets
//! with a height ruler so an agent can compare proportions between iterations.

use std::collections::HashMap;

use geomeshy_core::{Mat3, Rgb, Vec3};
use geomeshy_materials::{pick, Use};
use geomeshy_mesh::{rot, Axis, Mesh};

mod anime;
pub use anime::Smooth;
pub mod film;
mod fire;
pub mod stage;
pub mod beauty;
pub mod image;
pub mod photo;
pub mod pixel;

pub use image::Image;

/// Named camera angles: (yaw, pitch) in degrees.
pub const VIEWS: [(&str, f64, f64); 6] = [
    ("front", 0.0, 0.0),
    ("side", 90.0, 0.0),
    ("back", 180.0, 0.0),
    ("three_quarter", 35.0, -15.0),
    ("top", 0.0, -89.9),
    ("game", 35.0, -52.0), // RTS / action-RPG camera
];

/// Angles of a named view, or of `"YAW,PITCH"` in degrees.
pub fn view_angles(name: &str) -> Option<(f64, f64)> {
    if let Some(v) = VIEWS.iter().find(|v| v.0 == name) {
        return Some((v.1, v.2));
    }
    let (yaw, pitch) = name.split_once(',')?;
    let p = |s: &str| s.trim().parse::<f64>().ok().filter(|x| x.is_finite());
    Some((p(yaw)?, p(pitch)?))
}

fn layer_matches(layer: &str, want: &str) -> bool {
    layer.to_lowercase().contains(&want.to_lowercase())
}

pub fn has_layer(m: &Mesh, want: &str) -> bool {
    m.grp().iter().any(|g| layer_matches(&g.name, want))
}

/// Frame (center, half height) around the layers whose name contains `want`.
pub fn focus_frame(m: &Mesh, want: &str) -> Result<(Vec3, f64), String> {
    let (mut lo, mut hi) = (Vec3::splat(f64::INFINITY), Vec3::splat(f64::NEG_INFINITY));
    for g in m.grp().iter().filter(|g| layer_matches(&g.name, want)) {
        for i in m.f[g.start..g.end].iter().flatten() {
            lo = lo.min(m.v[*i as usize]);
            hi = hi.max(m.v[*i as usize]);
        }
    }
    if lo.x > hi.x {
        let mut names: Vec<String> = m.grp().into_iter().map(|g| g.name).collect();
        names.sort();
        names.dedup();
        return Err(format!("no part matches \"{want}\"; parts: {}", names.join(", ")));
    }
    Ok(((lo + hi) * 0.5, ((hi - lo).length() / 2.0).max(1e-6) * 1.1))
}

const BG_TOP: Rgb = [0.93, 0.91, 0.86];
const BG_BOT: Rgb = [0.80, 0.78, 0.73];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Smooth light, thin ink lines.
    Studio,
    /// 3 flat tones, cool shadows, thick ink line around every named part.
    Toon,
    /// Selective ink, smooth cel bands on organic surfaces, warm highlights.
    ToonAdvanced,
    /// Soft gradients, soft shadows and thin colored lines, for characters with curved forms.
    Anime,
}

impl Style {
    pub fn parse(s: &str) -> Option<Style> {
        match s {
            "studio" => Some(Style::Studio),
            "toon" => Some(Style::Toon),
            "toon-advanced" => Some(Style::ToonAdvanced),
            "anime" => Some(Style::Anime),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct RenderOptions {
    /// (yaw, pitch) in degrees.
    pub view: (f64, f64),
    pub size: (usize, usize),
    /// (center, half height) to keep the scale fixed between renders.
    pub frame: Option<(Vec3, f64)>,
    pub outline: bool,
    /// Supersampling factor.
    pub ss: usize,
    /// World-space direction TO the sun: world lighting and cast shadows (scenery).
    /// `None` = studio light attached to the camera (for sheets).
    pub sun: Option<Vec3>,
    /// Flat background, or `None` for the paper gradient.
    pub bg: Option<Rgb>,
    pub ink: f64,
    pub style: Style,
    /// Ink thickness in output pixels for the toon style.
    pub line: f64,
    /// Library materials on the layers. The layer must already have their mean color.
    pub textures: Vec<Use>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions {
            view: (35.0, -15.0),
            size: (512, 512),
            frame: None,
            outline: true,
            ss: 2,
            sun: None,
            bg: None,
            ink: 0.75,
            style: Style::Studio,
            line: 1.6,
            textures: Vec::new(),
        }
    }
}

fn mat_t(m: &Mat3) -> Mat3 {
    let a = m.0;
    Mat3([
        [a[0][0], a[1][0], a[2][0]],
        [a[0][1], a[1][1], a[2][1]],
        [a[0][2], a[1][2], a[2][2]],
    ])
}

fn clamp01(c: Rgb) -> Rgb {
    c.map(|x| x.clamp(0.0, 1.0))
}

#[inline]
fn scale_rgb(c: Rgb, s: f64) -> Rgb {
    [c[0] * s, c[1] * s, c[2] * s]
}

/// Three discrete bands. Quantize after interpolating normals on smooth parts,
/// not before; this prevents triangular shading patches on organic surfaces.
fn advanced_cel(c: Rgb, light: f64) -> Rgb {
    if light >= 0.67 {
        clamp01([c[0] * 1.08 + 0.035, c[1] * 1.04 + 0.025, c[2] * 0.99 + 0.02])
    } else if light >= 0.28 {
        scale_rgb(c, 0.87)
    } else {
        [c[0] * 0.48 + 0.055, c[1] * 0.48 + 0.035, c[2] * 0.53 + 0.075]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InkEdge {
    None,
    Silhouette,
    Occlusion,
    Detail,
}

/// Only compare two visible fragments for internal strokes. The depth
/// threshold is expressed in world units; flat triangulation isn't an edge.
fn advanced_edge(
    covered: (bool, bool),
    same_face: bool,
    depth_gap: f64,
    depth_limit: f64,
    normal_dot: f64,
    part_boundary: bool,
    color_gap: f64,
    both_smooth: bool,
) -> InkEdge {
    match covered {
        (false, false) => InkEdge::None,
        (true, false) | (false, true) => InkEdge::Silhouette,
        (true, true) if same_face => InkEdge::None,
        (true, true) if depth_gap > depth_limit => InkEdge::Occlusion,
        (true, true) if part_boundary && (color_gap > 0.08 || normal_dot < 0.94) => InkEdge::Detail,
        (true, true) if !both_smooth && normal_dot < 0.72 => InkEdge::Detail,
        _ => InkEdge::None,
    }
}

/// Z-buffer rasterizer over screen-space vertices. Larger z = closer.
/// Returns (zbuf, face id or -1).
fn raster(
    sx: &[f64],
    sy: &[f64],
    sz: &[f64],
    f: &[[u32; 3]],
    w: usize,
    h: usize,
    cull: Option<&[bool]>,
) -> (Vec<f64>, Vec<i64>) {
    let mut fid = vec![-1i64; w * h];
    let mut z = vec![f64::NEG_INFINITY; w * h];
    scan([sx, sy, sz], f, w, cull, &mut z, Some(&mut fid));
    (z, fid)
}

/// Numbers that a depth buffer can hold. Shadows need no more than `f32`.
trait Depth: Copy + PartialOrd + Send {
    fn of(z: f64) -> Self;
}
impl Depth for f64 {
    fn of(z: f64) -> f64 {
        z
    }
}
impl Depth for f32 {
    fn of(z: f64) -> f32 {
        z as f32
    }
}

/// Each thread draws one band of rows. Triangles keep their order in all of them, so the picture
/// does not depend on the number of threads.
fn scan<Z: Depth>(s: [&[f64]; 3], f: &[[u32; 3]], w: usize, cull: Option<&[bool]>, zbuf: &mut [Z], mut fid: Option<&mut [i64]>) {
    let h = zbuf.len() / w.max(1);
    let rows = h.div_ceil(threads()).max(1);
    if rows >= h {
        return if h > 0 { band(s, f, w, 0, cull, zbuf, fid) };
    }
    std::thread::scope(|scope| {
        for (n, z) in zbuf.chunks_mut(rows * w).enumerate() {
            let ids = fid.take().map(|x| {
                let (a, b) = x.split_at_mut(z.len());
                fid = Some(b);
                a
            });
            scope.spawn(move || band(s, f, w, n * rows, cull, z, ids));
        }
    });
}

/// Rows from `top` on, as many as `zbuf` holds.
fn band<Z: Depth>([sx, sy, sz]: [&[f64]; 3], f: &[[u32; 3]], w: usize, top: usize, cull: Option<&[bool]>, zbuf: &mut [Z], mut fid: Option<&mut [i64]>) {
    let (first, last) = (top as i64, (top + zbuf.len() / w) as i64 - 1);
    for (t, tri) in f.iter().enumerate() {
        if cull.is_some_and(|c| !c[t]) {
            continue;
        }
        let [a, b, c] = tri.map(|i| i as usize);
        let (ay, by, cy) = (sy[a], sy[b], sy[c]);
        // int() truncates toward zero, like the Python reference.
        let y0 = (ay.min(by).min(cy) as i64).max(first);
        let y1 = (ay.max(by).max(cy) as i64).saturating_add(1).min(last);
        if y0 > y1 {
            continue;
        }
        let (ax, bx, cx) = (sx[a], sx[b], sx[c]);
        let x0 = (ax.min(bx).min(cx) as i64).max(0);
        let x1 = (ax.max(bx).max(cx) as i64).saturating_add(1).min(w as i64 - 1);
        if x0 > x1 {
            continue;
        }
        let den = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
        if den.abs() < 1e-12 {
            continue;
        }
        // Only pixels whose middle is inside count, and most triangles of a dense mesh hold none.
        // The margin covers the tolerance of the test below and its rounding.
        let (left, right) = (ax.min(bx).min(cx), ax.max(bx).max(cx));
        let (low, high) = (ay.min(by).min(cy), ay.max(by).max(cy));
        let wide = (right - left).max(high - low) + 2.0;
        let margin = 1e-5 * wide + 1e-14 * wide * wide * wide / den.abs();
        let x0 = x0.max((left - 0.5 - margin).ceil() as i64);
        let x1 = x1.min((right - 0.5 + margin).floor() as i64);
        let y0 = y0.max((low - 0.5 - margin).ceil() as i64);
        let y1 = y1.min((high - 0.5 + margin).floor() as i64);
        if x0 > x1 || y0 > y1 {
            continue;
        }
        let (za, zb, zc) = (sz[a], sz[b], sz[c]);
        let (e0, e1) = (by - cy, cy - ay);
        for y in y0..=y1 {
            let py = y as f64 + 0.5;
            let (r0, r1) = ((cx - bx) * (py - cy), (ax - cx) * (py - cy));
            let (mut from, mut to) = (x0, x1);
            if x1 - x0 > 8 {
                // Skips most of the pixels outside. The test below still decides, so these limits
                // only have to be wide enough: a pixel plus the rounding error of each edge.
                let side = if den > 0.0 { 1.0 } else { -1.0 };
                let slack = 1e-6 * den.abs();
                let far = (x0 as f64 - cx).abs().max((x1 as f64 + 1.0 - cx).abs());
                let size = r0.abs() + r1.abs() + den.abs() + (e0.abs() + e1.abs()) * far;
                for (e, r) in [(e0 * side, r0 * side), (e1 * side, r1 * side), (-(e0 + e1) * side, den.abs() - (r0 + r1) * side)] {
                    // Inside: e * (x + 0.5 - cx) + r >= -slack
                    let edge = cx - 0.5 - (r + slack) / e;
                    let wide = 1.0 + 1e-14 * size / e.abs();
                    if e > 0.0 && (edge - wide).is_finite() {
                        from = from.max((edge - wide).floor() as i64);
                    } else if e < 0.0 && (edge + wide).is_finite() {
                        to = to.min((edge + wide).ceil() as i64);
                    }
                }
            }
            let row = (y as usize - top) * w;
            for x in from..=to {
                let px = x as f64 + 0.5;
                let w0 = (e0 * (px - cx) + r0) / den;
                let w1 = (e1 * (px - cx) + r1) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-6 || w1 < -1e-6 || w2 < -1e-6 {
                    continue;
                }
                let z = Z::of(w0 * za + w1 * zb + w2 * zc);
                let i = row + x as usize;
                if z > zbuf[i] {
                    zbuf[i] = z;
                    if let Some(fid) = &mut fid {
                        fid[i] = t as i64;
                    }
                }
            }
        }
    }
}

/// Rotation whose third row is `d`: looking along -d.
fn basis(d: Vec3) -> Mat3 {
    let d = d.normalize();
    let up = if d.y.abs() < 0.95 { Vec3::Y } else { Vec3::X };
    let u = up.cross(d).normalize();
    let v = d.cross(u);
    Mat3([u.to_array(), v.to_array(), d.to_array()])
}

thread_local! {
    /// Threads that a picture drawn from this thread may use; 0 for all.
    static SHARE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Pictures drawn inside `f` use `n` threads. Many frames at once are faster with one each: nothing
/// waits for the slowest part, and each processor keeps its own memory.
pub fn with_threads<T>(n: usize, f: impl FnOnce() -> T) -> T {
    struct Back(usize);
    impl Drop for Back {
        fn drop(&mut self) {
            SHARE.set(self.0);
        }
    }
    let _back = Back(SHARE.replace(n));
    f()
}

fn threads() -> usize {
    match SHARE.get() {
        0 => std::thread::available_parallelism().map_or(1, |x| x.get()),
        n => n,
    }
}

/// Runs `f` on every index, split over the processor's threads. Results keep their order.
fn each<T: Send + Clone + Default>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let mut out = vec![T::default(); n];
    tweak(&mut out, |i, x| *x = f(i));
    out
}

/// Two results for each index.
fn pairs<A: Send + Clone + Default, B: Send + Clone + Default>(n: usize, f: impl Fn(usize) -> (A, B) + Sync) -> (Vec<A>, Vec<B>) {
    let (mut a, mut b) = (vec![A::default(); n], vec![B::default(); n]);
    let part = n.div_ceil(threads() * 16).max(256);
    share(a.chunks_mut(part).zip(b.chunks_mut(part)), |k, (a, b)| {
        for (i, (a, b)) in a.iter_mut().zip(b).enumerate() {
            (*a, *b) = f(k * part + i);
        }
    });
    (a, b)
}

/// Changes every item in place.
fn tweak<T: Send>(list: &mut [T], f: impl Fn(usize, &mut T) + Sync) {
    let part = list.len().div_ceil(threads() * 16).max(256);
    share(list.chunks_mut(part), |k, list| list.iter_mut().enumerate().for_each(|(i, x)| f(k * part + i, x)));
}

/// Hands numbered jobs to the threads, each when it is free: a face costs far more than empty sky.
fn share<J: Send>(jobs: impl ExactSizeIterator<Item = J> + Send, f: impl Fn(usize, J) + Sync) {
    let n = threads().min(jobs.len());
    if n <= 1 {
        return jobs.enumerate().for_each(|(k, j)| f(k, j));
    }
    let queue = std::sync::Mutex::new(jobs.enumerate());
    let work = || loop {
        let Some((k, j)) = queue.lock().ok().and_then(|mut q| q.next()) else { break };
        f(k, j);
    };
    std::thread::scope(|s| {
        for _ in 1..n {
            s.spawn(work);
        }
        work();
    });
}

fn layer_mask(m: &Mesh, set: &std::collections::BTreeSet<String>) -> Vec<bool> {
    let mut out = vec![false; m.f.len()];
    if set.is_empty() {
        return out;
    }
    for g in m.grp() {
        if set.contains(&g.name) {
            out[g.start..g.end].iter_mut().for_each(|x| *x = true);
        }
    }
    out
}

fn dilate(mask: &[bool], w: usize, h: usize, r: i64) -> Vec<bool> {
    if r <= 0 {
        return mask.to_vec();
    }
    let mut out = mask.to_vec();
    let offs: Vec<(i64, i64)> = (-r..=r)
        .flat_map(|dy| (-r..=r).map(move |dx| (dy, dx)))
        .filter(|(dy, dx)| dy * dy + dx * dx <= r * r)
        .collect();
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            if !mask[(y * w as i64 + x) as usize] {
                continue;
            }
            for &(dy, dx) in &offs {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && nx < w as i64 && ny < h as i64 {
                    out[(ny * w as i64 + nx) as usize] = true;
                }
            }
        }
    }
    out
}

/// Render one orthographic view.
pub fn render(m: &Mesh, o: &RenderOptions) -> Image {
    let (yaw, pitch) = o.view;
    let r = rot(Axis::X, -pitch).mul_mat(&rot(Axis::Y, -yaw));
    let rt = mat_t(&r);
    let (wo, ho) = o.size;
    let ss = o.ss.max(1);
    let (wd, ht) = (wo * ss, ho * ss);
    let vv: Vec<Vec3> = m.v.iter().map(|p| r.mul_vec(*p)).collect();
    let (center, half) = match o.frame {
        Some(fr) => fr,
        None => {
            let (mut lo, mut hi) = (
                Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
                Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
            );
            for p in &vv {
                lo = lo.min(*p);
                hi = hi.max(*p);
            }
            if vv.is_empty() {
                (lo, hi) = (Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0));
            }
            let vb = hi - lo;
            let half = (vb.y / 2.0)
                .max(vb.x / 2.0 * ht as f64 / wd as f64)
                .max(1e-6)
                * 1.12;
            (rt.mul_vec((hi + lo) * 0.5), half)
        }
    };
    let cv = r.mul_vec(center);
    let scale = (ht as f64 / 2.0) / half;
    let sx: Vec<f64> = vv
        .iter()
        .map(|p| (p.x - cv.x) * scale + wd as f64 / 2.0)
        .collect();
    let sy: Vec<f64> = vv
        .iter()
        .map(|p| ht as f64 / 2.0 - (p.y - cv.y) * scale)
        .collect();
    let sz: Vec<f64> = vv.iter().map(|p| p.z).collect();

    let nw = m.face_normals();
    let n: Vec<Vec3> = nw.iter().map(|p| r.mul_vec(*p)).collect();
    let key = Vec3::new(-0.45, 0.65, 0.62).normalize();
    let sun = o.sun.map(|s| s.normalize());
    let lam: Vec<f64>;
    let mut shade_rgb: Vec<Rgb> = match sun {
        None => {
            let fill = Vec3::new(0.6, 0.1, 0.4).normalize();
            lam = n.iter().map(|q| q.dot(key).clamp(0.0, 1.0)).collect();
            n.iter()
                .zip(&m.c)
                .map(|(q, c)| {
                    let s = 0.38
                        + 0.62 * q.dot(key).clamp(0.0, 1.0)
                        + 0.12 * q.dot(fill).clamp(0.0, 1.0)
                        + 0.08 * q.y.clamp(0.0, 1.0);
                    clamp01(scale_rgb(*c, s))
                })
                .collect()
        }
        Some(l) => {
            lam = nw.iter().map(|q| q.dot(l).clamp(0.0, 1.0)).collect();
            nw.iter()
                .zip(&m.c)
                .zip(&lam)
                .map(|((q, c), la)| {
                    clamp01(scale_rgb(*c, 0.42 + 0.68 * la + 0.10 * q.y.clamp(0.0, 1.0)))
                })
                .collect()
        }
    };

    let painted = if o.style != Style::Studio { layer_mask(m, &m.painted) } else { vec![false; m.f.len()] };
    let lam: Vec<f64> = lam.iter().zip(&painted).map(|(l, p)| if *p { 1.0 } else { *l }).collect();
    let mut pid = vec![0usize; m.f.len()];
    let advanced = o.style == Style::ToonAdvanced;
    if o.style == Style::Toon || advanced {
        let cool = [0.22, 0.18, 0.36];
        for (i, c) in m.c.iter().enumerate() {
            shade_rgb[i] = if advanced {
                advanced_cel(*c, lam[i])
            } else if lam[i] > 0.62 {
                clamp01(c.map(|x| x * 1.07 + 0.03))
            } else if lam[i] > 0.22 {
                scale_rgb(*c, 0.84)
            } else {
                [0, 1, 2].map(|k| c[k] * 0.55 * 0.75 + cool[k] * 0.25)
            };
        }
        let mut names: HashMap<String, usize> = HashMap::new();
        for g in m.grp() {
            let n_ = names.len() + 1;
            let id = *names.entry(g.name).or_insert(n_);
            pid[g.start..g.end].iter_mut().for_each(|x| *x = id);
        }
        if !m.metal.is_empty() {
            // hard specular band on metal: half vector toward the camera
            let lv = match sun {
                None => key,
                Some(l) => r.mul_vec(l),
            };
            let hv = (lv + Vec3::Z).normalize();
            let metal = layer_mask(m, &m.metal);
            for i in 0..m.f.len() {
                if metal[i] && n[i].dot(hv) > 0.93 {
                    shade_rgb[i] = clamp01(m.c[i].map(|x| x * 0.35 + 0.72));
                }
            }
        }
    }
    let glow_f = layer_mask(m, &m.glow);
    for i in 0..m.f.len() {
        if glow_f[i] {
            shade_rgb[i] = clamp01(scale_rgb(m.c[i], 1.08));
        }
    }

    let front: Vec<bool> = n.iter().map(|q| q.z > -1e-6).collect();
    let (zbuf, fid) = raster(&sx, &sy, &sz, &m.f, wd, ht, Some(&front));
    let cover: Vec<bool> = fid.iter().map(|&f| f >= 0).collect();
    if o.style == Style::Anime {
        let mut out: Vec<Rgb> = (0..wd * ht)
            .map(|i| o.bg.unwrap_or_else(|| {
                let t = (i / wd) as f64 / (ht.max(2) - 1) as f64;
                [0, 1, 2].map(|c| BG_TOP[c] * (1.0 - t) + BG_BOT[c] * t)
            }))
            .collect();
        anime::paint(
            &anime::Scene {
                m,
                back: rt,
                light: sun.unwrap_or_else(|| rt.mul_vec(Vec3::new(-0.38, 0.62, 0.80).normalize())),
                eye: rt.mul_vec(Vec3::Z),
                screen: (&sx, &sy, &sz),
                size: (wd, ht),
                scale,
                center: cv,
                zbuf: &zbuf,
                fid: &fid,
                outline: o.outline,
                line: if o.line.is_finite() { o.line.clamp(0.0, 4.0) * ss as f64 } else { 0.0 },
                ink: if o.ink.is_finite() { o.ink.clamp(0.0, 1.0) } else { 0.75 },
            },
            &mut out,
        );
        if glow_f.iter().any(|&g| g) {
            let mut lamp = Image::new(wd, ht, [0.0; 3]);
            for i in (0..wd * ht).filter(|&i| cover[i] && glow_f[fid[i] as usize]) {
                lamp.px[i] = m.c[fid[i] as usize];
            }
            let halo = lamp.quantized().blur(scale * 0.010).quantized();
            for i in 0..wd * ht {
                // Screen, not sum: light backgrounds keep their color.
                out[i] = [0, 1, 2].map(|c| 1.0 - (1.0 - out[i][c].clamp(0.0, 1.0)) * (1.0 - 0.55 * halo.px[i][c]));
            }
        }
        let im = Image { w: wd, h: ht, px: out.into_iter().map(clamp01).collect() }.quantized();
        return im.resize(wo, ho);
    }
    let mut smooth_faces = vec![false; m.f.len()];
    if (o.style == Style::Studio || advanced) && !m.smooth.is_empty() {
        for group in m.grp() {
            if m.smooth.contains(&group.name) {
                smooth_faces[group.start..group.end].fill(true);
            }
        }
    }
    let advanced_metal = if advanced { layer_mask(m, &m.metal) } else { Vec::new() };
    let mut vertex_normals = vec![Vec3::ZERO; m.v.len()];
    if smooth_faces.iter().any(|&v| v) {
        for (fi, tri) in m.f.iter().enumerate() {
            if smooth_faces[fi] && (!advanced || (!advanced_metal[fi] && !glow_f[fi])) {
                let raw = (vv[tri[1] as usize] - vv[tri[0] as usize])
                    .cross(vv[tri[2] as usize] - vv[tri[0] as usize]);
                for &vi in tri {
                    vertex_normals[vi as usize] += raw;
                }
            }
        }
        vertex_normals
            .iter_mut()
            .for_each(|normal| *normal = normal.normalize());
    }
    let mut img = vec![[0.0; 3]; wd * ht];
    for i in 0..wd * ht {
        if cover[i] {
            let fi = fid[i] as usize;
            img[i] = shade_rgb[fi];
            if smooth_faces[fi] && !painted[fi] {
                let tri = m.f[fi].map(|v| v as usize);
                let (x, y) = ((i % wd) as f64 + 0.5, (i / wd) as f64 + 0.5);
                let (ax, ay) = (sx[tri[0]], sy[tri[0]]);
                let (bx, by) = (sx[tri[1]], sy[tri[1]]);
                let (cx, cy) = (sx[tri[2]], sy[tri[2]]);
                let den = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
                if den.abs() > 1e-12 {
                    let a = ((by - cy) * (x - cx) + (cx - bx) * (y - cy)) / den;
                    let b = ((cy - ay) * (x - cx) + (ax - cx) * (y - cy)) / den;
                    let c = 1.0 - a - b;
                    let normal = (vertex_normals[tri[0]] * a
                        + vertex_normals[tri[1]] * b
                        + vertex_normals[tri[2]] * c)
                        .normalize();
                    let factor = if let Some(light) = sun {
                        let world = rt.mul_vec(normal);
                        0.42 + 0.68 * world.dot(light).max(0.0) + 0.10 * world.y.max(0.0)
                    } else {
                        0.38 + 0.62 * normal.dot(key).max(0.0)
                            + 0.12 * normal.dot(Vec3::new(0.6, 0.1, 0.4).normalize()).max(0.0)
                            + 0.08 * normal.y.max(0.0)
                    };
                    img[i] = if advanced {
                        let light = sun.map_or_else(
                            || normal.dot(key),
                            |l| rt.mul_vec(normal).dot(l),
                        );
                        advanced_cel(m.c[fi], light.clamp(0.0, 1.0))
                    } else {
                        clamp01(scale_rgb(m.c[fi], factor))
                    };
                }
            }
        }
    }

    if !o.textures.is_empty() {
        let mut worn: Vec<Option<&Use>> = vec![None; m.f.len()];
        for g in m.grp() {
            worn[g.start..g.end].fill(pick(&o.textures, &g.name));
        }
        for i in (0..wd * ht).filter(|&i| cover[i]) {
            let fi = fid[i] as usize;
            let Some(u) = worn[fi] else { continue };
            let (x, y) = ((i % wd) as f64 + 0.5, (i / wd) as f64 + 0.5);
            let p = rt.mul_vec(Vec3::new((x - wd as f64 / 2.0) / scale + cv.x, (ht as f64 / 2.0 - y) / scale + cv.y, zbuf[i]));
            let (normal, paint) = (nw[fi].to_array(), u.material.paint());
            // A face seen at an angle is squeezed.
            let width = 1.0 / (scale * f64::from(u.material.meters) * u.scale * n[fi].z.max(0.2).sqrt());
            let c = paint.at(u.uv(p.to_array(), normal), width);
            // The face was shaded with the mean color; this puts the real one in its place.
            for k in 0..3 {
                let mean = f64::from(paint.average[k].max(0.02));
                let shine = f64::from(c[3] * c[k]);
                img[i][k] = (img[i][k] * f64::from(c[k]) / mean).max(shine).clamp(0.0, 1.0);
            }
        }
    }

    if let Some(l) = sun {
        if cover.iter().any(|&c| c) {
            // shadow map from the sun, then test every visible pixel against it
            let rl = basis(l);
            let vis: Vec<usize> = (0..wd * ht).filter(|&i| cover[i]).collect();
            let pl: Vec<Vec3> = vis
                .iter()
                .map(|&i| {
                    let (x, y) = ((i % wd) as f64, (i / wd) as f64);
                    let vx = (x + 0.5 - wd as f64 / 2.0) / scale + cv.x;
                    let vy = (ht as f64 / 2.0 - (y + 0.5)) / scale + cv.y;
                    rl.mul_vec(rt.mul_vec(Vec3::new(vx, vy, zbuf[i])))
                })
                .collect();
            let vl: Vec<Vec3> = m.v.iter().map(|p| rl.mul_vec(*p)).collect();
            let (mut lo2, mut hi2) = (pl[0], pl[0]);
            for p in &pl {
                lo2 = lo2.min(*p);
                hi2 = hi2.max(*p);
            }
            lo2 = lo2 - Vec3::new(2.0, 2.0, 2.0);
            hi2 = hi2 + Vec3::new(2.0, 2.0, 2.0);
            const SM: usize = 4096;
            let k = (SM - 1) as f64 / (hi2.x - lo2.x).max(hi2.y - lo2.y);
            let lx: Vec<f64> = vl.iter().map(|p| (p.x - lo2.x) * k).collect();
            let ly: Vec<f64> = vl.iter().map(|p| (hi2.y - p.y) * k).collect();
            let lz: Vec<f64> = vl.iter().map(|p| p.z).collect();
            let (smap, _) = raster(&lx, &ly, &lz, &m.f, SM, SM, None);
            let bias = 2.5 / k;
            for (j, &i) in vis.iter().enumerate() {
                let u = (((pl[j].x - lo2.x) * k) as i64).clamp(0, SM as i64 - 1) as usize;
                let v = (((hi2.y - pl[j].y) * k) as i64).clamp(0, SM as i64 - 1) as usize;
                let f = fid[i] as usize;
                let lit_face = nw[f].dot(l) > 0.0;
                let shadow = pl[j].z < smap[v * SM + u] - bias && lit_face && !glow_f[f] && !painted[f];
                if shadow {
                    img[i] = [
                        img[i][0] * 0.62,
                        img[i][1] * 0.62 + 0.01,
                        img[i][2] * 0.62 + 0.04,
                    ];
                }
            }
        }
    }

    let mut out: Vec<Rgb> = (0..wd * ht)
        .map(|i| {
            if cover[i] {
                img[i]
            } else {
                match o.bg {
                    Some(bg) => bg,
                    None => {
                        let t = if ht > 1 {
                            (i / wd) as f64 / (ht - 1) as f64
                        } else {
                            0.0
                        };
                        [0, 1, 2].map(|c| BG_TOP[c] * (1.0 - t) + BG_BOT[c] * t)
                    }
                }
            }
        })
        .collect();

    let at = |x: usize, y: usize| y * wd + x;
    if o.outline && advanced {
        // Separate masks avoid applying silhouette width to every detail.
        let mut silhouette = vec![false; wd * ht];
        let mut occlusion = vec![false; wd * ht];
        let mut detail = vec![false; wd * ht];
        let depth_limit = (half * 0.018).max(3.0 / scale);
        for (dy, dx) in [(0usize, 1usize), (1, 0)] {
            for y in 0..ht - dy {
                for x in 0..wd - dx {
                    let (a, b) = (at(x, y), at(x + dx, y + dy));
                    if !cover[a] && !cover[b] {
                        continue;
                    }
                    if cover[a] != cover[b] {
                        silhouette[a] = true;
                        silhouette[b] = true;
                        continue;
                    }
                    let (fa, fb) = (fid[a] as usize, fid[b] as usize);
                    let color_gap = (0..3)
                        .map(|k| (m.c[fa][k] - m.c[fb][k]).abs())
                        .fold(0.0_f64, f64::max);
                    match advanced_edge(
                        (true, true), fa == fb, (zbuf[a] - zbuf[b]).abs(),
                        depth_limit, n[fa].dot(n[fb]), pid[fa] != pid[fb],
                        color_gap, smooth_faces[fa] && smooth_faces[fb],
                    ) {
                        InkEdge::Occlusion => {
                            // Mark the near fragment; don't darken both sides
                            // of the depth discontinuity at full thickness.
                            occlusion[if zbuf[a] >= zbuf[b] { a } else { b }] = true;
                        }
                        InkEdge::Detail => detail[a] = true,
                        _ => {}
                    }
                }
            }
        }
        let width = if o.line.is_finite() { o.line.clamp(0.0, 4.0) } else { 1.6 };
        let ink = if o.ink.is_finite() { o.ink.clamp(0.0, 1.0) } else { 0.75 };
        if width > 0.0 && ink > 0.0 {
            let radius = |ratio: f64| (width * ss as f64 * ratio).round() as i64;
            let silhouette = dilate(&silhouette, wd, ht, radius(0.5));
            let occlusion = dilate(&occlusion, wd, ht, radius(0.25));
            let detail = dilate(&detail, wd, ht, radius(0.12));
            for i in 0..wd * ht {
                if silhouette[i] {
                    out[i] = [0, 1, 2].map(|k| out[i][k] * (1.0 - ink) + [0.07, 0.045, 0.065][k] * ink);
                } else if cover[i] && (occlusion[i] || detail[i]) {
                    let strength = ink * if occlusion[i] { 0.9 } else { 0.62 };
                    // Tint the internal ink by the material under the stroke.
                    let color = m.c[fid[i] as usize];
                    out[i] = [0, 1, 2].map(|k| {
                        let tinted = color[k] * 0.21 + [0.045, 0.025, 0.04][k];
                        out[i][k] * (1.0 - strength) + tinted * strength
                    });
                }
            }
        }
    } else if o.outline && o.style == Style::Toon {
        // comic convention: thick outer silhouette, thinner lines between parts
        let pp: Vec<usize> = (0..wd * ht)
            .map(|i| if cover[i] { pid[fid[i] as usize] } else { 0 })
            .collect();
        let zs: Vec<f64> = (0..wd * ht)
            .map(|i| if cover[i] { zbuf[i] } else { -1e9 })
            .collect();
        let mut inner = vec![false; wd * ht];
        let mut outer = vec![false; wd * ht];
        let thr = half * 0.03;
        for (dy, dx) in [(0usize, 1usize), (1, 0)] {
            for y in 0..ht - dy {
                for x in 0..wd - dx {
                    let (a, b) = (at(x, y), at(x + dx, y + dy));
                    let sil = cover[a] != cover[b] || (zs[a] - zs[b]).abs() > thr;
                    let e = pp[a] != pp[b] && !sil;
                    if sil {
                        outer[a] = true;
                        outer[b] = true;
                    }
                    if e {
                        inner[a] = true;
                        inner[b] = true;
                    }
                }
            }
        }
        let ro = (o.line * ss as f64 / 2.0).round() as i64;
        let ri = (o.line * ss as f64 * 0.28).round() as i64;
        let a = dilate(&outer, wd, ht, ro);
        let b = dilate(&inner, wd, ht, ri);
        for i in 0..wd * ht {
            if a[i] || b[i] {
                out[i] = [0.09, 0.07, 0.08];
            }
        }
    } else if o.outline {
        let any = cover.iter().any(|&c| c);
        let zmin = (0..wd * ht)
            .filter(|&i| cover[i])
            .map(|i| zbuf[i])
            .fold(f64::INFINITY, f64::min);
        let zs: Vec<f64> = (0..wd * ht)
            .map(|i| {
                if cover[i] {
                    zbuf[i]
                } else if any {
                    zmin - half
                } else {
                    0.0
                }
            })
            .collect();
        let nb: Vec<Vec3> = (0..wd * ht)
            .map(|i| {
                if cover[i] {
                    n[fid[i] as usize]
                } else {
                    Vec3::ZERO
                }
            })
            .collect();
        let mut edge = vec![false; wd * ht];
        let thr = half * 0.02;
        for (dy, dx) in [(0usize, 1usize), (1, 0), (1, 1)] {
            for y in 0..ht - dy {
                for x in 0..wd - dx {
                    let (a, b) = (at(x, y), at(x + dx, y + dy));
                    let both = cover[a] && cover[b];
                    if (zs[a] - zs[b]).abs() > thr
                        || (nb[a].dot(nb[b]) < 0.55 && both)
                        || cover[a] != cover[b]
                    {
                        edge[a] = true;
                    }
                }
            }
        }
        let inkc = [0.16, 0.13, 0.11];
        for i in 0..wd * ht {
            if edge[i] {
                out[i] = [0, 1, 2].map(|c| out[i][c] * (1.0 - o.ink) + inkc[c] * o.ink);
            }
        }
    }

    if glow_f.iter().any(|&g| g) && cover.iter().any(|&c| c) {
        // halo: blur the emissive pixels and add them on top (ink lines included)
        let mut gm = Image::new(wd, ht, [0.0; 3]);
        for i in 0..wd * ht {
            if cover[i] && glow_f[fid[i] as usize] {
                gm.px[i] = m.c[fid[i] as usize];
            }
        }
        let halo = gm.quantized().blur(wd.max(ht) as f64 * 0.012).quantized();
        for i in 0..wd * ht {
            out[i] = [0, 1, 2].map(|c| out[i][c] + halo.px[i][c] * 0.9);
        }
    }
    let im = Image {
        w: wd,
        h: ht,
        px: out.into_iter().map(clamp01).collect(),
    }
    .quantized();
    im.resize(wo, ho)
}

/// Options for [`sheet`].
#[derive(Clone, Debug)]
pub struct SheetOptions {
    pub views: Vec<String>,
    pub size: usize,
    pub title: String,
    pub notes: Vec<String>,
    /// Unit length in meters for tick marks (e.g. head height).
    pub ruler: Option<f64>,
    pub style: Style,
    /// Zoom on the parts whose name contains this text.
    pub focus: Option<String>,
    pub textures: Vec<Use>,
}

impl Default for SheetOptions {
    fn default() -> Self {
        SheetOptions {
            views: ["front", "side", "back", "three_quarter"]
                .map(String::from)
                .to_vec(),
            size: 420,
            title: String::new(),
            notes: Vec::new(),
            ruler: None,
            style: Style::Studio,
            focus: None,
            textures: Vec::new(),
        }
    }
}

fn rgb8(r: u8, g: u8, b: u8) -> Rgb {
    [r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0]
}

/// Contact sheet for critique: several views at the SAME scale and a ruler.
pub fn sheet(m: &Mesh, o: &SheetOptions) -> Result<Image, String> {
    let (lo, hi) = m.bounds();
    let center = (lo + hi) * 0.5;
    let dims = hi - lo;
    // Use one shared scale, but fit the projected bounds of every requested
    // view. The model-space largest axis underestimates diagonal 3/4 views and
    // can let ears, weapons or scenery overlap the view label or panel edge.
    let mut half: f64 = 0.0;
    for name in &o.views {
        let (yaw, pitch) = view_angles(name).ok_or_else(|| format!("unknown view: {name}"))?;
        let r = rot(Axis::X, -pitch).mul_mat(&rot(Axis::Y, -yaw));
        let (mut min, mut max) = (
            Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
            Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
        );
        for x in [lo.x, hi.x] {
            for y in [lo.y, hi.y] {
                for z in [lo.z, hi.z] {
                    let p = r.mul_vec(Vec3::new(x, y, z));
                    min = min.min(p);
                    max = max.max(p);
                }
            }
        }
        let projected = max - min;
        half = half.max(projected.x.max(projected.y) / 2.0);
    }
    let half = half.max(dims.x.max(dims.y).max(dims.z) / 2.0).max(1e-6) * 1.12;
    let (center, half) = match &o.focus {
        Some(name) => focus_frame(m, name)?,
        None => (center, half),
    };
    let size = o.size;
    let tile = &|v: &String| -> Result<Image, String> {
        let view = view_angles(v).ok_or_else(|| format!("unknown view: {v}"))?;
        let base = RenderOptions {
            textures: o.textures.clone(),
            view,
            style: o.style,
            ..Default::default()
        };
        if v == "game" {
            // what the player sees: small, then scaled up
            let small = render(
                m,
                &RenderOptions {
                    size: (size / 2, size / 2),
                    frame: Some((center, half * 1.15)),
                    line: 1.2,
                    ss: 3,
                    ..base
                },
            );
            return Ok(small.resize(size, size));
        }
        Ok(render(
            m,
            &RenderOptions {
                size: (size, size),
                frame: Some((center, half)),
                ..base
            },
        ))
    };
    // One thread per view; each render is independent and deterministic.
    let tiles: Vec<Image> = std::thread::scope(|s| {
        let jobs: Vec<_> = o.views.iter().map(|v| s.spawn(move || tile(v))).collect();
        jobs.into_iter()
            .map(|j| j.join().map_err(|_| "render failed".to_string())?)
            .collect::<Result<_, String>>()
    })?;
    let (head, foot) = (46usize, 18 + 18 * o.notes.len());
    let mut s = Image::new(
        size * tiles.len().max(1),
        size + head + foot,
        rgb8(36, 32, 28),
    );
    let title = if !o.title.is_empty() {
        o.title.as_str()
    } else if !m.name.is_empty() {
        m.name.as_str()
    } else {
        "GeoMeshy"
    };
    s.text(12.0, 12.0, title, rgb8(240, 228, 200), 20.0, "la");
    let info = format!(
        "{:.2} x {:.2} x {:.2} m · {} tris",
        dims.x,
        dims.y,
        dims.z,
        geomeshy_export::viewer::thousands(m.f.len())
    );
    s.text(
        (size * tiles.len()) as f64 - 12.0,
        16.0,
        &info,
        rgb8(190, 180, 160),
        14.0,
        "ra",
    );
    let red = rgb8(120, 40, 30);
    for (i, (v, im)) in o.views.iter().zip(&tiles).enumerate() {
        let x0 = (i * size) as f64;
        s.paste(im, (i * size) as i64, head as i64);
        s.text(
            x0 + 8.0,
            head as f64 + 6.0,
            &v.replace('_', " "),
            rgb8(60, 50, 40),
            14.0,
            "la",
        );
        if let Some(ruler) = o.ruler.filter(|r| *r > 0.0 && o.focus.is_none()) {
            if ["front", "side", "back"].contains(&v.as_str()) {
                // ticks every `ruler` meters, from the ground
                let px_per_m = (size as f64 / 2.0) / half;
                let y_ground = head as f64 + size as f64 / 2.0 + (center.y - lo.y) * px_per_m;
                let n = (dims.y / ruler).ceil() as usize;
                for k in 0..=n {
                    let y = y_ground - k as f64 * ruler * px_per_m;
                    s.line(
                        (x0 + size as f64 - 26.0, y),
                        (x0 + size as f64 - 12.0, y),
                        red,
                        2.0,
                    );
                    s.text(x0 + size as f64 - 30.0, y, &k.to_string(), red, 14.0, "rm");
                }
            }
        }
    }
    for (j, note) in o.notes.iter().enumerate() {
        s.text(
            12.0,
            (size + head + 8 + 18 * j) as f64,
            note,
            rgb8(210, 200, 180),
            14.0,
            "la",
        );
    }
    Ok(s)
}

/// Side-by-side evolution strip (one image per iteration).
pub fn strip(images: &[Image], labels: &[String], height: usize) -> Image {
    let ims: Vec<Image> = images
        .iter()
        .map(|im| im.resize((im.w * height / im.h.max(1)).max(1), height))
        .collect();
    let w: usize = ims.iter().map(|i| i.w).sum();
    let mut s = Image::new(w.max(1), height + 34, rgb8(36, 32, 28));
    let mut x = 0;
    for (im, lb) in ims.iter().zip(labels) {
        s.paste(im, x as i64, 34);
        s.text(
            (x + im.w / 2) as f64,
            8.0,
            lb,
            rgb8(240, 228, 200),
            16.0,
            "ma",
        );
        x += im.w;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use geomeshy_mesh::prims;

    fn sample() -> Mesh {
        Mesh::join([
            &prims::box_(1.0, 1.0, 1.0, [0.8, 0.2, 0.2])
                .move_by(0.0, 0.5, 0.0)
                .named("body")
                .metallic(),
            &prims::sphere(0.2, 12, 8, [0.2, 0.9, 1.0])
                .move_by(0.0, 1.2, 0.0)
                .named("eye")
                .glowing(),
        ])
    }

    fn covered(im: &Image) -> usize {
        let bg = Image::new(1, 1, BG_TOP).quantized().px[0];
        im.px
            .iter()
            .filter(|p| (p[0] - bg[0]).abs() > 0.05 || (p[2] - bg[2]).abs() > 0.05)
            .count()
    }

    #[test]
    fn renders_every_style() {
        let m = sample();
        for style in [Style::Studio, Style::Toon, Style::ToonAdvanced, Style::Anime] {
            let im = render(
                &m,
                &RenderOptions {
                    size: (96, 96),
                    style,
                    ..Default::default()
                },
            );
            assert_eq!((im.w, im.h), (96, 96));
            assert!(covered(&im) > 1000, "{style:?}");
        }
        let sun = render(
            &m,
            &RenderOptions {
                size: (64, 64),
                sun: Some(Vec3::new(-0.5, 0.8, 0.4)),
                ..Default::default()
            },
        );
        assert!(covered(&sun) > 300);
    }

    #[test]
    fn deterministic() {
        let m = sample();
        let o = RenderOptions {
            size: (64, 64),
            style: Style::Toon,
            ..Default::default()
        };
        assert_eq!(render(&m, &o).encode_png(), render(&m, &o).encode_png());
    }

    #[test]
    fn advanced_ink_classifies_edges_without_wireframe() {
        assert_eq!(advanced_edge((true, false), false, 0.0, 0.1, 1.0, false, 0.0, false), InkEdge::Silhouette);
        assert_eq!(advanced_edge((false, false), false, 1.0, 0.1, 0.0, true, 1.0, false), InkEdge::None);
        assert_eq!(advanced_edge((true, true), false, 0.2, 0.1, 1.0, false, 0.0, false), InkEdge::Occlusion);
        assert_eq!(advanced_edge((true, true), false, 0.0, 0.1, 0.5, false, 0.0, false), InkEdge::Detail);
        assert_eq!(advanced_edge((true, true), false, 0.0, 0.1, 0.5, false, 0.0, true), InkEdge::None);
        assert_eq!(advanced_edge((true, true), false, 0.0, 0.1, 1.0, true, 0.2, true), InkEdge::Detail);
        assert_eq!(advanced_edge((true, true), false, 0.0, 0.1, 1.0, false, 0.0, false), InkEdge::None);
        assert_eq!(advanced_edge((true, true), true, 1.0, 0.1, 0.0, true, 1.0, false), InkEdge::None);
    }

    #[test]
    fn advanced_bands_and_render_controls() {
        let color = [0.8, 0.4, 0.2];
        assert_eq!(advanced_cel(color, 0.1), advanced_cel(color, 0.2));
        assert_ne!(advanced_cel(color, 0.1), advanced_cel(color, 0.5));
        assert_ne!(advanced_cel(color, 0.5), advanced_cel(color, 0.9));
        assert_eq!(Style::parse("toon-advanced"), Some(Style::ToonAdvanced));
        let m = sample();
        let o = RenderOptions {
            size: (96, 96),
            style: Style::ToonAdvanced,
            line: 2.0,
            ink: 1.0,
            ..Default::default()
        };
        let a = render(&m, &o).encode_png();
        assert_eq!(a, render(&m, &o).encode_png());
        let without = RenderOptions { outline: false, ..o.clone() };
        let disabled = RenderOptions { ink: 0.0, ..o.clone() };
        let zero_width = RenderOptions { line: 0.0, ..o };
        assert_ne!(a, render(&m, &without).encode_png());
        assert_eq!(render(&m, &without).encode_png(), render(&m, &disabled).encode_png());
        assert_eq!(render(&m, &without).encode_png(), render(&m, &zero_width).encode_png());
    }

    #[test]
    fn anime_is_smooth_repeatable_and_keeps_painted_colors() {
        let color = [0.8, 0.4, 0.2];
        let mut m = prims::sphere(0.5, 24, 16, color).named("ball");
        let o = RenderOptions { size: (96, 96), style: Style::Anime, outline: false, ..Default::default() };
        let tones = |im: &Image| {
            let mut t: Vec<_> = im.px.iter().map(|p| p.map(|c| (c * 255.0).round() as i64)).collect();
            t.sort_unstable();
            t.dedup();
            t.len()
        };
        let lit = render(&m, &o);
        let (shaded, again) = (tones(&lit), render(&m, &o));
        assert_eq!(lit.encode_png(), again.encode_png());
        let inked = render(&m, &RenderOptions { outline: true, ..o.clone() });
        assert_ne!(lit.encode_png(), inked.encode_png());
        m.painted.insert("ball".into());
        let flat = render(&m, &o);
        assert!(shaded > tones(&flat) + 50, "{shaded} {}", tones(&flat));
        let mid = flat.px[48 * 96 + 48];
        assert!((0..3).all(|k| (mid[k] - color[k]).abs() < 0.02), "{mid:?}");
    }

    #[test]
    fn sheet_layout() {
        let s = sheet(
            &sample(),
            &SheetOptions {
                size: 80,
                notes: vec!["a".into()],
                ruler: Some(0.5),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!((s.w, s.h), (320, 80 + 46 + 36));
        assert!(sheet(
            &sample(),
            &SheetOptions {
                views: vec!["nope".into()],
                ..Default::default()
            }
        )
        .is_err());
    }
}
