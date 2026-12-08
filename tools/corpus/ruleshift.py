#!/usr/bin/env python3
"""ruleshift.py <tagA> <tagB> [set]: what changed between two measure.py runs, by rule.

Prints, per rule and severity, how many diagnostics were added and removed, with examples of
each (file, line, message). `same.py` decides whether two runs are identical; this is for
triaging a change that is expected to differ (a severity policy, a new rule).
usage: ruleshift.py p4 v6 [models_mirror]
"""
import collections, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths

a, b = sys.argv[1:3]
name = sys.argv[3] if len(sys.argv) > 3 else 'models_mirror'


def run_dir(tag):
    for d in (paths.RUNS, paths.RECORDED_RUNS):
        if os.path.isdir(os.path.join(d, tag)):
            return os.path.join(d, tag)
    sys.exit('run not found: ' + tag)


def load(tag):
    j = json.load(open(os.path.join(run_dir(tag), name + '.json')))
    out = collections.Counter()
    examples = collections.defaultdict(list)
    for d in j['diagnostics']:
        k = (d['rule'], d['severity'])
        out[k] += 1
        examples[k].append((paths.local(d['file']).split('/')[-1], d['line'], d['message']))
    return out, examples


ca, ea = load(a)
cb, eb = load(b)
def totals(c):
    return {s: sum(n for (r, sv), n in c.items() if sv == s) for s in ('error', 'warning', 'info')}


print('%s: %s -> %s' % (name, totals(ca), totals(cb)))
print('%-40s %-8s %5s %5s %5s' % ('rule', 'sev', 'was', 'now', '+/-'))
for k in sorted(set(ca) | set(cb), key=lambda k: (-(cb[k] - ca[k]), k)):
    if ca[k] != cb[k]:
        print('%-40s %-8s %5d %5d %+5d' % (k[0], k[1], ca[k], cb[k], cb[k] - ca[k]))
for k in sorted(set(ca) | set(cb), key=lambda k: (-(cb[k] - ca[k]), k)):
    if ca[k] == cb[k]:
        continue
    xs = collections.Counter(eb[k]) - collections.Counter(ea[k])
    ys = collections.Counter(ea[k]) - collections.Counter(eb[k])
    show = xs if cb[k] > ca[k] else ys
    print('\n%s %s (%s):' % (k[0], k[1], 'added' if cb[k] > ca[k] else 'removed'))
    for (f, l, m), n in show.most_common(6 if cb[k] > ca[k] else 3):
        print('   %3d  %s:%s  %s' % (n, f, l, m[:170]))
