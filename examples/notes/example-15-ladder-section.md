# Example 15 — Parametric Ladder Section

- **Date:** 2026-12-10
- **File:** `/home/dabajabaza/Documents/Workspace/feature-script-parser/examples/example-15-ladder-section.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Exported feature:** `ladderSection`
- **Status:** linter-verified; committed to Onshape and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

All length parameters use `isLength` with a `LengthBoundSpec`; the first unit entry carries
`[minimum, default, maximum]` and the later entries are the dialog default for that unit.
`rungCount` uses `isInteger` with an `IntegerBoundSpec`.

| Parameter       | Kind    | Default | Bounds (mm) | Meaning                                                            |
|-----------------|---------|---------|-------------|--------------------------------------------------------------------|
| `railHeight`    | Length  | 200 mm  | 40–600      | Rail extent along Y; also the rung length along X.                 |
| `railThickness` | Length  | 10 mm   | 2–40        | Rail thickness along X.                                            |
| `railDepth`     | Length  | 20 mm   | 2–100       | Rail extrusion along +Z from the base plane `z = 0`.               |
| `rungThickness` | Length  | 8 mm    | 2–30        | Rung thickness along Y.                                            |
| `rungDepth`     | Length  | 12 mm   | 2–80        | Rung extrusion along +Z; independent of `railDepth`.               |
| `rungCount`     | Integer | 5       | 1–20        | Number of horizontal rungs.                                        |
| `rungInset`     | Length  | 15 mm   | 5–100       | Distance from each rail extremity to the first/last rung centre.   |
| `endChamfer`    | Length  | 1 mm    | 0–5         | Equal-offsets chamfer on every stroke end face; `0` skips cleanly. |

### Output geometry

The cross-section is built in the world XY plane and every stroke is extruded along +Z from
`z = 0` by its own depth. The rung length is set to `railHeight`, so the two rails sit at the
rung ends and the overall cross-section width is `railHeight + 2 * railThickness`.

1. **Left rail:** `fCuboid` from `(0, 0, 0)` to `(railThickness, railHeight, railDepth)`.
2. **Right rail:** `fCuboid` from `(railThickness + railHeight, 0, 0)` to
   `(railHeight + 2 * railThickness, railHeight, railDepth)`.
3. **Rungs:** `rungCount` `fCuboid` strokes, each from
   `(railThickness, rungCenterY - rungThickness/2, 0)` to
   `(railThickness + railHeight, rungCenterY + rungThickness/2, rungDepth)`.
   The centres are distributed across the inset span
   `[rungInset, railHeight - rungInset]`:
   - `rungCount > 1`: `rungCenterY = rungInset + i * rungPitch`, where
     `rungPitch = (railHeight - 2 * rungInset) / (rungCount - 1)`.
   - `rungCount == 1`: the rung is centred at `railHeight / 2` (the midpoint of the inset span).
4. **End chamfer (optional):** for every stroke, the four edges of each end face are selected
   with `qCoincidesWithPlane` on the two end planes and chamfered with one `opChamfer`
   (`ChamferType.EQUAL_OFFSETS`, `width : endChamfer`). Rail end planes are `y = 0` and
   `y = railHeight`; rung end planes are `x = railThickness` and `x = railThickness + railHeight`.
   The chamfer runs before the union. `endChamfer == 0` skips the operation entirely.
5. **Fuse:** one tools-only `opBoolean` (`BooleanOperationType.UNION`) merges the
   `2 + rungCount` stroke bodies. No `targets` are supplied, so the bodies are consumed as tools
   and merge where they abut or overlap. The operation id is never queried afterwards: a
   tools-only union keeps the first tool's identity and owns no body of its own.

### New / add / remove behavior

- **New body:** the feature only adds material. It does not merge with, or cut, pre-existing
  context geometry; the union is scoped to the bodies created by this feature.
- **Feature-pattern aware:** `getRemainderPatternTransform` is called before any operation with
  `qNothing()` as the (empty) reference set, and `transformResultIfNecessary` is applied to the
  fused result. Because the feature has no external geometric references, this transforms the
  whole result when the custom feature itself is patterned.

### Assumptions

- The rung length equals `railHeight`; the ladder's cross-section footprint is therefore
  `(railHeight + 2 * railThickness)` along X by `railHeight` along Y. No separate width parameter
  is exposed.
- The rungs abut the rail inner faces exactly; the "margin" in the contract is the Y inset that
  keeps the first and last rungs inside the rail extremities.
- `endChamfer` is applied to all four edges of every stroke end face, including the rung ends that
  abut the rails. The chamfer is applied before the union, so the bevel is carried into the joint.
- For `rungCount == 1` the single rung is centred at `railHeight / 2`; `rungInset` is not used
  for its position and is not validated in that case. The centred rung only has to satisfy
  `rungThickness < railHeight`.
- `fCuboid` creates and deletes its own internal sketch, so no sketch cleanup is needed. The
  union consumes every stroke body, leaving one body.

### Edge cases handled

- Non-positive `railHeight`, `railThickness`, `railDepth`, `rungThickness`, or `rungDepth`, and
  `rungCount < 1`, each throw `regenError` naming the faulty key.
- For `rungCount > 1`, `rungSpan = railHeight - 2 * rungInset <= 0` (inset margins meet or
  cross) throws `regenError` naming `rungInset` and `railHeight`.
- For `rungCount > 1`, `rungInset <= rungThickness / 2` (first/last rung would cross a rail
  extremity) throws `regenError` naming `rungInset` and `rungThickness`.
- For `rungCount > 1`, `rungPitch <= rungThickness` (neighbouring rungs would touch or overlap)
  throws `regenError` naming `rungThickness`, `rungCount`, `rungInset`, and `railHeight`.
- For `rungCount == 1`, `rungThickness >= railHeight` (the centred rung would fill or cross the
  rail ends) throws `regenError` naming `rungThickness` and `railHeight`.
- `endChamfer > 0` and `endChamfer >= min(railThickness, railDepth, rungThickness, rungDepth) / 2`
  (the chamfer would consume the whole end face) throws `regenError` naming `endChamfer` and the
  four stroke cross-section dimensions.
- Every `regenError` names the responsible definition keys.

## Linter messages

Final commands (run from the repository root), verbatim, including stderr:

```text
$ ./target/release/fscript check examples/example-15-ladder-section.fs
1 files, 1 ok, 0 failed
EXIT=0
```

```text
$ ./target/release/fscript lint examples/example-15-ladder-section.fs --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
EXIT=0
```

JSON form of the same lint run (`--format json`) for machine checking:

```json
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
```

Note: the repository's std mirror self-reports as FeatureScript 2960, while the delivered file
targets 3132. The linter's version-aware severities come from the file header (3132); the mirror
is the `--std` corpus supplied for this task.

Process-hygiene grep (`TODO|FIXME|\.\.\.|println|debug`) over the delivered file: no matches.
The file is 230 lines (target range 110–230) and its sha256 is
`4a38c10e4200b40a4b1b1163e92c37978759f13931e724d49e1c33a342c2b214`.

### Message history

| Iteration | Severity | Rule id | Line:col | Message | Disposition |
|-----------|----------|---------|----------|---------|-------------|
| 1 (initial write) | - | - | - | No diagnostics. `check`: `1 files, 1 ok, 0 failed`, EXIT=0. `lint --std onshape-std-library-mirror --max-warnings 0`: `0 error(s), 0 warning(s), 0 info`, EXIT=0. | Nothing to fix. |
| 2 (voluntary refinement) | - | - | - | No diagnostics; same clean `check` and `lint` output, EXIT=0. | No linter message. The single-rung path was changed to validate `rungThickness < railHeight` instead of the unused `rungInset`, and one blank line was removed to land at 230 lines. |

No linter message remains. The only post-iteration-1 edits were the voluntary single-rung
validation refinement and a one-line trim; neither was driven by a linter finding.

## OnShape cloud test

**Committed and regenerated.** Run 2026-12-10 against the live cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` |
| Module | **Feature Studio 4** (element `68b4590a0cd98b62816a700c`), committed and byte-identical to `examples/all-examples-3.fs` (sha256 `0dbfe225d17593f7051f75d127acd3cd6c6200d17b1759a9d37f910b78f28d05`) |
| Instance | **Part Studio 15** (element `b0ddc6fd7a9710c42920970b`), inserted once at default parameters |
| Static analysis | no notices for Feature Studio 4 |
| Result | **`Parts (1)`**, feature present in the tree, no error notices |

No runtime defect was found: this example passed Onshape's static analysis and regenerated on the
first attempt. The file's sha256 remains
`4a38c10e4200b40a4b1b1163e92c37978759f13931e724d49e1c33a342c2b214`.

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults).** The file passes `fscript check` and
`fscript lint --std onshape-std-library-mirror --max-warnings 0` with zero errors, zero warnings,
and zero info findings; Onshape's static analysis is clean, and the instance in Part Studio 15
regenerates into exactly one part with no error notices. Boundary values, edited parameters,
chamfer behaviour at the rail/rung joints, and visual/geometric inspection remain unchecked.
