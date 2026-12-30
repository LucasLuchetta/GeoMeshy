//! Triangulation, ambient occlusion and per-corner normals.
use std::collections::HashMap;

use geomeshy_core::{Rgb, Vec3};
use geomeshy_mesh::{hidden, spatial::Bvh, Mesh};

use crate::{polygon, Finish, HiddenOptions, Object, Result};

/// A finished object, ready to export.
#[derive(Clone, Debug)]
pub struct Baked {
    pub name: String,
    pub v: Vec<Vec3>,
    /// Linear color per vertex, occlusion included.
    pub c: Vec<Rgb>,
    /// Linear color per vertex before occlusion, for texture baking.
    pub albedo: Vec<Rgb>,
    pub f: Vec<[u32; 3]>,
    pub mat: Vec<u16>,
    /// Unit normal for each triangle corner.
    pub n: Vec<[Vec3; 3]>,
    pub mats: Vec<String>,
    /// Node position in the scene.
    pub place: Vec3,
    /// Settings the object was finished with.
    pub finish: Finish,
    /// Vertex of the object behind each vertex.
    pub source: Vec<u32>,
    /// Hidden triangles dropped by [`Baked::remove_hidden`].
    pub removed: usize,
    /// Inward shells found before removal opened them.
    inverted: Vec<String>,
}

impl Baked {
    /// Drop triangles nobody can see. Colors and normals of the rest do not change.
    pub fn remove_hidden(&mut self, o: &HiddenOptions) -> Result<()> {
        let hidden = hidden::hidden_faces(&Mesh::new(self.v.clone(), self.f.clone(), [1.0; 3]), o)
            .map_err(|e| format!("object \"{}\": {e}", self.name))?;
        self.inverted = self.audit().inverted;
        if hidden.len() == self.f.len() {
            return Err(format!("object \"{}\": no face is visible; check the ground height", self.name));
        }
        let mut keep = vec![true; self.f.len()];
        hidden.iter().for_each(|&f| keep[f] = false);
        fn pick<T: Copy>(v: &[T], keep: &[bool]) -> Vec<T> {
            v.iter().zip(keep).filter(|(_, k)| **k).map(|(x, _)| *x).collect()
        }
        (self.f, self.mat, self.n) = (pick(&self.f, &keep), pick(&self.mat, &keep), pick(&self.n, &keep));
        let mut used = vec![false; self.v.len()];
        self.f.iter().flatten().for_each(|&i| used[i as usize] = true);
        let mut next = 0;
        let slot: Vec<u32> = used.iter().map(|&u| { let i = next; next += u32::from(u); i }).collect();
        self.f.iter_mut().flatten().for_each(|i| *i = slot[*i as usize]);
        (self.v, self.c, self.albedo) = (pick(&self.v, &used), pick(&self.c, &used), pick(&self.albedo, &used));
        self.source = pick(&self.source, &used);
        self.removed += hidden.len();
        Ok(())
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut it = self.f.iter().flatten().map(|&i| self.v[i as usize]);
        let first = it.next().unwrap_or(Vec3::ZERO);
        it.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p)))
    }
}

pub fn to_linear(x: f64) -> f64 {
    if x > 0.04045 {
        ((x + 0.055) / 1.055).powf(2.4)
    } else {
        x / 12.92
    }
}

pub fn to_srgb(x: f64) -> f64 {
    if x > 0.0031308 {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    } else {
        x * 12.92
    }
}

fn angle(a: Vec3, b: Vec3) -> f64 {
    let d = a.length() * b.length();
    if d <= 1e-24 {
        return 0.0;
    }
    (a.dot(b) / d).clamp(-1.0, 1.0).acos()
}

/// Finish several objects at once.
pub fn bake_all(objects: &[Object]) -> Result<Vec<Baked>> {
    if objects.is_empty() {
        return Err("no objects to export".into());
    }
    let mut seen = std::collections::HashSet::new();
    for o in objects {
        if !seen.insert(&o.name) {
            return Err(format!("two objects are named \"{}\"", o.name));
        }
    }
    objects.iter().map(bake).collect()
}

