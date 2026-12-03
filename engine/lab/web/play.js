"use strict";
// BATTLEROM play page. Talks to the Combat Lab server: play_poll / play_answer / play_query (engine/core/src/play_session.rs).
// One question at a time: the engine waits. This page shows what it asks (move order, stand up, MASC, move, spot, TAG, target,
// weapons, physical attack, End Phase switches) and sends the answer; while a question waits it can also ask the engine for
// a route, re-price a weapon after a mode / ammunition change, and set equipment switches.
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
const O = { look: pref("look", "slhisd"), cvd: pref("cvd", "0") === "1", rings: pref("rings", "1") === "1", labels: pref("labels", "1") === "1", dice: pref("dice", "1") === "1", atk: pref("atk", "1") === "1" };
// movement colours follow MegaMek's (walk cyan, run yellow, jump red, MASC orange: verified 2026-12-02 against MegaMek GUIPreferences); the colour-blind set
// (Okabe-Ito) also gives each mode its own line pattern
// hexes that need MASC / a supercharger: MegaMek's own MASC colour (GUIPreferences BOARD_MOVE_MASC_COLOR, rgb 248,140,0); colour-blind palette: orange of the Okabe-Ito set
const boostCol = () => (O.cvd ? "#E69F00" : "#f88c00");
const modeCol = (m) => (O.cvd ? { Walk: "#56B4E9", Run: "#F0E442", Jump: "#CC79A7" } : { Walk: "#00e5ff", Run: "#ffd400", Jump: "#ff0000" })[m] || "#99a";
const modeDash = (m, s = 1) => (O.cvd ? { Walk: "", Run: `${7 * s} ${4 * s}`, Jump: `${2 * s} ${4 * s}` }[m] || "" : "");
const BAND = () => (O.cvd ? { short: "#56B4E9", medium: "#F0E442", long: "#CC79A7" } : { short: "#6fbf86", medium: "#dba94a", long: "#e07468" });

const S = { way: [], backOn: false, backs: [], wrIdx: null, wlist: {}, seq: 0, req: null, board: null, units: [], max: {}, maxLoc: {}, critNames: {}, sel: null, dest: null, facing: null, mode: null, view: null, log: [], over: false,
  decl: null, path: null, attackSel: null, pending: false, myTeam: null, standOn: false, aim: null, phys: null, lastFocus: null };
const svg = $("map");
const el = (tag, attrs, parent) => { const e = document.createElementNS(NS, tag); for (const k in attrs) e.setAttribute(k, attrs[k]); if (parent) parent.appendChild(e); return e; };

// THE SAVED GAME (P15, INTEGRATION__ORDER_FORMAT.md): this page writes down, in order, every question it is shown (kind, unit) and every answer or
// query it sends, exactly as the engine's RecordingLink does. That list is the save: played back, the engine reaches the same point; from there
// the person goes on. It is kept in this browser (localStorage "bm_save") after every answer and when the page is hidden or closed, and can be
// written to a file (Menu: Save game to a file) and opened again from the Lab.
const SAVE_KEY = "bm_save";
try { sessionStorage.setItem("lab-seen", "1"); } catch (e) { /* storage off */ }   // coming back to the Lab from here is not a fresh visit: no automatic resume (lab.js autoResume)
const phaseKey_ = (k) => (["target", "declaration", "spot", "tag"].includes(k) ? "fire" : k === "physical" ? "phys" : k === "end_phase" ? "end" : "move");
const SAVE = { events: [], seed: null, setup: null, human: [], marks: [], parent: null, child: null };
function saveFile(whenOver) {
  if (!SAVE.setup || SAVE.seed == null || (S.over && !whenOver)) return null;
  return { combatlab_game: 1, ...(ONL ? { online: { recv: S.recvApplied || 0 } } : {}), marks: SAVE.marks, parent: SAVE.parent, child: SAVE.child, saved: new Date().toISOString(), title: (SAVE.setup.teams || []).map((t) => t.name).join(" vs "), setup: SAVE.setup, seed: String(SAVE.seed),
           orders: { order_format: 1, engine: "browser", seed: String(SAVE.seed), human: SAVE.human, events: SAVE.events } };
}
function saveNow() {
  if (SAVE.frozen || SAVE.candidate) return;   // a candidate timeline (REC layer: Meddle here) is not kept until its first answer is held   // leaving for another timeline: the page's pagehide must not write this game over the one just stored
  const f = saveFile(); if (!f) return;
  try { localStorage.setItem(SAVE_KEY, JSON.stringify(f)); } catch (e) { /* storage full or off: the game goes on, unsaved */ }
}
function saveSoon() { if (ONL) { saveNow(); return; } clearTimeout(saveSoon.t); saveSoon.t = setTimeout(saveNow, 250); }   // an online game saves at once: a returning page resumes from it
function dropSave() { clearTimeout(saveSoon.t); if (SAVE.candidate) return; try { localStorage.removeItem(SAVE_KEY); } catch (e) { /* storage off */ } }
addEventListener("pagehide", saveNow);
document.addEventListener("visibilitychange", () => { if (document.visibilityState === "hidden") saveNow(); });
// TIME TRAVEL (P4, P15 step 3; Daniel: "Time to start on the ability to meddle"): the REC button lists every question of this game, newest first; "Go back here" makes a
// NEW TIMELINE: the list cut just before that question, a fresh dice seed written into it ({"reseed": n}, Daniel 2026-11-19: a branch gets its own seed, recorded),
// and the game resumed from there, so the same question is asked again and you can answer it differently. The game you leave is kept as the branch's
// "parent": Menu > "Back to the earlier timeline" returns to it (where it stood when you left).
function timeTravelCard() {
  if (!SAVE.setup) { toast("Time travel needs a game started from this browser's Lab."); return; }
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
  saveNow(); const f = saveFile(); if (!f) { toast("Nothing to save yet."); return; }
  const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([JSON.stringify(f)], { type: "application/json" }));
  a.download = `${(f.title || "game").replace(/[^A-Za-z0-9_.-]+/g, "_")}_turn_save.combatlab-game.json`; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 4000);
}
// ONLINE PLAY (P6, Daniel 2026-12-01): this page was opened by the Lab's lobby (lab_online.js) with ?online=1; the Lab page keeps the connection
// (window.opener.__online.peer, an OnlinePeer from online.js). Both machines play the WHOLE battle (both teams are Human on both) and trade only the
// answers: my answers and my state-changing queries go to the other machine (`sendGame`), and a question about THEIR team waits for their answers
// (`remoteWait`). The engine is deterministic, so the two battles stay the same (engine/core/src/seat_link.rs tests that idea).
const ONL = (() => { try { return new URLSearchParams(location.search).get("online") && window.opener && window.opener.__online && window.opener.__online.peer ? window.opener.__online : null; } catch (e) { return null; } })();
let REMOTE_APPLY = false;   // true while the other player's answers are being put into this machine's battle: they are not sent back
// Online, my queries and my answer go through ONE line: each is given to the engine only when the one before has finished, and each is sent to the
// other machine only if the engine took it, in that order. (The browser engine refuses a query while another is being answered, so two quick taps
// used to run on the other machine but not on this one: the two battles then differed.)
let ENGINE_LINE = Promise.resolve();
// QUERIES ONE AT A TIME OFFLINE TOO (2026-12-03): the engine answers one query at a time and refuses another that comes while it works ("no
// question is waiting"). Since a query can now change the battle (the spotting action), a query sent while a preview was still being worked
// out was refused at random; the look-ups of the game now wait their turn on their own line (answers go as before).
let QUERY_LINE = Promise.resolve();
function api(name, body) {
  if (ONL && !REMOTE_APPLY && (name === "play_answer" || (name === "play_query" && !(body.query && body.query.q === "history")))) {
    const run = async () => {
      const r = await api1(name, body);
      if (!(r && r.error)) ONL.peer.sendGame(name === "play_answer" ? { a: body.answer } : { q: body.query });
      return r;
    };
    const p = ENGINE_LINE.then(run, run);
    ENGINE_LINE = p.catch(() => {});
    return p;
  }
  if (name === "play_query" && !(body.query && body.query.q === "history")) {
    const run = () => api1(name, body), p = QUERY_LINE.then(run, run);
    QUERY_LINE = p.catch(() => {});
    return p;
  }
  return api1(name, body);
}
async function api1(name, body) {
  if (name === "play_query" && SAVE.setup && !(body.query && body.query.q === "history")) { SAVE.events.push({ query: body.query }); }   // the REC layer's look at the record is not part of the game
  // THIS player's answer is written to the save HERE, when the engine is actually asked, not when the button was pressed: in an online game the call
  // waits in a queue behind the look-ups made just before it, and the save must list them in the order the engine took them (the engine refuses a
  // save that is out of step; found by the online return check, 2026-12-02)
  const own = name === "play_answer" && SAVE.setup && !REMOTE_APPLY;
  if (own) SAVE.events.push({ answer: body.answer });
  const r = window.LAB_WASM ? await window.LAB_WASM.api(name, { game: GAME, ...body })   // the browser build (engine/wasm): this page plays the battle
    : await (await fetch("api/" + name, { method: "POST", body: JSON.stringify({ game: GAME, ...body }) })).json();
  if (own && r && r.error) SAVE.events.pop();
  return r;
}
const query = (q) => api("play_query", { query: q });

// ---------------------------------------------------------------- geometry (flat-topped hexes, even columns half a hex lower, N up)
const parse = (l) => [parseInt(l.slice(0, 2), 10), parseInt(l.slice(2), 10)];
const MV = MapView.create(svg, { rescale: () => { if (typeof redraw === "function" && S.board) redraw(); }, camera: () => onCamera() });
const centre = MV.centre, pts = MV.pts;
// label-based geometry, the same calls in the flat map and the 3D tabletop (mapview.js): at = a hex's centre (up = height above its tile),
// P = a point of the hex in hex radii from the centre, HP = its outline, sc = view units per board unit there (1 in the flat map: every length
// below is written in board units and multiplied by it, so the flat drawing is unchanged)
// the 3D looks (Menu, View, Tabletop looks), remembered on this device: height of a level, how clear the glass of a raised tile is, the bevel,
// the kind of tree and the table (a holotable or wood)
const T3 = { relief: [["Low", 170], ["Table", 280], ["Tall", 400]], glass: [["Solid", 0], ["Light", 20], ["Glass", 40], ["Clear", 60]], trees: [["Cones", "cone"], ["Balls", "round"], ["Mixed", "mixed"]], skin: [["Holotable", "holo"], ["Wood", "wood"]] };
const t3get = () => ({ relief: +pref("t_relief", 280), glass: +pref("t_glass", 40), bevel: pref("t_bevel", "1") === "1", trees: pref("t_trees", "cone"), skin: pref("t_skin", "holo") });
const t3name = (k) => { const v = t3get()[k]; return (T3[k].find((x) => x[1] === v) || [v])[0]; };
const t3next = (k) => { const v = t3get()[k], i = T3[k].findIndex((x) => x[1] === v); return T3[k][(i + 1) % T3[k].length][1]; };
const at = (l, up) => MV.at(l, up), P = (l, dx, dy, up) => MV.pt(l, dx, dy, up), HP = (l, k, up) => MV.hexPts(l, k, up), sc = (l) => MV.scale(l);   // where a hex is, and its six corners (the map view, mapview.js)
const hexName = (c, r) => String(c).padStart(2, "0") + String(r).padStart(2, "0");
function neighbours(l) { // in the order of polygon edges 0..5 (SE, S, SW, NW, N, NE)
  const [c, r] = parse(l), low = c % 2 === 0;
  return [hexName(c + 1, r + (low ? 1 : 0)), hexName(c, r + 1), hexName(c - 1, r + (low ? 1 : 0)), hexName(c - 1, r + (low ? 0 : -1)), hexName(c, r - 1), hexName(c + 1, r + (low ? 0 : -1))];
}
function dist(a, b) {
  const cube = (l) => { const [c, r] = parse(l), x = c - 1, z = (r - 1) - (x - (x & 1)) / 2; return [x, -x - z, z]; };
  const p = cube(a), q = cube(b);
  return Math.max(Math.abs(p[0] - q[0]), Math.abs(p[1] - q[1]), Math.abs(p[2] - q[2]));
}
const unit = (id) => S.units.find((u) => u.id === id);
// A HEX AS A TARGET (P20, Daniel 2026-12-03: "You target the hex, and fire at it with weapons"; engine hex_attack.rs): in the fire screen's plan a
// hex target is the key "hex:0507" beside the unit ids, so weapons, split fire and Fire! treat it as any other target
const isHexKey = (t) => typeof t === "string" && t.startsWith("hex:");
const hexOfKey = (t) => (isHexKey(t) ? t.slice(4) : null);
const tgtOf = (t) => (isHexKey(t) ? { id: t, hex: hexOfKey(t), name: "hex " + hexOfKey(t), isHex: true } : unit(t));

// ---------------------------------------------------------------- map
let gDyn, gTop;   // the layers drawn into (the base map layer is the view's own)
function buildMap() {
  MV.setBoard(S.board, { labels: O.labels }); gDyn = MV.layers.dyn; gTop = MV.layers.top;
}
// zoom in on a set of hexes with a margin (the first view of a game), fit the whole board, zoom about a client point
const focusOn = MV.focusOn, fit = MV.fit, zoom = MV.zoom;
// the camera framing that is done again when the clear area changes (S.lastFocus)
function look(labels, m) { S.lastFocus = [labels, m]; focusOn(labels, m); }
// drag to pan, wheel / pinch to zoom, press and hold for the INSPECTOR (Daniel, 2026-11-26; Section 14, L5): a long press on a unit, its placard
// or a hex opens the inspector on that hex; on an attack line's label, on that attack. A hold must stay within HOLD_SLOP px of where it began
// (bug B13: a fingertip always moves a little).
const HOLD_SLOP = 10, LONG_MS = 500;
let MAPBUSY = () => false, resetControls = () => {};   // set by the map's gesture code below
function cancelPress() { if (press) { clearTimeout(press.timer); press = null; } }
(() => {
  const ptrs = new Map(); let moved = false, timer = null, start = null, quiet = 0, twoAt = 0;
  const cancel = () => { if (timer) { clearTimeout(timer); timer = null; } };
  // a camera gesture is under way (a finger on the map, or one only just lifted): the weapon buttons and the rest of the press system ignore touches
  MAPBUSY = () => ptrs.size > 0 || performance.now() < quiet;
  resetControls = () => { ptrs.clear(); MV.pinchEnd(); cancel(); cancelPress(); quiet = 0; moved = false; toast("Controls reset"); };
  svg.addEventListener("pointerdown", (e) => {
    // the first finger down (isPrimary) means no other can be down: forget any pointer whose "up" was lost (its element was redrawn, the page
    // was interrupted...), or one finger would count as two and pan like a pinch
    if (e.isPrimary) { ptrs.clear(); MV.pinchEnd(); }
    cancelPress();   // a finger on a weapon button is let go of the moment a finger starts on the map
    ptrs.set(e.pointerId, [e.clientX, e.clientY]); moved = false; cancel(); start = [e.clientX, e.clientY];
    if (ptrs.size === 2) twoAt = performance.now();   // a quick tap with two fingers resets the controls (the way out of a stuck gesture; also Menu > Reset controls)
    if (ptrs.size === 1) {
      const al = e.target.closest("[data-atk],[data-mine]");
      if (al) { timer = setTimeout(() => { timer = null; moved = true; UI.atkSel = al.dataset.atk != null ? { kind: "past", i: +al.dataset.atk } : { kind: "mine", i: +al.dataset.mine }; openInsp("Attack", null, null, "an attack line"); }, LONG_MS); return; }
      const t = e.target.closest("[data-unit],[data-hex],[data-reach]");
      const uid = t && t.dataset.unit != null ? +t.dataset.unit : null;
      const hex = (t && (t.dataset.hex || t.dataset.reach)) || (MV.mode === "3d" && uid == null ? MV.hexAt(e.clientX, e.clientY) : null);   // the 3D view has no hex elements: ask it which hex is there
      if (uid != null && unit(uid)) timer = setTimeout(() => { timer = null; moved = true; const u = unit(uid); UI.last = { kind: "unit", id: uid }; openInsp("Hex", u.hex, uid, "a long press on " + u.name); }, LONG_MS);
      else if (hex) timer = setTimeout(() => { timer = null; moved = true; UI.last = { kind: "hex", l: hex }; openInsp("Hex", hex, null, "a long press on the map"); }, LONG_MS);
    }
  });
  svg.addEventListener("pointermove", (e) => {
    if (!ptrs.has(e.pointerId)) return;
    const prev = ptrs.get(e.pointerId); ptrs.set(e.pointerId, [e.clientX, e.clientY]);
    if (ptrs.size === 1) {
      const dx = e.clientX - prev[0], dy = e.clientY - prev[1];
      // a press still waiting to become a hold does not pan until the finger has clearly left its spot
      if (timer && start && Math.hypot(e.clientX - start[0], e.clientY - start[1]) <= HOLD_SLOP) return;
      if (Math.abs(dx) + Math.abs(dy) > 2) { moved = true; cancel(); }
      if (e.buttons & 2) MV.orbitBy(dx, dy); else MV.panBy(dx, dy, e.clientX, e.clientY);   // right-drag turns and tilts the 3D view
    } else if (ptrs.size === 2) {
      cancel();
      const [a, b] = [...ptrs.values()];
      MV.pinch({ x: a[0], y: a[1] }, { x: b[0], y: b[1] }); moved = true;
    }
  });
  const up = (e) => { const had = ptrs.delete(e.pointerId); if (had && moved) quiet = performance.now() + 250; if (had && twoAt && ptrs.size === 1 && !moved && performance.now() - twoAt < 350) { twoAt = 0; resetControls(); return; } MV.pinchEnd(); cancel(); };
  // listen on the window too: a finger lifted over another element, or over one that was redrawn, never reaches the map's own listener
  for (const t of [svg, window]) { t.addEventListener("pointerup", up); t.addEventListener("pointercancel", up); }
  const reset = () => { ptrs.clear(); MV.pinchEnd(); cancel(); };
  window.addEventListener("blur", reset); document.addEventListener("visibilitychange", () => { if (document.hidden) reset(); });
  svg.addEventListener("click", (e) => { if (moved) { e.stopPropagation(); e.preventDefault(); moved = false; } }, true);
  svg.addEventListener("contextmenu", (e) => { if (MV.mode === "3d") e.preventDefault(); });   // right-drag orbits the 3D view: no browser menu there
  svg.addEventListener("wheel", (e) => { e.preventDefault(); zoom(e.deltaY > 0 ? 1.15 : 1 / 1.15, e.clientX, e.clientY); }, { passive: false });
  // a tap: a unit (its base, its placard) or a hex; the marks that answer a tap themselves (lit hexes, arrows, deployment hexes, pills) are left alone
  svg.addEventListener("click", (e) => {
    if (e.target.closest("[data-reach],[data-arrow],[data-deploy],[data-tn-pill],[data-atk],[data-mine],[data-stop],[data-aimhex]")) return;
    const un = e.target.closest("[data-unit]"); if (un) { unitTap(+un.dataset.unit); return; }
    const hx = e.target.closest("[data-hex]"), hex = hx ? hx.dataset.hex : MV.is3d() ? MV.hexAt(e.clientX, e.clientY) : null;
    if (hex) hexTap(hex);
  });
})();
$("zin").onclick = () => zoom(1 / 1.3); $("zout").onclick = () => zoom(1.3); $("zfit").onclick = () => { S.lastFocus = null; fit(); };
// a tap on a unit on the map (H1, L2): in the attack phases an enemy is the target (its hex's tap cycle); in Movement the mover's own hex turns
// it in place, a unit to choose from becomes the mover, an enemy goes to the Last line (with Charge / Death from above beside it)
function unitTap(id) {
  const u = unit(id); if (!u) return;
  if (S.fire && S.req.enemies.some((e) => e.id === id)) { hexTap(u.hex); return; }
  if (S.req && S.req.kind === "physical") { if (!physSetTarget(id)) UI.last = { kind: "unit", id }; redraw(); return; }
  if (moving() || standing()) { onUnitTap(id); return; }
  UI.last = { kind: "unit", id }; if (u.hex) MV.centreOn(u.hex); redraw();   // anything selected becomes the centre (P18 camera item)
}
// a tap on a hex. THE TAP CYCLE (Daniel, 2026-11-26; Section 14, H2, H3): in the attack phases, taps on one hex step through its enemy units,
// then a building, then the ground; an empty hex needs two taps (the first only selects it, and the weapons step aside)
function hexTap(l) {
  if (S.decl && S.decl.aimFor) { setAim(l); return; }
  if (S.fire) {
    const foes = S.units.filter((u) => u.hex === l && !u.destroyed && S.req.enemies.some((e) => e.id === u.id)).map((u) => u.id), again = UI.cyc && UI.cyc.l === l;
    if (!foes.length) {
      if (again && UI.pickHex === l) { UI.cyc = null; setTcur("hex:" + l); }
      else { UI.cyc = { l, i: -1 }; UI.pickHex = l; UI.last = { kind: "hex", l }; toast("Tap again to target this hex"); }
      redraw(); return;
    }
    const i = again ? (UI.cyc.i + 1) % foes.length : 0; UI.cyc = { l, i }; UI.pickHex = null;
    if (foes.length > 1) toast(`Target ${i + 1} of ${foes.length} in ${l}: tap again for the next`);
    setTcur(foes[i]); return;
  }
  if (S.req && S.req.kind === "physical") { const f = S.units.find((u) => u.hex === l && physOpts().some((o) => o.target === u.id)); if (f && physSetTarget(f.id)) { redraw(); return; } }
  UI.last = { kind: "hex", l }; MV.centreOn(l); redraw();   // a tapped hex becomes the new centre (P18 camera item)
}

// ---------------------------------------------------------------- a card: a short message with buttons over the clear area (eject, a battle the
// browser cannot hand over)
function showCard(html) { const c = $("card"); c.innerHTML = html + '<div class="row"><button class="sm" data-act="card-close">Close</button></div>'; c.style.display = "block"; }

// ---------------------------------------------------------------- units on the map
const teamColour = (u) => (O.cvd ? (u.team === S.myTeam ? "#56B4E9" : "#D55E00") : COLOURS[u.team] || (u.team === S.myTeam ? "#4b8fd8" : "#d86a4b"));
const short = (u) => String(u.mech || u.name || "").split(/\s+/)[0].slice(0, 7);
// share of armour ("a": front + rear) or structure ("s") left on one side ("Left" / "Right"); centre locations count half to each side
function sideFrac(u, kind, side) {
  const mx = S.maxLoc[u.id] || {}, locs = u.locs || {};
  let tot = 0, left = 0;
  for (const [loc, v] of Object.entries(locs)) {
    const m = mx[loc] || v, w = loc.includes(side) ? 1 : (loc.includes("Left") || loc.includes("Right")) ? 0 : 0.5;
    if (!w) continue;
    const now = kind === "a" ? (v[0] || 0) + (v[1] || 0) : v[2] || 0, max = kind === "a" ? (m[0] || 0) + (m[1] || 0) : m[2] || 0;
    tot += w * max; left += w * (v[3] ? 0 : now);
  }
  return tot ? Math.max(0, Math.min(1, left / tot)) : 1;
}
function fracOf(u) {
  const m = S.max[u.id] || (S.max[u.id] = { hp: Math.max(1, u.hp) });
  return Math.max(0, Math.min(1, u.hp / m.hp));
}
// A 'Mech sprite (a plain silhouette, not MegaMek's art) on a tinted hex base, a placard (name and the three bars: armour, structure,
// heat) joined to the unit by a leader line. Placards are placed one at a time on the first spot that does not cover another.
const SPOTS = [[0, 0.7], [0, -0.8], [1.15, 0.2], [-1.15, 0.2], [1.1, -0.7], [-1.1, -0.7], [1.1, 1.0], [-1.1, 1.0], [0, 1.5], [0, -1.6], [1.7, 0.2], [-1.7, 0.2], [1.6, -1.1], [-1.6, -1.1], [1.6, 1.3], [-1.6, 1.3]];
// ATTACK LINES, both sides (Daniel, 2026-11-24: "Attack lines drawn for both sides (So you can see what is shooting at you. Long press on the attack
// line to get details of that attack.)"): the latest turn's attacks from the report lines already released (no spoilers), a line from the
// attacker to its target in the attacker's colour with hits / shots; a tap or a long press opens that attack's report.
function attacksOfLatestTurn() {
  const all = []; let turn = 0, cur = null;
  for (const l of S.shown) {
    const t = /=== TURN (\d+)/.exec(l); if (t) { turn = +t[1]; cur = null; continue; }
    let m;
    if ((m = /\[Ranged\] (.+?) -> (.+?): range/.exec(l))) { cur = { turn, a: m[1], t: m[2], kind: "weapons", lines: [l], shots: 0, hits: 0 }; all.push(cur); continue; }
    if ((m = /\[Physical\] (.+?) -> (.+?): (.+?) needs \d+ .* -> (HIT|miss)/.exec(l))) { cur = { turn, a: m[1], t: m[2], kind: m[3], lines: [l], shots: 1, hits: m[4] === "HIT" ? 1 : 0 }; all.push(cur); continue; }
    if (cur && /^\s{2}\[(Movement|Ranged|Physical|Heat|TAG|Spot)\]|-- end of turn/.test(l) && !/\[Resolve\]| fires in order| twists its torso/.test(l)) { cur = null; continue; }   // "fires in order" belongs to the attacker above it: its shot lines follow
    if (cur) { cur.lines.push(l); if (cur.kind === "weapons" && /^\s{4}.+?: needs \d+/.test(l)) { cur.shots++; if (/-> HIT/.test(l)) cur.hits++; } }
  }
  // the lines belong to the turn that made them and go when the next turn's Movement Phase starts (Daniel, 2026-11-28: "Attack lines disappear
  // at the start of the next movement phase"; the 11-27 reading, "when its fire phase begins", was wrong). The turn header is the start of
  // that Movement Phase, so a header newer than the latest attack clears them.
  const last = Math.max(0, ...all.map((x) => x.turn));
  if (turn > last) return [];
  return all.filter((x) => x.turn === last && x.shots > 0);   // an attacker that fired nothing draws no line
}
function drawAttackLines(layer) {
  if (!O.atk) return;
  S.atkList = attacksOfLatestTurn();
  const byName = (n) => S.units.find((u) => u.name === n), uh = MV.unitHeight();
  S.atkList.forEach((a, i) => {
    const A = byName(a.a), T = byName(a.t); if (!A || !T || !A.hex || !T.hex) return;
    if (at(A.hex, uh)[0] < -9000 || at(T.hex, uh)[0] < -9000) return;   // an end behind the camera has no place on the screen
    const s = (sc(A.hex) + sc(T.hex)) / 2, [x1, y1] = at(A.hex, uh), [x2, y2] = at(T.hex, uh), len = Math.hypot(x2 - x1, y2 - y1) || 1, nx = -(y2 - y1) / len * 4 * s, ny = (x2 - x1) / len * 4 * s;
    const sel = new Set([(activeUnit() || {}).id, UI.last && UI.last.kind === "unit" ? UI.last.id : -1]), hi = sel.has(A.id) || sel.has(T.id);
    const col = teamColour(A), g = el("g", { "data-atk": i, style: "cursor:pointer", opacity: hi ? "1" : ".35" }, layer);
    const p = [x1 + nx, y1 + ny, x2 + nx - (x2 - x1) / len * R * s * 0.55, y2 + ny - (y2 - y1) / len * R * s * 0.55];
    el("line", { x1: p[0], y1: p[1], x2: p[2], y2: p[3], stroke: "transparent", "stroke-width": 14 * s }, g);
    el("line", { x1: p[0], y1: p[1], x2: p[2], y2: p[3], stroke: "#000", "stroke-width": 5.5 * s, "stroke-opacity": ".55", "pointer-events": "none" }, g);
    el("line", { x1: p[0], y1: p[1], x2: p[2], y2: p[3], stroke: col, "stroke-width": 3.2 * s, "stroke-dasharray": a.kind === "weapons" ? "" : `${2 * s} ${3 * s}`, "pointer-events": "none" }, g);
    const ux = (x2 - x1) / len, uy = (y2 - y1) / len;
    el("polygon", { points: `${p[2] + ux * 7 * s},${p[3] + uy * 7 * s} ${p[2] - uy * 5 * s},${p[3] + ux * 5 * s} ${p[2] + uy * 5 * s},${p[3] - ux * 5 * s}`, fill: col, stroke: "#000", "stroke-width": 1 * s, "pointer-events": "none" }, g);
    const lx = (p[0] + p[2]) / 2, ly = (p[1] + p[3]) / 2;
    el("rect", { x: lx - 13 * s, y: ly - 9 * s, width: 26 * s, height: 15 * s, rx: 3 * s, fill: "#0c0f13", "fill-opacity": ".85", stroke: col, "stroke-width": 1.2 * s, "pointer-events": "none" }, g);
    const tx = el("text", { x: lx, y: ly + 2.5 * s, "text-anchor": "middle", "font-size": 11 * s, "font-weight": 700, fill: "#fff", stroke: "#000", "stroke-width": 2.5 * s, "paint-order": "stroke", "pointer-events": "none" }, g);
    tx.textContent = `${a.hits}/${a.shots}`;

  });
}
// 3D: the placard is a flat card of a fixed size in the world, so it shrinks as the camera pulls back (s = screen pixels per board unit there);
// its text drops to the name alone when it would be too small to read the bars
const cardF = (s) => Math.max(0.45, Math.min(1.1, s / 1.2));
// MEGAMEK SPRITES IN THE FLAT MAP TOO (Daniel, 2026-12-01: "sprites should be used in 2d mode too"): the same picture the tabletop view uses (the exact model
// in sprites/ by spritemap.js, else its chassis, else one of the few packed ones in mechsprites.js), turned to the unit's facing; a unit with none keeps
// the plain stand-in figure. The two script files are loaded the first time the flat map is drawn, and the map is drawn again when they are in.
const SPRITE_FACE = { N: 0, NE: 60, SE: 120, S: 180, SW: 240, NW: 300 };
let spritesAsked = false;
function loadSprites() {
  if (spritesAsked) return; spritesAsked = true;
  const add = (src) => new Promise((ok) => { const t = document.createElement("script"); t.src = src; t.onload = ok; t.onerror = ok; document.head.appendChild(t); });
  Promise.all([window.MECH_SPRITES ? 0 : add("mechsprites.js"), window.MECH_SPRITE_MAP ? 0 : add("spritemap.js")]).then(() => { if (S.board) redraw(); });
}
function spriteHref(mech) {
  const norm = (x) => String(x || "").toLowerCase().replace(/[^a-z0-9]/g, ""), n = norm(mech), M = window.MECH_SPRITE_MAP;
  if (M) { if (M.exact[n]) return "sprites/" + encodeURIComponent(M.exact[n]); let best = null; for (const k of Object.keys(M.chassis)) if (n.startsWith(k) && (!best || k.length > best.length)) best = k; if (best) return "sprites/" + encodeURIComponent(M.chassis[best]); }
  const P = window.MECH_SPRITES || {}; let best = null; for (const k of Object.keys(P)) { const q = norm(k); if (q && n.startsWith(q) && (!best || q.length > norm(best).length)) best = k; }
  return best ? P[best] : null;
}
function drawUnits(layer) {
  const placed = [], hit = (a, b) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
  const list = S.units.filter((u) => u.hex && !u.destroyed);
  // a placard is the same size on the screen at any zoom in the flat map: k = map units per screen pixel
  const d3 = MV.is3d(), uh = MV.unitHeight(), k0 = MV.k(); MV.markScale();
  for (const u of list) { const [x, y] = at(u.hex, uh), r = R * sc(u.hex); placed.push({ x: x - r * 0.7, y: y - r * 0.7, w: r * 1.4, h: r * 1.4 }); } // the sprites
  const baseCount = placed.length;
  for (const u of MV.order(list.map((v) => v.hex)).map((h) => list.find((v) => v.hex === h))) {
    const s = sc(u.hex), Rs = R * s, k = d3 ? cardF(s) : k0, W = 92 * k, H = 38 * k, small = d3 && k < 0.6;
    const [x, y] = at(u.hex, uh), col = teamColour(u), mine = u.team === S.myTeam, fr = fracs(u);
    const g = el("g", { "data-unit": u.id, style: "cursor:pointer" }, layer);
    // the hex base: drawn here in the flat map; in 3D the base is a solid piece of the scene and only its outline is drawn
    el("polygon", { points: d3 ? HP(u.hex, 0.8, uh) : pts(x, y, 0.8), fill: d3 ? "transparent" : col, "fill-opacity": ".5", stroke: S.sel === u.id ? "#fff" : col, "stroke-width": (S.sel === u.id ? 3 : 1.8) * s, "stroke-dasharray": mine ? "" : `${5 * s} ${3 * s}` }, g);
    const pic = !d3 ? (loadSprites(), spriteHref(u.mech || u.name)) : null;
    if (pic) { const w = R * 1.6, h = w * 72 / 84; el("image", { href: pic, x: x - w / 2, y: y - h / 2, width: w, height: h, transform: `rotate(${SPRITE_FACE[u.facing] || 0} ${x} ${y})`, "pointer-events": "none" }, g); }
    else if (!d3) { // no picture for this unit: the plain stand-in figure (head, torso, arms, legs)
      const sp = el("g", { transform: `translate(${x},${y - 1}) scale(${R / 34})`, fill: "#f4f6f8", stroke: "#0c0f13", "stroke-width": 1, "pointer-events": "none" }, g);
      el("circle", { cx: 0, cy: -13, r: 4.2 }, sp); el("rect", { x: -7, y: -8, width: 14, height: 12, rx: 2 }, sp);
      el("rect", { x: -12, y: -7, width: 4.5, height: 12, rx: 1.5 }, sp); el("rect", { x: 7.5, y: -7, width: 4.5, height: 12, rx: 1.5 }, sp);
      el("rect", { x: -6, y: 5, width: 5, height: 10, rx: 1.5 }, sp); el("rect", { x: 1, y: 5, width: 5, height: 10, rx: 1.5 }, sp);
    }
    // a triangle pointing along DIR facing d: tip at tipR radii, base at baseR radii, half width hw board units
    const tri = (d, tipR, baseR, hw, fill, sw) => {
      const q = (a, b) => P(u.hex, d[0] * a + d[1] * b / R * -1, d[1] * a + d[0] * b / R, uh).join(",");
      return el("polygon", { points: `${q(tipR, 0)} ${q(baseR, -hw)} ${q(baseR, hw)}`, fill, stroke: "#000", "stroke-width": sw * s, "pointer-events": "none" }, g);
    };
    const d = DIR[u.facing] || DIR.N;
    tri(d, 0.82, 0.58, 6, "#fff", 1.2);
    // TORSO TWIST, either side (Daniel, 2026-11-24: "a clear signal of torso twists made by both sides"): an amber arrow the way the torso faces
    if (u.twist) { const F = ["N", "NE", "SE", "S", "SW", "NW"], tf = F[(F.indexOf(u.facing) + u.twist + 6) % 6], t = DIR[tf] || DIR.N;
      tri(t, 0.62, 0.36, 5, "#ffb000", 1);
      const tt = el("title", {}, g); tt.textContent = `torso twisted to face ${tf}`; }
    // moved this turn: a check mark on the hex base
    if (movedMark(u)) { const [mx, my] = P(u.hex, -0.55, -0.55, uh); el("circle", { cx: mx, cy: my, r: 7 * s, fill: "#2e7d4f", stroke: "#fff", "stroke-width": 1.2 * s, "pointer-events": "none" }, g); const ck = el("text", { x: mx, y: my + 3.5 * s, "text-anchor": "middle", "font-size": 10 * s, "font-weight": 700, fill: "#fff", "pointer-events": "none" }, g); ck.textContent = "\u2713"; }
    // placard: the first spot that does not cover a sprite or another placard
    let spot = SPOTS[0];
    for (const sp of SPOTS) { const r = { x: x + sp[0] * Rs - W / 2, y: y + sp[1] * Rs - (sp[1] < 0 ? H : 0), w: W, h: H }; if (!placed.slice(baseCount).some((p) => hit(p, r)) && !placed.slice(0, baseCount).some((p) => hit(p, r) && !(Math.abs(sp[0]) < 0.01 && Math.abs(sp[1]) < 0.9))) { spot = sp; break; } }
    const px = x + spot[0] * Rs - W / 2, py = y + spot[1] * Rs - (spot[1] < 0 ? H : 0);
    placed.push({ x: px, y: py, w: W, h: H });
    const far = Math.abs(spot[0]) > 0.5 || Math.abs(spot[1]) > 0.8;
    // PLACARDS STEP BACK when they are not the centre of attention (Daniel, 2026-11-26; Section 14, L1): the active unit, the target and the last
    // clicked at full strength, the rest at half; all faint while the weapons (or physical attacks) are up
    const foc = placardFocus(), boxesUp = attackBoxes().length > 0 && UI.wl === "ring", pop = boxesUp ? (foc.has(u.id) ? 0.5 : 0.2) : inMovement() ? (u.moved && !u.destroyed ? 0.4 : 1) : foc.has(u.id) ? 1 : 0.5;   // Movement: who has still to move stands out (solid), who has moved steps back (Daniel, 2026-11-27)
    const gp = el("g", { opacity: pop }, g);
    if (far) el("line", { x1: x, y1: y, x2: px + W / 2, y2: py + (spot[1] < 0 ? H : 0), stroke: col, "stroke-width": 1.4 * k, "pointer-events": "none" }, gp);
    const cardH = small ? 17 * k : H;
    el("rect", { x: px, y: py, width: W, height: cardH, rx: 3 * k, fill: "#0c0f13", "fill-opacity": ".88", stroke: col, "stroke-width": 1.6 * k }, gp);
    const t = el("text", { x: px + 5 * k, y: py + 13 * k, "font-size": 11 * k, "font-weight": 700, fill: "#fff", "pointer-events": "none" }, gp); t.textContent = short(u) + (u.name ? " " + u.name.replace(/^\D*/, "") : "");
    if (S.fire && S.req && S.req.kind === "target" && S.req.enemies.some((e) => e.id === u.id)) drawTnPill(layer, u, px + W + 2 * k, py, k, cardH);
    // a unit that has moved shows its TMM where an enemy's to-hit number goes, until the fire phase begins (Daniel, 2026-11-27)
    if (movedMark(u) && u.tmm != null) { const bw = 36 * k, bh = 15 * k, tg = el("g", { "pointer-events": "none" }, layer);
      el("rect", { x: px + W + 3 * k, y: py, width: bw, height: bh, rx: 3 * k, fill: "#0c0f13", "fill-opacity": ".88", stroke: "#8fb2d4", "stroke-width": 1.2 * k }, tg);
      const tx = el("text", { x: px + W + 3 * k + bw / 2, y: py + 11 * k, "text-anchor": "middle", "font-size": 9.5 * k, "font-weight": 700, fill: "#cfe3f6" }, tg); tx.textContent = "TMM " + (u.tmm > 0 ? "+" : "") + u.tmm; }
    // LEFT / RIGHT BARS (Section 24 item 24; the mockup's lrBar): armour and structure split at the centre, the unit's left side on the left
    // half and its right on the right, each wearing in from its outer edge, so the damaged side shows; heat stays one bar
    const sa = { l: sideFrac(u, "a", "Left"), r: sideFrac(u, "a", "Right") }, ss = { l: sideFrac(u, "s", "Left"), r: sideFrac(u, "s", "Right") };
    const aCol = (v) => (v > 0.5 ? "#6fbf86" : v > 0.25 ? "#dba94a" : "#e07468"), sCol = (v) => (v > 0.5 ? "#8fb2d4" : "#e07468");
    if (!small) [["A", sa, aCol], ["S", ss, sCol], ["H", fr.h, () => "#ff7a3c"]].forEach(([lab, v, cf], i) => {
      const by = py + (17 + i * 6.8) * k, bx = px + 14 * k, bw = W - 19 * k, bh = 5.4 * k;
      const l = el("text", { x: px + 5 * k, y: by + 5.4 * k, "font-size": 7.5 * k, fill: "#aab", "pointer-events": "none" }, gp); l.textContent = lab;
      el("rect", { x: bx, y: by, width: bw, height: bh, fill: "#2b333d" }, gp);
      if (typeof v === "number") { el("rect", { x: bx, y: by, width: bw * v, height: bh, fill: cf(v) }, gp); return; }
      const hw = bw / 2;
      el("rect", { x: bx + hw * (1 - v.l), y: by, width: hw * v.l, height: bh, fill: cf(v.l) }, gp);
      el("rect", { x: bx + hw, y: by, width: hw * v.r, height: bh, fill: cf(v.r) }, gp);
      el("line", { x1: bx + hw, y1: by, x2: bx + hw, y2: by + bh, stroke: "#000", "stroke-width": 0.9 * k }, gp);
    });
    if (u.prone) { const p = el("text", { x: x + 16 * s, y: y - 18 * s, "font-size": 8 * s, fill: "#ffd400", "font-weight": 700, stroke: "#000", "stroke-width": 2 * s, "paint-order": "stroke" }, g); p.textContent = "PRONE"; }
    if (u.shutdown) { const p = el("text", { x: x + 16 * s, y: y - 8 * s, "font-size": 8 * s, fill: "#e07468", "font-weight": 700, stroke: "#000", "stroke-width": 2 * s, "paint-order": "stroke" }, g); p.textContent = "OFF"; }
  }
}
// the units at the centre of attention: the active one, the target, the last clicked
function placardFocus() { return new Set([(activeUnit() || {}).id, S.fire ? S.fire.tcur : S.req && S.req.kind === "physical" ? physTarget() : -1, UI.last && UI.last.kind === "unit" ? UI.last.id : -1]); }
// L6 for the Physical Attack Phase: each enemy within reach shows its best to-hit number over it; a tap makes it the target
function drawPhysTargets(layer) {
  const by = new Map(); for (const o of physOpts()) if (!o.blocked) by.set(o.target, Math.min(by.get(o.target) ?? 99, o.tn));
  for (const [id, tn] of by) { const u = unit(id); if (!u || !u.hex) continue; const s = sc(u.hex), cur = id === physTarget(), [px, py] = P(u.hex, 0.3, -0.95, MV.unitHeight());
    el("polygon", { points: HP(u.hex, 0.95), fill: "#e07468", "fill-opacity": cur ? ".35" : ".18", stroke: "#e07468", "stroke-width": (cur ? 3.5 : 2) * s, "pointer-events": "none" }, layer);
    const g = el("g", { style: "cursor:pointer", "data-tn-pill": id }, layer);
    el("rect", { x: px, y: py, width: 28 * s, height: 15 * s, rx: 3 * s, fill: "#000", stroke: cur ? "#fff" : "#e07468", "stroke-width": 1.2 * s }, g);
    const tx = el("text", { x: px + 14 * s, y: py + 11 * s, "text-anchor": "middle", "font-size": 10 * s, "font-weight": 700, fill: "#fff", "pointer-events": "none" }, g); tx.textContent = tnText(tn) + "+";
    g.addEventListener("click", (ev) => { ev.stopPropagation(); physSetTarget(id); redraw(); }); }
}
// armour, structure and heat as fractions (1 = untouched; heat 1 = at the unit's limit)
function fracs(u) {
  const mx = S.maxLoc[u.id] || {}; let a = 0, am = 0, st = 0, sm = 0;
  for (const [loc, v] of Object.entries(u.locs || {})) { const m = mx[loc] || v; a += v[0] + (v[1] || 0); am += m[0] + (m[1] || 0); st += v[2]; sm += m[2]; }
  return { a: am ? Math.max(0, a / am) : 1, s: sm ? Math.max(0, st / sm) : 1, h: Math.min(1, (u.heat || 0) / Math.max(1, u.max_heat || 30)) };
}
// MOVED THIS TURN (Section 24 item 3): during the Movement Phase a unit that has moved carries a check mark (map, placard, strip)
const inMovement = () => !!S.req && ["move_order", "movement", "stand_up", "boost", "jump_boost"].includes(S.req.kind);
const movedMark = (u) => inMovement() && !!u.moved && !u.destroyed;
// ---------------------------------------------------------------- THE OVERLAY UI (Daniel, 2026-11-26; INTEGRATION__UI_SYNC.md Section 14)
// The map fills the screen. Two panels lie over it: sideways, your enemy's side on the LEFT and yours on the RIGHT; upright, a band above (the
// enemy's side) and one below (yours). The square between them is the clear area: the camera frames it, the weapons stand round its middle.
// There is no unit sheet: its jobs are in the inspector (top half, opened by a long press) and the two wings (side drawers). Built from the
// frame mockup version 2.5 (reference_art/battlerom_ui/battlerom_frame_mockup.html); every number here is the engine's.
const TABS = ["Hex", "Unit", "Target", "Move", "Weapons", "To-hit", "Attack", "Heat", "Options"];
const UI = { wing: { L: 0, R: 0 }, wtab: { move: { L: "Move", R: "Unit" }, fire: { L: "Target", R: "Weapons" }, phys: { L: "Target", R: "Attack" }, end: { L: "Heat", R: "Unit" } },
  insp: { open: 0, tab: "Context", hex: null, uid: null, why: "" }, menu: false, last: null, wl: pref("wl", "ring"), ins: { l: 0, r: 0, t: 0, b: 0 }, wide: false,
  cyc: null, twist: null, pickHex: null, atkSel: null, lim: {}, aimOpen: false, focusW: null, done: new Set(), aord: [], mine: [] };
