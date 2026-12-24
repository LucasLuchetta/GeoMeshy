//! Immutable triangle BVH, reusable for spatial queries and surface transfer.
//! Queries work on triangle soups as well as manifold meshes.
use std::sync::Arc;
use crate::{Mesh, Vec3};

const LEAF:usize=8;
const MAX_TRIANGLES:usize=500_000;
fn finite(p:Vec3)->bool {p.x.is_finite()&&p.y.is_finite()&&p.z.is_finite()}
fn component(p:Vec3,i:usize)->f64 {p.to_array()[i]}

#[derive(Clone,Copy,Debug)]
struct Bounds {lo:Vec3,hi:Vec3}
impl Bounds {
    fn triangle(p:[Vec3;3])->Self {
        Self{lo:p[0].min(p[1]).min(p[2]),hi:p[0].max(p[1]).max(p[2])}
    }
    fn union(self,b:Self)->Self {Self{lo:self.lo.min(b.lo),hi:self.hi.max(b.hi)}}
    fn distance2(self,p:Vec3)->f64 {
        let q=(self.lo-p).max(p-self.hi).max(Vec3::ZERO);
        q.dot(q)
    }
    #[inline]
    fn ray_entry(self,o:Vec3,d:Vec3,max:f64)->Option<f64> {
        let (mut lo,mut hi)=(0.0f64,max);
        for i in 0..3 {
            let (p,v,a,b)=(component(o,i),component(d,i),component(self.lo,i),component(self.hi,i));
            if v==0.0 {
                if p<a||p>b {return None;}
            } else {
                let (t0,t1)=((a-p)/v,(b-p)/v);
                lo=lo.max(t0.min(t1));
                hi=hi.min(t0.max(t1));
                if lo>hi {return None;}
            }
        }
        Some(lo)
    }
}

#[derive(Clone,Copy,Debug)]
struct Triangle {p:[Vec3;3],normal:Vec3,bounds:Bounds,center:Vec3,face:usize}
#[derive(Debug)]
enum Node {
    Leaf{bounds:Bounds,start:usize,end:usize},
    Branch{bounds:Bounds,left:usize,right:usize},
}
impl Node {
    fn bounds(&self)->Bounds {
        match *self {Self::Leaf{bounds,..}|Self::Branch{bounds,..}=>bounds}
    }
}
#[derive(Debug)]
struct Data {triangles:Vec<Triangle>,nodes:Vec<Node>,root:usize}

/// The face index always refers to the input mesh at the time of construction.
/// Barycentric coordinates follow the original triangle index order.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SurfaceHit {
    pub face:usize,
    pub point:Vec3,
    pub normal:Vec3,
    pub barycentric:[f64;3],
    pub distance:f64,
}

/// Cheap clone; owns a snapshot, not a live reference to a mutable mesh.
#[derive(Clone,Debug)]
pub struct Bvh(Arc<Data>);

fn build(tris:&mut [Triangle],offset:usize,nodes:&mut Vec<Node>)->usize {
    let bounds=tris.iter().skip(1).fold(tris[0].bounds,|b,t|b.union(t.bounds));
    let node=if tris.len()<=LEAF {
        Node::Leaf{bounds,start:offset,end:offset+tris.len()}
    } else {
        let (mut lo,mut hi)=(tris[0].center,tris[0].center);
        for t in &tris[1..] {lo=lo.min(t.center);hi=hi.max(t.center);}
        let size=hi-lo;
        let axis=if size.x>=size.y&&size.x>=size.z {0}else if size.y>=size.z {1}else{2};
        let mid=tris.len()/2;
        tris.select_nth_unstable_by(mid,|a,b|
            component(a.center,axis).total_cmp(&component(b.center,axis)).then(a.face.cmp(&b.face)));
        let (a,b)=tris.split_at_mut(mid);
        let left=build(a,offset,nodes);
        let right=build(b,offset+mid,nodes);
        Node::Branch{bounds,left,right}
    };
    let i=nodes.len();
    nodes.push(node);
    i
}

