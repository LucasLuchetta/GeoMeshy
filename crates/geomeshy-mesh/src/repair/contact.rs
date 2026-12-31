//! Conservative floating-point triangle contact queries and guarded planar caps.
//! Shared-index pairs are excluded; this is not an exact intersection proof.
use super::{Mesh,Vec3,layout,face_valid};
use crate::Rgb;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FaceContact{pub first:usize,pub second:usize,pub coplanar:bool}
#[derive(Clone,Debug)]
pub struct ContactReport{pub pairs:Vec<FaceContact>,pub truncated:bool,pub candidate_tests:usize}
#[derive(Clone,Copy)]
struct Tri{index:usize,ids:[u32;3],p:[Vec3;3],lo:Vec3,hi:Vec3}
fn tri(m:&Mesh,i:usize)->Tri{
    let ids=m.f[i];let p=ids.map(|v|m.v[v as usize]);
    Tri{index:i,ids,p,lo:p[0].min(p[1]).min(p[2]),hi:p[0].max(p[1]).max(p[2])}
}
fn unit(v:Vec3)->Option<Vec3>{
    let n=v.length();
    (n.is_finite()&&n>1e-14).then(||v/n)
}
/// SAT: triangle normals, cross-products of edge directions, plus in-plane
/// edge normals (needed for coplanar triangles). Axes normalized so tolerance
/// has length units. Boundary contacts are deliberately considered hits.
fn contact(a:&Tri,b:&Tri,tol:f64)->Option<bool>{
    // Local translation reduces cancellation at large world coordinates.
    let p=a.p.map(|v|v-a.p[0]);let q=b.p.map(|v|v-a.p[0]);
    let ea=[p[1]-p[0],p[2]-p[1],p[0]-p[2]];
    let eb=[q[1]-q[0],q[2]-q[1],q[0]-q[2]];
    let ea=ea.map(|v|v/v.length());let eb=eb.map(|v|v/v.length());
    // Valid faces have nonzero edges; very skinny faces can require
    // treating an ill-conditioned normal as ambiguous (conservative hit).
    let na=unit(ea[0].cross(ea[1]));
    let nb=unit(eb[0].cross(eb[1]));
    let separated=|axis:Vec3|{
        let Some(n)=unit(axis) else{return false;};
        let a=p.map(|v|v.dot(n));let b=q.map(|v|v.dot(n));
        let range=|a:[f64;3]|(a.into_iter().fold(f64::INFINITY,f64::min),a.into_iter().fold(f64::NEG_INFINITY,f64::max));
        let (al,ah)=range(a);let (bl,bh)=range(b);
        ah+tol<bl||bh+tol<al
    };
    for n in [na,nb].into_iter().flatten(){
        if separated(n){return None;}
        for e in ea.into_iter().chain(eb){if separated(n.cross(e)){return None;}}
    }
    for u in ea{for v in eb{if separated(u.cross(v)){return None;}}}
    let coplanar=match (na,nb){
        (Some(n),Some(m))=>n.cross(m).length()<=1e-8&&q.iter().all(|v|v.dot(n).abs()<=tol),
        _=>false,
    };
    Some(coplanar)
}
fn scan(m:&Mesh,tol:f64,max_hits:usize,first_new:usize)->Result<ContactReport,String>{
    layout(m)?;
    if !tol.is_finite()||!(0.0..=1e3).contains(&tol)||!(1..=50_000).contains(&max_hits)
        ||m.f.len()>200_000||m.f.is_empty()||m.f.iter().any(|&f|!face_valid(m,f,0.)){
        return Err("self_intersections: valid triangles, tolerance 0..1000, 1..50k hits and <=200k faces required".into());
    }
    let mut tris:Vec<_>=(0..m.f.len()).map(|i|tri(m,i)).collect();
    let lo=tris.iter().fold(tris[0].lo,|p,t|p.min(t.lo));
    let hi=tris.iter().fold(tris[0].hi,|p,t|p.max(t.hi));
    let span=(hi-lo).to_array();
    let axis=(0..3).max_by(|&a,&b|span[a].total_cmp(&span[b])).unwrap();
    tris.sort_by(|a,b|a.lo.to_array()[axis].total_cmp(&b.lo.to_array()[axis]).then(a.index.cmp(&b.index)));
    let mut out=ContactReport{pairs:Vec::new(),truncated:false,candidate_tests:0};
    let mut sweep_tests=0usize;
    for (i,a) in tris.iter().enumerate(){
        for b in &tris[i+1..]{
            if b.lo.to_array()[axis]>a.hi.to_array()[axis]+tol{break;}
            sweep_tests+=1;
            if sweep_tests>10_000_000{return Err("self_intersections: broad-phase budget exceeded; split mesh or reduce density".into());}
            if a.index<first_new&&b.index<first_new{continue;}
            if a.ids.iter().any(|v|b.ids.contains(v)){continue;}
            if (0..3).any(|k|a.hi.to_array()[k]+tol<b.lo.to_array()[k]||b.hi.to_array()[k]+tol<a.lo.to_array()[k]){continue;}
            out.candidate_tests+=1;
            if let Some(coplanar)=contact(a,b,tol){
                if out.pairs.len()==max_hits{out.truncated=true;return Ok(out);}
                out.pairs.push(FaceContact{first:a.index.min(b.index),second:a.index.max(b.index),coplanar});
            }
        }
    }
    out.pairs.sort_by_key(|p|(p.first,p.second));Ok(out)
}
#[derive(Clone,Copy,Debug)]
pub struct BoundaryInfo{
    pub index:usize,pub vertices:usize,pub perimeter:f64,pub diameter:f64,
    pub max_planarity_error:Option<f64>,
}
#[derive(Clone,Copy,Debug)]
pub struct FillOptions{
    pub max_perimeter:f64,pub max_vertices:usize,pub planarity:f64,
    pub max_holes:usize,pub contact_tolerance:f64,pub color:Rgb,
}
impl Default for FillOptions{
    fn default()->Self{Self{max_perimeter:0.1,max_vertices:64,planarity:0.001,max_holes:8,contact_tolerance:1e-9,color:[0.8;3]}}
}
#[derive(Clone,Debug)]
pub struct FillReport{
    pub mesh:Mesh,pub filled:usize,pub skipped:usize,
    pub rejected:Vec<(usize,String)>,
}
fn boundary(m:&Mesh,index:usize,r:&[u32])->BoundaryInfo{
    let p:Vec<_>=r.iter().map(|&v|m.v[v as usize]).collect();
    let origin=p[0];let mut n=Vec3::ZERO;let mut perimeter=0.;
    for i in 0..p.len(){
        let j=(i+1)%p.len();perimeter+=(p[i]-p[j]).length();
        n+=(p[i]-origin).cross(p[j]-origin);
    }
    let lo=p.iter().copied().fold(origin,Vec3::min);let hi=p.iter().copied().fold(origin,Vec3::max);
    let error=if n.length()>1e-20{let n=n/n.length();Some(p.iter().map(|&p|(p-origin).dot(n).abs()).fold(0.,f64::max))}else{None};
    BoundaryInfo{index,vertices:p.len(),perimeter,diameter:(hi-lo).length(),max_planarity_error:error}
}
impl Mesh{
    /// Pairs of faces, one of each mesh, that cut each other. Conservative like
    /// [`Mesh::self_intersections`]; a mesh wholly inside the other cuts nothing.
    pub fn crossings(&self,other:&Mesh)->Result<usize,String>{
        if [self,other].iter().any(|m|m.f.is_empty()||m.f.len()>200_000){return Err("crossings: 1 to 200k faces in each mesh required".into());}
        let list=|m:&Mesh|->Vec<Tri>{
            let mut t:Vec<_>=(0..m.f.len()).filter(|&i|face_valid(m,m.f[i],0.)).map(|i|tri(m,i)).collect();
            t.sort_by(|a,b|a.lo.y.total_cmp(&b.lo.y));t
        };
        let (a,b)=(list(self),list(other));
        let tall=b.iter().map(|t|t.hi.y-t.lo.y).fold(0.,f64::max);
        Ok(a.iter().map(|t|{
            let from=b.partition_point(|q|q.lo.y<t.lo.y-tall);
            b[from..].iter().take_while(|q|q.lo.y<=t.hi.y).filter(|q|
                !(0..3).any(|k|t.hi.to_array()[k]<q.lo.to_array()[k]||q.hi.to_array()[k]<t.lo.to_array()[k])&&contact(t,q,0.).is_some()).count()
        }).sum())
    }
    /// Detect contacts between faces sharing NO vertex index. This
    /// includes disconnected overlapping shells and coplanar duplicates,
    /// but skips all topologically adjacent pairs even if they overlap
    /// beyond the shared edge. No exact-predicate or containment proof.
    pub fn self_intersections(&self,tolerance:f64,max_hits:usize)->Result<ContactReport,String>{
        scan(self,tolerance,max_hits,0)
    }
    /// Diagnostic recoloring only. A truncated result may highlight
    /// only a subset of problem faces.
    pub fn intersection_preview(&self,tolerance:f64,max_hits:usize)->Result<Mesh,String>{
        let report=self.self_intersections(tolerance,max_hits)?;
        let mut m=self.clone();
        for p in report.pairs{
            let color=if p.coplanar{[1.,0.55,0.08]}else{[1.,0.06,0.08]};
            m.c[p.first]=color;m.c[p.second]=color;
        }
        Ok(m)
    }
    /// Inspect existing directed boundary loops. Diameter is the
    /// bounding-box diagonal (an upper bound, not exact diameter).
    pub fn boundary_info(&self)->Result<Vec<BoundaryInfo>,String>{
        layout(self)?;crate::weld::validate_vertex_links(self)?;
        Ok(self.boundary_loops()?.iter().enumerate().map(|(i,r)|boundary(self,i,r)).collect())
    }
    /// Fill small approximately planar loops using the existing ear
    /// clipper. Only explicitly eligible loops are attempted. Preserve
    /// source indices and reject caps that create duplicate faces,
    /// invalid links or detected new contacts with nonadjacent faces.
    /// Existing unrelated intersections do not block an otherwise valid cap.
    pub fn fill_small_holes(&self,o:FillOptions)->Result<FillReport,String>{
        layout(self)?;crate::weld::validate_vertex_links(self)?;
        if !o.max_perimeter.is_finite()||o.max_perimeter<=0.||!(3..=512).contains(&o.max_vertices)
            ||!o.planarity.is_finite()||o.planarity<0.||!(1..=32).contains(&o.max_holes)
            ||!o.contact_tolerance.is_finite()||!(0.0..=1e3).contains(&o.contact_tolerance)
            ||o.color.iter().any(|x|!x.is_finite()||!(0.0..=1.0).contains(x))
            ||self.f.len()>190_000{
            return Err("fill_small_holes: invalid limits, color or mesh budget".into());
        }
        let loops=self.boundary_loops()?;
        if loops.len()>4096{return Err("fill_small_holes: boundary count exceeds budget".into());}
        let mut out=FillReport{mesh:self.clone(),filled:0,skipped:0,rejected:Vec::new()};
        let mut attempted=0;
        for (index,ring) in loops.iter().enumerate(){
            let info=boundary(self,index,ring);
            if info.perimeter>o.max_perimeter||info.vertices>o.max_vertices
                ||info.max_planarity_error.map_or(true,|v|v>o.planarity+1e-12)||attempted>=o.max_holes{
                out.skipped+=1;continue;
            }
            attempted+=1;
            // fill_boundary never changes vertex indices; find the original
            // directed ring among the remaining loops.
            let now=out.mesh.boundary_loops()?;
            let i=now.iter().position(|r|r==ring).ok_or("fill_small_holes: source boundary changed unexpectedly")?;
            let start=out.mesh.f.len();
            let attempt=(||{
                let candidate=out.mesh.fill_boundary(i,o.planarity,o.color)?;
                let q=candidate.repair_audit(0.)?;
                if q.duplicate_faces>0||!q.valid_vertex_links{return Err("cap creates duplicate or invalid faces".into());}
                let contacts=scan(&candidate,o.contact_tolerance,1,start)?;
                if !contacts.pairs.is_empty(){return Err("cap contacts another nonadjacent triangle".into());}
                Ok(candidate)
            })();
            match attempt{
                Ok(mesh)=>{out.mesh=mesh;out.filled+=1;}
                Err(e)=>out.rejected.push((index,e)),
            }
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::prims;
    fn triangle(p:[Vec3;3])->Mesh{Mesh::new(p.to_vec(),vec![[0,1,2]],[0.5;3])}
    #[test]
    fn crossing_coplanar_and_separated_triangles(){
        let a=triangle([Vec3::ZERO,Vec3::X,Vec3::Y]);
        let b=triangle([Vec3::new(0.2,0.2,-1.),Vec3::new(0.2,0.2,1.),Vec3::new(0.7,0.2,0.)]);
        let q=a.add(&b).self_intersections(1e-9,10).unwrap();
        assert_eq!(q.pairs,vec![FaceContact{first:0,second:1,coplanar:false}]);
        let c=triangle([Vec3::new(0.1,0.1,0.),Vec3::new(0.3,0.1,0.),Vec3::new(0.1,0.3,0.)]);
        assert!(a.add(&c).self_intersections(1e-9,10).unwrap().pairs[0].coplanar);
        let d=triangle([Vec3::new(0.9,0.9,0.),Vec3::new(1.5,0.9,0.),Vec3::new(0.9,1.5,0.)]);
        assert!(a.add(&d).self_intersections(1e-9,10).unwrap().pairs.is_empty());
        let q=a.add(&a).add(&a).self_intersections(1e-9,1).unwrap();
        assert_eq!(q.pairs.len(),1);assert!(q.truncated);
    }
    #[test]
    fn manifold_cube_has_no_nonadjacent_contacts(){
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        assert!(m.self_intersections(1e-9,10).unwrap().pairs.is_empty());
        let q=m.add(&m.move_by(0.3,0.3,0.3)).self_intersections(1e-9,100).unwrap();
        assert!(!q.pairs.is_empty());
    }
    fn open_box()->Mesh{
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        let f=(0..m.f.len()).filter(|&i|m.face_cross(i).normalize().dot(Vec3::Y)<0.99).map(|i|m.f[i]).collect();
        Mesh::new(m.v,f,[0.5;3])
    }
    #[test]
    fn small_hole_fill_closes_box_with_attributes(){
        let m=open_box();let q=m.boundary_info().unwrap();
        assert_eq!(q.len(),1);assert_eq!(q[0].vertices,4);assert!((q[0].perimeter-4.).abs()<1e-12);
        assert_eq!(m.fill_small_holes(FillOptions::default()).unwrap().skipped,1);
        let q=m.fill_small_holes(FillOptions{max_perimeter:4.1,..Default::default()}).unwrap();
        assert_eq!(q.filled,1);assert_eq!(q.mesh.f.len(),12);
        assert!(q.mesh.boundary_loops().unwrap().is_empty());
        assert!((q.mesh.volume()-1.).abs()<1e-10);
    }
    #[test]
    fn rejects_cap_intersecting_disconnected_surface(){
        let m=open_box().add(&triangle([Vec3::new(-0.1,0.3,0.),Vec3::new(-0.1,0.7,0.),Vec3::new(0.1,0.5,0.)]));
        let q=m.fill_small_holes(FillOptions{max_perimeter:4.1,max_holes:1,..Default::default()}).unwrap();
        assert_eq!(q.filled,0);assert_eq!(q.rejected.len(),1);
        assert_eq!(q.mesh.f,m.f);
    }
}
