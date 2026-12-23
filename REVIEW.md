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

## Example-round remediation (2026-12-11)

All 19 ignored example-round probes were reproduced before editing and now run normally: the suite has 52 passing tests and zero ignored. The implementation is grouped by mechanism rather than by example:

1. **Finding identity and effective declarations.** Resolved spec spans drive bounds suppression; independent legacy-minmax findings are preserved. SARIF fingerprints include messages. Runtime value/kind/enum lookup uses last declarations while declaration/overload analysis stays source-ordered. Adjacent duplicate initializers control info/warning severity, and imported-constant collisions are errors only for resolved unqualified exports.
2. **Run outcome projection.** Configured std metadata is independent of file readability. SARIF includes file-failure/truncation notifications and run metadata without changing the JSON schema. All std-option usage errors exit 2 on `lint`, `eval`, and `std-check`.
3. **Operation/query relations.** A focused `operations.rs` pass handles literal pattern cardinality, provable UNION target/tools mismatches, and non-producing/misspelled operation IDs. Dynamic operations, consts and producers are not static evidence; alias resolution is cycle-safe. Existing Onshape-confirmed `enum Color`, `function tag`, and operators guided the imported-collision scope to constants, avoiding false positives.
4. **Recursive std metadata.** The extractor preserves nested `<ul>` field rows and optional map groups. Definition-field checking recurses with per-level requirements and current-to-ancestor conditions; `PartingLineSides` resolves through a unique case-insensitive match. Const function literals share fact collection with named functions. The `referenceEntityDraftOptions` waiver is value-aware and leaves explicit `inferReferences:false` intact.

Final whole-branch review added five conservative hardening fixes: conditional producers are unknown, opaque helpers and tied ID suggestions are silent, local declarations can shadow operation names, present-unknown conditions never fall through to ancestors, and the 3132-specific checks run only when that snapshot is available. A small tracked `std-draft` fixture keeps const-fact testing reproducible. Feature definitions are excluded from ordinary imported-constant collisions after corpus evidence showed `extendSurface` and `measureDistance` are accepted.

Debug workspace tests and clippy pass. The generated index changes only the four symbols containing its 20 nested rows. Original examples are unchanged. The final whole-branch independent review found no remaining issues. The complete gate passed: debug and release tests, 76 recorded Onshape checks, both `v20` corpus baselines, all three `v19` mutation suites, and peak RSS 166,784 KiB. The workspace also passes with Rust 1.85. Live Onshape was not rerun during remediation.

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
   is kept as `checks/496837450ae53b0b1f5abc67.fs`, so the checks resolve offline. A plain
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

## Depth limits (2026-12-08; the plan is retired at `docs/retired/depth-limits-plan.md`)

The two crash-class items the memory audit left open (R1, R2) are closed with the evidence the
plan asked for: every boundary checked from both sides in child processes on the documented
2 MiB stack, in debug and release builds; the corpus, the import-mapped corpus and the three
recorded mutation suites replayed with the final binary; limits, stack figures, profiles, peak
RSS and the run directory recorded in `docs/MEMORY_AUDIT.md` (R1-R3 outcomes and section 9). A
third item of the same class (R3) was found on the way and is recorded, not fixed.

1. **The parser refuses trees deeper than 128 levels (R2).** Every node the parser builds
   carries its height (`H<T>`), counted in nested `Expr` + `Stmt` + `Block` nodes, and descent is
   counted at every recursive step, unbraced statements, unary and assignment chains and lambda
   bodies included. Over the limit the parse fails with a spanned error that names it (the whole
   refused construct where it was too tall to build, the token where descent stopped far past
   it); `parse_module_recovering` substitutes an empty statement and keeps the next declaration.
   The corpus's deepest file is 33, so nothing recorded moves: AST and diagnostics are
   byte-identical to the previous parser on 2,875 repository files at the default limit and on
   12,000 random and mutated inputs with the limit off. The consumers needed no change for 128
   except one: at that depth the interpreter's evaluation used 3113 KiB in debug, so its frames
   were restructured (item 2) to 1302 KiB; the parser itself uses 1283 KiB, the linter 1284 KiB,
   of the 1536 KiB budget (release: 661 and 662 KiB). Gates: `fs-syntax/tests/limits.rs` (9
   tests: both sides of every shape at small budgets and at the default, the error's span, what
   recovery keeps, an 800-tree property that a tree is accepted exactly when it is no deeper
   than the limit, wide and long files, and 22 inputs 300,000 levels deep in a child process on
   the documented stack), `fscript/tests/limits.rs` (4: `check`, `dump`, `lint --format json`
   with the recovered-file count, span and exit status; a tree at the limit passes every
   command), `fs-lint/tests/limits.rs` (the consumer gate).
2. **The interpreter stops at 64 nested calls and forced constants, and at three quarters of
   the documented stack (R1).** The old limit of 2000 could never be reached on a small stack:
   a level of recursion cost 17-55 KiB in a debug build, so it stood for 34-110 MiB. Two bounds
   replace it. `DEFAULT_MAX_CALL_DEPTH` = 64 counts calls and forced top-level constants
   together (forcing is checked in `force_global`, the separate path the audit named); the
   standard library needs 6. A probe in `eval`, `exec_block` and `force_global` stops an
   evaluation that has used more than `DEFAULT_STACK_BUDGET` (1,572,864 bytes) below its
   outermost entry, which is what keeps a raised limit safe: with the limit off, every kind of
   recursion ends in an error on the documented stack. To make 64 fit, the evaluator was
   restructured: one call site per dispatch in `expr.rs` and `stmt.rs` with a function per kind,
   and a pipe evaluated without cloning its tree. A level now costs 7.8-21.1 KiB in debug
   (1.6-6.2 in release) and the deepest probe at 64 uses 1319 KiB (388 in release). The depth
   error is catchable like any runtime fault, so a `catch` sees it once and the levels above
   finish. Gates: `fs-interp/tests/limits.rs` (9: the depth each of 14 kinds of recursion nests,
   found by search; the default's own boundary on a 2 MiB thread within the budget, in a child;
   a lower limit; a raised limit stopped by the probe in a child; a larger stack and budget;
   recovery; a kernel callback; the per-level table).
