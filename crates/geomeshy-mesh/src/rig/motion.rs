//! Clips from a description of each moment: turned bones, planted feet, and loose parts
//! (hair, capes, flames) that lag behind on springs.
use super::hand::{spin_around, Hand, FINGERS};
use super::{AnimationClip, Interpolation, Pose, Rig, Skin};
use crate::Vec3;
use geomeshy_core::{Axis, Mat3, Transform};
use std::collections::BTreeMap;

/// A row of bones, `name_1` to `name_n`, that swings from its parent bone.
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    pub name: String,
    pub from: String,
    /// Joints at rest, from the root to the free end.
    pub path: Vec<Vec3>,
    /// Pull back to the rest shape, per second squared. Hair 200, cloth 40.
    pub stiff: f64,
    /// Loss of speed per second.
    pub drag: f64,
    /// 0 turns with the parent, 1 keeps hanging as it did at rest.
    pub hang: f64,
    /// Share of the wind it takes.
    pub wind: f64,
}

/// A foot on the ground: how far it moved from rest and how it is turned, in degrees.
/// Pitch lifts the heel around the ball of the foot.
#[derive(Clone, Copy, Debug, Default)]
pub struct Foot {
    pub shift: Vec3,
    pub pitch: f64,
    pub yaw: f64,
}

/// What a performer does at one moment.
#[derive(Clone, Debug, Default)]
pub struct Moment {
    /// Degrees around X, Y and Z of the rest pose, relative to the parent bone.
    pub turn: BTreeMap<String, Vec3>,
    /// Direction a bone points to, from the root's view, by the shortest way after `turn`.
    pub aim: BTreeMap<String, Vec3>,
    /// Moves in meters, of bones or of whole chains.
    pub shift: BTreeMap<String, Vec3>,
    pub feet: [Option<Foot>; 2],
    /// Left and right, from the root's view; replaces what `aim` says about them.
    pub hands: [Option<Hand>; 2],
    /// Shapes of the skin, such as a blink, 0 to 1.
    pub face: BTreeMap<String, f64>,
    /// Meters per second squared.
    pub wind: Vec3,
}

fn turned(v: Vec3) -> Mat3 {
    Mat3::rotation(Axis::Y, v.y).mul_mat(&Mat3::rotation(Axis::X, v.x)).mul_mat(&Mat3::rotation(Axis::Z, v.z))
}
fn back(m: &Mat3) -> Mat3 {
    Mat3(std::array::from_fn(|i| std::array::from_fn(|j| m.0[j][i])))
}
fn mix(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    a + (b - a) * t
}
/// Smallest rotation that takes one direction to another.
fn swing(a: Vec3, b: Vec3) -> Mat3 {
    let (a, b) = (a.normalize(), b.normalize());
    let axis = a.cross(b);
    let angle = axis.length().atan2(a.dot(b)).to_degrees();
    if axis.length() < 1e-9 { Mat3::IDENTITY } else { super::rotation(axis, angle).unwrap_or(Mat3::IDENTITY) }
}
fn to_segment(p: Vec3, a: Vec3, b: Vec3) -> Vec3 {
    let e = b - a;
    p - a - e * ((p - a).dot(e) / e.dot(e).max(1e-12)).clamp(0.0, 1.0)
}

impl Chain {
    /// Bones and weights of a point near the chain, by its place along the path.
    pub fn weights(&self, rig: &Rig, p: Vec3) -> Result<(f64, Vec<(usize, f64)>), String> {
        let mut best = (f64::MAX, 0.0);
        for (i, w) in self.path.windows(2).enumerate() {
            let e = w[1] - w[0];
            let t = (p - w[0]).dot(e) / e.dot(e).max(1e-12);
            let d = (p - w[0] - e * t.clamp(0.0, 1.0)).length();
            if d < best.0 - 1e-12 {
                // Before the first joint the parent takes over.
                best = (d, i as f64 + t.clamp(if i == 0 { -0.5 } else { 0.0 }, 1.0));
            }
        }
        // Links blend over their ends; the first one blends with the parent.
        let bone = |k: usize| if k == 0 { rig.index(&self.from) } else { rig.index(&format!("{}_{k}", self.name)) };
        let x = best.1 + 0.5;
        let k = (x.floor() as usize).min(self.path.len() - 1);
        let t = if k == self.path.len() - 1 { 0.0 } else { x - x.floor() };
        Ok((best.0, vec![(bone(k)?, 1.0 - t), (bone((k + 1).min(self.path.len() - 1))?, t)]))
    }
}

