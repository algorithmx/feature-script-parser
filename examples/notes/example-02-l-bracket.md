# Example 02 — Parametric L-Bracket with Mounting Holes

- **Date:** 2026-12-10
- **File:** `/home/dabajabaza/Documents/Workspace/feature-script-parser/examples/example-02-l-bracket.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Status:** linter-verified; Onshape static analysis clean and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

All parameters are lengths. Bounds are `LengthBoundSpec` constants; the first unit entry is
`[minimum, default, maximum]` and the `(inch)` entry is the default for inch-based users.

| Parameter             | Default | Bounds (mm)   | Meaning                                                        |
|-----------------------|---------|---------------|----------------------------------------------------------------|
| `horizontalLegLength` | 100 mm  | 20 – 500      | Length of the horizontal leg along +X.                         |
| `verticalLegLength`   | 80 mm   | 20 – 500      | Length of the vertical leg along +Y.                           |
| `legWidth`            | 25 mm   | 5 – 200       | Extrusion depth along +Z (the bracket's width).                |
| `thickness`           | 12 mm   | 2 – 50        | In-plane width of each leg (the angle's material thickness).   |
| `holeDiameter`        | 5 mm    | 1 – 30        | Diameter of the four mounting holes.                           |
| `holeEdgeInset`       | 3 mm    | 0.5 – 20      | Minimum margin from a hole edge to the nearest leg edge.       |
| `innerFilletRadius`   | 5 mm    | 0.5 – 25      | Radius of the fillet at the reentrant (inner) corner.          |

All bounds have a positive minimum, so every length is strictly greater than zero.

### Output geometry

A single new solid body:

1. An L-shaped profile is drawn in the world XY plane with vertices
   `(0,0)`, `(H,0)`, `(H,T)`, `(T,T)`, `(T,V)`, `(0,V)`, closed, where `H` is
   `horizontalLegLength`, `V` is `verticalLegLength`, and `T` is `thickness`.
2. The profile is extruded along `Z_DIRECTION` by `legWidth` (blind).
3. The reentrant vertical edge at `(T,T)` is filleted with `innerFilletRadius`.
4. All convex vertical (Z-parallel) edges are filleted with a derived
   `outerFilletRadius = min(innerFilletRadius / 2, thickness / 2, holeEdgeInset / 2)`.
5. Four through-holes are subtracted: two across the horizontal leg (axes along Y,
   centered at `y = T/2`) and two across the vertical leg (axes along X, centered at
   `x = T/2`), all at `z = legWidth / 2`.
   - Near-hole center along a leg: `T + innerFilletRadius + holeEdgeInset + holeDiameter / 2`.
   - Far-hole center along a leg: `legLength - holeEdgeInset - holeDiameter / 2`.

### New / add / remove behavior

- **New body:** the feature only adds material. It does not merge with, or subtract from,
  pre-existing context geometry.
- The four hole tools are `fCylinder` subfeatures that are subtracted from the newly created
  bracket body in one `opBoolean` (`BooleanOperationType.SUBTRACTION`). The tools are consumed
  by the boolean; no intermediate sketch or tool body is left behind. The profile sketch body is
  deleted with `opDeleteBodies` scoped to `qCreatedBy(profileSketchId, EntityType.BODY)`.

### Assumptions

- The L profile lies in the world XY plane and is extruded along +Z; `legWidth` is the
  extrusion depth and `thickness` is the in-plane leg width.
- Holes are drilled across the in-plane thickness (horizontal holes along Y, vertical holes
  along X), not along the extrusion direction.
- The inner fillet runs the full extrusion depth along the reentrant vertical edge.
- The outer vertical fillets are always applied, but their radius is derived to stay small
  (at most half the inner radius, half the thickness, and half the hole edge inset), which also
  guarantees they clear the hole insets.
- The feature is intended for a clean Part Studio. It does not claim feature-pattern support.

### Edge cases handled

- `horizontalLegLength <= thickness` or `verticalLegLength <= thickness` → `regenError`.
- `holeDiameter + 2 * holeEdgeInset > thickness` (hole does not fit across the leg) → `regenError`.
- `innerFilletRadius` too large for the legs → `regenError`.
- `2 * holeDiameter + 2 * holeEdgeInset + innerFilletRadius` exceeding the free length of either
  leg (holes do not fit between the inner fillet and the free end) → `regenError`.
- Every `regenError` names the responsible definition keys.
- Hole positions are derived so the near hole clears the inner fillet by construction, and the
  outer fillet radius is capped at half the hole edge inset so it cannot reach the far hole.

## Linter messages

Final commands (run from the repository root), verbatim, including stderr:

```text
$ ./target/release/fscript check examples/example-02-l-bracket.fs
1 files, 1 ok, 0 failed
EXIT=0
```

```text
$ ./target/release/fscript lint examples/example-02-l-bracket.fs --std onshape-std-library-mirror --max-warnings 0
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
| 1 (initial write) | — | — | — | No diagnostics. `check`: 0 failed; `lint`: 0 error, 0 warning, 0 info. | Nothing to fix. |
| 2 (outer fillet radius refined to `min([innerFilletRadius / 2, thickness / 2, holeEdgeInset / 2])`) | — | — | — | No diagnostics. `check`: 0 failed; `lint`: 0 error, 0 warning, 0 info. | Nothing to fix. |

