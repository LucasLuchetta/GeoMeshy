//! Adult human body with named shape controls, a posable skeleton and garments cut from
//! its own surface. Base mesh: MakeHuman, CC0 (see data/README.md).
//!
//! Garment cuts, sections and attachment points are given in the *rest* pose, where limbs
//! are straight; results come back on the *posed* body.
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, OnceLock};

use geomeshy_core::{Mat3, Rgb, Vec3};
use geomeshy_mesh::rig::hand::{spin_around, FINGERS};
pub use geomeshy_mesh::rig::hand::Hand;
use geomeshy_mesh::rig::{Influence, Rig, Skin};
use geomeshy_mesh::sewing::Draft;
use geomeshy_mesh::spatial::Bvh;
use geomeshy_mesh::Mesh;

mod data;
use data::base;

type Result<T> = std::result::Result<T, String>;

/// How a bone turns, in world axes, on top of what its parent does.
#[derive(Clone, Copy, Debug)]
pub enum Turn {
    /// Rotation matrix.
    Rotate(Mat3),
    /// Point the bone along this direction, by the shortest way.
    Aim(Vec3),
    /// Spin around the bone itself, degrees. The skin turns gradually along the bone and
    /// what hangs from it turns fully, as a forearm does, so the wrist keeps its volume.
    Twist(f64),
}

/// The bar a hand closes on, on the posed body, or the middle of an open palm.
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    pub at: Vec3,
    /// Along the bar, toward the thumb.
    pub up: Vec3,
    pub palm: Vec3,
}

/// Landmarks for `Options::levels`, from the floor up.
pub const LEVELS: [&str; 6] = ["knee", "crotch", "waist", "bust", "shoulders", "neck"];

#[derive(Clone, Debug)]
pub struct Options {
    /// Shape name to weight; see [`shape_names`].
    pub shapes: BTreeMap<String, f64>,
    /// Expression name to amount, 0 to 1; see [`expression_names`]. A name without its Left or
    /// Right moves both sides.
    pub face: BTreeMap<String, f64>,
    /// Final height in meters, before posing.
    pub height: Option<f64>,
    /// Length of the legs, 1 is natural.
    pub legs: f64,
    /// Size of the head, 1 is natural.
    pub head: f64,
    /// Passes of smoothing that remove small anatomy; hands, feet and head keep their detail.
    pub smooth: usize,
    /// Heights in meters of the landmarks in [`LEVELS`], as measured on a drawing. The body
    /// stretches between them; feet, hands and head keep their size.
    pub levels: BTreeMap<String, f64>,
    /// Silhouette of the trunk as measured on a drawing: height, width and depth in meters,
    /// 0 to keep one, then how far the center moves out (legs only) and forward. Applied after
    /// `height`; arms and legs follow.
    pub trunk: Vec<[f64; 5]>,
    /// The same for one leg. Moving the center makes the line of the leg: thigh forward and
    /// calf back give the S of a leg seen from the side.
    pub leg: Vec<[f64; 5]>,
    /// Applied in order; several turns of one bone add up.
    pub pose: Vec<(String, Turn)>,
    /// Left and right hand; the forearm twists by itself to follow.
    pub hands: [Option<Hand>; 2],
}

impl Default for Options {
    fn default() -> Self {
        Options { shapes: BTreeMap::new(), face: BTreeMap::new(), height: None, legs: 1.0, head: 1.0, smooth: 0, levels: BTreeMap::new(), trunk: Vec::new(), leg: Vec::new(), pose: Vec::new(), hands: [None; 2] }
    }
}

/// A posed body. Copies share the same data, so scripts can pass it around freely.
#[derive(Clone)]
pub struct Human(Arc<Body>);

impl std::ops::Deref for Human {
    type Target = Body;
    fn deref(&self) -> &Body {
        &self.0
    }
}

pub struct Body {
    rest: Vec<Vec3>,
    posed: Vec<Vec3>,
    normals: Vec<Vec3>,
    /// Origin and tip of every bone.
    rest_bones: Vec<(Vec3, Vec3)>,
    bones: Vec<(Vec3, Vec3)>,
    rotations: Vec<Mat3>,
    grips: [Option<Grip>; 2],
    index: OnceLock<Bvh>,
    posed_index: OnceLock<Bvh>,
}

/// An eyeball on the posed body, to draw the iris on.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub center: Vec3,
    pub radius: f64,
    /// Where it looks, with the expression's turn of the eye.
    pub gaze: Vec3,
}

/// A place on the skin: posed position and outward normal.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub point: Vec3,
    pub normal: Vec3,
}

pub struct Shell {
    /// Meters of cloth, measured inward from the outside; 0 gives an open sheet.
    pub thickness: f64,
    /// Smoothing passes that hide the anatomy under the cloth.
    pub smooth: usize,
    pub color: Rgb,
}

pub fn shape_names() -> Vec<&'static str> {
    let mut n: Vec<_> = base().shapes.keys().filter(|k| !k.starts_with(FACE)).map(|k| &k[..k.len() - 1]).collect();
    n.dedup();
    n
}

/// Prefix of expressions in the data file.
const FACE: &str = "face:";

/// Names used by face capture, such as eyeBlinkLeft and mouthSmileRight.
pub fn expression_names() -> Vec<&'static str> {
    base().shapes.keys().filter_map(|k| k.strip_prefix(FACE)).collect()
}

pub fn bone_names() -> Vec<&'static str> {
    base().bones.iter().map(|b| b.name.as_str()).collect()
}

fn bone(name: &str) -> Result<usize> {
    base()
        .bones
        .iter()
        .position(|b| b.name == name)
        .ok_or_else(|| format!("human: unknown bone '{name}'; use one of {}", bone_names().join(", ")))
}

fn finite(p: Vec3) -> bool {
    p.to_array().iter().all(|x| x.is_finite())
}

fn identity() -> Mat3 {
    Mat3::scale(Vec3::new(1.0, 1.0, 1.0))
}

/// Rotation around a unit axis, degrees.
fn about(n: Vec3, degrees: f64) -> Mat3 {
    let (s, c) = degrees.to_radians().sin_cos();
    let k = Mat3([[0.0, -n.z, n.y], [n.z, 0.0, -n.x], [-n.y, n.x, 0.0]]);
    let k2 = k.mul_mat(&k);
    let mut m = identity();
    for i in 0..3 {
        for j in 0..3 {
            m.0[i][j] += k.0[i][j] * s + k2.0[i][j] * (1.0 - c);
        }
    }
    m
}

