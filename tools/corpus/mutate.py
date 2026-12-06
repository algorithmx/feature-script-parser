#!/usr/bin/env python3
"""Mutation recall harness for the FeatureScript linter.

Takes .fs files that lint clean of errors, injects ONE known error per mutant, lints the mutant and
checks whether the linter reports it (right rule, right place, right severity).

usage: mutate.py [--base DIR] [--std DIR] [--bin PATH] [--cap N] [--seed S] [--out DIR] [--classes a,b,..]

Expected rules/severities come from the OFFICIAL Onshape docs (tokens.html, top-level.html, uispec.html,
library.html) and, where noted, from verified Onshape Feature Studio runs (onshape-cases/results/*.md).
Nothing here uses any repository as a grammar reference.
"""
import argparse, collections, json, os, random, re, subprocess, sys, shutil
from concurrent.futures import ThreadPoolExecutor

ap = argparse.ArgumentParser()
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
ap.add_argument('--base', default=paths.STD)
ap.add_argument('--std', default=paths.STD)
ap.add_argument('--bin', default=paths.BIN)
ap.add_argument('--cap', type=int, default=30, help='max mutants per class')
ap.add_argument('--per-file', type=int, default=2, help='max mutants per class per base file')
ap.add_argument('--seed', type=int, default=1)
ap.add_argument('--out', default=os.path.join(paths.CORPUS, 'mutation'))
ap.add_argument('--classes', default='')
ap.add_argument('--jobs', type=int, default=8)
ap.add_argument('--skip-dir-prefix', default='', help='skip sub-directories whose name starts with this (e.g. std__)')
A = ap.parse_args()
RANK = {'info': 0, 'warning': 1, 'error': 2}

def sh(args):
    return subprocess.run(args, capture_output=True)

def lint(path):
    r = sh([A.bin, 'lint', path, '--format', 'json', '--std', A.std])
    try:
        j = json.loads(r.stdout)
    except Exception:
        return None, r.returncode
    return j['diagnostics'], r.returncode

def dump(path):
    r = sh([A.bin, 'dump', path, '--json'])
    if r.returncode != 0:
        return None
    try:
        return json.loads(r.stdout)
    except Exception:
        return None

def mask(b):
    """same-length copy of bytes with comments and string contents blanked (newlines kept)."""
    out = bytearray(b); i = 0; n = len(b)
    while i < n:
        c = b[i]
        if b[i:i+2] == b'//':
            while i < n and b[i] != 10: out[i] = 32; i += 1
        elif b[i:i+2] == b'/*':
            while i < n and b[i:i+2] != b'*/':
                if b[i] != 10: out[i] = 32
                i += 1
            for k in (i, i+1):
                if k < n: out[k] = 32
            i += 2
        elif c == 34:
            i += 1
            while i < n and b[i] != 34:
                if b[i] == 92: out[i] = 32; i += 1
                if i < n and b[i] != 10: out[i] = 32
                i += 1
            i += 1
        else:
            i += 1
    return bytes(out)

def line_of(b, off):
    return b.count(b'\n', 0, off) + 1

def walk(n, f, parent=None, field=None):
    if isinstance(n, dict):
        if 'kind' in n and isinstance(n['kind'], dict) and len(n['kind']) == 1 and 'span' in n:
            k = next(iter(n['kind'])); f(n, k, parent, field)
            parent = (k, n)
        for kk, v in n.items():
            if kk != 'doc': walk(v, f, parent, kk)
    elif isinstance(n, list):
        for v in n: walk(v, f, parent, field)

# ---- std knowledge (from the std-library copy used as --std runtime) ----
def build_std_knowledge():
    arities = collections.defaultdict(set); enums = {}
    files = [os.path.join(dp, f) for dp, _, fn in os.walk(A.std) for f in fn if f.endswith('.fs') and '.git' not in dp]
    with ThreadPoolExecutor(A.jobs) as ex: asts = list(ex.map(dump, files))
    for ast in asts:
        if not ast: continue
        for it in ast['items']:
            k = it['kind']
            if 'Function' in k: arities[k['Function']['name']['name']].add(len(k['Function']['sig']['params']))
            if 'Predicate' in k:
                p = k['Predicate']; arities[p['name']['name']].add(len(p.get('params', p.get('sig', {}).get('params', []))))
            if 'Enum' in k: enums[k['Enum']['name']['name']] = [m['name']['name'] for m in k['Enum']['members']]
    return arities, enums

