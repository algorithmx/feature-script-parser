#!/usr/bin/env python3
"""Inventory + check + lint over a directory of .fs files (FSCRIPT_BIN, default target/release/fscript).
usage: run_corpus.py <corpus_dir> <out_prefix> [--std DIR]"""
import sys,os,re,json,subprocess,collections
from concurrent.futures import ThreadPoolExecutor
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
B=paths.BIN
STD=paths.STD
root=os.path.abspath(sys.argv[1]); out=sys.argv[2]
files=sorted(os.path.join(dp,f) for dp,dn,fn in os.walk(root) if '.git' not in dp for f in fn if f.endswith('.fs'))
def inv(p):
    t=open(p,encoding='utf-8',errors='replace').read()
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
with ThreadPoolExecutor(8) as ex: res=list(ex.map(run,files))
json.dump([inv(p) for p in files],open(out+'-inventory.json','w'),indent=1)
json.dump(res,open(out+'-perfile.json','w'))
print(len(files),'files; check failures',sum(r['check_rc']!=0 for r in res))