/// Shortest rotation that takes unit vector `a` to unit vector `b`.
fn shortest(a: Vec3, b: Vec3) -> Mat3 {
    let (v, c) = (a.cross(b), a.dot(b));
    if c < -0.999_999 {
        let side = if a.x.abs() < 0.8 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 1.0, 0.0) };
        let n = a.cross(side).normalize().to_array();
        let mut m = [[0.0; 3]; 3];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, x) in row.iter_mut().enumerate() {
                *x = 2.0 * n[i] * n[j] - if i == j { 1.0 } else { 0.0 };
            }
        }
        return Mat3(m);
    }
    let k = Mat3([[0.0, -v.z, v.y], [v.z, 0.0, -v.x], [-v.y, v.x, 0.0]]);
    let k2 = k.mul_mat(&k);
    let mut m = identity();
    for i in 0..3 {
        for j in 0..3 {
            m.0[i][j] += k.0[i][j] + k2.0[i][j] / (1.0 + c);
        }
    }
    m
}

fn normals_of(v: &[Vec3], f: &[[u32; 3]]) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; v.len()];
    for t in f {
        let [a, b, c] = t.map(|i| v[i as usize]);
        let x = (b - a).cross(c - a);
        for &i in t {
            n[i as usize] += x;
        }
    }
    n.into_iter().map(|x| if x.length() > 1e-20 { x.normalize() } else { Vec3::new(0.0, 1.0, 0.0) }).collect()
}

/// Smooth curve through the rows that never turns back; it keeps going straight past the ends.
fn monotone(rows: &[(f64, f64)]) -> impl Fn(f64) -> f64 + '_ {
    let secant = |i: usize| (rows[i + 1].1 - rows[i].1) / (rows[i + 1].0 - rows[i].0);
    let last = rows.len() - 1;
    let slope: Vec<f64> = (0..=last)
        .map(|i| match i {
            0 => 1.0,
            _ if i == last => 1.0,
            _ => 2.0 / (1.0 / secant(i - 1) + 1.0 / secant(i)),
        })
        .collect();
    move |y| {
        if y >= rows[last].0 {
            return y + rows[last].1 - rows[last].0;
        }
        let i = rows.partition_point(|r| r.0 <= y).clamp(1, last) - 1;
        let h = rows[i + 1].0 - rows[i].0;
        let t = ((y - rows[i].0) / h).max(0.0);
        let (t2, t3) = (t * t, t * t * t);
        rows[i].1 * (2.0 * t3 - 3.0 * t2 + 1.0)
            + slope[i] * h * (t3 - 2.0 * t2 + t)
            + rows[i + 1].1 * (3.0 * t2 - 2.0 * t3)
            + slope[i + 1] * h * (t3 - t2)
    }
}

/// Change of a silhouette at each height: width and depth scale, middle depth, center moves.
struct Fit(Vec<(f64, [f64; 5])>);

impl Fit {
    fn new(
        name: &str,
        rows: &[[f64; 5]],
        p: &[Vec3],
        inside: impl Fn(usize) -> bool,
        axis: impl Fn(f64) -> Vec3,
    ) -> Result<Fit> {
        let mut out = Vec::new();
        for &[y, width, depth, side, front] in rows {
            if ![y, width, depth].iter().all(|x| x.is_finite() && *x >= 0.0) {
                return Err(format!("human: {name} rows are [height, width, depth, out, forward] in meters"));
            }
            if ![side, front].iter().all(|x| x.abs() <= 0.1) {
                return Err(format!("human: {name} can move its center up to 0.1 m"));
            }
            let (mut half, mut z) = (0.0f64, (f64::MAX, f64::MIN));
            for t in Body::skin_faces().iter().filter(|t| t.iter().all(|&i| inside(i as usize))) {
                for k in 0..3 {
                    let (a, b) = (p[t[k] as usize], p[t[(k + 1) % 3] as usize]);
                    if (a.y - y) * (b.y - y) <= 0.0 && a.y != b.y {
                        let q = a + (b - a) * ((y - a.y) / (b.y - a.y));
                        half = half.max((q.x - axis(y).x).abs());
                        z = (z.0.min(q.z), z.1.max(q.z));
                    }
                }
            }
            if half <= 0.0 {
                return Err(format!("human: {name} has no body at height {y}"));
            }
            let scale = |want: f64, now: f64| if want > 0.0 { want / now } else { 1.0 };
            let (sx, sz) = (scale(width, 2.0 * half), scale(depth, z.1 - z.0));
            if ![sx, sz].iter().all(|s| (0.4..=2.5).contains(s)) {
                return Err(format!(
                    "human: {name} at {y} is {:.3} by {:.3} m; the asked size is too far from it",
                    2.0 * half,
                    z.1 - z.0
                ));
            }
            out.push((y, [sx, sz, 0.5 * (z.0 + z.1), side, front]));
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        if out.windows(2).any(|w| w[1].0 - w[0].0 < 1e-6) {
            return Err(format!("human: {name} repeats a height"));
        }
        Ok(Fit(out))
    }

    /// Values at a height, on a cubic through the rows, so the outline has no corners.
    fn at(&self, y: f64) -> [f64; 5] {
        let r = &self.0;
        let i = r.partition_point(|x| x.0 <= y);
        if i == 0 || i == r.len() {
            return r[i.saturating_sub(1)].1;
        }
        let row = |k: isize| r[(i as isize + k).clamp(0, r.len() as isize - 1) as usize];
        let (a, b, c, d) = (row(-2), row(-1), row(0), row(1));
        let h = c.0 - b.0;
        let t = (y - b.0) / h;
        let (t2, t3) = (t * t, t * t * t);
        std::array::from_fn(|k| {
            let slope = |lo: &(f64, [f64; 5]), hi: &(f64, [f64; 5])| {
                if hi.0 > lo.0 { (hi.1[k] - lo.1[k]) / (hi.0 - lo.0) * h } else { 0.0 }
            };
            b.1[k] * (2.0 * t3 - 3.0 * t2 + 1.0) + slope(&a, &c) * (t3 - 2.0 * t2 + t)
                + c.1[k] * (3.0 * t2 - 2.0 * t3) + slope(&b, &d) * (t3 - t2)
        })
    }

    /// Move of the center at a height; `side` is 1 on the left, -1 on the right, 0 on the trunk.
    fn shift(&self, y: f64, side: f64) -> Vec3 {
        let f = self.at(y);
        Vec3::new(side * f[3], 0.0, f[4])
    }

    fn apply(&self, q: Vec3, axis: Vec3, side: f64) -> Vec3 {
        let [sx, sz, mid, _, _] = self.at(q.y);
        Vec3::new(axis.x + (q.x - axis.x) * sx, q.y, mid + (q.z - mid) * sz) + self.shift(q.y, side)
    }
}

/// Volume-friendly smoothing of the vertices used by `faces`; their border stays.
fn relax(pos: &mut [Vec3], faces: &[[u32; 3]], passes: usize, free: impl Fn(usize) -> f64) {
    if passes == 0 {
        return;
    }
    let mut near: BTreeMap<u32, BTreeMap<u32, usize>> = BTreeMap::new();
    for t in faces {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            *near.entry(a).or_default().entry(b).or_default() += 1;
            *near.entry(b).or_default().entry(a).or_default() += 1;
        }
    }
    near.retain(|&i, n| free(i as usize) > 0.0 && n.values().all(|&c| c == 2));
    let near: Vec<(usize, f64, Vec<u32>)> =
        near.into_iter().map(|(i, n)| (i as usize, free(i as usize), n.into_keys().collect())).collect();
    for _ in 0..passes {
        for strength in [0.5, -0.52] {
            let moves: Vec<_> = near
                .iter()
                .map(|(i, w, n)| {
                    let mean = n.iter().fold(Vec3::ZERO, |s, &j| s + pos[j as usize]) / n.len() as f64;
                    (*i, (mean - pos[*i]) * (strength * w))
                })
                .collect();
            for (i, d) in moves {
                pos[i] += d;
            }
        }
    }
}