# ---------------------------------------------------------------- mutators
# Each generator yields dicts: {new: bytes, line: int, note: str}
LEN_UNITS = rb'(?:meter|centimeter|millimeter|inch|foot|yard)'
FEATURE_PRE = re.compile(rb'defineFeature\s*\(\s*function\s*\([^)]*\)\s*precondition\s*\{')

def sites_delete_semicolon(ctx):
    b, m = ctx['b'], ctx['m']
    for x in re.finditer(rb';[ \t]*\n', m):
        # only statement-ending semicolons inside function bodies (indented)
        ls = m.rfind(b'\n', 0, x.start()) + 1
        if m[ls:ls+4] != b'    ' or b'for' in m[ls:x.start()]: continue
        yield dict(new=b[:x.start()] + b[x.start()+1:], line=line_of(b, x.start()), note=b[ls:x.end()].strip()[:60].decode('utf8', 'replace'))

def sites_unbalanced_brace(ctx):
    b, m = ctx['b'], ctx['m']
    for x in re.finditer(rb'\n(\}+)[ \t]*\n', m):          # a column-0 closing brace of a top-level item
        yield dict(new=b[:x.start(1)] + b[x.start(1)+1:], line=line_of(b, x.start(1)), note='deleted column-0 }')

def sites_reserved_word(ctx):
    b, m = ctx['b'], ctx['m']
    words = [b'assert', b'case', b'default', b'do']        # tokens.html "Reserved for future use" (switch excluded: has an expression form)
    for i, x in enumerate(re.finditer(rb'\b(var|const)\s+([A-Za-z_]\w*)\b', m)):
        if line_ok_fn(m, x.start()):
            w = words[i % len(words)]
            yield dict(new=b[:x.start(2)] + w + b[x.end(2):], line=line_of(b, x.start(2)), note='%s -> %s' % (x.group(2).decode(), w.decode()))

def line_ok_fn(m, off):   # inside an indented (function-body) line
    ls = m.rfind(b'\n', 0, off) + 1
    return m[ls:ls+4] == b'    '

def sites_misspelled_std(ctx):
    b, m, ast = ctx['b'], ctx['m'], ctx['ast']
    known, local = ctx['stdnames'], ctx['local']
    out = []
    def f(n, k, p, field):
        if k == 'Call':
            c = n['kind']['Call']['callee']
            if 'Ident' in c['kind']:
                nm = c['kind']['Ident']
                if nm in known and nm not in local and len(nm) >= 5:
                    out.append((c['span'], nm))
    walk(ast, f)
    for sp, nm in out:
        i = len(nm) // 2
        bad = nm[:i] + nm[i+1] + nm[i] + nm[i+2:] if nm[i] != nm[i+1] else nm[:i] + nm[i+1:]
        if bad in known or bad in ctx['allnames']: continue
        yield dict(new=b[:sp['start']] + bad.encode() + b[sp['end']:], line=line_of(b, sp['start']), note='%s -> %s' % (nm, bad))

def sites_wrong_arity(ctx):
    b, ast, ar, local = ctx['b'], ctx['ast'], ctx['arities'], ctx['local']
    out = []
    def f(n, k, p, field):
        if k == 'Call':
            c = n['kind']['Call']
            if 'Ident' in c['callee']['kind']:
                nm = c['callee']['kind']['Ident']
                if nm in ar and nm not in local: out.append((n, nm))
    walk(ast, f)
    for n, nm in out:
        args = n['kind']['Call']['args']; k = len(args); sp = n['span']
        if b[sp['end']-1:sp['end']] != b')': continue
        if k + 1 not in ar[nm]:
            new = b[:sp['end']-1] + (b', 0' if k else b'0') + b[sp['end']-1:]; how = 'added extra argument'
        elif k >= 1 and k - 1 not in ar[nm]:
            lo = args[k-2]['span']['end'] if k >= 2 else args[0]['span']['start']
            new = b[:lo] + b[args[k-1]['span']['end']:]; how = 'removed last argument'
        else: continue
        yield dict(new=new, line=line_of(b, sp['start']), note='%s: %s (arities %s)' % (nm, how, sorted(ar[nm])))

