use super::*;
use geomeshy_export::{enrich_glb, unpack_glb};
use geomeshy_mesh::prims::{box_, cylinder, plane};
use serde_json::json;

/// Every layer of a mesh as a part, the way it is exported.
fn parts(m: &Mesh) -> Vec<Part> {
    m.layers()
        .into_iter()
        .map(|(name, idx)| {
            let (p, n, c) = geomeshy_export::corner_arrays(m, &name, &idx);
            fn three<T: Copy>(v: &[T]) -> Vec<[T; 3]> {
                v.chunks(3).map(|t| [t[0], t[1], t[2]]).collect()
            }
            Part { name, slot: String::new(), space: 0, p: three(&p), n: three(&n), c: three(&c), ..Default::default() }
        })
        .collect()
}

fn small(size: usize) -> BakeOptions {
    BakeOptions { uv: UvOptions { size, ..Default::default() }, ..Default::default() }
}

/// Map value at a point of a face, given by barycentric weights.
fn sample(b: &Bake, map: &Map, face: usize, w: [f64; 3]) -> Vec<f64> {
    let uv: [f64; 2] = std::array::from_fn(|k| (0..3).map(|i| b.uv.uv[face][i][k] * w[i]).sum());
    let at = uv.map(|x| (x * map.size as f64) as usize);
    map.at(at[0], at[1]).iter().map(|x| *x as f64 / 255.0).collect()
}

const MID: [f64; 3] = [1.0 / 3.0; 3];

#[test]
fn color_follows_faces_and_material() {
    let m = box_(1.0, 1.0, 1.0, [0.5; 3]).paint_where(|p| p.y > 0.49, [1.0, 0.0, 0.0]).named("a");
    let mut low = parts(&m);
    low[0].tint = [1.0, 1.0, 0.0];
    let b = bake(&low, &[], &[Space::default()], &small(128)).unwrap();
    let map = b.maps.color.as_ref().unwrap();
    for f in 0..12 {
        let c = sample(&b, map, f, MID);
        let want = if m.centroid(f).y > 0.49 { [1.0, 0.0, 0.0] } else { [0.5, 0.5, 0.0] };
        assert!((0..3).all(|k| (c[k] - want[k]).abs() < 0.02), "{f}: {c:?}");
    }
    assert!(b.maps.normal.is_none(), "nothing to transfer");
    assert_eq!(b.missed, 0);
}

#[test]
fn occlusion_darkens_contacts_only() {
    let floor = plane(4.0, 4.0, [0.5; 3]).named("floor");
    let block = box_(1.0, 1.0, 1.0, [0.5; 3]).move_by(0.0, 0.5, 0.0).named("block");
    let b = bake(&parts(&Mesh::join([&floor, &block])), &[], &[Space { ao_distance: Some(1.0), ground: None, ..Default::default() }], &small(256)).unwrap();
    let ao = b.maps.ao.as_ref().unwrap();
    let tri = floor.tri(0);
    // Solve for the weights of a point on the first floor triangle.
    let probe = |x: f64, z: f64| {
        let (e1, e2, q) = (tri[1] - tri[0], tri[2] - tri[0], Vec3::new(x, tri[0].y, z) - tri[0]);
        let d = e1.cross(e2);
        let (v, w) = (q.cross(e2).dot(d) / d.dot(d), e1.cross(q).dot(d) / d.dot(d));
        (v >= 0.0 && w >= 0.0 && v + w <= 1.0).then_some([1.0 - v - w, v, w])
    };
    let ring = |r: f64| {
        (0..16)
            .filter_map(|i| {
                let a = i as f64 * 0.3927;
                let k = r / a.cos().abs().max(a.sin().abs());
                probe(a.cos() * k, a.sin() * k)
            })
            .map(|w| sample(&b, ao, 0, w)[0])
            .collect::<Vec<_>>()
    };
    let (near, far) = (ring(0.55), ring(1.8));
    assert!(!near.is_empty() && !far.is_empty());
    assert!(near.iter().all(|x| *x < 0.8) && far.iter().all(|x| *x > 0.97), "{near:?} {far:?}");
}

