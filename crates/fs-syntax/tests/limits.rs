// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! The parser's nesting limit (docs/MEMORY_AUDIT.md, R2): both sides of the
//! boundary, with small budgets and with the default one; where the error
//! points; what recovery keeps; and the property the limit rests on — a tree
//! is accepted exactly when it is no deeper than the limit.
//!
//! Inputs far past the limit run in a child process on the documented stack,
//! in a debug build as in release.

#[path = "../../../tests/support/shapes.rs"]
mod shapes;
#[path = "../../../tests/support/stack.rs"]
mod stack;

use fs_syntax::ast::{ItemKind, Module, StmtKind};
use fs_syntax::{
    parse_expr, parse_module, parse_module_recovering, parse_module_recovering_with_limit, parse_module_with_limit, ParseError,
    ParseResult, MAX_TREE_DEPTH,
};
use shapes::{Shape, SHAPES, STMT_SHAPES};

const LIMIT: u32 = MAX_TREE_DEPTH;

/// The generators build the depth they claim, measured through the public
/// visitor, so that a boundary test at a given depth sits on the boundary.
#[test]
fn shapes_have_the_depth_they_claim() {
    for s in SHAPES {
        for n in [0usize, 1, 2, 3, 12, 13, 25, 26, 127] {
            let m = parse_module_with_limit(&s.module(n), u32::MAX).unwrap_or_else(|e| panic!("{} at {n}: {e}", s.name()));
            assert_eq!(shapes::tree_depth(&m), shapes::built_depth(s.name(), n).unwrap(), "{} at {n}", s.name());
            assert_eq!(shapes::levels_for(s.name(), shapes::built_depth(s.name(), n).unwrap()), Some(n), "{} back from {n}", s.name());
        }
    }
    for s in STMT_SHAPES {
        for n in [0usize, 1, 2, 3, 7, 40] {
            let m = parse_module_with_limit(&s.module(n), u32::MAX).unwrap_or_else(|e| panic!("{} at {n}: {e}", s.name()));
            assert_eq!(shapes::tree_depth(&m), shapes::built_depth(s.name(), n).unwrap(), "{} at {n}", s.name());
        }
    }
}

/// The text a diagnostic's span covers: a non-empty part of the file.
fn at<'a>(src: &'a str, e: &ParseError) -> &'a str {
    let text =
        usize::try_from(e.span.start).ok().zip(usize::try_from(e.span.end).ok()).and_then(|(start, end)| src.get(start..end)).unwrap_or("");
    assert!(!text.is_empty(), "span {:?} of {} bytes", e.span, src.len());
    text
}

/// The parse failed with the limit's own error: it names `limit` and points
/// into the file. `None` if it was accepted.
fn refused<T: std::fmt::Debug>(r: ParseResult<T>, limit: u32, src: &str) -> Option<ParseError> {
    let e = r.err()?;
    assert!(e.message.contains(&format!("implementation limit of {limit} levels")), "not the limit's error: {}", e.message);
    at(src, &e);
    Some(e)
}

fn names(m: &Module) -> Vec<String> {
    m.items
        .iter()
        .map(|i| match &i.kind {
            ItemKind::Const(d) | ItemKind::Var(d) => d.name.name.clone(),
            ItemKind::Function(f) => f.name.name.clone(),
            other => format!("{other:?}").chars().take(12).collect(),
        })
        .collect()
}

#[test]
fn a_tree_at_the_limit_is_accepted_and_one_deeper_is_refused() {
    let depth = usize::try_from(LIMIT).unwrap();
    for name in shapes::all_names() {
        // The deepest the shape can be at or under the limit, and the least
        // it can be over it (the statement shapes step by 2 or 3).
        let (at, over) = shapes::depths_around(name, depth).unwrap();
        let levels = shapes::levels_for(name, at).unwrap();
        let src = shapes::module_of(name, levels).unwrap();
        let m = parse_module(&src).unwrap_or_else(|e| panic!("{name} at {at}: {e}"));
        assert_eq!(shapes::tree_depth(&m), at, "{name}");
        // The deepest accepted tree still prints, and dumps as JSON.
        assert!(fs_syntax::print_module(&m).len() > src.len() / 2, "{name}: printed");
        assert!(serde_json::to_string(&m).unwrap().len() > src.len(), "{name}: JSON");
        let src = shapes::module_of(name, shapes::levels_for(name, over).unwrap()).unwrap();
        refused(parse_module(&src), LIMIT, &src).unwrap();
        if let Some(s) = Shape::from_name(name) {
            parse_expr(&s.expr(levels)).unwrap_or_else(|e| panic!("{name}: expression at the limit: {e}"));
            let over = s.expr(shapes::levels_for(name, over).unwrap());
            refused(parse_expr(&over), LIMIT, &over).unwrap();
        }
    }
}

