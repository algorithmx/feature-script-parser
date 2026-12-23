# Checks written but not yet recorded

A check file moves from here into `../checks/` when `tools/onshape/driver.mjs` has run it against
live Onshape and `tools/onshape/check.py merge` has recorded the run (docs/retired/v6-plan.md D3: one record per
check; a file without a record would fail `check.py verify`).

| file | state |
|---|---|
| [14b-skconstraint-runtime.fs](14b-skconstraint-runtime.fs) | Corrected sketch setup for the runtime half of check 14. |
| [21c-skpoint-runtime.fs](21c-skpoint-runtime.fs) | Runs the four three-argument calls from 21b independently, with a valid control. |
| [59-predicate-return-forms.fs](59-predicate-return-forms.fs) | The forms of a `return` the rule `predicate-return` reads from check 58b's wording: bare, under an `if`, a function's precondition, inside lambdas, outside every function, in a feature precondition. Buffer runs. |
| [60-predicate-draws-runtime.fs](60-predicate-draws-runtime.fs) | Whether regeneration executes the drawing statements of a predicate's body (decision 1 of `PHASE3_PLAN.md`): three sketches, a predicate, a function and a function calling the predicate. The scratch-tab route of check 55. |

## The grammar questions of 2026-12-08

Asked and recorded in the session of 2026-12-08: the bracketed form of a type declaration, the
order of `export` and `annotation`, the statement form of `switch`, the `typeconvert` keyword, a
`\u` escape that is half of a surrogate pair and the postfix `++` / `--`
(`tests/onshape/checks/47-` to `52-`). None of them needs a run time observation, and none of
them is on this list.

## The remainder of the v6 plan: run time

Nothing here changes a diagnostic, and nothing needs a studio write in Feature Studio 1. What is
left needs a feature *inserted in Part Studio 1* and regenerated, which the harness does not do
(it sets the buffer of a Feature Studio and reads the notices panel):

* **Case 12 with Monitor on** — does Onshape run a `typecheck` in Monitor mode? The first run
  (v4) showed nothing; `typecheck-failed` stays "inconclusive" in the registry until it is seen.
  The session of 2026-12-08 got no further: the "Add custom features" menu of Part Studio 1
  opens, but its "Feature Studio" entry creates nothing, and the console that would carry the
  runtime output is not among the Part Studio's panels.
* **Check 14** — the v4 runtime notice identified the setup failure. The 3132
  `sketch.fs` requires a Query for `newSketch` and a Plane for `newSketchOnPlane`.
  Check 14 passes a Query to the latter. The 2026-12-09 editor run established
  static acceptance only. Pending check 14b supplies a Plane so execution can
  reach both constraints and the solve.
* **Check 21b** — the recorded arity marker can hide the feature. Its setup also
  passes a Plane to `newSketch`. Pending check 21c supplies the Plane to
  `newSketchOnPlane` and runs one three-argument variant per regeneration.
  The two-argument call remains covered by the original static record.

## Running the three observations

1. In `fs-linter-verification`, save the element inventory **before** creating a
   scratch Feature Studio. Save the Part Studio feature list and current Monitor
   setting. Commit one probe at a time in the new studio and retain its element ID.
2. In Part Studio 1, insert and confirm the exported feature from the committed
   scratch studio. Record whether the named feature is offered. If insertion
   fails, record the step reached and leave the runtime result open.
3. For **case 12**, replace both `VERSION` placeholders in
   [the case source](../cases/12-typecheck-monitor.fs) with `3132`. Regenerate
   `ZZ12 typecheck` with Monitor off, then enable **Monitor Part Studio 1** from
   the Feature Studio and trigger a fresh regeneration. Capture the Part Studio
   execution notices in the Feature Studio notices pane for the monitored run.
   Record warnings at [A] and [B] and all three `PROBE 12.` lines for each run.
   A missing execution trace leaves the result inconclusive.
4. For **14b**, regenerate `ZZ chk14b` with Monitor on. Record the feature status,
   any solver notice, and whether execution printed `PROBE 14b.sketch solved`.
