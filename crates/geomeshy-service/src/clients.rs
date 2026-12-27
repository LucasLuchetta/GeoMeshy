//! Connects agents: finds the ones on this computer, gives the MCP configuration of each,
//! and writes or removes it when the user asks.
//!
//! Only files inside the project are written, never the settings an agent keeps in the
//! user's home. In them only the `geomeshy` entry changes, and the file is copied to
//! `.geomeshy/backups` first. A file that cannot be edited safely is left alone.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use geomeshy_project::{scoped, write_atomic, DIR};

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

const TABLE: &str = "[mcp_servers.geomeshy]";

/// The configuration file of an agent inside a project.
fn file_of(id: &str) -> Option<&'static str> {
    match id {
        "claude-code" => Some(".mcp.json"),
        "codex" => Some(".codex/config.toml"),
        "antigravity" => Some(".agents/mcp_config.json"),
        _ => None,
    }
}

/// Whether the agent seems to be installed: its program is in PATH, or its folder in the
/// home of the user exists. Nothing in there is read.
fn detected(id: &str) -> bool {
    let (programs, folders): (&[&str], &[&str]) = match id {
        "claude-code" => (&["claude"], &[".claude"]),
        "codex" => (&["codex"], &[".codex"]),
        "antigravity" => (&["antigravity", "agy"], &[".antigravity", ".gemini/antigravity"]),
        _ => return false,
    };
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    let ends: &[&str] = if cfg!(windows) { &[".exe", ".cmd"] } else { &[""] };
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path).any(|d| programs.iter().any(|p| ends.iter().any(|e| d.join(format!("{p}{e}")).is_file())))
        || home.is_some_and(|h| folders.iter().any(|f| h.join(f).is_dir()))
}

/// What a file holds for GeoMeshy, and the file without it.
struct Parsed {
    entry: Option<String>,
    rest: String,
    /// Nothing else is in the file.
    alone: bool,
}

fn parse_toml(text: &str) -> Result<Parsed, String> {
    // Without a TOML parser only the plain layout is edited. Anything unusual is refused.
    let odd = text.contains("\"\"\"")
        || text.contains("'''")
        || text.lines().map(str::trim_start).any(|l| {
            let own = l.trim_end() == TABLE || l.starts_with("[mcp_servers.geomeshy.");
            l.starts_with("mcp_servers") || l.starts_with("geomeshy") || (l.starts_with('[') && l.contains("geomeshy") && !own)
        });
    if odd {
        return Err("this file needs to be edited by hand".into());
    }
    let (mut entry, mut rest, mut ours) = (String::new(), String::new(), false);
    for l in text.split_inclusive('\n') {
        let t = l.trim();
        if t.starts_with('[') {
            ours = t == TABLE || t.starts_with("[mcp_servers.geomeshy.");
        }
        if ours { entry.push_str(l) } else { rest.push_str(l) }
    }
    let rest = rest.trim_end().to_string();
    Ok(Parsed { entry: (!entry.is_empty()).then(|| entry.trim().replace("\r\n", "\n")), alone: rest.is_empty(), rest })
}

fn parse_json(text: &str) -> Result<Parsed, String> {
    let mut v: Value = if text.trim().is_empty() { json!({}) } else { serde_json::from_str(text).map_err(|e| format!("not valid JSON: {e}"))? };
    let o = v.as_object_mut().ok_or("not a JSON object")?;
    let mut entry = None;
    if let Some(servers) = o.get_mut("mcpServers") {
        let s = servers.as_object_mut().ok_or("mcpServers is not an object")?;
        entry = s.shift_remove("geomeshy").map(|e| e.to_string());
        if s.is_empty() {
            o.shift_remove("mcpServers");
        }
    }
    let alone = o.is_empty();
    Ok(Parsed { entry, alone, rest: v.to_string() })
}

fn parse(id: &str, text: &str) -> Result<Parsed, String> {
    if id == "codex" { parse_toml(text) } else { parse_json(text) }
}

/// The text of the `geomeshy` entry, in the form `parse` gives it.
fn entry(id: &str, engine: &Path, root: &Path, build: bool) -> String {
    let (engine, args) = call(engine, root, build);
    if id == "codex" { toml(&engine, &args) } else { json!({"command": engine, "args": args}).to_string() }
}

