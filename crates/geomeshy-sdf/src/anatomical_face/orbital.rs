//! V4 orbital anatomy: a carved socket and almond-shaped aperture in the
//! continuous V3 skin, with independent spherical globes. No rectangular
//! patches or intersecting painted eyes. Units are meters, +Z anterior.
use super::{AnatomicalFaceOptions,face_field,extract_face,eye_center,eye_line};
use crate::{smin,Sdf,implicit_surface_polish};
use geomeshy_core::{Rgb,Vec3};
use geomeshy_mesh::{Mesh,prims,spatial::SolidIndex,weld::validate_vertex_links};

#[derive(Clone,Copy,Debug)]
pub(super) struct Orbit { center:Vec3,radius:f64,clearance:f64,thickness:f64 }

fn orbits(o:AnatomicalFaceOptions,base:&Sdf)->Result<[Orbit;2],String>{
    o.check()?;
    // Sampling must resolve both the opening and the eyelid shell.
    if o.res/o.height>0.014 {
        return Err("orbital V4: resolution must be at most 0.014 times head height".into());
    }
    let s=o.scale();
    let x=eye_center(o)*s.x;
    let (_,upper,lower)=eye_line(o,eye_center(o));
    let y=(upper+lower)*0.5*s.y;
    let r=(0.087*o.height).max(0.075*s.x*1.15);
    let clearance=o.res*0.9;
    let thickness=o.res*2.1;
    let (mut lo,mut hi)=(-0.02*s.z,0.45*s.z);
    let p=|z|Vec3::new(x,y,z);
    if base.eval(p(lo))>=0.||base.eval(p(hi))<=0.{
        return Err("orbital V4: cannot locate anterior orbital surface".into());
    }
    for _ in 0..48{
        let mid=(lo+hi)*0.5;
        if base.eval(p(mid))<0.{lo=mid;}else{hi=mid;}
    }
    let z=(lo+hi)*0.5-r-clearance*0.5;
    let outer=r+clearance+thickness;
    if x<=outer {
        return Err("orbital V4: eye sockets would overlap; raise eye gap or reduce resolution step".into());
    }
    Ok([-1.,1.].map(|sign|Orbit{center:Vec3::new(sign*x,y,z),radius:r,clearance,thickness}))
}

fn orbital_field(o:AnatomicalFaceOptions)->Result<(Sdf,[Orbit;2]),String>{
    // Suppress only the old sculpted ocular dome/creases. Brow, cheeks,
    // nose, lips, jaw, skull and ear equations are unchanged.
    orbital_field_from_base(o,face_field(o,false)?)
}
pub(super) fn orbital_field_from_base(o:AnatomicalFaceOptions,base:Sdf)->Result<(Sdf,[Orbit;2]),String>{
    let eyes=orbits(o,&base)?;
    let s=o.scale();
    let field=Sdf::new(move|p|{
        let eye=eyes[if p.x<0.{0}else{1}];
        let d=(p-eye.center).length();
        let shell=eye.radius+eye.clearance+eye.thickness;
        let skin=smin(base.eval(p),d-shell,o.res*0.85);
        let socket=d-eye.radius-eye.clearance;
        let (u,upper,lower)=eye_line(o,p.x.abs()/s.x);
        // A continuous, mirrored aperture from independent upper/lower
        // polynomial curves. The channel extends forward only, connecting
        // the internal spherical socket to the exterior.
        let aperture=((u.abs()-1.)*0.075*s.x)
            .max(p.y-upper*s.y)
            .max(lower*s.y-p.y)
            .max(eye.center.z-p.z);
        let cut=smin(socket,aperture,o.res*0.30);
        // Smooth difference rounds the lid margin without closing it.
        -smin(-skin,cut,o.res*0.22)
    });
    Ok((field,eyes))
}

/// The skin-only implicit field, useful for additional local sculpting.
/// The independent globes are not included in this scalar field.
pub fn anatomical_face_v4_field(o:AnatomicalFaceOptions)->Result<Sdf,String>{
    Ok(orbital_field(o)?.0)
}

