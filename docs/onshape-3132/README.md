# Onshape FeatureScript 3132 calibration evidence

Snapshot of `../../../onshape-cases/` (outside this repository) so the evidence travels with
the code:

* `MANIFEST.md`: the 45 probe cases, the tagged lines and the linter's predictions before
  calibration (the case files themselves are `onshape-cases/ready/NN-*.fs`).
* `observations/batch*.md`: what the Onshape editor and Part Studio showed (2026-12-06,
  ~19:45–20:40 Asia/Shanghai).
* `results.csv`: one row per case and tagged marker (plus untagged markers and probe
  rows): linter prediction, observed severity and message, console output, verdict
  (CONFIRMS / MIXED / CONTRADICTS against the prediction; UNVERIFIED where a parse error
  masked the line; INCONCLUSIVE), and `linter_now`, the linter's output after calibration.
* `build_results_csv.py`: regenerates `results.csv` (run it from `onshape-cases/tools/`).

**This is a frozen snapshot of the round of 2026-12-06.** Its `predicted` and `linter_now`
columns are the linter of that round. The current, regenerable copy is
`tests/onshape/cases/results.csv`: its `observed_*` columns are the same observations,
its linter columns follow the linter of today (rebuild with
`tests/onshape/cases/tools/gen.py` and then `build_results_csv.py`).
