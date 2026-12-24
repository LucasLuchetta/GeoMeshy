//! GeoMeshy core math: vectors, transforms, bounding boxes and a deterministic RNG.
//!
//! Conventions (shared with the Python engine): Y is up, models face +Z, units are meters.
//! The crate has no dependencies so results are reproducible on every platform.

pub mod camera;

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

/// A 3D vector in double precision.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);
    pub const X: Vec3 = Vec3::new(1.0, 0.0, 0.0);
    pub const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    pub const Z: Vec3 = Vec3::new(0.0, 0.0, 1.0);

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Vec3 { x, y, z }
    }
    /// The same value on every axis.
    pub const fn splat(v: f64) -> Self {
        Vec3::new(v, v, v)
    }
    /// Component `k` is `f(k)`.
    pub fn from_fn(f: impl Fn(usize) -> f64) -> Self {
        Vec3::new(f(0), f(1), f(2))
    }
    pub fn dot(self, o: Vec3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }
    /// Unit vector; returns zero for (near) zero-length input instead of NaN.
    pub fn normalize(self) -> Vec3 {
        let l = self.length();
        if l < 1e-12 {
            Vec3::ZERO
        } else {
            self / l
        }
    }
    pub fn min(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }
    pub fn max(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }
    pub fn mul_elem(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x * o.x, self.y * o.y, self.z * o.z)
    }
    pub fn to_array(self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl AddAssign for Vec3 {
    fn add_assign(&mut self, o: Vec3) {
        *self = *self + o;
    }
}
impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f64) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
}
impl Div<f64> for Vec3 {
    type Output = Vec3;
    fn div(self, s: f64) -> Vec3 {
        Vec3::new(self.x / s, self.y / s, self.z / s)
    }
}
impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

/// Coordinate axis, used for rotations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

/// Row-major 3x3 matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3(pub [[f64; 3]; 3]);

impl Mat3 {
    pub const IDENTITY: Mat3 = Mat3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

    /// Right-handed rotation around an axis, in degrees (same as the Python `_rot`).
    pub fn rotation(axis: Axis, deg: f64) -> Mat3 {
        let (s, c) = deg.to_radians().sin_cos();
        match axis {
            Axis::X => Mat3([[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]]),
            Axis::Y => Mat3([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]]),
            Axis::Z => Mat3([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]]),
        }
    }
    pub fn scale(s: Vec3) -> Mat3 {
        Mat3([[s.x, 0.0, 0.0], [0.0, s.y, 0.0], [0.0, 0.0, s.z]])
    }
    pub fn mul_vec(&self, v: Vec3) -> Vec3 {
        let m = &self.0;
        Vec3::new(
            m[0][0] * v.x + m[0][1] * v.y + m[0][2] * v.z,
            m[1][0] * v.x + m[1][1] * v.y + m[1][2] * v.z,
            m[2][0] * v.x + m[2][1] * v.y + m[2][2] * v.z,
        )
    }
    pub fn mul_mat(&self, o: &Mat3) -> Mat3 {
        let mut r = [[0.0; 3]; 3];
        for (i, row) in r.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = (0..3).map(|k| self.0[i][k] * o.0[k][j]).sum();
            }
        }
        Mat3(r)
    }
    pub fn determinant(&self) -> f64 {
        let m = &self.0;
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    }
}

/// Affine transform: `p' = linear * p + translation`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub linear: Mat3,
    pub translation: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Transform::IDENTITY
    }
}

impl Transform {
    pub const IDENTITY: Transform = Transform {
        linear: Mat3::IDENTITY,
        translation: Vec3::ZERO,
    };

    pub fn translate(t: Vec3) -> Transform {
        Transform {
            linear: Mat3::IDENTITY,
            translation: t,
        }
    }
    pub fn rotate(axis: Axis, deg: f64) -> Transform {
        Transform {
            linear: Mat3::rotation(axis, deg),
            translation: Vec3::ZERO,
        }
    }
    pub fn scale(s: Vec3) -> Transform {
        Transform {
            linear: Mat3::scale(s),
            translation: Vec3::ZERO,
        }
    }
    /// Rotation around a pivot point.
    pub fn rotate_about(axis: Axis, deg: f64, pivot: Vec3) -> Transform {
        Transform::translate(pivot)
            .then_after(Transform::rotate(axis, deg))
            .then_after(Transform::translate(-pivot))
    }
    /// `self ∘ inner`: apply `inner` first, then `self`.
    pub fn then_after(self, inner: Transform) -> Transform {
        Transform {
            linear: self.linear.mul_mat(&inner.linear),
            translation: self.linear.mul_vec(inner.translation) + self.translation,
        }
    }
    /// Apply `self` first, then `outer`.
    pub fn then(self, outer: Transform) -> Transform {
        outer.then_after(self)
    }
    pub fn apply(&self, p: Vec3) -> Vec3 {
        self.linear.mul_vec(p) + self.translation
    }
    /// True when the transform mirrors space, so triangle winding must flip.
    pub fn flips_winding(&self) -> bool {
        self.linear.determinant() < 0.0
    }
}

