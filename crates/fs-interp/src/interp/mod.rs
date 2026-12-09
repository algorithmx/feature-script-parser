//! The tree-walking evaluator.
//!
//! * `mod.rs`  — the [`Interp`] struct, module loading, top-level
//!   declarations, function calls, overload resolution, `is`/`as`.
//! * `expr.rs` — expression evaluation and assignment targets.
//! * `stmt.rs` — statements, blocks, predicate/precondition mode.
//!
//! # Recursion
//!
//! The evaluator recurses with the program it runs. Two independent bounds
//! keep that finite (docs/MEMORY_AUDIT.md, R1):
//!
//! * a *depth*: calls and top-level constants being forced are counted
//!   together, in [`Interp::max_call_depth`], and the evaluation fails with
//!   `call depth exceeded` once there are that many in progress. It is
//!   deterministic, and it is what an embedder tunes;
//! * the *native stack*: the evaluator compares the stack pointer with
//!   where the outermost evaluation started and fails with `would overflow
//!   the stack` once more than [`DEFAULT_STACK_BUDGET`] is in use. The depth
//!   alone cannot keep a raised limit safe, since what one call costs depends
//!   on the expressions in its body (the parser's own limit bounds them).
//!
//! Expression nesting itself is bounded before it gets here: the parser
//! refuses trees deeper than `fs_syntax::MAX_TREE_DEPTH`.
//!
//! An evaluation that stopped, by either bound or by an error, leaves nothing
//! in progress: the same interpreter evaluates the next expression, and the
//! constants a stopped evaluation was forcing are evaluated again on use.

mod expr;
mod stmt;

use crate::env::{Env, LazyGlobal, Lookup, ModuleEnv};
use crate::error::{Error, ErrorKind, EvalResult, Flow};
use crate::intrinsics;
use crate::kernel::{BuiltinResult, DetachedKernel, Host, Kernel};
use crate::value::{EnumDef, FnKind, Function, Overload, TypeDef, Value};
use fs_syntax::ast::{Block, FunctionSig, ItemKind, Module, Stmt, StmtKind, Version};
use fs_syntax::{parse_module, Span};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

/// Supplies module source text for an import path.
pub trait ModuleLoader {
    fn source(&self, path: &str) -> Option<String>;
}

/// Loads `onshape/std/<name>.fs` from a directory (e.g. a checkout of the
/// standard library mirror). Other paths are taken relative to the same root.
pub struct DirLoader {
    pub root: PathBuf,
}

impl ModuleLoader for DirLoader {
    fn source(&self, path: &str) -> Option<String> {
        let rel = path.strip_prefix("onshape/std/").unwrap_or(path);
        std::fs::read_to_string(self.root.join(rel)).ok()
    }
}

/// In-memory modules, for tests and embedding.
#[derive(Default)]
pub struct MemoryLoader {
    pub modules: HashMap<String, String>,
    /// Consulted for paths not in `modules`.
    pub fallback: Option<Box<dyn ModuleLoader>>,
}

impl ModuleLoader for MemoryLoader {
    fn source(&self, path: &str) -> Option<String> {
        self.modules.get(path).cloned().or_else(|| self.fallback.as_ref().and_then(|f| f.source(path)))
    }
}

pub struct Interp {
    pub kernel: Box<dyn Kernel>,
    loader: Box<dyn ModuleLoader>,
    modules: HashMap<String, Rc<ModuleEnv>>,
    /// Calls in progress, innermost last, for error traces.
    call_stack: Vec<String>,
    /// Deepest nesting of calls, and of top-level constants being forced,
    /// accepted ([`DEFAULT_MAX_CALL_DEPTH`]).
    pub max_call_depth: usize,
    /// Top-level constants being forced, outermost first.
    forcing: Vec<(Rc<ModuleEnv>, String)>,
    /// Module whose code is currently executing (for `@getLanguageVersion`).
    current_module: Option<Rc<ModuleEnv>>,
    /// Bumped whenever a module is loaded; invalidates overload caches.
    generation: u64,
    /// Evaluation fuel: a budget of function calls and loop iterations spent
    /// by `burn`. `None` (the default) is unlimited, so embedders are
    /// unaffected; a set budget turns a runaway evaluation (a hostile or
    /// pathological loop) into a runtime error instead of a hang.
    fuel: Option<u64>,
    /// How deeply public entry points are nested ([`Interp::entered`]); the
    /// outermost one starts the stack probe.
    entries: usize,
    /// Where the stack was when the outermost evaluation in progress began.
    stack_base: Option<usize>,
    /// Native stack an evaluation may use below `stack_base`
    /// ([`DEFAULT_STACK_BUDGET`]).
    stack_budget: usize,
}

