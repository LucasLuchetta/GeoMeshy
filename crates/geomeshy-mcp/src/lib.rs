//! Local MCP server (stdio, newline-delimited JSON-RPC 2.0). Only run it against a
//! trusted workspace.
//!
//! By default it only exposes reading. `allow_build` enables building model files
//! and mutating local modeling runs. Models are sandboxed Rhai scripts (no file,
//! network or process access), but builds still write artifacts inside the workspace.

use std::cell::RefCell;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use std::time::Duration;

use geomeshy_render::SheetOptions;
use geomeshy_project::{scoped, Actor, Operation, Session, Store};
use geomeshy_workflow::{deliver, read_json, studio, tracked, Run};
use serde_json::{json, Value};

/// Longest a script may run in a preview.
const PREVIEW_LIMIT: Duration = Duration::from_secs(180);
/// Reply field moved into an MCP image block.
const IMAGE: &str = "__png";

pub const PROTOCOL: &str = "2025-06-18";

pub struct Server {
    root: PathBuf,
    allow_build: bool,
    /// Name and version the client gave in `initialize`.
    client: RefCell<(String, String)>,
    session: RefCell<Option<Session>>,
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
        Ok(Server { root, allow_build, client: RefCell::new(("agent".into(), String::new())), session: RefCell::new(None) })
    }

    /// The project to report to. A read-only server writes nothing, not even its presence.
    /// The folder may become a project while the agent is connected.
    fn project(&self) -> Option<Store> {
        let store = (self.allow_build && Store::exists(&self.root)).then(|| Store::open(&self.root).ok()).flatten()?;
        let mut session = self.session.borrow_mut();
        if session.is_none() {
            let (name, version) = &*self.client.borrow();
            *session = Session::connect(&store, name, version).map_err(|e| eprintln!("geomeshy project: {e}")).ok();
        }
        Some(store)
    }

    fn track(&self, kind: &str, model: Option<&Path>) -> Option<Operation> {
        let store = self.project()?;
        tracked::begin(Some(&store), &self.actor(), kind, model)
    }

    fn actor(&self) -> Actor {
        self.session.borrow().as_ref().map_or_else(|| Actor::new(&self.client.borrow().0, "mcp"), Session::actor)
    }

    /// The version a call is about: `version`, or the current one of `model`.
    fn version_of(&self, store: &Store, model: &str, a: &Value) -> Result<String, String> {
        let asset = store.asset_of(&store.relative(&self.scoped(model)?)?).ok_or("this model has no versions yet; build it first")?;
        match a.get("version").and_then(Value::as_str) {
            Some(v) if store.version(v)?["asset"] != asset["id"] => Err("that version belongs to another model".into()),
            Some(v) => Ok(v.to_string()),
            None => Ok(asset["current"].as_str().unwrap_or_default().into()),
        }
    }

    /// What an agent needs to work on a request without asking for more.
    fn brief(&self, store: &Store, r: &Value) -> Result<Value, String> {
        let id = |k: &str| r[k].as_str().unwrap_or_default();
        if r["version"].is_null() {
            let mut rules = vec!["The user asks for something new or in general, not for a change of a model that is on screen. If it is a new model, write it in a new file with a clear name and build it with build_model. Do not change existing models unless the words ask for it."];
            if !r["file"].is_null() {
                rules.push("The user is looking at `file`, a model of another program that GeoMeshy cannot edit; the picture shows it. Use it as a visual reference for a new model and never change the file.");
            }
            if !r["reference"].is_null() {
                rules.push("`reference` is a picture the user gave, attached here and kept in the workspace. Make the new model from it: read_guide `character` first (it covers anything made from a picture), measure the picture, and declare it in the model with const REFERENCE; `image` is the path from the folder of the model file to the picture. Do not move or change the picture. Build one part at a time and correct what compare_reference shows before you finish. What the picture does not show, such as the back, is your choice: say so in the reply.");
            }
            return Ok(json!({"request": r["id"], "text": r["text"], "reference": r["reference"], "file": r["file"], "parts": r["parts"], "point": r["point"], "rules": rules}));
        }
        let (asset, v) = (store.asset(id("asset"))?, store.version(id("version"))?);
        let source = store.object(v["source"].as_str().unwrap_or_default())?;
        let values: Vec<Value> = geomeshy_project::knobs(&String::from_utf8_lossy(&source)).iter().filter(|k| k.editable).map(|k| json!({"name": k.name, "value": k.value})).collect();
        let mut rules = vec!["Keep everything the user did not mention as it is.".to_string()];
        if asset["current"] != r["version"] {
            rules.push(format!("The user was looking at version {}, which is not the current one. Work on a copy: duplicate_model with that version.", r["number"]));
        }
        if r["parts"].as_array().is_some_and(|p| !p.is_empty()) {
            rules.push("The request is about the listed parts. Leave the other parts identical unless the request needs them to change.".into());
        }
        if asset["locked"].as_array().is_some_and(|l| !l.is_empty()) {
            rules.push("Locked parts must not change or move at all; a build that touches them is not made current.".into());
        }
        Ok(json!({"request": r["id"], "text": r["text"], "model": r["model"], "asset": r["asset"], "version": r["version"], "version_number": r["number"],
            "parts": r["parts"], "point": r["point"], "locked_parts": asset["locked"], "adjustable_values": values, "rules": rules}))
    }

    /// Resolve a workspace-relative path; reject absolute paths and escapes.
    pub fn scoped(&self, path: &str) -> Result<PathBuf, String> {
        // The project history belongs to the store, not to the agent.
        if path.split(['/', '\\']).any(|c| c.eq_ignore_ascii_case(geomeshy_project::DIR)) {
            return Err("the .geomeshy folder is managed by GeoMeshy".into());
        }
        scoped(&self.root, path)
    }

    pub fn tools(&self) -> Vec<Value> {
        let s = json!({"type": "string"});
        let list = json!({"type": "array", "items": {"type": "string"}});
        let mut t = vec![
            tool("discover_tools", "Discover native Rhai geometry capabilities before writing a model. Search by intent (face, smoothing, repair, hair, cloth, animation) or exact function name; returns documentation, examples and registration lines. Empty query lists categories. Read-only; does not execute geometry.", json!({"query": {"type":"string"}}), &[]),
            tool("read_guide", "Read a guide. For a character, or anything made from a reference picture, read `character` before writing the first line: how to measure, which technique to choose for each part, how to check it and the mistakes to avoid. For anything else read `quick`, one page that is enough for most models. Others: lesson, likeness, human, sewing, stage, scene, assets. Without a name it lists them.",
                json!({"name": s}), &[]),
            tool("search_materials", "Find native PBR materials (brick, stone, wood, metal, fabric, scales, lava, sci-fi panels...; about 1200) and see them: returns ids and one picture with the materials in the same order, row by row. Put them on parts in the model with const TEXTURES = #{ wall: \"red-brick\", floor: #{ material: \"oak-planks\", scale: 2.0, turned: true, tint: 0xD8D0C0 } }; keys are part names, or object/material for asset models. No UVs are needed. Empty query lists the categories. Materials the user saved come first, and category Mine holds only those; their id is a whole recipe, to be copied exactly. Read-only.",
                json!({"query": s, "category": s, "finish": {"type": "string", "description": "plain, or a finish such as mossy, wet, rusty"}, "limit": {"type": "integer", "minimum": 1, "maximum": 48}}), &[]),
            tool("create_material", "Design a new PBR material when search_materials has nothing that fits, and see it. Call it with nothing to get the patterns, their number of colors and the range of their values. Returns `material`, a text to put in const TEXTURES = #{ part: #{ material: \"...\" } } exactly as it is. It writes no file. Give it a clear name in the user's language: in GeoMeshy Studio the user can save it to their own library from the part that wears it.",
                json!({"name": s, "pattern": s, "colors": {"type": "array", "items": {"type": "string"}, "description": "Hex colors such as 8A3B26. In many patterns the last one is the gap or mortar"}, "values": {"type": "object", "additionalProperties": {"type": "number"}},
                    "meters": {"type": "number", "description": "Real size of one tile; default 1"}, "depth": {"type": "number", "description": "Relief in meters; default 0.01"}, "finish": s, "tags": s}), &[]),
            tool("api_reference", "Exact signatures and options of the .rhai script API, taken from the source. Filter by function name or category (box, sdf, asset, refinement); empty returns the script conventions and the list of categories; * returns everything (about 10k tokens), rarely needed.", json!({"query": s}), &[]),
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
            tool(
                "project_status",
                "What GeoMeshy Studio shows for this workspace: tracked assets with their current version and validation, running and recent operations, and connected agents. Give `asset` (id or model path) for its version history and the full report of the current version. Use it to learn what already exists before building.",
                json!({"asset": s}),
                &[],
            ),
            tool(
                "compare_versions",
                "Compare two versions kept by GeoMeshy Studio: returns the contact sheet of each (first image is `a`) and which parts were added, removed or changed. Version ids come from project_status. Use it when the user asks which version is better.",
                json!({"a": s, "b": s}),
                &["a", "b"],
            ),
        ];
        t.push(tool(
            "quality_report",
            "Check whether a version kept by GeoMeshy Studio is ready to use: reads its GLB, LODs and collision mesh as a game engine would and lists errors, warnings and what does not apply (geometry, normals, UVs, materials, textures, hierarchy, skeleton, skin weights, animations). `model` is the path of the model file; `version` defaults to the current one. Passing is not a judgement of how it looks.",
            json!({"model": s, "version": s}),
            &["model"],
        ));
        if self.allow_build {
            t.extend([
                tool("preview_model", "Run a model and see it: returns a PNG contact sheet plus size, triangle and topology numbers. Exports nothing. Give `source` (.rhai text) or `model` (workspace path). `views`: front, side, back, three_quarter, top, game or \"YAW,PITCH\". `focus` zooms on parts whose name contains the text. Errors show the line and the accepted signatures.",
                    json!({"source": s, "model": s, "views": list, "focus": s, "size": {"type": "integer", "minimum": 128, "maximum": 1024}}), &[]),
                tool("compare_reference", "Compare a .rhai model with the pictures of its `const REFERENCE` at the same scale: side by side, overlaid, silhouettes, height lines and close-ups of the largest differences, listed in meters. Also gives the overlap of the previous call. Call it after every part of a character (docs/likeness.md).",
                    json!({"model": s, "out": s, "view": s}), &["model"]),
                tool("build_model", "Build a .geo or .rhai file and write GLB, OBJ, STL, viewer, sheet and report into `out` (default: `out` next to the model). Returns the sheet and the report. `note`: one line on what changed, shown in the history of GeoMeshy Studio. If the reply says `kept_aside`, the user locked parts that this build changed.",
                    json!({"model": s, "out": s, "note": s}), &["model"]),
                tool("bake_model", "Unwrap a model and bake color, ambient occlusion and, when the file defines fn build_high() or const TEXTURES, normal, roughness and metal maps. A file with const LIGHT (sun, lamps, sky) also gets a light map with bounces, _light.hdr, and _lit.glb, which shows it. Writes a textured GLB, the maps, the UV layout and a quality report into `out`. Returns the report and the layout image.",
                    json!({"model": s, "out": s, "size": {"type": "integer", "minimum": 64, "maximum": 4096}, "light_size": {"type": "integer", "minimum": 64, "maximum": 4096}, "remove_hidden": {"type": "boolean"}, "ao_in_color": {"type": "boolean"}}), &["model"]),
                tool("init_project", "Make this workspace a GeoMeshy project, so that GeoMeshy Studio can follow your work live and every build_model is kept as a version. Creates a .geomeshy folder. Call it only when the user wants to use the Studio or keep history.", json!({"name": s}), &[]),
                tool("duplicate_model", "Make an independent copy of a model that is tracked as a project asset, to try an alternative without touching the original. Copies the current version, or `version`, to a new model file and returns its path; edit and build that file. Locked parts stay locked in the copy.", json!({"model": s, "version": s, "name": s}), &["model"]),
                tool("export_model", "Write a version kept by GeoMeshy Studio for a destination, after checking it. `profile`: glb, gltf, obj, stl, godot (collision included as a -colonly node), unity or unreal (LODs and collision as separate files). `folder` is inside the workspace, default exports/<model>/<profile>. Nothing is written when a check fails (`state: failed`) or when files would be replaced (`state: conflict`); ask the user before setting `overwrite`.",
                    json!({"model": s, "profile": {"type": "string", "enum": deliver::PROFILES}, "version": s, "folder": s, "overwrite": {"type": "boolean"}}), &["model", "profile"]),
                tool("next_request", "Take the next change the user asked for in GeoMeshy Studio: their words, the model and version they were looking at, the selected parts, the exact spot they pointed to, locked parts, adjustable values, and a picture of their screen. Without `model` they ask for something new; `reference` is then the picture to make it from, if they gave one. Returns `request: null` when there is none. `wait_seconds` (up to 45) waits for one: when the user asks you to attend the Studio, call it in a loop. Do the work, build_model, look at the result, then call finish_request.",
                    json!({"wait_seconds": {"type": "integer", "minimum": 0, "maximum": 45}}), &[]),
                tool("finish_request", "Close a request taken with next_request. `reply` is shown to the user: say what changed, in their language. The last version you built is attached. Set `declined` when it cannot be done, and say why.",
                    json!({"request": s, "reply": s, "declined": {"type": "boolean"}}), &["request", "reply"]),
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
            "compare_reference",
            "build_model",
            "bake_model",
            "init_project",
            "duplicate_model",
            "export_model",
            "next_request",
            "finish_request",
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
            "search_materials" => {
                let get = |k: &str| a.get(k).map(|v| v.as_str().ok_or(format!("{k} must be a string"))).transpose().map(|v| v.filter(|v| !v.is_empty()));
                let (query, category, finish) = (get("query")?, get("category")?, get("finish")?);
                let saved = geomeshy_project::config_dir().map(|d| geomeshy_materials::saved(&d.join(geomeshy_project::LIBRARY))).unwrap_or_default();
                let kinds = json!({"categories": geomeshy_materials::categories(), "finishes": geomeshy_materials::finishes(), "saved_by_user": saved.len()});
                if query.is_none() && category.is_none() && finish.is_none() {
                    return Ok(kinds);
                }
                let limit = a.get("limit").and_then(Value::as_u64).unwrap_or(18).clamp(1, 48) as usize;
                let mine = category == Some("Mine");
                let mut found = geomeshy_materials::search_in(saved, query.unwrap_or(""), category.filter(|_| !mine), finish.filter(|_| !mine));
                if !mine {
                    found.extend(geomeshy_materials::search(query.unwrap_or(""), category, finish));
                }
                if found.is_empty() {
                    return Ok(json!({"found": 0, "try": kinds}));
                }
                let shown = &found[..found.len().min(limit)];
                Ok(json!({"found": found.len(), "columns": 6,
                    "materials": shown.iter().map(|m| json!({"id": m.key(), "tile_meters": m.meters})).collect::<Vec<_>>(),
                    IMAGE: geomeshy_export::base64(&geomeshy_materials::sheet(shown, 6, 140))}))
            }
            "create_material" => {
                if a.as_object().is_none_or(|o| o.is_empty()) {
                    return Ok(geomeshy_materials::guide());
                }
                let word = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or("");
                let number = |k: &str, usual: f64| a.get(k).map_or(Ok(usual), |v| v.as_f64().ok_or(format!("{k} must be a number")));
                let values = a.get("values").and_then(Value::as_object).into_iter().flatten().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>();
                let m = geomeshy_materials::custom(&format!(
                    "{} | {} | {} | {} | {} | {} | {} | {}",
                    s("name")?, s("pattern")?, number("meters", 1.0)?, number("depth", 0.01)?, word("finish"),
                    list("colors").unwrap_or_default().join(" "), values.join(" "), word("tags"),
                ))?;
                Ok(json!({"material": m.key(), "tile_meters": m.meters, IMAGE: geomeshy_export::base64(&m.thumbnail(384))}))
            }
            "read_guide" => Ok(json!(geomeshy_lang::guides::guide(a.get("name").and_then(Value::as_str).unwrap_or(""))?)),
            "discover_tools" => {
                let query = match a.get("query") {
                    None => "",
                    Some(v) => v.as_str().ok_or("query must be a string")?,
                };
                Ok(geomeshy_lang::discovery::discover(query))
            }
            "api_reference" => {
                let q = a.get("query").and_then(Value::as_str).unwrap_or("");
                Ok(json!(match q.trim() {
                    "" => geomeshy_lang::discovery::api_index(),
                    "*" => geomeshy_lang::help::reference(""),
                    q => geomeshy_lang::help::reference(q),
                }))
            }
            "preview_model" => {
                let file = a.get("model").and_then(Value::as_str).map(|m| self.scoped(m)).transpose()?;
                let op = self.track("preview", file.as_deref());
                let loaded = match (a.get("source").and_then(Value::as_str), a.get("model")) {
                    (Some(src), None) => geomeshy_lang::run_model_limited(src, Some(&self.root), Some(PREVIEW_LIMIT)),
                    (None, Some(_)) => geomeshy_lang::load_model_limited(&self.scoped(s("model")?)?, Some(PREVIEW_LIMIT)),
                    _ => Err("give either source or model".into()),
                }
                .and_then(|m| if m.mesh.is_empty() { Err("build() returned an empty mesh".into()) } else { Ok(m) });
                let model = match loaded {
                    Ok(m) => m,
                    Err(e) => {
                        if let Some(op) = op {
                            op.fail(&e);
                        }
                        return Err(e);
                    }
                };
                tracked::show(op, &model);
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
            "compare_reference" => {
                let model = self.scoped(s("model")?)?;
                let out = match a.get("out").and_then(Value::as_str) {
                    Some(o) => self.scoped(o)?,
                    None => geomeshy_workflow::default_out(&model).join("likeness"),
                };
                let mut rep = geomeshy_workflow::likeness(&model, Some(&self.root), &out, a.get("view").and_then(Value::as_str))?;
                let files = rep["views"].as_array().into_iter().flatten().map(|v| &v["picture"]).chain(rep["details"].as_array().into_iter().flatten());
                let images = files.filter_map(Value::as_str).take(6).map(|p| Ok(json!(geomeshy_export::base64(&std::fs::read(p).map_err(|e| e.to_string())?)))).collect::<Result<Vec<_>, String>>()?;
                rep[IMAGE] = json!(images);
                Ok(rep)
            }
            "build_model" => {
                let model = self.scoped(s("model")?)?;
                let out = match a.get("out").and_then(Value::as_str) {
                    Some(o) => self.scoped(o)?,
                    None => geomeshy_workflow::default_out(&model),
                };
                let op = self.track("build", Some(&model));
                if let (Some(op), Some(note)) = (&op, a.get("note").and_then(Value::as_str)) {
                    op.annotate("note", json!(note.chars().filter(|c| !c.is_control()).take(200).collect::<String>()));
                }
                let (_, mut rep) = tracked::build(op, &model, &out)?;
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
                o.light_size = a.get("light_size").and_then(Value::as_u64).map(|s| s as usize);
                let hidden = flag("remove_hidden").then(Default::default);
                let op = self.track("bake", Some(&model));
                let baked = geomeshy_workflow::bake::bake_model(&model, &out, &o, true, hidden.as_ref());
                if let Some(op) = op {
                    match &baked {
                        Ok(rep) => {
                            if let Ok(glb) = std::fs::read(out.join(rep["files"]["glb"].as_str().unwrap_or_default())) {
                                op.preview(&glb);
                            }
                            op.complete(None, None);
                        }
                        Err(e) => op.fail(e),
                    }
                }
                let mut rep = baked?;
                let png = std::fs::read(out.join(rep["files"]["uv"].as_str().unwrap_or_default())).map_err(|e| e.to_string())?;
                rep[IMAGE] = json!(geomeshy_export::base64(&png));
                Ok(rep)
            }
            "project_status" => {
                if !Store::exists(&self.root) {
                    return Err("this workspace is not a GeoMeshy project yet; open the folder in GeoMeshy Studio or call init_project".into());
                }
                let store = Store::open(&self.root)?;
                self.project();
                let Some(key) = a.get("asset").and_then(Value::as_str) else {
                    return store.state();
                };
                let asset = match store.asset_of(key) {
                    Some(x) => x,
                    None => store.asset(key)?,
                };
                let id = asset["id"].as_str().unwrap_or_default();
                let report = asset["current"].as_str().and_then(|c| store.report(&store.version(c).ok()?).ok());
                Ok(json!({"asset": asset, "versions": store.versions(id), "report": report}))
            }
            "compare_versions" => {
                if !Store::exists(&self.root) {
                    return Err("this workspace is not a GeoMeshy project".into());
                }
                let store = Store::open(&self.root)?;
                let (a, b) = (store.version(s("a")?)?, store.version(s("b")?)?);
                let parts = geomeshy_validation::quality::compare_reports(&store.report(&a)?["quality"], &store.report(&b)?["quality"], &Default::default())?;
                let sheet = |v: &Value| -> Result<Value, String> { Ok(json!(geomeshy_export::base64(&store.object(v["files"]["sheet"].as_str().ok_or("this version has no sheet")?)?))) };
                let facts = |v: &Value| json!({"asset": v["asset"], "number": v["number"], "triangles": v["triangles"], "size_m": v["size_m"], "validation": v["validation"], "note": v["note"], "variant": v["variant"]});
                Ok(json!({"a": facts(&a), "b": facts(&b), "parts": parts, IMAGE: [sheet(&a)?, sheet(&b)?]}))
            }
            "quality_report" => {
                if !Store::exists(&self.root) {
                    return Err("this workspace is not a GeoMeshy project; geomeshy check <file.glb> reads a single file".into());
                }
                let store = Store::open(&self.root)?;
                deliver::quality(&store, &self.version_of(&store, s("model")?, a)?)
            }
            "export_model" => {
                let store = self.project().ok_or("this workspace is not a GeoMeshy project yet; call init_project")?;
                let version = self.version_of(&store, s("model")?, a)?;
                let e = deliver::Export { version: &version, profile: s("profile")?, folder: a.get("folder").and_then(Value::as_str), overwrite: a.get("overwrite") == Some(&json!(true)), force: false };
                let dir = store.scratch_once()?;
                let r = deliver::export(&store, &self.actor(), &e, &dir);
                let _ = std::fs::remove_dir_all(dir);
                r
            }
            "duplicate_model" => {
                let store = self.project().ok_or("this workspace is not a GeoMeshy project yet; call init_project")?;
                let version = self.version_of(&store, s("model")?, a)?;
                store.duplicate(&version, a.get("name").and_then(Value::as_str), &self.actor())
            }
            "next_request" => {
                let store = self.project().ok_or("this workspace is not a GeoMeshy project yet; call init_project")?;
                let wait = Duration::from_secs(a.get("wait_seconds").and_then(Value::as_u64).unwrap_or(0).min(45));
                let start = std::time::Instant::now();
                if let Some(s) = self.session.borrow().as_ref() {
                    s.listening();
                }
                let (r, picture) = loop {
                    if let Some(found) = store.take_request(&self.actor())? {
                        break found;
                    }
                    if start.elapsed() >= wait {
                        return Ok(json!({"request": null}));
                    }
                    std::thread::sleep(Duration::from_millis(250));
                };
                let mut out = self.brief(&store, &r)?;
                if let Some(png) = picture {
                    out[IMAGE] = json!(geomeshy_export::base64(&png));
                }
                Ok(out)
            }
            "finish_request" => {
                let store = self.project().ok_or("this workspace is not a GeoMeshy project yet; call init_project")?;
                let done = a.get("declined").and_then(Value::as_bool) != Some(true);
                store.finish_request(s("request")?, &self.actor(), done, s("reply")?)
            }
            "init_project" => {
                Store::init(&self.root, a.get("name").and_then(Value::as_str))?;
                self.project().ok_or("the project could not be opened")?.state()
            }
            "run_status" => run()?.status(),
            "inspect_revision" => {
                let r = run()?;
                let rev = s("revision")?;
                Ok(json!({"metadata": r.metadata(rev)?, "report": r.report(rev)?}))
            }
            "init_run" => run()?.init(&read_json(&self.scoped(s("plan")?)?)?),
            "build_candidate" => {
                let model = self.scoped(s("model")?)?;
                let op = self.track("candidate", Some(&model));
                tracked::candidate(op, &run()?, &model, list("changes"), list("removals").unwrap_or_default())
            }
            "decide_candidate" => tracked::decide(
                self.project().as_ref(),
                &run()?,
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
                let info = &msg["params"]["clientInfo"];
                if let Some(name) = info["name"].as_str() {
                    *self.client.borrow_mut() = (name.into(), info["version"].as_str().unwrap_or("").into());
                }
                self.project();
                Ok(
                    json!({"protocolVersion": version, "capabilities": {"tools": {"listChanged": false}},
                          "serverInfo": {"name": "GeoMeshy", "version": env!("CARGO_PKG_VERSION")},
                          "instructions": "For a character or a reference picture read_guide `character` first, build one part at a time and call compare_reference after each. Otherwise read_guide `quick` once, call api_reference only for functions it lacks, write a complete .rhai model, look at it with preview_model, zoom with focus, fix what you see, then build_model. discover_tools finds examples for faces, bodies, cloth, hair and scenery; search_materials finds textures for the parts and create_material designs new ones. Paths are workspace-relative. Write the few numbers and colors a person may want to adjust as top-level constants (const HEIGHT = 1.8; const CLOTH = 0x316C71;) or vary(\"height\", 1.8), and give each part a clear name: GeoMeshy Studio lets the user select parts and change those values. next_request returns what the user asked for there."}),
                )
            }
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({"tools": self.tools()})),
            "tools/call" => {
                let name = msg["params"]["name"].as_str().unwrap_or("");
                let args = msg["params"].get("arguments").cloned().unwrap_or(json!({}));
                Ok(match self.call(name, &args) {
                    Ok(mut v) => {
                        // An agent that is already at work learns that the user wrote something.
                        let waiting = if name == "next_request" { 0 } else { self.project().map_or(0, |s| s.waiting_requests(&self.actor())) };
                        if let (Some(o), 1..) = (v.as_object_mut(), waiting) {
                            o.insert("studio_requests".into(), json!(format!("{waiting} waiting from the user in GeoMeshy Studio; call next_request when you finish what you are doing")));
                        }
                        let image = v.as_object_mut().and_then(|o| o.remove(IMAGE));
                        let text = match &v {
                            Value::String(s) => s.clone(),
                            v => v.to_string(),
                        };
                        let mut content = vec![json!({"type": "text", "text": text})];
                        let images = match image {
                            Some(Value::Array(a)) => a,
                            i => i.into_iter().collect(),
                        };
                        content.extend(images.into_iter().map(|d| {
                            // How the base64 of every JPEG starts.
                            let kind = if d.as_str().is_some_and(|d| d.starts_with("/9j/")) { "image/jpeg" } else { "image/png" };
                            json!({"type": "image", "data": d, "mimeType": kind})
                        }));
                        let mut result = json!({"content": content, "isError": false});
                        // Plain text is already whole in `content`; a second copy only costs tokens.
                        if !v.is_string() {
                            result["structuredContent"] = if v.is_object() { v } else { json!({"result": v}) };
                        }
                        result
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
        self.session.borrow_mut().take();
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
        assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 10);
        let found = ro.handle(&json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"discover_tools","arguments":{"query":"rosto"}}})).unwrap();
        assert_eq!(found["result"]["isError"], json!(false));
        assert!(found["result"]["structuredContent"]["categories"].as_array().unwrap().iter().any(|v|v["id"]=="facial"));
        let denied = ro.handle(&json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "init_run", "arguments": {"run": "r", "plan": "p.json"}}})).unwrap();
        assert_eq!(denied["result"]["isError"], json!(true));
        assert!(ro.scoped("../x").is_err());
        assert!(ro.scoped("a/../.geomeshy/x").is_err() && ro.scoped("./.GeoMeshy/project.json").is_err());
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
        let index = call(&ro, "api_reference", json!({}));
        let text = |r: &Value| r["content"][0]["text"].as_str().unwrap().to_string();
        assert!(index.get("structuredContent").is_none() && text(&index).contains("Meters, Y up") && !text(&index).contains("object.lathe(profile"));
        assert!(text(&call(&ro, "api_reference", json!({"query": "*"}))).contains("object.lathe(profile"));
        assert!(call(&ro, "api_reference", json!({"query": "lathe"}))["content"][0]["text"].as_str().unwrap().contains("object.lathe(profile"));
        let rw = Server::new(&d, true).unwrap();
        let r = call(&rw, "preview_model", json!({"source": src, "size": 128, "focus": "wood", "views": ["front", "20,-30"]}));
        assert_eq!(r["isError"], json!(false), "{r}");
        assert!(r["content"][1]["data"].as_str().unwrap().starts_with("iVBOR"));
        assert_eq!(r["structuredContent"]["objects"]["crate"]["triangles"], json!(44));
        assert!(r["structuredContent"].get(IMAGE).is_none());
        // A comparison reads pictures only inside the workspace.
        let picture = geomeshy_render::Image::new(60, 60, [1.0; 3]);
        picture.save(&d.join("ref.png")).unwrap();
        let spec = |f: &str| format!("const REFERENCE = #{{ image: \"{f}\", height: 1.0, views: [#{{ view: \"front\", center: 30, floor: 55, top: 5 }}] }};\n{src}");
        std::fs::write(d.join("m.rhai"), spec("ref.png")).unwrap();
        let r = call(&rw, "compare_reference", json!({"model": "m.rhai"}));
        assert_eq!(r["isError"], json!(false), "{r}");
        assert!(r["structuredContent"]["views"][0]["notes"][0].as_str().unwrap().contains("background") && r["content"][1]["type"] == "image", "{r}");
        std::fs::write(d.join("m.rhai"), spec("../ref.png")).unwrap();
        assert!(call(&rw, "compare_reference", json!({"model": "m.rhai"}))["content"][0]["text"].as_str().unwrap().contains("inside the workspace"));
        std::fs::remove_dir_all(&d).unwrap();
        std::fs::create_dir_all(&d).unwrap();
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

    fn kinds(s: &Store) -> Vec<String> {
        let e = s.events_after("1:0").unwrap();
        e["events"].as_array().unwrap().iter().map(|e| e["type"].as_str().unwrap().into()).collect()
    }

    #[test]
    fn a_project_follows_the_agent() {
        let d = ws();
        std::fs::write(d.join("m.geo"), "box base 1 1 1 #cccccc 0 0.5 0").unwrap();
        let store = Store::init(&d, Some("Demo")).unwrap();
        let init = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"clientInfo": {"name": "claude-code", "version": "9"}}});
        let call = |srv: &Server, name: &str, args: Value| {
            srv.handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": args}})).unwrap()["result"]["structuredContent"].clone()
        };
        let ro = Server::new(&d, false).unwrap();
        ro.handle(&init);
        assert_eq!(call(&ro, "project_status", json!({}))["agents"], json!([]));
        assert!(kinds(&store).is_empty(), "a read-only server writes nothing");

        let srv = Server::new(&d, true).unwrap();
        srv.handle(&init);
        call(&srv, "preview_model", json!({"model": "m.geo", "size": 128}));
        let built = call(&srv, "build_model", json!({"model": "m.geo", "out": "o"}));
        assert_eq!((built["project"]["number"].clone(), built["project"]["new_version"].clone()), (json!(1), json!(true)));
        assert_eq!(call(&srv, "build_model", json!({"model": "m.geo", "out": "o"}))["project"]["new_version"], json!(false));
        std::fs::write(d.join("m.geo"), "box base 1 2 1 #cccccc 0 1 0").unwrap();
        call(&srv, "build_model", json!({"model": "m.geo", "out": "o"}));
        std::fs::write(d.join("m.geo"), "nonsense").unwrap();
        call(&srv, "build_model", json!({"model": "m.geo", "out": "o"}));

        let st = store.state().unwrap();
        assert_eq!(st["agents"][0]["name"], json!("claude-code"));
        assert_eq!(st["assets"][0]["version"]["number"], json!(2), "a failed build keeps the last good version");
        let ops: Vec<_> = st["operations"].as_array().unwrap().iter().map(|o| (o["type"].as_str().unwrap(), o["state"].as_str().unwrap())).collect();
        assert_eq!(ops, [("preview", "completed"), ("build", "completed"), ("build", "completed"), ("build", "completed"), ("build", "failed")]);
        assert_eq!(st["operations"][1]["agent"]["name"], json!("claude-code"));
        let info = call(&srv, "project_status", json!({"asset": "m.geo"}));
        assert_eq!(info["versions"].as_array().unwrap().len(), 2);
        assert_eq!(info["versions"][1]["parent"], info["versions"][0]["id"]);
        assert!(info["report"]["quality"]["components"]["base"].is_object());
        drop(srv);
        let k = kinds(&store);
        assert_eq!((k.first().unwrap().as_str(), k.last().unwrap().as_str()), ("agent.connected", "agent.disconnected"));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn locked_parts_hold_and_variants_stay_aside() {
        let d = ws();
        let src = |lid: &str| format!("const W = vary(\"width\", 1.0);\nfn build() {{ box(1, 1, 1).move(0, 0.5, 0).named(\"body\") + box({lid}, 0.1, 1).move(0, 1.05, 0).named(\"lid\") }}");
        let put = |t: String| std::fs::write(d.join("m.rhai"), t).unwrap();
        let store = Store::init(&d, None).unwrap();
        let srv = Server::new(&d, true).unwrap();
        let build = || srv.call("build_model", &json!({"model": "m.rhai", "out": "o", "note": "wider lid"})).unwrap()["project"].clone();
        put(src("global::W"));
        let v1 = build();
        let a = v1["asset"].as_str().unwrap();
        store.lock_parts(a, vec!["body".into()]).unwrap();
        put(src("1.2"));
        let v2 = build();
        assert!(v2["kept_aside"].is_null(), "only the lid changed: {v2}");
        assert_eq!(store.version(v2["version"].as_str().unwrap()).unwrap()["note"], json!("wider lid"));
        put(src("1.2").replace("(1, 1, 1)", "(1, 1, 0.9)"));
        let v3 = build();
        assert_eq!(v3["locked_parts_changed"], json!(["body"]));
        assert_eq!(build()["new_version"], json!(false), "the same rejected build is kept once");
        assert_eq!(store.asset(a).unwrap()["current"], v2["version"]);

        let me = Actor::new("studio", "studio");
        let variant = |from: &Value, w: f64| {
            let op = Operation::begin(&store, &me, "variant", Some("m.rhai")).unwrap();
            op.annotate("variant", json!({"from": from, "values": {"width": w}}));
            let dir = store.scratch(op.id()).unwrap();
            tracked::variant(op, &dir)
        };
        let before = std::fs::read(d.join("m.rhai")).unwrap();
        variant(&v1["version"], 1.5).unwrap();
        assert_eq!(std::fs::read(d.join("m.rhai")).unwrap(), before);
        let made = store.versions(a).pop().unwrap();
        assert_eq!((made["size_m"]["width"].clone(), made["parent"].clone()), (json!(1.5), v1["version"].clone()));
        assert_eq!(made["parameters"], json!({"width": {"from": 1.0, "to": 1.5}}));
        assert!(made["broken_locks"].is_null());
        assert_eq!(store.asset(a).unwrap()["current"], v2["version"]);

        let args = json!({"a": v1["version"], "b": made["id"]});
        let r = srv.handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "compare_versions", "arguments": args}})).unwrap()["result"].clone();
        assert_eq!(r["content"].as_array().unwrap().len(), 3, "{r}");
        assert_eq!(r["structuredContent"]["parts"]["changed"], json!(["lid"]));
        let c = srv.call("duplicate_model", &json!({"model": "m.rhai", "version": v1["version"]})).unwrap();
        assert_eq!(std::fs::read_to_string(d.join(c["model"].as_str().unwrap())).unwrap(), src("global::W"));
        drop(srv);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn requests_and_values_from_the_studio() {
        let d = ws();
        let text = "const TALL = 1.0;\nconst LID = 0xAA3300;\nfn build() { box(1, global::TALL, 1).move(0, global::TALL / 2, 0).named(\"body\") + box(1, 0.1, 1, global::LID).move(0, -1, 0).named(\"lid\") }";
        std::fs::write(d.join("m.rhai"), text).unwrap();
        let store = Store::init(&d, None).unwrap();
        let srv = Server::new(&d, true).unwrap();
        let v1 = srv.call("build_model", &json!({"model": "m.rhai", "out": "o"})).unwrap()["project"].clone();
        let id = v1["version"].as_str().unwrap();

        let dir = store.scratch_once().unwrap();
        let (glb, info) = tracked::trial(&store, id, &json!({"TALL": 2.0}), None, &dir).unwrap();
        assert!(glb.starts_with(b"glTF"));
        assert_eq!((info["changed"].clone(), info["size_m"]["height"].clone()), (json!(["body"]), json!(3.05)), "{info}");
        let mut last = json!(null);
        tracked::influence(&store, id, &dir, Duration::from_secs(60), |v| { last = v.clone(); Ok(()) }).unwrap();
        assert_eq!(last, json!({"TALL": ["body"], "LID": ["lid"]}));
        let op = Operation::begin(&store, &Actor::new("studio", "studio"), "adjust", Some("m.rhai")).unwrap();
        op.annotate("variant", json!({"from": id, "values": {"TALL": 1.5}}));
        tracked::variant(op, &dir).unwrap();
        let v2 = store.assets()[0]["current"].as_str().unwrap().to_string();
        let made = store.version(&v2).unwrap();
        assert!(v2 != id && made["variant"].is_null());
        assert_eq!(made["parameters"], json!({"TALL": {"from": 1.0, "to": 1.5}}));
        assert!(std::fs::read_to_string(d.join("m.rhai")).unwrap().contains("TALL = 1.5"));

        let msg = |name: &str, args: Value| srv.handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": args}})).unwrap()["result"].clone();
        assert!(msg("next_request", json!({}))["structuredContent"]["request"].is_null());
        store
            .ask(geomeshy_project::NewRequest { text: "Mais robusto".into(), version: Some(id.into()), file: None, parts: vec!["body".into()], point: None, picture: Some(b"png".to_vec()), reference: None, to: None })
            .unwrap();
        assert!(msg("project_status", json!({}))["structuredContent"]["studio_requests"].is_string());
        let r = msg("next_request", json!({"wait_seconds": 1}));
        let got = &r["structuredContent"];
        assert_eq!((got["text"].clone(), got["parts"].clone(), r["content"][1]["type"].clone()), (json!("Mais robusto"), json!(["body"]), json!("image")));
        assert!(got["rules"].to_string().contains("duplicate_model"), "it was asked about an older version");
        assert!(msg("project_status", json!({}))["structuredContent"]["studio_requests"].is_null());
        let done = msg("finish_request", json!({"request": got["request"], "reply": "Não dá", "declined": true}));
        assert_eq!(done["structuredContent"]["state"], json!("declined"));
        // From a picture alone: the agent sees it, and knows where it is.
        let new = geomeshy_project::NewRequest { text: "Isto".into(), version: None, file: None, parts: vec![], point: None, picture: None, reference: Some((b"\xFF\xD8\xFF\xE0".to_vec(), "jpg")), to: None };
        store.ask(new).unwrap();
        let r = msg("next_request", json!({}));
        let got = &r["structuredContent"];
        assert_eq!((&got["reference"], &r["content"][1]["mimeType"]), (&json!("references/reference.jpg"), &json!("image/jpeg")));
        assert!(got["rules"].to_string().contains("compare_reference"));
        let ro = Server::new(&d, false).unwrap();
        assert!(ro.call("next_request", &json!({})).is_err());
        drop(srv);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn only_accepted_candidates_become_versions() {
        let d = ws();
        std::fs::write(d.join("plan.json"), r#"{"schema": 1, "parts": [{"id": "base"}]}"#).unwrap();
        std::fs::write(d.join("m.geo"), "box base 1 1 1 #cccccc 0 0.5 0").unwrap();
        let srv = Server::new(&d, true).unwrap();
        let call = |name: &str, args: Value| srv.call(name, &args).unwrap();
        call("init_project", json!({}));
        call("init_run", json!({"run": "run", "plan": "plan.json"}));
        call("build_candidate", json!({"run": "run", "model": "m.geo"}));
        let store = Store::open(&d).unwrap();
        assert!(store.assets().is_empty());
        call("decide_candidate", json!({"run": "run", "accept": false, "evidence": "too plain"}));
        assert!(store.assets().is_empty());
        let c = call("build_candidate", json!({"run": "run", "model": "m.geo"}));
        call("decide_candidate", json!({"run": "run", "accept": true, "evidence": "good"}));
        let st = store.state().unwrap();
        assert_eq!(st["assets"][0]["version"]["revision"], c["id"]);
        assert_eq!(st["assets"][0]["model"], json!("m.geo"));
        drop(srv);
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
