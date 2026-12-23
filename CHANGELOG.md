# Changelog

The changes of each round, newest first. The rules' behaviour is documented in
[docs/RULES.md](docs/RULES.md) (generated from the registry), the discrepancies with the
documentation and with Onshape in [docs/GRAMMAR_AUDIT.md](docs/GRAMMAR_AUDIT.md), and the
memory audit in [docs/MEMORY_AUDIT.md](docs/MEMORY_AUDIT.md).

## A gate that can be watched (2026-12-23)

The owner stopped, by hand, a wait of nine hours on a corpus measurement. Two background loops of
the session waited for a line the measurement script never wrote where they looked, and the gate
they waited on printed nothing between its headings. The measurement itself had finished in
440 seconds. The gate, the measurement and the mutation tool now say what they are doing while
they run, and a step has an end.

* **`tools/step.py` runs a command where it can be watched.** The command's output is written as
  it comes; every 20 seconds a line says how long the step has run, the CPU time of its processes
  and its last line, and a step with neither output nor CPU since the previous line says so. At a
  time limit (`FS_STEP_TIMEOUT`, two hours; `0` is none) the command's whole process group is
  stopped, its last lines are repeated, and the exit code is 124. The command runs in a session
  of its own and ends when the runner ends, however the runner ends. Seven tests under
  `tools/tests/`: among them that the output arrives during the run, and that a killed runner
  leaves no command behind.
* **Every command of `tools/gate.sh` goes through it**, and each heading carries its time. The
  step "the tools' own tests" runs the runner's tests beside the corpus tools'. The corpus
  measurement (`tools/corpus/measure.py`) names each of its six sets before it lints it and gives
  its duration after; the mutation tool (`tools/corpus/mutate.py`) counts the base copies and the
  mutants it has linted, at most one line in five seconds. No report, digest or exit code of a
  passing gate changed. The step measurement of the release binary as it stands, run watched,
  took 431 s: the corpus is identical to `v22` / `v22map`, the four mutation suites to theirs.
* **A wait is bounded.** A loop that waits on a long run carries a time limit and reads the run's
  output while it waits; the condition is checked once by hand before the loop runs. The step
  measurement script (`runs/p3/measure.sh`, not tracked) writes its last line,
  `measure <step>: done in N s`, to its log and to its output alike, and names the steps that
  failed.
* **Close-out (2026-12-23).** On the owner's request the whole of `master`, 45 commits past
  `origin/main`, was pushed to `origin/master`; `main` was left where it was. The quick gate
  passed on the watched gate's tree (`16eb947`) in 3 min 50 s: 402 tests in debug and 402 in
  release, none ignored; the fuzz gate; the corpus tools' 9 tests and the runner's 7; 95
  recorded checks verify. A figure is corrected: the fifth round's record said 404 tests in
  release; every gate log under `runs/p3/` holds 402 in both profiles (354 at `44964d0` and 48
  added).

The follow-up of Phase 3's fifth round, on the owner's direction to settle its open decisions by
experiment. The browser was signed out, so the two live probes wait as pending checks (below);
the decision that recorded evidence settles is taken.

* **`return` in a predicate is refused, as Onshape refuses it.** New rule `predicate-return`
  (Error): a `return` in a predicate's body, or in the precondition of a function, red at the start
  of the statement with Onshape's wording, "Return statements are not allowed within predicates or
  preconditions." (check 58b). It is the third of the family of `predicate-declaration` and
  `predicate-side-effect`. A lambda or a function expression written inside a predicate keeps
  `return`; a feature precondition keeps the feature pass's `Unexpected statement type (return)`.
  The rule's other forms are read from 58b's wording and from the checks of its siblings: pending
  check 59 is each of them.
* **What moved, and what did not.** Eight probe cases gain the error, each a predicate holding
  `return`; so does check 58b. The corpus (`v22` / `v22map`) and the four mutation suites are
  identical to the baselines, the other 186 check and case files, the other 71 fixtures and the
  233 examples to the previous build.
* **Pending, for a signed-in session.** Check 59 (`tests/onshape/pending/59-predicate-return-forms.fs`):
  the forms of the statement. Check 60 (`60-predicate-draws-runtime.fs`): whether regeneration
  executes a predicate's drawing statements, which decides whether the 2D pass follows predicates
  (decision 1); it needs the scratch-tab route of check 55. Until then a predicate's body is not a
  unit the pass follows.

## The fact spine: one folder, one resolution, one discovery of a feature's parameter specifications (2026-12-22)