// Closest point on a triangle: evaluate the interior orthogonal projection,
// then all three clamped edge projections. The winning barycentric coordinates
// can interpolate arbitrary vertex data (UVs, skin weights, colors).
fn closest(t:&Triangle,p:Vec3)->SurfaceHit {
    let [a,b,c]=t.p;
    let (ab,ac)=(b-a,c-a);
    let mut best=(a,[1.0,0.0,0.0],(p-a).dot(p-a));
    let cross=ab.cross(ac);
    let denom=cross.dot(cross);
    let q=p-t.normal*(p-a).dot(t.normal);
    let v=(q-a).cross(ac).dot(cross)/denom;
    let w=ab.cross(q-a).dot(cross)/denom;
    let u=1.0-v-w;
    if u>=0.0&&v>=0.0&&w>=0.0 {
        best=(q,[u,v,w],(p-q).dot(p-q));
    }
    for (i,j) in [(0usize,1usize),(1,2),(2,0)] {
        let (a,b)=(t.p[i],t.p[j]);
        let e=b-a;
        let s=((p-a).dot(e)/e.dot(e)).clamp(0.0,1.0);
        let q=a+e*s;
        let d2=(p-q).dot(p-q);
        if d2<best.2 {
            let mut bary=[0.0;3];bary[i]=1.0-s;bary[j]=s;
            best=(q,bary,d2);
        }
    }
    SurfaceHit{face:t.face,point:best.0,normal:t.normal,barycentric:best.1,distance:best.2.sqrt()}
}

fn ray_triangle(t:&Triangle,o:Vec3,d:Vec3,max:f64,cull:bool)->Option<SurfaceHit> {
    let [a,b,c]=t.p;
    let (e1,e2)=(b-a,c-a);
    let h=d.cross(e2);
    let det=e1.dot(h);
    // Relative angular threshold: independent of triangle scale.
    let eps=e1.cross(e2).length()*1e-12;
    if (cull&&det<=eps)||det.abs()<=eps {return None;}
    let s=o-a;
    let u=s.dot(h)/det;
    let q=s.cross(e1);
    let v=d.dot(q)/det;
    if u< -1e-12||v< -1e-12||u+v>1.0+1e-12 {return None;}
    let distance=e2.dot(q)/det;
    if !distance.is_finite()||distance<0.0||distance>max {return None;}
    let mut bary=[(1.0-u-v).max(0.0),u.max(0.0),v.max(0.0)];
    let sum=bary.iter().sum::<f64>();
    for w in &mut bary {*w/=sum;}
    Some(SurfaceHit{face:t.face,point:o+d*distance,normal:t.normal,barycentric:bary,distance})
}

/// Distance part of [`ray_triangle`], both sides.
#[inline]
fn ray_distance(t:&Triangle,o:Vec3,d:Vec3,max:f64)->Option<f64> {
    let (e1,e2)=(t.p[1]-t.p[0],t.p[2]-t.p[0]);
    let h=d.cross(e2);
    let det=e1.dot(h);
    let s=o-t.p[0];
    let u=s.dot(h)/det;
    if !(-1e-12..=1.0+1e-12).contains(&u) {return None;}
    let q=s.cross(e1);
    let v=d.dot(q)/det;
    if v< -1e-12||u+v>1.0+1e-12 {return None;}
    let x=e2.dot(q)/det;
    if !x.is_finite()||x<0.0||x>max||det.abs()<=e1.cross(e2).length()*1e-12 {return None;}
    Some(x)
}

fn better(h:&SurfaceHit,best:&Option<SurfaceHit>)->bool {
    best.as_ref().map_or(true,|b|h.distance<b.distance||(h.distance==b.distance&&h.face<b.face))
}
fn validate_query(p:Vec3,max:f64)->Result<(),String> {
    if !finite(p)||p.to_array().iter().any(|x|x.abs()>1e12)||!max.is_finite()||max<0.0||max>1e13 {
        return Err("BVH: finite bounded coordinates and max distance in 0..1e13 required".into());
    }
    Ok(())
}
impl Bvh {
    pub fn new(mesh:&Mesh)->Result<Self,String> {
        if mesh.f.is_empty()||mesh.f.len()>MAX_TRIANGLES||mesh.v.len()>1_000_000 {
            return Err("BVH: nonempty mesh with at most 500k triangles / 1M vertices required".into());
        }
        let mut triangles=Vec::with_capacity(mesh.f.len());
        for (face,t) in mesh.f.iter().enumerate() {
            if t.iter().any(|&i|i as usize>=mesh.v.len()) {
                return Err(format!("BVH: invalid vertex index in face {face}"));
            }
            let p=t.map(|i|mesh.v[i as usize]);
            if p.iter().any(|&p|!finite(p)||p.to_array().iter().any(|x|x.abs()>1e12)) {
                return Err(format!("BVH: invalid position in face {face}"));
            }
            let normal=(p[1]-p[0]).cross(p[2]-p[0]);
            let area=normal.length();
            if !area.is_finite()||area<=1e-20 {
                return Err(format!("BVH: degenerate face {face}"));
            }
            triangles.push(Triangle{p,normal:normal/area,bounds:Bounds::triangle(p),
                center:(p[0]+p[1]+p[2])/3.0,face});
        }
        let mut nodes=Vec::new();
        let root=build(&mut triangles,0,&mut nodes);
        Ok(Self(Arc::new(Data{triangles,nodes,root})))
    }
    pub fn triangle_count(&self)->usize {self.0.triangles.len()}
    pub fn node_count(&self)->usize {self.0.nodes.len()}

