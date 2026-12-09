#!/usr/bin/env python3
"""update_baselines.py [--check] -- write docs/BASELINES.md from docs/baselines.json

The digests live in the JSON (the machine-readable form the gate compares against); this
script renders the Markdown table from it, so the two cannot drift.

    python3 tools/update_baselines.py           # rewrite docs/BASELINES.md
    python3 tools/update_baselines.py --check   # exit 1 when the Markdown is stale
"""
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(ROOT, 'docs', 'baselines.json')
DOC = os.path.join(ROOT, 'docs', 'BASELINES.md')

HEADER = """# Baselines

The digests the linter's output is compared against. A digest is computed over the
normalized diagnostics of a report - the file (relative to the corpus root), the byte
offset, the rule, the severity, the message and the basis - sorted, so it is the same on
every machine and holds no third-party source.

    python3 tools/corpus/same.py --digest <run>            the six reports of a run
    python3 tools/corpus/same.py --digest-file <file>       one JSON file (a mutation suite)

`tools/gate.sh` reproduces the runs and compares them against `docs/baselines.json`. The
runs themselves are **not** in the repository: the corpus is third-party work with no
stated license, and the runs quote it. The digests are what a change is measured against.

This file is generated from `docs/baselines.json`; edit that one
(`python3 tools/update_baselines.py`).
"""

FOOTER = """
## The mutation suites

Each suite is 40 mutants per class (the first two) or 4 (the third); the digest is over
the whole `results.json`, every mutant's diagnostics and its detection flags.

| suite | digest (tag `-v18`) |
|---|---|
"""

RSS_FOOTER = """
## Peak memory

One `fscript lint` process over the 142 mapped models, with the mirror and the import
map:

    /usr/bin/time -f '%M' fscript lint corpus/tmp-models \\
        --std onshape-std-library-mirror --import-map corpus/import-map.json --format json

| measured | run | peak RSS |
|---|---|---|
{rows}

The figure is recorded in the run directory (`rss.txt`); the audit's history is in
`docs/MEMORY_AUDIT.md`. The corpus gate ran at 8 GB before the leak fix of 2026-12-08
and at 263 MB after it.
"""


def render(data):
    out = [HEADER]
    out.append('## The corpus')
    out.append('')
    out.append('Six reports per run: the models against the mirror, against the snapshot and without a')
    out.append('std copy; the std snapshot against itself and against the mirror; the mirror against')
    out.append('itself.')
    out.append('')
    unmapped = data['corpus']['unmapped']
    mapped = data['corpus']['mapped']
    names = list(unmapped['reports'].keys())
    out.append('| report | unmapped (`%s`) | mapped (`%s`) |' % (unmapped['tag'], mapped['tag']))
    out.append('|---|---|---|')
    for name in names:
        out.append('| `%s` | `%s` | `%s` |' % (name, unmapped['reports'][name], mapped['reports'][name]))
    out.append('| **all** | `%s` | `%s` |' % (unmapped['all'], mapped['all']))
    out.append('')
    out.append('The last three reports are the std copy and the snapshot, which the import map does not')
    out.append('touch; the first three are the models, where the map resolves the element ids the')
    out.append('unmapped run cannot.')
    out.append('')
    out.append(FOOTER)
    for suite, digest in data['mutation'].items():
        out.append('| `%s` | `%s` |' % (suite, digest))
    out.append('')
    out.append('The `-v18` tag is the current one for the mutation suites: the order of two findings of')
    out.append('the same rule at the same place is decided by their message now, so that the order does')
    out.append('not depend on the order the passes ran in (the hardening round). 101 records moved, and')
    out.append('every one of them only in that order: no finding changed. The `-v17` tag is the state')
    out.append('before it, and `-v16` the state before `increment-operator` became an error (the session')
    out.append('of 2026-12-08: Onshape refuses `++` and `--`), which moved the 40 + 40 + 3 records of that')
    out.append('class.')
    out.append('')
    out.append('The corpus moved to `-v19` when the linter learned the history of the Standard Library')
    out.append('(the arities and the definition fields of its exported functions): a file written against')
    out.append('an older std is no longer reported for a signature the std had then. Seven findings left')
    out.append('the corpus reports (one `call-arity` and six `unknown-definition-field`), and none')
    out.append('appeared. The differential against Onshape (49 studios) counted 33 findings Onshape does')
    out.append('not mark statically; it is 26 now, the eight of the "std copy version gap" class down to')
    out.append('one (the one the std mirror cannot settle).')
    out.append('')
    rows = '\n'.join(
        '| %s | `%s` | %s KiB |' % (m['when'], m['run'], '{:,}'.format(m['kib'])) for m in data['rss_kib']['measured']
    )
    out.append(RSS_FOOTER.format(rows=rows))
    out.append('## What the baselines were measured with')
    out.append('')
    out.append('| | |')
    out.append('|---|---|')
    out.append('| standard library copy | `onshape-std-library-mirror` at `a2a7b13ea823f144b20d27198043aea35a64d928` (FeatureScript 2960) |')
    out.append('| std snapshot | `std-3132-snapshot` (FeatureScript 3132) |')
    out.append('| toolchain | rustc 1.99.1 / cargo 1.99.1 |')
    out.append('')
    out.append('The binary\'s digest identifies the build the digests were measured with; it changes with')
    out.append('any source change, so it is a label for the baseline, not a gate.')
    out.append('')
    return '\n'.join(out)


def main():
    data = json.load(open(DATA))
    text = render(data)
    if '--check' in sys.argv:
        old = open(DOC).read() if os.path.exists(DOC) else ''
        if old != text:
            print('docs/BASELINES.md is stale: run python3 tools/update_baselines.py')
            return 1
        print('docs/BASELINES.md is up to date')
        return 0
    open(DOC, 'w').write(text)
    print('docs/BASELINES.md written')
    return 0


if __name__ == '__main__':
    sys.exit(main())