// which phase the question belongs to: "move" (deployment and movement), "fire" (spotting, TAG, weapons), "phys" (physical attacks), "end"
const phaseKey = () => { const k = S.req && S.req.kind; return ["target", "declaration", "spot", "tag"].includes(k) ? "fire" : k === "physical" ? "phys" : k === "end_phase" ? "end" : "move"; };
const PHASE_LABEL = { move: "Movement", fire: "Weapon Attack", phys: "Physical Attack", end: "End Phase" };
const activeUnit = () => unit(S.req && S.req.unit != null ? S.req.unit : S.sel);
// the to-hit number the engine gives for a unit as a target of the active unit right now (the weapon attack's base, or the physical attack's)
function targetTn(id) {
  if (S.fire) { const e = S.fire.pvt.get(id); return e && e.req ? e.req.base_tn : null; }
  if (S.req && S.req.kind === "physical") { const p = physOpts().find((o) => o.target === id && !o.blocked); return p ? p.tn : null; }
  return null;
}
const tnText = (n) => (n == null ? "—" : n > 12 ? "×" : String(Math.max(2, n)));

// ---- the panels
function lastText() {
  const L = UI.last, a = activeUnit(); if (!L) return '<span class="msg">tap a hex or an enemy</span>';
  if (L.kind === "unit") { const u = unit(L.id); if (!u) return ""; const d = a && a.hex && u.hex ? dist(a.hex, u.hex) : null, tn = u.team !== S.myTeam ? targetTn(u.id) : null;
    return `<b>${esc(u.name)}</b> ${esc(u.mech || "")}${tn != null ? ` &middot; TN <b>${tnText(tn)}</b>` : ""}${d != null && u.team !== S.myTeam ? ` &middot; ${d} hex${d === 1 ? "" : "es"}` : ""}${u.shutdown ? " &middot; shut down" : ""}${u.prone ? " &middot; prone" : ""}${u.destroyed ? " &middot; destroyed" : ""}`; }
  const h = S.board && S.board.hexes[L.l]; if (!h) return "";
  return `<b>Hex ${L.l}</b> &middot; level ${h.l || 0}${terrainText(h) !== "clear" ? " &middot; " + esc(terrainText(h)) : ""}`;
}
function terrainText(h) { const f = h.f || {}; return Object.entries(f).filter(([k]) => !/^bldg_|^road_|elev/.test(k)).map(([k, v]) => `${k.replace(/_/g, " ")}${v && v !== true && v !== 0 ? " " + v : ""}`).join(", ") + (h.b ? (Object.keys(f).length ? ", " : "") + "building" : "") || "clear"; }
function echip(u) {
  const sel = UI.last && UI.last.kind === "unit" && UI.last.id === u.id, tg = (S.fire && S.fire.tcur === u.id) || (S.req && S.req.kind === "physical" && physTarget() === u.id);
  return `<div class="echip${sel ? " sel" : ""}${tg ? " tgt" : ""}${u.destroyed ? " dead" : ""}" data-act="chip" data-u="${u.id}" title="${esc(u.name + " " + (u.mech || ""))}" style="color:${teamColour(u)}">${esc(short(u))}${u.shutdown ? " &#9211;" : ""}<b>${Math.round(fracOf(u) * 100)}%</b></div>`;
}
const doneNow = (u) => (phaseKey() === "move" ? movedMark(u) : UI.done.has(u.id));
function fchip(u) {
  return `<div class="fchip${u.id === (activeUnit() || {}).id ? " sel" : ""}${doneNow(u) ? " done" : ""}${u.destroyed ? " dead" : ""}" data-act="chip" data-u="${u.id}"><b style="color:${teamColour(u)}">${doneNow(u) ? "&#10003; " : ""}${esc(u.mech || u.name)}</b><span class="msg">${esc(u.name)}${u.prone ? " &middot; prone" : ""}${u.shutdown ? " &middot; off" : ""}</span><span class="bar"><i style="width:${Math.round(fracOf(u) * 100)}%"></i></span></div>`;
}
// heat (Daniel, 2026-11-26): "current heat count (total heat dissipation): end of heat phase total"
const heatLine = (cur, diss, end) => `${cur} (${diss}): ${end}`;
function moveHeatParts() {
  const u = activeUnit() || {}, o = S.mv && S.dest ? optNow() : null, mh = o ? o.heat || 0 : 0, diss = u.sinks ?? 0, cur = u.heat || 0;
  return { cur, diss, mh, end: Math.max(0, cur + mh - diss) };
}
function fireHeatParts() {
  // the count the unit stands at NOW in the fire phase: what it carried in, plus what its movement made, plus each weapon that is picked to fire
  // (Daniel, 2026-11-27: running 10 double sinks' worth of nothing shows 2; four ER medium lasers then show 7, 12, 17, 22)
  const D = S.decl; if (!D) { const u = activeUnit() || {}, c = (u.heat || 0) + (u.move_heat || 0); return { cur: c, diss: u.sinks ?? 0, end: Math.max(0, c - (u.sinks ?? 0)), gen: u.move_heat || 0 }; }
  const r = D.req, w = S.fire ? fireTotals().heat : [...D.sel].reduce((a, id) => a + ((D.rows.find((x) => x.id === id) || {}).heat || 0), 0);
  return { cur: r.heat + r.move_heat + w, diss: r.dissipation, gen: r.move_heat + w, end: heatIfFired() };
}
const heatLimit = (u) => (u && UI.lim[u.id] != null ? UI.lim[u.id] : 4);   // Fire! shows a warning above this end-of-turn heat (the Heat tab sets it; 5 is the scale's first step, Core p.103)
function mpwHtml() {
  const u = activeUnit(), k = phaseKey();
  if (!u || !S.req) return `<button class="mpw" data-act="mpw" disabled><span class="big">${u ? "Heat " + (u.heat || 0) : "&nbsp;"}</span></button>`;
  if (k === "fire" || k === "phys" || k === "end") {
    const h = k === "fire" ? fireHeatParts() : { cur: (u.heat || 0) + (u.move_heat || 0), diss: u.sinks ?? 0, end: k === "end" ? S.req.heat.projected : Math.max(0, (u.heat || 0) + (u.move_heat || 0) - (u.sinks ?? 0)), gen: 0 };
    const hot = k === "fire" && h.gen > h.diss, pods = (eq(u).coolant || {}).pods, now = (eq(u).coolant || {}).mode === "now";
    return `<button class="mpw${hot && !now ? " hot" : ""}" data-act="mpw"><span class="big two">Heat<br>${heatLine(h.cur, h.diss, h.end)}</span>${hot && pods ? `<span class="hint on">${now ? "coolant pod: will use" : "tap: use a coolant pod?"}</span>` : ""}</button>`;
  }
  const v = S.mv;
  if (!v) return `<button class="mpw" data-act="mpw"><span class="big">${u.moved ? "Moved" : `MP ${u.run}`}</span><span class="sm">walk ${u.walk}${u.jump ? " · jump " + u.jump : ""}</span><span class="hint">hold: more</span></button>`;
  const o = S.dest ? optNow() : null, j = jumpOn(), max = S.attackSel ? mvBudget(S.attackSel.mode) : o ? mvBudget(o.mode) : j ? v.jump : v.run, used = S.attackSel ? S.attackSel.mp : o ? o.mp : 0, h = moveHeatParts();
  const canJump = v.jump > 0 && !standing() && !(u.prone && !S.standOn);
  return `<button class="mpw" data-act="mpw"><span class="big">MP ${Math.max(0, max - used)}<small>/${max}</small></span><span class="ht${h.end > heatLimit(u) ? " over" : ""}">Heat<br>${heatLine(h.cur, h.diss, h.end)}</span><span class="sm">${canJump ? `<span class="jmp${j ? " on" : ""}" title="${j ? "Jump mode is ON: tap to go back to the ground moves" : "Tap this button to switch to jump mode"}">&#10548; JUMP${j ? " ON" : ""}</span> ` : ""}TMM +${S.attackSel ? S.attackSel.tmm ?? 0 : o ? o.tmm : 0}</span><span class="hint">${canJump ? (j ? "tap: back to ground" : "tap: Jump") : "hold: more moves"}</span></button>`;
}
const STRIKE_LABEL = ["Strike", "Alpha Strike!", "ALPHA STRIKE!"];
// the Strike / Alpha Strike button, ABOVE Commit in the fire phase (Daniel, 2026-11-29, P18 item 8; on 2026-11-27 it sat beside the heat display)
function strikeHtml() {
  if (phaseKey() === "fire" && S.decl && S.req && S.req.kind !== "spot" && S.req.kind !== "tag") return `<button class="strike" data-act="strike" title="the weapons worth their heat, then everything in range, then everything with the best twist">${STRIKE_LABEL[S.decl.strike % 3]}</button>`;
  return "";
}
// option 1: the context button of the moment (Stand up while a prone unit is asked; Spot in the fire phase), or nothing
function ctxBtnHtml() {
  if (S.req && S.req.kind === "stand_up") return `<button class="more ctx${S.standOn ? " on" : ""}" data-act="standup">Stand up</button>`;
  // THE SPOT TOGGLE (Daniel, 2026-12-03): the unit firing now spots the target in view; again to stop. Only when a friend could use it
  if (S.req && S.req.kind === "target" && S.fire && (spotting(S.fire.unit, S.fire.tcur) || spotCount(S.fire.tcur))) {
    const on = spotting(S.fire.unit, S.fire.tcur);
    return `<button class="more ctx${on ? " on" : ""}" data-act="spot" title="${on ? "Stop spotting this target" : "Spot this target for a friend's indirect fire"}">Spot</button>`; // on = yellow (the label stays short: the bar is phone-wide)
  }
  return "";
}
// option 2: more actions (the inspector)
function moreHtml() { return `<button class="more" data-act="more" aria-label="More actions" title="More actions (the inspector)">&#8943;</button>`; }
// COMMIT: hold to commit (650 ms); the label follows the plan (F3), its colour the move or the attack (F4), a warning for a known chance (F5)
function commitState() {
  const r = S.req, k = phaseKey(), u = activeUnit();
  if (!r) return S.over ? { lab: "Battle over", col: "#8795a5", dis: true } : { lab: "Working", sub: "the engine", col: "#8795a5", dis: true };
  if (r.kind === "deploy") return S.dp && S.dp.hex ? { lab: "Place", sub: `${S.dp.hex} facing ${S.dp.facing}`, col: "#00e5ff" } : { lab: "Place", sub: "tap a green hex", col: "#8795a5", dis: true };
  if (k === "end") return { lab: "Continue", sub: "hold to commit", col: "#8795a5" };
  if (["boost", "jump_boost", "spot", "tag"].includes(r.kind)) return { lab: "Answer", sub: "the question above", col: "#8795a5", dis: true };
  if (k === "fire") {
    if (!S.decl && !S.fire) return { lab: "Hold fire", sub: "hold to commit", col: "#8795a5" };
    const n = S.fire ? S.fire.assign.size : S.decl.sel.size, t = S.fire ? fireTotals().per.size : 1, hp = fireHeatParts();
    return n ? { lab: "Fire!", sub: `${n} weapon${n > 1 ? "s" : ""}${t > 1 ? ` · ${t} targets` : ""}${S.aim && S.aim.loc ? " · aimed " + LOCAB[S.aim.loc] : ""}`, col: "#e0503c", warn: hp.end > heatLimit(u) } : { lab: "Hold fire", sub: "hold to commit", col: "#8795a5" };
  }
  if (k === "phys") { const n = physOn().length; return n ? { lab: "Attack!", sub: `${n} attack${n > 1 ? "s" : ""}`, col: "#e0503c" } : { lab: "No attack", sub: "hold to commit", col: "#8795a5" }; }
  // movement
  if (r.kind === "move_order" && !S.mv) { const v = S.views[S.sel]; return v && v.seq === S.seq ? { lab: "Move", sub: (unit(S.sel) || {}).prone ? "stand up next" : "plan next", col: "#00e5ff" } : { lab: "Move", sub: "looking...", col: "#8795a5", dis: true }; }
  if (S.attackSel) return { lab: S.attackSel.kind === "charge" ? "Charge" : "Death from above", sub: `${S.attackSel.mp} MP`, col: S.attackSel.kind === "charge" ? "#ffd400" : "#ff0000", warn: true };
  const o = S.dest ? optNow() : null, stand = standing() ? S.standOn : !!(S.pstand && S.order);
  if (standing() && !S.standOn) return { lab: "Stay prone", sub: S.prone && S.prone.facing ? "turn to " + S.prone.facing : "hold to commit", col: "#8795a5" };
  if (!o) return { lab: stand ? "Stand up" : "Stand still", sub: S.drop ? "then drop prone" : "hold to commit", col: stand ? "#00e5ff" : "#8795a5", warn: stand };
  const col = { Walk: "#00e5ff", Run: "#ffd400", Jump: "#ff0000" }[o.mode] || "#8795a5";
  return { lab: stand ? "Stand + " + o.mode : o.mode === "Stand Still" ? "Stand still" : o.mode, sub: `${o.mp} MP${S.drop ? " · drop prone" : ""}`, col, warn: stand || hazardList(o).length > 0 || (o.boost || 0) > 0 };
}
function commitHtml() {
  const c = commitState(); if (SAVE.candidate) c.lab = "Meddle";   // the first answer held in a candidate timeline creates it (REC layer)
  const light = ["#00e5ff", "#ffd400", "#8795a5"].includes(c.col);
  return `<button class="commit ${light ? "lt" : "dk"}" data-act="commit" data-hold="1" style="background-color:${c.col}" ${c.dis ? "disabled" : ""}><span class="fill"></span><span class="warn">${c.warn ? "&#9888;" : ""}</span><span class="lab">${esc(c.lab)}</span><span class="sub">${esc(c.sub || "")}</span></button>`;
}
function canUndo() { const k = phaseKey(); if (!S.req) return false; if (k === "fire") return !!(S.fire ? S.fire.assign.size : S.decl && S.decl.sel.size); if (k === "phys") return physOn().length > 0;
  return !!(S.way.length || S.dest || S.attackSel || S.standOn || (S.prone && S.prone.facing) || S.drop || (S.dp && S.dp.hex) || (S.mv && jumpOn())); }
const udHtml = () => `<button class="ic" aria-label="Undo" title="Undo (Esc)" data-act="undo" ${canUndo() ? "" : "disabled"}>&#8630;</button><button class="ic" aria-label="Clear" title="Clear" data-act="clear" ${canUndo() ? "" : "disabled"}>&#10005;</button>`;
function turnText() {
  if (!S.req) return S.over ? "Battle over" : S.phaseText || "Working...";
  if (S.req.kind === "deploy") return "<b>Deployment</b>";
  const turn = (S.log.map((l) => /=== TURN (\d+)/.exec(l)).filter(Boolean).pop() || [])[1];
  const k = phaseKey(), left = k === "fire" || k === "phys" ? S.units.filter((u) => u.team === S.myTeam && u.hex && !u.destroyed && !u.shutdown && !UI.done.has(u.id)).length : null;
  return `Turn ${turn || "?"} &middot; <b>${PHASE_LABEL[k]}</b>${esc(turnStatus())}${left != null ? ` &middot; ${left} to ${k === "fire" ? "fire" : "attack"}` : ""}`;
}
function chrome() {
  const app = $("app"), W = app.clientWidth, H = app.clientHeight, wide = W >= H, k = phaseKey(), u = activeUnit();
  UI.wide = wide; if (wide && !UI.wingInit) { UI.wingInit = 1; UI.wing = { L: 1, R: 1 }; }   // landscape / PC: the wings start OPEN (Daniel, 2026-11-29, P18 item 2)
  app.classList.toggle("wide", wide); app.classList.toggle("tall", !wide); app.classList.toggle("d3", MV.is3d());
  const mine = S.units.filter((x) => x.team === S.myTeam), foes = S.units.filter((x) => x.team !== S.myTeam && S.myTeam != null);
  const tline = `<div class="tbar c3"><button data-act="menu">Menu</button><b>BattleROM</b><button class="rec" data-act="rec" title="Time travel: go back to an earlier question and play it again">&#9679; REC</button></div>`;
  const estrip = `<div class="srow"><button class="arr" data-act="step" data-team="f" data-d="-1" aria-label="Previous enemy">&lsaquo;</button><div class="chips" id="estrip">${foes.map(echip).join("")}</div><button class="arr" data-act="step" data-team="f" data-d="1" aria-label="Next enemy">&rsaquo;</button></div>`;
  const lastL = `<div class="line last"><span class="k">Last</span><span class="t">${lastText()}</span><button data-act="inspect" ${UI.last ? "" : "disabled"}>Inspect</button></div>`;
  const actL = `<div class="line act"><span class="k">Active</span><span class="t">${u ? `<b>${esc(u.name)}</b> ${esc(u.mech || "")}${u.prone ? " &middot; prone" : ""}` : '<span class="msg">waiting</span>'}</span><button data-act="report" id="rep-btn">Report</button></div>`;
  const fstrip = `<div class="srow"><button class="arr" data-act="step" data-team="m" data-d="-1" aria-label="Previous unit">&lsaquo;</button><div class="chips" id="strip">${mine.map(fchip).join("")}</div><button class="arr" data-act="step" data-team="m" data-d="1" aria-label="Next unit">&rsaquo;</button></div>`;
  const boxes = attackBoxes(), list = UI.wl === "list" && boxes.length ? `<div class="wlist">${boxes.join("")}</div>` : "";
  if (wide) {
    $("pnE").innerHTML = tline + estrip + lastL + (list || '<div class="grow"></div>');
    $("pnF").innerHTML = actL + fstrip + '<div class="grow"></div>';
  } else {
    $("pnE").innerHTML = tline + estrip + lastL;
    $("pnF").innerHTML = (list ? list.replace('class="wlist"', 'class="wlist" style="max-height:150px"') : "") + actL + fstrip;
  }
  // THE ACTION BAR sits at the bottom of the MAP area in every orientation (Daniel, 2026-11-29, P18 item 1), with the Strike button above Commit
  // (item 8: next to the weapon list, above the Commit button)
  // the order (Daniel, 2026-12-03): widget, option 1 (the context button: Stand up, Spot), Commit in the centre, option 2 (more: the inspector),
  // Undo over Clear; Strike floats above Commit (a weapons button, not part of the bar)
  $("afloat").innerHTML = `<div class="l">${mpwHtml()}<span class="opt">${ctxBtnHtml()}</span></div><div class="cc">${strikeHtml()}${commitHtml()}</div><div class="r"><span class="opt">${moreHtml()}</span><span class="ud">${udHtml()}</span></div>`;
  $("ring").innerHTML = (UI.wl === "ring" && !UI.pickHex ? boxes.join("") : "") + ctxHtml();
  $("phase").innerHTML = turnText();
  drawWings(); drawInsp(); drawMenu(); drawSelCard();
  layoutPanels(); placeOverlay();
  if (typeof TT !== "undefined") TT.sync();   // REC layer: its strip, the report's tabs, the Report / Inspect buttons kept on top of their panels
}
// the clear area: what the panels leave of the map (the camera frames it; the weapons stay inside it)
// THE EXPANDED PLACARD of the selected unit (Daniel, 2026-11-29, P18): a card at the top right of the map area with what the little placards leave out;
// it is the unit last clicked, else the active one. A tap opens or folds it; a long press on it opens the inspector's Summary.
function drawSelCard() {
  const c = $("selcard"), id = UI.last && UI.last.kind === "unit" ? UI.last.id : (activeUnit() || {}).id, u = id != null ? unit(id) : null;
  if (!u || !u.hex || !S.board) { c.hidden = true; return; }
  const f = fracs(u), mine = u.team === S.myTeam, col = teamColour(u), open = UI.selOpen != null ? UI.selOpen : UI.wide;
  const st = [u.destroyed ? "destroyed" : "", u.shutdown ? "shut down" : "", u.prone ? "prone" : "", u.moved ? "moved" : ""].filter(Boolean).join(", ") || "ready";
  const bar = (v, cl) => `<div class="bar"><i style="width:${Math.round(v * 100)}%;background:${cl}"></i></div>`;
  c.style.borderTop = `3px solid ${col}`;
  c.innerHTML = `<div class="nm" style="color:${col}">${esc(u.name || "")} ${esc(u.mech || "")}</div>` + (open ? `<div class="sub">${mine ? "yours" : "enemy"} &middot; ${st} &middot; faces ${esc(u.facing || "?")}</div>
    <div class="kv2"><span>Pilot</span><span>${u.gunnery ?? "?"} / ${u.piloting ?? "?"}${u.pilot_hits ? ` (${u.pilot_hits} hit${u.pilot_hits > 1 ? "s" : ""})` : ""}</span><span>Move</span><span>${u.walk}/${u.run}${u.jump ? "/" + u.jump : ""}</span><span>Heat</span><span>${u.heat || 0}${u.sinks != null ? ` (sinks ${u.sinks})` : ""}</span></div>
    <div class="kv2" style="grid-template-columns:auto 1fr"><span>Armor ${Math.round(f.a * 100)}%</span><span>${bar(f.a, f.a > 0.5 ? "#6fbf86" : f.a > 0.25 ? "#dba94a" : "#e07468")}</span><span>Struct ${Math.round(f.s * 100)}%</span><span>${bar(f.s, f.s > 0.5 ? "#8fb2d4" : "#e07468")}</span></div>` : "");
  c.hidden = false;
}
function layoutPanels() {
  const app = $("app"), W = app.clientWidth, H = app.clientHeight, wide = W >= H;
  // the map's clear area is about HALF the screen's width whatever the shape of the screen (Daniel, 2026-11-29, P18 item 3); the wings and the force
  // lists share the two quarters either side of it
  // BUTTONS STAY PROPORTIONAL TO THE SCREEN (Daniel, 2026-11-29, P18 item 5: "tiny on PC"): the action bar is drawn at 1x up to a phone-sized window and
  // grows with the window to 1.6x; it is scaled from its bottom left corner, so its box is made narrower by the same factor
  const af = $("afloat"), abs = Math.max(1, Math.min(1.6, Math.min(W / 760, H / 520))), place = (left, width, bottom) => {
    af.style.transformOrigin = "left bottom"; af.style.transform = abs > 1.02 ? `scale(${abs.toFixed(3)})` : ""; af.style.right = "auto";
    af.style.left = left + "px"; af.style.width = (width / abs) + "px"; af.style.bottom = bottom + "px"; return af.getBoundingClientRect().height;
  };
  if (wide) {
    const side = Math.max(168, Math.floor(W * 0.25)); app.style.setProperty("--side", side + "px");
    const ah = place(side + 6, W - 2 * side - 12, 6);
    UI.ins = { l: side, r: side, t: 0, b: ah + 12 };
    // each open wing fills what its panel leaves (the wings are no longer sheets over the map in this layout)
    for (const sd of ["L", "R"]) {
      const w = $("wing" + sd), pn = $(sd === "L" ? "pnE" : "pnF"); let top = 0;
      for (const c of pn.children) if (!c.classList.contains("grow")) top = Math.max(top, c.offsetTop + c.offsetHeight);
      w.style.top = top + "px"; w.style.bottom = "0"; w.style.width = side + "px";
      if (H - top < 90) w.classList.remove("open");
    }
  }
  else {
    for (const sd of ["L", "R"]) { const w = $("wing" + sd); w.style.top = ""; w.style.bottom = ""; w.style.width = ""; } const fb = $("pnF").offsetHeight, ah = place(6, W - 12, fb + 6); UI.ins = { l: 0, r: 0, t: $("pnE").offsetHeight, b: fb + ah + 12 }; }
  const I = UI.ins, cw = W - I.l - I.r;
  const m = $("menu"), mb = document.querySelector('#pnE [data-act="menu"]'); if (m && mb) { const r = mb.getBoundingClientRect(); m.style.left = Math.max(6, r.left) + "px"; m.style.top = (r.bottom + 4) + "px"; }
  const t = $("toast"); t.style.left = (I.l + cw / 2) + "px"; t.style.top = (I.t + 8) + "px";
  const a = $("ask"); a.style.left = (I.l + 6) + "px"; a.style.top = (I.t + 44) + "px"; a.style.bottom = "auto"; a.style.maxWidth = Math.min(440, cw - 12) + "px";
  // the move confirmation sits just above the Commit button (Daniel, 2026-11-28: "The warning should also be just above the commit button")
  const cb = a.querySelector(".cfm") && document.querySelector('#app [data-act="commit"]');
  if (cb) { const ar = app.getBoundingClientRect(), r = cb.getBoundingClientRect(); a.style.top = "auto"; a.style.bottom = Math.max(6, ar.bottom - r.top + 6) + "px"; a.style.left = Math.max(6, Math.min(r.right - ar.left - Math.min(440, cw - 12), I.l + cw - Math.min(440, cw - 12) - 6)) + "px"; }
  const c = $("card"); c.style.left = (I.l + 8) + "px"; c.style.top = (I.t + 44) + "px";
  const sk = $("selcard"); sk.style.right = (I.r + 6) + "px"; sk.style.top = (I.t + 40) + "px";
  const z = $("topline"); z.style.left = (I.l + 6) + "px"; z.style.right = (I.r + 6) + "px"; z.style.top = (I.t + 6) + "px";
  document.querySelector(".edge.L").style.left = I.l + "px"; document.querySelector(".edge.R").style.right = I.r + "px";
  if (MV.setInsets(I) && S.board) refocus();
}
// the camera's last framing, done again when the clear area changes (a turn of the phone, a panel that grew)
function refocus() { if (S.lastFocus) MV.focusOn(S.lastFocus[0], S.lastFocus[1]); else MV.fit(); }
const COLX = { LA: -2, LT: -1, HD: 0, CT: 0, RT: 1, RA: 2, LL: -1, RL: 1 };
// every frame: the weapons (or physical attacks) at FIXED places round the middle of the clear area (Daniel, 2026-11-26: "Fixed placement on
// screen regardless of where the map is currently looking"), in the active unit's critical-table layout: LA, LT, head above / centre torso
// below, RT, RA; the legs under the side torsos. No location text on them: the place says it.
function placeOverlay() {
  const ring = $("ring"), W = ring.clientWidth, H = ring.clientHeight, I = UI.ins, cx = I.l + (W - I.l - I.r) / 2, cy = I.t + (H - I.t - I.b) / 2;
  const clampX = (x, w) => Math.max(I.l + 4, Math.min(W - I.r - w - 4, x)), clampY = (y, hh) => Math.max(I.t + 40, Math.min(H - I.b - hh - 4, y));
  // the weapon boxes grow with the screen (a phone is 1, a desktop window up to 1.7): size, spacing and text together
  const sc = wsScale(); ring.style.setProperty("--ws", sc.toFixed(2));
  const boxes = [...ring.querySelectorAll(".wb")], clearW = W - I.l - I.r;
  // columns and rows are never narrower or lower than the boxes themselves (the weapon layout was squished on a PC window, Daniel 2026-11-29), as far as five columns fit
  let bw = Math.max(0, ...boxes.map((b) => b.offsetWidth)), bh = Math.max(0, ...boxes.map((b) => b.offsetHeight));
  // boxes wider than a fifth of the clear area (long names at a big scale) are drawn smaller until five fit side by side
  if (bw + 8 > clearW / 5 && bw > 0) { const f = Math.max(0.7, (clearW / 5 - 8) / bw); ring.style.setProperty("--ws", (sc * f).toFixed(2)); bw = Math.max(0, ...boxes.map((b) => b.offsetWidth)); bh = Math.max(0, ...boxes.map((b) => b.offsetHeight)); }
  const CW = Math.min(Math.max(78 * sc, bw + 8), (clearW - 8) / 5), RH = Math.max(30 * sc, bh + 4);
  // THE CENTRE STAYS FREE for the target (Daniel, 2026-11-29: "Needs to have space for the target in the center"): the head row and the centre torso
  // row stand a gap away from the middle that grows with the boxes, so a placard and a hex fit between them
  const GAP = 18 + 34 * sc;
  const groups = {}; boxes.forEach((b) => { (groups[b.dataset.loc] = groups[b.dataset.loc] || []).push(b); });
  const count = (l) => (groups[l] || []).length;
  for (const [l, list] of Object.entries(groups)) list.forEach((b, j) => {
    const w = b.offsetWidth; let x, y;
    if (l === "HD") { x = cx; y = cy - GAP - (j + 1) * RH; }
    else if (l === "CT") { x = cx; y = cy + GAP + j * RH; }
    else if (l === "LL" || l === "RL") { x = cx + (l === "LL" ? -1 : 1) * CW; y = cy + Math.max(GAP + 12, count(l === "LL" ? "LT" : "RT") * RH / 2 + 8) + j * RH; }
    else { x = cx + (COLX[l] ?? 0) * CW; y = cy - (list.length * RH) / 2 + j * RH; }
    b.style.transform = `translate(${clampX(x - w / 2, w).toFixed(1)}px,${clampY(y, RH).toFixed(1)}px)`;
  });
  const cb = ring.querySelector(".ctxbox");
  if (cb) { const w = cb.offsetWidth;
    if (phaseKey() !== "move") { const nCT = count("CT"); cb.style.transform = `translate(${clampX(cx - w / 2, w).toFixed(1)}px,${clampY(cy + GAP + nCT * RH + 12, 34).toFixed(1)}px)`; }
    else if (UI.last && UI.last.kind === "unit" && unit(UI.last.id) && unit(UI.last.id).hex) { const [x, y] = at(unit(UI.last.id).hex); const r = svg.getBoundingClientRect(), vb = svg.viewBox.baseVal, sx = r.width / (vb.width || 1), px = (x - vb.x) * sx, py = (y - vb.y) * sx;
      cb.style.transform = `translate(${clampX(px - w / 2, w).toFixed(1)}px,${clampY(py + 36, 34).toFixed(1)}px)`; } }
}
// context actions ABOUT a unit live by that unit (Daniel, 2026-11-26): Aimed shot at an immobile target; Charge / Death from above in reach
function ctxHtml() {
  const b = [];
  if (S.fire && S.decl && S.fire.tcur != null) { const t = unit(S.fire.tcur);
    if (t && aimable(t)) { if (!UI.aimOpen) b.push(`<button data-act="ctx" data-do="aimed">Aimed shot</button>`); else for (const l of AIM_LOCS) if (t.locs && t.locs[l] && !t.locs[l][3]) b.push(`<button data-act="ctx" data-do="aimloc" data-loc="${esc(l)}" class="${S.aim && S.aim.loc === l ? "on" : ""}">${LOCAB[l]}</button>`); } }
  if (moving() && !standing() && UI.last && UI.last.kind === "unit" && S.mv && S.mv.attacks) { const id = UI.last.id, list = S.mv.attacks.filter((a) => a.target === id);
    if (list.some((a) => a.kind === "charge")) b.push(`<button data-act="ctx" data-do="charge" data-u="${id}" class="${S.attackSel && S.attackSel.kind === "charge" ? "on" : ""}">Charge</button>`);
    if (list.some((a) => a.kind === "dfa")) b.push(`<button data-act="ctx" data-do="dfa" data-u="${id}" class="${S.attackSel && S.attackSel.kind === "dfa" ? "on" : ""}">Death from above</button>`); }
  return b.length ? `<div class="ctxbox">${b.join("")}</div>` : "";
}
const AIM_LOCS = ["Head", "Center Torso", "Left Torso", "Right Torso", "Left Arm", "Right Arm", "Left Leg", "Right Leg"];
// an aimed shot needs an immobile target (Core p.70): shut down or its MechWarrior out; the engine says so in the preview (aimable)
const aimable = (t) => { const e = S.fire && S.fire.pvt.get(t.id); return !!(e && e.req && e.req.aimable); };