/// Default of [`Interp::max_call_depth`]: calls and top-level constants
/// being forced, in progress together. The standard library loads, and its
/// constants and functions evaluate, within a depth of 6; a recursive helper
/// of a few dozen levels fits; and at this depth the deepest evaluation of
/// the test suite stays inside [`DEFAULT_STACK_BUDGET`] in a debug build,
/// which is what selects the number (docs/MEMORY_AUDIT.md, R1).
pub const DEFAULT_MAX_CALL_DEPTH: usize = 64;

/// Default stack budget of the stack probe: three quarters of
/// the documented stack, 2 MiB, the size Rust gives a spawned thread by
/// default. The rest is the caller's own frames and the margin between two
/// probes. A thread with a larger stack allows a larger budget
/// ([`Interp::set_stack_budget`]), which is what makes a larger
/// [`Interp::max_call_depth`] useful.
pub const DEFAULT_STACK_BUDGET: usize = 2 * 1024 * 1024 / 4 * 3;

/// Builtin type names accepted by `is` / `as`.
const BUILTIN_TYPES: &[&str] = &["number", "string", "boolean", "array", "map", "box", "function", "undefined"];

/// The address of a local of the calling function, as a plain number: the
/// stack grows downwards, so the deeper the evaluation, the lower it is.
#[inline(always)]
fn stack_pointer() -> usize {
    let marker = 0u8;
    std::ptr::addr_of!(marker).addr()
}

impl Interp {
    pub fn new(kernel: Box<dyn Kernel>, loader: Box<dyn ModuleLoader>) -> Interp {
        Interp {
            kernel,
            loader,
            modules: HashMap::new(),
            call_stack: Vec::new(),
            max_call_depth: DEFAULT_MAX_CALL_DEPTH,
            forcing: Vec::new(),
            current_module: None,
            generation: 0,
            fuel: None,
            entries: 0,
            stack_base: None,
            stack_budget: DEFAULT_STACK_BUDGET,
        }
    }

    /// How much native stack an evaluation may use, from its outermost entry
    /// point down, before it is stopped with an error. The default is three
    /// quarters of the documented 2 MiB stack ([`DEFAULT_STACK_BUDGET`]); set
    /// it to three quarters of the stack of the thread evaluations run on.
    /// What a call costs is measured in docs/MEMORY_AUDIT.md (R1).
    pub fn set_stack_budget(&mut self, bytes: usize) {
        self.stack_budget = bytes;
    }

    /// Calls and top-level constants being forced, in progress right now.
    pub fn depth(&self) -> usize {
        self.call_stack.len().saturating_add(self.forcing.len())
    }

    /// Are too many calls, or constants being forced, already in progress?
    fn depth_exceeded(&self) -> bool {
        self.depth() >= self.max_call_depth
    }

    /// Stop the evaluation if it has used its budget of native stack.
    #[inline]
    fn probe_stack(&self) -> EvalResult<()> {
        match self.stack_base {
            Some(base) if base.saturating_sub(stack_pointer()) >= self.stack_budget => Err(Error::runtime(format!(
                "evaluation stopped: it would overflow the stack ({} KiB in use; lower `max_call_depth`, or raise the thread's stack and the budget)",
                self.stack_budget / 1024
            ))),
            _ => Ok(()),
        }
    }

    /// A public entry point was entered: the outermost one starts the stack
    /// probe here.
    fn enter(&mut self) {
        if self.entries == 0 {
            self.stack_base = Some(stack_pointer());
        }
        self.entries = self.entries.saturating_add(1);
    }

    /// A public entry point is leaving. The outermost one leaves nothing in
    /// progress, whether the evaluation returned, failed or unwound: no call
    /// on the stack, no constant being forced, no module current.
    fn leave(&mut self) {
        self.entries = self.entries.saturating_sub(1);
        if self.entries == 0 {
            self.stack_base = None;
            self.current_module = None;
            self.call_stack.clear();
            for (module, name) in self.forcing.drain(..) {
                if let Some(lazy) = module.lazy(&name) {
                    lazy.evaluating.set(false);
                }
            }
        }
    }

