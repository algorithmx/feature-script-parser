# v6 plan — the golden standard (live Onshape)

> **RETIRED — executed 2026-12-07, in two signed-in sessions.** Phases 0, 1, 2, 4 and 5 are
> done and gated; phase 3 is done except its run-time remainder (below), which needs a feature
> inserted in a Part Studio and is beyond the harness. The Onshape session expired once, before
> the last step; the plan forbids touching credentials, so the work stopped there and resumed
> when the owner had signed in. This file is kept as the record of what was planned and why.
> Outcomes are in the `v6` section of `REVIEW.md`; the rule table is regenerated in
> `docs/RULES.md`; the run-time remainder is tracked in `tests/onshape/pending/README.md`.
> Do not add work here — open a new plan instead.

## Final status (2026-12-07)

| phase | status | evidence |
|---|---|---|
| 0 — harness and baseline | **done** | `driver.mjs`, `page_harness.js` (buffer, notices panel, a page lock for read-only opens), `check.py`, `record.py`, `rebuild.py`, `differential.py`; account parser 3132, so nothing was re-recorded (`tests/onshape/PROBE.md`) |
| 1 — verify the v5 debt | **done** (the static halves; the run-time halves are in the remainder) | checks 16–23 and their companions: 59 of the 62 earlier files re-captured with their final header, plus 43–45 (65; the final header of those three was recorded in the second session); every v5 behaviour has recorded evidence; gate: golden tests, `same.py`, both mutation gates |
| 2 — ground truth | **done** | `tests/onshape/differential/`: 2a 49 corpus studios opened read-only — 0 Onshape-only markers of 12, 33 linter-only warnings, all classified; 2b 90 mutants through the buffer — of the 82 Onshape can see, it reports 72 and the linter the same 72 |
| 3 — the "not covered" list | **done, except the live remainder** | confirmed: case 42 [A]–[C] (check 42b), the lookup-table form (check 44), `precondition-unrecognized-statement` (02b), a transitive `export import` chain (17, 17c); runtime-only: case 31 [B] (check 43); silent by a version search: `unused-declaration` from 1948 on; confirmed in the second session through a committed scratch tab: the import of another tab, plain and namespaced, and its enum as a parameter type (checks 46–46e); still not testable: D10 and the std op definition maps; **not observed:** case 12 with Monitor on, the regeneration halves of checks 14 and 21b |
| 4 — the corpus with the session | **done** | the 63 ids read: 42 uploaded tabs (BLOB), 4 Feature Studios fetched, 1 Part Studio, 16 inaccessible (403) (`tools/corpus/UNRESOLVED_IMPORTS.md`); `corpus/import-map.json` rebuilt; unresolved sites 78 → 25; `likely-undeclared-variable` re-triaged on the new list (1 finding, 0 true in all 3 sites) and made an info |
| 5 — fold back, document, retire | **done** | registry: 0 rules without evidence, 3 with a gap; `docs/RULES.md`, `docs/GRAMMAR_AUDIT.md`, `REVIEW.md`, `README.md`, the tools READMEs; this file |