#[test]
fn small_budgets_exercise_both_sides_of_every_shape() {
    for budget in 0u32..=24 {
        let depth = usize::try_from(budget).unwrap();
        for name in shapes::all_names() {
            // A tree `budget` deep is accepted with a budget of `budget` ...
            if let Some(levels) = shapes::levels_for(name, depth) {
                let src = shapes::module_of(name, levels).unwrap();
                let m = parse_module_with_limit(&src, budget).unwrap_or_else(|e| panic!("{name} at {depth} with budget {budget}: {e}"));
                assert_eq!(shapes::tree_depth(&m), depth, "{name}");
            }
            // ... and refused with one less.
            if let Some(levels) = shapes::levels_for(name, depth + 1) {
                let src = shapes::module_of(name, levels).unwrap();
                refused(parse_module_with_limit(&src, budget), budget, &src).unwrap();
            }
        }
    }
}

#[test]
fn the_error_names_the_limit_and_covers_what_was_refused() {
    // A node formed over its children: the construct that went over. Here
    // the parenthesis that makes the fourth level.
    let src = String::from("FeatureScript 2;\nexport const D = ((((1))));\n");
    let e = refused(parse_module_with_limit(&src, 3), 3, &src).unwrap();
    assert_eq!(at(&src, &e), "(((1)))");
    let src = String::from("FeatureScript 2;\nexport const D = !!!!1;\n");
    let e = refused(parse_module_with_limit(&src, 3), 3, &src).unwrap();
    assert_eq!(at(&src, &e), "!!!1");
    // A chain assembled in a loop: the chain as far as it was built.
    let src = String::from("FeatureScript 2;\nexport const D = 1.a.a.a.a;\n");
    let e = refused(parse_module_with_limit(&src, 3), 3, &src).unwrap();
    assert_eq!(at(&src, &e), "1.a.a.a");
    // The descent itself: the token at which it stopped.
    let src = format!("FeatureScript 2;\nexport const D = {}1{};\n", "(".repeat(40), ")".repeat(40));
    let e = refused(parse_module_with_limit(&src, 3), 3, &src).unwrap();
    assert_eq!(at(&src, &e), "(");
    let opened = src[..usize::try_from(e.span.start).unwrap()].matches('(').count();
    assert!(opened >= 3, "refused after {opened} parentheses");
    // A statement that is complete but too tall for its place: the statement.
    let src = String::from("FeatureScript 2;\nfunction f() { if (c) if (c) if (c) 1; return 2; }\n");
    let e = refused(parse_module_with_limit(&src, 4), 4, &src).unwrap();
    assert_eq!(at(&src, &e), "if (c) if (c) if (c) 1;");
    // The same inside a function body, through an expression of its own.
    let src = String::from("FeatureScript 2;\nfunction f() { return ((((1)))); }\n");
    refused(parse_module_with_limit(&src, 3), 3, &src);
}

