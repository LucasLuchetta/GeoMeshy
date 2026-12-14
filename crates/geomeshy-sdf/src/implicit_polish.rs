//! Bounded tangent relaxation followed by Newton projection onto an implicit
//! zero set. Position-only editing: connectivity, colors and groups survive.
use crate::{gradient,Sdf};
use geomeshy_core::Vec3;
use geomeshy_mesh::{Mesh,deform::{check_input,checked_positions},weld::validate_vertex_links};

/// Sequential local acceptance avoids a single very small tetrahedral
/// triangle forcing a tiny global step. It does not test global collisions.
/// The input should already approximate the supplied field.
pub fn implicit_surface_polish(m:&Mesh,f:&Sdf,step:f64,iterations:usize,strength:f64)
    ->Result<Mesh,String>{
    check_input(m)?;
    if !step.is_finite() || !(1e-6..=1e3).contains(&step)
        || !(1..=8).contains(&iterations) || !strength.is_finite()
        || !(0.0..=0.5).contains(&strength)
        || m.f.len().saturating_mul(iterations)>2_000_000 {
        return Err("implicit polish: invalid step, iterations, strength or work budget".into());
    }
    if strength==0. {return Ok(m.clone());}
    let mut adj=vec![Vec::<usize>::new();m.v.len()];
    let mut incident=vec![Vec::<usize>::new();m.v.len()];
    for (fi,t) in m.f.iter().enumerate(){
        let [a,b,c]=t.map(|v|v as usize);
        for (i,j,k) in [(a,b,c),(b,c,a),(c,a,b)]{
            adj[i].extend([j,k]);incident[i].push(fi);
        }
    }
    for n in &mut adj {n.sort_unstable();n.dedup();}
    let original_cross:Vec<_>=(0..m.f.len()).map(|i|m.face_cross(i)).collect();
    let mut out=m.clone();
    let h=step*0.15;
    let cap=|d:Vec3,r:f64|{
        let l=d.length();if l>r {d*(r/l)}else{d}
    };
    let finite=|p:Vec3|p.to_array().iter().all(|v|v.is_finite());
    // Fix open boundaries even when the caller passes an open mesh.
    let mut boundary=vec![false;m.v.len()];
    for ring in m.boundary_loops()? {for i in ring{boundary[i as usize]=true;}}
    for pass in 0..iterations {
        let snapshot=out.v.clone();
        // Alternate visitation direction to reduce systematic bias.
        for ii in 0..out.v.len(){
            let i=if pass%2==0{ii}else{out.v.len()-1-ii};
            if boundary[i]||adj[i].is_empty(){continue;}
            let p=out.v[i];
            let old=f.eval(p);
            let g=gradient(f,p,h);
            let g2=g.dot(g);
            if !old.is_finite()||!finite(g){return Err("implicit polish: nonfinite field".into());}
            if !g2.is_finite()||g2<1e-14 {continue;}
            let mean=adj[i].iter().fold(Vec3::ZERO,|s,&j|s+snapshot[j])/adj[i].len() as f64;
            let d=mean-p;
            let shortest=adj[i].iter().map(|&j|(out.v[j]-p).length()).fold(f64::INFINITY,f64::min);
            let limit=(shortest*0.30).min(step*0.35);
            if limit<1e-12{continue;}
            let tangent=cap((d-g*(d.dot(g)/g2))*strength,limit);
            let mut q=p+tangent;
            for _ in 0..2 {
                let v=f.eval(q);let n=gradient(f,q,h);let n2=n.dot(n);
                if !v.is_finite()||!finite(n){return Err("implicit polish: nonfinite projection".into());}
                if !n2.is_finite()||n2<1e-14{break;}
                q=p+cap(q-p-cap(n*(v/n2),limit),limit);
            }
            for retry in 0..5{
                let candidate=p+(q-p)*0.5f64.powi(retry);
                let residual=f.eval(candidate);
                if !residual.is_finite(){return Err("implicit polish: nonfinite candidate".into());}
                // The residual may not grow materially. Near the zero set,
                // a small tolerance avoids rejecting all tangential moves.
                if residual.abs()>old.abs()+step*1e-4{continue;}
                let good=incident[i].iter().all(|&fi|{
                    let t=out.f[fi];
                    let [a,b,c]=t.map(|v|out.v[v as usize]);
                    let [x,y,z]=t.map(|v|if v as usize==i{candidate}else{out.v[v as usize]});
                    let before=(b-a).cross(c-a);let after=(y-x).cross(z-x);
                    let (u,v)=(before.length(),after.length());
                    let rest=original_cross[fi];let r=rest.length();
                    v.is_finite()&&v>1e-20&&v>u*0.15&&before.dot(after)>0.35*u*v
                        &&v>r*1e-6&&rest.dot(after)>0.05*r*v
                });
                if good{out.v[i]=candidate;break;}
            }
        }
    }
    let out=checked_positions(m,out.v)?;
    validate_vertex_links(&out)?;
    Ok(out)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn projection_improves_sphere_residual_and_preserves_topology(){
        let f=crate::sphere(Vec3::ZERO,1.);
        let m=geomeshy_mesh::prims::icosphere(1.02,2,[0.5;3]).named("sphere");
        let q=implicit_surface_polish(&m,&f,0.1,3,0.25).unwrap();
        let err=|m:&Mesh|m.v.iter().map(|&p|f.eval(p).abs()).sum::<f64>();
        assert!(err(&q)<err(&m));
        assert_eq!(m.f,q.f);assert_eq!(m.c,q.c);
        assert!(q.boundary_loops().unwrap().is_empty());
        assert_eq!(implicit_surface_polish(&m,&f,0.1,2,0.).unwrap().v,m.v);
        assert!(implicit_surface_polish(&m,&f,0.,2,0.3).is_err());
    }
}