// ---- the attack boxes: weapons in the Weapon Attack Phase, physical attacks in the Physical Attack Phase
const LOC2 = { "Head": "HD", "Center Torso": "CT", "Left Torso": "LT", "Right Torso": "RT", "Left Arm": "LA", "Right Arm": "RA", "Left Leg": "LL", "Right Leg": "RL",
  "Front Left Leg": "LA", "Front Right Leg": "RA", "Rear Left Leg": "LL", "Rear Right Leg": "RL", "Center Leg": "CT" };
const locOf = (w) => LOC2[[].concat(w.loc || [])[0]] || "CT";
// a weapon's short name, five characters at most (Daniel, 2026-11-26: "a 5 letter cap works for now"): known names, else the initials and the number
const SHORT = { "machine gun": "MG", "flamer": "Flmr", "gauss rifle": "Gauss", "ppc": "PPC", "er ppc": "ERPPC", "tag": "TAG", "narc": "Narc", "anti-missile system": "AMS", "anti missile system": "AMS", "plasma rifle": "Plsma", "arrow iv": "ArwIV" };
// how much bigger than a phone the weapon boxes are drawn (1 to 1.7, by the clear area's short side); a bigger box has room for a longer name
const wsScale = () => { const r = $("ring"); return Math.max(1, Math.min(1.7, Math.min(r.clientWidth, r.clientHeight) / 430)); };
const LONGER = { medium: "Med", small: "Sm", large: "Lg", pulse: "Pls", heavy: "Hvy", light: "Lt", machine: "M.", "anti-missile": "AMS", system: "Sys" };
// the engine's weapon names run together ("ISERLargeLaser", "ISMediumPulseLaser (R)"): the IS / CL tech prefix goes and the words come apart again
// ("ER Large Laser"), so the short forms and the longer labels below work on words (the boxes overlapped on a PC window with the run-together names)
function plainName(n) {
  return String(n || "").replace(/\s*\((?:R|Rear|OS|I-OS)\)\s*/gi, "").replace(/^(IS|CL)(?=[A-Z0-9])/, "").replace(/([a-z])([A-Z0-9])/g, "$1 $2").replace(/([A-Z]{2,})([A-Z][a-z])/g, "$1 $2").replace(/^(IS|CL|Clan|Inner Sphere)\s+/i, "").trim();
}
function weaponLabel(n) {   // the box's text: the short form on a phone, the fuller name when the box has grown
  const ws = wsScale(); if (ws < 1.25) return shortName(n);
  const full = plainName(n).replace(/\b[A-Za-z-]+\b/g, (w) => LONGER[w.toLowerCase()] || w).trim();
  return full.slice(0, Math.round(7 + 4 * (ws - 1.25) / 0.45));
}
function shortName(n) {
  const s = plainName(n), k = s.toLowerCase();
  if (SHORT[k]) return SHORT[k];
  const num = (s.match(/(\d+)(?!.*\d)/) || [""])[0], words = s.replace(/[\/\-]/g, " ").replace(/\d+/g, " ").split(/\s+/).filter(Boolean);
  if (words.length === 1 && !num) return words[0].slice(0, 5);
  const ini = words.map((w) => (/^(ER|LB|AC|SRM|LRM|MRM|ATM|MML|UAC|RAC|LAC|HAG|MG|X)$/i.test(w) ? w.toUpperCase() : w[0].toUpperCase())).join("");
  return (ini + num).slice(0, 5);
}
// the weapon rows shown: the declaration's (the target in view); each weapon keeps ITS target (split fire)
function weaponState(w) {
  const F = S.fire, D = S.decl, t = F ? F.assign.get(w.id) : D && D.sel.has(w.id) ? D.req.target : undefined, cur = F ? F.tcur : D && D.req.target;
  if (t != null && t !== cur) return "else";
  if (t === cur && t != null) return "on";
  if (!w.in_range || w.jammed || w.tn == null) return "out";
  if (UI.twist != null && D && D.req.twists) { const tw = D.req.twists.find((x) => x.twist === UI.twist && !x.flip); if (tw && tw.out.includes(w.id)) return "out"; }   // it cannot bear with the torso twisted that way
  return "rdy";
}
// what a hit does to a hex (hex_attack.rs): shown on a weapon's box when the target is a hex
const HEX_EFFECT = { none: "no effect (the ground does not care)", fire: "heat toward a fire (4 in a phase lights woods, p.123)", minefield: "lays a minefield", "area effect": "area-effect damage", smoke: "smoke", inferno: "inferno fire" };
// the round the weapon will draw from, when it is not standard (a small tag on its box in the fire phase)
const binTag = (w) => { const sel = (w.bins || []).find((b) => b.selected) || (w.bins || [])[0]; return sel && sel.munition && sel.munition !== "standard" ? munName(sel.munition) : ""; };
function attackBoxes() {
  const k = phaseKey();
  if (k === "fire" && S.decl && !(S.fire && S.fire.tcur == null)) return S.decl.rows.map((w) => {
    const st = weaponState(w), band = String(w.range || "").toLowerCase(), tint = st === "rdy" || st === "on" ? (band.startsWith("med") ? " med" : band.startsWith("lon") ? " lng" : "") : "";
    const to = st === "else" ? tgtOf(S.fire.assign.get(w.id)) : null;
    return `<div class="wb ${st}${tint}${S.decl.focus === w.id ? " foc" : ""}" data-act="wb" data-w="${w.id}" data-loc="${locOf(w)}" title="${esc(w.name)}${w.rear ? " (rear)" : ""} &middot; ${esc(w.range || (w.why ? w.why : "out of range"))}${w.effect ? " &middot; at the hex: " + esc(HEX_EFFECT[w.effect] || w.effect) : ""}${binTag(w) ? " &middot; " + esc(binTag(w)) + " ammunition" : ""}">${esc(weaponLabel(w.name))}${w.rear ? '<span class="n2">r</span>' : ""}${binTag(w) ? `<span class="am">${esc(binTag(w))}</span>` : ""}${to ? `<span class="to">&rarr; ${esc(short(to))}</span>` : ""}<span class="tn" data-act="tn" data-w="${w.id}">${tnText(w.tn)}</span></div>`;
  });
  if (k === "phys") return physBoxesFor().map((b) => physBox(b.o, b.loc));
  return [];
}
function drawWings() {
  for (const s of ["L", "R"]) {
    const w = $("wing" + s), st = UI.wing[s], tab = (UI.wtab[phaseKey()] || UI.wtab.move)[s];
    w.classList.toggle("open", st > 0); w.classList.toggle("full", st === 2); document.querySelector(".edge." + s).hidden = st > 0;
    w.querySelector(".wh").innerHTML = TABS.map((t) => `<button data-act="wtab" data-side="${s}" data-tab="${t}" class="${t === tab ? "on" : ""}">${t}</button>`).join("");
    // the Unit and Weapons pages follow the unit you SELECT (Daniel, 2026-12-03: the weapons list stayed on one unit when he switched to another);
    // the other pages are about the unit the game is asking about
    if (st) w.querySelector(".wbody").innerHTML = pageHtml(tab, { uid: (tab === "Unit" || tab === "Weapons") && UI.view != null && unit(UI.view) ? UI.view : (activeUnit() || {}).id });
  }
}
// THE INSPECTOR'S FIVE TABS (Daniel, 2026-11-29, P18: "Too many tabs"): Context, Summary, Armor, Crits, Actions. The wings keep their quick pages (TABS);
// every older call that opens the inspector with one of those names lands on the matching new tab, and an Actions call shows the page it asked for first.
const INSP_TABS = ["Context", "Summary", "Armor", "Crits", "Actions"];
const INSP_OF = { Hex: "Context", Unit: "Summary", Target: "Summary", Heat: "Summary", Move: "Actions", Weapons: "Actions", "To-hit": "Actions", Attack: "Actions" };
function openInsp(tab, hex, uid, why) { const sub = INSP_OF[tab] ? tab : null; tab = INSP_OF[tab] || tab; UI.insp = { open: 1, tab, sub, hex: hex || null, uid: uid ?? null, why: why || "" }; if (!UI.wide) UI.wing = { L: 0, R: 0 }; UI.menu = false; chrome(); }
function drawInsp() {
  const I = UI.insp, box = $("insp"); box.classList.toggle("open", I.open > 0); box.classList.toggle("full", I.open === 2); $("icatch").classList.toggle("on", I.open === 1);
  if (!I.open) return;
  const a = activeUnit(), tid = S.fire ? S.fire.tcur : S.req && S.req.kind === "physical" ? physTarget() : null, T = unit(tid);
  box.querySelector(".t1").innerHTML = T && a && a.hex && T.hex ? `Target: ${esc(T.name)} ${esc(T.mech || "")} &middot; TN ${tnText(targetTn(T.id))} &middot; ${dist(a.hex, T.hex)} hex${dist(a.hex, T.hex) === 1 ? "" : "es"}` : UI.last ? lastText().replace(/<[^>]+>/g, "") : "Nothing selected";
  box.querySelector(".t2").textContent = `${I.tab}${I.hex ? " · hex " + I.hex : ""}${I.uid != null && unit(I.uid) ? " · " + unit(I.uid).name : ""}${I.why ? " · opened from " + I.why : ""}`;
  box.querySelector(".it").innerHTML = (I.tab === "Options" ? [...INSP_TABS, "Options"] : INSP_TABS).map((t) => `<button data-act="itab" data-tab="${t}" class="${t === I.tab ? "on" : ""}">${t}</button>`).join("");
  box.querySelector(".ib").innerHTML = inspHtml(I);
}
function drawMenu() {
  const m = $("menu"); m.hidden = !UI.menu; if (!UI.menu) return;
  const it = (label, act, extra, on) => `<div class="item ${on ? "on" : ""}" data-act="${act}" ${extra || ""}>${label}</div>`;
  m.innerHTML = `<div class="f">Weapons in the fire phase</div>${it("Around the target", "wl", 'data-v="ring"', UI.wl === "ring")}${it("List", "wl", 'data-v="list"', UI.wl === "list")}
    <div class="f">Look</div>${Object.entries(LOOKS).map(([k, n]) => it(n, "look", `data-v="${k}"`, O.look === k)).join("")}
    <div class="f">View</div>${it("Tabletop view (3D)", "view3d", "", MV.mode === "3d")}${it("Colour-blind mode", "cvd", "", O.cvd)}${it("Range bands for the weapon", "rings", "", O.rings)}${it("Hex numbers", "labels", "", O.labels)}${it("Attack lines (the latest turn)", "atk", "", O.atk)}
    ${ONL ? `<div class="f">Online</div>${it(ONL.peer.state === "open" ? "Connected to " + esc(ONL.peerName || "the other player") : "Connection lost", "online-info")}${ONL.peer.state === "open" ? "" : it("Reconnect", "online-reconnect")}${it("Download the online log", "online-log")}${it("Leave the online game", "online-leave")}` : ""}
    <div class="f">Game</div>${it("Report", "report")}${it("Reset controls (also: tap with two fingers)", "reset-controls")}${it("Save game to a file", "save-file")}${SAVE.parent ? it("Back to the earlier timeline", "back-parent") : ""}${SAVE.child ? it("On to the later timeline", "fwd-child") : ""}${it("Game options (also: long press Menu)", "options")}${it("Back to the Lab", "lab")}`;
}
function toast(msg) { const t = $("toast"); t.textContent = msg; t.hidden = false; clearTimeout(toast.t); toast.t = setTimeout(() => (t.hidden = true), msg.length > 60 ? 4200 : 2600); }

