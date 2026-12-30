//! Bounded diagnostics and conservative repairs for indexed triangle soups.
//! Do not implicitly weld, split non-manifold edges or invent missing anatomy.
mod contact;
pub use contact::{FaceContact,ContactReport,BoundaryInfo,FillOptions,FillReport};
use crate::{Mesh,Vec3,Group};
use std::collections::{BTreeSet,HashSet,VecDeque};

const LIMIT:usize=500_000;
fn finite(p:Vec3)->bool{p.to_array().iter().all(|x|x.is_finite()&&x.abs()<=1e9)}
fn layout(m:&Mesh)->Result<(),String>{
    if m.v.len()>LIMIT||m.f.len()>LIMIT||m.f.len()!=m.c.len(){
        return Err("mesh repair: element budget or color count invalid".into());
    }
    let mut next=0;
    for g in m.grp(){
        if g.start!=next||g.end<g.start||g.end>m.f.len(){return Err("mesh repair: invalid layer ranges".into());}
        next=g.end;
    }
    if next!=m.f.len(){return Err("mesh repair: incomplete layer ranges".into());}
    if m.c.iter().flatten().any(|x|!x.is_finite()||!(0.0..=1.0).contains(x)){
        return Err("mesh repair: invalid RGB".into());
    }
    Ok(())
}
fn face_valid(m:&Mesh,f:[u32;3],min_area:f64)->bool{
    let [a,b,c]=f;
    if a==b||b==c||a==c||f.iter().any(|&i|i as usize>=m.v.len()){return false;}
    let [a,b,c]=f.map(|i|m.v[i as usize]);
    if !finite(a)||!finite(b)||!finite(c){return false;}
    let area=(b-a).cross(c-a).length()*0.5;
    area.is_finite()&&area>min_area.max(5e-21)
}
type Edge=(u32,u32);
/// Edge uses, grouped by a stable sort: ascending edges, faces in insertion order.
#[derive(Default)]
struct Uses(Vec<(Edge,(usize,bool))>);
impl Uses{
    fn new()->Self{Self::default()}
    fn values(&mut self)->impl Iterator<Item=Vec<(usize,bool)>>+'_{
        self.0.sort_by_key(|e|e.0);
        self.0.chunk_by(|a,b|a.0==b.0).map(|e|e.iter().map(|e|e.1).collect())
    }
}
fn add_edges(uses:&mut Uses,i:usize,f:[u32;3]){
    let [a,b,c]=f;
    for (a,b) in [(a,b),(b,c),(c,a)]{
        uses.0.push(((a.min(b),a.max(b)),(i,a<b)));
    }
}
#[derive(Clone,Copy,Debug,Default)]
pub struct RepairAudit{
    pub vertices:usize,pub faces:usize,pub invalid_vertices:usize,
    pub invalid_faces:usize,pub degenerate_faces:usize,pub duplicate_faces:usize,
    pub unused_vertices:usize,pub boundary_edges:usize,pub nonmanifold_edges:usize,
    pub winding_conflicts:usize,pub valid_vertex_links:bool,
}
impl Mesh{
    /// Counts defects without requiring valid manifold topology. Invalid,
    /// degenerate and duplicate faces are omitted from edge incidence counts.
    /// Invalid faces reference missing/nonfinite vertices; degenerate faces
    /// repeat indices or have area <= threshold (square meters).
    pub fn repair_audit(&self,min_area:f64)->Result<RepairAudit,String>{
        layout(self)?;
        if !min_area.is_finite()||min_area<0.{return Err("repair_audit: nonnegative finite area required".into());}
        let mut q=RepairAudit{vertices:self.v.len(),faces:self.f.len(),
            invalid_vertices:self.v.iter().filter(|&&p|!finite(p)).count(),..Default::default()};
        let mut seen=HashSet::new();let mut used=vec![false;self.v.len()];let mut uses=Uses::new();
        for (i,&f) in self.f.iter().enumerate(){
            if f.iter().any(|&v|self.v.get(v as usize).map_or(true,|&p|!finite(p))){
                q.invalid_faces+=1;continue;
            }
            if !face_valid(self,f,min_area){q.degenerate_faces+=1;continue;}
            let mut key=f;key.sort_unstable();
            if !seen.insert(key){q.duplicate_faces+=1;continue;}
            for v in f{used[v as usize]=true;}
            add_edges(&mut uses,i,f);
        }
        q.unused_vertices=used.iter().filter(|&&v|!v).count();
        for e in uses.values(){
            match e.len(){1=>q.boundary_edges+=1,2=>{if e[0].1==e[1].1{q.winding_conflicts+=1;}},_=>q.nonmanifold_edges+=1}
        }
        q.valid_vertex_links=q.invalid_faces+q.degenerate_faces+q.duplicate_faces==0
            &&crate::weld::validate_vertex_links(self).is_ok();
        Ok(q)
    }
    /// Drop invalid, tiny and duplicate indexed faces; compact vertices.
    /// Keep the first duplicate's color/layer. Does not require manifold
    /// output: follow with audit and explicit winding repair. No welding.
    pub fn sanitize_mesh(&self,min_area:f64)->Result<Mesh,String>{
        layout(self)?;
        if !min_area.is_finite()||min_area<0.{return Err("sanitize_mesh: invalid minimum area".into());}
        let mut seen=BTreeSet::new();
        let keep:Vec<_>=self.f.iter().map(|&f|{
            let mut key=f;key.sort_unstable();
            face_valid(self,f,min_area)&&seen.insert(key)
        }).collect();
        retain_faces(self,&keep)
    }
    /// Orient each edge-connected component by BFS. Reject >2-use edges,
    /// duplicate faces and nonorientable cycles. Closed components can be
    /// independently oriented outward (nested shells are NOT cavity-aware).
    pub fn repair_winding(&self,outward:bool)->Result<Mesh,String>{
        layout(self)?;
        let q=self.repair_audit(0.)?;
        if q.invalid_faces+q.degenerate_faces+q.duplicate_faces+q.nonmanifold_edges>0||self.f.is_empty(){
            return Err("repair_winding: sanitize faces and resolve nonmanifold edges first".into());
        }
        let mut uses=Uses::new();
        for (i,&f) in self.f.iter().enumerate(){add_edges(&mut uses,i,f);}
        let mut adj=vec![Vec::<(usize,bool)>::new();self.f.len()];
        let mut open=vec![false;self.f.len()];
        for e in uses.values(){
            if e.len()==1{open[e[0].0]=true;continue;}
            let (a,da)=e[0];let (b,db)=e[1];
            adj[a].push((b,da==db));adj[b].push((a,da==db));
        }
        let mut flips=vec![None;self.f.len()];let mut out=self.clone();
        for root in 0..self.f.len(){
            if flips[root].is_some(){continue;}
            flips[root]=Some(false);let mut queue=VecDeque::from([root]);let mut part=Vec::new();
            let mut closed=true;
            while let Some(i)=queue.pop_front(){
                part.push(i);closed&=!open[i];
                for &(j,diff) in &adj[i]{
                    let wanted=flips[i].unwrap()^diff;
                    if let Some(old)=flips[j]{if old!=wanted{return Err("repair_winding: nonorientable component".into());}}
                    else{flips[j]=Some(wanted);queue.push_back(j);}
                }
            }
            for &i in &part{if flips[i].unwrap(){out.f[i].swap(1,2);}}
            if outward&&closed{
                let origin=out.v[out.f[root][0] as usize];
                let volume: f64=part.iter().map(|&i|{
                    let [a,b,c]=out.f[i].map(|v|out.v[v as usize]-origin);
                    a.dot(b.cross(c))/6.
                }).sum();
                if volume<0.{for i in part{out.f[i].swap(1,2);}}
            }
        }
        crate::weld::validate_vertex_links(&out)?;Ok(out)
    }
    /// Drop edge-connected islands smaller than both configured thresholds.
    /// An area threshold of zero disables that criterion (count only).
    /// Keeps the largest component by face count if all would be deleted.
    /// Intentional small accessories may be removed; use explicit budgets.
    pub fn remove_small_components(&self,min_faces:usize,min_area:f64)->Result<Mesh,String>{
        crate::weld::validate_vertex_links(self)?;layout(self)?;
        if min_faces==0||!min_area.is_finite()||min_area<0.{return Err("remove_small_components: positive face threshold and nonnegative area required".into());}
        let mut uses=Uses::new();for (i,&f) in self.f.iter().enumerate(){add_edges(&mut uses,i,f);}
        let mut adj=vec![Vec::new();self.f.len()];
        for e in uses.values(){if e.len()==2{let a=e[0].0;let b=e[1].0;adj[a].push(b);adj[b].push(a);}}
        let mut seen=vec![false;self.f.len()];let mut keep=vec![false;self.f.len()];let mut largest=Vec::new();
        for root in 0..self.f.len(){
            if seen[root]{continue;}
            let mut part=Vec::new();let mut stack=vec![root];seen[root]=true;let mut area=0.;
            while let Some(i)=stack.pop(){
                part.push(i);area+=self.face_cross(i).length()*0.5;
                for &j in &adj[i]{if !seen[j]{seen[j]=true;stack.push(j);}}
            }
            if part.len()>=min_faces||(min_area>0.&&area>=min_area){for &i in &part{keep[i]=true;}}
            if part.len()>largest.len(){largest=part;}
        }
        if !keep.iter().any(|&b|b){for i in largest{keep[i]=true;}}
        let m=retain_faces(self,&keep)?;crate::weld::validate_vertex_links(&m)?;Ok(m)
    }
}
fn retain_faces(m:&Mesh,keep:&[bool])->Result<Mesh,String>{
    let mut out=m.clone();out.f.clear();out.c.clear();out.v.clear();
    let mut map=vec![u32::MAX;m.v.len()];let mut groups=Vec::new();
    for g in m.grp(){
        let start=out.f.len();
        for i in g.start..g.end{
            if !keep[i]{continue;}
            let f=m.f[i].map(|v|{
                let slot=&mut map[v as usize];
                if *slot==u32::MAX{*slot=out.v.len() as u32;out.v.push(m.v[v as usize]);}
                *slot
            });
            out.f.push(f);out.c.push(m.c[i]);
        }
        if start<out.f.len(){groups.push(Group{name:g.name,start,end:out.f.len()});}
    }
    if out.f.is_empty(){return Err("mesh repair: all faces would be removed".into());}
    let names:BTreeSet<_>=groups.iter().map(|g|g.name.clone()).collect();
    out.smooth.retain(|n|names.contains(n));out.metal.retain(|n|names.contains(n));out.glow.retain(|n|names.contains(n));out.painted.retain(|n|names.contains(n));
    out.groups=Some(groups);Ok(out)
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::prims;
    #[test]
    fn dirty_soup_diagnosis_and_cleanup(){
        let m=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y,Vec3::new(f64::NAN,0.,0.),Vec3::Z],
            vec![[0,1,2],[2,1,0],[0,0,1],[0,1,99],[0,1,3]],[0.5;3]);
        let q=m.repair_audit(0.).unwrap();
        assert_eq!(q.invalid_vertices,1);assert_eq!(q.invalid_faces,2);
        assert_eq!(q.degenerate_faces,1);assert_eq!(q.duplicate_faces,1);
        let n=m.sanitize_mesh(0.).unwrap();
        assert_eq!(n.v.len(),3);assert_eq!(n.f.len(),1);
        assert!(n.repair_audit(0.).unwrap().valid_vertex_links);
    }
    #[test]
    fn winding_recovers_closed_cube(){
        let mut m=prims::box_(1.,1.,1.,[0.5;3]);m.f[0].reverse();
        assert!(m.repair_audit(0.).unwrap().winding_conflicts>0);
        let n=m.repair_winding(true).unwrap();
        assert!(n.boundary_loops().unwrap().is_empty());
        assert!((n.volume()-1.).abs()<1e-10);
        assert_eq!(n.c,m.c);
    }
    #[test]
    fn remove_islands_preserves_large_component(){
        let a=prims::box_(1.,1.,1.,[0.5;3]).named("main");
        let b=Mesh::new(vec![Vec3::ZERO,Vec3::X*0.01,Vec3::Y*0.01],vec![[0,1,2]],[0.8;3]).move_by(3.,0.,0.).named("debris");
        let n=a.add(&b).remove_small_components(4,0.001).unwrap();
        assert_eq!(n.f.len(),12);assert_eq!(n.grp()[0].name,"main");
    }
    #[test]
    fn winding_rejects_nonmanifold_edges(){
        let m=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y,Vec3::Z,-Vec3::Y],vec![[0,1,2],[1,0,3],[0,1,4]],[0.5;3]);
        assert_eq!(m.repair_audit(0.).unwrap().nonmanifold_edges,1);
        assert!(m.repair_winding(true).is_err());
    }
}