def bound_map_sites(ctx, key, tag):
    b, m = ctx['b'], ctx['m']
    for x in re.finditer(rb'\}\s*as\s+LengthBoundSpec\b', m):
        depth = 0; i = x.start()
        while i >= 0:
            if m[i:i+1] == b'}': depth += 1
            elif m[i:i+1] == b'{':
                depth -= 1
                if depth == 0: break
            i -= 1
        if i < 0: continue
        k = re.search(rb'\(\s*(' + LEN_UNITS + rb')\s*\)\s*:', m[i:x.start()])
        if not k: continue
        s = i + k.start(1); e = i + k.end(1)
        yield dict(new=b[:s] + key + b[e:], line=line_of(b, s), note='%s key (%s) in `as LengthBoundSpec` literal' % (tag, k.group(1).decode()))

def sites_unitless_existing(ctx): return bound_map_sites(ctx, b'unitless', '(unitless)')
def sites_degree_existing(ctx): return bound_map_sites(ctx, b'degree', '(degree)')

def inline_bound(ctx, lit, tag):
    b, ast = ctx['b'], ctx['ast']; out = []
    def f(n, k, p, field):
        if k == 'Call':
            c = n['kind']['Call']
            if c['callee']['kind'].get('Ident') == 'isLength' and len(c['args']) == 2: out.append(c['args'][1]['span'])
    walk(ast, f)
    for sp in out:
        yield dict(new=b[:sp['start']] + lit + b[sp['end']:], line=line_of(b, sp['start']), note='isLength bound replaced by %s literal' % tag)

def sites_unitless_inline(ctx): return inline_bound(ctx, b'{ (unitless) : [0, 1, 2] } as LengthBoundSpec', '(unitless)')
def sites_degree_inline(ctx): return inline_bound(ctx, b'{ (degree) : [0, 90, 180] } as LengthBoundSpec', '(degree)')

def sites_remove_export(ctx):
    b, m = ctx['b'], ctx['m']
    for x in re.finditer(rb'\bexport\s+(const\s+\w+\s*=\s*defineFeature)', m):
        if b'Feature Type Name' in b[max(0, x.start()-900):x.start()]:
            yield dict(new=b[:x.start()] + b[x.start(1):], line=line_of(b, x.start()), note='export removed from defineFeature const')

def block_end(m, i):   # i at '{' -> index after matching '}'
    d = 0
    while i < len(m):
        if m[i:i+1] == b'{': d += 1
        elif m[i:i+1] == b'}':
            d -= 1
            if d == 0: return i + 1
        i += 1
    return -1

def sites_remove_precondition(ctx):
    b, m = ctx['b'], ctx['m']
    for x in FEATURE_PRE.finditer(m):
        if b'Feature Type Name' not in b[max(0, x.start()-900):x.start()]: continue
        ps = m.index(b'precondition', x.start()); bs = x.end() - 1; be = block_end(m, bs)
        if be < 0: continue
        yield dict(new=b[:ps] + b[be:], line=line_of(b, x.start()), note='precondition block removed')

def sites_new_map(ctx):
    b, m = ctx['b'], ctx['m']
    for x in re.finditer(rb'\bnew\s+(box)\b', m):
        yield dict(new=b[:x.start(1)] + b'map' + b[x.end(1):], line=line_of(b, x.start()), note='new box -> new map')

def sites_top_level_var(ctx):
    b, ast = ctx['b'], ctx['ast']
    items = ast['items']
    for i in range(1, len(items)):
        e = items[i-1]['span']['end']
        yield dict(new=b[:e] + b'\nvar mutantTopLevel = 1;\n' + b[e:], line=line_of(b, e) + 1, note='top-level `var` inserted after item %d' % i)

def sites_bare_throw(ctx):
    b, ast = ctx['b'], ctx['ast']; out = []
    def f(n, k, p, field):
        if k == 'Throw': out.append(n['span'])
    walk(ast, f)
    for sp in out:
        if b[sp['end']-1:sp['end']] != b';': continue
        yield dict(new=b[:sp['start']] + b'throw' + b[sp['end']-1:], line=line_of(b, sp['start']), note='`throw <expr>;` -> `throw;`')

