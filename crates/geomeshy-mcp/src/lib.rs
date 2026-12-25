//! Local MCP server (stdio, newline-delimited JSON-RPC 2.0). Only run it against a
//! trusted workspace.
//!
//! By default it only exposes reading. `allow_build` enables building model files
//! and mutating local modeling runs. Models are sandboxed Rhai scripts (no file,
//! network or process access), but builds still write artifacts inside the workspace.

use std::io::{BufRead, Write};
use std::path::{Component, Path, PathBuf};

use std::time::Duration;

use geomeshy_render::SheetOptions;
use geomeshy_workflow::{read_json, studio, Run};
use serde_json::{json, Value};

/// Longest a script may run in a preview.
const PREVIEW_LIMIT: Duration = Duration::from_secs(180);
/// Reply field moved into an MCP image block.
const IMAGE: &str = "__png";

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
            tool("api_reference", "Exact signatures and options of the .rhai script API, taken from the source. Filter by function name or category (box, sdf, asset, refinement); empty returns everything (about 10k tokens), which is worth reading once before writing a model.", json!({"query": s}), &[]),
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
                tool("preview_model", "Run a model and see it: returns a PNG contact sheet plus size, triangle and topology numbers. Writes nothing. Give `source` (.rhai text) or `model` (workspace path). `views`: front, side, back, three_quarter, top, game or \"YAW,PITCH\". `focus` zooms on parts whose name contains the text. Errors show the line and the accepted signatures.",
                    json!({"source": s, "model": s, "views": list, "focus": s, "size": {"type": "integer", "minimum": 128, "maximum": 1024}}), &[]),
                tool("build_model", "Build a .geo or .rhai file and write GLB, OBJ, STL, viewer, sheet and report into `out` (default: `out` next to the model). Returns the sheet and the report.",
                    json!({"model": s, "out": s}), &["model"]),
                tool("bake_model", "Unwrap a model and bake color, ambient occlusion and, when the file defines fn build_high(), a tangent-space normal map. Writes a textured GLB, PNG maps, the UV layout and a quality report into `out`. Returns the report and the layout image.",
                    json!({"model": s, "out": s, "size": {"type": "integer", "minimum": 64, "maximum": 4096}, "remove_hidden": {"type": "boolean"}, "ao_in_color": {"type": "boolean"}}), &["model"]),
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
            "preview_model",
            "build_model",
            "bake_model",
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
            "api_reference" => {
                let q = a.get("query").and_then(Value::as_str).unwrap_or("");
                Ok(json!(geomeshy_lang::help::reference(q)))
            }
            "preview_model" => {
                let model = match (a.get("source").and_then(Value::as_str), a.get("model")) {
                    (Some(src), None) => geomeshy_lang::run_model_limited(src, Some(&self.root), Some(PREVIEW_LIMIT))?,
                    (None, Some(_)) => geomeshy_lang::load_model_limited(&self.scoped(s("model")?)?, Some(PREVIEW_LIMIT))?,
                    _ => return Err("give either source or model".into()),
                };
                if model.mesh.is_empty() {
                    return Err("build() returned an empty mesh".into());
                }
                let mut o = SheetOptions {
                    focus: a.get("focus").and_then(Value::as_str).map(String::from),
                    size: a.get("size").and_then(Value::as_u64).unwrap_or(420).clamp(128, 1024) as usize,
                    ..Default::default()
                };
                if let Some(v) = list("views").or(model.meta.views.clone()) {
                    o.views = v;
                }
                if o.views.is_empty() || o.views.len() > 8 {
                    return Err("views: 1 to 8".into());
                }
                if let Some(v) = &model.meta.style {
                    o.style = geomeshy_render::Style::parse(v).ok_or("STYLE must be \"studio\" or \"toon\"")?;
                }
                let mut rep = geomeshy_validation::check::report(&model.mesh, model.meta.expect.as_ref())?;
                if let Some(asset) = &model.asset {
                    let (objects, warnings) = asset.report();
                    rep["objects"] = objects;
                    rep["warnings"] = json!(warnings);
                }
                let png = geomeshy_workflow::sheet_of(&model, &o)?.encode_png();
                rep[IMAGE] = json!(geomeshy_export::base64(&png));
                Ok(rep)
            }
            "build_model" => {
                let model = self.scoped(s("model")?)?;
                let out = match a.get("out").and_then(Value::as_str) {
                    Some(o) => self.scoped(o)?,
                    None => geomeshy_workflow::default_out(&model),
                };
                let (_, mut rep) = geomeshy_workflow::build(&model, &out)?;
                // The per-part report is on disk; keep the reply short.
                rep.as_object_mut().map(|r| r.remove("quality"));
                let png = std::fs::read(out.join(format!("{}.png", geomeshy_workflow::stem(&model)))).map_err(|e| e.to_string())?;
                rep[IMAGE] = json!(geomeshy_export::base64(&png));
                Ok(rep)
            }
            "bake_model" => {
                let model = self.scoped(s("model")?)?;
                let out = match a.get("out").and_then(Value::as_str) {
                    Some(o) => self.scoped(o)?,
                    None => geomeshy_workflow::default_out(&model),
                };
                let flag = |k: &str| a.get(k).and_then(Value::as_bool).unwrap_or(false);
                let size = a.get("size").and_then(Value::as_u64).unwrap_or(1024) as usize;
                let mut o = geomeshy_bake::BakeOptions { ao_in_color: flag("ao_in_color"), ..Default::default() };
                (o.uv.size, o.uv.padding) = (size, o.uv.padding.min(size / 128).max(1));
                let hidden = flag("remove_hidden").then(Default::default);
                let mut rep = geomeshy_workflow::bake::bake_model(&model, &out, &o, hidden.as_ref())?;
                let png = std::fs::read(out.join(rep["files"]["uv"].as_str().unwrap_or_default())).map_err(|e| e.to_string())?;
                rep[IMAGE] = json!(geomeshy_export::base64(&png));
                Ok(rep)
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
                          "instructions": "Read api_reference once, write a complete .rhai model, look at it with preview_model, zoom with focus, fix what you see, then build_model. discover_tools finds examples for faces, bodies, cloth, hair and scenery. Paths are workspace-relative."}),
                )
            }
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({"tools": self.tools()})),
            "tools/call" => {
                let name = msg["params"]["name"].as_str().unwrap_or("");
                let args = msg["params"].get("arguments").cloned().unwrap_or(json!({}));
                Ok(match self.call(name, &args) {
                    Ok(mut v) => {
                        let image = v.as_object_mut().and_then(|o| o.remove(IMAGE));
                        let text = match &v {
                            Value::String(s) => s.clone(),
                            v => serde_json::to_string_pretty(v).unwrap_or_default(),
                        };
                        let mut content = vec![json!({"type": "text", "text": text})];
                        content.extend(image.map(|d| json!({"type": "image", "data": d, "mimeType": "image/png"})));
                        json!({"content": content, "structuredContent": if v.is_object() { v } else { json!({"result": v}) }, "isError": false})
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
        assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 4);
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
    fn preview_returns_an_image_and_teaches() {
        let d = ws();
        let call = |srv: &Server, name: &str, args: Value| {
            srv.handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": args}})).unwrap()["result"].clone()
        };
        let src = r#"fn build() { let o = object("crate"); o.box([0, 0.5, 0], [1, 1, 1], "wood", #{ bevel: 0.05 }); o }"#;
        let ro = Server::new(&d, false).unwrap();
        assert_eq!(call(&ro, "preview_model", json!({"source": src}))["isError"], json!(true));
        assert!(call(&ro, "api_reference", json!({"query": "lathe"}))["content"][0]["text"].as_str().unwrap().contains("object.lathe(profile"));
        let rw = Server::new(&d, true).unwrap();
        let r = call(&rw, "preview_model", json!({"source": src, "size": 128, "focus": "wood", "views": ["front", "20,-30"]}));
        assert_eq!(r["isError"], json!(false), "{r}");
        assert!(r["content"][1]["data"].as_str().unwrap().starts_with("iVBOR"));
        assert_eq!(r["structuredContent"]["objects"]["crate"]["triangles"], json!(44));
        assert!(r["structuredContent"].get(IMAGE).is_none());
        let r = call(&rw, "preview_model", json!({"source": src.replace("bevel", "bevell")}));
        assert!(r["content"][0]["text"].as_str().unwrap().contains("did you mean \"bevel\""), "{r}");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0, "a preview writes nothing");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn bake_needs_permission_and_returns_the_layout() {
        let d = ws();
        std::fs::write(d.join("m.geo"), "box base 1 1 1 #cccccc 0 0.5 0").unwrap();
        let call = |build: bool, args: Value| {
            let msg = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "bake_model", "arguments": args}});
            Server::new(&d, build).unwrap().handle(&msg).unwrap()["result"].clone()
        };
        assert_eq!(call(false, json!({"model": "m.geo"}))["isError"], json!(true));
        assert_eq!(call(true, json!({"model": "m.geo", "out": "../x"}))["isError"], json!(true));
        let r = call(true, json!({"model": "m.geo", "out": "o", "size": 64}));
        assert_eq!(r["isError"], json!(false), "{r}");
        assert_eq!(r["structuredContent"]["uv"]["ok"], json!(true));
        assert!(r["content"][1]["data"].as_str().unwrap().starts_with("iVBOR"));
        assert!(d.join("o/m_baked.glb").is_file());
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
