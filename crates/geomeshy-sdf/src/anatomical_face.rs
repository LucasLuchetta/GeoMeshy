//! Experimental procedural facial sculpt, defined by a continuous implicit
//! loft with anatomically located relief fields. No rectangular face patches,
//! imported mesh, textures, or separate lips/eyelid geometry.
use crate::{ellipsoid, smin, Sdf, VolumeGrid};
use geomeshy_core::{Rgb, Vec3};
use geomeshy_mesh::Mesh;
use std::collections::BTreeMap;
mod orbital;
mod topographic;
mod topographic_body;
pub use topographic_body::{body_continuity_mask,topographic_body_continuity,topographic_human_body_v3,topographic_human_body,TopographicBodyOptions,topographic_human_body_v2,topographic_body_landmarks};
pub use topographic::topographic_face_study;
mod primary_cage;
pub use primary_cage::primary_face_cage;
mod details;
mod fitting;
mod multiview;
mod calibration;
mod silhouette;
mod contour_fit;
pub use calibration::{FacialCalibration,calibrate_facial_orthographic};
pub use silhouette::{SilhouetteRaster,FacialSilhouette,SilhouetteMetrics,silhouette_from_rows,render_facial_silhouette,compare_facial_silhouettes};
pub use contour_fit::{FacialContourView,ContourFitOptions,ContourFitResult,fit_facial_contours};
pub use multiview::{FacialCamera, FacialObservation, FacialView, MultiviewFitOptions, MultiviewFitResult, project_facial_landmarks, triangulate_facial_point, fit_facial_multiview};
pub use details::FacialDetailOptions;
pub use fitting::{anatomical_face_v5, anatomical_face_v5_field, anatomical_face_v5_landmarks, facial_preset_v5, fit_facial_landmarks_v5, FacialFitResult};
pub use orbital::{anatomical_face_v4,anatomical_face_v4_field};

#[derive(Clone, Copy, Debug)]
pub struct AnatomicalFaceOptions {
    pub height: f64,
    pub width: f64,
    pub depth: f64,
    pub jaw: f64,
    pub cheek: f64,
    pub brow: f64,
    pub nose: f64,
    pub lip: f64,
    pub eye_open: f64,
    pub eye_gap_ratio: f64,
    pub eye_tilt_deg: f64,
    pub ears: bool,
    pub res: f64,
    pub max_triangles: usize,
    pub color: Rgb,
}
impl Default for AnatomicalFaceOptions {
    fn default() -> Self {
        Self {
            height:0.28, width:0.202, depth:0.224,
            jaw:1.0, cheek:1.0, brow:1.0, nose:1.0, lip:1.0,
            eye_open:0.65, eye_gap_ratio:1.0, eye_tilt_deg:6.0,
            ears:true, res:0.0032, max_triangles:200_000, color:[0.55;3],
        }
    }
}
impl AnatomicalFaceOptions {
    fn check(self) -> Result<(),String> {
        let valid=|v:f64,lo:f64,hi:f64| v.is_finite() && (lo..=hi).contains(&v);
        if !valid(self.height,0.10,0.50)
            || !valid(self.width/self.height,0.60,0.84)
            || !valid(self.depth/self.height,0.62,0.94)
            || [self.jaw,self.cheek,self.brow,self.nose,self.lip].iter()
                .any(|&v|!valid(v,0.65,1.35))
            || !valid(self.eye_open,0.35,1.0)
            || !valid(self.eye_gap_ratio,0.85,1.15)
            || !valid(self.eye_tilt_deg,-5.,12.)
            || !valid(self.res/self.height,0.008,0.04)
            || !(1000..=500_000).contains(&self.max_triangles)
            || self.color.iter().any(|&v|!valid(v,0.,1.)) {
            return Err("anatomical face: invalid size ratios, controls, resolution or triangle budget".into());
        }
        Ok(())
    }
    fn scale(self) -> Vec3 {
        Vec3::new(self.width/0.70,self.height,self.depth/0.70)
    }
}

