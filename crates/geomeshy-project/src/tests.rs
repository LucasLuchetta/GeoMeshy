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
        aside: false,
        adjusts: false,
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
fn finds_models_in_deep_subfolders() {
    let d = dir();
    let deep = "a/b/c/d/e/f/g/h/i";
    std::fs::create_dir_all(d.0.join(deep)).unwrap();
    for p in ["top.geo".to_string(), "a/near.geo".into(), format!("{deep}/far.geo")] {
        std::fs::write(d.0.join(p), "box a 1 1 1 #ffffff 0 0 0").unwrap();
    }
    let s = Store::init(&d.0, None).unwrap();
    let paths: Vec<_> = discover(&s).iter().map(|m| m["path"].as_str().unwrap().to_string()).collect();
    assert_eq!(paths, [format!("{deep}/far.geo"), "a/near.geo".into(), "top.geo".into()]);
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

#[test]
fn knobs_are_found_and_changed_in_place() {
    let src = "// vary(\"no\", 1)\nconst A = vary(\"a\", 0.5); /* vary(\"no\", 2) */\nlet s = \"vary(\\\"no\\\", 3)\";\nfn build() { prevary(\"no\", 1); box(vary( \"n\" , 4 ), vary(\"a\", 0.5), vary(\"e\", 1.0 + x), vary(\"d\", -1e-2)) }\nvary(\"two\", 1); vary(\"two\", 2); // é";
    let k = knobs(src);
    let seen: Vec<_> = k.iter().map(|k| (k.name.as_str(), k.value, k.whole, k.editable)).collect();
    assert_eq!(seen, [("a", 0.5, false, true), ("n", 4.0, true, true), ("e", 0.0, false, false), ("d", -0.01, false, true), ("two", 1.0, true, false)]);
    let out = set_knobs(src, &[("a".into(), 2.0), ("n".into(), 6.4), ("d".into(), 0.125)]).unwrap();
    assert_eq!(out, src.replace("\"a\", 0.5", "\"a\", 2.0").replace("4 )", "6 )").replace("-1e-2", "0.125"));
    assert!(set_knobs(src, &[("e".into(), 1.0)]).is_err() && set_knobs(src, &[("zz".into(), 1.0)]).is_err());
    for broken in ["vary(", "vary(\"", "vary(\"é", "vary(\"a\",", "vary(\"a\", 1", "\"é", "/* é", "vary(\"a\", -)"] {
        assert!(knobs(broken).is_empty() || !knobs(broken)[0].editable, "{broken}");
    }
    let s = sample(&k, &[("a".into(), 0.4, 0.6), ("n".into(), 3.0, 5.0)], 6).unwrap();
    assert_eq!(s.len(), 6);
    for v in &s {
        assert!((0.4..=0.6).contains(&v[0].1) && [3.0, 4.0, 5.0].contains(&v[1].1), "{v:?}");
    }
    assert_eq!(sample(&k, &[("n".into(), 3.0, 5.0)], 9).unwrap().len(), 2, "only as many as there are, without the original");
    assert!(sample(&k, &[("a".into(), 1.0, 0.0)], 2).is_err() && sample(&k, &[], 2).is_err());
}

#[test]
fn a_copy_is_independent_and_an_old_version_can_be_continued() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    let file = |n: &str| std::fs::read_to_string(d.0.join(n)).ok();
    let put = |n: &str, t: &str| std::fs::write(d.0.join(n), t).unwrap();
    let id = |v: &Value| v["id"].as_str().unwrap().to_string();
    let (v1, _) = s.record_version(input("vary(\"w\", 1.0)", "g1", None)).unwrap();
    let (v2, _) = s.record_version(input("vary(\"w\", 2.0)", "g2", Some(id(&v1)))).unwrap();
    assert_eq!(v2["parameters"], json!({"w": {"from": 1.0, "to": 2.0}}));
    let a = v1["asset"].as_str().unwrap();
    s.lock_parts(a, vec!["head".into()]).unwrap();

    put("a_copy.rhai", "mine");
    let c = s.duplicate(&id(&v1), Some("Other"), &me()).unwrap();
    assert_eq!(c["model"], json!("a_copy2.rhai"), "an existing file is never replaced");
    assert_eq!((file("a_copy.rhai").unwrap(), file("a_copy2.rhai").unwrap()), ("mine".into(), "vary(\"w\", 1.0)".into()));
    let copy = s.asset(c["asset"].as_str().unwrap()).unwrap();
    assert_eq!((copy["name"].clone(), copy["origin"]["version"].clone(), copy["locked"].clone()), (json!("Other"), v1["id"].clone(), json!(["head"])));
    assert_eq!(s.asset(a).unwrap()["current"], v2["id"]);

    // Work that was never built survives.
    put("a.rhai", "unbuilt work");
    let r = s.continue_from(&id(&v1), &me()).unwrap();
    assert_eq!(file(r["kept"].as_str().unwrap()).unwrap(), "unbuilt work");
    assert_eq!(file("a.rhai").unwrap(), "vary(\"w\", 1.0)");
    assert_eq!(s.asset(a).unwrap()["current"], v1["id"]);
    assert_eq!(s.continue_from(&id(&v2), &me()).unwrap()["kept"], Value::Null, "that source is a version already");
    s.continue_from(&id(&v1), &me()).unwrap();
    let (v3, _) = s.record_version(input("three", "g3", s.asset(a).unwrap()["current"].as_str().map(String::from))).unwrap();
    assert_eq!((v3["number"].clone(), v3["parent"].clone()), (json!(3), v1["id"].clone()), "a branch");

    // Set aside: in the history, not current, and only once.
    let aside = || VersionInput { aside: true, ..input("four", "g4", None) };
    let (v4, new) = s.record_version(aside()).unwrap();
    assert!(new && !s.record_version(aside()).unwrap().1);
    assert_eq!(s.asset(a).unwrap()["current"], v3["id"]);
    assert_eq!(v4["number"], json!(4));
    assert!(s.operations().iter().all(|o| o["state"] == json!("completed")));
}

