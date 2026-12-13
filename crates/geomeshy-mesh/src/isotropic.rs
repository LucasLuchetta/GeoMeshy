//! Feature-aware, iterative triangle remeshing with optional reprojection.
use std::collections::{BTreeMap,BTreeSet};
use crate::{Mesh,Vec3};
use crate::edge_edit::{check,locked_vertices,quality};
use crate::spatial::Bvh;

#[derive(Clone,Copy,Debug)]
pub struct RemeshOptions {
    pub target_length:f64,
    pub iterations:usize,
    pub feature_angle:f64,
    pub relax_strength:f64,
    pub reproject:bool,
}
impl Default for RemeshOptions {
    fn default()->Self {
        Self{target_length:0.05,iterations:3,feature_angle:45.,relax_strength:0.5,reproject:true}
    }
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MeshQuality {
    pub edges:usize,
    pub min_edge:f64,
    pub mean_edge:f64,
    pub max_edge:f64,
    pub edge_cv:f64,
    pub min_triangle_quality:f64,
    pub mean_triangle_quality:f64,
}

fn finite(p:Vec3)->bool {p.x.is_finite()&&p.y.is_finite()&&p.z.is_finite()}
fn safe_step(before:&Mesh,after:&Mesh)->bool {
    after.v.iter().all(|&p|finite(p))&&(0..before.f.len()).all(|i|{
        let a=before.face_cross(i);let b=after.face_cross(i);
        let (x,y)=(a.length(),b.length());
        y.is_finite()&&y>x*1e-6&&y>1e-20&&a.dot(b)>0.2*x*y
    })
}
fn relax(m:&Mesh,strength:f64,angle:f64,index:Option<&Bvh>,max_distance:f64)->Result<Mesh,String>{
    check(m,angle)?;
    if !strength.is_finite()||!(0.0..=1.0).contains(&strength){
        return Err("tangential_relax: strength must be in 0..1".into());
    }
    let locked=locked_vertices(m,angle);
    let mut neighbors=vec![BTreeSet::new();m.v.len()];
    let mut normals=vec![Vec3::ZERO;m.v.len()];
    for (i,&[a,b,c]) in m.f.iter().enumerate(){
        let n=m.face_cross(i);
        for (a,b,c) in [(a,b,c),(b,c,a),(c,a,b)]{
            neighbors[a as usize].extend([b,c]);
            normals[a as usize]+=n;
        }
    }
    let mut moves=vec![Vec3::ZERO;m.v.len()];
    for i in 0..m.v.len(){
        if locked[i]||neighbors[i].is_empty(){continue;}
        let mut mean=Vec3::ZERO;
        for &j in &neighbors[i]{mean+=m.v[j as usize];}
        let delta=mean/neighbors[i].len() as f64-m.v[i];
        let len=normals[i].length();
        if len>1e-20&&len.is_finite(){
            let n=normals[i]/len;
            moves[i]=(delta-n*delta.dot(n))*strength;
        }
    }
    // Backtracking: each retry evaluates the full Jacobi update on the same
    // original positions. Reprojection is reapplied at every retry, rather
    // than interpolating between already projected points off the surface.
    for trial in 0..8 {
        let factor=0.5f64.powi(trial);
        let mut out=m.clone();
        let mut missed=false;
        for (i,p) in out.v.iter_mut().enumerate(){
            if locked[i]||neighbors[i].is_empty(){continue;}
            let q=*p+moves[i]*factor;
            if let Some(bvh)=index{
                if let Some(hit)=bvh.nearest(q,max_distance)?{*p=hit.point;}
                else{missed=true;break;}
            }else{*p=q;}
        }
        if !missed&&safe_step(m,&out){return Ok(out);}
    }
    Err("tangential_relax: no safe step after 8 attempts; reduce strength or change target length".into())
}

impl Mesh {
    /// Local Jacobi tangential relaxation, with boundary, feature and
    /// attribute-seam vertices fixed. This does not project onto a target.
    pub fn tangential_relax(&self,strength:f64,iterations:usize,feature_angle:f64)->Result<Mesh,String>{
        if !(1..=16).contains(&iterations){return Err("tangential_relax: iterations must be 1..16".into());}
        let mut out=self.clone();
        for _ in 0..iterations{out=relax(&out,strength,feature_angle,None,0.)?;}
        Ok(out)
    }

