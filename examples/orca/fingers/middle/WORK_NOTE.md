# ORCA middle finger work note

Date: 2026-12-11

## Scope and source data

This folder owns these exact STEP definitions and exported FeatureScript features:

| STEP definition | Exported feature |
|---|---|
| `R-M-PP v22` | `orcaMiddleProximalBody` |
| `M-PP-Skin v39` | `orcaMiddleProximalSkin` |
| `R-AP-NoSensor v13` | `orcaMiddleIntermediateBody` |
| `R-IP v50` | `orcaMiddleDistalBody` |
| `DP-Skin-Round v47` | `orcaMiddleDistalSkin` |

`measurements.json` is a byte-for-byte copy of
`examples/orca/measurements/middle/measurements.json`; both have SHA-256
`9bc333375a88aab6de40ec5e933a9ee42e92e18c4f50ad63db2e785632e1cbe1`.
All geometry uses the source definitions' local millimetre coordinates. Every
feature has measured defaults and optional `offsetX`, `offsetY`, `offsetZ`
translations.

**Ring reuse.** `MiddleFinger v28:2` reuses these exact five definitions through
a different assembly transform. This module creates no ring-specific duplicate
part features; the ring task must import or reference the five exports above.

## Source solid counts and connectivity gate

An OpenCASCADE XCAF enumeration of `ORCA_v1.step` gives:

```text
R-M-PP v22: solids=1 volumes=[7338.875956368225] aggregate=7338.875956368225
M-PP-Skin v39: solids=1 volumes=[5553.610016717164] aggregate=5553.610016717164
R-AP-NoSensor v13: solids=1 volumes=[3293.5968007716783] aggregate=3293.5968007716783
R-IP v50: solids=1 volumes=[2643.0573661054] aggregate=2643.0573661054
DP-Skin-Round v47: solids=2 volumes=[4680.452546139902, 4680.452546139902] aggregate=9360.905092279803
```

`DP-Skin-Round v47` therefore contains two coincident duplicate solids. The
feature intentionally models one usable skin. Its source-fidelity comparison is
per solid; against the aggregate source volume, the single-skin model deviation
is -49.32044236190535%.

The comparison gate now hard-fails unless every default OpenCASCADE mirror has
**exactly one connected solid**, passes `BRepCheck_Analyzer`, and has exactly one
shell. This caught and prevented regression of the reviewed bridge, base-post,
and boss-connectivity defects. The bridge-slot X limits, proximal post X/Z/radius,
and pocket outer Y are shared contract constants checked by parity.

The extractor's `bbox_mm` values are tight
`BRepBndLib.AddOptimal_s(shape, box, true, false)` boxes. The independent
`BRepBndLib.AddOptimal_s(shape, box, false, false)` boxes are used for acceptance
and both are reported in `visual/comparison_stats.json`.

## Measured defaults and construction

| Feature | Measured defaults | Construction |
|---|---|---|
| Middle proximal body | joint bore 7.0 mm; central web 2.05 mm | Measured long XZ web, lower reinforcement, base, full-length back wall, two measured side cheeks, measured distal clevis spanning Y ±9.5 mm, blind stadium base pockets, two retained R1.05 posts, distal bore at (0.5, 46) mm, and R1.9 bosses spanning Y 4.35..7.5 mm at Z 0 and 23 mm. |
| Middle proximal skin | end wall 2.0 mm; dialog range 0.5–6.0 mm | Open-ended outer/inner ruled lofts through measured Z sections 4.125431, 13.854266, 24.570652, 35.287038, and 39.055728 mm. The three middle inner sections are measured; the lower/upper inner end sections are inset by the wall parameter. |
| Middle intermediate body | pivot bore 8.2 mm; pin bore 7.0 mm; distal bearing 5.8 mm | Measured C-link and rounded distal-end polygons, bridge with the measured Y-side slot, pivot bore, blind distal bearing slot, clipped washers overlapping the base rim, and two R2 recesses at (18.72723, ±5.35071) mm over Z -1.65..1.25 mm. |
| Middle distal body | tip pin 1.5 mm; web 1.75 mm | Measured base/web/side polygons, back wall, cap, XZ stadium bearing pockets swept along Y, X-axis 1.5 mm pin bore, R1.75 counterbore, and R1.9 bosses extending inward to Y ±2.0 mm so they overlap the retained central body. |
| Middle distal skin | tip closure 2.0 mm; dialog range 0.5–4.5 mm | One open-proximal-end hollow ruled loft. Outer sections are at Z 6.558789, 20.294726, 37.533033, and 42.215591 mm; the inner loft stops `wallThickness` below the tip. Runtime validation rejects values above 4.5 mm. |

