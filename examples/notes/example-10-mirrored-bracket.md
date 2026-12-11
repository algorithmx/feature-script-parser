# Example 10 — Parametric Mirror-Symmetric Bracket

- **Date:** 2026-12-10
- **File:** `examples/example-10-mirrored-bracket.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Exported feature:** `mirroredBracket`
- **Lines:** 206
- **sha256:** `de644f7f4e9b1c85e44d571e3e4d3de91404178f2a94ba37370cd9806a40e4ad` (updated after the run-time fix below)
- **Status:** linter-verified; committed to Onshape and regenerated in a Part Studio (level 4). Nominal defaults only.

## API note — there is no `opMirror`

The task named `opMirror`. It does not exist in the Standard Library: `stdlib_lookup.py
opMirror` reports `Symbol not found`, and grepping both `onshape-std-library-mirror`
checkouts for `opMirror` returns nothing. The real mirror mechanism in the Standard
Library is the high-level `mirror` feature (`mirror.fs`), which computes
`mirrorAcross(planeResult)` and feeds it to `applyPattern`/`opPattern`. This example
therefore uses the documented primitive directly:

```featurescript
opPattern(context, id + "mirror", {
        "entities" : qCreatedBy(extrudeId, EntityType.BODY),
        "transforms" : [mirrorAcross(YZ_PLANE)],
        "instanceNames" : ["mirrored"]
});
```

`mirrorAcross(Plane)` is exported from `surfaceGeometry.fs` (re-exported by
`common.fs`); `opPattern` is exported from `geomOperations.fs` via `feature.fs`. Both
were verified against the mirror with `stdlib_lookup.py`.

## Modeling contract

### Parameters

| Name | Kind | Default | Bounds (min, default, max) | Notes |
|---|---|---|---|---|
| `halfSpan` | Length | 60 mm | 20 mm, 60 mm, 300 mm | World YZ mid-plane (`x = 0`) to the outer face of the upturned leg; overall width is `2 * halfSpan` |
| `legHeight` | Length | 25 mm | 5 mm, 25 mm, 200 mm | Height of the upturned leg above `z = 0` |
| `legThickness` | Length | 6 mm | 1 mm, 6 mm, 50 mm | Material thickness: foot thickness (Z), leg wall thickness (X), and the extrusion depth (Y) |
| `footLength` | Length | 60 mm | 5 mm, 60 mm, 300 mm | Distance the horizontal foot reaches inward from the outer face |
| `holeDiameter` | Length | 3 mm | 1 mm, 3 mm, 20 mm | Mounting hole diameter |
| `holeInset` | Length | 1 mm | 0.5 mm, 1 mm, 10 mm | Margin from the hole to the leg inner face and to the foot's side edges |

Bounds are `LengthBoundSpec` maps with the range on `(millimeter)` and a round-inch
default. All geometry is built from these quantities with units attached; direction
vectors are unitless.

### Output geometry

- One L-shaped half, drawn in the world XZ plane and extruded along `+Y` by
  `legThickness`:
  - foot: `x` in `[halfSpan - footLength, halfSpan]`, `z` in `[0, legThickness]`;
  - upturned leg: `x` in `[halfSpan - legThickness, halfSpan]`, `z` in `[0, legHeight]`;
  - depth: `y` in `[0, legThickness]`.
- A mirrored copy is created with `opPattern` and `mirrorAcross(YZ_PLANE)`, which maps
  `(x, y, z)` to `(-x, y, z)`.
- The two halves are fused with one `opBoolean` `UNION` over both half bodies.
- One mounting hole is drilled through each foot along Z with `fCylinder`, at
  `x = ±(halfSpan - legThickness - holeInset - holeDiameter / 2)`, `y = legThickness / 2`,
  extended one `holeInset` beyond the foot in each Z direction.

### Behavior

- **New body:** the feature creates a new solid body and does not merge with
  pre-existing Part Studio geometry. Material is added; nothing is removed from
  upstream geometry.
- **Feature-pattern aware:** `getRemainderPatternTransform` is called before any
  operation with `qNothing()` as the (empty) reference set, and
  `transformResultIfNecessary` is applied to the final result. The feature has no
  external geometric references, so patterning the custom feature transforms the whole
  bracket.
- **Unique hierarchical IDs:** `id + "profile"`, `id + "extrude"`,
  `id + "deleteProfile"`, `id + "mirror"`, `id + "fuse"`, `id + "holeRight"`,
  `id + "holeLeft"`, `id + "holes"`.
- **Cleanup:** the temporary sketch body is removed with `opDeleteBodies` scoped to
  `qCreatedBy(sketchId, EntityType.BODY)`. `fCylinder` primitives create and remove
  their own internal sketches.

### Assumptions

- The bracket is symmetric about the world YZ plane and sits on `z = 0`.
- Per the task spec, the L profile is extruded to `legThickness`, so the bracket depth
  equals the material thickness.
- One mounting hole per foot, placed inward of the upturned leg.
- No fillets or chamfers; the reentrant corner is sharp.
- The feature is self-contained: no sketch, face, or body selections are exposed.

### Edge cases handled

- Each of the six parameters must be `> 0`; otherwise `regenError` names that key.
- `halfSpan > legThickness` is required so the leg stays on its own side of the
  mid-plane; otherwise `regenError` names `halfSpan` and `legThickness`.
- `holeDiameter + 2 * holeInset <= legThickness` (hole fits across the foot width);
  otherwise `regenError` names `holeDiameter`, `holeInset`, `legThickness`.
- `holeDiameter + holeInset + legThickness <= footLength` (hole fits in the foot
  inward of the leg); otherwise `regenError` names `holeDiameter`, `holeInset`,
  `legThickness`, `footLength`.
- `footLength == halfSpan` (the default): the halves share the face at `x = 0`, and the
  union fuses them into a single body.
- `footLength > halfSpan`: the feet overlap across the mid-plane; still one body.
- `footLength < halfSpan`: the halves are disjoint, giving a clean two-body result. The
  hole-cut `targets` query is the union of the fused creator and both half creators, so
  the subtraction still finds the bodies.

## Linter messages

Final commands (run from the repository root):

```
$ ./target/release/fscript check examples/example-10-mirrored-bracket.fs
1 files, 1 ok, 0 failed
EXIT=0
```

```
$ ./target/release/fscript lint examples/example-10-mirrored-bracket.fs --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
EXIT=0
```

Supporting JSON run (confirms `diagnostics`, `file_errors`, and `truncated_files` are
all empty):

```
$ ./target/release/fscript lint examples/example-10-mirrored-bracket.fs --std onshape-std-library-mirror --max-warnings 0 --format json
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

