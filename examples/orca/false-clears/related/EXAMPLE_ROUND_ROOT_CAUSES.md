# Root causes for the example-round CLI regressions

- **Date:** 2026-12-10
- **Scope:** the eleven `#[ignore]` probes in `crates/fscript/tests/example_round.rs` (examples 01–05) and the eight `#[ignore]` probes in `crates/fscript/tests/example_round/batches_2_3.rs` (examples 06–15).
- **Method:** ran `cargo test -p fscript --test example_round -- --include-ignored --test-threads=1` (6 passed, 11 failed) for round 1 and `cargo test -p fscript --test example_round batches_2_3 -- --include-ignored` (8 passed, 8 failed) for round 2, then traced each failing shape to the emitting code. Every claim below names the file and line that produces the behaviour; round-1 shapes were also reproduced directly with `target/release/fscript`.
- **Companion:** [EXAMPLE_ROUND_FINDINGS.md](EXAMPLE_ROUND_FINDINGS.md) (sections 3–7) records the observations; this report explains *why* each probe fails.

## Remediation status — 2026-12-11

All eleven root causes have been addressed on the `example-round-fixes` branch (base `4ad05f5`). All 19 former defect probes are normal, non-ignored tests, and the example-round suite now has 52 tests passing with zero ignored. The complete debug workspace suite and clippy gate pass. Original example sources were not modified, and live Onshape was not rerun during remediation.

The implementation also corrected several scope details found during the source audit:

- RC-3/4/9 use explicit effective-declaration semantics, with order-reversal coverage beyond bounds. Imported-collision reporting is limited to local constants: existing Onshape fixtures accept local `enum Color`, `function tag`, and operators beside imported names.
- RC-8 is fixed for `lint`, `eval`, and `std-check`; all missing/valueless `--std` usage errors exit 2.
- RC-5/10 use conservative per-feature analysis with dynamic-scope and cycle guards, not geometric inference.
- RC-11 preserves all 20 nested documentation rows across four symbols. At V3013+ `draft.fs` sets `inferReferences = true` and calls `addInferReferenceOptions`; only the pre-V3013 branch computes `referenceEntityDraftOptions`. The earlier text below sometimes states that direction backwards; this note supersedes it.

Everything below this section is the historical pre-remediation analysis.

## Outcome

| Test | Finding | Root cause |
|---|---|---|
| `parentheses_do_not_add_a_second_diagnosis` | F2 | RC-1 |
| `direct_and_aliased_uses_keep_each_parameter_error` | F2 | RC-1 |
| `sarif_can_track_each_parameter_using_a_shared_spec` | F2 | RC-2 |
| `bounds_analysis_uses_the_last_declaration_in_both_orders` | F4 | RC-3 |
| `strict_warning_gate_distinguishes_changed_and_repeated_defaults` | F4 | RC-4 |
| `patterned_union_flags_the_base_left_out_of_its_tools` | F1 | RC-5 |
| `each_literal_pattern_transform_needs_an_instance_name` | F1 | RC-5 |
| `fused_ribs_use_the_id_of_the_operation_that_created_the_copies` | F1 | RC-5 |
| `sarif_identifies_the_skipped_input_in_a_partial_run` | F5 | RC-6 |
| `all_skipped_does_not_claim_the_explicit_std_is_missing` | F5 | RC-7 |
| `std_option_requires_a_directory_argument` | F5 | RC-8 |

The six default tests pass and are not analysed here.

## Outcome — round 2 (examples 06–15)

| Test | Finding | Root cause |
|---|---|---|
| `std_collision_is_reported_at_the_enclosure_declaration` | F6 | RC-9 |
| `making_the_pinned_constant_public_introduces_a_collision` | F6 | RC-9 |
| `restored_union_id_targets_are_diagnosed_in_all_four_features` | F7 | RC-10 |
| `deferred_transform_needs_the_surviving_creator` | F7 | RC-10 |
| `strict_merge_distinguishes_equivalent_bounds_from_changed_unit_defaults` | F4 | RC-4 |
| `surface_draft_does_not_require_inference_options` | draft | RC-11 |
| `inferred_entity_mode_accepts_the_std_call_shape` | draft | RC-11 |
| `moving_parting_line_sides_to_the_outer_map_cannot_satisfy_the_nested_requirement` | draft | RC-11 |

The eight default tests in the module pass and are the controls (`delivered_features_and_both_prefixed_merges_pass_the_strict_gate`, `a_local_bounds_name_can_coexist_with_a_qualified_or_invisible_std_export`, `private_imported_constant_does_not_collide_with_a_local_constant`, `a_reference_without_a_local_declaration_sees_only_the_public_pin`, `the_same_child_id_in_another_feature_can_create_a_body`, `deferred_transform_of_the_first_union_tool_stays_clean`, `naive_section_merge_marks_every_later_declaration_once`, `explicit_entity_mode_still_requires_the_reference_entity_array`).

