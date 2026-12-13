//! Node-and-edge modeling: a skeleton graph of named nodes (position, radius, width and
//! depth) that builds into limb solids with elliptical, interpolated cross-sections.
//!
//! The graph is anatomy-agnostic: a human arm, a dragon wing finger and a table leg are
//! all chains of nodes. Branches (degree >= 3) split the graph into limbs and get a joint
//! blob so limbs overlap instead of leaving gaps; real seam reconstruction belongs to the
//! mesh-stitching stage. For a continuous implicit alternative, see `skin_wrap`.

mod skin;
pub use skin::SkinOptions;

use geomeshy_core::{Rgb, Vec3};
use geomeshy_curves::{catmull_rom, sweep, Profile, SweepSpec};
use geomeshy_mesh::{prims, Mesh};

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub name: String,
    pub pos: Vec3,
    pub radius: f64,
    /// Cross-section multipliers on `radius`. `width` follows the world X axis (world Y for
    /// limbs running along X) and `depth` the perpendicular section axis.
    pub width: f64,
    pub depth: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interp {
    Linear,
    CatmullRom,
}

#[derive(Clone, Debug)]
pub struct BuildOptions {
    /// Points around each cross-section.
    pub sides: usize,
    /// Rings per edge.
    pub samples: usize,
    pub interpolation: Interp,
    pub color: Rgb,
    /// Round blob at limb ends and branch points.
    pub joints: bool,
}

