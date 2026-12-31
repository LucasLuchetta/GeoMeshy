//! Presentation renders: a small multi-threaded CPU path tracer.
//!
//! Soft sun shadows, sky light, one color bounce, rough metals and glow, then an
//! edge-aware filter. No GPU, no browser. Output depends only on scene and options.

use std::ops::{Add, Mul, Sub};

use geomeshy_core::{Rgb, Vec3};
use geomeshy_materials::Use;
use geomeshy_mesh::Mesh;

use crate::Image;

mod hdri;
pub use hdri::Hdri;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct V(f32, f32, f32);

impl V {
    fn of(p: Vec3) -> V {
        V(p.x as f32, p.y as f32, p.z as f32)
    }
    fn dot(self, o: V) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    fn cross(self, o: V) -> V {
        V(
            self.1 * o.2 - self.2 * o.1,
            self.2 * o.0 - self.0 * o.2,
            self.0 * o.1 - self.1 * o.0,
        )
    }
    fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    fn unit(self) -> V {
        self * (1.0 / self.len().max(1e-20))
    }
    fn mul(self, o: V) -> V {
        V(self.0 * o.0, self.1 * o.1, self.2 * o.2)
    }
    fn min(self, o: V) -> V {
        V(self.0.min(o.0), self.1.min(o.1), self.2.min(o.2))
    }
    fn max(self, o: V) -> V {
        V(self.0.max(o.0), self.1.max(o.1), self.2.max(o.2))
    }
    fn top(self) -> f32 {
        self.0.max(self.1).max(self.2)
    }
    fn axis(self, k: usize) -> f32 {
        [self.0, self.1, self.2][k]
    }
    fn mix(self, o: V, t: f32) -> V {
        self * (1.0 - t) + o * t
    }
}
impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        V(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        V(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, k: f32) -> V {
        V(self.0 * k, self.1 * k, self.2 * k)
    }
}

/// Surface properties of a group of triangles.
#[derive(Clone, Debug)]
pub struct Look {
    /// Linear factor multiplied by the vertex colors.
    pub tint: [f64; 3],
    pub metallic: f64,
    pub roughness: f64,
    pub glow: f64,
    /// Water, glass, gems: 0 is solid. Only the studio light draws it.
    pub clear: f64,
    /// Library material that gives the color point by point.
    pub texture: Option<Use>,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            tint: [1.0; 3],
            metallic: 0.0,
            roughness: 0.7,
            glow: 0.0,
            clear: 0.0,
            texture: None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Tri {
    p: V,
    e1: V,
    e2: V,
    n: [V; 3],
    c: [V; 3],
    look: u32,
}

/// Triangles ready to be traced.
#[derive(Clone, Debug, Default)]
pub struct Scene {
    tris: Vec<Tri>,
    looks: Vec<Look>,
    nodes: Vec<Node>,
}

#[derive(Clone, Copy, Debug)]
struct Node {
    lo: V,
    hi: V,
    /// Leaf: first triangle. Branch: right child (the left one follows this node).
    at: u32,
    count: u32,
}

fn linear(c: Rgb) -> [f64; 3] {
    c.map(|x| {
        let x = x.clamp(0.0, 1.0);
        if x > 0.04045 {
            ((x + 0.055) / 1.055).powf(2.4)
        } else {
            x / 12.92
        }
    })
}

impl Scene {
    pub fn new() -> Scene {
        Scene::default()
    }

    pub fn look(&mut self, look: Look) -> u32 {
        self.looks.push(look);
        self.looks.len() as u32 - 1
    }

    /// Add a triangle with corner normals and linear corner colors.
    pub fn push(&mut self, p: [Vec3; 3], n: [Vec3; 3], c: [[f64; 3]; 3], look: u32) {
        let q = p.map(V::of);
        let (e1, e2) = (q[1] - q[0], q[2] - q[0]);
        if e1.cross(e2).len() > 0.0 {
            self.tris.push(Tri {
                p: q[0],
                e1,
                e2,
                n: n.map(V::of),
                c: c.map(|c| V(c[0] as f32, c[1] as f32, c[2] as f32)),
                look,
            });
        }
    }

