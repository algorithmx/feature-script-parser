#!/usr/bin/env python3
"""same.py — are two measure.py runs identical (every diagnostic)?

    same.py <tagA> <tagB>       compare two runs; exit status 1 when they differ
    same.py --digest <tag>      print the digest of one run (see below)
    same.py --digest <tagA> <tagB>   compare two runs by their digests
    same.py --digest-file <path>     print the digest of one JSON file (a mutation suite)

Each tag is looked up under $FS_RUNS_DIR, then among the recorded runs (paths.RECORDED_RUNS).
File paths are mapped onto this repository first (paths.local), so a recorded run that was
made on another machine compares equal to a local one. Exit status 1 when they differ.

The digest is over the same normalized tuples the comparison uses, with the file path
made relative to the corpus root: it is therefore the same on every machine, and a
baseline can be recorded in the repository without any third-party source in it
(docs/BASELINES.md). One digest per report of the run, and one over all of them.

    python3 tools/corpus/same.py --digest v16
"""
import hashlib
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import paths


def run_dir(tag):
    for d in (paths.RUNS, paths.RECORDED_RUNS):
        if os.path.isdir(os.path.join(d, tag)):
            return os.path.join(d, tag)
    sys.exit('run not found: %s (looked in %s and %s)' % (tag, paths.RUNS, paths.RECORDED_RUNS))


def rel(path):
    """The path relative to the corpus root, so a digest does not depend on the machine.

    A path outside the corpus (the std copy, say) keeps its name: it is the corpus that
    moves between machines."""
    p = paths.local(path)
    root = os.path.abspath(paths.CORPUS)
    if os.path.isabs(p):
        try:
            r = os.path.relpath(p, root)
        except ValueError:
            return p
        # Only a path inside the corpus is written relative to it.
        return r if not r.startswith(os.pardir) else os.path.basename(p)
    return p


def key(d):
    """The tuple a diagnostic is compared and digested by."""
    return (rel(d['file']), d['byte_start'], d['rule'], d['severity'], d['message'], d['basis'])


def report_digests(d):
    """{report name: digest} for every report of the run directory `d`."""
    out = {}
    for f in sorted(os.listdir(d)):
        if f == 'summary.json' or not f.endswith('.json'):
            continue
        with open(os.path.join(d, f), encoding='utf-8') as fh:
            items = sorted(map(key, json.load(fh)['diagnostics']))
        blob = json.dumps(items, ensure_ascii=False, sort_keys=True).encode('utf-8')
        out[f[:-5]] = hashlib.sha256(blob).hexdigest()
    return out


def overall(digests):
    """One digest over all the reports of a run."""
    blob = json.dumps(digests, sort_keys=True).encode('utf-8')
    return hashlib.sha256(blob).hexdigest()


def cmd_digest(args):
    """Print the digests of one run, or compare two runs by them."""
    if len(args) == 1:
        d = run_dir(args[0])
        digs = report_digests(d)
        for name in sorted(digs):
            print('%-16s %s' % (name, digs[name]))
        print('%-16s %s' % ('ALL', overall(digs)))
        return 0
    a, b = args
    da, db = run_dir(a), run_dir(b)
    dig_a, dig_b = report_digests(da), report_digests(db)
    ok = dig_a == dig_b
    for name in sorted(set(dig_a) | set(dig_b)):
        if dig_a.get(name) != dig_b.get(name):
            ok = False
            print('%-16s %s != %s' % (name, dig_a.get(name, '-'), dig_b.get(name, '-')))
    print('IDENTICAL' if ok else 'DIFFERENT')
    return 0 if ok else 1


def cmd_compare(a, b):
    ok = True
    da, db = run_dir(a), run_dir(b)
    for f in sorted(os.listdir(da)):
        if f == 'summary.json' or not os.path.exists(os.path.join(db, f)):
            continue
        with open(os.path.join(da, f), encoding='utf-8') as fh:
            A = json.load(fh)['diagnostics']
        with open(os.path.join(db, f), encoding='utf-8') as fh:
            B = json.load(fh)['diagnostics']
        sa, sb = sorted(map(key, A)), sorted(map(key, B))
        if sa != sb:
            ok = False
            print(f, 'DIFF', len(sa), len(sb))
            for x in sorted(set(sa) ^ set(sb))[:8]:
                print('   ', '-' if x in set(sa) else '+', x[0].split('/')[-1], x[1:])
    print('IDENTICAL' if ok else 'DIFFERENT')
    return 0 if ok else 1


def cmd_digest_file(path):
    """The digest of one JSON file, in a canonical form: the records are sorted by their
    identifying fields and the keys of every object are sorted. A mutation suite's
    results.json holds corpus-relative paths already, so its digest is the same on every
    machine."""
    with open(path, encoding='utf-8') as fh:
        data = json.load(fh)
    if isinstance(data, list):
        data = sorted(data, key=lambda r: (r.get('cls', ''), r.get('file', ''), r.get('mutant', '')))
    blob = json.dumps(data, ensure_ascii=False, sort_keys=True).encode('utf-8')
    print(hashlib.sha256(blob).hexdigest())
    return 0


BASELINES = os.path.join(paths.ROOT, 'docs', 'baselines.json')


def cmd_baseline(args):
    """Compare a run against the digests recorded in docs/baselines.json.

        same.py --baseline <run-dir> unmapped|mapped
        same.py --baseline <results.json> <suite>     (a mutation suite)
    """
    if len(args) != 2:
        sys.exit(__doc__)
    target, which = args
    with open(BASELINES, encoding='utf-8') as fh:
        data = json.load(fh)
    if which in ('unmapped', 'mapped'):
        want = data['corpus'][which]
        got = report_digests(target)
        ok = True
        for name in sorted(want['reports']):
            if got.get(name) != want['reports'][name]:
                ok = False
                print('%-16s %s != %s' % (name, got.get(name, '-'), want['reports'][name]))
        overall_got = overall(got)
        if overall_got != want['all']:
            ok = False
            print('%-16s %s != %s' % ('ALL', overall_got, want['all']))
        print('%s: IDENTICAL to the %s baseline' % (which, want['tag']) if ok else '%s: DIFFERENT' % which)
        return 0 if ok else 1
    # a mutation suite
    want = data['mutation'].get(which)
    if want is None:
        sys.exit('no baseline for %s in %s' % (which, BASELINES))
    got = file_digest(target)
    if got != want:
        print('%s: %s != %s' % (which, got, want))
        print('%s: DIFFERENT' % which)
        return 1
    print('%s: IDENTICAL to the baseline' % which)
    return 0


def file_digest(path):
    """The digest of one JSON file (see cmd_digest_file)."""
    with open(path, encoding='utf-8') as fh:
        data = json.load(fh)
    if isinstance(data, list):
        data = sorted(data, key=lambda r: (r.get('cls', ''), r.get('file', ''), r.get('mutant', '')))
    blob = json.dumps(data, ensure_ascii=False, sort_keys=True).encode('utf-8')
    return hashlib.sha256(blob).hexdigest()


if __name__ == '__main__':
    args = sys.argv[1:]
    if args and args[0] == '--digest':
        sys.exit(cmd_digest(args[1:]))
    if args and args[0] == '--digest-file':
        if len(args) != 2:
            sys.exit(__doc__)
        sys.exit(cmd_digest_file(args[1]))
    if args and args[0] == '--baseline':
        sys.exit(cmd_baseline(args[1:]))
    if len(args) != 2:
        sys.exit(__doc__)
    sys.exit(cmd_compare(args[0], args[1]))
