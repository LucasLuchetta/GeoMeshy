//! Experimental, explicitly authored topographic control net.
//! Inspired by anthropometric/variational and topographic face modeling:
//! DOI 10.1145/280814.280823 and DOI 10.1371/journal.pone.0304561.
//! This is an original low-resolution piecewise-linear prototype, not a
//! reproduction of either paper's model, data or optimization algorithm.
use super::one_component;
use geomeshy_core::{Rgb,Vec3};
use geomeshy_mesh::{Mesh,weld::validate_vertex_links};
use std::f64::consts::PI;
const MID:[[f64;3];23]=[
    [0.000, 0.000, 0.130],
    [0.000, 0.045, 0.216],
    [0.000, 0.100, 0.248],
    [0.000, 0.165, 0.221],
    [0.000, 0.203, 0.238],
    [0.000, 0.225, 0.258],
    [0.000, 0.244, 0.244],
    [0.000, 0.265, 0.261],
    [0.000, 0.299, 0.249],
    [0.000, 0.337, 0.244],
    [0.000, 0.368, 0.278],
    [0.000, 0.394, 0.342],
    [0.000, 0.422, 0.362],
    [0.000, 0.462, 0.329],
    [0.000, 0.510, 0.288],
    [0.000, 0.555, 0.266],
    [0.000, 0.595, 0.278],
    [0.000, 0.650, 0.282],
    [0.000, 0.735, 0.271],
    [0.000, 0.825, 0.229],
    [0.000, 0.900, 0.159],
    [0.000, 0.960, 0.069],
    [0.000, 1.000, -0.035]
];
// Positive X outer contour, including posterior midline depth.
const SIDE:[[f64;4];9]=[
    [0.140, 0.040, -0.010, -0.050],
    [0.220, 0.100, -0.050, -0.140],
    [0.290, 0.200, -0.087, -0.235],
    [0.340, 0.350, -0.119, -0.323],
    [0.355, 0.500, -0.130, -0.353],
    [0.350, 0.650, -0.133, -0.345],
    [0.310, 0.780, -0.122, -0.310],
    [0.250, 0.880, -0.102, -0.253],
    [0.170, 0.950, -0.077, -0.174]
];
// Anatomically located nodes: chin/jaw, lip contours, muzzle,
// nasal sidewalls, orbital margins, cheek ridge, forehead/temples.
// These coordinates are artistic hypotheses, not population statistics.
const FEATURES:[[f64;3];67]=[
    [0.075, 0.058, 0.229],
    [0.120, 0.112, 0.233],
    [0.190, 0.115, 0.167],
    [0.245, 0.183, 0.089],
    [0.206, 0.214, 0.130],
    [0.135, 0.157, 0.209],
    [0.075, 0.175, 0.217],
    [0.036, 0.224, 0.257],
    [0.074, 0.227, 0.242],
    [0.108, 0.234, 0.216],
    [0.138, 0.245, 0.192],
    [0.105, 0.252, 0.223],
    [0.072, 0.266, 0.248],
    [0.034, 0.273, 0.264],
    [0.035, 0.244, 0.245],
    [0.070, 0.244, 0.239],
    [0.105, 0.244, 0.219],
    [0.048, 0.315, 0.245],
    [0.095, 0.308, 0.221],
    [0.143, 0.298, 0.177],
    [0.185, 0.284, 0.141],
    [0.237, 0.310, 0.132],
    [0.285, 0.342, 0.076],
    [0.165, 0.354, 0.211],
    [0.097, 0.351, 0.245],
    [0.026, 0.340, 0.245],
    [0.035, 0.373, 0.286],
    [0.060, 0.382, 0.287],
    [0.084, 0.396, 0.271],
    [0.047, 0.412, 0.338],
    [0.078, 0.441, 0.268],
    [0.050, 0.474, 0.275],
    [0.043, 0.519, 0.261],
    [0.045, 0.565, 0.253],
    [0.077, 0.550, 0.225],
    [0.103, 0.575, 0.227],
    [0.151, 0.586, 0.225],
    [0.199, 0.577, 0.212],
    [0.235, 0.551, 0.194],
    [0.203, 0.529, 0.216],
    [0.151, 0.519, 0.235],
    [0.104, 0.529, 0.239],
    [0.152, 0.552, 0.244],
    [0.066, 0.601, 0.258],
    [0.114, 0.626, 0.272],
    [0.173, 0.630, 0.268],
    [0.232, 0.616, 0.239],
    [0.273, 0.575, 0.178],
    [0.256, 0.504, 0.211],
    [0.216, 0.481, 0.264],
    [0.163, 0.481, 0.248],
    [0.104, 0.485, 0.226],
    [0.096, 0.435, 0.231],
    [0.145, 0.421, 0.245],
    [0.218, 0.438, 0.266],
    [0.270, 0.444, 0.180],
    [0.298, 0.481, 0.090],
    [0.295, 0.550, 0.070],
    [0.083, 0.681, 0.276],
    [0.180, 0.685, 0.259],
    [0.255, 0.665, 0.185],
    [0.290, 0.727, 0.115],
    [0.080, 0.770, 0.255],
    [0.180, 0.787, 0.217],
    [0.100, 0.884, 0.165],
    [0.180, 0.867, 0.105],
    [0.085, 0.944, 0.086]
];
// Fixed connectivity computed by 2-D Delaunay triangulation of the
// original authored positive-X front nodes. The net is mirrored at X=0.
const FRONT:[[u32;3];164]=[
    [23,32,0],
    [23,33,32],
    [28,89,27],
    [32,1,0],
    [2,1,32],
    [25,35,24],
    [36,35,25],
    [35,34,24],
    [34,35,36],
    [34,23,24],
    [34,33,23],
    [37,36,42],
    [37,34,36],
    [34,37,33],
    [98,31,22],
    [98,96,31],
    [98,20,96],
    [31,97,30],
    [96,97,31],
    [92,79,28],
    [79,89,28],
    [89,79,70],
    [56,85,60],
    [89,88,27],
    [88,26,27],
    [88,87,26],
    [37,38,33],
    [2,38,3],
    [38,2,32],
    [33,38,32],
    [20,19,96],
    [21,98,22],
    [98,21,20],
    [95,97,96],
    [97,95,30],
    [95,29,30],
    [93,92,28],
    [29,93,28],
    [95,93,29],
    [59,56,60],
    [61,59,60],
    [59,61,58],
    [13,63,14],
    [61,13,12],
    [13,61,63],
    [85,84,60],
    [84,85,83],
    [17,16,75],
    [85,82,83],
    [26,54,25],
    [87,54,26],
    [17,90,18],
    [90,17,75],
    [11,10,58],
    [11,61,12],
    [61,11,58],
    [63,64,14],
    [64,63,83],
    [66,67,75],
    [61,62,63],
    [63,62,83],
    [62,84,83],
    [62,61,60],
    [84,62,60],
    [6,5,46],
    [44,45,46],
    [82,72,83],
    [88,80,87],
    [80,89,70],
    [80,88,89],
    [36,52,42],
    [86,54,87],
    [86,82,85],
    [44,43,50],
    [43,48,42],
    [40,41,48],
    [41,40,38],
    [41,38,37],
    [41,37,42],
    [48,41,42],
    [47,40,48],
    [43,47,48],
    [47,43,44],
    [47,44,46],
    [90,94,18],
    [94,19,18],
    [19,94,96],
    [94,95,96],
    [93,91,92],
    [91,93,95],
    [94,91,95],
    [91,94,90],
    [64,15,14],
    [73,64,83],
    [64,73,66],
    [72,73,83],
    [73,72,74],
    [67,73,74],
    [73,67,66],
    [76,90,75],
    [67,76,75],
    [76,91,90],
    [39,5,4],
    [5,39,46],
    [39,47,46],
    [47,39,40],
    [40,39,38],
    [39,4,3],
    [38,39,3],
    [7,45,8],
    [7,6,46],
    [45,7,46],
    [45,49,8],
    [49,44,50],
    [49,45,44],
    [49,50,56],
    [59,49,56],
    [71,72,82],
    [71,80,70],
    [69,71,70],
    [71,69,74],
    [72,71,74],
    [53,36,25],
    [53,52,36],
    [54,53,25],
    [86,53,54],
    [52,51,42],
    [51,43,42],
    [43,51,50],
    [50,51,56],
    [91,78,92],
    [78,79,92],
    [79,78,70],
    [78,69,70],
    [65,64,66],
    [65,15,64],
    [65,66,75],
    [15,65,16],
    [16,65,75],
    [68,67,74],
    [68,76,67],
    [69,68,74],
    [8,57,9],
    [49,57,8],
    [57,10,9],
    [10,57,58],
    [57,59,58],
    [57,49,59],
    [86,81,82],
    [81,71,82],
    [71,81,80],
    [80,81,87],
    [81,86,87],
    [55,85,56],
    [51,55,56],
    [55,86,85],
    [55,53,86],
    [53,55,52],
    [55,51,52],
    [77,78,91],
    [76,77,91],
    [68,77,76],
    [78,77,69],
    [77,68,69]
];

