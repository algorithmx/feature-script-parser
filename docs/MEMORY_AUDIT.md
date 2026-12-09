# Memory audit — working note

Date: 2026-12-08

## 1. Scope, method, limits

Scope: the working tree as it is on disk (uncommitted changes included), read for one purpose: code that can leak memory or grow without bound.

Read in full, in this order: (1) `crates/fs-interp/src`, all nine files, plus `crates/fs-analysis/src/eval.rs` (its only caller); (2) `crates/fs-analysis/src`, every file except `rules.rs` (skimmed for allocations in its functions; rule texts not audited); (3) `crates/fs-lint/src/lib.rs`, `crates/fscript/src/main.rs`; (4) `crates/fs-syntax/src`: lexer, parser (its in-file tests skipped), ast, visit, span, error, lib, with `print.rs` and `token.rs` skimmed for allocation and recursion only; (5) `crates/fs-syntax/examples/kernel_calls.rs`, `tests/support/std_dir.rs`; (6) `tools/`: `corpus/mutate.py`, `std_history.py`, `run_corpus.py`, `measure.py`, `corpus_all.py`, `triage*.py`, `same.py`, `show.py`, `ruleshift.py`, `paths.py`, `coverage.py`, `unpack*.py`, `gen_*.py`, and `onshape/differential.py`, `check.py`, `diff.py`, `results.py`, `priority.py`, `driver.mjs`, `page_harness.js`, `fetch_imports.mjs`.

Skim only (grep for input handling, loops, accumulators): all `crates/*/tests/*.rs` (`fs-interp/tests/language.rs` partly and `fs-syntax/tests/corpus.rs` fully read), `tools/onshape/rebuild.py`, `record.py`, `probe.py`, `tools/extract_std_index.py`, `tools/update_*.py`. Not read: `fs-linter-bundle/`, `cloud/`, and the contents of third-party directories (sizes only).

Method: static reading only. Nothing was executed: no `cargo`, no build, no test, no repo binary, no repo tool, no network, no background job. The shell served read-only inspection (`grep`, `wc`, `ls`, `find -printf`, `du`, `sed -n`, `git status/diff/log`).

Limits (what static reading cannot show):
- Sizes, counts and ratios are estimates from the code. The only measured figure is the owner's (about 155 MB per std load).
- A reference cycle is inferred from the shape of the owning pointers; it is confirmed only by the experiment proposed with it.
- Third-party sources were not read, so whether std code reaches a given interpreter path is unknown.
- Stack frame sizes, `size_of` values and allocator behaviour (does freed memory return to the OS?) are not visible in source.
- Workspace config: no `.cargo/config.toml`, no `[profile]`, no `RUST_MIN_STACK`; panics unwind, test threads get the default 2 MB stack.

Status as originally written: `needs-investigation` for every finding, `related-to-fixed` marking the family of the two items fixed on 2026-12-07. SUPERSEDED on 2026-12-08: each finding carries an **Outcome** line below, the table's status column is final, and section 8 is the round summary.

## 2. Summary table

| id | area | file:line | class | conf. | impact (estimate) | status |
|---|---|---|---|---|---|---|
| M01 | interp | `fs-interp/src/env.rs:57,172`; `interp/mod.rs:105-122` | a | high | unknown; retained per file with a typecheck site | fixed 2026-12-08 |
| M02 | interp | `fs-interp/src/env.rs:102-117`; `value.rs:96-102`; `interp/mod.rs:140-177` | a | high | ~155 MB per std-loading `Interp` dropped without release (4 tests) | fixed 2026-12-08 |
| M03 | interp | `fs-interp/src/interp/mod.rs:529-534`; `value.rs:96-102` | a | high mechanism, low reachability | one scope chain per execution | skipped (justified) |
| M04 | analysis | `fs-analysis/src/eval.rs:87-92,112-145`; `bounds.rs:180`; `fs-interp/src/interp/mod.rs:247-277` | b | high | unbounded: the linter hangs or grows until OOM on one file | fixed 2026-12-08 |
| M05 | syntax | `fs-syntax/src/lexer.rs:328-350` | b | high | about L^2/2 bytes: a 200 KB literal of `\q` pairs asks for tens of GB | fixed 2026-12-08 |
| M06 | tool | `tools/corpus/mutate.py:107-119,496-517` | b | high mechanism, size estimated | GBs: every base file's parsed AST dump kept for the run | fixed 2026-12-08 |
| M07 | analysis | `fs-analysis/src/imports.rs:81-92` | b | high | one export closure (0.5-1 MB) per resolved import file, for the process life | fixed 2026-12-08 |
| M08 | analysis | `fs-analysis/src/imports.rs:141-162`; `scope/mod.rs:475-487` | b | high mechanism, low likelihood | 8 x n x m bytes per name pair (7 GB at 30,000 characters) | fixed 2026-12-08 |
| M09 | interp | `fs-interp/src/kernel.rs:97-98,126,133` | b | high | unbounded with `@print`/unhandled calls; about 0 in the linter | fixed 2026-12-08 |
| M10 | tool | `tools/onshape/page_harness.js:31-59,223-245`; `driver.mjs:320-323,337-369` | b | high | linear in frames, REST responses, batch records; bounded per call today | skipped (justified) |
| M11 | interp+analysis | `fs-interp/src/interp/mod.rs:292-294`; `fs-analysis/src/eval.rs:45,56`; `bounds.rs:180` | c | high | 3x the module AST per file; ~155 MB peak per std evaluation | fixed 2026-12-08 (partial) |
| M12 | syntax | `fs-syntax/src/ast.rs:145-151,264-269,408`; `lexer.rs:46` | c | medium | `Expr` 144 B, `Stmt` ~496 B (hand-computed): AST ~25-35x source | fixed 2026-12-08 |
| M13 | lint+cli | `fs-lint/src/lib.rs:239-260,355-394,397-442`; `fscript/src/main.rs:216-218` | c | high | ~0.5 KB per diagnostic, twice; small on this corpus | fixed 2026-12-08 |
| M14 | tool | `tools/corpus/measure.py:45-49`; `run_corpus.py:19-27`; `coverage.py:31-40` | c | high | jobs x (child peak + 3 copies of one output in the parent) | fixed 2026-12-08 (partial) |
| M15 | analysis | `fs-analysis/src/stdgraph.rs:112-124`; `fs-lint/src/lib.rs:104-145` | c | high | a few MB per std copy under the linted paths (two here) | skipped (justified) |
| M16 | example | `fs-syntax/examples/kernel_calls.rs:25` | c | high | AST size x depth, transient | fixed 2026-12-08 |
| R1 | interp | `fs-interp/src/interp/mod.rs` (`DEFAULT_MAX_CALL_DEPTH`, `DEFAULT_STACK_BUDGET`, `Interp::entered`); `value.rs` (`write_value`) | 7 | high (measured) | crash (stack), not a leak | fixed 2026-12-08 |
| R2 | syntax | `fs-syntax/src/parser.rs` (`MAX_TREE_DEPTH`, `H`, `descend!`) | 7 | high (measured) | crash (stack), not a leak | fixed 2026-12-08 |
| R3 | interp | `fs-interp/src/value.rs`: the derived `Drop` and `PartialEq` of `Value`, and `write_value`, on a value made deep by a loop | 7 | high (reproduced) | crash (stack), not a leak | fixed 2026-12-08 (the *Deep values* section of `REVIEW.md`) |

## 3. Findings

### M01 — `overload_cache` survives `release_modules` and keeps module environments alive (class a)

**Outcome (2026-12-08): FIXED.** `ModuleEnv::clear_overload_cache` (try_borrow_mut, Drop-safe) and `release_modules` calls it for every module. Guardian: `release_modules_clears_cached_self_overloads` (fails pre-fix). The gap in the 2026-12-07 fix is closed.

