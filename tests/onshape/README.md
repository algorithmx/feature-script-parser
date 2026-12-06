# Onshape evidence

Everything here was written for this repo and run in Onshape FeatureScript 3132 (Feature
Studios in a private document); no third-party code.

* `cases/`: the 45 calibration cases (`NN-slug.fs`), `MANIFEST.md` (what each case tests,
  the markers expected, the doc sections), `results.csv` and `results/batch*.md` (what
  Onshape showed: marker colour, position and text, console probes), `results-template.csv`,
  `apply_version.sh` (stamps a `FeatureScript` version into copies for pasting) and
  `tools/` (`gen.py` regenerates the cases and the manifest from `cases_[abc].py`;
  `build_results_csv.py` builds `results.csv` from the batch notes).
* `checks/`: the corpus follow-up checks 01–15 (with 09b, 11b) and `RESULTS.md` (all
  results in, re-run 2026-12-06).

Onshape-confirmed behaviour is wired into the cargo tests:

* fixtures whose first line is `// fixture: Onshape-confirmed (FS 3132), ...` in
  `tests/fixtures/` (rule and line of every expectation);
* `crates/fs-lint/tests/onshape_golden.rs`: lints every file in `checks/` with the std
  copy and compares rule, severity, line (and column where Onshape's marker starts at the
  same place) and message with what Onshape showed; clean checks must stay clean;
* the evidence column of `docs/RULES.md` (from the registry's `.onshape(...)`).
