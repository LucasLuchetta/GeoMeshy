//! Atlas packing: charts drop onto a skyline that follows their real outline.
use super::chart::Chart;
use super::{UvMap, UvOptions, P2};

fn turned(p: P2, (c, s): (f64, f64)) -> P2 {
    [c * p[0] - s * p[1], s * p[0] + c * p[1]]
}

fn bounds(p: impl Iterator<Item = P2>) -> (P2, P2) {
    p.fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(lo, hi), p| {
        ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])])
    })
}

/// Rotation (cos, sin) of the tightest box around the points, and the box size.
pub(super) fn upright(uv: &[P2]) -> ((f64, f64), P2) {
    let hull = hull(uv);
    let mut angles: Vec<f64> = (0..45).map(|i| (i as f64 * 2.0).to_radians()).collect();
    if hull.len() <= 128 {
        angles.extend((0..hull.len()).map(|i| {
            let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
            -(b[1] - a[1]).atan2(b[0] - a[0])
        }));
    }
    let mut best = ((1.0, 0.0), [0.0; 2], f64::INFINITY);
    for a in angles {
        let r = (a.cos(), a.sin());
        let (lo, hi) = bounds(hull.iter().map(|p| turned(*p, r)));
        let size = [hi[0] - lo[0], hi[1] - lo[1]];
        // Prefer the first of equal boxes, whatever the last bit says.
        if size[0] * size[1] < best.2 * (1.0 - 1e-9) {
            best = (r, size, size[0] * size[1]);
        }
    }
    (best.0, best.1)
}

fn hull(p: &[P2]) -> Vec<P2> {
    let mut p = p.to_vec();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let half = |points: &mut dyn Iterator<Item = &P2>| {
        let mut h: Vec<P2> = Vec::new();
        for &q in points {
            while let [.., a, b] = h[..] {
                if (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) > 0.0 {
                    break;
                }
                h.pop();
            }
            h.push(q);
        }
        h.pop();
        h
    };
    let mut out = half(&mut p.iter());
    out.extend(half(&mut p.iter().rev()));
    out
}

/// A chart in one of four quarter turns, moved to the origin.
struct Piece {
    turn: (f64, f64),
    low: P2,
    size: P2,
    outline: Vec<[P2; 2]>,
}

fn pieces(c: &Chart) -> Vec<Piece> {
    let ((co, si), _) = upright(&c.uv);
    let mut edges: Vec<(u32, u32, bool)> = c
        .ids
        .iter()
        .flat_map(|t| (0..3).map(|k| (t[k], t[(k + 1) % 3])))
        .map(|(a, b)| (a.min(b), a.max(b), a < b))
        .collect();
    edges.sort_unstable();
    let border: Vec<(u32, u32)> =
        edges.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)).filter(|e| e.len() == 1).map(|e| (e[0].0, e[0].1)).collect();
    [(co, si), (-si, co), (-co, -si), (si, -co)]
        .map(|turn| {
            let at: Vec<P2> = c.uv.iter().map(|p| turned(*p, turn)).collect();
            let (low, hi) = bounds(at.iter().copied());
            let outline = border.iter().map(|&(a, b)| [a, b].map(|i| super::pack::shift(at[i as usize], low))).collect();
            Piece { turn, low, size: [hi[0] - low[0], hi[1] - low[1]], outline }
        })
        .into()
}

pub(super) fn shift(p: P2, by: P2) -> P2 {
    [p[0] - by[0], p[1] - by[1]]
}

/// Lowest and highest row the outline reaches in each column, in cells.
fn profile(p: &Piece, scale: f64, gap: f64) -> Vec<(i32, i32)> {
    let w = (p.size[0] * scale + 2.0 * gap).ceil().max(1.0) as usize;
    let mut out = vec![(f64::INFINITY, f64::NEG_INFINITY); w];
    for e in &p.outline {
        let [mut a, mut b] = e.map(|q| [q[0] * scale + gap, q[1] * scale + gap]);
        if a[0] > b[0] {
            (a, b) = (b, a);
        }
        let slope = if b[0] > a[0] { (b[1] - a[1]) / (b[0] - a[0]) } else { 0.0 };
        // The gap widens each segment sideways as well as up and down.
        for c in ((a[0] - gap).floor().max(0.0) as usize)..=((b[0] + gap).floor() as usize).min(w - 1) {
            let (l, r) = ((c as f64 - gap).clamp(a[0], b[0]), (c as f64 + 1.0 + gap).clamp(a[0], b[0]));
            let (mut y0, mut y1) = (a[1] + slope * (l - a[0]), a[1] + slope * (r - a[0]));
            if b[0] <= a[0] {
                (y0, y1) = (a[1], b[1]);
            }
            out[c] = (out[c].0.min(y0.min(y1) - gap), out[c].1.max(y0.max(y1) + gap));
        }
    }
    out.iter()
        .map(|&(lo, hi)| if lo > hi { (i32::MAX, 0) } else { (lo.floor().max(0.0) as i32, hi.ceil() as i32) })
        .collect()
}