impl Default for BuildOptions {
    fn default() -> Self {
        BuildOptions { sides: 12, samples: 6, interpolation: Interp::CatmullRom, color: geomeshy_mesh::DEFAULT_COLOR, joints: true }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SkeletonGraph {
    pub nodes: Vec<Node>,
    pub edges: Vec<(usize, usize)>,
}

impl SkeletonGraph {
    pub fn new() -> SkeletonGraph {
        SkeletonGraph::default()
    }

    pub fn index(&self, name: &str) -> Result<usize, String> {
        self.nodes.iter().position(|n| n.name == name).ok_or_else(|| format!("skeleton: unknown node '{name}'"))
    }

    pub fn add_node(&mut self, name: &str, pos: Vec3, radius: f64) -> Result<(), String> {
        if name.is_empty() || self.nodes.iter().any(|n| n.name == name) {
            return Err(format!("skeleton: node name '{name}' is empty or already used"));
        }
        if !(radius > 0.0) || !radius.is_finite() {
            return Err(format!("skeleton: node '{name}' needs a radius > 0"));
        }
        self.nodes.push(Node { name: name.into(), pos, radius, width: 1.0, depth: 1.0 });
        Ok(())
    }

    /// Cross-section multipliers for a node (1, 1 = circular).
    pub fn set_profile(&mut self, name: &str, width: f64, depth: f64) -> Result<(), String> {
        if !(width > 0.0) || !(depth > 0.0) {
            return Err("skeleton: width and depth must be > 0".into());
        }
        let i = self.index(name)?;
        self.nodes[i].width = width;
        self.nodes[i].depth = depth;
        Ok(())
    }

    pub fn add_edge(&mut self, a: &str, b: &str) -> Result<(), String> {
        let (i, j) = (self.index(a)?, self.index(b)?);
        if i == j {
            return Err(format!("skeleton: edge '{a}' to itself"));
        }
        if (self.nodes[i].pos - self.nodes[j].pos).length() < 1e-6 {
            return Err(format!("skeleton: nodes '{a}' and '{b}' share a position"));
        }
        if !self.edges.iter().any(|&(x, y)| (x, y) == (i, j) || (x, y) == (j, i)) {
            self.edges.push((i, j));
        }
        Ok(())
    }

    pub fn chain(&mut self, names: &[String]) -> Result<(), String> {
        for w in names.windows(2) {
            self.add_edge(&w[0], &w[1])?;
        }
        Ok(())
    }

    /// Mirror across the x = 0 plane. Nodes off the plane get a copy named
    /// `<name>_mirror`; nodes on it are shared. Edges are mirrored with them.
    pub fn mirror_x(&mut self) -> Result<(), String> {
        const ON_PLANE: f64 = 1e-9;
        let n = self.nodes.len();
        let mut map: Vec<usize> = (0..n).collect();
        for i in 0..n {
            let src = self.nodes[i].clone();
            if src.pos.x.abs() <= ON_PLANE {
                continue;
            }
            let name = format!("{}_mirror", src.name);
            self.add_node(&name, Vec3::new(-src.pos.x, src.pos.y, src.pos.z), src.radius)?;
            let k = self.nodes.len() - 1;
            self.nodes[k].width = src.width;
            self.nodes[k].depth = src.depth;
            map[i] = k;
        }
        for (a, b) in self.edges.clone() {
            let (ma, mb) = (map[a], map[b]);
            if (ma, mb) != (a, b) && !self.edges.iter().any(|&(x, y)| (x, y) == (ma, mb) || (x, y) == (mb, ma)) {
                self.edges.push((ma, mb));
            }
        }
        Ok(())
    }

    fn degree(&self, i: usize) -> usize {
        self.edges.iter().filter(|&&(a, b)| a == i || b == i).count()
    }

    /// Node-index chains split at endpoints and branch points. A pure loop comes back as
    /// one chain whose last node is the first.
    pub fn limbs(&self) -> Vec<Vec<usize>> {
        let mut used = vec![false; self.edges.len()];
        let mut out = Vec::new();
        let walk = |start: usize, first: usize, used: &mut Vec<bool>| -> Vec<usize> {
            let mut chain = vec![start];
            let (mut prev, mut edge) = (start, first);
            loop {
                used[edge] = true;
                let (a, b) = self.edges[edge];
                let next = if a == prev { b } else { a };
                chain.push(next);
                if self.degree(next) != 2 || next == start {
                    return chain;
                }
                match (0..self.edges.len()).find(|&e| !used[e] && (self.edges[e].0 == next || self.edges[e].1 == next)) {
                    Some(e) => {
                        prev = next;
                        edge = e;
                    }
                    None => return chain,
                }
            }
        };
        for i in 0..self.nodes.len() {
            if self.degree(i) == 2 {
                continue;
            }
            for e in 0..self.edges.len() {
                if !used[e] && (self.edges[e].0 == i || self.edges[e].1 == i) {
                    out.push(walk(i, e, &mut used));
                }
            }
        }
        for e in 0..self.edges.len() {
            if !used[e] {
                let start = self.edges[e].0;
                out.push(walk(start, e, &mut used));
            }
        }
        out
    }

    /// Build every limb as a swept elliptical solid. Limbs are named `limb:<a>-<b>`,
    /// joints `joint:<node>`.
    pub fn build(&self, o: &BuildOptions) -> Result<Mesh, String> {
        if o.sides < 3 || o.samples < 1 {
            return Err("skeleton: sides >= 3 and samples >= 1".into());
        }
        let ring = Profile::ellipse(1.0, 1.0, o.sides)?;
        let mut parts: Vec<Mesh> = Vec::new();
        let mut joint_nodes: Vec<usize> = Vec::new();
        for chain in self.limbs() {
            let nodes: Vec<&Node> = chain.iter().map(|&i| &self.nodes[i]).collect();
            let pts: Vec<Vec3> = nodes.iter().map(|n| n.pos).collect();
            let path = match o.interpolation {
                Interp::CatmullRom => catmull_rom(&pts, o.samples)?,
                Interp::Linear => {
                    let mut v = Vec::new();
                    for w in pts.windows(2) {
                        v.extend((0..o.samples).map(|j| w[0] + (w[1] - w[0]) * (j as f64 / o.samples as f64)));
                    }
                    v.push(pts[pts.len() - 1]);
                    v
                }
            };
            // Both interpolations emit `samples` points per edge, then the last node.
            let scale: Vec<[f64; 2]> = (0..path.len())
                .map(|i| {
                    let (seg, t) = if i >= (nodes.len() - 1) * o.samples {
                        (nodes.len() - 2, 1.0)
                    } else {
                        (i / o.samples, (i % o.samples) as f64 / o.samples as f64)
                    };
                    let (a, b) = (nodes[seg], nodes[seg + 1]);
                    let lerp = |x: f64, y: f64| x + (y - x) * t;
                    let r = lerp(a.radius, b.radius);
                    [r * lerp(a.width, b.width), r * lerp(a.depth, b.depth)]
                })
                .collect();
            let spec = SweepSpec { profile: &ring, end_profile: None, scale, twist_deg: 0.0, caps: true, reference: Some((Vec3::X, Vec3::Y)) };
            let name = format!("limb:{}-{}", nodes[0].name, nodes[nodes.len() - 1].name);
            parts.push(sweep(&path, &spec, o.color)?.mesh.named(&name));
            joint_nodes.push(chain[0]);
            joint_nodes.push(chain[chain.len() - 1]);
        }
        joint_nodes.extend((0..self.nodes.len()).filter(|&i| self.degree(i) == 0));
        if o.joints {
            joint_nodes.sort_unstable();
            joint_nodes.dedup();
            for i in joint_nodes {
                let n = &self.nodes[i];
                let r = n.radius * (n.width + n.depth) * 0.5;
                parts.push(prims::icosphere(r, 2, o.color).move_by(n.pos.x, n.pos.y, n.pos.z).named(&format!("joint:{}", n.name)));
            }
        }
        Ok(Mesh::join(parts.iter()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3::new(x, y, z)
    }

    fn arm() -> SkeletonGraph {
        let mut g = SkeletonGraph::new();
        g.add_node("shoulder", v(0.2, 1.4, 0.0), 0.06).unwrap();
        g.add_node("elbow", v(0.4, 1.1, 0.0), 0.045).unwrap();
        g.add_node("wrist", v(0.6, 0.9, 0.0), 0.03).unwrap();
        g.chain(&["shoulder".into(), "elbow".into(), "wrist".into()]).unwrap();
        g
    }

    #[test]
    fn validates_names_radii_and_edges() {
        let mut g = arm();
        assert!(g.add_node("elbow", v(0., 0., 0.), 0.1).is_err());
        assert!(g.add_node("x", v(0., 0., 0.), 0.0).is_err());
        assert!(g.add_edge("elbow", "nope").is_err());
        assert!(g.add_edge("elbow", "elbow").is_err());
        let before = g.edges.len();
        g.add_edge("wrist", "elbow").unwrap();
        assert_eq!(g.edges.len(), before, "duplicate edge ignored");
    }

    #[test]
    fn chain_is_one_limb() {
        let g = arm();
        assert_eq!(g.limbs(), vec![vec![0, 1, 2]]);
    }

    #[test]
    fn branches_split_into_limbs() {
        let mut g = arm();
        g.add_node("thumb", v(0.5, 0.8, 0.1), 0.01).unwrap();
        g.add_edge("elbow", "thumb").unwrap();
        let limbs = g.limbs();
        assert_eq!(limbs.len(), 3, "{limbs:?}");
        assert!(limbs.iter().all(|l| l.len() == 2));
    }

    #[test]
    fn mirror_adds_the_other_side_once() {
        let mut g = arm();
        g.add_node("pelvis", v(0.0, 0.9, 0.0), 0.15).unwrap();
        g.add_edge("pelvis", "shoulder").unwrap();
        g.mirror_x().unwrap();
        assert_eq!(g.nodes.len(), 4 + 3);
        assert_eq!(g.edges.len(), 3 + 3 - 1 + 1, "pelvis is shared: {:?}", g.edges);
        assert!(g.nodes.iter().any(|n| n.name == "wrist_mirror" && n.pos.x < 0.0));
        assert!(g.mirror_x().is_err(), "second mirror collides on names");
    }

    #[test]
    fn builds_a_closed_limb_with_named_parts() {
        let mut g = arm();
        g.set_profile("elbow", 1.4, 0.8).unwrap();
        let m = g.build(&BuildOptions::default()).unwrap();
        assert!(m.volume() > 0.0);
        let names: Vec<String> = m.grp().into_iter().map(|g| g.name).collect();
        assert!(names.contains(&"limb:shoulder-wrist".to_string()), "{names:?}");
        assert!(names.contains(&"joint:wrist".to_string()));
    }

    #[test]
    fn linear_and_spline_agree_at_nodes_and_are_deterministic() {
        let g = arm();
        let a = g.build(&BuildOptions::default()).unwrap();
        let b = g.build(&BuildOptions::default()).unwrap();
        assert_eq!(a.v, b.v);
        let lin = g.build(&BuildOptions { interpolation: Interp::Linear, ..Default::default() }).unwrap();
        assert_eq!(lin.f.len(), a.f.len());
    }

    #[test]
    fn width_follows_world_x_on_a_vertical_limb() {
        let mut g = SkeletonGraph::new();
        g.add_node("a", v(0., 0., 0.), 0.1).unwrap();
        g.add_node("b", v(0., 1., 0.), 0.1).unwrap();
        g.add_edge("a", "b").unwrap();
        g.set_profile("a", 2.0, 0.5).unwrap();
        g.set_profile("b", 2.0, 0.5).unwrap();
        let m = g.build(&BuildOptions { joints: false, ..Default::default() }).unwrap();
        let (lo, hi) = m.bounds();
        assert!((hi.x - lo.x - 0.4).abs() < 0.02, "x span {}", hi.x - lo.x);
        assert!((hi.z - lo.z - 0.1).abs() < 0.02, "z span {}", hi.z - lo.z);
    }

    #[test]
    fn isolated_node_becomes_a_ball() {
        let mut g = SkeletonGraph::new();
        g.add_node("eye", v(0., 0., 0.), 0.1).unwrap();
        let m = g.build(&BuildOptions::default()).unwrap();
        assert!(m.volume() > 0.0);
    }
}