Every operation and subfeature has a unique hierarchical child ID. All UNION
booleans are tools-only, so every supplied body participates in the merge rather
than silently omitting the first body. Extrude and loft profile sketches are
deleted after creation; boolean tools are consumed by their operations. No
temporary bodies remain.

## Simplifications and deviations

These are deliberate simplifications, not exact spline or surface reconstruction.

- **All parts:** sampled B-spline boundaries and circular arcs become straight
  sketch chords; rounded section corners become eight-point chamfered
  rectangles; flattened bearing openings use six chord segments per curved cap.
  Ribs, threads, engraving, toroidal edge blends, and organic continuity are
  omitted unless explicitly retained above.
- **`R-M-PP v22`:** the source's organic web, cheek blends, clevis topology,
  pockets, and fine ribs are represented by measured polygon prisms, the
  full-length back wall, and two measured side cheeks. The base stadium is a
  pair of blind side pockets at Y ±1.75..9.6 mm, retaining the central web and
  two measured R1.05 posts; bosses overlap the posts and base. The distal
  clevis is a simplified full-width lug.
- **`M-PP-Skin v39`:** measured outer/inner loops become chamfered rings. The
  three middle cavity sections are fixed measured extents; the two end cavity
  sections are inset by the wall parameter. The upper wall and cavity splits are
  simplified to one continuous hollow loft.
- **`R-AP-NoSensor v13`:** the link and rounded distal end are polygonal prisms.
  The former full-width channel is replaced by the measured bridge slot
  (X 9.3887..11.4378 mm, Y ±3.15 mm), leaving the bridge connected. The distal
  bearing cut is a blind mid-slot over Z ±3.7 mm so the measured rounded tip
  remains connected. Fine pockets/ribs are omitted.
- **`R-IP v50`:** the sloped organic top becomes side prisms and a cuboid cap.
  The bearing is an XZ stadium swept as blind Y pockets from Y ±2.0..7.6 mm;
  R1.9 bosses extend inward to Y ±2.0 mm and overlap the retained central body.
  Fine pockets/ribs are omitted.
- **`DP-Skin-Round v47`:** one of two coincident source solids is modelled;
  outer/inner loops become chamfered rings, and the tip is closed by the
  parameterized wall rule.
- **All lofts:** adjacent sections are separate two-profile ruled spans in
  FeatureScript, mirrored by ruled OpenCASCADE spans. This avoids smooth-loft
  overshoot beyond measured data.

No exact B-spline, surface-continuity, thread, texture, or assembled-placement
equivalence is claimed.

## Numerical comparison

Boxes are `[xmin, ymin, zmin, xmax, ymax, zmax]` in mm. Tight deviations are
`model tight bbox - independently measured source tight bbox`.

| Feature | Source volume mm³ (one solid) | Model mm³ | Source Δ | Tight bbox max Δ |
|---|---:|---:|---:|---:|
| `orcaMiddleProximalBody` | 7338.875956368225 | 7392.01011790294 | +0.7240095329395514% | 3.8502099997e-5 |
| `orcaMiddleProximalSkin` | 5553.610016717164 | 5987.7767009432955 | +7.817738064416243% | 1.0000000117e-7 |
| `orcaMiddleIntermediateBody` | 3293.5968007716783 | 2873.4492817893256 | -12.756495235965545% | 1.0000000117e-7 |
| `orcaMiddleDistalBody` | 2643.0573661054 | 2311.4165542144583 | -12.547620651140893% | 9.9999999392e-8 |
| `orcaMiddleDistalSkin` | 4680.452546139902 | 4744.065291689281 | +1.3591152761893273% | 1.0000000117e-7 |