Process-hygiene grep (`TODO|FIXME|\.\.\.|println|debug`) over the delivered file: no
matches (grep exit 1).

### Iteration history

- **Iteration 1:** `fscript check` → `1 files, 1 ok, 0 failed` (exit 0);
  `fscript lint --std onshape-std-library-mirror --max-warnings 0` → 0 errors, 0
  warnings, 0 info (exit 0). No diagnostics were produced.
- **Iteration 2:** code-only robustness change — the hole-cut `targets` was widened from
  `qCreatedBy(fusedId, ...)` to the union of the fused creator and both half creators, so
  the disjoint-halves case still has targets. No linter diagnostic prompted this.
  `fscript check` and `fscript lint --std ... --max-warnings 0` remained exit 0 with 0
  errors / 0 warnings / 0 info.
- **Iteration 3:** comment-only trims (header and one inline comment). Final
  `fscript check` → `1 files, 1 ok, 0 failed` (exit 0); final `fscript lint --std
  onshape-std-library-mirror --max-warnings 0` → 0 errors, 0 warnings, 0 info (exit 0);
  final `--format json` run confirmed empty `diagnostics` / `file_errors` /
  `truncated_files`.

No distinct linter message was emitted at any iteration, so there were no messages to
fix and none remain.

## OnShape cloud test

**Committed and regenerated.** Run 2026-12-10 against the live cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` |
| Module | **Feature Studio 3** (element `e4fac1fb2b70ac7bb6abc417`), committed and byte-identical to `examples/all-examples-2.fs` (sha256 `e9d82fa8e00e3cd65b4b0884712f1618aae8a479960dc2d3189eabe71d71011`) |
| Instance | **Part Studio 10** (element `6de69457908dae1fba7fe67d`), inserted once at default parameters |
| Static analysis | no notices for Feature Studio 3 |
| Result | **`Parts (1)`**, feature present in the tree, no error notices |

**Runtime finding and fix.** The first insertion targeted the fused body with a three-way union
that included `qCreatedBy(fusedId, EntityType.BODY)`. A tools-only `UNION` keeps the identity of
the tool that appears first in its query (`geomOperations.fs`) — here the extruded half — so the
fused-id branch resolved to nothing. The target is now simply `qCreatedBy(extrudeId,
EntityType.BODY)`, and the instance regenerates into one part. Documented limitation: with the
defaults the halves abut at x = 0 and merge; if `footLength < halfSpan` they stay disjoint and only
the extruded half would be drilled.

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults), after one runtime defect was found and
fixed.** The file parses, passes semantic lint against the Standard Library mirror with zero
findings (0 errors / 0 warnings / 0 info, exit 0), and contains no
`TODO`/`FIXME`/ellipsis/`println`/`debug`; Onshape's static analysis is clean. Inserted into Part
Studio 10 it first failed on an unresolvable boolean target (see above); after the fix it
regenerates into exactly one part with no error notices. Boundary values, edited parameters, the
disjoint-halves case, and visual/geometric inspection remain unchecked.
