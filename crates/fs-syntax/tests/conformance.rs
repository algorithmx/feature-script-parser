// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Grammar additions and doc-conformance diagnostics (see docs/GRAMMAR_AUDIT.md).
//! Every case cites the official page it is derived from.

use fs_syntax::ast::*;
use fs_syntax::{codes, parse_module, parse_module_recovering, print_module, Severity};

fn codes_of(src: &str) -> Vec<&'static str> {
    parse_module_recovering(src).diagnostics.iter().map(|d| d.code).collect()
}

const H: &str = "FeatureScript 2960;\n";

#[test]
fn namespaced_import_and_reference() {
    // https://cad.onshape.com/FsDoc/imports.html
    let src = format!(
        "{H}MyData::import(path : \"abc\", version : \"def\");\nconst F = MyData::BLOB_DATA.csvData[0][0];\nconst T is MyData::Thing = 1;"
    );
    let m = parse_module(&src).unwrap();
    let ItemKind::Import(i) = &m.items[0].kind else { panic!() };
    assert_eq!(i.namespace.as_ref().unwrap().name, "MyData");
    let printed = print_module(&m);
    assert!(printed.contains("MyData::import("), "{printed}");
    assert!(printed.contains("MyData::BLOB_DATA"), "{printed}");
    assert_eq!(parse_module(&printed).unwrap().items.len(), 3);
}

#[test]
fn safe_navigation_index_and_box() {
    // https://cad.onshape.com/FsDoc/type-tags.html (section "Containers")
    let src = format!("{H}function f(x, b) {{ var c = x?[0]; var d = b?[]; return c; }}");
    let m = parse_module(&src).unwrap();
    let printed = print_module(&m);
    assert!(printed.contains("x?[0]") && printed.contains("b?[]"), "{printed}");
}

#[test]
fn bare_throw_and_inf() {
    // https://cad.onshape.com/FsDoc/exceptions.html , https://cad.onshape.com/FsDoc/tokens.html
    let src = format!("{H}function f() {{ var x = inf; throw; }}");
    let m = parse_module(&src).unwrap();
    let ItemKind::Function(f) = &m.items[0].kind else { panic!() };
    assert!(matches!(f.sig.body.stmts[1].kind, StmtKind::Throw(None)));
    let StmtKind::Var(v) = &f.sig.body.stmts[0].kind else { panic!() };
    assert!(matches!(v.init.as_ref().unwrap().kind, ExprKind::Number(n) if n.is_infinite()));
}

#[test]
fn enum_trailing_comma_and_semicolon() {
    // https://cad.onshape.com/FsDoc/type-tags.html (section "Enumerations")
    let c = codes_of(&format!("{H}enum E {{ A, B, }};"));
    assert!(c.contains(&codes::ENUM_TRAILING_COMMA));
    assert!(c.contains(&codes::ENUM_TRAILING_SEMICOLON));
    assert!(codes_of(&format!("{H}enum E {{ A, B }}")).is_empty());
}

#[test]
fn operator_overload_set() {
    // https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)
    let ok = codes_of(&format!("{H}operator+(a is Foo, b is Foo) {{ return a; }}"));
    assert!(ok.is_empty(), "{ok:?}");
    let bad = codes_of(&format!("{H}operator==(a is Foo, b is Foo) {{ return true; }}"));
    assert_eq!(bad, vec![codes::OPERATOR_NOT_OVERLOADABLE]);
}

#[test]
fn declarations_need_initializers() {
    // https://cad.onshape.com/FsDoc/variables.html (section "Type constraints") , syntax.html
    let c = codes_of(&format!("{H}function f() {{ var n is number; const k; var ok; }}"));
    assert_eq!(c, vec![codes::TYPED_VAR_WITHOUT_INIT, codes::CONST_WITHOUT_INIT]);
}

#[test]
fn parenthesized_assignment_target() {
    // https://cad.onshape.com/FsDoc/type-tags.html (Assignment and copying)
    let c = codes_of(&format!("{H}function f(x, z) {{ x.y = (z); (x).y = z; }}"));
    assert_eq!(c, vec![codes::PAREN_ASSIGN_TARGET]);
}

#[test]
fn reserved_words_and_increment() {
    // https://cad.onshape.com/FsDoc/tokens.html
    let c = codes_of(&format!("{H}function f(default) {{ var x = 1; x++; }}"));
    assert!(c.contains(&codes::RESERVED_WORD), "{c:?}");
    assert!(c.contains(&codes::INCREMENT_OPERATOR), "{c:?}");
}