    /// Add a mesh. Layers in `Mesh::smooth` get interpolated normals up to 60 degrees.
    pub fn add_mesh(&mut self, m: &Mesh, looks: impl Fn(&str) -> Option<Look>) {
        let face = m.face_normals();
        for g in m.grp() {
            let look = looks(&g.name).unwrap_or(Look {
                metallic: if m.metal.contains(&g.name) { 0.85 } else { 0.0 },
                roughness: if m.metal.contains(&g.name) { 0.34 } else { 0.7 },
                glow: if m.glow.contains(&g.name) { 1.0 } else { 0.0 },
                ..Default::default()
            });
            let id = self.look(look);
            let smooth = m.smooth.contains(&g.name);
            let key = |i: u32| m.v[i as usize].to_array().map(|x| (x * 1e5).round() as i64);
            let mut around = std::collections::HashMap::<[i64; 3], Vec<usize>>::new();
            if smooth {
                for f in g.start..g.end {
                    for i in m.f[f] {
                        around.entry(key(i)).or_default().push(f);
                    }
                }
            }
            for f in g.start..g.end {
                let mut n = [face[f]; 3];
                let mut c = [linear(m.c[f]); 3];
                if smooth {
                    for k in 0..3 {
                        let (mut sum, mut col, mut w) = (Vec3::ZERO, [0.0; 3], 0.0);
                        for &j in &around[&key(m.f[f][k])] {
                            if face[j].dot(face[f]) > 0.5 {
                                let a = m.face_cross(j).length();
                                sum += face[j] * a;
                                let cj = linear(m.c[j]);
                                (0..3).for_each(|x| col[x] += cj[x] * a);
                                w += a;
                            }
                        }
                        if w > 0.0 && sum.length() > 0.0 {
                            n[k] = sum.normalize();
                            c[k] = col.map(|x| x / w);
                        }
                    }
                }
                self.push(m.tri(f), n, c, id);
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.tris.is_empty()
    }

    fn bounds(&self) -> (V, V) {
        self.nodes.first().map_or((V::default(), V::default()), |n| (n.lo, n.hi))
    }

    fn index(&mut self) {
        if !self.nodes.is_empty() || self.tris.is_empty() {
            return;
        }
        let mut tris = std::mem::take(&mut self.tris);
        fn extent(t: &[Tri]) -> (V, V) {
            t.iter().fold((V(1e30, 1e30, 1e30), V(-1e30, -1e30, -1e30)), |(lo, hi), t| {
                let (b, c) = (t.p + t.e1, t.p + t.e2);
                (lo.min(t.p).min(b).min(c), hi.max(t.p).max(b).max(c))
            })
        }
        fn area(b: (V, V)) -> f32 {
            let d = b.1 - b.0;
            if d.0 < 0.0 { 0.0 } else { d.0 * d.1 + d.1 * d.2 + d.2 * d.0 }
        }
        fn build(t: &mut [Tri], base: u32, nodes: &mut Vec<Node>) {
            let b = extent(t);
            let me = nodes.len();
            nodes.push(Node { lo: b.0, hi: b.1, at: base, count: t.len() as u32 });
            if t.len() <= 4 {
                return;
            }
            let mid = |t: &Tri, k: usize| (t.p + (t.e1 + t.e2) * (1.0 / 3.0)).axis(k);
            // Binned surface-area heuristic.
            const BINS: usize = 12;
            let mut best = (f32::INFINITY, 0, 0.0);
            for k in 0..3 {
                let (lo, hi) = t.iter().fold((f32::MAX, f32::MIN), |(l, h), t| (l.min(mid(t, k)), h.max(mid(t, k))));
                if hi - lo < 1e-9 {
                    continue;
                }
                let empty = (V(1e30, 1e30, 1e30), V(-1e30, -1e30, -1e30));
                let mut bins = [(0usize, empty); BINS];
                for x in t.iter() {
                    let i = (((mid(x, k) - lo) / (hi - lo) * BINS as f32) as usize).min(BINS - 1);
                    let e = extent(std::slice::from_ref(x));
                    bins[i].0 += 1;
                    bins[i].1 = (bins[i].1 .0.min(e.0), bins[i].1 .1.max(e.1));
                }
                for s in 1..BINS {
                    let side = |r: &[(usize, (V, V))]| {
                        r.iter().fold((0usize, empty), |a, b| (a.0 + b.0, (a.1 .0.min(b.1 .0), a.1 .1.max(b.1 .1))))
                    };
                    let (l, r) = (side(&bins[..s]), side(&bins[s..]));
                    if l.0 == 0 || r.0 == 0 {
                        continue;
                    }
                    let cost = l.0 as f32 * area(l.1) + r.0 as f32 * area(r.1);
                    if cost < best.0 {
                        best = (cost, k, lo + (hi - lo) * s as f32 / BINS as f32);
                    }
                }
            }
            let mut cut = 0;
            if best.0.is_finite() {
                for i in 0..t.len() {
                    if mid(&t[i], best.1) < best.2 {
                        t.swap(i, cut);
                        cut += 1;
                    }
                }
            }
            if cut == 0 || cut == t.len() {
                cut = t.len() / 2;
            }
            let (a, b) = t.split_at_mut(cut);
            build(a, base, nodes);
            nodes[me].at = nodes.len() as u32;
            nodes[me].count = 0;
            build(b, base + cut as u32, nodes);
        }
        build(&mut tris, 0, &mut self.nodes);
        self.tris = tris;
    }

    /// Nearest hit: (distance, triangle, u, v). `any` stops at the first one.
    fn hit(&self, o: V, d: V, max: f32, any: bool) -> Option<(f32, u32, f32, f32)> {
        let inv = V(1.0 / d.0, 1.0 / d.1, 1.0 / d.2);
        let enter = |n: &Node, max: f32| {
            let (a, b) = ((n.lo - o).mul(inv), (n.hi - o).mul(inv));
            let (lo, hi) = (a.min(b).top().max(0.0), a.max(b));
            let hi = hi.0.min(hi.1).min(hi.2).min(max);
            if lo <= hi { lo } else { f32::INFINITY }
        };
        let mut best = None;
        let mut far = max;
        let mut stack = [0u32; 64];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let i = stack[top] as usize;
            let n = &self.nodes[i];
            if enter(n, far) == f32::INFINITY {
                continue;
            }
            if n.count > 0 {
                for k in n.at..n.at + n.count {
                    let t = &self.tris[k as usize];
                    let h = d.cross(t.e2);
                    let det = t.e1.dot(h);
                    if det == 0.0 {
                        continue;
                    }
                    let f = 1.0 / det;
                    let s = o - t.p;
                    let u = f * s.dot(h);
                    let q = s.cross(t.e1);
                    let v = f * d.dot(q);
                    let x = f * t.e2.dot(q);
                    if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && x > 0.0 && x < far {
                        far = x;
                        best = Some((x, k, u, v));
                        if any {
                            return best;
                        }
                    }
                }
            } else if top + 2 <= stack.len() {
                let (l, r) = (i as u32 + 1, n.at);
                let (a, b) = (enter(&self.nodes[l as usize], far), enter(&self.nodes[r as usize], far));
                let (near, away) = if a <= b { (l, r) } else { (r, l) };
                if a.max(b) < f32::INFINITY {
                    stack[top] = away;
                    top += 1;
                }
                if a.min(b) < f32::INFINITY {
                    stack[top] = near;
                    top += 1;
                }
            }
        }
        best
    }
}

/// What a ray of [`Rays`] met.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// Index in the list the rays were made from.
    pub triangle: usize,
    pub distance: f64,
    pub barycentric: [f64; 3],
    /// The ray came from the side the triangle faces.
    pub front: bool,
}

/// Triangles for many rays, in the single precision of the photo renderer.
pub struct Rays(Scene);

impl Rays {
    /// Triangles without area are left out and keep their number.
    pub fn new(triangles: impl Iterator<Item = [Vec3; 3]>) -> Rays {
        let mut s = Scene::default();
        triangles.enumerate().for_each(|(i, p)| s.push(p, [Vec3::ZERO; 3], [[0.0; 3]; 3], i as u32));
        s.index();
        Rays(s)
    }

    /// Closest hit of a ray with a unit direction, from either side.
    pub fn trace(&self, from: Vec3, d: Vec3, far: f64) -> Option<Hit> {
        if self.0.is_empty() {
            return None;
        }
        let d = V::of(d);
        let (x, k, u, v) = self.0.hit(V::of(from), d, far as f32, false)?;
        let (t, u, v) = (&self.0.tris[k as usize], f64::from(u), f64::from(v));
        Some(Hit { triangle: t.look as usize, distance: x.into(), barycentric: [1.0 - u - v, u, v], front: t.e1.cross(t.e2).dot(d) < 0.0 })
    }

    /// Whether anything lies closer than `far`.
    pub fn blocked(&self, from: Vec3, d: Vec3, far: f64) -> bool {
        !self.0.is_empty() && self.0.hit(V::of(from), V::of(d), far as f32, true).is_some()
    }
}

#[derive(Clone, Debug)]
pub struct PhotoOptions {
    pub size: (usize, usize),
    /// Camera direction in degrees; same convention as the contact sheet views.
    pub yaw: f64,
    pub pitch: f64,
    /// Vertical field of view in degrees.
    pub fov: f64,
    /// Zoom factor on top of automatic framing.
    pub zoom: f64,
    /// Center and radius to frame; `None` fits the whole scene in the image.
    pub frame: Option<(Vec3, f64)>,
    /// Fit every angle of a full turn, so a turntable does not zoom in and out.
    pub all_around: bool,
    /// Turn the model around Y, keeping camera and light fixed (turntables).
    pub spin: f64,
    pub samples: usize,
    /// sRGB background.
    pub background: Rgb,
    /// Show a floor that receives the shadow.
    pub floor: bool,
    /// Sun direction (towards it), relative to the camera.
    pub sun: Vec3,
    pub exposure: f64,
    /// Which light and how much of the materials is drawn.
    pub light: Light,
    /// Depth of field: lens opening as a part of the framed radius; 0 keeps everything sharp.
    pub lens: f64,
    /// Same camera rays, one gray material: shows the shape without color, texture, metal or glow.
    pub clay: bool,
    /// Light the model with a photographed surrounding instead of `light` and `sun`.
    pub hdri: Option<Surrounding>,
}

/// How a photo uses an [`Hdri`].
#[derive(Clone, Debug)]
pub struct Surrounding {
    pub map: std::sync::Arc<Hdri>,
    /// Degrees around the vertical.
    pub turn: f64,
    /// 1 lights the floor as much as [`Light::Day`] does, whatever the scale of the file.
    pub power: f64,
    /// Show the surrounding behind the model, without a floor.
    pub shown: bool,
}

/// Lighting of a photo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Light {
    /// Bright open sky and a plain backdrop.
    #[default]
    Day,
    /// Dark photo studio: soft boxes, rim lights, a floor that reflects, and the relief,
    /// roughness and metal of library materials at every point.
    Studio,
}

impl Default for PhotoOptions {
    fn default() -> Self {
        PhotoOptions {
            size: (960, 720),
            yaw: 35.0,
            pitch: -18.0,
            fov: 26.0,
            zoom: 1.0,
            frame: None,
            all_around: false,
            spin: 0.0,
            samples: 48,
            background: [0.80, 0.84, 0.87],
            floor: true,
            sun: Vec3::new(-0.55, 0.85, 0.6),
            exposure: 1.0,
            light: Light::Day,
            lens: 0.0,
            clay: false,
            hdri: None,
        }
    }
}

