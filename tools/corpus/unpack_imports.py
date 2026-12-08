#!/usr/bin/env python3
"""unpack_imports.py [--capture FILE]

Phase 4 of the v6 plan (`docs/retired/v6-plan.md`): what became of the element ids the import map could not resolve
(`UNRESOLVED_IMPORTS.md`). `tools/onshape/fetch_imports.mjs` read each id with the session
(read-only): a Feature Studio of another document (fetched: written beside the other pulled
studios and added to the manifest, so the import map resolves it), an element that is no
Feature Studio (a BLOB: the image of a feature dialog; or a Part Studio: nothing a FeatureScript
import can use), or an inaccessible document (403: private or deleted).

The capture holds the fetched sources (third-party, local testing only: never committed, see
README.md); `UNRESOLVED_IMPORTS.md` (ids only) is rewritten as the status of every id.
"""
import argparse, json, os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths

ROOT = paths.ROOT
CAPTURE = os.path.join(ROOT, 'runs', 'onshape', 'captures', 'p4-fetch.json')
UNRESOLVED = os.path.join(ROOT, 'tools', 'corpus', 'UNRESOLVED_IMPORTS.md')
REPO_MANIFEST = os.path.join(ROOT, 'tools', 'corpus', 'manifest.json')
LOCAL_MANIFEST = os.path.join(paths.MODELS, 'manifest.json')


def slug(name):
    return re.sub(r'[^a-z0-9]+', '-', name.lower()).strip('-') or 'studio'


def header_version(src):
    m = re.match(r'FeatureScript (\d+);', src)
    return m.group(1) if m else ''


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('--capture', default=CAPTURE)
    a = ap.parse_args()
    cap = json.load(open(a.capture))
    items = {i['id']: i for i in json.load(open(os.path.join(os.path.dirname(a.capture), 'p4-items.json')))}
    local = json.load(open(LOCAL_MANIFEST))
    known = {s['eid'] for s in local}
    fetched = []
    for eid, rec in sorted(cap['records'].items()):
        if not rec.get('contents') or eid in known:
            continue
        doc_dir = '%s__%s' % (slug(rec.get('documentName') or 'document'), rec['did'][:8])
        rel = os.path.join(doc_dir, slug(rec['elementName'] or eid) + '.fs')
        os.makedirs(os.path.join(paths.MODELS, doc_dir), exist_ok=True)
        with open(os.path.join(paths.MODELS, rel), 'w', encoding='utf-8') as f:
            f.write(rec['contents'])
        imports = re.findall(r'^\s*(?:export\s+)?(?:[A-Za-z_]\w*::)?import\s*\(\s*path\s*:\s*"([^"]*)"\s*,\s*version\s*:\s*"([^"]*)"', rec['contents'], re.M)
        entry = {'did': rec['did'], 'wid': rec['workspace'], 'eid': eid, 'doc_name': rec.get('documentName') or '',
                 'owner': rec.get('owner') or 'not returned by the API', 'studio_name': rec['elementName'], 'path': rel,
                 'version_header': header_version(rec['contents']), 'lines': str(rec['contents'].count('\n')),
                 'bytes': str(len(rec['contents'].encode('utf-8'))),
                 'imports': json.dumps([{'path': p, 'version': v} for p, v in imports], ensure_ascii=False),
                 'pulled': 'v6 phase 4, by element id (%s)' % rec['date'][:10]}
        local.append(entry)
        fetched.append((eid, rel))
    if fetched:
        json.dump(local, open(LOCAL_MANIFEST, 'w'), indent=1, ensure_ascii=False)
        repo = json.load(open(REPO_MANIFEST))
        repo['studios'] = local
        with open(REPO_MANIFEST, 'w') as f:
            json.dump(repo, f, indent=1, ensure_ascii=False)
            f.write('\n')
    # the status of every id
    by = {}
    for eid, rec in sorted(cap['records'].items(), key=lambda kv: (kv[1]['kind'], kv[1]['did'], kv[0])):
        if rec.get('contents'):
            st = 'fetched'
        elif rec.get('otherType'):
            st = 'image (BLOB element)' if rec.get('elementType') == 'BLOB' else 'element of another type (%s)' % rec.get('elementType')
        elif rec.get('gone'):
            st = 'inaccessible (%s)' % rec.get('status')
        else:
            st = 'not fetched (%s)' % rec.get('status')
        by.setdefault((rec['kind'], st), []).append((eid, rec, items.get(eid, {})))
    n = {k: len(v) for k, v in by.items()}
    md = ['# Unresolved imports of the corpus: what they are', '',
          'The non-std `import(path : "...")` statements of the pulled models that `corpus/import-map.json` could not resolve '
          '(v5): 78 sites naming 63 element ids. Phase 4 of the v6 plan read each id with the session (read-only; '
          '`tools/onshape/fetch_imports.mjs`, `unpack_imports.py`); this file is the result (ids only, no sources).', '',
          '| kind | status | ids |', '|---|---|---:|']
    for (kind, st), v in sorted(by.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        md.append('| %s | %s | %d |' % ('another document' if kind == 'external' else 'the same document', st, len(v)))
    md += ['', 'A **BLOB** is the image of a feature dialog (`image::import(path : "<element id>", ...)`), which exports no '
           'name: such an import is not an unresolved module, and the linter does not report it. A fetched studio is in the '
           'manifest and the import map. An inaccessible document (403) is private or deleted: its imports stay unresolved, '
           'and the linter says so per file.', '']
    for (kind, st), v in sorted(by.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        md += ['## %s: %s (%d)' % ('another document' if kind == 'external' else 'the same document', st, len(v)), '']
        for eid, rec, it in v:
            where = rec.get('path') or ''
            md.append('- `%s`%s%s' % (eid, ' — `%s`' % where if where else '', ' (imported by `%s`)' % it['importer'] if it.get('importer') else ''))
        md.append('')
    open(UNRESOLVED, 'w').write('\n'.join(md) + '\n')
    print('fetched studios written:', fetched or 'none new')
    print('ids by status:', {('%s %s' % k): v for k, v in n.items()})


if __name__ == '__main__':
    main()
