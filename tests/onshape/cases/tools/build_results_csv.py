#!/usr/bin/env python3
"""Build ../results.csv: one row per case and tagged marker (plus untagged Onshape markers
and probe rows), from the MANIFEST tag tables, the Onshape 3132 observations transcribed
from results/batch*.md, and the linter's current output on ready/NN-*.fs (std mode).

Columns: case, marker, line, predicted (linter before calibration, from MANIFEST),
observed_compile_errors, observed_severity, observed_messages, observed_console, verdict
(Onshape vs the prediction: CONFIRMS / MIXED / CONTRADICTS / INCONCLUSIVE / BLOCKED /
UNVERIFIED), linter_now (after calibration).
"""
import csv, json, os, re, subprocess, pathlib, collections
HERE = pathlib.Path(__file__).resolve().parent.parent
# The repository root: this tool lives in <root>/tests/onshape/cases/tools.
ROOT = HERE.parent.parent.parent
LINTER = pathlib.Path(os.environ.get("FSCRIPT_BIN") or (ROOT / "target/release/fscript"))
STD = pathlib.Path(os.environ.get("FS_STD_DIR") or (ROOT / "onshape-std-library-mirror"))

# (case, marker) -> (observed_severity, observed message(s), console, verdict)
# severity: error = red marker, warning = yellow, info = Onshape info, none = no marker.
N = ("none", "", "")
OBS = {
 ("01","A"): ("none","no marker","PROBE 01.green => 2; 01.nomatch => undefined","CONTRADICTS"),
 ("01","B"): ("none","no marker","PROBE 01.stmt => took GREEN; ran","CONTRADICTS"),
 ("01","C"): ("none","no marker","","CONTRADICTS"),
 ("02","A"): ("error",'L9 "Invalid version in import: onshape/std/geometry.fs@✨"',"","CONTRADICTS"),
 ("03","A"): ("error",'L1:15 "Character \'✨\' (\\u2728) is not a valid token (only US-ASCII allowed outside comments and strings)"; L1:16 "missing NUMBER at \';\'"; L2:1 "Cannot import a module with FeatureScript version: 3132 from module with older version 0"',"","MIXED"),
 ("04","A"): ("error",'L11:5 "Variable declarations are not allowed within predicates or preconditions."',"Part Studio failed to regenerate","MIXED"),
 ("04","B"): ("error",'L17:5 "Assignment statements are not allowed within predicates or preconditions."',"","MIXED"),
 ("04","C"): ("none","no marker on the C-style for","","CONTRADICTS"),
 ("04","D"): ("none","no marker (documented-allowed for-in)","","CONFIRMS"),
 ("05","A"): ("none","no marker; both labels work","","CONTRADICTS"),
 ("05","B"): ("none","no marker","","CONFIRMS"),
 ("06","A"): ("none","no marker","","CONFIRMS"),
 ("06","B"): ("warning",'L27:13 "No matching predicate declaration for flagIsOn"; L15:14 "Nonconforming feature function \'c06\': precondition analysis failed"',"","MIXED"),
 ("06","C"): ("none","no marker on `!= undefined`","","CONTRADICTS"),
 ("07","A"): ("none","no marker (string UIHint)","","CONFIRMS"),
 ("07","B"): ("none","no marker (array of strings)","","CONFIRMS"),
 ("07","C"): ("none","no marker","","CONFIRMS"),
 ("07","D"): ("warning",'L23:9 "definition.flip4: Can not convert OPPOSITE_DIRECTON to UIHint"; L10:14 "precondition analysis failed"',"feature hidden","CONFIRMS"),
 ("08","untagged"): ("none","no marker for the unknown feature annotation key (L15)","","CONTRADICTS"),
 ("08","A"): ("warning",'L9:7 "Unused declaration: c08None" (no Feature Type Name / export marker)',"","MIXED"),
 ("08","B"): ("none","no marker for a missing Feature Type Name","","CONTRADICTS"),
 ("08","C"): ("none","no marker","","CONFIRMS"),
 ("08","D"): ("warning",'L23:7 "Unused declaration: c08NotExp"; "Nonconforming feature function \'c08NotExp\': Missing export"',"","CONFIRMS"),
 ("09","A"): ("none","no marker","PROBE 09.viaShadow => 7","CONFIRMS"),
 ("09","B"): ("none","no marker","PROBE 09.nestedShadow => 2","CONFIRMS"),
 ("09","C"): ("warning",'L28:13 "Variable w not found."',"PROBE 09.selfRef => THROWS (\"Variable w not found.\")","CONFIRMS"),
 ("10","untagged"): ("none","no static markers on the six missing-definition-field lines","getAttributes.noName => []; getAttributes.noEntities => THROWS; setAttribute.noName => THROWS (CANNOT_RESOLVE_ENTITIES); setAttribute.noNameNoAttr => THROWS; precondition text \"definition.name is string || definition.attribute != undefined\"","MIXED"),
 ("11","A"): ("none","no marker for \"Column Name\"","","CONTRADICTS"),
 ("11","B"): ("none","no marker for \"AdditionalBoxSelectFilter\"","","CONTRADICTS"),
 ("11","C"): ("warning",'L19:61 "definition.items: Array parameter with MaxNumberOfPicks must have a driven query"; L20:9 "definition.items: Array parameter requires annotation field \\"Item name\\""; L21:26 "definition.items: Array parameter not defined before loop"; L10:14 "precondition analysis failed"',"Part B blocked (ZZ11 not offered)","CONTRADICTS"),
 ("11","D"): ("none","no marker for \"Deprecated\"","","CONTRADICTS"),
 ("11","E"): ("none","no marker for \"Bogus Key\"","","CONTRADICTS"),
 ("11","F"): ("none","no marker for \"Bogus Feature Key\"","","CONTRADICTS"),
 ("12","A"): ("none","no marker","PROBE 12.tagged reached; 12.is => true (even for {n:3} as C12Even); Monitor showed nothing","INCONCLUSIVE"),
 ("12","B"): ("none","no marker","PROBE 12.good.is => true","INCONCLUSIVE"),
 ("13","probes"): ("none","no markers","P13.00 2, .01 14, .02 18, .03 16, .04 512, .05 3, .06 2, .07 6, .08 2, .09 a3, .10 3a, .11 x6, .12 afalse, .13-.15 true, .16 2 meter","MIXED"),
 ("14","untagged"): ("warning",'L41:50 and L42:54 "Non-boolean operand" (linter predicted only L42)',"","MIXED"),
 ("14","probes"): ("none","","P14.01 true, .02 true, .03 false, .04-.08 true, .09-.11 1, .12 THROWS (\"Operand for logical operator was not a boolean.\"), .13 1, .14 THROWS (\"First operand of logical or conditional operator must be boolean, value is number\"), .15 1","MIXED"),
 ("15","probes"): ("none","","P15.01 4, .02 -4, .03 4, .04 THROWS (\"Invalid number (NaN)\"), .05 0.5, .06 4, .07 1, .08 -3","MIXED"),
 ("16","probes"): ("none","all accepted","\\t \\n \\b\\f\\r \\u0041 \\\" \\' behave as documented","CONFIRMS"),
 ("17","A"): ("none","no marker","PROBE 17.len => 3; 17.value => a\\b","CONFIRMS"),
 ("18","A"): ("error",'L31:50 `String \'"a\\qb"\' (\\u0022) is not a valid token`',"Part B blocked","CONTRADICTS"),
 ("18","B"): ("error",'L32:53 `String \'"a\\0b"\' (\\u0022) is not a valid token`',"","CONTRADICTS"),
 ("18","C"): ("error",'L33:54 `String \'"a\\/b"\' (\\u0022) is not a valid token`',"","CONTRADICTS"),
 ("18","D"): ("none","no marker (cross-quote escape)","","CONTRADICTS"),
 ("18","E"): ("none","no marker (cross-quote escapes)","","CONTRADICTS"),
 ("19","A"): ("error",'L17:13 "Expected expression after throw"',"","CONTRADICTS"),
 ("19","B"): ("error",'L36:26 "Expected expression after throw"',"","CONTRADICTS"),
 ("20","A"): ("error",'L14:9 "Expected expression after throw"',"","CONTRADICTS"),
 ("20","B"): ("none",'`throw "custom message";` accepted',"","CONFIRMS"),
 ("21","A"): ("error","\"mismatched input 'X' expecting ID\" (reserved word as identifier)","","CONFIRMS"),
 ("21","B"): ("error","\"mismatched input 'X' expecting ID\"","","CONFIRMS"),
 ("21","C"): ("error","\"mismatched input 'X' expecting ID\"","","CONFIRMS"),
 ("21","D"): ("error","\"mismatched input 'X' expecting ID\"","","CONFIRMS"),
 ("21","E"): ("error","\"mismatched input 'X' expecting ID\"","","CONFIRMS"),
 ("21","F"): ("error","red for m.case (reserved word as member)","","MIXED"),
 ("21","G"): ("error","red: inf as identifier","","CONFIRMS"),
 ("21","H"): ("error","red: typeconvert as identifier","","CONFIRMS"),
 ("21","I"): ("error","red: `silent` treated as keyword (\"mismatched input 'silent' expecting ID\")","","CONTRADICTS"),
 ("21","J"): ("error","\"Character 'é' (\\u00e9) is not a valid token (only US-ASCII allowed outside comments and strings)\"","","CONFIRMS"),
 ("21","K"): N[:2]+("","CONFIRMS"),
 ("21","L"): N[:2]+("","CONFIRMS"),
 ("21","M"): ("none","`y++` has no marker","","CONTRADICTS"),
 ("21","N"): ("error","L22:28 \"extraneous input '2' expecting SEMI\" (`2--2`; no increment marker)","","MIXED"),
 ("21","O"): N[:2]+("","CONFIRMS"),
 ("22","A"): ("none","accepted silently (typed var without initializer)","","CONTRADICTS"),
 ("22","B"): ("none","accepted silently (const without initializer)","","CONTRADICTS"),
 ("22","C"): ("error","L11:35 \"no viable alternative at input '(m).x ='\"","","CONFIRMS"),
 ("22","D"): N[:2]+("","CONFIRMS"),
 ("22","E"): ("error","L13:29 \"mismatched input 'map' expecting 'box'\"","","MIXED"),
 ("22","F"): N[:2]+("","CONFIRMS"),
 ("22","G"): ("error","L15:26 \"mismatched input '->' expecting SEMI\"","","CONFIRMS"),
 ("22","H"): N[:2]+("","CONFIRMS"),
 ("22","I"): ("none","accepted silently (enum trailing comma)","","CONTRADICTS"),
 ("22","J"): ("none","accepted silently (`;` after enum)","","CONTRADICTS"),
 ("22","K"): N[:2]+("","CONFIRMS"),
 ("23","A"): ("none","`c ? [0] : 1` OK","PROBE 23.spaced","CONFIRMS"),
 ("23","B"): ("error","L26:41 \"mismatched input ':' expecting {...}\" (token list includes '++','--','switch','?.','?[','::','in','try')","","CONFIRMS"),
 ("24","A"): ("error","L7:1 \"Missing FeatureScript version\"","","CONTRADICTS"),
 ("25","A"): ("error","L9:40 \"mismatched input ')' expecting {'import', ID}\"","","CONFIRMS"),
 ("25","B"): ("warning","L10:1 \"Module not found for import: (path : \\\"onshape/std/nosuchmodule.fs\\\", version : \\\"3132.0\\\")\"","","CONFIRMS"),
 ("25","C"): ("error","L11:1 \"Invalid version in import: onshape/std/units.fs@\"","","CONTRADICTS"),
 ("25","D"): ("error","L12:1 \"extraneous input 'var' expecting {<EOF>, 'annotation', 'export', 'import', 'enum', 'type', 'function', 'predicate', 'operator', 'typeconvert', 'const', TOP_SEMI, ID}\"","","CONFIRMS"),
 ("25","E"): ("none","no marker (top-level box constant)","","CONTRADICTS"),
 ("25","F"): N[:2]+("","CONFIRMS"),
 ("26","A"): ("none","no marker","NS::inch and NS::qNothing work","CONFIRMS"),
 ("26","B"): ("none","no marker (export import)","","CONFIRMS"),
 ("27","A"): ("none","no marker (duplicate top-level const)","","CONTRADICTS"),
 ("27","B"): ("error","L11:19 \"Duplicate enumeration A\"","","MIXED"),
 ("27","C"): ("none","no marker (identical-signature functions)","","CONTRADICTS"),
 ("27","D"): N[:2]+("","CONFIRMS"),
 ("28","A"): ("warning","L9:28 \"Variable a already declared in this scope.\"","PROBE 28.redeclare THROWS","CONFIRMS"),
 ("28","B"): ("warning","L10:25 \"Variable b not found.\"","PROBE 28.useBefore THROWS","CONFIRMS"),
 ("28","C"): ("warning","L11:30 \"Cannot assign to constant c.\"","PROBE 28.assignConst THROWS","MIXED"),
 ("28","D"): ("info","L12:1 \"Variable unused set but not used\"","PROBE 28.unused 0","MIXED"),
 ("28","E"): ("warning","L13:24 \"Variable undefinedThing36 not found.\"","PROBE 28.unknownIdent THROWS","MIXED"),
 ("28","F"): ("none","no marker (unreachable code)","PROBE 28.unreachable 1","CONTRADICTS"),
 ("29","A"): ("none","no marker","","CONTRADICTS"),
 ("29","B"): ("none","no marker","","CONTRADICTS"),
 ("29","C"): ("none","no marker","","CONTRADICTS"),
 ("29","D"): ("error","L27:16 \"mismatched input '==' expecting {'+', '-', '*', '/', '%', '^', '<'}\"","","CONFIRMS"),
 ("29","E"): N[:2]+("","CONFIRMS"),
 ("29","F"): N[:2]+("","CONFIRMS"),
 ("29","G"): ("none","no marker","","CONTRADICTS"),
 ("29","H"): ("none","no marker","","CONTRADICTS"),
 ("29","I"): ("error","L46:23 \"mismatched input ';' expecting {'[', 'typecheck'}\"","","MIXED"),
 ("30","A"): ("none","no marker","","CONFIRMS"),
 ("30","B"): ("none","no marker","","CONTRADICTS"),
 ("30","C"): ("error","L11:41 \"no viable alternative at input 'i)'\"","","CONFIRMS"),
 ("30","D"): ("none","no marker","","CONTRADICTS"),
 ("30","E"): ("none","no marker","","CONTRADICTS"),
 ("30","F"): ("error","L14:38 \"mismatched input '=' ...\" + L14:69 extraneous 'return'","","MIXED"),
 ("31","A"): ("warning","L34:65 \"Function twoArgs with 1 argument(s) not found\"","","MIXED"),
 ("31","B"): ("none","no static marker (opExtrude with 2 args)","runtime \"Cannot call a function that takes 3 arguments with 2\"","MIXED"),
 ("31","C"): ("warning","L36:74 \"Function qEverything with 4 argument(s) not found\"","","MIXED"),
 ("31","D"): ("none","no static marker","runtime \"Call typed(string) does not match typed(number)\"","MIXED"),
 ("32","A"): ("none","no static marker","runtime \"Return value should be number, was string\"","MIXED"),
 ("32","B"): ("none","no static marker","runtime \"Function with a return type returned undefined.\"","MIXED"),
 ("32","C"): ("none","no static marker","runtime \"Return value should be string, was number\"","MIXED"),
 ("32","D"): ("none","no static marker","runtime \"Return value should be Vector, was map\"","MIXED"),
 ("32","E"): N[:2]+("","CONFIRMS"),
 ("32","F"): N[:2]+("","CONFIRMS"),
 ("33","A"): ("warning","L34:51 \"Invalid enum access\"","PROBE 33.user.BLUE THROWS","MIXED"),
 ("33","B"): ("warning","L35:60 \"Invalid enum access\"","PROBE 33.EntityType.SURFACE THROWS","MIXED"),
 ("33","C"): ("warning","L36:51 `Type error: value \"PURPLE\" cannot be enum C33Color`","\"PURPLE\" as THROWS; \"RED\" as => RED","MIXED"),
 ("34","A"): ("warning","L13:38 \"Nonconforming precondition: unknown units in spec:\"","ZZ34a not offered (hidden)","MIXED"),
 ("34","B"): ("none","no marker (meter control)","","CONFIRMS"),
 ("35","A"): ("none","no static marker","runtime \"Precondition failed (isLength(definition.value, {(degree) : [0, 5, 90]} as LengthBoundSpec))\"","MIXED"),
 ("35","B"): ("none","no static marker","runtime \"Precondition failed\" (isAngle with meter)","MIXED"),
 ("35","C"): ("none","no static marker","runtime \"Precondition failed\" (isInteger with 2.5 default)","MIXED"),
 ("35","D"): ("none","no marker (degree in AngleBoundSpec control)","","CONFIRMS"),
 ("36","A"): ("warning","\"definition.value: Max should not be less than the default\" + \"precondition analysis failed\"","","MIXED"),
 ("36","B"): ("none","const bound spec with a bad range accepted as a value","","CONTRADICTS"),
 ("36","C"): ("warning","\"definition.value: Expected a range\" / \"definition.value: Only a unit or (unitless) allowed as a bounds map key\"","","MIXED"),
 ("36","D"): ("none","const bound spec with a short range accepted as a value","","CONTRADICTS"),
 ("36","E"): ("none","no static marker","runtime precondition failed (integer default 2.5)","MIXED"),
 ("36","F"): N[:2]+("","CONFIRMS"),
 ("37","A"): ("none","no static marker","runtime \"Call isLength(ValueWithUnits (map), AngleBoundSpec (map)) does not match isLength(<any>, LengthBoundSpec)\"","MIXED"),
 ("37","B"): ("none","no static marker","runtime \"Call isInteger(... LengthBoundSpec (map)) does not match isInteger(<any>, IntegerBoundSpec)\"","MIXED"),
 ("37","C"): ("warning","L35:9 \"Expected two arguments to function, the parameter id and the bounds\" + \"precondition analysis failed\"","feature hidden","MIXED"),
 ("38","untagged"): ("none","no marker for the unknown feature annotation key (L24)","","CONTRADICTS"),
 ("38","A"): ("none","no marker for the unknown key","feature hidden","MIXED"),
 ("38","B"): ("warning","\"Nonconforming feature function 'ZZ38 typos': Editing logic function missingFn not found as a symbol\"","feature hidden","MIXED"),
 ("38","C"): ("none","no marker (MaxNumberOfPicks \"2\")","","CONTRADICTS"),
 ("38","D"): ("warning","\"definition.edges: Invalid filter expression string\"; \"definition.edges: Invalid filter\"","","CONFIRMS"),
 ("38","E"): ("none","no marker for the unknown parameter annotation key","","CONTRADICTS"),
 ("38","F"): ("none","no marker for a missing Feature Type Name","","CONTRADICTS"),
 ("39","A"): ("warning","\"definition.flag: Boolean parameter has non-boolean default\" + \"precondition analysis failed\"","feature hidden","CONFIRMS"),
 ("39","B"): ("warning","\"definition.choice: Enum used as parameter type must be exported\" (also at the enum declaration L9:1)","feature hidden","MIXED"),
 ("39","C"): ("none","no marker (duplicate parameter)","","CONTRADICTS"),
 ("39","D"): ("warning","\"Condition must refer to existing parameter.\"","","CONFIRMS"),
 ("39","E"): ("none","no marker (string default)","","CONTRADICTS"),
 ("39","F"): ("none","no marker","","CONTRADICTS"),
 ("39","G"): ("none","no marker","","CONFIRMS"),
 ("40","A"): ("warning","L10:7 \"Unused declaration: c40a\"; \"Nonconforming feature function 'c40a': Missing export\"","ZZ40a not offered","CONFIRMS"),
 ("40","B"): ("warning","L15:35 \"Nonconforming feature function 'c40b': must have three arguments: context, id, definition\"","ZZ40b not offered","CONFIRMS"),
 ("40","C"): ("warning","L20:35 \"Nonconforming feature function 'c40c': Missing precondition\"","ZZ40c not offered","CONFIRMS"),
 ("41","A"): ("none","no marker for a non-string \"Name\"","","CONTRADICTS"),
 ("41","B"): ("warning","L14:57 \"definition.t: Lookup table expression is not an identifier\" (one marker; linter predicted two); L9:14 \"precondition analysis failed\"","","MIXED"),
 ("41","C"): ("warning","L16:9 \"definition.t: No matching predicate declaration for println\"","","MIXED"),
 ("42","A"): ("none","masked by the parse error at L14","Part B blocked","UNVERIFIED"),
 ("42","B"): ("none","masked by the parse error at L14","","UNVERIFIED"),
 ("42","C"): ("none","masked by the parse error at L14","","UNVERIFIED"),
 ("42","D"): ("error","L14:38 \"mismatched input ';' expecting '('\" (`@internalThing;`)","","CONTRADICTS"),
 ("43","file"): ("none","no markers; feature offered; dialog Slot path / Part to cut / Width 25 mm","runtime @evOwnerSketchPlane CANNOT_RESOLVE_PLANE with no geometry (expected)","CONFIRMS"),
 ("44","file"): ("none","no markers","","CONFIRMS"),
 ("45","file"): ("warning","L47:9 \"Variable element not found or is not a variable.\" (`for (element in y)` in predicate canBeUsed)","","CONTRADICTS"),
}