3. **An evaluation that stopped leaves the interpreter ready for the next one.** After a
   recursion refused at the depth, or a chain of constants refused while being forced, the same
   interpreter evaluates a known-good expression at once: no call in progress, the module
   context back to the caller's (`@getLanguageVersion()` says `2` again after running code of a
   module at 1720), and the constants are evaluated on their next use. The same holds when a
   kernel builtin panics through an entry point (the linter's `catch_unwind`): each public entry
   point now runs through `Interp::entered`, and the kernel is put back even then. This closes
   the audit's open question 4; before, a panic left `call_stack` and `current_module` unrestored
   and dropped the kernel. Gates: two tests in `fs-interp/tests/limits.rs`.
4. **A cyclic value has a finite text, and other values print as before.** `Display` and `Debug`
   follow a box once per path of writing: a box that contains itself, directly or through other
   boxes, arrays or maps, prints `box(...)` where it is reached again; a box that is merely
   shared prints in full each time, inside a cycle or not. `@print`, `to_fs_string` and an error
   that quotes the value go through the same code. A build of the previous implementation
   printed 18 ordinary values (nested arrays and maps, quoted and escaped strings, tagged
   values, enums, nested and shared boxes); the new code prints the same bytes. Found while
   comparing: a tagged string inside a container had lost its quotes in a first rewrite; fixed,
   and pinned. Gate: `fs-interp/tests/cyclic_values.rs` (3).
5. **The linter reports nothing for a site that stopped, and still reports the next one.** A
   module function that shadows a std typecheck predicate and recurses forever, and a chain of
   201 constants forced by a typecheck site, yield no `typecheck-failed`; a later genuine
   failure in the same file does, and a short chain still evaluates. Before the change the
   recursion ran on to the old limit of 2000 levels, more than a 2 MiB stack holds in either
   build. The per-site fuel budget is untouched. The corpus is
   insensitive to the limit: the corpus lint and all three mutation suites replay byte-identical
   with the call depth at 0. Gates: `fs-analysis/tests/eval_limits.rs` (3), `eval_fuel.rs`.
6. **Found, recorded, not fixed: R3.** A value made deep by a loop (`a = [a]`, 300,000 times)
   is dropped, compared and written by recursion, and neither bound sees it: no call recurses
   and the tree is a few nodes deep. `fscript lint` on such a file aborted with a stack overflow
   on the tree before these changes. Recorded in `docs/MEMORY_AUDIT.md` with the reproducer and
   a fix direction; left for the next hardening pass.

*Known limitations.* In a debug build a recursion of 64 levels that combines the heavy shapes
(a loop inside `try` around a call several operators deep) reaches the stack probe before the
depth, so the error is the stack one; it is the same kind of usable result. A linter site that
forces more than 64 constants no longer produces a speculative finding (none recorded did).
A far deeper construct is reported with its whole span, which can be megabytes. R3 is open.

*Verification* on the final tree, run directory `runs/hardening-mP6iOR1t`: `cargo fmt --check`
and `cargo build --release --locked` clean; **150 tests pass in debug and 150 in release** (29
new); the Python corpus tests pass; 70 Onshape check records verify unchanged; the corpus lint
gives the six reports in each map mode byte-identical to `runs/v16` and `runs/v16map`; the
974 + 974 + 90 recorded mutants re-linted with the final binary give `results.json` identical
to `runs/mutation-v6p4-v16`, `runs/mutation-v6p4map-v16` and `runs/mutation-p2b-v16`. Peak RSS
of one lint process over the 142 mapped models: 165,372 KiB (165,252 and 165,408 before).
Clippy: the inventory against the starting tree has 0 findings introduced and 3 resolved
(415 -> 412); `cargo clippy --workspace --all-targets -- -D warnings` still stops at the
pre-existing findings of the separate lint migration (138 errors in `fs-syntax`'s library
code, 141 before). Nothing was committed.

## Namespaced imports of a resolved tab (2026-12-08)

The one diagnostic gap the depth-limits round had queued: a namespaced import of another
Feature Studio stayed opaque for the linter, even when its file resolved. Onshape marks what
such an import does not provide (checks 46c, 46e), and the linter reported nothing.

1. **A namespace that resolves is read like a plain one.** `ModuleModel` knows four kinds of
   namespace: the standard library, an uploaded tab (`BLOB_DATA` only), a tab of the document
   that resolves (`NsKind::Local`) and one that does not (opaque). A resolved tab contributes
   its exported names, so `NS::x` is checked against them.
2. **A member the tab does not export is an unknown name.** `unknown-identifier` with Onshape's
   wording: "Variable T46::scratchHidden not found." for a value, "Function T46::scratchFunction
   with 2 argument(s) not found" for a callee (check 46c [E] [G] [I]). The columns are the ones
   Onshape marked: 26:27, 27:28 and 28:26.
3. **A call is checked against the tab's own signature.** `call-arity` reads the declared
   parameters of the tab's function, so a call with the wrong number of arguments is reported
   with the namespace in the name, the way Onshape names it.
4. **An enum of the tab is known.** `NS::Enum.M` is checked against the tab's enum members
   ("Invalid enum access: T46::ScratchEnum.GAMMA", check 46e), and `definition.p is NS::Enum` is
   an `enum-parameter-not-exported` with the `definition.<p>: ` prefix and the
   `precondition-analysis-failed` companion (check 46e, 25:30 and 22:14).
5. **What did not change.** A namespace that does not resolve stays opaque, an uploaded tab
   provides `BLOB_DATA` only, and the standard library's namespaces are as before. The corpus is
   unaffected: of its 44 namespaced imports, none resolves (42 are uploaded tabs, 2 are tabs the
   corpus cannot read), and the six corpus reports in each map mode are byte-identical to
   `runs/v16`.

*Verification.* `crates/fs-lint/tests/fixtures.rs` (a new fixture, `fail/namespaced_import.fs`,
with the tab it imports beside it: a file named by an element id is not a fixture of its own,
the convention of the Onshape check files). `crates/fs-lint/tests/onshape_golden.rs` pins the
three findings of check 46c and the three of check 46e; their `expect` lists were written from
the recorded Onshape notices (`tools/onshape/check.py propose`/`accept`), and
`tools/onshape/check.py verify` is green on 70 checks. The registry evidence of the five rules
concerned was updated and `docs/RULES.md` regenerated. The corpus and the three mutation suites
are byte-identical to `runs/v16`.

## Deep values (R3, 2026-12-08)

The last crash-class item of the memory audit: a value that is deep by nesting — a loop that
builds `a = [a]` — was dropped, compared, hashed and written by recursion, and none of the bounds
of R1 and R2 saw it (no call recurses; the tree of the program is a few nodes deep). Linting the
audit's reproducer aborted with "thread 'main' has overflowed its stack".

1. **Dropping a value does not recurse.** `Value` has a `Drop` implementation now: the children
   of a container are taken out and dropped from a worklist. Only the sole owner of a container
   drops its contents, so the children are there only then; a shared container keeps them and
   its last owner takes them.
2. **Comparing two values does not recurse.** The two are compared from a stack of pairs.
3. **Hashing a value does not recurse.** The bytes are written from a stack. A map's hash is the
   sum of the hashes of its entries, so the sums of the maps inside a value are collected first
   and settled from the deepest one up; the bytes are the same as the ones a recursive walk
   would write, in the same order.
4. **Writing a value does not recurse.** The containers are written from a stack of frames; the
   text is the same as before, byte for byte.
5. **No limit is added to the nesting of a value.** An evaluation that builds a deep value still
   builds it, and the value it builds is the same. Only the four operations changed.

*Known limitation.* The bytes of a value are written from a stack, but the value itself is
copied into the frame that writes it (a copy of the `Rc`, not of the contents). A value deep by
nesting therefore costs a stack of frames and a copy per level — the heap, not the native
stack.

*Verification.* `crates/fs-interp/tests/deep_values.rs`: a value 50,000 levels deep, of each of
the three kinds that nest (an array, a map, a box), is written, compared, hashed and dropped on
the documented 2 MiB stack in a child process, in a debug build as in release;
`crates/fs-lint/tests/limits.rs` lints the same file. Both fail on the pre-fix code — the child
dies with SIGABRT — and pass on the final one. The ordinary representations are unchanged: the
18 values `crates/fs-interp/tests/cyclic_values.rs` pins are byte-identical. The audit's
reproducer (300,000 levels) now lints to a `typecheck-failed` warning instead of aborting.

## The live session of 2026-12-08 (checks 47-52)

Six grammar questions the linter had no answer for, asked in a signed-in Onshape FeatureScript 3132
session (the verification document of the earlier rounds; the probe confirmed the account's parser
is 3132, the reference version). Each question is a new check file with its record in
`tests/onshape/checks/results.json`; `check.py verify` is green on 76 checks.

1. **The bracketed form of a type declaration exists.** `type X [1] typecheck Y;` is accepted by
   Onshape, and so is a fraction, a zero and a number beyond the parser's version — the number is
   not a version. Empty brackets are refused ("missing NUMBER at ']'"), a name too. The parser
   accepts the form now and reads the number without keeping it: what it means was not observed.
2. **`export annotation { ... }` is refused by Onshape too**, with the same expected-token list the
   linter's parse error names. The two agree.
3. **The statement form of `switch` (arms separated by `;`) does not exist**: Onshape refuses it
   where the linter refuses it.
4. **`typeconvert` is a top-level declaration form**, though nobody knows which: the expected tokens
   of check 48 name it beside `enum`, `type`, `function`, `predicate`, `operator` and `const`. As a
   name it is refused, as the linter refuses it.
5. **A `\\u` escape that is half of a surrogate pair is accepted.** tokens.html requires "the same
   as in Java or JavaScript", where a pair of surrogates is one character; the lexer decoded two
   replacement characters and now combines them.
6. **The postfix `++` / `--` is refused by Onshape**: "Autoincrement operators (++ and --) are not
   allowed", for an assignable operand and for one that is not. The earlier observation of silence
   (case 21 [M]) came from a file whose parse errors suppressed Onshape's semantic pass, so the
   linter's info was wrong. `increment-operator` is an **error** now, with Onshape's wording; the
   tree keeps the desugared `x += 1`, so that it stays whole.

*Consequence.* The severity of `increment-operator` changed, so the recorded mutation baselines
changed with it (the class reads the default severities from the registry): the 40 + 40 + 3 records
of the `increment-operator` class now report the finding as an error (and the linter's exit status
with it); every other record is unchanged. The new baselines are `runs/mutation-v6p4-v17`,
`runs/mutation-v6p4map-v17` and `runs/mutation-p2b-v17`; the corpus baselines are unchanged
(`runs/v16`, `runs/v16map`), because none of the six constructs appears in the standard library's
copy or in the pulled models.

*The checks of the scratch tab, re-recorded.* The tab of 2026-12-07 was gone, so a new one was
created, filled and committed (three studio writes), and the five checks that import it — 46, 46b,
46c, 46d and 46e — were run against it and their records replaced. The new tab's id is
`496837450ae53b0b1f5abc67` (its text is kept as `tests/onshape/checks/496837450ae53b0b1f5abc67.fs`,
so the checks resolve offline). The two namespaced checks now show the linter's findings against
Onshape's own markers, and the other three confirm that the linter's reading of a plain and of an
`export import` did not change. The tab was deleted after the runs, as in the round of 2026-12-07.

*What the round cost.* Deleting the tab deleted the wrong one: the context menu acts on the
*active* tab, and the active tab was "Feature Studio 1" — the document's own studio, which the
round had to recreate. The replacement holds the text of check 09 (what that tab held) and shows
the same three notices as the original at the same lines, so the document behaves as before; only
its element id changed, and `tools/onshape/session.json` names the new one.

*Known limitation.* The live remainder of the v6 plan is still open: the regeneration halves of
checks 14 and 21b and case 12 with Monitor on need a feature inserted in Part Studio 1. The
"Add custom features" menu of a Part Studio was opened, but its "Feature Studio" entry created
nothing (neither a DOM click nor a real one), and the console that would carry the runtime output
is not among the Part Studio's panels — so the flow stops there, with the document unchanged.

## The release gates (2026-12-08)

The project's own gate was red when this round started: `cargo clippy --workspace --all-targets
-- -D warnings` stopped on the first crate with 138 findings in `fs-syntax`'s library code alone
(the inventory of the whole workspace was 412). The workspace's deny list (`Cargo.toml`) is the
project's own, so it was kept as it is and every finding was closed.

1. **The library code of the five crates is clean.** The findings were 79 arithmetic operations
   that could overflow, 31 `unwrap`/`expect`, 23 silent `as` conversions and 12 indexings that
   could panic. The arithmetic became saturating (the counters of the parser, the lexer, the
   linter and the analysis), the conversions became `TryFrom` or a documented helper (the array
   index of a value is read from the number's bits, so that nothing is truncated silently), the
   indexings became `.get()` with a total fallback, and the panicking places became errors or
   total functions.
2. **The test code is marked as such.** The workspace's `clippy.toml` relaxes the panic-class
   lints in test code, but the relaxation does not reach the integration test files: an
   `#![cfg(test)]` at the top of each of them marks the whole file, and the recorded intent
   applies. No `allow` attribute was added anywhere.
3. **The CLI and the linter grew a few total helpers** where a conversion or an index was
   repeated: `fs_interp::value::whole_index` (a whole number as an index), `as_size` (a number as
   a size), `count_of` (a count as a number), `fs_syntax::error::line_index` and
   `column_index`.
4. **One regression was caught by the fixture harness** in the middle of the work: a rewritten
   branch in `scope/calls.rs` returned early and swallowed the `bound-spec-kind` finding. The
   fixture harness failed, the branch was corrected, and the corpus and the mutation suites
   confirmed the rest.

*What did not change.* Every diagnostic of every file: the corpus's six reports in each map mode
are byte-identical to `runs/v16` and `runs/v16map`, and the recorded mutants replay identically
(the `increment-operator` class moved with the severity change of the live session, which is
recorded in `runs/mutation-*-v17`).

*Verification* on the final tree, run directory `runs/release-final`: `cargo fmt --check` and
`cargo build --release --locked` clean; **160 tests pass in debug and 160 in release**; the
Python corpus tests pass; 76 Onshape check records verify unchanged; `cargo clippy --workspace
--all-targets -- -D warnings` is clean. Peak RSS of one lint process over the 142 mapped models:
165,384 KiB (165,252 and 165,408 before the round). The live session of 2026-12-08 (the
re-record of the five checks of the scratch tab) left the corpus and the mutation suites
byte-identical, and the lint process's peak RSS at 165,668 KiB. Nothing was committed.

## The hardening round (2026-12-09)

The milestone: a tree that is the reference build. Nothing may hang, exhaust or silently
truncate the checker; the findings must be explainable; the evidence must travel with the code;
the commands must be configurable the same way and say what they did not cover.

The round started from a review of the two closing rounds and found that their claims were
stronger than their evidence: the "160 tests" had no recorded run (the test file of the R3
guardian was edited *after* the binary and the run it cited), the CI workflow had never run
(it was untracked), the corpus and mutation baselines were not in version control, and the
stage-close recipe still compared against a superseded tag. The tree also carried a
machine-local `.cargo/config.toml` that names one machine's build directory and would break
every other checkout.

### What landed

1. **The gates, in one place.** `tools/gate.sh` runs them (the quick half anywhere, the corpus
   half where the corpus is) and `docs/GATES.md` says what each one proves. The recipe that
   was written down in a retired plan is gone.
2. **The baselines travel with the code.** `docs/baselines.json` holds the digests of the six
   corpus reports in both map modes and of the three mutation suites; a digest is over the
   normalized diagnostics, so it is the same on every machine and holds no third-party source.
   `docs/BASELINES.md` is generated from it.
3. **The minimum supported Rust version is real.** The declared 1.82 was unachievable (the
   locked `indexmap` and `hashbrown` need 1.85), and the test support used an API of 1.87. The
   version is 1.85 now, and the `msrv` job of the CI builds and tests with it.
4. **No input can hang, exhaust or silently truncate the checker.** A file that cannot be read
   or whose analysis panics is recorded and the run continues (`file_errors`); a file with more
   problems than the diagnostic cap says so (`truncated_files`); a file has a deadline and a
   total evaluation budget (`--timeout`, `--eval-budget`) and an input size limit
   (`--max-file-size`); the directory walk ends (a directory that was already walked is
   skipped, so a link to an ancestor of itself cannot make it run for ever); the two hot spots
   are gone (the renderer read the source of a file once per finding, and the pass that drops
   the explained findings compared every finding with every other one); the three embedded data
   files are checked by a test; the output order is total.
5. **Two fuzz gates.** Hostile input (token soup, random bytes, truncated programs, mutated
   fixtures) from a seed: 100,000 inputs parse in 4.5 s, 50,000 lint in 3.5 s.
6. **The linter learns the history of the Standard Library.** The mirror's git history holds one
   commit per published version, so the std's own record is available: the parameter counts of
   the exported functions and the definition-map fields their bodies read, as change points. A
   file written against an older std is no longer reported for a signature the std had then.
   The differential against Onshape counts 26 findings Onshape does not mark statically, where
   it counted 33; the eight of the "std copy version gap" class are down to one, and the one
   that remains is the mirror's fidelity (at 347 the mirror has `clusterVertexQueries` as a
   private function of two arguments, so it cannot confirm the overload Onshape's std had).
7. **The import map knows the microversion of what it holds.** A live session read the source
   revision of the 36 tabs the corpus imports: every one of them is pinned at an *older*
   microversion than the corpus holds, so the linter has been reading a newer text than the
   importer meant. The linter now says so itself (`import-microversion-unverified`,
   allow-by-default). The pinned *text* is not reachable: the API serves the current source of
   an element, and `?microversionId=` and `?revisionId=` are ignored.
8. **The commands are configured the same way.** `fscript check` takes `--config`,
   `--allow`, `--info`, `--warn` and `--deny`, and reports the syntax diagnostics at the
   severities the configuration gives. `--format sarif` prints SARIF 2.1.0 for a code-scanning
   service, and `--max-warnings N` fails a pipeline that tolerates no more.
9. **The harness deletes by element id.** The context menu acts on the *active* tab, which is
   how the document's own Feature Studio was deleted on 2026-12-08; `tools/onshape/studios.mjs`
   deletes by id and checks the document's element list before and after.

### What is still open, and why

* **The three run-time observations** (case 12 with Monitor on, the regeneration halves of
  checks 14 and 21b) need a feature inserted in Part Studio 1. The session of 2026-12-09
  stopped at the same place as the one before: the v4 round's "alt+C search" is the *tool*
  search, and nothing was found that inserts a feature into the Part Studio. The document is
  unchanged, and the attempt is recorded in `tests/onshape/pending/README.md`. The three rules
  that need them keep their recorded gap.
* **The pinned microversions.** The linter names the mismatch, but the findings of a studio
  that pins an older tab still rest on the newer text until the corpus holds the pinned
  versions.
* **The corpus's own copy of the std** is one version (v2960); the std's history answers the
  question for the symbols it records, and the rest stands.
* **The 16 documents the session cannot read** (403) stay unresolved.

### Verification

Run directory `runs/release-milestone1`. `cargo fmt --check` and
`cargo clippy --workspace --all-targets --locked -- -D warnings` clean; the documentation
builds with `-D warnings`; **192 tests pass in debug and 192 in release**; the corpus tools'
tests pass; the two fuzz gates pass; 76 Onshape check records verify and `RESULTS.md` is
current; the corpus reports are byte-identical to `v19`/`v19map`; the 974 + 974 + 90 recorded
mutants are identical to `-v18`; peak RSS 166,504 KiB. The differential against Onshape
counts 26 findings Onshape does not mark statically (33 before the round).

The commit series is in the history: the recovered rounds of 2026-12-08 and 2026-12-09, then
the release plumbing, the robustness work, the two precision steps, the evidence, the surface
and this close-out.

### Release candidate verification, 2026-12-09

The full local gate reproduced both corpus baselines and all 2,038 mutation records.
Peak RSS was 166,484 KiB. The reports are in `runs/gate-20261209-212019`.
The portable gate also passed in a fresh local clone using the public std mirror at the
pinned commit, an empty Cargo target directory and no private corpus. It checked all
200 mirror versions, 76 editor records, six Python tests and four simulated cleanup tests.

The Rust 1.85 run found a test compilation regression in both fuzz generators.
With their token selection typed explicitly, the workspace passed on 1.85 and both
generators passed again in debug and release on stable.

Case 12 and the sketch probes still need Part Studio execution. The recorded v4
precondition failure explains why check 14 stopped before either constraint. Two pending
companions correct the sketch setup and isolate the calls for the next observation.
The sources, operator steps and recording table are in [pending checks](tests/onshape/pending/README.md).

## Refactor phases 1 and 2 (2026-12-13)

[Refactor_PLAN.md](Refactor_PLAN.md) section 6 has the status per layer and the carry-overs;
this is the review of what the two phases landed, and of what was read again after the tests
were green. Phase 1 (layers 2.1, 3.1 and 4.1–4.2) changed behaviour only where the earlier
analysis was wrong. Phase 2 (layers 1, 2.2 and 2.3) replaced five evaluators with a fact spine,
one constant folder and one type walk, and widened what four rules can see. No rule, severity
or schema changed.

### What landed

1. **Exact dimensions.** A dimension is four base exponents with the factor to SI per unit;
   `kilogram + second` and `newton + pascal` are reported, and the 2D pass has no unit table of
   its own.
2. **A helper's results are concluded at its call.** The opaque prefix the call pushes carries
   the IDs the call produces exactly and does not cover them.
3. **The 2D pass follows the values.** A literal array is a profile only where its values reach
   a closed `skLineSegment` loop, and no helper is what its name says.
4. **The fact spine.** `facts_ir.rs` builds the call graph and the precondition facts once per
   file; `const_eval.rs` is the one constant folder.
5. **One walk.** `StaticType` is the type an `is` test can tell, the physical dimension and the
   parameters whose value it is. Variables are read as what their last assignment gave them.
6. **Function summaries.** Each called function is read once as its callers see it, over the
   call graph, and a call is checked against what its callee's body requires.
7. **Three defects found by reading the new code.** A call cycle that closes through the unit
   read first left that unit unmarked (`in_cycle`; the summaries were not affected, they read
   `unsettled`). A wrapper took the requirements of every overload of a name and was reported at
   calls that are fine. The constant folder read a module's own `meter` as the Standard
   Library's. Each has a guardian that failed before its fix.

### Reviewed and kept, each with its reason

* `definition-field-type` checks literal values only: the Standard Library passes `2 * PI` to
  `opRevolve.angleForward`, documented as `ValueWithUnits`.
* The documented vector contracts (`plane(origin: LengthVec, …)`) are not reporting rules; the
  library's own source does not keep them. `ZERO_VECTOR` does not exist in the library.
* A `ValueWithUnits` is a map, so a value of that type satisfies `is map` and no other standard
  type.
* A specification under a condition establishes nothing; a quantity predicate whose bounds are
  no spec map establishes nothing (the recorded check 02e depends on it); a parameter the
  feature's body assigns keeps no fact (`definition.axis = try(evAxis(…))`).
* A requirement is recorded from code that surely runs only; a call cycle that does not settle
  is relied on by nothing; a call is reported when every overload of its arity fails, and once.
* Phase 2's behaviour change was measured against the phase-1 build, not against Onshape: no
  live session was held, and the two findings it adds to the Standard Library are classified
  from the library's declarations alone.

### What is still open, and why

* Spine Phases 3–5 belonged to no phase of the plan's sequence (`operations.rs` keeps its own
  folder and reads no call graph, `geometry2d.rs` its own callee table, `bounds.rs` its own view
  of a spec), and Layer 4.3 to none either. The session of 2026-12-13 assigned them to Phase 3
  (below).
