#!/usr/bin/env python3
"""differential.py — the linter against Onshape on the same text (the v6 plan, phase 2).

usage:
  differential.py corpus [--capture FILE] [--out-dir DIR]
      Phase 2a. `driver.mjs` observeBatch opened studios of the corpus read-only (a locked page:
      the notices of the committed source as it is) and fetched that source through the studio
      API. Every observed studio's text is linted here, with the std copy and the import map, and
      compared with Onshape's notices: per rule, both / linter-only / Onshape-only, and every
      disagreement listed for classification.
  differential.py mutants --capture FILE [--out-dir DIR]
      Phase 2b. The same comparison for mutants (tools/corpus/mutate.py) of std-only sources that
      went through the uncommitted buffer (`driver.mjs` batch): does Onshape report anything at
      the mutation's line? That is the recall of the statically detectable classes.

A notice and a diagnostic agree when they stand on the same line and one text starts with the
other. Onshape's infos ("Unused declaration: X", "Variable x set but not used") are compared with
the linter's infos by line only. The report holds no source text: the corpus models are
third-party (tools/corpus/README.md); the captures stay under runs/.
"""
import argparse, collections, hashlib, json, os, subprocess, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import results as R  # noqa: E402
import paths  # noqa: E402

ROOT = R.ROOT
DIFF = os.path.join(ROOT, 'tests', 'onshape', 'differential')
CAPTURES = os.path.join(ROOT, 'runs', 'onshape', 'captures')
IMPORT_MAP = os.path.join(ROOT, 'corpus', 'import-map.json')
MANIFEST = os.path.join(ROOT, 'tools', 'corpus', 'manifest.json')

INFO_KIND = [('Unused declaration:', 'unused-declaration'), ('set but not used', 'unused-variable')]


def lint_text(text, name, extra=()):
    """The linter's diagnostics for `text` (written to a scratch file; the same options as the corpus runs)."""
    d = os.path.join(ROOT, 'runs', 'onshape', 'differential-src')
    os.makedirs(d, exist_ok=True)
    path = os.path.join(d, name)
    with open(path, 'w', encoding='utf-8') as f:
        f.write(text)
    cmd = [paths.BIN, 'lint', path, '--format', 'json'] + (['--std', paths.STD] if os.path.isdir(paths.STD) else [])
    if os.path.exists(IMPORT_MAP):
        cmd += ['--import-map', IMPORT_MAP]
    r = subprocess.run(cmd + list(extra), capture_output=True, text=True)
    try:
        return json.loads(r.stdout)['diagnostics']
    except Exception:
        sys.exit('lint failed for %s: %s' % (name, r.stderr[:400]))


def agree(notice, diag):
    a, b = notice['message'], diag['message']
    return notice['line'] == diag['line'] and (b.startswith(a) or (len(a) > 12 and a.startswith(b[:40])))


def compare(notices, diags):
    """{both, linter_only, onshape_only, infos} for one text: lists of (notice, diag | None) pairs."""
    marked = [n for n in notices if n['severity'] in ('warning', 'error')]
    found = [d for d in diags if d['severity'] in ('error', 'warning')]
    both, linter_only, onshape_only = [], [], []
    used = set()
    for d in found:
        hit = next((i for i, n in enumerate(marked) if i not in used and agree(n, d)), None)
        if hit is None:
            linter_only.append(d)
        else:
            used.add(hit)
            both.append((marked[hit], d))
    onshape_only = [n for i, n in enumerate(marked) if i not in used]
    # infos: Onshape's and the linter's, by line and kind
    onshape_infos = [n for n in notices if n['severity'] == 'info']
    linter_infos = [d for d in diags if d['severity'] == 'info']
    infos = {'both': 0, 'onshape_only': [], 'linter_only': [d for d in linter_infos]}
    for n in onshape_infos:
        kind = next((r for p, r in INFO_KIND if n['message'].startswith(p)), None)
        d = next((d for d in linter_infos if d['line'] == n['line'] and (kind is None or d['rule'] == kind)), None)
        if d:
            infos['both'] += 1
            if d in infos['linter_only']:
                infos['linter_only'].remove(d)
        else:
            infos['onshape_only'].append(n)
    return {'both': both, 'linter_only': linter_only, 'onshape_only': onshape_only, 'infos': infos}