impl Rig {
    pub fn add_chain(&mut self, c: &Chain) -> Result<(), String> {
        if !(2..=16).contains(&c.path.len()) {
            return Err(format!("chain {}: the path needs 2 to 16 points", c.name));
        }
        let ok = [c.stiff, c.drag, c.wind].iter().all(|x| (0.0..=2000.0).contains(x)) && (0.0..=1.0).contains(&c.hang);
        if !ok {
            return Err(format!("chain {}: stiff, drag and wind go from 0 to 2000 and hang from 0 to 1", c.name));
        }
        let mut parent = c.from.clone();
        for (i, w) in c.path.windows(2).enumerate() {
            let name = format!("{}_{}", c.name, i + 1);
            self.add(&name, Some(&parent), w[0], w[1])?;
            parent = name;
        }
        Ok(())
    }
}

impl Pose {
    fn carry(&self, world: &[Transform], i: usize) -> Transform {
        self.rig.bones[i].parent.map_or(Transform::IDENTITY, |p| world[p])
    }
    fn set_world(&mut self, world: &[Transform], i: usize, r: Mat3) {
        self.local[i].linear = back(&self.carry(world, i).linear).mul_mat(&r);
    }

    /// Puts an ankle where `foot` says, with the knee toward the front of the root.
    fn plant(&mut self, side: &str, foot: Foot) -> Result<(), String> {
        let bones = self.rig.bones.clone();
        let find = |n: &str| self.rig.index(&format!("{n}_{side}"));
        let (thigh, calf, ankle, ball) = (find("thigh")?, find("calf")?, find("foot")?, find("ball")?);
        let base = self.world()[0];
        let sole = turned(Vec3::new(foot.pitch, foot.yaw, 0.0));
        // The heel rises around the ball of the foot.
        let arm = bones[ankle].origin - bones[ball].origin;
        let yaw = turned(Vec3::new(0.0, foot.yaw, 0.0));
        let ground = bones[ankle].origin - yaw.mul_vec(arm) + foot.shift;
        let target = base.linear.mul_vec(ground + sole.mul_vec(arm) - bones[0].origin) + base.translation;
        let hip = self.world()[thigh].translation;
        let (upper, lower) = (bones[calf].origin - bones[thigh].origin, bones[ankle].origin - bones[calf].origin);
        let (a, b) = (upper.length(), lower.length());
        let dir = (target - hip).normalize();
        let d = (target - hip).length().clamp((a - b).abs() + 1e-4, (a + b) * 0.9998);
        let front = base.linear.mul_vec(yaw.mul_vec(Vec3::Z));
        let front = (front - dir * front.dot(dir)).normalize();
        let x = (a * a - b * b + d * d) / (2.0 * d);
        let knee = hip + dir * x + front * (a * a - x * x).max(0.0).sqrt();
        let end = hip + dir * d;
        for (i, rest, to) in [(thigh, upper, knee - hip), (calf, lower, end - knee)] {
            let w = self.world();
            let r = self.carry(&w, i).linear;
            self.set_world(&w, i, swing(r.mul_vec(rest), to).mul_mat(&r));
        }
        let w = self.world();
        self.set_world(&w, ankle, base.linear.mul_mat(&sole));
        Ok(())
    }
}

