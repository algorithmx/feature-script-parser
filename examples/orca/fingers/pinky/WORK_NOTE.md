# ORCA pinky proximal module work note

Date: 2026-12-11

## Scope and source data

This folder owns exactly two STEP definitions and their exported FeatureScript
features:

| STEP definition | Exported feature |
|---|---|
| `R-P-PP v22` | `orcaPinkyProximalBody` |
| `P-PP-Skin v2` | `orcaPinkyProximalSkin` |

`measurements.json` is a byte-for-byte copy of
`examples/orca/measurements/pinky/measurements.json`; both have SHA-256
`276df634857d7eecfc18c054acbeeb2764e0bebd7f0b7d4649b3db9db90971d7`.
All geometry uses the source definitions' local millimetre coordinates. Every
feature has measured defaults and optional `offsetX`, `offsetY`, `offsetZ`
translations.

**Chain reuse.** The pinky intermediate body, shared tip carrier, distal body
and distal skin are not defined here. `reuse-map.json` binds:

| Pinky chain slot | Reused feature | Source definition | Owner module |
|---|---|---|---|
| `pinkyIntermediateBody` | `orcaMiddleIntermediateBody` | `R-AP-NoSensor v13` | `examples/orca/fingers/middle/orca-middle-finger.fs` |
| `tipCarrier` | `orcaTipCarrier` | `DP-Free v10` | `examples/orca/fingers/index/orca-index-finger.fs` |
| `pinkyDistalBody` | `orcaMiddleDistalBody` | `R-IP v50` | `examples/orca/fingers/middle/orca-middle-finger.fs` |
| `pinkyDistalSkin` | `orcaMiddleDistalSkin` | `DP-Skin-Round v47` | `examples/orca/fingers/middle/orca-middle-finger.fs` |

The shared tip carrier is owned only by the index module. This module contains
no duplicate of any of the four reused features.

## Source solid counts

An OpenCASCADE XCAF enumeration of `ORCA_v1.step` gives:

```text
R-P-PP v22:    solids=1 volumes=[5040.836488153665]
P-PP-Skin v2:  solids=1 volumes=[3387.9717324556213]
```

The extractor's `bbox_mm` values are tight
`BRepBndLib.AddOptimal_s(shape, box, true, false)` boxes. Independent tight
references are used for acceptance as described under “Envelope references” below.

## Measured defaults and construction

| Feature | Measured defaults | Construction |
|---|---|---|
| Pinky proximal body | distal joint bore 7.0 mm (R3.5 through); central web 2.05 mm | Measured long XZ web (y 0.75..2.8 mm), lower reinforcement (y -2.5..-1.5 mm), base prism (y ±4.35 mm), **two distal clevis lugs** (the measured tab profile extruded y 4.65..9.5 mm and -9.5..-4.65 mm), two measured cheek plates (y 4.65..8 mm and mirrored), two measured clevis ears (y 7.7..9.5 mm and mirrored), a **stadium pocket interface** at the proximal base (see below), a stepped distal bore (see below), and flattened R1.9/flat-1.634 boss footprints at the origin spanning y 4.35..7.5 mm and -7.5..-4.35 mm (the measured footprint begins at y ≈ 5.35 mm; y 4.35..5.35 mm is added overlap that ties the boss to the central post). |
| Pinky proximal skin | top wall 2.0 mm; dialog range 0.5–5.0 mm | Open-ended hollow ruled loft. Seven outer sections at Z 4.125431, 8.0, 12.124717, 19.02, 20.75, 23.765 and 26.055728 mm; four inner sections at Z 3.9 (open lower end), 12.124717, 20.75 (measured cavity) and a cap at `26.055728 - wallThickness`. |

