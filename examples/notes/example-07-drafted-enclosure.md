# Example 07 — Parametric Drafted Enclosure

- **Date:** 2026-12-10
- **File:** `examples/example-07-drafted-enclosure.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Exported feature:** `draftedEnclosure`
- **Status:** linter-verified; committed to Onshape and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

| Name | Kind | Default | Bounds (min, default, max) | Notes |
|---|---|---|---|---|
| `length` | Length | 100 mm | 20 mm, 100 mm, 500 mm | X extent of the bottom footprint |
| `width` | Length | 60 mm | 20 mm, 60 mm, 400 mm | Y extent of the bottom footprint |
| `height` | Length | 40 mm | 10 mm, 40 mm, 300 mm | Z extent; bottom face rests on `z = 0` |
| `wallThickness` | Length | 2 mm | 0.5 mm, 2 mm, 20 mm | Perpendicular thickness of the four side walls |
| `draftAngle` | Angle | 3° | -30°, 3°, 30° | Positive tapers outward, negative tapers inward |
| `bottomThickness` | Length | 3 mm | 0.5 mm, 3 mm, 20 mm | Floor thickness, independent of the wall thickness |

Bounds are declared as `LengthBoundSpec` / `AngleBoundSpec` maps. Length bounds carry the
range on `(millimeter)` and a round-inch default; the angle bound carries the range on
`(degree)` and the equivalent radian default. All geometry is built from these quantities
with units attached; direction vectors (`Z_DIRECTION`) are unitless.

### Output geometry

- Bottom footprint: a `length` by `width` rectangle centered on the world origin in X and Y,
  with its bottom face on the world XY plane (`z = 0`).
- The rectangle is extruded straight along +Z by `height` with `opExtrude`
  (`BoundingType.BLIND`). `opExtrude` has no draft fields in FeatureScript 3132 (verified in
  `corpus/std-3132-snapshot/geomOperations.fs`), so the four vertical side faces are drafted
  afterwards with `opDraft` (`DraftType.REFERENCE_SURFACE`), hinging on the bottom face.
  - Positive `draftAngle` uses `pullVec = -Z_DIRECTION` and produces an outward taper (top
    footprint larger than the bottom).
  - Negative `draftAngle` uses `pullVec = +Z_DIRECTION` and produces an inward taper.
  - `draftAngle = 0` skips `opDraft` entirely.
- The drafted box is shelled inward by `wallThickness` with `opShell`
  (`thickness = -wallThickness`, top and bottom faces removed), producing an open-ended
  drafted tube.
- A floor plate is extruded from the same sketch profile to `bottomThickness` and drafted by
  the same angle and pull vector, then fused into the tube with a tools-only `opBoolean`
  `UNION`.
- Result: one open-top solid body with a uniform `wallThickness` side wall and an independent
  `bottomThickness` floor.

### Behavior

- **New body:** the feature creates a new solid body and does not merge with pre-existing
  Part Studio geometry. Internally, material is added by fusing the floor plate into the
  shelled tube with a tools-only union (no `targets`), the idiom that merges new bodies into
  one solid.
- **Feature-pattern aware:** `getRemainderPatternTransform` is called before any operation with
  `qNothing()` as the (empty) reference set, and `transformResultIfNecessary` is applied to the
  fused result. The feature has no external geometric references, so this transforms the whole
  result when the custom feature itself is patterned.

### Assumptions

- The enclosure is self-contained: no sketch, face, or body selections are exposed.
- Positive draft means outward (top larger); negative means inward (top smaller).
- `opShell` gives a uniform wall thickness and would tie the floor thickness to the wall
  thickness if only the top face were removed. To honor `bottomThickness` independently, the
  box is shelled from both ends and a separately drafted floor plate is fused back in. This is
  a deliberate deviation from the task's "removing the top face" wording, required to make
  `bottomThickness` meaningful.
- No vertical-edge fillet is applied. With a nonzero draft the corner edges are tilted by the
  draft angle, so a "vertical edge" selection is not well-defined; the task's fillet was
  optional. At `draftAngle = 0` the corner edges are vertical and could be filleted, but the
  feature keeps a single robust path.

### Edge cases handled

- Non-positive `length`, `width`, `height`, `wallThickness`, or `bottomThickness` each throw
  `regenError` naming the faulty key.
- `|draftAngle| > 30°` throws `regenError` naming `draftAngle`.
- `wallThickness >= min(length, width, height) / 2` and
  `bottomThickness >= min(length, width, height) / 2` each throw `regenError` naming the
  thickness key and the three dimension keys.
- Inward draft that would close the top opening
  (`height * tan(|draftAngle|) + wallThickness / cos(|draftAngle|) >= min(length, width) / 2`)
  throws `regenError` naming `draftAngle`, `height`, `wallThickness`, `length`, `width`.
- `draftAngle = 0` produces a straight box with no `opDraft` operations.
- Repeated feature instances use distinct hierarchical IDs (`id + "profile"`,
  `id + "outerExtrude"`, `id + "outerDraft"`, `id + "shell"`, `id + "floorExtrude"`,
  `id + "floorDraft"`, `id + "fuse"`, `id + "deleteProfile"`).

## Linter messages

Final commands (run from the repository root):

```
$ ./target/release/fscript check examples/example-07-drafted-enclosure.fs
1 files, 1 ok, 0 failed
EXIT=0
```

```
$ ./target/release/fscript lint examples/example-07-drafted-enclosure.fs --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
EXIT=0
```

Supporting JSON run (confirms `file_errors` and `truncated_files` are empty):

```
$ ./target/release/fscript lint examples/example-07-drafted-enclosure.fs --std onshape-std-library-mirror --max-warnings 0 --format json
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

