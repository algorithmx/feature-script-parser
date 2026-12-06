//! Registry of every diagnostic the toolchain can emit: id, default
//! severity, category, the official Onshape documentation page it is based
//! on, and how solid that basis is. `docs/RULES.md` is generated from this
//! table (`fscript rules --markdown`).

use fs_syntax::Severity;

/// How a rule is grounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// The cited official page states the rule (or the documented
    /// std-library schema implies it). Whether Onshape 3132 agrees is recorded
    /// separately in `ONSHAPE` (the evidence column of docs/RULES.md).
    DocDerived,
    /// The docs are silent, ambiguous or contradicted by Onshape; behaviour
    /// chosen here rests on the Onshape 3132 evidence (or, where none, is open).
    Unverified,
    /// A lint convention (likely bug / dead code), not a language rule.
    Convention,
    /// Derived from the loaded std library's source (exports, signatures,
    /// `@field` notes, precondition reads), used as runtime/index data only, not
    /// as a grammar reference. Per finding (`Finding::basis`), not per rule.
    StdSource,
}

impl Basis {
    pub fn as_str(self) -> &'static str {
        match self {
            Basis::DocDerived => "doc-derived",
            Basis::Unverified => "unverified",
            Basis::Convention => "convention",
            Basis::StdSource => "std-source",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RuleInfo {
    pub id: &'static str,
    pub severity: Severity,
    pub category: &'static str,
    pub basis: Basis,
    /// Official page (and section) the rule is based on.
    pub doc: &'static str,
    pub summary: &'static str,
}

macro_rules! r {
    ($id:expr, $sev:ident, $cat:expr, $basis:ident, $doc:expr, $sum:expr) => {
        RuleInfo { id: $id, severity: Severity::$sev, category: $cat, basis: Basis::$basis, doc: $doc, summary: $sum }
    };
}

pub const RULES: &[RuleInfo] = &[
    // ---- syntax (fs-syntax) ----
    r!("syntax-error", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html", "Text does not match the FeatureScript grammar (parser recovers and reports every error)."),
    r!("non-ascii-outside-literal", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords)", "Characters other than 7-bit ASCII may only appear in comments or string constants."),
    r!("increment-operator", Info, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords)", "`++` / `--`: tokens.html says they are not supported, but Onshape 3132 accepts `y++;` silently (desugared to `y += 1`; runtime semantics unverified)."),
    r!("undocumented-escape", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords)", "String escape outside the documented set (\\b \\t \\n \\f \\r \\uXXXX, \\\\, either quote): Onshape rejects the whole string token."),
    r!("reserved-word", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Reserved for future use)", "`assert` `case` `default` `do` `switch` used as a name (warning when used as a `.key`)."),
    r!("switch-expression", Info, "syntax", Unverified, "https://cad.onshape.com/FsDoc/tokens.html (Reserved for future use)", "`switch (x) { K : v, ... }` (expression and statement form): `switch` is listed as reserved for future use and the form is undocumented, but Onshape 3132 accepts and evaluates it."),
    r!("enum-trailing-comma", Info, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Enumerations)", "type-tags.html: \"trailing comma and semicolon are not allowed\" in enum declarations; Onshape 3132 accepts a trailing comma silently."),
    r!("enum-trailing-semicolon", Info, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Enumerations)", "type-tags.html: \"trailing comma and semicolon are not allowed\" in enum declarations; Onshape 3132 accepts `};` silently."),
    r!("operator-not-overloadable", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "Only + - * / % ^ < can be overloaded."),
    r!("typed-var-without-initializer", Info, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Type constraints)", "variables.html: a variable with a type constraint must be initialized; Onshape 3132 accepts `var n is number;` silently."),
    r!("const-without-initializer", Info, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "syntax.html: a constant requires an initial value; Onshape 3132 accepts `const k;` silently."),
    r!("parenthesized-assignment-target", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Assignment and copying)", "Redundant parentheses are not allowed on the left-hand side: `(x).y = z`."),
    r!("new-non-box", Error, "syntax", Unverified, "https://cad.onshape.com/FsDoc/variables.html (Box)", "Only `new box(value)` exists: Onshape parses `new map()` as an error."),
    r!("version-placeholder", Error, "syntax", Unverified, "https://cad.onshape.com/FsDoc/top-level.html (Imports)", "`✨` (std-library-mirror placeholder) is not a valid token."),
    r!("throw-without-value", Error, "syntax", Unverified, "https://cad.onshape.com/FsDoc/exceptions.html (shows `throw;`)", "`throw;` without a value: exceptions.html shows it, but Onshape 3132 rejects it."),
    r!("builtin-without-call", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (identifiers prefixed with @)", "`@name` must be called: `@x;` is a parse error in Onshape."),
    r!("missing-version-header", Error, "syntax", Unverified, "https://cad.onshape.com/FsDoc/tutorials/create-a-slot-feature.html", "No `FeatureScript <version>;` header."),
    // ---- module structure ----
    r!("top-level-var", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html", "Top-level constructs are imports, subroutines, constants and types; `var` is not one."),
    r!("top-level-box", Info, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Constant declarations)", "top-level.html: a top-level constant may not contain a box; Onshape 3132 accepts it silently."),
    r!("import-form", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Imports)", "Import must be `import(path : \"...\", version : \"...\");`."),
    r!("invalid-import-version", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Imports); https://cad.onshape.com/FsDoc/imports.html", "Import version string is not a version number (e.g. `\"✨\"` or `\"\"`)."),
    r!("unknown-std-module", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "`onshape/std/X.fs` import of a module not in the Standard Library documentation."),
    r!("predicate-function-name-clash", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution)", "A predicate cannot have the same name as a function."),
    r!("ambiguous-overload", Info, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution)", "Two overloads with identical arity and constraints: no single most-specific overload."),
    r!("duplicate-top-level", Info, "structure", Unverified, "https://cad.onshape.com/FsDoc/top-level.html", "Constant/enum/type declared twice in a module."),
    r!("duplicate-enum-member", Error, "structure", Unverified, "https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations)", "Enum member declared twice."),
    r!("operator-arity", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "Operator overloads take two arguments (unary `-` may take one)."),
    r!("operator-needs-custom-type", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "At least one operator argument must have a custom type or enum constraint."),
    r!("operator-lt-returns-boolean", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "`operator<` must be declared to return a boolean."),
    r!("typecheck-not-predicate", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "\"A typecheck for a custom type must be a predicate.\""),
    r!("type-without-typecheck", Error, "structure", Unverified, "https://cad.onshape.com/FsDoc/top-level.html (Custom type declarations)", "`type X;` without `typecheck` is a parse error in Onshape."),
    // ---- names and scopes ----
    r!("unknown-identifier", Warning, "scope", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Statement blocks); https://cad.onshape.com/FsDoc/imports.html", "Name not declared in scope, in this module, or in a documented std-library module that is imported."),
    r!("unknown-type", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html", "Type after `is`/`as`/`returns` is not a standard type, a declared type/enum, or a documented std type."),
    r!("unresolved-import", Info, "scope", DocDerived, "https://cad.onshape.com/FsDoc/imports.html", "A non-std import (another document or tab) whose file is not available (map it with --import-map, or put `<element id>.fs` beside the file); its exported names are unknown, so unknown-name checks are relaxed in that file (only near-miss names are reported) and unknown-namespace is suppressed."),
    r!("unknown-namespace", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/imports.html", "`NS::x` without a matching `NS::import(...)`."),
    r!("unknown-std-symbol", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "`NS::x` where NS imports the std library and x is not documented."),
    r!("use-before-declaration", Warning, "scope", Unverified, "https://cad.onshape.com/FsDoc/variables.html (Statement blocks)", "Local used before its `var`/`const` in the same scope."),
    r!("redeclared-variable", Warning, "scope", Unverified, "https://cad.onshape.com/FsDoc/variables.html", "Same name declared twice in one scope."),
    r!("assign-to-constant", Warning, "scope", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Variables and constants)", "\"cannot assign to constant\"."),
    r!("annotation-local-variable", Info, "scope", DocDerived, "https://cad.onshape.com/FsDoc/annotations.html", "annotations.html says annotation values do not have access to function locals; Onshape 3132 accepts it and the label works."),
    r!("unused-variable", Info, "scope", Convention, "https://cad.onshape.com/FsDoc/variables.html", "Local variable/constant never read (prefix with `_` to silence); an unquoted map key of the same name counts as a use, as in Onshape."),
    r!("unused-declaration", Warning, "scope", Convention, "https://cad.onshape.com/FsDoc/top-level.html", "Non-exported `defineFeature` constant never used in the module (Onshape: \"Unused declaration\"); other unused private symbols are `unused-private-symbol`."),
    r!("unused-private-symbol", Info, "scope", Convention, "https://cad.onshape.com/FsDoc/top-level.html", "Non-exported top-level function/predicate/constant/enum/type never used in the module (`defineFeature` constants: `unused-declaration`)."),
    r!("for-in-undeclared-variable", Warning, "scope", Unverified, "https://cad.onshape.com/FsDoc/syntax.html (for loops); https://cad.onshape.com/FsDoc/top-level.html (Predicates example)", "`for (x in ...)` without `var` needs an existing variable `x`; the predicate example in top-level.html omits `var`, and Onshape 3132 flags it."),
    r!("builtin-identifier", Info, "scope", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html", "\"Identifiers prefixed with @ are reserved for functions provided by the runtime.\""),
    // ---- statements and expressions ----
    r!("unreachable-code", Info, "flow", Convention, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "Statement after return/throw/break/continue never executes."),
    r!("predicate-declaration", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "No variable declarations in a predicate or precondition (a for-in loop variable and a C-style `for` header are accepted by Onshape)."),
    r!("predicate-side-effect", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "No assignments in a predicate or precondition (a C-style `for` header is accepted by Onshape)."),
    r!("expression-statement-no-effect", Info, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "Expression statement that is not a call or assignment \"probably won't have any effect\"."),
    r!("non-boolean-condition", Warning, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html; https://cad.onshape.com/FsDoc/type-tags.html (Booleans)", "Literal non-boolean where a boolean is required (no implicit conversion)."),
    r!("for-increment-form", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "For-loop increment must be a function call or an assignment."),
    r!("pipe-callee-not-identifier", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Expression types)", "In `x->f(...)` the function name must be an identifier."),
    r!("assignment-in-expression", Error, "flow", Unverified, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "Assignment is a statement: `if (b = true)` is a parse error in Onshape."),
    r!("map-key-shadows-variable", Info, "flow", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Maps); https://cad.onshape.com/FsDoc/variables.html (Map)", "Unquoted map key equal to a visible variable must be quoted or parenthesized."),
    r!("duplicate-map-key", Warning, "flow", Convention, "https://cad.onshape.com/FsDoc/type-tags.html (Maps)", "Same literal key twice in a map literal (last one wins)."),
    // ---- types, enums and std signatures ----
    r!("unknown-enum-member", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations); https://cad.onshape.com/FsDoc/library.html", "`E.X` where X is not a member of enum E."),
    r!("invalid-enum-cast", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Enumerations)", "`\"Z\" as E` / `0 as E`: only strings naming a member convert."),
    r!("return-type-mismatch", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Functions)", "A `returns T` function returns a value whose static type cannot satisfy T, or returns without a value (undefined) where T excludes undefined."),
    r!("call-arity", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution); https://cad.onshape.com/FsDoc/library.html", "No overload (local or documented std) takes this many arguments."),
    r!("call-argument-type", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution); https://cad.onshape.com/FsDoc/library.html", "Statically known argument type satisfies no overload's `is` constraints."),
    r!("bound-spec-kind", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Quantities); https://cad.onshape.com/FsDoc/library.html#isLength-map-LengthBoundSpec", "Bound spec of the wrong kind for the quantity predicate (e.g. an AngleBoundSpec passed to isLength)."),
    r!("unknown-definition-field", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "Key in a definition-map literal not documented for that std function."),
    r!("missing-definition-field", Info, "types", Unverified, "https://cad.onshape.com/FsDoc/library.html", "Definition-map field without an \"Optional\"/\"Required if\" note missing. The docs mark optional fields explicitly; treating unmarked fields as required is an inference."),
    r!("missing-conditional-definition-field", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html (\"Required if ...\" field notes)", "A field documented as \"Required if `f` is `V`\" is missing while the literal map sets `f` to `V` (e.g. opExtrude endDepth with endBound BLIND)."),
    r!("definition-field-type", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "Literal value of a definition-map field conflicts with the documented field type."),
    r!("typecheck-failed", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html (typecheck predicates); https://cad.onshape.com/FsDoc/top-level.html (Type declarations)", "Interpreter evaluation against the std library: a value tagged `as T` fails T's documented typecheck. (The docs note typechecks are not currently executed by Onshape on tagging, so this is a warning.)"),
    r!("bound-spec-unit", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec (also AngleBoundSpec, IntegerBoundSpec, RealBoundSpec; units module)", "Bound-spec key unit has the wrong dimension for the spec type."),
    r!("bound-spec-legacy-minmax", Error, "types", Unverified, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec", "Bound spec in the old `{ \"min\" : a, \"max\" : b, unit : [min, default, max] }` form (one finding per spec instead of several bound-spec-shape findings). The docs show only `{ unit : [min, default, max] }`. Error at parameter sites, warning elsewhere, PENDING Onshape checks 09/09b."),
    r!("bound-spec-shape", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec", "First bound-spec entry must be [min, default, max]; others a default number; keys `(unit)`."),
    r!("bound-spec-range", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec", "Bound spec needs min <= default <= max."),
    r!("bound-spec-integer", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec", "IntegerBoundSpec values must be integers."),
    // ---- features and UI ----
    r!("feature-missing-type-name", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations); https://cad.onshape.com/FsDoc/annotations.html", "An annotation without \"Feature Type Name\": the constant is not offered as a feature (uispec.html); Onshape shows no marker. Nothing is reported without any annotation."),
    r!("feature-not-exported", Error, "feature", Unverified, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "An annotated feature constant must be exported."),
    r!("feature-signature", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "Feature function must take `(context is Context, id is Id, definition is map)`; error for the wrong argument count, warning for other constraints."),
    r!("feature-missing-precondition", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "An annotated feature function needs a precondition block."),
    r!("unknown-feature-annotation-key", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations)", "Feature annotation key not in the documented list (Onshape ignores unknown keys)."),
    r!("feature-callback-not-found", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations)", "\"Manipulator Change Function\"/\"Editing Logic Function\" names no function in this module."),
    r!("annotation-value-type", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html", "Annotation value of the wrong literal type (a non-string \"Name\" is info: Onshape accepts it)."),
    r!("unknown-parameter-annotation-key", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature parameters)", "Parameter annotation key not documented for that parameter kind (Onshape ignores unknown keys)."),
    r!("parameter-default-type", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Booleans, Strings, Enums, isAnything)", "\"Default\" literal does not match the parameter kind / enum members (error for a boolean parameter: Onshape hides the feature)."),
    r!("enum-parameter-not-exported", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Enums)", "Enum parameter \"must refer to an enum that this module exports\"."),
    r!("max-picks-not-integer-literal", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Queries)", "\"MaxNumberOfPicks\" must be an integer literal."),
    r!("query-filter-form", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Queries)", "\"Filter\" may only combine values of the documented filter enums with && || !."),
    r!("uihint-form", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (UIHints)", "\"UIHint\" must be a UIHint value or an array of them; string hints (std-library usage, undocumented) must name a UIHint member."),
    r!("duplicate-parameter", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility; Arrays)", "A parameter specification can only appear once per feature; inner names unique across the feature."),
    r!("precondition-condition-form", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility)", "Visibility conditions may compare boolean/enum parameters with ==/!= to fixed values and use && || !; other forms are info (`!= undefined` and predicate calls are accepted silently by Onshape)."),
    r!("condition-references-unspecified-parameter", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility)", "Visibility condition references a parameter not specified earlier."),
    r!("quantity-missing-bounds", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Quantities)", "isLength/isAngle/isInteger/isReal parameters require a bounds argument."),
    r!("precondition-unrecognized-statement", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "Statement in a feature precondition that is not a documented parameter form."),
    r!("precondition-no-matching-predicate", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog; Conditional visibility)", "A precondition statement or visibility condition calls something that is not a predicate (e.g. a function, `println`)."),
    r!("lookup-table-not-identifier", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Lookup tables)", "\"Lookup Table\" must name a constant, not an inline expression."),
    r!("array-parameter-annotation", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Arrays)", "Array parameter annotation: \"Item name\" is required; \"MaxNumberOfPicks\" needs a \"Driven query\"."),
    r!("array-parameter-loop", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Arrays)", "Loop over a parameter that is not an accepted array parameter specified before it."),
    r!("precondition-analysis-failed", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "Summary at the feature constant when any precondition problem above makes Onshape hide the feature."),
    r!("undeclared-definition-parameter", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature parameters)", "`definition.x` used in the feature body but never specified in the precondition."),
    r!("lookup-table-form", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Lookup tables)", "Lookup table node (named by a constant) must have \"name\", \"displayName\", \"entries\" (optional \"default\")."),
];

/// Rules that are off (`allow`) unless enabled in the config: Onshape 3132
/// accepts the construct silently and it works (switch: case 01; annotation
/// locals: case 05; unknown annotation keys: cases 08, 11, 38; enum trailing
/// comma/semicolon: case 22). When enabled they report at their listed severity.
pub const ALLOW_BY_DEFAULT: &[&str] = &[
    "switch-expression",
    "annotation-local-variable",
    "unknown-feature-annotation-key",
    "unknown-parameter-annotation-key",
    "enum-trailing-comma",
    "enum-trailing-semicolon",
];

/// Severities waiting for an Onshape 3132 verdict (corpus/onshape-checks). To
/// flip one, change its severity in `RULES` (or add/remove it in
/// `ALLOW_BY_DEFAULT`), update its `ONSHAPE` evidence, and drop it here.
pub const PENDING: &[(&str, &str)] = &[
    (
        "bound-spec-legacy-minmax",
        "checks 09 (header 3132) and 09b (header 347): is the legacy \"min\"/\"max\" form accepted? Current: error at parameter sites",
    ),
    (
        "enum-trailing-comma",
        "check 10 (a trailing comma at 3132 in a feature-visible enum). Current: allow by default (case 22 [I] was silent)",
    ),
    (
        "predicate-declaration",
        "checks 02/03: a `var` in a feature precondition / function precondition. Current: error (case 04 [A] was for a predicate)",
    ),
    ("predicate-side-effect", "checks 02/03: an assignment in a feature precondition / C-style for header. Current: error (case 04 [B])"),
];

pub fn pending(id: &str) -> Option<&'static str> {
    PENDING.iter().find(|(r, _)| *r == id).map(|(_, e)| *e)
}

pub fn allowed_by_default(id: &str) -> bool {
    ALLOW_BY_DEFAULT.contains(&id)
}

/// Evidence from Onshape Feature Studio, FeatureScript 3132 (onshape-cases/,
/// results batch1-6, 2026-12-06). "CONFIRMED" = Onshape agrees with the rule as
/// implemented; "silent" = no marker; "beyond Onshape static" = Onshape only
/// fails at runtime (or never), the linter reports it anyway.
pub const ONSHAPE: &[(&str, &str)] = &[
    ("syntax-error", "red parse errors (cases 21-23, 25, 29, 30); messages differ (Onshape uses ANTLR wording)"),
    ("non-ascii-outside-literal", "CONFIRMED red \"Character 'é' (\\u00e9) is not a valid token (only US-ASCII allowed outside comments and strings)\" (cases 03, 21 [J])"),
    ("increment-operator", "silent: `y++;` has no marker (case 21 [M]); `2--2` -> red \"extraneous input '2' expecting SEMI\" (21 [N])"),
    ("undocumented-escape", "red `String '\"a\\qb\"' (\\u0022) is not a valid token` for \\q \\0 \\/ (case 18 [A]-[C]); \\' and \\\" accepted (18 [D] [E])"),
    ("reserved-word", "CONFIRMED red \"mismatched input 'case' expecting ID\" incl. `.case` and `silent` (case 21 [A]-[F], [I])"),
    ("switch-expression", "silent, works: 01.green => 2, no match => undefined, statement form runs (case 01)"),
    ("enum-trailing-comma", "silent (case 22 [I])"),
    ("enum-trailing-semicolon", "silent (case 22 [J])"),
    ("operator-not-overloadable", "CONFIRMED red \"mismatched input '==' expecting {'+', '-', '*', '/', '%', '^', '<'}\" (case 29 [D])"),
    ("typed-var-without-initializer", "silent (case 22 [A])"),
    ("const-without-initializer", "silent (case 22 [B])"),
    ("parenthesized-assignment-target", "CONFIRMED red \"no viable alternative at input '(m).x ='\" (case 22 [C])"),
    ("new-non-box", "red \"mismatched input 'map' expecting 'box'\" (case 22 [E])"),
    ("version-placeholder", "red \"Character '✨' (\\u2728) is not a valid token (only US-ASCII allowed outside comments and strings)\" (case 03)"),
    ("missing-version-header", "red \"Missing FeatureScript version\" (case 24)"),
    ("throw-without-value", "red \"Expected expression after throw\" (cases 19, 20); contradicts exceptions.html"),
    ("builtin-without-call", "red \"mismatched input ';' expecting '('\" (case 42 [D])"),
    ("top-level-var", "CONFIRMED red \"extraneous input 'var' expecting {...}\" (case 25 [D])"),
    ("top-level-box", "silent (case 25 [E])"),
    ("import-form", "CONFIRMED red \"mismatched input ')' expecting {'import', ID}\" (case 25 [A])"),
    ("invalid-import-version", "red \"Invalid version in import: onshape/std/geometry.fs@✨\" (cases 02, 25 [C])"),
    ("unknown-std-module", "CONFIRMED yellow \"Module not found for import: (path : ..., version : ...)\" (case 25 [B])"),
    ("predicate-function-name-clash", "silent (case 29 [G]); beyond Onshape static"),
    ("ambiguous-overload", "silent (case 27 [C])"),
    ("duplicate-top-level", "silent (case 27 [A])"),
    ("duplicate-enum-member", "red \"Duplicate enumeration A\" (case 27 [B])"),
    ("operator-arity", "silent (case 29 [C]); beyond Onshape static"),
    ("operator-needs-custom-type", "silent (case 29 [A]); beyond Onshape static"),
    ("operator-lt-returns-boolean", "silent (case 29 [B]); beyond Onshape static"),
    ("typecheck-not-predicate", "silent (case 29 [H]); beyond Onshape static"),
    ("type-without-typecheck", "red \"mismatched input ';' expecting {'[', 'typecheck'}\" (case 29 [I])"),
    ("unknown-identifier", "yellow \"Variable undefinedThing36 not found.\"; throws at runtime (case 28 [E]); info in doc-index-only mode"),
    ("unknown-type", "not verified (case 42 [A] masked by a parse error)"),
    ("unknown-namespace", "not verified (case 42 [B] masked by a parse error)"),
    ("unknown-std-symbol", "not verified (case 42 [C] masked by a parse error)"),
    ("use-before-declaration", "CONFIRMED yellow \"Variable b not found.\" (cases 09 [C], 28 [B])"),
    ("redeclared-variable", "CONFIRMED yellow \"Variable a already declared in this scope.\" (case 28 [A])"),
    ("assign-to-constant", "yellow \"Cannot assign to constant c.\" (case 28 [C])"),
    ("annotation-local-variable", "silent, works (case 05)"),
    ("unused-variable", "info \"Variable unused set but not used\" (case 28 [D]); none for a name used as an unquoted map key (case 30 [D])"),
    ("unused-declaration", "yellow \"Unused declaration: c08None\" on non-exported feature constants (cases 08, 40); unused plain constants silent (cases 21 [K], 25 [F], 27, 36 [F])"),
    ("unused-private-symbol", "silent for unused private functions and plain constants (cases 21, 22, 25, 27, 29, 36)"),
    ("builtin-identifier", "not verified for calls (check 13 pending); info because std-style code uses @size etc. legitimately"),
    ("for-in-undeclared-variable", "yellow \"Variable element not found or is not a variable.\" (case 45)"),
    ("unreachable-code", "silent; runs (case 28 [F])"),
    ("predicate-declaration", "red \"Variable declarations are not allowed within predicates or preconditions.\" (case 04 [A]); C-style for header silent (04 [C])"),
    ("predicate-side-effect", "red \"Assignment statements are not allowed within predicates or preconditions.\" (case 04 [B])"),
    ("expression-statement-no-effect", "silent (case 30 [B])"),
    ("non-boolean-condition", "CONFIRMED yellow \"Non-boolean operand\" (case 14, L41 and L42)"),
    ("for-increment-form", "CONFIRMED red \"no viable alternative at input 'i)'\" (case 30 [C])"),
    ("pipe-callee-not-identifier", "CONFIRMED red \"mismatched input '->' expecting SEMI\" (case 22 [G])"),
    ("assignment-in-expression", "red \"mismatched input '=' ...\" for `if (b = true)` (case 30 [F])"),
    ("map-key-shadows-variable", "silent (case 30 [D])"),
    ("duplicate-map-key", "silent (case 30 [E]); beyond Onshape static"),
    ("unknown-enum-member", "yellow \"Invalid enum access\"; throws at runtime (case 33 [A] [B])"),
    ("invalid-enum-cast", "yellow `Type error: value \"PURPLE\" cannot be enum C33Color` (case 33 [C])"),
    ("return-type-mismatch", "runtime only: \"Return value should be number, was string\" etc. (case 32); beyond Onshape static"),
    ("call-arity", "yellow \"Function twoArgs with 1 argument(s) not found\" (case 31 [A] [C]); opExtrude with 2 args only at runtime (31 [B])"),
    ("call-argument-type", "runtime only: \"Call typed(string) does not match typed(number)\" (case 31 [D]); beyond Onshape static"),
    ("bound-spec-kind", "runtime only: \"Call isLength(..., AngleBoundSpec (map)) does not match isLength(<any>, LengthBoundSpec)\" (case 37 [A] [B]); beyond Onshape static"),
    ("missing-definition-field", "silent statically; getAttributes without name works, setAttribute needs name or attribute (case 10)"),
    ("typecheck-failed", "inconclusive (case 12, Monitor showed nothing)"),
    ("bound-spec-unit", "(unitless): yellow \"Nonconforming precondition: unknown units in spec:\", feature hidden (case 34); wrong dimension: runtime only (case 35), beyond Onshape static; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("bound-spec-shape", "yellow \"Only a unit or (unitless) allowed as a bounds map key\" / \"Expected a range\", feature hidden (case 36); constants accepted as values (36 [D]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("bound-spec-range", "yellow \"Max should not be less than the default\", feature hidden (case 36 [A]); constants accepted as values (36 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("bound-spec-integer", "runtime only: \"Precondition failed (isInteger(...))\" (cases 35, 36 [E]); beyond Onshape static"),
    ("feature-missing-type-name", "silent (cases 08 [B], 38 [F])"),
    ("feature-not-exported", "yellow \"Nonconforming feature function 'c08NotExp': Missing export\" (cases 08 [D], 40 [A]); none without annotation (08 [A]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("feature-signature", "yellow \"Nonconforming feature function 'c40b': must have three arguments: context, id, definition\" (case 40 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("feature-missing-precondition", "yellow \"Nonconforming feature function 'c40c': Missing precondition\" (case 40 [C]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("unknown-feature-annotation-key", "silent (cases 08, 11 [D] [F], 38 [A])"),
    ("feature-callback-not-found", "yellow \"Nonconforming feature function 'ZZ38 typos': Editing logic function missingFn not found as a symbol\" (case 38 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("annotation-value-type", "non-string \"Name\" silent (case 41 [A])"),
    ("unknown-parameter-annotation-key", "silent (cases 11 [A]-[C] [E], 38 [E])"),
    ("parameter-default-type", "boolean: yellow \"definition.flag: Boolean parameter has non-boolean default\" (case 39 [A]); string default silent (39 [E]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("enum-parameter-not-exported", "yellow \"definition.choice: Enum used as parameter type must be exported\" (case 39 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("max-picks-not-integer-literal", "silent for \"2\" (case 38 [C])"),
    ("query-filter-form", "yellow \"definition.edges: Invalid filter expression string\" + \"Invalid filter\" (case 38 [D]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("uihint-form", "yellow \"definition.flip4: Can not convert OPPOSITE_DIRECTON to UIHint\"; string and array-of-strings accepted (case 07); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("duplicate-parameter", "silent (case 39 [C])"),
    ("precondition-condition-form", "`!= undefined` silent (case 06 [C])"),
    ("condition-references-unspecified-parameter", "yellow \"Condition must refer to existing parameter.\" (case 39 [D]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("quantity-missing-bounds", "yellow \"Expected two arguments to function, the parameter id and the bounds\" (case 37 [C]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("precondition-unrecognized-statement", "not verified"),
    ("undeclared-definition-parameter", "silent (case 39 [F] [G])"),
    ("lookup-table-form", "not verified for constants"),
    ("lookup-table-not-identifier", "yellow \"definition.t: Lookup table expression is not an identifier\" (case 41 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("precondition-no-matching-predicate", "yellow \"No matching predicate declaration for flagIsOn\" (case 06 [B]), \"definition.t: No matching predicate declaration for println\" (case 41 [C]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("array-parameter-annotation", "yellow \"definition.items: Array parameter requires annotation field \\\"Item name\\\"\" and \"... with MaxNumberOfPicks must have a driven query\" (case 11); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("array-parameter-loop", "yellow \"definition.items: Array parameter not defined before loop\" (case 11); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    ("precondition-analysis-failed", "yellow \"Nonconforming feature function 'c06': precondition analysis failed\" (cases 06, 07, 11, 36, 37, 39, 41); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
];

/// Onshape 3132 evidence for a rule ("not tested" when no case covered it).
pub fn onshape(id: &str) -> &'static str {
    ONSHAPE.iter().find(|(r, _)| *r == id).map_or("not tested", |(_, e)| e)
}

pub fn rule(id: &str) -> Option<&'static RuleInfo> {
    RULES.iter().find(|r| r.id == id)
}

/// Markdown table for docs/RULES.md.
pub fn markdown_table() -> String {
    let mut s = String::from(
        "| id | default | category | basis | official source | Onshape 3132 evidence | summary |\n|---|---|---|---|---|---|---|\n",
    );
    for r in RULES {
        let default =
            if allowed_by_default(r.id) { format!("allow ({} if enabled)", r.severity.as_str()) } else { r.severity.as_str().to_string() };
        s.push_str(&format!(
            "| `{}` | {} | {} | {} | {} | {} | {} |\n",
            r.id,
            default,
            r.category,
            r.basis.as_str(),
            r.doc,
            match pending(r.id) {
                Some(p) => format!("{}; PENDING: {}", onshape(r.id), p),
                None => onshape(r.id).to_string(),
            }
            .replace('|', "\\|"),
            r.summary.replace('|', "\\|")
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    #[test]
    fn ids_unique_and_syntax_codes_registered() {
        let mut ids: Vec<_> = super::RULES.iter().map(|r| r.id).collect();
        ids.sort();
        let n = ids.len();
        ids.dedup();
        assert_eq!(n, ids.len());
        use fs_syntax::codes::*;
        for (id, _) in super::ONSHAPE {
            assert!(super::rule(id).is_some(), "ONSHAPE entry for unknown rule {id}");
        }
        for (id, _) in super::PENDING {
            assert!(super::rule(id).is_some(), "PENDING entry for unknown rule {id}");
        }
        for id in super::ALLOW_BY_DEFAULT {
            assert!(super::rule(id).is_some(), "{id}");
        }
        for c in [
            THROW_WITHOUT_VALUE,
            BUILTIN_WITHOUT_CALL,
            SYNTAX_ERROR,
            NON_ASCII,
            VERSION_PLACEHOLDER,
            INCREMENT_OPERATOR,
            UNDOCUMENTED_ESCAPE,
            RESERVED_WORD,
            SWITCH_EXPRESSION,
            ENUM_TRAILING_COMMA,
            ENUM_TRAILING_SEMICOLON,
            OPERATOR_NOT_OVERLOADABLE,
            TYPED_VAR_WITHOUT_INIT,
            CONST_WITHOUT_INIT,
            PAREN_ASSIGN_TARGET,
            NEW_NON_BOX,
            MISSING_HEADER,
        ] {
            assert!(super::rule(c).is_some(), "{c}");
        }
    }
}
