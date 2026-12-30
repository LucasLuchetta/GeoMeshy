use super::*;

fn shell(thickness: f64) -> Shell {
    Shell { thickness, smooth: 2, color: [1.0; 3] }
}
fn cut(h: &Human, f: impl Fn(Vec3, &str) -> f64, thickness: f64) -> Result<Mesh> {
    h.garment::<String>(|p, r| Ok(f(p, r)), |_, _| Ok(0.004), &shell(thickness))
}

#[test]
fn stands_on_the_floor_at_the_requested_height() {
    let o = Options { height: Some(1.7), legs: 1.15, head: 1.1, ..Default::default() };
    let m = Human::new(&o).unwrap().mesh([1.0; 3]);
    let low = m.v.iter().map(|p| p.y).fold(f64::MAX, f64::min);
    let high = m.v.iter().map(|p| p.y).fold(f64::MIN, f64::max);
    assert!(low.abs() < 1e-9 && (high - 1.7).abs() < 1e-9);
    assert_eq!(m.f.len(), 27036);
}

#[test]
fn every_shape_moves_the_body_and_bad_names_are_listed() {
    let plain = Human::new(&Options::default()).unwrap();
    for name in shape_names() {
        let o = Options { shapes: [(name.to_string(), 1.0)].into(), ..Default::default() };
        let h = Human::new(&o).unwrap();
        assert!(h.rest.iter().zip(&plain.rest).any(|(a, b)| (*a - *b).length() > 1e-4), "{name}");
    }
    let o = Options { shapes: [("wast".to_string(), 1.0)].into(), ..Default::default() };
    assert!(Human::new(&o).err().unwrap().contains("waist"));
}

#[test]
fn aims_a_bone_and_carries_its_children() {
    let d = Vec3::new(0.0, 0.0, 1.0);
    let o = Options { pose: vec![("lowerarm_l".into(), Turn::Aim(d))], ..Default::default() };
    let h = Human::new(&o).unwrap();
    let rest = Human::new(&Options::default()).unwrap();
    let arm = h.joint("hand_l", false).unwrap() - h.joint("lowerarm_l", false).unwrap();
    assert!(arm.normalize().dot(d) > 0.999_999);
    let length = rest.joint("hand_l", true).unwrap() - rest.joint("lowerarm_l", true).unwrap();
    assert!((arm.length() - length.length()).abs() < 1e-9);
    let spun = Turn::Twist(90.0);
    let o = Options { pose: vec![("lowerarm_l".into(), Turn::Aim(d)), ("lowerarm_l".into(), spun)], ..Default::default() };
    let t = Human::new(&o).unwrap();
    assert!((t.joint("hand_l", false).unwrap() - h.joint("hand_l", false).unwrap()).length() < 1e-9);
    let across = |h: &Human| h.joint("index_01_l", false).unwrap() - h.joint("pinky_01_l", false).unwrap();
    assert!(across(&t).normalize().dot(across(&h).normalize()).abs() < 0.3);
    assert_eq!(h.joint("hand_r", false).unwrap(), rest.joint("hand_r", true).unwrap());
}

#[test]
fn garments_are_closed_and_end_exactly_at_the_cut() {
    let h = Human::new(&Options::default()).unwrap();
    let top = h.joint("spine_01", true).unwrap().y;
    let m = cut(&h, |p, r| if r.starts_with("leg") || r == "torso" { top - p.y } else { -1.0 }, 0.003).unwrap();
    let mut edges = HashMap::new();
    for t in &m.f {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            *edges.entry((a.min(b), a.max(b))).or_insert(0) += if a < b { 1 } else { -1 };
        }
    }
    assert!(edges.values().all(|&n| n == 0), "open or inconsistent edges");
    assert!(m.volume() > 0.0);
    assert!(m.v.iter().all(|p| p.y < top + 0.01));
    assert!(cut(&h, |_, _| -1.0, 0.003).is_err());
}

#[test]
fn sections_and_spots_lie_on_the_skin() {
    let h = Human::new(&Options::default()).unwrap();
    let c = h.joint("spine_01", true).unwrap();
    let ring = h.section(c, Vec3::new(0.0, 1.0, 0.0), 48).unwrap();
    assert_eq!(ring.len(), 48);
    assert!(ring.iter().all(|s| (s.point.y - c.y).abs() < 1e-6 && s.normal.dot(s.point - c) > 0.0));
    assert!(ring[0].point.z > c.z && ring[12].point.x > ring[36].point.x);
    let s = h.cast(Vec3::new(0.0, c.y, 1.0), Vec3::new(0.0, 0.0, -1.0)).unwrap();
    assert!((h.nearest(s.point).unwrap().point - s.point).length() < 1e-9 && s.normal.z > 0.5);
}