* A vector plus a scalar was unknown to the dimension algebra and not reported, although
  `vector.fs` declares `operator+` for two `Vector` only. It is reported since the session of
  2026-12-13 (below).
* Layer 4.3 (the station key of a section table, the spacing threshold where the unit is known,
  collinear overlaps and pinch points) is assigned to no phase.
* The corpus is `v21`/`v21map` with the two `decalUtils.fs` findings classified from the
  library's declarations. The editor marks nothing there (check 53, session of 2026-12-13) and
  regeneration was not observed; if the runtime accepts that sum after all, they are the two
  false positives to withdraw.

### Verification

Run directory `runs/gate-20261213-183816`. `cargo fmt --check` and
`cargo clippy --workspace --all-targets --locked -- -D warnings` clean; the documentation
builds with `-D warnings`; **319 tests pass in debug and 319 in release**; the corpus tools'
tests and both fuzz gates pass; 76 Onshape check records verify and `RESULTS.md` is current;
the corpus reports are identical to `v21`/`v21map`, the baseline taken in this round (six
findings added to `v20`, none removed); all four mutation suites are identical to their
baselines, the operation one with complete recall; peak RSS 167,584 KiB. The five recorded ORCA
snapshots and the delivered examples are byte-identical to the phase-1 build. The guardians of
`static_type_dims.rs` were run against the phase-1 source: the 12 positive ones fail there and
the 3 controls pass. One lint process over the mapped models takes 6.0 s where the phase-1
build takes 5.9 s (five runs each, alternating).

