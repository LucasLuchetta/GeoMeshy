//! Generic displacement fields. All operations keep indexed connectivity,
//! per-face colors, and named layers. Local face checks are conservative:
//! they reject large normal rotations, not just degeneracy.
use std::collections::BTreeSet;
use crate::{Mesh,Vec3};
use crate::topology::validate_indexed;

fn finite(p:Vec3)->bool {p.to_array().iter().all(|x|x.is_finite())}
pub fn check_input(m:&Mesh)->Result<(),String>{check_sized(m,250_000)}
/// The same checks with room for more vertices, and twice as many faces.
pub fn check_sized(m:&Mesh,vertices:usize)->Result<(),String>{
    if m.v.len()>vertices||m.f.len()>2*vertices{
        return Err("deform: element budget exceeded".into());
    }
    validate_indexed(m).map_err(str::to_owned)
}
/// Check a position-only edit. No global intersection test.
pub fn checked_positions(m:&Mesh,v:Vec<Vec3>)->Result<Mesh,String>{
    if v.len()!=m.v.len()||v.iter().any(|&p|!finite(p)){
        return Err("deform: invalid output positions".into());
    }
    let mut out=m.clone();
    out.v=v;
    for i in 0..m.f.len(){
        let a=m.face_cross(i);let b=out.face_cross(i);
        let (x,y)=(a.length(),b.length());
        if !y.is_finite()||y<=1e-20||y<=x*1e-6||a.dot(b)<=0.02*x*y{
            return Err(format!("deform: face {i} degenerates or rotates too far; reduce displacement"));
        }
    }
    Ok(out)
}

/// Regular axis-aligned lattice of displacement vectors, not absolute
/// positions. X varies fastest, then Y, then Z. Outside the box the
/// field is extended using clamped coordinates (continuous at the box).
#[derive(Clone,Debug)]
pub struct Lattice {
    lo:Vec3,hi:Vec3,dims:[usize;3],offsets:Vec<Vec3>,
}
impl Lattice {
    pub fn new(lo:Vec3,hi:Vec3,dims:[usize;3])->Result<Self,String>{
        if !finite(lo)||!finite(hi)||(hi-lo).to_array().iter().any(|&x|!x.is_finite()||x<=1e-8)
            ||dims.iter().any(|&x|!(2..=32).contains(&x)){
            return Err("lattice: finite increasing bounds and dimensions 2..32 required".into());
        }
        Ok(Self{lo,hi,dims,offsets:vec![Vec3::ZERO;dims.iter().product()]})
    }
    fn index(&self,i:usize,j:usize,k:usize)->usize{
        i+self.dims[0]*(j+self.dims[1]*k)
    }
    pub fn set(&mut self,i:usize,j:usize,k:usize,offset:Vec3)->Result<(),String>{
        if i>=self.dims[0]||j>=self.dims[1]||k>=self.dims[2]||!finite(offset){
            return Err("lattice: invalid control index or displacement".into());
        }
        let idx=self.index(i,j,k);self.offsets[idx]=offset;Ok(())
    }
    pub fn control_count(&self)->usize{self.offsets.len()}
    pub fn displacement(&self,p:Vec3)->Vec3{
        let a=self.lo.to_array();let b=self.hi.to_array();let p=p.to_array();
        let mut cell=[0;3];let mut f=[0.;3];
        for i in 0..3{
            let x=((p[i]-a[i])/(b[i]-a[i])).clamp(0.,1.)*(self.dims[i]-1) as f64;
            cell[i]=(x.floor() as usize).min(self.dims[i]-2);
            f[i]=x-cell[i] as f64;
        }
        let mut delta=Vec3::ZERO;
        for k in 0..2{for j in 0..2{for i in 0..2{
            let w=if i==0{1.-f[0]}else{f[0]};
            let w=w*if j==0{1.-f[1]}else{f[1]};
            let w=w*if k==0{1.-f[2]}else{f[2]};
            delta+=self.offsets[self.index(cell[0]+i,cell[1]+j,cell[2]+k)]*w;
        }}}
        delta
    }
}
/// Gaussian RBF interpolation, coefficients obtained by pivoted elimination.
/// Unlike summing Gaussian brushes, solves for requested displacement at
/// each control point (up to regularization and numerical tolerance).
#[derive(Clone,Debug)]
pub struct RbfField {centers:Vec<Vec3>,weights:Vec<Vec3>,sigma:f64}
fn kernel(a:Vec3,b:Vec3,sigma:f64)->f64{
    let q=(a-b)/sigma;(-0.5*q.dot(q)).exp()
}
impl RbfField{
    pub fn fit(centers:&[Vec3],offsets:&[Vec3],sigma:f64,regularization:f64)->Result<Self,String>{
        let n=centers.len();
        if n==0||n>64||offsets.len()!=n||!sigma.is_finite()||sigma<=1e-8
            ||!regularization.is_finite()||!(0.0..=1.0).contains(&regularization)
            ||centers.iter().chain(offsets).any(|&p|!finite(p)){
            return Err("rbf: 1..64 matching finite controls, sigma > 1e-8 and regularization 0..1 required".into());
        }
        let mut a=vec![vec![0.;n];n];let mut b=offsets.to_vec();
        for i in 0..n{for j in 0..n{
            a[i][j]=kernel(centers[i],centers[j],sigma)+if i==j{regularization}else{0.};
        }}
        for i in 0..n{
            let pivot=(i..n).max_by(|&j,&k|a[j][i].abs().total_cmp(&a[k][i].abs())).unwrap();
            if a[pivot][i].abs()<1e-10{return Err("rbf: ill-conditioned controls; spread centers or increase regularization".into());}
            a.swap(i,pivot);b.swap(i,pivot);
            let scale=a[i][i];
            for j in i..n{a[i][j]/=scale;}
            b[i]=b[i]/scale;
            let row=a[i].clone();let rhs=b[i];
            for j in 0..n{
                if j==i{continue;}
                let f=a[j][i];
                for k in i..n{a[j][k]-=f*row[k];}
                b[j]=b[j]-rhs*f;
            }
        }
        if b.iter().any(|&p|!finite(p)){return Err("rbf: non-finite coefficients".into());}
        Ok(Self{centers:centers.to_vec(),weights:b,sigma})
    }
    pub fn displacement(&self,p:Vec3)->Vec3{
        self.centers.iter().zip(&self.weights).fold(Vec3::ZERO,|d,(&c,&w)|d+w*kernel(c,p,self.sigma))
    }
}