#[test]
fn escapes() {
    // https://cad.onshape.com/FsDoc/tokens.html: b t n f r, \u, matching quote.
    assert!(codes_of(&format!("{H}const S = \"a\\bb\\f\\u263A\\\"\";")).is_empty());
    // Onshape 3132 (onshape-cases 18): \/ and \0 are rejected, the other
    // quote is accepted in either kind of string.
    let c = codes_of(&format!("{H}const S = \"a\\/b\\0\\'\";"));
    assert_eq!(c, vec![codes::UNDOCUMENTED_ESCAPE, codes::UNDOCUMENTED_ESCAPE]);
    let out = parse_module_recovering(&format!("{H}const S = \"a\\qb\";"));
    assert_eq!(out.diagnostics[0].message, r#"String '"a\qb"' (\u0022) is not a valid token"#);
    assert_eq!(out.diagnostics[0].severity, Severity::Error);
}

#[test]
fn non_ascii_outside_literals_is_reported_and_recovered() {
    let out = parse_module_recovering(&format!("{H}const é = 1;\nconst B = 2;"));
    assert!(out.diagnostics.iter().any(|d| d.code == codes::NON_ASCII));
}

#[test]
fn recovery_reports_multiple_errors() {
    let src = format!("{H}function f() {{\n  var a = ;\n  var b = 1;\n  b = = 2;\n  return b;\n}}\nconst X = ;\nconst Y = 3;\n");
    let out = parse_module_recovering(&src);
    let hard: Vec<_> = out.diagnostics.iter().filter(|d| d.is_hard_error()).collect();
    assert_eq!(hard.len(), 3, "{:#?}", out.diagnostics);
    // the parse kept going: f and Y survived
    let names: Vec<_> = out.module.items.iter().filter_map(|i| i.name()).collect();
    assert!(names.contains(&"f") && names.contains(&"Y"), "{names:?}");
    assert!(hard.iter().all(|d| d.severity == Severity::Error));
}

#[test]
fn missing_header_is_an_error() {
    // Onshape 3132: red "Missing FeatureScript version" (onshape-cases 24).
    let out = parse_module_recovering("const X = 1;");
    assert_eq!(out.diagnostics[0].code, codes::MISSING_HEADER);
    assert_eq!(out.diagnostics[0].severity, Severity::Error);
    assert_eq!(out.diagnostics[0].message, "Missing FeatureScript version");
}

/// Onshape 3132 parse-level behaviour (onshape-cases 19-22, 42).
#[test]
fn onshape_3132_parse_rules() {
    let c = codes_of(&format!("{H}function f() {{ throw; }}"));
    assert_eq!(c, vec![codes::THROW_WITHOUT_VALUE]);
    let c = codes_of(&format!("{H}function f() {{ return @internalThing; }}"));
    assert_eq!(c, vec![codes::BUILTIN_WITHOUT_CALL]);
    assert!(codes_of(&format!("{H}function f() {{ return @size([1]); }}")).is_empty());
    let c = codes_of(&format!("{H}function f() {{ var silent = 1; return silent; }}"));
    assert_eq!(c, vec![codes::RESERVED_WORD, codes::RESERVED_WORD]);
    let c = codes_of(&format!("{H}function f(m) {{ return m.case; }}"));
    assert_eq!(c, vec![codes::RESERVED_WORD]);
    // `y++;` is refused (check 52); `2--2` is a syntax error.
    let out = parse_module_recovering(&format!("{H}function f() {{ var y = 1; y++; y--; return y; }}"));
    assert!(out.diagnostics.iter().all(|d| d.code == codes::INCREMENT_OPERATOR && d.severity == Severity::Error), "{:?}", out.diagnostics);
    assert_eq!(out.diagnostics.len(), 2);
    let out = parse_module_recovering(&format!("{H}function f() {{ var y = 2--2; return y; }}"));
    assert!(out.diagnostics.iter().any(|d| d.is_hard_error()));
    let out = parse_module_recovering(&format!("{H}function f() {{ return new map(); }}"));
    assert_eq!(out.diagnostics[0].message, "mismatched input 'map' expecting 'box'");
    assert_eq!(out.diagnostics[0].severity, Severity::Error);
}

#[test]
fn a_byte_order_mark_is_not_a_character_of_the_program() {
    // A file written by a tool that adds a byte order mark would otherwise
    // be reported as a non-ASCII character outside a literal, and its header
    // as missing.
    let src = "\u{feff}FeatureScript 2960;\nexport const A = 1;\n";
    let out = parse_module_recovering(src);
    assert!(
        out.diagnostics.is_empty(),
        "a byte order mark is not an error: {:#?}",
        out.diagnostics.iter().map(|d| (&d.code, &d.message)).collect::<Vec<_>>()
    );
    assert!(parse_module(src).is_ok());
    // The offsets still refer to the text as it was read: the header is at
    // byte 3, not at byte 0.
    let m = parse_module(src).unwrap();
    assert_eq!(m.header.as_ref().map(|h| h.span.start), Some(3));
}

#[test]
fn a_carriage_return_is_whitespace() {
    // A file with Windows line endings is a normal file.
    let src = "FeatureScript 2960;\r\nexport const A = 1;\r\n";
    let out = parse_module_recovering(src);
    assert!(out.diagnostics.is_empty(), "{:#?}", out.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert!(parse_module(src).is_ok());
}
