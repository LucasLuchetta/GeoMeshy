//! Anatomically inspired primary-form body, version 2.
//! Separate skeletal reference, asymmetric muscle envelopes and connected
//! surface. Original authored coordinates, not measured anthropometry.
//! Inspired by Scheepers et al. (1997), DOI 10.1145/258734.258827.
use super::{Cage,shoulder_loop,open_head_at};
use geomeshy_core::{Rgb,Vec3};
use geomeshy_mesh::Mesh;
use std::{collections::BTreeMap,f64::consts::TAU};

#[derive(Clone,Copy,Debug)]
pub struct TopographicBodyOptions{
    pub height:f64,
    /// Relative musculature envelope, not mass in kilograms.
    pub build:f64,
    /// Interpolate between primary and more pronounced muscle planes.
    pub definition:f64,
    pub color:Rgb,
    pub smooth:bool,
}
impl Default for TopographicBodyOptions{
    fn default()->Self{Self{height:1.8,build:1.,definition:0.7,color:[0.65;3],smooth:false}}
}
impl TopographicBodyOptions{
    fn check(self)->Result<(),String>{
        if !self.height.is_finite()||!(1.2..=2.4).contains(&self.height)
            ||!self.build.is_finite()||!(0.85..=1.15).contains(&self.build)
            ||!self.definition.is_finite()||!(0.0..=1.).contains(&self.definition)
            ||self.color.iter().any(|v|!v.is_finite()||!(0.0..=1.).contains(v)){
            return Err("topographic body V2: invalid height, build, definition or color".into());
        }
        Ok(())
    }
}
#[derive(Clone,Copy)]
struct Skeleton{
    shoulder:Vec3,elbow:Vec3,wrist:Vec3,
    hip:Vec3,knee:Vec3,ankle:Vec3,
}
fn skeleton(o:TopographicBodyOptions)->Skeleton{
    let dx=(o.build-1.)*0.10;
    Skeleton{
        shoulder:Vec3::new(0.205+dx,1.425,-0.014),
        elbow:Vec3::new(0.356+dx,1.153,0.003),
        wrist:Vec3::new(0.465+dx,0.917,0.020),
        hip:Vec3::new(0.088,0.915,-0.013),
        knee:Vec3::new(0.104,0.496,0.021),
        ankle:Vec3::new(0.119,0.133,0.002),
    }
}
fn lerp(a:Vec3,b:Vec3,t:f64)->Vec3{a*(1.-t)+b*t}
fn reflected(p:Vec3,sign:f64)->Vec3{Vec3::new(p.x*sign,p.y,p.z)}
/// Skeleton guide points in metric coordinates, not skin vertices or a rig.
pub fn topographic_body_landmarks(o:TopographicBodyOptions)->Result<BTreeMap<String,Vec3>,String>{
    o.check()?;let s=skeleton(o);let mut out=BTreeMap::new();
    for (name,p) in [("pelvis",Vec3::new(0.,0.915,-0.013)),
        ("lumbar",Vec3::new(0.,1.09,-0.026)),
        ("thorax",Vec3::new(0.,1.33,-0.038)),
        ("neck",Vec3::new(0.,1.545,-0.025)),
        ("head_top",Vec3::new(0.,1.8,-0.01))]{
        out.insert(name.into(),p*(o.height/1.8));
    }
    for(sign,suffix)in [(1.,"R"),(-1.,"L")]{
        for(name,p)in [("shoulder",s.shoulder),("elbow",s.elbow),("wrist",s.wrist),
            ("hip",s.hip),("knee",s.knee),("ankle",s.ankle)]{
            out.insert(format!("{name}_{suffix}"),reflected(p,sign)*(o.height/1.8));
        }
    }
    Ok(out)
}

