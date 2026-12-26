//! Measures a finished atlas from its coordinates alone, not from how it was made.
use super::{chart::singular, degenerate, UvMap, P2};
use crate::Mesh;

#[derive(Clone, Debug, PartialEq)]
pub struct UvReport {
    pub size: usize,
    pub faces: usize,
    pub charts: usize,
    /// Share of the texture covered by charts.
    pub coverage: f64,
    /// Texels whose center lies in more than one triangle.
    pub overlap_texels: usize,
    pub flipped: usize,
    pub outside: usize,
    /// Faces with area on the model and none in the atlas.
    pub collapsed: usize,
    /// Faces too small to own the center of a texel.
    pub below_texel: usize,
    /// Fewest empty texels between two charts (`None` for a single chart).
    pub gutter: Option<usize>,
    /// Texels per meter: area-weighted mean, 2nd and 98th percentile.
    pub density: [f64; 3],
    /// Stretch against the mean density, 1 is none: area-weighted mean, 95th percentile, maximum.
    pub stretch: [f64; 3],
    /// Problems that break baking or filtering.
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

fn cross(a: P2, b: P2, c: P2) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// Chart of every texel center (row by row, `u32::MAX` when empty), the number of
/// texels claimed twice and the faces that own none.
pub fn layout_ids(map: &UvMap, size: usize) -> (Vec<u32>, usize, Vec<bool>) {
    let mut ids = vec![u32::MAX; size * size];
    let mut twice = vec![false; size * size];
    let mut hit = vec![false; map.uv.len()];
    for (f, t) in map.uv.iter().enumerate() {
        if map.chart[f] == u32::MAX {
            continue;
        }
        let p = t.map(|q| [q[0] * size as f64, q[1] * size as f64]);
        let area = cross(p[0], p[1], p[2]);
        if area == 0.0 || !area.is_finite() {
            continue;
        }
        let range = |k: usize| {
            let lo = p.iter().map(|q| q[k]).fold(f64::INFINITY, f64::min);
            let hi = p.iter().map(|q| q[k]).fold(f64::NEG_INFINITY, f64::max);
            ((lo - 0.5).ceil().max(0.0) as usize, ((hi - 0.5).floor().min(size as f64 - 1.0)) as isize)
        };
        let ((x0, x1), (y0, y1)) = (range(0), range(1));
        for y in y0 as isize..=y1 {
            for x in x0 as isize..=x1 {
                let c = [x as f64 + 0.5, y as f64 + 0.5];
                // Signed distances to the edges: centers on a shared edge count once.
                let inside = (0..3).map(|k| {
                    let (a, b) = (p[k], p[(k + 1) % 3]);
                    cross(a, b, c) * area.signum() / (b[0] - a[0]).hypot(b[1] - a[1])
                }).fold(f64::INFINITY, f64::min);
                if inside < -1e-9 {
                    continue;
                }
                hit[f] = true;
                let i = y as usize * size + x as usize;
                if inside > 1e-6 {
                    if ids[i] != u32::MAX && !twice[i] && ids[i] & 0x8000_0000 != 0 {
                        twice[i] = true;
                    }
                    ids[i] = map.chart[f] | 0x8000_0000;
                } else if ids[i] == u32::MAX {
                    ids[i] = map.chart[f];
                }
            }
        }
    }
    for i in &mut ids {
        if *i != u32::MAX {
            *i &= 0x7fff_ffff;
        }
    }
    (ids, twice.iter().filter(|t| **t).count(), hit)
}

/// Smallest number of empty texels between different charts.
fn gutter(ids: &[u32], size: usize) -> Option<usize> {
    let mut near = ids.to_vec();
    let mut far = vec![0u16; near.len()];
    let mut ring: Vec<usize> = (0..near.len()).filter(|&i| near[i] != u32::MAX).collect();
    let mut best: Option<usize> = None;
    let mut step = 0usize;
    // Grow every chart one texel at a time until two of them meet.
    while !ring.is_empty() && best.map_or(true, |b| b > 2 * step) && step < 256 {
        let mut next = Vec::new();
        for &i in &ring {
            let (x, y) = ((i % size) as isize, (i / size) as isize);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (a, b) = (x + dx, y + dy);
                if a < 0 || b < 0 || a >= size as isize || b >= size as isize {
                    continue;
                }
                let j = b as usize * size + a as usize;
                if near[j] == u32::MAX {
                    near[j] = near[i];
                    far[j] = step as u16 + 1;
                    next.push(j);
                } else if near[j] != near[i] {
                    let d = far[i] as usize + far[j] as usize;
                    best = Some(best.map_or(d, |b| b.min(d)));
                }
            }
        }
        ring = next;
        step += 1;
    }
    best
}

