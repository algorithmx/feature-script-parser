# Example 11 — T-Section Beam with Independent Stroke Depths

- **Date:** 2026-12-10
- **File:** `examples/example-11-t-section.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Status:** linter-verified; committed to Onshape and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

All parameters are declared in the `precondition` with `isLength` and a
`LengthBoundSpec`. In each bound spec the first entry is `[minimum, default, maximum]`;
the remaining entries are per-unit dialog defaults (inch here).

| Name | Default | Bounds | Notes |
|---|---|---|---|
| `crossbarWidth` | 80 mm | 20 – 300 mm | Crossbar extent along X |
| `crossbarThickness` | 10 mm | 2 – 60 mm | Crossbar extent along Y |
| `crossbarDepth` | 40 mm | 10 – 200 mm | Crossbar extrusion along +Z |
| `webLength` | 60 mm | 20 – 300 mm | Distance from the crossbar underside (Y = 0) down to the web free end |
| `webThickness` | 8 mm | 2 – 40 mm | Web extent along X |
| `webDepth` | 30 mm | 10 – 200 mm | Web extrusion along +Z |
| `endChamfer` | 1 mm | 0 – 5 mm | Optional 45° chamfer on the free-end edges; `0` skips it |

### Output geometry

One new solid body, built on the world XY plane with the base plane at `z = 0` and
both strokes extruded along +Z by their **own** depth:

1. **Crossbar stroke.** A box spanning `X ∈ [-crossbarWidth/2, crossbarWidth/2]`,
   `Y ∈ [0, crossbarThickness]`, `Z ∈ [0, crossbarDepth]`.
2. **Web stroke.** A box spanning `X ∈ [-webThickness/2, webThickness/2]`,
   `Y ∈ [-webLength, crossbarThickness/2]`, `Z ∈ [0, webDepth]`.

The web is centered on the crossbar's X mid-plane (`X = 0`), and its top face lies on
the crossbar's Y mid-plane (`Y = crossbarThickness/2`), so the two boxes overlap over
`X ∈ [-webThickness/2, webThickness/2]`, `Y ∈ [0, crossbarThickness/2]`,
`Z ∈ [0, min(crossbarDepth, webDepth)]`. The overlap is nonzero for every valid input,
which makes the union robust. Overall the section spans `Y ∈ [-webLength, crossbarThickness]`
and `Z ∈ [0, max(crossbarDepth, webDepth)]`.

3. **End chamfer (optional).** While the two strokes are still separate bodies, the
   four perimeter edges of each crossbar end face (the faces at `X = ±crossbarWidth/2`)
   and the four perimeter edges of the web free-end face (at `Y = -webLength`) are
   chamfered with `opChamfer` (`ChamferType.EQUAL_OFFSETS`, `width = endChamfer`). The
   edges are selected with `qCoincidesWithPlane` over `qCreatedBy` of each `fCuboid`.
   When `endChamfer` is tolerantly zero (`tolerantEqualsZero`) the chamfer step is
   skipped entirely.
4. **Union.** One tools-only `opBoolean` (`BooleanOperationType.UNION`) merges the two
   overlapping boxes. No `targets` field is passed.

### New / add / remove behavior

The feature creates a **new standalone solid body** and adds material. It has no target
selection and does not merge with, add to, or remove material from pre-existing geometry.
The union is an add of the two stroke bodies. No sketches or temporary bodies are
created, so no cleanup operation is needed.

### Assumptions

- The cross-section lies in the world XY plane; the crossbar is the horizontal top bar
  of the T and the web is the vertical stem pointing along −Y.
- `webLength` is measured from the crossbar underside (`Y = 0`) to the web free end
  (`Y = -webLength`). The web's total Y extent is `webLength + crossbarThickness/2`
  because it penetrates the lower half of the crossbar to guarantee overlap.
- `crossbarDepth` and `webDepth` are fully independent; the resulting solid is not a
  single constant-depth extrusion.
- The end chamfer is a 45° equal-offset chamfer applied to the full perimeter of each
  free-end face. The `endChamfer < min(face dimensions)/2` validation keeps opposite
  chamfers from colliding on the end faces.
- The web is centered on the crossbar in X. The feature does not model fillets at the
  crossbar-to-web junction, and the T is not symmetric about Y (the web extends only
  downward).

### Edge cases handled

- Any of `crossbarWidth`, `crossbarThickness`, `crossbarDepth` `<= 0` → `regenError`
  naming `crossbarWidth`, `crossbarThickness`, `crossbarDepth`.
- Any of `webLength`, `webThickness`, `webDepth` `<= 0` → `regenError` naming
  `webLength`, `webThickness`, `webDepth`.
- `webThickness > crossbarWidth` (web wider than the crossbar) → `regenError` naming
  `webThickness`, `crossbarWidth`.
- `endChamfer < 0` → `regenError` naming `endChamfer`.
- `endChamfer >= crossbarThickness/2` or `>= crossbarDepth/2` → `regenError` naming
  `endChamfer`, `crossbarThickness`, `crossbarDepth`.
- `endChamfer >= webThickness/2` or `>= webDepth/2` → `regenError` naming `endChamfer`,
  `webThickness`, `webDepth`.
- `endChamfer` tolerantly zero → both chamfer operations are skipped cleanly.
- Operation IDs are unique children of the feature `id`: `crossbar`, `web`,
  `crossbarChamfer`, `webChamfer`, `union`. The union is tools-only; the file never
  queries `qCreatedBy` on the union id, because a tools-only UNION preserves the
  identity of the first tool in its query.

## Linter messages

Final commands and verbatim output (from the repository root):

```
$ ./target/release/fscript check examples/example-11-t-section.fs
1 files, 1 ok, 0 failed
exit code: 0

