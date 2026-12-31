//! Flat work: unrolling a lattice, dividing edges and meshing an outline.
use std::collections::HashMap;

use super::{cross2, len2, mix2, sub, Edge, P2};
use crate::Vec3;

/// Lay a lattice of points flat, keeping its lengths as well as a plane allows.
pub fn flatten(p: &[Vec3], nu: usize, nv: usize) -> Vec<P2> {
    let d = |a: usize, b: usize| (p[a] - p[b]).length();
    let mut q = vec![[0.0; 2]; p.len()];
    let mut y = 0.0;
    for j in 0..nv {
        if j > 0 {
            y -= (0..nu).map(|i| d(j * nu + i, (j - 1) * nu + i)).sum::<f64>() / nu as f64;
        }
        let mut x = 0.0;
        for i in 0..nu {
            if i > 0 {
                x += d(j * nu + i, j * nu + i - 1);
            }
            q[j * nu + i] = [x, y];
        }
        for i in 0..nu {
            q[j * nu + i][0] -= x / 2.0;
        }
    }
    let mut links = Vec::new();
    for j in 0..nv {
        for i in 0..nu {
            let a = j * nu + i;
            if i + 1 < nu {
                links.push((a, a + 1, 1.0));
            }
            if j + 1 < nv {
                links.push((a, a + nu, 1.0));
            }
            if i + 1 < nu && j + 1 < nv {
                links.push((a, a + nu + 1, 0.6));
                links.push((a + 1, a + nu, 0.6));
            }
        }
    }
    let links: Vec<_> = links.into_iter().map(|(a, b, w)| (a, b, w, d(a, b))).collect();
    for round in 0..1500 {
        let calm = if round < 1000 { 0.5 } else { 0.25 };
        for &(a, b, w, want) in &links {
            let v = sub(q[b], q[a]);
            let l = len2(v);
            if l < 1e-12 || want < 1e-12 {
                continue;
            }
            let k = (l - want) / l * 0.5 * w * calm;
            for c in 0..2 {
                q[a][c] += v[c] * k;
                q[b][c] -= v[c] * k;
            }
        }
    }
    q
}

/// Point of an edge at the script's position `t`.
fn at(e: &Edge, t: f64) -> P2 {
    let k = e.t.partition_point(|&x| x < t).clamp(1, e.t.len() - 1);
    let s = (t - e.t[k - 1]) / (e.t[k] - e.t[k - 1]).max(1e-12);
    mix2(e.points[k - 1], e.points[k], s.clamp(0.0, 1.0))
}
fn part(e: &Edge, a: f64, b: f64) -> Vec<P2> {
    let mut p = vec![at(e, a)];
    p.extend(e.t.iter().zip(&e.points).filter(|(t, _)| **t > a + 1e-9 && **t < b - 1e-9).map(|x| *x.1));
    p.push(at(e, b));
    p
}
pub fn length(e: &Edge, a: f64, b: f64) -> f64 {
    part(e, a, b).windows(2).map(|w| len2(sub(w[1], w[0]))).sum()
}
fn walk(p: &[P2], n: usize) -> Vec<P2> {
    let total: f64 = p.windows(2).map(|w| len2(sub(w[1], w[0]))).sum();
    let (mut out, mut k, mut done) = (vec![p[0]], 0, 0.0);
    for i in 1..n {
        let want = total * i as f64 / n as f64;
        while k + 2 < p.len() && done + len2(sub(p[k + 1], p[k])) < want {
            done += len2(sub(p[k + 1], p[k]));
            k += 1;
        }
        let l = len2(sub(p[k + 1], p[k])).max(1e-12);
        out.push(mix2(p[k], p[k + 1], ((want - done) / l).clamp(0.0, 1.0)));
    }
    out.push(*p.last().unwrap());
    out
}
/// `n` even steps between two positions of an edge.
pub fn sample(e: &Edge, a: f64, b: f64, n: usize) -> Vec<P2> {
    walk(&part(e, a, b), n)
}
/// Closed loop with steps close to `step`.
pub fn resample(ring: &[P2], step: f64) -> Vec<P2> {
    let mut p = ring.to_vec();
    p.push(ring[0]);
    let total: f64 = p.windows(2).map(|w| len2(sub(w[1], w[0]))).sum();
    let mut q = walk(&p, ((total / step).round() as usize).max(6));
    q.pop();
    q
}