const SUN: V = V(3.1, 2.85, 2.45);

/// Color of clay, linear.
const CLAY: V = V(0.55, 0.55, 0.55);

fn gray(c: V) -> V {
    let l = c.dot(V(0.2126, 0.7152, 0.0722));
    V(l, l, l)
}

/// Studio environment: cool sky, warm ground, two soft boxes for reflections.
fn sky(d: V) -> V {
    let up = d.1;
    let base = if up > 0.0 {
        V(0.78, 0.88, 1.0).mix(V(0.42, 0.60, 0.95), up.sqrt())
    } else {
        V(0.62, 0.56, 0.5).mix(V(0.34, 0.30, 0.27), (-up).sqrt())
    };
    let glow = |c: V, sharp: f32, k: f32| (d.dot(c.unit()).max(0.0)).powf(sharp) * k;
    base * 0.85 + V(1.0, 0.95, 0.88) * glow(V(-0.8, 0.7, 0.5), 24.0, 2.2) + V(0.8, 0.9, 1.0) * glow(V(0.9, 0.35, -0.4), 40.0, 1.6)
}

/// Dark studio around the camera: x right, y up, z towards the viewer.
fn studio(d: V) -> V {
    // Direction, half width, half height (tangents), color.
    const BOXES: [(V, f32, f32, V); 4] = [
        (V(-0.62, 0.62, 0.48), 0.42, 0.30, V(9.0, 8.2, 7.2)),
        (V(0.86, 0.22, -0.46), 0.16, 0.85, V(7.0, 8.4, 11.0)),
        (V(-0.88, 0.16, -0.45), 0.10, 0.80, V(8.5, 5.4, 3.4)),
        (V(0.55, 0.12, 0.83), 0.30, 0.42, V(0.75, 0.9, 1.15)),
    ];
    let mut out = V(0.050, 0.058, 0.075).mix(V(0.16, 0.18, 0.22), (d.1 * 0.5 + 0.5).clamp(0.0, 1.0).powi(2));
    for (c, w, h, k) in BOXES {
        let c = c.unit();
        let front = d.dot(c);
        if front <= 0.05 {
            continue;
        }
        let x = V(c.2, 0.0, -c.0).unit();
        let y = c.cross(x);
        let edge = |v: f32, half: f32| ((half - (v / front).abs()) / (half * 0.35)).clamp(0.0, 1.0);
        let e = edge(d.dot(x), w) * edge(d.dot(y), h);
        out = out + k * (e * e * (3.0 - 2.0 * e));
    }
    // Large dim panel overhead opens the shadows.
    out + V(0.85, 0.92, 1.05) * (d.1.max(0.0).powi(4) * 0.9)
}

/// Key light of the studio.
const KEY: V = V(4.6, 4.2, 3.7);

/// Mean of `sky` over the hemisphere above a floor, cosine weighted (measured once).
const FLOOR_SKY: V = V(0.77, 0.89, 1.06);

struct Rand(u32);
impl Rand {
    fn new(x: usize, y: usize, s: usize) -> Rand {
        let mut r = Rand((x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ (s as u32).wrapping_mul(0xc2b2_ae3d) ^ 0x5bd1_e995);
        r.f();
        r.f();
        r
    }
    fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
        let w = ((self.0 >> ((self.0 >> 28) + 4)) ^ self.0).wrapping_mul(277_803_737);
        ((w >> 22) ^ w) as f32 / 4_294_967_296.0
    }
}

fn frame(n: V) -> (V, V) {
    let a = if n.0.abs() > 0.8 { V(0.0, 1.0, 0.0) } else { V(1.0, 0.0, 0.0) };
    let t = n.cross(a).unit();
    (t, n.cross(t))
}

fn cosine(n: V, a: f32, b: f32) -> V {
    let (t, s) = frame(n);
    let (r, p) = (a.sqrt(), b * std::f32::consts::TAU);
    (t * (r * p.cos()) + s * (r * p.sin()) + n * (1.0 - a).max(0.0).sqrt()).unit()
}

struct Surface {
    p: V,
    n: V,
    /// Geometric normal facing the viewer.
    g: V,
    /// Normal without the relief of the material; guides the filter.
    smooth: V,
    /// The ray is leaving a clear body.
    inside: bool,
    color: V,
    look: Look,
}

struct Tracer<'a> {
    scene: &'a Scene,
    sun: V,
    floor: Option<f32>,
    eps: f32,
    bg: V,
    studio: bool,
    /// Some material lets light through.
    clear: bool,
    /// Camera axes on the ground, to turn the studio with the camera.
    turn: (f32, f32),
    /// Center of the picture and its radius.
    center: V,
    radius: f32,
    clay: bool,
    env: Option<Env<'a>>,
    /// Light of the sky on a level floor, divided by pi.
    floor_sky: V,
}

/// An [`Hdri`] in place: its brightness and its turn against the model.
struct Env<'a> {
    map: &'a Hdri,
    k: f32,
    turn: (f32, f32),
    shown: bool,
}

impl Env<'_> {
    fn to_map(&self, d: V) -> V {
        let (c, s) = self.turn;
        V(d.0 * c + d.2 * s, d.1, d.2 * c - d.0 * s)
    }
    fn to_model(&self, d: V) -> V {
        let (c, s) = self.turn;
        V(d.0 * c - d.2 * s, d.1, d.2 * c + d.0 * s)
    }
}

