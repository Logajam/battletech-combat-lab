// REPORT A PROBLEM (the owner, 2026-12-11: "Report a problem button disappeared when we changed the front page look. It needs to come back.
// Preferably with as much automation of data collection as we can manage to put into the github issue report."). Shared by the Lab's front
// page (index.html: the button on the info line, the Menu item, the Viewer's bar) and the play page (play.html: Menu > Game > Report a problem).
// It builds the address of a NEW GitHub issue with its text filled in; nothing is sent until the player presses Submit on GitHub. A player with no
// GitHub account copies the same report or saves it as a file (text, copy, download) and sends it another way.
//
// WHAT IT COLLECTS is about the program and the device, never the player: the build (build.json), the page's address WITHOUT its query or
// hash (a ?join= code rides there), the browser and system read from the user agent, an app's built-in browser, screen and window size,
// touch, the game mode (local or online), the last errors the page met, and what the calling page adds (seeds, turn, phase). No names,
// account keys or ids, language, time zone or location. Error text has any web address cut to its path for the same reason.
//
// SIZE: GitHub refuses a new-issue address much past 8 KB, so the text is cut to fit (MAX_URL); what does not fit goes in a file the player
// downloads and drags into the issue (the game file on the play page, the run file in the Lab, the diagnostic log).
// Loaded early on both pages: from then on it keeps the page's last few errors.
"use strict";
// RENAME (the owner, 2026-12-15: remove every vestige of "Combat Lab"): this browser's saved settings moved from "combatlab.*" to
// "battlerom.*". Copy each old one across once (a newer value is never overwritten), then drop the old. Runs first on both pages.
(function () {
  try {
    const old = [];
    for (let i = 0; i < localStorage.length; i++) { const k = localStorage.key(i); if (k && k.startsWith("combatlab.")) old.push(k); }
    for (const k of old) {
      const n = "battlerom." + k.slice(10);
      if (localStorage.getItem(n) === null) localStorage.setItem(n, localStorage.getItem(k));
      localStorage.removeItem(k);
    }
  } catch (e) { /* storage blocked: nothing to move */ }
})();
(function () {
  const ISSUES = "https://github.com/Logajam/battletech-combat-lab/issues/new";
  const MAX_URL = 7000;
  const errors = [];
  const scrub = (s) => String(s == null ? "" : s).replace(/(https?:\/\/[^\s?#"'<>]+)[?#][^\s"'<>]*/g, "$1").replace(/\s+/g, " ").trim();
  function keep(text) {
    text = scrub(text).slice(0, 220); if (!text) return;
    const last = errors[errors.length - 1];
    if (last && last.text === text) { last.n++; return; }
    errors.push({ at: Date.now(), text, n: 1 });
    if (errors.length > 12) errors.shift();
  }
  const T0 = Date.now();
  addEventListener("error", (e) => keep(`${e.message || "error"} @${String(e.filename || "").split("/").pop().split(/[?#]/)[0] || "?"}:${e.lineno || "?"}`));
  addEventListener("unhandledrejection", (e) => keep(`promise: ${(e.reason && e.reason.message) || e.reason}`));
  const ce = console.error;
  console.error = function () {
    try { keep("console: " + Array.from(arguments).map((a) => (a && a.message) || (typeof a === "string" ? a : (() => { try { return JSON.stringify(a); } catch (x) { return String(a); } })())).join(" ")); } catch (x) { /* never break the page */ }
    return ce.apply(this, arguments);
  };

  // ---- the browser and the system, from the user agent (the full string is added too: it names software, not the person)
  function browser() {
    const ua = navigator.userAgent || "";
    const ver = (re) => { const m = ua.match(re); return m ? (m[1] || m[2] || "").replace(/_/g, ".") : ""; };
    let name = "unknown browser", v = "";
    for (const [re, n] of [[/EdgA?\/([\d.]+)|EdgiOS\/([\d.]+)/, "Edge"], [/SamsungBrowser\/([\d.]+)/, "Samsung Internet"], [/OPR\/([\d.]+)|OPiOS\/([\d.]+)/, "Opera"],
      [/Firefox\/([\d.]+)|FxiOS\/([\d.]+)/, "Firefox"], [/CriOS\/([\d.]+)/, "Chrome (iOS)"], [/Chrome\/([\d.]+)/, "Chrome"], [/Version\/([\d.]+).*Safari/, "Safari"]]) {
      if (re.test(ua)) { name = n; v = ver(re); break; }
    }
    let os = "unknown system";
    if (/Android/.test(ua)) os = "Android " + ver(/Android ([\d.]+)/);
    else if (/iPhone/.test(ua)) os = "iPhone, iOS " + ver(/OS ([\d_]+)/);
    else if (/iPad/.test(ua)) os = "iPad, iPadOS " + ver(/OS ([\d_]+)/);
    else if (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1) os = "iPad (asking for the desktop site)";
    else if (/Windows NT/.test(ua)) os = "Windows NT " + ver(/Windows NT ([\d.]+)/);
    else if (/Mac OS X/.test(ua)) os = "macOS " + ver(/Mac OS X ([\d_.]+)/);
    else if (/CrOS/.test(ua)) os = "ChromeOS";
    else if (/Linux/.test(ua)) os = "Linux";
    return { name: v ? `${name} ${v.split(".").slice(0, 2).join(".")}` : name, os, ua };
  }
  // an app's built-in browser (coi.js knows them on the website; the same list here for the desktop Lab and a page in a frame)
  function inApp() {
    try { if (window.BTINAPP) return window.BTINAPP.app; } catch (e) { /* none */ }
    try { if (window.parent !== window && window.parent.BTINAPP) return window.parent.BTINAPP.app; } catch (e) { /* another site's frame */ }
    const ua = navigator.userAgent || "";
    if (/Messenger|MessengerForiOS|MessengerLite|Orca-Android/i.test(ua)) return "Messenger";
    if (/Instagram/i.test(ua)) return "Instagram";
    if (/FBAN|FBAV|FB_IAB|FBIOS|FB4A/.test(ua)) return "Facebook";
    if (/MicroMessenger/i.test(ua)) return "WeChat";
    if (/\bLine\//.test(ua)) return "LINE";
    if (/Snapchat/i.test(ua)) return "Snapchat";
    if (/musical_ly|BytedanceWebview|TikTok/i.test(ua)) return "TikTok";
    if (/LinkedInApp/i.test(ua)) return "LinkedIn";
    if (/; wv\)/.test(ua) && /Android/.test(ua)) return "an Android app's browser";
    return "";
  }
  // the build: build.json on the website (tools/build_web_lab.py); the desktop Lab has none
  let build = null;
  function loadBuild() {
    if (build) return Promise.resolve(build);
    return fetch("build.json", { cache: "no-store" }).then((r) => (r.ok ? r.json() : null)).catch(() => null).then((j) => (build = j || { build: window.LAB_WASM ? "unknown" : "desktop program" }));
  }
  loadBuild();
  const mq = (q) => { try { return matchMedia(q).matches; } catch (e) { return false; } };
  function facts(extra) {
    const b = browser(), app = inApp(), bl = build || {};
    const vv = window.visualViewport;
    const rows = [
      ["Build", bl.build ? `${bl.build}${bl.updated ? " (" + bl.updated + ")" : ""}` : "not known yet"],
      ["Page", location.origin + location.pathname + (location.search ? "  (with a query, left out)" : "")],
      ["Engine", window.LAB_WASM ? "in the browser" : window.LAB_DEMO ? "demo page" : "desktop program"],
      ["Browser", b.name + (app ? `, inside ${app}` : "")],
      ["System", b.os],
      ["Screen", `${screen.width}x${screen.height}, window ${innerWidth}x${innerHeight}${vv ? `, visible ${Math.round(vv.width)}x${Math.round(vv.height)}` : ""}, pixel ratio ${devicePixelRatio}, ${innerWidth >= innerHeight ? "landscape" : "upright"}`],
      ["Input", `${navigator.maxTouchPoints > 0 ? `touch (${navigator.maxTouchPoints} points)` : "no touch"}${mq("(pointer: fine)") ? ", mouse" : ""}`],
      ["Installed app", mq("(display-mode: standalone)") ? "yes" : "no"],
      ["Isolated (shared memory)", window.crossOriginIsolated ? "yes" : "no"],
      ["Open for", `${Math.round((Date.now() - T0) / 1000)} s`],
    ].concat(extra || []);
    return rows;
  }
  function errorLines() {
    return errors.map((e) => `- ${Math.round((e.at - T0) / 1000)} s: ${e.text}${e.n > 1 ? ` (x${e.n})` : ""}`);
  }
  // the issue's text: the player's part first, then the details as a list; the long parts are dropped first when the address would be too long
  function body(opts) {
    const o = opts || {};
    const head = o.kind === "idea"
      ? "**What would you like to see?**\n\n(Describe it.)\n"
      : `**What happened?**\n\n(Describe what you saw and what you expected.)\n\n**What were you doing just before?**\n\n(For example: moving a unit, firing, joining a game.)\n${o.attach ? `\n**Files**\n\n${o.attach}\n` : ""}`;
    const rows = facts(o.extra).map(([k, v]) => `| ${k} | ${String(v).replace(/\|/g, "/").replace(/\n/g, " ")} |`);
    const details = `\n---\n*Filled in by BattleROM. Edit anything; nothing personal is included.*\n\n| | |\n|---|---|\n${rows.join("\n")}\n`;
    const errs = o.kind === "idea" ? [] : errorLines();
    const more = [].concat(o.more || []).filter(Boolean).map((m) => `\n${m}\n`);   // blocks, the most useful first: cut from the end
    const ua = `\n<details><summary>User agent</summary>\n\n${browser().ua}\n</details>\n`;
    const parts = { errs: errs.slice(), more, ua };   // cut in this order when the address is too long: the extra block, the user agent, the oldest errors
    const errBlock = () => {
      if (o.kind === "idea") return "";
      if (!errs.length) return "\n**Recent errors on this page:** none\n";
      if (!parts.errs.length) return "\n**Recent errors on this page:** left out (too long for the address)\n";
      const cut = errs.length - parts.errs.length;
      return `\n**Recent errors on this page**\n\n${parts.errs.join("\n")}${cut ? `\n- (${cut} older left out)` : ""}\n`;
    };
    return { parts, make: () => head + details + errBlock() + parts.more.join("") + (parts.cut ? "\n(More details did not fit: they are in the file to attach.)\n" : "") + parts.ua };
  }
  function url(opts) {
    const o = opts || {};
    const title = o.title || (o.kind === "idea" ? "Suggestion: " : "Problem: ");
    const { parts, make } = body(o);
    const build_ = () => `${ISSUES}?title=${encodeURIComponent(title)}&body=${encodeURIComponent(make())}`;
    let u = build_();
    while (u.length > MAX_URL && parts.more.length) { parts.more.pop(); parts.cut = true; u = build_(); }
    if (u.length > MAX_URL) { parts.ua = ""; u = build_(); }
    while (u.length > MAX_URL && parts.errs.length) { parts.errs.shift(); u = build_(); }
    return u;
  }
  // NO GITHUB ACCOUNT (the owner, 2026-12-11: "Add fallback"): a pre-filled issue only works for a player signed in to GitHub, and most beta players
  // are not. The same report as plain text, whole (nothing cut to fit an address), to copy or save as a file and send the way they like.
  function text(opts) {
    const o = Object.assign({}, opts || {});
    const title = o.title || (o.kind === "idea" ? "Suggestion: " : "Problem: ");
    if (o.attach) o.attach = "(If you saved a file, such as the game file, send it along with this report.)";
    return `BattleROM ${o.kind === "idea" ? "suggestion" : "problem report"}\nTitle: ${title}\n\n` + body(o).make();
  }
  function copy(t) {
    const old = () => {
      try {
        const ta = document.createElement("textarea");
        ta.value = t; ta.setAttribute("readonly", ""); ta.style.cssText = "position:fixed;left:-9999px;top:0;opacity:0";
        document.body.appendChild(ta); ta.select(); const ok = document.execCommand("copy"); ta.remove(); return ok;
      } catch (e) { return false; }
    };
    try { if (navigator.clipboard && window.isSecureContext) return navigator.clipboard.writeText(t).then(() => true, () => old()); } catch (e) { /* the old way */ }
    return Promise.resolve(old());
  }
  function download(t, name) {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([t], { type: "text/plain" }));
    a.download = name || `battlerom-report-${new Date().toISOString().slice(0, 16).replace(/[:T]/g, "-")}.txt`;
    document.body.appendChild(a); a.click(); a.remove();
    setTimeout(() => URL.revokeObjectURL(a.href), 4000);
  }
  window.BUGREPORT = { url, text, copy, download, facts, errors: () => errors.slice(), ready: loadBuild, ISSUES };
})();
