//! A small project to try the Studio with. It is written to a new folder.

use std::path::{Path, PathBuf};

const FILES: [(&str, &str); 2] = [("lantern.rhai", include_str!("../demo/lantern.rhai")), ("README.md", include_str!("../demo/README.md"))];

fn base() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("GEOMESHY_DEMO_DIR").filter(|v| !v.is_empty()) {
        return Some(d.into());
    }
    let home = PathBuf::from(std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?);
    let documents = home.join("Documents");
    Some(if documents.is_dir() { documents } else { home })
}

/// Where the next demo goes: a name that is not used yet.
pub(crate) fn folder() -> Result<PathBuf, String> {
    let base = base().ok_or("your home folder was not found")?;
    let name = |n: u32| base.join(if n == 1 { "GeoMeshy Demo".into() } else { format!("GeoMeshy Demo {n}") });
    (1..1000).map(name).find(|p| p.symlink_metadata().is_err()).ok_or_else(|| "there are too many demo folders".into())
}

pub(crate) fn create() -> Result<PathBuf, String> {
    let dir = folder()?;
    let fail = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    dir.parent().map_or(Ok(()), std::fs::create_dir_all).map_err(|e| fail(&dir, e))?;
    // Fails if the folder appeared in the meantime.
    std::fs::create_dir(&dir).map_err(|e| fail(&dir, e))?;
    for (name, text) in FILES {
        std::fs::write(dir.join(name), text).map_err(|e| fail(&dir, e))?;
    }
    Ok(dir)
}
