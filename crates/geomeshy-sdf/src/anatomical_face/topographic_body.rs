//! Original direct topographic humanoid study. All stations are authored
//! anatomical control coordinates (meters at 1.8 m stature), not scan data.
//! Connected indexed surface; no voxel extraction or imported base mesh.
use super::topographic_face_study;
use geomeshy_core::{Rgb,Vec3};
use geomeshy_mesh::{Mesh,weld::validate_vertex_links};
use std::{collections::{BTreeMap,VecDeque},f64::consts::TAU};

mod v2;
mod v3;
pub use v3::{body_continuity_mask,topographic_body_continuity,topographic_human_body_v3};
pub use v2::{TopographicBodyOptions,topographic_human_body_v2,topographic_body_landmarks};

type Tri=[u32;3];
#[derive(Default)]
struct Cage{v:Vec<Vec3>,f:Vec<Tri>}
impl Cage{
    fn vertex(&mut self,p:Vec3)->u32{let i=self.v.len() as u32;self.v.push(p);i}
    fn quad(&mut self,a:u32,b:u32,c:u32,d:u32){
        // Prefer the shorter diagonal. No face is deleted or collapsed.
        if (self.v[a as usize]-self.v[c as usize]).length().powi(2)
            <=(self.v[b as usize]-self.v[d as usize]).length().powi(2){
            self.f.extend([[a,b,c],[a,c,d]]);
        }else{self.f.extend([[a,b,d],[b,c,d]]);}
    }
    fn cap(&mut self,ring:&[u32],p:Vec3){
        let c=self.vertex(p);
        for i in 0..ring.len(){self.f.push([ring[i],ring[(i+1)%ring.len()],c]);}
    }
    // Equal or unequal loop stitching. Evaluate circular phase and both
    // directions before the monotone zipper. No nearest-point welding.
    fn bridge(&mut self,a:&[u32],b:&[u32]){
        let(n,m)=(a.len(),b.len());
        let mut best=b.to_vec();let mut score=f64::INFINITY;
        for reverse in [false,true]{for shift in 0..m{
            let candidate:Vec<_>=(0..m).map(|j|b[(shift+if reverse{m-j}else{j})%m]).collect();
            let cost=(0..n*m).map(|k|{
                let p=self.v[a[k/m] as usize];let q=self.v[candidate[k/n] as usize];
                (p-q).length().powi(2)
            }).sum::<f64>();
            if cost<score{score=cost;best=candidate;}
        }}
        let(mut i,mut j)=(0,0);
        while i<n||j<m{
            let x=a[i%n];let y=best[j%m];
            let left=(i+1)*m;let right=(j+1)*n;
            if i<n&&j<m&&left==right{
                self.quad(x,a[(i+1)%n],best[(j+1)%m],y);i+=1;j+=1;
            }else if i<n&&(j==m||left<right){
                self.f.push([x,a[(i+1)%n],y]);i+=1;
            }else{
                self.f.push([x,best[(j+1)%m],y]);j+=1;
            }
        }
    }
    fn ring(&mut self,c:Vec3,u:Vec3,w:Vec3,n:usize)->Vec<u32>{
        (0..n).map(|j|{let t=TAU*j as f64/n as f64;
            self.vertex(c+u*t.cos()+w*t.sin())}).collect()
    }
    fn finish(mut self,height:f64,color:Rgb,smooth:bool)->Result<Mesh,String>{
        // Discard unused interior nodes of the shoulder patches.
        let mut remap=vec![u32::MAX;self.v.len()];let mut v=Vec::new();
        for f in &mut self.f{for x in f{
            if remap[*x as usize]==u32::MAX{
                remap[*x as usize]=v.len() as u32;v.push(self.v[*x as usize]*(height/1.8));
            }
            *x=remap[*x as usize];
        }}
        // Propagate winding across all shared edges. Require exactly two
        // incident faces at every edge and one connected face component.
        let mut edges=BTreeMap::<(u32,u32),Vec<(usize,bool)>>::new();
        for(i,&[a,b,c])in self.f.iter().enumerate(){for(x,y)in[(a,b),(b,c),(c,a)]{
            edges.entry((x.min(y),x.max(y))).or_default().push((i,x<y));
        }}
        let mut adj=vec![Vec::<(usize,bool)>::new();self.f.len()];
        for uses in edges.values(){
            if uses.len()!=2{return Err("topographic body: nonclosed edge".into());}
            let(a,sa)=uses[0];let(b,sb)=uses[1];
            adj[a].push((b,sa==sb));adj[b].push((a,sa==sb));
        }
        let mut flip=vec![None;self.f.len()];flip[0]=Some(false);
        let mut queue=VecDeque::from([0usize]);
        while let Some(i)=queue.pop_front(){
            for &(j,toggle)in &adj[i]{
                let want=flip[i].unwrap()^toggle;
                match flip[j]{
                    Some(x) if x!=want=>return Err("topographic body: nonorientable surface".into()),
                    None=>{flip[j]=Some(want);queue.push_back(j);},
                    _=>{}
                }
            }
        }
        if flip.iter().any(Option::is_none){return Err("topographic body: disconnected surface".into());}
        for(i,f)in self.f.iter_mut().enumerate(){if flip[i]==Some(true){f.swap(1,2);}}
        let m=Mesh::new(v,self.f,color).outward().named("topographic_human_body");
        validate_vertex_links(&m)?;
        if m.volume()<=0.||!m.boundary_loops()?.is_empty()
            ||m.v.len() as isize-edges.len() as isize+m.f.len() as isize!=2{
            return Err("topographic body: invalid closed genus-zero surface".into());
        }
        Ok(if smooth{m.shade_smooth()}else{m})
    }
}

