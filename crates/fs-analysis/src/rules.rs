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

/// Which offline verification tier a rule belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleTier {
    /// Tier 1: syntax, namespaces, scopes, signatures, and preconditions matching
    /// Onshape's static Feature Studio compiler.
    StaticParity,
    /// Tier 2: statically decidable runtime contracts and pure-2D data checks
    /// ("beyond Onshape static") that catch guaranteed regeneration crashes
    /// offline without a 3D geometric kernel.
    RuntimeContract,
}

impl RuleTier {
    pub fn as_str(self) -> &'static str {
        match self {
            RuleTier::StaticParity => "static-parity",
            RuleTier::RuntimeContract => "runtime-contract",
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
    pub tier: RuleTier,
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
    /// than the rule's cutoff ([`Self::since_version`], else the reference
    /// version: the loaded std copy's, or [`REFERENCE_VERSION`]),
    /// version-sensitive findings of this rule get this severity and the note
    /// (`{N}` = the file's version).
    pub when_older: Option<(Severity, &'static str)>,
    /// The file version from which Onshape reports the finding, where a
    /// version search recorded it (the v6 plan, checks 20-20f): at this version
    /// and above the finding keeps its severity whatever the std copy is.
    pub since_version: Option<u64>,
}

/// FeatureScript version the documentation index and the Onshape calibration
/// correspond to (onshape-cases and corpus checks ran at 3132; the recorded checks
/// were re-run with the account's parser at 3149 on 2026-12-13 and read the same).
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
            tier: RuleTier::StaticParity,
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
            since_version: None,
        }
    }
    const fn runtime_contract(mut self) -> Self {
        self.tier = RuleTier::RuntimeContract;
        self
    }
    /// A recorded cutoff for [`Self::when_older`]: findings of the rule are
    /// lowered only below this file version.
    const fn since(mut self, version: u64) -> Self {
        self.since_version = Some(version);
        self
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
    r!("increment-operator", Error, "syntax", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords)", "`++` / `--`: tokens.html says they are not supported, and Onshape 3132 refuses them: \"Autoincrement operators (++ and --) are not allowed\". The operator is desugared to `x += 1` so that the tree stays whole.")
        .onshape("red \"Autoincrement operators (++ and --) are not allowed\" for `i++;` and for an operand that cannot be assigned to (check 52); the earlier observation of silence (case 21 [M]) was in a file whose parse errors suppressed Onshape's semantic pass"),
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
        .onshape("CONFIRMED red \"extraneous input 'var' expecting {...}\" (case 25 [D]); the whole text at parser 3149, the same on five lines (check 54k), except that the expecting set of the second and later line lacks 'import': the parser's error recovery, which the linter's one text does not follow"),
    r!("top-level-box", Info, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Constant declarations)", "top-level.html: a top-level constant may not contain a box; Onshape 3132 accepts it silently.")
        .onshape("silent (case 25 [E])"),
    r!("import-form", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Imports)", "Import must be `import(path : \"...\", version : \"...\");`.")
        .onshape("CONFIRMED red \"mismatched input ')' expecting {'import', ID}\" (case 25 [A])"),
    r!("invalid-import-version", Error, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Imports); https://cad.onshape.com/FsDoc/imports.html", "Import version string is not a version number (e.g. `\"✨\"` or `\"\"`).")
        .onshape("red \"Invalid version in import: onshape/std/geometry.fs@✨\" (cases 02, 25 [C])")
        .std_module_exempt(),
    r!("unknown-std-module", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "`onshape/std/X.fs` import of a module that is in neither the Standard Library documentation nor, as recorded beside it, the library's source.")
        .onshape("CONFIRMED yellow \"Module not found for import: (path : ..., version : ...)\" (case 25 [B]); the modules the documentation does not list and the library's source has are not reported")
        .when_older(Severity::Info, "the module may have existed at version {N}"),
    r!("predicate-function-name-clash", Warning, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution)", "A predicate cannot have the same name as a function.")
        .onshape("silent (case 29 [G]); beyond Onshape static"),
    r!("ambiguous-overload", Info, "structure", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution)", "Two overloads with identical arity and constraints: no single most-specific overload.")
        .onshape("silent (case 27 [C])"),
    r!("duplicate-top-level", Info, "structure", Unverified, "https://cad.onshape.com/FsDoc/top-level.html", "Constant/enum/type declared twice in a module; warning when a later declaration changes the effective kind or initializer, info for an equivalent repeat.")
        .onshape("silent (case 27 [A]); the changed-initializer warning is the linter's modeling-hazard policy"),
    r!("duplicate-imported-top-level", Error, "structure", Unverified, "https://cad.onshape.com/FsDoc/top-level.html", "A top-level declaration has the name of a symbol its imports make visible, at the version each import names (in `--no-std` mode: a documented std export that the imported modules make visible). An enum, a type, a constant, a feature definition, a function or a predicate beside an imported value, or beside a constant of the library that holds a function (an operation, a feature definition): \"Duplicate top level symbol name 'X'\". A function beside an imported predicate, and a predicate beside an imported function: \"Function 'X' cannot share name with any other toplevel\". A function beside a declared function and a predicate beside declared predicates overload it; operators overload by design.")
        .onshape("red \"Duplicate top level symbol name 'LENGTH_BOUNDS'\" for a local constant beside the valueBounds.fs export (example-07-drafted-enclosure). Checks 54a-54d (parser 3149): the fifteen cells of an enum, a type or a constant beside an imported constant, enum, type, function or predicate, each red with yellow \"Unused declaration: X\"; a feature definition beside each of the five kinds; a function or a predicate beside an imported value and beside a constant of the library that holds a function (`tag`, `opPattern`, `fCuboid`), the overloads silent; \"Function 'skSolve' cannot share name with any other toplevel\". The version of the import decides, not the header (54e-54h): `extendSurface` over `geometry.fs` at 638.0 is silent under the header 3132 and under 638, a duplicate over 3132.0; `Plane` at 638 is a duplicate, with no \"Unused declaration\" at that version. The corpus studios `extend-surface.fs` and `measure-distance.fs` were silent for the std's history (the names first exported at 1112 and 1837), not because a feature definition is no duplicate. Onshape-only, not reported: at the uses of a colliding name, \"Multiple declarations for X.\" (red at a member access beside an imported enum, yellow beside a type and at the call of a local function named like an operation), with \"Expected constant or enum: X\", \"Variable X not found.\" and \"Multiple different type declarations for X.\" beside it (54i, 54j, 54l)"),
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
    r!("analysis-budget-exhausted", Info, "structure", Convention, "https://cad.onshape.com/FsDoc/", "The analysis of this file stopped before it was complete: the work budget (the wall-clock deadline or the total evaluation budget) ran out, so the findings of this file are incomplete. It is the linter's own finding, not Onshape's: Onshape has no such marker. The file is reported so that an incomplete analysis is not read as a clean one.")
        .onshape("no Onshape equivalent: the linter's own budget, not a rule of the language"),
    // ---- names and scopes ----
    r!("unknown-identifier", Warning, "scope", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Statement blocks); https://cad.onshape.com/FsDoc/imports.html", "Name not declared in scope, in this module, or in a documented std-library module that is imported. Onshape's wording by use: \"Variable X not found.\" for a value, \"Function X with N argument(s) not found\" for a callee. An error where the code runs at module load (a top-level constant initializer, with a feature's default map), a warning inside function, lambda and feature bodies, preconditions and annotations. The \"Did you mean `Y`?\" after a near miss is the linter's own: Onshape suggests nothing.")
        .onshape("yellow \"Variable undefinedThing36 not found.\" in a function body, throws at runtime (case 28 [E]); yellow \"Function unknownCallee with 1 argument(s) not found\" for an unknown callee and \"Variable defintion not found.\" with no suggestion (check 19); red at module level and in a feature's default map, yellow in function and feature bodies, in a lambda at module level, in annotations and in preconditions (checks 24, 24b, 24c); reported for every undeclared name even under an import that is not found (check 19b: the linter's relaxation there is its own choice); a std function or a builtin as an assignment target (checks 18, 18b); yellow \"Variable scratchHidden not found.\" for a constant without `export` in another tab resolved through an import (check 46b); red \"Variable T46::scratchHidden not found.\" for a member a tab of the document does not export, through a namespaced import of that tab (check 46c), and red \"Variable T46::noSuchMember46 not found.\" for a name the tab does not have (check 46c [G]); removed std name at 3132: \"Variable SecondDirectionBoundingType not found.\" (check 11 [B]), valid at header 1420 (check 11b); info in doc-index-only mode. The std's recorded history (data/std_name_history.json, from the std mirror's git log and the 3132 snapshot) decides per name: in a file older than the std copy, a name the std exported at the file's version is this info and says so, a name the std never exported keeps its severity (checks 20c/20d: red at 1540); in a file newer than the copy, a name the std exports at the file's version is this info too, a name the copy has is reported as usual (check 18 [C1] [C3]).")
        .when_older(Severity::Info, "the name may have existed at version {N} (Onshape check 11b: removed std names are valid at their old header; checks 20c/20d: SecondDirectionBoundingType is flagged from 1540 on and clean at 1521)"),
    r!("unknown-type", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html", "Type after `is`/`as`/`returns` is not a standard type, a declared type/enum, or a documented std type. Onshape's wording; an error at module level and in a signature (`returns T`, `p is T`), a warning inside a function body.")
        .onshape("CONFIRMED \"No declaration found for type NoSuchType42b.\": red at module level and on `returns T` and the parameter constraint of a function, yellow for `is`, `as` and `var ... is T` inside a function body, the same for a misspelt standard type (`nmuber`) (check 42b, case 42 [A] without the parse error that masked it); yellow beside a feature parameter's \"Unrecognized type\" (check 23)")
        .when_older(Severity::Info, "the type may have existed at version {N}"),
    r!("expected-type-declaration", Warning, "scope", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html", "Name after `is`/`as`/`returns` is a function, predicate or constant (e.g. lowercase `vector`), not a type. An error at module level, a warning inside bodies.")
        .onshape("CONFIRMED \"Expected type declaration vector.\" for `var v is vector = ...`: yellow in a function body (check 15 [A], 24c) and directly in a feature body, red at module level (check 24d); the code runs"),
    r!("unresolved-import", Info, "scope", DocDerived, "https://cad.onshape.com/FsDoc/imports.html", "A non-std import (another document or tab) whose file is not available (map it with --import-map, or put `<element id>.fs` beside the file); its exported names are unknown, so unknown-name checks are relaxed in that file (only near-miss names and likely-undeclared variables are reported), unknown-namespace is suppressed, and rules that need to know what such a name declares stay silent (its kind as a callee in a precondition, a bounds argument, a parameter type). Not reported for a namespaced import of an uploaded tab (`NS::BLOB_DATA`, or the namespace used as a value): an image, CSV, JSON or TEXT file is an element that is no Feature Studio.")
        .onshape("silent on the uploaded-tab imports of the corpus: 36 element ids in the models' own documents and 6 in other documents are BLOB elements (`icon::import(path : \"<element id>\", version : \"...\")`, then `icon::BLOB_DATA`), read with the session in phase 4 (tools/corpus/UNRESOLVED_IMPORTS.md); the studios that import them show no marker (differential 2a). An element id that is no Feature Studio and is not so used: \"Module not found for import\" (check 45, a Part Studio). Committed studios that import a document the session cannot read (403: private or deleted) show no notice either (differential 2a: 8 sites in 6 studios). An import of another tab of the document that exists and is committed gives no notice, plain or namespaced, and its exported names resolve (checks 46, 46c: a scratch tab, deleted after the checks); the same element with a version that does not exist is accepted the same way (check 46c [V])"),
    r!("import-microversion-unverified", Info, "scope", DocDerived, "https://cad.onshape.com/FsDoc/imports.html", "An import that resolved, but to a file that is not the microversion the import pins (`import(path : \"...\", version : \"<microversion>\")`): the text the linter read may not be the text the importer meant. It is the linter's own bookkeeping, not a rule of the language: the import map says which microversion a file holds, and the linter says when it could not serve the one that was asked for. A map that says nothing about the microversion cannot tell, and the linter stays silent. Allow-by-default: on a corpus of third-party studios every import of a tab that was pulled later than the importer was written against shows it (all 36 of the corpus's imported tabs, at 86 sites), so it says more about how the corpus was pulled than about the code. Enable it to see which of a file's findings rest on a tab the linter read at the wrong version.")
        .onshape("no Onshape equivalent: the linter's own record of what it read, not a rule of the language")
        .allow_by_default(),
    r!("likely-undeclared-variable", Info, "scope", Convention, "https://cad.onshape.com/FsDoc/variables.html (Statement blocks)", "In a file with unresolved imports: a lowercase name (constants are ALL_CAPS by convention) that is not a call and not supplied by a resolved import, reported as a possible undeclared local variable, with Onshape's \"Variable X not found.\" wording; the unresolved imports are named because one of them may export the name. An info: in the corpus, Onshape marked none of the names it reported (see the evidence). Not version-sensitive: a lowercase non-call name no import supplies looks the same in any version.")
        .onshape("the wording and the colour are Onshape's: yellow \"Variable lowerRead not found.\" for an undeclared lowercase read, in a file where every import resolves and also under an import that is not found (checks 19, 19b). Onshape reports every undeclared name there, also the ALL_CAPS ones and unknown callees, so what this rule leaves out is the linter's own choice for files whose imports it cannot resolve, not Onshape behaviour. Corpus triage (differential 2a, then the import map rebuilt in phase 4): 3 sites in 2 studios, none marked by Onshape in the committed studios; 2 resolve through a studio fetched in phase 4 (`aerofoilTable`), the third (`profileLookupTable`, header 376) through an import of a document the session cannot read (403). A warning was never seen to be right, so it is an info"),
    r!("unknown-namespace", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/imports.html", "`NS::x` without a matching `NS::import(...)`. Onshape has no message for the namespace itself: it reports the unknown callee \"Function NS::x with N argument(s) not found\"; an error at module level, a warning inside function bodies. A namespace that resolves to a tab of the document is not unknown: a member that tab does not export is `unknown-identifier` (check 46c).")
        .onshape("yellow \"Function Missing42b::thing with 0 argument(s) not found\" in a function body (check 42b, case 42 [B] without the parse error that masked it); red at module level (check 24d); a namespaced import of another tab that resolves is not an unknown namespace: its members are checked (check 46c, reported by `unknown-identifier`)"),
    r!("unknown-std-symbol", Error, "scope", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "`NS::x` where NS imports the std library and x is not documented: \"Function NS::x with N argument(s) not found\"; an error at module level, a warning inside function bodies.")
        .onshape("yellow \"Function Std42b::noSuchStdFunction with 0 argument(s) not found\" in a function body (check 42b, case 42 [C] without the parse error that masked it); red at module level (check 24d)")
        .when_older(Severity::Info, "the symbol may have existed at version {N}"),
    r!("use-before-declaration", Warning, "scope", Unverified, "https://cad.onshape.com/FsDoc/variables.html (Statement blocks)", "Local used before its `var`/`const` in the same scope.")
        .onshape("CONFIRMED yellow \"Variable b not found.\" (cases 09 [C], 28 [B])"),
    r!("redeclared-variable", Warning, "scope", Unverified, "https://cad.onshape.com/FsDoc/variables.html", "Same name declared twice in one scope.")
        .onshape("CONFIRMED yellow \"Variable a already declared in this scope.\" (case 28 [A])"),
    r!("assign-to-constant", Warning, "scope", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Variables and constants)", "Assignment to something that is not a variable: a constant (of the module, the std library or a block; also a member or an element of it, and the member of a constant box) \"Cannot assign to constant X.\"; an enum name \"Cannot assign to enum X.\". A function, predicate or builtin as the target is `unknown-identifier` (\"Variable X not found.\"), a type `assign-to-type`. Assigning to a parameter and to a member of a variable is accepted.")
        .onshape("yellow \"Cannot assign to constant c.\" (case 28 [C]); \"Cannot assign to constant K18.\" for a module constant, also with `+=` and for a member of it, \"... LENGTH_BOUNDS.\" for a std constant, \"... meter.\" for a std unit constant, for a local constant, for an element of a constant array and for the member of a constant box (checks 18, 18b, 18c); \"Cannot assign to enum Mode18b.\" and \"... EntityType.\" for an enum of the module and a std enum (checks 18b, 18c); the features are not hidden"),
    r!("annotation-local-variable", Info, "scope", DocDerived, "https://cad.onshape.com/FsDoc/annotations.html", "annotations.html says annotation values do not have access to function locals; Onshape 3132 accepts it and the label works.")
        .onshape("silent, works (case 05)")
        .allow_by_default(),
    r!("assign-to-type", Warning, "scope", DocDerived, "https://cad.onshape.com/FsDoc/variables.html (Variables and constants)", "Assignment target names a type (of this module or of the std library), which holds no value; reported beside the `unknown-identifier` finding for the same target.")
        .onshape("yellow \"Expected constant or enum: Vector\" beside \"Variable Vector not found.\" for the std type `Vector` (check 18b [K]) and the same pair for a type of the module (check 18c [A]); the feature is not hidden"),
    r!("unused-variable", Info, "scope", Convention, "https://cad.onshape.com/FsDoc/variables.html", "Local variable never read (prefix with `_` to silence), reported at the scope's block as Onshape does; an unquoted map key of the same name counts as a use, as in Onshape.")
        .onshape("info \"Variable unused set but not used\" (case 28 [D]), at the scope's block and not at the variable: the declaration of a named function, the `{` of a block, of a precondition or of a function literal's body, the `for` of a loop (its init variable included), the `try` of a catch (its exception variable included) (check 28b, 30 forms); none for a `const` (check 28b [H]); none for a name used as an unquoted map key (case 30 [D])"),
    r!("unused-declaration", Warning, "scope", Convention, "https://cad.onshape.com/FsDoc/top-level.html", "Non-exported top-level constant, function, predicate, enum or type that nothing in the module references (Onshape: \"Unused declaration: X\"); a reference from code that is itself unused counts. Onshape marks it from FeatureScript 1948 on: an older file gets an info.")
        .onshape("yellow \"Unused declaration: UNUSED_PLAIN_26\" for an unused plain constant, and the same for an unused function and an unused enum; nothing for a constant some (unused) function references and nothing for exported symbols (check 26); \"Unused declaration: PRIVATE_TOP\" beside the error in its initializer (check 24); non-exported `defineFeature` constants (cases 08, 40). The earlier \"silent for unused plain constants\" (cases 21 [K], 25 [F], 27, 36 [F]) came from files with red parse errors, which suppress every semantic marker. A version search on the text of check 26 (one header at a time) found the cutoff: no marker at 370, 1540, 1847, 1890, 1913 and 1930, the five markers at 1948, 2014, 2207 and 3132. So the committed corpus studios at header 1420, 708, 608 and 370 show none (differential 2a): not a matter of edited buffer against committed studio. One difference left as it is: Onshape also marks a function whose only reference is a call with a wrong arity (check 43: \"Unused declaration: twoArgs43\", the call reported beside it, while `threeArgs43`, called with the right arity, is not marked); the linter counts that reference as a use. A private constant beside exported ones in a tab that another tab imports: \"Unused declaration: scratchHidden\" in its own studio (the scratch tab of check 46, 24:7). A declaration that duplicates an import is unused to Onshape though it is referenced: yellow \"Unused declaration: opPattern\" on a local function a feature calls (check 54j), and beside every duplicate of checks 54a and 54c; an exported one is not marked (54b); at header 638 none is (54g)")
        .whole_module()
        .std_module_exempt()
        .since(1948)
        .when_older(Severity::Info, "Onshape shows no \"Unused declaration\" marker below 1948 (check 26's text: none at 1930, marked at 1948)"),
    r!("for-in-undeclared-variable", Warning, "scope", Unverified, "https://cad.onshape.com/FsDoc/syntax.html (for loops); https://cad.onshape.com/FsDoc/top-level.html (Predicates example)", "`for (x in ...)` without `var` needs an existing variable `x`; the predicate example in top-level.html omits `var`, and Onshape 3132 flags it.")
        .onshape("yellow \"Variable element not found or is not a variable.\" (case 45)"),
    r!("builtin-identifier", Info, "scope", DocDerived, "https://cad.onshape.com/FsDoc/tokens.html", "\"Identifiers prefixed with @ are reserved for functions provided by the runtime.\"")
        .onshape("silent, and works in user code: `@size => 3`, `@resize => [1, 0, 0]`, `@floor => 2` (check 13)")
        .allow_by_default()
        .std_module_exempt(),
    // ---- statements and expressions ----
    r!("unreachable-code", Info, "flow", Convention, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "Statement after return/throw/break/continue never executes.")
        .onshape("silent; runs (case 28 [F]; check 07 [B] [C] after an exhaustive if/else and after throw)"),
    r!("predicate-declaration", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "No variable declarations in a predicate, in a function precondition or in a feature precondition (a for-in loop variable and a C-style `for` header are accepted by Onshape).")
        .onshape("red \"Variable declarations are not allowed within predicates or preconditions.\" at the start of the statement in a predicate body (case 04 [A]) and in the precondition of an ordinary function (check 04b [A]); C-style for header silent (04 [C]); `const` in a function precondition silent and works (check 03 [A], 04b [C]); a for-in loop variable in a function precondition silent (04b [E]); feature preconditions: see precondition-unexpected-statement (check 02)")
        .std_module_exempt(),
    r!("predicate-side-effect", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "No assignments in a predicate, in a function precondition or in a feature precondition (a C-style `for` header is accepted by Onshape).")
        .onshape("red \"Assignment statements are not allowed within predicates or preconditions.\" in a predicate body (case 04 [B]) and in the precondition of an ordinary function (check 04b [B]); `i += 1` in a C-style for header of a function precondition silent and works (check 03 [B], 04b [D]); feature preconditions: see precondition-unexpected-statement (check 02)")
        .std_module_exempt(),
    r!("predicate-return", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "No `return` statement in a predicate or in the precondition of a function (a lambda or a function expression written inside one takes `return` as any function does).")
        .onshape("red \"Return statements are not allowed within predicates or preconditions.\" at the start of the statement in a predicate body (check 58b, the account's parser 3149); the bare and the nested form are the same statement; the precondition of an ordinary function follows the two sibling rules (04b [A] [B]) and the wording \"or preconditions\": its case, and a `return` inside a lambda written in a predicate (not reported here), are pending in tests/onshape/pending/59-predicate-return-forms.fs; feature preconditions: see precondition-unexpected-statement (check 02)")
        .std_module_exempt(),
    r!("expression-statement-no-effect", Info, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Statement types)", "Expression statement that is not a call or assignment \"probably won't have any effect\".")
        .onshape("silent (case 30 [B])"),
    r!("break-outside-loop", Error, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html (Loops)", "`break;` / `continue;` with no enclosing loop: a lambda body is not inside a loop that encloses the lambda.")
        .onshape("red \"Statement 'break' is not inside a loop.\" and \"Statement 'continue' is not inside a loop.\" in a function body, and the same for a `break` in a lambda inside a loop; silent inside the loop (check 02d)"),
    r!("non-boolean-condition", Warning, "flow", DocDerived, "https://cad.onshape.com/FsDoc/syntax.html; https://cad.onshape.com/FsDoc/type-tags.html (Booleans)", "Literal non-boolean where a boolean is required (no implicit conversion). A warning everywhere, module level included.")
        .onshape("CONFIRMED yellow \"Non-boolean operand\" (case 14, L41 and L42, in lambdas of a feature body), directly in a feature body and in a function body (check 24c), and at module level (check 24d)"),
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
    r!("pattern-instance-name-count", Warning, "flow", DocDerived, "https://cad.onshape.com/FsDoc/library.html#opPattern-Context-Id-map", "Literal opPattern transforms and instanceNames arrays have different lengths; the documentation requires one distinct non-empty name per transform.")
        .onshape("no static Onshape marker for op calls (check 43); the runtime array relation is documented and is checked here only for literal arrays")
        .runtime_contract(),
    r!("boolean-union-tools", Warning, "flow", DocDerived, "https://cad.onshape.com/FsDoc/library.html#opBoolean-Context-Id-map", "A statically known UNION target creator is absent from the tools query; UNION operates on the tools, so every target must also be included there.")
        .onshape("no static Onshape marker for op calls (check 43); reported only for fully known qCreatedBy/qUnion provenance, not dynamic queries or geometric inference")
        .runtime_contract(),
    r!("invalid-operation-body-query", Warning, "flow", DocDerived, "https://cad.onshape.com/FsDoc/library.html#opBoolean-Context-Id-map; https://cad.onshape.com/FsDoc/library.html#opDeleteBodies-Context-Id-map; https://cad.onshape.com/FsDoc/library.html#qCreatedBy-Id-EntityType", "qCreatedBy targets a UNION operation ID (which preserves the earliest tool body's identity), a body that stopped existing before the query (deleted by opDeleteBodies, or consumed as a tool of a SUBTRACTION or SUBTRACT_COMPLEMENT whose keepTools is off), or an unknown ID with a confident near-miss to a local body producer. The body is also found through a `var` that was given the query once, before the use, and what a helper of the module deletes or consumes of the bodies it is given, itself or through another helper of the module, ends them for its caller, where that is certain.")
        .onshape("no static Onshape marker for op calls (check 43); historical Part Studio CANNOT_RESOLVE_ENTITIES failures in examples 06, 08, 09 and 10 for the ID of a UNION; a deleted or consumed body rests on the library's documentation (geomOperations.fs: opDeleteBodies deletes bodies from the context, and with keepTools off the tools are consumed), regeneration not observed on those lines; the later tools of a UNION are not reported, because each merged group keeps the identity of its earliest tool and which tools merge is geometry; dynamic IDs are left unknown, and a helper's effect is concluded only from what the helper's body records exactly; a query is followed through a `var` only when the `var` was given its value once, and before the use, on a path that leads to it; what a helper deletes or consumes of the bodies it is given is carried to its calls only where the helper does that for certain: at its own top level after no exit that depends on a condition, or once for every element of an array it loops over with `for`-`in` and nothing that cuts an iteration short; through `qUnion` only, since a filter or an intersection would name only some; and not for a parameter it assigns, or whose loop variable it assigns to; a helper that calls such a helper hands the ending on to its own caller on the same conditions -- an operation in a branch or a loop it does not surely reach, a conditional exit ahead of it, an index loop or an assigned parameter leaves the caller unreported")
        .runtime_contract(),
    r!("sketch-polygon-self-intersection", Warning, "flow", Convention, "https://cad.onshape.com/FsDoc/library.html#skLineSegment-Sketch-string-map", "A literal closed 2D point ring feeding a sketch/loft helper has non-adjacent edges that cross each other (bowtie / self-intersection).")
        .onshape("runtime only: Onshape static accepts self-intersecting section tables, then regeneration fails with `@opLoft: LOFT_INVALID` / `LOFT_FAILED` (ORCA A2); beyond Onshape static. A crossed loop drawn as one sketch is another matter: regeneration makes two regions of it with their exact areas, and each extrudes (check 55 [K5]) — the failure is the loft's")
        .runtime_contract(),
    r!("loft-section-winding-flip", Warning, "flow", Convention, "https://cad.onshape.com/FsDoc/library.html#opLoft-Context-Id-map", "Consecutive sections in a literal loft section table reverse signed area (CW vs CCW winding flip).")
        .onshape("runtime only: Onshape does not auto-align flipped profile winding like OCCT, failing regeneration with `@opLoft: LOFT_DIRECTION_ERROR` / `LOFT_INVALID` (ORCA A2); beyond Onshape static")
        .runtime_contract(),
    r!("loft-section-disconnected", Warning, "flow", Convention, "https://cad.onshape.com/FsDoc/library.html#opLoft-Context-Id-map", "Consecutive sections in a literal loft section table jump laterally into disjoint 2D bounding boxes exceeding the axial step (disconnected island).")
        .onshape("runtime only: Onshape static accepts disconnected cavity islands, then regeneration fails with `@opLoft: LOFT_FAILED` (ORCA A4); beyond Onshape static")
        .runtime_contract(),
    r!("loft-section-duplicate-station", Warning, "flow", Convention, "https://cad.onshape.com/FsDoc/library.html#opLoft-Context-Id-map", "Consecutive sections in a literal loft section table have duplicate or non-monotonic axial positions.")
        .onshape("runtime only: coincident or reversed loft stations fail regeneration; beyond Onshape static")
        .runtime_contract(),
    r!("loft-section-tight-spacing", Info, "flow", Convention, "https://cad.onshape.com/FsDoc/library.html#opLoft-Context-Id-map", "Consecutive sections in a literal loft section table are spaced closer than 0.1 mm, read where the stations are lengths or bare numbers the module multiplies by a length unit (potential sliver span unless filtered at runtime); a bare number is assumed to be in no unit.")
        .onshape("runtime only: near-coincident stations caused sliver-span `@opLoft: LOFT_INVALID` unless filtered at runtime (ORCA A2/A3); allow-by-default advisory")
        .allow_by_default()
        .runtime_contract(),
    r!("loft-pairwise-span-union", Info, "flow", Convention, "https://cad.onshape.com/FsDoc/library.html#opLoft-Context-Id-map", "Loop builds pairwise two-profile `opLoft` spans and unions them instead of a single multi-section `opLoft`.")
        .onshape("mixed: pairwise span unions caused `@opLoft: LOFT_INVALID` on ORCA thumb tables (A2/A3), while succeeding on simpler prismatic tables (`INDEX_loft`); allow-by-default advisory")
        .allow_by_default()
        .runtime_contract(),
    // ---- types, enums and std signatures ----
    r!("unknown-enum-member", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations); https://cad.onshape.com/FsDoc/library.html", "`E.X` where X is not a member of enum E. An error at module level, a warning in feature bodies, preconditions and lambdas; Onshape shows no marker in an ordinary function body, where the linter still warns (the access fails when the function runs).")
        .onshape("\"Invalid enum access: BoundingType.SYMMETRIC\" yellow in a feature precondition and in a lambda of a feature body (check 11 [A]), yellow for a user enum and a std enum in a lambda at module level and directly in a feature body (check 24c [B1] [D1]; cases 33 [A] [B], throws at runtime), red at module level for all three (check 24c [C1]-[C3], 24d); no marker in an ordinary function body (checks 24b [G], 24c [A1]-[A3]); valid at header 1420 (check 11b). Differential 2a: 12 warnings in two corpus studios at header 608 whose import pins a microversion of the tab older than the one the corpus holds (the members were renamed since); Onshape shows nothing there. A limit of the import map, which holds one microversion per element, not of the rule. Through a resolved import of another tab: yellow \"Invalid enum access: ScratchEnum.GAMMA\" (check 46b), and \"Invalid enum access: T46::ScratchEnum.GAMMA\" through its namespace (check 46e). A local enum beside an imported one has the import's members: red \"Invalid enum access: BodyType.LOCAL_ONLY\" and a valid `BodyType.SOLID` (check 54l), beside Onshape's own red \"Multiple declarations for BodyType.\" at each access")
        .when_older(Severity::Info, "the member may have existed at version {N} (Onshape check 11b)"),
    r!("invalid-enum-cast", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/type-tags.html (Enumerations)", "`\"Z\" as E` / `0 as E`: only strings naming a member convert. Beyond Onshape static except in a lambda: the value is not a member of the enum.")
        .onshape("yellow `Type error: value \"PURPLE\" cannot be enum C33Color` in a lambda of a feature body (case 33 [C]); no marker in an ordinary function body, directly in a feature body or at module level (checks 24c [A4] [C4], 24d [A] [H]); the control `\"optionA\" as E` is silent")
        .runtime_contract(),
    r!("return-type-mismatch", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Functions)", "A `returns T` function returns a value whose static type cannot satisfy T, or returns without a value (undefined) where T excludes undefined. A returned value's type is read through arithmetic (`+`, `*`, `/`), a call of a function of the module (what its declarations return) and what a feature's precondition established for `definition.<p>`.")
        .onshape("runtime only: \"Return value should be number, was string\" etc. (case 32); `return undefined;` / `return;`: no marker, runtime yellow \"Function with a return type returned undefined.\" and the call throws (check 04); beyond Onshape static")
        .runtime_contract(),
    r!("call-arity", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution); https://cad.onshape.com/FsDoc/library.html", "No overload (local or documented std) takes this many arguments: \"Function f with N argument(s) not found\". An error at module level, a warning inside bodies.")
        .onshape("yellow \"Function twoArgs with 1 argument(s) not found\" (case 31 [A] [C]); the same text for a std predicate with too few arguments in a function precondition and in an if condition of a feature precondition (checks 04b, 02c [C8]); red at module level, yellow in a feature body (check 24d: `cross(1)`); removed std overloads: yellow \"Function setProperty with 4 argument(s) not found\" at 3132 and still at header 1420, where the call throws (checks 11 [C] [D], 11b); yellow \"Function skPoint with 2 argument(s) not found\" for a std `export function` called with too few arguments (check 43 [M]; check 21b), and \"Function scratchFunction with 2 argument(s) not found\" for a function of another tab resolved through an import (check 46b). Through a namespaced import of that tab: red \"Function T46::scratchFunction with 2 argument(s) not found\" at module level (check 46c [I]). No static marker for a call of a std symbol that is a `const` function literal (`export const opX = function(...)`: opExtrude with 1, 2 and 4 arguments, through an untyped or a typed parameter, in a function body and in a feature body, as a statement; opBoolean; the `defineFeature` const fCylinder: check 43 [A] [B] [E]-[G] [J] [K] [L] [N]); there the call throws at run time (case 31 [B]: \"Cannot call a function that takes 3 arguments with 2\"), so the finding is beyond Onshape static for those"),
    r!("call-argument-type", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/top-level.html (Overload resolution); https://cad.onshape.com/FsDoc/library.html", "Statically known argument type satisfies no overload's `is` constraints. Not reported for the bounds of a quantity parameter in a feature precondition, which Onshape's precondition analysis accepts as a map with or without its tag. An argument's type is read through arithmetic (`+`, `*`, `/`), a call of a function of the module and what the precondition established for a definition parameter; a call of a module function has the type its declarations agree on, and of the documented std overloads of the same name and arity.")
        .onshape("an Id joined with `~` is a string, not an Id: the editor shows nothing, the Part Studio's compile of the feature's module warns \"No matching function for qCreatedBy(string, EntityType (string))\" and the call is an execution error (check 55); runtime only, and the call throws: \"Call typed(string) does not match typed(number)\" (case 31 [D]), \"Call plane(Plane (map)) does not match plane(CoordSystem)\" (check 15 [B]), \"Call transpose(map) does not match transpose(Matrix)\", \"No matching function for regenError(ErrorStringEnum (string), string)\" (check 05); beyond Onshape static. In a feature precondition the bounds of isLength and the like are analysed by the bounds rules instead: an untagged spec map is accepted (checks 16b [D], 16c [L]) and a bad one gets Onshape's static messages (checks 16b, 16c); beside those Onshape shows nothing for the argument's type, also for a constant the bounds rules mark (check 16e)")
        .explained_by(&["bound-spec-bounds-not-map", "bound-spec-shape", "bound-spec-legacy-minmax", "bound-spec-unit", "bound-spec-unit-dimension", "bound-spec-range"])
        .runtime_contract(),
    r!("bound-spec-kind", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Quantities); https://cad.onshape.com/FsDoc/library.html#isLength-map-LengthBoundSpec", "Bound spec of the wrong kind for the quantity predicate (e.g. an AngleBoundSpec passed to isLength).")
        .onshape("runtime only: \"Call isLength(..., AngleBoundSpec (map)) does not match isLength(<any>, LengthBoundSpec)\" (case 37 [A] [B]); beyond Onshape static")
        .runtime_contract(),
    r!("unknown-definition-field", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "Key in a definition-map literal neither documented for that std function nor used by its std source.")
        .onshape("silent for skConstraint `localFirst` / `localSecond` (undocumented, used by the std source; check 14); beyond Onshape static")
        .std_module_exempt()
        .runtime_contract(),
    r!("missing-definition-field", Info, "types", Unverified, "https://cad.onshape.com/FsDoc/library.html", "Definition-map field without an \"Optional\"/\"Required if\" note missing. The docs mark optional fields explicitly; treating unmarked fields as required is an inference.")
        .onshape("silent statically; getAttributes without name works, setAttribute needs name or attribute (case 10); setAttribute / getAttributes without `name` for plain and typed attributes: no marker, works (check 01); data/onshape_facts.json")
        .runtime_contract(),
    r!("missing-conditional-definition-field", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html (\"Required if ...\" field notes)", "A field documented as \"Required if `f` is `V`\" is missing while the literal map sets `f` to `V` (e.g. opExtrude endDepth with endBound BLIND).")
        .onshape("still not testable: Onshape shows no static marker for a call of a std op whatever its definition map (check 43), and the op checks its own definition only when it runs, which needs a Part Studio with geometry and a feature that calls it; the corpus studios show nothing for the 3 findings (differential 2a)")
        .runtime_contract(),
    r!("definition-field-type", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html", "Literal value of a definition-map field conflicts with the documented field type. Literal means written out (a number, string, boolean, map or array), not computed: the std itself passes `2 * PI` where `opRevolve` documents `angleForward` as `ValueWithUnits`, so a computed value is not checked.")
        .onshape("still not testable: as `missing-conditional-definition-field` (no static marker for a call of a std op, check 43; the op checks its definition only when it runs, in a Part Studio with geometry), and the documentation describes opDraft inference options otherwise than the std source uses them (GRAMMAR_AUDIT D9); the corpus studios show nothing for the 1 finding (differential 2a)")
        .runtime_contract(),
    r!("typecheck-failed", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html (typecheck predicates); https://cad.onshape.com/FsDoc/top-level.html (Type declarations)", "Interpreter evaluation against the std library: a value tagged `as T` fails T's documented typecheck. (The docs note typechecks are not currently executed by Onshape on tagging, so this is a warning.)")
        .onshape("inconclusive (case 12): no static marker; the feature runs past `{ \"n\" : 3 } as C12Even` and `is C12Even` is true for it (PROBE 12.tagged => reached after tagging; 12.is => true), as the docs say; a run with Monitor on showed nothing, so the typecheck warning the debugging page describes is not observed; a second run with Monitor on (v6 phase 3) was not made: it needs a feature inserted in a Part Studio, which the harness does not do")
        .explained_by(&["bound-spec-kind", "bound-spec-unit", "bound-spec-unit-dimension", "bound-spec-legacy-minmax", "bound-spec-shape", "bound-spec-range", "bound-spec-integer"])
        .runtime_contract(),
    r!("bound-spec-unit", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec (also AngleBoundSpec; units module)", "A `(unitless)` key in a length or angle spec whose entries are otherwise in order fails Onshape's precondition analysis: \"Nonconforming precondition: unknown units in spec:\" at the key (the feature is hidden, without the \"precondition analysis failed\" summary). Info where the spec is only a value. A key of another dimension is `bound-spec-unit-dimension`.")
        .onshape("yellow \"Nonconforming precondition: unknown units in spec:\" at the `(unitless)` key, feature hidden: `(unitless)` alone (case 34), beside a length unit with the unitless key first or after a range, and in an angle spec (check 16f [A]-[C]); no units message where the walk over the entries fails first, a range in a later entry (check 16c [I]) or a legacy key (check 16f [F]-[H]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here, but without the \"precondition analysis failed\" summary Onshape adds for the other hiding rules (case 34), hence no `hides_feature` flag"),
    r!("bound-spec-unit-dimension", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec (also AngleBoundSpec, IntegerBoundSpec, RealBoundSpec; units module)", "A bound spec used as bounds has a key of another dimension: `(degree)` in a length spec, a length for isInteger/isReal; also the unit keys after a legacy one and `(unitless)` where the walk over the entries fails first. Onshape shows no marker; the Standard Library's typecheck of the spec requires every key to have the kind's dimension (`canBeLengthBoundSpec`: `isLength(entry.key)`; up to version 432 the same for every key but \"min\" and \"max\"), so the call fails when the feature regenerates. Info where the spec is only a value.")
        .onshape("runtime only: no static marker for `(degree)` in a length spec and for `(meter)` in isInteger (check 16f [D] [E]; 16c [J] [K]), \"Precondition failed (...)\") when the feature regenerates (onshape-case 35); the unit keys after a legacy key are not judged statically either (check 16f [F]-[H])")
        .runtime_contract(),
    r!("bound-spec-legacy-minmax", Error, "types", Unverified, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec", "Bound spec in the old `{ \"min\" : a, \"max\" : b, unit : [min, default, max] }` form: \"min and max no longer allowed (see valueBounds.fs documentation)\" at the first legacy key, once per use as bounds, with \"Expected a range\" at the call when no valid unit range precedes that key. Info where the spec is only a value; info for files older than FeatureScript 442.")
        .onshape("yellow \"definition.count: min and max no longer allowed (see valueBounds.fs documentation)\" at the key and \"definition.count: Expected a range\" at the call, feature hidden (check 09 [A]); once per call for a constant used at two and three calls, also across features, and for an inline spec (checks 16, 16b [F] [H]); no \"Expected a range\" when a valid range comes before the legacy key (checks 16b [G], 16c [G]); nothing where the spec is only a value (09 [B], 16 [D]); flagged from FeatureScript 442, clean at 432 (checks 20, 20b); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here; the same through a pipe, \"min and max no longer allowed\" at the key and \"Expected a range\" where the pipe begins (check 56b [E])")
        .when_older(Severity::Info, "Onshape accepts this form at header 432 and below (check 20b) and flags it from 442 (check 20)")
        .since(442)
        .hides_feature(),
    r!("bound-spec-shape", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec", "A bound spec used as bounds that Onshape's precondition analysis refuses, with its wording: \"Expected a range\" at the call (no valid unit range before the first bad entry, or an empty map); \"Only a unit or (unitless) allowed as a bounds map key\", \"First map entry must have a min and a max\", \"Expect bounds value to have 3 elements\", \"Expect bounds values to all be numbers\" and \"Only the first map entry may have a min and a max\" at the entry. Info where the spec is only a value.")
        .onshape("yellow \"definition.value: Expected a range\" / \"definition.value: Only a unit or (unitless) allowed as a bounds map key\", feature hidden (case 36 [C]); the same for an untagged constant used as bounds (check 16b [B] [C]); \"First map entry must have a min and a max\" for a number as first value, \"Expect bounds value to have 3 elements\" for 2 and 4 elements, \"Expect bounds values to all be numbers\", \"Only the first map entry may have a min and a max\" for a range in a later entry (check 16c); an empty map: only \"Expected a range\" (16c [F]); \"Expected a range\" also follows a range out of order (check 16d); silent: a second entry with a default only, a unit of another dimension, an untagged valid spec (checks 16b [D], 16c [D] [J] [L]), and a bad spec that is only a value (cases 36 [B] [D], check 16 [D]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here; each the same through a pipe (`definition.p->isLength(B)`), at the same marker and with \"Expected a range\" where the pipe begins: a key that is not a unit, a first value that is no range, a later entry with a range (checks 56, 56b)")
        .hides_feature(),
    r!("bound-spec-bounds-not-map", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Quantities); https://cad.onshape.com/FsDoc/library.html#isLength-map-LengthBoundSpec", "The bounds argument of isLength/isAngle/isInteger/isReal in a feature precondition is not a spec map: anything but a map literal (the argument itself, or the initializer of a top-level constant it names) or a std constant. Not judged: a name that an unresolved import or the std library without its source may declare.")
        .onshape("yellow \"definition.pA: Expected bounds to be a map\" for `isLength(definition.pA, 5)` and for an unknown name, with \"definition.pA: Expected a range\" at the call (checks 16b [A], 24b [C], 02c [C5]); the same for a string, an array, `undefined`, a call, a member or an index expression and arithmetic, and for a constant whose initializer is one of those or a merged map, marked at the constant's initializer with \"Expected a range\" at each call that uses it (check 16e [A]-[P]); a constant that a map literal initializes and a std constant are silent (check 16b [D]-[E], 16e [Q]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here; the same for `definition.p->isLength(5)`, at the argument and with \"Expected a range\" where the pipe begins (check 56b [A])")
        .hides_feature()
        .param_prefixed(),
    r!("bound-spec-range", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec", "Bound spec needs min <= default <= max, the min side judged first: \"Min should not be greater than the default\", else \"Max should not be less than the default\", each with \"Expected a range\" at the call.")
        .onshape("yellow \"Max should not be less than the default\" with \"Expected a range\" at the call, feature hidden (case 36 [A]); constants and computed elements are evaluated, and the min side is judged first: \"Min should not be greater than the default\" for [20, 10, 0], [10, 5, 20], [10, 5, 0] and through module constants, \"Max should not be less than the default\" for [0, 20, 10], each with \"Expected a range\"; a computed range in order is silent (check 16d [A]-[G]); constants accepted as values (36 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here; the same through a pipe, for [10, 1, 0] (check 56b [D])")
        .hides_feature(),
    r!("bound-spec-integer", Error, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec", "IntegerBoundSpec values must be integers.")
        .onshape("runtime only: \"Precondition failed (isInteger(...))\" (cases 35, 36 [E]); beyond Onshape static")
        .runtime_contract(),
    r!("mixed-unit-vector", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#vector-number-number-number", "`vector(...)` or `[...] as Vector` mixes unitless `number` and `ValueWithUnits` elements (or incompatible unit dimensions); element-wise `+`/`-` will fail at runtime. Reported at the call too when the arguments make the called function build such a vector (a helper that adds `origin` to `vector(0, 0, 0)`), provided every overload of that arity fails.")
        .onshape("runtime only: Onshape static accepts `vector(0, y0, 0)`, then regeneration throws `Can not add number and ValueWithUnits (map).` in `onshape/std/vector.fs` `operator+` (ORCA A1); beyond Onshape static")
        .runtime_contract(),
    r!("unit-dimension-mismatch", Warning, "types", DocDerived, "https://cad.onshape.com/FsDoc/library.html#module-units.fs", "`+` / `-` combines a unitless `number` with a `ValueWithUnits`, two incompatible unit dimensions (scalar or uniform vector), or a `Vector` with a scalar (`WORLD_ORIGIN + 1`): `vector.fs` declares `operator+` and `operator-` for two `Vector` only, so nothing takes them unless the module declares a binary operator. The dimensions come from arithmetic, a variable's last assignment, a vector's elements, what a feature's precondition established for a definition parameter, and the functions of the module: a call whose arguments make the called function's sums fail is reported, provided every overload of that arity fails.")
        .onshape("runtime only: `units.fs` defines `operator+(ValueWithUnits, ValueWithUnits)` with no `(number, ValueWithUnits)` overload, throwing `Can not add number and ValueWithUnits (map).` at regeneration (ORCA A1); beyond Onshape static. The editor marks none of these sums, in no operand order and not the compound form (check 53); for a `Vector` with a scalar regeneration was not observed: the finding rests on `vector.fs` alone")
        .runtime_contract(),
    r!("feature-missing-type-name", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations); https://cad.onshape.com/FsDoc/annotations.html", "An annotation without \"Feature Type Name\": the constant is not offered as a feature (uispec.html); Onshape shows no marker. Nothing is reported without any annotation.")
        .onshape("silent (cases 08 [B], 38 [F])"),
    r!("feature-not-exported", Error, "feature", Unverified, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "An annotated feature constant must be exported.")
        .onshape("yellow \"Nonconforming feature function 'c08NotExp': Missing export\" (cases 08 [D], 40 [A]); none without annotation (08 [A]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    r!("feature-signature", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "Feature function must take `(context is Context, id is Id, definition is map)` (checked for a constant with a \"Feature Type Name\" only); error for the wrong argument count, warning for another constraint, at the argument.")
        .onshape("yellow \"Nonconforming feature function 'c40b': must have three arguments: context, id, definition\" at `function` (case 40 [B]; check 40b [O]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here. Three arguments with other constraints: a yellow warning at the first argument whose constraint differs, whatever the arguments are named (check 40b) -- \"Nonconforming feature function 'chk40ba': third argument (the definition) must be a map\" for an untyped third argument (the std's moveFace.fs has one, in a feature without the key, where nothing is shown: [M] [N] [P]), \"...: first argument must be a context\", \"...: second argument must be an Id\"; the argument count comes first ([O]); a nonconforming signature gets no feature precondition analysis ([B] [O])"),
    r!("feature-initializer", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog); https://cad.onshape.com/FsDoc/library.html#defineFeature-function-map", "An annotated feature constant must be `defineFeature(function ...)`. Initialized through another function: \"Call must be to defineFeature\" at the callee, its precondition analysed as a feature precondition all the same; initialized otherwise: \"constant must be initialized with defineFeature(...)\" at the constant. Not reported without an annotation. A feature through the Standard Library's `defineSheetMetalFeature`, which calls `defineFeature`, is a feature like any other.")
        .onshape("yellow \"Nonconforming feature function 'chk16gg': Call must be to defineFeature\" for an annotated constant initialized through a function of the module, with \"...: precondition analysis failed\" and the parameter messages, and \"Nonconforming feature function 'chk16gi': constant must be initialized with defineFeature(...)\" for a plain function literal (check 16g [G], [I]); nothing without an annotation (16g [H]); through `defineSheetMetalFeature` the same analysis and messages as for `defineFeature` (16g [A]-[F]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    r!("feature-missing-precondition", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "An annotated feature function needs a precondition block.")
        .onshape("yellow \"Nonconforming feature function 'c40c': Missing precondition\" (case 40 [C]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    r!("unknown-feature-annotation-key", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations)", "Feature annotation key not in the documented list (Onshape ignores unknown keys).")
        .onshape("silent (cases 08, 11 [D] [F], 38 [A])")
        .allow_by_default()
        .std_module_exempt(),
    r!("feature-callback-not-found", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature annotations)", "\"Manipulator Change Function\"/\"Editing Logic Function\" names no function that is declared here or imported visibly. Not reported for a name an unresolved import may declare; with the std documentation index alone it is info where the library may export the name undocumented, an error only for a near miss of a known function.")
        .onshape("yellow \"Nonconforming feature function 'ZZ38 typos': Editing logic function missingFn not found as a symbol\" (case 38 [B]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    r!("annotation-value-type", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html", "Annotation value of the wrong literal type (a non-string \"Name\" is info: Onshape accepts it).")
        .onshape("non-string \"Name\" silent (case 41 [A])"),
    r!("unknown-parameter-annotation-key", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature parameters)", "Parameter annotation key not documented for that parameter kind (Onshape ignores unknown keys).")
        .onshape("silent (cases 11 [A]-[C] [E], 38 [E])")
        .allow_by_default()
        .std_module_exempt(),
    r!("parameter-default-type", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Booleans, Strings, Enums, isAnything)", "\"Default\" literal does not match the parameter kind / enum members (error for a boolean parameter: Onshape hides the feature).")
        .onshape("boolean: yellow \"definition.flag: Boolean parameter has non-boolean default\" (case 39 [A]); string default silent (39 [E]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here. Beyond Onshape static for an enum member (differential 2a: an import that pins a microversion the corpus lacks, see `unknown-enum-member`) and for the default of an `isAnything` parameter")
        .hides_feature()
        .param_prefixed(),
    r!("enum-parameter-not-exported", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Enums)", "Enum parameter \"must refer to an enum that this module exports\": an enum of this module must be exported, and a std enum must be in the module's export closure (own `export` items plus transitive `export import`). The enum of a namespaced import of another tab is in neither: a namespaced import does not put it in the closure.")
        .onshape("yellow \"definition.choice: Enum used as parameter type must be exported\" for a same-module unexported enum (case 39 [B]) and \"definition.endBound: Enum used as parameter type must be exported\" for `BoundingType` under a plain import of geometry.fs (check 11 [B]; check 17b: 16:32, feature hidden); silent for a transitive `export import` chain of user modules (checks 17, 17c), an exported enum of the module (checks 22, 23) and a std enum under `export import` of its std module (check 17d); the same pair for an enum supplied by a plain import of another tab of the document (check 46: 32:14, 35:30) and through a namespaced import of it, as a qualified type (check 46e: 25:30, with \"precondition analysis failed\" at 22:14); silent under `export import` of that tab (check 46d); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("max-picks-not-integer-literal", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Queries)", "\"MaxNumberOfPicks\" must be an integer literal.")
        .onshape("silent for \"2\" (case 38 [C])"),
    r!("query-filter-form", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Queries)", "A query \"Filter\" combines values of the filter enums with && || !, written out (not through a variable). Any other operand: \"Unhandled enum type X\" for a value of another enum, \"Invalid filter expression <kind>\" for a literal or a variable, \"Failed operand conversion.\" when it is part of a compound filter, and \"Invalid filter\" for the filter.")
        .onshape("yellow \"definition.edges: Invalid filter expression string\" + \"Invalid filter\" (case 38 [D]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here. Check 20h (3132): the enums a filter may combine are the documented ones, QueryFilterCompound, SMApplicationType and InContextObject; a value of another enum, a module's own included, is \"Unhandled enum type X\" (also PartStudioItemType, at 1420 as at 3132); a literal is \"Invalid filter expression\" string / number / array literal / true, a variable \"... variable reference\"; a nested bad operand gets \"Failed operand conversion.\" too. A member that does not exist is \"Invalid enum access\"; it fails the filter for EntityType and BodyType (\"Invalid string (M) for E enum found\") and for QueryFilterCompound (\"Unhandled enum value E.M\"), and did not for ActiveSheetMetal, SketchObject, SMApplicationType and InContextObject; the other documented enums were not probed for it")
        .hides_feature()
        .param_prefixed(),
    r!("uihint-form", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (UIHints)", "\"UIHint\" must be a UIHint value or an array of them; string hints (std-library usage, undocumented) must name a UIHint member.")
        .onshape("yellow \"definition.flip4: Can not convert OPPOSITE_DIRECTON to UIHint\" at the specification statement, the annotation in front excluded; string and array-of-strings accepted (case 07); \"definition.k: Can not convert NOPE to UIHint\" for a Query parameter that has a Filter (check 23d [J], [K]); nothing for the hint where the Query filter check fails first (check 23d [E]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("duplicate-parameter", Warning, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility; Arrays)", "A parameter specification can only appear once per feature; inner names unique across the feature.")
        .onshape("silent (case 39 [C])"),
    r!("precondition-condition-form", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility)", "Visibility conditions: an error (Onshape's wording) for a comparison that names no parameter in either operand (\"Could not identify parameter id in either operand of comparison in if.\") and for a predicate called with an argument count no overload takes (\"Invalid predicate in if statement condition.\"); other undocumented forms are info (`!= undefined` and predicate calls are accepted silently by Onshape).")
        .onshape("yellow \"Could not identify parameter id in either operand of comparison in if.\" for `toString(definition.flag) == \"true\"` and for `size([1, 2]) == 2`, and \"definition.ratio: Invalid predicate in if statement condition.\" for `isReal(definition.ratio)` beside the resolver's arity message (check 02c [C7] [C9] [C8]); `!= undefined` silent (case 06 [C]); the pipe form `definition.x->isReal(B)`, a predicate call `modeIsA(definition)` and a computed key `definition[\"mo\" ~ \"de\"] == E.B` all work (check 12); HIDES FEATURE for the error forms: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so they are errors here")
        .hides_feature(),
    r!("condition-references-unspecified-parameter", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility)", "Visibility condition refers to a parameter that is not defined there (never specified, specified later, or specified before with a failing specification): on its own \"Condition must refer to existing parameter.\"; in a comparison the compared-to operand is judged first (\"Operand that is compared to must be precomputable.\", also for an unknown name), then the compared parameter (\"Only previously defined parameters allowed in comparisons.\").")
        .onshape("yellow \"Condition must refer to existing parameter.\" at the start of the reference for a parameter specified later, never specified, or whose specification failed (case 39 [D]; check 02e [A]-[C], [F], [I]); in a comparison \"Operand that is compared to must be precomputable.\" at the second operand when it is an undefined parameter or an unknown name, the first operand then not judged (check 02e [E], [L]-[N]), else \"Only previously defined parameters allowed in comparisons.\" at the comparison for an undefined first operand (check 02e [D], [H], [K]); an invalid enum member access as the compared-to operand gets only \"Invalid enum access\" (check 11); a parameter specified correctly is silent, whatever failed before it (check 02e [G], [J]); feature hidden; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("quantity-missing-bounds", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Quantities)", "isLength/isAngle/isInteger/isReal parameters require a bounds argument.")
        .onshape("yellow \"Expected two arguments to function, the parameter id and the bounds\" (case 37 [C]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here; through a pipe (`definition.p->isLength()`) the notice carries the prefix of the parameter declared before it, where the linter names the pipe's own parameter (check 56b [F])")
        .hides_feature(),
    r!("precondition-unexpected-statement", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog); https://cad.onshape.com/FsDoc/top-level.html (Predicates)", "A variable declaration or an assignment statement in a feature precondition.")
        .onshape("CONFIRMED yellow \"Unexpected statement type (variable declaration)\" / \"Unexpected statement type (assignment)\" plus \"Nonconforming feature function 'chk02a': precondition analysis failed\"; the feature is not offered (check 02); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("precondition-unrecognized-statement", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "A statement of a feature precondition that is neither a parameter specification nor a conditional block: \"Unexpected statement type (try | loop | throw)\" for a statement, \"Unexpected expression type (string | number | boolean | array | map | function | box reference)\" for an expression statement. A call is judged by the call rules.")
        .onshape("yellow \"Unexpected statement type (try)\" for try, \"(loop)\" for while and a C-style for, \"(throw)\" for throw, and \"Unexpected expression type (string)\" for a string literal statement, \"(box reference)\" for a bare `definition.p;`, each with \"precondition analysis failed\" (check 02b; only the string and box reference expression kinds were observed); an `if` whose body is not a specification is judged by its statements; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("precondition-no-matching-predicate", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog; Conditional visibility)", "A precondition statement or visibility condition calls something that is not a predicate: a known function (e.g. `println`, `size`) or a name nothing is declared for: \"No matching predicate declaration for X\". The \"definition.<p>: \" prefix appears only after a parameter specification that failed. Not reported for a name that an unresolved import or the std library without its source may declare: Onshape resolves it, and it may specify parameters.")
        .onshape("yellow \"No matching predicate declaration for println\" / \"... for size\" for a call in a precondition, also first in the precondition and inside an `if` (check 02b [f] [h] [j] [m]; 02c [C1] [C2] [C4]); with \"definition.t: \" / \"definition.ratio: \" when the preceding parameter specification failed (onshape-case 41 [C]; checks 02c [C3] [C5]); \"No matching predicate declaration for flagIsOn\" / \"... for missingPred02c\" for an unknown function in a visibility condition (onshape-case 06 [B]; check 02c [C6]); feature hidden; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("lookup-table-not-identifier", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Lookup tables)", "\"Lookup Table\" must name a constant, not an inline expression: \"Lookup table expression is not an identifier\".")
        .onshape("yellow \"definition.t: Lookup table expression is not an identifier\" (onshape-case 41 [B]; check 02c [C3]: 52:57, feature hidden); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("parameter-unrecognized-type", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature parameters)", "A feature parameter specified with a type that is not a parameter kind: \"Unrecognized type\" for a standard type other than boolean, string and array (number, box, map, function) and for a name no declaration is found for (`unknown-type` reports that too). Not reported for a std name that a later version removes at a header below the cutoff, nor for a name an unresolved import or the std library without its source may declare.")
        .onshape("yellow \"definition.pNumber: Unrecognized type\" at the type name for number, box and unknown names (check 23), map and function (check 23b), \"definition.count: Unrecognized type\" for `is number` (check 19); clean at header 1521 for `definition.secondBound is SecondDirectionBoundingType;` (check 20g); feature hidden; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("parameter-non-enum-type", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Enums)", "A feature parameter specified with a declared type that is not an enum: \"Cannot create parameter for non-enum user type T\".")
        .onshape("yellow \"definition.pVector: Cannot create parameter for non-enum user type Vector\" for Vector, Plane, CoordSystem, ValueWithUnits, Path, Transform, Matrix, Id and Context (check 23) and RealBoundSpec (check 02c [C8]); silent for boolean, string, an exported enum, FeatureList, PartStudioData and isAnything (checks 23, 23b); feature hidden; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("query-parameter-missing-filter", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Queries)", "A `Query` parameter needs a \"Filter\" or the UIHint ALWAYS_HIDDEN, written `UIHint.ALWAYS_HIDDEN` or as the string \"ALWAYS_HIDDEN\": \"Missing filter and no ALWAYS_HIDDEN UI hint\".")
        .onshape("yellow \"definition.edges: Missing filter and no ALWAYS_HIDDEN UI hint\" at the spec statement, feature hidden (checks 20e, 23); silent with a Filter, with UIHint.ALWAYS_HIDDEN and with both (check 23b [D1]-[D4]), and with the string \"ALWAYS_HIDDEN\", alone, in an array or beside enum members (check 23d [A]-[C], [G], [I]); the same message for another hint, an unknown or a lower-case string, and for a constant that holds the string (check 23d [D]-[F], [H]); flagged from FeatureScript 275, clean at 255 (checks 20e, 20f); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .when_older(Severity::Info, "Onshape accepts a Query parameter without a filter at header 255 and below and flags it from 275 (checks 20e, 20f)")
        .since(275)
        .hides_feature()
        .param_prefixed(),
    r!("array-parameter-annotation", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Arrays)", "Array parameter annotation: \"Array parameter requires annotation field \"Item name\"\" at the spec statement, and \"Array parameter with MaxNumberOfPicks must have a driven query\" at that key. The \"definition.<p>: \" prefix appears only in some of Onshape's contexts (see `FeatureCx::fix_array_prefixes`).")
        .onshape("yellow \"Array parameter requires annotation field \"Item name\"\" with no prefix for a plain specification (check 23), with \"definition.items: \" when the annotation also has MaxNumberOfPicks without a driven query, when a loop follows or when an earlier parameter failed (onshape-case 11 [C]; checks 23b, 23c [A] [D] [E]); feature hidden; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("array-parameter-loop", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Arrays)", "A for loop over an array parameter that does not directly follow that parameter's specification, or over one whose MaxNumberOfPicks problem Onshape rejected: \"Array parameter not defined before loop\".")
        .onshape("yellow \"Array parameter not defined before loop\" at the loop when another specification stands between the array and its loop (check 23b [E3]), \"definition.items: Array parameter not defined before loop\" when the array had MaxNumberOfPicks without a driven query (onshape-case 11 [C]; check 23c [A]); nothing when the loop directly follows a specification that lacks only \"Item name\" (check 23c [E]); feature hidden; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("array-parameter-without-loop", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Arrays)", "An array parameter specification must be followed directly by a for loop over its items: \"Array parameter must be followed by a for loop over its items\".")
        .onshape("yellow at the spec statement when no loop follows it (check 23) and when another specification stands between the array and its loop (check 23b [E3]); silent with the loop right after (checks 23b [E1], 23c [B] [C] [E]); feature hidden; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("array-parameter-nested", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Arrays)", "An array parameter, or the loop over it, inside the loop of another array parameter.")
        .onshape("yellow \"group.inner: Cannot define an array parameter within the loop of another array parameter\" at the inner specification and \"group.inner: Cannot define an array parameter loop inside the loop of another array parameter.\" at its loop (check 23c [F]); feature hidden; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature(),
    r!("precondition-analysis-failed", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog)", "Summary at the feature constant when any precondition problem above makes Onshape hide the feature.")
        .onshape("yellow \"Nonconforming feature function 'X': precondition analysis failed\", named by the constant (cases 06, 07, 11, 34, 36, 37, 39, 41; checks 02, 02b, 02c, 09, 16, 16b-16g, 19, 23, 23b, 23c, 24b); absent beside \"Nonconforming precondition: unknown units in spec:\" (case 34; checks 16f [A]-[C]); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here"),
    r!("undeclared-definition-parameter", Info, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Feature parameters)", "`definition.x` used in the feature body but never specified in the precondition.")
        .onshape("silent (case 39 [F] [G]); a version-gated read of an undeclared parameter returns undefined, no marker (check 06)"),
    r!("lookup-table-missing-annotation", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Lookup tables)", "A `LookupTablePath` parameter without a \"Lookup Table\" annotation: \"Lookup table has no 'Lookup Table' annotation\".")
        .onshape("yellow \"definition.pLookupTablePath: Lookup table has no 'Lookup Table' annotation\" at the spec statement, feature hidden (check 23); HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
    r!("lookup-table-form", Error, "feature", DocDerived, "https://cad.onshape.com/FsDoc/uispec.html (Lookup tables)", "A table node named by \"Lookup Table\" (a constant, or a constant inside another table) without \"name\"/\"displayName\": \"Lookup table missing metadata\"; without \"entries\": \"Lookup table missing entries entry\". Marked at the node's own map. Unknown keys are ignored.")
        .onshape("yellow \"definition.pSize: Lookup table missing metadata\" for a node without displayName and \"definition.pSize: Lookup table missing entries entry\" for one without entries, also for a node nested in another table (marked there, with the parameter of the feature being analysed) (check 23b [F2] [F3] [F5]); silent for the documented form `{ \"name\", \"displayName\", \"entries\" : { key : node or map of strings } }` and for a node with an extra key (check 23b [F1] [F4]), and for the lookup-table example of this repository as a whole, a two-level table of the documented form (check 44); feature hidden; HIDES FEATURE: Onshape shows a yellow warning, but the feature is hidden (not offered in the Part Studio), so it is an error here")
        .hides_feature()
        .param_prefixed(),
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

/// How much Onshape evidence a rule's `onshape` text records. Derived from the
/// text, so it cannot drift from the evidence column of docs/RULES.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Evidence {
    /// Not tested in Onshape (no text).
    None,
    /// Tested, with an explicit gap left ("not tested", "not verified",
    /// "unverified", "inconclusive", "not testable").
    Partial,
    /// Starts with "CONFIRMED": Onshape agrees with the rule as implemented.
    Confirmed,
    /// Starts with "silent": Onshape shows no marker.
    Silent,
    /// Starts with "runtime": Onshape fails only at runtime (or never).
    RuntimeOnly,
    /// Other recorded observations (a marker with another wording or severity).
    Mixed,
}

impl Evidence {
    pub fn as_str(self) -> &'static str {
        match self {
            Evidence::None => "none",
            Evidence::Partial => "partial",
            Evidence::Confirmed => "confirmed",
            Evidence::Silent => "silent",
            Evidence::RuntimeOnly => "runtime-only",
            Evidence::Mixed => "mixed",
        }
    }
}

/// [`Evidence`] of an `onshape` text.
pub fn evidence_level(text: Option<&str>) -> Evidence {
    let Some(t) = text else { return Evidence::None };
    if ["not tested", "not verified", "unverified", "inconclusive", "not testable"].iter().any(|g| t.contains(g)) {
        return Evidence::Partial;
    }
    if t.starts_with("CONFIRMED") {
        Evidence::Confirmed
    } else if t.starts_with("silent") {
        Evidence::Silent
    } else if t.starts_with("runtime") {
        Evidence::RuntimeOnly
    } else {
        Evidence::Mixed
    }
}

/// Machine-readable form of the registry (`fscript rules --json`; the mutation
/// harness and `tools/onshape/priority.py` read it): every field of the table,
/// the behaviour flags and the Onshape evidence. A JSON array; fields are only
/// ever added.
pub fn json_rows() -> Vec<serde_json::Value> {
    RULES
        .iter()
        .map(|r| {
            serde_json::json!({
                "id": r.id,
                "severity": r.severity.as_str(),
                "allow_by_default": r.allow_by_default,
                "category": r.category,
                "basis": r.basis.as_str(),
                "tier": r.tier.as_str(),
                "doc": r.doc,
                "summary": r.summary,
                "onshape": r.onshape,
                "onshape_level": evidence_level(r.onshape).as_str(),
                "reference_version": REFERENCE_VERSION,
                "hides_feature": r.hides_feature,
                "param_prefixed": r.param_prefixed,
                "whole_module": r.whole_module,
                "std_module_exempt": r.std_module_exempt,
                "explained_by": r.explained_by,
                "when_older": r.when_older.map(|(s, note)| serde_json::json!({"severity": s.as_str(), "note": note})),
                "since_version": r.since_version,
            })
        })
        .collect()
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

    /// `fscript rules --json` carries the Onshape evidence and the behaviour
    /// flags (the debt of docs/RULES.md is invisible to tooling without them).
    #[test]
    fn json_rows_carry_evidence_and_flags() {
        use serde_json::json;
        let rows = super::json_rows();
        assert_eq!(rows.len(), super::RULES.len());
        let mut level = std::collections::BTreeMap::new();
        for (r, row) in super::RULES.iter().zip(&rows) {
            for k in [
                "id",
                "severity",
                "allow_by_default",
                "category",
                "basis",
                "doc",
                "summary",
                "onshape",
                "onshape_level",
                "reference_version",
                "hides_feature",
                "param_prefixed",
                "whole_module",
                "std_module_exempt",
                "explained_by",
                "when_older",
                "since_version",
            ] {
                assert!(row.get(k).is_some(), "{}: missing {k}", r.id);
            }
            assert_eq!(row["id"], r.id);
            assert_eq!(row["severity"], r.severity.as_str());
            assert_eq!(row["onshape"], json!(r.onshape));
            assert_eq!(row["onshape_level"], super::evidence_level(r.onshape).as_str());
            assert_eq!(row["reference_version"], super::REFERENCE_VERSION);
            for (k, v) in [
                ("allow_by_default", r.allow_by_default),
                ("hides_feature", r.hides_feature),
                ("param_prefixed", r.param_prefixed),
                ("whole_module", r.whole_module),
                ("std_module_exempt", r.std_module_exempt),
            ] {
                assert_eq!(row[k], v, "{}: {k}", r.id);
            }
            assert_eq!(row["explained_by"], json!(r.explained_by));
            assert_eq!(row["when_older"], json!(r.when_older.map(|(s, n)| json!({"severity": s.as_str(), "note": n}))));
            assert_eq!(row["since_version"], json!(r.since_version));
            *level.entry(super::evidence_level(r.onshape)).or_insert(0usize) += 1;
        }
        // The verification debt: rules with no Onshape evidence and rules whose
        // evidence leaves a gap. A change here is a recorded one (the v6 plan:
        // 3 / 10 before the live checks, 3 / 2 after them, 3 / 1 after check 16d;
        // 0 / 3 after phase 3: the two definition-map rules carry a verdict, "still
        // not testable", and `typecheck-failed` stays inconclusive.
        let count = |l: super::Evidence| level.get(&l).copied().unwrap_or(0);
        assert_eq!(count(super::Evidence::None), 0, "no evidence: {:?}", no_evidence());
        assert_eq!(count(super::Evidence::Partial), 3, "partial evidence: {:?}", partial_evidence());
        assert_eq!(level.values().sum::<usize>(), super::RULES.len());
    }

    fn no_evidence() -> Vec<&'static str> {
        super::RULES.iter().filter(|r| r.onshape.is_none()).map(|r| r.id).collect()
    }

    fn partial_evidence() -> Vec<&'static str> {
        super::RULES.iter().filter(|r| super::evidence_level(r.onshape) == super::Evidence::Partial).map(|r| r.id).collect()
    }
}
