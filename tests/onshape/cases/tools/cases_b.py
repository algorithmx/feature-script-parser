# -*- coding: utf-8 -*-
# Part B: precedence, lexical, syntax cases.
from cases_a import case, feat, PROBE_FN

def probe_feature(var, tname, probes):
    body = ""
    for label, expr, lin, alt in probes:
        body += '        probe("%s", function() { return %s; });\n' % (label, expr)
    return feat(var, tname, body)

PREC_ARITH = [
 ("P14.00", "1 + 1", "2", "(harness sanity: must be 2)"),
 ("P14.01", "2 + 3 * 4", "14", "20 (+ tighter than *)"),
 ("P14.02", "2 * 3 ^ 2", "18", "36 (* tighter than ^)"),
 ("P14.03", "2 ^ 3 * 2", "16", "64"),
 ("P14.04", "2 ^ 3 ^ 2", "512 (right assoc)", "64 (left assoc)"),
 ("P14.05", "10 - 4 - 3", "3", "9"),
 ("P14.06", "100 / 10 / 5", "2", "50"),
 ("P14.07", "7 % 4 * 2", "6", "7"),
 ("P14.08", "2 * 3 % 4", "2", "6"),
 ("P14.09", '"a" ~ 1 + 2', "a3", "THROWS (~ tighter than +)"),
 ("P14.10", '1 + 2 ~ "a"', "3a", "THROWS"),
 ("P14.11", '"x" ~ 2 * 3', "x6", "THROWS"),
 ("P14.12", '"a" ~ "b" == "ab"', "true", "afalse (== tighter than ~)"),
 ("P14.13", "1 + 2 < 4", "true", "THROWS (< tighter than +)"),
 ("P14.14", "1 < 2 == true", "true", "THROWS (== tighter than <)"),
 ("P14.15", "true == 1 < 2", "true", "THROWS"),
 ("P14.16", '2 * meter ~ ""', "2 meter (doc example, type-tags.html)", "THROWS (~ tighter than *)"),
]
PREC_LOGIC = [
 ("P15.01", "false && false || true", "true", "false (|| tighter than &&)"),
 ("P15.02", "true || false && false", "true", "false"),
 ("P15.03", "!false && false", "false", "true (! looser than &&)"),
 ("P15.04", "5 is number == true", "true (doc example form)", "THROWS"),
 ("P15.05", "2 * 3 is number", "THROWS (is tighter than *: 2 * (3 is number))", "true ((2*3) is number)"),
 ("P15.06", "1 + 2 is number", "THROWS", "true"),
 ("P15.07", "-2 is number", "true ((-2) is number)", "THROWS (-(2 is number))"),
 ("P15.08", "!true is boolean", "true ((!true) is boolean)", "false (!(true is boolean))"),
 ("P15.09", "1 ?? 2 + 3", "1 (?? looser than +)", "4"),
 ("P15.10", "1 ?? 2 == 1", "1 (?? looser than ==)", "true"),
 ("P15.11", "1 ?? 2 || true", "THROWS (?? same level as ||, left assoc: (1??2)||true)", "1 if ?? is looser than ||; THROWS if same/tighter"),
 ("P15.12", "false || undefined ?? true", "THROWS ((false||undefined) first)", "true if ?? is tighter than ||"),
 ("P15.13", "true ? 1 : 2 + 3", "1", "4"),
 ("P15.14", "true ? 1 : true ? 2 : 3", "1 (right assoc)", "THROWS (left assoc: (true?1:true)?2:3)"),
 ("P15.15", "true || false ? 1 : 2", "1", "true"),
]
PREC_UNARY = [
 ("P16.01", "-2 ^ 2", "4 (unary minus binds tighter than ^)", "-4 (math convention)"),
 ("P16.02", "-(2 ^ 2)", "-4 (control)", ""),
 ("P16.03", "(-2) ^ 2", "4 (control)", ""),
 ("P16.04", "-4 ^ 0.5", "NaN / THROWS (invalid numeric op) if unary tighter", "-2 if ^ tighter"),
 ("P16.05", "2 ^ -1", "0.5", "THROWS (parse error would be a compile error instead)"),
 ("P16.06", "2 - -2", "4", ""),
 ("P16.07", "-3 % 2", "1 (docs: sign of % result is sign of 2nd operand)", "-1 (if % binds tighter than unary minus)"),
 ("P16.08", "-[1, 2, 3]->size()", "-3 (-> postfix binds tighter)", "THROWS"),
]