// ---- the pages (one set of tabs, shared by the wings and the inspector)
function armorBars(u) {
  const row = (lab, l, r, cf) => `<span>${lab}</span><i><b style="width:${Math.round(l * 100)}%;background:${cf(l)};margin-left:auto"></b></i><i><b style="width:${Math.round(r * 100)}%;background:${cf(r)}"></b></i>`;
  return `<div class="bars"><span></span><span class="msg">left side</span><span class="msg">right side</span>${row("Armor", sideFrac(u, "a", "Left"), sideFrac(u, "a", "Right"), (v) => (v > 0.5 ? "#6fbf86" : v > 0.25 ? "#dba94a" : "#e07468"))}${row("Structure", sideFrac(u, "s", "Left"), sideFrac(u, "s", "Right"), (v) => (v > 0.5 ? "#8fb2d4" : "#e07468"))}</div>`;
}
// the inspector's own pages, built from the wing pages above
function inspHtml(I) {
  const ctx = { uid: I.uid, hex: I.hex }, a = activeUnit(), u = (I.uid != null && unit(I.uid)) || a;
  if (I.tab === "Options") return pageHtml("Options", ctx);
  if (I.tab === "Context") {
    // the objects in the hex, each a button: choosing one makes it the subject of the other tabs (and the target, in the attack phases)
    const l = I.hex || (UI.last && UI.last.kind === "hex" ? UI.last.l : u && u.hex), here = l ? S.units.filter((x) => x.hex === l && !x.destroyed) : [];
    const pick = here.length ? `<h4>Pick an object</h4><div class="acts">${here.map((x) => `<button data-act="ictx" data-u="${x.id}" class="${u && u.id === x.id ? "on" : ""}">${esc(x.name)} ${esc(x.mech || "")}</button>`).join("")}</div>` : "";
    return pageHtml("Hex", ctx) + pick;
  }
  if (!u) return '<p class="msg">Nothing to show yet.</p>';
  const v = u, mine = v.team === S.myTeam;
  if (I.tab === "Summary") {
    return `${pageHtml("Unit", ctx).replace(/<h4>Armor and structure<\/h4>[\s\S]*?(?=<h4>Weapons<\/h4>)/, "").replace(/<h4>Critical slots<\/h4>[\s\S]*$/, "")}${pageHtml("Heat", ctx)}`;
  }
  if (I.tab === "Armor") return `<h4>Armor and structure</h4>${armorBars(v)}${armorTab(v)}`;
  if (I.tab === "Crits") return `<h4>Critical slots</h4>${critsHtml(v)}`;
  if (I.tab === "Actions") {
    // what can be done and what is known of this turn's actions: the page the caller asked for first, then the rest (no results of a fire, only the declaration)
    const order = [I.sub, "Move", "Weapons", "To-hit", "Attack"].filter((x, i, all) => x && all.indexOf(x) === i);
    const parts = order.map((n) => pageHtml(n, ctx)).filter((h) => h && !/^<p class="msg">(No |Not |Movement options|Nothing)/.test(h) && !/class="msg">(No weapon is being|No attack|No weapon is on)/.test(h));
    return parts.length ? parts.join("") : '<p class="msg">No action is open for this unit now.</p>';
  }
  return "";
}
function pageHtml(tab, ctx) {
  const a = activeUnit(), k = phaseKey(), u = (ctx.uid != null && unit(ctx.uid)) || a;
  if (!u && tab !== "Options" && tab !== "Hex") return '<p class="msg">Nothing to show yet.</p>';
  if (tab === "Hex") {
    const l = ctx.hex || (UI.last && UI.last.kind === "hex" ? UI.last.l : u && u.hex), h = l && S.board && S.board.hexes[l]; if (!h) return '<p class="msg">No hex.</p>';
    const here = S.units.filter((x) => x.hex === l && !x.destroyed), acts = [];
    if (S.fire) { here.filter((x) => S.req.enemies.some((e) => e.id === x.id)).forEach((x) => acts.push(`<button data-act="opt" data-k="tgtunit" data-u="${x.id}">Target ${esc(x.name)}</button>`));
      acts.push(`<button data-act="opt" data-k="tgthex" data-l="${l}">Target this hex</button>`); if (h.b) acts.push(`<button data-act="opt" data-k="tgthex" data-l="${l}">Target the building</button>`);
      // the spot toggle here too: the unit firing now spots (or stops spotting) a unit in this hex, or the hex
      const me = S.fire.unit;
      here.filter((x) => spotting(me, x.id) || spotCount(x.id)).forEach((x) => acts.push(`<button data-act="spot" data-t="${x.id}">${spotting(me, x.id) ? "Unspot" : "Spot"} ${esc(x.name)}</button>`));
      if (spotting(me, "hex:" + l) || spotCount("hex:" + l) !== 0) acts.push(`<button data-act="spot" data-t="hex:${l}">${spotting(me, "hex:" + l) ? "Unspot" : "Spot"} this hex</button>`); }
    if (moving() && !here.length && reachHas(l)) acts.push(`<button data-act="opt" data-k="moveto" data-l="${l}">Plan a move here</button>`);
    return `<h4>Hex ${l}</h4><div class="kv"><span>Level</span><span>${h.l || 0}</span><span>Terrain</span><span>${esc(terrainText(h))}</span>${a && a.hex ? `<span>Range</span><span>${dist(a.hex, l)} hex${dist(a.hex, l) === 1 ? "" : "es"} from ${esc(a.name)}</span>` : ""}</div>
      <h4>In this hex</h4>${here.length ? here.map((x) => `<div>${esc(x.name)} ${esc(x.mech || "")}${x.shutdown ? " (shut down)" : ""}${x.prone ? " (prone)" : ""}</div>`).join("") : '<p class="msg">Nothing.</p>'}
      ${acts.length ? `<h4>Special actions</h4><div class="acts">${acts.join("")}</div>` : ""}`;
  }
  if (tab === "Unit" || tab === "Target") {
    let v = u; if (tab === "Target") { v = unit(S.fire ? S.fire.tcur : S.req && S.req.kind === "physical" ? physTarget() : UI.last && UI.last.kind === "unit" ? UI.last.id : null); if (!v) return '<p class="msg">No target.</p>'; }
    const f = fracs(v), mine = v.team === S.myTeam;
    return `<h4>${esc(v.name)} ${esc(v.mech || "")}${mine ? "" : " (enemy)"}</h4><div class="kv"><span>Tons</span><span>${v.tons || "?"}</span><span>MP</span><span>walk ${v.walk} / run ${v.run}${v.jump ? " / jump " + v.jump : ""}</span><span>Heat</span><span>${v.heat}${v.sinks != null ? ` · Cooling ${v.sinks}` : ""}</span><span>Pilot</span><span>gunnery ${v.gunnery} / piloting ${v.piloting}${v.pilot_hits ? ` &middot; ${v.pilot_hits} hit${v.pilot_hits > 1 ? "s" : ""}` : ""}</span><span>State</span><span>${[v.destroyed ? "destroyed" : "", v.shutdown ? "shut down" : "", v.prone ? "prone" : "", v.moved ? "moved" : ""].filter(Boolean).join(", ") || "ready"} &middot; faces ${v.facing}</span><span>Armor</span><span>${Math.round(f.a * 100)}% &middot; structure ${Math.round(f.s * 100)}%</span></div>
      <h4>Armor and structure</h4>${armorBars(v)}${armorTab(v)}
      <h4>Weapons</h4>${weaponsTab(v)}
      ${tab === "Unit" ? `<h4>Equipment</h4>${equipBody(v)}` : ""}
      <h4>Critical slots</h4>${critsHtml(v)}`;
  }
  if (tab === "Move") {
    if (!u || u.team !== S.myTeam) return '<p class="msg">Movement options are for your units.</p>';
    if (!moving() || (S.mv && S.mv.unit !== u.id && !(standing() && S.req.unit === u.id))) return `<h4>${esc(u.name)}</h4><p class="msg">${moving() ? "Another unit is moving now." : "Not the Movement Phase."}</p>`;
    const v = S.mv, o = S.dest ? optNow() : null, os = S.dest ? destOpts() : [], modes = [...new Set(os.map((x) => x.mode))], acts = [];
    if (v && v.jump > 0 && !standing()) acts.push(`<button data-act="opt" data-k="jump" class="${jumpOn() ? "on" : ""}">Jump</button>`);
    for (const m of modes) acts.push(`<button data-act="opt" data-k="mode" data-m="${m}" class="${m === S.mode ? "on" : ""}">${m === "Stand Still" ? "Stand still" : m + " " + mvBudget(m)}</button>`);
    if (S.req.kind === "movement" && v && !v.entry && v.walk > 0 && !standing() && !jumpOn()) acts.push(`<button data-act="opt" data-k="back" class="${S.backOn ? "on" : ""}">Back up</button>`);
    if (dropOk(o)) acts.push(`<button data-act="opt" data-k="drop" class="${S.drop ? "on" : ""}">Go prone at the end (+1 MP)</button>`);
    if (standing()) { acts.push(`<button data-act="standup" class="${S.standOn ? "on" : ""}">Stand up (needs ${S.req.tn}+)</button>`); if (S.req.careful && S.req.careful.available) acts.push(`<button data-act="opt" data-k="careful">Careful stand (needs ${S.req.careful.tn}+, the whole move)</button>`); }
    if (S.req.kind === "movement" && !v.entry) acts.push(`<button data-act="opt" data-k="eject">Eject...</button>`);
    const hz = o ? hazardList(o) : [];
    return `<h4>${esc(u.name)} movement</h4><div class="acts">${acts.join("")}</div>
      ${o ? `<div class="kv" style="margin-top:8px"><span>Plan</span><span>${o.mode} to ${S.dest} facing ${S.facing}</span><span>Cost</span><span>${o.mp} MP (turns included), ${o.hexes} hex${o.hexes === 1 ? "" : "es"}</span><span>TMM</span><span>+${o.tmm}</span><span>Heat</span><span>${o.heat}</span></div>` : '<p class="note">Tap a lit hex for a waypoint: cyan = walk, yellow = run, red = jump, orange = MASC / supercharger.</p>'}
      ${S.way.length > 1 ? `<p class="note">Waypoints: ${S.way.map((h, i) => i + 1 + " " + h).join(" &rarr; ")}. The unit walks exactly this route.</p>` : ""}
      ${hz.length ? `<h4>Chances on this move</h4><ul>${hz.map((h) => `<li>${esc(h)}</li>`).join("")}</ul>` : ""}
      ${standing() ? `<p class="note">Standing up costs 2 MP and needs a Piloting roll of ${S.req.tn}+ (2D6); a failed roll is a fall, and you decide again from where the 'Mech lies.</p>` : ""}
      <p class="note">Lateral shift, hull down and climbing are offered here when the engine allows them for this unit.</p>`;
  }
  if (tab === "Weapons") {
    if (S.decl && u.id === activeUnit().id) return weaponModesHtml();
    return `<h4>${esc(u.name)} weapons</h4>${weaponsTab(u)}`;
  }
  if (tab === "To-hit") {
    const D = S.decl, w = D && D.rows.find((x) => x.id === (UI.focusW ?? D.focus));
    if (S.req && S.req.kind === "physical") return physTnHtml();
    if (!D || !w) return '<p class="msg">No weapon is being aimed now.</p>';
    return tnTableHtml(D.req, w);
  }
  if (tab === "Attack") {
    const sel = UI.atkSel;
    if (sel && sel.kind === "past") { const x = (S.atkList || [])[sel.i]; if (x) return `<h4>${esc(x.a)} &rarr; ${esc(x.t)}</h4><p class="msg">turn ${x.turn}, ${x.hits} of ${x.shots} hit</p><div class="cardrep">${reportHtml(x.lines)}</div>`; }
    if (sel && sel.kind === "mine") { const x = UI.mine[sel.i]; if (x) return `<h4>${esc(x.a)} &rarr; ${esc(x.t)} (committed)</h4><table><tr><th>Weapon</th><th>TN</th></tr>${x.w.map((y) => `<tr><td>${esc(y.n)}</td><td class="n">${tnText(y.tn)}</td></tr>`).join("")}</table>`; }
    if (S.fire && S.decl) { const T = fireTotals(), F = S.fire;
      if (!T.n) return '<p class="msg">No weapon is on yet.</p>';
      return [...T.per].map(([t, v]) => { const req = (F.pvt.get(t) || {}).req || { weapons: [] }; return `<h4>${esc((unit(t) || {}).name || t)} &middot; range ${req.distance ?? "?"}${t === primaryOf() ? " &middot; primary" : " &middot; secondary (+1)"}</h4><table><tr><th>Weapon</th><th>TN</th><th>Heat</th></tr>${[...F.assign].filter(([, x]) => x === t).map(([wid]) => { const w = req.weapons.find((x) => x.id === wid) || {}; return `<tr><td>${esc(w.name || wid)}</td><td class="n">${tnText(w.tn)}</td><td class="n">${w.heat ?? ""}</td></tr>`; }).join("")}</table><p class="note">about ${v.ev.toFixed(1)} damage</p>`; }).join("");
    }
    if (S.req && S.req.kind === "physical") { const on = physOn(); return on.length ? `<table><tr><th>Attack</th><th>Target</th><th>TN</th><th>Damage</th></tr>${on.map((o) => `<tr><td>${esc(o.name)}</td><td>${esc((unit(o.target) || {}).name || "")}</td><td class="n">${tnText(o.tn)}</td><td class="n">${o.damage}</td></tr>`).join("")}</table>` : '<p class="msg">No attack is on yet.</p>'; }
    return '<p class="msg">No attack.</p>';
  }
  if (tab === "Heat") {
    const e = eq(u), mine = u.team === S.myTeam, h = phaseKey() === "fire" && u.id === (a || {}).id ? fireHeatParts() : phaseKey() === "move" && u.id === (a || {}).id ? moveHeatParts() : { cur: u.heat, diss: u.sinks ?? 0, end: Math.max(0, u.heat - (u.sinks ?? 0)) };
    return `<h4>${esc(u.name)} heat</h4><div class="kv"><span>Now</span><span>${h.cur}</span><span>Dissipation</span><span>${h.diss}</span><span>End of this turn</span><span>${h.end}${S.req && S.req.kind === "end_phase" ? ` (now ${S.req.heat.now}, movement ${S.req.heat.movement}, weapons ${S.req.heat.weapons}, sinks ${S.req.heat.sinks})` : ""}</span></div>
      <p class="note">The heat scale (Core p.103): 5 &minus;1 MP, 8 +1 to hit, 14 a shutdown roll, 19 an ammunition roll, 30 shut down.</p>
      ${mine ? `<h4>Heat limit for Fire!</h4><div class="acts"><button data-act="opt" data-k="lim" data-d="-1">&minus;</button><b style="align-self:center">${heatLimit(u)}</b><button data-act="opt" data-k="lim" data-d="1">+</button></div><p class="note">Fire! shows &#9888; when the plan ends the turn above this heat.</p>` : ""}
      ${mine && e.coolant && e.coolant.pods ? `<h4>Coolant pods (${e.coolant.pods})</h4><div class="acts">${["auto", "hold", "now"].map((m) => `<button class="${e.coolant.mode === m ? "on" : ""}" data-act="sw-cool" data-u="${u.id}" data-v="${m}">${m === "auto" ? "Automatic" : m === "hold" ? "Hold" : "Use one this turn"}</button>`).join("")}</div>` : ""}
      ${mine && e.radical && e.radical.has ? `<h4>Radical heat sinks</h4><div class="acts"><button data-act="sw-rad" data-u="${u.id}" data-v="${e.radical.on ? 0 : 1}" class="${e.radical.on ? "on" : ""}">${e.radical.on ? "On" : "Off"}</button></div>` : ""}`;
  }
  if (tab === "Options") {
    const b = (act, v, l, on) => `<button data-act="${act}" ${v != null ? `data-v="${v}"` : ""} class="${on ? "on" : ""}">${l}</button>`;
    return `<h4>Weapons in the fire phase</h4><div class="acts">${b("wl", "ring", "Around the target", UI.wl === "ring")}${b("wl", "list", "List", UI.wl === "list")}</div>
      <h4>Look</h4><div class="acts">${Object.entries(LOOKS).map(([k2, n]) => b("look", k2, n, O.look === k2)).join("")}</div>
      <h4>View</h4><div class="acts">${b("view3d", null, "Tabletop view (3D)", MV.mode === "3d")}${b("cvd", null, "Colour-blind mode", O.cvd)}${b("rings", null, "Range bands", O.rings)}${b("labels", null, "Hex numbers", O.labels)}${b("atk", null, "Attack lines", O.atk)}${b("dice", null, "Dice details in the report", O.dice)}</div>
      <h4>Tabletop looks</h4><div class="acts">${["relief", "glass", "trees", "skin"].map((k2) => `<button data-act="t3" data-k="${k2}">${{ relief: "Height of a level", glass: "Glass of raised tiles", trees: "Trees", skin: "Table" }[k2]}: ${t3name(k2)}</button>`).join("")}${b("t3", null, "Bevel toward lower hexes", t3get().bevel).replace('data-act="t3"', 'data-act="t3" data-k="bevel"')}</div>
      <h4>Game</h4><div class="acts">${b("report", null, "Report", false)}${b("lab", null, "Back to the Lab", false)}</div>`;
  }
  return "";
}
function reachHas(l) { if (!S.mv) return false; const idx = usesWay() ? S.wrIdx : (S.reachIdx = S.reachIdx || reachIndex(S.mv)); return !!(idx && idx[l]); }
function critsHtml(u) {
  const names = S.critNames[u.id] || {}, alive = u.crit_alive || {};
  return Object.keys(names).map((loc) => `<div><b>${LOCAB[loc] || loc}</b></div><div class="crit">${names[loc].map((n, i) => `<span class="${alive[loc] && alive[loc][i] === false ? "x" : ""}">${esc(n)}</span>`).join("")}</div>`).join("") || '<p class="msg">Not known.</p>';
}
// the weapon modes, rates, ammunition feeds and capacitors of the active unit's weapons (long press a weapon box: Section 14, I4)
function weaponModesHtml() {
  const D = S.decl, rows = D.rows, f = UI.focusW ?? D.focus;
  const aimW = rows.find((w) => isDistant(w) && (S.fire ? S.fire.assign.has(w.id) : D.sel.has(w.id)));
  return `<h4>${esc(D.req.name)}: weapons</h4><table><tr><th>Weapon</th><th>Loc</th><th>Mode</th><th>Ammo</th></tr>${rows.map((w) => `<tr${w.id === f ? ' style="background:color-mix(in srgb,var(--link) 18%,transparent)"' : ""}><td>${esc(w.name)}${w.rear ? " (r)" : ""}${w.jammed ? " <b class=\"err\">JAMMED</b>" : ""}</td><td>${esc(locOf(w))}</td>
    <td>${(w.modes || []).length > 1 ? `<button class="sm" data-act="mode-w" data-w="${w.id}">${esc(w.mode || "mode")}</button>` : esc(w.mode || "—")}${(w.rates || []).length > 1 ? ` <button class="sm" data-act="rate-w" data-w="${w.id}">x${w.shots}</button>` : ""}${w.chargeable ? ` <button class="sm ${D.charge.has(w.name) ? "on" : ""}" data-act="charge-w" data-w="${w.id}">&#9889; charge</button>` : ""}</td>
    <td>${(w.bins || []).length ? w.bins.map((b) => `<button class="sm ${b.selected ? "on" : ""}" data-act="bin-pick" data-w="${w.id}" data-b="${b.id}">${esc(LOCAB[b.loc] || b.loc || "?")} ${esc(b.name)} ${b.shots ?? "?"}${b.selected ? " &middot; feeds first" : ""}</button>`).join(" ") + ` <button class="sm" data-act="bin-pick" data-w="${w.id}" data-b="">Automatic</button>` : "—"}</td></tr>`).join("")}</table>
    ${aimW ? `<p class="note warnt">${esc(aimW.name)} is a distant shot: it lands next turn. Aim: <b>${D.aim[aimW.id] || D.req.target_hex}</b> <button class="sm ${D.aimFor ? "on" : ""}" data-act="aim-w" data-id="${aimW.id}">${D.aimFor ? "tap a hex on the map" : "Change the aim hex"}</button></p>` : ""}
    <div class="acts"><button data-act="strike">${STRIKE_LABEL[D.strike % 3]}</button></div>`;
}
// the number to hit, line by line (long press a to-hit number: Section 14, I4): the engine's own list
function tnTableHtml(req, w) {
  const b = req.breakdown, sgn = (n) => (n > 0 ? "+" : "") + n, line = (label, v) => (v || v === 0 ? `<tr><td>${label}</td><td class="n">${sgn(v)}</td></tr>` : "");
  const band = String(w.range || "").toLowerCase().replace(/[^a-z]/g, ""), bandKey = Object.keys(RANGE_MOD).find((k) => band.startsWith(k.slice(0, 3)));
  const bandMod = bandKey != null ? RANGE_MOD[bandKey] : 0, adj = w.adj || 0, rest = adj - bandMod;
  const mode = b.attacker_mode || "", moved = { "Stand Still": "stood still", Walk: "walked", Run: "ran", Jump: "jumped" }[mode] || mode.toLowerCase();
  const rows = [`<tr><td>${esc(req.name)}'s gunnery</td><td class="n">${b.gunnery}</td></tr>`, line(`${esc(req.name)} ${esc(moved)}`, b.attacker_movement), line(`${esc(req.target_name)}'s movement (TMM)`, b.target_movement),
    line("terrain between, and in the target's hex", b.line_of_sight), line("partial cover", b.cover), line("heat", b.heat), line("target prone", b.target_prone), line("stealth", b.stealth),
    line(`other${b.note ? " (" + esc(b.note) + ")" : b.secondary ? " (secondary target)" : ""}`, b.other),
    line(`${bandKey || w.range || "range"} range`, bandKey != null ? bandMod : null), line(`${esc(w.name)}'s own modifiers (ammunition, mode, minimum range...)`, bandKey != null ? rest : adj)].filter(Boolean).join("");
  return `<h4>${esc(w.name)} &rarr; ${esc(req.target_name)} &middot; range ${req.distance}</h4><table class="tnt">${rows}<tr class="tot"><td>To hit</td><td class="n">${w.tn != null ? `${w.tn}+ (${Math.round((oddsOf(w.tn) || 0) * 100)}%)` : "no shot"}</td></tr></table>`;
}

// ---- PHYSICAL ATTACKS work the same way as weapons (Daniel, 2026-11-26; Section 14, J): punches in each arm section, push in BOTH arm sections,
// a kick in each leg place. The engine lists every attack the active unit could make on each adjacent enemy (`attacks`: kind, name, limbs,
// target, to-hit, damage) and the ones it cannot make with the reason (`blocked`: Core pp.77, 81-83). One TYPE a turn (p.77); selecting one
// punch activates both arms; a punch may go at a SECONDARY target (turn it off, pick the other target, turn it on again; p.82 lets each arm
// punch a target in its own side arc).
const PH_LOCS = { "Left Arm": "LA", "Right Arm": "RA", "Left Leg": "LL", "Right Leg": "RL", "Front Left Leg": "LA", "Front Right Leg": "RA", "Rear Left Leg": "LL", "Rear Right Leg": "RL" };
const PH_SHORT = { punch: "Punch", kick: "Kick", push: "Push", club: "Club", claw: "Claw" };
function physOpts() {
  const r = S.req; if (!r || r.kind !== "physical") return [];
  if (S.phys && S.phys.seq === S.seq) return S.phys.list;
  let list = [];
  if (r.attacks) list = r.attacks.map((a) => ({ ...a, key: `${a.kind}|${a.name}|${a.target}` }));
  else for (const k of r.kinds || []) for (const o of k.options) { const m = /\(([^)]+)\)/.exec(o.name); list.push({ kind: k.kind, name: o.name, limb: m ? [m[1]] : k.kind === "push" ? ["Left Arm", "Right Arm"] : [], target: r.target, tn: o.tn, damage: o.damage, heat: o.heat, key: `${k.kind}|${o.name}|${r.target}` }); }
  for (const b of r.blocked || []) list.push({ ...b, blocked: true, key: `${b.kind}|${b.name}|${b.target}|x` });
  S.phys = { seq: S.seq, list, on: new Set(), target: r.target };
  return list;
}
const physTarget = () => (S.phys && S.phys.seq === S.seq ? S.phys.target : S.req && S.req.target);
const physOn = () => { physOpts(); return S.phys ? S.phys.list.filter((o) => S.phys.on.has(o.key)) : []; };
const limbsOf = (o) => (o.limb && o.limb.length ? o.limb : ["Center Torso"]);
// the boxes: each attack at the place of each limb it uses (a push: both arm sections); for the target in view, plus any that is on elsewhere
function physBoxesFor() {
  const t = physTarget(), out = [];
  for (const o of physOpts()) { const on = S.phys.on.has(o.key); if (o.target !== t && !on) continue; for (const l of limbsOf(o)) out.push({ o, loc: PH_LOCS[l] || "CT" }); }
  // an attack on at another target takes its limb's place: the same limb's attack at this target steps aside
  const busy = new Set(out.filter((b) => b.o.target !== t).map((b) => b.loc + b.o.kind));
  return out.filter((b) => b.o.target !== t || !busy.has(b.loc + b.o.kind));
}
function physBox(o, loc) {
  const on = S.phys.on.has(o.key), t = physTarget(), away = on && o.target !== t, anyOn = physOn();
  let st = o.blocked ? "blk" : away ? "else" : on ? "on" : anyOn.some((x) => x.kind !== o.kind || o.kind === "kick") ? "gry" : "rdy";
  return `<div class="wb ${st}" data-act="pb" data-key="${esc(o.key)}" data-loc="${loc}" title="${esc(o.name)}${o.blocked ? ": " + esc(o.why) : ` · ${o.damage} damage`}">${esc(PH_SHORT[o.kind] || shortName(o.name))}${away ? `<span class="to">&rarr; ${esc(short(unit(o.target) || {}))}</span>` : ""}<span class="tn" data-act="ptn" data-key="${esc(o.key)}">${o.blocked ? "×" : tnText(o.tn)}</span></div>`;
}
function togglePhys(key) {
  physOpts(); const P = S.phys, o = P.list.find((x) => x.key === key); if (!o) return;
  if (o.blocked) { toast(`${PH_SHORT[o.kind] || o.name}: ${o.why}`); return; }
  if (P.on.has(key)) { if (o.kind === "push") P.list.filter((x) => x.kind === "push").forEach((x) => P.on.delete(x.key)); else P.on.delete(key); return; }
  // one TYPE a turn (Core p.77): another type clears the rest; a kick is one leg
  for (const k of [...P.on]) { const x = P.list.find((y) => y.key === k); if (!x || x.kind !== o.kind || o.kind === "kick" || o.kind === "push") P.on.delete(k); }
  // one attack per limb: this limb's attack at another target goes
  for (const k of [...P.on]) { const x = P.list.find((y) => y.key === k); if (x && limbsOf(x).some((l) => limbsOf(o).includes(l))) P.on.delete(k); }
  P.on.add(key);
  // selecting one punch activates both (Daniel, 2026-11-26), unless the other arm is busy elsewhere, blocked or cannot reach
  if (o.kind === "punch") { const other = P.list.find((x) => x.kind === "punch" && x.target === o.target && !x.blocked && x.key !== key && !limbsOf(x).some((l) => limbsOf(o).includes(l)));
    if (other && ![...P.on].some((k) => { const x = P.list.find((y) => y.key === k); return x && limbsOf(x).some((l) => limbsOf(other).includes(l)); })) P.on.add(other.key); }
  const tu = unit(o.target); if (tu && tu.hex) MV.centreOn(tu.hex);
}
function physSetTarget(id) { physOpts(); if (!S.phys || !physOpts().some((o) => o.target === id)) return false; S.phys.target = id; UI.last = { kind: "unit", id }; const tu = unit(id), me = activeUnit(); if (tu && me && tu.hex && me.hex) look([me.hex, tu.hex], 3); return true; }
function physTnHtml() {
  const on = physOn(), list = on.length ? on : physOpts().filter((o) => o.target === physTarget());
  return `<h4>${esc((activeUnit() || {}).name || "")}: physical attacks</h4><table><tr><th>Attack</th><th>Target</th><th>TN</th><th>Damage</th></tr>${list.map((o) => `<tr><td>${esc(o.name)}</td><td>${esc((unit(o.target) || {}).name || "")}</td><td class="n">${o.blocked ? "—" : tnText(o.tn)}</td><td class="n">${o.blocked ? esc(o.why) : o.damage}</td></tr>`).join("")}</table><p class="note">Base to-hit ${S.req.base_tn} (Piloting, movement, the target's movement, terrain); each attack adds its own modifier (Core pp.81-83).</p>`;
}
function physCommit() {
  const on = physOn(), r = S.req;
  if (!on.length) { send({ kind: null }); return; }
  if (r.attacks) { send({ attacks: on.map((o) => ({ kind: o.kind, name: o.name, target: o.target })) }); return; }
  send({ kind: on[0].kind });
}

// ---------------------------------------------------------------- drawing for the question
function redraw() {
  if (!gDyn) return;
  // REC layer: at a past step the board is drawn from the replay's state for this one draw (tt_layer.js); with REC closed this does nothing
  const back = typeof TT !== "undefined" ? TT.enter() : null;
  try {
    syncTabletop();
    drawMap();
    chrome();
  } finally { if (back) back(); }
}
// 3D only. Hex numbers: small on the tile, only where the hex is big enough to read and on the screen (a 4x4 splice has over a thousand).
// 3D only: the tabletop lays a flat mine mark on each minefield; this adds the white damage box beside it (5 a cluster, Core p.156) when the hex is big on
// the screen, and a small red hazard triangle when it is far away (the flat map does the same in mapview.js)
function drawMineTags(layer) {
  for (const [h, n] of (S.effects && S.effects.mines) || []) {
    const s = sc(h), [x, y] = at(h, 0); if (x < -40 || y < -40 || x > svg.viewBox.baseVal.width + 40 || y > svg.viewBox.baseVal.height + 40 || x === undefined) continue;
    const g = el("g", { "pointer-events": "none" }, layer);
    if (s >= MINE_TAG_SCALE) {
      const dmg = String(n * 5), fs = 11 * Math.min(1.6, s), bw = fs * 0.62 * dmg.length + fs * 0.9, bh = fs * 1.35, [bx, by] = P(h, 0.55, 0.5);
      el("rect", { x: bx - bw / 2, y: by - bh / 2, width: bw, height: bh, rx: fs * 0.25, fill: "#fff", stroke: "#15171b", "stroke-width": 1.2 }, g);
      const t = el("text", { x: bx, y: by + fs * 0.36, "text-anchor": "middle", "font-size": fs, "font-weight": 800, fill: "#15171b", "font-family": "ui-monospace,monospace" }, g); t.textContent = dmg;
    } else {
      const z = Math.max(3.5, 7.5 * s), [tx, ty] = at(h, 0);   // a sign standing in the hex, not the hex itself: small
      el("path", { d: `M${tx},${ty - z} L${tx + z * 0.95},${ty + z * 0.7} L${tx - z * 0.95},${ty + z * 0.7} Z`, fill: "#ff3b30", stroke: "#fff", "stroke-width": 1.6, "stroke-linejoin": "round" }, g);
      el("rect", { x: tx - 1, y: ty - z * 0.45, width: 2, height: z * 0.7, fill: "#fff" }, g); el("circle", { cx: tx, cy: ty + z * 0.42, r: 1.2, fill: "#fff" }, g);
    }
  }
}
const MINE_TAG_SCALE = 0.75;   // hex size on the screen (sc) from which a minefield shows its damage box
function drawHexNumbers(layer) {
  if (!O.labels || !S.board) return;
  const vb = svg.viewBox.baseVal, W = vb.width, H = vb.height;
  for (const label of Object.keys(S.board.hexes)) {
    const s = sc(label); if (s < 0.75) return;
    const [x, y] = P(label, 0, -0.62); if (x < -20 || y < -20 || x > W + 20 || y > H + 20) continue;
    const t = el("text", { x, y, "text-anchor": "middle", "font-size": 8 * s, fill: "#000", "fill-opacity": ".55", "font-family": "ui-monospace,monospace", "pointer-events": "none" }, layer); t.textContent = label;
  }
}
// 3D only. DROP-LINES: a thin line from a unit's base down to the table under a raised hex, so its place on the ground stays clear when the tiles
// in front are glass (Daniel: "light outlines to keep track of surface to ground tethering").
function drawDropLines(layer) {
  for (const u of S.units) {
    if (!u.hex || u.destroyed || !MV.raised(u.hex)) continue;
    const [x1, y1] = at(u.hex, MV.unitHeight()), [x2, y2] = at(u.hex, -MV.dropDepth(u.hex));
    el("line", { x1, y1, x2, y2, stroke: teamColour(u), "stroke-width": 1.2, "stroke-opacity": ".55", "stroke-dasharray": "3 3", "pointer-events": "none" }, layer);
  }
}
// what the 3D tabletop shows besides the board: the unit pieces (hex bases with their pictures), the woods they stand in, and the points the
// cut-away keeps in view (the units and the route being planned). Harmless in the flat view (mapview.js keeps it for when the 3D view opens).
function syncTabletop() {
  const live = S.units.filter((u) => u.hex && !u.destroyed);
  const gs = ghostSpot();
  MV.setUnits(live.map((u) => ({ id: u.id, hex: u.hex, facing: u.facing, tons: u.tons, colour: teamColour(u), mech: u.mech, prone: !!u.prone, sel: S.sel === u.id }))
    .concat(gs ? [{ id: "ghost", hex: gs.hex, facing: gs.facing, tons: gs.u.tons, colour: teamColour(gs.u), mech: gs.u.mech, ghost: true }] : []));
  MV.setOccupied(live.map((u) => u.hex));
  const f = live.map((u) => ({ label: u.hex, up: 24 })); if (S.path) for (const st of S.path) f.push({ label: st.hex, up: 12 }); if (S.dest) f.push({ label: S.dest, up: 12 });
  MV.setFocus(f);
}
// the marks over the map; in the 3D tabletop they are projected, so a camera move draws them again (a frame at most)
let camQueued = false;
function onCamera() { if (camQueued || !gDyn) return; camQueued = true; requestAnimationFrame(() => { camQueued = false; if (MV.is3d()) drawMap(); }); }
function drawMap() {
  gDyn.innerHTML = ""; gTop.innerHTML = "";
  const r = S.req;
  if (MV.is3d()) { drawHexNumbers(gDyn); drawDropLines(gDyn); drawMineTags(gDyn); }
  if (r && (r.kind === "declaration" || r.kind === "target")) { drawRings(gDyn); drawArcLines(gDyn); }
  if (moving()) drawReach(gDyn);
  if (r && r.kind === "deploy") drawDeploy(gDyn);
  if (r && r.kind === "target") drawTargets(gDyn);
  if (r && r.kind === "tag") drawPickTargets(gDyn);
  if (r && (r.kind === "target" || r.kind === "declaration")) drawSpots(gDyn);
  drawAttackLines(gDyn);
  drawUnits(gDyn);
  if (r && (r.kind === "declaration" || r.kind === "target")) drawTwistArrows(gTop);
  if (moving()) { drawGhost(gDyn); drawDestHex(gDyn); drawPath(gDyn); drawWayMarks(gDyn); drawAttackStops(gDyn); if (!standing() || S.standOn) drawTurnArrows(gTop); }
  if (r && r.kind === "deploy") { drawDeployMarker(gDyn, false); drawDeployMarker(gTop, true); }
  if (r && r.kind === "stand_up" && S.prone && !S.standOn) drawProneArrows(gTop);
  if (UI.mine.length) drawMyAttacks(gDyn);
  if (r && r.kind === "physical") drawPhysTargets(gDyn);
  if (r && r.kind === "declaration") { drawAim(gDyn); drawShotLine(gTop, r.unit, r.target, r.distance); }
  if (r && r.kind === "target" && S.fire && S.fire.tcur != null) { const me = unit(r.unit), th = hexOfKey(S.fire.tcur); drawAim(gDyn); drawShotLine(gTop, r.unit, S.fire.tcur, th ? (me && me.hex ? dist(me.hex, th) : null) : (r.enemies.find((e) => e.id === S.fire.tcur) || {}).distance); }
  if (typeof TT !== "undefined") TT.draw(gDyn, gTop);   // REC layer: the mover's path and the attack arrows of the step being looked at
  if (r && r.kind === "physical" && physTarget() != null) { const t = unit(physTarget()), me = unit(r.unit); if (t && me && t.hex && me.hex) drawShotLine(gTop, r.unit, t.id, dist(me.hex, t.hex)); }
}
function setPhase(t) { S.phaseText = t; $("phase").innerHTML = esc(t); }
// WHOSE TURN (Section 24 item 4, Daniel: "Who won initiative, how many units need to be activated, and where we're at in whose turn to activate
// should probably be displayed in the Title bar"): who has the Initiative this turn and, while moving, each side's units still to move
function turnStatus() {
  const il = S.log.slice().reverse().find((l) => /^\s*Initiative/.test(l)) || "";
  const loser = (/Initiative: (.+?) lost the roll/.exec(il) || [])[1];
  const teams = [...new Set(S.units.map((u) => u.team))];
  const winner = loser && teams.length === 2 ? teams.find((t) => t !== loser) : null;
  let txt = winner ? ` · ${winner === S.myTeam ? "you have" : winner + " has"} the initiative` : "";
  if (inMovement()) {
    const left = teams.map((t) => [t, S.units.filter((u) => u.team === t && u.hex && !u.destroyed && !u.shutdown && !u.moved).length]);
    txt += " · to move: " + left.map(([t, n]) => `${t === S.myTeam ? "you" : t} ${n}`).join(", ");
  }
  return txt;
}
// THE QUESTION BOX: a question that needs words and has no place on the map or the action buttons (MASC, jump boosters, spotting, TAG, the End
// Phase switches, deployment, the end of the battle) at the top of the clear area; "sheet" is the old name, kept for the handlers
function ask(html) { $("ask").innerHTML = html; }
const sheet = ask;
async function send(answer) {
  if (SAVE.candidate && typeof TT !== "undefined") TT.commitCandidate();   // holding Meddle: the new timeline is written now
  const seq = S.seq; if (S.req && S.req.unit != null && phaseKey() !== "move") UI.done.add(S.req.unit);
  S.req = null; S.decl = null; S.pv = null; S.fire = null; S.phys = null; ask(""); redraw();
  const r = await api("play_answer", { seq, answer });
  if (r.error) toast(r.error); else saveSoon();
  loop();
}
async function loop() {
  while (!S.over) {
    let p; try { p = await api("play_poll", { wait_ms: 20000 }); } catch (e) { setPhase("connection lost"); await new Promise((r) => setTimeout(r, 1500)); continue; }
    if (p.error) { setPhase("error"); ask(`<div class="err">${esc(p.error)}</div>`); return; }
    if (p.state === "waiting") continue;
    if (p.state === "failed") { setPhase("the engine stopped"); ask(`<div class="err">The engine stopped: ${esc(p.error)}</div>`); S.over = true; return; }
    if (p.state === "done") { finish(p.end); return; }
    if (p.seq === S.seq && S.req) { await new Promise((r) => setTimeout(r, 300)); continue; }
    S.seq = p.seq; take(p.request); return;
  }
}
// ARE THE TWO BATTLES THE SAME? Each machine sends a fingerprint of every question it is asked (its kind, unit and every unit's state); the other
// compares it with its own for the same question number. A difference is shown at once, with what each side saw, instead of both sides waiting for
// each other forever.
const FP = { mine: new Map(), theirs: new Map() };
const hash32 = (str) => { let h = 5381; for (let i = 0; i < str.length; i++) h = (((h << 5) + h) + str.charCodeAt(i)) | 0; return h >>> 0; };
// The question number the two machines compare is the GAME's own count: a page that came back (resumed from its save) numbers its questions from 1
// again, so the number of questions already answered before it came back is added (S.seqBase, set by startOnline)
const gseq = () => S.seq + (S.seqBase || 0);
function syncCheck(r) {
  // the first question a page that came back is asked is built from the replayed save, and carries more of the state than the same question did live: it is
  // not compared (the next one is; the online return check shows both battles still end the same)
  if (S.fpSkipFirst) { S.fpSkipFirst = false; return; }
  const mine = { seq: gseq(), fp: hash32(JSON.stringify([r.kind, r.unit, r.candidates, r.units])), kind: r.kind, unit: r.unit === undefined ? null : r.unit, log: (r.log || []).length };
  FP.mine.set(gseq(), mine);
  ONL.peer.send({ t: "fp", ...mine });
  fpCompare(gseq());
}
function fpCompare(seq) {
  const a = FP.mine.get(seq), b = FP.theirs.get(seq);
  if (!a || !b || a.fp === b.fp) return;
  window.__desync = { seq, mine: a, theirs: b };
  console.error("OUT OF STEP", window.__desync);
  setPhase(`OUT OF STEP at question ${seq}`);
  ask(`<h3>The two games have drifted apart</h3><div class="msg">At question ${seq} this machine was asked <b>${esc(a.kind)}</b> (unit ${a.unit}); the other machine was asked <b>${esc(b.kind)}</b> (unit ${b.unit}). Use Menu, Save game to a file, and send the file with a note of what you did just before.</div>`);
}
// the team a question is about: its unit's, or (the move order) its first candidate's
function reqTeam(r) { const id = r.unit != null ? r.unit : (r.candidates || [])[0]; const u = (r.units || []).find((x) => x.id === id); return u ? u.team : null; }
// the online record as a file, for a bug report: what this machine sent, received and was asked, in order, with the clock
function onlineLogDownload() {
  const P = ONL.peer, d = { combatlab_online_log: 1, saved: new Date().toISOString(), role: ONL.role || null, me: S.myTeam, peer: ONL.peerName || null, state: P.state, seq: S.seq, sent: P.outbox.length, got: P.gotGame, queued: P.gameQ.length, desync: window.__desync || null, log: P.log };
  const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([JSON.stringify(d)], { type: "application/json" }));
  a.download = `online_log_${(S.myTeam || "me").replace(/[^A-Za-z0-9_.-]+/g, "_")}.json`; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 4000);
}
// the other player's question: nothing to answer here. Their queries are run (to keep the battle the same) and their answer is given to the engine.
async function remoteWait(r) {
  const seq = S.seq, who = (unit(r.unit ?? (r.candidates || [])[0]) || {}).team || "the other player";
  ask(`<div class="msg">Waiting for <b>${esc(who)}</b>...</div>`); setPhase(S.phaseText + ` · waiting for ${who}`);
  const nag = setInterval(() => { if (ONL.peer.state === "open") ONL.peer.resync(); }, 4000);   // a lost event is asked for again every 4 s (online.js `resync`)
  try { await remoteLoop(seq); } finally { clearInterval(nag); }
  if (!S.over) loop();
}
async function remoteLoop(seq) {
  for (;;) {
    const ev = await ONL.peer.nextGame();
    ONL.peer.note("apply", { seq, ev: ev.q !== undefined ? { q: ev.q } : { a: ev.a } });
    if (S.over) return;
    REMOTE_APPLY = true;
    try {
      if (ev.q !== undefined) { await api("play_query", { query: ev.q }); S.recvApplied = (S.recvApplied || 0) + 1; continue; }
      if (ev.a !== undefined) { if (SAVE.setup) SAVE.events.push({ answer: ev.a }); S.req = null; await api("play_answer", { seq, answer: ev.a }); S.recvApplied = (S.recvApplied || 0) + 1; saveSoon(); break; }
    } finally { REMOTE_APPLY = false; }
  }
}
const HANDLERS = {};
function take(r) {
  if (ONL) { syncCheck(r); ONL.peer.note("ask", { seq: S.seq, kind: r.kind, unit: r.unit === undefined ? null : r.unit, team: reqTeam(r), mine: reqTeam(r) === S.myTeam }); }
  const rem = !!(ONL && reqTeam(r) !== S.myTeam);   // a question about the other player's team: shown read-only while their answer comes over the connection
  if (typeof TT !== "undefined") TT.refreshIfStale();
  if (SAVE.setup) {
    // a MARK for time travel: this question's place in the list, and where the game was (turn, phase, unit)
    const tn = (S.log.map((l) => /=== TURN (\d+)/.exec(l)).filter(Boolean).pop() || [])[1];
    const ph = { move: "Move", fire: "Fire", phys: "Physical", end: "Heat" }[phaseKey_(r.kind)];
    SAVE.marks.push({ at: SAVE.events.length, turn: tn ? +tn : 0, label: `${tn ? "Turn " + tn + " \u00b7 " : ""}${ph} \u00b7 ${r.name || (r.kind === "move_order" ? "who moves next" : r.kind)}${r.name ? " (" + r.kind + ")" : ""}` });
    SAVE.events.push({ post: { kind: r.kind, unit: r.unit === undefined ? null : r.unit } }); saveSoon();
  }
  S.req = rem ? null : r; S.units = r.units; if (r.effects) { S.effects = r.effects; MV.setEffects(r.effects); }   // fire, mines, smoke on the ground
  // A TEAM THAT LOST EVERY UNIT in a game that goes on (Daniel, 2026-12-02): the engine plays on until fewer than two teams stand; this person is told once
  // and can keep watching or leave (a game with one person and bots ends for them with "Battle over", so this is for games with several people)
  if (!S.over && S.myTeam && !S.outShown) { const mine = S.units.filter((u) => u.team === S.myTeam); if (mine.length && mine.every((u) => u.destroyed)) { S.outShown = true; showCard('<b>Your team is out</b><div class="msg">Every unit of your team has been destroyed. The battle goes on without you: you can keep watching, or leave.</div><div class="row"><button class="sm" data-act="lab">Leave</button></div>'); } }
  if (r.kind !== "target" && r.kind !== "declaration") S.script = null;   // a plan never reaches past its own unit's fire questions
  for (const u of S.units) { // first sight of a unit: its full armour, structure and slot names (for the bars and the criticals tab)
    if (!S.maxLoc[u.id]) S.maxLoc[u.id] = JSON.parse(JSON.stringify(u.locs || {}));
    if (u.crit_names) S.critNames[u.id] = u.crit_names;
    if (u.weapons) S.wlist[u.id] = u.weapons;
  }
  if (r.board && !S.board) { S.board = r.board; buildMap(); S.needFocus = true; }
  if (r.log && r.log.length) feedLog(r.log);
  releaseLog(r.kind);
  const mine = unit(r.unit ?? (r.candidates || [])[0]);
  if (mine && r.kind !== "spot" && !ONL && (!S.myTeam || (typeof TT !== "undefined" && TT.followTeam()))) S.myTeam = mine.team;   // after a meddle or a change of control the question may be another team's
  if (r.unit != null) { if (r.unit !== S.sel) UI.view = null; S.sel = r.unit; }          // a question about another unit: the pages go back to it
  S.dest = null; S.facing = null; S.facingHand = false; S.mode = null; S.decl = null; S.pv = null; S.fire = null; S.path = null; S.rolls = null; S.attackSel = null; S.attackTarget = null; S.attackConfirm = false; S.reachIdx = null; S.mv = null; S.order = false; S.views = {}; S.way = []; S.wrIdx = null; S.backOn = false; S.backs = []; S.prone = null; S.drop = false;
  S.standOn = false; S.aim = null; S.phys = null; UI.aimOpen = false; UI.cyc = null; UI.pickHex = null; UI.aord = []; UI.twist = null; UI.atkSel = null; ask("");
  // a new phase: its done marks and its committed attacks start again
  const pk = phaseKey(); if (pk !== UI.phase) { UI.phase = pk; UI.done.clear(); UI.mine = []; if (!UI.wide) UI.wing = { L: 0, R: 0 }; }
  if (r.error && !rem) toast(r.error);
  const turn = (S.log.map((l) => /=== TURN (\d+)/.exec(l)).filter(Boolean).pop() || [])[1];
  const PH = { deploy: "Deployment", move_order: "Movement", movement: "Movement", stand_up: "Movement", boost: "Movement", jump_boost: "Movement", spot: "Ranged attacks", tag: "TAG", target: "Ranged attacks", declaration: "Ranged attacks", physical: "Physical attacks", end_phase: "Heat" };
  setPhase(r.kind === "deploy" ? "Deployment" : `Turn ${turn || "?"} · ${PH[r.kind] || ({ fire: "Ranged attacks", phys: "Physical attacks", end: "Heat" }[phaseKey_(r.kind)]) || r.kind}${rem ? "" : turnStatus()}`);
  if (rem) remoteWait(r); else HANDLERS[r.kind](r);
  redraw();
  if (typeof TT !== "undefined") TT.afterTake();
  if (S.needFocus && r.kind !== "deploy") { S.needFocus = false; const mine = S.units.filter((u) => u.team === S.myTeam && u.hex).map((u) => u.hex); if (mine.length) look(mine, 3); }
}
const errLine = (r) => (r.error ? `<div class="err">${esc(r.error)}</div>` : "");
const eq = (u) => (u && u.equipment) || {};

