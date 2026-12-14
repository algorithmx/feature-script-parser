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

Each suite records deterministic fault-injection mutants (`40` per class in the two full
corpus suites, `4` per class in `mutation-p2b`, and up to `20` per class in `mutation-ops`
for operation/query, control-flow, duplicate-symbol, and conditional-field rules); the
digest is over the whole `results.json`, every mutant's diagnostics and its detection flags.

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
    out.append('The `-v19` tag is the current one for the mutation suites: 61 records in each large')
    out.append('suite changed for the bounds/metadata remediation, and every detection status stayed')
    out.append('`hit`; no new operation-rule finding appeared. The P2B suite remained byte-identical.')
    out.append('')
    out.append('The earlier `-v18` tag made message order deterministic: 101 records moved only in order.')
    out.append('The `-v17` tag predates it, and `-v16` predates `increment-operator` becoming an error.')
    out.append('')
    out.append('The corpus moved to `-v22` for the Standard Library re-exports on record')
    out.append('(Refactor_PLAN.md, phase 3): four `unknown-std-module` infos left the models report')
    out.append('without a std copy, and nothing else moved in either mode. They named four modules')
    out.append('the library\'s source has and its documentation does not list (`booleanHeuristics.fs`,')
    out.append('`smjointtype.gen.fs`, `extendsheetboundingtype.gen.fs` and `smreliefstyle.gen.fs`);')
    out.append('`std_index.json` now records the source\'s modules and what each one re-exports, so')
    out.append('`--no-std` sees what `--std` sees. The third-party corpus never redeclares an imported')
    out.append('symbol, so the collision rule did not move there: on a constructed matrix, every')
    out.append('umbrella of the library imported alone against one documented symbol of every')
    out.append('documented module (19,158 comparisons), the two modes disagreed on 818 before and on')
    out.append('none now. The body-lifecycle model, the helper summaries and the station of a')
    out.append('section table (the same phase) added nothing to the corpus and removed nothing.')
    out.append('')
    out.append('The earlier `-v21` baseline moved for the unified static types (Refactor_PLAN.md, phase 2):')
    out.append('six findings added, none removed, all in the std copy, the same two lines in each of')
    out.append('its three reports (`unit-dimension-mismatch` at `decalUtils.fs` 234 and 236). There')
    out.append('`theta`, the angle `atan2` returns (`units.fs:897`), gets `2 * PI` added to it and')
    out.append('subtracted from it, and `units.fs:558` declares `operator+` for two `ValueWithUnits`')
    out.append('only: a true positive by the library\'s own declarations, in a branch the')
    out.append('library itself never reaches; the editor marks nothing there (Onshape check 53),')
    out.append('and regeneration was not observed. The model reports did not move in either mode.')
    out.append('')
    out.append('The earlier `-v20` baseline moved for the example-round remediation. Const-function field facts')
    out.append('added seven std-source `unknown-definition-field` warnings and removed 18 model / 41')
    out.append('snapshot unconfirmed infos; four `inferReferenceOptions` infos left. The `faceNames`')
    out.append('message now names the actual `optionalParameters` map, a wording change that predates')
    out.append('this branch (594cf3b). No new operation-rule findings appeared in the third-party corpus.')
    out.append('')
    out.append('The earlier `-v19` baseline taught the linter the Standard Library history: seven findings')
    out.append('left (one `call-arity` and six `unknown-definition-field`), and the differential against')
    out.append('Onshape (49 studios) counted 26 findings Onshape does not mark statically.')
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
    with open(DATA, encoding='utf-8') as fh:
        data = json.load(fh)
    text = render(data)
    if '--check' in sys.argv:
        if os.path.exists(DOC):
            with open(DOC, encoding='utf-8') as fh:
                old = fh.read()
        else:
            old = ''
        if old != text:
            print('docs/BASELINES.md is stale: run python3 tools/update_baselines.py')
            return 1
        print('docs/BASELINES.md is up to date')
        return 0
    with open(DOC, 'w', encoding='utf-8') as fh:
        fh.write(text)
    print('docs/BASELINES.md written')
    return 0


if __name__ == '__main__':
    sys.exit(main())
