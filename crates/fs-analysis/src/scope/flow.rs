//! Control-flow helpers: termination, fall-off and effect analysis.

use fs_syntax::ast::*;
use std::collections::HashSet;

/// May control leave a statement before its end: a `return`, a `throw`, a
/// `break` or a `continue` anywhere in it, outside a nested function.
pub(super) fn may_exit(s: &Stmt) -> bool {
    struct V(bool);
    impl fs_syntax::visit::Visitor<'_> for V {
        fn visit_stmt(&mut self, s: &Stmt) {
            if matches!(s.kind, StmtKind::Return(_) | StmtKind::Throw(_) | StmtKind::Break | StmtKind::Continue) {
                self.0 = true;
            }
            fs_syntax::visit::walk_stmt(self, s);
        }
        fn visit_expr(&mut self, e: &Expr) {
            // Another function: its exits are not this one's.
            if let ExprKind::Function(_) | ExprKind::Lambda { .. } = &e.kind {
                return;
            }
            fs_syntax::visit::walk_expr(self, e);
        }
    }
    let mut v = V(false);
    fs_syntax::visit::Visitor::visit_stmt(&mut v, s);
    v.0
}

/// The names assigned anywhere in a module: the root of every assignment
/// target, and the variables a `for` loop without `var` writes.
pub(super) fn assigned_names(module: &Module) -> HashSet<String> {
    struct V(HashSet<String>);
    impl fs_syntax::visit::Visitor<'_> for V {
        fn visit_stmt(&mut self, s: &Stmt) {
            if let StmtKind::ForIn { declared: false, key, value, .. } = &s.kind {
                for id in key.iter().chain(std::iter::once(value)) {
                    self.0.insert(id.name.clone());
                }
            }
            fs_syntax::visit::walk_stmt(self, s);
        }
        fn visit_expr(&mut self, e: &Expr) {
            if let ExprKind::Assign { target, .. } = &e.kind {
                if let Some((name, _)) = super::Resolver::root_ident(target) {
                    self.0.insert(name.to_string());
                }
            }
            fs_syntax::visit::walk_expr(self, e);
        }
    }
    let mut v = V(HashSet::new());
    fs_syntax::visit::Visitor::visit_module(&mut v, module);
    v.0
}

pub(super) fn is_terminator(s: &Stmt) -> bool {
    match &s.kind {
        StmtKind::Return(_) | StmtKind::Throw(_) | StmtKind::Break | StmtKind::Continue => true,
        StmtKind::Block(b) => b.stmts.iter().any(is_terminator),
        StmtKind::If { then, else_: Some(e), .. } => is_terminator(then) && is_terminator(e),
        _ => false,
    }
}
pub(super) fn has_effect(e: &Expr) -> bool {
    struct V(bool);
    impl fs_syntax::visit::Visitor<'_> for V {
        fn visit_expr(&mut self, e: &Expr) {
            if self.0 {
                return;
            }
            match &e.kind {
                ExprKind::Call { .. } | ExprKind::Assign { .. } | ExprKind::Pipe { .. } | ExprKind::Try { .. } => self.0 = true,
                ExprKind::Function(_) | ExprKind::Lambda { .. } => {}
                _ => fs_syntax::visit::walk_expr(self, e),
            }
        }
    }
    let mut v = V(false);
    fs_syntax::visit::Visitor::visit_expr(&mut v, e);
    v.0
}

/// Conservatively: does control certainly not fall off the end of `b`?
/// Loops and `try` are assumed to terminate (no report).
pub(super) fn block_terminates(b: &Block) -> bool {
    b.stmts.last().is_some_and(stmt_terminates)
}

fn stmt_terminates(s: &Stmt) -> bool {
    match &s.kind {
        StmtKind::Return(_) | StmtKind::Throw(_) => true,
        StmtKind::Block(b) => block_terminates(b),
        StmtKind::If { then, else_, .. } => else_.as_ref().is_some_and(|e| stmt_terminates(then) && stmt_terminates(e)),
        StmtKind::While { .. } | StmtKind::For { .. } | StmtKind::ForIn { .. } | StmtKind::Try { .. } => true,
        _ => false,
    }
}

/// Does `b` contain `return <expr>;` (outside nested functions)?
pub(super) fn returns_value(b: &Block) -> bool {
    struct V(bool);
    impl fs_syntax::visit::Visitor<'_> for V {
        fn visit_stmt(&mut self, s: &Stmt) {
            if let StmtKind::Return(Some(_)) = &s.kind {
                self.0 = true;
            }
            fs_syntax::visit::walk_stmt(self, s);
        }
        fn visit_expr(&mut self, _e: &Expr) {}
    }
    let mut v = V(false);
    for s in &b.stmts {
        fs_syntax::visit::Visitor::visit_stmt(&mut v, s);
    }
    v.0
}
