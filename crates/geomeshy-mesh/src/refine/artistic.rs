//! Artist-directed, bounded surface edits on the existing refinement topology.
//! All directions and planes are in world space; lengths are meters.
use super::{advance, finite, Mesh, RefineMask, RefineOptions, Topology, Vec3};
use crate::{topology::{rebuild, validate_indexed}, weld::validate_vertex_links};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub enum ArtisticBrush {
    Clay { amount: f64 },
    Plane { point: Vec3, normal: Vec3, scrape_only: bool },
    Pinch { point: Vec3, axis: Vec3 },
    Sharpen { gain: f64 },
    Grooves { origin: Vec3, across: Vec3, wavelength: f64, depth: f64 },
}

fn unit(v: Vec3) -> Result<Vec3, String> {
    if !finite(v) || v.length() <= 1e-10 {
        return Err("artistic: finite nonzero direction required".into());
    }
    Ok(v.normalize())
}

impl ArtisticBrush {
    fn checked(self) -> Result<Self, String> {
        match self {
            Self::Clay { amount } if amount.is_finite() && amount.abs() <= 1e6 => Ok(self),
            Self::Plane { point, normal, scrape_only } if finite(point) =>
                Ok(Self::Plane { point, normal: unit(normal)?, scrape_only }),
            Self::Pinch { point, axis } if finite(point) =>
                Ok(Self::Pinch { point, axis: unit(axis)? }),
            Self::Sharpen { gain } if gain.is_finite() && (0.0..=2.0).contains(&gain) => Ok(self),
            Self::Grooves { origin, across, wavelength, depth }
                if finite(origin) && wavelength.is_finite() && (1e-6..=1e6).contains(&wavelength)
                && depth.is_finite() && depth.abs() <= 0.5 * wavelength =>
                Ok(Self::Grooves { origin, across: unit(across)?, wavelength, depth }),
            _ => Err("artistic: invalid brush parameters".into()),
        }
    }
}

// Fit a frozen rest-space displacement without accumulating the effect each
// iteration. The shared advance() protects boundaries and caps local steps.
fn fit(rest: &Mesh, target: &[Vec3], top: &Topology, o: &RefineOptions) -> Result<Mesh,String> {
    if target.iter().any(|&d| !finite(d)) {
        return Err("artistic: invalid displacement".into());
    }
    let mut out = rest.clone();
    for _ in 0..o.iterations {
        let delta: Vec<_> = target.iter().enumerate().map(|(i, &d)| {
            (rest.v[i] + d - out.v[i]) * o.strength
        }).collect();
        out = advance(&out, rest, top, &delta, o)?;
    }
    validate_vertex_links(&out)?;
    Ok(out)
}

impl Mesh {
    /// Apply a brush to an explicit rest-space mask. Layer, color seam and
    /// feature protection are inherited from RefineOptions. No collision solve.
    pub fn artistic_sculpt(&self, mask: &RefineMask, brush: ArtisticBrush,
        o: &RefineOptions) -> Result<Mesh,String> {
        o.check(self)?;
        if !mask.matches(self) {
            return Err("artistic: mask must match rest geometry".into());
        }
        let brush = brush.checked()?;
        let top = Topology::new(self, o)?;
        let normals = top.normals(self);
        let target: Vec<_> = self.v.iter().enumerate().map(|(i,&p)| {
            if top.locked[i] || mask.weights()[i] == 0.0 { return Vec3::ZERO; }
            let n = normals[i];
            let d = match brush {
                ArtisticBrush::Clay { amount } => n * amount,
                ArtisticBrush::Plane { point, normal, scrape_only } => {
                    let h = (p-point).dot(normal);
                    normal * -(if scrape_only { h.max(0.0) } else { h })
                }
                ArtisticBrush::Pinch { point, axis } => {
                    let r = point-p;
                    let toward = r-axis*r.dot(axis);
                    toward-n*toward.dot(n)
                }
                ArtisticBrush::Sharpen { gain } => n * (p-top.mean(self,i)).dot(n) * gain,
                ArtisticBrush::Grooves { origin, across, wavelength, depth } => {
                    // Smooth periodic troughs, not random noise. Negative
                    // depth creates raised ribs. Direction is across grooves.
                    let phase = (p-origin).dot(across)/wavelength;
                    let wave = 0.5 - 0.5*(std::f64::consts::TAU*phase.rem_euclid(1.0)).cos();
                    n * (-depth*wave)
                }
            };
            d * mask.weights()[i]
        }).collect();
        fit(self, &target, &top, o)
    }