// y, half width, unfeatured front z, rear z. The chin has a broad flat
// transition, mandibular angle is separate from cheek and cranium.
// The reference coordinates are dimensionless; +Z is anterior.
const SECTIONS:[[f64;4];13]=[
    [0.000,0.002,0.105,0.101],
    [0.025,0.115,0.188,0.005],
    [0.080,0.205,0.231,-0.101],
    [0.160,0.255,0.235,-0.174],
    [0.250,0.285,0.216,-0.245],
    [0.360,0.323,0.216,-0.299],
    [0.470,0.350,0.230,-0.334],
    [0.570,0.337,0.233,-0.350],
    [0.680,0.336,0.254,-0.345],
    [0.790,0.319,0.245,-0.315],
    [0.900,0.260,0.190,-0.250],
    [0.975,0.140,0.093,-0.155],
    [1.000,0.002,-0.028,-0.032],
];

fn smoothstep(x:f64)->f64 {
    let t=x.clamp(0.,1.); t*t*(3.-2.*t)
}
fn gauss(x:f64,y:f64,cx:f64,cy:f64,sx:f64,sy:f64)->f64 {
    let a=(x-cx)/sx;let b=(y-cy)/sy;
    let q=a*a+b*b;
    // Smooth compact taper keeps distant features independent.
    if q>=16. {0.} else {(-0.5*q).exp()*smoothstep((16.-q)/7.)}
}
fn slope(i:usize,c:usize)->f64 {
    let sec=|a:usize,b:usize| (SECTIONS[b][c]-SECTIONS[a][c])/(SECTIONS[b][0]-SECTIONS[a][0]);
    if i==0{return sec(0,1);}
    if i==SECTIONS.len()-1{return sec(i-1,i);}
    let a=sec(i-1,i);let b=sec(i,i+1);
    // Monotone cubic Hermite tangent: no overshoot at local extrema.
    if a*b<=0. {0.} else {2.*a*b/(a+b)}
}
fn profile(y:f64,c:usize)->f64 {
    let y=y.clamp(0.,1.);
    let i=SECTIONS.partition_point(|p|p[0]<=y).saturating_sub(1).min(SECTIONS.len()-2);
    let a=SECTIONS[i];let b=SECTIONS[i+1];let h=b[0]-a[0];let t=(y-a[0])/h;
    let t2=t*t;let t3=t2*t;
    (2.*t3-3.*t2+1.)*a[c]+(t3-2.*t2+t)*h*slope(i,c)
        +(-2.*t3+3.*t2)*b[c]+(t3-t2)*h*slope(i+1,c)
}
fn eye_center(o:AnatomicalFaceOptions)->f64 {
    // Projected eye width is 0.15 head heights; inner gap is independent.
    0.075*(1.+o.eye_gap_ratio)
}
fn eye_line(o:AnatomicalFaceOptions,x:f64)->(f64,f64,f64) {
    let u=(x-eye_center(o))/0.075;
    let y=0.555+(x-eye_center(o))*o.eye_tilt_deg.to_radians().tan();
    let a=(1.-u*u).max(0.);
    // Distinct cubic Bezier-like profiles with shared canthi.
    let upper=y+0.045*o.eye_open*a*(1.-0.13*u.clamp(-1.,1.));
    let lower=y-0.031*o.eye_open*a*(1.+0.10*u.clamp(-1.,1.));
    (u,upper,lower)
}
fn relief(o:AnatomicalFaceOptions,x:f64,y:f64,ocular_relief:bool)->f64 {
    let g=|cx,cy,sx,sy|gauss(x,y,cx,cy,sx,sy);
    let eye=eye_center(o);
    // Frontal plane, supraciliary arch, orbital hollow, zygomatic pad,
    // buccal hollow, masseter and mental prominence.
    let mut d=0.028*o.brow*g(eye,0.635,0.071,0.030)
        -0.040*g(eye,0.563,0.076,0.044)
        +0.035*o.cheek*g(0.232,0.440,0.075,0.054)
        -0.018*g(0.237,0.320,0.065,0.048)
        +0.015*o.jaw*g(0.226,0.216,0.067,0.060)
        +0.023*g(0.,0.105,0.098,0.043);
    // The integrated ocular relief is a neutral clay sculpt, not an
    // independent eyeball or a riggable aperture. All folds taper at canthi.
    let (u,upper,lower)=eye_line(o,x);
    let edge=smoothstep((1.-u.abs())/0.22);
    if ocular_relief && edge>0. {
        let cy=(upper+lower)*0.5;
        let h=((upper-lower)*0.5).max(0.005);
        let mound=(1.-((y-cy)/h).powi(2)).clamp(0.,1.);
        d+=edge*(0.027*mound*mound
            -0.009*(-0.5*((y-upper)/0.007).powi(2)).exp()
            -0.006*(-0.5*((y-lower)/0.006).powi(2)).exp()
            +0.006*(-0.5*((y-upper-0.011)/0.009).powi(2)).exp()
            +0.004*(-0.5*((y-lower+0.010)/0.010).powi(2)).exp()
            -0.005*(-0.5*((y-upper-0.027)/0.009).powi(2)).exp());
    }
    // Nasal bridge, tip, ala and columella; depressions represent nostril
    // shadows geometrically without creating internal disconnected cavities.
    d+=o.nose*(0.070*g(0.,0.510,0.037,0.090)
        +0.073*g(0.,0.407,0.040,0.037)
        +0.045*g(0.045,0.396,0.023,0.023)
        +0.023*g(0.,0.375,0.014,0.025)
        -0.025*g(0.035,0.373,0.015,0.009));
    // Orbicularis oris and philtrum, with tapered upper/lower lip relief.
    d+=0.016*g(0.,0.273,0.125,0.048)
        +0.009*g(0.021,0.325,0.013,0.028)
        -0.006*g(0.,0.325,0.013,0.027)
        -0.012*g(0.,0.177,0.085,0.018);
    let u=x/0.126;
    let taper=smoothstep((1.-u.abs())/0.32);
    if taper>0. {
        let line=0.235+0.006*u*u;
        let cupid=0.006*(-0.5*((x-0.034)/0.016).powi(2)).exp();
        d+=o.lip*taper*(0.013*(-0.5*((y-line-0.013-cupid)/0.012).powi(2)).exp()
            +0.018*(-0.5*((y-line+0.018)/0.015).powi(2)).exp()
            -0.014*(-0.5*((y-line)/0.006).powi(2)).exp());
    }
    d
}
fn head_distance(o:AnatomicalFaceOptions,p:Vec3,ocular_relief:bool)->f64 {
    let y=p.y.clamp(0.,1.);
    let jaw=gauss(0.,y,0.,0.19,1.,0.12);
    let w=(profile(y,1)*(1.+0.24*(o.jaw-1.)*jaw)).max(0.002);
    let front=profile(y,2);
    let rear=profile(y,3);
    let mid=(front+rear)*0.5;
    let radius=((front-rear)*0.5).max(0.002);
    let x=p.x.abs();
    let gate=smoothstep((1.-x/w)/0.30)*smoothstep(y/0.045)*smoothstep((1.-y)/0.06);
    let (z,n)=if p.z>=mid {
        ((p.z-mid)/(radius+gate*relief(o,x,y,ocular_relief)).max(0.002),2.20+1.20*jaw)
    }else{((mid-p.z)/radius,2.0)};
    // Approximate signed implicit field. Only the zero set is used;
    // this is not an exact Euclidean distance for sphere tracing.
    let radial=((x/w).powf(n)+z.powf(n)).powf(1./n)-1.;
    (radial*w.min(radius)).max((-p.y).max(p.y-1.))
}

