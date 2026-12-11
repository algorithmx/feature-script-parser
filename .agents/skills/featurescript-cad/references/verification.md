# FeatureScript verification and debugging

## Contents

- Verification levels
- Onshape feedback loop
- Errors and diagnostics
- Regression matrix
- Advanced regression matrix
- Common failures
- Delivery wording
- Source lookup

## Verification levels

Report only the highest level actually completed:

1. **Source-reviewed:** inspected text and compared APIs with references.
2. **Sanity-checked:** ran a text-level structural checker; no compiler claim.
3. **Analyzed in Feature Studio:** Onshape's static analysis reports no relevant errors in the current, uncommitted text.
4. **Regenerated in Onshape:** committed code ran in a Part Studio without unexpected execution errors.
5. **Regression-tested:** nominal, boundary, upstream-change, multi-instance, and required pattern cases passed.

Never convert level 1 or 2 into “works,” “production-ready,” or “fully tested.” Functional correctness requires Onshape execution and geometric inspection.

## Onshape feedback loop

1. Create or open a clean Part Studio alongside the Feature Studio.
2. Paste the code, retaining the generated version header and imports.
3. Use Feature Studio static analysis and hover/autocomplete documentation before committing. Resolve parse errors, unknown symbols, and precondition warnings.
4. Commit one coherent change. Remember that execution uses committed code, while static analysis reflects current text.
5. Insert or edit the feature in the Part Studio and inspect both geometry and FeatureScript notices.
6. Monitor the Part Studio from the Feature Studio to see execution feedback and runtime type-check warnings alongside code.
7. Use `debug(context, queryOrGeometry)` for temporary visual inspection while the feature dialog is open. Use `println` for values and counts.
8. Profile representative models before optimizing. Inspect operation call counts and regeneration timing; ensure an early exception is not creating a misleading speed improvement.
9. Remove incidental debug output before delivery unless it provides lasting user value.

## Errors and diagnostics

Fail the whole feature when its contract cannot be fulfilled:

```featurescript
if (definition.holeDiameter >= definition.width)
{
    throw regenError("Hole diameter must be smaller than the part width.", ["holeDiameter", "width"]);
}
```

Use a query overload to highlight problematic geometry:

```featurescript
try
{
    opFillet(context, id + "fillet", filletDefinition);
}
catch
{
    throw regenError("Failed to blend the rib into the selected part.", definition.ribEdges);
}
```

A thrown `regenError` rolls back the feature's context changes. Use `reportFeatureWarning` for partial success that leaves a usable result and `reportFeatureInfo` for non-failure information. Include actionable messages and associate the responsible dialog parameters where possible.

Use expression `try(...)` when a failed calculation legitimately produces an optional value; it returns `undefined`, which must then be handled. Use statement `try { ... } catch { ... }` only when continuing or translating the error is intentional. Avoid broad catches that hide kernel defects.

Keep `try silent` around a small, expected-failure evaluation only. It suppresses exception reporting and can make regeneration difficult to diagnose.

Use temporary diagnostics deliberately:

```featurescript
println("Tool count: " ~ evaluateQueryCount(context, toolQuery));
debug(context, toolQuery);
startTimer("slot-build");
buildSlotTools();
printTimer("slot-build");
```

Do not depend on printed query ordering to infer geometric identity.

## Regression matrix

Test the rows relevant to the feature contract in a clean Part Studio:

| Category | Cases |
|---|---|
| Nominal | Default inputs and one typical non-default input |
| Bounds | Minimum, maximum, near-zero, and values immediately outside allowed limits |
| Quantity checks | Mixed millimeter/inch inputs, expressions, incompatible units rejected |
| References | Empty, single, multiple, wrong type, deleted, or upstream-split references |
| Geometry | Coincident, tangent, disjoint, non-intersecting, and degenerate cases relevant to the operation |
| Placement | Different sketch planes, reversed normals, off-part placement, and negative directions where allowed |
| Regeneration | Edit upstream dimensions and topology; move rollback; suppress and restore upstream features |
| Repetition | Two feature instances, looped instances, and repeated edit/regenerate cycles |
| Patterns | Feature-pattern instances when pattern support is claimed |
| Cleanup | No unintended sketch, sheet, wire, or consumed-tool bodies remain |
| Performance | Representative large query sets and pattern counts; no accidental quadratic loop structure |

