// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Evaluation-depth limits of the interpreter (docs/MEMORY_AUDIT.md, R1).
//!
//! The evaluator recurses with the program it runs, and two independent bounds
//! keep that finite: a count of the calls and forced constants in progress
//! ([`Interp::max_call_depth`]) and the native stack in use
//! ([`DEFAULT_STACK_BUDGET`]). Both are exercised on the documented stack, in
//! a child process, in a debug build as in release.
//!
//! With `FS_LIMITS_MEASURE=1` the tests print what a level of each kind of
//! recursion costs, and what the accepted depth uses, instead of checking it:
//!
//! ```text
//! FS_LIMITS_MEASURE=1 cargo test -p fs-interp --test limits -- --nocapture
//! FS_LIMITS_MEASURE=1 cargo test -p fs-interp --release --test limits -- --nocapture
//! ```

#[path = "../../../tests/support/stack.rs"]
mod stack;

use fs_interp::{BuiltinResult, Host, Interp, Kernel, MemoryLoader, DEFAULT_MAX_CALL_DEPTH, DEFAULT_STACK_BUDGET};
use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

/// Every way the evaluator recurses, each behind a probe ([`probe`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Direct,
    Tail,
    DeepArg,
    Arg,
    Mutual,
    Lambda,
    Pipe,
    Loop,
    If,
    Try,
    Operator,
    Predicate,
    Lazy,
    LazyCall,
}

const KINDS: &[Kind] = &[
    Kind::Direct,
    Kind::Tail,
    Kind::DeepArg,
    Kind::Arg,
    Kind::Mutual,
    Kind::Lambda,
    Kind::Pipe,
    Kind::Loop,
    Kind::If,
    Kind::Try,
    Kind::Operator,
    Kind::Predicate,
    Kind::Lazy,
    Kind::LazyCall,
];

impl Kind {
    /// The name the specifications of the child processes use.
    fn name(self) -> &'static str {
        match self {
            Kind::Direct => "direct",
            Kind::Tail => "tail",
            Kind::DeepArg => "deep-arg",
            Kind::Arg => "arg",
            Kind::Mutual => "mutual",
            Kind::Lambda => "lambda",
            Kind::Pipe => "pipe",
            Kind::Loop => "loop",
            Kind::If => "if",
            Kind::Try => "try",
            Kind::Operator => "operator",
            Kind::Predicate => "predicate",
            Kind::Lazy => "lazy",
            Kind::LazyCall => "lazy-call",
        }
    }

    fn from_name(name: &str) -> Option<Kind> {
        KINDS.iter().copied().find(|kind| kind.name() == name)
    }
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// The kind and the size that a child process was asked to run: `<prefix>
/// <kind>:<n>`.
fn spec_of(spec: &str, prefix: &str) -> Option<(Kind, usize)> {
    let (kind, n) = spec.strip_prefix(prefix)?.split_once(':')?;
    let n: usize = n.parse().ok()?;
    Some((Kind::from_name(kind)?, n))
}

/// Both limits taken off.
const UNBOUNDED: usize = usize::MAX;

const HEADER: &str = "FeatureScript 2;\n";

/// A probe: a module whose recursion nests `n` levels deep, and the
/// expression that sets it off.
struct Probe {
    src: String,
    expr: String,
    /// What the recursion comes to when nothing stops it.
    value: String,
}

impl Probe {
    /// What evaluating [`Probe::expr`] gives: the value of the recursion,
    /// then what must still work once the recursion is over: the constant
    /// declared after it (forced then), and the module it all ran in.
    fn expected(&self) -> String {
        format!("{}|3|2|{}", self.value, self.value)
    }
}