#[test]
fn exports_a_bound_skeleton() {
    let h = Human::new(&Options::default()).unwrap();
    let s = h.skin([1.0; 3]).unwrap();
    assert_eq!(s.rig().bones().len(), 52);
    let same = s.deform(&s.rig().pose().unwrap()).unwrap();
    assert!(same.v.iter().zip(&h.rest).all(|(a, b)| (*a - *b).length() < 1e-9));
}

#[test]
fn a_twisted_forearm_keeps_its_wrist() {
    let girth = |twist: f64| {
        let o = Options { pose: vec![("lowerarm_l".into(), Turn::Twist(twist))], ..Default::default() };
        let h = Human::new(&o).unwrap();
        let (a, b) = (h.joint("lowerarm_l", true).unwrap(), h.joint("hand_l", true).unwrap());
        let ring = h.section(a + (b - a) * 0.95, b - a, 40).unwrap();
        (0..40).map(|i| (ring[(i + 1) % 40].point - ring[i].point).length()).sum::<f64>()
    };
    assert!(girth(120.0) > 0.93 * girth(0.0));
}

#[test]
fn takes_heights_and_silhouette_from_a_drawing() {
    let levels = [("knee", 0.50), ("crotch", 0.87), ("waist", 1.12), ("bust", 1.23), ("shoulders", 1.33), ("neck", 1.38)];
    let o = Options {
        height: Some(1.62),
        smooth: 100,
        levels: levels.map(|(k, v)| (k.to_string(), v)).into(),
        trunk: vec![[0.96, 0.27, 0.19, 0.0, 0.0], [1.12, 0.17, 0.13, 0.0, 0.0], [1.24, 0.21, 0.18, 0.0, 0.0]],
        leg: vec![[0.32, 0.09, 0.10, 0.0, 0.0], [0.66, 0.11, 0.12, 0.0, 0.0]],
        ..Default::default()
    };
    let h = Human::new(&o).unwrap();
    // Width of the skin at a height, straight through the middle of the trunk.
    let width = |y: f64| {
        let ring = h.section(Vec3::new(0.0, y, 0.0), Vec3::new(0.0, 1.0, 0.0), 72).unwrap();
        ring.iter().map(|s| s.point.x).fold(f64::MIN, f64::max) - ring.iter().map(|s| s.point.x).fold(f64::MAX, f64::min)
    };
    assert!((width(1.12) - 0.17).abs() < 0.012, "waist {}", width(1.12));
    assert!((width(0.96) - 0.27).abs() < 0.012, "hips {}", width(0.96));
    let knee = h.joint("calf_l", true).unwrap().y;
    assert!((knee - 0.50).abs() < 0.03, "knee {knee}");
    let low = h.mesh([1.0; 3]).v.iter().map(|p| p.y).fold(f64::MAX, f64::min);
    assert!(low.abs() < 1e-6);
    for (bad, word) in [
        (Options { levels: [("hip".to_string(), 0.9)].into(), ..Default::default() }, "waist"),
        (Options { levels: [("knee".to_string(), 1.0), ("crotch".to_string(), 0.8)].into(), ..Default::default() }, ""),
    ] {
        assert!(Human::new(&bad).err().expect("must fail").contains(word));
    }
}

#[test]
fn expressions_move_the_lids_and_leave_the_body_alone() {
    let with = |name: &str| Human::new(&Options { face: [(name.to_string(), 1.0)].into(), ..Default::default() });
    let (calm, shut) = (Human::new(&Options::default()).unwrap(), with("eyeBlink").unwrap());
    let moved = |h: &Human| calm.posed.iter().zip(&h.posed).filter(|(a, b)| (**a - **b).length() > 1e-6).map(|(a, _)| *a).collect::<Vec<_>>();
    let all = moved(&shut);
    assert!(all.len() > 100 && all.iter().any(|p| p.x > 0.02) && all.iter().any(|p| p.x < -0.02), "a name without its side moves both");
    // The bridge of the nose follows a little; the lid itself is on the left.
    let wink = with("eyeBlinkLeft").unwrap();
    let most = calm.posed.iter().zip(&wink.posed).map(|(a, b)| ((*a - *b).length(), a.x)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    assert!(most.0 > 0.008 && most.1 > 0.02, "{most:?}");
    let eye = calm.eye(true).unwrap();
    assert!(eye.gaze.z > 0.98 && (0.009..0.016).contains(&eye.radius) && eye.center.x > 0.02, "{eye:?}");
    assert!(all.iter().all(|p| (p.y - eye.center.y).abs() < 0.04));
    // Looking out on the left turns that eye to its own side.
    assert!(with("eyeLookOutLeft").unwrap().eye(true).unwrap().gaze.x > 0.2);
    assert!(expression_names().len() == 51 && !shape_names().iter().any(|n| n.contains("Blink")));
    assert!(with("wink").err().unwrap().contains("eyeBlinkLeft"));
}
