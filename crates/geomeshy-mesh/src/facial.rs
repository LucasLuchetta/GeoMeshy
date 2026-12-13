//! Parametric stylized craniofacial surfaces. Y up, +Z forward.
//! No imported geometry. The head uses shared indexed rings, explicit
//! feature-loop transitions and recessed eye/mouth cavities.
use std::collections::BTreeMap;
use std::f64::consts::{PI,TAU};
use crate::{Mesh,Vec3,Rgb,Group,prims,weld::validate_vertex_links};
#[derive(Clone,Copy,Debug)]
pub struct FaceOptions{
    pub width:f64,pub height:f64,pub depth:f64,
    /// Relative shape controls (0..1.5).
    pub jaw:f64,pub cheek:f64,pub brow:f64,pub nose:f64,
    pub eye_open:f64,pub mouth_open:f64,
    /// Segments multiple of 32, rows multiple of 16.
    pub segments:usize,pub rows:usize,
    pub skin:Rgb,pub lips:Rgb,pub cavity:Rgb,pub sclera:Rgb,pub iris:Rgb,
    pub ears:bool,pub eyes:bool,
}
impl Default for FaceOptions{
    fn default()->Self{Self{width:0.22,height:0.28,depth:0.21,jaw:0.85,cheek:0.65,brow:0.65,nose:0.8,
        eye_open:0.65,mouth_open:0.18,segments:64,rows:32,
        skin:[0.73,0.48,0.34],lips:[0.56,0.29,0.23],cavity:[0.12,0.065,0.05],
        sclera:[0.88,0.85,0.78],iris:[0.22,0.15,0.09],ears:true,eyes:true}}
}
impl FaceOptions{
    fn check(self)->Result<(),String>{
        if [self.width,self.height,self.depth].iter().any(|&x|!x.is_finite()||!(0.01..=10.).contains(&x))
            ||[self.jaw,self.cheek,self.brow,self.nose].iter().any(|&x|!x.is_finite()||!(0.0..=1.5).contains(&x))
            ||[self.eye_open,self.mouth_open].iter().any(|&x|!x.is_finite()||!(0.05..=1.0).contains(&x))
            ||!(32..=128).contains(&self.segments)||self.segments%32!=0
            ||!(16..=64).contains(&self.rows)||self.rows%16!=0
            ||[self.skin,self.lips,self.cavity,self.sclera,self.iris].iter().flatten().any(|x|!x.is_finite()||!(0.0..=1.0).contains(x)){
            return Err("face: dimensions 0.01..10 m, shape controls 0..1.5, opening 0.05..1, segments 32..128 multiple of 32, rows 16..64 multiple of 16, valid RGB required".into());
        }
        Ok(())
    }
}
fn gauss(x:f64,y:f64,cx:f64,cy:f64,sx:f64,sy:f64)->f64{
    (-0.5*((x-cx)/sx).powi(2)-0.5*((y-cy)/sy).powi(2)).exp()
}
fn smooth(t:f64)->f64{let t=t.clamp(0.,1.);t*t*(3.-2.*t)}
/// Continuous head envelope. Width/depth are reference diameters, not
/// strict output bounds. Anatomical volumes are coupled analytically.
pub fn cranial_point(o:FaceOptions,theta:f64,y:f64)->Vec3{
    let y=y.clamp(0.,1.);
    if y==0.||y==1.{return Vec3::new(0.,y*o.height,0.);}
    let ring=(4.*y*(1.-y)).sqrt();
    let front=theta.cos();
    let lower=gauss(0.,y,0.,0.24,1.,0.17);
    let width=ring*(0.86+0.19*o.jaw*lower+0.09*o.cheek*gauss(0.,y,0.,0.49,1.,0.15));
    let x=theta.sin()*width;
    // Slightly squared front cross section; back remains rounded.
    let z=if front>=0.{front.powf(0.73)}else{front};
    let gate=smooth(front/0.65)*smooth(y/0.12)*smooth((1.-y)/0.12);
    let ax=x.abs();
    let cheeks=0.085*o.cheek*gauss(ax,y,0.53,0.46,0.20,0.09);
    let brow=0.070*o.brow*gauss(ax,y,0.42,0.69,0.22,0.055);
    let orbit=-0.105*gauss(ax,y,0.43,0.60,0.18,0.065);
    let bridge=0.17*o.nose*gauss(x,y,0.,0.55,0.115,0.14);
    let tip=0.26*o.nose*gauss(x,y,0.,0.43,0.14,0.055);
    let ala=0.105*o.nose*gauss(ax,y,0.15,0.415,0.09,0.047);
    let nostril=-0.065*o.nose*gauss(ax,y,0.12,0.385,0.055,0.019);
    let muzzle=0.065*gauss(x,y,0.,0.32,0.30,0.07);
    let chin=0.075*gauss(x,y,0.,0.16,0.26,0.07);
    Vec3::new(x*o.width*0.5,y*o.height,
        (z*ring+gate*(cheeks+brow+orbit+bridge+tip+ala+nostril+muzzle+chin))*o.depth*0.5)
}
#[derive(Clone,Copy,Debug)]
struct Rect{a:usize,b:usize,c:usize,d:usize}
impl Rect{
    fn contains(self,i:usize,j:usize)->bool{i>=self.a&&i<self.b&&j>=self.c&&j<self.d}
    /// CCW in parameter space, as viewed from outside.
    fn boundary(self)->Vec<(usize,usize)>{
        let mut r=Vec::new();
        for i in self.a..self.b{r.push((i,self.c));}
        for j in self.c..self.d{r.push((self.b,j));}
        for i in (self.a+1..=self.b).rev(){r.push((i,self.d));}
        for j in (self.c+1..=self.d).rev(){r.push((self.a,j));}
        r
    }
    fn angle(self,i:usize,j:usize)->f64{
        let x=2.*(i-self.a) as f64/(self.b-self.a) as f64-1.;
        let y=2.*(j-self.c) as f64/(self.d-self.c) as f64-1.;
        y.atan2(x)
    }
}
fn regions(o:FaceOptions)->[Rect;3]{
    let n=o.segments;let j=o.rows;
    [Rect{a:n/2-n/8,b:n/2-n/32,c:j*8/16,d:j*11/16},
     Rect{a:n/2+n/32,b:n/2+n/8,c:j*8/16,d:j*11/16},
     Rect{a:n/2-n/8,b:n/2+n/8,c:j*3/16,d:j*6/16}]
}
fn theta(o:FaceOptions,i:f64)->f64{TAU*i/o.segments as f64-PI}
fn center(o:FaceOptions,r:Rect)->Vec3{
    cranial_point(o,theta(o,(r.a+r.b) as f64*0.5),(r.c+r.d) as f64*0.5/o.rows as f64)
}
#[derive(Clone,Copy)]
struct Eye{center:Vec3,radius:f64,w:f64,h:f64}
fn eye(o:FaceOptions,r:Rect)->Eye{
    let p=center(o,r);
    let rad=(o.width*0.092).min(o.height*0.09).min(o.depth*0.19);
    Eye{center:p-Vec3::Z*(rad*0.62),radius:rad,w:rad*0.84,h:rad*(0.24+0.43*o.eye_open)}
}
fn eye_rim(e:Eye,a:f64)->Vec3{
    let x=e.w*a.cos();
    // Subtle asymmetric lid curve: upper opening a little fuller.
    let y=e.h*a.sin()*if a.sin()>0.{1.05}else{0.85};
    let z=(e.radius*e.radius-x*x-y*y).max(e.radius*e.radius*0.02).sqrt();
    e.center+Vec3::new(x,y,z+e.radius*0.015)
}
fn mouth_rim(o:FaceOptions,p:Vec3,a:f64,outer:bool)->Vec3{
    let w=o.width*if outer{0.195}else{0.162};
    let h=o.height*if outer{0.034+0.016*o.mouth_open}else{0.005+0.018*o.mouth_open};
    let x=w*a.cos();let s=a.sin();
    let cupid=if s>0.{1.-0.20*(-(x/(w*0.24)).powi(2)).exp()}else{1.};
    let y=h*s*cupid+o.height*0.009*(a.cos().abs().powi(3));
    let z=o.depth*(if outer{0.032}else{0.039})*(0.35+0.65*s.abs())-o.depth*0.05*a.cos().powi(2);
    p+Vec3::new(x,y,z)
}
struct Builder{v:Vec<Vec3>,f:Vec<[u32;3]>,c:Vec<Rgb>,groups:Vec<Group>}
impl Builder{
    fn new()->Self{Self{v:Vec::new(),f:Vec::new(),c:Vec::new(),groups:Vec::new()}}
    fn point(&mut self,p:Vec3)->u32{let i=self.v.len() as u32;self.v.push(p);i}
    fn tri(&mut self,t:[u32;3],c:Rgb){self.f.push(t);self.c.push(c);}
    fn ring(&mut self,p:impl IntoIterator<Item=Vec3>)->Vec<u32>{p.into_iter().map(|p|self.point(p)).collect()}
    // Outer/inner rings follow the same CCW order. Normals face forward.
    fn band(&mut self,a:&[u32],b:&[u32],c:Rgb){
        for i in 0..a.len(){let j=(i+1)%a.len();self.tri([a[i],a[j],b[j]],c);self.tri([a[i],b[j],b[i]],c);}
    }
    fn cap(&mut self,r:&[u32],p:Vec3,c:Rgb){
        let id=self.point(p);
        for i in 0..r.len(){self.tri([r[i],r[(i+1)%r.len()],id],c);}
    }
    fn group(&mut self,name:&str,start:usize){
        self.groups.push(Group{name:name.into(),start,end:self.f.len()});
    }
    fn finish(self)->Result<Mesh,String>{
        let mut m=Mesh::with_colors(self.v,self.f,self.c);
        m.smooth=self.groups.iter().map(|g|g.name.clone()).collect();
        m.groups=Some(self.groups);
        validate_vertex_links(&m)?;Ok(m)
    }
}
/// Head envelope; optional feature openings are filled by explicitly
/// connected eyelid/lip rings and recessed cavity surfaces.
fn head(o:FaceOptions,features:bool)->Result<Mesh,String>{
    o.check()?;
    let n=o.segments;let rows=o.rows;
    let rects=regions(o);
    let mut b=Builder::new();
    let bottom=b.point(Vec3::ZERO);
    let mut rings=vec![Vec::<u32>::new();rows+1];
    for (j,r) in rings.iter_mut().enumerate().take(rows).skip(1){
        *r=b.ring((0..n).map(|i|cranial_point(o,theta(o,i as f64),j as f64/rows as f64)));
    }
    let top=b.point(Vec3::Y*o.height);
    for i in 0..n{let k=(i+1)%n;b.tri([bottom,rings[1][k],rings[1][i]],o.skin);
        b.tri([rings[rows-1][i],rings[rows-1][k],top],o.skin);}
    for j in 1..rows-1{for i in 0..n{
        if features&&rects.iter().any(|r|r.contains(i,j)){continue;}
        let k=(i+1)%n;
        b.tri([rings[j][i],rings[j][k],rings[j+1][k]],o.skin);
        b.tri([rings[j][i],rings[j+1][k],rings[j+1][i]],o.skin);
    }}
    b.group("craniofacial_skin",0);
    if features{
        for (idx,r) in rects.into_iter().enumerate(){
            let boundary=r.boundary();
            let outer:Vec<_>=boundary.iter().map(|&(i,j)|rings[j][i]).collect();
            let angles:Vec<_>=boundary.iter().map(|&(i,j)|r.angle(i,j)).collect();
            let start=b.f.len();
            if idx<2{
                let e=eye(o,r);
                let rim:Vec<_>=angles.iter().map(|&a|eye_rim(e,a)).collect();
                let middle=b.ring(outer.iter().zip(&rim).map(|(&i,&p)|{
                    let q=b.v[i as usize];q*0.48+p*0.52
                }).collect::<Vec<_>>());
                let inner=b.ring(rim.iter().copied());
                b.band(&outer,&middle,o.skin);b.band(&middle,&inner,o.skin);
                b.group(if idx==0{"eyelid_L"}else{"eyelid_R"},start);
                let start=b.f.len();
                let recess=b.ring(rim.iter().map(|&p|e.center+(p-e.center)*0.86-Vec3::Z*(e.radius*1.30)));
                b.band(&inner,&recess,o.cavity);
                b.cap(&recess,e.center-Vec3::Z*(e.radius*1.12),o.cavity);
                b.group(if idx==0{"orbit_L"}else{"orbit_R"},start);
            }else{
                let p=center(o,r);
                let lip=b.ring(angles.iter().map(|&a|mouth_rim(o,p,a,true)));
                let inner=b.ring(angles.iter().map(|&a|mouth_rim(o,p,a,false)));
                b.band(&outer,&lip,o.skin);
                b.group("perioral_skin",start);
                let start=b.f.len();b.band(&lip,&inner,o.lips);b.group("lips",start);
                let start=b.f.len();
                let recess=b.ring(angles.iter().map(|&a|mouth_rim(o,p,a,false)-Vec3::Z*(o.depth*0.045)));
                b.band(&inner,&recess,o.cavity);b.cap(&recess,p-Vec3::Z*(o.depth*0.055),o.cavity);
                b.group("mouth_cavity",start);
            }
        }
    }
    // Compact unused interior vertices from feature rectangles, retaining
    // exactly the same shared face indices and group ranges.
    let mut remap=vec![u32::MAX;b.v.len()];let mut vertices=Vec::new();
    for f in &mut b.f{for i in f{
        let slot=&mut remap[*i as usize];
        if *slot==u32::MAX{*slot=vertices.len() as u32;vertices.push(b.v[*i as usize]);}*i=*slot;
    }}
    b.v=vertices;
    let m=b.finish()?;
    if !m.boundary_loops()?.is_empty(){return Err("facial surface: unexpected boundary".into());}
    Ok(m)
}
pub fn cranial_surface(o:FaceOptions)->Result<Mesh,String>{head(o,false)}
pub fn facial_skin(o:FaceOptions)->Result<Mesh,String>{head(o,true)}

