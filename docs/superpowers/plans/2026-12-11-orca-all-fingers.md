# ORCA All-Five-Fingers Reconstruction Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Reconstruct the unique geometry needed to review all five ORCA fingers, reusing shared parts and verifying every new feature with the project linter, geometric measurements, and Onshape regeneration.

**Architecture:** Four finger-scoped implementation tasks produce independent standalone modules and measurement reports. A final integration task de-duplicates shared definitions into one `orca-fingers.fs` module and performs Onshape and visual verification. Agents never edit each other's files or the existing six-feature core module.

**Tech Stack:** FeatureScript 3132, Onshape 3132, Python 3.13, OpenCASCADE 8.0.1, repository `fscript`, existing browser harness.

## Global Constraints

- Use the project skill `.agents/skills/featurescript-cad/SKILL.md` in every implementation and review task.
- Preserve `FeatureScript 3132;` and `import(path : "onshape/std/common.fs", version : "3132.0");` in standalone modules.
- Existing `orca-hand-core.fs` and its six exported feature names remain unchanged.
- Reuse shared geometry; do not export the same STEP definition under two names.
- Every new feature has measured defaults, `offsetX/Y/Z` translations, unique hierarchical operation IDs, and explicit cleanup of temporary sketches/tools.
- Top-level helpers and bound-spec constants use the owning finger prefix (`INDEX_`, `MIDDLE_`, `PINKY_`, or `THUMB_`) so integration cannot collide; the shared `orcaTipCarrier` is owned only by Task 2.
- All geometry simplifications and volume/bbox deviations are recorded per part.
- Every linter run goes through `examples/orca/tools/run_lint.py`; logs include input and output.
- No commits or pushes unless the user explicitly requests them.
- Do not edit existing Part Studios. Create a new all-fingers review Part Studio.
- The first layout is an exploded review. Assembled placement is claimed only after every instance transform is independently verified.
- Agent file ownership is exclusive. Shared files are modified only by the controller during Task 1 and Task 6.

---

### Task 1: Shared measurement extraction and concurrency-safe logging

**Files:**
- Modify: `examples/orca/tools/run_lint.py`
- Create: `examples/orca/tools/extract_finger_measurements.py`
- Create: `examples/orca/tools/check_finger_measurements.py`
- Create: `examples/orca/measurements/`

**Interfaces:**
- Produces: per-finger `measurements.json` files and a lock-protected linter logger for independent agents.

- [ ] Add an `fcntl.flock` lock around run-index allocation, run-directory creation, and `INDEX.md` append in `run_lint.py`.
- [ ] Run four default linter invocations in parallel and verify four unique directories and four valid index rows.
- [ ] Implement XCAF extraction for each assigned source definition: volume, bbox, surfaces, ordered planar wires, cylindrical/conical/toroidal surfaces, and three sections per principal axis.
- [ ] Validate every assigned record with `check_finger_measurements.py`; require positive volume, ordered bbox, all section axes, and exact source-name coverage.

### Task 2: Index finger module and shared tip carrier

**Files:**
- Create: `examples/orca/fingers/index/orca-index-finger.fs`
- Create: `examples/orca/fingers/index/measurements.json`
- Create: `examples/orca/fingers/index/build_visual_comparison.py`
- Create: `examples/orca/fingers/index/WORK_NOTE.md`

**Interfaces:**
- Owns `R-I-PP v44`, `I-PP-Skin v3`, `R-AP-NoSensor v17`, `DP-Free v10`, `R-IP v49`, and `DP-Skin-Round v46`.
- Produces `orcaIndexProximalBody`, `orcaIndexProximalSkin`, `orcaIndexIntermediateBody`, `orcaTipCarrier`, `orcaIndexDistalBody`, and `orcaIndexDistalSkin`.

- [ ] Invoke `featurescript-cad` and `superpowers:test-driven-development`; read the modeling, advanced-geometry, and verification references needed for the chosen operations.
- [ ] Extract the six assigned definitions and write failing volume/bbox comparison cases before the builders.
- [ ] Reconstruct each part from measured profiles, articulation bores and thicknesses. Use measured-section lofts only for demonstrated non-prismatic spans; record every spline simplification.
- [ ] Mirror each construction in the local comparison tool and report numerical volume/bbox deviations.
- [ ] Run `run_lint.py index-check -- check examples/orca/fingers/index/orca-index-finger.fs` and `run_lint.py index-lint -- lint examples/orca/fingers/index/orca-index-finger.fs --std onshape-std-library-mirror --max-warnings 0`; require exit 0.
- [ ] Write the work note with measured values, simplifications, commands and results. Do not edit shared notes or other finger files.

### Task 3: Middle and ring finger module

**Files:**
- Create: `examples/orca/fingers/middle/orca-middle-finger.fs`
- Create: `examples/orca/fingers/middle/measurements.json`
- Create: `examples/orca/fingers/middle/build_visual_comparison.py`
- Create: `examples/orca/fingers/middle/WORK_NOTE.md`

**Interfaces:**
- Owns `R-M-PP v22`, `M-PP-Skin v39`, `R-AP-NoSensor v13`, `R-IP v50`, and `DP-Skin-Round v47`.
- Produces `orcaMiddleProximalBody`, `orcaMiddleProximalSkin`, `orcaMiddleIntermediateBody`, `orcaMiddleDistalBody`, and `orcaMiddleDistalSkin`.
- Ring (`MiddleFinger v28:2`) reuses these exact definitions with a different assembly transform; no duplicate ring part features.

