//! Localized, topology-preserving procedural sculpt brushes.
//! Centers, radii and displacement amplitudes are in meters.
use std::collections::{BTreeMap, BTreeSet};
use crate::{Mesh, Vec3};
use crate::surface::vertex_normals;
use crate::topology::validate_indexed;

fn finite(p: Vec3) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}

/// An ellipsoidal brush with compact support. Radius is independently
/// configurable along world X, Y and Z, useful for facial anatomy.
#[derive(Clone, Copy, Debug)]
pub struct Brush {
    pub center: Vec3,
    pub radii: Vec3,
}

impl Brush {
    pub fn new(center: Vec3, radii: Vec3) -> Result<Self, String> {
        if !finite(center) || !finite(radii) ||
            radii.x <= 1e-8 || radii.y <= 1e-8 || radii.z <= 1e-8 {
            return Err("sculpt: finite center and positive radii required".into());
        }
        Ok(Self { center, radii })
    }
    pub fn weight(self, p: Vec3) -> f64 {
        let d = p - self.center;
        let q = Vec3::new(d.x/self.radii.x, d.y/self.radii.y, d.z/self.radii.z);
        compact(q.dot(q))
    }
    fn check(self) -> Result<(),String> {
        Self::new(self.center,self.radii).map(|_| ())
    }
}

// C2 compact polynomial: value and first two derivatives vanish at cutoff.
fn compact(d2: f64) -> f64 {
    (1.0-d2).clamp(0.0,1.0).powi(3)
}

fn preflight(m: &Mesh) -> Result<(), String> {
    if m.v.len()>500_000 || m.f.len()>1_000_000 {
        return Err("sculpt: mesh exceeds brush element budget".into());
    }
    validate_indexed(m).map_err(str::to_owned)
}

// Share the displacement of vertices in the same existing weld bucket,
// without modifying indices, material layers or colors.
fn displaced(m: &Mesh, delta: impl Fn(Vec3,Vec3)->Vec3) -> Result<Mesh,String> {
    preflight(m)?;
    let normals = vertex_normals(m);
    let (map,n) = m.weld_map();
    let mut offsets = vec![None;n];
    let mut out = m.clone();
    for (i,p) in out.v.iter_mut().enumerate() {
        let dv = *offsets[map[i] as usize].get_or_insert_with(|| delta(*p,normals[i]));
        *p += dv;
    }
    checked(m,out)
}

fn checked(before: &Mesh, after: Mesh) -> Result<Mesh,String> {
    if after.v.iter().any(|&p|!finite(p)) {
        return Err("sculpt: non-finite output".into());
    }
    for i in 0..before.f.len() {
        let old=before.face_cross(i);
        let new=after.face_cross(i);
        let olen=old.length();
        let nlen=new.length();
        if !nlen.is_finite() || nlen<=olen*1e-6 || old.dot(new)<=0.02*olen*nlen {
            return Err(format!("sculpt: face {i} collapses or flips; reduce brush strength or subdivide"));
        }
    }
    Ok(after)
}

impl Mesh {
    /// Push (positive) or pull (negative) along area-weighted vertex normals.
    pub fn sculpt_inflate(&self, brush: Brush, amount: f64) -> Result<Mesh,String> {
        brush.check()?;
        if !amount.is_finite() { return Err("sculpt: non-finite amount".into()); }
        displaced(self, |p,n| n*(amount*brush.weight(p)))
    }

    /// Move a region in a specified world-space direction, fading to zero
    /// at the ellipsoidal brush boundary (jaw, nose, shoulders, silhouette).
    pub fn sculpt_grab(&self, brush: Brush, delta: Vec3) -> Result<Mesh,String> {
        brush.check()?;
        if !finite(delta) { return Err("sculpt: non-finite grab displacement".into()); }
        displaced(self, |p,_| delta*brush.weight(p))
    }

    /// Smoothly push/pull along a finite line segment (e.g. brow ridge, fold).
    /// Positive amounts create a groove; negative amounts raise a ridge.
    pub fn sculpt_crease(&self, a: Vec3, b: Vec3, radius: f64, depth: f64) -> Result<Mesh,String> {
        let ab=b-a;
        let len2=ab.dot(ab);
        if !finite(a) || !finite(b) || !len2.is_finite() || len2<=1e-16
            || !radius.is_finite() || radius<=1e-8 || !depth.is_finite() {
            return Err("sculpt_crease: distinct finite endpoints, positive radius and finite depth required".into());
        }
        displaced(self, |p,n| {
            let t=((p-a).dot(ab)/len2).clamp(0.0,1.0);
            let q=(p-(a+ab*t))/radius;
            n*(-depth*compact(q.dot(q)))
        })
    }

