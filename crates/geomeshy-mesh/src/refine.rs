//! Feature-aware CPU geometry refinement. Works on indexed triangles,
//! preserving indices and layers. No implicit weld or global collision test.
mod masks;
mod continuity;
pub use continuity::{ContinuityOptions,ContinuityReport};
mod curvature;
mod base_mesh;
pub use curvature::CurvatureSample;
pub use base_mesh::{BaseMeshOptions,BaseMeshReport};
mod artistic;
pub use artistic::ArtisticBrush;
mod normal_filter;
mod multiscale;
mod report;
pub use report::{RefinementReport,SurfaceDeviation,Deviation};
pub use multiscale::{DetailBand,DetailEnergy};
pub use masks::{RefineMask,MaskStats};
use std::collections::BTreeMap;
use crate::{Mesh,Vec3,deform::{check_input,checked_positions},weld::validate_vertex_links};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Filter { Laplacian, Cotangent, Taubin, Hc, Bilateral, Relax, Despeckle, Flatten }
impl Filter {
    pub fn parse(s:&str)->Result<Self,String>{
        match s {
            "smooth"|"laplacian"=>Ok(Self::Laplacian),"cotangent"=>Ok(Self::Cotangent),
            "taubin"=>Ok(Self::Taubin),"hc"=>Ok(Self::Hc),"polish"|"bilateral"=>Ok(Self::Bilateral),
            "relax"=>Ok(Self::Relax),"despeckle"|"remove_spikes"=>Ok(Self::Despeckle),
            "flatten"=>Ok(Self::Flatten),_=>Err(format!("refine: unknown filter '{s}'")),
        }
    }
}
#[derive(Clone,Debug)]
pub struct RefineOptions {
    pub strength:f64,pub iterations:usize,pub feature_angle:f64,
    /// Preserve layer boundaries independently of per-face colors.
    pub protect_layers:bool,
    /// Optional RGB distance threshold for hard color seam locking.
    pub color_seam:Option<f64>,
    /// Optional exact layer names; vertices shared with other layers are fixed.
    pub layers:Vec<String>,
    /// Bilateral range sigma relative to the local mean edge length.
    pub range_sigma:f64,
    /// Absolute threshold for spike detection in meters.
    pub spike_threshold:f64,
    /// Absolute cap on cumulative vertex movement (0 = disabled).
    pub max_displacement:f64,
    /// Taubin negative pass multiplier.
    pub compensation:f64,
    /// Optional explicit plane (point, normal) for Flatten.
    pub plane:Option<(Vec3,Vec3)>,
}
impl Default for RefineOptions {
    fn default()->Self{Self{strength:0.45,iterations:6,feature_angle:75.,protect_layers:true,
        color_seam:None,layers:Vec::new(),range_sigma:0.45,spike_threshold:0.005,
        max_displacement:0.,compensation:1.04,plane:None}}
}
fn finite(p:Vec3)->bool{p.to_array().iter().all(|x|x.is_finite()&&x.abs()<=1e9)}
fn rgb_distance(a:[f64;3],b:[f64;3])->f64{
    ((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt()
}
impl RefineOptions {
    fn check(&self,m:&Mesh)->Result<(),String>{
        check_input(m)?;validate_vertex_links(m)?;
        if m.f.len()>250_000||m.v.len()>250_000||m.c.len()!=m.f.len()
            ||m.v.iter().any(|&p|!finite(p))||m.c.iter().flatten().any(|&x|!x.is_finite()||!(0.0..=1.0).contains(&x))
            ||!self.strength.is_finite()||!(0.0..=0.8).contains(&self.strength)
            ||!(1..=64).contains(&self.iterations)||m.f.len().saturating_mul(self.iterations)>4_000_000
            ||!self.feature_angle.is_finite()||!(0.0..=180.).contains(&self.feature_angle)
            ||self.color_seam.is_some_and(|x|!x.is_finite()||!(0.0..=1.74).contains(&x))
            ||!self.range_sigma.is_finite()||!(0.01..=10.).contains(&self.range_sigma)
            ||!self.spike_threshold.is_finite()||self.spike_threshold<=0.
            ||!self.max_displacement.is_finite()||self.max_displacement<0.
            ||!self.compensation.is_finite()||!(0.0..=1.1).contains(&self.compensation)
            ||self.plane.is_some_and(|(p,n)|!finite(p)||!finite(n)||n.length()<=1e-10)
            ||self.layers.len()>64{
            return Err("refine: invalid mesh/options or work budget exceeded".into());
        }
        Ok(())
    }
}
type Edge=(usize,usize);
struct Topology{
    adj:Vec<Vec<usize>>,faces:Vec<Vec<usize>>,edges:BTreeMap<Edge,Vec<usize>>,
    locked:Vec<bool>,owners:Vec<usize>,selected:Vec<bool>,
}
fn normal(p:Vec3)->Vec3{if p.length()>1e-20{p.normalize()}else{Vec3::ZERO}}
impl Topology{
    fn new(m:&Mesh,o:&RefineOptions)->Result<Self,String>{
        let groups=m.grp();
        let owners=crate::edge_edit::owners(m);
        for name in &o.layers{
            if !groups.iter().any(|g|g.name==*name){return Err(format!("refine: unknown layer '{name}'"));}
        }
        let selected:Vec<_>=owners.iter().map(|&i|o.layers.is_empty()||o.layers.contains(&groups[i].name)).collect();
        let mut adj=vec![Vec::new();m.v.len()];
        let mut faces=vec![Vec::new();m.v.len()];
        let mut uses=Vec::with_capacity(m.f.len()*3);
        for (fi,f) in m.f.iter().enumerate(){
            let [a,b,c]=f.map(|i|i as usize);
            for i in [a,b,c]{faces[i].push(fi);}
            uses.extend([(a,b),(b,c),(c,a)].map(|(a,b)|((a.min(b),a.max(b)),fi)));
        }
        uses.sort_unstable();
        let edges:BTreeMap<Edge,Vec<usize>>=uses.chunk_by(|a,b|a.0==b.0).map(|e|(e[0].0,e.iter().map(|e|e.1).collect())).collect();
        // Edges come in ascending order, so every neighbor list ends up sorted.
        for &(a,b) in edges.keys(){adj[a].push(b);adj[b].push(a);}
        let normals:Vec<_>=(0..m.f.len()).map(|i|normal(m.face_cross(i))).collect();
        let mut locked:Vec<_>=faces.iter().map(|f|f.is_empty()||f.iter().any(|&i|!selected[i])).collect();
        let cutoff=o.feature_angle.to_radians().cos();
        for (&(a,b),f) in &edges{
            if f.len()!=2||(o.protect_layers&&owners[f[0]]!=owners[f[1]])
                ||normals[f[0]].dot(normals[f[1]])+1e-12<cutoff
                ||o.color_seam.is_some_and(|s|rgb_distance(m.c[f[0]],m.c[f[1]])>s){
                locked[a]=true;locked[b]=true;
            }
        }
        Ok(Self{adj,faces,edges,locked,owners,selected})
    }
    fn normals(&self,m:&Mesh)->Vec<Vec3>{
        let cross:Vec<_>=(0..m.f.len()).map(|i|m.face_cross(i)).collect();
        self.faces.iter().map(|fs|normal(fs.iter().fold(Vec3::ZERO,|a,&i|a+cross[i]))).collect()
    }
    fn mean(&self,m:&Mesh,i:usize)->Vec3{
        self.adj[i].iter().fold(Vec3::ZERO,|s,&j|s+m.v[j])/self.adj[i].len().max(1) as f64
    }
    fn local_length(&self,m:&Mesh,i:usize)->f64{
        self.adj[i].iter().map(|&j|(m.v[j]-m.v[i]).length()).sum::<f64>()/self.adj[i].len().max(1) as f64
    }
    fn cotangent_delta(&self,m:&Mesh,i:usize)->Vec3{
        let mut sum=Vec3::ZERO;let mut weights=0.;
        for &j in &self.adj[i]{
            let mut w=0.;
            for &f in &self.edges[&(i.min(j),i.max(j))]{
                let k=m.f[f].iter().copied().find(|&k|k as usize!=i&&k as usize!=j).unwrap() as usize;
                let a=m.v[i]-m.v[k];let b=m.v[j]-m.v[k];
                w+=a.dot(b)/a.cross(b).length().max(1e-20);
            }
            // Clamp negative cotangents for a robust explicit filter,
            // rather than an unconditionally unstable signed step.
            let w=w.clamp(0.,1e4);
            sum+=(m.v[j]-m.v[i])*w;weights+=w;
        }
        if weights>1e-12{sum/weights}else{self.mean(m,i)-m.v[i]}
    }
}
/// Mask a continuous swept sphere along a polyline. A single point is a
/// dab. This is spatial, not geodesic: use layer selection to isolate parts.
fn stroke_mask(m:&Mesh,path:&[Vec3],radius:f64)->Result<Vec<f64>,String>{
    if path.is_empty()||path.len()>1024||path.iter().any(|&p|!finite(p))
        ||!radius.is_finite()||radius<=1e-8||m.v.len().saturating_mul(path.len())>10_000_000{
        return Err("brush_stroke: finite path/radius and bounded work required".into());
    }
    Ok(m.v.iter().map(|&p|{
        let mut d=(p-path[0]).length();
        for w in path.windows(2){
            let e=w[1]-w[0];let s=e.dot(e);
            let t=if s>1e-20{((p-w[0]).dot(e)/s).clamp(0.,1.)}else{0.};
            d=d.min((p-w[0]-e*t).length());
        }
        (1.-(d/radius).powi(2)).clamp(0.,1.).powi(3)
    }).collect())
}
/// Conservative per-vertex cap and global step backtracking. Reject
/// degenerate faces/excessive normal changes rather than forcing a step.
fn advance(m:&Mesh,rest:&Mesh,top:&Topology,delta:&[Vec3],o:&RefineOptions)->Result<Mesh,String>{
    let mut offsets=Vec::with_capacity(m.v.len());
    for (i,&d) in delta.iter().enumerate(){
        if top.locked[i]{offsets.push(Vec3::ZERO);continue;}
        if !finite(d){return Err("refine: invalid displacement".into());}
        let cap=top.adj[i].iter().map(|&j|(m.v[j]-m.v[i]).length()).fold(f64::INFINITY,f64::min)*0.3;
        let len=d.length();
        offsets.push(if len>cap{d*(cap/len)}else{d});
    }
    for attempt in 0..=8{
        let step=0.5f64.powi(attempt);
        let v=m.v.iter().zip(&offsets).enumerate().map(|(i,(&p,&d))|{
            let q=p+d*step;
            if o.max_displacement>0.{
                let d=q-rest.v[i];let l=d.length();
                if l>o.max_displacement{return rest.v[i]+d*(o.max_displacement/l);}
            }
            q
        }).collect();
        if let Ok(n)=checked_positions(m,v){return Ok(n);}
    }
    Err("refine: unable to find locally valid step; reduce strength".into())
}
fn median(mut v:Vec<f64>)->f64{
    v.sort_by(f64::total_cmp);let n=v.len();
    if n%2==0{(v[n/2-1]+v[n/2])*0.5}else{v[n/2]}
}
fn refine(rest:&Mesh,filter:Filter,o:&RefineOptions,mask:&[f64])->Result<Mesh,String>{
    o.check(rest)?;
    if filter==Filter::Flatten&&o.plane.is_none(){return Err("flatten: explicit plane point and normal required".into());}
    let top=Topology::new(rest,o)?;
    let mut m=rest.clone();
    for _ in 0..o.iterations{
        let normals=top.normals(&m);
        let delta:Vec<_>=(0..m.v.len()).map(|i|{
            if top.locked[i]||mask[i]==0.||top.adj[i].is_empty(){return Vec3::ZERO;}
            let p=m.v[i];let n=normals[i];let mean=top.mean(&m,i)-p;
            let d=match filter{
                Filter::Laplacian|Filter::Taubin|Filter::Hc=>mean,
                Filter::Cotangent=>top.cotangent_delta(&m,i),
                Filter::Relax=>mean-n*mean.dot(n),
                Filter::Flatten=>{let (c,n)=o.plane.unwrap();let n=n.normalize();n*(c-p).dot(n)},
                Filter::Despeckle=>{
                    let heights:Vec<_>=top.adj[i].iter().map(|&j|(m.v[j]-p).dot(n)).collect();
                    let h=median(heights);
                    if h.abs()>o.spike_threshold{n*(h-h.signum()*o.spike_threshold)}else{Vec3::ZERO}
                }
                Filter::Bilateral=>{
                    let s=top.local_length(&m,i).max(1e-10);
                    let r=(s*o.range_sigma).max(1e-10);
                    let (mut h,mut w)=(0.,0.);
                    for &j in &top.adj[i]{
                        let e=m.v[j]-p;let height=e.dot(n);
                        let weight=(-0.5*(e.length()/s).powi(2)-0.5*(height/r).powi(2)).exp();
                        h+=weight*height;w+=weight;
                    }
                    n*(h/w.max(1e-20))
                }
            };
            d*(o.strength*mask[i])
        }).collect();
        let before=m.clone();
        m=advance(&m,rest,&top,&delta,o)?;
        if filter==Filter::Taubin{
            let d:Vec<_>=(0..m.v.len()).map(|i|{
                if top.locked[i]{Vec3::ZERO}else{(top.mean(&m,i)-m.v[i])*(-o.strength*o.compensation*mask[i])}
            }).collect();
            m=advance(&m,rest,&top,&d,o)?;
        }else if filter==Filter::Hc{
            // HC correction relative to halfway between original and
            // previous positions (alpha=beta=0.5).
            let b:Vec<_>=m.v.iter().enumerate().map(|(i,&p)|p-(rest.v[i]+before.v[i])*0.5).collect();
            let d:Vec<_>=(0..m.v.len()).map(|i|{
                if top.locked[i]{Vec3::ZERO}else{
                    let avg=top.adj[i].iter().fold(Vec3::ZERO,|s,&j|s+b[j])/top.adj[i].len().max(1) as f64;
                    (b[i]+avg)*(-0.5*mask[i])
                }
            }).collect();
            m=advance(&m,rest,&top,&d,o)?;
        }
    }
    validate_vertex_links(&m)?;Ok(m)
}
impl Mesh{
    pub fn refine_surface(&self,filter:Filter,o:&RefineOptions)->Result<Mesh,String>{
        o.check(self)?;refine(self,filter,o,&vec![1.;self.v.len()])
    }
    pub fn brush_stroke(&self,filter:Filter,path:&[Vec3],radius:f64,o:&RefineOptions)->Result<Mesh,String>{
        o.check(self)?;let mask=stroke_mask(self,path,radius)?;refine(self,filter,o,&mask)
    }
    /// Diffuse face colors over shared edges. Does not modify positions.
    /// Protect layer boundaries, sharp edges and large RGB jumps.
    pub fn smooth_colors(&self,o:&RefineOptions,color_sigma:f64)->Result<Mesh,String>{
        o.check(self)?;
        if !color_sigma.is_finite()||!(0.001..=2.).contains(&color_sigma){return Err("smooth_colors: sigma 0.001..2 required".into());}
        let top=Topology::new(self,o)?;
        let normals:Vec<_>=(0..self.f.len()).map(|i|normal(self.face_cross(i))).collect();
        let mut adj=vec![Vec::new();self.f.len()];
        let cutoff=o.feature_angle.to_radians().cos();
        for fs in top.edges.values(){
            if fs.len()!=2{continue;}
            let (a,b)=(fs[0],fs[1]);
            if !top.selected[a]||!top.selected[b]||(o.protect_layers&&top.owners[a]!=top.owners[b])
                ||normals[a].dot(normals[b])+1e-12<cutoff
                ||o.color_seam.is_some_and(|s|rgb_distance(self.c[a],self.c[b])>s){continue;}
            adj[a].push(b);adj[b].push(a);
        }
        let mut out=self.clone();
        for _ in 0..o.iterations{
            let mut next=out.c.clone();
            for (i,ns) in adj.iter().enumerate(){
                if ns.is_empty(){continue;}
                let mut sum=[0.;3];let mut weights=0.;
                for &j in ns{
                    let w=(-0.5*(rgb_distance(out.c[i],out.c[j])/color_sigma).powi(2)).exp();
                    for k in 0..3{sum[k]+=w*out.c[j][k];}weights+=w;
                }
                if weights>1e-20{for k in 0..3{next[i][k]=out.c[i][k]*(1.-o.strength)+sum[k]/weights*o.strength;}}
            }
            out.c=next;
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::prims;
    fn fan(z:f64)->Mesh{
        Mesh::new(vec![Vec3::new(-1.,-1.,0.),Vec3::new(1.,-1.,0.),Vec3::new(1.,1.,0.),
            Vec3::new(-1.,1.,0.),Vec3::new(0.,0.,z)],vec![[0,1,4],[1,2,4],[2,3,4],[3,0,4]],[0.5;3])
    }
    fn opts()->RefineOptions{RefineOptions{feature_angle:180.,strength:0.5,iterations:4,..Default::default()}}
    #[test]
    fn all_filters_preserve_topology_and_boundary(){
        let m=fan(0.2);
        for f in [Filter::Laplacian,Filter::Cotangent,Filter::Taubin,Filter::Hc,Filter::Bilateral,Filter::Relax,Filter::Despeckle,Filter::Flatten]{
            let o=RefineOptions{plane:Some((Vec3::ZERO,Vec3::Z)),..opts()};
            let n=m.refine_surface(f,&o).unwrap();
            assert_eq!(n.f,m.f);assert_eq!(n.c,m.c);assert_eq!(&n.v[..4],&m.v[..4]);
            assert!(n.v[4].z.abs()<=0.2+1e-12,"{f:?}");
        }
    }
    #[test]
    fn local_stroke_and_displacement_cap(){
        let m=fan(0.2);let o=RefineOptions{max_displacement:0.03,..opts()};
        let n=m.brush_stroke(Filter::Laplacian,&[Vec3::new(-0.1,0.,0.2),Vec3::new(0.1,0.,0.2)],0.3,&o).unwrap();
        assert!(n.v[4].z<0.2);assert!((n.v[4]-m.v[4]).length()<=0.03+1e-12);
        assert_eq!(m.brush_stroke(Filter::Laplacian,&[Vec3::Z*4.],0.1,&o).unwrap().v,m.v);
    }
    #[test]
    fn sharp_features_and_color_seams_are_independent(){
        let m=prims::box_(1.,1.,1.,[0.5;3]);
        assert_eq!(m.refine_surface(Filter::Laplacian,&RefineOptions::default()).unwrap().v,m.v);
        let mut p=fan(0.2);p.c[0]=[0.4;3];
        assert!(p.refine_surface(Filter::Laplacian,&opts()).unwrap().v[4].z<0.2);
        assert_eq!(p.refine_surface(Filter::Laplacian,&RefineOptions{color_seam:Some(0.01),..opts()}).unwrap().v,p.v);
    }
    #[test]
    fn layers_isolate_disconnected_parts(){
        let a=fan(0.2).named("face");let b=fan(0.2).move_by(3.,0.,0.).named("hat");
        let m=a.add(&b);let o=RefineOptions{layers:vec!["face".into()],..opts()};
        let n=m.refine_surface(Filter::Bilateral,&o).unwrap();
        assert_eq!(&n.v[5..],&m.v[5..]);assert!(n.v[4].z<0.2);
    }
    #[test]
    fn color_filter_reduces_noise_without_moving_mesh(){
        let mut m=fan(0.2);m.c[0]=[0.65;3];let n=m.smooth_colors(&opts(),0.4).unwrap();
        assert_eq!(n.v,m.v);assert_eq!(n.f,m.f);assert!(n.c[0][0]<0.65);assert!(n.c[1][0]>0.5);
    }
    #[test]
    fn invalid_options_are_rejected(){
        let m=fan(0.2);
        assert!(m.refine_surface(Filter::Flatten,&opts()).is_err());
        assert!(m.brush_stroke(Filter::Relax,&[],0.1,&opts()).is_err());
        assert!(m.refine_surface(Filter::Hc,&RefineOptions{strength:2.,..opts()}).is_err());
    }
}

/// Compensate signed volume loss relative to a matching rest mesh.
/// Each closed indexed connected component is corrected separately via
/// the gradient of signed volume. Open components stay unchanged. This
/// is an iterative approximate correction, not a guaranteed volume solve.
impl Mesh{
    pub fn preserve_volume(&self,reference:&Mesh,amount:f64,o:&RefineOptions)->Result<Mesh,String>{
        o.check(self)?;o.check(reference)?;
        if self.f!=reference.f||self.v.len()!=reference.v.len()
            ||!amount.is_finite()||!(0.0..=1.0).contains(&amount){
            return Err("preserve_volume: matching indexed topology and amount 0..1 required".into());
        }
        if amount==0.{return Ok(self.clone());}
        let top=Topology::new(self,o)?;
        let mut ids=vec![usize::MAX;self.v.len()];
        let mut components=Vec::<Vec<usize>>::new();
        for i in 0..self.v.len(){
            if ids[i]!=usize::MAX||top.adj[i].is_empty(){continue;}
            let k=components.len();let mut stack=vec![i];ids[i]=k;
            let mut vertices=Vec::new();
            while let Some(v)=stack.pop(){
                vertices.push(v);
                for &j in &top.adj[v]{if ids[j]==usize::MAX{ids[j]=k;stack.push(j);}}
            }
            components.push(vertices);
        }
        let mut faces=vec![Vec::new();components.len()];
        for (i,f) in self.f.iter().enumerate(){faces[ids[f[0] as usize]].push(i);}
        let mut closed=vec![true;components.len()];
        for (&(a,_),fs) in &top.edges{if fs.len()!=2{closed[ids[a]]=false;}}
        let volume=|m:&Mesh,fs:&[usize],origin:Vec3|{
            fs.iter().map(|&i|{
                let [a,b,c]=m.f[i].map(|j|m.v[j as usize]-origin);
                a.dot(b.cross(c))/6.
            }).sum::<f64>()
        };
        let mut targets=vec![0.;components.len()];
        for (k,vs) in components.iter().enumerate(){
            if !closed[k]{continue;}
            let a=volume(self,&faces[k],self.v[vs[0]]);
            let b=volume(reference,&faces[k],reference.v[vs[0]]);
            if !a.is_finite()||!b.is_finite()||a*b<=0.{return Err("preserve_volume: invalid or reversed component volume".into());}
            targets[k]=a+(b-a)*amount;
        }
        let mut out=self.clone();
        for _ in 0..o.iterations{
            let mut gradient=vec![Vec3::ZERO;out.v.len()];
            let mut delta=vec![Vec3::ZERO;out.v.len()];
            let mut active=false;
            for (k,vs) in components.iter().enumerate(){
                if !closed[k]{continue;}
                let origin=out.v[vs[0]];
                let error=targets[k]-volume(&out,&faces[k],origin);
                if error.abs()<=targets[k].abs()*1e-7{continue;}
                for &fi in &faces[k]{
                    let [i,j,k]=out.f[fi].map(|i|i as usize);
                    let (a,b,c)=(out.v[i]-origin,out.v[j]-origin,out.v[k]-origin);
                    gradient[i]+=b.cross(c)/6.;gradient[j]+=c.cross(a)/6.;gradient[k]+=a.cross(b)/6.;
                }
                let norm=vs.iter().filter(|&&i|!top.locked[i]).map(|&i|gradient[i].dot(gradient[i])).sum::<f64>();
                if norm<=1e-30{continue;}
                for &i in vs{if !top.locked[i]{delta[i]=gradient[i]*(error/norm*o.strength);}}
                active=true;
            }
            if !active{break;}
            // Reject steps that increase the volume error of any component.
            let mut accepted=false;
            for retry in 0..=8{
                let step=0.5f64.powi(retry);
                let ds:Vec<_>=delta.iter().map(|&d|d*step).collect();
                let candidate=advance(&out,self,&top,&ds,o)?;
                let improves=components.iter().enumerate().all(|(k,vs)|{
                    if !closed[k]{return true;}
                    let a=(volume(&out,&faces[k],out.v[vs[0]])-targets[k]).abs();
                    let b=(volume(&candidate,&faces[k],candidate.v[vs[0]])-targets[k]).abs();
                    b<=a+targets[k].abs()*1e-10
                });
                if improves{out=candidate;accepted=true;break;}
            }
            if !accepted{break;}
        }
        validate_vertex_links(&out)?;Ok(out)
    }
}
#[cfg(test)]
mod volume_tests{
    use super::*;
    use crate::prims;
    #[test]
    fn volume_correction_reduces_shrinkage_per_closed_component(){
        let a=prims::icosphere(1.,2,[0.5;3]).named("a");
        let b=prims::icosphere(0.5,2,[0.5;3]).move_by(3.,0.,0.).named("b");
        let rest=a.add(&b);
        let o=RefineOptions{feature_angle:180.,iterations:8,..Default::default()};
        let shrunk=rest.refine_surface(Filter::Laplacian,&o).unwrap();
        let fixed=shrunk.preserve_volume(&rest,1.,&o).unwrap();
        assert!((fixed.volume()-rest.volume()).abs()<(shrunk.volume()-rest.volume()).abs()*0.15);
        assert_eq!(fixed.f,rest.f);
        assert_eq!(fixed.c,rest.c);
    }
    #[test]
    fn volume_leaves_open_and_locked_components_alone(){
        let open=Mesh::new(vec![Vec3::ZERO,Vec3::X,Vec3::Y],vec![[0,1,2]],[0.5;3]);
        let a=prims::box_(1.,1.,1.,[0.5;3]);
        let rest=a.add(&open.move_by(3.,0.,0.));
        let m=a.scale(0.9,0.9,0.9).add(&open.move_by(3.,0.,0.));
        let o=RefineOptions::default();
        assert_eq!(m.preserve_volume(&rest,1.,&o).unwrap().v,m.v);
        assert!(m.preserve_volume(&a,1.,&o).is_err());
    }
}
