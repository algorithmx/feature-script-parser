//! Inputs for the nesting-limit tests: expressions and modules whose deepest
//! path has a chosen number of nodes, and that number measured for real
//! through the public visitor. Not a test itself: the limit tests include it,
//! as they include `std_dir.rs`.
//!
//! ```ignore
//! #[path = "../../../tests/support/shapes.rs"]
//! mod shapes;
//! ```
//!
//! A tree's *height* here is what docs/MEMORY_AUDIT.md (R2) measures: how many
//! `Expr`, `Stmt` and `Block` nodes are active on its deepest path. It is the
//! recursion depth of every consumer that walks the tree (the visitor, the
//! printer, JSON, `Debug`, `Drop`, the analyser), and the unit the corpus was
//! measured in (33 at the deepest, `beam-feature.fs`).
//!
// The limit tests of four crates include this file, each using the part it
// needs; what one crate leaves unused is another's input.
#![allow(dead_code)]

use fs_syntax::ast::*;
use fs_syntax::visit::{walk_expr, walk_module, walk_stmt, Visitor};

/// Nesting of `Expr`, `Stmt` and `Block` nodes on the deepest path of a tree.
pub fn tree_depth(m: &Module) -> usize {
    let mut d = Depth { cur: 0, max: 0 };
    walk_module(&mut d, m);
    d.max
}

/// [`tree_depth`] of one expression.
pub fn expr_depth(e: &Expr) -> usize {
    let mut d = Depth { cur: 0, max: 0 };
    Visitor::visit_expr(&mut d, e);
    d.max
}

/// [`tree_depth`] of one statement.
pub fn stmt_depth(s: &Stmt) -> usize {
    let mut d = Depth { cur: 0, max: 0 };
    Visitor::visit_stmt(&mut d, s);
    d.max
}

struct Depth {
    cur: usize,
    max: usize,
}

impl Visitor<'_> for Depth {
    fn visit_expr(&mut self, e: &Expr) {
        self.enter();
        walk_expr(self, e);
        self.leave();
    }
    fn visit_stmt(&mut self, s: &Stmt) {
        self.enter();
        walk_stmt(self, s);
        self.leave();
    }
    fn visit_block(&mut self, b: &Block) {
        self.enter();
        fs_syntax::visit::walk_block(self, b);
        self.leave();
    }
}

impl Depth {
    fn enter(&mut self) {
        self.cur = self.cur.saturating_add(1);
        self.max = self.max.max(self.cur);
    }

    fn leave(&mut self) {
        self.cur = self.cur.saturating_sub(1);
    }
}

/// Expression shapes. Each nests one expression node per *level* on the
/// deepest path, in a different construct: the parser reaches some by
/// recursing (`Paren`), builds others in a loop (`Binary`, `Member`) and
/// alternates between the two (`Mixed`), and the consumers recurse over all
/// of them. The leaf is `1`, so the analyser and the interpreter can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// `((((1))))`
    Paren,
    /// `!!!!1` (`-` would lex in pairs as the `--` token)
    Unary,
    /// `1 + 1 + 1 + ...`: a left-deep chain, assembled in a loop.
    Binary,
    /// `1.a.a.a...`: a left-deep chain of member accesses.
    Member,
    /// `1()()()...`: a left-deep chain of calls.
    Call,
    /// `1[0][0][0]...`
    Index,
    /// `1 -> f() -> f()...`: `Pipe` over `Pipe`; each call is a side branch.
    Pipe,
    /// `a = a = a = ... = 1`: right-deep, through the recursion of `assignment`.
    Assign,
    /// `1 ? 1 : 1 ? 1 : ...`: right-deep.
    Ternary,
    /// `1 ^ 1 ^ 1 ...`: right-deep (`^` is right-associative).
    Pow,
    /// `[[[[1]]]]`
    Array,
    /// `{"k": {"k": ... }}`
    Map,
    /// `1 => 1 => ... => 1`
    Lambda,
    /// `try(try(...))`
    Try,
    /// `1 is T is T is ...`
    Is,
    /// A different construct per level.
    Mixed,
}

pub const SHAPES: &[Shape] = &[
    Shape::Paren,
    Shape::Unary,
    Shape::Binary,
    Shape::Member,
    Shape::Call,
    Shape::Index,
    Shape::Pipe,
    Shape::Assign,
    Shape::Ternary,
    Shape::Pow,
    Shape::Array,
    Shape::Map,
    Shape::Lambda,
    Shape::Try,
    Shape::Is,
    Shape::Mixed,
];

