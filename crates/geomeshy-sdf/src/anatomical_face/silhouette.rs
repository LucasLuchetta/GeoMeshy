//! CPU silhouette sampling of the actual V5 implicit skin field.
//! The field is approximate, so rays use bounded uniform samples rather
//! than unsafe sphere tracing. The result is a raster approximation, not
//! an exact analytic contour, and can miss features below sampling scale.
use super::{AnatomicalFaceOptions,FacialDetailOptions,anatomical_face_v5_field};
use super::multiview::FacialCamera;
use geomeshy_core::Vec3;

#[derive(Clone,Copy,Debug)]
pub struct SilhouetteRaster{
    /// Image-space crop [left, top, width, height], in original pixels.
    pub crop:[f64;4],
    pub width:usize,
    pub height:usize,
    pub depth_samples:usize,
}
impl SilhouetteRaster{
    pub(super) fn check(self)->Result<(),String>{
        let [x,y,w,h]=self.crop;
        if [x,y,w,h].iter().any(|v|!v.is_finite()||v.abs()>1e6)
            ||w<1.||h<1.||!(16..=64).contains(&self.width)
            ||!(16..=64).contains(&self.height)||!(24..=96).contains(&self.depth_samples){
            return Err("facial silhouette: valid crop, 16..64 raster dimensions and 24..96 ray samples required".into());
        }
        Ok(())
    }
    pub(super) fn cost(self)->usize{self.width*self.height*self.depth_samples}
}
#[derive(Clone,Debug)]
pub struct FacialSilhouette{
    pub raster:SilhouetteRaster,
    /// Coverage at pixel centers, row-major, in [0,1].
    pub coverage:Vec<f64>,
}
impl FacialSilhouette{
    pub fn rows(&self)->Vec<String>{
        self.coverage.chunks(self.raster.width).map(|row|
            row.iter().map(|&v|if v>=0.5{'#'}else{'.'}).collect()).collect()
    }
    pub fn touches_border(&self)->bool{
        let(w,h)=(self.raster.width,self.raster.height);
        self.coverage.iter().enumerate().any(|(i,&v)|v>=0.5&&
            (i%w==0||i%w==w-1||i/w==0||i/w==h-1))
    }
}

/// Convert binary target rows to a coverage mask. Require a nonempty
/// foreground and background. Foreground must fit within the crop.
pub fn silhouette_from_rows(raster:SilhouetteRaster,rows:&[String])->Result<FacialSilhouette,String>{
    raster.check()?;
    if rows.len()!=raster.height{return Err("facial silhouette: incorrect row count".into());}
    let mut coverage=Vec::with_capacity(raster.width*raster.height);
    for row in rows{
        if row.len()!=raster.width{return Err("facial silhouette: incorrect row width".into());}
        for b in row.bytes(){
            coverage.push(match b{b'#'=>1.,b'.'=>0.,_=>return Err("facial silhouette: rows use only # and .".into())});
        }
    }
    let m=FacialSilhouette{raster,coverage};
    m.check_target()?;Ok(m)
}
impl FacialSilhouette{
    pub(super) fn check_target(&self)->Result<(),String>{
        self.raster.check()?;
        if self.coverage.len()!=self.raster.width*self.raster.height
            ||self.coverage.iter().any(|v|!v.is_finite()||!(0.0..=1.).contains(v))
            ||!self.coverage.iter().any(|&v|v>=0.5)
            ||!self.coverage.iter().any(|&v|v<0.5)||self.touches_border(){
            return Err("facial silhouette: target must contain foreground/background and a background border".into());
        }
        Ok(())
    }
}