case(slug="precedence-arith-concat", group="PREC", mode="R",
 q="Operator precedence/associativity: + - * / % ^ ~ == < (docs publish no table).",
 observe="Console lines 'PROBE P14.xx => value'. Record all verbatim. P14.00 must be 2 or the harness itself is broken (then also report the compile/runtime error).",
 doc="syntax.html (Expression types: binary operators) - no precedence table; type-tags.html examples",
 vs="none",
 code=PROBE_FN + "\n" + probe_feature("c14", "ZZ14 precedence arith", PREC_ARITH),
 tags={}, probes=PREC_ARITH, features=["ZZ14 precedence arith"])

case(slug="precedence-logic-is-as", group="PREC", mode="R",
 q="Operator precedence: && || ! ?: ?? and `is` vs arithmetic/unary.",
 observe="Console lines 'PROBE P15.xx => ...'. THROWS lines are meaningful (they select between interpretations); record the printed exception too.",
 doc="syntax.html; tokens.html (?? operator); type-tags.html (`E.A is E == true`)",
 vs="none",
 code=PROBE_FN + "\n" + probe_feature("c15", "ZZ15 precedence logic", PREC_LOGIC),
 tags={}, probes=PREC_LOGIC, features=["ZZ15 precedence logic"])

case(slug="precedence-unary-minus-pow", group="PREC", mode="R",
 q="Unary minus vs `^` (`-2 ^ 2`), unary minus vs `%`, unary minus vs postfix `->`.",
 observe="Console lines 'PROBE P16.xx => ...'.",
 doc="syntax.html (Unary operators; binary operators)",
 vs="none",
 code=PROBE_FN + "\n" + probe_feature("c16", "ZZ16 precedence unary", PREC_UNARY),
 tags={}, probes=PREC_UNARY, features=["ZZ16 precedence unary"])

# ------------------------------------------------------------ escapes
ESC_DOC = [
 ("17.tab", r'length("a\tb")', "3", ""),
 ("17.newline", r'length("a\nb")', "3", ""),
 ("17.bfr", r'length("\b\f\r")', "3", ""),
 ("17.u0041", r'"\u0041"', "A", ""),
 ("17.dq", r'length("say \"hi\"")', "8", ""),
 ("17.sq", r"'it\'s'", "it's", ""),
]
case(slug="escapes-documented", group="ESC", mode="R",
 q="Control: the documented string escapes (\\b \\t \\n \\f \\r \\uXXXX and the enclosing quote) are accepted and give the expected lengths.",
 observe="Static: any marker? Console 'PROBE 17.x'.",
 doc="tokens.html (string constants)",
 vs="none",
 code=PROBE_FN + "\n" + probe_feature("c17", "ZZ17 escapes documented", ESC_DOC),
 tags={}, probes=ESC_DOC, features=["ZZ17 escapes documented"])

ESC_BS = [
 ("18.len", r'length("a\\b")', "3 if `\\\\` is an escape for one backslash", "4 would mean two backslashes kept; compile error means unsupported"),
 ("18.value", r'"a\\b"', "a\\b (single backslash)", ""),
]
case(slug="escape-backslash", group="ESC", mode="R",
 q="Is the escape `\\\\` (two backslashes) accepted, and does it produce ONE backslash? (docs do not list it)",
 observe="Marker on [A]? Console 'PROBE 18.x'.",
 doc="tokens.html (only b t n f r, \\u, enclosing quote are listed)",
 vs="none",
 code=PROBE_FN + "\n" + feat("c18", "ZZ18 backslash escape", r'''        probe("18.len", function() { return length("a\\b"); });          // [A]
        probe("18.value", function() { return "a\\b"; });
'''),
 tags={"A": "linter: accepted silently (unverified)"}, probes=ESC_BS, features=["ZZ18 backslash escape"])

