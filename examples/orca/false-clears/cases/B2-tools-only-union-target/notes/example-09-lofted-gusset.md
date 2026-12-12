# Example 09 - Parametric Gusseted Bracket with a Lofted Rib

- **Date:** 2026-12-10
- **File:** `/home/dabajabaza/Documents/Workspace/feature-script-parser/examples/example-09-lofted-gusset.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Status:** linter-verified; committed to Onshape and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

All parameters are lengths declared with `isLength` and a `LengthBoundSpec`. The first unit
entry is `[minimum, default, maximum]`; the `(inch)` entry is the default for inch-based users.

| Parameter         | Default | Bounds (mm) | Meaning                                                        |
|-------------------|---------|-------------|----------------------------------------------------------------|
| `baseLength`      | 80 mm   | 40 - 300    | Base plate extent along +X.                                    |
| `baseWidth`       | 50 mm   | 25 - 200    | Base plate extent along +Y (the bracket width).                |
| `wallHeight`      | 60 mm   | 25 - 300    | Vertical wall height along +Z.                                 |
| `gussetThickness` | 6 mm    | 2 - 30      | Rib thickness along X; also the base and wall plate thickness. |
| `gussetDepth`     | 30 mm   | 10 - 150    | Distance from the wall inner face to the small loft profile.   |
| `gussetHeight`    | 30 mm   | 10 - 150    | Vertical leg of the large loft profile at the wall.            |
| `holeDiameter`    | 6 mm    | 2 - 25      | Diameter of the two base through-holes.                        |
| `holeInset`       | 4 mm    | 2 - 20      | Edge-to-edge margin from a hole to the nearest base edge.      |

All bounds have a positive minimum, so every length is strictly greater than zero.

### Output geometry

A single new solid body:

1. **Base plate:** `fCuboid` from `(0, 0, 0)` to `(baseLength, baseWidth, gussetThickness)`.
2. **Back wall:** `fCuboid` from `(0, 0, 0)` to `(baseLength, gussetThickness, wallHeight)`.
   The wall runs along the back edge `y = 0`; its inner face is the plane `y = gussetThickness`.
3. **Lofted gusset rib:** centered along the base length at `x = baseLength / 2`. Two right
   triangles are sketched on planes parallel to the wall (normal `-Y_DIRECTION`, local x = world
   X, local y = world Z), so a sketch point `(u, v)` maps to
   `(baseLength/2 - gussetThickness/2 + u, yPlane, gussetThickness + v)`:
   - Large profile at `y = gussetThickness` (on the wall inner face), legs `gussetThickness`
     along X and `gussetHeight` along Z, right angle at the lower-X corner.
   - Small profile at `y = gussetThickness + gussetDepth`, legs `gussetThickness` along X and
     `gussetHeight * GUSSET_TAPER` along Z (`GUSSET_TAPER = 0.5`).
   `opLoft` with `bodyType : ToolBodyType.SOLID` fills between them, giving a tapered rib whose
   height falls from `gussetHeight` at the wall to half that at `gussetDepth` out over the base.
4. **Fuse:** `opBoolean` (`BooleanOperationType.UNION`) merges the base, wall, and lofted rib into
   one body.
5. **Through-holes:** two `fCylinder` tools along Z, centered at
   `(holeInset + holeRadius, baseWidth - holeInset - holeRadius)` and
   `(baseLength - holeInset - holeRadius, baseWidth - holeInset - holeRadius)`, extended one
   `holeRadius` beyond the base top and bottom, then removed with one
   `opBoolean` (`BooleanOperationType.SUBTRACTION`) targeting the fused body.

### New / add / remove behavior

- **New body:** the feature only adds material. It never merges with, or cuts, pre-existing
  context geometry; the internal union and subtraction are scoped to bodies created by this
  feature.
- The base and wall are `fCuboid` subfeatures. The rib is an `opLoft` solid. The three are fused
  with `opBoolean` `UNION`.
- The two hole tools are `fCylinder` subfeatures consumed by the final `SUBTRACTION`; no tool
  body remains.
- Temporary sketch bodies are removed with `opDeleteBodies` scoped to
  `qCreatedBy(gussetProfile1/2, EntityType.BODY)`. The `fCuboid`/`fCylinder` primitives delete
  their own internal sketch bodies.

### Assumptions

- The base plate and the wall share `gussetThickness` as their plate thickness; the eight
  specified parameters fully drive the model.
- The gusset rib is centered along the base length and its profile planes are parallel to the
  wall. The large triangle is at the wall; the small triangle is `gussetDepth` further out.
- The rib tapers only in height; its thickness (X extent) is constant `gussetThickness`. The
  taper ratio is the constant `GUSSET_TAPER = 0.5`.
- Two mounting holes are placed near the front edge, symmetric about the base centerline in X.
  They clear the wall and the gusset for all default and in-bounds inputs.
- No feature-pattern support is claimed; the feature is intended for a clean Part Studio.

### Edge cases handled

- Any non-positive length (defensive re-check; the bounds already enforce positive values) ->
  `regenError` naming all eight keys.
- `gussetDepth + gussetThickness > baseWidth` (rib would pass the front edge) -> `regenError`.
- `gussetHeight + gussetThickness > wallHeight` (rib would rise above the wall) -> `regenError`.
- `gussetThickness > baseLength` (rib would not fit along the base) -> `regenError`.
- `holeInset + holeDiameter > baseLength` (holes would not fit across the base) -> `regenError`.
- `holeInset + holeDiameter + gussetThickness > baseWidth` (holes would reach the wall) ->
  `regenError`.
- Every `regenError` names the responsible definition keys.

## Linter messages

Final commands (run from the repository root), verbatim, including stderr:

```text
$ ./target/release/fscript check examples/example-09-lofted-gusset.fs
1 files, 1 ok, 0 failed
EXIT=0
```

```text
$ ./target/release/fscript lint examples/example-09-lofted-gusset.fs --std onshape-std-library-mirror --max-warnings 0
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