    /// Split > 4/3 target, collapse < 4/5 target, improve diagonals, then
    /// relax tangentially and optionally project movable vertices onto an
    /// immutable BVH of the original triangle surface. This is a bounded
    /// heuristic: protected edges and topology can prevent convergence.
    pub fn isotropic_remesh(&self,o:RemeshOptions)->Result<Mesh,String>{
        if !o.target_length.is_finite()||o.target_length<=1e-7||o.target_length>1e10
            ||!(1..=8).contains(&o.iterations)||!o.relax_strength.is_finite()
            ||!(0.0..=1.0).contains(&o.relax_strength){
            return Err("isotropic_remesh: target_length in (1e-7,1e10], iterations 1..8, strength 0..1 required".into());
        }
        check(self,o.feature_angle)?;
        let index=if o.reproject{Some(Bvh::new(self)?)}else{None};
        let mut out=self.clone();
        for _ in 0..o.iterations{
            out=out.split_long_edges(o.target_length*4.0/3.0)?;
            out=out.collapse_short_edges(o.target_length*0.8,o.feature_angle)?;
            out=out.flip_edges(o.feature_angle)?;
            out=relax(&out,o.relax_strength,o.feature_angle,index.as_ref(),o.target_length*2.0)?;
        }
        Ok(out)
    }

    /// Report unique indexed edge lengths and normalized triangle quality
    /// (1 = equilateral, near 0 = degenerate). CV is standard deviation / mean.
    pub fn mesh_quality(&self)->Result<MeshQuality,String>{
        check(self,180.)?;
        let mut edges=BTreeMap::new();
        let mut min_q=1.0f64;
        let mut sum_q=0.0;
        for &[a,b,c] in &self.f{
            let q=quality(&self.v,[a,b,c]).clamp(0.,1.);
            min_q=min_q.min(q);sum_q+=q;
            for (a,b) in [(a,b),(b,c),(c,a)]{
                edges.entry((a.min(b),a.max(b))).or_insert_with(||(self.v[a as usize]-self.v[b as usize]).length());
            }
        }
        let n=edges.len() as f64;
        let mean=edges.values().sum::<f64>()/n;
        let var=edges.values().map(|x|(x-mean).powi(2)).sum::<f64>()/n;
        Ok(MeshQuality{edges:edges.len(),
            min_edge:edges.values().copied().fold(f64::INFINITY,f64::min),
            max_edge:edges.values().copied().fold(0.0f64,f64::max),
            mean_edge:mean,edge_cv:var.sqrt()/mean,
            min_triangle_quality:min_q,mean_triangle_quality:sum_q/self.f.len() as f64})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims;
    #[test]
    fn quality_reports_equilateral_triangle(){
        let m=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::new(0.5,3.0f64.sqrt()*0.5,0.)],
            vec![[0,1,2]],[0.5;3]);
        let q=m.mesh_quality().unwrap();
        assert_eq!(q.edges,3);
        assert!((q.mean_edge-1.).abs()<1e-12);
        assert!(q.edge_cv<1e-12);
        assert!((q.min_triangle_quality-1.).abs()<1e-12);
    }
    #[test]
    fn relaxation_preserves_boundary_and_improves_irregular_planar_fan(){
        let m=Mesh::new(vec![Vec3::new(-1.,-1.,0.),Vec3::new(1.,-1.,0.),
            Vec3::new(1.,1.,0.),Vec3::new(-1.,1.,0.),Vec3::new(0.4,0.2,0.)],
            vec![[0,1,4],[1,2,4],[2,3,4],[3,0,4]],[0.5;3]);
        let out=m.tangential_relax(0.5,3,45.).unwrap();
        assert_eq!(out.f,m.f);
        assert_eq!(&out.v[..4],&m.v[..4]);
        assert!(out.v[4].length()<m.v[4].length());
        assert!(out.mesh_quality().unwrap().min_triangle_quality>m.mesh_quality().unwrap().min_triangle_quality);
    }
    #[test]
    fn remeshing_preserves_cube_features_and_volume(){
        let m=prims::box_(1.,1.,1.,[0.5;3]).named("cube");
        let o=RemeshOptions{target_length:0.45,iterations:2,..Default::default()};
        let out=m.isotropic_remesh(o).unwrap();
        assert!(out.f.len()>m.f.len());
        assert!(out.boundary_loops().unwrap().is_empty());
        assert!((out.volume()-m.volume()).abs()<1e-9);
        assert_eq!(out.name,"cube");
        let b=Bvh::new(&m).unwrap();
        for p in &out.v{assert!(b.nearest(*p,1.).unwrap().unwrap().distance<1e-9);}
    }
    #[test]
    fn invalid_options_are_rejected(){
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        assert!(m.isotropic_remesh(RemeshOptions{iterations:0,..Default::default()}).is_err());
        assert!(m.tangential_relax(-1.,1,45.).is_err());
    }
}