## Refactor phase 3: layers 3.2, 3.3, 5.1 and the station of a section table (2026-12-14)

Behaviour changes on purpose; each guardian fails on the previous source
(`body_lifecycle.rs`, `helper_summary_reach.rs`, `std_reexport_parity.rs`).

* **The plan's `UNION` consumption is not implemented, on the library's own documentation.** The
  plan has a tools-only `UNION` of `[A, B]` destroy `B`. `geomOperations.fs` documents a `UNION`
  as merging the tools that intersect or abut, each merged group keeping the identity of its
  earliest tool: a tool that touches no earlier one keeps its identity. Which tools merge is
  geometry, so a finding on a later tool would be a false alarm on disjoint bodies. What holds
  whatever the geometry is, is reported: `opDeleteBodies`, and the tools of a `SUBTRACTION` or
  `SUBTRACT_COMPLEMENT` with `keepTools` off (consumed whether or not they touch a target). An
  `INTERSECTION` keeps the identity of one tool too: not reported. Regeneration was not observed
  for the two reported forms; the registry says so.
* **A helper is inert on four conditions, not one.** No operation was recorded in its body; its
  `Context` reaches no call that was not read as taking it (`reads_context`, aliases included,
  through `StaticVal::Context`); it defines no nested function or lambda, which could capture
  either. An empty helper was opaque before and masked everything under the caller's ID.
