#!/usr/bin/env python3
"""same.py <tagA> <tagB>: are two measure.py runs identical (every diagnostic)?"""
import json,sys,os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
a,b=sys.argv[1:3]; ok=True
for f in sorted(os.listdir(os.path.join(paths.RUNS,a))):
    if f=='summary.json' or not os.path.exists(os.path.join(paths.RUNS,b,f)): continue
    A=json.load(open(os.path.join(paths.RUNS,a,f)))['diagnostics']; B=json.load(open(os.path.join(paths.RUNS,b,f)))['diagnostics']
    k=lambda d:(d['file'],d['byte_start'],d['rule'],d['severity'],d['message'],d['basis'])
    sa,sb=sorted(map(k,A)),sorted(map(k,B))
    if sa!=sb:
        ok=False; print(f, 'DIFF', len(sa), len(sb))
        for x in sorted(set(sa)^set(sb))[:8]: print('   ', '-' if x in set(sa) else '+', x[0].split('/')[-1], x[1:])
print('IDENTICAL' if ok else 'DIFFERENT')
