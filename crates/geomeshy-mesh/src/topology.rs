//! Indexed triangle topology operators. These do not implicitly weld seams.
use std::collections::{BTreeMap, BTreeSet};

use crate::{Group, Mesh, Vec3};

type Result<T> = std::result::Result<T, &'static str>;
type Edge = (u32, u32);
const LIMIT: usize = 2_000_000;

#[derive(Clone, Copy)]
struct Use {
    face: usize,
    a: u32,
    b: u32,
    opposite: u32,
}

fn key(a: u32, b: u32) -> Edge {
    (a.min(b), a.max(b))
}

fn finite(p: Vec3) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}

fn edges(m: &Mesh) -> Result<BTreeMap<Edge, Vec<Use>>> {
    if m.f.is_empty() || m.f.len() != m.c.len() || m.v.len() > LIMIT || m.f.len() > LIMIT {
        return Err("topology operation needs a nonempty mesh within the element budget");
    }
    if m.v.iter().any(|&p| !finite(p)) {
        return Err("non-finite mesh vertices");
    }
    let mut next = 0;
    for g in m.grp() {
        if g.start != next || g.end < g.start || g.end > m.f.len() {
            return Err("invalid mesh group ranges");
        }
        next = g.end;
    }
    if next != m.f.len() {
        return Err("mesh groups do not cover faces");
    }
    let mut result: BTreeMap<Edge, Vec<Use>> = BTreeMap::new();
    for (face, &[a, b, c]) in m.f.iter().enumerate() {
        if [a, b, c].iter().any(|&i| i as usize >= m.v.len()) || a == b || b == c || a == c {
            return Err("invalid triangle indices");
        }
        let area = m.face_cross(face).length();
        if !area.is_finite() || area <= 1e-20 {
            return Err("degenerate triangle");
        }
        for (a, b, opposite) in [(a, b, c), (b, c, a), (c, a, b)] {
            let uses = result.entry(key(a, b)).or_default();
            if uses.len() == 2 || uses.first().is_some_and(|u| u.a == a) {
                return Err("non-manifold or inconsistently oriented edge");
            }
            uses.push(Use { face, a, b, opposite });
        }
    }
    Ok(result)
}

/// Same verdict as building the edge map: each directed edge may appear only once.
pub(crate) fn validate_indexed(m: &Mesh) -> Result<()> {
    if directed_edges_unique(m) {
        Ok(())
    } else {
        edges(m).map(|_| ())
    }
}

fn directed_edges_unique(m: &Mesh) -> bool {
    let n = m.v.len();
    if m.f.is_empty() || m.f.len() != m.c.len() || n > LIMIT || m.f.len() > LIMIT || m.v.iter().any(|&p| !finite(p)) {
        return false;
    }
    let mut next = 0;
    for g in m.grp() {
        if g.start != next || g.end < g.start || g.end > m.f.len() {
            return false;
        }
        next = g.end;
    }
    if next != m.f.len() {
        return false;
    }
    let mut keys = Vec::with_capacity(m.f.len() * 3);
    for (face, &[a, b, c]) in m.f.iter().enumerate() {
        if [a, b, c].iter().any(|&i| i as usize >= n) || a == b || b == c || a == c {
            return false;
        }
        let area = m.face_cross(face).length();
        if !area.is_finite() || area <= 1e-20 {
            return false;
        }
        keys.extend([(a, b), (b, c), (c, a)].map(|(a, b)| (a as u64) << 32 | b as u64));
    }
    keys.sort_unstable();
    keys.windows(2).all(|w| w[0] != w[1])
}

