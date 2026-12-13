//! Generic pose clips and inverse kinematics for rigid bone hierarchies.
use super::{Rig,Pose,Quat,rotation,finite};
use geomeshy_core::{Vec3,Mat3,Transform};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Interpolation { Linear, Step }
#[derive(Clone,Debug)]
pub struct AnimationClip {
    name:String,
    rig:Rig,
    duration:f64,
    interpolation:Interpolation,
    keys:Vec<(f64,Pose)>,
}
impl AnimationClip {
    pub fn new(name:&str,rig:&Rig,duration:f64,interpolation:Interpolation)->Result<Self,String>{
        if name.is_empty()||name.len()>128||rig.bones().is_empty()||!duration.is_finite()
            ||!(0.0001..=3600.).contains(&duration){
            return Err("animation: name, nonempty rig and duration 0.0001..3600 seconds required".into());
        }
        Ok(Self{name:name.into(),rig:rig.clone(),duration,interpolation,keys:Vec::new()})
    }
    pub fn name(&self)->&str{&self.name}
    pub fn rig(&self)->&Rig{&self.rig}
    pub fn duration(&self)->f64{self.duration}
    pub fn interpolation(&self)->Interpolation{self.interpolation}
    pub fn keys(&self)->&[(f64,Pose)]{&self.keys}
    /// Sorted full-pose keyframes. Identical times replace existing keys.
    pub fn keyframe(&mut self,time:f64,pose:&Pose)->Result<(),String>{
        if !time.is_finite()||time<0.||time>self.duration||pose.rig!=self.rig{
            return Err("animation: time within clip and matching pose rig required".into());
        }
        match self.keys.binary_search_by(|(t,_)|t.partial_cmp(&time).unwrap()){
            Ok(i)=>self.keys[i].1=pose.clone(),
            Err(i)=>{
                if self.keys.len()>=1024{return Err("animation: 1024 keyframe limit".into());}
                self.keys.insert(i,(time,pose.clone()));
            }
        }
        Ok(())
    }
    /// Clamp non-looping time; loop with Euclidean remainder (including
    /// negative time). Hold the first/last key outside the keyed interval.
    pub fn sample(&self,time:f64,looping:bool)->Result<Pose,String>{
        if !time.is_finite()||self.keys.is_empty(){return Err("animation: finite time and at least one key required".into());}
        let t=if looping{time.rem_euclid(self.duration)}else{time.clamp(0.,self.duration)};
        let i=self.keys.partition_point(|(s,_)|*s<=t);
        if i==0{return Ok(self.keys[0].1.clone());}
        let (a,p)=&self.keys[i-1];
        if i==self.keys.len()||self.interpolation==Interpolation::Step{return Ok(p.clone());}
        let (b,q)=&self.keys[i];
        p.blend(q,(t-a)/(b-a))
    }
}
impl Pose{
    pub fn rig(&self)->&Rig{&self.rig}
    /// Absolute local translation (rest offset + pose delta) and normalized
    /// glTF-order quaternion XYZW. These are suitable for glTF TRS channels.
    pub fn local_trs(&self,index:usize)->Result<(Vec3,[f64;4]),String>{
        let t=self.local.get(index).ok_or("pose: joint index out of range")?;
        let q=Quat::from_matrix(t.linear);
        Ok((self.rig.rest_local(index).translation+t.translation,[q.v.x,q.v.y,q.v.z,q.w]))
    }
    /// Apply a weighted local rotation/translation delta from reference to
    /// layer, on top of self. Rotation convention: base * (ref^-1 * layer).
    pub fn additive(&self,reference:&Self,layer:&Self,weight:f64)->Result<Self,String>{
        if self.rig!=reference.rig||self.rig!=layer.rig||!weight.is_finite()||!(0.0..=1.0).contains(&weight){
            return Err("pose_additive: matching rigs and weight 0..1 required".into());
        }
        let id=Quat{v:Vec3::ZERO,w:1.};
        let local=self.local.iter().zip(&reference.local).zip(&layer.local).map(|((b,r),l)|{
            let delta=Quat::from_matrix(r.linear).conj().mul(Quat::from_matrix(l.linear));
            Transform{linear:Quat::from_matrix(b.linear).mul(id.slerp(delta,weight)).unit().matrix(),
                translation:b.translation+(l.translation-r.translation)*weight}
        }).collect();
        Ok(Self{rig:self.rig.clone(),local})
    }
    pub fn tip_position(&self,name:&str)->Result<Vec3,String>{
        let i=self.rig.index(name)?;
        Ok(self.world()[i].apply(self.rig.bones()[i].tip-self.rig.bones()[i].origin))
    }
    /// Aim a bone's rest segment at a world-space target using the smallest
    /// rotation, retaining its existing roll as much as possible.
    pub fn look_at(&self,name:&str,target:Vec3)->Result<Self,String>{
        if !finite(target){return Err("look_at: invalid target".into());}
        let i=self.rig.index(name)?;
        let mut out=self.clone();
        let world=out.world();
        let origin=world[i].translation;
        let from=world[i].linear.mul_vec(out.rig.bones()[i].tip-out.rig.bones()[i].origin);
        aim(&mut out,i,from,target-origin,180.)?;
        Ok(out)
    }
}