fn probe(kind: Kind, n: usize) -> Probe {
    let head = match kind {
        // A call at the leaf of an expression.
        Kind::Direct => String::from("function f(x is number) { return x <= 0 ? 0 : f(x - 1) + 1; }\n"),
        // A call whose value is returned as it is.
        Kind::Tail => String::from("function f(x is number) { return x <= 0 ? 0 : f(x - 1); }\n"),
        // A call five operators deep in its caller's expression.
        Kind::DeepArg => String::from("function f(x is number) { return x <= 0 ? 0 : 0 + (1 * (0 + (1 * f(x - 1)))) + 1; }\n"),
        // A call made as the argument of a call made as the argument of a call.
        Kind::Arg => String::from("function f(x is number) { return x <= 0 ? 0 : g(h(f(x - 1))); }\nfunction g(x) { return x; }\nfunction h(x) { return x; }\n"),
        // Mutual recursion.
        Kind::Mutual => String::from("function even(x is number) { return x <= 0 ? true : odd(x - 1); }\nfunction odd(x is number) { return x <= 0 ? false : even(x - 1); }\n"),
        // Recursion through a lambda, and through a pipe operator.
        Kind::Lambda => String::from("function f(x is number) { const g = y => y <= 0 ? 0 : f(y - 1) + 1; return g(x); }\n"),
        Kind::Pipe => String::from("function inc(x) { return x + 1; }\nfunction f(x is number) { return x <= 0 ? 0 : (x - 1) -> f() -> inc(); }\n"),
        // The call inside loops and branches.
        Kind::Loop => String::from("function f(x is number) { var r = 0; for (var i = 0; i < 1; i = i + 1) { r = x <= 0 ? 0 : f(x - 1) + 1; } return r; }\n"),
        Kind::If => String::from("function f(x is number) { if (x <= 0) { return 0; } else { return f(x - 1) + 1; } }\n"),
        Kind::Try => String::from("function f(x is number) { try { return x <= 0 ? 0 : f(x - 1) + 1; } catch (e) { return -1; } }\n"),
        // Recursion through an operator overload, and through a typecheck predicate.
        Kind::Operator => String::from(
            "type N;\nfunction makeN(d is number) { return { \"d\": d } as N; }\noperator+(a is N, b is N) { return a.d + b.d <= 0 ? makeN(0) : makeN(a.d - 1) + b; }\nfunction f(x is number) { return (makeN(x) + makeN(0)).d; }\n",
        ),
        Kind::Predicate => String::from(
            "type T typecheck isT;\nfunction makeT(d is number) { return { \"d\": d } as T; }\npredicate isT(value) { value.d <= 0 ? true : makeT(value.d - 1).d >= 0; }\n",
        ),
        Kind::Lazy | Kind::LazyCall => String::new(),
    };
    let (tail, call, value): (String, String, String) = match kind {
        Kind::Arg => (String::new(), format!("f({n})"), "0".to_string()),
        Kind::Mutual => (String::new(), format!("even({n})"), format!("{}", n & 1 == 0)),
        Kind::Operator => (String::new(), format!("f({n})"), "0".to_string()),
        Kind::Predicate => (String::new(), format!("makeT({n}).d"), format!("{n}")),
        // A chain of constants, each defined by the one before.
        Kind::Lazy => {
            let mut s = String::from("const c0 = 1;\n");
            for i in 1..=n {
                s.push_str(&format!("const c{i} = c{} + 1;\n", i.saturating_sub(1)));
            }
            (s, format!("c{n}"), format!("{}", n.saturating_add(1)))
        }
        // Constants defined by calls of functions that force the constant before.
        Kind::LazyCall => {
            let mut s = String::from("const c0 = 1;\n");
            for i in 1..=n {
                s.push_str(&format!("function up{i}(x is number) {{ return c{} + 1; }}\nconst c{i} = up{i}({i});\n", i.saturating_sub(1)));
            }
            (s, format!("c{n}"), format!("{}", n.saturating_add(1)))
        }
        Kind::Tail => (String::new(), format!("f({n})"), "0".to_string()),
        Kind::Direct | Kind::DeepArg | Kind::Lambda | Kind::Pipe | Kind::Loop | Kind::If | Kind::Try => {
            (String::new(), format!("f({n})"), format!("{n}"))
        }
    };
    let src = format!("{HEADER}{head}{tail}export const AFTER = 3;\n");
    let expr = format!("{call} ~ \"|\" ~ AFTER ~ \"|\" ~ @getLanguageVersion() ~ \"|\" ~ {value}");
    Probe { src, expr, value }
}

/// How many calls and forced constants are in progress at the deepest point
/// of a probe of `n`.
fn nesting(kind: Kind, n: usize) -> usize {
    match kind {
        // A call of the function and one of its lambda per level, and the
        // lambda of the base case.
        Kind::Lambda => n.saturating_mul(2).saturating_add(2),
        Kind::LazyCall => n.saturating_mul(2).saturating_add(1),
        // The overload in progress, the constructor its recursion calls, and
        // the constructor of the base case.
        Kind::Operator => n.saturating_add(3),
        Kind::Predicate => n.saturating_mul(2).saturating_add(2),
        // One call per level (the arguments of the calls around it are
        // evaluated first, so they do not stack).
        _ => n.saturating_add(1),
    }
}

