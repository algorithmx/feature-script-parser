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
# Every gate is recorded: the run directory of the full half holds the reports, and
# docs/BASELINES.md holds the digests the reports are compared against.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

QUICK=0
for arg in "$@"; do
  case "$arg" in
    --quick) QUICK=1 ;;
    -h|--help) sed -n '2,12p' "${BASH_SOURCE[0]}"; exit 0 ;;
    *) echo "gate.sh: unknown option $arg" >&2; exit 2 ;;
  esac
done

# The release build, where it actually is. A machine-local .cargo/config.toml may send
# the build elsewhere; FSCRIPT_BIN wins, then CARGO_TARGET_DIR, then ./target.
if [ -z "${FSCRIPT_BIN:-}" ]; then
  if [ -n "${CARGO_TARGET_DIR:-}" ]; then
    FSCRIPT_BIN="$CARGO_TARGET_DIR/release/fscript"
  else
    FSCRIPT_BIN="$ROOT/target/release/fscript"
  fi
fi
export FSCRIPT_BIN

# The Standard Library copy: the tests that need one skip without it, and
# crates/fs-lint/tests/std_copy.rs fails when it is missing.
if [ -z "${FS_STD_DIR:-}" ]; then
  for d in "$ROOT/onshape-std-library-mirror" "$ROOT/../onshape-std-library-mirror"; do
    if [ -d "$d" ]; then export FS_STD_DIR="$d"; break; fi
  done
fi

step() { printf '\n=== %s ===\n' "$1"; }

step "format"
cargo fmt --check

step "lint (the workspace's own deny list)"
cargo clippy --workspace --all-targets --locked -- -D warnings

step "build"
cargo build --release --locked

step "the documentation"
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked

step "tests (debug)"
cargo test --workspace --locked

step "tests (release)"
cargo test --workspace --release --locked

step "the fuzz gate"
# Hostile input: the parser and the linter must survive it. The inputs are
# generated from a seed, so a failure is reproducible.
export FS_FUZZ_INPUTS="${FS_FUZZ_INPUTS:-2000}"
cargo test -p fs-syntax --test fuzz --locked
cargo test -p fs-lint --test fuzz --locked

step "the corpus tools' own tests"
python3 -m unittest discover -s tools/corpus/tests

step "the recorded Onshape checks"
python3 tools/onshape/check.py verify
python3 tools/onshape/record.py --check

step "the Standard Library name history"
python3 tools/corpus/std_history.py --check

step "the baseline document"
python3 tools/update_baselines.py --check

if [ "$QUICK" = "1" ]; then
  printf '\nquick gates done (the corpus, mutation and RSS gates were skipped)\n'
  exit 0
fi

# The corpus half: third-party models and the recorded runs. Absent on a fresh checkout.
if [ ! -d "${FS_CORPUS_DIR:-$ROOT/corpus}" ] && [ ! -d "$ROOT/../corpus" ]; then
  echo "gate.sh: no corpus (third-party models are never committed); the corpus, mutation" >&2
  echo "         and RSS gates are skipped. Run tools/gate.sh --quick for the rest." >&2
  exit 0
fi

RUN_DIR="${FS_RUNS_DIR:-$ROOT/runs/gate-$(date +%Y%m%d-%H%M%S)}"
mkdir -p "$RUN_DIR"
export FS_RUNS_DIR="$RUN_DIR"
echo "run directory: $RUN_DIR"

step "the corpus (both map modes)"
python3 tools/corpus/measure.py candidate "$FSCRIPT_BIN"
python3 tools/corpus/measure.py candidate-map "$FSCRIPT_BIN" --import-map corpus/import-map.json

step "the corpus against the recorded baselines"
python3 tools/corpus/same.py --baseline "$RUN_DIR/candidate" unmapped
python3 tools/corpus/same.py --baseline "$RUN_DIR/candidate-map" mapped

step "the mutation suites"
for suite in mutation-v6p4 mutation-v6p4map mutation-p2b; do
  args=()
  if [ "$suite" = "mutation-v6p4map" ]; then
    args=(--import-map corpus/import-map.json)
  fi
  python3 tools/corpus/mutate.py --relint "runs/$suite" --out "$RUN_DIR/$suite" \
    --bin "$FSCRIPT_BIN" --jobs 2 "${args[@]}"
  python3 tools/corpus/same.py --baseline "$RUN_DIR/$suite/results.json" "$suite"
done

step "peak memory"
if command -v /usr/bin/time > /dev/null; then
  /usr/bin/time -f 'peak RSS: %M KiB' "$FSCRIPT_BIN" lint corpus/tmp-models \
    --std "$FS_STD_DIR" --import-map corpus/import-map.json --format json > /dev/null \
    2> "$RUN_DIR/rss.txt"
  cat "$RUN_DIR/rss.txt"
else
  echo "/usr/bin/time is missing: the peak memory is not measured"
fi

printf '\nall gates done; run directory: %s\n' "$RUN_DIR"
