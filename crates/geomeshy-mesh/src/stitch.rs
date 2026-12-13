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

    /// Bridge unequal-size boundary loops using a minimum-cost monotone
    /// triangulation of the annular strip. No resampling or vertex insertion.
    /// Equal loops can also use this operator; bridge_boundaries is unchanged.
    pub fn bridge_adaptive(&self, first:usize, second:usize, color:Rgb)->Result<Mesh,String> {
        use crate::weld::validate_vertex_links;
        if first==second||color.iter().any(|x|!x.is_finite()||*x<0.0||*x>1.0) {
            return Err("bridge_adaptive: distinct loops and valid RGB required".into());
        }
        let loops=self.boundary_loops()?;
        let a=loops.get(first).ok_or("bridge_adaptive: unknown first loop")?;
        let b=loops.get(second).ok_or("bridge_adaptive: unknown second loop")?;
        let (n,m)=(a.len(),b.len());
        if n>1024||m>1024||(n+1)*(m+1)>500_000||self.f.len()+n+m>2_000_000 {
            return Err("bridge_adaptive: loop or face budget exceeded".into());
        }
        // Pick the closest pair of starting vertices; reverse B so both
        // original boundary directions oppose the generated strip.
        let mut best=(f64::INFINITY,0,0);
        for i in 0..n { for j in 0..m {
            let q=self.v[a[i] as usize]-self.v[b[j] as usize];
            let cost=q.dot(q);
            if cost<best.0 { best=(cost,i,j); }
        }}
        let a:Vec<_>=(0..=n).map(|i|a[(best.1+i)%n]).collect();
        let b:Vec<_>=(0..=m).map(|i|b[(best.2+m-i)%m]).collect();
        let idx=|i:usize,j:usize|i*(m+1)+j;
        let mut costs=vec![f64::INFINITY;(n+1)*(m+1)];
        let mut prev=vec![0u8;costs.len()];
        costs[0]=0.0;
        let score=|t:[u32;3]| {
            let [a,b,c]=t.map(|v|self.v[v as usize]);
            let area=(b-a).cross(c-a).length();
            let edge=(b-a).dot(b-a)+(c-b).dot(c-b)+(a-c).dot(a-c);
            if area<=1e-20||!area.is_finite()||!edge.is_finite() { f64::INFINITY }
            else { edge*(1.0+0.1*edge/area) }
        };
        // Forbid completing an entire ring before advancing the other.
        // Remaining ambiguous periodic cases are rejected by final topology checks.
        for i in 0..=n { for j in 0..=m {
            if (i==n&&j==0)||(i==0&&j==m) { continue; }
            let k=idx(i,j);
            if i>0 {
                let cost=costs[idx(i-1,j)]+score([a[i],a[i-1],b[j]]);
                if cost<costs[k] { costs[k]=cost;prev[k]=1; }
            }
            if j>0 {
                let cost=costs[idx(i,j-1)]+score([a[i],b[j-1],b[j]]);
                if cost<costs[k] { costs[k]=cost;prev[k]=2; }
            }
        }}
        if !costs[idx(n,m)].is_finite() { return Err("bridge_adaptive: no valid strip".into()); }
        let (mut i,mut j)=(n,m);
        let mut strip=Vec::with_capacity(n+m);
        while i>0||j>0 {
            match prev[idx(i,j)] {
                1=>{strip.push([a[i],a[i-1],b[j]]);i-=1;}
                2=>{strip.push([a[i],b[j-1],b[j]]);j-=1;}
                _=>return Err("bridge_adaptive: incomplete strip".into()),
            }
        }
        strip.reverse();
        let mut out=self.clone();
        let start=out.f.len();
        out.c.extend(std::iter::repeat(color).take(strip.len()));
        out.f.extend(strip);
        let mut groups=self.grp();
        let mut name="bridge".to_string();
        while groups.iter().any(|g|g.name==name) { name.push('_'); }
        groups.push(Group{name,start,end:out.f.len()});
        out.groups=Some(groups);
        validate_vertex_links(&out)?;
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
    fn adaptive_bridge_closes_unequal_disk_rims() {
        fn disk(n:usize,y:f64,up:bool)->Mesh {
            let mut v=vec![Vec3::new(0.,y,0.)];
            for i in 0..n {
                let a=i as f64*std::f64::consts::TAU/n as f64;
                v.push(Vec3::new(a.cos(),y,a.sin()));
            }
            let f=(0..n).map(|i|{
                let (a,b)=((i+1) as u32,((i+1)%n+1) as u32);
                if up {[0,b,a]} else {[0,a,b]}
            }).collect();
            Mesh::new(v,f,[0.5;3])
        }
        let m=disk(7,0.,false).add(&disk(12,1.,true));
        let out=m.bridge_adaptive(0,1,[0.5;3]).unwrap();
        assert_eq!(out.f.len(),38);
        assert!(out.boundary_loops().unwrap().is_empty());
        assert!(out.volume()>2.0);
    }

    #[test]
    fn rejects_invalid_loops() {
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        assert!(m.bridge_boundaries(0,1,[0.5;3]).is_err());
        assert!(m.bridge_boundaries(0,0,[0.5;3]).is_err());
    }
}
