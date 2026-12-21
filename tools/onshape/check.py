#!/usr/bin/env python3
"""check.py — one check file, one record in tests/onshape/checks/results.json.

usage:
  check.py verify                      every check file has a record; its latest harness run was made
                                       from the file's present bytes (sha256), completed and round-tripped;
                                       every `expect` entry is a recorded Onshape notice; a `linter_only`
                                       entry (the linter reports where Onshape is silent: the reason) has
                                       no recorded notice on its line in the latest harness run or in a v4
                                       record, or at its `col` where Onshape marks something else there (an
                                       older harness run is of other bytes: its line numbers do not compare)
  check.py merge <capture.json>...     add harness runs from `driver.mjs` batch captures (records
                                       keyed by file name) to results.json; then `record.py --write`
  check.py runtime <capture.json>...   add a run-time capture (a scratch Part Studio's notices after
                                       regeneration, `results.runtime_run`) to the check it names, which
                                       must already be recorded and of the same bytes; then `record.py --write`
  check.py show <check.fs>             Onshape's notices beside the linter's diagnostics, same text
  check.py propose <check.fs>          a proposed `expect` list (each linter warning/error with the
                                       Onshape notice of its line); review it, then edit results.json
  check.py accept <check.fs>...        write the proposed `expect` list into results.json (the
                                       Onshape-only notices are printed for review; a linter finding
                                       without a recorded Onshape notice needs an existing
                                       `linter_only` entry for its line and rule, giving the reason)

The live half is tools/onshape/driver.mjs (run from the ZCode browser session); this is the
offline half: it never reaches Onshape.
"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import results as R


def side_by_side(check):
    """[(line, [onshape notices], [linter diags], [expect entries])] of a check, by line."""
    path = os.path.join(R.CHECKS, check['file'])
    run = R.latest_run(check)
    ns = R.notices(run, 'editor') if run else []
    ds = [d for d in R.lint(path)]
    lines = sorted({n['line'] for n in ns} | {d['line'] for d in ds} | {e['line'] for e in check['expect']})
    return path, run, [(l, [n for n in ns if n['line'] == l], [d for d in ds if d['line'] == l], [e for e in check['expect'] if e['line'] == l]) for l in lines]


def cmd_verify(data):
    bad = []
    checks = R.by_file(data)
    for f in R.check_files():
        c = checks.get(f)
        if not c:
            bad.append('%s: no record in results.json' % f); continue
        run = R.latest_run(c)
        if not run:
            bad.append('%s: no harness run' % f); continue
        if run['sha256'] != R.sha256_file(os.path.join(R.CHECKS, f)):
            bad.append('%s: changed since its harness run %s (sha256 %s…)' % (f, run['date'][:10], run['sha256'][:12]))
        if run['completion'] not in ('settled', 'unchanged'):
            bad.append('%s: harness run did not settle (%s)' % (f, run['completion']))
        if not run.get('roundtrip'):
            bad.append('%s: buffer round-trip differed in the harness run' % f)
        marked = [(n['line'], n.get('col'), n['message']) for r in c['runs'] for n in R.notices(r) if n['severity'] in ('warning', 'error')]
        # An `info` expectation is matched against Onshape's infos (the golden test leaves them out).
        infos = [(n['line'], n.get('col'), n['message']) for r in c['runs'] for n in R.notices(r) if n['severity'] == 'info']
        # The present bytes' notices (the latest harness run, and the v4 records whose files kept
        # their code lines): an older harness run is of other bytes, whose line numbers do not compare.
        current = [(n['line'], n.get('col'), n['message']) for r in c['runs'] if r['method'] != 'harness' or r is run
                   for n in R.notices(r) if n['severity'] in ('warning', 'error')]
        for e in c['expect']:
            if e.get('linter_only'):
                # The linter reports where Onshape shows no marker: that silence is checked here,
                # on the line, or at the linter's own column where Onshape marks something
                # else on that line (`col`).
                if any(l == e['line'] and (e['col'] is None or col == e['col']) for l, col, _ in current):
                    bad.append('%s: expect %s:%s %s %r is marked linter-only, but Onshape has a notice there' % (f, e['line'], e['col'], e['rule'], e['text'][:60]))
                continue
            # ("onshape": "warning": Onshape's marker is yellow, the linter reports an info.)
            pool = infos if e['severity'] == 'info' and not e.get('onshape') else marked
            if not any(l == e['line'] and (e['col'] is None or col == e['col']) and m.startswith(e['text']) for l, col, m in pool):
                bad.append('%s: expect %s:%s %s %r is not a recorded Onshape notice' % (f, e['line'], e['col'], e['rule'], e['text'][:60])
                           + ('' if e.get('linter_text') else ' (a linter finding where Onshape is silent needs "linter_only" with its reason)'))
    for f in checks:
        if f not in R.check_files():
            bad.append('%s: record without a check file' % f)
    return bad


def cmd_show(data, name):
    c = R.by_file(data).get(name)
    if not c:
        sys.exit('no record for %s' % name)
    path, run, rows = side_by_side(c)
    print('%s  (header %s, %s)' % (path, c.get('header_version'), c.get('title')))
    print('Onshape: %s run %s, completion %s, parser %s' % (run['method'], run['date'][:10], run.get('completion'), run.get('parser_version')) if run else 'Onshape: no harness run')
    for line, ns, ds, es in rows:
        src = open(path).read().split('\n')[line - 1] if line <= len(open(path).read().split('\n')) else ''
        print('\n%4d  %s' % (line, src.strip()[:110]))
        for n in ns:
            tag = 'linter' if any(R.matches(n, d) for d in ds) else 'NO LINTER DIAGNOSTIC'
            print('       onshape %s:%s [%s] %s   <- %s' % (n['line'], n['col'], n['severity'], n['message'], tag))
        for d in ds:
            tag = 'onshape' if any(R.matches(n, d) for n in ns) else 'ONSHAPE SILENT'
            print('       linter  %s:%s [%s] %s: %s   <- %s' % (d['line'], d['column'], d['severity'], d['rule'], d['message'], tag))
        for e in es:
            note = '  [linter-only: %s]' % e['linter_only'] if e.get('linter_only') else ''
            print('       expect  %s:%s [%s] %s "%s"%s' % (e['line'], e['col'], e['severity'], e['rule'], e['text'], note))


def propose(data, name):
    """(the `expect` list for the check, Onshape-only notices, findings without a recorded notice)."""
    c = R.by_file(data).get(name)
    if not c:
        sys.exit('no record for %s' % name)
    ns = [n for r in c['runs'] for n in R.notices(r) if n['severity'] in ('warning', 'error')]
    ds = [d for d in R.lint(os.path.join(R.CHECKS, name)) if d['severity'] in ('error', 'warning')]
    out, problems, unexplained = [], [], []
    for d in ds:
        # An existing entry is kept as written (a `text` that is a prefix of Onshape's message, a
        # `linter_text` where the linter's wording differs, a `linter_only` reason).
        old = next((e for e in c['expect'] if not e.get('linter_only') and e['line'] == d['line'] and e['rule'] == d['rule']
                    and d['message'].startswith(e.get('linter_text') or e['text'])
                    and any(n['line'] == e['line'] and n['message'].startswith(e['text']) for n in ns)), None)
        if old:
            out.append(dict(old))
            continue
        hit = [n for n in ns if R.matches(n, d)]
        if hit:
            n = hit[0]
            out.append({'line': d['line'], 'col': n['col'] if n['col'] == d['column'] else None, 'severity': d['severity'], 'rule': d['rule'], 'text': n['message']})
            continue
        old = next((e for e in c['expect'] if e.get('linter_only') and e['line'] == d['line'] and e['rule'] == d['rule']), None)
        if old:
            # `col` is the linter's column: Onshape must have no notice at that position.
            out.append(dict(old, severity=d['severity'], text=d['message'], col=d['column']))
        else:
            unexplained.append('linter finding without an Onshape notice (needs an expect entry with "linter_only" and its reason): %s:%s [%s] %s: %s' % (d['line'], d['column'], d['severity'], d['rule'], d['message']))
    used = {(e['line'], e['text']) for e in out}
    for n in ns:
        if n['line'] is None:   # a notice of a run made before the panel was expanded: its line is in a later run
            continue
        if not any(l == n['line'] and (m.startswith(n['message']) or n['message'].startswith(m)) for l, m in used):
            problems.append('onshape-only %s:%s [%s] %s' % (n['line'], n['col'], n['severity'], n['message']))
    return out, problems, unexplained


def cmd_propose(data, name):
    out, problems, unexplained = propose(data, name)
    print(json.dumps(out, indent=1, ensure_ascii=False))
    for p in problems + unexplained:
        print('  ! ' + p, file=sys.stderr)
    return 1 if unexplained else 0


def cmd_accept(data, names):
    bad = 0
    for name in names:
        out, problems, unexplained = propose(data, name)
        if unexplained:
            bad += 1
            print('%s: not written' % name)
            for p in unexplained:
                print('  ! ' + p, file=sys.stderr)
            continue
        R.by_file(data)[name]['expect'] = out
        print('%s: %d expectations written' % (name, len(out)))
        for p in problems:
            print('  (review) ' + p)
    if not bad:
        R.save(data)
        print('now run: python3 tools/onshape/record.py --write')
    return 1 if bad else 0


if __name__ == '__main__':
    a = sys.argv[1:]
    data = R.load()
    if not a or a[0] in ('-h', '--help'):
        sys.exit(__doc__)
    if a[0] == 'verify':
        bad = cmd_verify(data)
        print('\n'.join(bad) if bad else 'ok: %d checks, every file matches its harness run, every expectation is a recorded notice' % len(data['checks']))
        sys.exit(1 if bad else 0)
    if a[0] == 'merge':
        records = {}
        for f in a[1:]:
            records.update(json.load(open(f))['records'])
        for n in R.merge_captures(data, records):
            print('merged', n)
        R.save(data)
        sys.exit('now run: python3 tools/onshape/record.py --write')
    if a[0] == 'runtime':
        for f in a[1:]:
            rec = json.load(open(f))
            R.merge_runtime(data, rec['file'], rec)
            print('recorded the run-time capture of', rec['file'])
        R.save(data)
        sys.exit('now run: python3 tools/onshape/record.py --write')
    if a[0] == 'show':
        cmd_show(data, a[1]); sys.exit(0)
    if a[0] == 'propose':
        sys.exit(cmd_propose(data, a[1]))
    if a[0] == 'accept':
        sys.exit(cmd_accept(data, a[1:]))
    sys.exit(__doc__)
