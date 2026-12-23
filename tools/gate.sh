#!/usr/bin/env bash
# gate.sh — the project's gates, in one place.
#
#   tools/gate.sh              every gate, including the corpus half
#   tools/gate.sh --quick      the gates that need no third-party corpus
#
# The quick half runs anywhere (a fresh checkout, CI): the format, the lint, the build,
# the tests in both profiles, the corpus *tools'* own tests, and the recorded Onshape
# checks. The full half needs the pulled corpus (third-party, never committed) and the
# recorded runs; it is local-only by design.
#
# Every command runs through tools/step.py, where it can be watched: a step's output is
# written as it comes; while a step runs, a line every 20 seconds says how long it has run,
# its CPU time and its last line; a step is stopped at FS_STEP_TIMEOUT seconds (two hours).
# A gate that hangs is seen while it hangs, and it ends.
#
# Every gate is recorded: the run directory of the full half holds the reports, and
# docs/BASELINES.md holds the digests the reports are compared against.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

QUICK=0
for arg in "$@"; do
  case "$arg" in
    --quick) QUICK=1 ;;
    -h|--help) sed -n '2,16p' "${BASH_SOURCE[0]}"; exit 0 ;;
    *) echo "gate.sh: unknown option $arg" >&2; exit 2 ;;
  esac
done

# Resolve Cargo's actual output, including build.target-dir from local configuration.
if [ -z "${FSCRIPT_BIN:-}" ]; then
  target_dir="$(cargo metadata --no-deps --locked --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')"
  FSCRIPT_BIN="$target_dir/release/fscript"
fi
export FSCRIPT_BIN

# The Standard Library copy: the tests that need one skip without it, and
# crates/fs-lint/tests/std_copy.rs fails when it is missing.
if [ -z "${FS_STD_DIR:-}" ]; then
  for d in "$ROOT/onshape-std-library-mirror" "$ROOT/../onshape-std-library-mirror"; do
    if [ -d "$d" ]; then export FS_STD_DIR="$d"; break; fi
  done
fi

step() { printf '\n=== %s === [%s]\n' "$1" "$(date +%H:%M:%S)"; }
run() {  # run <name> <command...>: through tools/step.py, watched
  local name="$1"; shift
  python3 tools/step.py --name "$name" -- "$@"
}

step "format"
run "format" cargo fmt --check

step "lint (the workspace's own deny list)"
run "clippy" cargo clippy --workspace --all-targets --locked -- -D warnings

step "build"
run "build" cargo build --release --locked

step "the documentation"
run "rustdoc" env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked

step "tests (debug)"
run "tests (debug)" cargo test --workspace --locked

step "tests (release)"
run "tests (release)" cargo test --workspace --release --locked

step "the fuzz gate"
# Hostile input: the parser and the linter must survive it. The inputs are
# generated from a seed, so a failure is reproducible.
export FS_FUZZ_INPUTS="${FS_FUZZ_INPUTS:-2000}"
run "fuzz (fs-syntax)" cargo test -p fs-syntax --test fuzz --locked
run "fuzz (fs-lint)" cargo test -p fs-lint --test fuzz --locked

step "the tools' own tests"
run "the corpus tools' tests" python3 -m unittest discover -s tools/corpus/tests
run "the step runner's tests" python3 -m unittest discover -s tools/tests

step "scratch tab cleanup (simulated document)"
run "scratch tab cleanup" node --test tools/onshape/studios.test.mjs

step "the recorded Onshape checks"
run "the recorded checks" python3 tools/onshape/check.py verify
run "the records" python3 tools/onshape/record.py --check

step "the Standard Library name history"
if [ "$QUICK" = "1" ]; then
  run "the name history (the mirror)" python3 tools/corpus/std_history.py --check-mirror
else
  run "the name history" python3 tools/corpus/std_history.py --check
fi

step "the Standard Library re-exports on record"
if [ -n "${FS_STD_DIR:-}" ]; then
  run "the re-exports on record" python3 tools/extract_std_index.py --reexports "$FS_STD_DIR" crates/fs-analysis/data/std_index.json --check
else
  echo "skipped: no Standard Library copy (set FS_STD_DIR)"
fi

step "the baseline document"
run "the baseline document" python3 tools/update_baselines.py --check

if [ "$QUICK" = "1" ]; then
  printf '\nquick gates done (the corpus, mutation and RSS gates were skipped)\n'
  exit 0
fi

# Use the same corpus location as the Python tools for all three measurements.
export FS_CORPUS_DIR="$(python3 -c 'from tools.corpus.paths import CORPUS; print(CORPUS)')"
if [ ! -d "$FS_CORPUS_DIR" ]; then
  echo "gate.sh: full verification needs the local corpus. Use --quick for the portable gates." >&2
  exit 1
fi

RUN_DIR="${FS_RUNS_DIR:-$ROOT/runs/gate-$(date +%Y%m%d-%H%M%S)}"
mkdir -p "$RUN_DIR"
export FS_RUNS_DIR="$RUN_DIR"
echo "run directory: $RUN_DIR"

step "the corpus (both map modes)"
run "measure candidate" python3 tools/corpus/measure.py candidate "$FSCRIPT_BIN"
run "measure candidate-map" python3 tools/corpus/measure.py candidate-map "$FSCRIPT_BIN" --import-map "$FS_CORPUS_DIR/import-map.json"

step "the corpus against the recorded baselines"
run "same unmapped" python3 tools/corpus/same.py --baseline "$RUN_DIR/candidate" unmapped
run "same mapped" python3 tools/corpus/same.py --baseline "$RUN_DIR/candidate-map" mapped

step "the mutation suites"
for suite in mutation-v6p4 mutation-v6p4map mutation-p2b; do
  args=()
  if [ "$suite" = "mutation-v6p4map" ]; then
    args=(--import-map "$FS_CORPUS_DIR/import-map.json")
  fi
  run "relint $suite" python3 tools/corpus/mutate.py --relint "runs/$suite" --out "$RUN_DIR/$suite" \
    --bin "$FSCRIPT_BIN" --jobs 2 "${args[@]}"
  run "same $suite" python3 tools/corpus/same.py --baseline "$RUN_DIR/$suite/results.json" "$suite"
done
run "mutation-ops" python3 tools/corpus/mutate.py --base "$FS_CORPUS_DIR/dcowden-featurescript-fs" \
  --import-map "$FS_CORPUS_DIR/import-map.json" --std "$FS_STD_DIR" \
  --bin "$FSCRIPT_BIN" --jobs 2 --seed 1 --cap 20 --per-file 2 \
  --classes pattern-name-mismatch,query-union-id,std-const-collision,changed-duplicate-const,missing-conditional-field,control-reformat \
  --require-complete-recall --out "$RUN_DIR/mutation-ops"
run "same mutation-ops" python3 tools/corpus/same.py --baseline "$RUN_DIR/mutation-ops/results.json" mutation-ops

step "peak memory"
if command -v /usr/bin/time > /dev/null; then
  /usr/bin/time -f 'peak RSS: %M KiB' "$FSCRIPT_BIN" lint "$FS_CORPUS_DIR/tmp-models" \
    --std "$FS_STD_DIR" --import-map "$FS_CORPUS_DIR/import-map.json" --format json > /dev/null \
    2> "$RUN_DIR/rss.txt"
  cat "$RUN_DIR/rss.txt"
else
  echo "/usr/bin/time is missing: the peak memory is not measured"
fi

printf '\nall gates done; run directory: %s\n' "$RUN_DIR"
