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

function document(elements) {
  const deleted = [];
  return {
    deleted,
    async rest(tab, method, url) {
      if (method === 'DELETE') {
        const id = url.split('/').pop();
        deleted.push(id);
        elements = elements.filter(e => e.id !== id);
        return { status: 204 };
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
  assert.deepEqual(h.deleted, [scratch.id]);
  assert.deepEqual(result.after.map(e => e.id), original.map(e => e.id));
});
