// Node side of the Onshape harness. It only runs inside the ZCode `js` tool (the in-app browser
// is reachable from nothing else), so it has no CLI: a session imports this module and calls its
// functions (see README.md). Python tools consume what this writes (check.py, diff.py).
//
//   <the control-browser bootstrap, written in the call itself: the bridge answers only there>
//   const browser = await agent.browsers.get('iab');
//   const h = await import(pathToFileURL('<repo>/tools/onshape/driver.mjs').href);
//   const tab = await h.studioTab(browser, 'featureStudio1');   // opens the studio, installs the harness
//   const rec = await h.runFile(tab, 'tests/onshape/checks/16-....fs');
//
// D1/D2/D6 (docs/retired/v6-plan.md): nothing here commits a studio. A check sets the uncommitted buffer of the
// verification document's Feature Studio, reads the notices panel and restores the buffer; the
// page side (page_harness.js) refuses REST writes outside that document.

import { createHash } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { fshInstall } from './page_harness.js';

export const HERE = dirname(fileURLToPath(import.meta.url));
export const SESSION = JSON.parse(await readFile(join(HERE, 'session.json'), 'utf8'));

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** The controlled tab showing `url` (verified by URL prefix), else a new one. */
export async function tabFor(browser, url) {
  const tabs = await browser.tabs.list();
  const found = tabs.find((t) => (t.url || '').startsWith(url.split('?')[0].replace(/#.*$/, '')));
  if (found) return browser.tabs.get(found.id);
  const tab = await browser.tabs.new();
  await tab.goto(url);
  await tab.playwright.waitForLoadState({ state: 'domcontentloaded' });
  return tab;
}

export const studioUrl = (eid, s = SESSION) =>
  `https://cad.onshape.com/documents/${s.verifyDid}/w/${s.verifyWid}/e/${eid}`;

async function evaluate(tab, fn, arg) {
  return tab.playwright.evaluate(fn, arg);
}

/** Put the harness into the page (re-installed, so an edited page_harness.js takes effect) and
 * make sure the notices panel is open. */
export async function install(tab) {
  await evaluate(tab, fshInstall, { session: SESSION, force: true });
  await evaluate(tab, () => window.__fsh.openPane());
  await sleep(600);
  return evaluate(tab, () => window.__fsh.status());
}

/** Wait until the Feature Studio editor holds text that stays the same for `stableMs`. */
export async function waitEditor(tab, { timeoutMs = 60000, stableMs = 2500 } = {}) {
  const t0 = Date.now();
  let last = null;
  let since = Date.now();
  for (;;) {
    let st = null;
    try {
      st = await evaluate(tab, () => {
        const el = document.querySelector('.ace_editor');
        const ed = el && el.env && el.env.editor;
        return { url: location.href, title: document.title, ready: !!ed && ed.getValue().length > 0, len: ed ? ed.getValue().length : 0 };
      });
    } catch (e) {
      st = { error: String(e).slice(0, 120) };
    }
    if (st.ready) {
      if (last === st.len) {
        if (Date.now() - since >= stableMs) return st;
      } else {
        last = st.len;
        since = Date.now();
      }
    }
    if (Date.now() - t0 > timeoutMs) throw new Error('editor did not load: ' + JSON.stringify(st));
    await sleep(300);
  }
}

/**
 * Open a Feature Studio of the verification document in `tab` (or a new tab) with the harness
 * installed. Any other document id is refused: third-party documents are read through
 * `readStudio`, never opened for editing.
 */
export async function studioTab(browser, eidOrName, { navigate = true } = {}) {
  const eid = SESSION.elements[eidOrName] || eidOrName;
  const url = studioUrl(eid);
  const tab = await tabFor(browser, url);
  const cur = (await tab.url()) || '';
  if (navigate && !cur.startsWith(url)) {
    await tab.goto(url);
    await tab.playwright.waitForLoadState({ state: 'domcontentloaded' });
  }
  await waitEditor(tab);
  // the editor's own compile of the loaded text: let its reply land before the first check
  await sleep(3500);
  await install(tab);
  return tab;
}

/**
 * Read-only, for a document of the corpus (the v6 plan, phase 2a): open one of its Feature Studios,
 * read the notices Onshape shows for its committed source as it is, and fetch that same source
 * through the studio API. The harness goes in for its panel reader only: the page is locked, so
 * `start` (which sets the buffer) refuses there. Third-party documents are never edited (D2).
 */
export async function observeStudio(tab, { did, wid, eid }) {
  const url = `https://cad.onshape.com/documents/${did}/w/${wid}/e/${eid}`;
  await tab.goto(url);
  await tab.playwright.waitForLoadState({ state: 'domcontentloaded' });
  await waitEditor(tab);
  await sleep(3500);
  await install(tab);
  const locked = await evaluate(tab, () => window.__fsh.lock());
  // The notices of the loaded text: read until their number stays the same for two reads.
  let read, last = -1;
  for (let i = 0; i < 6; i++) {
    await sleep(1500);
    read = await evaluate(tab, () => window.__fsh.read());
    const n = (read.sets || []).reduce((a, s) => a + s.notices.length, 0);
    if (n === last && i >= 1) break;
    last = n;
  }
  const editorText = await evaluate(tab, () => document.querySelector('.ace_editor').env.editor.getValue());
  const doc = await readStudio(tab, did, wid, eid);
  return {
    date: new Date().toISOString(),
    url,
    locked,
    title: await evaluate(tab, () => document.title),
    editorBytes: editorText.length,
    editorSha256: sha256(editorText),
    contents: (doc.contents == null ? null : doc.contents),
    contentsSha256: doc.contents == null ? null : sha256(doc.contents),
    fetchStatus: doc.contents == null ? doc : null,
    ...read,
  };
}

/**
 * `observeStudio` for several studios, resumable like `batch` (D6). Items: `{ id, did, wid, eid }`.
 * Never writes: see `observeStudio`.
 */
export async function observeBatch(tab, items, outFile, { perCall = 6, capMs = 35000, before } = {}) {
  const done = (await loadJson(outFile)) || { schema: 1, started: new Date().toISOString(), records: {} };
  let n = 0;
  for (const it of items) {
    if (done.records[it.id]) continue;
    if (n >= perCall) break;
    if (before) await before(it);
    let rec;
    try {
      // A slow document must not hold the session: it is recorded as an error and can be tried again.
      rec = await Promise.race([observeStudio(tab, it), sleep(capMs).then(() => { throw new Error('observe timeout (' + capMs + ' ms)'); })]);
    } catch (e) {
      rec = { date: new Date().toISOString(), url: `https://cad.onshape.com/documents/${it.did}/w/${it.wid}/e/${it.eid}`, error: String(e && e.message || e).slice(0, 300) };
    }
    rec.id = it.id;
    done.records[it.id] = rec;
    await saveJson(outFile, done);
    n++;
    await sleep(500);
  }
  return { ran: n, total: Object.keys(done.records).length, of: items.length };
}

/**
 * A fresh page session. After one page session has loaded many std versions, Onshape's analysis
 * starts failing for some sources: the echo arrives, then three small frames and the bubble
 * "Onshape encountered a problem with your last operation" (observed 2026-12-07: versions 432,
 * 1521, 1540 and the Query template at 244-355 all failed in a long-lived page session and
 * settled right after a reload). A reload clears it.
 */
export async function freshSession(tab) {
  await tab.reload();
  await tab.playwright.waitForLoadState({ state: 'domcontentloaded' });
  await waitEditor(tab);
  await sleep(3500);
  return install(tab);
}

/** Signed-in check. Stops (throws) when the session is gone — never handle credentials here. */
export async function requireSession(tab) {
  const st = await evaluate(tab, () => window.__fsh.status());
  if (!st.signedInAs) throw new Error('not signed in (or not on an Onshape page): ' + JSON.stringify(st));
  if (!st.editor) throw new Error('no Feature Studio editor on this page: ' + JSON.stringify(st));
  return st;
}

/**
 * Set the studio buffer to `src` exactly, wait for Onshape's compile of it, read the notices.
 * `completion`: 'settled' (the compile transaction's final frame was seen and the line went
 * quiet), 'timeout' (it was not within `timeoutMs` — the notices are unconfirmed, do not record
 * them as observed; run the check again), 'error' (Onshape showed its own "encountered a problem
 * with your last operation" bubble: its analysis failed, `errorBubble` has the text; the panel
 * still shows the previous buffer), 'unchanged' (the buffer already held this text; its
 * notices were on show). A quiet line is not a completion: the main reply can take seconds
 * while an imported module is loaded. Collapsed notices are expanded before reading, so every
 * one carries its line:column.
 */
export async function run(tab, src, { quietMs = 700, minMs = 2500, timeoutMs = 40000 } = {}) {
  let started = await evaluate(tab, (text) => window.__fsh.start(text), src);
  if (started.stale) {
    // the buffer holds this text but its compile never finished: recompile through a neutral one
    await run(tab, NEUTRAL, { quietMs, timeoutMs: 12000 });
    started = await evaluate(tab, (text) => window.__fsh.start(text), src);
  }
  const t0 = Date.now();
  let st;
  for (;;) {
    st = await evaluate(tab, (q) => window.__fsh.poll(q), quietMs);
    const done = started.unchanged ? st.elapsed >= 1500 : st.phase === 'settled' && st.elapsed >= minMs;
    if (done || st.errorBubble || st.elapsed >= timeoutMs || Date.now() - t0 > timeoutMs + 10000) break;
    await sleep(200);
  }
  const read = await evaluate(tab, () => window.__fsh.read());
  const errorBubble = st.errorBubble || null;
  if (errorBubble) await evaluate(tab, () => window.__fsh.dismissBubble());
  const completion = started.unchanged ? 'unchanged' : st.phase === 'settled' && !errorBubble ? 'settled' : errorBubble ? 'error' : 'timeout';
  return { ...started, completion, errorBubble, timing: st, ...read };
}

const NEUTRAL = 'FeatureScript 3132;\n';

export const sha256 = (text) => createHash('sha256').update(text, 'utf8').digest('hex');

/** `run` for a file on disk; the record carries the file's hash and its header version. */
export async function runFile(tab, path, opts = {}) {
  const src = await readFile(path, 'utf8');
  const rec = await run(tab, src, opts);
  const m = /^FeatureScript (\d+);/.exec(src);
  return {
    date: new Date().toISOString(),
    method: 'tools/onshape harness: buffer set, uncommitted; notices panel DOM',
    file: path,
    sha256: sha256(src),
    header_version: m ? Number(m[1]) : null,
    ...rec,
  };
}

/** REST with the session's cookies, through the page (async there: polled here). */
export async function rest(tab, method, url, body) {
  const id = 'r' + Date.now() + Math.random().toString(36).slice(2, 7);
  await evaluate(tab, (a) => window.__fsh.rest(a.id, a.method, a.url, a.body), { id, method, url, body });
  for (let i = 0; i < 40; i++) {
    const r = await evaluate(tab, (i) => window.__fsh.restResult(i), id);
    if (r && r.done) {
      let json = null;
      try {
        json = JSON.parse(r.text);
      } catch (e) {
        /* not json */
      }
      return { status: r.status, error: r.error, headers: r.headers, text: r.text, json };
    }
    await sleep(250);
  }
  return { status: null, error: 'rest timeout' };
}

const docPath = (s = SESSION) => `/documents/d/${s.verifyDid}/w/${s.verifyWid}`;

/** Read a Feature Studio's committed source. Any document the session may read; never writes. */
export async function readStudio(tab, did, wid, eid) {
  const r = await rest(tab, 'GET', `/api/featurestudios/d/${did}/w/${wid}/e/${eid}`);
  return r.json && typeof r.json.contents === 'string' ? r.json : { ...r, contents: null };
}

export async function elements(tab, did = SESSION.verifyDid, wid = SESSION.verifyWid) {
  const r = await rest(tab, 'GET', `/api/documents/d/${did}/w/${wid}/elements`);
  if (!Array.isArray(r.json)) return { ...r, json: null };
  return r;
}

/** Restore the studio buffer to the committed source (leaves no pending edit for the owner). */
export async function restore(tab, eid) {
  const cur = await evaluate(tab, () => document.querySelector('.ace_editor').env.editor.getValue());
  const doc = await readStudio(tab, SESSION.verifyDid, SESSION.verifyWid, eid);
  if (doc.contents == null) throw new Error('cannot read the committed source: ' + JSON.stringify(doc).slice(0, 200));
  const rec = await run(tab, doc.contents);
  return { wasClean: cur === doc.contents, nowEqual: rec.unchanged || rec.bufEqual, completion: rec.completion };
}

/**
 * The Phase 0 probe (docs/retired/v6-plan.md D4/D5), as one record: is the session signed in, which FeatureScript
 * parser does the account have (D5: re-record the checks when it is not the reference version),
 * and what does the harness rely on. `tools/onshape/probe.py` reads and gates on it.
 */
export async function probe(tab, { referenceVersion = 3132 } = {}) {
  const status = await evaluate(tab, () => window.__fsh.status());
  const out = { date: new Date().toISOString(), status };
  if (!status.signedInAs) return out;
  const els = await elements(tab);
  out.elements = (els.json || []).map((e) => ({ id: e.id, name: e.name, type: e.elementType }));
  const r = await rest(tab, 'GET', `/api/featurestudios/d/${SESSION.verifyDid}/w/${SESSION.verifyWid}/e/${SESSION.elements.featureStudio1}`);
  const studio = r.json && typeof r.json.contents === 'string' ? r.json : null;
  // `on-version` (the Onshape build) is on every API response
  out.onshapeVersion = (r.headers && r.headers['on-version']) || null;
  out.studio = !studio ? { error: r.error || r.status } : {
    serializationVersion: studio.serializationVersion,
    sourceMicroversion: studio.sourceMicroversion,
    bytes: studio.contents.length,
  };
  // A header newer than the parser is a parse-stage error that names the parser's version.
  const v = await run(tab, 'FeatureScript 99999;\n');
  out.parserProbe = { completion: v.completion, notices: (v.sets.find((s) => s.element === 'Feature Studio 1') || {}).notices || [] };
  const m = /newer than parser\((\d+)\)/.exec(JSON.stringify(out.parserProbe.notices));
  out.parserVersion = m ? Number(m[1]) : null;
  out.referenceVersion = referenceVersion;
  out.versionMatches = out.parserVersion === referenceVersion;
  await restore(tab, SESSION.elements.featureStudio1);
  return out;
}

// ---- files: only harness output (captures) goes through here ----
export async function saveJson(path, data) {
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, JSON.stringify(data, null, 1) + '\n');
}
export async function loadJson(path) {
  try {
    return JSON.parse(await readFile(path, 'utf8'));
  } catch (e) {
    if (e.code === 'ENOENT') return null;
    throw e;
  }
}

/**
 * Run several sources one after another, keeping every record in `outFile` as it completes, so a
 * session can stop and resume (D6). Items: `{ id, src, path }` (path: read from disk).
 */
export async function batch(tab, items, outFile, { opts = {}, perCall = 8, before } = {}) {
  const done = (await loadJson(outFile)) || { schema: 1, started: new Date().toISOString(), records: {} };
  let n = 0;
  for (const it of items) {
    if (done.records[it.id]) continue;
    if (n >= perCall) break;
    if (before) await before(it);
    const src = it.path ? await readFile(it.path, 'utf8') : it.src;
    const m = /^FeatureScript (\d+);/.exec(src);
    let rec;
    // "error" (Onshape's own "encountered a problem" bubble) and "timeout" are not observations:
    // the analysis failed. Each is retried in a fresh page session (see `freshSession`).
    for (let attempt = 1; ; attempt++) {
      rec = {
        date: new Date().toISOString(),
        id: it.id,
        path: it.path || null,
        sha256: sha256(src),
        header_version: m ? Number(m[1]) : null,
        attempt,
        ...(await run(tab, src, opts)),
      };
      if (rec.completion === 'settled' || rec.completion === 'unchanged' || attempt >= (opts.attempts || 3)) break;
      await sleep(1500);
      await freshSession(tab);
    }
    done.records[it.id] = rec;
    await saveJson(outFile, done);
    n++;
    await sleep(400);
  }
  return { ran: n, total: Object.keys(done.records).length, of: items.length };
}

/**
 * Find the first std version at which Onshape's answer to a source changes (the v6 plan: the
 * version cutoffs were guessed). Binary search over the real std versions (ascending numbers;
 * `tools/onshape/std_versions.txt`), `template(v)` gives the source for header and import
 * version v, `answer(notices)` names what Onshape showed (a string). Every probe is kept in
 * `outFile` with its notices, so a search resumes and the record is the evidence. Returns the
 * probes and `first`: the lowest version whose answer differs from the one at `versions[lo]`
 * (null when nothing changes in the range) — or `unclear` when the answer at an end of the
 * range is inconclusive. A version whose compile Onshape does not finish is probed twice, then
 * its neighbours are asked instead (observed: geometry.fs at 1204.0, 2026-12-07).
 */
export async function versionSearch(tab, { versions, template, answer, lo = 0, hi = versions.length - 1, outFile }) {
  const data = (await loadJson(outFile)) || { schema: 1, probes: {} };
  const seen = new Map(Object.values(data.probes).map((p) => [p.v, p.answer]));
  const INCONCLUSIVE = 'inconclusive: Onshape did not finish the compile';
  const ask = async (v) => {
    if (seen.has(v)) return seen.get(v);
    let probe = null;
    for (let attempt = 1; attempt <= 2; attempt++) {
      const rec = await run(tab, template(v));
      const notices = rec.sets.flatMap((s) => s.notices.map((n) => `${n.line}:${n.col} [${n.severity}] ${n.message}`));
      const a = rec.completion === 'settled' || rec.completion === 'unchanged' ? answer(notices) : INCONCLUSIVE;
      probe = { date: new Date().toISOString(), v, answer: a, attempts: attempt, completion: rec.completion, notices };
      if (a !== INCONCLUSIVE) break;
      await sleep(1000);
      await freshSession(tab);
    }
    data.probes[String(v)] = probe;
    await saveJson(outFile, data);
    seen.set(v, probe.answer);
    return probe.answer;
  };
  let a = await ask(versions[lo]);
  let b = await ask(versions[hi]);
  const base = a;
  if (a === INCONCLUSIVE || b === INCONCLUSIVE) return { ...data, first: null, unclear: true, note: `inconclusive at an end of the range (${versions[lo]}: ${a}; ${versions[hi]}: ${b})` };
  if (a === b) return { ...data, first: null, note: `same answer at ${versions[lo]} and ${versions[hi]}: ${a}` };
  // invariant: the answer at versions[l] is `base`, the answer at versions[h] is not
  let l = lo;
  let h = hi;
  while (h - l > 1) {
    const m = Math.floor((l + h) / 2);
    let mid = null;
    for (const k of [0, -1, 1, -2, 2, -3, 3, -4, 4]) {
      const i = m + k;
      if (i <= l || i >= h) continue;
      const ans = await ask(versions[i]);
      if (ans !== INCONCLUSIVE) {
        mid = i;
        break;
      }
    }
    if (mid === null) return { ...data, first: null, unclear: true, note: `no conclusive probe between ${versions[l]} and ${versions[h]}` };
    if (seen.get(versions[mid]) === base) l = mid;
    else h = mid;
  }
  const flip = await ask(versions[h]);
  const below = await ask(versions[l]);
  const monotonic = flip !== base && below === base;
  return { ...data, first: versions[h], firstAnswer: flip, below: versions[l], belowAnswer: below, monotonic, probesRun: seen.size };
}
