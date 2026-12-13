//! Streaming CPU self-contact check for non-adjacent triangles.
//! Input: LE u32 vertex/face counts, u32 triangle indices, then f32 XYZ frames.
//! Output: one line per frame (pair count and first intersecting face IDs).
use std::io::{self, Read, Write};
type P = [f64; 3];
fn sub(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn edges(t: [P; 3]) -> [P; 3] {
    [sub(t[1], t[0]), sub(t[2], t[1]), sub(t[0], t[2])]
}
fn intersect(a: [P; 3], b: [P; 3]) -> bool {
    let ea = edges(a);
    let eb = edges(b);
    let na = cross(ea[0], ea[1]);
    let nb = cross(eb[0], eb[1]);
    let separates = |axis: P| {
        let p = a.map(|v| dot(v, axis));
        let q = b.map(|v| dot(v, axis));
        let min = |t: [f64; 3]| t[0].min(t[1]).min(t[2]);
        let max = |t: [f64; 3]| t[0].max(t[1]).max(t[2]);
        max(p) < min(q) || max(q) < min(p)
    };
    if separates(na) || separates(nb) {
        return false;
    }
    for e in ea {
        // Include the in-plane separating axes for coplanar triangles.
        if separates(cross(e, na)) {
            return false;
        }
        for d in eb {
            if separates(cross(e, d)) {
                return false;
            }
        }
    }
    !eb.iter().any(|&d| separates(cross(d, nb)))
}
fn contacts(v: &[P], faces: &[[usize; 3]]) -> (usize, usize, usize) {
    let mut bounds: Vec<(usize, P, P)> = faces
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let [a, b, c] = f.map(|j| v[j]);
            (
                i,
                std::array::from_fn(|k| a[k].min(b[k]).min(c[k])),
                std::array::from_fn(|k| a[k].max(b[k]).max(c[k])),
            )
        })
        .collect();
    bounds.sort_unstable_by(|a, b| a.1[1].total_cmp(&b.1[1]));
    let mut result = (0, 0, 0);
    for (k, &(i, lo, hi)) in bounds.iter().enumerate() {
        for &(j, l, h) in &bounds[k + 1..] {
            if l[1] > hi[1] {
                break;
            }
            if l[0] > hi[0] || lo[0] > h[0] || l[2] > hi[2] || lo[2] > h[2] {
                continue;
            }
            if faces[i].iter().any(|x| faces[j].contains(x)) {
                continue;
            }
            if intersect(faces[i].map(|p| v[p]), faces[j].map(|p| v[p])) {
                if result.0 == 0 {
                    result.1 = i;
                    result.2 = j;
                }
                result.0 += 1;
            }
        }
    }
    result
}
fn main() -> io::Result<()> {
    let mut r = io::stdin().lock();
    let mut word = [0; 4];
    r.read_exact(&mut word)?;
    let n = u32::from_le_bytes(word) as usize;
    r.read_exact(&mut word)?;
    let m = u32::from_le_bytes(word) as usize;
    let invalid = || io::Error::from(io::ErrorKind::InvalidData);
    if n == 0 || m == 0 || n > 1_000_000 || m > 1_000_000 {
        return Err(invalid());
    }
    let mut faces = vec![[0; 3]; m];
    for f in &mut faces {
        for j in f {
            r.read_exact(&mut word)?;
            *j = u32::from_le_bytes(word) as usize;
            if *j >= n {
                return Err(invalid());
            }
        }
    }
    let mut frame = vec![0; n * 12];
    let mut v = vec![[0.; 3]; n];
    while r.read(&mut frame[..1])? != 0 {
        r.read_exact(&mut frame[1..])?;
        for (a, b) in frame.chunks_exact(4).zip(v.iter_mut().flatten()) {
            *b = f32::from_le_bytes(a.try_into().unwrap()) as f64;
            if !b.is_finite() {
                return Err(invalid());
            }
        }
        let (count, i, j) = contacts(&v, &faces);
        writeln!(io::stdout(), "{count} {i} {j}")?;
        io::stdout().flush()?;
    }
    Ok(())
}
#[test]
fn crossing_and_coplanar() {
    let a = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
    assert!(intersect(
        a,
        [[0.2, 0.2, -1.], [0.2, 0.2, 1.], [0.3, 0.3, 1.]]
    ));
    assert!(intersect(a, a));
    assert!(!intersect(
        a,
        [[0.6, 0.6, 0.], [1., 0.6, 0.], [0.6, 1., 0.]]
    ));
    assert!(!intersect(a, a.map(|[x, y, _]| [x, y, 1.])));
}