    /// Nearest surface point within max distance; exact triangle distance,
    /// not nearest vertex. Equal-distance hits favor the lowest face index.
    pub fn nearest(&self,p:Vec3,max:f64)->Result<Option<SurfaceHit>,String> {
        validate_query(p,max)?;
        let data=&self.0;
        let mut best=None;
        let mut limit=max;
        let mut stack=vec![data.root];
        while let Some(i)=stack.pop() {
            let n=&data.nodes[i];
            if n.bounds().distance2(p)>limit*limit+1e-14*limit*limit {continue;}
            match *n {
                Node::Leaf{start,end,..}=>{
                    for t in &data.triangles[start..end] {
                        let hit=closest(t,p);
                        if hit.distance<=limit&&better(&hit,&best) {limit=hit.distance;best=Some(hit);}
                    }
                }
                Node::Branch{left,right,..}=>{
                    let a=data.nodes[left].bounds().distance2(p);
                    let b=data.nodes[right].bounds().distance2(p);
                    if a<=b {stack.push(right);stack.push(left);}
                    else {stack.push(left);stack.push(right);}
                }
            }
        }
        Ok(best)
    }

    /// Distance of the closest hit from either side, for many short rays. `d` must be a
    /// unit vector. Same triangles and distances as [`Bvh::raycast`], without its report.
    pub fn first_hit(&self,o:Vec3,d:Vec3,max:f64)->Option<f64> {
        let data=&self.0;
        // The exact box test of `raycast`: rays that start on a touching surface are decided
        // by the last bit, and shading must not depend on which query was used.
        let enter=|i:u32,far:f64| data.nodes[i as usize].bounds().ray_entry(o,d,far).unwrap_or(f64::INFINITY);
        let mut best=None;
        let mut limit=max;
        let mut stack=[(0u32,0.0f64);64];
        stack[0]=(data.root as u32,enter(data.root as u32,max));
        let mut top=1;
        while top>0 {
            top-=1;
            let (i,near)=stack[top];
            if near>limit {continue;}
            match data.nodes[i as usize] {
                Node::Leaf{start,end,..}=>for t in &data.triangles[start..end] {
                    if let Some(x)=ray_distance(t,o,d,limit) {limit=x;best=Some(x);}
                },
                Node::Branch{left,right,..}=>{
                    let (l,r)=((left as u32,enter(left as u32,limit)),(right as u32,enter(right as u32,limit)));
                    for c in if l.1<=r.1 {[r,l]}else{[l,r]} {
                        if c.1<f64::INFINITY {stack[top]=c;top+=1;}
                    }
                }
            }
        }
        best
    }

