//! Bicubic tensor-product Bézier patches. Open surfaces for facial regions,
//! clothing panels and other procedural geometry; no automatic seam stitching.
use crate::{Mesh,Rgb,Vec3};
use crate::topology::validate_indexed;

fn basis(t:f64)->[f64;4] {
    let s=1.0-t;
    [s*s*s,3.0*s*s*t,3.0*s*t*t,t*t*t]
}

/// Evaluate a 4x4 control net stored row-major: index v*4+u.
pub fn bezier_surface_point(control:&[Vec3;16],u:f64,v:f64)->Vec3 {
    let bu=basis(u);
    let bv=basis(v);
    let mut p=Vec3::ZERO;
    for j in 0..4 { for i in 0..4 { p+=control[j*4+i]*(bu[i]*bv[j]); } }
    p
}

/// Sample the patch with shared vertices. u/v are subdivision counts,
/// not point counts. Winding follows increasing u cross increasing v.
pub fn bezier_patch(control:&[Vec3;16],u:usize,v:usize,color:Rgb)->Result<Mesh,String> {
    if !(1..=256).contains(&u) || !(1..=256).contains(&v)
        || control.iter().any(|p| !p.x.is_finite()||!p.y.is_finite()||!p.z.is_finite())
        || color.iter().any(|x|!x.is_finite()||*x<0.0||*x>1.0) {
        return Err("bezier_patch: finite 4x4 control net, subdivisions 1..256 and RGB required".into());
    }
    let mut vertices=Vec::with_capacity((u+1)*(v+1));
    for j in 0..=v { for i in 0..=u {
        vertices.push(bezier_surface_point(control,i as f64/u as f64,j as f64/v as f64));
    }}
    let mut faces=Vec::with_capacity(2*u*v);
    for j in 0..v { for i in 0..u {
        let a=(j*(u+1)+i) as u32;
        let b=a+1;
        let c=a+(u+1) as u32;
        let d=c+1;
        faces.extend([[a,b,d],[a,d,c]]);
    }}
    let out=Mesh::new(vertices,faces,color);
    validate_indexed(&out).map_err(str::to_owned)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn net()->[Vec3;16] {
        std::array::from_fn(|i|Vec3::new((i%4) as f64/3.0,(i/4) as f64/3.0,0.0))
    }
    #[test]
    fn planar_patch_has_exact_corners_and_expected_topology() {
        let c=net();
        let m=bezier_patch(&c,8,6,[0.5;3]).unwrap();
        assert_eq!(m.v.len(),63);
        assert_eq!(m.f.len(),96);
        assert_eq!(m.v[0],c[0]);
        assert_eq!(*m.v.last().unwrap(),c[15]);
        assert_eq!(m.boundary_loops().unwrap()[0].len(),28);
        assert!(m.face_cross(0).z>0.0);
    }
    #[test]
    fn interior_controls_bulge_without_moving_boundaries() {
        let mut c=net();
        for i in [5,6,9,10] { c[i].z=1.0; }
        assert!(bezier_surface_point(&c,0.5,0.5).z>0.5);
        assert_eq!(bezier_surface_point(&c,0.0,0.5).z,0.0);
        assert!(bezier_patch(&c,0,8,[0.5;3]).is_err());
        assert!(bezier_patch(&[Vec3::ZERO;16],8,8,[0.5;3]).is_err());
    }
}
