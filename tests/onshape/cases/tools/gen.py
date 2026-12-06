#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Regenerates ../NN-slug.fs, ../MANIFEST.md, ../results-template.csv. Does not touch the linter."""
import os, re, sys, json, subprocess, csv
sys.path.insert(0, os.path.dirname(__file__))
import cases_a, cases_b, cases_c
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)
LINTER = os.path.dirname(os.path.dirname(os.path.dirname(OUT)))  # repo root (tests/onshape/cases/tools)
FSCRIPT = os.environ.get("FSCRIPT_BIN", LINTER + "/target/release/fscript")
STD = os.environ.get("FS_STD_DIR", os.path.join(os.path.dirname(LINTER), "onshape-std-library-mirror"))
LIVE = "3132"
HDR = 'FeatureScript VERSION;\nimport(path : "onshape/std/common.fs", version : "VERSION.0");\n'

OLD = {  # slug -> number used inside hand-written labels / feature names
 "switch-expression":"01","predicate-var-assign-for":"04","annotation-local-variable":"05","precondition-condition-forms":"06",
 "uihint-forms":"07","feature-type-name":"08","local-shadows-outer":"09","optional-definition-fields":"10",
 "undocumented-annotation-keys":"11","typecheck-monitor":"12","precedence-arith-concat":"14","precedence-logic-is-as":"15",
 "precedence-unary-minus-pow":"16","escapes-documented":"17","escape-backslash":"18","escapes-undocumented":"19",
 "bare-throw-caught":"20","bare-throw-uncaught":"21","safe-index-spacing":"27","namespaced-import":"34",
 "duplicate-declarations":"35","scope-redeclare-usebefore":"36","statement-rules":"39","call-arity-and-types":"40",
 "return-types":"41","enum-members":"42","bound-unitless-length":"43","bound-wrong-dimension":"44",
 "bound-range-shape-integer":"45","bound-wrong-spec-for-predicate":"46","feature-annotation-typos":"47",
 "feature-parameter-forms":"48","feature-shape":"49","ui-annotation-values":"50","names-and-types":"51"}

def renum(obj, old, new):
    pat = re.compile(r'(ZZ|\bc|\bC|\bNS|\bStd|\bP|PROBE |")%s(?!\d)' % old)
    if isinstance(obj, str):
        return pat.sub(lambda m: m.group(1) + new, obj)
    if isinstance(obj, list):
        return [renum(x, old, new) for x in obj]
    if isinstance(obj, tuple):
        return tuple(renum(x, old, new) for x in obj)
    if isinstance(obj, dict):
        return {k: renum(v, old, new) for k, v in obj.items()}
    return obj

cases = cases_a.CASES
for i, c in enumerate(cases, 1):
    c["n"] = "%02d" % i
    if c["slug"] in OLD and OLD[c["slug"]] != c["n"]:
        for k in list(c.keys()):
            if k not in ("n", "slug"):
                c[k] = renum(c[k], OLD[c["slug"]], c["n"])
        if c.get("rt"):
            lab = re.compile(r"^%s(?!\d)" % OLD[c["slug"]])
            c["rt"] = [(lab.sub(c["n"], row[0]),) + tuple(row[1:]) for row in c["rt"]]
    c["file"] = "%s-%s.fs" % (c["n"], c["slug"])

def pass_body(fname):
    src = open(os.path.join(LINTER, "tests/fixtures/pass", fname), encoding="utf-8").read().splitlines()
    out = []
    started = False
    for ln in src:
        if not started:
            if ln.startswith("FeatureScript") or ln.startswith("import(path"):
                continue
            if ln.startswith("//"):
                continue
            if ln.strip() == "":
                continue
            started = True
        out.append(ln)
    body = "\n".join(out)
    body = re.sub(r'version : "\d+\.0"', 'version : "VERSION.0"', body)
    return "\n" + body + "\n"

