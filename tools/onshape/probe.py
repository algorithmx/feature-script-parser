#!/usr/bin/env python3
"""probe.py: the gate before any Onshape work (docs/retired/v6-plan.md §6: "Phase 0 checks it first").

Reads tests/onshape/probe.json (written by tools/onshape/driver.mjs `probe()` from the signed-in
browser session) and prints the session facts. Exit status 1 when the session is not usable:
signed out, no Feature Studio editor, or the account's FeatureScript parser is not the reference
version (D5: re-record the checks before anything else). `--markdown` adds the probe's findings
to tests/onshape/PROBE.md; `--check` fails when that file is stale.
"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import results as R

FINDINGS = """## Findings (2026-12-07)

* **No notices endpoint.** The editor talks to Onshape's modeling service over a WebSocket; the app's own code has no HTTP
  call that compiles FeatureScript (searched the 17 MB main bundle: only checkpoints under `/api/featurestudios/…`). Notices
  are therefore read from the notices panel's DOM, which is also what the v4 round read by eye.
* **No write needed for a static check.** Setting the Ace editor's buffer (`setValue`) makes Onshape recompile the
  *uncommitted* buffer and refresh the panel. The committed source is untouched: `sourceMicroversion` is the same before and
  after a whole session of checks. The edit does create microversions in the owner's private editing session (the app's own
  undo history); the harness restores the buffer to the committed text at the end.
* **Completion signal.** About 0–1.5 s after the edit the editor sends the whole source as one binary frame; the main reply
  follows 0.25–2.5 s later (195–871 KB when an imported std module at that version is loaded for the first time); the
  transaction ends with a pair of frames of about 83 and 19 bytes. The harness waits for that pair.
* **Studio write endpoint: not needed yet, not probed.** The app commits through its command bus over the same WebSocket.
  Static checks need no commit; a commit is needed only to observe runtime behaviour (a feature inserted into Part Studio 1).
* **Account parser: 3132** — `FeatureScript 99999;` is a red parse error `FeatureScript version number 99999 newer than
  parser(3132)`. The reference version stands (D5): the 17 existing checks need no re-recording. All 17 were re-observed
  with the harness on 2026-12-07 and match their v4 records notice for notice.
* REST with the session's cookies works for reads (`/api/featurestudios/d/<did>/w/<wid>/e/<eid>` → `{contents, …}`); writes
  would need the XSRF header/cookie pair of `/api/clientinfo/xsrf`. The page side refuses writes outside the verification
  document.

## Findings of the v6 round (2026-12-07)

* **A third-party studio can be read without touching it** (`driver.mjs` `observeStudio`): the page is locked
  (`page_harness.js` `H.lock`: `start` refuses to set the buffer), the notices panel is read, and the committed source is
  fetched through the studio API; the editor's text and the fetched text must hash the same. 49 studios were read so
  (differential 2a). Of the 63 element ids the import map could not resolve, 42 are uploaded tabs (BLOB elements,
  `icon::BLOB_DATA`), 4 are Feature Studios of other documents (fetched), 1 is a Part Studio and 16 belong to documents the
  session cannot read (403); the studios that import the BLOB elements show no notice.
* **A committed studio shows semantic markers too.** The "Unused declaration" warnings absent from old corpus studios came
  from their headers, not from being committed: a version search on the text of check 26 (`versionSearch`, one header at a
  time) found no marker at 370, 1540, 1847, 1890, 1913 and 1930, and the markers at 1948, 2014, 2207 and 3132.
* **No static arity marker for a std `const` function literal** (`export const opX = function(...)`, also a
  `defineFeature` const): opExtrude with 1, 2 and 4 arguments, opBoolean and fCylinder show nothing, through an untyped or a
  typed parameter, in a function body and in a feature body; `skPoint` (`export function`) and a function of the module are
  marked (check 43).
* **The session did not last the round.** The last live call succeeded at 2026-12-07T10:51Z; the next one, later that
  evening, found the verification tab on the sign-in page. Whether the session has a lifetime of its own or the machine's
  freezes broke it (three out-of-memory kills that evening, of a script of this repo: `tools/corpus/README.md`) was not
  observed. Nothing was signed in again by the harness: the owner signed in (2026-12-07T14:28Z, `probe.json`), and the
  remainder was run in a second session.

## Findings of the second session (2026-12-07, after the sign-in)

* **A scratch tab is created, committed and deleted through the UI, not REST.** The page refuses to create an element for
  the session (`POST /api/elements/d/<did>/w/<wid>` → 404, `POST /api/documents/d/<did>/w/<wid>/elements` → 405); the
  "Create Feature Studio" row of the `#add-element-button` menu works (it lies under the element toolbar, so the row is
  clicked through the DOM). An edit is committed by the toolbar's "Commit" button; a tab is deleted from its context menu
  (immediate, no dialog). Three studio writes, for checks 46–46e only.
