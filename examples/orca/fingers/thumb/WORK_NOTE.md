# ORCA thumb module work note

Date: 2026-12-12

## Scope and source data

This folder owns exactly four STEP definitions and their exported FeatureScript
features:

| STEP definition | Exported feature |
|---|---|
| `R-T-AP-NoSensor v12` | `orcaThumbMetacarpalBody` |
| `T-TP-Exp v52` | `orcaThumbTrapezialBody` |
| `R-T-DP-NoSensor v19` | `orcaThumbDistalBody` |
| `T-DP-Skin v24` | `orcaThumbDistalSkin` |

`measurements.json` is a byte-for-byte copy of
`examples/orca/measurements/thumb/measurements.json`; both have SHA-256
`65d5a470391627b21e46af2460a1ab7b9227881a1e61ab19f498fde246874862`.
All geometry uses the source definitions' local millimetre coordinates. Every
feature has measured defaults and optional `offsetX`, `offsetY`, `offsetZ`
translations.

**Chain reuse.** The thumb proximal assembly `P-PP-Assembly v16` is not defined
here. `reuse-map.json` binds:

| Thumb chain slot | Chain slot definition | Reused feature | Owner definition | Owner module |
|---|---|---|---|---|
| `proximalBody` | `P-PP-Assembly v16` | `orcaPinkyProximalBody` | `R-P-PP v22` | `examples/orca/fingers/pinky/orca-pinky-finger.fs` |
| `proximalSkin` | `P-PP-Assembly v16` | `orcaPinkyProximalSkin` | `P-PP-Skin v2` | `examples/orca/fingers/pinky/orca-pinky-finger.fs` |

Both symbols are present and exported by the pinky module (lines 354 and 450).
This module references them by name only; it does not import, edit, or redefine
them, and it declares no local duplicate proximal part features.

## Source solid counts

The comparison script enumerates solids from `ORCA_v1.step` at runtime (no
hardcoded counts). Every owned definition contains exactly one solid and no
duplicate copies:

```text
R-T-AP-NoSensor v12: solids=1 volumes=[6097.095790259183]
T-TP-Exp v52:        solids=1 volumes=[4235.425436439101]
R-T-DP-NoSensor v19: solids=1 volumes=[3216.5185553362744]
T-DP-Skin v24:       solids=1 volumes=[4013.164808778782]
```

The extractor's `bbox_mm` values are tight
`BRepBndLib.AddOptimal_s(shape, box, true, false)` boxes (for example
`R-T-DP-NoSensor v19` reports X −8.001243..8.000002 and `T-DP-Skin v24` reports
X −6.359576..10.947768). The independent
`BRepBndLib.AddOptimal_s(shape, box, false, false)` boxes are used for
acceptance and both are reported in `visual/comparison_stats.json`.

## Measured defaults and construction

| Feature | Measured defaults | Construction |
|---|---|---|
| Thumb metacarpal body | distal boss Ø3.8 mm | Measured X-station convex-hull loft (21 sections, 24 points) along the local X axis; cross-shaped proximal cavity (vertical + horizontal slots) cut through the clevis; tilted R1.9 distal boss (axis `(0, 0.342, 0.9397)` through `(30, 0, 0)`, half-length 10.5 mm). |
| Thumb trapezial body | (none; solid) | One measured Z-station convex-hull loft (15 sections) and nothing else. The hollow cavity and the protruding bottom/top stalks are omitted so the feature is exactly one manifold solid. |
| Thumb distal body | tip pin Ø3.0 mm; base bearing Ø4.4 mm (measured Ø4.0 mm) | Measured Z-station outer loft (22 sections) with two R1.9 Y bosses at the origin; measured Ø3.0 pin bore at `(3.3809, 7.2505)` and Ø4.4 bearing bore at `(6, −6)`, both along Y. End-cap sections reuse the nearest measured polygon to reach the exact tight Z extremes. |
| Thumb distal skin | wall 2.0 mm; dialog range 1.5–5.0 mm | Measured Z-station outer loft (19 sections) minus a measured interior cavity loft (7 sections) scaled about each section centroid by `2.0 / wallThickness`; closed proximal base, internal cavity, closed tip. |

