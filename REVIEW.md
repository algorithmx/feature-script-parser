# Code review (v4 → v4.1)

Scope: all crates. Goals: no duplicated logic, no special-case hacks, a coherent module
layout, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check`
clean, and identical behaviour for the pure refactors. Behaviour was proven identical by
comparing every diagnostic (file, offset, rule, severity, message, basis) of the whole
pulled corpus (415 files, with and without an import map), the std mirror and the std
3132 snapshot (linted with themselves and with each other), plus a dump of all fixture
results, before and after each step (`tools/corpus/same.py`; runs r2b, r3, r4: IDENTICAL).
The Onshape-driven changes (checks 01–15) are listed separately at the end; they change
behaviour on purpose.

## Refactors (behaviour identical)

1. **Formatting and lints.** `rustfmt.toml` (edition 2021, max_width 140), `cargo fmt`;
   `clippy --fix` (elided lifetimes, doc-list indentation), the rest by hand. Clippy with
   `-D warnings` and `fmt --check` are clean.
2. **Rule registry metadata** (replaces parallel tables). Before: `ONSHAPE`, `PENDING` and
   `ALLOW_BY_DEFAULT` tables in rules.rs, `HIDES_FEATURE` and `PARAM_PREFIXED` lists in
   feature.rs and a `STD_MODULE_EXEMPT` list in fs-lint, each keyed by rule-id strings
   that could drift. Now: fields of `RuleInfo` set with const builders next to the rule.
3. **typecheck-failed dedupe.** Before: dropped a `typecheck-failed` finding when any
   finding whose rule id started with `"bound-spec-"` overlapped it (a prefix match on
   names). Now: `RuleInfo::explained_by` lists the explaining rules and one generic
   `drop_explained()` applies it.
4. **Recovered-tree filter without message parsing.** Before: fs-lint re-parsed names out
   of message text ("Variable X not found", backticks) to decide which unknown-name
   findings to drop on files with syntax errors. Now: `Finding.subject` carries the name
   (`Finding::about`).
5. **Severity overrides.** Six struct-update overrides (`Finding { severity: .., ..f }`)
   → `Finding::with_severity`.
6. **Unknown-name emission.** Five copies of the unknown-identifier / unknown-type
   emission (message, subject, version flag, severity) → `Resolver::unknown_name` plus the
   `NOT_IN_DOC_INDEX` constant.
7. **AST walks.** A 100-line hand-written walker in bounds.rs and an 80-line one in
   eval.rs (both collecting `as T` sites) → `ast_util::as_sites(AsScope)` on top of the
   lifetime-generic `Visitor<'ast>`. Three copies of the `defineFeature(...)` match and
   two paren-stripping helpers → `ast_util::{define_feature, is_define_feature_call,
   features, strip_paren}`.
8. **std-API flag at emission** (v4). Before: a post-pass matched message texts to decide
   which findings were about std API. Now: emission sites set `Finding.version_sensitive`.
9. **Observed-optional fields as data.** Before: `observed_optional()` in scope.rs matched
   `("setAttribute", "name")`, `("setAttribute", "attribute")`, `("getAttributes", "name")`.
   Now: `data/onshape_facts.json` (`optional_fields`, each with `satisfied_by` and its
   Onshape evidence) read by `facts.rs`; unit-tested.
10. **Bound-spec role at emission.** Before: `bounds::check` validated a spec, then walked
    back over the findings it had just pushed (`out[before..]`) to downgrade errors and
    append "[value only ...]". Now: `validate_spec` writes into a `SpecSink` that knows the
    spec's `SpecRole` and applies it as each finding is emitted.
11. **Whole-module findings.** Before: `recovered_filter` dropped findings by matching
    `"unused-private-symbol" | "unused-declaration"`. Now: registry flag `whole_module`.
12. **Duplicate predicate test.** feature.rs computed "is a predicate" inline a second
    time; it now calls `is_predicate`.
13. **Module layout.** scope.rs (1,425 lines) → `scope/mod.rs` (resolution, statements,
    expressions), `scope/calls.rs` (calls, definition fields, inference), `scope/flow.rs`
    (termination/effect helpers).
14. **Dead code.** Removed the unused `STD_API_RULES` constant, the never-read
    `Scope::function` field (and its `#[allow(dead_code)]`), and, once every check was
    resolved, the `pending` registry field, its builder, `rules::pending()` and
    `pending_rules()`.

## Reviewed and kept

* `param_prefixed` is applied in `Checker::add_param` to the findings of one parameter.
  It is registry metadata applied at a single boundary (the parameter's scope), not a
  name check, so it stays.
* Name tests that are the language or the documented API itself stay: `defineFeature`,
  `isAnything`, the quantity predicates, `UIHint`, `box`, the legacy `"min"`/`"max"`
  keys, annotation keys from uispec.html, `FeatureScriptVersionNumber` (how a std copy's
  version is read).

## Onshape-driven changes (behaviour changes on purpose; checks in tests/onshape/checks)

* Version policy per rule (`when_older`): existence findings for std API are info in files
  older than the std copy (11b); `call-arity` is not version-sensitive (11b); near misses
  keep their severity.
* `map-key-shadows-variable` is an error with Onshape's text and covers std/module
  functions (11). `expected-type-declaration` is a new warning (15). The enum-access text
  follows Onshape (11). Computed keys are accepted as conditions (12).
  `builtin-identifier` and `enum-trailing-comma` are allow-by-default (10, 13).
* `precondition-unexpected-statement` (error, hides the feature) replaces predicate rules
  in feature preconditions (02). `const` is accepted in function preconditions (03).
  `return-type-mismatch` for undefined uses Onshape's runtime text (04).
  `call-argument-type` wording follows Onshape (05). `undeclared-definition-parameter` is
  info (06).
* `bound-spec-legacy-minmax` is an error where the spec is used as bounds, also through a
  constant, with Onshape's text. It is info where the spec is only a value and in older
  headers (09, 09b). A constant used by a precondition now counts for
  `precondition-analysis-failed`.