### Message history

| Iteration | Severity | Rule id | Line:col | Message | Disposition |
|-----------|----------|---------|----------|---------|-------------|
| 1 (initial write) | - | - | - | No diagnostics. `check`: `1 files, 1 ok, 0 failed`, EXIT=0. `lint --std ... --max-warnings 0`: `0 error(s), 0 warning(s), 0 info`, EXIT=0. | Nothing to fix. |

No message remains. The delivered file is byte-for-byte the iteration-1 source; no linter-driven
edits were required.

## OnShape cloud test

**Committed and regenerated.** Run 2026-12-10 against the live cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` |
| Module | **Feature Studio 3** (element `e4fac1fb2b70ac7bb6abc417`), committed and byte-identical to `examples/all-examples-2.fs` (sha256 `e9d82fa8e00e3cd65b4b0884712f1618aae8a479960dc2d3189eabe71d71011`) |
| Instance | **Part Studio 9** (element `59ecb37bdede15bf0418bca6`), inserted once at default parameters |
| Static analysis | no notices for Feature Studio 3 |
| Result | **`Parts (1)`**, feature present in the tree, no error notices |

**Runtime finding and fix.** The first insertion gave `Parts (0)` with `@opBoolean:
CANNOT_RESOLVE_ENTITIES`: the hole cut targeted `qCreatedBy(id + "fuse")`, but a tools-only `UNION`
keeps the identity of the tool that appears first in its query (`geomOperations.fs`) — here the
base plate. Retargeting the cut to `qCreatedBy(id + "base", EntityType.BODY)` fixed it; the
instance then regenerated into one part. The file's sha256 is now
`4e427bae10d1d323119660164b34e2d50ab776db04670c296af28d31a1754293`.

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults), after one runtime defect was found and
fixed.** The file passes `fscript check` and `fscript lint --std onshape-std-library-mirror
--max-warnings 0` with zero errors, zero warnings, and zero info findings; Onshape's static
analysis is clean. Inserted into Part Studio 9 it first failed with `@opBoolean:
CANNOT_RESOLVE_ENTITIES` (see above); after the fix it regenerates into exactly one part with no
error notices. Boundary values, edited parameters, loft alignment, and visual/geometric inspection
remain unchecked.
