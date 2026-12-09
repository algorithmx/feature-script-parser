//! Recursive-descent parser for FeatureScript, with a Pratt-style expression
//! parser.
//!
//! Operator precedence, loosest to tightest:
//!
//! | level | operators                              | assoc | evidence |
//! |-------|----------------------------------------|-------|----------|
//! | 1     | `=` `+=` `-=` `*=` `/=` `%=` `~=` `^=` `\|\|=` `&&=` `??=` | right | |
//! | 2     | `?:`                                   | right | Onshape 3132 (P14.13-15) |
//! | 3     | `??`                                   | left  | Onshape 3132: looser than `\|\|` (P14.11) |
//! | 4     | `\|\|`                                   | left  | Onshape 3132 (P14.01-02) |
//! | 5     | `&&`                                   | left  | Onshape 3132 (P14.01-03) |
//! | 6     | `~`                                    | left  | Onshape 3132: looser than `==` (P13.12), tighter than `&&` unverified |
//! | 7     | `==` `!=`                              | left  | Onshape 3132 (P13.12, P13.14) |
//! | 8     | `<` `<=` `>` `>=`                      | left  | Onshape 3132 (P13.13-15) |
//! | 9     | `is` `as`                              | left  | Onshape 3132: `is` looser than `*`/`+` (P14.05-06), tighter than `==` (P14.04); `as` placed with `is` (unverified); `is` vs `<` unverified |
//! | 10    | `+` `-`                                | left  | Onshape 3132 (P13) |
//! | 11    | `*` `/` `%`                            | left  | Onshape 3132 (P13) |
//! | 12    | `^`                                    | right  | Onshape 3132 (P13.04) |
//! | 13    | unary `-` `!`                          |       | Onshape 3132: tighter than `^` (P15.01), `-x is T` = `(-x) is T` (P14.07-08) |
//! | 14    | `.` `?.` `[]` `?[]` `()` `->`          | left  | Onshape 3132 (P15.08) |
//!
//! The official documentation publishes no precedence table; the levels above
//! were measured in Onshape Feature Studio (FeatureScript 3132), cases 13-15
//! in `onshape-cases/`. Internally the binary levels are numbered 1 (`??`)
//! to 10 (`^`).
//!
//! # Nesting limit
//!
//! One number, [`MAX_TREE_DEPTH`] (or the value given to
//! [`Parser::max_tree_depth`]), bounds two things:
//!
//! * the height of every tree the parser returns: the number of `Expr`,
//!   `Stmt` and `Block` nodes on its longest path, checked as each node is
//!   formed over its children. No taller tree is ever built, so everything
//!   that walks the tree afterwards (the visitor, the printer, JSON, `Debug`,
//!   `Drop`, the analyser) recurses at most that far;
//! * the parser's own recursion, counted as it descends. A level of descent
//!   ends in at least one node, so a tree within the limit never reaches the
//!   guard, and a deeper one is stopped on the way down: before the nodes
//!   that would have to be dropped exist.
//!
//! Chains that a loop assembles without recursing (`a + b + c`, `a.b.c`) grow
//! by one node per iteration and are checked at each step like the rest.

use crate::ast::*;
use crate::error::{codes, ParseError, ParseResult, Severity, SyntaxDiagnostic};
use crate::lexer::Lexer;
use crate::span::Span;
use crate::token::{Keyword, Token, TokenKind};

/// The end-of-file token, for an index past the end of the stream.
static EOF_TOKEN: Token = Token { kind: TokenKind::Eof, span: Span { start: 0, end: 0 } };

/// Result of [`parse_module_recovering`]: a (possibly partial) tree plus every
/// diagnostic found, sorted by position.
#[derive(Debug, Clone)]
pub struct ParseOutput {
    pub module: Module,
    pub diagnostics: Vec<SyntaxDiagnostic>,
    /// Whether the file has more problems than the diagnostic cap allows: a
    /// diagnostic was dropped, and the rest of the file was not parsed. The
    /// findings of such a file are incomplete, and a consumer has to say so
    /// rather than read a short list as the whole truth.
    pub truncated: bool,
}

impl ParseOutput {
    pub fn has_hard_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.is_hard_error())
    }
}

/// Parse a complete FeatureScript module, recovering from syntax errors so
/// that all of them are reported (statement-level and item-level
/// resynchronisation). Doc-conformance diagnostics are included as well.
pub fn parse_module_recovering(src: &str) -> ParseOutput {
    parse_module_recovering_with_limit(src, MAX_TREE_DEPTH)
}

/// [`parse_module_recovering`] with a tree limit of `max_tree_depth` instead
/// of [`MAX_TREE_DEPTH`].
pub fn parse_module_recovering_with_limit(src: &str, max_tree_depth: u32) -> ParseOutput {
    let (tokens, mut diagnostics, lex_truncated) = Lexer::new(src).keep_doc_comments(true).tokenize_full();
    let mut p = Parser::new(tokens).max_tree_depth(max_tree_depth);
    let module = p.module_recovering();
    let truncated = lex_truncated || p.truncated;
    diagnostics.extend(p.diags);
    diagnostics.sort_by_key(|d| (d.span.start, d.span.end));
    ParseOutput { module, diagnostics, truncated }
}

/// Parse a complete FeatureScript module. Fails with the first hard syntax
/// error; conformance diagnostics are ignored (use
/// [`parse_module_recovering`] to get them).
pub fn parse_module(src: &str) -> ParseResult<Module> {
    parse_module_with_limit(src, MAX_TREE_DEPTH)
}

/// [`parse_module`] with a tree limit of `max_tree_depth` instead of
/// [`MAX_TREE_DEPTH`].
pub fn parse_module_with_limit(src: &str, max_tree_depth: u32) -> ParseResult<Module> {
    let out = parse_module_recovering_with_limit(src, max_tree_depth);
    match out.diagnostics.iter().find(|d| d.is_hard_error()) {
        Some(d) => Err(d.to_parse_error()),
        None => Ok(out.module),
    }
}

/// Words listed as "Reserved for future use" on
/// <https://cad.onshape.com/FsDoc/tokens.html> (`switch` is handled separately
/// because it also has a parser rule).
const RESERVED_WORDS: &[&str] = &["assert", "case", "default", "do", "switch"];

/// Operators that may be overloaded, <https://cad.onshape.com/FsDoc/top-level.html>
/// ("FeatureScript supports overloading the following operators: + - * / % ^ <").
const OVERLOADABLE_OPERATORS: &[&str] = &["+", "-", "*", "/", "%", "^", "<"];

/// The cap on the diagnostics one parse keeps: the lexer's cap, so that the
/// two together bound a file's findings. A file that has more problems than
/// this is *truncated*: the parse says so (`ParseOutput::truncated`).
pub use crate::lexer::MAX_DIAGNOSTICS;

/// Deepest tree the parser returns by default: `Expr`, `Stmt` and `Block`
/// nodes on its longest path (a lone expression is 1). The deepest file
/// measured is 33 (`beam-feature.fs`; the standard library 32), so ordinary
/// programs are far inside it, and everything that walks a tree at the limit
/// fits in half of a 1 MiB stack in a debug build (docs/MEMORY_AUDIT.md, R2).
pub const MAX_TREE_DEPTH: u32 = 128;

/// Levels of descent allowed beyond the tree limit. A nesting level of the
/// parser that forms no node of its own is rare and never nests, so a small
/// slack keeps the guard from firing for a tree the limit accepts.
const DESCENT_SLACK: u32 = 8;

/// Parse a single expression (useful for tests and REPL-style tools).
pub fn parse_expr(src: &str) -> ParseResult<Expr> {
    parse_expr_with_limit(src, MAX_TREE_DEPTH)
}

/// [`parse_expr`] with a tree limit of `max_tree_depth` instead of
/// [`MAX_TREE_DEPTH`].
pub fn parse_expr_with_limit(src: &str, max_tree_depth: u32) -> ParseResult<Expr> {
    let tokens = Lexer::new(src).keep_doc_comments(false).tokenize()?;
    let mut p = Parser::new(tokens).max_tree_depth(max_tree_depth);
    let e = p.expr()?;
    p.expect(&TokenKind::Eof)?;
    Ok(e)
}

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    /// Doc comment seen since the last real token was consumed.
    pending_doc: Option<String>,
    /// Diagnostics collected while parsing (syntax errors after recovery and
    /// doc-conformance findings).
    pub diags: Vec<SyntaxDiagnostic>,
    /// Deepest tree accepted ([`Parser::max_tree_depth`]).
    limit: u32,
    /// Levels of recursive descent in progress (see the module docs).
    depth: u32,
    /// Whether a diagnostic was dropped because the file has more problems
    /// than [`MAX_DIAGNOSTICS`]: the caller has to say so.
    truncated: bool,
}

/// A parsed node and its height: how many `Expr`, `Stmt` and `Block` nodes
/// are on its longest downward path. A leaf expression is 1; a statement is
/// one over its children; something that is not a node (a declaration, a
/// signature, a list of arguments) has the height of its deepest child, or 0.
/// It lives in the parser only: the tree is what it always was.
struct H<T> {
    node: T,
    h: u32,
}

impl<T> H<T> {
    fn new(node: T, h: u32) -> Self {
        H { node, h }
    }
}

/// The height of a statement over children of height `h` (0 for none).
fn over(h: u32) -> u32 {
    h.saturating_add(1)
}

/// The height of a node over children of these heights.
fn above(heights: &[u32]) -> u32 {
    heights.iter().copied().fold(0, u32::max).saturating_add(1)
}

/// What `primary` parses at the current token.
#[derive(Clone, Copy)]
enum Prim {
    Number,
    Str,
    True,
    False,
    Undefined,
    Inf,
    Paren,
    Array,
    Map,
    Function,
    Try,
    Switch,
    New,
    Name,
}

/// The postfix operator at the current token (`++` / `--` are handled apart).
#[derive(Clone, Copy)]
enum Postfix {
    /// `.name` / `?.name`
    Member(bool),
    /// `[index]` / `?[index]`
    Index(bool),
    Call,
    /// `-> f(args)`
    Pipe,
}

enum BinOrType {
    Bin(BinaryOp),
    Is,
    As,
}