## How the root causes relate

The eleven failures are not eleven independent defects. They cluster into three
shared mechanisms plus one orthogonal coverage gap, and several fixes touch the
same function.

### A. Finding identity is implemented three times, inconsistently

RC-1 and RC-2 are the same class of bug: a lossy key is used as the identity of
a finding.

- Suppression uses a span pair: `reported: HashSet<(u32, u32)>`
  (`crates/fs-analysis/src/bounds.rs:179`, inserted at `:207`, queried at `:228`).
- Deduplication uses the whole `Finding`: `Finding` derives `PartialEq`
  (`crates/fs-analysis/src/lib.rs:39-40`) and `analyze` sorts by
  `(span, rule, message)` then calls `dedup()` (`crates/fs-analysis/src/lib.rs:281-282`),
  so the message is part of the identity there.
- SARIF fingerprints use `rule + file + byte_start` only
  (`crates/fs-lint/src/lib.rs:724-731`), explicitly excluding the message.

Hence RC-1 (span-only key → a finding that should have been suppressed is
emitted) and RC-2 (span-only key → two findings that should be distinct collide)
are the two failure directions of one design flaw. A fourth notion exists too:
`drop_explained` relates findings by span containment
(`crates/fs-analysis/src/lib.rs:160-203`). The fix direction is one canonical
finding key — rule, the message or `Finding::subject`, and a span that identifies
the *subject* rather than the call site — used by suppression, dedup and the
fingerprint alike.

### B. Duplicate top-level declarations: one model, two symptoms

RC-3 and RC-4 are two views of the same missing concept: which duplicate is the
effective one.

- `ModuleModel::globals` keeps every declaration in source order
  (`crates/fs-analysis/src/model.rs:295`), but `ModuleModel::global` returns the
  first (`crates/fs-analysis/src/model.rs:349-351`), and `bounds::resolve` follows
  that (`crates/fs-analysis/src/bounds.rs:199`, `:284-288`). The bounds pass
  therefore models first-wins (RC-3).
- `check_structure` flags the *later* declarations as duplicates
  (`crates/fs-analysis/src/model.rs:732-737`), so the rule points at the
  declarations that the resolver is ignoring — an internal inconsistency.
- The rule's severity is a static `Info`
  (`crates/fs-analysis/src/rules.rs:231-232`) and its emission never compares
  initializers (RC-4).

Fixing RC-4 alone would warn about the collision while still analysing the wrong
specifier; fixing RC-3 alone would analyse the right spec but leave the collision
at info. The tests pin both, so they are one work item. Note also that
`bounds::resolve` and the `Evaluator` are separate resolvers
(`crates/fs-analysis/src/eval.rs:59-67`), so a last-wins change in the model must
not silently diverge from the interpreter.

### C. The `Report` is the source of truth; the renderers project it lossily

RC-6, RC-7 and RC-8 all live in the run-outcome layer, and RC-8 feeds RC-7.

- JSON serialises the whole `Report` (`crates/fs-lint/src/lib.rs:281-300`).
- Text adds the std summary from `report.std_dirs`, which is populated only after
  a successful read (`crates/fs-lint/src/lib.rs:511-517`, printed at `:598-600`).
  When every input is skipped, the summary is wrong (RC-7).
- SARIF is built from `report.diagnostics` alone
  (`crates/fs-lint/src/lib.rs:669-694`), so `file_errors` never reach the feed
  (RC-6).
- The exit status is computed separately in `main` from `report.summary`
  (`crates/fscript/src/main.rs:481-489`), and `--std` is parsed without a
  missing-value guard (`crates/fscript/src/main.rs:413`). A silently dropped
  `--std` leaves `cfg.std_dir` unset, which is exactly the state that makes the
  text summary print "none found" (RC-8 → RC-7).

So the three formats can disagree with each other and with the exit code on the
same partial run. A shared projection (or a `RunOutcome` value carrying the
effective std dir and the file errors) plus one fixture matrix — text, JSON and
SARIF over {clean, partial, all-skipped} — would cover RC-6 and RC-7 together.

### D. RC-5 is a missing relational rule over data the linter already loads

The std documentation index already carries the contracts RC-5 needs:
`opPattern`'s definition fields include `transforms` (array, required) and
`instanceNames` (array, required) (`crates/fs-analysis/data/std_index.json:2851-2883`),
and `qPatternInstances` is documented as the consumer of an `opPattern`'s
instance names (`crates/fs-analysis/data/std_index.json:6692-6710`). The
`definition_fields` pass validates each field's presence and value type
(`crates/fs-analysis/src/scope/calls.rs:198-329`) but never relates two fields,
so `instanceNames.len == transforms.len` is unchecked. The same pass is the
natural home for that check; the `qCreatedBy` producer-ID check needs operation
dataflow and is the larger of the three. In spirit this cluster resembles A: the
information is present, the relation is not computed.

