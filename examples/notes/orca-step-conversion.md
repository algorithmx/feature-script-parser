# ORCA STEP → FeatureScript conversion — work note

- **Date:** 2026-12-11
- **Source:** [`examples/orca/ORCA_v1.step`](../orca/ORCA_v1.step) — `d34b5e7b51ff1b01765a02505de76bf3fd2babebd12bd7dd8e13d8014d49cf41`, 41,262,983 bytes
- **STEP header:** `AUTOMOTIVE_DESIGN { 1 0 10303 214 3 1 1 }`, written by ST-DEVELOPER v20.1 / Autodesk Translation Framework v14.4
- **Target module:** [`examples/orca/orca-hand-core.fs`](../orca/orca-hand-core.fs) (FeatureScript 3132, `onshape/std/common.fs` 3132.0)
- **Status:** phase 1 delivered and linter-verified; no live Onshape run yet. See *Verification status*.

This is the running work note for a large, multi-phase conversion. It records what
was measured, what was modelled, what was deliberately left out, and what comes
next. Every linter invocation is recorded under
[`examples/orca/linter-logs/`](../orca/linter-logs/INDEX.md).

---

## 1. How the model was loaded and measured

| Tool | Version | Use |
|---|---|---|
| OpenCASCADE bindings (`cadquery-ocp`, `OCP`) | 8.0.1.1 | STEP reading, XCAF assembly traversal, B-rep measurement |
| `fscript` | 0.1.0 | parse + semantic lint gate |
| Python | 3.13 (isolated venv, outside the repository) | measurement scripts |

Reading used `STEPCAFControl_Reader` with name mode on, then walked the XCAF
label tree through `XCAFDoc_ShapeTool` (`GetFreeShapes` → `GetReferredShape` →
`GetComponents`). Names come from `TDataStd_Name`; local geometry comes from
`GetShape` on the referred definition label; placements come from
`XCAFDoc_ShapeTool.GetLocation`.

Measurements quoted below are from `BRepGProp` (volume/area), `BRepBndLib`
(bounding boxes), `BRepAdaptor_Surface` (planes/cylinders/tori and their axes),
and planar sections through the solids. All units are millimetres, matching the
STEP file.

---

## 2. What the model is

`ORCA_v1.step` is **not a part — it is a complete robotic hand assembly**,
`AssemblyHand_ORCA_v1 v30`:

- **185 product definitions**, **181 manifold solids**, **810 instance nodes** in
  the XCAF tree.
- Overall envelope: `x [-56.72, 115.21]`, `y [-61.65, 88.46]`,
  `z [-46.49, 293.27]` — about **172 × 150 × 340 mm**.
- The hand points along **+Z** (fingertips reach z ≈ 293); the palm sits near
  z ≈ 143; the base/towers occupy z ≈ -46 … 113.

Top-level subsystems (instance placement relative to the assembly root):

| Subsystem | Translation (mm) | Rotation (quaternion x,y,z,w) | Global bbox |
|---|---|---|---|
| `CarpalsAssembly v18` | 38.63, -5.30, 143.25 | 0.0872, 0, 0, 0.9962 (~10° about X) | [-12.9,-39.6,91.6] … [91.7,22.1,196.2] |
| `Assembled v44` (base, towers, hulls, actuators) | 0, 0, 0 | identity | [-7.9,-54.0,-46.5] … [89.1,54.0,112.9] |
| `ThumbFingerAssembly v37` | 10.42, 14.49, 133.33 | 0.2756, -0.1059, -0.6433, 0.7064 | [-56.7,0.7,116.0] … [63.2,88.5,282.3] |
| `IndexFinger v20` | 14.54, -11.57, 188.00 | 0.5640, 0.5253, -0.4734, 0.4266 | [3.9,-23.7,163.0] … [29.4,49.7,282.7] |
| `MiddleFinger v28:2` | 38.63, -13.99, 192.49 | 0.5417, 0.5417, -0.4545, 0.4545 | [28.1,-54.7,167.6] … [49.2,32.7,293.3] |
| `MiddleFinger v28:1` | 61.89, -10.59, 183.69 | 0.5026, 0.5741, -0.4625, 0.4515 | [50.9,-61.7,158.8] … [81.4,24.9,279.2] |
| `PinkyFinger v17` | 84.62, -3.42, 170.89 | 0.4287, 0.6144, -0.4556, 0.4808 | [71.3,-57.6,146.4] … [115.2,25.0,247.0] |
| `WristBearring v1` | 74.73, 0, 104.87 | -0.4545, 0.5417, -0.4545, 0.5417 | [72.2,-6.5,98.4] … [77.2,6.5,111.4] |
| `TableTennis v4` (payload ball) | 11, 40, 230 | identity | [-9,20,210] … [31,60,250] |

