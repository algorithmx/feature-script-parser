# Example 08 — P-Clip Hose Clamp Band

- **Date:** 2026-12-10
- **File:** `examples/example-08-p-clip.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Status:** linter-verified; committed to Onshape and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

All parameters are declared in the `precondition`. Length parameters use `isLength`
with a `LengthBoundSpec`; the angle uses `isAngle` with an `AngleBoundSpec`. In each
bound spec the first entry is `[minimum, default, maximum]`; the remaining entries are
per-unit dialog defaults (meter, centimeter, inch, foot, yard).

| Name | Default | Bounds | Notes |
|---|---|---|---|
| `bandDiameter` | 50 mm | 5 – 500 mm | Centerline (pitch) diameter of the band, i.e. the swept arc radius is `bandDiameter / 2` |
| `bandWidth` | 12 mm | 1 – 200 mm | Axial width of the band and in-plane width of the tabs |
| `bandThickness` | 1.5 mm | 0.2 – 20 mm | Radial thickness of the band and axial thickness of the tabs |
| `gapAngle` | 30° | 1 – 359° | Opening angle, centered on the world +X axis |
| `tabLength` | 15 mm | 2 – 200 mm | Length of each flat tab measured from its band end toward the gap center |
| `tabHoleDiameter` | 5 mm | 1 – 25 mm | Plain bolt hole through both overlapping tabs |

### Output geometry

One new solid body, built on the world XY plane with the band axis along +Z:

1. **Band.** A centered rectangular section, `bandThickness` (radial) by `bandWidth`
   (axial), is swept along the circular arc of radius `bandDiameter / 2` that spans
   `360 - gapAngle` degrees. The arc runs from `+gapAngle/2` through 180° to
   `360 - gapAngle/2`, so the opening is centered on +X. The profile sketch sits on a
   plane through the arc start whose normal is the path tangent; `opSweep` rotates the
   section to stay normal to the path.
2. **Tabs.** Two flat rectangular plates in the band plane (XY), each of in-plane width
   `bandWidth` and axial thickness `bandThickness`. Each runs from `bandThickness`
   inside its band end toward the gap center point `(bandDiameter/2, 0)` and continues
   past it by `tabLength`. The two centerlines are chords of the band circle and cross
   at the gap center, so the tabs overlap there. Both are extruded symmetrically with
   `opExtrude` (`startBound`/`endBound` blind, each `bandThickness / 2`).
3. **Bolt hole.** A single cylinder along +Z at the gap center `(bandDiameter/2, 0)`,
   diameter `tabHoleDiameter`, spanning `±bandThickness` in Z, cut through the merged
   tabs.

The band and the two tabs are merged with one `opBoolean` (`UNION`); the hole tool is
removed from the merged body with a second `opBoolean` (`SUBTRACTION`). All three
temporary sketches (profile, path, tabs) are removed with one `opDeleteBodies` scoped
to `qCreatedBy` of their own sketch IDs.

### New / add / remove behavior

The feature creates a **new standalone solid body**. It has no target selection and
does not merge with, add to, or remove material from pre-existing geometry. The result
is the single merged band-and-tabs body after the scoped hole subtraction.

### Assumptions

- `bandDiameter` is the centerline (pitch) diameter of the band. Inner diameter is
  `bandDiameter - bandThickness`; outer diameter is `bandDiameter + bandThickness`.
- The gap is centered on the world +X axis; the band is symmetric about the X axis.
- The tabs are flat plates lying in the band plane. Their centerlines run from the band
  ends to the gap center point `(bandDiameter/2, 0)`; the bolt hole is centered at that
  meeting point, so the hole is shared by both tabs.
- The bolt hole is a plain bore along the band axis; no thread, countersink, washer
  face, or chamfer is modeled.
- The band-to-tab transition is a sharp 90° corner; no bend radius or fillet is modeled.
- The tabs are centered on the band's axial mid-plane. The intended design has
  `bandThickness <= bandWidth` so the tabs sit within the band width; the feature does
  not enforce this, and a larger `bandThickness` makes the tabs protrude axially.
- The hose/pipes and the bolt itself are not modeled.

### Edge cases handled

- `bandThickness <= 0` or `bandWidth <= 0` → `regenError` naming `bandThickness`, `bandWidth`.
- `bandThickness >= bandDiameter` or `bandWidth >= bandDiameter` → `regenError` naming
  `bandThickness`, `bandWidth`, `bandDiameter`.
- `gapAngle <= 0°` or `gapAngle >= 360°` → `regenError` naming `gapAngle`.
- `tabLength <= 0` or `tabHoleDiameter <= 0` → `regenError` naming `tabLength`,
  `tabHoleDiameter`.
- `tabLength <= chord + tabHoleDiameter / 2`, where `chord = 2 * (bandDiameter/2) *
  sin(gapAngle/4)`, i.e. the tabs do not reach past their meeting point far enough to
  hold the hole → `regenError` naming `tabLength`, `gapAngle`, `bandDiameter`,
  `tabHoleDiameter`.
- `tabHoleDiameter >= bandWidth`, i.e. the hole is wider than the tab → `regenError`
  naming `tabHoleDiameter`, `bandWidth`.
- `tabHoleDiameter >= 2 * (bandDiameter/2) * sin(gapAngle/2)`, i.e. the hole would reach
  the band end faces at the gap → `regenError` naming `tabHoleDiameter`, `gapAngle`,
  `bandDiameter`.
- All operation IDs are unique children of the feature `id`: `profile`, `path`, `band`,
  `tabSketch`, `tabs`, `holeTool`, `merge`, `boltHole`, `deleteSketches`.

## Linter messages

Final commands and verbatim output (from the repository root):

```
$ ./target/release/fscript check examples/example-08-p-clip.fs
1 files, 1 ok, 0 failed
exit code: 0

