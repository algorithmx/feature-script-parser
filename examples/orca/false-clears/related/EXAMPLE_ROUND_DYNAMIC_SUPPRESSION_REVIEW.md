# Bug in the Bug Fix: Dynamic Operation Diagnostics Over-Suppression

**Date:** 2026-12-12  
**Status:** fixed and verified  
**Scope:** the recent example-round remediation through commit `b17eb89`, followed by the diagnostic-suppression review, deeper control-flow/scoping/soundness audit, and the comprehensive fix in `crates/fs-analysis/src/operations.rs`

## 1. Executive summary

The example-round remediation did **not** consist only of suppressing linter findings. The original RC-1–RC-11 defects have focused fixes and enabled regression probes, and the original example sources were not edited to make failures disappear.

However, the new operation/query analyzer introduced two genuine over-suppression defects:

1. Literal `opPattern` cardinality mismatches are skipped inside `if`, `for`, and other control flow.
2. `qCreatedBy` on a UNION operation ID is skipped when the UNION producer is conditional.

These are **control-logic granularity bugs**, not an architectural failure. The implementation uses one `dynamic` classification for control-flow uncertainty, producer uncertainty, and contract certainty. Those categories need different treatment.

The original full gate and independent final review passed before these defects were identified, but the passing suite does not make the two expectations correct. The affected tests currently encode false-negative behavior by asserting empty diagnostic lists.

## 2. Investigation chronology

### Round 1 — mechanism-first remediation

The work began with `EXAMPLE_ROUND_ROOT_CAUSES.md` and `EXAMPLE_ROUND_FINDINGS.md`. Eleven root causes were traced through bounds handling, duplicate-name resolution, SARIF/reporting, operation/body analysis, imported symbols, and nested Standard Library metadata.

The original 19 ignored probes were reproduced, then made normal passing tests. Subsequent review added conservative guards for dynamic IDs, opaque helpers, shadowed operations, and conditional fields.

### Round 2 — merge and grouped commits

The changes were merged into the main worktree and committed in four groups:

- `e4337b9` — analysis: repair example-round semantic regressions
- `bab80d1` — cli: preserve lint run outcomes
- `d9fa512` — tests: cover example-round regressions
- `b17eb89` — docs: record remediation and example evidence

The full gate and Rust 1.85 suite passed. All three mutation baselines matched, and peak RSS was 166,624 KiB. The commits were pushed to `origin/main` as a fast-forward.

### Round 3 — diagnostic-suppression audit

A later review asked whether legitimate errors or warnings had been eliminated merely to make the linter quiet. The evidence did not support that broad conclusion: original examples were unchanged, and the original probes actively require many errors and warnings.

Two exceptions were found in the new operation-analysis code and its tests.

### Round 4 — root-cause classification

The two exceptions were analyzed to determine whether the analyzer architecture was wrong. The conclusion was that the two-phase architecture is sound, but the `dynamic` predicate suppresses checks that do not depend on dynamic knowledge.

### Round 5 — this report

This document records the defect, why it occurred, its scope, and the fix and verification required before the issue can be considered closed.

## 3. Defect A: literal pattern cardinality is skipped inside control flow

### Evidence

`crates/fs-analysis/src/operations.rs:151-154` skips every operation marked `dynamic` before dispatching to `check_pattern`:

```rust
for operation in &flow.operations {
    if operation.dynamic {
        continue;
    }
```

`crates/fscript/tests/example_round.rs:316-324` then creates a pattern with two transforms but only one instance name, places it inside both `if` and `for`, and requires an empty diagnostic list:

```rust
let mismatched = change_once(RIBS, r#"["a", "b"]"#, r#"["a"]"#);
for prefix in ["if (true) {", "for (var i = 0; i < 1; i += 1) {"] {
    // ... wrap opPattern in control flow ...
    assert_eq!(r["diagnostics"], json!([]), "{r}");
}
```