Phase 3's fifth round: the four fact-spine items of
[Refactor_PLAN.md](Refactor_PLAN.md) section 6 (Layer 1, spine Phases 3–5), executed as the steps
of `PHASE3_PLAN.md` in the order its review gives: 1, 2, 3, 6, 9, then 4b, 5, 7a, 7b and 8;
then, after the live session of 2026-12-22, the second half of 7b (a pipe's bound spec) and
4a. No rule, severity or message changed, and no baseline moved.

* **One constant folder (`ConstEval`).** It folds enum members and `undefined`, a ternary, the six
  comparisons, `&&`, `||` and `??`, `%` and `^`, and the element of a known array at a whole
  index. The operation pass folds its literals through it (`StaticVal` keeps the IDs, the queries
  and the flow state only), the bounds pass reads the numbers of a range through it, and the 2D
  pass folds more of what a loop draws. An ID built from a constant (`const n = id + PART`) is
  read as the ID it is, so a body query through it is followed (`operation_relations.fs`: two
  `invalid-operation-body-query`). The folder and the interpreter read a table of 43 expressions
  alike and refuse the same 10 (`Evaluator::local`, kept for that test alone).
* **One resolution of a callee (`CallGraph`).** The 2D pass's profile flow runs on the call
  graph's units: named functions, functions a constant holds and lambdas, never a predicate (the
  review's recommendation; no live check says a predicate draws). The inline chain checks read a
  body wherever it is declared, nested or held by a constant, and resolve each callee
  where it stands: shadowed by the declarations of a unit whose body holds the position, so a
  nested function's parameters are in scope in that function alone (step 4a; Onshape, check 57).
  A helper summary is read once per body, by the call graph's own test of uniqueness, and a
  function a constant holds is a helper.
* **One discovery of a feature's parameter specifications (`PreconditionFacts`).** Every
  specification site is recorded with what it establishes: its kind, the parameter, an element of
  the parameter or a member of one, whether it surely runs, is negated, or stands in a predicate
  the precondition calls. The bounds pass validates the quantity sites from that record, once per
  specification and where Onshape's analysis reads them: at a call and through a pipe, whose
  receiver is the parameter (checks 56 and 56b: Onshape analyses a pipe's spec as a call's,
  marker for marker), not through a predicate the precondition calls, not on the loop variable
  over an array parameter. The call check leaves a pipe's spec to the bounds pass as it leaves
  a call's. The
  feature pass takes each parameter's kind from the shared classifier (`facts_ir::applied`,
  `module_predicate`, `is_predicate`): its own list of quantity predicates and its own copies of
  the `isAnything` and predicate conditions are gone, and a control holds the two readings to one
  kind per specification.
* **`FunctionDimSummaries`** is the scope pass's own: `scope::check` returns nothing.
* **What moved, and what did not.** Seven probe cases report a finding they did not report at
  the head commit `44964d0`, each as the plan predicted: `a1d_const_number_delete` and
  `a1e_binop_number_delete` an `invalid-operation-body-query` (step 2), `g14_inline_in_const_fn`,
  `g14b_const_fn_draw`, `g1_nested_param`, `g1c_nested_param_vector_only` and
  `g15_lambda_param` a `sketch-polygon-self-intersection` (steps 4b and 4a). One fixture gained
  a feature for the step 2 reading. The other 72 probe cases, the corpus reports (`v22` /
  `v22map`), the four mutation suites and the seven recorded outputs are identical to the head
  commit's build. The fixtures, the 187 check and case files and the 233 examples are pinned by
  the gate's tests, and from step 5 on were also linted in `--std` and in `--no-std` after each
  step, with no difference from one step to the next.
* **Guardians.** 48 tests were added (402 in debug and 402 in release, 354 at `44964d0`; none
  ignored). Each step's conditions were mutated one at a time against them: 9 in step 4b, 9 in
  step 5, 29 in steps 1, 2, 3 and 6 together, 13 in 7a, 14 in 7b and 16 in its second half, 27
  in 8 and 9 in 4a. Five survivors are kept on purpose and are listed in `Refactor_PLAN.md`
  section 6, four conditions that rested on nothing were removed (one in step 4b, two in the
  second half of 7b, one in 4a), and every other mutant is caught, several after a control had
  been corrected or widened.

## Run time without Monitor, and what regeneration makes of profiles that touch (2026-12-21)

The second half of the live session of 2026-12-21: Layer 4.3's third point of
[Refactor_PLAN.md](Refactor_PLAN.md), decided on evidence. Check 55 is the first run-time record.
No rule or severity changed; two registry notes gained their run-time evidence, and the harness
gained a channel to run time.

* **Run time without Monitor.** The probe's text is committed to a scratch Feature Studio of the
  verification document, a scratch Part Studio is created from the same menu, the studio's
  features are found in the Part Studio's tool search and inserted, and the Part Studio's notices
  panel is read after regeneration as a Feature Studio's is. A probe reports through `regenError`
  (the panel shows the first 300 characters of a message) and through the names of the bodies it
  makes. Both scratch tabs are deleted by element id afterwards; the document holds exactly the
  elements it held before, and Feature Studio 1's source is unchanged (the document's microversion
  moved with the scratch tabs). The three run-time questions in `tests/onshape/pending/` can be
  taken this way.
