//! Calibrated multiview facial fitting over procedural V5 anchors.
//! Cameras use +Y up, +Z anterior; image coordinates have origin top-left.
//! No image inference, mesh import, or automatic camera calibration.
use super::{AnatomicalFaceOptions, FacialDetailOptions, anatomical_face_v5_landmarks};
use super::fitting::{apply,controls,BOUNDS};
use geomeshy_core::Vec3;
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone,Copy,Debug)]
pub struct FacialCamera {
    pub yaw_deg:f64,
    pub pitch_deg:f64,
    pub roll_deg:f64,
    /// Orthographic pixels per meter, or perspective focal length in pixels.
    pub scale:f64,
    pub cx:f64,
    pub cy:f64,
    /// Camera distance from pivot in meters; None means orthographic.
    pub distance:Option<f64>,
    pub pivot:Vec3,
}
impl FacialCamera {
    pub(super) fn check(self)->Result<(),String>{
        if ![self.yaw_deg,self.pitch_deg,self.roll_deg,self.scale,self.cx,self.cy]
            .iter().all(|v|v.is_finite())
            || self.yaw_deg.abs()>180. || self.pitch_deg.abs()>85.
            || self.roll_deg.abs()>180. || !(1.0..=1e6).contains(&self.scale)
            || self.cx.abs()>1e6 || self.cy.abs()>1e6
            || self.pivot.to_array().iter().any(|v|!v.is_finite()||v.abs()>10.)
            || self.distance.is_some_and(|v|!v.is_finite()||!(0.05..=100.).contains(&v)){
            return Err("facial camera: invalid angles, scale, center, pivot or distance".into());
        }
        Ok(())
    }
    pub(super) fn basis(self)->(Vec3,Vec3,Vec3){
        let (sy,cy)=self.yaw_deg.to_radians().sin_cos();
        let (sp,cp)=self.pitch_deg.to_radians().sin_cos();
        let (sr,cr)=self.roll_deg.to_radians().sin_cos();
        let r=Vec3::new(cy,0.,-sy);
        let u=Vec3::new(-sy*sp,cp,-cy*sp);
        let z=Vec3::new(sy*cp,sp,cy*cp);
        (r*cr+u*sr,u*cr-r*sr,z)
    }
    /// Project a metric point into image pixels. Perspective uses a
    /// camera looking toward pivot, with positive depth away from camera.
    pub fn project(self,p:Vec3)->Result<[f64;2],String>{
        self.check()?;
        let (r,u,z)=self.basis();
        let q=p-self.pivot;
        let s=if let Some(d)=self.distance{
            let depth=d-q.dot(z);
            if depth<=1e-6{return Err("facial camera: point behind near plane".into());}
            self.scale/depth
        }else{self.scale};
        let uv=[self.cx+s*q.dot(r),self.cy-s*q.dot(u)];
        if uv.iter().any(|v|!v.is_finite()){return Err("facial camera: nonfinite projection".into());}
        Ok(uv)
    }
    /// Return an origin and a unit viewing direction for one image pixel.
    pub(super) fn ray(self,uv:[f64;2])->Result<(Vec3,Vec3),String>{
        self.check()?;
        if uv.iter().any(|v|!v.is_finite()||v.abs()>1e6){
            return Err("facial camera: invalid pixel".into());
        }
        let (r,u,z)=self.basis();
        let q=r*((uv[0]-self.cx)/self.scale)-u*((uv[1]-self.cy)/self.scale);
        Ok(if let Some(d)=self.distance{
            (self.pivot+z*d,(q-z).normalize())
        }else{(self.pivot+q,-z)})
    }
}

#[derive(Clone,Copy,Debug)]
pub struct FacialObservation{
    pub pixel:[f64;2],
    /// Confidence / relative importance; zero excludes the landmark.
    pub weight:f64,
}
#[derive(Clone,Debug)]
pub struct FacialView{
    pub camera:FacialCamera,
    /// Pixel distance used to normalize the residual; normally reference
    /// head height in the image. This balances differently sized images.
    pub normalization:f64,
    pub weight:f64,
    pub landmarks:BTreeMap<String,FacialObservation>,
}
impl FacialView{
    fn check(&self)->Result<(),String>{
        self.camera.check()?;
        if !self.normalization.is_finite()||!(1.0..=1e6).contains(&self.normalization)
            || !self.weight.is_finite()||!(0.0..=100.).contains(&self.weight)
            || self.landmarks.is_empty()||self.landmarks.len()>25
            || self.landmarks.values().any(|o|!o.weight.is_finite()
                ||!(0.0..=1.).contains(&o.weight)
                ||o.pixel.iter().any(|v|!v.is_finite()||v.abs()>1e6)){
            return Err("facial view: invalid normalization, confidence or landmarks".into());
        }
        Ok(())
    }
}

/// Project all 25 V5 anchors. Visibility is not inferred; omit obscured
/// anchors manually when creating observations from real images.
pub fn project_facial_landmarks(o:AnatomicalFaceOptions,d:FacialDetailOptions,
    camera:FacialCamera)->Result<BTreeMap<String,[f64;2]>,String>{
    anatomical_face_v5_landmarks(o,d)?.into_iter()
        .map(|(name,p)|Ok((name,camera.project(p)?))).collect()
}

