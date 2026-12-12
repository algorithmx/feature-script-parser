# ORCA index finger and shared tip carrier work note

Date: 2026-12-11

## Scope and source data

This folder owns these exact STEP definitions and exported FeatureScript features:

| STEP definition | Exported feature |
|---|---|
| `R-I-PP v44` | `orcaIndexProximalBody` |
| `I-PP-Skin v3` | `orcaIndexProximalSkin` |
| `R-AP-NoSensor v17` | `orcaIndexIntermediateBody` |
| `DP-Free v10` | `orcaTipCarrier` |
| `R-IP v49` | `orcaIndexDistalBody` |
| `DP-Skin-Round v46` | `orcaIndexDistalSkin` |

`measurements.json` is a byte-for-byte copy of
`examples/orca/measurements/index/measurements.json`; both have SHA-256
`2c268be87b06d15c6fa67b93b80ba36874ad0abbd3558422e43abb68c56c5152`.
All geometry is in the source definitions' local millimetre coordinates. Feature offsets
are translations and default to zero.

Two source-data details are material to the comparisons:

1. The extractor's `bbox_mm` values are tight
   `BRepBndLib.AddOptimal_s(shape, box, True, False)` boxes. The independent
   `BRepBndLib.AddOptimal_s(shape, box, False, False)` references in
   `build_visual_comparison.py` are reported alongside them, and both sets of
   deviations are recorded below and in `visual/comparison_stats.json`.
2. `DP-Skin-Round v46` contains **two coincident identical solids**, each with
   volume 4680.452546139902 mm³. Its aggregate volume of 9360.905092279803 mm³ is
   therefore doubled. The feature deliberately creates one usable skin. Its volume
   acceptance comparison is per solid; against the aggregate source volume, the
   single-skin model deviation is -49.32044236190535%.

No exact B-spline, surface-continuity, thread, texture, or assembled-placement
equivalence is claimed.

## Measured defaults and construction

Every exported feature has `offsetX`, `offsetY`, and `offsetZ` length parameters,
unique hierarchical child IDs, scoped boolean targets/tools, and deletion of all
remaining temporary sketch bodies. Boolean tools are consumed by their operations.

| Feature | Measured dialog defaults | Construction and retained interfaces |
|---|---|---|
| Proximal body | distal joint bore 7.0 mm; central web 2.05 mm | Measured XZ web/base/tab polygons, 1.0 mm reinforcing web, 1.5 mm back wall, R2.9 stadium **side pockets** at Y 3.5–4.35 and -4.35–-3.5 mm, a retained central core, distal bore centred at (0.5, 38) mm, and R1.9 bosses overlapping the core out to Y ±9.5 mm. |
| Proximal skin | end wall 2.0 mm | Open-ended outer/inner ruled lofts through Z 4.125431, 12.122607, 20.75, and 31.055728 mm. The two middle inner sections use the measured cavity extents; end cavity sections preserve the 2 mm wall. |
| Intermediate body | pivot bore 8.2 mm; outer pin bore 7.0 mm; distal bearing diameter 5.8 mm | Measured outer-wire C-link/end profiles, retained central bridge, measured R4.1 boss cylinders and end lugs, flattened distal bearing opening, and two R2 blind recesses at (18.727, ±5.351) mm over Z -1.65..1.25 mm. |
| Shared tip carrier | carrier sheet thickness 2.0 mm | Five measured YZ section envelopes as a ruled X loft, the measured angled terminal-tab polygon over Z 2.5..10.5 mm, and the R2 cylindrical opening at X -18, Y 1.1199 mm over Z 2.2593..10.7407 mm. |
| Distal body | tip-pin bore 1.5 mm; central web 1.75 mm | Measured base/web/side polygons, R2.9 flattened bearing **XZ pockets** swept along Y at ±3.5–4.35 mm, retained central core, X-axis tip bore at Z 16 mm, R1.75 counterbore, back wall, cap, and R1.9 bosses spanning Y 3.5–7.5 mm. |
| Distal skin | tip closure 2.0 mm; dialog range 0.5–4.5 mm | One open-proximal-end hollow ruled loft. Outer sections are at Z 6.558789, 20.294726, 37.533033, and 42.215591 mm; the inner loft stops `wallThickness` below the tip to leave a closed cap. Runtime validation also rejects values above 4.5 mm, preserving strictly increasing inner sections. |

