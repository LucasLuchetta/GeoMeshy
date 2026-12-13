//! Implicit anatomical volumes and localized scalar-field sculpting.
//! These are geometric approximations, not biomechanical muscle simulation.
use crate::Sdf;
use geomeshy_core::Vec3;

fn finite(p:Vec3)->bool {
    p.x.is_finite()&&p.y.is_finite()&&p.z.is_finite()
}
fn smoothstep(t:f64)->f64 { t*t*(3.0-2.0*t) }

/// Elliptical spindle between attachment points. Each tendon radius is
/// circular; the belly has independent width and depth, with a movable peak.
/// The reference width is projected onto the plane perpendicular to the axis.
/// The resulting distance is approximate; its zero surface defines the shape.
pub fn muscle_volume(a:Vec3,b:Vec3,tendon:[f64;2],belly:[f64;2],
    peak:f64,reference:Vec3)->Result<Sdf,String> {
    let ab=b-a;
    let len=ab.length();
    if !finite(a)||!finite(b)||!finite(reference)||!len.is_finite()||len<1e-8
        || tendon.iter().chain(&belly).any(|&x|!x.is_finite()||x<=1e-8)
        || !peak.is_finite()||!(0.05..=0.95).contains(&peak)
    {
        return Err("muscle_volume: distinct endpoints, positive radii and peak 0.05..0.95 required".into());
    }
    let axis=ab/len;
    let projected=reference-axis*reference.dot(axis);
    if projected.length()<1e-8 || !finite(projected) {
        return Err("muscle_volume: width reference must not be parallel to the attachment axis".into());
    }
    let width=projected.normalize();
    let depth=axis.cross(width);
    Ok(Sdf::new(move |p| {
        let q=p-a;
        let t=(q.dot(axis)/len).clamp(0.0,1.0);
        let (base,f)=if t<=peak {(tendon[0],smoothstep(t/peak))}
            else {(tendon[1],smoothstep((1.0-t)/(1.0-peak)))};
        let rx=base+(belly[0]-base)*f;
        let rz=base+(belly[1]-base)*f;
        let ry=rx.min(rz);
        let off=q-ab*t;
        let x=off.dot(width)/rx;
        let y=off.dot(axis)/ry;
        let z=off.dot(depth)/rz;
        ((x*x+y*y+z*z).sqrt()-1.0)*ry
    }))
}

/// Positive amount expands the field, negative amount carves it locally.
/// Gaussian support tapers smoothly between 3 and 4 sigma.
/// Apply before meshing to change the actual implicit shape, not just vertices.
/// Scene material metadata is not carried through this scalar-field operator.
pub fn gaussian_offset(field:&Sdf,center:Vec3,sigma:Vec3,amount:f64)->Result<Sdf,String> {
    if !finite(center)||!finite(sigma)||sigma.x<=1e-8||sigma.y<=1e-8||sigma.z<=1e-8
        ||!amount.is_finite() {
        return Err("gaussian_offset: finite center, positive sigma and finite amount required".into());
    }
    let field=field.clone();
    Ok(Sdf::new(move |p| {
        let d=p-center;
        let q=Vec3::new(d.x/sigma.x,d.y/sigma.y,d.z/sigma.z);
        let d2=q.dot(q);
        let t=((16.0-d2)/7.0).clamp(0.0,1.0);
        field.eval(p)-amount*(-0.5*d2).exp()*smoothstep(t)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mesh,sphere,MeshOptions};
    #[test]
    fn spindle_has_anisotropic_belly_and_narrow_tendons() {
        let f=muscle_volume(Vec3::ZERO,Vec3::Y,[0.04,0.05],[0.2,0.1],0.4,Vec3::X).unwrap();
        assert!(f.eval(Vec3::new(0.15,0.4,0.))<0.0);
        assert!(f.eval(Vec3::new(0.,0.4,0.15))>0.0);
        assert!(f.eval(Vec3::new(0.08,0.,0.))>0.0);
        assert!(f.eval(Vec3::new(0.,1.1,0.))>0.0);
        let m=mesh(&f,&MeshOptions{lo:Vec3::new(-0.3,-0.15,-0.2),
            hi:Vec3::new(0.3,1.15,0.2),res:0.025,..Default::default()});
        assert!(m.volume()>0.0);
    }
    #[test]
    fn gaussian_expands_or_carves_and_has_local_support() {
        let f=sphere(Vec3::ZERO,1.0);
        let a=gaussian_offset(&f,Vec3::Z,Vec3::new(0.2,0.2,0.2),0.05).unwrap();
        let b=gaussian_offset(&f,Vec3::Z,Vec3::new(0.2,0.2,0.2),-0.05).unwrap();
        assert!(a.eval(Vec3::Z)<0.0);
        assert!(b.eval(Vec3::Z)>0.0);
        assert_eq!(a.eval(-Vec3::Z),f.eval(-Vec3::Z));
    }
    #[test]
    fn rejects_invalid_attachments_and_axes() {
        assert!(muscle_volume(Vec3::ZERO,Vec3::Y,[0.04;2],[0.1;2],0.5,Vec3::Y).is_err());
        assert!(muscle_volume(Vec3::ZERO,Vec3::ZERO,[0.04;2],[0.1;2],0.5,Vec3::X).is_err());
        assert!(gaussian_offset(&sphere(Vec3::ZERO,1.),Vec3::ZERO,Vec3::ZERO,1.).is_err());
    }
}
