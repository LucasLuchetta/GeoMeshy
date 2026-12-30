//! Capture the module sources used during a tracked build.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use rhai::module_resolvers::FileModuleResolver;
use rhai::{
    Engine, EvalAltResult, GlobalRuntimeState, Module, ModuleResolver, Position, Scope, Shared,
};

pub(super) type Sources = Rc<RefCell<BTreeMap<PathBuf, Vec<u8>>>>;

pub(super) struct RecordingResolver {
    paths: FileModuleResolver,
    modules: RefCell<BTreeMap<PathBuf, Shared<Module>>>,
    sources: Sources,
}

impl RecordingResolver {
    pub(super) fn new(base: &Path, sources: Sources) -> Self {
        Self {
            paths: FileModuleResolver::new_with_path(base),
            modules: RefCell::new(BTreeMap::new()),
            sources,
        }
    }
}

impl ModuleResolver for RecordingResolver {
    fn resolve(
        &self,
        engine: &Engine,
        _source: Option<&str>,
        path: &str,
        position: Position,
    ) -> Result<Shared<Module>, Box<EvalAltResult>> {
        self.resolve_raw(
            engine,
            &mut engine.new_global_runtime_state(),
            &mut Scope::new(),
            path,
            position,
        )
    }

    fn resolve_raw(
        &self,
        engine: &Engine,
        global: &mut GlobalRuntimeState,
        scope: &mut Scope,
        path: &str,
        position: Position,
    ) -> Result<Shared<Module>, Box<EvalAltResult>> {
        let file = self.paths.get_file_path(path, None);
        if let Some(module) = self.modules.borrow().get(&file) {
            return Ok(module.clone());
        }
        let source = std::fs::read_to_string(&file)
            .map_err(|_| Box::new(EvalAltResult::ErrorModuleNotFound(path.into(), position)))?;
        let requested = Path::new(path).with_extension("rhai");
        self.sources
            .borrow_mut()
            .insert(requested, source.as_bytes().to_vec());
        // Match FileModuleResolver's shebang handling without reading the module again.
        let script = if source.starts_with("#!") {
            source.find('\n').map_or("", |offset| &source[offset..])
        } else {
            source.as_str()
        };
        let module_error = |e| Box::new(EvalAltResult::ErrorInModule(path.into(), e, position));
        let mut ast = engine.compile(script).map_err(|e| module_error(e.into()))?;
        ast.set_source(path);
        let module: Shared<Module> = Module::eval_ast_as_new_raw(engine, scope, global, &ast)
            .map_err(module_error)?
            .into();
        self.modules.borrow_mut().insert(file, module.clone());
        Ok(module)
    }
}
