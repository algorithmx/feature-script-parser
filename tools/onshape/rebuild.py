#!/usr/bin/env python3
"""rebuild.py [check.fs ...] [--write] — re-derive `expect` lists from the latest harness runs.

For each check (the files named, else all 65): the warnings and errors the linter reports for the
file's present bytes, each with the Onshape notice of its line; the infos Onshape has where the
linter has one too. What cannot be derived is carried over from the old list, matched by rule and
message and not by line (a header edit moves the lines): the `linter_only` reason, the
`linter_text` wording, and an entry whose Onshape marker is yellow where the linter reports an info
(`onshape`). An entry backed by a notice of an older run only (the runtime evidence of checks 04,
05, 15) is kept as written.

Nothing is written while a linter warning has no notice and no carried `linter_only` entry: that is
a finding to review (a rule beyond Onshape static gets its reason by hand). The Onshape-only
notices are printed for review.

Use after `check.py merge` on a check whose lines moved; `check.py verify` and the golden test
then hold again. Then `record.py --write`.
"""
import collections, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import results as R


def carry(pairs, d):
    """The key of `pairs` (rule, text) whose text is a prefix of the linter's message, or vice versa."""
    return next((k for k in pairs if k[0] == d['rule'] and (d['message'].startswith(k[1]) or k[1].startswith(d['message']))), None)


