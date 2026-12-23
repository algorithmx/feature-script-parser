# Onshape harness (`tools/onshape/`)

Records what Onshape shows for a check file, without a document write (a static check needs none;
the exceptions are the scratch tabs of the verification document: one to import, and since
2026-12-21 a scratch Part Studio to observe run time). This is the live half of the evidence in
`tests/onshape/checks/results.json`; `cargo test` never needs it (the v6 plan D1).

## How a check runs

The only way to reach the signed-in session is the ZCode in-app browser, through the `js` tool, so
the harness has two halves:

1. **`page_harness.js`** (page side): installed into a tab that shows a Feature Studio of the
   verification document. It sets the Ace editor's buffer to a file's exact text — uncommitted —
   and Onshape recompiles it. It then waits for the compile to finish and reads the notices panel
   (severity class, message, line:column, element).
2. **`driver.mjs`** (session side): imported from the `js` tool; installs the page side, runs a
   file or a batch, keeps captures on disk, restores the buffer. It has no CLI.

The Python tools are the offline half: they merge captures into `results.json`, verify them, and
compare the linter with Onshape on the same text.

```
<control-browser bootstrap written in the call>
const browser = await agent.browsers.get('iab');
const h = await import(pathToFileURL('<repo>/tools/onshape/driver.mjs').href);
const tab = await h.studioTab(browser, 'featureStudio1');        // opens the studio, installs the harness
const p = await h.probe(tab, { referenceVersion: 3149 });         // D5 gate: save it to tests/onshape/probe.json
const rec = await h.runFile(tab, 'tests/onshape/checks/16-....fs');
await h.restore(tab, h.SESSION.elements.featureStudio1);          // leaves no pending edit
```

Then, offline:

```
python3 tools/onshape/probe.py --markdown && python3 tools/onshape/probe.py --check   # session gate
python3 tools/onshape/check.py merge runs/onshape/captures/<name>.json                 # captures -> results.json
python3 tools/onshape/check.py propose tests/onshape/checks/<check>.fs                    # the `expect` list a run proposes, with what is Onshape-only
python3 tools/onshape/check.py accept tests/onshape/checks/<check>.fs                     # write that list into results.json
python3 tools/onshape/check.py runtime runs/onshape/captures/<name>.json                # a scratch Part Studio's notices after regeneration -> results.json
python3 tools/onshape/check.py verify                                                  # files, hashes, expectations
python3 tools/onshape/check.py show tests/onshape/checks/<check>.fs                     # Onshape beside the linter
python3 tools/onshape/rebuild.py <check>.fs [--write]        # a check whose lines moved: its `expect` list from the latest run
python3 tools/onshape/record.py --write                                                # results.json -> RESULTS.md
python3 tools/onshape/differential.py corpus | mutants         # the scorecard (tests/onshape/differential/)
python3 tools/onshape/diff.py runs/onshape/captures/<name>.json [--json out.json]      # linter vs Onshape, per rule
python3 tools/onshape/priority.py [p4]                                                 # which rules to verify next
```

## What it relies on (observed 2026-12-07, `tests/onshape/PROBE.md`)

* The editor is an Ace instance; `setValue` replaces the buffer without auto-indent, and the
  buffer is read back to prove the round-trip (`bufEqual`).
* The account's parser was 3132 through 2026-12-09 and is 3149 from 2026-12-13. `probe.py`
  stops on any parser but the probe's reference version until the checks are re-run (the v6
  plan D5): they were, on 2026-12-13, and read the same.
* Onshape recompiles the **uncommitted** buffer. The committed source is untouched
  (`sourceMicroversion` is the same before and after a session of checks; it follows any
  change to the document instead, such as the scratch tab below). An edit still creates a
  microversion in the owner's private editing session; `restore` puts the buffer back.
* Completion signal: the editor sends the whole source as one WebSocket frame, the main reply
  follows 0.25–2.5 s later, and the transaction ends with a pair of frames of about 83 and 19
  bytes. A run is `settled` only after that pair. A quiet window alone read the previous buffer's
  notices twice (checks 11b and 12) before this was understood.
* There is no notices HTTP endpoint and no static check needs a studio write. A commit was
  needed once, for an imported tab (checks 46–46e): the page refuses to create an element over
  REST (404/405), so a scratch Feature Studio was created from the `#add-element-button` menu,
  filled, committed with the toolbar's "Commit" button, and deleted (three writes of the
  session's budget of twenty).
