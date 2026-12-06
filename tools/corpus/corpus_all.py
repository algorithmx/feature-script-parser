#!/usr/bin/env python3
"""corpus_all.py <tag> <bin> [extra]: lint the whole pulled corpus (--std mirror); local only."""
import sys,os,json,subprocess,collections
tag,B=sys.argv[1],os.path.abspath(sys.argv[2]); extra=sys.argv[3:]
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
C=paths.MODELS
r=subprocess.run([B,'lint',C,'--format','json','--std',paths.STD]+extra,capture_output=True,text=True)
j=json.loads(r.stdout); os.makedirs(os.path.join(paths.RUNS,tag),exist_ok=True); json.dump(j,open(os.path.join(paths.RUNS,tag,'corpus_all.json'),'w'))
std=[d for d in j['diagnostics'] if '/std__' in d['file']]; non=[d for d in j['diagnostics'] if '/std__' not in d['file']]
for name,ds in [('all',j['diagnostics']),('non-std dirs',non),('std__ dirs',std)]:
    c=collections.Counter(d['severity'] for d in ds); print(tag,name,dict(c),'files w/ errors',len({d['file'] for d in ds if d['severity']=='error'}))
print(collections.Counter(d['rule'] for d in j['diagnostics'] if d['severity']=='error').most_common(8))
