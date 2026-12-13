//! Guide-based procedural strand geometry. Generic enough for hair, fur,
//! feathers, foliage, fibers and decorative filaments. No hair library.
use geomeshy_core::{Vec3,Rgb};
use geomeshy_mesh::{Mesh,spatial::Bvh,weld::validate_vertex_links};
use crate::{frames_with_reference,resample,sweep,SweepSpec,Profile};

fn valid(p:Vec3)->bool{p.to_array().iter().all(|x|x.is_finite()&&x.abs()<=1e9)}
fn validate(path:&[Vec3])->Result<(),String>{
    if !(2..=4096).contains(&path.len())||path.iter().any(|&p|!valid(p))
        ||path.windows(2).any(|w|(w[1]-w[0]).length()<=1e-8){
        return Err("strand: 2..4096 finite noncoincident guide points required".into());
    }
    Ok(())
}
fn sampled(path:&[Vec3],samples:usize)->Result<Vec<Vec3>,String>{
    validate(path)?;
    if !(2..=256).contains(&samples){return Err("strand: samples 2..256 required".into());}
    let p=resample(path,samples)?;validate(&p)?;Ok(p)
}
fn color_ok(c:Rgb)->bool{c.iter().all(|x|x.is_finite()&&(0.0..=1.0).contains(x))}
fn mix(a:f64,b:f64,t:f64)->f64{a+(b-a)*t}

/// Blend two guides at corresponding normalized arc positions.
pub fn blend_guides(a:&[Vec3],b:&[Vec3],weight:f64,samples:usize)->Result<Vec<Vec3>,String>{
    if !weight.is_finite()||!(0.0..=1.0).contains(&weight){return Err("blend_guides: weight 0..1 required".into());}
    let p=sampled(a,samples)?;let q=sampled(b,samples)?;
    let out:Vec<_>=p.into_iter().zip(q).map(|(a,b)|a*(1.-weight)+b*weight).collect();
    validate(&out)?;Ok(out)
}

/// Curl around the transported guide. Root amplitude is zero; end
/// amplitude grows smoothly. Turns may be negative for opposite handedness.
pub fn curl_guide(path:&[Vec3],radius:f64,turns:f64,samples:usize)->Result<Vec<Vec3>,String>{
    if !radius.is_finite()||!(0.0..=1e6).contains(&radius)||!turns.is_finite()||turns.abs()>64.
        ||turns.abs()*4.>(samples.saturating_sub(1)) as f64{
        return Err("curl_guide: bounded radius/turns and >=4 samples per turn required".into());
    }
    let p=sampled(path,samples)?;
    let f=frames_with_reference(&p,Some((Vec3::X,Vec3::Z)))?;
    let out:Vec<_>=f.iter().enumerate().map(|(i,f)|{
        let t=i as f64/(samples-1) as f64;
        let a=t*turns*std::f64::consts::TAU;
        f.pos+(f.normal*a.cos()+f.binormal*a.sin())*(radius*t*t*(3.-2.*t))
    }).collect();
    validate(&out)?;Ok(out)
}

/// Snap the root to the nearest target triangle. Translate nearby guide
/// points with a compact arc-length fade, leaving the tip unchanged.
/// Offset follows the target face normal, not a collision guarantee.
pub fn project_guide_root(path:&[Vec3],target:&Bvh,max:f64,offset:f64,fade:f64)->Result<Vec<Vec3>,String>{
    validate(path)?;
    if !offset.is_finite()||offset.abs()>1e6||!fade.is_finite()||!(1e-6..=1.0).contains(&fade){
        return Err("project_guide_root: finite offset and fade in (0,1] required".into());
    }
    let h=target.nearest(path[0],max)?.ok_or("project_guide_root: root missed target")?;
    let delta=h.point+h.normal*offset-path[0];
    let total=crate::length(path);
    let mut arc=0.;
    let mut out=Vec::with_capacity(path.len());
    for (i,&p) in path.iter().enumerate(){
        if i>0{arc+=(p-path[i-1]).length();}
        let t=(arc/total/fade).clamp(0.,1.);
        let w=1.-t*t*(3.-2.*t);
        out.push(p+delta*w);
    }
    validate(&out)?;Ok(out)
}