#[test]
fn recovery_keeps_what_follows_a_refused_construct() {
    const LIMIT: u32 = 16;
    let src = format!(
        "FeatureScript 2;\n\
         export const DEEP = {}1;\n\
         export const AFTER = 3;\n\
         export function f() {{ return {}1{}; }}\n\
         export function g() {{ const x = 1; {{ {}1; }} return x; }}\n\
         export const LAST = AFTER + 1;\n",
        "!".repeat(40),
        "(".repeat(40),
        ")".repeat(40),
        "if (c) ".repeat(40),
    );
    let out = parse_module_recovering_with_limit(&src, LIMIT);
    let hard: Vec<&fs_syntax::SyntaxDiagnostic> = out.diagnostics.iter().filter(|d| d.is_hard_error()).collect();
    assert_eq!(hard.len(), 3, "{:?}", out.diagnostics);
    for d in &hard {
        assert!(d.message.contains(&format!("implementation limit of {LIMIT} levels")), "{}", d.message);
        assert_eq!(d.code, fs_syntax::codes::SYNTAX_ERROR);
    }
    // Item-level recovery keeps the declarations after the refused one;
    // statement-level recovery keeps the functions, and the statements after
    // the refused one in each body.
    assert_eq!(names(&out.module), ["AFTER", "f", "g", "LAST"]);
    let ItemKind::Function(f) = &out.module.items[1].kind else { panic!("f is retained") };
    assert!(f.sig.body.stmts.is_empty(), "{:?}", f.sig.body.stmts);
    let ItemKind::Function(g) = &out.module.items[2].kind else { panic!("g is retained") };
    let stmts: Vec<&StmtKind> = g.sig.body.stmts.iter().map(|s| &s.kind).collect();
    assert_eq!(stmts.len(), 3, "{stmts:?}");
    assert!(matches!(stmts[0], StmtKind::Const(_)) && matches!(stmts[1], StmtKind::Block(b) if b.stmts.is_empty()));
    assert!(matches!(stmts[2], StmtKind::Return(Some(_))));
    // The strict entry point reports the first of them.
    let e = refused(parse_module_with_limit(&src, LIMIT), LIMIT, &src).unwrap();
    assert_eq!(e.span, hard[0].span);
}

#[test]
fn recovery_after_a_refused_statement_leaves_the_next_one_alone() {
    // One statement too deep in a function body, each kind refused in its own
    // way: an expression over the limit while it is parsed (its statement is
    // dropped), a statement complete but too tall for its place (an empty one
    // stands in for it, or for the nested statement that did not fit). In
    // every case: one error, the statement after it intact, the tree that
    // comes back within the limit.
    const LIMIT: u32 = 6;
    let over = [
        "return (1 + (1 + (1 + (1 + (1)))));",
        "if (c) if (c) if (c) if (c) if (c) 1;",
        "{ { { { 1; } } } }",
        "try { { { 1; } } } catch (e) {}",
        "while (c) if (c) if (c) if (c) if (c) 1;",
        "for (;;) if (c) if (c) if (c) if (c) 1;",
    ];
    let complete =
        ["if (c) if (c) if (c) if (c) 1;", "{ { { { 1; } } } }", "try { { { 1; } } } catch (e) {}", "while (c) if (c) if (c) if (c) 1;"];
    for deep in over.iter().chain(complete.iter()) {
        let src = format!("FeatureScript 2;\nfunction f() {{ const x = 1; {deep} return x; }}\nfunction h() {{ return 7; }}\n");
        let out = parse_module_recovering_with_limit(&src, LIMIT);
        assert_eq!(out.diagnostics.len(), 1, "{deep:?}: {:?}", out.diagnostics);
        assert!(out.diagnostics[0].message.contains(&format!("implementation limit of {LIMIT} levels")), "{deep:?}");
        assert_eq!(names(&out.module), ["f", "h"], "{deep:?}");
        let ItemKind::Function(f) = &out.module.items[0].kind else { panic!() };
        let stmts: Vec<&StmtKind> = f.sig.body.stmts.iter().map(|s| &s.kind).collect();
        assert!(matches!(stmts[0], StmtKind::Const(_)) && matches!(stmts.last(), Some(StmtKind::Return(Some(_)))), "{deep:?}: {stmts:?}");
        assert!(shapes::tree_depth(&out.module) <= usize::try_from(LIMIT).unwrap(), "{deep:?}");
        refused(parse_module_with_limit(&src, LIMIT), LIMIT, &src).unwrap();
    }
    // A statement complete but too tall: an empty one stands in for it.
    let src = String::from("FeatureScript 2;\nfunction f() { const x = 1; if (c) if (c) if (c) if (c) 1; return x; }\n");
    let out = parse_module_recovering_with_limit(&src, LIMIT);
    let ItemKind::Function(f) = &out.module.items[0].kind else { panic!() };
    let stmts: Vec<&StmtKind> = f.sig.body.stmts.iter().map(|s| &s.kind).collect();
    assert!(matches!(stmts[..], [StmtKind::Const(_), StmtKind::Empty, StmtKind::Return(Some(_))]), "{stmts:?}");
    let e = &out.diagnostics[0];
    let text = &src[usize::try_from(e.span.start).unwrap()..usize::try_from(e.span.end).unwrap()];
    assert_eq!(text, "if (c) if (c) if (c) if (c) 1;", "the error covers the statement");
}

