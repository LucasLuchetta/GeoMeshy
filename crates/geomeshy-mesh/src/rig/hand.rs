//! Hands from what they do: where the fingers and the palm look, how far the fingers curl or
//! how thick the bar is that they close around.
use crate::Vec3;
use geomeshy_core::Mat3;

pub const FINGERS: [&str; 5] = ["thumb", "index", "middle", "ring", "pinky"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    /// From the wrist to the middle knuckle.
    pub fingers: Vec3,
    /// Out of the palm.
    pub palm: Vec3,
    /// 0 is a flat hand, 0.25 a relaxed one, 1 a fist.
    pub curl: f64,
    /// 0 keeps the fingers together, 1 is natural.
    pub spread: f64,
    /// Radius of a bar across the palm; the fingers close on it.
    pub hold: Option<f64>,
}

impl Default for Hand {
    fn default() -> Self {
        Hand { fingers: Vec3::ZERO, palm: Vec3::ZERO, curl: 0.25, spread: 1.0, hold: None }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Posed {
    /// Rotation of the hand from where `joints` were taken.
    pub turn: Mat3,
    /// Direction of every phalanx, in the order of [`FINGERS`].
    pub bones: [[Vec3; 3]; 5],
    /// Middle of the held bar, or the skin in the middle of the palm.
    pub at: Vec3,
    /// Along the bar, toward the thumb.
    pub up: Vec3,
    pub palm: Vec3,
}

/// Degrees `turn` spins around `axis`; the rest of it is a swing.
pub fn spin_around(axis: Vec3, turn: &Mat3) -> f64 {
    let (a, m) = (axis.normalize(), turn.0);
    let curl = Vec3::new(m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]);
    a.dot(curl).atan2(m[0][0] + m[1][1] + m[2][2] - a.dot(turn.mul_vec(a))).to_degrees()
}

/// End of a bone of length `l` that starts at `p` and lies on a circle around the origin.
/// `way` 1 turns from x to y.
fn wrap(p: [f64; 2], l: f64, radius: f64, way: f64) -> [f64; 2] {
    // Both ends a little out, so the middle of the bone just touches.
    let (r, d) = (radius.hypot(l * 0.5), p[0].hypot(p[1]).max(1e-9));
    let (x, y) = (p[0] / d, p[1] / d);
    // Angle at the origin between both ends; a bone out of reach heads for the tangent.
    let c = ((d * d + r * r - l * l) / (2.0 * d * r)).clamp(-1.0, 1.0);
    let s = way * (1.0 - c * c).sqrt();
    let to = [r * (x * c - y * s) - p[0], r * (x * s + y * c) - p[1]];
    let n = to[0].hypot(to[1]).max(1e-9);
    [to[0] / n, to[1] / n]
}

impl Hand {
    /// `joints` holds the start of the three bones of each finger and its tip.
    pub fn solve(&self, left: bool, wrist: Vec3, joints: &[[Vec3; 4]; 5]) -> Result<Posed, String> {
        let ok = |x: f64, lo: f64, hi: f64| (lo..=hi).contains(&x);
        if !(ok(self.curl, 0.0, 1.0) && ok(self.spread, 0.0, 3.0) && self.hold.is_none_or(|r| ok(r, 0.0, 0.2))) {
            return Err("hand: curl goes from 0 to 1, spread from 0 to 3 and hold is a radius up to 0.2 m".into());
        }
        let flip = if left { -1.0 } else { 1.0 };
        // Fingers, palm and across (toward the index finger), before and after.
        let reach = joints[2][0] - wrist;
        let size = reach.length();
        let a0 = reach.normalize();
        let x0 = joints[1][0] - joints[4][0];
        let x0 = (x0 - a0 * x0.dot(a0)).normalize();
        let p0 = x0.cross(a0) * flip;
        let a1 = self.fingers.normalize();
        let p1 = self.palm - a1 * self.palm.dot(a1);
        if !(a1.length() > 0.5 && p1.length() > 1e-3 * self.palm.length().max(1e-9)) {
            return Err("hand: fingers and palm must be two different directions".into());
        }
        let p1 = p1.normalize();
        let x1 = a1.cross(p1) * flip;
        let part = |i: usize, j: usize| {
            let (n, o) = ([a1, p1, x1].map(|v| v.to_array()[i]), [a0, p0, x0].map(|v| v.to_array()[j]));
            n[0] * o[0] + n[1] * o[1] + n[2] * o[2]
        };
        let turn = Mat3(std::array::from_fn(|i| std::array::from_fn(|j| part(i, j))));
        let radius = self.hold.unwrap_or(0.0);
        // Bones run this deep under the palm.
        let bar = [size * -0.14, size * 0.14 + radius];
        let at = wrist + a1 * (size + bar[0]) + p1 * bar[1];
        let flat = |p: Vec3| {
            let d = wrist + turn.mul_vec(p - wrist) - at;
            [d.dot(a1), d.dot(p1)]
        };
        let mut bones = [[Vec3::ZERO; 3]; 5];
        for (f, j) in joints.iter().enumerate() {
            let lengths = [0, 1, 2].map(|k| (j[k + 1] - j[k]).length());
            // The thumb starts across the palm; numbers are parts of fingers, palm and across.
            let thumb = [[0.62, 0.34, 0.70], [0.80, 0.24, 0.52], [0.92, 0.14, 0.36]];
            let bent = [[0.52, 0.66, 0.54], [0.72, 0.68, 0.10], [0.72, 0.62, -0.30]];
            let mut p = flat(j[0]);
            for k in 0..3 {
                let dir = match (self.hold, f) {
                    (Some(_), 0) if k == 0 => [0.46, 0.80, 0.36],
                    (Some(r), _) => {
                        // Flesh around the bone; the thumb closes over the fingers from the other side.
                        let (flesh, way, lean) = if f == 0 { (0.125, -1.0, [0.0, 0.22, 0.0][k]) } else { (0.095, 1.0, 0.0) };
                        let d = wrap(p, lengths[k], r + size * flesh, way);
                        let flat = (1.0f64 - lean * lean).sqrt();
                        [d[0] * flat, d[1] * flat, lean]
                    }
                    (None, 0) => std::array::from_fn(|i| thumb[k][i] + (bent[k][i] - thumb[k][i]) * self.curl),
                    (None, _) => {
                        // Outer fingers curl a little more, unless the hand is flat or a fist.
                        let more = [0.0, -0.35, -0.05, 0.25, 0.50][f] * self.curl * (1.0 - self.curl);
                        let bend = ([72.0, 172.0, 238.0][k] * (self.curl + more)).to_radians();
                        let side = ([0.0, 5.0, 0.0, -6.0, -13.0][f] * self.spread * (1.0 - self.curl)).to_radians();
                        [bend.cos() * side.cos(), bend.sin(), bend.cos() * side.sin()]
                    }
                };
                let v = (a1 * dir[0] + p1 * dir[1] + x1 * dir[2]).normalize();
                p = [p[0] + v.dot(a1) * lengths[k], p[1] + v.dot(p1) * lengths[k]];
                bones[f][k] = v;
            }
        }
        Ok(Posed { turn, bones, at, up: x1, palm: p1 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A right hand: fingers to +Z, thumb up, palm to +X.
    fn joints() -> [[Vec3; 4]; 5] {
        std::array::from_fn(|f| std::array::from_fn(|k| {
            let y = [0.02, 0.025, 0.004, -0.016, -0.035][f];
            if f == 0 { Vec3::new(0.012, y + 0.012 * k as f64, 0.02 + 0.028 * k as f64) } else { Vec3::new(0.0, y, 0.085 + [0.0, 0.040, 0.064, 0.085][k]) }
        }))
    }

    #[test]
    fn looks_where_it_is_told() {
        let (to, palm) = (Vec3::new(-0.6, 0.3, 0.5), Vec3::new(0.1, 1.0, 0.2));
        let h = Hand { fingers: to, palm, curl: 0.0, ..Default::default() };
        let p = h.solve(false, Vec3::ZERO, &joints()).unwrap();
        assert!((p.turn.determinant() - 1.0).abs() < 1e-9);
        assert!(p.palm.dot(palm) > 0.0 && p.palm.dot(to).abs() < 1e-9);
        assert!((p.turn.mul_vec(Vec3::X) - p.palm).length() < 0.08);
        assert!(p.bones[2].iter().all(|d| d.dot(to.normalize()) > 0.999));
        assert!(Hand { palm: to, ..h }.solve(false, Vec3::ZERO, &joints()).is_err());
    }

    #[test]
    fn fingers_close_on_a_bar_without_entering_it() {
        for r in [0.010, 0.016, 0.030] {
            let h = Hand { fingers: Vec3::Z, palm: Vec3::X, hold: Some(r), ..Default::default() };
            let j = joints();
            let p = h.solve(false, Vec3::ZERO, &j).unwrap();
            for f in 1..5 {
                let mut q = j[f][0];
                for k in 0..3 {
                    let end = q + p.bones[f][k] * (j[f][k + 1] - j[f][k]).length();
                    let mid = (q + end) * 0.5 - p.at;
                    let gap = (mid - p.up * mid.dot(p.up)).length() - r;
                    // The first bone starts inside the palm, which the bar touches.
                    assert!(gap > if k == 0 { 0.004 } else { 0.006 } && gap < 0.020, "r {r} finger {f} bone {k}: {gap}");
                    q = end;
                }
                // The tip came back around the bar.
                assert!((q - p.at).dot(Vec3::X) > 0.0 && p.bones[f][2].z < 0.0 || r > 0.02);
            }
        }
    }

    #[test]
    fn spin_is_the_part_around_the_axis() {
        use geomeshy_core::Axis;
        let m = Mat3::rotation(Axis::X, 20.0).mul_mat(&Mat3::rotation(Axis::Y, 70.0));
        assert!((spin_around(Vec3::Y, &m) - 70.0).abs() < 0.5);
    }
}
