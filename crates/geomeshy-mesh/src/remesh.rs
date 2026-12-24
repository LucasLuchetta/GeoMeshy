//! Deterministic, conservative triangle simplification using quadric error metrics.
//! Independent edge collapses are batched; boundaries and attribute seams are locked.
//! No claim of global self-intersection freedom or curvature-aligned quad topology.
use std::collections::{BTreeMap, BTreeSet};
use crate::{Mesh, Vec3};
use crate::topology::{rebuild, validate_indexed};

type Edge = (u32,u32);
type Quadric = [[f64;4];4];

fn key(a:u32,b:u32)->Edge { (a.min(b),a.max(b)) }
fn sorted(mut t:[u32;3])->[u32;3] { t.sort_unstable(); t }
fn sum(a:Quadric,b:Quadric)->Quadric {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][j]+b[i][j]))
}
fn plane(p:Vec3,n:Vec3)->Quadric {
    let q=[n.x,n.y,n.z,-n.dot(p)];
    std::array::from_fn(|i| std::array::from_fn(|j| q[i]*q[j]))
}
fn error(q:&Quadric,p:Vec3)->f64 {
    let x=[p.x,p.y,p.z,1.0];
    let mut v=0.0;
    for i in 0..4 { for j in 0..4 { v+=x[i]*q[i][j]*x[j]; } }
    v.max(0.0)
}
// Constrain the minimizer to the source edge. This sacrifices some QEM quality
// but avoids large excursions on nearly planar patches and singular quadrics.
fn best(q:&Quadric,a:Vec3,b:Vec3)->(Vec3,f64) {
    let x=[a.x,a.y,a.z,1.0];
    let v=b-a;
    let d=[v.x,v.y,v.z,0.0];
    let mut aa=0.0;
    let mut bb=0.0;
    for i in 0..4 { for j in 0..4 {
        aa+=d[i]*q[i][j]*d[j]; bb+=d[i]*q[i][j]*x[j];
    }}
    let t=if aa>1e-24 { (-bb/aa).clamp(0.0,1.0) } else { 0.5 };
    let p=a+v*t;
    (p,error(q,p))
}

pub(crate) struct Adjacency {
    pub(crate) edges:BTreeMap<Edge,Vec<usize>>,
    pub(crate) faces:Vec<Vec<usize>>,
    pub(crate) neighbors:Vec<BTreeSet<u32>>,
    pub(crate) locked:Vec<bool>,
}
pub(crate) fn adjacency(faces:&[Option<[u32;3]>], n:usize, owners:&[usize], colors:&[[f64;3]])->Adjacency {
    let mut out=Adjacency { edges:BTreeMap::new(),faces:vec![Vec::new();n],
        neighbors:vec![BTreeSet::new();n],locked:vec![false;n] };
    for (i,t) in faces.iter().enumerate() {
        let Some([a,b,c])=*t else { continue; };
        for v in [a,b,c] { out.faces[v as usize].push(i); }
        for (a,b) in [(a,b),(b,c),(c,a)] {
            out.edges.entry(key(a,b)).or_default().push(i);
            out.neighbors[a as usize].insert(b);
            out.neighbors[b as usize].insert(a);
        }
    }
    for (&(a,b),f) in &out.edges {
        if f.len()!=2 || owners[f[0]]!=owners[f[1]] || colors[f[0]]!=colors[f[1]] {
            out.locked[a as usize]=true; out.locked[b as usize]=true;
        }
    }
    out
}

