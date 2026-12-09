//! Independent mesh modifiers for procedural modeling. Coordinates are Y-up,
//! distances in meters, angles in degrees. No external kernel is required.
use crate::{rot, Axis, Mesh, Vec3};

type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Min,
    Center,
    Max,
}

fn component(p: Vec3, axis: Axis) -> f64 {
    match axis {
        Axis::X => p.x,
        Axis::Y => p.y,
        Axis::Z => p.z,
    }
}

fn direction(axis: Axis) -> Vec3 {
    match axis {
        Axis::X => Vec3::X,
        Axis::Y => Vec3::Y,
        Axis::Z => Vec3::Z,
    }
}

fn finite(p: Vec3) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}

fn checked_bounds(m: &Mesh) -> Result<(Vec3, Vec3)> {
    if m.f.is_empty() || m.f.len() != m.c.len() {
        return Err("modifier needs a nonempty mesh with face colors");
    }
    if m.v.iter().any(|&p| !finite(p))
        || m.f.iter().flatten().any(|&i| i as usize >= m.v.len())
    {
        return Err("modifier requires finite vertices and valid indices");
    }
    let (lo, hi) = m.used_bounds();
    if !finite(hi - lo) {
        return Err("mesh bounds overflow");
    }
    Ok((lo, hi))
}

fn checked_output(m: Mesh) -> Result<Mesh> {
    if m.v.iter().any(|&p| !finite(p)) {
        Err("modifier produced non-finite vertices")
    } else {
        Ok(m)
    }
}

impl Mesh {
    /// Twist around the bounding-box centerline: zero at min, degrees at max.
    /// Keeps existing triangles and attributes; does not tessellate long edges.
    pub fn twist(&self, axis: Axis, degrees: f64) -> Result<Mesh> {
        if !degrees.is_finite() || degrees.abs() > 3600.0 {
            return Err("twist angle must be finite and within +/-3600 degrees");
        }
        let (lo, hi) = checked_bounds(self)?;
        let span = component(hi - lo, axis);
        if span <= 1e-12 {
            return Err("twist requires nonzero extent on its axis");
        }
        let center = lo + (hi - lo) * 0.5;
        let mut out = self.clone();
        for p in &mut out.v {
            let t = ((component(*p, axis) - component(lo, axis)) / span).clamp(0.0, 1.0);
            *p = center + rot(axis, degrees * t).mul_vec(*p - center);
        }
        checked_output(out)
    }

    /// Scale the cross-section linearly from 1 at min to end_scale at max.
    /// Positive factors avoid collapsing or reflecting an end ring.
    pub fn taper(&self, axis: Axis, end_scale: f64) -> Result<Mesh> {
        if !end_scale.is_finite() || end_scale <= 0.0 {
            return Err("taper end scale must be finite and positive");
        }
        let (lo, hi) = checked_bounds(self)?;
        let span = component(hi - lo, axis);
        if span <= 1e-12 {
            return Err("taper requires nonzero extent on its axis");
        }
        let center = lo + (hi - lo) * 0.5;
        let d = direction(axis);
        let mut out = self.clone();
        for p in &mut out.v {
            let t = ((component(*p, axis) - component(lo, axis)) / span).clamp(0.0, 1.0);
            let rel = *p - center;
            let axial = d * component(rel, axis);
            let scale = (1.0 - t) + t * end_scale;
            *p = center + axial + (rel - axial) * scale;
        }
        checked_output(out)
    }

