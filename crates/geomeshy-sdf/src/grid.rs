//! Bounded, reusable scalar lattice and direct Surface Nets extraction.
//! No coarse bounding-box search: the caller specifies the sampling domain.
mod tetrahedral;
use std::sync::Arc;
use geomeshy_core::{Vec3,Rgb};
use geomeshy_mesh::{Mesh,weld::validate_vertex_links};
use crate::Sdf;

const MAX_SAMPLES:usize=2_000_000;
const MAX_FACES:usize=500_000;
const EDGES:[(usize,usize);12]=[(0,1),(2,3),(4,5),(6,7),(0,2),(1,3),(4,6),(5,7),(0,4),(1,5),(2,6),(3,7)];
fn corner(i:usize)->[usize;3]{[i&1,(i>>1)&1,(i>>2)&1]}
fn valid(p:Vec3)->bool{p.to_array().iter().all(|x|x.is_finite()&&x.abs()<=1e10)}
fn vec3(a:[usize;3])->Vec3{Vec3::new(a[0] as f64,a[1] as f64,a[2] as f64)}
#[derive(Clone,Debug)]
pub struct VolumeGrid{
    lo:Vec3,
    step:f64,
    dims:[usize;3],
    data:Arc<Vec<f64>>,
}
impl VolumeGrid{
    /// Samples all lattice corners including the domain boundary.
    /// Upper bounds round up to the next lattice point.
    pub fn sample(f:&Sdf,lo:Vec3,hi:Vec3,step:f64)->Result<Self,String>{
        if !valid(lo)||!valid(hi)||!step.is_finite()||step<1e-6||step>1e9
            ||(hi-lo).to_array().iter().any(|&v|v<=0.){
            return Err("volume_grid: finite increasing bounds and step in 1e-6..1e9 required".into());
        }
        let ext=(hi-lo).to_array();
        let mut dims=[0;3];
        let mut count=1usize;
        for i in 0..3{
            let n=(ext[i]/step).ceil()+1.;
            if !n.is_finite()||n>MAX_SAMPLES as f64{return Err("volume_grid: axis budget exceeded".into());}
            dims[i]=(n as usize).max(2);
            count=count.checked_mul(dims[i]).ok_or("volume_grid: sample count overflow")?;
            if count>MAX_SAMPLES{return Err("volume_grid: 2M sample limit; raise step or tighten bounds".into());}
        }
        let actual_hi=lo+vec3(dims.map(|n|n-1))*step;
        if !valid(actual_hi){return Err("volume_grid: rounded domain exceeds coordinate limit".into());}
        // Prevent indistinguishable lattice positions at large coordinates.
        if lo.to_array().iter().zip(actual_hi.to_array()).any(|(&a,b)|step<=a.abs().max(b.abs())*f64::EPSILON*4.){
            return Err("volume_grid: step too small for coordinate precision".into());
        }
        let mut data=Vec::with_capacity(count);
        for i in 0..dims[0]{for j in 0..dims[1]{for k in 0..dims[2]{
            let p=lo+vec3([i,j,k])*step;
            let v=f.eval(p);
            if !v.is_finite(){return Err(format!("volume_grid: non-finite field sample at [{i},{j},{k}]"));}
            data.push(v);
        }}}
        Ok(Self{lo,step,dims,data:Arc::new(data)})
    }
    fn idx(&self,q:[usize;3])->usize{(q[0]*self.dims[1]+q[1])*self.dims[2]+q[2]}
    pub fn dims(&self)->[usize;3]{self.dims}
    pub fn sample_count(&self)->usize{self.data.len()}
    pub fn bounds(&self)->(Vec3,Vec3){(self.lo,self.lo+vec3(self.dims.map(|n|n-1))*self.step)}
    pub fn value_range(&self)->(f64,f64){
        self.data.iter().fold((f64::INFINITY,f64::NEG_INFINITY),|(a,b),&v|(a.min(v),b.max(v)))
    }
    /// Trilinear interpolation; queries outside the sampled domain error.
    pub fn evaluate(&self,p:Vec3)->Result<f64,String>{
        if !valid(p){return Err("volume_grid: invalid query position".into());}
        let q=((p-self.lo)/self.step).to_array();
        let mut base=[0;3];let mut f=[0.;3];
        for i in 0..3{
            if q[i]< -1e-10||q[i]>(self.dims[i]-1) as f64+1e-10{return Err("volume_grid: query outside sampled domain".into());}
            let x=q[i].clamp(0.,(self.dims[i]-1) as f64);
            base[i]=(x.floor() as usize).min(self.dims[i]-2);
            f[i]=x-base[i] as f64;
        }
        let mut v=0.;
        for n in 0..8{
            let c=corner(n);
            let w=(0..3).map(|i|if c[i]==0{1.-f[i]}else{f[i]}).product::<f64>();
            v+=self.data[self.idx(std::array::from_fn(|i|base[i]+c[i]))]*w;
        }
        if !v.is_finite(){return Err("volume_grid: interpolation overflow".into());}
        Ok(v)
    }
    /// Midpoint occupancy estimate using trilinear cell-center values.
    /// Not exact volume integration. Useful for comparative diagnostics.
    pub fn estimate_volume(&self,iso:f64)->Result<f64,String>{
        if !iso.is_finite(){return Err("volume_grid: non-finite iso level".into());}
        let mut inside=0usize;
        for i in 0..self.dims[0]-1{for j in 0..self.dims[1]-1{for k in 0..self.dims[2]-1{
            let sum=(0..8).map(|n|{let c=corner(n);self.data[self.idx([i+c[0],j+c[1],k+c[2]])]/8.}).sum::<f64>();
            if sum<iso{inside+=1;}
        }}}
        Ok(inside as f64*self.step.powi(3))
    }
    /// Direct Surface Nets: one vertex per active cell, quads around
    /// crossing lattice edges, triangulated with a consistent sign-based
    /// winding. No numerical gradients or extra field calls.
    /// Requires strictly exterior boundary samples, to prevent clipping.
    /// Empty iso surfaces return an empty Mesh. Non-manifold ambiguous
    /// cells are rejected by the final topology audit.
    pub fn extract(&self,iso:f64,color:Rgb,max_triangles:usize)->Result<Mesh,String>{
        if !iso.is_finite()||color.iter().any(|&v|!v.is_finite()||!(0.0..=1.0).contains(&v))
            ||!(1..=MAX_FACES).contains(&max_triangles){
            return Err("volume_grid: finite iso, RGB and triangle budget 1..500k required".into());
        }
        let [nx,ny,nz]=self.dims;
        let v=|q:[usize;3]|self.data[self.idx(q)]-iso;
        for i in 0..nx{for j in 0..ny{for k in 0..nz{
            if !v([i,j,k]).is_finite(){return Err("volume_grid: iso subtraction overflow".into());}
            if (i==0||j==0||k==0||i==nx-1||j==ny-1||k==nz-1)&&v([i,j,k])<=0.{
                return Err("volume_grid: iso surface touches domain boundary; expand bounds".into());
            }
        }}}
        let dims=[nx-1,ny-1,nz-1];
        let ci=|q:[usize;3]|(q[0]*dims[1]+q[1])*dims[2]+q[2];
        let mut ids=vec![u32::MAX;dims.iter().product()];
        let mut vertices=Vec::new();
        for i in 0..dims[0]{for j in 0..dims[1]{for k in 0..dims[2]{
            let q=[i,j,k];
            let values:[f64;8]=std::array::from_fn(|n|{let c=corner(n);v([i+c[0],j+c[1],k+c[2]])});
            let mut sum=Vec3::ZERO;let mut n=0;
            for (a,b) in EDGES{
                let (x,y)=(values[a],values[b]);
                if (x<0.)==(y<0.){continue;}
                // Scale before division to avoid overflow.
                let scale=x.abs().max(y.abs());
                let t=(x/scale)/((x/scale)-(y/scale));
                let pa=vec3(corner(a));let pb=vec3(corner(b));
                sum+=pa+(pb-pa)*t;n+=1;
            }
            if n>0{
                if vertices.len()>MAX_FACES{return Err("volume_grid: active cell budget exceeded".into());}
                ids[ci(q)]=vertices.len() as u32;
                vertices.push(self.lo+(vec3(q)+sum/n as f64)*self.step);
            }
        }}}
        let mut faces=Vec::new();
        for axis in 0..3{
            let (u,w)=match axis{0=>(1,2),1=>(0,2),_=>(0,1)};
            let mut lim=self.dims;lim[axis]-=1;
            for i in 0..lim[0]{for j in 0..lim[1]{for k in 0..lim[2]{
                let e=[i,j,k];let mut b=e;b[axis]+=1;
                let inside=v(e)<0.;
                if inside==(v(b)<0.){continue;}
                if e[u]==0||e[w]==0||e[u]>=dims[u]||e[w]>=dims[w]{
                    return Err("volume_grid: clipped crossing edge".into());
                }
                let get=|du:usize,dw:usize|{
                    let mut q=e;q[u]-=du;q[w]-=dw;ids[ci(q)]
                };
                let mut q=[get(1,1),get(0,1),get(0,0),get(1,0)];
                if q.contains(&u32::MAX){return Err("volume_grid: inconsistent active cell".into());}
                // (u cross w) is +axis except for the Y axis.
                if inside!=(axis!=1){q.reverse();}
                if faces.len()+2>max_triangles{return Err("volume_grid: triangle budget exceeded".into());}
                let p=q.map(|i|vertices[i as usize]);
                // Choose the shorter diagonal deterministically.
                if (p[0]-p[2]).length()<=(p[1]-p[3]).length(){
                    faces.extend([[q[0],q[1],q[2]],[q[0],q[2],q[3]]]);
                }else{faces.extend([[q[0],q[1],q[3]],[q[1],q[2],q[3]]]);}
            }}}
        }
        if faces.is_empty(){return Ok(Mesh::default());}
        let m=Mesh::new(vertices,faces,color);
        validate_vertex_links(&m).map_err(|e|format!("volume_grid: ambiguous or degenerate surface; change grid resolution/origin: {e}"))?;
        if !m.boundary_loops()?.is_empty(){return Err("volume_grid: extracted surface is open".into());}
        Ok(m)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn affine_field_interpolates_exactly_and_grid_is_bounded(){
        let f=Sdf::new(|p|p.x+2.*p.y-3.*p.z);
        let g=VolumeGrid::sample(&f,Vec3::ZERO,Vec3::new(1.,1.,1.),0.2).unwrap();
        assert_eq!(g.dims(),[6;3]);
        let p=Vec3::new(0.17,0.43,0.89);
        assert!((g.evaluate(p).unwrap()-f.eval(p)).abs()<1e-12);
        assert!(g.evaluate(-Vec3::X).is_err());
        assert!(g.extract(0.,[0.5;3],10000).is_err());
        assert!(VolumeGrid::sample(&f,Vec3::ZERO,Vec3::new(1.,1.,1.),0.001).is_err());
    }
    #[test]
    fn sphere_extraction_is_closed_outward_and_repeatable(){
        let f=crate::sphere(Vec3::ZERO,0.73);
        let g=VolumeGrid::sample(&f,Vec3::new(-1.17,-1.17,-1.17),Vec3::new(1.17,1.17,1.17),0.08).unwrap();
        let m=g.extract(0.,[0.5;3],100_000).unwrap();
        assert!(m.boundary_loops().unwrap().is_empty());
        assert!((m.volume()-4./3.*std::f64::consts::PI*0.73f64.powi(3)).abs()<0.1);
        assert_eq!(m.f,g.extract(0.,[0.5;3],100_000).unwrap().f);
        assert!(g.extract(-2.,[0.5;3],100_000).unwrap().f.is_empty());
        assert!(g.extract(0.,[0.5;3],10).is_err());
        assert!((g.estimate_volume(0.).unwrap()-m.volume()).abs()<0.15);
    }
    #[test]
    fn nonfinite_field_rejected(){
        assert!(VolumeGrid::sample(&Sdf::new(|_|f64::NAN),Vec3::ZERO,Vec3::X+Vec3::Y+Vec3::Z,0.2).is_err());
    }
}