No message remains.

### Linter sensitivity probe (scratch file, not the deliverable)

To confirm the clean result was not vacuous, a throwaway file at `/tmp/fslint-probe.fs` (outside
the repository, not part of the deliverable) deliberately called an undefined symbol. The linter
reported:

```text
/tmp/fslint-probe.fs:12:19: warning[unknown-identifier]: Function totallyMadeUpSymbol with 2 argument(s) not found
          const x = totallyMadeUpSymbol(context, definition.len);
                    ^^^^^^^^^^^^^^^^^^^
  = https://cad.onshape.com/FsDoc/variables.html (Statement blocks); https://cad.onshape.com/FsDoc/imports.html (doc-derived)
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 1 warning(s), 0 info
EXIT=0
```

This confirms the `--std` run resolves Standard Library symbols and reports unknown identifiers.
The probe file is not part of the deliverable and is not referenced by it.

## OnShape cloud test

**Result: PASS — Onshape static analysis reported zero notices.** Run 2026-12-10 against the live
cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` (Feature Studio element `b74348fe8f9f7332da84bef5`) |
| Onshape parser version | 3132 (matches the file header) |
| Method | `tools/onshape/driver.mjs` via the ZCode in-app browser; the exact file bytes were placed in the studio's **uncommitted** Ace buffer, Onshape recompiled them, and the notices panel was read from the DOM |
| File sha256 | `352bdc3dbcfd716dc056479e35c6e353179ec59823cd82cd195c4e5e9fab5a79` |
| Lines | 200 |
| Completion | `settled` (the compile transaction's final frame pair was observed); `bufEqual: true`; ~2705 ms |
| Notices | **none** — zero errors, warnings, or infos |
| Capture | `runs/onshape/captures/examples-2026-12-10.json`, record `ex02` |

Notes:

- No commit was made and nothing outside the uncommitted buffer was written. Afterwards the buffer
  was restored to the committed source and verified byte-for-byte equal (2842 bytes).
- Onshape's notices panel shows a `Feature Studio 1` group only when at least one notice exists; in
  this run it listed only `Monitor → Part Studio 1`, i.e. an empty FeatureScript notice set.
- A deliberately broken control source run through the same path in the same session did produce a
  populated `Feature Studio 1` group with error notices (`missing TOP_SEMI at 'function'`, etc.),
  proving the clean result is not a silent read failure.

### Cloud persistence and runtime regeneration (2026-12-10)

All five features were committed to the cloud so they can be inspected as geometry:

- **Feature Studio 2** (element `b4faf8eb95dc713de6d3174b`) holds all five features in one module,
  committed and byte-identical to `examples/all-examples.fs`
  (sha256 `9b540321e2746df04500fdaa15db24f7902359de64fede1756d416296dddf98a`).
- This example was inserted once, at default parameters, into **Part Studio 2**
  (element `64dfd0171711e14f2301632a`).
- **Result: `Parts (1)`, the feature appears in the tree, and no error notices are shown.**

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults).** The file passes `fscript check` and
`fscript lint --std onshape-std-library-mirror --max-warnings 0` with zero errors, zero warnings,
and zero info findings; Onshape's parser/semantic analysis of the exact bytes produced no notices;
and the feature was inserted into Part Studio 2, where it regenerated into exactly one part with no
error notices. Boundary values, edited parameters, and visual/geometric inspection are still
unchecked.
