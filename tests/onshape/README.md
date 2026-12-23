# Onshape evidence

Everything here was written for this repo and run in Onshape FeatureScript 3132 (Feature
Studios in a private document); no third-party code. The checks were run again on 2026-12-13
with the account's parser at 3149 and read the same (`PROBE.md`).

* `cases/`: the 45 calibration cases (`NN-slug.fs`), `MANIFEST.md` (what each case tests,
  the markers expected, the doc sections), `results.csv` and `results/batch*.md` (what
  Onshape showed: marker colour, position and text, console probes), `results-template.csv`,
  `apply_version.sh` (stamps a `FeatureScript` version into copies for pasting) and
  `tools/` (`gen.py` regenerates the cases and the manifest from `cases_[abc].py`;
  `build_results_csv.py` builds `results.csv` from the batch notes).
* `checks/`: one file per question about Onshape's behaviour (95 files: 70 after the
  v6 round — 62 re-captured with their final header, then 43 `call-arity` on a std `const`
  function literal, 44 the valid lookup-table form, 45 the import of a Part Studio, and
  46–46e the import of another tab of the document, plain, namespaced and as an enum
  parameter type — six grammar questions of the session of 2026-12-08, checks 47–52,
  check 53 of the session of 2026-12-13, the operand kinds `+` and `-` take, checks 54a–54l of
  the session of 2026-12-21, a declaration beside an import of the same name: the matrix of
  declaration kinds, the version of the import, the members of such an enum, the notices at the
  uses of the name, and `var` at the top level, and check 55 of that session, the first run-time
  record: what regeneration makes of profiles that touch; checks 56, 56b, 57, 58 and 58b of
  the session of 2026-12-22: a pipe's bound spec, named and inline, then each bad form through a
  pipe, a nested function's parameters at the outer calls, a predicate whose body draws, and
  `return` in a predicate),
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
* `pending/`: four checks written and not yet recorded: 14b and 21c, and, of 2026-12-23, 59
  (the forms of `return` a predicate refuses) and 60 (a predicate that draws, at run time). What
  is left of the v6 plan is run-time observation (case 12 with Monitor on, the regeneration
  halves of checks 14 and 21b); since the session of 2026-12-21 the harness has a channel to run
  time (check 55: a scratch Part Studio, no Monitor), and the three can be taken through it
  (`pending/README.md`).
* `differential/`: the scorecard against Onshape on the same text — corpus studios opened
  read-only (2a) and mutants through the uncommitted buffer (2b) — with its raw numbers.

## The element ids of the verification document

`tools/onshape/session.json` names the document's elements. The Feature Studio of the
document was deleted by accident on 2026-12-08 and recreated with the text it held (the
text of check 09), so **its element id changed**: it was `c0c76426e489e5a9158a36e3` and
is now `b74348fe8f9f7332da84bef5`. The Part Studio (`5c4827037dfdd49592efe95a`) and the
Assembly (`52c05fbf7f578fbb18aa6c55`) are the ones they were.

No record of the checks was invalidated by that: a record holds the check file's bytes,
its hash and Onshape's notices, never the id of the element it was read from, and every
one of the 76 records was made from the file's present bytes (`check.py verify` says so).
The recreated studio shows the same three notices at the same lines as the original's
record did.

The delete went wrong because the context menu acts on the *active* tab, and the active
tab was the document's own studio. `tools/onshape/studios.mjs` deletes by element id
instead, and checks the document's element list before and after: the target must be a
Feature Studio, the elements to keep must be there, and afterwards the target must be
gone and the others untouched.

Onshape-confirmed behaviour is wired into the cargo tests:

* fixtures whose first line is `// fixture: Onshape-confirmed (FS 3132), ...` in
  `tests/fixtures/` (rule and line of every expectation);
* `crates/fs-lint/tests/onshape_golden.rs`: lints every file in `checks/` with the std
  copy and compares rule, severity, line (and column where Onshape's marker starts at the
  same place) and message with what Onshape showed; clean checks must stay clean. An
  `expect` entry whose Onshape marker is yellow where the linter reports an info by a
  recorded decision carries `"onshape": "warning"` (check 19b);
* the evidence column of `docs/RULES.md` (from the registry's `.onshape(...)`).