* **Run time without Monitor** (the session of 2026-12-21, check 55): the scratch Feature
  Studio holds the probe's text; a scratch Part Studio is created from the same menu
  (`#create-part-studio-button`); the studio's features are offered in the Part Studio's tool
  search (`Search tools…`, "Feature from current workspace") and inserted; the Part Studio's
  notices panel is read through the page side after regeneration, like a Feature Studio's. A
  probe reports through `regenError` (the panel shows the first 300 characters of a message) and
  through the names of the bodies it makes (`setProperty`). In this app a locator click times
  out where a page-side `click()` works (the menus, the search results, the sign-in buttons).
* **Deleting a scratch tab** is the Element API's delete, `/api/elements/d/{did}/w/{wid}/e/{eid}`
  (`studios.mjs`); the document API's `/documents/…/e/{eid}` answers 404 and deletes nothing.
  What decides is the element list read after the call, not the status. The document has had no
  Assembly since before 2026-12-13: the inventory a cleanup needs holds the permanent elements
  the document has.
* A third-party studio can be read without touching it: a locked page (`H.lock`: `start` refuses
  to set the buffer) shows the notices of the committed source, and `readStudio` fetches that
  source; `observeStudio` compares the two hashes (`observeBatch` for a sample).
* `versionSearch` finds the first std version at which Onshape's answer to a text changes (one
  header at a time; the cutoffs 442, 275 and 1948 were found so). Every probe is kept in its
  capture.
* The session can end before the work does: `requireSession` stops on the sign-in page (it
  happened at the end of the v6 round; the owner signed in, and a second session ran the parked
  checks).
* The page reloads by itself at times ("Poor connection"): the page side is lost with it, so
  `install` again before any `rest` or `elements` call.

## Etiquette (the v6 plan D2, D6)

Sequential runs, about 3 s each, one document, no new documents. Third-party documents are read
through the REST API (`readStudio`) or opened on a locked page, and never edited; the page side refuses REST
writes whose URL is not the verification document (`session.json`). A signed-out session stops the
work: `probe.py` fails, and nobody handles a password or a verification code. The two exceptions
were the sessions of 2026-12-21 and 2026-12-22, each on the owner's written authorization for that
session (the agent signed in with the password of a file of the owner's, which it did not display
or copy: `PROBE.md`); a later signed-out session stops again, as the session of 2026-12-23 did.
Captures are staging data and live under `runs/onshape/`
(git-ignored); what they prove goes into `results.json`.

## Files

| file | role |
|---|---|
| `session.json` | the verification document's ids and the account display name |
| `page_harness.js` | page side: buffer, traffic counting, notices reader, REST with the session's cookies |
| `driver.mjs` | session side: `studioTab`, `install`, `requireSession`, `run`, `runFile`, `batch`, `rest`, `elements`, `readStudio`, `restore`, `probe`, `observeStudio`, `observeBatch`, `versionSearch` |
| `studios.mjs` | the scratch tabs of the verification document: `listElements`, `deleteStudio` (by element id: a Feature Studio, or a Part Studio named as one, beside the other scratch tabs), `protectedElements`; `studios.test.mjs` simulates the document |
| `fetch_imports.mjs` | reads the element ids an import map cannot resolve (phase 4 of the v6 plan): a Feature Studio of another document, or what the id is |
| `results.py` | the record format of `tests/onshape/checks/results.json` and its helpers |
| `check.py` | `verify`, `merge`, `runtime`, `show`, `propose`, `accept` |
| `rebuild.py` | an `expect` list derived from the latest run and the linter; carries what cannot be derived (`linter_only`, `linter_text`, `onshape`) by rule and message |
| `differential.py` | the linter against Onshape on the same text: corpus studios opened read-only (`corpus`), mutants through the buffer (`mutants`) |
| `record.py` | `results.json` → `RESULTS.md` (`--check` fails when stale) |
| `probe.py` | the session gate; `PROBE.md` from `probe.json` |
| `diff.py` | linter against Onshape on captured text: agreed / same line / onshape-only / linter-only |
| `priority.py` | rules ranked by evidence gap × corpus exposure |
