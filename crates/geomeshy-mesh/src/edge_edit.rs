//! Bounded edge operations for triangle remeshing. No implicit welding.
//! Boundary, material and sharp-feature edges can be split but not collapsed
//! or flipped. All edits preserve source face ownership and winding.
use std::collections::{BTreeMap,BTreeSet};
use crate::{Mesh,Vec3};
use crate::topology::rebuild;
use crate::weld::validate_vertex_links;
use crate::remesh::{adjacency,valid_collapse};

pub(crate) const LIMIT:usize=250_000;
type Edge=(u32,u32);
fn key(a:u32,b:u32)->Edge {(a.min(b),a.max(b))}
#[derive(Clone,Copy)]
struct Use {face:usize,a:u32,b:u32,c:u32}

pub(crate) fn check(m:&Mesh,angle:f64)->Result<(),String> {
    if m.f.len()>LIMIT||m.v.len()>LIMIT||!angle.is_finite()||!(0.0..=180.0).contains(&angle)
        ||m.c.iter().flatten().any(|x|!x.is_finite()) {
        return Err("edge operations: mesh <=250k elements, finite colors and feature angle 0..180 required".into());
    }
    validate_vertex_links(m)
}
fn length_check(length:f64)->Result<(),String> {
    if !length.is_finite()||length<=1e-8 {
        Err("edge operations: finite positive length > 1e-8 required".into())
    }else{Ok(())}
}
pub(crate) fn owners(m:&Mesh)->Vec<usize> {
    let mut owners=vec![0;m.f.len()];
    for (i,g) in m.grp().iter().enumerate(){owners[g.start..g.end].fill(i);}
    owners
}
fn uses(m:&Mesh)->BTreeMap<Edge,Vec<Use>> {
    let mut edges=BTreeMap::<Edge,Vec<Use>>::new();
    for (face,&[a,b,c]) in m.f.iter().enumerate() {
        for (a,b,c) in [(a,b,c),(b,c,a),(c,a,b)] {
            edges.entry(key(a,b)).or_default().push(Use{face,a,b,c});
        }
    }
    edges
}
fn protected(m:&Mesh,edges:&BTreeMap<Edge,Vec<Use>>,angle:f64)->BTreeSet<Edge> {
    let owner=owners(m);
    let normals:Vec<_>=(0..m.f.len()).map(|i|{let n=m.face_cross(i);n/n.length()}).collect();
    let cutoff=angle.to_radians().cos();
    edges.iter().filter_map(|(&e,u)|{
        (u.len()!=2||owner[u[0].face]!=owner[u[1].face]||
            m.c[u[0].face]!=m.c[u[1].face]||
            normals[u[0].face].dot(normals[u[1].face])+1e-12<cutoff).then_some(e)
    }).collect()
}
pub(crate) fn locked_vertices(m:&Mesh,angle:f64)->Vec<bool> {
    let edges=uses(m);
    let mut locked=vec![false;m.v.len()];
    for (a,b) in protected(m,&edges,angle){locked[a as usize]=true;locked[b as usize]=true;}
    locked
}
fn distance(m:&Mesh,a:u32,b:u32)->f64 {(m.v[a as usize]-m.v[b as usize]).length()}
fn finish(m:&Mesh,v:Vec<Vec3>,f:Vec<Vec<[u32;3]>>)->Result<Mesh,String> {
    if v.len()>LIMIT||f.iter().map(Vec::len).sum::<usize>()>LIMIT {
        return Err("edge operations: output exceeds 250k element limit".into());
    }
    let out=rebuild(m,v,f).map_err(str::to_owned)?;
    validate_vertex_links(&out)?;
    Ok(out)
}

impl Mesh {
    /// One conforming split pass for all edges longer than max_length.
    /// Neighboring triangles share the same midpoint. A triangle with 1, 2
    /// or 3 marked edges yields 2, 3 or 4 children, respectively.
    pub fn split_long_edges(&self,max_length:f64)->Result<Mesh,String> {
        length_check(max_length)?;
        self.split_edges_where(|a,b|(a-b).length()>max_length)
    }