fn globe(eye:Orbit,sclera:Rgb,iris:Option<Rgb>,name:&str)->Mesh{
    let mut m=prims::icosphere(eye.radius,4,sclera);
    if let Some(iris)=iris{
        // Color the anterior cap on the actual sphere. No stacked geometry.
        for i in 0..m.f.len(){
            let p=m.centroid(i);
            let radial=p.x.hypot(p.y)/eye.radius;
            if p.z>0.&&radial<0.48{
                m.c[i]=if radial<0.22{[0.025,0.025,0.025]}else{iris};
            }
        }
    }
    m.move_by(eye.center.x,eye.center.y,eye.center.z).named(name).shade_smooth()
}

/// Generate a closed skin and two separately named globes. The caller's
/// triangle cap includes all three components. The signed distance from
/// each globe center to the actual skin triangles must exceed its radius.
/// This validates eye/skin clearance but is not a global self-intersection
/// audit. A mesh that fails this contract is rejected, not silently repaired.
pub fn anatomical_face_v4(o:AnatomicalFaceOptions,polish_iterations:usize,
    sclera:Rgb,iris:Option<Rgb>)->Result<Mesh,String>{
    let (f,eyes)=orbital_field(o)?;
    build_orbital_face(o,polish_iterations,sclera,iris,f,eyes,"anatomical_face_v4_skin")
}
pub(super) fn build_orbital_face(o:AnatomicalFaceOptions,polish_iterations:usize,
    sclera:Rgb,iris:Option<Rgb>,f:Sdf,eyes:[Orbit;2],skin_name:&str)->Result<Mesh,String>{
    if polish_iterations>4||sclera.iter().chain(iris.iter().flatten())
        .any(|&v|!v.is_finite()||!(0.0..=1.0).contains(&v)){
        return Err("orbital V4: polish iterations 0..4 and valid RGB required".into());
    }
    let left=globe(eyes[0],sclera,iris,"eyeball_L");
    let right=globe(eyes[1],sclera,iris,"eyeball_R");
    let reserved=left.f.len()+right.f.len();
    let mut skin_options=o;
    skin_options.max_triangles=o.max_triangles.checked_sub(reserved)
        .filter(|&n|n>=1000).ok_or("orbital V4: insufficient skin triangle budget after reserving eyeballs")?;
    let skin=extract_face(skin_options,&f)?;
    let skin=if polish_iterations==0{skin}else{
        implicit_surface_polish(&skin,&f,o.res,polish_iterations,0.25)?
    };
    let skin=skin.named(skin_name).shade_smooth();
    let solid=SolidIndex::new(&skin)?;
    for eye in eyes{
        let d=solid.signed_distance(eye.center)?;
        if d<=eye.radius+o.res*0.02{
            return Err(format!("orbital V4: sampled skin intersects or touches globe (clearance {:.6} m); use a finer grid",d-eye.radius));
        }
    }
    let out=skin.add(&left).add(&right);
    validate_vertex_links(&out)?;
    if out.f.len()>o.max_triangles||!out.boundary_loops()?.is_empty(){
        return Err("orbital V4: invalid final mesh or triangle budget exceeded".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn orbital_field_contains_open_socket_and_preserves_mirror(){
        let o=AnatomicalFaceOptions::default();
        let (f,eyes)=orbital_field(o).unwrap();
        for e in eyes{
            assert!(f.eval(e.center)>0.);
            assert!(f.eval(e.center+Vec3::Z*(e.radius+e.thickness+e.clearance))>0.);
        }
        let p=Vec3::new(0.04,0.16,0.07);
        assert!((f.eval(p)-f.eval(Vec3::new(-p.x,p.y,p.z))).abs()<1e-12);
    }
    #[test]
    fn orbital_v4_preserves_closed_components_and_budget(){
        let o=AnatomicalFaceOptions{res:0.0038,max_triangles:250_000,..Default::default()};
        let m=anatomical_face_v4(o,0,[0.6;3],None).unwrap();
        assert!(m.f.len()<=o.max_triangles);
        assert!(m.boundary_loops().unwrap().is_empty());
        for name in ["anatomical_face_v4_skin","eyeball_L","eyeball_R"]{
            assert!(m.grp().iter().any(|g|g.name==name));
        }
        assert!(anatomical_face_v4(AnatomicalFaceOptions{max_triangles:1000,..o},0,[0.5;3],None).is_err());
    }
}