#[test]
fn copies_bring_their_imports_and_shared_files_are_not_rolled_back() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    std::fs::create_dir_all(d.0.join("m/lib")).unwrap();
    std::fs::write(d.0.join("m/lib/arm.rhai"), "old").unwrap();
    std::fs::write(d.0.join("m/a.rhai"), "src").unwrap();
    let make = |lib: &str| VersionInput { model: "m/a.rhai".into(), imports: vec![("m/lib/arm.rhai".into(), lib.into())], ..input("src", lib, None) };
    let (v, _) = s.record_version(make("old")).unwrap();
    std::fs::write(d.0.join("m/lib/arm.rhai"), "new").unwrap();
    let id = v["id"].as_str().unwrap();
    assert!(s.continue_from(id, &me()).unwrap_err().contains("duplicate"));
    let c = s.duplicate(id, None, &me()).unwrap();
    assert_eq!(c["model"], json!("m/a_copy/a_copy.rhai"));
    assert_eq!(std::fs::read(d.0.join("m/a_copy/lib/arm.rhai")).unwrap(), b"old");
    std::fs::remove_file(d.0.join("m/lib/arm.rhai")).unwrap();
    s.continue_from(id, &me()).unwrap();
    assert_eq!(std::fs::read(d.0.join("m/lib/arm.rhai")).unwrap(), b"old");
}

#[test]
fn a_hostile_record_cannot_write_elsewhere() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    let (v, _) = s.record_version(input("x", "g", None)).unwrap();
    let id = v["id"].as_str().unwrap();
    let p = d.0.join(format!(".geomeshy/assets/{}.json", v["asset"].as_str().unwrap()));
    for bad in ["../evil.rhai", "/tmp/evil.rhai", ".bashrc", ".geomeshy/x.rhai", "a.sh"] {
        let mut a: Value = read_json(&p).unwrap();
        a["model"] = json!(bad);
        write_json(&p, &a).unwrap();
        assert!(s.continue_from(id, &me()).is_err() && s.duplicate(id, None, &me()).is_err(), "{bad}");
    }
}

