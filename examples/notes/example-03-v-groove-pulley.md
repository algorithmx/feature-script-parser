# Example 03 — Parametric V-Groove Pulley

- **Date:** 2026-12-10
- **File:** `examples/example-03-v-groove-pulley.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Status:** linter-verified; Onshape static analysis clean and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

| Name | Dialog label | Default | Unit | Bounds |
|---|---|---|---|---|
| `outerDiameter` | Outer diameter | 80 mm | Length | 10 mm – 500 mm |
| `boreDiameter` | Bore diameter | 20 mm | Length | 1 mm – 200 mm |
| `width` | Width | 30 mm | Length | 1 mm – 200 mm |
| `grooveCount` | Groove count | 3 | integer | 1 – 50 |
| `grooveDepth` | Groove depth | 3 mm | Length | 0.1 mm – 20 mm |
| `grooveTopWidth` | Groove top width | 5 mm | Length | 0.1 mm – 50 mm |

All length parameters use custom `LengthBoundSpec` constants so the dialog defaults
are pulley-sensible round numbers in every unit; `grooveCount` uses a custom
`IntegerBoundSpec`.

### Output geometry

A single new solid body: a pulley of revolution about the world **Z** axis.

- The radial half-profile is sketched on `XZ_PLANE` (local x = world Z = axial,
  local y = world X = radial) as one closed polygon made of straight
  `skLineSegment` edges: bore wall, bottom face, outer rim with the V notches,
  top face.
- The outer rim carries `grooveCount` identical V notches, evenly spaced along
  the width with pitch `width / grooveCount`. Each notch opens at the outer
  diameter with axial width `grooveTopWidth` and runs radially inward to a
  sharp apex at radius `outerDiameter/2 - grooveDepth`.
- The closed profile is revolved 360 degrees about `line(WORLD_ORIGIN, Z_DIRECTION)`
  with `opRevolve` (`angleForward : 360 * degree`), producing the rim, the two
  end faces, and the central through bore in one operation. No boolean is needed.
- The intermediate sketch body is removed with `opDeleteBodies`.

### New / add / remove behavior

Creates a **new body** (adds material). It does not merge with, cut, or otherwise
modify existing Part Studio geometry, and it exposes no merge-scope dialog.

### Validation (body, `regenError` with faulty parameter keys)

- `width <= 0` → `["width"]`
- `grooveCount < 1` → `["grooveCount"]`
- `boreDiameter >= outerDiameter` → `["boreDiameter", "outerDiameter"]`
- `grooveDepth >= outerRadius - boreRadius` → `["grooveDepth", "outerDiameter", "boreDiameter"]`
  (groove root must leave material before the bore)
- `grooveTopWidth >= width / grooveCount` → `["grooveTopWidth", "width", "grooveCount"]`
  (adjacent grooves must not touch; prevents zero-length sketch edges)

### Assumptions

- The pulley axis is the world Z axis and the body is centered on the origin in
  Z (width spans `-width/2` to `+width/2`); the bore is centered on the axis.
- Grooves are spaced symmetrically about the mid-plane; the first groove center
  is at `-width/2 + pitch/2`.
- The bore is plain: no thread, chamfer, keyway, or tolerance model.
- The V flanks are straight lines; the groove apex is sharp (no root radius).
- `grooveCount` is bounded to 50 so the sketch stays a practical size.

### Edge cases handled

- `grooveCount = 1`: single centered groove; pitch equals the full width.
- Groove top width approaching the pitch: rejected before the sketch is built.
- Groove depth approaching the rim thickness: rejected before the sketch is built.
- Bore diameter approaching the outer diameter: rejected.
- All length inputs are unit-checked by `isLength`; mixed-unit inputs (e.g. inch
  outer diameter with millimeter width) are converted by the kernel.

## Linter messages

Environment: `fscript 0.1.0` at
`/home/dabajabaza/Documents/Workspace/feature-script-parser/target/release/fscript`.
All commands run from the repository root.

### Final commands (verbatim)

```
$ ./target/release/fscript check examples/example-03-v-groove-pulley.fs
1 files, 1 ok, 0 failed
EXIT_CODE=0
```

```
$ ./target/release/fscript lint examples/example-03-v-groove-pulley.fs --std onshape-std-library-mirror
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
EXIT_CODE=0
```

Strict zero-warning gate:

```
$ ./target/release/fscript lint examples/example-03-v-groove-pulley.fs --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
EXIT_CODE=0
```

JSON confirmation (no hidden findings):

```
$ ./target/release/fscript lint examples/example-03-v-groove-pulley.fs --std onshape-std-library-mirror --format json
{
  "schema": "fs-lint/1",
  "files": 1,
  "std_dirs": [
    "onshape-std-library-mirror"
  ],
  "std_versions": [
    2960
  ],
  "diagnostics": [],
  "file_errors": [],
  "truncated_files": [],
  "summary": {
    "error": 0,
    "warning": 0,
    "info": 0,
    "syntax_only_files": 0,
    "recovered_files": 0,
    "files_failed": 0,
    "truncated_files": 0
  }
}
EXIT_CODE=0
```

Process-hygiene grep (no matches):

```
$ grep -nE "TODO|FIXME|\.\.\.|println|debug\(|stopTimer|startTimer" examples/example-03-v-groove-pulley.fs
GREP_EXIT=1
```

### Iteration history

| Iteration | Severity | Rule id | Line:col | Message | Action |
|---|---|---|---|---|---|
| 1 | — | — | — | No diagnostics emitted by `check`, `lint`, or strict `lint --max-warnings 0`. | Nothing to fix; file delivered as first written. |

No distinct linter message was observed at any point, so none remain.

## OnShape cloud test

**Result: PASS — Onshape static analysis reported zero notices.** Run 2026-12-10 against the live
cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` (Feature Studio element `b74348fe8f9f7332da84bef5`) |
| Onshape parser version | 3132 (matches the file header) |
| Method | `tools/onshape/driver.mjs` via the ZCode in-app browser; the exact file bytes were placed in the studio's **uncommitted** Ace buffer, Onshape recompiled them, and the notices panel was read from the DOM |
| File sha256 | `c22e6a99cc7ea5e80889133790070eb2f89b085c907991398b08cc2b10db2b0b` |
| Lines | 161 |
| Completion | `settled` (the compile transaction's final frame pair was observed); `bufEqual: true`; ~2509 ms |
| Notices | **none** — zero errors, warnings, or infos |
| Capture | `runs/onshape/captures/examples-2026-12-10.json`, record `ex03` |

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
- This example was inserted once, at default parameters, into **Part Studio 3**
  (element `017d851bb208fc911a8a6bf5`).
- **Result: `Parts (1)`, the feature appears in the tree, and no error notices are shown.**

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults).** `fscript check` and
`fscript lint --std onshape-std-library-mirror` pass with 0 errors, 0 warnings, 0 info; Onshape's
parser/semantic analysis of the exact bytes produced no notices; and the feature was inserted into
Part Studio 3, where it regenerated into exactly one part with no error notices. Boundary values,
edited parameters, and visual/geometric inspection are still unchecked.
