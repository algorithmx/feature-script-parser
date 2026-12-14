# Baselines

The digests the linter's output is compared against. A digest is computed over the
normalized diagnostics of a report - the file (relative to the corpus root), the byte
offset, the rule, the severity, the message and the basis - sorted, so it is the same on
every machine and holds no third-party source.

    python3 tools/corpus/same.py --digest <run>            the six reports of a run
    python3 tools/corpus/same.py --digest-file <file>       one JSON file (a mutation suite)

`tools/gate.sh` reproduces the runs and compares them against `docs/baselines.json`. The
runs themselves are **not** in the repository: the corpus is third-party work with no
stated license, and the runs quote it. The digests are what a change is measured against.

This file is generated from `docs/baselines.json`; edit that one
(`python3 tools/update_baselines.py`).

## The corpus

Six reports per run: the models against the mirror, against the snapshot and without a
std copy; the std snapshot against itself and against the mirror; the mirror against
itself.

| report | unmapped (`v22`) | mapped (`v22map`) |
|---|---|---|
| `mirror_self` | `d2759224172e4e934b2a8018165197a971b8f193dedb6ac77b255738a33a58ee` | `d2759224172e4e934b2a8018165197a971b8f193dedb6ac77b255738a33a58ee` |
| `models_mirror` | `d4d826c2b979b60d46f59515d281f69a084678cba3e8b1367950e5f572f12e26` | `ce819e4293b09d320d891a16417dcb607e3509eda7dad9ffaaa990b773d5c83a` |
| `models_nostd` | `cfa4599c81a551a11c926cee722f27dd08de51115ae36b46b02861b0bbffe7d1` | `6d3becfa99b7aec1d0a5276fa747ff492fd04bcaa09bd31ec9b4c9a80485a568` |
| `models_snap` | `67c638c533a174cd76947507ef1e9b4840faa21aca2b4fa006692682d6e560be` | `217c0a3969fa08af1c6d73d7aca449ca36933f8b886f9befffea1f89da8589c4` |
| `snap_mirror` | `c87b7f55f7a5e31a33c0ca37829ca7004765dcf0774453a82a7f5f4a9a869908` | `c87b7f55f7a5e31a33c0ca37829ca7004765dcf0774453a82a7f5f4a9a869908` |
| `snap_self` | `404b92144937dc79286a88f7d30896e8d4c37192d309ab91c451abd3c980f9f0` | `404b92144937dc79286a88f7d30896e8d4c37192d309ab91c451abd3c980f9f0` |
| **all** | `a1e5ea44e323a80757125989b06188dca8b0c4ade86d388679bbbe4a5de3cacf` | `fb9a69f9c70def5c9bcb17dc23b92e31fd933fe612bcbada9021292548d66ef7` |

The last three reports are the std copy and the snapshot, which the import map does not
touch; the first three are the models, where the map resolves the element ids the
unmapped run cannot.


## The mutation suites

Each suite records deterministic fault-injection mutants (`40` per class in the two full
corpus suites, `4` per class in `mutation-p2b`, and up to `20` per class in `mutation-ops`
for operation/query, control-flow, duplicate-symbol, and conditional-field rules); the
digest is over the whole `results.json`, every mutant's diagnostics and its detection flags.

| suite | digest (tag `-v18`) |
|---|---|

| `mutation-v6p4` | `8bf5e825d6bd8c1a561bdc1032cf0e9ac77c27d48438f60134d2f2ddc1e5fa05` |
| `mutation-v6p4map` | `4ea3474dcf3ee9fb1e7563d383cba4afcdb5f2b55e4ab59c8e381963b4e0e315` |
| `mutation-p2b` | `28c212f6ec429499996f60072bcb5b0b72764d49da66a0fe789f619b6db91f13` |
| `mutation-ops` | `8878cdbe48c815d4320944cd89421693216d49d241319121bd5633fcb7ce858a` |

The `-v19` tag is the current one for the mutation suites: 61 records in each large
suite changed for the bounds/metadata remediation, and every detection status stayed
`hit`; no new operation-rule finding appeared. The P2B suite remained byte-identical.

The earlier `-v18` tag made message order deterministic: 101 records moved only in order.
The `-v17` tag predates it, and `-v16` predates `increment-operator` becoming an error.

The corpus moved to `-v22` for the Standard Library re-exports on record
(Refactor_PLAN.md, phase 3): four `unknown-std-module` infos left the models report
without a std copy, and nothing else moved in either mode. They named four modules
the library's source has and its documentation does not list (`booleanHeuristics.fs`,
`smjointtype.gen.fs`, `extendsheetboundingtype.gen.fs` and `smreliefstyle.gen.fs`);
`std_index.json` now records the source's modules and what each one re-exports, so
`--no-std` sees what `--std` sees. The third-party corpus never redeclares an imported
symbol, so the collision rule did not move there: on a constructed matrix, every
umbrella of the library imported alone against one documented symbol of every
documented module (19,158 comparisons), the two modes disagreed on 818 before and on
none now. The body-lifecycle model, the helper summaries and the station of a
section table (the same phase) added nothing to the corpus and removed nothing.

The earlier `-v21` baseline moved for the unified static types (Refactor_PLAN.md, phase 2):
six findings added, none removed, all in the std copy, the same two lines in each of
its three reports (`unit-dimension-mismatch` at `decalUtils.fs` 234 and 236). There
`theta`, the angle `atan2` returns (`units.fs:897`), gets `2 * PI` added to it and
subtracted from it, and `units.fs:558` declares `operator+` for two `ValueWithUnits`
only: a true positive by the library's own declarations, in a branch the
library itself never reaches; the editor marks nothing there (Onshape check 53),
and regeneration was not observed. The model reports did not move in either mode.

The earlier `-v20` baseline moved for the example-round remediation. Const-function field facts
added seven std-source `unknown-definition-field` warnings and removed 18 model / 41
snapshot unconfirmed infos; four `inferReferenceOptions` infos left. The `faceNames`
message now names the actual `optionalParameters` map, a wording change that predates
this branch (594cf3b). No new operation-rule findings appeared in the third-party corpus.

The earlier `-v19` baseline taught the linter the Standard Library history: seven findings
left (one `call-arity` and six `unknown-definition-field`), and the differential against
Onshape (49 studios) counted 26 findings Onshape does not mark statically.


## Peak memory

One `fscript lint` process over the 142 mapped models, with the mirror and the import
map:

    /usr/bin/time -f '%M' fscript lint corpus/tmp-models \
        --std onshape-std-library-mirror --import-map corpus/import-map.json --format json

| measured | run | peak RSS |
|---|---|---|
| 2026-12-08 | `runs/release-final` | 165,384 KiB |
| 2026-12-09 | `runs/release-final2` | 165,668 KiB |
| 2026-12-09 | `runs/release-milestone1` | 166,504 KiB |

The figure is recorded in the run directory (`rss.txt`); the audit's history is in
`docs/MEMORY_AUDIT.md`. The corpus gate ran at 8 GB before the leak fix of 2026-12-08
and at 263 MB after it.

## What the baselines were measured with

| | |
|---|---|
| standard library copy | `onshape-std-library-mirror` at `a2a7b13ea823f144b20d27198043aea35a64d928` (FeatureScript 2960) |
| std snapshot | `std-3132-snapshot` (FeatureScript 3132) |
| toolchain | rustc 1.99.1 / cargo 1.99.1 |

The binary's digest identifies the build the digests were measured with; it changes with
any source change, so it is a label for the baseline, not a gate.
