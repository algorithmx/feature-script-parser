#!/usr/bin/env python3
"""Generate the browser pull scripts (pull1.js, pull2.js, ...) for the corpus.

usage: gen_pull_scripts.py [--manifest manifest.json] [--docs ids.txt] [--chunk 23] [--out DIR]

Document ids come from the sources-free manifest (studios + skipped), or from a
text file with one Onshape document id per line. Each script is pasted into the
DevTools console of a tab on https://cad.onshape.com while signed in: it reads
every Feature Studio of each document through the Onshape REST API with the
session's own cookies (same origin), and downloads fs-pull-N.json. Then run
unpack.py. Nothing is sent anywhere else.
"""
import argparse, json, os

ap = argparse.ArgumentParser()
here = os.path.dirname(os.path.abspath(__file__))
ap.add_argument('--manifest', default=os.path.join(here, 'manifest.json'))
ap.add_argument('--docs')
ap.add_argument('--chunk', type=int, default=23)
ap.add_argument('--out', default='.')
a = ap.parse_args()

if a.docs:
    ids = [l.strip() for l in open(a.docs) if l.strip() and not l.startswith('#')]
else:
    m = json.load(open(a.manifest))
    ids = []
    for s in m['studios'] + m['skipped']:
        if s['did'] not in ids:
            ids.append(s['did'])

TEMPLATE = ("(async()=>{const D=%s,R=[],S=m=>new Promise(r=>setTimeout(r,m)),G=async u=>{const r=await fetch(u,{headers:{Accept:'application/json'}});"
            "if(!r.ok)throw r.status+' '+u;return r.json()};let i=0;for(const d of D){i++;const o={did:d,st:[]};try{const c=await G('/api/documents/'+d);"
            "o.name=c.name;o.owner=c.owner&&c.owner.name;const w=o.wid=c.defaultWorkspace.id;for(const e of await G(`/api/documents/d/${d}/w/${w}/elements?elementType=FEATURESTUDIO`)){"
            "await S(250);try{o.st.push({eid:e.id,name:e.name,src:(await G(`/api/featurestudios/d/${d}/w/${w}/e/${e.id}`)).contents})}catch(x){o.st.push({eid:e.id,name:e.name,err:''+x})}}}"
            "catch(x){o.err=''+x}R.push(o);document.title='pull%d '+i+'/'+D.length;await S(300)}const a=document.createElement('a');"
            "a.href=URL.createObjectURL(new Blob([JSON.stringify(R)]));a.download='fs-pull-%d.json';document.body.append(a);a.click();"
            "document.title='DONE%d '+R.filter(o=>!o.err).length+' docs '+R.reduce((s,o)=>s+o.st.filter(t=>t.src).length,0)+' studios'})()")

os.makedirs(a.out, exist_ok=True)
for n, i in enumerate(range(0, len(ids), a.chunk), 1):
    p = os.path.join(a.out, 'pull%d.js' % n)
    open(p, 'w').write(TEMPLATE % (json.dumps(ids[i:i + a.chunk], separators=(',', ':')), n, n, n))
    print(p, len(ids[i:i + a.chunk]), 'documents')
