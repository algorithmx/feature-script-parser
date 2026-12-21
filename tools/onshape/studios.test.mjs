import assert from 'node:assert/strict';
import test from 'node:test';
import { SESSION } from './driver.mjs';
import { deleteStudio } from './studios.mjs';

const original = [
  { id: SESSION.elements.featureStudio1, elementType: 'FEATURESTUDIO' },
  { id: SESSION.elements.partStudio1, elementType: 'PARTSTUDIO' },
  { id: SESSION.elements.assembly1, elementType: 'ASSEMBLY' },
  { id: 'bom', elementType: 'BILLOFMATERIALS' },
];
const scratch = { id: 'scratch', elementType: 'FEATURESTUDIO' };

function document(elements, { answers } = {}) {
  const deleted = [];
  return {
    deleted,
    async rest(tab, method, url) {
      if (method === 'DELETE') {
        // Only the Element API's path deletes; the document API's path answers 404 and changes nothing.
        const elementApi = /^\/api\/elements\/d\/[^/]+\/w\/[^/]+\/e\/[^/]+$/.test(url);
        const id = url.split('/').pop();
        deleted.push(url);
        if (elementApi && answers !== 404) {
          elements = elements.filter(e => e.id !== id);
          return { status: 204 };
        }
        return { status: 404, text: '{"message" : "Not found."}' };
      }
      return { status: 200, json: elements };
    },
  };
}

test('cleanup requires the inventory taken before scratch creation', async () => {
  const h = document([...original, scratch]);
  await assert.rejects(deleteStudio(null, scratch.id, { h }));
  await assert.rejects(deleteStudio(null, scratch.id, { h, keep: [] }));
  assert.deepEqual(h.deleted, []);
});

test('a permanent element the document no longer holds does not block cleanup, one it holds must be in the inventory', async () => {
  const withoutAssembly = original.filter(e => e.id !== SESSION.elements.assembly1);
  const h = document([...withoutAssembly, scratch]);
  const result = await deleteStudio(null, scratch.id, { h, keep: withoutAssembly });
  assert.deepEqual(h.deleted.map(u => u.split('/').pop()), [scratch.id]);
  assert.deepEqual(result.after.map(e => e.id), withoutAssembly.map(e => e.id));
  // The Part Studio is held, so an inventory that lacks it is not complete.
  const own = document([...withoutAssembly, scratch]);
  await assert.rejects(deleteStudio(null, scratch.id, { h: own, keep: withoutAssembly.filter(e => e.id !== SESSION.elements.partStudio1) }));
  assert.deepEqual(own.deleted, []);
});

test('even an incorrect inventory cannot authorize deleting the permanent Feature Studio', async () => {
  const id = SESSION.elements.featureStudio1;
  const h = document(original);
  await assert.rejects(deleteStudio(null, id, { h, keep: original.filter(e => e.id !== id) }));
  assert.deepEqual(h.deleted, []);
});

test('an additional unrelated tab stops cleanup before any write', async () => {
  const h = document([...original, scratch, { id: 'other', elementType: 'FEATURESTUDIO' }]);
  await assert.rejects(deleteStudio(null, scratch.id, { h, keep: original }));
  assert.deepEqual(h.deleted, []);
});

test('cleanup accepts exactly one additional Feature Studio', async () => {
  const h = document([...original, scratch]);
  const result = await deleteStudio(null, scratch.id, { h, keep: original });
  assert.deepEqual(h.deleted, ['/api/elements/d/' + SESSION.verifyDid + '/w/' + SESSION.verifyWid + '/e/' + scratch.id]);
  assert.deepEqual(result.after.map(e => e.id), original.map(e => e.id));
});

test('a delete the server does not perform is reported, though it answered with a status', async () => {
  const h = document([...original, scratch], { answers: 404 });
  await assert.rejects(deleteStudio(null, scratch.id, { h, keep: original }), /still there after the delete \(the server answered 404/);
});

const scratchPs = { id: 'scratch-ps', elementType: 'PARTSTUDIO' };

test('cleanup of a scratch Part Studio beside the scratch Feature Studio, then of the other', async () => {
  const h = document([...original, scratch, scratchPs]);
  // The Part Studio goes first, named as one, with the Feature Studio as the scratch tab that stays.
  const first = await deleteStudio(null, scratchPs.id, { h, keep: original, elementType: 'PARTSTUDIO', also: [scratch.id] });
  assert.deepEqual(h.deleted.map(u => u.split('/').pop()), [scratchPs.id]);
  assert.deepEqual(first.after.map(e => e.id), [...original, scratch].map(e => e.id));
  // Without `also` the Feature Studio still there stops the delete of anything but itself.
  await assert.rejects(deleteStudio(null, scratch.id, { h, keep: original, also: [scratchPs.id] }));
  const second = await deleteStudio(null, scratch.id, { h, keep: original });
  assert.deepEqual(second.after.map(e => e.id), original.map(e => e.id));
});

test('a scratch Part Studio is deleted only as a Part Studio, and the permanent one never', async () => {
  const h = document([...original, scratch, scratchPs]);
  await assert.rejects(deleteStudio(null, scratchPs.id, { h, keep: original, also: [scratch.id] }));
  assert.deepEqual(h.deleted, []);
  const id = SESSION.elements.partStudio1;
  const own = document(original);
  await assert.rejects(deleteStudio(null, id, { h: own, keep: original.filter(e => e.id !== id), elementType: 'PARTSTUDIO' }));
  assert.deepEqual(own.deleted, []);
});