ESC_UN = [
 ("19.q", r'length("a\qb")', "linter: warning undocumented-escape; value unknown", ""),
]
case(slug="escapes-undocumented", group="ESC", mode="R",
 q="What happens with escapes outside the documented set: `\\q`, `\\0`, `\\/`, the other quote kind?",
 observe="Markers on [A]-[E] (note text). If the Feature Studio will not commit, report 'blocked' and skip Part B. Console 'PROBE 19.x' gives the string length (2 means backslash kept; 1 means escape resolved).",
 doc="tokens.html (string constants)",
 vs="none",
 code=PROBE_FN + "\n" + feat("c19", "ZZ19 escapes undocumented", r'''        probe("19.q", function() { return length("a\qb"); });            // [A]
        probe("19.zero", function() { return length("a\0b"); });         // [B]
        probe("19.slash", function() { return length("a\/b"); });        // [C]
        probe("19.sq-in-dq", function() { return length("it\'s"); });    // [D]
        probe("19.dq-in-sq", function() { return length('say \"x\"'); });// [E]
'''),
 tags={"A": "linter: undocumented-escape warning", "B": "linter: warning", "C": "linter: warning", "D": "linter: warning", "E": "linter: warning"},
 rt=[("19.q", "linter interpreter: not computed", "record the length (2 = backslash kept, 1 = escape resolved)"), ("19.zero", "", "record length"), ("19.slash", "", "record length"), ("19.sq-in-dq", "", "record length"), ("19.dq-in-sq", "", "record length")],
 features=["ZZ19 escapes undocumented"])

# ------------------------------------------------------------ throw;
case(slug="bare-throw-caught", group="THROW", mode="R",
 q="What value does a bare `throw;` raise (what does `catch (e)` receive)? What does a bare `throw;` inside a catch block rethrow?",
 observe="Console lines PROBE 20.x. Static marker on [A]?",
 doc="exceptions.html (throw; listed as valid)",
 vs="none",
 code=PROBE_FN + "\n" + feat("c20", "ZZ20 bare throw caught", r'''        try
        {
            throw;                                                  // [A]
        }
        catch (e)
        {
            println("PROBE 20.bare.isUndefined => " ~ (e == undefined));
            var t1 = try silent ("" ~ e);
            println("PROBE 20.bare.text => " ~ (t1 == undefined ? "<undefined>" : t1));
        }
        try
        {
            throw "msg";
        }
        catch (e)
        {
            println("PROBE 20.string => " ~ e);
        }
        try
        {
            try { throw "inner"; }
            catch (e1) { throw; }                                   // [B] bare throw inside catch
        }
        catch (e2)
        {
            println("PROBE 20.rethrow.isUndefined => " ~ (e2 == undefined));
            var t2 = try silent ("" ~ e2);
            println("PROBE 20.rethrow.text => " ~ (t2 == undefined ? "<undefined>" : t2));
        }
'''),
 tags={"A": "linter: none (grammar: valid). Linter interpreter throws undefined", "B": "linter: none. Value unknown (undefined vs the active exception)"},
 rt=[("20.bare.isUndefined", "true (linter interpreter)", "false"), ("20.bare.text", "'<undefined or...>' / blank", "record"),
     ("20.string", "msg", ""), ("20.rethrow.isUndefined", "true (linter interpreter)", "false => rethrows 'inner'"), ("20.rethrow.text", "", "'inner' if it rethrows the active exception")],
 features=["ZZ20 bare throw caught"])

case(slug="bare-throw-uncaught", group="THROW", mode="R",
 q="What does Onshape show when a feature body executes a bare `throw;` uncaught (feature status, notice text)? Compared with `throw \"custom message\";`.",
 observe="Insert BOTH features. For each: feature status (red/orange/ok), notice text verbatim.",
 doc="exceptions.html",
 vs="none",
 code=feat("c21a", "ZZ21a bare throw", "        throw;                                      // [A]\n") + "\n" +
      feat("c21b", "ZZ21b string throw", "        throw \"custom message\";                    // [B] control\n"),
 tags={"A": "linter: none", "B": "linter: none"},
 rt=[("c21a notice", "unknown", "record exact text / empty"), ("c21b notice", "custom message", "")],
 features=["ZZ21a bare throw", "ZZ21b string throw"])

