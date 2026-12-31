use super::*;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn dir() -> Dir {
    let d = std::env::temp_dir().join(format!("gm-service-{}", geomeshy_project::nonce_hex(8)));
    std::fs::create_dir_all(d.join("p")).unwrap();
    std::fs::write(d.join("p/a.geo"), "box a 1 1 1 #ffffff 0 0.5 0").unwrap();
    Dir(d)
}
fn open(s: &Service, d: &Dir) -> String {
    let root = d.0.join("p").display().to_string();
    assert_eq!(s.call("project.open", &json!({"root": root})).unwrap()["needs_init"], json!(true));
    assert!(!d.0.join("p/.geomeshy").exists(), "looking at a folder does not change it");
    let r = s.call("project.open", &json!({"root": root, "create": true})).unwrap();
    r["project"]["id"].as_str().unwrap().into()
}
/// A stand-in for the engine.
#[cfg(unix)]
fn engine(d: &Dir, script: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let p = d.0.join("engine");
    std::fs::write(&p, format!("#!/bin/sh\n{script}\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    p
}
#[cfg(unix)]
fn last_state(s: &Service, p: &str) -> Value {
    for _ in 0..200 {
        let st = s.call("project.state", &json!({"project": p})).unwrap();
        let op = st["operations"].as_array().unwrap().last().unwrap().clone();
        if !matches!(op["state"].as_str(), Some("queued" | "running")) && st["cancellable"] == json!([]) {
            return op;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    panic!("the operation never ended");
}

#[test]
fn permissions_stay_out_of_the_project() {
    let d = dir();
    let s = Service::new(Some("/nonexistent".into()), Some(d.0.join("c")));
    let p = open(&s, &d);
    let build = |s: &Service| s.call("model.build", &json!({"project": p, "model": "a.geo"}));
    assert_eq!(build(&s).unwrap_err().code, "permission");
    s.call("project.permit", &json!({"project": p, "permission": "build", "allow": true})).unwrap();
    assert!(s.call("project.permit", &json!({"project": p, "permission": "all", "allow": true})).is_err());
    assert_eq!(s.call("storage.list", &json!({"project": p})).unwrap()["assets"], json!([]));
    assert!(s.call("storage.trash", &json!({"project": p, "asset": "../../a", "what": "all"})).is_err());
    assert!(s.call("storage.trash", &json!({"project": p, "asset": "a", "what": "everything"})).is_err());
    for bad in ["../x.geo", "/etc/passwd", "none.geo"] {
        assert!(s.call("model.build", &json!({"project": p, "model": bad})).is_err());
    }
    // Remembered by the next session, from the user's folder.
    let again = Service::new(None, Some(d.0.join("c")));
    let r = again.call("project.open", &json!({"root": d.0.join("p").display().to_string()})).unwrap();
    assert_eq!(r["needs_init"], json!(false));
    assert_eq!(build(&again).unwrap_err().code, "engine_missing");
    assert_eq!(again.call("projects.recent", &json!({})).unwrap()[0]["exists"], json!(true));
}

#[test]
fn waits_for_events() {
    let d = dir();
    let s = Service::new(None, Some(d.0.join("c")));
    let p = open(&s, &d);
    let cursor = s.call("project.state", &json!({"project": p})).unwrap()["cursor"].clone();
    let r = s.call("events.wait", &json!({"project": p, "cursor": cursor, "timeout_ms": 50})).unwrap();
    assert_eq!(r["events"], json!([]));
    std::thread::scope(|sc| {
        sc.spawn(|| {
            std::thread::sleep(Duration::from_millis(100));
            Store::open(&d.0.join("p")).unwrap().emit("x", json!({}), json!({})).unwrap();
        });
        let t = Instant::now();
        let r = s.call("events.wait", &json!({"project": p, "cursor": cursor, "timeout_ms": 10_000})).unwrap();
        assert_eq!(r["events"][0]["type"], json!("x"));
        assert!(t.elapsed() < Duration::from_secs(5));
    });
    assert!(s.blob(&p, "file", "a.geo").is_err(), "only geometry can be read");
    assert!(s.blob(&p, "file", "../c/studio.glb").is_err());
}

#[cfg(unix)]
#[test]
fn a_crashing_or_endless_engine_does_not_matter() {
    let d = dir();
    let s = Service::new(Some(engine(&d, "echo boom >&2; exit 134")), Some(d.0.join("c")));
    let p = open(&s, &d);
    s.call("project.permit", &json!({"project": p, "permission": "build", "allow": true})).unwrap();
    s.call("model.build", &json!({"project": p, "model": "a.geo"})).unwrap();
    let op = last_state(&s, &p);
    assert_eq!((op["state"].clone(), op["error"].clone()), (json!("failed"), json!("boom")));

    engine(&d, "exec sleep 60");
    let id = s.call("model.build", &json!({"project": p, "model": "a.geo"})).unwrap()["operation"].clone();
    assert_eq!(s.call("model.build", &json!({"project": p, "model": "a.geo"})).unwrap_err().code, "busy");
    std::thread::sleep(Duration::from_millis(100));
    s.call("operation.cancel", &json!({"project": p, "operation": id})).unwrap();
    assert_eq!(last_state(&s, &p)["state"], json!("cancelled"));
}

#[cfg(unix)]
#[test]
fn trials_replace_each_other_and_leave_nothing() {
    let d = dir();
    let s = Service::new(Some(engine(&d, "exec sleep 60")), Some(d.0.join("c")));
    let p = open(&s, &d);
    let store = Store::open(&d.0.join("p")).unwrap();
    std::fs::write(d.0.join("p/m.rhai"), "const W = 1.0;").unwrap();
    let (v, _) = store
        .record_version(geomeshy_project::VersionInput {
            model: "m.rhai".into(), title: "M".into(), source: b"const W = 1.0;".to_vec(), imports: vec![], files: Default::default(), report: json!({}),
            parent: None, operation: String::new(), agent: me(), extra: Default::default(), aside: false, adjusts: false,
        })
        .unwrap();
    let args = |w: Value| json!({"project": p, "version": v["id"], "values": w});
    let try_it = |w: f64| s.call("version.try", &args(json!({"W": w})));
    assert_eq!(try_it(2.0).unwrap_err().code, "permission");
    s.call("project.permit", &json!({"project": p, "permission": "build", "allow": true})).unwrap();
    for bad in [json!({"X": 1}), json!({"W": "1"}), json!(null)] {
        assert_eq!(s.call("version.try", &args(bad)).unwrap_err().code, "error");
    }
    let t = Instant::now();
    std::thread::scope(|sc| {
        let slow = sc.spawn(|| try_it(2.0));
        std::thread::sleep(Duration::from_millis(200));
        // The last argument is the folder given with --out.
        engine(&d, "for d; do :; done; printf glb > \"$d\"/model.glb; echo '{\"changed\":[\"a\"]}' > \"$d\"/info.json");
        let r = try_it(3.0).unwrap();
        assert_eq!(r["changed"], json!(["a"]));
        assert_eq!(s.blob(&p, "try", r["glb"].as_str().unwrap()).unwrap(), b"glb");
        assert!(s.blob(&p, "try", r["glb"].as_str().unwrap()).is_err(), "handed over once");
        assert_eq!(slow.join().unwrap().unwrap_err().code, "superseded");
    });
    assert!(t.elapsed() < Duration::from_secs(10));
    assert_eq!(std::fs::read_dir(d.0.join("p/.geomeshy/tmp")).unwrap().count(), 0);
    assert!(store.operations().is_empty(), "a trial is not history");
    engine(&d, "echo 'error: line 3' >&2; exit 1");
    assert_eq!(try_it(3.0).unwrap_err().message, "line 3");
    std::fs::write(d.0.join("p/m.rhai"), "const W = 1.0; // edited").unwrap();
    assert_eq!(s.call("version.adjust", &args(json!({"W": 2}))).unwrap_err().code, "stale");
}

#[test]
fn requests_are_checked() {
    assert_eq!(unbase64("aGVsbG8=").unwrap(), b"hello");
    assert!(unbase64("a b").is_none() && unbase64("é").is_none());
    let d = dir();
    let s = Service::new(None, Some(d.0.join("c")));
    let p = open(&s, &d);
    for bad in [json!({"point": {"position": [1, 2], "normal": [0, 0, 1]}}), json!({"picture": "aGVsbG8="}), json!({"version": "../x"})] {
        let mut q = json!({"project": p, "text": "x", "version": "ver-0"});
        q.as_object_mut().unwrap().extend(bad.as_object().unwrap().clone());
        assert!(s.call("request.create", &q).is_err());
    }
    // A reference asks for something new, and is kept once, where a model can name it.
    let from = |b64: &str, version: Value| s.call("request.create", &json!({"project": p, "text": "x", "version": version, "reference": b64}));
    assert!(from("aGVsbG8=", json!(null)).is_err() && from("iVBORw0KGgoB", json!("ver-0")).is_err());
    assert!(!d.0.join("p/references").exists());
    assert_eq!(from("iVBORw0KGgoB", json!(null)).unwrap()["reference"], json!("references/reference.png"));
    assert_eq!(from("iVBORw0KGgoB", json!(null)).unwrap()["reference"], json!("references/reference.png"));
    assert_eq!(from("iVBORw0KGgoC", json!(null)).unwrap()["reference"], json!("references/reference_2.png"));
}

#[test]
fn the_library_is_paged_and_names_are_checked() {
    let d = dir();
    let s = Service::new(None, Some(d.0.join("c")));
    let p = open(&s, &d);
    let page = |q: Value| s.call("materials.list", &q).unwrap();
    let (a, b) = (page(json!({"limit": 10})), page(json!({"limit": 10, "offset": 10})));
    assert_eq!((a["items"].as_array().unwrap().len(), a["total"].clone()), (10, a["library"].clone()));
    assert_ne!(a["items"][9], b["items"][0]);
    assert_eq!(page(json!({"query": "tijolo", "finish": "plain"}))["items"][0]["id"], page(json!({"query": "brick", "finish": "plain"}))["items"][0]["id"]);
    assert_eq!(page(json!({"offset": 99999}))["items"], json!([]));
    for ok in ["red-brick", "red-brick/normal", "lava/emission"] {
        assert!(s.blob(&p, "material", ok).unwrap().starts_with(b"\x89PNG"), "{ok}");
    }
    for bad in ["nothing", "../red-brick", "red-brick/emission", "red-brick/../x"] {
        assert_eq!(s.blob(&p, "material", bad).unwrap_err().code, "not_found", "{bad}");
    }
}

#[test]
fn created_materials_are_saved_outside_the_project() {
    let d = dir();
    let s = Service::new(None, Some(d.0.join("c")));
    let recipe = "Dragon Hide | brick | 0.8 | 0.03 |  | 2F4A2A 3C5A33 | cols=4 | hide";
    let mine = |s: &Service| s.call("materials.list", &json!({"category": "Mine", "finish": "mossy"})).unwrap();
    assert_eq!(mine(&s)["total"], json!(0));
    assert_eq!(s.call("materials.get", &json!({"id": recipe})).unwrap()["saved"], json!(false));
    for _ in 0..2 {
        assert_eq!(s.call("materials.save", &json!({"id": recipe, "save": true})).unwrap()["saved"], json!(true));
    }
    let file = d.0.join("c/materials.txt");
    std::fs::write(&file, format!("{}from a newer version\n", std::fs::read_to_string(&file).unwrap())).unwrap();
    let again = Service::new(None, Some(d.0.join("c")));
    let r = mine(&again);
    assert_eq!((r["total"].clone(), r["items"][0]["name"].clone()), (json!(1), json!("Dragon Hide")));
    assert_eq!(again.call("materials.list", &json!({"query": "dragon hide"})).unwrap()["items"][0]["saved"], json!(true));
    assert!(again.call("materials.save", &json!({"id": "red-brick", "save": true})).is_err());
    again.call("materials.save", &json!({"id": recipe, "save": false})).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "from a newer version\n");
}

#[test]
fn a_reference_picture_is_kept_next_to_the_model() {
    let d = dir();
    let s = Service::new(None, Some(d.0.join("c")));
    let p = open(&s, &d);
    let store = Store::open(&d.0.join("p")).unwrap();
    let source = r#"const MATERIALS = #{ cloth: #{ color: 0x112233 } }; const REFERENCE = #{ image: "../sheet.png", height: 1.0, views: [] };"#;
    std::fs::create_dir_all(d.0.join("p/people")).unwrap();
    std::fs::write(d.0.join("p/people/m.rhai"), source).unwrap();
    let (v, _) = store
        .record_version(geomeshy_project::VersionInput {
            model: "people/m.rhai".into(), title: "M".into(), source: source.into(), imports: vec![], files: Default::default(), report: json!({}),
            parent: None, operation: String::new(), agent: me(), extra: Default::default(), aside: false, adjusts: false,
        })
        .unwrap();
    let id = v["id"].as_str().unwrap();
    let r = s.call("version.character", &json!({"project": p, "version": id})).unwrap();
    assert_eq!((&r["measures"][0]["name"], &r["measures"][0]["group"], &r["reference"]["height"]), (&json!("MATERIALS.cloth.color"), &json!("color"), &json!(1.0)));
    // Only pictures, only those the model names, only inside the project.
    std::fs::write(d.0.join("p/sheet.png"), b"\x89PNG\r\n\x1a\n").unwrap();
    assert!(s.blob(&p, "reference", &format!("{id}/../sheet.png")).is_ok());
    std::fs::write(d.0.join("p/sheet.png"), b"secret").unwrap();
    assert!(s.blob(&p, "reference", &format!("{id}/../sheet.png")).is_err());
    assert_eq!(s.blob(&p, "reference", &format!("{id}/m.rhai")).unwrap_err().code, "not_found");
    let save = |b64: &str| s.call("reference.save", &json!({"project": p, "version": id, "picture": b64}));
    let (one, two) = ("iVBORw0KGgoB", "iVBORw0KGgoC");
    assert_eq!(save(one).unwrap(), "m_reference.png");
    assert_eq!(save(one).unwrap(), "m_reference.png", "the same picture is not copied twice");
    assert_eq!(save(two).unwrap(), "m_reference_2.png");
    assert!(save("c2VjcmV0").is_err());
    assert_eq!(std::fs::read(d.0.join("p/people/m_reference.png")).unwrap(), b"\x89PNG\r\n\x1a\n\x01");
    let view = |image: &str| {
        let v = json!({"height": 1.0, "view": "front", "image": image, "center": 5, "floor": 9, "top": 1});
        checked_values(&store, &store.version(id).unwrap(), &json!({"reference": v}))
    };
    assert_eq!(view("m_reference.png").unwrap(), json!({}));
    assert!(view("none.png").is_err() && view("../../../x.png").is_err());
    let picture = || s.call("picture.save", &json!({"project": p, "version": id, "picture": one})).unwrap();
    assert_eq!((picture(), picture()), (json!("exports/m/m_v1_1.png"), json!("exports/m/m_v1_2.png")));
}
