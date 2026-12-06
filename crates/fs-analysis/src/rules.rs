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
    /// separately in `RuleInfo::onshape` (the evidence column of docs/RULES.md).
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

/// One rule and everything the pipeline needs to know about it. Behaviour that
/// depends on the rule (default-off, hiding a feature, the Onshape message
/// prefix, exemption in std modules, findings that explain another) is declared
/// here rather than in per-pass lists.
#[derive(Clone, Copy, Debug)]
pub struct RuleInfo {
    pub id: &'static str,
    pub severity: Severity,
    pub category: &'static str,
    pub basis: Basis,
    /// Official page (and section) the rule is based on.
    pub doc: &'static str,
    pub summary: &'static str,
    /// Onshape FeatureScript 3132 evidence (onshape-cases/, results batch1-6,
    /// 2026-12-06): "CONFIRMED" = Onshape agrees with the rule as implemented;
    /// "silent" = no marker; "beyond Onshape static" = Onshape only fails at
    /// runtime (or never), the linter reports it anyway. `None`: not tested.
    pub onshape: Option<&'static str>,
    /// Off (`allow`) unless enabled in the config: Onshape 3132 accepts the
    /// construct silently and it works (switch: case 01; annotation locals: case
    /// 05; unknown annotation keys: cases 08, 11, 38; enum trailing
    /// comma/semicolon: case 22). When enabled it reports at `severity`.
    pub allow_by_default: bool,
    /// An error-level finding of this rule inside a feature precondition makes
    /// Onshape hide the feature: Onshape 3132 shows a yellow warning plus
    /// "Nonconforming feature function 'X': precondition analysis failed" and does
    /// not offer the feature in the Part Studio (onshape-cases 06, 07, 11, 34,
    /// 36-39, 41), reported as `precondition-analysis-failed`. (`bound-spec-unit`
    /// hides the feature too but Onshape reported it without the summary, case 34.)
    pub hides_feature: bool,
    /// Onshape prefixes the message with "definition.<param>: " when the finding
    /// belongs to a feature parameter (onshape-cases 11, 39, 41).
    pub param_prefixed: bool,
    /// The finding is a claim about the whole module ("never used"): on a file
    /// with syntax errors it is dropped, since a statement lost in error
    /// recovery may have been the use.
    pub whole_module: bool,
    /// Not applied to modules of the Standard Library copy itself: the library is
    /// the runtime's own code (`@` builtins are reserved for it, tokens.html), the
    /// mirror's `✨` version placeholder and import versions are artifacts of the
    /// copy, std function preconditions declare variables (instantiator.fs,
    /// sectionpart.fs; GRAMMAR_AUDIT.md D19), non-exported defineFeature constants
    /// exist (transformCopy.fs), and documentation-coverage rules would flag the
    /// library's own undocumented internals.
    pub std_module_exempt: bool,
    /// A finding of this rule adds nothing when a finding of one of these rules
    /// lies within its span (it explains the same problem more precisely).
    pub explained_by: &'static [&'static str],
    /// Version awareness: for a file whose `FeatureScript N;` header is older
    /// than the reference version (the loaded std copy's, else
    /// [`REFERENCE_VERSION`]), version-sensitive findings of this rule get this
    /// severity and the note (`{N}` = the file's version).
    pub when_older: Option<(Severity, &'static str)>,
}

/// FeatureScript version the documentation index and the Onshape calibration
/// correspond to (onshape-cases and corpus checks ran at 3132).
pub const REFERENCE_VERSION: u64 = 3132;

impl RuleInfo {
    const fn new(
        id: &'static str,
        severity: Severity,
        category: &'static str,
        basis: Basis,
        doc: &'static str,
        summary: &'static str,
    ) -> Self {
        RuleInfo {
            id,
            severity,
            category,
            basis,
            doc,
            summary,
            onshape: None,
            allow_by_default: false,
            hides_feature: false,
            param_prefixed: false,
            whole_module: false,
            std_module_exempt: false,
            explained_by: &[],
            when_older: None,
        }
    }
    const fn when_older(mut self, severity: Severity, note: &'static str) -> Self {
        self.when_older = Some((severity, note));
        self
    }
    const fn onshape(mut self, evidence: &'static str) -> Self {
        self.onshape = Some(evidence);
        self
    }
    const fn allow_by_default(mut self) -> Self {
        self.allow_by_default = true;
        self
    }
    const fn hides_feature(mut self) -> Self {
        self.hides_feature = true;
        self
    }
    const fn param_prefixed(mut self) -> Self {
        self.param_prefixed = true;
        self
    }
    const fn whole_module(mut self) -> Self {
        self.whole_module = true;
        self
    }
    const fn std_module_exempt(mut self) -> Self {
        self.std_module_exempt = true;
        self
    }
    const fn explained_by(mut self, rules: &'static [&'static str]) -> Self {
        self.explained_by = rules;
        self
    }
}