### Fix-ordering consequences

- RC-1 and RC-3 both live in `bounds::resolve` / `bounds::check`; a refactor that
  makes `resolve` return the spec site it analysed (RC-1) can also make it follow
  the last declaration (RC-3). Land and test them together.
- RC-8 should be fixed before or with RC-7: it removes a trigger for the
  misleading summary and makes the RC-7 reproduction deterministic.
- RC-4's severity change must survive `apply_version_policy`
  (`crates/fs-analysis/src/lib.rs:294-345`) and be counted in `summary.warning`,
  or `--max-warnings 0` will still exit 0.
- RC-6 is independent of the bounds work but shares fixtures with RC-7; extend
  the existing `mixed_input_failures_preserve_each_error_and_the_std_actually_used`
  control into a format matrix rather than adding one-off probes.

## How the second-round root causes relate

The eight new failures reduce to three new mechanisms (RC-9, RC-10, RC-11); the
fourth is RC-4 again. Two of the three are the round-1 clusters in a new place,
and together the fifteen failures expose four cross-cutting patterns.

### E. RC-9 is the third symptom of the duplicate-name model (cluster B)

RC-3, RC-4 and RC-9 are one concept — which top-level name is effective and which
collisions matter — implemented three times over three different universes:

- RC-3: `bounds::resolve` picks the first of several local declarations
  (`crates/fs-analysis/src/model.rs:349-351`).
- RC-4: `check_structure` flags every later local declaration at info, without
  comparing initializers (`crates/fs-analysis/src/model.rs:732-737`).
- RC-9: `check_structure` iterates `model.globals.keys()` only
  (`crates/fs-analysis/src/model.rs:722`), while the imported names the module can
  see live in `std_scope` and `ns_scopes`
  (`crates/fs-analysis/src/model.rs:183-237`). Nothing compares the two universes.

So the rule's universe is "this file's declarations", but Onshape's is "this
file's declarations plus every visible imported symbol". The example-07 note
records the consequence: Onshape rejected the first revision with
`error 250:7 Duplicate top level symbol name 'LENGTH_BOUNDS'`, because
`onshape/std/valueBounds.fs` already exports it, while the linter reported 0/0/0
(`examples/notes/example-07-drafted-enclosure.md:175-181`). The two controls pin
the boundary of the fix: a qualified `bounds::LENGTH_BOUNDS`, an invisible
`units.fs` name, a function-local `const`, and a *non-exported* pinned constant
must all stay clean (`a_local_bounds_name_can_coexist_with_a_qualified_or_invisible_std_export`,
`private_imported_constant_does_not_collide_with_a_local_constant`).

A latent second symptom: `ModuleModel::enum_members` checks `globals` first and
returns `None` when the local declaration is not an enum
(`crates/fs-analysis/src/model.rs:399-407`), so a local `const EntityType = 1;`
also shadows the std enum for member lookup. The collision is not only
unreported; it changes resolution.

### F. RC-10 is RC-5's operation-body half (cluster D)

RC-5 and RC-10 are the same missing pass. `analyze` runs exactly five passes
(`crates/fs-analysis/src/lib.rs:224-243`) — structure, scope, feature, bounds,
typecheck — and none of them models operation results, operation IDs or boolean
body consumption. The registry's only mention of `opBoolean` is a doc string
recording that Onshape shows no static marker for an op call
(`crates/fs-analysis/src/rules.rs:327`); no rule names `qCreatedBy`, `opTransform`
or `opPattern`. Hence:

- a `qCreatedBy` of a restored/empty union target is not evaluated
  (`restored_union_id_targets_are_diagnosed_in_all_four_features`: zero
  diagnostics for the four features);
- a deferred query passed to `opTransform.bodies` is not evaluated either
  (`deferred_transform_needs_the_surviving_creator`: zero diagnostics).

The controls pin the boundary: `deferred_transform_of_the_first_union_tool_stays_clean`
(the query names a surviving tool of the union) and
`the_same_child_id_in_another_feature_can_create_a_body` (the same child id with
a valid producer) must stay clean.

### G. RC-11 is a flat-schema cluster: the index projects nested docs, the checker reads the projection

The documentation index is generated from `library.html` by
`tools/extract_std_index.py`. Its field table keeps one level: a `top-level` row
names a parameter, and every `subfield` row is appended to that parameter's list
with no nesting (`tools/extract_std_index.py:103-142`). A field with no
`@optional`/`@requiredif` note defaults to `requirement: "required"`
(`tools/extract_std_index.py:119`). `definition_fields` then builds `present`
from the top-level map entries only (`crates/fs-analysis/src/scope/calls.rs:206-213`)
and evaluates required and conditional fields against that flat set (`:267-327`,
`condition_met` reading top-level entries at `:466-475`). The std source is
nested: `opDraft`'s `inferReferenceOptions` group contains `partingLineSides`,
`secondAngle`, `partingEdges`, `hintFaces`, ...
(`corpus/std-3132-snapshot/geomOperations.fs:481-510`).

