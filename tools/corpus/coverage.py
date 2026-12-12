#!/usr/bin/env python3
"""AST construct + call coverage: corpus vs linter fixtures.  usage: coverage.py <corpus_dir> <fixtures_dir> out.json [--jobs N]
--jobs bounds how many `fscript dump` children run at once (default 2): each child holds a whole
AST dump, and several large files at once is what exhausted this machine (M14)."""
import sys,os,json,subprocess,collections,argparse
from concurrent.futures import ThreadPoolExecutor
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
_p=argparse.ArgumentParser()
_p.add_argument('corpus_dir'); _p.add_argument('fixtures_dir'); _p.add_argument('out_json')
_p.add_argument('--jobs',type=int,default=2,help='concurrent fscript dump children (default 2)')
Ar,_=_p.parse_known_args()
B=paths.BIN
with open(paths.STD_INDEX, encoding='utf-8') as _fh:
    IDX=json.load(_fh)
STDSYM=set()
for m in IDX['modules'].values():
    for e in m:
        if e['kind'] in ('function','predicate','method','builtin'): STDSYM.add(e['name'])
SKIP=os.environ.get('SKIP_DIR_PREFIX','')
def fsfiles(r): return sorted(os.path.join(dp,f) for dp,_,fn in os.walk(r) for f in fn if f.endswith('.fs') and not (SKIP and os.path.relpath(dp,r).startswith(SKIP)))
def walk(n,kinds,calls,defs,subs):
    if isinstance(n,dict):
        for k,v in n.items():
            if k=='kind' and isinstance(v,dict) and len(v)==1:
                kk=next(iter(v)); kinds[kk]+=1
                body=v[kk]
                if kk=='Call' and body['callee']['kind'].get('Ident'): calls[body['callee']['kind']['Ident']]+=1
                if kk=='Call' and 'Member' in body['callee']['kind']: calls['.'+body['callee']['kind']['Member'].get('name',{}).get('name','?') if isinstance(body['callee']['kind']['Member'],dict) else '.?']+=1
                if isinstance(body,dict):
                    for sk in ('op','kind'):
                        if isinstance(body.get(sk),str): subs[f'{kk}.{body[sk]}']+=1
                    for sk,sv in body.items():
                        if isinstance(sv,bool) and sv: subs[f'{kk}.{sk}']+=1
                        if sk in('op','style','form','mode','typeop') and isinstance(sv,str): subs[f'{kk}.{sk}={sv}']+=1
            walk(v,kinds,calls,defs,subs)
    elif isinstance(n,list):
        for v in n: walk(v,kinds,calls,defs,subs)
def one(p):
    r=subprocess.run([B,'dump',p,'--json'],capture_output=True,text=True)
    if r.returncode!=0: return None
    try: d=json.loads(r.stdout)
    except Exception: return None
    kinds,calls,subs,defs=collections.Counter(),collections.Counter(),collections.Counter(),{}
    walk(d,kinds,calls,defs,subs); return kinds,calls,subs
def agg(root):
    fs=fsfiles(root)
    with ThreadPoolExecutor(Ar.jobs) as ex: rs=list(ex.map(one,fs))
    K,C,S=collections.Counter(),collections.Counter(),collections.Counter()
    ok=0
    for r in rs:
        if r: ok+=1; K.update(r[0]);C.update(r[1]);S.update(r[2])
    return {'files':len(fs),'parsed':ok,'kinds':K,'calls':C,'subs':S}
corp=agg(Ar.corpus_dir); fx=agg(Ar.fixtures_dir)
out={'corpus':{k:(dict(v) if isinstance(v,collections.Counter) else v) for k,v in corp.items()},
     'fixtures':{k:(dict(v) if isinstance(v,collections.Counter) else v) for k,v in fx.items()},
     'std_symbols_known':len(STDSYM)}
with open(Ar.out_json,'w',encoding='utf-8') as _fh:
    json.dump(out,_fh,indent=1)
print(corp['files'],corp['parsed'],fx['files'],fx['parsed'],len(STDSYM))
