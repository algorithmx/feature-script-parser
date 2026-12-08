# v5 plan — FeatureScript linter

> **RETIRED — executed 2026-12-07.** Every phase below is done and gated; this file is kept
> as the record of what was planned and why. Outcomes, triage lists and known limitations
> are in the `v5` section of `REVIEW.md`; the rule table is regenerated in `docs/RULES.md`.
> Do not add work here — open a new plan instead.

## Final status (2026-12-07)

| phase | status | evidence |
|---|---|---|
| 0 — harness | done before this plan was executed | §3 |
| 1 — `Expected a range` (check 09) | **done** | golden `34:9`; corpus: 33 new infos per models set, every one in a file with a header below 442; errors/warnings unchanged (2/23, 2/33) |
| 2 — enum parameter must be exported (check 11) | **done** | golden `24:14` + `28:32`; corpus identical — no model is flagged, and the candidate parameter specs were inspected (all behind `export import` chains or unresolved imports) |
| 3 — undeclared names (3a/3b/3c) | **done** | mutation `undeclared-variable` and `assign-undeclared` **40/40 detected** in both modes (was 58% without a map, 78–82% with one); `control-reformat` still silent; triage of every hit on the 58 mapped models: 0 true / 3 false; 3c measured (94 version-lowered corpus infos) and the policy left unchanged |
| 4 — sketch coverage | **done** | `tests/fixtures/pass/sketch_coverage.fs`, `tests/fixtures/fail/sketch_api_errors.fs`, and a coverage test in `crates/fs-lint/tests/fixtures.rs` |
| 5 — remaining imports and documentation | **done** | `tools/corpus/UNRESOLVED_IMPORTS.md` (63 element ids: 26 under 16 external documents, 37 in 27 pulled documents); README, `docs/ARCHITECTURE.md`, `REVIEW.md`, `docs/RULES.md` |

Final verification on the finished tree: `cargo build --release`, `cargo fmt --check` and
clippy with `-D warnings` are clean; **93 tests pass, 0 failed, 0 ignored**. Corpus reference
runs `runs/p4` / `runs/p4map` (baselines `runs/v5base` / `runs/v5basemap`), mutation runs
`runs/mutation-v5p4` / `runs/mutation-v5p4map` — all local and git-ignored. Errors are
unchanged at 2 in both modes; Phase 3 raises warnings by design (51 per models set without an
import map, 3 with one — the new `likely-undeclared-variable` rule, all triaged as false
positives; its Warning default is kept and recorded for a later revisit).

**D1 (housekeeping, §6): waived** by the owner on 2026-12-07 as not important — nothing was
deleted. No phase of this plan involved Onshape sessions, so everything added here ships
labelled "not tested in Onshape".

## Workspace status review

The workspace is one git repository, `feature-script-parser/`, at HEAD `9902b80`. Everything in
it is either project source (tracked: 229 files, plus 3 new and 21 modified files from Phase 0)
or local-only data (git-ignored; never committed, never shipped). The local-only data arrived in
one archive from a cloud machine where the repository was a child of the workspace root
`/workspace/fs-linter` and the data lay beside it. Here the data lies inside the repository
directory. Recorded runs therefore name files under that old root; `paths.local()` in
`tools/corpus/paths.py` maps them onto this one.

### Project source — tracked, the deliverable

