//! Index-preserving graph scale-space detail editing and masked inpainting.
//! A scale is measured in diffusion passes, not physical distance or LOD.
use super::{Mesh,Vec3,Topology,RefineOptions,RefineMask,advance,finite};
use crate::weld::validate_vertex_links;
use std::collections::VecDeque;

fn check_mask(m:&Mesh,mask:Option<&RefineMask>)->Result<(),String>{
    if mask.is_some_and(|x|!x.matches(m)){return Err("refinement: mask rest geometry mismatch".into());}
    Ok(())
}
fn weight(mask:Option<&RefineMask>,i:usize)->f64{mask.map_or(1.,|m|m.weights()[i])}
fn mean(v:&[Vec3],neighbors:&[usize],fallback:Vec3)->Vec3{
    if neighbors.is_empty(){fallback}else{
        neighbors.iter().fold(Vec3::ZERO,|a,&j|a+v[j])/neighbors.len() as f64
    }
}
/// Bounded Jacobi diffusion with a fixed input boundary. The geometry
/// is not validated at intermediate scale-space levels, since they are
/// displacement signals, not meshes exposed to the caller.
fn diffusion(v:&[Vec3],top:&Topology,steps:usize)->Vec<Vec3>{
    let mut a=v.to_vec();let mut b=a.clone();
    for _ in 0..steps{
        for i in 0..a.len(){
            b[i]=if top.locked[i]{a[i]}else{a[i]*0.5+mean(&a,&top.adj[i],a[i])*0.5};
        }
        std::mem::swap(&mut a,&mut b);
    }
    a
}
#[derive(Clone,Copy,Debug)]
pub struct DetailBand{
    /// Cumulative number of diffusion iterations at the coarser level.
    pub passes:usize,
    /// 0 removes the band, 1 preserves it, 2 enhances it.
    pub gain:f64,
}
#[derive(Clone,Copy,Debug)]
pub struct DetailEnergy{
    pub passes:usize,
    pub rms:f64,
    pub maximum:f64,
}
fn bands(m:&Mesh,spec:&[DetailBand],o:&RefineOptions)->Result<(),String>{
    o.check(m)?;
    if spec.is_empty()||spec.len()>8||spec[0].passes==0
        ||spec.windows(2).any(|w|w[0].passes>=w[1].passes)
        ||spec.iter().any(|b|b.passes>128||!b.gain.is_finite()||!(0.0..=2.0).contains(&b.gain))
        ||m.f.len().saturating_mul(spec.last().unwrap().passes)>8_000_000{
        return Err("multiscale: 1..8 increasing diffusion levels (1..128), gains 0..2 and work budget required".into());
    }
    Ok(())
}
impl Mesh{
    /// Measure RMS and max displacement of each difference-of-diffusions
    /// band on the original mesh. Locked vertices are excluded.
    pub fn detail_energy(&self,spec:&[DetailBand],o:&RefineOptions)->Result<Vec<DetailEnergy>,String>{
        bands(self,spec,o)?;
        let top=Topology::new(self,o)?;
        let mut previous=self.v.clone();let mut passes=0;let mut out=Vec::new();
        for b in spec{
            let coarse=diffusion(&previous,&top,b.passes-passes);
            let mut sum=0.;let mut max=0.0f64;let mut n=0;
            for i in 0..coarse.len(){
                if top.locked[i]{continue;}
                let l=(previous[i]-coarse[i]).length();
                sum+=l*l;max=max.max(l);n+=1;
            }
            out.push(DetailEnergy{passes:b.passes,rms:(sum/(n as f64).max(1.)).sqrt(),maximum:max});
            previous=coarse;passes=b.passes;
        }
        Ok(out)
    }
    /// Edit scale-space detail bands while retaining the coarsest shape.
    /// The identity gain vector is exactly a no-op. The mask selects
    /// which vertices move; scale-space neighborhoods can include healthy
    /// neighbors outside the mask. No remeshing or attribute transfer.
    pub fn multiscale_polish(&self,spec:&[DetailBand],mask:Option<&RefineMask>,normal_only:bool,o:&RefineOptions)->Result<Mesh,String>{
        bands(self,spec,o)?;check_mask(self,mask)?;
        let top=Topology::new(self,o)?;
        let mut previous=self.v.clone();let mut passes=0;
        let mut delta=vec![Vec3::ZERO;self.v.len()];
        for b in spec{
            let coarse=diffusion(&previous,&top,b.passes-passes);
            for i in 0..delta.len(){delta[i]+=(previous[i]-coarse[i])*(b.gain-1.);}
            previous=coarse;passes=b.passes;
        }
        if normal_only{
            for (d,n) in delta.iter_mut().zip(top.normals(self)){*d=n*d.dot(n);}
        }
        for (i,d) in delta.iter_mut().enumerate(){*d=*d*weight(mask,i);}
        fit_target(self,&top,&delta,o)
    }
    /// Inpaint damaged positions using harmonic interpolation of the
    /// healthy boundary and optional screening toward original positions.
    /// Existing triangles only: no new holes are filled, no missing
    /// anatomical structure is inferred. Mask weights >= 1e-12 are unknown.
    /// A component without healthy anchors is rejected even if screened.
    pub fn repair_patch(&self,mask:&RefineMask,solve_steps:usize,screen:f64,o:&RefineOptions)->Result<Mesh,String>{
        o.check(self)?;check_mask(self,Some(mask))?;
        if !(1..=256).contains(&solve_steps)||!screen.is_finite()||!(0.0..=10.).contains(&screen)
            ||self.f.len().saturating_mul(solve_steps)>12_000_000{
            return Err("repair_patch: 1..256 solve steps, screen 0..10 and work budget required".into());
        }
        let top=Topology::new(self,o)?;
        let free:Vec<_>=(0..self.v.len()).map(|i|!top.locked[i]&&mask.weights()[i]>1e-12).collect();
        // Each connected unknown region must touch an unchanged vertex.
        let mut seen=vec![false;free.len()];
        for i in 0..free.len(){
            if !free[i]||seen[i]{continue;}
            let mut q=VecDeque::from([i]);seen[i]=true;let mut anchored=false;
            while let Some(v)=q.pop_front(){
                for &j in &top.adj[v]{
                    if !free[j]{anchored=true;}
                    else if !seen[j]{seen[j]=true;q.push_back(j);}
                }
            }
            if !anchored{return Err("repair_patch: damaged region has no healthy boundary anchors".into());}
        }
        let mut v=self.v.clone();let mut next=v.clone();
        for _ in 0..solve_steps{
            for i in 0..v.len(){
                if !free[i]{continue;}
                let w=mask.weights()[i];
                let anchor=screen+(1.-w)/w.max(1e-12);
                let average=mean(&v,&top.adj[i],v[i]);
                // Under-relaxation for stable propagation on alternating grids.
                next[i]=v[i]*0.25+(average+self.v[i]*anchor)*(0.75/(1.+anchor));
            }
            std::mem::swap(&mut v,&mut next);
        }
        let delta:Vec<_>=v.iter().zip(&self.v).map(|(&a,&b)|a-b).collect();
        fit_target(self,&top,&delta,o)
    }
    /// Restore selected positions from an explicitly supplied reference.
    /// Matching topology, not nearest-neighbor correspondence, is required.
    pub fn restore_patch(&self,reference:&Mesh,mask:&RefineMask,o:&RefineOptions)->Result<Mesh,String>{
        o.check(self)?;o.check(reference)?;check_mask(self,Some(mask))?;
        if self.f!=reference.f||self.v.len()!=reference.v.len(){
            return Err("restore_patch: matching indexed reference topology required".into());
        }
        let top=Topology::new(self,o)?;
        let delta:Vec<_>=self.v.iter().zip(&reference.v).zip(mask.weights())
            .map(|((&a,&b),&w)|(b-a)*w).collect();
        fit_target(self,&top,&delta,o)
    }
}
/// Approach a fixed displacement target with bounded steps. Strength
/// controls per-iteration convergence; the target is not accumulated.
fn fit_target(rest:&Mesh,top:&Topology,delta:&[Vec3],o:&RefineOptions)->Result<Mesh,String>{
    if delta.iter().any(|&d|!finite(d)){return Err("refinement: nonfinite target displacement".into());}
    let mut out=rest.clone();
    for _ in 0..o.iterations{
        let step:Vec<_>=delta.iter().enumerate().map(|(i,&d)|{
            if top.locked[i]{Vec3::ZERO}else{(rest.v[i]+d-out.v[i])*o.strength}
        }).collect();
        out=advance(&out,rest,top,&step,o)?;
    }
    validate_vertex_links(&out)?;Ok(out)
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::prims;
    fn fan(z:f64)->Mesh{
        Mesh::new(vec![Vec3::new(-1.,-1.,0.),Vec3::new(1.,-1.,0.),Vec3::new(1.,1.,0.),
            Vec3::new(-1.,1.,0.),Vec3::new(0.,0.,z)],vec![[0,1,4],[1,2,4],[2,3,4],[3,0,4]],[0.5;3])
    }
    fn opts()->RefineOptions{RefineOptions{feature_angle:180.,iterations:8,strength:0.6,..Default::default()}}
    #[test]
    fn identity_and_band_energy(){
        let m=fan(0.2);let o=opts();
        let b=[DetailBand{passes:1,gain:1.},DetailBand{passes:4,gain:1.}];
        assert_eq!(m.multiscale_polish(&b,None,false,&o).unwrap().v,m.v);
        let e=m.detail_energy(&b,&o).unwrap();
        assert!((e[0].rms-0.1).abs()<1e-12);
        assert!(e[1].maximum>0.);
        let n=m.multiscale_polish(&[DetailBand{passes:4,gain:0.}],None,true,&o).unwrap();
        assert!(n.v[4].z<0.03);assert_eq!(n.f,m.f);assert_eq!(&n.v[..4],&m.v[..4]);
    }
    #[test]
    fn repair_and_restore_preserve_unmasked_boundary(){
        let m=fan(0.2);let o=opts();
        let mask=RefineMask::new(&m,vec![0.,0.,0.,0.,1.]).unwrap();
        let n=m.repair_patch(&mask,32,0.,&o).unwrap();
        assert!(n.v[4].z<0.01);assert_eq!(&n.v[..4],&m.v[..4]);assert_eq!(n.f,m.f);
        let target=fan(0.05);
        let n=m.restore_patch(&target,&mask,&o).unwrap();
        assert!((n.v[4].z-0.05).abs()<0.001);
        assert!(m.restore_patch(&prims::box_(1.,1.,1.,[0.5;3]),&mask,&o).is_err());
    }
    #[test]
    fn repair_rejects_unanchored_closed_component(){
        let m=prims::icosphere(1.,2,[0.5;3]);
        let mask=RefineMask::new(&m,vec![1.;m.v.len()]).unwrap();
        assert!(m.repair_patch(&mask,32,0.,&opts()).is_err());
    }
    #[test]
    fn band_validation_and_displacement_cap(){
        let m=fan(0.2);
        let o=RefineOptions{max_displacement:0.02,..opts()};
        let n=m.multiscale_polish(&[DetailBand{passes:8,gain:0.}],None,false,&o).unwrap();
        assert!((n.v[4]-m.v[4]).length()<=0.020000001);
        assert!(m.detail_energy(&[DetailBand{passes:0,gain:1.}],&o).is_err());
    }
}
