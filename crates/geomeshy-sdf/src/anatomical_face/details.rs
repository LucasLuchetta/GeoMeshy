//! V5 localized anatomical refinement on the accepted V3/V4 cranial loft.
//! Reference coordinates are normalized by the existing head scales.
//! These are authored shape fields, not a biomechanical muscle simulation.
use super::{AnatomicalFaceOptions, face_field, gauss, smoothstep};
use crate::{capsule, smin, Sdf};
use geomeshy_core::Vec3;

#[derive(Clone,Copy,Debug)]
pub struct FacialDetailOptions {
    pub nasal_width:f64,
    pub nasal_tip:f64,
    pub nostril_radius:f64,
    pub lip_width:f64,
    pub lip_fullness:f64,
    pub philtrum:f64,
    pub jaw_plane:f64,
    pub cheek_plane:f64,
    pub muscle_definition:f64,
    pub nostrils:bool,
}
impl Default for FacialDetailOptions {
    fn default()->Self {
        Self{nasal_width:1.,nasal_tip:0.9,nostril_radius:0.017,
            lip_width:1.,lip_fullness:0.8,philtrum:0.75,jaw_plane:0.55,
            cheek_plane:0.45,muscle_definition:0.40,nostrils:true}
    }
}
impl FacialDetailOptions {
    pub(super) fn check(self)->Result<(),String>{
        let checks=[(self.nasal_width,0.8,1.2),(self.nasal_tip,0.65,1.25),
            (self.nostril_radius,0.014,0.022),(self.lip_width,0.8,1.2),
            (self.lip_fullness,0.5,1.25),(self.philtrum,0.,1.),
            (self.jaw_plane,0.,1.),(self.cheek_plane,0.,1.),
            (self.muscle_definition,0.,1.)];
        if checks.iter().any(|&(v,a,b)|!v.is_finite()||v<a||v>b){
            return Err("facial V5: invalid detail options".into());
        }
        Ok(())
    }
}

/// The displacement is an anterior Z warp with compact support below the
/// orbits. It leaves the top and rear of the skull unchanged.
fn anterior_offset(d:FacialDetailOptions,x:f64,y:f64)->f64{
    let g=|a,b,c,e|gauss(x,y,a,b,c,e);
    let nose_x=x/d.nasal_width;
    let ng=|a,b,c,e|gauss(nose_x,y,a,b,c,e);
    // Local differential nasal shaping: flatten bulbous tip, add alar
    // support and a distinct columella. Width changes the new relief field.
    let nasal=0.040*(d.nasal_tip-1.)*ng(0.,0.409,0.041,0.035)
        +0.012*(d.nasal_width-1.)*ng(0.048,0.394,0.024,0.022)
        +0.006*ng(0.045,0.388,0.021,0.020)
        -0.009*ng(0.080,0.406,0.025,0.030)
        +0.005*ng(0.,0.372,0.013,0.018);
    // Subdue the old lip rims using a wider soft field, then introduce
    // tapered vermilion volumes, a cupid bow and a thin closed-mouth crease.
    let u=x/(0.126*d.lip_width);
    let taper=smoothstep((1.-u.abs())/0.38);
    let line=0.235+0.003*u.min(1.).powi(2);
    let bow=0.004*(-0.5*((x-0.035)/0.018).powi(2)).exp();
    let lip=-0.015*g(0.,0.235,0.110,0.033)
        +taper*(d.lip_fullness*(0.012*(-0.5*((y-line-0.011-bow)/0.011).powi(2)).exp()
            +0.015*(-0.5*((y-line+0.014)/0.014).powi(2)).exp())
            -0.006*(-0.5*((y-line)/0.008).powi(2)).exp())
        -0.004*g(0.126*d.lip_width,0.238,0.018,0.017);
    let philtrum=d.philtrum*(0.006*g(0.017,0.318,0.010,0.025)
        -0.007*g(0.,0.320,0.011,0.025));
    // Broad planar and muscle-like relief, intentionally bounded.
    let jaw=d.jaw_plane*(0.018*g(0.207,0.176,0.074,0.068)
        -0.010*g(0.112,0.172,0.045,0.055));
    let cheek=d.cheek_plane*(0.014*g(0.227,0.430,0.071,0.045)
        -0.012*g(0.211,0.349,0.064,0.045));
    let muscle=d.muscle_definition*(0.012*g(0.259,0.270,0.045,0.076)
        +0.008*g(0.138,0.321,0.045,0.040)
        -0.008*g(0.190,0.286,0.050,0.045));
    // C1 spatial gate separates this pass from the ocular construction.
    (nasal+lip+philtrum+jaw+cheek+muscle)
        *smoothstep((0.51-y)/0.08)*smoothstep((y-0.025)/0.06)
}

