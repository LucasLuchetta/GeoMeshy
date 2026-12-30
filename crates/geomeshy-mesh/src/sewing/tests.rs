use super::*;
use crate::prims;

fn body() -> Mesh {
    prims::icosphere(0.1, 4, [1.0; 3])
}
/// Two halves around the ball, sewn at both sides.
fn tube(ease: f64) -> Sewing {
    let mut s = Sewing::new(&body()).unwrap();
    for (name, turn) in [("front", 0.0), ("back", std::f64::consts::PI)] {
        let (nu, nv) = (9, 5);
        let at = |k: usize, r: f64| {
            let a = turn + ((k % nu) as f64 / 8.0 - 0.5) * std::f64::consts::PI;
            Vec3::new(a.sin() * r, 0.05 - (k / nu) as f64 * 0.025, a.cos() * r)
        };
        let list = |r: f64| (0..nu * nv).map(|k| at(k, r)).collect::<Vec<_>>();
        let out = (0..nu * nv).map(|k| { let p = at(k, 1.0); Vec3::new(p.x, 0.0, p.z) }).collect();
        s.panel(name, &Draft { nu, nv, measure: list(0.1), home: list(0.1), start: list(0.13), out, ease: [ease, 1.0] }, &PieceOptions::default()).unwrap();
    }
    s.sew(("front.right", 0.0, 1.0), ("back.left", 0.0, 1.0)).unwrap();
    s.sew(("back.right", 0.0, 1.0), ("front.left", 0.0, 1.0)).unwrap();
    s
}

#[test]
fn unrolled_panel_keeps_its_lengths() {
    let p = tube(1.0).pattern();
    let ring = &p[0].1[0];
    let w = ring.iter().map(|q| q[0]).fold(f64::MIN, f64::max) - ring.iter().map(|q| q[0]).fold(f64::MAX, f64::min);
    assert!((w - 0.1 * std::f64::consts::PI).abs() < 0.004, "{w}");
}

#[test]
fn panels_close_around_the_body_without_entering_it() {
    let d = tube(1.02).drape(&DrapeOptions { settle: 40, ..Default::default() }).unwrap();
    let [_, mean, open, _] = d.quality;
    assert!(mean < 0.02 && open < 1e-9, "{:?}", d.quality);
    for q in &d.p {
        assert!(q.length() > 0.1, "{}", q.length());
    }
    // One closed ring: sewn sides are inside the cloth, top and bottom are its borders.
    let m = d.surface();
    let mut e = std::collections::HashMap::new();
    for t in &m.f {
        for k in 0..3 {
            *e.entry((t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]))).or_insert(0) += 1;
        }
    }
    let rim: f64 = e.iter().filter(|x| *x.1 == 1).map(|x| (m.v[x.0 .0 as usize] - m.v[x.0 .1 as usize]).length()).sum();
    assert!((1.0..1.6).contains(&rim), "{rim}");
}

#[test]
fn finished_cloth_is_closed_and_prints_split_the_triangles() {
    let d = tube(1.05).drape(&DrapeOptions { settle: 10, ..Default::default() }).unwrap();
    let o = SheetOptions { thickness: 0.003, refine: 1 };
    let s = d.sheet::<bool, String>(&[], &o, Some(|_: &str, q: P2| Ok(q[1] * 2.0)), |_, q, b, _| {
        assert!((q[1] * 2.0 - b as f64).abs() < 1.001);
        Ok(b == 0)
    }).unwrap();
    assert!(s.c.iter().any(|c| *c) && s.c.iter().any(|c| !*c));
    let mut e = HashMap::new();
    let id = |i: u32| s.v[i as usize].to_array().map(|x| (x * 1e7).round() as i64);
    for t in &s.f {
        for k in 0..3 {
            *e.entry((id(t[k]), id(t[(k + 1) % 3]))).or_insert(0) += 1;
        }
    }
    assert!(e.iter().all(|((a, b), n)| e.get(&(*b, *a)) == Some(n)));
}

#[test]
fn free_piece_with_a_hole_hangs_from_its_pin() {
    let mut s = Sewing::new(&body()).unwrap();
    let edges = [("top", vec![[0.0, 0.0], [0.2, 0.0]]), ("tip", vec![[0.2, 0.0], [0.1, -0.4], [0.0, 0.0]])];
    let edges: Vec<_> = edges.into_iter().map(|(n, p)| (n.to_string(), p)).collect();
    let hole = vec![[0.08, -0.08], [0.12, -0.08], [0.12, -0.14], [0.08, -0.14]];
    s.piece::<String>("flag", &edges, &[hole], |q| Ok(Vec3::new(q[0], 0.5, 0.3 - q[1])), &PieceOptions::default()).unwrap();
    s.pin(("flag.top", 0.0, 1.0), None, false).unwrap();
    let d = s.drape(&DrapeOptions { settle: 240, ..Default::default() }).unwrap();
    let tip = d.at("flag", [0.1, -0.4], 0.0).unwrap().point;
    assert!((tip.y - 0.1).abs() < 0.03, "{tip:?} {:?}", d.quality);
    let area: f64 = d.surface().f.iter().map(|t| { let [a, b, c] = t.map(|i| d.p[i as usize]); (b - a).cross(c - a).length() / 2.0 }).sum();
    assert!((area - 0.04 + 0.0024).abs() < 0.002, "{area}");
}

#[test]
fn mistakes_are_named() {
    let mut s = tube(1.0);
    assert!(s.sew(("front.side", 0.0, 1.0), ("back.left", 0.0, 1.0)).unwrap_err().contains("top"));
    s.sew(("front.right", 0.5, 1.0), ("back.top", 0.0, 1.0)).unwrap();
    assert!(s.drape(&DrapeOptions::default()).err().unwrap().contains("overlap"));
}
