//! V5 composition, procedural style presets and deterministic bounded
//! landmark fitting. Fitting operates on analytic surface anchors, never
//! on external meshes or inferred image landmarks.
use super::{AnatomicalFaceOptions, FacialDetailOptions, eye_center, eye_line};
use super::details::{anterior_point, detailed_base};
use super::orbital::{orbital_field_from_base, build_orbital_face};
use crate::Sdf;
use geomeshy_core::{Rgb,Vec3};
use geomeshy_mesh::Mesh;
use std::collections::BTreeMap;

/// V5 composes the new nasal/labial/planar field with the existing V4
/// socket geometry. Its two globes are independent from the skin field.
pub fn anatomical_face_v5_field(o:AnatomicalFaceOptions,d:FacialDetailOptions)
    ->Result<Sdf,String>{
    Ok(orbital_field_from_base(o,detailed_base(o,d)?)?.0)
}
pub fn anatomical_face_v5(o:AnatomicalFaceOptions,d:FacialDetailOptions,
    polish_iterations:usize,sclera:Rgb,iris:Option<Rgb>)->Result<Mesh,String>{
    let (f,eyes)=orbital_field_from_base(o,detailed_base(o,d)?)?;
    build_orbital_face(o,polish_iterations,sclera,iris,f,eyes,"anatomical_face_v5_skin")
}

/// Artistic starting points; these are authored controls, not statistical
/// ethnicity/age classifiers or claims of biologically canonical faces.
/// The caller may override dimensions, resolution and budget explicitly.
pub fn facial_preset_v5(name:&str)->Result<(AnatomicalFaceOptions,FacialDetailOptions),String>{
    let mut o=AnatomicalFaceOptions{max_triangles:250_000,..Default::default()};
    let mut d=FacialDetailOptions::default();
    match name {
        "neutral"=>{},
        "angular"=>{
            o.jaw=1.28;o.cheek=1.15;o.brow=1.12;o.nose=1.05;
            o.eye_open=0.62;o.eye_tilt_deg=5.;
            d.jaw_plane=0.90;d.cheek_plane=0.70;d.muscle_definition=0.65;
            d.lip_fullness=0.72;
        }
        "anime"=>{
            o.width=o.height*0.75;o.depth=o.height*0.74;
            o.jaw=0.82;o.cheek=0.9;o.brow=0.76;o.nose=0.76;
            o.eye_open=0.98;o.eye_gap_ratio=1.10;o.eye_tilt_deg=8.;
            d.nasal_tip=0.70;d.lip_width=0.90;d.lip_fullness=0.65;
            d.jaw_plane=0.30;d.cheek_plane=0.28;d.muscle_definition=0.18;
        }
        "soft"=>{
            o.jaw=0.80;o.cheek=1.12;o.brow=0.78;o.nose=0.9;
            o.eye_open=0.80;o.eye_tilt_deg=4.;
            d.jaw_plane=0.18;d.cheek_plane=0.25;d.muscle_definition=0.12;
            d.lip_fullness=1.10;
        }
        "heroic"=>{
            o.width=o.height*0.78;o.depth=o.height*0.82;
            o.jaw=1.32;o.cheek=1.24;o.brow=1.22;o.nose=1.12;
            o.eye_open=0.54;o.eye_tilt_deg=3.;
            d.jaw_plane=1.;d.cheek_plane=0.85;d.muscle_definition=0.80;
            d.lip_width=1.08;
        }
        "elder"=>{
            o.jaw=0.94;o.cheek=1.22;o.brow=1.22;o.nose=1.27;
            o.eye_open=0.48;o.eye_tilt_deg=-2.;
            d.jaw_plane=0.75;d.cheek_plane=0.85;d.muscle_definition=0.95;
            d.lip_fullness=0.55;d.philtrum=0.9;
        }
        _=>return Err(format!("facial V5: unknown preset '{name}'; choose neutral, angular, anime, soft, heroic or elder")),
    }
    o.check()?;d.check()?;Ok((o,d))
}

