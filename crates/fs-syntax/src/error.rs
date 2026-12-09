//! Diagnostics.

use crate::span::{LineIndex, Span};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub span: Span,
    pub message: String,
}

impl ParseError {
    pub fn new(span: Span, message: impl Into<String>) -> Self {
        ParseError { span, message: message.into() }
    }

    /// Render as `file:line:col: message` with the offending source line and a caret.
    pub fn render(&self, file: &str, src: &str) -> String {
        let index = LineIndex::new(src);
        let lc = index.line_col(self.span.start);
        let line_text = src.lines().nth(line_index(lc.line)).unwrap_or("");
        let pad = column_index(lc.col);
        let caret_len = self.span.len().max(1).min(line_text.len().saturating_sub(pad).max(1));
        format!(
            "{file}:{lc}: error: {msg}\n  {line}\n  {pad}{caret}",
            msg = self.message,
            line = line_text,
            pad = " ".repeat(pad),
            caret = "^".repeat(caret_len),
        )
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}", self.message, self.span)
    }
}

impl std::error::Error for ParseError {}

pub type ParseResult<T> = Result<T, ParseError>;

/// The index of a 1-based line in a slice of lines.
fn line_index(line: u32) -> usize {
    usize::try_from(line.saturating_sub(1)).unwrap_or(usize::MAX)
}

/// The number of characters before a 1-based column.
fn column_index(col: u32) -> usize {
    usize::try_from(col.saturating_sub(1)).unwrap_or(0)
}

/// How serious a [`SyntaxDiagnostic`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

/// A diagnostic produced while lexing/parsing.
///
/// `code` is a stable rule id (see `docs/RULES.md`). Two kinds exist:
/// * hard syntax errors (`code == codes::SYNTAX_ERROR`): the text does not
///   match the grammar the parser implements; the parser recovered and kept
///   going so later errors are reported too;
/// * conformance diagnostics: the parser accepted the construct (so trees
///   for existing code stay intact) but the official documentation forbids
///   or does not describe it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxDiagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub span: Span,
    pub message: String,
}

impl SyntaxDiagnostic {
    pub fn new(code: &'static str, severity: Severity, span: Span, message: impl Into<String>) -> Self {
        SyntaxDiagnostic { code, severity, span, message: message.into() }
    }
    pub fn is_hard_error(&self) -> bool {
        self.code == codes::SYNTAX_ERROR || self.code == codes::NON_ASCII
    }
    pub fn to_parse_error(&self) -> ParseError {
        ParseError::new(self.span, self.message.clone())
    }

    /// Render as `file:line:col: error[code]: message`, with the source line
    /// and a caret under it. The code names the rule, so that the reader can
    /// look it up in `docs/RULES.md`.
    pub fn render(&self, file: &str, src: &str) -> String {
        let index = LineIndex::new(src);
        let lc = index.line_col(self.span.start);
        let line_text = src.lines().nth(line_index(lc.line)).unwrap_or("");
        let pad = column_index(lc.col);
        let caret_len = self.span.len().max(1).min(line_text.len().saturating_sub(pad).max(1));
        format!(
            "{file}:{lc}: {severity}[{code}]: {msg}\n  {line}\n  {pad}{caret}",
            severity = self.severity.as_str(),
            code = self.code,
            msg = self.message,
            line = line_text,
            pad = " ".repeat(pad),
            caret = "^".repeat(caret_len),
        )
    }
}

/// Stable codes for diagnostics raised by `fs-syntax`. Each is documented, with
/// the official Onshape page it is based on, in `docs/RULES.md`.
pub mod codes {
    /// Text does not parse. <https://cad.onshape.com/FsDoc/syntax.html>
    pub const SYNTAX_ERROR: &str = "syntax-error";
    /// Character outside 7-bit ASCII outside a comment/string.
    /// <https://cad.onshape.com/FsDoc/tokens.html> ("Characters other than 7 bit ASCII should only appear in comments or string constants")
    pub const NON_ASCII: &str = "non-ascii-outside-literal";
    /// `✨` version placeholder (a std-library-mirror artifact, not documented).
    pub const VERSION_PLACEHOLDER: &str = "version-placeholder";
    /// `++` / `--`. <https://cad.onshape.com/FsDoc/tokens.html> ("Pre- and post-increment and decrement operators (++ and --) are not supported")
    pub const INCREMENT_OPERATOR: &str = "increment-operator";
    /// String escape not in the documented set (b t n f r, \uXXXX, quote).
    /// <https://cad.onshape.com/FsDoc/tokens.html>
    pub const UNDOCUMENTED_ESCAPE: &str = "undocumented-escape";
    /// `assert` `case` `default` `do` `switch` used as names.
    /// <https://cad.onshape.com/FsDoc/tokens.html> ("Reserved for future use")
    pub const RESERVED_WORD: &str = "reserved-word";
    /// `switch (x) { ... }` expression: `switch` is "reserved for future use".
    /// <https://cad.onshape.com/FsDoc/tokens.html>
    pub const SWITCH_EXPRESSION: &str = "switch-expression";
    /// Trailing comma in an enum. <https://cad.onshape.com/FsDoc/type-tags.html> (section "Enumerations")
    pub const ENUM_TRAILING_COMMA: &str = "enum-trailing-comma";
    /// `;` after an enum. <https://cad.onshape.com/FsDoc/type-tags.html> (section "Enumerations")
    pub const ENUM_TRAILING_SEMICOLON: &str = "enum-trailing-semicolon";
    /// Overload of an operator outside `+ - * / % ^ <`.
    /// <https://cad.onshape.com/FsDoc/top-level.html> (Operator Overloads)
    pub const OPERATOR_NOT_OVERLOADABLE: &str = "operator-not-overloadable";
    /// `var x is T;` without initializer. <https://cad.onshape.com/FsDoc/variables.html> (section "Type constraints")
    pub const TYPED_VAR_WITHOUT_INIT: &str = "typed-var-without-initializer";
    /// `const x;` without initializer. <https://cad.onshape.com/FsDoc/syntax.html> (Statement types)
    pub const CONST_WITHOUT_INIT: &str = "const-without-initializer";
    /// `(x).y = z`. <https://cad.onshape.com/FsDoc/type-tags.html> ("Redundant parentheses are not allowed on the left hand side")
    pub const PAREN_ASSIGN_TARGET: &str = "parenthesized-assignment-target";
    /// `new X(...)` with X other than `box`. <https://cad.onshape.com/FsDoc/variables.html> (section "Box")
    pub const NEW_NON_BOX: &str = "new-non-box";
    /// Missing `FeatureScript <version>;` header (docs show it on every Feature Studio).
    pub const MISSING_HEADER: &str = "missing-version-header";
    /// `throw;` without a value. exceptions.html shows it, but Onshape 3132
    /// rejects it: "Expected expression after throw" (onshape-cases 19, 20).
    pub const THROW_WITHOUT_VALUE: &str = "throw-without-value";
    /// `@name` not followed by `(`. Onshape 3132: "mismatched input ';'
    /// expecting '('" (onshape-cases 42 \[D]); tokens.html reserves `@` names
    /// for runtime functions.
    pub const BUILTIN_WITHOUT_CALL: &str = "builtin-without-call";
}