/// Continuous head field in metric coordinates. Anatomical structures
/// are analytic relief approximations, not a biomechanical skull model.
pub fn anatomical_face_field(o:AnatomicalFaceOptions)->Result<Sdf,String> {
    face_field(o,true)
}
fn face_field(o:AnatomicalFaceOptions,ocular_relief:bool)->Result<Sdf,String> {
    o.check()?;
    let scale=o.scale();
    let ear=ellipsoid(Vec3::new(0.337,0.470,-0.035),Vec3::new(0.064,0.114,0.059));
    let bowl=ellipsoid(Vec3::new(0.365,0.480,0.019),Vec3::new(0.033,0.073,0.027));
    let tragus=ellipsoid(Vec3::new(0.321,0.448,0.011),Vec3::new(0.026,0.033,0.020));
    Ok(Sdf::new(move |p| {
        let q=Vec3::new(p.x/scale.x,p.y/scale.y,p.z/scale.z);
        let mut d=head_distance(o,q,ocular_relief);
        if o.ears {
            let s=Vec3::new(q.x.abs(),q.y,q.z);
            // Blend external ear into the head and carve a shallow concha.
            let e=-smin(-ear.eval(s),bowl.eval(s),0.006);
            let e=smin(e,tragus.eval(s),0.009);
            d=smin(d,e,0.018);
        }
        d*scale.x.min(scale.y).min(scale.z)
    }))
}