* **Profiles that touch are two regions.** Nine sketches, each on its own plane, were counted,
  measured and extruded. Two triangles at one vertex, a vertex of one loop on the edge of another,
  collinear edges overlapping on part of their length, one crossed loop, tangent circles, and one
  polyline that returns to a vertex of its own path: each is two regions with their exact areas,
  and none fails to regenerate. Extruded together they give two bodies where the regions touch at
  a point and one where they share an edge (as two squares beside each other do).
* **The one shape that fails is a hole pinched to the boundary.** A triangle inside a square
  touching the square's edge is two regions (the square minus the triangle, and the triangle);
  the square minus the triangle does not extrude alone (`@opExtrude: EXTRUDE_FAILED`), though the
  two extrude together into the whole square.
* **What this decides.** `first_self_intersection` stays as it is: a collinear overlap or a vertex
  on a non-adjacent edge is valid to regeneration, and neither is reported. A crossed loop drawn
  as one sketch is two regions that each extrude: `sketch-polygon-self-intersection` keeps its
  claim for what it reads, a section table of a loft, where regeneration fails (ORCA A2), and its
  note says so. The pinched hole is a finding the linter's point tables do not model (a region
  with an inner loop touching the outer one): carried over.
* **An Id joined with `~` is a string.** `qCreatedBy(id ~ "x", EntityType.BODY)` is an execution
  error at run time, and the Part Studio's compile of the feature's module warns "No matching
  function for qCreatedBy(string, EntityType (string))" at the line, where the Feature Studio's
  editor shows nothing. The linter's `call-argument-type` warning there was right; its row says
  so now.
* **Onshape-only, not implemented.** A function named as a value (`const ev = cond ? evArea :
  evVolume;`) is yellow "Cannot reference function evArea as a variable." in the editor.
* **The cleanup tool had two defects, found by its own checks.** The document has had no Assembly
  since before 2026-12-13, so the guard that required all three permanent elements in the
  inventory could not pass; it now requires those the document holds. The delete called the
  document API's `/documents/…/e/{eid}`, which answers 404 and deletes nothing, and took the 404
  for "already gone"; the Element API's delete is used now, and the element list read after the
  call decides. Eight tests in `studios.test.mjs`.
* **Records.** `55-pinched-profile-runtime.fs` (its static run and its run-time record, of the
  same bytes); `results.runtime_run` and `check.py runtime` to record a capture of a scratch Part
  Studio; `record.py` renders it; 90 recorded checks.

## Refactor phase 3, third round: a declaration beside an import of the same name (2026-12-21)

Layer 5.1's Onshape probe of [Refactor_PLAN.md](Refactor_PLAN.md), made live: twelve checks,
54a-54l, at the account's parser 3149. `duplicate-imported-top-level` reports more and reads the
version of the import; `unused-declaration` and `unknown-enum-member` follow it at a name that
collides. The schema and the severities are unchanged. The corpus is identical to the `v22` and
`v22map` baselines: no third-party studio redeclares a name its import has at the version it
names.

* **A declaration beside an import of the same name is a duplicate, whatever it is.** An enum, a
  type, a constant or a feature definition beside an imported constant, enum, type, function or
  predicate: red "Duplicate top level symbol name 'X'" (the fifteen cells of enum, type and
  constant against the five kinds were each observed). The rule reported a constant beside a
  constant alone and exempted the rest, on a note that Onshape is silent for them.
* **A function or a predicate beside an imported value is a duplicate too.** `function tag(...)`,
  `function opPattern(...)`, `function fCuboid(...)` beside the feature definition or the operation
  the library holds in a constant: the same error, not an overload. The library's source tells a
  declared function from a constant that holds one: `callable_values` in `std_index.json` (143
  names), read with the other two keys by `extract_std_index.py --reexports` and checked by the
  gate. A function beside an imported predicate, and a predicate beside an imported function:
  "Function 'X' cannot share name with any other toplevel". A function beside a declared function
  and a predicate beside declared predicates overload them and stay silent about the name; so do
  operators.
* **The version of the import decides, not the header.** A collision needs a library that exported
  the name at the version each import names: `geometry.fs` at 638.0 has no `extendSurface` (first
  exported at 1112), under the header 3132 as under 638. That is why two corpus studios at header
  638 (`extend-surface.fs`, `measure-distance.fs`) are silent: the std's history, not an exemption.
* **A colliding declaration is unused, and its enum has the import's members.** Onshape marks
  "Unused declaration: X" beside each such declaration that is not exported, though it is
  referenced; the linter did so for the constant it reported alone. A local `enum BodyType` beside
  the std enum: `BodyType.SOLID` is valid, `BodyType.LOCAL_ONLY` "Invalid enum access".
* **Two fixtures had drifted from their Onshape sources.** `enum_members.fs` had renamed case 33's
  enum to `Color`, a type of `common.fs`, which makes the declaration a duplicate: the original
  `C33Color` is back. `onshape_checks_01_09_accepted.fs` imported `geometry.fs` where its sources
  import `common.fs`, and so put `export function tag` beside the library's `tag`: it imports
  `common.fs` again. Three older tests that pinned the exemption (a std operation, a body producer
  and a feature definition named like a library feature) expect the duplicate now.