fn transpose(m:Mat3)->Mat3{Mat3(std::array::from_fn(|i|std::array::from_fn(|j|m.0[j][i])))}
/// Apply a world-space rotation increment as a parent-local rotation.
fn aim(p:&mut Pose,i:usize,from:Vec3,to:Vec3,max_deg:f64)->Result<(),String>{
    if from.length()<=1e-10||to.length()<=1e-10{return Err("IK: zero-length aim vector".into());}
    let a=from.normalize();let b=to.normalize();
    let cross=a.cross(b);let dot=a.dot(b).clamp(-1.,1.);
    let angle=cross.length().atan2(dot).to_degrees().min(max_deg);
    if angle<1e-9{return Ok(());}
    let axis=if cross.length()>1e-10{cross.normalize()}else{
        let v=if a.x.abs()<0.8{Vec3::X}else{Vec3::Y};
        a.cross(v).normalize()
    };
    let world=p.world();
    let parent=p.rig.bones()[i].parent.map_or(Mat3::IDENTITY,|j|world[j].linear);
    let local_axis=transpose(parent).mul_vec(axis);
    p.local[i].linear=rotation(local_axis,angle)?.mul_mat(&p.local[i].linear);
    // Re-orthogonalize after repeated updates.
    p.local[i].linear=Quat::from_matrix(p.local[i].linear).matrix();
    Ok(())
}
#[derive(Clone,Debug)]
pub struct IkResult{
    pub pose:Pose,
    pub error:f64,
    pub iterations:usize,
    pub converged:bool,
}
fn report(pose:Pose,tip:&str,target:Vec3,tol:f64,iterations:usize)->Result<IkResult,String>{
    let error=(pose.tip_position(tip)?-target).length();
    if !error.is_finite(){return Err("IK: non-finite error".into());}
    Ok(IkResult{pose,error,iterations,converged:error<=tol})
}
impl Pose{
    /// CCD over the ancestor chain from effector to root, inclusive.
    /// Target is the effector bone tip, not its joint origin.
    /// max_step is a per-update angle cap, NOT an anatomical joint limit.
    pub fn ik_ccd(&self,root:&str,effector:&str,target:Vec3,tolerance:f64,iterations:usize,max_step:f64)->Result<IkResult,String>{
        if !finite(target)||!tolerance.is_finite()||tolerance<=0.||!(1..=128).contains(&iterations)
            ||!max_step.is_finite()||!(0.01..=180.).contains(&max_step){
            return Err("ik_ccd: finite target, positive tolerance, 1..128 iterations and step 0.01..180 required".into());
        }
        let root=self.rig.index(root)?;let mut i=self.rig.index(effector)?;
        let mut chain=vec![i];
        while i!=root{
            i=self.rig.bones()[i].parent.ok_or("ik_ccd: root is not an ancestor")?;
            chain.push(i);
        }
        if chain.len()>64{return Err("ik_ccd: chain exceeds 64 joints".into());}
        let mut p=self.clone();
        for iter in 0..iterations{
            if (p.tip_position(effector)?-target).length()<=tolerance{return report(p,effector,target,tolerance,iter);}
            for &j in &chain{
                let origin=p.world()[j].translation;
                let from=p.tip_position(effector)?-origin;
                let to=target-origin;
                if from.length()>1e-10&&to.length()>1e-10{aim(&mut p,j,from,to,max_step)?;}
            }
        }
        report(p,effector,target,tolerance,iterations)
    }
    /// Analytic two-segment IK. The elbow is the child joint, the endpoint
    /// is the child tip. Pole is a world-space point defining the bend plane.
    /// Unreachable targets are clamped to the reachable annulus and reported
    /// as nonconverged. Coincident target/root uses the existing direction.
    pub fn ik_two_bone(&self,root:&str,child:&str,target:Vec3,pole:Vec3,tolerance:f64)->Result<IkResult,String>{
        if !finite(target)||!finite(pole)||!tolerance.is_finite()||tolerance<=0.{
            return Err("ik_two_bone: finite target/pole and positive tolerance required".into());
        }
        let a=self.rig.index(root)?;let b=self.rig.index(child)?;
        if self.rig.bones()[b].parent!=Some(a){return Err("ik_two_bone: child must directly descend from root".into());}
        let world=self.world();
        let start=world[a].translation;let elbow=world[b].translation;
        let end=self.tip_position(child)?;
        let l1=(elbow-start).length();let l2=(end-elbow).length();
        if l1<=1e-8||l2<=1e-8{return Err("ik_two_bone: zero segment length".into());}
        let delta=target-start;
        let dir=if delta.length()>1e-10{delta.normalize()}else{(elbow-start).normalize()};
        // Keep away from the zero-distance singularity; residual is reported.
        let d=delta.length().clamp((l1-l2).abs().max(1e-10),(l1+l2).max(1e-10));
        let x=((l1*l1-l2*l2+d*d)/(2.*d)).clamp(-l1,l1);
        let h=(l1*l1-x*x).max(0.).sqrt();
        let side=pole-start-dir*(pole-start).dot(dir);
        let side=if side.length()>1e-10{side.normalize()}else{
            let axis=if dir.x.abs()<0.8{Vec3::X}else{Vec3::Y};
            (axis-dir*axis.dot(dir)).normalize()
        };
        let wanted=start+dir*x+side*h;
        let mut p=self.clone();
        aim(&mut p,a,elbow-start,wanted-start,180.)?;
        let actual=p.world()[b].translation;
        let from=p.tip_position(child)?-actual;
        aim(&mut p,b,from,start+dir*d-actual,180.)?;
        report(p,child,target,tolerance,1)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn rig()->Rig{
        let mut r=Rig::new();
        r.add("a",None,Vec3::ZERO,Vec3::Y).unwrap();
        r.add("b",Some("a"),Vec3::Y,Vec3::Y*2.).unwrap();r
    }
    #[test]
    fn clip_interpolates_sorts_replaces_and_loops(){
        let r=rig();let a=r.pose().unwrap();let mut b=a.clone();
        b.rotate("a",Vec3::Z,90.).unwrap();
        let mut c=AnimationClip::new("test",&r,2.,Interpolation::Linear).unwrap();
        c.keyframe(2.,&b).unwrap();c.keyframe(0.,&a).unwrap();c.keyframe(0.,&a).unwrap();
        assert_eq!(c.keys().len(),2);
        let q=c.sample(1.,false).unwrap().joint_position("b").unwrap();
        assert!((q-Vec3::new(-0.5f64.sqrt(),0.5f64.sqrt(),0.)).length()<1e-10);
        assert!((c.sample(-1.,true).unwrap().joint_position("b").unwrap()-q).length()<1e-10);
        assert!(c.keyframe(3.,&a).is_err());
        let mut s=AnimationClip::new("step",&r,2.,Interpolation::Step).unwrap();
        s.keyframe(0.,&a).unwrap();s.keyframe(2.,&b).unwrap();
        assert_eq!(s.sample(1.,false).unwrap().joint_position("b").unwrap(),Vec3::Y);
    }
    #[test]
    fn additive_and_look_at(){
        let r=rig();let a=r.pose().unwrap();let mut b=a.clone();
        b.rotate("a",Vec3::Z,90.).unwrap();
        let p=a.additive(&a,&b,0.5).unwrap();
        assert!((p.joint_position("b").unwrap()-Vec3::new(-0.5f64.sqrt(),0.5f64.sqrt(),0.)).length()<1e-10);
        let p=a.look_at("a",Vec3::X).unwrap();
        assert!((p.tip_position("a").unwrap()-Vec3::X).length()<1e-10);
    }
    #[test]
    fn analytic_two_bone_respects_pole_and_unreachable_target(){
        let p=rig().pose().unwrap();
        let t=Vec3::new(1.,1.,0.);
        let r=p.ik_two_bone("a","b",t,Vec3::Z,1e-8).unwrap();
        assert!(r.converged);assert!(r.pose.joint_position("b").unwrap().z>0.5);
        let r=p.ik_two_bone("a","b",Vec3::Y*3.,Vec3::Z,1e-8).unwrap();
        assert!(!r.converged);assert!((r.error-1.).abs()<1e-8);
    }
    #[test]
    fn ccd_converges_and_reports_failure_without_changing_lengths(){
        let p=rig().pose().unwrap();
        let t=Vec3::new(1.,1.,0.);
        let r=p.ik_ccd("a","b",t,1e-6,128,45.).unwrap();
        assert!(r.converged);
        assert!((r.pose.joint_position("b").unwrap().length()-1.).abs()<1e-9);
        assert!(!p.ik_ccd("a","b",Vec3::Y*3.,1e-6,8,45.).unwrap().converged);
        assert!(p.ik_ccd("b","a",t,1e-6,8,45.).is_err());
    }
}
