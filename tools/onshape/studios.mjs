// Creating and deleting the scratch tabs of the verification document.
//
// The round of 2026-12-08 deleted the wrong element: the context menu acts on
// the *active* tab, and the active tab was the document's own Feature Studio.
// The tab was recreated with the text it held, but its element id changed.
//
// The functions here act on an element *id*, never on what is active, and they
// check the document's element list before and after every delete: the target
// must be a scratch tab of the type named (a Feature Studio, or a Part Studio
// for a run-time observation), the elements that must remain must be there,
// and afterwards the target must be gone and the others untouched. A delete
// that cannot be checked does not happen.
//
// Runs only inside the ZCode `js` tool, like driver.mjs.
//
//   const s = await import(pathToFileURL('<repo>/tools/onshape/studios.mjs').href);
//   const keep = await s.listElements(tab, { h }); // before creating the scratch tabs
//   // Create the scratch tabs and retain their element ids.
//   await s.deleteStudio(tab, partStudioId, { h, keep, elementType: 'PARTSTUDIO', also: [featureStudioId] });
//   await s.deleteStudio(tab, featureStudioId, { h, keep });
import { SESSION } from './driver.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function get(tab, h, url) {
  await sleep(250);
  const r = await h.rest(tab, 'GET', url);
  return r;
}

/** The elements of the verification document: `{ id, name, elementType }` each. */
export async function listElements(tab, { h } = {}) {
  const { verifyDid: did, verifyWid: wid } = SESSION;
  const r = await get(tab, h, `/api/documents/d/${did}/w/${wid}/elements`);
  if (r.status !== 200 || !Array.isArray(r.json)) {
    throw new Error(`cannot read the elements of the verification document: ${JSON.stringify(r).slice(0, 300)}`);
  }
  return r.json.map((e) => ({ id: e.id, name: e.name, elementType: e.elementType }));
}

/**
 * Delete the scratch tab `eid` of the verification document: a Feature Studio,
 * or a Part Studio (`elementType: 'PARTSTUDIO'`).
 *
 * Supply the inventory taken before creating the scratch tabs as `keep`, and
 * the ids of the scratch tabs that stay as `also`. The target must be of the
 * type named, and the document must hold the inventory and the scratch tabs
 * and nothing else. After deletion the inventory must match the original IDs
 * again, the scratch tabs that stay aside.
 */
export async function deleteStudio(tab, eid, { h, keep, elementType = 'FEATURESTUDIO', also = [] } = {}) {
  const { verifyDid: did, verifyWid: wid } = SESSION;
  const permanent = Object.values(SESSION.elements);
  if (permanent.includes(eid)) {
    throw new Error(`refusing to delete permanent element ${eid}`);
  }
  if (also.includes(eid) || permanent.some((id) => also.includes(id))) {
    throw new Error(`the other scratch tabs must be scratch tabs, and not the target: ${JSON.stringify(also)}`);
  }
  if (!Array.isArray(keep)) {
    throw new Error('cleanup needs the complete inventory from before scratch creation');
  }
  const sorted = (ids) => JSON.stringify([...ids].sort());
  const expected = [...new Set([...keep.map((e) => e.id), ...also, eid])];
  const before = await listElements(tab, { h });
  // Every permanent element the document holds must be in the inventory (the document has had
  // no Assembly since before 2026-12-13: an element it no longer holds cannot be protected).
  const held = permanent.filter((id) => before.some((e) => e.id === id));
  if (!held.every((id) => keep.some((e) => e.id === id))) {
    throw new Error('cleanup needs the complete inventory from before scratch creation');
  }
  const target = before.find((e) => e.id === eid);
  if (!target) {
    throw new Error(`the document does not hold ${eid}: ${JSON.stringify(before.map((e) => e.id))}`);
  }
  if (target.elementType !== elementType) {
    throw new Error(`${eid} is a ${target.elementType}, not a ${elementType}: not deleted`);
  }
  const others = before.filter((e) => e.id !== eid);
  if (sorted(others.map((e) => e.id)) !== sorted(expected.filter((id) => id !== eid))) {
    throw new Error(
      `the document holds ${JSON.stringify(before.map((e) => e.id))}, not the elements to keep ` +
        `with the scratch tabs ${JSON.stringify(also)} (${JSON.stringify(keep.map((e) => e.id))}): not deleted`
    );
  }
  // The Element API's delete (the go client's listing: `DELETE /elements/d/{did}/w/{wid}/e/{eid}`).
  // The document API's `/documents/.../e/{eid}` answers 404 to a DELETE and deletes nothing: found
  // on 2026-12-21 by the check below, which is what decides, whatever the status said.
  const r = await h.rest(tab, 'DELETE', `/api/elements/d/${did}/w/${wid}/e/${eid}`);
  await sleep(1500);
  const after = await listElements(tab, { h });
  if (after.some((e) => e.id === eid)) {
    throw new Error(`${eid} is still there after the delete (the server answered ${r.status}: ${(r.text || '').slice(0, 200)})`);
  }
  if (JSON.stringify(after.map((e) => e.id).sort()) !== JSON.stringify(others.map((e) => e.id).sort())) {
    throw new Error(
      `the delete changed the document: it holds ${JSON.stringify(after.map((e) => e.id))} now, ` +
        `and ${JSON.stringify(others.map((e) => e.id))} before`
    );
  }
  return { deleted: eid, before, after };
}

/**
 * The elements of the verification document that the harness must not touch:
 * the Part Studio, the Assembly and the document's own Feature Studio.
 */
export async function protectedElements(tab, { h } = {}) {
  const elements = await listElements(tab, { h });
  const s = SESSION.elements;
  return elements.filter((e) => e.id === s.partStudio1 || e.id === s.featureStudio1 || e.id === s.assembly1);
}
