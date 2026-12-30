//! Clothes made the way a tailor makes them: flat pattern pieces, placed around a body,
//! joined along seams and draped by a small-step position-based solver.
//!
//! A piece is a flat outline of named edges plus a lattice that says where the piece starts
//! in space. [`Sewing::panel`] drafts that outline from the body itself: it flattens a
//! lattice of body points while keeping its lengths, so neighbouring panels fit each other.
use std::collections::{BTreeMap, HashMap};

use crate::{spatial::Bvh, Mesh, Vec3};

mod flat;
mod solve;
mod wear;
pub use wear::{Draped, Worn, Sheet, SheetOptions, Spot};

type Result<T> = std::result::Result<T, String>;
pub type P2 = [f64; 2];

pub(crate) fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
pub(crate) fn mix2(a: P2, b: P2, t: f64) -> P2 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
pub(crate) fn cross2(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
pub(crate) fn len2(a: P2) -> f64 {
    a[0].hypot(a[1])
}
/// Barycentric weights of `p`, or None for an empty triangle.
pub(crate) fn weights(p: P2, t: [P2; 3]) -> Option<[f64; 3]> {
    let area = cross2(sub(t[1], t[0]), sub(t[2], t[0]));
    if area.abs() < 1e-18 {
        return None;
    }
    let u = cross2(sub(t[2], t[1]), sub(p, t[1])) / area;
    let v = cross2(sub(t[0], t[2]), sub(p, t[2])) / area;
    Some([u, v, 1.0 - u - v])
}

/// A point lattice that ties the script's own coordinates, the flat pattern and space.
#[derive(Clone, Debug)]
pub(crate) struct Lattice {
    pub nu: usize,
    pub nv: usize,
    /// Coordinates the script uses: (u, v) of a panel, (x, y) of a free piece.
    pub own: Vec<P2>,
    pub flat: Vec<P2>,
    pub world: Vec<Vec3>,
    /// Where a pin without a path holds the cloth: on the body, not lifted.
    pub home: Vec<Vec3>,
}

impl Lattice {
    fn triangles(&self) -> impl Iterator<Item = [usize; 3]> + '_ {
        (0..self.nv - 1).flat_map(move |j| {
            (0..self.nu - 1).flat_map(move |i| {
                let a = j * self.nu + i;
                [[a, a + self.nu, a + 1], [a + 1, a + self.nu, a + self.nu + 1]]
            })
        })
    }
    /// Triangle and weights for a point; the closest triangle extrapolates outside.
    fn find(&self, p: P2, from: &[P2]) -> ([usize; 3], [f64; 3]) {
        let mut best = (f64::MIN, [0; 3], [1.0, 0.0, 0.0]);
        for t in self.triangles() {
            if let Some(w) = weights(p, t.map(|i| from[i])) {
                let low = w[0].min(w[1]).min(w[2]);
                if low > best.0 {
                    best = (low, t, w);
                    if low >= 0.0 {
                        break;
                    }
                }
            }
        }
        (best.1, best.2)
    }
    fn blend(list: &[P2], (t, w): ([usize; 3], [f64; 3])) -> P2 {
        [0, 1].map(|k| (0..3).map(|i| list[t[i]][k] * w[i]).sum())
    }
    pub fn own_to_flat(&self, p: P2) -> P2 {
        Self::blend(&self.flat, self.find(p, &self.own))
    }
    pub fn flat_to_own(&self, p: P2) -> P2 {
        Self::blend(&self.own, self.find(p, &self.flat))
    }
    fn flat_to_space(&self, p: P2) -> (Vec3, Vec3) {
        let (t, w) = self.find(p, &self.flat);
        let mix = |l: &[Vec3]| l[t[0]] * w[0] + l[t[1]] * w[1] + l[t[2]] * w[2];
        (mix(&self.world), mix(&self.home))
    }
}

