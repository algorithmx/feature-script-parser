//! Hand-written lexer for FeatureScript.
//!
//! The lexer works on bytes (FeatureScript source is UTF-8; the only
//! non-ASCII token that matters is the `✨` version placeholder, and
//! arbitrary UTF-8 is allowed inside strings and comments).

use crate::error::{codes, ParseError, ParseResult, Severity, SyntaxDiagnostic};
use crate::span::Span;
use crate::token::{Keyword, Token, TokenKind};

/// Cap on the diagnostics one lex keeps, mirroring the parser's
/// `MAX_DIAGNOSTICS` (parser.rs). Without it a pathological file (e.g. one
/// string literal full of undocumented escapes) yields one diagnostic per
/// problem, unboundedly.
///
/// A file that has more problems than this is *truncated*: the parser says so
/// (`ParseOutput::truncated`), so that a short list of findings is not read as
/// the whole truth.
pub const MAX_DIAGNOSTICS: usize = 500;

/// Bad-escape messages embed the offending string token, like Onshape 3132.
/// Embedding a whole literal once per escape is quadratic in the literal's
/// length, so above this (generous) threshold only an excerpt is embedded;
/// ordinary literals keep Onshape's exact wording byte-for-byte.
const LIT_EXCERPT_THRESHOLD: usize = 256;

/// How much of a long literal a bad-escape message embeds.
const LIT_EXCERPT_CHARS: usize = 64;

