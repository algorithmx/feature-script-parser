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

## v5 (Phases 0–5, 2026-12-07; no Onshape sessions — new behaviour is not tested in Onshape)

*Tested in Onshape in the v6 round below; where a v5 statement is superseded, the v6 section says so.*

Phase 0 (harness) and Phases 1–5 of the v5 plan (retired: `docs/retired/v5-plan.md`).
Behaviour changes, each gated on the corpus
(`tools/corpus/same.py` against `runs/v5base` / `v5basemap`, errors and warnings unchanged)
and on the golden tests:

1. **`Expected a range` companion (check 09).** The legacy `"min"`/`"max"` bound-spec
   finding now has a second `bound-spec-legacy-minmax` finding at the quantity predicate
   that uses the spec as bounds (`BoundUses` records the call span; inline specs get it too,
   a position Onshape did not show). Same rule, so `when_older` and the feature-hiding
   policy apply. Registry `when_older` note records the 442.0 evidence (mirror
   `valueBounds.fs` commit a52c793c). Corpus: only new infos, all in files with headers
   below 442 (33 per models set; 2 errors / 23 warnings unchanged).
   *Known limitation:* one companion per spec, at the use site `BoundUses` already kept for
   the parameter prefix (the first predicate call for a constant, the last for an inline
   spec). A legacy constant used as bounds at several calls therefore gets one companion,
   not one per call — 7 such constants in the corpus (`MY_LENGTH_BOUNDS` ×3 in
   end-flange.fs, `SURFACE_PARAMETER_BOUNDS` ×3 in enhancedplanes.fs, and 5 more at two
   sites). Per-site companions would need a per-site parameter name; Onshape was only
   observed with a single use site (check 09), so this stays as the plan specified.
2. **Enum parameter types and the export closure (check 11).** `ModuleModel::export_closure`
   (own `export` items plus transitive `export import` via `StdGraph::exports` /
   `Resolver::exports`; `None` without a std copy or with an unresolvable `export import`).
   `enum-parameter-not-exported` now also fires when the enum comes from the std graph or a
   resolved import and is not in the closure, and it is emitted inside `add_param`, so the
   message finally carries Onshape's `definition.<param>: ` prefix (previously pushed before
   the slice was taken — no test pinned it; the golden test now pins 28:32). `PKind::Enum`
   carries the type span for that. Corpus: identical (no model flags; the candidate
   parameter specs all sit behind `export import` chains or unresolved imports — inspected:
   profile-fs.fs, extrudevertex-fs.fs, circular-pattern.fs, text-fs.fs).
3. **Undeclared names.** `assign()`: a bare-name target declared nowhere is an
   `unknown-identifier` even under unresolved imports (an import cannot provide a variable;
   info in doc-index-only mode, warning otherwise), and a std/resolved-import
   constant/function/predicate target is `assign-to-constant`. The target is resolved through
   `reference(name, span, must_exist = true)`, which skips only the unresolved-import
   relaxation, so the wording, near-miss hint (warning, not version-sensitive), doc-index
   severity, `@`-builtin handling and annotation-local check are exactly those of an unknown
   read — an earlier hand-rolled message block diverged on all five and was replaced in
   review. New rule `likely-undeclared-variable` (Warning, unverified, not version-sensitive)
   for a lowercase non-callee, non-ALL_CAPS read that no resolved import supplies, in the
   opaque branch of `reference()` after the near-miss and annotation-local checks (the
   annotation-local check now also applies under unresolved imports); it records its subject
   (`.about(name)`), so the recovered-tree filter drops it for names the text declares
   somewhere, like `unknown-identifier`. Mutation recall (`runs/mutation-v5p4`,
   `runs/mutation-v5p4map`, 40 mutants per class): `undeclared-variable` 40/40 and
   `assign-undeclared` 40/40 detected (was 23/40 and 23/40; with the map 33/40 and 31/40);
   `control-reformat` still silent.
   *Triage of every corpus hit on the 58 mapped models with unresolved imports* (3 unique
   findings, 9 across the set files): `profileLookupTable` (profile-fs.fs:46, a
   `"Lookup Table"` annotation value), `aerofoilTable` ×2 (profile-generator.fs:139, 406,
   `getLookupTable` arguments) — all three are constants that live in the unresolved
   imported tab: **0 true, 3 false**. Without the map: 45 unique findings in 13 files, all
   the same two idioms (shared constants of multi-tab documents such as `emptyQ`,
   `mcAxisTypeToAngle`, `cp*Ids`; lookup-table constants such as `tSlotTable`,
   `beamProfileTable`). The Warning default is kept (0 true positives is one idiom-heavy
   corpus; the list above is the record for revisiting it).
   *Version policy measurement (3c, no change made)*: 94 corpus infos are version-lowered
   (`unknown-identifier` 15 in 10 files, `unknown-enum-member` 8, `unknown-type` 2,
   `unknown-std-module` 2, `bound-spec-legacy-minmax` 67); that many would be warnings (or
   errors) if such findings kept the rule's default on older files.
