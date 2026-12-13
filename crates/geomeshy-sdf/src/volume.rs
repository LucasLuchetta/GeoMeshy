//! Sampled mesh booleans and volumetric reconstruction.
//! This is approximate SDF CSG, not exact triangle-mesh CSG.
use geomeshy_core::{Vec3,Rgb};
use geomeshy_mesh::{Mesh,DEFAULT_COLOR,spatial::{Bvh,SolidIndex}};
use crate::{Sdf,VolumeGrid,smin};

/// Convert a simple closed indexed triangle surface to an implicit field.
/// Numerical classification failures return NaN; use VolumeGrid to detect
/// them rather than the legacy unchecked polygonizer.
pub fn mesh_to_sdf(m:&Mesh)->Result<Sdf,String>{
    let index=SolidIndex::new(m)?;
    Ok(Sdf::new(move|p|index.signed_distance(p).unwrap_or(f64::NAN)))
}
/// Unsigned surface distance, also valid for open triangle soups.
pub fn mesh_to_udf(m:&Mesh)->Result<Sdf,String>{
    let index=Bvh::new(m)?;
    Ok(Sdf::new(move|p|index.unsigned_distance(p).unwrap_or(f64::NAN)))
}

#[derive(Clone,Copy,Debug)]
pub struct VolumeOptions{
    pub res:f64,
    pub color:Rgb,
    pub max_triangles:usize,
}
impl Default for VolumeOptions{
    fn default()->Self{Self{res:0.025,color:DEFAULT_COLOR,max_triangles:250_000}}
}
impl VolumeOptions{
    fn check(self)->Result<(),String>{
        if !self.res.is_finite()||!(1e-6..=1e9).contains(&self.res)
            ||self.color.iter().any(|&v|!v.is_finite()||!(0.0..=1.0).contains(&v))
            ||!(1..=500_000).contains(&self.max_triangles){
            return Err("mesh volume: valid res, RGB and triangle limit 1..500k required".into());
        }
        Ok(())
    }
}
#[derive(Clone,Copy,Debug)]
pub enum BooleanOp{Union,Difference,Intersection,SmoothUnion(f64)}
fn pair(f:Sdf,g:Sdf,op:BooleanOp)->Sdf{
    Sdf::new(move|p|{
        let (a,b)=(f.eval(p),g.eval(p));
        if !a.is_finite()||!b.is_finite(){return f64::NAN;}
        match op{
            BooleanOp::Union=>a.min(b),
            BooleanOp::Difference=>a.max(-b),
            BooleanOp::Intersection=>a.max(b),
            BooleanOp::SmoothUnion(k)=>smin(a,b,k),
        }
    })
}
fn expand(bounds:(Vec3,Vec3),amount:f64)->(Vec3,Vec3){
    let p=Vec3::new(amount,amount,amount);
    (bounds.0-p,bounds.1+p)
}
fn extract(f:&Sdf,bounds:(Vec3,Vec3),extent:f64,o:VolumeOptions)->Result<Mesh,String>{
    o.check()?;
    // Noninteger padding reduces exact grid/plane coincidences.
    let (lo,hi)=expand(bounds,extent.max(0.)+3.371*o.res);
    VolumeGrid::sample(f,lo,hi,o.res)?.extract(0.,o.color,o.max_triangles)
}
fn solid_field(m:&Mesh)->Result<(Sdf,(Vec3,Vec3)),String>{
    let index=SolidIndex::new(m)?;
    let b=index.bounds();
    Ok((Sdf::new(move|p|index.signed_distance(p).unwrap_or(f64::NAN)),b))
}
/// Boolean of two independently valid closed meshes. Empty intersection
/// and complete subtraction are valid empty results. Source topology,
/// colors, UVs, skin weights and layer identity are not preserved.
pub fn mesh_boolean(a:&Mesh,b:&Mesh,op:BooleanOp,o:VolumeOptions)->Result<Mesh,String>{
    o.check()?;
    let blend=match op{
        BooleanOp::SmoothUnion(k) if k.is_finite()&&k>0.&&k<=1e9=>k,
        BooleanOp::SmoothUnion(_)=>return Err("mesh_smooth_union: positive finite blend radius required".into()),
        _=>0.,
    };
    let (f,ab)=solid_field(a)?;
    let (g,bb)=solid_field(b)?;
    let bounds=match op{
        BooleanOp::Difference=>ab,
        BooleanOp::Intersection=>{
            let lo=ab.0.max(bb.0);let hi=ab.1.min(bb.1);
            if (hi-lo).to_array().iter().any(|&v|v<=0.){return Ok(Mesh::default());}
            (lo,hi)
        }
        _=>(ab.0.min(bb.0),ab.1.max(bb.1)),
    };
    extract(&pair(f,g,op),bounds,blend,o)
}
/// Reconstruct a closed mesh on a new regular lattice.
pub fn voxel_remesh(m:&Mesh,o:VolumeOptions)->Result<Mesh,String>{mesh_offset(m,0.,o)}
/// Positive expands, negative erodes. Can remove thin features or entire
/// components. Distances refer to the original closed triangle surface.
pub fn mesh_offset(m:&Mesh,amount:f64,o:VolumeOptions)->Result<Mesh,String>{
    o.check()?;
    if !amount.is_finite()||amount.abs()>1e9{return Err("mesh_offset: invalid offset".into());}
    let (f,b)=solid_field(m)?;
    let f=Sdf::new(move|p|f.eval(p)-amount);
    extract(&f,b,amount,o)
}
/// Asymmetric closed-surface shell, retaining material in
/// [-inner, outer] signed-distance interval around the source.
/// At least two grid steps of nominal thickness are required.
pub fn mesh_shell(m:&Mesh,inner:f64,outer:f64,o:VolumeOptions)->Result<Mesh,String>{
    o.check()?;
    if !inner.is_finite()||!outer.is_finite()||inner<0.||outer<0.
        ||inner.max(outer)>1e9||inner+outer<2.*o.res{
        return Err("mesh_shell: nonnegative offsets and total thickness >= 2 * res required".into());
    }
    let (f,b)=solid_field(m)?;
    let f=Sdf::new(move|p|{
        let d=f.eval(p);
        if !d.is_finite(){f64::NAN}else{(d-outer).max(-d-inner)}
    });
    extract(&f,b,outer,o)
}
/// Closed rounded envelope of an open or closed surface using unsigned
/// distance. Thickness is full diameter; the envelope extends equally
/// on both sides. Close surfaces can fuse and small holes can disappear.
pub fn mesh_thicken(m:&Mesh,thickness:f64,o:VolumeOptions)->Result<Mesh,String>{
    o.check()?;
    if !thickness.is_finite()||thickness<2.*o.res||thickness>1e9{
        return Err("mesh_thicken: thickness >= 2 * res required".into());
    }
    let index=Bvh::new(m)?;
    let b=index.bounds();
    let half=thickness*0.5;
    let f=Sdf::new(move|p|index.unsigned_distance(p).unwrap_or(f64::NAN)-half);
    extract(&f,b,half,o)
}