/// Least-squares intersection of two or more calibrated image rays.
/// Solves sum w(I-dd^T) X = sum w(I-dd^T) origin with pivoted elimination.
/// Parallel/ill-conditioned rays are explicitly rejected.
pub fn triangulate_facial_point(rays:&[(FacialCamera,FacialObservation)])
    ->Result<Vec3,String>{
    if !(2..=8).contains(&rays.len()){return Err("facial triangulation: 2..8 views required".into());}
    let mut a=[[0.;4];3];let mut n=0;
    for &(camera,obs) in rays{
        if !obs.weight.is_finite()||!(0.0..=1.).contains(&obs.weight){
            return Err("facial triangulation: invalid weight".into());
        }
        if obs.weight==0.{continue;}
        let (origin,dir)=camera.ray(obs.pixel)?;
        let v=dir.to_array();let p=origin.to_array();
        for i in 0..3{for j in 0..3{
            let m=obs.weight*((if i==j{1.}else{0.})-v[i]*v[j]);
            a[i][j]+=m;a[i][3]+=m*p[j];
        }}
        n+=1;
    }
    if n<2{return Err("facial triangulation: insufficient positive-weight rays".into());}
    let scale=a.iter().flat_map(|r|r[..3].iter()).fold(0.0f64,|s,&v|s.max(v.abs()));
    for i in 0..3{
        let pivot=(i..3).max_by(|&j,&k|a[j][i].abs().total_cmp(&a[k][i].abs())).unwrap();
        if a[pivot][i].abs()<=scale*1e-8{return Err("facial triangulation: ill-conditioned camera geometry".into());}
        a.swap(i,pivot);let divisor=a[i][i];
        for j in i..4{a[i][j]/=divisor;}
        let row=a[i];
        for k in 0..3{
            if k==i{continue;}
            let factor=a[k][i];
            for j in i..4{a[k][j]-=factor*row[j];}
        }
    }
    let p=Vec3::new(a[0][3],a[1][3],a[2][3]);
    if p.to_array().iter().any(|v|!v.is_finite()){return Err("facial triangulation: nonfinite result".into());}
    for &(camera,obs) in rays{
        if obs.weight>0.{camera.project(p)?;}
    }
    Ok(p)
}

#[derive(Clone,Copy,Debug)]
pub struct MultiviewFitOptions{
    pub passes:usize,
    /// Huber threshold in normalized image units, e.g. 0.025 = 2.5%.
    pub huber:f64,
    /// Penalize departures from the initial normalized shape controls.
    pub regularization:f64,
}
impl Default for MultiviewFitOptions{
    fn default()->Self{Self{passes:8,huber:0.025,regularization:0.0001}}
}
#[derive(Clone,Debug)]
pub struct MultiviewFitResult{
    pub face:AnatomicalFaceOptions,
    pub detail:FacialDetailOptions,
    pub initial_loss:f64,
    pub final_loss:f64,
    pub initial_rms:f64,
    pub final_rms:f64,
    pub per_view_rms:Vec<f64>,
    pub evaluations:usize,
    pub accepted_steps:usize,
}
fn huber(r:f64,t:f64)->f64{if r<=t{0.5*r*r}else{t*(r-0.5*t)}}

struct Metrics{loss:f64,rms:f64,per_view:Vec<f64>}
fn measure(o:AnatomicalFaceOptions,d:FacialDetailOptions,views:&[FacialView],
    cfg:MultiviewFitOptions,prior:[f64;13])->Result<Metrics,String>{
    let l=anatomical_face_v5_landmarks(o,d)?;
    let mut loss=0.;let mut sq=0.;let mut weight=0.;let mut per_view=Vec::new();
    for view in views{
        let mut vl=0.;let mut vs=0.;let mut vw=0.;
        for (name,obs) in &view.landmarks{
            if obs.weight==0.{continue;}
            let p=l.get(name).ok_or_else(||format!("facial multiview: unknown landmark '{name}'"))?;
            let q=view.camera.project(*p)?;
            let r=(q[0]-obs.pixel[0]).hypot(q[1]-obs.pixel[1])/view.normalization;
            vl+=obs.weight*huber(r,cfg.huber);vs+=obs.weight*r*r;vw+=obs.weight;
        }
        if vw<=0.{return Err("facial multiview: view has no active observations".into());}
        per_view.push((vs/vw).sqrt());
        loss+=view.weight*vl/vw;sq+=view.weight*vs/vw;weight+=view.weight;
    }
    if weight<=0.{return Err("facial multiview: no active views".into());}
    let p=controls(o,d);
    let reg=(0..13).map(|i|((p[i]-prior[i])/(BOUNDS[i].1-BOUNDS[i].0)).powi(2))
        .sum::<f64>()/13.;
    Ok(Metrics{loss:loss/weight+cfg.regularization*reg,rms:(sq/weight).sqrt(),per_view})
}

