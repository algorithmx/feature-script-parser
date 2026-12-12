# Example 06 — Parametric Bolted Flange

- **Date:** 2026-12-10
- **File:** `examples/example-06-bolted-flange.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Exported feature:** `boltedFlange`
- **Status:** linter-verified; committed to Onshape and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

| Name | Kind | Default | Bounds (min, default, max) | Notes |
|---|---|---|---|---|
| `flangeDiameter` | Length | 100 mm | 20 mm, 100 mm, 400 mm | Flange outside diameter |
| `flangeThickness` | Length | 10 mm | 2 mm, 10 mm, 60 mm | Flange disc thickness along Z |
| `hubDiameter` | Length | 60 mm | 10 mm, 60 mm, 300 mm | Coaxial hub diameter |
| `hubLength` | Length | 20 mm | 2 mm, 20 mm, 120 mm | Hub protrusion above the flange face |
| `boreDiameter` | Length | 30 mm | 2 mm, 30 mm, 200 mm | Central through bore |
| `boltCount` | Integer | 6 | 1, 6, 24 | Number of bolt holes |
| `boltCircleDiameter` | Length | 80 mm | 20 mm, 80 mm, 350 mm | Bolt circle diameter |
| `boltHoleDiameter` | Length | 8 mm | 1 mm, 8 mm, 40 mm | Bolt hole diameter |

Bounds are declared as `LengthBoundSpec` / `IntegerBoundSpec` maps with the
`[minimum, default, maximum]` range on `(meter)` (lengths) or `(unitless)`
(count), plus round-number defaults on millimeter and inch. All geometry is built
from these quantities with units attached; direction vectors are unitless.

### Output geometry

- **Flange disc:** radius `flangeDiameter / 2`, from `z = 0` to
  `z = flangeThickness`, axis along `+Z`, bottom face on the XY plane.
- **Hub:** radius `hubDiameter / 2`, from `z = 0` to
  `z = flangeThickness + hubLength`. It overlaps the flange over the flange
  thickness so the union is a robust solid overlap rather than a coincident-face
  merge, and protrudes above the flange by `hubLength`.
- **Fuse:** one `opBoolean` `UNION` whose `tools` are the flange and hub bodies
  and whose `targets` is omitted (the std-library idiom for merging new solids in
  a body-creating feature).
- **Central bore:** one tool cylinder of radius `boreDiameter / 2`, extended past
  both ends (`z = -flangeThickness` to `z = flangeThickness + hubLength +
  flangeThickness`) so the cut is a clean through hole.
- **Bolt holes:** one seed tool cylinder of radius `boltHoleDiameter / 2` centred
  at `(boltCircleDiameter / 2, 0, …)`, spanning `z = -flangeThickness` to
  `z = 2 * flangeThickness`. The remaining `boltCount - 1` holes are produced by
  `opPattern` with rotational transforms
  `rotationAround(line(vector(0, 0, 0) * meter, Z_DIRECTION), (2 * PI * i / boltCount) * radian)`
  for `i = 1 … boltCount - 1`, with instance names `boltHole1 … boltHoleN`.
  `boltCount == 1` skips the pattern and keeps the single seed hole.
- **Cut:** one `opBoolean` `SUBTRACTION` with `targets` = the fused body and
  `tools` = the bore plus every bolt-hole body. `keepTools` is `true` so the
  cleanup step can remove the tools explicitly.
- **Cleanup:** `opDeleteBodies` scoped to the exact tool creation IDs removes the
  bore and bolt-hole tool bodies. `fCylinder` creates and deletes its own
  internal sketch, so no sketch bodies remain. The delivered result is one solid
  body.

### Behavior

- **New body / adds material:** the feature creates a new solid body and does not
  merge with pre-existing Part Studio geometry. Every boolean is scoped to bodies
  created inside the feature, so upstream geometry is untouched.
- **Feature-pattern aware:** `getRemainderPatternTransform` is called before any
  operation with `qNothing()` as the (empty) reference set, and
  `transformResultIfNecessary` is applied to the result. Because the feature has no
  external geometric references, this transforms the whole result when the custom
  feature itself is patterned.

### Assumptions

- The flange axis is `+Z`; the flange bottom face lies on the XY plane.
- The hub is one-sided and sits on the `+Z` face of the flange.
- Bolt holes pass through the flange only; a precondition guarantees they clear
  the hub.
- Bolt holes are plain through bores: no countersink, counterbore, or modeled
  thread.
- The seed hole lies on `+X`; the pattern advances counterclockwise about `+Z`.
- The feature is self-contained: no sketch, face, or body selections are exposed.

### Edge cases handled

- Any non-positive length throws `regenError` naming all length parameter keys.
- `boltCount < 1` throws `regenError` naming `boltCount`.
- `boreDiameter >= hubDiameter` throws `regenError` naming `boreDiameter`,
  `hubDiameter`.
- `hubDiameter >= flangeDiameter` throws `regenError` naming `hubDiameter`,
  `flangeDiameter`.
- `boltHoleDiameter / 2 + BOLT_HOLE_EDGE_MARGIN > boltCircleDiameter / 2` throws
  `regenError` naming `boltHoleDiameter`, `boltCircleDiameter` (holes must fit
  inside the bolt circle radius with margin).
- `boltCircleDiameter / 2 + boltHoleDiameter / 2 + BOLT_HOLE_EDGE_MARGIN >
  flangeDiameter / 2` throws `regenError` naming `boltHoleDiameter`,
  `boltCircleDiameter`, `flangeDiameter` (holes must fit inside the flange OD with
  margin).
- `boltCircleDiameter / 2 - boltHoleDiameter / 2 < hubDiameter / 2` throws
  `regenError` naming `boltHoleDiameter`, `boltCircleDiameter`, `hubDiameter`
  (holes must clear the hub).
- For `boltCount > 1`, adjacent holes must not overlap:
  `boltHoleDiameter + BOLT_HOLE_EDGE_MARGIN > boltCircleDiameter * sin(PI / boltCount)`
  throws `regenError` naming `boltHoleDiameter`, `boltCount`,
  `boltCircleDiameter`.
- `boltCount == 1` produces a single hole with no `opPattern` operation.
- Repeated feature instances use distinct hierarchical IDs (`id + "flange"`,
  `id + "hub"`, `id + "fuse"`, `id + "bore"`, `id + "boltHole0"`,
  `id + "boltHolePattern"`, `id + "cut"`, `id + "deleteTools"`).

## Linter messages

Final commands (run from the repository root):

```
$ ./target/release/fscript check examples/example-06-bolted-flange.fs
1 files, 1 ok, 0 failed
EXIT=0
```

```
$ ./target/release/fscript lint examples/example-06-bolted-flange.fs --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
EXIT=0
```

Supporting JSON run (confirms `diagnostics`, `file_errors`, and
`truncated_files` are empty):

```
$ ./target/release/fscript lint examples/example-06-bolted-flange.fs --std onshape-std-library-mirror --max-warnings 0 --format json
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