    /// Bend along axis toward the perpendicular direction. Angle is the total
    /// centerline turn in degrees. The minimum end stays fixed.
    pub fn bend(&self, axis: Axis, toward: Axis, degrees: f64) -> Result<Mesh> {
        if axis == toward || !degrees.is_finite() || degrees.abs() > 180.0 {
            return Err("bend needs distinct axes and finite angle within +/-180 degrees");
        }
        let (lo, hi) = checked_bounds(self)?;
        let span = component(hi - lo, axis);
        if span <= 1e-12 {
            return Err("bend requires nonzero extent on its axis");
        }
        if degrees.abs() < 1e-8 {
            return Ok(self.clone());
        }
        let center = lo + (hi - lo) * 0.5;
        let origin = center + direction(axis) * (component(lo, axis) - component(center, axis));
        let a = direction(axis);
        let b = direction(toward);
        let radius = span / degrees.to_radians();
        if !radius.is_finite() || radius.abs() <= component(hi - lo, toward) * 0.5 {
            return Err("bend radius intersects the cross-section");
        }
        let mut out = self.clone();
        for p in &mut out.v {
            let rel = *p - origin;
            let s = rel.dot(a);
            let x = rel.dot(b);
            let theta = s / radius;
            let (sin, cos) = theta.sin_cos();
            let lateral = 2.0 * radius * (theta * 0.5).sin().powi(2) + x * cos;
            let rest = rel - a * s - b * x;
            *p = origin + a * ((radius - x) * sin) + b * lateral + rest;
        }
        checked_output(out)
    }

    /// Mirror across an axis-aligned plane through an arbitrary coordinate.
    pub fn mirror_at(&self, axis: Axis, coordinate: f64) -> Result<Mesh> {
        checked_bounds(self)?;
        if !coordinate.is_finite() {
            return Err("mirror coordinate must be finite");
        }
        let d = direction(axis);
        let mut out = self.clone();
        for p in &mut out.v {
            *p += d * (2.0 * (coordinate - component(*p, axis)));
        }
        for f in &mut out.f {
            f.swap(1, 2);
        }
        checked_output(out)
    }

    /// Move a referenced-vertex bounding-box anchor to an absolute coordinate.
    pub fn align(&self, axis: Axis, anchor: Anchor, target: f64) -> Result<Mesh> {
        if !target.is_finite() {
            return Err("alignment target must be finite");
        }
        let (lo, hi) = checked_bounds(self)?;
        let a = component(lo, axis);
        let b = component(hi, axis);
        let current = match anchor {
            Anchor::Min => a,
            Anchor::Center => a + (b - a) * 0.5,
            Anchor::Max => b,
        };
        let p = direction(axis) * (target - current);
        checked_output(self.move_by(p.x, p.y, p.z))
    }

    /// Absolute Y-only placement on the top of another mesh.
    /// Does not change X/Z or test for intersection.
    pub fn place_on(&self, base: &Mesh, gap: f64) -> Result<Mesh> {
        if !gap.is_finite() {
            return Err("placement gap must be finite");
        }
        let (_, top) = checked_bounds(base)?;
        self.align(Axis::Y, Anchor::Min, top.y + gap)
    }

    /// Repeat a mesh along a step vector, including the original as copy zero.
    pub fn pattern_linear(&self, count: usize, step: Vec3) -> Result<Mesh> {
        if !finite(step) {
            return Err("pattern step must be finite");
        }
        self.pattern(count, |i| {
            let p = step * i as f64;
            self.move_by(p.x, p.y, p.z)
        })
    }

    /// Repeat around an explicit pivot, rotating each copy's orientation as well.
    /// Copies are spaced evenly over 360 degrees, without duplicating the last.
    pub fn pattern_radial(&self, count: usize, axis: Axis, pivot: Vec3) -> Result<Mesh> {
        if !finite(pivot) {
            return Err("pattern pivot must be finite");
        }
        self.pattern(count, |i| {
            self.rotate_about(axis, 360.0 * i as f64 / count as f64, pivot)
        })
    }