$ ./target/release/fscript lint examples/example-08-p-clip.fs --std onshape-std-library-mirror
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
exit code: 0

$ ./target/release/fscript lint examples/example-08-p-clip.fs --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
exit code: 0
```

JSON lint (`--format json`) additionally reports `"diagnostics": []`, `"file_errors": []`,
`"truncated_files": []`, and summary `{error: 0, warning: 0, info: 0, ...}`, exit code 0.

No message remains in the final run.

### Message history

The first linter run was already clean, so no diagnostic was ever produced. The
iterations below changed only formatting/line count, not behavior; each was re-verified.

| Iteration | Severity | Rule id | Line:col | Message | Disposition |
|---|---|---|---|---|---|
| 1 | — | — | — | `check`: `1 files, 1 ok, 0 failed`; `lint --std`: `0 error(s), 0 warning(s), 0 info` (exit 0) | None needed. |
| 2 | — | — | — | After compacting the six bound-spec maps to reduce the file from 244 to 223 lines: `check` and `lint --std` still `0 error(s), 0 warning(s), 0 info` (exit 0) | None needed. |
| 3 | — | — | — | After shortening the header comment to 220 lines: `check`, `lint --std`, and strict `lint --max-warnings 0` all `0 error(s), 0 warning(s), 0 info` (exit 0); JSON `diagnostics`/`file_errors`/`truncated_files` all empty | None needed. |

Distinct messages after the final iteration: none. Final counts: 0 errors, 0 warnings,
0 info, exit code 0 for `check`, `lint`, and strict `lint --max-warnings 0`. The
Standard Library mirror used by the linter reports FeatureScript 2960 while the file
targets 3132.

## OnShape cloud test

**Committed and regenerated.** Run 2026-12-10 against the live cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` |
| Module | **Feature Studio 3** (element `e4fac1fb2b70ac7bb6abc417`), committed and byte-identical to `examples/all-examples-2.fs` (sha256 `e9d82fa8e00e3cd65b4b0884712f1618aae8a479960dc2d3189eabe71d71011`) |
| Instance | **Part Studio 8** (element `7c5392b1a4a30786dc2eab94`), inserted once at default parameters |
| Static analysis | no notices for Feature Studio 3 |
| Result | **`Parts (1)`**, feature present in the tree, no error notices |

**Runtime finding and fix.** The first insertion gave `Parts (0)` with `@opBoolean:
CANNOT_RESOLVE_ENTITIES`: the bolt-hole cut targeted `qCreatedBy(id + "merge")`, but a tools-only
`UNION` keeps the identity of the tool that appears first in its query (`geomOperations.fs`), so
after the merge the body is still the swept band's. Retargeting the cut to
`qCreatedBy(id + "band", EntityType.BODY)` fixed it; the instance then regenerated into one part.
The file's sha256 is now `71574a9e3ff41c9b93bbcf5b649120142e32ff0df3b4e80209ef964ce1b8c69b`.

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults), after one runtime defect was found and
fixed.** The file passes `fscript check` and `fscript lint --std onshape-std-library-mirror
--max-warnings 0` with 0 errors, 0 warnings, 0 info, and empty JSON
`diagnostics`/`file_errors`/`truncated_files`; Onshape's static analysis is clean. Inserted into
Part Studio 8 it first failed with `@opBoolean: CANNOT_RESOLVE_ENTITIES` (see above); after the fix
it regenerates into exactly one part with no error notices. Boundary values, edited parameters, and
visual/geometric inspection remain unchecked.
