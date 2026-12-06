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
//! | 12    | `^`                                    | right | Onshape 3132 (P13.04) |
//! | 13    | unary `-` `!`                          |       | Onshape 3132: tighter than `^` (P15.01), `-x is T` = `(-x) is T` (P14.07-08) |
//! | 14    | `.` `?.` `[]` `?[]` `()` `->`          | left  | Onshape 3132 (P15.08) |
//!
//! The official documentation publishes no precedence table; the levels above
//! were measured in Onshape Feature Studio (FeatureScript 3132), cases 13-15
//! in `onshape-cases/`. Internally the binary levels are numbered 1 (`??`)
//! to 10 (`^`).

use crate::ast::*;
use crate::error::{codes, ParseError, ParseResult, Severity, SyntaxDiagnostic};
use crate::lexer::Lexer;
use crate::span::Span;
use crate::token::{Keyword, Token, TokenKind};

/// Result of [`parse_module_recovering`]: a (possibly partial) tree plus every
/// diagnostic found, sorted by position.
#[derive(Debug, Clone)]
pub struct ParseOutput {
    pub module: Module,
    pub diagnostics: Vec<SyntaxDiagnostic>,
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
    let (tokens, mut diagnostics) = Lexer::new(src)
        .keep_doc_comments(true)
        .tokenize_with_diagnostics();
    let mut p = Parser::new(tokens);
    let module = p.module_recovering();
    diagnostics.extend(p.diags);
    diagnostics.sort_by_key(|d| (d.span.start, d.span.end));
    ParseOutput { module, diagnostics }
}

/// Parse a complete FeatureScript module. Fails with the first hard syntax
/// error; conformance diagnostics are ignored (use
/// [`parse_module_recovering`] to get them).
pub fn parse_module(src: &str) -> ParseResult<Module> {
    let out = parse_module_recovering(src);
    match out.diagnostics.iter().find(|d| d.is_hard_error()) {
        Some(d) => Err(d.to_parse_error()),
        None => Ok(out.module),
    }
}

/// Words listed as "Reserved for future use" on
/// https://cad.onshape.com/FsDoc/tokens.html (`switch` is handled separately
/// because it also has a parser rule).
const RESERVED_WORDS: &[&str] = &["assert", "case", "default", "do", "switch"];

/// Operators that may be overloaded, https://cad.onshape.com/FsDoc/top-level.html
/// ("FeatureScript supports overloading the following operators: + - * / % ^ <").
const OVERLOADABLE_OPERATORS: &[&str] = &["+", "-", "*", "/", "%", "^", "<"];

const MAX_DIAGNOSTICS: usize = 500;