/// Enter one level of `p`'s recursive descent and leave it again, however the
/// call in `body` ends. A body is always a single call.
macro_rules! descend {
    ($p:ident, $body:expr) => {{
        if $p.depth >= $p.limit.saturating_add(DESCENT_SLACK) {
            return Err($p.limit_error($p.span()));
        }
        $p.depth = $p.depth.saturating_add(1);
        let result = $body;
        $p.depth = $p.depth.saturating_sub(1);
        result
    }};
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        let mut p = Parser { tokens, pos: 0, pending_doc: None, diags: Vec::new(), limit: MAX_TREE_DEPTH, depth: 0, truncated: false };
        p.skip_docs();
        p
    }

    /// Accept trees up to `depth` nodes deep instead of [`MAX_TREE_DEPTH`].
    /// A lower limit is always safe. A higher one is only as safe as the
    /// thread's stack: everything that walks the tree recurses over its
    /// depth, at about the cost recorded in docs/MEMORY_AUDIT.md (R2) per
    /// level.
    pub fn max_tree_depth(mut self, depth: u32) -> Self {
        self.limit = depth;
        self
    }

    // ------------------------------------------------------------------
    // Nodes and their height
    // ------------------------------------------------------------------

    /// The expression node `kind`, which starts at `start` and is `h` nodes
    /// high. A height over the limit is refused here, before the node is
    /// formed: the children about to be attached are each within the limit,
    /// so the tree dropped on refusal is too.
    fn expr_node(&self, start: Span, kind: ExprKind, h: u32) -> ParseResult<H<Expr>> {
        self.checked(h, start.to(self.prev_span()))?;
        Ok(H::new(Expr { kind, span: start.to(self.prev_span()) }, h))
    }

    /// An expression that has no children (`1`, `x`, `NS::x`): one node.
    fn leaf(&self, start: Span, kind: ExprKind) -> H<Expr> {
        H::new(Expr { kind, span: start.to(self.prev_span()) }, 1)
    }

    /// `h` if it is within the limit; otherwise the limit's error, over `span`.
    fn checked(&self, h: u32, span: Span) -> ParseResult<u32> {
        if h > self.limit {
            Err(self.limit_error(span))
        } else {
            Ok(h)
        }
    }

    /// The error for a tree the parser will not build. It names the limit and
    /// covers what was refused: the construct, or the token at which the
    /// descent stopped.
    fn limit_error(&self, span: Span) -> ParseError {
        ParseError::new(
            span,
            format!(
                "nesting exceeds the implementation limit of {} levels: split the expression or statement into named parts",
                self.limit
            ),
        )
    }

    /// An empty statement, which stands in for one that is complete but too
    /// tall for its place.
    fn empty_stmt(&self, span: Span) -> H<Stmt> {
        H::new(Stmt { annotation: None, kind: StmtKind::Empty, span }, 1)
    }

    // ------------------------------------------------------------------
    // Token stream helpers
    // ------------------------------------------------------------------

    /// The token at `i`. The stream always ends with an end-of-file token,
    /// so the last one stands in for any index past it.
    fn token_at(&self, i: usize) -> &Token {
        match self.tokens.get(i) {
            Some(t) => t,
            None => self.tokens.last().unwrap_or(&EOF_TOKEN),
        }
    }

    fn skip_docs(&mut self) {
        while let TokenKind::DocComment(text) = &self.token_at(self.pos).kind {
            self.pending_doc = Some(text.clone());
            self.pos = self.pos.saturating_add(1);
        }
    }

    fn take_doc(&mut self) -> Option<String> {
        self.pending_doc.take()
    }

    fn peek(&self) -> &TokenKind {
        &self.token_at(self.pos).kind
    }

    /// Peek `n` tokens ahead, skipping doc comments.
    fn peek_nth(&self, n: usize) -> &TokenKind {
        let mut i = self.pos;
        let mut remaining = n;
        loop {
            if let TokenKind::DocComment(_) = self.token_at(i).kind {
                i = i.saturating_add(1);
                continue;
            }
            if remaining == 0 {
                return &self.token_at(i).kind;
            }
            remaining = remaining.saturating_sub(1);
            if self.token_at(i).kind == TokenKind::Eof {
                return &self.token_at(i).kind;
            }
            i = i.saturating_add(1);
        }
    }

    fn span(&self) -> Span {
        self.token_at(self.pos).span
    }

    fn prev_span(&self) -> Span {
        let mut i = self.pos;
        while i > 0 {
            i = i.saturating_sub(1);
            if !matches!(self.token_at(i).kind, TokenKind::DocComment(_)) {
                return self.token_at(i).span;
            }
        }
        self.token_at(0).span
    }

    fn advance(&mut self) -> Token {
        let t = self.token_at(self.pos).clone();
        if t.kind != TokenKind::Eof {
            self.pos = self.pos.saturating_add(1);
        }
        self.pending_doc = None;
        self.skip_docs();
        t
    }

    fn at(&self, kind: &TokenKind) -> bool {
        self.peek() == kind
    }

    fn at_kw(&self, kw: Keyword) -> bool {
        matches!(self.peek(), TokenKind::Kw(k) if *k == kw)
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if self.at(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn eat_kw(&mut self, kw: Keyword) -> bool {
        if self.at_kw(kw) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn error<T>(&self, msg: impl Into<String>) -> ParseResult<T> {
        Err(ParseError::new(self.span(), msg))
    }

    fn expect(&mut self, kind: &TokenKind) -> ParseResult<Token> {
        if self.at(kind) {
            Ok(self.advance())
        } else {
            self.error(format!("expected {kind}, found {}", self.peek()))
        }
    }

    fn expect_kw(&mut self, kw: Keyword) -> ParseResult<Token> {
        self.expect(&TokenKind::Kw(kw))
    }

    /// Text of the current token (for Onshape-style messages).
    fn token_text(&self) -> String {
        match self.peek() {
            TokenKind::Ident(s) | TokenKind::Number(s) => s.clone(),
            TokenKind::Eof => "<EOF>".into(),
            other => other.to_string().trim_matches('`').to_string(),
        }
    }

    fn ident_text(kind: &TokenKind) -> Option<&str> {
        match kind {
            TokenKind::Ident(s) => Some(s.as_str()),
            TokenKind::Kw(k) if k.is_soft() => Some(k.as_str()),
            _ => None,
        }
    }

    fn diag(&mut self, code: &'static str, severity: Severity, span: Span, msg: impl Into<String>) {
        if self.diags.len() < MAX_DIAGNOSTICS {
            self.diags.push(SyntaxDiagnostic::new(code, severity, span, msg));
        } else {
            self.truncated = true;
        }
    }

    fn record_error(&mut self, e: ParseError) {
        // One hard error per position: avoids cascades after recovery.
        if self.diags.iter().any(|d| d.is_hard_error() && d.span.start == e.span.start) {
            return;
        }
        self.diag(codes::SYNTAX_ERROR, Severity::Error, e.span, e.message);
    }

    fn check_reserved(&mut self, name: &str, span: Span, member: bool) {
        // tokens.html (Reserved for future use) lists assert/case/default/do/
        // switch. Onshape 3132 rejects all of them as identifiers and as a
        // `.member` name, plus the soft keyword `silent` as an identifier, with
        // "mismatched input 'X' expecting ID" (onshape-cases 21 [A]-[F], [I]).
        if RESERVED_WORDS.contains(&name) || (!member && name == "silent") {
            self.diag(codes::RESERVED_WORD, Severity::Error, span, format!("mismatched input '{name}' expecting ID"));
        }
    }

    fn expect_ident(&mut self) -> ParseResult<Ident> {
        let id = self.expect_ident_raw()?;
        self.check_reserved(&id.name, id.span, false);
        Ok(id)
    }

    fn expect_member_name(&mut self) -> ParseResult<Ident> {
        let id = self.expect_ident_raw()?;
        self.check_reserved(&id.name, id.span, true);
        Ok(id)
    }

    fn expect_ident_raw(&mut self) -> ParseResult<Ident> {
        if let Some(name) = Self::ident_text(self.peek()) {
            let name = name.to_string();
            let span = self.span();
            self.advance();
            Ok(Ident { name, span })
        } else {
            match self.peek() {
                // Onshape 3132 wording for a keyword in name position
                // (onshape-cases 21 [G] `inf`, [H] `typeconvert`).
                TokenKind::Kw(k) => {
                    let k = k.as_str();
                    self.error(format!("mismatched input '{k}' expecting ID"))
                }
                other => {
                    let other = other.to_string();
                    self.error(format!("expected identifier, found {other}"))
                }
            }
        }
    }

    fn expected_expression<T>(&self, found: &TokenKind) -> ParseResult<T> {
        self.error(format!("expected expression, found {found}"))
    }

    // ------------------------------------------------------------------
    // Module & items
    // ------------------------------------------------------------------

    /// Parse a module; fails on the first hard syntax error.
    pub fn module(&mut self) -> ParseResult<Module> {
        let m = self.module_recovering();
        match self.diags.iter().find(|d| d.is_hard_error()) {
            Some(d) => Err(d.to_parse_error()),
            None => Ok(m),
        }
    }

    /// Parse a module, recording errors in `self.diags` and resynchronising
    /// at the next top-level declaration after each one.
    pub fn module_recovering(&mut self) -> Module {
        let start = self.span();
        let header = if self.at_kw(Keyword::FeatureScript) {
            let p0 = self.pos;
            match self.version_header() {
                Ok(h) => Some(h),
                Err(e) => {
                    self.record_error(e);
                    self.sync_item(p0);
                    None
                }
            }
        } else {
            // https://cad.onshape.com/FsDoc/tutorials/create-a-slot-feature.html shows every
            // Feature Studio starting with `FeatureScript <version>;`; the docs do not
            // state what happens without it (unverified).
            // Onshape 3132 marks this red at the first item (onshape-cases 24).
            self.diag(codes::MISSING_HEADER, Severity::Error, Span::new(start.start, start.start), "Missing FeatureScript version");
            None
        };
        let mut items = Vec::new();
        while !self.at(&TokenKind::Eof) && self.diags.len() < MAX_DIAGNOSTICS {
            let p0 = self.pos;
            match self.item() {
                Ok(item) => items.push(item),
                Err(e) => {
                    self.record_error(e);
                    self.sync_item(p0);
                }
            }
        }
        if !self.at(&TokenKind::Eof) {
            // The item loop stopped at the diagnostic cap: the rest of the file
            // was not parsed, and the caller has to say so.
            self.truncated = true;
        }
        let end = self.prev_span();
        Module { header, items, span: start.to(end) }
    }

    fn at_item_start(&self) -> bool {
        use Keyword as K;
        match self.peek() {
            TokenKind::Kw(K::Export)
            | TokenKind::Kw(K::Function)
            | TokenKind::Kw(K::Predicate)
            | TokenKind::Kw(K::Enum)
            | TokenKind::Kw(K::Const)
            | TokenKind::Kw(K::Import)
            | TokenKind::Kw(K::Annotation) => true,
            TokenKind::Kw(K::Operator) => !matches!(self.peek_nth(1), TokenKind::LParen),
            TokenKind::Kw(K::Type) => self.at_ident_nth(1),
            TokenKind::Ident(_) => {
                matches!(self.peek_nth(1), TokenKind::ColonColon) && matches!(self.peek_nth(2), TokenKind::Kw(K::Import))
            }
            _ => false,
        }
    }

    /// Skip to the next plausible top-level declaration (at bracket depth 0
    /// relative to the error), always consuming at least one token.
    fn sync_item(&mut self, start_pos: usize) {
        let mut depth = 0i32;
        loop {
            if self.at(&TokenKind::Eof) {
                return;
            }
            if self.pos > start_pos && depth <= 0 && self.at_item_start() {
                return;
            }
            match self.peek() {
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace | TokenKind::QuestionBracket => {
                    depth = depth.saturating_add(1);
                }
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => depth = depth.saturating_sub(1),
                _ => {}
            }
            self.advance();
        }
    }

    /// Statement-level resynchronisation: skip past the next `;` at depth 0,
    /// or stop before a `}` that closes the enclosing block, or after a
    /// `{ ... }` group returns to depth 0.
    fn sync_stmt(&mut self, start_pos: usize) {
        let mut depth = 0i32;
        loop {
            match self.peek() {
                TokenKind::Eof => return,
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace | TokenKind::QuestionBracket => {
                    depth = depth.saturating_add(1);
                }
                TokenKind::RParen | TokenKind::RBracket => {
                    if depth > 0 {
                        depth = depth.saturating_sub(1)
                    }
                }
                TokenKind::RBrace => {
                    if depth == 0 {
                        if self.pos == start_pos {
                            self.advance();
                        }
                        return;
                    }
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        self.advance();
                        return;
                    }
                }
                TokenKind::Semi if depth == 0 => {
                    self.advance();
                    return;
                }
                _ => {}
            }
            self.advance();
        }
    }

    fn version_header(&mut self) -> ParseResult<VersionHeader> {
        let start = self.span();
        self.expect_kw(Keyword::FeatureScript)?;
        let version = match self.peek().clone() {
            TokenKind::Number(n) => {
                self.advance();
                let v = n.parse::<f64>().map_err(|_| ParseError::new(start, "invalid version number"))?;
                // The version is a whole number: the text of the whole part is
                // parsed again, so that nothing is converted silently.
                let u = if v.is_nan() || v < 0.0 { 0 } else { format!("{:.0}", v.trunc()).parse::<u64>().unwrap_or(u64::MAX) };
                Version::Number(u)
            }
            TokenKind::Sparkle => {
                self.advance();
                Version::Sparkle
            }
            other => return self.error(format!("expected version number after `FeatureScript`, found {other}")),
        };
        self.expect(&TokenKind::Semi)?;
        Ok(VersionHeader { version, span: start.to(self.prev_span()) })
    }

    fn item(&mut self) -> ParseResult<Item> {
        let doc = self.take_doc();
        let start = self.span();
        let annotation = if self.at_kw(Keyword::Annotation) { Some(self.annotation()?) } else { None };
        // A doc comment may also sit between the annotation and the declaration.
        let doc = self.take_doc().or(doc);
        let export = self.eat_kw(Keyword::Export);
        let kind = match self.peek() {
            TokenKind::Kw(Keyword::Import) => ItemKind::Import(self.import(None)?),
            // `Namespace::import(...)`, https://cad.onshape.com/FsDoc/imports.html
            TokenKind::Ident(_)
                if matches!(self.peek_nth(1), TokenKind::ColonColon) && matches!(self.peek_nth(2), TokenKind::Kw(Keyword::Import)) =>
            {
                let ns = self.expect_ident()?;
                self.expect(&TokenKind::ColonColon)?;
                ItemKind::Import(self.import(Some(ns))?)
            }
            TokenKind::Kw(Keyword::Function) => ItemKind::Function(self.function_decl()?),
            TokenKind::Kw(Keyword::Predicate) => ItemKind::Predicate(self.predicate_decl()?),
            TokenKind::Kw(Keyword::Operator) => ItemKind::Operator(self.operator_decl()?),
            TokenKind::Kw(Keyword::Type) => ItemKind::Type(self.type_decl()?),
            TokenKind::Kw(Keyword::Enum) => ItemKind::Enum(self.enum_decl()?),
            TokenKind::Kw(Keyword::Const) => {
                self.advance();
                ItemKind::Const(self.var_decl_rest(start, true)?)
            }
            TokenKind::Kw(Keyword::Var) => {
                self.advance();
                ItemKind::Var(self.var_decl_rest(start, false)?)
            }
            other => return self.error(format!("expected a declaration, found {other}")),
        };
        Ok(Item { doc, annotation, export, kind, span: start.to(self.prev_span()) })
    }

    fn annotation(&mut self) -> ParseResult<Annotation> {
        Ok(self.annotation_h()?.node)
    }

    /// `@{ key : value, ... }`. Not a node: its height is that of its
    /// expressions.
    fn annotation_h(&mut self) -> ParseResult<H<Annotation>> {
        let start = self.span();
        self.expect_kw(Keyword::Annotation)?;
        let entries = self.map_body_h()?;
        let span = start.to(self.prev_span());
        Ok(H::new(Annotation { entries: entries.node, span }, entries.h))
    }

    fn import(&mut self, namespace: Option<Ident>) -> ParseResult<Import> {
        let start = namespace.as_ref().map_or(self.span(), |n| n.span);
        self.expect_kw(Keyword::Import)?;
        self.expect(&TokenKind::LParen)?;
        let mut args = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let a_start = self.span();
            let name = self.expect_ident()?;
            self.expect(&TokenKind::Colon)?;
            let value = self.expr()?;
            args.push(NamedArg { name, value, span: a_start.to(self.prev_span()) });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen)?;
        self.expect(&TokenKind::Semi)?;
        Ok(Import { namespace, args, span: start.to(self.prev_span()) })
    }

    fn function_decl(&mut self) -> ParseResult<FunctionDecl> {
        let start = self.span();
        self.expect_kw(Keyword::Function)?;
        let name = self.expect_ident()?;
        let sig = self.function_sig()?;
        Ok(FunctionDecl { name, sig, span: start.to(self.prev_span()) })
    }

    fn function_sig(&mut self) -> ParseResult<FunctionSig> {
        Ok(self.function_sig_h()?.node)
    }

    /// `(params) [returns T] [precondition Block] Block`. A signature is not a
    /// node: its height is that of its blocks, for the `function` expression
    /// that holds it.
    fn function_sig_h(&mut self) -> ParseResult<H<FunctionSig>> {
        let start = self.span();
        let params = self.params()?;
        let returns = if self.eat_kw(Keyword::Returns) { Some(self.type_ref()?) } else { None };
        let precondition = if self.eat_kw(Keyword::Precondition) { Some(self.precondition_body_h()?) } else { None };
        let body = self.block_h()?;
        let h = body.h.max(precondition.as_ref().map_or(0, |p| p.h));
        let span = start.to(self.prev_span());
        Ok(H::new(FunctionSig { params, returns, precondition: precondition.map(|p| p.node), body: body.node, span }, h))
    }

    fn precondition_body(&mut self) -> ParseResult<Block> {
        Ok(self.precondition_body_h()?.node)
    }

    /// `precondition { ... }` or the brace-less `precondition expr;` form; the
    /// latter is wrapped in a single-statement block.
    fn precondition_body_h(&mut self) -> ParseResult<H<Block>> {
        if self.at(&TokenKind::LBrace) {
            return self.block_h();
        }
        let stmt = self.stmt_h()?;
        let h = over(stmt.h);
        self.checked(h, stmt.node.span)?;
        let span = stmt.node.span;
        Ok(H::new(Block { stmts: vec![stmt.node], span }, h))
    }

    fn params(&mut self) -> ParseResult<Vec<Param>> {
        self.expect(&TokenKind::LParen)?;
        let mut params = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let start = self.span();
            let name = self.expect_ident()?;
            let ty = if self.eat_kw(Keyword::Is) { Some(self.type_ref()?) } else { None };
            params.push(Param { name, ty, span: start.to(self.prev_span()) });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen)?;
        Ok(params)
    }

    fn type_ref(&mut self) -> ParseResult<TypeRef> {
        let span = self.span();
        let name = match self.peek() {
            TokenKind::Kw(Keyword::Function) => "function".to_string(),
            TokenKind::Kw(Keyword::Undefined) => "undefined".to_string(),
            k => match Self::ident_text(k) {
                Some(s) => s.to_string(),
                None => return self.error(format!("expected type name, found {k}")),
            },
        };
        self.advance();
        if self.at(&TokenKind::ColonColon) {
            // `NS::Type` from a namespaced import.
            self.advance();
            let inner = self.expect_ident()?;
            return Ok(TypeRef { name: format!("{name}::{}", inner.name), span: span.to(inner.span) });
        }
        Ok(TypeRef { name, span })
    }

    fn predicate_decl(&mut self) -> ParseResult<PredicateDecl> {
        let start = self.span();
        self.expect_kw(Keyword::Predicate)?;
        let name = self.expect_ident()?;
        let params = self.params()?;
        let precondition = if self.eat_kw(Keyword::Precondition) { Some(self.precondition_body()?) } else { None };
        let body = self.block()?;
        Ok(PredicateDecl { name, params, precondition, body, span: start.to(self.prev_span()) })
    }

    fn operator_decl(&mut self) -> ParseResult<OperatorDecl> {
        let start = self.span();
        self.expect_kw(Keyword::Operator)?;
        use TokenKind::*;
        let op = match self.peek() {
            Plus => "+",
            Minus => "-",
            Star => "*",
            Slash => "/",
            Percent => "%",
            Caret => "^",
            Tilde => "~",
            Bang => "!",
            EqEq => "==",
            BangEq => "!=",
            Lt => "<",
            LtEq => "<=",
            Gt => ">",
            GtEq => ">=",
            other => return self.error(format!("expected operator symbol, found {other}")),
        }
        .to_string();
        if !OVERLOADABLE_OPERATORS.contains(&op.as_str()) {
            let sp = self.span();
            self.diag(
                codes::OPERATOR_NOT_OVERLOADABLE,
                Severity::Error,
                sp,
                // Onshape 3132 wording (onshape-cases 29 [D]).
                format!("mismatched input '{op}' expecting {{'+', '-', '*', '/', '%', '^', '<'}}"),
            );
        }
        self.advance();
        let sig = self.function_sig()?;
        Ok(OperatorDecl { op, sig, span: start.to(self.prev_span()) })
    }

    fn type_decl(&mut self) -> ParseResult<TypeDecl> {
        let start = self.span();
        self.expect_kw(Keyword::Type)?;
        let name = self.expect_ident()?;
        // A bracketed number after the name: Onshape 3132 accepts `type X [1] typecheck Y;`
        // (check 47). What the number means was not observed, so it is read and ignored.
        if self.eat(&TokenKind::LBracket) {
            if !matches!(self.peek(), TokenKind::Number(_)) {
                return self.error(format!("expected a number, found {}", self.peek()));
            }
            self.advance();
            self.expect(&TokenKind::RBracket)?;
        }
        let typecheck = if self.eat_kw(Keyword::Typecheck) { Some(self.expect_ident()?) } else { None };
        self.expect(&TokenKind::Semi)?;
        Ok(TypeDecl { name, typecheck, span: start.to(self.prev_span()) })
    }

    fn enum_decl(&mut self) -> ParseResult<EnumDecl> {
        let start = self.span();
        self.expect_kw(Keyword::Enum)?;
        let name = self.expect_ident()?;
        self.expect(&TokenKind::LBrace)?;
        let mut members = Vec::new();
        while !self.at(&TokenKind::RBrace) {
            let doc = self.take_doc();
            let m_start = self.span();
            let annotation = if self.at_kw(Keyword::Annotation) { Some(self.annotation()?) } else { None };
            let doc = self.take_doc().or(doc);
            let name = self.expect_ident()?;
            members.push(EnumMember { doc, annotation, name, span: m_start.to(self.prev_span()) });
            let comma = self.span();
            if !self.eat(&TokenKind::Comma) {
                break;
            }
            if self.at(&TokenKind::RBrace) {
                self.diag(codes::ENUM_TRAILING_COMMA, Severity::Info, comma, "trailing comma is not allowed in an enum declaration");
            }
        }
        self.expect(&TokenKind::RBrace)?;
        // Some files terminate the enum with `;`; the docs say it is not allowed.
        let semi = self.span();
        if self.eat(&TokenKind::Semi) {
            self.diag(codes::ENUM_TRAILING_SEMICOLON, Severity::Info, semi, "semicolon after an enum declaration is not allowed");
        }
        Ok(EnumDecl { name, members, span: start.to(self.prev_span()) })
    }

    fn var_decl_rest(&mut self, start: Span, is_const: bool) -> ParseResult<VarDecl> {
        Ok(self.var_decl_rest_h(start, is_const)?.node)
    }

    /// After `var` / `const` has been consumed: `name [is T] [= expr] ;`. A
    /// declaration is not a node: its height is its initializer's.
    fn var_decl_rest_h(&mut self, start: Span, is_const: bool) -> ParseResult<H<VarDecl>> {
        let name = self.expect_ident()?;
        let ty = if self.eat_kw(Keyword::Is) { Some(self.type_ref()?) } else { None };
        let init = if self.eat(&TokenKind::Eq) { Some(self.expr_h()?) } else { None };
        self.expect(&TokenKind::Semi)?;
        if init.is_none() {
            if is_const {
                // https://cad.onshape.com/FsDoc/syntax.html: "an initial value is required"
                self.diag(
                    codes::CONST_WITHOUT_INIT,
                    Severity::Info,
                    name.span,
                    format!("constant `{}` must have an initializer", name.name),
                );
            } else if let Some(t) = &ty {
                // https://cad.onshape.com/FsDoc/variables.html (section "Type constraints")
                self.diag(
                    codes::TYPED_VAR_WITHOUT_INIT,
                    Severity::Info,
                    t.span,
                    format!("variable `{}` has a type constraint and must be initialized", name.name),
                );
            }
        }
        let span = start.to(self.prev_span());
        let h = init.as_ref().map_or(0, |i| i.h);
        Ok(H::new(VarDecl { name, ty, init: init.map(|i| i.node), span }, h))
    }

    // ------------------------------------------------------------------
    // Statements
    // ------------------------------------------------------------------

    fn block(&mut self) -> ParseResult<Block> {
        Ok(self.block_h()?.node)
    }

    /// `{ stmts }`. Entering a block is one level of descent; the guard is
    /// checked before the `{` is consumed, so that a refused block leaves
    /// its braces for recovery to pair.
    fn block_h(&mut self) -> ParseResult<H<Block>> {
        let start = self.span();
        if self.depth >= self.limit.saturating_add(DESCENT_SLACK) {
            return Err(self.limit_error(start));
        }
        self.expect(&TokenKind::LBrace)?;
        descend!(self, self.block_stmts(start))
    }

    /// Is this block as deep as the descent guard lets a statement start?
    /// One level below the guard itself: a statement there that nests at all
    /// is refused, so the block is given up as a whole.
    fn at_descent_edge(&self) -> bool {
        self.depth >= self.limit.saturating_add(DESCENT_SLACK - 1)
    }

    fn block_stmts(&mut self, start: Span) -> ParseResult<H<Block>> {
        let mut stmts = Vec::new();
        let mut h = 1u32;
        while !self.at(&TokenKind::RBrace) {
            if self.at(&TokenKind::Eof) {
                let e = ParseError::new(self.span(), "unexpected end of file inside block");
                self.record_error(e);
                break;
            }
            if self.diags.len() >= MAX_DIAGNOSTICS {
                self.truncated = true;
                return self.error("too many errors");
            }
            let p0 = self.pos;
            match self.stmt_h() {
                Ok(s) => {
                    // The block is one level over its deepest statement.
                    let sh = over(s.h);
                    if sh > self.limit {
                        // Complete, but one level too tall for this block: an
                        // empty statement stands in for it.
                        self.record_error(self.limit_error(s.node.span));
                        stmts.push(self.empty_stmt(s.node.span).node);
                        continue;
                    }
                    h = h.max(sh);
                    stmts.push(s.node);
                }
                Err(e) => {
                    self.record_error(e);
                    // A block at the descent guard's depth: every statement
                    // in it would be refused the same way, so the rest of the
                    // block is skipped to its closing brace.
                    if self.at_descent_edge() {
                        self.skip_block();
                        let span = start.to(self.prev_span());
                        return Ok(H::new(Block { stmts, span }, h));
                    }
                    self.sync_stmt(p0);
                }
            }
        }
        if self.at(&TokenKind::RBrace) {
            self.advance();
        }
        let span = start.to(self.prev_span());
        Ok(H::new(Block { stmts, span }, h))
    }

    /// Skip to the end of the block being parsed: past the `}` that closes
    /// it, brackets paired on the way.
    fn skip_block(&mut self) {
        let mut depth = 0usize;
        loop {
            match self.peek() {
                TokenKind::Eof => return,
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace | TokenKind::QuestionBracket => {
                    depth = depth.saturating_add(1);
                }
                TokenKind::RParen | TokenKind::RBracket => depth = depth.saturating_sub(1),
                TokenKind::RBrace => {
                    if depth == 0 {
                        self.advance();
                        return;
                    }
                    depth = depth.saturating_sub(1);
                }
                _ => {}
            }
            self.advance();
        }
    }

    /// A statement. Every statement nested inside another comes through here,
    /// so this is where a level of descent begins.
    fn stmt_h(&mut self) -> ParseResult<H<Stmt>> {
        let start = self.span();
        let annotation = if self.at_kw(Keyword::Annotation) { Some(self.annotation_h()?) } else { None };
        let kind = descend!(self, self.stmt_kind_h(start))?;
        // One level over the statement's children, and over its annotation:
        // the annotation's expressions hang below the statement too.
        let h = kind.h.max(annotation.as_ref().map_or(0, |a| a.h.saturating_add(1)));
        let span = start.to(self.prev_span());
        if h > self.limit {
            // The statement is complete but too tall for its place. An empty
            // statement stands in for it: its tokens are consumed, so there is
            // nothing for recovery to skip, and the statement after it is
            // left alone. This is the one place a statement's height is
            // checked; the helpers only compute it.
            self.record_error(self.limit_error(span));
            return Ok(self.empty_stmt(span));
        }
        Ok(H::new(Stmt { annotation: annotation.map(|a| a.node), kind: kind.node, span }, h))
    }

    fn nested_stmt(&mut self) -> ParseResult<H<Box<Stmt>>> {
        let s = self.stmt_h()?;
        Ok(H::new(Box::new(s.node), s.h))
    }

    /// The statement without its annotation. Every height returned is that of
    /// the `Stmt` node over its children; [`Parser::stmt_h`] checks it.
    fn stmt_kind_h(&mut self, start: Span) -> ParseResult<H<StmtKind>> {
        use Keyword as K;
        match self.peek() {
            TokenKind::LBrace => {
                let b = self.block_h()?;
                let h = over(b.h);
                Ok(H::new(StmtKind::Block(b.node), h))
            }
            TokenKind::Semi => {
                self.advance();
                Ok(Self::unit(StmtKind::Empty))
            }
            TokenKind::Kw(K::Var) => self.var_stmt(start, false),
            TokenKind::Kw(K::Const) => self.var_stmt(start, true),
            TokenKind::Kw(K::If) => self.if_stmt(),
            TokenKind::Kw(K::While) => self.while_stmt(),
            TokenKind::Kw(K::For) => self.for_stmt_h(),
            TokenKind::Kw(K::Break) => self.keyword_stmt(StmtKind::Break),
            TokenKind::Kw(K::Continue) => self.keyword_stmt(StmtKind::Continue),
            TokenKind::Kw(K::Return) => self.return_stmt(),
            TokenKind::Kw(K::Throw) => self.throw_stmt(),
            // `try { ... }` / `try silent { ... }` are statements; `try(expr)`
            // and `try silent(expr)` are expressions and fall through.
            TokenKind::Kw(K::Try) if self.try_is_statement() => self.try_stmt(),
            _ => self.expr_stmt(),
        }
    }

    /// A statement with nothing below it: `break;`, `continue;`, `;`.
    fn unit(kind: StmtKind) -> H<StmtKind> {
        H::new(kind, 1)
    }

    /// `break;` / `continue;`: the keyword has not been consumed yet.
    fn keyword_stmt(&mut self, kind: StmtKind) -> ParseResult<H<StmtKind>> {
        self.advance();
        self.expect(&TokenKind::Semi)?;
        Ok(Self::unit(kind))
    }

    /// `var` / `const` as a statement; the keyword has not been consumed yet.
    fn var_stmt(&mut self, start: Span, is_const: bool) -> ParseResult<H<StmtKind>> {
        self.advance();
        let d = self.var_decl_rest_h(start, is_const)?;
        let h = over(d.h);
        let decl = Box::new(d.node);
        Ok(H::new(if is_const { StmtKind::Const(decl) } else { StmtKind::Var(decl) }, h))
    }

    fn expr_stmt(&mut self) -> ParseResult<H<StmtKind>> {
        let e = self.expr_h()?;
        self.expect(&TokenKind::Semi)?;
        Ok(H::new(StmtKind::Expr(e.node), over(e.h)))
    }

    fn if_stmt(&mut self) -> ParseResult<H<StmtKind>> {
        self.advance();
        self.expect(&TokenKind::LParen)?;
        let cond = self.expr_h()?;
        self.expect(&TokenKind::RParen)?;
        let then = self.nested_stmt()?;
        let else_ = if self.eat_kw(Keyword::Else) { Some(self.nested_stmt()?) } else { None };
        let h = over(cond.h.max(then.h).max(else_.as_ref().map_or(0, |s| s.h)));
        Ok(H::new(StmtKind::If { cond: Box::new(cond.node), then: then.node, else_: else_.map(|s| s.node) }, h))
    }

    fn while_stmt(&mut self) -> ParseResult<H<StmtKind>> {
        self.advance();
        self.expect(&TokenKind::LParen)?;
        let cond = self.expr_h()?;
        self.expect(&TokenKind::RParen)?;
        let body = self.nested_stmt()?;
        let h = over(cond.h.max(body.h));
        Ok(H::new(StmtKind::While { cond: Box::new(cond.node), body: body.node }, h))
    }

    fn return_stmt(&mut self) -> ParseResult<H<StmtKind>> {
        self.advance();
        let value = if self.at(&TokenKind::Semi) { None } else { Some(self.expr_h()?) };
        self.expect(&TokenKind::Semi)?;
        let h = over(value.as_ref().map_or(0, |v| v.h));
        Ok(H::new(StmtKind::Return(value.map(|v| v.node)), h))
    }

    fn throw_stmt(&mut self) -> ParseResult<H<StmtKind>> {
        self.advance();
        // exceptions.html shows `throw;`, but Onshape 3132 rejects it
        // with "Expected expression after throw" (onshape-cases 19, 20;
        // GRAMMAR_AUDIT.md). Reported, then parsed as a rethrow.
        let value = if self.at(&TokenKind::Semi) {
            let sp = self.span();
            self.diag(codes::THROW_WITHOUT_VALUE, Severity::Error, sp, "Expected expression after throw");
            None
        } else {
            Some(self.expr_h()?)
        };
        self.expect(&TokenKind::Semi)?;
        let h = over(value.as_ref().map_or(0, |v| v.h));
        Ok(H::new(StmtKind::Throw(value.map(|v| v.node)), h))
    }

    fn try_is_statement(&self) -> bool {
        match self.peek_nth(1) {
            TokenKind::LBrace => true,
            TokenKind::Kw(Keyword::Silent) => matches!(self.peek_nth(2), TokenKind::LBrace),
            _ => false,
        }
    }

    fn for_stmt_h(&mut self) -> ParseResult<H<StmtKind>> {
        self.expect_kw(Keyword::For)?;
        self.expect(&TokenKind::LParen)?;
        let init_start = self.span();

        // for-in: `var name in`, `var key, value in`, and (rarely) `name in`.
        let declared = self.at_kw(Keyword::Var) || self.at_kw(Keyword::Const);
        let off = usize::from(declared);
        let is_for_in = match self.peek_nth(off.saturating_add(1)) {
            TokenKind::Kw(Keyword::In) => true,
            TokenKind::Comma => matches!(self.peek_nth(off.saturating_add(3)), TokenKind::Kw(Keyword::In)),
            _ => false,
        } && self.at_ident_nth(off);
        if is_for_in {
            return self.for_in_stmt(declared);
        }

        // C-style.
        self.c_for_stmt(init_start)
    }

    /// `for ([var|const] key, value in iter) body`.
    fn for_in_stmt(&mut self, declared: bool) -> ParseResult<H<StmtKind>> {
        if declared {
            self.advance();
        }
        let first = self.expect_ident()?;
        let (key, value) = if self.eat(&TokenKind::Comma) {
            let second = self.expect_ident()?;
            (Some(first), second)
        } else {
            (None, first)
        };
        self.expect_kw(Keyword::In)?;
        let iter = self.expr_h()?;
        self.expect(&TokenKind::RParen)?;
        let body = self.nested_stmt()?;
        let h = over(iter.h.max(body.h));
        Ok(H::new(StmtKind::ForIn { declared, key, value, iter: Box::new(iter.node), body: body.node }, h))
    }

    /// C-style: `for (init; cond; step) body`.
    fn c_for_stmt(&mut self, init_start: Span) -> ParseResult<H<StmtKind>> {
        let mut init: Option<(ForInit, u32)> = None;
        if self.at(&TokenKind::Semi) {
            self.advance();
        } else if self.at_kw(Keyword::Var) || self.at_kw(Keyword::Const) {
            let is_const = self.at_kw(Keyword::Const);
            self.advance();
            let d = self.var_decl_rest_h(init_start, is_const)?; // consumes the `;`
            init = Some((ForInit::Var(d.node), d.h));
        } else {
            let e = self.expr_h()?;
            self.expect(&TokenKind::Semi)?;
            init = Some((ForInit::Expr(e.node), e.h));
        }
        let cond = if self.at(&TokenKind::Semi) { None } else { Some(self.expr_h()?) };
        self.expect(&TokenKind::Semi)?;
        let step = if self.at(&TokenKind::RParen) { None } else { Some(self.expr_h()?) };
        self.expect(&TokenKind::RParen)?;
        let body = self.nested_stmt()?;
        let below =
            init.as_ref().map_or(0, |i| i.1).max(cond.as_ref().map_or(0, |c| c.h)).max(step.as_ref().map_or(0, |s| s.h)).max(body.h);
        let h = over(below);
        let init = init.map(|(i, _)| Box::new(i));
        let cond = cond.map(|c| Box::new(c.node));
        let step = step.map(|s| Box::new(s.node));
        Ok(H::new(StmtKind::For { init, cond, step, body: body.node }, h))
    }

    fn try_stmt(&mut self) -> ParseResult<H<StmtKind>> {
        self.advance();
        let silent = self.eat_kw(Keyword::Silent);
        let body = self.block_h()?;
        let catch = if self.at_kw(Keyword::Catch) { Some(self.catch_clause()?) } else { None };
        let h = over(body.h.max(catch.as_ref().map_or(0, |c| c.h)));
        Ok(H::new(StmtKind::Try { silent, body: body.node, catch: catch.map(|c| Box::new(c.node)) }, h))
    }

    /// `catch [(e)] { ... }`. The clause is not a node: its height is its block's.
    fn catch_clause(&mut self) -> ParseResult<H<CatchClause>> {
        let c_start = self.span();
        self.advance();
        let param = if self.eat(&TokenKind::LParen) {
            let p = self.expect_ident()?;
            self.expect(&TokenKind::RParen)?;
            Some(p)
        } else {
            None
        };
        let body = self.block_h()?;
        let span = c_start.to(self.prev_span());
        Ok(H::new(CatchClause { param, body: body.node, span }, body.h))
    }

    // ------------------------------------------------------------------
    // Expressions
    // ------------------------------------------------------------------

    pub fn expr(&mut self) -> ParseResult<Expr> {
        Ok(self.expr_h()?.node)
    }

    /// An expression. Every expression nested inside another comes through
    /// here, so this is where a level of descent begins.
    fn expr_h(&mut self) -> ParseResult<H<Expr>> {
        let e = descend!(self, self.assignment_h())?;
        // A leaf is formed without a check; this one covers it, so that the
        // height of every expression is within the limit, leaves included.
        self.checked(e.h, e.node.span)?;
        Ok(e)
    }

    fn assignment_h(&mut self) -> ParseResult<H<Expr>> {
        let start = self.span();
        let lhs = self.ternary_h()?;
        let Some(op) = self.assign_op() else { return Ok(lhs) };
        self.assign_tail(start, lhs, op)
    }

    /// The node of `lhs op value`: the value is an expression, so a nesting
    /// level of its own (assignments associate to the right).
    fn assign_tail(&mut self, start: Span, lhs: H<Expr>, op: AssignOp) -> ParseResult<H<Expr>> {
        self.check_assign_target(&lhs.node)?;
        self.advance();
        let value = self.expr_h()?;
        let h = above(&[lhs.h, value.h]);
        self.expr_node(start, ExprKind::Assign { op, target: Box::new(lhs.node), value: Box::new(value.node) }, h)
    }

    fn assign_op(&self) -> Option<AssignOp> {
        use TokenKind::*;
        Some(match self.peek() {
            Eq => AssignOp::Assign,
            PlusEq => AssignOp::Add,
            MinusEq => AssignOp::Sub,
            StarEq => AssignOp::Mul,
            SlashEq => AssignOp::Div,
            PercentEq => AssignOp::Mod,
            TildeEq => AssignOp::Concat,
            CaretEq => AssignOp::Pow,
            PipePipeEq => AssignOp::Or,
            AmpAmpEq => AssignOp::And,
            QuestionQuestionEq => AssignOp::Coalesce,
            _ => return None,
        })
    }

    /// The target of an assignment must be assignable; a parenthesized one
    /// is also reported.
    fn check_assign_target(&mut self, lhs: &Expr) -> ParseResult<()> {
        if !is_assignable(lhs) {
            return self.error("invalid assignment target");
        }
        if lhs_has_paren(lhs) {
            // Onshape 3132: "no viable alternative at input '(m).x ='"
            // (onshape-cases 22 [C]).
            let text = crate::print::print_expr(lhs);
            self.diag(codes::PAREN_ASSIGN_TARGET, Severity::Error, lhs.span, format!("no viable alternative at input '{text} ='"));
        }
        Ok(())
    }

    fn ternary_h(&mut self) -> ParseResult<H<Expr>> {
        let start = self.span();
        let cond = self.binary_h(0)?;
        if !self.eat(&TokenKind::Question) {
            return Ok(cond);
        }
        self.ternary_tail(start, cond)
    }

    /// `? then : else`, both of them expressions: nesting levels of their own.
    fn ternary_tail(&mut self, start: Span, cond: H<Expr>) -> ParseResult<H<Expr>> {
        let then = self.expr_h()?;
        self.expect(&TokenKind::Colon)?;
        let else_ = self.expr_h()?;
        let h = above(&[cond.h, then.h, else_.h]);
        self.expr_node(start, ExprKind::Ternary { cond: Box::new(cond.node), then: Box::new(then.node), else_: Box::new(else_.node) }, h)
    }

    /// Binary precedence level of the current token, if it is a binary operator.
    fn binary_op(&self) -> Option<(u8, BinOrType)> {
        use BinOrType::Bin;
        use BinaryOp as B;
        use TokenKind as T;
        Some(match self.peek() {
            // Levels confirmed against Onshape FeatureScript 3132 (onshape-cases
            // 13-15): `??` is looser than `||`; `==` binds tighter than `~`; `is`
            // is looser than `*` and `+` but tighter than `==`.
            T::QuestionQuestion => (1, Bin(B::Coalesce)),
            T::PipePipe => (2, Bin(B::Or)),
            T::AmpAmp => (3, Bin(B::And)),
            T::Tilde => (4, Bin(B::Concat)),
            T::EqEq => (5, Bin(B::Eq)),
            T::BangEq => (5, Bin(B::Ne)),
            T::Lt => (6, Bin(B::Lt)),
            T::LtEq => (6, Bin(B::Le)),
            T::Gt => (6, Bin(B::Gt)),
            T::GtEq => (6, Bin(B::Ge)),
            T::Kw(Keyword::Is) => (7, BinOrType::Is),
            T::Kw(Keyword::As) => (7, BinOrType::As),
            T::Plus => (8, Bin(B::Add)),
            T::Minus => (8, Bin(B::Sub)),
            T::Star => (9, Bin(B::Mul)),
            T::Slash => (9, Bin(B::Div)),
            T::Percent => (9, Bin(B::Mod)),
            T::Caret => (10, Bin(B::Pow)),
            _ => return None,
        })
    }

    /// Precedence climbing over binary levels (see module docs).
    fn binary_h(&mut self, min_level: u8) -> ParseResult<H<Expr>> {
        let mut lhs = self.unary_h()?;
        while let Some((level, op)) = self.binary_op() {
            if level < min_level {
                break;
            }
            self.advance();
            lhs = self.binary_rhs(lhs, level, op)?;
        }
        Ok(lhs)
    }

    /// The node for one binary operator. `is` and `as` take a type, a binary
    /// operator its right operand at `min_level` or tighter, which for the
    /// right-associative `^` is a nesting level of its own.
    fn binary_rhs(&mut self, lhs: H<Expr>, level: u8, op: BinOrType) -> ParseResult<H<Expr>> {
        let start = lhs.node.span;
        match op {
            BinOrType::Is => {
                let ty = self.type_ref()?;
                self.expr_node(start, ExprKind::Is { expr: Box::new(lhs.node), ty }, lhs.h.saturating_add(1))
            }
            BinOrType::As => {
                let ty = self.type_ref()?;
                self.expr_node(start, ExprKind::As { expr: Box::new(lhs.node), ty }, lhs.h.saturating_add(1))
            }
            BinOrType::Bin(op) => {
                // `^` is right-associative; everything else is left.
                let next_min = if op == BinaryOp::Pow { level } else { level.saturating_add(1) };
                let rhs = descend!(self, self.binary_h(next_min))?;
                let h = above(&[lhs.h, rhs.h]);
                self.expr_node(start, ExprKind::Binary { op, lhs: Box::new(lhs.node), rhs: Box::new(rhs.node) }, h)
            }
        }
    }

    fn unary_h(&mut self) -> ParseResult<H<Expr>> {
        let start = self.span();
        let Some(op) = self.unary_op() else { return self.postfix_h() };
        self.advance();
        let expr = descend!(self, self.unary_h())?;
        self.expr_node(start, ExprKind::Unary { op, expr: Box::new(expr.node) }, expr.h.saturating_add(1))
    }

    fn unary_op(&self) -> Option<UnaryOp> {
        match self.peek() {
            TokenKind::Minus => Some(UnaryOp::Neg),
            TokenKind::Bang => Some(UnaryOp::Not),
            _ => None,
        }
    }

    fn postfix_h(&mut self) -> ParseResult<H<Expr>> {
        let start = self.span();
        let mut e = self.primary_h()?;
        loop {
            if let Some(inc) = self.increment_op() {
                e = self.increment_postfix(start, e, inc)?;
                continue;
            }
            let Some(op) = self.postfix_op() else { break };
            e = self.postfix_one(start, e, op)?;
        }
        Ok(e)
    }

    fn increment_op(&self) -> Option<bool> {
        match self.peek() {
            TokenKind::PlusPlus => Some(true),
            TokenKind::MinusMinus => Some(false),
            _ => None,
        }
    }

    fn postfix_op(&self) -> Option<Postfix> {
        use TokenKind as T;
        Some(match self.peek() {
            T::Dot => Postfix::Member(false),
            T::QuestionDot => Postfix::Member(true),
            T::LBracket => Postfix::Index(false),
            T::QuestionBracket => Postfix::Index(true),
            T::LParen => Postfix::Call,
            T::Arrow => Postfix::Pipe,
            _ => return None,
        })
    }

    fn postfix_one(&mut self, start: Span, e: H<Expr>, op: Postfix) -> ParseResult<H<Expr>> {
        match op {
            Postfix::Member(safe) => self.member_postfix(start, e, safe),
            Postfix::Index(safe) => self.index_postfix(start, e, safe),
            Postfix::Call => self.call_postfix(start, e),
            Postfix::Pipe => self.pipe_postfix(start, e),
        }
    }

    /// `object.name` / `object?.name`.
    fn member_postfix(&mut self, start: Span, e: H<Expr>, safe: bool) -> ParseResult<H<Expr>> {
        self.advance();
        let name = self.expect_member_name()?;
        self.expr_node(start, ExprKind::Member { object: Box::new(e.node), name, safe }, e.h.saturating_add(1))
    }

    /// `object[index]`, `object?[index]`, or a box access `boxed[]` / `boxed?[]`
    /// (<https://cad.onshape.com/FsDoc/type-tags.html>, section "Containers").
    fn index_postfix(&mut self, start: Span, e: H<Expr>, safe: bool) -> ParseResult<H<Expr>> {
        self.advance();
        if self.eat(&TokenKind::RBracket) {
            let inner = Box::new(e.node);
            let kind = if safe { ExprKind::SafeDeref(inner) } else { ExprKind::Deref(inner) };
            return self.expr_node(start, kind, e.h.saturating_add(1));
        }
        let index = self.expr_h()?;
        self.expect(&TokenKind::RBracket)?;
        let h = above(&[e.h, index.h]);
        self.expr_node(start, ExprKind::Index { object: Box::new(e.node), index: Box::new(index.node), safe }, h)
    }

    fn call_postfix(&mut self, start: Span, callee: H<Expr>) -> ParseResult<H<Expr>> {
        let args = self.call_args_h()?;
        let h = above(&[callee.h, args.h]);
        self.expr_node(start, ExprKind::Call { callee: Box::new(callee.node), args: args.node }, h)
    }

    /// `receiver -> f(args)`, which means `f(receiver, args)`.
    fn pipe_postfix(&mut self, start: Span, e: H<Expr>) -> ParseResult<H<Expr>> {
        self.advance();
        // The right-hand side is a callee (identifier, possibly with
        // member access) followed by an argument list.
        let call = self.pipe_callee()?;
        let h = above(&[e.h, call.h]);
        self.expr_node(start, ExprKind::Pipe { receiver: Box::new(e.node), call: Box::new(call.node) }, h)
    }

    fn pipe_callee(&mut self) -> ParseResult<H<Expr>> {
        let c_start = self.span();
        let mut callee = self.primary_h()?;
        while matches!(self.peek(), TokenKind::Dot) {
            callee = self.member_postfix(c_start, callee, false)?;
        }
        if !self.at(&TokenKind::LParen) {
            return self.error("expected call arguments after `->`");
        }
        self.call_postfix(c_start, callee)
    }

    /// `( arg, ... )`: the arguments, and the deepest of them.
    fn call_args_h(&mut self) -> ParseResult<H<Vec<Expr>>> {
        self.expect(&TokenKind::LParen)?;
        let mut args = Vec::new();
        let mut h = 0u32;
        while !self.at(&TokenKind::RParen) {
            let a = self.expr_h()?;
            h = h.max(a.h);
            args.push(a.node);
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen)?;
        Ok(H::new(args, h))
    }

    /// Postfix `++` / `--`: tokens.html says they are not supported, and
    /// Onshape 3132 refuses them: "Autoincrement operators (++ and --) are
    /// not allowed" (check 52). The operator is desugared to `x += 1` /
    /// `x -= 1`, so that the tree stays whole; on an operand that cannot
    /// be assigned to the operator is skipped and `e` returned as it was.
    fn increment_postfix(&mut self, start: Span, e: H<Expr>, inc: bool) -> ParseResult<H<Expr>> {
        let op_start = self.span();
        self.advance();
        self.diag(codes::INCREMENT_OPERATOR, Severity::Error, op_start, "Autoincrement operators (++ and --) are not allowed");
        if !is_assignable(&e.node) {
            // The operator itself is refused; the operand stays as it was.
            return Ok(e);
        }
        let one = self.leaf(op_start, ExprKind::Number(1.0)).node;
        let h = e.h.saturating_add(1);
        let kind = ExprKind::Assign { op: if inc { AssignOp::Add } else { AssignOp::Sub }, target: Box::new(e.node), value: Box::new(one) };
        self.expr_node(start, kind, h)
    }

    /// After `=>`: an expression, or a `{ ... }` block. A `{` is a block
    /// unless it reads as a map literal (`{}` or `{ key : value, ... }`).
    fn lambda_body_h(&mut self) -> ParseResult<H<LambdaBody>> {
        if self.at(&TokenKind::LBrace) && !self.brace_is_map_literal() {
            let b = self.block_h()?;
            return Ok(H::new(LambdaBody::Block(b.node), b.h));
        }
        let e = self.expr_h()?;
        Ok(H::new(LambdaBody::Expr(e.node), e.h))
    }

    /// Does the token stream at `(` look like `(a, b is Type, c) =>`?
    fn at_paren_lambda(&self) -> bool {
        let mut i = 1;
        loop {
            match self.peek_nth(i) {
                TokenKind::RParen => {
                    return match self.peek_nth(i.saturating_add(1)) {
                        TokenKind::FatArrow => true,
                        TokenKind::Kw(Keyword::Returns) => {
                            matches!(self.peek_nth(i.saturating_add(3)), TokenKind::FatArrow)
                        }
                        _ => false,
                    }
                }
                k if Self::ident_text(k).is_some() => {
                    i = i.saturating_add(1);
                    if matches!(self.peek_nth(i), TokenKind::Kw(Keyword::Is)) {
                        i = i.saturating_add(2); // `is Type`
                    }
                    match self.peek_nth(i) {
                        TokenKind::Comma => i = i.saturating_add(1),
                        TokenKind::RParen => {}
                        _ => return false,
                    }
                }
                _ => return false,
            }
        }
    }

    /// Heuristic lookahead at a `{`: scan to the first top-level `:` (map)
    /// or `;` (block), ignoring `:` that pairs with a `?`.
    fn brace_is_map_literal(&self) -> bool {
        use TokenKind::*;
        match self.peek_nth(1) {
            RBrace => return true,
            Kw(k)
                if !k.is_soft() && !matches!(k, Keyword::True | Keyword::False | Keyword::Undefined | Keyword::Function | Keyword::Try) =>
            {
                return false
            }
            _ => {}
        }
        let mut depth = 0i32;
        let mut open_ternaries = 0i32;
        let mut i = 1;
        loop {
            match self.peek_nth(i) {
                Eof => return false,
                LParen | LBracket | LBrace => depth = depth.saturating_add(1),
                RParen | RBracket | RBrace => {
                    if depth == 0 {
                        return false;
                    }
                    depth = depth.saturating_sub(1);
                }
                Question if depth == 0 => open_ternaries = open_ternaries.saturating_add(1),
                Colon if depth == 0 => {
                    if open_ternaries > 0 {
                        open_ternaries = open_ternaries.saturating_sub(1);
                    } else {
                        return true;
                    }
                }
                Semi if depth == 0 => return false,
                Eq | PlusEq | MinusEq | StarEq | SlashEq | PercentEq | CaretEq | TildeEq | PipePipeEq | AmpAmpEq | QuestionQuestionEq
                    if depth == 0 =>
                {
                    return false
                }
                _ => {}
            }
            i = i.saturating_add(1);
        }
    }

    fn primary_h(&mut self) -> ParseResult<H<Expr>> {
        use Keyword as K;
        let start = self.span();
        let prim = match self.peek() {
            TokenKind::Number(_) => Prim::Number,
            TokenKind::Str(_) => Prim::Str,
            TokenKind::Kw(K::True) => Prim::True,
            TokenKind::Kw(K::False) => Prim::False,
            TokenKind::Kw(K::Undefined) => Prim::Undefined,
            // `inf` is a keyword literal: https://cad.onshape.com/FsDoc/tokens.html
            TokenKind::Kw(K::Inf) => Prim::Inf,
            TokenKind::LParen => Prim::Paren,
            TokenKind::LBracket => Prim::Array,
            TokenKind::LBrace => Prim::Map,
            TokenKind::Kw(K::Function) => Prim::Function,
            TokenKind::Kw(K::Try) => Prim::Try,
            TokenKind::Kw(K::Switch) if matches!(self.peek_nth(1), TokenKind::LParen) => Prim::Switch,
            TokenKind::Kw(K::New) if self.at_ident_nth(1) => Prim::New,
            k if Self::ident_text(k).is_some() => Prim::Name,
            other => return self.expected_expression(other),
        };
        match prim {
            // The keyword literals are one token each.
            Prim::True => {
                self.advance();
                Ok(self.leaf(start, ExprKind::Bool(true)))
            }
            Prim::False => {
                self.advance();
                Ok(self.leaf(start, ExprKind::Bool(false)))
            }
            Prim::Undefined => {
                self.advance();
                Ok(self.leaf(start, ExprKind::Undefined))
            }
            Prim::Inf => {
                self.advance();
                Ok(self.leaf(start, ExprKind::Number(f64::INFINITY)))
            }
            Prim::Number => self.number_expr(start),
            Prim::Str => self.string_expr(start),
            Prim::Paren => self.paren_expr(start),
            Prim::Array => self.array_expr(start),
            Prim::Map => self.map_expr(start),
            Prim::Function => self.function_expr(start),
            Prim::Try => self.try_expr(start),
            Prim::Switch => self.switch_expr(start),
            Prim::New => self.new_expr(start),
            Prim::Name => self.name_expr(start),
        }
    }

    fn number_expr(&mut self, start: Span) -> ParseResult<H<Expr>> {
        match self.advance().kind {
            TokenKind::Number(text) => {
                let v = text.parse::<f64>().map_err(|_| ParseError::new(start, format!("invalid number `{text}`")))?;
                Ok(self.leaf(start, ExprKind::Number(v)))
            }
            other => self.expected_expression(&other),
        }
    }

    fn string_expr(&mut self, start: Span) -> ParseResult<H<Expr>> {
        match self.advance().kind {
            TokenKind::Str(s) => Ok(self.leaf(start, ExprKind::Str(s))),
            other => self.expected_expression(&other),
        }
    }

    /// `(expr)`, or the parameters of a lambda `(a, b is Type) returns T => body`.
    fn paren_expr(&mut self, start: Span) -> ParseResult<H<Expr>> {
        if self.at_paren_lambda() {
            return self.paren_lambda(start);
        }
        self.advance();
        let inner = self.expr_h()?;
        self.expect(&TokenKind::RParen)?;
        self.expr_node(start, ExprKind::Paren(Box::new(inner.node)), inner.h.saturating_add(1))
    }

    fn paren_lambda(&mut self, start: Span) -> ParseResult<H<Expr>> {
        let params = self.params()?;
        let returns = if self.eat_kw(Keyword::Returns) { Some(self.type_ref()?) } else { None };
        self.expect(&TokenKind::FatArrow)?;
        let body = self.lambda_body_h()?;
        self.expr_node(start, ExprKind::Lambda { params, returns, body: Box::new(body.node) }, body.h.saturating_add(1))
    }

    fn array_expr(&mut self, start: Span) -> ParseResult<H<Expr>> {
        self.advance();
        let mut items = Vec::new();
        let mut h = 0u32;
        while !self.at(&TokenKind::RBracket) {
            let item = self.expr_h()?;
            h = h.max(item.h);
            items.push(item.node);
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBracket)?;
        self.expr_node(start, ExprKind::Array(items), h.saturating_add(1))
    }

    fn map_expr(&mut self, start: Span) -> ParseResult<H<Expr>> {
        let entries = self.map_body_h()?;
        self.expr_node(start, ExprKind::Map(entries.node), entries.h.saturating_add(1))
    }

    /// Anonymous `function(params) [returns T] [precondition {..}] { ... }`.
    fn function_expr(&mut self, start: Span) -> ParseResult<H<Expr>> {
        self.advance();
        let sig = self.function_sig_h()?;
        self.expr_node(start, ExprKind::Function(Box::new(sig.node)), sig.h.saturating_add(1))
    }

    /// `try(expr)` / `try silent(expr)`: evaluates to `undefined` on error.
    fn try_expr(&mut self, start: Span) -> ParseResult<H<Expr>> {
        self.advance();
        let silent = self.eat_kw(Keyword::Silent);
        self.expect(&TokenKind::LParen)?;
        let expr = self.expr_h()?;
        self.expect(&TokenKind::RParen)?;
        self.expr_node(start, ExprKind::Try { silent, expr: Box::new(expr.node) }, expr.h.saturating_add(1))
    }

    /// `switch (scrutinee) { key : value, ... }`
    fn switch_expr(&mut self, start: Span) -> ParseResult<H<Expr>> {
        self.diag(
            codes::SWITCH_EXPRESSION,
            Severity::Info,
            start,
            "`switch` is listed as reserved for future use; its `switch (x) { ... }` form is undocumented (Onshape 3132 accepts and evaluates it)",
        );
        self.advance();
        self.expect(&TokenKind::LParen)?;
        let scrutinee = self.expr_h()?;
        self.expect(&TokenKind::RParen)?;
        let cases = self.map_body_h()?;
        let h = above(&[scrutinee.h, cases.h]);
        self.expr_node(start, ExprKind::Switch { scrutinee: Box::new(scrutinee.node), cases: cases.node }, h)
    }

    /// `new box(value)`: the only `new` form (variables.html, section "Box").
    fn new_expr(&mut self, start: Span) -> ParseResult<H<Expr>> {
        self.advance();
        // Each `new` opens an operand of its own: a nesting level of descent.
        let inner = descend!(self, self.postfix_h())?;
        if !is_box_call(&inner.node) {
            // Onshape 3132: "mismatched input 'map' expecting 'box'"
            // (onshape-cases 22 [E]).
            let got = callee_name(&inner.node);
            self.diag(codes::NEW_NON_BOX, Severity::Error, inner.node.span, format!("mismatched input '{got}' expecting 'box'"));
        }
        self.expr_node(start, ExprKind::New(Box::new(inner.node)), inner.h.saturating_add(1))
    }

    /// An identifier: `NS::name` (<https://cad.onshape.com/FsDoc/imports.html)>,
    /// the parameter of `x => body`, or a plain name.
    fn name_expr(&mut self, start: Span) -> ParseResult<H<Expr>> {
        let name = self.expect_ident()?;
        if self.at(&TokenKind::ColonColon) {
            self.advance();
            let inner = self.expect_ident()?;
            return Ok(self.leaf(start, ExprKind::Qualified { namespace: name, name: inner }));
        }
        if self.eat(&TokenKind::FatArrow) {
            return self.ident_lambda(start, name);
        }
        if name.name.starts_with('@') && !self.at(&TokenKind::LParen) {
            // Onshape 3132: `@x;` -> "mismatched input ';' expecting '('"
            // (onshape-cases 42 [D]): `@` names are only called.
            let next = self.token_text();
            let sp = self.span();
            self.diag(codes::BUILTIN_WITHOUT_CALL, Severity::Error, sp, format!("mismatched input '{next}' expecting '('"));
        }
        Ok(self.leaf(start, ExprKind::Ident(name.name)))
    }

    /// The lambda `name => body`.
    fn ident_lambda(&mut self, start: Span, name: Ident) -> ParseResult<H<Expr>> {
        let param = Param { span: name.span, name, ty: None };
        let body = self.lambda_body_h()?;
        self.expr_node(start, ExprKind::Lambda { params: vec![param], returns: None, body: Box::new(body.node) }, body.h.saturating_add(1))
    }

    fn at_ident_nth(&self, n: usize) -> bool {
        Self::ident_text(self.peek_nth(n)).is_some()
    }

    /// `{ key : value, ... }` — shared by map literals, annotations and switch.
    /// The height is the deepest key or value.
    fn map_body_h(&mut self) -> ParseResult<H<Vec<MapEntry>>> {
        self.expect(&TokenKind::LBrace)?;
        let mut entries = Vec::new();
        let mut h = 0u32;
        while !self.at(&TokenKind::RBrace) {
            let start = self.span();
            let key = self.expr_h()?;
            self.expect(&TokenKind::Colon)?;
            let value = self.expr_h()?;
            h = h.max(key.h).max(value.h);
            entries.push(MapEntry { key: key.node, value: value.node, span: start.to(self.prev_span()) });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBrace)?;
        Ok(H::new(entries, h))
    }
}