def new_notices(notices, base):
    """The notices of a mutant's run that its base file's run did not have (by severity and text:
    lines may shift between a base and its mutant)."""
    remaining = collections.Counter((n['severity'], n['message']) for n in base)
    out = []
    for n in notices:
        k = (n['severity'], n['message'])
        if remaining[k] > 0:
            remaining[k] -= 1
        else:
            out.append(n)
    return out


def by_rule(cmp):
    """{rule: [both, linter-only]} and the Onshape-only notices (no rule by definition)."""
    t = collections.defaultdict(lambda: [0, 0])
    for n, d in cmp['both']:
        t[d['rule']][0] += 1
    for d in cmp['linter_only']:
        t[d['rule']][1] += 1
    return t


def linecmp(d):
    return {'line': d['line'], 'col': d['column'], 'severity': d['severity'], 'rule': d['rule'], 'message': d['message']}


def noticerec(n):
    return {'line': n['line'], 'col': n['col'], 'severity': n['severity'], 'message': n['message']}


# The classification of the 2a round (reviewed by hand, notice by notice): by the file's name and the
# rule, else by the rule. "Beyond Onshape static" findings are true by the registry's recorded
# evidence; the others name what is not a finding on the code.
CLASS = {
    ('drive-train-generator.fs', 'unknown-enum-member'): 'import pins a microversion the corpus lacks',
    ('planetary-gears.fs', 'unknown-enum-member'): 'import pins a microversion the corpus lacks',
    ('drive-train-generator.fs', 'parameter-default-type'): 'import pins a microversion the corpus lacks',
    ('planetary-gears.fs', 'parameter-default-type'): 'import pins a microversion the corpus lacks',
    ('sheetmetalstart-fs.fs', 'unknown-definition-field'): 'std copy version gap',
    ('sphere-fs.fs', 'call-arity'): 'std copy version gap',
    ('sheetmetalflangeplus-fs.fs', 'call-arity'): 'std copy version gap',
    ('hole-fs.fs', 'definition-field-type'): 'documentation inaccuracy (D10)',
    ('multi-plane.fs', 'unknown-definition-field'): 'beyond Onshape static (true at run time)',
    ('extrudevertex-fs.fs', 'call-argument-type'): 'beyond Onshape static (true at run time)',
    (None, 'return-type-mismatch'): 'beyond Onshape static (true at run time)',
    (None, 'missing-conditional-definition-field'): 'beyond Onshape static (doc-derived; run time not observed)',
    ('radiate-surface.fs', 'parameter-default-type'): 'beyond Onshape static (doc-derived; run time not observed)',
}
CLASS_NOTE = {
    'import pins a microversion the corpus lacks':
        "the import names a microversion of `Spur gear Feature Studio` older than the one pulled (another workspace, header 1576): the enum "
        "members were renamed since (`GearInputType.module` is `MODULE`); Onshape loads the pinned one and shows nothing",
    'std copy version gap': "the std at the file's version had that field or signature; the linter has one std copy (the mirror, v2960)",
    'documentation inaccuracy (D10)': 'the documentation index describes the field otherwise than the std source uses it (GRAMMAR_AUDIT D10)',
    'beyond Onshape static (true at run time)': "Onshape reports it only at regeneration (the registry's evidence: checks 04, 05, 15)",
    'beyond Onshape static (doc-derived; run time not observed)': 'a rule derived from the documentation; Onshape shows nothing static',
}
# What the linter's infos mean where Onshape has none (the rules the v6 round decided on).
INFO_NOTE = {
    'unused-declaration': "Onshape marks an unused declaration from FeatureScript 1948 on (a version search on the text of check 26); these studios are older",
    'likely-undeclared-variable': "a name no import the linter can read supplies; an info since the triage of phase 4 (Onshape marks none of them here)",
    'unresolved-import': "every one is an import of a document the session cannot read (403); Onshape shows no notice in the committed studios",
}


def classify(file_name, rule):
    for (f, r), c in CLASS.items():
        if (f is None or file_name == f) and (r is None or rule == r):
            return c
    return 'unclassified'


def own_notices(rec, studio_name):
    """The notices of the open studio itself: its set in the panel; none when the panel has no set
    for it (Onshape lists a Feature Studio there only when it has a notice)."""
    for s in rec.get('sets', []):
        if s['element'] == studio_name:
            return s['notices']
    return None if rec.get('error') else []


