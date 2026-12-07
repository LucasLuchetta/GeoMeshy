//! Self-contained HTML viewer (Three.js from a CDN, model embedded as base64 GLB).

use std::path::Path;

use geomeshy_mesh::Mesh;

use crate::{base64, to_glb, Result};

const TEMPLATE: &str = include_str!("viewer.html");

/// Escape text for HTML content and attributes (like Python `html.escape`).
pub fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#x27;"),
            _ => o.push(c),
        }
    }
    o
}

/// `1234567` -> `1,234,567`.
pub fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn render_html(m: &Mesh, title: &str, glb: Option<&[u8]>) -> String {
    let owned;
    let bytes = match glb {
        Some(b) => b,
        None => {
            owned = to_glb(m);
            &owned
        }
    };
    TEMPLATE
        .replace("{title}", &escape(title))
        .replace("{tris}", &thousands(m.f.len()))
        .replace("{b64}", &base64(bytes))
}

pub fn html(m: &Mesh, path: &Path, title: &str, glb: Option<&[u8]>) -> Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(path, render_html(m, title, glb))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_embeds_model() {
        let m = geomeshy_mesh::prims::box_(1.0, 1.0, 1.0, [0.5; 3]);
        let page = render_html(&m, "a <b>", None);
        assert!(page.contains("a &lt;b&gt; · GeoMeshy"));
        assert!(page.contains("12 triangles"));
        assert!(!page.contains("{b64}"));
        assert_eq!(thousands(1234567), "1,234,567");
    }
}