## Simplifications by part

These are deliberate geometry simplifications, not claims of exact source-surface
reconstruction.

- **All parts:** sampled B-spline edges and circular arcs become straight sketch
  chords; rounded section corners become eight-point chamfered rectangles; the
  flattened circular bearing profiles use six chord segments per curved cap.
  Small ribs, screw/thread detail, engraved detail, toroidal edge blends, and
  organic surface continuity are omitted unless explicitly listed above.
- **`R-I-PP v44`:** the dominant web is reused for the 1 mm reinforcement; the
  back wall is prismatic; the distal clevis is a simplified full-width lug with
  the measured bore. The base keeps a central core, with measured stadium pockets
  only in the two side plates; the outer bosses overlap that core.
- **`I-PP-Skin v3`:** measured loops become chamfered rings. The source's separated
  upper pads are represented by a continuous, simplified upper wall. The lowest
  and highest sections extend the nearest measured interior profiles to the tight
  end planes. Surface texture and small clips are omitted.
- **`R-AP-NoSensor v17`:** the link and distal end use measured outer-wire polygon
  prisms with a retained cuboid bridge. The source's through-channel interpretation
  is omitted because measured Y sections show material at Y=0; instead the pivot
  bore and distal/recess cuts leave one connected body. Bosses are measured
  cylindrical housings plus end-lug polygons, clipped to the measured left envelope.
- **`DP-Free v10`:** sheet bends and the changing carrier wall are approximated by
  a solid ruled loft between five chamfered YZ sections. The first/last sections
  extend to the tight end envelope. The angled tab has constant 8 mm Z thickness;
  small edge rounds are omitted. The measured bounded R2 opening is retained.
- **`R-IP v49`:** the sloped organic top is replaced by side prisms and a cuboid
  cap; the back wall is prismatic; fine face pockets and small ribs are omitted.
  The measured XZ bearing stadium is swept along Y as side pockets; the central
  core is retained and the joint bosses overlap it.
- **`DP-Skin-Round v46`:** one of the two coincident source solids is modelled.
  Outer/inner loops become chamfered rings, the proximal opening is preserved,
  and the cap is closed by a 2 mm rule. Texture, local clips, small cylindrical
  detail, and exact cap continuity are omitted.
- **All lofts:** adjacent measured sections are separate two-profile ruled spans
  in FeatureScript. This mirrors `BRepOffsetAPI_ThruSections(..., ruled=True)` and
  avoids the smooth-loft overshoot observed during verification.

## Envelope references and numerical deviations

Bounding boxes use the order `[xmin, ymin, zmin, xmax, ymax, zmax]` in mm.
The extractor's `bbox_mm` is now the tight AddOptimal box, so the reported delta is
`model tight bbox - extractor tight bbox` in the same order. Full-precision
per-coordinate tight-box deltas are in `visual/comparison_stats.json`; every
coordinate is within 1.0000002e-7 mm of the independently extracted tight
reference.

### `R-I-PP v44` / `orcaIndexProximalBody`

- Source volume: 5926.771815012182 mm³.
- Model volume: 4683.602097192520 mm³; deviation **-20.97549486671281%**.
- Source tight bbox (`bbox_mm`): [-8.500000, -9.500000, -8.500000, 8.500000, 9.500000, 43.751506].
- Model tight bbox: [-8.500000, -9.500000, -8.500000, 8.500000, 9.500000, 43.751506].
- Maximum absolute tight-bbox coordinate deviation: 9.99999994e-8 mm.
- Tight bbox delta (model - source `bbox_mm`): [1.000000e-7, 1.000000e-7, 1.000000e-7, -1.000001e-7, -1.000000e-7, -3.548553e-8] mm.

### `I-PP-Skin v3` / `orcaIndexProximalSkin`