### 2.1 Carpals / palm subtree (phase-1 focus)

```
CarpalsAssembly v18
├── R-Carpals v8                     (2 solids: drive gear + palm body)
│   ├── 42_teeth v9                  (drive gear, axis mounted along X)
│   └── (palm body)
└── CarpalsSkin v30
    └── 23_teeth_new v2              (pinion, axis along Z)
```

Measured geometry:

| Piece | Volume (mm³) | Faces | Local bbox (mm) | Notes |
|---|---|---|---|---|
| Palm body | 67,820.1 | 383 | [-51.47,-31.46,-48.13] … [53.07,22.78,52.57] | organic bracket, many angled faces |
| `42_teeth v9` | 1,499.3 | 284 | [-13.12,-13.14,-0.2] … [13.12,13.14,6.0] | annular 42-tooth gear |
| `CarpalsSkin v30` | 25,863.8 | 119 | [-39.22,-31.46,-50.01] … [51.12,22.61,52.57] | mostly B-spline shell |
| `23_teeth_new v2` | 1,701.4 | 346 | [-11.09,-11.09,-6.0] … [11.09,11.09,7.2] | pinion with bore |

Interfaces and relationships:

- The **42-tooth gear** instance sits at local translation `(32.0, -1.44, -38.72)`
  with rotation quaternion `(0, -0.7071, 0, 0.7071)` (a 90° turn that puts its
  axis along **-X**). Its disc spans local `x 26.0 … 32.2`, i.e. it is recessed
  into the palm's side face.
- The **23-tooth pinion** sits under the skin at `(0, 0, 27)`, axis along **Z**.
- The palm body's bounding box minimum corner is `(-51.47, -31.46, -48.13)`.
- `R-Carpals` also contains a second solid that is the gear itself; the XCAF
  product therefore reports two solids.

### 2.2 Base / towers / hulls

| Piece | Volume (mm³) | Faces | Local bbox (mm) |
|---|---|---|---|
| `BottomTower v74` | 102,665.5 | 1,555 | [-5.01,-43.31,-46.69] … [105.51,43.31,46.69] |
| `R-TopTower v11` | 91,818.1 | 288 | [-54.0,-48.5,-15.33] … [54.0,48.5,46.07] |
| `Hull v32` | 14,313.4 | 183 | [39.0,-41.15,-110.85] … [48.0,41.15,1.24] |
| `Bearing_Cap_MK3 v3` | 385.5 | 19 | [-13.0,-39.53,19.67] … [20.93,-35.82,48.0] |

The base carries four tendon actuators (`MX-330Assembly` ×4 and
`MX-330Assembly v18(Mirror)` ×4, each an XC-330 servo plus a
`SpoolAssembly`/`SpoolAssemblyBigNew` of `BaseSpool`, `Ratchet`, `SpoolCover`)
and one `XC430Assembly` with a `Pulley_Base`. Twelve `PCB_Connector v4`
instances and two `Bearing_Cap_MK3` close out the base.

### 2.3 Fingers

Five finger chains, all built from repeated phalanx parts (`*-PP-Assembly`,
`AP-Assembly`, `FingerTipAssembly`, `4x8x3 v3` brackets, `* Skin` covers):
thumb, index, two middle instances, pinky. Each finger is 25–30 solids.
The repeated structure makes them good candidates for one parametric finger
feature reused five times (phase 2).

---

## 3. Scope decision

A face-exact parametric recreation of the whole hand is a multi-week effort:
the palm, towers and skin are organic castings with hundreds to ~1500 faces
each, and much of the assembly is vendor hardware (Dynamixel servo cases, horns
and idlers, McMaster-Carr screws/nuts/washers, a table-tennis ball).

Agreed scope: **core structural system**, starting at the **palm + carpals**.
Vendor parts are omitted or reduced to reference bodies in later phases.

### Phases

