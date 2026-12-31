//! Small-step position-based solver: stretch, bending, closing seams and contact.
use std::collections::{BTreeMap, HashMap};

use std::ops::Range;

use super::wear::Cloth;
use super::{cross2, len2, sub, DrapeOptions};
use crate::{spatial::Bvh, Mesh, Vec3};

const STEP: f64 = 1.0 / 60.0;

/// A surface that pushes cloth out along its normals, up to `depth` behind it.
#[derive(Clone, Debug)]
pub struct Collider {
    bvh: Bvh,
    faces: Vec<[u32; 3]>,
    normals: Vec<Vec3>,
    /// Vertices on an open border: past them there is nothing to collide with.
    border: Vec<bool>,
    depth: f64,
}

impl Collider {
    pub fn new(m: &Mesh, depth: f64) -> Result<Collider, String> {
        let mut normals = vec![Vec3::ZERO; m.v.len()];
        let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
        for t in &m.f {
            let [a, b, c] = t.map(|i| m.v[i as usize]);
            let n = (b - a).cross(c - a);
            for k in 0..3 {
                normals[t[k] as usize] += n;
                *edges.entry((t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]))).or_default() += 1;
            }
        }
        for n in &mut normals {
            *n = if n.length() > 1e-20 { n.normalize() } else { Vec3::new(0.0, 1.0, 0.0) };
        }
        let mut border = vec![false; m.v.len()];
        for ((a, b), _) in edges.iter().filter(|e| *e.1 == 1) {
            border[*a as usize] = true;
            border[*b as usize] = true;
        }
        Ok(Collider { bvh: super::bvh(m)?, faces: m.f.clone(), normals, border, depth })
    }

    /// Plane the point has to stay in front of.
    fn plane(&self, p: Vec3, reach: f64) -> Option<(Vec3, Vec3)> {
        let sheet = self.depth < 1.0;
        let h = self.bvh.nearest(p, if sheet { reach.max(self.depth) } else { reach.max(0.12) }).ok()??;
        let t = self.faces[h.face].map(|i| i as usize);
        if sheet && (0..3).any(|k| self.border[t[k]] && self.border[t[(k + 1) % 3]] && h.barycentric[(k + 2) % 3] < 1e-3) {
            return None;
        }
        let n = (0..3).fold(Vec3::ZERO, |s, k| s + self.normals[t[k]] * h.barycentric[k]);
        let n = if n.length() > 1e-9 { n.normalize() } else { h.normal };
        let d = p - h.point;
        let out = d.dot(n) >= 0.0;
        if !out && h.distance > self.depth {
            return None;
        }
        if h.distance < 5e-4 {
            return Some((h.point, n));
        }
        Some((h.point, d * (if out { 1.0 } else { -1.0 } / h.distance)))
    }
}

pub(super) struct Link {
    a: usize,
    b: usize,
    rest: f64,
    k: f64,
}

/// Distance between the far corners of two triangles once they lie flat side by side.
fn hinge(c: super::P2, a: super::P2, b: super::P2, x: super::P2, y: super::P2, d: super::P2) -> f64 {
    let place = |p, q, r| {
        let (u, l) = (sub(q, p), len2(sub(q, p)).max(1e-12));
        let v = sub(r, p);
        ((v[0] * u[0] + v[1] * u[1]) / (l * l), cross2(u, v).abs() / l, l)
    };
    let (s, h, l) = place(a, b, c);
    let (t, g, _) = place(x, y, d);
    ((s - t) * l).hypot(h + g)
}

/// Something still that cloth rests on.
pub struct Solid<'a> {
    pub surface: &'a Collider,
    pub gap: f64,
    /// Points it stops; other layers pass.
    pub stops: Range<usize>,
}

/// One of several cloths that move together, inner first.
pub struct Layer {
    pub points: Range<usize>,
    pub friction: f64,
}

/// What [`run`] leaves.
pub struct Rest {
    pub p: Vec<Vec3>,
    pub root: Vec<usize>,
    speed: Vec<f64>,
    links: Vec<Link>,
}

impl Rest {
    /// Largest and mean stretch, widest open seam and mean speed of some of the points.
    pub fn quality(&self, part: Range<usize>, seams: &[(usize, usize)]) -> [f64; 4] {
        let (mut worst, mut sum, mut count) = (0.0f64, 0.0, 0);
        for l in self.links.iter().filter(|l| part.contains(&l.a)) {
            let e = ((self.p[l.a] - self.p[l.b]).length() / l.rest - 1.0).max(0.0);
            worst = worst.max(e);
            sum += e;
            count += 1;
        }
        let open = seams.iter().filter(|s| part.contains(&s.0)).map(|&(a, b)| (self.p[a] - self.p[b]).length()).fold(0.0, f64::max);
        let speed = self.speed[part.clone()].iter().sum::<f64>() / part.len() as f64;
        [worst, sum / count as f64, open, speed]
    }
}