fn one_component(m:&Mesh)->bool {
    if m.v.is_empty() || m.f.is_empty(){return false;}
    let mut parent:Vec<usize>=(0..m.v.len()).collect();
    fn root(p:&mut [usize],mut i:usize)->usize {
        while p[i]!=i {p[i]=p[p[i]];i=p[i];} i
    }
    for f in &m.f {
        let a=root(&mut parent,f[0] as usize);
        for &v in &f[1..] {
            let b=root(&mut parent,v as usize);
            let a=root(&mut parent,a);
            parent[b]=a;
        }
    }
    let a=root(&mut parent,0);
    (0..m.v.len()).all(|i|root(&mut parent,i)==a)
}

/// Sample a single scalar field on the existing bounded VolumeGrid.
/// Reject open or disconnected outputs; retry only ambiguous lattice
/// configurations with a deterministic small origin shift, then use a
/// conforming tetrahedral fallback at the same grid resolution.
pub fn anatomical_face_v3(o:AnatomicalFaceOptions)->Result<Mesh,String> {
    let f=anatomical_face_field(o)?;
    extract_face(o,&f)
}
fn extract_face(o:AnatomicalFaceOptions,f:&Sdf)->Result<Mesh,String>{
    let s=o.scale();
    let lo=Vec3::new(-0.435*s.x,-0.025*s.y,-0.38*s.z);
    let hi=Vec3::new(0.435*s.x,1.025*s.y,0.45*s.z);
    let mut last=String::new();
    let mut fallback_grid=None;
    for shift in [0.,0.173,0.371] {
        let pad=Vec3::new(0.31+shift,0.47+shift,0.61+shift)*o.res;
        let grid=VolumeGrid::sample(f,lo-pad,hi+pad,o.res)?;
        match grid.extract(0.,o.color,o.max_triangles) {
            Ok(m) if m.volume()>0. && one_component(&m) =>
                return Ok(m.named("anatomical_face_v3").shade_smooth()),
            Ok(_) => last="anatomical face: empty or disconnected surface".into(),
            Err(e) if e.contains("ambiguous") || e.contains("degenerate") => last=e,
            Err(e)=>return Err(e),
        }
        if fallback_grid.is_none(){fallback_grid=Some(grid);}
    }
    // Surface Nets can collapse multiple crossings onto one dual edge.
    // Extract the original sampled field without merging those sheets.
    let grid=fallback_grid.ok_or("anatomical face: no fallback grid")?;
    let m=grid.extract_tetrahedral(0.,o.color,o.max_triangles)
        .map_err(|e|format!("anatomical face: Surface Nets: {last}; tetrahedral fallback: {e}"))?;
    if m.volume()<=0. || !one_component(&m) {
        return Err(format!("anatomical face: Surface Nets: {last}; tetrahedral fallback is empty or disconnected"));
    }
    Ok(m.named("anatomical_face_v3").shade_smooth())
}

