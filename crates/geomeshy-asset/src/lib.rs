//! Game asset objects: polygon parts with **named material slots** and vertex colors.
//!
//! A [`crate::Object`] is one node of the exported GLB. Every part added to it names a
//! material; the exporter writes one primitive per material, so an engine can bind its
//! own shaders by name. [`bake`] triangulates, computes ray-cast ambient occlusion into
//! the vertex colors and splits normals by angle.
//!
//! Colors are sRGB while modeling and linear once baked, as glTF expects.

use geomeshy_core::{Mat3, Rgb, Rng, Vec3};
use geomeshy_mesh::{Group, Mesh};
pub use geomeshy_mesh::hidden::HiddenOptions;

mod bake;
mod glb;
pub mod noise;
mod parts;
mod polygon;
mod surface;

pub use bake::{bake, bake_all, to_linear, to_srgb, Baked};
pub use glb::{to_glb, Material};
pub use parts::*;
pub use surface::{facing, smooth_path};

pub type Result<T> = std::result::Result<T, String>;

/// Polygons per object; keeps a runaway script from exhausting memory.
pub const MAX_FACES: usize = 400_000;

#[derive(Clone, Debug)]
pub struct Face {
    pub v: Vec<u32>,
    pub mat: u16,
    /// Keep hard edges around this face whatever the sharp angle is.
    pub flat: bool,
}

/// How [`bake`] finishes an object.
#[derive(Clone, Debug, PartialEq)]
pub struct Finish {
    /// Occlusion strength, 0 disables it.
    pub ao: f64,
    /// How far, in meters, a surface can shade another.
    pub ao_distance: f64,
    pub rays: usize,
    /// Edges sharper than this many degrees stay hard.
    pub sharp_angle: f64,
    /// Height of an implicit ground plane that also occludes.
    pub ground: Option<f64>,
    /// Occlusion multiplier for specific materials.
    pub ao_scale: Vec<(String, f64)>,
    /// Drop faces nobody can see, judged on the finished object alone.
    pub hidden: Option<HiddenOptions>,
}

