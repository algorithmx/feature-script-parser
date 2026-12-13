#!/usr/bin/env python3
"""Compare the first-pass and second-pass Onshape records of each false-clear case.

Both passes committed the case's source to Feature Studio 6, let it compile, created a fresh Part
Studio and inserted the recorded feature. They ran about six hours apart in different Part Studios,
so whatever names the Part Studio (its number) must differ, and whatever describes the defect (the
source, the compile outcome, the notice and its position, the stack rows in the Feature Studio, the
dialog state, the Parts count) must be the same.

Per failing insertion: notice message, line:column, severity, icon class and title, stack rows (rows
naming the Part Studio aside), dialog title, OK disabled, OK class, Parts count, and that pass 2 saw
the message the first pass recorded. Per case: source sha256 (recorded in both passes and computed
from the file on disk), what the REST API read back from the Feature Studio after the commit, and
the static compile records of both passes.

    python3 tools/compare_passes.py

Writes reverification/pass-comparison.json and reverification/pass-comparison.txt.
"""
import datetime
import hashlib
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
EVID = os.path.dirname(HERE)
ROOT = os.path.abspath(os.path.join(EVID, "..", "..", "..", ".."))
CASES = ["A1", "A2", "A3", "A4", "A5", "B2-06", "B2-08", "B2-09", "B2-10"]
FIELDS = ["message", "lineCol", "severity", "iconClass", "iconTitle", "stackRows", "dialogTitle", "okDisabled", "okClass", "parts"]


def load(name):
    with open(os.path.join(EVID, name), encoding="utf-8") as f:
        return json.load(f)