macro_rules! r {
    ($id:expr, $sev:ident, $cat:expr, $basis:ident, $doc:expr, $sum:expr) => {
        RuleInfo::new($id, Severity::$sev, $cat, Basis::$basis, $doc, $sum)
    };
}

pub const RULES: &[RuleInfo] = &[
    // ---- syntax (fs-syntax) ----
    r!("syntax-error", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html", "Text does not match the FeatureScript grammar (parser recovers and reports every error).")
        .onshape("red parse errors (cases 21-23, 25, 29, 30); messages differ (Onshape uses ANTLR wording)"),
    r!("non-ascii-outside-literal", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords)", "Characters other than 7-bit ASCII may only appear in comments or string constants.")
        .onshape("CONFIRMED red \"Character 'é' (\\u00e9) is not a valid token (only US-ASCII allowed outside comments and strings)\" (cases 03, 21 [J])"),
    r!("increment-operator", Info, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords)", "`++` / `--`: tokens.html says they are not supported, but Onshape 3132 accepts `y++;` silently (desugared to `y += 1`; runtime semantics unverified).")
        .onshape("silent: `y++;` has no marker (case 21 [M]); `2--2` -> red \"extraneous input '2' expecting SEMI\" (21 [N])"),
    r!("undocumented-escape", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords)", "String escape outside the documented set (\\b \\t \\n \\f \\r \\uXXXX, \\\\, either quote): Onshape rejects the whole string token.")
        .onshape("red `String '\"a\\qb\"' (\\u0022) is not a valid token` for \\q \\0 \\/ (case 18 [A]-[C]); \\' and \\\" accepted (18 [D] [E])"),
    r!("reserved-word", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Reserved for future use)", "`assert` `case` `default` `do` `switch` used as a name (warning when used as a `.key`).")
        .onshape("CONFIRMED red \"mismatched input 'case' expecting ID\" incl. `.case` and `silent` (case 21 [A]-[F], [I])"),
    r!("switch-expression", Info, "syntax", Unverified, "https://cad.onshape.com/FsDoc/tokens.html (Reserved for future use)", "`switch (x) { K : v, ... }` (expression and statement form): `switch` is listed as reserved for future use and the form is undocumented, but Onshape 3132 accepts and evaluates it.")
        .onshape("silent, works: 01.green => 2, no match => undefined, statement form runs (case 01)")
        .allow_by_default(),
    r!("enum-trailing-comma", Info, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Enumerations)", "type-tags.html: \"trailing comma and semicolon are not allowed\" in enum declarations; Onshape 3132 accepts a trailing comma silently.")
        .onshape("silent, values work (case 22 [I]; corpus check 10: `Plain10.TWO => TWO`, also in an annotated and a control enum); contradicts type-tags.html (GRAMMAR_AUDIT D22)")
        .allow_by_default(),
    r!("enum-trailing-semicolon", Info, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Enumerations)", "type-tags.html: \"trailing comma and semicolon are not allowed\" in enum declarations; Onshape 3132 accepts `};` silently.")
        .onshape("silent (case 22 [J])")
        .allow_by_default(),
    r!("operator-not-overloadable", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "Only + - * / % ^ < can be overloaded.")
        .onshape("CONFIRMED red \"mismatched input '==' expecting {'+', '-', '*', '/', '%', '^', '<'}\" (case 29 [D])"),
    r!("typed-var-without-initializer", Info, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Type constraints)", "variables.html: a variable with a type constraint must be initialized; Onshape 3132 accepts `var n is number;` silently.")
        .onshape("silent (case 22 [A])"),
    r!("const-without-initializer", Info, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "syntax.html: a constant requires an initial value; Onshape 3132 accepts `const k;` silently.")
        .onshape("silent (case 22 [B])"),
    r!("parenthesized-assignment-target", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Assignment and copying)", "Redundant parentheses are not allowed on the left-hand side: `(x).y = z`.")
        .onshape("CONFIRMED red \"no viable alternative at input '(m).x ='\" (case 22 [C])"),
    r!("new-non-box", Error, "syntax", Unverified, "https://cad.onshape.com/FsDoc/variables.html (Box)", "Only `new box(value)` exists: Onshape parses `new map()` as an error.")
        .onshape("red \"mismatched input 'map' expecting 'box'\" (case 22 [E])"),
    r!("version-placeholder", Error, "syntax", Unverified, "https://cad.onshape.com/FsDoc/top-level.html (Imports)", "`✨` (std-library-mirror placeholder) is not a valid token.")
        .onshape("red \"Character '✨' (\\u2728) is not a valid token (only US-ASCII allowed outside comments and strings)\" (case 03)")
        .std_module_exempt(),
    r!("throw-without-value", Error, "syntax", Unverified, "https://cad.onshape.com/FsDoc/exceptions.html (shows `throw;`)", "`throw;` without a value: exceptions.html shows it, but Onshape 3132 rejects it.")
        .onshape("red \"Expected expression after throw\" (cases 19, 20); contradicts exceptions.html"),
    r!("builtin-without-call", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (identifiers prefixed with @)", "`@name` must be called: `@x;` is a parse error in Onshape.")
        .onshape("red \"mismatched input ';' expecting '('\" (case 42 [D])"),
    r!("missing-version-header", Error, "syntax", Unverified, "https://cad.onshape.com/FsDoc/tutorials/create-a-slot-feature.html", "No `FeatureScript <version>;` header.")
        .onshape("red \"Missing FeatureScript version\" (case 24)"),
    // ---- module structure ----
    r!("top-level-var", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html", "Top-level constructs are imports, subroutines, constants and types; `var` is not one.")
        .onshape("CONFIRMED red \"extraneous input 'var' expecting {...}\" (case 25 [D])"),
    r!("top-level-box", Info, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Constant declarations)", "top-level.html: a top-level constant may not contain a box; Onshape 3132 accepts it silently.")
        .onshape("silent (case 25 [E])"),
    r!("import-form", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Imports)", "Import must be `import(path : \"...\", version : \"...\");`.")
        .onshape("CONFIRMED red \"mismatched input ')' expecting {'import', ID}\" (case 25 [A])"),
    r!("invalid-import-version", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Imports); https://cad.onshape.com/FsDoc/imports.html", "Import version string is not a version number (e.g. `\"✨\"` or `\"\"`).")
        .onshape("red \"Invalid version in import: onshape/std/geometry.fs@✨\" (cases 02, 25 [C])")
        .std_module_exempt(),
    r!("unknown-std-module", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "`onshape/std/X.fs` import of a module not in the Standard Library documentation.")
        .onshape("CONFIRMED yellow \"Module not found for import: (path : ..., version : ...)\" (case 25 [B])")
        .when_older(Severity::Info, "the module may have existed at version {N}"),
    r!("predicate-function-name-clash", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution)", "A predicate cannot have the same name as a function.")
        .onshape("silent (case 29 [G]); beyond Onshape static"),
    r!("ambiguous-overload", Info, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution)", "Two overloads with identical arity and constraints: no single most-specific overload.")
        .onshape("silent (case 27 [C])"),
    r!("duplicate-top-level", Info, "structure", Unverified, "https://cad.onshape.com/FsDoc/top-level.html", "Constant/enum/type declared twice in a module.")
        .onshape("silent (case 27 [A])"),
    r!("duplicate-enum-member", Error, "structure", Unverified, "https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations)", "Enum member declared twice.")
        .onshape("red \"Duplicate enumeration A\" (case 27 [B])"),
    r!("operator-arity", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "Operator overloads take two arguments (unary `-` may take one).")
        .onshape("silent (case 29 [C]); beyond Onshape static"),
    r!("operator-needs-custom-type", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "At least one operator argument must have a custom type or enum constraint.")
        .onshape("silent (case 29 [A]); beyond Onshape static"),
    r!("operator-lt-returns-boolean", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads)", "`operator<` must be declared to return a boolean.")
        .onshape("silent (case 29 [B]); beyond Onshape static"),
    r!("typecheck-not-predicate", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "\"A typecheck for a custom type must be a predicate.\"")
        .onshape("silent (case 29 [H]); beyond Onshape static"),
    r!("type-without-typecheck", Error, "structure", Unverified, "https://cad.onshape.com/FsDoc/top-level.html (Custom type declarations)", "`type X;` without `typecheck` is a parse error in Onshape.")
        .onshape("red \"mismatched input ';' expecting {'[', 'typecheck'}\" (case 29 [I])"),
    // ---- names and scopes ----
    r!("unknown-identifier", Warning, "scope", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Statement blocks); https://cad.onshape.com/FsDoc/imports.html", "Name not declared in scope, in this module, or in a documented std-library module that is imported.")
        .onshape("yellow \"Variable undefinedThing36 not found.\"; throws at runtime (case 28 [E]); removed std name at 3132: yellow \"Variable SecondDirectionBoundingType not found.\" (check 11 [B]); valid at header 1420 (check 11b), hence info for older headers; info in doc-index-only mode")
        .when_older(Severity::Info, "the name may have existed at version {N} (Onshape check 11b: removed std names are valid at their old header)"),
    r!("unknown-type", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html", "Type after `is`/`as`/`returns` is not a standard type, a declared type/enum, or a documented std type.")
        .onshape("not verified (case 42 [A] masked by a parse error)")
        .when_older(Severity::Info, "the type may have existed at version {N}"),
    r!("expected-type-declaration", Warning, "scope", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html", "Name after `is`/`as`/`returns` is a function, predicate or constant (e.g. lowercase `vector`), not a type.")
        .onshape("CONFIRMED yellow \"Expected type declaration vector.\" for `var v is vector = ...`; the code runs (check 15 [A])"),
    r!("unresolved-import", Info, "scope", DocDerived, "https://cad.onshape.com/FsDoc/imports.html", "A non-std import (another document or tab) whose file is not available (map it with --import-map, or put `<element id>.fs` beside the file); its exported names are unknown, so unknown-name checks are relaxed in that file (only near-miss names are reported) and unknown-namespace is suppressed."),
    r!("unknown-namespace", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/imports.html", "`NS::x` without a matching `NS::import(...)`.")
        .onshape("not verified (case 42 [B] masked by a parse error)"),
    r!("unknown-std-symbol", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "`NS::x` where NS imports the std library and x is not documented.")
        .onshape("not verified (case 42 [C] masked by a parse error)")
        .when_older(Severity::Info, "the symbol may have existed at version {N}"),
    r!("use-before-declaration", Warning, "scope", Unverified, "https://cad.onshape.com/FsDoc/variables.html (Statement blocks)", "Local used before its `var`/`const` in the same scope.")
        .onshape("CONFIRMED yellow \"Variable b not found.\" (cases 09 [C], 28 [B])"),
    r!("redeclared-variable", Warning, "scope", Unverified, "https://cad.onshape.com/FsDoc/variables.html", "Same name declared twice in one scope.")
        .onshape("CONFIRMED yellow \"Variable a already declared in this scope.\" (case 28 [A])"),
    r!("assign-to-constant", Warning, "scope", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Variables and constants)", "\"cannot assign to constant\".")
        .onshape("yellow \"Cannot assign to constant c.\" (case 28 [C])"),
    r!("annotation-local-variable", Info, "scope", DocDerived, "https://cad.onshape.com/FsDoc/annotations.html", "annotations.html says annotation values do not have access to function locals; Onshape 3132 accepts it and the label works.")
        .onshape("silent, works (case 05)")
        .allow_by_default(),
    r!("unused-variable", Info, "scope", Convention, "https://cad.onshape.com/FsDoc/variables.html", "Local variable/constant never read (prefix with `_` to silence); an unquoted map key of the same name counts as a use, as in Onshape.")
        .onshape("info \"Variable unused set but not used\" (case 28 [D]); none for a name used as an unquoted map key (case 30 [D])"),
    r!("unused-declaration", Warning, "scope", Convention, "https://cad.onshape.com/FsDoc/top-level.html", "Non-exported `defineFeature` constant never used in the module (Onshape: \"Unused declaration\"); other unused private symbols are `unused-private-symbol`.")
        .onshape("yellow \"Unused declaration: c08None\" on non-exported feature constants (cases 08, 40); unused plain constants silent (cases 21 [K], 25 [F], 27, 36 [F])")
        .whole_module()
        .std_module_exempt(),
    r!("unused-private-symbol", Info, "scope", Convention, "https://cad.onshape.com/FsDoc/top-level.html", "Non-exported top-level function/predicate/constant/enum/type never used in the module (`defineFeature` constants: `unused-declaration`).")
        .onshape("silent for unused private functions and plain constants (cases 21, 22, 25, 27, 29, 36)")
        .whole_module(),
    r!("for-in-undeclared-variable", Warning, "scope", Unverified, "https://cad.onshape.com/FsDoc/syntax.html (for loops); https://cad.onshape.com/FsDoc/top-level.html (Predicates example)", "`for (x in ...)` without `var` needs an existing variable `x`; the predicate example in top-level.html omits `var`, and Onshape 3132 flags it.")
        .onshape("yellow \"Variable element not found or is not a variable.\" (case 45)"),
    r!("builtin-identifier", Info, "scope", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html", "\"Identifiers prefixed with @ are reserved for functions provided by the runtime.\"")
        .onshape("silent, and works in user code: `@size => 3`, `@resize => [1, 0, 0]`, `@floor => 2` (check 13)")
        .allow_by_default()
        .std_module_exempt(),
    // ---- statements and expressions ----
    r!("unreachable-code", Info, "flow", Convention, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "Statement after return/throw/break/continue never executes.")
        .onshape("silent; runs (case 28 [F]; check 07 [B] [C] after an exhaustive if/else and after throw)"),
    r!("predicate-declaration", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "No variable declarations in a predicate or precondition (a for-in loop variable and a C-style `for` header are accepted by Onshape).")
        .onshape("red \"Variable declarations are not allowed within predicates or preconditions.\" in a predicate body (case 04 [A]); C-style for header silent (04 [C]); `const` in a function precondition silent and works (check 03 [A]), so not reported there; `var` in a function precondition unverified; feature preconditions: see precondition-unexpected-statement (check 02)")
        .std_module_exempt(),
    r!("predicate-side-effect", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "No assignments in a predicate or precondition (a C-style `for` header is accepted by Onshape).")
        .onshape("red \"Assignment statements are not allowed within predicates or preconditions.\" in a predicate body (case 04 [B]); `i += 1` in a C-style for header of a function precondition silent and works (check 03 [B]); function preconditions otherwise unverified; feature preconditions: see precondition-unexpected-statement (check 02)")
        .std_module_exempt(),
    r!("expression-statement-no-effect", Info, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "Expression statement that is not a call or assignment \"probably won't have any effect\".")
        .onshape("silent (case 30 [B])"),
    r!("non-boolean-condition", Warning, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html; https://cad.onshape.com/FsDoc/type-tags.html (Booleans)", "Literal non-boolean where a boolean is required (no implicit conversion).")
        .onshape("CONFIRMED yellow \"Non-boolean operand\" (case 14, L41 and L42)"),
    r!("for-increment-form", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "For-loop increment must be a function call or an assignment.")
        .onshape("CONFIRMED red \"no viable alternative at input 'i)'\" (case 30 [C])"),
    r!("pipe-callee-not-identifier", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Expression types)", "In `x->f(...)` the function name must be an identifier.")
        .onshape("CONFIRMED red \"mismatched input '->' expecting SEMI\" (case 22 [G])"),
    r!("assignment-in-expression", Error, "flow", Unverified, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "Assignment is a statement: `if (b = true)` is a parse error in Onshape.")
        .onshape("red \"mismatched input '=' ...\" for `if (b = true)` (case 30 [F])"),
    r!("map-key-shadows-variable", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Maps); https://cad.onshape.com/FsDoc/variables.html (Map)", "Unquoted (identifier) map key that names a visible variable, constant or function (local, module or std) must be quoted or parenthesized.")
        .onshape("CONFIRMED red \"Cannot use flip as map key because there is a variable or constant with that name.  Use (flip) or 'flip' to disambiguate.\" for the std function `flip` in a defineFeature defaults map; the feature is not offered (check 11, line 40). Case 30 [D] (a local) showed no marker, but that file had red parse errors that masked semantic checks"),
    r!("duplicate-map-key", Warning, "flow", Convention, "https://cad.onshape.com/FsDoc/type-tags.html (Maps)", "Same literal key twice in a map literal (last one wins).")
        .onshape("silent (case 30 [E]); beyond Onshape static"),
    // ---- types, enums and std signatures ----
    r!("unknown-enum-member", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations); https://cad.onshape.com/FsDoc/library.html", "`E.X` where X is not a member of enum E.")
        .onshape("yellow \"Invalid enum access: BoundingType.SYMMETRIC\" (check 11 [A]; case 33 [A] [B]); throws at runtime; valid at header 1420 (check 11b)")
        .when_older(Severity::Info, "the member may have existed at version {N} (Onshape check 11b)"),
    r!("invalid-enum-cast", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Enumerations)", "`\"Z\" as E` / `0 as E`: only strings naming a member convert.")
        .onshape("yellow `Type error: value \"PURPLE\" cannot be enum C33Color` (case 33 [C])"),
    r!("return-type-mismatch", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Functions)", "A `returns T` function returns a value whose static type cannot satisfy T, or returns without a value (undefined) where T excludes undefined.")
        .onshape("runtime only: \"Return value should be number, was string\" etc. (case 32); `return undefined;` / `return;`: no marker, runtime yellow \"Function with a return type returned undefined.\" and the call throws (check 04); beyond Onshape static"),
    r!("call-arity", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution); https://cad.onshape.com/FsDoc/library.html", "No overload (local or documented std) takes this many arguments.")
        .onshape("yellow \"Function twoArgs with 1 argument(s) not found\" (case 31 [A] [C]); removed std overloads: yellow \"Function setProperty with 4 argument(s) not found\" at 3132 and still at header 1420, where the call throws (checks 11 [C] [D], 11b); opExtrude with 2 args only at runtime (31 [B])"),
    r!("call-argument-type", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution); https://cad.onshape.com/FsDoc/library.html", "Statically known argument type satisfies no overload's `is` constraints.")
        .onshape("runtime only, and the call throws: \"Call typed(string) does not match typed(number)\" (case 31 [D]), \"Call plane(Plane (map)) does not match plane(CoordSystem)\" (check 15 [B]), \"Call transpose(map) does not match transpose(Matrix)\", \"No matching function for regenError(ErrorStringEnum (string), string)\" (check 05); beyond Onshape static"),
    r!("bound-spec-kind", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Quantities); https://cad.onshape.com/FsDoc/library.html#isLength-map-LengthBoundSpec", "Bound spec of the wrong kind for the quantity predicate (e.g. an AngleBoundSpec passed to isLength).")
        .onshape("runtime only: \"Call isLength(..., AngleBoundSpec (map)) does not match isLength(<any>, LengthBoundSpec)\" (case 37 [A] [B]); beyond Onshape static"),
    r!("unknown-definition-field", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "Key in a definition-map literal neither documented for that std function nor used by its std source.")
        .onshape("silent for skConstraint `localFirst` / `localSecond` (undocumented, used by the std source; check 14); beyond Onshape static")
        .std_module_exempt(),
    r!("missing-definition-field", Info, "types", Unverified, "https://cad.onshape.com/FsDoc/library.html", "Definition-map field without an \"Optional\"/\"Required if\" note missing. The docs mark optional fields explicitly; treating unmarked fields as required is an inference.")
        .onshape("silent statically; getAttributes without name works, setAttribute needs name or attribute (case 10); setAttribute / getAttributes without `name` for plain and typed attributes: no marker, works (check 01); data/onshape_facts.json"),
    r!("missing-conditional-definition-field", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html (\"Required if ...\" field notes)", "A field documented as \"Required if `f` is `V`\" is missing while the literal map sets `f` to `V` (e.g. opExtrude endDepth with endBound BLIND)."),
    r!("definition-field-type", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "Literal value of a definition-map field conflicts with the documented field type."),
    r!("typecheck-failed", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html (typecheck predicates); https://cad.onshape.com/FsDoc/top-level.html (Type declarations)", "Interpreter evaluation against the std library: a value tagged `as T` fails T's documented typecheck. (The docs note typechecks are not currently executed by Onshape on tagging, so this is a warning.)")
        .onshape("inconclusive (case 12, Monitor showed nothing)")
        .explained_by(&["bound-spec-kind", "bound-spec-unit", "bound-spec-legacy-minmax", "bound-spec-shape", "bound-spec-range", "bound-spec-integer"]),
    r!("bound-spec-unit", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec (also AngleBoundSpec, IntegerBoundSpec, RealBoundSpec; units module)", "Bound-spec key unit has the wrong dimension for the spec type.")
        .onshape("(unitless): yellow \"Nonconforming precondition: unknown units in spec:\", feature hidden (case 34); wrong dimension: runtime only (case 35), beyond Onshape static; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    r!("bound-spec-legacy-minmax", Error, "types", Unverified, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec", "Bound spec in the old `{ \"min\" : a, \"max\" : b, unit : [min, default, max] }` form (one finding per spec instead of several bound-spec-shape findings). The docs show only `{ unit : [min, default, max] }`. Error where the spec is used as bounds (inline or through a constant), info where it is only a value; info for older headers.")
        .onshape("CONFIRMED at header 3132: yellow \"definition.count: min and max no longer allowed (see valueBounds.fs documentation)\" at the constant used as bounds, \"definition.count: Expected a range\" and \"precondition analysis failed\"; the feature is not offered (check 09 [A]); an unused legacy constant is silent (09 [B]); silent at header 347, the feature is offered and regenerates (check 09b); the version where it stopped being accepted is unknown (not in the std source); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .when_older(Severity::Info, "Onshape accepts this form at header 347 (check 09b); the cutoff version is unknown")
        .hides_feature(),
    r!("bound-spec-shape", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec", "First bound-spec entry must be [min, default, max]; others a default number; keys `(unit)`.")
        .onshape("yellow \"Only a unit or (unitless) allowed as a bounds map key\" / \"Expected a range\", feature hidden (case 36); constants accepted as values (36 [D]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("bound-spec-range", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec", "Bound spec needs min <= default <= max.")
        .onshape("yellow \"Max should not be less than the default\", feature hidden (case 36 [A]); constants accepted as values (36 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("bound-spec-integer", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec", "IntegerBoundSpec values must be integers.")
        .onshape("runtime only: \"Precondition failed (isInteger(...))\" (cases 35, 36 [E]); beyond Onshape static"),
    // ---- features and UI ----
    r!("feature-missing-type-name", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations); https://cad.onshape.com/FsDoc/annotations.html", "An annotation without \"Feature Type Name\": the constant is not offered as a feature (uispec.html); Onshape shows no marker. Nothing is reported without any annotation.")
        .onshape("silent (cases 08 [B], 38 [F])"),
    r!("feature-not-exported", Error, "feature", Unverified, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "An annotated feature constant must be exported.")
        .onshape("yellow \"Nonconforming feature function 'c08NotExp': Missing export\" (cases 08 [D], 40 [A]); none without annotation (08 [A]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    r!("feature-signature", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "Feature function must take `(context is Context, id is Id, definition is map)`; error for the wrong argument count, warning for other constraints.")
        .onshape("yellow \"Nonconforming feature function 'c40b': must have three arguments: context, id, definition\" (case 40 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    r!("feature-missing-precondition", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "An annotated feature function needs a precondition block.")
        .onshape("yellow \"Nonconforming feature function 'c40c': Missing precondition\" (case 40 [C]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    r!("unknown-feature-annotation-key", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations)", "Feature annotation key not in the documented list (Onshape ignores unknown keys).")
        .onshape("silent (cases 08, 11 [D] [F], 38 [A])")
        .allow_by_default()
        .std_module_exempt(),
    r!("feature-callback-not-found", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations)", "\"Manipulator Change Function\"/\"Editing Logic Function\" names no function in this module.")
        .onshape("yellow \"Nonconforming feature function 'ZZ38 typos': Editing logic function missingFn not found as a symbol\" (case 38 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    r!("annotation-value-type", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html", "Annotation value of the wrong literal type (a non-string \"Name\" is info: Onshape accepts it).")
        .onshape("non-string \"Name\" silent (case 41 [A])"),
    r!("unknown-parameter-annotation-key", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature parameters)", "Parameter annotation key not documented for that parameter kind (Onshape ignores unknown keys).")
        .onshape("silent (cases 11 [A]-[C] [E], 38 [E])")
        .allow_by_default()
        .std_module_exempt(),
    r!("parameter-default-type", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Booleans, Strings, Enums, isAnything)", "\"Default\" literal does not match the parameter kind / enum members (error for a boolean parameter: Onshape hides the feature).")
        .onshape("boolean: yellow \"definition.flag: Boolean parameter has non-boolean default\" (case 39 [A]); string default silent (39 [E]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("enum-parameter-not-exported", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Enums)", "Enum parameter \"must refer to an enum that this module exports\".")
        .onshape("yellow \"definition.choice: Enum used as parameter type must be exported\" (case 39 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("max-picks-not-integer-literal", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Queries)", "\"MaxNumberOfPicks\" must be an integer literal.")
        .onshape("silent for \"2\" (case 38 [C])"),
    r!("query-filter-form", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Queries)", "\"Filter\" may only combine values of the documented filter enums with && || !.")
        .onshape("yellow \"definition.edges: Invalid filter expression string\" + \"Invalid filter\" (case 38 [D]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("uihint-form", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (UIHints)", "\"UIHint\" must be a UIHint value or an array of them; string hints (std-library usage, undocumented) must name a UIHint member.")
        .onshape("yellow \"definition.flip4: Can not convert OPPOSITE_DIRECTON to UIHint\"; string and array-of-strings accepted (case 07); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("duplicate-parameter", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility; Arrays)", "A parameter specification can only appear once per feature; inner names unique across the feature.")
        .onshape("silent (case 39 [C])"),
    r!("precondition-condition-form", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility)", "Visibility conditions may compare boolean/enum parameters with ==/!= to fixed values and use && || !; other forms are info (`!= undefined` and predicate calls are accepted silently by Onshape).")
        .onshape("`!= undefined` silent (case 06 [C]); the pipe form `definition.x->isReal(B)`, a predicate call `modeIsA(definition)` and a computed key `definition[\"mo\" ~ \"de\"] == E.B` all work as visibility conditions / specs (check 12)"),
    r!("condition-references-unspecified-parameter", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility)", "Visibility condition references a parameter not specified earlier.")
        .onshape("yellow \"Condition must refer to existing parameter.\" (case 39 [D]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("quantity-missing-bounds", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Quantities)", "isLength/isAngle/isInteger/isReal parameters require a bounds argument.")
        .onshape("yellow \"Expected two arguments to function, the parameter id and the bounds\" (case 37 [C]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("precondition-unexpected-statement", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog); https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "A variable declaration or an assignment statement in a feature precondition.")
        .onshape("CONFIRMED yellow \"Unexpected statement type (variable declaration)\" / \"Unexpected statement type (assignment)\" plus \"Nonconforming feature function 'chk02a': precondition analysis failed\"; the feature is not offered (check 02); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("precondition-unrecognized-statement", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "Statement in a feature precondition that is not a documented parameter form.")
        .onshape("not verified"),
    r!("precondition-no-matching-predicate", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog; Conditional visibility)", "A precondition statement or visibility condition calls something that is not a predicate (e.g. a function, `println`).")
        .onshape("yellow \"No matching predicate declaration for flagIsOn\" (case 06 [B]), \"definition.t: No matching predicate declaration for println\" (case 41 [C]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("lookup-table-not-identifier", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Lookup tables)", "\"Lookup Table\" must name a constant, not an inline expression.")
        .onshape("yellow \"definition.t: Lookup table expression is not an identifier\" (case 41 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("array-parameter-annotation", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Arrays)", "Array parameter annotation: \"Item name\" is required; \"MaxNumberOfPicks\" needs a \"Driven query\".")
        .onshape("yellow \"definition.items: Array parameter requires annotation field \\\"Item name\\\"\" and \"... with MaxNumberOfPicks must have a driven query\" (case 11); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("array-parameter-loop", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Arrays)", "Loop over a parameter that is not an accepted array parameter specified before it.")
        .onshape("yellow \"definition.items: Array parameter not defined before loop\" (case 11); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("precondition-analysis-failed", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "Summary at the feature constant when any precondition problem above makes Onshape hide the feature.")
        .onshape("yellow \"Nonconforming feature function 'c06': precondition analysis failed\" (cases 06, 07, 11, 36, 37, 39, 41); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    r!("undeclared-definition-parameter", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature parameters)", "`definition.x` used in the feature body but never specified in the precondition.")
        .onshape("silent (case 39 [F] [G]); a version-gated read of an undeclared parameter returns undefined, no marker (check 06)"),
    r!("lookup-table-form", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Lookup tables)", "Lookup table node (named by a constant) must have \"name\", \"displayName\", \"entries\" (optional \"default\").")
        .onshape("not verified for constants"),
];

/// Off unless enabled in the config.
pub fn allowed_by_default(id: &str) -> bool {
    rule(id).is_some_and(|r| r.allow_by_default)
}

/// Onshape 3132 evidence for a rule ("not tested" when no case covered it).
pub fn onshape(id: &str) -> &'static str {
    rule(id).and_then(|r| r.onshape).unwrap_or("not tested")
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
            onshape(r.id).replace('|', "\\|"),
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
        for r in super::RULES {
            for e in r.explained_by {
                assert!(super::rule(e).is_some(), "{}: explained_by unknown rule {e}", r.id);
            }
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