// y, half-width, anterior depth, posterior depth, sagittal offset.
// Deliberate planar stations: pelvis, iliac crest, waist, abdomen,
// ribs, pectoral ridge, armpit, clavicle, trapezius and neck.
const TORSO:[[f64;5];10]=[
    [0.86,0.154,0.087,0.090,-0.008],
    [0.94,0.169,0.089,0.111,-0.014],
    [1.02,0.143,0.083,0.086,-0.004],
    [1.11,0.136,0.084,0.080,0.005],
    [1.20,0.157,0.099,0.089,0.002],
    [1.29,0.187,0.119,0.099,-0.003],
    [1.38,0.198,0.117,0.100,-0.010],
    [1.45,0.188,0.085,0.079,-0.017],
    [1.50,0.089,0.055,0.061,-0.019],
    [1.55,0.049,0.047,0.049,-0.018],
];
// Half-ring control profile, front to rear. More planar than a sphere.
// x and z multipliers explicitly define sternum, pec, flank and back.
const SECTION:[[f64;2];9]=[
    [0.,1.],[0.36,0.98],[0.70,0.80],[0.94,0.47],[1.,0.],
    [0.94,-0.45],[0.70,-0.78],[0.36,-0.95],[0.,-1.],
];
fn torso(c:&mut Cage,build:f64)->Vec<Vec<u32>>{
    TORSO.iter().enumerate().map(|(r,&[y,w,f,b,z])|{
        (0..16).map(|j|{
            let k=if j<=8{j}else{16-j};
            let [x,q]=SECTION[k];
            let sign=if j<=8{1.}else{-1.};
            let width=w*if (4..=7).contains(&r){build}else{1.};
            let pec=if (5..=6).contains(&r)&&q>0.&&k>0&&k<4{0.010*build}else{0.};
            let abdomen=if (2..=4).contains(&r)&&k==1{0.005}else{0.};
            c.vertex(Vec3::new(sign*x*width,y,z+q*if q>=0.{f}else{b}+pec+abdomen))
        }).collect()
    }).collect()
}
fn shoulder_loop(r:&[Vec<u32>],start:usize)->Vec<u32>{
    let mut b=Vec::new();
    for j in start..=start+4{b.push(r[5][j%16]);}
    b.push(r[6][(start+4)%16]);b.push(r[7][(start+4)%16]);
    for j in (start..start+4).rev(){b.push(r[7][j%16]);}
    b.push(r[6][start%16]);b
}
fn arm(c:&mut Cage,root:&[u32],sign:f64,build:f64){
    // Center x/y/z, cross-sectional lateral radius, depth radius.
    // Deltoid, biceps/triceps, elbow, forearm, wrist and mitten palm.
    const ARM:[[f64;5];9]=[
        [0.239,1.371,-0.009,0.074,0.079],
        [0.280,1.302,-0.002,0.060,0.068],
        [0.319,1.229,0.004,0.052,0.062],
        [0.365,1.135,0.010,0.038,0.044],
        [0.400,1.071,0.019,0.046,0.049],
        [0.446,0.979,0.027,0.035,0.037],
        [0.475,0.916,0.029,0.025,0.028],
        [0.503,0.866,0.032,0.036,0.022],
        [0.530,0.814,0.033,0.028,0.017],
    ];
    let mut last=root.to_vec();
    for(i,&[x,y,z,a,b])in ARM.iter().enumerate(){
        let x=x+(build-1.)*0.13;
        let mul=if i<6{build}else{1.};
        let ring=c.ring(Vec3::new(sign*x,y,z),Vec3::new(sign*0.89*a*mul,0.45*a*mul,0.),
            Vec3::Z*(b*mul),12);
        c.bridge(&last,&ring);last=ring;
    }
    c.cap(&last,Vec3::new(sign*(0.550+(build-1.)*0.13),0.781,0.034));
}
fn leg(c:&mut Cage,root:&[u32],sign:f64,build:f64){
    // Upper thigh, quadriceps, knee/patella, calf, ankle, foot and sole.
    // [x,y,z,half-width,front/back half-depth].
    const LEG:[[f64;5];9]=[
        [0.093,0.804,-0.012,0.077,0.095],
        [0.100,0.730,-0.006,0.079,0.094],
        [0.103,0.613,0.006,0.066,0.074],
        [0.106,0.492,0.023,0.047,0.057],
        [0.111,0.388,-0.009,0.053,0.074],
        [0.114,0.264,-0.015,0.044,0.056],
        [0.117,0.139,0.003,0.030,0.036],
        [0.119,0.075,0.046,0.044,0.096],
        [0.119,0.012,0.051,0.047,0.108],
    ];
    let mut last=root.to_vec();
    for(i,&[x,y,z,a,b])in LEG.iter().enumerate(){
        let mul=if i<6{1.+(build-1.)*0.5}else{1.};
        let ring=c.ring(Vec3::new(sign*x,y,z),Vec3::X*(sign*a*mul),Vec3::Z*(b*mul),12);
        c.bridge(&last,&ring);last=ring;
    }
    c.cap(&last,Vec3::new(sign*0.119,0.,0.051));
}
fn open_head(c:&mut Cage,neck:&[u32])->Result<(),String>{
    open_head_at(c,neck,0.180,0.25,0.195,Vec3::new(0.,1.55,-0.012))
}
fn open_head_at(c:&mut Cage,neck:&[u32],width:f64,height:f64,depth:f64,offset_position:Vec3)->Result<(),String>{
    let head=topographic_face_study(width,height,depth,[0.6;3],false)?;
    // The previous study's bottom pole is vertex zero. Remove its fan
    // and attach the resulting single boundary to the body neck.
    let mut neighbors=BTreeMap::<u32,Vec<u32>>::new();
    for f in head.f.iter().filter(|f|f.contains(&0)){
        let p:Vec<_>=f.iter().copied().filter(|&i|i!=0).collect();
        neighbors.entry(p[0]).or_default().push(p[1]);
        neighbors.entry(p[1]).or_default().push(p[0]);
    }
    if neighbors.is_empty()||neighbors.values().any(|a|a.len()!=2){
        return Err("topographic body: unexpected head pole topology".into());
    }
    let start=*neighbors.keys().next().unwrap();
    let(mut prev,mut now)=(u32::MAX,start);let mut ring=Vec::new();
    loop{
        ring.push(now);
        let next=*neighbors[&now].iter().find(|&&v|v!=prev).unwrap();
        prev=now;now=next;
        if now==start{break;}
        if ring.len()>=neighbors.len(){return Err("topographic body: invalid head loop".into());}
    }
    if ring.len()!=neighbors.len(){return Err("topographic body: multiple head loops".into());}
    let offset=c.v.len() as u32-1;
    for &p in &head.v[1..]{c.vertex(p+offset_position);}
    c.f.extend(head.f.iter().filter(|f|!f.contains(&0)).map(|f|f.map(|i|i+offset)));
    let ring:Vec<_>=ring.into_iter().map(|i|i+offset).collect();
    c.bridge(neck,&ring);Ok(())
}