/// Wraps an expression in one more construct. Each applies to any expression
/// built from them, so they can be composed at random (`x is T` takes no
/// postfix operator, and `y = e` no unary one: both are left out).
const EXPR_WRAPPERS: &[(&str, &str)] = &[
    ("(", ")"),
    ("!", ""),
    ("", " + 1"),
    ("1 + ", ""),
    ("", " ? 1 : 2"),
    ("1 ? 2 : ", ""),
    ("[", "]"),
    ("{\"k\": ", " }"),
    ("x => ", ""),
    ("(x) => ", ""),
    ("try(", ")"),
    ("f(", ")"),
    ("", "[0]"),
    ("", ".a"),
    ("", " -> g()"),
    ("function() { return ", "; }"),
    ("(function() { return ", "; })()"),
    ("new box(", ")"),
    ("", " ++"),
];

/// Wraps a statement in one more construct.
const STMT_WRAPPERS: &[(&str, &str)] = &[
    ("{ ", " }"),
    ("if (c) ", ""),
    ("if (c) ", " else 2;"),
    ("if (c) {} else ", ""),
    ("while (c) ", ""),
    ("for (;;) ", ""),
    ("for (var e in [1]) ", ""),
    ("try { ", " } catch (e) {}"),
    ("try silent { ", " } catch (e) {}"),
    ("const q = function() { ", " };"),
    ("return (function() { ", " })();"),
    ("const q = x => { ", " };"),
];

/// A small deterministic generator.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        let n = u64::try_from(n.max(1)).unwrap_or(1);
        usize::try_from(self.0.checked_rem(n).unwrap_or(0)).unwrap_or(0)
    }
    fn step(&mut self) {
        // xorshift64*
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
    }
}

fn wrapped(rng: &mut Rng, wrappers: &[(&'static str, &'static str)], leaf: &str, count: usize) -> String {
    let mut text = String::from(leaf);
    for _ in 0..count {
        rng.step();
        let Some(&(pre, post)) = wrappers.get(rng.below(wrappers.len())) else { break };
        text = format!("{pre}{text}{post}");
    }
    text
}

#[test]
fn a_tree_is_accepted_exactly_when_it_is_no_deeper_than_the_limit() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for round in 0..800 {
        rng.step();
        let count = rng.below(24);
        let (src, what) = if round % 2 == 0 {
            (format!("FeatureScript 2;\nexport const R = {};\n", wrapped(&mut rng, EXPR_WRAPPERS, "1", count)), "expression")
        } else {
            (format!("FeatureScript 2;\nfunction deep() {{ {} }}\n", wrapped(&mut rng, STMT_WRAPPERS, "1;", count)), "statements")
        };
        // The height, measured through the public visitor.
        let full = parse_module_with_limit(&src, u32::MAX).unwrap_or_else(|e| panic!("{what}: {e}\n{src}"));
        let depth = u32::try_from(shapes::tree_depth(&full)).unwrap();
        // Accepted with a budget equal to its height, refused with one less.
        assert_eq!(parse_module_with_limit(&src, depth).unwrap_or_else(|e| panic!("{what} at {depth}: {e}\n{src}")), full);
        refused(parse_module_with_limit(&src, depth - 1), depth - 1, &src).unwrap();
        // And the default limit says the same thing.
        if depth <= LIMIT {
            assert_eq!(parse_module(&src).unwrap_or_else(|e| panic!("{what} at {depth}: {e}\n{src}")), full);
        } else {
            refused(parse_module(&src), LIMIT, &src).unwrap();
        }
    }
}

#[test]
fn wide_and_long_files_are_not_deep() {
    for src in [shapes::wide_array(20_000), shapes::long_file(5_000)] {
        let m = parse_module(&src).unwrap_or_else(|e| panic!("{e}"));
        assert!(shapes::tree_depth(&m) <= 6, "{}", shapes::tree_depth(&m));
    }
    // An `else if` ladder nests — one statement per branch — so it has a
    // limit too, far beyond any written by hand.
    let ladder = parse_module(&shapes::else_if_ladder(100)).unwrap();
    assert_eq!(shapes::tree_depth(&ladder), 103);
    let long = shapes::else_if_ladder(130);
    refused(parse_module(&long), LIMIT, &long).unwrap();
    parse_module(&shapes::else_if_ladder(120)).unwrap();
}

