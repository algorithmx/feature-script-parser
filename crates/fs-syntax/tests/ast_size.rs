// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardian tests for the M12 memory-audit fix (docs/MEMORY_AUDIT.md, item
//! M12): the oversized `ExprKind`/`StmtKind` variants are boxed so that common
//! AST nodes stop paying the size of the largest variant.
//!
//! - `expr_and_stmt_nodes_shrank` is the primary fail-pre-fix guardian. Measured
//!   on this target: before the boxing `Expr` was 136 bytes and `Stmt` 528
//!   bytes; after it they are 80 and 128. The bounds below sit one alignment
//!   slot above the post-fix sizes so any layout regression that re-inflates
//!   the nodes trips this test.
//! - `boxed_variants_round_trip` is a regression guard that passes both with
//!   and without the fix: an anonymous `function(...)` expression and a
//!   C-style `for (init; cond; step) body` statement must survive a
//!   parse -> print -> parse -> print round trip unchanged.

use fs_syntax::ast::*;
use fs_syntax::{parse_module, print_module};

#[test]
fn expr_and_stmt_nodes_shrank() {
    let expr_size = std::mem::size_of::<Expr>();
    let stmt_size = std::mem::size_of::<Stmt>();
    eprintln!("size_of::<Expr>() = {expr_size}, size_of::<Stmt>() = {stmt_size}");
    assert!(
        expr_size <= 88,
        "size_of::<Expr>() = {expr_size} bytes, expected <= 88 after boxing the large ExprKind variants (136 before the fix)"
    );
    assert!(
        stmt_size <= 136,
        "size_of::<Stmt>() = {stmt_size} bytes, expected <= 136 after boxing the in-place StmtKind payloads (528 before the fix)"
    );
}

#[test]
fn boxed_variants_round_trip() {
    // Regression guard; passes with and without the M12 boxing.
    let src = "FeatureScript 2960;\n\
               function f() {\n\
               \x20   var g = function(x) { return x + 1; };\n\
               \x20   for (var i = 0; i < 10; i += 1) { g(i); }\n\
               \x20   return g;\n\
               }";
    let m = parse_module(src).unwrap();
    let printed = print_module(&m);
    let m2 = parse_module(&printed).unwrap();
    assert_eq!(printed, print_module(&m2), "print is not stable across a round trip:\n{printed}");

    // Structural spot checks on the boxed shapes.
    let ItemKind::Function(f) = &m.items[0].kind else { panic!("expected a function item") };
    let StmtKind::Var(v) = &f.sig.body.stmts[0].kind else { panic!("expected a var statement") };
    assert!(
        matches!(v.init.as_ref().unwrap().kind, ExprKind::Function(_)),
        "expected an anonymous function expression, got {:?}",
        v.init.as_ref().map(|e| &e.kind)
    );
    let StmtKind::For { init: Some(_), cond: Some(_), step: Some(_), .. } = &f.sig.body.stmts[1].kind else {
        panic!("expected a C-style for statement, got {:?}", f.sig.body.stmts[1].kind)
    };
}
