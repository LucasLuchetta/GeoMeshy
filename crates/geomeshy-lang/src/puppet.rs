//! Dressed characters that move: objects bound to a body, and clips that act.
use crate::api::{num, pt};
use crate::{asset, to_json};
use geomeshy_human::Human;
use geomeshy_mesh::rig::hand::Hand;
use geomeshy_mesh::rig::{AnimationClip, Chain, Foot, Influence, Moment, Shape, Skin};
use rhai::{Array, Dynamic, Engine, EvalAltResult, FnPtr, Map, NativeCallContext};
use std::collections::BTreeMap;

type Res<T> = Result<T, Box<EvalAltResult>>;

fn map(v: &Dynamic, what: &str) -> Res<Map> {
    v.clone().try_cast::<Map>().ok_or_else(|| format!("{what} must be a map").into())
}
fn unknown(what: &str, k: &str, keys: &str) -> Box<EvalAltResult> {
    format!("{what}: unknown option \"{k}\"; use {keys}").into()
}

fn chain(v: &Dynamic) -> Res<Chain> {
    let mut c = Chain { name: String::new(), from: String::new(), path: Vec::new(), stiff: 60.0, drag: 3.0, hang: 0.5, wind: 1.0 };
    for (k, v) in &map(v, "puppet: a chain")? {
        match k.as_str() {
            "name" => c.name = v.clone().into_string()?,
            "from" => c.from = v.clone().into_string()?,
            "path" => c.path = v.read_lock::<Array>().ok_or("puppet: chain path must be a list of points")?.iter().map(pt).collect::<Res<_>>()?,
            "stiff" => c.stiff = num(v)?,
            "drag" => c.drag = num(v)?,
            "hang" => c.hang = num(v)?,
            "wind" => c.wind = num(v)?,
            other => return Err(unknown("puppet chain", other, "name, from, path, stiff, drag, hang or wind")),
        }
    }
    if c.name.is_empty() || c.from.is_empty() {
        return Err("puppet: a chain needs name, from and path".into());
    }
    Ok(c)
}

/// Neighbors on one surface may not belong to different bones at once: between the thighs, under the
/// arm or between two locks the closest bone changes from one point to the next, and the surface would
/// tear open there. Such steps spread until a full change of bones takes `SPAN` meters.
fn soften(mesh: &geomeshy_mesh::Mesh, weights: &mut [Vec<(usize, f64)>], rigid: &[bool]) {
    const SPAN: f64 = 0.07;
    let mut ids = std::collections::HashMap::new();
    let mut first = Vec::new();
    // Points at one place are one point, or seams would open.
    let weld: Vec<usize> = mesh.v.iter().enumerate().map(|(i, p)| {
        *ids.entry(([p.x, p.y, p.z].map(|x| (x * 1e5).round() as i64), rigid[i])).or_insert_with(|| { first.push(i); first.len() - 1 })
    }).collect();
    let tidy = |w: &[(usize, f64)]| {
        let sum: f64 = w.iter().map(|x| x.1).sum();
        let mut m = BTreeMap::new();
        w.iter().for_each(|x| *m.entry(x.0).or_insert(0.0) += x.1 / sum.max(1e-300));
        m.into_iter().collect::<Vec<(usize, f64)>>()
    };
    let mut w: Vec<_> = first.iter().map(|&i| tidy(&weights[i])).collect();
    let mut edges: Vec<(usize, usize)> = mesh.f.iter().flat_map(|f| [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])])
        .map(|(a, b)| (weld[a as usize], weld[b as usize])).filter(|(a, b)| a != b && !rigid[first[*a]]).map(|(a, b)| (a.min(b), a.max(b))).collect();
    edges.sort_unstable();
    edges.dedup();
    let apart = |a: &[(usize, f64)], b: &[(usize, f64)]| {
        let (mut i, mut j, mut sum) = (0, 0, 0.0);
        while i < a.len() || j < b.len() {
            let (x, y) = (a.get(i).map_or(usize::MAX, |x| x.0), b.get(j).map_or(usize::MAX, |x| x.0));
            if x == y { sum += (a[i].1 - b[j].1).abs(); i += 1; j += 1; } else if x < y { sum += a[i].1; i += 1; } else { sum += b[j].1; j += 1; }
        }
        sum
    };
    let mut around = vec![Vec::new(); w.len()];
    edges.iter().for_each(|&(a, b)| { around[a].push(b); around[b].push(a); });
    let at = |i: usize| mesh.v[first[i]];
    let mut check: Vec<usize> = (0..w.len()).collect();
    let mut touched = vec![false; w.len()];
    for _ in 0..160 {
        let mut next = Vec::new();
        for &i in &check {
            let steep: Vec<usize> = around[i].iter().copied().filter(|&j| apart(&w[i], &w[j]) > 2.0 * (at(i) - at(j)).length().max(0.002) / SPAN).collect();
            if !steep.is_empty() {
                let k = 0.5 / steep.len() as f64;
                let mut sum: Vec<_> = w[i].iter().map(|x| (x.0, x.1 * 0.5)).collect();
                steep.iter().for_each(|&j| sum.extend(w[j].iter().map(|x| (x.0, x.1 * k))));
                let mut sum = tidy(&sum);
                sum.retain(|x| x.1 > 1e-3);
                next.push((i, sum));
            }
        }
        if next.is_empty() {
            break;
        }
        let mut again = std::collections::BTreeSet::new();
        for (i, n) in next {
            again.insert(i);
            again.extend(&around[i]);
            w[i] = n;
            touched[i] = true;
        }
        check = again.into_iter().collect();
    }
    for (i, &k) in weld.iter().enumerate() {
        if touched[k] {
            weights[i] = w[k].clone();
        }
    }
}

