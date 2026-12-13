//! Polyline curves: Bezier, centripetal Catmull-Rom, clamped B-spline, resampling, frames.

use geomeshy_core::Vec3;

/// Point on a Bezier curve of any degree (de Casteljau).
fn bezier_point(ctrl: &[Vec3], t: f64) -> Vec3 {
    let mut p = ctrl.to_vec();
    for level in (1..p.len()).rev() {
        for i in 0..level {
            p[i] = p[i] * (1.0 - t) + p[i + 1] * t;
        }
    }
    p[0]
}

/// `samples` points on the Bezier curve defined by `ctrl` (both ends included).
pub fn bezier(ctrl: &[Vec3], samples: usize) -> Result<Vec<Vec3>, String> {
    if ctrl.len() < 2 {
        return Err("bezier: needs at least 2 control points".into());
    }
    if samples < 2 {
        return Err("bezier: needs at least 2 samples".into());
    }
    Ok((0..samples)
        .map(|i| bezier_point(ctrl, i as f64 / (samples - 1) as f64))
        .collect())
}

/// Centripetal Catmull-Rom spline through `ctrl`: `per_segment` samples per span, the
/// curve passes through every control point and never overshoots or loops.
pub fn catmull_rom(ctrl: &[Vec3], per_segment: usize) -> Result<Vec<Vec3>, String> {
    if ctrl.len() < 2 {
        return Err("catmull_rom: needs at least 2 points".into());
    }
    if per_segment < 1 {
        return Err("catmull_rom: needs at least 1 sample per segment".into());
    }
    let n = ctrl.len();
    let at = |i: isize| -> Vec3 {
        if i < 0 {
            ctrl[0] * 2.0 - ctrl[1]
        } else if i as usize >= n {
            ctrl[n - 1] * 2.0 - ctrl[n - 2]
        } else {
            ctrl[i as usize]
        }
    };
    let knot = |a: Vec3, b: Vec3, prev: f64| prev + (b - a).length().max(1e-9).sqrt();
    let mut out = Vec::with_capacity((n - 1) * per_segment + 1);
    for s in 0..n - 1 {
        let (p0, p1, p2, p3) = (at(s as isize - 1), ctrl[s], ctrl[s + 1], at(s as isize + 2));
        let t0 = 0.0;
        let t1 = knot(p0, p1, t0);
        let t2 = knot(p1, p2, t1);
        let t3 = knot(p2, p3, t2);
        for j in 0..per_segment {
            let t = t1 + (t2 - t1) * j as f64 / per_segment as f64;
            let l = |a: Vec3, b: Vec3, ta: f64, tb: f64| a * ((tb - t) / (tb - ta)) + b * ((t - ta) / (tb - ta));
            let a1 = l(p0, p1, t0, t1);
            let a2 = l(p1, p2, t1, t2);
            let a3 = l(p2, p3, t2, t3);
            let b1 = l(a1, a2, t0, t2);
            let b2 = l(a2, a3, t1, t3);
            out.push(l(b1, b2, t1, t2));
        }
    }
    out.push(ctrl[n - 1]);
    Ok(out)
}

/// Clamped uniform B-spline of `degree` (de Boor): starts and ends on the end control points.
pub fn bspline(ctrl: &[Vec3], degree: usize, samples: usize) -> Result<Vec<Vec3>, String> {
    if degree < 1 {
        return Err("bspline: degree must be >= 1".into());
    }
    if ctrl.len() <= degree {
        return Err(format!("bspline: degree {degree} needs at least {} control points", degree + 1));
    }
    if samples < 2 {
        return Err("bspline: needs at least 2 samples".into());
    }
    let n = ctrl.len() - 1;
    let spans = n + 1 - degree;
    let mut knots = vec![0.0; degree + 1];
    knots.extend((1..spans).map(|i| i as f64 / spans as f64));
    knots.extend(vec![1.0; degree + 1]);
    let eval = |u: f64| -> Vec3 {
        // Last span that is not degenerate; u == 1 stays in the final span.
        let k = (degree..=n).rev().find(|&k| knots[k] <= u).unwrap_or(degree);
        let mut d: Vec<Vec3> = (0..=degree).map(|j| ctrl[j + k - degree]).collect();
        for r in 1..=degree {
            for j in (r..=degree).rev() {
                let i = j + k - degree;
                let den = knots[i + degree + 1 - r] - knots[i];
                let a = if den.abs() < 1e-12 { 0.0 } else { (u - knots[i]) / den };
                d[j] = d[j - 1] * (1.0 - a) + d[j] * a;
            }
        }
        d[degree]
    };
    Ok((0..samples).map(|i| eval(i as f64 / (samples - 1) as f64)).collect())
}

