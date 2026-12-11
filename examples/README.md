# FeatureScript examples

Fifteen intermediate-complexity custom features in three batches, each written against the project
skill (`.agents/skills/featurescript-cad/SKILL.md`), linted with `fscript`, and checked live in the
Onshape cloud — static analysis *and* regeneration.

## Batch 1 — examples 01–05

| # | File | Feature | Techniques | Onshape |
|---|---|---|---|---|
| 01 | [example-01-hex-bolt.fs](example-01-hex-bolt.fs) | `hexBolt` | hex prism + cylinder union, edge-query chamfer | 1 part |
| 02 | [example-02-l-bracket.fs](example-02-l-bracket.fs) | `lBracket` | profile extrude, reentrant + convex fillets, 4 bores | 1 part |
| 03 | [example-03-v-groove-pulley.fs](example-03-v-groove-pulley.fs) | `vGroovePulley` | revolved notched half-profile, sketch cleanup | 1 part |
| 04 | [example-04-keyed-shaft-collar.fs](example-04-keyed-shaft-collar.fs) | `keyedShaftCollar` | ring, keyway slot, radial set-screw hole | 1 part |
| 05 | [example-05-heatsink.fs](example-05-heatsink.fs) | `finnedHeatsink` | base + `opPattern` fins fused, pattern-safe | 1 part after a fuse fix |

Cloud home: **Feature Studio 2** (`b4faf8eb95dc713de6d3174b`) = [all-examples.fs](all-examples.fs);
instances in Part Studios 1–5.

## Batch 2 — examples 06–10

Different operations on purpose: circular pattern, draft + shell, sweep, loft, mirror.

| # | File | Feature | Techniques | Onshape |
|---|---|---|---|---|
| 06 | [example-06-bolted-flange.fs](example-06-bolted-flange.fs) | `boltedFlange` | cylinders, **circular** `opPattern`, bores | 1 part after a target fix |
| 07 | [example-07-drafted-enclosure.fs](example-07-drafted-enclosure.fs) | `draftedEnclosure` | extrude + `opDraft` + `opShell`, fused floor | 1 part after a rename |
| 08 | [example-08-p-clip.fs](example-08-p-clip.fs) | `pClipBand` | `opSweep` along an arc, tabs, hole | 1 part after a target fix |
| 09 | [example-09-lofted-gusset.fs](example-09-lofted-gusset.fs) | `loftedGussetBracket` | `opLoft` between triangle sketches, fused | 1 part after a target fix |
| 10 | [example-10-mirrored-bracket.fs](example-10-mirrored-bracket.fs) | `mirroredBracket` | `mirrorAcross` + `opPattern`, fuse, holes | 1 part after a target fix |

Cloud home: **Feature Studio 3** (`e4fac1fb2b70ac7bb6abc417`) = [all-examples-2.fs](all-examples-2.fs);
instances in Part Studios 6–10.

## Batch 3 — examples 11–15

Cross-section-first construction: draw the profile in the world XY plane, then extrude each stroke
vertically by **its own depth**. Shapes are the letter families requested — T, Pi, Pi-with-three-webs,
H, and a ladder (H plus N rungs).

| # | File | Feature | Cross-section | Independent depths | Onshape |
|---|---|---|---|---|---|
| 11 | [example-11-t-section.fs](example-11-t-section.fs) | `tSectionBeam` | 1 crossbar + 1 web | crossbar vs web | 1 part |
| 12 | [example-12-pi-section.fs](example-12-pi-section.fs) | `piSectionBeam` | 1 crossbar + 2 webs | crossbar, left leg, right leg | 1 part |
| 13 | [example-13-pi3-comb-section.fs](example-13-pi3-comb-section.fs) | `pi3CombSection` | 1 crossbar + 3 webs | all four strokes | 1 part |
| 14 | [example-14-h-section.fs](example-14-h-section.fs) | `hSectionBeam` | 2 uprights + 1 crossbar | both uprights + crossbar | 1 part |
| 15 | [example-15-ladder-section.fs](example-15-ladder-section.fs) | `ladderSection` | 2 rails + N rungs | rails vs rungs | 1 part |