impl Tracer<'_> {
    fn shown(&self) -> Option<&Env<'_>> {
        self.env.as_ref().filter(|e| e.shown)
    }

    fn around(&self, d: V) -> V {
        if let Some(e) = &self.env {
            return e.map.soft(e.to_map(d)) * e.k;
        }
        if !self.studio {
            return sky(d);
        }
        let (c, s) = self.turn;
        studio(V(d.0 * c - d.2 * s, d.1, d.0 * s + d.2 * c))
    }

    /// Backdrop behind everything in the studio: a soft pool of light.
    fn backdrop(&self, d: V) -> V {
        if let Some(e) = self.shown() {
            return e.map.whole(e.to_map(d)) * e.k;
        }
        let (c, s) = self.turn;
        let q = V(d.0 * c - d.2 * s, d.1, d.0 * s + d.2 * c);
        let r = (q.0 * q.0 * 5.0 + (q.1 + 0.10).powi(2) * 9.0).min(4.0);
        self.bg * (0.10 + 1.0 * (-r * 1.6).exp())
    }

    /// The studio floor: dark, half polished, melting into the backdrop.
    fn floor_light(&self, o: V, d: V, t: f32, depth: usize, r: &mut Rand) -> V {
        let p = o + d * t;
        let up = V(0.0, 1.0, 0.0);
        let look = Look { roughness: 0.22, ..Default::default() };
        let s = Surface { p, n: up, g: up, smooth: up, inside: false, color: self.bg * 0.55, look };
        let far = V(p.0 - self.center.0, 0.0, p.2 - self.center.2).len() / self.radius;
        let fade = ((far - 1.2) / 4.0).clamp(0.0, 1.0);
        self.shade(&s, d, depth, r).mix(self.backdrop(d), fade * fade * (3.0 - 2.0 * fade))
    }

    fn surface(&self, o: V, d: V, h: (f32, u32, f32, f32), r: &mut Rand) -> Surface {
        let t = &self.scene.tris[h.1 as usize];
        let (u, v) = (h.2, h.3);
        let w = 1.0 - u - v;
        let mut g = t.e1.cross(t.e2).unit();
        let mut n = (t.n[0] * w + t.n[1] * u + t.n[2] * v).unit();
        if n.dot(g) < 0.0 {
            n = n * -1.0;
        }
        let inside = g.dot(d) > 0.0;
        if inside {
            g = g * -1.0;
            n = n * -1.0;
        }
        // An interpolated normal may tilt away from the viewer at grazing angles.
        let tilt = n.dot(d);
        if tilt > -0.02 {
            n = (n - d * (tilt + 0.02)).unit();
        }
        if self.clay {
            let look = Look { roughness: 0.9, ..Default::default() };
            return Surface { p: o + d * h.0, n, g, smooth: n, inside, color: CLAY, look };
        }
        let mut look = self.scene.looks[t.look as usize].clone();
        let tint = V(look.tint[0] as f32, look.tint[1] as f32, look.tint[2] as f32);
        let p = o + d * h.0;
        let mut color = t.c[0] * w + t.c[1] * u + t.c[2] * v;
        if let Some(x) = &look.texture {
            let of = |v: V| [v.0, v.1, v.2].map(f64::from);
            if self.studio {
                // Choose a side by chance, weighted by how much the surface looks at it: the
                // projections blend and round shapes show no seam.
                let k = V(n.0.abs().powi(6), n.1.abs().powi(6), n.2.abs().powi(6));
                let at = r.f() * (k.0 + k.1 + k.2);
                let side = if at < k.0 { V(n.0, 0.0, 0.0) } else if at < k.0 + k.1 { V(0.0, n.1, 0.0) } else { V(0.0, 0.0, n.2) };
                let uv = x.uv(of(p), of(side));
                let q = x.material.relief().at(uv);
                // The projection is linear, so its axes are differences along x, y and z.
                let axis = |k: usize| {
                    let at = |e: [f64; 3]| x.uv(e, of(side))[k] as f32;
                    V(at([1.0, 0.0, 0.0]), at([0.0, 1.0, 0.0]), at([0.0, 0.0, 1.0])).unit()
                };
                let smooth = n;
                let mut m = (n - axis(0) * q.slope[0] - axis(1) * q.slope[1]).unit();
                let tilt = m.dot(d);
                if tilt > -0.05 {
                    m = (m - d * (tilt + 0.05)).unit();
                }
                n = m;
                if look.clear > 0.0 {
                    look.texture = None;
                    return Surface { p, n, g, smooth: smooth.mix(n, 0.35).unit(), inside, color: tint, look };
                }
                let l = linear(q.color.map(f64::from));
                color = V(l[0] as f32, l[1] as f32, l[2] as f32);
                look.roughness = q.roughness.into();
                look.metallic = q.metal.into();
                look.glow = if q.glow > 0.3 { q.glow.into() } else { 0.0 };
                look.texture = None;
                return Surface { p, n, g, smooth: smooth.mix(n, 0.35).unit(), inside, color: color.mul(tint), look };
            }
            let c = x.material.paint().at(x.uv(of(p), of(t.e1.cross(t.e2))), 1.0 / 256.0);
            let l = linear([0, 1, 2].map(|k| f64::from(c[k])));
            color = V(l[0] as f32, l[1] as f32, l[2] as f32);
            if c[3] > 0.3 {
                look.glow = look.glow.max(f64::from(c[3]));
            }
        }
        look.texture = None;
        Surface {
            p,
            n,
            g,
            smooth: n,
            inside,
            color: color.mul(tint),
            look,
        }
    }

    /// Direction of the main light, how much of it arrives and its color.
    fn sun_light(&self, p: V, g: V, r: &mut Rand) -> (V, f32, V) {
        let Some(e) = &self.env else {
            let (t, s) = frame(self.sun);
            let (q, a) = (r.f().sqrt() * if self.studio { 0.20 } else { 0.045 }, r.f() * std::f32::consts::TAU);
            let l = (self.sun + t * (q * a.cos()) + s * (q * a.sin())).unit();
            let (l, lit) = self.arrives(p, g, l);
            return (l, lit, if self.studio { KEY } else { SUN });
        };
        let Some((l, c)) = e.map.aim(r) else {
            return (g, 0.0, V::default());
        };
        let (l, lit) = self.arrives(p, g, e.to_model(l));
        (l, lit, c * e.k)
    }

    /// Height of the main light above a floor.
    fn sun_up(&self, l: V) -> f32 {
        if self.env.is_some() { l.1.max(0.0) } else { self.sun.1 }
    }

    fn arrives(&self, p: V, g: V, l: V) -> (V, f32) {
        if self.studio && self.clear {
            // Clear bodies dim the light instead of stopping it.
            let (mut from, mut left) = (p + g * self.eps, if l.dot(g) > 0.0 { 1.0f32 } else { 0.0 });
            for _ in 0..12 {
                if left == 0.0 {
                    break;
                }
                let Some(h) = self.scene.hit(from, l, 1e30, false) else {
                    return (l, left);
                };
                let k = self.scene.looks[self.scene.tris[h.1 as usize].look as usize].clear as f32;
                left *= if k > 0.0 { 0.80 + 0.18 * k } else { 0.0 };
                from = from + l * (h.0 + self.eps);
            }
            return (l, 0.0);
        }
        if l.dot(g) <= 0.0 || self.scene.hit(p + g * self.eps, l, 1e30, true).is_some() {
            return (l, 0.0);
        }
        (l, 1.0)
    }

    /// Light arriving from a direction, without following it further than `depth`.
    fn radiance(&self, o: V, d: V, depth: usize, r: &mut Rand) -> V {
        if let Some(h) = self.scene.hit(o, d, 1e30, false) {
            let s = self.surface(o, d, h, r);
            return self.shade(&s, d, depth, r);
        }
        if let Some(y) = self.floor {
            if d.1 < -1e-4 {
                let t = (y - o.1) / d.1;
                if t > 0.0 && self.studio {
                    return if depth > 0 { self.floor_light(o, d, t, 0, r) } else { self.bg * 0.3 };
                }
                if t > 0.0 && depth > 0 {
                    // Bounce off the floor, fading with distance like the backdrop.
                    let p = o + d * t;
                    let (l, lit, c) = self.sun_light(p, V(0.0, 1.0, 0.0), r);
                    let e = c * (lit * self.sun_up(l) / std::f32::consts::PI) + self.floor_sky * 0.8;
                    return self.bg.mul(e) * 0.55;
                }
            }
        }
        self.around(d)
    }

    /// Light through a clear body: reflection and refraction by Fresnel, color by the way inside.
    fn through(&self, s: &Surface, d: V, depth: usize, r: &mut Rand) -> V {
        let n = s.n;
        let cos = (0.0 - n.dot(d)).clamp(0.0, 1.0);
        let eta = if s.inside { 1.33 } else { 1.0 / 1.33 };
        let k = 1.0 - eta * eta * (1.0 - cos * cos);
        let facing = if s.inside { k.max(0.0).sqrt() } else { cos };
        let fres = if k <= 0.0 { 1.0 } else { 0.02 + 0.98 * (1.0 - facing).powi(5) };
        let mut out = V::default();
        if !s.inside {
            let (l, lit, sun) = self.sun_light(s.p, s.g, r);
            let half = (l - d).unit();
            let a2 = (s.look.roughness as f32).max(0.12).powi(4);
            let nh = n.dot(half).max(0.0);
            let q = nh * nh * (a2 - 1.0) + 1.0;
            let f = 0.02 + 0.98 * (1.0 - l.dot(half).max(0.0)).powi(5);
            out = sun * (lit * f * n.dot(l).max(0.0) * (a2 / (4.0 * q * q * 0.3)).min(40.0) / std::f32::consts::PI);
        }
        // Each crossing may end the path, so bubbles and drops cannot trap it.
        const GO: f32 = 0.95;
        if depth == 0 || r.f() > GO {
            return out;
        }
        let pick = if fres >= 1.0 { 1.0 } else { fres.clamp(0.15, 0.85) };
        if r.f() < pick {
            let mut m = (d + n * (2.0 * cos)).unit();
            let below = m.dot(s.g);
            if below < 0.0 {
                m = (m - s.g * (2.0 * below)).unit();
            }
            return out + self.radiance(s.p + s.g * self.eps, m, depth - usize::from(!s.inside), r) * (fres / pick / GO);
        }
        let m = (d * eta + n * (eta * cos - k.max(0.0).sqrt())).unit();
        let from = s.p - s.g * self.eps;
        let mut light = self.radiance(from, m, depth, r) * ((1.0 - fres) / (1.0 - pick) / GO);
        if !s.inside {
            let way = self.scene.hit(from, m, 1e30, false).map_or(0.0, |h| h.0) * 20.0 * (1.0 - s.look.clear as f32);
            light = light.mul(V(s.color.0.max(1e-3).powf(way), s.color.1.max(1e-3).powf(way), s.color.2.max(1e-3).powf(way)));
        }
        out + light
    }

    fn shade(&self, s: &Surface, d: V, depth: usize, r: &mut Rand) -> V {
        if self.studio && s.look.clear > 0.0 {
            return self.through(s, d, depth, r);
        }
        if s.look.glow > 0.0 {
            return s.color * (1.0 + if self.studio { 5.0 } else { 1.4 } * s.look.glow as f32);
        }
        let metal = s.look.metallic as f32;
        let rough = (s.look.roughness as f32).clamp(0.08, 1.0);
        let view = d * -1.0;
        let f0 = V(0.04, 0.04, 0.04).mix(s.color, metal);
        let nv = s.n.dot(view).max(0.0);
        let fres = f0 + (V(1.0, 1.0, 1.0) - f0) * ((1.0 - nv).powi(5) * (1.0 - rough * 0.7));
        let diffuse = s.color * (1.0 - metal);
        let mut out = V::default();
        let (l, lit, sun) = self.sun_light(s.p, s.g, r);
        let nl = s.n.dot(l).max(0.0);
        if lit > 0.0 && nl > 0.0 {
            // GGX highlight; the clamp keeps mirror-like edges from sparkling.
            let half = (l + view).unit();
            let a2 = rough.powi(4).max(0.002);
            let nh = s.n.dot(half).max(0.0);
            let k = nh * nh * (a2 - 1.0) + 1.0;
            let spec = (a2 / (4.0 * k * k * (0.25 + nl.max(nv)))).min(4.0) / std::f32::consts::PI;
            out = out + sun.mul(diffuse * (1.0 / std::f32::consts::PI) + fres * spec) * nl;
        }
        if depth == 0 {
            // Last bounce: assume an open sky, dimmed.
            let open = if self.env.is_some() { self.floor_sky * 0.5 } else if self.studio { V(0.16, 0.17, 0.20) } else { V(0.42, 0.46, 0.52) };
            return out + (diffuse + fres * 0.6).mul(open);
        }
        let pick = fres.top() / (fres.top() + diffuse.top() + 1e-6);
        let pick = if pick < 0.02 { 0.0 } else { pick.clamp(0.12, 1.0) };
        let from = s.p + s.g * self.eps;
        if r.f() < pick {
            let mirror = d - s.n * (2.0 * d.dot(s.n));
            // GGX-shaped lobe around the mirror direction.
            let (a, b) = (r.f(), r.f() * std::f32::consts::TAU);
            let spread = (rough * rough * (a / (1.0 - a).max(1e-3)).sqrt()).min(3.0);
            let (t, q) = frame(mirror.unit());
            let mut dir = (mirror.unit() + t * (spread * b.cos()) + q * (spread * b.sin())).unit();
            let below = dir.dot(s.g);
            if below < 0.0 {
                dir = (dir - s.g * (2.0 * below)).unit();
            }
            out + fres.mul(self.radiance(from, dir, depth - 1, r)) * (1.0 / pick)
        } else {
            let mut dir = cosine(s.n, r.f(), r.f());
            let below = dir.dot(s.g);
            if below < 0.0 {
                dir = (dir - s.g * (2.0 * below)).unit();
            }
            out + diffuse.mul(self.radiance(from, dir, depth - 1, r)) * (1.0 / (1.0 - pick))
        }
    }
}