    pub(crate) fn split_edges_where(&self,mark:impl Fn(Vec3,Vec3)->bool)->Result<Mesh,String>{
        check(self,180.)?;
        let edges=uses(self);
        let mut mid=BTreeMap::new();
        let mut v=self.v.clone();
        for &(a,b) in edges.keys() {
            if mark(self.v[a as usize],self.v[b as usize]) {
                if v.len()>=LIMIT{return Err("split_long_edges: vertex limit exceeded".into());}
                mid.insert((a,b),v.len() as u32);
                v.push((self.v[a as usize]+self.v[b as usize])*0.5);
            }
        }
        if mid.is_empty(){return Ok(self.clone());}
        let mut children=Vec::with_capacity(self.f.len());
        for &[a,b,c] in &self.f {
            let (ab,bc,ca)=(mid.get(&key(a,b)).copied(),mid.get(&key(b,c)).copied(),mid.get(&key(c,a)).copied());
            // Rotate indices so the marked edges are AB (one split) or
            // AB and BC (two splits). Rotations preserve winding.
            let tris=match (ab,bc,ca) {
                (None,None,None)=>vec![[a,b,c]],
                (Some(x),None,None)=>vec![[a,x,c],[x,b,c]],
                (None,Some(x),None)=>vec![[b,x,a],[x,c,a]],
                (None,None,Some(x))=>vec![[c,x,b],[x,a,b]],
                (Some(x),Some(y),None)=>two_split(&v,a,b,c,x,y),
                (None,Some(x),Some(y))=>two_split(&v,b,c,a,x,y),
                (Some(y),None,Some(x))=>two_split(&v,c,a,b,x,y),
                (Some(x),Some(y),Some(z))=>vec![[a,x,z],[x,b,y],[z,y,c],[x,y,z]],
            };
            children.push(tris);
        }
        finish(self,v,children)
    }

