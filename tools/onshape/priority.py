#!/usr/bin/env python3
"""priority.py [<run-tag>] — which rules are worth verifying in Onshape next (the v6 plan Phase 0).

Value = evidence gap x exposure, highest first. The evidence gap comes from `fscript rules --json`
(`onshape_level`: none 3, partial 2, mixed 1.5, runtime-only 1, confirmed/silent 0). Exposure is
the rule's warnings + errors in the corpus run `runs/<tag>/summary.json` (models sets with and
without the import map; default tag p4): 0 hits for a rule that is off by default, else
1 + log2(hits). `checks` lists the check files whose `expect` pins the rule
(tests/onshape/checks/results.json). Local-only data: needs runs/ (see tools/corpus/README.md)."""
import json, math, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import results as R

GAP = {'none': 3.0, 'partial': 2.0, 'mixed': 1.5, 'runtime-only': 1.0}


def main():
    tag = sys.argv[1] if len(sys.argv) > 1 else 'p4'
    rules = json.loads(subprocess.run([R.paths.BIN, 'rules', '--json'], capture_output=True, text=True).stdout)
    hits = {}
    for name in ('models_mirror', 'models_nostd'):
        p = os.path.join(R.paths.RUNS, tag, 'summary.json')
        if not os.path.exists(p):
            sys.exit('no run %s (%s): run tools/corpus/measure.py first' % (tag, p))
        for k, n in json.load(open(p)).get(name, {}).get('rules', {}).items():
            sev, rule = k.split('/', 1)
            if sev in ('warning', 'error'):
                hits[rule] = hits.get(rule, 0) + n
    pinned = {}
    for c in R.load()['checks'] if os.path.exists(R.RESULTS) else []:
        for e in c['expect']:
            pinned.setdefault(e['rule'], []).append(c['id'])
    rows = []
    for r in rules:
        gap = GAP.get(r['onshape_level'], 0.0)
        n = 0 if r['allow_by_default'] else hits.get(r['id'], 0)
        exposure = 1 + math.log2(n) if n else 0
        rows.append((gap * exposure, gap, r, n))
    rows.sort(key=lambda x: (-x[0], x[2]['id']))
    print('rule                                       level         default  corpus  checks       value')
    for value, gap, r, n in rows:
        if value <= 0 and n == 0:
            continue
        print('%-42s %-12s %-7s %6d  %-10s  %5.1f' % (r['id'], r['onshape_level'], 'allow' if r['allow_by_default'] else r['severity'], n, ','.join(pinned.get(r['id'], [])) or '-', value))
    print('\n%d rules: %s' % (len(rules), ', '.join('%s %d' % kv for kv in sorted(__import__('collections').Counter(r['onshape_level'] for r in rules).items()))))


if __name__ == '__main__':
    main()
