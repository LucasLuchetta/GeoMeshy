//! Sweep a profile along a path, or loft between explicit sections.

use geomeshy_core::{Rgb, Vec3};
use geomeshy_mesh::Mesh;

use crate::curve::frames_with_reference;
use crate::profile::Profile;

/// One cross-section: ring points `(x, y)` map to `origin + u*x + v*y`.
#[derive(Clone, Debug)]
pub struct Section {
    pub origin: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub ring: Profile,
}

/// A lofted solid plus the vertex indices of each ring, in section order.
/// Rings share the ring-point order of their profiles, so adjacent solids can later be
/// bridged ring-to-ring and skinning can keep track of where each vertex came from.
#[derive(Clone, Debug)]
pub struct Lofted {
    pub mesh: Mesh,
    pub rings: Vec<Vec<u32>>,
}

/// Connect equally sized rings into a closed, capped solid.
/// Sections must wind counter-clockwise around `u x v`; the result is oriented outward.
pub fn loft(sections: &[Section], caps: bool, color: Rgb) -> Result<Lofted, String> {
    if sections.len() < 2 {
        return Err("loft: needs at least 2 sections".into());
    }
    let s = sections[0].ring.len();
    if sections.iter().any(|x| x.ring.len() != s) {
        return Err("loft: all sections need the same number of ring points (resample them)".into());
    }
    let mut v = Vec::with_capacity(sections.len() * s + 2);
    let mut rings = Vec::with_capacity(sections.len());
    for sec in sections {
        let base = v.len() as u32;
        v.extend(sec.ring.pts.iter().map(|p| sec.origin + sec.u * p[0] + sec.v * p[1]));
        rings.push((base..base + s as u32).collect());
    }
    let s = s as u32;
    let mut f = Vec::new();
    for i in 0..(sections.len() - 1) as u32 {
        for j in 0..s {
            let (a, b) = (i * s + j, i * s + (j + 1) % s);
            f.push([a, b + s, b]);
            f.push([a, a + s, b + s]);
        }
    }
    if caps {
        let last = (sections.len() as u32 - 1) * s;
        v.push(sections[0].origin);
        v.push(sections[sections.len() - 1].origin);
        let (c0, c1) = ((v.len() - 2) as u32, (v.len() - 1) as u32);
        f.extend((0..s).map(|j| [c0, j, (j + 1) % s]));
        f.extend((0..s).map(|j| [c1, last + (j + 1) % s, last + j]));
    }
    // Signed volume is origin-dependent on open surfaces. With the stated
    // right-handed section convention the raw side winding is inward, so
    // explicitly reverse it for open sweeps instead of guessing via volume.
    let mesh = if caps {
        Mesh::new(v,f,color).outward()
    } else {
        for tri in &mut f { tri.reverse(); }
        Mesh::new(v,f,color)
    };
    Ok(Lofted { mesh, rings })
}

/// How to sweep.
pub struct SweepSpec<'a> {
    pub profile: &'a Profile,
    /// If set, the profile morphs from `profile` at the start to this one at the end.
    pub end_profile: Option<&'a Profile>,
    /// `[sx, sy]` scale: one value for the whole path, or one per path point.
    pub scale: Vec<[f64; 2]>,
    /// Total roll around the path in degrees, spread by arc length.
    pub twist_deg: f64,
    pub caps: bool,
    /// `(reference, fallback)`: align the profile x axis with a world direction instead of
    /// the default frame (see `frames_with_reference`).
    pub reference: Option<(Vec3, Vec3)>,
}