def manifest_tags():
    """Tag tables from the MANIFEST case details: `| [A] | 13 | prediction |` rows."""
    out = collections.OrderedDict()
    case = None
    for line in (HERE / "MANIFEST.md").read_text().splitlines():
        m = re.match(r"### (\d\d)\s+`([^`]+)`", line)
        if m:
            case = m.group(1); out[case] = {"file": m.group(2), "tags": [], "untagged": ""}
            continue
        if case is None:
            continue
        m = re.match(r"\|\s*\[([A-Z])\]\s*\|\s*(\d+)\s*\|\s*(.*?)\s*\|", line)
        if m:
            out[case]["tags"].append((m.group(1), int(m.group(2)), m.group(3)))
        m = re.search(r"untagged lines:\s*(.*)", line)
        if m and not out[case]["untagged"]:
            out[case]["untagged"] = m.group(1)
    return out

def lint_now():
    files = sorted((HERE / "ready").glob("*.fs"))
    r = subprocess.run([str(LINTER), "lint", "--format", "json", "--std", str(STD)] + [str(f) for f in files], capture_output=True, text=True)
    by = collections.defaultdict(list)
    for d in json.loads(r.stdout)["diagnostics"]:
        case = pathlib.Path(d["file"]).name[:2]
        by[(case, d["line"])].append(f'{d["rule"]}({d["severity"][0].upper()})')
    return by

