//! Level-zero base mesh selection. Reuses QEM, curvature relaxation and
//! nearest-surface projection. Audits sampled shape error and topology;
//! never silently raises the caller's triangle budget.
use super::{Mesh,Vec3,RefineOptions,Topology,SurfaceDeviation};
use crate::{spatial::Bvh,weld::validate_vertex_links,deform::checked_positions};

#[derive(Clone,Debug)]
pub struct BaseMeshOptions{
    pub target_triangles:usize,
    /// Distances relative to source bounding-box diagonal.
    pub max_sample_error:f64,
    pub max_rms_error:f64,
    pub max_bounds_error:f64,
    pub max_anchor_error:f64,
    pub min_quality:f64,
    pub samples:usize,
    pub polish_passes:usize,
    pub anchors:Vec<Vec3>,
}
impl Default for BaseMeshOptions{
    fn default()->Self{Self{target_triangles:2000,max_sample_error:0.035,
        max_rms_error:0.012,max_bounds_error:0.02,max_anchor_error:0.02,
        min_quality:0.005,samples:4096,polish_passes:2,anchors:Vec::new()}}
}
#[derive(Clone,Debug)]
pub struct BaseMeshReport{
    pub mesh:Mesh,
    pub method:String,
    pub source_triangles:usize,
    pub deviation:SurfaceDeviation,
    pub normalized_max_error:f64,
    pub normalized_rms_error:f64,
    pub normalized_bounds_error:f64,
    pub normalized_anchor_error:f64,
    pub min_quality:f64,
    pub mean_quality:f64,
    pub candidates_evaluated:usize,
}
impl BaseMeshOptions{
    fn check(&self,m:&Mesh)->Result<(),String>{
        let ratio=|x:f64|x.is_finite()&&x>0.&&x<=0.25;
        if !(4..=250_000).contains(&self.target_triangles)
            ||!ratio(self.max_sample_error)||!ratio(self.max_rms_error)
            ||!ratio(self.max_bounds_error)||!ratio(self.max_anchor_error)
            ||!self.min_quality.is_finite()||!(0.0..=1.).contains(&self.min_quality)
            ||!(128..=50_000).contains(&self.samples)||self.polish_passes>4
            ||self.anchors.len()>64||self.anchors.iter().any(|&p|!super::finite(p)){
            return Err("base mesh: invalid triangle budget, tolerances, anchors or work limits".into());
        }
        RefineOptions::default().check(m)
    }
}
/// Per-component Euler characteristic and boundary-loop count, sorted.
/// This catches component loss and many topology changes; it is not a
/// global self-intersection certificate or a proof of geometric equivalence.
fn signature(m:&Mesh)->Result<Vec<(isize,usize)>,String>{
    validate_vertex_links(m)?;
    let top=Topology::new(m,&RefineOptions::default())?;
    let mut ids=vec![usize::MAX;m.v.len()];let mut sig=Vec::new();
    for i in 0..ids.len(){
        if top.adj[i].is_empty(){return Err("base mesh: unused vertex".into());}
        if ids[i]!=usize::MAX{continue;}
        let id=sig.len();let mut stack=vec![i];ids[i]=id;let mut v=0isize;
        while let Some(a)=stack.pop(){
            v+=1;
            for &b in &top.adj[a]{if ids[b]==usize::MAX{ids[b]=id;stack.push(b);}}
        }
        sig.push((v,0));
    }
    for &(a,_) in top.edges.keys(){sig[ids[a]].0-=1;}
    for f in &m.f{sig[ids[f[0] as usize]].0+=1;}
    for ring in m.boundary_loops()?{
        if let Some(&a)=ring.first(){sig[ids[a as usize]].1+=1;}
    }
    sig.sort_unstable();Ok(sig)
}
fn assess(m:Mesh,reference:&Mesh,source_sig:&[(isize,usize)],o:&BaseMeshOptions,
    diagonal:f64,method:&str)->Result<BaseMeshReport,String>{
    if m.f.len()>o.target_triangles||signature(&m)?.as_slice()!=source_sig{
        return Err("base mesh: candidate violates budget or component topology signature".into());
    }
    let names=|m:&Mesh|m.grp().into_iter().map(|g|g.name).collect::<Vec<_>>();
    if names(&m)!=names(reference){return Err("base mesh: candidate changed named groups".into());}
    let deviation=m.surface_deviation(reference,o.samples)?;
    let max=deviation.forward.maximum.max(deviation.reverse.maximum)/diagonal;
    let rms=deviation.forward.rms.max(deviation.reverse.rms)/diagonal;
    let(a,b)=m.bounds();let(c,d)=reference.bounds();
    let bounds=(a-c).length().max((b-d).length())/diagonal;
    let index=Bvh::new(&m)?;
    let mut anchor=0.0f64;
    for &p in &o.anchors{anchor=anchor.max(index.unsigned_distance(p)?/diagonal);}
    let q=m.mesh_quality()?;
    Ok(BaseMeshReport{mesh:m,method:method.into(),source_triangles:reference.f.len(),
        deviation,normalized_max_error:max,normalized_rms_error:rms,normalized_bounds_error:bounds,
        normalized_anchor_error:anchor,min_quality:q.min_triangle_quality,
        mean_quality:q.mean_triangle_quality,candidates_evaluated:0})
}
fn acceptable(r:&BaseMeshReport,o:&BaseMeshOptions)->bool{
    r.normalized_max_error<=o.max_sample_error&&r.normalized_rms_error<=o.max_rms_error
        &&r.normalized_bounds_error<=o.max_bounds_error&&r.normalized_anchor_error<=o.max_anchor_error
        &&r.min_quality>=o.min_quality
}
fn score(r:&BaseMeshReport,o:&BaseMeshOptions)->f64{
    r.normalized_max_error/o.max_sample_error+r.normalized_rms_error/o.max_rms_error
        +r.normalized_bounds_error/o.max_bounds_error+r.normalized_anchor_error/o.max_anchor_error
        +0.25*(1.-r.mean_quality)
}
/// Project movable vertices only, preserving existing boundary, sharp
/// feature, named-layer and color-seam positions. Reject unsafe steps.
fn projected(m:&Mesh,index:&Bvh,limit:f64)->Result<Mesh,String>{
    let o=RefineOptions{feature_angle:60.,color_seam:Some(0.),..Default::default()};
    let top=Topology::new(m,&o)?;
    let mut v=m.v.clone();
    for(i,p)in v.iter_mut().enumerate(){
        if top.locked[i]{continue;}
        if let Some(h)=index.nearest(*p,limit)?{*p=h.point;}
    }
    checked_positions(m,v)
}
impl Mesh{
    /// Return the best acceptable candidate among QEM and bounded
    /// curvature-aware position-only edits. Exact source attributes are
    /// preserved by native QEM provenance; no UV or rig transfer.
    /// If no candidate satisfies the specified quality thresholds, fail.
    pub fn build_base_mesh(&self,o:&BaseMeshOptions)->Result<BaseMeshReport,String>{
        o.check(self)?;
        let source_sig=signature(self)?;
        let(a,b)=self.bounds();let diagonal=(b-a).length();
        if !diagonal.is_finite()||diagonal<=1e-10{return Err("base mesh: degenerate bounds".into());}
        let source=Bvh::new(self)?;
        for &p in &o.anchors{
            if source.unsigned_distance(p)?/diagonal>o.max_anchor_error*0.5{
                return Err("base mesh: anchor not sufficiently close to source surface".into());
            }
        }
        let qem=self.decimate_qem(o.target_triangles)?;
        let mut candidates=vec![("qem",qem.clone())];
        if o.polish_passes>0{
            let cfg=RefineOptions{iterations:o.polish_passes,strength:0.35,feature_angle:60.,
                color_seam:Some(0.),max_displacement:diagonal*o.max_sample_error*0.5,..Default::default()};
            if let Ok(relaxed)=qem.curvature_relax(4.,&cfg){
                if let Ok(p)=projected(&relaxed,&source,diagonal*o.max_sample_error){
                    candidates.push(("curvature_relax_projected",p));
                }
                candidates.push(("curvature_relax",relaxed));
            }
            if let Ok(p)=projected(&qem,&source,diagonal*o.max_sample_error){
                candidates.push(("qem_projected",p));
            }
        }
        let mut best:Option<BaseMeshReport>=None;let mut nearest:Option<BaseMeshReport>=None;
        let count=candidates.len();
        for (name,m) in candidates{
            let Ok(r)=assess(m,self,&source_sig,o,diagonal,name)else{continue;};
            if acceptable(&r,o)&&best.as_ref().map_or(true,|b|score(&r,o)<score(b,o)){
                best=Some(r.clone());
            }
            if nearest.as_ref().map_or(true,|b|score(&r,o)<score(b,o)){nearest=Some(r);}
        }
        if let Some(mut r)=best{r.candidates_evaluated=count;return Ok(r);}
        Err(match nearest{
            Some(r)=>format!("base mesh: no candidate passes quality limits; best sampled max {:.5}, RMS {:.5}, bounds {:.5}, anchor {:.5}, min quality {:.5}; adjust target or explicit tolerances",
                r.normalized_max_error,r.normalized_rms_error,r.normalized_bounds_error,r.normalized_anchor_error,r.min_quality),
            None=>"base mesh: no candidate preserves indexed topology and named groups".into(),
        })
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn budgeted_sphere_preserves_shape_and_topology(){
        let m=crate::prims::icosphere(1.,3,[0.5;3]).named("base");
        let o=BaseMeshOptions{target_triangles:400,anchors:vec![m.v[0]],
            max_sample_error:0.08,max_rms_error:0.04,max_bounds_error:0.06,
            max_anchor_error:0.06,samples:512,..Default::default()};
        let r=m.build_base_mesh(&o).unwrap();
        assert!(r.mesh.f.len()<=400);
        assert_eq!(signature(&r.mesh).unwrap(),signature(&m).unwrap());
        assert!(acceptable(&r,&o));
        assert_eq!(r.mesh.grp()[0].name,"base");
        let tight=BaseMeshOptions{max_sample_error:1e-8,max_rms_error:1e-8,..o.clone()};
        assert!(m.build_base_mesh(&tight).is_err());
    }
    #[test]
    fn identity_and_invalid_budget(){
        let m=crate::prims::icosphere(1.,2,[0.5;3]);
        let o=BaseMeshOptions{target_triangles:m.f.len(),polish_passes:0,samples:512,..Default::default()};
        let r=m.build_base_mesh(&o).unwrap();
        assert_eq!(m.f,r.mesh.f);assert_eq!(m.v,r.mesh.v);
        assert!(r.normalized_max_error<1e-10);
        assert!(m.build_base_mesh(&BaseMeshOptions{target_triangles:0,..o}).is_err());
    }
}