Process-hygiene grep (`TODO|FIXME|\.\.\.|println|debug`) over the delivered file:
no matches (grep exit 1). The file is 227 lines.

### Iteration history

No linter diagnostic was produced at any iteration; every run returned
`0 error(s), 0 warning(s), 0 info` with exit code 0. The iterations below record
what changed between runs and the (empty) message set.

- **Iteration 1 (initial file, 287 lines):**
  `./target/release/fscript check examples/example-06-bolted-flange.fs` →
  `1 files, 1 ok, 0 failed`, `EXIT=0`.
  `./target/release/fscript lint examples/example-06-bolted-flange.fs --std onshape-std-library-mirror --max-warnings 0` →
  `0 error(s), 0 warning(s), 0 info`, `EXIT=0`.
  Distinct messages: none. The file was longer than the ~80–200 line target, so
  it was compacted; no code-semantic change was required.
- **Iteration 2 (bounds declarations compacted to the three-entry
  `LengthBoundSpec` house style, 266 lines):** `check` → `1 files, 1 ok, 0 failed`
  (`EXIT=0`); `lint --std … --max-warnings 0` → `0 error(s), 0 warning(s), 0 info`
  (`EXIT=0`). Distinct messages: none.
- **Iteration 3 (combined the seven trivial length-positivity guards into one
  `regenError` that names all length keys, and trimmed comments; 227 lines):**
  `check` → `1 files, 1 ok, 0 failed` (`EXIT=0`); `lint --std … --max-warnings 0` →
  `0 error(s), 0 warning(s), 0 info` (`EXIT=0`). Distinct messages: none.
- **Final JSON confirmation:** `lint --std … --max-warnings 0 --format json` →
  `diagnostics: []`, `file_errors: []`, `truncated_files: []`, summary all zero,
  `EXIT=0`.

**Remaining findings:** none. The delivered file has 0 errors, 0 warnings, and 0
info diagnostics under `fscript lint --std onshape-std-library-mirror
--max-warnings 0`.

## OnShape cloud test

**Committed and regenerated.** Run 2026-12-10 against the live cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` |
| Module | **Feature Studio 3** (element `e4fac1fb2b70ac7bb6abc417`), committed and byte-identical to `examples/all-examples-2.fs` (sha256 `e9d82fa8e00e3cd65b4b0884712f1618aae8a479960dc2d3189eabe71d71011`) |
| Instance | **Part Studio 6** (element `d958130f246790dc5f981b88`), inserted once at default parameters |
| Static analysis | no notices for Feature Studio 3 |
| Result | **`Parts (1)`**, feature present in the tree, no error notices |

**Runtime finding and fix.** The first insertion gave `Parts (0)` and the dialog's confirm button
stayed disabled. The Part Studio monitor reported `@opBoolean: CANNOT_RESOLVE_ENTITIES`: the bolt
cut targeted `qCreatedBy(id + "fuse")`, but a tools-only `UNION` keeps the identity of the tool
that appears first in its query (`geomOperations.fs`), so the merged body is still the flange's,
not one created by the fuse id. Retargeting the cut to `qCreatedBy(flangeId, EntityType.BODY)`
fixed it; the instance then regenerated into one part. The file's sha256 is now
`8df79f448f60b0c751f18deb429c0e85201d97a8e6cb36c0a0e514b5baba5878`.

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults), after one runtime defect was found and
fixed.** The file passes `fscript check` and `fscript lint --std onshape-std-library-mirror
--max-warnings 0` with zero findings, and Onshape's static analysis is clean. Inserted into Part
Studio 6 it first failed with `@opBoolean: CANNOT_RESOLVE_ENTITIES` (see above); after the fix it
regenerates into exactly one part with no error notices. Boundary values, edited parameters, and
visual/geometric inspection remain unchecked.