def cmd_corpus(a):
    capture = json.load(open(a.capture))['records']
    manifest = {s['path']: s for s in json.load(open(MANIFEST))['studios']}
    per_rule = collections.defaultdict(lambda: [0, 0])
    files, rows = [], []
    infos_total = collections.Counter()
    for path, rec in sorted(capture.items()):
        m = manifest.get(path, {})
        cat = next((s['cat'] for s in json.load(open(a.sample)) if s['id'] == path), '?') if a.sample and os.path.exists(a.sample) else '?'
        if rec.get('error') or rec.get('contents') is None:
            rows.append({'file': path, 'category': cat, 'error': rec.get('error') or 'no source fetched'})
            continue
        if rec.get('editorSha256') != rec.get('contentsSha256'):
            rows.append({'file': path, 'category': cat, 'error': 'editor text and fetched source differ'})
            continue
        notices = own_notices(rec, m.get('studio_name'))
        if notices is None:
            rows.append({'file': path, 'category': cat, 'error': 'no notices read'})
            continue
        diags = lint_text(rec['contents'], hashlib.sha1(path.encode()).hexdigest()[:12] + '.fs')
        cmp = compare(notices, diags)
        t = by_rule(cmp)
        for r, (b, l) in t.items():
            per_rule[r][0] += b
            per_rule[r][1] += l
        infos_total['both'] += cmp['infos']['both']
        infos_total['onshape_only'] += len(cmp['infos']['onshape_only'])
        infos_total['linter_only'] += len([d for d in cmp['infos']['linter_only']])
        row = {'file': path, 'document': m.get('doc_name'), 'studio': m.get('studio_name'), 'did': m.get('did'), 'eid': m.get('eid'),
               'category': cat, 'header': R.header_version(rec['contents']), 'lines': rec['contents'].count('\n'),
               'sha256': rec['contentsSha256'], 'onshape': {'warning_error': len([n for n in notices if n['severity'] != 'info']), 'info': len([n for n in notices if n['severity'] == 'info'])},
               'linter': dict(collections.Counter(d['severity'] for d in diags)), 'both': len(cmp['both']),
               'linter_only': [dict(linecmp(d), classification=classify(os.path.basename(path), d['rule'])) for d in cmp['linter_only']],
               'onshape_only': [noticerec(n) for n in cmp['onshape_only']],
               'onshape_infos_without_linter': [noticerec(n) for n in cmp['infos']['onshape_only']],
               'linter_infos': dict(collections.Counter(d['rule'] for d in cmp['infos']['linter_only']))}
        rows.append(row)
        files.append((path, notices, diags, cmp))
    os.makedirs(a.out_dir, exist_ok=True)
    bin_sha = hashlib.sha256(open(paths.BIN, 'rb').read()).hexdigest()[:16]
    data = {'_doc': 'Phase 2a (the v6 plan): the linter against Onshape on the same text, for studios of the corpus opened read-only '
                    '(tools/onshape/differential.py corpus). No source text here: the models are third-party; the captures stay under runs/.',
            'capture': os.path.relpath(a.capture, ROOT), 'date': max(r.get('date', '') for r in capture.values())[:10],
            'linted_with': {'binary': paths.BIN, 'sha256_16': bin_sha, 'import_map': os.path.exists(IMPORT_MAP)},
            'per_rule': {r: {'both': b, 'linter_only': l} for r, (b, l) in sorted(per_rule.items(), key=lambda kv: -(kv[1][0] + kv[1][1]))},
            'infos': dict(infos_total), 'files': rows}
    json.dump(data, open(os.path.join(a.out_dir, '2a-corpus.json'), 'w'), indent=1, ensure_ascii=False)
    md = ['# The linter against Onshape on corpus studios (phase 2a)', '',
          f"{len(files)} studios of {len({r.get('did') for r in rows if r.get('did')})} documents, opened read-only on {data['date']} "
          "(a locked page: the buffer is never set; the notices of the committed source as it is). The same text, fetched through the "
          f"studio API, was linted with the std mirror and the import map (linter binary sha256 {bin_sha}). Details, notice by notice: `2a-corpus.json`.", '',
          '| rule | both | linter-only |', '|---|---:|---:|']
    md += [f'| `{r}` | {b} | {l} |' for r, (b, l) in sorted(per_rule.items(), key=lambda kv: -(kv[1][0] + kv[1][1]))]
    md += [f"| *(Onshape-only notices, no linter finding)* | | {sum(len(r['onshape_only']) for r in rows)} |", '',
           f"Infos: {infos_total['both']} Onshape infos with a linter info on the line, {infos_total['onshape_only']} without; "
           f"{infos_total['linter_only']} linter infos beyond them (by rule: {dict(sum((collections.Counter(r['linter_infos']) for r in rows), collections.Counter()).most_common())}).", '']
    md += ['## The linter-only findings, classified', '', '| class | findings | rules | what it is |', '|---|---:|---|---|']
    cls = collections.defaultdict(collections.Counter)
    for r in rows:
        for x in r.get('linter_only', []):
            cls[x['classification']][x['rule']] += 1
    for c, rules in sorted(cls.items(), key=lambda kv: -sum(kv[1].values())):
        md.append(f"| {c} | {sum(rules.values())} | {', '.join('`' + k + '` ' + str(v) for k, v in rules.most_common())} | {CLASS_NOTE.get(c, '')} |")
    md.append('')
    if 'unclassified' in cls:
        md += ['**Unclassified findings remain.**', '']
    info_rules = sum((collections.Counter(r['linter_infos']) for r in rows), collections.Counter())
    noted = [(rule, info_rules[rule], text) for rule, text in INFO_NOTE.items() if info_rules.get(rule)]
    if noted:
        md += ['The linter infos Onshape has no info for, where the v6 round decided something:', '']
        md += [f"* `{rule}` ({n}): {text}" for rule, n, text in noted]
        md.append('')
    bad = [r for r in rows if r.get('error')]
    if bad:
        md += ['Not compared: ' + '; '.join(f"{r['file']} ({r['error']})" for r in bad), '']
    print('\n'.join(md))
    open(os.path.join(a.out_dir, '2a-corpus.md'), 'w').write('\n'.join(md) + '\n')


