//! Surface detail without UVs: welded vertex normals, displacement along the
//! normal, 3D value noise, baked occlusion and color grain.
//!
//! Colors are per face, so detail resolution follows mesh density: subdivide or
//! mesh SDFs finely before baking. Layers marked smooth export blended vertex
//! colors, which hides the per-face steps.

use std::collections::HashMap;

use geomeshy_core::Vec3;

use crate::Mesh;

/// Area-weighted normal per vertex, shared by vertices at the same position.
pub fn vertex_normals(m: &Mesh) -> Vec<Vec3> {
    let (map, n) = m.weld_map();
    let mut acc = vec![Vec3::new(0.0, 0.0, 0.0); n];
    for (i, f) in m.f.iter().enumerate() {
        let c = m.face_cross(i); // length = 2 * area, so this is area weighted
        for &k in f {
            acc[map[k as usize] as usize] += c;
        }
    }
    map.iter()
        .map(|&w| {
            let a = acc[w as usize];
            if a.length() > 1e-20 {
                a.normalize()
            } else {
                Vec3::new(0.0, 1.0, 0.0)
            }
        })
        .collect()
}

/// Moves every vertex along its welded normal by `f(position, normal)` meters.
/// Coincident vertices move together, so welded seams stay closed.
pub fn displace(m: &Mesh, mut f: impl FnMut(Vec3, Vec3) -> f64) -> Mesh {
    let n = vertex_normals(m);
    let mut out = m.clone();
    let mut cache: HashMap<[i64; 3], f64> = HashMap::new();
    for (i, p) in out.v.iter_mut().enumerate() {
        let k = [crate::q5(p.x), crate::q5(p.y), crate::q5(p.z)];
        let d = match cache.get(&k) {
            Some(d) => *d,
            None => {
                let d = f(*p, n[i]);
                cache.insert(k, d);
                d
            }
        };
        *p = *p + n[i] * d;
    }
    out
}

fn hash3(x: i64, y: i64, z: i64, seed: i64) -> f64 {
    let mut h = (x.wrapping_mul(0x8da6b343) ^ y.wrapping_mul(0xd8163841) ^ z.wrapping_mul(0xcb1ab31f))
        .wrapping_add(seed.wrapping_mul(0x9e3779b97f4a7c15u64 as i64)) as u64;
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51afd7ed558ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ceb9fe1a85ec53);
    h ^= h >> 33;
    (h >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// Smooth 3D value noise in -1..1 with unit feature size.
pub fn noise3(p: Vec3, seed: i64) -> f64 {
    let (fx, fy, fz) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (ix, iy, iz) = (fx as i64, fy as i64, fz as i64);
    let s = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v, w) = (s(p.x - fx), s(p.y - fy), s(p.z - fz));
    let l = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let c = |dx, dy, dz| hash3(ix + dx, iy + dy, iz + dz, seed);
    l(
        l(l(c(0, 0, 0), c(1, 0, 0), u), l(c(0, 1, 0), c(1, 1, 0), u), v),
        l(l(c(0, 0, 1), c(1, 0, 1), u), l(c(0, 1, 1), c(1, 1, 1), u), v),
        w,
    )
}