The two severity decisions of the round, each on recorded evidence and through the gates
(the previous gates' own 974 + 974 mutants re-linted: 0 statuses changed): `unused-declaration`
is an info below FeatureScript 1948 (6 corpus warnings → 6 infos), `likely-undeclared-variable`
is an info (3 → 0 with the import map). Corpus, before and after (`runs/v6map` →
`runs/v12map`): errors 0 → 0, warnings 42 → 39, infos 301 → 256.

**The run-time remainder** (no diagnostic depends on it): case 12 with Monitor on and the
regeneration halves of checks 14 and 21b need a feature inserted in Part Studio 1, which the
harness does not do; they are recorded as not observed (`tests/onshape/pending/README.md`).
Nothing is parked: the final headers of checks 43–45 and the import of another tab ran in the
second session, with three studio writes in a scratch tab of the verification document (created,
committed, deleted) of the budget's twenty.

Final verification on the finished tree: `cargo fmt --check` and clippy with `-D warnings` are
clean; **98 tests pass, 0 failed, 0 ignored**; the last binary gives the same corpus diagnostics
as the one the gates ran on (`same.py v8 v12`, `v8map v12map`; after the second session and the
memory fix `v8 v14`, `v8map v14map`: IDENTICAL); the 974 + 974 + 90 recorded mutants re-linted
with it: 0 statuses changed.

After retirement (2026-12-08): a static memory audit (`docs/MEMORY_AUDIT.md`; `REVIEW.md`,
"Memory audit and remediation") fixed twelve further findings, each with a guardian test proven
to fail on the pre-fix code. Final verification on the combined tree: **121 tests pass** (23
new; a same-day close-up review then completed the M04 caps — `@repeatString` by bytes,
`@concatenateArrays`/`@mergeMaps` by elements — and added three guardians), corpus diagnostics
byte-identical to the pre-audit binary (`same.py v14 v15`, `v14map
v15map`; still `v8 v15`, `v8map v15map`: IDENTICAL), the 2,038 recorded mutants re-linted with
it: 0 statuses and 0 field changes, the 70 check records unchanged, and the corpus peak at
161 MB in one process. Two crash-class recursion items (R1, R2) remain, deferred to a hardening
pass.


## 0. What changed, and what it unlocks

Every round so far calibrated the linter against *recorded* Onshape evidence: 45 cases and 17
checks captured once at FeatureScript 3132, then reasoned from. v5 shipped six new behaviours and
had to label all of them "not tested in Onshape" because no Onshape session was available.

The account is available now (verified below). That changes three things, not one:

1. **Verify** — every "not tested in Onshape" label becomes a recorded observation, and the
   registry's evidence column stops being empty for the rules that matter.
2. **Measure against ground truth** — the linter's recall numbers are self-referential (does the
   linter report what the linter expects?). With Onshape we can ask the real question: does
   Onshape report anything at this line? That is the first honest precision/recall figure this
   project will have.
