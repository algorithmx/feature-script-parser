# Changelog

The changes of each round, newest first. The rules' behaviour is documented in
[docs/RULES.md](docs/RULES.md) (generated from the registry), the discrepancies with the
documentation and with Onshape in [docs/GRAMMAR_AUDIT.md](docs/GRAMMAR_AUDIT.md), and the
memory audit in [docs/MEMORY_AUDIT.md](docs/MEMORY_AUDIT.md).

## Unreleased — release readiness

* **A namespaced import that resolves is read like a plain one.** A member the tab does not
  export is an `unknown-identifier` with Onshape's wording ("Variable NS::x not found."), a
  call with the wrong arity is a `call-arity`, a member the tab's enum does not have is an
  `unknown-enum-member`, and the tab's enum as a parameter type is an
  `enum-parameter-not-exported` (checks 46c and 46e). Before, a namespaced import was opaque
  and the linter reported nothing.
* **A value that is deep by nesting no longer crashes the interpreter.** Dropping, comparing,
  hashing and writing such a value recursed once per level and overflowed the stack;
  `fscript lint` on a file with such a constant aborted. The four operations now work from an
  explicit stack (audit item R3).
* **`fscript check` reports every error-severity syntax diagnostic**, not only the hard parse
  errors: a missing header, the `✨` version placeholder, an undocumented escape, a reserved
  word, a bare `throw`, a `@name` without a call, a `new` of something else than a box, a
  parenthesized assignment target and an operator that cannot be overloaded. `check --format
  json` prints the schema `fs-check/1`.
* **The command line has one exit-status scheme**: `0` when nothing was found, `1` when a
  command found something, `2` for a usage or I/O error. `fscript --version` and
  `fscript <command> --help` answer what the binary is.
* **The namespaced-import checks were re-recorded** against a fresh scratch tab in the
  verification document (46, 46b, 46c, 46d and 46e): the linter's findings now stand against
  Onshape's own markers, recorded live.
* **Six grammar questions asked in a live Onshape session** (checks 47-52): the bracketed form of a
  type declaration (`type X [1] typecheck Y;`, which the parser now accepts), `export annotation`
  (Onshape refuses it too), the statement form of `switch` (refused too), the `typeconvert` keyword
  (a top-level declaration form nobody knows), a `\u` escape that is half of a surrogate pair (the
  lexer now combines the pair into one character, as tokens.html requires), and the postfix `++` /
  `--`, which Onshape refuses: "Autoincrement operators (++ and --) are not allowed". The last one
  corrects the linter: `increment-operator` was an info, because the earlier observation of silence
  came from a file whose parse errors suppressed Onshape's semantic pass. It is an error now, and
  the recorded mutation baselines moved with it (`runs/mutation-*-v17`).
* **The lint gate is green.** `cargo clippy --workspace --all-targets -- -D warnings` passes
  with the workspace's own deny list (no panic, no `unwrap`, no silent conversion, no
  unchecked arithmetic or indexing) — 412 findings were open before.
* **A CI workflow** runs the format, lint, test and record gates on every push, with the
  approved Standard Library copy at its pinned commit.
* The crates carry a `description` and a `rust-version`; the changelog is this file.

## v6 — the golden standard (live Onshape)

* The linter calibrated against Onshape FeatureScript 3132: 45 probe Feature Studios and 70
  check files, each with a record, plus a differential scorecard against Onshape on the same
  text (corpus studios and 90 mutants).
* The severity, wording and default of every rule follow the recorded evidence; the rules
  that neither the documentation nor Onshape settles are marked *unverified*.
* The version policy: findings that depend on the Standard Library's version take another
  severity for a file that targets an older one.

## v5 — the FeatureScript linter

* The rule registry: an id, a default severity, a category, the basis, the documentation
  citation and the Onshape evidence for every rule.
* The standard library's copy as visibility and runtime data, never as a grammar reference.
* The bounds specifications, the feature dialog's parameters and the annotations.

## The memory audit and the depth limits

* The interpreter's recursion is bounded twice: a count of the calls and forced constants in
  progress (64) and the native stack in use (three quarters of the documented 2 MiB).
* The parser refuses a tree deeper than 128 levels, with a spanned error that names the limit.
* The value model, the standard library's memory and the linter's own memory were measured;
  the findings and their outcomes are in [docs/MEMORY_AUDIT.md](docs/MEMORY_AUDIT.md).
