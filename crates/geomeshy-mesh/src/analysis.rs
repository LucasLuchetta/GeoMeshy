//! Indexed surface analysis: edge-graph geodesic approximation and
//! discrete angle-defect curvature. No implicit welding across seams.
use std::cmp::Ordering;
use std::collections::{BTreeMap,BinaryHeap};
use crate::Mesh;
use crate::edge_edit::check;

#[derive(Clone,Copy,Debug)]
struct State {distance:f64,vertex:usize}
impl PartialEq for State {
    fn eq(&self,o:&Self)->bool {
        self.distance.total_cmp(&o.distance)==Ordering::Equal&&self.vertex==o.vertex
    }
}
impl Eq for State {}
impl PartialOrd for State {
    fn partial_cmp(&self,o:&Self)->Option<Ordering>{Some(self.cmp(o))}
}
impl Ord for State {
    fn cmp(&self,o:&Self)->Ordering{
        o.distance.total_cmp(&self.distance).then(o.vertex.cmp(&self.vertex))
    }
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct VertexCurvature {
    /// Integrated angle defect in radians, 2 pi minus incident angles
    /// for interior vertices, pi minus angles for boundary vertices.
    pub angle_defect:f64,
    /// One third of each incident triangle area.
    pub area:f64,
    /// Interior Gaussian curvature estimate (1/m^2). None at boundary
    /// and unused vertices; boundary defect includes boundary turning.
    pub gaussian:Option<f64>,
    pub boundary:bool,
}

impl Mesh {
    /// Multi-source Dijkstra along the indexed edge graph. This is an
    /// upper-bound approximation to continuous surface geodesic distance,
    /// not the exact shortest path across triangle interiors.
    /// Returns None for unreachable / unused vertices and those beyond max.
    pub fn geodesic_distance(&self,seeds:&[usize],max:f64)->Result<Vec<Option<f64>>,String>{
        check(self,180.)?;
        if seeds.is_empty()||seeds.len()>self.v.len()||!max.is_finite()||max<0.0{
            return Err("geodesic_distance: nonempty seeds and finite nonnegative max required".into());
        }
        let mut edges=vec![BTreeMap::<usize,f64>::new();self.v.len()];
        for &[a,b,c] in &self.f{
            for (a,b) in [(a,b),(b,c),(c,a)]{
                let (a,b)=(a as usize,b as usize);
                let len=(self.v[a]-self.v[b]).length();
                if !len.is_finite()||len<=0.0{return Err("geodesic_distance: invalid edge length".into());}
                edges[a].insert(b,len);edges[b].insert(a,len);
            }
        }
        let mut distance=vec![None;self.v.len()];
        let mut queue=BinaryHeap::new();
        for &seed in seeds{
            if seed>=edges.len()||edges[seed].is_empty(){return Err("geodesic_distance: seed is not a referenced vertex".into());}
            if distance[seed].is_none(){
                distance[seed]=Some(0.0);
                queue.push(State{distance:0.0,vertex:seed});
            }
        }
        while let Some(State{distance:d,vertex:v})=queue.pop(){
            if distance[v].is_some_and(|best|d>best){continue;}
            for (&to,&len) in &edges[v]{
                let nd=d+len;
                if nd<=max&&distance[to].map_or(true,|best|nd<best){
                    distance[to]=Some(nd);
                    queue.push(State{distance:nd,vertex:to});
                }
            }
        }
        Ok(distance)
    }

    /// Discrete Gaussian curvature from angle defect over barycentric area.
    /// Signed, resolution-dependent estimate; not a principal curvature
    /// tensor, and not reliable as a smooth curvature estimate at creases.
    pub fn curvature_estimate(&self)->Result<Vec<VertexCurvature>,String>{
        check(self,180.)?;
        let mut angles=vec![0.0;self.v.len()];
        let mut area=vec![0.0;self.v.len()];
        let mut uses=BTreeMap::<(u32,u32),usize>::new();
        for &[a,b,c] in &self.f{
            let [p,q,r]=[a,b,c].map(|i|self.v[i as usize]);
            let third=(q-p).cross(r-p).length()/6.0;
            for (i,j,k) in [(a,b,c),(b,c,a),(c,a,b)]{
                let (i,j,k)=(i as usize,j as usize,k as usize);
                let (u,v)=(self.v[j]-self.v[i],self.v[k]-self.v[i]);
                let theta=u.cross(v).length().atan2(u.dot(v));
                angles[i]+=theta;
                area[i]+=third;
                *uses.entry((i.min(j) as u32,i.max(j) as u32)).or_default()+=1;
            }
        }
        let mut boundary=vec![false;self.v.len()];
        for ((a,b),n) in uses{
            if n==1{boundary[a as usize]=true;boundary[b as usize]=true;}
        }
        (0..self.v.len()).map(|i|{
            if area[i]==0.0{return Ok(VertexCurvature{angle_defect:0.,area:0.,gaussian:None,boundary:false});}
            let target=if boundary[i]{std::f64::consts::PI}else{std::f64::consts::TAU};
            let defect=target-angles[i];
            let k=defect/area[i];
            if !defect.is_finite()||!area[i].is_finite()||!k.is_finite(){
                return Err("curvature_estimate: non-finite curvature".into());
            }
            Ok(VertexCurvature{angle_defect:defect,area:area[i],gaussian:(!boundary[i]).then_some(k),boundary:boundary[i]})
        }).collect()
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{prims,Vec3};
    #[test]
    fn geodesic_respects_connectivity_and_cutoff(){
        let m=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y,Vec3::Z,
            Vec3::new(1.,0.,1.),Vec3::new(0.,1.,1.)],
            vec![[0,1,2],[3,4,5]],[0.5;3]);
        let d=m.geodesic_distance(&[0],2.).unwrap();
        assert_eq!(d,vec![Some(0.),Some(1.),Some(1.),None,None,None]);
        let d=m.geodesic_distance(&[0,3],0.5).unwrap();
        assert_eq!(d,vec![Some(0.),None,None,Some(0.),None,None]);
        assert!(m.geodesic_distance(&[6],2.).is_err());
    }
    #[test]
    fn sphere_total_defect_matches_gauss_bonnet(){
        let m=prims::icosphere(1.,2,[0.5;3]);
        let c=m.curvature_estimate().unwrap();
        assert!(c.iter().all(|x|!x.boundary&&x.gaussian.unwrap()>0.0));
        assert!((c.iter().map(|x|x.angle_defect).sum::<f64>()-4.0*std::f64::consts::PI).abs()<1e-9);
        let area=m.f.iter().enumerate().map(|(i,_)|m.face_cross(i).length()*0.5).sum::<f64>();
        assert!((c.iter().map(|x|x.area).sum::<f64>()-area).abs()<1e-9);
    }
    #[test]
    fn planar_fan_interior_curvature_is_zero(){
        let m=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y,-Vec3::X,-Vec3::Y],
            vec![[0,1,2],[0,2,3],[0,3,4],[0,4,1]],[0.5;3]);
        let c=m.curvature_estimate().unwrap();
        assert!(c[0].gaussian.unwrap().abs()<1e-12);
        assert!(c[1..].iter().all(|x|x.boundary&&x.gaussian.is_none()));
    }
}
