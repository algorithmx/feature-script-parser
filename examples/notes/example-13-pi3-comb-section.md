# Example 13 — Parametric Pi Comb Section (1 Crossbar + 3 Webs)

- **Date:** 2026-12-10
- **File:** `examples/example-13-pi3-comb-section.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Exported feature:** `pi3CombSection`
- **Lines:** 202
- **sha256:** `3eb4b905284beb8ce43dbbbc376af10f94f0ceafef0e1b06a77e222876a6ff0f`
- **Status:** linter-verified; committed to Onshape and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Concept

The cross-section is drawn in the world **XY** plane and every stroke is extruded
vertically along **+Z** from the base plane `z = 0` by its **own** depth. The point
of the example is four independent depths: the crossbar and each of the three webs
can have a different extrusion depth.

- **Crossbar stroke:** wide in X, thin in Y. `x ∈ [-crossbarWidth/2, +crossbarWidth/2]`,
  `y ∈ [0, crossbarThickness]`, `z ∈ [0, crossbarDepth]`.
- **Web strokes (3):** thin in X, long in Y. Web *i* is centred on `x = webX_i`,
  spans `y ∈ [0, webLength]`, and `z ∈ [0, depthWebI]`.
- The webs overlap the crossbar in volume over `y ∈ [0, crossbarThickness]`, so the
  four boxes fuse into one connected comb-shaped body (a capital Pi with a third leg).

### Parameters

| Name | Kind | Default | Bounds (min, default, max) | Notes |
|---|---|---|---|---|
| `crossbarWidth` | Length | 120 mm | 40 mm, 120 mm, 400 mm | Overall X extent of the crossbar |
| `crossbarThickness` | Length | 12 mm | 4 mm, 12 mm, 60 mm | Y thickness of the crossbar |
| `crossbarDepth` | Length | 20 mm | 4 mm, 20 mm, 200 mm | Z extrusion depth of the crossbar |
| `webThickness` | Length | 8 mm | 2 mm, 8 mm, 40 mm | X thickness of every web |
| `webLength` | Length | 60 mm | 10 mm, 60 mm, 300 mm | Y length of every web stroke, from `y = 0` to the free end |
| `webGap` | Length | 24 mm | 2 mm, 24 mm, 150 mm | Clear spacing between adjacent webs |
| `depthWeb1` | Length | 30 mm | 2 mm, 30 mm, 200 mm | Independent Z depth of web 1 (at `-x`) |
| `depthWeb2` | Length | 45 mm | 2 mm, 45 mm, 200 mm | Independent Z depth of web 2 (centred) |
| `depthWeb3` | Length | 25 mm | 2 mm, 25 mm, 200 mm | Independent Z depth of web 3 (at `+x`) |
| `endChamfer` | Length | 1 mm | 0 mm, 1 mm, 10 mm | Equal-offsets chamfer on the free ends; `~0` skips it |

Bounds are `LengthBoundSpec` maps with the range on `(millimeter)` and a round-inch
default. All geometry is built from these quantities with units attached; direction
vectors are unitless.

### Web placement (computed, not hard-coded)

```
webPitch  = webThickness + webGap
totalSpan = 3 * webThickness + 2 * webGap
endMargin = (crossbarWidth - totalSpan) / 2
web1X     = -crossbarWidth/2 + endMargin + webThickness/2
web2X     = web1X + webPitch          // = 0 for the centred layout
web3X     = web2X + webPitch
```

The three webs are evenly spaced across the crossbar with equal end margins; the
middle web lands on `x = 0`. With the defaults: `webPitch = 32 mm`, `endMargin = 24 mm`,
so the webs sit at `x = -32, 0, +32 mm` and the clear gap between neighbours is 24 mm.

### Output geometry and operations

1. `fCuboid` `id + "crossbar"` — the horizontal stroke.
2. `fCuboid` `id + "web1"`, `id + "web2"`, `id + "web3"` — the three vertical strokes,
   each with its own depth.
3. `opChamfer` (only when `endChamfer >= 1e-5 m`), before the union:
   - `id + "chamferCrossbar"` — the 4 edges of each X end face (`x = ±crossbarWidth/2`),
     selected with `qCoincidesWithPlane` against two `X_DIRECTION` planes.
   - `id + "chamferWeb1"`, `id + "chamferWeb2"`, `id + "chamferWeb3"` — the 4 edges of
     each web's top face (`y = webLength`), selected with `qCoincidesWithPlane` against
     a `Y_DIRECTION` plane.
   - `ChamferType.EQUAL_OFFSETS`, `width = endChamfer`.
   - The buried bottom ends (`y = 0`) are not chamfered; they are fused into the crossbar.
4. `opBoolean` `id + "union"` — one **tools-only** `BooleanOperationType.UNION` over the
   four stroke bodies. No `targets` field is supplied.

### Behavior

- **New body (adds material):** the tools-only union creates a new solid body; nothing
  is removed from upstream geometry and no external references are consumed.
- **Feature-pattern aware:** `getRemainderPatternTransform` is called before any
  operation with `qNothing()` as the (empty) reference set, and
  `transformResultIfNecessary(context, id, remainingTransform)` is applied to the final
  result. The feature has no external geometric references, so patterning the custom
  feature transforms the whole comb.
- **Unique hierarchical IDs:** `id + "crossbar"`, `id + "web1"`, `id + "web2"`,
  `id + "web3"`, `id + "chamferCrossbar"`, `id + "chamferWeb1"`, `id + "chamferWeb2"`,
  `id + "chamferWeb3"`, `id + "union"`.
- **Trap avoidance:** no query ever targets `qCreatedBy(id + "union", ...)`; the union
  result is only reached through `transformResultIfNecessary` with the feature id, and
  the union's tools are addressed through their own stroke creator ids.
- **Cleanup:** `fCuboid` creates and deletes its own internal sketch; no temporary
  geometry is left behind.

### Assumptions

- The crossbar sits at `y ∈ [0, crossbarThickness]` with the webs rising from `y = 0`,
  so the comb's base is the plane `y = 0` and the extrusion base is `z = 0`.
- `webLength` is measured from `y = 0` (the crossbar's bottom face) to the web's free end.
- The webs are centred as a group; the end margins are equal.
- The free end of a crossbar stroke is its X end face; the free end of a web stroke is
  its top (`y = webLength`) face.
- No fillets; all other corners are sharp.

### Edge cases handled (regenError naming faulty keys)

- Any of the nine stroke dimensions/depths `<= 0` → error naming all nine keys.
- `endChamfer < 0` → error naming `endChamfer` (the dialog bound already starts at 0).
- `crossbarWidth <= 3*webThickness + 2*webGap` → error naming `crossbarWidth`,
  `webThickness`, `webGap` (the webs must fit with a positive margin).
- `endChamfer >= min(crossbarThickness, crossbarDepth, webThickness, depthWeb1,
  depthWeb2, depthWeb3) / 2` → error naming `endChamfer` and the six dimensions (the
  chamfer wraps all four edges of a free-end face, so it must leave flat material on
  both sides of every such face).
- `endChamfer < 1e-5 m` (including exactly 0) → all chamfer operations are skipped
  cleanly; the union still runs.

## Linter messages

Final commands (run from the repository root):

```
$ ./target/release/fscript check examples/example-13-pi3-comb-section.fs
1 files, 1 ok, 0 failed
EXIT=0
```

```
$ ./target/release/fscript lint examples/example-13-pi3-comb-section.fs --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
EXIT=0
```

Supporting JSON run (confirms `diagnostics`, `file_errors`, and `truncated_files` are
all empty):

```
$ ./target/release/fscript lint examples/example-13-pi3-comb-section.fs --std onshape-std-library-mirror --max-warnings 0 --format json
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

