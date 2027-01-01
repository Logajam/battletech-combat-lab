"use strict";
// BATTLEROM play page. Talks to the BattleROM engine: play_poll / play_answer / play_query (engine/core/src/play_session.rs).
// One question at a time: the engine waits. This page shows what it asks (move order, stand up, MASC, move, spot, TAG, target,
// weapons, physical attack, End Phase switches) and sends the answer; while a question waits it can also ask the engine for
// a route, re-price a weapon after a mode / ammunition change, and set equipment switches.
// THIS PAGE'S CODE IS IN 8 FILES, loaded in this order by the page (house cleaning, 2026-12-03; plain scripts sharing one
// global scope, exactly as the one file did): play.js (start, saved game, time travel, online), play_map.js (geometry, the map, units on the map), play_panels.js (the overlay UI: panels, placard, attack boxes, inspector, pages), play_questions.js (the questions: movement, fire, end phase), play_playback.js (spectator playback: the other team's actions shown one at a time), play_sound.js (the sounds: clicks, switches, steps, jumps; the owner 2026-12-16), play_controls.js (unit pages, the press system, keys, confirmations), play_report.js (the end, menu, report, tabletop view).
const $ = (id) => document.getElementById(id);
const qs = new URLSearchParams(location.search);
let GAME = +qs.get("game");
let COLOURS = {};
try { COLOURS = JSON.parse(qs.get("colours") || "{}"); } catch (e) { /* default colours */ }
const R = MapView.R, SQ3 = Math.sqrt(3);
const NS = "http://www.w3.org/2000/svg";
const DIR = { N: [0, -1], NE: [SQ3 / 2, -0.5], SE: [SQ3 / 2, 0.5], S: [0, 1], SW: [-SQ3 / 2, 0.5], NW: [-SQ3 / 2, -0.5] };
const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const LOCAB = { "Head": "H", "Center Torso": "CT", "Left Torso": "LT", "Right Torso": "RT", "Left Arm": "LA", "Right Arm": "RA", "Left Leg": "LL", "Right Leg": "RL" };

// ---------------------------------------------------------------- looks (remembered on this device)
const LOOKS = { slhisd: "SL-HIS Dark", slhis: "SL-HIS Light", w95: "Windows 95", modern: "Modern" };
const pref = (k, d) => { try { const v = localStorage.getItem("bm_" + k); return v == null ? d : v; } catch (e) { return d; } };
const setPref = (k, v) => { try { localStorage.setItem("bm_" + k, v); } catch (e) { /* storage off */ } };
// ONE-TIME RESET OF THE DEBUG INFO (the owner, 2026-12-19: "Add the reset"): it was off by default already, but a browser that once turned it on kept it on.
// The first visit after this version clears that saved choice and notes it did; anyone who turns it on afterwards keeps it on.
if (pref("dbg_reset", "") !== "1") { setPref("dbg", "0"); setPref("dbg_reset", "1"); }
const O = { look: pref("look", "slhisd"), cvd: pref("cvd", "0") === "1", rings: pref("rings", "1") === "1", los: pref("los", "1") === "1", dbg: pref("dbg", "0") === "1", ids: pref("ids", "0") === "1", labels: pref("labels", "1") === "1", dice: pref("dice", "1") === "1", atk: pref("atk", "1") === "1", fx: pref("fx", "1") === "1", fxb: pref("fxb", "100"), help: pref("help", "0") === "1" };   // help: the help notes on the panels (P39), off by default
// movement colours follow MegaMek's (walk cyan, run yellow, jump red, MASC orange: verified 2026-12-02 against MegaMek GUIPreferences); the colour-blind set
// (Okabe-Ito) also gives each mode its own line pattern
// hexes that need MASC / a supercharger: MegaMek's own MASC colour (GUIPreferences BOARD_MOVE_MASC_COLOR, rgb 248,140,0); colour-blind palette: orange of the Okabe-Ito set
const boostCol = () => (O.cvd ? "#E69F00" : "#f88c00");
const modeCol = (m) => (O.cvd ? { Walk: "#56B4E9", Run: "#F0E442", Jump: "#CC79A7" } : { Walk: "#00e5ff", Run: "#ffd400", Jump: "#ff0000" })[m] || "#99a";
const modeDash = (m, s = 1) => (O.cvd ? { Walk: "", Run: `${7 * s} ${4 * s}`, Jump: `${2 * s} ${4 * s}` }[m] || "" : "");
const BAND = () => (O.cvd ? { short: "#56B4E9", medium: "#F0E442", long: "#CC79A7" } : { short: "#6fbf86", medium: "#dba94a", long: "#e07468" });