impl Shape {
    pub fn name(self) -> &'static str {
        match self {
            Shape::Paren => "paren",
            Shape::Unary => "unary",
            Shape::Binary => "binary",
            Shape::Member => "member",
            Shape::Call => "call",
            Shape::Index => "index",
            Shape::Pipe => "pipe",
            Shape::Assign => "assign",
            Shape::Ternary => "ternary",
            Shape::Pow => "pow",
            Shape::Array => "array",
            Shape::Map => "map",
            Shape::Lambda => "lambda",
            Shape::Try => "try",
            Shape::Is => "is",
            Shape::Mixed => "mixed",
        }
    }

    pub fn from_name(name: &str) -> Option<Shape> {
        SHAPES.iter().copied().find(|s| s.name() == name)
    }

    /// Nodes on the deepest path of `levels` of the shape: the leaf plus one
    /// node per level, and for `Pipe` (from one level on) the callee of its
    /// call, which is a leaf of its own.
    fn depth_at(self, levels: usize) -> usize {
        match self {
            Shape::Pipe if levels > 0 => levels.saturating_add(2),
            _ => levels.saturating_add(1),
        }
    }

    /// An expression of `levels` nesting levels; its depth is
    /// [`Shape::depth_at`] ([`tree_depth`]).
    pub fn expr(self, levels: usize) -> String {
        let n = levels;
        match self {
            Shape::Paren => format!("{}1{}", "(".repeat(n), ")".repeat(n)),
            Shape::Unary => format!("{}1", "!".repeat(n)),
            Shape::Binary => format!("1{}", " + 1".repeat(n)),
            Shape::Member => format!("1{}", ".a".repeat(n)),
            Shape::Call => format!("1{}", "()".repeat(n)),
            Shape::Index => format!("1{}", "[0]".repeat(n)),
            Shape::Pipe => format!("1{}", " -> f()".repeat(n)),
            Shape::Assign => format!("{}1", "a = ".repeat(n)),
            Shape::Ternary => format!("{}1", "1 ? 1 : ".repeat(n)),
            Shape::Pow => format!("{}1", "1 ^ ".repeat(n)),
            Shape::Array => format!("{}1{}", "[".repeat(n), "]".repeat(n)),
            Shape::Map => format!("{}1{}", "{\"k\": ".repeat(n), " }".repeat(n)),
            Shape::Lambda => format!("{}1", "x => ".repeat(n)),
            Shape::Try => format!("{}1{}", "try(".repeat(n), ")".repeat(n)),
            Shape::Is => format!("1{}", " is T".repeat(n)),
            Shape::Mixed => {
                // Each wrapper puts the inner expression between its two halves,
                // outermost last. A wrapper that binds tightly (`.a`, `()`,
                // `[0]`) follows the parenthesis wrapper, so it applies to the
                // whole inner expression and not to its last operand. No `1 ^ `
                // wrapper: `^` binds tighter than `?:` and would join the
                // condition of the ternary three levels in. A single `!`: two
                // unary minus in a row would lex as `--`.
                const WRAPS: [(&str, &str); 13] = [
                    ("!", ""),
                    ("", " + 1"),
                    ("(", ")"),
                    ("", ".a"),
                    ("", "()"),
                    ("", "[0]"),
                    ("a = ", ""),
                    ("1 ? 1 : ", ""),
                    ("[", "]"),
                    ("{\"k\": ", " }"),
                    ("x => ", ""),
                    ("try(", ")"),
                    ("", " is T"),
                ];
                let mut text = String::from("1");
                for &(pre, post) in WRAPS.iter().cycle().take(n) {
                    text = format!("{pre}{text}{post}");
                }
                text
            }
        }
    }

    /// A module whose one top-level constant is initialised with
    /// [`Shape::expr`], so the constant's expression is the deepest path
    /// ([`tree_depth`] of the module: [`Shape::depth_at`]).
    pub fn module(self, levels: usize) -> String {
        format!("FeatureScript 2;\nexport const DEEP = {};\nexport const AFTER = 3;\n", self.expr(levels))
    }
}

/// Statement shapes: nesting that goes through blocks and statements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StmtShape {
    /// `function() { return function() { ... } }`: 3 nodes per level.
    Function,
    /// `{ { { 1; } } }` in a function body: 2 per level.
    Block,
    /// `if (c) if (c) ... 1;`: 1 per level, all of it through the recursion
    /// of `stmt` (an unbraced body).
    If,
    /// `x => { return x => { ... } }`: 3 per level.
    LambdaBlock,
    /// `try { try { ... } catch (e) {} } catch (e) {}`: 2 per level.
    Try,
}

pub const STMT_SHAPES: &[StmtShape] = &[StmtShape::Function, StmtShape::Block, StmtShape::If, StmtShape::LambdaBlock, StmtShape::Try];

