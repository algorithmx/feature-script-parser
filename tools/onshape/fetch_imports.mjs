// Phase 4 of the v6 plan (`docs/retired/v6-plan.md`): fetch the Feature Studios the corpus imports but could not pull, by
// element id, with the session's cookies and READ-ONLY requests (D2: a third-party document is
// read, never written). Runs only inside the ZCode `js` tool, like driver.mjs.
//
//   const f = await import(pathToFileURL('<repo>/tools/onshape/fetch_imports.mjs').href);
//   await f.fetchImports(tab, items, outFile);      // items: [{ id, did, wid, eid, kind }]
//
// Per id: the Feature Studio endpoint with the id's own document/workspace; when that fails, the
// element is looked up in the document's workspaces (enumerated once per document) to record what
// it is -- a Feature Studio in another workspace (then fetched there), an element of another type,
// or gone (403/404). The record holds the source (`contents`) for the Python side to unpack.
import { join } from 'node:path';
import { saveJson, loadJson, SESSION } from './driver.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function get(tab, h, url) {
  await sleep(300);
  const r = await h.rest(tab, 'GET', url);
  let json = r.json;
  if (!json && r.text && r.text.length < 400) json = { raw: r.text };
  return { status: r.status, json: json === null ? undefined : json, error: r.error };
}

export async function fetchImports(tab, items, outFile, { perCall = 14, h } = {}) {
  const done = (await loadJson(outFile)) || { schema: 1, started: new Date().toISOString(), records: {}, workspaces: {} };
  let n = 0;
  for (const it of items) {
    if (done.records[it.id]) continue;
    if (n >= perCall) break;
    const rec = { date: new Date().toISOString(), ...it };
    const fsUrl = (wid) => `/api/featurestudios/d/${it.did}/w/${wid}/e/${it.eid}`;
    let r = await get(tab, h, fsUrl(it.wid));
    if (r.status === 200 && r.json && typeof r.json.contents === 'string') {
      Object.assign(rec, { status: 200, name: r.json.name, elementType: 'FEATURESTUDIO', workspace: it.wid, contents: r.json.contents, microversion: r.json.sourceMicroversion });
    } else {
      // diagnose: where (else) is the element, and of what type?
      if (!done.workspaces[it.did]) {
        const w = await get(tab, h, `/api/documents/d/${it.did}/workspaces`);
        done.workspaces[it.did] = w.status === 200 && Array.isArray(w.json) ? w.json.map((x) => ({ id: x.id, name: x.name })) : { error: w.status };
        await saveJson(outFile, done);
      }
      const ws = Array.isArray(done.workspaces[it.did]) ? done.workspaces[it.did] : [];
      let found = null;
      const tried = [];
      for (const w of ws) {
        const e = await get(tab, h, `/api/documents/d/${it.did}/w/${w.id}/elements`);
        tried.push({ wid: w.id, status: e.status });
        const el = e.status === 200 && Array.isArray(e.json) ? e.json.find((x) => x.id === it.eid) : null;
        if (el) { found = { ...el, wid: w.id }; break; }
      }
      rec.lookup = { firstStatus: r.status, firstError: r.error, workspaces: ws.length, tried };
      if (!found) {
        Object.assign(rec, { status: r.status, gone: true });
      } else if (found.elementType === 'FEATURESTUDIO') {
        const f = await get(tab, h, fsUrl(found.wid));
        Object.assign(rec, f.status === 200 && f.json && typeof f.json.contents === 'string'
          ? { status: 200, name: f.json.name, elementType: 'FEATURESTUDIO', workspace: found.wid, contents: f.json.contents, microversion: f.json.sourceMicroversion }
          : { status: f.status, gone: true, name: found.name, elementType: found.elementType });
      } else {
        Object.assign(rec, { status: r.status, name: found.name, elementType: found.elementType, otherType: true, workspace: found.wid });
      }
    }
    done.records[it.id] = rec;
    await saveJson(outFile, done);
    n++;
  }
  return { ran: n, total: Object.keys(done.records).length, of: items.length };
}
