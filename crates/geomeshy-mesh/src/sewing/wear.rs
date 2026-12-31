//! Draped clothes: points and paths for trims, and the finished mesh.
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use super::{mix2, solve::Collider, weights, DrapeOptions, Piece, P2};
use crate::{Mesh, Vec3};

type Result<T> = std::result::Result<T, String>;

/// Meshed pieces, before and after the simulation.
#[derive(Clone, Debug, Default)]
pub struct Cloth {
    pub(crate) flat: Vec<P2>,
    pub(crate) owner: Vec<usize>,
    pub(crate) start: Vec<Vec3>,
    pub(crate) home: Vec<Vec3>,
    pub(crate) faces: Vec<[usize; 3]>,
    /// Piece of each face.
    pub(crate) piece: Vec<usize>,
    pub(crate) pieces: Vec<Piece>,
    /// "piece.edge" to its vertices, in the direction the script uses.
    pub(crate) runs: BTreeMap<String, Vec<usize>>,
}

/// Clothes on the body. Copies share the same data.
#[derive(Clone, Debug)]
pub struct Draped(Arc<Worn>);

impl std::ops::Deref for Draped {
    type Target = Worn;
    fn deref(&self) -> &Worn {
        &self.0
    }
}

/// How clothes were draped, to go on from there.
#[derive(Clone, Debug)]
pub(crate) struct Made {
    pub body: Arc<Collider>,
    /// Clothes below, and their surface.
    pub over: Vec<(Draped, Arc<Collider>)>,
    pub pins: BTreeMap<usize, (Vec3, bool)>,
    pub options: DrapeOptions,
}

#[derive(Debug)]
pub struct Worn {
    pub(crate) cloth: Cloth,
    pub(crate) p: Vec<Vec3>,
    pub(crate) root: Vec<usize>,
    pub(crate) made: Made,
    normals: Vec<Vec3>,
    /// Largest and mean stretch, widest open seam (m), mean speed (m/s) at the end.
    pub quality: [f64; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub point: Vec3,
    pub normal: Vec3,
}

pub struct SheetOptions {
    /// The body side stays; thickness grows outward. 0 gives an open sheet.
    pub thickness: f64,
    /// Loop subdivisions of the simulated mesh.
    pub refine: usize,
}

/// Finished surface: one color key per vertex.
pub struct Sheet<C> {
    pub v: Vec<Vec3>,
    pub c: Vec<C>,
    pub f: Vec<[u32; 3]>,
}

#[derive(Clone, Copy)]
struct Face {
    v: [usize; 3],
    piece: usize,
    flat: [P2; 3],
}

fn normals(p: &[Vec3], faces: impl Iterator<Item = [usize; 3]>) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; p.len()];
    for t in faces {
        let [a, b, c] = t.map(|i| p[i]);
        let x = (b - a).cross(c - a);
        t.iter().for_each(|&i| n[i] += x);
    }
    n.into_iter().map(|x| if x.length() > 1e-20 { x.normalize() } else { Vec3::new(0.0, 1.0, 0.0) }).collect()
}