pub struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    keep_doc_comments: bool,
    diags: Vec<SyntaxDiagnostic>,
    bad_escapes: Vec<(usize, usize)>,
    /// Whether a diagnostic was dropped because of [`MAX_DIAGNOSTICS`]: the
    /// file has more problems than the cap allows, and the caller has to say so.
    truncated: bool,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Lexer { src, bytes: src.as_bytes(), pos: 0, keep_doc_comments: true, diags: Vec::new(), bad_escapes: Vec::new(), truncated: false }
    }

    /// Whether `/** ... */` comments are emitted as [`TokenKind::DocComment`]
    /// tokens (default) or dropped like ordinary comments.
    pub fn keep_doc_comments(mut self, keep: bool) -> Self {
        self.keep_doc_comments = keep;
        self
    }

    /// Tokenize the whole input. The last token is always `Eof`. Fails on the
    /// first hard lexical error; conformance warnings are dropped.
    pub fn tokenize(self) -> ParseResult<Vec<Token>> {
        let (tokens, diags) = self.tokenize_with_diagnostics();
        match diags.iter().find(|d| d.is_hard_error()) {
            Some(d) => Err(d.to_parse_error()),
            None => Ok(tokens),
        }
    }

    /// Tokenize the whole input, recovering from lexical errors (the bad
    /// character / literal is skipped) so that every problem in the file is
    /// reported. The last token is always `Eof`.
    pub fn tokenize_with_diagnostics(self) -> (Vec<Token>, Vec<SyntaxDiagnostic>) {
        let (tokens, diags, _) = self.tokenize_full();
        (tokens, diags)
    }

    /// [`Lexer::tokenize_with_diagnostics`], and whether a diagnostic was
    /// dropped because the file has more problems than [`MAX_DIAGNOSTICS`].
    pub fn tokenize_full(mut self) -> (Vec<Token>, Vec<SyntaxDiagnostic>, bool) {
        let mut out = Vec::with_capacity(self.src.len() / 4);
        // A byte order mark at the start of the file is not a character of the
        // program: it is the encoding's own marker, and a file written by a
        // tool that adds one would otherwise be reported as a non-ASCII
        // character outside a literal. The position moves past it, so every
        // offset still refers to the text as it was read.
        if self.src.starts_with('\u{feff}') {
            self.pos = '\u{feff}'.len_utf8();
        }
        loop {
            let start = self.pos;
            match self.next_token() {
                Ok(tok) => {
                    let eof = tok.kind == TokenKind::Eof;
                    out.push(tok);
                    if eof {
                        break;
                    }
                }
                Err(e) => {
                    let non_ascii = e.message.starts_with("Character '") && e.message.contains("only US-ASCII");
                    if self.diags.len() < MAX_DIAGNOSTICS {
                        self.diags.push(SyntaxDiagnostic::new(
                            if non_ascii { codes::NON_ASCII } else { codes::SYNTAX_ERROR },
                            Severity::Error,
                            e.span,
                            e.message,
                        ));
                    } else {
                        self.truncated = true;
                    }
                    // Guarantee progress, then skip the rest of a malformed word.
                    if self.pos <= start {
                        let ch = self.src[start..].chars().next().map_or(1, |c| c.len_utf8());
                        self.pos = start.saturating_add(ch);
                    }
                    while self.peek().is_ascii_alphanumeric() || self.peek() == b'_' {
                        self.pos = self.pos.saturating_add(1);
                    }
                }
            }
        }
        (out, self.diags, self.truncated)
    }

    fn diag(&mut self, code: &'static str, severity: Severity, start: usize, end: usize, msg: impl Into<String>) {
        if self.diags.len() < MAX_DIAGNOSTICS {
            self.diags.push(SyntaxDiagnostic::new(
                code,
                severity,
                Span::new(u32::try_from(start).unwrap_or(u32::MAX), u32::try_from(end).unwrap_or(u32::MAX)),
                msg,
            ));
        } else {
            self.truncated = true;
        }
    }

    fn peek(&self) -> u8 {
        self.bytes.get(self.pos).copied().unwrap_or(0)
    }

    /// The character a high surrogate and the low surrogate behind it name, if
    /// the text has one: `\uD83D\uDE00` is one character, as in JavaScript.
    /// The low surrogate is consumed when it is there.
    fn low_surrogate(&mut self, high: u32) -> Option<u32> {
        if !(0xD800..=0xDBFF).contains(&high) {
            return None;
        }
        let rest = self.src.get(self.pos..)?;
        let hex = rest.strip_prefix("\\u")?;
        let low = u32::from_str_radix(hex.get(0..4)?, 16).ok()?;
        if !(0xDC00..=0xDFFF).contains(&low) {
            return None;
        }
        // The escape behind it: `\uXXXX` is six characters.
        self.pos = self.pos.saturating_add(6);
        let high_part = high.saturating_sub(0xD800).saturating_mul(0x400);
        Some(0x10000u32.saturating_add(high_part).saturating_add(low.saturating_sub(0xDC00)))
    }

    /// The character at `pos`, or the replacement character when the text
    /// ends there (which the caller has ruled out).
    fn char_at(&self, pos: usize) -> char {
        self.src.get(pos..).and_then(|s| s.chars().next()).unwrap_or('\u{FFFD}')
    }

    fn peek_at(&self, n: usize) -> u8 {
        self.bytes.get(self.pos.saturating_add(n)).copied().unwrap_or(0)
    }

    fn span_from(&self, start: usize) -> Span {
        Span::new(u32::try_from(start).unwrap_or(u32::MAX), u32::try_from(self.pos).unwrap_or(u32::MAX))
    }

    fn err<T>(&self, start: usize, msg: impl Into<String>) -> ParseResult<T> {
        Err(ParseError::new(self.span_from(start), msg))
    }

    /// Skip whitespace and non-doc comments. Returns a doc comment token if
    /// one was encountered and doc comments are being kept.
    fn skip_trivia(&mut self) -> ParseResult<Option<Token>> {
        loop {
            match self.peek() {
                b' ' | b'\t' | b'\r' | b'\n' | 0x0c => self.pos = self.pos.saturating_add(1),
                b'/' if self.peek_at(1) == b'/' => {
                    while self.pos < self.bytes.len() && self.peek() != b'\n' {
                        self.pos = self.pos.saturating_add(1);
                    }
                }
                b'/' if self.peek_at(1) == b'*' => {
                    let start = self.pos;
                    // `/**/` is an empty block comment, not a doc comment.
                    let is_doc = self.peek_at(2) == b'*' && self.peek_at(3) != b'/';
                    self.pos = self.pos.saturating_add(2);
                    loop {
                        if self.pos >= self.bytes.len() {
                            return self.err(start, "unterminated block comment");
                        }
                        if self.peek() == b'*' && self.peek_at(1) == b'/' {
                            self.pos = self.pos.saturating_add(2);
                            break;
                        }
                        self.pos = self.pos.saturating_add(1);
                    }
                    if is_doc && self.keep_doc_comments {
                        let text = self.src.get(start.saturating_add(3)..self.pos.saturating_sub(2)).unwrap_or("");
                        return Ok(Some(Token { kind: TokenKind::DocComment(text.to_string()), span: self.span_from(start) }));
                    }
                }
                _ => return Ok(None),
            }
        }
    }

    fn next_token(&mut self) -> ParseResult<Token> {
        if let Some(doc) = self.skip_trivia()? {
            return Ok(doc);
        }
        let start = self.pos;
        if self.pos >= self.bytes.len() {
            return Ok(Token { kind: TokenKind::Eof, span: self.span_from(start) });
        }
        let c = self.peek();

        // Identifiers, keywords, @builtins.
        if c.is_ascii_alphabetic() || c == b'_' || c == b'@' {
            if c == b'@' {
                self.pos = self.pos.saturating_add(1);
                if !(self.peek().is_ascii_alphabetic() || self.peek() == b'_') {
                    return self.err(start, "expected identifier after `@`");
                }
            }
            while self.peek().is_ascii_alphanumeric() || self.peek() == b'_' {
                self.pos = self.pos.saturating_add(1);
            }
            let text = self.src.get(start..self.pos).unwrap_or("");
            let kind = if c == b'@' {
                TokenKind::Ident(text.to_string())
            } else {
                match Keyword::parse(text) {
                    Some(k) => TokenKind::Kw(k),
                    None => TokenKind::Ident(text.to_string()),
                }
            };
            return Ok(Token { kind, span: self.span_from(start) });
        }

        if c.is_ascii_digit() || (c == b'.' && self.peek_at(1).is_ascii_digit()) {
            return self.number(start);
        }

        if c == b'"' || c == b'\'' {
            return self.string(start, c);
        }

        // ✨ (U+2728) = E2 9C A8
        if c == 0xE2 && self.peek_at(1) == 0x9C && self.peek_at(2) == 0xA8 {
            self.pos = self.pos.saturating_add(3);
            // Onshape 3132 (onshape-cases 03): red "Character '✨' (\u2728) is not
            // a valid token (only US-ASCII allowed outside comments and strings)".
            self.diag(
                codes::VERSION_PLACEHOLDER,
                Severity::Error,
                start,
                self.pos,
                "Character '✨' (\\u2728) is not a valid token (only US-ASCII allowed outside comments and strings)",
            );
            return Ok(Token { kind: TokenKind::Sparkle, span: self.span_from(start) });
        }

        use TokenKind::*;
        let two = |a: u8, b: u8| -> bool { c == a && self.peek_at(1) == b };
        let three = |a: u8, b: u8, d: u8| -> bool { c == a && self.peek_at(1) == b && self.peek_at(2) == d };
        let (kind, len) = if three(b'|', b'|', b'=') {
            (PipePipeEq, 3)
        } else if three(b'&', b'&', b'=') {
            (AmpAmpEq, 3)
        } else if three(b'?', b'?', b'=') {
            (QuestionQuestionEq, 3)
        } else if two(b':', b':') {
            (ColonColon, 2)
        } else if two(b'?', b'[') {
            (QuestionBracket, 2)
        } else if two(b'?', b'.') {
            (QuestionDot, 2)
        } else if two(b'?', b'?') {
            (QuestionQuestion, 2)
        } else if two(b'-', b'>') {
            (Arrow, 2)
        } else if two(b'=', b'>') {
            (FatArrow, 2)
        } else if two(b'=', b'=') {
            (EqEq, 2)
        } else if two(b'!', b'=') {
            (BangEq, 2)
        } else if two(b'<', b'=') {
            (LtEq, 2)
        } else if two(b'>', b'=') {
            (GtEq, 2)
        } else if two(b'&', b'&') {
            (AmpAmp, 2)
        } else if two(b'|', b'|') {
            (PipePipe, 2)
        } else if two(b'+', b'+') {
            (PlusPlus, 2)
        } else if two(b'-', b'-') {
            (MinusMinus, 2)
        } else if two(b'+', b'=') {
            (PlusEq, 2)
        } else if two(b'-', b'=') {
            (MinusEq, 2)
        } else if two(b'*', b'=') {
            (StarEq, 2)
        } else if two(b'/', b'=') {
            (SlashEq, 2)
        } else if two(b'%', b'=') {
            (PercentEq, 2)
        } else if two(b'~', b'=') {
            (TildeEq, 2)
        } else if two(b'^', b'=') {
            (CaretEq, 2)
        } else {
            let k = match c {
                b'(' => LParen,
                b')' => RParen,
                b'{' => LBrace,
                b'}' => RBrace,
                b'[' => LBracket,
                b']' => RBracket,
                b',' => Comma,
                b';' => Semi,
                b':' => Colon,
                b'.' => Dot,
                b'?' => Question,
                b'+' => Plus,
                b'-' => Minus,
                b'*' => Star,
                b'/' => Slash,
                b'%' => Percent,
                b'^' => Caret,
                b'~' => Tilde,
                b'!' => Bang,
                b'=' => Eq,
                b'<' => Lt,
                b'>' => Gt,
                _ => {
                    let ch = self.char_at(start);
                    self.pos = self.pos.saturating_add(ch.len_utf8());
                    if !ch.is_ascii() {
                        // https://cad.onshape.com/FsDoc/tokens.html
                        return self.err(
                            start,
                            // Onshape 3132 wording (onshape-cases 03, 21 [J]).
                            format!(
                                "Character '{ch}' (\\u{:04x}) is not a valid token (only US-ASCII allowed outside comments and strings)",
                                u32::from(ch)
                            ),
                        );
                    }
                    return self.err(start, format!("unexpected character `{ch}`"));
                }
            };
            (k, 1)
        };
        self.pos = self.pos.saturating_add(len);
        Ok(Token { kind, span: self.span_from(start) })
    }

    fn number(&mut self, start: usize) -> ParseResult<Token> {
        // Integer part.
        while self.peek().is_ascii_digit() {
            self.pos = self.pos.saturating_add(1);
        }
        // Fraction: `1.5`, `1.`, `.5`. A `.` followed by an identifier char
        // is member access on a number (never seen in practice, but be safe).
        let next = self.peek_at(1);
        let exponent_follows = matches!(next, b'e' | b'E')
            && (self.peek_at(2).is_ascii_digit() || (matches!(self.peek_at(2), b'+' | b'-') && self.peek_at(3).is_ascii_digit()));
        if self.peek() == b'.' && (exponent_follows || !(next.is_ascii_alphabetic() || next == b'_')) {
            self.pos = self.pos.saturating_add(1);
            while self.peek().is_ascii_digit() {
                self.pos = self.pos.saturating_add(1);
            }
        }
        // Exponent.
        if matches!(self.peek(), b'e' | b'E') {
            let save = self.pos;
            self.pos = self.pos.saturating_add(1);
            if matches!(self.peek(), b'+' | b'-') {
                self.pos = self.pos.saturating_add(1);
            }
            if self.peek().is_ascii_digit() {
                while self.peek().is_ascii_digit() {
                    self.pos = self.pos.saturating_add(1);
                }
            } else {
                // Not an exponent after all (e.g. `2e` followed by nothing useful).
                self.pos = save;
            }
        }
        if self.peek().is_ascii_alphanumeric() || self.peek() == b'_' {
            return self.err(start, "invalid numeric literal");
        }
        let text = self.src.get(start..self.pos).unwrap_or("").to_string();
        Ok(Token { kind: TokenKind::Number(text), span: self.span_from(start) })
    }

    fn undocumented_escape(&mut self, at: usize, esc: &str) {
        self.bad_escapes.push((at, esc.len().min(2)));
    }

    /// Onshape 3132 rejects the whole string token when it contains an escape
    /// outside the documented set (onshape-cases 18): `String '"a\qb"'
    /// (\u0022) is not a valid token`. Reported once per escape, at the escape.
    fn flush_bad_escapes(&mut self, start: usize) {
        if self.bad_escapes.is_empty() {
            return;
        }
        let text = self.src.get(start..self.pos).unwrap_or("");
        // Embed the whole token like Onshape does, but only up to a generous
        // threshold: above it the excerpt keeps the message size bounded no
        // matter how many escapes or how long the literal (a literal of L
        // bytes with K escapes used to cost K x L bytes of diagnostics).
        let lit = if text.len() > LIT_EXCERPT_THRESHOLD {
            match text.char_indices().nth(LIT_EXCERPT_CHARS) {
                Some((i, _)) => format!("{}…", &text[..i]),
                None => text.to_string(),
            }
        } else {
            text.to_string()
        };
        let first = u32::from(text.chars().next().unwrap_or('"'));
        for (at, len) in std::mem::take(&mut self.bad_escapes) {
            if self.diags.len() >= MAX_DIAGNOSTICS {
                self.truncated = true;
                break;
            }
            self.diag(
                codes::UNDOCUMENTED_ESCAPE,
                Severity::Error,
                at,
                at.saturating_add(len),
                format!("String '{lit}' (\\u{first:04x}) is not a valid token"),
            );
        }
    }

    fn string(&mut self, start: usize, quote: u8) -> ParseResult<Token> {
        self.pos = self.pos.saturating_add(1);
        let mut out = String::new();
        loop {
            if self.pos >= self.bytes.len() {
                return self.err(start, "unterminated string literal");
            }
            let c = self.peek();
            if c == quote {
                self.pos = self.pos.saturating_add(1);
                break;
            }
            if c == b'\\' {
                self.pos = self.pos.saturating_add(1);
                let e = self.peek();
                self.pos = self.pos.saturating_add(1);
                match e {
                    b'b' => out.push('\u{8}'),
                    b'f' => out.push('\u{c}'),
                    b'n' => out.push('\n'),
                    b't' => out.push('\t'),
                    b'r' => out.push('\r'),
                    b'0' => {
                        self.undocumented_escape(self.pos.saturating_sub(2), "\\0");
                        out.push('\0')
                    }
                    // Not listed on tokens.html but needed for every regex;
                    // accepted (see docs/GRAMMAR_AUDIT.md, "unverified").
                    b'\\' => out.push('\\'),
                    // Either quote may be escaped inside either kind of string:
                    // Onshape 3132 accepts "\'" and '\"' silently (case 18 [D] [E]).
                    b'"' | b'\'' => out.push(char::from(e)),
                    b'/' => {
                        self.undocumented_escape(self.pos.saturating_sub(2), "\\/");
                        out.push('/')
                    }
                    b'u' => {
                        let hex_start = self.pos;
                        while self.pos < hex_start.saturating_add(4) && self.peek().is_ascii_hexdigit() {
                            self.pos = self.pos.saturating_add(1);
                        }
                        if self.pos != hex_start.saturating_add(4) {
                            return self.err(hex_start.saturating_sub(2), "invalid \\u escape");
                        }
                        let hex = self.src.get(hex_start..self.pos).unwrap_or("");
                        let code = u32::from_str_radix(hex, 16).unwrap_or(0);
                        // A high surrogate and the low surrogate behind it name
                        // one character (tokens.html: "\u followed by 4 hex
                        // characters, the same as in Java or JavaScript").
                        let code = match self.low_surrogate(code) {
                            Some(low) => low,
                            None => code,
                        };
                        out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                    }
                    0 => return self.err(start, "unterminated string literal"),
                    _ => {
                        // Unknown escape: keep it verbatim (FeatureScript regexes
                        // are written with `\\` so this rarely matters).
                        let esc = format!("\\{}", self.char_at(self.pos.saturating_sub(1)));
                        self.undocumented_escape(self.pos.saturating_sub(2), &esc);
                        out.push('\\');
                        let ch = self.char_at(self.pos.saturating_sub(1));
                        out.push(ch);
                        self.pos = self.pos.saturating_add(ch.len_utf8().saturating_sub(1));
                    }
                }
                continue;
            }
            // Copy one UTF-8 char.
            let ch = self.char_at(self.pos);
            out.push(ch);
            self.pos = self.pos.saturating_add(ch.len_utf8());
        }
        self.flush_bad_escapes(start);
        Ok(Token { kind: TokenKind::Str(out), span: self.span_from(start) })
    }
}