| entry | purpose |
|---|---|
| `Cargo.toml`, `Cargo.lock`, `rustfmt.toml`, `LICENSE` | workspace of five crates (edition 2021), locked dependencies, formatter setting (`max_width = 140`), MIT licence |
| `crates/fs-syntax/` | lexer, error-recovering parser, AST, visitor, pretty-printer; no file I/O. Tests: `conformance.rs`, `corpus.rs` (parses the std copy and checks that printing and re-parsing gives the same tree) |
| `crates/fs-interp/` | tree-walking interpreter. The linter uses it in one place only, `fs-analysis/src/eval.rs`, to run std typechecks; the CLI's `eval` and `std-check` run it directly. Tests: `language.rs`, `std_library.rs` |
| `crates/fs-analysis/` | the semantic rules: registry (`rules.rs`), scopes (`scope/`), std graph (`stdgraph.rs`, `stdlib.rs`), features (`feature.rs`), bound specs (`bounds.rs`), imports (`imports.rs`), static evaluation (`eval.rs`), and the data (`data/std_index.json`, `data/onshape_facts.json`). Test: `analysis.rs` |
| `crates/fs-lint/` | driver: configuration, std-copy detection, conversion of findings to diagnostics, text/JSON output. Tests: `api.rs`, `docs.rs`, `fixtures.rs`, `onshape_golden.rs`, `policies.rs`, `std_library.rs`, `std_copy.rs` (new) |
| `crates/fscript/` | the CLI (`check`, `lint`, `rules`, `dump`, `tokens`, `stats`, `eval`, `std-check`) |
| `tests/fixtures/` | 58 regression fixtures written for this repo: `pass/` (14) and `fail/` (38) run with and without a std copy; `std/pass/` (3) and `std/fail/` (3) need the copy |
| `tests/onshape/` | the recorded Onshape 3132 evidence: `cases/` (45 calibration cases, `MANIFEST.md`, `results.csv`, `results/` observation notes, `tools/` generators) and `checks/` (17 follow-up checks, `RESULTS.md`) that `onshape_golden.rs` pins; `README.md` |
| `tests/support/` | `std_dir.rs` (new): the std-copy lookup shared by the std-dependent tests |
| `tools/corpus/` | 13 scripts (pull, unpack, measure, compare, triage, coverage, mutation, import map), `README.md`, and `manifest.json`, the sources-free list of the 415 pulled studios |
| `tools/extract_std_index.py` | extracts `std_index.json` from the official `library.html` |
| `tools/update_fixture_expectations.py` | rewrites the `// expect:` lines of fail fixtures |
| `docs/` | `ARCHITECTURE.md`, `GRAMMAR_AUDIT.md`, `JSON_SCHEMA.md`, `RULES.md` (generated from the registry; `docs.rs` fails on drift), `onshape-3132/` (snapshot of the case evidence) |
| `README.md`, `REVIEW.md` | project readme; v4 to v4.1 code-review notes |
| `docs/retired/v5-plan.md` | this plan, executed and retired (untracked; moved here from `PLAN.md` on 2026-12-07) |

### Local-only data — git-ignored; none of it is distributable

