//! Continuous parametric surface tools and explicitly connected bicubic nets.
use crate::{Mesh,Rgb,Vec3,Group,patch::bezier_surface_point,weld::validate_vertex_links};
use std::collections::BTreeSet;
fn finite(p:Vec3)->bool{p.to_array().iter().all(|x|x.is_finite()&&x.abs()<1e9)}
fn valid_color(c:Rgb)->bool{c.iter().all(|x|x.is_finite()&&(0.0..=1.0).contains(x))}
fn counts(u:usize,v:usize)->Result<(),String>{
    if !(1..=256).contains(&u)||!(1..=256).contains(&v){return Err("surface: subdivisions 1..256 required".into());}
    Ok(())
}
fn grid(u:usize,v:usize,color:Rgb,point:impl Fn(f64,f64)->Vec3)->Result<Mesh,String>{
    counts(u,v)?;
    if !valid_color(color){return Err("surface: invalid RGB".into());}
    let mut p=Vec::with_capacity((u+1)*(v+1));
    let mut f=Vec::with_capacity(2*u*v);
    for j in 0..=v{for i in 0..=u{p.push(point(i as f64/u as f64,j as f64/v as f64));}}
    for j in 0..v{for i in 0..u{let a=(j*(u+1)+i) as u32;let b=a+(u+1) as u32;f.extend([[a,a+1,b+1],[a,b+1,b]]);}}
    let m=Mesh::new(p,f,color);validate_vertex_links(&m)?;Ok(m)
}
/// Polyline with normalized arc length parameterization.
struct Curve{p:Vec<Vec3>,s:Vec<f64>}
impl Curve{
    fn new(p:&[Vec3])->Result<Self,String>{
        if !(2..=4096).contains(&p.len())||p.iter().any(|&p|!finite(p)){
            return Err("Coons: 2..4096 finite boundary points required".into());
        }
        let mut s=vec![0.];
        for w in p.windows(2){
            let len=(w[1]-w[0]).length();
            if len<=1e-12{return Err("Coons: coincident boundary points".into());}
            s.push(s.last().unwrap()+len);
        }
        let len=*s.last().unwrap();
        for x in &mut s{*x/=len;}
        Ok(Self{p:p.to_vec(),s})
    }
    fn at(&self,t:f64)->Vec3{
        if t<=0.{return self.p[0];}
        if t>=1.{return *self.p.last().unwrap();}
        let i=self.s.partition_point(|&s|s<=t)-1;
        let w=(t-self.s[i])/(self.s[i+1]-self.s[i]);
        self.p[i]*(1.-w)+self.p[i+1]*w
    }
}
/// Transfinite interpolation of four ordered boundary curves. Bottom/top
/// run left to right, left/right run bottom to top; corners must agree.
pub fn coons_patch(bottom:&[Vec3],top:&[Vec3],left:&[Vec3],right:&[Vec3],u:usize,v:usize,color:Rgb)->Result<Mesh,String>{
    let (b,t,l,r)=(Curve::new(bottom)?,Curve::new(top)?,Curve::new(left)?,Curve::new(right)?);
    let corners=[b.at(0.),b.at(1.),t.at(0.),t.at(1.)];
    let other=[l.at(0.),r.at(0.),l.at(1.),r.at(1.)];
    let scale=corners.iter().map(|&p|(p-corners[0]).length()).fold(0.,f64::max);
    if corners.iter().zip(other).any(|(&a,b)|(a-b).length()>scale*1e-8+1e-12){return Err("Coons: mismatched boundary corners".into());}
    grid(u,v,color,|u,v|{
        let c=corners[0]*(1.-u)*(1.-v)+corners[1]*u*(1.-v)+corners[2]*(1.-u)*v+corners[3]*u*v;
        b.at(u)*(1.-v)+t.at(u)*v+l.at(v)*(1.-u)+r.at(v)*u-c
    })
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Side{U0,U1,V0,V1}
impl Side{
    pub fn parse(s:&str)->Result<Self,String>{match s{"u0"=>Ok(Self::U0),"u1"=>Ok(Self::U1),"v0"=>Ok(Self::V0),"v1"=>Ok(Self::V1),_=>Err("patch side: expected u0/u1/v0/v1".into())}}
    fn control(self,k:usize,inner:bool)->usize{
        let d=usize::from(inner);
        match self{Self::U0=>4*k+d,Self::U1=>4*k+3-d,Self::V0=>4*d+k,Self::V1=>4*(3-d)+k}
    }
    fn vertex(self,k:usize,n:usize)->usize{
        match self{Self::U0=>k*(n+1),Self::U1=>k*(n+1)+n,Self::V0=>k,Self::V1=>n*(n+1)+k}
    }
    // Boundary direction induced by increasing u cross increasing v.
    fn positive(self)->bool{matches!(self,Self::V0|Self::U1)}
}
#[derive(Clone,Copy,Debug)]
struct Seam{a:usize,sa:Side,b:usize,sb:Side,reverse:bool}
#[derive(Clone,Copy,Debug)]
pub struct Continuity{pub position_error:f64,pub derivative_error:f64}
#[derive(Clone,Debug,Default)]
pub struct PatchNetwork{patches:Vec<([Vec3;16],Rgb,String)>,seams:Vec<Seam>}
impl PatchNetwork{
    pub fn new()->Self{Self::default()}
    pub fn add(&mut self,name:&str,control:[Vec3;16],color:Rgb)->Result<usize,String>{
        if self.patches.len()>=64||name.is_empty()||self.patches.iter().any(|p|p.2==name)||control.iter().any(|&p|!finite(p))||!valid_color(color){
            return Err("patch network: <=64 unique named finite patches required".into());
        }
        let i=self.patches.len();self.patches.push((control,color,name.into()));Ok(i)
    }
    fn seam(&self,a:usize,sa:Side,b:usize,sb:Side,reverse:bool)->Result<Seam,String>{
        if a>=self.patches.len()||b>=self.patches.len()||a==b{return Err("patch network: invalid patch indices".into());}
        // Shared mesh edges must have opposite induced boundary direction.
        if sa.positive()==(sb.positive()!=reverse){return Err("patch network: inconsistent patch orientation".into());}
        Ok(Seam{a,sa,b,sb,reverse})
    }
    pub fn continuity(&self,a:usize,sa:Side,b:usize,sb:Side,reverse:bool)->Result<Continuity,String>{
        let s=self.seam(a,sa,b,sb,reverse)?;Ok(self.measure(s))
    }
    fn measure(&self,s:Seam)->Continuity{
        let a=&self.patches[s.a].0;let b=&self.patches[s.b].0;
        let mut c=Continuity{position_error:0.,derivative_error:0.};
        for k in 0..4{
            let j=if s.reverse{3-k}else{k};
            let p=a[s.sa.control(k,false)];let q=b[s.sb.control(j,false)];
            let da=a[s.sa.control(k,true)]-p;let db=b[s.sb.control(j,true)]-q;
            c.position_error=c.position_error.max((p-q).length());
            c.derivative_error=c.derivative_error.max((da+db).length()*3.);
        }
        c
    }
    /// Explicit seam. Optional C1 fitting copies the master boundary and
    /// reflects its adjacent control row into the slave. Later seam edits
    /// may disturb earlier seams; build audits every seam again.
    pub fn connect(&mut self,a:usize,sa:Side,b:usize,sb:Side,reverse:bool,fit_c1:bool)->Result<(),String>{
        let s=self.seam(a,sa,b,sb,reverse)?;
        if self.seams.iter().any(|e|[(e.a,e.sa),(e.b,e.sb)].iter().any(|&p|p==(a,sa)||p==(b,sb))){
            return Err("patch network: side already connected".into());
        }
        if fit_c1{
            let master=self.patches[a].0;
            let slave=&mut self.patches[b].0;
            for k in 0..4{
                let j=if reverse{3-k}else{k};
                let p=master[sa.control(k,false)];
                slave[sb.control(j,false)]=p;
                slave[sb.control(j,true)]=p*2.-master[sa.control(k,true)];
            }
        }
        self.seams.push(s);Ok(())
    }
    /// Tessellate with a shared vertex index for each declared seam.
    /// Coincident but undeclared boundaries are NOT welded.
    pub fn build(&self,n:usize,tolerance:f64,require_c1:bool)->Result<Mesh,String>{
        if self.patches.is_empty()||!(1..=64).contains(&n)||!tolerance.is_finite()||tolerance<0.
            ||self.patches.len()*2*n*n>250_000{return Err("patch network: invalid subdivisions, tolerance or budget".into());}
        for &s in &self.seams{
            let c=self.measure(s);
            if c.position_error>tolerance||(require_c1&&c.derivative_error>tolerance){return Err("patch network: seam continuity tolerance exceeded".into());}
        }
        let stride=(n+1)*(n+1);let mut parent:Vec<usize>=(0..self.patches.len()*stride).collect();
        fn root(p:&mut[usize],mut i:usize)->usize{while p[i]!=i{p[i]=p[p[i]];i=p[i];}i}
        for s in &self.seams{for k in 0..=n{
            let a=root(&mut parent,s.a*stride+s.sa.vertex(k,n));
            let b=root(&mut parent,s.b*stride+s.sb.vertex(if s.reverse{n-k}else{k},n));
            parent[a.max(b)]=a.min(b);
        }}
        let mut vertices=Vec::new();let mut ids=vec![u32::MAX;parent.len()];
        let mut faces=Vec::new();let mut colors=Vec::new();let mut groups=Vec::new();
        for (i,(control,color,name)) in self.patches.iter().enumerate(){
            let mut local=vec![0;stride];
            for j in 0..=n{for k in 0..=n{
                let p=root(&mut parent,i*stride+j*(n+1)+k);
                let point=bezier_surface_point(control,k as f64/n as f64,j as f64/n as f64);
                if ids[p]==u32::MAX{ids[p]=vertices.len() as u32;vertices.push(point);}
                else if (vertices[ids[p] as usize]-point).length()>tolerance+1e-12{return Err("patch network: sampled seam mismatch".into());}
                local[j*(n+1)+k]=ids[p];
            }}
            let start=faces.len();
            for j in 0..n{for k in 0..n{
                let a=j*(n+1)+k;let b=a+n+1;
                faces.extend([[local[a],local[a+1],local[b+1]],[local[a],local[b+1],local[b]]]);
                colors.extend([*color;2]);
            }}
            groups.push(Group{name:name.clone(),start,end:faces.len()});
        }
        let mut mesh=Mesh::with_colors(vertices,faces,colors);
        mesh.smooth=groups.iter().map(|g|g.name.clone()).collect::<BTreeSet<_>>();
        mesh.groups=Some(groups);validate_vertex_links(&mesh)?;Ok(mesh)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn net(x:f64)->[Vec3;16]{std::array::from_fn(|i|Vec3::new(x+(i%4) as f64/3.,(i/4) as f64/3.,0.))}
    #[test]
    fn coons_matches_boundaries_and_plane(){
        let b=[Vec3::ZERO,Vec3::X];let t=[Vec3::Y,Vec3::X+Vec3::Y];
        let m=coons_patch(&b,&t,&[b[0],t[0]],&[b[1],t[1]],8,4,[0.5;3]).unwrap();
        assert_eq!(m.f.len(),64);assert_eq!(m.v[0],Vec3::ZERO);assert_eq!(*m.v.last().unwrap(),Vec3::X+Vec3::Y);
        assert!(m.v.iter().all(|p|p.z==0.));
        assert!(coons_patch(&b,&t,&[b[0],t[1]],&[b[1],t[1]],8,4,[0.5;3]).is_err());
    }
    #[test]
    fn network_shares_seam_and_fits_c1(){
        let mut n=PatchNetwork::new();
        n.add("a",net(0.),[0.5;3]).unwrap();
        let mut b=net(1.);b[1].z=0.2;
        n.add("b",b,[0.5;3]).unwrap();
        assert!(n.continuity(0,Side::U1,1,Side::U0,false).unwrap().derivative_error>0.1);
        n.connect(0,Side::U1,1,Side::U0,false,true).unwrap();
        let m=n.build(4,1e-8,true).unwrap();
        assert_eq!(m.v.len(),45);assert_eq!(m.f.len(),64);
        assert_eq!(m.boundary_loops().unwrap()[0].len(),24);
        assert!(n.connect(0,Side::U1,1,Side::U0,false,false).is_err());
    }
}