$ ./target/release/fscript lint examples/example-11-t-section.fs --std onshape-std-library-mirror
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
exit code: 0

$ ./target/release/fscript lint examples/example-11-t-section.fs --std onshape-std-library-mirror --max-warnings 0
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
written once and verified; there were no further iterations.

| Iteration | Severity | Rule id | Line:col | Message | Disposition |
|---|---|---|---|---|---|
| 1 | — | — | — | `check`: `1 files, 1 ok, 0 failed`; `lint --std`: `0 error(s), 0 warning(s), 0 info` (exit 0) | None needed. |

Distinct messages after the final iteration: none. Final counts: 0 errors, 0 warnings,
0 info, exit code 0 for `check`, `lint`, and strict `lint --max-warnings 0`. The
Standard Library mirror used by the linter reports FeatureScript 2960 while the file
targets 3132.

## OnShape cloud test

**Committed and regenerated.** Run 2026-12-10 against the live cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` |
| Module | **Feature Studio 4** (element `68b4590a0cd98b62816a700c`), committed and byte-identical to `examples/all-examples-3.fs` (sha256 `0dbfe225d17593f7051f75d127acd3cd6c6200d17b1759a9d37f910b78f28d05`) |
| Instance | **Part Studio 11** (element `b0b209655ddff1949ba7962a`), inserted once at default parameters |
| Static analysis | no notices for Feature Studio 4 |
| Result | **`Parts (1)`**, feature present in the tree, no error notices |

No runtime defect was found: this example passed Onshape's static analysis and regenerated on the
first attempt. The file's sha256 is
`d12542b14979218a95a62153c70f509af5e150e75cc30e7939cd790335d2f12c`.

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults).** The file passes `fscript check` and
`fscript lint --std onshape-std-library-mirror --max-warnings 0` with 0 errors, 0 warnings,
0 info, and empty JSON `diagnostics`/`file_errors`/`truncated_files`; Onshape's static analysis
is clean, and the instance in Part Studio 11 regenerates into exactly one part with no error
notices. Boundary values, edited parameters, chamfer behaviour, and visual/geometric inspection
remain unchecked.
