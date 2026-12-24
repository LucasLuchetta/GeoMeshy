//! Planar polygon helpers: triangulation by ear clipping and mitered insets.
use geomeshy_core::Vec3;

/// Area-weighted (Newell) normal; robust for slightly non-planar polygons.
pub fn newell(p: &[Vec3]) -> Vec3 {
    let mut n = Vec3::ZERO;
    for i in 0..p.len() {
        n += p[i].cross(p[(i + 1) % p.len()]);
    }
    n
}

/// Triangles (indices into `p`) with the winding of the polygon.
pub fn triangulate(p: &[Vec3]) -> Vec<[usize; 3]> {
    match p.len() {
        0..=2 => return Vec::new(),
        3 => return vec![[0, 1, 2]],
        _ => {}
    }
    let n = newell(p);
    let area = |a: usize, b: usize, c: usize| (p[b] - p[a]).cross(p[c] - p[a]).dot(n);
    if p.len() == 4 {
        // Prefer the diagonal whose worse triangle is better; never cut outside.
        let one = area(0, 1, 2).min(area(0, 2, 3));
        let two = area(1, 2, 3).min(area(1, 3, 0));
        let (d1, d2) = ((p[2] - p[0]).length(), (p[3] - p[1]).length());
        let first = if one > 0.0 && two > 0.0 { d1 <= d2 } else { one >= two };
        return if first {
            vec![[0, 1, 2], [0, 2, 3]]
        } else {
            vec![[1, 2, 3], [1, 3, 0]]
        };
    }
    let mut idx: Vec<usize> = (0..p.len()).collect();
    let mut out = Vec::with_capacity(p.len() - 2);
    while idx.len() > 3 {
        let m = idx.len();
        let mut best: Option<(f64, usize)> = None;
        for i in 0..m {
            let (a, b, c) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let ar = area(a, b, c);
            if ar <= 0.0 {
                continue;
            }
            let inside = idx.iter().any(|&q| {
                q != a
                    && q != b
                    && q != c
                    && area(a, b, q) >= 0.0
                    && area(b, c, q) >= 0.0
                    && area(c, a, q) >= 0.0
            });
            if inside {
                continue;
            }
            // Roundest ear first avoids long slivers.
            let per = (p[b] - p[a]).length() + (p[c] - p[b]).length() + (p[a] - p[c]).length();
            let q = ar / (per * per).max(1e-30);
            if best.is_none_or(|(s, _)| q > s) {
                best = Some((q, i));
            }
        }
        // Collinear or self-touching leftovers: drop any corner so the loop ends.
        let i = best.map_or(0, |b| b.1);
        out.push([idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]]);
        idx.remove(i);
    }
    out.push([idx[0], idx[1], idx[2]]);
    out
}

/// Signed area of a 2D polygon, positive when counter-clockwise.
pub fn area2(p: &[[f64; 2]]) -> f64 {
    (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        / 2.0
}

/// Move every edge of a counter-clockwise polygon inward by `d` (mitered corners).
pub fn inset(p: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let n = p.len();
    let dir = |a: [f64; 2], b: [f64; 2]| {
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let l = x.hypot(y).max(1e-12);
        [x / l, y / l]
    };
    (0..n)
        .map(|i| {
            let (a, b) = (dir(p[(i + n - 1) % n], p[i]), dir(p[i], p[(i + 1) % n]));
            let (na, nb) = ([-a[1], a[0]], [-b[1], b[0]]);
            let k = (1.0 + na[0] * nb[0] + na[1] * nb[1]).max(0.25);
            [
                p[i][0] + (na[0] + nb[0]) / k * d,
                p[i][1] + (na[1] + nb[1]) / k * d,
            ]
        })
        .collect()
}