# ------------------------------------------------------------ lexical / syntax
case(slug="lexical-errors", group="LEX", mode="S",
 q="Lexical rules: reserved-for-future-use words (assert case default do switch), keywords `inf`/`typeconvert` as names, `case` as member name, non-ASCII in an identifier, `++`/`--`.",
 observe="Marker on each line [A]-[O] (parse error or not, message).",
 doc="tokens.html (Tokens and Keywords; Reserved for future use; only comments/strings may be non-ASCII; ++ -- not supported)",
 vs="none",
 code=r'''
function r1() { var assert = 1; return assert; }              // [A]
function r2() { var case = 1; return case; }                  // [B]
function r3() { var default = 1; return default; }            // [C]
function r4() { var do = 1; return do; }                      // [D]
function r5() { var switch = 1; return switch; }              // [E]
function r6() { var m = { "a" : 1 }; return m.case; }         // [F] reserved word as .member
function r7() { var inf = 1; return inf; }                    // [G] keyword per docs
function r8() { var typeconvert = 1; return typeconvert; }    // [H] keyword per docs
function r9() { var silent = 1; return silent + 1; }          // [I] `silent` is not in the keyword list
// comment with é is fine                                      // [L] control (non-ASCII in comment)
const R10_STRING = "çà va é";                                  // [K] control (non-ASCII in string)
export const café = 1;                                         // [J] non-ASCII in identifier
function g1() { var y = 1; y++; return y; }                    // [M]
function g2() { var y = 2--2; return y; }                      // [N]
function g3() { var y = 2 - -2; return y; }                    // [O] control
''',
 tags={"A": "linter: reserved-word error", "B": "linter: error", "C": "linter: error", "D": "linter: error", "E": "linter: error",
       "F": "linter: reserved-word WARNING (member)", "G": "linter: syntax-error", "H": "linter: syntax-error", "I": "linter: none", "J": "linter: non-ascii-outside-literal error", "K": "none", "L": "none", "M": "linter: increment-operator error", "N": "linter: increment-operator error", "O": "none"})

case(slug="misc-syntax-errors", group="SYN", mode="S",
 q="Various documented-invalid statements: typed var without initializer, const without initializer, parenthesised assignment target, `new` of non-box, arrow with non-identifier callee, enum trailing comma / semicolon.",
 observe="Markers on [A]-[K].",
 doc="variables.html (type constraints); syntax.html; type-tags.html (Assignment and copying; Enumerations); variables.html (Box)",
 vs="none",
 code=r'''
function m1() { var n is number; return n; }                   // [A] typed var, no initializer
function m2() { const k; return k; }                           // [B] const, no initializer
function m3() { var m = {}; (m).x = 1; return m; }             // [C] parenthesised target
function m4() { var m = {}; m.x = 1; return m; }               // [D] control
function m5() { var n = new map(); return n; }                 // [E] new non-box
function m6() { var n = new box(1); return n[]; }              // [F] control
function m7(v) { return v->(println)(); }                      // [G] callee is not an identifier
function m8(v) { return v->println(); }                        // [H] control
enum M9A { X, Y, }                                             // [I] enum trailing comma
enum M9B { X, Y };                                             // [J] enum trailing semicolon
enum M9C { X, Y }                                              // [K] control
''',
 tags={"A": "linter: typed-var-without-initializer error", "B": "linter: const-without-initializer error",
       "C": "linter: parenthesized-assignment-target error", "D": "none", "E": "linter: new-non-box warning (unverified) + unknown-identifier",
       "F": "none", "G": "linter: pipe-callee-not-identifier error", "H": "none", "I": "linter: enum-trailing-comma error", "J": "linter: enum-trailing-semicolon error", "K": "none"})

