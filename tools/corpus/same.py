#!/usr/bin/env python3
"""same.py <tagA> <tagB>: are two measure.py runs identical (every diagnostic)?

Each tag is looked up under $FS_RUNS_DIR, then among the recorded runs (paths.RECORDED_RUNS).
File paths are mapped onto this repository first (paths.local), so a recorded run that was
made on another machine compares equal to a local one. Exit status 1 when they differ.
"""
import json, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths

a, b = sys.argv[1:3]; ok = True

def run_dir(tag):
    for d in (paths.RUNS, paths.RECORDED_RUNS):
        if os.path.isdir(os.path.join(d, tag)):
            return os.path.join(d, tag)
    sys.exit('run not found: %s (looked in %s and %s)' % (tag, paths.RUNS, paths.RECORDED_RUNS))

da, db = run_dir(a), run_dir(b)
for f in sorted(os.listdir(da)):
    if f == 'summary.json' or not os.path.exists(os.path.join(db, f)): continue
    A = json.load(open(os.path.join(da, f)))['diagnostics']; B = json.load(open(os.path.join(db, f)))['diagnostics']
    k = lambda d: (paths.local(d['file']), d['byte_start'], d['rule'], d['severity'], d['message'], d['basis'])
    sa, sb = sorted(map(k, A)), sorted(map(k, B))
    if sa != sb:
        ok = False; print(f, 'DIFF', len(sa), len(sb))
        for x in sorted(set(sa) ^ set(sb))[:8]: print('   ', '-' if x in set(sa) else '+', x[0].split('/')[-1], x[1:])
print('IDENTICAL' if ok else 'DIFFERENT')
sys.exit(0 if ok else 1)
