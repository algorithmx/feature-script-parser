# Onshape false-clear evidence bundle

Persistent, byte-level evidence for the recorded linter/syntax-checker **false all-clears**:
cases where the local `fscript check` / `fscript lint` (and `tools/gate.sh`) gave an all-clear
that the real Onshape cloud contradicted.

This bundle is self-contained: every source snapshot, linter run, Onshape capture and verbatim
notice extract quoted in [ONSHAPE_FALSE_CLEARS.md](./ONSHAPE_FALSE_CLEARS.md) is copied here,
together with the raw session transcripts and the extraction tooling. Part of the re-verification
evidence added on 2026-12-12 (`reverification/`) is local-only and is never committed; see
[Local-only evidence](#local-only-evidence).

## Layout

```
false-clears/
  README.md                        # this file
  ONSHAPE_FALSE_CLEARS.md          # case register (3), re-verification (6), boost proposal (7)
  MANIFEST.sha256                  # sha256 of every file in the bundle
  sessions/
    sess_263e5cbc-….txt            # transcript, 2026-12-11 07:23 → 09:45 (391 messages)
    sess_92326874-….txt            # transcript/continuation → 2026-12-12 14:26 (852 messages)
    extracted/                     # notice-bearing tool outputs, one file per call
  cases/
    A1-unitless-zero-vector/       # vector(0, y0, 0) — “Can not add number and ValueWithUnits”
    A2-thumb-loft-failures/        # four @opLoft failures in Part Studio 18
    A3-metacarpal-persistent-loft/ # LOFT_INVALID remains after winding normalization
    A4-trapezial-cavity-island/    # disconnected cavity section — LOFT_FAILED (+ probe proof)
    A5-non-manifold-boolean/       # BOOLEAN_NON_MANIFOLD_RESULT at cavity subtraction
    B1-imported-symbol-collision/  # LENGTH_BOUNDS vs imported valueBounds.fs (static error)
    B2-tools-only-union-target/    # qCreatedBy on tools-only UNION ids (examples 06/08/09/10)
    final-delivered-clean/         # delivered orca-fingers.fs + gates 160–162 + PS16 capture
  rejected/                        # positive controls and stale-notice look-alikes (not divergences)
  related/                         # integration report, notes, RULES.md, differential scorecards
  tools/                           # db/transcript extraction scripts used to build this bundle
  reverification/                  # independent re-verification, 2026-12-12 (report section 6)
    local-linter-rerun.{txt,json}  # current linter on every recorded false all-clear
    local-linter-prerule.{txt,json}  # linter built before the two rules existed
    pass-comparison.{txt,json}     # live pass 1 against pass 2, field by field
    visual-check.txt               # one line per picture: what is visible, agrees with the record
    visual-readings.json           # what was read off the 15 pictures that show a notice
    visual-comparison.txt          # output of tools/compare_visual.py
    vision-test.png, .answer       # the image the viewer read back before its text was shown
    zoom/                          # enlarged dialog headers and dialogs (tools/zoom_crops.py)
    reconstructed/                 # pre-fix B1 and B2 sources, rebuilt from the fixed files
    tools/                         # the scripts of that pass, except the two OCR tools
    (local only)                   # never committed, see "Local-only evidence":
      screenshots/                 # 63 pictures, 1920 x 920
      *-onshape-*.json             # 40 live records: static checks, regenerations, the cleanup
      screenshot-check.*, ocr-second-opinion.*   # OCR leftovers (kept, not relied on)
      HANDOVER.md                  # the working note of that pass
```

Per case directory convention:

| File | Meaning |
|---|---|
| `source-*.fs` | exact FeatureScript bytes that produced the verdicts |
| `linter-runs/<run>/` | full recorded `fscript` runs (`command.txt`, `input-*`, `stdout.txt`, `stderr.txt`, `exit-code.txt`, `report.md`) |
| `onshape-*-notices.txt` | curated, flattened **verbatim** Onshape notice rows |
| `onshape-*-raw-DOM.txt` | raw DOM/tool output the curated rows were taken from |
| `onshape-static-capture.json` / `onshape-part-studio-*.json` | structured captures |
| `stale-notice-example-*.txt` | look-alike notices rejected as stale monitor entries |

## Case → evidence map

| Case | Source sha256 (16) | Linter runs | Onshape evidence |
|---|---|---|---|
| A1 | `c50b2080606a752f` | 121–129 | `orca-fingers-static.json`; MSG 0665 |
| A2 | `9f0cea96e5abba2e` | 119,120,130,131 | MSG 0699 |
| A3 | `14c46c08655ba66f` | 134–139 | MSG 0734; stale MSG 0749 |
| A4 | `4af4371b6630b30b` | 142–149 | MSG 0774 + probe MSG 0777; stale MSG 0763 |
| A5 | `4dbd7a207df389d5` | 150–157 | MSG 0795/0796; stale MSG 0816 |
| B1 | pre-fix bytes not preserved; fixed `de0fffb0dd776359`; reconstruction `8e04ee39bd4f48a1` | note-recorded | static `error 250:7 Duplicate top level symbol name 'LENGTH_BOUNDS'`; reproduced live on the reconstruction at `21:7` |
| B2 | merged post-fix `e9d82fa88e00e3cd`; reconstructions `d30bce5cceee5155` (06), `e6d167015888428f` (08), `3682e5b60b71a9b4` (09), `da9e88b9dc375c0e` (10) | note-recorded | `@opBoolean: CANNOT_RESOLVE_ENTITIES`; reproduced live twice on the reconstructions |
| final | `ef4c1cdd9976d3c9` | 160–162 | PS16 regeneration, 0 runtime errors; PS23 empty notice group |

Every case but `final` was re-verified on live Onshape on 2026-12-12 (report section 6). The
records are `reverification/<case>-onshape-*.json` (pass 1), `reverification/<case>-pass2-*.json`
(pass 2) and `reverification/{B1,A5}-pass3-*.json` (third run); the pictures are in
`reverification/screenshots/`, one line each in `reverification/visual-check.txt`. The records and
the pictures are local-only (next section); `visual-check.txt` and `pass-comparison.txt` are not.

## Local-only evidence

Part of `reverification/` is never committed: the root `.gitignore` keeps it out, and
`MANIFEST.sha256` lists only what git would commit. It stays in the working copy that produced it.

| Files under `reverification/` | Why it stays local |
|---|---|
| `screenshots/` (63 pictures) | the Onshape account display name is in the toolbar of every picture |
| `*-onshape-*.json` (40 records) | they name the verification document and its elements |
| `screenshot-check.*`, `ocr-second-opinion.*` | OCR leftovers; the data files include the account display name. Kept, not relied on |
| `tools/check_screenshots.py`, `tools/ocr_second_opinion.py` | the two OCR tools, kept with their outputs |
| `HANDOVER.md` | the working note of the pass, outdated in places |

What they show is in the committed files: report section 6, `pass-comparison.txt`,
`visual-check.txt`, `visual-comparison.txt` and the two linter records. `tools/compare_visual.py`
(step 8 below) reads the records and `tools/zoom_crops.py` (step 9) the pictures, so both run only
in a working copy that has them.

## Reproduce / re-verify

```bash
# 1. hashes of the persisted copies match the originals
cd examples/orca/false-clears && sha256sum -c MANIFEST.sha256

# 2. rerun the local linter on a persisted source snapshot (same command as recorded)
cargo build --release --locked
./target/release/fscript check examples/orca/false-clears/cases/A1-unitless-zero-vector/source-orca-fingers.fs
./target/release/fscript lint examples/orca/false-clears/cases/A1-unitless-zero-vector/source-orca-fingers.fs \
    --std onshape-std-library-mirror --max-warnings 0

# 3. rebuild the readable transcripts / notice extracts from the ZCode db
python3 -I examples/orca/false-clears/tools/extract.py
python3 -I examples/orca/false-clears/tools/extract_notices.py

# 4. rebuild the pre-fix B1/B2 reconstructions (writes reverification/reconstructed/)
python3 -I examples/orca/false-clears/reverification/tools/reconstruct_prefix.py

# 5. current linter on every recorded false all-clear (needs cargo build --release --locked)
python3 -I examples/orca/false-clears/reverification/tools/local_linter_rerun.py

# 6. linter built before the two rules existed (git archive of 4ad05f5, throwaway target dir)
python3 -I examples/orca/false-clears/reverification/tools/local_linter_prerule.py

# 7. compare the two live passes
python3 examples/orca/false-clears/reverification/tools/compare_passes.py

# 8. what was read off the pictures against the records, and the report's quoted notices
#    against the live records (exit status 1 on a difference; needs the local-only records)
python3 -I examples/orca/false-clears/reverification/tools/compare_visual.py

# 9. enlarged dialog headers and pixel tables for the screenshots
#    (needs Pillow and the local-only pictures; writes zoom/)
python3 -I examples/orca/false-clears/reverification/tools/zoom_crops.py
```

Steps 4–7 rewrite their own outputs in `reverification/` (`reconstructed/`, the two linter
records, `pass-comparison.*`); step 9 rewrites the four sheets in `reverification/zoom/`. After
any of them, regenerate `MANIFEST.sha256` as at the end of this section.

**The live steps are not a casual re-run.** `reverification/tools/onshape_helpers.py` and
`notice_pass.py` drive a signed-in browser session and write into the Onshape verification
document: a scratch Feature Studio and one new Part Studio per case. The invocation pattern is in
the docstring of `notice_pass.py`. The third run (B1, A5) used the repository's `tools/onshape/`
harness in the in-app browser instead and created nothing (report section 6.4).

The OCR leftovers (`screenshot-check.*`, `ocr-second-opinion.*` and their two tools) stay on disk
and out of git. They were not relied on; the visual check does not use them.

To regenerate the manifest, from the repository root. It lists exactly what git tracks or would
track in the bundle, nothing that is ignored, and not itself; the lines are sorted with the
`en_US.UTF-8` collation, the order of the committed file (`sha256sum -c` does not depend on the
order):

```bash
git ls-files --cached --others --exclude-standard -- examples/orca/false-clears \
  | sed 's|^examples/orca/false-clears/|./|' | grep -v '^./MANIFEST.sha256$' \
  | LC_COLLATE=en_US.UTF-8 sort | (cd examples/orca/false-clears && xargs -d '\n' sha256sum > MANIFEST.sha256)
(cd examples/orca/false-clears && sha256sum --quiet -c MANIFEST.sha256 && echo all-ok)
```

The canonical originals remain in place (`examples/orca/linter-logs/`,
`runs/onshape/captures/`, `examples/notes/`, `docs/`); this bundle is a stable copy for future
analysis, independent of `/tmp` or database state.

## Provenance

- Transcripts were exported from the ZCode CLI database (`~/.zcode/cli/db/db.sqlite`,
  tables `message` and `part`) with `tools/extract.py`.
- Notice-bearing tool outputs were extracted with `tools/extract_notices.py`.
- Session ids: `sess_263e5cbc-8a00-4ad8-afbb-5353c641a29b`,
  `sess_92326874-c2d5-4e40-a0ee-288da3d19352` (fork/continuation).
- `reverification/` was produced on 2026-12-12 by an independent re-verification pass (report
  section 6): two live passes about six hours apart, a third run of B1 and A5, local linter runs,
  and a visual check of every screenshot. The Part Studios that pass left in the Onshape document
  were deleted on 2026-12-13 at the owner's request (report section 6.8).
- `reverification/HANDOVER.md` is the working note of that pass. It is kept on disk for its
  command recipes, is neither committed nor hashed, and is outdated in places: where it differs
  from `reverification/visual-check.txt` or report section 6, those are right.
- The screenshots, the Onshape records and the OCR leftovers are local-only: they show the
  Onshape account display name or name the verification document, and they are never committed.
- `MANIFEST.sha256` lists every file of the bundle that git tracks or would track, except itself.