/// Direct robust reprojection fitting; triangulation is optional and not
/// needed for this optimizer. Camera calibration is held fixed. The search
/// is deterministic and bounded; only the regularized robust objective is
/// guaranteed non-increasing, not every view's RMS.
pub fn fit_facial_multiview(o:AnatomicalFaceOptions,d:FacialDetailOptions,
    views:&[FacialView],cfg:MultiviewFitOptions)->Result<MultiviewFitResult,String>{
    o.check()?;d.check()?;
    if !(2..=8).contains(&views.len())||!(1..=16).contains(&cfg.passes)
        || !cfg.huber.is_finite()||!(0.001..=0.25).contains(&cfg.huber)
        || !cfg.regularization.is_finite()||!(0.0..=0.1).contains(&cfg.regularization){
        return Err("facial multiview: 2..8 views, 1..16 passes, valid Huber and regularization required".into());
    }
    let mut names=BTreeSet::new();let mut active=Vec::new();
    for view in views{
        view.check()?;
        if view.weight>0.{
            names.extend(view.landmarks.iter().filter(|(_,p)|p.weight>0.).map(|(n,_)|n.as_str()));
            active.push(view.camera.basis().2);
        }
    }
    if active.len()<2||names.len()<4||!active.iter().any(|a|active.iter().any(|b|a.cross(*b).length()>0.10)){
        return Err("facial multiview: at least two nonparallel active views and four distinct anchors required".into());
    }
    let prior=controls(o,d);
    let mut best=prior;let initial=measure(o,d,views,cfg,prior)?;
    let mut score=initial.loss;let mut evaluations=1;let mut accepted=0;
    let mut fraction=0.25;
    for _ in 0..cfg.passes{
        let mut improved=false;
        for i in 0..13{
            let (lo,hi)=BOUNDS[i];let origin=best;
            for sign in [-1.,1.]{
                let mut p=origin;p[i]=(p[i]+sign*fraction*(hi-lo)).clamp(lo,hi);
                if p[i]==origin[i]{continue;}
                let (a,b)=apply(o,d,p);evaluations+=1;
                if let Ok(m)=measure(a,b,views,cfg,prior){
                    if m.loss+1e-16<score{best=p;score=m.loss;accepted+=1;improved=true;}
                }
            }
        }
        fraction*=if improved{0.82}else{0.5};
        if score<1e-16{break;}
    }
    let (face,detail)=apply(o,d,best);
    let final_m=measure(face,detail,views,cfg,prior)?;evaluations+=1;
    Ok(MultiviewFitResult{face,detail,initial_loss:initial.loss,final_loss:final_m.loss,
        initial_rms:initial.rms,final_rms:final_m.rms,per_view_rms:final_m.per_view,
        evaluations,accepted_steps:accepted})
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::facial_preset_v5;
    fn camera(yaw:f64,distance:Option<f64>)->FacialCamera{
        FacialCamera{yaw_deg:yaw,pitch_deg:0.,roll_deg:0.,scale:1000.,cx:400.,cy:400.,
            distance,pivot:Vec3::new(0.,0.14,0.)}
    }
    #[test]
    fn projection_and_triangulation_roundtrip(){
        let p=Vec3::new(0.03,0.17,0.08);
        for dist in [None,Some(0.65)]{
            let rays=[camera(0.,dist),camera(90.,dist),camera(-45.,dist)]
                .map(|c|(c,FacialObservation{pixel:c.project(p).unwrap(),weight:1.}));
            assert!((triangulate_facial_point(&rays).unwrap()-p).length()<1e-9);
            assert!(triangulate_facial_point(&[rays[0],rays[0]]).is_err());
        }
        let uv=camera(0.,None).project(p).unwrap();
        assert!((uv[0]-430.).abs()<1e-10&&(uv[1]-370.).abs()<1e-10);
    }
    #[test]
    fn synthetic_multiview_fit_improves_and_is_deterministic(){
        let (o,d)=facial_preset_v5("neutral").unwrap();
        let (target,detail)=(AnatomicalFaceOptions{nose:1.24,eye_gap_ratio:1.10,..o},
            FacialDetailOptions{lip_width:1.12,..d});
        let views=[0.,90.,-40.].map(|yaw|{
            let camera=camera(yaw,None);
            let l=project_facial_landmarks(target,detail,camera).unwrap();
            FacialView{camera,normalization:280.,weight:1.,
                landmarks:l.into_iter().map(|(n,p)|(n,FacialObservation{pixel:p,weight:1.})).collect()}
        });
        let cfg=MultiviewFitOptions{passes:6,regularization:0.,..Default::default()};
        let a=fit_facial_multiview(o,d,&views,cfg).unwrap();
        assert!(a.final_loss<a.initial_loss);
        assert!(a.final_rms<a.initial_rms);
        assert!(a.evaluations<=2+6*26);
        let b=fit_facial_multiview(o,d,&views,cfg).unwrap();
        assert_eq!(a.final_loss,b.final_loss);
        assert_eq!(a.face.height,o.height);
        assert!(fit_facial_multiview(o,d,&[views[0].clone(),views[0].clone()],cfg).is_err());
    }
}
