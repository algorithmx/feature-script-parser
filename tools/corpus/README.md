# Corpus tools

Scripts for the real-world corpus round: pulling public Feature Studios from Onshape,
linting them, triaging the findings and measuring recall with mutations.

**Licensing.** The pulled models are third-party works with no stated license. They are
for local testing only: never commit them to the repository, or copy them into a zip, a
release or a fixture (fixtures are minimal snippets written for this repo). The same holds for
the std 3132 snapshot (Onshape's library code, used only as runtime/index data). Both live
outside the repo by default (`../corpus/`) or, on a machine that keeps them inside it, in the
git-ignored `corpus/` directory (`paths.py` finds either). `.gitignore` also covers
`onshape-std-library-mirror/`, `corpus-v4/` and `runs/` inside the repo.

`manifest.json` is the only corpus data in the repo: for each pulled studio the document,
workspace and element ids, the document and studio names, the owner (attribution), the
local path, the `FeatureScript` header and the imports, plus the documents that were
skipped (403/404). It holds no source text. `UNRESOLVED_IMPORTS.md` (also in the repo, ids
only) is the status of the 63 element ids the map could not resolve at the end of the v5
round, each read with the session in phase 4 of the v6 plan: 42 are uploaded tabs (BLOB
elements, the images of feature dialogs: no Feature Studio, nothing to resolve), 4 are
Feature Studios of other documents (fetched, and in the manifest), 1 is a Part Studio, and 16
belong to documents the session cannot read (403: private or deleted), which stay unresolved.
The import map holds one microversion per element: an import that pins another microversion
gets the text of the one pulled (16 linter-only findings of two studios in
`tests/onshape/differential/README.md`).

## Locations

`paths.py` reads `FSCRIPT_BIN`, `FS_STD_DIR`, `FS_CORPUS_DIR`, `FS_PULL_DIR`, `FS_RUNS_DIR` and
`FS_RECORDED_RUNS`; the defaults are `target/release/fscript`, `onshape-std-library-mirror/` (else
`../onshape-std-library-mirror`), `corpus/` (else `../corpus`), `~/Downloads`, `./runs` and
`corpus-v4/runs`. Build the binary first (`cargo build --release`). Keep a binary you want to
compare against outside any folder named `target`. `paths.local()` maps the file paths of the
recorded runs and dumps (made under another workspace root) onto this repository.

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
* `gen_import_map.py [<out.json>]`: writes `corpus/import-map.json` from the corpus manifest
  (for each studio its element id and its `<did>/<wid>/<eid>` path, naming the studio file
  relative to the map). `--import-map corpus/import-map.json` on a `measure.py`, `corpus_all.py`
  or `mutate.py` command then resolves the imports between the pulled studios.
* `std_history.py [--check]`: writes `crates/fs-analysis/data/std_name_history.json` (kept in
  the repository, read by the linter at run time): at which FeatureScript versions each
  exported Standard Library name existed, derived from the std mirror's git history (one
  commit per version) and, when `corpus/std-3132-snapshot/` is present, from that snapshot as
  the last version. The linter has one std copy; with the table it lowers an unknown name in
  a file written against an older version only when the std really exported it then
  (`SecondDirectionBoundingType` at header 1420: an info; a typo or a name of another module:
  the usual severity). Re-run it after re-pulling the std; `--check` reports a stale file.
* `same.py <tagA> <tagB>`: compares two runs diagnostic by diagnostic (file, offset,
  rule, severity, message, basis); a behaviour-preserving refactor must print IDENTICAL. Each
  tag is looked up under `runs/`, then under `corpus-v4/runs`; exit status 1 when they differ.
* `show.py <run.json> <rule> [n]`: examples of one rule with their source lines.
* `triage2.py <corpus_dir> <multifile.json> <severity> [examples] [rule]`: findings by
  rule, correlated with the files' version headers (`SEL=models|std|all`).
* `triage.py [n]`, `coverage.py <corpus_dir> <fixtures_dir> out.json`: std-copy triage
  and AST-construct/call coverage of the corpus versus the fixtures.

## The unresolved imports (needs a signed-in Onshape session)

* `tools/onshape/fetch_imports.mjs` (run from the ZCode browser session; `tools/onshape/README.md`)
  reads each element id of `UNRESOLVED_IMPORTS.md` with the session: the Feature Studio of another
  document (`runs/onshape/captures/p4-fetch.json` holds its source, local only), or what the id is
  — a BLOB element, a Part Studio, an inaccessible document (403). Read-only: 300 ms between requests.
* `python3 tools/corpus/unpack_imports.py [--capture FILE]` writes the fetched studios beside the
  other pulled studios, adds them to the local and the repo manifest, and rewrites
  `UNRESOLVED_IMPORTS.md` as the status of every id. Then `gen_import_map.py` rebuilds the map.

## Mutation recall

**Memory.** Every generator builds a full copy of the file for each candidate site. The driver
therefore samples while the generator runs and never turns one into a list: a 3.4 MB model of the
corpus (fetched in the v6 round) has about 100,000 sites of some classes, and materializing them
took 60 GB and the machine down three times before that was found (2026-12-07). `--site-cap`
(default 400) bounds the sites considered per file and class; run a gate under a memory limit
all the same (`ulimit -v 6000000`), with few jobs. The 2026-12-08 audit
(`docs/MEMORY_AUDIT.md`, M06) also made the per-file contexts drop their AST dumps after site
sampling; outputs stay byte-identical (guardian: `tools/corpus/tests/`).

**The linter's own memory.** `fscript lint` over the corpus peaks at 161 MB in one process and fits
that limit. It was 8 GB until 2026-12-07: the typecheck pass loads the std library into the
interpreter for each file with a closed constant `as T` cast, and the loaded module environments
(the std library's circular imports) outlived the interpreter, 155 MB per such file; `Interp`
releases them on its own drop (README, *Memory of one run over many files*; `docs/MEMORY_AUDIT.md`).
Run `measure.py` alone all the same.

`mutate.py --out DIR --bin <fscript> [--base DIR] [--std DIR] [--import-map map.json]
[--classes a,b] [--cap 30] [--per-file 2] [--site-cap 400] [--seed 1] [--jobs N]` plants one documented-invalid construct per
mutant (misspelled std function, undeclared variable, assignment to an undeclared name, `var` in
a feature precondition, ...) into copies of clean base files, lints each and writes `summary.md`
with recall per class. A **hit** is the expected rule at the mutation's line with at least that
rule's default severity (read from `fscript rules --json`); **low-severity** is the same finding
below it (for example an info where the file's old header makes the rule version-sensitive);
**detected at all** is any new diagnostic. `--out` is required, so no run can overwrite a
recorded one. Run it with the models as `--base` for the models round.
`mutate.py --relint RUN_DIR --out DIR` lints the mutants of a recorded run again with the binary
in use (the same mutant files, so a set that went through Onshape stays the same) and lists the
statuses that changed: that is the comparison to make after a linter change — a fresh run samples
other mutants.