impl Default for Finish {
    fn default() -> Self {
        Finish {
            ao: 0.7,
            ao_distance: 1.0,
            rays: 24,
            sharp_angle: 38.0,
            ground: None,
            ao_scale: Vec::new(),
            hidden: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub v: Vec<Vec3>,
    /// One sRGB color per vertex.
    pub c: Vec<Rgb>,
    pub f: Vec<Face>,
    pub mats: Vec<String>,
    pub finish: Finish,
    /// Node position in the exported scene; the geometry stays around its own origin.
    pub place: Vec3,
    pub(crate) rng: Rng,
}

/// Color of a part: one for all, or one per vertex / ring.
#[derive(Clone, Debug)]
pub enum Colors {
    One(Rgb),
    Each(Vec<Rgb>),
}

impl Colors {
    fn at(&self, i: usize) -> Rgb {
        match self {
            Colors::One(c) => *c,
            Colors::Each(c) => c[i],
        }
    }
    fn expect_len(&self, n: usize, what: &str) -> Result<()> {
        match self {
            Colors::Each(c) if c.len() != n => Err(format!(
                "{what}: colors has {} entries, expected {n}",
                c.len()
            )),
            _ => Ok(()),
        }
    }
}

/// Placement and shading options shared by every part.
#[derive(Clone, Debug)]
pub struct Place {
    pub at: Vec3,
    pub rot: Mat3,
    pub flat: bool,
    /// Reverse the winding of the part.
    pub flip: bool,
}

impl Default for Place {
    fn default() -> Self {
        Place {
            at: Vec3::ZERO,
            rot: Mat3::IDENTITY,
            flat: false,
            flip: false,
        }
    }
}

/// Rotation applied Z first, then X, then Y (degrees).
pub fn rot(x: f64, y: f64, z: f64) -> Mat3 {
    use geomeshy_core::Axis;
    Mat3::rotation(Axis::Y, y)
        .mul_mat(&Mat3::rotation(Axis::X, x))
        .mul_mat(&Mat3::rotation(Axis::Z, z))
}

impl Object {
    pub fn new(name: &str) -> Result<Object> {
        if name.trim().is_empty() {
            return Err("object: name cannot be empty".into());
        }
        // Stable per-name seed: jitter does not change when another object does.
        let seed = name
            .bytes()
            .fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
        Ok(Object {
            name: name.into(),
            v: Vec::new(),
            c: Vec::new(),
            f: Vec::new(),
            mats: Vec::new(),
            finish: Finish::default(),
            place: Vec3::ZERO,
            rng: Rng::new(seed),
        })
    }

    pub fn seed(&mut self, seed: u64) {
        self.rng = Rng::new(seed);
    }

    fn slot(&mut self, mat: &str) -> Result<u16> {
        if mat.is_empty() {
            return Err("material name cannot be empty".into());
        }
        if let Some(i) = self.mats.iter().position(|m| m == mat) {
            return Ok(i as u16);
        }
        if self.mats.len() >= 256 {
            return Err("object: at most 256 materials".into());
        }
        self.mats.push(mat.into());
        Ok((self.mats.len() - 1) as u16)
    }

    /// Append polygons. Indices are local to `verts`; faces wind counter-clockwise
    /// seen from outside.
    pub fn raw(
        &mut self,
        verts: &[Vec3],
        faces: &[Vec<u32>],
        mat: &str,
        colors: &Colors,
        place: &Place,
    ) -> Result<()> {
        colors.expect_len(verts.len(), "raw")?;
        if self.f.len() + faces.len() > MAX_FACES {
            return Err(format!("object {}: more than {MAX_FACES} faces", self.name));
        }
        if let Some(i) = verts
            .iter()
            .position(|p| p.to_array().iter().any(|x| !x.is_finite() || x.abs() > 1e7))
        {
            return Err(format!("{mat}: vertex {i} is not a finite position"));
        }
        for (i, f) in faces.iter().enumerate() {
            if f.len() < 3 {
                return Err(format!("{mat}: face {i} needs at least 3 vertices"));
            }
            if let Some(bad) = f.iter().find(|&&k| k as usize >= verts.len()) {
                return Err(format!(
                    "{mat}: face {i} uses vertex {bad}, but there are {}",
                    verts.len()
                ));
            }
        }
        let mat = self.slot(mat)?;
        let base = self.v.len() as u32;
        for (i, p) in verts.iter().enumerate() {
            self.v.push(place.at + place.rot.mul_vec(*p));
            self.c.push(colors.at(i).map(|x| x.clamp(0.0, 1.0)));
        }
        let mirrored = place.rot.determinant() < 0.0;
        for f in faces {
            let mut v: Vec<u32> = f.iter().map(|i| i + base).collect();
            if place.flip != mirrored {
                v.reverse();
            }
            self.f.push(Face {
                v,
                mat,
                flat: place.flat,
            });
        }
        Ok(())
    }

    /// Copy every part of `other` into this object.
    pub fn add(&mut self, other: &Object, at: Vec3, linear: &Mat3) -> Result<()> {
        let map: Vec<u16> = other
            .mats
            .iter()
            .map(|m| self.slot(m))
            .collect::<Result<_>>()?;
        if self.f.len() + other.f.len() > MAX_FACES {
            return Err(format!("object {}: more than {MAX_FACES} faces", self.name));
        }
        let det = linear.determinant();
        if !det.is_finite() || det.abs() < 1e-15 {
            return Err("add: scale must be finite and nonzero".into());
        }
        let base = self.v.len() as u32;
        self.v
            .extend(other.v.iter().map(|p| at + linear.mul_vec(*p)));
        self.c.extend_from_slice(&other.c);
        for f in &other.f {
            let mut v: Vec<u32> = f.v.iter().map(|i| i + base).collect();
            if det < 0.0 {
                v.reverse();
            }
            self.f.push(Face {
                v,
                mat: map[f.mat as usize],
                flat: f.flat,
            });
        }
        Ok(())
    }

    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut it = self.f.iter().flat_map(|f| &f.v).map(|&i| self.v[i as usize]);
        let first = it.next()?;
        Some(it.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p))))
    }

    /// Triangle count after triangulation.
    pub fn triangles(&self) -> usize {
        self.f.iter().map(|f| f.v.len() - 2).sum()
    }
}

/// Mesh for previews and geometry checks: layers are `object/material`, colors are
/// multiplied by the material color. Objects that overlap are laid out along X, unless
/// the script placed them, in which case the scene is shown assembled.
pub fn preview(baked: &[Baked], materials: &[Material]) -> Mesh {
    lay_out(baked, materials, baked.iter().all(|b| b.place == Vec3::ZERO))
}

/// The scene as exported: every object at its node position.
pub fn assembled(baked: &[Baked], materials: &[Material]) -> Mesh {
    lay_out(baked, materials, false)
}

/// The scene with vertices split where the finished shading breaks. Layers that are mostly
/// curved are marked smooth, so a renderer that averages vertex normals shows the same
/// shading as the GLB instead of facets.
pub fn shaded(baked: &[Baked], materials: &[Material]) -> Mesh {
    shaded_with_source(baked, materials).0
}

