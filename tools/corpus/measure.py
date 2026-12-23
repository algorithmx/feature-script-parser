#!/usr/bin/env python3
"""Corpus re-run. usage: measure.py <tag> <fscript-binary> [extra lint args]
Writes $FS_RUNS_DIR/<tag>/*.json and runs/<tag>/summary.json. Local-only (third-party corpus)."""
import sys, os, json, subprocess, collections, time
tag, BIN = sys.argv[1], os.path.abspath(sys.argv[2])
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
C = paths.CORPUS
MIRROR = paths.STD
SNAP = paths.SNAPSHOT
out = os.path.join(paths.RUNS, tag); os.makedirs(out, exist_ok=True)
MODELS_SET = os.path.join(C, 'tmp-models')

def say(text):
    """A progress line, written at once: a set's start is seen while it runs."""
    print('[%s] %s' % (time.strftime('%H:%M:%S'), text), flush=True)

def models_set():
    """The models set: `corpus/tmp-models`, one symlink per model document (every pulled
    document except the std library copy, std__*). Rebuilt whenever its entries are not
    exactly those links, so a transferred or emptied directory cannot silently measure
    nothing. Only links and files are ever removed."""
    want = sorted(d for d in os.listdir(paths.MODELS) if not d.startswith('std__') and os.path.isdir(os.path.join(paths.MODELS, d)))
    if not want:
        sys.exit('no model documents under %s' % paths.MODELS)
    ok = os.path.isdir(MODELS_SET) and sorted(os.listdir(MODELS_SET)) == want
    if ok and all(os.path.islink(os.path.join(MODELS_SET, d)) and os.path.isdir(os.path.join(MODELS_SET, d)) for d in want):
        return MODELS_SET
    os.makedirs(MODELS_SET, exist_ok=True)
    for d in os.listdir(MODELS_SET):
        p = os.path.join(MODELS_SET, d)
        if os.path.isdir(p) and not os.path.islink(p):
            sys.exit('%s is a real directory, not a symlink: remove it by hand' % p)
        os.unlink(p)
    for d in want:
        os.symlink(os.path.join(paths.MODELS, d), os.path.join(MODELS_SET, d))
    return MODELS_SET

MODELS_SET = models_set()
SETS = {
    'models_mirror': (MODELS_SET, ['--std', MIRROR]),
    'models_snap': (MODELS_SET, ['--std', SNAP]),
    'models_nostd': (MODELS_SET, ['--no-std']),
    'snap_self': (SNAP, ['--std', SNAP]),
    'snap_mirror': (SNAP, ['--std', MIRROR]),
    'mirror_self': (MIRROR, ['--std', MIRROR]),
}
extra = sys.argv[3:]
summ = {}
for name, (d, args) in SETS.items():
    t0 = time.monotonic()
    say('%s: linting %s %s' % (name, d, ' '.join(args + extra)))
    r = subprocess.run([BIN, 'lint', d, '--format', 'json'] + args + extra, capture_output=True, text=True)
    if r.returncode not in (0, 1):
        sys.exit(f'{name}: lint exited {r.returncode}: {r.stderr[:300]}')
    try:
        j = json.loads(r.stdout)
    except ValueError as error:
        sys.exit(f'{name}: invalid lint report: {error}: {r.stderr[:300]}')
    if not j['files'] or j['summary'].get('files_failed') or j['summary'].get('truncated_files'):
        sys.exit(f"{name}: incomplete analysis of {j['files']} files: {j['summary']}")
    json.dump(j, open(os.path.join(out, name + '.json'), 'w'))
    rules = collections.Counter('%s/%s' % (x['severity'], x['rule']) for x in j['diagnostics'])
    files_err = len({x['file'] for x in j['diagnostics'] if x['severity'] == 'error'})
    summ[name] = dict(summary=j['summary'], files_with_errors=files_err, rules=dict(rules.most_common()))
    print(name, j['summary'], 'files with errors', files_err, '(in %d s)' % (time.monotonic() - t0), flush=True)
json.dump(summ, open(os.path.join(out, 'summary.json'), 'w'), indent=1)
