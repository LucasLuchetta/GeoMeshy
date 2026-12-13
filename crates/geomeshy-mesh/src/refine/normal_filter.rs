//! Bilateral filtering of face normals followed by bounded vertex fitting.
//! Geometry is edited; this is not merely a shading-normal operation.
use super::{Mesh,Vec3,Topology,RefineOptions,RefineMask,normal,advance,rgb_distance};
impl Mesh{
    /// Smooth the normal field over neighboring faces, then reduce the
    /// distances of vertices to planes through original face centroids.
    /// Faces across protected layer/color/angle boundaries do not exchange
    /// normals. All protected vertices stay fixed. The optional mask is
    /// bound to the input geometry, as with other refinement methods.
    pub fn normal_polish(&self,mask:Option<&RefineMask>,sigma_deg:f64,normal_passes:usize,o:&RefineOptions)->Result<Mesh,String>{
        o.check(self)?;
        if !sigma_deg.is_finite()||!(1.0..=90.0).contains(&sigma_deg)
            ||!(1..=16).contains(&normal_passes)
            ||self.f.len().saturating_mul(normal_passes)>2_000_000{
            return Err("normal_polish: sigma 1..90 degrees, 1..16 normal passes and work budget required".into());
        }
        if mask.is_some_and(|m|!m.matches(self)){return Err("normal_polish: mask rest geometry mismatch".into());}
        let top=Topology::new(self,o)?;
        let initial:Vec<_>=(0..self.f.len()).map(|i|normal(self.face_cross(i))).collect();
        let area:Vec<_>=(0..self.f.len()).map(|i|self.face_cross(i).length()).collect();
        let mut adj=vec![Vec::new();self.f.len()];
        let cutoff=o.feature_angle.to_radians().cos();
        for fs in top.edges.values(){
            if fs.len()!=2{continue;}
            let (a,b)=(fs[0],fs[1]);
            if !top.selected[a]||!top.selected[b]||(o.protect_layers&&top.owners[a]!=top.owners[b])
                ||initial[a].dot(initial[b])+1e-12<cutoff
                ||o.color_seam.is_some_and(|s|rgb_distance(self.c[a],self.c[b])>s){continue;}
            adj[a].push(b);adj[b].push(a);
        }
        let sigma=sigma_deg.to_radians();
        let mut field=initial.clone();
        for _ in 0..normal_passes{
            let mut next=field.clone();
            for i in 0..field.len(){
                let mut sum=field[i];let mut total=1.;
                for &j in &adj[i]{
                    let angle=field[i].dot(field[j]).clamp(-1.,1.).acos();
                    let w=(-0.5*(angle/sigma).powi(2)).exp()*(area[j]/area[i]).clamp(0.25,4.);
                    sum+=field[j]*w;total+=w;
                }
                let n=normal(sum/total);
                // Do not introduce a zero normal or reverse a face's
                // original orientation during normal diffusion.
                if n.dot(initial[i])>0.05{next[i]=n;}
            }
            field=next;
        }
        let centers:Vec<_>=self.f.iter().map(|f|{
            (self.v[f[0] as usize]+self.v[f[1] as usize]+self.v[f[2] as usize])/3.
        }).collect();
        let mut out=self.clone();
        for _ in 0..o.iterations{
            let d:Vec<_>=(0..out.v.len()).map(|i|{
                let w=mask.map_or(1.,|m|m.weights()[i]);
                if top.locked[i]||w==0.{return Vec3::ZERO;}
                let mut sum=Vec3::ZERO;let mut total=0.;
                for &f in &top.faces[i]{
                    let n=field[f];
                    sum+=n*(centers[f]-out.v[i]).dot(n)*area[f];
                    total+=area[f];
                }
                sum*(o.strength*w/total.max(1e-30))
            }).collect();
            out=advance(&out,self,&top,&d,o)?;
        }
        Ok(out)
    }
    /// Diagnostic copy with a blue-to-orange mask overlay. Geometry,
    /// group ranges and flags are unchanged; original colors are not
    /// retained in this diagnostic copy.
    pub fn mask_preview(&self,mask:&RefineMask)->Result<Mesh,String>{
        if !mask.matches(self){return Err("mask_preview: mask rest geometry mismatch".into());}
        let mut out=self.clone();
        for (i,f) in out.f.iter().enumerate(){
            let w=f.iter().map(|&j|mask.weights()[j as usize]).sum::<f64>()/3.;
            out.c[i]=[0.12+0.82*w,0.28+0.16*w,0.76-0.68*w];
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn fan(z:f64)->Mesh{
        Mesh::new(vec![Vec3::new(-1.,-1.,0.),Vec3::new(1.,-1.,0.),Vec3::new(1.,1.,0.),
            Vec3::new(-1.,1.,0.),Vec3::new(0.,0.,z)],vec![[0,1,4],[1,2,4],[2,3,4],[3,0,4]],[0.5;3])
    }
    #[test]
    fn normal_filter_edits_rough_geometry_not_flat_plane(){
        let o=RefineOptions{feature_angle:180.,iterations:8,..Default::default()};
        let flat=fan(0.);assert_eq!(flat.normal_polish(None,45.,8,&o).unwrap().v,flat.v);
        let m=fan(0.3);let n=m.normal_polish(None,45.,8,&o).unwrap();
        assert_eq!(n.f,m.f);assert_eq!(n.c,m.c);
        assert_eq!(&n.v[..4],&m.v[..4]);
        assert!(n.v[4].z<0.2);
    }
    #[test]
    fn diagnostic_preview_preserves_geometry_and_mask_locks(){
        let m=fan(0.3);let o=RefineOptions::default();
        let mask=RefineMask::new(&m,vec![0.,0.,0.,0.,1.]).unwrap();
        let n=m.mask_preview(&mask).unwrap();
        assert_eq!(n.v,m.v);assert_eq!(n.f,m.f);assert_ne!(n.c,m.c);
        let empty=RefineMask::new(&m,vec![0.;5]).unwrap();
        assert_eq!(m.normal_polish(Some(&empty),45.,4,&o).unwrap().v,m.v);
        assert!(m.normal_polish(None,0.,4,&o).is_err());
    }
}
