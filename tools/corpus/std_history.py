#!/usr/bin/env python3
"""std_history.py [--mirror DIR] [--snapshot DIR] [--out FILE]

At which FeatureScript versions each exported Standard Library name existed, derived from the
std mirror's git history (one commit per published version, "[✨] Version N.0") and, when the
pulled std snapshot of a later version is present, from that snapshot as the last version.

The output (`crates/fs-analysis/data/std_name_history.json`) lists the versions and, per name,
the ranges of versions at which it was exported by some std module: a function, predicate,
constant, enum, type or operator, and `Enum.MEMBER` for the members of an exported enum. A
name that is not listed was never exported by the std.

    python3 tools/corpus/std_history.py            # regenerate; the linter loads the file
    python3 tools/corpus/std_history.py --check    # exit 1 when the file is stale

Why (the v6 plan): the linter has one std copy, and a file may target an older version, whose
std had names that are gone since (check 11b: valid at header 1420) or lacked names that exist
now. Until now every unknown name in a file older than the std copy was lowered to an info on
the mere chance that it had existed; with this table that is decided per name (a name the std
never exported is reported as usual, at any header).
"""
import argparse
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import paths  # noqa: E402

OUT = os.path.join(ROOT, 'crates', 'fs-analysis', 'data', 'std_name_history.json')
DOC = ('At which FeatureScript versions each exported Standard Library name existed: derived from the std '
       "mirror's git history (one commit per version) and from the std snapshot that follows it, by "
       'tools/corpus/std_history.py; do not edit. Read by crates/fs-analysis/src/history.rs. `names` maps a '
       'name to the ranges [first, last] of indices into `versions` at which some std module exported it '
       '(functions, predicates, constants, enums, types, operators, and `Enum.MEMBER`); a name that is not '
       'listed was never exported by the std.')

DECL = re.compile(r'^\s*export\s+(?:function|predicate|const|enum|type)\s+([A-Za-z_]\w*)', re.M)
OPERATOR = re.compile(r'^\s*export\s+operator\s+([^\s(]+)', re.M)
ENUM_HEAD = re.compile(r'^\s*export\s+enum\s+([A-Za-z_]\w*)\s*\{', re.M)
IDENT = re.compile(r'[A-Za-z_]\w*')


def _strip(text):
    """Without comments and string literals (a brace or a keyword inside them does not count)."""
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith('//', i):
            j = text.find('\n', i)
            j = n if j < 0 else j
            out.append(' ' * (j - i))
            i = j
        elif text.startswith('/*', i):
            j = text.find('*/', i + 2)
            j = n if j < 0 else j + 2
            out.append(' ' * (j - i))
            i = j
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == '\\' else 1
            out.append('"' + ' ' * (j - i - 1) + '"')
            i = j + 1
        else:
            out.append(c)
            i += 1
    return ''.join(out)


def names_of(text):
    """The exported names of one std module."""
    text = _strip(text)
    names = set()
    for m in DECL.finditer(text):
        names.add(m.group(1))
    for m in OPERATOR.finditer(text):
        names.add(m.group(1))
    for m in ENUM_HEAD.finditer(text):
        enum = m.group(1)
        depth, i = 1, m.end()
        while i < len(text) and depth:
            depth += {'{': 1, '}': -1}.get(text[i], 0)
            i += 1
        body = text[m.end():i - 1]
        # A member may carry annotations (`annotation { ... }`) before its name.
        bare, k = [], 0
        while k < len(body):
            if body[k] == '{':
                depth = 1
                k += 1
                while k < len(body) and depth:
                    depth += {'{': 1, '}': -1}.get(body[k], 0)
                    k += 1
                bare.append(' ')
            else:
                bare.append(body[k])
                k += 1
        body = re.sub(r'\bannotation\b', ' ', ''.join(bare))
        for piece in body.split(','):
            ids = IDENT.findall(piece)
            if ids:
                names.add(enum + '.' + ids[-1])
    return names