// ---------------------------------------------------------------- the questions
// STANDING UP IS PART OF THE MOVE (bug A2, Daniel 2026-11-22; the overlay UI, Daniel 2026-11-26, Section 14 G2). A prone 'Mech's move is shown
// as it would be after standing at the first try (2 MP spent; any facing is free, p.51); tapping a lit hex adds Stand up first (and says so), and
// the extra button beside the MP display is Stand up (a toggle). With Stand up off, Commit says Stay prone: the arrows round the 'Mech turn it on
// the ground, 1 MP a hexside (p.51). Nothing is rolled until Commit is held; a failed roll is reported and the player decides again (G3).
HANDLERS.stand_up = (r) => {
  S.mv = null; S.prone = { facing: null }; S.standOn = false;
  UI.last = null; standPlan();
  // ASKED AGAIN (G3, Daniel 2026-11-26): a stand failed, or the 'Mech fell partway through its move; say what happened and what is left
  if (r.again) {
    const tail = S.log.slice(-40), roll = tail.map((l) => /Stand attempt \d+: needs (\d+).*Rolled (\d+)/.exec(l)).filter(Boolean).pop(), fell = tail.map((l) => /fell at (\d{4})/.exec(l)).filter(Boolean).pop();
    const what = roll && tail.some((l) => /Failed to stand/.test(l)) ? `did not stand (rolled ${roll[2]}, needed ${roll[1]}) and fell` : fell ? `fell at ${fell[1]}` : "fell";
    toast(`${r.name} ${what}: the fall's damage is in the report. ${r.run} MP left: stand again and plan the rest, or stay prone.`);
  }
};
function drawProneArrows(layer) {
  const r = S.req, u = unit(r.unit); if (!u || !u.hex) return;
  const by = Object.fromEntries((r.prone_turns || []).map((t) => [t.facing, t]));
  arrowRing(layer, u.hex, Object.keys(by), S.prone.facing || u.facing, (f) => modeCol(by[f].mode), (f) => { S.prone.facing = S.prone.facing === f ? null : f; redraw(); });
}
async function standPlan() {
  const r = S.req, seq = S.seq; if (!r || r.kind !== "stand_up") return;
  const v = await query({ q: "reach", unit: r.unit });
  if (seq !== S.seq || !S.req || S.req.kind !== "stand_up") return;
  if (v.error || !v.view) { toast(v.error || "No move after standing can be shown: Commit stands up or stays prone."); redraw(); return; }
  S.mv = v.view; S.reachIdx = null; S.way = []; S.wrIdx = null; S.backOn = false; S.backs = []; S.dest = null; S.path = null; S.rolls = null;
  redraw();
}
HANDLERS.boost = (r) => {
  const u = unit(r.unit), e = eq(u), b = (e.boost || {});
  ask(`<h3>${esc(r.name)}: ${e.masc && e.supercharger ? "MASC and supercharger" : e.masc ? "MASC" : "supercharger"}</h3>${errLine(r)}<div class="msg">Using it this turn raises the running speed; each use needs a roll of <b>${b.tn}</b> or more, and a failure costs criticals and may force a fall. The roll gets harder each turn in a row. Your choice stays until you change it.</div><div class="row"><button class="${b.on ? "go" : ""}" data-act="boost" data-v="1">Use it</button><button class="${b.on ? "" : "go"}" data-act="boost" data-v="0">Not this turn</button></div>`);
};
// MECHANICAL JUMP BOOSTERS (TO:AUE p.105; engine pass 2026-11-25): jump on them this turn instead of the jets. No heat, may be used under
// water, but the 'Mech lands facing the way it took off, cannot make a Death From Above, and cannot use boosters and jets in the same turn.
HANDLERS.jump_boost = (r) => {
  const e = eq(unit(r.unit)), j = e.jump_boosters || {};
  ask(`<h3>${esc(r.name)}: mechanical jump boosters</h3>${errLine(r)}<div class="msg">Jumping on the boosters gives <b>${j.mp}</b> jump MP${j.jets ? ` (the jets give ${j.jets})` : ""}, makes no heat and works under water. The 'Mech lands facing the way it took off, cannot make a Death From Above, and cannot use boosters and jets in the same turn.</div><div class="row"><button class="${j.on ? "go" : ""}" data-act="jump-boost" data-v="1">Jump on the boosters</button><button class="${j.on ? "" : "go"}" data-act="jump-boost" data-v="0">${j.jets ? "Jets / ground move" : "Not this turn"}</button></div>`);
};
HANDLERS.tag = (r) => {
  ask(`<h3>${esc(r.name)}: TAG designation</h3>${errLine(r)}<div class="msg">TAG is its own short attack before the weapon attacks. Designating the 'Mech helps homing artillery; designating the hex works for the ground under it. Pick a target and what to light up, or skip.</div><table>${r.candidates.map((c) => `<tr><td>${esc(c.name)}</td><td>range ${c.distance}</td><td>${c.tn_mech != null ? `<button class="sm" data-act="tag" data-id="${c.id}" data-aim="mech">'Mech TN ${c.tn_mech}</button>` : ""}</td><td>${c.tn_hex != null ? `<button class="sm" data-act="tag" data-id="${c.id}" data-aim="hex">Hex TN ${c.tn_hex}</button>` : ""}</td></tr>`).join("")}</table><div class="row"><button class="go" data-act="tag" data-id="">Skip TAG</button></div>`);
};
// THE SPOT TOGGLE (Daniel, 2026-12-03: "When a spot button is pressed the target you have selected now becomes spotted. Push it again to
// unspot"). The unit firing now spots the target in view (enemy or hex) for its friends' indirect fire; the button is the action bar's context
// button (option 1) and is there only when a friend could use the spot (the preview's `spotters` count). A spotter that fires takes +1 on its own
// attacks (Core p.70): the engine puts it in the numbers at once; if weapons were already assigned, a hazard warning lists their new numbers.
// What the spot adds to a friend's indirect attack is not shown here: it is part of that friend's base number when it fires indirectly.
// A spotted target's hex carries a hazard-bar outline, as in MegaMek.
function spotCount(t) { const F = S.fire, e = F && t != null && F.pvt.get(t); return e && e.spotters != null ? e.spotters : null; }
const spotting = (u, t) => t != null && (S.spots || []).some((p) => p.spotter === u && p.target === t && !p.tag);
async function spotToggle(t) {
  const F = S.fire; if (!F) return; t = t ?? F.tcur; if (t == null) return;
  const u = F.unit, off = spotting(u, t);
  const before = new Map(); for (const [w, tg] of F.assign) { const row = ((F.pvt.get(tg) || {}).req || { weapons: [] }).weapons.find((x) => x.id === w); if (row) before.set(w, { tg, tn: row.tn, n: row.name }); }
  const r = await query({ q: "spot", spotter: u, target: off ? null : t, fires: true }); if (S.fire !== F) return;
  if (r.error) { toast(r.error); return; }
  S.spots = r.spots || [];
  await refreshPreview(false);
  const who = (unit(u) || {}).name || "", tn = (tgtOf(t) || {}).name || "";
  if (!off && before.size) {
    const lines = [...before].map(([w, b]) => { const row = ((F.pvt.get(b.tg) || {}).req || { weapons: [] }).weapons.find((x) => x.id === w) || {}; return `<div>${esc(b.n)}: ${b.tn ?? "-"}+ &rarr; <b>${row.tn ?? "-"}+</b></div>`; }).join("");
    ask(`<div class="cfm"><h3>&#9888; ${esc(who)} spots ${esc(tn)}</h3><div class="msg">A spotter that also attacks this phase takes +1 on its own attacks (Core p.70). The weapons already assigned now need:</div>${lines}<div class="row"><button class="go" data-act="spot-ok">OK</button><button data-act="spot" data-t="${t}">Unspot</button></div></div>`);
  } else toast(off ? `${who} no longer spots ${tn}` : `${who} spots ${tn}`);
  chrome(); redraw();
}
// the hazard bar: a black and yellow striped outline round the hex of each spotted target
function drawSpots(layer) {
  for (const p of S.spots || []) {
    const t = tgtOf(p.target); if (!t || !t.hex) continue;
    const s = sc(t.hex), pts = HP(t.hex, 0.97);
    el("polygon", { points: pts, fill: "none", stroke: "#111", "stroke-width": 4.5 * s, "pointer-events": "none" }, layer);
    const y = el("polygon", { points: pts, fill: "none", stroke: "#ffd400", "stroke-width": 4.5 * s, "stroke-dasharray": `${6 * s} ${6 * s}`, "pointer-events": "none" }, layer);
    const tt = el("title", {}, y); tt.textContent = `${p.name} spots ${p.target_name}${p.tag ? " (TAG)" : ""}`;
  }
}
function drawPickTargets(layer) {
  for (const c of (S.req.candidates || [])) { const u = unit(c.id); if (!u || !u.hex) continue; el("polygon", { points: HP(u.hex, 0.95), fill: "#dba94a", "fill-opacity": ".2", stroke: "#dba94a", "stroke-width": 2.5 * sc(u.hex), "pointer-events": "none" }, layer); }
}

// ---- movement (also the planning done while choosing which unit moves, and placing units before turn 1)
// S.mv is the movement view being shown: the movement question itself, or, in the move_order question, the view of whichever
// candidate is selected (fetched with the "reach" query), so the player can look over every unit before moving one.
// JUMP TOGGLE (Section 24 item 1, Daniel 2026-11-24: "Jump toggle in the movement tracker in the lower left of the screen"; "The chosen option
// is remembered from one turn to the next"): for a unit with jump MP, on = only the jumps are lit, off = only walking and running.
S.jumpPref = {};
const jumpOn = () => !!(S.mv && S.mv.jump > 0 && S.jumpPref[S.mv.unit]);
function reachIndex(r) {
  const filter = r === S.mv && S.mv.jump > 0 && !standing(), j = jumpOn();
  const byHex = {}; for (const o of r.options) { if (filter && (o.mode === "Jump") !== j) continue; (byHex[o.hex] = byHex[o.hex] || []).push(o); } return byHex;
}
const moving = () => !!S.mv && !!S.req && (S.req.kind === "movement" || S.req.kind === "move_order" || S.req.kind === "stand_up");
const standing = () => !!S.req && S.req.kind === "stand_up";
function drawReach(layer) {
  S.reachIdx = S.reachIdx || reachIndex(S.mv);
  const idx = usesWay() ? S.wrIdx : S.reachIdx;
  const sets = { Walk: new Set(), Run: new Set(), Jump: new Set() }, boosted = new Set();
  for (const [h, os] of Object.entries(idx)) for (const o of os) if (sets[o.mode]) sets[o.mode].add(h);
  // hexes only MASC / a supercharger reach (every way there is a boosted Run): tinted orange (Daniel, 2026-12-01)
  for (const [h, os] of Object.entries(idx)) if (os.length && os.every((o) => (o.boost || 0) > 0)) boosted.add(h);
  for (const h of boosted) el("polygon", { points: HP(h, 0.96), fill: boostCol(), "fill-opacity": ".34", "pointer-events": "none" }, layer);
  for (const mode of ["Jump", "Run", "Walk"]) {
    const col = modeCol(mode);
    for (const h of sets[mode]) el("polygon", { points: HP(h, 0.96), fill: col, "fill-opacity": mode === "Walk" ? ".22" : ".14", "pointer-events": "none" }, layer);
    for (const h of sets[mode]) { // only the outer border of each mode's reach (MegaMek's look)
      const s = sc(h);
      neighbours(h).forEach((n, i) => {
        if (sets[mode].has(n)) return;
        const a = Math.PI / 3 * i, b2 = Math.PI / 3 * (i + 1), [x1, y1] = P(h, Math.cos(a), Math.sin(a)), [x2, y2] = P(h, Math.cos(b2), Math.sin(b2));
        el("line", { x1, y1, x2, y2, stroke: col, "stroke-width": 2.4 * s, "stroke-dasharray": modeDash(mode, s), "pointer-events": "none" }, layer);
      });
    }
  }
  for (const h of MV.order(Object.keys(idx))) { const p = el("polygon", { points: HP(h), fill: "transparent", "data-reach": h, style: "cursor:pointer" }, layer); p.addEventListener("click", () => pickDest(h)); }
}
// the unit being moved: its walking / running / jumping MP
const mvBudget = (mode) => (mode === "Jump" ? S.mv.jump : mode === "Run" ? S.mv.run : S.mv.walk);
// the question's own movement view; in move_order, the view of the unit chosen from the candidates
HANDLERS.movement = (r) => {
  S.sel = r.unit; S.mv = r; S.order = false; S.reachIdx = null;
  moveIntro();
};
HANDLERS.move_order = (r) => {
  S.order = true; S.cands = r.candidates; S.views = S.views || {};
  if (!r.candidates.includes(S.sel)) S.sel = r.candidates[0];
  selectMover(S.sel);
};
async function selectMover(id) {
  S.sel = id; S.dest = null; S.path = null; S.rolls = null; S.attackSel = null; S.attackTarget = null; S.attackConfirm = false; S.reachIdx = null; S.way = []; S.wrIdx = null; S.backOn = false; S.backs = [];
  const seq = S.seq;
  let v = S.views[id];
  if (!v || v.seq !== seq) {
    S.mv = null; redraw();
    const r = await query({ q: "reach", unit: id });
    if (seq !== S.seq || !S.req || S.req.kind !== "move_order") return;
    v = S.views[id] = { seq, error: r.error, view: r.view, stand: r.stand || null };
  }
  if (S.sel !== id) return;
  S.pstand = v.stand || null;   // a prone unit: its move is planned as if it stood (the number the stand needs)
  S.mv = v.view || null; S.reachIdx = null; moveIntro(v.error); redraw();
}
// the plan starts empty: the lit hexes and the arrows are the choices, the action buttons say what holding Commit does (Section 14, F)
function moveIntro(unavailable) { if (unavailable) toast(unavailable); }
// WAYPOINTS: each tap inside the lit range adds a waypoint and the range re-lights from there with the points left; the last tap is the
// destination. The unit WALKS THE ROUTE AS DRAWN (Daniel, 2026-11-24, replacing the 2026-11-22 ruling): the cheapest way to each waypoint
// in turn, then the turns to the chosen facing. The cost, mode, hexes moved, TMM, heat, piloting rolls and terrain damage shown are those
// of that route, and the answer carries the waypoints so the engine walks the same one (`drawn_route.rs`), rolling each piloting skill
// roll and taking each hazard where the route puts it. A route round a hazard therefore avoids it.
const enrich = (o) => { const e = ((S.reachIdx || {})[o.hex] || []).find((x) => x.facing === o.facing && x.mode === o.mode) || ((S.reachIdx || {})[o.hex] || [])[0] || {}; return { tmm: 0, hexes: 0, heat: 0, ...e, ...o }; };
// BACK UP (Daniel, 2026-11-27: "a Back up movement action is missing in the inspector"): while it is on, the lit hexes are those the unit can back
// into (backward steps cost walking points only, Core p.51) and each waypoint drawn is a leg that may back up. The route goes by waypoints either way.
const usesWay = () => S.way.length > 0 || S.backOn;
async function refreshBack() {
  if (S.way.length) { await setWay(S.way); return; }
  S.dest = null; S.path = null; S.rolls = null;
  if (S.backOn) {
    const seq = S.seq, r = await query({ q: "way", unit: S.mv.unit, waypoints: [], backs: [], back_reach: true });
    if (seq !== S.seq || !S.req) return;
    if (r.error) { toast(r.error); S.backOn = false; S.wrIdx = null; } else S.wrIdx = reachIndex({ options: r.reach.map(enrich) });
  } else S.wrIdx = null;
  redraw();
}
async function setWay(way) {
  const backs = way.map((_, i) => (i < S.backs.length ? S.backs[i] : S.backOn));
  const seq = S.seq, r = await query({ q: "way", unit: S.mv.unit, waypoints: way, backs, back_reach: S.backOn });
  if (seq !== S.seq || !S.req) return false;
  if (r.error) { toast(r.error); return false; }
  S.way = way; S.backs = backs; S.wrIdx = reachIndex({ options: r.reach.map(enrich) }); S.attackSel = null;
  S.path = r.legs.map((l, i, a) => ({ ...l, k: i && a[i - 1].hex === l.hex ? "turn" : "forward" }));
  S.dest = way[way.length - 1];
  const os = S.wrIdx[S.dest] || [], cheapest = os.reduce((a, b) => (a.mp <= b.mp ? a : b), os[0]);
  if (!cheapest) return false;
  if (!os.some((o) => o.mode === S.mode)) S.mode = cheapest.mode;
  const same = os.filter((o) => o.mode === S.mode), cur = unit(S.mv.unit);
  S.facing = naturalFacing(same, cur);
  redraw();
  return true;
}
async function pickDest(h) {
  if (!S.mv) return;
  if (standing() && !S.standOn) { S.standOn = true; toast(`Stand up added: a Piloting roll of ${S.req.tn}+ first`); }
  S.reachIdx = S.reachIdx || reachIndex(S.mv);
  const idx = usesWay() ? S.wrIdx : S.reachIdx, os = idx && idx[h]; if (!os) return;
  const canWay = S.mv.standup_mp == null && !S.mv.entry && os.some((o) => o.mode !== "Jump");
  if (!usesWay() && !canWay) {   // a jump, a stand-up move or an entry: the destination alone
    const cheapest = os.reduce((a, b) => (a.mp <= b.mp ? a : b));
    S.dest = h; S.mode = cheapest.mode; S.attackSel = null;
    const same = os.filter((o) => o.mode === S.mode), cur = unit(S.mv.unit);
    S.facing = naturalFacing(same, cur);
    redraw(); loadPath(); return;
  }
  if (S.way.length && S.way[S.way.length - 1] === h && !S.backOn) return;
  await setWay([...S.way, h]);
}
// the facing a move ends in unless the player turns it: the one the walk itself arrives in (the cheapest, no extra turn), not the facing the
// unit started with (Daniel, 2026-11-27). A facing the player chose by hand (S.facingHand) is kept while it is still possible there.
function naturalFacing(same, cur) {
  if (S.facingHand && same.some((o) => o.facing === S.facing)) return S.facing;
  return same.reduce((a, o) => (o.mp < a.mp ? o : a), same.find((o) => cur && o.facing === cur.facing) || same[0]).facing;
}
const destOpts = () => (usesWay() ? (S.wrIdx || {})[S.dest] : (S.reachIdx || {})[S.dest]) || [];
const optNow = () => destOpts().find((o) => o.mode === S.mode && o.facing === S.facing);
async function loadPath() {
  if (usesWay() && !S.attackSel && S.way.length) return;      // the route through the waypoints is already drawn
  const seq = S.seq; let q;
  if (S.attackSel) q = { q: "path", unit: S.mv.unit, attack: S.attackSel };
  else if (S.dest) q = { q: "path", unit: S.mv.unit, hex: S.dest, facing: S.facing, mode: S.mode };
  else { S.path = null; S.rolls = null; return; }
  const r = await query(q);
  if (seq !== S.seq || !S.req) return;
  S.path = r.path || null; S.rolls = r.rolls || []; redraw();
}
function drawPath(layer) {
  if (!S.path || !S.path.length) return;
  const u = unit(S.mv.unit), black = !!S.attackSel && !S.attackConfirm, col = black ? "#000" : modeCol(S.attackSel ? S.attackSel.mode : S.mode);
  const pt = [u && u.hex ? at(u.hex) : null, ...S.path.map((s) => at(s.hex))].filter(Boolean), s0 = u && u.hex ? sc(u.hex) : 1;
  el("polyline", { points: pt.map((p) => p.join(",")).join(" "), fill: "none", stroke: black ? "#fff" : "#000", "stroke-width": 7 * s0, "stroke-opacity": ".55", "pointer-events": "none" }, layer);
  el("polyline", { points: pt.map((p) => p.join(",")).join(" "), fill: "none", stroke: col, "stroke-width": 3.5 * s0, "stroke-dasharray": modeDash(S.mode, s0), "pointer-events": "none" }, layer);
  S.path.forEach((st, i) => { if (st.k === "turn") return; const s = sc(st.hex), [x, y] = at(st.hex); const t = el("text", { x, y: y - 10 * s, "text-anchor": "middle", "font-size": 9 * s, "font-weight": 700, fill: "#fff", stroke: "#000", "stroke-width": 2.5 * s, "paint-order": "stroke", "pointer-events": "none" }, layer); t.textContent = st.mp; });
}
function drawWayMarks(layer) {
  S.way.forEach((h, i) => { const s = sc(h), [x, y] = P(h, -0.5, -0.5); el("circle", { cx: x, cy: y, r: 9 * s, fill: "#fff", stroke: "#000", "stroke-width": 1.5 * s, "pointer-events": "none" }, layer); const t = el("text", { x, y: y + 3.5 * s, "text-anchor": "middle", "font-size": 11 * s, "font-weight": 700, fill: "#000", "pointer-events": "none" }, layer); t.textContent = i + 1; });
}
// THE GHOST (Daniel, 2026-12-01: "When placing waypoints a ghost version of the unit should preview at that location in the currently selected facing"):
// a see-through copy of the moving unit on the chosen destination (else the last waypoint), turned the way the unit would end. The flat map draws it
// here; the tabletop view gets it as one more entry of its unit list (syncTabletop, `ghost: true`).
function ghostSpot() {
  if (!moving() || !S.mv) return null;
  const u = unit(S.mv.unit || S.sel); if (!u || !u.hex) return null;
  const hex = S.dest || (S.way && S.way.length ? S.way[S.way.length - 1] : null); if (!hex || hex === u.hex) return null;
  return { u, hex, facing: S.facing || u.facing };
}
function drawGhost(layer) {
  const g = ghostSpot(); if (!g || MV.is3d()) return;
  const [x, y] = at(g.hex), col = teamColour(g.u), grp = el("g", { opacity: ".55", "pointer-events": "none" }, layer);
  el("polygon", { points: pts(x, y, 0.8), fill: col, "fill-opacity": ".5", stroke: col, "stroke-width": 1.8, "stroke-dasharray": "5 4" }, grp);
  const pic = (loadSprites(), spriteHref(g.u.mech || g.u.name)), w = R * 1.6, h = w * 72 / 84;
  if (pic) el("image", { href: pic, x: x - w / 2, y: y - h / 2, width: w, height: h, transform: `rotate(${SPRITE_FACE[g.facing] || 0} ${x} ${y})` }, grp);
  else { const d = DIR[g.facing] || DIR.N; el("polygon", { points: `${P(g.hex, d[0] * 0.8, d[1] * 0.8)} ${P(g.hex, d[0] * 0.3 - d[1] * 0.3, d[1] * 0.3 + d[0] * 0.3)} ${P(g.hex, d[0] * 0.3 + d[1] * 0.3, d[1] * 0.3 - d[0] * 0.3)}`, fill: "#fff" }, grp); }
}
function drawDestHex(layer) {
  if (!S.dest) return;
  el("polygon", { points: HP(S.dest, 0.98), fill: "none", stroke: modeCol(S.mode), "stroke-width": 3 * sc(S.dest), "pointer-events": "none" }, layer);
}
// The turn arrows: a ring of triangles hugging the hex, one for each facing the unit could end in, none on the side it already faces,
// each coloured by the movement mode that facing needs. Drawn on the TOP layer with a generous tap area so that a unit standing in
// the hex a turn points at can never take the tap.
function arrowRing(layer, hex, facings, current, colourOf, onPick, grow) {
  const s = sc(hex);
  // never smaller than a thumb (P18, Daniel 2026-12-01): with the camera far back the hex is a dozen pixels across, so the arrows grow with m (1 when the hex is big)
  const p0 = P(hex, 0, 0), p1 = P(hex, 1, 0), rpx = Math.hypot(p1[0] - p0[0], p1[1] - p0[1]) || 1, m = grow ? Math.max(1, Math.min(6, 38 / rpx)) : 1;   // `grow`: the torso-twist arrows only (the turn arrows keep their size; a test taps them with a real mouse)
  const shape = (d) => { const n = [-d[1], d[0]]; return { tip: P(hex, d[0] * (0.78 + 0.32 * m), d[1] * (0.78 + 0.32 * m)), c1: P(hex, d[0] * 0.78 + n[0] * 0.26 * m, d[1] * 0.78 + n[1] * 0.26 * m), c2: P(hex, d[0] * 0.78 - n[0] * 0.26 * m, d[1] * 0.78 - n[1] * 0.26 * m), tap: P(hex, d[0] * 0.95, d[1] * 0.95) }; };
  // the CURRENT facing is drawn as a black arrow among the others (Daniel, 2026-11-29, P18 item 11); it is not a button
  const cd = DIR[current];
  if (cd) {
    const a = shape(cd), g = el("g", { "data-arrow-now": current, "pointer-events": "none" }, layer);
    el("polygon", { points: `${a.tip} ${a.c1} ${a.c2}`, fill: "#000", stroke: "#fff", "stroke-width": 1.4 * s, "stroke-linejoin": "round" }, g);
    const t = el("title", {}, g); t.textContent = "facing now";
  }
  for (const f of facings) {
    if (f === current) continue;
    const d = DIR[f], col = colourOf(f), a = shape(d);
    const g = el("g", { "data-arrow": f, style: "cursor:pointer" }, layer);
    el("circle", { cx: a.tap[0], cy: a.tap[1], r: R * 0.5 * s, fill: "transparent" }, g);   // the tap circle keeps its size (a bigger one covered its neighbours); the grown arrow itself takes taps too
    el("polygon", { points: `${a.tip} ${a.c1} ${a.c2}`, fill: col, stroke: "#000", "stroke-width": 1.4 * s, "stroke-linejoin": "round" }, g);
    g.addEventListener("click", (e) => { e.stopPropagation(); onPick(f); });
  }
}
function drawTurnArrows(layer) {
  if (!S.dest) {                                          // nothing chosen: the facings it can end in without leaving its hex
    const u = unit(S.mv.unit); if (!u || !u.hex || S.attackTarget) return;
    S.reachIdx = S.reachIdx || reachIndex(S.mv);
    const here = S.reachIdx[u.hex] || [], cheap = {};
    for (const o of here) if (!cheap[o.facing] || o.mp < cheap[o.facing].mp) cheap[o.facing] = o;
    arrowRing(layer, u.hex, Object.keys(cheap), u.facing, (f) => modeCol(cheap[f].mode), async (f) => {
      await pickDest(u.hex);
      const os = destOpts(), o = os.find((x) => x.facing === f && x.mode === S.mode) || os.filter((x) => x.facing === f).sort((a, b) => a.mp - b.mp)[0];
      if (o) { S.facing = f; S.facingHand = true; S.mode = o.mode; redraw(); loadPath(); }
    });
    return;
  }
  const os = destOpts(), cheap = {};
  for (const o of os) if (!cheap[o.facing] || o.mp < cheap[o.facing].mp) cheap[o.facing] = o;
  arrowRing(layer, S.dest, Object.keys(cheap), S.facing, (f) => modeCol((os.find((o) => o.facing === f && o.mode === S.mode) || cheap[f]).mode), (f) => {
    const same = os.find((o) => o.facing === f && o.mode === S.mode);
    S.facing = f; S.facingHand = true; if (!same) S.mode = cheap[f].mode;
    redraw(); loadPath();
  });
}
function drawAttackStops(layer) {
  if (!S.attackSel && !S.attackTarget) return;
  for (const a of S.mv.attacks.filter((x) => x.target === S.attackTarget)) {
    const s = sc(a.hex), [x, y] = at(a.hex), sel = S.attackSel && S.attackSel.hex === a.hex && S.attackSel.facing === a.facing && S.attackSel.kind === a.kind;
    const p = el("polygon", { points: HP(a.hex, 0.92), fill: "#000", "fill-opacity": sel ? ".5" : ".3", stroke: "#fff", "stroke-width": (sel ? 3 : 1.5) * s, style: "cursor:pointer", "data-stop": a.hex }, layer);
    const t = el("text", { x, y: y + 4 * s, "text-anchor": "middle", "font-size": 10 * s, "font-weight": 700, fill: "#fff", "pointer-events": "none" }, layer); t.textContent = a.kind === "charge" ? "CHG" : "DFA";
    p.addEventListener("click", (e) => { e.stopPropagation(); chooseAttack(a); });
  }
}
// Leaving the 'Mech where it stands needs no button of its own: Commit with no destination chosen is the stay (Daniel, 2026-11-22).
// Hazard confirmation (Daniel, 2026-11-22): a move that calls for piloting rolls or crosses dangerous terrain lists each risk and asks first
function hazardList(o, noPsr) {
  const out = [];
  if (o.psrs && !noPsr) out.push(`${o.psrs} piloting skill roll${o.psrs > 1 ? "s" : ""} on this path`);
  if (o.hazard) out.push(`about ${(+o.hazard).toFixed(1)} damage from terrain`);
  const seen = new Set();
  for (const p of (S.path || [])) { const h = p.hex; if (!h || seen.has(h)) continue; seen.add(h); const f = ((S.board.hexes[h] || {}).f) || {}; for (const k of Object.keys(f)) if (/lava|rubble|ice|mine|swamp|water|fire|magma|sand/i.test(k)) out.push(`${h}: ${k}${f[k] && f[k] !== true && f[k] !== 0 ? " " + f[k] : ""}`); }
  return out;
}
// UNDO (Section 14, F9): one step back: the last waypoint, the stand, the jump; the last weapon or attack turned on. CLEAR: the whole plan.
function undo() {
  if (!S.req) return;
  const k = phaseKey();
  if (k === "fire") { const id = UI.aord.pop(); const D = S.decl; if (id == null) { clearAll(); return; } if (D) D.sel.delete(id); if (S.fire) S.fire.assign.delete(id); afterAssign(); return; }
  if (k === "phys") { if (S.phys && S.phys.on.size) { const last = [...S.phys.on].pop(); S.phys.on.delete(last); } redraw(); return; }
  if (S.req.kind === "deploy" && S.dp) { S.dp.hex = null; HANDLERS.deploy(S.req); redraw(); return; }
  if (S.attackSel) { S.attackSel = null; S.attackTarget = null; S.attackConfirm = false; S.path = null; S.rolls = null; redraw(); return; }
  if (moving() && S.way.length > 1) { setWay(S.way.slice(0, -1)); return; }
  if (moving() && (S.way.length || S.dest)) { S.way = []; S.wrIdx = null; S.backOn = false; S.backs = []; S.dest = null; S.path = null; S.rolls = null; redraw(); return; }
  if (S.drop) { S.drop = false; redraw(); return; }
  if (standing() && S.standOn) { S.standOn = false; redraw(); return; }
  if (standing() && S.prone && S.prone.facing) { S.prone.facing = null; redraw(); return; }
  if (S.mv && jumpOn()) { S.jumpPref[S.mv.unit] = false; clearPlan(); redraw(); }
}
// Send the move: in the move_order question the move is a plan that goes with the unit chosen; later the movement question uses it.
// DROP TO THE GROUND (Core p.51; engine pass 2026-11-24): after a ground move with 1 MP to spare, not a jump; it ends prone, same facing.
// A toggle in the move sheet (also with nothing chosen: drop where it stands); it goes with the answer as "prone": true.
function dropOk(o) { const v = S.mv; if (!v || standing() || v.standup_mp != null || v.entry) return false; const mode = o ? o.mode : "Stand Still", mp = o ? o.mp : 0; return mode !== "Jump" && mp + 1 <= v.run; }
function commitMove(answer) { if (S.mv) UI.done.add(S.mv.unit); if (S.drop && (answer.stay || answer.hex) && dropOk(answer.stay ? null : optNow())) answer = { ...answer, prone: true }; if (standing()) send({ stand: true, plan: answer }); else if (S.order) send({ unit: S.mv.unit, plan: answer }); else send(answer); }
// a tap on a unit while moving: the mover's own hex turns it in place; another unit to choose from becomes the mover; an enemy goes to the Last
// line, and when a charge or death from above can reach it the buttons for them stand beside it (Section 14, G4)
function onUnitTap(id) {
  const r = S.req;
  if (r && r.kind === "move_order" && r.candidates.includes(id)) { if (id !== S.sel) selectMover(id); else redraw(); return; }
  if (moving() && S.mv && id === S.mv.unit) {                      // its own hex (the token covers it): turn in place
    const u = unit(id); S.reachIdx = S.reachIdx || reachIndex(S.mv);
    if (u && u.hex && !S.way.length && S.reachIdx[u.hex]) { pickDest(u.hex); return; }
  }
  UI.last = { kind: "unit", id };
  redraw();
}
// a charge or a death from above, planned: the path to the stop, Commit says Charge (the stops to choose from are the black hexes)
async function chooseAttack(a) {
  if (!a) return;
  S.attackTarget = a.target; S.attackSel = a; S.attackConfirm = true; S.way = []; S.wrIdx = null; S.backOn = false; S.backs = []; S.dest = null;
  redraw(); loadPath();
}
// ---- deployment: the units that are placed before turn 1 go on free hexes of the player's own deployment area
HANDLERS.deploy = (r) => {
  S.sel = r.unit; S.dp = S.dp && S.dp.seq === S.seq ? S.dp : { seq: S.seq, hex: null, facing: r.facing || "N" };
  const dp = S.dp, u = unit(r.unit) || {};
  ask(`<h3>Place ${esc(r.name)} ${esc(u.mech || "")}</h3>${errLine(r)}<div class="msg">${dp.hex ? `Placing at <b>${dp.hex}</b> facing <b>${dp.facing}</b>. Tap an arrow to turn it, or another hex to move it.` : "Tap one of the green hexes: your deployment area under this game's deployment rules. Units already placed are on the map."}</div>`);
};
function drawDeploy(layer) {
  const r = S.req, dp = S.dp; if (!r || r.kind !== "deploy") return;
  for (const h of MV.order(r.hexes)) {
    const on = dp && dp.hex === h, s = sc(h);
    const p = el("polygon", { points: HP(h, 0.96), fill: "#3ddc84", "fill-opacity": on ? ".6" : ".38", stroke: "#eaffef", "stroke-width": (on ? 3 : 1.6) * s, "stroke-dasharray": on ? "" : `${4 * s} ${3 * s}`, "data-deploy": h, style: "cursor:pointer" }, layer);
    p.addEventListener("click", () => { S.dp.hex = h; HANDLERS.deploy(S.req); redraw(); });
  }
}
function drawDeployMarker(layer, top) {
  const dp = S.dp, r = S.req; if (!dp || !dp.hex || !r || r.kind !== "deploy") return;
  const col = teamColour({ team: S.myTeam }) || "#4b8fd8", s = sc(dp.hex);
  if (!top) {
    el("polygon", { points: HP(dp.hex, 0.8), fill: col, "fill-opacity": ".6", stroke: "#fff", "stroke-width": 2.5 * s, "pointer-events": "none" }, layer);
    const d = DIR[dp.facing] || DIR.N, n = [-d[1], d[0]], w = 5 / R;
    el("polygon", { points: `${P(dp.hex, d[0] * 0.78, d[1] * 0.78)} ${P(dp.hex, d[0] * 0.5 + n[0] * w, d[1] * 0.5 + n[1] * w)} ${P(dp.hex, d[0] * 0.5 - n[0] * w, d[1] * 0.5 - n[1] * w)}`, fill: "#fff", "pointer-events": "none" }, layer);
    return;
  }
  arrowRing(layer, dp.hex, Object.keys(DIR), dp.facing, () => "#6fbf86", (f) => { dp.facing = f; HANDLERS.deploy(S.req); redraw(); });
}

