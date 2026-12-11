# Example 12 — Pi-Section Beam with Independent Stroke Depths

- **Date:** 2026-12-10
- **File:** `examples/example-12-pi-section.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Exported feature:** `piSectionBeam`
- **Lines:** 209
- **sha256:** `ec20360ca98f34ce0d3760fb5d8b0cdaba00d431d1849c98cd9046d2d699070b`
- **Status:** linter-verified; committed to Onshape and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

All parameters are declared in the `precondition` with `isLength` and a
`LengthBoundSpec`. In each bound spec the first entry is `[minimum, default, maximum]`;
the remaining entries are per-unit dialog defaults (inch here).

| Name | Default | Bounds | Notes |
|---|---|---|---|
| `crossbarWidth` | 80 mm | 20 – 300 mm | Crossbar extent along X (overall section width) |
| `crossbarThickness` | 10 mm | 2 – 60 mm | Crossbar extent along Y |
| `crossbarDepth` | 40 mm | 10 – 200 mm | Crossbar extrusion along +Z |
| `legThickness` | 8 mm | 2 – 40 mm | X thickness of each leg |
| `legLength` | 60 mm | 20 – 300 mm | Y extent of each leg (the webs' Y extent) |
| `innerGap` | 56 mm | 5 – 300 mm | Clear space between the two legs' inner faces |
| `leftLegDepth` | 30 mm | 10 – 200 mm | Left leg extrusion along +Z |
| `rightLegDepth` | 20 mm | 10 – 200 mm | Right leg extrusion along +Z |
| `endChamfer` | 1 mm | 0 – 5 mm | Optional 45° chamfer on the free-end edges; `0` skips it |

### Output geometry

One new solid body, built on the world XY plane with the base plane at `z = 0` and
every stroke extruded along +Z by its **own** depth:

1. **Crossbar stroke.** A box spanning `X ∈ [-crossbarWidth/2, crossbarWidth/2]`,
   `Y ∈ [0, crossbarThickness]`, `Z ∈ [0, crossbarDepth]`. It is the horizontal top
   bar of the letter.
2. **Left leg stroke.** A box spanning
   `X ∈ [-innerGap/2 - legThickness, -innerGap/2]`,
   `Y ∈ [crossbarThickness - legLength, crossbarThickness]`, `Z ∈ [0, leftLegDepth]`.
3. **Right leg stroke.** A box spanning
   `X ∈ [innerGap/2, innerGap/2 + legThickness]`,
   `Y ∈ [crossbarThickness - legLength, crossbarThickness]`, `Z ∈ [0, rightLegDepth]`.

The legs are symmetric about `X = 0` and are inset from the crossbar ends by
`endOverhang = crossbarWidth/2 - innerGap/2 - legThickness` on each side, which the
validation requires to be positive. Their top faces are flush with the crossbar top
face (`Y = crossbarThickness`), so each leg overlaps the crossbar over the crossbar's
full thickness and the union is robust. The leg bottoms sit at
`Y = crossbarThickness - legLength`; the legs protrude below the crossbar underside
(`Y = 0`) by `legLength - crossbarThickness`. Overall the section spans
`Y ∈ [crossbarThickness - legLength, crossbarThickness]` and
`Z ∈ [0, max(crossbarDepth, leftLegDepth, rightLegDepth)]`.

4. **End chamfer (optional).** While the three strokes are still separate bodies, the
   four perimeter edges of each crossbar end face (the faces at
   `X = ±crossbarWidth/2`) and the four perimeter edges of each leg bottom face
   (at `Y = crossbarThickness - legLength`) are chamfered with `opChamfer`
   (`ChamferType.EQUAL_OFFSETS`, `width = endChamfer`). The edges are selected with
   `qCoincidesWithPlane` over `qCreatedBy` of each `fCuboid`. When `endChamfer` is
   tolerantly zero (`tolerantEqualsZero`) the chamfer step is skipped entirely.
5. **Union.** One tools-only `opBoolean` (`BooleanOperationType.UNION`) merges the
   three overlapping boxes. No `targets` field is passed.

### New / add / remove behavior

The feature creates a **new standalone solid body** and adds material. It has no target
selection and does not merge with, add to, or remove material from pre-existing
geometry. No sketches or temporary bodies are created, so no cleanup operation is
needed.

### Assumptions

- The cross-section lies in the world XY plane; the crossbar is the horizontal top bar
  of the Pi and the legs point along −Y. The section is symmetric about `X = 0`.
- `legLength` is the full Y extent of each leg box. The leg tops are flush with the
  crossbar top face, so the legs overlap the crossbar over its full thickness.
- The legs are inset from the crossbar ends by a positive `endOverhang`; this keeps the
  crossbar end faces free so the end chamfer can be applied to them, and leaves the
  clear `innerGap` between the legs. At the default the overhang is 4 mm per side.
- `crossbarDepth`, `leftLegDepth` and `rightLegDepth` are fully independent; the result
  is not a single constant-depth extrusion.
- The end chamfer is a 45° equal-offset chamfer applied to the full perimeter of each
  free-end face. The `endChamfer` bounds keep opposite chamfers from colliding and keep
  the crossbar-end chamfer inside the overhang.
- The feature does not model fillets at the crossbar-to-leg junction; all reentrant
  corners are sharp.

### Edge cases handled

- Any of `crossbarWidth`, `crossbarThickness`, `crossbarDepth` `<= 0` → `regenError`
  naming `crossbarWidth`, `crossbarThickness`, `crossbarDepth`.
- Any of `legThickness`, `legLength`, `innerGap` `<= 0` → `regenError` naming
  `legThickness`, `legLength`, `innerGap`.
- Any of `leftLegDepth`, `rightLegDepth` `<= 0` → `regenError` naming `leftLegDepth`,
  `rightLegDepth`.
- `endChamfer < 0` → `regenError` naming `endChamfer`.
- `endOverhang <= 0`, i.e. the legs do not fit inside the crossbar width with a positive
  end margin → `regenError` naming `crossbarWidth`, `innerGap`, `legThickness`.
- `legLength <= crossbarThickness`, i.e. the legs would not protrude below the crossbar
  and the section would degenerate into a plain bar → `regenError` naming `legLength`,
  `crossbarThickness`.
- When `endChamfer` is not tolerantly zero:
  - `endChamfer >= endOverhang` → `regenError` naming `endChamfer`, `crossbarWidth`,
    `innerGap`, `legThickness`.
  - `endChamfer >= crossbarThickness/2` or `>= crossbarDepth/2` → `regenError` naming
    `endChamfer`, `crossbarThickness`, `crossbarDepth`.
  - `endChamfer >= legThickness/2`, `>= leftLegDepth/2` or `>= rightLegDepth/2` →
    `regenError` naming `endChamfer`, `legThickness`, `leftLegDepth`, `rightLegDepth`.
  - `endChamfer >= legLength` → `regenError` naming `endChamfer`, `legLength`.
- `endChamfer` tolerantly zero → all three chamfer operations are skipped cleanly.
- Operation IDs are unique children of the feature `id`: `crossbar`, `leftLeg`,
  `rightLeg`, `crossbarChamfer`, `leftLegChamfer`, `rightLegChamfer`, `union`. The union
  is tools-only; the file never queries `qCreatedBy` on the union id, because a
  tools-only UNION preserves the identity of the first tool in its query.

## Linter messages

Final commands and verbatim output (from the repository root):

```
$ ./target/release/fscript check examples/example-12-pi-section.fs
1 files, 1 ok, 0 failed
exit code: 0

