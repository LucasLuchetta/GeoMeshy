//! Anatomical junction refinement of the existing V2 cage.
use super::{TopographicBodyOptions,topographic_human_body_v2,topographic_body_landmarks};
use geomeshy_mesh::{Mesh,refine::{ContinuityOptions,ContinuityReport,RefineMask,RefineOptions}};

/// Select the actual V2 junction neighborhoods; exclude the face, palms
/// and soles. Anatomical reference positions scale with stature.
pub fn body_continuity_mask(mesh:&Mesh,o:TopographicBodyOptions)->Result<RefineMask,String>{
    let points=topographic_body_landmarks(o)?;
    let s=o.height/1.8;
    let mut weights=vec![0.0f64;mesh.v.len()];
    for (name,inner,outer) in [
        ("shoulder_R",0.055,0.155),("shoulder_L",0.055,0.155),
        ("hip_R",0.055,0.145),("hip_L",0.055,0.145),
        ("knee_R",0.035,0.095),("knee_L",0.035,0.095),
        ("elbow_R",0.025,0.075),("elbow_L",0.025,0.075),
        ("wrist_R",0.012,0.040),("wrist_L",0.012,0.040),
        ("ankle_R",0.020,0.065),("ankle_L",0.020,0.065),
        ("neck",0.035,0.105),
    ]{
        let center=points[name];
        let mask=mesh.landmark_distance_mask(&[center],inner*s,outer*s)?;
        for (w,&v) in weights.iter_mut().zip(mask.weights()){*w=w.max(v);}
    }
    for (w,p) in weights.iter_mut().zip(&mesh.v){
        // Keep the full topographic head and foot soles unchanged.
        if p.y>=1.565*s||p.y<=0.025*s{*w=0.;}
        // Hands are unchanged below the wrist transition. Do not smooth
        // the palm volume simply because it is close to a thigh.
        if p.x.abs()>0.42*s&&p.y<0.89*s{*w=0.;}
    }
    RefineMask::new(mesh,weights)
}

/// Return the original V2 connectivity and an explicit quality report.
/// A rejected search can leave V2 unchanged; the report exposes that
/// rather than falsely claiming an improvement.
pub fn topographic_body_continuity(o:TopographicBodyOptions,intensity:f64)->Result<ContinuityReport,String>{
    if !intensity.is_finite()||!(0.0..=1.).contains(&intensity){
        return Err("body continuity: intensity must be 0..1".into());
    }
    let m=topographic_human_body_v2(o)?;
    let mask=body_continuity_mask(&m,o)?;
    let s=o.height/1.8;
    let cfg=RefineOptions{iterations:6,strength:0.65*intensity,feature_angle:180.,
        max_displacement:0.028*s,color_seam:Some(0.),..Default::default()};
    let method=ContinuityOptions{normal_fraction:0.85,rest_screen:0.08,
        guard_contacts:true,contact_tolerance:1e-9*s};
    m.constrained_joint_fairing(&mask,&[],method,&cfg)
}
pub fn topographic_human_body_v3(o:TopographicBodyOptions,intensity:f64)->Result<Mesh,String>{
    Ok(topographic_body_continuity(o,intensity)?.mesh)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn continuity_preserves_budget_head_and_contact_guard(){
        let o=TopographicBodyOptions::default();
        let m=topographic_human_body_v2(o).unwrap();
        let r=topographic_body_continuity(o,0.8).unwrap();
        assert_eq!(m.f,r.mesh.f);assert_eq!(m.c,r.mesh.c);
        assert_eq!(r.mesh.f.len(),1936);
        assert_eq!(m.v.len(),r.mesh.v.len());
        assert!(r.mesh.boundary_loops().unwrap().is_empty());
        assert!(r.energy_after<=r.energy_before+1e-12);
        assert!(r.max_displacement<=0.028000001);
        assert!(r.contacts_after.unwrap()<=r.contacts_before.unwrap());
        for (&a,&b) in m.v.iter().zip(&r.mesh.v){
            if a.y>=1.565||a.y<=0.025{assert_eq!(a,b);}
        }
        assert_eq!(topographic_human_body_v3(o,0.).unwrap().v,m.v);
    }
}