impl Mesh{
    pub fn lattice_deform(&self,lattice:&Lattice)->Result<Mesh,String>{
        check_input(self)?;
        checked_positions(self,self.v.iter().map(|&p|p+lattice.displacement(p)).collect())
    }
    pub fn rbf_deform(&self,field:&RbfField)->Result<Mesh,String>{
        check_input(self)?;
        checked_positions(self,self.v.iter().map(|&p|p+field.displacement(p)).collect())
    }
    /// Geodesic translation brush. Unwelded seams and other connected
    /// components remain unaffected, even if spatially coincident.
    pub fn geodesic_grab(&self,seeds:&[usize],radius:f64,delta:Vec3)->Result<Mesh,String>{
        if !radius.is_finite()||radius<=1e-8||!finite(delta){
            return Err("geodesic_grab: positive radius and finite displacement required".into());
        }
        let distances=self.geodesic_distance(seeds,radius)?;
        let v=self.v.iter().zip(distances).map(|(&p,d)|{
            let w=d.map_or(0.,|d|(1.-(d/radius).powi(2)).clamp(0.,1.).powi(3));
            p+delta*w
        }).collect();
        checked_positions(self,v)
    }
    /// Displacement-field Laplacian deformation with hard indexed anchors.
    /// Jacobi diffusion solves a harmonic displacement approximately.
    /// Original differential coordinates are preserved in the converged
    /// uniform Laplacian sense, not under arbitrary local rotations.
    /// Unanchored components remain unchanged. No implicit weld.
    pub fn laplacian_deform(&self,anchors:&[(usize,Vec3)],iterations:usize)->Result<Mesh,String>{
        check_input(self)?;
        if anchors.is_empty()||anchors.len()>self.v.len()||!(1..=128).contains(&iterations)
            ||self.f.len().saturating_mul(iterations)>20_000_000{
            return Err("laplacian_deform: anchors, 1..128 iterations and bounded work required".into());
        }
        let mut neighbors=vec![BTreeSet::new();self.v.len()];
        for &[a,b,c] in &self.f{
            for (a,b) in [(a,b),(b,c),(c,a)]{
                neighbors[a as usize].insert(b as usize);
                neighbors[b as usize].insert(a as usize);
            }
        }
        let mut fixed=vec![false;self.v.len()];
        let mut delta=vec![Vec3::ZERO;self.v.len()];
        for &(i,p) in anchors{
            if i>=self.v.len()||neighbors[i].is_empty()||fixed[i]||!finite(p){
                return Err("laplacian_deform: invalid or duplicate anchor".into());
            }
            fixed[i]=true;delta[i]=p;
        }
        let mut next=delta.clone();
        for _ in 0..iterations{
            for i in 0..delta.len(){
                if fixed[i]||neighbors[i].is_empty(){continue;}
                next[i]=neighbors[i].iter().fold(Vec3::ZERO,|a,&j|a+delta[j])/neighbors[i].len() as f64;
            }
            std::mem::swap(&mut delta,&mut next);
        }
        checked_positions(self,self.v.iter().zip(delta).map(|(&p,d)|p+d).collect())
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::prims;
    #[test]
    fn lattice_reproduces_affine_displacement_and_preserves_attributes(){
        let m=prims::box_(1.,1.,1.,[0.5;3]).named("base");
        let mut l=Lattice::new(Vec3::new(-0.5,-0.5,-0.5),Vec3::new(0.5,0.5,0.5),[2,2,2]).unwrap();
        for k in 0..2{for j in 0..2{for i in 0..2{
            l.set(i,j,k,Vec3::X*(j as f64*0.2)).unwrap();
        }}}
        assert!((l.displacement(Vec3::ZERO).x-0.1).abs()<1e-12);
        let out=m.lattice_deform(&l).unwrap();
        assert_eq!(out.f,m.f);assert_eq!(out.c,m.c);assert_eq!(out.name,"base");
        assert!((out.volume()-m.volume()).abs()<1e-12);
        assert!(l.set(2,0,0,Vec3::ZERO).is_err());
    }
    #[test]
    fn rbf_matches_controls_and_rejects_singular_system(){
        let c=[Vec3::ZERO,Vec3::X,Vec3::Y];
        let d=[Vec3::Z*0.05,Vec3::ZERO,Vec3::Z*0.02];
        let f=RbfField::fit(&c,&d,0.5,0.).unwrap();
        for (&p,&q) in c.iter().zip(&d){assert!((f.displacement(p)-q).length()<1e-10);}
        assert!(RbfField::fit(&[Vec3::ZERO;2],&d[..2],1.,0.).is_err());
        assert!(RbfField::fit(&[Vec3::ZERO;2],&d[..2],1.,0.001).is_ok());
    }
    #[test]
    fn geodesic_brush_does_not_cross_disconnected_surface(){
        let a=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y],vec![[0,1,2]],[0.5;3]);
        let m=a.add(&a);
        let o=m.geodesic_grab(&[0],0.5,Vec3::Z*0.1).unwrap();
        assert_eq!(o.v[0],Vec3::Z*0.1);
        assert_eq!(&o.v[3..],&m.v[3..]);
    }
    #[test]
    fn harmonic_displacement_respects_anchors(){
        let m=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y],vec![[0,1,2]],[0.5;3]);
        let out=m.laplacian_deform(&[(0,Vec3::ZERO),(1,Vec3::Z*0.2)],8).unwrap();
        assert_eq!(out.v[0],m.v[0]);
        assert_eq!(out.v[1],m.v[1]+Vec3::Z*0.2);
        assert!((out.v[2].z-0.1).abs()<1e-12);
        assert!(m.laplacian_deform(&[(0,Vec3::ZERO),(0,Vec3::X)],1).is_err());
    }
    #[test]
    fn rejects_collapsed_output(){
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        assert!(checked_positions(&m,vec![Vec3::ZERO;m.v.len()]).is_err());
    }
}
