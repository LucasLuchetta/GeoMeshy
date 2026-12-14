//! Curvature tensor estimation for shape-aware modeling. The symmetric
//! tangent-space normal derivative is fitted by weighted least squares.
use super::{Mesh,Vec3,Topology,RefineOptions,RefineMask,normal};

#[derive(Clone,Copy,Debug)]
pub struct CurvatureSample{
    pub normal:Vec3,
    pub direction_max:Vec3,
    pub direction_min:Vec3,
    /// Signed principal curvatures in inverse meters, ordered algebraically.
    /// Positive for an outward-facing convex sphere.
    pub k_max:f64,
    pub k_min:f64,
    pub reliable:bool,
}
fn solve(mut a:[[f64;4];3])->Option<[f64;3]>{
    let scale=a.iter().flat_map(|r|r[..3].iter()).fold(0.0f64,|s,&x|s.max(x.abs()));
    if scale<=1e-18{return None;}
    for i in 0..3{
        let p=(i..3).max_by(|&j,&k|a[j][i].abs().total_cmp(&a[k][i].abs()))?;
        if a[p][i].abs()<scale*1e-8{return None;}
        a.swap(i,p);let d=a[i][i];
        for j in i..4{a[i][j]/=d;}
        let r=a[i];
        for k in 0..3{
            if k==i{continue;}
            let c=a[k][i];
            for j in i..4{a[k][j]-=c*r[j];}
        }
    }
    let p=[a[0][3],a[1][3],a[2][3]];
    p.iter().all(|v|v.is_finite()).then_some(p)
}
pub(super) fn estimate(m:&Mesh,top:&Topology)->Vec<CurvatureSample>{
    let ns=top.normals(m);
    (0..m.v.len()).map(|i|{
        let n=ns[i];
        let axis=if n.x.abs()<0.8{Vec3::X}else{Vec3::Y};
        let t=normal(axis-n*axis.dot(n));let b=n.cross(t);
        let unknown=CurvatureSample{normal:n,direction_max:t,direction_min:b,k_max:0.,k_min:0.,reliable:false};
        if top.locked[i]||n.length()<0.5||top.adj[i].len()<3{return unknown;}
        let h=top.local_length(m,i);
        if h<1e-10{return unknown;}
        let mut a=[[0.;4];3];let mut count=0;
        for &j in &top.adj[i]{
            let e=(m.v[j]-m.v[i])/h;
            let x=e.dot(t);let y=e.dot(b);let l=x*x+y*y;
            if l<1e-8||ns[j].dot(n)<0.5{continue;}
            let dn=ns[j]-n;let w=1./l.max(0.1);
            for(row,rhs)in [([x,y,0.],dn.dot(t)),([0.,x,y],dn.dot(b))]{
                for k in 0..3{
                    for q in 0..3{a[k][q]+=w*row[k]*row[q];}
                    a[k][3]+=w*row[k]*rhs;
                }
            }
            count+=1;
        }
        if count<3{return unknown;}
        let Some([a,c,d])=solve(a)else{return unknown;};
        let mid=(a+d)*0.5;let r=((a-d)*0.5).hypot(c);
        let theta=0.5*(2.*c).atan2(a-d);
        let u=t*theta.cos()+b*theta.sin();let v=n.cross(u);
        CurvatureSample{normal:n,direction_max:u,direction_min:v,
            k_max:(mid+r)/h,k_min:(mid-r)/h,reliable:true}
    }).collect()
}
impl Mesh{
    pub fn principal_curvatures(&self,o:&RefineOptions)->Result<Vec<CurvatureSample>,String>{
        o.check(self)?;Ok(estimate(self,&Topology::new(self,o)?))
    }
    /// Maximum absolute principal curvature mapped to a reusable mask.
    /// Locked or ill-conditioned estimates receive weight zero.
    pub fn curvature_mask(&self,low:f64,high:f64,o:&RefineOptions)->Result<RefineMask,String>{
        if !low.is_finite()||!high.is_finite()||low<0.||high<=low{
            return Err("curvature mask: require 0 <= low < high in inverse meters".into());
        }
        let k=self.principal_curvatures(o)?;
        RefineMask::new(self,k.iter().map(|s|{
            if !s.reliable{return 0.;}
            let x=((s.k_max.abs().max(s.k_min.abs())-low)/(high-low)).clamp(0.,1.);
            x*x*(3.-2.*x)
        }).collect())
    }
    /// Curvature-sensitive tangential redistribution, keeping geometry
    /// near its original shape. High-curvature directions receive smaller
    /// displacements; this is not a full anisotropic remesher.
    pub fn curvature_relax(&self,scale:f64,o:&RefineOptions)->Result<Mesh,String>{
        o.check(self)?;
        if !scale.is_finite()||scale<0.||scale>100.{
            return Err("curvature relax: scale 0..100 required".into());
        }
        let top=Topology::new(self,o)?;
        let mut m=self.clone();
        for _ in 0..o.iterations{
            let k=estimate(&m,&top);
            let delta:Vec<_>=(0..m.v.len()).map(|i|{
                let s=k[i];
                if !s.reliable{return Vec3::ZERO;}
                let d=top.mean(&m,i)-m.v[i];
                let h=top.local_length(&m,i);
                let a=1./(1.+scale*(s.k_max*h).powi(2));
                let b=1./(1.+scale*(s.k_min*h).powi(2));
                (s.direction_max*(a*d.dot(s.direction_max))+
                    s.direction_min*(b*d.dot(s.direction_min)))*o.strength
            }).collect();
            m=super::advance(&m,self,&top,&delta,o)?;
        }
        crate::deform::checked_positions(self,m.v)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn sphere_curvature_is_positive_and_close_to_inverse_radius(){
        let m=crate::prims::icosphere(2.,3,[0.5;3]);
        let k=m.principal_curvatures(&RefineOptions::default()).unwrap();
        let valid:Vec<_>=k.iter().filter(|s|s.reliable).collect();
        assert!(valid.len()>k.len()*9/10);
        let mean=valid.iter().map(|s|(s.k_min+s.k_max)*0.5).sum::<f64>()/valid.len() as f64;
        assert!((mean-0.5).abs()<0.1);
        assert!(valid.iter().all(|s|s.direction_min.dot(s.direction_max).abs()<1e-8));
    }
    #[test]
    fn planar_fan_is_flat_and_boundary_is_unreliable(){
        let m=Mesh::new(vec![Vec3::new(-1.,-1.,0.),Vec3::new(1.,-1.,0.),
            Vec3::new(1.,1.,0.),Vec3::new(-1.,1.,0.),Vec3::new(0.2,0.,0.)],
            vec![[0,1,4],[1,2,4],[2,3,4],[3,0,4]],[0.5;3]);
        let o=RefineOptions::default();
        let k=m.principal_curvatures(&o).unwrap();
        assert!(k[4].reliable&&k[4].k_max.abs()<1e-10&&k[4].k_min.abs()<1e-10);
        assert!(k[..4].iter().all(|s|!s.reliable));
        let n=m.curvature_relax(4.,&o).unwrap();
        assert_eq!(&n.v[..4],&m.v[..4]);assert!(n.v[4].length()<m.v[4].length());
    }
}
