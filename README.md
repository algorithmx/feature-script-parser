# feature-script-parser

[See Manual](https://deepwiki.com/yepher/feature-script-parser)


A Rust front end and **linter** for [Onshape FeatureScript](https://cad.onshape.com/FsDoc/):
lexer, error-recovering parser, typed AST, pretty-printer, a tree-walking interpreter, a
semantic analyzer, and the `fscript lint` command.

**Source of truth:** the linter's grammar and rules come from the official Onshape
FeatureScript documentation only (https://cad.onshape.com/FsDoc/). Every rule cites the
page it is based on: see [docs/RULES.md](docs/RULES.md),
[docs/GRAMMAR_AUDIT.md](docs/GRAMMAR_AUDIT.md) and
[docs/JSON_SCHEMA.md](docs/JSON_SCHEMA.md). Compiler behaviour (what is accepted, the
severity, the message text) is calibrated against **Onshape FeatureScript 3132**: 45 probe
Feature Studios run in Onshape (`tests/onshape/cases/`, per-line results in
`tests/onshape/cases/results.csv`; a snapshot is in `docs/onshape-3132/`), and 76 check files run
through a harness in a verification document (`tests/onshape/checks/`, one record each), besides
a differential scorecard against Onshape on corpus studios and on mutants
(`tests/onshape/differential/`). Red Onshape markers are errors, yellow ones warnings,
Onshape info is info; precondition and dialog problems that make Onshape hide the feature
are errors (Onshape shows a warning, but the feature cannot be used). Messages mirror
Onshape's wording. Where the docs and Onshape disagree, both are cited
(docs/GRAMMAR_AUDIT.md D13–D19). Rules neither settles are marked *unverified*.
 The goal is to take off-the-shelf FeatureScript
(the standard library, custom features) and run it against a non-Onshape geometry kernel;
this repository is the language side of that, with a clean seam where a kernel plugs in.

It parses and round-trips all 265 files of the Onshape Standard Library (v2960). This was
verified against the approved copy
[javawizard/onshape-std-library-mirror](https://github.com/javawizard/onshape-std-library-mirror),
branch `without-versions`, commit `a2a7b13`, cloned to `../onshape-std-library-mirror`.
That copy is a test corpus and runtime library only. Grammar and rules follow the
documentation; see the std-library section of docs/GRAMMAR_AUDIT.md.

## Layout

```
crates/
  fs-syntax/    library: lexer, parser, AST, visitor, printer  (no I/O, optional serde)
    src/lexer.rs    hand-written tokenizer (spans, doc comments, ✨ version placeholder)
    src/parser.rs   recursive descent + precedence climbing; precedence table in the module docs
    src/ast.rs      the tree — plain data, every node has a Span, derives Serialize/Deserialize
    src/visit.rs    Visitor trait with default walk_* functions
    src/print.rs    canonical pretty-printer (used for round-trip testing)
    examples/kernel_calls.rs   lists opXxx / evXxx / @builtin calls in a file
    tests/corpus.rs            parses + round-trips the whole std library
  fs-interp/    tree-walking interpreter (kernel calls go through a stub Kernel trait)
  fs-analysis/  semantic passes: module model, scopes, flow, calls and definition maps,
                bound specs, feature precondition/UI checks, interpreter-backed typechecks
    data/std_index.json   Standard Library index extracted from FsDoc library.html
                          (tools/extract_std_index.py): signatures, enums, definition fields
    data/onshape_facts.json  observed Onshape behaviour (with evidence) that refines the index
    src/rules.rs          rule registry: id, default severity, category, basis, doc citation,
                          Onshape evidence and behaviour flags
  fs-lint/      diagnostics, configuration, text and JSON output
    tests/onshape_golden.rs  Onshape 3132 markers for tests/onshape/checks
  fscript/      CLI binary
tests/fixtures/{pass,fail,std}/*.fs  regression fixtures (doc-derived or Onshape-confirmed)
tests/onshape/  Onshape 3132 evidence: 45 calibration cases; 76 check files, each with its
                record (checks/results.json, RESULTS.md; a file named `<element id>.fs` there is
                the text of an imported tab, not a check); differential/ (the scorecard);
                pending/ (no file: the run-time remainder of the v6 plan)
tests/support/  shared by the tests: the std-copy lookup of the std-dependent tests (std_dir.rs);
                the inputs and the stack probes of the limit tests (shapes.rs, stack.rs)
tools/corpus/   corpus pull, lint, triage and mutation scripts; sources-free corpus manifest
                and UNRESOLVED_IMPORTS.md (the status of the element ids the pull could not resolve)
tools/onshape/  the live harness (driver.mjs, page_harness.js) and its offline half: check.py,
                record.py, rebuild.py, differential.py, fetch_imports.mjs
docs/           ARCHITECTURE.md, RULES.md, GRAMMAR_AUDIT.md, JSON_SCHEMA.md
docs/retired/   executed plans, kept as records (retired/v5-plan.md, retired/v6-plan.md,
                retired/depth-limits-plan.md)
REVIEW.md       code review: refactors, hacks removed, Onshape-driven changes
```

## CLI

```
cargo build --release
./target/release/fscript check ../onshape-std-library-mirror     # parse everything, report failures
./target/release/fscript dump extrude.fs --json                  # AST as JSON (Rust Debug without --json)
./target/release/fscript tokens extrude.fs                       # token stream with line:col
./target/release/fscript stats ../onshape-std-library-mirror     # declaration counts, most-imported modules
cargo run --example kernel_calls -- ../onshape-std-library-mirror/extrude.fs
```

Parse errors print `file:line:col: error[rule]: message`, the offending line and a caret. All
errors in a file are reported, not just the first. `fscript check` reports the syntax
diagnostics — the hard parse errors and the conformance errors (a missing header, the `✨`
version placeholder, an undocumented escape, a reserved word, a bare `throw`, a `@name` without a
call, a `new` of something else than a box, a parenthesized assignment target, an operator that
cannot be overloaded) — at the severities the configuration gives, the way `lint` configures
them (`--config`, `--allow`, `--info`, `--warn`, `--deny`). `check --format json` prints the
schema `fs-check/1` (docs/JSON_SCHEMA.md).

**Exit status.** `0` when nothing was found, `1` when a command found something (an
error-severity diagnostic, or a file that could not be read), `2` for a usage or I/O error.
`fscript --version` prints the version, `fscript <command> --help` what a command does.

**The report is the contract.** The JSON schemas (`fs-check/1`, `fs-lint/1`) are stable: fields
are only ever added, never renamed or removed, and a consumer should ignore the fields it does
not know. Three things a consumer has to read, because they say what the findings do *not* cover:

* `file_errors`: the files that could not be read (or whose analysis failed). They have no
  findings, and their absence is not a clean bill of health.
* `truncated_files`: the files whose findings are incomplete — the file has more problems than
  the parser's diagnostic cap allows.
* `summary.files_failed`: how many of the former there were.

A file that cannot be read does not stop the run: the other files are checked, and the exit
status is 1.

### Linting

```
fscript lint <file-or-dir>... [--format text|json|sarif] [--config .fslint.json]
             [--allow R] [--info R] [--warn R] [--deny R] [--std <std-library-dir> | --no-std]
             [--import-map <map.json>] [--max-warnings N]
fscript rules [--markdown | --json]
```

* Exit status is 1 if any diagnostic has `error` severity, if a file could not be read, or if
  there are more warnings than `--max-warnings` allows.
* **`--format sarif`** prints SARIF 2.1.0, for a code-scanning service: one rule per rule id
  (with its category, its basis and its documentation) and one result per finding, with a
  `partialFingerprints` entry that stays the same when the rest of the file moves.
* **The limits.** No input can hang or exhaust the linter: the parser refuses a tree deeper
  than 128 levels, the interpreter stops at 64 nested calls or three quarters of the thread's
  stack, every evaluation site has a fuel budget, and a file has a deadline (`--timeout`,
  seconds) and a total evaluation budget (`--eval-budget`, steps). A file above
  `--max-file-size` (16 MiB by default) is not read. When a limit runs out, the file is
  reported as incomplete (`analysis-budget-exhausted`), not as clean.
* **Standard Library copy.** Pass `--std <dir>` (recommended: the copy matching the
  FeatureScript version you target), or let it be auto-detected (in order):
  `$FS_STD_DIR` or `$FS_STD_CORPUS`; the linted file's own directory when it is part of a
  std copy; else, walking up from the file (then from the current directory), the first
  ancestor that contains a std copy named `onshape-std-library-mirror`, `feature_script_std`,
  `onshape-std-library` or `std-*` (for example `std-3132-snapshot`). When one ancestor
  holds several, the highest FeatureScript version wins. `--no-std` disables it. The text
  output names the copy and its version (`std library: DIR (FeatureScript N)`), the JSON
  report has `std_dirs` and `std_versions`. A std copy is used only as runtime/index data
  (exports, signatures, field facts), never as a grammar reference.
  * **With a copy:**
    * symbols are visible only if the imported modules export them (following
      `export import`);
    * `NS::name` is checked against that module's exports;
    * values tagged `as T` (closed constant expressions) are run through T's typecheck
      predicate in the interpreter (`typecheck-failed`);
    * **std-source facts** supplement the documentation index: calls to undocumented std
      functions are checked against their declared signatures, and definition-map fields
      are known when the std source reads them (`@field` doc comments, `param.x` reads,
      literal keys of std calls; e.g. `skConstraint`'s `localFirst` / `localSecond`).
      Such findings carry `basis: "std-source"` and name the module.
  * **Without a copy:** every documented symbol is visible once any std module is
    imported, and interpreter typechecks are off. Names that are not in the documentation
    index (many real std exports are not documented) are reported as `unknown-identifier` /
    `unknown-type` **info** only (warning when a near miss of a documented name), with a
    hint to lint with `--std`.
  * Definition fields: an undocumented key is a warning when the std source does not use it
    either (or when it is a near miss of a known field, with "did you mean"); info when
    only the docs could be checked. A documented-required field that is missing is info,
    or a warning when the std precondition checks it unconditionally.
  * Citations (doc links) always come from the documentation index.
* **Memory of one run over many files.** For every file with a closed constant `as T` cast the
  typecheck pass loads the std library into the interpreter afresh (about 150 MB). The loaded
  module environments refer to each other (the std library's circular imports), so `Interp`
  releases them — and the overload cache, which held its own cycle — when it is dropped: the
  142-file corpus peaked at 8 GB in one process before that (2026-12-07) and at 161 MB after the
  2026-12-08 audit (`docs/MEMORY_AUDIT.md`; a file without such a cast costs 36 MB). The
  evaluator also runs under a fuel budget (`EVAL_STEP_LIMIT`), so a hostile file cannot hang the
  linter, and under the interpreter's depth limits (64 nested calls and forced constants, a
  stack budget of three quarters of 2 MiB), so one that recurses cannot crash it: a site that
  stops at either yields no speculative finding.
* **Version awareness.** When a file's `FeatureScript N;` header is older than the
  reference version (the std copy's, else 3132), std-API existence findings
  (`unknown-identifier`, `unknown-type`, `unknown-enum-member`, `unknown-std-module`,
  `unknown-std-symbol`) are info and end with "(file targets FeatureScript N; std is M:
  the name may have existed at version N ...)": Onshape check 11b showed that std names
  removed by 3132 are valid at header 1420. Near misses ("did you mean") and `call-arity`
  (Onshape still warns at 1420 and the call throws) keep their severity. The legacy
  `"min"`/`"max"` bound spec is info for older files (Onshape accepts it up to header 432
  and flags it from 442: checks 09b, 20b, 20 — a version search), together with its
  "Expected a range" companion at the quantity predicate that uses the spec as bounds
  (Onshape check 09: 34:9); a Query parameter without `filter` from 275 on (checks 20e, 20f);
  and `unused-declaration` from 1948 on (check 26's text at ten headers), below which it is
  an info. The policy is declared per rule in the registry (`when_older`, and `since` where
  a version search recorded the cutoff).
* **Imports of other Feature Studios** (`import(path : "<did>/<vid>/<eid>", ...)` or a
  same-document `"<eid>"`) are resolved locally from `--import-map <map.json>`
  (`{ "<import path>" or "<element id>": "file.fs" }`, paths relative to the map, also
  `"import_map"` in the config file), else from `<element id>.fs` in the linted file's
  directory. A resolved import's exports (and its `export import`s) are visible as if it
  were std. For each import that cannot be resolved: one `unresolved-import` info; in that
  file unknown names are reported only when they are a near miss (≤1 edit for names up to
  6 characters, ≤2 otherwise; prefix/suffix and case/underscore variants excluded) of a
  known local or std name, as a warning with "did you mean", or when a lowercase name
  (constants are ALL_CAPS by convention) that is not a call and that no resolved import
  supplies is `likely-undeclared-variable`, an **info**: Onshape marks a really undeclared
  name yellow (checks 19, 19b), but in the corpus every such name came from an import and
  Onshape marks none (differential 2a, the triage of the v6 plan). A namespaced import used
  as an uploaded tab (`NS::BLOB_DATA`, or the namespace as a value) is not reported: an
  image, CSV, JSON or TEXT file is an element that is no Feature Studio. `unknown-namespace`
  is suppressed. An assignment to a bare name
  is exempt from the relaxation: an import cannot provide a variable, so an undeclared
  target is an `unknown-identifier` (info in doc-index-only mode, warning otherwise), and
  a std or resolved-import constant/function/predicate as target is `assign-to-constant`.
  Namespaced imports of another tab that resolves are read like plain ones: the tab's
  exported names are known, so a member it does not export is an `unknown-identifier` with
  Onshape's wording ("Variable NS::name not found.", check 46c), a call with the wrong
  arity is a `call-arity`, a member the tab's enum does not have is an
  `unknown-enum-member`, and the tab's enum as a parameter type is an
  `enum-parameter-not-exported` (check 46e). A namespace that does not resolve stays
  opaque.
* **Enum parameter types** must be exported by the module itself (uispec.html, Enums):
  a same-module enum needs `export`, and one that comes from the std library or a resolved
  import must be in the module's export closure (its own `export` items plus transitive
  `export import`; e.g. check 11 flags `definition.endBound is BoundingType;` under a plain
  import of `geometry.fs`). Silent when the closure is unknown — no std copy, or an
  `export import` that cannot be resolved. Confirmed in Onshape for a transitive chain of
  user modules (checks 17, 17c) and for an enum from another tab of the document: marked
  under a plain import (check 46), silent under `export import` (check 46d); through a
  namespaced import it is marked too (check 46e).
* **Linting the std copy itself.** `builtin-identifier`, `version-placeholder`,
  `invalid-import-version`, `unused-declaration`, `predicate-declaration` /
  `predicate-side-effect` and the documentation-coverage rules are not applied to its
  modules (registry flag `std_module_exempt`). Result on the approved copy (v2960): 0 errors, 7 warnings,
  41 infos (the test `crates/fs-lint/tests/std_library.rs` pins the warnings; the infos are the
  doc-vs-library disagreements of `docs/GRAMMAR_AUDIT.md`).
* **Allow-by-default rules.** Constructs the docs forbid but Onshape 3132 accepts silently
  (`switch-expression`, `annotation-local-variable`, `unknown-feature-annotation-key`,
  `unknown-parameter-annotation-key`, `enum-trailing-comma`, `enum-trailing-semicolon`, `builtin-identifier`) are
  off unless enabled, e.g. `--info switch-expression` or in the config file.
* **Files with syntax errors** still get semantic analysis of the recovered tree. Scope
  and flow findings inside the broken top-level items are dropped, as are
  unknown-identifier reports for names the text declares somewhere.
* **Onshape-calibrated.** Severities and wording follow Onshape 3132 where it was tested
  (45 cases and 76 check files in `tests/onshape/`; evidence column of docs/RULES.md, where
  every rule carries its evidence and three leave a gap). On the corpus studios opened
  read-only, Onshape shows no marker the linter does not report (0 of 12), and 26 linter
  warnings stand where Onshape shows nothing, each class accounted for
  (`tests/onshape/differential/README.md`). Yellow markers that make Onshape hide the feature are errors; markers or
  failures Onshape shows only at runtime are warnings. `tests/onshape_golden.rs` pins the
  observed markers. Feature preconditions: a variable declaration or assignment is
  `precondition-unexpected-statement` ("Unexpected statement type (...)", check 02);
  function preconditions accept `const` and C-style `for` (check 03).
* Config file: `{"rules": {"unused-variable": "allow", "missing-version-header": "error"}, "std_dir": "...", "import_map": "imports.json"}`.
  The words are the ones of the command line (`allow` or `off`, `info`, `warn` or `warning`,
  `deny` or `error`), and a key the file does not know is an error rather than silently
  ignored.

## Library

```rust
use fs_syntax::{parse_module, ast::*};

let module = parse_module(&src)?;
for item in &module.items {
    if let ItemKind::Function(f) = &item.kind {
        println!("{} ({} params)", f.name.name, f.sig.params.len());
    }
}
```

`fs_syntax::visit::Visitor` walks the tree; override only the hooks you need and call the
matching `walk_*` to recurse. `Expr::desugar_pipe` turns `a -> f(b)` into `f(a, b)`.

**Depth limits.** `parse_module` refuses a tree deeper than `fs_syntax::MAX_TREE_DEPTH` (128
levels of nested expressions, statements and blocks) with a spanned syntax error that names the
limit; `parse_module_recovering` keeps the declarations after it. The deepest file of the
real-world corpus is 33. The interpreter (`fs-interp`) stops an evaluation at
`DEFAULT_MAX_CALL_DEPTH` (64 calls and forced top-level constants in progress; the standard
library needs 6) and, whatever the depth is set to, once it has used `DEFAULT_STACK_BUDGET`
(three quarters of the documented 2 MiB stack of a spawned thread). Both are runtime errors a
`catch` sees, and after either the same `Interp` evaluates the next expression. Evaluate on a
thread of at least 2 MiB, or call `Interp::set_stack_budget` with three quarters of its stack.
Printing a value that contains itself gives `box(...)` at the cycle. A value that is deep by
nesting (a loop that builds `a = [a]`) is dropped, compared, hashed and written from an explicit
stack, so it does not overflow the stack either. The figures are in `docs/MEMORY_AUDIT.md`,
section 9.

Feature-gate: `serde` (on by default) derives `Serialize`/`Deserialize` on every AST node.

## Language coverage

Everything the standard library uses:

* `FeatureScript <n>;` header (also the mirror's `✨` placeholder), `import` / `export import`
* `function`, `predicate`, `operator+`…, `type … typecheck …` (also the bracketed form
  `type X [1] typecheck …`, whose number Onshape accepts and the linter reads without keeping),
  `enum`, `const`/`var`, all with optional `export`, `annotation { … }` and leading
  `/** doc */` (kept on items and enum members)
* `precondition { … }` and the brace-less `precondition expr;` form, `returns T`
* statements: `var`/`const` with `is T`, `if`/`else`, C-style `for`, `for (var k, v in …)`,
  `while`, `break`, `continue`, `return`, `throw`, `try [silent] { } catch [(e)] { }`, blocks,
  annotated statements inside preconditions
* expressions: full operator set including `~`, `^`, `??`, `?.`, `->` pipe calls, `is`/`as`,
  ternary, all compound assignments (`+=` … `~=` `||=` `&&=` `??=`), `box[]` dereference,
  `new box(x)`, `try(e)` / `try silent(e)`, `switch (e) { k : v }`, map/array literals,
  anonymous `function(...)`, lambdas `x => e` / `(a is T, b) returns R => { … }`, `@builtin` names

### Operator precedence

Onshape does not publish a precedence table. The parser's table (in `parser.rs`) was
calibrated against probe expressions evaluated in Onshape 3132 (docs/GRAMMAR_AUDIT.md),
loosest first (below the ternary `?:`): `??`, `||`, `&&`, `~`, `==` `!=`, `<` `<=` `>` `>=`, `is` `as`, `+` `-`,
`*` `/` `%`, `^` (right-associative), then unary `-` `!`. So `==` binds tighter than `~`,
`is` is looser than `*` and `+`, `??` is looser than `||`, and `-2 ^ 2` is 4. `%` takes the
sign of its second operand.

## Hooking up a kernel

The parser is deliberately kernel-agnostic, and the interpreter over `ast::Module` exists
(`crates/fs-interp`):

* language semantics (maps, arrays, boxes, units as `ValueWithUnits`, `is`/`as` type tags,
  preconditions, `try`/`throw`) are implemented once, in Rust;
* every `opXxx(context, id, definition)` and `evXxx(context, …)` call, and every `@builtin`,
  dispatches through a `Kernel` trait — `examples/kernel_calls.rs` shows how to find them.
  `fs-interp` ships a `StubKernel` that records the calls and returns nothing.

`opExtrude`, `opBoolean`, `opFillet` … are the ~60 primitives the standard library is written
against; implementing those on stepkernel / your Parasolid bridge is what lets the rest of the
library (which is pure FeatureScript) run unmodified. The linter uses the interpreter only to
run the standard library's typecheck predicates (`typecheck-failed`).

## Testing

```
cargo test                       # unit, conformance, analysis, lint API and fixture tests
FS_STD_CORPUS=/path/to/std cargo test --test corpus
```

* The fixture harness (`crates/fs-lint/tests/fixtures.rs`) requires every `pass/` file to
  lint clean and every `fail/` file to produce exactly its `// expect: rule @ line` set.
* Each fixture carries `// fixture: doc-derived` or `// fixture: Onshape-confirmed (FS 3132),
  onshape-cases NN` and a `// source:` citation; partly calibrated doc-derived fixtures have
  a `// onshape:` line. `tools/update_fixture_expectations.py` regenerates the expectation
  lines from the current linter output for review.
* Fixtures in `tests/fixtures/{pass,fail}` run twice: without a std copy and with it.
  `// expect-std:` lines add the diagnostics expected only with the copy, such as the
  interpreter typecheck agreeing with a static bound-spec error.
* `tests/fixtures/std/` holds fixtures that need the copy: import-scoped visibility and
  typechecks.
* `crates/fs-lint/tests/std_library.rs` lints the whole copy and pins the remaining
  diagnostics (0 errors; 7 warnings, among them 3 hand-verified library call issues).
* A coverage test fails when a documented `sketch.fs` symbol is referenced by no fixture
  (`pass/sketch_coverage.fs` and `std/pass/sketch_api.fs` call all of them; the v5 phase
  had no Onshape sessions, so those snippets are written from the documentation only).
* The limit tests (`limits.rs` in `fs-syntax`, `fs-interp`, `fs-lint` and `fscript`) check each
  side of the parser's tree-depth limit and the interpreter's call-depth and stack limits in
  child processes on the documented 2 MiB stack, in a debug build as in release. With
  `FS_LIMITS_MEASURE=1` they print the stack each probe used instead of checking it.
* These tests, the corpus round-trip and the std-library interpreter tests look for the
  copy in `$FS_STD_DIR` / `$FS_STD_CORPUS`, then in `onshape-std-library-mirror/` inside the
  repository, then beside it (`tests/support/std_dir.rs`, the same list in every crate). They
  skip with a note only if it is absent; `std_copy.rs` fails in that case, so a green run means
  they ran.

```
git clone https://github.com/javawizard/onshape-std-library-mirror onshape-std-library-mirror   # inside the repository (git-ignored), or ../onshape-std-library-mirror
```

## License

MIT. The Onshape standard library used for testing is MIT-licensed by PTC Inc. and is not
included in this repository.
