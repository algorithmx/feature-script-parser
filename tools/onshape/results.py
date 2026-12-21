"""The recorded Onshape evidence of the checks (`tests/onshape/checks/results.json`): one entry
per check file, every run of it, and the golden expectations the cargo test pins (the v6 plan D3).
Shared by check.py, record.py and diff.py.

Layout:
  { "schema": 1, "document": ..., "methods": { "v4": ..., "harness": ... }, "notes": {...},
    "checks": [ { "id": "09", "file": "09-....fs", "title": ..., "expect": [ ... ], "runs": [ ... ] } ] }
A run:  date, method ("v4": hand-written notes of the v4 round, kept verbatim in `observed`;
        "harness": tools/onshape, with the file's sha256, `completion` ("settled" and "unchanged"
        are observations; "timeout" and "error" are not), `roundtrip`, `parser_version`, the
        notices as read and the panel's raw text;
        "runtime": the file's bytes committed to a scratch Feature Studio of the verification
        document and its features inserted in a scratch Part Studio (`runtime_run`), the notices
        of that Part Studio read after regeneration: `element`, `feature_studio`, `features`,
        `parts` (the names of the bodies, where a probe reports), `onshapeVersion`),
        header_version, feature_offered, notices.
A notice: { "stage": "editor" | "runtime", "severity": "warning" | "error" | "info", "line",
        "col" (null when none was recorded), "message" } — Onshape's text verbatim; a notice of
        a run-time record also carries `chain`, the locations Onshape lists for it.
An expectation: { "line", "col" (Onshape's column where the linter's starts at the same place,
        else null), "severity", "rule", "text" (Onshape's message verbatim) } and, only where the
        linter's wording differs from Onshape's, "linter_text" (what the linter must print instead).
        "linter_only" marks a finding the linter reports where Onshape shows no marker on the line:
        its value is the reason (a rule beyond Onshape static, with the check that showed Onshape
        silent); `verify` checks that no recorded notice of the check stands on that line.
        "onshape": "warning" marks an entry whose linter severity is "info" where Onshape's marker
        was yellow (a recorded decision: the rule's evidence); `verify` looks for the notice among
        the warnings, where it was recorded.
"""
import hashlib, json, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
CHECKS = os.path.join(ROOT, 'tests', 'onshape', 'checks')
RESULTS = os.path.join(CHECKS, 'results.json')
PROBE = os.path.join(ROOT, 'tests', 'onshape', 'probe.json')
sys.path.insert(0, os.path.join(ROOT, 'tools', 'corpus')); import paths  # noqa: E402  (BIN, STD)


def load():
    return json.load(open(RESULTS))


def save(data):
    with open(RESULTS, 'w') as f:
        json.dump(data, f, indent=1, ensure_ascii=False)
        f.write('\n')


ELEMENT_ID_FILE = re.compile(r'^[0-9a-f]{24}\.fs$')


def check_files():
    """The check files: every `.fs` in CHECKS but a resolved import source. Such a source is named by the
    element id it stands for (`<element id>.fs`, the lookup the linter documents for the import of another
    tab): the text of a tab of the verification document, committed there for the checks that import it."""
    return sorted(f for f in os.listdir(CHECKS) if f.endswith('.fs') and not ELEMENT_ID_FILE.match(f))


def sha256_file(path):
    return hashlib.sha256(open(path, 'rb').read()).hexdigest()


def by_file(data):
    return {c['file']: c for c in data['checks']}


def notices(run, stage=None):
    return [n for n in run.get('notices', []) if stage is None or n['stage'] == stage]


def latest_run(check, method='harness'):
    return next((r for r in reversed(check['runs']) if r['method'] == method), None)


def probe():
    """The last session probe (tests/onshape/probe.json): signed-in state and parser version."""
    return json.load(open(PROBE)) if os.path.exists(PROBE) else None


def harness_run(rec, parser_version=None):
    """A harness capture (`driver.mjs` batch record) as a run of results.json."""
    notices_ = []
    for s in rec['sets']:
        if s['element'] != 'Feature Studio 1':
            continue
        for n in s['notices']:
            notices_.append({'stage': 'editor', 'severity': n['severity'], 'line': n['line'], 'col': n['col'], 'message': n['message']})
    return {
        'date': rec['date'],
        'method': 'harness',
        'sha256': rec['sha256'],
        'header_version': rec.get('header_version'),
        'completion': rec['completion'],
        'roundtrip': rec['bufEqual'],
        'parser_version': rec.get('parser_version') or parser_version,
        'notices': notices_,
        'raw': rec['raw'],
        'timing': rec['timing'],
    }