4. **Sketch coverage (plan §4).** `pass/sketch_coverage.fs` calls newSketch, isIdForSketch,
   canBeSketch, skArc, skBezier, skEllipse, skEllipticalArc, skFitSpline, skImage, skPoint,
   skPolyline, skRectangle, skRegularPolygon, skText and the query.fs sketch queries;
   `fail/sketch_api_errors.fs` pins arity, argument-type, unknown-field and missing-field
   diagnostics; a fixture-harness test fails when a documented `sketch.fs` symbol is
   referenced by no fixture. Snippets written for this repo from the documentation.
5. **Remaining imports.** `tools/corpus/UNRESOLVED_IMPORTS.md` lists the 63 unresolved
   element ids (26 under 16 external documents, 37 same-document ids in 27 pulled
   documents) for a later pull.

## v6 (Phases 0–5, 2026-12-07; live Onshape at parser 3132 — the plan is retired at `docs/retired/v6-plan.md`)

Every rule now carries recorded Onshape evidence (0 without, 3 with a gap), from 70 check files
run through the harness in the verification document, 49 corpus studios opened read-only and
90 mutants through the uncommitted buffer. The session expired before the last step; the work
stopped there (the plan forbids touching credentials), and a second session ran the rest once
the owner had signed in (item 8). Three studio writes in the whole round, each in a scratch tab
of the verification document that was deleted afterwards; third-party documents were only read.
What is left is run-time observation (`tests/onshape/pending/README.md`).
Behaviour changes, each gated on the corpus (`tools/corpus/same.py`) and on the mutation gates
(the previous gates' own 974 + 974 mutants re-linted with the final binary: **0 statuses
changed**, `runs/mutation-v6p4-relint`, `runs/mutation-v6p4map-relint`; again after the second
session and after the memory fix of item 9, `-v13` and `-v14`: same statuses, same fields):

1. **`unused-declaration` is version-sensitive: cutoff 1948.** The corpus studios where the
   linter alone warned were at header 1420, 708, 608 and 370, and a version search on the text
   of check 26 (ten headers, one at a time) found Onshape's marker absent up to 1930 and present
   from 1948. Below 1948 the finding is an info that says so (registry `since(1948)` +
   `when_older`). Corpus: 6 warnings → 6 infos, nothing else moves. One difference is recorded,
   not changed: Onshape also marks a function whose only reference is a call with a wrong arity
   (check 43, `twoArgs43`); the linter counts the reference as a use.
2. **`likely-undeclared-variable` is an info** (basis `convention`). The v5 record (0 true / 3
   false) was decided again on the list after phase 4 rebuilt the import map: 1 finding left
   (`profileLookupTable`, profile-fs.fs:46, through an import of a document the session cannot
   read), 0 true in all 3 sites, and Onshape marks none of them in the committed studios
   (differential 2a). Onshape does mark a really undeclared name yellow (checks 19, 19b): that
   marker is kept on the record as `"onshape": "warning"` beside the linter's info. Corpus: 3
   warnings → 0 with the map (51 → infos without it).