/// [`shaded`], and the object and object vertex behind each vertex.
pub fn shaded_with_source(baked: &[Baked], materials: &[Material]) -> (Mesh, Vec<(usize, u32)>) {
    let mut source = Vec::new();
    let mut curved = Vec::new();
    let split: Vec<Baked> = baked
        .iter()
        .enumerate()
        .map(|(bi, b)| {
            let mut out = b.clone();
            (out.v, out.c, out.albedo) = Default::default();
            let mut ids = std::collections::HashMap::new();
            let mut count = vec![(0usize, 0usize); b.mats.len()];
            for (t, (f, n)) in b.f.iter().zip(&b.n).enumerate() {
                let [p, q, r] = f.map(|i| b.v[i as usize]);
                let flat = (q - p).cross(r - p).normalize();
                let bent = n.iter().any(|m| m.dot(flat) < 0.9995);
                let c = &mut count[b.mat[t] as usize];
                *c = (c.0 + bent as usize, c.1 + 1);
                for k in 0..3 {
                    let key = n[k].to_array().map(|x| (x * 512.0).round() as i32);
                    out.f[t][k] = *ids.entry((f[k], b.mat[t], key)).or_insert_with(|| {
                        let i = f[k] as usize;
                        out.v.push(b.v[i]);
                        source.push((bi, b.source[i]));
                        out.c.push(b.c[i]);
                        out.albedo.push(b.albedo[i]);
                        out.v.len() as u32 - 1
                    });
                }
            }
            let names = b.mats.iter().zip(&count).filter(|(_, c)| c.0 * 2 > c.1);
            curved.extend(names.map(|(m, _)| format!("{}/{m}", b.name)));
            out
        })
        .collect();
    let mut m = assembled(&split, materials);
    // Metal and glow have shading of their own.
    m.smooth.extend(curved.into_iter().filter(|n| !m.metal.contains(n) && !m.glow.contains(n)));
    (m, source)
}

fn lay_out(baked: &[Baked], materials: &[Material], may_spread: bool) -> Mesh {
    let mut out = Mesh {
        groups: Some(Vec::new()),
        ..Default::default()
    };
    let bounds: Vec<(Vec3, Vec3)> = baked.iter().map(|b| b.bounds()).collect();
    let overlap = |a: &(Vec3, Vec3), b: &(Vec3, Vec3)| {
        (0..3).all(|k| {
            let (al, ah) = (a.0.to_array()[k], a.1.to_array()[k]);
            let (bl, bh) = (b.0.to_array()[k], b.1.to_array()[k]);
            al < bh && bl < ah
        })
    };
    let spread = may_spread && (0..bounds.len())
        .any(|i| (i + 1..bounds.len()).any(|j| overlap(&bounds[i], &bounds[j])));
    let mut x = 0.0;
    for (b, (lo, hi)) in baked.iter().zip(&bounds) {
        let off = if spread {
            let o = Vec3::new(x - lo.x, 0.0, 0.0);
            x += (hi.x - lo.x) * 1.12;
            o
        } else {
            b.place
        };
        let base = out.v.len() as u32;
        out.v.extend(b.v.iter().map(|p| *p + off));
        for (mi, mat) in b.mats.iter().enumerate() {
            let look = materials.iter().find(|m| &m.name == mat);
            let tint = look.map_or([1.0; 3], |m| m.color);
            let start = out.f.len();
            for (t, _) in b.f.iter().zip(&b.mat).filter(|(_, m)| **m as usize == mi) {
                out.f.push(t.map(|i| i + base));
                let c: Rgb = std::array::from_fn(|k| {
                    let lin = t.iter().map(|&i| b.c[i as usize][k]).sum::<f64>() / 3.0;
                    (bake::to_srgb(lin) * tint[k]).clamp(0.0, 1.0)
                });
                out.c.push(c);
            }
            if out.f.len() == start {
                continue;
            }
            let name = format!("{}/{mat}", b.name);
            if look.is_some_and(|m| m.glow > 0.0) {
                out.glow.insert(name.clone());
            }
            if look.is_some_and(|m| m.painted) {
                out.painted.insert(name.clone());
            }
            if look.is_some_and(|m| m.metallic >= 0.5) {
                out.metal.insert(name.clone());
            }
            out.groups.as_mut().unwrap().push(Group {
                name,
                start,
                end: out.f.len(),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaded_scene_keeps_the_shape_and_smooths_only_curved_layers() {
        let mut o = Object::new("prop").unwrap();
        let place = Place::default();
        o.mesh(&geomeshy_mesh::prims::sphere(0.5, 24, 16, [1.0; 3]), "ball", None, &place).unwrap();
        o.mesh(&geomeshy_mesh::prims::box_(1.0, 1.0, 1.0, [1.0; 3]), "crate", None, &place).unwrap();
        let b = [bake::bake(&o).unwrap()];
        let (plain, m) = (assembled(&b, &[]), shaded(&b, &[]));
        assert_eq!(plain.f.len(), m.f.len());
        assert!((plain.volume() - m.volume()).abs() < 1e-9);
        assert_eq!(m.smooth.iter().collect::<Vec<_>>(), ["prop/ball"]);
    }
}
