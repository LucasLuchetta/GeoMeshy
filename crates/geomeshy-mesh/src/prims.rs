//! Parametric primitives: hard-surface building blocks (port of `prims.py`).
//!
//! Every function returns a closed mesh, Y up, with outward winding.

use std::collections::HashMap;
use std::f64::consts::PI;

use crate::{Mesh, Rgb, Vec3};

/// Axis-aligned box centered at the origin.
pub fn box_(w: f64, h: f64, d: f64, color: Rgb) -> Mesh {
    let (x, y, z) = (w / 2.0, h / 2.0, d / 2.0);
    let v = vec![
        Vec3::new(-x, -y, -z),
        Vec3::new(x, -y, -z),
        Vec3::new(x, y, -z),
        Vec3::new(-x, y, -z),
        Vec3::new(-x, -y, z),
        Vec3::new(x, -y, z),
        Vec3::new(x, y, z),
        Vec3::new(-x, y, z),
    ];
    let f = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [3, 7, 6],
        [3, 6, 2],
        [0, 4, 7],
        [0, 7, 3],
        [1, 2, 6],
        [1, 6, 5],
    ];
    Mesh::new(v, f, color).outward()
}

/// Rounded cuboid centered at the origin, with three segments along each bevel arc.
pub fn roundbox(w: f64, h: f64, d: f64, radius: f64, color: Rgb) -> Mesh {
    let half = [w / 2.0, h / 2.0, d / 2.0];
    let core = half.map(|x| x - radius);
    let samples = half.map(|x| {
        let flat = x - radius;
        let mut values = (0..=3)
            .map(|i| -x + radius * i as f64 / 3.0)
            .collect::<Vec<_>>();
        if flat > 0.0 {
            values.push(flat);
        }
        values.extend((1..=3).map(|i| flat + radius * i as f64 / 3.0));
        values.sort_by(f64::total_cmp);
        values.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
        values
    });

    // (normal axis, sign, u axis, v axis); u × v points out of each face.
    let faces = [
        (0, 1.0, 1, 2),
        (0, -1.0, 2, 1),
        (1, 1.0, 2, 0),
        (1, -1.0, 0, 2),
        (2, 1.0, 0, 1),
        (2, -1.0, 1, 0),
    ];
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    let mut vertex_ids = HashMap::<[u64; 3], u32>::new();

    for (normal_axis, sign, u_axis, v_axis) in faces {
        let (u_values, v_values) = (&samples[u_axis], &samples[v_axis]);
        let mut face = vec![0u32; u_values.len() * v_values.len()];
        for (j, &v) in v_values.iter().enumerate() {
            for (i, &u) in u_values.iter().enumerate() {
                let mut p = [0.0; 3];
                p[normal_axis] = sign * half[normal_axis];
                p[u_axis] = u;
                p[v_axis] = v;

                let delta = [
                    p[0] - p[0].clamp(-core[0], core[0]),
                    p[1] - p[1].clamp(-core[1], core[1]),
                    p[2] - p[2].clamp(-core[2], core[2]),
                ];
                let length = delta.iter().map(|x| x * x).sum::<f64>().sqrt();
                let point = Vec3::new(
                    p[0] - delta[0] + radius * delta[0] / length,
                    p[1] - delta[1] + radius * delta[1] / length,
                    p[2] - delta[2] + radius * delta[2] / length,
                );
                let key =
                    [point.x, point.y, point.z].map(|x| if x == 0.0 { 0 } else { x.to_bits() });
                let next_id = vertices.len() as u32;
                let id = *vertex_ids.entry(key).or_insert_with(|| {
                    vertices.push(point);
                    next_id
                });
                face[j * u_values.len() + i] = id;
            }
        }

        for j in 0..v_values.len() - 1 {
            for i in 0..u_values.len() - 1 {
                let a = face[j * u_values.len() + i];
                let b = face[j * u_values.len() + i + 1];
                let c = face[(j + 1) * u_values.len() + i + 1];
                let d = face[(j + 1) * u_values.len() + i];
                triangles.extend([[a, b, c], [a, c, d]]);
            }
        }
    }
    Mesh::new(vertices, triangles, color).outward()
}