- Source volume: 4288.579134748744 mm³.
- Model volume: 4891.295427461672 mm³; deviation **+14.053985569004542%**.
- Source tight bbox (`bbox_mm`): [-8.935767, -10.311655, 4.125431, 10.500000, 10.313576, 31.055728].
- Model tight bbox: [-8.935767, -10.311655, 4.125431, 10.500000, 10.313576, 31.055728].
- Maximum absolute tight-bbox coordinate deviation: 1.00000001e-7 mm.
- Tight bbox delta (model - source `bbox_mm`): [-9.995353e-8, -9.995246e-8, -9.999113e-8, 7.000622e-12, 1.000180e-7, 9.998250e-8] mm.

### `R-AP-NoSensor v17` / `orcaIndexIntermediateBody`

- Source volume: 3293.607073429491 mm³.
- Model volume: 3144.711296612147 mm³; deviation **-4.520751064039504%**.
- Source tight bbox (`bbox_mm`): [-2.299258, -9.500000, -8.500000, 23.500000, 9.500000, 8.500000].
- Model tight bbox: [-2.299258, -9.500000, -8.500000, 23.500000, 9.500000, 8.500000].
- Maximum absolute tight-bbox coordinate deviation: 4.23315000e-5 mm.
- Tight bbox delta (model - source `bbox_mm`): [-4.233154e-5, 1.000000e-7, 1.000000e-7, -1.000000e-7, -1.000000e-7, -1.000001e-7] mm.

### `DP-Free v10` / `orcaTipCarrier`

- Source volume: 1766.1325200273689 mm³.
- Model volume: 1637.2102960997563 mm³; deviation **-7.299691414187579%**.
- Source tight bbox (`bbox_mm`): [-25.000426, -5.125673, -0.000000, 7.642545, 5.125673, 13.000000].
- Model tight bbox: [-25.000426, -5.125673, -0.000000, 7.642545, 5.125673, 13.000000].
- Maximum absolute tight-bbox coordinate deviation: 1.00000001e-7 mm.
- Tight bbox delta (model - source `bbox_mm`): [-9.998137e-8, -1.000000e-7, 5.551115e-17, 4.372502e-11, 1.000000e-7, -1.776357e-15] mm.

### `R-IP v49` / `orcaIndexDistalBody`

- Source volume: 2643.057366105400 mm³.
- Model volume: 2352.677598256681 mm³; deviation **-10.98651022760808%**.
- Source tight bbox (`bbox_mm`): [-8.000000, -7.500000, -8.000000, 8.000000, 7.500000, 22.166203].
- Model tight bbox: [-8.000000, -7.500000, -8.000000, 8.000000, 7.500000, 22.166203].
- Maximum absolute tight-bbox coordinate deviation: 9.99999994e-8 mm.
- Tight bbox delta (model - source `bbox_mm`): [1.000000e-7, 0.0, 1.000000e-7, -1.000133e-7, 0.0, 1.640000e-8] mm.

### `DP-Skin-Round v46` / `orcaIndexDistalSkin`

- Source aggregate volume: 9360.905092279803 mm³ (two coincident solids).
- Per-solid reference volume: 4680.452546139902 mm³.
- One-skin model volume: 4744.0652916892805 mm³; per-solid deviation **+1.359115276189308%**.
- Aggregate-volume deviation for the intentionally single skin: **-49.32044236190535%**.
- Source tight bbox (`bbox_mm`): [-12.718362, -9.938163, 6.558789, 9.573587, 9.938163, 42.215591].
- Model tight bbox: [-12.718362, -9.938163, 6.558789, 9.573587, 9.938163, 42.215591].
- Maximum absolute tight-bbox coordinate deviation: 1.00000001e-7 mm.
- Tight bbox delta (model - source `bbox_mm`): [-1.000230e-7, -1.000230e-7, -1.000339e-7, 1.000018e-7, 1.000351e-7, 9.995186e-8] mm.

## Test-first and verification evidence

### RED: cases before builders

The six volume/bbox cases were written before any builder. The initial command was:

