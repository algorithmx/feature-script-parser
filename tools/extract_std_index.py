#!/usr/bin/env python3
"""Extract the documented Standard Library symbol index from the OFFICIAL Onshape
library documentation page https://cad.onshape.com/FsDoc/library.html.

This is the only data source for the std-library schema used by fs-analysis
(signatures, arities, enum members, documented constant types, typecheck
predicates, and definition-map fields of operations/functions).

Usage:
  curl -sL https://cad.onshape.com/FsDoc/library.html -o library.html
  python3 tools/extract_std_index.py library.html > crates/fs-analysis/data/std_index.json

  With a clone of https://github.com/javawizard/onshape-std-library-mirror as a
  second argument, the index also records what the library's source tells: its
  modules, and what each one re-exports. That part alone can be written into an
  existing index, or checked against it (tools/gate.sh does):
  python3 tools/extract_std_index.py --reexports <std-mirror-dir> <std_index.json> [--check]
"""
import datetime
import html
import json
import os
import re
import sys


def source_facts(mirror_dir, documented_callables=()):
    """What the library's source tells that its documentation does not: every module of the
    source, what each one re-exports (the modules of its `export import`s; a plain `import`
    inside a module is not re-exported to whoever imports the module), and which documented
    functions and predicates the library in fact exports as constants (`callable_values`: the
    operations it holds in one, `fCuboid` and its kin, the feature definitions). A function of
    a module overloads an imported function; beside a constant it is a duplicate (checks 54c,
    54d)."""
    modules, reexports, constants = [], {}, set()
    for name in sorted(os.listdir(mirror_dir)):
        path = os.path.join(mirror_dir, name)
        if not name.endswith(".fs") or not os.path.isfile(path):
            continue
        with open(path, encoding="utf-8") as handle:
            source = handle.read()
        modules.append(name)
        targets = re.findall(r'^[ \t]*export import\(\s*path\s*:\s*"onshape/std/([^"/]+)"', source, re.M)
        if targets:
            reexports[name] = sorted(set(targets))
        constants.update(re.findall(r'^[ \t]*export const ([A-Za-z_]\w*)(?: is [^=\n]+)? =', source, re.M))
    return {
        "reexports": reexports,
        "source_modules": modules,
        "callable_values": sorted(constants.intersection(documented_callables)),
    }


if len(sys.argv) > 1 and sys.argv[1] == "--reexports":
    # The documented symbols come from the page and these from the source:
    # this rewrites (or checks) the three keys and leaves the rest as it is.
    mirror_dir, index_path = sys.argv[2], sys.argv[3]
    check = "--check" in sys.argv[4:]
    with open(index_path, encoding="utf-8") as handle:
        original = handle.read()
    index = json.loads(original)
    if json.dumps(index, indent=0, sort_keys=False) != original:
        sys.exit("extract_std_index.py: %s is not in this tool's format; regenerate it" % index_path)
    documented_callables = {
        s["name"] for syms in index["modules"].values() for s in syms if s["kind"] in ("function", "predicate")
    }
    found = source_facts(mirror_dir, documented_callables)
    differing = sorted(key for key, value in found.items() if index.get(key) != value)
    if check and differing:
        sys.exit(
            "extract_std_index.py: %s of %s differ from %s (%s)\n"
            "run: python3 tools/extract_std_index.py --reexports <std-mirror-dir> %s"
            % (", ".join(differing), index_path, mirror_dir, "set, or not recorded" if any(key not in index for key in differing) else "see the mirror", index_path)
        )
    if check:
        print(
            "ok: `reexports` (%d modules), `source_modules` (%d) and `callable_values` (%d) as in the mirror"
            % (len(found["reexports"]), len(found["source_modules"]), len(found["callable_values"]))
        )
    else:
        index.update(found)
        with open(index_path, "w", encoding="utf-8") as handle:
            json.dump(index, handle, indent=0, sort_keys=False)
        print(
            "wrote `reexports` of %d modules, `source_modules` (%d) and `callable_values` (%d) into %s"
            % (len(found["reexports"]), len(found["source_modules"]), len(found["callable_values"]), index_path)
        )
    sys.exit(0)

