//! GeoMeshy model host. File loading supports the compact static `.geo` language
//! and sandboxed Rhai scripts (`.rhai`); the inline `run_model` API evaluates Rhai.
//!
//! A model file defines `fn build()` returning a mesh, and may set top-level
//! constants read by the build pipeline (the same contract as the Python engine):
//!
//! ```rhai
//! const TITLE = "Robot arm";
//! const STYLE = "toon";                       // or "studio", "toon-advanced", "anime"
//! const EXPECT = #{ height: [0.8, 1.2] };      // checked ranges, meters
//! const RULER = 0.1;                           // tick unit on the sheet
//! const NOTES = ["what changed"];
//! const VIEWS = ["front", "side", "three_quarter"];
//! const MATERIALS = #{ base: #{ metallic: 0.7, roughness: 0.3 } };
//! const TEXTURES = #{ base: #{ material: "brushed-steel", scale: 1.0 } };  // docs/materials.md
//! const LIGHT = #{ sky: #{ power: 0.5 }, lights: [#{ kind: "point", at: [0, 2, 0], power: 60 }] };  // docs/texture-baking.md
//! const RIG = #{ joints: #{ arm: #{ parent: "base", pivot: [0, 0.2, 0] } }, animations: [] };
//!
//! fn build() { box(0.6, 0.2, 0.5).move(0, 0.1, 0).named("base") }
//! fn build_high() { ... }                           // optional, detail for `geomeshy bake`
//! fn build_lods() { #{ "1": box(0.6, 1, 0.5) } }   // optional
//! fn build_collision() { box(0.6, 1, 0.5) }        // optional
//! fn extra_checks(m) { #{ } }                       // optional
//! ```
//!
//! Inside functions, read top-level constants with `global::NAME`. Other model files
//! in the same folder can be imported: `import "iter_01_blockout" as c1;` (their
//! constants must be `export const`). Scripts have no file, network or process access.

use std::path::{Path, PathBuf};

use std::time::{Duration, Instant};

use rhai::{Dynamic, Engine, Scope, AST};
use serde_json::Value;

use geomeshy_materials::{pick, Use};
use geomeshy_mesh::Mesh;

mod api;
mod body;
mod puppet;
mod asset;
mod declarative;
pub mod discovery;
pub mod guides;
pub mod help;
mod tracked_imports;

pub use api::register;
pub use asset::Asset;
pub use body::load_body;

/// Everything a model file declares.
#[derive(Clone, Debug, Default)]
pub struct Meta {
    pub title: Option<String>,
    pub expect: Option<Value>,
    pub ruler: Option<f64>,
    pub notes: Vec<String>,
    pub style: Option<String>,
    pub views: Option<Vec<String>>,
    pub materials: Option<Value>,
    pub rig: Option<Value>,
    /// Camera, ground, lights and materials for `geomeshy beauty` (docs/scene.md).
    pub scene: Option<Value>,
    /// Camera, lights, sky and floor for `geomeshy stage` (docs/stage.md).
    pub stage: Option<Value>,
    /// Shots for `geomeshy film` (docs/stage.md).
    pub film: Option<Value>,
    /// Reference pictures measured in pixels for `geomeshy likeness` (docs/likeness.md).
    pub reference: Option<Value>,
    /// Library materials on parts (docs/materials.md).
    pub textures: Vec<Use>,
    /// Sun, lamps and sky for `geomeshy bake` (docs/texture-baking.md#light).
    pub light: Option<Value>,
}

/// A built model.
#[derive(Clone, Debug)]
pub struct Model {
    pub mesh: Mesh,
    pub meta: Meta,
    /// (level, mesh) in ascending level order.
    pub lods: Vec<(String, Mesh)>,
    pub collision: Option<Mesh>,
    pub extra: Option<Value>,
    /// Set when `build()` returned objects: `mesh` is then only their preview.
    pub asset: Option<Asset>,
    /// Result of `fn data()`, saved next to the model for the game to read.
    pub data: Option<Value>,
}

/// A fully configured sandboxed engine. `base` is the folder imports resolve from.
pub fn engine(base: Option<&Path>) -> Engine {
    engine_limited(base, None)
}

