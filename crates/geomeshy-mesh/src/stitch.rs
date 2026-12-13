//! Explicit boundary-loop stitching for indexed open meshes.
use std::collections::{BTreeMap,BTreeSet};
use crate::{Group, Mesh, Rgb};
use crate::topology::validate_indexed;

impl Mesh {
    /// Directed boundary loops, in stable order by smallest unused vertex.
    /// Rejects branching/open boundary chains rather than guessing a pairing.
    pub fn boundary_loops(&self)->Result<Vec<Vec<u32>>,String> {
        validate_indexed(self).map_err(str::to_owned)?;
        let mut edges:BTreeMap<(u32,u32),Vec<(u32,u32)>>=BTreeMap::new();
        for &[a,b,c] in &self.f {
            for (a,b) in [(a,b),(b,c),(c,a)] {
                edges.entry((a.min(b),a.max(b))).or_default().push((a,b));
            }
        }
        let mut next=BTreeMap::new();
        let mut incoming=BTreeSet::new();
        for uses in edges.values().filter(|e|e.len()==1) {
            let (a,b)=uses[0];
            if next.insert(a,b).is_some() || !incoming.insert(b) {
                return Err("boundary_loops: branching boundary vertex".into());
            }
        }
        let mut loops=Vec::new();
        while let Some((&start,_))=next.iter().next() {
            let mut cur=start;
            let mut ring=Vec::new();
            loop {
                ring.push(cur);
                cur=next.remove(&cur).ok_or("boundary_loops: open chain")?;
                if cur==start { break; }
            }
            if ring.len()<3 { return Err("boundary_loops: short cycle".into()); }
            loops.push(ring);
        }
        Ok(loops)
    }

    /// Connect two equal-size directed boundary loops of this mesh. The loops
    /// are selected by boundary_loops() index. Reverse the second loop and
    /// choose the cyclic shift minimizing the sum of squared connector lengths.
    /// The strip shares vertex indices with both source surfaces.
    pub fn bridge_boundaries(&self,first:usize,second:usize,color:Rgb)->Result<Mesh,String> {
        if first==second || color.iter().any(|x|!x.is_finite()||*x<0.0||*x>1.0) {
            return Err("bridge_boundaries: distinct loop indices and valid RGB required".into());
        }
        let loops=self.boundary_loops()?;
        let a=loops.get(first).ok_or("bridge_boundaries: unknown first loop")?;
        let b=loops.get(second).ok_or("bridge_boundaries: unknown second loop")?;
        let n=a.len();
        if n!=b.len() || n>2048 {
            return Err("bridge_boundaries: equal loop sizes up to 2048 vertices required".into());
        }
        if self.f.len().saturating_add(2*n)>2_000_000 {
            return Err("bridge_boundaries: face budget exceeded".into());
        }
        let cost=|shift:usize|->f64 {
            (0..n).map(|i|{
                let d=self.v[a[i] as usize]-self.v[b[(shift+n-i)%n] as usize];
                d.dot(d)
            }).sum()
        };
        let shift=(0..n).min_by(|&x,&y|cost(x).total_cmp(&cost(y))).unwrap();
        let b:Vec<_>=(0..n).map(|i|b[(shift+n-i)%n]).collect();
        let mut out=self.clone();
        let start=out.f.len();
        for i in 0..n {
            let j=(i+1)%n;
            // Existing boundary edge is a[i] -> a[j]. The bridge uses it
            // in reverse; the reversed B loop gets the opposite orientation.
            out.f.push([a[j],a[i],b[i]]);
            out.f.push([a[j],b[i],b[j]]);
            out.c.extend([color,color]);
        }
        let mut groups=self.grp();
        let mut name="bridge".to_string();
        while groups.iter().any(|g|g.name==name) { name.push('_'); }
        groups.push(Group{name,start,end:out.f.len()});
        out.groups=Some(groups);
        validate_indexed(&out).map_err(str::to_owned)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prims,Vec3};
    #[test]
    fn joins_two_open_plates_into_closed_solid() {
        let bottom=prims::box_(1.,1.,1.,[0.5;3]).select_facing(-Vec3::Y,1.).unwrap().named("bottom");
        let top=prims::box_(1.,1.,1.,[0.5;3]).select_facing(Vec3::Y,1.).unwrap().named("top");
        let m=bottom.add(&top);
        assert_eq!(m.boundary_loops().unwrap().len(),2);
        let stitched=m.bridge_boundaries(0,1,[0.8;3]).unwrap();
        assert_eq!(stitched.f.len(),12);
        assert!(stitched.boundary_loops().unwrap().is_empty());
        assert!((stitched.volume()-1.0).abs()<1e-9);
        assert!(stitched.grp().iter().any(|g|g.name=="bridge"));
    }
    #[test]
    fn rejects_invalid_loops() {
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        assert!(m.bridge_boundaries(0,1,[0.5;3]).is_err());
        assert!(m.bridge_boundaries(0,0,[0.5;3]).is_err());
    }
}
