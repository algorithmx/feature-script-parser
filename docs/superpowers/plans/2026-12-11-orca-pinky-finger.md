# ORCA Pinky Finger Reconstruction Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add the six unique PinkyFinger v17 parts to the FeatureScript model and verify them geometrically and in Onshape, producing 12 unique features total.

**Architecture:** Measure each STEP definition in its local frame with OpenCASCADE, persist the evidence as JSON, and build one FeatureScript feature per part in `orca-hand-core.fs`. Use measured prismatic profiles where topologically justified and small measured-section lofts for spline-heavy bodies/skins. Mirror each construction in the existing visual-comparison tool, then regenerate the exact committed FeatureScript in Onshape.

**Tech Stack:** FeatureScript 3132, Onshape 3132, Python 3.13, OpenCASCADE (`cadquery-ocp` 8.0.1), repository `fscript` linter, existing Onshape browser harness.

## Global Constraints

- Preserve `FeatureScript 3132;` and `import(path : "onshape/std/common.fs", version : "3132.0");`.
- Preserve the existing six exported feature names and their parameter keys.
- Reuse `orcaSpacer8x4x3`; do not create another `4x8x3` feature.
- New exported names begin with `orcaPinky` and map one-to-one to the six source definitions.
- A complete finger chain means proximal body+skin, intermediate body, tip carrier, distal body and distal skin. It does not include tendons, vendor fasteners, sensors, or a kinematic simulation.
- Prefer measured envelopes, articulation bores, joint interfaces and wall thicknesses over cosmetic spline detail.
- Every simplification and every volume/bbox deviation must be written in `examples/notes/orca-step-conversion.md`.
- Run every linter invocation through `examples/orca/tools/run_lint.py` so input and output are recorded.
- Do not commit or push unless the user explicitly requests it.
- Do not modify existing Part Studios. Create a new Part Studio for the finger review.
- Exploded review is required. Assembled placement is allowed only after instance transforms are independently verified.

---

### Task 1: Persistent measurement and acceptance-test harness

**Files:**
- Create: `examples/orca/tools/extract_pinky_finger.py`
- Create: `examples/orca/tools/check_pinky_measurements.py`
- Create: `examples/orca/measurements/pinky-finger.json`

**Interfaces:**
- Consumes: `examples/orca/ORCA_v1.step`, OpenCASCADE XCAF labels.
- Produces: `pinky-finger.json` with one record for each of `R-P-PP v22`, `P-PP-Skin v2`, `R-AP-NoSensor v13`, `DP-Free v10`, `R-IP v50`, and `DP-Skin-Round v47`.

- [ ] **Step 1: Implement the read-only extractor**

Use the same XCAF traversal as `build_visual_comparison.py`. For each part record:

```python
PART_NAMES = (
    "R-P-PP v22", "P-PP-Skin v2", "R-AP-NoSensor v13",
    "DP-Free v10", "R-IP v50", "DP-Skin-Round v47",
)
SECTION_AXES = ("x", "y", "z")
SAMPLES_PER_EDGE = 9
```

Each JSON record contains `name`, `volume_mm3`, `bbox_mm`, `surface_counts`,
`planes`, `cylinders`, `sections`, and `ordered_planar_wires`.

Sections must contain three evenly spaced cuts per principal axis, with every edge sampled at nine parameters. Ordered wires must use `BRepTools_WireExplorer`, not unordered section-edge chaining. Cylinder records include radius, axis direction and axis location; plane records include normal, location and area.

- [ ] **Step 2: Write the failing acceptance test**

```python
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DATA = ROOT / "examples/orca/measurements/pinky-finger.json"
EXPECTED = {
    "R-P-PP v22", "P-PP-Skin v2", "R-AP-NoSensor v13",
    "DP-Free v10", "R-IP v50", "DP-Skin-Round v47",
}

def main():
    records = json.loads(DATA.read_text())
    assert {r["name"] for r in records} == EXPECTED
    for r in records:
        assert r["volume_mm3"] > 0
        assert len(r["bbox_mm"]) == 6
        assert r["bbox_mm"][3] > r["bbox_mm"][0]
        assert r["bbox_mm"][4] > r["bbox_mm"][1]
        assert r["bbox_mm"][5] > r["bbox_mm"][2]
        assert len(r["sections"]) == 3
        assert all(r["sections"][axis] for axis in ("x", "y", "z"))
    print("6 PinkyFinger measurement records validated")

if __name__ == "__main__":
    main()
```

