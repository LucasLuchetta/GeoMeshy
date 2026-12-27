//! Ready-to-paste MCP configuration for each agent. Nothing is written to other programs.

use std::path::Path;

use serde_json::{json, Value};

/// One argument for a terminal. Quoted only when it has to be.
fn shell(s: &str) -> String {
    if !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || "-_./:=,".contains(c) || (cfg!(windows) && c == '\\')) {
        s.into()
    } else if cfg!(windows) {
        format!("\"{s}\"")
    } else {
        format!("'{}'", s.replace('\'', r"'\''"))
    }
}

pub(crate) fn setup(engine: &Path, root: &Path, build: bool) -> Value {
    // Windows canonical paths start with \\?\, which other programs do not accept.
    let plain = |p: &Path| p.display().to_string().trim_start_matches(r"\\?\").to_string();
    let engine = plain(engine);
    let mut args = vec!["mcp".to_string(), "--workspace".into(), plain(root)];
    if build {
        args.push("--allow-build".into());
    }
    let line = std::iter::once(&engine).chain(&args).map(|a| shell(a)).collect::<Vec<_>>().join(" ");
    let servers = json!({"mcpServers": {"geomeshy": {"command": engine, "args": args}}});
    let pretty = serde_json::to_string_pretty(&servers).unwrap_or_default();
    // JSON strings are valid TOML basic strings.
    let toml = format!(
        "[mcp_servers.geomeshy]\ncommand = {}\nargs = {}\ntool_timeout_sec = 900",
        json!(engine),
        json!(args)
    );
    json!([
        {"id": "claude-code", "name": "Claude Code", "kind": "command", "where": "terminal", "text": format!("claude mcp add geomeshy -- {line}")},
        {"id": "codex", "name": "OpenAI Codex", "kind": "file", "where": "~/.codex/config.toml", "text": toml},
        {"id": "antigravity", "name": "Antigravity", "kind": "file", "where": ".agents/mcp_config.json", "text": pretty},
        {"id": "other", "name": "MCP", "kind": "file", "where": "mcpServers", "text": pretty},
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_paths_with_spaces() {
        let v = setup(Path::new("/opt/geo meshy/geomeshy"), Path::new("/home/a b/x"), true);
        let text = |i: usize| v[i]["text"].as_str().unwrap().to_string();
        if !cfg!(windows) {
            assert_eq!(text(0), "claude mcp add geomeshy -- '/opt/geo meshy/geomeshy' mcp --workspace '/home/a b/x' --allow-build");
        }
        assert!(text(1).contains("args = [\"mcp\",\"--workspace\",\"/home/a b/x\",\"--allow-build\"]"));
        let json: Value = serde_json::from_str(&text(2)).unwrap();
        assert_eq!(json["mcpServers"]["geomeshy"]["args"][2], "/home/a b/x");
        assert!(!setup(Path::new("g"), Path::new("/x"), false).to_string().contains("allow-build"));
    }
}
