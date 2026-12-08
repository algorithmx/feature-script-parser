// Page side of the Onshape harness. `driver.mjs` installs this function into a tab that shows an
// Onshape Feature Studio (the ZCode in-app browser, signed in). Everything here runs in the page,
// so it must stay self-contained: no imports, nothing closed over from the module.
//
// What it relies on, all observed on 2026-12-07 (Onshape 1.224.94820, tests/onshape/probe.json):
//   * the editor is an Ace instance: `.ace_editor`.env.editor; `setValue` replaces the buffer
//     without auto-indent and Onshape recompiles the UNCOMMITTED buffer (no document write);
//   * about 1.4 s after an edit the editor sends the whole source as one WebSocket frame; the
//     reply (0.25 s to 2.5 s later) carries the notices, and the transaction ends with a final
//     frame of about 19 bytes — the content-independent completion signal;
//   * the notices panel (`.notices-container`) renders one `table.feature-script-notice-table`
//     per notice: severity class, message, line:column, element id. Only the first ten are
//     expanded; the others are expanded before reading.
// Etiquette (docs/retired/v6-plan.md D2/D6) is enforced here: REST writes are refused outside the verification
// document.

// `arg` is one object: `evaluate` passes a single argument.
export function fshInstall(arg) {
  const cfg = arg.session;
  if (window.__fsh && window.__fsh.installed && !arg.force) {
    window.__fsh.cfg = cfg;
    return 'kept';
  }
  const H = (window.__fsh = { installed: true, cfg, seq: 0, job: null, rest: {} });
  const now = () => performance.now();

  // ---- connection traffic (counting frames only) ----
  // Patched once per page; the wrapper looks the state up through `window.__fsh` so a
  // re-install (new harness version) keeps seeing the frames.
  // one listener per socket for the life of the page, whichever harness version is installed
  H.ws = { out: [], in: [], sockets: window.__fshSockets || (window.__fshSockets = new WeakSet()) };
  if (!window.__fshWsPatched) {
    window.__fshWsPatched = true;
    const send = WebSocket.prototype.send;
    WebSocket.prototype.send = function (data) {
      try {
        const W = window.__fsh.ws;
        if (!W.sockets.has(this)) {
          W.sockets.add(this);
          this.addEventListener('message', (ev) => {
            const size = ev.data instanceof Blob ? ev.data.size : ev.data instanceof ArrayBuffer ? ev.data.byteLength : String(ev.data).length;
            window.__fsh.ws.in.push({ t: performance.now(), size });
          });
        }
        let head = '';
        if (typeof data !== 'string' && data && data.byteLength) {
          try {
            head = new TextDecoder().decode(data.slice(0, 700));
          } catch (e) {
            head = '';
          }
        }
        window.__fsh.ws.out.push({ t: performance.now(), size: typeof data === 'string' ? data.length : (data && (data.byteLength || data.size)) || 0, head });
      } catch (e) {
        /* never break the app's own send */
      }
      return send.apply(this, arguments);
    };
  }

  // ---- editor ----
  const editor = () => {
    const el = document.querySelector('.ace_editor');
    return el && el.env && el.env.editor ? el.env.editor : null;
  };
  H.editorReady = () => !!editor() && editor().getValue().length > 0;

  // ---- Onshape's own error bubble ----
  // "Onshape encountered a problem with your last operation. ... Support code ...": the analysis
  // of the buffer failed server-side and the panel keeps the previous buffer's notices (seen for
  // `geometry.fs` at versions 244-355 and 1204, 2026-12-07). A compile that ends this way has no
  // result.
  const bubbleText = () => {
    const e = document.querySelector('.document-message-bubble .osx-bubble-message');
    return e ? (e.textContent || '').replace(/\s+/g, ' ').trim() : null;
  };
  H.dismissBubble = () => {
    const b = document.querySelector('.document-message-bubble');
    if (!b) return false;
    const close = [...b.querySelectorAll('a, button, .close, [ng-click]')].find((e) => /close/i.test(e.textContent || ''));
    if (close) close.click();
    return !!close;
  };

  // ---- notices panel ----
  const num = (root, sel) => {
    const e = root.querySelector(sel);
    return e && /^\d+$/.test(e.textContent.trim()) ? Number(e.textContent.trim()) : null;
  };
  const readTable = (tb) => {
    const icon = tb.querySelector('.icon-cell [class*="fs-notice-"]');
    const msgs = [...tb.querySelectorAll('.notice-location-message')].map((e) => (e.textContent || '').trim());
    return {
      severity: icon
        ? [...icon.classList].filter((c) => c.startsWith('fs-notice-')).map((c) => c.slice('fs-notice-'.length)).join(' ')
        : null,
      message: msgs[0] || null,
      line: num(tb, '.notice-location-line-number'),
      col: num(tb, '.notice-location-column-number'),
      detail: msgs.slice(1),
      text: (tb.innerText || '').replace(/\s+/g, ' ').trim(),
    };
  };
  // The panel expands only its first ten notices; the rest stay collapsed behind
  // `.notice-expand-button` and their line:column is not in the DOM until they are expanded
  // (check 16: 15 notices, 5 of them without a position until expanded).
  H.expand = async () => {
    let n = 0;
    for (let i = 0; i < 10; i++) {
      const buttons = [...document.querySelectorAll('.notices-container .notice-expand-button')];
      if (!buttons.length) break;
      buttons.forEach((b) => b.click());
      n += buttons.length;
      await new Promise((r) => setTimeout(r, 300));
    }
    return n;
  };
  H.read = async () => {
    const c = document.querySelector('.notices-container');
    if (!c) return { paneOpen: false, expanded: 0, sets: [], raw: '' };
    const expanded = await H.expand();
    return {
      paneOpen: true,
      expanded,
      sets: [...c.querySelectorAll('.element-notice-set-container')].map((s) => ({
        element: (s.querySelector('.element-notice-title')?.textContent || '').trim(),
        subtitle: (s.querySelector('.element-notice-subtitle')?.textContent || '').replace(/\s+/g, ' ').trim(),
        notices: [...s.querySelectorAll('table.feature-script-notice-table')].map(readTable),
        text: (s.innerText || '').trim(),
      })),
      raw: (c.innerText || '').trim(),
    };
  };
  H.openPane = () => {
    if (document.querySelector('.notices-container')) return 'open';
    const b = document.querySelector('.notice-pane-toggle-button');
    if (!b) return 'no-toggle';
    b.click();
    return 'clicked';
  };

  // ---- one compile job ----
  // Sets the buffer to `text` exactly (the file's bytes, nothing appended) and reports progress.
  // A locked page is read, never edited (a document of the corpus: `driver.mjs` observeStudio).
  H.lock = () => {
    H.locked = true;
    return true;
  };
  H.start = (text) => {
    if (H.locked) throw new Error('refused: this page is locked for reading; its buffer is never set');
    const ed = editor();
    if (!ed) throw new Error('no Feature Script editor on this page');
    const job = (H.job = {
      id: ++H.seq,
      t0: now(),
      srcBytes: new TextEncoder().encode(text).length,
      srcHead: text.slice(0, Math.min(60, text.length)),
      outBefore: H.ws.out.length,
      inBefore: H.ws.in.length,
      text,
      // The buffer already holds this text: its notices are on show only when its compile
      // finished (`settledText`); after an unfinished one they are the previous buffer's.
      unchanged: ed.getValue() === text && H.settledText === text,
    });
    job.stale = !job.unchanged && ed.getValue() === text;
    if (!job.unchanged && !job.stale) ed.setValue(text, -1);
    job.bufEqual = ed.getValue() === text;
    return { id: job.id, unchanged: job.unchanged, stale: job.stale, bufEqual: job.bufEqual, lines: ed.session.getLength() };
  };
  H.poll = (quietMs) => {
    const J = H.job;
    if (!J) return { phase: 'no-job' };
    const t = now();
    const outs = H.ws.out.slice(J.outBefore);
    const ins = H.ws.in.slice(J.inBefore);
    const req = outs.find((o) => o.head && o.head.includes(J.srcHead));
    const reqAt = req ? req.t : null;
    const after = reqAt == null ? [] : ins.filter((i) => i.t > reqAt);
    // End of the compile transaction. After the editor has acknowledged the echo of the edit (its
    // next outgoing frame, about 83 bytes) the replies are: a frame of about 49 bytes, the symbol
    // table, the notices, one of about 83 or 185 bytes, and a final one of about 19 bytes. The
    // main reply's latency varies from 0.25 s to over 2.5 s, so a quiet window alone read the
    // previous buffer's notices twice (checks 11b and 12, 2026-12-07); the final frame is the signal.
    const ack = reqAt == null ? null : outs.find((o) => o.t > reqAt);
    const post = ack ? ins.filter((i) => i.t > ack.t) : [];
    const i49 = post.findIndex((f) => f.size >= 40 && f.size <= 60);
    const end = i49 < 0 ? null : post.slice(i49 + 2).find((f) => f.size <= 30);
    const endAt = end ? end.t : null;
    const lastPost = post.length ? post[post.length - 1].t : null;
    let phase = 'waiting-request';
    if (J.unchanged) phase = 'unchanged';
    else if (endAt != null) {
      phase = t - endAt < quietMs ? 'settling' : 'settled';
      if (phase === 'settled') H.settledText = J.text;
    }
    else if (reqAt != null) phase = post.length && t - lastPost >= 3000 ? 'quiet' : 'compiling';
    return {
      phase,
      elapsed: Math.round(t - J.t0),
      requestAfterMs: reqAt == null ? null : Math.round(reqAt - J.t0),
      endAfterMs: endAt == null ? null : Math.round(endAt - J.t0),
      replies: after.length,
      outFrames: outs.length,
      inFrames: ins.length,
      sinceEndMs: endAt == null ? null : Math.round(t - endAt),
      errorBubble: bubbleText(),
      // the frame sizes of this job (ms after the set : bytes), for the record
      frames: { out: outs.map((o) => [Math.round(o.t - J.t0), o.size]), in: ins.map((i) => [Math.round(i.t - J.t0), i.size]) },
    };
  };

  // ---- REST with the session's own cookies (same origin), as the app does it ----
  const getCookie = (name) => {
    const parts = `; ${document.cookie}`.split(`; ${name}=`);
    return parts.length === 2 && parts.pop().split(';').shift();
  };
  const isWrite = (m) => !/^(GET|HEAD)$/.test(String(m).toUpperCase());
  H.allowsWrite = (url) => {
    const did = String(H.cfg.verifyDid || '');
    return !!did && new RegExp(`/(documents|elements|featurestudios|partstudios)/d/${did}[/:?]`).test(String(url));
  };
  // Async on purpose: `evaluate` calls are capped at a few seconds; poll `H.restResult(id)`.
  H.rest = (id, method, url, body) => {
    const R = (H.rest[id] = { done: false });
    (async () => {
      try {
        if (isWrite(method) && !H.allowsWrite(url)) throw new Error(`refused: ${method} outside the verification document: ${url}`);
        const headers = { Accept: 'application/json' };
        if (isWrite(method)) {
          const xs = await (await fetch('/api/clientinfo/xsrf', { credentials: 'include' })).json();
          headers['Content-Type'] = 'application/json;charset=utf-8';
          headers[xs.xsrfHeaderName] = getCookie(xs.xsrfTokenName);
        }
        const r = await fetch(url, { method, headers, credentials: 'include', body: body === undefined ? undefined : JSON.stringify(body) });
        R.status = r.status;
        R.headers = Object.fromEntries(['on-version', 'x-api-version', 'x-rate-limit-remaining', 'content-type'].map((k) => [k, r.headers.get(k)]));
        R.text = await r.text();
      } catch (e) {
        R.error = String(e);
      }
      R.done = true;
    })();
    return id;
  };
  H.restResult = (id) => H.rest[id] || null;

  H.status = () => ({
    url: location.href,
    title: document.title,
    editor: !!editor(),
    paneOpen: !!document.querySelector('.notices-container'),
    signedInAs: (document.body.innerText || '').includes(H.cfg.accountName) ? H.cfg.accountName : null,
    buffers: editor() ? editor().getValue().length : 0,
  });
  return 'installed';
}