fn puppet(h: &Human, list: Dynamic, options: Map) -> Res<Skin> {
    let (mut hold, mut free, mut loose, mut on) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new(), BTreeMap::<String, Vec<String>>::new());
    let mut shapes = Vec::new();
    let (mut lift, mut materials) = (geomeshy_core::Vec3::ZERO, None);
    for (k, v) in &options {
        match k.as_str() {
            "lift" => lift = pt(v)?,
            "materials" => materials = Some(to_json(v)?),
            "hold" => for (o, bone) in map(v, "puppet: hold")? {
                hold.insert(o.to_string(), bone.into_string()?);
            },
            "on" => for (o, names) in map(v, "puppet: on")? {
                let names = names.read_lock::<Array>().ok_or("puppet: on needs lists of bone names")?.iter().map(|n| Ok(n.clone().into_string()?)).collect::<Res<_>>()?;
                on.insert(o.to_string(), names);
            },
            "free" => for (o, p) in map(v, "puppet: free")? {
                free.insert(o.to_string(), pt(&p)?);
            },
            "loose" => for (o, c) in map(v, "puppet: loose")? {
                let c = c.read_lock::<Array>().ok_or("puppet: loose parts need a list of chains")?.iter().map(chain).collect::<Res<Vec<_>>>()?;
                loose.insert(o.to_string(), c);
            },
            "shapes" => for (name, o) in map(v, "puppet: shapes")? {
                let o = asset::objects(&o).ok_or("puppet: a shape is a list of objects, built again in that state")??;
                shapes.push((name.to_string(), o));
            },
            other => return Err(unknown("puppet", other, "materials, lift, hold, on, free, loose or shapes")),
        }
    }
    let objects = asset::objects(&list).ok_or("puppet: give a list of objects")??;
    let names: Vec<String> = objects.iter().map(|o| o.name.clone()).collect();
    if let Some(k) = hold.keys().chain(free.keys()).chain(loose.keys()).chain(on.keys()).find(|k| !names.contains(k)) {
        return Err(format!("puppet: no object named \"{k}\"; objects: {}", names.join(", ")).into());
    }
    let mut changed = Vec::new();
    for (shape, list) in shapes {
        for o in list {
            let k = names.iter().position(|n| *n == o.name).ok_or_else(|| format!("puppet: shape \"{shape}\" has an object \"{}\" that is not in the list", o.name))?;
            let rest = &objects[k];
            // A face that closes, as an eyelid does, may come out turned: only its corners count.
            let same = |a: &[u32], b: &[u32]| a == b || { let (mut a, mut b) = (a.to_vec(), b.to_vec()); a.sort_unstable(); b.sort_unstable(); a == b };
            if rest.v.len() != o.v.len() || rest.f.len() != o.f.len() || rest.f.iter().zip(&o.f).any(|(a, b)| !same(&a.v, &b.v)) {
                return Err(format!("puppet: shape \"{shape}\" must build \"{}\" from the same points and faces; move them, do not add or drop any", o.name).into());
            }
            let moves: Vec<_> = rest.v.iter().zip(&o.v).map(|(a, b)| *b - *a).collect();
            changed.push((shape.clone(), k, moves));
        }
    }
    let (mesh, source) = asset::finish(objects, materials.as_ref())?.shaded_with_source();
    let mut shapes: Vec<Shape> = Vec::new();
    for (name, k, moves) in changed {
        let list = source.iter().enumerate().filter(|(_, s)| s.0 == k).map(|(i, s)| (i as u32, moves[s.1 as usize])).filter(|m| m.1.length() > 1e-7);
        match shapes.iter_mut().find(|s| s.name == name) {
            Some(s) => s.moves.extend(list),
            None => shapes.push(Shape { name, moves: list.collect() }),
        }
    }
    let mut rig = h.posed_rig(lift)?;
    for (name, p) in &free {
        rig.add(name, Some("root"), *p, *p + geomeshy_core::Vec3::Y * 0.1)?;
    }
    for c in loose.values().flatten() {
        rig.add_chain(c)?;
    }
    let count = rig.bones().len();
    let mut weights: Vec<Vec<(usize, f64)>> = vec![Vec::new(); mesh.v.len()];
    let mut rigid = vec![false; mesh.v.len()];
    let mut skin_points: BTreeMap<&[String], Vec<usize>> = BTreeMap::new();
    for g in mesh.grp() {
        let object = g.name.split('/').next().unwrap_or_default();
        let fixed = match (hold.get(object), free.contains_key(object)) {
            (Some(b), _) => Some(rig.index(b)?),
            (_, true) => Some(rig.index(object)?),
            _ => None,
        };
        for &i in mesh.f[g.start..g.end].iter().flatten() {
            let w = &mut weights[i as usize];
            if !w.is_empty() {
                continue;
            }
            let p = mesh.v[i as usize];
            if let Some(b) = fixed {
                rigid[i as usize] = true;
                w.push((b, 1.0));
            } else if let Some(chains) = loose.get(object) {
                // Close chains share a point, so no lock of hair tears between two of them.
                for c in chains {
                    let (d, list) = c.weights(&rig, p)?;
                    let k = 1.0 / (d + 0.004).powi(4);
                    w.extend(list.into_iter().map(|x| (x.0, x.1 * k)));
                }
            } else {
                w.push((0, 1.0));
                skin_points.entry(on.get(object).map_or(&[], Vec::as_slice)).or_default().push(i as usize);
            }
        }
    }
    for (only, points) in skin_points {
        let at: Vec<_> = points.iter().map(|&i| mesh.v[i] - lift).collect();
        for (i, w) in points.into_iter().zip(h.follow(&at, only)?) {
            weights[i] = w;
        }
    }
    soften(&mesh, &mut weights, &rigid);
    // Points without faces stay with the root.
    let weights = weights.into_iter()
        .map(|w| Influence::normalized(if w.is_empty() { vec![(0, 1.0)] } else { w }, count))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Skin::new(&mesh, &rig, &weights)?.with_chains(loose.into_values().flatten().collect()).with_shapes(shapes)?)
}