// Height, lateral half-width, front/back extent, sagittal offset.
// More distinct iliac crest, lumbar lordosis, chest and trapezius.
// 12 stations, leaving the same 2x4 shoulder openings as V1.
const TORSO:[[f64;5];12]=[
    [0.86,0.146,0.077,0.093,-0.011],
    [0.925,0.165,0.094,0.119,-0.021],
    [0.99,0.157,0.081,0.103,-0.012],
    [1.055,0.130,0.080,0.076,0.000],
    [1.13,0.137,0.087,0.081,0.006],
    [1.205,0.161,0.098,0.100,-0.002],
    [1.265,0.178,0.119,0.108,-0.012],
    [1.325,0.194,0.120,0.113,-0.018],
    [1.400,0.206,0.104,0.103,-0.021],
    [1.465,0.190,0.067,0.077,-0.024],
    [1.508,0.082,0.048,0.056,-0.026],
    [1.55,0.047,0.044,0.047,-0.024],
];
// Explicit asymmetric front/back cross-section rather than an ellipsoid.
// Indices 0/8 are the sternum/spine lines; index 4 is the flank.
const PROFILE:[[f64;2];9]=[
    [0.,0.92],[0.32,1.],[0.67,0.87],[0.91,0.52],[1.,0.],
    [0.91,-0.54],[0.65,-0.88],[0.32,-1.],[0.,-0.92],
];
fn torso(c:&mut Cage,o:TopographicBodyOptions)->Vec<Vec<u32>>{
    let d=o.definition;
    TORSO.iter().enumerate().map(|(r,&[y,w,front,back,z])|{
        (0..16).map(|j|{
            let k=j.min(16-j);let sign=if j<=8{1.}else{-1.};
            let [x,q]=PROFILE[k];
            let w=w*if (5..=9).contains(&r){o.build}else{1.};
            // Explicit landmark-aligned offsets. Broad changes rather
            // than etched muscle striations: pec, serratus, scapula,
            // erector spinae, iliac crest and gluteal planes.
            let (dy,dz)=match (r,k){
                (1,6|7)=>(-0.012,-0.016),
                (2,4)=>(0.014,0.),
                (3,7)=>(0.,-0.007),
                (4,1)=>(0.,0.010),
                (5,2|3)=>(-0.014,0.009),
                (6,1|2)=>(-0.020,0.016),
                (7,1|2)=>(0.006,0.020),
                (7,6|7)=>(0.012,-0.014),
                (8,2)=>(0.015,0.008),
                (8,5|6)=>(0.018,-0.012),
                (9,1|2)=>(-0.015,0.006),
                (9,4)=>(-0.012,0.),
                _=>(0.,0.),
            };
            let depth=if q>=0.{front}else{back};
            c.vertex(Vec3::new(sign*x*w,y+dy*d,z+q*depth+dz*d*o.build))
        }).collect()
    }).collect()
}

// A station refers to the skeletal centerline. Separate radii toward
// lateral, medial, anterior and posterior surfaces model a coarse
// muscle cross section without simply inflating a circular capsule.
#[derive(Clone,Copy)]
struct Station{p:Vec3,lateral:f64,medial:f64,front:f64,back:f64}
fn station(p:Vec3,lateral:f64,medial:f64,front:f64,back:f64)->Station{
    Station{p,lateral,medial,front,back}
}
fn limb_ring(c:&mut Cage,st:Station,tangent:Vec3,sign:f64,mass:f64,definition:f64)->Vec<u32>{
    // Sagittal anterior axis projected orthogonally to the bone axis.
    // The lateral frame points toward +X on the positive-X reference.
    let t=tangent.normalize();
    let u=Vec3::new(-t.y,t.x,0.).normalize();
    let z=Vec3::Z-t*t.dot(Vec3::Z);
    let v=z.normalize();
    (0..12).map(|j|{
        let a=TAU*j as f64/12.;
        let (x,y)=(a.cos(),a.sin());
        let rx=if x>=0.{st.lateral}else{st.medial};
        let rz=if y>=0.{st.front}else{st.back};
        let mx=(st.lateral+st.medial)*0.5;
        let mz=(st.front+st.back)*0.5;
        let rx=mx+(rx-mx)*definition;
        let rz=mz+(rz-mz)*definition;
        c.vertex(reflected(st.p+(u*(x*rx)+v*(y*rz))*mass,sign))
    }).collect()
}
fn append_limb(c:&mut Cage,root:&[u32],stations:&[Station],sign:f64,o:TopographicBodyOptions,joints:&[usize])->Vec<u32>{
    let mut last=root.to_vec();
    for(i,&st)in stations.iter().enumerate(){
        let prev=stations[i.saturating_sub(1)].p;
        let next=stations[(i+1).min(stations.len()-1)].p;
        let tangent=next-prev;
        let mass=if joints.contains(&i){1.}else{o.build};
        let ring=limb_ring(c,st,tangent,sign,mass,o.definition);
        c.bridge(&last,&ring);last=ring;
    }
    last
}
fn arm(c:&mut Cage,root:&[u32],s:Skeleton,sign:f64,o:TopographicBodyOptions){
    let a=s.shoulder;let b=s.elbow;let w=s.wrist;
    let st=[
        station(lerp(a,b,0.13),0.079,0.046,0.066,0.065),
        station(lerp(a,b,0.31),0.063,0.054,0.071,0.064),
        station(lerp(a,b,0.59),0.049,0.050,0.061,0.054),
        station(lerp(a,b,0.83),0.039,0.039,0.043,0.047),
        station(b,0.036,0.036,0.032,0.043),
        station(lerp(b,w,0.25),0.047,0.043,0.049,0.041),
        station(lerp(b,w,0.58),0.036,0.035,0.039,0.033),
        station(w,0.027,0.025,0.023,0.023),
        station(w+Vec3::new(0.022,-0.043,0.005),0.042,0.030,0.021,0.018),
        station(w+Vec3::new(0.043,-0.092,0.010),0.034,0.026,0.017,0.015),
    ];
    let last=append_limb(c,root,&st,sign,o,&[4,7,8,9]);
    // Broad palm and blunt finger mass, not individual fingers yet.
    c.cap(&last,reflected(w+Vec3::new(0.058,-0.122,0.011),sign));
}
fn leg(c:&mut Cage,root:&[u32],s:Skeleton,sign:f64,o:TopographicBodyOptions){
    let h=s.hip;let k=s.knee;let a=s.ankle;
    let st=[
        station(lerp(h,k,0.24),0.086,0.068,0.098,0.100),
        station(lerp(h,k,0.40),0.079,0.072,0.103,0.089),
        station(lerp(h,k,0.66),0.063,0.057,0.081,0.062),
        station(lerp(h,k,0.88),0.046,0.046,0.061,0.052),
        station(k,0.045,0.043,0.061,0.042),
        station(lerp(k,a,0.23)+Vec3::new(0.,0.,-0.019),0.059,0.058,0.046,0.075),
        station(lerp(k,a,0.48)+Vec3::new(0.,0.,-0.014),0.049,0.050,0.036,0.061),
        station(lerp(k,a,0.76),0.033,0.034,0.029,0.042),
        station(a,0.030,0.031,0.032,0.034),
    ];
    let mut last=append_limb(c,root,&st,sign,o,&[4,8]);
    // The foot is a broad wedge with distinct heel, instep and toe.
    // Use explicit horizontal stations with asymmetrical fore/rear
    // extents instead of scaling an ankle ellipse.
    for (y,front,back,w) in [(0.076,0.103,0.052,0.046),(0.016,0.156,0.054,0.048)]{
        let ring:Vec<_>=(0..12).map(|j|{
            let t=TAU*j as f64/12.;let z=t.sin();
            c.vertex(reflected(Vec3::new(a.x+w*t.cos(),y,a.z+z*if z>=0.{front}else{back}),sign))
        }).collect();
        c.bridge(&last,&ring);last=ring;
    }
    c.cap(&last,reflected(Vec3::new(a.x,0.,a.z+0.050),sign));
}