/// The smallest limit at which the probe of `n` comes to its expected value.
fn peak(kind: Kind, n: usize) -> Option<usize> {
    let p = probe(kind, n);
    let expected = format!("ok {}", p.expected());
    (0..=nesting(kind, n)).find(|&limit| evaluate(&p, limit, UNBOUNDED).is_some_and(|result| result == expected))
}

/// The largest `n` whose probe stays within `depth`.
fn size_within(kind: Kind, depth: usize) -> usize {
    match kind {
        Kind::Lambda => depth.saturating_sub(2) / 2,
        Kind::LazyCall => depth.saturating_sub(1) / 2,
        Kind::Operator => depth.saturating_sub(3),
        Kind::Predicate => depth.saturating_sub(2) / 2,
        _ => depth.saturating_sub(1),
    }
}

/// An interpreter with the modules, and `test/main.fs` loaded (`None` if it
/// does not load).
fn interp(modules: &[(&str, &str)], kernel: Box<dyn Kernel>) -> Option<(Interp, Rc<fs_interp::env::ModuleEnv>)> {
    let mut loader = MemoryLoader::default();
    for (path, src) in modules {
        loader.modules.insert(path.to_string(), src.to_string());
    }
    let mut i = Interp::new(kernel, Box::new(loader));
    let main = i.load_module("test/main.fs").ok()?;
    Some((i, main))
}

/// `ok <value>` or `err <first line>`.
fn text(r: fs_interp::EvalResult<fs_interp::Value>) -> String {
    match r {
        Ok(v) => format!("ok {}", v.to_fs_string()),
        Err(e) => format!("err {}", e.to_string().lines().next().unwrap_or_default()),
    }
}

/// Evaluates the probe's expression with the two limits as given (`None` if
/// the module does not load).
fn evaluate(p: &Probe, limit: usize, budget: usize) -> Option<String> {
    let (mut i, main) = interp(&[("test/main.fs", &p.src)], Box::new(fs_interp::StubKernel::new()))?;
    i.max_call_depth = limit;
    i.set_stack_budget(budget);
    Some(text(i.eval_in(&main, &p.expr)))
}

/// The evaluation failed with the depth error naming `limit`.
fn refused(got: &str, limit: usize, what: &str) {
    let expected = format!("call depth exceeded ({limit})");
    assert!(got.starts_with("err ") && got.contains(&expected), "{what}: wanted `{expected}`, got {got}");
}

/// The evaluation failed with the error of the stack probe.
fn stopped_by_the_stack(got: &str, what: &str) {
    let expected = "err runtime error: evaluation stopped: it would overflow the stack";
    assert!(got.starts_with(expected), "{what}: got {got}");
}

const TAG: &str = "fs-interp-limits";
const TEST_MEASURE: &str = "stack_per_level";
const TEST_DEFAULT: &str = "the_default_admits_its_depth_and_refuses_one_more";
const TEST_RAISED: &str = "a_raised_limit_is_stopped_by_the_stack_probe";

#[test]
fn stack_per_level() {
    if let Some(p) = stack::child_probe(TAG) {
        if let Some((kind, n)) = spec_of(&p.spec, "measure:") {
            let p = probe(kind, n);
            let levels = nesting(kind, n);
            let bytes = stack::used(move || evaluate(&p, UNBOUNDED, UNBOUNDED).unwrap()).map_or(usize::MAX, |u| u.bytes);
            stack::result(&format!("{bytes} {levels}"));
        }
        return;
    }
    // Only the measurement reads this table; what the limits are is asserted below.
    for &kind in KINDS {
        for n in [16usize, 64] {
            let (status, lines) = stack::child(TEST_MEASURE, TAG, &format!("measure:{kind}:{n}")).unwrap();
            assert!(status.success() && lines.len() == 1, "{kind} n = {n}: {status:?} {lines:?}");
            let line = lines.first().expect("one result");
            let mut parts = line.split(' ');
            let bytes: usize = parts.next().and_then(|b| b.parse().ok()).expect("bytes");
            let levels: usize = parts.next().and_then(|s| s.parse().ok()).expect("nesting");
            println!("{:>5} KiB  {:<10} n = {n:<3} nesting {levels:<3} {:>5} bytes per level", bytes / 1024, kind, bytes / levels.max(1));
        }
    }
}

