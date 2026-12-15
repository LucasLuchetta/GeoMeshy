//! Local, rest-screened continuity optimization with fixed topology.
//! Candidate steps are scored on weighted dihedral energy and audited
//! against the original faces. Optional nonadjacent triangle contact guard.
use super::{Mesh,Vec3,Topology,RefineOptions,RefineMask,normal,advance,finite};
use crate::deform::checked_positions;
use std::collections::BTreeSet;

#[derive(Clone,Copy,Debug)]
pub struct ContinuityOptions{
    /// Fraction of normal displacement; 0 = tangential redistribution.
    pub normal_fraction:f64,
    /// Rest-position spring strength relative to Laplacian step.
    pub rest_screen:f64,
    /// Reject any newly detected nonadjacent face pair.
    pub guard_contacts:bool,
    pub contact_tolerance:f64,
}
impl Default for ContinuityOptions{
    fn default()->Self{Self{normal_fraction:0.65,rest_screen:0.12,
        guard_contacts:true,contact_tolerance:1e-9}}
}
#[derive(Clone,Debug)]
pub struct ContinuityReport{
    pub mesh:Mesh,
    pub accepted_steps:usize,
    pub rejected_trials:usize,
    pub active_vertices:usize,
    pub energy_before:f64,
    pub energy_after:f64,
    pub max_displacement:f64,
    pub contacts_before:Option<usize>,
    pub contacts_after:Option<usize>,
}
fn smooth01(x:f64)->f64{let x=x.clamp(0.,1.);x*x*(3.-2.*x)}
impl Mesh{
    /// A flat inner region and C1 smooth falloff. Union by maximum,
    /// never add overlapping weights. Spatial rather than geodesic.
    pub fn landmark_distance_mask(&self,centers:&[Vec3],inner:f64,outer:f64)
        ->Result<RefineMask,String>{
        if centers.is_empty()||centers.len()>64||centers.iter().any(|&p|!finite(p))
            ||!inner.is_finite()||!outer.is_finite()||inner<0.||outer<=inner
            ||outer>1e9||self.v.len().saturating_mul(centers.len())>8_000_000{
            return Err("landmark mask: 1..64 finite centers, 0 <= inner < outer, bounded work required".into());
        }
        RefineMask::new(self,self.v.iter().map(|&p|{
            centers.iter().map(|&c|1.-smooth01(((p-c).length()-inner)/(outer-inner)))
                .fold(0.,f64::max)
        }).collect())
    }
}
type WeightedEdge=(usize,usize,f64);
fn energy(m:&Mesh,edges:&[WeightedEdge],total:f64)->f64{
    let ns:Vec<_>=(0..m.f.len()).map(|i|normal(m.face_cross(i))).collect();
    edges.iter().map(|&(a,b,w)|w*(1.-ns[a].dot(ns[b]).clamp(-1.,1.)))
        .sum::<f64>()/total.max(1e-30)
}
fn contacts(m:&Mesh,tol:f64)->Result<BTreeSet<(usize,usize)>,String>{
    let q=m.self_intersections(tol,50_000)?;
    if q.truncated{return Err("continuity: contact scan truncated".into());}
    Ok(q.pairs.into_iter().map(|p|(p.first,p.second)).collect())
}
impl Mesh{
    /// Optimize local normal continuity with a soft positional spring.
    /// Fixed vertices, colors, groups and original indices are preserved.
    /// No new triangle-contact pairs are allowed when the guard is on.
    /// This is a bounded heuristic, not a global collision/energy solver.
    pub fn constrained_joint_fairing(&self,mask:&RefineMask,anchors:&[usize],
        cfg:ContinuityOptions,o:&RefineOptions)->Result<ContinuityReport,String>{
        o.check(self)?;
        if !mask.matches(self)||anchors.len()>self.v.len()||anchors.iter().any(|&i|i>=self.v.len())
            ||!cfg.normal_fraction.is_finite()||!(0.0..=1.).contains(&cfg.normal_fraction)
            ||!cfg.rest_screen.is_finite()||!(0.0..=2.).contains(&cfg.rest_screen)
            ||!cfg.contact_tolerance.is_finite()||!(0.0..=0.01).contains(&cfg.contact_tolerance)
            ||o.max_displacement<=0.||o.iterations>16
            ||(cfg.guard_contacts&&(self.f.len()>20_000||o.iterations>8)){
            return Err("continuity: matching mask, valid anchors/options, positive displacement cap, bounded passes required".into());
        }
        let mut top=Topology::new(self,o)?;
        for &i in anchors{top.locked[i]=true;}
        let weights:Vec<_>=mask.weights().iter().enumerate()
            .map(|(i,&w)|if top.locked[i]{0.}else{w}).collect();
        let active=weights.iter().filter(|&&w|w>0.).count();
        // Use fixed rest edge weights so moving the sampling population
        // cannot make the objective appear to improve.
        let edges:Vec<WeightedEdge>=top.edges.iter().filter_map(|(&(a,b),fs)|{
            if fs.len()!=2{return None;}
            let w=weights[a].max(weights[b])*(self.v[a]-self.v[b]).length();
            (w>0.).then_some((fs[0],fs[1],w))
        }).collect();
        let total=edges.iter().map(|e|e.2).sum::<f64>();
        let before=energy(self,&edges,total);
        let mut score=before;
        let mut out=self.clone();
        let mut pairs=if cfg.guard_contacts{Some(contacts(self,cfg.contact_tolerance)?)}else{None};
        let contacts_before=pairs.as_ref().map(BTreeSet::len);
        let(mut accepted,mut rejected)=(0,0);
        for _ in 0..o.iterations{
            if active==0||o.strength==0.{break;}
            let normals=top.normals(&out);
            let delta:Vec<_>=(0..out.v.len()).map(|i|{
                if weights[i]==0.{return Vec3::ZERO;}
                let n=normals[i];
                let lap=top.cotangent_delta(&out,i);
                let d=lap-n*(lap.dot(n)*(1.-cfg.normal_fraction));
                let spring=(self.v[i]-out.v[i])*cfg.rest_screen;
                (d+spring)*(weights[i]*o.strength)
            }).collect();
            if delta.iter().all(|d|d.length()<1e-12){break;}
            let mut next=None;
            for trial in 0..6{
                let scaled:Vec<_>=delta.iter().map(|&d|d*0.5f64.powi(trial)).collect();
                let Ok(m)=advance(&out,self,&top,&scaled,o)else{rejected+=1;continue;};
                if checked_positions(self,m.v.clone()).is_err(){rejected+=1;continue;}
                let e=energy(&m,&edges,total);
                // Never accept an increased measured bending energy.
                if e>score+1e-12{rejected+=1;continue;}
                let p=if let Some(previous)=&pairs{
                    let p=contacts(&m,cfg.contact_tolerance)?;
                    if !p.is_subset(previous){rejected+=1;continue;}
                    Some(p)
                }else{None};
                if e>=score-1e-12&&p.as_ref().map(BTreeSet::len)==pairs.as_ref().map(BTreeSet::len){
                    rejected+=1;continue;
                }
                next=Some((m,e,p));break;
            }
            match next{
                Some((m,e,p))=>{out=m;score=e;pairs=p;accepted+=1;}
                None=>break,
            }
        }
        crate::weld::validate_vertex_links(&out)?;
        let max_displacement=out.v.iter().zip(&self.v).map(|(&a,&b)|(a-b).length()).fold(0.,f64::max);
        Ok(ContinuityReport{mesh:out,accepted_steps:accepted,rejected_trials:rejected,
            active_vertices:active,energy_before:before,energy_after:score,max_displacement,
            contacts_before,contacts_after:pairs.as_ref().map(BTreeSet::len)})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn fan()->Mesh{
        Mesh::new(vec![Vec3::new(-1.,-1.,0.),Vec3::new(1.,-1.,0.),Vec3::new(1.,1.,0.),
            Vec3::new(-1.,1.,0.),Vec3::new(0.,0.,0.25)],vec![[0,1,4],[1,2,4],[2,3,4],[3,0,4]],[0.5;3])
    }
    fn opts()->RefineOptions{RefineOptions{iterations:6,strength:0.5,feature_angle:180.,
        max_displacement:0.1,..Default::default()}}
    #[test]
    fn local_bending_decreases_and_boundary_is_exact(){
        let m=fan();let mask=m.landmark_distance_mask(&[m.v[4]],0.1,0.5).unwrap();
        let r=m.constrained_joint_fairing(&mask,&[],ContinuityOptions::default(),&opts()).unwrap();
        assert!(r.accepted_steps>0&&r.energy_after<r.energy_before);
        assert!(r.mesh.v[4].z<m.v[4].z);
        assert_eq!(&r.mesh.v[..4],&m.v[..4]);assert_eq!(r.mesh.f,m.f);assert_eq!(r.mesh.c,m.c);
        assert!(r.max_displacement<=0.100000001);
        assert_eq!(r.contacts_after,Some(0));
    }
    #[test]
    fn anchors_and_stale_masks_are_respected(){
        let m=fan();let mask=m.landmark_distance_mask(&[m.v[4]],0.1,0.5).unwrap();
        let r=m.constrained_joint_fairing(&mask,&[4],ContinuityOptions::default(),&opts()).unwrap();
        assert_eq!(r.mesh.v,m.v);assert_eq!(r.accepted_steps,0);
        assert!(m.constrained_joint_fairing(&mask,&[5],ContinuityOptions::default(),&opts()).is_err());
        assert!(m.move_by(0.,1.,0.).constrained_joint_fairing(&mask,&[],ContinuityOptions::default(),&opts()).is_err());
        assert!(m.landmark_distance_mask(&[Vec3::ZERO],1.,0.5).is_err());
    }
}