def sites_bad_escape(ctx):
    b, ast = ctx['b'], ctx['ast']; out = []
    for it in ast['items']:
        if 'Function' in it['kind']:
            def f(n, k, p, field):
                if k == 'Str' and n['span']['end'] - n['span']['start'] >= 4 and b[n['span']['start']:n['span']['start']+1] == b'"' and b'\\' not in b[n['span']['start']:n['span']['end']]:
                    out.append(n['span'])
            walk(it['kind']['Function']['sig']['body'], f)
    for sp in out:
        yield dict(new=b[:sp['start']+1] + b'\\q' + b[sp['start']+1:], line=line_of(b, sp['start']), note='\\q inserted in a string literal')

def sites_control_reformat(ctx):
    b, m = ctx['b'], ctx['m']
    for x in re.finditer(rb';[ \t]*\n', m):
        if line_ok_fn(m, x.start()):
            yield dict(new=b[:x.start()+1] + b' // mutate.py control comment\n\n' + b[x.start()+1:].lstrip(b' \t'), line=line_of(b, x.start()), note='comment + blank line inserted (must stay silent)')

def sites_dup_enum(ctx):
    b, ast = ctx['b'], ctx['ast']
    for it in ast['items']:
        if 'Enum' in it['kind']:
            ms = it['kind']['Enum']['members']
            if len(ms) >= 2:
                e = ms[-1]['span']['end']
                yield dict(new=b[:e] + b', ' + ms[0]['name']['name'].encode() + b[e:], line=line_of(b, e), note='duplicate member %s' % ms[0]['name']['name'])

def sites_enum_trailing_comma(ctx):
    b, ast = ctx['b'], ctx['ast']
    for it in ast['items']:
        if 'Enum' in it['kind'] and len(it['kind']['Enum']['members']) >= 2:
            e = it['kind']['Enum']['members'][-1]['span']['end']
            yield dict(new=b[:e] + b',' + b[e:], line=line_of(b, e), note='trailing comma after last enum member')

def pre_insert(ctx, text, note):
    b, m = ctx['b'], ctx['m']
    for x in FEATURE_PRE.finditer(m):
        yield dict(new=b[:x.end()] + b'\n        ' + text + b[x.end():], line=line_of(b, x.end()) + 1, note=note)

def sites_assign_in_precondition(ctx): return pre_insert(ctx, b'definition.mutantAssign = 1;', 'assignment inserted as first precondition statement')
def sites_var_in_precondition(ctx): return pre_insert(ctx, b'var mutantVar = 1;', '`var` declaration inserted as first precondition statement')

def sites_undeclared_var(ctx):
    b, ast = ctx['b'], ctx['ast']; out = []
    for it in ast['items']:
        if 'Function' in it['kind']:
            def f(n, k, p, field):
                if k == 'Ident' and p and ((p[0] == 'Binary') or (p[0] == 'Call' and field == 'args') or (p[0] == 'Return')):
                    out.append(n['span'])
            walk(it['kind']['Function']['sig']['body'], f)
    for sp in out:
        yield dict(new=b[:sp['start']] + b'mutantUndeclaredVar' + b[sp['end']:], line=line_of(b, sp['start']), note='identifier -> mutantUndeclaredVar')

def sites_increment(ctx):
    b, ast = ctx['b'], ctx['ast']; out = []
    def f(n, k, p, field):
        if k == 'Assign':
            a = n['kind']['Assign']
            if a['op'] == 'Add' and a['value']['kind'].get('Number') == 1.0 and 'Ident' in a['target']['kind']:
                out.append((a['target']['span']['start'], a['value']['span']['end'], a['target']['kind']['Ident']))
    walk(ast, f)
    for s, e, nm in out:
        yield dict(new=b[:s] + nm.encode() + b'++' + b[e:], line=line_of(b, s), note='%s += 1 -> %s++' % (nm, nm))

def sites_non_ascii(ctx):
    b, m = ctx['b'], ctx['m']
    for x in re.finditer(rb';[ \t]*\n', m):
        if line_ok_fn(m, x.start()):
            yield dict(new=b[:x.start()+1] + '€'.encode() + b[x.start()+1:], line=line_of(b, x.start()), note='U+20AC after `;`')

