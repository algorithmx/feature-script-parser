# ORCA reconstruction — visual correctness check

- **Date:** 2026-12-11
- **Report:** [`examples/orca/visual/compare.html`](../orca/visual/compare.html)
- **Generator:** [`examples/orca/tools/build_visual_comparison.py`](../orca/tools/build_visual_comparison.py)
  (run with `/tmp/orca-venv/bin/python -I`; reads `ORCA_v1.step` directly)
- **Source module:** [`examples/orca/orca-hand-core.fs`](../orca/orca-hand-core.fs),
  sha256 `1a0edd5fdb9563e736e5013a74f2694cf08fe6bda79569882e026058c3d07ea1`

## Method

Each feature was rebuilt in OpenCASCADE with the same parameters and the same
operation sequence the FeatureScript specifies — the chorded tooth polygon and
bore for the gears, the cylinder/bore/two face recesses for the spacer, and the
filleted box for the blank — then measured with `BRepGProp` and `BRepBndLib`,
the same functions used on the STEP solids. Cross-sections of the real parts are
overlaid on the modelled profiles in the report (orange = STEP, blue = model).

This is an **offline geometric mirror**, not an Onshape regeneration. It checks
the dimensions and construction logic, not Onshape's kernel behaviour.

## Onshape-rendered verification (round 4)

The complaint about the previous visualization was reproduced: the earlier
Part Studio layout had overlapping instances, and Part Studio 1 still showed
the older hex-bolt example. A dedicated **Part Studio 16** now shows all six
ORCA features regenerated into six parts, separated by verified offsets and
with construction planes hidden.