case(slug="safe-index-spacing", group="SYN", mode="R",
 q="Does `c?[0]:1` (no spaces) lex as a safe index and fail, while `c ? [0] : 1` is a ternary?",
 observe="Markers on [A]/[B]. Part B only if it commits: console PROBE 27.x.",
 doc="type-tags.html / variables.html (safe navigation ?[ ])",
 vs="none",
 code=PROBE_FN + r'''
function s1(c is boolean) { return c ? [0] : 1; }              // [A] spaced ternary
function s2(c is boolean) { return c?[0]:1; }                  // [B] no spaces
''' + "\n" + feat("c27", "ZZ27 safe index spacing", r'''        probe("27.spaced", function() { return s1(true); });
        probe("27.nospace", function() { return s2(true); });
'''),
 tags={"A": "linter: none", "B": "linter: syntax-error (lexes ?[ as safe index)"},
 rt=[("27.spaced", "[0] printed as array", ""), ("27.nospace", "not reachable if compile error", "[0] if Onshape lexes it as ternary")],
 features=["ZZ27 safe index spacing"])

SAFE = [
 ("28.nullMember", "try silent (undefined?.x)", "", ""),
]
case(slug="no-header", group="HDR", mode="S", variant="noheader",
 q="Is a Feature Studio without the `FeatureScript <n>;` header (and without any import) accepted? HEADER VARIANT: replace the entire text with this file.",
 observe="Any marker, esp. on line 1? Does the studio work after deleting the header?",
 doc="tutorials/create-a-slot-feature.html (every example starts with the header)",
 vs="none",
 fixed_header="",
 code=r'''
export function c29() returns number { return 1; }             // [A] whole file has no header
''',
 tags={"A": "linter: missing-version-header info (unverified)"})

case(slug="top-level-forms", group="TOP", mode="S",
 q="Top-level forms: import without version, nonexistent std module, empty version string, top-level `var`, top-level constant holding a `box`.",
 observe="Markers on [A]-[F].",
 doc="top-level.html (Imports); imports.html (`export import(... version : \"\")` shown)",
 vs="VERSION-SENSITIVE for [B] only if a module named nosuchmodule were ever added (it won't).",
 code=r'''
import(path : "onshape/std/geometry.fs");                      // [A] no version
import(path : "onshape/std/nosuchmodule.fs", version : "VERSION.0");   // [B] unknown module
import(path : "onshape/std/units.fs", version : "");           // [C] empty version
var c32Var = 1;                                                // [D] top-level var
const C32_BOX = new box(1);                                    // [E] top-level box constant
const C32_OK = 1;                                              // [F] control
''',
 tags={"A": "linter: import-form error", "B": "linter: unknown-std-module warning", "C": "linter: none", "D": "linter: top-level-var error", "E": "linter: top-level-box error", "F": "none"})

case(slug="namespaced-import", group="TOP", mode="R",
 q="Namespaced import `NS::import(...)` and `NS::symbol` use; `export import`.",
 observe="Markers on [A]/[B]; console PROBE 34.x.",
 doc="imports.html (Any import can optionally be prefixed by a namespace)",
 vs="none",
 code=r'''
NS34::import(path : "onshape/std/common.fs", version : "VERSION.0");        // [A]
export import(path : "onshape/std/tool.fs", version : "VERSION.0");         // [B]

''' + PROBE_FN + "\n" + feat("c34", "ZZ34 namespaced import", r'''        probe("34.NS::inch", function() { return NS34::inch; });
        probe("34.NS::qNothing", function() { return NS34::qNothing(); });
'''),
 tags={"A": "linter: none", "B": "linter: none"},
 rt=[("34.NS::inch", "1 inch", ""), ("34.NS::qNothing", "a Query map (any printed form)", "THROWS => namespaced std symbol unsupported")],
 features=["ZZ34 namespaced import"])