pub(crate) fn valid_collapse(a:u32,b:u32,p:Vec3,ad:&Adjacency,faces:&[Option<[u32;3]>],verts:&[Vec3])->bool {
    let (ai,bi)=(a as usize,b as usize);
    let shared=&ad.edges[&key(a,b)];
    if shared.len()!=2 { return false; }
    // Interior link condition: the shared neighbor set must be precisely the
    // two opposite vertices of the triangles removed by this collapse.
    let opposite:BTreeSet<u32>=shared.iter().flat_map(|&i| faces[i].unwrap())
        .filter(|&v|v!=a&&v!=b).collect();
    let common:BTreeSet<u32>=ad.neighbors[ai].intersection(&ad.neighbors[bi]).copied().collect();
    if opposite.len()!=2 || opposite!=common { return false; }
    let affected:BTreeSet<usize>=ad.faces[ai].iter().chain(&ad.faces[bi]).copied().collect();
    let mut seen=BTreeSet::new();
    for i in affected {
        let t=faces[i].unwrap();
        if t.contains(&a)&&t.contains(&b) { continue; }
        let nt=t.map(|v|if v==b {a}else{v});
        if !seen.insert(sorted(nt)) { return false; }
        let [x,y,z]=t.map(|v|verts[v as usize]);
        let old=(y-x).cross(z-x);
        let [x,y,z]=nt.map(|v|if v==a{p}else{verts[v as usize]});
        let new=(y-x).cross(z-x);
        let lengths=old.length()*new.length();
        // Reject near-degenerate triangles and normal flips / excessive rotation.
        if !lengths.is_finite() || new.length()<=old.length()*1e-6
            || old.dot(new)<=0.2*lengths { return false; }
    }
    true
}

/// Flat adjacency for decimation rounds; same content as [`Adjacency`], without a tree
/// or a heap allocation per vertex.
struct Rings {
    /// Edge, its first two faces and how many faces use it.
    edges:Vec<(Edge,[u32;2],u32)>,
    faces:(Vec<u32>,Vec<u32>),
    neighbors:(Vec<u32>,Vec<u32>),
    locked:Vec<bool>,
}
/// Compressed lists: `items[start[v]..start[v+1]]`, in input order.
fn lists(n:usize,pairs:impl Iterator<Item=(u32,u32)>+Clone)->(Vec<u32>,Vec<u32>) {
    let mut start=vec![0u32;n+1];
    for (v,_) in pairs.clone() { start[v as usize+1]+=1; }
    for i in 0..n { start[i+1]+=start[i]; }
    let mut at=start.clone();
    let mut items=vec![0u32;start[n] as usize];
    for (v,x) in pairs { items[at[v as usize] as usize]=x; at[v as usize]+=1; }
    (start,items)
}
impl Rings {
    fn new(faces:&[Option<[u32;3]>],n:usize,owners:&[usize],colors:&[[f64;3]])->Rings {
        let live=faces.iter().enumerate().filter_map(|(i,t)|t.map(|t|(i as u32,t)));
        let mut uses:Vec<(Edge,u32)>=live.clone().flat_map(|(i,[a,b,c])|[(key(a,b),i),(key(b,c),i),(key(c,a),i)]).collect();
        uses.sort_unstable();
        let edges:Vec<_>=uses.chunk_by(|a,b|a.0==b.0)
            .map(|e|(e[0].0,[e[0].1,e[e.len().min(2)-1].1],e.len() as u32)).collect();
        let mut locked=vec![false;n];
        for &((a,b),[f,g],count) in &edges {
            let (f,g)=(f as usize,g as usize);
            if count!=2 || owners[f]!=owners[g] || colors[f]!=colors[g] {
                locked[a as usize]=true; locked[b as usize]=true;
            }
        }
        let neighbors=lists(n,edges.iter().flat_map(|e|[(e.0.0,e.0.1),(e.0.1,e.0.0)]));
        Rings{faces:lists(n,live.flat_map(|(i,t)|t.map(|v|(v,i)))),edges,neighbors,locked}
    }
    fn near(&self,v:u32)->&[u32] {
        &self.neighbors.1[self.neighbors.0[v as usize] as usize..self.neighbors.0[v as usize+1] as usize]
    }
    fn around(&self,v:u32)->&[u32] {
        &self.faces.1[self.faces.0[v as usize] as usize..self.faces.0[v as usize+1] as usize]
    }
    /// Same rules as [`valid_collapse`].
    fn can_collapse(&self,a:u32,b:u32,p:Vec3,shared:[u32;2],faces:&[Option<[u32;3]>],verts:&[Vec3])->bool {
        let opposite=shared.map(|i|faces[i as usize].unwrap().into_iter().find(|&v|v!=a&&v!=b).unwrap());
        let nb=self.near(b);
        let mut common=0;
        for v in self.near(a) {
            if nb.contains(v) {
                if !opposite.contains(v) { return false; }
                common+=1;
            }
        }
        if common!=2 || opposite[0]==opposite[1] { return false; }
        let mut seen:Vec<[u32;3]>=Vec::with_capacity(16);
        for &i in self.around(a).iter().chain(self.around(b)) {
            let t=faces[i as usize].unwrap();
            if t.contains(&a)&&t.contains(&b) { continue; }
            let nt=t.map(|v|if v==b {a}else{v});
            let id=sorted(nt);
            if seen.contains(&id) { return false; }
            seen.push(id);
            let [x,y,z]=t.map(|v|verts[v as usize]);
            let old=(y-x).cross(z-x);
            let [x,y,z]=nt.map(|v|if v==a{p}else{verts[v as usize]});
            let new=(y-x).cross(z-x);
            let lengths=old.length()*new.length();
            if !lengths.is_finite() || new.length()<=old.length()*1e-6
                || old.dot(new)<=0.2*lengths { return false; }
        }
        true
    }
}

