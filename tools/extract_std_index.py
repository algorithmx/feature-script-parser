#!/usr/bin/env python3
"""Extract the documented Standard Library symbol index from the OFFICIAL Onshape
library documentation page https://cad.onshape.com/FsDoc/library.html.

This is the only data source for the std-library schema used by fs-analysis
(signatures, arities, enum members, documented constant types, typecheck
predicates, and definition-map fields of operations/functions).

Usage:
  curl -sL https://cad.onshape.com/FsDoc/library.html -o library.html
  python3 tools/extract_std_index.py library.html > crates/fs-analysis/data/std_index.json
"""
import html, json, re, sys, datetime

def text(x):
    return html.unescape(re.sub(r'<[^>]+>', '', x)).replace('\xa0', ' ').strip()

src = open(sys.argv[1], encoding="utf-8").read()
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
        # Parameter table: top-level rows name a parameter, "subfield" rows are
        # documented fields of the preceding map parameter.
        fields = {}
        current = None
        for row in re.finditer(r'<tr class="(top-level|subfield)">(.*?)</tr>', content, re.S):
            cls, cells = row.group(1), row.group(2)
            ncol = re.search(r'fs-name-column">(.*?)</td>', cells, re.S)
            tcol = re.search(r'fs-type-column">(.*?)</td>', cells, re.S)
            dcol = re.search(r'fs-description-column">(.*?)</td>', cells, re.S)
            nm2 = text(ncol.group(1)) if ncol else ''
            if cls == 'top-level':
                current = nm2
                continue
            if current is None or not re.match(r'^[A-Za-z_][A-Za-z0-9_]*$', nm2):
                continue
            dtext = dcol.group(1) if dcol else ''
            req = "required"
            first_i = re.match(r'\s*<p><i>(.*?)</i></p>', dtext, re.S)
            if first_i:
                t = text(first_i.group(1))
                if t.lower().startswith('optional'):
                    req = "optional"
                elif t.lower().startswith('required if'):
                    req = "conditional"
                elif t.lower().startswith('deprecated'):
                    req = "deprecated"
                else:
                    req = "annotated"
            fields.setdefault(current, []).append({
                "name": nm2,
                "type": text(tcol.group(1)) if tcol else None,
                "requirement": req,
            })
        if fields and kind != "enum":
            entry["fields"] = fields
        syms.append(entry)
    modules[mod] = syms

json.dump({
    "source": "https://cad.onshape.com/FsDoc/library.html",
    "fetched": datetime.date.today().isoformat(),
    "note": "Extracted by tools/extract_std_index.py from the official page; overloads appear once per signature.",
    "modules": modules,
}, sys.stdout, indent=0, sort_keys=False)