case(slug="duplicate-declarations", group="TOP", mode="R",
 q="Duplicate top-level constant, duplicate enum member, two functions with identical signature, vs distinct overloads.",
 observe="Markers on [A]-[D]; Part B console (only if it commits).",
 doc="top-level.html (Overload resolution); duplicates not documented",
 vs="none",
 code=r'''
const C35_DUP = 1;
const C35_DUP = 2;                                             // [A] duplicate constant
enum C35E { A, B, A }                                          // [B] duplicate member
function c35same(x) { return 1; }
function c35same(x) { return 2; }                              // [C] identical signature
function c35over(x is number) { return 1; }
function c35over(x is string) { return 2; }                    // [D] control: distinct overload

''' + PROBE_FN + "\n" + feat("c35", "ZZ35 duplicates", r'''        probe("35.dupConst", function() { return C35_DUP; });
        probe("35.same", function() { return c35same(0); });
        probe("35.over.num", function() { return c35over(0); });
        probe("35.over.str", function() { return c35over("s"); });
'''),
 tags={"A": "linter: duplicate-top-level warning (unverified)", "B": "linter: duplicate-enum-member warning (unverified)", "C": "linter: ambiguous-overload warning", "D": "none"},
 rt=[("35.dupConst", "unknown (1 or 2 or THROWS)", ""), ("35.same", "unknown", ""), ("35.over.num", "1", ""), ("35.over.str", "2", "")],
 features=["ZZ35 duplicates"])

case(slug="scope-redeclare-usebefore", group="SCOPE", mode="R",
 q="Same-scope redeclaration (`var a` twice), use before declaration, assignment to const, unknown identifier, unused variable, unreachable statement: what does Onshape's analysis say and what happens at runtime?",
 observe="Markers on [A]-[F] (severity colour + text); console PROBE 36.x.",
 doc="variables.html (Variables and constants; Statement blocks); syntax.html",
 vs="none",
 code=r'''
function s1() { var a = 1; var a = 2; return a; }              // [A] redeclare
function s2() { println(b); var b = 5; return b; }             // [B] use before declaration
function s3() { const c = 3; c = 4; return c; }                // [C] assign to const
function s4() { var unused = 6; return 0; }                    // [D] unused variable
function s5() { return undefinedThing36; }                     // [E] unknown identifier
function s6() { return 1; println("never"); }                  // [F] unreachable code

''' + PROBE_FN + "\n" + feat("c36", "ZZ36 scope", r'''        probe("36.redeclare", function() { return s1(); });
        probe("36.useBefore", function() { return s2(); });
        probe("36.assignConst", function() { return s3(); });
        probe("36.unused", function() { return s4(); });
        probe("36.unknownIdent", function() { return s5(); });
        probe("36.unreachable", function() { return s6(); });
'''),
 tags={"A": "linter: redeclared-variable warning (unverified)", "B": "linter: use-before-declaration warning (unverified)",
       "C": "linter: assign-to-constant error", "D": "linter: unused-variable warning (convention)", "E": "linter: unknown-identifier error",
       "F": "linter: unreachable-code warning (convention)"},
 rt=[("36.redeclare", "2", "THROWS"), ("36.useBefore", "THROWS", ""), ("36.assignConst", "THROWS", ""), ("36.unused", "0", ""),
     ("36.unknownIdent", "THROWS", ""), ("36.unreachable", "1", "")],
 features=["ZZ36 scope"])