def parse_condition(raw):
    """'Required if `endBound` is `BLIND` or `UP_TO_VERTEX`.' ->
    {"text": ..., "all": [{"field": "endBound", "negated": False, "values": ["BLIND", "UP_TO_VERTEX"]}]}
    ("all" is omitted when the sentence is not of the simple
    `field` is [not] `V1`, `V2` or `V3` [and ...] form)."""
    first = re.split(r'</p>', raw, maxsplit=1)[0]
    marked = re.sub(r'<code>(.*?)</code>', lambda m: '`' + re.sub(r'<[^>]+>', '', m.group(1)) + '`', first, flags=re.S)
    t = html.unescape(re.sub(r'<[^>]+>', '', marked)).strip()
    t = re.sub(r'\s+', ' ', t)
    out = {"text": t}
    m = re.match(r'(?i)required if (.*?)\.?\s*$', t)
    if not m:
        return out
    clauses = []
    for part in re.split(r'\s+and\s+', m.group(1)):
        cm = re.match(r'^`(\w+)` is (not )?(.*)$', part.strip())
        if not cm:
            return out
        rest = cm.group(3).strip()
        vals = re.findall(r'`([^`]+)`|\b(true|false)\b', rest)
        vals = [a or b for a, b in vals]
        leftover = re.sub(r'`[^`]+`|\btrue\b|\bfalse\b|,|\bor\b|\s', '', rest)
        if not vals or leftover:
            return out
        clauses.append({"field": cm.group(1), "negated": bool(cm.group(2)), "values": vals})
    out["all"] = clauses
    return out

def text(x):
    return html.unescape(re.sub(r'<[^>]+>', '', x)).replace('\xa0', ' ').strip()


def normalize_containers(fields):
    for field in fields:
        children = field.get("fields", [])
        normalize_containers(children)
        # An unmarked map group is a container for conditionally used fields,
        # not an independently required value. Explicit annotations win.
        if children and field["type"] == "map" and field["requirement"] == "required":
            field["requirement"] = "optional"


with open(sys.argv[1], encoding="utf-8") as handle:
    src = handle.read()
