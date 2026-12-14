# Changelog

The changes of each round, newest first. The rules' behaviour is documented in
[docs/RULES.md](docs/RULES.md) (generated from the registry), the discrepancies with the
documentation and with Onshape in [docs/GRAMMAR_AUDIT.md](docs/GRAMMAR_AUDIT.md), and the
memory audit in [docs/MEMORY_AUDIT.md](docs/MEMORY_AUDIT.md).

## Refactor phase 1: immediate correctness (2026-12-13)

Phase 1 of [Refactor_PLAN.md](Refactor_PLAN.md): layers 2.1, 3.1 and 4.1–4.2. No rule, severity
or schema changed, and the third-party corpus is identical to the `v20` and `v20map` baselines.

* **Unit dimensions are exact.** A dimension is four base exponents (`DimVec`: length, angle,
  mass, time) instead of a name with everything else lumped together. `unit-dimension-mismatch`
  now tells apart what it used to merge: `kilogram + second`, `newton + pascal` and a velocity
  plus a bare number are reported (each throws at regeneration; `units.fs` requires
  `lhs.unit == rhs.unit`), while `kilogram + gram`, `newtonMeter + joule` and
  `(2 * meter) / (1 * second) + 1 * meter / second` stay clean. A product or quotient adds or
  subtracts the exponents, and every unit carries its factor to SI.
* **Helper-returned IDs are concluded.** The opaque prefix a helper's own call pushes no longer
  masks what that call is known to produce: `qCreatedBy` on a UNION a helper made under a
  sub-ID of the `Id` it was given, and a UNION that targets a body a helper returned, are
  reported. An opaque helper given a shorter ID still masks that ID, and what else may lie
  under a call's ID stays unknown.
* **The 2D checks follow the values.** A literal array is a profile only where its values reach
  a closed `skLineSegment` loop: as an argument, through aliases, `append`, or a helper that
  hands it on. An unrelated 2D table beside a loft (hole centers, spline waypoints) is no
  longer checked as a polygon. Callees are resolved through the module (the Standard Library
  through the namespace it was imported into, and piped calls), and the pairwise-loft advisory
  reads a union helper from its body instead of from its name: a helper that only unions is
  recognized under any name, and one named `*_unionBodies` that subtracts is not a union.
* **Verification.** Each new guardian fails on the previous source and passes now: the
  dimension guardian (three findings, none before), the helper-summary guardian (none before),
  and three 2D guardians (two false positives on tables beside a loft, a missed union helper,
  an advisory on a subtracting helper, and missed namespaced and piped calls, all before). The
  complete gate passed: 592 tests in debug and release with none ignored, the 76 recorded
  Onshape checks, both `v20` corpus baselines, the three recorded mutation suites and the
  operation/semantic one (complete recall), and peak RSS 167,248 KiB. The five recorded ORCA
  snapshots give the same diagnostics and the same coverage as before, the opt-in advisories
  included, and the delivered examples stay at 0 / 0 / 0.

## Example-round remediation (2026-12-11)

All eleven root causes from the FeatureScript example rounds are fixed, with all 19 former opt-in defect probes running in the normal suite.

* **Effective names and finding identity.** Bounds resolution follows the last duplicate declaration, matching the interpreter; runtime kind, enum, lookup-table and static type resolution use the same effective declaration. Duplicate initializers are compared syntactically: equivalent repeats remain info and changed effective declarations are warnings. A new `duplicate-imported-top-level` error catches local constants colliding with resolved unqualified exports, without including namespaces, private exports, functions/operators, feature definitions or enum/type declarations. Bounds advisories are suppressed by the resolved spec site rather than the call argument, while independent legacy-minmax findings remain intact.
* **Run reports keep their identity.** SARIF `fscript/v1` fingerprints now include the diagnostic message with length-prefixed fields, so two findings at one location no longer collide. Existing fingerprint values therefore change intentionally. SARIF also carries input failures and truncation as invocation notifications plus std/recovery/failure metadata, and configured std directories survive all-skipped runs. Missing or valueless `--std` is a usage error (exit 2) on `lint`, `eval`, and `std-check`.
* **Conservative operation/query analysis.** `pattern-instance-name-count` checks literal pattern array cardinality, `boolean-union-tools` catches a statically known UNION target omitted from tools, and `invalid-operation-body-query` catches qCreatedBy on a UNION ID or a confident local-producer ID mismatch. Dynamic operations, declarations and producers are unknown; aliases are cycle-checked.
* **Nested Standard Library metadata.** The documentation extractor preserves all 20 nested definition-field rows across four symbols. Definition maps are checked recursively, including parent-aware misplacement diagnostics and current-to-ancestor conditions. Const function literals now collect field facts, and `opDraft.referenceEntityDraftOptions` is waived only when `inferReferences == true`; the explicit-false case still warns.
* **Verification.** All 52 example-round tests pass with zero ignored. The complete gate passed: debug and release tests, 76 recorded Onshape checks, both `v20` corpus baselines, all three `v19` mutation suites, and peak RSS 166,784 KiB. The workspace also passes with Rust 1.85, and the 25 delivered example `.fs` files retain their hashes. Live Onshape was not rerun during remediation.

## The hardening round (2026-12-09)

The reference build. What a consumer of the linter meets.

* **Per-file failures and analysis limits are reported.** A file that cannot be read
  or whose analysis panics is recorded in the report's `file_errors` and the run continues
  (the exit status is 1: a file that was not checked is not a clean file). A file with more
  problems than the parser's diagnostic cap says so (`truncated_files`). A file has a deadline
  (`--timeout`), a total evaluation budget (`--eval-budget`) and a size limit
  (`--max-file-size`); deadline and evaluation exhaustion emit
  `analysis-budget-exhausted`, and oversized files appear in `file_errors`. The directory walk ends: a directory that was
  already walked is skipped, so a link to an ancestor of itself cannot make it run for ever.
