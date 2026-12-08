#!/usr/bin/env python3
"""gen_import_map.py [<out.json>]

Writes the import map of the pulled corpus from its manifest: for every studio two keys,
its element id and its `<did>/<wid>/<eid>` path (the two forms `import(path : "...")` takes),
each naming the studio file relative to the map, so the map works wherever the corpus is
kept (fs-analysis `ImportMap::load` resolves relative values against the map's directory).
Default output: `corpus/import-map.json` (local-only, never committed).
"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths

out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(paths.CORPUS, 'import-map.json')
man = json.load(open(os.path.join(paths.MODELS, 'manifest.json')))
base = os.path.relpath(paths.MODELS, os.path.dirname(os.path.abspath(out)))
m = {}
for s in man:
    file = os.path.join(base, s['path'])
    m[s['eid']] = file
    m['%s/%s/%s' % (s['did'], s['wid'], s['eid'])] = file
missing = [f for f in set(m.values()) if not os.path.isfile(os.path.join(os.path.dirname(os.path.abspath(out)), f))]
if missing:
    sys.exit('%d mapped files do not exist, e.g. %s' % (len(missing), missing[0]))
json.dump(m, open(out, 'w'), indent=1)
print(out, len(m), 'entries ->', len(set(m.values())), 'studio files')