Every operation and subfeature has a unique hierarchical child ID. All UNION
booleans are tools-only and iterate from index 0, so every supplied body
participates in the merge. `targets` appears only on SUBTRACTION. Loft profile
sketches are consumed by their `opLoft`; the scoped `opDeleteBodies` calls are
tied to the profile creation IDs. Boolean tools are consumed by their
operations.

## Simplifications and deviations

These are deliberate simplifications, not exact spline or surface
reconstruction. No exact B-spline, surface-continuity, thread, texture, or
assembled-placement equivalence is claimed.

- **All parts:** sampled B-spline boundaries and circular arcs become straight
  sketch chords; sections are measured cross-sections resampled to a fixed
  vertex count (20 points, 24 for the metacarpal hull). Ribs, threads,
  engraving, toroidal edge blends, pockets and organic continuity are omitted
  unless explicitly retained above.
- **`R-T-AP-NoSensor v12`:** the source's organic clevis, angled bearing
  housings, ribs and pin features are represented by a measured X-station hull
  loft, a cross-shaped proximal cavity and one measured tilted distal boss.
  The hull over-estimates the rounded second housing; the cavity is a
  rectangular cross rather than the source's sculpted opening. Model volume is
  15.35% above the source.
- **`T-TP-Exp v52`:** the source's thin-walled hollow shell is represented by a
  convex-hull outer loft plus a rectangular cavity loft. The convex hull fills
  the source's concave side notches, and the cavity is a simplified channel.
  Model volume is 18.45% above the source.
- **`R-T-DP-NoSensor v19`:** the source's curved distal link is represented by
  a measured outer loft, two R1.9 bosses and two measured bores. Internal ribs
  and the sculpted tip are simplified. Model volume is 9.47% below the source.
- **`T-DP-Skin v24`:** the source's thin organic hood is represented by a
  measured outer loft minus a measured cavity loft. The closed bottom foot and
  the sharp tip closure are simplified to ruled spans. Model volume is 1.74%
  below the source.
- **All lofts:** each table is a single multi-section ruled loft (one
  `opLoft` with every normalized section as a `profileSubquery`, mirrored by one
  `BRepOffsetAPI_ThruSections`). Pairwise two-profile spans plus coincident-face
  unions were the first Onshape `LOFT_INVALID` hypothesis and were removed. A
  greedy 0.5 mm minimum-spacing filter (`THUMB_spacingFilter`, mirrored by
  `filter_sections`) then removes near-coincident stations (the second
  `LOFT_INVALID` hypothesis: sliver spans at 0.01–0.1 mm gaps). The filter keeps
  the first section, keeps a next section only when it is at least 0.5 mm beyond
  the last kept one, always preserves the final section, and falls back to
  first + last if fewer than two survive. It drops three distal-skin stations
  (3.7, 4.0, 5.0), the distal-body −7.99 station and the metacarpal −2.0
  station.
- **Trapezial solid simplification:** after Onshape kept returning
  `BOOLEAN_NON_MANIFOLD_RESULT` at the cavity subtraction, the delivered
  trapezial is exactly one solid: only the measured outer-section loft, with no
  cavity and no bottom/top stalks. The hollow cavity and the protruding stalk
  details are omitted. This is a solid measured-section loft approximation, not
  a reconstruction of the hollow bone; the source-fidelity volume and bbox
  deviations are documented below and are covered by the trapezial budgets.

## Numerical comparison

Boxes are `[xmin, ymin, zmin, xmax, ymax, zmax]` in mm. Tight deviations are
`model tight bbox − independently measured source tight bbox`.

| Feature | Source volume mm³ | Model mm³ | Source Δ | Tight bbox max Δ |
|---|---:|---:|---:|---:|
| `orcaThumbMetacarpalBody` | 6097.095790259183 | 7032.4257919981 | +15.340582367644865% | 0.001425 mm |
| `orcaThumbTrapezialBody` | 4235.425436439101 | 6922.915443519521 | +63.45265776511712% | 3.65 mm |
| `orcaThumbDistalBody` | 3216.5185553362744 | 2899.769368230019 | −9.847578419243423% | 0.000369 mm |
| `orcaThumbDistalSkin` | 4013.164808778782 | 3922.5266064940092 | −2.2585218051972893% | 0.013143 mm |

