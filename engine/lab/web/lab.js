// BattleROM pages (INTEGRATION__COMBAT_LAB_SPECS.md CL4 and CL5's first step): Units, Map, Options, Results, Replay.
// Everything the engine does is asked of the Lab server (engine/lab/src/main.rs) as JSON; this script only shows and
// collects. With `window.LAB_DEMO` set (tools/make_lab_demo.py builds that page) the answers are canned ones recorded
// from a real Lab run, so the pages can be looked at without the program.
// THIS PAGE'S CODE IS IN 8 FILES, loaded in this order by the page (house cleaning, 2026-12-03; plain scripts sharing one
// global scope, exactly as the one file did): lab.js (talking to the server, the setup), lab_units.js (Units page, windows, sizes, Unit Browser), lab_options.js (Options page, Configure team / unit), lab_map.js (Map page, map preview, starting zones), lab_results.js (Run, Results, bug report, unit statistics, Replay, tabs, the demo), lab_breakdown.js (Results by map and start, how close, spreadsheet export, Copy summary), lab_editor.js (unit sheet and editor), lab_start.js (start-up, resume, Get Results, Watch replay).
"use strict";

const DEMO = window.LAB_DEMO || null;
const $ = (id) => document.getElementById(id);
// SEARCH IGNORES ACCENTS (the owner, 2026-12-16: "Gùn is the name of one of the mechs. Problem is, I don't have that kind of U on my keyboard. Can we
// normalize letters so that searching for gun returns Gùn?"): lower case with the accents taken off (NFD, the combining marks dropped) and the few
// letters that do not come apart spelled out, used on both the words typed and the names searched
const FOLD_LETTERS = { "ø": "o", "æ": "ae", "œ": "oe", "ß": "ss", "đ": "d", "ł": "l", "þ": "th", "ð": "d", "ı": "i" };
const foldText = (s) => String(s ?? "").normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase().replace(/[øæœßđłþðı]/g, (c) => FOLD_LETTERS[c]);
// SEARCH BY NAME, old names included: the words typed must all stand in ONE of a unit's names: its own, or that of a file it stands for (`also`,
// tools/unit_twins.py), so that words of two different old names never make a hit. "" = its own name fits, a text = the old name that does, null = none.
// A squad's size in the old battle armor names ("(Sqd5)") is not part of a name any more and is passed over
const nameWords = (typed) => foldText(typed).replace(/\(?\bsq[dn]\s*\d\b\)?/g, " ").split(/\s+/).filter(Boolean);
const NAME_TEXTS = new WeakMap();
function nameHit(u, words) {
  let t = NAME_TEXTS.get(u);
  if (!t) NAME_TEXTS.set(u, t = [[foldText(`${u.chassis || ""} ${u.clanname || ""} ${u.model || ""} ${u.name}`), ""], ...(u.also ? u.also.split(" | ").map((x) => [foldText(x), x]) : [])]);
  const hit = t.find(([x]) => words.every((w) => x.includes(w)));
  return hit ? hit[1] : null;
}
// the note beside a unit found by an old name, "was ...": without the start it shares with the unit's name now, which the row shows anyway; "" = no note
function wasNote(u, words) {
  const was = words.length ? nameHit(u, words) : ""; if (!was) return "";
  const c = u.chassis || ""; return `was ${c && was.startsWith(c + " ") ? was.slice(c.length + 1) : was}`;
}
const NAMED = [["Red", "#c00000"], ["Blue", "#0000c0"], ["Green", "#007000"], ["Yellow", "#b89000"], ["Purple", "#800080"], ["Orange", "#d05800"], ["Teal", "#007878"], ["Grey", "#606060"]];
const STORE = "battlerom.setup.v2";
const CLASSES = { light: [20, 35], medium: [40, 55], heavy: [60, 75], assault: [80, 100], superheavy: [101, 999] };

const lab = { addTo: 0,
  info: null, units: [], boards: [], byId: new Map(), boardById: new Map(),
  teams: [],
  map: { mode: "stitch", cols: 1, rows: 1, cells: [null], cell: 0, playlist: [], order: "sequence" },   // a 1 x 1 grid is one board: Stitched is the way to choose a map (the owner, 2026-12-21)
  deploy: { mode: "switch", opposite: false },   // starting zones (CL14): "rulebook" = the Core Rulebook walk-on from each team's own side, else switch (the default since 2026-12-10) / fixed / rotating / random
  run: null, runSetup: null, filter: {}, poll: null,
  runPicked: null,              // an opened file of listed battles: {of, said}
  initOrder: null,              // the Find form's initiative condition, worked out (lab_results.js readInitiative)
  picked: new Set(),            // units selected in the unit browser
  cur: 0,                       // the team the Units page shows
  page: "units",                // the tab that is open
  options: {}, registry: [],    // the Options tab: changed settings {NAME: value}, and the list of every setting
};

