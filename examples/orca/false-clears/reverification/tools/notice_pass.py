#!/usr/bin/env python3
"""Second capture pass: regeneration screenshots with the notice on screen.

Why a second pass. The first-pass regeneration screenshots (`screenshots/<case>-regeneration*.png`)
show the failing feature dialog and `Parts (0)`, but not the notice text: the FeatureScript notices
panel is a scrollable list sorted by element name, and the fresh Part Studios of the first pass
(25-33) are below its visible part. This pass repeats every regeneration case under the record key
`<case>-pass2` (the first-pass records are not touched), scrolls the notices panel to the case's
Part Studio before each screenshot, and stores the DOM state read at the same moment next to the
screenshot path (`noticeScreenshots` in `<case>-pass2-onshape-regeneration.json`).

Per case: scratch Feature Studio <- file, compile, Commit (committed bytes must hash to the file);
one fresh Part Studio; each recorded failing feature inserted through Search tools until an
instance of the scratch studio fails; notice-visible screenshot; Cancel. A3 additionally opens one
healthy feature and screenshots its dialog before cancelling it (enabled OK button, for
comparison with the disabled one). `tools/compare_passes.py` then compares the two passes.

Run inside the browser-use CLI (helpers come from onshape_helpers.py), one case per invocation:

    browser-use <<'PY'
    T = "/home/dabajabaza/Documents/Workspace/feature-script-parser/examples/orca/false-clears/reverification/tools/"
    exec(open(T + "onshape_helpers.py").read())
    exec(open(T + "notice_pass.py").read())
    print(json.dumps(run_case("B2-06"), indent=1))
    PY

The stages of a case are separate functions (commit_and_ps, fail_shot, cancel_last, control_shot,
final) and can be called one per invocation when a step needs inspecting in between.

Writes only inside the verification document (tools/onshape/session.json): the scratch Feature
Studio FS6 and one fresh Part Studio per case.
"""
import json
import time

PASS2 = "pass2"

BUNDLE = REPO + "/examples/orca/false-clears/"

# case -> (source relative to the bundle, [(feature name, expected notice message)], control feature or None)
SPEC = {
    "B2-06": ("reverification/reconstructed/B2-06-example-06-bolted-flange.fs",
              [("Bolted Flange", "@opBoolean: CANNOT_RESOLVE_ENTITIES")], None),
    "B2-08": ("reverification/reconstructed/B2-08-example-08-p-clip.fs",
              [("P-Clip Hose Clamp Band", "@opBoolean: CANNOT_RESOLVE_ENTITIES")], None),
    "B2-09": ("reverification/reconstructed/B2-09-example-09-lofted-gusset.fs",
              [("Lofted Gusseted Bracket", "@opBoolean: CANNOT_RESOLVE_ENTITIES")], None),
    "B2-10": ("reverification/reconstructed/B2-10-example-10-mirrored-bracket.fs",
              [("Mirrored Bracket", "@opBoolean: CANNOT_RESOLVE_ENTITIES")], None),
    "A1": ("cases/A1-unitless-zero-vector/source-orca-fingers.fs",
           [("ORCA Index Proximal Body", "Can not add number and ValueWithUnits (map).")], None),
    "A2": ("cases/A2-thumb-loft-failures/source-orca-fingers.fs",
           [("ORCA Thumb Metacarpal Body", "@opLoft: LOFT_INVALID"),
            ("ORCA Thumb Trapezial Body", "@opLoft: LOFT_DIRECTION_ERROR"),
            ("ORCA Thumb Distal Body", "@opLoft: LOFT_INVALID"),
            ("ORCA Thumb Distal Skin", "@opLoft: LOFT_FAILED")], None),
    "A3": ("cases/A3-metacarpal-persistent-loft/source-orca-fingers.fs",
           [("ORCA Thumb Metacarpal Body", "@opLoft: LOFT_INVALID")], "ORCA Thumb Trapezial Body"),
    "A4": ("cases/A4-trapezial-cavity-island/source-orca-fingers.fs",
           [("ORCA Thumb Trapezial Body", "@opLoft: LOFT_FAILED")], None),
    "A5": ("cases/A5-non-manifold-boolean/source-orca-fingers.fs",
           [("ORCA Thumb Trapezial Body", "@opBoolean: BOOLEAN_NON_MANIFOLD_RESULT")], None),
}

# Other Feature Studios of the document define the same feature names, so Search tools lists
# several results; the scratch studio's instance was result 1 in the first pass.
NTH_ORDER = (1, 0, 2, 3)

PASS2_CASES = list(SPEC)


def pass2_key(case):
    return "%s-%s" % (case, PASS2)


def messages(item):
    return [n["message"] for s in item["noticeSets"] for n in s["notices"]]


def commit_and_ps(case):
    """Stage 1 + 2: scratch Feature Studio <- the case's file, compile, Commit; fresh Part Studio."""
    key = pass2_key(case)
    regen_commit(key, BUNDLE + SPEC[case][0])
    rec = load_rec(key)
    out = {"sha256": rec["sha256"], "static": rec["static"]["completion"],
           "featureStudioNoticeSets": len(rec["static"]["featureStudioNoticeSets"]),
           "commitSeconds": rec["commitSeconds"]}
    out["partStudio"] = regen_ps(key)["title"]
    return out