```bash
/tmp/orca-venv/bin/python -I /home/dabajabaza/Documents/Workspace/feature-script-parser/examples/orca/fingers/index/build_visual_comparison.py
```

It exited 1 with:

```text
FAIL orcaIndexProximalBody: missing model for R-I-PP v44
FAIL orcaIndexProximalSkin: missing model for I-PP-Skin v3
FAIL orcaIndexIntermediateBody: missing model for R-AP-NoSensor v17
FAIL orcaTipCarrier: missing model for DP-Free v10
FAIL orcaIndexDistalBody: missing model for R-IP v49
FAIL orcaIndexDistalSkin: missing model for DP-Skin-Round v46
```

A separate pre-renderer overlay check also exited 1 with all six SVGs missing.

### Measurement validation

```bash
python3 -I /home/dabajabaza/Documents/Workspace/feature-script-parser/examples/orca/tools/check_finger_measurements.py /home/dabajabaza/Documents/Workspace/feature-script-parser/examples/orca/fingers/index/measurements.json --name 'R-I-PP v44' --name 'I-PP-Skin v3' --name 'R-AP-NoSensor v17' --name 'DP-Free v10' --name 'R-IP v49' --name 'DP-Skin-Round v46'
```

```text
OK /home/dabajabaza/Documents/Workspace/feature-script-parser/examples/orca/fingers/index/measurements.json: 6 records (R-I-PP v44, I-PP-Skin v3, R-AP-NoSensor v17, DP-Free v10, R-IP v49, DP-Skin-Round v46)
```

### GREEN: final OpenCASCADE mirror, volumes, boxes, and overlays

```bash
/tmp/orca-venv/bin/python -I /home/dabajabaza/Documents/Workspace/feature-script-parser/examples/orca/fingers/index/build_visual_comparison.py
```

```text
orcaIndexProximalBody        model   4683.602  STEP   5926.772  source  -20.975%  mirror dV +0.000000000 mm^3  bbox max delta 0.000000 mm  solids 1
orcaIndexProximalSkin        model   4891.295  STEP   4288.579  source  +14.054%  mirror dV +0.000000000 mm^3  bbox max delta 0.000000 mm  solids 1
orcaIndexIntermediateBody    model   3144.711  STEP   3293.607  source   -4.521%  mirror dV +0.000000000 mm^3  bbox max delta 0.000042 mm  solids 1
orcaTipCarrier               model   1637.210  STEP   1766.133  source   -7.300%  mirror dV +0.000000000 mm^3  bbox max delta 0.000000 mm  solids 1
orcaIndexDistalBody          model   2352.678  STEP   2643.057  source  -10.987%  mirror dV +0.000000000 mm^3  bbox max delta 0.000000 mm  solids 1
orcaIndexDistalSkin          model   4744.065  STEP   4680.453  source   +1.359%  mirror dV +0.000000000 mm^3  bbox max delta 0.000000 mm  solids 1
PASS 6 source-fidelity volume/bbox comparison cases
PASS 6 intended-mirror regression cases
PASS union orchestration
PASS operation parity
PASS profile parity
PASS bearing plane parity
PASS distal-skin boundary
PASS solid count
wrote /home/dabajabaza/Documents/Workspace/feature-script-parser/examples/orca/fingers/index/visual
```

Source-fidelity tolerances are per feature and were tightened after the connectivity
fixes: 22% proximal body, 15% proximal skin, 6% intermediate body, 10% tip carrier,
12% distal body, and 5% for one distal skin. The tight source-bbox tolerance is
0.025 mm; measured tight coordinate deviations are at most 4.23315e-5 mm (intermediate
body) and below 1.0000002e-7 mm for the other parts. These limits describe allowed
source simplification and are not manufacturing-equivalence claims.

Independent intended-mirror regression references now pin every feature's reviewed
default volume to ±0.001 mm³ and every bbox coordinate to ±0.000001 mm. A later
geometry loss cannot hide under the broad source-fidelity thresholds. The proximal
base-bore parity check also compares the FeatureScript `INDEX_stadium` block with
`PROXIMAL_BASE_BORE_PROFILE`, requires `proximal_base_bore_tool()` in the mirror,
and verifies its polygon-prism volume.