- [ ] **Step 3: Run the test before extraction**

Run: `python3 -I examples/orca/tools/check_pinky_measurements.py`
Expected: FAIL because `pinky-finger.json` does not exist.

- [ ] **Step 4: Extract and validate**

Run:

```bash
/tmp/orca-venv/bin/python -I examples/orca/tools/extract_pinky_finger.py
python3 -I examples/orca/tools/check_pinky_measurements.py
```

Expected: `6 PinkyFinger measurement records validated`.

---

### Task 2: Proximal body — `R-P-PP v22`

**Files:**
- Modify: `examples/orca/orca-hand-core.fs`
- Modify: `examples/orca/tools/build_visual_comparison.py`
- Modify: `examples/notes/orca-step-conversion.md`

**Interfaces:**
- Consumes: the `R-P-PP v22` measurement record.
- Produces: exported `orcaPinkyProximalBody` and comparison entry `orcaPinkyProximalBody`.

- [ ] **Step 1: Add a failing comparison case**

Add the STEP reference volume/bbox from `pinky-finger.json` to `STEP_REF` and register `orcaPinkyProximalBody` in the model list before implementing its builder. Run the comparison and require failure with a missing-model error.

- [ ] **Step 2: Implement the measured FeatureScript body**

Create the feature from the measured dominant profiles: use a closed sketch and blind extrude for prismatic spans, subtract every measured articulation bore with `opBoolean`, and delete temporary sketch bodies. Preserve `offsetX/Y/Z` using the existing translation convention. Use `opLoft` between measured sections only where the face evidence shows a non-prismatic span; verify its fields against `references/advanced-geometry.md` before use.

- [ ] **Step 3: Implement the OpenCASCADE mirror and run geometry checks**

Mirror the same profile, extrusion/loft and cuts in `build_visual_comparison.py`. Require a representative section overlay and record the exact volume/bbox deltas in the work note. A clean lint result without these measurements is not acceptance.

- [ ] **Step 4: Log the lint gates**

```bash
python3 examples/orca/tools/run_lint.py pinky-proximal-body-check -- check examples/orca/orca-hand-core.fs
python3 examples/orca/tools/run_lint.py pinky-proximal-body-lint
```

Expected: both exit 0 with no diagnostics.

---

### Task 3: Proximal skin — `P-PP-Skin v2`

**Files:**
- Modify: `examples/orca/orca-hand-core.fs`
- Modify: `examples/orca/tools/build_visual_comparison.py`
- Modify: `examples/notes/orca-step-conversion.md`

**Interfaces:**
- Consumes: `P-PP-Skin v2` sections and ordered wires.
- Produces: exported `orcaPinkyProximalSkin` and its comparison entry.

- [ ] **Step 1: Add the failing comparison case**

Register the measured STEP reference and require the comparison to fail before the builder exists.

- [ ] **Step 2: Reconstruct the skin**

Use a small measured-section loft for the outer shell and subtract the corresponding inner loft, preserving the measured open ends, joint clearance and wall thickness. If a reliable inner loft cannot be formed, model the measured outer envelope and state explicitly that the delivered skin is simplified, not hollow-geometry-equivalent.

- [ ] **Step 3: Verify geometry and log lint**

Run the same volume/bbox/section comparison and both logged linter gates. Record the approximation and numerical deviation. Require exit 0 from both linter commands.

---

### Task 4: Intermediate body — `R-AP-NoSensor v13`

**Files:**
- Modify: `examples/orca/orca-hand-core.fs`
- Modify: `examples/orca/tools/build_visual_comparison.py`
- Modify: `examples/notes/orca-step-conversion.md`

**Interfaces:**
- Consumes: `R-AP-NoSensor v13` measurements.
- Produces: exported `orcaPinkyIntermediateBody`.

- [ ] **Step 1: Add the failing comparison case**

Register the measured reference and require a missing-model failure.

- [ ] **Step 2: Reconstruct the body**

Build the measured intermediate profile, joint pin/bearing bores and thickness transitions. Use the same extrude/boolean/cleanup pattern as Task 2; use measured-section lofts only for demonstrated non-prismatic regions.

- [ ] **Step 3: Verify geometry and log lint**

Generate the comparison overlay, record deviations, and require both logged linter gates to exit 0.

---

### Task 5: Tip carrier and distal body — `DP-Free v10` and `R-IP v50`

