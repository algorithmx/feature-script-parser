#!/usr/bin/env python3
"""diff.py — the linter against Onshape on the same text (the v6 plan Phase 2).

usage: diff.py <capture.json>... [--examples N] [--json out.json] [--sev warn|all] [-- <lint args>]
A capture is what tools/onshape/driver.mjs `batch` writes: records keyed by id, each with the
file it ran (`path`), its sha256 and the notices Onshape showed (`sets`). Every record whose
compile settled and whose buffer round-tripped is linted here again (same bytes: the sha256 is
checked) and each side is classified against the other, per line:
  agreed         the linter's message starts with Onshape's text (or the reverse)
  same line      a linter diagnostic on the line of an Onshape notice, other wording
  onshape-only   an Onshape warning/error with no linter warning/error on its line
  linter-only    a linter warning/error with no Onshape notice on its line
Severities are not compared: the linter's policy raises a yellow marker that hides a feature.
`--sev all` also counts infos. `--json` writes every disagreement with its source line for the
scorecard (tests/onshape/differential/)."""
import collections, json, os, re, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import results as R

STUDIO = 'Feature Studio 1'   # the verification studio; other sets (a monitored Part Studio) are runtime notices


def norm(m):
    """An Onshape message with its names and numbers replaced, to group kinds."""
    m = re.sub(r"'[^']*'", "'X'", m)
    m = re.sub(r'\b\d+(\.\d+)?\b', 'N', m)
    m = re.sub(r'(Variable|Function|Constant|Parameter|feature function|declaration:|Enum used|access:) \w+', r'\1 X', m)
    return m[:110]


def classify(notices, diags):
    """(pairs, onshape_only, linter_only): pairs are (notice or None, diag or None, kind)."""
    ns = [n for n in notices]
    ds = list(diags)
    used_n, used_d, pairs = set(), set(), []
    for i, n in enumerate(ns):
        for j, d in enumerate(ds):
            if j in used_d or d['line'] != n['line']:
                continue
            if d['message'].startswith(n['message']) or n['message'].startswith(d['message']):
                used_n.add(i); used_d.add(j); pairs.append((n, d, 'agreed')); break
    for i, n in enumerate(ns):
        if i in used_n:
            continue
        free = [j for j, d in enumerate(ds) if j not in used_d and d['line'] == n['line']]
        if free:
            used_n.add(i); used_d.add(free[0]); pairs.append((n, ds[free[0]], 'same line'))
    onshape_only = [n for i, n in enumerate(ns) if i not in used_n]
    linter_only = [d for j, d in enumerate(ds) if j not in used_d]
    return pairs, onshape_only, linter_only