impl StmtShape {
    pub fn name(self) -> &'static str {
        match self {
            StmtShape::Function => "stmt-function",
            StmtShape::Block => "stmt-block",
            StmtShape::If => "stmt-if",
            StmtShape::LambdaBlock => "stmt-lambda-block",
            StmtShape::Try => "stmt-try",
        }
    }

    pub fn from_name(name: &str) -> Option<StmtShape> {
        STMT_SHAPES.iter().copied().find(|s| s.name() == name)
    }

    /// Nodes each level adds on the deepest path.
    fn per_level(self) -> usize {
        match self {
            StmtShape::Function | StmtShape::LambdaBlock => 3,
            StmtShape::Block | StmtShape::Try => 2,
            StmtShape::If => 1,
        }
    }

    /// The nested statements, `levels` deep, as the body of a function.
    pub fn body(self, levels: usize) -> String {
        let n = levels;
        match self {
            StmtShape::Function => format!("{}1{};", "function() { return ".repeat(n), "; }".repeat(n)),
            StmtShape::Block => format!("{}1;{}", "{ ".repeat(n), " }".repeat(n)),
            StmtShape::If => format!("{}1;", "if (c) ".repeat(n)),
            StmtShape::LambdaBlock => format!("{}1{};", "x => { return ".repeat(n), "; }".repeat(n)),
            StmtShape::Try => format!("{}1;{}", "try { ".repeat(n), " } catch (e) {}".repeat(n)),
        }
    }

    /// A module with one function whose body is the nested statements, and a
    /// declaration after it. Its depth is `levels * per_level + 3` (the
    /// function's block, its statement, the expression): [`tree_depth`].
    pub fn module(self, levels: usize) -> String {
        format!("FeatureScript 2;\nfunction deep() {{ {} }}\nexport const AFTER = 3;\n", self.body(levels))
    }
}

/// Any shape, by the name used in the tests' probe specifications.
pub fn module_of(name: &str, levels: usize) -> Option<String> {
    Shape::from_name(name).map(|s| s.module(levels)).or_else(|| StmtShape::from_name(name).map(|s| s.module(levels)))
}

/// The depth a shape of `levels` levels is built to have: what the parser's
/// limit is compared with.
pub fn built_depth(name: &str, levels: usize) -> Option<usize> {
    if let Some(s) = Shape::from_name(name) {
        return Some(s.depth_at(levels));
    }
    StmtShape::from_name(name).map(|s| levels.saturating_mul(s.per_level()).saturating_add(3))
}

/// `levels` for a shape to reach exactly `depth` nodes, when it can (the
/// statement shapes step by 2 or 3).
pub fn levels_for(name: &str, depth: usize) -> Option<usize> {
    if let Some(s) = Shape::from_name(name) {
        // The inverse of `depth_at`: `Pipe` has no shape of depth 2.
        return match (s, depth) {
            (_, 0) => None,
            (_, 1) => Some(0),
            (Shape::Pipe, 2) => None,
            (Shape::Pipe, d) => Some(d.saturating_sub(2)),
            (_, d) => Some(d.saturating_sub(1)),
        };
    }
    let s = StmtShape::from_name(name)?;
    let per_level = s.per_level();
    let rest = depth.saturating_sub(3);
    if depth < 3 {
        return None;
    }
    // `rest` has to be a whole number of levels: the division alone does not say that
    // (it rounds down), so the product is compared back. (`is_multiple_of` would say
    // it in one step, but it needs Rust 1.87; the workspace's MSRV is 1.85.)
    let levels = rest.checked_div(per_level)?;
    if levels.saturating_mul(per_level) != rest {
        return None;
    }
    Some(levels)
}

/// For a shape around a limit: the deepest it can be at or under `limit`,
/// and the least it can be over it.
pub fn depths_around(name: &str, limit: usize) -> Option<(usize, usize)> {
    let Some(s) = StmtShape::from_name(name) else {
        return Some((limit, limit.saturating_add(1)));
    };
    // The largest multiple of the step, plus the three nodes around the levels.
    let per_level = s.per_level();
    let rest = limit.saturating_sub(3);
    let levels = rest.checked_div(per_level).unwrap_or(0);
    let below = limit.saturating_sub(rest.saturating_sub(levels.saturating_mul(per_level)));
    Some((below, below.checked_add(per_level)?))
}

/// Every shape name the tests use.
pub fn all_names() -> Vec<&'static str> {
    SHAPES.iter().map(|s| s.name()).chain(STMT_SHAPES.iter().map(|s| s.name())).collect()
}

/// A wide but shallow array: `count` elements of depth 3.
pub fn wide_array(count: usize) -> String {
    let items: Vec<String> = (0..count).map(|i| format!("[{i}, {i}]")).collect();
    format!("FeatureScript 2;\nexport const WIDE = [{}];\n", items.join(", "))
}

/// An `else if` ladder with `branches` branches. It nests in the tree, one
/// statement per branch (an `else if` is an `if` in the `else` of the one
/// before), so its depth is `branches + 3`.
pub fn else_if_ladder(branches: usize) -> String {
    let mut s = String::from("FeatureScript 2;\nfunction ladder() { if (c) 0;");
    for i in 1..branches {
        s.push_str(&format!(" else if (c) {i};"));
    }
    if branches > 0 {
        s.push_str(&format!(" else {branches};"));
    }
    s.push_str(" }\n");
    s
}

/// An ordinary long file: `count` small top-level declarations.
pub fn long_file(count: usize) -> String {
    let mut s = String::from("FeatureScript 2;\n");
    for i in 0..count {
        s.push_str(&format!("export function f{i}(a is number) {{ return a + {i}; }}\nconst c{i} = {i};\n"));
    }
    s
}