Source-fidelity limits are 30% for the proximal body, 20% for the proximal skin,
25% for the intermediate and distal bodies, 5% for one distal skin, and 0.025 mm
for tight envelopes. These describe permitted simplification, not manufacturing
equivalence.

Independent intended-mirror expectations pin each default volume to ±0.001 mm³
and each tight bbox coordinate to ±0.000001 mm:

```text
orcaMiddleProximalBody       7392.01011790294   [-8.5, -9.500000000000002, -8.5, 8.5, 9.500000000000002, 51.3797]
orcaMiddleProximalSkin       5987.7767009432955 [-8.682135134, -10.490027115, 4.1254307257, 10.5000001, 10.4901390973, 39.05572829]
orcaMiddleIntermediateBody   2873.4492817893256 [-2.2992577, -9.5, -8.5, 23.5, 9.500000000000002, 8.5]
orcaMiddleDistalBody         2311.4165542144583 [-8.0, -7.5, -8.0, 8.0, 7.5, 22.1662031]
orcaMiddleDistalSkin         4744.065291689281  [-12.7183618252, -9.9381633857, 6.558789031, 9.5735869598, 9.9381633852, 42.215590631]
```

The profile-parity check compares every FeatureScript polygon, skin section,
stadium opening, distal-skin numeric constant, cap position, wall/pocket/boss
constants, and connectivity token with the Python mirror contract. It also
requires every UNION boolean to be tools-only and requires the mirror builders
to consume the shared constants.

## Loft boundary evidence

All proximal and distal section arrays are strictly increasing. The proximal
skin wall parameter is applied to both inner end sections. At its 6.0 mm dialog
maximum, all inner profiles retain positive, non-duplicated extents; the
boundary model volume is 7188.69044909553 mm³ versus 5987.7767009432955 mm³ at
the 2 mm default, and 6.000001 mm raises `ValueError`. The 6 mm limit keeps the
upper inner Y extent 1.122 mm, above the 1.0 mm corner chamfer, preventing the
degenerate duplicate-point condition. The FeatureScript dialog and runtime
maximum are both 6 mm.

At the distal skin's advertised 4.5 mm limit, inner Z positions are
`[6.3, 20.29472631, 37.5330327053, 37.715590531]`; the final span is
0.18255782569999468 mm. The boundary model volume is
4789.4498266892815 mm³ with a valid tight bbox. A 4.500001 mm request raises
`ValueError`; the FeatureScript dialog maximum and runtime check are both
4.5 mm.

## Test-first evidence

The five volume/bbox cases were written before any builder. The first run
exited 1 with all five `missing model` failures. A later self-review found the
proximal-skin wall parameter was validated but not applied; a new failing
parameterization/boundary test preceded the fix. The 7 mm limit was then reduced
to 6 mm after a duplicate-point boundary test. The union helper was changed to
tools-only UNION after a regression test reproduced the first-body-target
defect.

The connectivity review added a hard one-solid gate, which initially failed as:

```text
FAIL solid count: orcaMiddleProximalBody: mirror has 3 solids, expected exactly 1
FAIL solid count: orcaMiddleIntermediateBody: mirror has 6 solids, expected exactly 1
```

After the bridge slot, retained proximal posts, overlapping bosses/washers, and
Y-swept distal bearing pockets, the gate passes with exactly one solid per
feature.

Measurement validation:

```bash
python3 -I examples/orca/tools/check_finger_measurements.py \
  examples/orca/fingers/middle/measurements.json \
  --name 'R-M-PP v22' --name 'M-PP-Skin v39' --name 'R-AP-NoSensor v13' \
  --name 'R-IP v50' --name 'DP-Skin-Round v47'
cmp -s examples/orca/measurements/middle/measurements.json \
  examples/orca/fingers/middle/measurements.json && echo cmp_exit_0
sha256sum examples/orca/measurements/middle/measurements.json \
  examples/orca/fingers/middle/measurements.json
```