impl UvMap {
    /// Quality of this atlas on `m`, the mesh it was made for.
    pub fn report(&self, m: &Mesh) -> Result<UvReport, String> {
        if self.uv.len() != m.f.len() || self.chart.len() != m.f.len() {
            return Err("uv: the mesh changed after it was unwrapped".into());
        }
        let size = self.options.size;
        let (ids, overlap_texels, hit) = layout_ids(self, size);
        let (mut flipped, mut outside, mut collapsed, mut below_texel) = (0, 0, 0, 0);
        let (mut world, mut flat) = (0.0, 0.0);
        let mut rows: Vec<(f64, f64, f64)> = Vec::new();
        for f in 0..m.f.len() {
            let p = m.tri(f);
            if degenerate(p) {
                continue;
            }
            if self.uv[f].iter().flatten().any(|x| !(0.0..=1.0).contains(x)) {
                outside += 1;
            }
            // Back to y up, in texels.
            let t = self.uv[f].map(|q| [q[0] * size as f64, (1.0 - q[1]) * size as f64]);
            let a = cross(t[0], t[1], t[2]) * 0.5;
            let (e1, e2) = (p[1] - p[0], p[2] - p[0]);
            let area = e1.cross(e2).length() * 0.5;
            if a.is_nan() || a.abs() <= area * 1e-9 {
                collapsed += 1;
                continue;
            }
            flipped += usize::from(a < 0.0);
            below_texel += usize::from(!hit[f]);
            let l = e1.length();
            let (hi, lo) = singular(&[[0.0; 2], [l, 0.0], [e1.dot(e2) / l, 2.0 * area / l]], t);
            world += area;
            flat += a.abs();
            rows.push((hi, lo, area));
        }
        let mean = (flat / f64::max(world, 1e-300)).sqrt();
        let spread = |mut v: Vec<(f64, f64)>, at: &[f64]| -> Vec<f64> {
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            at.iter()
                .map(|q| {
                    let mut sum = 0.0;
                    v.iter().find(|x| { sum += x.1; sum >= world * q }).or(v.last()).map_or(0.0, |x| x.0)
                })
                .collect()
        };
        let d = spread(rows.iter().map(|r| ((r.0 * r.1).sqrt(), r.2)).collect(), &[0.02, 0.98]);
        let s: Vec<(f64, f64)> = rows.iter().map(|r| ((r.0 / mean).max(mean / r.1.max(1e-300)), r.2)).collect();
        let average = s.iter().map(|x| x.0 * x.1).sum::<f64>() / f64::max(world, 1e-300);
        let s = spread(s, &[0.95, 1.0]);
        let covered = ids.iter().filter(|i| **i != u32::MAX).count();
        let coverage = covered as f64 / (size * size) as f64;
        let gutter = if self.charts > 1 { gutter(&ids, size) } else { None };
        let (mut errors, mut warnings) = (Vec::new(), Vec::new());
        for (n, what) in [(overlap_texels, "texels are used by more than one face"), (flipped, "faces are mirrored"),
            (outside, "faces leave the 0..1 square"), (collapsed, "faces have no area in the atlas")] {
            if n > 0 {
                errors.push(format!("{n} {what}"));
            }
        }
        if gutter.is_some_and(|g| g + 1 < self.options.padding) {
            warnings.push(format!("charts are only {} texels apart, {} requested", gutter.unwrap_or(0), self.options.padding));
        }
        if below_texel * 20 > m.f.len() {
            warnings.push(format!("{below_texel} faces are smaller than a texel; raise the size"));
        }
        if s[0] > 1.6 {
            warnings.push(format!("5% of the surface is stretched {:.2}x or more", s[0]));
        }
        if coverage < 0.4 {
            warnings.push(format!("only {:.0}% of the texture is used", coverage * 100.0));
        }
        Ok(UvReport {
            size, faces: m.f.len(), charts: self.charts, coverage, overlap_texels, flipped, outside, collapsed,
            below_texel, gutter, density: [mean, d[0], d[1]], stretch: [average, s[0], s[1]], errors, warnings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{unwrap, UvOptions};
    use super::*;
    use crate::{prims, surface, Vec3};

    fn check(m: &Mesh, o: &UvOptions) -> UvReport {
        let r = unwrap(m, o).unwrap().report(m).unwrap();
        assert!(r.errors.is_empty(), "{r:?}");
        r
    }

    #[test]
    fn box_has_one_chart_per_side_and_no_stretch() {
        let r = check(&prims::box_(1.0, 2.0, 0.5, [0.5; 3]), &UvOptions::default());
        assert_eq!(r.charts, 6);
        assert!(r.stretch[2] < 1.001 && r.coverage > 0.6, "{r:?}");
        assert!(r.gutter.unwrap() >= 3, "{r:?}");
    }

    #[test]
    fn cylinder_unrolls_into_a_strip_and_two_caps() {
        let r = check(&prims::cylinder(0.3, 2.0, 24, [0.5; 3]), &UvOptions::default());
        assert_eq!(r.charts, 3, "{r:?}");
        assert!(r.stretch[2] < 1.02, "{r:?}");
    }

    #[test]
    fn curved_and_noisy_surfaces_stay_valid() {
        let ball = prims::icosphere(1.0, 4, [0.5; 3]);
        let rock = surface::displace(&ball, |p, _| 0.3 * surface::fbm3(p * 2.0, 5, 4));
        for m in [ball, rock, prims::torus(1.0, 0.3, 32, 16, [0.5; 3])] {
            let r = check(&m, &UvOptions::default());
            // The torus sits near 45% coverage and moves slightly with platform
            // float rounding; 40% matches the report's own coverage warning floor.
            assert!(r.stretch[1] < 1.6 && r.coverage > 0.40, "{r:?}");
            assert!(r.charts < m.f.len() / 20, "{r:?}");
        }
    }

    #[test]
    fn layers_do_not_share_charts_and_slivers_are_ignored() {
        let a = prims::box_(1.0, 1.0, 1.0, [0.5; 3]).named("a");
        let mut m = Mesh::join([&a, &a.move_by(3.0, 0.0, 0.0).named("b")]);
        let n = m.v.len() as u32;
        m.v.extend([Vec3::ZERO, Vec3::X, Vec3::X * 2.0]);
        m.f.push([n, n + 1, n + 2]);
        m.c.push([0.5; 3]);
        m.groups.as_mut().unwrap()[1].end += 1;
        let map = unwrap(&m, &UvOptions::default()).unwrap();
        assert_eq!((map.charts, map.chart[24]), (12, u32::MAX));
        assert!(map.report(&m).unwrap().errors.is_empty());
        assert!(map.report(&a).is_err());
    }

    #[test]
    fn report_catches_a_broken_atlas() {
        let m = prims::box_(1.0, 1.0, 1.0, [0.5; 3]);
        let mut map = unwrap(&m, &UvOptions { size: 256, ..Default::default() }).unwrap();
        map.uv[0] = map.uv[5];
        map.uv[3].swap(0, 1);
        map.uv[7][0][0] = 1.5;
        map.uv[9] = [[0.5; 2]; 3];
        let r = map.report(&m).unwrap();
        assert!(r.overlap_texels > 100 && r.flipped == 1 && r.outside == 1 && r.collapsed == 1, "{r:?}");
        assert_eq!(r.errors.len(), 4);
    }

    #[test]
    fn same_input_same_atlas_and_bad_options_fail() {
        let m = prims::sphere(1.0, 24, 16, [0.5; 3]);
        let o = UvOptions::default();
        assert_eq!(unwrap(&m, &o).unwrap().uv, unwrap(&m, &o).unwrap().uv);
        assert!(unwrap(&m, &UvOptions { size: 10, ..o }).is_err());
        assert!(unwrap(&m, &UvOptions { max_stretch: f64::NAN, ..o }).is_err());
        assert!(unwrap(&Mesh::default(), &o).is_err());
    }
}