#[test]
fn constants_are_values_too() {
    let src = "const TALL = 1.5; // m\nconst N=4; const TEAL = 0x316c71; const RULER = 0.2;\nconst LIST = [1, 2]; const E = 1.0 + 2.0; const LONG = 0x316c7100;\nfn build() { const INNER = 3; box(global::TALL, 1, 1) }\nconst NEG = -0.5;";
    let k = knobs(src);
    let seen: Vec<_> = k.iter().map(|k| (k.name.as_str(), k.value, k.whole, k.color)).collect();
    assert_eq!(seen, [("TALL", 1.5, false, false), ("N", 4.0, true, false), ("TEAL", 0x316c71 as f64, true, true), ("NEG", -0.5, false, false)]);
    let out = set_knobs(src, &[("TALL".into(), 2.0), ("TEAL".into(), 255.0), ("NEG".into(), 1.0)]).unwrap();
    assert!(out.contains("const TALL = 2.0; // m") && out.contains("TEAL = 0x0000FF;") && out.ends_with("NEG = 1.0;"));
    assert!(set_knobs(src, &[("TEAL".into(), 1e9)]).is_err() && set_knobs(src, &[("INNER".into(), 1.0)]).is_err());
    assert!(sample(&k, &[("TEAL".into(), 0.0, 9.0)], 2).is_err(), "colors have no range");
    assert!(!knobs("const A = 1; vary(\"A\", 1)")[0].name.is_empty() && !knobs("const A = 0x000001; vary(\"A\", 1)")[0].editable);
    for broken in ["const", "const A", "const A =", "const A = 0x", "const A = 0xé", "const é = 1;", "}}} const A = 1"] {
        assert!(knobs(broken).is_empty(), "{broken}");
    }
}

#[test]
fn adjustments_write_the_model_only_when_it_is_untouched() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    let put = |t: &str| std::fs::write(d.0.join("a.rhai"), t).unwrap();
    let id = |v: &Value| v["id"].as_str().unwrap().to_string();
    put("const W = 1.0;");
    let (v1, _) = s.record_version(input("const W = 1.0;", "g1", None)).unwrap();
    let adjust = |w: &str, g: &str, parent: String| s.record_version(VersionInput { adjusts: true, ..input(w, g, Some(parent)) }).unwrap().0;
    let v2 = adjust("const W = 2.0;", "g2", id(&v1));
    assert_eq!(std::fs::read_to_string(d.0.join("a.rhai")).unwrap(), "const W = 2.0;");
    assert_eq!(s.assets()[0]["current"], v2["id"]);
    put("const W = 2.0; // the agent was here");
    let v3 = adjust("const W = 3.0;", "g3", id(&v2));
    assert_eq!((v3["conflict"].clone(), s.assets()[0]["current"].clone()), (json!(true), v2["id"].clone()));
    assert!(std::fs::read_to_string(d.0.join("a.rhai")).unwrap().ends_with("here"));
    put("const W = 2.0;");
    assert_eq!(adjust("const W = 4.0;", "g4", id(&v1))["conflict"], json!(true), "the parent is no longer current");
}

#[test]
fn a_request_for_one_agent_is_not_taken_by_another() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    let (v1, _) = s.record_version(input("one", "g1", None)).unwrap();
    let ask = |to: Option<&str>| s.ask(NewRequest { text: "x".into(), version: v1["id"].as_str().map(String::from), file: None, parts: vec![], point: None, picture: None, reference: None, to: to.map(String::from) });
    let (one, two) = (Session::connect(&s, "one", "1").unwrap(), Session::connect(&s, "two", "1").unwrap());
    assert!(ask(Some("")).is_err() && ask(Some("a\nb")).is_err());
    let first = ask(Some("two")).unwrap()["id"].clone();
    let second = ask(None).unwrap()["id"].clone();
    assert_eq!((s.waiting_requests(&one.actor()), s.waiting_requests(&two.actor())), (1, 2));
    assert_eq!(s.take_request(&one.actor()).unwrap().unwrap().0["id"], second, "the older one is not for it");
    assert!(s.take_request(&one.actor()).unwrap().is_none());
    assert_eq!(s.take_request(&two.actor()).unwrap().unwrap().0["id"], first);
    assert!(s.direct_request(first.as_str().unwrap(), None).is_err(), "taken");
    drop(two);
    assert!(s.take_request(&one.actor()).unwrap().is_none(), "still for the one that left");
    s.direct_request(first.as_str().unwrap(), None).unwrap();
    assert_eq!(s.take_request(&one.actor()).unwrap().unwrap().0["id"], first);
}

