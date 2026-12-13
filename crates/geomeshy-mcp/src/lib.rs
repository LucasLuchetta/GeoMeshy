//! Local MCP server (stdio, newline-delimited JSON-RPC 2.0). Only run it against a
//! trusted workspace.
//!
//! By default it only exposes reading. `allow_build` enables building model files
//! and mutating local modeling runs. Models are sandboxed Rhai scripts (no file,
//! network or process access), but builds still write artifacts inside the workspace.

use std::io::{BufRead, Write};
use std::path::{Component, Path, PathBuf};

use geomeshy_workflow::{read_json, studio, Run};
use serde_json::{json, Value};

pub const PROTOCOL: &str = "2025-06-18";

pub struct Server {
    root: PathBuf,
    allow_build: bool,
}

fn tool(name: &str, description: &str, props: Value, required: &[&str]) -> Value {
    json!({"name": name, "description": description,
           "inputSchema": {"type": "object", "properties": props, "required": required, "additionalProperties": false}})
}

impl Server {
    pub fn new(workspace: &Path, allow_build: bool) -> Result<Server, String> {
        let root = std::fs::canonicalize(workspace)
            .map_err(|e| format!("{}: {e}", workspace.display()))?;
        if !root.is_dir() {
            return Err("workspace must be a directory".into());
        }
        Ok(Server { root, allow_build })
    }

