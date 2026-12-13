# Helpers for the independent re-verification of the recorded false all-clears.
#
# This file is not run on its own. It is exec'd inside the `browser-use` CLI namespace, which
# provides js(), click_at_xy(), type_text(), press_key(), goto_url(), wait_for_load(),
# page_info(), capture_screenshot(). The page side of the static check is the repository's own
# harness, tools/onshape/page_harness.js (installed unmodified apart from the `export` keyword).
#
#   browser-use <<'PY'
#   exec(open("<repo>/examples/orca/false-clears/reverification/tools/onshape_helpers.py").read())
#   ...
#   PY
#
# Writes only inside the verification document (tools/onshape/session.json): the scratch
# Feature Studio FS6, and one fresh Part Studio per Feature Studio revision.
import datetime
import hashlib
import json
import os
import re
import struct
import time

REPO = "/home/dabajabaza/Documents/Workspace/feature-script-parser"
EVID = REPO + "/examples/orca/false-clears/reverification"
SESSION = json.load(open(REPO + "/tools/onshape/session.json"))
DID = SESSION["verifyDid"]
WID = SESSION["verifyWid"]
FS6 = "16f25e10e720e4df3b6e93c0"  # scratch Feature Studio of this re-verification


def sha(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def eurl(eid_):
    return "https://cad.onshape.com/documents/%s/w/%s/e/%s" % (DID, WID, eid_)


def eid(url=None):
    m = re.search(r"/e/([0-9a-f]+)", url or page_info()["url"])
    return m.group(1) if m else None


def now():
    return datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")


def save(name, obj):
    os.makedirs(EVID, exist_ok=True)
    path = os.path.join(EVID, name)
    with open(path, "w", encoding="utf-8") as f:
        json.dump(obj, f, indent=1, ensure_ascii=False)
        f.write("\n")
    return path


def shot(name):
    d = os.path.join(EVID, "screenshots")
    os.makedirs(d, exist_ok=True)
    capture_screenshot(os.path.join(d, name))


def wait_js(expr, timeout=25.0, step=0.4, label=""):
    t0 = time.time()
    while True:
        try:
            v = js(expr)
        except Exception:
            v = None
        if v:
            return v
        if time.time() - t0 > timeout:
            raise TimeoutError("timeout waiting for %s" % (label or expr[:80]))
        time.sleep(step)


def centers(pattern, scope="document"):
    """[x, y, w, h, text] of every visible leaf element whose trimmed text matches `pattern`."""
    return js(
        r"""(() => {
      const re = new RegExp(%s);
      const root = %s;
      return [...root.querySelectorAll('*')]
        .filter(e => e.children.length === 0 && re.test((e.innerText || '').trim()))
        .map(e => { const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2, r.width, r.height, (e.innerText || '').trim().slice(0, 100)]; })
        .filter(a => a[2] > 0 && a[3] > 0);
    })()"""
        % (json.dumps(pattern), scope)
    )


def wait_leaf(pattern, timeout=15.0):
    t0 = time.time()
    while True:
        found = centers(pattern)
        if found:
            return found
        if time.time() - t0 > timeout:
            raise TimeoutError("no visible leaf text matching %r" % pattern)
        time.sleep(0.3)


def click_leaf(pattern, nth=0):
    found = wait_leaf(pattern)
    x, y = found[nth][0], found[nth][1]
    click_at_xy(x, y)
    return {"pattern": pattern, "x": round(x, 1), "y": round(y, 1), "matches": len(found), "nth": nth}


def text_nodes(pattern):
    """[x, y, w, h, text, parentClass] of every visible text node whose trimmed value matches `pattern`.

    Menu items are not leaf elements (icon + text node), so `centers()` does not see them; this does."""
    return js(
        r"""(() => {
      const re = new RegExp(%s);
      const out = []; const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      for (let n = w.nextNode(); n; n = w.nextNode()) {
        const t = (n.nodeValue || '').trim();
        if (!t || !re.test(t)) continue;
        const r = document.createRange(); r.selectNodeContents(n);
        const b = r.getBoundingClientRect();
        const cs = getComputedStyle(n.parentElement);
        if (b.width > 0 && b.height > 0 && cs.visibility !== 'hidden' && cs.display !== 'none')
          out.push([Math.round((b.left + b.width / 2) * 10) / 10, Math.round((b.top + b.height / 2) * 10) / 10,
                    Math.round(b.width), Math.round(b.height), t.slice(0, 80), String(n.parentElement.className).slice(0, 60)]);
      }
      return out;
    })()"""
        % json.dumps(pattern)
    )


def wait_text(pattern, timeout=15.0):
    t0 = time.time()
    while True:
        found = text_nodes(pattern)
        if found:
            return found
        if time.time() - t0 > timeout:
            raise TimeoutError("no visible text node matching %r" % pattern)
        time.sleep(0.3)


def click_text(pattern, nth=0):
    found = wait_text(pattern)
    x, y = found[nth][0], found[nth][1]
    click_at_xy(x, y)
    return {"text": pattern, "x": x, "y": y, "matches": [f[4] for f in found], "nth": nth}


def click_sel(selector):
    p = wait_js(
        r"""(() => { const e = document.querySelector(%s); if (!e) return null; const r = e.getBoundingClientRect();
             return r.width > 0 ? [r.left + r.width / 2, r.top + r.height / 2] : null; })()"""
        % json.dumps(selector),
        label=selector,
    )
    click_at_xy(p[0], p[1])
    return {"selector": selector, "x": round(p[0], 1), "y": round(p[1], 1)}


def dump(class_pattern, max_items=40, max_text=200):
    """Visible elements whose class matches: class, text, rect. For DOM discovery only."""
    return js(
        r"""(() => {
      const re = new RegExp(%s);
      return [...document.querySelectorAll('body *')]
        .filter(e => re.test(String(e.className)) && e.getBoundingClientRect().width > 0)
        .slice(0, %d)
        .map(e => { const r = e.getBoundingClientRect(); return { cls: String(e.className).slice(0, 140), text: (e.innerText || '').replace(/\s+/g, ' ').trim().slice(0, %d), rect: [Math.round(r.left), Math.round(r.top), Math.round(r.width), Math.round(r.height)] }; });
    })()"""
        % (json.dumps(class_pattern), max_items, max_text)
    )


# ---- notices panel (Feature Studio and Part Studio) -----------------------------------------
READ_NOTICES = r"""(() => {
  const c = document.querySelector('.notices-container');
  if (!c) return { paneOpen: false, expanded: 0, sets: [], raw: '' };
  let expanded = 0;
  for (let i = 0; i < 6; i++) {
    const bs = [...c.querySelectorAll('.notice-expand-button')];
    if (!bs.length) break;
    bs.forEach(b => b.click());
    expanded += bs.length;
  }
  const num = (root, sel) => { const e = root.querySelector(sel); const t = e ? e.textContent.trim() : ''; return /^\d+$/.test(t) ? Number(t) : null; };
  const readTable = (tb) => {
    const icon = tb.querySelector('.icon-cell [class*="fs-notice-"]');
    // the icon element always carries the static class fs-notice-info; AngularJS adds fs-notice-error /
    // fs-notice-warning on top of it, so the whole class list decides the severity
    const cls = icon ? [...icon.classList].filter(cl => cl.startsWith('fs-notice-')) : [];
    const msgs = [...tb.querySelectorAll('.notice-location-message')].map(e => (e.textContent || '').replace(/\u00a0/g, ' ').replace(/[ ]+\(/, ' (').trim());
    return {
      severity: !icon ? null : cls.includes('fs-notice-error') ? 'error' : cls.includes('fs-notice-warning') ? 'warning' : 'info',
      iconClasses: cls,
      iconTitle: icon ? icon.getAttribute('data-bs-original-title') : null,
      message: msgs[0] || null,
      line: num(tb, '.notice-location-line-number'),
      col: num(tb, '.notice-location-column-number'),
      detail: msgs.slice(1),
      text: (tb.innerText || '').replace(/\s+/g, ' ').trim(),
    };
  };
  const sets = [...c.querySelectorAll('.element-notice-set-container')].map(s => ({
    element: (s.querySelector('.element-notice-title') ? s.querySelector('.element-notice-title').textContent : '').trim(),
    subtitle: (s.querySelector('.element-notice-subtitle') ? s.querySelector('.element-notice-subtitle').textContent : '').replace(/\s+/g, ' ').trim(),
    notices: [...s.querySelectorAll('table.feature-script-notice-table')].map(readTable),
    text: (s.innerText || '').trim(),
  }));
  return { paneOpen: true, expanded, sets, raw: (c.innerText || '').trim() };
})()"""


def read_notices():
    """Expand collapsed notices, then read twice (the expansion is asynchronous)."""
    js(READ_NOTICES)
    time.sleep(0.6)
    return js(READ_NOTICES)


# ---- Feature Studio: static analysis ---------------------------------------------------------
def open_fs(fs=FS6):
    if eid() != fs:
        goto_url(eurl(fs))
        wait_for_load()
    wait_js("!!(document.querySelector('.ace_editor')?.env?.editor?.getValue()?.length)", 45, label="Feature Studio editor")
    last, since = None, time.time()
    while time.time() - since < 2.5:
        n = js("document.querySelector('.ace_editor').env.editor.getValue().length")
        if n != last:
            last, since = n, time.time()
        time.sleep(0.3)
    time.sleep(3.5)  # the editor's own compile of the loaded text
    return {"eid": eid(), "title": page_info()["title"], "bufferLength": last}


def install():
    src = open(REPO + "/tools/onshape/page_harness.js", encoding="utf-8").read().replace("export function", "function")
    r = js("(() => {\n" + src + "\nreturn fshInstall(" + json.dumps(SESSION) + ");\n})()")
    js("window.__fsh.openPane()")
    time.sleep(0.8)
    return r


def rest_get(path):
    rid = "r%d" % int(time.time() * 1000)
    js("window.__fsh.rest(%s, 'GET', %s)" % (json.dumps(rid), json.dumps(path)))
    t0 = time.time()
    while time.time() - t0 < 20:
        r = js("window.__fsh.restResult(%s)" % json.dumps(rid))
        if r and r.get("done"):
            return r
        time.sleep(0.25)
    return {"error": "rest timeout"}


def committed_source(fs=FS6):
    r = rest_get("/api/featurestudios/d/%s/w/%s/e/%s" % (DID, WID, fs))
    try:
        doc = json.loads(r["text"])
        return {"sha256": sha(doc["contents"]), "bytes": len(doc["contents"].encode("utf-8")), "sourceMicroversion": doc.get("sourceMicroversion")}
    except Exception:
        return {"error": (r.get("status"), (r.get("text") or r.get("error") or "")[:200])}


# The browser-use CLI rejects a single js() expression somewhere between 60,000 and 90,000
# characters ("Separator is found, but chunk is longer than limit"), so larger sources are
# sent in pieces and joined in the page.
CHUNK = 48000


def fnv2(text):
    """Two FNV-1a 32-bit sums over the UTF-16 code units (the same sums the page computes)."""
    units = struct.unpack("<%dH" % (len(text.encode("utf-16-le")) // 2), text.encode("utf-16-le"))
    h1, h2 = 0x811C9DC5, 0x01000193
    for i, c in enumerate(units):
        h1 = ((h1 ^ c) * 0x01000193) & 0xFFFFFFFF
        h2 = ((h2 ^ ((c + i) & 0xFFFF)) * 0x01000193) & 0xFFFFFFFF
    return [len(units), h1, h2]


def inject_source(src, var="__fcSrc"):
    """Put `src` into window.<var> in CHUNK-character pieces; the page's copy is compared by length and checksum."""
    js("window.%s = ''" % var)
    for i in range(0, len(src), CHUNK):
        js("window.%s += %s" % (var, json.dumps(src[i : i + CHUNK])))
    got = js(
        "(() => { const s = window.%s; let h1 = 0x811c9dc5, h2 = 0x01000193;"
        " for (let i = 0; i < s.length; i++) { const c = s.charCodeAt(i);"
        " h1 = Math.imul(h1 ^ c, 0x01000193) >>> 0; h2 = Math.imul(h2 ^ ((c + i) & 0xffff), 0x01000193) >>> 0; }"
        " return [s.length, h1, h2]; })()" % var
    )
    want = fnv2(src)
    if got != want:
        raise RuntimeError("in-page copy differs: %r != %r" % (got, want))
    return {"chars": len(src), "chunks": (len(src) + CHUNK - 1) // CHUNK, "utf16Units": got[0], "fnv2": got[1:]}


def static_begin(path):
    """Install the harness, inject the file's text, start Onshape's compile of the uncommitted buffer."""
    src = open(path, encoding="utf-8").read()
    install()
    sent = inject_source(src)
    started = js("window.__fsh.start(window.__fcSrc)")
    return started, sent


def static_run(path, case, begin=None):
    """Set the uncommitted buffer to the file's exact text, wait for Onshape's compile, read notices.

    `begin` is the (started, transport) pair returned by static_begin(), so that the compile can be
    started in one browser-use invocation and collected in the next."""
    src = open(path, encoding="utf-8").read()
    if begin is None:
        open_fs()
        begin = static_begin(path)
    started, sent = begin
    t0 = time.time()
    st = None
    while True:
        st = js("window.__fsh.poll(700)")
        done = (started.get("unchanged") and st["elapsed"] >= 1500) or (st.get("phase") == "settled" and st["elapsed"] >= 2500)
        if done or st.get("errorBubble") or st["elapsed"] >= 40000 or time.time() - t0 > 55:
            break
        time.sleep(0.25)
    time.sleep(0.6)
    read = read_notices()
    bubble = st.get("errorBubble")
    completion = (
        "unchanged" if started.get("unchanged") else
        "settled" if st.get("phase") == "settled" and not bubble else
        "error" if bubble else "timeout"
    )
    if bubble:
        js("window.__fsh.dismissBubble()")
    m = re.match(r"FeatureScript (\d+);", src)
    rec = {
        "date": now(),
        "method": "tools/onshape/page_harness.js: uncommitted buffer set; compile completion by WebSocket frame count; notices panel DOM",
        "case": case,
        "file": os.path.relpath(path, REPO),
        "sha256": sha(src),
        "bufEqual": started.get("bufEqual"),
        "header_version": int(m.group(1)) if m else None,
        "lines": started.get("lines"),
        "completion": completion,
        "errorBubble": bubble,
        "timing": {k: st.get(k) for k in ("phase", "elapsed", "requestAfterMs", "endAfterMs", "replies", "outFrames", "inFrames")},
        "url": page_info()["url"],
        "title": page_info()["title"],
        "paneOpen": read.get("paneOpen"),
        "sets": read.get("sets"),
        "transport": sent,
    }
    save("%s-onshape-static.json" % case, rec)
    return rec


def commit_fs(expect_sha, timeout=40.0):
    """Click the toolbar's Commit button; succeed only when the committed source equals `expect_sha`."""
    before = committed_source()
    clicked = click_leaf(r"^Commit$")
    t0 = time.time()
    after = None
    while time.time() - t0 < timeout:
        after = committed_source()
        if after.get("sha256") == expect_sha:
            return {"clicked": clicked, "committed": after, "before": before, "seconds": round(time.time() - t0, 1)}
        time.sleep(1.0)
    raise RuntimeError("commit did not land: expected %s, committed %s" % (expect_sha, after))


# ---- Part Studio: regeneration --------------------------------------------------------------
PS_STATE = r"""(() => {
  const leaf = (re) => [...document.querySelectorAll('*')]
    .filter(e => e.children.length === 0 && re.test((e.innerText || '').trim()) && e.getBoundingClientRect().width > 0)
    .map(e => (e.innerText || '').trim());
  const dialogs = [...document.querySelectorAll('.feature-dialog')]
    .filter(e => e.getBoundingClientRect().width > 0)
    .map(d => ({
      title: (d.querySelector('.ns-dialog-title') ? d.querySelector('.ns-dialog-title').textContent : '').trim(),
      text: (d.innerText || '').replace(/\s+/g, ' ').trim().slice(0, 500),
      okDisabled: !!(d.querySelector('.ns-dialog-button-ok') && (d.querySelector('.ns-dialog-button-ok').disabled || d.querySelector('.ns-dialog-button-ok').classList.contains('disabled'))),
      okClass: d.querySelector('.ns-dialog-button-ok') ? String(d.querySelector('.ns-dialog-button-ok').className) : null,
    }));
  return { url: location.href, title: document.title, features: leaf(/^Features \(\d+\)$/), parts: leaf(/^Parts \(\d+\)$/), dialogs };
})()"""


def ps_state():
    return js(PS_STATE)


DIALOG_BUTTONS = r"""(() => [...document.querySelectorAll('.feature-dialog')]
  .filter(e => e.getBoundingClientRect().width > 0)
  .map(d => ({
    title: (d.querySelector('.ns-dialog-title') ? d.querySelector('.ns-dialog-title').textContent : '').trim(),
    rect: (r => [r.left, r.top, r.width, r.height])(d.getBoundingClientRect()),
    buttons: [...d.querySelectorAll('.ns-dialog-button-ok, .ns-dialog-button-cancel')].map(b => {
      const r = b.getBoundingClientRect(); const cs = getComputedStyle(b);
      return { kind: b.classList.contains('ns-dialog-button-ok') ? 'ok' : 'cancel',
               rect: [r.left, r.top, r.width, r.height],
               disabled: !!(b.disabled || b.classList.contains('disabled')),
               className: String(b.className), opacity: cs.opacity, color: cs.color, backgroundColor: cs.backgroundColor };
    }),
  })))()"""


def dialog_buttons():
    """Visible feature dialogs with the geometry and computed style of their OK / Cancel buttons.

    Kept next to a screenshot path, so the button state in the pixels can be checked at known
    coordinates (disabled OK of a failing feature against the enabled OK of a healthy one)."""
    out = js(DIALOG_BUTTONS)
    for d in out:
        d["rect"] = [round(v, 1) for v in d["rect"]]
        for b in d["buttons"]:
            b["rect"] = [round(v, 1) for v in b["rect"]]
    return out


def create_ps():
    """A fresh Part Studio in the verification document (no pre-existing feature instances)."""
    before = eid()
    wait_js("!!document.querySelector('#add-element-button')", 40, label="add-element button")
    clicked = click_sel("#add-element-button")
    item = click_text(r"^Create Part Studio$")
    t0 = time.time()
    while eid() == before:
        if time.time() - t0 > 45:
            raise TimeoutError("new Part Studio did not open")
        time.sleep(0.5)
    wait_js("!!document.querySelector('.command-search-trigger')", 90, label="Part Studio toolbar")
    time.sleep(3.0)
    return {"createdFrom": before, "eid": eid(), "title": page_info()["title"], "addButton": clicked}


def open_ps(ps):
    if eid() != ps:
        goto_url(eurl(ps))
        wait_for_load()
    wait_js("!!document.querySelector('.command-search-trigger')", 90, label="Part Studio toolbar")
    time.sleep(3.0)
    return {"eid": eid(), "title": page_info()["title"]}


SEARCH_OPEN = "!!document.querySelector('.command-search') && document.querySelector('.command-search').getBoundingClientRect().width > 0"


def open_search(name):
    """Open `Search tools` (the trigger toggles, so an open search is reused) and type a feature name."""
    clicked = None if js(SEARCH_OPEN) else click_sel(".command-search-trigger")
    wait_js(SEARCH_OPEN, 10, label="tool search")
    js("(() => { const i = document.querySelector('.command-search input.os-search-box-input'); i.focus(); i.select(); })()")
    type_text(name)
    time.sleep(2.5)
    return {"trigger": clicked, "typed": name, "inputValue": js("document.querySelector('.command-search input.os-search-box-input').value")}


def search_results():
    """Visible tool-search result items: index, centre, label. Same-named results come from different Feature Studios."""
    return js(
        r"""(() => [...document.querySelectorAll('.tool-feature-search-wo-add')]
          .filter(e => e.getBoundingClientRect().width > 0)
          .map((e, i) => { const r = e.getBoundingClientRect(); const l = e.querySelector('.tool-label');
                          return { i, x: r.left + r.width / 2, y: r.top + r.height / 2, label: l ? l.textContent.trim() : '', active: !!e.querySelector('.is-active') }; }))()"""
    )


def insert_feature(name, nth=0):
    """Search tools for `name`, open result number `nth`, wait for the feature dialog.

    Returns the search result list (provenance of a result is only known after the dialog is accepted:
    see ps_features())."""
    open_search(name)
    t0 = time.time()
    while True:
        res = search_results()
        if res and any(r["label"] == name for r in res):
            break
        if time.time() - t0 > 15:
            raise TimeoutError("search results for %r: %r" % (name, res))
        time.sleep(0.3)
    exact = [r for r in res if r["label"] == name]
    if nth == 0 and exact[0]["active"]:
        press_key("Enter")
    else:
        pick = exact[nth]
        click_at_xy(pick["x"], pick["y"])
        if not js("!!document.querySelector('.feature-dialog')"):
            press_key("Enter")
    wait_js("!!document.querySelector('.feature-dialog .ns-dialog-title')", 30, label="feature dialog")
    time.sleep(1.5)
    return {"name": name, "nth": nth, "results": res, "dialog": js(PS_STATE)["dialogs"], "seconds": round(time.time() - t0, 1)}


def accept_dialog():
    """Press the feature dialog's OK button; succeed only when no feature dialog remains."""
    clicked = click_sel(".feature-dialog .ns-dialog-button-ok")
    t0 = time.time()
    while js("!!document.querySelector('.feature-dialog')"):
        if time.time() - t0 > 20:
            return {"clicked": clicked, "closed": False, "dialogs": js(PS_STATE)["dialogs"]}
        time.sleep(0.4)
    time.sleep(1.0)
    return {"clicked": clicked, "closed": True}


def cancel_dialog():
    clicked = click_sel(".feature-dialog .ns-dialog-button-cancel")
    t0 = time.time()
    while js("!!document.querySelector('.feature-dialog')"):
        if time.time() - t0 > 20:
            return {"clicked": clicked, "closed": False}
        time.sleep(0.4)
    return {"clicked": clicked, "closed": True}


def ps_features(ps=None):
    """Committed feature list of a Part Studio (REST GET): name, type, source Feature Studio, status."""
    if not js("!!window.__fsh"):
        install()
    ps = ps or eid()
    r = rest_get("/api/partstudios/d/%s/w/%s/e/%s/features" % (DID, WID, ps))
    doc = json.loads(r["text"])
    states = {s["key"]: s["value"]["message"] for s in doc.get("featureStates", [])}
    out = []
    for f in doc.get("features", []):
        m = f.get("message") or {}
        out.append(
            {
                "name": m.get("name"),
                "featureType": m.get("featureType"),
                "namespace": m.get("namespace"),
                "featureId": m.get("featureId"),
                "featureTypeId": m.get("featureTypeId"),
                "suppressed": m.get("suppressed"),
                "state": states.get(m.get("featureId"), {}).get("featureStatus"),
            }
        )
    return {"status": r.get("status"), "sourceMicroversion": doc.get("sourceMicroversion"), "features": out}


def wait_regenerated(stable=3.0, timeout=60.0):
    """Wait until Features/Parts counts, dialogs and notice text stay the same for `stable` seconds."""
    def snap():
        s = js(PS_STATE)
        s["notices"] = js("(document.querySelector('.notices-container') ? document.querySelector('.notices-container').innerText : '').trim()")
        return s
    last, since, t0 = None, time.time(), time.time()
    while True:
        cur = snap()
        key = json.dumps([cur["features"], cur["parts"], cur["dialogs"], cur["notices"]], sort_keys=True)
        if key != last:
            last, since = key, time.time()
        elif time.time() - since >= stable:
            return {"state": cur, "quietSeconds": round(time.time() - since, 1), "elapsed": round(time.time() - t0, 1)}
        if time.time() - t0 > timeout:
            return {"state": cur, "quietSeconds": round(time.time() - since, 1), "elapsed": round(time.time() - t0, 1), "timeout": True}
        time.sleep(0.5)


# ---- per-case regeneration record (one JSON per case, filled in stage by stage) ---------------
def load_rec(case, kind="regeneration"):
    p = os.path.join(EVID, "%s-onshape-%s.json" % (case, kind))
    return json.load(open(p, encoding="utf-8")) if os.path.exists(p) else {}


def store_rec(case, kind="regeneration", fields=None):
    """Merge `fields` into the case's record (freshening `date`) and write it back."""
    rec = load_rec(case, kind)
    rec.update(fields or {})
    rec["case"] = case
    rec["date"] = now()
    save("%s-onshape-%s.json" % (case, kind), rec)
    return rec


def regen_commit(case, path):
    """Stage 1: scratch Feature Studio buffer <- file, compile, Commit; the committed source must hash to the file's sha256."""
    src = open(path, encoding="utf-8").read()
    open_fs()
    b = static_begin(path)
    st = static_run(path, case, begin=b)
    c = commit_fs(st["sha256"])
    rec = store_rec(case, fields={
        "file": os.path.relpath(path, REPO),
        "sha256": st["sha256"],
        "bytes": len(src.encode("utf-8")),
        "headerVersion": st["header_version"],
        "featureStudio": {"eid": FS6, "name": "Feature Studio 6", "url": eurl(FS6)},
        "committed": dict(c["committed"], readAt=now(), note="REST GET of the studio after the Commit click; sourceMicroversion is the document microversion at read time"),
        "previousCommit": c["before"],
        "commitClick": c["clicked"],
        "commitSeconds": c["seconds"],
        "static": {"completion": st["completion"], "bufEqual": st["bufEqual"], "lines": st["lines"], "endAfterMs": st["timing"]["endAfterMs"],
                   "featureStudioNoticeSets": [s for s in st["sets"] if "Feature Studio" in s["element"]]},
    })
    return {"case": case, "sha256": rec["sha256"], "committed": rec["committed"], "static": rec["static"]}


def regen_ps(case):
    """Stage 2: a fresh Part Studio."""
    ps = create_ps()
    rec = store_rec(case, fields={"partStudio": {"eid": eid(), "title": page_info()["title"], "url": page_info()["url"], "createdFrom": ps["createdFrom"]}})
    return rec["partStudio"]


def regen_open_ps(case):
    ps = load_rec(case)["partStudio"]
    open_ps(ps["eid"])
    return ps


def regen_insert(case, name, nth=0, feature=None):
    """Stage 3: one feature instance. Returns the insertion record."""
    before = ps_state()
    ins = insert_feature(name, nth=nth)
    w = wait_regenerated(stable=3.0, timeout=45.0)
    r = read_notices()
    title = load_rec(case)["partStudio"]["title"].split("| ")[-1]
    sets = [s for s in r["sets"] if s["notices"] and s["element"] == title]
    item = {
        "feature": feature or name,
        "insert": ins,
        "features": w["state"]["features"],
        "parts": w["state"]["parts"],
        "dialogs": w["state"]["dialogs"],
        "quietSeconds": w["quietSeconds"],
        "noticeSets": sets,
        "allNoticeSetsInPartStudio": [s["element"] for s in r["sets"] if s["notices"]],
    }
    rec = load_rec(case)
    rec.setdefault("insertions", []).append(item)
    rec["features"] = w["state"]["features"]
    rec["parts"] = w["state"]["parts"]
    rec["dialogs"] = w["state"]["dialogs"]
    rec["date"] = now()
    save("%s-onshape-regeneration.json" % case, rec)
    return item


def scratch_frame(item):
    """The stack row of an insertion's notices that names the scratch studio, if there is one."""
    for s in item["noticeSets"]:
        for n in s["notices"]:
            for d in n["detail"]:
                if d.startswith("Feature Studio 6 ("):
                    return d
    return None


def regen_insert_failing(case, name):
    """Stage 3 for a feature that is expected to fail.

    Other Feature Studios of the document define the same feature names, so the search lists several results.
    Results are inserted from the last onwards until the notice stack names the scratch studio; an instance
    from another studio is cancelled and kept in the record under otherStudioAttempts."""
    tried = []
    for nth in (3, 2, 1, 0):
        if js(SEARCH_OPEN):
            press_key("Escape")
            time.sleep(0.6)
        try:
            item = regen_insert(case, name, nth=nth)
        except IndexError:  # fewer results than `nth`
            press_key("Escape")
            continue
        hit = scratch_frame(item)
        if hit:
            item["scratchStudioFrame"] = hit
            rec = load_rec(case)
            rec["otherStudioAttempts"] = tried
            save("%s-onshape-regeneration.json" % case, rec)
            return item
        cancelled = regen_cancel(case)
        tried.append({"nth": nth, "features": item["features"], "parts": item["parts"], "dialogs": item["dialogs"],
                      "noticeSets": item["noticeSets"], "cancelled": cancelled})
    rec = load_rec(case)
    rec["insertions"] = [i for i in rec.get("insertions", []) if scratch_frame(i)]
    rec["otherStudioAttempts"] = tried
    save("%s-onshape-regeneration.json" % case, rec)
    raise RuntimeError("no search result for %r produced a notice frame in Feature Studio 6: %r" % (name, tried))


ANY_STUDIO_FRAME = re.compile(r"^Feature Studio (\d+) \(")


def studio_frames(item):
    """Ids of the Feature Studios named in an insertion's notice stacks."""
    return sorted({int(m.group(1)) for s in item["noticeSets"] for n in s["notices"] for d in n["detail"] if (m := ANY_STUDIO_FRAME.match(d))})


def regen_probe(case, name, nth=1, purpose="", accept_ok=True):
    """Stage 3: one feature instance from search result `nth`, with its outcome classified.

    outcome is one of
      'fail'     - a notice stack names Feature Studio 6 (the scratch studio); the dialog is left
                   open for the caller to screenshot or press OK, and must be closed with
                   regen_cancel();
      'success'  - no notice names a Feature Studio; the instance is accepted (OK) when the
                   dialog is open and `accept_ok`, and the tree is read again;
      'other'    - the notices name another Feature Studio that defines the same feature name;
                   the dialog is cancelled and the attempt is kept under otherStudioAttempts.
    """
    item = regen_insert(case, name, nth=nth, feature=purpose or name)
    studios = studio_frames(item)
    item["studioFrames"] = studios
    item["outcome"] = "fail" if 6 in studios else "other" if studios else "success"
    if item["outcome"] == "fail":
        if not item["dialogs"] or not item["dialogs"][0]["okDisabled"]:
            item["warning"] = "a notice names Feature Studio 6 but the dialog does not report OK as disabled"
    elif item["outcome"] == "other":
        item["cancelled"] = regen_cancel(case)
    elif item["dialogs"] and accept_ok:
        item["accepted"] = accept_dialog()
        time.sleep(2.5)
        st = ps_state()
        item["stateAfterAccept"] = {"features": st["features"], "parts": st["parts"], "dialogs": st["dialogs"],
                                    "noticeSets": [s for s in read_notices()["sets"] if s["notices"]]}
    rec = load_rec(case)
    rec["insertions"][-1] = item
    if item["outcome"] == "other":
        rec["insertions"].pop()
        rec.setdefault("otherStudioAttempts", []).append(item)
    save("%s-onshape-regeneration.json" % case, rec)
    return item


def describe(item):
    """Console summary of a probe."""
    out = ["%s: %s (search result %d) -> %s | %s %s" % (item["feature"], item["insert"]["name"], item["insert"]["nth"], item["outcome"],
                                                        item["features"], item["parts"])]
    for d in item["dialogs"]:
        out.append("   dialog %r okDisabled=%s" % (d["title"], d["okDisabled"]))
    for s in item["noticeSets"]:
        for n in s["notices"]:
            out.append("   [%s / %s / %s] %s" % (n["severity"], n["iconTitle"], n["iconClasses"], n["message"]))
            for d in n["detail"]:
                out.append("      " + d)
    if "stateAfterAccept" in item:
        out.append("   after OK: %s" % json.dumps(item["stateAfterAccept"]))
    return "\n".join(out)


def regen_cancel(case):
    """Close a pending feature dialog (OK is disabled for a failing feature) and record the resulting tree."""
    c = cancel_dialog()
    time.sleep(1.5)
    st = ps_state()
    rec = load_rec(case)
    rec.setdefault("cancelled", []).append({"cancel": c, "features": st["features"], "parts": st["parts"], "dialogs": st["dialogs"]})
    save("%s-onshape-regeneration.json" % case, rec)
    return rec["cancelled"][-1]


def regen_capture(case, screenshot=None):
    """Stage 4: final state of the case's Part Studio (notices, counts, committed feature list)."""
    title = load_rec(case)["partStudio"]["title"].split("| ")[-1]
    r = read_notices()
    st = ps_state()
    if screenshot:
        shot(screenshot)
    rec = store_rec(case, fields={
        "method": "one fresh Part Studio per committed Feature Studio revision; feature inserted through Search tools; "
                  "notices read from the FeatureScript notices panel DOM after expanding stack traces",
        "finalState": {"features": st["features"], "parts": st["parts"], "dialogs": st["dialogs"], "url": st["url"], "title": st["title"]},
        "noticeSets": [s for s in r["sets"] if s["notices"]],
        "committedFeatures": ps_features(load_rec(case)["partStudio"]["eid"]),
        "screenshot": ("screenshots/" + screenshot) if screenshot else None,
    })
    return rec


# ---- notice-visible screenshots (second pass) ------------------------------------------------
# The first-pass regeneration screenshots show the failing dialog and `Parts (0)`, but the notices
# panel is a scrollable list sorted by element name, and the fresh Part Studios (25-33) sit below
# the visible part of that list. The helpers below scroll the panel to the notice set of the case's
# Part Studio before the screenshot, so the notice text and its stack are on screen.


def notice_set_rect(title):
    """Geometry of the notices panel's scroll box and of the notice set of the element called `title`."""
    return js(
        r"""((t) => {
  const c = document.querySelector('.notices-container');
  if (!c) return null;
  const s = [...c.querySelectorAll('.element-notice-set-container')]
    .find(e => ((e.querySelector('.element-notice-title') || {}).textContent || '').trim() === t);
  if (!s) return null;
  let p = s.parentElement, vp = null;
  while (p && p !== document.body) {
    const o = getComputedStyle(p).overflowY;
    if ((o === 'auto' || o === 'scroll') && p.scrollHeight > p.clientHeight + 1) { vp = p; break; }
    p = p.parentElement;
  }
  const r = s.getBoundingClientRect();
  const v = (vp || c).getBoundingClientRect();
  return { top: r.top, bottom: r.bottom, height: r.height, left: r.left, right: r.right,
           viewTop: v.top, viewBottom: v.bottom, viewLeft: v.left, viewRight: v.right,
           scrollTop: vp ? vp.scrollTop : null, scrollHeight: vp ? vp.scrollHeight : null,
           clientHeight: vp ? vp.clientHeight : null };
})(%s)"""
        % json.dumps(title)
    )


def scroll_notices_to(title, margin=10.0):
    """Wheel-scroll the notices panel until the notice set of `title` lies inside the visible box.

    Returns (geometry, fullyVisible)."""
    sign = -1
    for _ in range(16):
        g = notice_set_rect(title)
        if g is None:
            raise RuntimeError("the notices panel has no set for %r" % title)
        over_top = g["viewTop"] + margin - g["top"]
        over_bottom = g["bottom"] - (g["viewBottom"] - margin)
        if over_top <= 0 and over_bottom <= 0:
            return g, True
        step = over_bottom if over_bottom > 0 else over_top  # > 0: content must move up
        before = g["scrollTop"]
        dy = sign * max(60.0, min(600.0, abs(step)))
        scroll((g["viewLeft"] + g["viewRight"]) / 2, (g["viewTop"] + g["viewBottom"]) / 2, dy=dy)
        time.sleep(0.6)
        after = notice_set_rect(title)["scrollTop"]
        if after == before:
            sign = -sign
        else:
            sign = -1 if (after > before) == (dy < 0) else 1
    return notice_set_rect(title), False


def regen_notice_shot(case, name):
    """Screenshot of an open feature dialog with the notices panel scrolled to this Part Studio's set.

    The stack rows are expanded first (read_notices). The DOM state read at the same moment is kept
    next to the screenshot path, in the last insertion and in noticeScreenshots."""
    title = load_rec(case)["partStudio"]["title"].split("| ")[-1]
    r = read_notices()
    _, visible = scroll_notices_to(title)
    time.sleep(0.8)
    g = notice_set_rect(title)
    shot(name)
    st = ps_state()
    info = {
        "screenshot": "screenshots/" + name,
        "element": title,
        "setFullyVisible": visible,
        "setRect": {k: (round(v, 1) if isinstance(v, float) else v) for k, v in g.items()},
        "noticeSets": [s for s in r["sets"] if s["element"] == title],
        "features": st["features"],
        "parts": st["parts"],
        "dialogs": st["dialogs"],
        "dialogButtons": dialog_buttons(),
        "at": now(),
    }
    rec = load_rec(case)
    if rec.get("insertions"):
        rec["insertions"][-1]["noticeScreenshot"] = info
    rec.setdefault("noticeScreenshots", []).append(info)
    save("%s-onshape-regeneration.json" % case, rec)
    return info