/// Like [`engine`], aborting scripts that run longer than `limit`.
pub fn engine_limited(base: Option<&Path>, limit: Option<Duration>) -> Engine {
    let mut e = Engine::new();
    if let Some(limit) = limit {
        let start = Instant::now();
        e.on_progress(move |ops| {
            if ops % 4096 == 0 && start.elapsed() > limit {
                Some(Dynamic::from(format!(
                    "model exceeded the {}s time limit",
                    limit.as_secs()
                )))
            } else {
                None
            }
        });
    }
    e.set_max_call_levels(256);
    e.set_max_expr_depths(256, 256);
    match base {
        Some(dir) => {
            let mut r = rhai::module_resolvers::FileModuleResolver::new_with_path(dir);
            r.enable_cache(true);
            e.set_module_resolver(r);
        }
        None => {
            e.set_module_resolver(rhai::module_resolvers::DummyModuleResolver::new());
        }
    }
    e.on_print(|s| eprintln!("{s}"));
    e.on_debug(|s, _, pos| eprintln!("[debug {pos}] {s}"));
    register(&mut e);
    e
}

fn to_json(d: &Dynamic) -> Result<Value, String> {
    rhai::serde::from_dynamic::<Value>(d).map_err(|e| e.to_string())
}

fn scope_value(scope: &Scope, name: &str) -> Option<Dynamic> {
    scope.get_value::<Dynamic>(name).filter(|d| !d.is_unit())
}

fn read_meta(scope: &Scope) -> Result<Meta, String> {
    let s = |n: &str| -> Result<Option<String>, String> {
        scope_value(scope, n)
            .map(|d| {
                d.into_string()
                    .map_err(|t| format!("{n} must be a string, not {t}"))
            })
            .transpose()
    };
    let list = |n: &str| -> Result<Option<Vec<String>>, String> {
        scope_value(scope, n)
            .map(|d| {
                d.into_typed_array::<rhai::ImmutableString>()
                    .map(|a| a.into_iter().map(|x| x.to_string()).collect())
                    .map_err(|_| format!("{n} must be a list of strings"))
            })
            .transpose()
    };
    let ruler = match scope_value(scope, "RULER") {
        None => None,
        Some(d) => Some(api::num(&d).map_err(|_| "RULER must be a number".to_string())?),
    };
    Ok(Meta {
        title: s("TITLE")?,
        expect: scope_value(scope, "EXPECT")
            .map(|d| to_json(&d))
            .transpose()?,
        ruler,
        notes: list("NOTES")?.unwrap_or_default(),
        style: s("STYLE")?,
        views: list("VIEWS")?,
        materials: scope_value(scope, "MATERIALS")
            .map(|d| to_json(&d))
            .transpose()?,
        rig: scope_value(scope, "RIG").map(|d| to_json(&d)).transpose()?,
        scene: scope_value(scope, "SCENE")
            .map(|d| to_json(&d))
            .transpose()?,
        stage: scope_value(scope, "STAGE")
            .map(|d| to_json(&d))
            .transpose()?,
        film: scope_value(scope, "FILM").map(|d| to_json(&d)).transpose()?,
        reference: scope_value(scope, "REFERENCE").map(|d| to_json(&d)).transpose()?,
        textures: match scope_value(scope, "TEXTURES") {
            Some(d) => geomeshy_materials::uses(&to_json(&d)?)?,
            None => Vec::new(),
        },
        light: scope_value(scope, "LIGHT").map(|d| to_json(&d)).transpose()?,
    })
}

/// Readable script error; termination by the time limit reports its reason.
fn fmt_err(err: Box<rhai::EvalAltResult>, src: &str) -> String {
    let mut cur: &rhai::EvalAltResult = &err;
    let mut local = true;
    loop {
        match cur {
            rhai::EvalAltResult::ErrorTerminated(token, _) => return token.to_string(),
            rhai::EvalAltResult::ErrorInFunctionCall(_, source, inner, _) => {
                local &= source.is_empty();
                cur = inner;
            }
            rhai::EvalAltResult::ErrorInModule(_, inner, _) => {
                local = false;
                cur = inner;
            }
            _ => {
                // Positions inside imported files do not refer to `src`.
                let src = if local { src } else { "" };
                return help::explain(&err.to_string(), cur.position(), src);
            }
        }
    }
}

fn has_fn(ast: &AST, name: &str, params: usize) -> bool {
    ast.iter_functions()
        .any(|f| f.name == name && f.params.len() == params)
}

fn located(path: &Path, e: impl std::fmt::Display) -> String {
    format!("{}: {e}", path.display())
}

/// Load and build a `.geo` declaration or `.rhai` script from a file.
pub fn load_model(path: &Path) -> Result<Model, String> {
    load_model_limited(path, None)
}

/// [`load_model`] with a wall-clock limit for the script.
pub fn load_model_limited(path: &Path, limit: Option<Duration>) -> Result<Model, String> {
    load_variant(path, limit, &[])
}

