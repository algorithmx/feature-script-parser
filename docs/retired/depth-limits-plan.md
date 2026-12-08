# Next stage — parser and interpreter depth limits

> **RETIRED — executed 2026-12-08.** Both items are closed and gated: R2 (parser depth) and
> R1 (interpreter recursion and cyclic value display). A third item of the same class, R3 (a
> value made deep by a loop, which `Drop`, equality and printing still recurse over), was found
> on the way and is recorded as open in `docs/MEMORY_AUDIT.md`. This file is kept as the record
> of what was planned and why. Outcomes are in the *Depth limits* section of `REVIEW.md` and in
> `docs/MEMORY_AUDIT.md` (the R1-R3 outcomes and section 9: limits, stack figures, test
> profiles, peak RSS, run directory). The queued work listed at the end was not started and
> stays on the diagnostic backlog. Do not add work here — open a new plan instead.

## Final status (2026-12-08)

| Part | Result | Evidence |
|---|---|---|
| §1 R2, parser recursion and tree height | done: `fs_syntax::MAX_TREE_DEPTH` = 128; spanned limit error; recovery keeps what follows; the interpreter's frames were the one consumer traversal changed | `fs-syntax/tests/limits.rs`, `fscript/tests/limits.rs`, `fs-lint/tests/limits.rs` |
| §2 R1, evaluation depth | done: `DEFAULT_MAX_CALL_DEPTH` = 64 and `DEFAULT_STACK_BUDGET` = three quarters of the documented 2 MiB; fuel budget untouched; std tests pass at the default (the library needs 6) | `fs-interp/tests/limits.rs`, `fs-analysis/tests/eval_limits.rs`, `eval_fuel.rs` |
| §2 R1, value formatting | done: a cyclic box prints `box(...)`, a shared acyclic box in full; ordinary output byte-identical | `fs-interp/tests/cyclic_values.rs` |
| Verification and handoff | all steps pass: 150 tests in debug and in release, corpus and mapped corpus byte-identical to v16, 974 + 974 + 90 mutant records identical, peak RSS 165,372 KiB (baselines 165,252 and 165,408), 0 clippy findings introduced | `runs/hardening-mP6iOR1t` |
| Beyond the plan | entry points unwind-safe (a panicking kernel no longer leaves state or is lost); R3 recorded as open | `REVIEW.md` items 3 and 6 |

**Outcome.** Close R2 (parser and AST depth) and R1 (interpreter recursion and cyclic value display), the two items the December 8 audit explicitly deferred. A file that reaches a local resource limit should produce a usable result through the CLI or library, and the next file or evaluation should still run. Ordinary inputs must retain their diagnostics, AST representation and evaluation results. [Memory audit, §§4 and 8](../MEMORY_AUDIT.md) · [Work log](../../REVIEW.md)

## Evidence for choosing limits

On December 8, the workspace release parser read all 684 files in the three inputs used by the corpus runs, with zero hard parse errors. The two maxima below measure different things. **Open delimiters** counts simultaneously open parentheses, brackets and braces using lexer tokens. **Tree depth** counts active `Expr`, `Stmt` and `Block` nodes along a parser-produced tree path using the existing visitor. [Lexer](../../crates/fs-syntax/src/lexer.rs) · [AST visitor](../../crates/fs-syntax/src/visit.rs)

| Input | Files | Max open delimiters | Max tree depth | File at max tree depth |
|---|---:|---:|---:|---|
| Pulled models, excluding bundled std copies | 142 | 16 | 33 | `beam-feature.fs` |
| Std mirror | 265 | 12 | 32 | `moveFace.fs` |
| Std 3132 snapshot | 277 | 12 | 32 | `moveFace.fs` |

The interpreter’s current default is 2,000 calls. In a release-build probe, all four existing std integration tests passed with the public call limit set to 8, 16 and 32 in turn. Those tests cover loading the library, forcing its constants and evaluating real std functions. They give a compatibility sample. The native-stack margin in debug and release builds still needs measuring before selecting a default. [Interpreter entry points](../../crates/fs-interp/src/interp/mod.rs) · [Std integration tests](../../crates/fs-interp/tests/std_library.rs)

The verified starting point is 121 passing Rust tests, five passing Python tests and 70 recorded Onshape checks. Two fresh single-process runs of the 142 mapped models against the mirror exactly matched `runs/v16map/models_mirror.json` (0 errors, 39 warnings, 256 infos). Peak RSS was 165,252 and 165,408 KiB, about 161.4 MiB. The v15 and v16 corpus and mutation result JSON files also matched byte for byte.

## 1. Bound parser recursion and the tree it returns (R2)

- Track recursive descent across expression and statement parsing, including unbraced statements, unary and assignment expressions, and lambda bodies. Track constructed tree height as binary and postfix chains are assembled in loops. Check before attaching another node so cleanup of a rejected branch also stays bounded. Keep the bookkeeping in the parser and preserve the serialized AST.
- Use the measured maxima as compatibility floors. Choose limits with headroom for ordinary programs, then verify the deepest accepted examples through visiting, printing, JSON dumping, analysis and drop. Run boundary checks in a child process on a documented stack size in both debug and release. If a consumer cannot handle the accepted corpus depth with headroom, change its traversal before lowering the limit.
- **Acceptance.** Exercise both sides of each boundary with small test budgets. `parse_expr` and `parse_module` return a spanned error identifying the implementation limit. `parse_module_recovering` advances past the rejected construct and retains a following valid declaration. Verify this through `fscript check`, `dump` and `lint --format json`, including the recovered-file count, diagnostic span and exit status. A wide array with shallow elements and an ordinary long file should still pass. [Parser and recovery](../../crates/fs-syntax/src/parser.rs) · [Linter’s recovered-tree handling](../../crates/fs-lint/src/lib.rs)