impl Pose {
    /// Turns a hand and its fingers; the forearm takes half of the roll, as a real one does.
    fn show(&mut self, side: &str, hand: &Hand) -> Result<(), String> {
        let bones = self.rig.bones.clone();
        let find = |n: &str| self.rig.index(&format!("{n}_{side}"));
        let (wrist, fore) = (find("hand")?, find("lowerarm")?);
        let mut ids = [[0; 3]; 5];
        for (f, row) in FINGERS.iter().zip(&mut ids) {
            for (k, id) in row.iter_mut().enumerate() {
                *id = find(&format!("{f}_0{}", k + 1))?;
            }
        }
        let joints = ids.map(|r| [bones[r[0]].origin, bones[r[1]].origin, bones[r[2]].origin, bones[r[2]].tip]);
        let p = hand.solve(side == "l", bones[wrist].origin, &joints)?;
        let w = self.world();
        let turn = w[0].linear.mul_mat(&p.turn);
        let r = w[fore].linear;
        let axis = r.mul_vec(bones[fore].tip - bones[fore].origin);
        let roll = super::rotation(axis, 0.5 * spin_around(axis, &turn.mul_mat(&back(&r))))?;
        self.set_world(&w, fore, roll.mul_mat(&r));
        let w = self.world();
        self.set_world(&w, wrist, turn);
        for (row, dirs) in ids.iter().zip(&p.bones) {
            for (&i, d) in row.iter().zip(dirs) {
                let w = self.world();
                let r = self.carry(&w, i).linear;
                self.set_world(&w, i, swing(r.mul_vec(bones[i].tip - bones[i].origin), w[0].linear.mul_vec(*d)).mul_mat(&r));
            }
        }
        Ok(())
    }
}

/// Body parts that loose chains rest on: bone prefix and radius in meters.
const SOLID: [(&str, f64); 5] = [("pelvis", 0.11), ("spine", 0.11), ("thigh", 0.09), ("calf", 0.065), ("upperarm", 0.05)];

struct Swing<'a> {
    chain: &'a Chain,
    parent: usize,
    bones: Vec<usize>,
    now: Vec<Vec3>,
    old: Vec<Vec3>,
    /// Solid bones with the radius that leaves the rest pose alone, per joint.
    solid: Vec<Vec<(usize, f64)>>,
    phase: f64,
}

impl Skin {
    /// Bake a performance: `act` tells what happens at each second. Loose chains are simulated
    /// after settling on the first moment, so a clip never starts with a jerk.
    pub fn perform(
        &self,
        name: &str,
        seconds: f64,
        fps: f64,
        mut act: impl FnMut(f64) -> Result<Moment, String>,
    ) -> Result<AnimationClip, String> {
        if !(seconds > 0.0 && seconds <= 60.0 && (1.0..=120.0).contains(&fps)) {
            return Err("perform: up to 60 seconds, 1 to 120 frames per second".into());
        }
        let rig = self.rig();
        let bones = rig.bones();
        let mut clip = AnimationClip::new(name, rig, seconds, Interpolation::Linear)?;
        let mut loose = Vec::new();
        for (n, c) in self.chains.iter().enumerate() {
            let solid = c.path.iter().map(|&p| {
                bones.iter().enumerate().filter_map(|(i, b)| {
                    let r = SOLID.iter().find(|s| b.name.starts_with(s.0))?.1;
                    let r = r.min(to_segment(p, b.origin, b.tip).length() - 0.004);
                    (r > 0.01).then_some((i, r))
                }).collect()
            }).collect();
            loose.push(Swing {
                chain: c,
                parent: rig.index(&c.from)?,
                bones: (1..c.path.len()).map(|i| rig.index(&format!("{}_{i}", c.name))).collect::<Result<_, _>>()?,
                now: Vec::new(),
                old: Vec::new(),
                solid,
                phase: n as f64 * 2.4,
            });
        }
        let frames = (seconds * fps).round().max(1.0) as usize;
        let pose_at = |m: &Moment| -> Result<Pose, String> {
            let mut p = rig.pose()?;
            for (bone, v) in &m.turn {
                p.local[rig.index(bone)?].linear = turned(*v);
            }
            for (name, &k) in &m.face {
                if !self.shapes.iter().any(|s| s.name == *name) {
                    let names: Vec<_> = self.shapes.iter().map(|s| s.name.as_str()).collect();
                    return Err(format!("perform: no shape named \"{name}\"; the puppet has: {}", names.join(", ")));
                }
                p.set_shape(name, k)?;
            }
            for (bone, v) in &m.shift {
                if !self.chains.iter().any(|c| c.name == *bone) {
                    p.translate(bone, *v)?;
                }
            }
            // Parents come before their children, so each aim starts from where its parent ended.
            let mut aims = m.aim.iter().map(|(b, d)| Ok((rig.index(b)?, *d))).collect::<Result<Vec<_>, String>>()?;
            aims.sort_by_key(|a| a.0);
            for (i, d) in aims {
                if d.length() < 1e-9 {
                    return Err(format!("perform: {} aims nowhere", bones[i].name));
                }
                let w = p.world();
                let r = w[i].linear;
                p.set_world(&w, i, swing(r.mul_vec(bones[i].tip - bones[i].origin), w[0].linear.mul_vec(d)).mul_mat(&r));
            }
            for (hand, side) in m.hands.iter().zip(["l", "r"]) {
                if let Some(h) = hand {
                    p.show(side, h)?;
                }
            }
            for (foot, side) in m.feet.iter().zip(["l", "r"]) {
                if let Some(f) = foot {
                    p.plant(side, *f)?;
                }
            }
            Ok(p)
        };
        const STEPS: usize = 6;
        let dt = 1.0 / fps / STEPS as f64;
        let first = act(0.0)?;
        let mut last = (first.clone(), pose_at(&first)?.world());
        let settle = (1.5 * fps) as i64;
        for f in -settle..=frames as i64 {
            let t = f.max(0) as f64 / fps;
            let moment = if f <= 0 { first.clone() } else { act(t.min(seconds))? };
            let mut pose = pose_at(&moment)?;
            let world = pose.world();
            for s in &mut loose {
                for k in 1..=STEPS {
                    let u = k as f64 / STEPS as f64;
                    s.step(rig, (&last.0, &last.1), (&moment, &world), u, dt, f as f64 / fps + u / fps);
                }
            }
            if f >= 0 {
                for s in &loose {
                    let mut w = pose.world();
                    let moved = moment.shift.get(&s.chain.name).copied().unwrap_or(Vec3::ZERO);
                    pose.local[s.bones[0]].translation = moved;
                    let mut r = w[s.parent].linear;
                    for (i, &b) in s.bones.iter().enumerate() {
                        r = swing(r.mul_vec(s.chain.path[i + 1] - s.chain.path[i]), s.now[i + 1] - s.now[i]).mul_mat(&r);
                        pose.set_world(&w, b, r);
                        w = pose.world();
                    }
                }
                clip.keyframe((f as f64 / fps).min(seconds), &pose)?;
            }
            last = (moment, world);
        }
        Ok(clip)
    }
}

