use std::path::PathBuf;

use serde_json::{json, Map, Value};

use super::*;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn dir() -> Dir {
    let d = std::env::temp_dir().join(format!("gm-project-{}", nonce_hex(8)));
    std::fs::create_dir_all(&d).unwrap();
    Dir(d)
}
fn me() -> Actor {
    Actor::new("test", "cli")
}
fn input(source: &str, glb: &str, parent: Option<String>) -> VersionInput {
    VersionInput {
        model: "a.rhai".into(),
        title: "A".into(),
        source: source.into(),
        imports: vec![],
        files: [("glb".to_string(), glb.as_bytes().to_vec())].into(),
        report: json!({"triangles": 12, "checks": {}}),
        parent,
        operation: "op".into(),
        agent: me(),
        extra: Map::new(),
    }
}
fn kinds(v: &Value) -> Vec<&str> {
    v["events"].as_array().unwrap().iter().map(|e| e["type"].as_str().unwrap()).collect()
}

#[test]
fn versions_form_a_history_and_share_content() {
    let d = dir();
    let s = Store::init(&d.0, Some("Demo")).unwrap();
    let (v1, new) = s.record_version(input("one", "glb1", None)).unwrap();
    assert!(new);
    assert!(!s.record_version(input("one", "glb1", None)).unwrap().1, "an identical build is not a new version");
    let id1 = v1["id"].as_str().unwrap().to_string();
    let (v2, _) = s.record_version(input("two", "glb1", Some(id1.clone()))).unwrap();
    assert_eq!((v2["number"].clone(), v2["parent"].clone()), (json!(2), json!(id1)));
    assert_eq!(v1["files"]["glb"], v2["files"]["glb"], "equal geometry is stored once");
    let state = s.state().unwrap();
    assert_eq!(state["assets"].as_array().unwrap().len(), 1);
    assert_eq!(state["assets"][0]["version"]["id"], v2["id"]);
    // The first version is untouched.
    assert_eq!(s.version(&id1).unwrap(), v1);
    assert_eq!(s.object(v1["source"].as_str().unwrap()).unwrap(), b"one");
}

#[test]
fn cursor_reads_each_event_once_and_survives_a_torn_line() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    let start = s.cursor().unwrap();
    s.emit("a", json!({}), json!(1)).unwrap();
    let r = s.events_after(&start).unwrap();
    assert_eq!(kinds(&r), ["a"]);
    // A writer that died half way: nothing is returned until the line ends, and the next
    // event is still readable.
    let p = d.0.join(".geomeshy/journal/000001.jsonl");
    let mut text = std::fs::read(&p).unwrap();
    text.extend(b"{\"type\":\"bro");
    std::fs::write(&p, text).unwrap();
    let c = r["cursor"].as_str().unwrap();
    assert_eq!(s.events_after(c).unwrap()["cursor"], json!(c));
    s.emit("b", json!({}), json!(2)).unwrap();
    assert_eq!(kinds(&s.events_after(c).unwrap()), ["b"]);
    assert_eq!(s.events_after("1:999999").unwrap()["reset"], json!(true));
    std::fs::write(d.0.join(".geomeshy/journal/000002.jsonl"), "").unwrap();
    assert_eq!(s.events_after(c).unwrap()["reset"], json!(true), "a closed journal asks for a reload");
    assert!(s.events_after("x").is_err());
}

#[test]
fn concurrent_writers_lose_nothing() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    let start = s.cursor().unwrap();
    std::thread::scope(|sc| {
        for t in 0..8 {
            let s = Store::open(&d.0).unwrap();
            sc.spawn(move || {
                for i in 0..10 {
                    s.record_version(input(&format!("{t}-{i}"), "g", None)).unwrap();
                }
            });
        }
    });
    let a = &s.assets()[0];
    assert_eq!(s.assets().len(), 1);
    assert_eq!(a["versions"], json!(80));
    let mut numbers: Vec<u64> = s.versions(a["id"].as_str().unwrap()).iter().map(|v| v["number"].as_u64().unwrap()).collect();
    numbers.sort();
    assert_eq!(numbers, (1..=80).collect::<Vec<_>>());
    assert_eq!(kinds(&s.events_after(&start).unwrap()).len(), 160);
}

