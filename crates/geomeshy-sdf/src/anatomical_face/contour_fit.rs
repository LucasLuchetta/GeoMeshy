//! Joint landmark and skin-silhouette fitting with a hard sample budget.
//! This is a bounded derivative-free optimizer, not differentiable rendering.
use super::{AnatomicalFaceOptions,FacialDetailOptions,anatomical_face_v5_landmarks};
use super::multiview::{FacialCamera,FacialObservation};
use super::silhouette::{FacialSilhouette,SilhouetteMetrics,render_facial_silhouette,
    compare_facial_silhouettes,overlap};
use std::collections::BTreeMap;

#[derive(Clone,Debug)]
pub struct FacialContourView{
    pub camera:FacialCamera,
    pub target:FacialSilhouette,
    pub weight:f64,
    pub normalization:f64,
    pub landmarks:BTreeMap<String,FacialObservation>,
}

#[derive(Clone,Copy,Debug)]
pub struct ContourFitOptions{
    pub passes:usize,
    pub silhouette_weight:f64,
    pub landmark_weight:f64,
    pub regularization:f64,
    /// Maximum ray-field samples estimated before execution, inclusive
    /// of final diagnostics. Other analytic anchor evaluations are bounded
    /// separately by the fixed candidate and landmark limits.
    pub sample_budget:usize,
}
impl Default for ContourFitOptions{
    fn default()->Self{Self{passes:3,silhouette_weight:1.,landmark_weight:2.,
        regularization:0.005,sample_budget:8_000_000}}
}
#[derive(Clone,Debug)]
pub struct ContourFitResult{
    pub face:AnatomicalFaceOptions,
    pub detail:FacialDetailOptions,
    pub initial_loss:f64,
    pub final_loss:f64,
    pub initial_metrics:Vec<SilhouetteMetrics>,
    pub final_metrics:Vec<SilhouetteMetrics>,
    pub initial_landmark_rms:f64,
    pub final_landmark_rms:f64,
    pub evaluations:usize,
    pub accepted_steps:usize,
    pub sample_upper_bound:usize,
}

// Height is fixed to remove the scale ambiguity. Width and depth now
// participate, alongside six local shape controls. Camera poses stay fixed.
const BOUNDS:[(f64,f64);8]=[(0.60,0.84),(0.62,0.94),(0.65,1.35),
    (0.65,1.35),(0.65,1.35),(0.65,1.25),(0.,1.),(0.,1.)];
fn controls(o:AnatomicalFaceOptions,d:FacialDetailOptions)->[f64;8]{
    [o.width/o.height,o.depth/o.height,o.jaw,o.cheek,o.nose,d.nasal_tip,d.jaw_plane,d.cheek_plane]
}
fn apply(mut o:AnatomicalFaceOptions,mut d:FacialDetailOptions,p:[f64;8])
    ->(AnatomicalFaceOptions,FacialDetailOptions){
    o.width=o.height*p[0];o.depth=o.height*p[1];o.jaw=p[2];o.cheek=p[3];
    o.nose=p[4];d.nasal_tip=p[5];d.jaw_plane=p[6];d.cheek_plane=p[7];(o,d)
}
fn measure(o:AnatomicalFaceOptions,d:FacialDetailOptions,views:&[FacialContourView],
    cfg:ContourFitOptions,prior:[f64;8],diagnostics:bool)
    ->Result<(f64,f64,Vec<SilhouetteMetrics>),String>{
    let anchors=if cfg.landmark_weight>0.&&views.iter().any(|v|!v.landmarks.is_empty()){
        Some(anatomical_face_v5_landmarks(o,d)?)
    }else{None};
    let(mut loss,mut weight,mut landmark_sq,mut landmark_w)=(0.,0.,0.,0.);
    let mut metrics=Vec::new();
    for v in views{
        let pred=render_facial_silhouette(o,d,v.camera,v.target.raster)?;
        let(_,siou,mae)=overlap(&v.target,&pred);
        // Soft overlap gives subpixel guidance; crop contact incurs a
        // penalty rather than permitting the shape to leave the image.
        let contour=0.75*(1.-siou)+0.25*mae
            +if pred.touches_border(){0.25}else{0.};
        let(mut sq,mut w)=(0.,0.);
        if let Some(ref l)=anchors{
            for(name,obs)in &v.landmarks{
                if obs.weight==0.{continue;}
                let p=l.get(name).ok_or_else(||format!("facial contour: unknown anchor '{name}'"))?;
                let q=v.camera.project(*p)?;
                let r=(q[0]-obs.pixel[0]).hypot(q[1]-obs.pixel[1])/v.normalization;
                sq+=obs.weight*r*r;w+=obs.weight;
            }
        }
        let lm=if w>0.{sq/w}else{0.};
        loss+=v.weight*(cfg.silhouette_weight*contour+cfg.landmark_weight*lm);
        weight+=v.weight;landmark_sq+=v.weight*sq;landmark_w+=v.weight*w;
        if diagnostics{metrics.push(compare_facial_silhouettes(&v.target,&pred)?);}
    }
    let p=controls(o,d);
    let reg=(0..8).map(|i|((p[i]-prior[i])/(BOUNDS[i].1-BOUNDS[i].0)).powi(2))
        .sum::<f64>()/8.;
    let rms=if landmark_w>0.{(landmark_sq/landmark_w).sqrt()}else{0.};
    Ok((loss/weight+cfg.regularization*reg,rms,metrics))
}

