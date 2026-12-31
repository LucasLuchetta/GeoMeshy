//! A skin and its clips as bytes, exact to the last bit, so a later run need not build them again.
use std::collections::BTreeSet;
use std::sync::Arc;

use super::{AnimationClip, Bone, Chain, Influence, Interpolation, Pose, Rig, Shape, Skin};
use crate::{Group, Mesh, Vec3};
use geomeshy_core::{Mat3, Transform};

/// `None` if a clip belongs to another rig than the skin.
pub fn write(skin: &Skin, clips: &[AnimationClip]) -> Option<Vec<u8>> {
    let mut o = Out(Vec::with_capacity(skin.mesh.v.len() * 64 + skin.mesh.f.len() * 36));
    let m = &*skin.mesh;
    o.list(&m.v, Out::point);
    o.list(&m.f, |o, f| f.iter().for_each(|i| o.0.extend(i.to_le_bytes())));
    o.list(&m.c, |o, c| o.numbers(c));
    o.text(&m.name);
    o.size(m.groups.is_some() as usize);
    o.list(m.groups.as_deref().unwrap_or_default(), |o, g| {
        o.text(&g.name);
        o.size(g.start);
        o.size(g.end);
    });
    for set in [&m.smooth, &m.metal, &m.glow, &m.painted] {
        o.size(set.len());
        set.iter().for_each(|s| o.text(s));
    }
    o.list(&skin.rig.bones, |o, b| {
        o.text(&b.name);
        o.size(b.parent.map_or(0, |p| p + 1));
        o.point(&b.origin);
        o.point(&b.tip);
    });
    o.list(&skin.weights, |o, w| {
        w.joints.iter().for_each(|j| o.0.extend(j.to_le_bytes()));
        o.numbers(&w.weights);
    });
    o.list(&skin.chains, |o, c| {
        o.text(&c.name);
        o.text(&c.from);
        o.list(&c.path, Out::point);
        o.numbers(&[c.stiff, c.drag, c.hang, c.wind]);
    });
    o.list(&skin.shapes, |o, s| {
        o.text(&s.name);
        o.list(&s.moves, |o, (i, d)| {
            o.0.extend(i.to_le_bytes());
            o.point(d);
        });
    });
    o.size(clips.len());
    for c in clips {
        if c.rig != *skin.rig || c.keys.iter().any(|k| k.1.rig != c.rig) {
            return None;
        }
        o.text(&c.name);
        o.numbers(&[c.duration]);
        o.size((c.interpolation == Interpolation::Step) as usize);
        o.list(&c.keys, |o, (t, p)| {
            o.numbers(&[*t]);
            o.list(&p.local, |o, t| {
                t.linear.0.iter().for_each(|r| o.numbers(r));
                o.point(&t.translation);
            });
            o.size(p.shapes.len());
            for (name, k) in &p.shapes {
                o.text(name);
                o.numbers(&[*k]);
            }
        });
    }
    let sum = checksum(&o.0);
    o.0.extend(sum.to_le_bytes());
    Some(o.0)
}

