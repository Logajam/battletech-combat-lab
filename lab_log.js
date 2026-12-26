// BATTLEROM DIAGNOSTIC LOG (the owner, 2026-12-05: "How can we get a log of what exactly is happening ... I can give to you?").
// Always on, kept in memory only (the last 6000 lines), sent nowhere: Menu > "Diagnostic log: download" saves it as a text file to hand over.
// It answers the questions a bug like "the list springs back to the top" raises: WHAT moved (every scroll position, with the time), WHO redrew
// (every redraw of the team lists, the picker and the drop-downs, with the function that called it), WHEN a timer or a message from the other
// player fired, and what the player was doing at that moment (touches, wheel, focus). A line that says JUMP is a scroll position that went back
// up with no touch or wheel in the 400 ms before it: the thing to look at. Nothing private is written: no account keys or ids, no URLs beyond
// the address without its query. This file is loaded FIRST (it wraps the timers before anything else starts them).
"use strict";
(function () {
  const MAX = 6000, T0 = Date.now(), lines = [];
  let lastInput = 0, lastNote = "";
  const stamp = () => String(Date.now() - T0).padStart(7, " ");
  function add(kind, text) {
    lines.push(`${stamp()} ${kind.padEnd(8)} ${text}`);
    if (lines.length > MAX) lines.splice(0, 1000);
  }
  // the callers of a function, short: "drawTeams < applySetup < applyIncoming"
  function who() {
    const st = (new Error().stack || "").split("\n").slice(3, 8);
    return st.map((l) => { const m = l.match(/at (?:async )?([^\s(]+)?.*?([\w.]+\.js):(\d+)/); return m ? `${m[1] && m[1] !== "Object.<anonymous>" ? m[1] : "?"}@${m[2]}:${m[3]}` : ""; }).filter(Boolean).join(" < ");
  }
  // for the page's own code: LOG("what happened", "details")
  window.LOG = (kind, text) => { lastNote = kind; add(kind, `${text || ""}${who() ? "  [" + who() + "]" : ""}`); };

  // ---- timers: every interval when it is made; a timeout only when it is long (a short one is plumbing)
  const si = window.setInterval, st = window.setTimeout;
  window.setInterval = function (fn, ms) { add("interval", `every ${ms} ms  [${who()}]`); return si.apply(this, arguments); };
  window.setTimeout = function (fn, ms) { if (ms >= 800) add("timeout", `${ms} ms  [${who()}]`); return st.apply(this, arguments); };

  // ---- network: the address without its query
  const f0 = window.fetch;
  if (f0) window.fetch = function (input) {
    let u = ""; try { const x = new URL(typeof input === "string" ? input : input.url, location.href); u = x.origin + x.pathname; } catch (e) { u = "?"; }
    add("fetch", u); return f0.apply(this, arguments).then((r) => { add("fetched", `${r.status} ${u}`); return r; }, (e) => { add("fetched", `FAILED ${u}: ${e.message}`); throw e; });
  };
  window.addEventListener("error", (e) => add("ERROR", `${e.message} @${(e.filename || "").split("/").pop()}:${e.lineno}`));
  window.addEventListener("unhandledrejection", (e) => add("ERROR", `promise: ${e.reason && e.reason.message || e.reason}`));

  // ---- what the player does
  const idOf = (n) => (n && (n.id ? "#" + n.id : (n.tagName || "?").toLowerCase() + (n.className && typeof n.className === "string" ? "." + n.className.split(" ")[0] : ""))) || "-";
  const input = (kind) => (e) => { lastInput = Date.now(); add("input", `${kind} ${idOf(e.target)}`); };
  for (const k of ["pointerdown", "pointerup", "pointercancel", "touchstart", "touchend", "touchcancel", "keydown"]) document.addEventListener(k, input(k), true);
  let wheelAt = 0;
  document.addEventListener("wheel", (e) => { lastInput = Date.now(); if (Date.now() - wheelAt > 400) { wheelAt = Date.now(); add("input", `wheel ${idOf(e.target)} dy=${Math.round(e.deltaY)}`); } }, { capture: true, passive: true });
  for (const k of ["focusin", "focusout", "change"]) document.addEventListener(k, (e) => add("focus", `${k} ${idOf(e.target)}`), true);
  for (const k of ["resize", "orientationchange", "visibilitychange", "focus", "blur", "pageshow", "pagehide", "online", "offline"]) window.addEventListener(k, () => add("window", `${k} ${innerWidth}x${innerHeight} vv=${window.visualViewport ? Math.round(visualViewport.width) + "x" + Math.round(visualViewport.height) : "-"} ${document.visibilityState}`));

  // ---- scrolling: every container's position, and a JUMP when it goes back up on its own
  const last = new WeakMap(), pend = new WeakMap();
  document.addEventListener("scroll", (e) => {
    const t = e.target === document ? document.scrollingElement : e.target; if (!t || t.scrollTop === undefined) return;
    const prev = last.get(t) || { top: 0, left: 0 };
    const jump = prev.top - t.scrollTop >= 60 && Date.now() - lastInput > 400;
    if (jump) add("JUMP", `${idOf(t)} scrollTop ${prev.top} -> ${t.scrollTop} with no touch or wheel in the last 400 ms; last note: ${lastNote || "none"}`);
    last.set(t, { top: t.scrollTop, left: t.scrollLeft });
    if (pend.get(t)) return;
    pend.set(t, st(() => { pend.set(t, 0); add("scroll", `${idOf(t)} top=${t.scrollTop} left=${t.scrollLeft}`); }, 150));
  }, { capture: true, passive: true });

  // ---- after the page is up: the page's own redraws, the connection, the DOM that gets rebuilt, a once-a-second look
  window.addEventListener("load", () => {
    for (const name of ["drawTeams", "drawBrowser", "drawAddTo", "drawStrip", "selectTeam", "applySetup", "save", "openPicker", "closePicker", "placePicker", "addUnits", "setTeamCount", "drawBoards", "drawOptions", "drawZones"]) {
      const f = window[name]; if (typeof f !== "function" || f.__logged) continue;
      const w = function () { lastNote = name; add("call", `${name}  [${who()}]`); return f.apply(this, arguments); };
      w.__logged = true; window[name] = w;
    }
    const P = window.OnlinePeer && window.OnlinePeer.prototype;
    if (P) {
      const emit = P.emit, send = P.send;
      P.emit = function (m) { add("net-in", `${m && m.t}${m && m.state ? " " + m.state : ""}`); return emit.apply(this, arguments); };
      P.send = function (m) { add("net-out", `${m && m.t}`); return send.apply(this, arguments); };
    }
    const watch = (id, opts) => { const n = document.getElementById(id); if (!n) return; new MutationObserver((rs) => add("DOM", `${id} ${rs.map((r) => r.type === "childList" ? `+${r.addedNodes.length}/-${r.removedNodes.length}` : "attr " + r.attributeName).join(" ")}`)).observe(n, opts); };
    for (const id of ["ub-source", "ub-addto", "team-chips", "teams"]) watch(id, { childList: true });
    for (const id of ["picker", "online-box", "cu-wrap", "ub-lib"]) watch(id, { attributes: true, attributeFilter: ["hidden", "class"] });
    for (const id of ["ub-list", "cu-list"]) { const t = document.getElementById(id); if (t && t.tBodies[0]) new MutationObserver((rs) => add("DOM", `${id} rows ${rs.map((r) => `+${r.addedNodes.length}/-${r.removedNodes.length}`).join(" ")}`)).observe(t.tBodies[0], { childList: true }); }
    // once a second, when something differs: where everything is scrolled, and what has the focus
    let snap = "";
    si.call(window, () => {
      const g = (id) => { const n = document.getElementById(id); return n ? `${id}=${n.scrollTop}/${n.scrollLeft}` : ""; };
      const lists = [...document.querySelectorAll(".list, .picker-body, .chips")].map((n) => `${idOf(n)}=${n.scrollTop}/${n.scrollLeft}`).join(" ");
      const ae = document.activeElement, src = document.getElementById("ub-source");
      const teams = typeof lab !== "undefined" && lab.teams ? lab.teams.map((t) => `${t.name}:${t.units.length}`).join(",") : "-";      // a unit that appears by itself shows here
      const s = `teams=[${teams}] viewing=${typeof lab !== "undefined" ? lab.cur : "-"} addTo=${typeof lab !== "undefined" ? lab.addTo : "-"} ${g("page-units")} ${lists} doc=${document.scrollingElement.scrollTop} focus=${idOf(ae)} source=${src ? src.value : "-"} picker=${document.getElementById("picker") && !document.getElementById("picker").hidden ? "open" : "closed"}`;
      if (s !== snap) { snap = s; add("look", s); }
    }, 1000);
    add("start", `${location.origin + location.pathname}  ${innerWidth}x${innerHeight} dpr=${devicePixelRatio} touch=${navigator.maxTouchPoints}`);
  });

  // ---- handing it over
  function report() {
    const ON = window.__online || {};
    const head = [`BATTLEROM DIAGNOSTIC LOG  ${new Date().toISOString()}`, `page: ${location.origin + location.pathname}`, `agent: ${navigator.userAgent}`,
      `screen: ${innerWidth}x${innerHeight} dpr=${devicePixelRatio} touch=${navigator.maxTouchPoints}`,
      `online: ${ON.on ? `connected as ${ON.role}, link ${ON.peer && ON.peer.state}` : "not connected"}  ready: me=${!!ON.meReady} them=${!!ON.peerReady}`,
      `accounts linked: Mordel=${!!(localStorage.getItem("battlerom.mordel.key"))} MekBay=${!!(localStorage.getItem("battlerom.mekbay.id"))}`,
      `lines: ${lines.length} (time in ms since the page opened)`, ""];
    return head.concat(lines).join("\n");
  }
  window.LOG.report = report;
  window.LOG.download = () => {
    const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([report()], { type: "text/plain" })); a.download = `battlerom-log-${Date.now()}.txt`;
    document.body.appendChild(a); a.click(); a.remove(); st(() => URL.revokeObjectURL(a.href), 5000);
  };
  window.LOG.copy = async () => { try { await navigator.clipboard.writeText(report()); return true; } catch (e) { return false; } };
})();