#[test]
fn each_probe_nests_as_many_levels_as_it_claims() {
    // Small limits keep this short; where a probe stops does not depend on
    // the limit's size.
    for &kind in KINDS {
        for n in [1, 7] {
            assert_eq!(peak(kind, n), Some(nesting(kind, n)), "{kind}: n = {n}");
        }
        // What a probe comes to where its deepest call is refused: an error,
        // except that a `catch` sees it (see below).
        let caught = |p: &Probe, limit: usize| format!("ok {}|3|2|{}", limit.saturating_sub(2), p.value);
        let n = 7;
        let depth = nesting(kind, n);
        let at = probe(kind, n);
        assert_eq!(evaluate(&at, depth, UNBOUNDED).unwrap(), format!("ok {}", at.expected()), "{kind} at depth {depth}");
        let below = evaluate(&at, depth.saturating_sub(1), UNBOUNDED).unwrap();
        let over = probe(kind, n.saturating_add(1));
        let got = evaluate(&over, depth, UNBOUNDED).unwrap();
        if kind == Kind::Try {
            // The error is catchable like any runtime fault: the deepest
            // `catch` sees it, and the levels above that finish.
            assert_eq!(below, caught(&at, depth.saturating_sub(1)), "try below what it nests");
            assert_eq!(got, caught(&over, depth), "try past what it nests");
        } else {
            refused(&below, depth.saturating_sub(1), &format!("{kind}: a limit below what it nests"));
            refused(&got, depth, &format!("{kind}: one level more than the limit"));
        }
    }
}

#[test]
fn the_default_admits_its_depth_and_refuses_one_more() {
    if let Some(p) = stack::child_probe(TAG) {
        if let Some((kind, n)) = spec_of(&p.spec, "default:") {
            let p = probe(kind, n);
            // Exactly the stack a library caller's worker thread has.
            let run = || evaluate(&p, DEFAULT_MAX_CALL_DEPTH, DEFAULT_STACK_BUDGET);
            let result = evaluate(&p, DEFAULT_MAX_CALL_DEPTH, DEFAULT_STACK_BUDGET).unwrap();
            let bytes = stack::used(run).map_or(usize::MAX, |u| u.bytes);
            stack::result(&format!("{bytes} {result}"));
        }
        return;
    }
    let depth = DEFAULT_MAX_CALL_DEPTH;
    let budget = stack::budget();
    assert_eq!(DEFAULT_STACK_BUDGET, budget, "the probe stops at three quarters of the documented stack");
    for &kind in KINDS {
        let n = size_within(kind, depth);
        for size in [n, n + 1] {
            let (status, lines) = stack::child(TEST_DEFAULT, TAG, &format!("default:{kind}:{size}")).unwrap();
            assert!(status.success(), "{kind} n = {size}: {status:?} {lines:?}");
            let line = lines.first().unwrap_or_else(|| panic!("{kind} n = {size}: no result {lines:?}"));
            let (bytes, result) = line.split_once(' ').unwrap_or_else(|| panic!("{kind} n = {size}: {line}"));
            let bytes: usize = bytes.parse().unwrap_or_else(|e| panic!("{kind} n = {size}: {line}: {e}"));
            if size == n {
                assert_eq!(result, format!("ok {}", probe(kind, n).expected()), "{kind} at the default depth");
                if !stack::measuring() {
                    assert!(bytes <= budget, "{kind} at depth {depth} used {bytes} bytes, over the {budget}-byte budget");
                }
                println!("{kind:<10} depth {depth} (n = {n}): {} KiB of a {budget}-byte budget", bytes / 1024);
            } else if kind == Kind::Try {
                assert_eq!(result, format!("ok {}|3|2|{}", depth.saturating_sub(2), probe(kind, size).value), "try past the default depth");
            } else {
                refused(result, depth, &format!("{kind}: one level more than the default"));
            }
        }
    }
}

