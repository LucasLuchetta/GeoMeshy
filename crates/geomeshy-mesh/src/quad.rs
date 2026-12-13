//! Conservative triangle-pair recovery. No global quad retopology.
use std::collections::BTreeMap;
use crate::{Mesh,Vec3};
use crate::topology::validate_indexed;

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PolygonFace {
    /// Oriented cyclic polygon vertices, indices into the original Mesh.v.
    pub vertices:Vec<u32>,
    /// Original triangle indices, for colors/layers and auditability.
    pub source_faces:Vec<usize>,
}
#[derive(Clone,Copy)]
struct Use {face:usize,a:u32,b:u32,c:u32}

fn quality(p:[Vec3;4])->Option<f64> {
    let normal=(p[1]-p[0]).cross(p[2]-p[0])+(p[2]-p[0]).cross(p[3]-p[0]);
    let n=normal.normalize();
    if n.length()<0.5 {return None;}
    let mut worst=1.0f64;
    let mut lo=f64::INFINITY;
    let mut hi=0.0f64;
    for i in 0..4 {
        let a=p[(i+1)%4]-p[i];
        let b=p[(i+2)%4]-p[(i+1)%4];
        let len=a.length();
        let denom=len*b.length();
        if denom<=1e-20 {return None;}
        let turn=a.cross(b).dot(n)/denom;
        if !turn.is_finite()||turn<=0.08 {return None;}
        worst=worst.min(turn);
        lo=lo.min(len);
        hi=hi.max(len);
    }
    Some(worst*lo/hi)
}

impl Mesh {
    /// Greedily pair adjacent coplanar-ish triangles into convex quads.
    /// Preserve exact layer/color boundaries and original triangle provenance.
    /// Unpaired triangles are returned as 3-sided polygons. The original
    /// triangle mesh is unchanged; no topology optimization or new geometry.
    pub fn recover_quads(&self,max_angle_deg:f64,min_quality:f64)->Result<Vec<PolygonFace>,String> {
        if !max_angle_deg.is_finite()||!(0.0..=60.0).contains(&max_angle_deg)
            ||!min_quality.is_finite()||!(0.0..=1.0).contains(&min_quality)
            ||self.f.len()>500_000||self.v.len()>500_000 {
            return Err("recover_quads: angle 0..60, quality 0..1 and mesh within budget required".into());
        }
        validate_indexed(self).map_err(str::to_owned)?;
        let mut edges:BTreeMap<(u32,u32),Vec<Use>>=BTreeMap::new();
        let mut owners=vec![0usize;self.f.len()];
        for (i,g) in self.grp().iter().enumerate() { owners[g.start..g.end].fill(i); }
        for (face,&[a,b,c]) in self.f.iter().enumerate() {
            for (a,b,c) in [(a,b,c),(b,c,a),(c,a,b)] {
                edges.entry((a.min(b),a.max(b))).or_default().push(Use{face,a,b,c});
            }
        }
        let normals=self.face_normals();
        let cutoff=max_angle_deg.to_radians().cos();
        let mut candidates=Vec::new();
        for e in edges.values() {
            if e.len()!=2 {continue;}
            let (a,b)=(e[0],e[1]);
            if a.c==b.c||owners[a.face]!=owners[b.face]||self.c[a.face]!=self.c[b.face] {continue;}
            let dot=normals[a.face].dot(normals[b.face]);
            if dot+1e-12<cutoff {continue;}
            // a face: a.a -> a.b -> a.c; b face: a.b -> a.a -> b.c
            let q=[a.a,b.c,a.b,a.c];
            if let Some(score)=quality(q.map(|v|self.v[v as usize])) {
                if score>=min_quality {
                    candidates.push((score*dot,a.face,b.face,q));
                }
            }
        }
        candidates.sort_by(|a,b|b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        let mut paired=vec![false;self.f.len()];
        let mut recovered:BTreeMap<usize,PolygonFace>=BTreeMap::new();
        for (_,a,b,q) in candidates {
            if paired[a]||paired[b] {continue;}
            paired[a]=true;paired[b]=true;
            recovered.insert(a.min(b),PolygonFace{vertices:q.to_vec(),source_faces:vec![a.min(b),a.max(b)]});
        }
        for (i,&t) in self.f.iter().enumerate() {
            if !paired[i] { recovered.insert(i,PolygonFace{vertices:t.to_vec(),source_faces:vec![i]}); }
        }
        Ok(recovered.into_values().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims;
    #[test]
    fn recovers_six_cube_quads_with_complete_provenance() {
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        let q=m.recover_quads(5.,0.3).unwrap();
        assert_eq!(q.len(),6);
        assert!(q.iter().all(|f|f.vertices.len()==4));
        let mut sources:Vec<_>=q.iter().flat_map(|f|f.source_faces.iter().copied()).collect();
        sources.sort_unstable();
        assert_eq!(sources,(0..12).collect::<Vec<_>>());
        assert_eq!(q,m.recover_quads(5.,0.3).unwrap());
    }
    #[test]
    fn does_not_merge_across_color_or_concave_edges() {
        let mut m=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::new(1.,1.,0.),Vec3::Y],
            vec![[0,1,2],[0,2,3]],[0.5;3]);
        assert_eq!(m.recover_quads(5.,0.2).unwrap().len(),1);
        m.c[1]=[1.,0.,0.];
        assert_eq!(m.recover_quads(5.,0.2).unwrap().len(),2);
        m.c[1]=m.c[0];
        m.v[2]=Vec3::new(0.2,0.2,0.);
        assert_eq!(m.recover_quads(5.,0.2).unwrap().len(),2);
    }
}