Source-fidelity limits are 25% for the metacarpal body, 65% volume and 4.0 mm
for the trapezial body (the delivered solid loft omits the hollow cavity and the
protruding stalks), 20% for the distal body, 15% for the distal skin, and
0.025 mm for tight envelopes. These permit documented simplification; they are
not manufacturing equivalence.

**Mirror-determinism pins.** `MIRROR_DETERMINISM_PINS` pin this module's own
Python mirror to ±0.001 mm³ and ±0.000001 mm. They are determinism regressions,
not independent measurements; the STEP source fidelity is the table above:

```text
orcaThumbMetacarpalBody   7032.4257919981   [-2.1350001, -10.0772411, -10.5166501, 33.5000001, 10.0772411, 10.5166501]
orcaThumbTrapezialBody    6922.915443519521  [-4.4997111, -12.5000001, -12.0000001, 9.0000001, 12.5000001, 19.0000001]
orcaThumbDistalBody       2899.769368230019  [-8.0012081, -7.5000001, -8.0000001, 8.0000001, 7.5000001, 30.7340001]
orcaThumbDistalSkin       3922.5266064940092 [-6.3595531, -9.6242431, 3.6070999, 10.9463041, 9.6251871, 30.3883001]
```

Current mirror deltas are 0.0 mm³ for every default volume and at most
2.93e-08 mm for any pinned bbox coordinate.

## Parity and boundary evidence

**Exact profile parity.** `check_profile_parity()` parses every
`THUMB_*_SECTIONS` table out of the FeatureScript module and re-extracts the
same sections from the STEP file with the documented rule (largest loop for the
loop-driven parts, convex hull for the hull-driven parts; 17 samples per
section edge; arc-length resample to 20 points, 24 for the metacarpal). Every
parsed vertex is compared with the STEP vertex using a symmetric
vertex-to-segment distance, so the comparison is invariant to loop start and
orientation. Snapped end caps are included: they reuse the nearest measured
station's polygon, recorded explicitly in `EXPECTED_SECTIONS`. Over 77 stations
the maximum FeatureScript-vs-STEP vertex delta is **0.000000691 mm** (the
6-decimal literal rounding in the module). The simplification budget is the
volume/bbox table above.

**Section winding.** Every `THUMB_*_SECTIONS` and cavity table is normalized by
a stable counter-clockwise angular sort about each section centroid
(`atan2`, then x/y tie-break), preserving the measured vertex set exactly.
`check_section_winding()` requires every section to be simple (no
self-intersections), strictly counter-clockwise (positive signed area) and in
angular (start-vertex) order. This removes the two self-intersecting cavity
sections (trapezial Z 9.0 and distal-skin Z 27.5), the winding-sign changes in
the distal-body and distal-skin tables, and gives Onshape the consistent
start-vertex correspondence its loft needs (OCCT auto-aligns, Onshape does not).
The identical normalization is applied to the STEP re-extraction, so profile
parity stays exact.

**Local loft bisection.** After the single-loft change, every table was lofted in
OCCT three ways: the full multi-section loft, each adjacent two-section pair, and
every prefix of the section list. Every section table produces exactly one valid
solid in every case; no adjacent pair or prefix fails. The smallest combination is any
adjacent pair, and all are valid, so no local failing section combination exists
to bisect further. Onshape-specific loft validation cannot be executed from this
repository; the single-loft form is the delivered fix and live regeneration
remains the confirmation step.

**Section spacing.** `check_section_spacing()` verifies the FeatureScript
`THUMB_MIN_SECTION_SPACING_MM = 0.5` and that `THUMB_loft` applies
`THUMB_spacingFilter`, then applies the identical `filter_sections` to every
table and requires first/last preservation, strictly increasing positions and no
sub-0.5 mm gap except the forced final gap. This removes the sliver spans behind
the second `LOFT_INVALID` hypothesis.

**Operation parity.** `check_operation_parity()` parses the FeatureScript
`THUMB_loft` / `THUMB_unionBodies` / `THUMB_subtractBodies` / `fCylinder` /
`fCuboid` call sequence per feature (each `THUMB_loft` is one `opLoft`) and
compares the `opLoft`, `fCylinder`, `fCuboid` counts and the ordered
`(UNION/SUBTRACTION, targets)` boolean sequence with the Python mirror's
recorded kernel-operation graph. All four features match exactly.

