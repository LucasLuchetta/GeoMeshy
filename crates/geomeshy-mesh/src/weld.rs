//! Explicit positional weld, with deterministic representative selection.
//! Unlike weld_map(), this changes the actual indexed mesh.
use std::collections::{BTreeMap,BTreeSet};
use crate::{Mesh,Vec3};
use crate::topology::{validate_indexed,rebuild};

/// Check each referenced vertex link: one connected cycle (interior) or one
/// connected path (boundary). Detects bow-ties missed by edge-only checks.
pub fn validate_vertex_links(m:&Mesh)->Result<(),String> {
    validate_indexed(m).map_err(str::to_owned)?;
    if links_are_single_fans(m) { return Ok(()); }
    let mut links=vec![Vec::<(u32,u32)>::new();m.v.len()];
    for &[a,b,c] in &m.f {
        links[a as usize].push((b,c));
        links[b as usize].push((c,a));
        links[c as usize].push((a,b));
    }
    for (i,link) in links.iter().enumerate() {
        if link.is_empty() { continue; }
        let mut adj:BTreeMap<u32,Vec<u32>>=BTreeMap::new();
        for &(a,b) in link {
            adj.entry(a).or_default().push(b);
            adj.entry(b).or_default().push(a);
        }
        let ends=adj.values().filter(|v|v.len()==1).count();
        if (ends!=0&&ends!=2)||adj.values().any(|v|v.len()>2) {
            return Err(format!("vertex link {i}: not a path or cycle"));
        }
        let mut seen=BTreeSet::new();
        let mut stack=vec![*adj.keys().next().unwrap()];
        while let Some(v)=stack.pop() {
            if seen.insert(v) { stack.extend(adj[&v].iter().copied()); }
        }
        if seen.len()!=adj.len() {
            return Err(format!("vertex link {i}: disconnected fans"));
        }
    }
    Ok(())
}

/// Walk the triangles around every vertex once; true when each vertex has one open or
/// closed fan. Needs consistent winding, which `validate_indexed` has already checked.
fn links_are_single_fans(m:&Mesh)->bool {
    let mut start=vec![0u32;m.v.len()+1];
    for &i in m.f.iter().flatten() { start[i as usize+1]+=1; }
    for i in 0..m.v.len() { start[i+1]+=start[i]; }
    let mut fill=start.clone();
    let mut link=vec![(0u32,0u32);m.f.len()*3];
    for &[a,b,c] in &m.f {
        for (v,p) in [(a,(b,c)),(b,(c,a)),(c,(a,b))] {
            link[fill[v as usize] as usize]=p;
            fill[v as usize]+=1;
        }
    }
    (0..m.v.len()).all(|i| {
        let fan=&link[start[i] as usize..start[i+1] as usize];
        let Some(&first)=fan.iter().find(|p|!fan.iter().any(|q|q.1==p.0)).or(fan.first()) else { return true; };
        let (mut at,mut steps)=(first.1,1);
        while at!=first.0 {
            let Some(p)=fan.iter().find(|p|p.0==at) else { break; };
            at=p.1;
            steps+=1;
            if steps>fan.len() { return false; }
        }
        steps==fan.len()
    })
}

