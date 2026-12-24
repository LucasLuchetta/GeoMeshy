//! Recover the camera of a reference image from a few marked points.
//!
//! The optical centre is free because game screenshots are usually cropped.

const N: usize = 9;

/// Pinhole camera in the pixels of the reference image. Angles in radians.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
    pub focal: f64,
    pub center: [f64; 2],
}

impl Camera {
    fn from(p: &[f64; N]) -> Self {
        Camera {
            pos: [p[0], p[1], p[2]],
            yaw: p[3],
            pitch: p[4],
            roll: p[5],
            focal: p[6],
            center: [p[7], p[8]],
        }
    }

    /// Right, up and forward axes.
    fn axes(&self) -> [[f64; 3]; 3] {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let (sr, cr) = self.roll.sin_cos();
        let f = [sy * cp, -sp, -cy * cp];
        let a = [cy, 0.0, sy];
        let b = [
            a[1] * f[2] - a[2] * f[1],
            a[2] * f[0] - a[0] * f[2],
            a[0] * f[1] - a[1] * f[0],
        ];
        let r = [0, 1, 2].map(|i| a[i] * cr + b[i] * sr);
        let u = [0, 1, 2].map(|i| b[i] * cr - a[i] * sr);
        [r, u, f]
    }

    pub fn project(&self, p: [f64; 3]) -> [f64; 2] {
        let [r, u, f] = self.axes();
        let v = [0, 1, 2].map(|i| p[i] - self.pos[i]);
        let dot = |a: [f64; 3]| a[0] * v[0] + a[1] * v[1] + a[2] * v[2];
        let d = dot(f).max(1e-3);
        [
            self.center[0] + self.focal * dot(r) / d,
            self.center[1] - self.focal * dot(u) / d,
        ]
    }

    /// Point on the ground (y = 0) seen at a pixel, as [x, z].
    pub fn ground(&self, px: f64, py: f64) -> Result<[f64; 2], String> {
        let [r, u, f] = self.axes();
        let d = [0, 1, 2].map(|i| {
            f[i] * self.focal + r[i] * (px - self.center[0]) - u[i] * (py - self.center[1])
        });
        if d[1] >= -1e-9 {
            return Err(format!("pixel ({px}, {py}) is above the horizon"));
        }
        let t = -self.pos[1] / d[1];
        Ok([self.pos[0] + d[0] * t, self.pos[2] + d[2] * t])
    }
}

fn residuals(p: &[f64; N], pts: &[([f64; 3], [f64; 2])], size: [f64; 2]) -> Vec<f64> {
    let cam = Camera::from(p);
    let mut out: Vec<f64> = pts
        .iter()
        .flat_map(|(w, i)| {
            let q = cam.project(*w);
            [q[0] - i[0], q[1] - i[1]]
        })
        .collect();
    // weak priors: a level horizon and an optical centre near the image
    out.push(p[5] * 300.0);
    out.push((p[7] - size[0] / 2.0) * 0.05);
    out.push((p[8] - size[1] / 2.0) * 0.05);
    out
}

