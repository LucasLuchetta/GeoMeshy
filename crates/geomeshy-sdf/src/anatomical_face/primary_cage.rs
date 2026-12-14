//! Direct low-resolution primary facial cage. No voxel extraction,
//! decimation, borrowed base mesh, or eyelid/lip microgeometry.
//! Horizontal anatomical bands and mirrored angular columns are authored
//! in normalized head coordinates, then scaled in meters.
use super::{AnatomicalFaceOptions,gauss,smoothstep,one_component};
use geomeshy_core::Vec3;
use geomeshy_mesh::{Mesh,weld::validate_vertex_links};
use std::f64::consts::{FRAC_PI_2,TAU};

/// Height, half-width, anterior and posterior extent. Rows deliberately
/// pass through chin, mouth, alar base, tip, bridge, orbit and brow.
/// The posterior cranium receives fewer angular samples than the face.
const BANDS:[[f64;4];24]=[
    [0.025,0.110,0.175,0.035],
    [0.060,0.177,0.220,-0.045],
    [0.105,0.219,0.239,-0.120],
    [0.150,0.251,0.233,-0.186],
    [0.195,0.278,0.222,-0.231],
    [0.235,0.292,0.225,-0.260],
    [0.265,0.300,0.231,-0.281],
    [0.305,0.311,0.226,-0.301],
    [0.350,0.324,0.219,-0.319],
    [0.385,0.335,0.218,-0.332],
    [0.420,0.346,0.223,-0.343],
    [0.460,0.350,0.232,-0.350],
    [0.500,0.348,0.238,-0.350],
    [0.540,0.340,0.235,-0.350],
    [0.575,0.335,0.236,-0.349],
    [0.610,0.334,0.250,-0.347],
    [0.650,0.337,0.263,-0.342],
    [0.695,0.337,0.263,-0.335],
    [0.745,0.328,0.251,-0.321],
    [0.795,0.306,0.229,-0.301],
    [0.845,0.278,0.202,-0.275],
    [0.895,0.238,0.165,-0.239],
    [0.940,0.186,0.119,-0.190],
    [0.975,0.115,0.054,-0.128],
];

/// Forty columns, 24 around the anterior half and 16 around the back.
/// Smaller intervals near the bridge, wings of the nose, inner orbital
/// rim and mouth. X reflection maps column j to (40-j)%40.
fn angle(j:usize)->f64{
    const FRONT:[f64;13]=[0.,0.09,0.18,0.27,0.35,0.43,0.51,0.60,0.69,0.78,0.86,0.94,1.];
    let j=j%40;
    if j>20{return TAU-angle(40-j);}
    if j<=12{return FRONT[j].asin();}
    FRAC_PI_2+(j-12) as f64/8.*FRAC_PI_2
}

/// Smooth broad volumes, not fine facial cuts. In particular the eyes
/// are shallow orbital planes, the nose has a broad wedge and the mouth
/// is one muzzle plane with a subtle closed seam. No separate geometry.
fn point(o:AnatomicalFaceOptions,row:usize,col:usize)->Vec3{
    let [y,w,front,rear]=BANDS[row];
    let theta=angle(col);
    let jaw=gauss(0.,y,0.,0.18,1.,0.12);
    let w=w*(1.+0.30*(o.jaw-1.)*jaw);
    let x=w*theta.sin();
    let ax=x.abs();
    let mid=(front+rear)*0.5;
    let r=(front-rear)*0.5;
    let front_half=theta.cos()>=0.;
    let exponent=2.4+0.65*jaw;
    let cross=(1.-theta.sin().abs().powf(exponent)).max(0.).powf(1./exponent);
    let mut z=if front_half{mid+r*cross}else{mid+r*theta.cos()};
    let gate=if front_half{smoothstep(theta.cos()/0.65)}else{0.};
    let g=|cx,cy,sx,sy|gauss(ax,y,cx,cy,sx,sy);
    let eye=0.075*(1.+o.eye_gap_ratio);
    // Primary orbital floor and brow transition. Broad, moderate depth,
    // avoiding the narrow grooves that alias at this resolution.
    let orbit=-0.034*g(eye,0.545,0.077,0.048)
        +0.017*o.brow*g(eye,0.615,0.090,0.043);
    let cheek=0.027*o.cheek*g(0.224,0.455,0.077,0.073)
        -0.010*g(0.225,0.315,0.078,0.064);
    // Nose: a bridge and a supported wedge taper smoothly to the
    // alar floor; no nostril depressions or tiny bulbous tip.
    let nose=o.nose*(0.042*g(0.,0.515,0.043,0.091)
        +0.066*g(0.,0.412,0.049,0.048)
        +0.019*g(0.046,0.390,0.029,0.029));
    let muzzle=0.015*g(0.,0.270,0.112,0.057)
        +0.008*o.lip*g(0.,0.257,0.106,0.024)
        -0.005*g(0.,0.235,0.105,0.016)
        +0.007*o.lip*g(0.,0.213,0.100,0.024)
        -0.009*g(0.,0.176,0.092,0.029);
    let chin=0.011*g(0.,0.104,0.108,0.052);
    z+=gate*(orbit+cheek+nose+muzzle+chin);
    // Integrated primary ear masses, no pinna folds or cavities. Keep
    // the side widening symmetric and independent of facial relief.
    let ear=if o.ears{0.044*theta.sin().abs().powi(4)*gauss(theta.cos(),y,0.,0.49,0.22,0.075)}else{0.};
    let scale=o.scale();
    Vec3::new((x+theta.sin()*ear)*scale.x,y*scale.y,z*scale.z)
}

