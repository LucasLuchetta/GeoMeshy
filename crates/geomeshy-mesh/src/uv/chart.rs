//! Chart growth, flattening and merging.
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap, VecDeque};

use super::{degenerate, UvOptions, P2};
use crate::{q5, Mesh, Vec3};

const NONE: u32 = u32::MAX;
/// Widest normal cone, in degrees, of a chart before joining.
const CONE: f64 = 45.0;

/// A flattened group of faces. `y` points up; triangles wind counter-clockwise.
#[derive(Clone, Debug)]
pub(super) struct Chart {
    pub faces: Vec<u32>,
    /// Local vertex of each corner, aligned with `faces`.
    pub ids: Vec<[u32; 3]>,
    pub uv: Vec<P2>,
}

#[derive(Clone, Copy)]
struct Fit {
    valid: bool,
    /// Area-weighted 98th percentile and maximum stretch.
    p98: f64,
    max: f64,
}

struct Topo {
    /// Across edge k (corner k to k+1): `3 * face + edge`, only for joinable edges.
    adj: Vec<[u32; 3]>,
    normal: Vec<Vec3>,
    area: Vec<f64>,
    /// Triangle laid flat, first edge along +x.
    rest: Vec<[P2; 3]>,
    /// Edge weights (edge k is opposite corner k+2).
    weight: Vec<[f64; 3]>,
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn topology(m: &Mesh, part: &[u32], o: &UvOptions) -> Topo {
    let n = m.f.len();
    let mut ids: HashMap<[i64; 3], u32> = HashMap::with_capacity(m.v.len());
    let weld: Vec<u32> = m
        .v
        .iter()
        .map(|p| {
            let next = ids.len() as u32;
            *ids.entry([q5(p.x), q5(p.y), q5(p.z)]).or_insert(next)
        })
        .collect();
    let (mut normal, mut area) = (vec![Vec3::ZERO; n], vec![0.0; n]);
    let (mut rest, mut weight) = (vec![[[0.0; 2]; 3]; n], vec![[0.0; 3]; n]);
    let mut edges: Vec<((u32, u32), u32, bool)> = Vec::with_capacity(n * 3);
    for f in 0..n {
        let p = m.tri(f);
        if degenerate(p) {
            continue;
        }
        let c = (p[1] - p[0]).cross(p[2] - p[0]);
        area[f] = c.length() * 0.5;
        normal[f] = c / c.length();
        let (e1, e2) = (p[1] - p[0], p[2] - p[0]);
        let l = e1.length();
        rest[f] = [[0.0; 2], [l, 0.0], [e2.dot(e1) / l, 2.0 * area[f] / l]];
        for k in 0..3 {
            let apex = p[(k + 2) % 3];
            let cot = (p[k] - apex).dot(p[(k + 1) % 3] - apex) / (2.0 * area[f]);
            // Nonnegative weights keep the solve positive definite on obtuse triangles.
            weight[f][k] = cot.clamp(0.01, 50.0);
            let (a, b) = (weld[m.f[f][k] as usize], weld[m.f[f][(k + 1) % 3] as usize]);
            if a != b {
                edges.push(((a.min(b), a.max(b)), (3 * f + k) as u32, a < b));
            }
        }
    }
    edges.sort_unstable();
    let limit = o.hard_angle.to_radians().cos();
    let mut adj = vec![[NONE; 3]; n];
    for run in edges.chunk_by(|a, b| a.0 == b.0) {
        // Open, branching and inconsistently wound edges are seams.
        let [x, y] = run else { continue };
        let (f, g) = (x.1 as usize / 3, y.1 as usize / 3);
        if x.2 != y.2 && f != g && part[f] == part[g] && normal[f].dot(normal[g]) >= limit - 1e-9 {
            adj[f][x.1 as usize % 3] = y.1;
            adj[g][y.1 as usize % 3] = x.1;
        }
    }
    Topo { adj, normal, area, rest, weight }
}

pub(super) fn charts(m: &Mesh, part: &[u32], o: &UvOptions) -> Vec<Chart> {
    let t = topology(m, part, o);
    let total: f64 = t.area.iter().sum();
    // Solves are the expensive step: bound them for very large meshes.
    let mut solves = (m.f.len() * 6 + 50_000).min(1_000_000);
    let mut done = Vec::new();
    let mut owner = vec![NONE; m.f.len()];
    for group in grow(m, &t) {
        flatten(m, &t, group, &mut owner, &mut solves, &mut done);
    }
    merge(&t, done, &mut owner, o, total, &mut solves)
}

#[derive(PartialEq)]
struct Next(f64, u32);
impl Eq for Next {}
impl Ord for Next {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
    }
}
impl PartialOrd for Next {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// Connected groups of faces inside a normal cone, largest faces first.
fn grow(m: &Mesh, t: &Topo) -> Vec<Vec<u32>> {
    let limit = CONE.to_radians().cos();
    let mut order: Vec<u32> = (0..m.f.len() as u32).filter(|&f| t.area[f as usize] > 0.0).collect();
    order.sort_by(|&a, &b| t.area[b as usize].total_cmp(&t.area[a as usize]).then(a.cmp(&b)));
    let mut taken = vec![false; m.f.len()];
    let mut out = Vec::new();
    for seed in order {
        if taken[seed as usize] {
            continue;
        }
        let (mut faces, mut sum) = (Vec::new(), Vec3::ZERO);
        let mut heap = BinaryHeap::from([Next(0.0, seed)]);
        while let Some(Next(_, f)) = heap.pop() {
            let i = f as usize;
            if taken[i] || (!faces.is_empty() && t.normal[i].dot(sum.normalize()) < limit) {
                continue;
            }
            taken[i] = true;
            faces.push(f);
            sum += t.normal[i] * t.area[i];
            let mean = sum.normalize();
            for &e in t.adj[i].iter().filter(|e| **e != NONE) {
                let g = e as usize / 3;
                if !taken[g] {
                    heap.push(Next(1.0 - t.normal[g].dot(mean), g as u32));
                }
            }
        }
        out.push(faces);
    }
    out
}

/// Flatten a group, cutting it in two whenever no valid layout is found.
fn flatten(m: &Mesh, t: &Topo, group: Vec<u32>, owner: &mut [u32], solves: &mut usize, out: &mut Vec<Chart>) {
    let mut todo = vec![group];
    while let Some(faces) = todo.pop() {
        let id = out.len() as u32;
        for &f in &faces {
            owner[f as usize] = id;
        }
        let mut c = project(m, t, faces, owner, id);
        let mut fit = measure(t, &c, true);
        if fit.max > 1.02 && *solves >= c.faces.len() {
            *solves -= c.faces.len();
            let mut better = c.clone();
            relax(t, &mut better);
            let f = measure(t, &better, true);
            if f.valid && (!fit.valid || f.p98 < fit.p98) {
                (c, fit) = (better, f);
            }
        }
        if fit.valid || c.faces.len() == 1 {
            rescale(t, &mut c);
            out.push(c);
        } else {
            let (a, b) = halves(t, &c.faces, owner, id);
            for &f in &c.faces {
                owner[f as usize] = NONE;
            }
            todo.extend([b, a]);
        }
    }
}

/// Two connected halves, grown from faces far apart.
fn halves(t: &Topo, faces: &[u32], owner: &[u32], id: u32) -> (Vec<u32>, Vec<u32>) {
    let search = |seeds: &[u32]| {
        let mut side: HashMap<u32, usize> = seeds.iter().enumerate().map(|(i, &f)| (f, i)).collect();
        let mut queue: VecDeque<u32> = seeds.iter().copied().collect();
        let mut last = seeds[0];
        while let Some(f) = queue.pop_front() {
            last = f;
            let s = side[&f];
            for &e in t.adj[f as usize].iter().filter(|e| **e != NONE) {
                let g = e / 3;
                if owner[g as usize] == id && !side.contains_key(&g) {
                    side.insert(g, s);
                    queue.push_back(g);
                }
            }
        }
        (side, last)
    };
    let a = search(&[faces[0]]).1;
    let b = search(&[a]).1;
    let side = search(&[a, b]).0;
    faces.iter().partition(|f| side.get(f) != Some(&1))
}

/// Orthogonal projection along the mean normal.
fn project(m: &Mesh, t: &Topo, faces: Vec<u32>, owner: &[u32], id: u32) -> Chart {
    let n = faces.iter().fold(Vec3::ZERO, |s, &f| s + t.normal[f as usize] * t.area[f as usize]);
    let n = if n.length() > 1e-12 * t.area[faces[0] as usize] { n.normalize() } else { t.normal[faces[0] as usize] };
    let up = if n.y.abs() < 0.9 { Vec3::Y } else { Vec3::Z };
    let x = up.cross(n).normalize();
    let y = n.cross(x);
    let local: HashMap<u32, usize> = faces.iter().enumerate().map(|(i, &f)| (f, i)).collect();
    let mut parent: Vec<u32> = (0..faces.len() as u32 * 3).collect();
    for (i, &f) in faces.iter().enumerate() {
        for k in 0..3 {
            let e = t.adj[f as usize][k];
            if e == NONE || owner[e as usize / 3] != id {
                continue;
            }
            let (j, q) = (local[&(e / 3)], e as usize % 3);
            join(&mut parent, 3 * i + k, 3 * j + (q + 1) % 3);
            join(&mut parent, 3 * i + (k + 1) % 3, 3 * j + q);
        }
    }
    let (mut uv, mut slot) = (Vec::new(), vec![NONE; parent.len()]);
    let mut ids = vec![[0; 3]; faces.len()];
    for (i, &f) in faces.iter().enumerate() {
        let p = m.tri(f as usize);
        for k in 0..3 {
            let r = root(&mut parent, 3 * i + k);
            if slot[r] == NONE {
                slot[r] = uv.len() as u32;
                uv.push([p[k].dot(x), p[k].dot(y)]);
            }
            ids[i][k] = slot[r];
        }
    }
    Chart { faces, ids, uv }
}

fn root(p: &mut [u32], mut i: usize) -> usize {
    while p[i] as usize != i {
        p[i] = p[p[i] as usize];
        i = p[i] as usize;
    }
    i
}
fn join(p: &mut [u32], a: usize, b: usize) {
    let (a, b) = (root(p, a), root(p, b));
    p[a.max(b)] = a.min(b) as u32;
}

/// Uniform scale that keeps the total surface area.
fn rescale(t: &Topo, c: &mut Chart) {
    let world: f64 = c.faces.iter().map(|&f| t.area[f as usize]).sum();
    let flat: f64 = c.ids.iter().map(|i| signed(c, i)).sum();
    let k = (world / flat.abs().max(1e-300)).sqrt();
    c.uv.iter_mut().for_each(|p| *p = p.map(|x| x * k));
}

fn signed(c: &Chart, i: &[u32; 3]) -> f64 {
    let p = i.map(|v| c.uv[v as usize]);
    cross(sub(p[1], p[0]), sub(p[2], p[0])) * 0.5
}

/// Singular values of the flattening of one triangle.
pub(super) fn singular(rest: &[P2; 3], uv: [P2; 3]) -> (f64, f64) {
    let (a, b) = (sub(uv[1], uv[0]), sub(uv[2], uv[0]));
    let (l, x, h) = (rest[1][0], rest[2][0], rest[2][1]);
    let c0 = a.map(|v| v / l);
    let c1 = [(b[0] - c0[0] * x) / h, (b[1] - c0[1] * x) / h];
    let (e, f) = ((c0[0] + c1[1]) * 0.5, (c0[0] - c1[1]) * 0.5);
    let (g, i) = ((c0[1] + c1[0]) * 0.5, (c0[1] - c1[0]) * 0.5);
    let (q, r) = (e.hypot(i), f.hypot(g));
    (q + r, (q - r).abs())
}

/// Stretch, flips and, when nothing else fails, self-overlap.
fn measure(t: &Topo, c: &Chart, overlap: bool) -> Fit {
    let bad = Fit { valid: false, p98: f64::INFINITY, max: f64::INFINITY };
    let world: f64 = c.faces.iter().map(|&f| t.area[f as usize]).sum();
    let mut flat = 0.0;
    for i in &c.ids {
        let a = signed(c, i);
        if !a.is_finite() || a <= 0.0 {
            return bad;
        }
        flat += a;
    }
    let k = (world / flat).sqrt();
    let mut s: Vec<(f64, f64)> = c
        .faces
        .iter()
        .zip(&c.ids)
        .map(|(&f, i)| {
            let (hi, lo) = singular(&t.rest[f as usize], i.map(|v| c.uv[v as usize]));
            ((hi * k).max(1.0 / (lo * k).max(1e-12)), t.area[f as usize])
        })
        .collect();
    s.sort_by(|a, b| a.0.total_cmp(&b.0));
    let max = s.last().map_or(1.0, |x| x.0);
    let mut sum = 0.0;
    let p98 = s.iter().find(|x| { sum += x.1; sum >= world * 0.98 }).map_or(max, |x| x.0);
    Fit { valid: max < 1e3 && !(overlap && overlaps(c)), p98, max }
}

/// Any two triangles of the chart that cover the same area.
fn overlaps(c: &Chart) -> bool {
    let tris: Vec<[P2; 3]> = c.ids.iter().map(|i| i.map(|v| c.uv[v as usize])).collect();
    let bound = |p: &[P2]| {
        p.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(lo, hi), p| {
            ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])])
        })
    };
    let (lo, hi) = bound(&c.uv);
    let n = ((tris.len() as f64).sqrt().ceil() as usize).clamp(1, 512);
    let size = [(hi[0] - lo[0]).max(1e-12), (hi[1] - lo[1]).max(1e-12)];
    let cell = |x: f64, k: usize| (((x - lo[k]) / size[k] * n as f64) as usize).min(n - 1);
    let mut grid: Vec<Vec<u32>> = vec![Vec::new(); n * n];
    let boxes: Vec<_> = tris.iter().map(|t| bound(t)).collect();
    for (i, (a, b)) in boxes.iter().enumerate() {
        for y in cell(a[1], 1)..=cell(b[1], 1) {
            for x in cell(a[0], 0)..=cell(b[0], 0) {
                let slot = &mut grid[y * n + x];
                for &j in slot.iter() {
                    let (p, q) = &boxes[j as usize];
                    let apart = (0..2).any(|k| p[k] >= b[k] || a[k] >= q[k]);
                    if !apart && intersect(&tris[i], &tris[j as usize]) {
                        return true;
                    }
                }
                slot.push(i as u32);
            }
        }
    }
    false
}