def git(repo, *args, inp=None):
    r = subprocess.run(['git', '-C', repo] + list(args), input=inp, capture_output=True)
    if r.returncode:
        sys.exit('git %s failed in %s: %s' % (' '.join(args[:2]), repo, r.stderr.decode()[:300]))
    return r.stdout


def mirror_versions(mirror):
    """[(version, commit)] oldest first, of the commits whose subject names a version."""
    out = git(mirror, 'log', '--format=%H%x09%s').decode('utf-8', 'replace').splitlines()
    vs = []
    for line in out:
        h, _, subject = line.partition('\t')
        m = re.search(r'Version (\d+)\.0\b', subject)
        if m:
            vs.append((int(m.group(1)), h))
    vs.sort(key=lambda t: t[0])
    return vs


def names_at(mirror, commit, cache):
    """The exported names of the std at `commit`, reading each blob once."""
    names = set()
    for line in git(mirror, 'ls-tree', '-r', commit).decode().splitlines():
        meta, _, path = line.partition('\t')
        if not path.endswith('.fs'):
            continue
        blob = meta.split()[2]
        if blob not in cache:
            cache[blob] = names_of(git(mirror, 'cat-file', 'blob', blob).decode('utf-8', 'replace'))
        names |= cache[blob]
    return names


def snapshot_names(snapshot):
    """(the exported names of the snapshot, its FeatureScript version: the highest module header)."""
    names, version = set(), 0
    for f in sorted(os.listdir(snapshot)):
        if f.endswith('.fs'):
            with open(os.path.join(snapshot, f), encoding='utf-8', errors='replace') as fh:
                text = fh.read()
            names |= names_of(text)
            m = re.match(r'FeatureScript (\d+);', text)
            if m:
                version = max(version, int(m.group(1)))
    return names, version


def build(mirror, snapshot):
    versions, present = [], []
    cache = {}
    for v, commit in mirror_versions(mirror):
        versions.append(v)
        present.append(names_at(mirror, commit, cache))
    note = 'std mirror %s: %d versions %d..%d' % (os.path.basename(mirror), len(versions), versions[0], versions[-1])
    if os.path.isdir(snapshot):
        snap_names, snap_header = snapshot_names(snapshot)
        if snap_header > versions[-1]:
            versions.append(snap_header)
            present.append(snap_names)
            note += '; std snapshot %s at %d' % (os.path.basename(snapshot), snap_header)
    names = {}
    for i, s in enumerate(present):
        for n in s:
            ranges = names.setdefault(n, [])
            if ranges and ranges[-1][1] == i - 1:
                ranges[-1][1] = i
            else:
                ranges.append([i, i])
    return {'_doc': DOC, 'source': note, 'versions': versions, 'names': {n: names[n] for n in sorted(names)}}


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('--mirror', default=paths.STD)
    ap.add_argument('--snapshot', default=paths.SNAPSHOT)
    ap.add_argument('--out', default=OUT)
    ap.add_argument('--check', action='store_true', help='exit 1 when the file on disk differs')
    a = ap.parse_args()
    if not os.path.isdir(os.path.join(a.mirror, '.git')):
        sys.exit('no std mirror with a git history at %s' % a.mirror)
    data = build(a.mirror, a.snapshot)
    text = json.dumps(data, indent=1, ensure_ascii=False) + '\n'
    if a.check:
        old = open(a.out, encoding='utf-8').read() if os.path.exists(a.out) else ''
        if old != text:
            sys.exit('%s is stale: run python3 tools/corpus/std_history.py' % os.path.relpath(a.out, ROOT))
        print('%s is up to date (%s; %d names)' % (os.path.relpath(a.out, ROOT), data['source'], len(data['names'])))
        return
    with open(a.out, 'w', encoding='utf-8') as f:
        f.write(text)
    print('wrote %s: %s; %d names' % (os.path.relpath(a.out, ROOT), data['source'], len(data['names'])))


if __name__ == '__main__':
    main()
