// Record the microversion of every studio of the corpus.
//
// An import of another tab carries a microversion (`import(path : "...", version : "<microversion>")`),
// and the linter can only tell whether it read the text the import pins when the import map
// says which microversion a file holds. This tool reads that microversion for every studio of
// the manifest: one READ-ONLY request per studio, no contents, nothing written to Onshape.
//
// Runs only inside the ZCode `js` tool, like driver.mjs.
//
//   const f = await import(pathToFileURL('<repo>/tools/onshape/fetch_microversions.mjs').href);
//   await f.fetchMicroversions(tab, manifestPath, outFile, { h });
//
// The output holds the studio's ids and its microversion, nothing else. `tools/corpus/
// gen_import_map.py` turns it into the import map's `microversion` fields.
import { readFile } from 'node:fs/promises';

import { saveJson, loadJson } from './driver.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function get(tab, h, url) {
  await sleep(250);
  const r = await h.rest(tab, 'GET', url);
  return { status: r.status, json: r.json, error: r.error };
}

/**
 * Read the microversion of every studio of the manifest.
 *
 * @param tab      the browser tab (the session's cookies)
 * @param manifest the manifest file (tools/corpus/manifest.json)
 * @param outFile  where the records are written
 * @param h        the page harness handle (from driver.mjs)
 */
export async function fetchMicroversions(tab, manifest, outFile, { h, perCall = 40 } = {}) {
  const data = JSON.parse(await readFile(manifest, 'utf8'));
  const studios = data.studios || data;
  const done = (await loadJson(outFile)) || { schema: 1, started: new Date().toISOString(), records: {} };
  let n = 0;
  for (const s of studios) {
    const key = s.eid;
    if (done.records[key]) continue;
    if (n >= perCall) break;
    const url = `/api/featurestudios/d/${s.did}/w/${s.wid}/e/${s.eid}`;
    const r = await get(tab, h, url);
    n += 1;
    if (r.status === 200 && r.json && typeof r.json.sourceMicroversion === 'string') {
      done.records[key] = {
        date: new Date().toISOString(),
        did: s.did,
        wid: s.wid,
        eid: s.eid,
        microversion: r.json.sourceMicroversion,
        name: r.json.name,
      };
    } else {
      done.records[key] = { date: new Date().toISOString(), did: s.did, wid: s.wid, eid: s.eid, error: `status ${r.status}` };
    }
    await saveJson(outFile, done);
  }
  const ok = Object.values(done.records).filter((r) => r.microversion).length;
  console.log(`${ok} of ${Object.keys(done.records).length} studios have a microversion`);
  return done;
}