impl Mesh {
    /// Reduce indexed triangles to at most target. The operation fails if it
    /// cannot meet the target without crossing its conservative constraints.
    /// Keeps source face colors/groups; does not weld or generate UVs.
    pub fn decimate_qem(&self,target:usize)->Result<Mesh,String> {
        if target==0 || self.f.len()>250_000 || self.v.len()>500_000 {
            return Err("decimate_qem: positive target and at most 250k input triangles / 500k vertices required".into());
        }
        validate_indexed(self).map_err(str::to_owned)?;
        if self.c.iter().flatten().any(|c|!c.is_finite()) {
            return Err("decimate_qem: non-finite color".into());
        }
        if self.f.len()<=target { return Ok(self.clone()); }
        let mut verts=self.v.clone();
        let mut faces:Vec<_>=self.f.iter().copied().map(Some).collect();
        let mut quadrics=vec![[[0.0;4];4];verts.len()];
        let mut owners=vec![0;faces.len()];
        for (i,g) in self.grp().iter().enumerate() {
            owners[g.start..g.end].fill(i);
        }
        for t in &self.f {
            let [a,b,c]=t.map(|v|verts[v as usize]);
            let q=plane(a,(b-a).cross(c-a).normalize());
            for &v in t { quadrics[v as usize]=sum(quadrics[v as usize],q); }
        }
        let mut remaining=faces.len();
        // Bound the number of native rounds even for pathological scripts.
        for _ in 0..128 {
            if remaining<=target { break; }
            let ad=Rings::new(&faces,verts.len(),&owners,&self.c);
            let mut candidates=Vec::new();
            for &((a,b),f,n) in &ad.edges {
                let (ai,bi)=(a as usize,b as usize);
                if n!=2 || ad.locked[ai] || ad.locked[bi] { continue; }
                let q=sum(quadrics[ai],quadrics[bi]);
                let (p,cost)=best(&q,verts[ai],verts[bi]);
                if cost.is_finite() && p.x.is_finite() && p.y.is_finite() && p.z.is_finite() {
                    candidates.push((cost,a,b,p,f));
                }
            }
            candidates.sort_unstable_by(|a,b|a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
            let mut touched=vec![false;verts.len()];
            let mut changed=0;
            for (_,a,b,p,shared) in candidates {
                if remaining<=target { break; }
                let (ai,bi)=(a as usize,b as usize);
                if touched[ai]||touched[bi]
                    || ad.near(a).iter().chain(ad.near(b)).any(|&v|touched[v as usize]) {
                    continue;
                }
                if !ad.can_collapse(a,b,p,shared,&faces,&verts) { continue; }
                touched[ai]=true; touched[bi]=true;
                for &v in ad.near(a).iter().chain(ad.near(b)) { touched[v as usize]=true; }
                verts[ai]=p;
                quadrics[ai]=sum(quadrics[ai],quadrics[bi]);
                for &i in ad.around(b) {
                    let i=i as usize;
                    let t=faces[i].unwrap();
                    if t.contains(&a) {
                        faces[i]=None;
                        remaining-=1;
                    } else { faces[i]=Some(t.map(|v|if v==b{a}else{v})); }
                }
                changed+=1;
            }
            if changed==0 { break; }
        }
        if remaining>target {
            return Err(format!("decimate_qem: stopped at {remaining} triangles (target {target}); topology or attribute constraints prevent further reduction"));
        }
        rebuild(self,verts,faces.into_iter().map(|t|t.into_iter().collect()).collect())
            .map_err(str::to_owned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims;
    #[test]
    fn flat_rings_agree_with_the_reference_rules() {
        // Partly decimated, with removed faces, two owners and an open border.
        let m=prims::icosphere(1.0,3,[0.5;3]).decimate_qem(700).unwrap();
        let faces:Vec<_>=m.f.iter().enumerate().map(|(i,&t)|(i%97!=0).then_some(t)).collect();
        let owners:Vec<_>=(0..faces.len()).map(|i|(i>500) as usize).collect();
        let (old,new)=(adjacency(&faces,m.v.len(),&owners,&m.c),Rings::new(&faces,m.v.len(),&owners,&m.c));
        assert_eq!(old.locked,new.locked);
        assert_eq!(old.edges.len(),new.edges.len());
        let mut allowed=0;
        for ((&(a,b),f),e) in old.edges.iter().zip(&new.edges) {
            assert_eq!(((a,b),f.len() as u32),(e.0,e.2));
            for v in [a,b] {
                assert_eq!(old.neighbors[v as usize].iter().copied().collect::<Vec<_>>(),new.near(v));
                assert!(old.faces[v as usize].iter().map(|&i|i as u32).eq(new.around(v).iter().copied()));
            }
            if f.len()!=2 {continue;}
            for t in [0.0,0.5,3.0] {
                let p=m.v[a as usize]+(m.v[b as usize]-m.v[a as usize])*t;
                let ok=valid_collapse(a,b,p,&old,&faces,&m.v);
                assert_eq!(ok,new.can_collapse(a,b,p,e.1,&faces,&m.v));
                allowed+=ok as usize;
            }
        }
        assert!(allowed>100);
    }
    #[test]
    fn sphere_reduces_and_stays_closed() {
        let m=prims::icosphere(1.0,3,[0.5;3]).named("body").shade_smooth();
        let low=m.decimate_qem(400).unwrap();
        assert!(low.f.len()<=400);
        assert_eq!(low.name,"body");
        assert!(low.smooth.contains("body"));
        let fs:Vec<_>=low.f.iter().copied().map(Some).collect();
        let ad=adjacency(&fs,low.v.len(),&vec![0;fs.len()],&low.c);
        assert!(ad.edges.values().all(|e|e.len()==2));
        assert!(low.volume()>m.volume()*0.85);
        assert_eq!(low.v,m.decimate_qem(400).unwrap().v);
    }
    #[test]
    fn tetrahedron_cannot_collapse_and_invalid_targets_fail() {
        let m=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y,Vec3::Z],
            vec![[0,2,1],[0,1,3],[0,3,2],[1,2,3]],[0.5;3]);
        assert!(m.decimate_qem(2).is_err());
        assert!(m.decimate_qem(0).is_err());
        assert_eq!(m.decimate_qem(4).unwrap().f,m.f);
    }
    #[test]
    fn boundary_vertices_are_not_collapsed() {
        let m=prims::box_(1.,1.,1.,[0.5;3]).select_facing(Vec3::Y,1.).unwrap();
        assert!(m.decimate_qem(1).is_err());
    }
}