pub fn bake(o: &Object) -> Result<Baked> {
    let mut f: Vec<[u32; 3]> = Vec::with_capacity(o.triangles());
    let (mut mat, mut flat) = (Vec::new(), Vec::new());
    let mut ring = Vec::new();
    for face in &o.f {
        ring.clear();
        ring.extend(face.v.iter().map(|&i| o.v[i as usize]));
        for t in polygon::triangulate(&ring) {
            let [a, b, c] = t.map(|i| ring[i]);
            // Collapsed corners are normal in lofted parts and draw nothing.
            if (b - a).cross(c - a).length() <= 1e-12 {
                continue;
            }
            f.push(t.map(|i| face.v[i]));
            mat.push(face.mat);
            flat.push(face.flat);
        }
    }
    if f.is_empty() {
        return Err(format!("object \"{}\" has no visible faces", o.name));
    }

    let fnrm: Vec<Vec3> = f
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| o.v[i as usize]);
            (b - a).cross(c - a).normalize()
        })
        .collect();
    let corner = |t: usize, k: usize| {
        let p = f[t].map(|i| o.v[i as usize]);
        angle(p[(k + 1) % 3] - p[k], p[(k + 2) % 3] - p[k])
    };
    let mut vnrm = vec![Vec3::ZERO; o.v.len()];
    for (t, tri) in f.iter().enumerate() {
        for k in 0..3 {
            vnrm[tri[k] as usize] += fnrm[t] * corner(t, k);
        }
    }
    vnrm.iter_mut().for_each(|n| *n = n.normalize());

    let albedo: Vec<Rgb> = o.c.iter().map(|c| c.map(to_linear)).collect();
    let mut c = albedo.clone();
    if o.finish.ao > 0.0 && o.finish.rays > 0 {
        occlude(o, &f, &mat, &vnrm, &mut c)?;
    }
    let n = corner_normals(&f, &flat, &fnrm, o.finish.sharp_angle, o.v.len(), corner);
    let mut out = Baked {
        name: o.name.clone(),
        v: o.v.clone(),
        c,
        albedo,
        f,
        mat,
        n,
        mats: o.mats.clone(),
        place: o.place,
        finish: o.finish.clone(),
        source: (0..o.v.len() as u32).collect(),
        removed: 0,
        inverted: Vec::new(),
    };
    if let Some(h) = &o.finish.hidden {
        out.remove_hidden(h)?;
    }
    Ok(out)
}

/// Cosine-weighted ray-cast occlusion, multiplied into the linear vertex colors.
fn occlude(o: &Object, f: &[[u32; 3]], mat: &[u16], vnrm: &[Vec3], c: &mut [Rgb]) -> Result<()> {
    let s = &o.finish;
    let bvh = Bvh::new(&Mesh::new(o.v.clone(), f.to_vec(), [1.0; 3]))
        .map_err(|e| format!("object \"{}\": {e}", o.name))?;
    // Direction for the cosine weight, and the same one normalized to the last bit.
    let dirs: Vec<(Vec3, Vec3)> = (0..s.rays)
        .map(|i| {
            let y = 1.0 - 2.0 * (i as f64 + 0.5) / s.rays as f64;
            let (a, q) = (i as f64 * 2.399963, (1.0 - y * y).sqrt());
            let d = Vec3::new(a.cos() * q, y, a.sin() * q);
            (d, d / d.length())
        })
        .collect();
    let scale: Vec<f64> = o
        .mats
        .iter()
        .map(|m| s.ao_scale.iter().find(|x| &x.0 == m).map_or(1.0, |x| x.1))
        .collect();
    let mut strength = vec![None; o.v.len()];
    for (t, &m) in f.iter().zip(mat) {
        for &i in t {
            strength[i as usize].get_or_insert(s.ao * scale[m as usize]);
        }
    }
    let shade = |i: usize| -> f64 {
        let (Some(k), n) = (strength[i], vnrm[i]) else {
            return 1.0;
        };
        let from = o.v[i] + n * (s.ao_distance * 0.012);
        let (mut hit, mut tot) = (0.0, 0.0);
        for (d, unit) in &dirs {
            let w = d.dot(n);
            if w <= 0.05 {
                continue;
            }
            tot += w;
            if let Some(x) = bvh.first_hit(from, *unit, s.ao_distance) {
                hit += w * (1.0 - x / s.ao_distance);
            } else if let Some(g) = s.ground {
                if d.y < 0.0 && (from.y - g) / -d.y < s.ao_distance {
                    hit += w * 0.7;
                }
            }
        }
        (1.0 - k * (hit / f64::max(tot, 1e-6) * 1.25).min(1.0)).max(0.0)
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    // Small chunks from a shared queue: dense areas cost far more than open ones.
    const CHUNK: usize = 256;
    let queue = std::sync::Mutex::new(c.chunks_mut(CHUNK).enumerate());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let Some((j, part)) = queue.lock().ok().and_then(|mut q| q.next()) else {
                    break;
                };
                for (i, col) in part.iter_mut().enumerate() {
                    let k = shade(j * CHUNK + i);
                    *col = col.map(|x| x * k);
                }
            });
        }
    });
    Ok(())
}