* **Not reported, Onshape-only.** At the uses of a colliding name Onshape adds "Multiple
  declarations for X." (red beside an imported enum; yellow beside a type and at the call of a
  local function named like an operation) and, beside a type, "Expected constant or enum: X",
  "Variable X not found." and "Multiple different type declarations for X.". They stand in
  `results.json` (checks 54i, 54j, 54l) for a later round. `var` at the top level: Onshape's whole
  message is recorded (check 54k); the expecting set of the second and later such line lacks
  `'import'`, which the linter's one text does not follow. A module importing two versions of the
  std did not settle in the editor, so mixed versions are not observed.
* **The session.** The account's parser is 3149 still (Onshape build `1.225.1001599`), so no
  recorded check was re-run. The session began signed out; the owner authorized the agent in
  writing to sign in with the password of a file of theirs, which was shown nowhere
  (`tests/onshape/PROBE.md`). No document write: the committed source's microversion is the same
  before and after.
* **Verification.** Nine guardians in `duplicate_imported_top_level.rs`, each asserted equal in
  `--std` and `--no-std`: eight report a change and fail on the previous source; the ninth, the
  overload control, passes on both. The rule fixture lists the unused declarations beside the
  duplicates, in both modes. 354 tests in debug and 354 in release, none ignored, with the std
  copy; the 89 recorded Onshape checks (`check.py verify`, the golden test); the corpus identical
  to `v22` / `v22map`; the seven recorded outputs (the five ORCA snapshots and the two delivered
  files) byte-identical to the previous source's build.

## Refactor phase 3, second round: a query carried by a `var`, and what a helper ends for its caller (2026-12-14)

Phase 3 of [Refactor_PLAN.md](Refactor_PLAN.md), layer 3.3 carried two steps further. No rule,
severity or schema changed; `invalid-operation-body-query` reports two more shapes. The corpus is
identical to the `v22` and `v22map` baselines: nothing was added and no false alarm appeared. A
scan of its 696 files finds no function that passes a parameter's bodies to `opDeleteBodies` or as
the tools of a `SUBTRACTION`, and none of its 280 `var`-held body queries names a body that had
stopped existing before its use.

* **A query carried by a `var` is followed, when the `var` was given its value once.** `var body =
  qCreatedBy(a, EntityType.BODY); opDeleteBodies(..., { "entities" : body }); opTransform(..., {
  "bodies" : body })` was clear before: a use that reads a `var` had no sites to check. A `var`
  written exactly once, before the use and on a path that leads to it, holds there what it was
  given, so the bodies that value names are checked at the use and reported on its line:
  (“`body` holds the query of id + "a", a body opDeleteBodies deleted before this use, so the
  query is empty at regeneration”). The value is read through a union, a filter and other `var`s
  given once. A `var` given another value anywhere (a branch, a loop, a function of the body that
  assigns to it) is not read, nor a value given after the use or in a branch that may not run.
* **What a helper deletes or consumes of the bodies it is given ends them for its caller, where
  the helper does it for certain, itself or through another helper.** `function cutWith(context
  is Context, id is Id, targetId is Id, toolId is Id)` with a `SUBTRACTION` of `qCreatedBy(toolId,
  EntityType.BODY)` at its top level consumes the caller's tool body: a later `qCreatedBy` of it
  in the caller is a finding now, as it is after a helper with a top-level `opDeleteBodies` of
  the parameter's bodies, after one that does it in `for (var bodyId in bodyIds)`, and after a
  helper that only hands the bodies on to either of those (`function removeTwo(...) {
  removeOne(..., first); removeOne(..., second); }`). Certain means: at the helper's own top
  level after no `return` or `throw` that depends on a condition, or once for every element of
  an array it loops over with `for`-`in` and nothing that cuts an iteration short; the query is
  the parameter's `qCreatedBy` or a `qUnion` that has it (a filter or an intersection would name
  only some); and the helper assigns neither the parameter, nor an element of it, nor the loop
  variable over it. An index loop (`bodyIds[i]`), an operation in a branch, a conditional exit
  ahead of it and a reassigned parameter leave the caller unreported.
* **Records.** Two fixture cases in `operation_relations.fs`; the registry's row for the rule says
  what is and is not carried. An ID with a part built at runtime (`id + ("one" ~ i)`) is outside
  the model, as before: neither the body made under it nor its end is read.

## Refactor phase 3, first rounds: bodies that stop existing, helpers read to their end, the library's re-exports, and the station of a section table (2026-12-14)

Phase 3 of [Refactor_PLAN.md](Refactor_PLAN.md): layers 3.2, 3.3 and 5.1, and two of the three
points of 4.3. No rule, severity or schema changed; one rule reports more and three less. The corpus
moved to the `v22` and `v22map` baselines for it: four findings removed, none added.

