#!/usr/bin/env python3
"""Compare what was read off the pictures (visual-readings.json) with the records, and the report's
verbatim notice blocks with the live records. Read-only; standard library only.

    python3 -I examples/orca/false-clears/reverification/tools/compare_visual.py

Three checks, each printed with one line per item; the exit status is 1 when a check fails.

1. readings against records: every notice typed from a screenshot must equal, character for
   character, the notice stored next to that screenshot (`text` of the notice: message, the
   position of every row, the row texts).
2. the report against the live records: every notice the report quotes in its ```text blocks
   (ONSHAPE_FALSE_CLEARS.md section 3, cases A1-A5 and B2) must equal a live notice of pass 1 and
   one of pass 2: same message, and the quoted rows must occur in the live stack in the same
   order and with the same line:column. Studio numbers are replaced before the comparison (the
   original session used Feature Studio 5 and Part Studios 17-21, the re-verification Feature
   Studio 6 and fresh Part Studios). The B2 block's `<feature>` placeholder matches any feature
   name. Rows of temporary probe features are reported, not counted. Live rows that the quoted
   notice leaves out are listed.
3. the third live pass against the second (A5, B1): same notice texts.
"""
import glob
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
EVID = os.path.dirname(HERE)
REPORT = os.path.join(os.path.dirname(EVID), "ONSHAPE_FALSE_CLEARS.md")

norm = lambda s: re.sub(r"\s+", " ", s).strip()
studios = lambda s: re.sub(r"(Feature Studio|Part Studio) \d+", r"\1 #", norm(s))
ICON = {"error": "red cross", "warning": "orange warning triangle", "info": "info"}
DETAIL = r"(onshape/std/|Feature Studio \d+ \(|Part Studio \d+ \()"


def load(name):
    with open(os.path.join(EVID, name), encoding="utf-8") as f:
        return json.load(f)


def notices_of(record):
    """Every notice of a regeneration record, wherever it is stored."""
    for key in ("insertions", "noticeScreenshots"):
        for item in record.get(key, []) or []:
            for s in item.get("noticeSets", []) or []:
                for n in s.get("notices", []) or []:
                    yield s.get("element"), n
    for s in record.get("noticeSets", []) or []:
        for n in s.get("notices", []) or []:
            yield s.get("element"), n


def check(ok, what):
    print("  %s %s" % ("OK      " if ok else "MISMATCH", what))
    return 0 if ok else 1


def part1(readings):
    print("1. readings against the records")
    bad = 0
    for shot, r in readings.items():
        if shot.startswith("_"):
            continue
        if shot.startswith("B1"):
            rec = load(re.sub(r"-static\.png$", "-onshape-static.json", shot))
            live = [n for s in rec["sets"] if s["element"] == r["set"] for n in s["notices"]]
            bad += check(len(live) == len(r["notices"]), "%s: %d notices in the set %s" % (shot, len(live), r["set"]))
            for n, m in zip(live, r["notices"]):
                bad += check(ICON[n["severity"]] == m["icon"], "%s: icon %s" % (shot, m["message"]))
                bad += check(norm(n["text"]) == norm(m["message"] + " " + " ".join(m["rows"])),
                             "%s: %s\n           picture: %s\n           record: %s" % (shot, m["message"], m["message"] + " " + " ".join(m["rows"]), n["text"]))
            continue
        rec_name = re.sub(r"-notice(-\d+)?\.png$", "", shot) + "-onshape-regeneration.json"
        rec = load(rec_name)
        k = int(m.group(1)) - 1 if (m := re.search(r"-notice-(\d+)\.png$", shot)) else 0
        if "-pass3-" in shot:
            live = [n["text"] for _, n in notices_of(rec)]
            element = rec["partStudio"]["title"].split("| ")[-1]
        else:
            live = [n["text"] for s in rec["noticeScreenshots"][k]["noticeSets"] for n in s["notices"]]
            element = rec["noticeScreenshots"][k]["element"]
        mine = " ".join(r["lines"])
        bad += check(len(live) == 1 and norm(live[0]) == norm(mine),
                     "%s: %d notice; picture == %s\n           picture: %s\n           record: %s" % (shot, len(live), rec_name, mine, live[0] if live else None))
        bad += check(r["set"] == element, "%s: set title %s" % (shot, r["set"]))
    return bad


def report_notices():
    """case -> [[message, [(position or None, row)]], ...]: the notices of the ```text blocks of section 3."""
    text = open(REPORT, encoding="utf-8").read()
    sec = text[text.index("\n## 3. "):text.index("\n## 4. ")]
    out, case, block, fence = {}, None, [], False
    for line in sec.splitlines() + ["```"]:
        if h := re.match(r"### (A\d|B\d)", line):
            case, fence, block = h.group(1), False, []
            out.setdefault(case, [])
        elif case is not None:
            body = line.strip()
            if body.startswith("```"):
                if fence and any(re.match(DETAIL, b) for b in block):  # a linter-output block has no stack row
                    out[case] += parse_block(block)
                fence, block = body == "```text", []
            elif fence:
                block.append(body)
    return out