/// Smooth normals inside each fan of triangles not separated by a sharp edge.
fn corner_normals(
    f: &[[u32; 3]],
    flat: &[bool],
    fnrm: &[Vec3],
    sharp: f64,
    verts: usize,
    corner: impl Fn(usize, usize) -> f64,
) -> Vec<[Vec3; 3]> {
    let limit = sharp.clamp(0.0, 180.0).to_radians().cos();
    let mut edges: HashMap<(u32, u32), Vec<usize>> = HashMap::with_capacity(f.len() * 2);
    let mut around: Vec<Vec<(usize, usize)>> = vec![Vec::new(); verts];
    for (t, tri) in f.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (tri[k], tri[(k + 1) % 3]);
            edges.entry((a.min(b), a.max(b))).or_default().push(t);
            around[a as usize].push((t, k));
        }
    }
    let soft = |a: u32, b: u32| {
        edges.get(&(a.min(b), a.max(b))).and_then(|e| match e[..] {
            [x, y] if !flat[x] && !flat[y] && fnrm[x].dot(fnrm[y]) >= limit => Some((x, y)),
            _ => None,
        })
    };
    let mut out: Vec<[Vec3; 3]> = fnrm.iter().map(|n| [*n; 3]).collect();
    for (vi, fan) in around.iter().enumerate() {
        let mut group = vec![usize::MAX; fan.len()];
        for s in 0..fan.len() {
            if group[s] != usize::MAX {
                continue;
            }
            group[s] = s;
            let (mut stack, mut sum) = (vec![s], Vec3::ZERO);
            while let Some(q) = stack.pop() {
                let (t, k) = fan[q];
                sum += fnrm[t] * corner(t, k);
                for other in [f[t][(k + 1) % 3], f[t][(k + 2) % 3]] {
                    let Some((x, y)) = soft(vi as u32, other) else {
                        continue;
                    };
                    let nb = if x == t { y } else { x };
                    if let Some(j) = fan.iter().position(|c| c.0 == nb) {
                        if group[j] == usize::MAX {
                            group[j] = s;
                            stack.push(j);
                        }
                    }
                }
            }
            if sum.length() > 1e-12 {
                let n = sum.normalize();
                for (j, &(t, k)) in fan.iter().enumerate() {
                    if group[j] == s {
                        out[t][k] = n;
                    }
                }
            }
        }
    }
    out
}

/// Problems a renderer hides but a game engine shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Audit {
    pub triangles: usize,
    pub open_edges: usize,
    /// Materials of closed shells whose faces look inward (invisible with culling).
    pub inverted: Vec<String>,
}

impl Baked {
    pub fn audit(&self) -> Audit {
        fn root(p: &mut [u32], mut i: u32) -> u32 {
            while p[i as usize] != i {
                p[i as usize] = p[p[i as usize] as usize];
                i = p[i as usize];
            }
            i
        }
        let mut parent: Vec<u32> = (0..self.v.len() as u32).collect();
        let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
        for t in &self.f {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *edges.entry((a.min(b), a.max(b))).or_default() += 1;
                let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
                parent[ra as usize] = rb;
            }
        }
        // Per shell: volume about its first vertex, open flag, material.
        let mut shells: HashMap<u32, (f64, bool, u16, Vec3)> = HashMap::new();
        let mut open_edges = 0;
        for (t, m) in self.f.iter().zip(&self.mat) {
            let [a, b, c] = t.map(|i| self.v[i as usize]);
            let s = shells
                .entry(root(&mut parent, t[0]))
                .or_insert((0.0, false, *m, a));
            s.0 += (a - s.3).dot((b - s.3).cross(c - s.3)) / 6.0;
        }
        for ((a, _), n) in &edges {
            if *n == 1 {
                open_edges += 1;
                if let Some(s) = shells.get_mut(&root(&mut parent, *a)) {
                    s.1 = true;
                }
            }
        }
        let mut inverted: Vec<String> = shells
            .values()
            .filter(|s| !s.1 && s.0 < -1e-12)
            .map(|s| self.mats[s.2 as usize].clone())
            .collect();
        if self.removed > 0 {
            inverted.clone_from(&self.inverted);
        }
        inverted.sort();
        Audit {
            triangles: self.f.len(),
            open_edges,
            inverted,
        }
    }
}