#[test]
fn requests_reach_one_agent_and_survive_it() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    let (v1, _) = s.record_version(input("one", "g1", None)).unwrap();
    let ask = |text: &str| s.ask(NewRequest { text: text.into(), version: v1["id"].as_str().map(String::from), file: None, parts: vec!["lid".into()], point: None, picture: Some(b"png".to_vec()), reference: None, to: None });
    assert!(ask("  \n").is_err());
    let r = ask("rounder\u{7} lid\nplease").unwrap();
    assert_eq!(r["text"], json!("rounder lid\nplease"));
    let id = r["id"].as_str().unwrap();
    let one = Session::connect(&s, "one", "1").unwrap();
    let (got, picture) = s.take_request(&one.actor()).unwrap().unwrap();
    assert_eq!((got["id"].clone(), picture.unwrap()), (json!(id), b"png".to_vec()));
    let two = Session::connect(&s, "two", "1").unwrap();
    assert!(s.take_request(&two.actor()).unwrap().is_none(), "taken once");
    assert!(s.finish_request(id, &two.actor(), true, "done").is_err());
    drop(one);
    assert_eq!(s.requests()[0]["state"], json!("waiting"), "its agent is gone");
    s.take_request(&two.actor()).unwrap().unwrap();
    let (v2, _) = s.record_version(VersionInput { agent: two.actor(), ..input("two", "g2", None) }).unwrap();
    let r = s.finish_request(id, &two.actor(), true, "Rounder now").unwrap();
    assert_eq!((r["state"].clone(), r["result_version"].clone()), (json!("done"), v2["id"].clone()));
    assert!(s.finish_request(id, &two.actor(), true, "again").is_err() && s.withdraw_request(id).is_err());
    let id = ask("other").unwrap()["id"].as_str().unwrap().to_string();
    s.take_request(&two.actor()).unwrap().unwrap();
    s.withdraw_request(&id).unwrap();
    assert!(s.finish_request(&id, &two.actor(), true, "x").unwrap_err().contains("withdrew"));
    assert!(s.withdraw_request("../../x").is_err());
    for i in 0..20 {
        ask(&i.to_string()).unwrap();
    }
    assert!(ask("one too many").is_err());
}

#[test]
fn models_of_other_programs_are_found_with_their_files() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    std::fs::create_dir_all(d.0.join("cars/red/Textures")).unwrap();
    std::fs::create_dir_all(d.0.join("cars/maps")).unwrap();
    for f in ["cars/red/car.FBX", "cars/red/Textures/Paint.PNG", "cars/red/car data.bin", "cars/maps/a.jpg", "cars/notes.txt", "cars/red/car.mtl"] {
        std::fs::write(d.0.join(f), "x").unwrap();
    }
    let all = discover(&s);
    assert_eq!((all.len(), all[0]["path"].clone(), all[0]["modified"].is_u64()), (1, json!("cars/red/car.FBX"), true));
    let names: Vec<String> = ["C:\\work\\paint.png", "../maps/a.jpg", "car%20data.bin", "../../../etc/passwd", "../notes.txt", "none.png", "/etc/passwd"].map(String::from).to_vec();
    let r = super::beside(&s, "cars/red/car.FBX", &names);
    let found: Vec<_> = names.iter().map(|n| r[n].as_str()).collect();
    assert_eq!(found[0].map(str::to_lowercase).as_deref(), Some("cars/red/textures/paint.png"));
    assert_eq!(found[1..], [Some("cars/maps/a.jpg"), Some("cars/red/car data.bin"), None, None, None, None]);
    assert!(super::outside_file(&s, "cars/red/car.FBX").is_ok());
    for bad in ["cars/notes.txt", "../x.glb", ".geomeshy/project.json", "/etc/passwd"] {
        assert!(super::outside_file(&s, bad).is_err(), "{bad}");
    }
}

#[test]
fn something_new_can_be_asked_for() {
    let d = dir();
    let s = Store::init(&d.0, None).unwrap();
    std::fs::write(d.0.join("car.fbx"), "x").unwrap();
    let ask = |file: Option<&str>| s.ask(NewRequest { text: "a chair".into(), version: None, file: file.map(String::from), parts: vec![], point: None, picture: None, reference: None, to: None });
    let one = Session::connect(&s, "one", "1").unwrap();
    let r = ask(None).unwrap();
    assert!(r["asset"].is_null() && r["version"].is_null() && r["file"].is_null());
    s.take_request(&one.actor()).unwrap().unwrap();
    let (v, _) = s.record_version(VersionInput { agent: one.actor(), ..input("chair", "g", None) }).unwrap();
    let r = s.finish_request(r["id"].as_str().unwrap(), &one.actor(), true, "Here").unwrap();
    assert_eq!((r["result_version"].clone(), r["result_asset"].clone()), (v["id"].clone(), v["asset"].clone()));
    assert_eq!(ask(Some("car.fbx")).unwrap()["file"], json!("car.fbx"));
    assert!(ask(Some("../x")).is_err() && ask(Some("none.fbx")).is_err());
}