| Phase | Content | Status |
|---|---|---|
| 0 | Load STEP, traverse assembly, measure key parts | **done** |
| 1 | Drivetrain gears + carpal core blank; linter-log harness | **delivered, lint-clean** |
| 2 | One parametric finger chain, reused for index/middle/ring/pinky | in progress — shared standoff exact |
| 3 | Spool / ratchet tendon actuator | **in progress** — ratchet ring exact, pulley flange close |
| 4 | Replace the carpal blank with a lofted or traced palm profile; add skin | pending |
| 5 | Towers, hulls, wrist bearing, base brackets | pending |
| 6 | Onshape static analysis + monitored regeneration | pending |

---

## 4. Phase 1 modelling contract

### 4.1 `orcaGear42`

- **Source:** `42_teeth v9`, measured directly.
- **Parameters:** tooth count (42), tip diameter (26.274 mm), root diameter
  (24.710 mm), bore diameter (18.200 mm), thickness (6.200 mm).
- **Measured basis:** tip radius 13.137, root radius 12.355, tip land 2.2° inside
  an 8.571° pitch (26%); the top-face outer wire spans r 12.355…13.137. The real
  inner boundary is a 4-lobed opening spanning r 8.100…10.100, replaced by a
  plain Ø18.2 bore (radius 9.1) that is the circular volume equivalent: the
  modelled volume lands within about 3% of the measured 1,499 mm³.
- **Construction:** closed chorded tooth outline in a world-XY sketch, blind
  extrude along +Z, subtract a through-bore cylinder.
- **Assumptions / deviations:** lands drawn as chords (sagitta < 0.002 mm);
  tooth flanks are straight instead of the measured arc/tangent form; the bottom
  toroidal edge rounding (major 6.48, minor 1.0) is omitted; the lobed bore is
  simplified to a circle.

### 4.2 `orcaPinion23`

- **Source:** `23_teeth_new v2`.
- **Parameters:** tooth count (23), tip diameter (14.212 mm), root diameter
  (12.606 mm), bore diameter (4.000 mm), thickness (7.000 mm).
- **Measured basis:** a Z sweep of the solid shows the toothed rim spans
  r 2.0…7.106 over z 0.2…7.2 (so this feature models only that rim). Below it
  the part continues as a Ø12.6 hub (z -6.0…-1.2) with a Ø20.5 flange near
  z ≈ -0.8…0.
- **Deviations:** flanks approximated by straight lines; the lower hub, the
  flange and the tooth-end arcs are not reproduced. This feature is therefore a
  partial reconstruction, unlike `orcaGear42`.

### 4.3 `orcaSpacer8x4x3`

- **Source:** `4x8x3 v3`, used ten times across the finger chains.
- **Parameters:** outer diameter (8 mm), thickness (3 mm), bore diameter (4 mm),
  recess diameter (7.6 mm), recess depth (0.1 mm).
- **Measured basis:** bounding box `[-4,-4,-1.5] … [4,4,1.5]`, volume 107.1 mm³,
  12 faces. The top/bottom faces are two annuli each (rims at r 3.8–4.0 and hubs
  at r 2.0–2.2) plus an annular floor at z = ±1.4 spanning r 2.2–3.8. Lateral
  cylinders R4.0, R3.8, R2.2, R2.0 (all axes Z).
- **Construction:** Ø8 × 3 cylinder centred on the origin, subtract the Ø4
  through bore and the two 0.1 mm face recesses in one batched boolean.
- **Verification:** analytic volume π(4²−2²)·3 − 2·π(3.8²−2.2²)·0.1 =
  **107.06 mm³**, against the measured **107.1 mm³**.
- **Deviations:** none known; this part is reproduced essentially exactly.

### 4.4 `orcaRatchetRing`

- **Source:** `RatchetRing-combined v8`, from the spool assembly.
- **Parameters:** outer diameter (21 mm), bore tip diameter (17.906 mm), bore
  root diameter (16.324 mm), tooth count (30), root offset angle (4.83°),
  thickness (2 mm).
- **Measured basis:** all 62 faces are planar except the outer cylinder. The
  bottom/top faces carry a 60-segment internal profile: 30 tips at r 8.953 every
  12°, roots at r 8.162 offset 4.83° past each tip.
- **Construction:** outer circle plus the traced 60-gon bore in one sketch,
  extruded as a ring.
- **Verification:** model volume **234.5 mm³** vs measured **234.52 mm³**
  (bbox identical). Exact.

### 4.5 `orcaPulleyFlange`

