// ONLINE PLAY, THE LOBBY (P6; Daniel, 2026-12-01). Loaded after lab.js and online.js. Rows O1-O9 of INTEGRATION__UI_DECISION_HOMES.md Section 9a.
//
// Daniel's rulings: ONE "Play online" button on the Units tab; both players see the SAME Units tab and each fills in their OWN team, shown under
// their user name; the game starts when BOTH press Play (Ready); reconnecting lives in the play page's Menu. One team per player for now.
//
// HOW IT WORKS: the host's page is the master of the shared things (map, options, zones, turn cap): it sends its whole setup whenever it changes,
// and the guest's page applies it, keeping the guest's own team. The guest sends its own team whenever it changes, and the host's page puts it
// in the second place. Slot 0 (left) is the host's team, slot 1 (right) the guest's, on BOTH machines. The other player's team is locked
// (inert); the guest's Map and Options pages are locked. Any edit by either player clears both Ready marks.
//
// STARTING: each side pressing Ready sends a COMMIT (a hash of a random number); when both are ready each reveals its number, the checks must
// match, and the seed is the two numbers combined (neither player picks the dice). The host then sends the final setup and the seed, and both
// pages hand them to the play page (a frame over the lobby, opened when the game starts): `startOnline` in play.js.
"use strict";
(function () {
  const ON = { on: false, peer: null, role: null, slot: 0, names: ["", ""], peerName: "", peerHello: null, meReady: false, peerReady: false,
    r: null, nonce: null, commit: null, peerCommit: null, peerR: null, revealed: false, started: false, win: null, applying: false, pendingJoin: null };
  window.__online = ON;
  const $ = (id) => document.getElementById(id);
  const NAME_KEY = "combatlab.username";

  // ---- the user name line
  function userName() { return ($("user-name").value || "").trim().slice(0, 24); }
  function initName() {
    let n = ""; try { n = localStorage.getItem(NAME_KEY) || ""; } catch (e) { /* storage off */ }
    $("user-name").value = n;
    $("user-name").addEventListener("change", nameChanged);
    // the player's own team box on the Units page changes the name too (Daniel, 2026-12-05: "No reason to hide that ability"): it is the same name
    document.addEventListener("change", (e) => {
      if (!ON.on || e.target.id !== `tname-${ON.slot}`) return;
      e.stopPropagation();                                   // the team box's own handler would rename the team without telling the other player
      const n = e.target.value.trim().slice(0, 24); if (n) $("user-name").value = n;
      nameChanged();
    }, true);
  }
  function nameChanged() {
    try { localStorage.setItem(NAME_KEY, userName()); } catch (e) { /* storage off */ }
    if (ON.on) { ON.peer.send({ t: "hello", ...hello() }); resolveNames(); applyNamesToTeams(); window.drawTeams(); status(); schedulePush(true); }
  }
  const hello = () => ({ name: userName(), proto: window.ONLINE_PROTO, units: lab.units.length, boards: lab.boards.length });

  // the two players' team names: the host's name as typed, the guest's as typed unless it is the same (then "(2)")
  function resolveNames() {
    const mine = userName(), theirs = ON.peerName;
    const host = ON.role === "host" ? mine : theirs, guest = ON.role === "host" ? theirs : mine;
    ON.names = [host, guest.toLowerCase() === host.toLowerCase() ? guest.slice(0, 20) + " (2)" : guest];
  }
  function applyNamesToTeams() { for (let i = 0; i < 2; i++) if (lab.teams[i]) lab.teams[i].name = ON.names[i]; }

  // ---- the game page: an overlay INSIDE this page, not a new tab (Daniel, 2026-12-05, from the logs of a phone game)
  // The connection lives in this page. A game page in a second tab sent fine but stopped RECEIVING a minute in, because the phone put this
  // (background) tab to sleep and its incoming messages waited until the player switched back to it. Run in a frame over this page, the page
  // that holds the connection is always the one on screen. The game page reaches it as `window.parent` (play.js `OWNER`).
  const frameAlive = () => !!(ON.frame && ON.frame.isConnected);
  const frameShown = () => frameAlive() && ON.frame.style.display !== "none";
  function openGame(url) {
    if (frameAlive()) ON.frame.remove();
    const f = document.createElement("iframe");
    f.id = "game-frame"; f.title = "Online game"; f.allow = "fullscreen";
    f.style.cssText = "position:fixed;left:0;top:0;width:100%;height:100%;border:0;z-index:2000;background:#1a1a1a";
    f.src = url; document.body.appendChild(f); ON.frame = f; ON.win = f.contentWindow;
    return ON.win;
  }
  // the game page's Menu > Lab: the game goes on behind the lobby (Return to game shows it again); the game page's Leave / its end: closed
  window.hideGameFrame = () => { if (frameAlive()) ON.frame.style.display = "none"; status(); };
  window.closeGameFrame = () => { if (frameAlive()) ON.frame.remove(); ON.frame = null; ON.win = null; status(); };

  // ---- status line and the button
  // everyone in the lobby (Daniel, 2026-12-05: "It should show everyone who's connected"): one line a player, in team order
  function renderRoster() {
    const box = $("online-roster"); if (!box) return;
    if (!ON.on) { box.innerHTML = ""; return; }
    const esc = (x) => String(x).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
    const open = ON.peer && ON.peer.state === "open";
    box.innerHTML = [0, 1].map((i) => {
      const me = i === ON.slot, ready = me ? ON.meReady : ON.peerReady;
      const link = me ? "connected" : (open ? "connected" : "connection lost");
      const state = ON.started ? "in the game" : ready ? "ready" : "not ready";
      return `<div class="roster-row${me ? " me" : ""}${!me && !open ? " lost" : ""}"><b>${esc(ON.names[i] || "Player")}</b>${me ? " (you)" : ""} <span class="note">${i === 0 ? "host" : "guest"} &middot; ${link} &middot; ${state}</span></div>`;
    }).join("");
  }
  function status() { try { statusBody(); } finally { renderRoster(); if (window.paintReadyFlags) window.paintReadyFlags(); if (window.drawCommit) window.drawCommit(); } }
  function statusBody() {
    const b = $("online-btn"), st = $("online-status"), leave = $("online-leave"), rd = $("ready-btn");
    // the spare slot of the action bar is the lobby's Ready button (Daniel, 2026-12-02); Host / Join becomes Lobby once connected
    const showReady = (text, off) => { rd.classList.remove("spare"); rd.removeAttribute("aria-hidden"); rd.removeAttribute("tabindex"); rd.disabled = !!off; rd.querySelector(".l").textContent = text; };
    leave.hidden = !ON.on;
    if (!ON.on) { b.querySelector(".l").textContent = "Host / Join"; b.disabled = false; st.textContent = ""; rd.dataset.mode = ""; if (window.drawSpare) window.drawSpare(); else { rd.classList.add("spare"); rd.disabled = true; } return; }
    rd.dataset.mode = "ready";
    b.querySelector(".l").textContent = "Lobby";
    const closed = ON.peer.state !== "open";
    const who = ON.peerName || "the other player";
    if (closed) { showReady("Reconnect"); st.textContent = `Connection to ${who} lost.`; return; }
    if (ON.started) {
      // the game page is gone (closed by accident, or left): the lobby can bring it back, from this browser's save of the game (Daniel, 2026-12-02)
      const gone = !frameShown();
      showReady(gone ? "Return to game" : "In a game", !gone); rd.dataset.mode = gone ? "return" : "ready";
      st.textContent = gone ? `The game is not on screen. Press Return to game: ${who} is waiting.` : `Playing ${who}.`; return;
    }
    showReady(ON.meReady ? "Not ready" : "Ready");
    st.textContent = `Connected to ${who}. You: ${ON.meReady ? "ready" : "not ready"} · ${who}: ${ON.peerReady ? "ready" : "not ready"}. The game starts when both are ready.`;
  }
  function clearReady() { ON.meReady = ON.peerReady = ON.revealed = false; ON.r = ON.nonce = ON.commit = ON.peerCommit = ON.peerR = null; }

  // ---- locks: the other player's team, and (for the guest) the host's shared pages
  function applyLocks() {
    if (!ON.on) return;
    const other = 1 - ON.slot;
    // an online game is exactly two teams: no adding or removing (the chips' plus, Remove team), and the page shows the player's own team
    // The page may show EITHER team (a player looks at the opponent's list; it is inert there): the view is put on the player's own team once, when
    // the lobby opens (`enter`), NOT at every redraw (that snapped the phone back to its own list an instant after the button was pressed)
    const relock = !lab.locked; lab.locked = true;
    if (relock && typeof window.drawStrip === "function") window.drawStrip();
    document.querySelectorAll('[id^="trm-"]').forEach((b) => { b.disabled = true; });
    for (let i = 0; i < 2; i++) {
      const t = $(`wt-${i}`); const panel = t && t.closest(".win.team"); if (!panel) continue;
      panel.inert = i === other; panel.style.opacity = i === other ? "0.85" : "";
      if (i === ON.slot) { const n = $(`tname-${i}`), bt = $(`tbot-${i}`); if (n) n.title = "Your name: the other player sees it too"; if (bt) bt.disabled = true; }
    }
    const sel = $("ub-addto"); if (sel) { sel.value = lab.addTo; sel.disabled = true; }
    const guest = ON.role === "guest";
    for (const id of ["page-map", "page-options"]) if ($(id)) $(id).inert = guest;
    const tc = $("team-count"); if (tc) { tc.disabled = true; const fs = tc.closest("fieldset"); if (fs) fs.inert = guest; }
  }
  function unlock() {
    lab.locked = false; if (typeof window.drawStrip === "function") window.drawStrip();
    for (const id of ["page-map", "page-options"]) if ($(id)) $(id).inert = false;
    const tc = $("team-count"); if (tc) { tc.disabled = false; const fs = tc.closest("fieldset"); if (fs) fs.inert = false; }
    const sel = $("ub-addto"); if (sel) sel.disabled = false;
  }
  // Looking at the opponent's team is allowed, changing it is not: the picker closes when the view moves there, and any add to a team that is
  // not the player's own is refused (the picker, a dropped file, a double click)
  const selectTeam0 = window.selectTeam;
  window.selectTeam = function (i) { selectTeam0.apply(this, arguments); if (ON.on && lab.cur !== ON.slot && typeof window.closePicker === "function") window.closePicker(); };
  const mine = (t) => !ON.on || t === lab.teams[ON.slot];
  const refuse = () => { $("run-error").textContent = `That is ${ON.peerName || "the other player"}'s team: only they can change it. Press your own team's chip first.`; };
  const addUnits0 = window.addUnits; window.addUnits = function (t) { if (!mine(t)) { refuse(); return; } return addUnits0.apply(this, arguments); };
  const addFiles0 = window.addFiles; if (addFiles0) window.addFiles = function (t) { if (!mine(t)) { refuse(); return; } return addFiles0.apply(this, arguments); };
  // after every redraw of the teams
  const drawTeams0 = window.drawTeams;
  window.drawTeams = function () { drawTeams0.apply(this, arguments); applyLocks(); };

  // ---- sending my side
  let pushTimer = null;
  function schedulePush(now) {
    if (!ON.on || ON.applying || ON.started || lab.quiet) return;
    // an edit while either side was Ready takes both Ready marks off: the message must go even if the team came out the same (edited and put back),
    // so the other page clears its marks too
    const clearing = !!(ON.meReady || ON.peerReady);
    if (clearing) { clearReady(); status(); }
    clearTimeout(pushTimer);
    pushTimer = setTimeout(() => push(clearing), now ? 0 : 300);
  }
  function push(force) {
    if (!ON.on || ON.peer.state !== "open") return;
    const s = window.setup();
    const msg = ON.role === "host" ? { t: "setup", setup: s } : { t: "team", team: s.teams[1] };
    // never send the same thing twice in a row: a page that only re-draws what it was just told has nothing to say (the second safeguard
    // against two pages answering each other forever)
    const sig = JSON.stringify(msg); if (sig === ON.lastSent && !force) return; ON.lastSent = sig;
    ON.peer.send(msg);
  }
  const save0 = window.save;
  window.save = function () { save0.apply(this, arguments); if (ON.on) schedulePush(false); };

  // ---- receiving the other side
  function applyIncoming(fn) {
    ON.applying = true;
    try { fn(); applyNamesToTeams(); lab.teams.forEach((t) => { t.bot = "human"; }); window.drawTeams(); } finally { ON.applying = false; }
    clearReady(); status();
  }
  function onMessage(m) {
    if (m.t === "state") { status(); return; }
    if (m.t === "hello") {
      ON.peerName = String(m.name || "Player").slice(0, 24); ON.peerHello = m;
      if (!ON.role) return;   // the connect window has not told us who hosts yet: `connect` replays this message
      if (ON.on) { resolveNames(); applyNamesToTeams(); window.drawTeams(); status(); return; }
      if (m.units !== lab.units.length || m.boards !== lab.boards.length) {
        $("run-error").textContent = `Your unit list and ${ON.peerName}'s differ (${lab.units.length} units here, ${m.units} there): both players need the same build of the Combat Lab.`;
        ON.peer.close(); ON.peer = null; return;
      }
      enter();
      return;
    }
    if (!ON.on) return;
    if (m.t === "setup" && ON.role === "guest") {
      applyIncoming(() => { const mine = window.setup().teams[1]; window.applySetup({ ...m.setup, teams: [m.setup.teams[0], mine] }); });
    } else if (m.t === "team" && ON.role === "host") {
      applyIncoming(() => { const s = window.setup(); s.teams[1] = m.team; window.applySetup(s); });
    } else if (m.t === "ready") {
      ON.peerReady = !!m.on; ON.peerCommit = m.on ? m.commit : null; if (!m.on) { ON.revealed = false; ON.peerR = null; }
      status(); maybeReveal();
    } else if (m.t === "reveal") {
      sha(`${m.r}:${m.nonce}`).then((h) => {
        if (h !== ON.peerCommit) { abort(`${ON.peerName}'s dice seed did not check out, so the game was not started.`); return; }
        ON.peerR = m.r; checkStart();
      });
    } else if (m.t === "start" && ON.role === "guest") {
      launch(m.setup, m.seed);
    } else if (m.t === "abort") {
      abort(m.why || "The other player cancelled.", true);
    }
  }
  function abort(why, fromPeer) {
    if (!fromPeer && ON.peer) ON.peer.send({ t: "abort", why });
    clearReady(); status(); $("run-error").textContent = why;
  }

  // ---- entering and leaving online mode
  function enter() {
    ON.on = true; ON.slot = ON.role === "host" ? 0 : 1;
    $("online-box").classList.remove("open");     // the name box (opened to ask for a name) floats over the page: put it away once connected
    resolveNames();
    ON.applying = true;
    try { window.setTeamCount(2); applyNamesToTeams(); lab.teams.forEach((t) => { t.bot = "human"; }); lab.addTo = ON.slot; window.drawTeams(); window.selectTeam(ON.slot); } finally { ON.applying = false; }
    status();
    push(true);
  }
  function leave() {
    if (ON.peer) ON.peer.close();
    $("online-box").classList.remove("open");       // the box must not stay up with nothing to close it (the Lobby button only starts a new connection now)
    ON.on = false; ON.peer = null; ON.started = false; clearReady(); unlock(); window.drawTeams(); status();
  }
  async function connect(joinCode) {
    if (!userName()) { $("run-error").textContent = "Type your name in the Online box first: it becomes your team's name."; $("user-name").focus(); return; }
    $("run-error").textContent = "";
    const peer = new window.OnlinePeer();
    peer.on(onMessage);
    ON.peer = peer;
    peer.on((m) => { if (m.t === "state" && m.state === "open") peer.send({ t: "hello", ...hello() }); });
    const role = await window.onlineConnectDialog(peer, joinCode ? { joinCode } : {});
    if (!role) { ON.peer = null; return; }
    ON.role = role;
    // the other side's hello may already be in: `enter` runs when it arrives (or now, if it came before the role was known)
    if (ON.peerHello && !ON.on) onMessage(ON.peerHello);
  }
  async function reconnect() {
    const peer = ON.peer;
    const role = await window.onlineConnectDialog(peer, { only: ON.role === "host" ? "host" : "join", title: "Reconnect" });
    if (role) { status(); if (!ON.started) push(true); }
  }

  // ---- Ready, the seed, the start
  const sha = async (text) => Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)))).map((b) => b.toString(16).padStart(2, "0")).join("");
  async function toggleReady() {
    if (ON.peer.state !== "open") return reconnect();
    if (ON.meReady) { clearReady(); ON.peer.send({ t: "ready", on: false }); status(); return; }
    const err = problem();
    if (err) { $("run-error").textContent = err; return; }
    $("run-error").textContent = "";
    const a = new Uint32Array(2); crypto.getRandomValues(a);
    ON.r = a[0]; ON.nonce = a[1].toString(16);
    ON.commit = await sha(`${ON.r}:${ON.nonce}`);
    ON.meReady = true;
    ON.peer.send({ t: "ready", on: true, commit: ON.commit });
    status(); maybeReveal();
  }
  function problem() {
    if (!window.mapCheck().ok) return "The map is not ready: see the Map page.";
    const zp = window.zonesProblem(); if (zp) return zp + " See the Map page.";
    const empty = lab.teams.findIndex((t) => !t.units.length);
    if (empty >= 0) return `${lab.teams[empty].name} has no units yet.`;
    return "";
  }
  function maybeReveal() {
    if (ON.meReady && ON.peerReady && !ON.revealed) { ON.revealed = true; ON.peer.send({ t: "reveal", r: ON.r, nonce: ON.nonce }); }
    checkStart();
  }
  function checkStart() {
    if (!(ON.revealed && ON.peerR != null) || ON.role !== "host" || ON.started) return;
    const seed = ((ON.r ^ ON.peerR) >>> 0) || 1;
    const s = window.setup();
    s.teams = s.teams.map((t) => ({ ...t, bot: "human" }));
    s.battles = 1; s.seed = seed; s.threads = 0;
    ON.peer.send({ t: "start", setup: s, seed });
    launch(s, seed);
  }
  async function launch(setupObj, seed) {
    ON.started = true; ON.game = { setup: setupObj, seed }; status();
    const want = Date.now() + 20000;
    openGame("play.html?online=1");
    while (!frameAlive() || typeof ON.frame.contentWindow.startOnline !== "function") {
      if (Date.now() > want) { window.closeGameFrame(); ON.started = false; clearReady(); status(); $("run-error").textContent = "The game page did not open: press Ready again."; return; }
      await new Promise((r) => setTimeout(r, 200));
    }
    ON.frame.contentWindow.startOnline(setupObj, seed, ON.names[ON.slot], ON.slot);
  }
  // the play page tells the lobby the game is over
  ON.gameOver = () => { ON.started = false; clearReady(); status(); };

  // ---- wiring
  initName();
  $("online-btn").addEventListener("click", () => {
    if (!ON.on) return connect(ON.pendingJoin);
    $("online-box").classList.toggle("open");           // Lobby: the name, the status and Leave
  });
  // the box floats over the bottom of the page: a click anywhere else, or Escape, puts it away
  document.addEventListener("pointerdown", (e) => { const bx = $("online-box"); if (bx.classList.contains("open") && !bx.contains(e.target) && !$("online-btn").contains(e.target)) bx.classList.remove("open"); });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape") $("online-box").classList.remove("open"); });
  // RETURN TO GAME: the game page that is only hidden (it went on behind the lobby) is shown again; one that is gone is replaced by a new one
  // that resumes the game from this browser's save and takes the connection this page holds
  async function returnToGame() {
    if (!ON.game) return;
    if (frameAlive()) { ON.frame.style.display = ""; status(); return; }
    openGame("play.html?online=1&resume=1");
    const want = Date.now() + 20000;
    while (!frameAlive() || typeof ON.frame.contentWindow.startOnline !== "function") {
      if (Date.now() > want) { window.closeGameFrame(); $("run-error").textContent = "The game page did not open: press Return to game again."; return; }
      await new Promise((r) => setTimeout(r, 200));
    }
    status();
    ON.frame.contentWindow.startOnline(ON.game.setup, ON.game.seed, ON.names[ON.slot], ON.slot, true);
  }
  // the action bar's Ready button and the big hold-to-start button (lab_units.js `startNow`) do the same thing
  ON.press = () => {
    if (!ON.on) return;
    const m = $("ready-btn").dataset.mode;
    if (m === "return") returnToGame(); else if (m === "ready") toggleReady();
  };
  $("ready-btn").addEventListener("click", ON.press);
  setInterval(() => { if (ON.on && ON.started) status(); }, 1500);          // notices a closed game page
  $("online-leave").addEventListener("click", leave);
  // a link with a code ("index.html?join=BR1-...") opens the join window after the name is typed
  const code = new URLSearchParams(location.search).get("join");
  if (code) { ON.pendingJoin = code; $("online-status").textContent = "You were invited to a game: type your name, then press Play online."; if (userName()) setTimeout(() => connect(code), 400); }
  status();
})();
