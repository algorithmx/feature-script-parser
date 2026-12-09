# Checks written but not yet recorded

A check file moves from here into `../checks/` when `tools/onshape/driver.mjs` has run it against
live Onshape and `tools/onshape/check.py merge` has recorded the run (docs/retired/v6-plan.md D3: one record per
check; a file without a record would fail `check.py verify`).

| file | state |
|---|---|
| (none) | `16d-range-order.fs` (2026-12-07 morning) and the final headers of checks 43, 44 and 45 (evening) were parked here until a signed-in session ran them; all are recorded in `../checks/` |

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
* **The regeneration halves of check 14** (a sketch solved through `skConstraint`'s undocumented
  fields) **and 21b** (the sketch calls at run time): the header of check 14 still says why its
  runtime half is open, and gets its final sentence at that run.

The features have to come from a *committed* Feature Studio of the verification document: commit
the check's text in a scratch tab (create, fill, "Commit", delete: three studio writes, the way
`docs/retired/v6-plan.md` did it for checks 46–46e), insert the feature in Part Studio 1, read
the notices and the console, then delete the feature and the tab.