/// Construct exactly 1920 triangles and 962 vertices directly. The
/// explicit budget is hard. V3/V5 field resolution is not used here.
/// The cage has a closed spherical topology; not an animation edge-loop
/// layout, and no claim of exact anatomical proportions.
pub fn primary_face_cage(o:AnatomicalFaceOptions)->Result<Mesh,String>{
    o.check()?;
    const N:usize=40;
    const FACES:usize=2*N*BANDS.len();
    if o.max_triangles<FACES{
        return Err(format!("primary face cage: requires {FACES} triangles within explicit budget"));
    }
    let s=o.scale();
    let mut v=Vec::with_capacity(N*BANDS.len()+2);
    v.push(Vec3::new(0.,0.,0.106*s.z));
    for r in 0..BANDS.len(){for j in 0..N{v.push(point(o,r,j));}}
    let top=v.len() as u32;
    v.push(Vec3::new(0.,o.height,-0.037*s.z));
    let idx=|r:usize,j:usize|1+(r*N+j%N) as u32;
    let mut faces=Vec::with_capacity(FACES);
    for j in 0..N{faces.push([0,idx(0,j+1),idx(0,j)]);}
    for r in 0..BANDS.len()-1{
        for j in 0..N{
            let (a,b,c,d)=(idx(r,j),idx(r,j+1),idx(r+1,j+1),idx(r+1,j));
            // Mirror diagonals across the sagittal plane instead of
            // choosing different collapse patterns on the two sides.
            if j<N/2{faces.extend([[a,b,d],[b,c,d]]);}
            else{faces.extend([[a,b,c],[a,c,d]]);}
        }
    }
    for j in 0..N{faces.push([idx(BANDS.len()-1,j),idx(BANDS.len()-1,j+1),top]);}
    let m=Mesh::new(v,faces,o.color).named("primary_face_cage").shade_smooth();
    validate_vertex_links(&m)?;
    if m.f.len()!=FACES||!one_component(&m)||!m.boundary_loops()?.is_empty()||m.volume()<=0.{
        return Err("primary face cage: invalid closed topology".into());
    }
    Ok(m)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn cage_exact_budget_closed_and_mirrored(){
        let o=AnatomicalFaceOptions{max_triangles:2000,..Default::default()};
        let m=primary_face_cage(o).unwrap();
        assert_eq!(m.f.len(),1920);assert_eq!(m.v.len(),962);
        assert!(m.boundary_loops().unwrap().is_empty());
        assert_eq!(m.v.len() as isize-(m.f.len()*3/2) as isize+m.f.len() as isize,2);
        for r in 0..24{for j in 0..40{
            let a=m.v[1+r*40+j];let b=m.v[1+r*40+(40-j)%40];
            assert!((a.x+b.x).abs()<1e-10);
            assert!((a.y-b.y).abs()<1e-10);
            assert!((a.z-b.z).abs()<1e-10);
        }}
        assert_eq!(m.f,primary_face_cage(o).unwrap().f);
        assert!(primary_face_cage(AnatomicalFaceOptions{max_triangles:1900,..o}).is_err());
    }
    #[test]
    fn style_changes_positions_not_connectivity(){
        let o=AnatomicalFaceOptions::default();
        let a=primary_face_cage(o).unwrap();
        let b=primary_face_cage(AnatomicalFaceOptions{jaw:1.3,nose:0.75,ears:false,..o}).unwrap();
        assert_eq!(a.f,b.f);assert_ne!(a.v,b.v);
        assert!(b.volume()>0.);
    }
}
