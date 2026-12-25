//! Automatic UV atlas: charts, flattening, packing and an independent quality report.
//!
//! Faces are grouped by normal, each group is flattened close to isometrically, and
//! neighbors are joined while the result stays free of flips, overlaps and strong
//! stretch. The atlas is a separate [`UvMap`]; [`Mesh`] itself carries no UVs, so any
//! later edit of the mesh needs a new unwrap.
use crate::{Mesh, Vec3};

mod chart;
mod pack;
mod report;

pub use report::{layout_ids, UvReport};

pub(crate) type P2 = [f64; 2];

const MAX_FACES: usize = 500_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UvOptions {
    /// Side of the square texture, in texels, the atlas is packed for.
    pub size: usize,
    /// Empty texels kept between charts.
    pub padding: usize,
    /// Edges that bend more than this many degrees are always seams.
    pub hard_angle: f64,
    /// Largest stretch (1 is none) accepted when joining charts to save seams.
    pub max_stretch: f64,
}

impl Default for UvOptions {
    fn default() -> Self {
        UvOptions { size: 1024, padding: 4, hard_angle: 50.0, max_stretch: 1.35 }
    }
}

#[derive(Clone, Debug)]
pub struct UvMap {
    /// Per face and corner, in glTF convention: origin top left, v down, 0 to 1.
    pub uv: Vec<[[f64; 2]; 3]>,
    /// Chart of each face; `u32::MAX` for faces without area.
    pub chart: Vec<u32>,
    pub charts: usize,
    pub options: UvOptions,
}

/// True when a triangle is too thin to carry texture.
pub(crate) fn degenerate(p: [Vec3; 3]) -> bool {
    let longest = (0..3).map(|k| (p[(k + 1) % 3] - p[k]).length()).fold(0.0, f64::max);
    let twice = (p[1] - p[0]).cross(p[2] - p[0]).length();
    twice.is_nan() || twice <= 1e-18 || twice <= longest * longest * 1e-7
}

/// Unwrap a mesh. Faces of different layers never share a chart.
pub fn unwrap(m: &Mesh, o: &UvOptions) -> Result<UvMap, String> {
    if m.f.is_empty() || m.f.len() > MAX_FACES {
        return Err(format!("uv: 1 to {MAX_FACES} triangles required, got {}", m.f.len()));
    }
    if !(64..=8192).contains(&o.size) {
        return Err("uv: size must be 64 to 8192 texels".into());
    }
    if o.padding > o.size / 16 {
        return Err("uv: padding must be at most size / 16".into());
    }
    if !(1.0..=180.0).contains(&o.hard_angle) || !(1.0..=4.0).contains(&o.max_stretch) {
        return Err("uv: hard_angle must be 1..180 and max_stretch 1..4".into());
    }
    if m.f.iter().flatten().any(|&i| i as usize >= m.v.len())
        || m.v.iter().any(|p| p.to_array().iter().any(|x| !x.is_finite() || x.abs() > 1e9))
    {
        return Err("uv: invalid vertex index or position".into());
    }
    let mut part = vec![0u32; m.f.len()];
    for (i, (_, faces)) in m.layers().into_iter().enumerate() {
        for f in faces {
            part[f] = i as u32;
        }
    }
    let charts = chart::charts(m, &part, o);
    if charts.is_empty() {
        return Err("uv: the mesh has no triangle with area".into());
    }
    pack::pack(m.f.len(), &charts, o)
}
