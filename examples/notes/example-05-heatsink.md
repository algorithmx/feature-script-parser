# Example 05 — Parametric Finned Heatsink

- **Date:** 2026-12-10
- **File:** `examples/example-05-heatsink.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Exported feature:** `finnedHeatsink`
- **Status:** linter-verified; Onshape static analysis clean and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

| Name | Kind | Default | Bounds (min, default, max) | Notes |
|---|---|---|---|---|
| `baseLength` | Length | 80 mm | 20 mm, 80 mm, 300 mm | Base plate size along X |
| `baseWidth` | Length | 60 mm | 20 mm, 60 mm, 300 mm | Base plate size along Y; fins are spaced across this width |
| `baseThickness` | Length | 5 mm | 1 mm, 5 mm, 50 mm | Base plate size along Z |
| `finCount` | Integer | 7 | 1, 7, 50 | Number of fins |
| `finHeight` | Length | 25 mm | 2 mm, 25 mm, 100 mm | Fin height above the base top face |
| `finThickness` | Length | 1.5 mm | 0.5 mm, 1.5 mm, 10 mm | Fin thickness along Y |

Bounds are declared as `LengthBoundSpec` / `IntegerBoundSpec` maps with the range on
`(meter)` (lengths) or `(unitless)` (count) and round-number defaults on millimeter/inch.
All geometry is built from these quantities with units attached; direction vectors are unitless.

### Output geometry

- One rectangular base plate centered on the world origin in X and Y, bottom face on the
  XY plane (`z = 0`), size `baseLength` (X) by `baseWidth` (Y) by `baseThickness` (Z).
- `finCount` thin fins, each running the full `baseLength` along X, standing on the base top
  face (`z = baseThickness` to `z = baseThickness + finHeight`).
- Fin pitch is `baseWidth / finCount`. The first fin center is half a pitch from the base
  edge, so the edge margin and the gap between neighboring fins are both
  `(pitch - finThickness) / 2` on the edges and `pitch - finThickness` between fins.
- The first fin is created with `fCuboid`; the remaining `finCount - 1` fins are created with
  `opPattern` using translation transforms `(0, i * pitch, 0)` and instance names `fin1`..
  `finN`. `finCount == 1` skips the pattern.
- Base and all fins are fused with one `opBoolean` `UNION` into a single solid body.

### Behavior

- **New body:** the feature creates a new solid body and does not merge with pre-existing
  Part Studio geometry. Internally, material is added by unioning the fins into the base.
- **Feature-pattern aware:** `getRemainderPatternTransform` is called before any operation
  with `qNothing()` as the (empty) reference set, and `transformResultIfNecessary` is applied
  to the fused result. Because the feature has no external geometric references, this
  transforms the whole result when the custom feature itself is patterned.

### Assumptions

- Fins run the full base length; no end margin is left.
- Fin spacing is measured center-to-center across the full base width, with the first and
  last fins inset by half a pitch.
- The feature is self-contained: no sketch, face, or body selections are exposed.
- `fCuboid` creates and deletes its own internal sketch, so no sketch cleanup is needed here.
  `opPattern` preserves the seed fin and the union consumes all fin bodies, leaving one body.

### Edge cases handled

- Non-positive `baseLength`, `baseWidth`, `baseThickness`, `finHeight`, `finThickness`, and
  `finCount < 1` each throw `regenError` naming the faulty parameter key.
- `finCount * finThickness >= baseWidth` (i.e. pitch `<= finThickness`) throws `regenError`
  naming `finThickness`, `finCount`, and `baseWidth`. This guarantees a strictly positive
  margin: `baseWidth - finCount * finThickness > 0`.
- `finCount == 1` produces a single fin with no pattern operation.
- Repeated feature instances use distinct hierarchical IDs (`id + "base"`, `id + "fin0"`,
  `id + "finPattern"`, `id + "fuse"`, `id + "transform"`).

## Linter messages

Final commands (run from the repository root):

```
$ ./target/release/fscript check examples/example-05-heatsink.fs
1 files, 1 ok, 0 failed
EXIT=0
```

```
$ ./target/release/fscript lint examples/example-05-heatsink.fs --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
EXIT=0
```

Supporting JSON run (confirms `file_errors` and `truncated_files` are empty):

```
$ ./target/release/fscript lint examples/example-05-heatsink.fs --std onshape-std-library-mirror --max-warnings 0 --format json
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
EXIT=0
```

Process-hygiene grep (`TODO|FIXME|\.\.\.|println|debug`) over the delivered file: no matches.

### Iteration history

- **Iteration 1:** `fscript check` → `1 files, 1 ok, 0 failed` (exit 0);
  `fscript lint --std onshape-std-library-mirror --max-warnings 0` → 0 errors, 0 warnings,
  0 info (exit 0). No diagnostics were produced, so there were no messages to fix and none
  remain. No remaining findings.

## OnShape cloud test

**Result: PASS — Onshape static analysis reported zero notices.** Run 2026-12-10 against the live
cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` (Feature Studio element `b74348fe8f9f7332da84bef5`) |
| Onshape parser version | 3132 (matches the file header) |
| Method | `tools/onshape/driver.mjs` via the ZCode in-app browser; the exact file bytes were placed in the studio's **uncommitted** Ace buffer, Onshape recompiled them, and the notices panel was read from the DOM |
| File sha256 | `2164125aeb4c423583bb737ef13c1a988c314019fca4d3b883a80c6bf9578164` |
| Lines | 159 |
| Completion | `settled` (the compile transaction's final frame pair was observed); `bufEqual: true`; ~2705 ms |
| Notices | **none** — zero errors, warnings, or infos |
| Capture | `runs/onshape/captures/examples-2026-12-10.json`, record `ex05` |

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
- This example was inserted once, at default parameters, into **Part Studio 5**
  (element `a6ad5382361b2e09648fd4c1`).

**Runtime finding and fix.** The first insertion reported **`Parts (8)`** — the base plus seven
fins, with *no* error notice: the union named the base as an `opBoolean` `target` and passed the
fins as `tools`, leaving the patterned fins unconsumed. Fixed by passing every new body as `tools`
with no `targets` (the std-library idiom, cf. `extrude.fs`). After recommitting the studio, the
instance regenerated and Part Studio 5 now reports **`Parts (1)`**, the feature present, no errors.

The file's sha256 is therefore `54b7acab10e2c42e24b8a943b0abd998cb14579b2394f6a2e3132fb350ce603c`;
the static-analysis run above covers the pre-fix revision `2164125a…`.

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults), after one runtime defect was found and
fixed.** The file parses, passes semantic lint against the Standard Library mirror with zero
findings, and Onshape's parser/semantic analysis produced no notices. Inserted into Part Studio 5,
it first produced eight disjoint solids (see the runtime finding above); after the fuse fix it
regenerates into exactly one part with no error notices. Boundary values, edited parameters, and
visual/geometric inspection are still unchecked.