### Why this is a defect

The number of elements in both arrays is literal and statically known. `pattern-instance-name-count` should fire whenever `transforms.len() != instanceNames.len()`, regardless of whether the call occurs inside conditional or looping control flow.

Skipping it is not conservative uncertainty handling; it is a false negative for a documented `opPattern` contract.

## 4. Defect B: conditional UNION producers suppress `qCreatedBy` diagnostics

### Evidence

`crates/fs-analysis/src/operations.rs:230-234` skips query diagnostics whenever the producer ID is in `dynamic_producers`:

```rust
if flow.dynamic_producers.contains(&id) {
    continue;
}
```

`crates/fscript/tests/example_round/batches_2_3.rs:334-341` wraps the UNION in `if (true)` and requires no diagnostics:

```rust
let src = change_once(&src, "        opBoolean(context", "        if (true) {\n        opBoolean(context");
// ... deferred qCreatedBy consumed by opTransform ...
assert_eq!(lint(&s, &["move.fs"], &[]), (0, vec![]));
```

### Why this is a defect

The Standard Library documents that when several bodies merge, **the identity of the earliest tool is preserved** (`corpus/std-3132-snapshot/geomOperations.fs:134-137`). The UNION operation does not create a body under its own operation ID.

Therefore `qCreatedBy(<union operation id>, EntityType.BODY)` is invalid whenever that query is consumed. Whether the UNION is conditional does not change the identity rule.

## 5. Root cause: over-broad conservatism, not architecture

The implementation uses `dynamic` for three distinct states:

| State | Correct handling |
|---|---|
| Control flow is conditional or looping | Do not automatically discard statically provable contracts |
| Producer ID, helper result, or query provenance is unknown | Stay silent unless a local fact is proven |
| Literal pattern cardinality or UNION identity is known | Report the violation regardless of control flow |

The two-phase architecture—collect producers/aliases first, then evaluate operation/query relations—is appropriate. The defect is the rule-selection predicate: `operation.dynamic` and `dynamic_producers` are applied to all checks instead of only to checks that require proving a producer or membership relationship.

This is a **conservatism-granularity bug in control logic**. No analyzer rewrite is needed.

## 6. What was not a blanket suppression problem

The original documented failures were not merely hidden:

- All 19 original defect probes are enabled and assert their required behavior.
- `restored_union_id_targets_are_diagnosed_in_all_four_features` requires diagnostics for the original UNION-ID failures.
- `std_collision_is_reported_at_the_enclosure_declaration` requires an imported-name collision error at the declaration.
- Changed duplicate initializers produce warnings, and imported constant collisions produce errors.
- Bounds errors remain while only contradictory duplicate infos are removed; independent legacy-min/max findings remain.
- `explicit_entity_mode_still_requires_the_reference_entity_array` and omitted-inference cases still require the manual-options warning.
- The 25 original example `.fs` files were not edited to make failures disappear.

The baseline changes were classified. They reflect richer Standard Library facts, optional map containers, corrected operation handling, and deduplication—not a general effort to silence legitimate findings.

## 7. Impact and severity

**Severity: Important.** These are false negatives in a new correctness check. Users can receive a clean lint result for code that violates a documented pattern or body-identity contract.

**Scope:** the two dynamic-operation checks described above. No evidence supports a claim that all recent remediation was suppression. The original straight-line examples remain covered, but conditional or looping FeatureScript code can be affected.

The full gate alone is insufficient evidence of correctness because the affected tests currently assert the false-negative behavior.

## 8. Required fix

The fix should narrow dynamic suppression to provenance-sensitive checks only:

1. Always evaluate literal pattern array cardinality.
2. Always report `qCreatedBy` on a known UNION operation ID, including conditional UNION producers.
3. Continue suppressing checks that require proving an unknown producer or query membership:
   - near-miss ID suggestions;
   - target/tools membership with unknown provenance;
   - opaque helper results and shadowed operations.

