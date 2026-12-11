# Example 04 — Keyed Shaft Collar

- **Date:** 2026-12-10
- **File:** `examples/example-04-keyed-shaft-collar.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Status:** linter-verified; Onshape static analysis clean and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

All parameters are `Length` values declared with `isLength` in the precondition. Each
bound spec carries `[minimum, default, maximum]` in millimeters as its first entry; the
remaining entries are per-unit dialog defaults (meter, centimeter, inch, foot, yard).

| Name | Default | Bounds (mm) | Notes |
|---|---|---|---|
| `boreDiameter` | 20 mm | 1 – 200 | Coaxial through bore |
| `outerDiameter` | 35 mm | 2 – 500 | Outer cylinder |
| `width` | 15 mm | 0.5 – 500 | Axial collar width |
| `keyWidth` | 6 mm | 0.5 – 50 | Circumferential keyway width |
| `keyDepth` | 2.5 mm | 0.2 – 25 | Radial keyway depth from the bore surface |
| `setScrewDiameter` | 4 mm | 0.5 – 25 | Radial set-screw hole diameter |

### Output geometry

One new solid body, built along the world +Z axis:

1. Outer cylinder: radius `outerDiameter / 2`, from `z = 0` to `z = width`.
2. Coaxial through bore: radius `boreDiameter / 2`, tool extended past both faces.
3. Rectangular keyway slot at +Y, cut along the full width, open to the bore. The
   tool rectangle spans `x = ±keyWidth / 2` and `y = 0 … boreRadius + keyDepth`; the
   part inside the bore is already void, so the cut leaves the standard keyway profile
   with the bore arc as its inner boundary.
4. One radial through-hole of diameter `setScrewDiameter` along +X at `z = width / 2`,
   passing through the rim from outside into the bore.

The three tools are subtracted in a single batched `opBoolean` (`BooleanOperationType.SUBTRACTION`)
from the outer body. Tools are consumed by the boolean; no sketches or temporary bodies
remain.

### New / add / remove behavior

The feature creates a **new standalone solid body**. It has no target selection and does
not merge with, add to, or remove material from pre-existing geometry. The result is the
single collar body produced by the outer cylinder after the scoped subtraction.

### Assumptions

- Keyway is placed at +Y; the set-screw hole is placed at +X, i.e. 90° from the keyway.
- The keyway tool starts at the bore center plane (`y = 0`) so the slot is guaranteed
  open to the bore.
- The set-screw hole is a plain bore; no thread, countersink, or chamfer is modeled.
- `setScrewDiameter` must fit both the radial rim thickness and the axial collar width;
  this is a conservative design rule for a robust rim, not a kernel requirement.
- `width > 0` is enforced both by `WIDTH_BOUNDS` and by an explicit regeneration guard.

### Edge cases handled

- `boreDiameter >= outerDiameter` → `regenError` naming `boreDiameter`, `outerDiameter`.
- `keyWidth >= boreDiameter`, or the keyway outer corner radius
  `sqrt((keyWidth/2)^2 + (boreRadius + keyDepth)^2) >= outerRadius` → `regenError` naming
  `keyWidth`, `keyDepth`, `boreDiameter`, `outerDiameter`.
- `setScrewDiameter >= wallThickness` or `setScrewDiameter >= width` → `regenError` naming
  `setScrewDiameter`, `boreDiameter`, `outerDiameter`, `width`.
- `width <= 0` → `regenError` naming `width`.
- Bore and keyway tools extend beyond the collar faces so the through cuts are clean.
- All operation IDs are unique children of the feature `id`: `outer`, `bore`, `keyway`,
  `setScrew`, `collar`.

## Linter messages

Final commands and verbatim output (from the repository root):

```
$ ./target/release/fscript check examples/example-04-keyed-shaft-collar.fs
1 files, 1 ok, 0 failed
exit code: 0

$ ./target/release/fscript lint examples/example-04-keyed-shaft-collar.fs --std onshape-std-library-mirror
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
exit code: 0