// ---- target, weapons
// THE FIRE SCREEN (the target question). Daniel, 2026-11-22: "Select weapon. Click on a target. Push the fire button. Click on another target,
// fire on a secondary target. That's how it works in the demo." The engine asks for a target, then the weapons; the page asks the engine for a
// `preview` (every enemy's declaration as it would be asked, numbers included), lets the person assign weapons to any number of targets, and on
// Fire! plays the engine's questions itself in order: the primary target and its weapons, then each secondary target (split fire, p.64) and
// its weapons. `S.fire` holds the plan (weapon -> target); `S.decl` is the declaration view of the target being looked at, so the weapon panel,
// arcs, Strike, modes and ammunition all work as they do in the declaration.
const nearestFirst = () => S.req.enemies.slice().sort((a, b) => (a.distance ?? 99) - (b.distance ?? 99));
const primaryOf = () => { const F = S.fire; return F.order.find((id) => (F.pvt.get(id) || {}).forward) ?? F.order[0] ?? null; };
HANDLERS.target = async (r) => {
  S.sel = r.unit; S.decl = null;
  const sc = S.script;
  if (scriptLive(r)) {                                   // Fire! is playing the plan: the next target, or no more
    sc.at = S.seq;
    const e = sc.entries[sc.i];
    if (sc.i > 0 && e && (isHexKey(e.t) || r.enemies.some((x) => x.id === e.t))) { send({ target: e.t }); return; }
    S.script = null; send({ target: null }); return;
  }
  S.script = null; S.spots = r.spots || [];
  S.fire = { unit: r.unit, pvt: new Map(), arcs: {}, assign: new Map(), order: [], tcur: (nearestFirst()[0] || {}).id ?? null, secondary: !!r.secondary, primary: r.primary ?? null, lastPrimary: null, hexes: [] };
  if (isHexKey(r.primary)) S.fire.hexes.push(hexOfKey(r.primary));
  if (S.fire.tcur != null) UI.last = { kind: "unit", id: S.fire.tcur };
  redraw();
  await refreshPreview(true);
};
function ingest(pv) { const F = S.fire; F.pvt = new Map((pv.targets || []).map((t) => [t.id, t])); F.arcs = pv.arcs || F.arcs; }
async function refreshPreview(first) {
  const F = S.fire, seq = S.seq, p = primaryOf();
  const pv = await query({ q: "preview", unit: F.unit, hexes: F.hexes, ...(p != null ? { primary: p } : {}), ...(S.aim ? { aimed: { [F.tcur]: S.aim.loc } } : {}) });
  if (seq !== S.seq || S.fire !== F || !S.req || S.req.kind !== "target") return;
  if (pv.error) { toast(pv.error); return; }
  ingest(pv); F.lastPrimary = p; if (pv.spots) S.spots = pv.spots;
  if (first) lookAtTarget();
  fireRebuild();
}
function fireRebuild() {
  const F = S.fire, e = F.pvt.get(F.tcur), keep = S.decl;
  if (!e || !e.req) {                                       // nothing can be declared at this one (no line of sight, a secondary target the book refuses)
    S.decl = null;
    const tu = tgtOf(F.tcur) || {};
    toast(`${tu.name || ""}: no shot. ${e && e.why ? e.why : "No weapon can be declared at this target (no line of sight, or out of every weapon's range)."}`);
    redraw(); return;
  }
  const rows = e.req.weapons.map((w) => ({ ...w, ...(F.arcs[w.id] || {}) }));
  S.decl = { req: e.req, rows, sel: new Set([...F.assign].filter(([, t]) => t === F.tcur).map(([w]) => w)), aim: keep ? keep.aim : {}, charge: keep ? keep.charge : new Set(rows.filter((w) => w.charge).map((w) => w.name)),
    focus: keep && rows.some((w) => w.id === keep.focus) ? keep.focus : (rows.find((w) => w.in_range) || rows[0] || {}).id, aimFor: null, bin: keep ? keep.bin : null, strike: keep ? keep.strike : 0, groups: [] };
  redraw();
}
// the plan -> S.decl.sel of the target in view, and back: assigning a weapon here takes it off any other target
function syncAssign() {
  const F = S.fire, D = S.decl; if (!F || !D) return;
  for (const w of D.rows) {
    if (D.sel.has(w.id)) { if (F.assign.get(w.id) !== F.tcur) F.assign.set(w.id, F.tcur); } else if (F.assign.get(w.id) === F.tcur) F.assign.delete(w.id);
  }
  const used = new Set(F.assign.values());
  F.order = F.order.filter((t) => used.has(t)); for (const t of used) if (!F.order.includes(t)) F.order.push(t);
  if (primaryOf() !== F.lastPrimary) { F.lastPrimary = primaryOf(); setTimeout(() => { if (S.fire === F) refreshPreview(false); }, 0); }  // the others are secondary targets now (+1)
}
const assignedElsewhere = (w) => S.fire && S.fire.assign.has(w.id) && S.fire.assign.get(w.id) !== S.fire.tcur;
function fireTotals() {
  const F = S.fire, per = new Map();
  for (const [wid, t] of F.assign) { const row = ((F.pvt.get(t) || {}).req || { weapons: [] }).weapons.find((x) => x.id === wid) || {}; const p = per.get(t) || { n: 0, ev: 0, heat: 0 }; p.n++; p.ev += row.ev || 0; p.heat += row.heat || 0; per.set(t, p); }
  let n = 0, ev = 0, heat = 0; for (const p of per.values()) { n += p.n; ev += p.ev; heat += p.heat; }
  return { per, n, ev, heat };
}
function lookAtTarget() { const me = unit(S.req.unit), t = tgtOf(S.fire && S.fire.tcur); if (me && me.hex && t && t.hex) look([me.hex, t.hex], 3); }
function setTcur(id) {
  const F = S.fire, hk = hexOfKey(id); if (!F || !S.req || S.req.kind !== "target" || (!hk && !S.req.enemies.some((e) => e.id === id))) return false;
  const was = F.tcur; F.tcur = id; UI.last = hk ? { kind: "hex", l: hk } : { kind: "unit", id }; UI.pickHex = null;
  if (was !== id) { UI.aimOpen = false; if (S.aim) { S.aim = null; if (!hk) refreshPreview(false); } }
  // a hex the screen has not looked at yet: the engine works out its weapon rows (the preview asks for every hex in F.hexes)
  if (hk && !F.pvt.has(id)) { if (!F.hexes.includes(hk)) F.hexes.push(hk); refreshPreview(false).then(() => { if (S.fire === F && F.tcur === id) { lookAtTarget(); const e = F.pvt.get(id); if (e && e.req) toast(`Hex ${hk}: base to-hit ${e.req.base_tn} (an immobile target, -4 on each weapon but artillery)`); } }); return true; }
  fireRebuild(); lookAtTarget(); return true;
}
function cycleTcur(dir) { const o = nearestFirst(); if (!o.length) return; const i = Math.max(0, o.findIndex((e) => e.id === S.fire.tcur)); setTcur(o[(i + dir + o.length) % o.length].id); }
function fireGo() {
  const F = S.fire, D = S.decl; if (!F || !F.assign.size) return;
  const p = primaryOf(), order = [p, ...F.order.filter((t) => t !== p)];
  const entries = order.map((t, i) => ({ twist: i === 0 ? UI.twist : null, t, ids: [...F.assign].filter(([, x]) => x === t).map(([w]) => w), charge: D ? [...D.charge] : [], aim: D ? { ...D.aim } : {}, aimed: S.aim && t === F.tcur ? S.aim.loc : null }));
  // the committed attacks stay on the field (Section 14, K2): one per target (I8)
  const me = unit(F.unit); for (const e of entries) { const req = (F.pvt.get(e.t) || {}).req || { weapons: [] }; UI.mine.push({ a: me ? me.name : "", aid: F.unit, t: (tgtOf(e.t) || {}).name || "", tid: e.t, w: e.ids.map((id) => { const w = req.weapons.find((x) => x.id === id) || {}; return { n: w.name || id, tn: w.tn }; }) }); }
  S.script = { unit: F.unit, entries, i: 0, at: S.seq };
  send({ target: entries[0].t });
}
// The plan answers ONLY the questions that follow straight on from its own answers (`at` = the last question it answered; the engine numbers
// every question it asks). The engine asks "another target?" only while the unit has weapons left to split, so a plan that used every weapon
// gets no such question: without this check the plan stayed behind and answered that unit's NEXT target question, a turn later, with "hold
// fire" on its own (Daniel's bugs B10 and B15, 2026-11-22: "skip TAG ended my firing phase"; fixed 2026-11-24).
function scriptLive(r) {
  const sc = S.script;
  if (sc && sc.unit === r.unit && !r.error && S.seq === sc.at + 1) return true;
  S.script = null; return false;
}
// when the engine asks the declaration while Fire! is playing the plan, the page answers it from the plan
function scriptDecl(r) {
  const sc = S.script; if (!sc || !scriptLive(r)) return false;
  const e = sc.entries[sc.i];
  if (!e || e.t !== r.target) { S.script = null; return false; }
  sc.i++; sc.at = S.seq; send({ weapons: e.ids, charge: e.charge, aim: e.aim, ...(e.aimed ? { aimed: e.aimed } : {}), ...(e.twist != null ? { twist: e.twist } : {}) }); return true;
}
// THE FIRING ARCS (Daniel, 2026-11-27: "the active unit's firing arc dividing lines should be clearly marked on the map"): four lines from the
// active unit's hex along the grid rays at 60 and 120 degrees either side of where its torso faces (Core p.102: front 120 degrees, each side 60,
// rear 120), solid white between front and sides, amber between sides and rear; with a torso twist picked, the lines turn with it
const COMPASS = ["N", "NE", "SE", "S", "SW", "NW"], NB_OF = { N: 4, NE: 5, SE: 0, S: 1, SW: 2, NW: 3 };   // neighbours(l)[NB_OF[facing]] is the hex that way
function torsoIdx(u) { return (COMPASS.indexOf(u.facing) + (UI.twist != null ? UI.twist : u.twist || 0) + 12) % 6; }
function drawArcLines(layer) {
  const u = activeUnit(); if (!u || !u.hex || !S.board) return;
  const f = torsoIdx(u), uh = MV.unitHeight(), [x0, y0] = at(u.hex, uh);
  for (const [off, col] of [[1, "#fff"], [-1, "#fff"], [2, "#ffb000"], [-2, "#ffb000"]]) {
    const dir = NB_OF[COMPASS[(f + off + 12) % 6]], poly = [[x0, y0]]; let cur = u.hex;
    // ONE height all along the line (Daniel, 2026-11-28: "I just watched a firing arc line bounce off the ground"): each tile's own top made
    // the line rise and fall with the terrain, and at a low camera it dipped through it. It runs level at the unit's base height, and stops at
    // the first point the camera cannot place (behind it) instead of swinging across the screen.
    const lvl = MV.top(u.hex) + uh;
    for (let n = 0; n < 40; n++) { const nx = neighbours(cur)[dir]; if (!S.board.hexes[nx]) break; const q = at(nx, lvl - MV.top(nx)); if (q[0] < -9000) break; poly.push(q); cur = nx; }
    if (poly.length < 2) continue;
    const sw = sc(u.hex);
    // quieter (Daniel, 2026-11-29, P18 item 13: "firing-arc lines are too loud"): only these four edges of the side arcs, thin, with no dark halo
    el("polyline", { points: poly.map((q) => q.join(",")).join(" "), fill: "none", stroke: col, "stroke-width": 1.3 * sw, "stroke-dasharray": `${5 * sw} ${6 * sw}`, "stroke-opacity": ".55", "pointer-events": "none" }, layer);
  }
}
// THE MANUAL TORSO TWIST (Daniel, 2026-11-27): an amber arrow on the active unit's hex for each hexside it may twist to; tap one to twist that way
// for this turn's fire (the answer carries `twist`), tap it again for the automatic choice. The weapons that could not fire then are greyed.
function drawTwistArrows(layer) {
  const u = activeUnit(), D = S.decl; if (!u || !u.hex || !D || !D.req.twists) return;
  // THE SAME ARROWS AS THE TURN ARROWS (Daniel, 2026-12-01: "They should be using the same style of arrow used for facing changes"): one for each way the
  // torso may point, amber; the black one is where the torso points now (the body's own facing until one is chosen). Tap another to twist that way for this
  // turn's fire (the answer carries `twist`); tap the body's facing, when the torso is twisted, for the automatic choice again.
  const f0 = COMPASS.indexOf(u.facing), byFacing = {}, outOf = {};
  for (const tw of D.req.twists) { if (tw.flip) continue; const f = COMPASS[(f0 + tw.twist + 12) % 6]; if (!(f in byFacing)) { byFacing[f] = tw.twist; outOf[f] = tw.out || []; } }
  const cur = COMPASS[(f0 + (UI.twist != null ? UI.twist : 0) + 12) % 6];
  arrowRing(layer, u.hex, Object.keys(byFacing), cur, () => "#ffb000", (f) => {
    const t = byFacing[f]; UI.twist = t === 0 ? null : t;
    toast(UI.twist == null ? "Torso: automatic" : `Torso twisted ${UI.twist > 0 ? "right" : "left"}${outOf[f].length ? ` (${outOf[f].length} weapon${outOf[f].length > 1 ? "s" : ""} cannot bear)` : ""}`); redraw();
  }, true);
}
// THE TO-HIT BOX AND THE RANGE BOX (Daniel, 2026-11-27): the white to-hit number of an enemy sits on the RIGHT side of its placard, with the
// current range from the active unit in a box beside it. The to-hit box goes dim and dashed when the weapon in focus (or, with none in focus, every
// weapon) cannot reach that enemy, so a long shot no longer looks like a live one. Tap it for the line items, as before.
function drawTnPill(layer, u, x, y, k, cardH) {
  const F = S.fire, D = S.decl, w = D && D.rows.find((q) => q.id === D.focus), e = F.pvt.get(u.id), req = e && e.req, cur = u.id === F.tcur, me = activeUnit();
  let tn = null, live = false;
  // the BASE number, before any weapon's range band or own modifier (Daniel, 2026-11-28: with a short-range weapon in focus the box looked as if
  // no shot was possible); it dims only when no weapon at all can reach that enemy
  if (req) { tn = req.base_tn; live = req.weapons.some((q) => q.in_range && q.tn != null); }
  // two light boxes stacked on the placard's right edge, to-hit on top and range below (Daniel, 2026-11-28: "Anchor them to the right side of the
  // placard in a top/bottom configuration. They should be as bright as the units name, or use a light background to make them pop")
  const bw = 30 * k, gap = 2 * k, bh = Math.max(11 * k, (cardH - gap) / 2), dim = live ? "1" : ".6";
  const g = el("g", { style: "cursor:pointer", "data-tn-pill": u.id, opacity: dim }, layer);
  el("rect", { x, y, width: bw, height: bh, rx: 3 * k, fill: "#f4f7fa", stroke: cur ? "#ffb000" : "#0c0f13", "stroke-width": (cur ? 2 : 1.2) * k, "stroke-dasharray": live ? "" : `${3 * k} ${2 * k}` }, g);
  const tx = el("text", { x: x + bw / 2, y: y + bh / 2 + 4 * k, "text-anchor": "middle", "font-size": 12 * k, "font-weight": 800, fill: tn == null ? "#667" : "#0c0f13", "pointer-events": "none" }, g); tx.textContent = tn == null ? "-" : tn + "+";
  g.addEventListener("click", (ev) => { ev.stopPropagation(); if (u.id !== F.tcur) setTcur(u.id); else openInsp("To-hit", null, null, "a to-hit number"); });
  if (me && me.hex && u.hex) {
    const d = dist(me.hex, u.hex), ry = y + bh + gap, rb = el("g", { opacity: dim, "pointer-events": "none" }, layer);
    el("rect", { x, y: ry, width: bw, height: bh, rx: 3 * k, fill: "#cfe4f7", stroke: "#0c0f13", "stroke-width": 1.2 * k }, rb);
    const rt = el("text", { x: x + bw / 2, y: ry + bh / 2 + 3.6 * k, "text-anchor": "middle", "font-size": 10.5 * k, "font-weight": 800, fill: "#0c0f13" }, rb); rt.textContent = d + "h";
    const tt = el("title", {}, rb); tt.textContent = `${d} hex${d === 1 ? "" : "es"} from ${me.name}`;
  }
}
function drawTargets(layer) {
  const F = S.fire, D = S.decl, w = D && D.rows.find((x) => x.id === D.focus), T = fireTotals();
  for (const t of S.req.enemies) {
    const u = unit(t.id); if (!u || !u.hex) continue;
    const s = sc(u.hex), cur = F && t.id === F.tcur;
    el("polygon", { points: HP(u.hex, 0.95), fill: "#e07468", "fill-opacity": cur ? ".35" : ".18", stroke: "#e07468", "stroke-width": (cur ? 3.5 : 2) * s, "pointer-events": "none" }, layer);
    const e = F && F.pvt.get(t.id), req = e && e.req; let tn = null;
    if (req) tn = w ? (req.weapons.find((q) => q.id === w.id) || {}).tn : req.base_tn;
    if (F) { // the to-hit pill and the range box now sit on the enemy's placard (drawTnPill, called from drawUnits)
      const n = T.per.get(t.id);
      if (n) { const [cx, cy] = P(u.hex, -0.55, -0.8, MV.unitHeight()); el("circle", { cx, cy, r: 8 * s, fill: "#e07468", stroke: "#000", "stroke-width": 1 * s, "pointer-events": "none" }, layer); const nt = el("text", { x: cx, y: cy + 3.5 * s, "text-anchor": "middle", "font-size": 10 * s, "font-weight": 700, fill: "#000", "pointer-events": "none" }, layer); nt.textContent = n.n; }
    }
  }
}
// the number to hit, line by line (the pill beside a weapon, a target or in the info bar opens it)
const RANGE_MOD = { short: 0, medium: 2, long: 4 };
// range bands and firing arc for the weapon in focus: shaded = outside its arc, dashed = in its arc only after a torso twist / arm flip
// the weapon view in use: the declaration's, or the target question's preview (weapons first, so the arcs and bands can guide the pick)
function drawRings(layer) {
  const FV = S.decl;
  if (!O.rings || !FV) return;
  const me = unit(S.req.unit), w = FV.rows.find((x) => x.id === FV.focus);
  if (!me || !me.hex || !w || !w.ranges) return;
  const rg = w.ranges, col = BAND(), L = { short: "S", medium: "M", long: "L" };
  const inNow = new Set(w.arc || []), inTwist = new Set(w.arc_twist || []);
  for (const label of MV.order(Object.keys(S.board.hexes))) {
    const d = dist(me.hex, label); if (d === 0 || d > rg.long) continue;
    const s = sc(label);
    if (!inTwist.has(label)) { el("polygon", { points: HP(label, 0.98), fill: "#000", "fill-opacity": ".45", "pointer-events": "none" }, layer); continue; } // outside the weapon's arc
    if (!inNow.has(label)) el("polygon", { points: HP(label, 0.9), fill: "none", stroke: "#fff", "stroke-width": 1.2 * s, "stroke-dasharray": `${3 * s} ${3 * s}`, "pointer-events": "none" }, layer); // in arc only after a torso twist / arm flip
    const band = d <= rg.short ? "short" : d <= rg.medium ? "medium" : "long";
    const tooClose = rg.min && d < rg.min;
    el("polygon", { points: HP(label, 0.96), fill: tooClose ? "#888" : col[band], "fill-opacity": tooClose ? ".12" : band === "short" ? ".2" : band === "medium" ? ".14" : ".09", "pointer-events": "none" }, layer);
    if (O.cvd && (d === rg.short || d === rg.medium || d === rg.long)) { const [x, y] = at(label); const t = el("text", { x, y: y + 3 * s, "text-anchor": "middle", "font-size": 9 * s, "font-weight": 700, fill: col[band], "pointer-events": "none" }, layer); t.textContent = L[band]; }
  }
}
// the line from the attacker to the target with the range on it
function drawShotLine(layer, from, to, range) {
  const a = unit(from), t = tgtOf(to); if (!a || !t || !a.hex || !t.hex) return;
  const on = S.fire ? [...S.fire.assign.values()].includes(to) : S.decl && S.decl.sel.size > 0;
  // a hex target is outlined on the map (it has no placard)
  if (t.isHex) el("polygon", { points: HP(t.hex, 0.95), fill: "#e07468", "fill-opacity": on ? ".30" : ".15", stroke: "#e07468", "stroke-width": 3 * sc(t.hex), "pointer-events": "none" }, layer);
  const s = (sc(a.hex) + sc(t.hex)) / 2, uh = MV.unitHeight(), [x1, y1] = at(a.hex, uh), [x2, y2] = at(t.hex, uh);
  el("line", { x1, y1, x2, y2, stroke: "#e07468", "stroke-width": (on ? 2.6 : 1.8) * s, "stroke-opacity": on ? "1" : ".6", "stroke-dasharray": on ? "" : `${5 * s} ${4 * s}`, "pointer-events": "none" }, layer);
  const mx = (x1 + x2) / 2, my = (y1 + y2) / 2, txt = String(range ?? "") + "h", g = el("g", { "data-mine": -1, style: "cursor:pointer" }, layer);
  el("rect", { x: mx - (4 + txt.length * 3.5) * s, y: my - 8 * s, width: (8 + txt.length * 7) * s, height: 16 * s, rx: 8 * s, fill: "#000", stroke: "#e07468", "stroke-width": 1.2 * s }, g);
  const tx = el("text", { x: mx, y: my + 4 * s, "text-anchor": "middle", "font-size": 11 * s, "font-weight": 700, fill: "#fff", "pointer-events": "none" }, g); tx.textContent = txt;
}
// the attacks committed in this phase stay on the field (Section 14, K2): muted, unless the attacker or the target is the one selected
function drawMyAttacks(layer) {
  const focus = new Set([(activeUnit() || {}).id, UI.last && UI.last.kind === "unit" ? UI.last.id : -1, S.fire ? S.fire.tcur : -1]);
  UI.mine.forEach((m, i) => {
    const A = unit(m.aid), T = tgtOf(m.tid); if (!A || !T || !A.hex || !T.hex) return;
    const hi = focus.has(m.aid) || focus.has(m.tid), s = (sc(A.hex) + sc(T.hex)) / 2, uh = MV.unitHeight(), [x1, y1] = at(A.hex, uh), [x2, y2] = at(T.hex, uh), col = hi ? "#ffd400" : "#ffffff";
    const g = el("g", { "data-mine": i, style: "cursor:pointer" }, layer);
    el("line", { x1, y1, x2, y2, stroke: col, "stroke-width": 2.2 * s, "stroke-opacity": hi ? ".85" : ".25", "pointer-events": "none" }, g);
    const mx = (x1 + x2) / 2, my = (y1 + y2) / 2, txt = `\u25b8 ${m.w.length}`;
    el("rect", { x: mx - 14 * s, y: my - 8 * s, width: 28 * s, height: 16 * s, rx: 8 * s, fill: "#000", "fill-opacity": hi ? ".85" : ".4", stroke: col, "stroke-opacity": hi ? "1" : ".4", "stroke-width": 1.2 * s }, g);
    const tx = el("text", { x: mx, y: my + 4 * s, "text-anchor": "middle", "font-size": 10 * s, "font-weight": 700, fill: "#fff", "fill-opacity": hi ? "1" : ".5", "pointer-events": "none" }, g); tx.textContent = txt;
  });
}
function drawAim(layer) {
  if (!S.decl) return;
  for (const [wid, hex] of Object.entries(S.decl.aim)) { const s = sc(hex), [x, y] = at(hex); el("circle", { cx: x, cy: y, r: R * 0.6 * s, fill: "none", stroke: "#e07468", "stroke-width": 2.5 * s, "stroke-dasharray": `${4 * s} ${3 * s}`, "pointer-events": "none" }, layer); el("circle", { cx: x, cy: y, r: 3 * s, fill: "#e07468", "pointer-events": "none" }, layer); }
  if (S.decl.aimFor) for (const label of MV.order(Object.keys(S.board.hexes))) { const p = el("polygon", { points: HP(label), fill: "transparent", style: "cursor:crosshair", "data-aimhex": label }, layer); p.addEventListener("click", () => setAim(label)); }
}
HANDLERS.declaration = (r) => {
  S.sel = r.unit;
  if (scriptDecl(r)) return;
  S.decl = { req: r, rows: r.weapons, sel: new Set(), aim: {}, charge: new Set(r.weapons.filter((w) => w.charge).map((w) => w.name)), focus: (r.weapons.find((w) => w.in_range) || r.weapons[0] || {}).id, aimFor: null, bin: null, strike: 0, groups: [] };
  UI.last = isHexKey(r.target) ? { kind: "hex", l: hexOfKey(r.target) } : { kind: "unit", id: r.target };
  const me = unit(r.unit); if (me && me.hex && r.target_hex) look([me.hex, r.target_hex], 3);
};
const isDistant = (w) => (w.modes || []).some((m) => m.selected && /distant/i.test(m.label)) || /distant/i.test(w.mode || "");
// ---- the numbers of the fire phase
const oddsOf = (tn) => { if (tn == null) return null; let n = 0; for (let a = 1; a <= 6; a++) for (let b = 1; b <= 6; b++) if (a + b >= tn) n++; return n / 36; };
const wDamage = (w) => (w.damage || (w.ev != null && oddsOf(w.tn) ? w.ev / oddsOf(w.tn) : 0) || 0);
function heatIfFired() { const D = S.decl, r = D.req, h = S.fire ? fireTotals().heat : [...D.sel].reduce((a, id) => a + ((D.rows.find((w) => w.id === id) || {}).heat || 0), 0); return Math.max(0, r.heat + r.move_heat + h - r.dissipation); }
function declSheet() { if (S.fire) syncAssign(); redraw(); }
// the Strike button: the weapons worth their heat first (best damage per heat, up to a comfortable end-of-turn heat); pressed again, everything in range
// ALPHA STRIKE! (the third press): everything in range, and the torso twist that leaves the fewest weapons unable to bear
// WHAT CAN BEAR ON THE TARGET (Daniel, 2026-12-01: Strike picked a rear-mounted laser with no arc on the Hunchback, Alpha Strike! took every weapon): a weapon counts
// only when the target's hex is inside its firing arc as the unit stands (`now`) or with some torso twist / arm flip (`twisted`); a row with no arc list counts
function targetHexNow() { const D = S.decl, t = S.fire ? unit(S.fire.tcur) : null; return (t && t.hex) || (D && D.req.target_hex) || null; }
function bears(w, twisted) {
  const th = targetHexNow(), list = twisted ? (w.arc_twist || w.arc) : w.arc;
  return !th || !Array.isArray(list) || list.includes(th);
}
// THE THIRD TIER'S SECONDARY TARGETS (Daniel, 2026-12-01: "Third tier should look for the best secondary targets for all weapons that can't engage the primary target.
// If they don't have a firing solution they don't fire."): after the twist, every weapon the primary target did not take goes to the enemy where it is worth
// the most (expected damage, in the preview that already counts the secondary-target penalty), among those it can bear on, reach and see; a weapon with no
// such target stays off. The weapons put on a secondary target by this press are remembered, so the next press (back to Strike) takes them off again.
function dropAlphaSecondaries() { const F = S.fire; if (!F || !F.alphaSec) return; for (const id of F.alphaSec) F.assign.delete(id); F.alphaSec = null; }
async function alphaSecondaries() {
  const F = S.fire, D = S.decl; if (!F || !D) return;
  await refreshPreview(false);                                   // the primary is set now: the other targets are secondary (+1) and their rows say what each weapon can do there
  if (S.fire !== F || !S.decl) return;
  const th = UI.twist != null, taken = new Set(F.assign.keys()), picked = new Set(), others = S.req.enemies.map((e) => e.id).filter((t) => t !== F.tcur);
  F.alphaSec = new Set();
  for (const w of S.decl.rows) {
    if (taken.has(w.id) || w.jammed || S.decl.charge.has(w.name)) continue;
    let best = null;
    for (const t of others) {
      const e = F.pvt.get(t), tu = unit(t); if (!e || !e.req || !tu || !tu.hex) continue;
      const row = e.req.weapons.find((x) => x.id === w.id); if (!row || !row.in_range || row.tn == null || row.jammed) continue;
      const ar = F.arcs[w.id] || {}, list = th ? (ar.arc_twist || ar.arc) : ar.arc;
      if (Array.isArray(list) && !list.includes(tu.hex)) continue;       // no arc on that one
      const v = row.ev || 0; if (!best || v > best.v || (v === best.v && row.tn < best.tn)) best = { t, v, tn: row.tn };
    }
    if (best) { F.assign.set(w.id, best.t); F.alphaSec.add(w.id); picked.add(best.t); }
  }
  if (picked.size) { for (const t of picked) if (!F.order.includes(t)) F.order.push(t); toast(`Alpha Strike!!!: ${F.alphaSec.size} weapon${F.alphaSec.size > 1 ? "s" : ""} on ${picked.size} other target${picked.size > 1 ? "s" : ""}`); }
  redraw();
}
function alphaTwist() {
  const D = S.decl; if (!D || !D.req.twists) return;
  const usable = D.rows.filter((w) => w.in_range && !w.jammed && bears(w, true)), lost = (tw) => usable.filter((w) => tw.out.includes(w.id)).length;
  const best = D.req.twists.filter((t) => !t.flip).reduce((a, t) => (a == null || lost(t) < lost(a) ? t : a), null);
  UI.twist = best && best.twist !== 0 ? best.twist : null;
  D.sel.clear(); for (const w of usable) if (!(best && best.out.includes(w.id)) && !assignedElsewhere(w)) D.sel.add(w.id);
}
function strikePick(level) {
  const D = S.decl, r = D.req, usable = D.rows.filter((w) => w.in_range && !w.jammed && bears(w, false) && !D.charge.has(w.name) && !assignedElsewhere(w));
  D.sel.clear();
  if (level === 1) { usable.forEach((w) => D.sel.add(w.id)); return; }
  // heat the unit would end the turn with: NOT clamped at zero until the end, so spare heat sinks absorb weapon heat (Daniel, 2026-12-01 P18 item 14:
  // the old clamp threw spare dissipation away, so an Asymptote with room to spare picked 2 of its 4 medium lasers)
  let net = r.heat + r.move_heat - r.dissipation;
  for (const w of usable.slice().sort((a, b) => (b.ev || 0) / ((b.heat || 0) + 0.5) - (a.ev || 0) / ((a.heat || 0) + 0.5))) { if ((w.heat || 0) === 0 || Math.max(0, net + w.heat) <= 8) { D.sel.add(w.id); net += w.heat || 0; } }
}
async function setWeapons(extra) {
  const D = S.decl; if (!D) return;
  const aim = {}; for (const [k, v] of Object.entries(D.aim)) aim[k] = v;
  if (S.fire) {   // before the target is chosen: the settings belong to the unit; the answer is the whole preview again
    const F = S.fire, seq = S.seq, p = primaryOf(), keepSel = new Set(D.sel);
    const r = await query({ q: "set", unit: F.unit, target: F.tcur, hexes: F.hexes, ...(p != null ? { primary: p } : {}), charge: [...D.charge], aim, ...(S.aim ? { aimed: { [F.tcur]: S.aim.loc } } : {}), ...extra });
    if (seq !== S.seq || S.fire !== F) return;
    if (r.error) { D.req.error = r.error; declSheet(); return; }
    ingest(r); fireRebuild();
    for (const id of keepSel) { const w = S.decl && S.decl.rows.find((x) => x.id === id); if (!w || !w.in_range) S.decl && S.decl.sel.delete(id); else S.decl.sel.add(id); }
    declSheet(); return;
  }
  const r = await query({ q: "set", unit: D.req.unit, charge: [...D.charge], aim, ...extra });
  if (r.error) { D.req.error = r.error; declSheet(); return; }
  D.rows = r.weapons; for (const id of [...D.sel]) { const w = D.rows.find((x) => x.id === id); if (!w || !w.in_range) D.sel.delete(id); }
  declSheet();
}
function setAim(hex) { const D = S.decl; if (!D || !D.aimFor) return; D.aim[D.aimFor] = hex; D.aimFor = null; setWeapons({}); }

HANDLERS.physical = (r) => {
  S.sel = r.unit; physOpts(); UI.last = { kind: "unit", id: r.target };
  const me = unit(r.unit), t = unit(r.target); if (me && t && me.hex && t.hex) look([me.hex, t.hex], 3);
};

// ---- end phase (switches that matter for the expected heat)
HANDLERS.end_phase = (r) => {
  S.sel = r.unit;
  const e = r.equipment, h = r.heat;
  const jam = (e.jammed || []).map((j) => `<label class="sw"><input type="checkbox" data-act="sw-unjam" data-name="${esc(j.name)}" ${j.unjam ? "checked" : ""}> Try to clear the jam on ${esc(j.name)} next turn (it does not fire that turn)</label>`).join("");
  sheet(`<h3>${esc(r.name)}: before the Heat Phase</h3>${errLine(r)}<div class="msg">Expected heat at the end of the turn: <b class="${h.projected >= 14 ? "err" : h.projected >= 8 ? "warnt" : ""}">${h.projected}</b> (now ${h.now}, movement ${h.movement}, weapons ${h.weapons}, heat sinks take off ${h.sinks}).</div>
    ${e.coolant.pods ? `<div class="sw"><label>Coolant pods (${e.coolant.pods})</label><button class="sm" data-act="sw-cool" data-v="now">Use a pod now</button><button class="sm" data-act="sw-cool" data-v="hold">Hold them</button><button class="sm" data-act="sw-cool" data-v="auto">Automatic</button><span class="msg">now: ${e.coolant.mode}</span></div>` : ""}
    ${e.radical.live ? `<div class="sw"><label>Radical heat sinks</label><button class="sm ${e.radical.on ? "go" : ""}" data-act="sw-rad" data-v="1">On (needs ${e.radical.tn}+)</button><button class="sm ${e.radical.on ? "" : "go"}" data-act="sw-rad" data-v="0">Off</button></div>` : ""}
    ${jam}
    ${powerRow(e)}
    <div class="row"><button class="go" data-act="end-go">Continue</button></div>`);
};
// VOLUNTARY SHUTDOWN (Core p.105; engine pass 2026-11-24): shut down in this End Phase; a 'Mech shut down by choice stays down until
// its player asks for a restart in a later End Phase (heat checks apply).
function powerRow(e) {
  const p = e.power; if (!p) return "";
  if (p.shutdown && p.by_choice) return `<div class="sw"><label>Shut down by choice</label><button class="sm ${p.request === "on" ? "go" : ""}" data-act="sw-power" data-v="${p.request === "on" ? "" : "on"}">${p.request === "on" ? "&#10003; Restart this End Phase" : "Restart this End Phase"}</button></div>`;
  if (p.shutdown) return "";
  return `<div class="sw"><label>Power plant</label><button class="sm ${p.request === "off" ? "go" : ""}" data-act="sw-power" data-v="${p.request === "off" ? "" : "off"}">${p.request === "off" ? "&#10003; Shut down this End Phase" : "Shut down this End Phase"}</button><span class="msg">it stays down until you restart it</span></div>`;
}