The measurement file is byte-identical (`cmp_exit_0`, SHA-256
`9bc333375a88aab6de40ec5e933a9ee42e92e18c4f50ad63db2e785632e1cbe1`). The
shared validator exits 0 with all five records. The regenerated extractor uses
tight `AddOptimal` boxes and non-empty section cuts, so the earlier empty-section
failure on `DP-Skin-Round v47` no longer occurs. The shared tool was not edited by
this task.

Final comparison run:

```bash
/tmp/orca-venv/bin/python -I examples/orca/fingers/middle/build_visual_comparison.py
```

```text
orcaMiddleProximalBody        model   7392.010  STEP   7338.876  source   +0.724%  bbox max delta 0.000039 mm
orcaMiddleProximalSkin        model   5987.777  STEP   5553.610  source   +7.818%  bbox max delta 0.000000 mm
orcaMiddleIntermediateBody    model   2873.449  STEP   3293.597  source  -12.757%  bbox max delta 0.000000 mm
orcaMiddleDistalBody          model   2311.417  STEP   2643.057  source  -12.548%  bbox max delta 0.000000 mm
orcaMiddleDistalSkin          model   4744.065  STEP   4680.453  source   +1.359%  bbox max delta 0.000000 mm
PASS 5 source-fidelity volume/bbox comparison cases
PASS 5 intended-mirror regression cases
PASS profile parity
PASS loft boundary
PASS solid count
PASS mirror regression
wrote examples/orca/fingers/middle/visual
```

Required linter gates:

```bash
python3 examples/orca/tools/run_lint.py middle-check -- check examples/orca/fingers/middle/orca-middle-finger.fs
python3 examples/orca/tools/run_lint.py middle-lint -- lint examples/orca/fingers/middle/orca-middle-finger.fs --std onshape-std-library-mirror --max-warnings 0
```

```text
run 111-middle-check -> exit 0
1 files, 1 ok, 0 failed
run 112-middle-lint -> exit 0
1 file(s): 0 error(s), 0 warning(s), 0 info
```

## Generated artifacts

Under `examples/orca/fingers/middle/visual/`:

- `comparison_stats.json` — full-precision source/model volumes, source and
  model solid counts, extractor tight and independent tight boxes, source-fidelity
  and intended-mirror deltas.
- `compare.html` — comparison table and section overlays.
- `compare_orcaMiddleProximalBody.svg` — mid-Y XZ section.
- `compare_orcaMiddleProximalSkin.svg` — measured middle-Z XY section.
- `compare_orcaMiddleIntermediateBody.svg` — mid-Y XZ section.
- `compare_orcaMiddleDistalBody.svg` — mid-Y XZ section.
- `compare_orcaMiddleDistalSkin.svg` — measured Z XY section.

All five SVGs parse as XML and were rasterized during self-review.

## Final polish

- Removed the unmeasured near-duplicate `(20.938, ±3.372)` points from
  `MIDDLE_INTERMEDIATE_END` and `INTERMEDIATE_END`; the tip is now the single
  measured `(23.5, 0)` point between `(20.9381, ±3.3719)`.
- Promoted the reviewed connectivity values into shared constants checked by
  parity: bridge-slot X 9.3887/11.4378 mm, proximal post X/Z/radius
  1.2988/1.05/1.05 mm, and proximal pocket outer Y 9.6 mm.
- Extended the hard mirror gate to require one valid solid, one
  `TopAbs_SHELL`, and `BRepCheck_Analyzer.IsValid()` per feature.

## Verification boundary and concerns

FeatureScript 3132 source review, strict parser/conformance checking, strict
semantic lint, OpenCASCADE default reconstruction, one-solid connectivity,
numerical comparison, section overlays, parity checks, and loft boundary/rejection
tests are complete. **Onshape static analysis and Part Studio regeneration were
not run**, and no Onshape writes were made. Non-default parameters, repeated
instances, boolean robustness, exact Onshape loft behaviour, and manufacturing
fit remain to be tested in a Feature Studio/Part Studio. The documented blind
pockets, simplified bridge slot, and simplified distal-end bearing are
connectivity-driven approximations and must be reviewed before fabrication use.