#[test]
fn a_lower_limit_takes_effect() {
    let p = probe(Kind::Direct, 7);
    assert_eq!(evaluate(&p, 8, UNBOUNDED).unwrap(), format!("ok {}", p.expected()));
    refused(&evaluate(&probe(Kind::Direct, 8), 8, UNBOUNDED).unwrap(), 8, "direct");
    // `c7` is the eighth constant in progress; `c8` would need a ninth.
    assert_eq!(evaluate(&probe(Kind::Lazy, 7), 8, UNBOUNDED).unwrap(), format!("ok {}", probe(Kind::Lazy, 7).expected()));
    let got = evaluate(&probe(Kind::Lazy, 8), 8, UNBOUNDED).unwrap();
    refused(&got, 8, "lazy");
    assert!(got.contains("while evaluating constant `c0`"), "{got}");
}

#[test]
fn a_raised_limit_is_stopped_by_the_stack_probe() {
    if let Some(p) = stack::child_probe(TAG) {
        if let Some(kind) = p.spec.strip_prefix("raised:").and_then(Kind::from_name) {
            let p = probe(kind, 10_000);
            let result = stack::on_stack(stack::DOCUMENTED_STACK, || evaluate(&p, UNBOUNDED, DEFAULT_STACK_BUDGET)).flatten();
            stack::result(&result.unwrap());
        }
        return;
    }
    for &kind in KINDS {
        let (status, lines) = stack::child(TEST_RAISED, TAG, &format!("raised:{kind}")).unwrap();
        assert!(status.success() && lines.len() == 1, "{kind}: the evaluation did not end on the documented stack ({status:?}) {lines:?}");
        let result = lines.first().expect("one result");
        if kind == Kind::Try {
            // The `catch` at the depth where the probe stopped sees the error.
            assert!(result.starts_with("ok "), "{kind}: {result}");
        } else {
            stopped_by_the_stack(result, &kind.to_string());
        }
    }
}

#[test]
fn a_larger_stack_and_budget_let_a_raised_limit_run() {
    let p = probe(Kind::Direct, 1000);
    let budget = 24 * 1024 * 1024;
    let used = stack::used(|| evaluate(&p, UNBOUNDED, budget));
    let result = match used {
        Some(u) => {
            println!("1000 direct calls use {} KiB", u.bytes / 1024);
            u.value.unwrap()
        }
        // Nowhere to read the figure from: run it on a large stack all the same.
        None => stack::on_stack(32 * 1024 * 1024, || evaluate(&p, UNBOUNDED, budget)).flatten().unwrap(),
    };
    assert_eq!(result, format!("ok {}", p.expected()));
}

/// `main`, which imports `lib`, and a chain of constants longer than a small limit.
const MAIN: &str = concat!(
    "FeatureScript 2;\n",
    "import(path : \"test/lib.fs\", version : \"0\");\n",
    "const c0 = 1;\nconst c1 = c0 + 1;\nconst c2 = c1 + 1;\nconst c3 = c2 + 1;\nconst c4 = c3 + 1;\n",
    "const c5 = c4 + 1;\nconst c6 = c5 + 1;\nconst c7 = c6 + 1;\nconst c8 = c7 + 1;\nconst c9 = c8 + 1;\n",
    "const c10 = c9 + 1;\nconst c11 = c10 + 1;\nconst c12 = c11 + 1;\n",
    "export const AFTER = c3 + 1;\n",
);

const LIB: &str = concat!(
    "FeatureScript 1720;\n",
    "export function spin(x is number) { return spin(x + 1); }\n",
    "export function version() { return @getLanguageVersion(); }\n",
);

#[test]
fn an_exhausted_evaluation_leaves_the_interpreter_ready_for_the_next() {
    let (mut i, main) = interp(&[("test/main.fs", MAIN), ("test/lib.fs", LIB)], Box::new(fs_interp::StubKernel::new())).unwrap();
    let lib = i.load_module("test/lib.fs").expect("lib loads");
    i.max_call_depth = 8;

    // Recursion in the imported module, started from `main`.
    refused(&text(i.eval_in(&main, "spin(0)")), 8, "through an import");
    assert_eq!(i.depth(), 0, "calls left in progress");

    // A known-good expression at once. The module is `main` again, not the
    // one the recursion ran in.
    assert_eq!(text(i.eval_in(&main, "1 + 1")), "ok 2");
    assert_eq!(text(i.eval_in(&main, "@getLanguageVersion()")), "ok 2");
    assert_eq!(text(i.eval_in(&main, "version()")), "ok 1720");
    assert_eq!(text(i.eval_in(&lib, "@getLanguageVersion()")), "ok 1720");
    assert_eq!(text(i.eval_in(&main, "@getLanguageVersion()")), "ok 2");

    // A chain of constants longer than the limit is refused...
    refused(&text(i.eval_in(&main, "c12")), 8, "constants");
    assert_eq!(i.depth(), 0, "constants left in progress");
    // ...and evaluated once the limit allows it, the constants that were
    // being forced included.
    i.max_call_depth = DEFAULT_MAX_CALL_DEPTH;
    assert_eq!(text(i.eval_in(&main, "c12")), "ok 13");
    assert_eq!(text(i.eval_in(&main, "AFTER")), "ok 5");
}