/// Load a model with other values for its `vary("name", default)` calls.
pub fn load_variant(path: &Path, limit: Option<Duration>, values: &[(String, f64)]) -> Result<Model, String> {
    let source = std::fs::read_to_string(path).map_err(|e| located(path, e))?;
    load_variant_with_engine(path, &source, |dir| engine_limited(Some(dir), limit), values)
}

/// Load a model and return the Rhai module sources read during evaluation.
/// Module paths are relative to the model folder unless the script requested an absolute path.
pub fn load_model_with_imports(
    path: &Path,
    source: &str,
    limit: Option<Duration>,
) -> Result<(Model, std::collections::BTreeMap<PathBuf, Vec<u8>>), String> {
    let sources = tracked_imports::Sources::default();
    let model = load_variant_with_engine(
        path,
        source,
        |dir| {
            let mut engine = engine_limited(None, limit);
            engine.set_module_resolver(tracked_imports::RecordingResolver::new(dir, sources.clone()));
            engine
        },
        &[],
    )?;
    let imports = sources.take();
    Ok((model, imports))
}

fn load_variant_with_engine(
    path: &Path,
    source: &str,
    engine: impl FnOnce(&Path) -> Engine,
    values: &[(String, f64)],
) -> Result<Model, String> {
    if path.extension().is_some_and(|ext| ext == "geo") {
        return declarative::run(source).map_err(|e| located(path, e));
    }
    let dir = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    run_variant(source, engine(dir), values).map_err(|e| located(path, e))
}

/// Detailed version of a model, for baking: the result of `fn build_high()`, a mesh or
/// objects like `build()`. `None` when the file does not define one.
pub fn load_high(path: &Path, limit: Option<Duration>) -> Result<Option<(Mesh, Option<Asset>)>, String> {
    if path.extension().is_some_and(|ext| ext == "geo") {
        return Ok(None);
    }
    let src = std::fs::read_to_string(path).map_err(|e| located(path, e))?;
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let e = engine_limited(Some(dir), limit);
    let ast = e
        .compile(&src)
        .map_err(|err| located(path, help::explain(&err.to_string(), err.position(), &src)))?;
    if !has_fn(&ast, "build_high", 0) {
        return Ok(None);
    }
    let mut scope = Scope::new();
    let fmt = |err| located(path, fmt_err(err, &src));
    e.run_ast_with_scope(&mut scope, &ast).map_err(fmt)?;
    let materials = read_meta(&scope).map_err(|e| located(path, e))?.materials;
    let built = e.call_fn::<Dynamic>(&mut scope, &ast, "build_high", ()).map_err(fmt)?;
    let asset = asset::objects(&built)
        .map(|o| asset::finish(o?, materials.as_ref()))
        .transpose()
        .map_err(|e| located(path, e))?;
    let mesh = match &asset {
        Some(_) => Mesh::default(),
        None => built
            .try_cast::<Mesh>()
            .ok_or_else(|| located(path, "build_high() must return a mesh, an object or a list of objects"))?,
    };
    Ok(Some((mesh, asset)))
}

/// Build a model from source. `base` is the folder for `import`; `None` disables imports.
pub fn run_model(src: &str, base: Option<&Path>) -> Result<Model, String> {
    run_model_limited(src, base, None)
}

pub fn run_model_limited(
    src: &str,
    base: Option<&Path>,
    limit: Option<Duration>,
) -> Result<Model, String> {
    run_variant(src, engine_limited(base, limit), &[])
}