/// What a pixel sees first; guides the filter.
#[derive(Clone, Copy, Default)]
struct Guide {
    light: V,
    albedo: V,
    normal: V,
    depth: f32,
    /// 1 where the model covers the pixel.
    cover: f32,
    /// Mean of squared luminance, for variance.
    second: f32,
    glow: V,
    /// Mean color; differs from light x albedo where a pixel mixes surfaces.
    color: V,
}

pub fn photo(scene: &mut Scene, o: &PhotoOptions) -> Result<Image, String> {
    if scene.is_empty() {
        return Err("nothing to render".into());
    }
    let (w, h) = o.size;
    if !(16..=4096).contains(&w) || !(16..=4096).contains(&h) || !(1..=4096).contains(&o.samples) {
        return Err("photo: size 16 to 4096 and samples 1 to 4096".into());
    }
    scene.index();
    let scene = &*scene;
    let (lo, hi) = scene.bounds();
    let mid = (lo + hi) * 0.5;
    let (mut center, radius) = match o.frame {
        Some((c, r)) => (V::of(c), r as f32),
        None => (mid, scene.tris.iter().flat_map(|t| [t.p, t.p + t.e1, t.p + t.e2]).map(|p| (p - mid).len()).fold(1e-6, f32::max)),
    };
    // Spinning the camera and the light together equals spinning the model.
    let yaw = ((o.yaw - o.spin) as f32).to_radians();
    let pitch = (o.pitch as f32).to_radians();
    let turn = |v: V| V(v.0 * yaw.cos() + v.2 * yaw.sin(), v.1, -v.0 * yaw.sin() + v.2 * yaw.cos());
    let back = turn(V(0.0, -pitch.sin(), pitch.cos()));
    let right = turn(V(1.0, 0.0, 0.0));
    let up = back.cross(right);
    let half = (o.fov as f32 / 2.0).to_radians().tan();
    let aspect = w as f32 / h as f32;
    let mut away = radius / (half * aspect.min(1.0)).atan().sin();
    if o.frame.is_none() {
        // Smallest distance and shift that keep every vertex inside the frustum, with a margin.
        let turns = if o.all_around { 24 } else { 1 };
        let (tx, ty) = (half * aspect * 0.92, half * 0.92);
        let mut far = [f32::MIN; 4];
        for t in &scene.tris {
            for p in [t.p, t.p + t.e1, t.p + t.e2] {
                let q = p - mid;
                for k in 0..turns {
                    let (s, c) = (k as f32 * std::f32::consts::TAU / turns as f32).sin_cos();
                    let q = V(q.0 * c + q.2 * s, q.1, q.2 * c - q.0 * s);
                    let (x, y, z) = (q.dot(right), q.dot(up), q.dot(back));
                    for (f, v) in far.iter_mut().zip([x + z * tx, z * tx - x, y + z * ty, z * ty - y]) {
                        *f = f.max(v);
                    }
                }
            }
        }
        away = ((far[0] + far[1]) / (2.0 * tx)).max((far[2] + far[3]) / (2.0 * ty));
        center = mid + right * ((far[0] - far[1]) / 2.0) + up * ((far[2] - far[3]) / 2.0);
    }
    let eye = center + back * (away / o.zoom as f32);
    let floor = (o.floor && !o.hdri.as_ref().is_some_and(|h| h.shown)).then_some(lo.1);
    let bg = linear(o.background);
    let bg = V(bg[0] as f32, bg[1] as f32, bg[2] as f32);
    let sun = turn(V::of(o.sun).unit());
    let env = o.hdri.as_ref().map(|h| {
        // The light stays with the room while the model spins in it.
        let a = ((o.spin + h.turn) as f32).to_radians();
        let day = V::of(PhotoOptions::default().sun).unit().1;
        Env { k: h.map.fit(SUN * (day / std::f32::consts::PI) + FLOOR_SKY) * h.power as f32, map: h.map.as_ref(), turn: (a.cos(), a.sin()), shown: h.shown }
    });
    let floor_sky = env.as_ref().map_or(FLOOR_SKY, |e| e.map.floor.0 * e.k);
    let tracer = Tracer {
        scene,
        sun,
        floor,
        eps: (hi - lo).len() * 2e-5,
        bg,
        studio: o.light == Light::Studio,
        clear: !o.clay && scene.looks.iter().any(|l| l.clear > 0.0),
        turn: (yaw.cos(), yaw.sin()),
        center,
        radius,
        clay: o.clay,
        env,
        floor_sky,
    };
    let studio = tracer.studio;
    let bounces = if studio { 3 } else { 2 };
    let (focus, lens) = (away / o.zoom as f32, o.lens as f32 * radius);
    let open = match &tracer.env {
        Some(e) => floor_sky + e.map.floor.1 * e.k,
        None => SUN * (tracer.sun.1 / std::f32::consts::PI) + FLOOR_SKY,
    };
    // The environment turns with the camera so reflections match the light.
    let mut px = vec![Guide::default(); w * h];
    let grid = (o.samples as f32).sqrt().ceil() as usize;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let rows = std::sync::Mutex::new(px.chunks_mut(w).enumerate().map(Some).collect::<Vec<_>>());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if k >= h {
                    break;
                }
                let Some((y, row)) = rows.lock().unwrap_or_else(|e| e.into_inner())[k].take() else {
                    break;
                };
                for (x, out) in row.iter_mut().enumerate() {
                    let mut g = Guide::default();
                    for s in 0..o.samples {
                        let r = &mut Rand::new(x, y, s);
                        // Stratified pixel position.
                        let jx = ((s % grid) as f32 + r.f()) / grid as f32;
                        let jy = ((s / grid % grid) as f32 + r.f()) / grid as f32;
                        let sx = ((x as f32 + jx) / w as f32 * 2.0 - 1.0) * half * aspect;
                        let sy = (1.0 - (y as f32 + jy) / h as f32 * 2.0) * half;
                        let d = (right * sx + up * sy - back).unit();
                        let (light, albedo, normal, depth, cover);
                        let (eye, d) = if lens > 0.0 {
                            let (q, a) = (r.f().sqrt() * lens, r.f() * std::f32::consts::TAU);
                            let from = eye + right * (q * a.cos()) + up * (q * a.sin());
                            (from, (eye + d * (focus / -d.dot(back)) - from).unit())
                        } else {
                            (eye, d)
                        };
                        if let Some(hit) = scene.hit(eye, d, 1e30, false) {
                            let s = tracer.surface(eye, d, hit, r);
                            albedo = if studio && s.look.clear > 0.0 { V(1.0, 1.0, 1.0) } else { s.color.max(V(0.02, 0.02, 0.02)) };
                            (normal, depth, cover) = (s.smooth, hit.0, 1.0);
                            let c = tracer.shade(&s, d, bounces, r);
                            let clamp = if studio { 6.0 } else { 12.0 };
                            let c = c * (clamp / c.top().max(clamp));
                            if s.look.glow > 0.0 {
                                g.glow = g.glow + c;
                            }
                            light = V(c.0 / albedo.0, c.1 / albedo.1, c.2 / albedo.2);
                        } else {
                            let t = floor.map_or(-1.0, |y| (y - eye.1) / d.1);
                            if tracer.shown().is_some() {
                                // The picture is its own color, so the filter does not smear it.
                                albedo = tracer.backdrop(d);
                                cover = 1.0;
                                light = V(1.0, 1.0, 1.0);
                                (normal, depth) = (V::default(), 1e6);
                            } else if studio {
                                albedo = bg;
                                cover = 0.0;
                                let c = if t > 0.0 { tracer.floor_light(eye, d, t, 2, r) } else { tracer.backdrop(d) };
                                let c = c * (6.0 / c.top().max(6.0));
                                light = V(c.0 / albedo.0.max(1e-3), c.1 / albedo.1.max(1e-3), c.2 / albedo.2.max(1e-3));
                                (normal, depth) = if t > 0.0 { (V(0.0, 1.0, 0.0), t) } else { (V::default(), 1e6) };
                            } else if t > 0.0 {
                                (albedo, cover) = (bg, 0.0);
                                // Shadow catcher: how much light the model blocks here.
                                let p = eye + d * t;
                                let up = V(0.0, 1.0, 0.0);
                                let (l, lit, sun) = tracer.sun_light(p, up, r);
                                let dir = cosine(up, r.f(), r.f());
                                let direct = if tracer.env.is_some() {
                                    // What is missing in the shadow, so an open floor has no grain.
                                    open - floor_sky - sun * ((1.0 - lit) * tracer.sun_up(l) / std::f32::consts::PI)
                                } else {
                                    sun * (lit * tracer.sun.1 / std::f32::consts::PI)
                                };
                                let e = direct
                                    + match scene.hit(p + up * tracer.eps, dir, 1e30, false) {
                                        None => floor_sky,
                                        Some(h) => tracer.surface(p, dir, h, r).color.mul(floor_sky) * 0.35,
                                    };
                                light = V(e.0 / open.0, e.1 / open.1, e.2 / open.2);
                                (normal, depth) = (up, t);
                            } else {
                                (albedo, cover) = (bg, 0.0);
                                light = V(1.0, 1.0, 1.0);
                                (normal, depth) = (V::default(), 1e6);
                            }
                        }
                        let l = light.dot(V(0.3, 0.6, 0.1));
                        g.light = g.light + light;
                        g.color = g.color + light.mul(albedo);
                        g.albedo = g.albedo + albedo;
                        g.normal = g.normal + normal;
                        g.depth += depth;
                        g.cover += cover;
                        g.second += l * l;
                    }
                    let k = 1.0 / o.samples as f32;
                    if studio {
                        // Relief changes color and light inside one pixel: divide the means, so
                        // that light x albedo is the color and the filter may smooth all of it.
                        let a = g.albedo * k;
                        g.light = V(g.color.0 / a.0.max(1e-3), g.color.1 / a.1.max(1e-3), g.color.2 / a.2.max(1e-3));
                    }
                    *out = Guide {
                        light: g.light * k,
                        albedo: g.albedo * k,
                        normal: g.normal * k,
                        depth: g.depth * k,
                        cover: g.cover * k,
                        second: g.second * k,
                        glow: g.glow * k,
                        color: g.color * k,
                    };
                }
            });
        }
    });
    drop(rows);
    let light = filter(&px, w, h, o.samples, radius);
    let mut img = Image::new(w, h, [0.0; 3]);
    let mut halo = Image::new(w, h, [0.0; 3]);
    let expose = o.exposure as f32;
    for i in 0..w * h {
        let g = &px[i];
        // Where surfaces of different color share a pixel, light x albedo is not its color:
        // take the unfiltered mean there.
        let split = (g.light.mul(g.albedo) - g.color).top().max((g.color - g.light.mul(g.albedo)).top());
        let edge = (split / g.color.top().max(1e-4) * 40.0 - 0.4).clamp(0.0, 1.0);
        let c = light[i].mul(g.albedo).mix(g.color, edge).max(V::default());
        let c = if o.clay { gray(c) } else { c };
        // The backdrop keeps its exact color; only the model is tone mapped.
        if studio {
            let m = film(c * expose);
            img.px[i] = [m.0 as f64, m.1 as f64, m.2 as f64];
            halo.px[i] = [g.glow.0 as f64, g.glow.1 as f64, g.glow.2 as f64].map(|x| x * 0.35);
            continue;
        }
        let t = tone(c * (expose * 0.92));
        let m = t.mix(V(c.0.min(1.0), c.1.min(1.0), c.2.min(1.0)), 1.0 - g.cover);
        img.px[i] = [m.0 as f64, m.1 as f64, m.2 as f64];
        halo.px[i] = [g.glow.0 as f64, g.glow.1 as f64, g.glow.2 as f64];
    }
    if halo.px.iter().any(|p| *p != [0.0; 3]) {
        let s = w.max(h) as f64;
        for (sigma, k) in [(0.006, 0.16), (0.022, 0.11)] {
            let b = halo.blur(s * sigma);
            for (p, q) in img.px.iter_mut().zip(&b.px) {
                (0..3).for_each(|c| p[c] = 1.0 - (1.0 - p[c].min(1.0)) * (-q[c] * k).exp());
            }
        }
    }
    for p in &mut img.px {
        *p = p.map(|x| {
            let x = x.clamp(0.0, 1.0);
            if x > 0.0031308 { 1.055 * x.powf(1.0 / 2.4) - 0.055 } else { x * 12.92 }
        });
    }
    Ok(img)
}

