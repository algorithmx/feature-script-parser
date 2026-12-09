// Creating and deleting the scratch tabs of the verification document.
//
// The round of 2026-12-08 deleted the wrong element: the context menu acts on
// the *active* tab, and the active tab was the document's own Feature Studio.
// The tab was recreated with the text it held, but its element id changed.
//
// The functions here act on an element *id*, never on what is active, and they
// check the document's element list before and after every delete: the target
// must be a Feature Studio, the elements that must remain must be there, and
// afterwards the target must be gone and the others untouched. A delete that
// cannot be checked does not happen.
//
// Runs only inside the ZCode `js` tool, like driver.mjs.
//
//   const s = await import(pathToFileURL('<repo>/tools/onshape/studios.mjs').href);
//   const keep = await s.listElements(tab, { h }); // before creating the scratch tab
//   // Create the scratch tab and retain its element id as eid.
//   await s.deleteStudio(tab, eid, { h, keep });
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
 * Delete the Feature Studio `eid` of the verification document.
 *
 * Supply the inventory taken before creating the scratch tab as `keep`.
 * The target must be the only additional element and a Feature Studio.
 * After deletion the inventory must match the original IDs again.
 */
export async function deleteStudio(tab, eid, { h, keep } = {}) {
  const { verifyDid: did, verifyWid: wid } = SESSION;
  const permanent = Object.values(SESSION.elements);
  if (permanent.includes(eid)) {
    throw new Error(`refusing to delete permanent element ${eid}`);
  }
  if (!Array.isArray(keep) || !permanent.every(id => keep.some(e => e.id === id))) {
    throw new Error('cleanup needs the complete inventory from before scratch creation');
  }
  const before = await listElements(tab, { h });
  const target = before.find((e) => e.id === eid);
  if (!target) {
    throw new Error(`the document does not hold ${eid}: ${JSON.stringify(before.map((e) => e.id))}`);
  }
  if (target.elementType !== 'FEATURESTUDIO') {
    throw new Error(`${eid} is a ${target.elementType}, not a Feature Studio: not deleted`);
  }
  const others = before.filter((e) => e.id !== eid);
  if (JSON.stringify(others.map((e) => e.id).sort()) !== JSON.stringify(keep.map((e) => e.id).sort())) {
    throw new Error(
      `the document holds ${JSON.stringify(before.map((e) => e.id))}, not the elements to keep ` +
        `(${JSON.stringify(keep.map((e) => e.id))}): not deleted`
    );
  }
  const r = await h.rest(tab, 'DELETE', `/api/documents/d/${did}/w/${wid}/e/${eid}`);
  if (r.status !== 200 && r.status !== 204 && r.status !== 404) {
    throw new Error(`the delete of ${eid} failed: ${JSON.stringify(r).slice(0, 300)}`);
  }
  await sleep(1200);
  const after = await listElements(tab, { h });
  if (after.some((e) => e.id === eid)) {
    throw new Error(`${eid} is still there after the delete`);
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