/// One side of a piece. `t` is the position the script uses along it, from 0 to 1.
#[derive(Clone, Debug)]
pub(crate) struct Edge {
    pub name: String,
    pub points: Vec<P2>,
    pub t: Vec<f64>,
    /// Runs against the counterclockwise outline.
    pub against: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Piece {
    pub name: String,
    pub edges: Vec<Edge>,
    pub holes: Vec<Vec<P2>>,
    pub lattice: Lattice,
    pub pull: Vec3,
    pub stiff: f64,
}

/// Part of an edge: piece, edge, from, to.
#[derive(Clone, Debug)]
struct Span {
    piece: usize,
    edge: usize,
    from: f64,
    to: f64,
}

#[derive(Clone, Debug)]
pub struct PieceOptions {
    /// Extra acceleration, m/s2: wind for a cape, for example.
    pub pull: Vec3,
    /// Multiplies the bending resistance of the drape.
    pub stiff: f64,
}
impl Default for PieceOptions {
    fn default() -> Self {
        PieceOptions { pull: Vec3::ZERO, stiff: 1.0 }
    }
}

#[derive(Clone, Debug)]
pub struct DrapeOptions {
    /// Side of the cloth triangles, meters.
    pub res: f64,
    /// Steps spent closing the seams, then steps hanging under gravity (1/60 s each).
    pub sew: usize,
    pub settle: usize,
    pub substeps: usize,
    pub gravity: f64,
    /// 0 limp silk, 1 board.
    pub bend: f64,
    pub friction: f64,
    /// Distance kept from the body.
    pub gap: f64,
    /// Keep folds of the cloth apart from each other.
    pub fold: bool,
}
impl Default for DrapeOptions {
    fn default() -> Self {
        DrapeOptions {
            res: 0.012,
            sew: 60,
            settle: 120,
            substeps: 10,
            gravity: 9.81,
            bend: 0.1,
            friction: 0.3,
            gap: 0.004,
            fold: false,
        }
    }
}

/// Lattice of body points for a panel: across `nu`, then down `nv` rows.
pub struct Draft {
    pub nu: usize,
    pub nv: usize,
    /// Where lengths are measured.
    pub measure: Vec<Vec3>,
    /// Where the piece belongs on the posed body, and where it starts.
    pub home: Vec<Vec3>,
    pub start: Vec<Vec3>,
    /// Outward direction, to know the right side of the cloth.
    pub out: Vec<Vec3>,
    /// Extra cloth across and down; 1 is exact.
    pub ease: [f64; 2],
}

/// Pins: vertices of a span follow points in space.
#[derive(Clone, Debug)]
struct Pin {
    span: Span,
    path: Option<Vec<Vec3>>,
    release: bool,
}

#[derive(Clone)]
pub struct Sewing {
    pieces: Vec<Piece>,
    seams: Vec<(Span, Span)>,
    pins: Vec<Pin>,
    body: solve::Collider,
    over: Vec<solve::Collider>,
}

fn finite(p: Vec3) -> bool {
    p.to_array().iter().all(|x| x.is_finite() && x.abs() < 100.0)
}

impl Sewing {
    /// `body` is the closed surface the clothes rest on.
    pub fn new(body: &Mesh) -> Result<Sewing> {
        Ok(Sewing {
            pieces: Vec::new(),
            seams: Vec::new(),
            pins: Vec::new(),
            body: solve::Collider::new(body, f64::MAX)?,
            over: Vec::new(),
        })
    }

    /// Clothes already draped that these ones go over.
    pub fn wear_over(&mut self, worn: &Draped) -> Result<()> {
        // A sheet has no inside: only push out what is just behind it.
        self.over.push(solve::Collider::new(&worn.surface(), 0.02)?);
        Ok(())
    }

    fn add(&mut self, piece: Piece) -> Result<()> {
        if self.pieces.iter().any(|p| p.name == piece.name) {
            return Err(format!("sewing: two pieces are named \"{}\"", piece.name));
        }
        if self.pieces.len() >= 200 {
            return Err("sewing: more than 200 pieces".into());
        }
        self.pieces.push(piece);
        Ok(())
    }

