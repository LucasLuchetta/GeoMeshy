//! Beauty shots with real-time PBR (three.js in headless Edge/Chrome).
//!
//! The CPU renderer is for the critique loop: fast, deterministic, no dependencies.
//! This one is for presentation: perspective, soft shadows, ACES tone mapping, sky
//! and fog. It needs Chrome or Edge installed (or `GEOMESHY_BROWSER`).

use std::path::{Path, PathBuf};
use std::process::Command;

use geomeshy_export::{base64, to_glb};
use geomeshy_mesh::Mesh;
use serde_json::{json, Map, Value};

use crate::Image;

const PAGE: &str = include_str!("../web/beauty.html");
const SCENE_PAGE: &str = include_str!("../web/scene.html");
const SCENE_JS: &str = include_str!("../web/scene.js");
const THREE: &str = include_str!("../web/vendor/three/three.module.js");
const GLTF: &str = include_str!("../web/vendor/three/addons/loaders/GLTFLoader.js");
const BGU: &str = include_str!("../web/vendor/three/addons/utils/BufferGeometryUtils.js");
const THREE_LICENSE: &str = include_str!("../web/vendor/three/LICENSE.txt");

const CANDIDATES: [&str; 8] = [
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "google-chrome",
    "chromium",
    "chromium-browser",
    "microsoft-edge",
];

fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

pub fn browser() -> Result<PathBuf, String> {
    for var in ["GEOMESHY_BROWSER", "MESHCRAFT_BROWSER"] {
        if let Some(b) = std::env::var_os(var) {
            return Ok(PathBuf::from(b));
        }
    }
    for c in CANDIDATES {
        let p = Path::new(c);
        if p.is_file() {
            return Ok(p.to_path_buf());
        }
        if let Some(p) = which(c) {
            return Ok(p);
        }
    }
    Err("Chrome or Edge not found: set GEOMESHY_BROWSER".into())
}

/// Camera, light and sky settings. Unset fields use the page defaults.
#[derive(Clone, Debug)]
pub struct Shot {
    pub yaw: f64,
    pub pitch: f64,
    pub size: (usize, usize),
    pub budget_ms: u64,
    /// Extra job fields passed to the page: dist, target, fov, sun, sky, fog, exposure,
    /// hemi, sunPower, shadowRadius, shadowCenter.
    pub extra: Map<String, Value>,
    /// The model's `const SCENE`: switches to the scene renderer (docs/scene.md).
    pub scene: Option<Value>,
    /// Use the machine's GPU instead of the reproducible software rasterizer.
    pub gpu: bool,
}

impl Default for Shot {
    fn default() -> Self {
        Shot {
            yaw: 35.0,
            pitch: 35.0,
            size: (1600, 900),
            budget_ms: 60_000,
            extra: Map::new(),
            scene: None,
            gpu: false,
        }
    }
}

pub fn shot(m: &Mesh, out: &Path, s: &Shot) -> Result<PathBuf, String> {
    let mut job = json!({
        "width": s.size.0, "height": s.size.1, "yaw": s.yaw, "pitch": s.pitch, "fov": 30,
        "sun": [-0.5, 0.8, 0.45], "sky": ["#7fb6e0", "#dcecf2"], "exposure": 1.05, "sunPower": 3.0,
    });
    for (k, v) in &s.extra {
        if !v.is_null() {
            job[k] = v.clone();
        }
    }
    if let Some(scene) = &s.scene {
        job["scene"] = scene.clone();
    }
    job["glb"] = json!(base64(&to_glb(m)));

    let tmp = std::env::temp_dir().join(format!(
        "geomeshy-beauty-{}-{}",
        std::process::id(),
        nonce()
    ));
    let res = (|| -> Result<PathBuf, String> {
        let io = |e: std::io::Error| e.to_string();
        let vendor = tmp.join("vendor/three");
        std::fs::create_dir_all(vendor.join("addons/loaders")).map_err(io)?;
        std::fs::create_dir_all(vendor.join("addons/utils")).map_err(io)?;
        std::fs::write(
            tmp.join("beauty.html"),
            if s.scene.is_some() { SCENE_PAGE } else { PAGE },
        )
        .map_err(io)?;
        std::fs::write(tmp.join("scene.js"), SCENE_JS).map_err(io)?;
        std::fs::write(vendor.join("three.module.js"), THREE).map_err(io)?;
        std::fs::write(vendor.join("LICENSE.txt"), THREE_LICENSE).map_err(io)?;
        std::fs::write(vendor.join("addons/loaders/GLTFLoader.js"), GLTF).map_err(io)?;
        std::fs::write(vendor.join("addons/utils/BufferGeometryUtils.js"), BGU).map_err(io)?;
        std::fs::write(tmp.join("job.js"), format!("window.JOB={job};")).map_err(io)?;
        if let Some(d) = out.parent() {
            std::fs::create_dir_all(d).map_err(io)?;
        }
        let out = std::path::absolute(out).map_err(io)?;
        let page = std::path::absolute(tmp.join("beauty.html")).map_err(io)?;
        let url = format!(
            "file:///{}",
            page.to_string_lossy()
                .replace('\\', "/")
                .trim_start_matches('/')
        );
        let _ = std::fs::remove_file(&out);
        Command::new(browser()?)
            .args([
                "--headless=new",
                "--allow-file-access-from-files",
                "--hide-scrollbars",
            ])
            .args(if s.gpu {
                &["--ignore-gpu-blocklist"][..]
            } else {
                &["--use-angle=swiftshader", "--enable-unsafe-swiftshader"][..]
            })
            .arg(format!(
                "--window-size={},{}",
                s.size.0 + 200,
                s.size.1 + 300
            ))
            .arg(format!("--virtual-time-budget={}", s.budget_ms))
            .arg(format!("--screenshot={}", out.display()))
            .arg(url)
            .output()
            .map_err(|e| format!("browser failed: {e}"))?;
        if !out.exists() {
            return Err("beauty render failed (no screenshot written)".into());
        }
        // the canvas sits top-left; crop off the rest of the window
        let im = Image::load(&out)?;
        im.crop(0, 0, s.size.0, s.size.1).save(&out).map_err(io)?;
        Ok(out)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    res
}

fn nonce() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}