/// Polyline length.
pub fn length(pts: &[Vec3]) -> f64 {
    pts.windows(2).map(|w| (w[1] - w[0]).length()).sum()
}

/// `n` points spaced evenly by arc length; first and last points are kept.
pub fn resample(pts: &[Vec3], n: usize) -> Result<Vec<Vec3>, String> {
    if pts.len() < 2 || n < 2 {
        return Err("resample: needs >= 2 points and >= 2 samples".into());
    }
    let mut acc = vec![0.0];
    for w in pts.windows(2) {
        acc.push(acc.last().unwrap() + (w[1] - w[0]).length());
    }
    let total = *acc.last().unwrap();
    if total < 1e-12 {
        return Err("resample: curve has zero length".into());
    }
    let mut seg = 0;
    Ok((0..n)
        .map(|i| {
            let s = total * i as f64 / (n - 1) as f64;
            while seg + 2 < pts.len() && acc[seg + 1] < s {
                seg += 1;
            }
            let span = (acc[seg + 1] - acc[seg]).max(1e-12);
            let t = ((s - acc[seg]) / span).clamp(0.0, 1.0);
            pts[seg] * (1.0 - t) + pts[seg + 1] * t
        })
        .collect())
}

/// A point on a curve with an orthonormal frame (`normal` x `binormal` = `tangent`).
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub pos: Vec3,
    pub tangent: Vec3,
    pub normal: Vec3,
    pub binormal: Vec3,
}

/// Parallel-transport frames along a polyline: no sudden spin, so sweeps do not twist.
pub fn frames(path: &[Vec3]) -> Result<Vec<Frame>, String> {
    frames_with_reference(path, None)
}

