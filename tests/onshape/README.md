# Onshape evidence

Everything here was written for this repo and run in Onshape FeatureScript 3132 (Feature
Studios in a private document); no third-party code.

* `cases/`: the 45 calibration cases (`NN-slug.fs`), `MANIFEST.md` (what each case tests,
  the markers expected, the doc sections), `results.csv` and `results/batch*.md` (what
  Onshape showed: marker colour, position and text, console probes), `results-template.csv`,
  `apply_version.sh` (stamps a `FeatureScript` version into copies for pasting) and
  `tools/` (`gen.py` regenerates the cases and the manifest from `cases_[abc].py`;
  `build_results_csv.py` builds `results.csv` from the batch notes).
* `checks/`: one file per question about Onshape's static behaviour (76 files: 70 after the
  v6 round — 62 re-captured with their final header, then 43 `call-arity` on a std `const`
  function literal, 44 the valid lookup-table form, 45 the import of a Part Studio, and
  46–46e the import of another tab of the document, plain, namespaced and as an enum
  parameter type — and six grammar questions of the session of 2026-12-08, checks 47–52),
  each
  with its header (`// CHECK`, `// WHY`, the linter's state before the check, `// OBSERVE`,
  the final `// LINTER:` / `// DECISION:`), `results.json` (every run with the file's sha256
  and Onshape's notices verbatim; the `expect` list the golden test pins), `RESULTS.md`
  (generated from it by `tools/onshape/record.py`) and the tools in `tools/onshape/`
  (`driver.mjs`, `check.py`, `rebuild.py`). A record is of the file's bytes: edit a header
  and the file needs another run (`check.py verify` says so). The final lines stand at the
  end of the file for checks 04, 05 and 15, whose runtime evidence of the v4 round keeps its
  line numbers. A file named `<element id>.fs` is not a check but the text of an imported
  tab (`496837450ae53b0b1f5abc67.fs`: the scratch tab of checks 46–46e, deleted after
  them), which resolves their imports offline; `check.py` and the golden test skip it.
* `pending/`: no file. What is left of the v6 plan is run-time observation (case 12 with
  Monitor on, the regeneration halves of checks 14 and 21b), which needs a feature inserted
  in a Part Studio (`pending/README.md`).
* `differential/`: the scorecard against Onshape on the same text — corpus studios opened
  read-only (2a) and mutants through the uncommitted buffer (2b) — with its raw numbers.

Onshape-confirmed behaviour is wired into the cargo tests:

* fixtures whose first line is `// fixture: Onshape-confirmed (FS 3132), ...` in
  `tests/fixtures/` (rule and line of every expectation);
* `crates/fs-lint/tests/onshape_golden.rs`: lints every file in `checks/` with the std
  copy and compares rule, severity, line (and column where Onshape's marker starts at the
  same place) and message with what Onshape showed; clean checks must stay clean. An
  `expect` entry whose Onshape marker is yellow where the linter reports an info by a
  recorded decision carries `"onshape": "warning"` (check 19b);
* the evidence column of `docs/RULES.md` (from the registry's `.onshape(...)`).