* **The summary order.** One pass over `CallGraph::order`; a unit in a call cycle gets no summary.
  The two fixed passes were equivalent for cycles (the first pass poisoned them) and resolved a
  chain two helpers deep only.
* **A returned `Query` names a parameter, not only the `Id` one.** `bodyOf(context, id, bodyId)`
  returns the query of the caller's `bodyId`: the effect records the parameter whose ID the
  query names. A helper returning one query or another has no effect, and stays opaque.
* **`--no-std` and `--std` compared on a constructed matrix, because the corpus cannot show it.**
  No third-party studio redeclares an imported symbol, so the corpus never triggers
  `duplicate-imported-top-level` (0 findings in either mode). The matrix imports every umbrella
  alone against one documented symbol of every documented module: 818 of 19,158 comparisons
  disagreed before, none now, for symbols the source has. 49 documented symbols are not in the
  source on record; there the index has only the documentation, and four comparisons of the wider
  matrix differ for them.
* **Tests that changed meaning.** `operations_interprocedural.rs` and `analysis.rs` used an empty
  helper as "opaque" (a shorter prefix masks a returned ID; a helper taking `id` protects child
  queries). Both now use a helper that calls itself, and both gained the opposite case: the
  helper read to do nothing protects nothing, and the UNION another helper returned is reported.
  `api.rs` used an empty helper for the coverage counts: two overloads now, so the counts hold.
* **The station of a section table is a property of the table and of the module, not of a
  position.** `num_keys.first()` became: the only numeric key, else the only one whose value
  differs between sections, else the table is not read. And the unit of a bare station is read
  from the module: `station_units` collects every product of a length unit and a read of a key
  (`secs[i].position * meter`, also inside a `vector(...)`), and a key multiplied by two units is
  unknown. The shared test helper now multiplies `.position` by `millimeter` (through `debug`), as
  ORCA does at three sites: without it the advisory is not reported, by design.
* **Records.** The index gained `reexports` and `source_modules`; `extract_std_index.py
  --reexports <copy> <index> --check` is a gate step, skipped without a copy. The corpus baseline
  is `v22` / `v22map`: four `unknown-std-module` infos left the models report without a std copy.

## Refactor phase 3, second round: a query carried by a `var`, and what a helper ends for its caller (2026-12-14)

Behaviour changes on purpose under `invalid-operation-body-query`; each guardian that reports
fails on the previous source (`body_lifecycle.rs`), and each of the fourteen conditions the
guardians rest on was mutated to confirm that its case fails.

* **A use that reads a `var` had nothing to check.** The query of a `var` is a `VarRef` with no
  sites, so `opTransform(..., { "bodies" : body })` after `var body = qCreatedBy(a,
  EntityType.BODY)` was never reported, deleted or not. The value at a use is known only for a
  `var` written exactly once, before the use, on a path that leads to it: so that is what is read
  (`carried_sites`). The last dominating write would not do: a loop after it may have reassigned
  the `var`, and the use then reads another body. A `var` that a function of the body assigns to
  is left alone by name (`poisoned_var_names`), as the other readings leave it.
* **What a helper ends for its caller is read only where it is certain.** A summary saying "this
  helper deletes the bodies of `bodyId`" would be wrong for a helper that returns before the
  operation when a condition holds, or that deletes in a branch: the caller's later query would
  then be reported and find the body. So: the operation at the helper's own top level with no
  conditional `return` or `throw` ahead of it; or directly inside a `for`-`in` loop over the
  parameter array, with no conditional exit anywhere (one would cut the later iterations short).
  Through `qUnion` only, because a filter or an intersection names only some of the bodies. And
  not for a parameter the helper assigns, an element of one it replaces, or the loop variable
  over one it assigns to. Not read: an index loop (`bodyIds[i]`), whose reach is not known.
* **Handed on through a helper.** A helper that only calls such a helper (`removeTwo`) ends the
  same bodies for its own caller: the call of a summarized helper inside a function is read like
  an operation of that function (`record_param_end`), on the same conditions.
* **Fourteen mutations.** Each condition was removed in turn and its guardian case had to fail.
  Three survived at first: no case assigned a parameter (parameters can be assigned: the registry
  says so under `assign-to-constant`), the "value given after the use" case deleted after the
  use as well, so it passed for `ended_before`'s sake, and no case assigned the loop variable
  over a parameter array. All three cases were written before the conditions were called final.
* **Read again after green, three findings.** The ending was not handed on through a helper (a
  helper that only calls `removeOne` told its caller nothing); a loop variable assigned to
  (`for (var bodyId in bodyIds) { bodyId = other; ... }`) still named the caller's elements; and
  the same `var` as two queries of one use looked like two findings. The first two were fixed
  with guardians. For the third a per-use dedupe was written, and its mutation survived: `lib.rs`
  already sorts and removes identical findings. The dedupe was removed, not kept.