- **Source:** `Pulley_Base v9`, from the XC430 pulley assembly.
- **Parameters:** outer diameter (20.5 mm), thickness (7 mm), central bore size
  (9.5 mm) with corner radius (1.0 mm), bolt holes Ø2.4 on a Ø16 circle, four
  Ø2.0 holes at ±3.75 mm, counterbores Ø3.9 × 3.3 mm deep.
- **Measured basis:** all thirteen cylindrical faces of the STEP solid are
  reproduced: outer R10.25, 4×R1.95 counterbores, 4×R1.2 bolt holes, 4×R1.0
  small holes. The back face shows the rounded-square 9.5 bore with R1.0 corners.
- **Deviations:** the real front opening is a *flared* shape (the front wire
  merges the square with the four counterbores through connecting lines); this
  slice uses plain counterbores. Modelled volume **1460.5 mm³** vs measured
  **1395.5 mm³** (+4.7%). The STEP axis is Y; the feature builds along Z,
  centred on the origin.

### 4.6 `orcaCarpalBlank`

- **Purpose:** occupy the measured palm envelope so the core system has a body
  to attach to while fidelity work continues.
- **Parameters:** width 104.54 mm (X), depth 54.24 mm (Y), height 100.70 mm (Z),
  corner radius 6 mm.
- **Placement:** bounding-box minimum corner at `(-51.47, -31.46, -48.13)` mm,
  matching the measured palm body.
- **Explicit limitation:** this is a **bounding-envelope stand-in**. The real
  `R-Carpals` palm body is an organic 383-face bracket with ribs, pockets and
  angled faces. Phase 4 replaces it with a traced/lofted reconstruction.

---

## 5. Linter logging

Every `fscript` invocation for this conversion is recorded by
[`examples/orca/tools/run_lint.py`](../orca/tools/run_lint.py):

```
python3 examples/orca/tools/run_lint.py <slug> [-- <fscript args>]
```

Each run writes `examples/orca/linter-logs/<NNN>-<slug>/` containing
`command.txt`, a byte snapshot of every input file (`input-<name>` inside the run
directory, from run 011 onward), `stdout.txt`, `stderr.txt`, `exit-code.txt`, and
a rendered `report.md`. An `INDEX.md` table is appended. Runs 001–010 predate
the per-run snapshot change; their inputs were copied to a shared `_inputs/`
folder that has since been removed, so for those early runs the input is
identified by the recorded command and the module state at that iteration.
Recorded runs:

| Run | Slug | Command | Exit |
|---:|---|---|---:|
| 001 | harness-check | `check examples/example-01-hex-bolt.fs` | 0 |
| 002 | gear-iter1-check | `check examples/orca/orca-hand-core.fs` | 0 |
| 003 | gear-iter1-lint | `lint … --std onshape-std-library-mirror --max-warnings 0` | 0 |
| 004 | core-iter2-check | `check examples/orca/orca-hand-core.fs` | 0 |
| 005 | core-iter2-lint | `lint … --std onshape-std-library-mirror --max-warnings 0` | 0 |
| 006 | core-iter3-check | `check examples/orca/orca-hand-core.fs` | 0 |
| 007 | core-iter3-lint | `lint … --std onshape-std-library-mirror --max-warnings 0` | 0 |
| 008 | core-iter3-json | `lint … --std onshape-std-library-mirror --format json` | 0 |
| 009 | core-iter4-check | `check examples/orca/orca-hand-core.fs` | 0 |
| 010 | core-iter4-lint | `lint … --std onshape-std-library-mirror --max-warnings 0` | 0 |
| 011 | core-final-gate | `lint examples/orca/orca-hand-core.fs --std onshape-std-library-mirror --max-warnings 0` | 0 |
| 012 | r2-ring-check | `check examples/orca/orca-hand-core.fs` | 0 |
| 013 | r2-ring-lint | `lint … --std onshape-std-library-mirror --max-warnings 0` | 0 |
| 014 | r2-pulley-check | `check examples/orca/orca-hand-core.fs` | 0 |
| 015 | r2-pulley-lint | `lint … --std onshape-std-library-mirror --max-warnings 0` | 0 |
| 016 | r2-final-gate | `lint … --std onshape-std-library-mirror --max-warnings 0` | 0 |
| 017 | r3-offsets-check | `check examples/orca/orca-hand-core.fs` | 0 |
| 018 | r3-offsets-lint | `lint … --std onshape-std-library-mirror --max-warnings 0` | 0 |
| 019 | r3-final-gate | `lint … --std onshape-std-library-mirror --max-warnings 0` | 0 |
| 020 | r4-onshape-visual-gate | `lint … --std onshape-std-library-mirror --max-warnings 0` | 0 |
| 021 | r4-final-verification | `lint … --std onshape-std-library-mirror --max-warnings 0` | 0 |