* **A body that stopped existing is not found.** `qCreatedBy` of a body that `opDeleteBodies`
  deleted before the query, or that a `SUBTRACTION` or `SUBTRACT_COMPLEMENT` consumed as a tool
  (`keepTools` off), is a finding now under `invalid-operation-body-query`: the query is empty at
  regeneration. Both hold whatever the geometry is, on a path that leads to the query and inside
  the branch or loop that does it. The later tools of a `UNION` are not reported: `geomOperations.fs`
  says a `UNION` merges the tools that intersect or abut, and each merged group keeps the identity
  of its earliest tool, so whether a later tool survives is geometry. The runtime failure of the
  two reported forms rests on the library's documentation; regeneration was not observed on them.
* **A helper is read once everything it calls is.** The summaries are computed in one pass over the
  call graph's order (callees before callers), so a chain of helpers of any depth is read to its
  end; three helpers deep ended unresolved before, after two fixed passes. A helper that calls
  itself, directly or through others, has no summary and stays opaque. The `Context` and `Id`
  parameters are found by their types at any position (by name without a type), where positions
  0 and 1 were assumed. A helper that returns a `Query` (`return qCreatedBy(bodyId,
  EntityType.BODY)`) hands its caller the body it names, and the query is checked wherever the
  caller uses it. A body returned through `const first = ids[0]; return first;` is known for the
  helper's first body, as `return ids[0]` already was. `for (var tid in toolIds)` in a helper makes
  `toolIds` a parameter whose bodies the caller must have made before it calls. A helper that
  performs no operation, hands its `Context` to nobody and defines no nested function makes
  nothing: a call of it no longer masks what lies under the caller's ID, and it is not counted as
  an opaque operation helper.
* **`--no-std` sees what `--std` sees.** `std_index.json` records what the library's source tells
  and its documentation does not: every module of the source (265) and what each one re-exports
  (91 modules). Under `--no-std` a symbol is visible when its module is imported, or re-exported
  by one that is, and so on. Before, `common.fs` and `geometry.fs` were read as importing the
  whole library and every other module as importing nothing of what it re-exports. A module that
  the documentation does not list and the source has (55 of them, among which `pattern.fs`) is no
  longer `unknown-std-module`. On a matrix of every umbrella of the library imported alone against
  one documented symbol of every documented module (19,158 comparisons), the two modes disagreed
  on 818 and now agree on all of them. The re-exports are read from the Standard Library copy by
  `extract_std_index.py --reexports`, and the gate checks the record against the copy.
* **A section table's station is read, not guessed.** The station is the one key with a numeric
  value or, where a map has several, the only one whose value differs between sections: a number
  that comes first and never changes (`"scale" : 1`) was read as the station, and its equal values
  reported `loft-section-duplicate-station` on every section. A station may be a length
  (`"position" : 5 * millimeter`), where before only a bare number made a table a section table.
  `loft-section-tight-spacing` is read in millimeters only where they are known: stations written
  as lengths, or bare numbers the module multiplies by a length unit where it uses the key
  (`secs[i].position * meter`: 1000 millimeters per unit). A bare number is assumed to be in no
  unit: a table in meters is no longer reported as sections 0.005 mm apart, and a table whose key
  the module never multiplies by a unit gets no advisory.
* **What stayed as it was, and why.** The documentation lists 49 symbols the source on record
  does not have (`hertz`, `JOINT_K_FACTOR_BOUNDS` among them); for them `--no-std` goes by the
  documentation and `--std` by the source, and four comparisons of the wider matrix still differ
  there. A `UNION`'s own ID keeps its finding, and a helper's effect is still concluded only from
  what its body records exactly. A query carried in a `var` is still not followed to the bodies
  it names, and what a helper deletes or consumes is not yet carried to its callers. Two
  non-adjacent edges that overlap on one line, and a vertex lying on a non-adjacent edge, are still
  not detected: before reporting them, what Onshape makes of a profile pinched to a point needs
  evidence.
* **Verification.** Nineteen guardians: six in `body_lifecycle.rs`, seven in
  `helper_summary_reach.rs`, four in `std_reexport_parity.rs` and two in `geometry2d_guardians.rs`.
  The sixteen that report a change fail on the previous source and pass now; the three controls
  pass on both. The failing fixture `geometry2d_profiles.fs` gained a table with stations written
  as lengths, and the clean one a table whose first number never changes. Four older tests had
  modelled an opaque
  helper as an empty function, which is now read to do nothing; they use a helper that calls
  itself or has two overloads. The fixture `operation_relations.fs` gained the two new findings.
  The third-party corpus lost the four `unknown-std-module` infos and gained nothing; the five
  recorded ORCA snapshots and the delivered examples are byte-identical. The complete gate passed
  on the final tree: 340 tests in debug and 340 in release with none ignored, the 77 recorded
  Onshape checks, both `v22` corpus baselines, the four mutation suites and peak RSS 167,556 KiB.

## The live session of 2026-12-13: parser 3149, and what `+` and `-` take (2026-12-13)

A live Onshape session through the harness: 78 buffer runs of the verification document's
Feature Studio and no commit (its committed source has the same microversion before and
after). One rule reports more (`unit-dimension-mismatch`); the corpus stays at `v21` and
`v21map`.

