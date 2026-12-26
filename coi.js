// Loaded first by the browser build's pages: if the page is not cross-origin isolated yet, install coi-sw.js and reload
// once, so that the play worker can have a shared buffer. Where the host already sends the headers (or the browser cannot
// run a service worker) it does nothing; Play then says why it cannot start.
//
// IN-APP BROWSERS (the owner, 2026-12-11: a game link sent in Facebook Messenger opened in Messenger's own browser, the front
// page worked but the play page could not start; "Id just go for the prompt to use a real browser"): the browser built into
// an app (Messenger, Facebook, Instagram and the like) often cannot run the service worker, so the page never gets the
// shared buffer a battle needs. Such a browser is known by its user agent; when the page is still not isolated there and
// the service worker cannot help (none, refused, or already tried), a notice asks the player to open the page in the
// phone's own browser: a button that opens it in Chrome (Android), the steps for the app's menu, and the link to copy.
// The front page's link is the page itself (a ?join= code goes with it); the play page's is the Lab's front page, because
// a battle set up here lives in this browser's storage and cannot travel to another browser.
"use strict";
(function () {
  const ua = navigator.userAgent || "";
  function inAppName() {
    if (/Messenger|MessengerForiOS|MessengerLite|Orca-Android/i.test(ua)) return "Messenger";
    if (/Instagram/i.test(ua)) return "Instagram";
    if (/FBAN|FBAV|FB_IAB|FBIOS|FB4A/.test(ua)) return "Facebook";
    if (/MicroMessenger/i.test(ua)) return "WeChat";
    if (/\bLine\//.test(ua)) return "LINE";
    if (/Snapchat/i.test(ua)) return "Snapchat";
    if (/musical_ly|BytedanceWebview|TikTok/i.test(ua)) return "TikTok";
    if (/LinkedInApp/i.test(ua)) return "LinkedIn";
    if (/; wv\)/.test(ua) && /Android/.test(ua)) return "this app";   // an Android app's built-in browser of any other kind
    return "";
  }
  const app = inAppName();
  function link() {
    return /play\.html$/i.test(location.pathname) ? new URL("index.html", location.href).href : location.href;
  }
  function esc(s) { return String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c])); }
  let pending = false;
  function notice() {   // shown again after Close when Play is pressed (engine.js playStart)
    if (pending || window.crossOriginIsolated || document.getElementById("inapp-notice")) return;
    pending = true;
    const show = () => {
      pending = false;
      const href = link(), android = /Android/i.test(ua);
      const u = new URL(href);
      const chrome = "intent://" + u.host + u.pathname + u.search + u.hash + "#Intent;scheme=https;package=com.android.chrome;S.browser_fallback_url=" + encodeURIComponent(href) + ";end";
      const box = document.createElement("div");
      box.id = "inapp-notice";
      box.setAttribute("role", "dialog");
      box.style.cssText = "position:fixed;left:0;right:0;top:0;z-index:10000;padding:12px 14px;background:#f4ecd0;color:#1a1a1a;border-bottom:2px solid #1a1a1a;box-shadow:0 6px 18px rgba(0,0,0,.35);font:15px/1.4 system-ui,sans-serif";
      const btn = "display:inline-block;margin:8px 8px 0 0;padding:7px 12px;border:1px solid #1a1a1a;border-radius:4px;background:#fff;color:#1a1a1a;font:inherit;text-decoration:none;cursor:pointer";
      box.innerHTML =
        `<b>Open BattleROM in your phone's browser</b>` +
        `<div style="margin-top:4px">Battles can't run inside ${esc(app)}'s built-in browser. You can look around here, but to play, open this page in Chrome, Safari or your usual browser.</div>` +
        `<div style="margin-top:4px">${android ? "Press Open in Chrome below, or" : "Tap the menu button (⋯ or the share icon) and choose to open in your browser, or"} copy the link and paste it into your browser.</div>` +
        `<input readonly value="${esc(href)}" style="display:block;width:100%;box-sizing:border-box;margin-top:8px;padding:5px;font:13px monospace">` +
        (android ? `<a href="${esc(chrome)}" style="${btn};font-weight:bold">Open in Chrome</a>` : "") +
        `<button type="button" data-x="copy" style="${btn}">Copy link</button>` +
        `<button type="button" data-x="close" style="${btn}">Close</button>`;
      const field = box.querySelector("input");
      field.addEventListener("focus", () => field.select());
      box.querySelector('[data-x="copy"]').addEventListener("click", (e) => {
        const done = () => { e.target.textContent = "Link copied"; };
        const fallback = () => { field.focus(); field.select(); try { if (document.execCommand("copy")) done(); } catch (err) { /* the player copies it by hand */ } };
        if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(href).then(done, fallback); else fallback();
      });
      box.querySelector('[data-x="close"]').addEventListener("click", () => box.remove());
      document.body.appendChild(box);
    };
    if (document.body) show(); else document.addEventListener("DOMContentLoaded", show);
  }
  window.BTINAPP = app ? { app, notice } : null;
  if (window.crossOriginIsolated) return;
  if (!("serviceWorker" in navigator) || !window.isSecureContext) { if (app) notice(); return; }
  let tried = false;
  try { tried = sessionStorage.getItem("coi_tried") === "1"; } catch (e) { /* storage off */ }
  if (tried) { if (app) notice(); return; }
  navigator.serviceWorker.register("coi-sw.js").then((reg) => {
    const go = () => { try { sessionStorage.setItem("coi_tried", "1"); } catch (e) { /* storage off */ } location.reload(); };
    if (reg.active && !navigator.serviceWorker.controller) go();
    else if (!reg.active) reg.addEventListener("updatefound", () => reg.installing && reg.installing.addEventListener("statechange", (ev) => { if (ev.target.state === "activated") go(); }));
    else if (app) notice();   // a service worker already controls the page and it is still not isolated: this browser will not isolate it
  }).catch(() => { if (app) notice(); });   // no service worker: Play says so, and an in-app browser shows the notice
})();
