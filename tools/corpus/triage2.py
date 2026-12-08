#!/usr/bin/env python3
"""triage by rule with version correlation. usage: triage2.py <corpus_dir> <multifile.json> <severity> [examples] [rule]
SEL=models|std|all restricts the output. Recorded dumps name files under their original root;
paths.local maps them onto this repository."""
import json,sys,os,collections,re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
root,mf,sevf=sys.argv[1],sys.argv[2],sys.argv[3]; ne=int(sys.argv[4]) if len(sys.argv)>4 else 3; only=sys.argv[5] if len(sys.argv)>5 else None
man={m['path']:m for m in json.load(open(os.path.join(root,'manifest.json')))}
SEL=os.environ.get('SEL','all')   # all | std | models
def inset(x):
    isstd=os.path.relpath(x['file'],root).startswith('std__')
    return SEL=='all' or (SEL=='std')==isstd
d=[x for x in json.load(open(mf))['diagnostics'] if x['severity']==sevf]
for x in d: x['file']=os.path.realpath(paths.local(x['file']))   # measure.py sets lint through the tmp-models links
d=[x for x in d if inset(x)]
by=collections.defaultdict(list)
for x in d: by[x['rule']].append(x)
def ver(x):
    p=os.path.relpath(x['file'],root); return man[p]['version_header']
for r in sorted(by,key=lambda r:-len(by[r])):
    if only and r!=only: continue
    xs=by[r]; vs=collections.Counter(ver(x) for x in xs)
    print('='*6,r,len(xs),'files',len({x['file'] for x in xs}),'docs',len({os.path.relpath(x['file'],root).split('/')[0] for x in xs}))
    vv=sorted(vs.items(),key=lambda kv:int(kv[0]))
    print('  versions:',' '.join('%s:%d'%kv for kv in vv))
    msgs=collections.Counter(re.sub(r'`[^`]*`','`X`',x['message'])[:100] for x in xs); print('  msg kinds:',msgs.most_common(4))
    seen=set()
    for x in sorted(xs,key=lambda x:-int(ver(x)))  [:0]: pass
    k=0
    for x in xs:
        key=(x['file'],re.sub(r'`[^`]*`','X',x['message']))
        if key in seen: continue
        seen.add(key)
        L=open(x['file'],errors='replace').read().split('\n')
        print('  %s:%d [v%s] | %s'%(os.path.relpath(x['file'],root),x['line'],ver(x),L[x['line']-1].strip()[:130])); print('       ',x['message'][:240])
        k+=1
        if k>=ne: break