* **The account's parser is 3149, no longer 3132.** By the project's rule for a moved parser,
  the 76 recorded checks were re-run before any new work: 75 read as recorded, notice for
  notice. Check 46c reproduced its three recorded notices and gained three more, because the
  scratch tab it imports was deleted after the checks of 2026-12-08: the environment, not the
  parser. Every check now has a run on record at 3149, and the session gate's reference version
  is 3149. The checks keep their 3132 headers: the documentation index and the std snapshot on
  record are 3132, and so is `rules::REFERENCE_VERSION`.
* **Onshape marks no sum of mismatched operands** (new check 53): a bare number added to a
  quantity, in either order, as `theta += 2 * PI` and in a top-level constant; a `Vector` with
  a quantity or a bare number. It evaluates no top-level constant while it compiles. Every
  finding the linter makes on these lines is therefore beyond Onshape static.
* **A `Vector` is not added to or subtracted from a scalar.** `vector.fs` declares `operator+`
  and `operator-` for two `Vector`, and `units.fs` for two `ValueWithUnits`: `WORLD_ORIGIN + 1`,
  `vector(1, 2, 3) * meter + 10 * millimeter`, the compound forms, and a helper's sum reported at
  its call are findings now, unless the module declares a binary operator of its own. A `var`
  carries a dimension and no type, so one set from a vector that only a declaration typed is not
  read. Regeneration was not observed: the finding rests on the library's declarations.
* **The two `decalUtils.fs` findings are a true positive in a branch the library never
  reaches.** `getDecalUvSpacePosition` has shipped with `theta += 2 * PI` since version 2241.0
  (January 2024). Its only caller inside the library, `isDecalNearPlanarFace`, takes the
  function's planar branch, so the cylindrical branch with the sum runs only where user code
  calls the exported helper directly, and no corpus studio does. That is how a sum with no
  operator has shipped for two years. Regeneration was not observed on these lines.
* **Verification.** The guardian fails on the previous source (none of the nine sums reported)
  and passes now; the fixture gained three expectations; the Standard Library keeps its two
  findings; the five recorded ORCA snapshots and the delivered examples are byte-identical; the
  corpus is identical to `v21` and `v21map` in both modes. The complete gate passed on the final
  tree: 321 tests in debug and 321 in release with none ignored, the 77 recorded Onshape checks,
  both `v21` corpus baselines, the four mutation suites and peak RSS 167,648 KiB.

## Refactor phase 2: the shared semantic spine (2026-12-13)

Phase 2 of [Refactor_PLAN.md](Refactor_PLAN.md): layers 1 and 2.2–2.3. No rule, severity
or schema changed. The rules below report what they could not see before, and the corpus moved
to the `v21` and `v21map` baselines for it: six findings added, none removed.

* **One walk gives a value its type and its dimension.** What used to be two recursive walks
  (`infer_depth` for type tags, `infer_dim_depth` for dimensions, each blind to the other) is
  one: `StaticType` carries the type an `is` test can tell, the physical dimension and, inside a
  function read for its callers, which parameters' value it is. `call-argument-type` and
  `return-type-mismatch` therefore see arithmetic (`0 * millimeter` is a `ValueWithUnits`, no
  longer an untyped value), an element of a uniform vector (`WORLD_ORIGIN[0] + 1` and
  `X_DIRECTION[1] + 1 * millimeter` are reported), a call of a function of the module (the type
  its declarations agree on) and what a feature's precondition established for
  `definition.<p>` (`definition.wall + 5` is reported).
* **A variable is read as what its last assignment gave it.** A `var` keeps the dimension of its
  initializer and of each assignment before a read, `+=`, `*=` and `/=` included. A construct
  whose parts may not run (a branch, a loop, `try`, the right side of `&&`) leaves the outer
  variables it assigns unknown, a branch does not see what a sibling assigned, and a nested
  function uses an enclosing variable's dimension only where nothing ever assigns it.
* **A call is checked against what its callee does.** Each called function of the module is read
  once as its callers see it (`FunctionDimSummaries`, over the call graph and to a fixed point
  across call cycles): per parameter the dimensions its value is added to, and the pairs of
  parameters it adds to each other, from code that surely runs only. The cross-helper case of the
  first ORCA false clear is closed: `vector(0, 0, 0)` passed to a helper that adds `origin` to
  it is reported at the call, under `mixed-unit-vector` or `unit-dimension-mismatch`, when every
  overload of that arity fails. A wrapper requires what every overload of a name requires.
* **The Standard Library's vector dimensions are data.** `norm`, `squaredNorm`, `dot`, `cross`,
  `angleBetween`, `zeroVector`, `normalize` and `perpendicularVector` give their result the
  dimension their own definitions make of the arguments (`units::ResultDim`).