Location: `crates/fs-interp/src/env.rs:57` (field), `:154-174` (`collect_overloads`), `interp/mod.rs:105-122` (`release_modules`). Populated on every named call or function reference: `interp/expr.rs:176,220,317,425`, `interp/mod.rs:566`.
```rust
overload_cache: RefCell<HashMap<String, (u64, Overloads)>>,                 // env.rs:57; Overloads = Rc<Vec<Rc<Overload>>>
pub struct Overload { pub sig: Rc<FunctionSig>, pub env: Rc<Env>, pub module: Rc<ModuleEnv>, .. }   // value.rs:96-102
```
Mechanism: each `Overload` owns a strong `Rc<ModuleEnv>` and a strong `Rc<Env>` that owns the same `Rc`. The cache owns `Rc<Overload>` and lives inside the `ModuleEnv` (`env.rs:172`). `release_modules` clears `imports`, `reexports`, `globals` and `ast` only; the cache is private to `env.rs`, out of the fix's reach. Cycle: `ModuleEnv -> overload_cache -> Overload -> ModuleEnv`, closed as soon as a cached overload is declared in that module (a module calling its own function or operator by name) or in a module whose cache points back.
Trigger: the linter, on every file with a typecheck site: `check_typechecks` evaluates `{pred}(value)` (`eval.rs:132-134`) -> `eval_call` -> `overloads()`, and again inside the predicate for each function it calls. Retained: hollow `ModuleEnv`s plus every cached overload's `sig`, a private deep AST clone (params, precondition, body).
Impact: unknown; from kilobytes to a large share of the std function bodies per file, times the files linted in one process.
Confidence: high for the mechanism (three facts read directly). Whether std typecheck predicates call same-module helpers by name was not checked (third-party code). The regression test `release_modules_frees_an_import_cycle` (`fs-interp/tests/language.rs:264-276`) uses constant-only modules and calls nothing, so its cache stays empty.
Investigate: that test's shape with `"export function f(n) { return n; } export function g(n) { return f(n) + 1; }"` and `eval_in("g(1)")` before the `Rc::downgrade`; the final assertion is expected to fail. Then lint N copies of a file with an `as Length` site in one process under `ulimit -v` and compare RSS per file.
Fix direction: clear `overload_cache` in `release_modules`, through a method added to `ModuleEnv` in `env.rs`.

### M02 — a module owns itself through its own functions; an `Interp` dropped without `release_modules` leaks (class a)

**Outcome (2026-12-08): FIXED.** `impl Drop for Interp` calls `release_modules()` (idempotent); every `Interp` user — tests, example, `fscript eval`, embedders — is leak-free now. Guardian: `dropping_interp_releases_its_modules`. `Evaluator::drop` in fs-analysis is redundant but harmless (left for a later cleanup).

Location: `crates/fs-interp/src/env.rs:102-117` (`declare_overload`), `:45-58`; `interp/mod.rs:140-177`; `Interp` has no `Drop`.
```rust
globals.insert(name.to_string(), Slot { value: Value::Function(func), .. });   // env.rs:113: func -> Overload -> Rc<ModuleEnv>
```
Mechanism: `M.globals[name] -> Value::Function -> Overload.module -> M`; strong count 2 from the first declared function. No import is needed.
Trigger: dropping an `Interp` without `release_modules()`: `crates/fs-interp/tests/std_library.rs:14,40,85,98` (four tests, each loading `geometry.fs`), `tests/language.rs:6-28` (one interpreter per `eval`/`eval_err` call; tiny modules), the doc example (`src/lib.rs:12-14`), `fscript eval`/`std-check` (harmless: the process exits), any embedder. Reloading a path (`load_parsed` twice, `mod.rs:145`) abandons a module that leaks the same way.
Impact: bounded here (four std loads in one test binary, about 155 MB each); unbounded for an embedder that creates one interpreter per script.
Confidence: high: the cycle is read directly, and the 155 MB is the owner's measurement of the same cycle through imports.
Investigate: an `Rc::downgrade` test with one function-declaring module and no import; `weak.upgrade()` is expected to stay `Some` after `drop(i)`. Fix direction: `impl Drop for Interp` calling an idempotent `release_modules`, which makes `Evaluator::drop` a redundancy.

### M03 — closure <-> environment cycle (class a)

**Outcome (2026-12-08): SKIPPED (justified).** All three fix routes were worked through and rejected: free-variable capture snapshots break by-reference closure semantics (`Env::assign` mutates the defining scope's slot in place) and cannot see the recursion's forward self-reference; a weak parent link does not break the direct `Env -> Function -> Env` shape (only rarer ancestor storage) at a wide blast radius; drop-time breaking cannot run on a true Rc cycle. The M04 fuel bounds data growth; the linter leaks at most a few unreachable block envs on files whose evaluated code self-stores closures (reachability rated low). Real fix = env-model redesign; revisit then.

Location: `crates/fs-interp/src/interp/mod.rs:529-534` (`make_closure`), `interp/expr.rs:122-136`, `env.rs:206-219`, `value.rs:96-102`.
```rust
.. Overload { sig, env: env.clone(), module: env.module.clone(), kind } ..   // mod.rs:532: strong capture of the defining scope
```
Mechanism: a closure owns its defining `Env`. Stored in that scope or an ancestor (directly, or in a box, array or map) it closes `Env.vars -> Function -> Overload.env -> Env`, and the whole parent chain is retained. `release_modules` does not touch it. Each leaked `Env` holds an `Rc<ModuleEnv>`, so it also keeps M01's cache alive.
Trigger: each execution of a self-referring local function, `var fact = function (n) { .. fact(n - 1) .. };`. In this repository only through code the linter runs (std typecheck code, not read) or through M04.
Impact: per execution, every variable of every enclosing frame; unbounded with calls in a long-lived embedder; 0 or a little per file for the linter.
Confidence: high for the mechanism, low that the linter's path meets it.
Investigate: `Rc::strong_count(&module_env)` after `release_modules()` and dropping all handles, once with and once without a typecheck evaluation; a difference means an `Env` outlived the interpreter. Fix direction: closures should not strongly own a scope that can contain them (a private capture `Env`, or a `Weak` parent).

### M04 — the linter executes user code with no step or allocation limit (class b)

**Outcome (2026-12-08): FIXED.** `Interp.fuel: Option<u64>` (default `None` — embedders unaffected), `burn()` on every invocation and loop iteration; the linter's `Evaluator` sets `EVAL_STEP_LIMIT` = 1M steps per evaluation site (fresh budget per `eval_src`). `MAX_ALLOC_ELEMENTS` = 1M caps `@range`/`@resize`/`@repeatString`/`@matrixIdentity`. Exhaustion/caps surface as runtime errors the linter reads as "not evaluable" — no diagnostic, no hang. Guardians: `loop_in_forced_constant_is_refused`, `oversized_builtin_allocation_is_refused`. **Caps completed in the close-up review (same day):** `@repeatString` was capped by repeat count only (its result is `n × len(s)` BYTES) and `@concatenateArrays`/`@mergeMaps` had no element cap at all, so a doubling loop could still drive an allocation failure; all three are now capped (`MAX_ALLOC_BYTES` = 64 MiB for `@repeatString`, `MAX_ALLOC_ELEMENTS` for the other two), with guardians `repeat_string_is_capped_by_bytes` and `concatenate_arrays_is_capped_by_elements` (both fail pre-fix in ~0.3 s, no OOM). Sub-item M04b (a module function with the exact name of a std typecheck predicate shadows it, now fuel-bounded) remains a documented known limitation; a clean fix would invoke the predicate resolved from the declaring std module's environment.

Location: `crates/fs-analysis/src/eval.rs:87-92` (`number`), `:95-109` (`contains_call`), `:112-145` (`check_typechecks`), `:44-70`; `bounds.rs:180,379,395`; `lib.rs:142`; `crates/fs-interp/src/interp/mod.rs:247-277` (`force_global`).
```rust
if contains_call(e) { return None; }               // eval.rs:88: a syntactic check of the site expression only
```
Mechanism: the guard rejects `Call`, `Pipe`, `Function` and `Lambda` nodes in the site expression. It does not see what evaluation reaches:
- an identifier naming a module constant: `force_global` evaluates its whole initializer, calls and loops included;
- a module-level function named like the std typecheck predicate: own overloads come first (`env.rs:163-166`) and ties go to the earliest (`mod.rs:369`), so with an equally typed signature `{pred}(value)` runs the user's function;
- `a + b` on tagged values: the module's own operator (`expr.rs:425`); a nested `x as UserType`: the user's typecheck predicate (`mod.rs:494-510`).
`Interp` bounds recursion only (`max_call_depth`); loops and the size-taking intrinsics (`@range`, `@resize`, `@repeatString`) have no limit. The comment "we never run user code with loops" (`eval.rs:95`) states the intent; the guard does not enforce it.
Trigger: a linted file whose constant, operator, typecheck or same-named function loops or allocates, reached from a bound-spec range (no `--std` needed: `bounds::check` runs for every file) or from an `as T` value expression.
Impact: the linter hangs or grows until the OOM killer; one file is enough. Matters for a corpus run, a language server, a server linting untrusted files.
Confidence: high (each hop read); not reproduced.
Investigate: `const T = f(); function f() { var n = 0; while (n < 3e9) { n += 1; } return 1; }` and a bound spec using `T` (`{ (meter): [0, T, 1] }` as `isLength(definition.x, ..)` in a dialog-feature precondition, or `as LengthBoundSpec` at top level), linted under `timeout 20` and `ulimit -v`; then with a loop that grows an array through `@concatenateArrays`.
Fix direction: a fuel budget or deadline checked in the interpreter's loops and `invoke`, or refusing to force constants whose initializer contains a call.

### M05 — one diagnostic per undocumented string escape, each embedding the whole literal (class b)

**Outcome (2026-12-08): FIXED.** Lexer diagnostics capped at 500 (parser semantics mirrored: lexing continues to `Eof`); bad-escape messages embed the first 64 chars + `…` for literals over 256 bytes, small literals byte-identical to Onshape's wording (conformance pin and 7-byte fixture pass unchanged). Guardian: `bad_escape_storm_is_capped_and_excerpted` (fails pre-fix in 0.1 s, no hang).

Location: `crates/fs-syntax/src/lexer.rs:328-350` (`flush_bad_escapes`), called at `:418`; escape sites `:375,385,404`. Amplified by `crates/fs-lint/src/lib.rs:279-283` and `fscript/src/main.rs:216`.
```rust
let lit = self.src[start..self.pos].to_string();                     // lexer.rs:339: the whole literal
.. format!("String '{lit}' (\\u{first:04x}) is not a valid token")   // lexer.rs:347: once per bad escape
```
Mechanism: a string literal of L bytes with K undocumented escapes yields K diagnostics of about L bytes each: K x L. The lexer's `diags` has no cap (the parser's has, 500). The rule is an error on by default (`rules.rs:182`), so every message is kept, cloned into the report and rendered into the output.
Trigger: any long string with many single backslashes: embedded JSON or regex text with `\/`, `\d`, `\s`; or a literal of `\q` pairs (K = L/2, cost about L^2/2).
Impact: a 200 KB literal is of the order of 20 GB, times 2-3 copies; one file of a few hundred KB exhausts memory.
Confidence: high (arithmetic on read lines).
Investigate: lint a generated file holding one 40 KB string of `\q` pairs under `ulimit -v 2000000` (expect an allocation failure), then 20 KB (expect about a quarter of the use). Fix direction: one capped diagnostic per literal with a short excerpt, and a cap on lexer diagnostics as in the parser.

