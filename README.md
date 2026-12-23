# FeatureScript Parser

[![CI](https://github.com/algorithmx/feature-script-parser/actions/workflows/ci.yml/badge.svg)](https://github.com/algorithmx/feature-script-parser/actions)
[![MSRV](https://img.shields.io/badge/Rust-1.85%2B-blue)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![Calibrated](https://img.shields.io/badge/calibrated-Onshape%20FS%203132-blue)](docs/GRAMMAR_AUDIT.md)

**A Rust front end and linter for [Onshape FeatureScript](https://cad.onshape.com/FsDoc/).**
Lexer, error-recovering parser, typed AST, pretty-printer, tree-walking interpreter,
semantic analyzer, and the `fscript` command — with diagnostics calibrated against
Onshape FeatureScript 3132.

The goal is to take off-the-shelf FeatureScript (the standard library, custom features)
and run it against a non-Onshape geometry kernel. This repository is the language side of
that: the grammar, the analysis and the runtime semantics, with a clean seam where a
kernel plugs in.

## Contents

- [Overview](#overview)
- [At a glance](#at-a-glance)
- [Quick start](#quick-start)
- [Example session](#example-session)
- [Architecture](#architecture)
- [CLI reference](#cli-reference)
- [Language coverage](#language-coverage)
- [How it is calibrated](#how-it-is-calibrated)
- [Limits and robustness](#limits-and-robustness)
- [Testing and gates](#testing-and-gates)
- [Repository layout](#repository-layout)
- [Documentation](#documentation)
- [Library usage](#library-usage)
- [Contributing and license](#contributing-and-license)

## Overview

FeatureScript is the language Onshape Part Studios and Features are written in. This
project reads it the way the product does:

- **`fs-syntax`** tokenizes and parses to a typed AST with one `Span` per node, recovers
  from errors so a file yields every problem and not just the first, and pretty-prints
  canonically for round-trip testing.
- **`fs-analysis`** runs the semantic passes — scopes, flow, calls, definition maps,
  feature preconditions and UI annotations — and emits findings.
- **`fs-interp`** is a tree-walking interpreter for the language itself. Geometry calls
  (`opExtrude`, `evFaceTangentPlane`, …) dispatch through a `Kernel` trait, so the same
  core runs on any backend.
- **`fs-lint`** turns findings into configurable diagnostics, in text, JSON or SARIF.
- **`fscript`** is the command-line front end.

**Source of truth.** Grammar and rules come from the official Onshape FeatureScript
documentation only. Every rule cites its page, and compiler behaviour (what is accepted,
the severity, the message wording) is calibrated against **Onshape FeatureScript 3132**
using recorded editor sessions. Where the documentation and Onshape disagree, both are
recorded. See [How it is calibrated](#how-it-is-calibrated).

## At a glance

- Parses and round-trips **all 265 files** of the Onshape Standard Library (v2960).
- **115 registry rules**, each with a documentation citation and, where tested, its
  Onshape 3132 evidence.
- Lints the standard library copy itself: **0 errors**.
- Hostile input is bounded: depth caps, fuel budgets and deadlines; fuzzing 100,000
  inputs parses in 4.5 s.
- Stable machine-readable output: `fs-check/1`, `fs-lint/1`, and SARIF 2.1.0.

| Measure | Value |
|---|---|
| Rule registry entries | 115 |
| Workspace tests | 255 passing (debug, release, and Rust 1.85) |
| Standard Library round-trip | 265 files, v2960 |
| Onshape evidence | 76 check files · 45 probe studios |
| Recorded mutants | 2,038 (974 + 974 + 90) |
| Peak RSS, corpus lint | ~163 MiB (166,484 KiB) |
| Fuzz throughput | 100,000 parses in 4.5 s · 50,000 lints in 3.5 s |

*Figures are from the hardening round (2026-12-09); the sections below cite their
sources.*

## Quick start

Prerequisites: **Rust 1.85+**, **Python 3**, and **Node.js 22.7+** (the last two are for
the corpus and Onshape tools; the Rust toolchain alone builds the CLI).

```bash
git clone https://github.com/algorithmx/feature-script-parser
cd feature-script-parser
cargo build --release

# Lint a file (text report, exit 1 when something is found)
./target/release/fscript lint path/to/feature.fs

# Machine-readable output
./target/release/fscript lint path/to/feature.fs --format json   # schema fs-lint/1
./target/release/fscript lint path/to/feature.fs --format sarif  # SARIF 2.1.0
```

For the best results, lint against the Standard Library copy matching the FeatureScript
version you target. It is test data and runtime/index data only — never a grammar
reference — and is not committed here:

```bash
git clone --single-branch --branch without-versions \
  https://github.com/javawizard/onshape-std-library-mirror.git onshape-std-library-mirror
FS_STD_DIR=onshape-std-library-mirror ./target/release/fscript lint path/to/feature.fs
```

Without a copy the documented symbols are still known, but import-scoped visibility,
interpreter typechecks and std-source facts are unavailable.

## Example session

```console
$ ./target/release/fscript lint --no-std tests/fixtures/fail/missing_header.fs
tests/fixtures/fail/missing_header.fs:4:1: error[missing-version-header]: Missing FeatureScript version
  export function g() { return 1; }
  ^
  = https://cad.onshape.com/FsDoc/tutorials/create-a-slot-feature.html (unverified)
std library: none found (imports resolved from the documentation index; interpreter typechecks off)
1 file(s): 1 error(s), 0 warning(s), 0 info
$ echo $?
1
```

Every finding carries its rule id, severity, span and documentation citation. The JSON
form is the stable contract:

```json
{
  "schema": "fs-lint/1",
  "files": 1,
  "diagnostics": [
    {
      "file": "tests/fixtures/fail/missing_header.fs",
      "rule": "missing-version-header",
      "severity": "error",
      "message": "Missing FeatureScript version",
      "line": 4,
      "column": 1,
      "byte_start": 310,
      "byte_end": 310,
      "category": "syntax",
      "basis": "unverified",
      "doc": "https://cad.onshape.com/FsDoc/tutorials/create-a-slot-feature.html"
    }
  ],
  "file_errors": [],
  "truncated_files": []
}
```

*Excerpt: the full report also carries `end_line`/`end_column`, the summary counters and
the std-library metadata.*

SARIF output feeds code-scanning services, one rule per id and one result per finding:

```json
{
  "runs": [
    {
      "results": [
        {
          "level": "error",
          "locations": [
            {
              "physicalLocation": {
                "artifactLocation": { "uri": "tests/fixtures/fail/missing_header.fs" },
                "region": { "byteOffset": 310, "startLine": 4, "startColumn": 1 }
              }
            }
          ],
          "message": { "text": "Missing FeatureScript version" },
          "partialFingerprints": { "fscript/v1": "49925e1a930f19b2" },
          "ruleId": "missing-version-header"
        }
      ]
    }
  ]
}
```

*Excerpt: the full SARIF document adds the `tool.driver` rule metadata and the schema
URI.*

`fscript check` reports syntax diagnostics (`fs-check/1`) without the semantic passes;
`fscript rules [--markdown|--json]` prints the registry.

## Architecture

```mermaid
flowchart LR
    src["FeatureScript source"] --> syn["fs-syntax<br/>lexer · parser · AST · printer"]
    syn --> interp["fs-interp<br/>tree-walking interpreter"]
    syn --> analysis["fs-analysis<br/>semantic rules"]
    interp --> analysis
    std["std copy + documentation index"] --> analysis
    imap["import map + other tabs"] --> analysis
    analysis --> lint["fs-lint<br/>config · diagnostics · rendering"]
    lint --> cli["fscript CLI"]
    cli --> text["text"]
    cli --> json["JSON · SARIF"]
    interp -. "kernel calls" .-> kernel["Kernel trait<br/>opXxx · evXxx · @builtin"]
```

| Crate | Responsibility |
|---|---|
| `fs-syntax` | Lexer, recovering parser, typed AST with spans, visitor, canonical pretty-printer. No I/O. |
| `fs-interp` | Tree-walking interpreter: values, maps, arrays, boxes, units, enums, overloads, preconditions, `try`/`throw`; geometry through a `Kernel`. |
| `fs-analysis` | Semantic passes and the rule registry; consumes a parsed module plus optional std/import-map data; produces findings. No I/O. |
| `fs-lint` | Configuration, std-copy detection, filtering, and text/JSON/SARIF rendering. |
| `fscript` | CLI: `check`, `lint`, `rules`, `dump`, `tokens`, `stats`. |

Data flows as `source → Module (+ syntax diagnostics) → ModuleModel → analyze →
Diagnostic → text/JSON/SARIF`. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the
module breakdown and the registry flags.

**Hooking up a kernel.** The parser and analyzer are kernel-agnostic; the interpreter
dispatches every `opXxx` / `evXxx` / `@builtin` call through the `Kernel` trait.
`fs-interp` ships a recording `StubKernel`, and `cargo run --example kernel_calls --
<file>` lists the calls a file makes. Implementing the ~60 primitives the standard
library is written against lets the rest of the library run unmodified. The linter uses
the interpreter only to evaluate the standard library's `typecheck` predicates.

## CLI reference

```
fscript check <file-or-dir>...   syntax diagnostics (fs-check/1 with --format json)
fscript lint  <file-or-dir>...   semantic + syntax diagnostics
fscript rules [--markdown|--json]
fscript dump  <file> [--json]    AST (Rust Debug without --json)
fscript tokens <file>            token stream with line:col
fscript stats <dir>              declaration counts, most-imported modules
```

`lint` options: `--format text|json|sarif`, `--config <file>`, `--allow/--info/--warn/--deny
<rule>`, `--std <dir>|--no-std`, `--import-map <file>`, `--max-warnings N`,
`--timeout <seconds>`, `--eval-budget <steps>`, `--max-file-size <bytes>`.

**Exit status.** `0` when nothing was found, `1` when a command found something (an
error-severity diagnostic, an unreadable file, or more warnings than `--max-warnings`
allows), `2` for a usage or I/O error.

**Configuration.** `.fslint.json` holds `{"rules": {"unused-variable": "allow"},
"std_dir": "...", "import_map": "imports.json"}`. Severity words match the command line
(`allow`/`off`, `info`, `warn`, `deny`); unknown keys are an error rather than silently
ignored.

**The report is the contract.** The schemas are stable: fields are only added, never
renamed or removed. Read `file_errors` (files that could not be read — their absence is
not a clean bill of health), `truncated_files` (findings incomplete under the parser's
diagnostic cap) and `summary.files_failed`. See
[docs/JSON_SCHEMA.md](docs/JSON_SCHEMA.md).

## Language coverage

Everything the standard library uses:

- `FeatureScript <n>;` header (and the mirror's `✨` placeholder), `import` /
  `export import`.
- `function`, `predicate`, `operator+`…, `type … typecheck …` (both forms), `enum`,
  `const`/`var`, optional `export`, annotations and `/** doc */` comments.
- `precondition { … }` and `precondition expr;`, `returns T`.
- Statements: `var`/`const is T`, `if`/`else`, C-style `for`, `for (var k, v in …)`,
  `while`, `break`, `continue`, `return`, `throw`, `try [silent] { } catch [(e)] { }`,
  blocks.
- Expressions: the full operator set (`~`, `^`, `??`, `?.`, `->` pipes, `is`/`as`,
  ternary, every compound assignment), `box[]`, `new box(x)`, `try(e)`, `switch`,
  map/array literals, anonymous functions and lambdas, `@builtin` names.

Onshape does not publish a precedence table; the parser's table was calibrated against
probe expressions evaluated in Onshape 3132. `-2 ^ 2` is `4`; `is` binds looser than
`*`. Details and discrepancies: [docs/GRAMMAR_AUDIT.md](docs/GRAMMAR_AUDIT.md).

## How it is calibrated

Every rule in [docs/RULES.md](docs/RULES.md) carries its documentation citation and an
evidence column: **CONFIRMED** (Onshape 3132 agrees), **silent** (no marker),
**beyond Onshape static** (Onshape fails only at runtime, the linter reports anyway), or
*unverified*. The evidence comes from:

- **45 probe Feature Studios** run in Onshape (`tests/onshape/cases/`).
- **76 check files**, each with a recorded harness result
  (`tests/onshape/checks/RESULTS.md`).
- A **differential scorecard** against Onshape on corpus studios and mutants
  (`tests/onshape/differential/`).

Behaviour is version-aware: a file whose `FeatureScript` header predates the reference
version gets adjusted severities for names and constructs the standard library has since
changed (`when_older` policies in the registry). The linter also learns the standard
library's own history from the mirror's git log, and reports when an imported tab is
pinned to an older microversion than the copy on disk. Where the documentation and
Onshape disagree, both are cited ([docs/GRAMMAR_AUDIT.md](docs/GRAMMAR_AUDIT.md)).

## Limits and robustness

No input can hang or crash the linter:

- The parser refuses a tree deeper than **128 levels** (the deepest real corpus file is
  33) with a spanned error; recovery keeps what follows.
- The interpreter stops at **64 nested calls** and at three quarters of a spawned
  thread's documented **2 MiB** stack; these are ordinary runtime errors a `catch` sees.
- Every evaluation site has a **fuel budget**; analysis enforces a **`--timeout`**
  deadline and a total **`--eval-budget`**.
- Files above **`--max-file-size`** (16 MiB by default) are reported in `file_errors`
  rather than read.
- Values that contain themselves print as `box(...)`; values that are deep by nesting
  are dropped, compared, hashed and printed from an explicit stack.

Figures and methodology: [docs/MEMORY_AUDIT.md](docs/MEMORY_AUDIT.md).

## Testing and gates

```bash
cargo test                       # unit, conformance, analysis, lint API and fixtures
tools/gate.sh --quick            # format, clippy, build, tests, records, baselines
tools/gate.sh                    # the full gate, including the local corpus half
```

Both gates say what they are doing while they run: a step's output as it comes, a line every 20
seconds for a step still running, and a time limit of two hours on a step (`tools/step.py`,
[docs/GATES.md](docs/GATES.md)).

The fixture harness requires every `tests/fixtures/pass/` file to lint clean and every
`fail/` file to produce exactly its `// expect:` set; fixtures carry their provenance and
run both with and without a std copy. `crates/fs-lint/tests/std_library.rs` pins the
standard library's remaining diagnostics. Corpus runs are compared by digest against
[docs/BASELINES.md](docs/BASELINES.md). All gates, what they prove and how to run them:
[docs/GATES.md](docs/GATES.md).

## Repository layout

```
crates/
  fs-syntax/    lexer, parser, AST, visitor, printer        (no I/O; optional serde)
  fs-interp/    tree-walking interpreter over a Kernel trait
  fs-analysis/  semantic passes, rule registry, std index and Onshape facts
  fs-lint/      configuration, diagnostics, text/JSON rendering
  fscript/      CLI binary
tests/
  fixtures/     pass/fail/std regression fixtures with expectations
  onshape/      probe cases, 76 check files, differential scorecard, pending probes
  support/      shared std-copy lookup and limit-test shapes
tools/
  gate.sh       every gate, quick and full
  step.py       runs one command watched: output as it comes, a heartbeat, a time limit
  tests/        the step runner's tests
  corpus/       pull, measure, triage, mutate and compare the corpus
  onshape/      live harness and its offline verification half
docs/           architecture, rules, grammar audit, JSON schema, memory audit, gates, baselines
CHANGELOG.md    the rounds, newest first
REVIEW.md       code review record
```

## Documentation

| Document | Contents |
|---|---|
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Crate/module breakdown, data flow, registry flags, adding a rule |
| [docs/RULES.md](docs/RULES.md) | Every rule: severity, category, basis, citation, Onshape evidence |
| [docs/GRAMMAR_AUDIT.md](docs/GRAMMAR_AUDIT.md) | Grammar decisions and documentation-vs-Onshape discrepancies |
| [docs/JSON_SCHEMA.md](docs/JSON_SCHEMA.md) | `fs-check/1` and `fs-lint/1` field reference |
| [docs/MEMORY_AUDIT.md](docs/MEMORY_AUDIT.md) | Allocation, stack and cycle measurements |
| [docs/GATES.md](docs/GATES.md) | What each gate proves and how to run it |
| [docs/BASELINES.md](docs/BASELINES.md) | Corpus and mutation digests |
| [CHANGELOG.md](CHANGELOG.md) | Round-by-round changes |
| [REVIEW.md](REVIEW.md) | Refactors and review record |

## Library usage

```rust
use fs_syntax::{parse_module, ast::*};

let module = parse_module(&src)?;
for item in &module.items {
    if let ItemKind::Function(f) = &item.kind {
        println!("{} ({} params)", f.name.name, f.sig.params.len());
    }
}
```

`fs_syntax::visit::Visitor` walks the tree; override the hooks you need and call the
matching `walk_*` to recurse. `Expr::desugar_pipe` turns `a -> f(b)` into `f(a, b)`.
Feature-gate `serde` (on by default) derives `Serialize`/`Deserialize` on every AST node.

## Contributing and license

Open an issue or pull request on
[algorithmx/feature-script-parser](https://github.com/algorithmx/feature-script-parser).
Changes that affect rule behaviour should add a fixture under `tests/fixtures/` and, when
Onshape-observed, update `tests/onshape/` and [docs/RULES.md](docs/RULES.md); run
`tools/gate.sh --quick` before submitting.

MIT. The Onshape standard library used for testing is MIT-licensed by PTC Inc. and is not
included in this repository.