    /// Closest nonnegative ray hit. Direction is normalized, so distance is
    /// always in world meters. Optional backface culling uses source winding.
    pub fn raycast(&self,o:Vec3,direction:Vec3,max:f64,cull:bool)->Result<Option<SurfaceHit>,String> {
        validate_query(o,max)?;
        let len=direction.length();
        if !finite(direction)||!len.is_finite()||len<=1e-12 {
            return Err("BVH: ray direction must be finite and nonzero".into());
        }
        let d=direction/len;
        let data=&self.0;
        let mut best=None;
        let mut limit=max;
        let mut stack=vec![data.root];
        while let Some(i)=stack.pop() {
            let n=&data.nodes[i];
            if n.bounds().ray_entry(o,d,limit).is_none() {continue;}
            match *n {
                Node::Leaf{start,end,..}=>{
                    for t in &data.triangles[start..end] {
                        if let Some(h)=ray_triangle(t,o,d,limit,cull) {
                            if better(&h,&best) {limit=h.distance;best=Some(h);}
                        }
                    }
                }
                Node::Branch{left,right,..}=>{
                    let a=data.nodes[left].bounds().ray_entry(o,d,limit);
                    let b=data.nodes[right].bounds().ray_entry(o,d,limit);
                    match (a,b) {
                        (Some(a),Some(b))=>if a<=b {stack.push(right);stack.push(left);}
                            else {stack.push(left);stack.push(right);},
                        (Some(_),None)=>stack.push(left),
                        (None,Some(_))=>stack.push(right),
                        _=>{}
                    }
                }
            }
        }
        Ok(best)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims;
    #[test]
    fn nearest_returns_interior_edge_and_barycentric_provenance() {
        let m=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y],vec![[0,1,2]],[0.5;3]);
        let b=Bvh::new(&m).unwrap();
        let h=b.nearest(Vec3::new(0.2,0.3,1.),2.).unwrap().unwrap();
        assert!((h.point-Vec3::new(0.2,0.3,0.)).length()<1e-12);
        assert!((h.distance-1.).abs()<1e-12);
        assert!((h.barycentric[0]-0.5).abs()<1e-12);
        let h=b.nearest(Vec3::new(1.,1.,0.),2.).unwrap().unwrap();
        assert!((h.point-Vec3::new(0.5,0.5,0.)).length()<1e-12);
        assert!(b.nearest(Vec3::Z,0.5).unwrap().is_none());
    }
    #[test]
    fn raycast_respects_range_culling_and_direction_length() {
        let m=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y],vec![[0,1,2]],[0.5;3]);
        let b=Bvh::new(&m).unwrap();
        let p=Vec3::new(0.2,0.3,1.);
        let h=b.raycast(p,-Vec3::Z*5.,2.,true).unwrap().unwrap();
        assert_eq!(h.face,0);
        assert!((h.distance-1.).abs()<1e-12);
        assert!(b.raycast(p,-Vec3::Z,0.5,false).unwrap().is_none());
        assert!(b.raycast(Vec3::new(0.2,0.3,-1.),Vec3::Z,2.,true).unwrap().is_none());
        assert!(b.raycast(p,Vec3::X,2.,false).unwrap().is_none());
    }
    #[test]
    fn accelerated_nearest_and_ray_match_brute_force() {
        let m=prims::icosphere(1.,3,[0.5;3]);
        let b=Bvh::new(&m).unwrap();
        assert!(b.node_count()>1);
        for i in 0..40 {
            let p=Vec3::new((i as f64*0.83).sin()*2.,(i as f64*0.42).cos()*2.,0.7);
            let h=b.nearest(p,10.).unwrap().unwrap();
            let expected=b.0.triangles.iter().map(|t|closest(t,p))
                .min_by(|a,b|a.distance.total_cmp(&b.distance).then(a.face.cmp(&b.face))).unwrap();
            assert!((h.distance-expected.distance).abs()<1e-10);
            let direction=(-p).normalize();
            let h=b.raycast(p,direction,10.,false).unwrap();
            let expected=b.0.triangles.iter().filter_map(|t|ray_triangle(t,p,direction,10.,false))
                .min_by(|a,b|a.distance.total_cmp(&b.distance).then(a.face.cmp(&b.face)));
            assert_eq!(h.is_some(),expected.is_some());
            assert_eq!(b.first_hit(p,direction/direction.length(),10.),h.map(|h|h.distance));
            if let (Some(a),Some(b))=(h,expected) {assert!((a.distance-b.distance).abs()<1e-10);}
        }
    }
    #[test]
    fn first_hit_matches_raycast_on_axis_aligned_rays() {
        // Grid-aligned boxes put many origins exactly on slab planes.
        let mut m=Mesh::default();
        for i in 0..60 {
            let p=prims::box_(0.5,0.5,0.5,[0.5;3]);
            let at=m.v.len() as u32;
            m.v.extend(p.v.iter().map(|&v|v+Vec3::new((i%5) as f64,(i/5%4) as f64,(i/20) as f64)*0.75));
            m.f.extend(p.f.iter().map(|f|f.map(|x|x+at)));
        }
        let m=Mesh::new(m.v,m.f,[0.5;3]);
        let b=Bvh::new(&m).unwrap();
        let mut hits=0;
        for i in 0..2000 {
            let o=Vec3::new((i%13) as f64,(i/13%11) as f64,(i/143) as f64)*0.25-Vec3::new(0.25,0.25,0.25);
            for d in [Vec3::X,-Vec3::X,Vec3::Y,-Vec3::Z,Vec3::new(0.6,0.0,0.8),Vec3::new(0.48,-0.6,0.64)] {
                let d=d/d.length();
                let h=b.raycast(o,d,3.,false).unwrap().map(|h|h.distance);
                assert_eq!(h,b.first_hit(o,d/d.length(),3.),"{o:?} {d:?}");
                hits+=h.is_some() as usize;
            }
        }
        assert!(hits>1000);
    }
    #[test]
    fn snapshot_and_invalid_input() {
        let mut m=prims::box_(1.,1.,1.,[0.5;3]);
        let b=Bvh::new(&m).unwrap();
        m.v[0]=Vec3::new(100.,100.,100.);
        assert!((b.nearest(Vec3::new(0.,0.,2.),3.).unwrap().unwrap().distance-1.5).abs()<1e-12);
        assert!(b.raycast(Vec3::ZERO,Vec3::ZERO,1.,false).is_err());
        assert!(b.nearest(Vec3::ZERO,-1.).is_err());
        assert!(Bvh::new(&Mesh::default()).is_err());
    }
}