/// Sweep with parallel-transport frames. Per-axis scale gives elliptical, tapering or
/// flattened limbs; twist and profile morphing give wrapped or transitioning shapes.
pub fn sweep(path: &[Vec3], spec: &SweepSpec, color: Rgb) -> Result<Lofted, String> {
    let n = path.len();
    if spec.scale.len() != 1 && spec.scale.len() != n {
        return Err("sweep: scale needs one value or one per path point".into());
    }
    if spec.scale.iter().any(|s| s[0] <= 1e-9 || s[1] <= 1e-9) {
        return Err("sweep: scale must be > 0".into());
    }
    let fr = frames_with_reference(path, spec.reference)?;
    let mut arc = vec![0.0];
    for w in path.windows(2) {
        arc.push(arc.last().unwrap() + (w[1] - w[0]).length());
    }
    let total = arc[n - 1].max(1e-12);
    let sections = fr
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let t = arc[i] / total;
            let ring = match spec.end_profile {
                Some(e) => spec.profile.lerp(e, t)?,
                None => spec.profile.clone(),
            };
            let sc = if spec.scale.len() == 1 { spec.scale[0] } else { spec.scale[i] };
            let a = (spec.twist_deg * t).to_radians();
            let (c, s) = (a.cos(), a.sin());
            Ok(Section {
                origin: f.pos,
                u: (f.normal * c + f.binormal * s) * sc[0],
                v: (f.binormal * c - f.normal * s) * sc[1],
                ring,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    loft(&sections, spec.caps, color)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve::catmull_rom;
    use std::f64::consts::PI;

    const C: Rgb = [0.5, 0.5, 0.5];

    fn spec(p: &Profile) -> SweepSpec<'_> {
        SweepSpec { profile: p, end_profile: None, scale: vec![[1.0, 1.0]], twist_deg: 0.0, caps: true, reference: None }
    }

    #[test]
    fn straight_sweep_has_cylinder_volume() {
        let p = Profile::ellipse(1.0, 1.0, 64).unwrap();
        let path = [Vec3::new(0., 0., 0.), Vec3::new(0., 2., 0.)];
        let l = sweep(&path, &spec(&p), C).unwrap();
        assert!(l.mesh.volume() > 0.0);
        assert!((l.mesh.volume() - PI * 2.0).abs() < 0.2);
        assert_eq!(l.rings.len(), 2);
        assert_eq!(l.rings[0].len(), 64);
    }

    #[test]
    fn elliptical_scale_changes_volume_proportionally() {
        let p = Profile::ellipse(1.0, 1.0, 48).unwrap();
        let path = [Vec3::new(0., 0., 0.), Vec3::new(0., 1., 0.)];
        let round = sweep(&path, &spec(&p), C).unwrap().mesh.volume();
        let mut s = spec(&p);
        s.scale = vec![[2.0, 0.5]];
        assert!((sweep(&path, &s, C).unwrap().mesh.volume() - round).abs() < 1e-9);
        s.scale = vec![[2.0, 1.0]];
        assert!((sweep(&path, &s, C).unwrap().mesh.volume() / round - 2.0).abs() < 1e-9);
    }

    #[test]
    fn curved_sweep_is_closed_and_outward() {
        let p = Profile::superellipse(0.2, 0.1, 3.0, 24).unwrap();
        let path = catmull_rom(&[Vec3::new(0., 0., 0.), Vec3::new(1., 1., 0.), Vec3::new(2., 1., 1.), Vec3::new(3., 0., 1.)], 8).unwrap();
        let mut s = spec(&p);
        s.twist_deg = 90.0;
        let l = sweep(&path, &s, C).unwrap();
        assert!(l.mesh.volume() > 0.0);
        // every edge is shared by exactly two faces
        let mut e = std::collections::HashMap::new();
        for t in &l.mesh.f {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *e.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        assert!(e.values().all(|&c| c == 2), "mesh must be watertight");
    }

    #[test]
    fn profile_morph_and_validation() {
        let sq = Profile::rect(1.0, 1.0).unwrap();
        let ci = Profile::ellipse(0.5, 0.5, 16).unwrap();
        let path = [Vec3::new(0., 0., 0.), Vec3::new(0., 1., 0.), Vec3::new(0., 2., 0.)];
        let mut s = spec(&sq);
        s.end_profile = Some(&ci);
        let l = sweep(&path, &s, C).unwrap();
        assert_eq!(l.rings[0].len(), 16);
        s.scale = vec![[1.0, 1.0], [1.0, 1.0]];
        assert!(sweep(&path, &s, C).is_err());
        s.scale = vec![[0.0, 1.0]];
        assert!(sweep(&path, &s, C).is_err());
    }

    #[test]
    fn loft_rejects_mismatched_rings() {
        let a = Profile::ellipse(1.0, 1.0, 8).unwrap();
        let b = Profile::ellipse(1.0, 1.0, 9).unwrap();
        let mk = |r: &Profile, y| Section { origin: Vec3::new(0., y, 0.), u: Vec3::X, v: Vec3::new(0., 0., 1.), ring: r.clone() };
        assert!(loft(&[mk(&a, 0.0), mk(&b, 1.0)], true, C).is_err());
    }
}