Inspect resulting body counts and geometry, not merely the absence of red errors. A no-op boolean or empty query can complete without creating the intended shape.

## Advanced regression matrix

Add the rows matching each advanced capability:

| Capability | Required cases |
|---|---|
| Subfeature delegation | Propagated info/warning/error, highlighted parent parameters, and preserved return values |
| New-body post-processing | New/Add/Remove/Intersect, default and explicit scopes, empty scope, disjoint tools, and error reconstruction |
| Per-entity operations | Mixed success/failure, total failure, selection reorder/removal, and stable downstream references |
| Nested patterns | No references patterned, some references patterned, all references patterned, and nested feature patterns |
| Loft | Profile order/orientation, vertex transitions, guide intersections, alignment, twist, and end continuity |
| Sweep | Connected/disconnected paths, orientation modes, lock direction/faces, twist direction, and path parameterization |
| Surfaces | Trimming, open/closed profiles, boundary continuity, self-intersection, isocurves, and visual surface quality |
| Interactive UI | Dialog versus manipulator parity, drag direction, zero crossing, callback repetition, and no persistent callback mutations |
| Compatibility | Existing saved definitions, hidden legacy enum values, old parameter sets, and deliberate version branches |
| Attributes/derived contexts | Split/pattern propagation, merge precedence, query tracking, and source-context consumption |
| Specialized geometry | Mesh rejection/handling and formed/flat sheet-metal behavior whenever claimed |

Profile at least one realistic complex model and one stress case. Compare body counts and geometry alongside timings so an early failure is not mistaken for an optimization.

## Common failures

| Symptom | Inspect |
|---|---|
| Feature is absent from the custom-feature menu | Required feature annotation, exported constant, and statically analyzable precondition |
| Code looks correct but notices are stale | Commit the Feature Studio and monitor the target Part Studio |
| `CANNOT_RESOLVE_ENTITIES` | Query cardinality, deleted upstream entities, over-narrow filters, and wrong creation ID |
| Second loop or feature instance fails | Duplicate IDs or non-contiguous parent history |
| Unit mismatch | Bare numeric lengths/angles, positions versus directions, and incorrect vector multiplication |
| Dialog allows a selection but regeneration fails | Client-side filter assumptions; validate runtime type and count |
| Extra surfaces or sketch bodies appear | Missing cleanup or deletion query scoped too broadly/narrowly |
| Boolean has no visible effect | Empty tools/targets, disjoint geometry, consumed tools, or incorrect operation type |
| Patterned feature appears in the wrong location | Missing dependency in `references`, incorrect remainder transform, or transform applied at the wrong operation stage |
| Subfeature failure has poor parent diagnostics | Missing `callSubfeatureAndProcessStatus`, parameter remapping, or error-entity propagation |
| Downstream geometry jumps after selections change | Array-index IDs instead of `forEachEntity` or other entity-linked disambiguation |
| Loft twists or aligns unexpectedly | Profile order/orientation, missing connections, or inconsistent guide/profile intersections |
| Existing feature instances break after an update | Renamed parameter keys, removed enum values, changed IDs, or defaults that alter old behavior |
| Geometry compares unequal unexpectedly | Exact floating-point comparison instead of `tolerantEquals` |
| An exception disappears mysteriously | Overly broad `try`, `catch`, or `try silent` |
| Editing logic has no geometric side effect | Callback context is rolled back by design; update the definition instead |

## Delivery wording

Use precise status language:

- “Source-reviewed and sanity-checked; compile and regeneration still need to be run in your Feature Studio.”
- “Onshape static analysis passed; Part Studio regeneration has not yet been tested.”
- “Regenerated successfully with nominal inputs; boundary and pattern cases remain untested.”
- “Passed the stated regression matrix in Onshape.”

Include the target FeatureScript version when known, any remaining assumptions, and the smallest failing test case when reporting a defect. Do not hide untested manufacturing or geometric limitations behind generic confidence.

## Source lookup

- [Debugging in Feature Studios](https://cad.onshape.com/FsDoc/debugging-in-feature-studios.html)
- [Feature output and error handling](https://cad.onshape.com/FsDoc/output.html)
- [Exception handling](https://cad.onshape.com/FsDoc/exceptions.html)
- [Standard Library `error.fs`](https://cad.onshape.com/FsDoc/library.html#module-error.fs)