### M06 — `mutate.py` still keeps every base file's AST dump, sources and base diagnostics for the whole run (class b)

**Outcome (2026-12-08): FIXED.** Contexts drop `b`/`m`/`ast` after site sampling (source re-read lazily per mutant); `build_std_knowledge` folds each std dump to arity/enum tables inside the pool. Outputs byte-identical, pinned by an embedded golden. Guardians: `test_contexts_drop_ast_and_source_copies_after_planning`, `test_std_knowledge_folds_dumps_inside_the_pool`, `test_mutate_end_to_end_matches_golden` (regression). Contexts are still heavy during the (short) planning phase — accepted, see the agent's follow-up.

Location: `tools/corpus/mutate.py:510-517` (`ctxs`), `:496-501` (`base_info`), `:107-119` (`build_std_knowledge`), `:41-42,59-66` (`sh`, `dump`).
```python
with ThreadPoolExecutor(A.jobs) as ex: asts = list(ex.map(dump, files))     # mutate.py:110: every std module's parsed dump at once
ctxs[p] = dict(b=b, m=m, ast=ast, base=d, ..)                              # mutate.py:516: kept until the run ends
```
Mechanism: the fix (`sample_sites`, `:129-143`) bounds the mutants. Still kept for the whole run: the context of every clean base file, holding the parsed JSON dump of its AST, two copies of its source (`b`, masked `m`) and its base diagnostics. `build_std_knowledge` holds all std dumps at once to extract two small tables. `dump()` has one output in memory three ways at peak (child output bytes, decoded text, parsed objects); each of the `--jobs` (default 8) linter children carries the per-file peak of M11 and M12.
Trigger: any run. The default base is the std copy (29 MB of source); the models directories hold 74 MB (`corpus/`) and 118 MB (`corpus-v4`).
Impact: by estimate 50-150 bytes of Python heap per byte of source for the dumps, so of the order of gigabytes for the std base and 10 GB or more for `corpus-v4`. Far below the fixed 60 GB, but enough to matter on this machine.
Confidence: high that everything is kept (read directly); the bytes per source byte are an estimate.
Investigate: `mutate.py --out <dir> --classes delete-semicolon --cap 1 --jobs 1` under `/usr/bin/time -v` on the std base, with a temporary `resource.getrusage().ru_maxrss` print after line 517 (separates this cost from the linter children); compare with a 50-file slice. Fix direction: reduce each file to the site data the generators need and drop `ast`, `b`, `m` right after sampling; fold each std dump to its arities inside the `ex.map` loop.

### M07 — `Resolver::exports` cache: one entry per resolved import file, never evicted or invalidated (class b)

**Outcome (2026-12-08): FIXED.** The process-wide `static CACHE` is gone; `Resolver` carries a per-instance `cache: &RefCell<HashMap<...>>` threaded through `collect`'s sub-resolvers, created per `analyze()` — bounded, and edits to import targets are seen on the next run. `stdgraph.rs`'s separate std cache untouched. Guardians: `analyze_rereads_an_import_target_edited_between_runs`, `resolver_export_cache_is_per_instance` (both fail pre-fix).

Location: `crates/fs-analysis/src/imports.rs:81-92` (built at `:94-137`).
```rust
static CACHE: OnceLock<Mutex<HashMap<PathBuf, Arc<Exports>>>> = OnceLock::new();   // imports.rs:84
if let Some(e) = CACHE.get_or_init(Default::default).lock().unwrap().get(&key) { return Some(e.clone()); }   // imports.rs:85-87
```
Mechanism: key = canonical path of a resolved import target. Value = its export closure (own symbols as fresh `Arc<SymInfo>`, plus every `export import`, std modules included). Nothing is removed; the key ignores the import map and directory that resolved the transitive imports; an edit is never noticed.
Trigger: each resolved non-std import. A CLI run keeps what it resolved; a language server, a corpus run in one process or a test binary keeps one entry per import target ever seen. A target that re-exports `geometry.fs` costs a full std closure (thousands of `String` keys and `Vec`s).
Impact: unbounded with distinct import targets; stale after an edit. About 0.5-1 MB per such entry (estimate).
Confidence: high for the mechanism and the missing invalidation; the size is estimated.
Investigate: the two tests at `crates/fs-lint/tests/policies.rs:134-159` already resolve a temporary `<eid>.fs`; a temporary print of the map's length after them shows it never shrinks. For the size: resolve a few hundred mapped targets and compare RSS. Fix direction: hang the cache on the `ImportMap` (dropped with the run), or key it by path and modification time under a bound.

### M08 — `edit_distance` allocates a full (n+1) x (m+1) matrix; the candidates include the linted file's own names (class b)

**Outcome (2026-12-08): FIXED.** `edit_distance` uses three rolling rows (OSA needs row i-2) with the shorter string in the column role — bit-identical distances, memory O(min(n,m)); `near_miss` returns no hint above 256-char names/candidates. Guardians: `no_near_miss_hint_for_long_identifiers`, `near_miss_cut_off_beyond_256_chars` (fail pre-fix), `edit_distance_matches_the_full_matrix_reference`, `short_name_near_miss_hints_unchanged` (regressions).

Location: `crates/fs-analysis/src/imports.rs:141-162`, `:167-182` (`near_miss`), `:189-192` (`deliberate_variant`); candidate lists at `scope/mod.rs:475-487`, `feature.rs:399-401`.
```rust
let mut d = vec![vec![0usize; m + 1]; n + 1];   // imports.rs:145
```
Mechanism: 8 x (n+1) x (m+1) bytes for a name of n characters against a candidate of m. `near_miss` skips a candidate only if its length differs by more than 2 (1 below 7 characters), it is a prefix or suffix of the name, or it lowercases to the same text. Candidates are the file's own globals and in-scope locals beside std names; identifier length is unbounded in lexer and parser.
Trigger: an unknown identifier of L characters next to a declared one of L-2..L+2 unrelated characters. 10,000 -> 800 MB for that pair; 30,000 -> 7.2 GB.
Impact: quadratic in identifier length; normal code is unaffected. Confidence: high for the mechanism; likelihood in the corpus unknown.
Investigate: lint a fixture with two 20,000-character identifiers (one declared, one referenced with a character changed) under `ulimit -v 2000000`. Fix direction: two rolling rows (memory O(min(n, m))) and a length above which no hint is computed.

