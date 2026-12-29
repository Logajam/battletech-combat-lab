// ONLINE PLAY (P6; the owner, 2026-12-01: "going multiplayer online is our next actual goal"). The connection layer, shared by the Lab page
// (lobby: names, shared Units tab, Ready) and the play page (the game itself, reconnecting). Plain script, no page markup needed: the
// connect window builds its own.
//
// HOW TWO MACHINES TALK: a WebRTC data channel (ordered, reliable). With no server of ours the two players trade ONE CODE EACH, pasted or
// opened from a link: the host's code holds the offer, the guest's reply holds the answer; a public STUN server (Cloudflare's, Google's as a
// spare) only tells each side its own address, no game data passes through it. Some networks (many mobile carriers, strict offices) block a
// direct link; a relay is a later step (PROJECT_MAP P6: a Cloudflare Worker).
//
// WHAT THEY SAY: lobby messages ({t: "hello" | "setup" | "team" | "ready" | "reveal" | "start" | ...}, not kept) and GAME events
// (`sendGame`: numbered, kept, resent after a reconnect: the lockstep of a battle, see play.js). The battle itself is deterministic, so the
// two machines exchange only the answers the players give (engine/core/src/seat_link.rs is the engine-side test of that idea).
"use strict";
(function () {
  // 2 (2026-12-29): units and maps are sent with the setup, never asked for (lab_online.js `say`). A page or program from before cannot join one from after
  const PROTO = 2;
  // AUTOMATIC RECONNECT (P31; the owner, 2026-12-11: "I'd give it only a 5 minute reconnect limit. After that they can reload from a saved game"):
  // after that the manual Reconnect window and a saved game are what is left
  // REJOIN (the owner, 2026-12-12): both players may close everything and come back later: a page that comes back starts its tries afresh, and the relay
  // keeps the game's room a day from its last use (the lobby touches it, TOUCH_MS).
  // RETRY SCHEDULE (the owner, 2026-12-15: "Game in progress. Give up after 15 minutes of retries. Fast retries for the first 2 minutes, slower to the 5
  // minute mark, occasional to 15"). A lost link during a game is tried for 15 minutes, before a game starts for 5, after a finished game not at all
  // (`afterGame`); then the Reconnect button (the same schedule again) and a saved game are what is left. Each window: how often the guest looks for a
  // new offer, how often the host looks for the guest's reply, and how long one host offer waits before the host leaves a fresh one.
  // About 160 relay requests (host) or 120 (guest) for 15 minutes, then none. A connected page sends only the keep-alive (3 an hour during a game).
  const MIN = 60 * 1000;
  const RETRY = [
    { until: 2 * MIN, host: 5000, guest: 5000, offer: 30 * 1000 },     // fast
    { until: 5 * MIN, host: 15000, guest: 15000, offer: 60 * 1000 },     // slower
    { until: 15 * MIN, host: 30000, guest: 30000, offer: 2 * MIN },    // occasional
  ];
  const AUTO_MS = 5 * MIN, GAME_AUTO_MS = 15 * MIN;
  const retryWindow = (ms) => RETRY.find((w) => ms < w.until) || RETRY[RETRY.length - 1];
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const ICE = { iceServers: [{ urls: "stun:stun.cloudflare.com:3478" }, { urls: "stun:stun.l.google.com:19302" }] };
  const enc = new TextEncoder(), dec = new TextDecoder();

  // ---- the relay: a small mailbox (online_relay/) that turns the two long codes into ONE SHORT ROOM CODE. Empty = not set up: the long codes are used.
  // Put the relay's address here once it is online; `?relay=ADDRESS` (and the browser's "battlerom.relay") override it, for trying one.
  const DEFAULT_RELAY = "https://play.battlerom.com";
  // HIJACK GUARD (2026-12-17 hardening): `?relay=ADDRESS` came from the page address, so a link someone else wrote could point every room code and
  // connection offer (which carries the player's network address) at THEIR server. Only the project's own relay and a relay on this machine
  // (localhost / 127.0.0.1, for trying one) are taken from the address or from the stored setting; anything else is ignored, the default relay is
  // used, and the player is told once. The page's content security policy (connect-src) would refuse any other host anyway.
  const relayAllowed = (u) => { try { const x = new URL(u); return x.origin === DEFAULT_RELAY || ((x.protocol === "http:" || x.protocol === "https:") && (x.hostname === "localhost" || x.hostname === "127.0.0.1")); } catch (e) { return false; } };
  let relayWarned = false;
  function relayUrl() {
    let r = new URLSearchParams(location.search).get("relay") || "";
    if (!r) { try { r = localStorage.getItem("battlerom.relay") || ""; } catch (e) { r = ""; } }
    if (r === "off") return "";   // `?relay=off`: no relay, the long codes (the test of that way, and a way round a relay that is down)
    if (r && !relayAllowed(r.replace(/\/+$/, ""))) {
      if (!relayWarned) { relayWarned = true; try { alert("This link asked for the relay at " + r.replace(/^[a-z]+:\/\//i, "").split("/")[0].slice(0, 80) + ", which is not one of BattleROM's. It was ignored and the normal relay is used. To use your own relay, host your own copy of the site (see the project's README)."); } catch (e) { /* no dialogs */ } }
      r = "";
    }
    return (r || DEFAULT_RELAY).replace(/\/+$/, "");
  }
  // METERING (2026-12-15): no custom header, so the browser sends each call as it is, with no extra "may I?" request first (half the relay requests
  // were those). The relay reads the body as JSON whatever its type says.
  const RELAY_TIMEOUT_MS = 15000;
  async function relayCall(method, path, body) {
    // A TIME LIMIT (code review 2026-12-17: no request in the page had one, and the reconnect loop waits for each call in turn, so one dead request
    // held it for as long as the browser cared to wait): 15 s, then the call fails like any other network error and the loop tries again
    const ctl = new AbortController(), timer = setTimeout(() => ctl.abort(), RELAY_TIMEOUT_MS);
    let r, j = null;
    try {
      r = await fetch(relayUrl() + path, { ...(body ? { method, headers: { "content-type": "text/plain" }, body: JSON.stringify(body) } : { method }), signal: ctl.signal });
      try { j = await r.json(); } catch (e) { /* no body */ }
    } finally { clearTimeout(timer); }
    // a busy or broken relay answers with Cloudflare's own page, not ours (the free plan's daily limit, an outage): say so plainly (release A3)
    if (!r.ok && !(j && j.error) && (r.status === 429 || r.status >= 500)) j = { error: "Online play is busy right now. Try again later, or use the long codes." };
    return { ok: r.ok, status: r.status, json: j || {} };
  }
  const isShortCode = (t) => /^[A-Za-z0-9]{4,8}$/.test(String(t || "").trim());

  // ---- the codes: JSON, deflated when the browser can, as URL-safe base64 ("BR1-" deflated, "BR0-" plain)
  const toB64u = (u8) => { let s = ""; for (let i = 0; i < u8.length; i += 8192) s += String.fromCharCode.apply(null, u8.subarray(i, i + 8192)); return btoa(s).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, ""); };
  const fromB64u = (t) => { t = t.replace(/-/g, "+").replace(/_/g, "/"); while (t.length % 4) t += "="; return Uint8Array.from(atob(t), (c) => c.charCodeAt(0)); };
  const MAX_MSG = 8 * 1024 * 1024;   // one message from the other player (a setup with unit files in it is the biggest): anything larger is dropped (paranoia check F4)
  async function pipe(u8, stream) { return new Uint8Array(await new Response(new Blob([u8]).stream().pipeThrough(stream)).arrayBuffer()); }
  // A CODE FROM OUTSIDE IS INFLATED WITH A LIMIT (paranoia check F3, 2026-12-13): a few hundred bytes can inflate to gigabytes, and the code is whatever a
  // stranger left in a room or a friend pasted. Read the stream chunk by chunk and stop past `max` bytes. A real code is a few KB (an SDP offer).
  async function inflateCapped(u8, format, max) {
    const reader = new Blob([u8]).stream().pipeThrough(new DecompressionStream(format)).getReader(), parts = []; let n = 0;
    for (;;) {
      const { done, value } = await reader.read(); if (done) break;
      n += value.length; if (n > max) { reader.cancel().catch(() => {}); throw new Error("That code is far too large to be an online play code."); }
      parts.push(value);
    }
    const out = new Uint8Array(n); let at = 0; for (const p of parts) { out.set(p, at); at += p.length; } return out;
  }
  async function pack(desc) {
    const j = enc.encode(JSON.stringify({ t: desc.type, s: desc.sdp, p: PROTO }));
    try { return "BR1-" + toB64u(await pipe(j, new CompressionStream("deflate-raw"))); } catch (e) { return "BR0-" + toB64u(j); }
  }
  async function unpack(code) {
    code = String(code || "").trim().replace(/\s+/g, "");
    const tag = code.slice(0, 4);
    if (tag !== "BR1-" && tag !== "BR0-") throw new Error("That is not an online play code.");
    let raw = fromB64u(code.slice(4));
    if (tag === "BR1-") raw = await inflateCapped(raw, "deflate-raw", 256 * 1024);
    const o = JSON.parse(dec.decode(raw));
    if (o.p !== PROTO) throw new Error("That code comes from a different version of BattleROM. Both players need the same version: reload the page, or download the program again.");
    return { type: o.t, sdp: o.s };
  }

  class OnlinePeer {
    constructor() {
      this.listeners = []; this.state = "new"; this.pc = null; this.dc = null;
      this.outbox = []; this.gotGame = 0; this.gameQ = []; this.gameWait = [];
      this.lastIn = 0; this.lastTick = 0; this.grace = null; this.beat = null;      // the link's health: see `_wire` (heartbeat) and `_newPc` (grace)
      this.room = null;            // the relay room this link was made through, kept to reconnect through it: {code, role, gen, token (host only), guest (guest only)}
      this.autoActive = false; this.autoUntil = 0; this.autoStop = false; this.left = false; this.peerLeft = false;
      this.keepTrying = false;     // a game is under way: the automatic tries go on for GAME_AUTO_MS, not AUTO_MS (RETRY SCHEDULE, above)
      this.afterGame = false;      // the game is over: a lost link is not tried again by itself (METERING)
      this.roomGone = false;       // the relay no longer has the room (expired, or not ours): only a new room and a saved game are left
      this.onRoom = null;          // called when `room` changes (its gen, the guest's secret): the lobby keeps it in the browser (lab_online.js)
      this.log = [];   // a record of what happened on this connection, for a bug report (play.js: Menu, Online, Download the online log)
    }
    // one line of the record: the time, what it was, and a little data (kept to the last 4000)
    // an event for the log in a short form (code review 2026-12-17: the whole event, a battle step with its board, was kept for 4000 lines on each link)
    static brief(m) { try { const t = JSON.stringify(m); return t.length > 240 ? t.slice(0, 240) + "...(" + t.length + " chars)" : t; } catch (e) { return "?"; } }
    note(what, data) { this.log.push({ ms: Date.now(), what, ...(data || {}) }); if (this.log.length > 4000) this.log.splice(0, 500); }
    on(fn) { this.listeners.push(fn); }
    emit(m) { for (const f of this.listeners) { try { f(m); } catch (e) { console.error(e); } } }
    setState(s) {
      if (this.state === s) return;
      this.note("state", { from: this.state, to: s }); this.state = s; this.emit({ t: "state", state: s });
      if (s === "closed" && this.room && !this.left && !this.afterGame) this._auto();     // a link lost: try to come back through the same room, by itself
    }
    _newPc() {
      if (this.pc) { try { this.pc.close(); } catch (e) { /* already closed */ } }
      this.dc = null;
      const pc = (this.pc = new RTCPeerConnection(ICE));
      // "disconnected" is often a blink that mends itself (a phone changing from wifi to mobile data, a moment of bad signal): it only counts as lost if
      // it lasts 10 s. "failed" and "closed" are final. A link that mends puts the state back to open (2026-12-05: a one-second blink marked a game's
      // link closed for the next ten minutes, though events kept flowing, and the re-sync nag stopped).
      pc.onconnectionstatechange = () => {
        if (pc !== this.pc) return;
        const cs = pc.connectionState;
        clearTimeout(this.grace);
        if (cs === "failed" || cs === "closed") this.setState("closed");
        else if (cs === "disconnected") this.grace = setTimeout(() => { if (pc === this.pc && pc.connectionState === "disconnected") this.setState("closed"); }, 10000);
        else if (cs === "connected" && this.state === "closed" && this.dc && this.dc.readyState === "open") this.setState("open");
      };
    }
    _gathered() {
      return new Promise((res) => {
        const pc = this.pc;
        if (pc.iceGatheringState === "complete") return res();
        const t = setTimeout(res, 6000);
        pc.addEventListener("icegatheringstatechange", () => { if (pc.iceGatheringState === "complete") { clearTimeout(t); res(); } });
      });
    }
    // the HOST's side: a code to give the other player
    async host() {
      this.setState("connecting");
      this._newPc();
      this._wire(this.pc.createDataChannel("game", { ordered: true }));
      await this.pc.setLocalDescription(await this.pc.createOffer());
      await this._gathered();
      return pack(this.pc.localDescription);
    }
    async acceptAnswer(code) { await this.pc.setRemoteDescription(await unpack(code)); }
    // the GUEST's side: the host's code in, a reply code out
    async join(code) {
      const offer = await unpack(code);
      this.setState("connecting");
      this._newPc();
      this.pc.ondatachannel = (e) => this._wire(e.channel);
      await this.pc.setRemoteDescription(offer);
      await this.pc.setLocalDescription(await this.pc.createAnswer());
      await this._gathered();
      return pack(this.pc.localDescription);
    }
    _wire(dc) {
      this.dc = dc;
      dc.onopen = () => { this.lastIn = Date.now(); this.lastTick = Date.now(); this.setState("open"); this._raw({ t: "sync", have: this.gotGame }); this._startBeat(); };
      dc.onclose = () => { if (dc === this.dc) this.setState("closed"); };
      dc.onmessage = (e) => {
        let m = null; if (typeof e.data !== "string" || e.data.length > MAX_MSG) return;
        try { m = JSON.parse(e.data); } catch (err) { return; }
        if (m && m.t === "part") { m = this._part(m); if (!m) return; }
        this._in(m);
      };
    }
    // HEARTBEAT: a link can die without either side being told (a NAT forgets it, a phone sleeps): the data channel stays "open" for minutes and the
    // game just waits. Every 5 s a ping goes out and the other side answers; 20 s with nothing heard marks the link lost, so the Reconnect choice
    // appears. Any message that arrives afterwards (the link mended) marks it open again. A page that was asleep (its timer did not run for
    // 12 s) starts the count again instead of blaming the link.
    // the parts of a long message (`_raw`): the whole message once the last part is here (null before). Parts of one message come in order on this ordered
    // channel; a message that stops half way is dropped when the next one starts, and the total is held to MAX_MSG
    _part(p) {
      if (typeof p.d !== "string" || !(p.n > 0) || !(p.i >= 0) || p.i >= p.n) return null;
      let a = this.parts;
      if (!a || a.id !== p.id) a = this.parts = { id: p.id, n: p.n, next: 0, size: 0, s: [] };
      if (p.i !== a.next) { this.parts = null; return null; }
      a.s.push(p.d); a.next++; a.size += p.d.length;
      if (a.size > MAX_MSG) { this.parts = null; return null; }
      if (a.next < a.n) return null;
      this.parts = null;
      try { return JSON.parse(a.s.join("")); } catch (e) { return null; }
    }
    _startBeat() {
      clearInterval(this.beat);
      this.beat = setInterval(() => {
        const now = Date.now();
        if (!this.dc || this.dc.readyState !== "open") return;
        if (now - this.lastTick > 12000) this.lastIn = now;
        this.lastTick = now;
        this._raw({ t: "ping" });
        if (this.state === "open" && now - this.lastIn > 20000) { this.note("stalled", { silent_ms: now - this.lastIn }); this.setState("closed"); }
      }, 5000);
    }
    // A MESSAGE IS SENT WHOLE OR IN PIECES, NEVER THROWN (code review 2026-12-17): a data channel refuses a message over the other side's limit (Chrome's
    // is 256 KB: the first step of a battle carries the whole board, and a large board is more), and the throw ended the sending of every watcher's stream
    // after it. A long message goes as numbered parts that `_wire` puts together; whatever `send` still refuses is noted, not thrown.
    _raw(m) {
      const dc = this.dc;
      if (!dc || dc.readyState !== "open") return;
      let text;
      try {
        text = JSON.stringify(m);
        const max = (this.pc && this.pc.sctp && this.pc.sctp.maxMessageSize) || 65536, piece = Math.max(1000, Math.floor(Math.min(max, 200000) / 3));   // /3: a character is up to 3 bytes
        if (text.length <= piece) { dc.send(text); return; }
        const id = (this.partId = (this.partId || 0) + 1), n = Math.ceil(text.length / piece);
        for (let i = 0; i < n; i++) dc.send(JSON.stringify({ t: "part", id, i, n, d: text.slice(i * piece, (i + 1) * piece) }));
      } catch (e) { this.note("send-error", { size: text ? text.length : -1, e: String(e && e.message || e) }); }
    }
    // a lobby message (not kept: the lobby sends its whole state again when it needs to)
    send(m) { this._raw(m); }
    // a game event: numbered and kept, so a dropped connection loses nothing
    sendGame(m) { const ev = { ...m, t: "g", n: this.outbox.length }; this.outbox.push(ev); this.note("send", { n: ev.n, ev: OnlinePeer.brief(m), open: !!(this.dc && this.dc.readyState === "open") }); this._raw(ev); }
    _in(m) {
      if (!m || typeof m !== "object") return;
      this.lastIn = Date.now();
      if (this.state === "closed" && this.dc && this.dc.readyState === "open") this.setState("open");      // the link mended
      if (m.t === "ping") { this._raw({ t: "pong" }); return; }
      if (m.t === "pong") return;
      // THE OTHER PLAYER LEFT ON PURPOSE (the owner, 2026-12-19: the one who stayed was locked into a dead game, with a Reconnect that went on for ever): no
      // reconnecting, and the lobby is told, so it can end the online side
      if (m.t === "bye") { this.peerLeft = true; this.autoStop = true; this.note("peer-left"); this.emit({ t: "bye" }); return; }
      if (m.t === "sync") {
        m = { t: "sync", have: Number.isInteger(m.have) && m.have > 0 ? m.have : 0 };
        this.note("sync", { they_have: m.have || 0, i_have: this.gotGame, mine: this.outbox.length });
        // they hold more of MY moves than this page kept (a save older than the last move sent): the two games cannot be put back in step here
        if ((m.have || 0) > this.outbox.length) { this.note("they-are-ahead", { they_have: m.have, mine: this.outbox.length }); this.emit({ t: "ahead", have: m.have, mine: this.outbox.length }); return; }
        for (const ev of this.outbox.slice(m.have || 0)) this._raw(ev); return;
      }
      if (m.t === "g") {
        if (m.n !== this.gotGame) { this.note("recv-skipped", { n: m.n, expected: this.gotGame }); return; }          // a repeat after a reconnect
        this.note("recv", { n: m.n, ev: OnlinePeer.brief(m.q !== undefined ? { q: m.q } : m.a !== undefined ? { a: m.a } : { f: 1 }) }); this.gotGame++; this.gameQ.push(m);
        const w = this.gameWait.shift(); if (w) w();
        return;
      }
      this.emit(m);
    }
    // ask the other machine to send again everything after the last event I have (it answers `sync` with its kept events; repeats are ignored by number).
    // A side that is waiting calls this every few seconds, so one event lost in transit cannot stall the game.
    resync() { this.note("resync", { have: this.gotGame }); this._raw({ t: "sync", have: this.gotGame }); }
    // A GAME PAGE THAT CAME BACK (the owner, 2026-12-02: "returning to an online match should be more robust"): the first game page was closed, a new one
    // resumed the game from its own save and knows how many of the other machine's events it had applied (`n`). Whatever the closed page was
    // waiting for, or had taken but not saved, is forgotten here and asked for again: the other machine keeps every event it sent.
    rewindTo(n) { this.gotGame = n; this.gameQ = []; this.gameWait = []; this.resync(); }
    // ---- AUTOMATIC RECONNECT through the relay room the link was made in. The host leaves a NEW offer in the room (its token proves it is the host);
    // the guest watches the room for a newer offer and answers it; the data channel opens again and the game events are re-synced by number
    // (`sync`: nothing is lost or doubled). Tries again on the RETRY schedule (above); then the manual Reconnect window is what is left.
    async _auto() {
      if (this.autoActive || !this.room || this.left || this.roomGone || this.peerLeft) return;
      this.autoActive = true; this.autoStop = false; this.autoStart = Date.now(); this.autoUntil = this.autoStart + (this.keepTrying ? GAME_AUTO_MS : AUTO_MS); this.note("auto-start", { role: this.room.role, keep: this.keepTrying });
      this.emit({ t: "auto", on: true, until: this.autoUntil });
      let tries = 0;
      try {
        while (this.state !== "open" && !this.autoStop && !this.left && this.room && !this.roomGone && Date.now() < this.autoUntil) {
          tries++;
          const w = retryWindow(Date.now() - this.autoStart);
          try { await (this.room.role === "host" ? this._autoHost(w) : this.room.role === "watcher" ? this._autoWatcher(w) : this._autoGuest()); } catch (e) { this.note("auto-error", { try: tries, e: String(e && e.message || e) }); }
          if (this.state === "open") break;
          await sleep(Math.min(1000 * tries, 5000));
        }
      } finally {
        this.autoActive = false;
        this.note("auto-end", { ok: this.state === "open", tries, gone: this.roomGone });
        this.emit({ t: "auto", on: false, ok: this.state === "open", gone: this.roomGone });
      }
    }
    // try again now (the Reconnect button): the fast tries start over through the same room
    retry() { if (!this.room || this.roomGone || this.left || this.peerLeft) return false; this.autoStop = true; const go = () => { if (this.autoActive) return setTimeout(go, 200); if (this.state !== "open") this._auto(); }; go(); return true; }
    _gone(why) { this.roomGone = true; this.autoStop = true; this.note("room-gone", { why }); this.emit({ t: "room-gone", why }); }
    _roomChanged() { if (this.onRoom) { try { this.onRoom(this.room); } catch (e) { console.error(e); } } }
    // "this game is still being played": the relay keeps the room another day (REJOIN). Cheap: one request; the lobby calls it now and then
    async touch() {
      const room = this.room; if (!room || this.roomGone || !(room.role === "host" ? room.token : room.guest)) return false;
      try {
        const r = await relayCall("POST", "/room/" + room.code + "/touch", room.role === "host" ? { token: room.token } : { guest: room.guest });
        // only the relay's own word that the room is gone counts (an older relay has no /touch at all: its "not found" changes nothing)
        if ((r.status === 404 || r.status === 403) && /no such room|wrong token/.test(r.json.error || "")) { this._gone("touch " + r.status); return false; }
        return r.ok;
      } catch (e) { return false; }   // no network now: the next touch, or a reconnect, tries again
    }
    // a page that came back (REJOIN): the room and the moves this side sent, as the browser kept them
    restore(room, outbox) { this.room = { ...room }; this.outbox = (outbox || []).slice(); this.note("restored", { role: room.role, gen: room.gen, sent: this.outbox.length }); }
    async _waitOpen(ms) { const end = Date.now() + ms; while (Date.now() < end && this.state !== "open" && !this.left) await sleep(300); return this.state === "open"; }
    async _autoHost(w) {
      const room = this.room;
      this._newPc();
      this._wire(this.pc.createDataChannel("game", { ordered: true }));
      await this.pc.setLocalDescription(await this.pc.createOffer());
      await this._gathered();
      const put = await relayCall("POST", "/room/" + room.code + "/offer", { offer: await pack(this.pc.localDescription), token: room.token });
      if (!put.ok) { if (put.status === 404 || put.status === 403) this._gone("offer " + put.status); throw new Error("the relay said " + put.status); }   // the room is gone: nothing to come back to
      room.gen = put.json.gen; this._roomChanged();
      // the other side's reply to THIS offer (a reply to an older one is not what we wait for). Later windows: the offer waits longer, polled less often
      const gap = w.host, polls = Math.round(w.offer / gap);
      for (let i = 0; i < polls && this.state !== "open" && !this.left && !this.autoStop && Date.now() < this.autoUntil; i++) {
        await sleep(gap);
        let a = null; try { a = await relayCall("GET", "/room/" + room.code + "/answer?t=" + encodeURIComponent(room.token)); } catch (e) { continue; }
        if (a.ok && a.json.answer && a.json.gen === room.gen) { await this.acceptAnswer(a.json.answer); await this._waitOpen(20000); return; }
      }
    }
    async _autoGuest() {
      const room = this.room;
      // wait for an offer newer than the one this side last joined (the host leaves it as soon as it sees the link is lost, or when its page comes back)
      let got = null;
      for (let i = 0; i < 30 && this.state !== "open" && !this.left && !this.autoStop && Date.now() < this.autoUntil; i++) {
        const gap = retryWindow(Date.now() - this.autoStart).guest;
        let r = null; try { r = await relayCall("GET", "/room/" + room.code + (room.guest ? "?g=" + encodeURIComponent(room.guest) : "")); } catch (e) { await sleep(gap); continue; }
        if (r.status === 404) { this._gone("room 404"); throw new Error("the room is gone"); }
        if (r.ok && typeof r.json.gen === "number" && r.json.gen > room.gen) { got = r.json; break; }
        await sleep(gap);
      }
      if (!got || this.state === "open" || this.autoStop) return;
      this._newPc();
      this.pc.ondatachannel = (e) => this._wire(e.channel);
      await this.pc.setRemoteDescription(await unpack(got.offer));
      await this.pc.setLocalDescription(await this.pc.createAnswer());
      await this._gathered();
      const put = await relayCall("POST", "/room/" + room.code + "/answer", { answer: await pack(this.pc.localDescription), gen: got.gen, guest: room.guest });
      if (put.status === 403) { this._gone("seat taken"); throw new Error("the guest seat belongs to another player"); }
      if (!put.ok) throw new Error("the relay said " + put.status);        // a newer offer came meanwhile: the next try takes it
      room.gen = got.gen; this._roomChanged();
      await this._waitOpen(25000);
    }
    // A WATCHER'S RECONNECT (WATCHERS, below): the watcher leaves a new offer on its own seat (its secret proves the seat is its own) and waits for
    // the host's page to answer it (the host looks for waiting seats now and then: lab_online.js `watchPoll`)
    async _autoWatcher(w) {
      const room = this.room;
      this._newPc();
      this._wire(this.pc.createDataChannel("game", { ordered: true }));
      await this.pc.setLocalDescription(await this.pc.createOffer());
      await this._gathered();
      const put = await relayCall("POST", `/room/${room.code}/watch/${room.seat}/offer`, { offer: await pack(this.pc.localDescription), watcher: room.watcher });
      if (!put.ok) { if (put.status === 404) this._gone("watch offer " + put.status); throw new Error("the relay said " + put.status); }
      room.gen = put.json.gen; this._roomChanged();
      const gap = w.host, polls = Math.round(w.offer / gap) + 6;
      for (let i = 0; i < polls && this.state !== "open" && !this.left && !this.autoStop && Date.now() < this.autoUntil; i++) {
        await sleep(gap);
        let a = null; try { a = await relayCall("GET", `/room/${room.code}/watch/${room.seat}/answer?w=${encodeURIComponent(room.watcher)}`); } catch (e) { continue; }
        if (a.ok && a.json.answer && a.json.gen === room.gen) { await this.acceptAnswer(a.json.answer); await this._waitOpen(20000); return; }
      }
    }
    // the next game event from the other machine, in order (waits for it)
    nextGame() {
      return new Promise((res) => { const take = () => res(this.gameQ.shift()); if (this.gameQ.length) take(); else this.gameWait.push(take); });
    }
    // LEAVE ON PURPOSE: tell the other side first ("bye", over the open data channel: the relay is not involved), then close a moment later so the
    // message is on its way; a link that is already down has nobody to tell
    bye() {
      if (this.dc && this.dc.readyState === "open") { this._raw({ t: "bye" }); this.left = true; clearInterval(this.beat); setTimeout(() => this.close(), 400); }
      else this.close();
    }
    close() { this.left = true; clearInterval(this.beat); clearTimeout(this.grace); try { if (this.dc) this.dc.close(); if (this.pc) this.pc.close(); } catch (e) { /* closed */ } this.setState("closed"); }
  }

  // ---- the connect window: host or join (or reconnect), built here so both pages can show it
  function el(tag, props, ...kids) {
    const e = document.createElement(tag);
    Object.assign(e, props || {});
    for (const k of kids) e.append(k);
    return e;
  }
  // opts: { joinCode, title, only: "host" | "join" }. Resolves with "host" or "guest" when connected; null when cancelled.
  function connectDialog(peer, opts) {
    opts = opts || {};
    return new Promise((resolve) => {
      const back = el("div"), box = el("div");
      back.style.cssText = "position:fixed;inset:0;background:rgba(0,0,0,.6);z-index:9999;display:flex;align-items:center;justify-content:center;font:14px system-ui,sans-serif";
      box.style.cssText = "background:#20252b;color:#e8ecf0;border:1px solid #6b7785;border-radius:6px;padding:16px;width:min(560px,92vw);max-height:92vh;overflow:auto";
      back.append(box); document.body.append(back);
      let done = false, role = null;
      const finish = (r) => { if (done) return; done = true; peer.listeners = peer.listeners.filter((f) => f !== watch); back.remove(); resolve(r); };
      const watch = (m) => { if (m.t === "state" && m.state === "open") finish(role); };
      peer.on(watch);
      const btn = (label, fn) => { const b = el("button", { textContent: label }); b.style.cssText = "margin:4px 6px 4px 0;padding:6px 12px;font:inherit;cursor:pointer"; b.onclick = fn; return b; };
      const area = (ro) => { const t = el("textarea", { readOnly: !!ro, rows: 4 }); t.style.cssText = "width:100%;box-sizing:border-box;font:12px monospace;background:#10141a;color:#e8ecf0;border:1px solid #6b7785"; return t; };
      const say = el("div"); say.style.cssText = "margin:8px 0;min-height:1.3em;color:#f0c674";
      const head = el("h3", { textContent: opts.title || "Play online" }); head.style.margin = "0 0 8px";
      const body = el("div");
      box.append(head, body, say);
      const cancel = btn("Cancel", () => { if (role) peer.close(); finish(null); });
      box.append(cancel);
      const text = (s) => { const p = el("p", { textContent: s }); p.style.margin = "6px 0"; return p; };
      const copy = (t) => btn("Copy", async () => { try { await navigator.clipboard.writeText(t.value); say.textContent = "Copied."; } catch (e) { t.select(); say.textContent = "Select the text and copy it."; } });
      async function hostFlow() {
        peer.autoStop = true;   // a person is connecting by hand: the automatic tries stop
        role = "host"; body.innerHTML = ""; say.textContent = "Making the code (a few seconds)...";
        let code; try { code = await peer.host(); } catch (e) { say.textContent = "Could not start: " + (e.message || e); return; }
        const mine = area(true); mine.value = code;
        const link = new URL("index.html", location.href); link.search = "?join=" + code;
        const reply = area(false);
        const manual = () => {
          body.innerHTML = "";
          body.append(text("1. Give this code to the other player:"), mine, copy(mine),
            text("2. Paste the reply code they send back:"), reply, btn("Connect", async () => { try { await peer.acceptAnswer(reply.value); say.textContent = "Connecting..."; } catch (e) { say.textContent = e.message || String(e); } }));
          say.textContent = "";
        };
        if (relayUrl()) {
          // the short way: leave the code with the relay, show the room code, take the reply when it arrives
          try {
            const r = await relayCall("POST", "/room", { offer: code });
            if (!r.ok) throw new Error(r.json.error || "the relay said " + r.status);
            const room = r.json.code;
            peer.room = r.json.token ? { code: room, token: r.json.token, role: "host", gen: 0 } : null;     // an older relay gives no token: no automatic reconnect
            peer.roomGone = false; peer._roomChanged();
            body.innerHTML = "";
            const big = el("div", { id: "online-short", textContent: room }); big.style.cssText = "font:700 min(40px,9vw) monospace;letter-spacing:.2em;text-align:center;margin:10px 0;user-select:all";
            body.append(text("Tell the other player this code (they press Play online, Join a game, and type it):"), big, copy({ get value() { return room; }, select() {} }),
              btn("Use the long codes instead", manual));
            say.textContent = "Waiting for the other player...";
            // ask often for the first minute (a friend at hand), then every 4 seconds until the room's 15 minutes are up (METERING)
            for (let i = 0; i < 250 && !done && role === "host" && peer.state !== "open"; i++) {
              await new Promise((res) => setTimeout(res, i < 40 ? 1500 : 4000));
              if (done) return;
              let a = null; try { a = await relayCall("GET", "/room/" + room + "/answer" + (r.json.token ? "?t=" + encodeURIComponent(r.json.token) : "")); } catch (e) { continue; }
              if (a.ok && a.json.answer) { await peer.acceptAnswer(a.json.answer); say.textContent = "Connecting..."; break; }
            }
            return;
          } catch (e) { manual(); say.textContent = "The relay could not be reached (" + (e.message || e) + "), so here are the long codes."; return; }
        }
        body.append(text("1. Give this code (or the link) to the other player:"), mine, copy(mine), btn("Copy link", async () => { try { await navigator.clipboard.writeText(link.href); say.textContent = "Link copied."; } catch (e) { say.textContent = "Could not copy the link."; } }),
          text("2. Paste the reply code they send back:"), reply, btn("Connect", async () => { try { await peer.acceptAnswer(reply.value); say.textContent = "Connecting..."; } catch (e) { say.textContent = e.message || String(e); } }));
        say.textContent = "";
      }
      async function joinFlow(code) {
        peer.autoStop = true;
        role = "guest"; body.innerHTML = "";
        const theirs = area(false); theirs.value = code || "";
        const out = area(true);
        const go = async () => {
          say.textContent = "Making the reply (a few seconds)...";
          try {
            let offer = theirs.value.trim();
            if (isShortCode(offer)) {
              // a short room code: fetch the host's code from the relay, and leave the reply there
              if (!relayUrl()) throw new Error("Short codes need the relay, which is not set up on this page. Ask the host for the long code.");
              const r = await relayCall("GET", "/room/" + offer.toUpperCase());
              if (!r.ok) throw new Error(r.json.error || "the relay said " + r.status);
              offer = r.json.offer;
              const reply = await peer.join(offer);
              const put = await relayCall("POST", "/room/" + code2(theirs.value) + "/answer", { answer: reply, gen: r.json.gen });
              if (!put.ok) throw new Error(put.json.error || "the relay said " + put.status);
              // the guest's secret (REJOIN): only this player can take the guest's seat again
              peer.room = typeof r.json.gen === "number" ? { code: code2(theirs.value), role: "guest", gen: r.json.gen, guest: put.json.guest || null } : null;
              peer.roomGone = false; peer._roomChanged();
              say.textContent = "Connecting...";
              return;
            }
            out.value = await peer.join(offer); say.textContent = "Now send the reply code back to the host; the game connects by itself.";
          } catch (e) { say.textContent = e.message || String(e); }
        };
        const code2 = (t) => String(t).trim().toUpperCase();
        body.append(text("Type the short code the host gave you (or paste their long code):"), theirs, btn("Join", go), text("Long codes only: send this reply code back to the host:"), out, copy(out));
        if (code) go();
      }
      // WATCH A GAME (WATCHERS): the watcher types the same short room code; its page leaves an offer on a watch seat and waits for the host's page
      // to answer it (the host's page looks every few seconds while the lobby is open). Short codes only: a watcher needs the relay.
      async function watchFlow() {
        peer.autoStop = true;
        role = "watcher"; body.innerHTML = "";
        const theirs = area(false); theirs.rows = 1;
        const go = async () => {
          const code = String(theirs.value).trim().toUpperCase();
          if (!isShortCode(code)) { say.textContent = "Type the short room code the host gave you."; return; }
          if (!relayUrl()) { say.textContent = "Watching needs the relay, which is not set up on this page."; return; }
          say.textContent = "Joining as a watcher (a few seconds)...";
          try {
            const offer = await peer.host();
            const r = await relayCall("POST", `/room/${code}/watch`, { offer });
            if (!r.ok) throw new Error(r.json.error === "not found" ? "Watching is not available on this server yet." : r.json.error || "the relay said " + r.status);   // an older relay has no watch seats
            peer.room = { code, role: "watcher", seat: r.json.seat, watcher: r.json.watcher, gen: 0 };
            peer.roomGone = false; peer._roomChanged();
            say.textContent = "Waiting for the host's page to let you in...";
            for (let i = 0; i < 300 && !done && peer.state !== "open"; i++) {
              await sleep(i < 40 ? 1500 : 4000);
              if (done) return;
              let a = null; try { a = await relayCall("GET", `/room/${code}/watch/${r.json.seat}/answer?w=${encodeURIComponent(r.json.watcher)}`); } catch (e) { continue; }
              if (a.ok && a.json.answer) { await peer.acceptAnswer(a.json.answer); say.textContent = "Connecting..."; return; }
            }
            if (!done) say.textContent = "The host's page did not answer. Check the code and try again.";
          } catch (e) { say.textContent = e.message || String(e); }
        };
        body.append(text("Type the short code of the game you want to watch:"), theirs, btn("Watch", go));
      }
      if (opts.joinCode) joinFlow(opts.joinCode);
      else if (opts.only === "watch") watchFlow();
      else if (opts.only === "host") hostFlow();
      else if (opts.only === "join") joinFlow("");
      else {
        body.append(text("Play a battle against another person. One of you hosts, the other joins; each trades one code with the other (no account, no server)."),
          btn("Host a game", hostFlow), btn("Join a game", () => joinFlow("")), btn("Watch a game", watchFlow));
      }
    });
  }

  window.OnlinePeer = OnlinePeer;
  // the relay, for the lobby's host side of the watch seats (lab_online.js `watchPoll`)
  window.onlineRelay = { call: relayCall, url: relayUrl };
  OnlinePeer.RETRY = RETRY; OnlinePeer.GAME_AUTO_MS = GAME_AUTO_MS; OnlinePeer.AUTO_MS = AUTO_MS;   // for the tests
  window.onlineConnectDialog = connectDialog;
  window.ONLINE_PROTO = PROTO;
})();