Process-hygiene grep (`TODO|FIXME|\.\.\.|println|debug`) over the delivered file: no matches
(`grep` exit 1).

### Iteration history

- **Iteration 1:** `fscript check` → `1 files, 1 ok, 0 failed` (exit 0).
  `fscript lint --std onshape-std-library-mirror --max-warnings 0` → 0 errors, 0 warnings,
  2 info (exit 0). Distinct messages:
  - `examples/example-07-drafted-enclosure.fs:165:49: info[missing-definition-field]: \`opDraft\` requires field \`inferReferenceOptions\` in \`definition\` (https://cad.onshape.com/FsDoc/library.html#opDraft-Context-Id-map; not confirmed by the std source)` — severity `info`, rule `missing-definition-field`, line 165, column 49.
  - `examples/example-07-drafted-enclosure.fs:197:49: info[missing-definition-field]: \`opDraft\` requires field \`inferReferenceOptions\` in \`definition\` (https://cad.onshape.com/FsDoc/library.html#opDraft-Context-Id-map; not confirmed by the std source)` — severity `info`, rule `missing-definition-field`, line 197, column 49.
  - **Fix:** added `"inferReferenceOptions" : {}` to both `opDraft` definition maps. The field
    is a real FeatureScript 3132 `opDraft` field (present in
    `corpus/std-3132-snapshot/geomOperations.fs`), but it is only populated by the Standard
    Library `draft` feature when `inferReferences` is true (a `REFERENCE_ENTITY` draft
    option); for a `REFERENCE_SURFACE` draft it is unused. The linter's doc-derived rule
    treats the unmarked field as required, so an empty map is supplied as a no-op. This is
    the only change that affected lint output.
- **Iteration 2:** after the fix, `fscript check` → `1 files, 1 ok, 0 failed` (exit 0);
  `fscript lint --std onshape-std-library-mirror --max-warnings 0` → 0 errors, 0 warnings,
  0 info (exit 0). No remaining findings.
- **Non-linter edit (recorded for completeness):** the draft-angle dialog annotation was
  changed from `UIHint.OPPOSITE_DIRECTION_CIRCULAR` to `UIHint.REMEMBER_PREVIOUS_VALUE` to
  match the Standard Library `draft` feature's angle parameter; `OPPOSITE_DIRECTION_CIRCULAR`
  belongs on a boolean direction-flip parameter, not on the angle itself. This produced no
  linter message.

Nothing remains: final run is 0 errors, 0 warnings, 0 info.

## OnShape cloud test

**Committed and regenerated.** Run 2026-12-10 against the live cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` |
| Module | **Feature Studio 3** (element `e4fac1fb2b70ac7bb6abc417`), committed and byte-identical to `examples/all-examples-2.fs` (sha256 `e9d82fa8e00e3cd65b4b0884712f1618aae8a479960dc2d3189eabe71d71011`) |
| Instance | **Part Studio 7** (element `80890c684e9c465f4a42722f`), inserted once at default parameters |
| Static analysis | no notices for Feature Studio 3 |
| Result | **`Parts (1)`**, feature present in the tree, no error notices |

**Static-analysis finding and fix.** The first version declared a top-level `LENGTH_BOUNDS`.
Onshape rejected the whole module with `error 250:7 Duplicate top level symbol name
'LENGTH_BOUNDS'`, because `onshape/std/valueBounds.fs` already exports that name; the linter makes
no comparison against imported Standard Library symbols and stayed silent (0/0/0). The constant
was renamed to `ENCLOSURE_LENGTH_BOUNDS`, after which the module compiled with no notices and the
instance regenerated into one part. The file's sha256 is now
`de0fffb0dd77635996557e027ec1ab1cd3739ba9c1cc003a8bc9f862c5a52d98`.

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults), after one static-analysis defect was found
and fixed.** The file passes `fscript check` and `fscript lint --std onshape-std-library-mirror
--max-warnings 0` with 0 errors, 0 warnings, 0 info. Onshape rejected the first revision for
redeclaring the imported Standard Library symbol `LENGTH_BOUNDS` (see above); after the rename the
module is notice-free and the instance regenerates into exactly one part. Boundary values, edited
parameters, draft-direction sign, and visual/geometric inspection remain unchecked.
