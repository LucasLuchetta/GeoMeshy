//! Map a straight Y-axis model onto a polyline using transported cross sections.
use geomeshy_core::Vec3;
use geomeshy_mesh::{Mesh,deform::{check_input,checked_positions}};
use crate::curve::{frames_with_reference,Frame};

#[derive(Clone,Debug)]
pub struct SpineField {
    frames:Vec<Frame>,
    arc:Vec<f64>,
    lo:f64,
    hi:f64,
}
impl SpineField {
    /// The rest spine is (0,y,0), y in [lo,hi]. Target path arc length
    /// is normalized to that interval. X/Z are carried as cross-section
    /// coordinates. Outside the interval, extend along endpoint tangents.
    pub fn new(path:&[Vec3],lo:f64,hi:f64)->Result<Self,String>{
        if !(2..=4096).contains(&path.len())||!lo.is_finite()||!hi.is_finite()
            ||!(hi-lo).is_finite()||hi-lo<=1e-8
            ||path.iter().any(|p|p.to_array().iter().any(|x|!x.is_finite())){
            return Err("spine: 2..4096 finite path points and increasing Y range required".into());
        }
        let mut arc=vec![0.0];
        for w in path.windows(2){
            let len=(w[1]-w[0]).length();
            if !len.is_finite()||len<=1e-8{return Err("spine: duplicate or invalid path segment".into());}
            arc.push(arc.last().unwrap()+len);
        }
        if !arc.last().unwrap().is_finite(){return Err("spine: invalid arc length".into());}
        let frames=frames_with_reference(path,Some((Vec3::X,Vec3::Y)))?;
        if frames.windows(2).any(|w|w[0].tangent.dot(w[1].tangent)< -0.95){
            return Err("spine: near-reversing tangents; smooth the path".into());
        }
        Ok(Self{frames,arc,lo,hi})
    }
    pub fn map_point(&self,p:Vec3)->Vec3{
        let end=self.frames.len()-1;
        let s=(p.y-self.lo)/(self.hi-self.lo)*self.arc[end];
        let (center,t,n)=if s<=0.0{
            let f=self.frames[0];(f.pos+f.tangent*s,f.tangent,f.normal)
        }else if s>=self.arc[end]{
            let f=self.frames[end];(f.pos+f.tangent*(s-self.arc[end]),f.tangent,f.normal)
        }else{
            let i=self.arc.partition_point(|&x|x<=s)-1;
            let a=self.frames[i];let b=self.frames[i+1];
            let w=(s-self.arc[i])/(self.arc[i+1]-self.arc[i]);
            let t=(a.tangent*(1.-w)+b.tangent*w).normalize();
            let n=a.normal*(1.-w)+b.normal*w;
            let n=(n-t*n.dot(t)).normalize();
            (a.pos*(1.-w)+b.pos*w,t,n)
        };
        // For a straight +Y path, n=+X and n cross t=+Z.
        center+n*p.x+n.cross(t)*p.z
    }
    pub fn deform(&self,m:&Mesh)->Result<Mesh,String>{
        check_input(m)?;
        checked_positions(m,m.v.iter().map(|&p|self.map_point(p)).collect())
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use geomeshy_mesh::prims;
    #[test]
    fn straight_spine_is_identity_and_extends_ends(){
        let f=SpineField::new(&[Vec3::ZERO,Vec3::Y],0.,1.).unwrap();
        for p in [Vec3::new(0.3,0.4,-0.2),Vec3::new(0.2,-1.,0.3),Vec3::new(-0.1,2.,0.4)]{
            assert!((f.map_point(p)-p).length()<1e-12);
        }
    }
    #[test]
    fn curved_spine_preserves_mesh_attributes(){
        let m=prims::box_(0.1,1.,0.1,[0.5;3]).move_by(0.,0.5,0.)
            .subdivide(2,false).unwrap().named("beam");
        let f=SpineField::new(&[Vec3::ZERO,Vec3::new(0.05,0.5,0.),Vec3::new(0.25,1.,0.)],0.,1.).unwrap();
        let out=f.deform(&m).unwrap();
        assert_eq!(out.f,m.f);assert_eq!(out.c,m.c);assert_eq!(out.name,"beam");
        assert!(out.bounds().1.x>0.25);
        assert!(out.boundary_loops().unwrap().is_empty());
    }
    #[test]
    fn frame_transport_survives_perpendicular_tangents(){
        let f=frames_with_reference(&[Vec3::ZERO,Vec3::Y,Vec3::Y+Vec3::X,Vec3::Y+Vec3::X*2.],
            Some((Vec3::X,Vec3::Z))).unwrap();
        for frame in f{
            assert!((frame.normal.length()-1.).abs()<1e-10);
            assert!(frame.normal.dot(frame.tangent).abs()<1e-10);
            assert!((frame.binormal.length()-1.).abs()<1e-10);
        }
        let f=frames_with_reference(&[Vec3::ZERO,Vec3::Y,Vec3::X],Some((Vec3::X,Vec3::Z))).unwrap();
        assert!((f[1].normal.length()-1.).abs()<1e-10);
    }
    #[test]
    fn invalid_spines_are_rejected(){
        assert!(SpineField::new(&[Vec3::ZERO,Vec3::ZERO],0.,1.).is_err());
        assert!(SpineField::new(&[Vec3::ZERO,Vec3::Y],1.,0.).is_err());
    }
}
