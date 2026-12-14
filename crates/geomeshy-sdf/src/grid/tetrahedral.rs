//! Conforming marching tetrahedra fallback for ambiguous Surface Nets cells.
//! All cubes use the same Freudenthal split; adjacent cubes agree on the
//! diagonal of every shared face. Crossing vertices are keyed by global
//! lattice edge, including face and body diagonals.
use super::{corner, vec3, VolumeGrid, MAX_FACES};
use geomeshy_core::{Rgb,Vec3};
use geomeshy_mesh::{Mesh,weld::validate_vertex_links};
use std::collections::HashMap;

const TETS:[[usize;4];6]=[
    [0,1,3,7],[0,1,5,7],[0,2,3,7],
    [0,2,6,7],[0,4,5,7],[0,4,6,7],
];

impl VolumeGrid {
    /// Extract the piecewise-linear iso surface of a conforming tetrahedral
    /// lattice. Unlike one-vertex-per-cell Surface Nets, multiple sheets in
    /// a cube retain their own vertices. This can produce more triangles.
    /// The caller's budget is hard; no decimation or coarsening is implicit.
    /// Exact/near lattice-vertex crossings are placed just inside the edge
    /// (at most 1e-5 of its length) to avoid zero-area endpoint coincidences.
    pub fn extract_tetrahedral(&self,iso:f64,color:Rgb,max_triangles:usize)->Result<Mesh,String>{
        if !iso.is_finite() || color.iter().any(|&v|!v.is_finite() || !(0.0..=1.0).contains(&v))
            || !(1..=MAX_FACES).contains(&max_triangles) {
            return Err("volume_grid tetrahedral: invalid iso, color or triangle budget".into());
        }
        let [nx,ny,nz]=self.dims;
        for i in 0..nx {for j in 0..ny {for k in 0..nz {
            let v=self.data[self.idx([i,j,k])]-iso;
            if !v.is_finite() {return Err("volume_grid tetrahedral: iso subtraction overflow".into());}
            if (i==0||j==0||k==0||i==nx-1||j==ny-1||k==nz-1) && v<=0. {
                return Err("volume_grid tetrahedral: iso surface touches domain boundary".into());
            }
        }}}
        let mut vertices=Vec::<Vec3>::new();
        let mut faces=Vec::<[u32;3]>::new();
        let mut crossings=HashMap::<(usize,usize),u32>::new();
        for i in 0..nx-1 {for j in 0..ny-1 {for k in 0..nz-1 {
            let q=[i,j,k];
            let corners:[[usize;3];8]=std::array::from_fn(|n|{
                let c=corner(n);
                [q[0]+c[0],q[1]+c[1],q[2]+c[2]]
            });
            let ids=corners.map(|p|self.idx(p));
            let values=ids.map(|n|self.data[n]-iso);
            let count=values.iter().filter(|&&v|v<0.).count();
            if count==0||count==8 {continue;}
            let positions=corners.map(|p|self.lo+vec3(p)*self.step);
            for tet in TETS {
                let mut inside=[0usize;4];let mut outside=[0usize;4];
                let (mut ni,mut no)=(0usize,0usize);
                for t in tet {
                    if values[t]<0. {inside[ni]=t;ni+=1;}
                    else {outside[no]=t;no+=1;}
                }
                if ni==0||no==0 {continue;}
                let required=if ni==2 {2}else{1};
                if faces.len()+required>max_triangles {
                    return Err("volume_grid tetrahedral: triangle budget exceeded".into());
                }
                let mut edge=|a:usize,b:usize|->u32 {
                    let key=(ids[a].min(ids[b]),ids[a].max(ids[b]));
                    if let Some(&id)=crossings.get(&key){return id;}
                    // Scaled interpolation avoids overflow. Keep crossings
                    // off lattice endpoints without altering corner signs.
                    let x=values[a];let y=values[b];
                    let scale=x.abs().max(y.abs());
                    let t=((x/scale)/(x/scale-y/scale)).clamp(1e-5,1.-1e-5);
                    let p=positions[a]+(positions[b]-positions[a])*t;
                    let id=vertices.len() as u32;
                    vertices.push(p);crossings.insert(key,id);id
                };
                let mut tris=[[0u32;3];2];
                if ni==1 {
                    let a=inside[0];
                    tris[0]=[edge(a,outside[0]),edge(a,outside[1]),edge(a,outside[2])];
                }else if no==1 {
                    let a=outside[0];
                    tris[0]=[edge(inside[0],a),edge(inside[1],a),edge(inside[2],a)];
                }else{
                    let (a,b,c,d)=(inside[0],inside[1],outside[0],outside[1]);
                    let (ac,ad,bc,bd)=(edge(a,c),edge(a,d),edge(b,c),edge(b,d));
                    tris[0]=[ac,ad,bd];tris[1]=[ac,bd,bc];
                }
                let mean=|v:&[usize]|v.iter().fold(Vec3::ZERO,|s,&n|s+positions[n])/v.len() as f64;
                let outward=mean(&outside[..no])-mean(&inside[..ni]);
                for mut f in tris.into_iter().take(required) {
                    let [a,b,c]=f.map(|n|vertices[n as usize]);
                    let orientation=(b-a).cross(c-a).dot(outward);
                    if !orientation.is_finite() || orientation==0. {
                        return Err("volume_grid tetrahedral: degenerate crossing".into());
                    }
                    if orientation<0. {f.swap(1,2);}
                    faces.push(f);
                }
            }
        }}}
        if faces.is_empty(){return Ok(Mesh::default());}
        let m=Mesh::new(vertices,faces,color);
        validate_vertex_links(&m).map_err(|e|format!("volume_grid tetrahedral: invalid surface: {e}"))?;
        if !m.boundary_loops()?.is_empty(){
            return Err("volume_grid tetrahedral: extracted surface is open".into());
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{sphere,Sdf};
    #[test]
    fn shared_face_diagonal_ambiguity_is_resolved(){
        // Two negative lattice vertices diagonally opposite on an XY face.
        // A one-vertex-per-cell representation collapses the two crossings
        // on the face onto one dual edge. The conforming tetrahedral split
        // represents the chosen piecewise-linear interpolation explicitly.
        let f=Sdf::new(|p|{
            (p-Vec3::new(1.,1.,1.)).length().min((p-Vec3::new(2.,2.,1.)).length())-0.3
        });
        let g=VolumeGrid::sample(&f,Vec3::ZERO,Vec3::new(4.,4.,4.),1.).unwrap();
        assert!(g.extract(0.,[0.5;3],10000).is_err());
        let m=g.extract_tetrahedral(0.,[0.5;3],10000).unwrap();
        assert!(m.volume()>0.);
        assert!(m.boundary_loops().unwrap().is_empty());
        let b=g.extract_tetrahedral(0.,[0.5;3],10000).unwrap();
        assert_eq!(m.f,b.f);assert_eq!(m.v,b.v);
    }
    #[test]
    fn sphere_exact_lattice_crossings_and_limits(){
        let f=sphere(Vec3::ZERO,1.);
        let g=VolumeGrid::sample(&f,Vec3::new(-2.,-2.,-2.),Vec3::new(2.,2.,2.),0.25).unwrap();
        let m=g.extract_tetrahedral(0.,[0.6;3],10000).unwrap();
        assert!(m.boundary_loops().unwrap().is_empty());
        assert!((m.volume()-4.*std::f64::consts::PI/3.).abs()<0.3);
        assert!(g.extract_tetrahedral(0.,[0.6;3],10).unwrap_err().contains("budget"));
        assert!(g.extract_tetrahedral(-2.,[0.6;3],10000).unwrap().is_empty());
        assert!(g.extract_tetrahedral(2.,[0.6;3],10000).is_err());
    }
}
