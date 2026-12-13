//! Planar hole capping with concave polygon ear clipping.
use crate::{Group,Mesh,Rgb,Vec3};
use crate::weld::validate_vertex_links;

type P=[f64;2];
fn turn(a:P,b:P,c:P)->f64 {
    (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])
}
fn on_segment(a:P,b:P,p:P,eps:f64,linear_eps:f64)->bool {
    turn(a,b,p).abs()<=eps
        && p[0]>=a[0].min(b[0])-linear_eps && p[0]<=a[0].max(b[0])+linear_eps
        && p[1]>=a[1].min(b[1])-linear_eps && p[1]<=a[1].max(b[1])+linear_eps
}
fn intersects(a:P,b:P,c:P,d:P,eps:f64,linear_eps:f64)->bool {
    let (x,y,z,w)=(turn(a,b,c),turn(a,b,d),turn(c,d,a),turn(c,d,b));
    ((x>eps&&y< -eps||x< -eps&&y>eps)&&(z>eps&&w< -eps||z< -eps&&w>eps))
        ||on_segment(a,b,c,eps,linear_eps)||on_segment(a,b,d,eps,linear_eps)
        ||on_segment(c,d,a,eps,linear_eps)||on_segment(c,d,b,eps,linear_eps)
}

impl Mesh {
    /// Close a simple, approximately planar boundary using existing vertices.
    /// Supports concave loops; rejects self-crossing projected polygons and
    /// excessive deviation from the Newell plane. No automatic hole selection.
    pub fn fill_boundary(&self,index:usize,tolerance:f64,color:Rgb)->Result<Mesh,String> {
        if !tolerance.is_finite()||tolerance<0.0||color.iter().any(|x|!x.is_finite()||*x<0.0||*x>1.0) {
            return Err("fill_boundary: nonnegative planarity tolerance and valid RGB required".into());
        }
        let loops=self.boundary_loops()?;
        let mut ring=loops.get(index).ok_or("fill_boundary: unknown loop")?.clone();
        let n=ring.len();
        if n>512||self.f.len()+n-2>2_000_000 {
            return Err("fill_boundary: loop/face budget exceeded (512 vertices per loop)".into());
        }
        ring.reverse(); // oppose the existing boundary half-edges
        let p:Vec<_>=ring.iter().map(|&i|self.v[i as usize]).collect();
        let origin=p[0];
        let mut normal=Vec3::ZERO;
        for i in 0..n { normal+=(p[i]-origin).cross(p[(i+1)%n]-origin); }
        let scale=p.iter().map(|&q|(q-origin).length()).fold(0.0f64,f64::max);
        let eps=(scale*scale*1e-12).max(1e-20);
        let linear_eps=(scale*1e-12).max(1e-15);
        if !scale.is_finite()||!normal.length().is_finite()||normal.length()<=eps {
            return Err("fill_boundary: zero or invalid polygon area".into());
        }
        let normal=normal/normal.length();
        if p.iter().any(|&q|(q-origin).dot(normal).abs()>tolerance+linear_eps) {
            return Err("fill_boundary: loop exceeds planarity tolerance".into());
        }
        let axis=if normal.x.abs()<0.9 {Vec3::X}else{Vec3::Y};
        let u=(axis-normal*axis.dot(normal)).normalize();
        let v=normal.cross(u);
        let q:Vec<P>=p.iter().map(|&p|{let r=p-origin;[r.dot(u),r.dot(v)]}).collect();
        for i in 0..n { for j in i+1..n {
            if j==i+1||(i==0&&j==n-1) {continue;}
            if intersects(q[i],q[(i+1)%n],q[j],q[(j+1)%n],eps,linear_eps) {
                return Err("fill_boundary: projected boundary self-intersects".into());
            }
        }}
        let mut remaining:Vec<usize>=(0..n).collect();
        let mut triangles=Vec::with_capacity(n-2);
        while remaining.len()>3 {
            let len=remaining.len();
            let mut ear=None;
            for i in 0..len {
                let (a,b,c)=(remaining[(i+len-1)%len],remaining[i],remaining[(i+1)%len]);
                if turn(q[a],q[b],q[c])<=eps {continue;}
                let blocked=remaining.iter().any(|&j|j!=a&&j!=b&&j!=c
                    &&turn(q[a],q[b],q[j])>= -eps
                    &&turn(q[b],q[c],q[j])>= -eps
                    &&turn(q[c],q[a],q[j])>= -eps);
                if !blocked {ear=Some((i,[ring[a],ring[b],ring[c]]));break;}
            }
            let (i,t)=ear.ok_or("fill_boundary: no nondegenerate ear")?;
            triangles.push(t);
            remaining.remove(i);
        }
        let (a,b,c)=(remaining[0],remaining[1],remaining[2]);
        if turn(q[a],q[b],q[c])<=eps {return Err("fill_boundary: degenerate final ear".into());}
        triangles.push([ring[a],ring[b],ring[c]]);
        let mut out=self.clone();
        let start=out.f.len();
        out.c.extend(std::iter::repeat(color).take(triangles.len()));
        out.f.extend(triangles);
        let mut groups=self.grp();
        let mut name="cap".to_string();
        while groups.iter().any(|g|g.name==name) {name.push('_');}
        groups.push(Group{name,start,end:out.f.len()});
        out.groups=Some(groups);
        validate_vertex_links(&out)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closes_concave_prism_without_new_vertices() {
        let xy=[[0.,0.],[2.,0.],[2.,1.],[1.,1.],[1.,2.],[0.,2.]];
        let mut v=Vec::new();
        for z in [0.,1.] {for p in xy {v.push(Vec3::new(p[0],p[1],z));}}
        let mut f=Vec::new();
        for i in 0..6u32 {
            let j=(i+1)%6;
            f.extend([[i,j,j+6],[i,j+6,i+6]]);
        }
        let m=Mesh::new(v,f,[0.5;3]);
        let a=m.fill_boundary(0,1e-8,[0.5;3]).unwrap();
        let b=a.fill_boundary(0,1e-8,[0.5;3]).unwrap();
        assert_eq!(b.v.len(),12);
        assert_eq!(b.f.len(),20);
        assert!(b.boundary_loops().unwrap().is_empty());
        assert!((b.volume()-3.0).abs()<1e-9);
    }
    #[test]
    fn rejects_nonplanar_or_unknown_loop() {
        let mut m=crate::prims::box_(1.,1.,1.,[0.5;3]).select_facing(Vec3::Y,1.).unwrap();
        assert!(m.fill_boundary(1,1e-8,[0.5;3]).is_err());
        m.v[0].y+=0.2;
        assert!(m.fill_boundary(0,0.001,[0.5;3]).is_err());
    }
}
