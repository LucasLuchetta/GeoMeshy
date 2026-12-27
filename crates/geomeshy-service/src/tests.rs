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