def runtime_run(rec):
    """A capture made on a scratch Part Studio's page after regeneration (`driver.mjs` `read()`;
    the record carries `element`, `feature_studio`, `features`, `parts`, `sha256`) as a run of
    results.json. The notices are those of the element the capture names: the module's own
    compile (`stage` "editor": one location, in the Feature Studio) and the rest, read after
    regeneration and listed with the chain of locations through the inserted feature
    (`stage` "runtime": what the features threw and the operations reported, and among them the
    compile's warnings for an inserted feature)."""
    element = rec['element']
    notices_ = []
    for s in rec['sets']:
        if s['element'] != element:
            continue
        for n in s['notices']:
            stage = 'runtime' if len(n.get('detail') or []) > 1 else 'editor'
            notices_.append({'stage': stage, 'severity': n['severity'], 'line': n['line'], 'col': n['col'], 'message': n['message'], 'chain': n.get('detail') or []})
    return {
        'date': rec['date'],
        'method': 'runtime',
        'element': element,
        'feature_studio': rec.get('feature_studio'),
        'features': rec.get('features'),
        'parts': rec.get('parts'),
        'sha256': rec['sha256'],
        'completion': rec.get('completion', 'settled'),
        'parser_version': rec.get('parser_version'),
        'onshapeVersion': rec.get('onshapeVersion'),
        'notices': notices_,
        'raw': rec['raw'],
    }


def merge_runtime(data, name, rec):
    """Add a run-time capture to the check `name`, whose present bytes it must carry (sha256)."""
    c = by_file(data).get(name)
    if c is None:
        sys.exit('no check %s: merge a harness run of it first' % name)
    if rec['sha256'] != sha256_file(os.path.join(CHECKS, name)):
        sys.exit('the capture is not of the present bytes of %s' % name)
    run = runtime_run(rec)
    c['runs'] = [r for r in c['runs'] if not (r['method'] == 'runtime' and r['sha256'] == run['sha256'] and r['date'] == run['date'])]
    # The harness run of the present bytes stays the latest: `verify` reads the file's hash from it.
    c['runs'].insert(0, run)


def new_check(name):
    """A check entry for a new check file: its id, file name, header version and the title of
    its `// CHECK NN: title.` line."""
    src = open(os.path.join(CHECKS, name)).read()
    m = re.search(r'^// CHECK (\S+): (.*?)\s*$', src, re.M)
    return {'id': m.group(1) if m else name.split('-', 1)[0], 'file': name, 'title': (m.group(2).rstrip('.') if m else name),
            'header_version': header_version(src), 'expect': [], 'verdict': None, 'runs': []}


def merge_captures(data, records, replace=True):
    """Add harness runs to the checks whose file names the captures are keyed by (creating the
    check). The parser version of a run is the one the session probe recorded."""
    checks = by_file(data)
    p = probe()
    if not p:
        sys.exit('no session probe (tests/onshape/probe.json): run `driver.mjs` probe() first (docs/retired/v6-plan.md D5)')
    merged = []
    for name, rec in sorted(records.items()):
        c = checks.get(name)
        if c is None:
            c = new_check(name)
            data['checks'].append(c)
            checks[name] = c
        run = harness_run(rec, p.get('parserVersion'))
        c['runs'] = [r for r in c['runs'] if not (r['method'] == 'harness' and r['sha256'] == run['sha256'] and r['date'] == run['date'])]
        if not replace:
            c['runs'].insert(0, run)
        else:
            c['runs'].append(run)
        merged.append(name)
    return merged


def matches(notice, diag):
    """The linter diagnostic is the notice's counterpart: same line, and the linter's message
    starts with Onshape's text."""
    return notice['line'] == diag['line'] and diag['message'].startswith(notice['message'])


def lint(path, extra=()):
    """The linter's diagnostics for one file, as the golden test runs it (with the std copy)."""
    cmd = [paths.BIN, 'lint', path, '--format', 'json'] + (['--std', paths.STD] if os.path.isdir(paths.STD) else []) + list(extra)
    r = subprocess.run(cmd, capture_output=True, text=True)
    try:
        return json.loads(r.stdout)['diagnostics']
    except Exception:
        sys.exit('lint failed for %s: %s' % (path, r.stderr[:400]))


def header_version(src):
    """The FeatureScript version of the file's header.

    The header is a top-level declaration, so it starts a line; a check file may put a
    `// CHECK` comment block before it, which is why the match is not anchored at the
    start of the file (a comment line starts with `//`, so it cannot be mistaken for
    the header)."""
    m = re.search(r'^FeatureScript (\d+);', src, re.M)
    return int(m.group(1)) if m else None