3. **An uploaded tab is not an unresolved module.** A namespaced import whose only use is
   `NS::BLOB_DATA` or the namespace as a value is an image, CSV, JSON or TEXT file
   (`ast_util::ns_uses`, `NsKind::Element`): no `unresolved-import`, and `NS::other` stays
   `unresolved-import`. Phase 4 read the 63 ids the map could not resolve: 42 BLOB elements, 4
   Feature Studios of other documents (fetched), 1 Part Studio, 16 ids of documents the session
   cannot read. Unresolved sites on the corpus: 78 → 25 with the map, 155 → 112 without.
4. **Corpus, before and after** (`runs/v6map` → `runs/v12map`): errors 0 → 0, warnings 42 → 39,
   infos 301 → 256. The new warnings are in the fetched studios and are real: `duplicate-map-key`
   ×4 (an aerofoil database of 3.4 MB), `call-arity` at kerf-compensation.fs:70
   (`getSortedFaceList` with 3 arguments at header 505: the std copy has 4), `use-before-declaration`
   at minimumbox2d.fs:53.
5. **Differential scorecard** (`tests/onshape/differential/`). 2a, 49 studios read-only: Onshape
   shows no marker the linter does not report (0 of 12); 33 linter warnings stand where Onshape
   shows nothing, every one classified — 16 because an import pins a microversion older than the
   one the corpus holds (the import map has one per element), 8 std copy version gaps, 4 true at
   run time, 4 doc-derived, 1 documentation inaccuracy (D10). 2b, 90 mutants: of the 82 Onshape
   can see, it reports 72 and the linter reports the same 72.
6. **Evidence without a behaviour change.** Case 42 [A]–[C] confirmed unmasked (check 42b);
   `call-arity` on a std `const` function literal has no static Onshape marker, whatever the
   arguments (check 43: the call throws at run time); the documented lookup-table form is clean
   (check 44); a Part Studio import is "Module not found for import" (check 45); a transitive
   `export import` chain is silent (checks 17, 17c). The two definition-map rules are recorded
   as still not testable, `typecheck-failed` as inconclusive.
7. **Tooling.** `tools/corpus/mutate.py` materialized every candidate mutation as a full copy
   of its file; with the 3.4 MB studio in the base it grew to 60 GB and the machine's OOM killer
   ended the run three times. It now samples while a generator runs (`--site-cap`, default 400)
   and has `--relint RUN_DIR` to re-lint a recorded run. New: `tools/onshape/rebuild.py` (an
   `expect` list after a header edit moved the lines), `differential.py`, `fetch_imports.mjs`,
   `tools/corpus/unpack_imports.py`, and a page lock (`H.lock`) for read-only opens.
8. **Second session: the import of another tab of the document.** Checks 43, 44 and 45 were
   recorded with their final header. The page refuses to create an element over REST, so a
   scratch Feature Studio of the verification document was created from the UI menu, filled and
   committed ("Commit"), imported by checks 46–46e, and deleted from its context menu; its text
   is kept as `checks/8770b48d11b4d96b689411cf.fs`, so the checks resolve offline. A plain
   import resolves the tab's exported names and gives the linter's own markers with Onshape's
   texts and colour (46, 46b); an enum the tab supplies as a parameter type gets the check 11
   pair (46), and nothing under `export import` (46d). A namespaced import is silent in Onshape
   and its names resolve, but a member the tab does not export is a red Onshape-only error
   ("Variable T46::scratchHidden not found.", 46c), as is the "must be exported" pair behind a
   qualified type `is T46::ScratchEnum` (46e): the linter reports nothing there, a namespaced
   import being opaque to it even where its file resolves (a known limit, on the record). An
   import whose version does not exist is accepted without a notice (46c). No behaviour change;
   `unresolved-import` leaves the gap list (4 → 3 rules with a gap).