- [ ] Invoke `featurescript-cad` and `superpowers:test-driven-development`; read the required references.
- [ ] Extract the five assigned definitions and write failing volume/bbox comparison cases.
- [ ] Reconstruct all five parts with measured envelopes, bores, walls and thicknesses; record spline simplifications.
- [ ] Mirror constructions and report numerical deviations.
- [ ] Run the `middle-check` and `middle-lint` logged gates; require exit 0.
- [ ] Write the work note, including explicit middle/ring reuse. Do not edit shared files.

### Task 4: Pinky proximal module and chain reuse map

**Files:**
- Create: `examples/orca/fingers/pinky/orca-pinky-finger.fs`
- Create: `examples/orca/fingers/pinky/measurements.json`
- Create: `examples/orca/fingers/pinky/build_visual_comparison.py`
- Create: `examples/orca/fingers/pinky/WORK_NOTE.md`
- Create: `examples/orca/fingers/pinky/reuse-map.json`

**Interfaces:**
- Owns only `R-P-PP v22` and `P-PP-Skin v2`.
- Produces `orcaPinkyProximalBody` and `orcaPinkyProximalSkin`.
- Reuse map binds the pinky intermediate body to `orcaMiddleIntermediateBody`, tip carrier to `orcaTipCarrier`, distal body to `orcaMiddleDistalBody`, and distal skin to `orcaMiddleDistalSkin`.

- [ ] Invoke `featurescript-cad` and `superpowers:test-driven-development`; read the required references.
- [ ] Extract the two owned definitions and write failing volume/bbox comparison cases.
- [ ] Reconstruct both parts with measured envelopes, bores, walls and thicknesses; record spline simplifications.
- [ ] Mirror constructions and report numerical deviations.
- [ ] Run the `pinky-check` and `pinky-lint` logged gates; require exit 0.
- [ ] Write the work note and reuse map. Do not implement shared intermediate/tip parts locally.

### Task 5: Thumb module

**Files:**
- Create: `examples/orca/fingers/thumb/orca-thumb-finger.fs`
- Create: `examples/orca/fingers/thumb/measurements.json`
- Create: `examples/orca/fingers/thumb/build_visual_comparison.py`
- Create: `examples/orca/fingers/thumb/WORK_NOTE.md`
- Create: `examples/orca/fingers/thumb/reuse-map.json`

**Interfaces:**
- Owns `R-T-AP-NoSensor v12`, `T-TP-Exp v52`, `R-T-DP-NoSensor v19`, and `T-DP-Skin v24`.
- Produces `orcaThumbMetacarpalBody`, `orcaThumbTrapezialBody`, `orcaThumbDistalBody`, and `orcaThumbDistalSkin`.
- Reuses `orcaPinkyProximalBody` and `orcaPinkyProximalSkin` for the thumb's `P-PP-Assembly v16`.

- [ ] Invoke `featurescript-cad` and `superpowers:test-driven-development`; read the required references.
- [ ] Extract the four owned definitions and write failing volume/bbox comparison cases.
- [ ] Reconstruct all four parts with measured envelopes, bores, walls and thicknesses; record spline simplifications.
- [ ] Mirror constructions and report numerical deviations.
- [ ] Run the `thumb-check` and `thumb-lint` logged gates; require exit 0.
- [ ] Write the work note and reuse map. Do not duplicate the pinky proximal parts.

### Task 6: Integrated module and all-five-fingers Onshape review

**Files:**
- Create: `examples/orca/orca-fingers.fs`
- Create: `examples/orca/fingers/integration-report.json`
- Modify: `examples/notes/orca-step-conversion.md`
- Modify: `examples/notes/orca-onshape-verification.md`
- Modify: `examples/notes/orca-visual-comparison.md`
- Create: `examples/orca/visual/onshape-all-fingers-overview.png`
- Create: `examples/orca/visual/onshape-all-fingers-detail.png`

**Interfaces:**
- Consumes: the four standalone modules and both reuse maps.
- Produces: 17 unique finger features plus the existing six core features (23 unique features total).

- [ ] Concatenate the standalone modules below one header, preserving their exported names and verifying no duplicate top-level declarations or Standard Library collisions.
- [ ] Run `all-fingers-check`, `all-fingers-lint`, and a process-hygiene scan through the logged gate; require exit 0 and no stray debugging or unfinished-work markers.
- [ ] Compile the exact integrated bytes in Feature Studio 1 and require zero notices and committed-source equality.
- [ ] Create a clean all-fingers Part Studio and regenerate each of the 17 unique features once at default geometry parameters with non-overlapping offsets.
- [ ] Verify every source definition is represented exactly once in the integrated review. Middle/ring reuse and shared pinky/thumb/tip definitions must be documented.
- [ ] Capture real Onshape overview and detail screenshots with construction planes hidden. Use exploded chain groups; do not claim assembled transforms without independent verification.
- [ ] Update all three notes with module hash, element id, counts, deviations, screenshots and remaining approximations. Run the final logged linter gate and validate the integration JSON and PNGs.

## Plan self-review

- All five fingers are covered; ring reuses middle geometry instead of duplicating it.
- Seventeen unique finger definitions have exactly one owner each.
- Shared pinky/thumb proximal parts and shared intermediate/tip parts are represented by explicit reuse maps.
- Agent-owned files do not overlap; only Tasks 1 and 6 touch shared infrastructure.
- Every implementation task requires the project FeatureScript skill, measured evidence, and logged lint gates.
- Onshape regeneration is separate from static analysis, and no unsupported exact-geometry or assembly claims are permitted.
- No commit steps are prescribed.