The three draft probes are three directions of that mismatch:

- **Container marked required.** `inferReferenceOptions` is unmarked in the std
  doc, so the extractor records it `required`
  (`crates/fs-analysis/data/std_index.json:1377-1380`). Removing it from a
  `REFERENCE_SURFACE` draft draws two `missing-definition-field` infos
  (`surface_draft_does_not_require_inference_options`). The example-07 note
  records the same two infos and the workaround of adding
  `"inferReferenceOptions" : {}` (`examples/notes/example-07-drafted-enclosure.md:140-151`).
- **Nested value invisible.** `partingLineSides` is documented as a top-level
  conditional on `inferReferences == true`
  (`crates/fs-analysis/data/std_index.json:1382-1397`). Supplied correctly *inside*
  `inferReferenceOptions`, it is not in `present`, so the conditional fires
  (`inferred_entity_mode_accepts_the_std_call_shape`). The same probe also draws
  `referenceEntityDraftOptions` (`:1330-1345`), which the std's `draft` feature
  computes itself when `inferReferences` is true
  (`corpus/std-3132-snapshot/draft.fs:292-313`, `addInferReferenceOptions` at
  `:277-290`).
- **Misnested value accepted.** Moving `partingLineSides` to the outer map puts it
  in `present`, so the flat conditional is satisfied and the misnesting is silent
  (`moving_parting_line_sides_to_the_outer_map_cannot_satisfy_the_nested_requirement`).

The correction layer that should catch this has its own coverage gap:
`facts::collect` handles `ItemKind::Function` only
(`crates/fs-analysis/src/stdgraph.rs:323`), so `export const opDraft = function(...)`
has no field facts at all, and the `facts` branches at
`crates/fs-analysis/src/scope/calls.rs:273-303` never run for it. The index is the
only source, and the index is flat.

### Cross-round patterns

1. **The check consults a lossier representation than the one that holds the
   truth.** RC-1 (suppression keyed on the call argument instead of the resolved
   spec), RC-3 (first declaration instead of the effective one), RC-9 (`globals`
   instead of `globals` + `std_scope`/`ns_scopes`), RC-11 (flat field list instead
   of the nested std doc). In each case the information needed is already loaded;
   the rule reads a different structure.
2. **Severity is static, so a rule cannot express "it depends on the values".**
   RC-4 (equivalent vs changed initializers) and RC-11 (`inferReferenceOptions`
   required vs optional, `referenceEntityDraftOptions` required only when
   `inferReferences` is false) both need a per-finding decision the registry's
   single severity cannot carry. `Finding::with_severity` exists
   (`crates/fs-analysis/src/lib.rs:71-74`) but these emission sites do not use it.
3. **Relational checks over data the linter already loads are missing.** RC-5/RC-10
   (operation IDs vs queries, `instanceNames` vs `transforms`, targets vs tools),
   RC-9 (local name vs imported name), RC-11 (nested field vs parent field, field
   vs sibling condition). This is the largest cluster and the one the findings note
   ranks highest.
4. **The secondary/correction layer has coverage gaps.** RC-6 (SARIF from
   `diagnostics` only), RC-7 (`std_dirs` recorded only after a successful read),
   RC-11 (`facts::collect` skips const-wrapped ops). The primary check and the
   layer that should correct it disagree.

### Fix-ordering consequences (round 2)

- RC-3, RC-4 and RC-9 all live in the `duplicate-top-level` path
  (`crates/fs-analysis/src/model.rs:722-737`) and the `globals` model. One
  "effective top-level name" helper — local declarations plus visible imported
  exports, last-wins, equivalence-aware — would address all three; the bounds
  resolver (RC-3) and the collision check (RC-9) must agree on which declaration
  wins.
- RC-4's severity change must survive `apply_version_policy`
  (`crates/fs-analysis/src/lib.rs:294-345`) and be counted in `summary.warning`,
  or `--max-warnings 0` still exits 0 (the new test observes `(0, (4, 0))`).
- RC-11 has two independent parts: make the field model nesting-aware (fixes the
  nested-value and misnested-value probes) and make `facts::collect` cover
  const-wrapped ops / mark unmarked containers optional (fixes the
  container-required probe). Land them together or the flat index will keep
  overriding the source.
- RC-10 is the largest new work item (a dataflow pass); RC-5's narrower
  `instanceNames`/`transforms` relation can land first in the same
  `definition_fields` function.

## RC-1 — the value-only advisory is suppressed by the wrong span

**Tests:** `parentheses_do_not_add_a_second_diagnosis`, `direct_and_aliased_uses_keep_each_parameter_error`.

`bounds::check` runs in two phases:

1. For every quantity predicate in a dialog feature precondition it resolves the bounds argument
   (`crates/fs-analysis/src/bounds.rs:199`) and, when it is a map, analyses it with
   `value_only: false`, then records the **call argument's** span:
   `reported.insert((arg.span.start, arg.span.end))` (`crates/fs-analysis/src/bounds.rs:207`).
2. It walks every tagged `value as T` site and emits the `[value only: ...]` info unless the
   site was reported: `reported.contains(&(site.span.start, site.span.end))`
   (`crates/fs-analysis/src/bounds.rs:228`). A site is the whole `as` expression
   (`as_sites`, `crates/fs-analysis/src/ast_util.rs:42-49`).

The key mismatch is the defect. Suppression only works when the call argument *is* the `as`
expression:

- inline, unparenthesized: `arg.span == site.span` → suppressed (this is why the plain inline
  form is clean);
- named constant `B` / alias `ALIAS`: `arg` is the identifier, `site` is the declaration's `as`
  expression → no match → the info is emitted beside the error;
- parenthesized inline `(BAD)`: `arg` is the `Paren` expression, `site` is the inner `as`
  expression → no match → the info is emitted.

Direct reproduction (`--no-std --format json`):

- `const B = BAD; const ALIAS = B;` used at two parameters: one `info` plus two `error`
  findings, all at `byte_start` 122, plus `precondition-analysis-failed`.
- `isLength(definition.bore, (BAD))`: one `info` plus one `error` at `byte_start` 347.

**Classification:** bug (the suppression key is the argument, not the resolved spec).

**Remedy:** have `resolve` return the span of the spec expression it actually analysed (the `as`
expression, or the map literal) and key `reported` on that, or record both the argument span and
the resolved site span. Keep the advisory for a spec that is never used as bounds — the passing
test `a_spec_used_only_as_a_value_keeps_its_advisory` pins that.

## RC-2 — the SARIF fingerprint ignores the message

**Test:** `sarif_can_track_each_parameter_using_a_shared_spec`.

`fingerprint` hashes only the rule, the file and `byte_start`
(`crates/fs-lint/src/lib.rs:724-731`). The two errors for `definition.bore` and `definition.outer`
point at the same bounds entry, so they share `byte_start`, rule and file and receive the same
fingerprint. Observed: both `partialFingerprints["fscript/v1"] == "113a019d05192852"`.

**Classification:** bug (the fingerprint cannot distinguish two results at one location).

**Remedy:** include the message — or a stable discriminator such as the `definition.<param>:`
prefix — in the hashed bytes. This changes the `partialFingerprints` value of existing findings,
which SARIF consumers use to track a result across runs; that is the intended correction, but it
should be called out in the changelog.

## RC-3 — bounds resolution uses the first duplicate declaration

**Test:** `bounds_analysis_uses_the_last_declaration_in_both_orders`.

`bounds::resolve` follows an identifier with `model.global(n)`
(`crates/fs-analysis/src/bounds.rs:199` and `:284-288`). `ModuleModel::global` returns the first
entry: `self.globals.get(name).and_then(|v| v.first())`
(`crates/fs-analysis/src/model.rs:349-351`), and `globals` is populated in source order
(`crates/fs-analysis/src/model.rs:295`). The first declaration therefore wins.

Observed, matching a first-wins resolver:

- `BAD` then `GOOD`: `bound-spec-shape` error at line 3, exit 1.
- `GOOD` then `BAD`: no error, exit 0, only the value-only info at line 4 beside the duplicate
  notice.

The test encodes the opposite (last-wins) semantics described in the findings note.

**Classification:** bug (the analyzer disagrees with the last-wins behaviour it is meant to model).

**Remedy:** resolve the *last* declaration for value lookup in the bounds pass (for example a
`global_last`/`init_last` accessor, or have `resolve` use the last `Global` of the name). Keep
`ModuleModel::global`'s first-wins behaviour for the passes that rely on it; the interpreter
behind `Evaluator` has its own resolution and is a separate question.

## RC-4 — `duplicate-top-level` is unconditionally info

**Tests:** `strict_warning_gate_distinguishes_changed_and_repeated_defaults`,
`strict_merge_distinguishes_equivalent_bounds_from_changed_unit_defaults`.

The rule is registered at `Info` (`crates/fs-analysis/src/rules.rs:231-232`) and emitted without
comparing initializers in `check_structure` (`crates/fs-analysis/src/model.rs:732-737`). The
strict gate only looks at warnings (`crates/fscript/src/main.rs:484-489`), so both the identical
and the differing-default cases stay info and exit 0. The test expects a warning (exit 1) only
when the initializers differ.

The round-2 test is the same mechanism at scale: a naive merge of examples 11–15
declares 14 names twice; four repeats (T and Pi, different whitespace only) should
stay info and ten later maps with changed unit defaults should warn, giving
`(1, (4, 10))`. Observed `(0, (4, 0))`: the four equivalent repeats are correctly
counted as info, and the ten changed ones are info too, so the strict gate exits 0.
The control `naive_section_merge_marks_every_later_declaration_once` proves all 14
sites are located correctly, so only the severity split is missing.