case(slug="operator-predicate-type-rules", group="STRUCT", mode="S",
 q="Operator overload rules, and predicate/type rules (name clash with a predicate; typecheck naming a non-predicate; type without typecheck). Operators: needs a custom type; `<` must return boolean; arity; non-overloadable operator `==`. (If Onshape accepts [A] it may alter `+` in this studio; re-paste the next case.)",
 observe="Markers on [A]-[I].",
 doc="top-level.html (Operator Overloads)",
 vs="none",
 code=r'''
export type C37Money typecheck isC37Money;
export predicate isC37Money(v) { v is map; }

export operator+(a is number, b is number) returns number     // [A] no custom type
{
    return a;
}

export operator<(a is C37Money, b is C37Money) returns number // [B] must return boolean
{
    return 1;
}

export operator*(a is C37Money) returns C37Money               // [C] unary * 
{
    return a;
}

export operator==(a is C37Money, b is C37Money) returns boolean   // [D] == not overloadable
{
    return true;
}

export operator-(a is C37Money) returns C37Money               // [E] control: unary minus
{
    return a;
}

export operator%(a is C37Money, b is number) returns C37Money  // [F] control
{
    return a;
}

export predicate c38same(x) { x is number; }                  // [G] predicate and function share the name c38same
export function c38same(x, y) { return x; }                    // [G] (the function)
function c38NotPred(v) { return true; }
export type C38Thing typecheck c38NotPred;                     // [H] typecheck must be a predicate
export type C38Untyped;                                        // [I] no typecheck
''',
 tags={"A": "linter: operator-needs-custom-type error", "B": "linter: operator-lt-returns-boolean error", "C": "linter: operator-arity error",
       "D": "linter: operator-not-overloadable error", "E": "none", "F": "none", "G": "linter: predicate-function-name-clash error", "H": "linter: typecheck-not-predicate error", "I": "linter: type-without-typecheck warning (unverified)"})

case(slug="statement-rules", group="STMT", mode="R",
 q="Statement rules: non-boolean `if`, no-effect expression statement, for-increment that is not call/assignment, unquoted map key equal to a variable, duplicate map keys, assignment used as a condition.",
 observe="Markers on [A]-[F]; console PROBE 39.x.",
 doc="syntax.html (Statement types); type-tags.html (Maps); variables.html (Map)",
 vs="none",
 code=r'''
function t1(x) { if (x) { return "taken"; } return "not taken"; }     // [A] x is a number at the call
function t2(x is number) { x + 1; return 1; }                         // [B] no-effect statement
function t3() { for (var i = 0; i < 3; i) { return "loop body"; } }   // [C] increment `i` is neither call nor assignment
function t4() { var one = 1; var m = { one : 5 }; return m; }         // [D] unquoted key equals a variable
function t5() { var m = { "k" : 2, "k" : 3 }; return m.k; }           // [E] duplicate key
function t6() { var b = false; if (b = true) { return "assigned"; } return "not"; }   // [F] assignment as condition

''' + PROBE_FN + "\n" + feat("c39", "ZZ39 statements", r'''        probe("39.ifNumber", function() { return t1(5); });
        probe("39.noEffect", function() { return t2(1); });
        probe("39.forIncrement", function() { return t3(); });
        probe("39.mapKeyShadow", function() { return t4(); });
        probe("39.dupKey", function() { return t5(); });
        probe("39.assignCond", function() { return t6(); });
'''),
 tags={"A": "linter: non-boolean-condition (only for literals; here no diagnostic)", "B": "linter: expression-statement-no-effect warning",
       "C": "linter: for-increment-form error", "D": "linter: map-key-shadows-variable warning", "E": "linter: duplicate-map-key warning (convention)",
       "F": "linter: assignment-in-expression warning (unverified)"},
 rt=[("39.ifNumber", "THROWS (no implicit boolean conversion, per docs)", ""), ("39.noEffect", "1", ""), ("39.forIncrement", "loop body", ""),
     ("39.mapKeyShadow", "a map; check whether the key is \"one\" or 1 (docs say it draws a complaint)", ""), ("39.dupKey", "3", "2 or THROWS"), ("39.assignCond", "assigned", "THROWS")],
 features=["ZZ39 statements"])

