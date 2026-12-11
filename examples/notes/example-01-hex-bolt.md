# Example 01 — Parametric Hex-Head Bolt

- **Date:** 2026-12-10
- **File:** `examples/example-01-hex-bolt.fs`
- **FeatureScript version:** 3132 (header `FeatureScript 3132;`, import `onshape/std/common.fs` version `3132.0`)
- **Status:** linter-verified; Onshape static analysis clean and regenerated in a Part Studio (level 4). Nominal defaults only.

## Modeling contract

### Parameters

| Name | Default | Unit | Bounds (min / default / max) |
|---|---|---|---|
| `shankDiameter` | 8 mm | Length | 1 mm / 8 mm / 50 mm |
| `shankLength` | 25 mm | Length | 1 mm / 25 mm / 200 mm |
| `headSizeAcrossFlats` | 13 mm | Length | 3 mm / 13 mm / 100 mm |
| `headHeight` | 6 mm | Length | 1 mm / 6 mm / 50 mm |
| `headChamfer` | 1 mm | Length | 0.2 mm / 1 mm / 10 mm |

Bounds are custom `LengthBoundSpec` constants. The first entry (`meter`) carries the
`[min, default, max]` range; the `millimeter` and `inch` entries override only the dialog
default for those units.

### Output geometry

One new solid body, axis on world Z, base at the world origin:

- Cylindrical shank: radius `shankDiameter / 2`, from `z = 0` to `z = shankLength`.
- Regular hexagonal prism head: across-flats `headSizeAcrossFlats` (circumradius
  `headSizeAcrossFlats / sqrt(3)`), from `z = shankLength` to `z = shankLength + headHeight`.
- A 45° equal-offset chamfer of width `headChamfer` on the six outer top edges of the head
  (the edges lying in the head's top plane).

Total height is `shankLength + headHeight`.

### New / add / remove behavior

New body (adds material). The shank and head are created inside the feature and merged with
`opBoolean` `UNION`; no target body is selected and no material is removed.

### Assumptions

- Bolt axis is world Z; the shank base sits on the world origin.
- Hexagon rotation about Z is set by the sketch plane's arbitrary x-axis; it is consistent
  within a regeneration but not pinned to a global direction.
- The head sits directly on the shank (no washer face, no junction fillet).
- The shank is a plain cylinder: no thread, rollform, or tolerance model.
- The chamfer is an equal-offset (45° on the 90° top edge) chamfer.

### Edge cases handled

- All lengths must be greater than zero (defensive `regenError`; the dialog bounds are also
  strictly positive).
- `headSizeAcrossFlats` must exceed `shankDiameter`, so the hexagon's inscribed circle
  contains the shank cross-section.
- `headChamfer` must be less than half the head height and less than half the across-flats
  size, so the chamfer stays clear of the head's mid-height and of the hexagon center.
- The head sketch body is deleted after the extrude so no wire body is left behind.
- Chamfer selection is restricted to edges coincident with the head's top plane, so only the
  six outer top edges are chamfered.

## Linter messages

Final commands (run from the repository root):

```text
$ ./target/release/fscript check examples/example-01-hex-bolt.fs
1 files, 1 ok, 0 failed
EXIT_CODE=0
```

```text
$ ./target/release/fscript lint examples/example-01-hex-bolt.fs --std onshape-std-library-mirror
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
EXIT_CODE=0
```

Supplementary strict and JSON gates (same file, same std):

```text
$ ./target/release/fscript lint examples/example-01-hex-bolt.fs --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
EXIT_CODE=0
```

```text
$ ./target/release/fscript lint examples/example-01-hex-bolt.fs --std onshape-std-library-mirror --format json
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
EXIT_CODE=0
```

### Message history

- **Iteration 1** (initial file): `fscript check` and `fscript lint --std` both reported
  **no diagnostics** (0 errors, 0 warnings, 0 info). No message was seen, so none was fixed
  and none remains.

Process-hygiene check: `grep -nE "TODO|FIXME|\.\.\.|debug|println|startTimer|printTimer"`
returns no matches. The file is 142 lines.

## OnShape cloud test

**Result: PASS — Onshape static analysis reported zero notices.** Run 2026-12-10 against the live
cloud service.

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` (Feature Studio element `b74348fe8f9f7332da84bef5`) |
| Onshape parser version | 3132 (matches the file header) |
| Method | `tools/onshape/driver.mjs` via the ZCode in-app browser; the exact file bytes were placed in the studio's **uncommitted** Ace buffer, Onshape recompiled them, and the notices panel was read from the DOM |
| File sha256 | `c78eedd34af780a79522fe533636a7d51f352f1cbe5a6ed63cea33c1bd5e1f0e` |
| Lines | 143 |
| Completion | `settled` (the compile transaction's final frame pair was observed); `bufEqual: true`; ~2703 ms |
| Notices | **none** — zero errors, warnings, or infos |
| Capture | `runs/onshape/captures/examples-2026-12-10.json`, record `ex01` |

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
- This example was inserted once, at default parameters, into **Part Studio 1**
  (element `5c4827037dfdd49592efe95a`).
- **Result: `Parts (1)`, the feature appears in the tree, and no error notices are shown.**

## Verification status

**Level 4 — Regenerated in Onshape (nominal defaults).** The file passes `fscript check` and
`fscript lint --std onshape-std-library-mirror` with zero findings; Onshape's parser/semantic
analysis of the exact bytes produced no notices; and the feature was inserted into Part Studio 1,
where it regenerated into exactly one part with no error notices. Boundary values, edited
parameters, and visual/geometric inspection are still unchecked.