3. **Calibrate** — version cutoffs are currently guessed (legacy `min`/`max` is "somewhere between
   347 and 442"), and the account may no longer be at 3132 at all.

Live plan convention: this file is the working plan at the repository root; when it is executed it
moves to `docs/retired/v6-plan.md` with a Final status section, as `docs/retired/v5-plan.md` was.

## 1. What is available (verified 2026-12-07)

| item | fact |
|---|---|
| Browser | ZCode in-app browser (`iab`), the only backend advertised. Tabs are per conversation — a new session starts with none — but the Onshape login lives in the shared browser profile, so a fresh tab is already signed in. |
| Account | **Yunlong Lian** (`algorithm.lian@gmail.com`), Free subscription. The login survived a browser close/reopen in the session that created it. If it ever expires: stop and ask the owner; never handle a password or a verification code. |
| Golden workspace | Document **fs-linter-verification**, `https://cad.onshape.com/documents/f97f47ee4e1ec6b821897ec3/w/0290c4eeaaaaec0dd3d41577` (opens on element `5c4827037dfdd49592efe95a`). Tabs: **Part Studio 1** (4 default features: Default geometry, Origin, Top, Front, Right), **Feature Studio 1**, **Assembly 1**. Opened and confirmed signed in from this session. |
| Proven method (v4, `tests/onshape/checks/RESULTS.md`) | UTF-8 file server, line-by-line paste with Shift+Home, commit, read the notices panel; insert the feature into Part Studio 1 via the alt+C tool search to observe runtime notices and `println` PROBE lines; cancel/delete afterwards; Monitor Part Studio 1 on. |
| **Scriptable access (new)** | The cloud pull script (`corpus/pull/pull.js`) reads FeatureScript through the app's own API with the session cookie: `GET /api/documents/<did>`, `GET /api/documents/d/<did>/w/<wid>/elements?elementType=FEATURESTUDIO`, `GET /api/featurestudios/d/<did>/w/<wid>/e/<eid>` → `{contents}`. Sources can therefore be read without touching the editor, and `tools/corpus/gen_pull_scripts.py --docs ids.txt` regenerates such scripts for a chosen id list. Whether the same API *writes* a studio, and whether notices are exposed as data rather than only in the DOM, is the first experiment of Phase 0. |
| Evidence layout | `tests/onshape/checks/` (17 check files + `RESULTS.md`), `tests/onshape/cases/` (45 cases, `results.csv`, `tools/`), `docs/onshape-3132/`, and the golden test `crates/fs-lint/tests/onshape_golden.rs` that pins them. |

## 2. Design decisions

**D1 — a recording step, not a test dependency.** `cargo test` stays hermetic and offline. Live
Onshape is a *recorder* (`tools/onshape/`) that writes evidence into `tests/onshape/`; the Rust
golden tests pin the recorded evidence. CI never needs a browser or the account.

**D2 — read-only on third-party documents, writes only in the verification document.** The corpus
models belong to other people. Their Feature Studios may be opened and read (that is how the
corpus was pulled); they are never edited. Every write goes to a scratch Feature Studio tab in
`fs-linter-verification`, which is deleted afterwards.

**D3 — one source of truth for evidence.** Each check is a `.fs` file plus one entry in
`tests/onshape/checks/results.json` (raw notices text, marker line:column, colour, feature
offered yes/no, runtime notices, PROBE lines, the account's FeatureScript version, the date).
`RESULTS.md` is generated from it, and `onshape_golden.rs` reads it instead of a hand-maintained
table. Raw text is stored verbatim — never paraphrased — so a later round can diff it.

**D4 — API first, DOM second, editor paste last.** Phase 0 probes for (a) a notices endpoint and
(b) a studio write endpoint. If both exist, a check costs two HTTP calls and no editor automation.
Otherwise notices are read from the DOM and code is pasted with the v4 line-by-line method, which
is proven but slow and sensitive to the editor's auto-indent.

**D5 — version drift is handled before anything else.** The account's current `FeatureScript N` is
read from a scratch studio. If it is not 3132, the 17 existing checks are re-run and re-recorded
before any new work: they are the baseline every golden test rests on, and the registry's
`REFERENCE_VERSION`, the std mirror (v2960) and the version-policy notes may all need revisiting.

**D6 — budget and etiquette.** Sequential, one document, no new documents (Free plan), at most
about twenty studio writes per session, scratch tabs and inserted features deleted at the end,
no bulk operations, and a pause between requests like the pull script's 250–300 ms. Every check
is one record, so a session can stop and resume at any point; "not run" and "inconclusive" are
recorded as such rather than guessed.

## 3. The debt this plan pays

Measured from the generated `docs/RULES.md` (99 rules):

| kind | count | rules |
|---|---|---|
| no Onshape evidence at all | 3 | `definition-field-type`, `missing-conditional-definition-field`, `unresolved-import` (structurally untestable — Onshape has no unresolved imports) |
| evidence recorded but weak or partial | 10 | `enum-parameter-not-exported`, `likely-undeclared-variable`, `lookup-table-form`, `precondition-unrecognized-statement`, `predicate-declaration`, `predicate-side-effect`, `typecheck-failed` (inconclusive), `unknown-namespace`, `unknown-std-symbol`, `unknown-type` (the three masked by a parse error in case 42) |

`fscript rules --json` does not export the evidence field at all, so this debt is invisible to
tooling; Phase 0 fixes that.

Behaviours v5 added without an Onshape observation (each ships today labelled "not tested in
Onshape"):

1. The `Expected a range` companion's position for an **inline** spec, and whether a constant used
   as bounds at several calls gets one companion per call (the documented limitation in `REVIEW.md`).
2. The **export closure** semantics: that a transitive `export import` chain satisfies
   `enum-parameter-not-exported`, and what the rule does for an enum from a resolved non-std import.
3. **Assignment targets**: the wording and severity for an undeclared bare target, and
   `assign-to-constant` for a std function/constant and for an imported constant.
4. **`likely-undeclared-variable`** in full — the rule, its heuristic, its wording.
5. The **version policy** question behind 3c (94 version-lowered corpus infos).
6. **Sketch coverage**: the 17 documented sketch symbols' valid calls, and which of the four error
   kinds in `tests/fixtures/fail/sketch_api_errors.fs` Onshape actually marks.

Standing "not covered / unresolved" items (`docs/GRAMMAR_AUDIT.md`, `tests/onshape/cases/tools/not_testable.md`):
case 12 (typecheck in Monitor mode), case 42 [A]–[C], case 31 [B] (`opExtrude` with 2 arguments),
check 14 (its own test file is buggy: a Query was passed where a Plane is required), the namespaced
import of another tab, the valid lookup-table form, and the convention-basis lints.

## 4. Phases

### Phase 0 — harness and baseline (no diagnostic change)

- `fscript rules --json`: export `onshape` evidence and the behaviour flags; a test pins the fields.
- `tools/onshape/`: `probe.py` (the D4 experiments), `check.py` (one check file → one record),
  `record.py` (`results.json` → `RESULTS.md`), `diff.py` (linter vs Onshape for a file or a
  directory), `priority.py` (rank rules by verification value: no/weak evidence × default-on ×
  corpus hits from `runs/p4`).
- Read the account's FeatureScript version; if it is not 3132, re-record the 17 checks (D5).
- Prove the harness end to end on a check whose result is already known (check 09 must reproduce
  its three recorded markers).

**Gate:** full test suite unchanged; `rules --json` carries the evidence; one known check
reproduces its recorded result; nothing in `crates/` changes behaviour.

### Phase 1 — verify the v5 debt

New check files in `tests/onshape/checks/` (next free numbers), each written for this repo:

| check | question |
|---|---|
| 16 | `Expected a range`: inline spec position; a constant used as bounds at two and three calls — one companion or one per call? |
| 17 | Enum export closure: `export import` chain (expect clean), plain import (expect the check-11 marker), enum from a second tab's resolved import |
| 18 | Assignment targets: undeclared plain and compound target (wording, severity, feature hiding); std function, std constant and imported constant as target |
| 19 | `likely-undeclared-variable`: undeclared lowercase read vs ALL_CAPS read vs unknown callee, with and without a non-std import |
| 20 | Version policy: re-run 09b and 11b at their old headers; binary-search the legacy `min`/`max` cutoff between 347 and 442 by header alone |
| 21 | Sketch API: paste `tests/fixtures/pass/sketch_coverage.fs` (expect no markers, feature offered) and `tests/fixtures/fail/sketch_api_errors.fs` (which of arity / argument type / unknown field / missing required field does Onshape mark, statically or at runtime) |
| 22 | `tests/fixtures/pass/exported_enum_parameter.fs` as the positive control for 17 |

Each result updates the registry evidence, `docs/RULES.md` and the golden test. A severity or
default changes **only** on recorded evidence, and then through the corpus gates.

**Gate:** golden tests; every flipped severity/default re-runs `same.py` and both mutation gates;
no covered rule keeps an "unverified" label.

### Phase 2 — ground truth (the methodological upgrade)

- **2a, corpus, read-only on live documents.** For a sample of the pulled models (stratified:
  files with linter errors/warnings, files with unresolved imports, clean files), open the model's
  own Feature Studio, read its notices, fetch its *current* source through the studio API and lint
  that same text. No writes, and imports resolve exactly as in production. Output: per-rule
  agreement — linter-only, Onshape-only, both — which is the first precision figure and the first
  gap list.
- **2b, mutants on std-only sources.** Mutating a corpus file and pasting it would drown the
  comparison in "module not found" noise, because its third-party imports cannot resolve in the
  verification document. So mutants are generated from the std-only sources — the 17 check files
  and `tests/fixtures/**` — written into a scratch studio, and compared with the linter on the same
  text. For each class: does Onshape report anything at the mutation line? That is true recall,
  replacing the self-referential number for the statically detectable classes.
- **2c, scorecard and gate.** `tests/onshape/differential/` holds the report and the raw captures.
  Every linter-only finding is classified (convention / false positive / fix); every Onshape-only
  marker either gets a rule or is recorded as out of scope.

**Gate:** the scorecard exists; no rule loses agreement against the previous round; no
unclassified disagreement remains.

### Phase 3 — close the standing "not covered" list

Case 42 [A]–[C] without the masking parse error; case 12 with Monitor on; case 31 [B]; check 14 with
its test file fixed (a Plane where a Query was passed); the namespaced import of another tab and the
valid lookup-table form (both need only a second tab, which is now cheap); the convention-basis
lints observed rather than judged. Items that genuinely need geometry (D10, std op definition maps)
are re-recorded as still not testable, with the reason.

**Gate:** every item in the list carries a verdict — confirmed / silent / runtime-only /
still not testable — and the registry says so.

### Phase 4 — complete the corpus with the authenticated session

`tools/corpus/UNRESOLVED_IMPORTS.md` lists 63 element ids the import map cannot resolve (26 under
16 external documents, 37 same-document tabs in 27 pulled documents). The pull API works with the
session cookie, so these are fetched directly; third-party documents that are gone stay recorded as
inaccessible.

Two details the existing tooling does not cover, and that this phase must handle:

- `gen_pull_scripts.py --docs` takes **document ids**, one per line, and reads every Feature Studio
  of each document's **default workspace** only. The 26 external ids therefore need their 16
  document ids extracted from `UNRESOLVED_IMPORTS.md`.
- The 37 same-document ids are in documents that *were* pulled, so the pull must have missed them:
  most likely they live in a workspace other than the default one, or they are not Feature Studios
  (an import can only name a Feature Studio). Diagnose each id first — enumerate the document's
  workspaces and element types — and only then extend the generator to walk all workspaces.

The harness reads the JSON back through `evaluate` instead of relying on the script's browser
download, so no download plumbing is needed. Then rebuild `corpus/import-map.json`, re-measure,
diff, re-run both mutation gates, and **re-triage `likely-undeclared-variable`** — its
0-true/3-false record exists only because those imports were missing.

**Gate:** unresolved sites drop; corpus errors/warnings reported before and after; the rule's
default is decided from the new triage list, not from the old one.

### Phase 5 — fold back, document, retire

Registry evidence, `docs/RULES.md`, `docs/GRAMMAR_AUDIT.md` (the "not covered" list shrinks),
`REVIEW.md` v6 section, README (drop "not tested in Onshape" wherever it no longer applies), and a
new `docs/onshape-<version>/` snapshot if the account's version moved. Then retire this file to
`docs/retired/v6-plan.md`.

**Gate:** full suite, fmt, clippy, `docs.rs` in sync.

## 5. Commands

```
cargo build --release
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                       # hermetic; never needs the browser

tools/onshape/probe.py                       # Phase 0 experiments (notices API? studio write?)
tools/onshape/check.py tests/onshape/checks/16-*.fs
tools/onshape/diff.py --corpus-sample 30     # 2a
tools/onshape/diff.py --mutants tests/fixtures --per-class 3   # 2b

python3 tools/corpus/gen_pull_scripts.py --docs /tmp/unresolved-dids.txt --out /tmp/pull   # document ids, one per line
python3 tools/corpus/gen_import_map.py
python3 tools/corpus/measure.py <tag> target/release/fscript [--import-map corpus/import-map.json]
python3 tools/corpus/same.py <reference-tag> <tag>
python3 tools/corpus/mutate.py --base corpus/dcowden-featurescript-fs --skip-dir-prefix std__ \
    --std onshape-std-library-mirror --out runs/<name> --cap 40 [--import-map corpus/import-map.json]
```

## 6. Risks and stop conditions

| risk | handling |
|---|---|
| Session expires | Phase 0 checks it first; if signed out, stop and ask the owner. Never touch credentials. |
| Free-plan limits | One document, no new documents; if Onshape refuses a write, stop rather than work around it. |
| Account version ≠ 3132 | D5: re-record the 17 checks before anything else; re-state `REFERENCE_VERSION` and the mirror gap in every record. |
| No notices API / no write API | Fall back to DOM reading plus the v4 paste method; budget about 4× per check and fewer checks per session. |
| Internal API changes | The pull script's endpoints are the app's own; if one fails, re-derive it from the page's network calls instead of guessing. |
| Runtime behaviour unobservable | A feature hidden by precondition analysis cannot be inserted (checks 09, 11): record "not observable", never infer. |
| Editor auto-indent corrupts code | Avoided by the API path; if pasting is needed, verify the round-trip (read the studio back and compare with the file) before trusting a result. |
| Third-party documents | Read-only, always. A write to a document that is not `fs-linter-verification` is a stop condition. |
| Time | Phase 2 is the expensive one; it is resumable per record and can be split across sessions. |

## 7. Out of scope

No linter behaviour changes without recorded evidence, and none without the corpus and mutation
gates. No browser or account dependency in `cargo test`. No re-pull of the whole corpus — only the
63 missing ids. No API keys, no credential handling, no writes outside the verification document,
and no attempt to make Onshape's internal API a supported interface of this project.
