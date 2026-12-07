//! Static run inspector. No server, uploads or code execution.

use std::path::PathBuf;

use geomeshy_export::viewer::escape;

use crate::Run;

fn quote(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

pub fn generate(run: &Run) -> Result<PathBuf, String> {
    let state = run.status()?;
    let mut sections = String::new();
    for item in state["history"].as_array().into_iter().flatten() {
        let rid = item["id"].as_str().unwrap_or("");
        let event = item["event"].as_str().unwrap_or("");
        if event != "candidate" {
            sections += &format!(
                "<p><b>{}</b> {}: {}</p>",
                escape(event),
                escape(rid),
                escape(item["evidence"].as_str().unwrap_or(""))
            );
            continue;
        }
        let meta = run.metadata(rid)?;
        let model = meta["model"].as_str().unwrap_or("");
        let source = meta["source"].as_str().unwrap_or("source.rhai.txt");
        let (stem, prefix) = (quote(model), format!("{}/", quote(rid)));
        let links: Vec<String> = [
            ("html", "Orbit viewer"),
            ("glb", "GLB"),
            ("obj", "OBJ"),
            ("stl", "STL"),
            ("json", "Metrics"),
        ]
        .iter()
        .map(|(ext, label)| format!("<a href=\"{prefix}{stem}.{ext}\">{label}</a>"))
        .collect();
        sections += &format!(
            "<section><h2>{} · {}</h2><p>{}</p><img loading=\"lazy\" alt=\"Fixed-view render\" src=\"{prefix}{stem}.png\"><p>{} · <a href=\"{prefix}{}\">Source</a></p><details><summary>Diagnostics and scope</summary><pre>{}</pre></details></section>",
            escape(model),
            escape(rid),
            if meta["ok"] == serde_json::json!(true) { "Checks passed" } else { "Checks failed" },
            escape(source),
            links.join(" · "),
            escape(&serde_json::to_string_pretty(&meta).unwrap_or_default())
        );
    }
    let s = |k: &str| state[k].as_str().unwrap_or("none").to_string();
    let page = format!(
        r#"<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>GeoMeshy Studio</title><style>
body{{font:16px system-ui;background:#101820;color:#e9eef2;max-width:1100px;margin:30px auto;padding:0 20px}}
section{{border:1px solid #495563;border-radius:12px;padding:18px;margin:16px 0}}
img{{max-width:100%;height:auto}} a{{color:#8dd6fa}} pre{{white-space:pre-wrap;overflow-wrap:anywhere}}
</style><h1>GeoMeshy Studio</h1><p>Accepted: {} · Pending: {}</p><p>Static review of local artifacts. Orbit viewer may need network access for Three.js.</p>{sections}</html>"#,
        escape(&s("accepted")),
        escape(&s("pending"))
    );
    let path = run.root.join("studio.html");
    std::fs::write(&path, page).map_err(|e| e.to_string())?;
    Ok(path)
}