/// Revolve a profile `[(radius, y), ...]` (bottom to top) around the Y axis.
/// Radius 0 at the ends closes the shape; otherwise `cap` adds flat caps.
pub fn lathe(profile: &[(f64, f64)], segments: usize, color: Rgb, cap: bool) -> Mesh {
    let (n, s) = (profile.len(), segments.max(3));
    let mut v = Vec::with_capacity(n * s + 2);
    for &(r, y) in profile {
        for j in 0..s {
            let a = 2.0 * PI * j as f64 / s as f64;
            v.push(Vec3::new(r * a.sin(), y, r * a.cos()));
        }
    }
    let mut f = Vec::new();
    for i in 0..n.saturating_sub(1) {
        for j in 0..s {
            let (a, b) = ((i * s + j) as u32, (i * s + (j + 1) % s) as u32);
            let (c, d) = (a + s as u32, b + s as u32);
            f.push([a, b, d]);
            f.push([a, d, c]);
        }
    }
    if cap && n > 0 {
        if profile[0].0 > 1e-9 {
            v.push(Vec3::new(0.0, profile[0].1, 0.0));
            let ci = (v.len() - 1) as u32;
            f.extend((0..s).map(|j| [ci, ((j + 1) % s) as u32, j as u32]));
        }
        if profile[n - 1].0 > 1e-9 {
            v.push(Vec3::new(0.0, profile[n - 1].1, 0.0));
            let (ci, base) = ((v.len() - 1) as u32, ((n - 1) * s) as u32);
            f.extend((0..s).map(|j| [ci, base + j as u32, base + ((j + 1) % s) as u32]));
        }
    }
    Mesh::new(v, f, color).outward()
}

/// Cylinder standing on y = 0.
pub fn cylinder(r: f64, h: f64, segments: usize, color: Rgb) -> Mesh {
    lathe(&[(r, 0.0), (r, h)], segments, color, true)
}

/// Cone standing on y = 0.
pub fn cone(r: f64, h: f64, segments: usize, color: Rgb) -> Mesh {
    lathe(&[(r, 0.0), (0.0, h)], segments, color, true)
}

/// UV sphere centered at the origin.
pub fn sphere(r: f64, segments: usize, rings: usize, color: Rgb) -> Mesh {
    let prof: Vec<(f64, f64)> = (0..=rings)
        .map(|i| {
            let a = PI - PI * i as f64 / rings as f64;
            (r * a.sin(), r * a.cos())
        })
        .collect();
    lathe(&prof, segments, color, true)
}

/// Torus lying in the XZ plane.
pub fn torus(big_r: f64, r: f64, segments: usize, sides: usize, color: Rgb) -> Mesh {
    let mut v = Vec::with_capacity(segments * sides);
    for i in 0..segments {
        let u = 2.0 * PI * i as f64 / segments as f64;
        for j in 0..sides {
            let w = 2.0 * PI * j as f64 / sides as f64;
            let rr = big_r + r * w.cos();
            v.push(Vec3::new(rr * u.sin(), r * w.sin(), rr * u.cos()));
        }
    }
    let mut f = Vec::new();
    for i in 0..segments {
        for j in 0..sides {
            let a = (i * sides + j) as u32;
            let b = (((i + 1) % segments) * sides + j) as u32;
            let c = (((i + 1) % segments) * sides + (j + 1) % sides) as u32;
            let d = (i * sides + (j + 1) % sides) as u32;
            f.push([a, c, b]);
            f.push([a, d, c]);
        }
    }
    Mesh::new(v, f, color).outward()
}