    /// Blend an independently saved position layer onto its base. Colors,
    /// groups, indices and flags are those of the base. Gain 0 is identity;
    /// gain 1 targets the authored layer, subject to safety constraints.
    pub fn artistic_layer(&self, edited: &Mesh, mask: &RefineMask,
        gain: f64, o: &RefineOptions) -> Result<Mesh,String> {
        o.check(self)?;
        o.check(edited)?;
        if !mask.matches(self) || self.f != edited.f || self.v.len() != edited.v.len()
            || !gain.is_finite() || !(0.0..=1.0).contains(&gain) {
            return Err("artistic layer: matching topology, mask and gain 0..1 required".into());
        }
        let top = Topology::new(self,o)?;
        let target: Vec<_> = self.v.iter().zip(&edited.v).zip(mask.weights())
            .map(|((&a,&b),&w)| (b-a)*(w*gain)).collect();
        fit(self,&target,&top,o)
    }

    /// Find indexed material boundaries, optionally including named layers.
    pub fn material_boundary_mask(&self, threshold:f64, include_layers:bool,
        o:&RefineOptions) -> Result<RefineMask,String> {
        o.check(self)?;
        if !threshold.is_finite() || !(0.0..=1.74).contains(&threshold) {
            return Err("material boundary: RGB threshold 0..1.74 required".into());
        }
        let top=Topology::new(self,o)?;
        let mut weights=vec![0.;self.v.len()];
        for (&(a,b),faces) in &top.edges {
            if let [i,j]=faces.as_slice() {
                if (top.selected[*i] || top.selected[*j]) &&
                    (super::rgb_distance(self.c[*i],self.c[*j])>threshold ||
                    (include_layers && top.owners[*i]!=top.owners[*j])) {
                    weights[a]=1.; weights[b]=1.;
                }
            }
        }
        RefineMask::new(self,weights)
    }

    /// Hard per-face recolor; no diffusion or geometry edits.
    pub fn paint_masked_hard(&self,mask:&RefineMask,color:crate::Rgb,
        cutoff:f64,o:&RefineOptions) -> Result<Mesh,String> {
        o.check(self)?;
        if !mask.matches(self) || !cutoff.is_finite() || !(0.0..=1.0).contains(&cutoff)
            || color.iter().any(|x|!x.is_finite() || !(0.0..=1.0).contains(x)) {
            return Err("paint masked: matching mask, RGB and cutoff 0..1 required".into());
        }
        let top=Topology::new(self,o)?;
        let mut out=self.clone();
        for (i,f) in self.f.iter().enumerate() {
            let w=f.iter().map(|&v|mask.weights()[v as usize]).sum::<f64>()/3.;
            if top.selected[i] && w>0. && w>=cutoff { out.c[i]=color; }
        }
        Ok(out)
    }

