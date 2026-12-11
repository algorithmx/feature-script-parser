# Example 14 — H-Section Beam with Independent Stroke Depths

- **Date:** 2026-12-10
- **File:** `examples/example-14-h-section.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Exported feature:** `hSectionBeam`
- **Lines:** 210
- **sha256:** `ce3d142cf821346c62cab5842d2764f34f15b77bf12698510500a0594f6ce163`
- **Status:** linter-verified; committed to Onshape and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

All parameters are declared in the `precondition` with `isLength` and a
`LengthBoundSpec`. In each bound spec the first entry is `[minimum, default, maximum]`;
the remaining entries are per-unit dialog defaults (inch here).

| Name | Default | Bounds | Notes |
|---|---|---|---|
| `overallHeight` | 100 mm | 20 – 400 mm | Y extent of both uprights, centered on `Y = 0` |
| `uprightThickness` | 10 mm | 1 – 60 mm | X thickness of each upright |
| `leftUprightDepth` | 60 mm | 5 – 200 mm | Left upright extrusion along +Z |
| `rightUprightDepth` | 80 mm | 5 – 200 mm | Right upright extrusion along +Z (independent) |
| `crossbarWidth` | 120 mm | 30 – 400 mm | Crossbar extent along X; also the distance between the uprights' outer faces |
| `crossbarThickness` | 8 mm | 2 – 60 mm | Crossbar extent along Y |
| `crossbarPosition` | 0 mm | -150 – 150 mm | Y center of the crossbar |
| `crossbarDepth` | 40 mm | 5 – 200 mm | Crossbar extrusion along +Z (independent) |
| `endChamfer` | 1 mm | 0 – 5 mm | Optional 45° chamfer on the uprights' free-end edges; `0` skips it |

### Output geometry

One new solid body, built on the world XY plane with the base plane at `z = 0` and
every stroke extruded along +Z by its **own** depth:

1. **Left upright stroke.** A box spanning
   `X ∈ [-crossbarWidth/2, -crossbarWidth/2 + uprightThickness]`,
   `Y ∈ [-overallHeight/2, overallHeight/2]`, `Z ∈ [0, leftUprightDepth]`.
2. **Right upright stroke.** A box spanning
   `X ∈ [crossbarWidth/2 - uprightThickness, crossbarWidth/2]`,
   `Y ∈ [-overallHeight/2, overallHeight/2]`, `Z ∈ [0, rightUprightDepth]`.
3. **Crossbar stroke.** A box spanning
   `X ∈ [-crossbarWidth/2, crossbarWidth/2]`,
   `Y ∈ [crossbarPosition - crossbarThickness/2, crossbarPosition + crossbarThickness/2]`,
   `Z ∈ [0, crossbarDepth]`.

The crossbar spans the full distance between the uprights' outer faces, so it overlaps
each upright over `X ∈ [±(crossbarWidth/2 - uprightThickness), ±crossbarWidth/2]`,
the crossbar's Y band, and `Z ∈ [0, min(crossbarDepth, uprightDepth)]`. The overlap is
nonzero for every valid input, which makes the union robust. Overall the section spans
`X ∈ [-crossbarWidth/2, crossbarWidth/2]`, `Y ∈ [-overallHeight/2, overallHeight/2]`,
`Z ∈ [0, max(leftUprightDepth, rightUprightDepth, crossbarDepth)]`.

4. **End chamfer (optional).** While the three strokes are still separate bodies, the
   four perimeter edges of each upright's two Y-end faces (the faces at
   `Y = ±overallHeight/2`) are chamfered with `opChamfer` (`ChamferType.EQUAL_OFFSETS`,
   `width = endChamfer`). The edges are selected with `qCoincidesWithPlane` over
   `qCreatedBy` of each `fCuboid`. Both Y ends of each upright are free; the crossbar's
   X ends are fused to the uprights, so they are not free ends and are not chamfered.
   When `endChamfer` is tolerantly zero (`tolerantEqualsZero`) the chamfer step is
   skipped entirely.
5. **Union.** One tools-only `opBoolean` (`BooleanOperationType.UNION`) merges the three
   overlapping boxes. No `targets` field is passed.

### New / add / remove behavior

The feature creates a **new standalone solid body** and adds material. It has no target
selection and does not merge with, add to, or remove material from pre-existing geometry.
The union is an add of the three stroke bodies. No sketches or temporary bodies are
created, so no cleanup operation is needed.

### Assumptions

- The cross-section lies in the world XY plane; the base plane is `z = 0` and all
  extrusions run along +Z.
- The uprights are centered on `Y = 0`; their outer faces are at `X = ±crossbarWidth/2`,
  so `crossbarWidth` is simultaneously the crossbar's X extent and the distance between
  the outer faces.
- `leftUprightDepth`, `rightUprightDepth` and `crossbarDepth` are fully independent; the
  result is not a single constant-depth extrusion.
- The end chamfer is a 45° equal-offset chamfer applied to the full perimeter of each
  free-end face. The `endChamfer < min(face dimensions)/2` validation keeps opposite
  chamfers from colliding on the end faces.
- The feature does not model fillets at the crossbar-to-upright junction.
- The feature has no external geometric references and, like the sibling
  `example-11-t-section.fs`, does not call `getRemainderPatternTransform` /
  `transformResultIfNecessary`; patterning the custom feature is out of scope.

### Edge cases handled

- `overallHeight <= 0` → `regenError` naming `overallHeight`.
- `uprightThickness <= 0` → `regenError` naming `uprightThickness`.
- `leftUprightDepth <= 0` → `regenError` naming `leftUprightDepth`.
- `rightUprightDepth <= 0` → `regenError` naming `rightUprightDepth`.
- `crossbarWidth`, `crossbarThickness` or `crossbarDepth` `<= 0` → `regenError` naming
  `crossbarWidth`, `crossbarThickness`, `crossbarDepth`.
- `crossbarWidth <= 2 * uprightThickness` (no gap between the uprights) → `regenError`
  naming `crossbarWidth`, `uprightThickness`.
- Crossbar outside the uprights' Y range (`crossbarPosition ± crossbarThickness/2` reaches
  or passes `±overallHeight/2`) → `regenError` naming `crossbarPosition`,
  `crossbarThickness`, `overallHeight`.
- `endChamfer < 0` → `regenError` naming `endChamfer`.
- `endChamfer >= uprightThickness/2`, `>= leftUprightDepth/2` or `>= rightUprightDepth/2`
  → `regenError` naming `endChamfer`, `uprightThickness`, `leftUprightDepth`,
  `rightUprightDepth`.
- `endChamfer` tolerantly zero → both chamfer operations are skipped cleanly.
- Operation IDs are unique children of the feature `id`: `leftUpright`, `rightUpright`,
  `crossbar`, `leftUprightChamfer`, `rightUprightChamfer`, `union`. The union is
  tools-only; the file never queries `qCreatedBy` on the union id, because a tools-only
  UNION preserves the identity of the first tool in its query.

## Linter messages

Final commands and verbatim output (from the repository root):

```
$ ./target/release/fscript check examples/example-14-h-section.fs
1 files, 1 ok, 0 failed
exit code: 0