* **The fact spine.** `facts_ir.rs` builds, once per file before any body is walked, the call
  graph (each callee resolved the way the module sees it) and what the preconditions establish;
  `const_eval.rs` is the one constant folder, with `units::canonical_unit` the one place a unit
  becomes its dimension and factor. The 2D pass reads its points and stations from it: its own
  number and length folders and `length_unit_mm` are gone. A declaration of the module hides a
  Standard Library constant of the same name.
* **What stayed as it was, and why.** `definition-field-type` checks literal values only: the
  Standard Library itself passes `2 * PI` to `opRevolve.angleForward`, which it documents as
  `ValueWithUnits` (`primitives.fs`), so a computed value is not held to the documented type.
  The documented vector contracts (`plane(origin: LengthVec, …)`) are not reporting rules,
  because the library's own source does not keep them. `ZERO_VECTOR` is not known to the walk:
  it does not exist in the Standard Library.
* **The corpus.** Nothing removed in either import mode, and the model reports did not move. Six
  findings were added, the same two lines in each of the three reports of the std copy:
  `unit-dimension-mismatch` at `decalUtils.fs` 234 and 236, where `theta` (the angle `atan2`
  returns, `units.fs:897`) gets `2 * PI` added to it and subtracted from it while `operator+` is
  declared for two `ValueWithUnits` only (`units.fs:558`). A library issue by its own
  declarations, in a branch the library itself never reaches (the session of 2026-12-13,
  below). The first corpus review of this phase found four ways the new walk would have been
  wrong, each fixed
  before the baseline was taken: a `ValueWithUnits` satisfies `is map`; a computed definition
  field is not held to the documented type; a function of the module that overloads a Standard
  Library name has the type both agree on; and a parameter the feature's body assigns keeps no
  precondition fact.
* **Verification.** 15 guardians in `static_type_dims.rs`: the 12 positive ones fail on the
  phase-1 source, the 3 controls pass there, and all 15 pass now. One fixture gained the finding
  the broader rule makes (`definition.len + 1` in a precondition), and the Standard Library's
  pinned set gained the two above. Proofreading the new code found three latent defects, each
  with a guardian that failed before its fix (one of them the fifteenth above): a call cycle
  that closes through the unit read first left that unit unmarked; a wrapper took the
  requirements of every overload of a name, which reported calls that are fine; and the constant
  folder read a module's own `meter` as the Standard Library's. The five recorded ORCA snapshots
  and the delivered examples give byte-identical output to the phase-1 build (snapshot 123 keeps
  its 15 warnings, five of them `mixed-unit-vector`; snapshot 153 and the delivered examples stay
  at 0 / 0 / 0). The complete gate passed on the final tree: 319 tests in debug and 319 in
  release with none ignored, the 76 recorded Onshape checks, both `v21` corpus baselines, the
  four mutation suites (the operation one with complete recall) and peak RSS 167,584 KiB
  (167,248 before the refactor). One lint process over the mapped models takes 6.0 s where the
  phase-1 build takes 5.9 s (five runs each, alternating).

## Refactor phase 1: immediate correctness (2026-12-13)

Phase 1 of [Refactor_PLAN.md](Refactor_PLAN.md): layers 2.1, 3.1 and 4.1–4.2. No rule, severity
or schema changed, and the third-party corpus is identical to the `v20` and `v20map` baselines.

* **Unit dimensions are exact.** A dimension is four base exponents (`DimVec`: length, angle,
  mass, time) instead of a name with everything else lumped together. `unit-dimension-mismatch`
  now tells apart what it used to merge: `kilogram + second`, `newton + pascal` and a velocity
  plus a bare number are reported (each throws at regeneration; `units.fs` requires
  `lhs.unit == rhs.unit`), while `kilogram + gram`, `newtonMeter + joule` and
  `(2 * meter) / (1 * second) + 1 * meter / second` stay clean. A product or quotient adds or
  subtracts the exponents, and every unit carries its factor to SI.
* **Helper-returned IDs are concluded.** The opaque prefix a helper's own call pushes no longer
  masks what that call is known to produce: `qCreatedBy` on a UNION a helper made under a
  sub-ID of the `Id` it was given, and a UNION that targets a body a helper returned, are
  reported. An opaque helper given a shorter ID still masks that ID, and what else may lie
  under a call's ID stays unknown.
* **The 2D checks follow the values.** A literal array is a profile only where its values reach
  a closed `skLineSegment` loop: as an argument, through aliases, `append`, or a helper that
  hands it on. An unrelated 2D table beside a loft (hole centers, spline waypoints) is no
  longer checked as a polygon. Callees are resolved through the module (the Standard Library
  through the namespace it was imported into, and piped calls), and the pairwise-loft advisory
  reads a union helper from its body instead of from its name: a helper that only unions is
  recognized under any name, and one named `*_unionBodies` that subtracts is not a union.