* **`sourceMicroversion` is the document's, not the text's.** It changed at each document change of the session (the
  scratch tab's creation, commit and deletion) while the committed text of Feature Studio 1 stayed that of check 09
  (2257 bytes): a probe taken after a session cannot tell, by that field alone, whether Feature Studio 1 was written to.
* **The page reloads by itself** ("Poor connection", twice in the session): the harness installed in the page is lost
  with it and has to be installed again (`driver.mjs` `install`) before any `rest`/`elements` call.
* **A namespaced import of another tab of the document is silent and opaque.** `import import T46 from ...` gives no
  notice, its exported names resolve, an unknown member is a red Onshape-only error ("Variable T46::scratchHidden not
  found.", "Function T46::scratchFunction with 2 argument(s) not found"), and a version that does not exist is accepted
  the same way (checks 46c, 46e). The linter reports nothing there: a namespaced import stays opaque for it even when its
  file resolves.
* **An enum of another tab as a parameter type.** A plain import gives the "must be exported" pair the linter reports
  (check 46), a qualified type `is T46::ScratchEnum` the same marker, Onshape-only (check 46e), and `export import` puts
  the enum in the closure of the file: no marker (check 46d).
* **Run time was not observed.** Case 12 with Monitor on and the regeneration halves of checks 14 and 21b need a feature
  inserted in Part Studio 1, which the harness does not do; they stay "not observed" (`tests/onshape/pending/README.md`).

## Findings of the session of 2026-12-13 (account parser 3149)

* **The account's parser moved from 3132 to 3149** (Onshape build `1.225.1001168`): `FeatureScript 99999;` is
  `FeatureScript version number 99999 newer than parser(3149)`. D5 applies, so the 76 recorded checks were re-run
  before any new work, each from the file's present bytes: 75 read as recorded, notice for notice (severity, line,
  column and text). Check 46c reproduced its three recorded notices and gained three more because the scratch tab it
  imports (`496837450ae53b0b1f5abc67`) was deleted after the checks of 2026-12-08: an environment change, not a parser
  one. The reference version of the session gate is 3149 from this session on. The checks keep their 3132 headers, the
  documentation index and the std snapshot on record are 3132, and `rules::REFERENCE_VERSION` stays 3132 with them.
* **The editor marks no sum of mismatched operands** (check 53): a bare number added to a quantity, in either order,
  in the compound form (`theta += 2 * PI`, the form of `decalUtils.fs` 234 and 236) and in a top-level constant; a
  `Vector` with a quantity or a bare number. It evaluates no top-level constant while it compiles: an initializer
  that fails at run time shows nothing, so the run-time answer still needs a feature inserted in a Part Studio.
* **No document write.** The committed source's microversion is `270cf24ddab145e990a5b5c4` before and after the
  session, through 78 buffer runs.

## Findings of the session of 2026-12-21 (account parser 3149)

* **The session began signed out.** The owner authorized the agent, in writing, to sign in with the password kept
  in a file of theirs: it was read inside the browser script, typed into the sign-in form, and never displayed,
  returned or copied anywhere; no verification code was asked for or handled. This is the one exception to the rule
  that a signed-out session stops the work (`tools/onshape/README.md`); whether it stands was not said, so a later
  signed-out session stops again.
* **The account's parser is 3149 still** (Onshape build `1.225.1001599`): D5 did not apply and no recorded check
  was re-run. Twelve checks were added, 54a-54l.
* **A declaration beside an import of the same name is a duplicate, whatever its kind** (checks 54a-54d): an enum,
  a type or a constant beside an imported constant, enum, type, function or predicate, all fifteen cells red
  "Duplicate top level symbol name 'X'" with yellow "Unused declaration: X"; a feature definition beside any of the
  five kinds, red alone (exported); a function or a predicate beside an imported value, or beside a constant of the
  library that holds a function (`tag`, `fCuboid`, `opPattern`), the same pair. A function beside a declared
  function and a predicate beside declared predicates overload it, silent about the name. A function beside an
  imported predicate, and a predicate beside an imported function: red "Function 'X' cannot share name with any
  other toplevel".
* **The version of the import decides, not the header** (checks 54e-54h): `extendSurface` over `geometry.fs` at
  638.0 is silent under the header 3132 and under 638 (the std first exported the name at 1112), and the same
  definition over 3132.0 is a duplicate; `Plane` at 638 is a duplicate, with no "Unused declaration" at that
  version. So the two corpus studios at header 638 (`extend-surface.fs`, `measure-distance.fs`) were silent for
  the std's history, not because a feature definition is no duplicate.
* **An enum beside an imported enum has the import's members** (check 54l): with a local `enum BodyType` beside
  the std enum, `BodyType.SOLID` is valid and `BodyType.LOCAL_ONLY` red "Invalid enum access", as the linter
  reports: it reads the import for the members of a colliding enum.
* **At the uses of a colliding name Onshape adds notices the linter does not report** (checks 54i, 54j, 54l):
  "Multiple declarations for X." at every member access of an enum that duplicates an import (red beside an
  imported enum), yellow at the call of a local function named like an operation and at a member access of an enum
  beside a type, there followed by "Expected constant or enum: X", "Variable X not found." and, at a cast,
  "Multiple different type declarations for X." Recorded in `results.json`, not implemented.
* **`var` at the top level** (check 54k): red "extraneous input 'var' expecting {...}" at column 1 of each line
  and nothing else in the file; the expecting set of the second and later line lacks `'import'` (the parser's error
  recovery). The linter prints one text.
* **Two limits met.** A module importing two versions of the std did not settle (the page hung; a reload restored
  the editor, and the committed source was untouched): mixed versions are not observed. Red parse errors suppress
  every semantic marker.
* **A channel to run time, without Monitor** (check 55). A scratch Feature Studio of the verification document
  holds the probe's text (created from the insert-new-tab menu, filled, committed); a scratch Part Studio is created
  the same way; the studio's features are offered in the Part Studio's tool search ("Feature from current
  workspace") and inserted; the Part Studio's notices panel is read through the page side after regeneration. A
  probe reports through `regenError` (the panel shows the first 300 characters of a message) and through the names
  of the bodies it makes. The three run-time questions of `tests/onshape/pending/` can be taken this way.
* **What regeneration makes of profiles that touch** (check 55): every one is two regions with their exact areas
  and none fails to regenerate: two loops at one vertex, a vertex on the edge of another loop, collinear edges
  overlapping on part of their length, one crossed loop (two triangles), tangent circles, one polyline that returns
  to a vertex of its own path. Extruded together they give two bodies where the regions touch at a point and one
  where they share an edge. The one shape that fails is a hole pinched to the boundary: a region whose inner loop
  touches it at a point does not extrude alone (`@opExtrude: EXTRUDE_FAILED`), though it extrudes with the inner
  region beside it.
* **An Id joined with `~` is a string.** `qCreatedBy(id ~ "tilde", EntityType.BODY)` is an execution error at run
  time; the Part Studio's compile of the feature's module warns "No matching function for qCreatedBy(string,
  EntityType (string))" at that line, where the Feature Studio's editor shows nothing. The linter warns there
  (`call-argument-type`, as it did before this session).
* **A function cannot be named as a value.** `const ev = area ? evArea : evVolume;` is yellow "Cannot reference
  function evArea as a variable." in the editor. The linter says nothing there: not implemented.
* **The cleanup tool had two defects, found by its own checks.** The document has had no Assembly since before
  2026-12-13 (30 elements at both probes), so its "complete inventory" guard, which required all three permanent
  elements, could not pass; it now requires those the document holds. Its delete called the document API's
  `/documents/.../e/{eid}`, which answers 404 and deletes nothing, and it took the 404 for "already gone": the check
  after the delete found the tab still there. The Element API's delete is `/api/elements/d/{did}/w/{wid}/e/{eid}`
  (the go client's listing); the status is no longer read as an answer.
* **Scratch tabs, created and deleted; the document's own tabs untouched.** Checks 54a-54l were buffer runs, no
  write. Check 55 used a scratch Feature Studio (7: created, filled and committed six times while the probe was
  developed) and a scratch Part Studio (25: the studio's two features inserted). Both were deleted by element id at
  the end: the document holds exactly the 30 elements it held before, and Feature Studio 1's committed source is
  unchanged (34386 bytes). The document's microversion moved from `270cf24ddab145e990a5b5c4` to
  `cba4dd6c6b62c2fa490cf0b9` with them.
* **Locator clicks time out in this app** (the sign-in buttons, the insert-new-tab menu, the tool search's
  results); a page-side `click()` works.

## Findings of the session of 2026-12-22 (account parser 3149)

* **The session began signed out, and the owner authorized the agent in writing again:** to use the credential file
  of theirs as the login of the account they named, without looking at it. The browser kernel read the file and
  typed it into the sign-in form (the email, "Continue", then the password); of the file it reported the shape alone
  (one line, the account's name not in it, no colon and no whitespace), and the password was displayed, returned or
  copied nowhere. No verification code was asked for or handled. As for the session of 2026-12-21, the exception is
  that session's alone, and a later signed-out session stops again.
* **The account's parser is 3149 still** (Onshape build `1.225.1002124`): D5 did not apply and no recorded check
  was re-run. The document holds its 30 elements, and Feature Studio 1's committed source is the last session's
  (microversion `cba4dd6c6b62c2fa490cf0b9`, 34386 bytes). Five checks were added, 56, 56b, 57, 58 and 58b,
  all buffer runs: no write.
* **A pipe's bound spec is analysed as a call's** (checks 56, 56b): `definition.wall->isLength(BAD)` earns
  "definition.wall: Only the first map entry may have a min and a max" at the constant's initializer, beside the
  call's "definition.other: ...", and a bad spec written inline through a pipe earns the same at its own position.
  Each bad form through a pipe earns the message of its form at the part of the spec it names, and "Expected a
  range" where the pipe begins, as at a call; a good spec without its tag shows nothing, as at a call. A pipe
  without bounds earns "Expected two arguments to function, the parameter id and the bounds" with the prefix of
  the parameter declared before it. The bounds pass validates the pipe sites the precondition facts record, and
  the call check leaves a pipe's spec to it as it leaves a call's.
* **A nested function's parameters do not shadow in the body that holds it** (check 57): with
  `const unused = function(skLineSegment, vector) { ... }` declared in a body, the outer body's
  `skLineSegment(...)` and `vector(...)` show nothing. The chain checks resolve their callees through the call
  graph: the rings of [A] and [B] are read and their crossings reported, as the control's. Run again from its
  final header after the change, silent again.
* **A predicate whose body draws is accepted by the editor** (check 58): four `skLineSegment` statements and
  `true;` show nothing. Whether regeneration draws is not observed: that needs a feature inserted in a Part Studio.
* **`return` in a predicate is a parse error** (check 58b): red "Return statements are not allowed within predicates
  or preconditions." at the start of the statement. The linter reports it since the next day (`predicate-return`).

## Findings of the session of 2026-12-23 (account parser 3149 at the last probe)

* **Signed out; no sign-in.** The studio tab was on the sign-in page and a REST read answered "Unauthenticated
  API request". A sign-in is each session's own to authorize: the request for one went unanswered, the
  credential file was not read, and the live work stopped there. Two probes are written and parked in
  `tests/onshape/pending/` (59, the forms of `return`; 60, a predicate that draws, at run time), each linted
  from its bytes. The documents hold their 30 elements; nothing was written.
"""


def render(p):
    st = p.get('status', {})
    lines = ['# Onshape session probe', '',
             'Generated from `probe.json` by `tools/onshape/probe.py --markdown`; do not edit this file.', '',
             '| fact | value |', '|---|---|',
             '| date | %s |' % p.get('date'),
             '| signed in as | %s |' % st.get('signedInAs'),
             '| page | %s |' % st.get('title'),
             '| Onshape build (`on-version`) | %s |' % p.get('onshapeVersion'),
             '| Feature Studio serialization version | %s |' % (p.get('studio') or {}).get('serializationVersion'),
             '| committed source microversion | %s |' % (p.get('studio') or {}).get('sourceMicroversion'),
             '| account FeatureScript parser | %s |' % p.get('parserVersion'),
             '| reference version | %s |' % p.get('referenceVersion'),
             '| elements | %s |' % ', '.join(e['name'] for e in p.get('elements', [])),
             '', FINDINGS]
    return '\n'.join(lines).rstrip('\n') + '\n'


if __name__ == '__main__':
    if not os.path.exists(R.PROBE):
        sys.exit('no probe: run `driver.mjs` probe() in a signed-in browser session and save tests/onshape/probe.json')
    p = json.load(open(R.PROBE))
    md = os.path.join(ROOT_MD := os.path.dirname(R.PROBE), 'PROBE.md')
    if '--markdown' in sys.argv:
        open(md, 'w').write(render(p)); print('wrote', md); sys.exit(0)
    if '--check' in sys.argv:
        cur = open(md).read() if os.path.exists(md) else ''
        sys.exit(0 if cur == render(p) else 'PROBE.md is stale; run `python3 tools/onshape/probe.py --markdown`')
    print(render(p))
    bad = []
    if not p.get('status', {}).get('signedInAs'):
        bad.append('not signed in (or not on an Onshape page): stop and ask the owner; never handle credentials')
    if not p.get('status', {}).get('editor'):
        bad.append('no Feature Studio editor on the page')
    if not p.get('versionMatches'):
        bad.append('account parser %s is not the reference version %s: re-record the checks first (D5)' % (p.get('parserVersion'), p.get('referenceVersion')))
    for b in bad:
        print('STOP: ' + b, file=sys.stderr)
    sys.exit(1 if bad else 0)