/// Separating axis test; triangles that only touch do not intersect.
fn intersect(a: &[P2; 3], b: &[P2; 3]) -> bool {
    for (p, q) in [(a, b), (b, a)] {
        for k in 0..3 {
            let e = sub(p[(k + 1) % 3], p[k]);
            let len = dot(e, e).sqrt();
            // Depth of q behind this edge; both triangles are counter-clockwise.
            let depth = q.iter().map(|v| cross(e, sub(*v, p[k])) / len).fold(f64::NEG_INFINITY, f64::max);
            let height = cross(e, sub(p[(k + 2) % 3], p[k])) / len;
            if depth <= height.min(len) * 1e-3 {
                return false;
            }
        }
    }
    true
}

/// As-rigid-as-possible flattening from the current layout.
fn relax(t: &Topo, c: &mut Chart) {
    let n = c.uv.len();
    let mut diag = vec![0.0; n];
    for (&f, i) in c.faces.iter().zip(&c.ids) {
        for k in 0..3 {
            let w = t.weight[f as usize][k];
            diag[i[k] as usize] += w;
            diag[i[(k + 1) % 3] as usize] += w;
        }
    }
    // A small pull to the previous layout fixes the free translation.
    let hold: Vec<f64> = diag.iter().map(|d| d * 1e-4).collect();
    let apply = |x: &[P2], out: &mut [P2]| {
        for (o, (x, h)) in out.iter_mut().zip(x.iter().zip(&hold)) {
            *o = x.map(|v| v * h);
        }
        for (&f, i) in c.faces.iter().zip(&c.ids) {
            for k in 0..3 {
                let (a, b) = (i[k] as usize, i[(k + 1) % 3] as usize);
                let w = t.weight[f as usize][k];
                let d = sub(x[a], x[b]).map(|v| v * w);
                out[a] = [out[a][0] + d[0], out[a][1] + d[1]];
                out[b] = [out[b][0] - d[0], out[b][1] - d[1]];
            }
        }
    };
    let pre = |r: &[P2]| -> Vec<P2> { r.iter().zip(&diag).map(|(r, d)| r.map(|v| v / d.max(1e-12))).collect() };
    let mut uv = c.uv.clone();
    let mut tmp = vec![[0.0; 2]; n];
    for _ in 0..10 {
        let mut rhs: Vec<P2> = uv.iter().zip(&hold).map(|(p, h)| p.map(|v| v * h)).collect();
        for (&f, i) in c.faces.iter().zip(&c.ids) {
            let (rest, w) = (&t.rest[f as usize], &t.weight[f as usize]);
            let (mut co, mut si) = (0.0, 0.0);
            for k in 0..3 {
                let e = sub(rest[(k + 1) % 3], rest[k]);
                let g = sub(uv[i[(k + 1) % 3] as usize], uv[i[k] as usize]);
                co += w[k] * dot(e, g);
                si += w[k] * cross(e, g);
            }
            let l = co.hypot(si).max(1e-300);
            let (co, si) = (co / l, si / l);
            for k in 0..3 {
                let e = sub(rest[k], rest[(k + 1) % 3]);
                let d = [w[k] * (co * e[0] - si * e[1]), w[k] * (si * e[0] + co * e[1])];
                let (a, b) = (i[k] as usize, i[(k + 1) % 3] as usize);
                rhs[a] = [rhs[a][0] + d[0], rhs[a][1] + d[1]];
                rhs[b] = [rhs[b][0] - d[0], rhs[b][1] - d[1]];
            }
        }
        // Both coordinates share the matrix, so one conjugate gradient solves them.
        apply(&uv, &mut tmp);
        let mut r: Vec<P2> = rhs.iter().zip(&tmp).map(|(a, b)| sub(*a, *b)).collect();
        let mut z = pre(&r);
        let mut p = z.clone();
        let inner = |a: &[P2], b: &[P2]| a.iter().zip(b).map(|(a, b)| dot(*a, *b)).sum::<f64>();
        let mut rz = inner(&r, &z);
        let stop = rz * 1e-8 + 1e-300;
        for _ in 0..60 {
            if rz <= stop {
                break;
            }
            apply(&p, &mut tmp);
            let step = rz / inner(&p, &tmp).max(1e-300);
            for i in 0..n {
                for a in 0..2 {
                    uv[i][a] += step * p[i][a];
                    r[i][a] -= step * tmp[i][a];
                }
            }
            z = pre(&r);
            let next = inner(&r, &z);
            let k = next / rz;
            rz = next;
            for (p, z) in p.iter_mut().zip(&z) {
                *p = [z[0] + k * p[0], z[1] + k * p[1]];
            }
        }
    }
    c.uv = uv;
}

