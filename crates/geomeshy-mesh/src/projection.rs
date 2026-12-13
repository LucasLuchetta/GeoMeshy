//! Spatial correspondence, checked shrinkwrap, directional projection and color transfer.
use std::collections::BTreeMap;
use crate::{Mesh,Vec3};
use crate::spatial::{Bvh,SurfaceHit};
use crate::topology::validate_indexed;

const MAX_SOURCE_VERTICES:usize=200_000;
const MAX_SOURCE_FACES:usize=400_000;
fn finite(p:Vec3)->bool {p.x.is_finite()&&p.y.is_finite()&&p.z.is_finite()}
fn validate_source(m:&Mesh)->Result<(),String> {
    if m.v.len()>MAX_SOURCE_VERTICES||m.f.len()>MAX_SOURCE_FACES {
        return Err("surface projection: source element budget exceeded".into());
    }
    validate_indexed(m).map_err(str::to_owned)
}

#[derive(Clone,Copy,Debug)]
pub struct ProjectionOptions {
    /// Max query distance before normal offset (world meters).
    pub max_distance:f64,
    /// Offset along the target triangle normal after projection.
    pub offset:f64,
    /// Blend original and projected position (0..1).
    pub strength:f64,
}
impl ProjectionOptions {
    fn check(self)->Result<(),String> {
        if !self.max_distance.is_finite()||!(0.0..=1e13).contains(&self.max_distance)
            ||!self.offset.is_finite()||self.offset.abs()>1e12
            ||!self.strength.is_finite()||!(0.0..=1.0).contains(&self.strength) {
            return Err("projection: finite max_distance >= 0, finite offset, strength 0..1 required".into());
        }
        Ok(())
    }
}

#[derive(Clone,Copy,Debug)]
pub enum ProjectionMode {
    Nearest,
    Directional { direction:Vec3, both_directions:bool, cull_backfaces:bool },
}
fn query(index:&Bvh,p:Vec3,max:f64,mode:ProjectionMode)->Result<Option<SurfaceHit>,String> {
    match mode {
        ProjectionMode::Nearest=>index.nearest(p,max),
        ProjectionMode::Directional{direction,both_directions,cull_backfaces}=>{
            let a=index.raycast(p,direction,max,cull_backfaces)?;
            if !both_directions {return Ok(a);}
            let b=index.raycast(p,-direction,max,cull_backfaces)?;
            Ok(match (a,b) {
                (Some(a),Some(b))=>Some(if b.distance<a.distance||(b.distance==a.distance&&b.face<a.face){b}else{a}),
                (a,None)=>a,
                (None,b)=>b
            })
        }
    }
}
fn exact_key(p:Vec3)->[u64;3] {
    p.to_array().map(|x|if x==0.0 {0}else{x.to_bits()})
}

impl Mesh {
    /// Per-vertex geometric correspondence, including source triangle index
    /// and barycentric coordinates. Unreferenced vertices return None.
    /// Exact duplicate positions share a single query.
    pub fn surface_correspondence(&self,index:&Bvh,max_distance:f64,mode:ProjectionMode)
        ->Result<Vec<Option<SurfaceHit>>,String> {
        validate_source(self)?;
        ProjectionOptions{max_distance,offset:0.,strength:1.}.check()?;
        if let ProjectionMode::Directional{direction,..}=mode {
            if !finite(direction)||!direction.length().is_finite()||direction.length()<=1e-12 {
                return Err("surface projection: direction must be finite and nonzero".into());
            }
        }
        let mut used=vec![false;self.v.len()];
        for &i in self.f.iter().flatten() {used[i as usize]=true;}
        let mut cache=BTreeMap::<[u64;3],Option<SurfaceHit>>::new();
        let mut hits=vec![None;self.v.len()];
        for (i,&p) in self.v.iter().enumerate() {
            if !used[i] {continue;}
            let k=exact_key(p);
            hits[i]=if let Some(h)=cache.get(&k) {*h} else {
                let h=query(index,p,max_distance,mode)?;
                cache.insert(k,h);
                h
            };
        }
        Ok(hits)
    }

    /// Project referenced vertices to a target surface. Every referenced
    /// vertex must hit; missed queries and local face degeneracy/flips
    /// reject the entire operation, never return a partially projected mesh.
    /// Source topology, colors, layer flags and exact duplicate positions
    /// are retained. Does not ensure global collision freedom.
    pub fn project_surface(&self,index:&Bvh,options:ProjectionOptions,mode:ProjectionMode)->Result<Mesh,String> {
        options.check()?;
        let hits=self.surface_correspondence(index,options.max_distance,mode)?;
        let mut out=self.clone();
        let mut used=vec![false;self.v.len()];
        for &i in self.f.iter().flatten(){used[i as usize]=true;}
        for (i,p) in out.v.iter_mut().enumerate() {
            if !used[i] {continue;}
            let h=hits[i].ok_or_else(||format!("projection: vertex {i} missed target within max_distance"))?;
            let dest=h.point+h.normal*options.offset;
            *p=*p+(dest-*p)*options.strength;
            if !finite(*p) {return Err(format!("projection: non-finite vertex {i}"));}
        }
        for i in 0..self.f.len() {
            let old=self.face_cross(i);
            let new=out.face_cross(i);
            let (a,b)=(old.length(),new.length());
            if !b.is_finite()||b<=a*1e-6||old.dot(new)<=0.02*a*b {
                return Err(format!("projection: face {i} collapses or flips; reduce strength or adjust source topology"));
            }
        }
        Ok(out)
    }