| entry | contents | role |
|---|---|---|
| `onshape-std-library-mirror/` | clone of github.com/javawizard/onshape-std-library-mirror, branch `without-versions`, commit `a2a7b13` (v2960): 265 `.fs`, licence and readme, own `.git` whose commits carry the FeatureScript version | `--std` for lint runs; the std-dependent tests |
| `corpus/dcowden-featurescript-fs/` | the pulled corpus: 85 document folders holding the 138 community models (third-party, no licence), `std__12312312/` (277 std studios as pulled), `manifest.json` (ids, names, owners, headers, imports), `skipped.json` (403/404), `README.md` (licensing note) | corpus measurements, mutation base, import map |
| `corpus/std-3132-snapshot/` | the std library at FS 3132, 277 files named by studio | `--std` variant in `measure.py` |
| `corpus/tmp-models/` | 85 links to the model document folders (everything except `std__*`) | the "models" sets of `measure.py` |
| `corpus/import-map.json` | 830 entries pointing at the 415 studio files, relative paths | `--import-map` |
| `corpus/mutation/`, `corpus/mutation-models/` | mutation recall runs of the frozen baseline binary (HEAD 685375e), 25 classes: `mutation/` on std files as base, `mutation-models/` on model files | history |
| `corpus/raw/`, `corpus/REPORT.md` | that binary's raw dumps (20) and its triage report | history |
| `corpus/pull/` | the browser-console scripts of the cloud pull | reference for a later pull |
| `corpus/dcowden-featurescript/` | clone of the link list the models come from (no `.fs`) | attribution only |
| `corpus/onshape-checks/`, `corpus/tools/` | duplicates of `tests/onshape/checks` and of `tools/corpus` (pinned to cloud paths and the baseline binary) | unused (§6) |
| `corpus-v4/runs/` | 20 recorded measurement runs of the v4 round (`o2` is 2 errors / 23 warnings) | cross-check baseline |
| `corpus-v4/mutation-{o2,v3,v4,v4map}/` | recorded v4 mutation runs | history |
| `corpus-v4/bin-o2/fscript` | the frozen binary behind `o2`; behaves like HEAD | reference |
| `corpus-v4/fixtures-*.json`, `verify*.log`, `mutation-*.log`, `verify.sh` | recorded fixture dumps and run logs | reference |
| `corpus-v4/refactor/` | the v4.1 refactor log and its one-off scripts | history |
| `corpus-v4/import-map.json` | the recorded map, with cloud paths | superseded by `corpus/import-map.json` |
| `corpus-v4/{v3,v4,v4map}/`, `corpus-v4/*.py` | three copies of `std_index.json`; cloud-pinned script copies | unused (§6) |
| `docs-cache/` | offline copy of the official FsDoc: 19 pages as `.html`, 18 of them also as `.txt`, one tutorial; 39 files | offline doc reference; `extract_std_index.py` reads its `library.html` |
| `runs/` | today's reference runs: `v5base/`, `v5basemap/`, `mutation-v5base/`, `mutation-v5basemap/`, `fixtures-v5.json` | the baseline for every later step |
| `onshape-cases/` | `tests/onshape/cases` plus `ready/` (45 version-stamped copies for pasting into Onshape) | unused without Onshape sessions (§6) |
| `fs-linter-bundle/` | `README-BUNDLE.md` (bundle note with the verification-document URL) and a byte-identical copy of the repository tree | unused (§6) |
| `cloud/` | `fs-linter-dev-bundle.zip` (63 MB), the archive the above arrived in | unused (§6) |
| `target` | link to `/opt/cargo/target`, this machine's shared build directory | build output |

Two rules follow from the table. A release is made from tracked files only (`git archive`).
And `cargo clean` is never run here: `target` is a link into a directory shared by every Rust
project on this machine.

---

## Scope

1. Workspace and harness made trustworthy (Phase 0, done).
2. Reproduce the two recorded Onshape markers still missing: check 09's `Expected a range`
   companion, check 11's `Enum used as parameter type must be exported`.
3. Report undeclared names in files whose imports cannot be resolved.
4. Cover the untested sketch API with fixtures.

No Onshape work in this phase. Every new finding therefore ships labelled "not tested in Onshape".

---

## 1. Verified state (2026-12-07, after Phase 0)

**Code.** HEAD `9902b80` plus the uncommitted Phase 0 changes (§3). `cargo build --release`
works; `cargo fmt --check` is clean; clippy with `-D warnings` is clean on the default toolchain
(1.99.1) and on 1.92.0; 89 tests pass, none skipped.

**Build output.** The global `~/.cargo/config.toml` sends every project to `/opt/cargo/target`;
`target` in the repo is a symlink to it. Never run `cargo clean` here: it would empty that shared
directory.

**Layout.** Described once, in the workspace status review at the top of this file: every
local-only directory sits inside the repo, untracked and git-ignored.

**Baselines** (138 models, `--std onshape-std-library-mirror`; every diagnostic compared, all six sets):

| reference run | errors | warnings | infos | equals recorded run |
|---|---|---|---|---|
| `runs/v5base` (no import map) | 2 | 23 | 302 | `corpus-v4/runs/o2` — `same.py o2 v5base` IDENTICAL |
| `runs/v5basemap` (import map) | 2 | 33 | 225 | `corpus-v4/runs/o2map` — IDENTICAL |

The 2 errors are in `hex-infill.fs` (`bound-spec-shape` + `precondition-analysis-failed`).

