# README upgrade — design

Date: 2026-12-09
Status: structure approved in conversation; this file is the written spec for review.

## Goal

Turn `README.md` into a layered public landing page for
`https://github.com/algorithmx/feature-script-parser`. It must work as three things at
once: a first impression for a GitHub visitor, an onboarding path for a new contributor,
and a navigable map to the project's deep documentation. Every claim on the page must be
true and traceable to the repository.

## Confirmed decisions

* **Layers:** showcase + onboarding + reference, top to bottom.
* **Canonical home:** `https://github.com/algorithmx/feature-script-parser`. Replace the
  `yepher` references and drop the unverifiable DeepWiki "See Manual" link (the URL could
  not be confirmed to resolve).
* **Depth:** trim deep, rule-by-rule and limit minutiae out of the README; keep one-line
  summaries and link into `docs/`.
* **Visuals:** status badges, a Mermaid architecture diagram, a real captured example
  session, and a stats/benchmark table.
* **Scope:** `README.md`. `Cargo.toml`'s `repository` field still points at `yepher`; left
  unchanged unless the user asks.

## Audiences

1. A first-time visitor deciding whether the project is relevant.
2. A user wanting to build it and lint a file.
3. A contributor looking for where things live and how to run the gates.

## Section outline

1. Title, tagline, badges (CI, MSRV 1.85, MIT), canonical repo link.
2. Overview — lexer, error-recovering parser, typed AST, pretty-printer, tree-walking
   interpreter, semantic analyzer, `fscript` CLI; source of truth is FsDoc; calibrated
   against Onshape FeatureScript 3132; the kernel-seam goal.
3. At a glance — feature bullets plus a stats table.
4. Quick start — prerequisites (Rust 1.85, Python 3, Node 22.7+), clone, build, first
   `fscript lint`, `--std`, JSON and SARIF output.
5. Example session — commands and their real output, captured from a run.
6. Architecture — Mermaid diagram of `fs-syntax → fs-interp / fs-analysis → fs-lint →
   fscript`, with the std-library and kernel seams; compact crate table.
7. CLI reference — `check`, `lint`, `rules`, `dump`, `tokens`, `stats`; exit statuses;
   formats; config keys.
8. Language coverage — condensed construct list and the precedence note; link
   `docs/GRAMMAR_AUDIT.md`.
9. How it is calibrated — Onshape evidence model, version policy (`when_older`), std
   history, import microversions, differential scorecard; link `docs/RULES.md` and
   `docs/GRAMMAR_AUDIT.md`.
10. Limits and robustness — depth, fuel, deadline, evaluation-budget and size caps;
    cycle-safe deep values; link `docs/MEMORY_AUDIT.md`.
11. Testing and gates — `cargo test`, `tools/gate.sh [--quick]`, baselines; link
    `docs/GATES.md` and `docs/BASELINES.md`.
12. Repository layout — condensed tree with links.
13. Documentation hub — table linking every `docs/*.md`, `CHANGELOG.md`, `REVIEW.md`.
14. Library usage — the short Rust snippet, kept from the current README.
15. Contributing and license — brief pointers; MIT.

## Facts the page may cite

Only figures that already exist in the repository or in the recorded release
verification; nothing invented.

| fact | value | source |
|---|---|---|
| rules in the registry | 111 | `crates/fs-analysis/src/rules.rs` |
| workspace tests passing | 192 (debug, release, Rust 1.85) | release verification |
| Standard Library files round-tripped | 265 (v2960, mirror commit `a2a7b13`) | README, `tests/corpus.rs` |
| Onshape check files | 76 | `tests/onshape/checks/` |
| Onshape probe studios | 45 | `tests/onshape/cases/` |
| recorded mutants | 2,038 (974 + 974 + 90) | `docs/GATES.md` |
| peak RSS | 166,484 KiB (~163 MiB) | release verification |
| fuzz throughput | 100,000 inputs parsed in 4.5 s; 50,000 linted in 3.5 s | `CHANGELOG.md` |
| deepest real corpus file | 33 levels (limit 128) | current README |
| MSRV | Rust 1.85 | `Cargo.toml` |

## Writing rules

* Precise, engineering tone; no marketing superlatives.
* Every number and behaviour claim must match the linked source.
* Internal links must point at files that exist.
* Keep the page navigable: a table of contents, short paragraphs, tables over prose.
* Do not duplicate the deep detail that `docs/` already carries; summarize and link.

## Out of scope

* Rewriting any `docs/*.md` file.
* Changing project behaviour, code, or `Cargo.toml`.
* Adding generated-asset pipelines.

## Success criteria

* Renders cleanly on GitHub (badges resolve, Mermaid renders, TOC anchors work).
* The example session is real captured output, not hand-written fiction.
* Every internal link resolves.
* No figure on the page is unverifiable or stale beyond what its source states.
* A reader can go from clone to a green `cargo test` using only the README.