/// What [`write`] saved; `None` if the bytes are damaged.
pub fn read(bytes: &[u8]) -> Option<(Skin, Vec<AnimationClip>)> {
    let (data, sum) = bytes.split_at(bytes.len().checked_sub(8)?);
    if checksum(data).to_le_bytes() != sum {
        return None;
    }
    let mut i = In(data);
    let v = i.list(24, In::point)?;
    let f = i.list(12, |i| Some([i.index()?, i.index()?, i.index()?]))?;
    let c = i.list(24, In::numbers)?;
    let name = i.text()?;
    let grouped = i.size()? == 1;
    let groups = i.list(24, |i| Some(Group { name: i.text()?, start: i.size()?, end: i.size()? }))?;
    let mut sets = [(); 4].map(|_| BTreeSet::new());
    for s in &mut sets {
        *s = i.list(8, In::text)?.into_iter().collect();
    }
    let [smooth, metal, glow, painted] = sets;
    let bones = i.list(64, |i| {
        Some(Bone { name: i.text()?, parent: i.size()?.checked_sub(1), origin: i.point()?, tip: i.point()? })
    })?;
    let weights = i.list(40, |i| {
        let mut joints = [0; 4];
        for j in &mut joints {
            *j = u16::from_le_bytes(i.take()?);
        }
        Some(Influence { joints, weights: i.numbers()? })
    })?;
    let chains = i.list(56, |i| {
        let (name, from, path) = (i.text()?, i.text()?, i.list(24, In::point)?);
        let [stiff, drag, hang, wind] = i.numbers()?;
        Some(Chain { name, from, path, stiff, drag, hang, wind })
    })?;
    let shapes = i.list(16, |i| Some(Shape { name: i.text()?, moves: i.list(28, |i| Some((i.index()?, i.point()?)))? }))?;
    let fits = c.len() == f.len()
        && weights.len() == v.len()
        && f.iter().flatten().chain(shapes.iter().flat_map(|s| s.moves.iter().map(|m| &m.0))).all(|&k| (k as usize) < v.len())
        && groups.iter().all(|g| g.start <= g.end && g.end <= f.len())
        // Parents come before their children.
        && bones.iter().enumerate().all(|(k, b)| b.parent.map_or(true, |p| p < k))
        && weights.iter().flat_map(|w| w.joints).all(|j| (j as usize) < bones.len());
    if !fits {
        return None;
    }
    let rig = Rig { bones };
    let clips = i.list(32, |i| {
        let (name, [duration]) = (i.text()?, i.numbers()?);
        let interpolation = if i.size()? == 1 { Interpolation::Step } else { Interpolation::Linear };
        let keys = i.list(24, |i| {
            let [t] = i.numbers()?;
            let local = i.list(96, |i| {
                Some(Transform { linear: Mat3([i.numbers()?, i.numbers()?, i.numbers()?]), translation: i.point()? })
            })?;
            let shapes = i.list(16, |i| {
                let (name, [k]) = (i.text()?, i.numbers()?);
                Some((name, k))
            })?;
            (local.len() == rig.bones.len()).then(|| (t, Pose { rig: rig.clone(), local, shapes: shapes.into_iter().collect() }))
        })?;
        Some(AnimationClip { name, rig: rig.clone(), duration, interpolation, keys })
    })?;
    let mesh = Mesh { v, f, c, name, groups: grouped.then_some(groups), smooth, metal, glow, painted };
    let skin = Skin { mesh: Arc::new(mesh), rig: Arc::new(rig), weights: Arc::new(weights), chains: Arc::new(chains), shapes: Arc::new(shapes) };
    i.0.is_empty().then_some((skin, clips))
}

/// Finds files that were cut or damaged, not tampered with.
fn checksum(data: &[u8]) -> u64 {
    data.chunks(8).fold(data.len() as u64, |h, c| {
        let mut w = [0; 8];
        w[..c.len()].copy_from_slice(c);
        (h ^ u64::from_le_bytes(w)).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29)
    })
}

struct Out(Vec<u8>);
impl Out {
    fn size(&mut self, n: usize) {
        self.0.extend((n as u64).to_le_bytes());
    }
    fn numbers(&mut self, list: &[f64]) {
        list.iter().for_each(|x| self.0.extend(x.to_le_bytes()));
    }
    fn point(&mut self, p: &Vec3) {
        self.numbers(&p.to_array());
    }
    fn text(&mut self, s: &str) {
        self.size(s.len());
        self.0.extend(s.as_bytes());
    }
    fn list<T>(&mut self, list: &[T], each: impl Fn(&mut Self, &T)) {
        self.size(list.len());
        list.iter().for_each(|x| each(self, x));
    }
}

struct In<'a>(&'a [u8]);
impl In<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (a, b) = self.0.split_at_checked(N)?;
        self.0 = b;
        a.try_into().ok()
    }
    fn size(&mut self) -> Option<usize> {
        self.take().map(u64::from_le_bytes)?.try_into().ok()
    }
    fn index(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
    fn numbers<const N: usize>(&mut self) -> Option<[f64; N]> {
        let mut out = [0.0; N];
        for x in &mut out {
            *x = f64::from_le_bytes(self.take()?);
        }
        Some(out)
    }
    fn point(&mut self) -> Option<Vec3> {
        self.numbers().map(|[x, y, z]| Vec3::new(x, y, z))
    }
    fn text(&mut self) -> Option<String> {
        let n = self.size()?;
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        String::from_utf8(a.to_vec()).ok()
    }
    /// `least` is the smallest size of an item: a wrong length must not reserve memory.
    fn list<T>(&mut self, least: usize, each: impl Fn(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let n = self.size()?;
        if n > self.0.len() / least {
            return None;
        }
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(each(self)?);
        }
        Some(out)
    }
}