/// Sweep a circle along a polyline with a parallel-transport frame (no twisting).
/// `radius` holds one value, or one value per point.
pub fn tube(path: &[Vec3], radius: &[f64], sides: usize, color: Rgb) -> Mesh {
    let n = path.len();
    assert!(n >= 2, "tube needs at least two points");
    assert!(
        radius.len() == 1 || radius.len() == n,
        "radius: one value or one per point"
    );
    let rad = |i: usize| {
        if radius.len() == 1 {
            radius[0]
        } else {
            radius[i]
        }
    };
    // np.gradient: one-sided at the ends, central inside.
    let t: Vec<Vec3> = (0..n)
        .map(|i| {
            let g = if i == 0 {
                path[1] - path[0]
            } else if i == n - 1 {
                path[n - 1] - path[n - 2]
            } else {
                (path[i + 1] - path[i - 1]) * 0.5
            };
            g.normalize()
        })
        .collect();
    let refv = if t[0].y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let mut v = Vec::with_capacity(n * sides + 2);
    let mut n1: Option<Vec3> = None;
    for i in 0..n {
        let a = match n1 {
            None => refv.cross(t[i]),
            Some(p) => p - t[i] * p.dot(t[i]),
        }
        .normalize();
        n1 = Some(a);
        let b = t[i].cross(a);
        for j in 0..sides {
            let ang = 2.0 * PI * j as f64 / sides as f64;
            v.push(path[i] + (a * ang.cos() + b * ang.sin()) * rad(i));
        }
    }
    let s = sides as u32;
    let mut f = Vec::new();
    for i in 0..(n - 1) as u32 {
        for j in 0..s {
            let (a, b) = (i * s + j, i * s + (j + 1) % s);
            f.push([a, b + s, b]);
            f.push([a, a + s, b + s]);
        }
    }
    v.push(path[0]);
    v.push(path[n - 1]);
    let (c0, c1) = ((v.len() - 2) as u32, (v.len() - 1) as u32);
    let last = (n as u32 - 1) * s;
    f.extend((0..s).map(|j| [c0, j, (j + 1) % s]));
    f.extend((0..s).map(|j| [c1, last + (j + 1) % s, last + j]));
    Mesh::new(v, f, color).outward()
}

