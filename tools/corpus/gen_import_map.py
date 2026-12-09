#!/usr/bin/env python3
"""gen_import_map.py [<out.json>] [--microversions <file.json>]

Writes the import map of the pulled corpus from its manifest: for every studio two keys,
its element id and its `<did>/<wid>/<eid>` path (the two forms `import(path : "...")` takes),
each naming the studio file relative to the map, so the map works wherever the corpus is
kept (fs-analysis `ImportMap::load` resolves relative values against the map's directory).

A studio whose microversion the manifest records is written as an object, so that the
linter can tell which microversion the file holds:

    { "<element id>": { "file": "studio.fs", "microversion": "abc123" } }

An element that is pinned at several microversions can hold one version each: the key
then carries the microversion (`"<element id>@abc123"`), and the linter reads the file the
import asks for (see `tools/onshape/fetch_microversions.mjs`).

`--microversions <file.json>` adds the microversion of each studio (the records of
`tools/onshape/fetch_microversions.mjs`: `{ "<element id>": { "microversion": "..." } }`),
so that the linter can tell which microversion a file holds.

Default output: `corpus/import-map.json` (local-only, never committed).
"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths

args = sys.argv[1:]
out = os.path.join(paths.CORPUS, 'import-map.json')
microversions = {}
for i, a in enumerate(args):
    if a == '--microversions' and i + 1 < len(args):
        microversions = json.load(open(args[i + 1]))
        del args[i:i + 2]
    elif a.startswith('--microversions='):
        microversions = json.load(open(a.split('=', 1)[1]))
        del args[i]
    elif not a.startswith('--'):
        out = a
        del args[i]
        break

# The file holds `{ "<element id>": { "microversion": "..." } }`, or the records
# of `tools/onshape/fetch_microversions.mjs` under `records`.
if 'records' in microversions:
    microversions = microversions['records']

man = json.load(open(os.path.join(paths.MODELS, 'manifest.json')))
base = os.path.relpath(paths.MODELS, os.path.dirname(os.path.abspath(out)))


def entry(studio):
    """The map's value for one studio: the file, and the microversion it holds."""
    file = os.path.join(base, studio['path'])
    microversion = studio.get('microversion')
    if not microversion:
        record = microversions.get(studio['eid'])
        if isinstance(record, dict):
            microversion = record.get('microversion')
        elif isinstance(record, str):
            microversion = record
    if microversion:
        return {'file': file, 'microversion': microversion}
    return file


m = {}
for s in man:
    value = entry(s)
    m[s['eid']] = value
    m['%s/%s/%s' % (s['did'], s['wid'], s['eid'])] = value
    # The microversion the studio itself is pinned at: the key names the
    # version, so a map may hold several versions of one element.
    microversion = value['microversion'] if isinstance(value, dict) else None
    if microversion:
        m['%s@%s' % (s['eid'], microversion)] = value

files = set()
for v in m.values():
    files.add(v['file'] if isinstance(v, dict) else v)
missing = [f for f in files if not os.path.isfile(os.path.join(os.path.dirname(os.path.abspath(out)), f))]
if missing:
    sys.exit('%d mapped files do not exist, e.g. %s' % (len(missing), missing[0]))
json.dump(m, open(out, 'w'), indent=1)
with_version = sum(1 for v in m.values() if isinstance(v, dict))
print(out, len(m), 'entries ->', len(files), 'studio files,', with_version, 'with a microversion')
