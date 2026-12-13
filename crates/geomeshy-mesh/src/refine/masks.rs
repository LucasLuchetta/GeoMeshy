//! Reusable topology-bound masks and automatic local roughness detection.
use super::{Mesh,Vec3,Topology,Filter,RefineOptions,refine,median};
use std::{collections::BinaryHeap,cmp::Ordering,sync::Arc};

/// A weight per indexed vertex. The exact rest positions and connectivity
/// are retained to reject accidental reuse on another mesh or remeshed asset.
#[derive(Clone,Debug)]
pub struct RefineMask {
    rest:Arc<Mesh>,
    weights:Arc<Vec<f64>>,
}
#[derive(Clone,Copy,Debug)]
pub struct MaskStats {
    pub vertices:usize,
    pub affected:usize,
    pub maximum:f64,
    pub mean:f64,
}
impl RefineMask {
    pub fn new(m:&Mesh,weights:Vec<f64>)->Result<Self,String>{
        RefineOptions::default().check(m)?;
        if weights.len()!=m.v.len()||weights.iter().any(|&w|!w.is_finite()||!(0.0..=1.0).contains(&w)){
            return Err("refine mask: exactly one finite weight in 0..1 per vertex required".into());
        }
        Ok(Self{rest:Arc::new(m.clone()),weights:Arc::new(weights)})
    }
    pub fn weights(&self)->&[f64]{&self.weights}
    pub(super) fn matches(&self,m:&Mesh)->bool{self.rest.v==m.v&&self.rest.f==m.f}
    /// Explicitly rebind to changed positions with identical connectivity.
    /// This is an index transfer, not spatial correspondence estimation.
    pub fn rebind(&self,m:&Mesh)->Result<Self,String>{
        if self.rest.f!=m.f||self.rest.v.len()!=m.v.len(){return Err("mask rebind: identical topology required".into());}
        Self::new(m,self.weights.as_ref().clone())
    }
    pub fn stats(&self)->MaskStats{
        let n=self.weights.len();
        MaskStats{vertices:n,affected:self.weights.iter().filter(|&&w|w>0.).count(),
            maximum:self.weights.iter().copied().fold(0.,f64::max),
            mean:self.weights.iter().sum::<f64>()/n.max(1) as f64}
    }
    pub fn combine(&self,b:&Self,mode:&str)->Result<Self,String>{
        if !self.matches(&b.rest){return Err("mask combine: different rest geometry".into());}
        let op:fn(f64,f64)->f64=match mode{
            "union"=>f64::max,"intersection"=>f64::min,
            "multiply"=>|a,b|a*b,"subtract"=>|a,b|a*(1.-b),
            _=>return Err("mask combine: union/intersection/multiply/subtract expected".into()),
        };
        Ok(Self{rest:self.rest.clone(),weights:Arc::new(self.weights.iter().zip(b.weights.iter()).map(|(&a,&b)|op(a,b)).collect())})
    }
    pub fn invert(&self)->Self{
        Self{rest:self.rest.clone(),weights:Arc::new(self.weights.iter().map(|w|1.-w).collect())}
    }
    /// Grow/feather a mask by max propagation with distance attenuation.
    /// Respects the same topology barriers as geodesic masks. Locked
    /// vertices are cleared; diffusion cannot cross them.
    pub fn feather(&self,radius:f64,o:&RefineOptions)->Result<Self,String>{
        o.check(&self.rest)?;
        if !radius.is_finite()||radius<=1e-8{return Err("mask feather: positive finite radius required".into());}
        let top=Topology::new(&self.rest,o)?;
        let start:Vec<_>=self.weights.iter().enumerate().filter_map(|(i,&w)|{
            (!top.locked[i]&&w>0.).then_some((i,(1.-w)*radius))
        }).collect();
        let dist=distances(&self.rest,&top,&start,radius)?;
        let weights=dist.iter().map(|&d|(1.-d/radius).clamp(0.,1.)).collect();
        Ok(Self{rest:self.rest.clone(),weights:Arc::new(weights)})
    }
}
#[derive(Clone,Copy)]
struct Entry {d:f64,i:usize}
impl PartialEq for Entry{fn eq(&self,b:&Self)->bool{self.d.total_cmp(&b.d)==Ordering::Equal&&self.i==b.i}}
impl Eq for Entry{}
impl PartialOrd for Entry{fn partial_cmp(&self,b:&Self)->Option<Ordering>{Some(self.cmp(b))}}
impl Ord for Entry{fn cmp(&self,b:&Self)->Ordering{b.d.total_cmp(&self.d).then_with(||b.i.cmp(&self.i))}}
fn distances(m:&Mesh,top:&Topology,seeds:&[(usize,f64)],radius:f64)->Result<Vec<f64>,String>{
    let mut d=vec![f64::INFINITY;m.v.len()];
    let mut heap=BinaryHeap::new();
    for &(i,x) in seeds{
        if i>=m.v.len()||top.locked[i]||!x.is_finite()||x<0.||x>radius{
            return Err("geodesic mask: invalid or protected seed".into());
        }
        if x<d[i]{d[i]=x;heap.push(Entry{d:x,i});}
    }
    let mut visits=0usize;
    while let Some(Entry{d:x,i})=heap.pop(){
        if x>d[i]{continue;}
        visits+=top.adj[i].len();
        if visits>4_000_000{return Err("geodesic mask: traversal budget exceeded".into());}
        for &j in &top.adj[i]{
            if top.locked[j]{continue;}
            let y=x+(m.v[i]-m.v[j]).length();
            if y<=radius&&y<d[j]{d[j]=y;heap.push(Entry{d:y,i:j});}
        }
    }
    Ok(d)
}
impl Mesh{
    /// Compact spatial mask over a continuous polyline, with no geometry edits.
    pub fn spatial_mask(&self,path:&[Vec3],radius:f64)->Result<RefineMask,String>{
        RefineOptions::default().check(self)?;
        RefineMask::new(self,super::stroke_mask(self,path,radius)?)
    }
    /// Multi-source edge-geodesic falloff. Open boundaries, hard features,
    /// protected color/layer seams and unselected vertices are traversal
    /// barriers. Radius is path length, not Euclidean distance.
    pub fn geodesic_mask(&self,seeds:&[usize],radius:f64,o:&RefineOptions)->Result<RefineMask,String>{
        o.check(self)?;
        if seeds.is_empty()||seeds.len()>4096||!radius.is_finite()||radius<=1e-8{
            return Err("geodesic mask: 1..4096 seeds and positive finite radius required".into());
        }
        let top=Topology::new(self,o)?;
        let start:Vec<_>=seeds.iter().map(|&i|(i,0.)).collect();
        let dist=distances(self,&top,&start,radius)?;
        RefineMask::new(self,dist.iter().map(|&d|(1.-(d/radius).powi(2)).clamp(0.,1.).powi(3)).collect())
    }
    /// Approximate high-frequency roughness: compare signed local normal
    /// residuals with neighboring residuals, normalized by mean edge length.
    /// Continuous curvature tends to cancel; sharp features may still be
    /// detected unless protected. This is not an anatomical classifier.
    pub fn roughness_values(&self,o:&RefineOptions)->Result<Vec<f64>,String>{
        o.check(self)?;
        let top=Topology::new(self,o)?;
        let normals=top.normals(self);
        let residual:Vec<_>=(0..self.v.len()).map(|i|{
            if top.adj[i].is_empty(){return 0.;}
            (top.mean(self,i)-self.v[i]).dot(normals[i])/top.local_length(self,i).max(1e-12)
        }).collect();
        Ok((0..self.v.len()).map(|i|{
            if top.locked[i]||top.adj[i].is_empty(){return 0.;}
            let ns:Vec<_>=top.adj[i].iter().filter(|&&j|!top.locked[j]).map(|&j|residual[j]).collect();
            // A lone free vertex still needs a usable noise estimate.
            let baseline=if ns.is_empty(){0.}else{median(ns)};
            (residual[i]-baseline).abs()
        }).collect())
    }
    /// Smoothstep selection between dimensionless low/high roughness.
    pub fn roughness_mask(&self,low:f64,high:f64,o:&RefineOptions)->Result<RefineMask,String>{
        if !low.is_finite()||!high.is_finite()||low<0.||high<=low{
            return Err("roughness mask: finite 0 <= low < high required".into());
        }
        let v=self.roughness_values(o)?;
        RefineMask::new(self,v.into_iter().map(|x|{let t=((x-low)/(high-low)).clamp(0.,1.);t*t*(3.-2.*t)}).collect())
    }
    pub fn refine_masked(&self,filter:Filter,mask:&RefineMask,o:&RefineOptions)->Result<Mesh,String>{
        if !mask.matches(self){return Err("refine masked: mask belongs to different rest geometry; explicitly rebind if topology is unchanged".into());}
        refine(self,filter,o,&mask.weights)
    }
    pub fn geodesic_polish(&self,seeds:&[usize],radius:f64,o:&RefineOptions)->Result<Mesh,String>{
        let mask=self.geodesic_mask(seeds,radius,o)?;
        self.refine_masked(Filter::Bilateral,&mask,o)
    }
    /// Detect once on rest positions, optionally feather along connectivity,
    /// then apply bilateral smoothing only in the selected region.
    pub fn adaptive_polish(&self,low:f64,high:f64,feather:f64,o:&RefineOptions)->Result<Mesh,String>{
        if !feather.is_finite()||feather<0.{return Err("adaptive polish: nonnegative feather radius required".into());}
        let mask=self.roughness_mask(low,high,o)?;
        let mask=if feather>0.{mask.feather(feather,o)?}else{mask};
        self.refine_masked(Filter::Bilateral,&mask,o)
    }
    /// Signed normal displacement inside a mask. Useful for restoring
    /// local volume, rounding edges or carefully inflating depressions.
    pub fn inflate_masked(&self,mask:&RefineMask,amount:f64,o:&RefineOptions)->Result<Mesh,String>{
        if !mask.matches(self)||!amount.is_finite()||amount.abs()>1e6{return Err("inflate masked: matching mask and finite displacement required".into());}
        o.check(self)?;
        let top=Topology::new(self,o)?;
        let mut out=self.clone();
        for _ in 0..o.iterations{
            let delta:Vec<_>=top.normals(&out).iter().zip(mask.weights.iter())
                .map(|(&n,&w)|n*(amount*w*o.strength/o.iterations as f64)).collect();
            out=super::advance(&out,self,&top,&delta,o)?;
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::prims;
    fn fan(z:f64)->Mesh{
        Mesh::new(vec![Vec3::new(-1.,-1.,0.),Vec3::new(1.,-1.,0.),Vec3::new(1.,1.,0.),
            Vec3::new(-1.,1.,0.),Vec3::new(0.,0.,z)],vec![[0,1,4],[1,2,4],[2,3,4],[3,0,4]],[0.5;3])
    }
    fn opts()->RefineOptions{RefineOptions{feature_angle:180.,iterations:3,..Default::default()}}
    #[test]
    fn geodesic_does_not_cross_disconnected_nearby_surfaces(){
        let a=fan(0.2);let b=a.move_by(0.,0.,0.01);let m=a.add(&b);
        let mask=m.geodesic_mask(&[4],10.,&opts()).unwrap();
        assert_eq!(mask.weights()[4],1.);
        assert_eq!(&mask.weights()[5..],&[0.;5]);
        assert!(m.geodesic_mask(&[0],1.,&opts()).is_err());
        let n=m.geodesic_polish(&[4],10.,&opts()).unwrap();
        assert_eq!(&n.v[5..],&m.v[5..]);assert!(n.v[4].z<m.v[4].z);
    }
    #[test]
    fn mask_composition_and_explicit_rebind(){
        let m=fan(0.2);
        let a=m.spatial_mask(&[m.v[4]],0.5).unwrap();
        let b=a.invert();
        assert_eq!(a.combine(&b,"multiply").unwrap().stats().affected,0);
        let n=m.refine_masked(Filter::Laplacian,&a,&opts()).unwrap();
        assert!(n.refine_masked(Filter::Laplacian,&a,&opts()).is_err());
        assert!(a.rebind(&n).is_ok());
    }
    #[test]
    fn roughness_distinguishes_flat_and_raised_vertex(){
        let flat=fan(0.);let rough=fan(0.2);let o=opts();
        assert_eq!(flat.roughness_mask(0.01,0.1,&o).unwrap().stats().affected,0);
        let mask=rough.roughness_mask(0.01,0.1,&o).unwrap();
        assert!(mask.weights()[4]>0.9);
        let out=rough.adaptive_polish(0.01,0.1,0.,&o).unwrap();
        assert!(out.v[4].z<rough.v[4].z);
        assert_eq!(&out.v[..4],&rough.v[..4]);
    }
    #[test]
    fn feather_respects_protection_and_inflate_keeps_topology(){
        let m=prims::icosphere(1.,2,[0.5;3]);let o=opts();
        let mask=m.geodesic_mask(&[0],0.001,&o).unwrap();
        let grow=mask.feather(0.6,&o).unwrap();
        assert!(grow.stats().affected>mask.stats().affected);
        let n=m.inflate_masked(&grow,0.02,&o).unwrap();
        assert_eq!(m.f,n.f);assert!((n.v[0]-m.v[0]).dot(m.v[0])>0.);
        assert!(m.refine_masked(Filter::Bilateral,&RefineMask::new(&m,vec![0.;m.v.len()]).unwrap(),&o).unwrap().v==m.v);
    }
}