### Distinct messages

No linter diagnostic was emitted at any iteration. `fscript check` reported
`1 files, 1 ok, 0 failed` and `fscript lint --std onshape-std-library-mirror
--max-warnings 0` reported 0 errors / 0 warnings / 0 info, both with exit 0. There were
no messages to fix and none remain.

Iteration history:

- **Iteration 1:** first full draft (240 lines). `fscript check` → `1 files, 1 ok,
  0 failed` (exit 0); `fscript lint --std onshape-std-library-mirror --max-warnings 0`
  → 0 errors, 0 warnings, 0 info (exit 0).
- **Iteration 2:** formatting-only compaction (bounds and precondition tightened) to
  bring the file inside the ~100–220 line target. Final `fscript check` →
  `1 files, 1 ok, 0 failed` (exit 0); final `fscript lint --std
  onshape-std-library-mirror --max-warnings 0` → 0 errors, 0 warnings, 0 info (exit 0);
  final `--format json` run confirmed empty `diagnostics` / `file_errors` /
  `truncated_files`.

## OnShape cloud test

**Committed and regenerated.** Run 2026-12-10 against the live cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` |
| Module | **Feature Studio 4** (element `68b4590a0cd98b62816a700c`), committed and byte-identical to `examples/all-examples-3.fs` (sha256 `0dbfe225d17593f7051f75d127acd3cd6c6200d17b1759a9d37f910b78f28d05`) |
| Instance | **Part Studio 13** (element `a886f6661d30638014315b2d`), inserted once at default parameters |
| Static analysis | no notices for Feature Studio 4 |
| Result | **`Parts (1)`**, feature present in the tree, no error notices |

No runtime defect was found: this example passed Onshape's static analysis and regenerated on the
first attempt. The file's sha256 is
`3eb4b905284beb8ce43dbbbc376af10f94f0ceafef0e1b06a77e222876a6ff0f`.

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults).** The file parses and passes semantic
lint against the Standard Library mirror with zero findings (0 errors / 0 warnings /
0 info, exit 0), and contains no `TODO`/`FIXME`/ellipsis/`println`/`debug`; Onshape's
static analysis is clean, and the instance in Part Studio 13 regenerates into exactly
one part with no error notices. Boundary values, edited parameters, and visual/geometric
inspection remain unchecked.