def probe_failing(key, name, expect):
    """Insert `name` until an instance of the scratch Feature Studio fails; cancel the other attempts.

    The failing dialog is left open for regen_notice_shot() and must be closed with regen_cancel()."""
    tried = []
    for nth in NTH_ORDER:
        if js(SEARCH_OPEN):
            press_key("Escape")
            time.sleep(0.6)
        try:
            item = regen_probe(key, name, nth=nth, purpose="recorded failing feature", accept_ok=False)
        except IndexError:  # fewer search results than `nth`
            press_key("Escape")
            tried.append({"nth": nth, "outcome": "no such search result"})
            continue
        except Exception as e:  # the attempt is not recorded; try the next search result
            press_key("Escape")
            tried.append({"nth": nth, "outcome": "error", "error": str(e)[:300]})
            continue
        if item["outcome"] == "fail":
            item["expectedMessage"] = expect
            item["expectedMessageSeen"] = expect in messages(item)
            item["pass2NonFailingAttempts"] = tried
            rec = load_rec(key)
            rec["insertions"][-1] = item
            save("%s-onshape-regeneration.json" % key, rec)
            return item
        if item["outcome"] == "success":
            if js("!!document.querySelector('.feature-dialog')"):
                regen_cancel(key)
            rec = load_rec(key)
            rec["insertions"].pop()
            item["outcome"] = "non-failing"
            rec.setdefault("pass2NonFailingAttempts", []).append(item)
            save("%s-onshape-regeneration.json" % key, rec)
        tried.append({"nth": nth, "outcome": item["outcome"], "parts": item["parts"], "messages": messages(item)})
    raise RuntimeError("no search result for %r produced a failure of Feature Studio 6: %r" % (name, tried))


def fail_shot(case, i):
    """Stage 3: failing feature number `i` (1-based) of the case, notice-visible screenshot.

    The dialog is left open; close it with cancel_last()."""
    key = pass2_key(case)
    feats = SPEC[case][1]
    name, expect = feats[i - 1]
    item = probe_failing(key, name, expect)
    shotname = "%s-pass2-notice%s.png" % (case, "" if len(feats) == 1 else "-%d" % i)
    info = regen_notice_shot(key, shotname)
    return {"feature": name, "messages": messages(item), "expectedMessageSeen": item["expectedMessageSeen"],
            "okDisabled": [d["okDisabled"] for d in info["dialogs"]], "parts": info["parts"],
            "setFullyVisible": info["setFullyVisible"], "screenshot": info["screenshot"],
            "nonFailingAttempts": item["pass2NonFailingAttempts"]}


def cancel_last(case):
    """Close the dialog left open by fail_shot()/control_shot()."""
    c = regen_cancel(pass2_key(case))
    return {"closed": c["cancel"]["closed"], "features": c["features"], "parts": c["parts"], "dialogs": c["dialogs"]}


def control_shot(case):
    """Stage 3b (A3): one healthy feature of the same source, dialog screenshotted, then cancelled."""
    key = pass2_key(case)
    control = SPEC[case][2]
    item = regen_probe(key, control, nth=1, purpose="control: healthy feature, OK enabled", accept_ok=False)
    out = {"feature": control, "outcome": item["outcome"], "parts": item["parts"],
           "studioFrames": item["studioFrames"], "messages": messages(item)}
    if item["outcome"] != "success":
        if js("!!document.querySelector('.feature-dialog')"):
            regen_cancel(key)
        return out
    name = "%s-pass2-control-ok-enabled.png" % case
    shot(name)
    st = ps_state()
    ctl = {"screenshot": "screenshots/" + name, "feature": control, "outcome": item["outcome"],
           "features": st["features"], "parts": st["parts"], "dialogs": st["dialogs"],
           "dialogButtons": dialog_buttons(),
           "noticeSets": [s for s in read_notices()["sets"] if s["notices"]], "at": now()}
    rec = load_rec(key)
    rec["insertions"].pop()
    rec["controlScreenshot"] = ctl
    save("%s-onshape-regeneration.json" % key, rec)
    out.update({"okDisabled": [d["okDisabled"] for d in ctl["dialogs"]], "screenshot": ctl["screenshot"]})
    return out


def final(case):
    """Stage 4: final state of the case's Part Studio."""
    rec = regen_capture(pass2_key(case), screenshot="%s-pass2-final.png" % case)
    return {"features": rec["finalState"]["features"], "parts": rec["finalState"]["parts"],
            "committedFeatures": len(rec["committedFeatures"]["features"]), "screenshot": rec["screenshot"]}


def run_case(case):
    out = {"case": case, "key": pass2_key(case)}
    out.update(commit_and_ps(case))
    out["failures"], out["cancel"] = [], []
    for i in range(1, len(SPEC[case][1]) + 1):
        out["failures"].append(fail_shot(case, i))
        out["cancel"].append(cancel_last(case))
    if SPEC[case][2]:
        out["control"] = control_shot(case)
        out["cancel"].append(cancel_last(case))
    out["final"] = final(case)
    return out