// ---------------------------------------------------------------- what the pages show of a unit (the old dock's tabs, now in the inspector and the
// wings): its weapons, its armour as pips, its equipment switches
// the ammunition loaded for a weapon (Daniel, 2026-12-03): "Thunder x3 (24), Semi-guided x1 (8), Standard x2 (16)"; bins = the count of bins of that kind
const munName = (m) => { const t = String(m || "standard").replace(/_/g, " "); return t.charAt(0).toUpperCase() + t.slice(1); };
const ammoText = (w) => (w.ammo || []).map((a) => `${munName(a.munition)} &times;${a.bins} (${a.shots})`).join(", ");
const rangeText = (r) => (r ? `${r.min ?? "-"}/${r.short}/${r.medium}/${r.long}` : "?");
const dmgText = (w) => (w.damage ? w.damage : w.rack ? w.rack + " msl" : "-");
function weaponsTab(u) {
  const list = S.wlist[u.id] || [];
  if (!list.length) return '<div class="msg">No weapons listed.</div>';
  return `<table class="wt"><tr><th>Weapon</th><th>Loc</th><th>Dmg</th><th>Heat</th><th title="minimum / short / medium / long">Min/S/M/L</th></tr>${list.map((w) => `<tr><td>${esc(w.name)}${w.rear ? " (rear)" : ""}${w.ammo && w.ammo.length ? `<div class="msg">${ammoText(w)}</div>` : ""}</td><td>${esc([].concat(w.loc || []).map((l) => LOCAB[l] || l).join("/"))}</td><td>${esc(dmgText(w))}</td><td>${w.heat ?? ""}</td><td>${rangeText(w.ranges)}</td></tr>`).join("")}</table>${u.team === S.myTeam ? '<div class="msg">Modes and ammunition: long press a weapon in the Weapon Attack Phase.</div>' : '<div class="msg">An enemy unit: read only.</div>'}`;
}
// the armour silhouette: each location a box of pips, armour outside (white), structure inside (grey); lost points are red from the outside in
function armorTab(u) {
  const mx = S.maxLoc[u.id] || {}, locs = u.locs || {};
  const box = (loc) => {
    const v = locs[loc]; if (!v) return "<div></div>";
    const m = mx[loc] || v, per = Math.max(1, Math.ceil(Math.max(m[0], m[1] || 0, m[2]) / 14));
    const pips = (now, max, cls) => { const n = Math.ceil(max / per), have = Math.ceil(now / per); return Array.from({ length: n }, (_, i) => `<i class="${i < n - have ? "r" : cls}"></i>`).join(""); };
    return `<div class="loc ${v[3] ? "dead" : ""}"><b>${LOCAB[loc] || loc}</b><div class="pips" title="armour ${v[0]}/${m[0]}">${pips(v[0], m[0], "")}</div><div class="pips" title="structure ${v[2]}/${m[2]}">${pips(v[2], m[2], "s")}</div>${m[1] > 0 ? `<div class="pips rear" title="rear armour ${v[1]}/${m[1]}">${pips(v[1], m[1], "")}</div>` : ""}<span>${v[3] ? "gone" : v[0] + "/" + v[2]}${v[1] ? ` (r ${v[1]})` : ""}</span></div>`;
  };
  const per = Math.max(1, Math.ceil(Math.max(...Object.values(mx).map((m) => Math.max(m[0], m[1] || 0, m[2])), 1) / 14));
  return `<div class="sil"><div></div><div></div>${box("Head")}<div></div><div></div>${box("Left Arm")}${box("Left Torso")}${box("Center Torso")}${box("Right Torso")}${box("Right Arm")}<div></div>${box("Left Leg")}<div></div>${box("Right Leg")}<div></div></div><div class="msg">Top row = front armour, middle = structure, bottom (torsos) = rear armour; red = lost; one pip is up to ${per} point${per > 1 ? "s" : ""} (hover for the numbers). Numbers: armour / structure, rear armour in brackets.</div>`;
}
function equipBody(u) {
  const e = eq(u), mine = u.team === S.myTeam; if (!mine) return '<div class="msg">The switches of an enemy unit are not yours to set.</div>';
  const headAmmo = ((S.critNames[u.id] || {}).Head || []).some((n) => /ammo/i.test(n));
  const rows = [];
  rows.push(`<div class="sw"><label>Heat sinks off</label><button class="sm" data-act="sw-sinks" data-d="-1">&minus;</button><b>${e.sinks.off}</b> of ${e.sinks.working}<button class="sm" data-act="sw-sinks" data-d="1">+</button><button class="sm" data-act="sw-sinks" data-d="auto">Automatic</button><span class="msg">${e.sinks.chosen ? "set by you" : "automatic"}</span></div>`);
  if (e.coolant.pods) rows.push(`<div class="sw"><label>Coolant pods (${e.coolant.pods})</label>${["auto", "hold", "now"].map((m) => `<button class="sm ${e.coolant.mode === m ? "on" : ""}" data-act="sw-cool" data-v="${m}">${m === "auto" ? "Automatic" : m === "hold" ? "Hold" : "Use when heat is expected"}</button>`).join("")}</div>`);
  if (e.radical.has) rows.push(`<div class="sw"><label>Radical heat sinks</label><button class="sm ${e.radical.on ? "on" : ""}" data-act="sw-rad" data-v="${e.radical.on ? 0 : 1}">${e.radical.on ? "On" : "Off"}</button><span class="msg">${e.radical.live ? "works on " + e.radical.tn + "+" : "destroyed"}</span></div>`);
  if (e.boost.has) rows.push(`<div class="sw"><label>MASC / supercharger</label><span class="msg">chosen with the destination: hexes that need them are tinted orange on the move screen (next roll ${e.boost.tn}+)</span></div>`);
  for (const a of e.ams || []) rows.push(`<div class="sw"><label>${esc(a.name)}</label><button class="sm ${a.off ? "" : "on"}" data-act="sw-ams" data-id="${a.id}">${a.off ? "Off" : "On"}</button></div>`);
  { const pr = powerRow(e); if (pr) rows.push(pr); }   // voluntary shutdown: set any time, done in the next End Phase (p.105)
  if (e.blue_shield.has) rows.push(`<div class="sw"><label>Blue Shield</label><button class="sm ${e.blue_shield.on ? "on" : ""}" data-act="sw-blue" data-v="${e.blue_shield.on ? 0 : 1}">${e.blue_shield.on ? "On" : "Off"}</button></div>`);
  for (const j of e.jammed || []) rows.push(`<div class="sw"><label>${esc(j.name)} jammed</label><button class="sm ${j.unjam ? "on" : ""}" data-act="sw-unjam1" data-name="${esc(j.name)}">${j.unjam ? "Clear it next turn" : "Leave it"}</button></div>`);
  for (const c of e.capacitors || []) rows.push(`<div class="sw"><label>${esc(c.name)} capacitor</label><button class="sm ${c.charge ? "on" : ""}" data-act="sw-cap" data-name="${esc(c.name)}">&#9889; ${c.charge ? "Charge" : "Fire normally"}</button></div>`);
  rows.push(`<div class="sw"><label>Auto eject</label><span class="msg">Ejection is not built yet. ${headAmmo ? '<b class="warnt">&#9888; This unit carries ammunition in the head and auto eject is off.</b>' : ""}</span></div>`);
  return rows.join("") + '<div class="msg">A switch stays as you set it and counts from the next Heat Phase. Switches can be set while a question is waiting.</div>';
}
async function setSwitch(sw, uid) {
  const id = uid ?? S.sel, r = await query({ q: "switches", unit: id, switches: sw });
  if (r.error) { toast(r.error); return null; }
  const u = unit(id); if (u) u.equipment = r.equipment;
  if (S.req && S.req.kind === "end_phase") S.req.equipment = r.equipment;
  if (S.req && S.req.kind === "end_phase") HANDLERS.end_phase(S.req);
  chrome();
  return r.equipment;
}

// ---------------------------------------------------------------- ONE PRESS SYSTEM for every control: tap, long press (500 ms), hold (Commit,
// 650 ms with a fill that shows the progress), flick (a quick drag on a wing tab, a wing's grip or the inspector's header)
let press = null;
const HOLD_MS = 650;
document.addEventListener("pointerdown", (e) => {
  const t = e.target.closest("[data-act]");
  if (UI.menu && !e.target.closest("#menu") && !(t && t.dataset.act === "menu")) { UI.menu = false; drawMenu(); }
  if (!t || t.closest("svg")) return;
  if (MAPBUSY()) { press = null; return; }   // the camera is being moved: the weapons wait until it is done
  press = { el: t, x: e.clientX, y: e.clientY, t0: performance.now(), long: false, moved: false, id: e.pointerId };
  if (t.dataset.hold) { if (t.disabled) { press = null; return; } const f = t.querySelector(".fill"), T0 = performance.now();
    const step = () => { if (!press || press.el !== t) { if (f) f.style.width = "0"; return; } const p = Math.min(1, (performance.now() - T0) / HOLD_MS); if (f) f.style.width = p * 100 + "%";
      if (p >= 1) { press.long = true; if (f) f.style.width = "0"; press = null; act(t, "hold"); return; } requestAnimationFrame(step); };
    requestAnimationFrame(step); return; }
  press.timer = setTimeout(() => { if (press && !press.moved && press.el === t) { press.long = true; act(t, "long"); } }, LONG_MS);
});
document.addEventListener("pointermove", (e) => { if (!press || e.pointerId !== press.id) return; if (!press.moved && Math.hypot(e.clientX - press.x, e.clientY - press.y) > HOLD_SLOP) { press.moved = true; clearTimeout(press.timer); } });
document.addEventListener("pointerup", (e) => {
  if (!press || e.pointerId !== press.id) return; const p = press; press = null; clearTimeout(p.timer);
  if (p.el.dataset.hold) { if (!p.long) act(p.el, "tap"); return; }
  if (p.long) return;
  const dx = e.clientX - p.x, dy = e.clientY - p.y, dt = performance.now() - p.t0;
  if (p.moved) { const fl = p.el.dataset.flick ? p.el : p.el.parentElement && p.el.parentElement.closest("[data-flick]"); if (fl && dt < 700) act(fl, "flick", { dx, dy }); return; }
  act(p.el, "tap");
});
document.addEventListener("pointercancel", () => { if (press) { clearTimeout(press.timer); press = null; } });
// a keyboard activation (Enter, Space: a click with no pointer) is a tap, or the hold for Commit
document.addEventListener("click", (e) => { if (e.detail !== 0) return; const t = e.target.closest("[data-act]"); if (t && !t.closest("svg")) act(t, t.dataset.hold ? "hold" : "tap"); });
document.addEventListener("contextmenu", (e) => { if (e.target.closest("#app")) e.preventDefault(); });
document.addEventListener("change", (e) => { const t = e.target; if (t.dataset && t.dataset.act === "sw-unjam") sendUnjam(); });
function sendUnjam() { const names = [...document.querySelectorAll('[data-act="sw-unjam"]')].filter((c) => c.checked).map((c) => c.dataset.name); setSwitch({ unjam: names }, S.req ? S.req.unit : S.sel); }
// a touch on the uncovered map while the inspector is open ONLY closes it (no move, no target)
$("icatch").addEventListener("pointerdown", (e) => { e.preventDefault(); e.stopPropagation(); UI.insp.open = 0; chrome(); });
function act(t, kind, info = {}) {
  const d = t.dataset, a = d.act, D = S.decl, k = phaseKey(), side = d.side;
  switch (a) {
    // ---- the title line and the panels
    case "cfm": {
      let a = S.cfm; const bp = S.cfmBoost;
      // the system the player picked (a choice exists only when the move needs one of two): named in the answer
      if (d.v === "1" && a && bp && bp.need < bp.systems.length) { const pick = document.querySelector('#ask input[name="bsel"]:checked'); a = { ...a, boost: pick ? [pick.value] : [] }; }
      S.cfm = null; S.cfmBoost = null; ask("");
      if (d.v === "1" && a) { S.cfmGo = true; commitMove(a); S.cfmGo = false; } return;
    }
    case "reset-controls": resetControls(); UI.menu = false; drawMenu(); return;
    case "menu": if (kind === "long") openInsp("Options", null, null, "a long press on Menu"); else { UI.menu = !UI.menu; drawMenu(); layoutPanels(); } return;
    case "rec": TT.toggle(); return;   // the REC layer (tt_layer.js); the old card list (timeTravelCard) is kept for the branch test until meddling replaces it
    case "branch": $("card").style.display = "none"; branchFrom(+d.at); return;
    case "fwd-child": UI.menu = false; drawMenu(); forwardToChild(); return;
    case "back-parent": UI.menu = false; drawMenu(); backToParent(); return;
    case "step": stepStrip(d.team, +d.d); break;
    case "chip": { const id = +d.u, u = unit(id); if (!u) return; if (kind === "long") { openInsp("Unit", u.hex, id, `${u.name} in the strip`); return; } chipTap(id); return; }
    case "inspect": if (UI.insp && UI.insp.open) { UI.insp.open = 0; chrome(); return; }   // a second press closes it (prompt 2.2)
      if (UI.last) { const L = UI.last; openInsp(L.kind === "unit" ? "Unit" : "Hex", L.kind === "unit" ? (unit(L.id) || {}).hex : L.l, L.kind === "unit" ? L.id : null, "the Last line"); } return;
    case "report": UI.menu = false; toggleReport(); return;
    case "report-close": closeReport(); return;
    case "card-close": $("card").style.display = "none"; return;
    // ---- the action buttons
    case "mpw": {
      const u = activeUnit(); if (!u || !S.req) return;
      if (kind === "long") { openInsp(k === "move" ? "Move" : "Heat", null, u.id, "the MP / heat display"); return; }
      if (k === "fire") { const e = eq(u), h = fireHeatParts(); if (h.gen > h.diss && e.coolant && e.coolant.pods) setSwitch({ coolant: e.coolant.mode === "now" ? "auto" : "now" }, u.id).then(() => chrome()); else toast("Hold for the Heat tab"); return; }
      if (k !== "move") { toast("Hold for the Heat tab"); return; }
      if (S.mv && S.mv.jump > 0 && !standing()) { S.jumpPref[S.mv.unit] = !jumpOn(); clearPlan(); moveIntro(); redraw(); toast(jumpOn() ? "Jump: only the jumps are lit" : "Back on the ground: walking and running"); return; }
      toast(S.mv && S.mv.jump > 0 ? "Stand up first to jump" : "Hold for more moves"); return; }
    case "more": openInsp(k === "fire" ? "Weapons" : k === "phys" ? "Attack" : k === "end" ? "Heat" : "Move", null, (activeUnit() || {}).id, "the ⋯ button"); return;
    case "standup": if (standing()) { S.standOn = !S.standOn; if (!S.standOn) { clearPlan(); } toast(S.standOn ? `Stand up: a Piloting roll of ${S.req.tn}+ first` : "Stays prone"); redraw(); } return;
    case "commit":
      if (kind === "hold") { commitNow(); return; }
      // a tap: the warning pops up just above the Commit button with the choices (Daniel, 2026-11-28 / 2026-12-02), Go there or hold the button
      { const c = commitState();
        if (c.warn && moving() && (S.dest || S.attackSel) && !standing()) { moveLuck().then((m) => { if (m && (m.luck.length || m.boost)) { confirmMove(m.ans, m.luck, m.boost); layoutPanels(); } else toast(`Hold to commit. ⚠ ${warnText()}`); }); return; }
        toast(c.warn ? `Hold to commit. ⚠ ${warnText()}` : "Hold to commit"); }
      return;
    case "undo": undo(); return;
    case "clear": clearAll(); return;
    // ---- the attack boxes
    case "wb": case "tn": { const w = D && D.rows.find((x) => x.id === +d.w); if (!w) return;
      if (kind === "long") { UI.focusW = w.id; D.focus = w.id; openInsp(a === "tn" ? "To-hit" : "Weapons", null, (activeUnit() || {}).id, a === "tn" ? "a to-hit number" : "a weapon"); redraw(); return; }
      toggleWeapon(w); return; }
    case "pb": case "ptn": if (kind === "long") { openInsp(a === "ptn" ? "To-hit" : "Attack", null, (activeUnit() || {}).id, a === "ptn" ? "a to-hit number" : "an attack"); return; } togglePhys(d.key); redraw(); return;
    case "ctx": ctxAct(d); return;
    // ---- wings and the inspector
    case "edge": if (kind === "tap" || (kind === "flick" && (side === "L" ? info.dx > 20 : info.dx < -20))) { UI.wing[side] = 1; UI.insp.open = 0; } break;
    case "wclose": UI.wing[side] = kind === "tap" && UI.wing[side] === 2 ? 1 : 0; if (!UI.wide && kind === "flick" && (side === "L" ? info.dx > 30 : info.dx < -30)) UI.wing[side] = 2; break;
    case "wmore": if (kind === "tap" || (kind === "flick" && (side === "L" ? info.dx > 20 : info.dx < -20))) UI.wing[side] = 2; else if (kind === "flick") UI.wing[side] = 0; break;
    case "wtab": (UI.wtab[k] || UI.wtab.move)[side] = d.tab; break;
    case "whead": if (kind === "flick" && Math.abs(info.dy) > 30 && Math.abs(info.dy) > Math.abs(info.dx)) { const w = UI.wtab[k] || UI.wtab.move, i = TABS.indexOf(w[side]); w[side] = TABS[(i + (info.dy > 0 ? -1 : 1) + TABS.length) % TABS.length]; } break;
    case "selcard": { const id = UI.last && UI.last.kind === "unit" ? UI.last.id : (activeUnit() || {}).id, u = unit(id); if (kind === "long" && u) { openInsp("Unit", u.hex, id, "the unit card"); return; } UI.selOpen = !(UI.selOpen != null ? UI.selOpen : UI.wide); break; }
    case "itab": UI.insp.tab = d.tab; if (d.tab !== "Actions") UI.insp.sub = null; break;
    case "ictx": { const id = +d.u, x = unit(id); if (!x) return; UI.insp.uid = id; UI.last = { kind: "unit", id }; if (S.fire && S.req.enemies.some((e) => e.id === id)) setTcur(id); break; }
    case "iclose": UI.insp.open = 0; break;
    case "ihead": if (kind === "flick") { if (info.dy > 30) UI.insp.open = 2; else if (info.dy < -30) UI.insp.open = 0; } break;
    // ---- page actions
    case "opt": optAct(d); break;
    case "wl": UI.wl = d.v; setPref("wl", d.v); UI.menu = false; break;
    case "options": UI.menu = false; openInsp("Options", null, null, "the menu"); return;
    // ---- the questions' own buttons (the question box, cards)
    case "stand": send({ stand: d.v === "1" }); return;
    case "boost": send({ use: d.v === "1" }); return;
    case "jump-boost": send({ use: d.v === "1" }); return;
    case "spot": ask(""); spotToggle(d.t == null || d.t === "" ? null : isHexKey(d.t) ? d.t : +d.t); return;
    case "spot-ok": ask(""); return;
    case "tag": send(d.id === "" ? { target: null } : { target: +d.id, aim: d.aim }); return;
    case "eject-go": $("card").style.display = "none"; if (S.req && S.req.kind === "movement") send({ eject: true }); return;
    case "end-go": send({}); return;
    case "atk-pick": { const list = S.mv.attacks.filter((x) => x.target === S.attackTarget); chooseAttack(list[+d.i]); return; }
    // weapons: modes, rates, capacitors, ammunition feeds, the distant aim, Strike
    case "mode-w": { const w = D.rows.find((x) => x.id === +d.w), i = w.modes.findIndex((m) => m.selected), next = w.modes[(i + 1) % w.modes.length]; setWeapons({ modes: { [w.id]: next.label } }); return; }
    case "rate-w": { const w = D.rows.find((x) => x.id === +d.w), i = w.rates.findIndex((m) => m.selected), next = w.rates[(i + 1) % w.rates.length]; setWeapons({ shots: { [w.id]: next.shots } }); return; }
    case "charge-w": { const w = D.rows.find((x) => x.id === +d.w); D.charge.has(w.name) ? D.charge.delete(w.name) : (D.charge.add(w.name), D.rows.filter((x) => x.name === w.name).forEach((x) => unassign(x))); setWeapons({}); return; }
    case "bin-pick": setWeapons({ bins: { [+d.w]: d.b === "" ? null : +d.b } }); return;
    case "aim-w": D.aimFor = D.aimFor ? null : +d.id; redraw(); return;
    case "strike": { const lv = D.strike % 3; dropAlphaSecondaries(); strikePick(lv === 2 ? 1 : lv); if (lv === 2) alphaTwist(); D.strike++; afterAssign(); if (lv === 2 && S.fire) alphaSecondaries(); return; }
    // the equipment switches
    case "sw-cool": setSwitch({ coolant: d.v }, d.u != null ? +d.u : undefined); return;
    case "sw-rad": setSwitch({ radical: d.v === "1" }, d.u != null ? +d.u : undefined); return;
    case "sw-boost": setSwitch({ boost: d.v === "1" }); return;
    case "sw-blue": setSwitch({ blue_shield: d.v === "1" }); return;
    case "sw-power": setSwitch({ power: d.v || null }); return;
    case "sw-ams": { const u = unit(S.sel), off = (eq(u).ams || []).filter((x) => (x.id === +d.id ? !x.off : x.off)).map((x) => x.id); setSwitch({ ams_off: off }); return; }
    case "sw-unjam1": { const u = unit(S.sel), names = (eq(u).jammed || []).filter((x) => (x.name === d.name ? !x.unjam : x.unjam)).map((x) => x.name); setSwitch({ unjam: names }); return; }
    case "sw-cap": { const u = unit(S.sel), names = (eq(u).capacitors || []).filter((x) => (x.name === d.name ? !x.charge : x.charge)).map((x) => x.name); setSwitch({ charge: names }); return; }
    case "sw-sinks": { const u = unit(S.sel), e = eq(u); if (d.d === "auto") setSwitch({ sinks_off: null }); else setSwitch({ sinks_off: Math.max(0, Math.min(e.sinks.working, e.sinks.off + +d.d)) }); return; }
    // the menu and the options
    case "look": O.look = d.v; setPref("look", d.v); applyLook(); break;
    case "cvd": O.cvd = !O.cvd; setPref("cvd", O.cvd ? "1" : "0"); break;
    case "atk": O.atk = !O.atk; setPref("atk", O.atk ? "1" : "0"); break;
    case "dice": O.dice = !O.dice; setPref("dice", O.dice ? "1" : "0"); if ($("report").firstChild) renderReport(); break;
    case "rings": O.rings = !O.rings; setPref("rings", O.rings ? "1" : "0"); break;
    case "labels": O.labels = !O.labels; setPref("labels", O.labels ? "1" : "0"); if (S.board) buildMap(); break;
    case "t3": { const k2 = d.k; if (k2 === "bevel") setPref("t_bevel", t3get().bevel ? "0" : "1"); else setPref("t_" + k2, String(t3next(k2))); MV.setting(t3get()); break; }
    case "view3d": { UI.menu = false; const want = MV.mode === "3d" ? "top" : "3d";
      MV.setMode(want, t3get()).then((got) => { setPref("view", got); if (want === "3d" && got !== "3d") showCard("<b>The tabletop view needs WebGL</b><div class=\"msg\">This browser or device could not start it, so the flat map stays.</div>"); redraw(); refocus(); }); return; }
    case "lab":
      // an online game: the connection lives in the lobby tab, so the way to it is to switch to that tab; this page stays and goes on
      if (ONL && !S.over) { try { window.opener.focus(); } catch (e) { /* no opener */ } UI.menu = false; drawMenu(); showCard('<b>The game goes on here</b><div class="msg">An online game is not left from this page. Switch to the lobby tab to reach the Lab; this page stays open, and the lobby can bring it back if it is closed.</div>'); return; }
      location.href = "index.html"; return;
    case "save-file": UI.menu = false; drawMenu(); saveToFile(); return;
    case "online-info": return;
    case "online-log": onlineLogDownload(); return;
    case "online-reconnect": UI.menu = false; drawMenu(); window.onlineConnectDialog(ONL.peer, { only: ONL.role === "host" ? "host" : "join", title: "Reconnect" }); return;
    case "online-leave": UI.menu = false; drawMenu(); if (confirm("Leave the online game? The other player is told the connection closed.")) { ONL.peer.close(); location.href = "index.html"; } return;
    case "get-results": getResults(); return;
    case "watch-replay": watchReplay(); return;
    default: return;
  }
  redraw();
}
// WASD PANS THE MAP on a PC (Daniel, 2026-11-29, P18 item 7): the keys held move the camera smoothly, W up the screen, S down, A left, D right
const WASD = new Set(); let wasdRaf = 0;
function wasdStep() {
  wasdRaf = 0; if (!WASD.size) return;
  const dx = (WASD.has("a") ? 1 : 0) - (WASD.has("d") ? 1 : 0), dy = (WASD.has("w") ? 1 : 0) - (WASD.has("s") ? 1 : 0), I = UI.ins, r = $("map").getBoundingClientRect();
  if (dx || dy) MV.panBy(dx * 11, dy * 11, r.left + I.l + (r.width - I.l - I.r) / 2, r.top + I.t + (r.height - I.t - I.b) / 2);   // the ground follows: A pulls the map right, so the view moves left
  wasdRaf = requestAnimationFrame(wasdStep);
}
const typing = (e) => e.target && /^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName) || (e.target && e.target.isContentEditable);
document.addEventListener("keydown", (e) => {
  if (!e.ctrlKey && !e.metaKey && !e.altKey && !typing(e) && /^[wasd]$/i.test(e.key)) { WASD.add(e.key.toLowerCase()); if (!wasdRaf) wasdRaf = requestAnimationFrame(wasdStep); e.preventDefault(); return; }
});
document.addEventListener("keyup", (e) => { WASD.delete(e.key.toLowerCase()); });
window.addEventListener("blur", () => WASD.clear());
document.addEventListener("keydown", (e) => {
  if (e.key !== "Escape") return;
  if ($("report").style.display === "block") { closeReport(); return; }
  if ($("card").style.display === "block") { $("card").style.display = "none"; return; }
  if (UI.menu) { UI.menu = false; drawMenu(); return; }
  if (UI.insp.open) { UI.insp.open = 0; chrome(); return; }
  if (!UI.wide && (UI.wing.L || UI.wing.R)) { UI.wing = { L: 0, R: 0 }; chrome(); return; }
  undo();
});
// the strips' arrows (C1, E2): the enemy's step the target in the attack phases and the Last line in Movement; yours step through the units
// not yet done (the movers to choose from; in the other phases the engine asks each unit in turn, so they step the Last line)
function stepStrip(team, dir) {
  const k = phaseKey();
  if (team === "f") {
    const list = S.units.filter((u) => u.team !== S.myTeam && !u.destroyed && u.hex); if (!list.length) return;
    if (S.fire) { cycleTcur(dir); return; }
    if (k === "phys") { const ids = [...new Set(physOpts().map((o) => o.target))]; if (ids.length) { const i = Math.max(0, ids.indexOf(physTarget())); physSetTarget(ids[(i + dir + ids.length) % ids.length]); } return; }
    const cur = UI.last && UI.last.kind === "unit" ? UI.last.id : null, i = list.findIndex((u) => u.id === cur), n = list[(i + dir + list.length) % list.length];
    UI.last = { kind: "unit", id: n.id }; if (n.hex) MV.centreOn(n.hex); return;
  }
  if (S.req && S.req.kind === "move_order") { const c = S.cands, i = Math.max(0, c.indexOf(S.sel)); selectMover(c[(i + dir + c.length) % c.length]); return; }
  const list = S.units.filter((u) => u.team === S.myTeam && !u.destroyed && !doneNow(u)); if (!list.length) return;
  const cur = UI.last && UI.last.kind === "unit" ? UI.last.id : (activeUnit() || {}).id, i = list.findIndex((u) => u.id === cur), n = list[(i + dir + list.length) % list.length];
  UI.last = { kind: "unit", id: n.id }; if (n.hex) MV.centreOn(n.hex);
}
// a tap on a chip (either strip), a placard or a unit on the map (H1, L2)
function chipTap(id) {
  const u = unit(id); if (!u) return;
  if (S.fire && S.req.enemies.some((e) => e.id === id)) { UI.cyc = null; UI.pickHex = null; setTcur(id); return; }
  if (S.req && S.req.kind === "physical" && physSetTarget(id)) { redraw(); return; }
  if (S.req && S.req.kind === "move_order" && S.cands.includes(id)) { UI.last = { kind: "unit", id }; selectMover(id); return; }
  UI.last = { kind: "unit", id };
  UI.view = id;                                                             // the Unit and Weapons pages follow the unit last tapped
  if (UI.insp && UI.insp.open && UI.insp.uid != null) UI.insp.uid = id;     // and so does an open inspector
  if (u.team !== S.myTeam && u.hex) MV.centreOn(u.hex);
  redraw();
}
function ctxAct(d) {
  if (d.do === "aimed") { UI.aimOpen = true; redraw(); return; }
  if (d.do === "aimloc") { S.aim = S.aim && S.aim.loc === d.loc ? null : { loc: d.loc }; setWeapons({}); return; }
  if (d.do === "charge" || d.do === "dfa") {
    const id = +d.u, kind = d.do, list = S.mv.attacks.filter((a) => a.target === id && a.kind === kind);
    if (S.attackSel && S.attackSel.kind === kind && S.attackSel.target === id) { S.attackSel = null; S.attackTarget = null; S.path = null; S.rolls = null; redraw(); return; }
    S.attackTarget = id; S.way = []; S.wrIdx = null; S.backOn = false; S.backs = []; S.dest = null;
    const best = list.reduce((x, y) => (y.mp < x.mp ? y : x), list[0]); chooseAttack(best);
    toast(`${kind === "charge" ? "Charge" : "Death from above"} on ${unit(id).name}: to hit ${best.tn}+, ${best.damage} damage, you take ${best.self_damage}. The black hexes are the other places to stop. Hold Commit.`);
  }
}
function optAct(d) {
  const k = d.k;
  if (k === "jump") { S.jumpPref[S.mv.unit] = !jumpOn(); clearPlan(); moveIntro(); return; }
  if (k === "back") { S.backOn = !S.backOn; if (S.backOn) { S.facingHand = false; toast("Back up: tap the hex to back into (walking points only)"); } refreshBack(); return; }
  if (k === "mode") { S.mode = d.m; const os = destOpts().filter((x) => x.mode === S.mode); if (!os.some((x) => x.facing === S.facing)) S.facing = os[0].facing; loadPath(); return; }
  if (k === "drop") { S.drop = !S.drop; return; }
  if (k === "careful") { send({ stand: true, careful: true }); return; }
  if (k === "eject") { showCard(`<b>Eject?</b><div class="msg">The MechWarrior ejects instead of moving and lands behind the 'Mech (a piloting roll; a hard landing costs hits). The 'Mech is abandoned and out of the battle. This cannot be undone.</div><div class="row"><button class="go" data-act="eject-go">Eject</button><button data-act="card-close">Stay in the cockpit</button></div>`); return; }
  if (k === "lim") { const u = activeUnit(); UI.lim[u.id] = Math.max(0, heatLimit(u) + +d.d); return; }
  if (k === "tgtunit") { UI.insp.open = 0; chipTap(+d.u); return; }
  if (k === "tgthex") { UI.insp.open = 0; if (S.fire) setTcur("hex:" + d.l); else toast("A hex is targeted in the fire phase: pick it there"); chrome(); return; }
  if (k === "moveto") { UI.insp.open = 0; pickDest(d.l); return; }
}
function warnText() { const k = phaseKey(); if (k === "fire") return `the plan ends the turn at heat ${fireHeatParts().end}, above the limit ${heatLimit(activeUnit())}`; if (S.attackSel) return "a charge or death from above cannot be taken back"; const o = S.dest ? optNow() : null; return [standing() && S.standOn ? `standing needs ${S.req.tn}+` : "", ...(o ? hazardList(o) : []), ...(o && (o.boost || 0) > 0 ? ["needs MASC / supercharger"] : [])].filter(Boolean).join("; "); }
async function commitNow() {
  const r = S.req; if (!r) return; const k = phaseKey();
  if (r.kind === "deploy") { if (S.dp && S.dp.hex) send({ hex: S.dp.hex, facing: S.dp.facing }); return; }
  if (k === "end") { send({}); return; }
  if (k === "fire") { if (S.fire) { if (S.fire.assign.size) fireGo(); else send({ target: null }); return; } if (S.decl) { if (S.decl.sel.size) send({ weapons: [...S.decl.sel], charge: [...S.decl.charge], aim: { ...S.decl.aim }, ...(UI.twist != null ? { twist: UI.twist } : {}) }); else send({ weapons: [] }); } return; }
  if (k === "phys") { UI.done.add(r.unit); physCommit(); return; }
  if (r.kind === "move_order" && (!S.mv || (S.pstand && !S.dest && !S.attackSel))) { send({ unit: S.sel }); return; }   // nothing planned (a prone unit with no plan): choose it, and its own questions follow
  if (!moving() && !standing()) return;
  if (standing() && !S.standOn) { send(S.prone && S.prone.facing ? { stand: false, facing: S.prone.facing } : { stand: false }); return; }
  if (S.attackSel) { const bp = boostPlan(S.attackSel); if (bp) { confirmMove({ attack: S.attackSel }, [], bp); return; } commitMove({ attack: S.attackSel }); return; }
  if (!S.dest) { commitMove({ stay: true }); return; }
  const m = await moveLuck(); if (!m) return;
  if ((m.luck.length || m.boost) && !S.cfmGo) { confirmMove(m.ans, m.luck, m.boost); return; }
  S.cfmGo = false; commitMove(m.ans);
}
// The planned move as an answer, with what leaves it to luck (the piloting rolls and hazards) and the MASC / supercharger it needs. Null when
// the plan changed while the route was being asked for.
async function moveLuck() {
  const o = S.attackSel ? S.attackSel : S.dest ? optNow() : null;
  const ans = S.attackSel ? { attack: S.attackSel } : { hex: S.dest, facing: S.facing, mode: S.mode, ...(S.way.length ? { waypoints: S.way.slice(), backs: S.backs.slice(), back_reach: S.backOn } : {}) };
  let rolls = S.rolls || [];
  if (!S.attackSel && S.way.length) { const seq = S.seq, w = await query({ q: "way", unit: S.mv.unit, waypoints: S.way, backs: S.backs, back_reach: S.backOn, rolls: true, facing: S.facing, mode: S.mode }); if (seq !== S.seq || !S.req) return null; rolls = w.rolls || []; }
  return { ans, luck: S.attackSel ? [] : luckLines(rolls), boost: boostPlan(o) };
}
// MASC / SUPERCHARGER (Daniel, 2026-12-02): the systems are chosen with the destination. A move that needs one of two working systems lists both
// with the number each roll needs and lets the player pick; a move that needs all of them says so; a move that needs none says nothing.
function boostPlan(o) {
  const need = (o && o.boost) || 0, b = S.mv && S.mv.boost;
  if (!need || !b || !b.systems.length) return null;
  return { need, systems: b.systems };
}
const BOOST_RISK = { masc: "a failed roll hurts a leg", supercharger: "a failed roll hurts the engine and destroys it" };
function boostHtml(bp) {
  if (!bp) return "";
  const named = (s) => `<b>${esc(s.label)}</b> roll <b>${s.tn}+</b> (2D6): ${BOOST_RISK[s.kind] || ""}`;
  if (bp.need >= bp.systems.length) return `<div class="bst"><div>This move needs ${bp.systems.length > 1 ? "both" : "the"} ${bp.systems.length > 1 ? "systems" : "system"}; ${bp.systems.length > 1 ? "each is rolled separately" : "it is rolled first"}:</div><ul>${bp.systems.map((s) => `<li>${named(s)}</li>`).join("")}</ul></div>`;
  const low = Math.min(...bp.systems.map((s) => s.tn));
  let first = true;
  return `<div class="bst"><div>This move needs one system. Pick which to risk:</div>${bp.systems.map((s) => { const on = first && s.tn === low; if (on) first = false; return `<label class="bpick"><input type="radio" name="bsel" value="${s.kind}"${on ? " checked" : ""}> ${named(s)}</label>`; }).join("")}</div>`;
}
// THE CONFIRMATION before a plan that leans on luck (Daniel, 2026-11-27): the standing roll of a prone 'Mech and every hazard on the route, with the
// numbers; Go runs the plan, and a failed roll asks again from where the 'Mech ends up (the engine's own re-ask), Back keeps planning
function luckLines(rolls) {
  const out = [], o = S.dest ? optNow() : null, standTn = standing() ? (S.standOn ? S.req.tn : null) : S.pstand && S.order ? S.pstand.tn : null;
  if (standTn != null) out.push(`Standing up first: a Piloting roll of <b>${standTn}+</b> (2D6). If it fails the 'Mech falls and you plan again from there.`);
  // every piloting roll on the route with its number (the engine's own: skill, damage, gyro and the terrain's modifier)
  for (const r of rolls || []) out.push(`Piloting roll <b>${r.tn}+</b> (2D6): ${esc(r.cause)} at ${esc(r.hex)}. A failed roll is a fall.`);
  if (o) for (const h of hazardList(o, !!(rolls && rolls.length))) out.push(esc(h));
  return out;
}
function confirmMove(ans, luck, bp) {
  S.cfm = ans; S.cfmBoost = bp || null;
  const fail = bp ? `<div class="msg">If a roll fails, the 'Mech runs only its normal speed and you choose the move again.</div>` : "";
  ask(`<div class="cfm"><h3>${bp ? "Boost and run this move?" : "Run this move?"}</h3>${boostHtml(bp)}${fail}${luck.length ? `<ul>${luck.map((l) => `<li>${l}</li>`).join("")}</ul>` : ""}<div class="row"><button data-act="cfm" data-v="1">Go</button><button data-act="cfm" data-v="0">Back to planning</button></div></div>`);
  layoutPanels();
}
function clearPlan() { S.way = []; S.wrIdx = null; S.backOn = false; S.backs = []; S.dest = null; S.path = null; S.rolls = null; S.attackSel = null; S.attackTarget = null; S.attackConfirm = false; S.reachIdx = null; }
function clearAll() {
  const k = phaseKey();
  if (k === "fire") { if (S.fire) { S.fire.assign.clear(); S.fire.order = []; S.fire.lastPrimary = null; } if (S.decl) S.decl.sel.clear(); UI.aord = []; afterAssign(); return; }
  if (k === "phys") { if (S.phys) S.phys.on.clear(); redraw(); return; }
  if (S.req && S.req.kind === "deploy" && S.dp) { S.dp.hex = null; redraw(); return; }
  clearPlan(); S.drop = false; if (standing()) { S.standOn = false; if (S.prone) S.prone.facing = null; } else if (S.mv) S.jumpPref[S.mv.unit] = false;
  moveIntro(); redraw();
}
// weapons: on / off at the target in view (I3, I5): a weapon aimed elsewhere comes to this target
function toggleWeapon(w) {
  const D = S.decl, F = S.fire; D.focus = w.id;
  const st = weaponState(w);
  if (st === "on") { unassign(w); afterAssign(); return; }
  if (!w.in_range || w.tn == null || w.jammed || weaponState(w) === "out") { toast(`${shortName(w.name)}: ${w.jammed ? "jammed" : "cannot fire at " + D.req.target_name + (w.range ? "" : " (out of range or arc)")}`); redraw(); return; }
  if (D.charge.has(w.name)) { toast(`${shortName(w.name)} is charging its capacitor this turn`); return; }
  D.sel.add(w.id); if (F) F.assign.set(w.id, F.tcur);
  UI.aord = UI.aord.filter((x) => x !== w.id); UI.aord.push(w.id);
  afterAssign();
  const t = unit(F ? F.tcur : D.req.target); if (t && t.hex) MV.centreOn(t.hex);
}
function unassign(w) { const D = S.decl, F = S.fire; D.sel.delete(w.id); if (F) F.assign.delete(w.id); UI.aord = UI.aord.filter((x) => x !== w.id); }
function afterAssign() { if (S.fire) syncAssign(); redraw(); }