/// Convenience: tokenize a source string, dropping doc comments.
pub fn tokenize(src: &str) -> ParseResult<Vec<Token>> {
    Lexer::new(src).keep_doc_comments(false).tokenize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use TokenKind::*;

    fn kinds(src: &str) -> Vec<TokenKind> {
        tokenize(src).unwrap().into_iter().map(|t| t.kind).collect()
    }

    #[test]
    fn header_and_import() {
        let k = kinds("FeatureScript ✨; import(path : \"onshape/std/geometry.fs\", version : \"✨\");");
        assert_eq!(k[0], Kw(Keyword::FeatureScript));
        assert_eq!(k[1], Sparkle);
        assert_eq!(k[2], Semi);
        assert_eq!(k[3], Kw(Keyword::Import));
        assert_eq!(k[6], Colon);
        assert_eq!(k[7], Str("onshape/std/geometry.fs".into()));
        assert_eq!(k[11], Str("✨".into()));
    }

    #[test]
    fn a_surrogate_pair_is_one_character() {
        // tokens.html: "\u followed by 4 hex characters, the same as in Java
        // or JavaScript", where a pair of surrogates names one character.
        let k = kinds("\"\\uD83D\\uDE00\" \"\\u00E9\" \"\\uD83D\"");
        let strings: Vec<_> = k.iter().filter_map(|t| if let Str(s) = t { Some(s.as_str()) } else { None }).collect();
        assert_eq!(strings, ["\u{1F600}", "\u{E9}", "\u{FFFD}"]);
    }

    #[test]
    fn numbers() {
        let k = kinds("1 2.5 1e-8 0. 1.e5 .5 3E+2");
        let nums: Vec<_> = k.iter().filter_map(|t| if let Number(s) = t { Some(s.as_str()) } else { None }).collect();
        assert_eq!(nums, ["1", "2.5", "1e-8", "0.", "1.e5", ".5", "3E+2"]);
    }

    #[test]
    fn operators() {
        let k = kinds("a -> b => c ?. d ?? e ~= f ^ g != h <= i >= j && k || l += m ||= n &&= o ??= p");
        let ops: Vec<_> = k.iter().filter(|t| !matches!(t, Ident(_) | Eof)).cloned().collect();
        assert_eq!(
            ops,
            vec![
                Arrow,
                FatArrow,
                QuestionDot,
                QuestionQuestion,
                TildeEq,
                Caret,
                BangEq,
                LtEq,
                GtEq,
                AmpAmp,
                PipePipe,
                PlusEq,
                PipePipeEq,
                AmpAmpEq,
                QuestionQuestionEq
            ]
        );
    }

    #[test]
    fn strings_and_escapes() {
        let k = kinds(r#"'a' "b\"c" "re\\." "tab\t" "#);
        assert_eq!(k[0], Str("a".into()));
        assert_eq!(k[1], Str("b\"c".into()));
        assert_eq!(k[2], Str("re\\.".into()));
        assert_eq!(k[3], Str("tab\t".into()));
    }

    #[test]
    fn comments() {
        let toks = Lexer::new("/** doc */ x // line\n /* block */ y /**/ z").tokenize().unwrap();
        let k: Vec<_> = toks.into_iter().map(|t| t.kind).collect();
        assert_eq!(k, vec![DocComment(" doc ".into()), Ident("x".into()), Ident("y".into()), Ident("z".into()), Eof]);
    }

    #[test]
    fn builtins() {
        assert_eq!(kinds("@size(x)")[0], Ident("@size".into()));
    }

    #[test]
    fn errors_have_spans() {
        let e = tokenize("x = \"abc").unwrap_err();
        assert_eq!(e.span.start, 4);
        assert!(e.message.contains("unterminated"));
    }
}
