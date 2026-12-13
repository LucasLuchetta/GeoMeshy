//! Comparative diagnostics. The report measures geometry, not artistic
//! quality, and is not a global self-intersection certificate.
use super::{Mesh,Vec3,RefineOptions,Topology,normal};
use crate::{spatial::Bvh,edge_edit::quality};
#[derive(Clone,Copy,Debug)]
pub struct RefinementReport{
    pub vertices:usize,pub triangles:usize,pub moved_vertices:usize,
    pub rms_displacement:f64,pub p95_displacement:f64,pub max_displacement:f64,
    pub max_face_rotation_deg:f64,
    pub area_before:f64,pub area_after:f64,
    pub min_quality_before:f64,pub min_quality_after:f64,
    pub mean_quality_before:f64,pub mean_quality_after:f64,
    pub roughness_before:f64,pub roughness_after:f64,
    /// Sum of absolute component volumes for closed components only.
    /// None if any referenced component is open.
    pub volume_before:Option<f64>,pub volume_after:Option<f64>,
    pub max_component_volume_relative_change:Option<f64>,
}
fn component_volumes(m:&Mesh,top:&Topology)->Option<Vec<f64>>{
    if top.edges.values().any(|f|f.len()!=2){return None;}
    let mut id=vec![usize::MAX;m.v.len()];
    let mut origins=Vec::new();
    for i in 0..id.len(){
        if id[i]!=usize::MAX||top.adj[i].is_empty(){continue;}
        let k=origins.len();origins.push(m.v[i]);id[i]=k;
        let mut stack=vec![i];
        while let Some(v)=stack.pop(){
            for &j in &top.adj[v]{if id[j]==usize::MAX{id[j]=k;stack.push(j);}}
        }
    }
    let mut vol=vec![0.;origins.len()];
    for f in &m.f{
        let k=id[f[0] as usize];
        let [a,b,c]=f.map(|i|m.v[i as usize]-origins[k]);
        vol[k]+=a.dot(b.cross(c))/6.;
    }
    Some(vol)
}
fn rms_roughness(m:&Mesh,top:&Topology)->f64{
    // Compare normal residuals against a neighborhood median using the
    // same locked set on both inputs. Unlike a new independent mask,
    // changed face angles cannot silently alter the measured population.
    let n=top.normals(m);
    let v:Vec<_>=(0..m.v.len()).map(|i|{
        (top.mean(m,i)-m.v[i]).dot(n[i])/top.local_length(m,i).max(1e-12)
    }).collect();
    let mut sum=0.;let mut count=0usize;
    for i in 0..v.len(){
        if top.locked[i]{continue;}
        let ns:Vec<_>=top.adj[i].iter().filter(|&&j|!top.locked[j]).map(|&j|v[j]).collect();
        let base=if ns.is_empty(){0.}else{super::median(ns)};
        sum+=(v[i]-base).powi(2);count+=1;
    }
    (sum/count.max(1) as f64).sqrt()
}
impl Mesh{
    /// Compare position-only edits with the exact source connectivity.
    /// Roughness uses the source's protection configuration on both
    /// inputs; volume is absolute per component, not geometric union.
    pub fn refinement_report(&self,reference:&Mesh,o:&RefineOptions)->Result<RefinementReport,String>{
        o.check(self)?;o.check(reference)?;
        if self.f!=reference.f||self.v.len()!=reference.v.len(){
            return Err("refinement_report: identical indexed connectivity required".into());
        }
        let top=Topology::new(reference,o)?;
        let mut ds:Vec<_>=self.v.iter().zip(&reference.v).map(|(&a,&b)|(a-b).length()).collect();
        let rms=(ds.iter().map(|x|x*x).sum::<f64>()/ds.len().max(1) as f64).sqrt();
        let moved=ds.iter().filter(|&&x|x>1e-12).count();
        ds.sort_by(f64::total_cmp);
        let p95=ds[((ds.len()*95).div_ceil(100)).saturating_sub(1)];
        let mut area_before=0.;let mut area_after=0.;
        let mut min_before=1.0f64;let mut min_after=1.0f64;
        let mut sum_before=0.;let mut sum_after=0.;let mut angle=0.0f64;
        for (i,&f) in self.f.iter().enumerate(){
            let a=reference.face_cross(i);let b=self.face_cross(i);
            area_before+=a.length()*0.5;area_after+=b.length()*0.5;
            angle=angle.max(normal(a).dot(normal(b)).clamp(-1.,1.).acos().to_degrees());
            let x=quality(&reference.v,f);let y=quality(&self.v,f);
            min_before=min_before.min(x);min_after=min_after.min(y);
            sum_before+=x;sum_after+=y;
        }
        let n=self.f.len() as f64;
        let (before,after,change)=match (component_volumes(reference,&top),component_volumes(self,&top)){
            (Some(a),Some(b))=>{
                let change=if a.iter().any(|x|x.abs()<1e-20){None}else{
                    Some(a.iter().zip(&b).map(|(&x,&y)|(y-x).abs()/x.abs()).fold(0.,f64::max))
                };
                (Some(a.iter().map(|x|x.abs()).sum()),Some(b.iter().map(|x|x.abs()).sum()),change)
            }
            _=>(None,None,None)
        };
        Ok(RefinementReport{vertices:self.v.len(),triangles:self.f.len(),moved_vertices:moved,
            rms_displacement:rms,p95_displacement:p95,max_displacement:*ds.last().unwrap(),
            max_face_rotation_deg:angle,area_before,area_after,min_quality_before:min_before,min_quality_after:min_after,
            mean_quality_before:sum_before/n,mean_quality_after:sum_after/n,
            roughness_before:rms_roughness(reference,&top),roughness_after:rms_roughness(self,&top),
            volume_before:before,volume_after:after,max_component_volume_relative_change:change})
    }
}
#[derive(Clone,Copy,Debug)]
pub struct Deviation{
    pub samples:usize,pub rms:f64,pub maximum:f64,
}
#[derive(Clone,Copy,Debug)]
pub struct SurfaceDeviation{
    pub forward:Deviation,pub reverse:Deviation,
}
fn samples(m:&Mesh,b:&Bvh,limit:usize)->Result<Deviation,String>{
    // Combine vertices and triangle centroids; choose deterministic
    // evenly spaced indices. Not uniform area sampling or exact Hausdorff.
    let n=m.v.len()+m.f.len();let k=n.min(limit);
    let mut sum=0.;let mut max=0.0f64;
    for i in 0..k{
        let j=i*n/k;
        let p:Vec3=if j<m.v.len(){m.v[j]}else{m.centroid(j-m.v.len())};
        let d=b.unsigned_distance(p)?;
        sum+=d*d;max=max.max(d);
    }
    Ok(Deviation{samples:k,rms:(sum/k.max(1) as f64).sqrt(),maximum:max})
}
impl Mesh{
    /// Bidirectional nearest-triangle distances, including different
    /// topologies. Sampling budget is per direction. No exact Hausdorff
    /// bound; small missed features can be absent from the sample set.
    pub fn surface_deviation(&self,reference:&Mesh,max_samples:usize)->Result<SurfaceDeviation,String>{
        if !(1..=50_000).contains(&max_samples){return Err("surface_deviation: sample budget 1..50k required".into());}
        let a=Bvh::new(self)?;let b=Bvh::new(reference)?;
        Ok(SurfaceDeviation{forward:samples(self,&b,max_samples)?,reverse:samples(reference,&a,max_samples)?})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::prims;
    #[test]
    fn identity_has_zero_displacement_and_volume_change(){
        let m=prims::icosphere(1.,2,[0.5;3]);
        let q=m.refinement_report(&m,&RefineOptions::default()).unwrap();
        assert_eq!(q.moved_vertices,0);assert_eq!(q.max_displacement,0.);
        assert_eq!(q.max_component_volume_relative_change,Some(0.));
        assert!((q.volume_after.unwrap()-m.volume()).abs()<1e-10);
        assert_eq!(q.roughness_before,q.roughness_after);
    }
    #[test]
    fn report_measures_scaling_and_open_volume_is_absent(){
        let a=prims::box_(1.,1.,1.,[0.5;3]);let b=a.scale(0.9,0.9,0.9);
        let q=b.refinement_report(&a,&RefineOptions::default()).unwrap();
        assert!((q.area_after/q.area_before-0.81).abs()<1e-10);
        assert!((q.max_component_volume_relative_change.unwrap()-0.271).abs()<1e-10);
        let p=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y],vec![[0,1,2]],[0.5;3]);
        assert_eq!(p.refinement_report(&p,&RefineOptions::default()).unwrap().volume_before,None);
        assert!(p.refinement_report(&a,&RefineOptions::default()).is_err());
    }
    #[test]
    fn bidirectional_deviation_measures_parallel_triangles(){
        let a=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y],vec![[0,1,2]],[0.5;3]);
        let b=a.move_by(0.,0.,0.1);
        let q=b.surface_deviation(&a,100).unwrap();
        assert_eq!(q.forward.samples,4);assert_eq!(q.reverse.samples,4);
        assert!((q.forward.maximum-0.1).abs()<1e-12);
        assert!((q.reverse.rms-0.1).abs()<1e-12);
        assert!(a.surface_deviation(&b,0).is_err());
    }
}