    /// One independent batch of shortest-first midpoint edge collapses.
    /// Protects boundary/attribute/feature vertices, checks local links and
    /// normals; short edges may remain if the constraints forbid collapse.
    pub fn collapse_short_edges(&self,min_length:f64,feature_angle:f64)->Result<Mesh,String> {
        length_check(min_length)?;
        check(self,feature_angle)?;
        let mut faces:Vec<_>=self.f.iter().copied().map(Some).collect();
        let mut ad=adjacency(&faces,self.v.len(),&owners(self),&self.c);
        let locked=locked_vertices(self,feature_angle);
        for (a,b) in ad.locked.iter_mut().zip(locked){*a|=b;}
        let mut candidates=Vec::new();
        for (&(a,b),f) in &ad.edges {
            let len=distance(self,a,b);
            if f.len()==2&&!ad.locked[a as usize]&&!ad.locked[b as usize]&&len<min_length {
                candidates.push((len,a,b));
            }
        }
        candidates.sort_by(|a,b|a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        let mut touched=vec![false;self.v.len()];
        let mut verts=self.v.clone();
        let mut changed=false;
        for (_,a,b) in candidates {
            let (ai,bi)=(a as usize,b as usize);
            if touched[ai]||touched[bi]||ad.neighbors[ai].iter().chain(&ad.neighbors[bi]).any(|&v|touched[v as usize]){continue;}
            let p=(verts[ai]+verts[bi])*0.5;
            if !valid_collapse(a,b,p,&ad,&faces,&verts){continue;}
            touched[ai]=true;touched[bi]=true;
            for &v in ad.neighbors[ai].iter().chain(&ad.neighbors[bi]){touched[v as usize]=true;}
            verts[ai]=p;
            for &i in &ad.faces[bi] {
                let t=faces[i].unwrap();
                faces[i]=if t.contains(&a){None}else{Some(t.map(|v|if v==b{a}else{v}))};
            }
            changed=true;
        }
        if !changed{return Ok(self.clone());}
        finish(self,verts,faces.into_iter().map(|t|t.into_iter().collect()).collect())
    }

    /// Rotate eligible interior diagonals when minimum triangle quality
    /// improves. One vertex-disjoint batch, protected features unchanged.
    /// Keeps the two original face slots (same material and group).
    pub fn flip_edges(&self,feature_angle:f64)->Result<Mesh,String> {
        check(self,feature_angle)?;
        let edges=uses(self);
        let protected=protected(self,&edges,feature_angle);
        let locked=locked_vertices(self,feature_angle);
        let mut candidates=Vec::new();
        for (&e,u) in &edges {
            if u.len()!=2||protected.contains(&e){continue;}
            let (a,b,c,d)=(u[0].a,u[0].b,u[0].c,u[1].c);
            if c==d||edges.contains_key(&key(c,d))||[a,b,c,d].iter().any(|&v|locked[v as usize]) {continue;}
            let x=[c,d,b];let y=[d,c,a];
            let old0=self.face_cross(u[0].face);
            let old1=self.face_cross(u[1].face);
            let normal=old0+old1;
            let nx=cross(&self.v,x);let ny=cross(&self.v,y);
            if nx.dot(normal)<=0.2*nx.length()*normal.length()
                ||ny.dot(normal)<=0.2*ny.length()*normal.length(){continue;}
            let before=quality(&self.v,self.f[u[0].face]).min(quality(&self.v,self.f[u[1].face]));
            let after=quality(&self.v,x).min(quality(&self.v,y));
            if after>before+1e-6 {candidates.push((after-before,e,u[0].face,u[1].face,x,y));}
        }
        candidates.sort_by(|a,b|b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut touched=BTreeSet::new();
        let mut out=self.clone();
        for (_,_,i,j,a,b) in candidates {
            if a.iter().chain(&b).any(|v|touched.contains(v)){continue;}
            touched.extend(a);touched.extend(b);
            out.f[i]=a;out.f[j]=b;
        }
        validate_vertex_links(&out)?;
        Ok(out)
    }
}

fn two_split(v:&[Vec3],a:u32,b:u32,c:u32,x:u32,y:u32)->Vec<[u32;3]> {
    let d1=(v[a as usize]-v[y as usize]).length();
    let d2=(v[x as usize]-v[c as usize]).length();
    if d1<=d2 {vec![[x,b,y],[a,x,y],[a,y,c]]}
    else{vec![[x,b,y],[a,x,c],[x,y,c]]}
}
fn cross(v:&[Vec3],t:[u32;3])->Vec3 {
    let [a,b,c]=t.map(|i|v[i as usize]);(b-a).cross(c-a)
}
pub(crate) fn quality(v:&[Vec3],t:[u32;3])->f64 {
    let [a,b,c]=t.map(|i|v[i as usize]);
    let sum=(b-a).dot(b-a)+(c-b).dot(c-b)+(a-c).dot(a-c);
    if sum<=0.0 {0.0}else{2.0*3.0f64.sqrt()*cross(v,t).length()/sum}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims;
    #[test]
    fn conforming_split_preserves_cube_volume_and_groups() {
        let m=prims::box_(1.,1.,1.,[0.5;3]).named("cube");
        let s=m.split_long_edges(1.1).unwrap();
        assert_eq!(s.f.len(),24);
        assert_eq!(s.v.len(),14);
        assert!(s.boundary_loops().unwrap().is_empty());
        assert!((s.volume()-m.volume()).abs()<1e-10);
        assert_eq!(s.name,"cube");
        let all=m.split_long_edges(0.9).unwrap();
        assert_eq!(all.f.len(),48);
    }
    #[test]
    fn short_collapse_is_bounded_and_keeps_closed_topology() {
        let m=prims::icosphere(1.,2,[0.5;3]);
        let s=m.collapse_short_edges(0.5,180.).unwrap();
        assert!(s.f.len()<m.f.len());
        assert!(s.boundary_loops().unwrap().is_empty());
        assert!(s.volume()>m.volume()*0.8);
        let cube=prims::box_(1.,1.,1.,[0.5;3]);
        assert_eq!(cube.collapse_short_edges(3.,45.).unwrap().f,cube.f);
    }
    #[test]
    fn flip_improves_a_bad_diagonal_in_an_interior_patch() {
        // Four inner vertices plus an outer ring: only the inner diagonal
        // can improve without touching boundary-locked vertices.
        let v=vec![Vec3::new(0.,0.,0.),Vec3::new(3.,0.,0.),Vec3::new(2.,1.,0.),Vec3::new(0.,2.,0.),
            Vec3::new(-1.,-1.,0.),Vec3::new(4.,-0.5,0.),Vec3::new(4.,3.,0.),Vec3::new(-1.,3.,0.)];
        let mut f=vec![[0,1,3],[1,2,3]];
        for i in 0..4u32 {let j=(i+1)%4;f.extend([[j,i,i+4],[j,i+4,j+4]]);}
        let m=Mesh::new(v,f,[0.5;3]);
        assert!(m.f.iter().enumerate().all(|(i,_)|m.face_cross(i).z>0.0));
        let out=m.flip_edges(45.).unwrap();
        assert!(out.f.iter().any(|t|t.contains(&0)&&t.contains(&2)));
        assert_eq!(out.f.len(),m.f.len());
        assert_eq!(out.v,m.v);
    }
    #[test]
    fn invalid_parameters_fail() {
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        assert!(m.split_long_edges(0.).is_err());
        assert!(m.flip_edges(f64::NAN).is_err());
        assert!(m.collapse_short_edges(0.1,181.).is_err());
    }
}