$ ./target/release/fscript lint examples/example-14-h-section.fs --std onshape-std-library-mirror --max-warnings 0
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

The first linter run was already clean, so no diagnostic was ever produced. The file was
written once, then trimmed (comment and blank-line removal only, no semantic change) to
bring it from 225 to 210 lines; the linter was re-run after the trim and stayed clean.

| Iteration | Severity | Rule id | Line:col | Message | Disposition |
|---|---|---|---|---|---|
| 1 | — | — | — | `check`: `1 files, 1 ok, 0 failed`; `lint --std ... --max-warnings 0`: `0 error(s), 0 warning(s), 0 info` (exit 0) | None needed. |
| 2 | — | — | — | comment/blank-line trim only; same clean output (exit 0) | None needed. |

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
| Instance | **Part Studio 14** (element `e7a2aaee37d52b92e63dc85b`), inserted once at default parameters |
| Static analysis | no notices for Feature Studio 4 |
| Result | **`Parts (1)`**, feature present in the tree, no error notices |

No runtime defect was found: this example passed Onshape's static analysis and regenerated on the
first attempt. The file's sha256 is
`ce3d142cf821346c62cab5842d2764f34f15b77bf12698510500a0594f6ce163`.

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults).** The file passes `fscript check` and
`fscript lint --std onshape-std-library-mirror --max-warnings 0` with 0 errors,
0 warnings, 0 info, and empty JSON `diagnostics`/`file_errors`/`truncated_files`;
Onshape's static analysis is clean, and the instance in Part Studio 14 regenerates into exactly
one part with no error notices. Boundary values, edited parameters, chamfer behaviour, and
visual/geometric inspection remain unchecked.
