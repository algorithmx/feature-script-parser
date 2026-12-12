# Onshape false-clear evidence bundle

Persistent, byte-level evidence for the recorded linter/syntax-checker **false all-clears**:
cases where the local `fscript check` / `fscript lint` (and `tools/gate.sh`) gave an all-clear
that the real Onshape cloud contradicted.

This bundle is self-contained: every source snapshot, linter run, Onshape capture and verbatim
notice extract quoted in [ONSHAPE_FALSE_CLEARS.md](./ONSHAPE_FALSE_CLEARS.md) is copied here,
together with the raw session transcripts and the extraction tooling.

## Layout

```
false-clears/
  README.md                        # this file
  ONSHAPE_FALSE_CLEARS.md          # full case register and boost proposal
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
| B1 | pre-fix bytes not preserved; fixed `de0fffb0dd776359` | note-recorded | static `error 250:7 Duplicate top level symbol name 'LENGTH_BOUNDS'` |
| B2 | merged post-fix `e9d82fa88e00e3cd` | note-recorded | `@opBoolean: CANNOT_RESOLVE_ENTITIES` |
| final | `ef4c1cdd9976d3c9` | 160–162 | PS16 regeneration, 0 runtime errors; PS23 empty notice group |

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