    /// Local Laplacian relaxation. Weld buckets move together; open boundaries
    /// of the welded surface stay fixed. Iterations are Jacobi (not in-place).
    /// This can shrink volumes; use small amounts for anatomy.
    pub fn sculpt_smooth(&self, brush: Brush, strength: f64, iterations: usize) -> Result<Mesh,String> {
        brush.check()?;
        if !strength.is_finite() || !(0.0..=1.0).contains(&strength) || !(1..=32).contains(&iterations) {
            return Err("sculpt_smooth: strength 0..1 and iterations 1..32 required".into());
        }
        preflight(self)?;
        let (map,n)=self.weld_map();
        let mut neighbors=vec![BTreeSet::new();n];
        let mut edges:BTreeMap<(usize,usize),usize>=BTreeMap::new();
        for t in &self.f {
            let [a,b,c]=t.map(|v|map[v as usize] as usize);
            for (a,b) in [(a,b),(b,c),(c,a)] {
                if a==b { continue; }
                neighbors[a].insert(b);
                neighbors[b].insert(a);
                *edges.entry((a.min(b),a.max(b))).or_default()+=1;
            }
        }
        let mut locked=vec![false;n];
        for (&(a,b),&count) in &edges {
            if count!=2 { locked[a]=true; locked[b]=true; }
        }
        let mut pos=vec![Vec3::ZERO;n];
        let mut count=vec![0usize;n];
        for (i,&p) in self.v.iter().enumerate() {
            let k=map[i] as usize;
            pos[k]+=p;
            count[k]+=1;
        }
        for (p,&c) in pos.iter_mut().zip(&count) { *p=*p/c.max(1) as f64; }
        let weights:Vec<_>=pos.iter().map(|&p|brush.weight(p)*strength).collect();
        let mut out=self.clone();
        for _ in 0..iterations {
            let mut delta=vec![Vec3::ZERO;n];
            for i in 0..n {
                if locked[i] || neighbors[i].is_empty() || weights[i]==0.0 { continue; }
                let mut mean=Vec3::ZERO;
                for &j in &neighbors[i] { mean+=pos[j]; }
                delta[i]=(mean/neighbors[i].len() as f64-pos[i])*weights[i];
            }
            for i in 0..n { pos[i]+=delta[i]; }
            let mut candidate=out.clone();
            for (i,p) in candidate.v.iter_mut().enumerate() { *p+=delta[map[i] as usize]; }
            out=checked(&out,candidate)?;
        }
        checked(self,out)
    }

    /// Gaussian radial-basis displacement with an ellipsoidal metric.
    /// Unlike the compact brush, Gaussian influence extends beyond its sigma.
    /// The field is truncated at four standard deviations for locality.
    pub fn gaussian_deform(&self, center: Vec3, sigma: Vec3, delta: Vec3) -> Result<Mesh,String> {
        Brush::new(center,sigma)?;
        if !finite(delta) { return Err("gaussian_deform: non-finite displacement".into()); }
        displaced(self, |p,_| {
            let d=p-center;
            let q=Vec3::new(d.x/sigma.x,d.y/sigma.y,d.z/sigma.z);
            let d2=q.dot(q);
            // Compact taper in the outermost sigma removes a cutoff discontinuity.
            let t=((16.0-d2)/7.0).clamp(0.0,1.0);
            let fade=t*t*(3.0-2.0*t);
            delta*((-0.5*d2).exp()*fade)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims;
    fn sphere()->Mesh { prims::icosphere(1.0,3,[0.5;3]).named("face").shade_smooth() }

    #[test]
    fn brush_has_compact_support_and_elliptic_metric() {
        let b=Brush::new(Vec3::ZERO,Vec3::new(2.,1.,1.)).unwrap();
        assert_eq!(b.weight(Vec3::ZERO),1.);
        assert!(b.weight(Vec3::X)>0.);
        assert_eq!(b.weight(Vec3::Y),0.);
        assert!(Brush::new(Vec3::ZERO,Vec3::ZERO).is_err());
    }
    #[test]
    fn inflate_preserves_topology_and_increases_local_volume() {
        let m=sphere();
        let b=Brush::new(Vec3::Z,Vec3::new(0.6,0.6,0.6)).unwrap();
        let out=m.sculpt_inflate(b,0.05).unwrap();
        assert_eq!(out.f,m.f);
        assert_eq!(out.c,m.c);
        assert_eq!(out.smooth,m.smooth);
        assert!(out.volume()>m.volume());
        for (a,c) in m.v.iter().zip(&out.v) {
            if b.weight(*a)==0. { assert_eq!(a,c); }
        }
    }
    #[test]
    fn grab_gaussian_and_crease_are_local_and_deterministic() {
        let m=sphere();
        let b=Brush::new(Vec3::Z,Vec3::new(0.5,0.5,0.5)).unwrap();
        let out=m.sculpt_grab(b,Vec3::Z*0.04).unwrap();
        assert!(out.bounds().1.z>m.bounds().1.z);
        let g=m.gaussian_deform(Vec3::Z,Vec3::new(0.15,0.2,0.15),Vec3::Z*0.03).unwrap();
        assert!(g.bounds().1.z>m.bounds().1.z);
        let a=Vec3::new(-0.3,0.,0.95);
        let z=Vec3::new(0.3,0.,0.95);
        let c=m.sculpt_crease(a,z,0.2,0.015).unwrap();
        assert_ne!(m.v,c.v);
        assert_eq!(c.v,m.sculpt_crease(a,z,0.2,0.015).unwrap().v);
    }
    #[test]
    fn smooth_preserves_indices_and_open_boundary() {
        let m=prims::box_(1.,1.,1.,[0.5;3]).select_facing(Vec3::Y,1.).unwrap()
            .subdivide(2,false).unwrap();
        let b=Brush::new(Vec3::new(0.,0.5,0.),Vec3::new(2.,2.,2.)).unwrap();
        let out=m.sculpt_smooth(b,0.5,3).unwrap();
        assert_eq!(out.f,m.f);
        for (i,p) in m.v.iter().enumerate() {
            if p.x.abs()==0.5 || p.z.abs()==0.5 { assert_eq!(*p,out.v[i]); }
        }
    }
    #[test]
    fn invalid_and_destructive_brushes_fail() {
        let m=sphere();
        let b=Brush::new(Vec3::ZERO,Vec3::new(2.,2.,2.)).unwrap();
        assert!(m.sculpt_inflate(b,f64::NAN).is_err());
        assert!(m.sculpt_smooth(b,2.,1).is_err());
        assert!(m.sculpt_crease(Vec3::ZERO,Vec3::ZERO,1.,1.).is_err());
        assert!(m.gaussian_deform(Vec3::ZERO,Vec3::ZERO,Vec3::Y).is_err());
    }
}