/// Longest connected run of edges shared by two charts: (a corner, b corner) edges.
fn seam(t: &Topo, a: &Chart, b: &Chart, id: u32, owner: &[u32], slot: &[u32]) -> Vec<(usize, usize, usize, usize)> {
    let (small, swap) = if a.faces.len() <= b.faces.len() { (a, false) } else { (b, true) };
    let mut edges = Vec::new();
    for (i, &f) in small.faces.iter().enumerate() {
        for k in 0..3 {
            let e = t.adj[f as usize][k];
            if e != NONE && owner[e as usize / 3] == id {
                let (j, q) = (slot[e as usize / 3] as usize, e as usize % 3);
                edges.push(if swap { (j, q, i, k) } else { (i, k, j, q) });
            }
        }
    }
    // Runs connect only through vertices that both charts agree on.
    let mut parent: Vec<u32> = (0..edges.len() as u32).collect();
    let mut seen: BTreeMap<(u32, u32), usize> = BTreeMap::new();
    for (e, &(i, k, j, q)) in edges.iter().enumerate() {
        for key in [(a.ids[i][k], b.ids[j][(q + 1) % 3]), (a.ids[i][(k + 1) % 3], b.ids[j][q])] {
            let first = *seen.entry(key).or_insert(e);
            join(&mut parent, first, e);
        }
    }
    let mut length = vec![0.0; edges.len()];
    for (e, &(i, k, ..)) in edges.iter().enumerate() {
        let r = &t.rest[a.faces[i] as usize];
        let d = sub(r[(k + 1) % 3], r[k]);
        length[root(&mut parent, e)] += dot(d, d).sqrt();
    }
    let Some(best) = (0..edges.len()).max_by(|&x, &y| length[x].total_cmp(&length[y]).then(y.cmp(&x))) else {
        return Vec::new();
    };
    (0..edges.len()).filter(|&e| root(&mut parent, e) == best).map(|e| edges[e]).collect()
}