/// Unit icosphere (vertices on the unit sphere), `sub` subdivision levels.
pub fn icosphere_raw(sub: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let t = (1.0 + 5f64.sqrt()) / 2.0;
    let raw = [
        (-1.0, t, 0.0),
        (1.0, t, 0.0),
        (-1.0, -t, 0.0),
        (1.0, -t, 0.0),
        (0.0, -1.0, t),
        (0.0, 1.0, t),
        (0.0, -1.0, -t),
        (0.0, 1.0, -t),
        (t, 0.0, -1.0),
        (t, 0.0, 1.0),
        (-t, 0.0, -1.0),
        (-t, 0.0, 1.0),
    ];
    let mut v: Vec<Vec3> = raw
        .iter()
        .map(|&(x, y, z)| Vec3::new(x, y, z).normalize())
        .collect();
    let mut f: Vec<[u32; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for _ in 0..sub {
        let mut cache: HashMap<(u32, u32), u32> = HashMap::new();
        let mut mid = |a: u32, b: u32, v: &mut Vec<Vec3>| -> u32 {
            *cache.entry((a.min(b), a.max(b))).or_insert_with(|| {
                v.push((v[a as usize] + v[b as usize]).normalize());
                (v.len() - 1) as u32
            })
        };
        let mut nf = Vec::with_capacity(f.len() * 4);
        for &[a, b, c] in &f {
            let (ab, bc, ca) = (mid(a, b, &mut v), mid(b, c, &mut v), mid(c, a, &mut v));
            nf.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
        }
        f = nf;
    }
    (v, f)
}

/// Icosphere of radius `r` centered at the origin.
pub fn icosphere(r: f64, sub: usize, color: Rgb) -> Mesh {
    let (v, f) = icosphere_raw(sub);
    Mesh::new(v.into_iter().map(|p| p * r).collect(), f, color).outward()
}

/// Capsule along Y standing on y = 0: total height `h`, radius `r`.
pub fn capsule(r: f64, h: f64, segments: usize, rings: usize, color: Rgb) -> Mesh {
    let (s, half) = (segments.max(3), rings.max(2));
    let mid = (h - 2.0 * r).max(0.0);
    let mut profile = Vec::with_capacity(half * 2 - 1);
    for i in 1..=half {
        let a = PI / 2.0 * i as f64 / half as f64;
        profile.push((r * a.sin(), r - r * a.cos()));
    }
    for i in 1..half {
        let a = PI / 2.0 * i as f64 / half as f64;
        profile.push((r * a.cos(), r + mid + r * a.sin()));
    }
    let mut v = Vec::with_capacity(profile.len() * s + 2);
    v.push(Vec3::ZERO);
    for &(radius, y) in &profile {
        for j in 0..s {
            let a = 2.0 * PI * j as f64 / s as f64;
            v.push(Vec3::new(radius * a.sin(), y, radius * a.cos()));
        }
    }
    let top = v.len() as u32;
    v.push(Vec3::new(0.0, h, 0.0));

    let mut f = Vec::with_capacity((profile.len() * 2) * s);
    for j in 0..s {
        let next = (j + 1) % s;
        f.push([0, 1 + next as u32, 1 + j as u32]);
    }
    for ring in 0..profile.len().saturating_sub(1) {
        let a = 1 + (ring * s) as u32;
        let b = a + s as u32;
        for j in 0..s {
            let next = ((j + 1) % s) as u32;
            f.push([a + j as u32, a + next, b + next]);
            f.push([a + j as u32, b + next, b + j as u32]);
        }
    }
    let last = 1 + ((profile.len() - 1) * s) as u32;
    for j in 0..s {
        let next = ((j + 1) % s) as u32;
        f.push([top, last + j as u32, last + next]);
    }
    Mesh::new(v, f, color).outward()
}

/// Flat plane in XZ facing +Y (single-sided, open).
pub fn plane(w: f64, d: f64, color: Rgb) -> Mesh {
    let (x, z) = (w / 2.0, d / 2.0);
    let v = vec![
        Vec3::new(-x, 0.0, -z),
        Vec3::new(x, 0.0, -z),
        Vec3::new(x, 0.0, z),
        Vec3::new(-x, 0.0, z),
    ];
    Mesh::new(v, vec![[0, 2, 1], [0, 3, 2]], color)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DEFAULT_COLOR as C;

    fn close(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() < eps
    }

    #[test]
    fn counts_match_python() {
        assert_eq!(box_(1.0, 1.0, 1.0, C).f.len(), 12);
        assert_eq!(cylinder(0.5, 1.0, 24, C).f.len(), 24 * 2 + 48);
        assert_eq!(sphere(0.5, 24, 16, C).f.len(), 16 * 24 * 2);
        assert_eq!(torus(0.5, 0.1, 32, 12, C).f.len(), 32 * 12 * 2);
        let t = tube(
            &[Vec3::ZERO, Vec3::Y, Vec3::new(1.0, 2.0, 0.0)],
            &[0.1],
            8,
            C,
        );
        assert_eq!(t.f.len(), 2 * 8 * 2 + 16);
    }

    #[test]
    fn volumes_are_positive_and_close() {
        assert!(close(box_(1.0, 2.0, 3.0, C).volume(), 6.0, 1e-12));
        let cyl = cylinder(0.5, 1.0, 64, C).volume();
        assert!(close(cyl, PI * 0.25, 0.01));
        let sph = sphere(1.0, 64, 48, C).volume();
        assert!(close(sph, 4.0 / 3.0 * PI, 0.02));
        assert!(icosphere(1.0, 2, C).volume() > 4.0);
        assert!(capsule(0.2, 1.0, 16, 4, C).volume() > 0.0);
    }

    #[test]
    fn cylinder_stands_on_ground() {
        let (lo, hi) = cylinder(0.5, 2.0, 12, C).bounds();
        assert!(close(lo.y, 0.0, 1e-12) && close(hi.y, 2.0, 1e-12));
    }

    #[test]
    fn roundbox_bevel_is_closed_and_bounded() {
        let mesh = roundbox(0.64, 0.12, 0.52, 0.025, C);
        let (lo, hi) = mesh.bounds();
        assert!(close(lo.x, -0.32, 1e-12) && close(hi.x, 0.32, 1e-12));
        assert!(close(lo.y, -0.06, 1e-12) && close(hi.y, 0.06, 1e-12));
        assert!(close(lo.z, -0.26, 1e-12) && close(hi.z, 0.26, 1e-12));
        assert_eq!(mesh.f.len(), 588);

        let (weld, _) = mesh.weld_map();
        let mut edges = HashMap::new();
        for triangle in &mesh.f {
            let [a, b, c] = triangle.map(|index| weld[index as usize]);
            for (a, b) in [(a, b), (b, c), (c, a)] {
                *edges.entry((a.min(b), a.max(b))).or_insert(0usize) += 1;
            }
        }
        assert!(edges.values().all(|count| *count == 2));
        assert!(mesh.volume() > 0.0);
    }

    #[test]
    fn capsule_has_single_poles_and_no_degenerate_faces() {
        let capsule = capsule(0.2, 1.0, 24, 8, C);
        let (lo, hi) = capsule.bounds();
        assert!(close(lo.y, 0.0, 1e-12) && close(hi.y, 1.0, 1e-12));
        assert!(capsule.face_normals().iter().all(|n| n.length() > 0.999));
        assert!(close(
            capsule.volume(),
            PI * 0.2 * 0.2 * (1.0 - 0.4 / 3.0),
            0.01
        ));
    }
}
