//! Closed 2D cross-section profiles.

use std::f64::consts::PI;

/// A closed ring of 2D points (no repeated end point), counter-clockwise in (u, v).
/// Caps of a sweep are fan-triangulated from the section origin, so profiles should be
/// star-shaped around (0, 0).
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub pts: Vec<[f64; 2]>,
}

fn area(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    (0..n).map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1]).sum::<f64>() * 0.5
}

impl Profile {
    /// Validates and orients the ring counter-clockwise.
    pub fn new(mut pts: Vec<[f64; 2]>) -> Result<Profile, String> {
        if pts.len() < 3 {
            return Err("profile: needs at least 3 points".into());
        }
        if pts.iter().any(|p| !p[0].is_finite() || !p[1].is_finite()) {
            return Err("profile: points must be finite".into());
        }
        let a = area(&pts);
        if a.abs() < 1e-12 {
            return Err("profile: points enclose no area".into());
        }
        if a < 0.0 {
            pts.reverse();
        }
        Ok(Profile { pts })
    }

    pub fn ellipse(rx: f64, ry: f64, n: usize) -> Result<Profile, String> {
        Profile::superellipse(rx, ry, 2.0, n)
    }

    /// |x/rx|^e + |y/ry|^e = 1. `e` = 2 is an ellipse, large `e` approaches a rectangle,
    /// `e` < 2 pinches toward a diamond.
    pub fn superellipse(rx: f64, ry: f64, e: f64, n: usize) -> Result<Profile, String> {
        if n < 3 {
            return Err("profile: needs at least 3 samples".into());
        }
        if rx <= 0.0 || ry <= 0.0 || e <= 0.0 {
            return Err("profile: radii and exponent must be > 0".into());
        }
        let pts = (0..n)
            .map(|i| {
                let a = 2.0 * PI * i as f64 / n as f64;
                let (c, s) = (a.cos(), a.sin());
                [rx * c.signum() * c.abs().powf(2.0 / e), ry * s.signum() * s.abs().powf(2.0 / e)]
            })
            .collect();
        Profile::new(pts)
    }

    pub fn rect(w: f64, h: f64) -> Result<Profile, String> {
        if w <= 0.0 || h <= 0.0 {
            return Err("profile: width and height must be > 0".into());
        }
        let (x, y) = (w * 0.5, h * 0.5);
        Profile::new(vec![[x, -y], [x, y], [-x, y], [-x, -y]])
    }

    pub fn len(&self) -> usize {
        self.pts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pts.is_empty()
    }

    pub fn perimeter(&self) -> f64 {
        let n = self.pts.len();
        (0..n)
            .map(|i| {
                let (a, b) = (self.pts[i], self.pts[(i + 1) % n]);
                ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
            })
            .sum()
    }

    /// `n` points evenly spaced by arc length, starting at the first point.
    pub fn resample(&self, n: usize) -> Result<Profile, String> {
        if n < 3 {
            return Err("profile: needs at least 3 samples".into());
        }
        let m = self.pts.len();
        let total = self.perimeter();
        let mut acc = vec![0.0];
        for i in 0..m {
            let (a, b) = (self.pts[i], self.pts[(i + 1) % m]);
            acc.push(acc[i] + ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt());
        }
        let mut seg = 0;
        let pts = (0..n)
            .map(|k| {
                let s = total * k as f64 / n as f64;
                while seg + 1 < m && acc[seg + 1] <= s {
                    seg += 1;
                }
                let span = (acc[seg + 1] - acc[seg]).max(1e-12);
                let t = ((s - acc[seg]) / span).clamp(0.0, 1.0);
                let (a, b) = (self.pts[seg], self.pts[(seg + 1) % m]);
                [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
            })
            .collect();
        Ok(Profile { pts })
    }

    /// Point-by-point blend with another profile (both resampled to the larger count).
    pub fn lerp(&self, other: &Profile, t: f64) -> Result<Profile, String> {
        let n = self.len().max(other.len());
        let (a, b) = (self.resample(n)?, other.resample(n)?);
        Ok(Profile {
            pts: a
                .pts
                .iter()
                .zip(&b.pts)
                .map(|(p, q)| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t])
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_is_normalised() {
        let cw = Profile::new(vec![[1., 0.], [0., -1.], [-1., 0.], [0., 1.]]).unwrap();
        assert!(area(&cw.pts) > 0.0);
        assert!(Profile::new(vec![[0., 0.], [1., 1.], [2., 2.]]).is_err());
    }

    #[test]
    fn superellipse_exponent_shapes_the_ring() {
        let round = Profile::ellipse(1.0, 1.0, 64).unwrap();
        let boxy = Profile::superellipse(1.0, 1.0, 8.0, 64).unwrap();
        assert!(area(&boxy.pts) > area(&round.pts));
        assert!((area(&round.pts) - PI).abs() < 0.05);
    }

    #[test]
    fn resample_keeps_area_and_lerp_blends() {
        let r = Profile::rect(2.0, 2.0).unwrap().resample(16).unwrap();
        assert!((area(&r.pts) - 4.0).abs() < 1e-9);
        let c = Profile::ellipse(1.0, 1.0, 16).unwrap();
        let mid = r.lerp(&c, 0.5).unwrap();
        assert_eq!(mid.len(), 16);
        assert!(area(&mid.pts) > area(&c.pts) * 0.9 && area(&mid.pts) < 4.0);
    }
}