def sha256_of(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def studio_of(rec):
    return rec["partStudio"]["title"].split("| ")[-1]


def failing(rec):
    """Insertions of a record that produced a notice."""
    return [it for it in rec.get("insertions", []) if any(s["notices"] for s in it.get("noticeSets", []))]


def healthy(rec):
    return [it for it in rec.get("insertions", []) if it.get("outcome") == "success"]


def notice_view(it, studio):
    """What a notice set says, with the Part Studio number taken out."""
    out = []
    for s in it["noticeSets"]:
        for n in s["notices"]:
            out.append({
                "element": s["element"].replace(studio, "Part Studio N"),
                "severity": n["severity"],
                "iconClass": n.get("iconClasses"),
                "iconTitle": n.get("iconTitle"),
                "message": n["message"],
                "line": n.get("line"),
                "col": n.get("col"),
                "detail": [d.replace(studio, "Part Studio N") for d in n.get("detail", [])],
            })
    return out


def dialog_view(it):
    return [{"title": d["title"], "okDisabled": d["okDisabled"], "okClass": d["okClass"]} for d in it["dialogs"]]


def ok_click(rec, feature):
    """First pass: the driver clicked OK on the failing dialog. (None when it did not.)"""
    a = rec.get("acceptAttempt")
    if not a or (a.get("feature") and a["feature"] != feature):
        return None
    r = a.get("result") or a.get("accept") or {}
    return {"closed": r.get("closed"), "okDisabledAfter": [d.get("okDisabled") for d in r.get("dialogs", [])]}


def compare_insertion(first, second, it1, it2):
    s1, s2 = studio_of(first), studio_of(second)
    n1, n2 = notice_view(it1, s1), notice_view(it2, s2)
    a, b = n1[0], n2[0]
    d1, d2 = dialog_view(it1), dialog_view(it2)
    ok = ok_click(first, it2["insert"]["name"])
    return {
        "feature": it2["insert"]["name"],
        "pass1": {"partStudio": s1, "date": first["date"], "severity": a["severity"], "iconTitle": a["iconTitle"], "message": a["message"],
                  "line": a["line"], "col": a["col"], "okDisabled": d1[0]["okDisabled"] if d1 else None, "parts": it1["parts"],
                  "okClick": ok, "repeatOf": it1.get("purpose")},
        "pass2": {"partStudio": s2, "date": second["date"], "severity": b["severity"], "iconTitle": b["iconTitle"], "message": b["message"],
                  "line": b["line"], "col": b["col"], "okDisabled": d2[0]["okDisabled"] if d2 else None, "parts": it2["parts"],
                  "expectedMessageSeen": it2.get("expectedMessageSeen"), "outcome": it2.get("outcome"),
                  "stackRows": [d for s in it2["noticeSets"] for n in s["notices"] for d in n.get("detail", [])]},
        "same": {
            "message": [n["message"] for n in n1] == [n["message"] for n in n2],
            "lineCol": [(n["line"], n["col"]) for n in n1] == [(n["line"], n["col"]) for n in n2],
            "severity": [n["severity"] for n in n1] == [n["severity"] for n in n2],
            "iconClass": [n["iconClass"] for n in n1] == [n["iconClass"] for n in n2],
            "iconTitle": [n["iconTitle"] for n in n1] == [n["iconTitle"] for n in n2],
            "stackRows": [n["detail"] for n in n1] == [n["detail"] for n in n2],
            "dialogTitle": [d["title"] for d in d1] == [d["title"] for d in d2],
            "okDisabled": [d["okDisabled"] for d in d1] == [d["okDisabled"] for d in d2],
            "okClass": [d["okClass"] for d in d1] == [d["okClass"] for d in d2],
            "parts": it1["parts"] == it2["parts"],
        },
    }


def compare_case(case):
    first = load("%s-onshape-regeneration.json" % case)
    second = load("%s-pass2-onshape-regeneration.json" % case)
    disk = sha256_of(os.path.join(ROOT, first["file"]))
    st1 = load("%s-onshape-static.json" % case)
    st2 = load("%s-pass2-onshape-static.json" % case)
    st = lambda r: {"completion": r["completion"], "bufEqual": r["bufEqual"], "lines": r["lines"], "sha256": r["sha256"],
                    "featureStudio6Notices": sum(len(s["notices"]) for s in r["sets"] if s["element"] == "Feature Studio 6"),
                    "otherNotices": sum(len(s["notices"]) for s in r["sets"] if s["element"] != "Feature Studio 6")}
    reg_static = lambda r: {"completion": r["static"]["completion"], "bufEqual": r["static"]["bufEqual"], "lines": r["static"]["lines"],
                            "featureStudioNotices": sum(len(s.get("notices", [])) for s in r["static"]["featureStudioNoticeSets"])}
    same = {
        "file": first["file"] == second["file"],
        "sourceSha256": first["sha256"] == second["sha256"] == disk,
        "bytes": first["bytes"] == second["bytes"],
        "committedReadBack": first["committed"]["sha256"] == second["committed"]["sha256"] == disk,
        "headerVersion": first["headerVersion"] == second["headerVersion"],
        "compileInRegenerationRecord": reg_static(first) == reg_static(second),
        "staticRecord": st(st1) == st(st2),
        "staticRecordSettled": st(st1)["completion"] == st(st2)["completion"] == "settled" and st(st1)["bufEqual"] and st(st2)["bufEqual"],
        "compileClean": reg_static(first)["featureStudioNotices"] == reg_static(second)["featureStudioNotices"] == st(st2)["featureStudio6Notices"] == 0,
        "distinctFailingFeatures": sorted({it["insert"]["name"] for it in failing(first)}) == sorted({it["insert"]["name"] for it in failing(second)}),
    }
    insertions = []
    for it2 in failing(second):
        match = [it1 for it1 in failing(first) if it1["insert"]["name"] == it2["insert"]["name"]]
        if match:
            insertions.append(compare_insertion(first, second, match[0], it2))
    same["insertions"] = all(all(i["same"].values()) for i in insertions) and len(insertions) == len(failing(second))
    same["pass2SawExpectedMessage"] = all(i["pass2"]["expectedMessageSeen"] is True and i["pass2"]["outcome"] == "fail" for i in insertions)
    return {
        "case": case, "file": first["file"], "sha256OnDisk": disk, "same": same, "insertions": insertions,
        "pass1": {"date": first["date"], "partStudio": studio_of(first), "sha256": first["sha256"], "bytes": first["bytes"],
                  "committed": first["committed"]["sha256"], "headerVersion": first["headerVersion"], "compile": reg_static(first), "static": st(st1),
                  "failingInsertions": len(failing(first)), "healthy": [(it["insert"]["name"], it["parts"]) for it in healthy(first)]},
        "pass2": {"date": second["date"], "partStudio": studio_of(second), "sha256": second["sha256"], "bytes": second["bytes"],
                  "committed": second["committed"]["sha256"], "headerVersion": second["headerVersion"], "compile": reg_static(second), "static": st(st2),
                  "failingInsertions": len(failing(second)), "healthy": [(it["insert"]["name"], it["parts"]) for it in healthy(second)],
                  "control": (second.get("controlScreenshot") or {}).get("feature")},
    }


def yn(b):
    return "yes" if b else "NO"


def short(h):
    return h[:16]


def when(iso):
    return iso.replace("T", " ").replace("+00:00", "Z")


def notice_line(p):
    line = "%s, %r %s" % (p["severity"], p["iconTitle"], p["message"])
    if p["line"] is not None:
        line += " at %d:%d" % (p["line"], p["col"])
    line += "; OK %s; %s" % ("disabled" if p["okDisabled"] else "ENABLED", ", ".join(p["parts"]) or "no Parts count")
    if p.get("okClick"):
        line += "; OK clicked, dialog %s" % ("closed" if p["okClick"]["closed"] else "stayed open")
    elif "okClick" in p:
        line += "; OK not clicked in pass 1"
    if "expectedMessageSeen" in p:
        line += "; expected message seen: %s; outcome %s" % (yn(p["expectedMessageSeen"] is True), p["outcome"])
    return line


def text_report(res):
    o = ["First pass against second pass: the Onshape records of each case", "generated %s" % res["date"], "",
         "Pass 1 = the records committed with the bundle (<case>-onshape-*.json); pass 2 = the notice-visible rerun",
         "(<case>-pass2-onshape-*.json), about six hours later in a fresh Part Studio.", ""]
    for c in res["cases"].values():
        a, b = c["pass1"], c["pass2"]
        o.append("%s  %s" % (c["case"], c["file"]))
        compile_text = lambda k: "%s, buffer equal %s, %d lines, %d Feature Studio notice(s)" % (
            k["completion"], yn(k["bufEqual"]), k["lines"], k["featureStudioNotices"])
        static_text = lambda k: "%s, buffer equal %s, %d lines, %d Feature Studio 6 / %d other notice(s)" % (
            k["completion"], yn(k["bufEqual"]), k["lines"], k["featureStudio6Notices"], k["otherNotices"])
        rows = [
            ("source sha256, recorded", short(a["sha256"]), short(b["sha256"]), c["same"]["sourceSha256"]),
            ("source sha256, file on disk", short(c["sha256OnDisk"]), short(c["sha256OnDisk"]), c["same"]["sourceSha256"]),
            ("Feature Studio 6 read back after the commit", short(a["committed"]), short(b["committed"]), c["same"]["committedReadBack"]),
            ("bytes", str(a["bytes"]), str(b["bytes"]), c["same"]["bytes"]),
            ("header version", str(a["headerVersion"]), str(b["headerVersion"]), c["same"]["headerVersion"]),
            ("compile while committing", compile_text(a["compile"]), compile_text(b["compile"]), c["same"]["compileInRegenerationRecord"]),
            ("static record", static_text(a["static"]), static_text(b["static"]), c["same"]["staticRecord"]),
        ]
        for name, x, y, same in rows:
            if len(x) <= 34 and len(y) <= 34:
                o.append("  %-44s %-34s %-34s %s" % (name + ":", x, y, "same" if same else "DIFFERENT"))
            else:
                o.append("  %s" % (name + ":"))
                o.append("      pass 1: %s" % x)
                o.append("      pass 2: %s%s" % (y, "" if same else "   DIFFERENT"))
        o.append("  %-44s %-34s %-34s %s" % ("Part Studio:", a["partStudio"], b["partStudio"], "differs by design"))
        o.append("  %-44s %-34s %-34s" % ("record taken:", when(a["date"]), when(b["date"])))
        o.append("  failing insertions: %d in pass 1 (%d feature(s)), %d in pass 2" % (
            a["failingInsertions"], len({i["feature"] for i in c["insertions"]}), b["failingInsertions"]))
        for i in c["insertions"]:
            o.append("  %s" % i["feature"])
            o.append("    pass 1 (%s): %s" % (i["pass1"]["partStudio"], notice_line(i["pass1"])))
            o.append("    pass 2 (%s): %s" % (i["pass2"]["partStudio"], notice_line(i["pass2"])))
            o.append("    stack read in pass 2: " + " > ".join(i["pass2"]["stackRows"]))
            o.append("    same: " + "; ".join("%s %s" % (f, yn(i["same"][f])) for f in FIELDS))
        if a["healthy"]:
            o.append("  healthy probes of pass 1 (accepted, not repeated in pass 2): " + "; ".join("%s -> %s" % (n, ", ".join(p)) for n, p in a["healthy"]))
        if b.get("control"):
            o.append("  pass 2 control: healthy feature %r photographed with OK enabled" % b["control"])
        o.append("  case verdict: %s" % ("all compared fields are the same in both passes" if all(c["same"].values()) else "DIFFERENCES, see above"))
        o.append("")
    n = sum(len(c["insertions"]) for c in res["cases"].values())
    good = sum(1 for c in res["cases"].values() if all(c["same"].values()))
    o.append("Summary: %d cases, %d failing insertions; every compared field is the same in both passes for %d of %d cases; pass 2 saw the "
             "expected message for %d of %d insertions." % (len(res["cases"]), n, good, len(res["cases"]),
                                                           sum(1 for c in res["cases"].values() for i in c["insertions"] if i["pass2"]["expectedMessageSeen"] is True), n))
    return "\n".join(o) + "\n"


def main():
    res = {"date": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
           "method": "field by field comparison of <case>-onshape-regeneration.json with <case>-pass2-onshape-regeneration.json and of the two static records; "
                     "stack rows and element names are compared with the Part Studio number replaced (each pass used its own Part Studio); "
                     "the source sha256 is also computed from the file on disk",
           "cases": {}}
    for case in CASES:
        res["cases"][case] = compare_case(case)
    with open(os.path.join(EVID, "pass-comparison.json"), "w", encoding="utf-8") as f:
        json.dump(res, f, indent=1, ensure_ascii=False)
        f.write("\n")
    with open(os.path.join(EVID, "pass-comparison.txt"), "w", encoding="utf-8") as f:
        f.write(text_report(res))
    print(text_report(res), end="")


if __name__ == "__main__":
    main()