/// One Loop subdivision; borders follow their own curve.
fn refine(p: &mut Vec<Vec3>, faces: &mut Vec<Face>) {
    let mut edges: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for f in faces.iter() {
        for k in 0..3 {
            let (a, b) = (f.v[k], f.v[(k + 1) % 3]);
            edges.entry((a.min(b), a.max(b))).or_default().push(f.v[(k + 2) % 3]);
        }
    }
    let mut ring: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut rim: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (&(a, b), c) in &edges {
        ring.entry(a).or_default().push(b);
        ring.entry(b).or_default().push(a);
        if c.len() != 2 {
            rim.entry(a).or_default().push(b);
            rim.entry(b).or_default().push(a);
        }
    }
    let old = p.clone();
    for (&i, near) in &ring {
        let sum = |l: &[usize]| l.iter().fold(Vec3::ZERO, |s, &j| s + old[j]);
        p[i] = match rim.get(&i) {
            Some(l) if l.len() == 2 => old[i] * 0.75 + sum(l) * 0.125,
            Some(_) => old[i],
            None => {
                let k = near.len() as f64;
                let c = 3.0 / 8.0 + (std::f64::consts::TAU / k).cos() / 4.0;
                let b = (5.0 / 8.0 - c * c) / k;
                old[i] * (1.0 - k * b) + sum(near) * b
            }
        };
    }
    let mut mid = HashMap::new();
    for (&(a, b), c) in &edges {
        mid.insert((a, b), p.len());
        p.push(match c[..] {
            [c, d] => (old[a] + old[b]) * 0.375 + (old[c] + old[d]) * 0.125,
            _ => (old[a] + old[b]) * 0.5,
        });
    }
    *faces = faces
        .iter()
        .flat_map(|f| {
            let m = [0, 1, 2].map(|k| mid[&(f.v[k].min(f.v[(k + 1) % 3]), f.v[k].max(f.v[(k + 1) % 3]))]);
            let q = [0, 1, 2].map(|k| mix2(f.flat[k], f.flat[(k + 1) % 3], 0.5));
            let make = |v, flat| Face { v, piece: f.piece, flat };
            [
                make([f.v[0], m[0], m[2]], [f.flat[0], q[0], q[2]]),
                make([f.v[1], m[1], m[0]], [f.flat[1], q[1], q[0]]),
                make([f.v[2], m[2], m[1]], [f.flat[2], q[2], q[1]]),
                make(m, q),
            ]
        })
        .collect();
}

impl Draped {
    pub(crate) fn new(cloth: Cloth, p: Vec<Vec3>, root: Vec<usize>, quality: [f64; 4], made: Made) -> Draped {
        let n = normals(&p, cloth.faces.iter().map(|t| t.map(|i| root[i])));
        let normals = root.iter().map(|&r| n[r]).collect();
        Draped(Arc::new(Worn { cloth, p, root, made, normals, quality }))
    }
}