#[derive(Clone,Copy,Debug)]
pub struct StrandOptions{
    /// Full root width and depth in meters.
    pub width:f64,
    pub depth:f64,
    /// Tip cross-section relative to root, strictly positive.
    pub tip_scale:f64,
    pub samples:usize,
    pub sides:usize,
    pub twist_deg:f64,
    pub color:Rgb,
}
impl Default for StrandOptions{
    fn default()->Self{Self{width:0.04,depth:0.015,tip_scale:0.08,samples:12,sides:6,twist_deg:0.,color:[0.22,0.11,0.06]}}
}
impl StrandOptions{
    fn check(self)->Result<(),String>{
        if !self.width.is_finite()||!(1e-6..=1e6).contains(&self.width)||!self.depth.is_finite()
            ||!(1e-6..=1e6).contains(&self.depth)||!self.tip_scale.is_finite()||!(0.001..=1.0).contains(&self.tip_scale)
            ||!(2..=256).contains(&self.samples)||!(3..=32).contains(&self.sides)
            ||!self.twist_deg.is_finite()||self.twist_deg.abs()>3600.||!color_ok(self.color){
            return Err("strand: invalid dimensions, taper, samples, sides, twist or RGB".into());
        }
        Ok(())
    }
}
fn strand_on_samples(path:&[Vec3],o:StrandOptions)->Result<Mesh,String>{
    let profile=Profile::ellipse(1.,1.,o.sides)?;
    let scales=(0..path.len()).map(|i|{
        let t=i as f64/(path.len()-1) as f64;
        let k=mix(1.,o.tip_scale,t*t*(3.-2.*t));
        [o.width*0.5*k,o.depth*0.5*k]
    }).collect();
    let m=sweep(path,&SweepSpec{profile:&profile,end_profile:None,scale:scales,
        twist_deg:o.twist_deg,caps:true,reference:Some((Vec3::X,Vec3::Z))},o.color)?.mesh;
    validate_vertex_links(&m)?;
    Ok(m)
}
/// Closed tapered elliptical strand.
pub fn hair_lock(path:&[Vec3],o:StrandOptions)->Result<Mesh,String>{
    o.check()?;strand_on_samples(&sampled(path,o.samples)?,o)
}
/// Open two-vertex-per-section ribbon, for inexpensive stylized strands.
/// Width is full width, depth and sides are ignored; no backface duplication.
pub fn hair_ribbon(path:&[Vec3],o:StrandOptions)->Result<Mesh,String>{
    o.check()?;
    let p=sampled(path,o.samples)?;
    let frames=frames_with_reference(&p,Some((Vec3::X,Vec3::Z)))?;
    let mut v=Vec::with_capacity(2*o.samples);
    let mut f=Vec::with_capacity(2*(o.samples-1));
    for (i,s) in frames.iter().enumerate(){
        let t=i as f64/(o.samples-1) as f64;
        let w=o.width*0.5*mix(1.,o.tip_scale,t*t*(3.-2.*t));
        let a=(o.twist_deg*t).to_radians();
        let u=s.normal*a.cos()+s.binormal*a.sin();
        v.extend([s.pos-u*w,s.pos+u*w]);
        if i>0{
            let k=(i*2) as u32;
            f.extend([[k-2,k-1,k+1],[k-2,k+1,k]]);
        }
    }
    let m=Mesh::new(v,f,o.color);
    validate_vertex_links(&m)?;
    Ok(m)
}
#[derive(Clone,Copy,Debug)]
pub struct BundleOptions{
    pub count:usize,
    /// Root centers distributed over a disk of this radius.
    pub spread:f64,
    /// Relative center spread at the tip (0 = all tips converge).
    pub tip_spread:f64,
    pub seed:u64,
    pub max_triangles:usize,
    pub strand:StrandOptions,
}
impl Default for BundleOptions{
    fn default()->Self{Self{count:12,spread:0.05,tip_spread:0.15,seed:0,max_triangles:100_000,strand:StrandOptions::default()}}
}
impl BundleOptions{
    fn check(self)->Result<(),String>{
        self.strand.check()?;
        if !(1..=512).contains(&self.count)||!self.spread.is_finite()||!(0.0..=1e6).contains(&self.spread)
            ||!self.tip_spread.is_finite()||!(0.0..=2.0).contains(&self.tip_spread)
            ||!(1..=250_000).contains(&self.max_triangles){
            return Err("strand bundle: invalid count, spread or budget".into());
        }
        Ok(())
    }
}
/// Deterministic golden-angle root disk and transported clumping field.
/// Individual guides can be projected or edited before meshing.
pub fn strand_guides(path:&[Vec3],o:BundleOptions)->Result<Vec<Vec<Vec3>>,String>{
    o.check()?;
    let p=sampled(path,o.strand.samples)?;
    let frames=frames_with_reference(&p,Some((Vec3::X,Vec3::Z)))?;
    let phase=(o.seed.wrapping_mul(0x9E3779B97F4A7C15)>>11) as f64/(1u64<<53) as f64*std::f64::consts::TAU;
    let golden=std::f64::consts::PI*(3.-5.0f64.sqrt());
    let mut guides=Vec::with_capacity(o.count);
    for i in 0..o.count{
        let radius=if o.count==1{0.}else{o.spread*((i as f64+0.5)/o.count as f64).sqrt()};
        let a=phase+i as f64*golden;
        let (x,y)=(a.cos()*radius,a.sin()*radius);
        let p:Vec<_>=frames.iter().enumerate().map(|(j,f)|{
            let t=j as f64/(frames.len()-1) as f64;
            f.pos+(f.normal*x+f.binormal*y)*mix(1.,o.tip_spread,t*t*(3.-2.*t))
        }).collect();
        validate(&p)?;guides.push(p);
    }
    Ok(guides)
}
/// Closed geometry per strand. No inter-strand collision or fusion.
/// Exact triangle budget checked before generating any geometry.
pub fn hair_bundle(path:&[Vec3],o:BundleOptions)->Result<Mesh,String>{
    o.check()?;
    let count=o.count*o.strand.sides*o.strand.samples*2;
    if count>o.max_triangles{return Err(format!("hair_bundle: {count} triangles exceed budget {}",o.max_triangles));}
    let guides=strand_guides(path,o)?;
    let mut parts=Vec::with_capacity(guides.len());
    for (i,p) in guides.iter().enumerate(){
        parts.push(strand_on_samples(p,o.strand)?.named(&format!("strand_{i:03}")).shade_smooth());
    }
    Ok(Mesh::join(parts.iter()))
}