fn state(id: &str, engine: &Path, root: &Path) -> Value {
    let Some(file) = file_of(id) else { return Value::Null };
    let text = match scoped(root, file).map(|p| std::fs::read_to_string(&p).map_err(|e| (p.exists(), e))) {
        Ok(Ok(t)) => t,
        Ok(Err((false, _))) => return json!("none"),
        _ => return json!("unreadable"),
    };
    match parse(id, &text) {
        Err(_) => json!("unreadable"),
        Ok(Parsed { entry: None, .. }) => json!("none"),
        Ok(Parsed { entry: Some(e), .. }) if e == entry(id, engine, root, true) => json!("build"),
        Ok(Parsed { entry: Some(e), .. }) if e == entry(id, engine, root, false) => json!("read"),
        Ok(_) => json!("other"),
    }
}

/// Add, replace or (with `build` = `None`) remove GeoMeshy in the file of one agent.
pub(crate) fn write(id: &str, engine: &Path, root: &Path, build: Option<bool>) -> Result<Value, String> {
    let file = file_of(id).ok_or("this agent has no file in the project")?;
    let path = scoped(root, file)?;
    let old = match std::fs::read_to_string(&path) {
        Ok(t) => Some(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("{file}: {e}")),
    };
    let p = parse(id, old.as_deref().unwrap_or_default()).map_err(|e| format!("{file} was not changed: {e}"))?;
    let new = match build {
        None if p.entry.is_none() => return Ok(json!({"file": file, "backup": null})),
        None if p.alone => None,
        None if id == "codex" => Some(p.rest + "\n"),
        Some(b) if id == "codex" => Some(format!("{}{}{}\n", p.rest, if p.alone { "" } else { "\n\n" }, entry(id, engine, root, b))),
        _ => {
            let mut v: Value = serde_json::from_str(&p.rest).map_err(|e| e.to_string())?;
            if let Some(b) = build {
                v["mcpServers"]["geomeshy"] = serde_json::from_str(&entry(id, engine, root, b)).map_err(|e| e.to_string())?;
            }
            Some(serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n")
        }
    };
    let mut backup = Value::Null;
    if let Some(old) = &old {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        let rel = format!("{DIR}/backups/{id}-{now}.{}", if id == "codex" { "toml" } else { "json" });
        std::fs::create_dir_all(root.join(DIR).join("backups")).map_err(|e| e.to_string())?;
        write_atomic(&root.join(&rel), old.as_bytes())?;
        backup = json!(rel);
    }
    match new {
        Some(t) => {
            path.parent().map_or(Ok(()), std::fs::create_dir_all).map_err(|e| format!("{file}: {e}"))?;
            write_atomic(&path, t.as_bytes())?
        }
        None => std::fs::remove_file(&path).map_err(|e| format!("{file}: {e}"))?,
    }
    Ok(json!({"file": file, "backup": backup}))
}

/// Start GeoMeshy as an agent would and ask it about the project. It runs read-only, so it
/// does not show up as a connected agent. The command in a configuration file is not run:
/// somebody else may have written it.
pub(crate) fn test(engine: &Path, root: &Path) -> Result<Value, String> {
    let (program, args) = call(engine, root, false);
    let start = Instant::now();
    let mut child = crate::workers::command(Path::new(&program))
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("{program} could not start: {e}"))?;
    let (send, receive) = mpsc::channel();
    let out = child.stdout.take();
    std::thread::spawn(move || {
        for l in out.into_iter().flat_map(|o| BufReader::new(o).lines()).map_while(Result::ok) {
            if send.send(l).is_err() {
                break;
            }
        }
    });
    let mut talk = || -> Result<Value, String> {
        let input = child.stdin.as_mut().ok_or("no input")?;
        let mut ask = |id: u32, method: &str, params: Value| -> Result<Value, String> {
            writeln!(input, "{}", json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})).map_err(|e| e.to_string())?;
            let line = receive.recv_timeout(Duration::from_secs(10)).map_err(|_| "GeoMeshy did not answer")?;
            let v: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
            Ok(v["result"].clone())
        };
        let hello = ask(1, "initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "GeoMeshy Studio", "version": env!("CARGO_PKG_VERSION")}}))?;
        let r = ask(2, "tools/call", json!({"name": "project_status", "arguments": {}}))?;
        if hello["serverInfo"]["name"] != json!("GeoMeshy") || r["isError"] != json!(false) {
            return Err("GeoMeshy answered, but could not read this project".into());
        }
        Ok(json!({"version": hello["serverInfo"]["version"], "ms": start.elapsed().as_millis() as u64}))
    };
    let r = talk();
    let _ = child.kill();
    let _ = child.wait();
    r
}