9. **Found while gating, and fixed: the linter kept about 155 MB per linted file that has a
   closed constant `as T` cast.** A step-by-step probe (a temporary test, removed) put every
   other pass at 37 MB across calls; `eval::check_typechecks` added 155 MB per call and released
   none: it creates an interpreter with the std library loaded for each file, and the
   interpreter's `ModuleEnv`s hold each other through `Rc` (the std library's circular imports),
   so they outlived the interpreter. A second probe showed that an explicit release lets the
   next file reuse the memory. The fix: `Interp::release_modules` (empties every loaded module
   environment; `try_borrow_mut`, so it cannot panic from `Drop`), called by a `Drop` impl on
   the linter's `Evaluator`; a regression test in `fs-interp` frees a two-module import cycle
   after the call and fails without it. Effect: one such file linted 8 times in one run 1458 →
   203 MB; the std copy alone 1221 → 125 MB; the corpus 8 GB → 263 MB, so every gate runs under
   the 6 GB limit again (the corpus gate had needed a 24 GB one, one process). Not a behaviour
   change: same corpus diagnostics as the binary the gates ran on (`same.py v8 v14`, `v8map
   v14map`), and the 974 + 974 + 90 recorded mutants re-linted with the fixed binary give the
   same statuses and fields as before (`runs/mutation-*-v14`). The 2026-12-08 audit below
   extended the fix: the overload cache held its own cycle and `Interp` now releases on its own
   drop (M01, M02), and the corpus peak came down to 161 MB.

*Known limitations.* The import map holds one microversion per element; the linter has one std
copy (v2960); a namespaced import is opaque to the linter even where Onshape marks its members;
definition-map rules and case 12 with Monitor on were never observed at regeneration (a
feature inserted in a Part Studio). *Final verification* is in the retired plan.

## Memory audit and remediation (2026-12-08)

The full static audit is `docs/MEMORY_AUDIT.md` (16 items + 2 crash-class recursion notes).
Eight subagents inspected every item; 12 were fixed with guardian tests, 4 are justified skips
(M03 closure cycle — every fix route breaks by-reference closure semantics; M10 harness state —
bounded per call today and the fix would corrupt the completion detection in untestable
live-session code; M15 per-std-copy graphs — bounded by directories on disk, not run size; M14's
measure.py — verified strictly sequential). Every guardian test was proven to fail on the
pre-fix code. The notable fixes:

- Interpreter ownership: the overload cache is released with the modules, and `Interp` itself
  releases on drop (M01, M02) — no caller can leak the loaded library anymore.
- Hostile input can no longer hang or exhaust the linter (a close-up review of the caps the same day closed three holes they left: `@repeatString` is capped by bytes, `@concatenateArrays`/`@mergeMaps` by elements): an evaluation fuel budget
  (`EVAL_STEP_LIMIT`, per site) and 1M-element caps on the size-taking builtins (M04); a
  module function that shadows a std typecheck predicate is a documented, bounded limitation.
  The lexer caps diagnostics at 500 and excerpts oversized literals (M05); near-miss hints cut
  off above 256-char identifiers with rolling-row edit distance (M08).
- Bounded growth: the import export-cache is per-analysis, so edits to imported tabs are seen
  (M07); `mutate.py` no longer retains every base file's AST dump for the run (byte-identical
  outputs, golden-pinned) and the corpus tools take `--jobs` (M06, M14).
- Smaller footprint: boxed AST variants cut `Expr` 136 -> 80 B and `Stmt` 528 -> 128 B (M12);
  lint diagnostics borrow their constant fields (M13); the bounds evaluator is lazy (M11);
  stub-kernel recording is capped (M09); the example clones no subtrees (M16).

Verification on the combined tree: fmt and clippy clean; **121 tests pass** (23 new, after the
same-day close-up review completed the M04 caps and added three guardians); corpus
diagnostics byte-identical to the pre-audit binary (`same.py v14 v15`, `v14map v15map`:
IDENTICAL); the 2,038 recorded mutants re-linted: 0 statuses and 0 field changes; the 70
Onshape check records verify unchanged. Corpus peak memory: 8 GB before the 2026-12-07 leak
fix, 263 MB after it, **161 MB** now. R1/R2 (interpreter and parser recursion depth) are the
remaining crash-class items, deferred to a future hardening pass.