### M09 — `StubKernel` accumulators (class b)

**Outcome (2026-12-08): FIXED.** `StubKernel` keeps at most `MAX_RECORDED_CALLS` = 1024 calls (still answers `NotHandled` past it) and `MAX_OUTPUT_BYTES` = 64 KiB of `@print` output (char-boundary truncation); both constants re-exported and documented. Within the caps recording is byte-identical. Guardians: `stub_kernel_output_is_capped`, `stub_kernel_calls_are_capped` (fail pre-fix).

Location: `crates/fs-interp/src/kernel.rs:97-98,126,133`.
```rust
pub calls: RefCell<Vec<RecordedCall>>,   pub output: RefCell<String>,   // kernel.rs:97-98
```
Mechanism: one record (name plus cloned argument values) per unhandled builtin, and the text of every `@print`, for the kernel's life; never trimmed.
Trigger: every `Interp::new(Box::new(StubKernel::new()), ..)`: `Interp::with_std_dir`, the linter's `Evaluator` (`eval.rs:48,67`), all tests. A loop that prints or calls an unimplemented builtin grows the buffer without bound.
Impact: unbounded for an embedder that keeps a stub kernel; for the linter bounded by one typecheck evaluation and freed with the `Evaluator`. Confidence: high.
Investigate: only if a stub kernel is kept across runs: `@print("x")` in a loop, then read RSS. Fix direction: make recording opt-in or cap both buffers.

### M10 — Onshape harness: page-side arrays and record files grow with the session (class b)

**Outcome (2026-12-08): SKIPPED (justified).** Bounded as used: `install()` resets the page-side state wholesale on every call and every batch stops at its `perCall`. A record ring buffer would shift the absolute array offsets that `H.poll` uses to detect the compile-completion signal — silently corrupting the harness's core mechanism — and page JS driving a live session has no test infrastructure, so the change would be untested. Redesign sketched for a future long-lived session mode: `{count, records: ring}` with absolute sequence numbers, a driver-side `restRelease`, append-only capture files — landed together with a recorded check run.

Location: `tools/onshape/page_harness.js:31-59` (`H.ws`), `:223-245` (`H.rest`); `tools/onshape/driver.mjs:47-48` (`install`, forced), `:320-323` (`saveJson`), `:147-168`, `:337-369` (batches); `fetch_imports.mjs:25-68`.
```js
window.__fsh.ws.out.push({ t: performance.now(), size: .., head });   // page_harness.js:53: head = first 700 chars of each outgoing frame
R.text = await r.text();                                               // page_harness.js:237: kept in H.rest[id], never deleted
```
Mechanism: in the page, one record per WebSocket frame sent or received for the life of the harness instance, and the full text of every REST response under its id. In Node, `batch`, `observeBatch` and `fetchImports` keep all records in memory (observe and fetch records contain whole studio sources) and rewrite the whole file after every item (quadratic time; one full JSON string alive).
Trigger: a long call or session. The driver resets the page-side state at every `install()` and the batches stop at `perCall` (8, 6, 14), so today the growth is bounded per call; a script that calls `run()`/`rest()` many times without reinstalling, or raises `perCall`, grows linearly.
Impact: small as used (a few MB per call); unbounded without the resets. Confidence: high for the mechanism; the practical bound rests on the driver's calling pattern.
Investigate: in one session without `install()`, call `run()` 200 times and read `window.__fsh.ws.out.length` and `Object.keys(window.__fsh.rest).length` every 50 calls. Fix direction: frame counts plus a ring buffer of the last N records; delete `H.rest[id]` once read; append records to the file instead of rewriting it.

### M11 — AST copies: about 3x the module AST per linted file, ~155 MB peak per std evaluation (class c)

**Outcome (2026-12-08): FIXED (partial, as scoped).** `bounds.rs` builds `Evaluator::local` lazily on the first numeric evaluation; files without numeric bounds never clone the module AST. The `Rc<FunctionSig>` sharing and closure-capture avoidance were deliberately not attempted (risk > reward) — follow-ups.

Location: `crates/fs-interp/src/interp/mod.rs:292-294` (`sig.clone()` per overload, body included), `:169-176`, `:220-225` with `env.rs:81-86`, `interp/expr.rs:122-136` (closure body re-cloned per evaluation); `crates/fs-analysis/src/eval.rs:45,56`, `bounds.rs:180`, `model.rs:131-142,169-200`.
```rust
Rc::new(Overload { sig: Rc::new(sig.clone()), .. })   // mod.rs:293
```
Mechanism: a loaded module holds its function bodies and constant initializers twice (module AST, and `Overload.sig` / `LazyGlobal.init`). The linter deep-clones the linted module's AST before loading it, and `bounds::check` builds `Evaluator::local` for every file before knowing whether a number will be evaluated. `ModuleModel` copies every visible std name into `std_scope` and all exported names into `export_closure`, one `String` each.
Trigger: every `lint`. With `--std`, each file with a typecheck site reads, parses and declares the whole std library.
Impact: peak, not growth: about 3x the file's AST (most for data-heavy constants, multiplied by M12); about 155 MB per concurrently running std evaluation (test threads run in parallel).
Confidence: high for the duplication; 155 MB is the owner's figure.
Investigate: `/usr/bin/time -v fscript lint` on one file with a typecheck site, with and without `--std`; then the test suite with `--test-threads=1`. Fix direction: share `Rc<FunctionSig>` with the module AST; create `Evaluator::local` on the first `number()` call.

### M12 — every expression node is 144 bytes, every statement about 496 (class c)

**Outcome (2026-12-08): FIXED.** Boxed the large payloads: `ExprKind::Function(Box<FunctionSig>)`, boxed `VarDecl` in Var/Const, boxed `If`/`For`/`ForIn`/`While` conditions and `Try`'s catch clause. Measured: `Expr` 136 -> 80 B, `Stmt` 528 -> 128 B (this note's hand-computed 144/~496 were close). Serde JSON shape unchanged (Box is transparent); public AST API changed shape accordingly. Guardian: `expr_and_stmt_nodes_shrank` (fails pre-fix).

Location: `crates/fs-syntax/src/ast.rs:145-151` (`FunctionSig`), `:408` (`Function(FunctionSig)`, unboxed; `large_enum_variant` allowed at `:23`), `:263-270` (`StmtKind::For`); `lexer.rs:46`.
```rust
Function(FunctionSig),                                                        // ast.rs:408: a 128-byte variant fixes the enum's size
For { init: Option<ForInit>, cond: Option<Expr>, step: Option<Expr>, body: Box<Stmt> },   // ast.rs:264-269; three in-place payloads
```
Mechanism (sizes computed by hand for a 64-bit target; `size_of` not run): `ExprKind` takes the size of its largest variant, so `Expr` is 144 bytes for `Number`, `Bool` and `Ident` alike; `MapEntry` 296. `StmtKind::For` holds three in-place payloads of 144/152 bytes, so `Stmt` is about 496. An array of number triples costs about 576 bytes per point for about 16 bytes of source. The lexer pre-sizes its token vector at `src.len() / 4` slots of 40 bytes (`lexer.rs:46`), 10x the source, for the parse's duration.
Trigger: every parse. Impact: a large constant factor on every file's peak (AST roughly 25-35x the source for data files), multiplied by M11's copies; no growth over time.
Confidence: medium-high: simple layout arithmetic, not measured.
Investigate: a temporary print of `size_of::<ExprKind>()` and `size_of::<Stmt>()`; `/usr/bin/time -v fscript check` on a synthetic 1 MB array literal, for bytes of RSS per byte of source. Fix direction: box the few large variants (`ExprKind::Function(Box<FunctionSig>)`, the `For`/`If` payloads).

### M13 — the lint driver holds every diagnostic of the run, then renders a second copy (class c)