**Proximal base interface.** Material classification of `R-P-PP v22` shows the
base centre at the origin is solid (a central post), the R2.9/flat-2.634 stadium
is a pocket in each base face rather than a through-cut, and the flattened
R1.9/flat-1.634 boss footprints sit at y ≈ 5.35..7.5 mm (outer faces at
y = ±7.5 mm). The model therefore cuts two stadium pockets (R2.9/flat-2.634)
from y = 4.35 mm to 9.6 mm and -9.6 mm to -4.35 mm, leaving the central post in
|y| < 4.35 mm, and unions the flattened bosses from y = 4.35 mm to 7.5 mm (and
mirrored). The y = 4.35..5.35 mm portion is added overlap that ties the boss to
the central post (the measured footprint begins at y ≈ 5.35 mm), so the body is
one connected solid. A through-cut over y ±9.6 mm would remove the post and
leave the two bosses floating (three solids); the solid-count gate rejects that.

**Distal clevis lugs.** A z = 33 mm material map of `R-P-PP v22` shows material
at y = 5..9 mm and y = -9..-5 mm (two outer lugs) and no material at
y = -4.65..4.65 mm (the clevis gap). The measured planar face at y = 4.65 mm
carries the 11-vertex tab profile. The model therefore extrudes
`PINKY_PROXIMAL_TAB` outward on both sides (y 4.65..9.5 mm and
-9.5..-4.65 mm) so the gap stays empty; the cheek and ear prisms add the lower
and outer lug detail. A focused point-classification test (below) proves
material in both outer lugs and none in the gap.

**Stepped distal bore derivation.** A z = 33 mm planar section of `R-P-PP v22`
shows the bore centred at (x, z) = (0.5, 33) mm with a R4.1 opening for
|Y| < 7.7 mm and a R3.5 opening from |Y| = 7.7 mm to the ±9.5 mm faces (the
negative-X side has a short chamfer between the two radii; the positive-X side
is a flat shoulder at y = 7.7 mm). The XCAF cylinders independently report
R4.1 at (0.5, 0, 33) and R3.5 at (0.5, ±9.5, 33). The model therefore cuts a
parameterised R`jointBoreDiameter`/2 through bore (default 7.0 mm diameter) plus
a fixed R4.1 counterbore over |Y| ≤ 7.7 mm. The counterbore radius and half
length are declared as `PINKY_PROXIMAL_COUNTERBORE_RADIUS_MM` and
`PINKY_PROXIMAL_COUNTERBORE_HALF_LENGTH_MM`.

Every operation and subfeature has a unique hierarchical child ID. All UNION
booleans are tools-only and loop from index 0, so every supplied body
participates in the merge. Extrude and loft profile sketches are deleted after
creation; boolean tools are consumed by their operations. No temporary bodies
remain.

## Simplifications and deviations

These are deliberate simplifications, not exact spline or surface
reconstruction.

- **All parts:** sampled B-spline boundaries and circular arcs become straight
  sketch chords; rounded section corners become eight-point chamfered
  rectangles; the flattened proximal opening uses six chord segments per curved
  cap. Ribs, threads, engraving, toroidal edge blends, and organic continuity
  are omitted unless explicitly retained above.
- **`R-P-PP v22`:** the source's organic web, cheek blends, clevis topology,
  pockets, pin holes and fine ribs are represented by measured polygon prisms,
  the full-length back wall, two clevis lugs, two cheek plates and two clevis
  ears. The two lower-left web/reinforcement arcs contribute their measured
  extreme point (-8.4993, 0.1121) mm so the reconstructed envelope reaches the
  source X extent. The negative-Y cheek carries one extra measured bump near
  (-6.93, 35.57) mm that the positive cheek lacks; the model uses the positive
  measured cheek polygon for both sides. The small R2.0 boss at
  (0.079, 22.511) mm and the angled R1.5 pin features are omitted. The bore
  step is retained as a R3.5 through bore plus a R4.1 counterbore; the short
  negative-X entry chamfer is simplified to the flat shoulder. The bosses use
  the measured flattened R1.9/flat-1.634 stadium profile (X half-extent
  1.634 mm), not a full circle. The proximal stadium pocket depth is modelled as
  reaching the base faces at y = ±4.35 mm; the measured pocket floor and the
  small neck between the post and the boss are simplified. A measured
  through-slot at x ≈ -2.3..1.7 mm, y ≈ 1..2.5 mm through the base height is
  omitted: the source is void at (0, 2, 0) while the web/base prisms overfill
  it. The clevis lugs are prismatic simplifications of the measured
  taper: the source lug lower boundary rises from z = 15.1 mm at y = 5 mm to
  z = 27.1 mm at y = 9 mm, and the outer face narrows to the ear near
  y = 9.5 mm, so the prisms overfill the lower-inner and upper-outer lug
  regions. The model volume is 15.22% below the source.