// ---------------------------------------------------------------- talking to the server
async function api(name, body) {
  if (DEMO) return demoApi(name, body || {});
  if (window.LAB_WASM) return window.LAB_WASM.api(name, body || {});   // the browser build (engine/wasm): this computer plays the battles
  const r = await fetch("api/" + name, { method: "POST", body: JSON.stringify(body || {}) });
  return r.json();
}

let statusTimer = 0;
function setStatus(text, right) {
  $("status").textContent = text; $("status").title = text;
  // the status bar is one line (the owner, 2026-12-17): a message about a finished action fades after a few seconds so it does not crowd the board and the loaded count; a run's own progress text stays while it runs
  clearTimeout(statusTimer);
  if (text && !/^Running|^Cancelling/.test(text)) statusTimer = setTimeout(() => { $("status").textContent = ""; $("status").title = ""; }, 8000);
  if (right !== undefined) $("status-right").textContent = right;
}

const fmtSecs = (s) => s < 60 ? `${s.toFixed(1)} s` : s < 3600 ? `${Math.floor(s / 60)} min ${Math.round(s % 60)} s` : `${(s / 3600).toFixed(1)} h`;
const pct = (x) => `${(100 * x).toFixed(0)}%`;
const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
// a unit's Battle Value for its pilot: the list gives it for gunnery 4 / piloting 5; the engine's skill table
// (battle_value.rs SKILL_TABLE, sent by the server) scales it, rounded as the engine rounds
// C3 (N6, Core p.220): the members of a team's network, by unit index - the tree of "links to" (parent_ui), or a C3i net
function c3Members(t, ui) {
  const u = t.units[ui];
  if (!u) return [ui];
  if (u.c3 && u.c3.net) return t.units.map((x, i) => (x.c3 && x.c3.net === u.c3.net ? i : -1)).filter((i) => i >= 0);
  let top = ui;
  for (let k = 0; k < 3 && t.units[top].c3 && t.units[top].c3.parent_ui != null && t.units[t.units[top].c3.parent_ui]; k++) top = t.units[top].c3.parent_ui;
  const out = [top];
  for (let i = 0; i < out.length; i++) t.units.forEach((x, j) => { if (x.c3 && x.c3.parent_ui === out[i] && !out.includes(j)) out.push(j); });
  return out.length < 2 ? [ui] : out;
}
// +10% for two, +5% for each more, at most +40%; +5% for a Boosted member (p.220); the engine works it out the same way
function c3Increase(t, ui) {
  // a Nova unit earns +5% for each Nova unit on its team, at most +35%, two or more needed, linked or not (the owner, 2026-12-09; c3.rs nova_bv_increase)
  const u = t.units[ui], novas = t.units.filter((x) => x.c3info && x.c3info.nova).length;
  const nova = u.c3info && u.c3info.nova && novas >= 2 ? Math.min(0.35, 0.05 * novas) : 0;
  const n = c3Members(t, ui).length;
  if (n < 2) return nova;
  return Math.max(nova, Math.min(0.4, 0.1 + 0.05 * (n - 2)) + (u.c3info && u.c3info.boosted ? 0.05 : 0));
}
// the side name the engine gives a unit (setup.rs roster): the team's name, numbered when it has several
const sideName = (t, ui) => (t.units.length > 1 ? `${t.name} ${ui + 1}` : t.name);

function unitBv(u) {
  const base = UT.bv(u, u.mtf ? u.bv : (lab.byId.get(u.id) || {}).bv);        // a modified unit carries its own BV
  if (base == null) return null;
  const table = lab.info.skill_table;
  if (!table) return base;
  const g = Math.max(0, Math.min(8, u.gunnery)), p = Math.max(0, Math.min(8, u.piloting));
  return Math.floor(base * table[g][p] + 0.5);
}
const colourOf = (name) => (lab.teams.find((t) => t.name === name) || {}).colour || "#808080";

// a team's default colour: the named ones first, then hues spread around the wheel (any number of teams)
function defaultColour(i) {
  if (i < NAMED.length) return NAMED[i][1];
  const h = (i * 137.508) % 360, s = 0.7, l = 0.36;
  const f = (n) => { const k = (n + h / 30) % 12; const c = l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k - 3, 9 - k, 1)); return Math.round(255 * c).toString(16).padStart(2, "0"); };
  return `#${f(0)}${f(8)}${f(4)}`;
}
function freshTeamName(i) {
  const taken = new Set(lab.teams.map((t) => t.name));
  if (i < NAMED.length && !taken.has(NAMED[i][0])) return NAMED[i][0];
  let n = i + 1;
  while (taken.has(`Team ${n}`)) n++;
  return `Team ${n}`;
}