/// Direct, single-component A-pose primary anatomy study. The build
/// control changes torso/limb mass, not topology. Hands are mitten
/// volumes; no articulated fingers, genital detail, ears, rig or UVs.
/// Height is meters. A hard 2000-triangle limit applies to this study.
pub fn topographic_human_body(height:f64,build:f64,color:Rgb,smooth:bool)->Result<Mesh,String>{
    if !height.is_finite()||!(1.2..=2.4).contains(&height)
        ||!build.is_finite()||!(0.85..=1.15).contains(&build)
        ||color.iter().any(|v|!v.is_finite()||!(0.0..=1.0).contains(v)){
        return Err("topographic body: height 1.2..2.4, build 0.85..1.15 and valid RGB required".into());
    }
    let mut c=Cage::default();let rings=torso(&mut c,build);
    for r in 0..rings.len()-1{for j in 0..16{
        // Two deltoid openings, each 2 rows by 4 columns.
        if (5..7).contains(&r)&&((2..6).contains(&j)||(10..14).contains(&j)){continue;}
        c.quad(rings[r][j],rings[r][(j+1)%16],rings[r+1][(j+1)%16],rings[r+1][j]);
    }}
    arm(&mut c,&shoulder_loop(&rings,2),1.,build);
    arm(&mut c,&shoulder_loop(&rings,10),-1.,build);
    // The pelvis' bottom ring is divided along a shared sagittal
    // crotch curve. The two thigh openings share that edge chain.
    let a=c.v[rings[0][0] as usize];let b=c.v[rings[0][8] as usize];
    let seam:Vec<_>=(1..4).map(|j|{let t=j as f64/4.;
        let p=a*(1.-t)+b*t-Vec3::Y*(0.045*(4.*t*(1.-t)));c.vertex(p)}).collect();
    let mut right=rings[0][0..=8].to_vec();right.extend(seam.iter().rev().copied());
    let mut left=rings[0][8..16].to_vec();left.push(rings[0][0]);left.extend(seam.iter().copied());
    leg(&mut c,&right,1.,build);leg(&mut c,&left,-1.,build);
    open_head(&mut c,rings.last().unwrap())?;
    let m=c.finish(height,color,smooth)?;
    if m.f.len()>2000{return Err("topographic body: exceeds 2000 triangles".into());}
    Ok(m)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn connected_body_within_budget_and_stature(){
        let m=topographic_human_body(1.8,1.,[0.6;3],false).unwrap();
        assert!(m.f.len()<=2000&&m.f.len()>1000);
        assert!(m.boundary_loops().unwrap().is_empty());
        assert!(m.volume()>0.);
        let(a,b)=m.bounds();assert!(a.y.abs()<1e-9&&(b.y-1.8).abs()<1e-9);
        assert_eq!(m.v.len() as isize-m.f.len() as isize/2,2);
        let q=topographic_human_body(1.8,1.,[0.6;3],true).unwrap();
        assert_eq!(m.v,q.v);assert_eq!(m.f,q.f);
        assert!(topographic_human_body(1.8,2.,[0.6;3],false).is_err());
    }
}