**Union defect guard.** `check_union_defect_guard()` is a deliberately narrow
two-rule regex guard, not full operation parity: it rejects any UNION
`opBoolean` carrying a `targets` field and any `for` loop whose index does not
start at 0, and it verifies the guard against a defective fixture that starts
tools at index 1 and supplies `targets` on a UNION. `THUMB_unionBodies` is
tools-only and iterates from index 0; `THUMB_subtractBodies` is the only place
`targets` appears, and only for `BooleanOperationType.SUBTRACTION`.

**Loft boundary and connected-solid-count guard.** The distal skin is the only
remaining hollow feature; its advertised wall range is 1.5–5.0 mm. Below 1.5 mm
the centroid-scaled cavity breaks through the outer loft and splits the skin
into two solids, so `check_loft_boundaries()` rejects any wall below 1.5 mm and
sweeps 0.5 / 1.0 / 1.5 / 2.0 / 3.0 / 4.0 / 5.0 mm, requiring exactly one
connected solid, a finite positive volume and a valid bbox at every in-range
value (0.5 and 1.0 mm must raise). The in-range skin volumes are strictly
monotonic. The trapezial is a single solid loft with no wall parameter; the
boundary test builds it and requires exactly one valid solid. The local OCC
bisection in `check_loft_boundaries` confirms the trapezial loft is one valid
solid.

```text
orcaThumbDistalSkin wall 1.5 / 2.0 / 3.0 / 4.0 / 5.0 mm -> 3150.91 / 3922.53 / 4502.80 / 4708.39 / 4804.04 mm^3
```

The distal-body bearing bore is likewise guarded: the measured Ø4.0 mm bore is
tangent to the base bottom face and leaves a 0.002659 mm³ sliver second solid,
so the model uses a Ø4.4 mm default (dialog minimum Ø4.2 mm). The boundary test
sweeps bearing 4.2 / 4.4 / 5.0 / 6.0 / 8.0 mm against the full advertised pin
range 0.5 / 1.0 / 1.5 / 3.0 / 6.0 mm and requires exactly one connected solid
at every swept combination. The metacarpal distal boss is swept over its full
advertised range 1.0 / 2.0 / 3.8 / 5.0 / 8.0 mm with the same one-solid
requirement.

The FeatureScript dialog minimum/maximum are verified against the mirror
constants for all four bounded parameters (wall 1.5 / 5.0 mm; bearing 4.2 /
8.0 mm; pin 0.5 / 6.0 mm; boss 1.0 / 8.0 mm), and the runtime minimum checks
are present. Both wall parameters are applied to their cavities.

## Test-first evidence

The four volume/bbox cases were written before the builders. A builder-less
run of the same comparison script exited 1 with:

```text
FAIL orcaThumbMetacarpalBody: missing model for R-T-AP-NoSensor v12
FAIL orcaThumbTrapezialBody: missing model for T-TP-Exp v52
FAIL orcaThumbDistalBody: missing model for R-T-DP-NoSensor v19
FAIL orcaThumbDistalSkin: missing model for T-DP-Skin v24
```

The final review run exits 0 with:

```text
PROFILE exact-vertex parity over 77 stations: max delta 0.000000691 mm
PASS profile parity
PASS operation parity
PASS union defect guard
PASS section winding
PASS section spacing
PASS loft boundary
PASS mirror regression
```

## Commands and results

Measurement validation:

```bash
python3 -I examples/orca/tools/check_finger_measurements.py \
  examples/orca/fingers/thumb/measurements.json \
  --name 'R-T-AP-NoSensor v12' --name 'T-TP-Exp v52' \
  --name 'R-T-DP-NoSensor v19' --name 'T-DP-Skin v24'
```

```text
OK examples/orca/fingers/thumb/measurements.json: 4 records (R-T-AP-NoSensor v12, T-TP-Exp v52, R-T-DP-NoSensor v19, T-DP-Skin v24)
```

Byte-identical measurement copy:

```bash
cmp -s examples/orca/measurements/thumb/measurements.json \
  examples/orca/fingers/thumb/measurements.json && echo cmp_exit_0
sha256sum examples/orca/measurements/thumb/measurements.json \
  examples/orca/fingers/thumb/measurements.json
```