**Outcome (2026-12-08): FIXED.** `rule`/`category`/`basis`/`doc` are `&'static str` — four heap allocations per diagnostic eliminated, `Diagnostic` 176 -> 144 B. `Serialize`/JSON output byte-identical (pinned); `Deserialize` dropped from `Report`/`Diagnostic` (no in-repo caller). Guardians: `diagnostic_constant_fields_are_borrowed`, `diagnostic_struct_shrunk`, `lint_json_output_is_unchanged`. The rendered-output second copy is inherent to producing output and was correctly left alone.

Location: `crates/fs-lint/src/lib.rs:191-209` (`Diagnostic`), `:239-260` (`make`), `:355-394` (`lint_files`), `:397-442` (`render_text`); `crates/fscript/src/main.rs:216-218`.
```rust
diagnostics.extend(d);                                    // lib.rs:384: every file, for the whole run
if let Some(src) = sources(&d.file) {                     // lib.rs:401: the source is re-read per diagnostic (main.rs:218)
```
Mechanism: `lint_files` returns one `Report` owning every diagnostic; each owns six `String`s, four of them copies of constant or per-file text. The output step builds a second complete copy (pretty JSON string, or text).
Trigger: any lint with many diagnostics. Impact: about 0.5 KB per diagnostic, twice. Small on this corpus (the recorded whole-corpus reports are 0.9-2.7 MB of JSON); grows with the diagnostic count. Confidence: high; the size per diagnostic is estimated.
Investigate: `fscript lint <dir> --format json > /dev/null` under `/usr/bin/time -v`, peak RSS against the diagnostic count. Fix direction: stream diagnostics per file and keep the constant fields as `&'static str`.

### M14 — corpus tools: whole outputs in three copies, parallel children (class c)

**Outcome (2026-12-08): FIXED (partial).** `run_corpus.py` and `coverage.py` take `--jobs` (default 2, down from a hardcoded 8); `measure.py` verified strictly sequential (one child at a time, reports reduced to counters) — left untouched with justification. Guardians: `test_coverage_pool_respects_jobs`, `test_run_corpus_pool_respects_jobs`.

Location: `tools/corpus/measure.py:45-49`, `corpus_all.py:7-8` (one child lints the whole corpus); `run_corpus.py:19-27`; `coverage.py:31-40`; `mutate.py:41-52`.
```python
r = subprocess.run([BIN, 'lint', d, '--format', 'json'] + args, capture_output=True, text=True); j = json.loads(r.stdout)   # measure.py:46-47
```
Mechanism: the child holds all diagnostics twice (M13) and prints the JSON; the parent then holds that output as bytes, as decoded text and as parsed objects. `run_corpus.py` keeps every file's parsed report and runs 8 lint pairs at once. `coverage.py` runs 8 AST dumps at once: each child builds the AST and its JSON string, each parent slot holds the output three ways.
Trigger: a whole-corpus run, or 8 large files meeting in one pool. Impact: jobs x (child peak + 3 copies of one output). Whole-corpus reports are a few MB here, so the dumps of large files dominate (a 3.4 MB model: of the order of 2 GB per thread, estimate). Confidence: high for the copies; sizes estimated.
Investigate: `coverage.py` on a directory holding one large model under `/usr/bin/time -v`, then again with its pool size temporarily set to 1. Fix direction: make the pool size an option and keep it small for big inputs; count from a file instead of `json.loads` of whole outputs where only a count is needed.

### M15 — one `StdGraph` per std copy under the linted paths, for the process life (class c)

**Outcome (2026-12-08): SKIPPED (justified).** Bound confirmed by reading: a graph is built only for a directory passing `is_std_dir`, exactly once per canonical path per process; the count is independent of the number of linted files and bounded by std-copy directories physically present — disk content, not run-time growth. Observation left alone: `detect_std_dir` builds a full export graph per candidate just to compare versions (one-shot, cached — a small optimization, not a leak).

Location: `crates/fs-analysis/src/stdgraph.rs:112-124`; callers `crates/fs-lint/src/lib.rs:90-92`, `:104-145` (`detect_std_dir`), `:376`.
```rust
let best = c.iter().enumerate().max_by_key(|(i, d)| (std_version(d), std::cmp::Reverse(*i)))..;   // lib.rs:136: a graph per candidate
```
Mechanism: key = canonical std directory; value = the parsed export graph of every `.fs` file in it, its field facts and a cache of export closures. Nothing is evicted; `None` is cached for a directory that is no std copy. `detect_std_dir` picks a copy per linted file by walking its ancestors, and builds a graph for every candidate when an ancestor has several.
Trigger: linting files beside different std copies. This tree has two (`onshape-std-library-mirror/`, `corpus/std-3132-snapshot/`), so `fscript lint .` keeps both.
Impact: a few MB per copy (estimate); bounded by the number of copies. Confidence: high for the mechanism; the size is estimated.
Investigate: lint one file beside each copy in one run under `/usr/bin/time -v`; compare with an explicit `--std`. Fix direction: none needed while copies are few; reading module headers only would spare the losing candidates.

### M16 — the `kernel_calls` example deep-clones every subtree it visits (class c)

**Outcome (2026-12-08): FIXED.** The example calls `desugar_pipe` only for `ExprKind::Pipe` (Cow borrowed/owned); non-pipe subtrees are visited by reference, eliminating the AST-size x depth cloning. A guardian test is not meaningful for an example binary (justified); the change is a strict no-op for non-pipe expressions.

Location: `crates/fs-syntax/examples/kernel_calls.rs:23-38`; `ast.rs:538-548`.
```rust
let e = e.desugar_pipe();      // kernel_calls.rs:25: ast.rs:547 returns `self.clone()` for any expression that is not a pipe
```
Mechanism: at nesting depth d, d clones of subtrees are alive at once (the clone lives for the whole subtree walk); total allocation is the AST size times its average depth.
Trigger: running the example; worst on a large data file (M12). Impact: transient, low (an example). Confidence: high.
Investigate: peak RSS of the example against `fscript check` on the same large file. Fix direction: call `desugar_pipe` only for `ExprKind::Pipe`.

### Unbounded recursion (class 7: crash, not leak)