    /// Run `body` as a public entry point. A panic through it (a kernel
    /// builtin) unwinds on, after [`Interp::leave`] has run.
    fn entered<T>(&mut self, body: impl FnOnce(&mut Self) -> T) -> T {
        self.enter();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(self)));
        self.leave();
        match result {
            Ok(value) => value,
            Err(payload) => std::panic::resume_unwind(payload),
        }
    }

    /// Set (or clear, with `None`) the evaluation fuel budget; see [`Interp::fuel`].
    pub fn set_fuel(&mut self, fuel: Option<u64>) {
        self.fuel = fuel;
    }

    /// The remaining fuel, if a budget is set.
    pub fn fuel(&self) -> Option<u64> {
        self.fuel
    }

    /// Spend one unit of evaluation fuel. With no budget set this is free;
    /// with a budget exhausted it is a runtime error, so the caller treats
    /// the evaluation as failed instead of letting it run forever.
    pub(crate) fn burn(&mut self, what: &str) -> EvalResult<()> {
        match &mut self.fuel {
            Some(fuel) if *fuel > 0 => {
                *fuel = fuel.saturating_sub(1);
                Ok(())
            }
            Some(_) => Err(Error::runtime(format!("evaluation step limit exceeded while {what}"))),
            None => Ok(()),
        }
    }

    /// Convenience: a stub kernel and a std-library directory.
    pub fn with_std_dir(root: impl Into<PathBuf>) -> Interp {
        Interp::new(Box::new(crate::kernel::StubKernel::new()), Box::new(DirLoader { root: root.into() }))
    }

    pub fn module(&self, path: &str) -> Option<&Rc<ModuleEnv>> {
        self.modules.get(path)
    }

    /// All loaded modules, in load order.
    pub fn modules(&self) -> Vec<Rc<ModuleEnv>> {
        let mut v: Vec<_> = self.modules.values().cloned().collect();
        v.sort_by(|a, b| a.path.cmp(&b.path));
        v
    }

    /// Empty every loaded module environment. Imports are resolved by
    /// reference, so a library with circular imports (the std library) keeps
    /// its module environments alive after the last owner is dropped: call
    /// this right before dropping the interpreter. Module environments and
    /// values obtained earlier are empty afterwards. An environment that is
    /// borrowed is left alone (called from `Drop`, this must not panic).
    pub fn release_modules(&mut self) {
        let modules = std::mem::take(&mut self.modules);
        self.current_module = None;
        self.call_stack.clear();
        self.forcing.clear();
        for m in modules.into_values() {
            if let Ok(mut v) = m.imports.try_borrow_mut() {
                v.clear();
            }
            if let Ok(mut v) = m.reexports.try_borrow_mut() {
                v.clear();
            }
            if let Ok(mut v) = m.globals.try_borrow_mut() {
                v.clear();
            }
            if let Ok(mut v) = m.ast.try_borrow_mut() {
                *v = None;
            }
            m.clear_overload_cache();
        }
    }

    // ------------------------------------------------------------------
    // Module loading
    // ------------------------------------------------------------------

    /// Load (or fetch from cache) the module at an import path such as
    /// `onshape/std/geometry.fs`.
    pub fn load_module(&mut self, path: &str) -> EvalResult<Rc<ModuleEnv>> {
        if let Some(m) = self.modules.get(path) {
            return Ok(m.clone());
        }
        let src = self.loader.source(path).ok_or_else(|| Error::new(ErrorKind::Load(format!("module not found: {path}"))))?;
        let ast = parse_module(&src).map_err(|e| Error::new(ErrorKind::Load(e.render(path, &src).to_string())))?;
        self.load_parsed(path, Rc::new(ast))
    }

    /// Load a module from an already-parsed AST under the given path.
    pub fn load_parsed(&mut self, path: &str, ast: Rc<Module>) -> EvalResult<Rc<ModuleEnv>> {
        self.generation = self.generation.saturating_add(1);
        let module = ModuleEnv::new(path);
        // Register before evaluating so circular imports resolve to this
        // (partially initialised) module instead of recursing forever.
        self.modules.insert(path.to_string(), module.clone());
        *module.ast.borrow_mut() = Some(ast.clone());
        if let Some(h) = &ast.header {
            *module.language_version.borrow_mut() = match h.version {
                Version::Number(n) => Some(n),
                Version::Sparkle => None,
            };
        }
        let scope = Env::module_scope(module.clone());

        // Pass 1: functions, predicates, operators, enums, types. These need
        // no evaluation, so declaring them first lets circular imports find
        // them even while this module is still loading.
        for item in &ast.items {
            match &item.kind {
                ItemKind::Function(f) => {
                    let ov = self.make_overload(&f.sig, &scope, &module, FnKind::Function);
                    module.declare_overload(&f.name.name, ov, item.export);
                }
                ItemKind::Operator(o) => {
                    let ov = self.make_overload(&o.sig, &scope, &module, FnKind::Function);
                    module.declare_overload(&format!("operator{}", o.op), ov, item.export);
                }
                ItemKind::Predicate(p) => {
                    let sig = Rc::new(FunctionSig {
                        params: p.params.clone(),
                        returns: None,
                        precondition: p.precondition.clone(),
                        body: p.body.clone(),
                        span: p.span,
                    });
                    let ov = Rc::new(Overload { sig, env: scope.clone(), module: module.clone(), kind: FnKind::Predicate });
                    module.declare_overload(&p.name.name, ov, item.export);
                }
                ItemKind::Enum(e) => {
                    let def = Rc::new(EnumDef {
                        name: e.name.name.clone(),
                        members: e.members.iter().map(|m| m.name.name.clone()).collect(),
                        module: path.to_string(),
                    });
                    module.declare(&e.name.name, Value::EnumType(def), true, item.export);
                }
                ItemKind::Type(t) => {
                    let def = Rc::new(TypeDef {
                        name: t.name.name.clone(),
                        typecheck: t.typecheck.as_ref().map(|i| i.name.clone()),
                        module: path.to_string(),
                    });
                    module.declare(&t.name.name, Value::Type(def), true, item.export);
                }
                ItemKind::Import(_) | ItemKind::Const(_) | ItemKind::Var(_) => {}
            }
        }

        // Pass 2: imports.
        for item in &ast.items {
            if let ItemKind::Import(imp) = &item.kind {
                let target = imp.path().ok_or_else(|| Error::new(ErrorKind::Load("import without a path".into())).at(imp.span))?;
                let dep = self.load_module(target)?;
                module.imports.borrow_mut().push(dep.clone());
                if item.export {
                    module.reexports.borrow_mut().push(dep);
                }
            }
        }

        // Pass 3: constants and variables are registered lazily and evaluated
        // on first use. This matches Onshape: the standard library both
        // forward-references constants declared later in the same file and
        // has constants whose initialisers would throw if evaluated (e.g.
        // `tolerance.fs` packages a precondition by calling a one-parameter
        // function with no arguments).
        for item in &ast.items {
            if let ItemKind::Const(v) | ItemKind::Var(v) = &item.kind {
                let is_const = matches!(item.kind, ItemKind::Const(_));
                module.declare_lazy(
                    &v.name.name,
                    LazyGlobal { init: v.init.clone(), ty: v.ty.clone(), span: v.span, evaluating: std::cell::Cell::new(false) },
                    is_const,
                    item.export,
                );
            }
        }
        Ok(module)
    }

    /// Evaluate every top-level constant of a module now, returning the
    /// errors (name → error) for the ones that fail. Useful for diagnostics.
    pub fn force_all_globals(&mut self, module: &Rc<ModuleEnv>) -> Vec<(String, Error)> {
        self.entered(|this| {
            let names: Vec<String> = module.globals.borrow().keys().cloned().collect();
            let mut failures = Vec::new();
            for name in names {
                if module.lazy(&name).is_some() {
                    if let Err(e) = this.force_global(module, &name) {
                        failures.push((name, this.locate(e, &module.path)));
                    }
                }
            }
            failures
        })
    }

    /// Evaluate a lazily-declared top-level constant, if not done already.
    fn force_global(&mut self, module: &Rc<ModuleEnv>, name: &str) -> EvalResult<Value> {
        let Some(lazy) = module.lazy(name) else {
            return Ok(match module.lookup(name) {
                Some(Lookup::Value(v)) => v,
                _ => Value::Undefined,
            });
        };
        if lazy.evaluating.get() {
            return Err(Error::runtime(format!("constant `{name}` depends on itself during initialisation")).at(lazy.span));
        }
        // Forcing a constant is evaluation like a call: a chain of constants
        // each defined by the next nests as deeply as a recursive function.
        if self.depth_exceeded() {
            return Err(
                Error::runtime(format!("call depth exceeded ({}) while evaluating constant `{name}`", self.max_call_depth)).at(lazy.span)
            );
        }
        self.probe_stack()?;
        lazy.evaluating.set(true);
        self.forcing.push((module.clone(), name.to_string()));
        let scope = Env::module_scope(module.clone());
        let saved = self.current_module.replace(module.clone());
        let result = self.eval_lazy(&lazy, &scope, name);
        self.current_module = saved;
        self.forcing.pop();
        lazy.evaluating.set(false);
        let value = result?;
        module.resolve_lazy(name, value.clone());
        Ok(value)
    }

    /// The value of a constant's declaration, in its module's scope.
    fn eval_lazy(&mut self, lazy: &LazyGlobal, scope: &Rc<Env>, name: &str) -> EvalResult<Value> {
        let value = match &lazy.init {
            Some(e) => self.eval(e, scope)?,
            None => Value::Undefined,
        };
        if let Some(ty) = &lazy.ty {
            if !self.check_type(&value, &ty.name, scope)? {
                return Err(Error::type_error(format!("`{name}` is not a {}", ty.name)).at(lazy.span));
            }
        }
        Ok(value)
    }

    /// Resolve a name from a scope, forcing lazy globals.
    pub(crate) fn lookup(&mut self, env: &Rc<Env>, name: &str) -> EvalResult<Option<Value>> {
        match env.lookup(name) {
            None => Ok(None),
            Some(Lookup::Value(v)) => Ok(Some(v)),
            Some(Lookup::Lazy(module, name)) => self.force_global(&module, &name).map(Some),
        }
    }

    pub(crate) fn overloads(&self, env: &Rc<Env>, name: &str) -> Rc<Vec<Rc<Overload>>> {
        env.module.collect_overloads(name, self.generation)
    }

    fn make_overload(&self, sig: &FunctionSig, env: &Rc<Env>, module: &Rc<ModuleEnv>, kind: FnKind) -> Rc<Overload> {
        Rc::new(Overload { sig: Rc::new(sig.clone()), env: env.clone(), module: module.clone(), kind })
    }

    fn locate(&self, mut e: Error, module: &str) -> Error {
        if e.module.is_none() {
            e.module = Some(module.to_string());
        }
        e
    }

    // ------------------------------------------------------------------
    // Public evaluation entry points
    // ------------------------------------------------------------------

    /// Evaluate an expression in the top-level scope of a loaded module.
    pub fn eval_in(&mut self, module: &Rc<ModuleEnv>, src: &str) -> EvalResult<Value> {
        let expr = fs_syntax::parse_expr(src).map_err(|e| Error::new(ErrorKind::Load(e.render("<expr>", src).to_string())))?;
        self.entered(|this| {
            let scope = Env::module_scope(module.clone());
            let saved = this.current_module.replace(module.clone());
            let r = this.eval(&expr, &scope);
            this.current_module = saved;
            r
        })
    }

    /// Call a function value with arguments.
    pub fn call(&mut self, func: &Value, args: Vec<Value>) -> EvalResult<Value> {
        self.entered(|this| this.call_value(func, args, None))
    }

    // ------------------------------------------------------------------
    // Calls
    // ------------------------------------------------------------------

    pub(crate) fn call_value(&mut self, callee: &Value, args: Vec<Value>, span: Option<Span>) -> EvalResult<Value> {
        match callee.untagged() {
            Value::Function(f) => self.call_overloads(&f.name, &f.overloads, args, span),
            other => Err(Error::type_error(format!("cannot call a {}", other.type_name()))),
        }
    }

    /// Pick the best overload for `args` and run it.
    pub(crate) fn call_overloads(
        &mut self,
        name: &str,
        overloads: &[Rc<Overload>],
        args: Vec<Value>,
        span: Option<Span>,
    ) -> EvalResult<Value> {
        let chosen = self.select_overload(overloads, &args)?.ok_or_else(|| {
            let types: Vec<String> = args.iter().map(|a| a.type_name()).collect();
            Error::type_error(format!("no overload of `{name}` accepts ({})", types.join(", ")))
        })?;
        self.invoke(name, &chosen, args, span)
    }

    /// Overload resolution: arity must match and every `is Type` parameter
    /// constraint must hold; among candidates the one satisfying the most
    /// typed parameters wins, ties going to the earliest declaration.
    fn select_overload(&mut self, overloads: &[Rc<Overload>], args: &[Value]) -> EvalResult<Option<Rc<Overload>>> {
        let mut best: Option<(usize, Rc<Overload>)> = None;
        for ov in overloads {
            if ov.sig.params.len() != args.len() {
                continue;
            }
            let mut score = 0usize;
            let mut ok = true;
            for (p, a) in ov.sig.params.iter().zip(args) {
                if let Some(ty) = &p.ty {
                    if self.check_type(a, &ty.name, &ov.env)? {
                        score = score.saturating_add(1);
                    } else {
                        ok = false;
                        break;
                    }
                }
            }
            if ok && best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, ov.clone()));
            }
        }
        Ok(best.map(|(_, ov)| ov))
    }

    fn invoke(&mut self, name: &str, ov: &Rc<Overload>, args: Vec<Value>, span: Option<Span>) -> EvalResult<Value> {
        if self.depth_exceeded() {
            return Err(Error::runtime(format!("call depth exceeded ({}) calling `{name}`", self.max_call_depth)));
        }
        self.burn("calling functions")?;
        self.run_call(name, ov, args).map_err(|e| traced(e, name, &ov.module.path, span))
    }

    /// The body of a call, with a scope holding its parameters, in the
    /// callee's module, on the call stack.
    fn run_call(&mut self, name: &str, ov: &Rc<Overload>, args: Vec<Value>) -> EvalResult<Value> {
        let scope = Env::child(&ov.env);
        for (p, a) in ov.sig.params.iter().zip(args) {
            scope.declare(&p.name.name, a, false);
        }
        self.call_stack.push(format!("{name}@{}", ov.module.path));
        let saved = self.current_module.replace(ov.module.clone());
        let result = self.run_body(name, ov, &scope);
        self.current_module = saved;
        self.call_stack.pop();
        result
    }

    fn run_body(&mut self, name: &str, ov: &Rc<Overload>, scope: &Rc<Env>) -> EvalResult<Value> {
        if let Some(pre) = &ov.sig.precondition {
            if !self.check_block(pre, scope)? {
                return Err(Error::precondition(format!("precondition of `{name}` failed")).at(pre.span));
            }
        }
        match ov.kind {
            FnKind::Predicate => Ok(Value::Bool(self.check_block(&ov.sig.body, scope)?)),
            FnKind::Function | FnKind::Lambda => self.run_function(&ov.sig.body, scope),
        }
    }

    /// The body of a function: its `return` is the value, and leaving the
    /// end of it returns `undefined`.
    fn run_function(&mut self, body: &Block, scope: &Rc<Env>) -> EvalResult<Value> {
        match self.exec_block(body, scope) {
            Ok(()) => Ok(Value::Undefined),
            Err(Flow::Return(v)) => Ok(v),
            Err(Flow::Error(e)) => Err(e),
            Err(Flow::Break) | Err(Flow::Continue) => Err(Error::runtime("`break`/`continue` outside of a loop")),
        }
    }

    /// Run a predicate or precondition block: every expression statement
    /// must evaluate to `true`. Returns `false` on the first failure.
    pub(crate) fn check_block(&mut self, block: &Block, scope: &Rc<Env>) -> EvalResult<bool> {
        let inner = Env::child(scope);
        match self.exec_stmts_checking(&block.stmts, &inner) {
            Ok(ok) => Ok(ok),
            Err(Flow::Error(e)) => Err(e),
            Err(Flow::Return(_)) => Err(Error::runtime("`return` inside a predicate")),
            Err(Flow::Break) | Err(Flow::Continue) => Err(Error::runtime("`break`/`continue` outside of a loop")),
        }
    }

    /// `@name(args)`: intrinsics first, then the kernel.
    pub(crate) fn call_builtin(&mut self, name: &str, args: Vec<Value>, span: Span) -> EvalResult<Value> {
        match name {
            "@print" => {
                let text = args.first().map(|v| v.to_fs_string()).unwrap_or_default();
                self.kernel.print(&text);
                return Ok(Value::Undefined);
            }
            "@getLanguageVersion" => {
                let v = self.current_module.as_ref().and_then(|m| *m.language_version.borrow());
                return Ok(v.map(|n| Value::Number(f64::from(u32::try_from(n).unwrap_or(u32::MAX)))).unwrap_or(Value::Undefined));
            }
            "@internalType" => {
                return Ok(Value::from(args.first().map(|v| v.type_name()).unwrap_or_default()));
            }
            _ => {}
        }
        if let Some(r) = intrinsics::call(name, &args).or_else(|| crate::matrix::call(name, &args)) {
            return r.map_err(|e| e.at(span));
        }
        // Detach the kernel so it can call back into the interpreter, and
        // put it back even if the builtin panics.
        let mut kernel = std::mem::replace(&mut self.kernel, Box::new(DetachedKernel));
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| kernel.builtin(name, &args, self)));
        self.kernel = kernel;
        let result = match result {
            Ok(result) => result,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        match result {
            BuiltinResult::Value(v) => Ok(v),
            BuiltinResult::NotHandled => Err(Error::unimplemented(name).at(span)),
            BuiltinResult::Throw(v) => Err(Error::thrown(v).at(span)),
            BuiltinResult::Error(msg) => Err(Error::runtime(format!("{name}: {msg}")).at(span)),
            BuiltinResult::Fail(e) => Err(e.prefixed(name).at(span)),
        }
    }

    // ------------------------------------------------------------------
    // Types
    // ------------------------------------------------------------------

    /// `value is <type_name>`, resolving custom types/enums in `scope`.
    pub(crate) fn check_type(&mut self, value: &Value, type_name: &str, scope: &Rc<Env>) -> EvalResult<bool> {
        if BUILTIN_TYPES.contains(&type_name) {
            return Ok(value.type_name() == type_name);
        }
        match self.lookup(scope, type_name)?.as_ref() {
            Some(Value::Type(t)) => Ok(value.has_tag(t)),
            Some(Value::EnumType(def)) => Ok(matches!(value.untagged(), Value::Enum(e) if Rc::ptr_eq(&e.def, def))),
            Some(other) => Err(Error::type_error(format!("`{type_name}` is not a type (it is a {})", other.type_name()))),
            None => Err(Error::name(format!("unknown type `{type_name}`"))),
        }
    }
    /// `value as <type_name>`: builtin types strip tags; custom types run the
    /// typecheck predicate and add the tag.
    pub(crate) fn cast(&mut self, value: Value, type_name: &str, scope: &Rc<Env>) -> EvalResult<Value> {
        if BUILTIN_TYPES.contains(&type_name) {
            let inner = value.untagged().clone();
            if inner.type_name() != type_name {
                return Err(Error::type_error(format!("cannot cast {} to {type_name}", inner.type_name())));
            }
            return Ok(inner);
        }
        match self.lookup(scope, type_name)?.as_ref() {
            Some(Value::Type(t)) => self.cast_to_type(value, t),
            // `"NAME" as SomeEnum` converts a member name to the member.
            Some(Value::EnumType(def)) => self.cast_to_enum(value, def, type_name),
            Some(other) => Err(Error::type_error(format!("`{type_name}` is not a type (it is a {})", other.type_name()))),
            None => Err(Error::name(format!("unknown type `{type_name}`"))),
        }
    }

    /// `value as T` for a custom type `T`: a value that already has the tag
    /// is returned as it is; otherwise the type's typecheck predicate must
    /// hold, and the tag is added.
    fn cast_to_enum(&mut self, value: Value, def: &Rc<EnumDef>, type_name: &str) -> EvalResult<Value> {
        match value.untagged() {
            Value::Enum(e) if Rc::ptr_eq(&e.def, def) => Ok(value.clone()),
            Value::Str(name) => match def.members.iter().position(|m| m == &**name) {
                Some(index) => Ok(Value::Enum(crate::value::EnumValue { def: def.clone(), index })),
                None => Err(Error::type_error(format!("`{name}` is not a member of enum `{type_name}`"))),
            },
            other => Err(Error::type_error(format!("cannot cast {} to enum `{type_name}`", other.type_name()))),
        }
    }

    fn cast_to_type(&mut self, value: Value, t: &Rc<TypeDef>) -> EvalResult<Value> {
        if value.has_tag(t) {
            return Ok(value);
        }
        if let Some(pred_name) = &t.typecheck {
            let pred = self.typecheck_predicate(t, pred_name)?;
            self.check_typecheck(&value, &pred, pred_name, &t.name)?;
        }
        Ok(Value::Tagged(t.clone(), Rc::new(value)))
    }

    /// The typecheck predicate of a type, looked up in the module that
    /// declares the type.
    fn typecheck_predicate(&mut self, t: &Rc<TypeDef>, pred_name: &str) -> EvalResult<Value> {
        let decl_module = self
            .modules
            .get(&t.module)
            .cloned()
            .ok_or_else(|| Error::name(format!("module `{}` for type `{}` not loaded", t.module, t.name)))?;
        let decl_scope = Env::module_scope(decl_module);
        self.lookup(&decl_scope, pred_name)?.ok_or_else(|| Error::name(format!("typecheck predicate `{pred_name}` not found")))
    }

    /// Runs a typecheck predicate on a value; an error unless it returns `true`.
    fn check_typecheck(&mut self, value: &Value, pred: &Value, pred_name: &str, ty: &str) -> EvalResult<()> {
        let ok = self.call_value(pred, vec![value.clone()], None)?;
        if ok.as_bool() != Some(true) {
            return Err(Error::type_error(format!("value does not satisfy typecheck `{pred_name}` for `{ty}`: {value:?}")));
        }
        Ok(())
    }

    /// Build a closure for `function(...) {...}` or a lambda.
    pub(crate) fn make_closure(&self, name: &str, sig: Rc<FunctionSig>, env: &Rc<Env>, kind: FnKind) -> Value {
        Value::Function(Rc::new(Function {
            name: name.to_string(),
            overloads: vec![Rc::new(Overload { sig, env: env.clone(), module: env.module.clone(), kind })],
        }))
    }
}