files = re.split(r'<div class="fs-file">', src)[1:]
modules = {}
for f in files:
    m = re.search(r'<h2 id="module-([^"]+)"', f)
    if not m:
        continue
    mod = m.group(1)
    syms = []
    parts = re.split(r'<p class="node-signature" id="', f)[1:]
    for p in parts:
        anchor = p[:p.find('"')]
        name = re.search(r'fs-symbol-name">(.*?)</span>', p, re.S)
        if not name:
            continue
        sig_end = p.find('</p>')
        sig = p[:sig_end]
        body = p[sig_end:]
        desc = re.search(r'fs-symbol-descriptor">([^<]*)<', sig)
        args = re.search(r'fs-function-arguments">(.*?)</span>\s*(?=<span|$)', sig, re.S)
        ret = re.search(r'fs-function-return">(.*?)</span>\s*(?=<span|$)', sig, re.S)
        kind = desc.group(1) if desc else ("function" if args else "unknown")
        nm = text(name.group(1))
        if nm == '' or nm.startswith('operator'):
            kind = "operator"
        entry = {"name": nm, "kind": kind, "anchor": anchor}
        if args:
            a = text(args.group(1))
            if a.startswith('(') and a.endswith(')'):
                a = a[1:-1]
            params = []
            for piece in [x.strip() for x in a.split(',')] if a.strip() else []:
                mm = re.match(r'^([A-Za-z_][A-Za-z0-9_]*)(?:\s+is\s+([A-Za-z_][A-Za-z0-9_]*))?$', piece)
                if mm:
                    params.append({"name": mm.group(1), "type": mm.group(2)})
                else:
                    params.append({"name": piece, "type": None})
            entry["params"] = params
        if ret:
            r = text(ret.group(1)).replace('returns', '').strip()
            entry["returns"] = r
        content = re.search(r'<div class="fs-doc-content">(.*?)(?=<p class="node-signature"|$)', body, re.S)
        content = content.group(1) if content else ''
        first_p = re.search(r'<p>(.*?)</p>', content, re.S)
        d = text(first_p.group(1)) if first_p else ''
        if d:
            entry["summary"] = d[:300]
        tc = re.match(r'Typecheck for ([A-Za-z_][A-Za-z0-9_]*)', d)
        if tc:
            entry["typecheck_for"] = tc.group(1)
        if kind == "const" and first_p:
            dt = re.match(r'\s*An?\s*<code>([A-Za-z_][A-Za-z0-9_]*)</code>', first_p.group(1))
            if dt:
                entry["doc_type"] = dt.group(1)
        if kind == "enum":
            entry["members"] = re.findall(r'<td class="fs-name-column"><code>([A-Za-z_][A-Za-z0-9_]*)</code>', content)
        # Parameter table: top-level rows name a parameter. Each nested <ul>
        # in a subfield name cell is one level of map nesting.
        fields = {}
        current = None
        stack = []
        for row in re.finditer(r'<tr class="(top-level|subfield)">(.*?)</tr>', content, re.S):
            cls, cells = row.group(1), row.group(2)
            ncol = re.search(r'fs-name-column">(.*?)</td>', cells, re.S)
            tcol = re.search(r'fs-type-column">(.*?)</td>', cells, re.S)
            dcol = re.search(r'fs-description-column">(.*?)</td>', cells, re.S)
            nm2 = text(ncol.group(1)) if ncol else ''
            if cls == 'top-level':
                current = nm2
                stack = []
                continue
            if current is None or not re.match(r'^[A-Za-z_][A-Za-z0-9_]*$', nm2):
                continue
            dtext = dcol.group(1) if dcol else ''
            req = "required"
            cond = None
            first_i = re.match(r'\s*<p><i>(.*?)</i></p>', dtext, re.S)
            # The requirement note is usually an italic first paragraph; a few rows
            # write "Optional." as plain text at the start of the description.
            note = text(first_i.group(1)) if first_i else text(dtext).strip()
            low = note.lower()
            if low.startswith('optional'):
                req = "optional"
            elif low.startswith('required if'):
                req = "conditional"
                cond = parse_condition(first_i.group(1) if first_i else dtext)
            elif low.startswith('deprecated'):
                req = "deprecated"
            elif first_i:
                req = "annotated"
            field = {
                "name": nm2,
                "type": text(tcol.group(1)) if tcol else None,
                "requirement": req,
            }
            if cond is not None:
                field["condition"] = cond
            depth = ncol.group(1).count("<ul>") if ncol else 0
            if depth == 0:
                continue
            while len(stack) >= depth:
                stack.pop()
            if depth == 1:
                fields.setdefault(current, []).append(field)
            elif stack:
                stack[-1].setdefault("fields", []).append(field)
            else:
                # Preserve a malformed/deep row rather than silently losing it.
                fields.setdefault(current, []).append(field)
            stack.append(field)
        for parameter_fields in fields.values():
            normalize_containers(parameter_fields)
        if fields and kind != "enum":
            entry["fields"] = fields
        syms.append(entry)
    modules[mod] = syms

index = {
    "source": "https://cad.onshape.com/FsDoc/library.html",
    "fetched": datetime.date.today().isoformat(),
    "note": "Extracted by tools/extract_std_index.py from the official page; overloads appear once per signature.",
    "modules": modules,
}
if len(sys.argv) > 2:
    index.update(source_facts(sys.argv[2]))
json.dump(index, sys.stdout, indent=0, sort_keys=False)