def sites_assign_to_const(ctx):
    b, ast = ctx['b'], ctx['ast']; out = []
    for it in ast['items']:
        if 'Function' in it['kind']:
            def f(n, k, p, field):
                if k == 'Const' and b[n['span']['end']-1:n['span']['end']] == b';':
                    c = n['kind']['Const']; nm = c.get('name', {}); nm = nm.get('name') if isinstance(nm, dict) else None
                    if nm: out.append((n['span']['end'], nm))
            walk(it['kind']['Function']['sig']['body'], f)
    for e, nm in out:
        yield dict(new=b[:e] + b'\n    ' + nm.encode() + b' = undefined;' + b[e:], line=line_of(b, e) + 1, note='assignment to const %s' % nm)

def sites_unknown_enum_member(ctx):
    b, m, enums = ctx['b'], ctx['m'], ctx['enums']
    for x in re.finditer(rb'\b([A-Z]\w+)\.([A-Z][A-Z0-9_]+)\b', m):
        en, mem = x.group(1).decode(), x.group(2).decode()
        if en in enums and mem in enums[en]:
            yield dict(new=b[:x.end()] + b'ZZ' + b[x.end():], line=line_of(b, x.start()), note='%s.%s -> %s.%sZZ' % (en, mem, en, mem))

# class: (generator, expected rules, expected min severity, line tolerance (None = anywhere), provenance)
CLASSES = collections.OrderedDict([
 ('delete-semicolon',      (sites_delete_semicolon, {'syntax-error'}, 'error', (0, 3), 'syntax.html (Statement types: ";" ends a statement)')),
 ('unbalanced-brace',      (sites_unbalanced_brace, {'syntax-error'}, 'error', None, 'syntax.html')),
 ('reserved-word',         (sites_reserved_word, {'reserved-word'}, 'error', (0, 1), 'tokens.html (Reserved for future use)')),
 ('misspelled-std-fn',     (sites_misspelled_std, {'unknown-identifier', 'unknown-std-symbol'}, 'error', (0, 0), 'library.html (symbol must exist)')),
 ('wrong-arity',           (sites_wrong_arity, {'call-arity'}, 'error', (0, 3), 'top-level.html (Overload resolution); verified in Onshape: "Cannot call a function that takes N arguments with M"')),
 ('unitless-existing',     (sites_unitless_existing, {'bound-spec-unit'}, 'error', (0, 0), 'library.html#LengthBoundSpec; Onshape: no static marker, runtime "Precondition failed (isLength..)"')),
 ('degree-existing',       (sites_degree_existing, {'bound-spec-unit'}, 'error', (0, 0), 'library.html#LengthBoundSpec; Onshape: runtime failure only')),
 ('unitless-inline',       (sites_unitless_inline, {'bound-spec-unit'}, 'error', (0, 0), 'library.html#LengthBoundSpec; Onshape: runtime failure only')),
 ('degree-inline',         (sites_degree_inline, {'bound-spec-unit'}, 'error', (0, 0), 'library.html#LengthBoundSpec; Onshape: runtime failure only')),
 ('remove-export',         (sites_remove_export, {'feature-not-exported'}, 'warning', (0, 2), 'uispec.html; Onshape case 08: yellow "Nonconforming feature function .. Missing export"')),
 ('remove-precondition',   (sites_remove_precondition, {'feature-missing-precondition'}, 'warning', (0, 3), 'uispec.html; Onshape case 40: feature hidden')),
 ('new-map',               (sites_new_map, {'new-non-box'}, 'warning', (0, 0), 'variables.html (Box: `new` only for box)')),
 ('top-level-var',         (sites_top_level_var, {'top-level-var'}, 'error', (0, 1), 'top-level.html')),
 ('control-bare-throw',    (sites_bare_throw, None, 'warning', (0, 2), 'CONTROL: exceptions.html documents `throw;` as valid, so a flag here is a false positive')),
 ('control-reformat',      (sites_control_reformat, None, 'warning', (0, 2), 'CONTROL: comment/blank-line insertion changes nothing')),
 ('bad-escape-\\q',        (sites_bad_escape, {'undocumented-escape'}, 'warning', (0, 0), 'tokens.html (string escapes)')),
 ('duplicate-enum-member', (sites_dup_enum, {'duplicate-enum-member'}, 'warning', (0, 1), 'top-level.html (Enumeration declarations)')),
 ('enum-trailing-comma',   (sites_enum_trailing_comma, {'enum-trailing-comma', 'syntax-error'}, 'error', (0, 2), 'type-tags.html (Enumerations)')),
 ('assign-in-precondition',(sites_assign_in_precondition, {'predicate-side-effect'}, 'error', (0, 1), 'top-level.html (Predicates); Onshape case 04: RED "Assignment statements are not allowed within predicates or preconditions."')),
 ('var-in-precondition',   (sites_var_in_precondition, {'predicate-declaration'}, 'error', (0, 1), 'top-level.html (Predicates); Onshape case 04: RED "Variable declarations are not allowed..."')),
 ('undeclared-variable',   (sites_undeclared_var, {'unknown-identifier'}, 'error', (0, 0), 'variables.html (Statement blocks)')),
 ('increment-operator',    (sites_increment, {'increment-operator'}, 'error', (0, 0), 'tokens.html (no ++)')),
 ('non-ascii-code',        (sites_non_ascii, {'non-ascii-outside-literal'}, 'error', (0, 1), 'tokens.html')),
 ('assign-to-const',       (sites_assign_to_const, {'assign-to-constant'}, 'error', (0, 1), 'variables.html (Variables and constants)')),
 ('unknown-enum-member',   (sites_unknown_enum_member, {'unknown-enum-member'}, 'error', (0, 0), 'top-level.html (Enumeration declarations)')),
])