* **A guardian that passed for a reason of its own.** The loop case of the `var` guardian used an
  ID built from the loop counter (`id + ("one" ~ i)`): such an ID is outside the model (neither
  its producers nor its ends are read), so nothing was reported before or after, and the first
  implementation "passed" it with nothing new. A scratch run of the plain query showed it. The
  case now uses a static ID.
* **The corpus does not show the change.** Identical to `v22` / `v22map`. A scan of its 696 files
  finds no function that passes a parameter's bodies to `opDeleteBodies` or as the tools of a
  `SUBTRACTION` (the one candidate a first, cruder scan turned up, `sketchAndExtrudeCut` of
  `sectionpart.fs`, deletes the sketch it made itself), and none of its 280 `var`-held body
  queries names a body that stopped existing. The corpus therefore shows that nothing false is
  reported, not that something true is.
* **Spine Phase 4 is not a refactor.** Retiring `Callees` and `ProfileFlow::resolve` for the call
  graph changes behaviour on valid code (a nested function's parameter named like a Standard
  Library symbol); recorded in the plan as a behaviour change to make on purpose.
* **Records.** `operation_relations.fs` gained the two shapes; the registry's row for the rule
  says what is carried and what is not.

## Refactor phase 3, third round: a declaration beside an import of the same name (2026-12-21)

Behaviour changes on purpose under `duplicate-imported-top-level`, `unused-declaration` and
`unknown-enum-member`, each on a live observation (checks 54a-54l, parser 3149); eight of the nine
guardians fail on the previous source (`duplicate_imported_top_level.rs`), the ninth being the
overload control.

* **The exemption rested on a version, not on a kind.** The rule exempted feature definitions and
  enum and type declarations because two corpus studios at header 638 define `extendSurface` and
  `measureDistance` beside the import and Onshape is silent. The silence is the std's history: the
  names were first exported at 1112 and 1837, and the version of the import decides which names are
  imported, whatever the file's header says (the same `extendSurface` is silent over `geometry.fs`
  at 638.0 under the header 3132, a duplicate over 3132.0). Every kind of declaration beside every
  kind of import was then observed together: all of it is a duplicate.
* **The documentation index cannot tell a declared function from a constant that holds one.** The
  std exports operations and feature definitions as constants (`export const opPattern = function
  ...`, `defineFeature`), and the documentation lists them as functions, so a local function of
  such a name was read as an overload. The index's arities cover function literals too, so no
  query of it separates the two. The library's source does: `callable_values` is recorded beside
  the re-exports (143 names), and the gate checks it against the std copy.