The default command (used when no `--` section is given) is
`lint examples/orca/orca-hand-core.fs --std onshape-std-library-mirror --max-warnings 0`.

---

## 6. Verification status

**Level 4 — regenerated and visually checked in Onshape (round 4).** The
committed module (sha256 `90eeffaa…`) was inserted into the new **Part Studio
16**, where all six features regenerated into **six parts** with no runtime
errors. The instances use verified, non-overlapping review offsets; the Top,
Front and Right construction planes are hidden in the captures. This corrects
the earlier Part Studio 15 visualization, whose instances overlapped. Existing
Part Studios were not edited. Evidence:
[`orca-onshape-verification.md`](orca-onshape-verification.md#6-round-4--clean-non-overlapping-part-studio-visualization),
[`overview`](../orca/visual/onshape-part-studio-16-overview.png) and
[`detail`](../orca/visual/onshape-part-studio-16-detail.png).

**Level 3 — analyzed in Feature Studio (static analysis passed).**
`examples/orca/orca-hand-core.fs` passes `fscript check` and
`fscript lint --std onshape-std-library-mirror --max-warnings 0` with
0 errors / 0 warnings / 0 info (JSON gate: empty `file_errors` and
`truncated_files`, run 008). Onshape compiled the exact bytes in Feature
Studio 1 on 2026-12-11 and reported **zero notices**, both before and after
round 2 (captures `runs/onshape/captures/orca-hand-core.json` and
`…-orca-hand-core-r2.json`; the latter covers the 782-line, six-feature
module, sha256 `58496da8…`). Buffers were restored afterwards. Details and the
Onshape-vs-linter divergence survey are in
[`orca-onshape-verification.md`](orca-onshape-verification.md).

Process hygiene check
(`grep -nE "TODO|FIXME|\.\.\.|debug|println|startTimer|printTimer"`) is clean.

An offline geometric mirror of every feature was also measured against the
STEP solids: gear 42 within 2.9%, spacer within 0.5% (bbox identical), pinion
partial by design (−47%), blank an envelope (+730%). Overlays and numbers are in
[`orca-visual-comparison.md`](orca-visual-comparison.md) and
[`examples/orca/visual/compare.html`](../orca/visual/compare.html).

Not yet done: boundary-value and regression-matrix testing. Static analysis
cannot exercise the booleans, the fillet, or runtime precondition checks, and
the offline mirror uses OpenCASCADE rather than Onshape's kernel.

Known limitations of the current slice are listed in section 4. In particular
`orcaCarpalBlank` is an envelope, not the as-designed casting.

---

## 7. Next actions

1. Phase 2: extract one finger chain (proximal, tip, skin, bracket, fasteners)
   and express it as a single parametric feature; reuse for the other fingers.
2. Phase 3: model `BaseSpool` / `Ratchet` / `SpoolCover` from the spool assembly.
3. Phase 4: improve section extraction (ordered wires) and replace the carpal
   blank with a traced profile or a loft between measured sections.
4. Phase 6: static analysis, regeneration and a clean Part Studio visualization
   are complete; remaining verification is the boundary/regression matrix.

---

## 8. Approved direction C — PinkyFinger v17 design

**Scope selected by the user:** reconstruct one complete finger chain rather than
more actuator parts. The reference is **`PinkyFinger v17`**, which shares the
same proximal/intermediate/tip architecture with the other non-thumb fingers.
The thumb is excluded because its mechanics differ.

### Source hierarchy and unique geometry

```
PinkyFinger v17
├── P-PP-Assembly v16
│   ├── R-P-PP v22                 new proximal body
│   ├── P-PP-Skin v2               new proximal skin
│   └── 4x8x3 v3 (+ Mirror)        already modelled as orcaSpacer8x4x3
├── AP-Assembly v13
│   ├── R-AP-NoSensor v13          new intermediate body
│   └── 4x8x3 v3 (+ Mirror)        already modelled
└── FingerTipAssembly v26
    ├── DP-Free v10                new tip insert/carrier
    ├── R-IP v50                   new distal body
    ├── DP-Skin-Round v47          new rounded fingertip skin
    └── 4x8x3 v3 (+ Mirror)        already modelled
```

Six new part features are therefore required; the existing spacer is reused.
The completed round will contain **12 unique FeatureScript features**, not a
claim that the whole 181-solid assembly has been reconstructed.

### Modeling contract

- Extract each part in its own STEP definition frame: ordered planar-face wires,
  principal planes, cylindrical/conical/toroidal surfaces, sections, volume and
  bounding box.
- Prefer a prismatic or revolved reconstruction where the measured topology
  supports it. For spline-heavy phalanges and skins, use measured profiles or a
  small loft between measured sections; simplify ribs, small blends and surface
  texture rather than embedding thousands of traced points.
- Preserve overall envelope, articulation bores, joint interfaces and wall
  thicknesses before cosmetic detail. Every deviation must be listed next to the
  corresponding feature.
- Keep the existing six exported feature names and parameter keys unchanged.
  New features receive descriptive `orcaPinky*` names and independent dialog
  parameters with measured defaults.
- Geometry will first be reviewed in an exploded finger layout. If measured
  instance transforms can be represented reliably, a second, assembled pinky
  layout will place the same bodies using the STEP joint translations and
  rotations. No placement will be presented as measured unless verified.

### Verification and acceptance

1. Log every `fscript check` and `fscript lint` invocation with input snapshots.
2. Compile the exact committed bytes in Feature Studio 1 and require zero
   FeatureScript notices.
3. Compare each new model with its STEP solid: volume, bounding box and a
   representative section overlay. Report deviations numerically; do not hide
   partial reconstructions behind a clean lint result.
4. Regenerate each new feature in a clean Part Studio and require one solid per
   feature, no runtime errors, and readable overview/detail screenshots.
5. Update this work note and the Onshape/visual verification notes with evidence.

### Explicitly out of scope for this round

- The other four fingers, tendon routing, moving-joint simulation and the full
  hand assembly.
- Vendor fasteners, sensors and cosmetic surface texture.
- Claiming exact B-spline-equivalent skins when the delivered surface is a
  measured-profile approximation.

### Design self-review

No placeholders or contradictory scope remain. The six new features map
one-to-one to the hierarchy above; the existing spacer is reused rather than
duplicated. “Complete finger chain” means the three phalange groups and their
skins, not actuation or a kinematic assembly. Exploded review is required;
assembled placement is conditional on verified transforms.

### 8.1 Scope expansion — all five fingers delivered

The user subsequently asked for all five fingers, so the round was expanded to
**17 unique finger definitions**. Ring reuses the middle geometry; the thumb
reuses the pinky proximal body/skin; the pinky and middle share intermediate
and distal parts where STEP uses the same definitions.

| Module | Unique exports | Final logged gates | Review |
|---|---:|---|---|
| index | 6 (includes shared tip carrier) | 105 check / 106 lint | Approved after connectivity and bearing-plane fixes |
| middle/ring | 5 | 111 check / 112 lint | Approved after connectivity, boundary and polish fixes |
| pinky | 2 | 107 check / 108 lint | Approved after connectivity, slot, boss and probe fixes |
| thumb | 4 | 119 check / 120 lint | Approved after wall-range and evidence-hardening fixes |
| integrated | 17 | 121 check / 122 lint | Approved byte-exact polished rebuild |

Final integrated module: [`examples/orca/orca-fingers.fs`](../orca/orca-fingers.fs),
sha256 `ef4c1cdd9976d3c9ee0d56962fa243fcc14a059004397da91f184743ea3f992f`,
committed to Feature Studio 5 (`bd4b853cbf38d05a87ca8b9e`). Central inventory and
deviation table: [`examples/orca/fingers/README.md](../orca/fingers/README.md);
machine-readable audit: [`integration-report.json`](../orca/fingers/integration-report.json).

Every feature’s OpenCASCADE mirror produces exactly one valid single-shell solid.
The final logged gate is `162-all-fingers-live-final` (exit 0). **Onshape cloud
verification is complete:** Part Studio 18 has **17 parts**, and the final trapezial
body regenerated in Part Studio 23 with an empty notice group. Cloud execution also
caught and fixed a mixed-unit vector runtime error, thumb loft winding/self-intersection
failures, a disconnected cavity island, and non-manifold trapezial boolean topology.
Index/middle/pinky tools-only-UNION attribution is confirmed by their successful live
regeneration and downstream booleans. Remaining risk is boundary parameters beyond the
swept ranges, repeated instances, patterns and upstream topology edits.