/// Share of each corner of a triangle at a point of it.
fn weights_in([a, b, c]: [Vec3; 3], q: Vec3) -> [f64; 3] {
    let n = (b - a).cross(c - a);
    let area = n.dot(n).max(1e-30);
    let u = (c - b).cross(q - b).dot(n) / area;
    let v = (a - c).cross(q - c).dot(n) / area;
    [u, v, 1.0 - u - v]
}

impl Human {
    pub fn new(o: &Options) -> Result<Human> {
        let b = base();
        let mut p = b.points.clone();
        for (name, &w) in &o.shapes {
            if !w.is_finite() || w.abs() > 1.5 {
                return Err(format!("human: {name} must be from -1.5 to 1.5"));
            }
            let (up, down) = (b.shapes.get(&format!("{name}+")), b.shapes.get(&format!("{name}-")));
            let rows = match (up, down) {
                (None, None) => {
                    return Err(format!("human: unknown shape '{name}'; use one of {}", shape_names().join(", ")))
                }
                _ if w == 0.0 => continue,
                _ => if w > 0.0 { up } else { down }
                    .ok_or_else(|| format!("human: {name} only goes {}", if w > 0.0 { "down" } else { "up" }))?,
            };
            for &(i, d) in rows {
                p[i] += d * w.abs();
            }
        }
        for (name, &w) in &o.face {
            if !(0.0..=1.5).contains(&w) {
                return Err(format!("human: face {name} must be from 0 to 1.5"));
            }
            let mut found = false;
            for side in ["", "Left", "Right"] {
                if let Some(rows) = b.shapes.get(&format!("{FACE}{name}{side}")) {
                    found = true;
                    for &(i, d) in rows {
                        p[i] += d * w;
                    }
                }
            }
            if !found {
                return Err(format!("human: unknown expression '{name}'; use one of {}, or a name without Left or Right for both sides", expression_names().join(", ")));
            }
        }
        for (label, x) in [("legs", o.legs), ("head", o.head)] {
            if !(0.5..=2.0).contains(&x) {
                return Err(format!("human: {label} must be from 0.5 to 2"));
            }
        }
        let n = b.vertices;
        // Share of a point that follows a set of bones. Bone ends follow their own bone.
        let share = |set: &[usize], i: usize| -> f64 {
            if i < n {
                b.weights[i].iter().filter(|(j, _)| set.contains(j)).map(|x| x.1).sum()
            } else {
                set.contains(&((i - n) / 2)) as u8 as f64
            }
        };
        let family = |roots: &[&str]| -> Vec<usize> {
            let mut set = Vec::new();
            for (i, bone) in b.bones.iter().enumerate() {
                if roots.contains(&bone.name.as_str()) || bone.parent.is_some_and(|q| set.contains(&q)) {
                    set.push(i);
                }
            }
            set
        };
        if o.legs != 1.0 {
            let set = family(&["thigh_l", "thigh_r"]);
            let hip = p[n + 2 * bone("thigh_l")?].y;
            for (i, q) in p.iter_mut().enumerate() {
                // Ankles and feet move as a whole, so the feet keep their shape.
                let y = (q.y - hip).min(0.0).max(-hip * 0.92);
                q.y += y * (o.legs - 1.0) * share(&set, i);
            }
        }
        if o.head != 1.0 {
            let set = family(&["head"]);
            let pivot = p[n + 2 * bone("head")?];
            for (i, q) in p.iter_mut().enumerate() {
                *q += (*q - pivot) * ((o.head - 1.0) * share(&set, i));
            }
        }
        let low = p[..n].iter().map(|q| q.y).fold(f64::MAX, f64::min);
        let high = p[..n].iter().map(|q| q.y).fold(f64::MIN, f64::max);
        let k = match o.height {
            Some(h) if (1.0..=3.0).contains(&h) => h / (high - low),
            Some(_) => return Err("human: height must be from 1 to 3 meters".into()),
            None => 1.0,
        };
        for q in &mut p {
            *q = Vec3::new(q.x, q.y - low, q.z) * k;
        }
        if o.smooth > 0 {
            if o.smooth > 200 {
                return Err("human: smooth must be from 0 to 200".into());
            }
            let detail = family(&["hand_l", "hand_r", "foot_l", "foot_r", "head"]);
            let free: Vec<f64> = (0..n).map(|i| (1.0 - 2.0 * share(&detail, i)).max(0.0)).collect();
            relax(&mut p[..n], Body::skin_faces(), o.smooth, |i| free[i]);
        }
        let limbs = [family(&["thigh_l"]), family(&["thigh_r"])];
        let arms = [family(&["upperarm_l"]), family(&["upperarm_r"])];
        if !o.levels.is_empty() {
            let joint = |b: &str| Ok::<_, String>(p[n + 2 * bone(b)?].y);
            let trunk = |i: usize| limbs.iter().chain(&arms).map(|s| share(s, i)).sum::<f64>() < 0.5;
            let (hip, chest, neck) = (joint("thigh_l")?, joint("upperarm_l")?, joint("neck_01")?);
            let middle = |i: &usize| p[*i].x.abs() < 0.012;
            let crotch = (0..n).filter(|&i| trunk(i)).filter(middle).map(|i| p[i].y).fold(f64::MAX, f64::min);
            let bust = (0..n)
                .filter(|&i| trunk(i) && p[i].y > hip + 0.55 * (chest - hip) && p[i].y < chest)
                .max_by(|&a, &b| p[a].z.total_cmp(&p[b].z))
                .map_or(chest, |i| p[i].y);
            // The waist is the narrowest level between hips and bust.
            let wide = |y: f64| (0..n).filter(|&i| trunk(i) && (p[i].y - y).abs() < 0.012).map(|i| p[i].x).fold(0.0, f64::max);
            let waist = (0..40)
                .map(|k| hip + (0.25 + 0.5 * k as f64 / 40.0) * (bust - hip))
                .min_by(|a, b| wide(*a).total_cmp(&wide(*b)))
                .unwrap_or(hip);
            let natural = [joint("calf_l")?, crotch, waist, bust, chest, neck];
            let ankle = joint("foot_l")?;
            let mut rows = vec![(0.0, 0.0), (ankle, ankle)];
            for (name, from) in LEVELS.iter().zip(natural) {
                if let Some(&to) = o.levels.get(*name) {
                    let last = rows[rows.len() - 1];
                    if !(to - last.1 > 0.02 && from - last.0 > 0.005) {
                        return Err(format!("human: levels must rise from knee to neck; {name} is naturally at {from:.3}"));
                    }
                    rows.push((from, to));
                }
            }
            if let Some(name) = o.levels.keys().find(|k| !LEVELS.contains(&k.as_str())) {
                return Err(format!("human: unknown level '{name}'; use one of {}", LEVELS.join(", ")));
            }
            let lift = monotone(&rows);
            let up = lift(chest) - chest;
            for (i, q) in p.iter_mut().enumerate() {
                let arm: f64 = arms.iter().map(|s| share(s, i)).sum();
                q.y += (lift(q.y) - q.y) * (1.0 - arm) + up * arm;
            }
        }
        let arm = |i: usize| arms.iter().map(|s| share(s, i)).sum::<f64>();
        let crotch = (0..n).filter(|&i| arm(i) < 0.5 && p[i].x.abs() < 0.012).map(|i| p[i].y).fold(f64::MAX, f64::min);
        // Around the crotch the leg takes over from the trunk: 0 on the leg, 1 on the trunk.
        let above = |y: f64| {
            let t = ((y - crotch + 0.05) / 0.10).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        if !o.trunk.is_empty() {
            if o.trunk.iter().any(|r| r[0] < crotch) {
                return Err(format!("human: trunk rows start at the crotch, at {crotch:.3}"));
            }
            let fit = Fit::new("trunk", &o.trunk, &p[..n], |i| arm(i) < 0.5, |_| Vec3::ZERO)?;
            // Arms move with the shoulder and legs with the hip; both keep their size.
            let shift = |b: &str| Ok::<_, String>(p[n + 2 * bone(b)?]).map(|q| fit.apply(q, Vec3::ZERO, 0.0) - q);
            let (arm_moves, leg_moves) = ([shift("upperarm_l")?, shift("upperarm_r")?], [shift("thigh_l")?, shift("thigh_r")?]);
            for (i, q) in p.iter_mut().enumerate() {
                let below = leg_moves[(q.x < 0.0) as usize];
                let own = below + (fit.apply(*q, Vec3::ZERO, 0.0) - *q - below) * above(q.y);
                let mut d = own * (1.0 - arms.iter().map(|s| share(s, i)).sum::<f64>()).max(0.0);
                for (set, m) in arms.iter().zip(&arm_moves) {
                    d += *m * share(set, i);
                }
                *q += d;
            }
        }
        if !o.leg.is_empty() {
            for (set, (side, sign)) in limbs.iter().zip([("l", 1.0), ("r", -1.0)]) {
                let at = |b: &str| Ok::<_, String>(p[n + 2 * bone(&format!("{b}_{side}"))?]);
                let (hip, knee, ankle) = (at("thigh")?, at("calf")?, at("foot")?);
                let axis = move |y: f64| {
                    let (a, b) = if y > knee.y { (knee, hip) } else { (ankle, knee) };
                    let t = ((y - a.y) / (b.y - a.y)).clamp(0.0, 1.0);
                    a + (b - a) * t
                };
                let fit = Fit::new("leg", &o.leg, &p[..n], |i| share(set, i) > 0.5, axis)?;
                for (i, q) in p.iter_mut().enumerate() {
                    // Bones follow the center line and keep to it.
                    let d = if i < n { fit.apply(*q, axis(q.y), sign) - *q } else { fit.shift(q.y, sign) };
                    *q += d * share(set, i) * (1.0 - above(q.y));
                }
            }
        }
        let ends: Vec<_> = p[n..].chunks(2).map(|c| (c[0], c[1])).collect();
        p.truncate(n);
        let normals = normals_of(&p, &b.faces);
        let mut h = Body {
            posed: p.clone(),
            rest: p,
            normals,
            bones: ends.clone(),
            rest_bones: ends,
            rotations: vec![identity(); b.bones.len()],
            grips: [None; 2],
            index: OnceLock::new(),
            posed_index: OnceLock::new(),
        };
        if !o.pose.is_empty() || o.hands.iter().any(Option::is_some) {
            h.pose(&o.pose, &o.hands)?;
        }
        Ok(Human(Arc::new(h)))
    }
}

impl Body {
    fn pose(&mut self, turns: &[(String, Turn)], hands: &[Option<Hand>; 2]) -> Result<()> {
        let b = base();
        let turns = turns.iter().map(|(n, t)| Ok((bone(n)?, *t))).collect::<Result<Vec<_>>>()?;
        let mut spin = vec![0.0; b.bones.len()];
        // Rotation of a whole hand, and direction of each finger bone.
        let (mut whole, mut point, mut solved) = (HashMap::new(), HashMap::new(), [None; 2]);
        for (s, side) in ["l", "r"].into_iter().enumerate() {
            let Some(hand) = &hands[s] else { continue };
            let mut ids = [[0; 3]; 5];
            for (f, row) in FINGERS.iter().zip(&mut ids) {
                for (k, id) in row.iter_mut().enumerate() {
                    *id = bone(&format!("{f}_0{}_{side}", k + 1))?;
                }
            }
            let e = &self.rest_bones;
            let joints = ids.map(|r| [e[r[0]].0, e[r[1]].0, e[r[2]].0, e[r[2]].1]);
            let wrist = bone(&format!("hand_{side}"))?;
            let p = hand.solve(side == "l", e[wrist].0, &joints)?;
            whole.insert(wrist, p.turn);
            point.extend(ids.iter().flatten().copied().zip(p.bones.iter().flatten().copied()));
            solved[s] = Some((wrist, p));
        }
        for (i, bone) in b.bones.iter().enumerate() {
            let (origin, tip) = self.rest_bones[i];
            let (mut r, at) = match bone.parent {
                Some(q) => {
                    let r = self.rotations[q];
                    (r, self.bones[q].0 + r.mul_vec(origin - self.rest_bones[q].0))
                }
                None => (identity(), origin),
            };
            for (_, turn) in turns.iter().filter(|t| t.0 == i) {
                r = match turn {
                    Turn::Rotate(m) => m.mul_mat(&r),
                    Turn::Aim(d) if finite(*d) && d.length() > 1e-9 => {
                        shortest(r.mul_vec(tip - origin).normalize(), d.normalize()).mul_mat(&r)
                    }
                    Turn::Twist(a) if a.is_finite() => {
                        spin[i] += a;
                        about(r.mul_vec(tip - origin).normalize(), *a).mul_mat(&r)
                    }
                    Turn::Twist(_) => return Err(format!("human: {} needs a finite twist", bone.name)),
                    Turn::Aim(_) => return Err(format!("human: {} needs a direction to aim at", bone.name)),
                };
            }
            if let Some(turn) = whole.get(&i) {
                r = *turn;
            } else if let Some(d) = point.get(&i) {
                r = shortest(r.mul_vec(tip - origin).normalize(), *d).mul_mat(&r);
            } else if let Some(turn) = whole.iter().find(|(h, _)| b.bones[**h].parent == Some(i)).map(|x| x.1) {
                let axis = r.mul_vec(tip - origin).normalize();
                let back = Mat3(std::array::from_fn(|i| std::array::from_fn(|j| r.0[j][i])));
                let a = spin_around(axis, &turn.mul_mat(&back));
                spin[i] += a;
                r = about(axis, a).mul_mat(&r);
            }
            self.rotations[i] = r;
            self.bones[i] = (at, at + r.mul_vec(tip - origin));
        }
        for (grip, s) in self.grips.iter_mut().zip(solved) {
            *grip = s.map(|(wrist, p)| Grip { at: self.bones[wrist].0 + p.at - self.rest_bones[wrist].0, up: p.up, palm: p.palm });
        }
        for (i, q) in self.posed.iter_mut().enumerate() {
            *q = b.weights[i].iter().filter(|x| x.1 > 0.0).fold(Vec3::ZERO, |s, &(j, w)| {
                let (origin, tip) = self.rest_bones[j];
                let mut d = self.rotations[j].mul_vec(self.rest[i] - origin);
                if spin[j] != 0.0 {
                    let axis = tip - origin;
                    let t = ((self.rest[i] - origin).dot(axis) / axis.dot(axis)).clamp(0.0, 1.0);
                    d = about(self.rotations[j].mul_vec(axis).normalize(), spin[j] * (t - 1.0)).mul_vec(d);
                }
                s + (self.bones[j].0 + d) * w
            });
        }
        self.normals = normals_of(&self.posed, &b.faces);
        Ok(())
    }