    /// Resolve a workspace-relative path; reject absolute paths and escapes.
    pub fn scoped(&self, path: &str) -> Result<PathBuf, String> {
        let rel = Path::new(path);
        if rel.is_absolute()
            || rel
                .components()
                .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err("use workspace-relative paths without '..'".into());
        }
        let full = self.root.join(rel);
        // existing paths (and symlinks) must still resolve inside the workspace
        let mut probe = full.clone();
        while !probe.exists() {
            if !probe.pop() {
                break;
            }
        }
        let real = std::fs::canonicalize(&probe).map_err(|e| e.to_string())?;
        if !real.starts_with(&self.root) {
            return Err("path escapes workspace".into());
        }
        Ok(full)
    }

    pub fn tools(&self) -> Vec<Value> {
        let s = json!({"type": "string"});
        let list = json!({"type": "array", "items": {"type": "string"}});
        let mut t = vec![
            tool("discover_tools", "Discover native Rhai geometry capabilities before writing a model. Search by intent (face, smoothing, repair, hair, cloth, animation) or exact function name; returns documentation, examples and registration lines. Empty query lists categories. Read-only; does not execute geometry.", json!({"query": {"type":"string"}}), &[]),
            tool(
                "run_status",
                "Inspect the accepted and pending revisions of a local run.",
                json!({"run": s}),
                &["run"],
            ),
            tool(
                "inspect_revision",
                "Read the geometric report and diagnostics for a revision.",
                json!({"run": s, "revision": s}),
                &["run", "revision"],
            ),
        ];
        if self.allow_build {
            t.extend([
                tool("init_run", "Initialize a new run from a workspace-relative JSON plan.", json!({"run": s, "plan": s}), &["run", "plan"]),
                tool(
                    "build_candidate",
                    "Build a .geo or .rhai model and validate the candidate geometry against the plan and the accepted revision.",
                    json!({"run": s, "model": s, "changes": list, "removals": list}),
                    &["run", "model"],
                ),
                tool("decide_candidate", "Accept or reject after visual review; a failed gate cannot be accepted.", json!({"run": s, "accept": {"type": "boolean"}, "evidence": s}), &["run", "accept", "evidence"]),
                tool("finish_run", "Finish after every planned component is present.", json!({"run": s}), &["run"]),
                tool("open_studio", "Generate the local static inspector and return its file path.", json!({"run": s}), &["run"]),
            ]);
        }
        t
    }

    fn call(&self, name: &str, a: &Value) -> Result<Value, String> {
        let s = |k: &str| {
            a.get(k)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("missing string argument \"{k}\""))
        };
        let list = |k: &str| -> Option<Vec<String>> {
            a.get(k).and_then(Value::as_array).map(|v| {
                v.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
        };
        let run = || -> Result<Run, String> { Ok(Run::new(&self.scoped(s("run")?)?)) };
        let builds = [
            "init_run",
            "build_candidate",
            "decide_candidate",
            "finish_run",
            "open_studio",
        ];
        if builds.contains(&name) && !self.allow_build {
            return Err("this server is read-only; start it with --allow-build".into());
        }
        match name {
            "discover_tools" => {
                let query = match a.get("query") {
                    None => "",
                    Some(v) => v.as_str().ok_or("query must be a string")?,
                };
                Ok(geomeshy_lang::discovery::discover(query))
            }
            "run_status" => run()?.status(),
            "inspect_revision" => {
                let r = run()?;
                let rev = s("revision")?;
                Ok(json!({"metadata": r.metadata(rev)?, "report": r.report(rev)?}))
            }
            "init_run" => run()?.init(&read_json(&self.scoped(s("plan")?)?)?),
            "build_candidate" => run()?.candidate(
                &self.scoped(s("model")?)?,
                list("changes"),
                list("removals").unwrap_or_default(),
            ),
            "decide_candidate" => run()?.decide(
                a.get("accept")
                    .and_then(Value::as_bool)
                    .ok_or("missing boolean \"accept\"")?,
                s("evidence")?,
            ),
            "finish_run" => run()?.finish(),
            "open_studio" => Ok(json!(studio::generate(&run()?)?.display().to_string())),
            _ => Err(format!("unknown tool: {name}")),
        }
    }

    /// Handle one JSON-RPC message; `None` for notifications.
    pub fn handle(&self, msg: &Value) -> Option<Value> {
        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let result = match method {
            "initialize" => {
                let version = msg["params"]["protocolVersion"]
                    .as_str()
                    .unwrap_or(PROTOCOL)
                    .to_string();
                Ok(
                    json!({"protocolVersion": version, "capabilities": {"tools": {"listChanged": false}},
                          "serverInfo": {"name": "GeoMeshy", "version": env!("CARGO_PKG_VERSION")},
                          "instructions": "Call discover_tools before authoring geometry; then use the referenced Rhai examples and signatures. Inspect and drive modeling runs. Paths are workspace-relative."}),
                )
            }
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({"tools": self.tools()})),
            "tools/call" => {
                let name = msg["params"]["name"].as_str().unwrap_or("");
                let args = msg["params"].get("arguments").cloned().unwrap_or(json!({}));
                Ok(match self.call(name, &args) {
                    Ok(v) => {
                        json!({"content": [{"type": "text", "text": serde_json::to_string_pretty(&v).unwrap_or_default()}], "structuredContent": if v.is_object() { v } else { json!({"result": v}) }, "isError": false})
                    }
                    Err(e) => json!({"content": [{"type": "text", "text": e}], "isError": true}),
                })
            }
            m if m.starts_with("notifications/") => return None,
            _ => Err(json!({"code": -32601, "message": format!("method not found: {method}")})),
        };
        let id = id?;
        Some(match result {
            Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
            Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e}),
        })
    }

    /// Serve until stdin closes.
    pub fn serve(&self, input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
        for line in input.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let reply = match serde_json::from_str::<Value>(&line) {
                Ok(msg) => self.handle(&msg),
                Err(e) => Some(
                    json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": e.to_string()}}),
                ),
            };
            if let Some(r) = reply {
                writeln!(output, "{r}")?;
                output.flush()?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_WS: AtomicU64 = AtomicU64::new(0);

    fn ws() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "gm-mcp-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT_WS.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn protocol_and_scope() {
        let d = ws();
        let ro = Server::new(&d, false).unwrap();
        let init = ro.handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-03-26"}})).unwrap();
        assert_eq!(init["result"]["protocolVersion"], json!("2025-03-26"));
        assert!(ro
            .handle(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
            .is_none());
        let tools = ro
            .handle(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}))
            .unwrap();
        assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 3);
        let found = ro.handle(&json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"discover_tools","arguments":{"query":"rosto"}}})).unwrap();
        assert_eq!(found["result"]["isError"], json!(false));
        assert!(found["result"]["structuredContent"]["categories"].as_array().unwrap().iter().any(|v|v["id"]=="facial"));
        let denied = ro.handle(&json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "init_run", "arguments": {"run": "r", "plan": "p.json"}}})).unwrap();
        assert_eq!(denied["result"]["isError"], json!(true));
        assert!(ro.scoped("../x").is_err());
        assert!(ro
            .scoped(if cfg!(windows) { "C:\\x" } else { "/x" })
            .is_err());
        assert!(ro.scoped("a/b.json").is_ok());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn full_run_over_stdio() {
        let d = ws();
        std::fs::write(
            d.join("plan.json"),
            r#"{"schema": 1, "parts": [{"id": "base"}]}"#,
        )
        .unwrap();
        std::fs::write(d.join("m.geo"), "box base 1 1 1 #cccccc 0 0.5 0").unwrap();
        let srv = Server::new(&d, true).unwrap();
        let msgs = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "init_run", "arguments": {"run": "run", "plan": "plan.json"}}}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "build_candidate", "arguments": {"run": "run", "model": "m.geo"}}}),
            json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "decide_candidate", "arguments": {"run": "run", "accept": true, "evidence": "looks right"}}}),
            json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "finish_run", "arguments": {"run": "run"}}}),
        ];
        let input: String = msgs.iter().map(|m| format!("{m}\n")).collect();
        let mut out = Vec::new();
        srv.serve(input.as_bytes(), &mut out).unwrap();
        let replies: Vec<Value> = String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(replies.len(), 4);
        for r in &replies {
            assert_eq!(r["result"]["isError"], json!(false), "{r}");
        }
        assert_eq!(
            replies[3]["result"]["structuredContent"]["finished"],
            json!(true)
        );
        let revision = replies[1]["result"]["structuredContent"]["id"]
            .as_str()
            .unwrap();
        assert!(d
            .join("run")
            .join(revision)
            .join("source.geo.txt")
            .is_file());
        let _ = std::fs::remove_dir_all(d);
    }
}