impl Mesh {
    /// Merge vertices within tolerance using a spatial hash. Representatives
    /// remain at their original positions. No transitive distance chaining:
    /// each merged vertex is directly within tolerance of its representative.
    /// Rejects face collapse, duplicate faces, flips, non-manifold results
    /// and disconnected vertex fans. Preserves source face attributes.
    pub fn weld_vertices(&self,tolerance:f64)->Result<Mesh,String> {
        if !tolerance.is_finite()||tolerance<=0.0||self.v.len()>500_000||self.f.len()>1_000_000 {
            return Err("weld_vertices: positive finite tolerance and mesh within element budget required".into());
        }
        validate_indexed(self).map_err(str::to_owned)?;
        let cell=|p:Vec3|->Result<[i64;3],String> {
            let q=(p/tolerance).to_array();
            if q.iter().any(|x|!x.is_finite()||x.abs()>1e15) {
                return Err("weld_vertices: coordinate/tolerance ratio too large".into());
            }
            Ok(q.map(|x|x.floor() as i64))
        };
        let mut grid:BTreeMap<[i64;3],Vec<u32>>=BTreeMap::new();
        let mut verts:Vec<Vec3>=Vec::new();
        let mut remap=vec![u32::MAX;self.v.len()];
        let mut used=vec![false;self.v.len()];
        for &v in self.f.iter().flatten() { used[v as usize]=true; }
        for (i,&p) in self.v.iter().enumerate() {
            if !used[i] { continue; }
            let k=cell(p)?;
            let mut best:Option<(f64,u32)>=None;
            for dx in -1..=1 { for dy in -1..=1 { for dz in -1..=1 {
                if let Some(ids)=grid.get(&[k[0]+dx,k[1]+dy,k[2]+dz]) {
                    for &id in ids {
                        let dist=(verts[id as usize]-p).length();
                        if dist<=tolerance && best.map_or(true,|(b,j)|dist<b||(dist==b&&id<j)) {
                            best=Some((dist,id));
                        }
                    }
                }
            }}}
            remap[i]=match best {
                Some((_,id))=>id,
                None=>{
                    let id=verts.len() as u32;
                    verts.push(p);
                    grid.entry(k).or_default().push(id);
                    id
                }
            };
        }
        let mut seen=BTreeSet::new();
        let mut children=Vec::with_capacity(self.f.len());
        for (i,t) in self.f.iter().enumerate() {
            let nt=t.map(|v|remap[v as usize]);
            if nt[0]==nt[1]||nt[1]==nt[2]||nt[0]==nt[2] {
                return Err(format!("weld_vertices: face {i} would collapse"));
            }
            let mut sorted=nt;
            sorted.sort_unstable();
            if !seen.insert(sorted) { return Err("weld_vertices: duplicate face after weld".into()); }
            let [a,b,c]=nt.map(|v|verts[v as usize]);
            let old=self.face_cross(i);
            let new=(b-a).cross(c-a);
            if new.length()<=old.length()*1e-6||new.dot(old)<=0.0 {
                return Err(format!("weld_vertices: face {i} would flip or degenerate"));
            }
            children.push(vec![nt]);
        }
        let out=rebuild(self,verts,children).map_err(str::to_owned)?;
        validate_vertex_links(&out)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims;
    #[test]
    fn fan_walk_accepts_borders_and_rejects_bowties() {
        let ball=crate::prims::icosphere(1.0,2,[0.5;3]);
        assert!(links_are_single_fans(&ball));
        let open=Mesh::new(ball.v.clone(),ball.f[7..].to_vec(),[0.5;3]);
        assert_eq!(links_are_single_fans(&open),validate_vertex_links(&open).is_ok());
        let v=[[0.,0.,0.],[1.,0.,0.],[0.,1.,0.],[-1.,0.,0.],[0.,-1.,0.]].map(|p|Vec3::new(p[0],p[1],p[2])).to_vec();
        let bowtie=Mesh::new(v,vec![[0,1,2],[0,3,4]],[0.5;3]);
        assert!(!links_are_single_fans(&bowtie));
        assert!(validate_vertex_links(&bowtie).is_err());
    }
    #[test]
    fn welds_split_cube_faces_and_preserves_volume() {
        let cube=prims::box_(1.,1.,1.,[0.5;3]);
        let parts:Vec<_>=(0..cube.f.len()).map(|i|cube.subset(&[i],&format!("face{i}"))).collect();
        let split=Mesh::join(&parts);
        assert_eq!(split.v.len(),36);
        let w=split.weld_vertices(1e-6).unwrap();
        assert_eq!(w.v.len(),8);
        assert_eq!(w.f.len(),12);
        assert_eq!(w.grp().len(),12);
        assert!(w.boundary_loops().unwrap().is_empty());
        assert!((w.volume()-1.0).abs()<1e-9);
    }
    #[test]
    fn rejects_welds_that_destroy_faces() {
        let cube=prims::box_(1.,1.,1.,[0.5;3]);
        assert!(cube.weld_vertices(2.).is_err());
        assert!(cube.weld_vertices(0.).is_err());
    }
    #[test]
    fn bow_tie_vertex_is_detected() {
        let m=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y,-Vec3::X,-Vec3::Y],
            vec![[0,1,2],[0,3,4]],[0.5;3]);
        assert!(validate_vertex_links(&m).is_err());
    }
}