/// Decoding the texture with the exported tangent frame must give back the normals of
/// the detailed surface. This fails if a sign or an axis of the convention is wrong.
#[test]
fn normals_decode_to_the_detailed_surface() {
    let low = box_(1.0, 1.0, 1.0, [0.5; 3]).named("a");
    let bumpy = |p: Vec3| {
        let n = |x: f64| (x * 9.0).cos() * 0.25;
        (n(p.x), n(p.y), n(p.z))
    };
    let mut high = parts(&low.subdivide(4, false).unwrap());
    for q in &mut high {
        for (p, n) in q.p.iter().zip(&mut q.n) {
            for k in 0..3 {
                let (x, y, z) = bumpy(p[k]);
                n[k] = (n[k] + Vec3::new(x, y, z)).normalize();
            }
        }
    }
    let low = parts(&low);
    let b = bake(&low, &high, &[Space::default()], &small(512)).unwrap();
    let map = b.maps.normal.as_ref().unwrap();
    assert_eq!(b.missed, 0);
    let mut worst: f64 = 1.0;
    for f in 0..12 {
        for w in [MID, [0.6, 0.2, 0.2], [0.2, 0.6, 0.2], [0.15, 0.25, 0.6]] {
            let c = sample(&b, map, f, w);
            let l = Vec3::new(c[0], c[1], c[2]) * 2.0 - Vec3::splat(1.0);
            let (n, t) = (low[0].n[f][0], b.tangents[f][0]);
            // The glTF formula, with the handedness the exporter writes (+1).
            let world = (t * l.x + n.cross(t) * l.y + n * l.z).normalize();
            let at = blend(&low[0].p[f], w);
            let (x, y, z) = bumpy(at);
            worst = worst.min(world.dot((n + Vec3::new(x, y, z)).normalize()));
        }
    }
    assert!(worst > 0.995, "{worst}");
}

/// The bitangent must point up in the image: towards smaller v in glTF coordinates.
#[test]
fn tangent_frame_matches_the_gltf_convention() {
    let low = parts(&cylinder(0.5, 1.0, 16, [0.5; 3]).drop_where(|p| p.x.hypot(p.z) < 0.4).shade_smooth());
    let b = bake(&low, &[], &[Space::default()], &small(128)).unwrap();
    for (f, (p, n)) in low[0].p.iter().zip(&low[0].n).enumerate() {
        let t = b.uv.uv[f];
        for k in 0..3 {
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            let (tan, bit) = (b.tangents[f][k], n[k].cross(b.tangents[f][k]));
            for e in [i, j] {
                let (d, du, up) = (p[e] - p[k], t[e][0] - t[k][0], t[k][1] - t[e][1]);
                let scale = b.report.density[0] / 128.0;
                assert!((d.dot(tan) * scale - du).abs() < 0.12 * d.length() * scale + 1e-6, "tangent of {f}");
                assert!((d.dot(bit) * scale - up).abs() < 0.12 * d.length() * scale + 1e-6, "bitangent of {f}");
            }
        }
    }
}

#[test]
fn detail_is_matched_by_name() {
    let c = [0.5; 3];
    let (a, b) = (box_(1.0, 1.0, 1.0, c).named("a"), box_(1.0, 1.0, 1.0, c).move_by(1.02, 0.0, 0.0).named("b"));
    let low = parts(&Mesh::join([&a, &b]));
    let red = parts(&a.paint([1.0, 0.0, 0.0]));
    let bake1 = |high: &[Part]| bake(&low, high, &[Space::default()], &BakeOptions { ao: false, ..small(128) });
    let r = bake1(&red).unwrap();
    let map = r.maps.color.as_ref().unwrap();
    // `b` is close enough to be hit by mistake, and must keep its own color.
    assert!((0..12).all(|f| sample(&r, map, f, MID)[1] < 0.02));
    assert!((12..24).all(|f| (sample(&r, map, f, MID)[1] - 0.5).abs() < 0.02));
    let e = bake1(&parts(&Mesh::join([&a, &b.named("c")]))).unwrap_err();
    assert!(e.contains("\"c\"") && e.contains("\"a\", \"b\""), "{e}");
    // Within a name, detail stays in its material; a slot of its own reaches all of them.
    let mut slots = low.clone();
    (slots[0].slot, slots[1].slot, slots[1].name) = ("wood".into(), "iron".into(), "a".into());
    let mut detail = red.clone();
    detail[0].slot = "wood".into();
    assert_eq!(sources(&slots, &detail).unwrap(), [vec![(true, 0)], vec![(false, 1)]]);
    detail[0].slot = "gold".into();
    assert_eq!(sources(&slots, &detail).unwrap(), [vec![(true, 0)], vec![(true, 0)]]);
    // Without a common name, everything is one source.
    assert!(bake1(&parts(&a.named("scan"))).unwrap().missed > 0);
}