def rebuild(data, c, problems):
    f = c['file']
    path = os.path.join(R.CHECKS, f)
    old = c['expect']
    run = R.latest_run(c)
    if not run or run['sha256'] != R.sha256_file(path):
        problems += 1
        print('%s: no harness run of the present bytes (`check.py merge` first)' % f)
        return problems
    ns_all = R.notices(run)
    ns = [n for n in ns_all if n['severity'] in ('warning', 'error')]
    diags = R.lint(path)
    ds = [d for d in diags if d['severity'] in ('error', 'warning')]
    inf_ds = [d for d in diags if d['severity'] == 'info']
    LO, LT, ON = collections.defaultdict(list), collections.defaultdict(list), collections.defaultdict(list)
    for e in old:
        if e.get('linter_only'):
            LO[(e['rule'], e['text'])].append(e['linter_only'])
        elif e.get('onshape'):
            ON[(e['rule'], e.get('linter_text') or e['text'])].append(e)
        elif e.get('linter_text'):
            LT[(e['rule'], e['linter_text'])].append(e['text'])
    ns_any = [n for r in c['runs'] for n in R.notices(r) if n['severity'] in ('warning', 'error')]
    out, used = [], set()
    for d in ds:
        lok, ltk = carry(LO, d), carry(LT, d)
        if lok:
            out.append({'line': d['line'], 'col': d['column'], 'severity': d['severity'], 'rule': d['rule'], 'text': lok[1], 'linter_only': LO[lok].pop(0)})
            if not LO[lok]:
                del LO[lok]
            continue
        if ltk:
            hit = next((n for n in ns if n['line'] == d['line'] and n['message'] in LT[ltk] and (n['line'], n['message']) not in used), None) \
                or next((n for n in ns_any if n['line'] == d['line'] and n['message'] in LT[ltk] and (n['line'], n['message']) not in used), None)
            if hit:
                used.add((hit['line'], hit['message']))
                out.append({'line': d['line'], 'col': hit['col'] if hit['col'] == d['column'] else None, 'severity': d['severity'], 'rule': d['rule'], 'text': hit['message'], 'linter_text': ltk[1]})
                LT[ltk].remove(hit['message'])     # the old wording is kept, as written
                if not LT[ltk]:
                    del LT[ltk]
                continue
        hit = next((n for n in ns if R.matches(n, d) and (n['line'], n['message']) not in used), None)
        if hit:
            used.add((hit['line'], hit['message']))
            out.append({'line': d['line'], 'col': hit['col'] if hit['col'] == d['column'] else None, 'severity': d['severity'], 'rule': d['rule'], 'text': hit['message']})
            continue
        # an entry backed by a notice of an older run only (the runtime evidence of the v4 round,
        # checks 04 05 15): kept as written, the code lines of those files being where they were
        old_e = next((e for e in old if not e.get('linter_only') and not e.get('onshape') and e['line'] == d['line'] and e['rule'] == d['rule']
                      and d['message'].startswith(e.get('linter_text') or e['text'])), None)
        if old_e and any(n['line'] == old_e['line'] and n['message'].startswith(old_e['text']) for n in ns_any):
            out.append(dict(old_e))
            if old_e.get('linter_text'):     # its wording entry is consumed with it
                for key in LT:
                    if key[0] == old_e['rule'] and key[1] == old_e['linter_text'] and old_e['text'] in LT[key]:
                        LT[key].remove(old_e['text'])
            continue
        problems += 1
        print('%s: linter finding without an Onshape notice: %s:%s [%s] %s: %s' % (f, d['line'], d['column'], d['severity'], d['rule'], d['message'][:140]))
    # An entry whose Onshape marker is yellow where the linter reports an info (`onshape`): at its
    # line among the warnings and errors, as the linter orders them.
    for key, entries in ON.items():
        for e in entries:
            d = next((d for d in inf_ds if d['rule'] == key[0] and d['message'].startswith(key[1])), None)
            hit = next((n for n in ns if d and n['line'] == d['line'] and n['message'].startswith(e['text']) and (n['line'], n['message']) not in used), None)
            if not hit:
                problems += 1
                print('%s: old `onshape` entry not reused: %s %r' % (f, e['rule'], e['text']))
                continue
            used.add((hit['line'], hit['message']))
            new = dict(e, line=d['line'], col=hit['col'] if hit['col'] == d['column'] else None)
            at = next((i for i, o in enumerate(out) if o['line'] > new['line']), len(out))
            out.insert(at, new)
    for k, v in list(LO.items()) + list(LT.items()):
        if v:
            problems += 1
            print('%s: old entry not reused: %s x%d %s' % (f, k, len(v), (v[0] or '')[:120]))
    # info expectations: Onshape's infos the linter has too, at the same place
    infos = []
    for n in ns_all:
        if n['severity'] != 'info':
            continue
        d = next((d for d in inf_ds if d['line'] == n['line'] and d['column'] == n['col'] and d['message'].startswith(n['message'])), None)
        if d:
            infos.append({'line': n['line'], 'col': n['col'], 'severity': 'info', 'rule': d['rule'], 'text': n['message']})
        elif any(e['severity'] == 'info' and not e.get('onshape') for e in old):
            problems += 1
            print('%s: Onshape info %s:%s %r has no linter info there' % (f, n['line'], n['col'], n['message']))
    out += infos
    same = collections.Counter(json.dumps(e, sort_keys=True) for e in out) == collections.Counter(json.dumps(e, sort_keys=True) for e in old)
    print('%-52s %3d entries (old %3d) %s' % (f, len(out), len(old), 'SAME' if same else 'DIFFERENT'))
    if not same:
        a = collections.Counter(json.dumps(e, sort_keys=True) for e in old)
        b = collections.Counter(json.dumps(e, sort_keys=True) for e in out)
        for k, v in (a - b).items():
            print('     only old x%d: %s' % (v, k[:150]))
        for k, v in (b - a).items():
            print('     only new x%d: %s' % (v, k[:150]))
    for n in ns:
        if (n['line'], n['message']) not in used:
            print('     onshape-only %s:%s [%s] %s' % (n['line'], n['col'], n['severity'], n['message'][:130]))
    c['expect'] = out
    return problems


def main():
    names = [a for a in sys.argv[1:] if not a.startswith('--')]
    write = '--write' in sys.argv
    data = R.load()
    checks = R.by_file(data)
    problems = 0
    for name in (names or R.check_files()):
        c = checks.get(name)
        if not c:
            sys.exit('no record for %s' % name)
        problems = rebuild(data, c, problems)
    if write and not problems:
        R.save(data)
        print('written')
    else:
        print('not written (problems: %d)' % problems if problems else '(dry run: add --write)')


if __name__ == '__main__':
    main()