fn run_variant(
    src: &str,
    mut e: Engine,
    values: &[(String, f64)],
) -> Result<Model, String> {
    let asked = std::rc::Rc::new(std::cell::RefCell::new(std::collections::BTreeSet::new()));
    if !values.is_empty() {
        let (values, asked) = (values.to_vec(), asked.clone());
        e.register_fn("vary", move |name: &str, value: Dynamic| {
            asked.borrow_mut().insert(name.to_string());
            values.iter().find(|v| v.0 == name).map_or(value, |v| Dynamic::from_float(v.1))
        });
    }
    let ast = e
        .compile(src)
        .map_err(|err| help::explain(&err.to_string(), err.position(), src))?;
    if !has_fn(&ast, "build", 0) {
        return Err("model must define fn build()".into());
    }
    let fmt_err = |err| fmt_err(err, src);
    let mut scope = Scope::new();
    e.run_ast_with_scope(&mut scope, &ast).map_err(fmt_err)?;
    let meta = read_meta(&scope)?;
    let call = |scope: &mut Scope, name: &str, args: Vec<Dynamic>| -> Result<Dynamic, String> {
        e.call_fn::<Dynamic>(scope, &ast, name, args)
            .map_err(fmt_err)
    };
    let built = call(&mut scope, "build", vec![])?;
    if let Some((name, _)) = values.iter().find(|v| !asked.borrow().contains(&v.0)) {
        let known: Vec<_> = asked.borrow().iter().cloned().collect();
        return Err(format!(
            "the model never calls vary(\"{name}\", value); {}",
            if known.is_empty() { "write it where the number is used".into() } else { format!("it has: {}", known.join(", ")) }
        ));
    }
    let asset = asset::objects(&built)
        .map(|o| asset::finish(o?, meta.materials.as_ref()))
        .transpose()?;
    let mesh = match &asset {
        Some(a) => geomeshy_asset::preview(&a.objects, &a.materials),
        None => {
            let kind = built.type_name();
            built.try_cast::<Mesh>().ok_or_else(|| {
                format!(
                    "build() must return a mesh, an object or a list of objects, not {kind}{}",
                    if kind == "()" { "; remove the `;` after the last expression" } else { "" }
                )
            })?
        }
    };
    let data = if has_fn(&ast, "data", 0) {
        Some(to_json(&call(&mut scope, "data", vec![])?)?)
    } else {
        None
    };
    let mut lods = Vec::new();
    if has_fn(&ast, "build_lods", 0) {
        let m = call(&mut scope, "build_lods", vec![])?
            .try_cast::<rhai::Map>()
            .ok_or("build_lods() must return a map: level -> mesh")?;
        for (k, v) in m {
            let level = k.to_string();
            if level.is_empty() || !level.chars().all(|c| c.is_ascii_digit()) {
                return Err("LOD level must be numeric".into());
            }
            lods.push((
                level,
                v.try_cast::<Mesh>()
                    .ok_or("build_lods() values must be meshes")?,
            ));
        }
        lods.sort_by_key(|(l, _)| l.parse::<u64>().unwrap_or(u64::MAX));
    }
    let collision = if has_fn(&ast, "build_collision", 0) {
        Some(
            call(&mut scope, "build_collision", vec![])?
                .try_cast::<Mesh>()
                .ok_or("build_collision() must return a mesh")?,
        )
    } else {
        None
    };
    let extra = if has_fn(&ast, "extra_checks", 1) {
        Some(to_json(&call(
            &mut scope,
            "extra_checks",
            vec![Dynamic::from(mesh.clone())],
        )?)?)
    } else {
        None
    };
    let mut mesh = mesh;
    let layers: Vec<String> = mesh.layers().into_iter().map(|l| l.0).collect();
    if let Some(u) = meta.textures.iter().find(|u| !layers.iter().any(|l| u.covers(l))) {
        return Err(format!("TEXTURES: the model has no part \"{}\"; parts: {}", u.part, layers.join(", ")));
    }
    dress(&mut mesh, &meta.textures);
    Ok(Model {
        mesh,
        meta,
        lods,
        collision,
        extra,
        asset,
        data,
    })
}

/// Give textured layers the mean color of their material: what renders and formats without
/// textures show, and what makes a change of material count as a change of the part.
pub fn dress(mesh: &mut Mesh, uses: &[Use]) {
    if uses.is_empty() {
        return;
    }
    for g in mesh.grp() {
        if let Some(u) = pick(uses, &g.name) {
            mesh.c[g.start..g.end].fill(u.color());
        }
    }
}

/// Evaluate an expression or script and return the mesh it produces (for quick
/// one-off geometry from the CLI or MCP).
pub fn eval_mesh(src: &str) -> Result<Mesh, String> {
    let e = engine_limited(None, Some(Duration::from_secs(300)));
    e.eval::<Dynamic>(src)
        .map_err(|err| fmt_err(err, src))?
        .try_cast::<Mesh>()
        .ok_or_else(|| "script must evaluate to a mesh".into())
}


/// Load a Rhai file that defines build_skin() returning a Skin.
/// Imports resolve relative to the source file, as for ordinary models.
pub fn load_skin(path:&Path)->Result<geomeshy_mesh::rig::Skin,String>{
    let src=std::fs::read_to_string(path).map_err(|e|located(path,e))?;
    let dir=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or_else(||Path::new("."));
    let e=engine_limited(Some(dir),Some(Duration::from_secs(300)));
    let ast=e.compile(&src).map_err(|e|located(path,e))?;
    if !has_fn(&ast,"build_skin",0){return Err(located(path,"model must define fn build_skin()"));}
    let mut scope=Scope::new();
    e.run_ast_with_scope(&mut scope,&ast).map_err(|e|fmt_err(e,&src))?;
    e.call_fn::<Dynamic>(&mut scope,&ast,"build_skin",())
        .map_err(|e|fmt_err(e,&src))?.try_cast::<geomeshy_mesh::rig::Skin>()
        .ok_or_else(||located(path,"build_skin() must return a Skin"))
}