fn ray_box(origin:Vec3,dir:Vec3,lo:Vec3,hi:Vec3,perspective:bool)->Option<(f64,f64)>{
    let mut a=if perspective{0.}else{f64::NEG_INFINITY};
    let mut b=f64::INFINITY;
    let p=origin.to_array();let d=dir.to_array();let l=lo.to_array();let h=hi.to_array();
    for i in 0..3{
        if d[i].abs()<1e-12{
            if p[i]<l[i]||p[i]>h[i]{return None;}
        }else{
            let x=(l[i]-p[i])/d[i];let y=(h[i]-p[i])/d[i];
            a=a.max(x.min(y));b=b.min(x.max(y));
            if b<=a{return None;}
        }
    }
    if a.is_finite()&&b.is_finite()&&b>a{Some((a,b))}else{None}
}

/// Sample the implicit skin field through the same reference crop as
/// the target. Soft coverage uses the minimum sampled field value and
/// a bounded transition width. Eyes are omitted from this skin-only
/// silhouette; internal occlusion and color are not modeled.
pub fn render_facial_silhouette(o:AnatomicalFaceOptions,d:FacialDetailOptions,
    camera:FacialCamera,raster:SilhouetteRaster)->Result<FacialSilhouette,String>{
    raster.check()?;camera.check()?;
    let f=anatomical_face_v5_field(o,d)?;
    let s=o.scale();
    let lo=Vec3::new(-0.45*s.x,-0.04*s.y,-0.40*s.z);
    let hi=Vec3::new(0.45*s.x,1.04*s.y,0.48*s.z);
    // Reject cameras whose near plane cuts the head bounding box.
    for x in [lo.x,hi.x]{for y in [lo.y,hi.y]{for z in [lo.z,hi.z]{
        camera.project(Vec3::new(x,y,z))?;
    }}}
    let [cx,cy,w,h]=raster.crop;
    let softness=o.height*0.006;
    let mut coverage=Vec::with_capacity(raster.width*raster.height);
    for y in 0..raster.height{for x in 0..raster.width{
        let uv=[cx+w*(x as f64+0.5)/raster.width as f64,
            cy+h*(y as f64+0.5)/raster.height as f64];
        let (p,dir)=camera.ray(uv)?;
        let mut v=1.;
        if let Some((a,b))=ray_box(p,dir,lo,hi,camera.distance.is_some()){
            v=f64::INFINITY;
            for k in 0..raster.depth_samples{
                let t=a+(b-a)*(k as f64+0.5)/raster.depth_samples as f64;
                let q=f.eval(p+dir*t);
                if !q.is_finite(){return Err("facial silhouette: nonfinite field".into());}
                v=v.min(q);
                // Once fully covered there is no reason to sample deeper.
                if v<=-softness{break;}
            }
        }
        let t=(0.5-v/(2.*softness)).clamp(0.,1.);
        coverage.push(t*t*(3.-2.*t));
    }}
    Ok(FacialSilhouette{raster,coverage})
}