* **Verification.** Each new guardian fails on the previous source and passes now: the
  dimension guardian (three findings, none before), the helper-summary guardian (none before),
  and three 2D guardians (two false positives on tables beside a loft, a missed union helper,
  an advisory on a subtracting helper, and missed namespaced and piped calls, all before). The
  complete gate passed: 592 tests in debug and release with none ignored, the 76 recorded
  Onshape checks, both `v20` corpus baselines, the three recorded mutation suites and the
  operation/semantic one (complete recall), and peak RSS 167,248 KiB. The five recorded ORCA
  snapshots give the same diagnostics and the same coverage as before, the opt-in advisories
  included, and the delivered examples stay at 0 / 0 / 0.

## Example-round remediation (2026-12-11)

All eleven root causes from the FeatureScript example rounds are fixed, with all 19 former opt-in defect probes running in the normal suite.

* **Effective names and finding identity.** Bounds resolution follows the last duplicate declaration, matching the interpreter; runtime kind, enum, lookup-table and static type resolution use the same effective declaration. Duplicate initializers are compared syntactically: equivalent repeats remain info and changed effective declarations are warnings. A new `duplicate-imported-top-level` error catches local constants colliding with resolved unqualified exports, without including namespaces, private exports, functions/operators, feature definitions or enum/type declarations. Bounds advisories are suppressed by the resolved spec site rather than the call argument, while independent legacy-minmax findings remain intact.
* **Run reports keep their identity.** SARIF `fscript/v1` fingerprints now include the diagnostic message with length-prefixed fields, so two findings at one location no longer collide. Existing fingerprint values therefore change intentionally. SARIF also carries input failures and truncation as invocation notifications plus std/recovery/failure metadata, and configured std directories survive all-skipped runs. Missing or valueless `--std` is a usage error (exit 2) on `lint`, `eval`, and `std-check`.
* **Conservative operation/query analysis.** `pattern-instance-name-count` checks literal pattern array cardinality, `boolean-union-tools` catches a statically known UNION target omitted from tools, and `invalid-operation-body-query` catches qCreatedBy on a UNION ID or a confident local-producer ID mismatch. Dynamic operations, declarations and producers are unknown; aliases are cycle-checked.
* **Nested Standard Library metadata.** The documentation extractor preserves all 20 nested definition-field rows across four symbols. Definition maps are checked recursively, including parent-aware misplacement diagnostics and current-to-ancestor conditions. Const function literals now collect field facts, and `opDraft.referenceEntityDraftOptions` is waived only when `inferReferences == true`; the explicit-false case still warns.
* **Verification.** All 52 example-round tests pass with zero ignored. The complete gate passed: debug and release tests, 76 recorded Onshape checks, both `v20` corpus baselines, all three `v19` mutation suites, and peak RSS 166,784 KiB. The workspace also passes with Rust 1.85, and the 25 delivered example `.fs` files retain their hashes. Live Onshape was not rerun during remediation.

## The hardening round (2026-12-09)

The reference build. What a consumer of the linter meets.

* **Per-file failures and analysis limits are reported.** A file that cannot be read
  or whose analysis panics is recorded in the report's `file_errors` and the run continues
  (the exit status is 1: a file that was not checked is not a clean file). A file with more
  problems than the parser's diagnostic cap says so (`truncated_files`). A file has a deadline
  (`--timeout`), a total evaluation budget (`--eval-budget`) and a size limit
  (`--max-file-size`); deadline and evaluation exhaustion emit
  `analysis-budget-exhausted`, and oversized files appear in `file_errors`. The directory walk ends: a directory that was
  already walked is skipped, so a link to an ancestor of itself cannot make it run for ever.
* **Two fuzz gates.** Hostile input (token soup, random bytes, truncated programs, mutated
  fixtures) from a seed: 100,000 inputs parse in 4.5 s, 50,000 lint in 3.5 s.
* **The linter learns the history of the Standard Library.** The std's own record (the
  mirror's git history: one commit per published version) says what its exported functions
  looked like: their parameter counts and the definition-map fields their bodies read. A file
  written against an older std is no longer reported for a signature the std had then. The
  differential against Onshape counts **26** findings Onshape does not mark statically, where
  it counted 33.
* **The import map knows the microversion of what it holds.** A live session read the source
  revision of the 36 tabs the corpus imports: every one of them is pinned at an *older*
  microversion than the corpus holds. The linter says so itself
  (`import-microversion-unverified`, allow-by-default). The pinned text is not reachable
  through the API, so the findings of a studio that pins an older tab still rest on the newer
  text.
* **The commands are configured the same way.** `fscript check` takes `--config`, `--allow`,
  `--info`, `--warn` and `--deny`, and reports the syntax diagnostics at the severities the
  configuration gives; its findings go to stdout. `--format sarif` prints SARIF 2.1.0 for a
  code-scanning service, and `--max-warnings N` fails a pipeline that tolerates no more.
* **The gates are in one place** (`tools/gate.sh`, `docs/GATES.md`), the baselines travel with
  the code as digests (`docs/BASELINES.md`), and the minimum supported Rust version is real
  (1.85: the locked dependencies need it; the declared 1.82 was unachievable).
* **The harness deletes by element id** and checks the document's element list before and
  after, so a delete cannot hit the wrong tab again.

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
