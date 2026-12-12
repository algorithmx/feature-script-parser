# ORCA all-five-fingers reconstruction

- **Date:** 2026-12-12
- **Integrated module:** [`examples/orca/orca-fingers.fs`](../orca-fingers.fs)
  - sha256 `ef4c1cdd9976d3c9ee0d56962fa243fcc14a059004397da91f184743ea3f992f`
  - 17 unique finger features; standalone per-finger modules also remain available.
- **Source:** `examples/orca/ORCA_v1.step`; 17 unique STEP definitions across the five finger chains.
- **Logged gates:** `all-fingers-solid-check` 160 and `all-fingers-solid-lint` 161 exit 0; final live gate `162-all-fingers-live-final` re-confirmed the unchanged bytes at exit 0.
- **Mirror gate:** every delivered feature produces exactly one valid single-shell solid in OpenCASCADE.

## Onshape cloud verification

The exact integrated bytes were committed to **Feature Studio 5** (`bd4b853cbf38d05a87ca8b9e`).
The module was regenerated in Part Studios 18 and 23:

- **Part Studio 18:** **17 parts** after the runtime and loft fixes propagated.
- **Part Studio 23:** the final solid trapezial body regenerated with an empty notice group.
- Overview capture: [`onshape-part-studio-18-overview.png`](visual/onshape-part-studio-18-overview.png).

Known unrelated notice: Part Studio 18 also contains an older `Linear pattern 1` example
instance that reports `PATTERN_SELECT_PARTS`; it is not part of the finger module. The
Onshape session later reported a timeout alert, so subsequent live edits require reconnecting.

## Feature inventory

| Finger | Chain parts |
|---|---|
| Index | `orcaIndexProximalBody`, `orcaIndexProximalSkin`, `orcaIndexIntermediateBody`, `orcaTipCarrier`, `orcaIndexDistalBody`, `orcaIndexDistalSkin` |
| Middle | `orcaMiddleProximalBody`, `orcaMiddleProximalSkin`, `orcaMiddleIntermediateBody`, `orcaMiddleDistalBody`, `orcaMiddleDistalSkin` |
| Ring | reuses the five middle-finger definitions with a different assembly transform |
| Pinky | `orcaPinkyProximalBody`, `orcaPinkyProximalSkin` + middle intermediate/distal and shared tip carrier |
| Thumb | `orcaThumbMetacarpalBody`, `orcaThumbTrapezialBody`, `orcaThumbDistalBody`, `orcaThumbDistalSkin` + pinky proximal body/skin |

Reuse maps:

- Pinky → `orcaMiddleIntermediateBody`, `orcaTipCarrier`, `orcaMiddleDistalBody`, `orcaMiddleDistalSkin`.
- Thumb → `orcaPinkyProximalBody`, `orcaPinkyProximalSkin`.

## Measured source-fidelity deviations

These are deliberately simplified reconstructions, not manufacturing-equivalent B-spline copies.

| Feature | Source mm³ | Model mm³ | Δ |
|---|---:|---:|---:|
| `orcaIndexProximalBody` | 5,926.77 | 4,683.60 | −20.98% |
| `orcaIndexProximalSkin` | 4,288.58 | 4,891.30 | +14.05% |
| `orcaIndexIntermediateBody` | 3,293.61 | 3,144.71 | −4.52% |
| `orcaTipCarrier` | 1,766.13 | 1,637.21 | −7.30% |
| `orcaIndexDistalBody` | 2,643.06 | 2,352.68 | −10.99% |
| `orcaIndexDistalSkin` (one of two coincident solids) | 4,680.45 | 4,744.07 | +1.36% |
| `orcaMiddleProximalBody` | 7,338.88 | 7,392.01 | +0.72% |
| `orcaMiddleProximalSkin` | 5,553.61 | 5,987.78 | +7.82% |
| `orcaMiddleIntermediateBody` | 3,293.60 | 2,873.45 | −12.76% |
| `orcaMiddleDistalBody` | 2,643.06 | 2,311.42 | −12.55% |
| `orcaMiddleDistalSkin` (one of two coincident solids) | 4,680.45 | 4,744.07 | +1.36% |
| `orcaPinkyProximalBody` | 5,040.84 | 4,273.86 | −15.22% |
| `orcaPinkyProximalSkin` | 3,387.97 | 3,453.87 | +1.95% |
| `orcaThumbMetacarpalBody` | 6,097.10 | 7,032.82 | +15.35% |
| `orcaThumbTrapezialBody` | 4,235.43 | 6,922.92 | +63.45% |
| `orcaThumbDistalBody` | 3,216.52 | 2,901.12 | −9.81% |
| `orcaThumbDistalSkin` | 4,013.16 | 3,943.51 | −1.74% |

Large documented simplifications:

- The trapezial is a **solid measured-section loft**: hollow cavity and protruding stalks are omitted (+63.45% volume, bbox inside source by 3.65 mm).
- A disconnected island pocket at z = 9 mm in the trapezial cavity was removed rather than forced into the loft.
- Index/middle/pinky loft UNION downstream-target attribution remains a static-verification gap.

Exact values live in each folder's `visual/comparison_stats.json`.

## Verification evidence

Every module has its own work note, tight-bbox measurement copy, OpenCASCADE mirror,
section overlays, profile/primitive/operation parity checks, monotonic-loft bounds/rejection
tests, a hard one-valid-single-shell-solid gate, and logged linter runs. Start here:

- [index](index/WORK_NOTE.md), [middle](middle/WORK_NOTE.md), [pinky](pinky/WORK_NOTE.md), [thumb](thumb/WORK_NOTE.md)
- Machine-readable audit: [integration-report.json](integration-report.json)

Remaining risk: boundary parameters beyond swept ranges, repeated instances, patterns,
upstream topology edits, and exact Onshape boolean attribution for index/middle/pinky.