$ ./target/release/fscript lint examples/example-12-pi-section.fs --std onshape-std-library-mirror
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
exit code: 0

$ ./target/release/fscript lint examples/example-12-pi-section.fs --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
exit code: 0
```

JSON lint (`--format json`) additionally reports `"diagnostics": []`, `"file_errors": []`,
`"truncated_files": []`, and summary
`{error: 0, warning: 0, info: 0, syntax_only_files: 0, recovered_files: 0, files_failed: 0, truncated_files: 0}`,
exit code 0.

No message remains in the final run.

### Message history

| Iteration | Severity | Rule id | Line:col | Message | Disposition |
|---|---|---|---|---|---|
| 1 | — | — | — | `check`: `1 files, 1 ok, 0 failed`; `lint --std`: `0 error(s), 0 warning(s), 0 info` (exit 0) | None needed. |
| 2 | — | — | — | After compacting the nine bound-spec maps to reduce the file from 235 to 209 lines: `check`, `lint --std`, strict `lint --max-warnings 0`, and `--format json` all `0 error(s), 0 warning(s), 0 info` (exit 0) with empty `diagnostics`/`file_errors`/`truncated_files` | None needed. |

Distinct messages after the final iteration: none. Final counts: 0 errors, 0 warnings,
0 info, exit code 0 for `check`, `lint`, and strict `lint --max-warnings 0`. The
Standard Library mirror used by the linter reports FeatureScript 2960 while the file
targets 3132.

Process-hygiene grep (`TODO|FIXME|\.\.\.|println|debug`) over the delivered file: no
matches (grep exit 1).

## OnShape cloud test

**Committed and regenerated.** Run 2026-12-10 against the live cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` |
| Module | **Feature Studio 4** (element `68b4590a0cd98b62816a700c`), committed and byte-identical to `examples/all-examples-3.fs` (sha256 `0dbfe225d17593f7051f75d127acd3cd6c6200d17b1759a9d37f910b78f28d05`) |
| Instance | **Part Studio 12** (element `b70e78af06066d5a66531492`), inserted once at default parameters |
| Static analysis | no notices for Feature Studio 4 |
| Result | **`Parts (1)`**, feature present in the tree, no error notices |

No runtime defect was found: this example passed Onshape's static analysis and regenerated on the
first attempt. The file's sha256 is
`ec20360ca98f34ce0d3760fb5d8b0cdaba00d431d1849c98cd9046d2d699070b`.

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults).** The file parses, passes semantic lint
against the Standard Library mirror with zero findings (0 errors / 0 warnings / 0 info, exit 0),
and contains no `TODO`/`FIXME`/ellipsis/`println`/`debug`; Onshape's static analysis is clean, and
the instance in Part Studio 12 regenerates into exactly one part with no error notices. Boundary
values, edited parameters, chamfer behaviour, and visual/geometric inspection remain unchecked.