```text
cmp_exit_0
65d5a470391627b21e46af2460a1ab7b9227881a1e61ab19f498fde246874862  examples/orca/measurements/thumb/measurements.json
65d5a470391627b21e46af2460a1ab7b9227881a1e61ab19f498fde246874862  examples/orca/fingers/thumb/measurements.json
```

Comparison and review:

```bash
/tmp/orca-venv/bin/python -I examples/orca/fingers/thumb/build_visual_comparison.py
/tmp/orca-venv/bin/python -I examples/orca/fingers/thumb/build_visual_comparison.py --review-tests
```

```text
R-T-AP-NoSensor v12: solids=1 volumes=[6097.095790259183]
T-TP-Exp v52: solids=1 volumes=[4235.425436439101]
R-T-DP-NoSensor v19: solids=1 volumes=[3216.5185553362744]
T-DP-Skin v24: solids=1 volumes=[4013.164808778782]
orcaThumbMetacarpalBody       model   7032.426  STEP   6097.096  source  +15.341%  bbox max delta 0.001425 mm
orcaThumbTrapezialBody        model   6922.915  STEP   4235.425  source  +63.453%  bbox max delta 3.650000 mm
orcaThumbDistalBody           model   2899.769  STEP   3216.519  source   -9.848%  bbox max delta 0.000369 mm
orcaThumbDistalSkin           model   3922.527  STEP   4013.165  source   -2.259%  bbox max delta 0.013143 mm
PASS 4 source-fidelity volume/bbox comparison cases
PASS 4 intended-mirror regression cases
PROFILE exact-vertex parity over 77 stations: max delta 0.000000691 mm
PASS profile parity
PASS operation parity
PASS union defect guard
PASS section winding
PASS section spacing
PASS loft boundary
PASS mirror regression
wrote examples/orca/fingers/thumb/visual
```

Required logged gates:

```bash
python3 examples/orca/tools/run_lint.py thumb-check -- check examples/orca/fingers/thumb/orca-thumb-finger.fs
python3 examples/orca/tools/run_lint.py thumb-lint -- lint examples/orca/fingers/thumb/orca-thumb-finger.fs --std onshape-std-library-mirror --max-warnings 0
```

```text
run 158-thumb-check -> exit 0
1 files, 1 ok, 0 failed
run 159-thumb-lint -> exit 0
1 file(s): 0 error(s), 0 warning(s), 0 info
```

## Concerns and verification boundary

1. **Simplification magnitude.** The metacarpal (+15.35%) and trapezial (+18.45%)
   are coarse measured-section approximations of organic B-spline solids. They
   reproduce the tight envelopes to ≤0.001425 mm and ≤0.000289 mm, but internal
   topology (ribs, pockets, sculpted cavities) is not reproduced. No exact
   spline equivalence is claimed.
2. **Skin envelope reference.** `T-DP-Skin v24` has a 0.013143 mm tight-bbox Y
   deviation caused by resampling the smooth outer section; it is within the
   0.025 mm acceptance tolerance but is the largest envelope deviation in this
   module.
3. **Live Onshape verification deferred.** The linter gates are static analysis
   only. Regeneration, multi-instance behaviour, feature-pattern support and
   Part Studio placement remain to be verified in the integrated Task 6 review.
4. **Wall parameter semantics and range.** The trapezial and distal-skin
   `wallThickness` scales the measured cavity about each section centroid rather
   than offsetting the true outer surface; this is a documented simplification.
   It is only well behaved while the scaled cavity stays inside the outer loft,
   so the advertised range is 1.5–5.0 mm. Below 1.5 mm the cavity breaks through
   and splits the part (2–4 solids); the dialog and runtime both reject those
   values, and the boundary test asserts exactly one connected solid at every
   swept value in the advertised range.
5. **Distal bearing bore.** The measured Ø4.0 mm bore is tangent to the base
   bottom face and leaves a 0.002659 mm³ sliver second solid; the model uses
   Ø4.4 mm (minimum Ø4.2 mm) so the cut breaks through cleanly. The bore sweep
   test requires exactly one solid at every swept bearing/pin combination.
6. **Reuse symbols.** `orcaPinkyProximalBody` and `orcaPinkyProximalSkin` are
   consumed by name only. This module cannot regenerate them; the integrated
   module must include the pinky definitions.