* **Two fuzz gates.** Hostile input (token soup, random bytes, truncated programs, mutated
  fixtures) from a seed: 100,000 inputs parse in 4.5 s, 50,000 lint in 3.5 s.
* **The linter learns the history of the Standard Library.** The std's own record (the
  mirror's git history: one commit per published version) says what its exported functions
  looked like: their parameter counts and the definition-map fields their bodies read. A file
  written against an older std is no longer reported for a signature the std had then. The
  differential against Onshape counts **26** findings Onshape does not mark statically, where
  it counted 33.
* **The import map knows the microversion of what it holds.** A live session read the source
  revision of the 36 tabs the corpus imports: every one of them is pinned at an *older*
  microversion than the corpus holds. The linter says so itself
  (`import-microversion-unverified`, allow-by-default). The pinned text is not reachable
  through the API, so the findings of a studio that pins an older tab still rest on the newer
  text.
* **The commands are configured the same way.** `fscript check` takes `--config`, `--allow`,
  `--info`, `--warn` and `--deny`, and reports the syntax diagnostics at the severities the
  configuration gives; its findings go to stdout. `--format sarif` prints SARIF 2.1.0 for a
  code-scanning service, and `--max-warnings N` fails a pipeline that tolerates no more.
* **The gates are in one place** (`tools/gate.sh`, `docs/GATES.md`), the baselines travel with
  the code as digests (`docs/BASELINES.md`), and the minimum supported Rust version is real
  (1.85: the locked dependencies need it; the declared 1.82 was unachievable).
* **The harness deletes by element id** and checks the document's element list before and
  after, so a delete cannot hit the wrong tab again.

## Unreleased — release readiness

* **A namespaced import that resolves is read like a plain one.** A member the tab does not
  export is an `unknown-identifier` with Onshape's wording ("Variable NS::x not found."), a
  call with the wrong arity is a `call-arity`, a member the tab's enum does not have is an
  `unknown-enum-member`, and the tab's enum as a parameter type is an
  `enum-parameter-not-exported` (checks 46c and 46e). Before, a namespaced import was opaque
  and the linter reported nothing.
* **A value that is deep by nesting no longer crashes the interpreter.** Dropping, comparing,
  hashing and writing such a value recursed once per level and overflowed the stack;
  `fscript lint` on a file with such a constant aborted. The four operations now work from an
  explicit stack (audit item R3).
* **`fscript check` reports every error-severity syntax diagnostic**, not only the hard parse
  errors: a missing header, the `✨` version placeholder, an undocumented escape, a reserved
  word, a bare `throw`, a `@name` without a call, a `new` of something else than a box, a
  parenthesized assignment target and an operator that cannot be overloaded. `check --format
  json` prints the schema `fs-check/1`.
* **The command line has one exit-status scheme**: `0` when nothing was found, `1` when a
  command found something, `2` for a usage or I/O error. `fscript --version` and
  `fscript <command> --help` answer what the binary is.
* **The namespaced-import checks were re-recorded** against a fresh scratch tab in the
  verification document (46, 46b, 46c, 46d and 46e): the linter's findings now stand against
  Onshape's own markers, recorded live.
* **Six grammar questions asked in a live Onshape session** (checks 47-52): the bracketed form of a
  type declaration (`type X [1] typecheck Y;`, which the parser now accepts), `export annotation`
  (Onshape refuses it too), the statement form of `switch` (refused too), the `typeconvert` keyword
  (a top-level declaration form nobody knows), a `\u` escape that is half of a surrogate pair (the
  lexer now combines the pair into one character, as tokens.html requires), and the postfix `++` /
  `--`, which Onshape refuses: "Autoincrement operators (++ and --) are not allowed". The last one
  corrects the linter: `increment-operator` was an info, because the earlier observation of silence
  came from a file whose parse errors suppressed Onshape's semantic pass. It is an error now, and
  the recorded mutation baselines moved with it (`runs/mutation-*-v17`).
* **The lint gate is green.** `cargo clippy --workspace --all-targets -- -D warnings` passes
  with the workspace's own deny list (no panic, no `unwrap`, no silent conversion, no
  unchecked arithmetic or indexing) — 412 findings were open before.
* **A CI workflow** runs the format, lint, test and record gates on every push, with the
  approved Standard Library copy at its pinned commit.
* The crates carry a `description` and a `rust-version`; the changelog is this file.

## v6 — the golden standard (live Onshape)

* The linter calibrated against Onshape FeatureScript 3132: 45 probe Feature Studios and 70
  check files, each with a record, plus a differential scorecard against Onshape on the same
  text (corpus studios and 90 mutants).
* The severity, wording and default of every rule follow the recorded evidence; the rules
  that neither the documentation nor Onshape settles are marked *unverified*.
* The version policy: findings that depend on the Standard Library's version take another
  severity for a file that targets an older one.

## v5 — the FeatureScript linter

* The rule registry: an id, a default severity, a category, the basis, the documentation
  citation and the Onshape evidence for every rule.
* The standard library's copy as visibility and runtime data, never as a grammar reference.
* The bounds specifications, the feature dialog's parameters and the annotations.

## The memory audit and the depth limits

* The interpreter's recursion is bounded twice: a count of the calls and forced constants in
  progress (64) and the native stack in use (three quarters of the documented 2 MiB).
* The parser refuses a tree deeper than 128 levels, with a spanned error that names the limit.
* The value model, the standard library's memory and the linter's own memory were measured;
  the findings and their outcomes are in [docs/MEMORY_AUDIT.md](docs/MEMORY_AUDIT.md).