/// A kernel whose `@flaky` builtin panics the first two times it is called.
#[derive(Default)]
struct FlakyKernel {
    calls: Cell<usize>,
}

impl Kernel for FlakyKernel {
    // The panic is what this kernel is for.
    #[allow(clippy::panic)]
    fn builtin(&mut self, name: &str, _args: &[fs_interp::Value], _host: &mut dyn Host) -> BuiltinResult {
        if name != "@flaky" {
            return BuiltinResult::NotHandled;
        }
        let calls = self.calls.get().saturating_add(1);
        self.calls.set(calls);
        if calls <= 2 {
            panic!("kernel failure");
        }
        BuiltinResult::Value(fs_interp::Value::Number(7.0))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[test]
fn a_panic_through_an_entry_point_leaves_the_interpreter_ready_for_the_next() {
    let src = concat!(
        "FeatureScript 2;\n",
        "const c0 = 1;\nconst c1 = c0 + @flaky();\nconst c2 = c1 + 1;\n",
        "function deep(x is number) { return x <= 0 ? @flaky() : deep(x - 1) + 1; }\n",
        "export const LATER = c2 + 1;\n",
    );
    let (mut i, main) = interp(&[("test/main.fs", src)], Box::new(FlakyKernel::default())).unwrap();

    // A kernel builtin panics inside a call, then inside a constant being
    // forced, as the linter's `catch_unwind` would see it.
    for expr in ["deep(2)", "c2"] {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| i.eval_in(&main, expr)));
        assert!(r.is_err(), "{expr}: the kernel did not panic");
        assert_eq!(i.depth(), 0, "{expr}: evaluation left in progress");
    }

    // The kernel is still the one the interpreter started with.
    assert!(i.kernel.as_any().downcast_ref::<FlakyKernel>().is_some(), "the kernel was lost");
    assert_eq!(text(i.eval_in(&main, "deep(3)")), "ok 10");
    // The constants that were being forced are evaluated again.
    assert_eq!(text(i.eval_in(&main, "LATER")), "ok 10");
    assert_eq!(text(i.eval_in(&main, "@getLanguageVersion()")), "ok 2");
}

/// A kernel whose `@start` builtin calls back into the interpreter, the way
/// one evaluating a FeatureScript function does.
struct CallbackKernel;

impl Kernel for CallbackKernel {
    fn builtin(&mut self, name: &str, args: &[fs_interp::Value], host: &mut dyn Host) -> BuiltinResult {
        match name {
            "@start" => match host.call("f", vec![args.first().cloned().unwrap_or(fs_interp::Value::Undefined)]) {
                Ok(v) => BuiltinResult::Value(v),
                Err(e) => BuiltinResult::Error(e.to_string()),
            },
            _ => BuiltinResult::NotHandled,
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[test]
fn a_kernel_callback_is_another_call_on_the_same_stack() {
    let src = format!("{HEADER}function f(x is number) {{ return x <= 0 ? 0 : f(x - 1) + 1; }}\n");
    let (mut i, main) = interp(&[("test/main.fs", &src)], Box::new(CallbackKernel)).unwrap();
    // `@start(n)` is no call of its own; the recursion it starts is counted.
    i.max_call_depth = 8;
    assert_eq!(text(i.eval_in(&main, "@start(7)")), "ok 7");
    let got = text(i.eval_in(&main, "@start(8)"));
    refused(&got, 8, "through a kernel callback");
    i.max_call_depth = DEFAULT_MAX_CALL_DEPTH;
    let at = DEFAULT_MAX_CALL_DEPTH.saturating_sub(1);
    assert_eq!(text(i.eval_in(&main, &format!("@start({at})"))), format!("ok {at}"));
    refused(
        &text(i.eval_in(&main, &format!("@start({DEFAULT_MAX_CALL_DEPTH})"))),
        DEFAULT_MAX_CALL_DEPTH,
        "through a kernel callback at the default",
    );
}
