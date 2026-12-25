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
            Part { name, slot: String::new(), space: 0, p: three(&p), n: three(&n), c: three(&c), tint: [1.0; 3], ao: 1.0 }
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
    let b = bake(&parts(&Mesh::join([&floor, &block])), &[], &[Space { ao_distance: Some(1.0), ground: None }], &small(256)).unwrap();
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
