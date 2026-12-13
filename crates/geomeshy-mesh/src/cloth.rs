//! Generic CPU position-based cloth draping. Indexed triangles are the
//! simulation lattice; distance constraints approximate stretch and bending.
use std::{collections::BTreeMap,sync::Arc};
use crate::{Mesh,Vec3,spatial::SolidIndex,weld::validate_vertex_links};

#[derive(Clone,Copy,Debug)]
pub struct ClothOptions{
    pub dt:f64,
    pub steps:usize,
    pub iterations:usize,
    pub gravity:Vec3,
    pub damping:f64,
    pub stretch:f64,
    pub bend:f64,
    pub clearance:f64,
}
impl Default for ClothOptions{
    fn default()->Self{Self{dt:1./60.,steps:30,iterations:6,gravity:Vec3::new(0.,-9.81,0.),
        damping:0.04,stretch:0.95,bend:0.15,clearance:0.005}}
}
fn finite(p:Vec3)->bool{p.to_array().iter().all(|x|x.is_finite()&&x.abs()<=1e9)}
#[derive(Clone,Copy,Debug)]
struct Constraint{a:usize,b:usize,rest:f64,bend:bool}
#[derive(Clone,Debug)]
pub struct ClothState{
    rest:Arc<Mesh>,
    constraints:Arc<Vec<Constraint>>,
    positions:Vec<Vec3>,
    velocities:Vec<Vec3>,
    pins:Vec<Option<Vec3>>,
}
#[derive(Clone,Copy,Debug)]
pub struct ClothMetrics{
    pub max_relative_stretch:f64,
    pub mean_relative_stretch:f64,
    pub max_speed:f64,
    pub pinned_vertices:usize,
}
impl ClothState{
    pub fn new(mesh:&Mesh)->Result<Self,String>{
        if mesh.v.len()>50_000||mesh.f.len()>100_000||mesh.v.iter().any(|&p|!finite(p)){
            return Err("cloth: <=50k vertices / 100k faces and finite positions required".into());
        }
        validate_vertex_links(mesh)?;
        let mut edges=BTreeMap::<(usize,usize),Vec<usize>>::new();
        for t in &mesh.f{
            let [a,b,c]=t.map(|v|v as usize);
            for (a,b,c) in [(a,b,c),(b,c,a),(c,a,b)]{edges.entry((a.min(b),a.max(b))).or_default().push(c);}
        }
        let mut constraints=Vec::new();
        let make=|a:usize,b:usize,bend:bool|->Result<Constraint,String>{
            let rest=(mesh.v[a]-mesh.v[b]).length();
            if !rest.is_finite()||rest<=1e-9{return Err("cloth: invalid rest constraint length".into());}
            Ok(Constraint{a,b,rest,bend})
        };
        for &(a,b) in edges.keys(){constraints.push(make(a,b,false)?);}
        let mut bend_edges=BTreeMap::new();
        for opposite in edges.values(){
            if opposite.len()!=2{continue;}
            let (a,b)=(opposite[0].min(opposite[1]),opposite[0].max(opposite[1]));
            // Opposite vertex distance is only a bending proxy. Ignore
            // existing structural edges and coincident opposite vertices.
            if a!=b&&!edges.contains_key(&(a,b))&&(mesh.v[a]-mesh.v[b]).length()>1e-9{
                bend_edges.insert((a,b),make(a,b,true)?);
            }
        }
        constraints.extend(bend_edges.into_values());
        Ok(Self{rest:Arc::new(mesh.clone()),constraints:Arc::new(constraints),positions:mesh.v.clone(),
            velocities:vec![Vec3::ZERO;mesh.v.len()],pins:vec![None;mesh.v.len()]})
    }
    pub fn vertex_count(&self)->usize{self.positions.len()}
    pub fn pin(&mut self,i:usize,p:Vec3)->Result<(),String>{
        if i>=self.vertex_count()||!finite(p){return Err("cloth: invalid pin vertex or position".into());}
        self.pins[i]=Some(p);self.positions[i]=p;self.velocities[i]=Vec3::ZERO;Ok(())
    }
    pub fn pin_rest(&mut self,i:usize)->Result<(),String>{
        let p=*self.rest.v.get(i).ok_or("cloth: pin index out of range")?;self.pin(i,p)
    }
    pub fn unpin(&mut self,i:usize)->Result<(),String>{
        let p=self.pins.get_mut(i).ok_or("cloth: pin index out of range")?;*p=None;Ok(())
    }
    pub fn position(&self,i:usize)->Result<Vec3,String>{
        self.positions.get(i).copied().ok_or("cloth: vertex index out of range".into())
    }
    fn solve_constraint(&mut self,c:Constraint,stiffness:f64){
        if stiffness==0.{return;}
        let a=if self.pins[c.a].is_some(){0.}else{1.};
        let b=if self.pins[c.b].is_some(){0.}else{1.};
        if a+b==0.{return;}
        let delta=self.positions[c.b]-self.positions[c.a];
        let len=delta.length();
        if len<=1e-12{return;}
        let correction=delta*((len-c.rest)/len*stiffness/(a+b));
        self.positions[c.a]+=correction*a;
        self.positions[c.b]=self.positions[c.b]-correction*b;
    }
    /// Return an advanced state; errors leave the caller's state unchanged.
    /// Equal inverse masses for unpinned vertices. Semi-implicit gravity,
    /// Gauss-Seidel distance projections, discrete vertex/solid collision.
    pub fn simulate(&self,obstacle:Option<&SolidIndex>,o:ClothOptions)->Result<Self,String>{
        let unit=|v:f64|v.is_finite()&&(0.0..=1.0).contains(&v);
        let passes=o.steps.saturating_mul(o.iterations);
        if !o.dt.is_finite()||!(0.0001..=0.05).contains(&o.dt)||!(1..=240).contains(&o.steps)
            ||!(1..=32).contains(&o.iterations)||!finite(o.gravity)||o.gravity.length()>1000.
            ||!unit(o.damping)||!unit(o.stretch)||!unit(o.bend)||!o.clearance.is_finite()
            ||!(0.0..=1e3).contains(&o.clearance)||passes.saturating_mul(self.constraints.len())>20_000_000
            ||(obstacle.is_some()&&passes.saturating_mul(self.vertex_count())>2_000_000){
            return Err("cloth: invalid options or simulation work budget exceeded".into());
        }
        let mut out=self.clone();
        // Convert per-step stiffness to per-iteration stiffness.
        let stretch=1.-(1.-o.stretch).powf(1./o.iterations as f64);
        let bend=1.-(1.-o.bend).powf(1./o.iterations as f64);
        let constraints=out.constraints.clone();
        for _ in 0..o.steps{
            let old=out.positions.clone();
            for i in 0..out.vertex_count(){
                if let Some(p)=out.pins[i]{out.positions[i]=p;continue;}
                out.velocities[i]=(out.velocities[i]+o.gravity*o.dt)*(1.-o.damping);
                out.positions[i]+=out.velocities[i]*o.dt;
            }
            for _ in 0..o.iterations{
                for &c in constraints.iter(){out.solve_constraint(c,if c.bend{bend}else{stretch});}
                if let Some(solid)=obstacle{
                    for i in 0..out.vertex_count(){
                        if out.pins[i].is_none(){out.positions[i]=collide(out.positions[i],solid,o.clearance)?;}
                    }
                }
            }
            for (i,&p) in out.positions.iter().enumerate(){
                if !finite(p){return Err("cloth: non-finite simulated position".into());}
                out.velocities[i]=if out.pins[i].is_some(){Vec3::ZERO}else{(p-old[i])/o.dt};
                if !finite(out.velocities[i]){return Err("cloth: non-finite velocity".into());}
            }
        }
        Ok(out)
    }
    /// Baked mesh with original topology and attributes. Large rotations
    /// are normal for cloth; reject collapsed triangles, not rest-normal flips.
    pub fn mesh(&self)->Result<Mesh,String>{
        let mut m=self.rest.as_ref().clone();m.v=self.positions.clone();
        validate_vertex_links(&m)?;
        Ok(m)
    }
    pub fn metrics(&self)->ClothMetrics{
        let mut max=0.0f64;let mut sum=0.;let mut n=0;
        for c in self.constraints.iter().filter(|c|!c.bend){
            let e=((self.positions[c.a]-self.positions[c.b]).length()/c.rest-1.).abs();
            max=max.max(e);sum+=e;n+=1;
        }
        ClothMetrics{max_relative_stretch:max,mean_relative_stretch:sum/(n as f64).max(1.),
            max_speed:self.velocities.iter().map(|p|p.length()).fold(0.,f64::max),
            pinned_vertices:self.pins.iter().filter(|p|p.is_some()).count()}
    }
}
fn collide(p:Vec3,s:&SolidIndex,clearance:f64)->Result<Vec3,String>{
    if !finite(p){return Err("cloth: invalid collision position".into());}
    let (a,b)=s.bounds();
    if p.x<a.x-clearance||p.y<a.y-clearance||p.z<a.z-clearance
        ||p.x>b.x+clearance||p.y>b.y+clearance||p.z>b.z+clearance{return Ok(p);}
    let d=s.signed_distance(p)?;
    if d>=clearance{return Ok(p);}
    let h=s.bvh().nearest(p,1e13)?.ok_or("cloth: no collision surface")?;
    let n=if h.distance>1e-10{
        (p-h.point)/h.distance*if d<0.{-1.}else{1.}
    }else{
        let e=((b-a).length()*1e-7).max(clearance*1e-3).max(1e-9);
        if s.signed_distance(h.point+h.normal*e)?>0.{h.normal}
        else if s.signed_distance(h.point-h.normal*e)?>0.{-h.normal}
        else{return Err("cloth: ambiguous collision normal".into());}
    };
    Ok(h.point+n*clearance)
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::prims;
    fn panel(y:f64)->Mesh{
        Mesh::new(vec![Vec3::new(-0.2,y,-0.2),Vec3::new(-0.2,y,0.2),Vec3::new(0.2,y,0.2),
            Vec3::new(0.2,y,-0.2)],vec![[0,1,2],[0,2,3]],[0.5;3])
    }
    #[test]
    fn pins_hold_and_gravity_moves_free_vertices(){
        let mut c=ClothState::new(&panel(1.)).unwrap();
        c.pin_rest(0).unwrap();c.pin_rest(1).unwrap();
        let d=c.simulate(None,ClothOptions{steps:20,..Default::default()}).unwrap();
        assert_eq!(d.position(0).unwrap(),c.position(0).unwrap());
        assert!(d.position(2).unwrap().y<0.95);
        assert!(d.metrics().max_relative_stretch<0.2);
        assert_eq!(d.mesh().unwrap().f,c.mesh().unwrap().f);
        assert_eq!(c.position(2).unwrap().y,1.);
    }
    #[test]
    fn discrete_solid_collision_keeps_vertices_above_box(){
        let solid=SolidIndex::new(&prims::box_(1.,1.,1.,[0.5;3])).unwrap();
        let c=ClothState::new(&panel(0.75)).unwrap();
        let d=c.simulate(Some(&solid),ClothOptions{steps:40,clearance:0.02,..Default::default()}).unwrap();
        for p in d.positions{assert!(p.y>=0.51999);assert!(p.y<0.8);}
    }
    #[test]
    fn rejects_invalid_options_and_can_release_pins(){
        let mut c=ClothState::new(&panel(1.)).unwrap();c.pin_rest(0).unwrap();c.unpin(0).unwrap();
        assert_eq!(c.metrics().pinned_vertices,0);
        assert!(c.pin_rest(100).is_err());
        assert!(c.simulate(None,ClothOptions{dt:0.2,..Default::default()}).is_err());
    }
}