// ---------------------------------------------------------------- the end, the menu, the look
function finish(end) {
  if (ONL) { try { ONL.gameOver(); } catch (e) { /* the Lab tab is gone */ } }
  S.over = true; S.units = end.units; if (end.effects) { S.effects = end.effects; MV.setEffects(end.effects); } S.req = null; S.decl = null;
  if (end.log) feedLog(end.log);
  releaseLog("over");
  setPhase("Battle over");
  // GET RESULTS (bug B21): opens the Lab's Results tab with this battle's statistics
  S.end = end; dropSave();
  redraw();
  if (typeof TT !== "undefined") setTimeout(() => TT.candidateOver(), 0);
  ask(`<h3>Battle over</h3><div class="msg">${end.winner === "Draw" ? "A draw" : esc(end.winner) + " wins"} after ${end.turns} turns. ${end.decisions} decisions recorded.</div><div class="row"><button class="go" data-act="get-results">Get Results</button>${end.replay_html ? '<button class="go" data-act="watch-replay">Watch replay</button>' : ""}<button data-act="rec">Go back in time</button><button data-act="report">Show the report</button><button data-act="lab">Back to the Lab</button></div>`);
}
// WATCH REPLAY (Daniel, 2026-11-27, P15 step 1): the game just played, in the Lab's replay viewer. The engine recorded it as it was
// played (play_session.rs, "replay_html"), YOUR moves included; the viewer page is shown over the game in a frame, with a way back.
function watchReplay() {
  const end = S.end; if (!end || !end.replay) return;
  // the Lab's Replay tab shows it (play.html?replay=1 inside it): the record of THIS game, your moves included, with the setup and the order list so
  // that "Play from here" can start a game from any action
  try { localStorage.setItem("bm_replay", JSON.stringify({ record: end.replay, setup: S.setup || null, orders: end.orders || null, seed: end.seed })); }
  catch (e) { showCard('<b>Watch replay</b><div class="msg">This browser will not hand the replay over (storage is full or off).</div>'); return; }
  location.href = "index.html?replay=1";
}
// the finished game as a one-battle run file for the Lab (lab.js openPlayedGame); the setup is the one the Lab handed over
function getResults() {
  const end = S.end; if (!end || !end.line) return;
  let setup = S.setup || null; if (!setup) try { setup = JSON.parse(localStorage.getItem("bm_play_setup") || "null"); } catch (e) { setup = null; }
  if (!setup) { showCard('<b>Get Results</b><div class="msg">This game was not started from this browser\'s Lab, so its setup is not here to open the results with.</div>'); return; }
  // a run's setup names bots only: the person's team is filed under the default bot (the statistics come from the battle line; a replay
  // opened from the Results tab would be the bots' battle, not this game: recording the person's game is the saved-game work, P2 / P11)
  const teams = (setup.teams || []).map((t) => (t.bot === "human" ? { ...t, bot: "gladiator" } : t));
  const file = { replay: end.replay, played_orders: end.orders, played_setup: setup, combatlab_run: 1, played: true, setup: { ...setup, teams, battles: 1, seed: +end.seed || setup.seed || 1 }, lines: [end.line], crashed: [], seconds: 0, unit_files: {} };
  // the replay record rides along so the Replay tab can show YOUR moves; a very long game may not fit in the browser's storage: then the results go without it
  try { localStorage.setItem("bm_play_result", JSON.stringify(file)); } catch (e0) { try { localStorage.setItem("bm_play_result", JSON.stringify({ ...file, replay: null, played_orders: null, played_setup: null })); } catch (e) { showCard('<b>Get Results</b><div class="msg">This browser will not let the page hand the results over (storage is off).</div>'); return; } }
  location.href = "index.html";
}
// ---------------------------------------------------------------- the report (Daniel, 2026-11-22)
// It must not give anything away early: bot reasoning is never shown; a movement line appears once that unit has moved; everything about the
// firing, physical and heat phases waits until that phase is over (the first question of a later phase). The report is a pop-up over every
// screen and button until it is closed; after the firing phase a combat report opens by itself.
// "tag" (bug B16, Daniel 2026-11-22: "since TAG is used in its own sub phase it would be reported before the ranged attack phase
// begins"): a TAG attack is resolved before any weapon is declared (Core p.200), so its lines are shown as soon as they come.
const SEC = { move: 0, ranged: 1, phys: 2, heat: 3, tag: -1 };
const GROUP = { deploy: 0, move_order: 0, movement: 0, stand_up: 0, boost: 0, jump_boost: 0, spot: 1, tag: 1, target: 1, declaration: 1, physical: 2, end_phase: 3, over: 9 };
S.queue = []; S.shown = []; S.fresh = []; S.lastSec = "move";
function secOf(l) {
  if (/\[Movement select\]|Firing order/.test(l)) return "hide";
  if (/\[Movement\]|=== TURN|Initiative|Deployment/.test(l)) return "move";
  if (/\[Physical\]/.test(l)) return "phys";
  if (/\[Heat\]|-- end of turn/.test(l)) return "heat";
  if (/\[TAG\]/.test(l)) return "tag";
  if (/\[Resolve\]/.test(l)) return "ranged";
  if (/\[Ranged\]|\[Spot|\[Fire\]|\bAMS\b/i.test(l)) return "ranged";
  return S.lastSec;                                         // an indented result line belongs to the line above it
}
function feedLog(lines) { for (const l of lines) { S.log.push(l); const s = secOf(l); if (s !== "hide") { S.lastSec = s; S.queue.push({ l, s }); } } }
function releaseLog(kind) {
  const g = GROUP[kind] ?? 0; let fired = false, any = false;
  while (S.queue.length) {
    const q = S.queue[0], o = SEC[q.s];
    if (o !== 0 && g === o) break;                        // that phase is still going on: hold it (and everything after it)
    S.queue.shift(); S.shown.push(q.l); any = true;
    if (q.s === "ranged" || q.s === "phys" || q.s === "tag") { S.fresh.push(q.l); fired = true; }
    // MOVEMENT-PHASE EVENTS (Daniel, 2026-11-29, P18 item 15: "Daniel is falling and cannot see why"): a fall or damage in the movement phase is
    // when the player can still rethink the rest of their MP, so it raises the pop-up with the lines that led up to it (the piloting roll, the cause)
    if (q.s === "move") {
      if (/^\s*=== TURN|^\s*Initiative/.test(q.l)) S.mvBuf = [];
      (S.mvBuf = S.mvBuf || []).push(q.l);
      if (/fell at|Failed - falls|automatic fall|armor pts destroyed|damage applied to structure|falls\b/i.test(q.l)) { S.fresh.push(...S.mvBuf); S.mvBuf = []; fired = true; }
      else if (/\[Movement\] .+?: \S+ \S+ -> \S+ \S+, (Run|Walk|Jump|Stand Still)/.test(q.l)) S.mvBuf = [];
    }
  }
  if (any) renderReport();
  if (fired) openReport(true);
}
const esc2 = (s) => esc(s).replace(/AMM/g, "attacker movement").replace(/TMM/g, "target movement").replace(/LOS/g, "line of sight");
const RAN = { Run: "ran", Walk: "walked", Jump: "jumped", "Stand Still": "stood still" };
function fmtLine(l) {
  let m;
  if ((m = /\[Movement\] (.+?): (\S+) (\S+) -> (\S+) (\S+), (Run|Walk|Jump|Stand Still) \((\d+) MP, (\d+) hex(?:es)?, (\d+) heat; budget walk (\d+) \/ run (\d+) \/ jump (\d+)\)/.exec(l)))
    return `<div class="rm"><b>${esc(m[1])}</b> ${RAN[m[6]]}${m[6] === "Stand Still" ? "" : ` to ${m[4]} (facing ${m[5]})`} &middot; ${m[7]} movement points (of ${m[6] === "Run" ? m[11] : m[6] === "Jump" ? m[12] : m[10]}), ${m[8]} hex${m[8] === "1" ? "" : "es"} moved &middot; movement heat ${m[9]}</div>`;
  if ((m = /\[Movement\] (.+)/.exec(l))) return `<div class="rm">${esc(m[1])}</div>`;
  if ((m = /\[Ranged\] (.+?) -> (.+?): range (\d+), base TN (\d+) \((.*?)\); (firing nothing|firing (\[.*?\]))/.exec(l)))
    return `<div class="rh"><b>${esc(m[1])} &rarr; ${esc(m[2])}</b> &middot; range ${m[3]} &middot; base to-hit ${m[4]} <small>(${esc2(m[5])})</small><br>${m[7] ? "firing " + esc(m[7].replace(/[\[\]']/g, "")) : "fires nothing"}</div>`;
  if ((m = /^\s{4}(.+?): needs (\d+)(.*?), rolled (\d+) -> (.+)$/.exec(l))) {
    const hit = /\bhit\b/i.test(m[5]) && !/miss/i.test(m[5]);
    return `<div class="rs ${hit ? "hit" : "miss"}"><b>${esc(m[1])}</b> needs ${m[2]}${esc(m[3])}, rolled ${m[4]}: ${hit ? "HIT" : "miss"} <small>${hit ? esc(m[5].replace(/^hit\W*/i, "")) : ""}</small></div>`;
  }
  if ((m = /\[TAG\] (.+?)'s (.+?) -> (.+?): needs (\d+) \((.*?)\), rolled (\d+) -> (.+)$/.exec(l))) {
    const hit = /DESIGNATED/.test(m[7]);
    return `<div class="rs ${hit ? "hit" : "miss"}"><b>TAG: ${esc(m[1])} &rarr; ${esc(m[3])}</b> needs ${m[4]} <small>(${esc2(m[5])})</small>, rolled ${m[6]}: ${hit ? "DESIGNATED for this turn" : "miss"}</div>`;
  }
  if ((m = /\[Heat\] (.+?): (\d+) \+ movement (\d+) \+ weapons (\d+) \+ engine (\d+) - sinks (\d+) -> (\d+)/.exec(l)))
    return `<div class="rm"><b>${esc(m[1])}</b> heat ${m[2]} &rarr; ${m[7]} (movement +${m[3]}, weapons +${m[4]}, engine +${m[5]}, sinks &minus;${m[6]})</div>`;
  if (/=== TURN/.test(l)) return `<div class="rt">${esc(l.trim().replace(/=+/g, "").trim())}</div>`;
  if (/^\s{4}/.test(l)) return `<div class="rs">${esc(l.trim())}</div>`;
  return `<div class="rd">${esc(l.trim().replace(/^\[[^\]]+\]\s*/, ""))}</div>`;
}
// THE REPORT, ATTACK BY ATTACK (bugs B17-B20, Daniel 2026-11-22). The engine rolls every attack as it is declared and applies the damage
// later (declaration and resolution are separate in the game); each resolved attack's lines start with "[Resolve] A -> T: weapon". The
// report puts those lines straight under that attack's roll, so a hit shows where it landed and what it did before the next attack (B17);
// the damage lines are boiled down to "-> Blue 3 Right Torso: armour 11 -> 6" (B18); a critical hit shows only the slot hit, highlighted,
// without the pool or the slot lists (B19); each phase gets a heading and the report opens at the start of the latest one (B20).
const PHASE_NAME = { move: "Movement", tag: "TAG", ranged: "Weapon attacks", phys: "Physical attacks", heat: "Heat and End Phase" };
const RESOLVE_END = /^\s*\[(Ranged|Heat|Physical|Movement|End|TAG|Spot|Resolve)\]|^\s*-- end of turn|=== TURN|^PSR trigger|^Attack Phase PSR|^\s*Initiative/;
// UNITS BY THEIR NAMES, IN THEIR TEAM'S COLOUR (Daniel, 2026-11-27: "Logs should refer to units by their name, not Red 1. Names should be colour coded by
// the colours picked during game set up, including on the force list bars"). The engine's log says "Red 1"; the page shows the 'Mech's name, in the
// colour chosen for its team. Two units of the same name keep a tell-apart in brackets.
let NAMES = null, NAMES_KEY = "";
function nameTable() {
  const key = S.units.map((u) => u.name + "|" + u.mech + "|" + u.team).join(";") + JSON.stringify(COLOURS) + O.cvd;
  if (NAMES && key === NAMES_KEY) return NAMES;
  const count = {}; for (const u of S.units) count[u.mech || u.name] = (count[u.mech || u.name] || 0) + 1;
  const map = new Map(); for (const u of S.units) { if (!u.name) continue; const m = u.mech || u.name; map.set(u.name, { text: count[m] > 1 ? `${m} (${u.name})` : m, col: teamColour(u) }); }
  const names = [...map.keys()].sort((a, b) => b.length - a.length).map((n) => n.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  NAMES_KEY = key; return (NAMES = { map, re: names.length ? new RegExp("\\b(" + names.join("|") + ")\\b", "g") : null });
}
// html in, html out: only the text between tags is touched
// a name keeps its team colour and gets an outline of the opposite brightness, so a dark blue name does not sink into the dark report (Daniel, 2026-12-03)
function outlineFor(col) {
  const m = /^#?([0-9a-f]{6})$/i.exec(String(col).trim()); if (!m) return "#0b1016";
  const n = parseInt(m[1], 16), lum = (0.2126 * (n >> 16) + 0.7152 * ((n >> 8) & 255) + 0.0722 * (n & 255)) / 255;
  return lum < 0.5 ? "#f2f6fa" : "#0b1016";
}
function nameHtml(html) {
  const T = nameTable(); if (!T.re) return html;
  return String(html).replace(/(<[^>]*>)|([^<]+)/g, (m, tag, text) => (tag ? tag : text.replace(T.re, (n) => { const e = T.map.get(n); return e ? `<span class="un" style="color:${e.col};--ol:${outlineFor(e.col)}">${esc(e.text)}</span>` : n; })));
}
function reportHtml(lines) { return nameHtml(reportHtmlRaw(lines)); }
function reportHtmlRaw(lines) {
  // 1. take each resolution block out, queued by (attacker, target, weapon)
  const blocks = new Map(), keep = [];
  for (let i = 0; i < lines.length; i++) {
    const m = /^\s*\[Resolve\] (.+?) -> (.+?): (.+)$/.exec(lines[i]);
    if (!m) { keep.push(lines[i]); continue; }
    const body = [];
    while (i + 1 < lines.length && !RESOLVE_END.test(lines[i + 1])) body.push(lines[++i]);
    const k = `${m[1]}|${m[2]}|${m[3]}`;
    (blocks.get(k) || blocks.set(k, []).get(k)).push({ target: m[2], body });
  }
  // 2. the lines in order, each attack's roll followed by what it did
  let out = "", who = null, sec = null;
  for (const l of keep) {
    // a heading where a line names its phase itself (an indented result line belongs to the phase above it)
    const s = /\[(Movement|Ranged|Physical|Heat|TAG|Spot)\]|^\s*Initiative|\bAMS\b|-- end of turn/.test(l) ? secOf(l) : null;
    if (s && s !== "hide" && s !== sec && PHASE_NAME[s]) { out += `<div class="rp" data-ph="${s}">${PHASE_NAME[s]}</div>`; sec = s; }
    if (/=== TURN/.test(l)) sec = null;
    const h = /\[Ranged\] (.+?) -> (.+?): range/.exec(l); if (h) who = [h[1], h[2]];
    out += fmtLine(l);
    const roll = /^\s{4}(.+?)(?: x\d+)?: needs \d+/.exec(l);
    if (roll && who) {
      // a hit takes the next block for that weapon; a miss only one that tells of the miss (a homing or artillery round striking the hex)
      const q = blocks.get(`${who[0]}|${who[1]}|${roll[1]}`), hit = /-> HIT/.test(l);
      const blk = q && q.length && (hit || /miss/i.test(q[0].body.join(" "))) ? q.shift() : null;
      if (blk) out += `<div class="rr">${((st) => blk.body.map((b) => fmtDamage(b, blk.target, st)).join(""))({})}</div>`;
    }
  }
  // resolution blocks no roll claimed (should not happen): shown at the end rather than lost
  for (const [k, q] of blocks) for (const blk of q) out += `<div class="rh">${esc(k.replace(/\|/g, " &rarr; "))}</div><div class="rr">${((st) => blk.body.map((b) => fmtDamage(b, blk.target, st)).join(""))({})}</div>`;
  return out;
}
// one line of a hit's resolution, boiled down (B18, B19): '' = not shown
function fmtDamage(l, target, st) {
  const t = l.trim(); let m;
  if ((m = /^Critical hit pool at (.+):$/.exec(t))) { if (st) st.loc = m[1]; return ""; }
  // the critical check's roll is always shown (Daniel, 2026-11-24: "The dice rolls for critical hits should be shown"); the slot roll, like the
  // other detail dice (hit location, cluster), only with "Dice details" on (Daniel: "Showing dice rolls may need to be an optional setting")
  if ((m = /^Check for possible critical\. Roll a (\d+)\.$/.exec(t))) { if (st) st.check = m[1]; return ""; }
  if ((m = /^(\d+) critical hit\(s\)\.$/.exec(t))) return `<div class="rl ck">critical check: rolled ${st && st.check || "?"} &rarr; <b>${m[1]} critical hit${m[1] === "1" ? "" : "s"}</b></div>`;
  if (/^No critical hit\.$/.test(t)) return `<div class="rl dm">critical check: rolled ${st && st.check || "?"} &rarr; none</div>`;
  if ((m = /^Slot roll: (\d+) on 1D(\d+)/.exec(t))) return `<div class="rl dm dice">slot roll ${m[1]} on 1D${m[2]}</div>`;
  if (/^(Critical hit pool at|Current crit slots in)/.test(t) || /^\d+: .+ \(slot \d+\)$/.test(t)) return "";
  if (/^\d+ damage \(\w+\) incoming to /.test(t) || /hit for \d+:$/.test(t)) return "";
  if ((m = /^(?:Group (\d+)\/(\d+): )?Hit location roll (\d+) \((\w+) table\): (.+)\.$/.exec(t)))
    return `<div class="rl">${m[1] ? `<small>${m[1]}/${m[2]}</small> ` : ""}&rarr; <b>${esc(target)}</b> ${esc(m[5])} <small class="dice">(roll ${m[3]}, ${esc(m[4])})</small></div>`;
  if ((m = /^\[[^\]]+\] (\d+) armor pts destroyed at (.+?) \((\d+) -> (\d+) remaining\)\.(?: (\d+) damage applied to structure \[[^\]]+\] \((\d+) -> (\d+)\/\d+ remaining\)\.)?/.exec(t)))
    return `<div class="rl dm">${/rear/.test(m[2]) ? "rear " : ""}armour ${m[3]} &rarr; ${m[4]}${m[5] ? `, <b>structure ${m[6]} &rarr; ${m[7]}</b>` : ""}</div>`;
  if ((m = /^\d+\/\d+ Criticals: (.+) hit\.$/.exec(t))) return `<div class="rl crit">CRITICAL HIT: ${st && st.loc ? esc(target) + " " + esc(st.loc) + " &mdash; " : ""}${esc(m[1])}</div>`;
  if ((m = /^(.+?) hit: cluster roll (\d+)(?: \((.+?)\))? on the (\d+)-column table -> (\d+) connect \((\d+) dmg\)\.$/.exec(t)))
    return `<div class="rl"><b>${m[5]}</b> of ${m[4]} hit${m[3] ? ` (${esc(m[3])})` : ""}, ${m[6]} damage <small class="dice">(cluster roll ${m[2]})</small></div>`;
  const big = /destroy|DESTROYED|explo|pilot|Head hit|engine hit|gyro|critical|falls|Through-Armor|cockpit|unconscious/i.test(t);
  return `<div class="rl${big ? " big" : ""}">${esc(t)}</div>`;
}
function renderReport() {
  const r = $("report"); if (!r.firstChild) r.innerHTML = '<div id="rbox"><div id="rhead"><b id="rtitle">Report</b><button data-act="report-close">Close</button></div><div id="rbody"></div></div>';
  const fresh = r.dataset.mode === "fire";
  $("rtitle").textContent = fresh ? "Combat report" : "Report";
  r.classList.toggle("nodice", !O.dice);
  $("rbody").innerHTML = reportHtml(fresh ? S.fresh : S.shown) || '<div class="rd">Nothing to report yet.</div>';
  // the report opens at the start of the latest phase it has (B20)
  const heads = $("rbody").querySelectorAll(".rp, .rt"), last = heads[heads.length - 1];
  $("rbody").scrollTop = fresh || !last ? 0 : last.offsetTop - $("rbody").offsetTop;
}
function openReport(fire) {
  const r = $("report"); r.dataset.mode = fire ? "fire" : "all"; renderReport(); r.style.display = "block";
  if (typeof TT !== "undefined") TT.sync();
}
// the combat report's lines are kept until it is CLOSED: clearing them on opening made the next redraw show "Nothing to report yet" (found 2026-12-01)
function closeReport() { S.fresh = []; $("report").style.display = "none"; if (typeof TT !== "undefined") TT.sync(); }
function toggleReport() { const r = $("report"); if (r.style.display === "block") closeReport(); else openReport(false); }
function applyLook() { document.documentElement.setAttribute("data-theme", O.look); document.body.setAttribute("data-theme", O.look); }
window.addEventListener("resize", () => { if (S.board) { chrome(); refocus(); } else chrome(); });
applyLook();
// THE TABLETOP VIEW (P10, build step 2: a board preview, no units yet): chosen in the Menu, remembered on this device, or forced with ?view=3d / ?view=top
$("ztilt").onclick = () => MV.cycleTilt();
// the map controls behind ONE toggle (Daniel, 2026-11-29, P18 item 6); open to begin with, the choice is remembered on this device
{ const zm = document.querySelector("#topline .zm"), zb = $("zmore"), show = () => { const on = pref("zc", "1") !== "0"; zm.style.display = on ? "" : "none"; zb.classList.toggle("off", !on); };
  zb.onclick = () => { setPref("zc", pref("zc", "1") === "0" ? "1" : "0"); show(); }; show(); }
// 3D is the default (Daniel, 2026-11-25: "3D is the way to go. 2D is the fallback"); a device without WebGL keeps the flat map and says so only when 3D was asked for
{ const asked = qs.get("view") || pref("view", ""), want = asked || "3d"; if (want === "3d") MV.setMode("3d", t3get()).then((got) => { if (got !== "3d" && asked) { setPref("view", "top"); showCard("<b>The tabletop view needs WebGL</b><div class=\"msg\">This browser or device could not start it, so the flat map stays.</div>"); } chrome(); refocus(); }); }
// The browser build has no server to start the game: the Lab page left the setup for this page (localStorage), which
// starts the battle in its own worker. The desktop Lab starts it itself and passes ?game=N.
async function boot() {
  // ONLINE GAME (play.html?online=1, opened by the Lab's lobby when the first player presses Ready): nothing starts here until the lobby has both
  // players ready and the seed settled; it then calls `startOnline` below
  if (new URLSearchParams(location.search).get("online")) { onlineBoot(); return; }
  // REPLAY MODE (play.html?replay=1: the Lab's Replay tab): no game is started; tt_layer.js shows the record left in localStorage "bm_replay"
  if (new URLSearchParams(location.search).get("replay")) { addEventListener("load", () => TT.replayBoot()); return; }
  let resume = new URLSearchParams(location.search).get("resume");
  // COMING BACK (a phone that was switched off, a tab the browser dropped): this page is opened again with nothing to start. If a game was
  // left unfinished it is resumed here, straight to the question, not through the Lab's front page.
  if (!GAME && !resume) { try { if (!localStorage.getItem("bm_play_setup") && localStorage.getItem(SAVE_KEY)) resume = "1"; } catch (e) { /* storage off */ } }
  // the desktop Lab starts a game the same way the browser build does (the Lab leaves the setup in localStorage, this page starts the battle): saves,
  // REC, meddling and resuming are then the same page code in both builds; ?game=N (a game the desktop server started itself) still works
  let hasSetup = false; try { hasSetup = !!localStorage.getItem("bm_play_setup"); } catch (e) { /* storage off */ }
  if (!GAME && (window.LAB_WASM || resume || hasSetup)) {
    let setup = null, seed, orders = null, savedFile = null, sim = 1;
    if (resume) {
      // RESUME BATTLE: the saved game (this browser's, or a file the Lab opened), played back to where it stopped
      let f = null; try { f = JSON.parse(localStorage.getItem(resume === "try" ? "bm_try" : SAVE_KEY) || "null"); } catch (e) { f = null; }
      if (f && f.online) { setPhase("online game"); ask('<h3>An online game</h3><div class="msg">This game was played against another person. It can only be taken up again from the lobby: open the Lab\'s Units tab on the device that holds the connection and press Return to game.</div><div class="row"><button data-act="lab">Back to the Lab</button></div>'); return; }
      if (!f || !f.combatlab_game || !f.orders) { setPhase("no saved game"); ask('<h3>No saved game</h3><div class="msg">This browser holds no game to resume.</div><div class="row"><button data-act="lab">Back to the Lab</button></div>'); return; }
      setup = f.setup; seed = f.seed; orders = f.orders; S.setup = setup; savedFile = f; sim = f.sim || 1;   // the seed stays text: a battle's seed passes JavaScript's exact-integer limit
      setPhase("Resuming the battle...");
    } else {
      try { setup = JSON.parse(localStorage.getItem("bm_play_setup") || "null"); localStorage.removeItem("bm_play_setup"); } catch (e) { /* storage off */ }
      if (setup) { S.setup = setup; setPhase("Starting the battle..."); }   // kept for Get Results (the stored copy is used up here so a reload does not start a second battle)
    }
    if (setup) {
      const r = await api("play_start", { setup, seed, resume: orders, sim });
      if (r.error) { setPhase("could not start"); ask(`<div class="err">${esc(r.error)}</div>`); return; }
      GAME = r.game; COLOURS = r.colours || {};
      // from here the page writes the save: a resumed game carries on the list it was resumed from
      SAVE.setup = setup; SAVE.seed = seed != null ? seed : r.seed; SAVE.human = (setup.teams || []).filter((t) => t.bot === "human").map((t) => t.name);
      SAVE.events = orders ? orders.events.slice() : [];
      if (resume === "try") SAVE.candidate = true;   // a new timeline on trial: nothing is written to the save until the first answer is held (tt_layer.js)
      if (orders) { SAVE.marks = (savedFile.marks || []).slice(); SAVE.parent = savedFile.parent || null; SAVE.child = savedFile.child || null; }
      if (orders) { while (SAVE.events.length && SAVE.events[SAVE.events.length - 1].query) SAVE.events.pop(); if (SAVE.events.length && SAVE.events[SAVE.events.length - 1].post) SAVE.events.pop(); SAVE.marks = SAVE.marks.filter((m) => m.at < SAVE.events.length); }   // as the engine does: the waiting question comes again
    }
  }
  if (!GAME) { setPhase("No game"); ask('<h3>No game</h3><div class="msg">Start one from the Lab (set a team to Human, then Play).</div><div class="row"><button data-act="lab">Back to the Lab</button></div>'); } else {
    loop();
    // an abandoned game that came back by itself (the Lab's automatic resume): said once, with a way to the main menu
    if (qs.get("back")) { history.replaceState(null, "", location.pathname + "?resume=1"); showCard('<b>Welcome back</b><div class="msg">Your game was left unfinished and has been picked up where it stopped. Close this to keep playing, or go to the main menu.</div><div class="row"><button class="sm" data-act="lab">Main menu</button></div>'); }
  }
}
function onlineBoot() {
  if (!ONL) { setPhase("No online game"); ask('<h3>No online game</h3><div class="msg">An online game is started from the Combat Lab\'s Units tab (Play online) and this page must stay open beside that tab: it keeps the connection.</div><div class="row"><button data-act="lab">Back to the Lab</button></div>'); return; }
  setPhase("Online: waiting for both players to press Ready");
  ask(`<h3>Online game</h3><div class="msg">Waiting for you and <b>${esc(ONL.peerName || "the other player")}</b> to press Ready in the Combat Lab tab. Keep that tab open: it holds the connection.</div>`);
  ONL.peer.on((m) => { if (m.t === "fp") { FP.theirs.set(m.seq, m); fpCompare(m.seq); return; } if (m.t === "state") { drawMenu(); if (!S.over && GAME) setPhase(S.phaseText.replace(/ · connection lost$/, "") + (m.state === "open" ? "" : " · connection lost")); } });
  window.startOnline = async (setup, seed, myTeam, slot, resume) => {
    S.setup = setup; S.myTeam = myTeam; setPhase(resume ? "Returning to the battle..." : "Starting the battle...");
    let f = null;
    if (resume) {
      // THE GAME PAGE CAME BACK: the first one was closed or left; the game is played again from this browser's save up to where it stopped, and
      // the connection (held by the lobby tab) is told how many of the other player's events were applied, so the rest are sent again
      try { f = JSON.parse(localStorage.getItem(SAVE_KEY) || "null"); } catch (e) { f = null; }
      if (!f || !f.online || !f.orders || String(f.seed) !== String(seed)) { setPhase("could not return"); ask('<h3>Could not return</h3><div class="msg">This browser holds no saved copy of this online game. The game cannot be taken up here.</div>'); return; }
      S.recvApplied = f.online.recv || 0; ONL.peer.rewindTo(S.recvApplied);
    }
    const r = await api("play_start", resume ? { setup, seed, resume: f.orders } : { setup, seed });
    if (r.error) { setPhase("could not start"); ask(`<div class="err">${esc(r.error)}</div>`); return; }
    GAME = r.game; COLOURS = r.colours || {};
    SAVE.setup = setup; SAVE.seed = r.seed; SAVE.human = (setup.teams || []).filter((t) => t.bot === "human").map((t) => t.name); SAVE.events = resume ? f.orders.events.slice() : [];
    if (resume) { SAVE.marks = (f.marks || []).slice(); while (SAVE.events.length && SAVE.events[SAVE.events.length - 1].query) SAVE.events.pop(); if (SAVE.events.length && SAVE.events[SAVE.events.length - 1].post) SAVE.events.pop(); SAVE.marks = SAVE.marks.filter((m) => m.at < SAVE.events.length); S.seqBase = SAVE.events.filter((e) => e.post).length; S.fpSkipFirst = true; }
    loop();
  };
  // an online game is not left by accident: the browser asks before this page closes or goes elsewhere (the lobby tab can bring a closed page back, but the other player waits)
  addEventListener("beforeunload", (e) => { if (!S.over && GAME) { e.preventDefault(); e.returnValue = ""; } });
}
chrome();
boot();
window.__bm = S; window.__ui = UI;