/// An error of a call, with the call recorded in it: its span if the error
/// has none, and a frame of the trace.
fn traced(mut e: Error, name: &str, module: &str, span: Option<Span>) -> Error {
    if let Some(s) = span {
        e = e.at(s);
    }
    if e.trace.len() < 32 {
        e.trace.push(format!("{name}@{module}"));
    }
    e
}

impl Interp {
    /// Scope used to resolve names for [`Host`] calls: the module currently
    /// executing, or the first loaded module.
    fn host_scope(&self) -> Option<Rc<Env>> {
        self.current_module.clone().or_else(|| self.modules().into_iter().next()).map(Env::module_scope)
    }

    fn host_lookup(&mut self, name: &str) -> EvalResult<Value> {
        if let Some(scope) = self.host_scope() {
            if let Some(v) = self.lookup(&scope, name)? {
                return Ok(v);
            }
        }
        for m in self.modules() {
            if m.exports.borrow().contains(name) {
                let scope = Env::module_scope(m.clone());
                if let Some(v) = self.lookup(&scope, name)? {
                    return Ok(v);
                }
            }
        }
        Err(Error::name(format!("host: `{name}` is not defined in any loaded module")))
    }
}

impl Interp {
    fn host_cast(&mut self, value: Value, type_name: &str) -> EvalResult<Value> {
        let ty = self.host_lookup(type_name)?;
        let Value::Type(t) = &ty else {
            return Err(Error::type_error(format!("host: `{type_name}` is not a type")));
        };
        // Cast in the declaring module's scope so the typecheck resolves.
        let module = self.modules.get(&t.module).cloned().ok_or_else(|| Error::name(format!("module `{}` not loaded", t.module)))?;
        let scope = Env::module_scope(module);
        Interp::cast(self, value, type_name, &scope)
    }