fn inside(loops: &[Vec<P2>], p: P2) -> bool {
    let mut odd = false;
    for r in loops {
        for i in 0..r.len() {
            let (a, b) = (r[i], r[(i + 1) % r.len()]);
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                odd = !odd;
            }
        }
    }
    odd
}
fn from_segment(p: P2, a: P2, b: P2) -> f64 {
    let d = sub(b, a);
    let t = ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-18);
    len2(sub(p, mix2(a, b, t.clamp(0.0, 1.0))))
}
fn crosses(a: P2, b: P2, c: P2, d: P2) -> bool {
    let s = |p, q, r| cross2(sub(q, p), sub(r, p));
    s(a, b, c) * s(a, b, d) < 0.0 && s(c, d, a) * s(c, d, b) < 0.0
}

/// Even triangles inside closed loops: the outline first, then holes. The loop points come
/// first in the result, in order.
pub fn mesh(loops: &[Vec<P2>], res: f64) -> Result<(Vec<P2>, Vec<[usize; 3]>), String> {
    let mut p: Vec<P2> = loops.concat();
    let rim = p.len();
    let mut fixed = Vec::new();
    let mut base = 0;
    for r in loops {
        if r.len() < 3 {
            return Err("an outline needs at least three points".into());
        }
        fixed.extend((0..r.len()).map(|i| (base + i, base + (i + 1) % r.len())));
        base += r.len();
    }
    for (i, &(a, b)) in fixed.iter().enumerate() {
        for &(c, d) in &fixed[i + 1..] {
            if crosses(p[a], p[b], p[c], p[d]) {
                return Err(format!("the outline crosses itself near [{:.3}, {:.3}]", p[a][0], p[a][1]));
            }
        }
    }
    let lo = [0, 1].map(|k| p.iter().map(|q| q[k]).fold(f64::MAX, f64::min));
    let hi = [0, 1].map(|k| p.iter().map(|q| q[k]).fold(f64::MIN, f64::max));
    if (hi[0] - lo[0]) * (hi[1] - lo[1]) / (res * res) > 60_000.0 {
        return Err("too large for this res".into());
    }
    let step = res * 0.866;
    let mut j = 0;
    while lo[1] + j as f64 * step < hi[1] {
        let mut x = lo[0] + if j % 2 == 0 { 0.0 } else { res / 2.0 };
        while x < hi[0] {
            let q = [x, lo[1] + j as f64 * step];
            if inside(loops, q) && fixed.iter().all(|&(a, b)| from_segment(q, p[a], p[b]) > res * 0.55) {
                p.push(q);
            }
            x += res;
        }
        j += 1;
    }
    // Delaunay by insertion. A tiny jitter keeps the regular lattice out of ties.
    let c = mix2(lo, hi, 0.5);
    let r = (hi[0] - lo[0]).max(hi[1] - lo[1]) * 20.0 + 1.0;
    let mut q: Vec<P2> = p
        .iter()
        .enumerate()
        .map(|(i, v)| [v[0] + ((i * 7919) % 101) as f64 * res * 1e-7, v[1] + ((i * 6007) % 103) as f64 * res * 1e-7])
        .collect();
    let n = q.len();
    q.extend([[c[0] - r, c[1] - r], [c[0] + r, c[1] - r], [c[0], c[1] + r]]);
    // Triangle, circle center, squared radius.
    let round = |t: [usize; 3], q: &[P2]| {
        let [a, b, c] = t.map(|i| q[i]);
        let (b, c) = (sub(b, a), sub(c, a));
        let d = 2.0 * cross2(b, c);
        let (l, m) = (b[0] * b[0] + b[1] * b[1], c[0] * c[0] + c[1] * c[1]);
        let o = [(c[1] * l - b[1] * m) / d, (b[0] * m - c[0] * l) / d];
        (t, [a[0] + o[0], a[1] + o[1]], o[0] * o[0] + o[1] * o[1])
    };
    let mut tris = vec![round([n, n + 1, n + 2], &q)];
    for i in 0..n {
        let mut edges: HashMap<(usize, usize), ()> = HashMap::new();
        let mut order = Vec::new();
        tris.retain(|&(t, o, r2)| {
            let d = sub(q[i], o);
            if d[0] * d[0] + d[1] * d[1] >= r2 {
                return true;
            }
            for k in 0..3 {
                let e = (t[k], t[(k + 1) % 3]);
                if edges.remove(&(e.1, e.0)).is_none() {
                    edges.insert(e, ());
                    order.push(e);
                }
            }
            false
        });
        for e in order {
            if edges.remove(&e).is_some() {
                tris.push(round([e.0, e.1, i], &q));
            }
        }
    }
    let mut t: Vec<[usize; 3]> = tris.iter().map(|x| x.0).collect();
    recover(&mut t, &q, &fixed)?;
    t.retain(|t| {
        t.iter().all(|&i| i < n) && inside(loops, [0, 1].map(|k| t.iter().map(|&i| p[i][k]).sum::<f64>() / 3.0))
            && cross2(sub(p[t[1]], p[t[0]]), sub(p[t[2]], p[t[0]])) > 1e-12
    });
    let mut used = vec![false; n];
    t.iter().flatten().for_each(|&i| used[i] = true);
    if used[..rim].iter().any(|u| !u) {
        return Err("the outline is too thin for this res".into());
    }
    Ok((p, t))
}

