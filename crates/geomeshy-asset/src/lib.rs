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

pub use bake::{bake, bake_all, to_linear, to_srgb, Baked};
pub use glb::{to_glb, Material};
pub use parts::*;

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
