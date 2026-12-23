# The gates

Every gate of the project, what it proves, and how to run it. `tools/gate.sh` runs them
in order; `--quick` runs the half that needs no third-party corpus.

    tools/gate.sh            every gate, including the corpus half (local only)
    tools/gate.sh --quick    the gates that run anywhere, CI included

## What a run prints

Every command of the gate runs through `tools/step.py`, so that a run can be followed while it
is far from over:

    === tests (debug) === [14:02:58]
    [14:03:01] start tests (debug) (pid 4121): cargo test --workspace --locked
    ... the tests' own output, written as it comes ...
    [14:03:21] ... tests (debug): 20 s elapsed, cpu 39.5 s in 14 processes, 118 lines, last: "..."
    [14:09:40] end tests (debug): exit 0 after 399 s, cpu 1301.2 s, 9412 lines

A step still running reports itself every 20 seconds: how long it has run, the CPU time of its
processes, and its last line. A step with neither output nor CPU since the previous line says so.
A step is stopped at `FS_STEP_TIMEOUT` seconds (two hours unless set; `0` is no limit): its whole
process group ends, its last lines are repeated, and the gate exits 124. A command's exit code is
the gate's own for that step, as before.

The corpus measurement (`tools/corpus/measure.py`) names each of its six sets before it lints the
set and its duration after. The mutation tool (`tools/corpus/mutate.py`) counts the base copies
and the mutants it has linted, at most one line in five seconds. `tools/step.py` runs any command
this way (`--name`, `--timeout`, `--heartbeat`, `--log FILE`); its tests are under `tools/tests/`.

## The quick half

The quick gates use Rust, Python 3, Node.js 22.7+ and the pinned Standard Library
mirror with its Git history. CI runs them for pull requests and pushes to main, master
and release branches.

| gate | command | proves |
|---|---|---|
| format | `cargo fmt --check` | the code is formatted (`rustfmt.toml`, max width 140) |
| lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | the workspace's own deny list holds: no `unwrap`, no `expect`, no `panic`, no silent `as` conversion, no unchecked arithmetic or indexing (`Cargo.toml`, `[workspace.lints.clippy]`). Test code is relaxed through `clippy.toml` and the `#![cfg(test)]` header of each integration test file |
| build | `cargo build --release --locked` | the release build compiles with the recorded lockfile |
| tests | `cargo test --workspace --locked` | the unit and integration tests, in a debug build |
| tests (release) | `cargo test --workspace --release --locked` | the same in a release build: the limits' stack figures differ between the two |
| corpus tools | `python3 -m unittest discover -s tools/corpus/tests` | the corpus tools' own guardians (M06, M14) |
| step runner | `python3 -m unittest discover -s tools/tests` | `tools/step.py` writes a command's output as it comes, reports a running step, stops a step at its time limit together with all it started, and ends its command when the runner itself is killed |
| Onshape records | `python3 tools/onshape/check.py verify` | every check file has a record; its latest harness run was made from the file's present bytes (sha256), completed and round-tripped; every expectation is a recorded Onshape notice |
| Onshape records | `python3 tools/onshape/record.py --check` | `tests/onshape/checks/RESULTS.md` is the generated form of `results.json` |
| scratch cleanup | `node --test tools/onshape/studios.test.mjs` | cleanup preserves the permanent elements the document holds and requires the pre-creation inventory, deletes through the Element API alone, and reports a tab the server did not delete |
| std history | `python3 tools/corpus/std_history.py --check-mirror` | the 200 versions in the public mirror reproduce the corresponding portion of the embedded history |
| std re-exports | `python3 tools/extract_std_index.py --reexports "$FS_STD_DIR" crates/fs-analysis/data/std_index.json --check` | the `reexports`, `source_modules` and `callable_values` recorded in `std_index.json` are those of the Standard Library copy (skipped without one) |
| baselines | `python3 tools/update_baselines.py --check` | `docs/BASELINES.md` is the generated form of `docs/baselines.json` |

The std copy is found through `FS_STD_DIR`, `FS_CORPUS_DIR`, the linted file's own
directory or an ancestor of it (`STD_DIR_NAMES` in `crates/fs-lint/src/lib.rs`). Without
one, the std-dependent tests skip with a note, and `crates/fs-lint/tests/std_copy.rs`
fails: a green run without a std copy says nothing about them.