    /// Draft a piece from the body. Edges: top, bottom (left to right), left, right (down).
    pub fn panel(&mut self, name: &str, d: &Draft, o: &PieceOptions) -> Result<()> {
        let n = d.nu * d.nv;
        if !(2..=80).contains(&d.nu) || !(2..=80).contains(&d.nv) || [&d.measure, &d.home, &d.start, &d.out].iter().any(|l| l.len() != n) {
            return Err(format!("panel \"{name}\": a grid of 2 to 80 points each way expected"));
        }
        if !d.measure.iter().chain(&d.home).chain(&d.start).all(|p| finite(*p)) || d.ease.iter().any(|e| !(0.5..=4.0).contains(e)) {
            return Err(format!("panel \"{name}\": finite points and ease from 0.5 to 4 expected"));
        }
        let mut flat = flat::flatten(&d.measure, d.nu, d.nv);
        let at = |i: usize, j: usize| j * d.nu + i;
        // The right side of the cloth faces away from the body.
        let mut side = 0.0;
        for j in 0..d.nv - 1 {
            for i in 0..d.nu - 1 {
                let (p, q, r) = (d.start[at(i, j)], d.start[at(i + 1, j)], d.start[at(i, j + 1)]);
                side += (r - p).cross(q - p).dot(d.out[at(i, j)]);
            }
        }
        let mirror = if side < 0.0 { -1.0 } else { 1.0 };
        for p in &mut flat {
            *p = [p[0] * d.ease[0] * mirror, p[1] * d.ease[1]];
        }
        let row = |j: usize| (0..d.nu).map(|i| flat[at(i, j)]).collect::<Vec<_>>();
        let col = |i: usize| (0..d.nv).map(|j| flat[at(i, j)]).collect::<Vec<_>>();
        let ts = |n: usize| (0..n).map(|i| i as f64 / (n - 1) as f64).collect::<Vec<_>>();
        let edge = |name: &str, points: Vec<P2>, against: bool| Edge { name: name.into(), t: ts(points.len()), points, against };
        // Counterclockwise when left is on the left.
        let m = mirror < 0.0;
        let mut edges = vec![
            edge("left", col(0), m),
            edge("bottom", row(d.nv - 1), m),
            edge("right", col(d.nu - 1), !m),
            edge("top", row(0), !m),
        ];
        if m {
            edges.reverse();
        }
        let own = (0..n).map(|k| [(k % d.nu) as f64 / (d.nu - 1) as f64, (k / d.nu) as f64 / (d.nv - 1) as f64]).collect();
        self.add(Piece {
            name: name.into(),
            edges,
            holes: Vec::new(),
            lattice: Lattice { nu: d.nu, nv: d.nv, own, flat, world: d.start.clone(), home: d.home.clone() },
            pull: o.pull,
            stiff: o.stiff,
        })
    }

