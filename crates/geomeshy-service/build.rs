//! Embed the built interface (`studio/dist`) when it exists. Building the engine never
//! needs Node; without the folder the page explains how to build it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn main() {
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../studio/dist");
    println!("cargo:rerun-if-changed={}", dist.display());
    println!("cargo:rerun-if-changed=build.rs");
    let mut files = Vec::new();
    walk(&dist, &mut files);
    let mut code = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for f in files {
        let name = f.strip_prefix(&dist).unwrap().to_string_lossy().replace('\\', "/");
        let full = std::fs::canonicalize(&f).unwrap();
        let _ = writeln!(code, "    ({name:?}, include_bytes!({:?})),", full.display().to_string());
    }
    code += "];\n";
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("ui.rs"), code).unwrap();
}