// ---------------------------------------------------------------- the setup (what Run sends)
function boardOfSetup() {
  const m = lab.map;
  if (m.mode === "playlist") return { playlist: m.playlist, order: m.order };
  const grid = [];
  for (let r = 0; r < m.rows; r++) grid.push(m.cells.slice(r * m.cols, (r + 1) * m.cols));
  if (m.cols * m.rows === 1) return m.cells[0];           // one place = one board, sent as the board itself
  // a grid that is one of the saved maps goes under its saved name, which the results then use
  const kept = savedMaps().find((g) => g.cols === m.cols && g.rows === m.rows && g.cells.every((c, i) => c === m.cells[i]));
  return { grid, ...(kept ? { name: kept.name } : {}) };
}

// a team with no units: a bot's is left out of the game (the owner, 2026-12-02: "if empty and a bot, it is auto deleted"); a person's stays
const liveTeams = () => lab.teams.map((t, ti) => ({ t, ti })).filter(({ t }) => t.units.length || t.bot === "human");
// MAPS LENT FOR A GAME: the other online player's copy of a map this page does not have (lab_online.js), or a map that came inside a saved setup. A lent map
// is not in the map list; its text goes with the setup ("maps": {id: text}), which the engine reads it from (runs.rs). `lendMaps(null)` ends the loan
lab.lent = new Map();
function lendMaps(maps) {
  for (const [id, l] of maps ? [] : lab.lent) { if (l.had) lab.boardById.set(id, l.had); else lab.boardById.delete(id); boardCache.delete(id); }
  if (!maps) { lab.lent.clear(); return; }
  for (const [id, sent] of Object.entries(maps)) {
    let text; try { text = ONLINE_SAFE.mapText(sent); } catch (e) { continue; }          // not a map: the Map page then says the place needs a board
    if (lab.lent.has(id) && lab.lent.get(id).text === text) continue;
    const had = lab.lent.has(id) ? lab.lent.get(id).had : lab.boardById.get(id);
    lab.lent.set(id, { text, had });
    lab.boardById.set(id, { id, name: id.replace(/^.*\//, "").replace(/\.board$/i, "").replace(/_/g, " "), ...ONLINE_SAFE.mapSize(text), source: "lent for this game", lent: true });
    boardCache.set(id, Promise.resolve(parseBoardText(text)));
  }
}
const lentMaps = (board) => { const ids = ONLINE_SAFE.boardIds(board).filter((id) => lab.lent.has(id)); return ids.length ? { maps: Object.fromEntries(ids.map((id) => [id, lab.lent.get(id).text])) } : {}; };

function setup() {
  const live = liveTeams();
  return {
    teams: live.map(({ t, ti }) => ({ name: t.name, colour: t.colour, bot: t.bot,
      ...(t.settings && Object.keys(t.settings).length ? { settings: t.settings } : {}),
      units: t.units.map((u) => ({ ...(u.mtf ? { unit: u.base || u.id, mtf_text: u.mtf } : { unit: u.id }), ...(u.custom ? { custom: u.src || "custom" } : {}), gunnery: u.gunnery, piloting: u.piloting,
        ...(u.ammo && Object.keys(u.ammo).length ? { ammo: u.ammo } : {}),
        ...(u.start && Object.keys(u.start).length ? { start: u.start } : {}),
        ...(u.crew2 ? { crew2: u.crew2 } : {}), ...UT.aboardOut(t, u), ...UT.suitsOut(u),
        ...(u.c3 && u.c3.net ? { c3: { net: u.c3.net } } : u.c3 && u.c3.parent_ui != null ? { c3: { parent: sideName(t, u.c3.parent_ui) } } : {}) })),
      zone: zoneOf(t, ti) })),
    // the Core Rulebook mode walks every team on from its own chosen side too (the owner, 2026-12-12: "Would still be constrained by the starting sides chosen per team")
    zone_mode: lab.deploy.mode, zone_opposite: lab.deploy.mode === "random" && lab.deploy.opposite && live.length === 2,
    board: boardOfSetup(), ...lentMaps(boardOfSetup()),
    battles: +$("battles").value || 20,
    seed: +$("seed").value || 0,
    threads: +$("threads").value || 0,
    ...($("full-power").checked ? { full_power: true } : {}),
    max_turns: +$("max-turns").value || 100,
    ...(Object.keys(lab.options).length ? { options: lab.options } : {}),
  };
}

function save() {
  try { localStorage.setItem(STORE, JSON.stringify({ teams: lab.teams, map: lab.map, battles: $("battles").value, seed: $("seed").value, threads: $("threads").value, fullPower: $("full-power").checked, maxTurns: $("max-turns").value, options: lab.options, deploy: lab.deploy, spectate: !!lab.spectate })); } catch (e) { /* storage off: nothing kept */ }
  $("estimate").textContent = "";           // an edit makes the last estimate stale
  drawCommit();
}

// a saved run's C3 link ({"parent": "<side name>"} or {"net"}) back to the page's form (the parent by its place in the team)
function c3FromSetup(t, c3) {
  if (!c3) return undefined;
  if (c3.net) return { net: c3.net };
  const n = t.units.length;
  const i = t.units.findIndex((_, j) => (n > 1 ? `${t.name} ${j + 1}` : t.name) === c3.parent);
  return i >= 0 ? { parent_ui: i } : undefined;
}
// a unit entry keeps the ammunition chosen for its bins (N5)
const withAmmo = (entry, ammo, c3, start, crew2, aboard, suits) => (entry ? { ...entry, ...(suits ? { suits } : {}), ...(aboard != null ? { aboard } : {}), ...(crew2 ? { crew2 } : {}), ...(ammo && Object.keys(ammo).length ? { ammo } : {}), ...(c3 ? { c3 } : {}), ...(start && Object.keys(start).length ? { start } : {}) } : entry);

function unitEntry(id, g = 4, p = 5) {
  const u = lab.byId.get(id);
  if (!u) return UT.newcomer(id, g, p);
  return { id, name: u.name, tons: u.tons, bv: u.bv, gunnery: g, piloting: p };
}

function restore() {
  let saved = null;
  try { saved = JSON.parse(localStorage.getItem(STORE) || "null"); } catch (e) { saved = null; }
  if (DEMO) saved = null;     // the demo always opens on the setup its results came from
  if (saved && saved.teams && saved.teams.length >= 2) {
    lab.teams = saved.teams.map((t) => ({ ...t, units: t.units.map((u) => withAmmo(u.mtf ? modifiedEntry(u.mtf, u.base || u.id, u.gunnery, u.piloting, { bv: u.bv, custom: u.custom, src: u.src }) : unitEntry(u.id, u.gunnery, u.piloting), u.ammo, u.c3, u.start, u.crew2, u.aboard, u.suits)).filter(Boolean) }));
    lab.map = { ...lab.map, ...saved.map };
    // a page saved before the single-board choice went (2026-12-21) comes back as a 1 x 1 grid holding that board
    if (lab.map.mode === "one") Object.assign(lab.map, { mode: "stitch", cols: 1, rows: 1, cells: [lab.map.one || null], cell: 0 });
    delete lab.map.one;
    lab.options = saved.options || {};
    lab.deploy = { ...lab.deploy, ...(saved.deploy || {}) };
    lab.spectate = !!saved.spectate;
    $("battles").value = saved.battles || 20; $("seed").value = "";   // blank on every visit = a new seed each run (the owner, 2026-12-03: "Blank should be the default"); a fixed seed is typed in, or comes with a loaded setup, for that visit only
    $("threads").value = saved.threads || 0; $("max-turns").value = saved.maxTurns || 100;
    $("full-power").checked = !!saved.fullPower; $("threads").disabled = $("full-power").checked;
  } else {
    const start = DEMO ? DEMO.setup : { teams: [{ name: "Red", bot: "gladiator", units: [{ unit: "Atlas AS7-K.mtf" }, { unit: "Griffin GRF-1N.mtf" }] },
      { name: "Blue", bot: "gladiator", units: [{ unit: "Awesome AWS-8Q.mtf" }, { unit: "Hunchback HBK-4G.mtf" }] }], board: lab.info.default_board, battles: 20, seed: "" };
    lab.teams = start.teams.map((t, i) => ({ name: t.name, colour: t.colour || defaultColour(i), bot: t.bot, units: t.units.map((u) => unitEntry(u.unit, u.gunnery ?? 4, u.piloting ?? 5)).filter(Boolean) }));
    lab.map.cells = [typeof start.board === "string" ? start.board : lab.info.default_board];
    $("battles").value = start.battles; $("seed").value = start.seed;
  }
  lab.map.cells = lab.map.cells.map((c) => (lab.boardById.has(c) ? c : null));
  if (lab.map.mode === "stitch" && lab.map.cols * lab.map.rows === 1 && !lab.map.cells[0]) lab.map.cells = [lab.info.default_board];   // the first visit starts on the default board
  $("team-count").value = lab.teams.length;
}