## 2. Bound evaluation and value formatting (R1)

- Cover direct and mutual calls, calls made inside expressions, and lazy constant evaluation. The existing depth check sits in `invoke`; forcing a global enters the evaluator through a separate path. Keep lower caller-supplied limits effective and ensure a larger requested limit stays safe. Use the production entry points and the same debug and release stack checks as R2 to select the default. Preserve the independent per-site fuel budget.
- In value formatting, track boxes on the **active formatting path**. A cycle gets a finite, deterministic representation. Two references to one acyclic box must both print in full. Check nested arrays and maps, quoted strings, `Display`, `Debug` and the string conversion used by `@print`. [Value formatting](../../crates/fs-interp/src/value.rs)
- **Acceptance.** Check the value below the limit and the error at exhaustion. On the same interpreter, immediately evaluate a known-good expression and verify the module context, call depth and lazy-global state recovered. For linter evaluation, an exhausted site should produce no speculative finding, while a subsequent genuine failed typecheck should still be reported. Re-run the four std tests with the selected default. [Interpreter](../../crates/fs-interp/src/interp/mod.rs) · [Linter evaluator](../../crates/fs-analysis/src/eval.rs) · [Existing evaluation-budget tests](../../crates/fs-analysis/tests/eval_fuel.rs)

## Verification and handoff

Run the focused checks after each change. At stage close, run the following from the workspace root. The project Cargo configuration directs builds to `/opt/cargo2`. A new run directory preserves the saved v16 references. [Workspace Cargo configuration](../../.cargo/config.toml)

```bash
set -e
export FSCRIPT_BIN=/opt/cargo2/release/fscript
FS_RUNS_DIR=$(mktemp -d "$PWD/runs/hardening-XXXXXXXX")
export FS_RUNS_DIR

cargo fmt --check
cargo build --release --locked
cargo test --workspace --locked
cargo test --workspace --release --locked
python3 -m unittest discover -s tools/corpus/tests
python3 tools/onshape/check.py verify

python3 tools/corpus/measure.py candidate "$FSCRIPT_BIN"
python3 tools/corpus/measure.py candidate-map "$FSCRIPT_BIN" --import-map corpus/import-map.json
diff -qr runs/v16 "$FS_RUNS_DIR/candidate"
diff -qr runs/v16map "$FS_RUNS_DIR/candidate-map"

for suite in mutation-v6p4 mutation-v6p4map mutation-p2b; do
    args=()
    if [[ $suite == mutation-v6p4map ]]; then
        args=(--import-map corpus/import-map.json)
    fi
    python3 tools/corpus/mutate.py --relint "runs/$suite" --out "$FS_RUNS_DIR/$suite" \
        --bin "$FSCRIPT_BIN" --jobs 2 "${args[@]}"
    cmp "runs/${suite}-v16/results.json" "$FS_RUNS_DIR/$suite/results.json"
done
```

- Require all six corpus reports in each map mode and all 974 + 974 + 90 mutant records to match. Comparing the full output also checks missing reports, end spans and changed mutant fields that the tools’ summary lines can miss. For a corpus difference, use `tools/corpus/same.py` to locate changed diagnostics, then inspect the full JSON. [Corpus comparison](../../tools/corpus/same.py) · [Mutation replay](../../tools/corpus/mutate.py)
- Repeat the mapped-model RSS measurement with `/usr/bin/time -f '%M'` around one `fscript lint` process over `corpus/tmp-models`, with the mirror, import map and JSON output. Record the result alongside the two baseline measurements. Investigate a repeatable increase before closing the audit items.
- Run `cargo clippy --workspace --all-targets -- -D warnings` before and after the hardening changes. The separate workspace lint migration already produced 141 errors in `fs-syntax` on the starting tree. Resolve findings introduced by this stage and report the status of the existing migration separately.
- Close each audit item only when its boundary checks and compatibility comparisons pass. Record the limits, measured stack size, test profiles, peak RSS and run directory in the audit and work log.

## Queued work after hardening

Checks 46c and 46e already provide an offline starting point for the next diagnostic change. They cover an unexported member and a qualified enum parameter behind a resolved namespaced import. The live remainder has a different prerequisite. Case 12 with Monitor and the regeneration halves of checks 14 and 21b require a committed scratch feature inserted in Part Studio 1. The differential also attributes 16 linter-only findings to missing pinned import microversions and eight to differences from the std copy. Keep these items on the diagnostic backlog with their recorded evidence. [Grammar audit](../GRAMMAR_AUDIT.md) · [Pending runtime observations](../../tests/onshape/pending/README.md) · [Corpus differential](../../tests/onshape/differential/2a-corpus.md)