// Output faces are emitted in source face order so colors and layer ranges
// can be propagated without guessing ownership from spatial proximity.
pub(crate) fn rebuild(m: &Mesh, vertices: Vec<Vec3>, children: Vec<Vec<[u32; 3]>>) -> Result<Mesh> {
    let total: usize = children.iter().map(Vec::len).sum();
    if total == 0 || total > LIMIT || vertices.len() > LIMIT {
        return Err("topology output empty or exceeds element budget");
    }
    if vertices.iter().any(|&p| !finite(p)) {
        return Err("topology operation produced non-finite vertices");
    }
    let mut out = m.clone();
    out.v = vertices;
    out.f = Vec::with_capacity(total);
    out.c = Vec::with_capacity(total);
    let mut offsets = Vec::with_capacity(children.len() + 1);
    offsets.push(0);
    for (i, tris) in children.into_iter().enumerate() {
        out.c.extend(std::iter::repeat(m.c[i]).take(tris.len()));
        out.f.extend(tris);
        offsets.push(out.f.len());
    }
    out.groups = m.groups.as_ref().map(|groups| {
        groups.iter().filter_map(|g| {
            let start = offsets[g.start];
            let end = offsets[g.end];
            (start < end).then(|| Group { name: g.name.clone(), start, end })
        }).collect()
    });
    // Compact unused vertices, including original vertices of an extruded patch.
    let mut remap = vec![u32::MAX; out.v.len()];
    let mut compact = Vec::new();
    for tri in &mut out.f {
        for i in tri {
            let slot = &mut remap[*i as usize];
            if *slot == u32::MAX {
                *slot = compact.len() as u32;
                compact.push(out.v[*i as usize]);
            }
            *i = *slot;
        }
    }
    out.v = compact;
    let names: BTreeSet<String> = out.grp().into_iter().map(|g| g.name).collect();
    out.smooth.retain(|n| names.contains(n));
    out.metal.retain(|n| names.contains(n));
    out.glow.retain(|n| names.contains(n));
    out.painted.retain(|n| names.contains(n));
    validate_indexed(&out)?;
    Ok(out)
}

fn facing(m: &Mesh, direction: Vec3, angle: f64) -> Result<Vec<bool>> {
    let length = direction.length();
    if !length.is_finite() || length <= 1e-12 || !angle.is_finite() || !(0.0..=90.0).contains(&angle) {
        return Err("face selection requires a finite nonzero direction and angle in 0..90");
    }
    let d = direction / length;
    let cutoff = angle.to_radians().cos();
    Ok(m.face_normals().iter().map(|n| n.dot(d) + 1e-12 >= cutoff).collect())
}

impl Mesh {
    /// Select triangles whose normals lie within angle degrees of direction.
    /// Retains named groups and per-face colors; the result can be open.
    pub fn select_facing(&self, direction: Vec3, angle: f64) -> Result<Mesh> {
        edges(self)?;
        let selected = facing(self, direction, angle)?;
        let children = self.f.iter().zip(selected).map(|(&tri, take)| {
            if take { vec![tri] } else { Vec::new() }
        }).collect();
        rebuild(self, self.v.clone(), children)
    }