/// A point of one layer against a triangle of another. The outer of the two has to stay `gap`
/// further along `out`; both give way.
struct Touch {
    v: usize,
    t: [usize; 3],
    w: [f64; 3],
    out: Vec3,
    /// 1 when the point is on the outer layer, -1 when the triangle is.
    side: f64,
    grip: f64,
}

/// Points of every layer near a triangle of another one.
fn touches(p: &[Vec3], cloth: &Cloth, root: &[usize], layers: &[Layer], gap: f64) -> Result<Vec<Touch>, String> {
    const BEHIND: f64 = 0.02;
    let reach = (gap + 0.015).max(BEHIND);
    let solids = layers
        .iter()
        .map(|l| {
            let f = cloth.faces.iter().filter(|t| l.points.contains(&t[0])).map(|t| t.map(|i| root[i]));
            let f = f.filter(|t| (p[t[1]] - p[t[0]]).cross(p[t[2]] - p[t[0]]).length() > 1e-14);
            // Only its own points, so that borders are those of the layer.
            let from = l.points.start;
            let f = f.map(|t| t.map(|i| (i - from) as u32)).collect();
            Collider::new(&Mesh::new(p[l.points.clone()].to_vec(), f, [1.0; 3]), BEHIND)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let ask: Vec<(usize, usize, usize)> = (0..layers.len())
        .flat_map(|a| (0..layers.len()).filter(move |b| a != *b).map(move |b| (a, b)))
        .flat_map(|(a, b)| layers[a].points.clone().filter(|&i| root[i] == i).map(move |i| (i, a, b)))
        .collect();
    let one = |&(v, a, b): &(usize, usize, usize)| -> Option<Touch> {
        let (c, from) = (&solids[b], layers[b].points.start);
        let h = c.bvh.nearest(p[v], reach).ok()??;
        let t = c.faces[h.face].map(|i| i as usize);
        if (0..3).any(|k| c.border[t[k]] && c.border[t[(k + 1) % 3]] && h.barycentric[(k + 2) % 3] < 1e-3) {
            return None;
        }
        let n = (0..3).fold(Vec3::ZERO, |s, k| s + c.normals[t[k]] * h.barycentric[k]);
        let n = if n.length() > 1e-9 { n.normalize() } else { h.normal };
        let side = if a > b { 1.0 } else { -1.0 };
        let d = p[v] - h.point;
        let right = d.dot(n) * side >= 0.0;
        // Another part of the clothes that happens to face away, as under an arm.
        if d.dot(n).abs() < 0.3 * h.distance && h.distance > gap {
            return None;
        }
        let out = if h.distance < 5e-4 { n } else { d * (if right { side } else { -side } / h.distance) };
        Some(Touch { v, t: t.map(|i| i + from), w: h.barycentric, out, side, grip: 0.5 * (layers[a].friction + layers[b].friction) })
    };
    let threads = std::thread::available_parallelism().map_or(1, |x| x.get()).min(16);
    let size = ask.len().div_ceil(threads).max(1);
    Ok(std::thread::scope(|s| {
        let jobs: Vec<_> = ask.chunks(size).map(|part| s.spawn(|| part.iter().filter_map(one).collect::<Vec<_>>())).collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap_or_default()).collect()
    }))
}

pub fn run(
    cloth: &Cloth,
    seams: &[(usize, usize)],
    pins: &BTreeMap<usize, (Vec3, bool)>,
    solids: &[Solid],
    layers: &[Layer],
    between: f64,
    o: &DrapeOptions,
) -> Result<Rest, String> {
    let n = cloth.flat.len();
    // Points joined by seams move as one after sewing.
    let mut root: Vec<usize> = (0..n).collect();
    fn top(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    for &(a, b) in seams {
        let (a, b) = (top(&mut root, a), top(&mut root, b));
        root[a.max(b)] = a.min(b);
    }
    for i in 0..n {
        root[i] = top(&mut root, i);
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..n {
        groups.entry(root[i]).or_default().push(i);
    }
    groups.retain(|_, g| g.len() > 1);
    let mut friction = vec![o.friction; n];
    layers.iter().for_each(|l| friction[l.points.clone()].fill(l.friction));

    let stiff = |k: f64| k.clamp(0.0, 1.0);
    let mut links = Vec::new();
    let mut edges: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for t in &cloth.faces {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            edges.entry((a.min(b), a.max(b))).or_default().push(t[(k + 2) % 3]);
        }
    }
    let far = |a: usize, b: usize| len2(sub(cloth.flat[a], cloth.flat[b]));
    let mut bends = Vec::new();
    let mut open: BTreeMap<(usize, usize), Vec<(usize, usize, usize)>> = BTreeMap::new();
    for (&(a, b), c) in &edges {
        links.push(Link { a, b, rest: far(a, b), k: 1.0 });
        let k = stiff(o.bend * cloth.pieces[cloth.owner[a]].stiff);
        match c[..] {
            [c, d] if k > 0.0 && !edges.contains_key(&(c.min(d), c.max(d))) => {
                bends.push(Link { a: c, b: d, rest: hinge(cloth.flat[c], cloth.flat[a], cloth.flat[b], cloth.flat[a], cloth.flat[b], cloth.flat[d]), k });
            }
            [c] => {
                let (ra, rb) = (root[a], root[b]);
                let (a, b) = if ra < rb { (a, b) } else { (b, a) };
                open.entry((ra.min(rb), ra.max(rb))).or_default().push((a, b, c));
            }
            _ => {}
        }
    }
    // Bending also crosses the seams, so they do not fold like paper.
    for v in open.values() {
        if let [(a, b, c), (x, y, d)] = v[..] {
            let k = stiff(o.bend * cloth.pieces[cloth.owner[a]].stiff.min(cloth.pieces[cloth.owner[x]].stiff));
            let f = &cloth.flat;
            bends.push(Link { a: c, b: d, rest: hinge(f[c], f[a], f[b], f[x], f[y], f[d]), k });
        }
    }
    let sewn: Vec<(Vec<usize>, Vec<Vec3>)> = groups
        .values()
        .map(|g| {
            let mean = g.iter().fold(Vec3::ZERO, |s, &i| s + cloth.start[i]) / g.len() as f64;
            (g.clone(), g.iter().map(|&i| cloth.start[i] - mean).collect())
        })
        .collect();

    let mut p = cloth.start.clone();
    let mut v = vec![Vec3::ZERO; n];
    let h = STEP / o.substeps as f64;
    let total = o.sew + o.settle;
    let threads = std::thread::available_parallelism().map_or(1, |x| x.get()).min(16);
    // Contact planes, with the place they were looked up from.
    let mut planes: Vec<(Vec3, Vec<(Vec3, Vec3, f64)>)> = vec![(Vec3::splat(f64::MAX), Vec::new()); n];
    for step in 0..total {
        let sewing = step < o.sew;
        let closed = if o.sew == 0 { 1.0 } else { ((step + 1) as f64 / (o.sew as f64 * 0.8)).min(1.0) };
        let size = n.div_ceil(threads).max(1);
        std::thread::scope(|s| {
            for (from, out) in planes.chunks_mut(size).enumerate() {
                let p = &p;
                s.spawn(move || {
                    for (k, (seen, list)) in out.iter_mut().enumerate() {
                        let q = p[from * size + k];
                        if (q - *seen).length() < 0.001 {
                            continue;
                        }
                        *seen = q;
                        list.clear();
                        for one in solids.iter().filter(|s| s.stops.contains(&(from * size + k))) {
                            list.extend(one.surface.plane(q, one.gap + 0.03).map(|(at, n)| (at, n, one.gap)));
                        }
                    }
                });
            }
        });
        let near = if o.fold && !sewing { neighbours(&p, cloth, &root, o.res) } else { Vec::new() };
        let touch = if layers.len() > 1 { touches(&p, cloth, &root, layers, between)? } else { Vec::new() };
        let drag = if sewing { 0.10 } else { 0.012 };
        for _ in 0..o.substeps {
            let old = p.clone();
            for i in 0..n {
                // No weight while sewing: the pieces only travel to each other.
                let g = if sewing { Vec3::ZERO } else { Vec3::new(0.0, -o.gravity, 0.0) + cloth.pieces[cloth.owner[i]].pull };
                v[i] = (v[i] + g * h) * (1.0 - drag);
                p[i] += v[i] * h;
            }
            for l in links.iter().chain(&bends) {
                let d = p[l.b] - p[l.a];
                let len = d.length();
                if len > 1e-12 {
                    let m = d * ((len - l.rest) / len * 0.5 * l.k);
                    p[l.a] += m;
                    p[l.b] = p[l.b] - m;
                }
            }
            for (a, b) in &near {
                let d = p[*b] - p[*a];
                let (len, want) = (d.length(), o.res * 0.8);
                if len < want && len > 1e-9 {
                    let m = d * ((len - want) / len * 0.25);
                    p[*a] += m;
                    p[*b] = p[*b] - m;
                }
            }
            for (g, offset) in &sewn {
                let mean = g.iter().fold(Vec3::ZERO, |s, &i| s + p[i]) / g.len() as f64;
                for (&i, d) in g.iter().zip(offset) {
                    let l = d.length() * (1.0 - closed);
                    let e = p[i] - mean;
                    let now = e.length();
                    if now > l {
                        p[i] = mean + if now > 1e-12 { e * (l / now) } else { Vec3::ZERO };
                    }
                }
            }
            // Seams move as one, so what pushes one of their points pushes all.
            let shift = |p: &mut [Vec3], i: usize, d: Vec3| match groups.get(&i) {
                Some(g) => g.iter().for_each(|&k| p[k] += d),
                None => p[i] += d,
            };
            for c in &touch {
                let under = |p: &[Vec3]| (0..3).fold(Vec3::ZERO, |s, k| s + p[c.t[k]] * c.w[k]);
                let d = (p[c.v] - under(&p)).dot(c.out) * c.side - between;
                if d < 0.0 {
                    let mass = 1.0 + c.w.iter().map(|w| w * w).sum::<f64>();
                    let slide = (p[c.v] - old[c.v]) - (under(&p) - under(&old));
                    let m = c.out * (c.side * (-d).min(0.003)) - (slide - c.out * slide.dot(c.out)) * (0.5 * c.grip);
                    let m = m / mass;
                    shift(&mut p, c.v, m);
                    (0..3).for_each(|k| shift(&mut p, c.t[k], m * -c.w[k]));
                }
            }
            for (i, (_, list)) in planes.iter().enumerate() {
                for &(at, nrm, gap) in list {
                    let d = (p[i] - at).dot(nrm) - gap;
                    if d < 0.0 {
                        // Deep contacts come out over a few steps instead of exploding.
                        p[i] += nrm * (-d).min(0.003);
                        let slide = p[i] - old[i];
                        p[i] = p[i] - (slide - nrm * slide.dot(nrm)) * friction[i];
                    }
                }
                if p[i].y < 0.002 {
                    p[i].y = 0.002;
                }
            }
            if closed >= 1.0 {
                for (g, _) in &sewn {
                    let mean = g.iter().fold(Vec3::ZERO, |s, &i| s + p[i]) / g.len() as f64;
                    g.iter().for_each(|&i| p[i] = mean);
                }
            }
            for (&i, &(at, release)) in pins {
                if sewing || !release {
                    p[i] = old[i] + (at - old[i]) * if step == 0 { 0.2 } else { 1.0 };
                }
            }
            for i in 0..n {
                let mut d = p[i] - old[i];
                let far = d.length();
                if far > 0.004 {
                    d = d * (0.004 / far);
                }
                v[i] = d / h;
                if sewing {
                    v[i] = v[i] * 0.5;
                }
            }
        }
        if p.iter().any(|q| !q.to_array().iter().all(|x| x.is_finite())) {
            return Err("drape: the cloth became unstable; use more substeps or a finer start".into());
        }
        // Everything rests: the remaining steps would not change it.
        if step > o.sew + 30 && v.iter().map(|x| x.length()).fold(0.0, f64::max) < 0.004 {
            break;
        }
    }
    Ok(Rest { p, root, speed: v.iter().map(|x| x.length()).collect(), links })
}

/// Pairs of cloth points close in space but not on the pattern.
fn neighbours(p: &[Vec3], cloth: &Cloth, root: &[usize], res: f64) -> Vec<(usize, usize)> {
    let size = res * 1.2;
    let cell = |q: Vec3| q.to_array().map(|x| (x / size).floor() as i32);
    let mut grid: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
    for (i, &q) in p.iter().enumerate() {
        if root[i] == i {
            grid.entry(cell(q)).or_default().push(i);
        }
    }
    let mut out = Vec::new();
    for i in (0..p.len()).filter(|&i| root[i] == i) {
        let c = cell(p[i]);
        for k in 0..27 {
            let q = [c[0] + k % 3 - 1, c[1] + k / 3 % 3 - 1, c[2] + k / 9 - 1];
            for &j in grid.get(&q).into_iter().flatten() {
                let same = cloth.owner[i] == cloth.owner[j];
                if j > i && same && len2(sub(cloth.flat[i], cloth.flat[j])) > res * 2.5 && (p[i] - p[j]).length() < size {
                    out.push((i, j));
                }
            }
        }
    }
    out
}