    fn host_is_type(&mut self, value: &Value, type_name: &str) -> EvalResult<bool> {
        let ty = self.host_lookup(type_name)?;
        match &ty {
            Value::Type(t) => Ok(value.has_tag(t)),
            Value::EnumType(def) => Ok(matches!(value.untagged(), Value::Enum(e) if Rc::ptr_eq(&e.def, def))),
            _ => Err(Error::type_error(format!("host: `{type_name}` is not a type"))),
        }
    }
}

impl Host for Interp {
    fn call(&mut self, name: &str, args: Vec<Value>) -> EvalResult<Value> {
        self.entered(|this| {
            // Merge overloads across modules the way a call site would.
            let found = this.host_scope().map(|scope| this.overloads(&scope, name)).filter(|overloads| !overloads.is_empty());
            match found {
                Some(overloads) => this.call_overloads(name, &overloads, args, None),
                None => this.host_lookup(name).and_then(|f| this.call_value(&f, args, None)),
            }
        })
    }

    fn global(&mut self, name: &str) -> EvalResult<Value> {
        self.entered(|this| this.host_lookup(name))
    }

    fn cast(&mut self, value: Value, type_name: &str) -> EvalResult<Value> {
        self.entered(|this| this.host_cast(value, type_name))
    }

    fn is_type(&mut self, value: &Value, type_name: &str) -> EvalResult<bool> {
        self.entered(|this| this.host_is_type(value, type_name))
    }
}

/// Dropping the interpreter releases every loaded module environment.
/// Module environments reference each other (imports) and themselves
/// (functions, cached overloads), so without this they would leak.
impl Drop for Interp {
    fn drop(&mut self) {
        self.release_modules();
    }
}

/// Wrap a lambda's expression body as `{ return expr; }`.
pub(crate) fn return_block(expr: &fs_syntax::ast::Expr) -> Block {
    Block { stmts: vec![Stmt { annotation: None, kind: StmtKind::Return(Some(expr.clone())), span: expr.span }], span: expr.span }
}