/// Load a skin and optional build_animations() from the same sandboxed model.
/// The skin command never executes the ordinary build() function.
pub fn load_animated_skin(path:&Path)->Result<(geomeshy_mesh::rig::Skin,Vec<geomeshy_mesh::rig::AnimationClip>),String>{
    load_performance(path).map(|(skin,clips,_)|(skin,clips))
}

/// The same, with the constants of the file. The file must have one actor.
pub fn load_performance(path:&Path)->Result<(geomeshy_mesh::rig::Skin,Vec<geomeshy_mesh::rig::AnimationClip>,Meta),String>{
    let (mut actors,meta)=load_actors(path)?;
    if actors.len()>1{return Err(located(path,format!("build_skin() returns {} actors; choose one",actors.len())));}
    let a=actors.remove(0);
    Ok((a.skin,a.clips,meta))
}

/// A skin with the clips made for it.
pub struct Actor{pub skin:geomeshy_mesh::rig::Skin,pub clips:Vec<geomeshy_mesh::rig::AnimationClip>}

/// All actors of a file: `build_skin` returns a Skin or a list of them. `build_animations` can take
/// what `build_skin` returned as argument, which saves building it again, and gives a list of clips,
/// or for several actors one such list for each.
pub fn load_actors(path:&Path)->Result<(Vec<Actor>,Meta),String>{
    use geomeshy_mesh::rig::{AnimationClip,Skin};
    let src=std::fs::read_to_string(path).map_err(|e|located(path,e))?;
    let dir=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or_else(||Path::new("."));
    let e=engine_limited(Some(dir),Some(Duration::from_secs(300)));
    let ast=e.compile(&src).map_err(|e|located(path,e))?;
    if !has_fn(&ast,"build_skin",0){return Err(located(path,"model must define fn build_skin()"));}
    let mut scope=Scope::new();
    e.run_ast_with_scope(&mut scope,&ast).map_err(|e|fmt_err(e,&src))?;
    let meta=read_meta(&scope).map_err(|e|located(path,e))?;
    let built=e.call_fn::<Dynamic>(&mut scope,&ast,"build_skin",()).map_err(|e|fmt_err(e,&src))?;
    let several=built.is_array();
    let list=if several{built.clone().cast::<rhai::Array>()}else{vec![built.clone()]};
    if list.is_empty()||list.len()>8{return Err(located(path,"build_skin() must return 1 to 8 actors"));}
    let skins=list.into_iter().map(|v|v.try_cast::<Skin>()
        .ok_or_else(||located(path,"build_skin() must return a Skin or a list of them"))).collect::<Result<Vec<_>,_>>()?;
    let with_skin=has_fn(&ast,"build_animations",1);
    let mut clips:Vec<Vec<AnimationClip>>=vec![Vec::new();skins.len()];
    if with_skin||has_fn(&ast,"build_animations",0){
        let args=if with_skin{vec![built]}else{Vec::new()};
        let values=e.call_fn::<Dynamic>(&mut scope,&ast,"build_animations",args)
            .map_err(|e|fmt_err(e,&src))?.try_cast::<rhai::Array>()
            .ok_or_else(||located(path,"build_animations() must return an array of AnimationClip"))?;
        let rows=if several{
            values.into_iter().map(|v|v.try_cast::<rhai::Array>()
                .ok_or_else(||located(path,"build_animations() must return one list of clips for each actor"))).collect::<Result<Vec<_>,_>>()?
        }else{vec![values]};
        if rows.len()!=skins.len(){return Err(located(path,format!("build_animations() has {} lists of clips for {} actors",rows.len(),skins.len())));}
        for (to,row) in clips.iter_mut().zip(rows){
            if row.len()>32{return Err(located(path,"at most 32 animation clips"));}
            *to=row.into_iter().map(|v|v.try_cast::<AnimationClip>()
                .ok_or_else(||located(path,"build_animations() must contain AnimationClip values"))).collect::<Result<_,_>>()?;
        }
    }
    Ok((skins.into_iter().zip(clips).map(|(skin,clips)|Actor{skin,clips}).collect(),meta))
}

#[cfg(test)]
mod tests;