fn foot(v: &Dynamic) -> Res<Foot> {
    let mut f = Foot::default();
    for (k, v) in &map(v, "perform: a foot")? {
        match k.as_str() {
            "at" => f.shift = pt(v)?,
            "pitch" => f.pitch = num(v)?,
            "yaw" => f.yaw = num(v)?,
            other => return Err(unknown("perform foot", other, "at, pitch or yaw")),
        }
    }
    Ok(f)
}

/// #{ fingers, palm, curl, spread, hold }
pub(crate) fn hand(v: &Dynamic) -> Res<Hand> {
    let mut h = Hand::default();
    for (k, v) in &map(v, "a hand")? {
        match k.as_str() {
            "fingers" => h.fingers = pt(v)?,
            "palm" => h.palm = pt(v)?,
            "curl" => h.curl = num(v)?,
            "spread" => h.spread = num(v)?,
            "hold" => h.hold = Some(num(v)?),
            other => return Err(unknown("hand", other, "fingers, palm, curl, spread or hold")),
        }
    }
    Ok(h)
}

fn moment(v: Dynamic) -> Res<Moment> {
    let mut m = Moment::default();
    for (k, v) in &map(&v, "perform: the result of each moment")? {
        match k.as_str() {
            "turn" => for (b, d) in map(v, "perform: turn")? {
                m.turn.insert(b.to_string(), pt(&d)?);
            },
            "aim" => for (b, d) in map(v, "perform: aim")? {
                m.aim.insert(b.to_string(), pt(&d)?);
            },
            "move" => for (b, d) in map(v, "perform: move")? {
                m.shift.insert(b.to_string(), pt(&d)?);
            },
            "foot_l" => m.feet[0] = Some(foot(v)?),
            "foot_r" => m.feet[1] = Some(foot(v)?),
            "hand_l" => m.hands[0] = Some(hand(v)?),
            "hand_r" => m.hands[1] = Some(hand(v)?),
            "face" => for (name, k) in map(v, "perform: face")? {
                m.face.insert(name.to_string(), num(&k)?);
            },
            "wind" => m.wind = pt(v)?,
            other => return Err(unknown("perform", other, "turn, aim, move, face, hand_l, hand_r, foot_l, foot_r or wind")),
        }
    }
    Ok(m)
}

pub(crate) fn register_animation(e: &mut Engine) {
    // Objects bound to a dressed body: what is not named follows the skin under it.
    // shapes: #{ blink: [the same head object built with closed eyes] } for perform's face: #{ blink: 1 }
    e.register_fn("puppet", |h: &mut Human, list: Dynamic, options: Map| puppet(h, list, options));
    // Clip from a function of time; loose parts are simulated.
    e.register_fn("perform", |ctx: NativeCallContext, s: &mut Skin, name: &str, seconds: Dynamic, fps: Dynamic, act: FnPtr| -> Res<AnimationClip> {
        let mut failed = None;
        let clip = s.perform(name, num(&seconds)?, num(&fps)?, |t| {
            act.call_within_context::<Dynamic>(&ctx, (t,)).and_then(moment).map_err(|e| {
                let text = e.to_string();
                failed = Some(e);
                text
            })
        });
        match failed {
            Some(e) => Err(e),
            None => Ok(clip?),
        }
    });
}