/// Axis-aligned bounding box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn from_points<'a, I: IntoIterator<Item = &'a Vec3>>(pts: I) -> Option<Aabb> {
        let mut it = pts.into_iter();
        let first = *it.next()?;
        Some(it.fold(
            Aabb {
                min: first,
                max: first,
            },
            |b, &p| Aabb {
                min: b.min.min(p),
                max: b.max.max(p),
            },
        ))
    }
    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }
}

/// PCG64 initialized from a NumPy-compatible SeedSequence.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u128,
    increment: u128,
    buffered: Option<u32>,
}

fn seed_words(seed: u64) -> [u64; 4] {
    let mut entropy = [seed as u32, (seed >> 32) as u32, 0, 0];
    let mut constant = 0x43b0d7e5_u32;
    let mut hash = |value: u32| {
        let value = value ^ constant;
        constant = constant.wrapping_mul(0x931e8875);
        let value = value.wrapping_mul(constant);
        value ^ (value >> 16)
    };
    for word in &mut entropy {
        *word = hash(*word);
    }
    for src in 0..4 {
        for dst in 0..4 {
            if src != dst {
                let mixed = 0xca01f9dd_u32
                    .wrapping_mul(entropy[dst])
                    .wrapping_sub(0x4973f715_u32.wrapping_mul(hash(entropy[src])));
                entropy[dst] = mixed ^ (mixed >> 16);
            }
        }
    }
    let mut words = [0_u64; 4];
    let mut constant = 0x8b51f9dd_u32;
    for i in 0..8 {
        let value = entropy[i % 4] ^ constant;
        constant = constant.wrapping_mul(0x58f38ded);
        let value = value.wrapping_mul(constant);
        words[i / 2] |= ((value ^ (value >> 16)) as u64) << (32 * (i % 2));
    }
    words
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        let [hi, lo, stream_hi, stream_lo] = seed_words(seed);
        let initial = ((hi as u128) << 64) | lo as u128;
        let stream = ((stream_hi as u128) << 64) | stream_lo as u128;
        let increment = (stream << 1) | 1;
        let mut rng = Rng {
            state: increment.wrapping_add(initial),
            increment,
            buffered: None,
        };
        rng.advance();
        rng
    }
    fn advance(&mut self) {
        self.state = self
            .state
            .wrapping_mul(0x2360ed051fc65da44385df649fccf645)
            .wrapping_add(self.increment);
    }
    pub fn next_u64(&mut self) -> u64 {
        self.advance();
        let hi = (self.state >> 64) as u64;
        (hi ^ self.state as u64).rotate_right((hi >> 58) as u32)
    }
    fn next_u32(&mut self) -> u32 {
        if let Some(word) = self.buffered.take() {
            return word;
        }
        let pair = self.next_u64();
        self.buffered = Some((pair >> 32) as u32);
        pair as u32
    }
    /// Uniform integer below an exclusive upper bound, matching Generator.integers.
    pub fn below(&mut self, limit: u64) -> u64 {
        assert!(limit > 0);
        if limit == 1 {
            return 0;
        }
        if limit == 1_u64 << 32 {
            return self.next_u32() as u64;
        }
        if limit <= u32::MAX as u64 {
            let bound = limit as u32;
            let threshold = bound.wrapping_neg() % bound;
            loop {
                let product = self.next_u32() as u64 * limit;
                if product as u32 >= threshold {
                    return product >> 32;
                }
            }
        }
        let threshold = limit.wrapping_neg() % limit;
        loop {
            let product = self.next_u64() as u128 * limit as u128;
            if product as u64 >= threshold {
                return (product >> 64) as u64;
            }
        }
    }
    /// Uniform in [0, 1).
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
    /// Uniform in [lo, hi).
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_f64()
    }
}

impl Rng {
    /// Pick one element (panics on an empty slice).
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }
}

/// Linear RGB-ish color in 0..1 (the palette is authored in sRGB, like the Python engine).
pub type Rgb = [f64; 3];

/// `0xRRGGBB` -> rgb in 0..1.
pub fn hx(c: u32) -> Rgb {
    [
        ((c >> 16) & 255) as f64 / 255.0,
        ((c >> 8) & 255) as f64 / 255.0,
        (c & 255) as f64 / 255.0,
    ]
}

/// Linear blend of two colors, `t` clamped to 0..1.
pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

pub mod noise {
    //! Seeded value noise and fBm. Bit-compatible hash with the Python engine.

    fn hash(ix: i64, iy: i64, seed: i64) -> f64 {
        let h = (ix.wrapping_mul(374_761_393))
            .wrapping_add(iy.wrapping_mul(668_265_263))
            .wrapping_add(seed.wrapping_mul(2_147_483_647))
            & 0xFFFF_FFFF;
        let h = ((h ^ (h >> 13)).wrapping_mul(1_274_126_177)) & 0xFFFF_FFFF;
        ((h ^ (h >> 16)) & 0xFF_FFFF) as f64 / 0xFF_FFFF as f64
    }