**Recall at HEAD** (`runs/mutation-v5base`, `runs/mutation-v5basemap`; 40 mutants per class; "hit" =
expected rule at the mutation's line, at least its registry default severity):

| class | no import map | with import map |
|---|---|---|
| `undeclared-variable` | 23/40 detected: 17 silent, 20 info, 3 other diagnostic | 33/40: 7 silent, 31 info, 2 other |
| `assign-undeclared` | 23/40: 17 silent, 23 info | 31/40: 9 silent, 31 info |
| `misspelled-std-fn` | 40/40, all warnings | 40/40 |
| `unknown-enum-member` | 40/40 detected, 38 as info | same |

The other 21 classes are identical with and without the map: 19 of them at 98–100%;
`unitless-existing` and `degree-existing` at 80% (8 each reported below the default).
`control-reformat` produces no diagnostic.

**Facts that drive the remaining work**

- 82 of the 138 models have unresolved imports; with the map 58. The remaining 78 sites are 63
  element ids: 16 external documents, and 37 ids inside 27 already-pulled documents. None is in
  `skipped.json`.
- An undeclared name is never reported as a warning on this corpus, for two reasons beyond the
  silent case: `unknown-identifier` is version-sensitive whenever the file has a std import
  (`scope/mod.rs:309-313`), so a header older than the std copy lowers it to info
  (`rules.rs:236`) even for a camelCase name no std version exports; and when a std module is
  missing from the copy, `std_index_only` makes every unknown name info (`scope/mod.rs:296-306`).
- Near-miss reporting under unresolved imports is implemented (`scope/mod.rs:269-280`) and measured
  at 40/40. Nothing to change there.

**Open items and their evidence**

| item | evidence |
|---|---|
| `Expected a range` | `tests/onshape/checks/RESULTS.md:95-102`: Onshape showed 26:36, 30:14 and **34:9** `definition.count: Expected a range`. HEAD emits the first two only (at 26:34 and 30:14). 34:9 is the `isInteger(definition.count, LEGACY_INT_BOUNDS);` use site; `docs/GRAMMAR_AUDIT.md:297` |
| Enum must be exported | `RESULTS.md:116-127`: **28:32** `definition.endBound: Enum used as parameter type must be exported` for `definition.endBound is BoundingType;` under a plain `import` of `geometry.fs`, plus 24:14 `precondition analysis failed`. HEAD emits neither. The rule (`feature.rs:829-841`) checks same-module enums only; `docs-cache/uispec.txt:87` ("must refer to an enum that this module exports"); std feature modules reach such enums through `export import` (`extrude.fs` -> `extrudeCommon.fs` -> `boundingtype.gen.fs`) |
| Missing message prefix | `feature.rs:833-837` pushes `enum-parameter-not-exported` before `add_param` (`feature.rs:395-406`) takes its slice, so `definition.<param>: ` is never applied. No test pins the message |
| Undeclared names | `scope/mod.rs:269-280` returns after the near-miss check when `opaque_imports` is set. In `assign()` (`:724-758`) an undeclared target goes through the same path, and the constant check (`:739`) covers locals and module globals only |
| Version cutoff | Mirror commit `a52c793c` = `[✨] Version 442.0`: `valueBounds.fs` drops `value >= boundSpec.min` / `value <= boundSpec.max` and requires `@size(value) == 1`. Known Onshape anchors: 347 accepts (check 09b), 3132 rejects (check 09) |
| Sketch coverage | Documented, referenced by no test: in `sketch.fs` `isIdForSketch`, `newSketch`, `skArc`, `skBezier`, `skEllipse`, `skEllipticalArc`, `skFitSpline`, `skImage`, `skPoint`, `skPolyline`, `skRectangle`, `skRegularPolygon`, `skText`, `canBeSketch`; in `query.fs` `sketchEntityQuery`, `qSketchFilter`, `qSketchRegion` |

---

## 2. Decision needed

**D1 — housekeeping (§6):** may the redundant copies be deleted?

*Resolved 2026-12-07: waived — the owner judged it not important. Nothing was deleted; §6
stays as the verified list should it ever be wanted.*

---

## 3. Phase 0 — done (uncommitted, no diagnostic change)

- `.gitignore`: the in-repo local-only directories and the `target` link.
- Std-copy lookup: `tests/support/std_dir.rs`, one candidate list included by the six
  std-dependent test files; `crates/fs-lint/tests/std_copy.rs` fails when no copy is found.
- `fscript rules --json`: the registry as JSON.
- Clippy: `eval.rs`, `feature.rs`, `imports.rs` (three mechanical fixes); the doc comment in
  `imports.rs`. Behaviour-neutral: both run comparisons IDENTICAL, and the 116 fixture-mode
  results equal `corpus-v4/fixtures-o2.json` (345 diagnostics each).
- `tools/corpus/paths.py`: in-repo defaults with the sibling locations as fallback,
  `RECORDED_RUNS`, and `local()` (maps recorded paths onto the repository).
- `tools/update_fixture_expectations.py`, `show.py`, `triage.py`, `triage2.py`: same lookup.
- `measure.py`: rebuilds `corpus/tmp-models` when its entries are stale.
- `gen_import_map.py` (new), `same.py` (mapped paths, recorded tags, exit status 1 on a
  difference).
- `mutate.py`: expected severities read from the registry; `--import-map`; `--out` required;
  the two precondition classes expect `precondition-unexpected-statement`; `control-bare-throw`
  is the class `bare-throw` (Onshape rejects `throw;`, cases 19 and 20); `enum-trailing-comma`
  dropped; `assign-undeclared` added.
- README (CLI, layout, testing) and `tools/corpus/README.md`.

---

## 4. The work (all executed — outcomes in "Final status")

Commands run from the repo root. `same.py A B` must print IDENTICAL at every gate.

### Phase 1 — `Expected a range` (check 09)

- `bounds.rs`: `BoundUses` (`:213-218`) records the use span next to the parameter; the legacy
  branch (`:282-300`) pushes a second `bound-spec-legacy-minmax` finding at the use span with
  `{param}: Expected a range`, version-sensitive. Same rule, so the existing `when_older` and
  feature-hiding policy apply. Inline specs get it too (that position is not Onshape-observed).
- `crates/fs-lint/tests/onshape_golden.rs`: check 09 gains `(34, Some(9), Error, ..., "definition.count: Expected a range")`.
- Fixtures: `fail/legacy_bound_spec.fs` (line 17 twice; also its stale "PENDING" header note),
  `fail/legacy_bound_spec_v347.fs`, `fail/onshape_checks_01_09.fs` — regenerate the expectation
  lines with `tools/update_fixture_expectations.py` and review.
- Registry evidence (`rules.rs:321-324`) records the 442 evidence; behaviour unchanged. Update
  `docs/GRAMMAR_AUDIT.md:297`, regenerate `docs/RULES.md`.

**Gate:** golden test; `same.py v5base <tag>` and `same.py v5basemap <tag>map` show only the new
infos, all in files with a header below 442; errors and warnings unchanged (2/23, 2/33).

### Phase 2 — enum parameter must be exported, imported enums (check 11)

- `model.rs`: record the module's export closure (own `export` items plus transitive
  `export import`, via `StdGraph::exports` / `Resolver::exports`); `build_full` (`:101-165`) ignores
  `item.export` on imports today.