**Classification:** policy gap (the findings note proposed exactly this escalation).

**Remedy:** compare `Global::init` for the duplicated name and emit a warning-severity finding
when they differ (the per-finding override `Finding::with_severity` already exists,
`crates/fs-analysis/src/lib.rs:71-74`), keeping the identical case at info. Decide whether the
severity lives in the registry or is chosen at the emission site.

## RC-5 — no operation, pattern or body-accounting analysis

**Tests:** `patterned_union_flags_the_base_left_out_of_its_tools`,
`each_literal_pattern_transform_needs_an_instance_name`,
`fused_ribs_use_the_id_of_the_operation_that_created_the_copies`.

`analyze` runs exactly five passes (`crates/fs-analysis/src/lib.rs:224-243`):
`model::check_structure`, `scope::check`, `feature::check`, `bounds::check`,
`eval::check_typechecks`. None of them models operation results, operation IDs or boolean body
consumption, and no rule in the registry mentions `opPattern`, `qCreatedBy` or `opBoolean`
(a search over `crates/fs-analysis/src` finds the names only in the test fixture). The three
probes therefore report zero diagnostics:

- `opBoolean` with `tools` omitting the base: no scope/body-accounting pass compares the target
  and the tool set.
- `opPattern` with two `transforms` and one `instanceNames`: the definition-map checks validate
  field names and types against the documentation, but no check relates `instanceNames` to
  `transforms`.
- `qCreatedBy(id + "copy", ...)` where the producer is `id + "copies"`: no dataflow connects a
  pattern's operation ID to the query that consumes it, so neither an unused producer nor an
  empty query is reported.