/// Program and arguments that start the MCP server for a project.
fn call(engine: &Path, root: &Path, build: bool) -> (String, Vec<String>) {
    // Windows canonical paths start with \\?\, which other programs do not accept.
    let plain = |p: &Path| p.display().to_string().trim_start_matches(r"\\?\").to_string();
    let mut args = vec!["mcp".to_string(), "--workspace".into(), plain(root)];
    if build {
        args.push("--allow-build".into());
    }
    (plain(engine), args)
}

fn toml(engine: &str, args: &[String]) -> String {
    // JSON strings are valid TOML basic strings.
    format!("{TABLE}\ncommand = {}\nargs = {}\ntool_timeout_sec = 900", json!(engine), json!(args))
}

pub(crate) fn setup(engine: &Path, root: &Path, build: bool) -> Value {
    let path = engine;
    let (engine, args) = call(engine, root, build);
    let line = std::iter::once(&engine).chain(&args).map(|a| shell(a)).collect::<Vec<_>>().join(" ");
    let servers = json!({"mcpServers": {"geomeshy": {"command": engine, "args": args}}});
    let pretty = serde_json::to_string_pretty(&servers).unwrap_or_default();
    let toml = toml(&engine, &args);
    let mut list = json!([
        {"id": "claude-code", "name": "Claude Code", "kind": "command", "where": "terminal", "text": format!("claude mcp add geomeshy -- {line}")},
        {"id": "codex", "name": "OpenAI Codex", "kind": "file", "where": "~/.codex/config.toml", "text": toml},
        {"id": "antigravity", "name": "Antigravity", "kind": "file", "where": ".agents/mcp_config.json", "text": pretty},
        {"id": "other", "name": "MCP", "kind": "file", "where": "mcpServers", "text": pretty},
    ]);
    for c in list.as_array_mut().into_iter().flatten() {
        let id = c["id"].as_str().unwrap_or_default().to_string();
        c["detected"] = json!(detected(&id));
        c["file"] = json!(file_of(&id));
        c["state"] = state(&id, path, root);
        // What would be written, for the user to read first.
        c["entry"] = json!(file_of(&id).map(|_| if id == "codex" { toml.clone() } else { pretty.clone() }));
    }
    list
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

    #[test]
    fn only_our_entry_changes_and_there_is_a_backup() {
        let root = std::env::temp_dir().join(format!("gm-clients-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(".codex")).unwrap();
        let root = std::fs::canonicalize(root).unwrap();
        let g = Path::new("/opt/geomeshy");
        let read = |f: &str| std::fs::read_to_string(root.join(f)).unwrap();

        // Codex: other tables, comments and order stay.
        let mine = "model = \"x\" # mine\n\n[mcp_servers.other]\ncommand = \"o\"\n";
        std::fs::write(root.join(".codex/config.toml"), mine).unwrap();
        assert_eq!(state("codex", g, &root), "none");
        let r = write("codex", g, &root, Some(true)).unwrap();
        assert_eq!(read(r["backup"].as_str().unwrap()), mine);
        assert!(read(".codex/config.toml").starts_with(mine));
        assert_eq!(state("codex", g, &root), "build");
        write("codex", g, &root, Some(false)).unwrap();
        assert_eq!((state("codex", g, &root), read(".codex/config.toml").matches("geomeshy]").count()), (json!("read"), 1));
        assert_eq!(state("codex", Path::new("/elsewhere"), &root), "other");
        write("codex", g, &root, None).unwrap();
        assert_eq!(read(".codex/config.toml"), mine);
        for odd in ["mcp_servers = { a = 1 }", "[mcp_servers]\ngeomeshy = {}", "[mcp_servers.\"geomeshy\"]", "a = \"\"\"\n[x]\n\"\"\""] {
            std::fs::write(root.join(".codex/config.toml"), odd).unwrap();
            assert!(write("codex", g, &root, Some(true)).is_err(), "{odd}");
            assert_eq!(read(".codex/config.toml"), odd);
        }

        // JSON: other servers stay; a file we made goes away with the entry.
        std::fs::write(root.join(".mcp.json"), r#"{"z": 1, "mcpServers": {"other": {"command": "o"}}}"#).unwrap();
        write("claude-code", g, &root, Some(true)).unwrap();
        assert_eq!(state("claude-code", g, &root), "build");
        write("claude-code", g, &root, None).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&read(".mcp.json")).unwrap(), json!({"z": 1, "mcpServers": {"other": {"command": "o"}}}));
        std::fs::write(root.join(".mcp.json"), "{ // comment\n}").unwrap();
        assert_eq!(state("claude-code", g, &root), "unreadable");
        assert!(write("claude-code", g, &root, Some(true)).is_err());
        write("antigravity", g, &root, Some(true)).unwrap();
        assert_eq!(state("antigravity", g, &root), "build");
        write("antigravity", g, &root, None).unwrap();
        assert!(!root.join(".agents/mcp_config.json").exists());
        let _ = std::fs::remove_dir_all(root);
    }
}