def parse_block(block):
    """The notices of one ```text block: a message line, then its rows, until a blank line."""
    out, current = [], None
    for body in block:
        if not body:
            current = None
        elif current is None:
            current = [norm(body), []]
            out.append(current)
        elif m := re.match(r"(\d+:\d+) (.+)$", body):
            current[1].append((m.group(1), studios(m.group(2))))
        else:
            current[1].append((None, studios(body)))
    return out


def live_notices(case):
    """pass -> [[message, [(position or None, row)]], ...] of the live stacks that name the scratch studio."""
    out = {}
    for path in sorted(glob.glob(os.path.join(EVID, case + "*-onshape-regeneration.json"))):
        name = os.path.basename(path)
        key = "pass" + m.group(1) if (m := re.search(r"-pass(\d)-onshape-regeneration", name)) else "pass1"
        for _, n in notices_of(load(name)):
            if not any(d.startswith("Feature Studio 6 (") for d in n["detail"]):
                continue
            pos = ["%s:%s" % (n["line"], n["col"])] + re.findall(r"(?<![\w.])(\d+:\d+) (?=[\w@])", n["text"])[1:]
            rows = [(p, studios(d)) for p, d in zip(pos, n["detail"])]
            out.setdefault(key, []).append([norm(n["message"]), rows + [(None, studios(d)) for d in n["detail"][len(pos):]]])
    return out


def fits(quoted, live):
    """A quoted row (position or None, text) and a live row: same text, and the position where one is quoted."""
    p, d = quoted
    head, _, tail = d.partition("<feature>")
    return (p is None or p == live[0]) and (d == live[1] or "<feature>" in d and live[1].startswith(head) and live[1].endswith(tail))


def quoted_in(quoted, live):
    """The quoted rows occur in the live stack in that order (a subsequence, so a row the report leaves out does not break it)."""
    rows = iter(live)
    return all(any(fits(q, x) for x in rows) for q in quoted)


def part2():
    print("2. the report's verbatim notices against the live records (studio numbers replaced)")
    bad, n_checked = 0, 0
    for case, quoted in report_notices().items():
        if case == "B1":
            continue  # the report quotes the lost original's position (250:7) in prose; see part 3
        live = live_notices(case)
        for message, rows in quoted:
            if any("orcaTrapProbe" in d or "Trap Probe" in d for _, d in rows):
                print("  probe   %s: %s (temporary probe feature of the original session; not expected live)" % (case, message))
                continue
            n_checked += 1
            seen = sorted(p for p, v in live.items() if any(m == message and quoted_in(rows, r) for m, r in v))
            bad += check({"pass1", "pass2"} <= set(seen), "%s: %s, %d rows; equal live notice in: %s" % (case, message, len(rows), ", ".join(seen) or "no pass"))
        left = sorted({x for v in live.values() for m, r in v if any(m == qm for qm, _ in quoted) for x in r
                       if not any(fits(q, x) for qm, qr in quoted if qm == m for q in qr)}, key=lambda x: (x[1], x[0] or ""))
        for x in left:
            print("  live %s row the quoted notices do not include: %s %s" % (case, x[0], x[1]))
    print("  %d quoted notices checked" % n_checked)
    return bad


def part3():
    print("3. third live pass against the second")
    bad = 0
    a = [n["text"] for _, n in notices_of(load("A5-pass3-onshape-regeneration.json"))]
    b = [n["text"] for _, n in notices_of(load("A5-pass2-onshape-regeneration.json")) if any(d.startswith("Feature Studio 6 (") for d in n["detail"])]
    bad += check(len(a) == 1 and a[0] in b, "A5: pass-3 notice text equals the pass-2 text (same Part Studio 42)\n           %s" % (a[0] if a else None))
    s3 = [norm(n["text"]) for s in load("B1-pass3-onshape-static.json")["sets"] if s["element"] == "Feature Studio 6" for n in s["notices"]]
    s1 = [norm(n["text"]) for s in load("B1-onshape-static.json")["sets"] if s["element"] == "Feature Studio 6" for n in s["notices"]]
    bad += check(s3 == s1 and len(s3) == 3, "B1: the three notices of pass 3 equal those of pass 1\n           %s" % s3)
    quoted = "Duplicate top level symbol name 'LENGTH_BOUNDS'"
    bad += check(all(any(n["message"] == quoted for n in s["notices"]) for rec in (load("B1-onshape-static.json"), load("B1-pass3-onshape-static.json"))
                     for s in rec["sets"] if s["element"] == "Feature Studio 6"),
                 "B1: the message the report quotes, %s, is the live message in both records" % quoted)
    return bad


def main():
    readings = load("visual-readings.json")
    bad = part1(readings) + part2() + part3()
    print("MISMATCHES: %d" % bad)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