#[test]
fn operations_report_their_end() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    let start = s.cursor().unwrap();
    let op = Operation::begin(&s, &me(), "build", Some("a.rhai")).unwrap();
    op.stage("geometry");
    op.preview(b"glb");
    let id = op.id().to_string();
    assert_eq!(s.preview(&id).unwrap(), b"glb");
    op.complete(None, None);
    drop(Operation::begin(&s, &me(), "build", None).unwrap());
    let queued = Operation::queue(&s, &me(), "build", None).unwrap().hand_over();
    let op = Operation::adopt(&s, &me(), &queued).unwrap();
    assert!(Operation::adopt(&s, &me(), &queued).is_err(), "only one worker may take it");
    op.cancel();
    Operation::close_dead(&s, &queued, "failed", "late").unwrap();
    let states: Vec<_> = s.operations().iter().map(|o| o["state"].as_str().unwrap().to_string()).collect();
    assert_eq!(states, ["completed", "failed", "cancelled"]);
    assert_eq!(kinds(&s.events_after(&start).unwrap()), ["operation.started", "operation.progress", "operation.progress",
        "operation.completed", "operation.started", "operation.failed", "operation.queued", "operation.started", "operation.cancelled"]);
}

#[test]
fn a_dead_process_is_noticed() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    let id = Operation::begin(&s, &me(), "build", None).unwrap().hand_over();
    let p = d.0.join(format!(".geomeshy/operations/{id}.json"));
    let mut r = read_json(&p).unwrap();
    assert_eq!(s.recover().unwrap(), 0, "it is still fresh");
    r["beat"] = json!(1);
    write_json(&p, &r).unwrap();
    assert_eq!(s.operations()[0]["state"], json!("interrupted"));
    assert_eq!((s.recover().unwrap(), s.recover().unwrap()), (1, 0));
}

#[test]
fn sessions_connect_and_leave() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    let a = Session::connect(&s, "claude-code\n", "1").unwrap();
    assert_eq!(s.agents()[0]["name"], json!("claude-code"));
    assert_eq!(a.actor().name, "claude-code");
    drop(a);
    assert!(s.agents().is_empty());
}

#[test]
fn paths_and_ids_stay_inside() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    for bad in ["../x", "/etc/passwd", "a/../../x"] {
        assert!(scoped(s.root(), bad).is_err(), "{bad}");
    }
    assert!(s.asset("../../project").is_err());
    assert!(s.version("ver-../../../../../../x").is_err());
    assert!(s.object("..").is_err());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/etc", d.0.join("link")).unwrap();
        std::os::unix::fs::symlink("/tmp/gm-nothing-here", d.0.join("dangling")).unwrap();
        assert!(scoped(s.root(), "link/passwd").is_err());
        assert!(scoped(s.root(), "dangling").is_err());
    }
}

#[test]
fn finds_models_and_imports() {
    let d = dir();
    std::fs::create_dir_all(d.0.join("m/out")).unwrap();
    std::fs::create_dir_all(d.0.join("target")).unwrap();
    std::fs::write(d.0.join("m/a.rhai"), "import \"lib\" as l;\nfn build() { l::part() }").unwrap();
    std::fs::write(d.0.join("m/lib.rhai"), "import \"deep\" as d;\nfn part() { }").unwrap();
    std::fs::write(d.0.join("m/deep.rhai"), "import \"lib\" as l;").unwrap();
    std::fs::write(d.0.join("m/out/a.glb"), "x").unwrap();
    std::fs::write(d.0.join("target/b.geo"), "box a 1 1 1 #ffffff 0 0 0").unwrap();
    let s = Store::init(&d.0, None).unwrap();
    assert_eq!(discover(&s), [json!({"path": "m/a.rhai", "built": "m/out/a.glb"})]);
    let names: Vec<_> = imports(&s, "m/a.rhai", b"import \"lib\" as l;").into_iter().map(|i| i.0).collect();
    assert_eq!(names, ["m/deep.rhai", "m/lib.rhai"]);
}

#[test]
fn findings_do_not_overclaim() {
    let r = json!({"checks": {"height": {"ok": false, "value": 3, "range": [1, 2]}}, "open_edges": 4, "degenerate_tris": 0});
    let f = findings(&r);
    assert_eq!(f["state"], json!("failed"));
    assert_eq!(f["items"].as_array().unwrap().len(), 2);
    assert_eq!(findings(&json!({"checks": {}}))["items"][0]["code"], json!("no_expectations"));
}

