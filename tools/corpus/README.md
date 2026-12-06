# Corpus tools

Scripts for the real-world corpus round: pulling public Feature Studios from Onshape,
linting them, triaging the findings and measuring recall with mutations.

**Licensing.** The pulled models are third-party works with no stated license. They are
for local testing only: never copy them into this repository, a zip, a release or a
fixture (fixtures are minimal snippets written for this repo). The same holds for the
std 3132 snapshot (Onshape's library code, used only as runtime/index data). Both live
outside the repo (`../corpus/`, see `paths.py`), and `.gitignore` excludes `corpus/`,
`std-*-snapshot/` and `runs/` in case they are put inside it.

`manifest.json` is the only corpus data in the repo: for each pulled studio the document,
workspace and element ids, the document and studio names, the owner (attribution), the
local path, the `FeatureScript` header and the imports, plus the documents that were
skipped (403/404). It holds no source text.

## Locations

`paths.py` reads `FSCRIPT_BIN`, `FS_STD_DIR`, `FS_CORPUS_DIR`, `FS_PULL_DIR` and
`FS_RUNS_DIR`; the defaults are `target/release/fscript`, `../onshape-std-library-mirror`,
`../corpus`, `~/Downloads` and `./runs`. Build the binary first (`cargo build --release`).
Keep a binary you want to compare against outside any folder named `target`.

## Re-pulling the models (needs a signed-in Onshape session)

1. `python3 tools/corpus/gen_pull_scripts.py --out /tmp/pull` writes `pull1.js` ...
   (23 documents each) from `manifest.json`; `--docs ids.txt` takes other document ids.
2. Sign in at https://cad.onshape.com in a browser, open the DevTools console on that tab
   and paste one script at a time. Each reads the documents' Feature Studios through the
   Onshape REST API with the session's own cookies (same origin, about 250 ms between
   requests) and downloads `fs-pull-N.json`. The tab title shows progress and
   `DONE...` at the end. Documents that are private or deleted come back as 403/404.
3. `FS_PULL_DIR=~/Downloads python3 tools/corpus/unpack.py` writes
   `$FS_CORPUS_DIR/dcowden-featurescript-fs/<doc-slug>__<did8>/<studio>.fs`, a local
   `manifest.json` and `skipped.json`, and a README with the licensing note.
   Update the repo manifest from the local one if the pull changed.

The std 3132 snapshot is the `std__12312312` document of the pull (Onshape Standard
Library Source, 277 studios). For the `--std` runs it must use the module file names,
which are the studio names (`geometry.fs`, `annotationattachmentlocation.gen.fs`, ...), not
unpack.py's slugs: write each studio of that document from `fs-pull-*.json` to
`$FS_CORPUS_DIR/std-3132-snapshot/<studio name>`.

## Linting and triage

* `run_corpus.py <dir> <out_prefix> [--std DIR]`: inventory (version header, imports) plus
  `check` and `lint` per file; writes `<out_prefix>-inventory.json`, `-perfile.json`.
* `measure.py <tag> <bin> [lint args]`: the measured sets (models with the mirror, the
  snapshot and no std; the snapshot and the mirror linted with themselves and each other)
  into `$FS_RUNS_DIR/<tag>/`, with `summary.json` (errors, warnings, info, files with
  errors, counts per rule). Add `--import-map map.json` to resolve imports between the
  pulled documents.
* `corpus_all.py <tag> <bin> [lint args]`: the whole pulled corpus with the mirror.
* `same.py <tagA> <tagB>`: compares two runs diagnostic by diagnostic (file, offset,
  rule, severity, message, basis); a behaviour-preserving refactor must print no DIFF.
* `show.py <run.json> <rule> [n]`: examples of one rule with their source lines.
* `triage2.py <corpus_dir> <multifile.json> <severity> [examples] [rule]`: findings by
  rule, correlated with the files' version headers (`SEL=models|std|all`).
* `triage.py [n]`, `coverage.py <corpus_dir> <fixtures_dir> out.json`: std-copy triage
  and AST-construct/call coverage of the corpus versus the fixtures.

## Mutation recall

`mutate.py --bin <fscript> [--base DIR] [--std DIR] [--classes a,b] [--cap 30]
[--per-file 2] [--seed 1] [--out DIR]` plants one documented-invalid construct per mutant
(misspelled std function, undeclared variable, enum trailing comma, `var` in a predicate,
...) into copies of clean base files, lints each and writes `summary.md` with recall per
class ("detected at all" and "with the expected severity"; the script expects errors, so
warning-level rules show 0% in the second column). Run it with the models as `--base` for
the models round.