## The corpus half

These need the pulled corpus (third-party models with no stated license, never
committed) and the recorded runs (`runs/`, git-ignored). The full gate also runs
`std_history.py --check` with the local 3132 snapshot to verify the entire embedded history. They are local by design: the
digests that stand in for them are in `docs/BASELINES.md`.

| gate | command | proves |
|---|---|---|
| corpus | `python3 tools/corpus/measure.py candidate "$FSCRIPT_BIN"` | six reports over the models and the std copy: nothing changed in the linter's output |
| corpus (mapped) | `python3 tools/corpus/measure.py candidate-map "$FSCRIPT_BIN" --import-map corpus/import-map.json` | the same with the import map, which resolves 63 element ids the unmapped run cannot |
| corpus baseline | `python3 tools/corpus/same.py --baseline "$RUN_DIR/candidate" unmapped` | the normalized findings match the `v22` baseline |
| corpus baseline | `python3 tools/corpus/same.py --baseline "$RUN_DIR/candidate-map" mapped` | the normalized findings match the `v22map` baseline |
| mutation suites | `python3 tools/corpus/mutate.py --relint "runs/$suite" ...` + deterministic `mutation-ops` | the 974 + 974 + 90 recorded mutants plus the 75 operation/semantic corpus mutants are detected with complete recall and matching digests |
| mutation baseline | `python3 tools/corpus/same.py --baseline "$RUN_DIR/$suite/results.json" "$suite"` | the same, by digest |
| peak memory | `/usr/bin/time -f '%M' fscript lint corpus/tmp-models --std ... --import-map ... --format json` | records peak RSS for comparison with `docs/BASELINES.md` |

The digests are over the normalized diagnostics of a report — the file relative to the
corpus root, the byte offset, the rule, the severity, the message and the basis — sorted.
They are therefore the same on every machine, and a baseline can be recorded in the
repository without any third-party source in it.

## The live Onshape gates

These need a signed-in session and the browser harness (`tools/onshape/driver.mjs`).
They are never run by CI.

| gate | command | proves |
|---|---|---|
| session | `python3 tools/onshape/probe.py --markdown`, `probe.py --check` | the session is live, the account's parser is the reference version (3149 since the session of 2026-12-13; 3132 before), and the recorded probe agrees |
| a check | `tools/onshape/check.py merge <capture.json>`, `check.py accept <check>.fs`, then `record.py --write` | one check file's Onshape notices are recorded, its `expect` list is derived from the run (`accept` refuses a linter finding that has no recorded Onshape notice until an entry with `linter_only` and its reason stands for it), and the golden test pins the linter's findings against it |
| run time | a scratch Feature Studio with the check's bytes, a scratch Part Studio with its features inserted, then `check.py runtime <capture.json>` and `record.py --write` | a probe's report after regeneration is recorded beside the static run of the same bytes (`results.runtime_run`), and the scratch tabs are deleted by element id (`studios.mjs`, whose checks decide, not the server's status) |

The rules of a live round: third-party documents are opened read-only, and the only
writes are scratch tabs of the verification document (create, fill, commit, delete).
Before a delete, the harness checks that the tab it deletes is the one it created. A
signed-out session stops the work: nobody handles a password or a verification code. The two
exceptions were the sessions of 2026-12-21 and 2026-12-22, when the owner authorized the agent in
writing, each time for that session, to sign in with a password the owner keeps in a file
(`tests/onshape/PROBE.md`, the findings of those sessions); it was shown nowhere, and neither
authorization stands for a later session.

## What a change has to keep

A change to the linter's behaviour is only accepted when:

1. the quick half is green (fmt, lint, both test profiles, the recorded checks);
2. the corpus half is green, or the difference is **classified and recorded**: which
   diagnostic moved, why, and what evidence says the new behaviour is the right one;
3. the baseline digests are updated when the change is intended
   (`python3 tools/update_baselines.py` after editing `docs/baselines.json`);
4. a new guardian test fails on the pre-change code and passes on the new one — the
   project's rule since the memory audit;
5. the rule registry, the generated documents (`docs/RULES.md`) and the audit documents
   (`docs/GRAMMAR_AUDIT.md`, `REVIEW.md`) are updated with it.