/// Joint fitting over 2..4 calibrated views and 8 bounded shape controls.
/// At most 16 trials per pass, plus initial/final evaluation. No mesh is
/// extracted in the loop; the caller rebuilds and validates V5 afterwards.
pub fn fit_facial_contours(o:AnatomicalFaceOptions,d:FacialDetailOptions,
    views:&[FacialContourView],cfg:ContourFitOptions)->Result<ContourFitResult,String>{
    o.check()?;d.check()?;
    let valid=|v:f64,a:f64,b:f64|v.is_finite()&&(a..=b).contains(&v);
    if !(2..=4).contains(&views.len())||!(1..=6).contains(&cfg.passes)
        ||!valid(cfg.silhouette_weight,0.01,100.)||!valid(cfg.landmark_weight,0.,100.)
        ||!valid(cfg.regularization,0.,1.)||!(1..=30_000_000).contains(&cfg.sample_budget){
        return Err("facial contour: invalid views, passes, weights or sample budget".into());
    }
    let mut cost=0usize;
    let mut directions=Vec::new();
    for v in views{
        v.camera.check()?;v.target.check_target()?;
        if !valid(v.weight,0.001,100.)||!valid(v.normalization,1.,1e6)
            ||v.landmarks.len()>25||v.landmarks.values().any(|p|
                !valid(p.weight,0.,1.)||p.pixel.iter().any(|x|!valid(*x,-1e6,1e6))){
            return Err("facial contour: invalid view or observation".into());
        }
        cost=cost.saturating_add(v.target.raster.cost());
        directions.push(v.camera.basis().2);
    }
    if !directions.iter().any(|a|directions.iter().any(|b|a.cross(*b).length()>0.1)){
        return Err("facial contour: nonparallel cameras required".into());
    }
    let upper=cost.saturating_mul(2+16*cfg.passes);
    if upper>cfg.sample_budget{return Err(format!("facial contour: estimated sample bound {upper} exceeds budget {}",cfg.sample_budget));}
    let prior=controls(o,d);
    let(mut best,mut fraction)=(prior,0.20);
    let(initial_loss,initial_landmark_rms,initial_metrics)=measure(o,d,views,cfg,prior,true)?;
    let mut score=initial_loss;
    let(mut evaluations,mut accepted_steps)=(1,0);
    for _ in 0..cfg.passes{
        let mut improved=false;
        for i in 0..8{
            let (lo,hi)=BOUNDS[i];let origin=best;
            for sign in [-1.,1.]{
                let mut p=origin;p[i]=(p[i]+sign*fraction*(hi-lo)).clamp(lo,hi);
                if p[i]==origin[i]{continue;}
                let(a,b)=apply(o,d,p);evaluations+=1;
                if let Ok((v,_,_))=measure(a,b,views,cfg,prior,false){
                    if v+1e-12<score{best=p;score=v;accepted_steps+=1;improved=true;}
                }
            }
        }
        fraction*=if improved{0.75}else{0.5};
    }
    let(face,detail)=apply(o,d,best);
    let(final_loss,final_landmark_rms,final_metrics)=measure(face,detail,views,cfg,prior,true)?;
    evaluations+=1;
    Ok(ContourFitResult{face,detail,initial_loss,final_loss,initial_metrics,final_metrics,
        initial_landmark_rms,final_landmark_rms,evaluations,accepted_steps,
        sample_upper_bound:cost.saturating_mul(evaluations)})
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{facial_preset_v5,SilhouetteRaster};
    use geomeshy_core::Vec3;
    #[test]
    fn synthetic_contour_fit_and_budget(){
        let(o,d)=facial_preset_v5("neutral").unwrap();
        let target=AnatomicalFaceOptions{width:o.height*0.80,depth:o.height*0.84,..o};
        let r=SilhouetteRaster{crop:[0.,0.,400.,400.],width:16,height:16,depth_samples:24};
        let views=[0.,90.].map(|yaw|{
            let camera=FacialCamera{yaw_deg:yaw,pitch_deg:0.,roll_deg:0.,scale:1000.,
                cx:200.,cy:200.,distance:None,pivot:Vec3::new(0.,0.14,0.)};
            let mask=render_facial_silhouette(target,d,camera,r).unwrap();
            FacialContourView{camera,target:mask,weight:1.,normalization:280.,landmarks:BTreeMap::new()}
        });
        let cfg=ContourFitOptions{passes:2,regularization:0.,..Default::default()};
        let fit=fit_facial_contours(o,d,&views,cfg).unwrap();
        assert!(fit.final_loss<fit.initial_loss);
        assert!(fit.evaluations<=34);
        assert_eq!(fit.face.height,o.height);
        assert_eq!(fit.face.max_triangles,o.max_triangles);
        assert_eq!(fit.final_metrics.len(),2);
        assert!(fit_facial_contours(o,d,&views,ContourFitOptions{sample_budget:10,..cfg}).is_err());
    }
}