- `feature.rs:829-841`: an enum supplied by the std graph or a resolved import must be in that
  closure. Stay silent when an import is unresolved or no std copy is loaded. Emit inside
  `add_param` so the message gets its `definition.<param>: ` prefix.
- Golden: check 11 gains 24:14 (`precondition-analysis-failed`) and 28:32.
- Update `docs/GRAMMAR_AUDIT.md:308-309`, the registry evidence (trigger confirmed by check 11;
  transitive `export import` chains not Onshape-observed), `docs/RULES.md`.

**Gate:** golden test; `fail/feature_parameters.fs` unchanged. Candidates on the models: 14
parameter specs in 13 files, each with at least one `export import`. Every file the rule flags is
inspected and listed before the phase closes.

### Phase 3 — undeclared names

- **3a, assignment targets.** In `assign()` (`scope/mod.rs:724-758`): a plain or compound
  assignment to a bare name that is no local, module global, std or resolved-import symbol is
  reported as `unknown-identifier` (Onshape's wording) even when `opaque_imports` is set, because
  an import cannot provide a variable. A std or resolved-import constant, function or predicate as
  target gives `assign-to-constant`.
- **3b, looks like a local.** New rule `likely-undeclared-variable` (scope, unverified, Warning) in
  the opaque branch of `reference()` (`:269-280`), after the annotation-local check and the near-miss
  check. It fires for a name that starts lowercase, is not a callee, is not ALL_CAPS, and is not
  supplied by a resolved import. Message keeps Onshape's wording and names the unresolved imports.
- **3c, info in old files.** The version policy lowers `unknown-identifier` to info for any file
  with an older header, including the camelCase names of 3a and 3b. Measure how many corpus infos
  would become warnings if such findings kept the rule's default, and report before changing it.
- Reword the `unresolved-import` summary (`rules.rs:242`) and the README paragraph. Extend
  `fail/unresolved_imports.fs` and the tests at `crates/fs-analysis/tests/analysis.rs:27` and
  `crates/fs-lint/tests/policies.rs` (the callee case; both stay valid).

**Gate:** mutation `undeclared-variable` from 23/40 (33/40 with the map) and `assign-undeclared`
from 23/40 (31/40) to 40/40 detected; `control-reformat` still silent. Every
`likely-undeclared-variable` hit on the 58 models with unresolved imports is triaged and reported
as true or false; the rule's default is revisited only with that list.

### Phase 4 — sketch coverage

- Fixtures with a valid call for each of the 17 symbols in §1, plus fail cases pinning arity,
  argument-type and unknown-field diagnostics. Minimal snippets written for this repo.
- A test that fails when a documented `sketch.fs` symbol is referenced by no fixture.

### Phase 5 — remaining imports and documentation

- `tools/corpus/UNRESOLVED_IMPORTS.md`: the 63 missing element ids (ids only), split into the 16
  external documents and the 37 ids in 27 pulled documents, for a later pull.
- README, `docs/ARCHITECTURE.md`, `REVIEW.md`; `docs/RULES.md` regenerated last.

---

## 5. Commands

```
cargo build --release
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                                  # 89 pass, 0 skipped

find -L corpus/tmp-models -name '*.fs' | wc -l          # 138
python3 tools/corpus/gen_import_map.py                  # corpus/import-map.json, 830 entries
python3 tools/corpus/measure.py <tag> target/release/fscript [--import-map corpus/import-map.json]
python3 tools/corpus/same.py <reference-tag> <tag>      # reference: v5base, v5basemap, o2, o2map
python3 tools/corpus/mutate.py --base corpus/dcowden-featurescript-fs --skip-dir-prefix std__ \
    --std onshape-std-library-mirror --out runs/<name> --cap 40 [--import-map corpus/import-map.json]
```

Shipping: from tracked files only (`git archive`); nothing under "Local-only data" in the
workspace status review is distributable.

---

## 6. Housekeeping (D1) — waived, not executed

Verified redundant; recommended for deletion:

- `fs-linter-bundle/` — repo copy identical to the tracked tree; `README-BUNDLE.md` holds only the
  Onshape verification-document URL.
- `onshape-cases/` — identical to `tests/onshape/cases` apart from `ready/` and a cloud-path script.
- `corpus/onshape-checks/` — identical to `tests/onshape/checks`.
- `corpus/tools/` — cloud-pinned duplicates of `tools/corpus/`.
- `corpus-v4/{v3,v4,v4map}/` — three copies of `std_index.json`, identical to the repo's.
- `corpus/dcowden-featurescript/` — clone of the link list; the ids are in the manifest.
- `cloud/` — the source archive (63,332,822 bytes, contains third-party sources).

Kept: `onshape-std-library-mirror/`, `corpus/` (without the two items above), `corpus-v4/`
(without the three copies), `docs-cache/`, `runs/`.