**Files:**
- Modify: `examples/orca/orca-hand-core.fs`
- Modify: `examples/orca/tools/build_visual_comparison.py`
- Modify: `examples/notes/orca-step-conversion.md`

**Interfaces:**
- Consumes: the `DP-Free v10` and `R-IP v50` records.
- Produces: exported `orcaPinkyTipCarrier` and `orcaPinkyDistalBody`.

- [ ] **Step 1: Add both failing comparison cases**

Register both references and require missing-model failures before implementing the builders.

- [ ] **Step 2: Reconstruct `DP-Free v10`**

Use its measured carrier profile and cylindrical openings. Keep spline simplification limited to non-interface surfaces and document it.

- [ ] **Step 3: Reconstruct `R-IP v50`**

Use the measured distal profile, tip articulation bore and outer wall. Do not reuse the intermediate body's dimensions under a different name.

- [ ] **Step 4: Verify both models and log lint**

Run separate volume/bbox/section comparisons and both logged linter gates. Record both rows independently and require exit 0.

---

### Task 6: Rounded fingertip skin — `DP-Skin-Round v47`

**Files:**
- Modify: `examples/orca/orca-hand-core.fs`
- Modify: `examples/orca/tools/build_visual_comparison.py`
- Modify: `examples/notes/orca-step-conversion.md`

**Interfaces:**
- Consumes: `DP-Skin-Round v47` sections and surface measurements.
- Produces: exported `orcaPinkyDistalSkin`.

- [ ] **Step 1: Add the failing comparison case**

Register the measured reference and require a missing-model failure.

- [ ] **Step 2: Reconstruct the rounded skin**

Use measured sections through the rounded cap and phalanx transition, lofting outer and inner boundaries where reliable. Preserve tip closure and the proximal opening. Document every omitted blend or texture region.

- [ ] **Step 3: Verify geometry and log lint**

Generate the overlay, record volume/bbox deviation, and require both logged linter gates to exit 0.

---

### Task 7: Onshape regeneration, finger review, and final evidence

**Files:**
- Modify: `examples/notes/orca-step-conversion.md`
- Modify: `examples/notes/orca-onshape-verification.md`
- Modify: `examples/notes/orca-visual-comparison.md`
- Create: `runs/onshape/captures/orca-pinky-regeneration.json`
- Create: `examples/orca/visual/onshape-pinky-overview.png`
- Create: `examples/orca/visual/onshape-pinky-detail.png`

**Interfaces:**
- Consumes: all six new exported features and their measured defaults.
- Produces: level-4 Onshape evidence and a 12-feature module.

- [ ] **Step 1: Run the final logged gates**

```bash
python3 examples/orca/tools/run_lint.py pinky-final-check -- check examples/orca/orca-hand-core.fs
python3 examples/orca/tools/run_lint.py pinky-final-lint
```

Expected: both exit 0. Also run process-hygiene grep and require no matches.

- [ ] **Step 2: Compile the exact bytes in Onshape**

Use `driver.mjs` `studioTab`, `runFile`, `saveJson`, and `restore`. Require `settled`, `bufEqual: true`, zero FeatureScript notices, and committed-source equality with the local file. Commit through the visible Feature Studio only after this check and only with the user's authorization.

- [ ] **Step 3: Regenerate the six new features in a clean Part Studio**

Insert each new feature once with default geometry parameters and non-overlapping review offsets. Require one solid per feature, no runtime errors, and a feature tree containing all six. Keep the existing six-feature Part Studio 16 unchanged.

- [ ] **Step 4: Capture and inspect real Onshape views**

Hide construction planes, fit the view, and save overview/detail screenshots. If assembled placement is attempted, independently verify every translation and rotation against the STEP instance transform; otherwise retain the exploded review and say so.

- [ ] **Step 5: Write final evidence and self-review**

Record module hash, Part Studio element id, part count, per-feature offsets, screenshots, geometric deltas and remaining approximations in the three notes. Verify JSON parses, screenshots are non-empty PNGs, the module hash matches, and the final linter gate exits 0.

## Plan self-review

- All six approved source definitions map to exactly one task and one exported feature.
- The existing spacer is reused; no duplicate `4x8x3` task exists.
- Every modeling task has a failing comparison, measured implementation evidence, and logged lint gates.
- Onshape execution and visual verification are separated from static analysis.
- No commits are prescribed. No placeholders or unsupported exact-geometry claims remain.