impl Swing<'_> {
    fn step(&mut self, rig: &Rig, a: (&Moment, &[Transform]), b: (&Moment, &[Transform]), u: f64, dt: f64, t: f64) {
        let c = self.chain;
        let bones = rig.bones();
        let at = |i: usize, p: Vec3| mix(a.1[i].apply(p - bones[i].origin), b.1[i].apply(p - bones[i].origin), u);
        let moved = |m: &Moment| m.shift.get(&c.name).copied().unwrap_or(Vec3::ZERO);
        let anchor = at(self.parent, c.path[0] + mix(moved(a.0), moved(b.0), u));
        if self.now.is_empty() {
            self.now = c.path.iter().map(|p| at(self.parent, *p + moved(b.0))).collect();
            self.old = self.now.clone();
        }
        // A cut in the performance carries the chain along instead of whipping it.
        let jump = anchor - self.now[0];
        if jump.length() > 0.25 {
            for p in self.now.iter_mut().chain(&mut self.old) {
                *p += jump;
            }
        }
        self.now[0] = anchor;
        self.old[0] = anchor;
        let wind = mix(a.0.wind, b.0.wind, u);
        let heading = b.1[0].linear;
        for i in 1..self.now.len() {
            let rest = c.path[i] - c.path[i - 1];
            let hung = heading.mul_vec(rest);
            let stuck = b.1[self.parent].linear.mul_vec(rest);
            let goal = self.now[i - 1] + mix(stuck, hung, c.hang).normalize() * rest.length();
            let q = self.phase + i as f64 * 0.7;
            let gust = 0.55 + 0.45 * (t * 2.3 - q).sin() + 0.35 * (t * 5.1 - 1.7 * q).sin();
            let side = heading.mul_vec(Vec3::new((t * 3.1 - q).sin(), 0.3 * (t * 4.3 - q).cos(), (t * 2.7 + q).cos())) * (0.35 * wind.length());
            let push = (wind * gust + side) * c.wind;
            let p = self.now[i];
            let speed = (p - self.old[i]) * (1.0 - c.drag * dt).max(0.0);
            let mut next = p + speed + ((goal - p) * c.stiff + push) * (dt * dt);
            next = self.now[i - 1] + (next - self.now[i - 1]).normalize() * rest.length();
            for &(k, r) in &self.solid[i] {
                let (o, e) = (b.1[k].translation, b.1[k].apply(bones[k].tip - bones[k].origin));
                let d = to_segment(next, o, e);
                if d.length() < r {
                    next += d.normalize() * (r - d.length());
                }
            }
            self.old[i] = p;
            self.now[i] = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims;
    use crate::rig::Influence;

    fn legs() -> Rig {
        let mut r = Rig::new();
        r.add("root", None, Vec3::ZERO, Vec3::Y * 0.1).unwrap();
        r.add("pelvis", Some("root"), Vec3::Y * 0.9, Vec3::Y).unwrap();
        for (s, x) in [("l", 0.1), ("r", -0.1)] {
            let p = |y, z| Vec3::new(x, y, z);
            r.add(&format!("thigh_{s}"), Some("pelvis"), p(0.88, 0.0), p(0.48, 0.02)).unwrap();
            r.add(&format!("calf_{s}"), Some(&format!("thigh_{s}")), p(0.48, 0.02), p(0.08, 0.0)).unwrap();
            r.add(&format!("foot_{s}"), Some(&format!("calf_{s}")), p(0.08, 0.0), p(0.02, 0.12)).unwrap();
            r.add(&format!("ball_{s}"), Some(&format!("foot_{s}")), p(0.02, 0.12), p(0.02, 0.17)).unwrap();
        }
        r
    }

    #[test]
    fn planted_feet_stay_while_the_hips_move() {
        let mut p = legs().pose().unwrap();
        p.translate("pelvis", Vec3::new(0.05, -0.04, 0.02)).unwrap();
        p.plant("l", Foot::default()).unwrap();
        p.plant("r", Foot { shift: Vec3::new(0.0, 0.0, 0.1), pitch: 30.0, yaw: 0.0 }).unwrap();
        assert!((p.joint_position("foot_l").unwrap() - Vec3::new(0.1, 0.08, 0.0)).length() < 1e-9);
        // A lifted heel turns around the ball, which stays on the ground.
        assert!((p.joint_position("ball_r").unwrap() - Vec3::new(-0.1, 0.02, 0.22)).length() < 1e-9);
        assert!(p.joint_position("foot_r").unwrap().y > 0.1);
        // Knees bend to the front.
        assert!(p.joint_position("calf_l").unwrap().z > 0.05);
    }

    #[test]
    fn chains_lag_and_settle() {
        let mut rig = legs();
        let path: Vec<Vec3> = (0..5).map(|i| Vec3::new(0.0, 0.9 - 0.1 * i as f64, -0.3)).collect();
        let c = Chain { name: "tail".into(), from: "pelvis".into(), path, stiff: 60.0, drag: 3.0, hang: 1.0, wind: 1.0 };
        rig.add_chain(&c).unwrap();
        let m = prims::box_(0.02, 0.4, 0.02, [0.5; 3]).move_by(0.0, 0.7, -0.3);
        let w: Vec<_> = m.v.iter().map(|p| Influence::normalized(c.weights(&rig, *p).unwrap().1, rig.bones().len()).unwrap()).collect();
        let skin = Skin::new(&m, &rig, &w).unwrap().with_chains(vec![c]);
        let clip = skin.perform("slide", 4.0, 24.0, |t| {
            let mut m = Moment::default();
            m.shift.insert("pelvis".into(), Vec3::X * (t * 0.4).min(0.2));
            Ok(m)
        }).unwrap();
        let tip = |t: f64| clip.sample(t, false).unwrap().tip_position("tail_4").unwrap();
        assert!((tip(0.0) - Vec3::new(0.0, 0.5, -0.3)).length() < 1e-6, "{:?}", tip(0.0));
        assert!(tip(0.25).x < 0.07, "the end lags: {:?}", tip(0.25));
        assert!((tip(4.0) - Vec3::new(0.2, 0.5, -0.3)).length() < 0.01, "{:?}", tip(4.0));
        // Links keep their length.
        let p = clip.sample(0.5, false).unwrap();
        for i in 1..4 {
            let d = p.joint_position(&format!("tail_{}", i + 1)).unwrap() - p.joint_position(&format!("tail_{i}")).unwrap();
            assert!((d.length() - 0.1).abs() < 1e-6);
        }
    }
}