/// Film response of the studio: deep shadows, long highlights (Narkowicz fit of ACES).
fn film(c: V) -> V {
    let f = |x: f32| (x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0);
    let c = c * 0.8;
    // Part of the brightest channel's response keeps saturated colors from shifting.
    let own = V(f(c.0), f(c.1), f(c.2));
    let m = c.top().max(1e-6);
    own.mix(c * (f(m) / m), 0.35)
}

/// Filmic curve that keeps hue: applied to the brightest channel, then desaturates highlights.
fn tone(c: V) -> V {
    let m = c.top();
    if m <= 1e-6 {
        return c;
    }
    let t = if m < 0.6 { m } else { 0.6 + 0.4 * (1.0 - (-(m - 0.6) / 0.4).exp()) };
    let k = c * (t / m);
    let white = ((m - 1.2) / 6.0).clamp(0.0, 0.7);
    k.mix(V(t, t, t), white)
}

/// Edge-aware a-trous filter on illumination, guided by normals, depth and variance.
fn filter(px: &[Guide], w: usize, h: usize, samples: usize, radius: f32) -> Vec<V> {
    let lum = |v: V| v.dot(V(0.3, 0.6, 0.1));
    let mut cur: Vec<V> = px.iter().map(|g| g.light).collect();
    // Standard error of each pixel, slightly blurred because it is noisy itself.
    let raw: Vec<f32> = px
        .iter()
        .map(|g| ((g.second - lum(g.light).powi(2)).max(0.0) / samples as f32).sqrt())
        .collect();
    let mut dev: Vec<f32> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let (mut s, mut n) = (0.0, 0.0);
            for yy in y.saturating_sub(1)..(y + 2).min(h) {
                for xx in x.saturating_sub(1)..(x + 2).min(w) {
                    s += raw[yy * w + xx];
                    n += 1.0;
                }
            }
            s / n
        })
        .collect();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    for step in [1usize, 2, 4, 8] {
        let mut out = vec![(V::default(), 0.0f32); w * h];
        let rows = h.div_ceil(threads).max(1);
        std::thread::scope(|sc| {
            for (b, part) in out.chunks_mut(rows * w).enumerate() {
                let (cur, dev) = (&cur, &dev);
                sc.spawn(move || {
                    for (j, o) in part.iter_mut().enumerate() {
                        let i = b * rows * w + j;
                        let (x, y) = ((i % w) as i64, (i / w) as i64);
                        let g = &px[i];
                        let l = lum(cur[i]);
                        let (mut sum, mut tot, mut err) = (V::default(), 0.0, 0.0);
                        for dy in -2i64..=2 {
                            for dx in -2i64..=2 {
                                let (xx, yy) = (x + dx * step as i64, y + dy * step as i64);
                                if xx < 0 || yy < 0 || xx >= w as i64 || yy >= h as i64 {
                                    continue;
                                }
                                let k = yy as usize * w + xx as usize;
                                let q = &px[k];
                                let kernel = [0.375, 0.25, 0.0625][dx.unsigned_abs() as usize] * [0.375, 0.25, 0.0625][dy.unsigned_abs() as usize];
                                let e = (l - lum(cur[k])).abs() / (3.0 * dev[i] + if g.cover < 0.01 { 0.06 } else { 1e-4 })
                                    + (g.depth - q.depth).abs() / (radius * 0.04 * step as f32)
                                    + (g.cover - q.cover).abs() * 12.0;
                                let n = g.normal.dot(q.normal) / (g.normal.len() * q.normal.len()).max(1e-6);
                                let n = if g.normal.len() < 1e-3 { 1.0 } else { n.max(0.0).powi(48) };
                                let wt = kernel * (-e).exp() * n + if k == i { 1e-6 } else { 0.0 };
                                sum = sum + cur[k] * wt;
                                err += dev[k] * dev[k] * wt * wt;
                                tot += wt;
                            }
                        }
                        *o = (sum * (1.0 / tot), err.sqrt() / tot);
                    }
                });
            }
        });
        for (i, (c, d)) in out.into_iter().enumerate() {
            cur[i] = c;
            dev[i] = d;
        }
    }
    cur
}