#[derive(Clone,Copy,Debug)]
pub struct SilhouetteMetrics{
    pub iou:f64,
    pub soft_iou:f64,
    pub mean_absolute_error:f64,
    /// Symmetric boundary Chamfer distance normalized by raster diagonal.
    /// Uses distances between pixel centers on the 4-neighbor boundary.
    pub boundary_chamfer:f64,
    pub predicted_touches_border:bool,
}
fn boundary(m:&FacialSilhouette)->Vec<[f64;2]>{
    let(w,h)=(m.raster.width,m.raster.height);
    let mut p=Vec::new();
    for y in 0..h{for x in 0..w{
        if m.coverage[y*w+x]<0.5{continue;}
        if x==0||x==w-1||y==0||y==h-1
            ||m.coverage[y*w+x-1]<0.5||m.coverage[y*w+x+1]<0.5
            ||m.coverage[(y-1)*w+x]<0.5||m.coverage[(y+1)*w+x]<0.5{
            p.push([x as f64,y as f64]);
        }
    }}
    p
}
pub(super) fn overlap(a:&FacialSilhouette,b:&FacialSilhouette)->(f64,f64,f64){
    let(mut inter,mut union,mut soft_i,mut soft_u,mut mae)=(0.,0.,0.,0.,0.);
    for (&x,&y) in a.coverage.iter().zip(&b.coverage){
        if x>=0.5&&y>=0.5{inter+=1.;}
        if x>=0.5||y>=0.5{union+=1.;}
        soft_i+=x.min(y);soft_u+=x.max(y);mae+=(x-y).abs();
    }
    (if union>0.{inter/union}else{1.},if soft_u>0.{soft_i/soft_u}else{1.},
        mae/a.coverage.len() as f64)
}
pub fn compare_facial_silhouettes(a:&FacialSilhouette,b:&FacialSilhouette)
    ->Result<SilhouetteMetrics,String>{
    a.check_target()?;
    b.raster.check()?;
    if a.raster.width!=b.raster.width||a.raster.height!=b.raster.height||a.raster.crop!=b.raster.crop
        ||a.coverage.len()!=b.coverage.len()
        ||b.coverage.iter().any(|v|!v.is_finite()||!(0.0..=1.).contains(v)){
        return Err("facial silhouette: comparison requires matching raster and valid coverage".into());
    }
    let(iou,soft_iou,mae)=overlap(a,b);
    let x=boundary(a);let y=boundary(b);
    let diagonal=(a.raster.width as f64).hypot(a.raster.height as f64);
    let directed=|a:&[[f64;2]],b:&[[f64;2]]|{
        if a.is_empty()||b.is_empty(){return diagonal;}
        a.iter().map(|p|b.iter().map(|q|(p[0]-q[0]).powi(2)+(p[1]-q[1]).powi(2))
            .fold(f64::INFINITY,f64::min).sqrt()).sum::<f64>()/a.len() as f64
    };
    let chamfer=(directed(&x,&y)+directed(&y,&x))/(2.*diagonal);
    Ok(SilhouetteMetrics{iou,soft_iou,mean_absolute_error:mae,boundary_chamfer:chamfer,
        predicted_touches_border:b.touches_border()})
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::facial_preset_v5;
    #[test]
    fn ray_box_handles_parallel_and_inside_rays(){
        let a=Vec3::splat(-1.);let b=Vec3::splat(1.);
        assert_eq!(ray_box(Vec3::ZERO,Vec3::Z,a,b,false),Some((-1.,1.)));
        assert_eq!(ray_box(Vec3::ZERO,Vec3::Z,a,b,true),Some((0.,1.)));
        assert!(ray_box(Vec3::new(2.,0.,0.),Vec3::Z,a,b,false).is_none());
    }
    #[test]
    fn exact_mask_comparison_and_rejection(){
        let r=SilhouetteRaster{crop:[0.,0.,100.,100.],width:16,height:16,depth_samples:24};
        let rows:Vec<String>=(0..16).map(|y|(0..16).map(|x|if (4..12).contains(&x)&&(4..12).contains(&y){'#'}else{'.'}).collect()).collect();
        let m=silhouette_from_rows(r,&rows).unwrap();
        let q=compare_facial_silhouettes(&m,&m).unwrap();
        assert_eq!(q.iou,1.);assert_eq!(q.soft_iou,1.);assert_eq!(q.boundary_chamfer,0.);
        assert!(silhouette_from_rows(r,&vec!["################".into();16]).is_err());
    }
    #[test]
    fn renders_visible_skin_and_repeatable_mask(){
        let(o,d)=facial_preset_v5("neutral").unwrap();
        let camera=FacialCamera{yaw_deg:0.,pitch_deg:0.,roll_deg:0.,scale:1000.,
            cx:200.,cy:200.,distance:None,pivot:Vec3::new(0.,0.14,0.)};
        let r=SilhouetteRaster{crop:[0.,0.,400.,400.],width:24,height:24,depth_samples:48};
        let a=render_facial_silhouette(o,d,camera,r).unwrap();
        assert!(!a.touches_border());
        assert!(a.coverage.iter().any(|&v|v>0.9));
        assert_eq!(a.rows(),render_facial_silhouette(o,d,camera,r).unwrap().rows());
        assert!(silhouette_from_rows(r,&a.rows()).is_ok());
    }
}