    /// One conforming edge-split pass in a selected region. The longest
    /// eligible edges are split first within an explicit triangle budget.
    /// Midpoints stay on the original piecewise-linear surface. This creates
    /// resolution, not curvature; sculpt or project afterwards.
    pub fn subdivide_detail(&self, mask: &RefineMask, min_weight: f64,
        max_edge: f64, max_triangles: usize, o: &RefineOptions) -> Result<Mesh,String> {
        o.check(self)?;
        if !mask.matches(self) || !min_weight.is_finite() || !(0.0..=1.0).contains(&min_weight)
            || !max_edge.is_finite() || max_edge <= 1e-8
            || max_triangles < self.f.len() || max_triangles > 250_000 {
            return Err("subdivide detail: matching mask, positive edge length and explicit valid triangle budget required".into());
        }
        let top = Topology::new(self,o)?;
        let mut eligible = Vec::new();
        for (&(a,b), faces) in &top.edges {
            let weight = mask.weights()[a].max(mask.weights()[b]);
            // Split only edges whose incident faces are selected. Shared
            // edges are split once, including at the mask transition.
            if weight > 0.0 && weight >= min_weight && faces.iter().all(|&f| top.selected[f]) {
                let length = (self.v[a]-self.v[b]).length();
                if length > max_edge { eligible.push((length,a,b,faces.len())); }
            }
        }
        eligible.sort_by(|a,b| b.0.total_cmp(&a.0).then_with(|| (a.1,a.2).cmp(&(b.1,b.2))));
        let mut vertices = self.v.clone();
        let mut mids = BTreeMap::<(usize,usize),u32>::new();
        let mut count = self.f.len();
        for (_,a,b,cost) in eligible {
            if count+cost > max_triangles || vertices.len() >= 250_000 { continue; }
            mids.insert((a,b),vertices.len() as u32);
            vertices.push((self.v[a]+self.v[b])*0.5);
            count += cost;
        }
        if mids.is_empty() { return Ok(self.clone()); }
        let mid = |a:u32,b:u32| mids.get(&(a.min(b) as usize,a.max(b) as usize)).copied();
        let children = self.f.iter().map(|&[a,b,c]| {
            match (mid(a,b),mid(b,c),mid(c,a)) {
                (None,None,None) => vec![[a,b,c]],
                (Some(x),None,None) => vec![[a,x,c],[x,b,c]],
                (None,Some(y),None) => vec![[b,y,a],[y,c,a]],
                (None,None,Some(z)) => vec![[c,z,b],[z,a,b]],
                (Some(x),Some(y),None) => vec![[b,y,x],[a,x,c],[x,y,c]],
                (None,Some(y),Some(z)) => vec![[c,z,y],[b,y,a],[y,z,a]],
                (Some(x),None,Some(z)) => vec![[a,x,z],[c,z,b],[z,x,b]],
                (Some(x),Some(y),Some(z)) => vec![[a,x,z],[x,b,y],[z,y,c],[x,y,z]],
            }
        }).collect();
        let out = rebuild(self,vertices,children).map_err(str::to_owned)?;
        validate_indexed(&out).map_err(str::to_owned)?;
        validate_vertex_links(&out)?;
        debug_assert_eq!(out.f.len(),count);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fan(z:f64) -> Mesh {
        Mesh::new(vec![Vec3::new(-1.,-1.,0.),Vec3::new(1.,-1.,0.),
            Vec3::new(1.,1.,0.),Vec3::new(-1.,1.,0.),Vec3::new(0.,0.,z)],
            vec![[0,1,4],[1,2,4],[2,3,4],[3,0,4]],[0.5;3])
    }
    fn opts() -> RefineOptions {
        RefineOptions { feature_angle:180., strength:0.6, iterations:8,
            max_displacement:0.1, ..Default::default() }
    }
    #[test]
    fn plane_clay_and_sharpen_preserve_boundaries() {
        let m=fan(0.2);
        let mask=RefineMask::new(&m,vec![0.,0.,0.,0.,1.]).unwrap();
        let p=m.artistic_sculpt(&mask,ArtisticBrush::Plane {
            point:Vec3::ZERO, normal:Vec3::Z,scrape_only:true },&opts()).unwrap();
        assert!(p.v[4].z < m.v[4].z);
        let c=m.artistic_sculpt(&mask,ArtisticBrush::Clay { amount:0.04 },&opts()).unwrap();
        let s=m.artistic_sculpt(&mask,ArtisticBrush::Sharpen { gain:0.2 },&opts()).unwrap();
        for n in [&p,&c,&s] {
            assert_eq!(n.f,m.f); assert_eq!(n.c,m.c);
            assert_eq!(&n.v[..4],&m.v[..4]);
            assert!((n.v[4]-m.v[4]).length()<=0.100000001);
        }
        assert!(c.v[4].z>m.v[4].z && s.v[4].z>m.v[4].z);
        assert!(m.artistic_sculpt(&mask,ArtisticBrush::Clay { amount:f64::NAN },&opts()).is_err());
        assert!(p.artistic_sculpt(&mask,ArtisticBrush::Clay { amount:0.01 },&opts()).is_err());
    }
    #[test]
    fn grooves_and_layers_have_rest_space_targets() {
        let m=fan(0.);
        let mask=RefineMask::new(&m,vec![0.,0.,0.,0.,1.]).unwrap();
        let brush=ArtisticBrush::Grooves { origin:Vec3::new(-0.1,0.,0.),
            across:Vec3::X,wavelength:0.2,depth:0.03 };
        let n=m.artistic_sculpt(&mask,brush,&opts()).unwrap();
        assert!(n.v[4].z < -0.02);
        assert_eq!(n.v,m.artistic_sculpt(&mask,brush,&opts()).unwrap().v);
        let zero=m.artistic_layer(&n,&mask,0.,&opts()).unwrap();
        assert_eq!(zero.v,m.v);
        let half=m.artistic_layer(&n,&mask,0.5,&opts()).unwrap();
        assert!(half.v[4].z<0. && half.v[4].z>n.v[4].z);
    }
    #[test]
    fn pinch_reduces_distance_to_line() {
        let mut m=fan(0.);
        m.v[4].x=0.2;
        let mask=RefineMask::new(&m,vec![0.,0.,0.,0.,1.]).unwrap();
        let n=m.artistic_sculpt(&mask,ArtisticBrush::Pinch {
            point:Vec3::ZERO,axis:Vec3::Y },&opts()).unwrap();
        assert!(n.v[4].x < m.v[4].x);
        assert_eq!(&n.v[..4],&m.v[..4]);
    }
    #[test]
    fn hard_paint_and_seam_diagnostics_preserve_geometry() {
        let m=fan(0.);
        let mask=RefineMask::new(&m,vec![1.,1.,0.,0.,1.]).unwrap();
        let p=m.paint_masked_hard(&mask,[1.,0.,0.],0.9,&opts()).unwrap();
        assert_eq!(p.v,m.v); assert_eq!(p.f,m.f);
        assert_eq!(p.c[0],[1.,0.,0.]);
        assert_eq!(p.c[1],m.c[1]);
        let seam=p.material_boundary_mask(0.1,false,&opts()).unwrap();
        assert_eq!(seam.stats().affected,3);
    }
    #[test]
    fn subdivision_is_conforming_budgeted_and_preserves_color() {
        let m=crate::prims::icosphere(1.,2,[0.5;3]).named("hair").shade_smooth();
        let mask=m.spatial_mask(&[Vec3::Z],0.7).unwrap();
        let n=m.subdivide_detail(&mask,0.1,0.01,m.f.len()+40,&opts()).unwrap();
        assert!(n.f.len()>m.f.len() && n.f.len()<=m.f.len()+40);
        assert!(n.boundary_loops().unwrap().is_empty());
        assert!(n.c.iter().all(|c|*c==[0.5;3]));
        assert_eq!(n.smooth,m.smooth);
        assert_eq!(n.grp()[0].name,"hair");
        assert!(m.subdivide_detail(&mask,0.1,0.01,m.f.len()-1,&opts()).is_err());
    }
}