def cmd_mutants(a):
    """Phase 2b: every mutant through the uncommitted buffer; Onshape's answer at the mutation's line."""
    muts = json.load(open(a.results))
    cap = json.load(open(a.capture))['records']
    checks = R.by_file(R.load())
    table = collections.OrderedDict()
    rows = []
    for m in muts:
        rel = m['mutant'].replace('mutants/', '', 1)
        rec = cap.get('m/' + rel)
        base_name = m['file'].split('/')[-1]
        if rec is None or rec.get('completion') not in ('settled', 'unchanged'):
            rows.append({'cls': m['cls'], 'mutant': rel, 'error': 'no settled capture'})
            continue
        notices = next((s['notices'] for s in rec.get('sets', []) if s['element'] == 'Feature Studio 1'), [])
        brec = cap.get('base/fixtures/' + base_name)
        if brec:
            base = next((s['notices'] for s in brec.get('sets', []) if s['element'] == 'Feature Studio 1'), [])
        else:
            run = R.latest_run(checks[base_name]) if base_name in checks else None
            base = [n for n in R.notices(run)] if run else []
        new = new_notices(notices, base)     # by severity and text; lines may shift
        line = int(m['line'])
        at_line = [n for n in new if n['line'] == line and n['severity'] in ('warning', 'error')]
        new_marked = [n for n in new if n['severity'] in ('warning', 'error')]
        control = m['cls'].startswith('control-')
        # a base Onshape could not analyse (a red error of its own) hides the mutation: not observable
        base_errors = [n for n in base if n['severity'] == 'error']
        observable = not base_errors
        hit = (m['status'] == 'hit') and not control
        silent = not m['new'] if control else None
        t = table.setdefault(m['cls'], collections.Counter())
        t['n'] += 1
        t['observable'] += observable
        t['onshape_at_line'] += bool(observable and at_line)
        t['onshape_new'] += bool(observable and new_marked)
        t['linter_hit'] += bool(observable and hit)
        t['linter_silent'] += bool(observable and silent)
        t['both'] += bool(observable and hit and at_line)
        t['neither'] += bool(observable and not hit and not new_marked)
        for n in at_line:
            t['text:' + n['message'][:90]] += 1
        rows.append({'cls': m['cls'], 'mutant': rel, 'base': m['file'], 'line': line,
                     'linter': 'silent (control)' if (control and silent) else m['status'], 'observable': observable,
                     'base_errors': [noticerec(n) for n in base_errors][:3],
                     'onshape_at_line': [noticerec(n) for n in at_line] if observable else [],
                     'onshape_new_elsewhere': [noticerec(n) for n in new_marked if n not in at_line] if observable else []})
    os.makedirs(a.out_dir, exist_ok=True)
    tot = collections.Counter()
    for t in table.values():
        tot.update({k: v for k, v in t.items() if not k.startswith('text:')})
    ncontrol = sum(t['n'] for k, t in table.items() if k.startswith('control-'))
    md = ['# Mutants in the uncommitted buffer (phase 2b)', '',
          f"{tot['n']} mutants of {len(table)} classes, made by `tools/corpus/mutate.py` from std-only sources (tests/fixtures/pass and the clean check files; "
          "`runs/mutation-p2b`), each set as the uncommitted buffer of the verification studio, next to their base files. \"Onshape at the line\": a warning "
          "or error notice of the mutant's run that its base file's run did not have, on the mutation's line. \"linter hit\": the expected rule at the "
          "mutation's line with its default severity (the `control-*` classes must stay silent). Details: `2b-mutants.json`.", '',
          '| class | mutants | observable | Onshape at the line | linter hit | both | Onshape elsewhere only | Onshape silent, linter reports | neither |',
          '|---|---:|---:|---:|---:|---:|---:|---:|---:|']
    for cls, t in table.items():
        hit = f"{t['linter_silent']}/{t['n']} silent" if cls.startswith('control-') else str(t['linter_hit'])
        extra = 0 if cls.startswith('control-') else t['linter_hit'] - t['both'] - (t['onshape_new'] - t['onshape_at_line'])
        md.append(f"| `{cls}` | {t['n']} | {t['observable']} | {t['onshape_at_line']} | {hit} | {t['both']} | {t['onshape_new'] - t['onshape_at_line']} | {extra} | {t['neither']} |")
    elsewhere = tot['onshape_new'] - tot['onshape_at_line']
    silent_onshape = tot['observable'] - tot['onshape_new'] - tot['linter_silent']
    md += [f"\"Observable\": the base file compiles in Onshape without a red error of its own (a red error suppresses every semantic marker: the mutation "
           f"could not be seen). Of the {tot['onshape_new']} mutants Onshape reports, the linter reports {tot['both'] + elsewhere} too (on another line for {elsewhere}: "
           f"a statement that lost its semicolon, an unbalanced brace). Of the {silent_onshape} it does not report (controls aside), the linter reports "
           f"{tot['linter_hit'] - tot['both'] - elsewhere} beyond Onshape static and matches the silence on {tot['neither'] - tot['linter_silent']} with an info. "
           f"The {tot['n'] - tot['observable']} mutants of bases Onshape could not analyse are left out of every count.", '']
    for cls, t in table.items():
        texts = [(k[5:], v) for k, v in t.items() if k.startswith('text:')]
        if texts:
            md.append(f"* `{cls}`: " + '; '.join(f"{c}x {txt!r}" for txt, c in sorted(texts, key=lambda kv: -kv[1])[:4]))
    md.append('')
    json.dump({'_doc': "Phase 2b (the v6 plan): mutants of std-only sources through the uncommitted buffer (tools/onshape/differential.py mutants). "
                       "The bases are this repo's fixtures and check files; no third-party source is involved.",
               'mutation_run': os.path.relpath(a.results, ROOT), 'capture': os.path.relpath(a.capture, ROOT),
               'classes': {k: dict(v) for k, v in table.items()}, 'mutants': rows},
              open(os.path.join(a.out_dir, '2b-mutants.json'), 'w'), indent=1, ensure_ascii=False)
    print('\n'.join(md))
    open(os.path.join(a.out_dir, '2b-mutants.md'), 'w').write('\n'.join(md) + '\n')


if __name__ == '__main__':
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    sub = ap.add_subparsers(dest='cmd', required=True)
    c = sub.add_parser('corpus', help='phase 2a: the observed corpus studios')
    c.add_argument('--capture', default=os.path.join(CAPTURES, 'p2a-observe.json'))
    c.add_argument('--sample', default=os.path.join(CAPTURES, 'p2a-sample.json'))
    c.add_argument('--out-dir', default=DIFF)
    c.set_defaults(fn=cmd_corpus)
    c = sub.add_parser('mutants', help='phase 2b: mutants of std-only sources through the buffer')
    c.add_argument('--results', default=os.path.join(ROOT, 'runs', 'mutation-p2b', 'results.json'))
    c.add_argument('--capture', default=os.path.join(CAPTURES, 'p2b-mutants.json'))
    c.add_argument('--out-dir', default=DIFF)
    c.set_defaults(fn=cmd_mutants)
    a = ap.parse_args()
    a.fn(a)