impl Bvh {
    /// Bounds of referenced triangles only.
    pub fn bounds(&self)->(Vec3,Vec3){
        let b=self.0.nodes[self.0.root].bounds();
        (b.lo,b.hi)
    }
    /// All triangle hits, sorted by distance and original face index.
    /// Coincident hits on shared edges are deliberately NOT deduplicated.
    pub fn raycast_all(&self,o:Vec3,direction:Vec3,max:f64,cull:bool)->Result<Vec<SurfaceHit>,String>{
        validate_query(o,max)?;
        let len=direction.length();
        if !finite(direction)||!len.is_finite()||len<=1e-12{
            return Err("BVH: invalid ray direction".into());
        }
        let d=direction/len;
        let data=&self.0;
        let mut hits=Vec::new();
        let mut stack=vec![data.root];
        while let Some(i)=stack.pop(){
            let n=&data.nodes[i];
            if n.bounds().ray_entry(o,d,max).is_none(){continue;}
            match *n{
                Node::Leaf{start,end,..}=>{
                    hits.extend(data.triangles[start..end].iter().filter_map(|t|ray_triangle(t,o,d,max,cull)));
                }
                Node::Branch{left,right,..}=>{stack.push(right);stack.push(left);}
            }
        }
        hits.sort_by(|a,b|a.distance.total_cmp(&b.distance).then(a.face.cmp(&b.face)));
        Ok(hits)
    }
    // Allocation-free crossing count except for traversal stack. Reject
    // edge/vertex hits rather than counting shared triangles twice.
    fn parity(&self,o:Vec3,d:Vec3)->Option<bool>{
        let data=&self.0;
        let mut odd=false;
        let mut stack=vec![data.root];
        while let Some(i)=stack.pop(){
            let n=&data.nodes[i];
            if n.bounds().ray_entry(o,d,1e13).is_none(){continue;}
            match *n{
                Node::Leaf{start,end,..}=>{
                    for t in &data.triangles[start..end]{
                        if let Some(h)=ray_triangle(t,o,d,1e13,false){
                            if h.distance==0.||h.barycentric.iter().any(|&x|x<=1e-9){return None;}
                            odd=!odd;
                        }
                    }
                }
                Node::Branch{left,right,..}=>{stack.push(right);stack.push(left);}
            }
        }
        Some(odd)
    }
    pub fn unsigned_distance(&self,p:Vec3)->Result<f64,String>{
        self.nearest(p,1e13)?.map(|h|h.distance).ok_or("BVH: no nearest triangle".into())
    }
}