    /// A free piece: named edges in order around the outline, each starting where the one
    /// before ends, and the function that puts the flat cloth in space.
    pub fn piece<E: From<String>>(
        &mut self,
        name: &str,
        edges: &[(String, Vec<P2>)],
        holes: &[Vec<P2>],
        mut place: impl FnMut(P2) -> std::result::Result<Vec3, E>,
        o: &PieceOptions,
    ) -> std::result::Result<(), E> {
        let bad = |m: &str| E::from(format!("piece \"{name}\": {m}"));
        let all: Vec<P2> = edges.iter().flat_map(|e| e.1.iter().copied()).collect();
        if edges.is_empty() || edges.iter().any(|e| e.1.len() < 2) || all.iter().flatten().any(|x| !x.is_finite()) {
            return Err(bad("every edge needs at least two finite [x, y] points"));
        }
        for (k, e) in edges.iter().enumerate() {
            let next = &edges[(k + 1) % edges.len()];
            if len2(sub(*e.1.last().unwrap(), next.1[0])) > 1e-6 {
                return Err(bad(&format!("edge \"{}\" must start where \"{}\" ends", next.0, e.0)));
            }
        }
        let area: f64 = (0..all.len()).map(|i| cross2(all[i], all[(i + 1) % all.len()])).sum();
        if area.abs() < 1e-8 {
            return Err(bad("the outline has no area"));
        }
        let against = area < 0.0;
        let mut out: Vec<Edge> = edges
            .iter()
            .map(|(name, p)| {
                let mut run = vec![0.0];
                for w in p.windows(2) {
                    run.push(run.last().unwrap() + len2(sub(w[1], w[0])));
                }
                let total = run.last().unwrap().max(1e-12);
                Edge { name: name.clone(), points: p.clone(), t: run.iter().map(|x| x / total).collect(), against }
            })
            .collect();
        if against {
            out.reverse();
        }
        let lo = [0, 1].map(|k| all.iter().map(|p| p[k]).fold(f64::MAX, f64::min));
        let hi = [0, 1].map(|k| all.iter().map(|p| p[k]).fold(f64::MIN, f64::max));
        let (nu, nv) = (25, 25);
        let own: Vec<P2> = (0..nu * nv)
            .map(|k| [0, 1].map(|a| lo[a] + (hi[a] - lo[a]) * [(k % nu) as f64 / 24.0, 1.0 - (k / nu) as f64 / 24.0][a]))
            .collect();
        let world = own.iter().map(|&p| place(p)).collect::<std::result::Result<Vec<_>, E>>()?;
        if !world.iter().all(|p| finite(*p)) {
            return Err(bad("place must return finite positions"));
        }
        self.add(Piece {
            name: name.into(),
            edges: out,
            holes: holes.to_vec(),
            lattice: Lattice { nu, nv, flat: own.clone(), own, home: world.clone(), world },
            pull: o.pull,
            stiff: o.stiff,
        })
        .map_err(E::from)
    }

    fn span(&self, edge: &str, from: f64, to: f64) -> Result<Span> {
        let (p, e) = edge.split_once('.').ok_or_else(|| format!("sewing: write an edge as \"piece.edge\", not \"{edge}\""))?;
        let piece = self.pieces.iter().position(|x| x.name == p).ok_or_else(|| {
            format!("sewing: no piece \"{p}\"; pieces: {}", self.pieces.iter().map(|x| x.name.as_str()).collect::<Vec<_>>().join(", "))
        })?;
        let list = &self.pieces[piece].edges;
        let edge = list.iter().position(|x| x.name == e).ok_or_else(|| {
            format!("sewing: piece \"{p}\" has no edge \"{e}\"; edges: {}", list.iter().map(|x| x.name.as_str()).collect::<Vec<_>>().join(", "))
        })?;
        if !(0.0..=1.0).contains(&from) || !(0.0..=1.0).contains(&to) || (from - to).abs() < 1e-6 {
            return Err("sewing: a part of an edge goes from 0 to 1".into());
        }
        Ok(Span { piece, edge, from, to })
    }

    /// Join two edges, or parts of them. Lengths may differ: the longer side gathers.
    pub fn sew(&mut self, a: (&str, f64, f64), b: (&str, f64, f64)) -> Result<()> {
        let s = (self.span(a.0, a.1, a.2)?, self.span(b.0, b.1, b.2)?);
        self.seams.push(s);
        Ok(())
    }

    /// Hold part of an edge along `path`, or where it starts when there is none. With
    /// `release`, only while the seams close.
    pub fn pin(&mut self, a: (&str, f64, f64), path: Option<Vec<Vec3>>, release: bool) -> Result<()> {
        if path.as_ref().is_some_and(|p| p.len() < 2 || !p.iter().all(|q| finite(*q))) {
            return Err("sewing: a pin path needs at least two points".into());
        }
        let span = self.span(a.0, a.1, a.2)?;
        self.pins.push(Pin { span, path, release });
        Ok(())
    }