- **`P-PP-Skin v2`:** the source is a hood-like thin shell with a flat front
  face at x 8.5/10.5 mm, an outer surface that bulges to Y ±10.0804 mm near
  Z 23.765 mm, a thin front-wall cavity near the bottom, and a small top tongue
  near x 8.5 mm. The model replaces this with one hollow ruled loft: a
  seven-section outer loft and a four-section inner loft. The bottom outer
  section is a thin quad around the measured bottom edge (a line at x = 9.971,
  y = ±8.012 mm at z = 4.125431 mm), widened to x 9.5..10.5 mm and
  y ±8.012 mm so the ruled loft is well conditioned; the top outer section is a
  thin quad around the measured top edge (a line at x = 8.5, y = ±5.9038 mm at
  z = 26.055728 mm), widened to x 8.5..9.0 mm (the z = 25.5 mm section reaches
  x = 9.8835 mm). The inner cap closes the cavity at `wallThickness` below the
  tip; its extents follow the measured z = 24.0557 mm cavity, which is bounded
  by the back wall near x = -4 mm and the front walls near y = ±4.65 mm. The
  thin front-wall cavity and the top opening/front-wall split are simplified.
  The model volume is 1.95% above the source.
- **All lofts:** adjacent sections are separate two-profile ruled spans in
  FeatureScript. The OpenCASCADE mirror uses the same pairwise ruled spans; a
  single ruled `BRepOffsetAPI_ThruSections` through all seven outer sections
  differs by 0.32% in volume and is not used for the reported model.

No exact B-spline, surface-continuity, thread, texture, or assembled-placement
equivalence is claimed.

## Envelope references

`BRepBndLib.AddOptimal_s(shape, box, false, false)` is the acceptance reference
for `R-P-PP v22`: `[-8.5000001, -9.5000001, -8.5000001, 8.5000001, 9.5000001,
38.7867420555]` mm.

For `P-PP-Skin v2`, `AddOptimal` reports a Y extent of ±10.5 mm, but that value
is the bound of an untrimmed B-spline UV box on the outer face. A fine
triangulated enumeration (0.005 mm deflection) gives the trimmed material box
`[-8.96945, -10.078159, 4.125169, 10.5, 10.078159, 26.055728]` mm, and planar
sections at the extreme stations give the X minimum -8.9695923 mm at
z = 19.02 mm and the Y extremes ±10.0804 mm at z = 23.765 mm. The acceptance
reference is therefore the true trimmed envelope
`[-8.9695923, -10.0803933, 4.1254308257, 10.5, 10.0800073, 26.05572819]` mm.
The extractor tight box (`bbox_mm`) and its delta are reported in
`visual/comparison_stats.json` alongside the independent tight reference.

## Numerical comparison

Boxes are `[xmin, ymin, zmin, xmax, ymax, zmax]` in mm. Tight deviations are
`model tight bbox - independently measured source tight bbox`.