    /// Uniform midpoint subdivision or Loop subdivision. No implicit seam weld.
    /// Every level splits each triangle into four and preserves face attributes.
    pub fn subdivide(&self, levels: usize, smooth: bool) -> Result<Mesh> {
        if !(1..=4).contains(&levels) || self.f.len().saturating_mul(4usize.pow(levels as u32)) > LIMIT {
            return Err("subdivide requires 1..4 levels within the triangle budget");
        }
        let mut mesh = self.clone();
        for _ in 0..levels {
            let map = edges(&mesh)?;
            if mesh.v.len().saturating_add(map.len()) > LIMIT {
                return Err("subdivision exceeds vertex budget");
            }
            let mut vertices = mesh.v.clone();
            if smooth {
                let mut neighbors = vec![Vec::new(); mesh.v.len()];
                let mut boundary = vec![Vec::new(); mesh.v.len()];
                for (&(a, b), uses) in &map {
                    neighbors[a as usize].push(b);
                    neighbors[b as usize].push(a);
                    if uses.len() == 1 {
                        boundary[a as usize].push(b);
                        boundary[b as usize].push(a);
                    }
                }
                for (i, p) in vertices.iter_mut().enumerate() {
                    let old = mesh.v[i];
                    let b = &boundary[i];
                    let n = &neighbors[i];
                    if b.len() == 2 {
                        *p = old * 0.75 + (mesh.v[b[0] as usize] + mesh.v[b[1] as usize]) * 0.125;
                    } else if !b.is_empty() {
                        return Err("Loop subdivision requires manifold boundary vertices");
                    } else if !n.is_empty() {
                        let degree = n.len() as f64;
                        let beta = (0.625 - (0.375 + 0.25 * (std::f64::consts::TAU / degree).cos()).powi(2)) / degree;
                        let sum = n.iter().fold(Vec3::ZERO, |s, &j| s + mesh.v[j as usize]);
                        *p = old * (1.0 - degree * beta) + sum * beta;
                    }
                }
            }
            let mut mid = BTreeMap::new();
            for (&(a, b), uses) in &map {
                let pair = mesh.v[a as usize] + mesh.v[b as usize];
                let p = if smooth && uses.len() == 2 {
                    pair * 0.375 + (mesh.v[uses[0].opposite as usize] + mesh.v[uses[1].opposite as usize]) * 0.125
                } else {
                    pair * 0.5
                };
                mid.insert((a, b), vertices.len() as u32);
                vertices.push(p);
            }
            let children = mesh.f.iter().map(|&[a, b, c]| {
                let ab = mid[&key(a, b)];
                let bc = mid[&key(b, c)];
                let ca = mid[&key(c, a)];
                vec![[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]
            }).collect();
            mesh = rebuild(&mesh, vertices, children)?;
        }
        Ok(mesh)
    }

    /// Extrude a normal-selected patch along direction, with walls on its boundary.
    /// Replaces selected faces with displaced caps. Does not test self-intersection.
    pub fn extrude_facing(&self, direction: Vec3, angle: f64, distance: f64) -> Result<Mesh> {
        if !distance.is_finite() || distance <= 0.0 || angle >= 90.0 {
            return Err("extrusion needs positive finite distance and selection angle below 90");
        }
        let map = edges(self)?;
        let selected = facing(self, direction, angle)?;
        if !selected.iter().any(|&s| s) {
            return Err("no faces match extrusion selector");
        }
        if self.v.len().saturating_mul(2) > LIMIT || self.f.len().saturating_mul(7) > LIMIT {
            return Err("extrusion exceeds element budget");
        }
        let delta = direction.normalize() * distance;
        let mut v = self.v.clone();
        let mut moved = BTreeMap::new();
        let mut children = Vec::with_capacity(self.f.len());
        for (i, &tri) in self.f.iter().enumerate() {
            if selected[i] {
                let cap = tri.map(|id| *moved.entry(id).or_insert_with(|| {
                    let next = v.len() as u32;
                    v.push(self.v[id as usize] + delta);
                    next
                }));
                children.push(vec![cap]);
            } else {
                children.push(vec![tri]);
            }
        }
        for uses in map.values() {
            let mut chosen = uses.iter().filter(|u| selected[u.face]);
            if let Some(u) = chosen.next() {
                if chosen.next().is_none() {
                    let a = u.a;
                    let b = u.b;
                    let aa = moved[&a];
                    let bb = moved[&b];
                    children[u.face].extend([[a, b, bb], [a, bb, aa]]);
                }
            }
        }
        rebuild(self, v, children)
    }

    /// Offset a consistently oriented open sheet inward along averaged vertex
    /// normals and close its boundary. Closed inputs are rejected deliberately.
    pub fn solidify(&self, thickness: f64) -> Result<Mesh> {
        if !thickness.is_finite() || thickness <= 0.0 {
            return Err("solidify thickness must be finite and positive");
        }
        let map = edges(self)?;
        if !map.values().any(|u| u.len() == 1) {
            return Err("solidify expects an open sheet, not a closed solid");
        }
        if self.v.len().saturating_mul(2) > LIMIT || self.f.len().saturating_mul(8) > LIMIT {
            return Err("solidify exceeds element budget");
        }
        let mut normals = vec![Vec3::ZERO; self.v.len()];
        let mut used = vec![false; self.v.len()];
        for (i, tri) in self.f.iter().enumerate() {
            let n = self.face_cross(i);
            for &j in tri {
                normals[j as usize] += n;
                used[j as usize] = true;
            }
        }
        let mut v = self.v.clone();
        for (i, (&p, &n)) in self.v.iter().zip(&normals).enumerate() {
            if used[i] && (!n.length().is_finite() || n.length() <= 1e-12) {
                return Err("solidify has an undefined vertex normal");
            }
            v.push(p - n.normalize() * thickness);
        }
        let off = self.v.len() as u32;
        let mut children: Vec<Vec<[u32; 3]>> = self.f.iter().map(|&[a, b, c]| {
            vec![[a, b, c], [c + off, b + off, a + off]]
        }).collect();
        for uses in map.values() {
            if uses.len() == 1 {
                let u = uses[0];
                let a = u.a;
                let b = u.b;
                children[u.face].extend([[b, a, a + off], [b, a + off, b + off]]);
            }
        }
        rebuild(self, v, children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prims, DEFAULT_COLOR};

    fn cube() -> Mesh {
        prims::box_(2.0, 2.0, 2.0, DEFAULT_COLOR).named("armor").metallic()
    }

    #[test]
    fn subdivide_preserves_closed_edges_and_attributes() {
        let m = cube();
        let n = m.subdivide(2, false).unwrap();
        assert_eq!(n.f.len(), 192);
        assert_eq!(n.grp()[0].end, 192);
        assert_eq!(n.metal, m.metal);
        assert!((n.volume() - m.volume()).abs() < 1e-9);
        assert!(edges(&n).unwrap().values().all(|u| u.len() == 2));
        let smooth = m.subdivide(1, true).unwrap();
        assert_eq!(smooth.f.len(), 48);
        assert!(smooth.volume() > 0.0 && smooth.volume() < m.volume());
        assert!(edges(&smooth).unwrap().values().all(|u| u.len() == 2));
    }

    #[test]
    fn selected_top_can_be_solidified() {
        let top = cube().select_facing(Vec3::Y, 1.0).unwrap();
        assert_eq!(top.f.len(), 2);
        let shell = top.solidify(0.1).unwrap();
        assert_eq!(shell.f.len(), 12);
        assert!((shell.volume() - 0.4).abs() < 1e-9);
        assert!(edges(&shell).unwrap().values().all(|u| u.len() == 2));
        assert!(shell.metal.contains("armor"));
    }

    #[test]
    fn extruded_cube_top_is_closed_and_has_expected_volume() {
        let m = cube();
        let n = m.extrude_facing(Vec3::Y, 1.0, 0.5).unwrap();
        assert_eq!(n.f.len(), 20);
        assert!((n.volume() - 10.0).abs() < 1e-9);
        assert_eq!(n.used_bounds().1.y, 1.5);
        assert!(edges(&n).unwrap().values().all(|u| u.len() == 2));
    }

    #[test]
    fn rejects_bad_topology_and_parameters() {
        let m = cube();
        assert!(m.solidify(0.1).is_err());
        assert!(m.subdivide(5, false).is_err());
        assert!(m.select_facing(Vec3::ZERO, 20.0).is_err());
        assert!(m.extrude_facing(Vec3::Y, 90.0, 0.1).is_err());
        let mut invalid = m.clone();
        invalid.f[0][0] = u32::MAX;
        assert!(invalid.subdivide(1, false).is_err());
        let doubled = m.add(&m);
        assert_eq!(doubled.subdivide(1, false).unwrap().grp().len(), 2);
    }
}
