//! Anatomy-independent rigid bone hierarchy and four-influence skinning.
//! Rest axes are world-aligned; pose rotations are local relative to the parent.
mod animation;
pub mod hand;
mod motion;
pub mod store;
pub use motion::{Chain,Foot,Moment};
pub use animation::{AnimationClip,Interpolation,IkResult};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::Arc;
use geomeshy_core::{Mat3,Transform};
use crate::{Mesh,Vec3};
use crate::spatial::Bvh;

fn finite(p:Vec3)->bool{p.to_array().iter().all(|x|x.is_finite()&&x.abs()<=1e10)}
#[cfg(test)]
fn inverse_rigid(t:Transform)->Transform{
    let r=Mat3(std::array::from_fn(|i|std::array::from_fn(|j|t.linear.0[j][i])));
    Transform{linear:r,translation:r.mul_vec(-t.translation)}
}
fn rotation(axis:Vec3,degrees:f64)->Result<Mat3,String>{
    if !finite(axis)||axis.length()<=1e-10||!degrees.is_finite(){
        return Err("rig: finite nonzero rotation axis and finite angle required".into());
    }
    let [x,y,z]=axis.normalize().to_array();
    let (s,c)=degrees.rem_euclid(360.).to_radians().sin_cos();
    let k=1.-c;
    Ok(Mat3([[c+x*x*k,x*y*k-z*s,x*z*k+y*s],
        [y*x*k+z*s,c+y*y*k,y*z*k-x*s],
        [z*x*k-y*s,z*y*k+x*s,c+z*z*k]]))
}
#[derive(Clone,Debug,PartialEq)]
pub struct Bone{
    pub name:String,
    pub parent:Option<usize>,
    /// Rest joint and weighting segment end in mesh/world coordinates.
    pub origin:Vec3,
    pub tip:Vec3,
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Rig{bones:Vec<Bone>}
impl Rig{
    pub fn new()->Self{Self::default()}
    pub fn bones(&self)->&[Bone]{&self.bones}
    pub fn index(&self,name:&str)->Result<usize,String>{
        self.bones.iter().position(|b|b.name==name).ok_or_else(||format!("rig: unknown bone '{name}'"))
    }
    /// Parent must already exist. A single root is required.
    pub fn add(&mut self,name:&str,parent:Option<&str>,origin:Vec3,tip:Vec3)->Result<(),String>{
        if self.bones.len()>=256||name.is_empty()||self.bones.iter().any(|b|b.name==name)
            ||!finite(origin)||!finite(tip)||(tip-origin).length()<=1e-8{
            return Err("rig: unique name, finite nonzero segment and <=256 bones required".into());
        }
        let parent=match parent{
            Some(p)=>Some(self.index(p)?),
            None if self.bones.is_empty()=>None,
            None=>return Err("rig: only one root is supported".into()),
        };
        self.bones.push(Bone{name:name.into(),parent,origin,tip});Ok(())
    }
    pub fn rest_local(&self,i:usize)->Transform{
        let b=&self.bones[i];
        Transform::translate(b.origin-b.parent.map_or(Vec3::ZERO,|p|self.bones[p].origin))
    }
    pub fn inverse_bind(&self)->Vec<Transform>{
        self.bones.iter().map(|b|Transform::translate(-b.origin)).collect()
    }
    pub fn pose(&self)->Result<Pose,String>{
        if self.bones.is_empty(){return Err("rig: empty hierarchy".into());}
        Ok(Pose{rig:self.clone(),local:vec![Transform::IDENTITY;self.bones.len()],shapes:BTreeMap::new()})
    }
}
#[derive(Clone,Debug)]
pub struct Pose{rig:Rig,local:Vec<Transform>,shapes:BTreeMap<String,f64>}
/// Another state of the same surface, such as a closed eye: moves of rest vertices.
#[derive(Clone,Debug,PartialEq)]
pub struct Shape{pub name:String,pub moves:Vec<(u32,Vec3)>}
impl Pose{
    /// How much of each shape of the skin shows, 0 to 1. Others stay at 0.
    pub fn shapes(&self)->&BTreeMap<String,f64>{&self.shapes}
    pub fn set_shape(&mut self,name:&str,amount:f64)->Result<(),String>{
        if !(-1.0..=2.0).contains(&amount){return Err(format!("pose: shape {name} goes from -1 to 2"));}
        self.shapes.insert(name.into(),amount);Ok(())
    }
    fn mix_shapes(a:&BTreeMap<String,f64>,b:&BTreeMap<String,f64>,f:impl Fn(f64,f64)->f64)->BTreeMap<String,f64>{
        let get=|m:&BTreeMap<String,f64>,k:&str|m.get(k).copied().unwrap_or(0.);
        a.keys().chain(b.keys()).map(|k|(k.clone(),f(get(a,k),get(b,k)))).collect()
    }
    /// Set (not accumulate) the local rotation about the rest joint.
    pub fn rotate(&mut self,name:&str,axis:Vec3,degrees:f64)->Result<(),String>{
        let i=self.rig.index(name)?;
        self.local[i].linear=rotation(axis,degrees)?;Ok(())
    }
    pub fn translate(&mut self,name:&str,delta:Vec3)->Result<(),String>{
        if !finite(delta){return Err("pose: invalid translation".into());}
        let i=self.rig.index(name)?;self.local[i].translation=delta;Ok(())
    }
    pub fn world(&self)->Vec<Transform>{
        let mut out:Vec<Transform>=Vec::with_capacity(self.local.len());
        for (i,b) in self.rig.bones.iter().enumerate(){
            let local=self.rig.rest_local(i).then_after(self.local[i]);
            out.push(b.parent.map_or(local,|p|out[p].then_after(local)));
        }
        out
    }
    pub fn joint_position(&self,name:&str)->Result<Vec3,String>{
        Ok(self.world()[self.rig.index(name)?].translation)
    }
    pub fn skin_transforms(&self)->Vec<Transform>{
        self.world().into_iter().zip(self.rig.inverse_bind()).map(|(a,b)|a.then_after(b)).collect()
    }
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Influence{pub joints:[u16;4],pub weights:[f64;4]}
impl Influence{
    /// Merge repeated indices, drop zero weights, take strongest four,
    /// normalize, and break ties by ascending joint index.
    pub fn normalized(values:impl IntoIterator<Item=(usize,f64)>,count:usize)->Result<Self,String>{
        let mut merged=BTreeMap::<usize,f64>::new();
        for (i,w) in values{
            if i>=count||i>u16::MAX as usize||!w.is_finite()||w<0.{
                return Err("skin: invalid joint index or weight".into());
            }
            if w>0.{*merged.entry(i).or_default()+=w;}
        }
        let mut pairs:Vec<_>=merged.into_iter().collect();
        pairs.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        pairs.truncate(4);
        let sum=pairs.iter().map(|p|p.1).sum::<f64>();
        if !sum.is_finite()||sum<=0.{return Err("skin: positive finite weight sum required".into());}
        let mut out=Self{joints:[0;4],weights:[0.;4]};
        for (i,(j,w)) in pairs.into_iter().enumerate(){out.joints[i]=j as u16;out.weights[i]=w/sum;}
        Ok(out)
    }
    fn iter(&self)->impl Iterator<Item=(usize,f64)>+'_{
        self.joints.iter().zip(&self.weights).filter_map(|(&j,&w)|(w>0.).then_some((j as usize,w)))
    }
}
#[derive(Clone,Debug)]
pub struct Skin{
    mesh:Arc<Mesh>,rig:Arc<Rig>,weights:Arc<Vec<Influence>>,chains:Arc<Vec<Chain>>,shapes:Arc<Vec<Shape>>,
}
fn validate_mesh(m:&Mesh)->Result<(),String>{
    // Whole dressed characters with their place, not only bodies.
    crate::deform::check_sized(m,1_000_000)?;
    if m.v.iter().any(|&p|!finite(p)){return Err("skin: invalid vertex position".into());}
    Ok(())
}
fn segment_distance(p:Vec3,b:&Bone)->f64{
    let e=b.tip-b.origin;
    let t=((p-b.origin).dot(e)/e.dot(e)).clamp(0.,1.);
    (p-b.origin-e*t).length()
}
impl Skin{
    pub fn mesh(&self)->&Mesh{&self.mesh}
    pub fn rig(&self)->&Rig{&self.rig}
    pub fn weights(&self)->&[Influence]{&self.weights}
    /// Loose parts that `perform` swings.
    pub fn with_chains(mut self,chains:Vec<Chain>)->Self{self.chains=Arc::new(chains);self}
    /// Expressions and other states of the surface that a pose can mix in.
    pub fn with_shapes(mut self,shapes:Vec<Shape>)->Result<Self,String>{
        let mut names=BTreeSet::new();
        for s in &shapes{
            if s.name.is_empty()||!names.insert(&s.name){return Err(format!("skin: shape \"{}\" needs a name of its own",s.name));}
            if s.moves.iter().any(|m|m.0 as usize>=self.mesh.v.len()||!finite(m.1)){return Err(format!("skin: shape {} does not fit the mesh",s.name));}
        }
        self.shapes=Arc::new(shapes);Ok(self)
    }
    pub fn shapes(&self)->&[Shape]{&self.shapes}
    /// Rest vertices with the shapes of a pose mixed in.
    fn shaped(&self,pose:&Pose)->Result<Vec<Vec3>,String>{
        let mut v=self.mesh.v.clone();
        for (name,&k) in &pose.shapes{
            let s=self.shapes.iter().find(|s|s.name==*name).ok_or_else(||format!("skin: no shape named {name}"))?;
            if k!=0.{for &(i,d) in &s.moves{v[i as usize]+=d*k;}}
        }
        Ok(v)
    }
    /// Posed vertices only, for pictures: linear, split over threads, without mesh checks.
    pub fn posed(&self,pose:&Pose)->Result<Vec<Vec3>,String>{
        if *self.rig!=pose.rig{return Err("skin: pose hierarchy differs from binding".into());}
        let transforms=pose.skin_transforms();
        let threads=std::thread::available_parallelism().map_or(1,|x|x.get());
        let part=self.mesh.v.len().div_ceil(threads).max(1);
        let mut out=self.shaped(pose)?;
        std::thread::scope(|s|for (v,w) in out.chunks_mut(part).zip(self.weights.chunks(part)){
            let transforms=&transforms;
            s.spawn(move||for (p,w) in v.iter_mut().zip(w){
                *p=w.iter().fold(Vec3::ZERO,|sum,(j,k)|sum+transforms[j].apply(*p)*k);
            });
        });
        Ok(out)
    }
    pub fn new(mesh:&Mesh,rig:&Rig,weights:&[Influence])->Result<Self,String>{
        validate_mesh(mesh)?;
        if rig.bones.is_empty()||weights.len()!=mesh.v.len(){return Err("skin: empty rig or mismatched vertex weights".into());}
        let weights=weights.iter().map(|w|Influence::normalized(
            w.joints.iter().zip(&w.weights).map(|(&j,&w)|(j as usize,w)),rig.bones.len())).collect::<Result<Vec<_>,_>>()?;
        Ok(Self{mesh:Arc::new(mesh.clone()),rig:Arc::new(rig.clone()),weights:Arc::new(weights),chains:Default::default(),shapes:Default::default()})
    }
    /// Inverse-distance-to-segment weights. Radius regularizes the distance,
    /// power controls localization. No visibility or inside/outside test.
    pub fn bind_distance(mesh:&Mesh,rig:&Rig,radius:f64,power:f64)->Result<Self,String>{
        validate_mesh(mesh)?;
        if rig.bones.is_empty()||!radius.is_finite()||radius<=1e-8||radius>1e10
            ||!power.is_finite()||!(1.0..=8.0).contains(&power)
            ||mesh.v.len().saturating_mul(rig.bones.len())>20_000_000{
            return Err("bind_distance: invalid radius/power, empty rig or work budget exceeded".into());
        }
        let weights=mesh.v.iter().map(|&p|{
            let ds:Vec<_>=rig.bones.iter().map(|b|segment_distance(p,b).hypot(radius)).collect();
            let min=ds.iter().copied().fold(f64::INFINITY,f64::min);
            Influence::normalized(ds.iter().enumerate().map(|(i,&d)|(i,(min/d).powf(power))),ds.len())
        }).collect::<Result<Vec<_>,_>>()?;
        Self::new(mesh,rig,&weights)
    }
    /// Return a new binding with one explicitly edited vertex.
    pub fn set_weights(&mut self,i:usize,values:&[(usize,f64)])->Result<(),String>{
        if i>=self.weights.len(){return Err("skin: vertex index out of range".into());}
        let w=Influence::normalized(values.iter().copied(),self.rig.bones.len())?;
        Arc::make_mut(&mut self.weights)[i]=w;Ok(())
    }
    /// Jacobi smoothing over indexed one-ring neighbors. No implicit welding.
    pub fn smooth(&self,strength:f64,iterations:usize)->Result<Self,String>{
        if !strength.is_finite()||!(0.0..=1.0).contains(&strength)||!(1..=16).contains(&iterations)
            ||self.mesh.f.len().saturating_mul(iterations)>4_000_000{
            return Err("smooth_weights: strength 0..1, iterations 1..16 and bounded work required".into());
        }
        let mut adj=vec![BTreeSet::new();self.mesh.v.len()];
        for &[a,b,c] in &self.mesh.f{for (a,b) in [(a,b),(b,c),(c,a)]{
            adj[a as usize].insert(b as usize);adj[b as usize].insert(a as usize);
        }}
        let mut w=self.weights.as_ref().clone();
        for _ in 0..iterations{
            let mut next=w.clone();
            for i in 0..w.len(){
                if adj[i].is_empty(){continue;}
                let mix=w[i].iter().map(|(j,x)|(j,x*(1.-strength)));
                let share=strength/adj[i].len() as f64;
                let neighbor=adj[i].iter().flat_map(|&j|w[j].iter().map(move |(b,x)|(b,x*share)));
                next[i]=Influence::normalized(mix.chain(neighbor),self.rig.bones.len())?;
            }
            w=next;
        }
        Ok(Self{mesh:self.mesh.clone(),rig:self.rig.clone(),weights:Arc::new(w),chains:Default::default(),shapes:self.shapes.clone()})
    }
    /// Transfer weights from this rest mesh onto another rest mesh using
    /// nearest triangle and its barycentric coordinates.
    pub fn transfer(&self,target:&Mesh,max:f64)->Result<Self,String>{
        validate_mesh(target)?;
        if !max.is_finite()||max<0.{return Err("transfer_weights: invalid max distance".into());}
        let b=Bvh::new(&self.mesh)?;
        let weights=target.v.iter().enumerate().map(|(i,&p)|{
            let hit=b.nearest(p,max)?.ok_or_else(||format!("transfer_weights: vertex {i} missed source"))?;
            let face=self.mesh.f[hit.face];
            let mut pairs=Vec::with_capacity(12);
            for k in 0..3{
                pairs.extend(self.weights[face[k] as usize].iter().map(|(j,w)|(j,w*hit.barycentric[k])));
            }
            Influence::normalized(pairs,self.rig.bones.len())
        }).collect::<Result<Vec<_>,String>>()?;
        Self::new(target,&self.rig,&weights)
    }
    /// Linear blend skinning from the immutable rest mesh. Rotations are
    /// allowed to turn faces by >90 degrees; unlike a sculpt brush this is
    /// expected. Reject non-finite positions and collapsed faces, not flips
    /// relative to rest normals. No global collision or volume guarantee.
    pub fn deform(&self,pose:&Pose)->Result<Mesh,String>{
        if *self.rig!=pose.rig{return Err("skin: pose hierarchy differs from binding".into());}
        let transforms=pose.skin_transforms();
        let mut out=self.mesh.as_ref().clone();
        out.v=self.shaped(pose)?;
        for (i,p) in out.v.iter_mut().enumerate(){
            *p=self.weights[i].iter().fold(Vec3::ZERO,|sum,(j,w)|sum+transforms[j].apply(*p)*w);
        }
        if out.v.iter().any(|&p|!finite(p)){return Err("skin: non-finite or excessive posed position".into());}
        for i in 0..out.f.len(){
            if out.face_cross(i).length()<=1e-20{return Err(format!("skin: face {i} collapsed"));}
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::prims;
    fn rig()->Rig{
        let mut r=Rig::new();
        r.add("root",None,Vec3::ZERO,Vec3::Y).unwrap();
        r.add("tip",Some("root"),Vec3::Y,Vec3::Y*2.).unwrap();r
    }
    #[test]
    fn hierarchy_propagates_and_inverse_bind_is_identity_at_rest(){
        let r=rig();let mut p=r.pose().unwrap();
        for t in p.skin_transforms(){assert_eq!(t,Transform::IDENTITY);}
        p.rotate("root",Vec3::Z,90.).unwrap();
        assert!((p.joint_position("tip").unwrap()+Vec3::X).length()<1e-12);
        for w in p.world(){assert!((inverse_rigid(w).apply(w.apply(Vec3::X))-Vec3::X).length()<1e-12);}
    }
    #[test]
    fn weights_merge_normalize_and_limit(){
        let w=Influence::normalized([(0,1.),(0,1.),(1,3.),(2,4.),(3,5.),(4,6.)],5).unwrap();
        assert_eq!(w.joints,[4,3,2,1]);
        assert!((w.weights.iter().sum::<f64>()-1.).abs()<1e-12);
        assert!(Influence::normalized([(0,-1.)],1).is_err());
    }
    #[test]
    fn binding_rest_and_parent_rotation(){
        let r=rig();let m=prims::box_(0.2,2.,0.2,[0.5;3]).move_by(0.,1.,0.);
        let s=Skin::bind_distance(&m,&r,0.05,4.).unwrap();
        let mut p=r.pose().unwrap();
        let rest=s.deform(&p).unwrap();
        for (a,b) in rest.v.iter().zip(&m.v){assert!((*a-*b).length()<1e-12);}
        p.rotate("root",Vec3::Z,90.).unwrap();
        let out=s.deform(&p).unwrap();
        for (a,b) in out.v.iter().zip(&m.v){assert!((*a-Vec3::new(-b.y,b.x,b.z)).length()<1e-12);}
        assert_eq!(out.f,m.f);
    }
    #[test]
    fn smoothing_and_transfer_preserve_normalization(){
        let r=rig();let m=prims::box_(0.2,2.,0.2,[0.5;3]).move_by(0.,1.,0.);
        let s=Skin::bind_distance(&m,&r,0.05,4.).unwrap().smooth(0.3,2).unwrap();
        let fine=m.subdivide(1,false).unwrap();
        let t=s.transfer(&fine,1e-6).unwrap();
        assert_eq!(t.weights().len(),fine.v.len());
        assert!(t.weights().iter().all(|w|(w.weights.iter().sum::<f64>()-1.).abs()<1e-12));
        assert!(s.transfer(&fine.move_by(20.,0.,0.),0.1).is_err());
    }
    #[test]
    fn rejects_unrelated_pose_and_invalid_hierarchy(){
        let r=rig();let m=prims::box_(1.,1.,1.,[0.5;3]);
        let s=Skin::bind_distance(&m,&r,0.05,4.).unwrap();
        let mut other=Rig::new();other.add("other",None,Vec3::ZERO,Vec3::Y).unwrap();
        assert!(s.deform(&other.pose().unwrap()).is_err());
        assert!(other.add("another",None,Vec3::ZERO,Vec3::Y).is_err());
    }
}

// Unit quaternions and dual quaternions used internally by pose blending
// and rigid-transform skinning. No scaling/shearing is supported.
#[derive(Clone,Copy,Debug)]
struct Quat{v:Vec3,w:f64}
impl Quat{
    fn zero()->Self{Self{v:Vec3::ZERO,w:0.}}
    fn dot(self,b:Self)->f64{self.v.dot(b.v)+self.w*b.w}
    fn add(self,b:Self)->Self{Self{v:self.v+b.v,w:self.w+b.w}}
    fn scale(self,s:f64)->Self{Self{v:self.v*s,w:self.w*s}}
    fn conj(self)->Self{Self{v:-self.v,w:self.w}}
    fn mul(self,b:Self)->Self{
        Self{v:b.v*self.w+self.v*b.w+self.v.cross(b.v),w:self.w*b.w-self.v.dot(b.v)}
    }
    fn unit(self)->Self{self.scale(1./self.dot(self).sqrt())}
    fn from_matrix(m:Mat3)->Self{
        let a=m.0;
        let tr=a[0][0]+a[1][1]+a[2][2];
        let (x,y,z,w)=if tr>0.{
            let s=(tr+1.).sqrt()*2.;
            ((a[2][1]-a[1][2])/s,(a[0][2]-a[2][0])/s,(a[1][0]-a[0][1])/s,s*0.25)
        }else if a[0][0]>a[1][1]&&a[0][0]>a[2][2]{
            let s=(1.+a[0][0]-a[1][1]-a[2][2]).sqrt()*2.;
            (s*0.25,(a[0][1]+a[1][0])/s,(a[0][2]+a[2][0])/s,(a[2][1]-a[1][2])/s)
        }else if a[1][1]>a[2][2]{
            let s=(1.+a[1][1]-a[0][0]-a[2][2]).sqrt()*2.;
            ((a[0][1]+a[1][0])/s,s*0.25,(a[1][2]+a[2][1])/s,(a[0][2]-a[2][0])/s)
        }else{
            let s=(1.+a[2][2]-a[0][0]-a[1][1]).sqrt()*2.;
            ((a[0][2]+a[2][0])/s,(a[1][2]+a[2][1])/s,s*0.25,(a[1][0]-a[0][1])/s)
        };
        Self{v:Vec3::new(x,y,z),w}.unit()
    }
    fn rotate(self,p:Vec3)->Vec3{
        p+self.v.cross(self.v.cross(p)+p*self.w)*2.
    }
    fn matrix(self)->Mat3{
        let a=self.rotate(Vec3::X);let b=self.rotate(Vec3::Y);let c=self.rotate(Vec3::Z);
        Mat3([[a.x,b.x,c.x],[a.y,b.y,c.y],[a.z,b.z,c.z]])
    }
    fn slerp(self,mut b:Self,t:f64)->Self{
        let mut dot=self.dot(b);
        if dot<0.{b=b.scale(-1.);dot=-dot;}
        dot=dot.clamp(0.,1.);
        if dot>0.9995{return self.scale(1.-t).add(b.scale(t)).unit();}
        let theta=dot.acos();
        self.scale(((1.-t)*theta).sin()/theta.sin()).add(b.scale((t*theta).sin()/theta.sin())).unit()
    }
}
#[derive(Clone,Copy)]
struct DualQuat{real:Quat,dual:Quat}
impl DualQuat{
    fn from_transform(t:Transform)->Self{
        let real=Quat::from_matrix(t.linear);
        let dual=Quat{v:t.translation,w:0.}.mul(real).scale(0.5);
        Self{real,dual}
    }
    fn blend(w:&Influence,transforms:&[Self],p:Vec3)->Result<Vec3,String>{
        // Compare all quaternion signs to the strongest joint.
        let reference=transforms[w.joints[0] as usize].real;
        let (mut real,mut dual)=(Quat::zero(),Quat::zero());
        for (j,x) in w.iter(){
            let q=transforms[j];
            let sign=if reference.dot(q.real)<0.{-1.}else{1.};
            real=real.add(q.real.scale(x*sign));
            dual=dual.add(q.dual.scale(x*sign));
        }
        let len=real.dot(real).sqrt();
        if !len.is_finite()||len<=1e-12{return Err("dual quaternion: degenerate blend".into());}
        real=real.scale(1./len);dual=dual.scale(1./len);
        // Remove any component parallel to the real quaternion.
        dual=dual.add(real.scale(-real.dot(dual)));
        Ok(real.rotate(p)+dual.mul(real.conj()).v*2.)
    }
}

impl Pose{
    /// Interpolate local rigid transforms: shortest-arc rotation slerp and
    /// linear translation. Hierarchies must match exactly.
    pub fn blend(&self,other:&Self,t:f64)->Result<Self,String>{
        if self.rig!=other.rig||!t.is_finite()||!(0.0..=1.0).contains(&t){
            return Err("pose_blend: matching rigs and factor 0..1 required".into());
        }
        let local=self.local.iter().zip(&other.local).map(|(a,b)|Transform{
            linear:Quat::from_matrix(a.linear).slerp(Quat::from_matrix(b.linear),t).matrix(),
            translation:a.translation*(1.-t)+b.translation*t,
        }).collect();
        Ok(Self{rig:self.rig.clone(),local,shapes:Self::mix_shapes(&self.shapes,&other.shapes,|a,b|a+(b-a)*t)})
    }
}
impl Skin{
    /// Explicit seed sets per joint, in insertion order. Dijkstra follows
    /// indexed mesh edges, so weights cannot cross disconnected surfaces.
    /// Every vertex must be covered by some seed within max_distance;
    /// no Euclidean fallback or implicit welding is performed.
    pub fn bind_geodesic(mesh:&Mesh,rig:&Rig,seeds:&[Vec<usize>],radius:f64,power:f64,max_distance:f64)->Result<Self,String>{
        validate_mesh(mesh)?;
        let n=rig.bones.len();
        if n==0||seeds.len()!=n||seeds.iter().any(Vec::is_empty)
            ||!radius.is_finite()||!(1e-8..=1e10).contains(&radius)
            ||!power.is_finite()||!(1.0..=8.0).contains(&power)
            ||!max_distance.is_finite()||!(0.0..=1e13).contains(&max_distance)
            ||mesh.f.len().saturating_mul(n)>2_000_000
            ||mesh.v.len().saturating_mul(n)>2_000_000{
            return Err("bind_geodesic: one nonempty seed set per bone, valid radius/power/range and bounded work required".into());
        }
        let mut pairs=vec![Vec::new();mesh.v.len()];
        for (j,seed) in seeds.iter().enumerate(){
            for (i,d) in mesh.geodesic_distance(seed,max_distance)?.into_iter().enumerate(){
                if let Some(d)=d{
                    pairs[i].push((j,(radius/d.hypot(radius)).powf(power)));
                }
            }
        }
        let weights=pairs.into_iter().enumerate().map(|(i,p)|{
            if p.is_empty(){return Err(format!("bind_geodesic: vertex {i} not covered by any seed"));}
            Influence::normalized(p,n)
        }).collect::<Result<Vec<_>,String>>()?;
        Self::new(mesh,rig,&weights)
    }

    /// Dual quaternion blending of rigid skin transforms. Reduces twist
    /// shrinkage relative to linear blend skinning, but may bulge or collide.
    pub fn deform_dual_quaternion(&self,pose:&Pose)->Result<Mesh,String>{
        if *self.rig!=pose.rig{return Err("skin: pose hierarchy differs from binding".into());}
        let transforms:Vec<_>=pose.skin_transforms().into_iter().map(DualQuat::from_transform).collect();
        let mut out=self.mesh.as_ref().clone();
        out.v=self.shaped(pose)?;
        for (i,p) in out.v.iter_mut().enumerate(){
            *p=DualQuat::blend(&self.weights[i],&transforms,*p)?;
        }
        if out.v.iter().any(|&p|!finite(p)){return Err("skin: non-finite or excessive posed position".into());}
        for i in 0..out.f.len(){
            if out.face_cross(i).length()<=1e-20{return Err(format!("skin: face {i} collapsed"));}
        }
        Ok(out)
    }
}

#[cfg(test)]
mod advanced_tests{
    use super::*;
    use crate::prims;
    #[test]
    fn dual_quaternion_avoids_linear_twist_shrinkage(){
        let mut r=Rig::new();
        r.add("root",None,Vec3::ZERO,Vec3::Y).unwrap();
        r.add("child",Some("root"),Vec3::ZERO,Vec3::X).unwrap();
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        let w=Influence::normalized([(0,0.5),(1,0.5)],2).unwrap();
        let s=Skin::new(&m,&r,&vec![w;m.v.len()]).unwrap();
        let mut p=r.pose().unwrap();p.rotate("child",Vec3::Z,90.).unwrap();
        let linear=s.deform(&p).unwrap();
        let dual=s.deform_dual_quaternion(&p).unwrap();
        assert!((dual.volume()-m.volume()).abs()<1e-9);
        assert!(linear.volume()<0.6*m.volume());
        let expected=rotation(Vec3::Z,45.).unwrap();
        for (&x,&y) in m.v.iter().zip(&dual.v){assert!((expected.mul_vec(x)-y).length()<1e-9);}
    }
    #[test]
    fn pose_slerp_and_dual_translation(){
        let mut r=Rig::new();r.add("root",None,Vec3::ZERO,Vec3::Y).unwrap();
        let a=r.pose().unwrap();let mut b=r.pose().unwrap();
        b.rotate("root",Vec3::Z,90.).unwrap();b.translate("root",Vec3::X*2.).unwrap();
        let p=a.blend(&b,0.5).unwrap();
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        let s=Skin::bind_distance(&m,&r,0.05,4.).unwrap();
        let linear=s.deform(&p).unwrap();let dual=s.deform_dual_quaternion(&p).unwrap();
        let expected=rotation(Vec3::Z,45.).unwrap();
        for ((&x,&y),&z) in m.v.iter().zip(&linear.v).zip(&dual.v){
            assert!((expected.mul_vec(x)+Vec3::X-y).length()<1e-9);
            assert!((y-z).length()<1e-9);
        }
    }
    #[test]
    fn geodesic_binding_respects_disconnected_components(){
        let a=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y],vec![[0,1,2]],[0.5;3]);
        let m=a.add(&a);
        let mut r=Rig::new();
        r.add("root",None,Vec3::ZERO,Vec3::Y).unwrap();
        r.add("child",Some("root"),Vec3::ZERO,Vec3::X).unwrap();
        let s=Skin::bind_geodesic(&m,&r,&[vec![0],vec![3]],0.1,4.,2.).unwrap();
        assert!(s.weights()[..3].iter().all(|w|w.joints[0]==0&&w.weights[0]==1.));
        assert!(s.weights()[3..].iter().all(|w|w.joints[0]==1&&w.weights[0]==1.));
        assert!(Skin::bind_geodesic(&m,&r,&[vec![0],vec![1]],0.1,4.,2.).is_err());
    }
}