def build(c):
    hdr = c.get("fixed_header", HDR)
    note = ["", "// ===== CASE %s  %s  (group %s, mode %s) =====" % (c["n"], c["slug"], c["group"], c["mode"]),
            "// QUESTION: " + c["q"].replace("\n", " "),
            "// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.",
            "// See MANIFEST.md case %s for what to observe." % c["n"]]
    body = pass_body(c["passfile"]) if "passfile" in c else c.get("code", "")
    text = hdr + "\n".join(note) + "\n" + body.rstrip("\n") + "\n"
    if text.count("probeCtx(") == 1:   # only its own definition: drop the unused helper
        text = re.sub(r"function probeCtx\(.*?\n}\n\n?", "", text, flags=re.S)
    if text.count("probe(") == 1 and "function probe(" in text:
        text = re.sub(r"// ---- test harness.*?\n}\n\n?", "", text, flags=re.S)
    return text

for c in cases:
    text = build(c)
    c["text"] = text
    lines = text.split("\n")
    tl = {}
    for i, ln in enumerate(lines, 1):
        m = ln.find("// [")
        if m >= 0:
            for t in re.findall(r"\[([A-Z])\]", ln[m:]):
                tl.setdefault(t, i)
    c["taglines"] = tl
    with open(os.path.join(OUT, c["file"]), "w", encoding="utf-8") as f:
        f.write(text)

# apply_version.sh
av = os.path.join(OUT, "apply_version.sh")
open(av, "w").write('''#!/usr/bin/env bash
# Usage: ./apply_version.sh 3132
# Writes copies of every NN-*.fs with the literal VERSION replaced by the given Onshape
# FeatureScript version into ./ready/ (header `FeatureScript N;` and `version : "N.0"`).
set -euo pipefail
[ $# -eq 1 ] && [[ "$1" =~ ^[0-9]+$ ]] || { echo "usage: $0 <integer version, e.g. 3132>" >&2; exit 2; }
cd "$(dirname "$0")"
mkdir -p ready
rm -f ready/*.fs
for f in [0-9][0-9]-*.fs; do
  sed "s/VERSION/$1/g" "$f" > "ready/$f"
done
echo "wrote $(ls ready/*.fs | wc -l) files to $(pwd)/ready (version $1)"
''')
os.chmod(av, 0o755)
subprocess.run([av, LIVE], check=True)

# ---- linter predictions on ready/
ready = [os.path.join(OUT, "ready", c["file"]) for c in cases]
r = subprocess.run([FSCRIPT, "lint", "--format", "json"] + ready, capture_output=True, text=True)
data = json.loads(r.stdout)
byfile = {}
for d in data["diagnostics"]:
    byfile.setdefault(os.path.basename(d["file"]), []).append(d)
SKIP = {"unused-private-symbol"}
def short(d):
    return "%s(%s)" % (d["rule"], {"error": "E", "warning": "W", "info": "I"}.get(d["severity"], d["severity"]))
for c in cases:
    diags = [d for d in byfile.get(c["file"], []) if d["rule"] not in SKIP]
    inv = {}
    for t, ln in c["taglines"].items():
        inv.setdefault(ln, []).append(t)
    per_tag = {}
    other = []
    for d in diags:
        ln = d["line"]
        if ln in inv:
            for t in inv[ln]:
                per_tag.setdefault(t, []).append(short(d))
        else:
            other.append("L%d %s" % (ln, short(d)))
    c["lint_tag"] = per_tag
    c["lint_other"] = other
    c["lint_total"] = len(diags)
    parts = ["[%s] %s" % (t, ", ".join(v)) for t, v in sorted(per_tag.items())]
    c["lint_summary"] = "; ".join(parts + other[:6]) + (" ..." if len(other) > 6 else "") if (parts or other) else "no diagnostics"

# ---- linter evaluation of probes (the interpreter's idea of the value)
def lint_eval(expr):
    try:
        p = subprocess.run([FSCRIPT, "eval", "--std", STD, " " + expr], capture_output=True, text=True, timeout=60)
        out = (p.stdout.strip() or p.stderr.strip()).splitlines()
        return (out[0] if out else "")[:90]
    except Exception as e:
        return "eval failed: %s" % e