Do not change the appropriate handling for dynamic aliases, opaque helpers, unknown conditions, or shadowed operations.

## 9. Required regression matrix

| Case | Expected result |
|---|---|
| Two transforms and one instance name inside `if` | `pattern-instance-name-count` |
| Same mismatch inside `for` | `pattern-instance-name-count` |
| Matching literal arrays inside control flow | No finding |
| `qCreatedBy` of a conditional UNION consumed by `opTransform` | `invalid-operation-body-query` |
| `qCreatedBy` of the surviving first UNION tool | No finding |
| Unknown/dynamic helper-produced ID | No finding |
| Tied near-miss candidates | No finding |
| Shadowed operation or query function | No finding |
| Unknown target/tools provenance | No finding |

Each new or changed guardian must fail on the pre-fix code and pass after the fix. The current `[]` expectations for the two affected tests must be replaced with the rule-specific assertions rather than simply deleted.

## 10. Verification required before closing

1. Run the focused dynamic-operation guardians in RED and confirm the expected failures on the pre-fix implementation.
2. Implement only the predicate changes needed for the two contract-certainty classes.
3. Run the focused guardians in GREEN, including all conservative controls.
4. Run the complete example-round suite and the workspace suite.
5. Run the full project gate and review corpus/mutation deltas for false positives.
6. Obtain a final independent review of the two fixes and their test matrix.

## 11. Conclusion

The recent remediation was not simply a blunt suppression of the original linter failures. Most original defects have substantive fixes and active regression coverage.

Nevertheless, the new operation analyzer contained over-suppression defects (literal `opPattern` mismatches under control flow, conditional UNION queries, dominating conditional `opBoolean` tools, block-local `const` aliases, and dynamic consumer IDs) alongside missing soundness and scoping granularity.

### Resolution (2026-12-12)

`crates/fs-analysis/src/operations.rs` was refactored while preserving the two-phase architecture to separate:

1. **Lexical `Env` + `StaticVal`**: block-scoped `const` bindings, `var`/loop/`catch`/parameter shadowing, cycle-safe top-level `const` fallback, and parameter-type-aware `Context`/`Id` detection.
2. **Hierarchical `IdKey` + `QueryNode`**: prefix-aware `Id` paths (`makeId`, `ANY_ID` / `*` wildcard rejection), verified `BooleanOperationType` / `EntityType` enums, 2–4-arg `qUnion`, pipe syntax, and query filters (`qBodyType`, `qEntityFilter`, `qSubtraction`, etc.) resolved in phase 2.
3. **Control-flow dominance + `ProducerKind` lattice**: statement and expression branches (`If`, `For`, `ForIn`, `While`, `Try`, `Ternary`, `Switch`, short-circuit `&&`/`||`/`??`) track prefix dominance without blinding local invariants (`pattern-instance-name-count`) or negative identity rules (`invalid-operation-body-query` for destructive `UNION`s where `keepTools`/`makeSolid` are absent or `false`).
4. **Expanded coverage and soundness guards**: covers all standard body creators and body-consuming operations across features, functions, operators, and lambdas; tracks non-std `opaque_prefixes` without poisoning on known std utilities like `transformResultIfNecessary`; requires absent/false `targetsAndToolsNeedGrouping`; and enforces length-bounded near-miss suggestions at feature roots.

Verification: the false-negative `[]` assertions in `crates/fscript/tests/example_round.rs` and `crates/fscript/tests/example_round/batches_2_3.rs` were replaced with rule-specific assertions and confirmed RED pre-fix and GREEN post-fix alongside expanded unit guardians in `crates/fs-analysis/tests/analysis.rs`. The full `tools/gate.sh` gate passed with zero corpus or mutation baseline changes (`v20`, `v20map`, `mutation-v6p4`, `mutation-v6p4map`, `mutation-p2b`) and peak RSS `167080 KiB`.
