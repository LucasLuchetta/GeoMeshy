//! Orthographic camera calibration from known 3D/2D correspondences.
//! Yaw and pitch are supplied; solve image-plane roll, scale and translation
//! analytically by weighted similarity alignment. Perspective is not inferred.
use super::multiview::{FacialCamera,FacialObservation};
use geomeshy_core::Vec3;

#[derive(Clone,Debug)]
pub struct FacialCalibration{
    pub camera:FacialCamera,
    pub rms_pixels:f64,
    pub max_error_pixels:f64,
    pub active_points:usize,
}

/// Fit an orientation-preserving image similarity with known viewing
/// direction. Reflection, focal distance and lens distortion are not fitted.
/// At least three active non-collinear projected anchors are required.
pub fn calibrate_facial_orthographic(seed:FacialCamera,points:&[(Vec3,FacialObservation)])
    ->Result<FacialCalibration,String>{
    seed.check()?;
    if seed.distance.is_some()||!(3..=25).contains(&points.len()){
        return Err("facial calibration: orthographic seed and 3..25 correspondences required".into());
    }
    let base=FacialCamera{roll_deg:0.,scale:1.,cx:0.,cy:0.,..seed};
    let mut samples=Vec::new();
    let (mut sw,mut ax,mut ay,mut bx,mut by)=(0.,0.,0.,0.,0.);
    for &(p,o) in points{
        if !o.weight.is_finite()||!(0.0..=1.).contains(&o.weight)
            ||o.pixel.iter().any(|v|!v.is_finite()||v.abs()>1e6)
            ||p.to_array().iter().any(|v|!v.is_finite()||v.abs()>10.){
            return Err("facial calibration: invalid correspondence".into());
        }
        if o.weight==0.{continue;}
        let [x,y]=base.project(p)?;
        let [u,v]=o.pixel;let w=o.weight;
        samples.push((x,y,u,v,w));
        sw+=w;ax+=w*x;ay+=w*y;bx+=w*u;by+=w*v;
    }
    if samples.len()<3||sw<=0.{return Err("facial calibration: insufficient active points".into());}
    ax/=sw;ay/=sw;bx/=sw;by/=sw;
    let(mut dot,mut cross,mut den,mut xx,mut yy,mut xy)=(0.,0.,0.,0.,0.,0.);
    for &(x,y,u,v,w) in &samples{
        let(x,y,u,v)=(x-ax,y-ay,u-bx,v-by);
        dot+=w*(x*u+y*v);cross+=w*(x*v-y*u);den+=w*(x*x+y*y);
        xx+=w*x*x;yy+=w*y*y;xy+=w*x*y;
    }
    if den<=1e-14||xx*yy-xy*xy<=den*den*1e-8{
        return Err("facial calibration: collinear or coincident projected anchors".into());
    }
    let a=dot/den;let b=cross/den;
    let scale=a.hypot(b);
    let camera=FacialCamera{roll_deg:b.atan2(a).to_degrees(),scale,
        cx:bx-a*ax+b*ay,cy:by-b*ax-a*ay,..base};
    camera.check()?;
    let(mut sq,mut max)=(0.,0.0f64);
    for &(x,y,u,v,w) in &samples{
        let r=(camera.cx+a*x-b*y-u).hypot(camera.cy+b*x+a*y-v);
        sq+=w*r*r;max=max.max(r);
    }
    Ok(FacialCalibration{camera,rms_pixels:(sq/sw).sqrt(),max_error_pixels:max,
        active_points:samples.len()})
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn recovers_known_similarity(){
        let true_camera=FacialCamera{yaw_deg:35.,pitch_deg:8.,roll_deg:-13.,
            scale:1900.,cx:620.,cy:340.,distance:None,pivot:Vec3::new(0.,0.14,0.)};
        let seed=FacialCamera{roll_deg:0.,scale:1.,cx:0.,cy:0.,..true_camera};
        let p=[Vec3::new(0.,0.05,0.07),Vec3::new(0.04,0.17,0.09),
            Vec3::new(-0.05,0.18,0.04),Vec3::new(0.,0.24,0.02)];
        let points=p.map(|p|(p,FacialObservation{pixel:true_camera.project(p).unwrap(),weight:1.}));
        let fit=calibrate_facial_orthographic(seed,&points).unwrap();
        assert!((fit.camera.scale-1900.).abs()<1e-8);
        assert!((fit.camera.roll_deg+13.).abs()<1e-8);
        assert!(fit.rms_pixels<1e-8);
        assert!(calibrate_facial_orthographic(seed,&[points[0];3]).is_err());
    }
}