#[test]
fn glb_keeps_nodes_materials_and_animation() {
    let c = [0.5; 3];
    let m = Mesh::join([&box_(1.0, 1.0, 1.0, c).named("base"), &box_(0.2, 1.0, 0.2, c).move_by(0.0, 1.0, 0.0).named("arm")]);
    let mats = json!({"arm": {"metallic": 0.4, "base_color": [1.0, 0.5, 0.5, 1.0]}});
    let rig = json!({"joints": {"arm": {"parent": "base", "pivot": [0, 0.5, 0]}},
        "animations": [{"name": "wave", "tracks": [{"part": "arm", "axis": [0, 0, 1], "keys": [[0, 0], [1, 40]]}]}]});
    let base = enrich_glb(&m, Some(&mats), Some(&rig)).unwrap();
    let low = parts(&m);
    let b = bake(&low, &low, &[Space::default()], &small(128)).unwrap();
    let (old, old_bin) = unpack_glb(&base).unwrap();
    let (doc, bin) = unpack_glb(&textured_glb(&base, &low, &b).unwrap()).unwrap();
    assert_eq!((&doc["nodes"], &doc["scenes"]), (&old["nodes"], &old["scenes"]));
    let keys = |doc: &serde_json::Value, bin: &[u8]| {
        let a = &doc["accessors"][doc["animations"][0]["samplers"][0]["output"].as_u64().unwrap() as usize];
        let v = &doc["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
        let at = v["byteOffset"].as_u64().unwrap() as usize;
        bin[at..at + 32].to_vec()
    };
    assert_eq!(keys(&doc, &bin), keys(&old, &old_bin));
    let arm = &doc["materials"][1];
    assert_eq!(arm["pbrMetallicRoughness"]["metallicFactor"], json!(0.4));
    assert_eq!(arm["pbrMetallicRoughness"]["baseColorFactor"], json!([1.0, 1.0, 1.0, 1.0]));
    for (i, slot) in [&arm["pbrMetallicRoughness"]["baseColorTexture"], &arm["normalTexture"], &arm["occlusionTexture"]].iter().enumerate() {
        let image = &doc["images"][doc["textures"][slot["index"].as_u64().unwrap() as usize]["source"].as_u64().unwrap() as usize];
        assert_eq!(image["name"], ["color", "normal", "occlusion"][i]);
        let v = &doc["bufferViews"][image["bufferView"].as_u64().unwrap() as usize];
        assert!(bin[v["byteOffset"].as_u64().unwrap() as usize..].starts_with(b"\x89PNG"));
    }
    for p in doc["meshes"].as_array().unwrap().iter().map(|m| &m["primitives"][0]) {
        assert!(p["attributes"]["COLOR_0"].is_null());
        assert_eq!(doc["accessors"][p["indices"].as_u64().unwrap() as usize]["count"], json!(36));
        assert_eq!(doc["accessors"][p["attributes"]["TEXCOORD_0"].as_u64().unwrap() as usize]["count"], json!(24));
    }
    assert!(textured_glb(&base, &low[..1], &b).is_err());
    // A model without a rig gets no empty "animations": null is not valid glTF.
    let still = enrich_glb(&m, Some(&mats), None).unwrap();
    let (doc, _) = unpack_glb(&textured_glb(&still, &low, &b).unwrap()).unwrap();
    assert!(doc.as_object().unwrap().values().all(|v| !v.is_null()));
}

#[test]
fn output_does_not_depend_on_threads_and_bad_options_fail() {
    let low = parts(&cylinder(0.5, 1.0, 12, [0.4, 0.5, 0.6]));
    let go = |o: &BakeOptions| bake(&low, &[], &[Space::default()], o);
    let (a, b) = (go(&small(128)).unwrap(), go(&small(128)).unwrap());
    assert_eq!((a.maps.color, a.maps.ao), (b.maps.color, b.maps.ao));
    let both = go(&BakeOptions { ao_in_color: true, ..small(64) }).unwrap();
    assert!(both.maps.ao.is_none() && both.maps.color.is_some());
    assert!(go(&BakeOptions { rays: 0, ..small(64) }).is_err());
    assert!(go(&BakeOptions { cage: Some(-1.0), ..small(64) }).is_err());
    assert!(go(&small(8192)).is_err());
}

fn light(v: serde_json::Value) -> Light {
    Light::parse(&v).unwrap()
}

/// Light at a point of a face, for a model without noise to speak of.
fn lit(m: &Mesh, glow: f64, l: Light, rays: usize, face: usize) -> f64 {
    let mut low = parts(m);
    low.iter_mut().for_each(|p| p.glow = [glow; 3]);
    let o = BakeOptions { light: Some(l), light_size: Some(64), light_rays: rays, ao: false, ..small(64) };
    let b = bake(&low, &[], &[Space::default()], &o).unwrap();
    let uv: [f64; 2] = std::array::from_fn(|k| b.uv.uv[face].iter().map(|c| c[k]).sum::<f64>() / 3.0);
    b.maps.light.unwrap().at(uv)[0]
}

/// Every face looks the other way.
fn turned(mut m: Mesh) -> Mesh {
    m.f.iter_mut().for_each(|t| t.swap(1, 2));
    m
}

/// The face of a plane that looks up.
fn floor() -> Mesh {
    let m = plane(0.02, 0.02, [0.5; 3]).named("floor");
    if m.f.iter().any(|t| (m.v[t[1] as usize] - m.v[t[0] as usize]).cross(m.v[t[2] as usize] - m.v[t[0] as usize]).y < 0.0) { turned(m) } else { m }
}

#[test]
fn lamps_give_the_light_of_the_formulas() {
    let pi = std::f64::consts::PI;
    let near = |got: f64, want: f64, what: &str| assert!((got - want).abs() < want * 0.01, "{what}: {got} instead of {want}");
    let one = |lamp: serde_json::Value| lit(&floor(), 0.0, light(json!({"lights": [lamp], "bounces": 1})), 256, 0);
    near(lit(&floor(), 0.0, light(json!({"sky": {"power": 1.0}})), 64, 0), 1.0, "sky");
    near(one(json!({"kind": "sun", "dir": [0, 1, 0], "angle": 0, "power": pi})), 1.0, "sun overhead");
    near(one(json!({"kind": "sun", "dir": [3f64.sqrt(), 1, 0], "power": pi})), 0.5, "low sun");
    near(one(json!({"kind": "point", "at": [0, 2, 0], "power": 100.0})), 100.0 / (4.0 * pi * pi * 4.0), "point");
    near(one(json!({"kind": "spot", "at": [0, 2, 0], "target": [0, 0, 0], "power": 100.0})), 100.0 / (4.0 * pi * pi * 4.0), "spot");
    near(one(json!({"kind": "area", "at": [0, 5, 0], "target": [0, 0, 0], "size": [0.2, 0.1], "power": 100.0})), 100.0 / (pi * pi * 25.0), "area");
    assert_eq!(one(json!({"kind": "spot", "at": [0, 2, 0], "target": [0, 4, 0]})), 0.0, "looks away");
    assert_eq!(one(json!({"kind": "sun", "dir": [0, -1, 0]})), 0.0, "sun below");
}

/// In a closed room whose walls glow by `e` and give back `a`, light is e (1 + a + a^2 + ...).
#[test]
fn bounces_add_up_in_a_closed_room() {
    let room = turned(box_(2.0, 2.0, 2.0, [0.5; 3])).named("room");
    let a = parts(&room)[0].c[0][0][0];
    for bounces in [1, 2, 4] {
        let want: f64 = (0..bounces).map(|k| 0.2 * a.powi(k)).sum();
        for f in [0, 5, 11] {
            let got = lit(&room, 0.2, light(json!({"bounces": bounces})), 64, f);
            assert!((got - want).abs() < want * 0.02, "{bounces}: {got} instead of {want}");
        }
    }
}

#[test]
fn a_roof_keeps_the_sun_out_and_colors_reach_the_neighbor() {
    let ground = plane(4.0, 4.0, [0.8; 3]).named("ground");
    let wall = box_(0.1, 2.0, 3.0, [0.9, 0.05, 0.05]).move_by(-1.0, 1.0, 0.0).named("wall");
    let low = parts(&Mesh::join([&ground, &wall]));
    let sun = light(json!({"lights": [{"kind": "sun", "dir": [1, 1, 0], "angle": 0, "power": 3.0}], "bounces": 2}));
    let o = BakeOptions { light: Some(sun), light_size: Some(256), ..small(256) };
    let b = bake(&low, &[], &[Space::default()], &o).unwrap();
    let map = b.maps.light.as_ref().unwrap();
    let at = |x: f64, z: f64| {
        (0..2).find_map(|f| {
            let t = low[0].p[f];
            let (e1, e2, q) = (t[1] - t[0], t[2] - t[0], Vec3::new(x, t[0].y, z) - t[0]);
            let d = e1.cross(e2);
            let (v, w) = (q.cross(e2).dot(d) / d.dot(d), e1.cross(q).dot(d) / d.dot(d));
            (v >= 0.0 && w >= 0.0 && v + w <= 1.0)
                .then(|| map.at(std::array::from_fn(|k| b.uv.uv[f][0][k] * (1.0 - v - w) + b.uv.uv[f][1][k] * v + b.uv.uv[f][2][k] * w)))
        })
        .unwrap()
    };
    let (front, behind, open) = (at(-0.8, 0.1), at(-1.6, 0.1), at(1.6, 0.1));
    assert!(behind[0] < 0.1 && open[0] > 0.6, "{behind:?} {open:?}");
    assert!(front[0] - open[0] > 0.05 && front[1] - open[1] < 0.02, "the red wall colors the ground: {front:?} {open:?}");
    // The foot of the wall is not a dark line: light goes on under it.
    assert!(b.lit.0 > 1000 && b.maps.lit.is_some());
    let glb = lit_glb(&geomeshy_export::to_glb(&Mesh::join([&ground, &wall])), &low, &b).unwrap();
    let (doc, _) = unpack_glb(&glb).unwrap();
    assert!(doc["materials"].as_array().unwrap().iter().all(|m| m["extensions"]["KHR_materials_unlit"].is_object()));
    assert_eq!(doc["images"].as_array().unwrap().len(), 1);
}

#[test]
fn objects_light_each_other_at_their_places() {
    let tile = |space| Part { space, ..parts(&floor()).remove(0) };
    let lid = Part { p: parts(&box_(1.0, 0.1, 1.0, [0.5; 3])).remove(0).p, space: 1, ..parts(&box_(1.0, 0.1, 1.0, [0.5; 3])).remove(0) };
    let sun = light(json!({"lights": [{"kind": "sun", "dir": [0, 1, 0]}]}));
    let o = BakeOptions { light: Some(sun), light_size: Some(64), ..small(64) };
    let at = |x: f64| {
        let spaces = [Space::default(), Space { at: Vec3::new(x, 1.0, 0.0), ..Default::default() }];
        let b = bake(&[tile(0), lid.clone()], &[], &spaces, &o).unwrap();
        b.maps.light.unwrap().at(std::array::from_fn(|k| b.uv.uv[0].iter().map(|c| c[k]).sum::<f64>() / 3.0))[0]
    };
    assert!(at(0.0) < 0.05 && at(3.0) > 0.3, "{} {}", at(0.0), at(3.0));
}

#[test]
fn a_skin_paints_every_map() {
    let mut low = parts(&box_(1.0, 1.0, 1.0, [0.5; 3]).named("a"));
    low[0].skin = Some(Skin(Arc::new(|p, n, _| Look {
        color: if p.y > 0.0 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] },
        relief: Vec3::new(0.0, 0.6, 0.8),
        // Up of the picture is up in space, on the sides.
        axes: [Vec3::Y.cross(n), Vec3::Y],
        open: 0.5,
        roughness: 0.25,
        metal: 1.0,
        glow: [0.0, 1.0, 0.0],
    })));
    let b = bake(&low, &[], &[Space::default()], &small(128)).unwrap();
    let (color, normal, orm) = (b.maps.color.as_ref().unwrap(), b.maps.normal.as_ref().unwrap(), b.maps.orm.as_ref().unwrap());
    let mut sides = 0;
    for f in 0..12 {
        let (n, t) = (low[0].n[f][0], b.tangents[f][0]);
        if n.y.abs() > 0.5 {
            continue;
        }
        sides += 1;
        let top = blend(&low[0].p[f], MID).y > 0.0;
        assert_eq!(sample(&b, color, f, MID), if top { vec![1.0, 0.0, 0.0] } else { vec![0.0, 0.0, 1.0] });
        let l = sample(&b, normal, f, MID).iter().map(|x| x * 2.0 - 1.0).collect::<Vec<_>>();
        let world = (t * l[0] + n.cross(t) * l[1] + n * l[2]).normalize();
        assert!(world.dot(Vec3::Y * 0.6 + n * 0.8) > 0.999, "{world:?}");
        let v = sample(&b, orm, f, MID);
        assert!((v[0] - 0.5).abs() < 0.02 && (v[1] - 0.25).abs() < 0.01 && v[2] == 1.0, "{v:?}");
    }
    assert_eq!(sides, 8);
    let (doc, _) = unpack_glb(&textured_glb(&geomeshy_export::to_glb(&box_(1.0, 1.0, 1.0, [0.5; 3]).named("a")), &low, &b).unwrap()).unwrap();
    let m = &doc["materials"][0];
    assert_eq!(m["occlusionTexture"], m["pbrMetallicRoughness"]["metallicRoughnessTexture"]);
    assert!(m["emissiveTexture"].is_object() && doc["images"].as_array().unwrap().len() == 4, "{doc}");
}