const S = { way: [], backOn: false, backs: [], wrIdx: null, wlist: {}, seq: 0, req: null, board: null, units: [], max: {}, maxLoc: {}, critNames: {}, sel: null, dest: null, facing: null, mode: null, view: null, log: [], over: false,
  decl: null, path: null, attackSel: null, pending: false, myTeam: null, standOn: false, standRun: false, aim: null, phys: null, lastFocus: null };
const svg = $("map");
const el = (tag, attrs, parent) => { const e = document.createElementNS(NS, tag); for (const k in attrs) e.setAttribute(k, attrs[k]); if (parent) parent.appendChild(e); return e; };

// THE SAVED GAME (P15, INTEGRATION__ORDER_FORMAT.md): this page writes down, in order, every question it is shown (kind, unit) and every answer or
// query it sends, exactly as the engine's RecordingLink does. That list is the save: played back, the engine reaches the same point; from there
// the person goes on. It is kept in this browser (localStorage "bm_save") after every answer and when the page is hidden or closed, and can be
// written to a file (Menu: Save game to a file) and opened again from the Lab.
const SAVE_KEY = "bm_save";
try { sessionStorage.setItem("lab-seen", "1"); } catch (e) { /* storage off */ }   // coming back to the Lab from here is not a fresh visit: no automatic resume (lab.js autoResume)
const phaseKey_ = (k, r) => (k === "shield" || k === "choice" ? (r && r.phase === "Physical" ? "phys" : r && r.phase === "Movement" ? "move" : "fire") : ["target", "declaration", "spot", "tag", "device", "homing", "fire_order"].includes(k) ? "fire" : k === "physical" ? "phys" : k === "end_phase" || k === "bin_tie" ? "end" : "move");
// `from`, on a timeline that is not kept yet (tt_layer.js makeBranch): {kind, step} = where the battle it came from is ("live": an unfinished game, still in bm_save; "over": a
// finished one, which no save holds, so play.html?resume=over shows it again; "watch": a bot battle still being watched, which nothing keeps, so play.html?resume=watch plays it again; "replay": the Lab's Replay tab) and the step of it being changed
const SAVE = { crash: null, sim: 1, from: null, events: [], seed: null, baseline: 0, setup: null, human: [], marks: [], parent: null, child: null };
function saveFile(whenOver) {
  if (!SAVE.setup || SAVE.seed == null || (S.over && !whenOver && !S.crashed)) return null;   // a crashed game is kept: it is the bug report
  return { battlerom_game: 1, ...(ONL ? { online: { recv: S.recvApplied || 0, base: SAVE.baseline || 0, out: ONL.peer.outbox } } : {}), marks: SAVE.marks, ...(SAVE.crash ? { crash: SAVE.crash } : {}), ...(SAVE.sim > 1 ? { sim: SAVE.sim } : {}), parent: SAVE.parent, child: SAVE.child, saved: new Date().toISOString(), title: (SAVE.setup.teams || []).map((t) => t.name).join(" vs "), setup: SAVE.setup, seed: String(SAVE.seed),
           orders: { order_format: 1, engine: "browser", seed: String(SAVE.seed), human: SAVE.human, events: SAVE.events } };
}
// THE SAVE'S TEXT, WITHOUT WRITING THE WHOLE GAME AGAIN (code review 2026-12-17): every answer wrote the saved game, and an online game writes at once, so
// the work of a game was quadratic: each of n answers stringified all n events (and the whole of the other player's moves, `online.out`, beside them).
// An event, the setup and the earlier timelines never change after they are made (an event is a copy, `api1`), so each is turned into text ONCE and the
// pieces are joined. The result is the same text JSON.stringify would give.
const SAVE_TEXT = new WeakMap();
const textOf = (o) => { if (o === null || typeof o !== "object") return JSON.stringify(o); let t = SAVE_TEXT.get(o); if (t === undefined) { t = JSON.stringify(o); SAVE_TEXT.set(o, t); } return t; };
const listText = (a) => "[" + a.map(textOf).join(",") + "]";
function saveText(f) {
  const hold = { setup: "\u0001S", events: "\u0001E", out: "\u0001O", parent: "\u0001P", child: "\u0001C" }, join = {};
  const head = { ...f, setup: hold.setup, orders: { ...f.orders, events: hold.events } };
  join[hold.setup] = textOf(f.setup); join[hold.events] = listText(f.orders.events);
  if (f.online) { head.online = { ...f.online, out: hold.out }; join[hold.out] = listText(f.online.out || []); }
  if (f.parent) { head.parent = hold.parent; join[hold.parent] = textOf(f.parent); }
  if (f.child) { head.child = hold.child; join[hold.child] = textOf(f.child); }
  let text = JSON.stringify(head);
  for (const k in join) text = text.replace(JSON.stringify(k), () => join[k]);
  return text;
}
function saveNow() {
  // SAVE.watching: a battle this page only watches (the Lab's Watch, an online watcher) is never kept: it must not write over this browser's own saved game
  if (SAVE.frozen || SAVE.candidate || SAVE.watching) return;   // a candidate timeline (REC layer: Modify here) is not kept until its first answer is held   // leaving for another timeline: the page's pagehide must not write this game over the one just stored
  const f = saveFile(); if (!f) return;
  try { localStorage.setItem(SAVE_KEY, saveText(f)); saveNow.warned = false; } catch (e) {
    // storage full or off: the game goes on, unsaved; say so once (code review S10), so a player who relies on the browser's copy knows
    if (!saveNow.warned) { saveNow.warned = true; try { toast("This browser is no longer keeping this game (its storage is full or off). Menu: Save game to a file keeps it."); } catch (e2) { /* no toast yet */ } }
  }
}
function saveSoon() { if (ONL) { saveNow(); return; } clearTimeout(saveSoon.t); saveSoon.t = setTimeout(saveNow, 250); }   // an online game saves at once: a returning page resumes from it
function dropSave() { clearTimeout(saveSoon.t); if (SAVE.candidate || SAVE.watching) return; try { localStorage.removeItem(SAVE_KEY); } catch (e) { /* storage off */ } }
addEventListener("pagehide", saveNow);
// LEAVING THE GAME FREES IT (code review S5): the Lab kept every game the page left, each a waiting battle, for as long as it ran. A page put
// in the back/forward cache (persisted) may come back, so its game is kept.
addEventListener("pagehide", (e) => {
  if (e.persisted || !GAME) return;
  try {
    if (window.LAB_WASM) window.LAB_WASM.api("play_close", { game: GAME });
    else fetch("api/play_close", { method: "POST", body: JSON.stringify({ game: GAME }), keepalive: true });
  } catch (err) { /* the page is going: nothing more to do */ }
});
document.addEventListener("visibilitychange", () => { if (document.visibilityState === "hidden") saveNow(); });
// TIME TRAVEL (P4, P15 step 3; the owner: "Time to start on the ability to meddle"): the REC button lists every question of this game, newest first; "Go back here" makes a
// NEW TIMELINE: the list cut just before that question, a fresh dice seed written into it ({"reseed": n}, the owner 2026-11-19: a branch gets its own seed, recorded),
// and the game resumed from there, so the same question is asked again and you can answer it differently. The game you leave is kept as the branch's
// "parent": Menu > "Back to the earlier timeline" returns to it (where it stood when you left).
function timeTravelCard() {
  if (!SAVE.setup) { toast("Time travel needs a game started from this browser's setup page."); return; }
  const rows = SAVE.marks.filter((m) => m.at < SAVE.events.length).slice().reverse().map((m) => `<div class="row"><span class="msg">${esc(m.label)}</span> <button class="sm" data-act="branch" data-at="${m.at}">Go back here</button></div>`).join("");
  showCard(`<b>Time travel</b><div class="msg">Pick a question to answer again. The game from there on is a new timeline with new dice; this one is kept (Menu: Back to the earlier timeline).${SAVE.parent ? " This game is already a branch." : ""}</div><div style="max-height:46vh;overflow:auto">${rows || '<div class="msg">No questions recorded yet.</div>'}</div>`);
}
function branchFrom(at) {
  const f = saveFile(true); if (!f) return;
  const mark = SAVE.marks.find((m) => m.at === at); if (!mark) return;
  const seed = Math.floor(Math.random() * 0xFFFFFFFE) + 1;
  const ev = SAVE.events.slice(0, at); ev.push({ reseed: String(seed) });
  const branch = { ...f, parent: f, marks: SAVE.marks.filter((m) => m.at < at), title: f.title + " (branch)", orders: { ...f.orders, events: ev }, branched_at: mark.label, reseed: String(seed) };
  try { localStorage.setItem(SAVE_KEY, JSON.stringify(branch)); } catch (e) { toast("This browser will not keep the new timeline (storage is full or off): save the game to a file first."); return; }
  SAVE.frozen = true;   // after the write: the page's pagehide must not store this game over the new timeline
  location.href = "play.html?resume=1";
}
function backToParent() {
  if (!SAVE.parent) return;
  saveNow();
  // the timeline left behind stays with the earlier one, so "On to the later timeline" can come back to it
  const later = { ...saveFile(true), parent: null }, earlier = { ...SAVE.parent, child: later };   // no cycles: each file carries the other once
  try { localStorage.setItem(SAVE_KEY, JSON.stringify(earlier)); } catch (e) { toast("This browser will not keep the earlier timeline."); return; }
  SAVE.frozen = true;
  location.href = "play.html?resume=1";
}
function forwardToChild() {
  if (!SAVE.child) return;
  saveNow();
  const earlier = { ...saveFile(true), child: null }, later = { ...SAVE.child, parent: earlier };
  try { localStorage.setItem(SAVE_KEY, JSON.stringify(later)); } catch (e) { toast("This browser will not keep the later timeline."); return; }
  SAVE.frozen = true;
  location.href = "play.html?resume=1";
}
function saveToFile() {
  saveNow(); const f = saveFile(true); if (!f) { toast("Nothing to save yet."); return; }   // a FINISHED game too (the owner, 2026-12-24): opened again it can be gone back into
  const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([JSON.stringify(f)], { type: "application/json" }));
  a.download = `${(f.title || "game").replace(/[^A-Za-z0-9_.-]+/g, "_")}_turn_save.battlerom-game.json`; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 4000);
}
// REPORT A PROBLEM (the owner, 2026-12-11: the report button "needs to come back ... with as much automation of data collection as we can manage"):
// Menu > Game > Report a problem. A card with a link to a new GitHub issue filled in by bug_report.js (build, browser, screen, recent errors) and
// by this page (game mode, turn and phase, the dice seed, answers recorded). The game file is the battle record: too big for the issue's
// address, so the card offers it as a download to drag into the issue. Team names are left out (an online team is named after its player).
function problemCard() {
  const rows = [["Page", "play page" + (FRAMED ? " (in the setup page's frame)" : "")],
    ["Game mode", ONL ? `online, ${ONL.role || "?"}, link ${ONL.peer ? ONL.peer.state : "?"}` : "local"],
    ["Turn and phase", S.crashed ? "the game crashed" : S.over ? "battle over" : String(S.phaseText || "starting").replace(/<[^>]*>/g, "")],
    ["Dice seed", SAVE.seed != null ? String(SAVE.seed) : "none yet"],
    ["Crash recorded", SAVE.crash ? `${SAVE.crash.kind === "engine" ? "the engine stopped" : SAVE.crash.kind + " refused"} after ${SAVE.crash.after} answers: ${SAVE.crash.error.slice(0, 120)}` : "none"],
    ["Answers recorded", `${SAVE.events.length}${SAVE.parent ? ", on a branch (time travel)" : ""}`],
    ["View", `${typeof MV !== "undefined" && MV.mode === "3d" ? "tabletop (3D)" : "map"}, look ${O.look || "?"}`]];
  const has = !!saveFile(true);
  PROBLEM = { title: S.crashed ? "Crashed game: " : "Problem in a game: ", extra: rows, attach: has ? "(Drag the game file here: it plays the battle again exactly. Menu: Save game to a file, or the button on the Report a problem card.)" : "(Drag a screenshot here if it helps.)" };
  const url = window.BUGREPORT ? BUGREPORT.url(PROBLEM) : "https://github.com/Logajam/battletech-combat-lab/issues/new";
  showCard(`${S.crashed ? '<b>The game crashed</b><div class="err">This is a bug. Please download the game file and report it.</div>' : "<b>Report a problem</b>"}<div class="msg">This opens a new issue on BattleROM's GitHub page (a free GitHub account is needed) with the build, your browser and screen, the turn, the dice seed and the page's recent errors filled in. Nothing personal is included, and nothing is sent until you press Submit there.</div>${has ? '<div class="msg">The game file lets the battle be played again exactly: download it and drag it into the issue.</div>' : ""}
    <div class="row"><a class="go" href="${esc(url)}" target="_blank" rel="noopener">Open the report on GitHub</a>${has ? '<button data-act="save-file">Download the game file</button>' : ""}${ONL ? '<button data-act="online-log">Download the online log</button>' : ""}${window.PERFREC && PERFREC.has() ? '<button data-act="perf-download">Download the performance report</button>' : ""}</div>
    ${window.BUGREPORT ? '<div class="msg"><b>No GitHub account?</b> Copy the report or download it, then send it to the person who invited you to play, along with the game file.</div><div class="row"><button data-act="report-copy">Copy report</button><button data-act="report-download">Download report</button></div>' : ""}`);
}
// A CRASHED GAME (the owner, 2026-12-24: "the system needs to be robust enough to allow a crashed game to be saved so it can be sent in as a bug report.
// Automatic recomendation for a bug report if a crashed game is detected"): the answers up to the one that stopped the engine stay in the list, so the
// saved file plays the crash again; the report card opens by itself.
function gameCrashed(error) {
  if (S.crashed) return;
  S.over = true; S.crashed = true;
  SAVE.crash = { kind: "engine", error: String(error).slice(0, 500), after: SAVE.events.length };
  saveNow();
  setPhase("the game crashed");
  ask(`<div class="err">The engine stopped: ${esc(error)}</div>`);
  problemCard();
}
// THE SNAPSHOT (the owner, 2026-12-21: "Trouble shooting might need a snapshot button. A way to save the state of the game as it is right now, and include the exact
// graphics and camera information. I'm getting a visual bug where the screen went green. Having a single button to get a single report might be useful"): Menu >
// Troubleshooting > Snapshot saves ONE file of this moment: the build and device (bug_report.js), the page's state (phase, question, units, effects, own markers,
// options), the camera (flat view box, or the 3D camera's numbers), the graphics (the chip, the renderer's settings and counts, whether the context is lost, the
// quality level), a picture of the 3D canvas drawn this instant with the average colour of it (a green screen shows as a green average), the map's marks, the recent
// page errors and the game file that plays the battle again. It holds no names of people, as the problem report does not.
function snapshotNow() {
  const out = { battlerom_snapshot: 1, taken: new Date().toISOString() }, tryit = (f, d) => { try { return f(); } catch (e) { return d === undefined ? "error: " + (e && e.message) : d; } };
  out.device = tryit(() => (window.BUGREPORT ? BUGREPORT.facts([]).map(([k, v]) => `${k}: ${v}`) : []));
  out.errors = tryit(() => (window.BUGREPORT ? BUGREPORT.errors() : []));
  out.page = tryit(() => ({ phase: String(S.phaseText || "").replace(/<[^>]*>/g, ""), phaseKey: typeof phaseKey === "function" ? phaseKey() : null, over: !!S.over, seq: S.seq, question: S.req ? S.req.kind : null, selected: S.sel, view: MV.mode, options: O, window: [innerWidth, innerHeight], dpr: devicePixelRatio }));
  out.question = tryit(() => (S.req ? JSON.parse(JSON.stringify(S.req, (k, v) => (k === "options" || k === "units" ? undefined : v))) : null));
  out.units = tryit(() => JSON.parse(JSON.stringify(S.units || [])));
  out.effects = tryit(() => S.effects || null); out.strikes = tryit(() => S.strikes || []);
  out.playback = tryit(() => ({ on: PB.on, busy: PB.busy, paused: PB.paused, speed: PB.speed, watch: PB.watch, follow: pbFollows(), queue: PB.q.length, pend: PB.pend.length, blasts: PB.blasts.length, aim: PB.aim }));
  out.camera = tryit(() => (MV.is3d() ? { mode: "3d", ...MV.camInfo() } : { mode: "flat", viewBox: (() => { const v = svg.viewBox.baseVal; return [v.x, v.y, v.width, v.height]; })() }));
  const V = tryit(() => (MV.three ? MV.three() : null), null);
  out.graphics = tryit(() => ({ chip: typeof dbgGl === "function" ? dbgGl() : "?",
    renderer: V ? (() => { const r = V.renderer, g = r.getContext(), a = g.getContextAttributes() || {}, i = r.info || {}; return { contextLost: g.isContextLost(), error: g.getError(), canvas: [r.domElement.width, r.domElement.height], pixelRatio: r.getPixelRatio(), antialias: a.antialias, alpha: a.alpha, maxTexture: g.getParameter(g.MAX_TEXTURE_SIZE), maxSamples: g.getParameter(g.MAX_SAMPLES || 0) || null, render: i.render ? { calls: i.render.calls, triangles: i.render.triangles, lines: i.render.lines, points: i.render.points } : null, memory: i.memory ? { geometries: i.memory.geometries, textures: i.memory.textures } : null, programs: i.programs ? i.programs.length : null, quality: V.qInfo ? V.qInfo() : null }; })() : "no 3D view in use" }));
  out.picture = tryit(() => {
    if (!V) return null;
    V.render(); const c = V.renderer.domElement, s = document.createElement("canvas"); s.width = s.height = 16; const x = s.getContext("2d"); x.drawImage(c, 0, 0, 16, 16);
    const d = x.getImageData(0, 0, 16, 16).data; let r = 0, g = 0, b = 0, a = 0; for (let i = 0; i < d.length; i += 4) { r += d[i]; g += d[i + 1]; b += d[i + 2]; a += d[i + 3]; }
    const n = d.length / 4; return { meanRGBA: [r, g, b, a].map((v) => Math.round(v / n)), jpeg: c.toDataURL("image/jpeg", 0.8) };
  });
  out.mapMarks = tryit(() => ({ svgNodes: svg.getElementsByTagName("*").length, svg: svg.outerHTML.length < 1500000 ? svg.outerHTML : "(too long: " + svg.outerHTML.length + " characters)" }));
  out.game = tryit(() => saveFile(true));
  const text = JSON.stringify(out), a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([text], { type: "application/json" })); a.download = `battlerom-snapshot-${out.taken.slice(0, 16).replace(/[:T]/g, "-")}.json`;
  document.body.appendChild(a); a.click(); a.remove(); setTimeout(() => URL.revokeObjectURL(a.href), 4000);
  toast(`Snapshot saved (${Math.round(text.length / 1024)} KB): send the file with your report`);
}
// THE PERFORMANCE REPORT (perf_rec.js; Menu > Troubleshooting): its first lines on a card, the whole report to copy or download
function perfCard() {
  if (!window.PERFREC || !PERFREC.has()) return;
  const head = PERFREC.text().split("\n").slice(0, 22).join("\n");
  showCard(`<b>Performance report</b><div class="msg">Copy the report and paste it into a message, or download it.</div><div class="row"><button data-act="perf-copy">Copy report</button><button data-act="perf-download">Download report</button></div><pre class="perfpre">${esc(head)}</pre>`);
}
let PROBLEM = null;   // the last report's details, for Copy report and Download report (no GitHub account): the same text, uncut
// ONLINE PLAY (P6, the owner 2026-12-01): this page was opened by the Lab's lobby (lab_online.js) with ?online=1; the Lab page keeps the connection
// (window.opener.__online.peer, an OnlinePeer from online.js). Both machines play the WHOLE battle (both teams are Human on both) and trade only the
// answers: my answers and my state-changing queries go to the other machine (`sendGame`), and a question about THEIR team waits for their answers
// (`remoteWait`). The engine is deterministic, so the two battles stay the same (engine/core/src/seat_link.rs tests that idea).
// An online game runs in a FRAME over the lobby page (lab_online.js `openGame`), so the page that holds the connection is always the one on screen:
// OWNER is that page (`window.parent`); an older way, a page opened as a new tab, is still read (`window.opener`).
const FRAMED = window.parent !== window;
const OWNER = FRAMED ? window.parent : window.opener;
const ONL = (() => { try { return new URLSearchParams(location.search).get("online") && OWNER && OWNER.__online && OWNER.__online.peer ? OWNER.__online : null; } catch (e) { return null; } })();
// THE LINK TELLS BOTH PLAYERS WHEN IT DROPS (the owner, 2026-12-19: "make sure both the host and the joiner get a connection lost message"): the waiting message
// only showed while waiting for the other player's move, so a player whose turn it was heard nothing. A note now shows on either side, when the link goes and when it is back.
(function watchLink() {
  if (!ONL || ONL.role === "watcher") return;
  let was = ONL.peer.state;
  setInterval(() => {
    const now = ONL.peer.state; if (now === was) return; was = now;
    const who = ONL.peerName || "the other player";
    toast(now === "open" ? `The connection to ${who} is back.` : `The connection to ${who} is lost. ${ONL.peer.autoActive ? "Reconnecting by itself..." : "Menu > Reconnect, or Leave the online game."}`);
  }, 1000);
})();
// Leaving for the Lab. In a frame the Lab is the page underneath: `how` is "close" (take the frame away), "hide" (the game goes on behind the lobby)
// or "tab" (hand a page of the Lab, a replay or results, to a NEW tab: this page navigating itself would put a second Lab inside the frame, and
// reloading the Lab underneath would drop the connection). Not in a frame: the page goes there itself, as before.
function toLab(url, how) {
  if (!FRAMED) { location.href = url; return; }
  if (S.setup && S.setup.viewer && how !== "tab") { OWNER.closeViewer(); return; }   // in the Viewer, "the setup page" is the one behind it
  if (how === "tab") { window.open(url, "_blank"); return; }
  try { how === "hide" ? OWNER.hideGameFrame() : OWNER.closeGameFrame(); } catch (e) { location.href = url; }
}
let REMOTE_APPLY = false;   // true while the other player's answers are being put into this machine's battle: they are not sent back
// Online, my queries and my answer go through ONE line: each is given to the engine only when the one before has finished, and each is sent to the
// other machine only if the engine took it, in that order. (The browser engine refuses a query while another is being answered, so two quick taps
// used to run on the other machine but not on this one: the two battles then differed.)
let ENGINE_LINE = Promise.resolve();
// QUERIES ONE AT A TIME OFFLINE TOO (2026-12-03): the engine answers one query at a time and refuses another that comes while it works ("no
// question is waiting"). Since a query can now change the battle (the spotting action), a query sent while a preview was still being worked
// out was refused at random; the look-ups of the game now wait their turn on their own line (answers go as before).
let QUERY_LINE = Promise.resolve();
// a LOOK at the game (the REC layer's "history", the map's line-of-sight "los_from") changes nothing: it is not written into the save, not queued, not sent to the other player
const isLook = (body) => !!(body.query && (body.query.q === "history" || body.query.q === "los_from" || body.query.q === "phys_look" || body.query.q === "entry_look" || body.query.q === "takeover"));
function api(name, body) {
  if (ONL && !REMOTE_APPLY && (name === "play_answer" || name === "play_query")) {
    const run = async () => {
      const r = await api1(name, body);
      if (!(r && r.error) && !isLook(body)) {
        ONL.peer.sendGame(name === "play_answer" ? { a: body.answer } : { q: body.query });
        // REJOIN (2026-12-12): the move just sent and the save are written together, at once, so a page that is closed now comes back with the
        // same moves the other player has (online.out in the save)
        saveNow();
      }
      return r;
    };
    const p = ENGINE_LINE.then(run, run);
    ENGINE_LINE = p.catch(() => {});
    return p;
  }
  // EVERY query waits its turn, the REC layer's "history" too (the owner, 2026-12-23: "Next target did not target any of the enemy units"): it used to go straight
  // to the engine, which takes one query at a time, so with REC open the fire screen's own look at its targets was refused and no enemy had a shot
  if (name === "play_query") {
    // A LOOK-UP FOR A QUESTION THAT HAS GONE is dropped, not sent (code review 2026-12-17, the root of the stalls of check_web_declplay.py): it waited
    // in this line while the answer went by, and the engine then had no question to answer it for (or, worse, answered it for the next one)
    const asked = S.seq, run = () => (S.seq !== asked ? { error: "no question is waiting" } : api1(name, body)), p = QUERY_LINE.then(run, run);
    QUERY_LINE = p.catch(() => {});
    return p;
  }
  return api1(name, body);
}
async function api1(name, body) {
  // A COPY of the query, not the object itself (the owner's two saves of one game, 2026-12-12: the PC's listed the fire screen's later target hexes in
  // its earlier previews, the phone's did not): the fire screen keeps adding to the very list it sent, so the save showed what the list became
  const queryEvent = name === "play_query" && SAVE.setup && !isLook(body) ? { query: JSON.parse(JSON.stringify(body.query)) } : null;
  if (queryEvent) SAVE.events.push(queryEvent);   // the REC layer's look at the record is not part of the game
  // THIS player's answer is written to the save HERE, when the engine is actually asked, not when the button was pressed: in an online game the call
  // waits in a queue behind the look-ups made just before it, and the save must list them in the order the engine took them (the engine refuses a
  // save that is out of step; found by the online return check, 2026-12-02)
  const own = name === "play_answer" && SAVE.setup && !REMOTE_APPLY;
  if (own) SAVE.events.push({ answer: JSON.parse(JSON.stringify(body.answer)) });
  const r = window.LAB_WASM ? await window.LAB_WASM.api(name, { game: GAME, ...body })   // the browser build (engine/wasm): this page plays the battle
    : await (await fetch("api/" + name, { method: "POST", body: JSON.stringify({ game: GAME, ...body }) })).json();
  if (r && r.crashed) { gameCrashed(r.error); return r; }   // the engine is gone: the answer or look that did it stays in the list
  // THE CRASH RECORD (Soon plan Batch 5, the owner 2026-12-12: "keep the crashing step and its error in the saved game for issue reports"): a step the engine
  // refused leaves the event list (a resume must not replay it) but is kept here, with the error, as a separate record that is never replayed; the next step
  // the engine takes clears it. Report a problem plus the saved file then holds the very moment that broke.
  if (own && r && r.error) { SAVE.events.pop(); SAVE.crash = { step: JSON.parse(JSON.stringify(body.answer)), kind: "answer", error: String(r.error).slice(0, 500), after: SAVE.events.length }; saveSoon(); }
  else if (own && r && !r.error && SAVE.crash) { SAVE.crash = null; }
  // a query the engine refused did not happen either: take it out of the save, or a resume would replay it (code review S10)
  // (not after a time-out: the engine may still have taken it)
  if (queryEvent && r && r.error && r.error !== "the engine did not answer") { const i = SAVE.events.lastIndexOf(queryEvent); if (i >= 0) SAVE.events.splice(i, 1); SAVE.crash = { step: queryEvent.query, kind: "query", error: String(r.error).slice(0, 500), after: SAVE.events.length }; saveSoon(); }
  return r;
}
// at the fire-order screen the engine answers fire queries for the unit NAMED in them: default to the unit on screen
const query = (q) => api("play_query", { query: S.req && S.req.fo && q.unit == null && ["spotters", "spot"].includes(q.q) ? { ...q, unit: S.req.unit } : q });