impl Mesh{
    /// Explicitly excise selected source face indices and compact the
    /// remaining mesh. Rejects edits creating disconnected vertex links,
    /// branched boundaries or empty results. Attributes follow face order.
    /// Face IDs change: recompute intersection reports after this operation.
    pub fn excise_faces(&self,faces:&[usize])->Result<Mesh,String>{
        layout(self)?;crate::weld::validate_vertex_links(self)?;
        if faces.is_empty()||faces.len()>self.f.len()||faces.iter().any(|&i|i>=self.f.len()){
            return Err("excise_faces: nonempty valid face indices required".into());
        }
        let mut keep=vec![true;self.f.len()];
        for &i in faces{keep[i]=false;}
        let m=retain_faces(self,&keep)?;
        crate::weld::validate_vertex_links(&m)?;
        Ok(m)
    }
    /// Indices of source faces facing within an angle of a direction.
    /// Unlike select_facing(), this does not detach or reindex geometry.
    pub fn face_indices_facing(&self,direction:Vec3,angle:f64)->Result<Vec<usize>,String>{
        layout(self)?;crate::weld::validate_vertex_links(self)?;
        if !finite(direction)||direction.length()<=1e-12||!angle.is_finite()||!(0.0..=90.).contains(&angle){
            return Err("face_indices_facing: nonzero finite direction and angle 0..90 required".into());
        }
        let d=direction.normalize();let c=angle.to_radians().cos();
        Ok((0..self.f.len()).filter(|&i|self.face_cross(i).normalize().dot(d)+1e-12>=c).collect())
    }
}
#[cfg(test)]
mod excision_tests{
    use super::*;
    #[test]
    fn explicit_excision_and_guarded_repair_roundtrip(){
        let m=crate::prims::box_(1.,1.,1.,[0.5;3]).named("source");
        let ids=m.face_indices_facing(Vec3::Y,1.).unwrap();
        assert_eq!(ids.len(),2);
        let damaged=m.excise_faces(&ids).unwrap();
        assert_eq!(damaged.f.len(),10);assert_eq!(damaged.boundary_loops().unwrap().len(),1);
        let q=damaged.fill_small_holes(FillOptions{max_perimeter:4.1,..Default::default()}).unwrap();
        assert_eq!(q.filled,1);assert!(q.mesh.boundary_loops().unwrap().is_empty());
        assert!((q.mesh.volume()-m.volume()).abs()<1e-10);
        assert!(m.excise_faces(&[99]).is_err());
        assert!(m.excise_faces(&(0..12).collect::<Vec<_>>()).is_err());
    }
}