/// Direct 544-triangle primary topographic study, independent of SDF/QEM.
/// Reference dimensions are scaling controls, not measured bounds.
/// No separate eyes, ears, neck or open cavities yet. Flat shading is
/// intentional for inspecting planes; smooth shading is optional.
pub fn topographic_face_study(width:f64,height:f64,depth:f64,color:Rgb,smooth:bool)
    ->Result<Mesh,String>{
    if !height.is_finite()||!(0.10..=0.50).contains(&height)
        ||!width.is_finite()||!(0.60..=0.84).contains(&(width/height))
        ||!depth.is_finite()||!(0.62..=0.94).contains(&(depth/height))
        ||color.iter().any(|v|!v.is_finite()||!(0.0..=1.0).contains(v)){
        return Err("topographic face: invalid dimensions or color".into());
    }
    let mut v:Vec<Vec3>=MID.iter().map(|p|Vec3::new(p[0],p[1],p[2])).collect();
    v.extend(SIDE.iter().map(|p|Vec3::new(p[0],p[1],p[2])));
    v.extend(FEATURES.iter().map(|p|Vec3::new(p[0],p[1],p[2])));
    let positive=v.len();
    let mirror=|i:u32|if (i as usize)<MID.len(){i}
        else{(positive+i as usize-MID.len()) as u32};
    for i in MID.len()..positive{
        let p=v[i];v.push(Vec3::new(-p.x,p.y,p.z));
    }
    let mut faces=FRONT.to_vec();
    faces.extend(FRONT.iter().map(|&[a,b,c]|[mirror(a),mirror(c),mirror(b)]));
    const N:usize=12;
    let mut rings=Vec::<[u32;N+1]>::new();
    for (k,&[x,y,z,rear]) in SIDE.iter().enumerate(){
        let mut ids=[0;N+1];
        ids[0]=(MID.len()+k) as u32;
        for j in 1..N{
            let t=j as f64*PI/N as f64;
            ids[j]=v.len() as u32;
            v.push(Vec3::new(x*t.cos(),y,z+(rear-z)*t.sin()));
        }
        ids[N]=mirror(ids[0]);rings.push(ids);
    }
    for j in 0..N{faces.push([0,rings[0][j+1],rings[0][j]]);}
    for k in 0..rings.len()-1{
        for j in 0..N{
            let(a,b,c,d)=(rings[k][j],rings[k][j+1],rings[k+1][j+1],rings[k+1][j]);
            if j<N/2{faces.extend([[a,b,d],[b,c,d]]);}
            else{faces.extend([[a,b,c],[a,c,d]]);}
        }
    }
    let last=rings.len()-1;
    for j in 0..N{faces.push([rings[last][j],rings[last][j+1],(MID.len()-1) as u32]);}
    for p in &mut v{*p=Vec3::new(p.x*width/0.70,p.y*height,p.z*depth/0.70);}
    let m=Mesh::new(v,faces,color).named("topographic_face_study");
    validate_vertex_links(&m)?;
    if m.v.len()!=274||m.f.len()!=544||!one_component(&m)
        ||!m.boundary_loops()?.is_empty()||m.volume()<=0.{
        return Err("topographic face: invalid topology or winding".into());
    }
    Ok(if smooth{m.shade_smooth()}else{m})
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn closed_and_deterministic(){
        let m=topographic_face_study(0.202,0.28,0.224,[0.6;3],false).unwrap();
        assert_eq!(m.f.len(),544);assert_eq!(m.v.len(),274);
        assert!(m.boundary_loops().unwrap().is_empty());
        assert!(m.volume()>0.);
        let s=topographic_face_study(0.202,0.28,0.224,[0.6;3],true).unwrap();
        assert_eq!(s.f,m.f);assert_eq!(s.v,m.v);
        assert!(s.smooth.contains("topographic_face_study"));
        assert!(topographic_face_study(0.,0.28,0.224,[0.6;3],false).is_err());
    }
}
