//! Registry of every diagnostic the toolchain can emit: id, default
//! severity, category, the official Onshape documentation page it is based
//! on, and how solid that basis is. `docs/RULES.md` is generated from this
//! table (`fscript rules --markdown`).

use fs_syntax::Severity;

/// How a rule is grounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// The cited official page states the rule (or the documented
    /// std-library schema implies it). Not yet confirmed against Onshape.
    DocDerived,
    /// The docs are silent or ambiguous; behaviour chosen here needs
    /// Onshape confirmation.
    Unverified,
    /// A lint convention (likely bug / dead code), not a language rule.
    Convention,
}

impl Basis {
    pub fn as_str(self) -> &'static str {
        match self {
            Basis::DocDerived => "doc-derived",
            Basis::Unverified => "unverified",
            Basis::Convention => "convention",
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
        RuleInfo {
            id: $id,
            severity: Severity::$sev,
            category: $cat,
            basis: Basis::$basis,
            doc: $doc,
            summary: $sum,
        }
    };
}

pub const RULES: &[RuleInfo] = &[
    // ---- syntax (fs-syntax) ----
    r!("syntax-error", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html", "Text does not match the FeatureScript grammar (parser recovers and reports every error)."),
    r!("non-ascii-outside-literal", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords)", "Characters other than 7-bit ASCII may only appear in comments or string constants."),
    r!("increment-operator", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords)", "`++` / `--` are not supported."),
    r!("undocumented-escape", Warning, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords)", "String escape outside the documented set (\\b \\t \\n \\f \\r \\uXXXX, matching quote)."),
    r!("reserved-word", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Reserved for future use)", "`assert` `case` `default` `do` `switch` used as a name (warning when used as a `.key`)."),
    r!("switch-expression", Info, "syntax", Unverified, "https://cad.onshape.com/FsDoc/tokens.html (Reserved for future use)", "`switch` is listed as reserved for future use; the `switch (x) {..}` form is undocumented but used throughout the std library (needs Onshape confirmation)."),
    r!("enum-trailing-comma", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Enumerations)", "\"trailing comma and semicolon are not allowed\" in enum declarations."),
    r!("enum-trailing-semicolon", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Enumerations)", "\"trailing comma and semicolon are not allowed\" in enum declarations."),
    r!("operator-not-overloadable", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "Only + - * / % ^ < can be overloaded."),
    r!("typed-var-without-initializer", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Type constraints)", "A variable with a type constraint must be initialized."),
    r!("const-without-initializer", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "A constant requires an initial value."),
    r!("parenthesized-assignment-target", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Assignment and copying)", "Redundant parentheses are not allowed on the left-hand side: `(x).y = z`."),
    r!("new-non-box", Warning, "syntax", Unverified, "https://cad.onshape.com/FsDoc/variables.html (Box)", "Only `new box(value)` is documented."),
    r!("version-placeholder", Warning, "syntax", Unverified, "https://cad.onshape.com/FsDoc/top-level.html (Imports)", "`✨` is a std-library-mirror placeholder, not a documented token."),
    r!("missing-version-header", Info, "syntax", Unverified, "https://cad.onshape.com/FsDoc/tutorials/create-a-slot-feature.html", "No `FeatureScript <version>;` header (every documented Feature Studio has one)."),
    // ---- module structure ----
    r!("top-level-var", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html", "Top-level constructs are imports, subroutines, constants and types; `var` is not one."),
    r!("top-level-box", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Constant declarations)", "A top-level constant may not contain a box."),
    r!("import-form", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Imports)", "Import must be `import(path : \"...\", version : \"...\");`."),
    r!("unknown-std-module", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "`onshape/std/X.fs` import of a module not in the Standard Library documentation."),
    r!("predicate-function-name-clash", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution)", "A predicate cannot have the same name as a function."),
    r!("ambiguous-overload", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution)", "Two overloads with identical arity and constraints: no single most-specific overload."),
    r!("duplicate-top-level", Warning, "structure", Unverified, "https://cad.onshape.com/FsDoc/top-level.html", "Constant/enum/type declared twice in a module."),
    r!("duplicate-enum-member", Warning, "structure", Unverified, "https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations)", "Enum member declared twice."),
    r!("operator-arity", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "Operator overloads take two arguments (unary `-` may take one)."),
    r!("operator-needs-custom-type", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "At least one operator argument must have a custom type or enum constraint."),
    r!("operator-lt-returns-boolean", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "`operator<` must be declared to return a boolean."),
    r!("typecheck-not-predicate", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "\"A typecheck for a custom type must be a predicate.\""),
    r!("type-without-typecheck", Warning, "structure", Unverified, "https://cad.onshape.com/FsDoc/top-level.html (Custom type declarations)", "`type X;` without `typecheck` is not shown in the docs."),
    // ---- names and scopes ----
    r!("unknown-identifier", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Statement blocks); https://cad.onshape.com/FsDoc/imports.html", "Name not declared in scope, in this module, or in a documented std-library module that is imported."),
    r!("unknown-type", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html", "Type after `is`/`as`/`returns` is not a standard type, a declared type/enum, or a documented std type."),
    r!("unknown-namespace", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/imports.html", "`NS::x` without a matching `NS::import(...)`."),
    r!("unknown-std-symbol", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "`NS::x` where NS imports the std library and x is not documented."),
    r!("use-before-declaration", Warning, "scope", Unverified, "https://cad.onshape.com/FsDoc/variables.html (Statement blocks)", "Local used before its `var`/`const` in the same scope."),
    r!("redeclared-variable", Warning, "scope", Unverified, "https://cad.onshape.com/FsDoc/variables.html", "Same name declared twice in one scope."),
    r!("assign-to-constant", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Variables and constants)", "\"cannot assign to constant\"."),
    r!("annotation-local-variable", Info, "scope", DocDerived, "https://cad.onshape.com/FsDoc/annotations.html", "Annotation value uses a local variable; the docs say annotation values do not have access to function locals (the std library does this in tolerance.fs: needs Onshape confirmation)."),
    r!("unused-variable", Warning, "scope", Convention, "https://cad.onshape.com/FsDoc/variables.html", "Local variable/constant never read (prefix with `_` to silence)."),
    r!("unused-private-symbol", Info, "scope", Convention, "https://cad.onshape.com/FsDoc/top-level.html", "Non-exported top-level symbol never used in the module."),
    r!("builtin-identifier", Warning, "scope", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html", "\"Identifiers prefixed with @ are reserved for functions provided by the runtime.\""),
    // ---- statements and expressions ----
    r!("unreachable-code", Warning, "flow", Convention, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "Statement after return/throw/break/continue never executes."),
    r!("predicate-declaration", Warning, "flow", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "No variable declarations in a predicate or precondition (except a for-in loop variable). The std library violates this in 4 places (needs Onshape confirmation of enforcement)."),
    r!("predicate-side-effect", Warning, "flow", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "No assignments in a predicate or precondition. The std library has C-style for-loops in predicates (needs Onshape confirmation of enforcement)."),
    r!("expression-statement-no-effect", Warning, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "Expression statement that is not a call or assignment \"probably won't have any effect\"."),
    r!("non-boolean-condition", Warning, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html; https://cad.onshape.com/FsDoc/type-tags.html (Booleans)", "Literal non-boolean where a boolean is required (no implicit conversion)."),
    r!("for-increment-form", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "For-loop increment must be a function call or an assignment."),
    r!("pipe-callee-not-identifier", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Expression types)", "In `x->f(...)` the function name must be an identifier."),
    r!("assignment-in-expression", Warning, "flow", Unverified, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "Assignment is documented as a statement; use inside a larger expression is undocumented."),
    r!("map-key-shadows-variable", Warning, "flow", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Maps); https://cad.onshape.com/FsDoc/variables.html (Map)", "Unquoted map key equal to a visible variable must be quoted or parenthesized."),
    r!("duplicate-map-key", Warning, "flow", Convention, "https://cad.onshape.com/FsDoc/type-tags.html (Maps)", "Same literal key twice in a map literal (last one wins)."),
    // ---- types, enums and std signatures ----
    r!("unknown-enum-member", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations); https://cad.onshape.com/FsDoc/library.html", "`E.X` where X is not a member of enum E."),
    r!("invalid-enum-cast", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Enumerations)", "`\"Z\" as E` / `0 as E`: only strings naming a member convert."),
    r!("return-type-mismatch", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Functions)", "A `returns T` function returns a value whose static type cannot satisfy T, or returns without a value (undefined) where T excludes undefined."),
    r!("call-arity", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution); https://cad.onshape.com/FsDoc/library.html", "No overload (local or documented std) takes this many arguments."),
    r!("call-argument-type", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution); https://cad.onshape.com/FsDoc/library.html", "Statically known argument type satisfies no overload's `is` constraints."),
    r!("unknown-definition-field", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "Key in a definition-map literal not documented for that std function."),
    r!("missing-definition-field", Info, "types", Unverified, "https://cad.onshape.com/FsDoc/library.html", "Definition-map field without an \"Optional\"/\"Required if\" note missing. The docs mark optional fields explicitly; treating unmarked fields as required is an inference."),
    r!("missing-conditional-definition-field", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html (\"Required if ...\" field notes)", "A field documented as \"Required if `f` is `V`\" is missing while the literal map sets `f` to `V` (e.g. opExtrude endDepth with endBound BLIND)."),
    r!("definition-field-type", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "Literal value of a definition-map field conflicts with the documented field type."),
    r!("typecheck-failed", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html (typecheck predicates); https://cad.onshape.com/FsDoc/top-level.html (Type declarations)", "Interpreter evaluation against the std library: a value tagged `as T` fails T's documented typecheck. (The docs note typechecks are not currently executed by Onshape on tagging, so this is a warning.)"),
    r!("bound-spec-unit", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec (also AngleBoundSpec, IntegerBoundSpec, RealBoundSpec; units module)", "Bound-spec key unit has the wrong dimension for the spec type."),
    r!("bound-spec-shape", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec", "First bound-spec entry must be [min, default, max]; others a default number; keys `(unit)`."),
    r!("bound-spec-range", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec", "Bound spec needs min <= default <= max."),
    r!("bound-spec-integer", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec", "IntegerBoundSpec values must be integers."),
    // ---- features and UI ----
    r!("feature-missing-type-name", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations); https://cad.onshape.com/FsDoc/annotations.html", "\"A constant needs a Feature Type Name to be processed as a feature.\" Warning when an annotation exists without it; info when there is no annotation (a FeatureScript-only feature function)."),
    r!("feature-not-exported", Warning, "feature", Unverified, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "The minimal valid feature declaration is `export const`."),
    r!("feature-signature", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "Feature function should be `function(context is Context, id is Id, definition is map)`."),
    r!("feature-missing-precondition", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "Feature function has no precondition block."),
    r!("unknown-feature-annotation-key", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations)", "Feature annotation key not in the documented list."),
    r!("feature-callback-not-found", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations)", "\"Manipulator Change Function\"/\"Editing Logic Function\" names no function in this module."),
    r!("annotation-value-type", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html", "Annotation value of the wrong literal type (e.g. non-string \"Name\")."),
    r!("unknown-parameter-annotation-key", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature parameters)", "Parameter annotation key not documented for that parameter kind."),
    r!("parameter-default-type", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Booleans, Strings, Enums, isAnything)", "\"Default\" literal does not match the parameter kind / enum members."),
    r!("enum-parameter-not-exported", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Enums)", "Enum parameter \"must refer to an enum that this module exports\"."),
    r!("max-picks-not-integer-literal", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Queries)", "\"MaxNumberOfPicks\" must be an integer literal."),
    r!("query-filter-form", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Queries)", "\"Filter\" may only combine values of the documented filter enums with && || !."),
    r!("uihint-form", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (UIHints)", "\"UIHint\" must be a UIHint value or an array of them; string hints (std-library usage, undocumented) must name a UIHint member."),
    r!("duplicate-parameter", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility; Arrays)", "A parameter specification can only appear once per feature; inner names unique across the feature."),
    r!("precondition-condition-form", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility)", "Visibility conditions may compare boolean/enum parameters with ==/!= to fixed values and use && || !. The std library uses other forms (calls, `!= undefined`), so info only (needs Onshape confirmation)."),
    r!("condition-references-unspecified-parameter", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility)", "Visibility condition references a parameter not specified earlier."),
    r!("quantity-missing-bounds", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Quantities)", "isLength/isAngle/isInteger/isReal parameters require a bounds argument."),
    r!("precondition-unrecognized-statement", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "Statement in a feature precondition that is not a documented parameter form."),
    r!("undeclared-definition-parameter", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature parameters)", "`definition.x` used in the feature body but never specified in the precondition."),
    r!("lookup-table-form", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Lookup tables)", "Lookup table node must have \"name\", \"displayName\", \"entries\" (optional \"default\")."),
];

pub fn rule(id: &str) -> Option<&'static RuleInfo> {
    RULES.iter().find(|r| r.id == id)
}

/// Markdown table for docs/RULES.md.
pub fn markdown_table() -> String {
    let mut s = String::from("| id | default | category | basis | official source | summary |\n|---|---|---|---|---|---|\n");
    for r in RULES {
        s.push_str(&format!(
            "| `{}` | {} | {} | {} | {} | {} |\n",
            r.id,
            r.severity.as_str(),
            r.category,
            r.basis.as_str(),
            r.doc,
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
        for c in [SYNTAX_ERROR, NON_ASCII, VERSION_PLACEHOLDER, INCREMENT_OPERATOR, UNDOCUMENTED_ESCAPE, RESERVED_WORD, SWITCH_EXPRESSION, ENUM_TRAILING_COMMA, ENUM_TRAILING_SEMICOLON, OPERATOR_NOT_OVERLOADABLE, TYPED_VAR_WITHOUT_INIT, CONST_WITHOUT_INIT, PAREN_ASSIGN_TARGET, NEW_NON_BOX, MISSING_HEADER] {
            assert!(super::rule(c).is_some(), "{c}");
        }
    }
}
