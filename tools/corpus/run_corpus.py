#!/usr/bin/env python3
"""Inventory + check + lint over a directory of .fs files (FSCRIPT_BIN, default target/release/fscript).
usage: run_corpus.py <corpus_dir> <out_prefix> [--std DIR] [--jobs N]
--jobs bounds how many files are checked/linted at once (default 2): the parsed lint report of
every file is kept for the run, and 8 large reports at once is what exhausted this machine (M14)."""
import sys,os,re,json,subprocess,collections,argparse
from concurrent.futures import ThreadPoolExecutor
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
_p=argparse.ArgumentParser()
_p.add_argument('corpus_dir'); _p.add_argument('out_prefix')
_p.add_argument('--jobs',type=int,default=2,help='concurrent check/lint pairs (default 2)')
Ar,_=_p.parse_known_args()   # tolerate the historically ignored extras (e.g. a bare --std DIR)
B=paths.BIN
STD=paths.STD
root=os.path.abspath(Ar.corpus_dir); out=Ar.out_prefix
files=sorted(os.path.join(dp,f) for dp,dn,fn in os.walk(root) if '.git' not in dp for f in fn if f.endswith('.fs'))
def inv(p):
    with open(p,encoding='utf-8',errors='replace') as _fh:
        t=_fh.read()
    m=re.match(r'\s*(?:/\*.*?\*/\s*|//[^\n]*\n\s*)*FeatureScript\s+([^;]*);',t,re.S)
    imps=re.findall(r'import\s*\(\s*path\s*:\s*"([^"]+)"',t)
    return {'path':os.path.relpath(p,root),'lines':t.count('\n')+1,'bytes':len(t.encode()),
            'version':m.group(1).strip() if m else None,
            'imports_std':[i for i in imps if i.startswith('onshape/std/')],
            'imports_other':[i for i in imps if not i.startswith('onshape/std/')]}
def run(p):
    c=subprocess.run([B,'check',p],capture_output=True,text=True)
    l=subprocess.run([B,'lint',p,'--format','json','--std',STD],capture_output=True,text=True)
    try: j=json.loads(l.stdout)
    except Exception: j={'error':l.stdout[:500]+l.stderr[:500]}
    return {'path':os.path.relpath(p,root),'check_rc':c.returncode,'check_out':(c.stdout+c.stderr).strip()[:1000],'lint':j}
with ThreadPoolExecutor(Ar.jobs) as ex: res=list(ex.map(run,files))
with open(out+'-inventory.json','w',encoding='utf-8') as _fh:
    json.dump([inv(p) for p in files],_fh,indent=1)
with open(out+'-perfile.json','w',encoding='utf-8') as _fh:
    json.dump(res,_fh)
print(len(files),'files; check failures',sum(r['check_rc']!=0 for r in res))