def main():
    tags = manifest_tags()
    now = lint_now()
    rows = []
    for case, info in tags.items():
        slug = info["file"][:-3]
        keys = [k for k in OBS if k[0] == case]
        tagmap = {t: (ln, pred) for t, ln, pred in info["tags"]}
        for (c, mk) in keys:
            sev, msg, console, verdict = OBS[(c, mk)]
            ln, pred = tagmap.get(mk, ("", ""))
            if mk == "untagged":
                pred = info["untagged"] or "(untagged linter finding)"
            elif mk in ("probes", "file"):
                pred = "probe values (MANIFEST detail)" if mk == "probes" else "no diagnostics (pass fixture)"
            if ln != "":
                nowv = "; ".join(now.get((case, ln), [])) or "none"
            elif mk == "untagged":
                lines = sorted({int(x) for x in re.findall(r"L(\d+)", pred)})
                nowv = "; ".join(f"L{l} " + ("/".join(now.get((case, l), [])) or "none") for l in lines)
            elif mk == "file":
                nowv = "; ".join(sorted({x for (cc, _), v in now.items() if cc == case for x in v})) or "none"
            else:
                nowv = ""
            compile_col = "none" if sev == "none" else f"{sev}: {msg}"
            rows.append([slug, mk, ln, pred, compile_col, sev, msg, console, verdict, nowv])
        missing = [t for t in tagmap if (case, t) not in OBS]
        assert not missing, (case, missing)
    with open(HERE / "results.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["case", "marker", "line", "predicted", "observed_compile_errors", "observed_severity", "observed_messages", "observed_console", "verdict", "linter_now"])
        w.writerows(rows)
    print(len(rows), "rows;", collections.Counter(r[8] for r in rows))

main()
