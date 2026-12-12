# ORCA module — Onshape cloud verification and linter divergence notes

- **Date:** 2026-12-11
- **Module:** [`examples/orca/orca-hand-core.fs`](../orca/orca-hand-core.fs),
  sha256 `1a0edd5fdb9563e736e5013a74f2694cf08fe6bda79569882e026058c3d07ea1`,
  header `FeatureScript 3132`, 446 lines
- **Captures:** `runs/onshape/captures/orca-hand-core.json` (round 1 module),
  `runs/onshape/captures/orca-hand-core-r2.json` (round 2 module, six features,
  sha256 `58496da8…`, also zero notices) and
  `runs/onshape/captures/orca-control-broken.json` (positive control), produced
  by `tools/onshape/driver.mjs` (git-ignored staging data)

## 1. Cloud run

| Fact | Value |
|---|---|
| Account / document | Yunlong Lian · `fs-linter-verification` (`f97f47ee4e1ec6b821897ec3`) |
| Studio | Feature Studio 1 (`b74348fe8f9f7332da84bef5`) |
| Method | exact file bytes placed in the studio's **uncommitted** Ace buffer; Onshape recompiled; notices panel read from the DOM |
| Completion | `settled`; `bufEqual: true`; 2705 ms |
| Header version | 3132 (matches the linter's version-aware analysis) |
| FeatureScript notices | **none** — zero errors, warnings, infos |
| Buffer afterwards | restored byte-for-byte to the committed source (`nowEqual: true`) |

**Positive control.** A copy of the module with `const BORE_CLEARANCE` replaced
by the reserved word `case` was run through the same path in the same session:
Onshape produced a `Feature Studio 1` group with an error at 22:1,
`extraneous input 'case' expecting {<EOF>, 'annotation', 'export', 'enum', 'type',
'function', 'predicate', 'operator', 'typeconvert', 'const', TOP_SEMI}`
(capture `orca-control-broken.json`). The clean result above is therefore not a
silent read failure.

This is **verification level 3 — analyzed in Feature Studio** (static analysis
passed). It agrees exactly with `fscript lint --std onshape-std-library-mirror`:
both report nothing.

## 2. Syntax errors Onshape catches but the linter misses

**None were found — for this module or in the repository's empirical studies.**

Two sources were checked:

1. **This module.** Every construct the linter accepted was also accepted by
   Onshape: top-level `function … returns array`, nested-array indexing,
   `"tooth" ~ i` operation-id expressions, quantity `min(a, min(b, c))`,
   annotation strings with unit text, and the feature set as a whole. Zero
   notices came back.
2. **The repository's differential studies** (`tests/onshape/differential/`):
   - `2b-mutants`: 90 deliberate mutants of 25 syntax/semantic classes, each
     compiled in Onshape and linted. Of the 82 observable mutants, **72 were
     reported by both** and **10 were reported only by the linter**. The
     reverse case — Onshape reporting a syntax error the linter missed — was
     **0**.
   - `2a-corpus`: 49 third-party Feature Studios opened read-only, Onshape
     notices compared with linter findings. The scorecard row
     *"Onshape-only notices, no linter finding"* is **0**.

So for syntax specifically, the linter is calibrated to Onshape 3132 and, if
anything, is stricter. The divergence runs in the other direction.

## 3. The actual Onshape-vs-linter divergences (for reference)

These are the classes where the two disagree, all **linter-stricter**:

| Class | Onshape | Linter |
|---|---|---|
| Wrong-dimension bound spec (`(degree)` in a length spec, length in `isInteger`) | accepts statically; fails at **runtime** with `Precondition failed (...)` | error (`bound-spec-unit-dimension`) — "beyond Onshape static" |
| Non-integer `IntegerBoundSpec` values | accepts statically; runtime failure | error (`bound-spec-integer`) |
| Precondition/dialog problems (missing bounds, bad query filter, unknown enum member in a precondition) | **yellow** warning, but the feature is then **hidden** from the Part Studio | error (HIDES FEATURE) |
| `undeclared-variable`, `call-argument-type`, `return-type-mismatch` outside preconditions | yellow, and in ordinary function bodies often **no static marker at all** | error/warning |
| Reformat-only changes (whitespace/line breaks) | silent | silent (control class) |

Message and line differences that remain even when both report:

- Missing semicolon: Onshape says `Incomplete expression statement` or
  `Invalid expression (missing operator?)`; the linter names its own rule and
  may point at a different line.
- Unbalanced brace: Onshape's notice lands elsewhere in the file; the linter
  reports at the brace.
- `degree-inline` / `unitless-inline`: Onshape is silent, the linter reports.

## 4. What is still unverified

Static analysis is not execution. The following can only be settled by
regeneration in a Part Studio (level 4):

- Whether each feature produces exactly one solid body at default parameters.
- Runtime precondition behaviour (unit specs, bound checks) — the classes in
  section 3 that Onshape only checks at run time.
- Boolean robustness: the gear bores, the spacer pockets, and the blank's
  all-edge fillet.
- Geometric comparison against the STEP volumes recorded in
  [`orca-step-conversion.md`](orca-step-conversion.md).

## 5. Round 3 — committed, inserted, regenerated

| Fact | Value |
|---|---|
| Feature Studio 1 committed source | sha256 `90eeffaa7a221ed9b369cf776adb27434cea3bd19312b27e18ae1460ea07318e` (equals `examples/orca/orca-hand-core.fs`) |
| Document version | **`ORCA core v1`** created in `fs-linter-verification` so the features can be inserted |
| Features exposed | all six, via *Add custom features* → Feature Studio 1 → workspace tool *Custom features in this workspace* |
| Insertion target | Part Studio 15 (`b0ddc6fd7a9710c42920970b`) |
| Regeneration result | each instance appears in the feature tree and the body count rose from 1 to 7 (six ORCA bodies plus the studio's pre-existing part); after removing the placeholder blank the count is 6 |
| Notices in the Part Studio | none observed |

This is **verification level 4 — regenerated in Onshape** for all six features at
default parameters. Screenshots:

- [`examples/orca/visual/onshape/orca-layout.png`](../orca/visual/onshape/orca-layout.png)
  — **current**: five instances re-inserted with real offsets
  (gear 0, spacer −45, pinion +45, ring +90, pulley −90 mm), fit view.
- [`examples/orca/visual/render/row.png`](../orca/visual/render/row.png)
  — shaded offline render of the same five modelled solids in the same order,
    independent of the Part Studio.
- [`examples/orca/visual/onshape/part-studio-15-orca.png`](../orca/visual/onshape/part-studio-15-orca.png)
  and [`…-part-studio-15.png`](part-studio-15.png) — superseded earlier states
  (overlapping instances; the second includes the placeholder blank).

The five instances were inserted one at a time through the workspace
*Custom features* menu with explicit `Offset X` values, then framed with the
Part Studio fit command; the feature tree lists all five and the body count is
six (five ORCA bodies plus the studio's pre-existing part). The placeholder
`orcaCarpalBlank` is intentionally not in this layout.

## 6. Round 4 — clean, non-overlapping Part Studio visualization

The round-3 Part Studio 15 layout was visually wrong for review: the inserted
parts overlapped because offset entry through the UI had not been verified. A
new **Part Studio 16** was created for a clean review layout; existing Part
Studios were not edited.

| Fact | Value |
|---|---|
| Part Studio | Part Studio 16 (`408b5b959c90c610c4468faa`) |
| URL | [Open the verified layout](https://cad.onshape.com/documents/f97f47ee4e1ec6b821897ec3/w/0290c4eeaaaaec0dd3d41577/e/408b5b959c90c610c4468faa) |
| Committed module | sha256 `90eeffaa7a221ed9b369cf776adb27434cea3bd19312b27e18ae1460ea07318e`, identical to the local file |
| Static analysis of the same bytes | `settled`, `bufEqual: true`, zero notices (`orca-current-visual-debug.json`) |
| Regeneration | **six ORCA features, six parts, no runtime errors observed** |
| Feature tree | `Features (10)` including the four default-geometry entries; `Parts (6)` |
| Construction planes | Top, Front and Right hidden for the captures |
| Evidence record | `runs/onshape/captures/orca-part-studio-16-regeneration.json` |
| Logged linter gates | `020-r4-onshape-visual-gate` and `021-r4-final-verification`, both exit 0 |

Offsets are translations only; this is a **review layout, not an assembly**:

| Feature | Part | Offset X/Y/Z (mm) |
|---|---|---|
| `ORCA 42T Drive Gear 1` | Part 1 | 90 / 0 / 0 |
| `ORCA 23T Pinion 1` | Part 2 | 130 / 0 / 0 |
| `ORCA Carpal Core Blank 1` | Part 3 | 0 / 0 / 0 |
| `ORCA Spacer Flange 8x4x3 1` | Part 4 | 165 / 0 / 0 |
| `ORCA Ratchet Ring 30T 1` | Part 5 | 95 / 45 / 0 |
| `ORCA Pulley Flange 1` | Part 6 | 135 / 45 / 0 |

Screenshots:

- [`onshape-part-studio-16-overview.png`](../orca/visual/onshape-part-studio-16-overview.png)
  — all six parts with construction planes hidden.
- [`onshape-part-studio-16-detail.png`](../orca/visual/onshape-part-studio-16-detail.png)
  — the large envelope temporarily hidden so the five small parts can be seen.

This remains **verification level 4** at nominal geometry parameters, now with a
visually verified, non-overlapping layout. Boundary-value and regression-matrix
testing is still outstanding.

## 6.2 All-five-fingers module — cloud verified (level 4)

The final 17-feature finger module ([`examples/orca/orca-fingers.fs`](../orca/orca-fingers.fs),
sha256 `ef4c1cdd9976d3c9ee0d56962fa243fcc14a059004397da91f184743ea3f992f`)
was committed to **Feature Studio 5** (`bd4b853cbf38d05a87ca8b9e`). Static analysis of
the exact bytes is clean, gates `160-all-fingers-solid-check`, `161-all-fingers-solid-lint`
and `162-all-fingers-live-final` record fscript exit 0, and every mirror produces one
valid single-shell solid.

Live regeneration:

- **Part Studio 18** now contains **17 parts** after the fixes propagated.
- **Part Studio 23** contains the final trapezial body with an empty notice group.
- The exact bytes were compiled without FeatureStudio notices before insertion.

Cloud-only defects found and fixed during this stage:

- mixed unitless/length vector origins in index/middle/pinky (`Can not add number and ValueWithUnits`);
- thumb loft failures from self-intersecting cavities, inconsistent winding/start order,
  and a disconnected cavity island;
- non-manifold boolean topology in the trapezial hollow/stalk construction, replaced with
  a documented solid measured-section loft fallback.

All five fingers therefore regenerate at default geometry parameters. Index/middle/pinky
tools-only-UNION attribution is confirmed by their successful live regenerations and
subsequent boolean operations. Remaining risk is boundary parameters beyond the swept
ranges, repeated instances, patterns and upstream topology edits. Part Studio 18 also has
an unrelated older `Linear pattern 1` notice (`PATTERN_SELECT_PARTS`) from a previous example.

## 7. How to reproduce

```
# static analysis through the project harness (uncommitted buffer)
node_repl js:
  const browser = await agent.browsers.get("iab");
  const h = await import(pathToFileURL("<repo>/tools/onshape/driver.mjs").href);
  const tab = await h.studioTab(browser, "featureStudio1");
  const rec = await h.runFile(tab, "<repo>/examples/orca/orca-hand-core.fs");
  await h.saveJson("<repo>/runs/onshape/captures/orca-hand-core.json", rec);
  await h.restore(tab, h.SESSION.elements.featureStudio1);
```

Offline gate (also logged):

```
python3 examples/orca/tools/run_lint.py core-final-gate
# -> lint examples/orca/orca-hand-core.fs --std onshape-std-library-mirror --max-warnings 0
# -> exit 0, 0 errors / 0 warnings / 0 info
```