    /// Flat outlines, the paper pattern: piece name and one closed loop per contour.
    pub fn pattern(&self) -> Vec<(String, Vec<Vec<P2>>)> {
        self.pieces
            .iter()
            .map(|p| {
                let mut ring = Vec::new();
                for e in &p.edges {
                    let mut q = e.points.clone();
                    if e.against {
                        q.reverse();
                    }
                    q.pop();
                    ring.extend(q);
                }
                (p.name.clone(), [vec![ring], p.holes.clone()].concat())
            })
            .collect()
    }

    /// Mesh the pieces, close the seams around the body and let the cloth hang.
    pub fn drape(&self, o: &DrapeOptions) -> Result<Draped> {
        let unit = |x: f64| (0.0..=1.0).contains(&x);
        if self.pieces.is_empty() {
            return Err("sewing: add a piece first".into());
        }
        if !(0.003..=0.1).contains(&o.res) || o.sew + o.settle > 2000 || !(1..=60).contains(&o.substeps) {
            return Err("drape: res 0.003 to 0.1, up to 2000 steps and 1 to 60 substeps expected".into());
        }
        if !unit(o.bend) || !unit(o.friction) || !(0.0..=0.1).contains(&o.gap) || !(0.0..=100.0).contains(&o.gravity) {
            return Err("drape: bend and friction 0 to 1, gap 0 to 0.1, gravity 0 to 100 expected".into());
        }
        let (cloth, seams, spans) = self.cut(o)?;
        let mut pins = BTreeMap::new();
        for p in &self.pins {
            let ids = spans(&p.span)?;
            for (k, &i) in ids.iter().enumerate() {
                let at = match &p.path {
                    Some(path) => {
                        let x = k as f64 / (ids.len() - 1).max(1) as f64 * (path.len() - 1) as f64;
                        let j = (x as usize).min(path.len() - 2);
                        path[j] + (path[j + 1] - path[j]) * (x - j as f64)
                    }
                    None => cloth.home[i],
                };
                pins.insert(i, (at, p.release));
            }
        }
        let colliders: Vec<_> = std::iter::once(&self.body).chain(&self.over).collect();
        solve::run(cloth, &seams, &pins, &colliders, o)
    }