5. For **21c**, regenerate `ZZ chk21c` with `CONTROL` first. Once that solves,
   run each remaining dropdown choice separately. Record the start/solved lines,
   the feature status and any notice for each choice.
6. Remove each inserted instance, restore the Monitor setting, and delete the
   scratch studio by its saved ID using `deleteStudio(tab, eid, { h, keep })`.
   Here `keep` is the inventory from step 1. Compare the final elements and
   Part Studio feature list with their starting values.

Record one row per regeneration, with raw notice and console text attached.
Use “unavailable” when the output could not be read and “none” only when the
pane was visible and the regeneration was observed.

| UTC / parser | probe / committed source revision | Monitor | selected input | offered / feature status | runtime severity, line and exact notice | console |
|---|---|---|---|---|---|---|

Keep the completed rows with the pending probe until the matching editor capture
is merged. The existing sha256 records identify the original 14 and 21b sources.

## The session of 2026-12-09

The session was live (the probe: signed in, the account's parser is 3132, the document holds its
four elements). What it settled:

* **The microversions of the corpus's imported tabs** (36 elements, 86 import sites): every one
  of them is pinned at an *older* microversion than the corpus holds, so the linter has been
  reading a newer text than the importer meant. The linter now says so itself
  (`import-microversion-unverified`, allow-by-default). The pinned text is not reachable: the
  API serves the current source of an element, and `?microversionId=` and `?revisionId=` are
  ignored.
* **Check 14** re-recorded (the header's correction; the run settled, the buffer round-tripped,
  Onshape showed no notices).
* **The Part Studio route.** The v4 round's "alt+C search" is the *tool* search: it says
  "Start typing to search tools" and offers a tool, not a feature. The document's own features
  are listed in the Part Studio's "Features (4)" panel, but nothing was found that inserts one
  of them into the Part Studio. The attempt was stopped here, with the document unchanged
  (the probe lists the same four elements as before).

So the three run-time observations stay open, and the three rules that need them
(`missing-conditional-definition-field`, `definition-field-type`, `typecheck-failed`) keep their
recorded gap.

## The run-time channel of 2026-12-21

Check 55 showed a way to run time that needs no Monitor and no write to Part Studio 1
(`tools/onshape/README.md`, "Run time without Monitor"): the probe's bytes in a scratch Feature
Studio of the verification document, its features inserted into a scratch Part Studio, the
notices panel read after regeneration, the probe reporting through `regenError` and the names of
the bodies it makes. The three observations above can be taken through it, each as its own probe
that ends in a `regenError` carrying what was observed; the harness deletes both scratch tabs by
element id afterwards. What stays out of reach is anything that needs the Part Studio's console
(`print`), the Monitor pane itself, or a feature in the document's own Part Studio 1.

## The two questions of 2026-12-23

Written after the fifth round of Phase 3, on the owner's direction to settle its open decisions by
experiment. The browser was signed out when they were to run, and a signed-out session stops the
live work, so both wait for a signed-in session.

* **`return` in a predicate (59).** Check 58b recorded one form, refused red at parse. The rule
  `predicate-return` reads its other cases from that wording and from the checks of its two
  siblings (04, 04b); 59 is each of those cases beside a control. It runs as buffer runs in
  Feature Studio 1. If the editor reports the first red error alone, the cases are split into one
  file each and numbered from 59a.
* **A predicate's body at regeneration (60).** The editor accepts a predicate whose body is four
  `skLineSegment` statements and `true;` in silence (check 58). Whether a feature that calls it
  gets the lines is a run-time question: the probe is run as check 55 was (the text committed to a
  scratch Feature Studio, its feature inserted into a scratch Part Studio, the report read from
  the notices panel, both tabs deleted by element id and the element list read afterwards). Its
  report is `PRED v=... e=... r=... | FN ... | VIA ...`: `v` is what the call returned, `e` the
  edges the sketch made, `r` its regions (two for the crossed ring), `E(...)` a step that threw.
  `e=4 r=2` at `PRED` means the 2D pass is to follow predicates; `e=0 r=0` or an error means it is
  not.