#[test]
fn hdr_holds_bright_and_dark_values() {
    let size = 64;
    let map = Glow { size, data: (0..size * size).map(|i| if i < 200 { [7.5; 3] } else { [i as f32 * 0.01, 0.001, 1.0] }).collect() };
    let raw = map.hdr();
    let head = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 64 +X 64\n";
    assert_eq!(&raw[..head.len()], head);
    let (mut at, mut px) = (head.len(), vec![[0u8; 4]; size * size]);
    for y in 0..size {
        assert_eq!(raw[at..at + 4], [2, 2, 0, 64]);
        at += 4;
        for c in 0..4 {
            let mut x = 0;
            while x < size {
                let n = raw[at] as usize;
                at += 1;
                if n > 128 {
                    (0..n - 128).for_each(|i| px[y * size + x + i][c] = raw[at]);
                    (at, x) = (at + 1, x + n - 128);
                } else {
                    (0..n).for_each(|i| px[y * size + x + i][c] = raw[at + i]);
                    (at, x) = (at + n, x + n);
                }
            }
            assert_eq!(x, size);
        }
    }
    assert_eq!(at, raw.len());
    for (p, want) in px.iter().zip(&map.data) {
        let k = 2f32.powi(p[3] as i32 - 136);
        let top = want.iter().fold(0f32, |a, b| a.max(*b));
        assert!((0..3).all(|c| (p[c] as f32 * k - want[c]).abs() <= top / 200.0), "{p:?} {want:?}");
    }
}

#[test]
fn mistakes_in_light_say_what_to_write() {
    for (v, want) in [
        (json!([]), "must be a map"),
        (json!({"lamps": []}), "keys: sky, lights"),
        (json!({"lights": [{"kind": "lamp"}]}), "light 1 (lamp): kind must be"),
        (json!({"lights": [{"kind": "point"}]}), "at must be [x, y, z]"),
        (json!({"lights": [{"kind": "point", "at": [0, 1, 0], "size": 2}]}), "unknown key \"size\""),
        (json!({"bounces": 0}), "bounces must be"),
        (json!({"sky": {"color": "red"}}), "color must be"),
    ] {
        let e = Light::parse(&v).unwrap_err();
        assert!(e.contains(want), "{e}");
    }
}