### Focused parity and cap-boundary regression tests

The review tests were run before the fixes with:

```bash
/tmp/orca-venv/bin/python -I /home/dabajabaza/Documents/Workspace/feature-script-parser/examples/orca/fingers/index/build_visual_comparison.py --review-tests
```

They exited 1 and reported the cylinder/stadium mismatch, the absent 4.5 mm dialog
and runtime limits, the missing parameterized boundary builder, the unsupported
4.5 mm mirror call, the missing beyond-limit rejection, and the proximal mirror
volume difference of -11.535881491465 mm³.

After the fixes, the same command exits 0 with:

```text
PASS union orchestration
PASS operation parity
PASS profile parity
PASS bearing plane parity
PASS distal-skin boundary
PASS solid count
PASS mirror regression
```

At the advertised 4.5 mm limit, inner Z positions are
`[6.3, 20.29472631, 37.5330327053, 37.715590531]`; the final span is
0.18255782569999468 mm and remains strictly ordered. The boundary mirror has
volume 4789.449826689278 mm³ and a valid tight bbox. A 4.500001 mm request raises
`ValueError`. The FeatureScript dialog bound is 0.5–4.5 mm and its runtime check
rejects non-positive values and values above 4.5 mm before constructing the loft.

### UNION orchestration and call-path parity

The cross-task review found that `INDEX_unionBodies` started tools at index 1 and
placed `bodyIds[0]` in `targets`, which a UNION ignores. The helper now loops from
index 0 and supplies only `tools`; no `opBoolean` UNION carries `targets`. All body
IDs in every union array are consumed, and downstream `qCreatedBy` references use
the first body/returned loft span consistently.

The focused regression failed before the fix with:

```text
FAIL union orchestration: UNION opBoolean carries targets; the first tool body would not merge
FAIL union orchestration: INDEX_unionBodies does not iterate all bodyIds from index 0
FAIL union orchestration: INDEX_unionBodies still excludes bodyIds[0] from UNION tools
FAIL union orchestration: INDEX_unionBodies still supplies targets for a UNION
```

After the fix, `--review-tests` additionally reports `PASS union orchestration` and
`PASS operation parity`. Operation parity extracts the FeatureScript union/cut stage
sizes and compares them with the Python builders' actual `fuse_all`, `cut_all`, and
direct-cut call graphs. The regression also checks:

- every UNION is tools-only;
- `INDEX_unionBodies` loops over all body IDs;
- the shared union arrays match the FeatureScript calls;
- initial union bodies used later as subtraction targets appear after the union;
- subtraction targets match the audited downstream contract;
- `INDEX_loft` unions all spans and returns `spanIds[0]`;
- the tip carrier's returned first span is the first `tabUnion` tool;
- both skin loft returns feed their hollow subtraction.

### Critical connectivity and bearing-plane corrections

The whole-change review reproduced three defects with solid counts and measured
sections:

- The proximal mirror had **3 solids**: the stadium through-cut over Y ±9.6 mm
  removed the central post, leaving the R1.9 bosses disconnected. Source Y sections
  show central post material near the origin and at Y ±4.5–7.5 mm.
- The intermediate mirror had **6 solids**: the channel box covered the measured
  bridge at X 7.8–13, Z -1.45–1.05 through all Y. Source sections at Y=0 show a
  single material loop spanning X 6.365–23.5 and Z -7.968–7.5; Y=±4 and ±7.5 also
  remain connected.
- The distal bearing was cut with `extrudeYZ`, creating an X-slot. The measured
  inner wires are XZ stadiums at Y ±4.35 mm with the bearing axis along Y.

The fixes are derived from those wires and connectivity:

- Proximal base: keep the central core; cut R2.9 stadium pockets only in the two
  side plates (Y 3.5–4.35 and -4.35–-3.5); start the R1.9 bosses at Y ±3.5 so they
  overlap the retained core.