/// Surface anchors obtained by solving the zero field along the anterior
/// ray at an authored anatomical X/Y location. These are not mesh indices.
pub fn anatomical_face_v3_landmarks(o:AnatomicalFaceOptions)->Result<BTreeMap<String,Vec3>,String> {
    let f=anatomical_face_field(o)?;
    let s=o.scale();
    let eye=eye_center(o);
    let mut out=BTreeMap::new();
    let mut insert=|name:&str,x:f64,y:f64|->Result<(),String>{
        let (mut a,mut b)=(-0.02,0.45);
        let point=|z|Vec3::new(x*s.x,y*s.y,z*s.z);
        if f.eval(point(a))>=0. || f.eval(point(b))<=0. {
            return Err(format!("anatomical face: landmark {name} outside bracket"));
        }
        for _ in 0..48 {
            let mid=(a+b)*0.5;
            if f.eval(point(mid))<0. {a=mid;}else{b=mid;}
        }
        out.insert(name.into(),point((a+b)*0.5));Ok(())
    };
    for (name,x,y) in [("chin",0.,0.105),("nose_tip",0.,0.407),
        ("nose_bridge",0.,0.51),("mouth_center",0.,0.235),
        ("forehead",0.,0.75),("cheek_L",-0.232,0.44),("cheek_R",0.232,0.44)] {
        insert(name,x,y)?;
    }
    for (side,sign) in [("L",-1.),("R",1.)] {
        for (label,x) in [("inner",eye-0.075),("outer",eye+0.075)] {
            let (_,upper,lower)=eye_line(o,x);
            insert(&format!("eye_{side}_{label}"),sign*x,(upper+lower)*0.5)?;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_is_finite_symmetric_and_has_anatomical_profile() {
        let o=AnatomicalFaceOptions::default();
        let f=anatomical_face_field(o).unwrap();
        for x in [-0.07,0.,0.07] {for y in [0.02,0.10,0.16,0.24] {
            for z in [-0.08,0.,0.07,0.12] {
                let a=f.eval(Vec3::new(x,y,z));
                let b=f.eval(Vec3::new(-x,y,z));
                assert!(a.is_finite());assert!((a-b).abs()<1e-12);
            }
        }}
        let l=anatomical_face_v3_landmarks(o).unwrap();
        assert!(l["nose_tip"].z>l["nose_bridge"].z);
        assert!(l["nose_tip"].z>l["mouth_center"].z);
        assert!((l["cheek_L"].x+l["cheek_R"].x).abs()<1e-12);
        let w=(l["eye_R_outer"].x-l["eye_R_inner"].x).abs();
        let gap=l["eye_R_inner"].x-l["eye_L_inner"].x;
        assert!((gap/w-o.eye_gap_ratio).abs()<1e-9);
        for p in l.values(){assert!(f.eval(*p).abs()<1e-10);}
    }
    #[test]
    fn mesh_is_single_closed_gray_surface_with_budget() {
        let o=AnatomicalFaceOptions{res:0.0045,..Default::default()};
        let m=anatomical_face_v3(o).unwrap();
        assert!(m.f.len()>1000 && m.f.len()<=o.max_triangles);
        assert!(m.volume()>0. && one_component(&m));
        assert!(m.boundary_loops().unwrap().is_empty());
        assert!(m.c.iter().all(|&c|c==o.color));
        assert!(m.smooth.contains("anatomical_face_v3"));
    }
    #[test]
    fn bad_parameters_fail_without_sampling() {
        let o=AnatomicalFaceOptions::default();
        assert!(anatomical_face_v3(AnatomicalFaceOptions{res:0.,..o}).is_err());
        assert!(anatomical_face_field(AnatomicalFaceOptions{jaw:f64::NAN,..o}).is_err());
        assert!(anatomical_face_v3(AnatomicalFaceOptions{max_triangles:10,..o}).is_err());
    }
}
