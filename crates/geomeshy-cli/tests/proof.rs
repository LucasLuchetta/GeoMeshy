//! `prove` and `verify` with the real program.
use std::path::Path;
use std::process::Command;

fn run(dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_geomeshy")).args(args).current_dir(dir).output().unwrap();
    (o.status.code(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
}

#[test]
fn a_proof_holds_until_a_source_or_a_file_changes() {
    let dir = std::env::temp_dir().join(format!("gm-proof-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("m/lib")).unwrap();
    std::fs::write(dir.join("m/lib/part.rhai"), "fn lid(r) { sphere(r, 24, 12, [0.8, 0.3, 0.2]).move(0, 1.2, 0).named(\"lid\") }").unwrap();
    std::fs::write(dir.join("m/a.rhai"), "import \"lib/part\" as part;\nfn build() { join([box(1, 1, 1).move(0, 0.5, 0).named(\"box\"), part::lid(0.4)]) }").unwrap();
    let photo = ["prove", "photo.json", "photo", "m/a.rhai", "-o", "out/a.png", "--size", "64x64", "--samples", "4", "--pass", "both"];
    let (code, text) = run(&dir, &photo);
    assert_eq!(code, Some(0), "{text}");
    assert!(dir.join("out/a.png").is_file() && dir.join("out/a_clay.png").is_file());
    let (code, text) = run(&dir, &["prove", "build.json", "build", "m/a.rhai", "--out", "out/built"]);
    assert_eq!(code, Some(0), "{text}");
    let proof = std::fs::read_to_string(dir.join("build.json")).unwrap();
    assert!(proof.contains("m/lib/part.rhai") && proof.contains("built/a.glb") && !proof.contains(&dir.display().to_string()), "{proof}");
    for p in ["photo.json", "build.json"] {
        let (code, text) = run(&dir, &["verify", p]);
        assert_eq!(code, Some(0), "{text}");
    }
    // Deleted files are made again; edited ones are found.
    std::fs::remove_file(dir.join("out/a_clay.png")).unwrap();
    assert_eq!(run(&dir, &["verify", "photo.json"]).0, Some(0));
    std::fs::write(dir.join("out/a.png"), "other").unwrap();
    let (code, text) = run(&dir, &["verify", "photo.json"]);
    assert!(code == Some(1) && text.contains("\"different\""), "{text}");
    // A proof that asks for other settings than its files is false.
    std::fs::write(dir.join("false.json"), proof_with(&dir, "--samples=4", "--samples=5")).unwrap();
    std::fs::remove_file(dir.join("out/a.png")).unwrap();
    let (code, text) = run(&dir, &["verify", "false.json"]);
    assert!(code == Some(1) && text.contains("\"different\""), "{text}");
    // Neither other commands nor other places.
    for (a, b) in [("\"photo\"", "\"studio\""), ("\"m/a.rhai\"", "\"../a.rhai\""), ("--samples=4", "--out=x")] {
        std::fs::write(dir.join("bad.json"), proof_with(&dir, a, b)).unwrap();
        assert_eq!(run(&dir, &["verify", "bad.json"]).0, Some(2), "{b}");
    }
    std::fs::write(dir.join("m/lib/part.rhai"), "fn lid(r) { sphere(r) }").unwrap();
    let (code, text) = run(&dir, &["verify", "build.json"]);
    assert!(code == Some(1) && text.contains("m/lib/part.rhai") && text.contains("nothing was run"), "{text}");
    assert_eq!(run(&dir, &["prove", "x.json", "mcp"]).0, Some(2));
    std::fs::remove_dir_all(dir).unwrap();
}

fn proof_with(dir: &Path, a: &str, b: &str) -> String {
    let p = std::fs::read_to_string(dir.join("photo.json")).unwrap();
    assert!(p.contains(a));
    p.replace(a, b)
}