- Intermediate: replace the coarse link profiles with measured outer-wire polygons;
  remove the destructive through-channel; cut the pivot bore, distal stadium, and
  two measured recesses after fusing the bridge; add measured R4.1 boss cylinders
  and end-lug polygons, then cut the outer pin bore and trim only the outer boss
  envelope.
- Distal: replace the X-slot with R2.9 flattened XZ stadium pockets swept along Y
  at ±3.5–4.35 mm, retain the central core, and start the bosses at Y ±3.5.

The new hard gate failed before these fixes with:

```text
FAIL solid count: orcaIndexProximalBody: mirror has 3 solids; every delivered feature must have exactly one
FAIL solid count: orcaIndexIntermediateBody: mirror has 6 solids; every delivered feature must have exactly one
```

After the fixes, `comparison_stats.json` records `model_solid_count = 1` for all six
features, and `PASS solid count` is required. A separate bearing-plane parity gate
requires the FeatureScript XZ pockets and matching Python `prism_xz` pockets, and
rejects any `extrudeYZ`/`prism_yz(stadium` regression.

Final corrected source-fidelity deviations are:

- Proximal body: 4683.602097192520 mm³, **-20.97549486671281%**.
- Intermediate body: 3144.711296612147 mm³, **-4.520751064039504%**.
- Distal body: 2352.677598256681 mm³, **-10.98651022760808%**.

### Required linter gates

```bash
python3 examples/orca/tools/run_lint.py index-check -- check examples/orca/fingers/index/orca-index-finger.fs
```

```text
run 105-index-check -> exit 0
1 files, 1 ok, 0 failed
```

```bash
python3 examples/orca/tools/run_lint.py index-lint -- lint examples/orca/fingers/index/orca-index-finger.fs --std onshape-std-library-mirror --max-warnings 0
```

```text
run 106-index-lint -> exit 0
1 file(s): 0 error(s), 0 warning(s), 0 info
```

An earlier semantic run (`049-index-lint`) correctly failed for one unused
constant; that declaration was removed. Runs 105/106 are the final module bytes after the connectivity, bearing-plane, UNION, and earlier review fixes.

## Generated comparison artifacts

Under `examples/orca/fingers/index/visual/`:

- `comparison_stats.json` — full-precision source/model volumes, source solid
  counts, extractor tight and independent tight boxes, source-fidelity deviations
  and tolerances, plus independent intended-mirror expected volumes/bboxes, tight
  regression deltas, and the hard per-feature model solid count (always 1).
- `compare.html` — table and embedded section overlays.
- `compare_orcaIndexProximalBody.svg` — mid-Y XZ section.
- `compare_orcaIndexProximalSkin.svg` — measured middle-Z XY section.
- `compare_orcaIndexIntermediateBody.svg` — mid-Y XZ section.
- `compare_orcaTipCarrier.svg` — joint-near X YZ section.
- `compare_orcaIndexDistalBody.svg` — mid-Y XZ section.
- `compare_orcaIndexDistalSkin.svg` — measured middle-Z XY section.

All six SVG files parse as XML. They were also rasterized for visual self-review;
orange is STEP and dashed blue is the mirrored construction.

## Verification boundary and concerns

FeatureScript 3132 source review, parser/conformance checking, strict semantic lint,
OpenCASCADE default-parameter reconstruction, numerical comparison, and section
visual review are complete. **Onshape static analysis and Part Studio regeneration
were not run**, and no Onshape writes were made. The 4.5 mm distal-skin boundary
and beyond-limit rejection were tested in the mirror. The tools-only UNION helper and
operation-stage parity are covered statically and in the mirror; actual Onshape
boolean attribution for the returned first body remains to be regenerated. Other
non-default parameters, repeated instances, boolean robustness, exact loft behaviour,
and manufacturing fit therefore remain to be tested in a Feature Studio/Part Studio. The remaining
source-fidelity deviations (proximal -20.98%, intermediate -4.52%, distal -10.99%) and documented
topology simplifications must be reviewed before using these parts for fabrication.
