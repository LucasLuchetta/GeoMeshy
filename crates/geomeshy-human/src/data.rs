//! Reader of `data/human_base.bin`, written by `tools/build_human_base.py`.
use std::collections::BTreeMap;
use std::sync::OnceLock;

use geomeshy_core::Vec3;

const STEP: f64 = 2e-5;

pub(crate) struct Bone {
    pub name: String,
    pub parent: Option<usize>,
}

pub(crate) struct Base {
    /// Vertices, then origin and tip of every bone.
    pub points: Vec<Vec3>,
    pub vertices: usize,
    pub faces: Vec<[u32; 3]>,
    /// Name, first face, end face.
    pub parts: Vec<(String, usize, usize)>,
    pub bones: Vec<Bone>,
    pub weights: Vec<[(usize, f64); 4]>,
    /// "waist+" and "waist-": point and delta in meters.
    pub shapes: BTreeMap<String, Vec<(usize, Vec3)>>,
}

struct Reader(&'static [u8]);

impl Reader {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (a, b) = self.0.split_at(N);
        self.0 = b;
        a.try_into().unwrap()
    }
    fn u16(&mut self) -> usize {
        u16::from_le_bytes(self.take()) as usize
    }
    fn i16(&mut self) -> i16 {
        i16::from_le_bytes(self.take())
    }
    fn u32(&mut self) -> usize {
        u32::from_le_bytes(self.take()) as usize
    }
    fn f32(&mut self) -> f64 {
        f32::from_le_bytes(self.take()) as f64
    }
    fn text(&mut self) -> String {
        let n = self.take::<1>()[0] as usize;
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        String::from_utf8(a.to_vec()).unwrap()
    }
}

/// The embedded file is part of the build, so a malformed one is a bug: it panics.
pub(crate) fn base() -> &'static Base {
    static BASE: OnceLock<Base> = OnceLock::new();
    BASE.get_or_init(|| {
        let mut r = Reader(include_bytes!("../data/human_base.bin"));
        assert_eq!(&r.take::<8>(), b"GMHUMAN1");
        let (vertices, faces, parts, bones, shapes) = (r.u32(), r.u32(), r.u32(), r.u32(), r.u32());
        Base {
            points: (0..vertices + 2 * bones).map(|_| Vec3::new(r.f32(), r.f32(), r.f32())).collect(),
            vertices,
            faces: (0..faces).map(|_| [r.u16() as u32, r.u16() as u32, r.u16() as u32]).collect(),
            parts: (0..parts).map(|_| (r.text(), r.u32(), r.u32())).collect(),
            bones: (0..bones)
                .map(|_| Bone { name: r.text(), parent: usize::try_from(r.i16()).ok() })
                .collect(),
            weights: (0..vertices)
                .map(|_| {
                    let j = r.take::<4>();
                    let w = [r.u16(), r.u16(), r.u16(), r.u16()].map(|x| x as f64);
                    let sum: f64 = w.iter().sum();
                    [0, 1, 2, 3].map(|k| (j[k] as usize, w[k] / sum))
                })
                .collect(),
            shapes: (0..shapes)
                .map(|_| {
                    let name = r.text();
                    let n = r.u32();
                    let rows = (0..n)
                        .map(|_| {
                            let i = r.u16();
                            (i, Vec3::new(r.i16() as f64, r.i16() as f64, r.i16() as f64) * STEP)
                        })
                        .collect();
                    (name, rows)
                })
                .collect(),
        }
    })
}