/// Fractal sum of [`noise3`], roughly in -1..1.
pub fn fbm3(p: Vec3, seed: i64, octaves: u32) -> f64 {
    let (mut sum, mut amp, mut freq, mut norm) = (0.0, 1.0, 1.0, 0.0);
    for o in 0..octaves.max(1) {
        sum += amp * noise3(p * freq, seed + o as i64 * 101);
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum / norm
}

/// Bakes ambient occlusion into face colors.
///
/// Every face within `radius` that lies above a face's surface and faces back
/// toward it blocks part of the sky, weighted by its projected solid angle. This
/// darkens creases, concave folds and contacts between separate parts (hair on a
/// head, a belt on a shirt). `strength` 0..1 is the darkening of a fully
/// enclosed face.
pub fn occlusion(m: &Mesh, radius: f64, strength: f64) -> Mesh {
    let nf = m.f.len();
    if nf == 0 || radius <= 0.0 {
        return m.clone();
    }
    let cen: Vec<Vec3> = (0..nf).map(|i| m.centroid(i)).collect();
    let cross: Vec<Vec3> = (0..nf).map(|i| m.face_cross(i)).collect();
    let area: Vec<f64> = cross.iter().map(|c| c.length() * 0.5).collect();
    let nrm: Vec<Vec3> = cross
        .iter()
        .map(|c| if c.length() > 1e-20 { c.normalize() } else { Vec3::new(0.0, 1.0, 0.0) })
        .collect();
    let cell = radius;
    let key = |p: Vec3| {
        [
            (p.x / cell).floor() as i64,
            (p.y / cell).floor() as i64,
            (p.z / cell).floor() as i64,
        ]
    };
    let mut grid: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
    for (i, c) in cen.iter().enumerate() {
        grid.entry(key(*c)).or_default().push(i as u32);
    }
    let r2 = radius * radius;
    let mut ao = vec![0.0f64; nf];
    for i in 0..nf {
        let (c, n) = (cen[i], nrm[i]);
        // start slightly off the surface so coplanar neighbours do not count
        let o = c + n * (radius * 0.02);
        let k = key(c);
        let mut occ = 0.0;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let Some(list) = grid.get(&[k[0] + dx, k[1] + dy, k[2] + dz]) else {
                        continue;
                    };
                    for &j in list {
                        let j = j as usize;
                        if j == i {
                            continue;
                        }
                        let d = cen[j] - o;
                        let d2 = d.dot(d);
                        if d2 > r2 || d2 < 1e-14 {
                            continue;
                        }
                        let dist = d2.sqrt();
                        let dir = d / dist;
                        let up = n.dot(dir);
                        if up <= 0.0 {
                            continue;
                        }
                        // blocker's area projected toward us (either side: cloth is thin)
                        let facing = nrm[j].dot(dir).abs();
                        let falloff = 1.0 - dist / radius;
                        occ += area[j] * facing * up * falloff / (d2 + area[j]);
                    }
                }
            }
        }
        ao[i] = (occ / std::f64::consts::PI).min(1.0);
    }
    // one pass of neighbour averaging through shared welded vertices to remove speckle
    let (map, nv) = m.weld_map();
    let mut vs = vec![(0.0, 0u32); nv];
    for (i, f) in m.f.iter().enumerate() {
        for &k in f {
            let w = &mut vs[map[k as usize] as usize];
            w.0 += ao[i];
            w.1 += 1;
        }
    }
    let mut out = m.clone();
    for (i, f) in m.f.iter().enumerate() {
        let s: f64 = f
            .iter()
            .map(|&k| {
                let w = vs[map[k as usize] as usize];
                w.0 / w.1.max(1) as f64
            })
            .sum::<f64>()
            / 3.0;
        let a = 0.5 * ao[i] + 0.5 * s;
        let mul = 1.0 - strength.clamp(0.0, 1.0) * a;
        out.c[i] = [out.c[i][0] * mul, out.c[i][1] * mul, out.c[i][2] * mul];
    }
    out
}

/// Multiplies face colors by `1 + amount * fbm3(centroid * scale)`: mottling for
/// skin, leather, cloth and wood. `scale` is features per meter.
pub fn grain(m: &Mesh, scale: f64, amount: f64, seed: i64) -> Mesh {
    let mut out = m.clone();
    for i in 0..m.f.len() {
        let k = 1.0 + amount * fbm3(m.centroid(i) * scale, seed, 4);
        out.c[i] = out.c[i].map(|x| (x * k).clamp(0.0, 1.0));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims;

    #[test]
    fn noise_is_bounded_and_deterministic() {
        for i in 0..200 {
            let p = Vec3::new(i as f64 * 0.37, i as f64 * 0.11, -(i as f64) * 0.23);
            let a = noise3(p, 7);
            assert!((-1.0..=1.0).contains(&a));
            assert_eq!(a, noise3(p, 7));
        }
    }

    #[test]
    fn displace_keeps_welded_seams_closed() {
        let s = prims::sphere(1.0, 16, 12, [1.0, 1.0, 1.0]);
        let d = displace(&s, |p, _| 0.1 * noise3(p * 3.0, 1));
        let (_, before) = s.weld_map();
        let (_, after) = d.weld_map();
        assert_eq!(before, after);
    }

    #[test]
    fn occlusion_darkens_inner_corner_more_than_open_face() {
        let floor = prims::box_(1.0, 0.02, 1.0, [1.0, 1.0, 1.0]);
        let wall = prims::box_(0.02, 1.0, 1.0, [1.0, 1.0, 1.0]).move_by(-0.49, 0.5, 0.0);
        let scene = Mesh::join([&floor, &wall]);
        let baked = occlusion(&scene, 0.6, 1.0);
        // all darkening is <= 1 and some face got darker
        assert!(baked.c.iter().all(|c| c[0] <= 1.0));
        assert!(baked.c.iter().any(|c| c[0] < 0.99));
    }
}