def main():
    a = sys.argv[1:]
    extra = []
    if '--' in a:
        k = a.index('--'); extra, a = a[k + 1:], a[:k]
    n_ex = 4; out_json = None; sev = 'warn'
    files = []
    it = iter(range(len(a)))
    i = 0
    while i < len(a):
        if a[i] == '--examples':
            n_ex = int(a[i + 1]); i += 2
        elif a[i] == '--json':
            out_json = a[i + 1]; i += 2
        elif a[i] == '--sev':
            sev = a[i + 1]; i += 2
        else:
            files.append(a[i]); i += 1
    if not files:
        sys.exit(__doc__)
    records = {}
    for f in files:
        records.update(json.load(open(f))['records'])
    ok = {k: r for k, r in records.items() if r['completion'] in ('settled', 'unchanged') and r['bufEqual'] and r.get('path')}
    skipped = {k: r['completion'] for k, r in records.items() if k not in ok}
    paths = sorted({os.path.realpath(r['path']) for r in ok.values()})
    import hashlib
    for r in ok.values():
        if hashlib.sha256(open(r['path'], 'rb').read()).hexdigest() != r['sha256']:
            sys.exit('%s changed since its capture (sha256)' % r['path'])
    cmd = [R.paths.BIN, 'lint'] + paths + ['--format', 'json'] + (['--std', R.paths.STD] if os.path.isdir(R.paths.STD) else []) + extra
    rep = json.loads(subprocess.run(cmd, capture_output=True, text=True).stdout)
    diags = collections.defaultdict(list)
    for d in rep['diagnostics']:
        diags[os.path.realpath(d['file'])].append(d)
    want = ('warning', 'error') if sev == 'warn' else ('warning', 'error', 'info')

    tot = collections.Counter(); per_rule = collections.defaultdict(collections.Counter)
    onshape_kinds = collections.defaultdict(list); linter_kinds = collections.defaultdict(list); details = []
    files_clean_both = files_any = 0
    for k, r in sorted(ok.items()):
        p = os.path.realpath(r['path'])
        ns = [n for s in r['sets'] if s['element'] == STUDIO for n in s['notices'] if n['severity'] in want]
        ds = [d for d in diags.get(p, []) if d['severity'] in want]
        src = open(r['path'], errors='replace').read().split('\n')
        pairs, oo, lo = classify(ns, ds)
        for n, d, kind in pairs:
            tot[kind] += 1; per_rule[d['rule']][kind] += 1
        for n in oo:
            tot['onshape-only'] += 1; onshape_kinds[norm(n['message'])].append((k, n))
            details.append({'file': k, 'line': n['line'], 'side': 'onshape', 'severity': n['severity'], 'message': n['message'], 'source': src[n['line'] - 1].strip()[:160] if n['line'] <= len(src) else ''})
        for d in lo:
            tot['linter-only'] += 1; per_rule[d['rule']]['linter-only'] += 1; linter_kinds[(d['rule'], re.sub(r'`[^`]*`|"[^"]*"', 'X', d['message'])[:90])].append((k, d))
            details.append({'file': k, 'line': d['line'], 'side': 'linter', 'severity': d['severity'], 'rule': d['rule'], 'message': d['message'], 'source': src[d['line'] - 1].strip()[:160] if d['line'] <= len(src) else ''})
        files_any += 1
        files_clean_both += not ns and not ds
    if out_json:
        os.makedirs(os.path.dirname(os.path.abspath(out_json)), exist_ok=True)
        json.dump({'captures': files, 'lint_args': extra, 'severity': sev, 'files': files_any, 'totals': dict(tot), 'details': details}, open(out_json, 'w'), indent=1)
    print('%d files (%d skipped: %s); %d clean on both sides; severities: %s' % (files_any, len(skipped), ', '.join('%s=%s' % kv for kv in skipped.items()) or 'none', files_clean_both, '+'.join(want)))
    n_onshape = tot['agreed'] + tot['same line'] + tot['onshape-only']; n_linter = tot['agreed'] + tot['same line'] + tot['linter-only']
    print('Onshape notices %d: agreed %d, same line %d, onshape-only %d' % (n_onshape, tot['agreed'], tot['same line'], tot['onshape-only']))
    print('linter findings %d: agreed %d, same line %d, linter-only %d' % (n_linter, tot['agreed'], tot['same line'], tot['linter-only']))
    if n_linter:
        print('precision (agreed or same line / linter findings): %.1f%%; recall of Onshape notices: %.1f%%' % (100.0 * (tot['agreed'] + tot['same line']) / n_linter, 100.0 * (tot['agreed'] + tot['same line']) / n_onshape if n_onshape else 0))
    print('\nper linter rule (agreed / same line / linter-only):')
    for rule, c in sorted(per_rule.items(), key=lambda kv: -sum(kv[1].values())):
        print('  %-44s %4d %4d %4d' % (rule, c['agreed'], c['same line'], c['linter-only']))
    print('\nOnshape-only notices, by kind:')
    for kind, xs in sorted(onshape_kinds.items(), key=lambda kv: -len(kv[1])):
        print('  %4d  %s' % (len(xs), kind))
        for k, n in xs[:n_ex]:
            print('          %s:%s' % (k, n['line']))
    print('\nlinter-only findings, by kind:')
    for (rule, kind), xs in sorted(linter_kinds.items(), key=lambda kv: -len(kv[1]))[:40]:
        print('  %4d  %-34s %s' % (len(xs), rule, kind))
        for k, d in xs[:min(n_ex, 2)]:
            print('          %s:%s  | %s' % (k, d['line'], (d.get('source') or '')))
    if out_json:
        print('\nwrote', out_json)


if __name__ == '__main__':
    main()