/// Single closed, budgeted primary-form body. No separate overlapping
/// muscle meshes, voxel grid, simplification or imported base. Skeleton
/// guides and asymmetric surface radii are anatomical approximations.
pub fn topographic_human_body_v2(o:TopographicBodyOptions)->Result<Mesh,String>{
    o.check()?;let s=skeleton(o);
    let mut c=Cage::default();let rings=torso(&mut c,o);
    for r in 0..rings.len()-1{for j in 0..16{
        if (7..9).contains(&r)&&((2..6).contains(&j)||(10..14).contains(&j)){continue;}
        c.quad(rings[r][j],rings[r][(j+1)%16],rings[r+1][(j+1)%16],rings[r+1][j]);
    }}
    let shoulder_rings=&rings[2..];
    arm(&mut c,&shoulder_loop(shoulder_rings,2),s,1.,o);
    arm(&mut c,&shoulder_loop(shoulder_rings,10),s,-1.,o);
    let a=c.v[rings[0][0] as usize];let b=c.v[rings[0][8] as usize];
    let seam:Vec<_>=(1..4).map(|j|{let t=j as f64/4.;
        c.vertex(lerp(a,b,t)-Vec3::Y*(0.040*4.*t*(1.-t)))}).collect();
    let mut right=rings[0][0..=8].to_vec();right.extend(seam.iter().rev().copied());
    let mut left=rings[0][8..16].to_vec();left.push(rings[0][0]);left.extend(seam.iter().copied());
    leg(&mut c,&right,s,1.,o);leg(&mut c,&left,s,-1.,o);
    open_head_at(&mut c,rings.last().unwrap(),0.171,0.235,0.185,Vec3::new(0.,1.565,-0.009))?;
    let m=c.finish(o.height,o.color,o.smooth)?;
    if m.f.len()>2000{return Err("topographic body V2: exceeds 2000 triangles".into());}
    Ok(m)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn v2_neutral_and_extreme_profiles_are_closed_budgeted(){
        for (build,definition) in [(1.,0.7),(0.85,0.),(1.15,1.)]{
            let o=TopographicBodyOptions{build,definition,..Default::default()};
            let m=topographic_human_body_v2(o).unwrap();
            assert_eq!(m.f.len(),1936);
            assert_eq!(m.v.len(),970);
            assert!(m.boundary_loops().unwrap().is_empty());
            assert!(m.volume()>0.);
            let(a,b)=m.bounds();assert!(a.y.abs()<1e-9&&(b.y-o.height).abs()<1e-9);
        }
    }
    #[test]
    fn guides_are_mirrored_and_scale_with_stature(){
        let o=TopographicBodyOptions::default();
        let a=topographic_body_landmarks(o).unwrap();
        let b=topographic_body_landmarks(TopographicBodyOptions{height:2.16,..o}).unwrap();
        assert_eq!(a.len(),17);
        assert!((a["shoulder_R"].x+a["shoulder_L"].x).abs()<1e-10);
        assert!((b["knee_R"]-a["knee_R"]*1.2).length()<1e-10);
        assert!(topographic_human_body_v2(TopographicBodyOptions{definition:2.,..o}).is_err());
    }
    #[test]
    fn shading_does_not_change_shape(){
        let o=TopographicBodyOptions::default();
        let a=topographic_human_body_v2(o).unwrap();
        let b=topographic_human_body_v2(TopographicBodyOptions{smooth:true,..o}).unwrap();
        assert_eq!(a.v,b.v);assert_eq!(a.f,b.f);
    }
}