/// Validated closed indexed surface, with orientation-independent even/odd
/// classification. Requires consistent winding locally, but global
/// self-intersections, overlapping components and coincident surfaces are
/// NOT detected. Nested shells follow parity (alternating solid and void).
#[derive(Clone,Debug)]
pub struct SolidIndex{bvh:Bvh,epsilon:f64}
impl SolidIndex{
    pub fn new(mesh:&Mesh)->Result<Self,String>{
        crate::weld::validate_vertex_links(mesh)?;
        if !mesh.boundary_loops()?.is_empty(){return Err("solid: closed indexed surface required; weld seams first".into());}
        let bvh=Bvh::new(mesh)?;
        let (lo,hi)=bvh.bounds();
        let scale=(hi-lo).length();
        // Scale-aware tolerance, including coordinate roundoff.
        let epsilon=(scale*1e-12).max(lo.length().max(hi.length())*f64::EPSILON*8.).max(1e-14);
        Ok(Self{bvh,epsilon})
    }
    pub fn bounds(&self)->(Vec3,Vec3){self.bvh.bounds()}
    pub fn bvh(&self)->&Bvh{&self.bvh}
    pub fn signed_distance(&self,p:Vec3)->Result<f64,String>{
        let distance=self.bvh.unsigned_distance(p)?;
        if distance<=self.epsilon{return Ok(0.);}
        let (lo,hi)=self.bounds();
        if p.x<lo.x||p.x>hi.x||p.y<lo.y||p.y>hi.y||p.z<lo.z||p.z>hi.z{return Ok(distance);}
        // Generic non-axis-aligned deterministic directions. Retry if a
        // ray passes through a triangle edge or vertex. A clean ray suffices
        // for a simple closed surface; parity is independent of orientation.
        for d in [
            Vec3::new(1.,0.371390676,0.694746591),
            Vec3::new(-0.417391,1.,0.231197),
            Vec3::new(0.719827,-0.293113,1.),
            Vec3::new(-1.,-0.618034,0.414214),
            Vec3::new(0.173205,0.707107,-1.),
            Vec3::new(0.246813,-1.,-0.382683),
        ]{
            if let Some(inside)=self.bvh.parity(p,d.normalize()){
                return Ok(if inside{-distance}else{distance});
            }
        }
        Err("solid: ambiguous ray parity; query lies on problematic geometry".into())
    }
    /// Boundary is represented by zero and is not strictly inside.
    pub fn contains(&self,p:Vec3)->Result<bool,String>{Ok(self.signed_distance(p)?<0.)}
}
#[cfg(test)]
mod solid_tests{
    use super::*;
    use crate::prims;
    #[test]
    fn closed_cube_has_signed_distance_and_boundary(){
        let m=prims::box_(2.,2.,2.,[0.5;3]);
        let s=SolidIndex::new(&m).unwrap();
        assert_eq!(s.signed_distance(Vec3::ZERO).unwrap(),-1.);
        assert_eq!(s.signed_distance(Vec3::X*2.).unwrap(),1.);
        assert_eq!(s.signed_distance(Vec3::X).unwrap(),0.);
        assert!(s.contains(Vec3::new(0.2,0.3,0.4)).unwrap());
        let mut reversed=m.clone();for t in &mut reversed.f{t.reverse();}
        assert_eq!(SolidIndex::new(&reversed).unwrap().signed_distance(Vec3::ZERO).unwrap(),-1.);
    }
    #[test]
    fn nested_shell_parity_and_open_rejection(){
        let a=prims::box_(4.,4.,4.,[0.5;3]);let b=prims::box_(2.,2.,2.,[0.5;3]);
        let s=SolidIndex::new(&a.add(&b)).unwrap();
        assert_eq!(s.signed_distance(Vec3::ZERO).unwrap(),1.);
        assert!((s.signed_distance(Vec3::X*1.5).unwrap()+0.5).abs()<1e-12);
        let open=a.select_facing(Vec3::Y,1.).unwrap();
        assert!(SolidIndex::new(&open).is_err());
        assert!(Bvh::new(&open).unwrap().unsigned_distance(Vec3::ZERO).unwrap()>1.);
    }
    #[test]
    fn raycast_all_returns_sorted_crossings(){
        let b=Bvh::new(&prims::box_(2.,2.,2.,[0.5;3])).unwrap();
        let h=b.raycast_all(Vec3::new(0.2,0.3,3.),-Vec3::Z,10.,false).unwrap();
        assert_eq!(h.len(),2);
        assert!((h[0].distance-2.).abs()<1e-12);
        assert!((h[1].distance-4.).abs()<1e-12);
    }
}