/// Levenberg-Marquardt fit. Each pair is (world point, pixel). Returns the camera and
/// the mean reprojection error in pixels.
pub fn fit(pts: &[([f64; 3], [f64; 2])], size: [f64; 2]) -> Result<(Camera, f64), String> {
    if pts.len() < 5 {
        return Err("camera_fit: mark at least 5 points".into());
    }
    let n = pts.len() as f64;
    let mid = [0, 1, 2].map(|i| pts.iter().map(|p| p.0[i]).sum::<f64>() / n);
    let ext = pts
        .iter()
        .map(|p| {
            (0..3)
                .map(|i| (p.0[i] - mid[i]).powi(2))
                .sum::<f64>()
                .sqrt()
        })
        .fold(1e-6, f64::max);
    let cost = |r: &[f64]| r.iter().map(|x| x * x).sum::<f64>();
    let mut best: Option<([f64; N], f64)> = None;
    for yaw in [-0.7, -0.3, 0.0, 0.3, 0.7] {
        for pitch in [0.35f64, 0.8] {
            let d = ext * 2.5;
            let mut p = [
                mid[0] - d * f64::sin(yaw) * pitch.cos(),
                mid[1] + d * pitch.sin(),
                mid[2] + d * f64::cos(yaw) * pitch.cos(),
                yaw,
                pitch,
                0.0,
                size[0],
                size[0] / 2.0,
                size[1] / 2.0,
            ];
            let mut r = residuals(&p, pts, size);
            let mut c = cost(&r);
            let mut lambda = 1e-2;
            for _ in 0..400 {
                let mut a = [[0.0; N + 1]; N];
                let jac: Vec<Vec<f64>> = (0..N)
                    .map(|k| {
                        let h = 1e-6 * p[k].abs().max(1.0);
                        let mut q = p;
                        q[k] += h;
                        residuals(&q, pts, size)
                            .iter()
                            .zip(&r)
                            .map(|(x, y)| (x - y) / h)
                            .collect()
                    })
                    .collect();
                for i in 0..N {
                    for j in 0..N {
                        a[i][j] = jac[i].iter().zip(&jac[j]).map(|(x, y)| x * y).sum();
                    }
                    a[i][i] *= 1.0 + lambda;
                    a[i][i] += 1e-12;
                    a[i][N] = -jac[i].iter().zip(&r).map(|(x, y)| x * y).sum::<f64>();
                }
                let Some(step) = solve(a) else { break };
                let mut q = p;
                for k in 0..N {
                    q[k] += step[k];
                }
                let rq = residuals(&q, pts, size);
                let cq = cost(&rq);
                if cq.is_finite() && cq < c {
                    let done = c - cq < 1e-9 * c;
                    (p, r, c) = (q, rq, cq);
                    lambda = f64::max(lambda * 0.3, 1e-12);
                    if done {
                        break;
                    }
                } else {
                    lambda *= 4.0;
                    if lambda > 1e12 {
                        break;
                    }
                }
            }
            if p[1] > 0.0 && p[6] > 0.0 && best.map_or(true, |b| c < b.1) {
                best = Some((p, c));
            }
        }
    }
    let (p, _) = best.ok_or("camera_fit: no camera above the ground fits these points")?;
    let cam = Camera::from(&p);
    let err = pts
        .iter()
        .map(|(w, i)| {
            let q = cam.project(*w);
            f64::hypot(q[0] - i[0], q[1] - i[1])
        })
        .sum::<f64>()
        / n;
    Ok((cam, err))
}

fn solve(mut a: [[f64; N + 1]; N]) -> Option<[f64; N]> {
    for i in 0..N {
        let k = (i..N).max_by(|&x, &y| a[x][i].abs().total_cmp(&a[y][i].abs()))?;
        a.swap(i, k);
        if a[i][i].abs() < 1e-300 {
            return None;
        }
        for r in 0..N {
            if r != i {
                let m = a[r][i] / a[i][i];
                for c in i..=N {
                    a[r][c] -= m * a[i][c];
                }
            }
        }
    }
    let mut x = [0.0; N];
    for i in 0..N {
        x[i] = a[i][N] / a[i][i];
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_a_known_camera() {
        let truth = Camera {
            pos: [-12.0, 35.0, 30.0],
            yaw: -0.1,
            pitch: 0.7,
            roll: 0.0,
            focal: 1100.0,
            center: [800.0, 300.0],
        };
        let pts: Vec<_> = [
            [-16.0, 0.0, -12.0],
            [16.0, 0.0, -12.0],
            [-16.0, 0.0, 12.0],
            [16.0, 0.0, 12.0],
            [0.0, 0.0, 0.0],
            [0.0, 14.0, 0.0],
            [-16.0, 3.0, 12.0],
        ]
        .iter()
        .map(|&p| (p, truth.project(p)))
        .collect();
        let (cam, err) = fit(&pts, [1600.0, 600.0]).unwrap();
        assert!(err < 0.5, "error {err}");
        let g = cam
            .ground(
                truth.project([5.0, 0.0, 4.0])[0],
                truth.project([5.0, 0.0, 4.0])[1],
            )
            .unwrap();
        assert!(
            (g[0] - 5.0).abs() < 0.1 && (g[1] - 4.0).abs() < 0.1,
            "{g:?}"
        );
    }

    #[test]
    fn rejects_pixels_above_the_horizon() {
        let cam = Camera {
            pos: [0.0, 5.0, 10.0],
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            focal: 500.0,
            center: [200.0, 100.0],
        };
        assert!(cam.ground(200.0, 50.0).is_err());
        assert!(cam.ground(200.0, 150.0).is_ok());
    }
}