    /// Hash of two integers in [0, 1] (the `arch._hash` helper).
    pub fn hash2(a: i64, b: i64) -> f64 {
        hash(a, b, 0)
    }

    pub fn value(x: f64, y: f64, seed: i64) -> f64 {
        let (ix, iy) = (x.floor() as i64, y.floor() as i64);
        let (fx, fy) = (x - ix as f64, y - iy as f64);
        let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let a = hash(ix, iy, seed);
        let b = hash(ix + 1, iy, seed);
        let c = hash(ix, iy + 1, seed);
        let d = hash(ix + 1, iy + 1, seed);
        a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy
    }

    /// Fractal noise in [0, 1).
    pub fn fbm(x: f64, y: f64, seed: i64, octaves: u32) -> f64 {
        fbm_ex(x, y, seed, octaves, 2.0, 0.5)
    }

    pub fn fbm_ex(
        mut x: f64,
        mut y: f64,
        seed: i64,
        octaves: u32,
        lacunarity: f64,
        gain: f64,
    ) -> f64 {
        let (mut tot, mut amp, mut norm) = (0.0, 0.5, 0.0);
        for o in 0..octaves as i64 {
            tot += amp * value(x, y, seed + o * 101);
            norm += amp;
            x = x * lacunarity + 17.3;
            y = y * lacunarity + 9.1;
            amp *= gain;
        }
        tot / norm
    }
}

/// Approximate equality helper for tests and validation.
pub fn approx(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-9
    }

    #[test]
    fn rotation_matches_python_convention() {
        // Python: _rot("y", 90) @ (0,0,1) == (1,0,0)
        let r = Mat3::rotation(Axis::Y, 90.0);
        assert!(close(r.mul_vec(Vec3::Z), Vec3::X));
        let r = Mat3::rotation(Axis::X, 90.0);
        assert!(close(r.mul_vec(Vec3::Y), Vec3::Z));
        let r = Mat3::rotation(Axis::Z, 90.0);
        assert!(close(r.mul_vec(Vec3::X), Vec3::Y));
    }

    #[test]
    fn transform_composition_order() {
        let t = Transform::scale(Vec3::new(2.0, 2.0, 2.0)).then(Transform::translate(Vec3::X));
        assert!(close(t.apply(Vec3::Y), Vec3::new(1.0, 2.0, 0.0)));
        let p = Transform::rotate_about(Axis::Z, 180.0, Vec3::X);
        assert!(close(p.apply(Vec3::ZERO), Vec3::new(2.0, 0.0, 0.0)));
    }

    #[test]
    fn mirror_flips_winding() {
        assert!(Transform::scale(Vec3::new(-1.0, 1.0, 1.0)).flips_winding());
        assert!(!Transform::rotate(Axis::Y, 33.0).flips_winding());
    }

    #[test]
    fn aabb() {
        let pts = [Vec3::new(1.0, -2.0, 0.0), Vec3::new(-1.0, 3.0, 0.5)];
        let b = Aabb::from_points(&pts).unwrap();
        assert_eq!(b.size(), Vec3::new(2.0, 5.0, 0.5));
        assert!(Aabb::from_points(&[]).is_none());
    }

    #[test]
    fn noise_matches_python_reference() {
        // python: meshcraft.noise.value(1.3, 2.7, 5), fbm(0.4, 0.9, 3)
        assert!(approx(noise::value(1.3, 2.7, 5), 0.7892573166547606, 1e-12));
        assert!(approx(
            noise::fbm(0.4, 0.9, 3, 5),
            0.6547940164676604,
            1e-12
        ));
        assert_eq!(hx(0xff8000), [1.0, 128.0 / 255.0, 0.0]);
    }

    #[test]
    fn rng_matches_numpy_pcg64() {
        let mut r = Rng::new(42);
        assert_eq!(
            [r.next_u64(), r.next_u64(), r.next_u64()],
            [
                14276969152011380360,
                8095878257575067585,
                15838336090824644132
            ]
        );
        let mut r = Rng::new(42);
        assert_eq!(
            std::array::from_fn(|_| r.below(3)),
            [0, 2, 1, 1, 1, 2, 0, 2]
        );
    }

    #[test]
    fn rng_is_deterministic_and_in_range() {
        let a: Vec<u64> = {
            let mut r = Rng::new(42);
            (0..8).map(|_| r.next_u64()).collect()
        };
        let b: Vec<u64> = {
            let mut r = Rng::new(42);
            (0..8).map(|_| r.next_u64()).collect()
        };
        assert_eq!(a, b);
        let mut r = Rng::new(7);
        for _ in 0..1000 {
            let x = r.range(-1.0, 1.0);
            assert!((-1.0..1.0).contains(&x));
        }
    }
}