#[test]
fn trash_can_be_undone_and_emptying_keeps_what_is_in_use() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    std::fs::write(d.0.join("a.rhai"), "two").unwrap();
    let (v1, _) = s.record_version(input("one", "shared", None)).unwrap();
    let (v2, _) = s.record_version(input("two", "large old geometry", None)).unwrap();
    let (v3, _) = s.record_version(input("three", "shared", None)).unwrap();
    let a = v1["asset"].as_str().unwrap();
    let glb = |v: &Value| v["files"]["glb"].as_str().unwrap().to_string();

    let row = &s.storage()["assets"][0];
    assert_eq!((row["versions"].clone(), row["old_versions"].clone()), (json!(3), json!(2)));
    // "shared" is still used by the current version, so it does not count.
    assert_eq!(row["old_bytes"], json!("one".len() + "two".len() + "large old geometry".len()));

    s.trash(a, true).unwrap();
    assert_eq!(s.versions(a), [v3.clone()]);
    assert_eq!(s.storage()["trash_bytes"], row["old_bytes"]);
    s.restore(a).unwrap();
    assert_eq!(s.versions(a), [v1.clone(), v2.clone(), v3.clone()]);

    s.trash(a, true).unwrap();
    assert_eq!(json!(s.empty_trash().unwrap()), row["old_bytes"]);
    assert!(s.object(&glb(&v2)).is_err());
    assert_eq!(s.object(&glb(&v3)).unwrap(), b"shared");
    assert!(s.restore(a).is_err());

    // The whole asset, built again while it is in the trash: same identity, next number.
    s.trash(a, false).unwrap();
    assert_eq!(s.state().unwrap()["assets"], json!([]));
    let (v4, _) = s.record_version(input("four", "new", None)).unwrap();
    assert_eq!((v4["asset"].clone(), v4["number"].clone()), (json!(a), json!(4)));
    s.restore(a).unwrap();
    assert_eq!(s.versions(a).len(), 2);
    assert_eq!(s.asset(a).unwrap()["current"], v4["id"]);
    assert_eq!(s.storage()["trash"], json!([]));

    s.trash(a, false).unwrap();
    s.empty_trash().unwrap();
    assert_eq!(s.storage()["assets"], json!([]));
    assert!(s.object(&glb(&v3)).is_err());
    assert_eq!(std::fs::read(d.0.join("a.rhai")).unwrap(), b"two", "model files are never touched");
}

#[test]
fn deleting_refuses_when_it_could_lose_something() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    let (v, _) = s.record_version(input("one", "glb", None)).unwrap();
    let a = v["asset"].as_str().unwrap();
    let op = Operation::begin(&s, &me(), "build", Some("a.rhai")).unwrap();
    assert!(s.trash(a, false).unwrap_err().contains("being built"));
    op.fail("x");
    assert!(s.trash("ast-../../x", false).is_err());
    // A damaged record could need any object.
    std::fs::write(d.0.join(".geomeshy/versions/ver-bad.json"), "{").unwrap();
    s.trash(a, false).unwrap();
    assert!(s.empty_trash().unwrap_err().contains("nothing was deleted"));
    assert!(s.object(v["source"].as_str().unwrap()).is_ok());
    s.restore(a).unwrap();
    #[cfg(unix)]
    {
        let away = dir();
        std::fs::create_dir_all(away.0.join("assets")).unwrap();
        let _ = std::fs::remove_dir_all(d.0.join(".geomeshy/trash"));
        std::os::unix::fs::symlink(&away.0, d.0.join(".geomeshy/trash")).unwrap();
        assert!(s.trash(a, false).unwrap_err().contains("link"));
    }
}

#[test]
fn emptying_while_others_build_breaks_no_version() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    std::thread::scope(|t| {
        for w in 0..3 {
            let s = &s;
            t.spawn(move || {
                for n in 0..15 {
                    // Geometry that comes back after it was deleted is the hard case.
                    s.record_version(input(&format!("{w} {n}"), &format!("glb{}", n % 3), None)).unwrap();
                }
            });
        }
        t.spawn(|| {
            for _ in 0..30 {
                if let Some(a) = s.asset_of("a.rhai") {
                    s.trash(a["id"].as_str().unwrap(), true).unwrap();
                }
                s.empty_trash().unwrap();
            }
        });
    });
    for v in s.versions(s.asset_of("a.rhai").unwrap()["id"].as_str().unwrap()) {
        s.object(v["files"]["glb"].as_str().unwrap()).unwrap();
        s.object(v["source"].as_str().unwrap()).unwrap();
    }
}