/// Boolean of many independent closed volumes; unlike parity on a single
/// concatenated mesh, overlapping inputs become union rather than XOR.
pub fn mesh_union_many(meshes:&[Mesh],blend:f64,o:VolumeOptions)->Result<Mesh,String>{
    o.check()?;
    if meshes.is_empty()||meshes.len()>16||!blend.is_finite()||!(0.0..=1e9).contains(&blend){
        return Err("mesh_union_many: 1..16 meshes and nonnegative blend required".into());
    }
    if meshes.iter().map(|m|m.f.len()).sum::<usize>()>500_000{return Err("mesh_union_many: total triangle budget exceeded".into());}
    let mut fs=Vec::new();let mut bounds:Option<(Vec3,Vec3)>=None;
    for m in meshes{
        let (f,b)=solid_field(m)?;
        bounds=Some(bounds.map_or(b,|a|(a.0.min(b.0),a.1.max(b.1))));
        fs.push(f);
    }
    // A sequential smooth minimum can accumulate expansion, so pad
    // conservatively by blend * number of combinations.
    let extent=blend*(fs.len()-1) as f64;
    let f=Sdf::new(move|p|{
        let mut d=fs[0].eval(p);
        for g in &fs[1..]{
            let e=g.eval(p);
            if !d.is_finite()||!e.is_finite(){return f64::NAN;}
            d=if blend==0.{d.min(e)}else{smin(d,e,blend)};
        }
        d
    });
    extract(&f,bounds.unwrap(),extent,o)
}
#[cfg(test)]
mod tests{
    use super::*;
    use geomeshy_mesh::prims;
    fn opts()->VolumeOptions{VolumeOptions{res:0.08,..Default::default()}}
    #[test]
    fn overlapping_cube_boolean_volumes(){
        let a=prims::box_(1.,1.,1.,[0.5;3]);
        let b=a.move_by(0.5,0.,0.);
        for (op,expected) in [(BooleanOp::Union,1.5),(BooleanOp::Difference,0.5),(BooleanOp::Intersection,0.5)]{
            let m=mesh_boolean(&a,&b,op,opts()).unwrap();
            assert!(m.boundary_loops().unwrap().is_empty());
            assert!((m.volume()-expected).abs()<0.13,"volume {}",m.volume());
        }
        let far=b.move_by(3.,0.,0.);
        assert!(mesh_boolean(&a,&far,BooleanOp::Intersection,opts()).unwrap().f.is_empty());
        assert!(mesh_boolean(&a,&a,BooleanOp::Difference,opts()).unwrap().f.is_empty());
    }
    #[test]
    fn offsets_and_shells_change_volume(){
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        let a=mesh_offset(&m,0.15,opts()).unwrap();
        let b=mesh_offset(&m,-0.15,opts()).unwrap();
        assert!(a.volume()>1.4);assert!(b.volume()<0.6);
        let s=mesh_shell(&m,0.16,0.0,opts()).unwrap();
        assert!(s.volume()>0.4&&s.volume()<1.);
        assert!(s.boundary_loops().unwrap().is_empty());
        assert!(mesh_shell(&m,0.01,0.01,opts()).is_err());
    }
    #[test]
    fn open_surface_thickening_is_closed(){
        let panel=prims::box_(1.,1.,1.,[0.5;3]).select_facing(Vec3::Y,1.).unwrap();
        assert!(mesh_to_sdf(&panel).is_err());
        let f=mesh_to_udf(&panel).unwrap();
        assert!((f.eval(Vec3::ZERO)-0.5).abs()<1e-12);
        let m=mesh_thicken(&panel,0.24,opts()).unwrap();
        assert!(m.boundary_loops().unwrap().is_empty());
        assert!(m.volume()>0.18);
    }
    #[test]
    fn multi_union_and_smooth_union_are_solid(){
        let a=prims::box_(0.7,0.7,0.7,[0.5;3]);
        let b=a.move_by(0.3,0.,0.);
        let c=a.move_by(-0.3,0.,0.);
        let m=mesh_union_many(&[a.clone(),b.clone(),c],0.,opts()).unwrap();
        assert!(m.volume()>0.45);
        let u=mesh_boolean(&a,&b,BooleanOp::Union,opts()).unwrap();
        let s=mesh_boolean(&a,&b,BooleanOp::SmoothUnion(0.2),opts()).unwrap();
        assert!(s.volume()>u.volume());
    }
}
