// ONLINE PLAY, THE LOBBY (P6; the owner, 2026-12-01). Loaded after lab.js and online.js. Rows O1-O9 of INTEGRATION__UI_DECISION_HOMES.md Section 9a.
//
// The owner's rulings: ONE "Play online" button on the Units tab; both players see the SAME Units tab and each fills in their OWN team, shown under
// their user name; the game starts when BOTH press Play (Ready); reconnecting lives in the play page's Menu. One team per player for now.
//
// HOW IT WORKS: the host's page is the master of the shared things (map, options, zones, turn cap): it sends its whole setup whenever it changes,
// and the guest's page applies it, keeping the guest's own team. The guest sends its own team whenever it changes, and the host's page puts it
// in the second place. Slot 0 (left) is the host's team, slot 1 (right) the guest's, on BOTH machines. The other player's team is locked
// (inert); the guest's Map and Options pages are locked. Any edit by either player clears both Ready marks.
//
// STARTING FROM A SAVED GAME (P32, the owner 2026-12-11: "Starting up a multiplayer game from a save would be next"): the host picks a saved game file (or the
// game kept in this browser); the whole file goes to the guest over the connection. The two teams, the map and the options are the save's and are
// locked for both; the host picks which team is theirs (the guest gets the other). Both pages then play the save's order list back with the engine
// (the dice are the save's own: no seed is made), and from the saved point on the two players answer for the two teams (engine: a `branch` with
// `at_resume` hands a team that was a bot to its player). The two pages compare fingerprints from the first question, as in any online game.
//
// NOTHING THE OTHER SIDE SENDS IS TRUSTED: every message goes through online_safe.js, and a player sends files but never asks for one (UNITS AND MAPS, below).
//
// STARTING: each side pressing Ready sends a COMMIT (a hash of a random number); when both are ready each reveals its number, the checks must
// match, and the seed is the two numbers combined (neither player picks the dice). The host then sends the final setup and the seed, and both
// pages hand them to the play page (a frame over the lobby, opened when the game starts): `startOnline` in play.js.
//
// WATCHERS (the owner, 2026-12-15: "you can have players without forces watch a game between humans as well. This means the game needs to accept
// starting with more players then there are teams. (still need a ready check from everyone.)"; 2026-12-16: "Build it."). A third person joins with
// "Watch a game" and the room's short code (the relay's watch seats: online_relay/handler.js). Each watcher is linked to the HOST's page only (a
// star): the host's page looks for waiting watchers now and then (`watchPoll`) and answers them. A watcher sees the lobby (both teams, the map, the
// options; nothing it can change) and has its own Ready: the game starts when both players AND every connected watcher are ready. It runs no
// engine: the host's game page sends its battle's steps (play_playback.js `pbTake` -> `feedOut`) as numbered game events on each watcher's link (a
// start, the steps, the end: a dropped link loses nothing), and the watcher's game page plays them as the Lab's Watch does (play_report.js
// `onlineWatchBoot`). A watcher who joins late gets the whole battle so far (shown without the animations until it has caught up). The host's
// page tells each watcher which run of the battle it streams (`feedId`): a host page that was reloaded starts a new stream, and the watcher's
// page starts again from it. The host sends everyone the list of people (`roster`).
"use strict";
(function () {
  const ON = { on: false, peer: null, role: null, slot: 0, names: ["", ""], peerName: "", peerHello: null, meReady: false, peerReady: false,
    r: null, nonce: null, commit: null, peerCommit: null, peerR: null, revealed: false, started: false, win: null, applying: false, pendingJoin: null, save: null, seat: 0, rx: null,
    watchers: new Map(), wstream: [], feedId: null, roster: null,
    got: new Map(), texts: new Map(), waiting: new Set(), early: [] };
  const SAFE = window.ONLINE_SAFE;
  window.__online = ON;
  const $ = (id) => document.getElementById(id);
  const NAME_KEY = "battlerom.username";

  // ---- REJOIN (the owner, 2026-12-12: "It already attempts to restore your last game when you return to the site, may as well do that in a network game
  // and have it try to reconnect ... Immediate goal is an incredibly robust system to keep a game going despite the efforts of the idiots who will find
  // all the wrong buttons to press on accident"). Once a game starts, this browser keeps a RECORD of it (GAME_KEY): the relay room and its secret, the
  // seat, the names, the setup and seed. The moves this side sent are kept in the game's save (play.js `saveFile`, online.out). A page that opens with
  // a record and a matching save (a reload, a closed browser, a phone that dropped the tab) goes straight back into the lobby and the game and
  // reconnects through the same room by itself, however long both players were gone (the relay keeps a joined room a day from its last use; an open
  // page touches it). The record goes when the game ends, or when the player starts a new online game on purpose (two questions first).
  // ONE PAGE AT A TIME: a second tab of the same browser must not take the game over from the first (each would reconnect and push the other out):
  // the page playing the game holds a browser lock (navigator.locks), and a page that cannot get it leaves the game alone.
  const GAME_KEY = "battlerom.online.game";
  const TOUCH_MS = 20 * 60 * 1000;
  function readRec() { try { const r = JSON.parse(localStorage.getItem(GAME_KEY) || "null"); return r && r.v === 1 && r.room && r.room.code && r.seed ? r : null; } catch (e) { return null; } }
  function writeRec() {
    if (ON.role === "watcher") return;            // a watcher keeps no record: it joins again with the code
    if (!ON.on || !ON.started || !ON.game || !ON.peer || !ON.peer.room) return;
    const rec = { v: 1, room: ON.peer.room, role: ON.role, slot: ON.slot, names: ON.names, peerName: ON.peerName, myTeam: ON.game.myTeam, seed: String(ON.game.seed), setup: ON.game.setup, at: Date.now() };
    try { localStorage.setItem(GAME_KEY, JSON.stringify(rec)); } catch (e) { /* storage off: no rejoin after a close, the in-page reconnect still works */ }
  }
  function dropRec() { try { localStorage.removeItem(GAME_KEY); } catch (e) { /* storage off */ } }
  // the browser's save of THIS online game (the play page writes it after every move: play.js `saveNow`)
  function savedFor(rec) { try { const f = JSON.parse(localStorage.getItem("bm_save") || "null"); return f && f.online && f.orders && String(f.seed) === String(rec.seed) ? f : null; } catch (e) { return null; } }
  // the lock: resolves true when this page holds it (and keeps it until the page closes), false when another page of this browser has it
  let lockHeld = false;
  function takeLock() {
    if (lockHeld) return Promise.resolve(true);
    if (!navigator.locks || !navigator.locks.request) return Promise.resolve(true);    // an old browser: no guard
    return new Promise((res) => {
      navigator.locks.request("battlerom-online-game", { ifAvailable: true }, (lock) => {
        if (!lock) { res(false); return undefined; }
        lockHeld = true; res(true);
        return new Promise(() => {});          // held while this page lives
      }).catch(() => res(true));
    });
  }
  function wirePeer(peer) {
    peer.on((m) => take(peer, m));
    peer.on((m) => {
      if (m.t === "state" && m.state === "open") say(peer, { t: "hello", ...hello() });
      if (m.t === "bye" && ON.on && ON.role !== "watcher" && peer === ON.peer) { peerLeft(); return; }
      if (m.t === "room-gone" && ON.role !== "watcher") dropRec();        // nothing to rejoin: the next visit does not try again (the save stays, for "From this browser's saved game")
      if (m.t === "auto" || m.t === "room-gone") status();
    });
    peer.onRoom = () => writeRec();
  }
  setInterval(() => { if (ON.on && ON.started && ON.peer && ON.peer.room) ON.peer.touch(); }, TOUCH_MS);
  // GO BACK INTO A GAME this browser was playing: the lobby and the game page as they were, the connection made again through the same room
  async function rejoin(rec, f) {
    if (!(await takeLock())) { $("run-error").textContent = "Your online game is open in another tab of this browser: play it there."; return false; }
    const peer = new window.OnlinePeer();
    wirePeer(peer);
    peer.restore(rec.room, f.online.out || []);
    peer.keepTrying = true;
    ON.peer = peer; ON.role = rec.role; ON.slot = rec.slot; ON.names = rec.names || ["", ""]; ON.peerName = rec.peerName || ""; ON.save = null;
    ON.on = true; ON.started = true; ON.game = { setup: rec.setup, seed: rec.seed, saved: false, myTeam: rec.myTeam };
    keepOwn();
    ON.applying = true;
    try { window.applySetup(rec.setup); window.setTeamCount(2); lab.teams.forEach((t) => { t.bot = "human"; }); lab.addTo = ON.slot; window.drawTeams(); } catch (e) { console.error(e); } finally { ON.applying = false; }
    writeRec();
    peer._auto();                 // the host leaves a new offer in the room, the guest waits for one: whoever is back first waits for the other
    peer.touch();
    status();
    await returnToGame();
    return true;
  }
  // on opening the page: a game this browser was playing comes back by itself (after the unit list has loaded: the lobby needs it)
  function autoRejoin() {
    const rec = readRec(); if (!rec) return;
    const f = savedFor(rec);
    if (!f) { dropRec(); return; }           // the game ended, or its save is gone: nothing to go back to
    if (new URLSearchParams(location.search).get("join")) return;          // an invitation to another game: the player chooses (Host / Join asks)
    const want = Date.now() + 90000;
    const wait = () => {
      if (ON.on) return;
      if (typeof lab !== "undefined" && lab.units && lab.units.length && lab.teams && lab.teams.length && window.applySetup) { $("online-status").textContent = `Going back to your online game with ${rec.peerName || "the other player"}...`; rejoin(rec, f); return; }
      if (Date.now() < want) setTimeout(wait, 300);
    };
    wait();
  }

  // ---- the user name line
  function userName() { return SAFE.text($("user-name").value || "", 24).trim(); }
  function initName() {
    let n = ""; try { n = localStorage.getItem(NAME_KEY) || ""; } catch (e) { /* storage off */ }
    $("user-name").value = n;
    $("user-name").addEventListener("change", nameChanged);
    // the player's own team box on the Units page changes the name too (the owner, 2026-12-05: "No reason to hide that ability"): it is the same name
    document.addEventListener("change", (e) => {
      if (!ON.on || e.target.id !== `tname-${ON.slot}`) return;
      e.stopPropagation();                                   // the team box's own handler would rename the team without telling the other player
      const n = e.target.value.trim().slice(0, 24); if (n) $("user-name").value = n;
      nameChanged();
    }, true);
  }
  function nameChanged() {
    try { localStorage.setItem(NAME_KEY, userName()); } catch (e) { /* storage off */ }
    if (ON.on) { say(ON.peer, { t: "hello", ...hello() }); resolveNames(); applyNamesToTeams(); window.drawTeams(); status(); schedulePush(true); }
  }
  // build and engine (code review S3): the two battles stay the same only if both machines run the same engine. The build is the commit the
  // Lab was made from; "desktop" or "browser" says which engine plays (the desktop Lab's own, or the one in the browser)
  const hello = () => ({ name: userName(), proto: window.ONLINE_PROTO, build: lab.info.build || "unknown", released: lab.released || "", engine: lab.info.engine || "unknown" });
  // why two players cannot play together, in words, or "" when they can
  function buildProblem(m) {
    const mine = lab.info.build || "unknown", theirs = m.build || "unknown";
    if ((lab.info.engine || "") === (m.engine || "") && mine !== "unknown" && theirs !== "unknown" && mine !== theirs)
    {
      const which = (build, released) => (released ? `released ${lastUpdated(released)}` : String(build).slice(0, 7));
      return `You and ${ON.peerName} run different versions of BattleROM (${which(mine, lab.released)} here, ${which(theirs, m.released)} there). Both players need the same version: reload the page, or update the Lab, and connect again.`;
    }
    return "";
  }

  // ---- UNITS AND MAPS THE OTHER PLAYER DOES NOT HAVE (the owner, 2026-12-28: "If one side picks a unit the other does not have on file, it needs to get a
  // temporary copy of that unit which is not added to their unit list"; and, on sharing, "preventing malicious actors from doing anything malicious").
  //
  // A PLAYER SENDS FILES AND NEVER ASKS FOR THEM (2026-12-29). Each page sends the text of every unit of ITS OWN team, and the host of every map it chose, once,
  // ahead of the message that names it (`file`). There is no message that asks for a file, so there is no name or path to trust: what can leave this computer is
  // what its player put into the game. (Until then the other page asked by name, and the desktop program took a full path for a name.)
  //
  // WHAT ARRIVES is read by online_safe.js, then by the engine, and is kept in this page's memory for this connection (`ON.got`). A file this page has too, letter
  // for letter, is not used; one that is missing or different here is used in its place for this game (`ON.texts`; a map is lent, lab.js `lendMaps`), so both
  // machines play the same file. Nothing of it enters the unit list or the map list, and nothing is written into the data folder.
  const ownText = new Map();                   // this page's own files, asked of the engine once each: "unit Atlas AS7-K.mtf" -> a promise of the text or null
  const readOwnFile = (kind, id) => {
    const key = `${kind} ${id}`;
    if (!ownText.has(key)) ownText.set(key, api(kind === "map" ? "board" : "unit_text", { id }).then((r) => (r && typeof r.text === "string" ? r.text : null)).catch(() => null));
    return ownText.get(key);
  };
  // EVERY LOBBY MESSAGE GOES OUT THROUGH ONE LINE FOR EACH LINK, so a file is always ahead of the message that names it. `files`: [[kind, id], ...]
  const lines = new WeakMap();                 // peer -> {line: a promise, sent: the files it has had}
  const lineOf = (peer) => { let l = lines.get(peer); if (!l) lines.set(peer, l = { line: Promise.resolve(), sent: new Set() }); return l; };
  function say(peer, m, files) {
    const l = lineOf(peer);
    l.line = l.line.then(async () => {
      for (const [kind, id] of files || []) {
        const key = `${kind} ${id}`;
        if (l.sent.has(key) || peer.state !== "open") continue;
        l.sent.add(key);
        const g = ON.got.get(key);             // a file of the other player's, passed on to a watcher
        const text = g ? g.text : kind === "map" && lab.lent.has(id) ? lab.lent.get(id).text : await readOwnFile(kind, id);
        peer.send({ t: "file", kind, id, text });
      }
      peer.send(m);
    }).catch((e) => console.error(e));
  }
  const unitFiles = (teams) => teams.flatMap((t) => t.units || []).filter((u) => u.unit && !u.mtf_text).map((u) => ["unit", u.unit]);
  const mapFiles = (board) => SAFE.boardIds(board).map((id) => ["map", id]);

  // EVERY MESSAGE THAT ARRIVES waits its turn too: a setup is put on the page before the Ready that follows it is looked at. The link's own words (state, bye...)
  // and the greeting are not kept waiting
  let inLine = Promise.resolve();
  function take(peer, m) {
    if (m.t === "state") { onMessage(m); return; }
    let c = null; try { c = SAFE.message(m); } catch (e) { badMessage(peer, e); return; }
    if (!c) return;
    if (c.t === "hello") { if (peer === ON.peer) onMessage(c); return; }
    if (c.t === "file") { takeFile(peer, c); return; }
    if (!ON.on) { if (peer === ON.peer && ON.early.length < 40) ON.early.push(c); return; }          // the lobby is not open yet (`enter` takes them up)
    readInTurn(peer, c);
  }
  function readInTurn(peer, c) {
    inLine = inLine.then(() => (peer === ON.peer ? onMessage(c) : undefined)).catch((e) => badMessage(peer, e));
  }
  function badMessage(peer, e) {
    console.error(e); peer.note("refused", { e: String((e && e.message) || e) });
    if (peer === ON.peer && ON.on) $("run-error").textContent = `${ON.peerName || "The other player"}: ${(e && e.message) || e}`;
  }
  // a file: its own check (`check`) starts at once and is waited for by the setup that names it
  function takeFile(peer, m) {
    if (peer !== ON.peer) return;
    const key = `${m.kind} ${m.id}`;
    if (ON.got.has(key) || ON.got.size >= SAFE.MAX.files) return;
    const total = [...ON.got.values()].reduce((n, g) => n + (g.raw || "").length, 0);
    const g = { raw: m.text, text: null, why: "it was not sent" };
    ON.got.set(key, g);
    if (m.text === null) { g.check = Promise.resolve(); return; }
    if (total + m.text.length > SAFE.MAX.filesTotal) { g.raw = null; g.why = "too much was sent"; g.check = Promise.resolve(); return; }
    g.check = (async () => {
      if (m.kind === "map") { g.text = SAFE.mapText(m.text); return; }
      const text = SAFE.unitText(m.text), r = await api("unit_eval", { text }), u = r && r.unit;
      if (!u || !u.ok) throw new Error((u && u.why) || (r && r.error) || "the engine could not read it");
      if ([u.walk, u.jump].some((n) => +n > 60) || +u.tons > 600) throw new Error("no unit moves or weighs that much");
      g.text = text;
    })().catch((e) => { g.text = null; g.why = String((e && e.message) || e); });
  }
  const patchTeam = (t) => ({ ...t, units: (t.units || []).map((u) => (!u.mtf_text && ON.texts.has(u.unit) ? { ...u, mtf_text: ON.texts.get(u.unit), custom: u.custom || "the other player's copy" } : u)) });
  const patchSetup = (s) => ({ ...s, teams: (s.teams || []).map(patchTeam), ...lentMaps(s.board) });
  const mixedEngines = () => !!(ON.peerHello && ON.peerHello.engine && lab.info.engine && ON.peerHello.engine !== lab.info.engine);
  // Which files of the other player's are needed for these teams and this map? True when something new came into use (the setup is then put on the page again)
  async function useFiles(teams, board) {
    const peer = ON.peer;
    await UT.listed();              // Combined Arms just switched on: its units are still loading, and none of them is "missing"
    let fresh = false;
    const missing = new Set(), gone = () => peer !== ON.peer || !ON.on;
    for (const [kind, id] of [...unitFiles(teams), ...mapFiles(board)]) {
      if (kind === "map" ? lab.lent.has(id) : ON.texts.has(id)) continue;                          // in use already
      const here = kind === "map" ? lab.boardById.has(id) : lab.byId.has(id), g = ON.got.get(`${kind} ${id}`);
      if (here && (!g || g.raw === null || (!mixedEngines() && (await readOwnFile(kind, id)) === g.raw))) continue;       // the same file is here: ours is used
      if (g) await g.check;
      if (gone()) return false;
      if (!g || g.text === null) { missing.add(id); if (ON.role !== "watcher") $("run-error").textContent = `${ON.peerName}'s ${kind} "${id}" cannot be used here${g ? `: ${g.why}` : ""}. They need to pick another.`; continue; }
      if (kind === "map") lendMaps({ [id]: g.text }); else ON.texts.set(id, g.text);
      fresh = true;
    }
    if (gone()) return false;
    if (ON.waiting.size && !missing.size) $("run-error").textContent = "";          // what could not be used has been replaced
    ON.waiting = missing;
    return fresh;
  }

  // ---- THE PLAYER'S OWN SETUP (the owner, 2026-12-28: "The host picks the Options, the joiner temporarily uses those options when they connect"). The
  // shared setup is written over this page's own (map, options, the other team), so what was here before is kept aside, and put back when the online
  // side ends; a page that was closed instead gets it back when it is next opened. The team the player built in the lobby stays.
  const OWN_KEY = "battlerom.online.own";
  let own = null, ownRelease = null;
  // one tab of this browser looks after it (a second tab must not put it back under a game in progress)
  function holdOwn() {
    if (!navigator.locks || !navigator.locks.request || ownRelease) return Promise.resolve(true);
    return new Promise((res) => {
      navigator.locks.request("battlerom-online-setup", { ifAvailable: true }, (lock) => {
        if (!lock) { res(false); return undefined; }
        res(true); return new Promise((done) => { ownRelease = done; });
      }).catch(() => res(true));
    });
  }
  const readOwn = () => { if (own) return own; try { return JSON.parse(localStorage.getItem(OWN_KEY) || "null"); } catch (e) { return null; } };
  const writeOwn = () => { try { localStorage.setItem(OWN_KEY, JSON.stringify(own)); } catch (e) { /* storage off: kept while the page lives */ } };
  function keepOwn() {
    holdOwn();
    own = readOwn();                 // already kept (a page reloaded in mid-game): the first one is the player's own
    if (own) return;
    window.save();
    let store = null; try { store = JSON.parse(localStorage.getItem(STORE) || "null"); } catch (e) { store = null; }
    if (!store) return;
    own = { store, slot: ON.slot }; writeOwn();
  }
  // the team of the player's own that they keep as it now is; -1 = none (a watcher, or a game started from a save: both teams were the save's)
  function ownTeam(slot) { if (own) { own.slot = slot; writeOwn(); } }
  function restoreOwn() {
    lendMaps(null);
    const kept = readOwn(); own = null;
    try { localStorage.removeItem(OWN_KEY); } catch (e) { /* storage off */ }
    if (ownRelease) { ownRelease(); ownRelease = null; }
    if (!kept) return;
    const mine = kept.slot >= 0 && lab.teams[kept.slot] ? lab.teams[kept.slot].units.slice() : null;
    const hadVehicles = lab.vehicles;
    lab.options = kept.store.options || {}; UT.sync();
    const store = { ...kept.store, teams: kept.store.teams.map((t, i) => {
      if (i !== kept.slot || !mine) return t;
      // the host's options had Combined Arms off and the player's own have it on: what it took out of their team comes back
      const back = !hadVehicles && lab.vehicles ? t.units.filter((u) => /\.blk$/i.test(u.base || u.id) || (lab.byId.get(u.id) || {}).kind) : [];
      return { ...t, units: [...mine, ...back] };
    }) };
    try { localStorage.setItem(STORE, JSON.stringify(store)); } catch (e) { return; }
    window.restore();
    lab.cur = 0; $("team-count").value = lab.teams.length;
    window.save(); window.drawTeams(); window.drawZones(); window.drawBoards(); window.drawOptions(); window.selectTeam(0);
  }
  // on opening the page: an online setup that was left behind (the page closed in the lobby, or after the game) is put away
  function restoreLeftOver() {
    if (!readOwn()) return;
    const want = Date.now() + 90000;
    const wait = async () => {
      if (ON.on) return;
      if (typeof lab !== "undefined" && lab.units && lab.units.length && lab.teams && lab.teams.length && window.restore) {
        const rec = readRec();
        if (rec && savedFor(rec) && !new URLSearchParams(location.search).get("join")) return;      // it is going back into its game
        if (!(await holdOwn()) || ON.on) return;
        restoreOwn(); return;
      }
      if (Date.now() < want) setTimeout(wait, 300);
    };
    wait();
  }

  // the two players' team names: the host's name as typed, the guest's as typed unless it is the same (then "(2)")
  function resolveNames() {
    const mine = userName(), theirs = ON.peerName;
    const host = ON.role === "host" ? mine : theirs, guest = ON.role === "host" ? theirs : mine;
    ON.names = [host, guest.toLowerCase() === host.toLowerCase() ? guest.slice(0, 20) + " (2)" : guest];
  }
  function applyNamesToTeams() { if (ON.save || ON.role === "watcher") return; for (let i = 0; i < 2; i++) if (lab.teams[i]) lab.teams[i].name = ON.names[i]; }

  // ---- the game page: an overlay INSIDE this page, not a new tab (the owner, 2026-12-05, from the logs of a phone game)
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
  // everyone in the lobby (the owner, 2026-12-05: "It should show everyone who's connected"): one line a player, in team order
  function renderRoster() {
    const box = $("online-roster"); if (!box) return;
    if (!ON.on) { box.innerHTML = ""; return; }
    const esc = (x) => String(x).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
    const open = ON.peer && ON.peer.state === "open";
    const state = (ready) => (ON.started ? "in the game" : ready ? "ready" : "not ready");
    // the watchers: the host's own list, or the host's word for it (`roster`)
    const mySeat = ON.role === "watcher" && ON.peer && ON.peer.room ? ON.peer.room.seat : -1;
    const watchRows = peopleWatching().map((w) => `<div class="roster-row${w.seat === mySeat ? " me" : ""}${w.on ? "" : " lost"}"><b>${esc(w.name || "Watcher")}</b>${w.seat === mySeat ? " (you)" : ""} <span class="note">watching &middot; ${w.on ? "connected" : "connection lost"} &middot; ${state(w.ready)}</span></div>`).join("");
    if (ON.role === "watcher") {
      const pl = (ON.roster && ON.roster.players) || [];
      box.innerHTML = [0, 1].map((i) => { const p = pl[i] || {}; return `<div class="roster-row"><b>${esc(p.name || "Player")}</b> <span class="note">${i === 0 ? "host" : "guest"} &middot; ${state(p.ready)}</span></div>`; }).join("") + watchRows;
      return;
    }
    box.innerHTML = [0, 1].map((i) => {
      const me = i === ON.slot, ready = me ? ON.meReady : ON.peerReady;
      const link = me ? "connected" : (open ? "connected" : "connection lost");
      const state = ON.started ? "in the game" : ready ? "ready" : "not ready";
      return `<div class="roster-row${me ? " me" : ""}${!me && !open ? " lost" : ""}"><b>${esc(ON.names[i] || "Player")}</b>${me ? " (you)" : ""} <span class="note">${i === 0 ? "host" : "guest"}${ON.save ? ` &middot; plays ${esc(ON.save.setup.teams[teamOf(i)].name)}` : ""} &middot; ${link} &middot; ${state}</span></div>`;
    }).join("") + watchRows;
  }
  function status() { try { statusBody(); if (ON.role === "host") hostTellsWatchers(); } finally { savedUi(); renderRoster(); if (window.paintReadyFlags) window.paintReadyFlags(); if (window.drawCommit) window.drawCommit(); } }
  function statusBody() {
    const b = $("online-btn"), st = $("online-status"), leave = $("online-leave"), rd = $("ready-btn");
    // the spare slot of the action bar is the lobby's Ready button (the owner, 2026-12-02); Host / Join becomes Lobby once connected
    const showReady = (text, off) => { rd.classList.remove("spare"); rd.removeAttribute("aria-hidden"); rd.removeAttribute("tabindex"); rd.disabled = !!off; rd.querySelector(".l").textContent = text; };
    leave.hidden = !ON.on;
    if (!ON.on) { b.querySelector(".l").textContent = "Host / Join"; b.disabled = false; st.textContent = ""; rd.dataset.mode = ""; if (window.drawSpare) window.drawSpare(); else { rd.classList.add("spare"); rd.disabled = true; } return; }
    rd.dataset.mode = "ready"; rd.classList.remove("on"); rd.removeAttribute("aria-pressed");   // the slot's Spectate toggle (lab_units.js) is not the lobby's
    const closed = ON.peer.state !== "open";
    b.querySelector(".l").textContent = closed ? "Leave online" : "Lobby";
    b.title = closed ? "The link to the other player is down: leave the online game and go back to a normal offline setup" : "";
    const who = ON.peerName || "the other player";
    if (closed) {
      showReady("Reconnect");
      st.textContent = ON.peer.roomGone ? `The connection to ${who} cannot be made again (the game's room has closed). Host a new game and start it "From this browser's saved game".`
        : ON.peer.autoActive ? `Connection to ${who} lost: reconnecting by itself${ON.peer.keepTrying ? " (up to 15 minutes; the game waits)" : " (up to 5 minutes)"}...` : `Connection to ${who} lost.`;
      return;
    }
    if (ON.role === "watcher") {
      const pl = (ON.roster && ON.roster.players) || [], names = pl.map((p) => p.name || "Player").join(" vs ") || "the game";
      if (ON.started) {
        const gone = !frameShown();
        showReady(gone ? "Return to game" : "Watching", !gone); rd.dataset.mode = gone ? "return" : "ready";
        st.textContent = gone ? `The game is not on screen. Press Return to game to go on watching ${names}.` : `Watching ${names}.`; return;
      }
      showReady(ON.meReady ? "Not ready" : "Ready");
      st.textContent = `Watching ${names}. You: ${ON.meReady ? "ready" : "not ready"}. The game starts when everyone is ready.`;
      return;
    }
    if (ON.started) {
      // the game page is gone (closed by accident, or left): the lobby can bring it back, from this browser's save of the game (the owner, 2026-12-02)
      const gone = !frameShown();
      showReady(gone ? "Return to game" : "In a game", !gone); rd.dataset.mode = gone ? "return" : "ready";
      st.textContent = gone ? `The game is not on screen. Press Return to game: ${who} is waiting.` : `Playing ${who}.`; return;
    }
    showReady(ON.meReady ? "Not ready" : "Ready");
    if (ON.save) { st.textContent = `Starting from the saved game "${ON.save.title || "saved game"}": you play ${myTeamName()}, ${who} plays ${ON.save.setup.teams[teamOf(1 - ON.slot)].name}. You: ${ON.meReady ? "ready" : "not ready"} · ${who}: ${ON.peerReady ? "ready" : "not ready"}.`; return; }
    const late = peopleWatching().filter((w) => w.on && !w.ready).map((w) => w.name || "a watcher");
    st.textContent = `Connected to ${who}. You: ${ON.meReady ? "ready" : "not ready"} · ${who}: ${ON.peerReady ? "ready" : "not ready"}.` +
      (late.length ? ` Watching: ${late.join(", ")} (not ready). The game starts when everyone is ready.` : peopleWatching().length ? " The game starts when everyone is ready." : " The game starts when both are ready.");
  }
  function clearReady() { ON.meReady = ON.peerReady = ON.revealed = false; ON.r = ON.nonce = ON.commit = ON.peerCommit = ON.peerR = null; }

  // ---- starting from a saved game
  // the team (an index of the save's setup) a player takes: the host's seat, the guest's the other one
  const teamOf = (slot) => (slot === 0 ? ON.seat : 1 - ON.seat);
  const myTeamName = () => (ON.save ? ON.save.setup.teams[teamOf(ON.slot)].name : ON.names[ON.slot]);
  const savedErr = (m) => { $("run-error").textContent = m; };
  function savedUi() {
    const box = $("saved-ui"); if (!box) return;
    const host = ON.on && ON.role === "host" && !ON.started && ON.peer && ON.peer.state === "open";
    box.hidden = !host;
    if (!host) return;
    const sel = $("saved-seat");
    $("saved-mem").hidden = !window.savedGame || !window.savedGame();
    sel.hidden = $("saved-clear").hidden = !ON.save;
    sel.parentElement.hidden = !ON.save;               // the "You play" label around it
    if (ON.save) {
      const want = ON.save.setup.teams.map((t) => t.name).join("|");
      if (sel.dataset.key !== want) { sel.innerHTML = ON.save.setup.teams.map((t, i) => `<option value="${i}">${String(t.name).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c])}</option>`).join(""); sel.dataset.key = want; }
      sel.value = String(ON.seat);
    }
  }
  // The two players are the two teams' people from the saved point on: a team that was a bot in the save is handed over by an `at_resume` branch
  // (engine timeline.rs), written into the list once (the file the guest is sent already has it)
  function prepSaved(f) {
    const handed = f.orders.events.some((e) => e.branch && e.branch.at_resume);
    const bots = f.setup.teams.filter((t) => t.bot !== "human").map((t) => ({ team: t.name, by: "human" }));
    if (!handed && bots.length) f.orders.events.push({ branch: { at_resume: true, control: bots } });
  }
  function takeSaved(text) {
    let f = null; try { f = JSON.parse(text); } catch (e) { f = null; }
    if (!f || !(f.battlerom_game || f.combatlab_game) || !f.orders || !Array.isArray(f.orders.events) || !f.setup || !Array.isArray(f.setup.teams)) return savedErr("That is not a BattleROM saved game.");
    if (f.setup.teams.length !== 2) return savedErr("An online game has two teams: this saved game has " + f.setup.teams.length + ".");
    // the same reading the other player's page gives it, so both start from the same file (it keeps nothing of an earlier online game's connection)
    try { f = SAFE.saved(f); } catch (e) { return savedErr(e.message); }
    if (!f.title) f.title = f.setup.teams.map((t) => t.name).join(" vs ");
    prepSaved(f); ON.save = f; clearReady();
    const h = f.setup.teams.findIndex((t) => t.bot === "human"); ON.seat = h >= 0 ? h : 0;     // the team a person played is the host's, unless they choose
    ON.applying = true;
    try { window.applySetup(f.setup); lab.teams.forEach((t) => { t.bot = "human"; }); window.drawTeams(); } finally { ON.applying = false; }
    ownTeam(-1); ON.waiting = new Set();
    savedErr(""); sendSaved(); status();
  }
  // the whole file goes over in pieces (a long game's list is large; one message of that size is not safe on every browser)
  function sendSaved() {
    if (!ON.on || !ON.save || ON.role !== "host" || ON.peer.state !== "open") return;
    const txt = JSON.stringify(ON.save), N = 40000, n = Math.max(1, Math.ceil(txt.length / N));
    for (let i = 0; i < n; i++) say(ON.peer, { t: "saved", i, n, seat: ON.seat, data: txt.slice(i * N, (i + 1) * N) }, i ? [] : [...unitFiles(ON.save.setup.teams), ...mapFiles(ON.save.setup.board)]);
  }
  async function receiveSaved(m) {
    if (!ON.rx || ON.rx.n !== m.n || m.i === 0) ON.rx = { n: m.n, parts: [] };
    if (m.i >= m.n) return;
    ON.rx.parts[m.i] = m.data;
    if (ON.rx.parts.filter((x) => x !== undefined).length < m.n) return;
    const txt = ON.rx.parts.join(""); ON.rx = null;
    ON.seat = m.seat;
    let f = null; try { f = SAFE.saved(JSON.parse(txt)); } catch (e) { return savedErr("The saved game that came over the connection could not be read."); }
    ON.save = f; clearReady(); ownTeam(-1);
    const show = () => {
      ON.applying = true;
      try { f.setup = patchSetup(f.setup); window.applySetup(f.setup); lab.teams.forEach((t) => { t.bot = "human"; }); window.drawTeams(); } finally { ON.applying = false; }
    };
    show(); status();
    if (await useFiles(f.setup.teams, f.setup.board) && ON.save === f) show();
    status();
  }
  function clearSaved(tellPeer) {
    if (!ON.save) return;
    ON.save = null; ON.rx = null; clearReady(); ownTeam(ON.slot);
    if (tellPeer && ON.peer && ON.peer.state === "open") say(ON.peer, { t: "nosaved" });
    window.drawTeams(); status(); if (ON.role === "guest" || tellPeer) push(true);
  }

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
      const ro = !!ON.save || ON.role === "watcher" || i === other;
      panel.inert = ro; panel.style.opacity = ro ? "0.85" : "";
      if (i === ON.slot) { const n = $(`tname-${i}`), bt = $(`tbot-${i}`); if (n) n.title = "Your name: the other player sees it too"; if (bt) bt.disabled = true; }
    }
    const sel = $("ub-addto"); if (sel) { sel.value = lab.addTo; sel.disabled = true; }
    const guest = ON.role !== "host" || !!ON.save;      // a saved game's map and options are the save's: nobody changes them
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
  const refuse = () => { if (ON.role === "watcher") { $("run-error").textContent = "You are watching this game: the teams are the players'."; return; } $("run-error").textContent = `That is ${ON.peerName || "the other player"}'s team: only they can change it. Press your own team's chip first.`; };
  const addUnits0 = window.addUnits; window.addUnits = function (t) { if (!mine(t)) { refuse(); return; } return addUnits0.apply(this, arguments); };
  const addFiles0 = window.addFiles; if (addFiles0) window.addFiles = function (t) { if (!mine(t)) { refuse(); return; } return addFiles0.apply(this, arguments); };
  // after every redraw of the teams
  const drawTeams0 = window.drawTeams;
  window.drawTeams = function () { drawTeams0.apply(this, arguments); applyLocks(); };

  // ---- sending my side
  let pushTimer = null;
  function schedulePush(now) {
    if (!ON.on || ON.applying || ON.started || lab.quiet || ON.save || ON.role === "watcher") return;
    // an edit while either side was Ready takes both Ready marks off: the message must go even if the team came out the same (edited and put back),
    // so the other page clears its marks too
    const clearing = !!(ON.meReady || ON.peerReady);
    if (clearing) { clearReady(); status(); }
    clearTimeout(pushTimer);
    pushTimer = setTimeout(() => { pushTimer = null; push(clearing); }, now ? 0 : 300);
  }
  function push(force) {
    if (!ON.on || ON.peer.state !== "open" || ON.role === "watcher") return;
    if (ON.save) { sendSaved(); return; }
    const s = window.setup();
    const msg = ON.role === "host" ? { t: "setup", setup: s } : { t: "team", team: s.teams[1] };
    // never send the same thing twice in a row: a page that only re-draws what it was just told has nothing to say (the second safeguard
    // against two pages answering each other forever)
    const sig = JSON.stringify(msg); if (sig === ON.lastSent && !force) return; ON.lastSent = sig;
    // the files of this player's own team, and the host's maps, go ahead of it: never one the other player named
    say(ON.peer, msg, ON.role === "host" ? [...unitFiles([s.teams[0]]), ...mapFiles(s.board)] : unitFiles([s.teams[1]]));
  }
  const save0 = window.save;
  window.save = function () { save0.apply(this, arguments); if (ON.on) schedulePush(false); };

  // ---- receiving the other side
  // `again`: the same message put on the page a second time, once its units are here. That is no edit: nobody's Ready mark goes
  function applyIncoming(fn, again) {
    ON.applying = true;
    try { fn(); applyNamesToTeams(); lab.teams.forEach((t) => { t.bot = "human"; }); window.drawTeams(); } finally { ON.applying = false; }
    if (!again) clearReady();
    status();
  }
  async function showSetup(sent) {
    const show = (again) => applyIncoming(() => { const mine = window.setup().teams[1]; window.applySetup({ ...sent, teams: [patchTeam(sent.teams[0]), mine] }); }, again);
    show(false);
    if (await useFiles([sent.teams[0]], sent.board)) show(true);
    status();
  }
  async function showTeam(sent) {
    const show = (again) => applyIncoming(() => { const s = window.setup(); s.teams[1] = patchTeam(sent); window.applySetup(s); }, again);
    show(false);
    if (await useFiles([sent], null)) show(true);
    status();
  }
  async function onMessage(m) {
    if (m.t === "state") {
      // the link is made, or made again: what was on its way when it dropped is lost, so this side says everything afresh, and nobody is Ready
      if (m.state === "open" && ON.on && ON.peer) { lineOf(ON.peer).sent.clear(); if (!ON.started && ON.role !== "watcher") { clearReady(); push(true); } }
      status(); return;
    }
    if (m.t === "hello") {
      ON.peerName = String(m.name || "Player").slice(0, 24); ON.peerHello = m;
      if (!ON.role) return;   // the connect window has not told us who hosts yet: `connect` replays this message
      if (ON.on) { resolveNames(); applyNamesToTeams(); window.drawTeams(); status(); return; }
      const why = buildProblem(m);
      // a connection that is refused is forgotten whole: its greeting and seat must not be taken for the next one's
      if (why) { $("run-error").textContent = why; ON.peer.close(); ON.peer = null; ON.peerHello = null; ON.role = null; return; }
      enter();
      // a desktop Lab and a browser play the battle with two different builds of the engine: allowed, but the two may part (the game says OUT OF STEP)
      if (m.engine && lab.info.engine && m.engine !== lab.info.engine)
        $("run-error").textContent = `${ON.peerName} plays in ${m.engine === "browser" ? "a browser" : "the desktop program"} and you in ${lab.info.engine === "browser" ? "a browser" : "the desktop program"}. The game should work, but if it says OUT OF STEP, play with both on the same one.`;
      return;
    }
    if (!ON.on) return;
    if (m.t === "roster") { if (ON.role !== "host") { ON.roster = m; status(); } return; }
    if (ON.role === "watcher") return watcherMessage(m);
    // the saved game, the seats and the map are the host's to choose: only the joiner takes them from the other side
    if (["saved", "nosaved", "seat", "setup", "start"].includes(m.t) && ON.role !== "guest") return;
    if (m.t === "saved") return receiveSaved(m);
    if (m.t === "nosaved") { if (ON.save) { ON.save = null; ON.rx = null; clearReady(); ownTeam(ON.slot); window.drawTeams(); status(); push(true); } return; }
    if (m.t === "seat" && ON.save) { ON.seat = m.seat; clearReady(); status(); return; }
    if (ON.save && (m.t === "setup" || m.t === "team")) return;
    if (m.t === "setup") return showSetup(m.setup);
    if (m.t === "team" && ON.role === "host") return showTeam(m.team);
    if (m.t === "ready") {
      if (m.on && !m.commit) return;
      // THE DICE: a number is settled (its commit) before the other side's is known; when one player's changes, so does the other's
      const told = ON.revealed && (!m.on || m.commit !== ON.peerCommit);
      ON.peerReady = m.on; ON.peerCommit = m.on ? m.commit : null;
      if (!m.on || told) { ON.revealed = false; ON.peerR = null; }
      if (ON.meReady && (told || !m.on)) await roll();
      status(); maybeReveal();
    } else if (m.t === "reveal") {
      if (!ON.peerCommit || ON.peerR != null) return;
      if ((await sha(`${m.r}:${m.nonce}`)) !== ON.peerCommit) { abort(`${ON.peerName}'s dice seed did not check out, so the game was not started.`); return; }
      ON.peerR = m.r; checkStart();
    } else if (m.t === "start") {
      // only after this player pressed Ready, and with the dice the two numbers give
      if (ON.started || !ON.meReady || !ON.revealed || ON.peerR == null) return;
      if (m.saved !== !!ON.save) { abort("The saved game did not arrive in time, so the game was not started."); return; }
      if (m.seed !== (ON.save ? String(ON.save.seed) : String(gameSeed()))) { abort(`${ON.peerName}'s dice seed did not check out, so the game was not started.`); return; }
      if (ON.save) ON.save.setup = patchSetup(ON.save.setup);
      launch(ON.save ? ON.save.setup : patchSetup(m.setup), m.seed, m.saved);
    } else if (m.t === "abort") {
      abort(m.why || "The other player cancelled.", true);
    }
  }
  function abort(why, fromPeer) {
    if (!fromPeer && ON.peer) say(ON.peer, { t: "abort", why });
    clearReady(); status(); $("run-error").textContent = why;
  }

  // ---- entering and leaving online mode
  function enter() {
    ON.on = true; ON.onAt = Date.now(); ON.slot = ON.role === "host" ? 0 : ON.role === "guest" ? 1 : -1;
    $("online-box").classList.remove("open");     // the name box (opened to ask for a name) floats over the page: put it away once connected
    ON.texts = new Map(); ON.waiting = new Set();
    keepOwn();
    if (ON.role === "watcher") {                 // the host's page sends the setup and the people (`setup`, `roster`) as soon as the link opens
      ON.applying = true;
      try { lab.teams.forEach((t) => { t.bot = "human"; }); window.drawTeams(); window.selectTeam(0); } finally { ON.applying = false; }
      say(ON.peer, { t: "wsync" });            // what came before this page knew it was a watcher was not taken: the host's page sends it again
      ON.early.splice(0).forEach((m) => readInTurn(ON.peer, m));
      status(); return;
    }
    resolveNames();
    ON.applying = true;
    try { window.setTeamCount(2); applyNamesToTeams(); lab.teams.forEach((t) => { t.bot = "human"; }); lab.addTo = ON.slot; window.drawTeams(); window.selectTeam(ON.slot); } finally { ON.applying = false; }
    status();
    push(true);
    ON.early.splice(0).forEach((m) => readInTurn(ON.peer, m));
  }
  // LEAVE during an unfinished game (REJOIN): asked first; the game is not lost: its record stays, so Host / Join (or opening the page again) goes back to it
  function leave(asked) {
    const inGame = ON.on && ON.started && ON.game && ON.role !== "watcher";
    if (inGame && asked !== true && !confirm(`Leave the online game with ${ON.peerName || "the other player"}?\n\nYou can come back to it: press Host / Join, or open BattleROM again on this device.`)) return;
    if (inGame) writeRec();
    teardown(true);
  }
  // everything of the online side put away: the game page, the link (with a goodbye when it is our choice), the boxes, the teams back to a normal setup
  function teardown(sayBye) {
    if (frameAlive()) window.closeGameFrame();
    if (ON.peer) { if (sayBye && ON.role !== "watcher") ON.peer.bye(); else ON.peer.close(); }
    for (const w of ON.watchers.values()) w.peer.close();
    $("online-box").classList.remove("open");       // the box must not stay up with nothing to close it (the Lobby button only starts a new connection now)
    ON.on = false; ON.peer = null; ON.started = false; ON.save = null; ON.rx = null; ON.watchers = new Map(); ON.wstream = []; ON.feedId = null; ON.roster = null; ON.role = null;
    ON.peerHello = null; ON.got = new Map(); ON.early = []; ON.texts = new Map(); ON.waiting = new Set();
    clearReady(); unlock(); restoreOwn(); window.drawTeams(); status();
  }
  // THE OTHER PLAYER LEFT THE GAME ON PURPOSE ("bye"): nobody is coming back to this room, so the online side ends here at once and the lobby is a normal offline
  // setup again (the owner, 2026-12-19). The game's save stays: it can be continued from "From this browser's saved game".
  function peerLeft() {
    const who = ON.peerName || "The other player", wasStarted = ON.started;
    dropRec();
    teardown(false);
    $("run-error").textContent = `${who} left the game${wasStarted ? ". The online game is over here" : ""}. You are back in a normal offline setup${wasStarted ? "; the game is kept in this browser's saved game" : ""}.`;
  }
  async function connect(joinCode) {
    if (!userName()) { $("run-error").textContent = "Type your name in the Online box first: it becomes your team's name."; $("user-name").focus(); return; }
    $("run-error").textContent = "";
    // an unfinished online game: going back to it is the first choice; starting a new one is asked twice (the old one can then only be played from a save)
    const rec = readRec();
    if (rec && savedFor(rec)) {
      const who = rec.peerName || "the other player";
      if (confirm(`You have an unfinished online game with ${who}. Go back to it?\n\nOK: go back to the game.\nCancel: other choices.`)) { await rejoin(rec, savedFor(rec)); return; }
      if (!confirm(`Start a NEW online game instead?\n\nThe unfinished game with ${who} will no longer reconnect by itself; it can only be continued later from a saved game (Host, then "From this browser's saved game").`)) return;
      dropRec();
    }
    const peer = new window.OnlinePeer();
    wirePeer(peer);
    ON.peer = peer; ON.role = null; ON.peerHello = null; ON.got = new Map(); ON.early = [];       // nothing of an earlier try counts
    if (readOwn() && await holdOwn()) restoreOwn();
    const role = await window.onlineConnectDialog(peer, joinCode ? { joinCode } : {});
    if (!role) { ON.peer = null; return; }
    ON.role = role;
    // the other side's hello may already be in: `enter` runs when it arrives (or now, if it came before the role was known)
    if (ON.peerHello && !ON.on) onMessage(ON.peerHello);
  }
  async function reconnect() {
    const peer = ON.peer;
    // the Leave button lives in the Lobby box, which is shut: a Reconnect that has nothing new to try opens it, so there is always a way out (2026-12-18)
    if (peer && peer.autoActive) { $("online-box").classList.add("open"); }
    if (peer && !peer.left && peer.retry()) { status(); return; }       // the same room, at once: nothing to type (REJOIN)
    const role = await window.onlineConnectDialog(peer, { only: ON.role === "host" ? "host" : ON.role === "watcher" ? "watch" : "join", title: "Reconnect" });
    if (role) { status(); if (!ON.started) push(true); }
  }

  // ---- Ready, the seed, the start
  const sha = async (text) => Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)))).map((b) => b.toString(16).padStart(2, "0")).join("");
  async function toggleReady() {
    if (ON.peer.state !== "open") return reconnect();
    // a watcher has no dice to settle: its Ready only says it is there
    if (ON.role === "watcher") { ON.meReady = !ON.meReady; say(ON.peer, { t: "ready", on: ON.meReady }); status(); return; }
    if (ON.meReady) { clearReady(); say(ON.peer, { t: "ready", on: false }); status(); return; }
    if (pushTimer) { clearTimeout(pushTimer); pushTimer = null; push(false); }          // an edit made a moment ago goes ahead of the Ready
    const peer = ON.peer; await inLine;                                                  // and what the other player sent is read first
    if (peer !== ON.peer || ON.meReady || peer.state !== "open") return;
    const err = problem();
    if (err) { $("run-error").textContent = err; return; }
    $("run-error").textContent = "";
    await roll();
    status(); maybeReveal();
  }
  // this player's number for the dice, and its commit, which is all the other side is told until both are ready
  async function roll() {
    const a = new Uint32Array(5); crypto.getRandomValues(a);
    const r = a[0], nonce = [...a.slice(1)].map((x) => x.toString(16)).join("");
    const commit = await sha(`${r}:${nonce}`);
    ON.r = r; ON.nonce = nonce; ON.commit = commit; ON.meReady = true;
    say(ON.peer, { t: "ready", on: true, commit });
  }
  const gameSeed = () => ((ON.r ^ ON.peerR) >>> 0) || 1;
  function problem() {
    if (ON.waiting.size) return `${ON.peerName} needs to pick something else in place of ${[...ON.waiting].slice(0, 3).join(", ")}: it cannot be used here.`;
    const b = window.setup().board, ids = typeof b === "string" ? [b] : [...(b.grid || []).flat(), ...(b.playlist || []).flatMap((x) => (typeof x === "string" ? [x] : (x.grid || []).flat()))];
    const lost = ids.find((id) => id && !lab.boardById.has(id));
    if (lost) return `This BattleROM does not have the map "${lost}": the host needs to pick another.`;
    if (ON.save) return "";
    if (!window.mapCheck().ok) return "The map is not ready: see the Map page.";
    const zp = window.zonesProblem(); if (zp) return zp + " See the Map page.";
    const empty = lab.teams.findIndex((t) => !t.units.length);
    if (empty >= 0) return `${lab.teams[empty].name} has no units yet.`;
    return "";
  }
  function maybeReveal() {
    if (ON.meReady && ON.peerReady && !ON.revealed) { ON.revealed = true; say(ON.peer, { t: "reveal", r: ON.r, nonce: ON.nonce }); }
    checkStart();
  }
  function checkStart() {
    if (!(ON.revealed && ON.peerR != null) || ON.role !== "host" || ON.started) return;
    if (peopleWatching().some((w) => w.on && !w.ready)) return;          // everyone connected must be ready: a watcher's Ready comes back here
    if (ON.save) {            // the dice are the save's own: no seed is made
      const seed = String(ON.save.seed);
      ON.save.setup = patchSetup(ON.save.setup);
      say(ON.peer, { t: "start", seed, saved: true });
      launch(ON.save.setup, seed, true);
      return;
    }
    const seed = gameSeed();
    let s = patchSetup(window.setup());
    s.teams = s.teams.map((t) => ({ ...t, bot: "human" }));
    s.battles = 1; s.seed = seed; s.threads = 0;
    try { s = SAFE.setup(s); } catch (e) { abort(e.message); return; }          // the joiner's page reads it the same way: both play the same setup
    say(ON.peer, { t: "start", setup: s, seed }, unitFiles([s.teams[0]]));
    launch(s, seed);
  }
  async function launch(setupObj, seed, saved) {
    ON.started = true; ON.game = { setup: setupObj, seed, saved: !!saved, myTeam: myTeamName() };
    if (ON.role === "host") { for (const w of ON.watchers.values()) w.ready = false; newStream(); }   // the watchers' Ready is for one game
    ON.peer.keepTrying = true; ON.peer.afterGame = false; takeLock(); writeRec(); ON.peer.touch(); status();
    const want = Date.now() + 20000;
    openGame("play.html?online=1");
    while (!frameAlive() || typeof ON.frame.contentWindow.startOnline !== "function") {
      if (Date.now() > want) { window.closeGameFrame(); ON.started = false; clearReady(); status(); $("run-error").textContent = "The game page did not open: press Ready again."; return; }
      await new Promise((r) => setTimeout(r, 200));
    }
    ON.frame.contentWindow.startOnline(setupObj, seed, ON.game.myTeam, ON.slot, false, saved ? ON.save : null);
  }
  // the play page tells the lobby the game is over
  ON.gameOver = () => { if (ON.role === "watcher") { ON.started = false; clearReady(); status(); return; } ON.started = false; ON.save = null; dropRec(); if (ON.peer) { ON.peer.keepTrying = false; ON.peer.afterGame = true; } clearReady(); window.drawTeams(); status(); };
  // the game page's Menu, Leave the online game (it asked already)
  ON.leaveGame = () => leave(true);

  // ---- WATCHERS (the module comment)
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const WATCH_LOST_SHOWN_MS = 5 * 60 * 1000;      // a watcher whose link is lost stays on the list this long (a reload joins again on a new seat)
  // the people watching: the host's own list, or the host's word for it
  function peopleWatching() {
    if (ON.role === "host") {
      const now = Date.now();
      return [...ON.watchers.values()].filter((w) => w.hello && (w.peer.state === "open" || now - (w.lostAt || now) < WATCH_LOST_SHOWN_MS))
        .map((w) => ({ seat: w.seat, name: w.name, ready: w.ready, on: w.peer.state === "open" }));
    }
    return (ON.roster && ON.roster.watchers) || [];
  }
  // a player's Ready, for the team boxes' flags (lab_units.js `readyFlag`)
  ON.readyOf = (ti) => (ON.role === "watcher" ? !!(ON.roster && ON.roster.players && ON.roster.players[ti] && ON.roster.players[ti].ready) : ti === ON.slot ? ON.meReady : ti === 1 - ON.slot ? ON.peerReady : false);
  const newFeedId = () => { const a = new Uint32Array(2); crypto.getRandomValues(a); return a[0].toString(36) + a[1].toString(36); };
  // HOST: a new stream (a new game, or a host page that was reloaded): every watcher's link starts its game events again from the first
  function newStream() {
    ON.feedId = newFeedId(); ON.lastI = -1;
    ON.wstream = [{ w: "start", setup: ON.game.setup, seed: String(ON.game.seed), names: ON.names }];
    for (const w of ON.watchers.values()) { w.peer.outbox = []; w.peer.sendGame(ON.wstream[0]); say(w.peer, { t: "whost", feedId: ON.feedId, started: true }); }
  }
  function streamOut(m) { if (ON.role !== "host" || !ON.started || !ON.wstream.length) return; ON.wstream.push(m); for (const w of ON.watchers.values()) w.peer.sendGame(m); }
  // a game page that came back (the lobby's Return to game) plays the save back silently and then shows again the steps after the last answer it
  // saved: those are in the stream already (a step's number, `i`, is the same in every run of the battle)
  // a declaration (history.rs `decl_item`) is numbered by the step it follows and its place after it, `d`: it sorts between that step and the next
  ON.feedOut = (items) => { for (const it of items) { if (typeof it.i === "number") { const k = it.i * 1000 + (it.d || 0); if (k <= ON.lastI) continue; ON.lastI = k; } streamOut({ f: it }); } };
  ON.feedEnd = (end) => streamOut({ e: end });
  // HOST: what the guest and the watchers are told when it changes: the people, and (to the watchers, before the game) the setup
  let rosterSig = "", setupSig = "";
  function hostTellsWatchers(force) {
    if (!ON.on || ON.role !== "host") return;
    const roster = { t: "roster", players: [0, 1].map((i) => ({ name: ON.names[i] || "", ready: i === 0 ? ON.meReady : ON.peerReady })), watchers: peopleWatching() };
    const rs = JSON.stringify(roster);
    if (rs !== rosterSig || force) {
      rosterSig = rs;
      if (ON.peer && ON.peer.state === "open") say(ON.peer, roster);
      for (const w of ON.watchers.values()) if (w.peer.state === "open") say(w.peer, roster);
    }
    if (ON.started || !ON.watchers.size) return;
    const setupMsg = { t: "setup", setup: ON.save ? ON.save.setup : window.setup() };
    const ss = JSON.stringify(setupMsg);
    if (ss !== setupSig || force) { setupSig = ss;
      // a watcher gets the host's own files, and of the joiner's only what the joiner sent here
      const t = setupMsg.setup.teams, files = [...unitFiles(ON.save ? t : [t[0]]), ...(ON.save ? [] : unitFiles([t[1]]).filter(([k, id]) => ON.got.has(`${k} ${id}`))), ...mapFiles(setupMsg.setup.board)];
      for (const w of ON.watchers.values()) if (w.peer.state === "open") say(w.peer, setupMsg, files);
    }
  }
  function onWatcher(w, sent) {
    let m = sent;
    if (sent.t !== "state") { try { m = SAFE.message(sent); } catch (e) { m = null; } if (!m) return; }
    if (m.t === "state") {
      if (m.state === "open") {
        w.lostAt = 0;
        lineOf(w.peer).sent.clear();
        say(w.peer, { t: "hello", ...hello() });
        say(w.peer, { t: "whost", feedId: ON.feedId, started: !!ON.started });
        hostTellsWatchers(true);
      } else if (m.state === "closed" && !w.lostAt) w.lostAt = Date.now();
      status(); return;
    }
    if (m.t === "hello") { w.hello = true; w.name = String(m.name || "Watcher").slice(0, 24); status(); return; }
    if (m.t === "wsync") { say(w.peer, { t: "whost", feedId: ON.feedId, started: !!ON.started }); hostTellsWatchers(true); return; }
    if (m.t === "ready") { w.ready = !!m.on; status(); checkStart(); }
  }
  function watcherFor(seat, era) {
    let w = ON.watchers.get(seat);
    // the relay handed an idle seat to a NEW watcher (handler.js watchSit: its `era` rose): the old watcher's link, name and numbered events are not its
    if (w && era !== undefined && w.era !== undefined && w.era !== era) { try { w.peer.close(); } catch (e) { /* already closed */ } ON.watchers.delete(seat); w = null; }
    if (w) return w;
    w = { seat, era, peer: new window.OnlinePeer(), name: "", ready: false, hello: false, lostAt: 0, gen: -1 };
    for (const m of ON.wstream) w.peer.sendGame(m);          // a watcher who joins late gets the whole battle so far (sent when its link opens)
    w.peer.on((m) => onWatcher(w, m));
    ON.watchers.set(seat, w);
    return w;
  }
  // HOST: look for watchers waiting for a reply, and answer them (METERING: every look is one request to the relay). Every 5 s in the lobby's
  // first 10 minutes, then every 20 s; in a game now and then (every 15 s while a watcher's link is lost, and in the game's first 3 minutes, when
  // a late watcher is most likely; every 90 s after). A relay that does not know the room or its watch seats (an older relay) is not asked again.
  let pollRun = false;
  async function watchPoll() {
    if (pollRun) return; pollRun = true;
    let lastStart = 0, dead = "";
    for (;;) {
      if (ON.started && !lastStart) lastStart = Date.now(); else if (!ON.started) lastStart = 0;
      const anyLost = [...ON.watchers.values()].some((w) => w.peer.state !== "open" && w.hello);
      await sleep(!ON.started ? (Date.now() - (ON.onAt || 0) < 600000 ? 5000 : 20000) : anyLost || Date.now() - lastStart < 180000 ? 15000 : 90000);
      const room = ON.on && ON.role === "host" && ON.peer && ON.peer.room;
      if (!room || !room.token || room.code === dead || ON.peer.roomGone || !window.onlineRelay || !window.onlineRelay.url()) continue;
      let r = null; try { r = await window.onlineRelay.call("GET", `/room/${room.code}/watch?t=${encodeURIComponent(room.token)}`); } catch (e) { continue; }
      if (r && (r.status === 404 || r.status === 403)) { dead = room.code; continue; }
      if (!r || !r.ok || !Array.isArray(r.json.seats)) continue;
      for (const s of r.json.seats) {
        const w = watcherFor(s.seat, s.era || 0);
        if (w.gen === s.gen) continue;            // answered already: the relay has not seen it yet
        try {
          const answer = await w.peer.join(s.offer);
          const put = await window.onlineRelay.call("POST", `/room/${room.code}/watch/${s.seat}/answer`, { answer, gen: s.gen, token: room.token });
          if (put.ok) w.gen = s.gen;
        } catch (e) { console.error(e); }
      }
    }
  }
  // WATCHER: what the host's page says
  async function watcherMessage(m) {
    if (m.t === "setup") {
      const show = () => {
        ON.applying = true;
        try { window.applySetup(patchSetup(m.setup)); lab.teams.forEach((t) => { t.bot = "human"; }); window.drawTeams(); } finally { ON.applying = false; }
        status();
      };
      show();
      if (await useFiles(m.setup.teams, m.setup.board)) show();
      status(); return;
    }
    if (m.t === "whost") {
      // a different stream (a new game, or the host's page was reloaded): the battle is shown again from its start
      const fresh = ON.feedId != null && m.feedId !== ON.feedId;
      ON.feedId = m.feedId;
      if (fresh && frameAlive()) window.closeGameFrame();
      if (m.started) { ON.started = true; ON.peer.keepTrying = true; ON.peer.afterGame = false; if (!frameAlive()) launchWatch(); }
      status();
    }
  }
  // WATCHER: the game page, which plays the host's stream from its first event (play_report.js `onlineWatchBoot`)
  function launchWatch() {
    ON.peer.rewindTo(0);
    openGame("play.html?online=1&watch=1");
    status();
  }

  // ---- wiring
  initName();
  watchPoll();
  $("online-btn").addEventListener("click", () => {
    if (!ON.on) return connect(ON.pendingJoin);
    // the link is down: this button is the way out (Leave), so a dead game never locks the front page (the owner, 2026-12-19)
    if (ON.peer && ON.peer.state !== "open") return leave();
    $("online-box").classList.toggle("open");           // Lobby: the name, the status and Leave
  });
  // The error toast (#run-error) and the online box / runs pop-up all float at the bottom edge of the info bar; the toast sat ON TOP of the box
  // (the owner, 2026-12-19: "Add your name" was covered by the warning that asks for a name). The toast now rises above whichever box is open.
  if (typeof ResizeObserver === "function") {
    const lift = () => { let h = 0; for (const id of ["online-box", "runs-pop"]) { const e = $(id); if (e) h = Math.max(h, e.offsetHeight); } document.documentElement.style.setProperty("--float-lift", h + "px"); };
    const ro = new ResizeObserver(lift); for (const id of ["online-box", "runs-pop"]) { const e = $(id); if (e) ro.observe(e); }
    lift();
  }
  // the box floats over the bottom of the page: a click anywhere else, or Escape, puts it away
  document.addEventListener("pointerdown", (e) => { const bx = $("online-box"); if (bx.classList.contains("open") && !bx.contains(e.target) && !$("online-btn").contains(e.target)) bx.classList.remove("open"); });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape") $("online-box").classList.remove("open"); });
  // RETURN TO GAME: the game page that is only hidden (it went on behind the lobby) is shown again; one that is gone is replaced by a new one
  // that resumes the game from this browser's save and takes the connection this page holds
  async function returnToGame() {
    if (ON.role === "watcher") { if (frameAlive()) { ON.frame.style.display = ""; status(); } else launchWatch(); return; }
    if (!ON.game) return;
    if (ON.role === "host" && !ON.wstream.length) newStream();          // a host page that was reloaded: its watchers start again from here
    if (frameAlive()) { ON.frame.style.display = ""; status(); return; }
    openGame("play.html?online=1&resume=1");
    const want = Date.now() + 20000;
    while (!frameAlive() || typeof ON.frame.contentWindow.startOnline !== "function") {
      if (Date.now() > want) { window.closeGameFrame(); $("run-error").textContent = "The game page did not open: press Return to game again."; return; }
      await new Promise((r) => setTimeout(r, 200));
    }
    status();
    ON.frame.contentWindow.startOnline(ON.game.setup, ON.game.seed, ON.game.myTeam || myTeamName(), ON.slot, true);
  }
  // the action bar's Ready button and the big hold-to-start button (lab_units.js `startNow`) do the same thing
  ON.press = () => {
    if (!ON.on) return;
    const m = $("ready-btn").dataset.mode;
    if (m === "return") returnToGame(); else if (m === "ready") toggleReady();
  };
  $("ready-btn").addEventListener("click", ON.press);
  setInterval(() => { if (ON.on && ON.started) status(); }, 1500);          // notices a closed game page
  $("online-leave").addEventListener("click", () => leave());
  $("saved-file").addEventListener("change", (e) => { const f = e.target.files[0]; e.target.value = ""; if (f) { const rd = new FileReader(); rd.onload = () => takeSaved(String(rd.result)); rd.readAsText(f); } });
  $("saved-mem").addEventListener("click", () => { let t = null; try { t = localStorage.getItem("bm_save"); } catch (e) { /* storage off */ } if (t) takeSaved(t); else savedErr("This browser holds no saved game."); });
  $("saved-seat").addEventListener("change", (e) => { ON.seat = +e.target.value; clearReady(); if (ON.peer.state === "open") say(ON.peer, { t: "seat", seat: ON.seat }); status(); });
  $("saved-clear").addEventListener("click", () => clearSaved(true));
  // a link with a code ("index.html?join=BR1-...") opens the join window after the name is typed
  const code = new URLSearchParams(location.search).get("join");
  if (code) { ON.pendingJoin = code; $("online-status").textContent = "You were invited to a game: type your name, then press Play online."; if (userName() && confirm("This link invites you to an online game. Join it now? Only press OK if you know who sent it.")) setTimeout(() => connect(code), 400); }   // asked first (2026-12-17 hardening): a link must not join a stranger's game by itself
  status();
  autoRejoin();
  restoreLeftOver();
})();