    /// Skin and eyes as named layers.
    pub fn mesh(&self, skin: Rgb) -> Mesh {
        let b = base();
        let parts: Vec<Mesh> = b
            .parts
            .iter()
            .map(|(name, from, to)| {
                let color = if name == "skin" { skin } else { [0.95; 3] };
                let mut ids = HashMap::new();
                let mut v = Vec::new();
                let f = b.faces[*from..*to]
                    .iter()
                    .map(|t| {
                        t.map(|i| {
                            *ids.entry(i).or_insert_with(|| {
                                v.push(self.posed[i as usize]);
                                v.len() as u32 - 1
                            })
                        })
                    })
                    .collect();
                Mesh::new(v, f, color).named(name).shade_smooth()
            })
            .collect();
        Mesh::join(&parts)
    }

    /// Start of a bone, on the posed or on the rest body.
    pub fn joint(&self, name: &str, rest: bool) -> Result<Vec3> {
        let i = bone(name)?;
        Ok(if rest { self.rest_bones[i].0 } else { self.bones[i].0 })
    }

    pub fn eye(&self, left: bool) -> Result<Eye> {
        let b = base();
        let part = b.parts.iter().find(|q| q.0 == "eyes").ok_or("human: no eyes")?;
        let mut ids: Vec<usize> = b.faces[part.1..part.2].iter().flatten().map(|&i| i as usize).filter(|&i| (b.points[i].x > 0.0) == left).collect();
        ids.sort_unstable();
        ids.dedup();
        // The eyeball is an even sphere: opposite points around its center. Neutral eyes look ahead.
        let bounds = |p: &[Vec3]| ids.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), &i| {
            let q = p[i].to_array();
            (std::array::from_fn(|k| f64::min(lo[k], q[k])), std::array::from_fn(|k| f64::max(hi[k], q[k])))
        });
        let (lo, hi) = bounds(&self.posed);
        let center = Vec3::from_fn(|k| 0.5 * (lo[k] + hi[k]));
        let front = ids.iter().copied().max_by(|&i, &j| b.points[i].z.total_cmp(&b.points[j].z)).ok_or("human: no eyes")?;
        let (radius, gaze) = ((self.posed[front] - center).length(), (self.posed[front] - center).normalize());
        Ok(Eye { center, radius, gaze })
    }

    /// What `Options::hands` holds; `hand` is hand_l or hand_r.
    pub fn grip(&self, hand: &str) -> Result<Grip> {
        let i = match hand {
            "hand_l" => 0,
            "hand_r" => 1,
            _ => return Err(format!("grip: use hand_l or hand_r, not \"{hand}\"")),
        };
        self.grips[i].ok_or(format!("grip: give {hand} to human() first"))
    }

    /// Rest skin around the trunk at height `y`. Angles: 0 front, 90 her left, 180 back.
    pub fn rest_trunk(&self, angle: f64, y: f64) -> Result<Vec3> {
        let z = |s: f64| Ok::<_, String>(self.land(Vec3::new(0.0, y, s), Vec3::Z * -s)?.z);
        let (s, c) = angle.to_radians().sin_cos();
        // The axis runs halfway between belly and back.
        self.around(Vec3::new(0.0, y, (z(1.0)? + z(-1.0)?) * 0.5), Vec3::new(s, 0.0, c))
    }

    /// Rest skin around a leg at height `y`. Angles: 0 front, 90 outside, 180 back, -90 inside.
    pub fn rest_leg(&self, left: bool, angle: f64, y: f64) -> Result<Vec3> {
        let side = if left { "l" } else { "r" };
        let j = |n: &str| self.joint(&format!("{n}_{side}"), true);
        let (hip, knee, ankle) = (j("thigh")?, j("calf")?, j("foot")?);
        let (a, b) = if y > knee.y { (knee, hip) } else { (ankle, knee) };
        let c = a + (b - a) * ((y - a.y) / (b.y - a.y));
        let (s, k) = angle.to_radians().sin_cos();
        self.around(Vec3::new(c.x, y, c.z), Vec3::new(if left { s } else { -s }, 0.0, k))
    }

    /// Rest skin around an arm. `t`: 0 shoulder, 1 elbow, 2 wrist. Angles: 0 front, 90 outside
    /// and up, 180 back, -90 inside and down.
    pub fn rest_arm(&self, left: bool, angle: f64, t: f64) -> Result<Vec3> {
        let j = |n: &str| self.joint(&format!("{n}_{}", if left { "l" } else { "r" }), true);
        let (shoulder, elbow, wrist) = (j("upperarm")?, j("lowerarm")?, j("hand")?);
        let (upper, lower) = (elbow - shoulder, wrist - elbow);
        let c = if t < 1.0 { shoulder + upper * t } else { elbow + lower * (t - 1.0) };
        // The ring turns gradually at the elbow.
        let k = ((t - 0.85) / 0.30).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let d = (upper.normalize() * (1.0 - k) + lower.normalize() * k).normalize();
        let front = (Vec3::Z - d * d.z).normalize();
        let up = d.cross(front) * if left { -1.0 } else { 1.0 };
        let (s, q) = angle.to_radians().sin_cos();
        self.around(c, front * q + up * s)
    }

    /// Turn a direction with a bone, from the rest pose to the current one.
    pub fn turn(&self, name: &str, d: Vec3) -> Result<Vec3> {
        Ok(self.rotations[bone(name)?].mul_vec(d))
    }

    /// arm_l, arm_r, hand_l, hand_r, leg_l, leg_r, foot_l, foot_r, head or torso.
    fn region(i: usize) -> &'static str {
        let w = &base().weights[i];
        let j = w.iter().fold(w[0], |a, x| if x.1 > a.1 { *x } else { a }).0;
        let name = base().bones[j].name.as_str();
        let left = name.ends_with("_l");
        let side = |l, r| if left { l } else { r };
        match name.split('_').next().unwrap() {
            "upperarm" | "lowerarm" => side("arm_l", "arm_r"),
            "thigh" | "calf" => side("leg_l", "leg_r"),
            "foot" | "ball" => side("foot_l", "foot_r"),
            "head" | "neck" => "head",
            "spine" | "pelvis" | "clavicle" => "torso",
            _ => side("hand_l", "hand_r"),
        }
    }

    fn skin_faces() -> &'static [[u32; 3]] {
        let (_, a, z) = &base().parts[0];
        &base().faces[*a..*z]
    }

    /// Part of the skin where `inside(rest point, region) > 0`, lifted off the body by
    /// `gap(rest point, region)` meters. Edges follow the zero line of `inside` exactly.
    /// With a thickness the result is a closed shell.
    pub fn garment<E: From<String>>(
        &self,
        mut inside: impl FnMut(Vec3, &'static str) -> std::result::Result<f64, E>,
        mut gap: impl FnMut(Vec3, &'static str) -> std::result::Result<f64, E>,
        o: &Shell,
    ) -> std::result::Result<Mesh, E> {
        if !(0.0..=0.2).contains(&o.thickness) || o.smooth > 50 {
            return Err(E::from("garment: thickness 0 to 0.2 m and smooth 0 to 50 expected".into()));
        }
        let faces = Self::skin_faces();
        let mut field = vec![f64::NAN; self.rest.len()];
        for t in faces {
            for &i in t {
                let i = i as usize;
                if field[i].is_nan() {
                    let x = inside(self.rest[i], Self::region(i))?;
                    if !x.is_finite() {
                        return Err(E::from("garment: the cut must return finite numbers".into()));
                    }
                    // A vertex exactly on the cut would make empty triangles.
                    field[i] = if x.abs() < 1e-7 { -1e-7 } else { x };
                }
            }
        }
        let touched: Vec<[u32; 3]> =
            faces.iter().filter(|t| t.iter().any(|&i| field[i as usize] > 0.0)).copied().collect();
        if touched.is_empty() {
            return Err(E::from("garment: nothing is inside the cut".into()));
        }
        let mut pos = self.posed.clone();
        relax(&mut pos, &touched, o.smooth, |_| 1.0);
        let normals = if o.smooth > 0 { normals_of(&pos, faces) } else { self.normals.clone() };
        let mut lifted = vec![None; pos.len()];
        let (mut v, mut ids, mut f) = (Vec::<(Vec3, Vec3)>::new(), HashMap::new(), Vec::new());
        for t in &touched {
            for &i in t {
                let i = i as usize;
                if lifted[i].is_none() {
                    let g = gap(self.rest[i], Self::region(i))?;
                    if !g.is_finite() || g.abs() > 1.0 {
                        return Err(E::from("garment: the gap must be a distance under 1 m".into()));
                    }
                    // Smoothing sinks into the body: never let the cloth go under the skin.
                    let sunk = (self.posed[i] - pos[i]).dot(normals[i]).max(0.0);
                    lifted[i] = Some(pos[i] + normals[i] * (g + sunk));
                }
            }
            let mut poly = Vec::with_capacity(4);
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                let (x, y) = (field[a as usize], field[b as usize]);
                if x > 0.0 {
                    poly.push((a, a));
                }
                if (x > 0.0) != (y > 0.0) {
                    poly.push((a.min(b), a.max(b)));
                }
            }
            let poly: Vec<u32> = poly
                .into_iter()
                .map(|key| {
                    *ids.entry(key).or_insert_with(|| {
                        let (a, b) = (key.0 as usize, key.1 as usize);
                        let s = if a == b { 0.0 } else { field[a] / (field[a] - field[b]) };
                        let n = normals[a] * (1.0 - s) + normals[b] * s;
                        let gone = |i: usize| lifted[i].unwrap_or(pos[i]);
                        v.push((gone(a) * (1.0 - s) + gone(b) * s, n));
                        v.len() as u32 - 1
                    })
                })
                .collect();
            for k in 1..poly.len().saturating_sub(1) {
                f.push([poly[0], poly[k], poly[k + 1]]);
            }
        }
        if o.thickness > 0.0 {
            let n = v.len() as u32;
            let mut edges = std::collections::HashSet::new();
            for t in &f {
                for k in 0..3 {
                    edges.insert((t[k], t[(k + 1) % 3]));
                }
            }
            let mut rim: Vec<_> = edges.iter().filter(|(a, b)| !edges.contains(&(*b, *a))).copied().collect();
            rim.sort_unstable();
            let inner: Vec<_> = v.iter().map(|&(p, d)| (p - d.normalize() * o.thickness, d)).collect();
            v.extend(inner);
            let back: Vec<_> = f.iter().map(|t| [t[0] + n, t[2] + n, t[1] + n]).collect();
            f.extend(back);
            for (a, b) in rim {
                f.push([b, a, a + n]);
                f.push([b, a + n, b + n]);
            }
        }
        Ok(Mesh::new(v.into_iter().map(|x| x.0).collect(), f, o.color).shade_smooth())
    }

    fn index(&self) -> Result<&Bvh> {
        if self.index.get().is_none() {
            let m = Mesh::new(self.rest.clone(), Self::skin_faces().to_vec(), [1.0; 3]);
            let _ = self.index.set(Bvh::new(&m)?);
        }
        Ok(self.index.get().unwrap())
    }

    /// Skin point closest to a rest position, on the posed body.
    pub fn nearest(&self, p: Vec3) -> Result<Spot> {
        let hit = self.index()?.nearest(p, 10.0)?.ok_or("human: the point is too far from the body")?;
        Ok(self.spot(hit.face, hit.point))
    }

    /// Skin point where a ray in rest space first lands, on the posed body.
    pub fn cast(&self, from: Vec3, direction: Vec3) -> Result<Spot> {
        let hit = self.index()?.raycast(from, direction, 10.0, true)?.ok_or("human: the ray misses the body")?;
        Ok(self.spot(hit.face, hit.point))
    }

    /// Where a ray meets the body as it stands, with the rest point of that skin.
    pub fn posed_cast(&self, from: Vec3, direction: Vec3) -> Result<(Spot, Vec3)> {
        if self.posed_index.get().is_none() {
            let _ = self.posed_index.set(Bvh::new(&Mesh::new(self.posed.clone(), Self::skin_faces().to_vec(), [1.0; 3]))?);
        }
        let hit = self.posed_index.get().unwrap().raycast(from, direction, 10.0, true)?.ok_or("human: the ray misses the posed body")?;
        let t = Self::skin_faces()[hit.face].map(|i| i as usize);
        let w = weights_in(t.map(|i| self.posed[i]), hit.point);
        let blend = |x: &[Vec3]| x[t[0]] * w[0] + x[t[1]] * w[1] + x[t[2]] * w[2];
        Ok((Spot { point: hit.point, normal: blend(&self.normals).normalize() }, blend(&self.rest)))
    }

    /// Rest point where a ray from inside the body leaves it: the skin around a bone.
    pub fn around(&self, center: Vec3, direction: Vec3) -> Result<Vec3> {
        let hit = self.index()?.raycast(center, direction, 10.0, false)?;
        Ok(hit.ok_or("human: the ray leaves the body without meeting the skin")?.point)
    }

    /// Rest point where a ray from outside first lands.
    pub fn land(&self, from: Vec3, direction: Vec3) -> Result<Vec3> {
        Ok(self.index()?.raycast(from, direction, 10.0, true)?.ok_or("human: the ray misses the body")?.point)
    }

    /// Body lattice for a pattern panel: `points` are rest positions near the skin, `nu`
    /// across and `nv` rows down. `room` is the distance of the cloth from the skin at each
    /// point, `lift` only moves the start. `taut` smooths hollows the cloth would bridge.
    pub fn draft(&self, points: &[Vec3], room: &[f64], nu: usize, nv: usize, lift: f64, taut: usize) -> Result<Draft> {
        if points.len() != nu * nv || room.len() != points.len() || !room.iter().all(|r| (0.0..=0.5).contains(r)) || !points.iter().all(|p| finite(*p)) {
            return Err("panel: finite points expected".into());
        }
        let (mut measure, mut start, mut out, mut rest_out) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let rest_normals = normals_of(&self.rest, Self::skin_faces());
        for &p in points {
            let hit = self.index()?.nearest(p, 10.0)?.ok_or("human: the point is too far from the body")?;
            let s = self.spot(hit.face, hit.point);
            let t = Self::skin_faces()[hit.face];
            measure.push(hit.point);
            start.push(s.point);
            out.push(s.normal);
            rest_out.push((0..3).fold(Vec3::ZERO, |n, k| n + rest_normals[t[k] as usize] * hit.barycentric[k]).normalize());
        }
        for (list, out) in [(&mut measure, &rest_out), (&mut start, &out)] {
            let flat = list.clone();
            for _ in 0..taut {
                let old = list.clone();
                for j in 0..nv {
                    for i in 0..nu {
                        let mut near = Vec::new();
                        if i > 0 && i + 1 < nu {
                            near.extend([j * nu + i - 1, j * nu + i + 1]);
                        }
                        if j > 0 && j + 1 < nv {
                            near.extend([(j - 1) * nu + i, (j + 1) * nu + i]);
                        }
                        // Corners stay; borders slide along themselves, so neighbours still fit.
                        let edge = i == 0 || j == 0 || i + 1 == nu || j + 1 == nv;
                        if near.is_empty() || (edge && near.len() > 2) {
                            continue;
                        }
                        let k = j * nu + i;
                        let mean = near.iter().fold(Vec3::ZERO, |s, &q| s + old[q]) / near.len() as f64;
                        list[k] = old[k] + (mean - old[k]) * 0.5;
                    }
                }
            }
            // Bridge hollows only: never sink under the skin.
            for (k, p) in list.iter_mut().enumerate() {
                let sunk = (flat[k] - *p).dot(out[k]);
                if sunk > 0.0 {
                    *p += out[k] * sunk;
                }
            }
        }
        let mut home = start.clone();
        for (k, &r) in room.iter().enumerate() {
            measure[k] += rest_out[k] * r;
            home[k] += out[k] * r;
            start[k] += out[k] * (r + lift);
        }
        Ok(Draft { nu, nv, measure, home, start, out, ease: [1.0; 2] })
    }

    /// Skin of the posed body without its small relief: the surface clothes rest on.
    pub fn surface(&self) -> Mesh {
        let mut p = self.posed.clone();
        relax(&mut p, Self::skin_faces(), 20, |_| 1.0);
        Mesh::new(p, Self::skin_faces().to_vec(), [1.0; 3])
    }

    fn spot(&self, face: usize, q: Vec3) -> Spot {
        let t = Self::skin_faces()[face].map(|i| i as usize);
        let w = weights_in(t.map(|i| self.rest[i]), q);
        let blend = |x: &[Vec3]| x[t[0]] * w[0] + x[t[1]] * w[1] + x[t[2]] * w[2];
        Spot { point: blend(&self.posed), normal: blend(&self.normals).normalize() }
    }

    /// Closed line where a plane of the rest body cuts the skin around `center`: the path of a
    /// belt, a strap or a cuff. `count` even steps, starting at the front, counterclockwise
    /// seen from the tip of `normal`.
    pub fn section(&self, center: Vec3, normal: Vec3, count: usize) -> Result<Vec<Spot>> {
        if !finite(center) || !finite(normal) || normal.length() < 1e-9 || !(3..=2000).contains(&count) {
            return Err("section: a center, a normal and 3 to 2000 points expected".into());
        }
        let normal = normal.normalize();
        let side = |i: u32| {
            let d = (self.rest[i as usize] - center).dot(normal);
            if d.abs() < 1e-9 { 1e-9 } else { d }
        };
        let mut next = BTreeMap::new();
        for t in Self::skin_faces() {
            let d = t.map(side);
            let mut ends = [None; 2];
            for k in 0..3 {
                let j = (k + 1) % 3;
                if (d[k] > 0.0) != (d[j] > 0.0) {
                    ends[(d[k] > 0.0) as usize] = Some((t[k].min(t[j]), t[k].max(t[j])));
                }
            }
            if let [Some(a), Some(b)] = ends {
                next.insert(a, b);
            }
        }
        let on = |x: &[Vec3], (a, b): (u32, u32)| {
            let (p, q) = (side(a), side(b));
            let s = p / (p - q);
            x[a as usize] * (1.0 - s) + x[b as usize] * s
        };
        let mut best: Option<(f64, Vec<(u32, u32)>)> = None;
        while let Some((&start, _)) = next.iter().next() {
            let (mut ring, mut at) = (vec![start], start);
            while let Some(to) = next.remove(&at) {
                if to == start {
                    break;
                }
                ring.push(to);
                at = to;
            }
            let mean = ring.iter().fold(Vec3::ZERO, |s, &e| s + on(&self.rest, e)) / ring.len() as f64;
            let far = (mean - center).length();
            if ring.len() > 2 && best.as_ref().is_none_or(|b| far < b.0) {
                best = Some((far, ring));
            }
        }
        let mut ring = best.ok_or("section: the plane does not cut the body")?.1;
        let flat: Vec<Vec3> = ring.iter().map(|&e| on(&self.rest, e) - center).collect();
        let area: f64 = (0..flat.len()).map(|i| flat[i].cross(flat[(i + 1) % flat.len()]).dot(normal)).sum();
        if area < 0.0 {
            ring.reverse();
        }
        let front = if normal.z.abs() > 0.9 { Vec3::new(0.0, 1.0, 0.0) } else { Vec3::new(0.0, 0.0, 1.0) };
        let first = (0..ring.len())
            .max_by(|&a, &b| on(&self.rest, ring[a]).dot(front).total_cmp(&on(&self.rest, ring[b]).dot(front)))
            .unwrap();
        ring.rotate_left(first);
        let spots: Vec<Spot> = ring
            .iter()
            .map(|&e| Spot { point: on(&self.posed, e), normal: on(&self.normals, e).normalize() })
            .collect();
        let step = |i: usize| (spots[(i + 1) % spots.len()].point - spots[i].point).length();
        let total: f64 = (0..spots.len()).map(step).sum();
        let (mut out, mut i, mut done) = (Vec::with_capacity(count), 0, 0.0);
        for k in 0..count {
            let want = total * k as f64 / count as f64;
            while i + 1 < spots.len() && done + step(i) < want {
                done += step(i);
                i += 1;
            }
            let (a, b) = (spots[i], spots[(i + 1) % spots.len()]);
            let s = ((want - done) / step(i).max(1e-12)).clamp(0.0, 1.0);
            out.push(Spot {
                point: a.point * (1.0 - s) + b.point * s,
                normal: (a.normal * (1.0 - s) + b.normal * s).normalize(),
            });
        }
        Ok(out)
    }

    /// Skeleton of the posed body under a `root` bone on the floor, moved up by `lift`.
    pub fn posed_rig(&self, lift: Vec3) -> Result<Rig> {
        let b = base();
        let mut rig = Rig::new();
        rig.add("root", None, Vec3::ZERO, Vec3::Y * 0.1)?;
        for (i, bone) in b.bones.iter().enumerate() {
            let parent = bone.parent.map_or("root", |q| b.bones[q].name.as_str());
            rig.add(&bone.name, Some(parent), self.bones[i].0 + lift, self.bones[i].1 + lift)?;
        }
        Ok(rig)
    }

    /// Bones of the closest skin for points around the posed body, for a rig of `posed_rig`.
    /// `only` keeps to the skin of bones whose names start with one of these: a skirt next to a
    /// hanging hand must not follow the hand. Empty for the whole body.
    pub fn follow(&self, points: &[Vec3], only: &[String]) -> Result<Vec<Vec<(usize, f64)>>> {
        let b = base();
        if let Some(n) = only.iter().find(|n| !b.bones.iter().any(|b| b.name.starts_with(n.as_str()))) {
            return Err(format!("human: no bone starts with \"{n}\""));
        }
        let on: Vec<bool> = b.bones.iter().map(|b| only.is_empty() || only.iter().any(|n| b.name.starts_with(n.as_str()))).collect();
        let faces: Vec<[u32; 3]> = Self::skin_faces().iter().copied()
            .filter(|f| f.iter().all(|&i| b.weights[i as usize].iter().filter(|w| on[w.0]).map(|w| w.1).sum::<f64>() > 0.5))
            .collect();
        let skin = Mesh::new(self.posed.clone(), faces.clone(), [1.0; 3]);
        let index = Bvh::new(&skin)?;
        let threads = std::thread::available_parallelism().map_or(1, |x| x.get());
        let one = |p: &Vec3| -> Result<Vec<(usize, f64)>> {
            let hit = index.nearest(*p, 10.0)?.ok_or("human: the point is too far from the body")?;
            let t = faces[hit.face].map(|i| i as usize);
            let [a, b, c] = t.map(|i| self.posed[i]);
            let n = (b - a).cross(c - a);
            let area = n.dot(n).max(1e-30);
            let u = ((c - b).cross(hit.point - b).dot(n) / area).clamp(0.0, 1.0);
            let v = ((a - c).cross(hit.point - c).dot(n) / area).clamp(0.0, 1.0);
            let w = [u, v, (1.0 - u - v).max(0.0)];
            Ok(t.iter().zip(w).flat_map(|(&i, k)| base().weights[i].iter().filter(|x| on[x.0]).map(move |x| (x.0 + 1, x.1 * k))).collect())
        };
        std::thread::scope(|s| {
            let jobs: Vec<_> = points
                .chunks(points.len().div_ceil(threads).max(1))
                .map(|part| s.spawn(move || part.iter().map(one).collect::<Result<Vec<_>>>()))
                .collect();
            let mut out = Vec::with_capacity(points.len());
            for j in jobs {
                out.extend(j.join().expect("follow worker")?);
            }
            Ok(out)
        })
    }

    /// Rest skin bound to its 52 bones, ready for poses, clips and `geomeshy skin`.
    pub fn skin(&self, color: Rgb) -> Result<Skin> {
        let b = base();
        let mut rig = Rig::new();
        for (i, bone) in b.bones.iter().enumerate() {
            let parent = bone.parent.map(|q| b.bones[q].name.as_str());
            rig.add(&bone.name, parent, self.rest_bones[i].0, self.rest_bones[i].1)?;
        }
        let used = Self::skin_faces().iter().flatten().max().map_or(0, |&i| i as usize + 1);
        let m = Mesh::new(self.rest[..used].to_vec(), Self::skin_faces().to_vec(), color).named("skin");
        let w = b.weights[..used]
            .iter()
            .map(|w| Influence::normalized(w.iter().copied(), b.bones.len()))
            .collect::<Result<Vec<_>>>()?;
        Skin::new(&m, &rig, &w)
    }
}

#[cfg(test)]
mod tests;