const ANCHORS:[(&str,f64,f64);19]=[
    ("chin",0.,0.105),("nose_tip",0.,0.414),("nose_bridge",0.,0.510),
    ("columella",0.,0.373),("ala_L",-0.052,0.394),("ala_R",0.052,0.394),
    ("philtrum",0.,0.319),("mouth_center",0.,0.235),
    ("upper_lip",0.,0.251),("lower_lip",0.,0.218),
    ("cheek_L",-0.232,0.440),("cheek_R",0.232,0.440),
    ("jaw_L",-0.207,0.176),("jaw_R",0.207,0.176),
    ("brow_L",-0.15,0.635),("brow_R",0.15,0.635),
    ("forehead",0.,0.75),("temple_L",-0.23,0.68),("temple_R",0.23,0.68),
];

/// Landmarks of the continuous pre-orbital, pre-nostril relief. These
/// anchors remain defined even when an aperture or nostril removes the
/// corresponding skin location in the final mesh. Coordinates are meters.
pub fn anatomical_face_v5_landmarks(o:AnatomicalFaceOptions,d:FacialDetailOptions)
    ->Result<BTreeMap<String,Vec3>,String>{
    let f=detailed_base(o,FacialDetailOptions{nostrils:false,..d})?;
    let s=o.scale();
    let mut out=BTreeMap::new();
    for (name,x,y) in ANCHORS{
        let x=if name.starts_with("ala_"){x*d.nasal_width}
            else if name.starts_with("brow_"){x.signum()*eye_center(o)}else{x};
        out.insert(name.into(),anterior_point(&f,s,x,y)?);
    }
    for (side,sign) in [("L",-1.),("R",1.)]{
        let x=0.126*d.lip_width;
        out.insert(format!("mouth_{side}"),anterior_point(&f,s,sign*x,0.238)?);
        for (label,x) in [("inner",eye_center(o)-0.075),("outer",eye_center(o)+0.075)]{
            let (_,up,down)=eye_line(o,x);
            out.insert(format!("eye_{side}_{label}"),anterior_point(&f,s,sign*x,(up+down)*0.5)?);
        }
    }
    Ok(out)
}

#[derive(Clone,Debug)]
pub struct FacialFitResult{
    pub face:AnatomicalFaceOptions,
    pub detail:FacialDetailOptions,
    /// RMS Euclidean anchor error divided by the fixed head height.
    pub initial_error:f64,
    pub final_error:f64,
    pub evaluations:usize,
    pub accepted_steps:usize,
}

// Coordinate-search bounds match the public options. Height, depth,
// width, resolution, nostril radius and material are deliberately fixed.
pub(super) const BOUNDS:[(f64,f64);13]=[
    (0.65,1.35),(0.65,1.35),(0.65,1.35),(0.65,1.35),(0.65,1.35),
    (0.85,1.15),(-5.,12.),(0.8,1.2),(0.65,1.25),(0.8,1.2),
    (0.5,1.25),(0.,1.),(0.,1.),
];
pub(super) fn controls(o:AnatomicalFaceOptions,d:FacialDetailOptions)->[f64;13]{
    [o.jaw,o.cheek,o.brow,o.nose,o.lip,o.eye_gap_ratio,o.eye_tilt_deg,
        d.nasal_width,d.nasal_tip,d.lip_width,d.lip_fullness,d.jaw_plane,d.cheek_plane]
}
pub(super) fn apply(mut o:AnatomicalFaceOptions,mut d:FacialDetailOptions,p:[f64;13])
    ->(AnatomicalFaceOptions,FacialDetailOptions){
    o.jaw=p[0];o.cheek=p[1];o.brow=p[2];o.nose=p[3];o.lip=p[4];
    o.eye_gap_ratio=p[5];o.eye_tilt_deg=p[6];
    d.nasal_width=p[7];d.nasal_tip=p[8];d.lip_width=p[9];
    d.lip_fullness=p[10];d.jaw_plane=p[11];d.cheek_plane=p[12];(o,d)
}
fn objective(o:AnatomicalFaceOptions,d:FacialDetailOptions,
    targets:&BTreeMap<String,Vec3>)->Result<f64,String>{
    let l=anatomical_face_v5_landmarks(o,d)?;
    let mut sum=0.;
    for (name,&target) in targets{
        let p=l.get(name).ok_or_else(||format!("facial fitting: unknown anchor '{name}'"))?;
        let delta=(*p-target)/o.height;
        sum+=delta.dot(delta);
    }
    Ok(sum/targets.len() as f64)
}