for c in cases:
    if "probes" in c:
        c["probes"] = [(l, e, lin, alt, lint_eval(e)) for (l, e, lin, alt) in c["probes"]]

# ---- manifest
def esc(s):
    return str(s).replace("|", "\\|").replace("\n", " ")
M = []
M.append("# Onshape Feature Studio verification cases\n")
M.append("Purpose: confirm or refute the FeatureScript linter's doc-derived / unverified rules against the real Onshape compiler. %d cases. Live Onshape FeatureScript version: **%s** (the linter's doc index and std mirror are v2960)." % (len(cases), LIVE))
M.append("")
M.append("Files: `NN-slug.fs` (placeholder `VERSION`), `ready/NN-slug.fs` (VERSION=%s, paste these), `apply_version.sh N`, `results-template.csv`, `tools/` (generator; not needed to run the cases)." % LIVE)
M.append("")
M.append("## How to run (read once)\n")
M.append("""Setup (once): in a scratch document create one **Feature Studio** (call it `FS`) and one **Part Studio** (call it `PS`). Nothing else.

**Step 1: static check (every case).** In `FS` select all, delete, paste the whole content of `ready/NN-slug.fs`. Wait ~3 s for analysis. Onshape analysis (docs: debugging-in-feature-studios) shows parse errors and semantic/precondition warnings inline, and needs no commit. Hover every marker. Record for EVERY marker: line number, colour/severity (red error / yellow warning / other), and the exact message text. Record "none" if there are no markers. Lines carry `// [A]`-style tags; the detail section of each case maps tag -> line number -> what the linter predicts. Record untagged markers too.

**Step 2: run (only cases whose mode is R or M).** Commit the Feature Studio (execution only happens on committed code). Switch to `PS`, delete features left from the previous case, and add each feature listed under "Part Studio features" (they are all named `ZZ<case number>...`; look for them in the custom-feature list). If a feature is missing from the list, record that. Open the notices pane and copy every line starting with `PROBE` verbatim, plus any error/warning/info notice text and each feature's status colour. If the feature dialog is visible, note the parameter labels/defaults when the case asks. If a new feature does not appear or shows stale behaviour, update the Part Studio to the latest committed version of `FS`.

**Mode M** = additionally click "Monitor <Part Studio>" in the Feature Studio toolbar (or in the notices pane) after step 2 and record any typecheck warnings (docs: typechecks only run in monitored Part Studios).

**Mode S** = static only (no Step 2). **Header variants** (cases whose file does not start with the normal header) must replace the whole text, as stated in the file.

**If the editor blocks commit or Part Studio features cannot run because of an error in the file:** record that as `BLOCKED` in the verdict and continue; do not edit the case.

**Verdict values** (column `verdict` in `results-template.csv`): `CONFIRMS` (Onshape agrees with the linter prediction for the tagged lines/probes), `CONTRADICTS` (Onshape disagrees: say which tag/probe in `observed_messages`), `MIXED` (some tags agree, some do not: list them), `INCONCLUSIVE`, `BLOCKED`. Fill `observed_compile_errors` as `L12 error "text"; L15 warning "text"` (or `none`), `observed_messages` with notice texts and feature-list/dialog observations, `observed_console` with the verbatim PROBE lines.

If a parse error appears to hide markers on later lines (several cases contain deliberately invalid syntax, e.g. 21, 22, 23), say so in `observed_messages`; do not edit the file.

Do NOT correct the case files, even if they look wrong to you; report instead.
""")
from collections import Counter
cnt = Counter(c["mode"] for c in cases)
M.append("Case counts: %d total; mode S (static only) %d, R (static + run) %d, M (static + run + Monitor) %d." % (len(cases), cnt["S"], cnt["R"], cnt["M"]))
M.append("")

