#!/usr/bin/env python3
import json,glob,os,re,collections
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
OUT=paths.MODELS
def slug(s,n=60):
    s=re.sub(r'[^A-Za-z0-9]+','-',(s or 'unnamed')).strip('-').lower()[:n].strip('-')
    return s or 'unnamed'
docs=[]
for f in sorted(glob.glob(os.path.join(paths.PULL,'fs-pull-*.json'))): docs+=json.load(open(f))
man=[];skipped=[]
HDR=re.compile(rb'\A(?:\s|//[^\n]*\n|/\*.*?\*/)*FeatureScript\s+([^;\s]*)\s*;',re.S)
IMP=re.compile(r'import\s*\(\s*path\s*:\s*"([^"]+)"(?:\s*,\s*version\s*:\s*"([^"]*)")?')
for d in docs:
    if d.get('err'): skipped.append({'did':d['did'],'wid':d.get('wid'),'doc':d.get('name'),'err':d['err']}); continue
    dd=os.path.join(OUT,'%s__%s'%(slug(d['name']),d['did'][:8])); used=collections.Counter()
    for s in d['st']:
        if 'src' not in s:
            skipped.append({'did':d['did'],'wid':d['wid'],'eid':s['eid'],'doc':d['name'],'studio':s['name'],'err':s.get('err')}); continue
        os.makedirs(dd,exist_ok=True)
        base=slug(s['name']); used[base]+=1
        fn=base+('' if used[base]==1 else '-%d'%used[base])+'.fs'
        b=s['src'].encode('utf-8'); open(os.path.join(dd,fn),'wb').write(b)
        m=HDR.match(b); imps=IMP.findall(s['src'])
        man.append(dict(did=d['did'],wid=d['wid'],eid=s['eid'],doc_name=d['name'],owner=d.get('owner'),studio_name=s['name'],
            path=os.path.relpath(os.path.join(dd,fn),OUT),version_header=m.group(1).decode() if m else None,lines=s['src'].count('\n')+1,bytes=len(b),
            imports=[dict(path=p,version=v) for p,v in imps]))
json.dump(man,open(os.path.join(OUT,'manifest.json'),'w'),indent=1,ensure_ascii=False)
json.dump(skipped,open(os.path.join(OUT,'skipped.json'),'w'),indent=1,ensure_ascii=False)
open(os.path.join(OUT,'README.md'),'w').write('''# Third-party FeatureScript sources: LOCAL TESTING ONLY

These files were pulled from public Onshape documents listed in https://github.com/dcowden/featurescript (README of an awesome-list).
They are **third-party works with no stated license**. They are kept here only as a local test corpus for the FeatureScript linter.

* Do NOT copy them into the linter repository, a zip, a release or any fixture. Fixtures must be derived minimal snippets written by us.
* Do NOT redistribute. Authors/owners and source ids (document/workspace/element) are in `manifest.json`.
* The repository dcowden/featurescript contains no `.fs` files; it is only a link list. This directory is not part of it.
* `skipped.json` lists documents/studios that returned 403/404 and were skipped.
* Grammar authority remains the official Onshape documentation (https://cad.onshape.com/FsDoc/); these sources are test data, never grammar evidence.
''')
print(len(man),'studios',len({m['did'] for m in man}),'docs',sum(m['lines'] for m in man),'lines',len(skipped),'skipped')
