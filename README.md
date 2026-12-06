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
Feature Studios run in Onshape (`../onshape-cases/`, per-line results in
`../onshape-cases/results.csv`; a snapshot is in `docs/onshape-3132/`). Red Onshape markers are errors, yellow ones warnings,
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
    src/rules.rs          rule registry: id, default severity, category, basis, doc citation
  fs-lint/      diagnostics, configuration, text and JSON output
  fscript/      CLI binary
tests/fixtures/{pass,fail}/*.fs   doc-derived regression fixtures with expected diagnostics
docs/           RULES.md, GRAMMAR_AUDIT.md, JSON_SCHEMA.md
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

Parse errors print `file:line:col`, the offending line and a caret. All errors in a file are
reported, not just the first.

### Linting

```
fscript lint <file-or-dir>... [--format text|json] [--config .fslint.json]
             [--allow R] [--info R] [--warn R] [--deny R] [--std <std-library-dir>]
fscript rules [--markdown]
```

* Exit status is 1 if any diagnostic has `error` severity.
* **Standard Library copy.** Pass `--std <dir>`, or let it be auto-detected (in order):
  `$FS_STD_DIR` or `$FS_STD_CORPUS`; the linted file's own directory when it is part of a
  std copy; a directory named `onshape-std-library-mirror`, `feature_script_std` or
  `onshape-std-library` next to any ancestor of the file or of the current directory.
  `--no-std` disables it. The text output names the copy used.
  * **With a copy:**
    * symbols are visible only if the imported modules export them (following
      `export import`);
    * `NS::name` is checked against that module's exports;
    * values tagged `as T` (closed constant expressions) are run through T's typecheck
      predicate in the interpreter (`typecheck-failed`).
  * **Without a copy:** every documented symbol is visible once any std module is
    imported, and interpreter typechecks are off. Names that are not in the documentation
    index (many real std exports are not documented) are reported as `unknown-identifier` /
    `unknown-type` **info** only, with a hint to lint with `--std`.
  * Signatures, enum members and definition fields cited in diagnostics always come from
    the documentation index.
* **Linting the std copy itself.** `builtin-identifier`, `version-placeholder`,
  `invalid-import-version`, `unused-declaration`, `predicate-declaration` /
  `predicate-side-effect` and the documentation-coverage rules are not applied to its
  modules (see `STD_MODULE_EXEMPT`). Result on the approved copy: 0 errors, 8 warnings,
  124 infos.
* **Allow-by-default rules.** Constructs the docs forbid but Onshape 3132 accepts silently
  (`switch-expression`, `annotation-local-variable`, `unknown-feature-annotation-key`,
  `unknown-parameter-annotation-key`, `enum-trailing-comma`, `enum-trailing-semicolon`) are
  off unless enabled, e.g. `--info switch-expression` or in the config file.
* **Files with syntax errors** still get semantic analysis of the recovered tree. Scope
  and flow findings inside the broken top-level items are dropped, as are
  unknown-identifier reports for names the text declares somewhere.
* Config file: `{"rules": {"unused-variable": "allow", "missing-version-header": "error"}, "std_dir": "..."}`.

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

Feature-gate: `serde` (on by default) derives `Serialize`/`Deserialize` on every AST node.

## Language coverage

Everything the standard library uses:

* `FeatureScript <n>;` header (also the mirror's `✨` placeholder), `import` / `export import`
* `function`, `predicate`, `operator+`…, `type … typecheck …`, `enum`, `const`/`var`, all with
  optional `export`, `annotation { … }` and leading `/** doc */` (kept on items and enum members)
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

The parser is deliberately kernel-agnostic. The intended next layer is an interpreter over
`ast::Module` where:

* language semantics (maps, arrays, boxes, units as `ValueWithUnits`, `is`/`as` type tags,
  preconditions, `try`/`throw`) are implemented once, in Rust;
* every `opXxx(context, id, definition)` and `evXxx(context, …)` call, and every `@builtin`,
  dispatches through a `Kernel` trait — `examples/kernel_calls.rs` shows how to find them.

`opExtrude`, `opBoolean`, `opFillet` … are the ~60 primitives the standard library is written
against; implementing those on stepkernel / your Parasolid bridge is what lets the rest of the
library (which is pure FeatureScript) run unmodified.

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
  diagnostics (0 errors; 8 warnings, among them 3 hand-verified library call issues).
* These tests, the corpus round-trip and the std-library interpreter tests look for the
  copy in `$FS_STD_DIR` / `$FS_STD_CORPUS` / `../onshape-std-library-mirror`. They skip
  with a note only if it is absent.

```
git clone https://github.com/javawizard/onshape-std-library-mirror ../onshape-std-library-mirror
```

## License

MIT. The Onshape standard library used for testing is MIT-licensed by PTC Inc. and is not
included in this repository.
