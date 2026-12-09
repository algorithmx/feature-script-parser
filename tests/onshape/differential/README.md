# Differential scorecard: the linter against Onshape on the same text

Phase 2 of the v6 plan (`docs/retired/v6-plan.md`), 2026-12-07, account parser 3132. Two
comparisons, made with the harness of `tools/onshape/` and reported by `tools/onshape/differential.py`:

* **2a, precision, real code** (`2a-corpus.md`, `2a-corpus.json`): 49 Feature Studios of the
  corpus (18 with a linter warning, 12 with an unresolved import, 6 with infos only, 8 clean, 5
  of the Standard Library's own studios), stratified from the last measured run. Each was opened
  read-only — a locked page whose buffer the harness refuses to set — its notices read, its
  source fetched through the studio API and that same text linted with the std mirror and the
  import map (rebuilt in phase 4; the linter binary is named in the report).
* **2b, recall, mutants** (`2b-mutants.md`, `2b-mutants.json`): 90 mutants of 25 classes
  (`tools/corpus/mutate.py`, from `tests/fixtures/pass` and the clean check files), each set as
  the uncommitted buffer of the verification studio next to its base file.

No studio write was made for either. The reports hold no source text of third-party models; the
raw captures are under `runs/onshape/captures/` (`p2a-observe.json`, `p2b-mutants.json`).

## Result

| | count | outcome |
|---|---:|---|
| Onshape markers the linter does not report (2a) | 0 of 1 warning, 0 of 11 infos | — |
| Linter findings Onshape does not mark statically (2a) | 26 | all classified, below (33 before the hardening round: the std's history removed 7) |
| Mutants Onshape reports (2b) | 72 of 82 observable | the linter reports 72 (on another line for 5) |
| Mutants Onshape does not report (2b) | 6, and 4 controls | the linter reports 4 beyond Onshape static; 2 and the 4 controls are infos or nothing, as Onshape is silent |
| Mutants of a base Onshape could not analyse (2b) | 8 | left out (a red error in the base suppresses every semantic marker) |

The figure for 2a was 42 when the capture was first linted. Nine left the warnings by a decision
of the v6 round, each on recorded evidence, and are infos now: 6 `unused-declaration` (Onshape
marks an unused declaration from FeatureScript 1948 on, a version search on the text of check 26;
those studios are at header 1420, 708, 608 and 370) and 3 `likely-undeclared-variable` (the
triage after phase 4: every such name of the corpus came from an import, and Onshape marks none;
2 of the 3 resolve since). The 90 mutants of 2b re-linted with the final linter: 0 of 90 statuses
changed (`runs/mutation-p2b-v8`; again after the second session and the memory fix:
`runs/mutation-p2b-v13`, `-v14`; after the 2026-12-08 audit: `-v15`, 0 statuses and 0 field
changes).

## The 26 linter-only findings of 2a, by class

| class | findings | what follows |
|---|---:|---|
| import pins a microversion the corpus lacks | 16 | two studios at header 608 import a microversion of `Spur gear Feature Studio` older than the one pulled (another workspace, header 1576); the enum members were renamed since, and Onshape loads the pinned one. **The linter now says so itself**: with the microversion in the import map, `import-microversion-unverified` names the element, the version the import pins and the one the file holds. The pinned text is not reachable through the API (it serves the current source), so the findings stand |
| std copy version gap | 1 | the std at the file's header had that signature (`clusterVertexQueries` with 3 arguments at 347); the linter has one std copy. The std's own history — the arities and the definition fields of its exported functions (`data/std_name_history.json`, from the mirror's git log) — removes the other seven (`sheetMetalStart` at 1403, `createBendAttribute` at 975): the copy the linter reads is a later one. The one that remains is the mirror's fidelity: at 347 the mirror has `clusterVertexQueries` as a private function of two arguments, so the history cannot confirm the overload Onshape's std had |
| beyond Onshape static, true at run time | 4 | a misspelt `archLengthParameterization` (twice), `plane(Plane)`, `return undefined;` of a typed function |
| beyond Onshape static, doc-derived | 4 | `missing-conditional-definition-field` (3), the default of an `isAnything` parameter (1) |
| documentation inaccuracy | 1 | `holeDefinition.faceNames` (GRAMMAR_AUDIT D10) |

No rule loses agreement: the one finding both sides report (`expected-type-declaration`) is still
both; nothing is unclassified.

The linter's infos where Onshape has none, in the rules the v6 round decided on: `unused-declaration`
(6, see above), `unresolved-import` (8 sites in 6 studios, every one an import of a document the
session cannot read: Onshape shows no notice in the committed studios), `likely-undeclared-variable`
(1), beside 124 infos of the older rules (`bound-spec-legacy-minmax` 71, and the relaxed
unknown-name infos of files with an unresolved import).

## Open items

* **Pinned microversions.** 16 of the 26 findings would go away if the corpus held the microversion
  each import pins. The linter now names the mismatch itself (`import-microversion-unverified`,
  with the microversions read from the session: every imported tab of the corpus is pinned at an
  older version than the corpus holds), but the pinned text is not reachable: Onshape's API serves
  the current source of an element, and `?microversionId=` and `?revisionId=` are ignored. The
  findings stand until the corpus holds the pinned versions.
* **Inaccessible documents (403).** 25 import sites in the whole corpus (8 in 6 of the observed
  studios) name a document the session cannot read (`tools/corpus/UNRESOLVED_IMPORTS.md`); they
  stay unresolved, and the linter says so per file.
* **The std copy's version.** Definition fields and signatures are compared with v2960 (the
  mirror) for files written against other versions; the name history
  (`data/std_name_history.json`) covers names only.
* **Run time.** The definition-map rules and the default of an `isAnything` parameter were never
  seen at regeneration: that needs a feature inserted in a Part Studio (the registry says "still
  not testable" for the two definition-map rules).