#[cfg(test)]
mod tests{
    use super::*;
    use geomeshy_mesh::prims;
    fn guide()->[Vec3;3]{[Vec3::ZERO,Vec3::Y*0.5,Vec3::new(0.1,1.,0.)]}
    #[test]
    fn strand_and_ribbon_have_predictable_triangle_counts(){
        let o=StrandOptions{samples:8,sides:6,..Default::default()};
        let m=hair_lock(&guide(),o).unwrap();
        assert_eq!(m.f.len(),96);assert!(m.boundary_loops().unwrap().is_empty());
        let r=hair_ribbon(&guide(),o).unwrap();
        assert_eq!(r.f.len(),14);assert_eq!(r.boundary_loops().unwrap().len(),1);
    }
    #[test]
    fn bundles_are_seeded_and_bounded(){
        let o=BundleOptions{count:5,strand:StrandOptions{samples:8,sides:5,..Default::default()},..Default::default()};
        let a=hair_bundle(&guide(),o).unwrap();
        assert_eq!(a.f.len(),400);assert_eq!(a.grp().len(),5);
        assert_eq!(a.v,hair_bundle(&guide(),o).unwrap().v);
        assert_ne!(a.v,hair_bundle(&guide(),BundleOptions{seed:1,..o}).unwrap().v);
        assert!(hair_bundle(&guide(),BundleOptions{max_triangles:399,..o}).is_err());
    }
    #[test]
    fn guide_blend_curl_and_projection_preserve_endpoints(){
        let a=[Vec3::ZERO,Vec3::Y];let b=[Vec3::X,Vec3::X+Vec3::Y];
        let p=blend_guides(&a,&b,0.5,8).unwrap();
        assert_eq!(p[0],Vec3::X*0.5);
        let c=curl_guide(&a,0.1,2.,32).unwrap();
        assert_eq!(c[0],Vec3::ZERO);assert!((c[31]-Vec3::Y).length()>0.09);
        let index=Bvh::new(&prims::box_(1.,1.,1.,[0.5;3])).unwrap();
        let p=[Vec3::new(0.1,0.8,0.1),Vec3::new(0.1,1.,0.1),Vec3::new(0.1,1.4,0.1)];
        let q=project_guide_root(&p,&index,1.,0.02,0.5).unwrap();
        assert!((q[0].y-0.52).abs()<1e-12);assert_eq!(q[2],p[2]);
    }
}