/// Looping animation. All frames must have the same size.
pub fn gif(frames: &[Image], seconds: f64) -> Result<Vec<u8>, String> {
    let first = frames.first().ok_or("gif: no frames")?;
    if frames.iter().any(|f| (f.w, f.h) != (first.w, first.h)) || first.w > 65535 || first.h > 65535 {
        return Err("gif: frames must have the same size".into());
    }
    let delay = ((seconds * 100.0 / frames.len() as f64).round() as u16).max(2);
    let encoded: Vec<gif::Frame> = std::thread::scope(|s| {
        let jobs: Vec<_> = frames
            .iter()
            .map(|f| s.spawn(move || gif::Frame::from_rgb_speed(f.w as u16, f.h as u16, &f.to_rgb8(), 8)))
            .collect();
        jobs.into_iter().filter_map(|j| j.join().ok()).collect()
    });
    let mut out = Vec::new();
    {
        let fail = |e: gif::EncodingError| e.to_string();
        let mut enc = gif::Encoder::new(&mut out, first.w as u16, first.h as u16, &[]).map_err(fail)?;
        enc.set_repeat(gif::Repeat::Infinite).map_err(fail)?;
        for mut f in encoded {
            f.delay = delay;
            enc.write_frame(&f).map_err(fail)?;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use geomeshy_mesh::prims;

    fn scene() -> Scene {
        let m = Mesh::join([
            &prims::box_(1.0, 1.0, 1.0, [0.8, 0.2, 0.2]).move_by(0.0, 0.5, 0.0).named("box"),
            &prims::sphere(0.4, 24, 16, [0.9, 0.7, 0.2]).move_by(0.0, 1.4, 0.0).named("ball").metallic().shade_smooth(),
        ]);
        let mut s = Scene::new();
        s.add_mesh(&m, |_| None);
        s
    }

    #[test]
    fn deterministic_and_lit() {
        let o = PhotoOptions { size: (96, 80), samples: 8, ..Default::default() };
        let a = photo(&mut scene(), &o).unwrap();
        assert_eq!(a, photo(&mut scene(), &o).unwrap());
        // The corner is untouched backdrop; the middle is the red box.
        let c = a.get(2, 2);
        assert!((0..3).all(|k| (c[k] - o.background[k]).abs() < 0.02), "{c:?}");
        let p = a.get(48, 50);
        assert!(p[0] > p[1] * 1.5, "{p:?}");
        // The floor is darker somewhere next to the model.
        let dark = a.px.iter().filter(|p| p[0] < o.background[0] * 0.85 && (p[0] - p[2]).abs() < 0.12).count();
        assert!(dark > 30, "{dark}");
    }

    /// A red block under a sheet: how much red the middle of the picture shows.
    fn under(sheet: Look) -> f64 {
        let red = Look { tint: [0.7, 0.05, 0.05], ..Default::default() };
        let block = prims::box_(2.0, 0.2, 2.0, [1.0; 3]).move_by(0.0, 0.1, 0.0).named("block");
        let slab = prims::box_(1.8, 0.1, 1.8, [1.0; 3]).move_by(0.0, 0.6, 0.0).named("slab");
        let mut s = Scene::new();
        s.add_mesh(&block, |_| Some(red.clone()));
        s.add_mesh(&slab, |_| Some(sheet.clone()));
        let o = PhotoOptions { size: (64, 48), samples: 32, pitch: -60.0, light: Light::Studio, ..Default::default() };
        let a = photo(&mut s, &o).unwrap();
        assert_eq!(a, photo(&mut s, &o).unwrap());
        let p = a.get(32, 24);
        p[0] - p[2]
    }

    #[test]
    fn clay_is_gray_and_only_knows_the_shape() {
        let at = |light, color: Rgb, look: Look| {
            let m = Mesh::join([
                &prims::box_(1.0, 1.0, 1.0, color).move_by(0.0, 0.5, 0.0).named("box"),
                &prims::sphere(0.4, 24, 16, color).move_by(0.0, 1.4, 0.0).named("ball").shade_smooth(),
            ]);
            let mut s = Scene::new();
            s.add_mesh(&m, |_| Some(look.clone()));
            photo(&mut s, &PhotoOptions { size: (72, 60), samples: 8, clay: true, light, ..Default::default() }).unwrap()
        };
        for light in [Light::Day, Light::Studio] {
            let a = at(light, [0.8, 0.2, 0.2], Look::default());
            assert!(a.px.iter().all(|p| p[0] == p[1] && p[1] == p[2]));
            // Glass, glow and metal change nothing.
            for look in [Look { clear: 0.9, ..Default::default() }, Look { glow: 2.0, metallic: 1.0, roughness: 0.1, ..Default::default() }] {
                assert_eq!(a, at(light, [0.1, 0.9, 0.3], look));
            }
        }
    }

    #[test]
    fn a_photographed_sun_lights_its_side_and_turns_with_the_room() {
        let map = |sun| std::sync::Arc::new(Hdri::decode(&hdri::tests::map(60, sun, true)).unwrap());
        let shot = |map: &std::sync::Arc<Hdri>, turn, spin, shown| {
            let o = PhotoOptions { size: (96, 80), samples: 16, yaw: 0.0, pitch: -10.0, spin, hdri: Some(Surrounding { map: map.clone(), turn, power: 1.0, shown }), ..Default::default() };
            photo(&mut scene(), &o).unwrap()
        };
        let side = |im: &Image| {
            let sum = |xs: std::ops::Range<usize>| xs.flat_map(|x| (20..32).map(move |y| (x, y))).map(|(x, y)| im.get(x, y)[1]).sum::<f64>();
            sum(40..47) - sum(49..56)
        };
        // Column 32 of 128 is -X, the left of a front view.
        let left = map(Some((32, 20)));
        let a = shot(&left, 0.0, 0.0, false);
        assert_eq!(a, shot(&left, 0.0, 0.0, false));
        assert!(side(&a) > 1.0, "{}", side(&a));
        assert!(side(&shot(&left, 180.0, 0.0, false)) < -1.0);
        // The box looks the same after a half turn and the light has not moved.
        assert!(side(&shot(&left, 0.0, 180.0, false)) > 1.0);
        // An open floor and backdrop keep their color.
        let c = a.get(2, 77);
        assert!((0..3).all(|k| (c[k] - 0.84).abs() < 0.06), "{c:?}");
        // Shown, the surrounding fills the picture.
        let b = shot(&map(None), 0.0, 0.0, true);
        assert!((b.get(1, 1)[0] - b.get(94, 78)[0]).abs() < 0.02 && (b.get(1, 1)[0] - b.get(1, 1)[2]).abs() < 0.02);
    }

    #[test]
    fn studio_sees_through_clear_bodies() {
        let water = Look { tint: [0.9, 0.95, 1.0], roughness: 0.05, clear: 0.98, ..Default::default() };
        let (clear, solid) = (under(water.clone()), under(Look { clear: 0.0, ..water }));
        assert!(clear > solid + 0.15, "{clear} {solid}");
    }

    #[test]
    fn bvh_matches_brute_force() {
        let mut s = scene();
        s.index();
        for i in 0..200 {
            let a = i as f32 * 0.7;
            let o = V(a.cos() * 3.0, 1.0 + (i as f32 * 0.37).sin(), a.sin() * 3.0);
            let d = (V(0.0, 0.9, 0.0) - o + V((i as f32).sin() * 0.6, 0.0, 0.0)).unit();
            let single = |t: &Tri| {
                let one = Scene { tris: vec![*t], looks: vec![], nodes: vec![Node { lo: V(-9., -9., -9.), hi: V(9., 9., 9.), at: 0, count: 1 }] };
                one.hit(o, d, 1e30, false).map(|h| h.0)
            };
            let want = s.tris.iter().filter_map(single).fold(f32::INFINITY, f32::min);
            let got = s.hit(o, d, 1e30, false).map_or(f32::INFINITY, |h| h.0);
            assert!(want == got || (want - got).abs() < 1e-5, "{want} {got}");
        }
    }

    #[test]
    fn rays_name_the_triangle_they_met() {
        let m = geomeshy_mesh::prims::icosphere(1.0, 3, [0.5; 3]);
        // One without area first: the others keep their numbers.
        let tris: Vec<[Vec3; 3]> = std::iter::once([Vec3::ZERO; 3]).chain((0..m.f.len()).map(|f| m.tri(f))).collect();
        let r = Rays::new(tris.iter().copied());
        for i in 0..200 {
            let from = Vec3::new((i as f64 * 0.83).sin() * 0.5, (i as f64 * 0.42).cos() * 0.5, 0.2);
            let d = Vec3::new((i as f64 * 1.7).cos(), (i as f64 * 2.3).sin(), -0.4).normalize();
            let h = r.trace(from, d, 9.0).unwrap();
            let (t, b) = (tris[h.triangle], h.barycentric);
            assert!((t[0] * b[0] + t[1] * b[1] + t[2] * b[2] - from - d * h.distance).length() < 1e-5);
            assert!(!h.front && r.trace(from + d * 5.0, -d, 9.0).unwrap().front);
            assert!(r.blocked(from, d, 9.0) && !r.blocked(from, d, h.distance * 0.99));
        }
        assert!(Rays::new(std::iter::empty()).trace(Vec3::ZERO, Vec3::X, 1.0).is_none());
    }

    #[test]
    fn whole_model_is_framed() {
        for (yaw, pitch) in [(0.0, 0.0), (40.0, -35.0), (200.0, 20.0)] {
            let o = PhotoOptions { size: (120, 60), samples: 2, yaw, pitch, floor: false, ..Default::default() };
            let a = photo(&mut scene(), &o).unwrap();
            let hit = |x: usize, y: usize| (0..3).any(|k| (a.get(x, y)[k] - o.background[k]).abs() > 0.03);
            assert!((0..120).all(|x| !hit(x, 0) && !hit(x, 59)) && (0..60).all(|y| !hit(0, y) && !hit(119, y)));
            // The tall model fills most of the height.
            let rows = (0..60).filter(|&y| (0..120).any(|x| hit(x, y))).count();
            assert!(rows > 48, "{rows}");
        }
    }

    #[test]
    fn gif_header() {
        let f = Image::new(16, 16, [0.5; 3]);
        assert!(gif(&[f.clone(), f], 1.0).unwrap().starts_with(b"GIF89a"));
    }
}