case(slug="call-arity-and-types", group="TYPES", mode="R",
 q="Call with too few / too many args and a wrong argument type: does analysis flag it, and what does runtime say?",
 observe="Markers on [A]-[D] (analysis may be silent); console PROBE 40.x.",
 doc="top-level.html (Overload resolution); library.html (opExtrude, qEverything)",
 vs="VERSION-SENSITIVE for [B]/[C]: std signatures of opExtrude/qEverything could have gained overloads by 3132.",
 code=r'''
function twoArgs(a, b) { return a + b; }
function typed(a is number) { return a; }

''' + PROBE_FN + "\n" + feat("c40", "ZZ40 call arity", r'''        probeCtx("40.twoArgs(1)", context, function(c) { return twoArgs(1); });                                  // [A]
        probeCtx("40.opExtrude(c,id)", context, function(c) { return opExtrude(c, makeId("x")); });              // [B]
        probeCtx("40.qEverything(4 args)", context, function(c) { return qEverything(EntityType.BODY, 1, 2, 3); });  // [C]
        probeCtx("40.typed(string)", context, function(c) { return typed("s"); });                               // [D]
        probeCtx("40.twoArgs(1,2)", context, function(c) { return twoArgs(1, 2); });                             // control
'''),
 tags={"A": "linter: call-arity error", "B": "linter: call-arity error", "C": "linter: call-arity error", "D": "linter: call-argument-type error"},
 rt=[("40.twoArgs(1)", "THROWS", ""), ("40.opExtrude(c,id)", "THROWS", ""), ("40.qEverything(4 args)", "THROWS", ""), ("40.typed(string)", "THROWS", ""), ("40.twoArgs(1,2)", "3", "")],
 features=["ZZ40 call arity"])

case(slug="return-types", group="TYPES", mode="R",
 q="`returns T` enforcement: returning the wrong type, `return;` from a `returns map` function, falling off the end of a `returns boolean` function.",
 observe="Markers [A]-[F]; console PROBE 41.x.",
 doc="top-level.html (Functions)",
 vs="none",
 code=r'''
function r1() returns number { return "x"; }                   // [A]
function r2() returns map { return; }                          // [B]
function r3(x) returns boolean { println(x); }                 // [C] no return statement
function r4(x is number) returns string { return x; }          // [D]
function r5(x is map) returns Vector { return x; }             // [E] untagged map as Vector
function r6() returns ValueWithUnits { return 1 * inch; }      // [F] control

''' + PROBE_FN + "\n" + feat("c41", "ZZ41 return types", r'''        probe("41.r1", function() { return r1(); });
        probe("41.r2", function() { return r2(); });
        probe("41.r3", function() { return r3(1); });
        probe("41.r4", function() { return r4(1); });
        probe("41.r5", function() { return r5({}); });
        probe("41.r6", function() { return r6(); });
'''),
 tags={"A": "linter: return-type-mismatch warning", "B": "linter: warning", "C": "linter: warning", "D": "linter: warning", "E": "linter: none", "F": "none"},
 rt=[("41.r1", "THROWS", ""), ("41.r2", "THROWS", ""), ("41.r3", "THROWS (also prints 1 first)", ""), ("41.r4", "THROWS", ""), ("41.r5", "returns {} or THROWS", ""), ("41.r6", "1 inch", "")],
 features=["ZZ41 return types"])

case(slug="enum-members", group="TYPES", mode="R",
 q="Unknown enum member of a user enum / std enum; string-to-enum conversion with an invalid string.",
 observe="Markers [A]-[C]; console PROBE 42.x.",
 doc="top-level.html (Enumeration declarations); type-tags.html (Enumerations); library.html#EntityType",
 vs="VERSION-SENSITIVE for [B] (EntityType members could change; none expected).",
 code=r'''
enum C42Color { RED, GREEN }

''' + PROBE_FN + "\n" + feat("c42", "ZZ42 enum members", r'''        probe("42.user.BLUE", function() { return C42Color.BLUE; });                 // [A]
        probe("42.EntityType.SURFACE", function() { return EntityType.SURFACE; });   // [B]
        probe("42.PURPLE as", function() { return "PURPLE" as C42Color; });          // [C]
        probe("42.RED as", function() { return "RED" as C42Color; });                // control
        probe("42.RED", function() { return C42Color.RED; });                        // control
'''),
 tags={"A": "linter: unknown-enum-member error", "B": "linter: unknown-enum-member error", "C": "linter: invalid-enum-cast error"},
 rt=[("42.user.BLUE", "THROWS (or undefined)", ""), ("42.EntityType.SURFACE", "THROWS (or undefined)", ""), ("42.PURPLE as", "THROWS", ""), ("42.RED as", "RED", ""), ("42.RED", "RED", "")],
 features=["ZZ42 enum members"])