impl Draped {
    /// The same finished cloth, not an equal one.
    pub(crate) fn is(&self, other: &Draped) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Worn {
    pub fn vertex_count(&self) -> usize {
        self.p.len()
    }
    pub fn piece_names(&self) -> Vec<&str> {
        self.cloth.pieces.iter().map(|p| p.name.as_str()).collect()
    }

    /// All pieces as one sheet, seams joined.
    pub fn surface(&self) -> Mesh {
        let f = self.cloth.faces.iter().map(|t| t.map(|i| self.root[i] as u32)).filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]);
        Mesh::new(self.p.clone(), f.collect(), [1.0; 3])
    }

    /// The flat pieces where the drape started, before any seam closed.
    pub fn arranged(&self) -> Mesh {
        let f = self.cloth.faces.iter().map(|t| t.map(|i| i as u32)).collect();
        Mesh::new(self.cloth.start.clone(), f, [1.0; 3])
    }

    fn index(&self, piece: &str) -> Result<usize> {
        self.cloth.pieces.iter().position(|p| p.name == piece).ok_or_else(|| {
            format!("sewing: no piece \"{piece}\"; pieces: {}", self.piece_names().join(", "))
        })
    }

    /// A place on a piece, in the piece's own coordinates, `lift` meters above the cloth.
    pub fn at(&self, piece: &str, q: P2, lift: f64) -> Result<Spot> {
        let i = self.index(piece)?;
        let flat = self.cloth.pieces[i].lattice.own_to_flat(q);
        let mut best = (f64::MIN, [0; 3], [0.0; 3]);
        for (t, _) in self.cloth.faces.iter().zip(&self.cloth.piece).filter(|x| *x.1 == i) {
            if let Some(w) = weights(flat, t.map(|k| self.cloth.flat[k])) {
                let low = w[0].min(w[1]).min(w[2]);
                if low > best.0 {
                    best = (low, *t, w);
                }
            }
        }
        // Outside the cloth: stay on its border.
        let w = best.2.map(|x| x.max(0.0));
        let sum = w[0] + w[1] + w[2];
        let mix = |l: &[Vec3]| (0..3).fold(Vec3::ZERO, |s, k| s + l[best.1[k]] * (w[k] / sum));
        let normal = mix(&self.normals).normalize();
        Ok(Spot { point: mix(&self.p) + normal * lift, normal })
    }

    /// Draped line of an edge, "piece.edge".
    pub fn edge(&self, name: &str, lift: f64) -> Result<Vec<Spot>> {
        let ids = self.cloth.runs.get(name).ok_or_else(|| {
            format!("sewing: no edge \"{name}\"; edges: {}", self.cloth.runs.keys().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))
        })?;
        Ok(ids.iter().map(|&i| Spot { point: self.p[i] + self.normals[i] * lift, normal: self.normals[i] }).collect())
    }

    /// Finished cloth of some pieces. `band` splits the triangles where it crosses whole
    /// numbers, for crisp prints; `paint` colors a point of one band. Both get the piece name
    /// and its own coordinates; `paint` also gets the band and false on the lining.
    pub fn sheet<C: Copy, E: From<String>>(
        &self,
        pieces: &[String],
        o: &SheetOptions,
        mut band: Option<impl FnMut(&str, P2) -> std::result::Result<f64, E>>,
        mut paint: impl FnMut(&str, P2, i64, bool) -> std::result::Result<C, E>,
    ) -> std::result::Result<Sheet<C>, E> {
        if o.refine > 3 || !(0.0..=0.1).contains(&o.thickness) {
            return Err(E::from("cloth: refine 0 to 3 and thickness 0 to 0.1 expected".into()));
        }
        let chosen = if pieces.is_empty() {
            (0..self.cloth.pieces.len()).collect::<Vec<_>>()
        } else {
            pieces.iter().map(|n| self.index(n)).collect::<Result<Vec<_>>>().map_err(E::from)?
        };
        let mut p = self.p.clone();
        let mut faces: Vec<Face> = self
            .cloth
            .faces
            .iter()
            .zip(&self.cloth.piece)
            .filter(|x| chosen.contains(x.1))
            .map(|(t, &piece)| Face { v: t.map(|i| self.root[i]), piece, flat: t.map(|i| self.cloth.flat[i]) })
            .filter(|f| f.v[0] != f.v[1] && f.v[1] != f.v[2] && f.v[2] != f.v[0])
            .collect();
        for _ in 0..o.refine {
            refine(&mut p, &mut faces);
        }
        let mut nrm = normals(&p, faces.iter().map(|f| f.v));
        let key = |f: &Face, k: usize| (f.v[k], f.piece, f.flat[k].map(|x| (x * 1e7).round() as i64));
        let mut own: HashMap<_, P2> = HashMap::new();
        let name = |f: &Face| self.cloth.pieces[f.piece].name.as_str();
        for f in &faces {
            for k in 0..3 {
                own.entry(key(f, k)).or_insert_with(|| self.cloth.pieces[f.piece].lattice.flat_to_own(f.flat[k]));
            }
        }
        // Polygons of one band: corners are (vertex, own coordinates).
        let mut polys: Vec<(usize, i64, Vec<(usize, P2)>)> = Vec::new();
        let mut value: HashMap<_, f64> = HashMap::new();
        let mut split: HashMap<(usize, usize, i64), usize> = HashMap::new();
        for f in &faces {
            let corner = [0, 1, 2].map(|k| (f.v[k], own[&key(f, k)]));
            let Some(band) = band.as_mut() else {
                polys.push((f.piece, 0, corner.to_vec()));
                continue;
            };
            let mut b = [0.0; 3];
            for k in 0..3 {
                let id = key(f, k);
                b[k] = match value.get(&id) {
                    Some(x) => *x,
                    None => {
                        let mut x = band(name(f), corner[k].1)?;
                        if !x.is_finite() || x.abs() > 1000.0 {
                            return Err(E::from("cloth: band must return numbers from -1000 to 1000".into()));
                        }
                        if (x - x.round()).abs() < 1e-6 {
                            x = x.round() + 1e-6;
                        }
                        value.insert(id, x);
                        x
                    }
                };
            }
            let (lo, hi) = (b.iter().fold(f64::MAX, |a, &x| a.min(x)).floor(), b.iter().fold(f64::MIN, |a, &x| a.max(x)).floor());
            let mut rest: Vec<(usize, P2, f64)> = (0..3).map(|k| (corner[k].0, corner[k].1, b[k])).collect();
            let mut level = lo;
            while level < hi {
                let cut = level + 1.0;
                let (mut under, mut over) = (Vec::new(), Vec::new());
                for k in 0..rest.len() {
                    let (a, c) = (rest[k], rest[(k + 1) % rest.len()]);
                    if a.2 <= cut {
                        under.push(a);
                    }
                    if a.2 >= cut {
                        over.push(a);
                    }
                    if (a.2 < cut && c.2 > cut) || (a.2 > cut && c.2 < cut) {
                        let s = (cut - a.2) / (c.2 - a.2);
                        // Pieces that meet at a seam share the point when their prints agree.
                        let place = if a.0 < c.0 { s } else { 1.0 - s };
                        let id = *split.entry((a.0.min(c.0), a.0.max(c.0), (place * 1e4).round() as i64)).or_insert_with(|| {
                            p.push(p[a.0] + (p[c.0] - p[a.0]) * s);
                            nrm.push((nrm[a.0] + (nrm[c.0] - nrm[a.0]) * s).normalize());
                            p.len() - 1
                        });
                        let q = (id, mix2(a.1, c.1, s), cut);
                        under.push(q);
                        over.push(q);
                    }
                }
                if under.len() > 2 {
                    polys.push((f.piece, level as i64, under.iter().map(|x| (x.0, x.1)).collect()));
                }
                rest = over;
                level = cut;
            }
            if rest.len() > 2 {
                polys.push((f.piece, level as i64, rest.iter().map(|x| (x.0, x.1)).collect()));
            }
        }
        let thick = o.thickness > 0.0;
        let mut out = Sheet { v: Vec::new(), c: Vec::new(), f: Vec::new() };
        let mut ids: HashMap<(usize, usize, i64, bool, [i64; 2]), u32> = HashMap::new();
        // Border edges of the whole cloth, not of a band or a piece.
        let mut sides: HashMap<(usize, usize), i32> = HashMap::new();
        for (_, _, c) in &polys {
            for k in 0..c.len() {
                *sides.entry((c[k].0, c[(k + 1) % c.len()].0)).or_default() += 1;
            }
        }
        for (piece, level, c) in &polys {
            let title = self.cloth.pieces[*piece].name.as_str();
            let mut ring = [Vec::new(), Vec::new()];
            for (side, list) in ring.iter_mut().enumerate().take(1 + thick as usize) {
                for &(i, q) in c {
                    let tag = (i, *piece, *level, side == 0, q.map(|x| (x * 1e6).round() as i64));
                    let id = match ids.get(&tag) {
                        Some(&x) => x,
                        None => {
                            out.c.push(paint(title, q, *level, side == 0)?);
                            out.v.push(p[i] + nrm[i] * if side == 0 { o.thickness } else { 0.0 });
                            ids.insert(tag, out.v.len() as u32 - 1);
                            out.v.len() as u32 - 1
                        }
                    };
                    list.push(id);
                }
            }
            for k in 1..c.len() - 1 {
                out.f.push([ring[0][0], ring[0][k], ring[0][k + 1]]);
                if thick {
                    out.f.push([ring[1][0], ring[1][k + 1], ring[1][k]]);
                }
            }
            for k in 0..c.len() {
                let j = (k + 1) % c.len();
                if thick && !sides.contains_key(&(c[j].0, c[k].0)) {
                    out.f.push([ring[0][k], ring[1][k], ring[1][j]]);
                    out.f.push([ring[0][k], ring[1][j], ring[0][j]]);
                }
            }
        }
        Ok(out)
    }
}