M.append("## Summary table\n")
M.append("| case file | mode | question | what to observe | linter's current prediction (run on ready/ file; ignores unused-private-symbol) | doc citation | version gap 2960 -> %s |" % LIVE)
M.append("|---|---|---|---|---|---|---|")
for c in cases:
    if c["mode"] == "S":
        mode = "S"
    else:
        mode = c["mode"]
    pred = c["lint_summary"]
    if "probes" in c or c.get("rt"):
        pred += " | probe values: see detail"
    vs = c.get("vs", "none")
    M.append("| `%s` | %s | %s | %s | %s | %s | %s |" % (c["file"], mode, esc(c["q"]), esc(c["observe"]), esc(pred), esc(c["doc"]), esc(vs)))
M.append("")
M.append("Mode: S = static markers only; R = static + commit + run features in the Part Studio and read notices; M = R + Monitor.\n")

M.append("## Version gap: cases whose outcome could differ because of 2960 -> %s\n" % LIVE)
M.append("The linter's documentation index and std-library mirror are v2960; Onshape is at %s. Pure language/syntax cases are version-independent. Flagged below: cases that depend on std-library signatures, definition-map fields, enum members, UIHint/bound-spec typechecks or documented key sets. If one of these disagrees with the linter, check the Onshape release notes / current FsDoc for that symbol before treating it as a linter bug.\n" % LIVE)
for c in cases:
    if c.get("vs", "none").startswith(("VERSION", "Std", "std", "Documented", "UIHint", "Language feature")):
        M.append("* `%s`: %s" % (c["file"], c["vs"]))
M.append("")

M.append("## Case details\n")
for c in cases:
    M.append("### %s  `%s`" % (c["n"], c["file"]))
    M.append("")
    M.append("* **Question:** %s" % c["q"])
    M.append("* **Mode:** %s    **Group:** %s    **Doc:** %s" % (c["mode"], c["group"], c["doc"]))
    M.append("* **Observe:** %s" % c["observe"])
    if c.get("features"):
        M.append("* **Part Studio features (Step 2):** " + "; ".join("`%s`" % f for f in c["features"]))
    if c.get("variant"):
        M.append("* **HEADER VARIANT:** replace the entire Feature Studio text with this file; line 1 is intentionally not the normal header.")
    M.append("")
    if c["taglines"]:
        M.append("| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |")
        M.append("|---|---|---|---|")
        for t in sorted(c["taglines"]):
            ln = c["taglines"][t]
            lt = ", ".join(c["lint_tag"].get(t, [])) or "no diagnostic"
            M.append("| [%s] | %d | %s | %s |" % (t, ln, esc(lt), esc(c.get("tags", {}).get(t, ""))))
        M.append("")
    if c["lint_other"]:
        M.append("Linter diagnostics on untagged lines: " + "; ".join(c["lint_other"]) + "\n")
    if "probes" in c:
        M.append("| console label | expression | linter interpreter value | expected if linter's precedence/semantics are right | alternative interpretation (what Onshape would show instead) |")
        M.append("|---|---|---|---|---|")
        for (l, e, lin, alt, ev) in c["probes"]:
            M.append("| `PROBE %s` | `%s` | %s | %s | %s |" % (l, esc(e).replace("`", "'"), esc(ev), esc(lin), esc(alt)))
        M.append("")
    elif c.get("rt"):
        M.append("| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |")
        M.append("|---|---|---|")
        for row in c["rt"]:
            l, a = row[0], row[1]
            b = row[2] if len(row) > 2 else ""
            M.append("| `%s` | %s | %s |" % (l, esc(a), esc(b)))
        M.append("")
M.append("## Items NOT turned into a case\n")
M.append(open(os.path.join(HERE, "not_testable.md")).read())
open(os.path.join(OUT, "MANIFEST.md"), "w", encoding="utf-8").write("\n".join(M) + "\n")

with open(os.path.join(OUT, "results-template.csv"), "w", newline="", encoding="utf-8") as f:
    w = csv.writer(f)
    w.writerow(["case", "observed_compile_errors", "observed_messages", "observed_console", "verdict"])
    for c in cases:
        w.writerow([c["file"][:-3], "", "", "", ""])
print("cases:", len(cases))