**Classification:** coverage gap (the note's F1, highest impact).

**Remedy:** a new pass (or passes). Narrow starting points that would close these three probes:
relate `opPattern`'s `instanceNames` length to its `transforms`; track operation IDs created in
a feature body and warn on a `qCreatedBy`/`qConsumer` reference to an ID no operation declares;
and compare an `opBoolean`'s `targets` with the bodies its `tools` and the surrounding feature
actually produce. The note recommends gating example batches on Part-Studio insertion because
static analysis cannot prove fusion.

## RC-6 — SARIF drops unreadable inputs

**Test:** `sarif_identifies_the_skipped_input_in_a_partial_run`.

`render_sarif` builds `results` only from `report.diagnostics`
(`crates/fs-lint/src/lib.rs:669-694`); `report.file_errors` is never serialised. The exit status
still reflects the failure (`crates/fscript/src/main.rs:481-483`), but the SARIF document does
not. Observed: a run over `width.fs` + `missing.fs` produced one `duplicate-top-level` result and
no occurrence of `missing.fs` anywhere in the JSON.

**Classification:** bug (the report format loses information the JSON format keeps).

**Remedy:** represent each `FileError` in SARIF — for example a `result` with a level and the
file URI, or an `artifacts`/`invocations` entry — so a partial run is identifiable in the feed.
Keep the schema stable (fields are only added).

## RC-7 — the text summary claims no std library when every input was skipped

**Test:** `all_skipped_does_not_claim_the_explicit_std_is_missing`.

`lint_files` records `std_dirs`/`std_versions` only after a file is read successfully
(`crates/fs-lint/src/lib.rs:511-517`). When every input fails — missing path, invalid UTF-8, or
above `--max-file-size` — the loop never reaches that code, so `report.std_dirs` is empty even
though `--std std` was given explicitly. `render_text` then prints
`std library: none found (...)` whenever `std_dirs.is_empty()`
(`crates/fs-lint/src/lib.rs:598-600`). Observed output confirms the misleading line, with exit 1.

**Classification:** bug (the summary describes a std copy that was configured but never consulted).

**Remedy:** record the configured std directory once, before or independently of the per-file
reads (at minimum when `cfg.std_dir` is `Some`), or suppress the "none found" line when an
explicit `--std` was supplied. The JSON path already reports the std correctly when at least one
file is readable, which is why the mixed-input control passes.

## RC-8 — a trailing `--std` without a value is silently accepted

**Test:** `std_option_requires_a_directory_argument`.

The `lint` argument parser handles the flag as
`"--std" => cfg.std_dir = value().map(PathBuf::from)` (`crates/fscript/src/main.rs:413`).
`value()` returns `None` when `--std` is the last argument, and `.map` turns that into `None`, so
the flag is dropped and the run proceeds with auto-detection. Observed: `fscript lint ok.fs --std`
exits 0 and prints `std library: none found`. Every other value option in the same match checks
for a missing value and returns a usage error (for example `--max-warnings` at
`crates/fscript/src/main.rs:401-405`).

**Classification:** bug (inconsistent option parsing; the documented contract says a bad flag is
exit 2).

**Remedy:** require the value:
`let Some(v) = value() else { return bad("--std needs a directory".into()) }; cfg.std_dir = Some(PathBuf::from(v));`

## RC-9 — imported names are outside the duplicate-name check

**Tests:** `std_collision_is_reported_at_the_enclosure_declaration`,
`making_the_pinned_constant_public_introduces_a_collision`.

`check_structure`'s name-level rules iterate `model.globals.keys()`
(`crates/fs-analysis/src/model.rs:722`), and `duplicate-top-level` is emitted for
`gs.iter().skip(1)` of a single name's local declarations
(`crates/fs-analysis/src/model.rs:732-737`). Imported names never enter `globals`;
they are collected into `std_scope` (plain std imports at
`crates/fs-analysis/src/model.rs:203-218`, resolved non-std imports at `:220-237`)
and `ns_scopes` (namespaced imports at `:183-201`), and `ModuleModel::std_has`
reads `std_scope` (`:370-372`). No rule compares a local declaration against either
table.

Observed: `enclosure.fs` (example 07 with `ENCLOSURE_LENGTH_BOUNDS` renamed to
`LENGTH_BOUNDS`), `direct.fs` (a direct `valueBounds.fs` import plus a local
`LENGTH_BOUNDS`) and `enum.fs` (a local `const EntityType = 1;`) all lint with
exit 0 and no diagnostics. The same holds for a pinned Feature Studio export:
`making_the_pinned_constant_public_introduces_a_collision` writes a consumer that
imports `public.fs` (which has `export const WIDTH_BOUNDS = 30;`) through
`--import-map` and declares `const WIDTH_BOUNDS = 15;` — exit 0, `[]`.

This is not hypothetical: the example-07 note records that Onshape rejected the
first revision with `error 250:7 Duplicate top level symbol name 'LENGTH_BOUNDS'`,
because `onshape/std/valueBounds.fs` already exports it, while the linter reported
0/0/0 (`examples/notes/example-07-drafted-enclosure.md:175-181`; the delivered
file now carries the comment at `examples/example-07-drafted-enclosure.fs:19-20`).
`onshape-std-library-mirror/common.fs` re-exports `units.fs` and `valueBounds.fs`
(`onshape-std-library-mirror/common.fs:32-33`), and `valueBounds.fs` exports
`LENGTH_BOUNDS` (`onshape-std-library-mirror/valueBounds.fs:266`), so the
enclosure's `common.fs` import makes the name visible.

**Classification:** coverage gap (the rule's universe is intra-file; Onshape's is
module + visible imports).

**Remedy:** in the name-level loop, compare each local top-level declaration
against the visible imported names (`std_scope` keys and `ns_scopes` inner names,
or `std_has` for the unqualified case) and emit the same `duplicate-top-level`
finding at the local declaration. Only *exported* imported names count: the
controls pin that a non-exported pinned constant
(`private_imported_constant_does_not_collide_with_a_local_constant`) and a
qualified or invisible name
(`a_local_bounds_name_can_coexist_with_a_qualified_or_invisible_std_export`)
stay clean. Note the latent resolution consequence: `enum_members` checks
`globals` first (`crates/fs-analysis/src/model.rs:399-407`), so a local
`const EntityType` also shadows the std enum for `EntityType.BODY` lookup.

## RC-10 — no operation-body / producer-ID dataflow

**Tests:** `restored_union_id_targets_are_diagnosed_in_all_four_features`,
`deferred_transform_needs_the_surviving_creator`.

`analyze` runs exactly five passes (`crates/fs-analysis/src/lib.rs:224-243`):
`model::check_structure`, `scope::check`, `feature::check`, `bounds::check`,
`eval::check_typechecks`. None of them models operation results, operation IDs, or
boolean body consumption, and no rule in the registry names `qCreatedBy`,
`opTransform` or `opPattern`; the only textual mention of `opBoolean` is a doc
string recording that Onshape shows no static marker for an op call
(`crates/fs-analysis/src/rules.rs:327`). The probes therefore report zero
diagnostics:

- the four features with a restored union id (`qCreatedBy(id + "fuse"/"merge"/"base", ...)`
  or `qCreatedBy(fusedId, ...)`) produce `[]`; the test looks for a finding at the
  query line or the `"targets"` line mentioning union/body/target/empty
  (`restored_union_id_targets_are_diagnosed_in_all_four_features`).
- a `qCreatedBy` of the union id itself, built before the union and consumed later
  by `opTransform.bodies`, produces `[]`
  (`deferred_transform_needs_the_surviving_creator`).

The controls pin the boundary: `deferred_transform_of_the_first_union_tool_stays_clean`
(the query names a surviving tool of the union) and
`the_same_child_id_in_another_feature_can_create_a_body` (the same child id with
a valid producer) must stay clean.

**Classification:** coverage gap (the linter's F7; same family as RC-5).

**Remedy:** a dataflow pass over feature bodies that tracks operation IDs and the
bodies they produce and consume, then evaluates `qCreatedBy`/`qConsumer`
references (including a query bound to a constant before its producer and
consumed later by `opTransform`/`opBoolean`). RC-5's narrower `instanceNames` ↔
`transforms` relation can land first, in `definition_fields`.

## RC-11 — the definition-field model is flat while the std docs are nested

**Tests:** `surface_draft_does_not_require_inference_options`,
`inferred_entity_mode_accepts_the_std_call_shape`,
`moving_parting_line_sides_to_the_outer_map_cannot_satisfy_the_nested_requirement`.

`tools/extract_std_index.py` builds each symbol's field table from `library.html`
rows: a `top-level` row names a parameter, and every `subfield` row is appended to
that parameter's list with no nesting (`tools/extract_std_index.py:103-142`); a
field with no `@optional`/`@requiredif` note defaults to
`requirement: "required"` (`tools/extract_std_index.py:119`). `definition_fields`
then builds `present` from the top-level map entries only
(`crates/fs-analysis/src/scope/calls.rs:206-213`) and checks required fields
(`:267-305`) and conditional fields (`:307-327`, `condition_met` reading top-level
entries at `:466-475`) against that flat set. The std source is nested: `opDraft`'s
`inferReferenceOptions` group contains `partingLineSides`, `secondAngle`,
`alongPull`, `negateSecondPullDirection`, `negatePullVec`, `partingEdges` and
`hintFaces` (`corpus/std-3132-snapshot/geomOperations.fs:481-510`).

Three consequences:

- **Container required.** `inferReferenceOptions` is unmarked in the std doc, so
  the index records it `required`
  (`crates/fs-analysis/data/std_index.json:1377-1380`). Removing it from the two
  `REFERENCE_SURFACE` drafts in example 07 draws two `missing-definition-field`
  infos (`surface_draft_does_not_require_inference_options`; observed `(0, [two
  infos at surface.fs:167 and :199])`). The example-07 note records the same two
  infos and the workaround of adding `"inferReferenceOptions" : {}`
  (`examples/notes/example-07-drafted-enclosure.md:140-151`).
- **Nested value invisible.** `partingLineSides` is a top-level conditional on
  `inferReferences == true` in the index
  (`crates/fs-analysis/data/std_index.json:1382-1397`). Supplied correctly inside
  `inferReferenceOptions`, it is not in `present`, so the conditional fires; the
  same probe also draws `referenceEntityDraftOptions` (`:1330-1345`), which the
  std's `draft` feature computes itself when `inferReferences` is true
  (`corpus/std-3132-snapshot/draft.fs:292-313`, `addInferReferenceOptions` at
  `:277-290`). Observed: two `missing-conditional-definition-field` warnings,
  exit 1.
- **Misnested value accepted.** Moving `partingLineSides` to the outer map puts it
  in `present`, so the flat conditional is satisfied and nothing is reported about
  the misnesting
  (`moving_parting_line_sides_to_the_outer_map_cannot_satisfy_the_nested_requirement`;
  observed only the `referenceEntityDraftOptions` warning).

The correction layer that should override the index has its own gap:
`facts::collect` handles `ItemKind::Function` only
(`crates/fs-analysis/src/stdgraph.rs:323`), so
`export const opDraft = function(...)` has no field facts and the `facts`
branches at `crates/fs-analysis/src/scope/calls.rs:273-303` never run for it.

**Classification:** bug in the schema projection (nesting lost), plus a coverage
gap in the facts layer.

**Remedy:** preserve nesting in the index (or descend into nested maps in
`definition_fields`, matching a field's documented parent), and treat an unmarked
`@field ... {{ ... }}` container as optional. Independently, extend
`facts::collect` to const-wrapped `export const opX = function(...)` so the std
source can correct the index; `referenceEntityDraftOptions`'s condition also needs
the `inferReferences` escape the std source shows.

## Verification

```bash
cargo test -p fscript --test example_round -- --include-ignored --test-threads=1
cargo test -p fscript --test example_round batches_2_3 -- --include-ignored
```

Round 1: 6 passed, 11 failed. Round 2: 8 passed, 8 failed. The default tests are
the controls — round 1: `quantity_shape_errors_depend_on_dialog_context`,
`a_spec_used_only_as_a_value_keeps_its_advisory`,
`patterned_tools_are_valid_for_a_union_and_a_scoped_cut`,
`checking_two_studios_together_keeps_their_width_constants_separate`,
`mixed_input_failures_preserve_each_error_and_the_std_actually_used`,
`adjacent_annotations_recover_before_the_next_dialog`; round 2: the eight named in
the round-2 outcome table. They pass on the same revision and should stay green as
the fixes land.