/// Standalone orbital transition and eyelid surface, from a supplied
/// outer loop to an eyeball aperture. Outer loop must be ordered CCW
/// from the +Z view, starting at the supplied angle zero.
pub fn eyelid_surface(outer:&[Vec3],center:Vec3,radius:f64,width:f64,height:f64,color:Rgb)->Result<Mesh,String>{
    if !(8..=256).contains(&outer.len())||[radius,width,height].iter().any(|x|!x.is_finite()||*x<=1e-6)
        ||width.max(height)>=radius||outer.iter().chain([&center]).any(|p|p.to_array().iter().any(|x|!x.is_finite()))
        ||color.iter().any(|x|!x.is_finite()||!(0.0..=1.0).contains(x)){
        return Err("eyelid: valid outer loop, sphere and aperture half-axes < radius required".into());
    }
    let e=Eye{center,radius,w:width,h:height};
    let mut b=Builder::new();let a=b.ring(outer.iter().copied());
    let c=b.ring((0..outer.len()).map(|i|eye_rim(e,TAU*i as f64/outer.len() as f64)));
    b.band(&a,&c,color);b.group("eyelid",0);b.finish()
}
/// Standalone lip annulus using the same feature curves as facial_skin.
pub fn lip_surface(o:FaceOptions,samples:usize)->Result<Mesh,String>{
    o.check()?;if !(8..=256).contains(&samples){return Err("lip_surface: samples 8..256".into());}
    let p=center(o,regions(o)[2]);
    let mut b=Builder::new();
    let a=b.ring((0..samples).map(|i|mouth_rim(o,p,TAU*i as f64/samples as f64,true)));
    let c=b.ring((0..samples).map(|i|mouth_rim(o,p,TAU*i as f64/samples as f64,false)));
    b.band(&a,&c,o.lips);b.group("lips",0);b.finish()
}
/// Nose region sampled directly from the continuous head envelope.
pub fn nasal_surface(o:FaceOptions,u:usize,v:usize)->Result<Mesh,String>{
    o.check()?;if !(2..=128).contains(&u)||!(2..=128).contains(&v){return Err("nasal_surface: subdivisions 2..128".into());}
    let mut b=Builder::new();
    for j in 0..=v{for i in 0..=u{
        b.point(cranial_point(o,-0.35+0.7*i as f64/u as f64,0.35+0.29*j as f64/v as f64));
    }}
    for j in 0..v{for i in 0..u{let a=(j*(u+1)+i) as u32;let c=a+(u+1) as u32;
        b.tri([a,a+1,c+1],o.skin);b.tri([a,c+1,c],o.skin);}}
    b.group("nose",0);b.finish()
}
/// Closed stylized ear. A kidney-shaped outline, raised helix ring,
/// recessed concha and rear fan; not a medical anatomical ear model.
pub fn ear_surface(o:FaceOptions,side:f64,samples:usize)->Result<Mesh,String>{
    o.check()?;
    if side.abs()!=1.||!(12..=128).contains(&samples){return Err("ear: side -1 or +1, samples 12..128".into());}
    let c=Vec3::new(side*o.width*0.455,o.height*0.53,-o.depth*0.025);
    let u=Vec3::new(side*0.93,0.,-0.37);
    let v=Vec3::Y;let normal=u.cross(v)*side;
    let w=o.width*0.115;let h=o.height*0.165;let thickness=o.depth*0.055;
    let mut b=Builder::new();
    let shape=|a:f64,s:f64,z:f64|{
        c+u*(w*s*a.cos()*(0.85+0.15*a.sin()))+v*(h*s*a.sin())+normal*z
    };
    let outer=b.ring((0..samples).map(|i|shape(TAU*i as f64/samples as f64,1.,0.)));
    let helix=b.ring((0..samples).map(|i|shape(TAU*i as f64/samples as f64,0.82,thickness)));
    let inner=b.ring((0..samples).map(|i|shape(TAU*i as f64/samples as f64,0.56,-thickness*0.18)));
    b.band(&outer,&helix,o.skin);b.band(&helix,&inner,o.skin);b.cap(&inner,c-normal*thickness*0.3,o.skin);
    let back:Vec<_>=outer.iter().rev().copied().collect();
    b.cap(&back,c-normal*thickness,o.skin);
    if side<0.{for f in &mut b.f{f.reverse();}}
    b.group(if side<0.{"ear_L"}else{"ear_R"},0);b.finish()
}
/// Named geometric landmarks in generated-head coordinates. These are
/// authored surface anchors, not detected landmarks on arbitrary meshes.
pub fn facial_landmarks(o:FaceOptions)->Result<BTreeMap<String,Vec3>,String>{
    o.check()?;
    let mut m=BTreeMap::new();let r=regions(o);
    for (i,name) in ["L","R"].into_iter().enumerate(){
        let e=eye(o,r[i]);
        m.insert(format!("eye_{name}"),e.center);
        m.insert(format!("eye_left_{name}"),eye_rim(e,PI));
        m.insert(format!("eye_right_{name}"),eye_rim(e,0.));
        m.insert(format!("brow_{name}"),cranial_point(o,theta(o,(r[i].a+r[i].b) as f64*0.5),0.69));
    }
    for (name,a,y) in [("nose_tip",0.,0.43),("nose_bridge",0.,0.58),("chin",0.,0.16),("forehead",0.,0.81),
        ("cheek_L",-0.62,0.46),("cheek_R",0.62,0.46),("jaw_L",-0.95,0.23),("jaw_R",0.95,0.23)]{
        m.insert(name.into(),cranial_point(o,a,y));
    }
    let p=center(o,r[2]);
    m.insert("mouth_L".into(),mouth_rim(o,p,PI,false));m.insert("mouth_R".into(),mouth_rim(o,p,0.,false));
    m.insert("mouth_upper".into(),mouth_rim(o,p,PI*0.5,false));m.insert("mouth_lower".into(),mouth_rim(o,p,PI*1.5,false));
    Ok(m)
}
fn eyeball(o:FaceOptions,e:Eye,name:&str)->Mesh{
    // A single sphere with painted iris/pupil on its forward cap.
    // No coincident layered spheres or texture dependency.
    let segments=(o.segments/2).min(48);
    let mut m=prims::sphere(e.radius,segments,segments/2,o.sclera);
    for i in 0..m.f.len(){
        let p=m.centroid(i);
        let r=p.x.hypot(p.y)/e.radius;
        if p.z>0.&&r<0.47{m.c[i]=if r<0.21{[0.035,0.025,0.02]}else{o.iris};}
    }
    m.move_by(e.center.x,e.center.y,e.center.z).named(name).shade_smooth()
}
/// Complete procedural head study. Skin is one indexed closed component;
/// eyes and ears are intentionally separate layers.
pub fn facial_surface(o:FaceOptions)->Result<Mesh,String>{
    let mut m=facial_skin(o)?;
    if o.eyes{
        let r=regions(o);
        m=m.add(&eyeball(o,eye(o,r[0]),"eye_L")).add(&eyeball(o,eye(o,r[1]),"eye_R"));
    }
    if o.ears{let samples=(o.segments/2).min(48);m=m.add(&ear_surface(o,-1.,samples)?).add(&ear_surface(o,1.,samples)?);}
    Ok(m)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn continuous_skin_is_closed_with_feature_layers(){
        let o=FaceOptions::default();
        let m=facial_skin(o).unwrap();
        assert!(m.boundary_loops().unwrap().is_empty());
        assert!(m.volume()>0.);
        assert!(m.grp().iter().any(|g|g.name=="lips"));
        assert!(m.grp().iter().any(|g|g.name=="eyelid_L"));
        assert!(m.f.len()<6000);
        let base=cranial_surface(o).unwrap();
        assert!(base.boundary_loops().unwrap().is_empty());
        assert!(base.volume()>0.);
    }
    #[test]
    fn landmarks_and_head_are_bilaterally_symmetric(){
        let o=FaceOptions::default();let l=facial_landmarks(o).unwrap();
        for (a,b) in [("eye_L","eye_R"),("cheek_L","cheek_R"),("jaw_L","jaw_R"),("mouth_L","mouth_R")]{
            let p=l[a];let q=l[b];assert!((p-Vec3::new(-q.x,q.y,q.z)).length()<1e-10);
        }
        let m=facial_surface(o).unwrap();
        assert!(m.grp().iter().any(|g|g.name=="eye_L"));
        assert!(m.grp().iter().any(|g|g.name=="ear_R"));
    }
    #[test]
    fn individual_regions_are_valid(){
        let o=FaceOptions::default();
        assert_eq!(lip_surface(o,32).unwrap().boundary_loops().unwrap().len(),2);
        assert_eq!(nasal_surface(o,8,8).unwrap().f.len(),128);
        for side in [-1.,1.]{assert!(ear_surface(o,side,32).unwrap().boundary_loops().unwrap().is_empty());}
        let p:Vec<_>=(0..16).map(|i|{let a=TAU*i as f64/16.;Vec3::new(a.cos()*0.1,a.sin()*0.06,0.)}).collect();
        assert_eq!(eyelid_surface(&p,Vec3::ZERO,0.05,0.04,0.02,o.skin).unwrap().f.len(),32);
        assert!(cranial_surface(FaceOptions{rows:3,..o}).is_err());
    }
}

#[cfg(test)]
mod resolution_tests{
    use super::*;
    #[test]
    fn head_topology_at_three_resolutions(){
        for (segments,rows) in [(32,16),(64,32),(96,48)]{
            let o=FaceOptions{segments,rows,jaw:1.15,cheek:0.9,brow:1.1,nose:1.2,eye_open:0.45,..Default::default()};
            let m=facial_skin(o).unwrap();
            assert!(m.boundary_loops().unwrap().is_empty());
            assert!(m.v.iter().all(|p|p.to_array().iter().all(|x|x.is_finite())));
            assert_eq!(m.facial_edge_loops("lips").unwrap().len(),2);
            assert_eq!(m.facial_edge_loops("eyelid_L").unwrap().len(),2);
        }
    }
    #[test]
    fn low_resolution_head_has_bounded_geometry(){
        let o=FaceOptions{segments:32,rows:16,..Default::default()};
        let m=facial_surface(o).unwrap();
        assert!(m.f.len()<2000,"triangle count {}",m.f.len());
    }
}