$ ./target/release/fscript lint examples/example-04-keyed-shaft-collar.fs --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
exit code: 0
```

JSON lint (`--format json`) additionally reports `"diagnostics": []`, `"file_errors": []`,
`"truncated_files": []`, and a summary of 0 errors / 0 warnings / 0 info, exit code 0.

No message remains in the final run.

### Message history

| Iteration | Severity | Rule id | Line:col | Message | Disposition |
|---|---|---|---|---|---|
| 1 | error | `syntax-error` | 66:1 | `expected a declaration, found 'annotation'` | Fixed: merged the two top-level `annotation` blocks into a single `annotation { "Feature Type Name" : ..., "Feature Type Description" : ... }` block. |
| 2 | error + info | `bound-spec-shape` | 8:20, 9:20, 10:14, 11:14, 12:14 (bore); 18:20, 19:20, 20:14, 21:14, 22:14 (outer); 28:20, 29:20, 30:14, 31:14, 32:14 (width); 38:20, 39:20, 40:14, 41:14, 42:14 (key width); 48:20, 49:20, 50:14, 51:14, 52:14 (key depth); 58:20, 59:20, 60:14, 61:14, 62:14 (set screw) | `Only the first map entry may have a min and a max` (info variant noted "value only: Onshape 3132 accepts a spec it does not use as bounds") | Fixed: restructured every `LengthBoundSpec` so only the first entry (millimeter) is a `[minimum, default, maximum]` array; the other unit entries are scalar dialog defaults. |
| 2 | error | `precondition-analysis-failed` | 66:14 | `Nonconforming feature function 'keyedShaftCollar': precondition analysis failed` | Fixed as a consequence of correcting `bound-spec-shape`; no separate change was needed. |

Distinct messages after the final iteration: none. Final counts: 0 errors, 0 warnings,
0 info, exit code 0 for `check`, `lint`, and strict `lint --max-warnings 0`.

## OnShape cloud test

**Result: PASS — Onshape static analysis reported zero notices.** Run 2026-12-10 against the live
cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` (Feature Studio element `b74348fe8f9f7332da84bef5`) |
| Onshape parser version | 3132 (matches the file header) |
| Method | `tools/onshape/driver.mjs` via the ZCode in-app browser; the exact file bytes were placed in the studio's **uncommitted** Ace buffer, Onshape recompiled them, and the notices panel was read from the DOM |
| File sha256 | `35ec78ca22c1c2b2b2b4286bacc47df31ffbc3791736b3413bb18604261ec521` |
| Lines | 154 |
| Completion | `settled` (the compile transaction's final frame pair was observed); `bufEqual: true`; ~2507 ms |
| Notices | **none** — zero errors, warnings, or infos |
| Capture | `runs/onshape/captures/examples-2026-12-10.json`, record `ex04` |

Notes:

- No commit was made and nothing outside the uncommitted buffer was written. Afterwards the buffer
  was restored to the committed source and verified byte-for-byte equal (2842 bytes).
- Onshape's notices panel shows a `Feature Studio 1` group only when at least one notice exists; in
  this run it listed only `Monitor → Part Studio 1`, i.e. an empty FeatureScript notice set.
- A deliberately broken control source run through the same path in the same session did produce a
  populated `Feature Studio 1` group with error notices (`missing TOP_SEMI at 'function'`, etc.),
  proving the clean result is not a silent read failure.

### Cloud persistence and runtime regeneration (2026-12-10)

All five features were committed to the cloud so they can be inspected as geometry:

- **Feature Studio 2** (element `b4faf8eb95dc713de6d3174b`) holds all five features in one module,
  committed and byte-identical to `examples/all-examples.fs`
  (sha256 `9b540321e2746df04500fdaa15db24f7902359de64fede1756d416296dddf98a`).
- This example was inserted once, at default parameters, into **Part Studio 4**
  (element `98496d4b8940d331d7568341`).
- **Result: `Parts (1)`, the feature appears in the tree, and no error notices are shown.**

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults).** The file passes `fscript check` and
`fscript lint --std onshape-std-library-mirror`; Onshape's parser/semantic analysis of the exact
bytes produced no notices; and the feature was inserted into Part Studio 4, where it regenerated
into exactly one part with no error notices. Boundary values, edited parameters, and
visual/geometric inspection are still unchecked. The Standard Library mirror used by the linter
reports FeatureScript 2960 while the file targets 3132.