/// Fit explicit landmark targets in the head coordinate system (meters).
/// A deterministic coordinate pattern search accepts only lower objective
/// values. No mesh extraction is performed during optimization. It does
/// not prove the fitted final mesh is valid or artistically superior.
pub fn fit_facial_landmarks_v5(o:AnatomicalFaceOptions,d:FacialDetailOptions,
    targets:&BTreeMap<String,Vec3>,passes:usize)->Result<FacialFitResult,String>{
    o.check()?;d.check()?;
    if targets.is_empty()||targets.len()>25||!(1..=12).contains(&passes)
        ||targets.values().any(|p|p.to_array().iter().any(|v|!v.is_finite()||v.abs()>2.*o.height)){
        return Err("facial fitting: 1..25 finite targets in head coordinates and 1..12 passes required".into());
    }
    let mut best=controls(o,d);
    let initial=objective(o,d,targets)?;
    let mut score=initial;
    let mut evaluations=1;
    let mut accepted=0;
    let mut fraction=0.25;
    for _ in 0..passes{
        let mut improved=false;
        for i in 0..BOUNDS.len(){
            let (lo,hi)=BOUNDS[i];
            let origin=best;
            for sign in [-1.,1.]{
                let mut p=origin;
                p[i]=(p[i]+sign*fraction*(hi-lo)).clamp(lo,hi);
                if p[i]==origin[i]{continue;}
                let (a,b)=apply(o,d,p);
                evaluations+=1;
                // Extreme candidate shapes can lose a ray intersection.
                // Reject that trial, never replace an already valid best.
                if let Ok(err)=objective(a,b,targets){
                    if err+1e-16<score{
                        best=p;score=err;accepted+=1;improved=true;
                    }
                }
            }
        }
        fraction*=if improved{0.82}else{0.5};
        if score<1e-16{break;}
    }
    let (face,detail)=apply(o,d,best);
    Ok(FacialFitResult{face,detail,initial_error:initial.sqrt(),
        final_error:score.sqrt(),evaluations,accepted_steps:accepted})
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn presets_and_landmarks_are_deterministic(){
        for name in ["neutral","angular","anime","soft","heroic","elder"]{
            let (o,d)=facial_preset_v5(name).unwrap();
            let l=anatomical_face_v5_landmarks(o,d).unwrap();
            assert_eq!(l.len(),25);
            assert!((l["cheek_L"].x+l["cheek_R"].x).abs()<1e-10);
            assert!((l["cheek_L"].z-l["cheek_R"].z).abs()<1e-10);
            assert_eq!(l,anatomical_face_v5_landmarks(o,d).unwrap());
        }
        assert!(facial_preset_v5("invalid").is_err());
    }
    #[test]
    fn synthetic_target_fit_reduces_error_and_keeps_fixed_dimensions(){
        let (o,d)=facial_preset_v5("neutral").unwrap();
        let target=anatomical_face_v5_landmarks(
            AnatomicalFaceOptions{nose:1.24,jaw:1.20,..o},
            FacialDetailOptions{lip_width:1.12,..d}).unwrap();
        let fit=fit_facial_landmarks_v5(o,d,&target,6).unwrap();
        assert!(fit.initial_error>0.);
        assert!(fit.final_error<fit.initial_error*0.8);
        assert!(fit.evaluations<=1+6*26);
        assert_eq!(fit.face.height,o.height);assert_eq!(fit.face.res,o.res);
        let repeat=fit_facial_landmarks_v5(o,d,&target,6).unwrap();
        assert_eq!(fit.final_error,repeat.final_error);
        assert!(fit_facial_landmarks_v5(o,d,&BTreeMap::new(),6).is_err());
    }
    #[test]
    fn v5_mesh_retains_named_closed_skin_and_eyes(){
        let (mut o,d)=facial_preset_v5("angular").unwrap();
        o.res=0.0036;
        let m=anatomical_face_v5(o,d,0,o.color,None).unwrap();
        assert!(m.f.len()<=o.max_triangles);
        assert!(m.boundary_loops().unwrap().is_empty());
        for name in ["anatomical_face_v5_skin","eyeball_L","eyeball_R"]{
            assert!(m.grp().iter().any(|g|g.name==name));
        }
    }
}