R1 — as found: `max_call_depth = 2000` interpreted calls, each about nine nested Rust frames (`invoke -> run_body -> exec_block -> exec -> eval -> eval_inner -> eval_call -> call_overloads -> invoke`), so on a 2 MB test-thread stack the guard could not be reached; and `Display` of a box recursed through `b.borrow()` without ending on a box that contains itself. Measured in the pass that fixed it, on a debug build with the frames as they were: 17-55 KiB of stack per level of recursion (a call at the leaf of an expression 24-26, inside a loop 38-40, five operators deep 55), so the limit of 2000 stood for 34-110 MiB of stack. **Outcome (2026-12-08: FIXED, the same day.)** Two independent bounds, both measured on a thread of the documented 2 MiB stack in debug and release builds (`fs-interp/tests/limits.rs`, boundary checks in child processes):
- *Depth*: `DEFAULT_MAX_CALL_DEPTH` = 64, counting calls and top-level constants being forced together (a chain of constants nests like a recursive function; forcing one is checked in `force_global`). The standard library loads, and its constants and functions evaluate, within 6 (`fscript std-check` and the four std tests fail at 5 and pass from 6). A lower value set by an embedder takes effect as it is; the error names it: ``call depth exceeded (64) calling `f```.
- *Native stack*: a probe in `eval`, `exec_block` and `force_global` stops an evaluation that has used more than `DEFAULT_STACK_BUDGET` = 1,572,864 bytes (three quarters of 2 MiB) below its outermost entry point, with `evaluation stopped: it would overflow the stack`. It is what keeps a *raised* depth safe: with the limit taken off, every kind of recursion ends with that error on the documented stack instead of a crash. `Interp::set_stack_budget` matches it to a larger thread (with a 24 MiB budget on a 32 MiB thread, 1,000 direct calls evaluate: 11.1 MiB in debug, 2.6 MiB in release).
- *Frames*: what one level costs after the restructure (one call site per dispatch in `expr.rs` and `stmt.rs`, a function per kind, a pipe evaluated without cloning its tree) — per level in KiB, debug / release, and at the default depth in KiB, debug / release: direct call 11.6 / 2.8 (724 / 173); tail call 9.8 / 2.2 (612 / 137); a call five operators deep 21.1 / 6.2 (1319 / 388, the deepest); call as argument of calls 12.3 / 3.0 (770 / 189); mutual 9.8 / 2.2 (612 / 137); through a lambda 10.2 / 2.4 (648 / 149); through a pipe 12.2 / 2.6 (762 / 165); inside a loop 17.8 / 4.6 (1110 / 286); inside `if` 12.2 / 2.8 (763 / 176); inside `try` 13.2 / 3.4 (823 / 210); through an operator overload 14.3 / 2.3 (896 / 145); through a typecheck predicate 12.2 / 2.7 (771 / 171); a constant chain 7.8 / 1.6 (487 / 103); constants through calls 8.1 / 1.7 (504 / 108). 64 is the largest power of two whose deepest single-mechanism probe stays inside the budget in a debug build (1319 of 1536 KiB); combinations of heavy shapes (a loop inside `try` around a deep call) reach the probe instead of the depth in debug, which is an error of the same kind. With these frames the old limit of 2000 would still have stood for 19-42 MiB in debug.
- *Catchable*: the depth error is a runtime fault, so a `catch` sees it once, at the depth where it happened, and the levels above finish (the tests pin the value a recursion inside `try` comes to).
- *State*: every public entry point (`eval_in`, `call`, `force_all_globals`, the `Host` methods) runs through `Interp::entered`, which leaves nothing in progress when the evaluation returns, fails, or unwinds: no call on the stack, no constant being forced (their flags are reset, so they are evaluated again on use), no module current. A kernel builtin that panics no longer takes the kernel with it either. This answers open question 4: the linter's `catch_unwind` gets an interpreter that is ready for the next site.
- *Values*: `Display` and `Debug` follow a box once per path of writing. A box that contains itself, directly or through other boxes and containers, prints `box(...)` where it is reached the second time; a box that is merely shared prints in full each time, inside a cycle or not. The text of 18 ordinary values (arrays, maps, quoted and escaped strings, tagged values, enums, nested and shared boxes) is byte-identical to the previous implementation (`fs-interp/tests/cyclic_values.rs`, taken from a build of that implementation); a tagged string inside a container had lost its quotes in a first rewrite and was restored. `@print`, `to_fs_string` and an error that quotes the value (`uncaught throw: box(box(...))`) go through the same code.
- *Linter*: `check_typechecks` reports only `Ok(Value::Bool(false))`, so a site that stops at either bound yields no speculative finding, as one that runs out of fuel does, and a later site that genuinely fails its typecheck is still reported (`fs-analysis/tests/eval_limits.rs`: a module function that shadows a std typecheck predicate and recurses; a chain of 201 constants). The per-site fuel budget is untouched (`eval_fuel.rs`). On the corpus the limit changes nothing: the corpus lint and all three recorded mutation suites replay byte-identical with the call depth set to 0, so no recorded finding depends on an evaluation that recurses.
R2 — as found: one bracket level cost seven recursive frames (`expr -> assignment -> ternary -> binary -> unary -> postfix -> primary`), a nested block or lambda about twelve; no depth counter. Left-deep chains (`a + b + c + ...`) parse without recursion but are deep trees for the visitor, the scope walk, `print.rs`, the derived `Debug` and the derived `Drop`. **Outcome (2026-12-08: FIXED, the same day.)** The parser now carries a height with every node it builds (`H<T>`) and refuses a tree deeper than `MAX_TREE_DEPTH` = 128 levels of `Expr` + `Stmt` + `Block` on its longest path, with a spanned syntax error that names the limit (`nesting exceeds the implementation limit of 128 levels`). Descent itself is counted at every recursive step, unbraced statements, unary and assignment chains and lambda bodies included, and a guard stops it 8 levels past the limit, while the rejected branch is still being parsed, so that its cleanup stays bounded. A statement that parsed completely but is too tall is replaced by an empty one, and `parse_module_recovering` keeps the declaration after it. The corpus's deepest file is 33 (`beam-feature.fs`); 128 keeps its diagnostics, AST and results byte-identical on 2,875 repository files and on 12,000 random and mutated inputs, 7,753 of which have hard errors. For the consumers, at depth 128, the worst shape of each in KiB, debug / release, of the 1536 KiB budget (`fs-lint/tests/limits.rs`): parse 1283 / 661, lint 1284 / 662, JSON 539 / 67, `Debug` 277 / 183, print 208 / 17, equality 147 / 10, visit and clone 76 / 7, drop 35 / 5. One consumer could not do it before: the interpreter evaluating the tree used 3113 KiB in debug, and its frames were restructured (R1) to 1302 KiB.
R3 — found while gating R1, 2026-12-08: a value that is deep but acyclic, built by a loop, is dropped, compared and written by recursion too, and no bound of R1 or R2 sees it (no call recurses, the tree is a few nodes deep). Reproducer, linted with `--std`: `function build() { var a = []; for (var i = 0; i < 300000; i += 1) { a = [a]; } return a; } const T = build(); export const B = T as LengthBoundSpec;` — `thread 'main' has overflowed its stack`, abort. Reproduced on the tree before the R1 changes, which do not touch the derived `Drop` of nested values; not run again on the final tree, to spare the crash handler one report. **Outcome (2026-12-08: FIXED.)** The four operations that walked a value by recursion now work from an explicit stack: `Drop` takes the children of a container out and drops them from a worklist, `PartialEq` compares the two values from a stack of pairs, `Hash` writes the bytes of a value from a stack (a map's sum is collected first, so a map nested in an entry is settled before the map that holds it), and `write_value` writes the containers from a stack of frames. No limit is added to the nesting of a value: an evaluation that builds one still builds it, and the value it builds is the same. The audit's reproducer (300,000 levels) now lints to a `typecheck-failed` warning instead of aborting, and the guardians are `crates/fs-interp/tests/deep_values.rs` (a value 50,000 levels deep, of each of the three kinds that nest, written, compared, hashed and dropped on the documented 2 MiB stack in a child process) and `crates/fs-lint/tests/limits.rs` (the same file linted). Both fail on the pre-fix code: the child dies with SIGABRT (the stack overflow). The ordinary representations are unchanged: the 18 values `crates/fs-interp/tests/cyclic_values.rs` pins are byte-identical.

### Process-wide state (complete; whole-workspace search)

| state | file:line | key | bound | eviction | accumulates |
|---|---|---|---|---|---|
| `GRAPHS` | `fs-analysis/src/stdgraph.rs:115` | canonical std directory | one per distinct std directory (plus `None` per non-std directory tried) | none | M15 |
| `StdGraph.cache` | `stdgraph.rs:70,186-211` | module file name | one per std module whose exports were requested | lives and dies with the graph | export closures (`Arc` clones) |
| `CACHE` | `imports.rs:84` | canonical import target path | one per resolved import target ever seen | none; no invalidation | M07 |
| `INDEX` | `stdlib.rs:103` | none (single value) | constant: `std_index.json`, 547 KB, compiled in | n/a | nothing |
| `HISTORY` | `history.rs:25` | none (single value) | constant: `std_name_history.json`, 565 KB, compiled in | n/a | nothing |
| `FACTS` | `facts.rs:41` | none (single value) | constant: `onshape_facts.json`, 1.7 KB, compiled in | n/a | nothing |

No `thread_local!`, `mem::forget`, `Box::leak`, `into_raw`, `ManuallyDrop`, `Weak` or `Rc::new_cyclic` in any `crates/*/src`. The only `unsafe` block sets `SIGPIPE` (`fscript/src/main.rs:24-29`).

## 4. Checked and found clean

- `fs-interp/src/env.rs`: `lookup` and `collect_overloads` allocate a visited set per lookup (transient); `declare_overload` clones the overload list per declaration (transient).
- `fs-interp/src/interp/expr.rs`: `set_key` (`:453-476`) always copy-on-writes, so an array can never contain itself; `a[i] = v` is O(n) time with a transient 2x container.
- `fs-interp/src/interp/stmt.rs:196-200`: `for .. in` snapshots the container (32 bytes per entry, transient). `call_stack` is popped per call and capped; the error `trace` is capped at 32 (`mod.rs:393`).
- `fs-interp/src/interp/mod.rs`: `modules` is keyed by import path (string literals in the source); each file is read once per path. `call_stack` is not unwound when a callee panics (`:384-388`): bounded at 2000 entries, but later calls get a smaller depth budget.
- `fs-interp/src/intrinsics.rs`, `matrix.rs`: no caches; regexes compiled per call (time only); `@parseJson` holds two trees at once (transient). `error.rs`, `lib.rs`: no owning pointers besides values.
- `fs-analysis/src/lib.rs`: findings are values in one `Vec` per `analyze` call; `drop_explained` is O(n^2) in time. `model.rs`: borrows the AST; per-file maps; small per-identifier `Vec`s (churn).
- `fs-analysis/src/scope/mod.rs`: a scope stack, push/pop per block. `scope/calls.rs`: `infer_depth` capped at 8 (`:351`); per-call-site `Vec`s. `scope/flow.rs`, `ast_util.rs`: recursion follows statement nesting only.
- `fs-analysis/src/feature.rs`: `FeatureCx` is per feature; recursion into factored-out predicates is guarded by `visiting` (`:1509-1515`), lookup tables by `depth > 32` (`:977`). `bounds.rs`: argument ASTs of quantity calls cloned, transient. `rules.rs` (skim): a `const` table, a linear search without allocation, two on-demand renderers.
- `fs-lint/src/lib.rs`: no state outside a call; `Config` cloned per file (small); `declared_names` re-lexes files with hard errors (transient).
- `fscript/src/main.rs`: one `PathBuf` per collected file; `check` and `stats` handle one file at a time; `dump` builds the whole dump (one shot).
- `fs-syntax/src/span.rs`, `error.rs`, `lib.rs`, `token.rs`: plain data. `lexer.rs` apart from M05: linear (one uncapped diagnostic per non-ASCII character outside literals, linear in file size).
- `fs-syntax/src/parser.rs`: diagnostics capped at 500 (`:80,231-243`); recovery always advances (`:360-413`); `advance()` (`:163`) and `primary()` (`:1184`) clone the current token (churn); `at_paren_lambda` (`:1097-1124`) and `brace_is_map_literal` (`:1137-1179`) re-scan with `peek_nth(i)`, O(i^2) in time only.
- `fs-syntax/src/ast.rs`: owned `String`s and `Box`es only, no `Rc`, so no cycles. `visit.rs`, `print.rs` (skim): nothing allocated but the output string; recursion depth follows the tree (R2).
- `tests/support/std_dir.rs`: environment and directory probes only. `fs-syntax/tests/corpus.rs`: one std module at a time. `fs-analysis/tests/analysis.rs` (skim): a mock std module per test.
- `fs-lint/tests/std_library.rs`, `onshape_golden.rs`, `fixtures.rs`: each lints many files with a std directory in one process, so they are where M01 would show.
- `tools/corpus/std_history.py`: blob cache keyed by git blob id and one name set per version (bounded by the mirror's history). `triage.py`, `triage2.py`, `same.py`, `show.py`, `ruleshift.py`: load whole run files (largest recorded: 4.1 MB) and re-read sources per example (time). `unpack.py`, `unpack_imports.py`, `gen_import_map.py`, `gen_pull_scripts.py`: bounded by the pulled corpus.
- `tools/onshape/differential.py`, `check.py`, `diff.py`, `results.py`: files of a few MB; `differential.py:178` re-parses the sample file once per record and `check.py:89` reads a source twice per printed line (time). `rebuild.py`, `record.py`, `probe.py`, `priority.py` (skim), `tools/extract_std_index.py`, `tools/update_*.py` (skim): one document or one fixture at a time.

## 5. Theoretical only / not a leak in this code base (class d)

- A box made to contain itself (`fs-interp/src/interp/expr.rs:279-288`, `value.rs:35`): `b[] = b` closes `Rc<RefCell<Value>> -> Value::Box -> same Rc`. It needs script statements; the linter runs no user statements (M04 aside) and no test does it. An array can never contain itself (section 4). It becomes live for an embedder that runs untrusted scripts.
- Size-taking intrinsics without a cap (`intrinsics.rs:37-41,143-151,187-197`; `matrix.rs:14-17`): reachable only through M04 or `fscript eval`.
- Transient per operation: the `for .. in` snapshot, the `@parseJson` double tree, the visited set of `ModuleEnv::lookup`, the sorted module list of `host_lookup` (`interp/mod.rs:540-559`), token clones in the parser.
- `GRAPHS`, `INDEX`, `HISTORY`, `FACTS` with a single std directory: constants.
- Whole-corpus lint reports on this corpus: 0.9-2.7 MB of JSON, so M13 and the triage tools are small here.

## 6. Open questions

1. M01's and M03's magnitude depends on std code that was not read: do typecheck predicates call same-module functions by name, and does any std function declare a closure stored in its own scope? Both experiments answer it without reading third-party code.
2. One measurement each: stack use per interpreted call and per parser level (R1, R2); `size_of` values (M12); bytes of Python heap per byte of dumped source (M06, M14); bytes per diagnostic (M13).
3. After a fix of M01, does every module's strong count reach zero after `release_modules`? A test that downgrades all modules would also cover M03.
4. Should `Interp` own its release (M02)? `eval.rs:74` wraps evaluation in `catch_unwind`, and a panic leaves `call_stack` and `current_module` unrestored (`interp/mod.rs:259-272`, `:384-388`).
5. Does the allocator return the memory of a released evaluation to the OS between two files (peak RSS of a long corpus run), or only reuse it? It decides whether M11's peak is per file or per run.
6. Is linting untrusted files an intended use? It decides how urgent M04, M05 and M08 are.

Update 2026-12-08: M04, M05 and M08 are fixed regardless, so Q6 matters only for prioritising future work. Q3 answered by the M01 fix (strong counts reach zero — the new guardians assert exactly that); Q4 answered by the M02 fix (`Interp` owns its release now) and closed by the R1 fix (a panic through an entry point leaves no call, forced constant or current module behind either); Q2's `size_of` values measured (post-M12: `Expr` 80 B, `Stmt` 128 B), and its two stack figures measured in the R1 and R2 outcomes (per interpreted call and per parser level: section 9); Q1 and Q5 remain open.

## 7. Relay check (added on delivery, 2026-12-08)

- The lines cited by M01-M06, M08-M12, M16 and R2 were read again on delivery: they match the code (line numbers within one). M07, M13, M14 and M15 match code read during the v6 round. The lexer's `diag` has no cap and the interpreter runs `while`/`for` with no step limit, as M05 and M04 state. Every size and impact figure is still an estimate: nothing was executed for this check either.
- M01 concerns the fix of 2026-12-07 itself: `release_modules` was written without `overload_cache`. Measured after that fix: one file with a typecheck site, linted 1x and 8x in one process, peaks at 192 MB and 203 MB, so at most about 1.6 MB per copy of that file is still retained. The experiment under M01 says whether that is a leak, and how large it gets on files that evaluate more. Both questions were settled the same day: the cycle was real (M01, fixed) and the residual retention on the measured file was at most ~1.6 MB per copy.

## 8. Outcomes (2026-12-08)

Inspected by eight subagents (two items each; the fs-interp items sequenced to avoid write conflicts), fixed where the inspection proved worth it, each fix with a guardian test proven to fail on the pre-fix code. Central verification on the combined tree: fmt/clippy clean; 121 tests pass (23 new; a same-day close-up review completed the M04 caps — see the M04 outcome — and re-gated with three added guardians); corpus diagnostics byte-identical to the pre-audit binary (`same.py v14 v15`, `v14map v15map`: IDENTICAL); 2,038 recorded mutants re-linted with 0 statuses and 0 field changes; corpus peak 8 GB (pre-2026-12-07) -> 263 MB (after the leak fix) -> **161 MB**. 70 Onshape check records verify unchanged.

| id | verdict | what landed |
|---|---|---|
| M01 | FIXED | `ModuleEnv::clear_overload_cache`; `release_modules` clears the overload cache too (`env.rs`, `interp/mod.rs`) |
| M02 | FIXED | `impl Drop for Interp` releases modules; every `Interp` user is leak-free now |
| M03 | SKIPPED | closure<->`Env` cycle: all three fix routes (capture analysis, weak parent, drop-time break) break by-reference closure semantics or only partially help; fuel (M04) bounds the linter; revisit with an env-model redesign |
| M04 | FIXED | interpreter fuel (`burn` per invocation/loop iteration, default unlimited; the linter sets `EVAL_STEP_LIMIT` = 1M steps per site) + 1M-element caps on `@range`/`@resize`/`@repeatString`/matrix identity; exhaustion = "not evaluable", no diagnostic. Sub-item M04b (user function shadowing a std typecheck predicate) documented as a bounded known limitation |
| M05 | FIXED | lexer diagnostics capped at 500; bad-escape messages embed a 64-char excerpt for literals >256 bytes (small literals byte-identical to Onshape's wording) |
| M06 | FIXED | `mutate.py` drops AST dumps/source copies from contexts after planning; std dumps fold inside the pool; outputs byte-identical (golden-pinned) |
| M07 | FIXED | export cache moved from a process-wide `static` into the per-analysis `Resolver` — bounded, and edits to import targets are seen on the next run |
| M08 | FIXED | `edit_distance` uses three rolling rows (bit-identical values); no near-miss hint above 256-char names/candidates |
| M09 | FIXED | `StubKernel` caps: 1024 recorded calls, 64 KiB of `@print` output |
| M10 | SKIPPED | harness state is bounded per call today (install resets, capped batches); a ring buffer would break the frame-offset completion detection in untestable live-session code; redesign sketched for a future long-lived session mode |
| M11 | FIXED (partial) | bounds `Evaluator::local` is lazy (files without numeric bounds never clone the AST); `Rc<FunctionSig>` sharing deliberately not attempted |
| M12 | FIXED | boxed the large AST payloads: `Expr` 136 -> 80 B, `Stmt` 528 -> 128 B; serde shape unchanged; public AST API changed accordingly |
| M13 | FIXED | `Diagnostic`'s constant fields are `&'static str` (4 heap allocations per diagnostic eliminated, 176 -> 144 B); JSON output byte-identical; `Deserialize` dropped from `Report`/`Diagnostic` (no in-repo caller) |
| M14 | FIXED (partial) | `--jobs` option (default 2) on `run_corpus.py`/`coverage.py`; `measure.py` verified strictly sequential — left as is |
| M15 | SKIPPED | one `StdGraph` per std-copy directory, built once per process; bound is disk content, independent of linted-file count; the loser-graph build is a tiny one-shot optimization, not a leak |
| M16 | FIXED | `kernel_calls` example desugars only `ExprKind::Pipe` (no per-node deep clone) |

Guardian tests (all proven to fail on the pre-fix code): `release_modules_clears_cached_self_overloads`, `dropping_interp_releases_its_modules` (fs-interp/tests/language.rs); `bad_escape_storm_is_capped_and_excerpted`, `small_literal_messages_are_byte_identical` (fs-syntax/tests/lexer_memory.rs); `analyze_rereads_an_import_target_edited_between_runs`, `resolver_export_cache_is_per_instance`, `no_near_miss_hint_for_long_identifiers`, `near_miss_cut_off_beyond_256_chars`, `edit_distance_matches_the_full_matrix_reference`, `short_name_near_miss_hints_unchanged` (fs-analysis/tests/imports_memory.rs); `loop_in_forced_constant_is_refused`, `oversized_builtin_allocation_is_refused`, `ordinary_evaluation_is_unchanged` (fs-analysis/tests/eval_fuel.rs); `stub_kernel_output_is_capped`, `stub_kernel_calls_are_capped` (fs-interp/tests/release_cycles.rs); `expr_and_stmt_nodes_shrank`, `boxed_variants_round_trip` (fs-syntax/tests/ast_size.rs); `diagnostic_constant_fields_are_borrowed`, `diagnostic_struct_shrunk`, `lint_json_output_is_unchanged` (fs-lint/tests/report_memory.rs); M06/M14 unittest guards (tools/corpus/tests/test_memory_tools.py). R1/R2 (unbounded recursion, crash-class) were open at the end of the audit and were fixed the same day in a second pass, recorded in section 9; R3, found in that pass, is the item left open.

Observable changes for pathological inputs only: >500 lexer diagnostics truncated; >256-byte bad-escape literals excerpted; no near-miss hints above 256-char identifiers; linter evaluations capped at 1M steps/site and 1M-element builtin allocations (refused silently, no diagnostic); import-target edits visible across runs. Normal-input behavior is byte-identical everywhere (verified by the corpus identity and mutation gates above).

## 9. Depth limits (2026-12-08)

The record of the pass that closed R1 and R2. The plan is retired at `docs/retired/depth-limits-plan.md`; the work log is the *Depth limits* section of `REVIEW.md`. Every boundary below was checked from both sides in a child process on the documented stack, in a debug build and in a release build.

| | |
|---|---|
| Tree depth | `fs_syntax::MAX_TREE_DEPTH` = 128: levels of `Expr` + `Stmt` + `Block` on the longest path of a module. Deepest corpus file 33 (`beam-feature.fs`); std copies 32. Over it: a spanned syntax error naming the limit; recovery keeps what follows |
| Call depth | `fs_interp::DEFAULT_MAX_CALL_DEPTH` = 64: calls and forced top-level constants in progress together. The standard library needs 6. Over it: `call depth exceeded (64) ...`, a catchable runtime fault |
| Stack budget | `fs_interp::DEFAULT_STACK_BUDGET` = 1,572,864 bytes, three quarters of the documented stack, measured from the outermost entry point; `Interp::set_stack_budget` for a thread of another size. Over it: `evaluation stopped: it would overflow the stack` |
| Documented stack | 2 MiB, what Rust gives a spawned thread by default (a test thread, a library caller's worker). The `fscript` binary's main thread has 8 MiB on Linux and macOS, so the same budget leaves it more margin |
| Stack of the deepest accepted tree (128) | worst shape per consumer in KiB, debug / release, of 1536: parse 1283 / 661, lint 1284 / 662, the interpreter evaluating it 1302 / 660, JSON dump 539 / 67, `Debug` 277 / 183, print 208 / 17, equality 147 / 10, visit and clone 76 / 7, drop 35 / 5 (`fs-lint/tests/limits.rs`, `FS_LIMITS_MEASURE=1`) |
| Value nesting | no limit: a value deep by nesting (a loop that builds `a = [a]`) is dropped, compared, hashed and written from an explicit stack, so it does not overflow the stack (R3, closed 2026-12-08; `crates/fs-interp/tests/deep_values.rs`, `crates/fs-lint/tests/limits.rs`) |
| Stack of the deepest accepted recursion (64) | per kind in KiB, debug / release: 487-1319 / 103-388; per level 7.8-21.1 / 1.6-6.2 KiB (the table is in the R1 outcome; `fs-interp/tests/limits.rs`, `FS_LIMITS_MEASURE=1`) |
| Profiles | rustc 1.99.1, x86_64-unknown-linux-gnu, debug and release (`cargo test --locked`, `--release --locked`); no `RUST_MIN_STACK`; the boundary tests run their probes on a thread of exactly 2 MiB and the `fscript` tests run the binary under `ulimit -s 2048` |
| Tests | 150 pass in debug and 150 in release (121 before the pass; 29 new: 9 parser, 4 CLI, 9 interpreter, 3 value formatting, 3 linter evaluation, 1 consumer gate) |
| Compatibility | corpus: six reports without an import map and six with it, byte-identical to `runs/v16` and `runs/v16map`. Mutants: 974 + 974 + 90 records re-linted with the final binary, identical to `runs/mutation-v6p4-v16`, `runs/mutation-v6p4map-v16`, `runs/mutation-p2b-v16`. Onshape: 70 check records verify unchanged. The corpus lint and the three mutation suites are also byte-identical with the call depth set to 0, so no recorded finding depends on a recursive evaluation |
| Peak RSS | 165,372 KiB for one `fscript lint` process over the 142 mapped models (mirror, import map, JSON output; its output equals `runs/v16map/models_mirror.json`). Baselines before the pass: 165,252 and 165,408 KiB |
| Clippy | inventory of `cargo clippy --workspace --all-targets` against the starting tree: 0 findings introduced, 3 resolved (415 -> 412). `cargo clippy --workspace --all-targets -- -D warnings` still stops at the first crate on the pre-existing findings of the lint migration: 138 errors in `fs-syntax`'s library code (141 before the pass) |
| Run directory | `runs/hardening-mP6iOR1t` (local only): `candidate/`, `candidate-map/`, `mutation-v6p4/`, `mutation-v6p4map/`, `mutation-p2b/` |

What an embedder sees. Nothing changes for ordinary inputs. A file with a tree deeper than 128 gets one or two spanned syntax errors naming the limit (`nesting exceeds the implementation limit of 128 levels: split the expression or statement into named parts`; a second appears only where the way back out of a far deeper construct goes over the descent guard as well) and, through `fscript check` / `dump` / `lint`, exit status 1; `lint --format json` counts the file in `recovered_files`. An evaluation that recurses past 64 levels, or forces a chain of more than 64 constants, fails with the depth error; on a thread with a larger stack, `Interp::set_stack_budget` (three quarters of it) and a larger `max_call_depth` let it go deeper. The linter reports nothing for such a site.