/// Solve the first anterior crossing on a ray, with a bounded scan and
/// bisection. A scan avoids assuming that the field is monotone in Z.
pub(super) fn anterior_point(f:&Sdf,s:Vec3,x:f64,y:f64)->Result<Vec3,String>{
    let p=|z|Vec3::new(x*s.x,y*s.y,z*s.z);
    let mut hi=0.45;
    let mut vh=f.eval(p(hi));
    if !vh.is_finite()||vh<=0.{return Err("facial V5: anterior bound is not exterior".into());}
    for i in 1..=96{
        let z=0.45-0.60*i as f64/96.;
        let v=f.eval(p(z));
        if !v.is_finite(){return Err("facial V5: nonfinite landmark field".into());}
        if v<=0.&&vh>0.{
            let mut lo=z;
            for _ in 0..32{
                let mid=(lo+hi)*0.5;
                if f.eval(p(mid))<=0.{lo=mid;}else{hi=mid;}
            }
            return Ok(p((lo+hi)*0.5));
        }
        hi=z;vh=v;
    }
    Err("facial V5: no anterior surface at anchor".into())
}

/// Base skin without orbital CSG. Relief is evaluated on the original V3
/// field, not on an imported mesh. Optional nostrils are open blind pockets.
pub(super) fn detailed_base(o:AnatomicalFaceOptions,d:FacialDetailOptions)
    ->Result<Sdf,String>{
    o.check()?;d.check()?;
    let base=face_field(o,false)?;
    let s=o.scale();
    let sculpt=Sdf::new(move|p|{
        let x=(p.x/s.x).abs();let y=p.y/s.y;let z=p.z/s.z;
        let gate=smoothstep((z-0.015)/0.14);
        let offset=anterior_offset(d,x,y)*s.z*gate;
        base.eval(Vec3::new(p.x,p.y,p.z-offset))
    });
    if !d.nostrils{return Ok(sculpt);}
    let r=d.nostril_radius*o.height;
    if r<1.2*o.res {
        return Err("facial V5: nostril radius must be >= 1.2 sampling steps".into());
    }
    let x=0.043*d.nasal_width;
    let anchor=anterior_point(&sculpt,s,x,0.378)?;
    // Start outside the face and point upward/backward into the alar
    // volume; the entire negative capsule is connected to the exterior.
    let a=anchor+Vec3::new(0.,-0.45*r,2.2*r);
    let b=anchor+Vec3::new(0.08*r,1.25*r,-1.65*r);
    let pocket=capsule(a,b,r,r*0.72);
    Ok(Sdf::new(move|p|{
        let q=Vec3::new(p.x.abs(),p.y,p.z);
        -smin(-sculpt.eval(p),pocket.eval(q),0.18*r)
    }))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn nostril_cut_opens_at_authored_surface(){
        let o=AnatomicalFaceOptions::default();
        let d=FacialDetailOptions::default();
        let plain=detailed_base(o,FacialDetailOptions{nostrils:false,..d}).unwrap();
        let cut=detailed_base(o,d).unwrap();
        let p=anterior_point(&plain,o.scale(),0.043,0.378).unwrap();
        assert!(plain.eval(p).abs()<1e-8);
        assert!(cut.eval(p)>0.);
        let q=Vec3::new(-p.x,p.y,p.z);
        assert!((cut.eval(p)-cut.eval(q)).abs()<1e-12);
        assert!(cut.eval(p+Vec3::Z*0.025)>0.);
    }
    #[test]
    fn details_are_local_and_validate_sampling(){
        let o=AnatomicalFaceOptions::default();
        let d=FacialDetailOptions::default();
        let a=face_field(o,false).unwrap();
        let b=detailed_base(o,d).unwrap();
        for p in [Vec3::new(0.,0.23,0.05),Vec3::new(0.,0.12,-0.08)]{
            assert!((a.eval(p)-b.eval(p)).abs()<1e-12);
        }
        assert!(detailed_base(o,FacialDetailOptions{lip_fullness:f64::NAN,..d}).is_err());
        assert!(detailed_base(AnatomicalFaceOptions{res:0.009,..o},d).is_err());
    }
}