/// Is `e` the call `box(x)`?
fn is_box_call(e: &Expr) -> bool {
    matches!(&e.kind, ExprKind::Call { callee, args } if args.len() == 1 && matches!(&callee.kind, ExprKind::Ident(n) if n == "box"))
}

/// The name Onshape's `new` error quotes: the callee's, or `(` for anything else.
fn callee_name(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Call { callee, .. } => match &callee.kind {
            ExprKind::Ident(n) => n.clone(),
            _ => "(".into(),
        },
        ExprKind::Ident(n) => n.clone(),
        _ => "(".into(),
    }
}

fn lhs_has_paren(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Paren(_) => true,
        ExprKind::Member { object, .. } | ExprKind::Index { object, .. } => lhs_has_paren(object),
        ExprKind::Deref(o) | ExprKind::SafeDeref(o) => lhs_has_paren(o),
        _ => false,
    }
}

fn is_assignable(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Ident(_) | ExprKind::Member { .. } | ExprKind::Index { .. } | ExprKind::Deref(_) | ExprKind::SafeDeref(_) => true,
        ExprKind::Paren(inner) => is_assignable(inner),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expr(src: &str) -> Expr {
        parse_expr(src).unwrap_or_else(|e| panic!("{src}: {e}"))
    }

    fn module(src: &str) -> Module {
        parse_module(src).unwrap_or_else(|e| panic!("{e}"))
    }

    /// Re-print `src` with explicit grouping: every binary/is/as node is
    /// wrapped in parentheses, so the tree shape is visible as a string.
    fn grouped(e: &Expr) -> String {
        match &e.kind {
            ExprKind::Binary { op, lhs, rhs } => {
                format!("({} {} {})", grouped(lhs), op.symbol(), grouped(rhs))
            }
            ExprKind::Is { expr, .. } => format!("({} is T)", grouped(expr)),
            ExprKind::As { expr, .. } => format!("({} as T)", grouped(expr)),
            ExprKind::Unary { op, expr } => format!("{}{}", if *op == UnaryOp::Neg { "-" } else { "!" }, grouped(expr)),
            ExprKind::Number(n) => format!("{n}"),
            ExprKind::Str(s) => format!("{s:?}"),
            ExprKind::Bool(b) => format!("{b}"),
            ExprKind::Undefined => "undefined".into(),
            ExprKind::Ident(n) => n.clone(),
            ExprKind::Paren(inner) => grouped(inner),
            _ => "?".into(),
        }
    }

    /// Precedence measured in Onshape FeatureScript 3132 (onshape-cases 13-15).
    #[test]
    fn precedence_matches_onshape_3132() {
        let cases = [
            // `==` binds tighter than `~` (P13.12 printed "afalse").
            (r#""a" ~ "b" == "ab""#, r#"("a" ~ ("b" == "ab"))"#),
            ("a ~ b != c", "(a ~ (b != c))"),
            // `+` and `*` bind tighter than `~` (P13.09-11).
            (r#""a" ~ 1 + 2"#, r#"("a" ~ (1 + 2))"#),
            // `is` is looser than `*` and `+` (P14.05-06 printed true) ...
            ("2 * 3 is number", "((2 * 3) is T)"),
            ("1 + 2 is number", "((1 + 2) is T)"),
            ("x * y as Vector", "((x * y) as T)"),
            // ... but tighter than `==` (P14.04).
            ("5 is number == true", "((5 is T) == true)"),
            // unary binds tighter than `is` (P14.07-08).
            ("-2 is number", "(-2 is T)"),
            ("!true is boolean", "(!true is T)"),
            // `??` is looser than `||` (P14.11 printed 1) and `+`/`==` (P14.09-10).
            ("1 ?? 2 || true", "(1 ?? (2 || true))"),
            ("false || undefined ?? true", "((false || undefined) ?? true)"),
            ("1 ?? 2 + 3", "(1 ?? (2 + 3))"),
            ("1 ?? 2 == 1", "(1 ?? (2 == 1))"),
            // unary minus binds tighter than `^` (P15.01 printed 4).
            ("-2 ^ 2", "(-2 ^ 2)"),
            ("2 ^ -1", "(2 ^ -1)"),
            ("-3 % 2", "(-3 % 2)"),
            // `&&` tighter than `||` (P14.01-02); relational tighter than `==` (P13.14).
            ("false && false || true", "((false && false) || true)"),
            ("1 < 2 == true", "((1 < 2) == true)"),
            ("true == 1 < 2", "(true == (1 < 2))"),
            ("1 + 2 < 4", "((1 + 2) < 4)"),
        ];
        for (src, want) in cases {
            assert_eq!(grouped(&expr(src)), want, "{src}");
        }
    }

    /// The printer must re-parenthesize according to the same table.
    #[test]
    fn printer_round_trips_onshape_precedence() {
        for src in
            [r#"("a" ~ "b") == "ab""#, "(1 ?? 2) || true", "2 * (3 is number)", "(-2) ^ 2", "-(2 ^ 2)", "(a ~ b) == c", "(x == y) ~ z"]
        {
            let e = expr(src);
            let printed = crate::print::print_expr(&e);
            assert_eq!(grouped(&expr(&printed)), grouped(&e), "{src} -> {printed}");
        }
    }

    #[test]
    fn precedence_arith() {
        let e = expr("1 + 2 * 3 ^ 2 ^ 2");
        // (1 + (2 * (3 ^ (2 ^ 2))))
        let ExprKind::Binary { op: BinaryOp::Add, rhs, .. } = &e.kind else { panic!() };
        let ExprKind::Binary { op: BinaryOp::Mul, rhs, .. } = &rhs.kind else { panic!() };
        let ExprKind::Binary { op: BinaryOp::Pow, rhs, .. } = &rhs.kind else { panic!() };
        assert!(matches!(rhs.kind, ExprKind::Binary { op: BinaryOp::Pow, .. }));
    }

    #[test]
    fn is_and_as_bind_tighter_than_arithmetic() {
        let e = expr("value is map && x is undefined");
        let ExprKind::Binary { op: BinaryOp::And, lhs, rhs } = &e.kind else { panic!() };
        assert!(matches!(lhs.kind, ExprKind::Is { .. }));
        let ExprKind::Is { ty, .. } = &rhs.kind else { panic!() };
        assert_eq!(ty.name, "undefined");
        // (parameter as Vector) * meter
        let e = expr("parameter as Vector * meter");
        let ExprKind::Binary { op: BinaryOp::Mul, lhs, .. } = &e.kind else { panic!() };
        assert!(matches!(lhs.kind, ExprKind::As { .. }));
        // !(x is boolean) is what people write; unparenthesised `!x is boolean` is `(!x) is boolean`.
        assert!(matches!(expr("!x is boolean").kind, ExprKind::Is { .. }));
        assert!(matches!(expr("x ||= y").kind, ExprKind::Assign { op: AssignOp::Or, .. }));
    }

    #[test]
    fn pipe_desugars() {
        let e = expr("ALL_BODIES -> qBodyType(BodyType.SOLID) -> qFilter(x)");
        let d = e.desugar_pipe();
        let ExprKind::Call { callee, args } = &d.kind else { panic!() };
        assert!(matches!(&callee.kind, ExprKind::Ident(n) if n == "qFilter"));
        assert_eq!(args.len(), 2);
        assert!(matches!(args[0].kind, ExprKind::Pipe { .. }));
    }

    #[test]
    fn lambdas() {
        assert!(matches!(expr("x => x + 1").kind, ExprKind::Lambda { .. }));
        let ExprKind::Lambda { params, .. } = expr("(soFar, next) => soFar->mergeMaps([next], true)").kind else { panic!() };
        assert_eq!(params.len(), 2);
        // Parenthesised expression is not a lambda.
        assert!(matches!(expr("(a) + 1").kind, ExprKind::Binary { .. }));
    }

    #[test]
    fn try_expr_and_stmt() {
        assert!(matches!(expr("try silent(f(x))").kind, ExprKind::Try { silent: true, .. }));
        let m = module("function f() { try { g(); } catch (e) { throw e; } try silent { h(); } }");
        let ItemKind::Function(f) = &m.items[0].kind else { panic!() };
        assert!(matches!(&f.sig.body.stmts[0].kind, StmtKind::Try { silent: false, catch: Some(_), .. }));
        assert!(matches!(&f.sig.body.stmts[1].kind, StmtKind::Try { silent: true, catch: None, .. }));
    }

    #[test]
    fn typed_lambda_block_body_and_deref() {
        let e = expr("(index is number, data is map) => { \"index\" : index, \"data\" : data }");
        let ExprKind::Lambda { params, body, .. } = &e.kind else { panic!() };
        assert_eq!(params[0].ty.as_ref().unwrap().name, "number");
        let e = expr("(c is Context) returns boolean => { return true; }");
        let ExprKind::Lambda { returns: Some(r), .. } = &e.kind else { panic!() };
        assert_eq!(r.name, "boolean");
        assert!(matches!(**body, LambdaBody::Expr(_)));
        let e = expr("q => { const a = f(q); return a; }");
        let ExprKind::Lambda { body, .. } = &e.kind else { panic!() };
        assert!(matches!(**body, LambdaBody::Block(_)));
        let e = expr("x => { y = a ? b : c; }");
        let ExprKind::Lambda { body, .. } = &e.kind else { panic!() };
        assert!(matches!(**body, LambdaBody::Block(_)));
        assert!(matches!(expr("counter[]").kind, ExprKind::Deref(_)));
        assert!(matches!(expr("counter[] = 1").kind, ExprKind::Assign { .. }));
        let m = module("function f(v) precondition @size(v) == 3; { return v; } function g() { for (e in xs) {} } predicate p(a, b) precondition a.unit == b.unit; { a < b; }");
        let ItemKind::Function(f) = &m.items[0].kind else { panic!() };
        assert_eq!(f.sig.precondition.as_ref().unwrap().stmts.len(), 1);
        let ItemKind::Function(g) = &m.items[1].kind else { panic!() };
        assert!(matches!(&g.sig.body.stmts[0].kind, StmtKind::ForIn { declared: false, .. }));
        let ItemKind::Predicate(p) = &m.items[2].kind else { panic!() };
        assert!(p.precondition.is_some());
    }

    #[test]
    fn switch_and_new() {
        assert!(matches!(expr("switch (k) { A.X : 0, A.Y : 1 }").kind, ExprKind::Switch { .. }));
        assert!(matches!(expr("new box({})").kind, ExprKind::New(_)));
    }

    #[test]
    fn feature_definition() {
        let src = r#"
FeatureScript 2960;
import(path : "onshape/std/geometry.fs", version : "2960.0");

/** Doc for extrude. */
annotation { "Feature Type Name" : "Extrude" }
export const extrude = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Entities", "Filter" : EntityType.FACE && ConstructionObject.NO }
        definition.entities is Query;
        isLength(definition.depth, LENGTH_BOUNDS);
    }
    {
        opExtrude(context, id + "extrude", { "entities" : definition.entities });
    });

export enum Kind { annotation { "Name" : "A" } A, B }
export type Foo typecheck canBeFoo;
export operator+(a is Foo, b is Foo) returns Foo { return a; }
export predicate canBeFoo(value) { value is map; for (var k, v in value) v is number; }
"#;
        let m = module(src);
        assert_eq!(m.header.as_ref().unwrap().version, Version::Number(2960));
        assert_eq!(m.items.len(), 6);
        let it = &m.items[1];
        assert!(it.export);
        assert_eq!(it.doc.as_deref(), Some(" Doc for extrude. "));
        assert!(it.annotation.is_some());
        let ItemKind::Const(v) = &it.kind else { panic!() };
        let ExprKind::Call { args, .. } = &v.init.as_ref().unwrap().kind else { panic!() };
        let ExprKind::Function(sig) = &args[0].kind else { panic!() };
        let pre = sig.precondition.as_ref().unwrap();
        assert!(pre.stmts[0].annotation.is_some());
        assert!(matches!(&pre.stmts[0].kind, StmtKind::Expr(e) if matches!(e.kind, ExprKind::Is { .. })));
        let ItemKind::Import(i) = &m.items[0].kind else { panic!() };
        assert_eq!(i.path(), Some("onshape/std/geometry.fs"));
        let ItemKind::Enum(e) = &m.items[2].kind else { panic!() };
        assert!(e.members[0].annotation.is_some());
        assert_eq!(e.members[1].name.name, "B");
        let ItemKind::Operator(o) = &m.items[4].kind else { panic!() };
        assert_eq!(o.op, "+");
    }

    #[test]
    fn for_forms() {
        let m = module("function f() { for (var i = 0; i < n; i += 1) {} for (var x in xs) g(x); for (var k, v in m) {} for (;;) break; }");
        let ItemKind::Function(f) = &m.items[0].kind else { panic!() };
        assert!(matches!(&f.sig.body.stmts[0].kind, StmtKind::For { init: Some(_), .. }));
        assert!(matches!(&f.sig.body.stmts[1].kind, StmtKind::ForIn { key: None, declared: true, .. }));
        assert!(matches!(&f.sig.body.stmts[2].kind, StmtKind::ForIn { key: Some(_), .. }));
        assert!(matches!(&f.sig.body.stmts[3].kind, StmtKind::For { init: None, cond: None, step: None, .. }));
    }

    #[test]
    fn error_message_has_position() {
        let e = parse_module("function f() { var x = ; }").unwrap_err();
        assert!(e.message.contains("expected expression"));
        assert_eq!(e.span.start, 23);
    }

    #[test]
    fn json_roundtrip() {
        let m = module("FeatureScript ✨; export const X = 1 * meter;");
        let json = serde_json::to_string(&m).unwrap();
        let back: Module = serde_json::from_str(&json).unwrap();
        assert_eq!(m, back);
    }
}