    fn pattern(&self, count: usize, make: impl Fn(usize) -> Mesh) -> Result<Mesh> {
        checked_bounds(self)?;
        // Bound allocations even when called from an untrusted-size script.
        const MAX_ELEMENTS: usize = 2_000_000;
        if count == 0
            || count > 256
            || self.v.len().saturating_mul(count) > MAX_ELEMENTS
            || self.f.len().saturating_mul(count) > MAX_ELEMENTS
        {
            return Err("pattern exceeds limit: 1..256 copies and 2M vertices/faces");
        }
        let parts: Vec<Mesh> = (0..count).map(make).collect();
        if parts.iter().flat_map(|m| &m.v).any(|&p| !finite(p)) {
            return Err("pattern produced non-finite vertices");
        }
        Ok(Mesh::join(&parts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prims, DEFAULT_COLOR};

    fn cube() -> Mesh {
        prims::box_(2.0, 2.0, 2.0, DEFAULT_COLOR)
            .named("armor")
            .metallic()
    }

    #[test]
    fn taper_preserves_attributes_and_scales_top() {
        let m = cube();
        let n = m.taper(Axis::Y, 0.5).unwrap();
        assert_eq!(n.f, m.f);
        assert_eq!(n.c, m.c);
        assert_eq!(n.grp(), m.grp());
        assert_eq!(n.metal, m.metal);
        for (p, q) in m.v.iter().zip(&n.v) {
            let s = if p.y > 0.0 { 0.5 } else { 1.0 };
            assert!((q.x - p.x * s).abs() < 1e-10);
            assert!((q.z - p.z * s).abs() < 1e-10);
            assert_eq!(q.y, p.y);
        }
    }

    #[test]
    fn twist_moves_only_upper_ring_for_quarter_turn() {
        let m = cube();
        let n = m.twist(Axis::Y, 90.0).unwrap();
        for (p, q) in m.v.iter().zip(&n.v) {
            let expected = if p.y > 0.0 {
                Vec3::new(p.z, p.y, -p.x)
            } else {
                *p
            };
            assert!((*q - expected).length() < 1e-10);
        }
        assert_eq!(n.f, m.f);
    }

    #[test]
    fn placement_ignores_unused_vertices_and_keeps_horizontal_offset() {
        let mut m = cube().move_by(4.0, 100.0, 6.0);
        m.v.push(Vec3::new(0.0, -999.0, 0.0));
        let n = m.place_on(&cube(), 0.25).unwrap();
        let (lo, hi) = n.used_bounds();
        assert_eq!(lo, Vec3::new(3.0, 1.25, 5.0));
        assert_eq!(hi, Vec3::new(5.0, 3.25, 7.0));
        let n = n.align(Axis::Z, Anchor::Center, 0.0).unwrap();
        assert_eq!(n.used_bounds().0.z, -1.0);
    }

    #[test]
    fn patterns_are_deterministic_and_keep_groups() {
        let m = cube();
        let n = m.pattern_linear(3, Vec3::new(3.0, 0.0, 0.0)).unwrap();
        assert_eq!(n.f.len(), 36);
        assert_eq!(n.grp().len(), 3);
        assert_eq!(n.used_bounds().1.x, 7.0);
        assert!(n.metal.contains("armor"));
        let seed = m.move_by(3.0, 0.0, 0.0);
        let n = seed.pattern_radial(4, Axis::Y, Vec3::ZERO).unwrap();
        assert_eq!(n.f.len(), 48);
        assert!((n.used_bounds().0.x + 4.0).abs() < 1e-10);
        assert!((n.used_bounds().1.z - 4.0).abs() < 1e-10);
        assert_eq!(n.v, seed.pattern_radial(4, Axis::Y, Vec3::ZERO).unwrap().v);
    }


    #[test]
    fn bend_keeps_base_and_mirror_preserves_winding() {
        let m = cube().scale(0.1, 2.0, 0.1);
        let n = m.bend(Axis::Y, Axis::X, 90.0).unwrap();
        for (p, q) in m.v.iter().zip(&n.v) {
            if p.y < 0.0 {
                assert!((*p - *q).length() < 1e-10);
            } else {
                assert!(q.x > 2.0);
            }
        }
        let mirrored = m.mirror_at(Axis::Y, 3.0).unwrap();
        assert!((mirrored.volume() - m.volume()).abs() < 1e-9);
        assert!((mirrored.used_bounds().0.y - 4.0).abs() < 1e-9);
    }

    #[test]
    fn rejects_invalid_input() {
        let m = cube();
        assert!(m.taper(Axis::Y, 0.0).is_err());
        assert!(m.twist(Axis::Y, f64::NAN).is_err());
        assert!(m.pattern_linear(257, Vec3::X).is_err());
        assert!(m.pattern_radial(0, Axis::Y, Vec3::ZERO).is_err());
        assert!(Mesh::default().align(Axis::X, Anchor::Max, 0.0).is_err());
    }
}