- [Onshape overview](../orca/visual/onshape-part-studio-16-overview.png)
- [Small-part detail](../orca/visual/onshape-part-studio-16-detail.png)
- [Open Part Studio 16](https://cad.onshape.com/documents/f97f47ee4e1ec6b821897ec3/w/0290c4eeaaaaec0dd3d41577/e/408b5b959c90c610c4468faa)

These are actual Onshape Part Studio captures, not offline overlays. See
[`orca-onshape-verification.md`](orca-onshape-verification.md) for the offsets
and evidence record.

## All-five-fingers Onshape verification (round 6)

The final 17-feature module was compiled in Feature Studio 5 from its exact committed
bytes and regenerated in Part Studio 18 into **17 parts**. The last failing trapezial
body was separately checked in Part Studio 23 and produced no notices.

- [Part Studio 18 overview](../orca/visual/onshape-part-studio-18-overview.png)
- Final module sha256 `ef4c1cdd9976d3c9ee0d56962fa243fcc14a059004397da91f184743ea3f992f`
- Gates: `160-all-fingers-solid-check`, `161-all-fingers-solid-lint`, `162-all-fingers-live-final`

Part Studio 18 also contains an unrelated older `Linear pattern 1` notice
(`PATTERN_SELECT_PARTS`) from a previous example, not from the finger module.

## All-five-fingers offline reconstruction (round 5)

The finger round reconstructed **17 unique features** across index, middle/ring,
pinky and thumb from measured STEP geometry. Each feature has an OpenCASCADE
mirror, section overlays, profile/primitive/operation parity checks and a hard
one-valid-single-shell-solid gate.

- Integrated module: [`examples/orca/orca-fingers.fs`](../orca/orca-fingers.fs),
  sha256 `c50b2080606a752f16720ceca12a48ad84836f719315d9588f222a2bab847545`
- Logged gates: `all-fingers-polish-check` run 121 and `all-fingers-polish-lint`
  run 122, both fscript exit 0.
- Inventory and final deviations: [`examples/orca/fingers/README.md`](../orca/fingers/README.md)
- Machine-readable audit: [`integration-report.json`](../orca/fingers/integration-report.json)

These are offline mirrors, not Onshape kernel results. The earlier six-feature
core still has the Onshape captures below; no all-fingers Onshape claim is made.

## Results

| feature | STEP volume mm³ | model volume mm³ | Δ | STEP bbox | model bbox |
|---|---:|---:|---:|---|---|
| `orcaGear42` | 1,499.3 | 1,543.5 | **+2.9%** | [-13.12,-13.14,-0.2] … [13.12,13.14,6.0] | [-13.12,-13.14,0.0] … [13.12,13.14,6.2] |
| `orcaPinion23` | 1,701.4 | 895.7 | **−47.4%** | [-11.09,-11.09,-6.0] … [11.09,11.09,7.2] | [-7.10,-7.10,0.0] … [7.10,7.10,7.0] |
| `orcaSpacer8x4x3` | 107.1 | 106.5 | **−0.5%** | [-4,-4,-1.5] … [4,4,1.5] | identical |
| `orcaRatchetRing` | 234.52 | 234.5 | **−0.0%** | [-10.5,-10.5,-2] … [10.5,10.5,0] | identical |
| `orcaPulleyFlange` | 1,395.45 | 1,460.5 | **+4.7%** | [-10.25,-5,-10.25] … [10.25,2,10.25] | same size, axis rotated to Z |
| `orcaCarpalBlank` | 67,820.1 | 563,264.8 | **+730.5%** | [-51.47,-31.46,-48.13] … [53.07,22.78,52.57] | identical |

Reading:

- **Gear 42 — good.** Tip/root radii, pitch and thickness align with the STEP
  section; the +2.9% comes from replacing the real 4-lobed inner opening with
  the Ø18.2 volume-equivalent circle, as documented.
- **Spacer — essentially exact** (bbox identical, −0.5%; the small deficit is the
  chorded lands and boolean tolerance).
- **Ratchet ring — exact** (234.5 vs 234.52 mm³, bbox identical); the overlay
  sections at z = −1 coincide.
- **Pulley flange — close** (+4.7%). All thirteen measured cylindrical faces are
  reproduced; the excess is the real part's flared front opening, simplified to
  plain counterbores as documented in the work note.
- **Pinion — deliberately partial.** The model is the toothed rim only; the STEP
  part adds a Ø12.6 hub and a Ø20.5 flange, which is exactly what the overlay
  shows (green/purple STEP geometry with no blue counterpart). Documented
  limitation, not a defect.
- **Carpal blank — envelope only.** Same bbox, but the real palm body fills only
  ~12% of that box while the blank is ~99% solid. The y=0 overlay makes this
  obvious: most orange material lies inside a mostly empty rectangle. This is
  the phase-4 work item.

## Files

```
examples/orca/visual/compare.html        self-contained report (open in a browser)
examples/orca/visual/compare_gear.svg    42T gear mid-section overlay
examples/orca/visual/compare_spacer.svg  spacer face sections overlay
examples/orca/visual/compare_pinion.svg  pinion rim vs stepped part overlay
examples/orca/visual/compare_palm.svg    palm section vs blank envelope
examples/orca/visual/compare_ring.svg     ratchet ring STEP vs model sections
examples/orca/visual/compare_pulley.svg   pulley axial STEP vs model sections
examples/orca/visual/comparison_stats.json
```

## Shaded renders

[`examples/orca/tools/render_parts.py`](../orca/tools/render_parts.py) builds the
same five models and rasterises them with a small software renderer:
[`examples/orca/visual/render/row.png`](../orca/visual/render/row.png) shows the
row layout used in the Part Studio, and `gear42.png`, `pinion23.png`,
`spacer.png`, `ratchet_ring.png`, `pulley.png` show each part alone.

## Regenerate

```bash
/tmp/orca-venv/bin/python -I examples/orca/tools/build_visual_comparison.py
```

## What this does not prove

For the original six-feature core module, Onshape regeneration was verified in
Part Studio 16 (see above and
[`orca-onshape-verification.md`](ora-onshape-verification.md)). The 17-feature
finger module has **not** been compiled or regenerated in Onshape: the last
cloud attempt returned a sign-in page. A matching mirror volume or solid count
does not guarantee Onshape kernel behaviour, loft resolution or downstream
boolean target attribution for the finger features.
