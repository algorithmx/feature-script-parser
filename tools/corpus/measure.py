#!/usr/bin/env python3
"""Corpus re-run. usage: measure.py <tag> <fscript-binary> [extra lint args]
Writes $FS_RUNS_DIR/<tag>/*.json and runs/<tag>/summary.json. Local-only (third-party corpus)."""
import sys, os, json, subprocess, collections
tag, BIN = sys.argv[1], os.path.abspath(sys.argv[2])
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
C = paths.CORPUS
MIRROR = paths.STD
SNAP = paths.SNAPSHOT
out = os.path.join(paths.RUNS, tag); os.makedirs(out, exist_ok=True)
# The models set: every pulled document except the std library copy (std__*),
# as a directory of symlinks (created on first use).
MODELS_SET = C + '/tmp-models'
if not os.path.isdir(MODELS_SET):
    os.makedirs(MODELS_SET)
    for d in sorted(os.listdir(paths.MODELS)):
        if os.path.isdir(os.path.join(paths.MODELS, d)) and not d.startswith('std__'):
            os.symlink(os.path.join(paths.MODELS, d), os.path.join(MODELS_SET, d))
SETS = {
    'models_mirror': (C + '/tmp-models', ['--std', MIRROR]),
    'models_snap': (C + '/tmp-models', ['--std', SNAP]),
    'models_nostd': (C + '/tmp-models', ['--no-std']),
    'snap_self': (SNAP, ['--std', SNAP]),
    'snap_mirror': (SNAP, ['--std', MIRROR]),
    'mirror_self': (MIRROR, ['--std', MIRROR]),
}
extra = sys.argv[3:]
summ = {}
for name, (d, args) in SETS.items():
    r = subprocess.run([BIN, 'lint', d, '--format', 'json'] + args + extra, capture_output=True, text=True)
    try: j = json.loads(r.stdout)
    except Exception: print(name, 'FAILED', r.stderr[:300]); continue
    json.dump(j, open(os.path.join(out, name + '.json'), 'w'))
    rules = collections.Counter('%s/%s' % (x['severity'], x['rule']) for x in j['diagnostics'])
    files_err = len({x['file'] for x in j['diagnostics'] if x['severity'] == 'error'})
    summ[name] = dict(summary=j['summary'], files_with_errors=files_err, rules=dict(rules.most_common()))
    print(name, j['summary'], 'files with errors', files_err)
json.dump(summ, open(os.path.join(out, 'summary.json'), 'w'), indent=1)