/// `b` moved rigidly next to `a` and joined along the seam.
fn glue(t: &Topo, a: &Chart, b: &Chart, seam: &[(usize, usize, usize, usize)]) -> Option<Chart> {
    let (mut to_a, mut to_b) = (BTreeMap::new(), BTreeMap::new());
    let mut length = 0.0;
    for &(i, k, j, q) in seam {
        let ends = [(b.ids[j][(q + 1) % 3], a.ids[i][k]), (b.ids[j][q], a.ids[i][(k + 1) % 3])];
        // An edge that would pinch the chart stays open.
        if ends.iter().any(|(x, y)| to_a.get(x).is_some_and(|v| v != y) || to_b.get(y).is_some_and(|v| v != x)) {
            continue;
        }
        for (x, y) in ends {
            to_a.insert(x, y);
            to_b.insert(y, x);
        }
        let r = &t.rest[a.faces[i] as usize];
        let d = sub(r[(k + 1) % 3], r[k]);
        length += dot(d, d).sqrt();
    }
    if to_a.len() < 2 {
        return None;
    }
    let pairs: Vec<(P2, P2)> = to_a.iter().map(|(&x, &y)| (b.uv[x as usize], a.uv[y as usize])).collect();
    let n = pairs.len() as f64;
    let mean = |g: fn(&(P2, P2)) -> P2| pairs.iter().map(g).fold([0.0; 2], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
    let (mb, ma) = (mean(|p| p.0), mean(|p| p.1));
    let (mut co, mut si) = (0.0, 0.0);
    for (q, p) in &pairs {
        co += dot(sub(*q, mb), sub(*p, ma));
        si += cross(sub(*q, mb), sub(*p, ma));
    }
    let l = co.hypot(si);
    if l <= 1e-300 {
        return None;
    }
    let (co, si) = (co / l, si / l);
    let turn = |p: P2| {
        let d = sub(p, mb);
        [ma[0] + co * d[0] - si * d[1], ma[1] + si * d[0] + co * d[1]]
    };
    let gap = (pairs.iter().map(|(q, p)| { let d = sub(turn(*q), *p); dot(d, d) }).sum::<f64>() / n).sqrt();
    if gap > 0.25 * length {
        return None;
    }
    let mut out = a.clone();
    let map: Vec<u32> = (0..b.uv.len() as u32)
        .map(|i| match to_a.get(&i) {
            Some(&y) => {
                let (p, q) = (a.uv[y as usize], turn(b.uv[i as usize]));
                out.uv[y as usize] = [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5];
                y
            }
            None => {
                out.uv.push(turn(b.uv[i as usize]));
                out.uv.len() as u32 - 1
            }
        })
        .collect();
    out.faces.extend_from_slice(&b.faces);
    out.ids.extend(b.ids.iter().map(|i| i.map(|v| map[v as usize])));
    Some(out)
}

/// Longest side and filled share of the tightest box around a chart.
fn shape(c: &Chart) -> (f64, f64) {
    let (_, [w, h]) = super::pack::upright(&c.uv);
    let area: f64 = c.ids.iter().map(|i| signed(c, i)).sum();
    (w.max(h), area / (w * h).max(1e-300))
}

/// Join neighbors, longest shared seam first, while the layout stays good.
fn merge(t: &Topo, charts: Vec<Chart>, owner: &mut [u32], o: &UvOptions, total: f64, solves: &mut usize) -> Vec<Chart> {
    let mut slot = vec![0u32; owner.len()];
    let mut heap = BinaryHeap::new();
    let mut shapes: Vec<(f64, f64)> = charts.iter().map(shape).collect();
    let mut charts: Vec<Option<Chart>> = charts.into_iter().map(Some).collect();
    // Shared length with each neighbor, relative to the smaller chart.
    let neighbors = |c: &Chart, id: u32, owner: &[u32], heap: &mut BinaryHeap<(Next, u32)>, newer: bool| {
        let mut shared: BTreeMap<u32, f64> = BTreeMap::new();
        for &f in &c.faces {
            for k in 0..3 {
                let e = t.adj[f as usize][k];
                if e == NONE {
                    continue;
                }
                let g = owner[e as usize / 3];
                if g != id && (newer || g > id) {
                    let r = &t.rest[f as usize];
                    let d = sub(r[(k + 1) % 3], r[k]);
                    *shared.entry(g).or_default() += dot(d, d).sqrt();
                }
            }
        }
        heap.extend(shared.into_iter().map(|(g, l)| (Next(-l, g.min(id)), g.max(id))));
    };
    for (id, c) in charts.iter().enumerate() {
        for (i, &f) in c.iter().flat_map(|c| &c.faces).enumerate() {
            slot[f as usize] = i as u32;
        }
        if let Some(c) = c {
            neighbors(c, id as u32, owner, &mut heap, false);
        }
    }
    let side = total.sqrt();
    let mut looks = owner.len() * 30 + 100_000;
    while let Some((Next(_, a), b)) = heap.pop() {
        let (Some(ca), Some(cb)) = (&charts[a as usize], &charts[b as usize]) else { continue };
        let n = ca.faces.len() + cb.faces.len();
        if looks < n {
            break;
        }
        looks -= n;
        let other = if ca.faces.len() <= cb.faces.len() { b } else { a };
        let Some(mut c) = glue(t, ca, cb, &seam(t, ca, cb, other, owner, &slot)) else { continue };
        let (sa, sb) = (shapes[a as usize], shapes[b as usize]);
        let mut fit = measure(t, &c, false);
        if !(fit.valid && fit.max < 1.02) {
            if *solves < n {
                continue;
            }
            *solves -= n;
            relax(t, &mut c);
            fit = measure(t, &c, false);
        }
        if !fit.valid || fit.p98 > o.max_stretch || fit.max > o.max_stretch * 2.0 {
            continue;
        }
        rescale(t, &mut c);
        let s = shape(&c);
        // Sprawling or very long charts waste more atlas than the seam they save.
        if s.1 < 0.55 && s.1 < sa.1.min(sb.1) * 0.95 || s.0 > side * 0.9 && s.0 > sa.0.max(sb.0) * 1.05 || overlaps(&c) {
            continue;
        }
        let id = charts.len() as u32;
        for (i, &f) in c.faces.iter().enumerate() {
            owner[f as usize] = id;
            slot[f as usize] = i as u32;
        }
        (charts[a as usize], charts[b as usize]) = (None, None);
        neighbors(&c, id, owner, &mut heap, true);
        shapes.push(s);
        charts.push(Some(c));
    }
    charts.into_iter().flatten().collect()
}