/// Parse a single expression (useful for tests and REPL-style tools).
pub fn parse_expr(src: &str) -> ParseResult<Expr> {
    let tokens = Lexer::new(src).keep_doc_comments(false).tokenize()?;
    let mut p = Parser::new(tokens);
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
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        let mut p = Parser {
            tokens,
            pos: 0,
            pending_doc: None,
            diags: Vec::new(),
        };
        p.skip_docs();
        p
    }

    // ------------------------------------------------------------------
    // Token stream helpers
    // ------------------------------------------------------------------

    fn skip_docs(&mut self) {
        while let TokenKind::DocComment(text) = &self.tokens[self.pos].kind {
            self.pending_doc = Some(text.clone());
            self.pos += 1;
        }
    }

    fn take_doc(&mut self) -> Option<String> {
        self.pending_doc.take()
    }

    fn peek(&self) -> &TokenKind {
        &self.tokens[self.pos].kind
    }

    /// Peek `n` tokens ahead, skipping doc comments.
    fn peek_nth(&self, n: usize) -> &TokenKind {
        let mut i = self.pos;
        let mut remaining = n;
        loop {
            if let TokenKind::DocComment(_) = self.tokens[i].kind {
                i += 1;
                continue;
            }
            if remaining == 0 {
                return &self.tokens[i].kind;
            }
            remaining -= 1;
            if self.tokens[i].kind == TokenKind::Eof {
                return &self.tokens[i].kind;
            }
            i += 1;
        }
    }

    fn span(&self) -> Span {
        self.tokens[self.pos].span
    }

    fn prev_span(&self) -> Span {
        let mut i = self.pos;
        while i > 0 {
            i -= 1;
            if !matches!(self.tokens[i].kind, TokenKind::DocComment(_)) {
                return self.tokens[i].span;
            }
        }
        self.tokens[0].span
    }

    fn advance(&mut self) -> Token {
        let t = self.tokens[self.pos].clone();
        if t.kind != TokenKind::Eof {
            self.pos += 1;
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
        }
    }

    fn record_error(&mut self, e: ParseError) {
        // One hard error per position: avoids cascades after recovery.
        if self
            .diags
            .iter()
            .any(|d| d.is_hard_error() && d.span.start == e.span.start)
        {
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
            self.diag(
                codes::RESERVED_WORD,
                Severity::Error,
                span,
                format!("mismatched input '{name}' expecting ID"),
            );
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
            self.diag(
                codes::MISSING_HEADER,
                Severity::Error,
                Span::new(start.start, start.start),
                "Missing FeatureScript version",
            );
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
        let end = self.prev_span();
        Module {
            header,
            items,
            span: start.to(end),
        }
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
                matches!(self.peek_nth(1), TokenKind::ColonColon)
                    && matches!(self.peek_nth(2), TokenKind::Kw(K::Import))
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
                TokenKind::LParen
                | TokenKind::LBracket
                | TokenKind::LBrace
                | TokenKind::QuestionBracket => depth += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    depth = (depth - 1).max(0)
                }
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
                TokenKind::LParen
                | TokenKind::LBracket
                | TokenKind::LBrace
                | TokenKind::QuestionBracket => depth += 1,
                TokenKind::RParen | TokenKind::RBracket => {
                    if depth > 0 {
                        depth -= 1
                    }
                }
                TokenKind::RBrace => {
                    if depth == 0 {
                        if self.pos == start_pos {
                            self.advance();
                        }
                        return;
                    }
                    depth -= 1;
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
                let v = n
                    .parse::<f64>()
                    .map_err(|_| ParseError::new(start, "invalid version number"))?;
                Version::Number(v as u64)
            }
            TokenKind::Sparkle => {
                self.advance();
                Version::Sparkle
            }
            other => {
                return self.error(format!(
                    "expected version number after `FeatureScript`, found {other}"
                ))
            }
        };
        self.expect(&TokenKind::Semi)?;
        Ok(VersionHeader {
            version,
            span: start.to(self.prev_span()),
        })
    }

    fn item(&mut self) -> ParseResult<Item> {
        let doc = self.take_doc();
        let start = self.span();
        let annotation = if self.at_kw(Keyword::Annotation) {
            Some(self.annotation()?)
        } else {
            None
        };
        // A doc comment may also sit between the annotation and the declaration.
        let doc = self.take_doc().or(doc);
        let export = self.eat_kw(Keyword::Export);
        let kind = match self.peek() {
            TokenKind::Kw(Keyword::Import) => ItemKind::Import(self.import(None)?),
            // `Namespace::import(...)`, https://cad.onshape.com/FsDoc/imports.html
            TokenKind::Ident(_)
                if matches!(self.peek_nth(1), TokenKind::ColonColon)
                    && matches!(self.peek_nth(2), TokenKind::Kw(Keyword::Import)) =>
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
        Ok(Item {
            doc,
            annotation,
            export,
            kind,
            span: start.to(self.prev_span()),
        })
    }

    fn annotation(&mut self) -> ParseResult<Annotation> {
        let start = self.span();
        self.expect_kw(Keyword::Annotation)?;
        let entries = self.map_body()?;
        Ok(Annotation {
            entries,
            span: start.to(self.prev_span()),
        })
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
            args.push(NamedArg {
                name,
                value,
                span: a_start.to(self.prev_span()),
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen)?;
        self.expect(&TokenKind::Semi)?;
        Ok(Import {
            namespace,
            args,
            span: start.to(self.prev_span()),
        })
    }

    fn function_decl(&mut self) -> ParseResult<FunctionDecl> {
        let start = self.span();
        self.expect_kw(Keyword::Function)?;
        let name = self.expect_ident()?;
        let sig = self.function_sig()?;
        Ok(FunctionDecl {
            name,
            sig,
            span: start.to(self.prev_span()),
        })
    }

    /// `(params) [returns T] [precondition Block] Block`
    fn function_sig(&mut self) -> ParseResult<FunctionSig> {
        let start = self.span();
        let params = self.params()?;
        let returns = if self.eat_kw(Keyword::Returns) {
            Some(self.type_ref()?)
        } else {
            None
        };
        let precondition = if self.eat_kw(Keyword::Precondition) {
            Some(self.precondition_body()?)
        } else {
            None
        };
        let body = self.block()?;
        Ok(FunctionSig {
            params,
            returns,
            precondition,
            body,
            span: start.to(self.prev_span()),
        })
    }

    /// `precondition { ... }` or the brace-less `precondition expr;` form; the
    /// latter is wrapped in a single-statement block.
    fn precondition_body(&mut self) -> ParseResult<Block> {
        if self.at(&TokenKind::LBrace) {
            return self.block();
        }
        let stmt = self.stmt()?;
        let span = stmt.span;
        Ok(Block {
            stmts: vec![stmt],
            span,
        })
    }

    fn params(&mut self) -> ParseResult<Vec<Param>> {
        self.expect(&TokenKind::LParen)?;
        let mut params = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let start = self.span();
            let name = self.expect_ident()?;
            let ty = if self.eat_kw(Keyword::Is) {
                Some(self.type_ref()?)
            } else {
                None
            };
            params.push(Param {
                name,
                ty,
                span: start.to(self.prev_span()),
            });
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
            return Ok(TypeRef {
                name: format!("{name}::{}", inner.name),
                span: span.to(inner.span),
            });
        }
        Ok(TypeRef { name, span })
    }

    fn predicate_decl(&mut self) -> ParseResult<PredicateDecl> {
        let start = self.span();
        self.expect_kw(Keyword::Predicate)?;
        let name = self.expect_ident()?;
        let params = self.params()?;
        let precondition = if self.eat_kw(Keyword::Precondition) {
            Some(self.precondition_body()?)
        } else {
            None
        };
        let body = self.block()?;
        Ok(PredicateDecl {
            name,
            params,
            precondition,
            body,
            span: start.to(self.prev_span()),
        })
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
        Ok(OperatorDecl {
            op,
            sig,
            span: start.to(self.prev_span()),
        })
    }

    fn type_decl(&mut self) -> ParseResult<TypeDecl> {
        let start = self.span();
        self.expect_kw(Keyword::Type)?;
        let name = self.expect_ident()?;
        let typecheck = if self.eat_kw(Keyword::Typecheck) {
            Some(self.expect_ident()?)
        } else {
            None
        };
        self.expect(&TokenKind::Semi)?;
        Ok(TypeDecl {
            name,
            typecheck,
            span: start.to(self.prev_span()),
        })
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
            let annotation = if self.at_kw(Keyword::Annotation) {
                Some(self.annotation()?)
            } else {
                None
            };
            let doc = self.take_doc().or(doc);
            let name = self.expect_ident()?;
            members.push(EnumMember {
                doc,
                annotation,
                name,
                span: m_start.to(self.prev_span()),
            });
            let comma = self.span();
            if !self.eat(&TokenKind::Comma) {
                break;
            }
            if self.at(&TokenKind::RBrace) {
                self.diag(
                    codes::ENUM_TRAILING_COMMA,
                    Severity::Info,
                    comma,
                    "trailing comma is not allowed in an enum declaration",
                );
            }
        }
        self.expect(&TokenKind::RBrace)?;
        // Some files terminate the enum with `;`; the docs say it is not allowed.
        let semi = self.span();
        if self.eat(&TokenKind::Semi) {
            self.diag(
                codes::ENUM_TRAILING_SEMICOLON,
                Severity::Info,
                semi,
                "semicolon after an enum declaration is not allowed",
            );
        }
        Ok(EnumDecl {
            name,
            members,
            span: start.to(self.prev_span()),
        })
    }

    /// After `var` / `const` has been consumed: `name [is T] [= expr] ;`
    fn var_decl_rest(&mut self, start: Span, is_const: bool) -> ParseResult<VarDecl> {
        let name = self.expect_ident()?;
        let ty = if self.eat_kw(Keyword::Is) {
            Some(self.type_ref()?)
        } else {
            None
        };
        let init = if self.eat(&TokenKind::Eq) {
            Some(self.expr()?)
        } else {
            None
        };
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
                    format!(
                        "variable `{}` has a type constraint and must be initialized",
                        name.name
                    ),
                );
            }
        }
        Ok(VarDecl {
            name,
            ty,
            init,
            span: start.to(self.prev_span()),
        })
    }

    // ------------------------------------------------------------------
    // Statements
    // ------------------------------------------------------------------

    fn block(&mut self) -> ParseResult<Block> {
        let start = self.span();
        self.expect(&TokenKind::LBrace)?;
        let mut stmts = Vec::new();
        while !self.at(&TokenKind::RBrace) {
            if self.at(&TokenKind::Eof) {
                let e = ParseError::new(self.span(), "unexpected end of file inside block");
                self.record_error(e);
                return Ok(Block {
                    stmts,
                    span: start.to(self.prev_span()),
                });
            }
            if self.diags.len() >= MAX_DIAGNOSTICS {
                return self.error("too many errors");
            }
            let p0 = self.pos;
            match self.stmt() {
                Ok(s) => stmts.push(s),
                Err(e) => {
                    self.record_error(e);
                    self.sync_stmt(p0);
                }
            }
        }
        self.expect(&TokenKind::RBrace)?;
        Ok(Block {
            stmts,
            span: start.to(self.prev_span()),
        })
    }

    fn stmt(&mut self) -> ParseResult<Stmt> {
        let start = self.span();
        let annotation = if self.at_kw(Keyword::Annotation) {
            Some(self.annotation()?)
        } else {
            None
        };
        let kind = self.stmt_kind(start)?;
        Ok(Stmt {
            annotation,
            kind,
            span: start.to(self.prev_span()),
        })
    }

    fn boxed_stmt(&mut self) -> ParseResult<Box<Stmt>> {
        Ok(Box::new(self.stmt()?))
    }

    fn stmt_kind(&mut self, start: Span) -> ParseResult<StmtKind> {
        use Keyword as K;
        match self.peek() {
            TokenKind::LBrace => Ok(StmtKind::Block(self.block()?)),
            TokenKind::Semi => {
                self.advance();
                Ok(StmtKind::Empty)
            }
            TokenKind::Kw(K::Var) => {
                self.advance();
                Ok(StmtKind::Var(self.var_decl_rest(start, false)?))
            }
            TokenKind::Kw(K::Const) => {
                self.advance();
                Ok(StmtKind::Const(self.var_decl_rest(start, true)?))
            }
            TokenKind::Kw(K::If) => {
                self.advance();
                self.expect(&TokenKind::LParen)?;
                let cond = self.expr()?;
                self.expect(&TokenKind::RParen)?;
                let then = self.boxed_stmt()?;
                let else_ = if self.eat_kw(K::Else) {
                    Some(self.boxed_stmt()?)
                } else {
                    None
                };
                Ok(StmtKind::If { cond, then, else_ })
            }
            TokenKind::Kw(K::While) => {
                self.advance();
                self.expect(&TokenKind::LParen)?;
                let cond = self.expr()?;
                self.expect(&TokenKind::RParen)?;
                let body = self.boxed_stmt()?;
                Ok(StmtKind::While { cond, body })
            }
            TokenKind::Kw(K::For) => self.for_stmt(),
            TokenKind::Kw(K::Break) => {
                self.advance();
                self.expect(&TokenKind::Semi)?;
                Ok(StmtKind::Break)
            }
            TokenKind::Kw(K::Continue) => {
                self.advance();
                self.expect(&TokenKind::Semi)?;
                Ok(StmtKind::Continue)
            }
            TokenKind::Kw(K::Return) => {
                self.advance();
                let value = if self.at(&TokenKind::Semi) {
                    None
                } else {
                    Some(self.expr()?)
                };
                self.expect(&TokenKind::Semi)?;
                Ok(StmtKind::Return(value))
            }
            TokenKind::Kw(K::Throw) => {
                self.advance();
                // exceptions.html shows `throw;`, but Onshape 3132 rejects it
                // with "Expected expression after throw" (onshape-cases 19, 20;
                // GRAMMAR_AUDIT.md). Reported, then parsed as a rethrow.
                let value = if self.at(&TokenKind::Semi) {
                    let sp = self.span();
                    self.diag(
                        codes::THROW_WITHOUT_VALUE,
                        Severity::Error,
                        sp,
                        "Expected expression after throw",
                    );
                    None
                } else {
                    Some(self.expr()?)
                };
                self.expect(&TokenKind::Semi)?;
                Ok(StmtKind::Throw(value))
            }
            // `try { ... }` / `try silent { ... }` are statements; `try(expr)`
            // and `try silent(expr)` are expressions and fall through.
            TokenKind::Kw(K::Try) if self.try_is_statement() => {
                self.advance();
                let silent = self.eat_kw(K::Silent);
                let body = self.block()?;
                let catch = if self.at_kw(K::Catch) {
                    let c_start = self.span();
                    self.advance();
                    let param = if self.eat(&TokenKind::LParen) {
                        let p = self.expect_ident()?;
                        self.expect(&TokenKind::RParen)?;
                        Some(p)
                    } else {
                        None
                    };
                    let body = self.block()?;
                    Some(CatchClause {
                        param,
                        body,
                        span: c_start.to(self.prev_span()),
                    })
                } else {
                    None
                };
                Ok(StmtKind::Try {
                    silent,
                    body,
                    catch,
                })
            }
            _ => {
                let e = self.expr()?;
                self.expect(&TokenKind::Semi)?;
                Ok(StmtKind::Expr(e))
            }
        }
    }

    fn try_is_statement(&self) -> bool {
        match self.peek_nth(1) {
            TokenKind::LBrace => true,
            TokenKind::Kw(Keyword::Silent) => matches!(self.peek_nth(2), TokenKind::LBrace),
            _ => false,
        }
    }

    fn for_stmt(&mut self) -> ParseResult<StmtKind> {
        self.expect_kw(Keyword::For)?;
        self.expect(&TokenKind::LParen)?;
        let init_start = self.span();

        // for-in: `var name in`, `var key, value in`, and (rarely) `name in`.
        let declared = self.at_kw(Keyword::Var) || self.at_kw(Keyword::Const);
        let off = usize::from(declared);
        let is_for_in = match self.peek_nth(off + 1) {
            TokenKind::Kw(Keyword::In) => true,
            TokenKind::Comma => matches!(self.peek_nth(off + 3), TokenKind::Kw(Keyword::In)),
            _ => false,
        } && self.at_ident_nth(off);
        if is_for_in {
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
            let iter = self.expr()?;
            self.expect(&TokenKind::RParen)?;
            let body = self.boxed_stmt()?;
            return Ok(StmtKind::ForIn {
                declared,
                key,
                value,
                iter,
                body,
            });
        }

        // C-style.
        let init = if self.at(&TokenKind::Semi) {
            self.advance();
            None
        } else if self.at_kw(Keyword::Var) || self.at_kw(Keyword::Const) {
            let is_const = self.at_kw(Keyword::Const);
            self.advance();
            Some(ForInit::Var(self.var_decl_rest(init_start, is_const)?)) // consumes the `;`
        } else {
            let e = self.expr()?;
            self.expect(&TokenKind::Semi)?;
            Some(ForInit::Expr(e))
        };
        let cond = if self.at(&TokenKind::Semi) {
            None
        } else {
            Some(self.expr()?)
        };
        self.expect(&TokenKind::Semi)?;
        let step = if self.at(&TokenKind::RParen) {
            None
        } else {
            Some(self.expr()?)
        };
        self.expect(&TokenKind::RParen)?;
        let body = self.boxed_stmt()?;
        Ok(StmtKind::For {
            init,
            cond,
            step,
            body,
        })
    }

    // ------------------------------------------------------------------
    // Expressions
    // ------------------------------------------------------------------

    pub fn expr(&mut self) -> ParseResult<Expr> {
        self.assignment()
    }

    fn mk(&self, start: Span, kind: ExprKind) -> Expr {
        Expr {
            kind,
            span: start.to(self.prev_span()),
        }
    }

    fn assignment(&mut self) -> ParseResult<Expr> {
        let start = self.span();
        let lhs = self.ternary()?;
        use TokenKind::*;
        let op = match self.peek() {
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
            _ => return Ok(lhs),
        };
        if !is_assignable(&lhs) {
            return self.error("invalid assignment target");
        }
        if lhs_has_paren(&lhs) {
            // Onshape 3132: "no viable alternative at input '(m).x ='"
            // (onshape-cases 22 [C]).
            let text = crate::print::print_expr(&lhs);
            self.diag(
                codes::PAREN_ASSIGN_TARGET,
                Severity::Error,
                lhs.span,
                format!("no viable alternative at input '{text} ='"),
            );
        }
        self.advance();
        let value = self.assignment()?;
        Ok(self.mk(
            start,
            ExprKind::Assign {
                op,
                target: Box::new(lhs),
                value: Box::new(value),
            },
        ))
    }

    fn ternary(&mut self) -> ParseResult<Expr> {
        let start = self.span();
        let cond = self.binary(0)?;
        if self.eat(&TokenKind::Question) {
            let then = self.assignment()?;
            self.expect(&TokenKind::Colon)?;
            let else_ = self.assignment()?;
            return Ok(self.mk(
                start,
                ExprKind::Ternary {
                    cond: Box::new(cond),
                    then: Box::new(then),
                    else_: Box::new(else_),
                },
            ));
        }
        Ok(cond)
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
    fn binary(&mut self, min_level: u8) -> ParseResult<Expr> {
        let start = self.span();
        let mut lhs = self.unary()?;
        while let Some((level, op)) = self.binary_op() {
            if level < min_level {
                break;
            }
            self.advance();
            match op {
                BinOrType::Is => {
                    let ty = self.type_ref()?;
                    lhs = self.mk(
                        start,
                        ExprKind::Is {
                            expr: Box::new(lhs),
                            ty,
                        },
                    );
                }
                BinOrType::As => {
                    let ty = self.type_ref()?;
                    lhs = self.mk(
                        start,
                        ExprKind::As {
                            expr: Box::new(lhs),
                            ty,
                        },
                    );
                }
                BinOrType::Bin(op) => {
                    // `^` is right-associative; everything else is left.
                    let next_min = if op == BinaryOp::Pow {
                        level
                    } else {
                        level + 1
                    };
                    let rhs = self.binary(next_min)?;
                    lhs = self.mk(
                        start,
                        ExprKind::Binary {
                            op,
                            lhs: Box::new(lhs),
                            rhs: Box::new(rhs),
                        },
                    );
                }
            }
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> ParseResult<Expr> {
        let start = self.span();
        let op = match self.peek() {
            TokenKind::Minus => Some(UnaryOp::Neg),
            TokenKind::Bang => Some(UnaryOp::Not),
            _ => None,
        };
        if let Some(op) = op {
            self.advance();
            let expr = self.unary()?;
            return Ok(self.mk(
                start,
                ExprKind::Unary {
                    op,
                    expr: Box::new(expr),
                },
            ));
        }
        self.postfix()
    }

    fn postfix(&mut self) -> ParseResult<Expr> {
        let start = self.span();
        let mut e = self.primary()?;
        loop {
            match self.peek() {
                TokenKind::Dot | TokenKind::QuestionDot => {
                    let safe = self.at(&TokenKind::QuestionDot);
                    self.advance();
                    let name = self.expect_member_name()?;
                    e = self.mk(
                        start,
                        ExprKind::Member {
                            object: Box::new(e),
                            name,
                            safe,
                        },
                    );
                }
                TokenKind::LBracket | TokenKind::QuestionBracket => {
                    // `?[` (no space) is safe navigation:
                    // https://cad.onshape.com/FsDoc/type-tags.html (section "Containers")
                    let safe = self.at(&TokenKind::QuestionBracket);
                    self.advance();
                    if self.eat(&TokenKind::RBracket) {
                        let inner = Box::new(e);
                        e = self.mk(
                            start,
                            if safe {
                                ExprKind::SafeDeref(inner)
                            } else {
                                ExprKind::Deref(inner)
                            },
                        );
                        continue;
                    }
                    let index = self.expr()?;
                    self.expect(&TokenKind::RBracket)?;
                    e = self.mk(
                        start,
                        ExprKind::Index {
                            object: Box::new(e),
                            index: Box::new(index),
                            safe,
                        },
                    );
                }
                TokenKind::LParen => {
                    let args = self.call_args()?;
                    e = self.mk(
                        start,
                        ExprKind::Call {
                            callee: Box::new(e),
                            args,
                        },
                    );
                }
                TokenKind::Arrow => {
                    self.advance();
                    // The right-hand side is a callee (identifier, possibly with
                    // member access) followed by an argument list.
                    let c_start = self.span();
                    let mut callee = self.primary()?;
                    while matches!(self.peek(), TokenKind::Dot) {
                        self.advance();
                        let name = self.expect_member_name()?;
                        callee = self.mk(
                            c_start,
                            ExprKind::Member {
                                object: Box::new(callee),
                                name,
                                safe: false,
                            },
                        );
                    }
                    if !self.at(&TokenKind::LParen) {
                        return self.error("expected call arguments after `->`");
                    }
                    let args = self.call_args()?;
                    let call = self.mk(
                        c_start,
                        ExprKind::Call {
                            callee: Box::new(callee),
                            args,
                        },
                    );
                    e = self.mk(
                        start,
                        ExprKind::Pipe {
                            receiver: Box::new(e),
                            call: Box::new(call),
                        },
                    );
                }
                // Postfix `++` / `--`: absent from tokens.html, but Onshape 3132
                // accepts `y++;` silently and lists '++' / '--' among expected
                // tokens after an operand (onshape-cases 21 [M], 23). Desugared
                // to `y += 1` / `y -= 1` (runtime semantics unverified).
                TokenKind::PlusPlus | TokenKind::MinusMinus => {
                    let inc = self.at(&TokenKind::PlusPlus);
                    let op_start = self.span();
                    self.advance();
                    let sym = if inc { "++" } else { "--" };
                    if !is_assignable(&e) {
                        // Onshape reports only the token that follows (`2--2`:
                        // "extraneous input '2' expecting SEMI"), so the
                        // operator itself is skipped without a diagnostic.
                        continue;
                    }
                    self.diag(
                        codes::INCREMENT_OPERATOR,
                        Severity::Info,
                        op_start,
                        format!("`{sym}` is accepted by Onshape but not documented; `x {}= 1` is the documented form", &sym[..1]),
                    );
                    let one = self.mk(op_start, ExprKind::Number(1.0));
                    e = self.mk(
                        start,
                        ExprKind::Assign {
                            op: if inc { AssignOp::Add } else { AssignOp::Sub },
                            target: Box::new(e),
                            value: Box::new(one),
                        },
                    );
                }
                _ => break,
            }
        }
        Ok(e)
    }

    fn call_args(&mut self) -> ParseResult<Vec<Expr>> {
        self.expect(&TokenKind::LParen)?;
        let mut args = Vec::new();
        while !self.at(&TokenKind::RParen) {
            args.push(self.expr()?);
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen)?;
        Ok(args)
    }

    /// Does the token stream at `(` look like `(a, b is Type, c) =>`?
    fn at_paren_lambda(&self) -> bool {
        let mut i = 1;
        loop {
            match self.peek_nth(i) {
                TokenKind::RParen => {
                    return match self.peek_nth(i + 1) {
                        TokenKind::FatArrow => true,
                        TokenKind::Kw(Keyword::Returns) => {
                            matches!(self.peek_nth(i + 3), TokenKind::FatArrow)
                        }
                        _ => false,
                    }
                }
                k if Self::ident_text(k).is_some() => {
                    i += 1;
                    if matches!(self.peek_nth(i), TokenKind::Kw(Keyword::Is)) {
                        i += 2; // `is Type`
                    }
                    match self.peek_nth(i) {
                        TokenKind::Comma => i += 1,
                        TokenKind::RParen => {}
                        _ => return false,
                    }
                }
                _ => return false,
            }
        }
    }

    /// After `=>`: an expression, or a `{ ... }` block. A `{` is a block
    /// unless it reads as a map literal (`{}` or `{ key : value, ... }`).
    fn lambda_body(&mut self) -> ParseResult<LambdaBody> {
        if self.at(&TokenKind::LBrace) && !self.brace_is_map_literal() {
            return Ok(LambdaBody::Block(self.block()?));
        }
        Ok(LambdaBody::Expr(self.assignment()?))
    }

    /// Heuristic lookahead at a `{`: scan to the first top-level `:` (map)
    /// or `;` (block), ignoring `:` that pairs with a `?`.
    fn brace_is_map_literal(&self) -> bool {
        use TokenKind::*;
        match self.peek_nth(1) {
            RBrace => return true,
            Kw(k)
                if !k.is_soft()
                    && !matches!(
                        k,
                        Keyword::True
                            | Keyword::False
                            | Keyword::Undefined
                            | Keyword::Function
                            | Keyword::Try
                    ) =>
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
                LParen | LBracket | LBrace => depth += 1,
                RParen | RBracket | RBrace => {
                    if depth == 0 {
                        return false;
                    }
                    depth -= 1;
                }
                Question if depth == 0 => open_ternaries += 1,
                Colon if depth == 0 => {
                    if open_ternaries > 0 {
                        open_ternaries -= 1;
                    } else {
                        return true;
                    }
                }
                Semi if depth == 0 => return false,
                Eq | PlusEq | MinusEq | StarEq | SlashEq | PercentEq | CaretEq | TildeEq
                | PipePipeEq | AmpAmpEq | QuestionQuestionEq
                    if depth == 0 =>
                {
                    return false
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn primary(&mut self) -> ParseResult<Expr> {
        let start = self.span();
        use Keyword as K;
        let tok = self.peek().clone();
        match tok {
            TokenKind::Number(text) => {
                self.advance();
                let v = text
                    .parse::<f64>()
                    .map_err(|_| ParseError::new(start, format!("invalid number `{text}`")))?;
                Ok(self.mk(start, ExprKind::Number(v)))
            }
            TokenKind::Str(s) => {
                self.advance();
                Ok(self.mk(start, ExprKind::Str(s)))
            }
            TokenKind::Kw(K::True) => {
                self.advance();
                Ok(self.mk(start, ExprKind::Bool(true)))
            }
            TokenKind::Kw(K::False) => {
                self.advance();
                Ok(self.mk(start, ExprKind::Bool(false)))
            }
            TokenKind::Kw(K::Undefined) => {
                self.advance();
                Ok(self.mk(start, ExprKind::Undefined))
            }
            // `inf` is a keyword literal: https://cad.onshape.com/FsDoc/tokens.html
            TokenKind::Kw(K::Inf) => {
                self.advance();
                Ok(self.mk(start, ExprKind::Number(f64::INFINITY)))
            }
            TokenKind::LParen => {
                if self.at_paren_lambda() {
                    let params = self.params()?;
                    let returns = if self.eat_kw(Keyword::Returns) {
                        Some(self.type_ref()?)
                    } else {
                        None
                    };
                    self.expect(&TokenKind::FatArrow)?;
                    let body = self.lambda_body()?;
                    return Ok(self.mk(
                        start,
                        ExprKind::Lambda {
                            params,
                            returns,
                            body: Box::new(body),
                        },
                    ));
                }
                self.advance();
                let inner = self.expr()?;
                self.expect(&TokenKind::RParen)?;
                Ok(self.mk(start, ExprKind::Paren(Box::new(inner))))
            }
            TokenKind::LBracket => {
                self.advance();
                let mut items = Vec::new();
                while !self.at(&TokenKind::RBracket) {
                    items.push(self.expr()?);
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RBracket)?;
                Ok(self.mk(start, ExprKind::Array(items)))
            }
            TokenKind::LBrace => {
                let entries = self.map_body()?;
                Ok(self.mk(start, ExprKind::Map(entries)))
            }
            TokenKind::Kw(K::Function) => {
                self.advance();
                let sig = self.function_sig()?;
                Ok(self.mk(start, ExprKind::Function(sig)))
            }
            TokenKind::Kw(K::Try) => {
                self.advance();
                let silent = self.eat_kw(K::Silent);
                self.expect(&TokenKind::LParen)?;
                let expr = self.expr()?;
                self.expect(&TokenKind::RParen)?;
                Ok(self.mk(
                    start,
                    ExprKind::Try {
                        silent,
                        expr: Box::new(expr),
                    },
                ))
            }
            TokenKind::Kw(K::Switch) if matches!(self.peek_nth(1), TokenKind::LParen) => {
                self.diag(
                    codes::SWITCH_EXPRESSION,
                    Severity::Info,
                    start,
                    "`switch` is listed as reserved for future use; its `switch (x) { ... }` form is undocumented (Onshape 3132 accepts and evaluates it)",
                );
                self.advance();
                self.expect(&TokenKind::LParen)?;
                let scrutinee = self.expr()?;
                self.expect(&TokenKind::RParen)?;
                let cases = self.map_body()?;
                Ok(self.mk(
                    start,
                    ExprKind::Switch {
                        scrutinee: Box::new(scrutinee),
                        cases,
                    },
                ))
            }
            TokenKind::Kw(K::New) if self.at_ident_nth(1) => {
                self.advance();
                let inner = self.postfix()?;
                let is_box = matches!(&inner.kind, ExprKind::Call { callee, args }
                    if args.len() == 1 && matches!(&callee.kind, ExprKind::Ident(n) if n == "box"));
                if !is_box {
                    // Onshape 3132: "mismatched input 'map' expecting 'box'"
                    // (onshape-cases 22 [E]).
                    let got = match &inner.kind {
                        ExprKind::Call { callee, .. } => match &callee.kind {
                            ExprKind::Ident(n) => n.clone(),
                            _ => "(".into(),
                        },
                        ExprKind::Ident(n) => n.clone(),
                        _ => "(".into(),
                    };
                    self.diag(
                        codes::NEW_NON_BOX,
                        Severity::Error,
                        inner.span,
                        format!("mismatched input '{got}' expecting 'box'"),
                    );
                }
                Ok(self.mk(start, ExprKind::New(Box::new(inner))))
            }
            k if Self::ident_text(&k).is_some() => {
                let name = self.expect_ident()?;
                if self.at(&TokenKind::ColonColon) {
                    // `NS::name`, https://cad.onshape.com/FsDoc/imports.html
                    self.advance();
                    let inner = self.expect_ident()?;
                    return Ok(self.mk(
                        start,
                        ExprKind::Qualified {
                            namespace: name,
                            name: inner,
                        },
                    ));
                }
                if self.eat(&TokenKind::FatArrow) {
                    let param = Param {
                        span: name.span,
                        name,
                        ty: None,
                    };
                    let body = self.lambda_body()?;
                    return Ok(self.mk(
                        start,
                        ExprKind::Lambda {
                            params: vec![param],
                            returns: None,
                            body: Box::new(body),
                        },
                    ));
                }
                if name.name.starts_with('@') && !self.at(&TokenKind::LParen) {
                    // Onshape 3132: `@x;` -> "mismatched input ';' expecting '('"
                    // (onshape-cases 42 [D]): `@` names are only called.
                    let next = self.token_text();
                    let sp = self.span();
                    self.diag(
                        codes::BUILTIN_WITHOUT_CALL,
                        Severity::Error,
                        sp,
                        format!("mismatched input '{next}' expecting '('"),
                    );
                }
                Ok(self.mk(start, ExprKind::Ident(name.name)))
            }
            other => self.error(format!("expected expression, found {other}")),
        }
    }

    fn at_ident_nth(&self, n: usize) -> bool {
        Self::ident_text(self.peek_nth(n)).is_some()
    }

    /// `{ key : value, ... }` — shared by map literals, annotations and switch.
    fn map_body(&mut self) -> ParseResult<Vec<MapEntry>> {
        self.expect(&TokenKind::LBrace)?;
        let mut entries = Vec::new();
        while !self.at(&TokenKind::RBrace) {
            let start = self.span();
            let key = self.expr()?;
            self.expect(&TokenKind::Colon)?;
            let value = self.expr()?;
            entries.push(MapEntry {
                key,
                value,
                span: start.to(self.prev_span()),
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBrace)?;
        Ok(entries)
    }
}

enum BinOrType {
    Bin(BinaryOp),
    Is,
    As,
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
        ExprKind::Ident(_)
        | ExprKind::Member { .. }
        | ExprKind::Index { .. }
        | ExprKind::Deref(_)
        | ExprKind::SafeDeref(_) => true,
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
            ExprKind::Unary { op, expr } => format!(
                "{}{}",
                if *op == UnaryOp::Neg { "-" } else { "!" },
                grouped(expr)
            ),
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
        for src in [
            r#"("a" ~ "b") == "ab""#,
            "(1 ?? 2) || true",
            "2 * (3 is number)",
            "(-2) ^ 2",
            "-(2 ^ 2)",
            "(a ~ b) == c",
            "(x == y) ~ z",
        ] {
            let e = expr(src);
            let printed = crate::print::print_expr(&e);
            assert_eq!(grouped(&expr(&printed)), grouped(&e), "{src} -> {printed}");
        }
    }

    #[test]
    fn precedence_arith() {
        let e = expr("1 + 2 * 3 ^ 2 ^ 2");
        // (1 + (2 * (3 ^ (2 ^ 2))))
        let ExprKind::Binary {
            op: BinaryOp::Add,
            rhs,
            ..
        } = &e.kind
        else {
            panic!()
        };
        let ExprKind::Binary {
            op: BinaryOp::Mul,
            rhs,
            ..
        } = &rhs.kind
        else {
            panic!()
        };
        let ExprKind::Binary {
            op: BinaryOp::Pow,
            rhs,
            ..
        } = &rhs.kind
        else {
            panic!()
        };
        assert!(matches!(
            rhs.kind,
            ExprKind::Binary {
                op: BinaryOp::Pow,
                ..
            }
        ));
    }

    #[test]
    fn is_and_as_bind_tighter_than_arithmetic() {
        let e = expr("value is map && x is undefined");
        let ExprKind::Binary {
            op: BinaryOp::And,
            lhs,
            rhs,
        } = &e.kind
        else {
            panic!()
        };
        assert!(matches!(lhs.kind, ExprKind::Is { .. }));
        let ExprKind::Is { ty, .. } = &rhs.kind else {
            panic!()
        };
        assert_eq!(ty.name, "undefined");
        // (parameter as Vector) * meter
        let e = expr("parameter as Vector * meter");
        let ExprKind::Binary {
            op: BinaryOp::Mul,
            lhs,
            ..
        } = &e.kind
        else {
            panic!()
        };
        assert!(matches!(lhs.kind, ExprKind::As { .. }));
        // !(x is boolean) is what people write; unparenthesised `!x is boolean` is `(!x) is boolean`.
        assert!(matches!(expr("!x is boolean").kind, ExprKind::Is { .. }));
        assert!(matches!(
            expr("x ||= y").kind,
            ExprKind::Assign {
                op: AssignOp::Or,
                ..
            }
        ));
    }

    #[test]
    fn pipe_desugars() {
        let e = expr("ALL_BODIES -> qBodyType(BodyType.SOLID) -> qFilter(x)");
        let d = e.desugar_pipe();
        let ExprKind::Call { callee, args } = &d.kind else {
            panic!()
        };
        assert!(matches!(&callee.kind, ExprKind::Ident(n) if n == "qFilter"));
        assert_eq!(args.len(), 2);
        assert!(matches!(args[0].kind, ExprKind::Pipe { .. }));
    }

    #[test]
    fn lambdas() {
        assert!(matches!(expr("x => x + 1").kind, ExprKind::Lambda { .. }));
        let ExprKind::Lambda { params, .. } =
            expr("(soFar, next) => soFar->mergeMaps([next], true)").kind
        else {
            panic!()
        };
        assert_eq!(params.len(), 2);
        // Parenthesised expression is not a lambda.
        assert!(matches!(expr("(a) + 1").kind, ExprKind::Binary { .. }));
    }

    #[test]
    fn try_expr_and_stmt() {
        assert!(matches!(
            expr("try silent(f(x))").kind,
            ExprKind::Try { silent: true, .. }
        ));
        let m = module("function f() { try { g(); } catch (e) { throw e; } try silent { h(); } }");
        let ItemKind::Function(f) = &m.items[0].kind else {
            panic!()
        };
        assert!(matches!(
            &f.sig.body.stmts[0].kind,
            StmtKind::Try {
                silent: false,
                catch: Some(_),
                ..
            }
        ));
        assert!(matches!(
            &f.sig.body.stmts[1].kind,
            StmtKind::Try {
                silent: true,
                catch: None,
                ..
            }
        ));
    }

    #[test]
    fn typed_lambda_block_body_and_deref() {
        let e = expr("(index is number, data is map) => { \"index\" : index, \"data\" : data }");
        let ExprKind::Lambda { params, body, .. } = &e.kind else {
            panic!()
        };
        assert_eq!(params[0].ty.as_ref().unwrap().name, "number");
        let e = expr("(c is Context) returns boolean => { return true; }");
        let ExprKind::Lambda {
            returns: Some(r), ..
        } = &e.kind
        else {
            panic!()
        };
        assert_eq!(r.name, "boolean");
        assert!(matches!(**body, LambdaBody::Expr(_)));
        let e = expr("q => { const a = f(q); return a; }");
        let ExprKind::Lambda { body, .. } = &e.kind else {
            panic!()
        };
        assert!(matches!(**body, LambdaBody::Block(_)));
        let e = expr("x => { y = a ? b : c; }");
        let ExprKind::Lambda { body, .. } = &e.kind else {
            panic!()
        };
        assert!(matches!(**body, LambdaBody::Block(_)));
        assert!(matches!(expr("counter[]").kind, ExprKind::Deref(_)));
        assert!(matches!(
            expr("counter[] = 1").kind,
            ExprKind::Assign { .. }
        ));
        let m = module("function f(v) precondition @size(v) == 3; { return v; } function g() { for (e in xs) {} } predicate p(a, b) precondition a.unit == b.unit; { a < b; }");
        let ItemKind::Function(f) = &m.items[0].kind else {
            panic!()
        };
        assert_eq!(f.sig.precondition.as_ref().unwrap().stmts.len(), 1);
        let ItemKind::Function(g) = &m.items[1].kind else {
            panic!()
        };
        assert!(matches!(
            &g.sig.body.stmts[0].kind,
            StmtKind::ForIn {
                declared: false,
                ..
            }
        ));
        let ItemKind::Predicate(p) = &m.items[2].kind else {
            panic!()
        };
        assert!(p.precondition.is_some());
    }

    #[test]
    fn switch_and_new() {
        assert!(matches!(
            expr("switch (k) { A.X : 0, A.Y : 1 }").kind,
            ExprKind::Switch { .. }
        ));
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
        let ItemKind::Const(v) = &it.kind else {
            panic!()
        };
        let ExprKind::Call { args, .. } = &v.init.as_ref().unwrap().kind else {
            panic!()
        };
        let ExprKind::Function(sig) = &args[0].kind else {
            panic!()
        };
        let pre = sig.precondition.as_ref().unwrap();
        assert!(pre.stmts[0].annotation.is_some());
        assert!(
            matches!(&pre.stmts[0].kind, StmtKind::Expr(e) if matches!(e.kind, ExprKind::Is { .. }))
        );
        let ItemKind::Import(i) = &m.items[0].kind else {
            panic!()
        };
        assert_eq!(i.path(), Some("onshape/std/geometry.fs"));
        let ItemKind::Enum(e) = &m.items[2].kind else {
            panic!()
        };
        assert!(e.members[0].annotation.is_some());
        assert_eq!(e.members[1].name.name, "B");
        let ItemKind::Operator(o) = &m.items[4].kind else {
            panic!()
        };
        assert_eq!(o.op, "+");
    }

    #[test]
    fn for_forms() {
        let m = module(
            "function f() { for (var i = 0; i < n; i += 1) {} for (var x in xs) g(x); for (var k, v in m) {} for (;;) break; }",
        );
        let ItemKind::Function(f) = &m.items[0].kind else {
            panic!()
        };
        assert!(matches!(
            &f.sig.body.stmts[0].kind,
            StmtKind::For {
                init: Some(ForInit::Var(_)),
                ..
            }
        ));
        assert!(matches!(
            &f.sig.body.stmts[1].kind,
            StmtKind::ForIn {
                key: None,
                declared: true,
                ..
            }
        ));
        assert!(matches!(
            &f.sig.body.stmts[2].kind,
            StmtKind::ForIn { key: Some(_), .. }
        ));
        assert!(matches!(
            &f.sig.body.stmts[3].kind,
            StmtKind::For {
                init: None,
                cond: None,
                step: None,
                ..
            }
        ));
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