/// Cells and scale of every chart, or `None` when the scale does not fit.
fn place(all: &[Vec<Piece>], order: &[usize], grid: i32, scale: f64, gap: f64) -> Option<Vec<(usize, f64, P2)>> {
    let mut sky = vec![0i32; grid as usize];
    let mut out = vec![(0, 0.0, [0.0; 2]); all.len()];
    let room = grid as f64 - 2.0 * gap - 0.01;
    for &i in order {
        let long = all[i][0].size[0].max(all[i][0].size[1]);
        // One very long chart may shrink a little instead of shrinking all the others.
        let own = scale.min(room / long.max(1e-300));
        if own < scale * 0.5 {
            return None;
        }
        let mut best: Option<(i32, i64, usize, i32, i32, Vec<(i32, i32)>)> = None;
        for (r, piece) in all[i].iter().enumerate() {
            let prof = profile(piece, own, gap);
            let w = prof.len() as i32;
            if w > grid {
                continue;
            }
            let top = prof.iter().map(|p| p.1).max().unwrap_or(0);
            for x in 0..=(grid - w) {
                let under = &sky[x as usize..(x + w) as usize];
                let limit = best.as_ref().map_or(grid, |b| b.0) - top;
                let mut y = 0;
                for (s, p) in under.iter().zip(&prof) {
                    if p.0 != i32::MAX {
                        y = y.max(s - p.0);
                        if y > limit {
                            break;
                        }
                    }
                }
                if y > limit {
                    continue;
                }
                let waste: i64 = under.iter().zip(&prof).filter(|(_, p)| p.0 != i32::MAX).map(|(s, p)| (y + p.0 - s) as i64).sum();
                if best.as_ref().map_or(true, |b| (y + top, waste) < (b.0, b.1)) {
                    best = Some((y + top, waste, r, x, y, prof.clone()));
                }
            }
        }
        let (_, _, r, x, y, prof) = best?;
        for (s, p) in sky[x as usize..].iter_mut().zip(&prof) {
            *s = (*s).max(y + p.1);
        }
        out[i] = (r, own, [x as f64 + gap, y as f64 + gap]);
    }
    Some(out)
}

pub(super) fn pack(faces: usize, charts: &[Chart], o: &UvOptions) -> Result<UvMap, String> {
    let all: Vec<Vec<Piece>> = charts.iter().map(pieces).collect();
    let long = |i: usize| all[i][0].size[0].max(all[i][0].size[1]);
    let area = |i: usize| all[i][0].size[0] * all[i][0].size[1];
    let sorted = |key: &dyn Fn(usize) -> f64| {
        let mut order: Vec<usize> = (0..all.len()).collect();
        order.sort_by(|&a, &b| key(b).total_cmp(&key(a)).then(a.cmp(&b)));
        order
    };
    let (order, by_area) = (sorted(&long), sorted(&area));
    let grid = o.size.min(if charts.len() > 3000 { 512 } else { 1024 });
    let cell = o.size as f64 / grid as f64;
    let gap = o.padding as f64 / cell / 2.0;
    let total: f64 = (0..all.len()).map(area).sum();
    let full = grid as f64 / total.max(1e-300).sqrt();
    let too_many = || {
        format!("uv: {} charts do not fit a {} texture with padding {}; raise size, lower padding or simplify the mesh",
            charts.len(), o.size, o.padding)
    };
    // Best scale by bisection, between one that fits and one that does not.
    let (mut lo, mut hi) = (full * 0.7, full * 1.6);
    let mut found = place(&all, &order, grid as i32, lo, gap);
    while found.is_none() {
        hi = lo;
        lo *= 0.6;
        if lo < full * 1e-3 {
            return Err(too_many());
        }
        found = place(&all, &order, grid as i32, lo, gap);
    }
    for _ in 0..9 {
        let mid = (lo + hi) * 0.5;
        match place(&all, &order, grid as i32, mid, gap) {
            Some(p) => (lo, found) = (mid, Some(p)),
            None => hi = mid,
        }
    }
    // Fitting is not monotonic: a slightly larger scale, or the other order, may still work.
    if charts.len() <= 1000 {
        for by in [&order, &by_area] {
            for step in [1.01, 1.02, 1.03, 1.05] {
                while let Some(p) = place(&all, by, grid as i32, lo * step, gap) {
                    (lo, found) = (lo * step, Some(p));
                }
            }
        }
    }
    let placed = found.ok_or_else(too_many)?;
    let mut map = UvMap { uv: Vec::new(), chart: vec![u32::MAX; faces], charts: charts.len(), options: *o };
    let mut spot = [0.0; 2];
    let mut uv = vec![None; faces];
    for (i, c) in charts.iter().enumerate() {
        let (r, scale, at) = placed[i];
        let p = &all[i][r];
        for (&f, ids) in c.faces.iter().zip(&c.ids) {
            let t = ids.map(|v| {
                let q = shift(turned(c.uv[v as usize], p.turn), p.low);
                [(q[0] * scale + at[0]) / grid as f64, 1.0 - (q[1] * scale + at[1]) / grid as f64]
            });
            spot = t[0];
            uv[f as usize] = Some(t);
            map.chart[f as usize] = i as u32;
        }
    }
    // Faces without area draw nothing; any point inside the atlas will do.
    map.uv = uv.into_iter().map(|t| t.unwrap_or([spot; 3])).collect();
    Ok(map)
}