Cloud home: **Feature Studio 4** (`68b4590a0cd98b62816a700c`) = [all-examples-3.fs](all-examples-3.fs);
instances in Part Studios 11–15.

## Where they live in the cloud

All fifteen are committed in the private document **`fs-linter-verification`**, three modules, each
feature inserted once at default parameters into its own Part Studio so bodies do not overlap:

| Example | Part studio | Element id | Result |
|---|---|---|---|
| 01 Hex Head Bolt | Part Studio 1 | `5c4827037dfdd49592efe95a` | `Parts (1)`, no errors |
| 02 L-Bracket | Part Studio 2 | `64dfd0171711e14f2301632a` | `Parts (1)`, no errors |
| 03 V-Groove Pulley | Part Studio 3 | `017d851bb208fc911a8a6bf5` | `Parts (1)`, no errors |
| 04 Keyed Shaft Collar | Part Studio 4 | `98496d4b8940d331d7568341` | `Parts (1)`, no errors |
| 05 Finned Heatsink | Part Studio 5 | `a6ad5382361b2e09648fd4c1` | `Parts (1)`, no errors |
| 06 Bolted Flange | Part Studio 6 | `d958130f246790dc5f981b88` | `Parts (1)`, no errors |
| 07 Drafted Enclosure | Part Studio 7 | `80890c684e9c465f4a42722f` | `Parts (1)`, no errors |
| 08 P-Clip Hose Clamp Band | Part Studio 8 | `7c5392b1a4a30786dc2eab94` | `Parts (1)`, no errors |
| 09 Lofted Gusseted Bracket | Part Studio 9 | `59ecb37bdede15bf0418bca6` | `Parts (1)`, no errors |
| 10 Mirrored Bracket | Part Studio 10 | `6de69457908dae1fba7fe67d` | `Parts (1)`, no errors |
| 11 T-Section Beam | Part Studio 11 | `b0b209655ddff1949ba7962a` | `Parts (1)`, no errors |
| 12 Pi-Section Beam | Part Studio 12 | `b70e78af06066d5a66531492` | `Parts (1)`, no errors |
| 13 Pi Comb Section | Part Studio 13 | `a886f6661d30638014315b2d` | `Parts (1)`, no errors |
| 14 H-Section Beam | Part Studio 14 | `e7a2aaee37d52b92e63dc85b` | `Parts (1)`, no errors |
| 15 Ladder Section | Part Studio 15 | `b0ddc6fd7a9710c42920970b` | `Parts (1)`, no errors |

Open the document, pick a Part Studio tab, and double-click its feature to edit parameters.

Work notes (modeling contract, verbatim linter messages, OnShape findings) live in
[notes/](notes/).

## Verification status

- **Linter:** `fscript lint <file> --std onshape-std-library-mirror --max-warnings 0` gives
  0 errors / 0 warnings / 0 info for every file, plus the same gate on each merged module.
- **Pre-commit audits:** every module is checked for intra-batch duplicate top-level names,
  collisions with Standard Library exports, and `qCreatedBy` on a boolean operation id.
- **Cloud static analysis:** every module's exact bytes compiled by Onshape; final revisions
  produce no notices.
- **Cloud regeneration:** every feature regenerates into exactly one part at default parameters.

That is verification level 4 — *Regenerated in Onshape* — for nominal defaults only. Boundary
values, edited parameters, and visual/geometric inspection are still unchecked.

Eight defects were found and fixed across the three batches; batch 3 needed none, having been
briefed on the two recurring traps. See
[docs/EXAMPLE_ROUND_FINDINGS.md](../docs/EXAMPLE_ROUND_FINDINGS.md).