/// Like [`frames`], but the first `normal` is the projection of `reference` onto the plane
/// perpendicular to the path, so section axes line up with a world direction (e.g. width
/// along X). If `reference` is nearly parallel to the path start, `fallback` is used.
pub fn frames_with_reference(path: &[Vec3], reference: Option<(Vec3, Vec3)>) -> Result<Vec<Frame>, String> {
    let n = path.len();
    if n < 2 {
        return Err("frames: needs at least 2 points".into());
    }
    if path.iter().any(|p| p.to_array().iter().any(|x| !x.is_finite())) {
        return Err("frames: non-finite path".into());
    }
    let mut out: Vec<Frame> = Vec::with_capacity(n);
    let mut last_t = Vec3::ZERO;
    for i in 0..n {
        let g = if i == 0 {
            path[1] - path[0]
        } else if i == n - 1 {
            path[n - 1] - path[n - 2]
        } else {
            (path[i + 1] - path[i - 1]) * 0.5
        };
        let mut t = g.normalize();
        if t.length() < 0.5 {
            // Coincident points: reuse the previous direction.
            if i == 0 {
                return Err("frames: first two points coincide".into());
            }
            t = last_t;
        }
        last_t = t;
        let normal = match out.last() {
            None => match reference {
                Some((r, fallback)) => {
                    let r = if r.normalize().dot(t).abs() > 0.9 { fallback } else { r };
                    (r - t * r.dot(t)).normalize()
                }
                None => {
                    let r = if t.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
                    r.cross(t).normalize()
                }
            },
            Some(p) => {
                // Minimal rotation mapping the previous tangent onto t.
                // Unlike simple projection, this remains defined when the
                // next tangent is parallel to the previous normal.
                let axis = p.tangent.cross(t);
                let dot = p.tangent.dot(t).clamp(-1.0, 1.0);
                let r = if dot > -1.0 + 1e-10 {
                    p.normal + axis.cross(p.normal)
                        + axis.cross(axis.cross(p.normal)) / (1.0 + dot)
                } else {
                    // Antiparallel tangents: choose the previous normal as
                    // the deterministic half-turn axis.
                    p.normal
                };
                (r - t * r.dot(t)).normalize()
            },
        };
        let normal = if normal.length() < 0.5 {
            let r = if t.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
            (r - t * r.dot(t)).normalize()
        } else { normal };
        let binormal = t.cross(normal);
        out.push(Frame { pos: path[i], tangent: t, normal, binormal });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3::new(x, y, z)
    }

    #[test]
    fn bezier_hits_ends_and_midpoint() {
        let c = [p(0., 0., 0.), p(1., 2., 0.), p(2., 0., 0.)];
        let b = bezier(&c, 5).unwrap();
        assert_eq!(b[0], c[0]);
        assert_eq!(b[4], c[2]);
        assert!((b[2] - p(1., 1., 0.)).length() < 1e-12);
        assert!(bezier(&c[..1], 5).is_err());
    }

    #[test]
    fn catmull_rom_interpolates_every_control_point() {
        let c = [p(0., 0., 0.), p(1., 1., 0.), p(2., 0., 0.), p(3., 1., 1.)];
        let s = catmull_rom(&c, 8).unwrap();
        assert_eq!(s.len(), 3 * 8 + 1);
        for (i, q) in c.iter().enumerate() {
            assert!((s[i * 8] - *q).length() < 1e-9, "control {i}");
        }
    }

    #[test]
    fn catmull_rom_survives_duplicate_points() {
        let c = [p(0., 0., 0.), p(0., 0., 0.), p(1., 0., 0.)];
        let s = catmull_rom(&c, 4).unwrap();
        assert!(s.iter().all(|q| q.x.is_finite() && q.y.is_finite()));
    }

    #[test]
    fn bspline_is_clamped_and_stays_in_hull() {
        let c = [p(0., 0., 0.), p(1., 3., 0.), p(2., -3., 0.), p(3., 0., 0.)];
        let s = bspline(&c, 3, 20).unwrap();
        assert!((s[0] - c[0]).length() < 1e-12);
        assert!((s[19] - c[3]).length() < 1e-12);
        assert!(s.iter().all(|q| q.y.abs() <= 3.0));
        assert!(bspline(&c, 4, 10).is_err());
    }

    #[test]
    fn resample_is_even() {
        let s = resample(&[p(0., 0., 0.), p(1., 0., 0.), p(1., 3., 0.)], 5).unwrap();
        assert!((length(&s) - 4.0).abs() < 1e-12);
        let d: Vec<f64> = s.windows(2).map(|w| (w[1] - w[0]).length()).collect();
        assert!(d.iter().all(|x| (x - 1.0).abs() < 1e-12));
    }

    #[test]
    fn reference_frame_aligns_normal_with_world_axis() {
        let down = [p(0., 1., 0.), p(0., 0.5, 0.), p(0., 0., 0.)];
        let f = frames_with_reference(&down, Some((Vec3::X, Vec3::Y))).unwrap();
        assert!(f.iter().all(|f| (f.normal - Vec3::X).length() < 1e-9));
        // path along the reference axis uses the fallback
        let side = [p(0., 0., 0.), p(1., 0., 0.)];
        let f = frames_with_reference(&side, Some((Vec3::X, Vec3::Y))).unwrap();
        assert!((f[0].normal - Vec3::Y).length() < 1e-9);
    }

    #[test]
    fn frames_are_orthonormal() {
        let path = catmull_rom(&[p(0., 0., 0.), p(1., 1., 0.), p(1., 2., 1.), p(0., 3., 1.)], 6).unwrap();
        for f in frames(&path).unwrap() {
            assert!(f.tangent.dot(f.normal).abs() < 1e-9);
            assert!(f.tangent.dot(f.binormal).abs() < 1e-9);
            assert!((f.normal.length() - 1.0).abs() < 1e-9);
        }
    }
}