# ---------------------------------------------------------------- driver
def key(d): return (d['rule'], d['severity'], d['message'])

def main():
    rnd = random.Random(A.seed)
    os.makedirs(A.out, exist_ok=True)
    files = sorted(os.path.join(dp, f) for dp, _, fn in os.walk(A.base) for f in fn if f.endswith('.fs') and '.git' not in dp
                   and not (A.skip_dir_prefix and os.path.relpath(dp, A.base).startswith(A.skip_dir_prefix)))
    print('base files:', len(files), file=sys.stderr)
    os.makedirs(os.path.join(A.out, 'work-base'), exist_ok=True)
    def base_info(p):
        cp = os.path.join(A.out, 'work-base', os.path.relpath(p, A.base).replace('/', '__'))   # lint an unmodified COPY outside the std dir so std-only exemptions do not apply
        shutil.copyfile(p, cp)
        d, rc = lint(cp)
        return p, d
    with ThreadPoolExecutor(A.jobs) as ex: infos = list(ex.map(base_info, files))
    clean = [(p, d) for p, d in infos if d is not None and not any(x['severity'] == 'error' for x in d)]
    print('base files lint-clean of errors:', len(clean), 'of', len(files), file=sys.stderr)
    arities, enums = build_std_knowledge()
    idx = json.load(open(os.path.join(os.path.dirname(A.bin), '../../crates/fs-analysis/data/std_index.json')))
    stdnames = {e['name'] for m in idx['modules'].values() for e in m if e['kind'] in ('function', 'predicate')}
    # a name is "std" for misspelling only if it is documented AND defined in the std copy
    stdnames &= set(arities)
    allnames = set(arities) | stdnames
    ctxs = {}
    for p, d in clean:
        ast = dump(p)
        if not ast: continue
        b = open(p, 'rb').read(); m = mask(b)
        local = set(re.findall(rb'(?:var|const|function|predicate)\s+([A-Za-z_]\w*)', m)) | set(re.findall(rb'[(,]\s*([A-Za-z_]\w*)\s+is\b', m)) | set(re.findall(rb'\b([A-Za-z_]\w*)\s*(?:=>)', m))
        ctxs[p] = dict(b=b, m=m, ast=ast, base=d, stdnames=stdnames, local={x.decode() for x in local}, arities=arities, enums=enums,
                       allnames=allnames)
    want = [c for c in A.classes.split(',') if c] or list(CLASSES)
    jobs = []
    for cls in want:
        gen, rules, sev, tol, prov = CLASSES[cls]
        cands = []
        for p, ctx in ctxs.items():
            try: s = list(gen(ctx))
            except Exception as e:
                print('generator error', cls, p, e, file=sys.stderr); continue
            rnd.shuffle(s)
            for site in s[:A.per_file]: cands.append((p, site))
        rnd.shuffle(cands)
        sites_total = len(cands)
        for i, (p, site) in enumerate(cands[:A.cap]):
            jobs.append(dict(cls=cls, i=i, path=p, site=site, avail=sites_total))
        print('%-24s candidate files/sites: %d -> using %d' % (cls, sites_total, min(sites_total, A.cap)), file=sys.stderr)
    def run(j):
        gen, rules, sev, tol, prov = CLASSES[j['cls']]
        d = os.path.join(A.out, 'mutants', j['cls'].replace('\\', ''))
        os.makedirs(d, exist_ok=True)
        base_name = os.path.relpath(j['path'], A.base).replace('/', '__')
        mdir = os.path.join(d, '%02d' % j['i']); os.makedirs(mdir, exist_ok=True)
        mp = os.path.join(mdir, base_name)
        open(mp, 'wb').write(j['site']['new'])
        diags, rc = lint(mp)
        res = dict(cls=j['cls'], file=os.path.relpath(j['path'], A.base), mutant=os.path.relpath(mp, A.out), line=j['site']['line'], note=j['site']['note'], rc=rc)
        if diags is None:
            res.update(status='lint-crash-or-unparsable-output'); return res
        base = collections.Counter(key(x) for x in ctxs[j['path']]['base'])
        new = []
        for x in diags:
            k = key(x)
            if base[k] > 0: base[k] -= 1
            else: new.append(x)
        L = j['site']['line']
        def near(x): return tol is None or (L - tol[0] <= x['line'] <= L + tol[1]) or (x['rule'] == 'syntax-error' and tol is not None and L - 1 <= x['line'] <= L + tol[1])
        if rules is None:      # control: must not produce any new warning/error
            bad = [x for x in new if RANK[x['severity']] >= RANK['warning']]
            res.update(new=[dict(rule=x['rule'], severity=x['severity'], line=x['line'], msg=x['message'][:160]) for x in new[:6]], n_new=len(new),
                       detected=bool(bad), rule_hit_anywhere=False, rule_hit_at_line=False, severity_ok=not bad, found_sev=[])
            res['status'] = 'hit' if not bad else 'false-positive'
            return res
        rule_any = [x for x in new if x['rule'] in rules]
        rule_near = [x for x in rule_any if near(x)]
        sev_ok = [x for x in rule_near if RANK[x['severity']] >= RANK[sev]]
        any_err = [x for x in new if x['severity'] == 'error']
        res.update(new=[dict(rule=x['rule'], severity=x['severity'], line=x['line'], msg=x['message'][:160]) for x in new[:6]],
                   n_new=len(new), detected=bool(new), rule_hit_anywhere=bool(rule_any), rule_hit_at_line=bool(rule_near), severity_ok=bool(sev_ok),
                   found_sev=sorted({x['severity'] for x in rule_near}), other_error=bool(any_err) and not rule_near)
        res['status'] = 'hit' if sev_ok else ('low-severity' if rule_near else ('wrong-place' if rule_any else ('other-diag' if new else 'miss')))
        return res
    with ThreadPoolExecutor(A.jobs) as ex: results = list(ex.map(run, jobs))
    json.dump(results, open(os.path.join(A.out, 'results.json'), 'w'), indent=1)
    # summary
    rows = []
    for cls in want:
        rs = [r for r in results if r['cls'] == cls]
        n = len(rs); c = collections.Counter(r['status'] for r in rs)
        rows.append((cls, n, c))
    lines = ['| class | mutants | hit | low-severity | wrong-place | other-diag | miss | crash | recall (rule@line, sev ok) | detected at all |', '|---|---|---|---|---|---|---|---|---|---|']
    for cls, n, c in rows:
        rs = [r for r in results if r['cls'] == cls]
        det = sum(1 for r in rs if r.get('detected'))
        lines.append('| %s | %d | %d | %d | %d | %d | %d | %d | %s | %s |' % (cls, n, c['hit'], c['low-severity'], c['wrong-place'], c['other-diag'], c['miss'], c['lint-crash-or-unparsable-output'],
                     ('%.0f%%' % (100*c['hit']/n)) if n else 'n/a', ('%.0f%%' % (100*det/n)) if n else 'n/a'))
    open(os.path.join(A.out, 'summary.md'), 'w').write('\n'.join(lines) + '\n')
    print('\n'.join(lines))
main()