/// Flip triangles until every outline segment is an edge.
fn recover(t: &mut [[usize; 3]], q: &[P2], fixed: &[(usize, usize)]) -> Result<(), String> {
    let mut of: HashMap<(usize, usize), usize> = HashMap::new();
    let put = |of: &mut HashMap<(usize, usize), usize>, i: usize, x: [usize; 3]| {
        for k in 0..3 {
            of.insert((x[k], x[(k + 1) % 3]), i);
        }
    };
    for (i, x) in t.iter().enumerate() {
        put(&mut of, i, *x);
    }
    for &(a, b) in fixed {
        let mut tries = 0;
        while !of.contains_key(&(a, b)) && !of.contains_key(&(b, a)) {
            tries += 1;
            if tries > 500 {
                return Err(format!("could not follow the outline near [{:.3}, {:.3}]", q[a][0], q[a][1]));
            }
            let mut cross: Vec<_> = of
                .keys()
                .filter(|&&(c, d)| c < d && ![c, d].iter().any(|x| *x == a || *x == b) && crosses(q[a], q[b], q[c], q[d]))
                .copied()
                .collect();
            cross.sort_unstable();
            let mut moved = false;
            let skip = tries % cross.len().max(1);
            for &(c, d) in cross.iter().cycle().skip(skip).take(cross.len()) {
                let (Some(&i), Some(&j)) = (of.get(&(c, d)), of.get(&(d, c))) else { continue };
                let far = |x: [usize; 3]| x.into_iter().find(|v| *v != c && *v != d).unwrap();
                let (e, f) = (far(t[i]), far(t[j]));
                // e is left of c->d, f right of it: the flipped pair must stay positive.
                let area = |x: usize, y: usize, z: usize| cross2(sub(q[y], q[x]), sub(q[z], q[x]));
                if area(e, f, d) > 1e-16 && area(f, e, c) > 1e-16 {
                    of.remove(&(c, d));
                    of.remove(&(d, c));
                    t[i] = [e, f, d];
                    t[j] = [f, e, c];
                    put(&mut of, i, t[i]);
                    put(&mut of, j, t[j]);
                    moved = true;
                    break;
                }
            }
            if !moved {
                return Err(format!("could not follow the outline near [{:.3}, {:.3}]", q[a][0], q[a][1]));
            }
        }
    }
    Ok(())
}