* **Two defects the suite found before the first live record.** Operators were reported in the
  std copy's own modules: the arm for an imported value preceded the one that lets operators
  overload. A collision through a mapped tab of the document was lost: only std imports were
  tracked, so a constant made public there collided with nothing. Every import whose exports
  merge into the scope now records its version per name (`imports_seeing`; a tab names none, and
  is read as today's).
* **A member access of a colliding name.** With `enum Color` beside the std type `Color`, the
  linter reports nothing at `Color.BLUE` and `"PURPLE" as Color`: to it `Color` is the type, and it
  checks a member access of a type name nowhere (`Vector.X` is silent too). Onshape marks the
  former line three times, each notice a consequence of the collision ("Multiple declarations for
  Color.", "Expected constant or enum: Color", "Variable Color not found."). Before the round the
  linter said "Invalid enum access: Color.BLUE" there, the right line on a wrong reading (the
  local enum's members). Kept as it is: the use-site notices are Onshape's collision notices, not
  an enum rule's, and their conditions (red beside an imported enum, yellow beside a type and at
  the call of a local function named like an operation) are observed in three cells only.
* **A text the linter does not follow.** `var` at the top level, five lines under one header:
  Onshape's expecting set of the second and later line lacks `'import'`. The condition that drops
  it is the parser's error recovery and is not known, so the linter keeps its one text; the check
  records Onshape's two texts.
* **Three check headers were wrong before their live run.** The rule's old-version behaviour was
  already in the linter (an unused declaration is an info below 1948), and two headers counted
  lines that the headers themselves moved. Each was caught by linting the final file before it was
  run, and the three were run again from their final bytes; the records are of those. A check
  header names lines by what stands on them, not by number.
* **A limit of the method.** A module importing two versions of the std in one file did not
  settle: the editor stopped answering, and a reload restored it with the committed source
  untouched (the buffer runs are wrapped in `restore`). Mixed versions in one module are not
  observed. Red parse errors suppress every semantic marker: a draft with `return` in predicates
  was silent until the parse error went.
* **Two fixtures had drifted from their sources.** `enum_members.fs` renamed case 33's enum to
  `Color`, which is a type of `common.fs`: the declaration became a duplicate on Onshape's side,
  and the fixture's original name is back. `onshape_checks_01_09_accepted.fs` imported
  `geometry.fs` where its sources import `common.fs`, and so put `export function tag` beside the
  library's `tag`. Three tests of the example round had pinned the exemption on those texts; they
  expect the duplicate now.
* **The corpus shows nothing, and that is the finding.** Identical to `v22` / `v22map`: no
  third-party studio redeclares a name its import has at the version it names, and the two studios
  the exemption rested on stay silent by the version rule. The change is seen in the checks, the
  fixtures and the guardians, not in the corpus.
* **The session.** It began signed out. The owner authorized the agent in writing to sign in with
  the password of a file of theirs; it was typed into the sign-in form and shown nowhere, and no
  verification code was asked for. Recorded as the one exception to the rule that a signed-out
  session stops the work (`tools/onshape/README.md`, `docs/GATES.md`, `PROBE.md`), for that
  session only. No document write: the committed source's microversion is the same before and
  after.

## Run time without Monitor: the session of 2026-12-21, second half (2026-12-21)

No rule, severity or schema changed. Check 55 is the first run-time record, and the harness has
a channel to run time. What was reviewed and decided:

* **The method stays inside the write rule.** A feature in Part Studio 1, the route the pending
  note describes, is a write to a permanent tab. A scratch Part Studio of the verification
  document is a scratch tab (create, fill, commit, delete), which the rule allows; the probe's
  text sits in a scratch Feature Studio, as the imported tab of checks 46–46e did. Nothing of the
  document's own tabs was touched: it holds the same 30 elements afterwards, and Feature Studio
  1's committed source is unchanged (the document's microversion moved with the scratch tabs, as
  the harness README says it does).
* **The report is read twice.** Through `regenError`, whose message the notices panel cuts at 300
  characters (the probe puts its last cases first, in few words; the expander shows the stack
  chain, not the rest), and through the names of the bodies, which carry each case whole.
* **A probe written for one reason showed three more things.** A function named as a value
  (`const ev = cond ? evArea : evVolume;`: yellow "Cannot reference function evArea as a
  variable.", the linter silent); an Id joined with `~` (a string: the linter's warning was
  right, the editor is silent, the Part Studio's compile of the module warns, and the call is an
  execution error); and `VolumeAccuracy.LOW`, which regeneration refuses
  (`VOLUME_ACCURACY_MUST_BE_HIGH_FOR_REGEN`), a contract of run time the linter does not know.
* **The first probe lost its own report.** `setProperty` threw `CANNOT_RESOLVE_ENTITIES` on an
  empty query, and with it the facts of the case, which were local to the function that threw. A
  probe measures each step in its own `try` and returns what it measured even where the next step
  fails; the error text is read from the map Onshape throws (`message`, `customMessage`).
* **The cleanup refused, twice, and was right both times.** First the inventory "was not
  complete": it lacked an Assembly the document has not had since before 2026-12-13, an
  assumption of the tool that had gone stale untested. Then, after the guard was corrected,
  "still there after the delete": the tool called the document API's `/documents/…/e/{eid}`,
  which answers 404 and deletes nothing, and it had taken the 404 for "already gone". The
  endpoint was taken from the go client's listing (`/api/elements/d/{did}/w/{wid}/e/{eid}`), the
  element list read after the call is what decides, and the test simulates both paths.
* **What the evidence decides for Layer 4.3.** Two loops touching at a point are two regions with
  their exact areas, and each extrudes alone: nothing to report for a collinear overlap or a
  vertex on a non-adjacent edge, so `first_self_intersection` keeps to strict proper crossings.
  A crossed loop is two regions too, and each extrudes: the failure on record
  (`LOFT_FAILED`, ORCA A2) is the loft's, which `sketch-polygon-self-intersection` reads. The one
  shape that fails is a hole pinched to the boundary, a region whose inner loop touches the outer
  one; the linter's point tables model no region with an inner loop, so it is carried over.
* **A lesson for the harness.** A tool's own post-condition is worth more than the status its
  request returns: the after-check found a delete that deleted nothing, two weeks after the tool
  was written to replace a delete that deleted the wrong tab.

## Refactor phase 3, fifth round: the fact spine (2026-12-22)

Layer 1, spine Phases 3–5, as the steps of `PHASE3_PLAN.md` in the order its review gives: 1, 2,
3, 6, 9, then 4b, 5, 7a, 7b and 8; then, in the live session of 2026-12-22 (the owner's
written authorization for that session alone), the second half of 7b and 4a. No rule, severity
or message changed. Seven probe cases moved, each as the plan predicted, and one fixture gained
a feature.

* **The plan's predictions, against the measurement.** Section 5 of the plan predicted the moves
  of step 2 (an ID built from a constant number) and of step 4 (`g1`, `g1c`, `g15`, `g14`).
  Measured against the head commit's build: `a1d_const_number_delete` and
  `a1e_binop_number_delete` report an `invalid-operation-body-query` (step 2), and
  `g14_inline_in_const_fn` and `g14b_const_fn_draw` a `sketch-polygon-self-intersection` (step
  4b), where none was reported before, and `g1_nested_param`, `g1c_nested_param_vector_only` and
  `g15_lambda_param` after step 4a, which the live session decided (check 57). The other 72
  probe cases, the corpus, the four mutation suites and the seven recorded outputs are identical
  to the head commit's build.
* **A control that passes on the old code is a parity control, and its mutations are its
  proof.** The bounds pass on the shared sites (step 7b) was to change nothing, so its four
  controls in `bounds_facts.rs` pass before and after; each condition of the new pass was then
  mutated against them. Every survivor of the round named one of three things. A control that
  could not see its case: the 7b control's factored predicate named its parameter differently
  from the name its body used, so no site existed; the 7a equality case compared one meter with
  one second, which differ in canonical size before they differ in dimension. A check the new
  code duplicated from its source: the bounds pass's own plain-name test, which hid a mutation
  of the reader, was removed, and the mutation moved to the reader. A condition with no test at
  all: the span dedupe of step 4b rested on nothing and was removed; in step 8 the walk of a
  factored predicate, the failure prefix after a bounds argument that is no specification, and
  the reader's two-argument condition each gained a control. Two conditions of step 5 stay
  unguarded on purpose (below).
* **A control can hide what it was written to show.** The step 8 agreement test skipped every
  site read through a factored predicate, and the control's factored predicate ended in
  `return isLength(...)`, which the feature pass refuses as a statement of a precondition: no
  parameter was declared, no label rested on the walk, and the mutation that stops the walk
  survived. The predicate is now written as the Standard Library writes it, bare specification
  statements with the annotation inside its body (`extrudeBoundParametersPredicate`), and the
  agreement covers those sites.
* **A predicate whose body holds `return`.** Onshape refuses it as a parse error (the third
  round's review saw a draft with it silent until the error went). The linter's parser accepts
  the declaration without a word, and a precondition that calls the predicate reports
  `Unexpected statement type (return)` in the predicate's body. Not changed: it is a rule of its
  own and needs its recorded check.
* **`g10b_predicate_helper.fs` cannot decide decision 1.** It was to be the live check's case
  (a predicate's body as a unit of the 2D pass). Measured on the final tree: with the kind
  filter removed from the pass, `g10_predicate_helper` and `s5_predicate_loop` gain the
  crossing beside the `predicate-declaration` they already have (their bodies declare
  variables, which Onshape refuses in a predicate: checks 04, 04b), and `g10b_predicate_helper`
  and `s5_predicate_explicit` stay at 0. Those two draw through explicit indices, which the pass
  follows only through a loop over the ring: the same body written as a function is 0 too. So
  the case cannot tell a predicate from a function for this pass, and its body ends in
  `return true;`, which Onshape refuses at parse (the third round's review). A predicate may
  hold neither a variable declaration nor an assignment, so it can draw only in straight
  statements: whether Onshape regenerates a sketch drawn there is a run-time question, and
  making the linter read it needs the pass to follow that form in a helper first. The live
  session of 2026-12-22 ran another case (check 58: a predicate whose body is four
  `skLineSegment` statements): the editor is silent; run time was not observed, and needs a
  feature inserted in a Part Studio. Decision 1 stays the review's until then.
* **The review's `&facts` for `feature::check` was not followed.** The pass and the facts share
  the classifier (`facts_ir::applied`, `module_predicate`, `is_predicate`), and the pass keeps its
  own statement walk, which its text- and annotation-specific diagnostics need. The agreement
  control holds the two readings to one kind per specification.
* **Four steps had no suite when they were done.** The mutation half of the method ran for
  steps 4b, 5, 7a, 7b and 8 as each ended, and for none of steps 1, 2, 3 and 6. One suite of 29
  mutants was run on the final tree (`mut-0136.log`): 17 caught and 12 survived at first. Ten
  named a control that was missing and have one: an enum of another tab of the document is not
  read as the module's enum of the same name; a constant of the module that holds an ID is read;
  a wildcard is no ID part; a binding of the body hides the module's constant; a call that no
  one helper answers is read by convention, and a function of the body under a function of the
  module's name too; a value of the module under a predicate's name specifies nothing; a
  specification behind `return` establishes nothing; a callee in parentheses is a site in the
  facts. Two are kept, with their reasons in `Refactor_PLAN.md` section 6. The suite also found
  a wrong doc comment: a name's units are the last declared first, not in source order.
* **`runs/mutation-p2b/results.json` is not the recorded baseline.** A fresh relint of that suite
  differed from it by six mutants older than this round (found in step 7b, when one more
  difference came and went: an element-member site). Fresh runs are compared with fresh runs:
  7a, 7b and 08 are identical.

### What is still open, and why

* Whether a predicate's body draws at regeneration: the editor is silent (check 58); the
  run-time probe needs a feature inserted in a Part Studio, which is the owner's decision each
  time. Decision 1 stays the review's until then.
* Two conditions of step 5 that no test tells from their opposite: `has_sketch` by a unit's name
  against what it resolves to, and a callee named through a namespace.
* Two conditions of the operation pass that no finding rests on (`ANY_ID` where the module does
  not see it as the library's; the one-helper rule's third copy, in `helper_summaries`), and a
  callee in parentheses in a precondition, read by the facts and by neither other pass.
* A predicate body with `return` (above).
* The commits were asked for after the round was recorded: each step is one commit on `master`
  (`f9fb6f9` to `66cebad`, then that record), the evidence of the live session
  (`77a418a`), and the two steps it decided (`3a430a3`, `8d0f21f`, then this record). All of
  it was pushed at the close-out of 2026-12-23, on the owner's request. The patches they were
  split from and the gate log of each step are under `runs/p3/`.

### Verification

Run directory `runs/p3/`. After each step: the quick gate green, the corpus identical to `v22` /
`v22map`, the four mutation suites identical to theirs, the seven recorded outputs byte-identical
to the head commit's build (`compare7.sh`); from step 4b on, the probe cases, and from step 5 on
the fixtures, the check and case files and the examples, linted in both std modes with no
difference from one step to the next (`sweep.py`, `sweep-diff.py`). The last corpus measurement
and the last sweeps are step 4a's. Final tree: `cargo fmt
--check`, clippy with `-D warnings` and the documentation build with `-D warnings` clean; **402
tests in debug and 402 in release, none ignored** (354 at `44964d0`), the fuzz gate passes; the
95 recorded checks verify; `RESULTS.md`, `docs/BASELINES.md` and the name history are current.

## The follow-up of 2026-12-23: `return` in a predicate

The owner directed that the round's open decisions be settled by experiment on Onshape. The
browser was signed out; a sign-in is each session's own to authorize, the request for this one
went unanswered, and the live work stopped there. Two probes are written and parked
(`tests/onshape/pending/59-`, `60-`), each linted from its bytes, its header stating what the
linter says today.

* **A decision can rest on evidence already recorded.** Check 58b had Onshape's refusal of
  `return` in a predicate, red at the statement's start with its wording; the rule needed no
  second observation for that form. Its other forms (bare, under an `if`, a function's
  precondition) are read from the wording "or preconditions" and from the checks of the two
  sibling rules (04, 04b); the registry says so, and pending check 59 holds each case. The
  forms the rule leaves alone are likewise stated as unobserved.
* **The rule settles decision 1's probe cases by itself.** The two probe cases that following a
  predicate would move (`g10_predicate_helper`, `s5_predicate_loop`) hold `return true;` in the
  predicate, which Onshape refuses at parse. Only a predicate ending in a bare `true;` can reach
  regeneration (check 58), and no probe case has that form: what is left of decision 1 is exactly
  the run-time question of pending check 60.
* **A record can outlive its header.** Check 58b's expectation now holds the linter's finding
  against Onshape's recorded notice, with the file's bytes untouched; its LINTER and DECISION
  lines still describe the linter before the rule and are rewritten at the check's next live run.
  A header is rewritten only together with a run of the file's final bytes.

## A gate that can be watched (2026-12-23)

The owner stopped, by hand, a wait of nine hours on the corpus measurement of step 4a, and asked
that the measurement report its progress and write its output during the run. Two things were
wrong, and both are mended.

* **A wait without a limit is not a wait.** Two background loops of the session waited for a line
  the measurement script never wrote where they looked: it wrote `measure 04a: done in N s` to its
  log and `measure 04a done in N s` to its output, and each loop watched the other place. Neither
  could end. The measurement itself had finished, in 440 s, and its result was read from its own
  output afterwards. Now the script writes one wording to both, and names at its end the steps
  that failed. A loop that waits on a run carries a time limit, and the condition is checked once
  by hand before the loop runs.
* **A gate that prints nothing between its headings cannot be told from a hung one.** The gate
  wrote each step's output to a log file or a task's output and nothing else; a step that ran for
  an hour looked like a step that had stopped. Now every command of `tools/gate.sh` runs through
  `tools/step.py`: the output is written as it comes; every 20 seconds a line says how long the
  step has run, the CPU time of its processes and its last line, and flags a step with neither;
  at `FS_STEP_TIMEOUT` (two hours) the step's process group is stopped and the gate exits 124.
  The command runs in a session of its own and ends when the runner ends, however the runner
  ends, so a gate that is killed leaves no build behind in the build directory. `measure.py` names
  each set before it lints it; `mutate.py` counts what it has linted.
* **Evidence.** Seven tests (`tools/tests/test_step.py`): the output arrives during the run, a
  step that does nothing is said to, the time limit stops the command and what it started, the
  exit code is the command's own, a missing command is 127, the log holds what was printed, a
  killed runner's command is gone. No report, digest or exit code of a passing gate changed. The
  step measurement of the release binary as it stands, run watched, took 431 s: the corpus is
  identical to `v22` / `v22map`, the four mutation suites to theirs. The commit is `16eb947`.
* **The close-out.** On the owner's request, the quick gate passed on the watched gate's tree
  (`16eb947`) in 3 min 50 s: 402 tests in debug and 402 in release, none ignored; the fuzz gate;
  the corpus tools' 9 tests and the runner's 7; 95 recorded checks verify. Then `master` was
  pushed to `origin/master`, 45 commits past `origin/main`, which was left where it was.
* **A figure corrected.** The fifth round's record (above, the changelog and the plan) said 404
  tests in release. Every gate log under `runs/p3/` holds the same count in both profiles: 402
  at the end of the round, 354 at `44964d0` and 48 added.

## The live session of 2026-12-13 (parser 3149)

The session was held to conclude the three items the refactor left open: whether Onshape accepts
the sum the two `decalUtils.fs` findings rest on, the `Vector` with a scalar, and the parts of the
plan no phase owns. Its session gate found the account's parser at 3149.

### What landed

1. **The checks were re-run at parser 3149.** 75 of the 76 read as recorded, notice for notice;
   check 46c reproduced its recorded notices and gained three, because the scratch tab it imports
   was deleted after 2026-12-08. The runs are on record and the session gate's reference version
   is 3149. The checks keep their 3132 headers: the documentation index and the std snapshot on
   record are 3132.
2. **Check 53 records what the editor marks for a sum no declared operator takes:** nothing, in
   no operand order, not the compound form, not a top-level constant, which it does not evaluate
   while it compiles.
3. **A `Vector` beside a scalar is reported** under `unit-dimension-mismatch`, in the walk, in a
   compound assignment and at a call whose arguments make a helper's sum fail, unless the module
   declares a binary operator.

### Reviewed and kept, each with its reason

* The two `decalUtils.fs` findings stay. The sum has shipped since version 2241.0 in a branch
  the library itself never reaches: the library's one caller of `getDecalUvSpacePosition` takes
  its planar branch. A true positive by the library's declarations (`units.fs:558`, `:897`),
  with regeneration not observed.
* A `var` keeps a dimension and no type, so `var g = v; g += 1 * millimeter;` is not read where
  only a declaration typed `v` as a `Vector`.

### What is still open, and why

* Regeneration was observed live once only, for a bare number added to a quantity (ORCA A1). For
  a `Vector` with a scalar, and for the two `decalUtils.fs` lines, the runtime answer rests on
  the library's declarations: observing it needs a feature inserted in a Part Studio, which the
  harness does not do.
* The std snapshot and the documentation index on record are 3132 while the account's parser is
  3149: the parser moved, the evidence base was re-run against it and stands; a newer std
  snapshot has not been pulled.
* Spine Phases 3–5 and Layer 4.3 now belong to phases of the plan (section 5 of
  `Refactor_PLAN.md`); none of them is started.

### Verification

Run directory `runs/gate-20261213-192645`. `cargo fmt --check` and
`cargo clippy --workspace --all-targets --locked -- -D warnings` clean; the documentation
builds with `-D warnings`; **321 tests pass in debug and 321 in release**; the corpus tools'
tests and both fuzz gates pass; 77 Onshape check records verify and `RESULTS.md` is current;
the corpus reports are identical to `v21`/`v21map`; all four mutation suites are identical to
their baselines; peak RSS 167,648 KiB. The five recorded ORCA snapshots and the delivered
examples are byte-identical. The guardian of the `Vector` beside a scalar failed on the previous
source, where none of its nine sums was reported.