| Feature | Source volume mm³ | Model mm³ | Source Δ | Tight bbox max Δ |
|---|---:|---:|---:|---:|
| `orcaPinkyProximalBody` | 5040.836488153665 | 4273.859383895537 | -15.215297768619328% | 7.000999999995372e-4 mm |
| `orcaPinkyProximalSkin` | 3387.9717324556213 | 3453.8691501760145 | +1.9450403640950784% | 1.9320000000178084e-4 mm |

Source-fidelity limits are 30% for the simplified structural body and 10% for
the proximal skin, with a 0.025 mm tight-envelope tolerance. These describe
permitted simplification, not manufacturing equivalence.

**Mirror-derived regression pins.** The pins below are the reviewed
OpenCASCADE mirror’s own default output, not independent source measurements.
They pin the intended construction to ±0.001 mm³ and ±0.000001 mm so a later
geometry change cannot hide under the broad source-fidelity tolerances:

```text
orcaPinkyProximalBody   4273.859383895537   [-8.4993, -9.5, -8.5, 8.5, 9.5, 38.786742]
orcaPinkyProximalSkin   3453.8691501760145  [-8.9695924, -10.0802, 4.1254307257, 10.5, 10.0802, 26.05572829]
```

The profile-parity check parses every FeatureScript vector constant and skin
section map and requires an exact numeric match with the shared Python mirror
contract. It also parses and compares the back-wall cuboid corners, the joint
bore centre and radius expression, the counterbore centre/radius expression,
the flattened boss stadium profiles (R1.9/flat-1.634) and Y spans, the two
stadium pocket limits, and the numeric
values of `PINKY_PROXIMAL_COUNTERBORE_RADIUS_MM` (4.1), `..._HALF_LENGTH_MM`
(7.7) and the joint-bore dialog default (7.0 mm) against the measured dicts.

## Focused regression tests

- **Clevis gap.** `check_clevis_gap` classifies 17 gap points (must be empty)
  and 13 outer-lug points (must be material). Eight gap probes and three lug
  probes sit at z = 30 mm or z = 38 mm, outside the R4.1 through-bore radius
  (the bore spans z 28.9..37.1 mm), so gap emptiness and lug material are
  asserted independently of the bore. It passes.
- **Solid count.** `check_solid_count` requires exactly one connected solid per
  feature at the default parameters. The body passes with one solid; the
  previous stadium through-cut produced three (two floating bosses plus the
  body). The source enumerations also report one solid for both definitions.
- **Post retention.** Material classification confirms the central post is
  retained: the model has material at (0, 0, 0), (0, 4, 0) and (0, 6, 0), and
  the stadium pocket is void at (2, 6, 0). The source is also void at (0, 2, 0)
  (the omitted through-slot), so the model overfills that one point.

## Loft boundary evidence

All skin section arrays are strictly increasing. The proximal-skin wall
parameter sets the upper inner cap position. At its 5.0 mm dialog maximum the
inner Z positions are `[3.9, 12.1247166771, 20.75, 21.05572819]`; the final
span is 0.30572819 mm and remains strictly ordered. The boundary model volume
is 3866.2840923755693 mm³ with a valid tight bbox. A 5.000001 mm request raises
`ValueError` in the mirror; the FeatureScript dialog maximum and the runtime
check are both 5.0 mm. The 5.0 mm limit keeps the cap above the last measured
inner section at 20.75 mm. The FeatureScript `throw regenError` rejection is
static-only (it is not executed outside Onshape); the equivalent rejection is
evaluated in the Python mirror.

## Test-first evidence

The two volume/bbox cases were written before the builders. A builder-less run
of the same comparison script exited 1 with:

```text
FAIL orcaPinkyProximalBody: missing model for R-P-PP v22
FAIL orcaPinkyProximalSkin: missing model for P-PP-Skin v2
```

The union/orchestration guard was verified against a defective fixture that
starts tools at index 1 and supplies `targets` on a UNION; the guard reports
both the targets-on-UNION defect and the loop-start defect. The final review run
exits 0 with:

```text
PASS union orchestration
PASS operation parity
PASS profile and primitive parity
PASS clevis gap
PASS solid count
PASS loft ruling
PASS loft boundary
PASS mirror regression
```

Operation parity extracts the FeatureScript union/cut stage sizes and compares
them with the Python builders' actual `fuse_all`, `cut_all` and direct-cut call
graphs. The regression also checks that every UNION is tools-only, that
`PINKY_unionBodies` iterates all body IDs from index 0, that the shared union
arrays match the FeatureScript calls, that subtraction targets match the
audited downstream contract, that `PINKY_loft` unions all spans and returns
`spanIds[0]`, and that both skin loft returns feed their hollow subtraction.

Loft-ruling parity requires every FeatureScript `opLoft` to be a two-profile
span and the mirror `loft` to build pairwise ruled spans, and reports the
deviation of a single ruled `ThruSections` (0.32% for the outer loft, 0.0% for
the inner loft).

Measurement validation:

```bash
python3 -I examples/orca/tools/check_finger_measurements.py \
  examples/orca/fingers/pinky/measurements.json \
  --name 'R-P-PP v22' --name 'P-PP-Skin v2'
```

```text
OK examples/orca/fingers/pinky/measurements.json: 2 records (R-P-PP v22, P-PP-Skin v2)
```

Final comparison run:

```bash
/tmp/orca-venv/bin/python -I examples/orca/fingers/pinky/build_visual_comparison.py
```

```text
orcaPinkyProximalBody        model   4273.859  STEP   5040.836  source  -15.215%  mirror dV +0.000000000 mm^3  bbox max delta 0.000700 mm
orcaPinkyProximalSkin        model   3453.869  STEP   3387.972  source   +1.945%  mirror dV +0.000000000 mm^3  bbox max delta 0.000193 mm
PASS 2 source-fidelity volume/bbox comparison cases
PASS 2 mirror-derived regression cases
PASS union orchestration
PASS operation parity
PASS profile and primitive parity
PASS clevis gap
PASS solid count
PASS loft ruling
PASS loft boundary
wrote examples/orca/fingers/pinky/visual
```

Required linter gates:

```bash
python3 examples/orca/tools/run_lint.py pinky-check -- check examples/orca/fingers/pinky/orca-pinky-finger.fs
python3 examples/orca/tools/run_lint.py pinky-lint -- lint examples/orca/fingers/pinky/orca-pinky-finger.fs --std onshape-std-library-mirror --max-warnings 0
```

```text
run 113-pinky-check -> exit 0
1 files, 1 ok, 0 failed
run 114-pinky-lint -> exit 0
1 file(s): 0 error(s), 0 warning(s), 0 info
```

## Generated artifacts

Under `examples/orca/fingers/pinky/visual/`:

- `comparison_stats.json` — full-precision source/model volumes, source solid
  counts, extractor tight and independent tight boxes, source-fidelity and
  mirror-derived deltas.
- `compare.html` — comparison table and section overlays.
- `compare_orcaPinkyProximalBody.svg` — mid-Y XZ section.
- `compare_orcaPinkyProximalSkin.svg` — measured Z = 20.75 mm XY section.

Both SVGs parse as XML.

## Verification boundary and concerns

FeatureScript 3132 source review, strict parser/conformance checking, strict
semantic lint, OpenCASCADE default reconstruction, numerical comparison,
section overlays, parity checks, the focused clevis-gap and solid-count tests,
and loft boundary/rejection tests are complete. **Onshape static analysis and
Part Studio regeneration were not run**, and no Onshape writes were made.
Non-default parameters, repeated instances, boolean robustness, exact Onshape
loft behaviour, and manufacturing fit remain to be tested in a Feature
Studio/Part Studio. The body’s 15.22% volume deficit (dominated by the
prismatic clevis-lug simplification, the omitted through-slot, the simplified
proximal pocket floor and the omitted ribs/pockets) must be reviewed before
fabrication use.