    /// Transfer the color of the nearest target triangle to each source
    /// triangle centroid. No color interpolation; every centroid must hit.
    /// The source geometry and all group/layer metadata remain unchanged.
    pub fn transfer_face_colors(&self,target:&Mesh,max_distance:f64)->Result<Mesh,String> {
        validate_source(self)?;
        ProjectionOptions{max_distance,offset:0.,strength:1.}.check()?;
        if target.c.len()!=target.f.len()||target.c.iter().flatten().any(|x|!x.is_finite()||*x<0.0||*x>1.0) {
            return Err("transfer_face_colors: target requires valid color per face".into());
        }
        let index=Bvh::new(target)?;
        let mut out=self.clone();
        for i in 0..self.f.len() {
            let hit=index.nearest(self.centroid(i),max_distance)?
                .ok_or_else(||format!("transfer_face_colors: face {i} missed target"))?;
            out.c[i]=target.c[hit.face];
        }
        Ok(out)
    }
}

/// Interpolate an arbitrary scalar vertex attribute from a triangle hit.
/// The attribute array must correspond to the target used to build the index.
/// Useful as a building block for masks, weight transfer and UV channels.
pub fn interpolate_scalar(target:&Mesh,hit:&SurfaceHit,values:&[f64])->Result<f64,String> {
    if values.len()!=target.v.len()||hit.face>=target.f.len() {
        return Err("interpolate_scalar: mismatched source attribute or face".into());
    }
    let t=target.f[hit.face];
    if t.iter().any(|&i|i as usize>=values.len())
        ||hit.barycentric.iter().any(|x|!x.is_finite()||*x< -1e-12||*x>1.0+1e-12)
        ||(hit.barycentric.iter().sum::<f64>()-1.0).abs()>1e-9 {
        return Err("interpolate_scalar: invalid indices or barycentric weights".into());
    }
    let value=(0..3).map(|i|values[t[i] as usize]*hit.barycentric[i]).sum::<f64>();
    if !value.is_finite(){return Err("interpolate_scalar: non-finite result".into());}
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plane(y:f64,color:[f64;3])->Mesh {
        Mesh::new(vec![Vec3::new(-1.,y,-1.),Vec3::new(-1.,y,1.),
            Vec3::new(1.,y,1.),Vec3::new(1.,y,-1.)],vec![[0,1,2],[0,2,3]],color)
    }
    fn opts()->ProjectionOptions {ProjectionOptions{max_distance:2.,offset:0.1,strength:1.}}
    #[test]
    fn nearest_projection_preserves_attributes_and_offset() {
        let m=plane(1.,[0.5;3]).named("panel").shade_smooth();
        let index=Bvh::new(&plane(0.,[0.2;3])).unwrap();
        let out=m.project_surface(&index,opts(),ProjectionMode::Nearest).unwrap();
        assert!(out.v.iter().all(|p|(p.y-0.1).abs()<1e-12));
        assert_eq!(out.f,m.f);
        assert_eq!(out.c,m.c);
        assert_eq!(out.smooth,m.smooth);
        assert_eq!(out.name,"panel");
    }
    #[test]
    fn directional_projection_and_misses_are_explicit() {
        let m=plane(1.,[0.5;3]);
        let index=Bvh::new(&plane(0.,[0.2;3])).unwrap();
        let mode=ProjectionMode::Directional{direction:Vec3::Y,both_directions:true,cull_backfaces:false};
        let o=ProjectionOptions{offset:0.,strength:0.5,..opts()};
        let out=m.project_surface(&index,o,mode).unwrap();
        assert!(out.v.iter().all(|p|(p.y-0.5).abs()<1e-12));
        assert!(m.project_surface(&index,ProjectionOptions{max_distance:0.2,..o},mode).is_err());
        let mode=ProjectionMode::Directional{direction:Vec3::Y,both_directions:false,cull_backfaces:false};
        assert!(m.project_surface(&index,o,mode).is_err());
    }
    #[test]
    fn projecting_to_single_point_is_rejected() {
        let m=plane(1.,[0.5;3]).move_by(10.,0.,10.);
        let index=Bvh::new(&plane(0.,[0.2;3])).unwrap();
        let o=ProjectionOptions{max_distance:100.,offset:0.,strength:1.};
        assert!(m.project_surface(&index,o,ProjectionMode::Nearest).is_err());
    }
    #[test]
    fn color_and_scalar_transfer_use_triangle_provenance() {
        let m=plane(1.,[0.5;3]);
        let mut target=plane(0.,[1.,0.,0.]);
        target.c[1]=[0.,0.,1.];
        let out=m.transfer_face_colors(&target,2.).unwrap();
        assert_eq!(out.c,target.c);
        assert_eq!(out.v,m.v);
        let index=Bvh::new(&target).unwrap();
        let hit=index.nearest(Vec3::new(-0.5,1.,0.5),2.).unwrap().unwrap();
        let values:Vec<_>=target.v.iter().map(|p|p.x+2.*p.z).collect();
        assert!((interpolate_scalar(&target,&hit,&values).unwrap()-0.5).abs()<1e-12);
        assert!(interpolate_scalar(&target,&hit,&[]).is_err());
    }
}