    #[allow(clippy::type_complexity)]
    fn cut(&self, o: &DrapeOptions) -> Result<(wear::Cloth, Vec<(usize, usize)>, impl Fn(&Span) -> Result<Vec<usize>>)> {
        // Every edge is divided where a seam or a pin starts or ends.
        let mut stops: HashMap<(usize, usize), Vec<f64>> = HashMap::new();
        for s in self.seams.iter().flat_map(|s| [&s.0, &s.1]).chain(self.pins.iter().map(|p| &p.span)) {
            stops.entry((s.piece, s.edge)).or_default().extend([s.from, s.to]);
        }
        for list in stops.values_mut() {
            list.extend([0.0, 1.0]);
            list.sort_by(f64::total_cmp);
            list.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        }
        let whole = vec![0.0, 1.0];
        let marks = |p: usize, e: usize| stops.get(&(p, e)).unwrap_or(&whole);
        // Both sides of a seam get the same number of stitches.
        let mut count: HashMap<(usize, usize, usize), usize> = HashMap::new();
        for (p, piece) in self.pieces.iter().enumerate() {
            for (e, edge) in piece.edges.iter().enumerate() {
                for (k, w) in marks(p, e).windows(2).enumerate() {
                    let n = (flat::length(edge, w[0], w[1]) / o.res).round().max(1.0) as usize;
                    count.insert((p, e, k), n);
                }
            }
        }
        let slot = |s: &Span| -> Option<usize> {
            let (a, b) = (s.from.min(s.to), s.from.max(s.to));
            marks(s.piece, s.edge).windows(2).position(|w| (w[0] - a).abs() < 1e-6 && (w[1] - b).abs() < 1e-6)
        };
        let label = |s: &Span| format!("{}.{}", self.pieces[s.piece].name, self.pieces[s.piece].edges[s.edge].name);
        for _ in 0..8 {
            for (a, b) in &self.seams {
                let find = |s: &Span| slot(s).ok_or_else(|| format!("sewing: seams or pins overlap on {}", label(s)));
                let (i, j) = ((a.piece, a.edge, find(a)?), (b.piece, b.edge, find(b)?));
                let n = count[&i].max(count[&j]);
                count.insert(i, n);
                count.insert(j, n);
            }
        }
        let mut cloth = wear::Cloth::default();
        // Vertex of each stop interval, in the direction the script uses.
        let mut runs: HashMap<(usize, usize, usize), Vec<usize>> = HashMap::new();
        for (p, piece) in self.pieces.iter().enumerate() {
            let base = cloth.flat.len();
            let mut ring: Vec<P2> = Vec::new();
            let mut places = Vec::new();
            for (e, edge) in piece.edges.iter().enumerate() {
                let m = marks(p, e);
                let mut order: Vec<usize> = (0..m.len() - 1).collect();
                if edge.against {
                    order.reverse();
                }
                for k in order {
                    let n = count[&(p, e, k)];
                    let mut q = flat::sample(edge, m[k], m[k + 1], n);
                    if edge.against {
                        q.reverse();
                    }
                    places.push(((p, e, k), ring.len(), n, edge.against));
                    ring.extend(&q[..n]);
                }
            }
            let total = ring.len();
            for (key, from, n, against) in places {
                let mut ids: Vec<usize> = (from..=from + n).map(|i| base + i % total).collect();
                if against {
                    ids.reverse();
                }
                runs.insert(key, ids);
            }
            let mut loops = vec![ring];
            for h in &piece.holes {
                loops.push(flat::resample(h, o.res * 0.8));
            }
            let (points, faces) = flat::mesh(&loops, o.res).map_err(|e| format!("piece \"{}\": {e}", piece.name))?;
            for &q in &points {
                let (start, home) = piece.lattice.flat_to_space(q);
                cloth.start.push(start);
                cloth.home.push(home);
            }
            cloth.piece.extend(faces.iter().map(|_| p));
            cloth.faces.extend(faces.iter().map(|t| t.map(|i| i + base)));
            cloth.owner.extend(points.iter().map(|_| p));
            cloth.flat.extend(points);
            if cloth.flat.len() > 60_000 {
                return Err("drape: more than 60 000 cloth points; raise res".into());
            }
        }
        cloth.pieces = self.pieces.clone();
        cloth.runs = BTreeMap::new();
        for (p, piece) in self.pieces.iter().enumerate() {
            for (e, edge) in piece.edges.iter().enumerate() {
                let mut ids: Vec<usize> = Vec::new();
                for k in 0..marks(p, e).len() - 1 {
                    let r = &runs[&(p, e, k)];
                    ids.extend(&r[(k > 0) as usize..]);
                }
                cloth.runs.insert(format!("{}.{}", piece.name, edge.name), ids);
            }
        }
        let slots: HashMap<(usize, usize), Vec<f64>> = stops.clone();
        let spans = move |s: &Span| -> Result<Vec<usize>> {
            // A span can cover several intervals, for pins over a sewn edge.
            let whole = vec![0.0, 1.0];
            let m = slots.get(&(s.piece, s.edge)).unwrap_or(&whole);
            let (a, b) = (s.from.min(s.to), s.from.max(s.to));
            let mut ids: Vec<usize> = Vec::new();
            for (k, w) in m.windows(2).enumerate() {
                if w[0] > a - 1e-6 && w[1] < b + 1e-6 {
                    let r = &runs[&(s.piece, s.edge, k)];
                    ids.extend(&r[(!ids.is_empty()) as usize..]);
                }
            }
            if s.from > s.to {
                ids.reverse();
            }
            Ok(ids)
        };
        let mut pairs = Vec::new();
        for (a, b) in &self.seams {
            pairs.extend(spans(a)?.into_iter().zip(spans(b)?).filter(|(i, j)| i != j));
        }
        Ok((cloth, pairs, spans))
    }
}

pub(crate) fn bvh(m: &Mesh) -> Result<Bvh> {
    Bvh::new(m)
}

#[cfg(test)]
mod tests;
