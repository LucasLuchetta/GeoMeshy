//! Local facial editing, feature interfaces and topology-compatible morphs.
use std::{collections::{BTreeMap,BTreeSet},sync::Arc};
use crate::{Mesh,Vec3,deform::{check_input,checked_positions,RbfField},
    sculpt::Brush,spatial::Bvh,weld::validate_vertex_links};

impl Mesh{
    /// Gaussian RBF fitting of authored spatial controls, not detection.
    pub fn landmark_fit(&self,source:&[Vec3],target:&[Vec3],sigma:f64,regularization:f64)->Result<Mesh,String>{
        if source.len()!=target.len()||source.is_empty()||source.len()>64{return Err("landmark_fit: 1..64 paired points required".into());}
        let delta:Vec<_>=source.iter().zip(target).map(|(&a,&b)|b-a).collect();
        self.rbf_deform(&RbfField::fit(source,&delta,sigma,regularization)?)
    }
    /// Directed interface loops for a layer, using ORIGINAL mesh indices.
    pub fn facial_edge_loops(&self,name:&str)->Result<Vec<Vec<u32>>,String>{
        validate_vertex_links(self)?;
        let groups:Vec<_>=self.grp().into_iter().filter(|g|g.name==name).collect();
        if groups.is_empty(){return Err(format!("unknown layer '{name}'"));}
        let mut edges=BTreeMap::<(u32,u32),(usize,u32,u32)>::new();
        for g in groups{for &[a,b,c] in &self.f[g.start..g.end]{
            for (a,b) in [(a,b),(b,c),(c,a)]{edges.entry((a.min(b),a.max(b))).or_insert((0,a,b)).0+=1;}
        }}
        let mut next=BTreeMap::new();let mut incoming=BTreeSet::new();
        for (_, (n,a,b)) in edges{
            if n==1&&(next.insert(a,b).is_some()||!incoming.insert(b)){return Err("branching layer interface".into());}
        }
        let mut out=Vec::new();
        while let Some((&start,_))=next.iter().next(){
            let mut p=start;let mut ring=vec![p];
            loop{p=next.remove(&p).ok_or("open interface path")?;if p==start{break;}ring.push(p);}
            out.push(ring);
        }
        Ok(out)
    }
    /// Conforming selective midpoint splits; does not invent new detail.
    pub fn adaptive_subdivision(&self,center:Vec3,radii:Vec3,length:f64,iterations:usize,max:usize)->Result<Mesh,String>{
        let brush=Brush::new(center,radii)?;
        if !length.is_finite()||length<=1e-8||!(1..=8).contains(&iterations)||max>250_000||self.f.len()>max{
            return Err("adaptive_subdivision: invalid length, iterations or triangle budget".into());
        }
        let mut m=self.clone();
        for _ in 0..iterations{
            let n=m.split_edges_where(|a,b|(a-b).length()>length&&brush.weight((a+b)*0.5)>0.)?;
            if n.f.len()>max{return Err("adaptive_subdivision: triangle budget exceeded".into());}
            if n.f.len()==m.f.len(){break;}m=n;
        }
        Ok(m)
    }
    /// Masked two-pass smoothing with negative compensation. Fixed open
    /// boundaries and optional sharp/material seams. No implicit weld.
    pub fn surface_fairing(&self,center:Vec3,radii:Vec3,strength:f64,iterations:usize,protect:bool)->Result<Mesh,String>{
        let brush=Brush::new(center,radii)?;
        check_input(self)?;validate_vertex_links(self)?;
        if !strength.is_finite()||!(0.0..=0.8).contains(&strength)||!(1..=16).contains(&iterations)
            ||self.f.len().saturating_mul(iterations)>4_000_000{return Err("surface_fairing: invalid strength or work budget".into());}
        let mut locked=if protect{crate::edge_edit::locked_vertices(self,45.)}else{vec![false;self.v.len()]};
        for r in self.boundary_loops()?{for i in r{locked[i as usize]=true;}}
        let mut adj=vec![BTreeSet::new();self.v.len()];
        for &[a,b,c] in &self.f{for (a,b) in [(a,b),(b,c),(c,a)]{
            adj[a as usize].insert(b as usize);adj[b as usize].insert(a as usize);
        }}
        let weights:Vec<_>=self.v.iter().map(|&p|brush.weight(p)).collect();
        let mut m=self.clone();
        for _ in 0..iterations{for step in [strength,-1.04*strength]{
            let mut v=m.v.clone();
            for i in 0..v.len(){
                if locked[i]||adj[i].is_empty()||weights[i]==0.{continue;}
                let mean=adj[i].iter().fold(Vec3::ZERO,|a,&j|a+m.v[j])/adj[i].len() as f64;
                v[i]+=(mean-m.v[i])*(step*weights[i]);
            }
            m=checked_positions(&m,v)?;
        }}
        Ok(m)
    }
    /// Mutual nearest mirrored vertex pairing. Does not create a missing half.
    pub fn facial_symmetry(&self,plane:f64,tol:f64,strength:f64)->Result<Mesh,String>{
        check_input(self)?;
        if !plane.is_finite()||plane.abs()>1e9||!tol.is_finite()||!(1e-8..=1e6).contains(&tol)
            ||!strength.is_finite()||!(0.0..=1.0).contains(&strength){return Err("facial_symmetry: invalid plane, tolerance or strength".into());}
        let mirror=|p:Vec3|Vec3::new(2.*plane-p.x,p.y,p.z);
        let key=|p:Vec3|->Result<[i64;3],String>{
            let a=(p/tol).to_array();
            if a.iter().any(|x|!x.is_finite()||x.abs()>1e15){return Err("symmetry: coordinate/tolerance overflow".into());}
            Ok(a.map(|x|x.floor() as i64))
        };
        let mut buckets=BTreeMap::<[i64;3],Vec<usize>>::new();
        for (i,&p) in self.v.iter().enumerate(){
            let b=buckets.entry(key(p)?).or_default();
            if b.len()>=128{return Err("symmetry: crowded tolerance cell".into());}b.push(i);
        }
        let mut pairs=vec![0;self.v.len()];
        for (i,&p) in self.v.iter().enumerate(){
            let q=mirror(p);let k=key(q)?;let mut best=None::<(f64,usize)>;
            for x in -1..=1{for y in -1..=1{for z in -1..=1{
                if let Some(ids)=buckets.get(&[k[0]+x,k[1]+y,k[2]+z]){
                    for &j in ids{let d=(self.v[j]-q).length();
                        if d<=tol&&best.map_or(true,|b|d<b.0||(d==b.0&&j<b.1)){best=Some((d,j));}
                    }
                }
            }}}
            pairs[i]=best.ok_or_else(||format!("symmetry: unmatched vertex {i}"))?.1;
        }
        if pairs.iter().enumerate().any(|(i,&j)|pairs[j]!=i){return Err("symmetry: non-mutual vertex pairing".into());}
        checked_positions(self,self.v.iter().enumerate().map(|(i,&p)|p+(mirror(self.v[pairs[i]])-p)*(strength*0.5)).collect())
    }
}
#[derive(Clone,Debug)]
pub struct MorphTarget{base:Arc<Mesh>,delta:Arc<Vec<Vec3>>}
impl MorphTarget{
    pub fn new(base:&Mesh,target:&Mesh)->Result<Self,String>{
        check_input(base)?;check_input(target)?;
        if base.v.len()!=target.v.len()||base.f!=target.f{return Err("morph_target: identical indexed topology required".into());}
        let delta=base.v.iter().zip(&target.v).map(|(&a,&b)|b-a).collect();
        Ok(Self{base:Arc::new(base.clone()),delta:Arc::new(delta)})
    }
    pub fn vertex_count(&self)->usize{self.delta.len()}
    pub fn apply(&self,weight:f64)->Result<Mesh,String>{
        Self::blend(std::slice::from_ref(self),&[weight])
    }
    pub fn blend(targets:&[Self],weights:&[f64])->Result<Mesh,String>{
        if targets.is_empty()||targets.len()>32||targets.len()!=weights.len()
            ||weights.iter().any(|&w|!w.is_finite()||!(-1.0..=1.0).contains(&w)){
            return Err("morph: 1..32 targets with weights -1..1 required".into());
        }
        let base=&targets[0].base;let mut v=base.v.clone();
        for (t,&w) in targets.iter().zip(weights){
            if t.base.v!=base.v||t.base.f!=base.f{return Err("morph: different rest geometry".into());}
            for (p,&d) in v.iter_mut().zip(t.delta.iter()){*p+=d*w;}
        }
        checked_positions(base,v)
    }
}
#[derive(Clone,Copy,Debug)]
pub struct FacialQuality{
    pub vertices:usize,pub triangles:usize,pub boundary_loops:usize,
    pub min_triangle_quality:f64,pub mean_triangle_quality:f64,
    pub max_symmetry_error:f64,pub rms_symmetry_error:f64,
}
pub fn facial_quality(m:&Mesh,plane:f64)->Result<FacialQuality,String>{
    if !plane.is_finite()||plane.abs()>1e9{return Err("facial_quality: invalid plane".into());}
    validate_vertex_links(m)?;
    let q=m.mesh_quality()?;let b=Bvh::new(m)?;
    let mut max=0.0f64;let mut sum=0.;
    for &p in &m.v{
        let e=b.unsigned_distance(Vec3::new(2.*plane-p.x,p.y,p.z))?;
        max=max.max(e);sum+=e*e;
    }
    Ok(FacialQuality{vertices:m.v.len(),triangles:m.f.len(),boundary_loops:m.boundary_loops()?.len(),
        min_triangle_quality:q.min_triangle_quality,mean_triangle_quality:q.mean_triangle_quality,
        max_symmetry_error:max,rms_symmetry_error:(sum/m.v.len() as f64).sqrt()})
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::{prims,facial::{facial_skin,FaceOptions}};
    #[test]
    fn fit_and_morph_keep_indices(){
        let m=prims::icosphere(1.,2,[0.5;3]);let a=m.v[0];let b=a+Vec3::Z*0.01;
        let q=m.landmark_fit(&[a],&[b],0.25,0.).unwrap();
        assert!((q.v[0]-b).length()<1e-10);
        let t=MorphTarget::new(&m,&q).unwrap();
        assert_eq!(t.apply(0.).unwrap().v,m.v);
        assert!((t.apply(0.5).unwrap().v[0]-(a+b)*0.5).length()<1e-10);
        assert_eq!(MorphTarget::blend(&[t.clone(),t],&[0.25,0.25]).unwrap().f,m.f);
    }
    #[test]
    fn feature_loop_and_refinement(){
        let m=facial_skin(FaceOptions{segments:32,rows:16,..Default::default()}).unwrap();
        assert_eq!(m.facial_edge_loops("lips").unwrap().len(),2);
        let n=m.adaptive_subdivision(Vec3::new(0.,0.1,0.1),Vec3::new(0.1,0.09,0.1),0.008,2,10000).unwrap();
        assert!(n.f.len()>m.f.len());assert!(n.boundary_loops().unwrap().is_empty());
    }
    #[test]
    fn symmetry_and_quality(){
        let mut m=prims::box_(1.,1.,1.,[0.5;3]);m.v[0].y+=0.02;
        assert!(m.facial_symmetry(0.,0.001,1.).is_err());
        let q=m.facial_symmetry(0.,0.03,1.).unwrap();
        assert_eq!(q.f,m.f);
        let report=facial_quality(&q,0.).unwrap();
        assert_eq!(report.boundary_loops,0);assert!(report.max_symmetry_error<0.02);
    }
    #[test]
    fn fairing_locks_open_boundary(){
        let m=Mesh::new(vec![Vec3::new(-1.,-1.,0.),Vec3::new(1.,-1.,0.),Vec3::new(1.,1.,0.),
            Vec3::new(-1.,1.,0.),Vec3::new(0.2,0.1,0.1)],vec![[0,1,4],[1,2,4],[2,3,4],[3,0,4]],[0.5;3]);
        let a=m.surface_fairing(Vec3::ZERO,Vec3::new(2.,2.,2.),0.4,3,false).unwrap();
        assert_eq!(&a.v[..4],&m.v[..4]);assert_eq!(a.f,m.f);
    }
}