const TAG: &str = "fs-syntax-limits-deep";
const TEST: &str = "deep_input_is_refused_on_the_documented_stack";

/// The nested statements as the body of a function.
fn statement(deep: &str) -> String {
    format!("FeatureScript 2;\nfunction deep() {{ {deep} }}\nexport const AFTER = 3;\n")
}

/// Every way the parser nests, far past any limit. Some are built by
/// recursion, some by a loop. All are balanced, so that recovery can find the
/// declaration after the refused one; each is refused long before its end.
fn deep_input(spec: &str) -> Option<String> {
    const N: usize = 300_000;
    let deep = match spec {
        "paren" => format!("{}1{}", "(".repeat(N), ")".repeat(N)),
        "unary" => "!".repeat(N),
        "array" => format!("{}1{}", "[".repeat(N), "]".repeat(N)),
        "map" => format!("{}1{}", "{\"k\": ".repeat(N), " }".repeat(N)),
        "new" => format!("{}1{}", "new box(".repeat(N), ")".repeat(N)),
        "pow" => format!("1{}", " ^ 1".repeat(N)),
        "ternary" => "1 ? 1 : ".repeat(N),
        "assign" => "a = ".repeat(N),
        "lambda" => "x => ".repeat(N),
        "try" => format!("{}1{}", "try(".repeat(N), ")".repeat(N)),
        "pipe" => format!("{}1{}", "1 -> f(".repeat(N), ")".repeat(N)),
        "binary" => format!("1{}", " + 1".repeat(N)),
        "member" => format!("1{}", ".a".repeat(N)),
        "call" => format!("1{}", "()".repeat(N)),
        "index" => format!("1{}", "[0]".repeat(N)),
        "is" => format!("1{}", " is T".repeat(N)),
        "pipe-chain" => format!("1{}", " -> f()".repeat(N)),
        "function" => return Some(statement(&format!("{}1{};", "function() { return ".repeat(N), "; }".repeat(N)))),
        "if" => return Some(statement(&format!("{}1;", "if (c) ".repeat(N)))),
        "block" => return Some(statement(&format!("{}1;{}", "{ ".repeat(N), " }".repeat(N)))),
        "try-stmt" => return Some(statement(&format!("{}1;{}", "try { ".repeat(N), " } catch (e) {}".repeat(N)))),
        "lambda-block" => return Some(statement(&format!("{}1{};", "x => { return ".repeat(N), "; }".repeat(N)))),
        // Not a probe this test knows: nothing is reported, which fails it.
        _ => return None,
    };
    Some(format!("FeatureScript 2;\nexport const DEEP = {deep};\nexport const AFTER = 3;\n"))
}

const DEEP: &[&str] = &[
    "paren",
    "unary",
    "array",
    "map",
    "new",
    "pow",
    "ternary",
    "assign",
    "lambda",
    "try",
    "pipe",
    "binary",
    "member",
    "call",
    "index",
    "is",
    "pipe-chain",
    "function",
    "if",
    "block",
    "try-stmt",
    "lambda-block",
];

#[test]
fn deep_input_is_refused_on_the_documented_stack() {
    if let Some(p) = stack::child_probe(TAG) {
        let Some(src) = deep_input(&p.spec) else { return };
        refused(parse_module(&src), LIMIT, &src).unwrap();
        // The recovering entry point reports it like any other hard error
        // (once, or once more where the way back up goes over too: the
        // descent guard allows a few levels more than the height), and keeps
        // the declaration after the refused one.
        let out = parse_module_recovering(&src);
        let hard: Vec<&fs_syntax::SyntaxDiagnostic> = out.diagnostics.iter().filter(|d| d.is_hard_error()).collect();
        assert!((1..=2).contains(&hard.len()), "{}: {:?}", p.spec, out.diagnostics);
        assert!(hard.iter().all(|d| d.message.contains("implementation limit of")), "{}", p.spec);
        assert!(shapes::tree_depth(&out.module) <= usize::try_from(LIMIT).unwrap(), "{}", p.spec);
        assert_eq!(names(&out.module).last().map(String::as_str), Some("AFTER"), "{}", p.spec);
        stack::result("refused");
        return;
    }
    for spec in DEEP {
        let (status, lines) = stack::child(TEST, TAG, spec).unwrap();
        assert!(status.success() && lines == ["refused"], "{spec}: {status:?} {lines:?}");
    }
}
