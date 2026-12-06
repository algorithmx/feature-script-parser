import json,collections,sys,os
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
M=paths.STD+'/'
d=json.load(open('raw/std-multifile.json'))['diagnostics']
by=collections.defaultdict(list)
for x in d: by[(x['rule'],x['severity'])].append(x)
sev={'error':0,'warning':1,'info':2}
for k in sorted(by,key=lambda k:(sev[k[1]],-len(by[k]))):
    xs=by[k]; print('='*8,k,len(xs),'files',len({x['file'] for x in xs}),'basis',xs[0]['basis'])
    for x in xs[:int(sys.argv[1]) if len(sys.argv)>1 else 3]:
        L=open(x['file']).read().split('\n')
        print(' ',os.path.relpath(x['file'],M)+':%d'%x['line'],'|',L[x['line']-1].strip()[:140]); print('     ',x['message'][:230])
