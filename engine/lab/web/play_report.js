"use strict";
// BATTLEROM play page, part 6 of 6: the end, menu, report, tabletop view. The parts: see the top of play.js.
// ---------------------------------------------------------------- the end, the menu, the look
function finish(end) {
  if (ONL) {
    // ONLINE WATCHERS: the host's lobby sends the end on to everyone watching (what this page's end shows: no replay record, no order list)
    if (ONL.feedEnd && !PB.watch) { try { ONL.feedEnd({ units: end.units, effects: end.effects, log: end.log, winner: end.winner, turns: end.turns, decisions: end.decisions, capped: !!(end.line && end.line.capped), seed: end.seed, sides: BoardArt.sides(end.replay) }); } catch (e) { console.error(e); } }
    try { ONL.gameOver(); } catch (e) { /* the Lab tab is gone */ }
  }
  S.over = true; S.units = end.units; if (end.effects) { S.effects = end.effects; MV.setEffects(end.effects); } S.req = null; S.decl = null;
  if (!S.board && end.replay && end.replay.board) { S.board = end.replay.board; COLOURS = end.replay.colours || COLOURS; fullFrom(end.replay); buildMap(); S.needFocus = true; }   // a battle that ends without asking anything (a team handed to a bot): the board used to come only with a question, so the map stayed empty
  if (end.log) feedLog(end.log);
  releaseLog("over");
  setPhase("Battle over");
  // GET RESULTS (bug B21): opens the Lab's Results tab with this battle's statistics
  S.end = end; dropSave();
  redraw();
  if (typeof TT !== "undefined") setTimeout(() => TT.candidateOver(), 0);
  // ON THE TURN LIMIT the board is destroyed first and the card waits for it (play_playback.js, pbBarrage). Everything above (the record, the saved
  // game, the watchers' end) is done already: leaving the page in the middle loses nothing.
  if (end.capped || (end.line && end.line.capped)) { pbBarrage(end.seed || 1, end.sides || BoardArt.sides(end.replay)).catch((e) => console.error(e)).then(() => endCard(end)); return; }
  endCard(end);
}
function endCard(end) {
  // watched in the Lab's Viewer: it has its own Back button, and this one battle must not replace the run's results
  if (S.setup && S.setup.viewer) { ask(`<h3>Battle over</h3><div class="msg">${end.winner === "Draw" ? "A draw" : esc(end.winner) + " wins"} after ${end.turns} turns.</div><div class="row"><button class="go" data-act="rec">Go back in time</button><button data-act="save-file">Save game to a file</button><button data-act="report">Show the report</button></div>`); return; }
  if (S.watchOnline) { ask(`<h3>Battle over</h3><div class="msg">${end.winner === "Draw" ? "A draw" : esc(end.winner) + " wins"} after ${end.turns} turns.</div><div class="row"><button data-act="report">Show the report</button><button data-act="lab">Return to the lobby</button></div>`); return; }
  ask(`<h3>Battle over</h3><div class="msg">${end.winner === "Draw" ? "A draw" : esc(end.winner) + " wins"} after ${end.turns} turns. ${end.decisions} decisions recorded.</div><div class="row"><button class="go" data-act="get-results">Get Results</button>${end.replay ? '<button class="go" data-act="watch-replay">Watch replay</button>' : ""}<button data-act="rec">Go back in time</button><button data-act="save-file">Save game to a file</button><button data-act="report">Show the report</button><button data-act="lab">Return to setup</button></div>`);
}
// WATCH REPLAY (the owner, 2026-11-27, P15 step 1): the game just played, in the Lab's replay viewer. The engine recorded it as it was
// played (play_session.rs, "replay"), YOUR moves included; the viewer page is shown over the game in a frame, with a way back.
async function watchReplay() {
  const end = S.end; if (!end || !end.replay) return;
  // the Lab's Replay tab shows it (play.html?replay=1 inside it): the record of THIS game, your moves included, with the setup and the order list so
  // that "Play from here" can start a game from any action
  let handed = handReplay({ record: end.replay, setup: S.setup || null, orders: end.orders || null, seed: end.seed });
  if (handed !== true) handed = await handed;     // no wait for a replay localStorage took: a browser opens a new tab only straight from the click
  if (!handed) { showCard('<b>Watch replay</b><div class="msg">This browser will not hand the replay over (storage is full or off).</div>'); return; }
  toLab("index.html?replay=1", "tab");
}
// WHO PLAYED EACH TEAM, for the Results tab: the team's own bot (or the person), then whoever it was handed to on the way (the order list's `branch`
// events: `control`, or a `meddle`, one decision by the person; INTEGRATION__ORDER_FORMAT.md)
function teamDrivers(t, events) {
  let who = [t.bot || "gladiator"];
  const at = (b) => b.after_step ?? Infinity;             // no step: handed over where the saved game was resumed, after every other
  for (const b of (events || []).map((e) => e.branch).filter(Boolean).sort((x, y) => (at(x) === at(y) ? 0 : at(x) - at(y)))) {
    for (const c of b.control || []) if (c.team === t.name) who = at(b) === 0 ? [c.by] : [...who, c.by];     // step 0: before anything was played
    if (b.meddle && b.meddle.team === t.name) who.push("human");
  }
  return [...new Set(who)];
}
// the finished game as a one-battle run file for the Lab (lab.js openPlayedGame); the setup is the one the Lab handed over
// the unit files a battle carries with it (custom and edited units): unit_figs.js builds a body from one whose chassis has no model
const ownUnits = (setup) => { window.OWN_UNITS = ((setup || {}).teams || []).flatMap((t) => t.units || []).map((u) => u.mtf_text).filter(Boolean); };

async function getResults() {
  const end = S.end; if (!end || !end.line) return;
  let setup = S.setup || null; if (!setup) try { setup = JSON.parse(localStorage.getItem("bm_play_setup") || "null"); } catch (e) { setup = null; }
  if (!setup) { showCard('<b>Get Results</b><div class="msg">This game was not started from this browser\'s setup page, so its setup is not here to open the results with.</div>'); return; }
  // a run's setup names bots only: the person's team is filed under the default bot (the statistics come from the battle line; a replay
  // opened from the Results tab would be the bots' battle, not this game; `drivers` says who really played, for the Results tab: recording the person's game is the saved-game work, P2 / P11)
  const teams = (setup.teams || []).map((t) => ({ ...t, ...(t.bot === "human" ? { bot: "gladiator" } : {}), drivers: teamDrivers(t, end.orders && end.orders.events) }));
  const file = { replay: end.replay, played_orders: end.orders, played_setup: setup, battlerom_run: 1, played: true, setup: { ...setup, teams, battles: 1, seed: +end.seed || setup.seed || 1 }, lines: [end.line], crashed: [], seconds: 0, unit_files: {} };
  // the replay record rides along so the Replay tab can show YOUR moves
  let kept = stash(localStorage, "bm_play_result", file);
  if (kept !== true) kept = await kept;     // no wait when localStorage took it: a browser opens a new tab only straight from the click
  if (!kept) { showCard('<b>Get Results</b><div class="msg">This browser will not let the page hand the results over (storage is full or off).</div>'); return; }
  toLab("index.html", "tab");
}
// ---------------------------------------------------------------- the report (the owner, 2026-11-22)
// It must not give anything away early: bot reasoning is never shown; a movement line appears once that unit has moved; everything about the
// firing, physical and heat phases waits until that phase is over (the first question of a later phase). The report is a pop-up over every
// screen and button until it is closed; after the firing phase a combat report opens by itself.
// "tag" (bug B16, the owner 2026-11-22: "since TAG is used in its own sub phase it would be reported before the ranged attack phase
// begins"): a TAG attack is resolved before any weapon is declared (Core p.200), so its lines are shown as soon as they come.
const SEC = { move: 0, ranged: 1, phys: 2, heat: 3, tag: -1 };
const GROUP = { deploy: 0, move_order: 0, movement: 0, stand_up: 0, boost: 0, jump_boost: 0, spot: 1, tag: 1, device: 1, homing: 1, shield: 0, choice: 0, fire_order: 1, target: 1, declaration: 1, physical: 2, end_phase: 3, over: 9 };
S.queue = []; S.shown = []; S.fresh = []; S.lastSec = "move";
function secOf(l) {
  if (/\[Movement select\]|Firing order/.test(l)) return "hide";
  if (/\[Movement\]|=== TURN|Initiative|Deployment/.test(l)) return "move";
  if (/\[Physical\]/.test(l)) return "phys";
  if (/\[Heat\]|-- end of turn/.test(l)) return "heat";
  if (/\[TAG\]|\[CHAFF\]|\[MINES\]/.test(l)) return "tag";
  if (/\[Resolve\]/.test(l)) return "ranged";
  if (/\[Ranged\]|\[Spot|\[Fire\]|\bAMS\b/i.test(l)) return "ranged";
  return S.lastSec;                                         // an indented result line belongs to the line above it
}
// NO RULE PAGES IN THE LOG (the owner, 2026-12-20: "The log information for the Arrow IV attack also still includes help text including page numbers"; the standing
// rule: players know the rules, page references are for the code): the engine's lines keep their citations, the page drops them as the lines arrive. A reference is
// a parenthesis holding nothing else ("(p.182)", "(pp.182-183)", "(TO:AUE p.136)", "(IO p.91)") or the last clause of one ("; p.70", ", p.182"); a ruling's
// date and its giver ("; the owner 2026-12-12, forum ruling") go the same way
const REF = "(?:[A-Z][A-Za-z:]*\\s+)?pp?\\.\\s?\\d[\\d\\u2013,\\- ]*";
const NO_REFS = [new RegExp("\\s*\\(" + REF + "\\)", "g"), new RegExp("\\s*[;,]\\s*" + REF + "(?=[;)])", "g"), new RegExp("\\s*[;,]\\s*" + REF + "(?=\\))", "g"), /;\s*the owner \d{4}-\d\d-\d\d[^)]*(?=\))/g, /\s*\(\s*\)/g];
const noRefs = (l) => (typeof l === "string" && /\bpp?\.\s?\d|the owner \d{4}/.test(l) ? NO_REFS.reduce((t, re) => t.replace(re, ""), l) : l);
function feedLog(lines) { for (let l of lines) { l = noRefs(l); S.log.push(l); const s = secOf(l); if (s !== "hide") { S.lastSec = s; S.queue.push({ l, s }); } } }
function releaseLog(kind) {
  const g = GROUP[kind] ?? 0; let fired = false, any = false;
  while (S.queue.length) {
    const q = S.queue[0], o = SEC[q.s];
    if (o !== 0 && g === o) break;                        // that phase is still going on: hold it (and everything after it)
    if (q.s === "tag" && (kind === "tag" || kind === "device")) break;          // the TAG step is still going (the next unit's TAG question): its report opens when the step is over (the owner, 2026-12-07)
    S.queue.shift(); S.shown.push(q.l); any = true;
    if (q.s === "ranged" || q.s === "phys" || q.s === "tag") { S.fresh.push(q.l); fired = true; }
    // MOVEMENT-PHASE EVENTS (the owner, 2026-11-29, P18 item 15: "The owner is falling and cannot see why"): a fall or damage in the movement phase is
    // when the player can still rethink the rest of their MP, so it raises the pop-up with the lines that led up to it (the piloting roll, the cause)
    if (q.s === "move") {
      if (/^\s*=== TURN|^\s*Initiative/.test(q.l)) S.mvBuf = [];
      (S.mvBuf = S.mvBuf || []).push(q.l);
      if (/fell at|Failed - falls|automatic fall|armor pts destroyed|damage applied to structure|falls\b/i.test(q.l)) { S.fresh.push(...S.mvBuf); S.mvBuf = []; fired = true; }
      else if (/\[Movement\] .+?: \S+ \S+ -> \S+ \S+, (Run|Walk|Jump|Stand Still)/.test(q.l)) S.mvBuf = [];
    }
  }
  if (any) renderReport();
  // NOT OVER THE PERSON'S OWN FIRE-PHASE QUESTION (bug PP1, the owner 2026-12-03: "Not sure why the combat report popped up"; 2026-12-07: "the report
  // popped up before he could assign the round"): while a question of the fire phase is open for this person (TAG, spot, homing, declaration, ...)
  // the report does not cover it; the new lines wait (S.fresh keeps them) and the Report button is marked, so they are one tap away. At the end of
  // the fire phase (the first question of a later phase) the report opens by itself as before, with these lines in it.
  if (fired) { if (S.req && GROUP[kind] === 1) { S.repNew = true; syncRepBtn(); } else openReport(true); }
}
const esc2 = (s) => esc(s).replace(/AMM/g, "attacker movement").replace(/TMM/g, "target movement").replace(/LOS/g, "line of sight");
const RAN = { Run: "ran", Walk: "walked", Jump: "jumped", "Stand Still": "stood still" };
// a weapon as the report names it: the weapon name width sheet's full name ("ISERLargeLaser" -> "ER Large Laser"; the owner, 2026-12-15, the abbreviation pass);
// a name the sheet has not got, or a line that is not a bare weapon name, stays as the engine wrote it
const repWeapon = (n) => { const t = String(n).trim(), r = /\s*\((?:R|Rear)\)$/i.exec(t), f = wnFit(t, 35); return f ? f + (r ? " (rear)" : "") : t; };
// the place inside a building ("0810i", CORE_BUILDINGS) as a person reads it
const fmtLine = (l) => fmtLineAs(l).replace(/\b(\d{4}|\d{6})i\b/g, "$1 (inside)");
function fmtLineAs(l) {
  let m;
  if ((m = /\[Movement\] (.+?): (\S+) (\S+) -> (\S+) (\S+), (Run|Walk|Jump|Stand Still) \((\d+) MP, (\d+) hex(?:es)?, (\d+) heat; budget walk (\d+) \/ run (\d+) \/ jump (\d+)\)/.exec(l)))
    return `<div class="rm"><b>${esc(m[1])}</b> ${RAN[m[6]]}${m[6] === "Stand Still" ? "" : ` to ${m[4]} (facing ${m[5]})`} &middot; ${m[7]} movement points (of ${m[6] === "Run" ? m[11] : m[6] === "Jump" ? m[12] : m[10]}), ${m[8]} hex${m[8] === "1" ? "" : "es"} moved &middot; movement heat ${m[9]}</div>`;
  if ((m = /\[Movement\] (.+)/.exec(l))) return `<div class="rm">${esc(m[1])}</div>`;
  if ((m = /\[Ranged\] (.+?) -> (.+?): range (\d+), base TN (\d+) \((.*?)\); (firing nothing|firing (\[.*?\]))/.exec(l)))
    return `<div class="rh"><b>${esc(m[1])} &rarr; ${esc(m[2])}</b> &middot; range ${m[3]} &middot; base to-hit ${m[4]} <small>(${esc2(m[5])})</small><br>${m[7] ? "firing " + esc(m[7].replace(/[\[\]']/g, "").split(",").map(repWeapon).join(", ")) : "fires nothing"}</div>`;
  if ((m = /^\s{4}(.+?): needs (\d+)(.*?), rolled (\d+) -> (.+)$/.exec(l))) {
    const hit = /\bhit\b/i.test(m[5]) && !/miss/i.test(m[5]);
    return `<div class="rs ${hit ? "hit" : "miss"}"><b>${esc(repWeapon(m[1]))}</b> needs ${m[2]}${esc(m[3])}, rolled ${m[4]}: ${hit ? "HIT" : "miss"} <small>${hit ? esc(m[5].replace(/^hit\W*/i, "")) : ""}</small></div>`;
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
// THE REPORT, ATTACK BY ATTACK (bugs B17-B20, the owner 2026-11-22). The engine rolls every attack as it is declared and applies the damage
// later (declaration and resolution are separate in the game); each resolved attack's lines start with "[Resolve] A -> T: weapon". The
// report puts those lines straight under that attack's roll, so a hit shows where it landed and what it did before the next attack (B17);
// the damage lines are boiled down to "-> Blue 3 Right Torso: armour 11 -> 6" (B18); a critical hit shows only the slot hit, highlighted,
// without the pool or the slot lists (B19); each phase gets a heading and the report opens at the start of the latest one (B20).
const PHASE_NAME = { move: "Movement", tag: "TAG", ranged: "Weapon attacks", phys: "Physical attacks", heat: "Heat and End Phase" };
const RESOLVE_END = /^\s*\[(Ranged|Heat|Physical|Movement|End|TAG|Spot|Resolve)\]|^\s*-- end of turn|=== TURN|^PSR trigger|^Attack Phase PSR|^\s*Initiative/;
// UNITS BY THEIR NAMES, IN THEIR TEAM'S COLOUR (the owner, 2026-11-27: "Logs should refer to units by their name, not Red 1. Names should be colour coded by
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
// a name keeps its team colour and gets an outline of the opposite brightness, so a dark blue name does not sink into the dark report (the owner, 2026-12-03)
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
    const m = /^\s*\[Resolve\] (.+?) -> (.+?): (.+?)( \(missed; .*\))?$/.exec(lines[i]);
    if (!m) { keep.push(lines[i]); continue; }
    const body = [];
    while (i + 1 < lines.length && !RESOLVE_END.test(lines[i + 1])) body.push(lines[++i]);
    // A MISS'S OWN BLOCK (a homing or artillery round striking the hex, a swarm flying on) says so in its first line, "<weapon> missed by 3: ...", or in its heading. The word
    // was looked for anywhere in the block, and every missile hit has it ("damage (MISSILE)"): a missed rack showed what the next rack of its kind had done
    const k = `${m[1]}|${m[2]}|${m[3]}`, miss = !!m[4] || /^\s*\S.*? (?:missed by \d|homing missile misses )/.test(body[0] || "");
    (blocks.get(k) || blocks.set(k, []).get(k)).push({ target: m[2], body, miss });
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
      // a hit takes the next hit of that weapon, a miss the next block that tells of a miss
      const q = blocks.get(`${who[0]}|${who[1]}|${roll[1]}`), hit = /-> HIT/.test(l), at = q ? q.findIndex((x) => x.miss !== hit) : -1;
      const blk = at >= 0 ? q.splice(at, 1)[0] : null;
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
  // the critical check's roll is always shown (the owner, 2026-11-24: "The dice rolls for critical hits should be shown"); the slot roll, like the
  // other detail dice (hit location, cluster), only with "Dice details" on (the owner: "Showing dice rolls may need to be an optional setting")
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
// ONE LINE PER EVENT (the owner, 2026-12-23: "Unit A moves to hex / Unit B moves to Hex. / A Shoots at B / B shoots at A. / A Punches B / A is at 7 Heat / B is at 0
// heat / C Restarts. On each line there is the option for Details. This will open up the full report with all the dice rolls for that event"). The report and REC's Log
// read the engine's lines through this one reader. It does not rewrite them: it only says which lines belong together, so an event's Details are its own lines through
// reportHtmlRaw, as the report always showed them, and a line it does not know becomes an event of its own. No line is lost, except bot reasoning, which is never shown.
//   {k, sec, turn, u, o, w, at: [the numbers of its lines], lines}; k: turn | init | deploy | move | slip | psr | spot | nolos | fire | swarm | phys | heat | power | crippled | dead | end | line
const EV_SKIP = /\[Movement select\]|Firing order|fires in order|back for the Physical phase \(plans/;
function eventsOf(lines) {
  const evs = []; let cur = null, pend = [], sec = "move", turn = 0, m;
  const gone = new Set(), twist = {};
  const add = (e, k, x) => { e.at.push(k); e.lines.push(x); return e; };
  const open = (k, i, l, more) => { cur = { k, sec, turn, at: [], lines: [], ...more }; evs.push(cur); for (const [j, x] of pend) add(cur, j, x); pend = []; return add(cur, i, l); };
  const find = (f) => { for (let i = evs.length - 1; i >= 0 && evs[i].turn === turn; i--) if (f(evs[i])) return evs[i]; return null; };
  lines.forEach((l, i) => {
    if (!l.trim() || EV_SKIP.test(l)) return;
    if (/=== TURN/.test(l)) { turn = +(/\d+/.exec(l) || [0])[0]; sec = "move"; open("turn", i, l); cur = null; return; }
    if (/\[Ranged\]|\[Resolve\]|\[Spot|\[Fire\]|\bAMS\b|Attack Phase PSR/.test(l) && !/Physical Attack Phase/.test(l) && sec !== "phys") sec = "ranged";
    else if (/\[TAG\]/.test(l)) sec = "tag"; else if (/\[Physical\]/.test(l)) sec = "phys"; else if (/\[Heat\]|\[End\]|-- end of turn/.test(l)) sec = "heat";
    if (/^\s*Deployment/.test(l)) { if (cur && cur.k === "deploy") add(cur, i, l); else open("deploy", i, l); return; }
    if (/^\s*Initiative/.test(l)) { open("init", i, l); return; }
    if ((m = /\[Movement\] (.+?): (?:(\S+)(?: \S+)?|off the board) -> (\S+?)(?: ([A-Z]{1,2}))?, ([A-Z][A-Za-z ]+?)(?: \(\d+ MP, | after \d+ MP \()(\d+) hex/.exec(l))) { open("move", i, l, { u: m[1], to: m[3], mode: m[5], hexes: +m[6] }); return; }
    if ((m = /\[Movement\] (.+?): still prone at/.exec(l))) { open("move", i, l, { u: m[1], prone: true }); return; }
    // a sideslip: the roll, and where it ended up
    if ((m = /\[Movement\] (.+?): sideslip roll leaving/.exec(l))) { open("slip", i, l, { u: m[1] }); return; }
    if (cur && cur.k === "slip" && /slips into|slipped, and stands/.test(l)) { cur.to = (/(?:slips into|stands at) (\d{4})/.exec(l) || [])[1]; add(cur, i, l); return; }
    // the throws to get up come before the line of the move they belong to
    if (/^(Stand attempt|Insufficient MP|Cannot stand|No running MP)/.test(l) || (pend.length && !/^\s*\[(?!STANDARD|[A-Z]+\/)/.test(l) && !/PSR/.test(l))) { pend.push([i, l]); return; }
    // the pilot's rolls to stay on their feet, with what called for them
    if (/^PSR trigger|: (?:Movement|Attack|Physical Attack) Phase PSR|^FALL \(|^Automatic fall/.test(l)) {
      const who = (/^(.+?): .*?Phase PSR/.exec(l) || /^FALL \(.*?\): (.+?) takes/.exec(l) || [])[1];
      if (!cur || cur.k !== "psr" || (/^PSR trigger/.test(l) && cur.rolled)) open("psr", i, l); else add(cur, i, l);
      if (who) { cur.rolled = true; cur.u = cur.u || who; } if (/^FALL/.test(l)) cur.fell = true; return;
    }
    if ((m = /\[(?:Spot|Ranged)\] (.+?):? spots (.+?) for indirect fire/.exec(l))) { if (cur && cur.k === "spot" && cur.u === m[1]) add(cur, i, l); else open("spot", i, l, { u: m[1], o: m[2] }); return; }
    if ((m = /\[Ranged\] (.+?): no LOS to (.+?) - holds fire/.exec(l))) { open("nolos", i, l, { u: m[1], o: m[2] }); return; }
    if ((m = /\[End\] (.+?) is now CRIPPLED/.exec(l))) { open("crippled", i, l, { u: m[1] }); return; }
    if ((m = /\[Ranged\] (.+?) (?:twists its torso|turns its turret|reverses its arms|flips its arms)/.exec(l))) { (twist[m[1]] = twist[m[1]] || []).push([i, l]); return; }
    if ((m = /\[Ranged\] (.+?) -> (.+?): range \d/.exec(l))) { pend = twist[m[1]] || []; delete twist[m[1]]; open("fire", i, l, { u: m[1], o: m[2] }); return; }
    if ((m = /\[Ranged\] (.+?) -> (.+?): (?:declares a|the)? ?SWARM/.exec(l))) { open("swarm", i, l, { u: m[1], o: m[2], w: /declares/.test(l) ? "declares" : "" }); return; }
    if ((m = /\[Resolve\] (.+?) -> (.+?): /.exec(l))) { const e = find((x) => x.k === "fire" && x.u === m[1] && x.o === m[2]); if (e) add((cur = e), i, l); else open("fire", i, l, { u: m[1], o: m[2] }); return; }
    if ((m = /\[Physical\] (.+?) -> (.+?): (\w+).*? needs /.exec(l))) {
      if (cur && cur.k === "phys" && cur.u === m[1] && cur.o === m[2]) add(cur, i, l); else open("phys", i, l, { u: m[1], o: m[2], w: m[3] });
      return;
    }
    // "kick (Left Leg) hits Blue 1's Left Leg for 20.": the attack it was, the first of that kind on that unit whose blow has not landed yet
    if ((m = /^\s{4}(.+?) hits (.+?) for \d+\.$/.exec(l))) {
      const hit = (x) => x.lines.filter((q) => q.includes(`: ${m[1]} needs `) && /-> HIT/.test(q)).length, landed = (x) => x.lines.filter((q) => q.startsWith(`    ${m[1]} hits `)).length;
      const e = evs.find((x) => x.turn === turn && x.k === "phys" && (m[2] === x.o || m[2].startsWith(x.o + "'s")) && hit(x) > landed(x));
      if (e) { add((cur = e), i, l); return; }
    }
    if ((m = /\[Heat\] (.+?): \d+ \+ .* -> (\d+)$/.exec(l))) { open("heat", i, l, { u: m[1], n: +m[2] }); return; }
    if ((m = /\[Heat\] (.+?): (?:SHUT DOWN|.*(?:restarts|RESTARTED|stays shut down))/.exec(l))) { open("power", i, l, { u: m[1], w: /SHUT DOWN/.test(l) ? "shuts down" : /stays/.test(l) ? "stays shut down" : "restarts" }); return; }
    if ((m = /\[Heat\] (.+?): /.exec(l)) && cur && cur.u === m[1]) { add(cur, i, l); return; }
    if ((m = /-- end of turn \d+: (.+?) @ .*?(?:[[ ,]DESTROYED(?: \((.+?)\))?.*)?$/.exec(l))) {
      if (/[[ ]DESTROYED/.test(l) && !gone.has(m[1])) { gone.add(m[1]); evs.push({ k: "dead", sec, turn, u: m[1], w: m[2] || "", at: [i], lines: [l] }); }
      const e = find((x) => x.k === "end"); if (e) add((cur = e), i, l); else open("end", i, l); return;
    }
    if (/^\s*>>>/.test(l)) { open("line", i, l); cur = null; return; }
    if (cur && !/^\s{0,2}\[(?!STANDARD|[A-Z]+\/)/.test(l)) { add(cur, i, l); return; }
    open("line", i, l, { u: (/\] (.+?)(?::| (?:picks up|declares|drops|turns|twists|reverses))/.exec(l) || [])[1] });
  });
  // the units gone this turn come before the turn's closing line
  for (let i = 1; i < evs.length; i++) if (evs[i].k === "dead" && evs[i - 1].k === "end") { const e = evs[i - 1]; evs[i - 1] = evs[i]; evs[i] = e; i = Math.max(0, i - 2); }
  for (const k of Object.keys(twist)) for (const [i, l] of twist[k]) evs.push({ k: "line", sec: "ranged", turn, u: k, at: [i], lines: [l] });
  if (pend.length) open("line", pend[0][0], pend.shift()[1]);
  return evs;
}
const EV_MOVE = { Run: "runs", Walk: "walks", Jump: "jumps", Cruise: "cruises", Flank: "flanks" }, EV_HIT = { punch: "punches", kick: "kicks", push: "pushes", charge: "charges" };
// an event as one plain line (html; the unit names still as the engine writes them)
function eventText(e) {
  // a fall names the 'Mech, not the unit: its unit where only one is that 'Mech
  const who = (n) => { const u = S.units.some((x) => x.name === n) ? [] : S.units.filter((x) => x.mech === n); return u.length === 1 ? u[0].name : n; };
  const b = (u) => `<b>${esc(who(u))}</b>`, rolls = () => e.lines.filter((l) => / needs -?\d+.*rolled \d+ -> /.test(l)), hits = () => rolls().filter((l) => /-> HIT/.test(l)).length;
  const dmg = () => e.lines.reduce((s, l) => s + +((/ hit for (\d+):$/.exec(l) || / connect \((\d+) dmg\)/.exec(l) || /^\s{4}\S.* hits .+ for (\d+)\.$/.exec(l) || / takes (\d+) falling damage/.exec(l) || [])[1] || 0), 0);
  const after = () => { const n = rolls().length, h = hits(), d = dmg(); return n ? `: ${n === 1 ? (h ? "hit" : "missed") : h ? `${h} of ${n} hit` : "all missed"}${d ? `, ${d} damage` : ""}` : ""; };
  switch (e.k) {
    case "init": { const m = /Initiative: (.+?) lost the roll/.exec(e.lines[0]); return m ? `${b(m[1])} moves first` : fmtText(e.lines[0]); }
    case "deploy": return "The units take their places";
    case "move": { const up = e.lines.some((l) => /is standing|stood up/.test(l)), tried = e.lines.some((l) => /^Stand attempt/.test(l));
      if (e.prone) return `${b(e.u)} ${tried ? "can't get up" : "stays down"}`;
      return `${b(e.u)} ${up ? "stands up" : ""}${e.hexes ? `${up ? " and " : ""}${EV_MOVE[e.mode] || "moves"} to ${esc(hexText(e.to))}` : up ? "" : /Still|Stationary/.test(e.mode) ? "stands still" : "turns in place"}`; }
    case "psr": return `${b(e.u || "The unit")} ${e.fell ? `falls${dmg() ? `: ${dmg()} damage` : ""}` : "stays on its feet"}`;
    case "slip": return `${b(e.u)} ${e.to ? `sideslips to ${esc(hexText(e.to))}` : e.lines.some((l) => /Failed/.test(l)) ? "sideslips" : "holds its line through the turn"}`;
    case "swarm": { const l = e.lines[0], d = /does (\d+) damage/.exec(l); return `${b(e.u)} ${e.w ? "goes to swarm" : "swarms"} ${b(e.o)}${d ? `: ${d[1]} damage` : / needs /.test(l) ? (/HIT/.test(l) ? ": holds on" : ": missed") : ""}`; }
    case "fire": return !rolls().length && e.lines.some((l) => /firing nothing/.test(l)) ? `${b(e.u)} holds its fire` : `${b(e.u)} shoots at ${b(e.o)}${after()}`;
    case "spot": return `${b(e.u)} spots ${b(e.o)} for indirect fire`;
    case "nolos": return `${b(e.u)} holds its fire: no line of sight to ${b(e.o)}`;
    case "crippled": return `${b(e.u)} is crippled`;
    case "phys": return `${b(e.u)} ${EV_HIT[e.w] || "attacks"} ${b(e.o)}${after()}`;
    case "heat": return `${b(e.u)} is at ${e.n} heat`;
    case "power": return `${b(e.u)} ${e.w}`;
    case "dead": return `${b(e.u)} is destroyed${e.w ? `: ${esc(e.w.toLowerCase().replace(/ destroyed$/, ""))}` : ""}`;
    case "end": return "End of the turn";
    default: return fmtText(e.lines[0]);
  }
}
// FLAGS (the owner, 2026-12-23: "If something important happened like internal structure damage, critcial hits, ammo explosions, pilot hits happens during that event
// Flags appear marking it"; "Only show new events.  A location destroyed event would override the critical events in that location."; "can also use an xN multiplier,
// like if there were say 3 head hits in a turn on the same mech"): read from the event's own lines, so a flag is always this event's doing. What happened to a location
// is counted by location: once the event has destroyed it, that is the flag, and its critical hits, structure damage and head hits are not. A head hit always hurts the
// pilot, so "Pilot hit" is for the other ways (a fall, an explosion, heat). A charge or a death from above hurts both units: the attacker's flags carry its name.
// Returns [[class, words, whose]], whose = null: the line's own target (or the unit itself).
function eventFlags(e) {
  if (e.k === "end") return [];
  const by = new Map(); let who = null, loc = "", m;
  const F = () => by.get(who) || by.set(who, { boom: {}, dead: new Set(), gone: new Set(), crit: [], struct: new Set(), head: 0, pilot: 0 }).get(who);
  for (const l of e.lines) {
    // whose location the next lines are about, and which
    if ((m = /^\s+(?:Charge|DFA)( \(attacker\))?: \d+ to .+'s (.+)\.$/.exec(l))) { who = m[1] ? e.u : null; loc = m[2]; continue; }
    if ((m = / incoming to (.+?) \(/.exec(l)) || (m = /damage (?:transfers|remains, transfers) to (.+?)\.?$/.exec(l)) || (m = /Explosion reaches (.+?)\. /.exec(l))) loc = m[1];
    if ((m = /applied to structure \[[^\]]+\] \((\d+) -> (\d+)/.exec(l))) { if (+m[2] < +m[1]) F().struct.add(loc); } else if ((m = /^\s+(\d+) structure damage taken/.exec(l)) && +m[1]) F().struct.add(loc);
    // the slot list under a critical hit names its location, also after an explosion has gone on to the next one
    if ((m = /^\s+Current crit slots in (.+?): /.exec(l))) { const c = F().crit; if (c.length) c[c.length - 1] = m[1]; continue; }
    if ((m = /CRITICAL HIT at (.+?): /.exec(l))) F().crit.push(m[1]); else if (/^\s*\d+\/\d+ Criticals: (?!.* slot roll: ).+ hit(?:\.| - )/.test(l)) F().crit.push(loc);
    // a side torso takes its arm with it, one lost earlier too: the arm's flags are replaced, the torso's flag says it
    if ((m = /^\s*(.+?) DESTROYED!/.exec(l)) || (m = /Roll of 12: (.+?) blown off/.exec(l))) { F().dead.add(m[1]); F().gone.add(m[1]); } else if ((m = /^\s*(.+?) also destroyed \(/.exec(l))) F().gone.add(m[1]);
    if (/EXPLOSION \(\d|EXPLODES|explodes as ammunition|ammunition aboard explodes|fuel explodes|MISFEEDS/.test(l)) { const w = /ammo|ammunition|MISFEEDS/i.test(l) ? "Ammo explosion" : "Explosion", b = F().boom; b[w] = (b[w] || 0) + 1; }
    if ((m = /(pilot|MechWarrior) takes (\d+) (?:hit|point)/i.exec(l))) { if (/Head hit/.test(l)) F().head += +m[2]; else F().pilot += +m[2]; }
  }
  const out = [];
  for (const [u, f] of by) {
    const add = (c, w, n) => { if (n) out.push([c, n > 1 ? `${w} x${n}` : w, u]); }, still = (x) => !f.gone.has(x);
    for (const w in f.boom) add("boom", w, f.boom[w]);
    if (f.dead.size) add("gone", `${[...f.dead].join(", ")} destroyed`, 1);
    add("crit", "Critical", f.crit.filter(still).length);
    add("struct", "Structure", [...f.struct].filter(still).length);
    if (still("Head")) add("head", "Head hit", f.head);
    add("pilot", "Pilot hit", f.pilot);
  }
  return out;
}
const fmtText = (l) => fmtLine(l).replace(/^<div[^>]*>|<\/div>$/g, "").replace(/&gt;&gt;&gt;|&lt;&lt;&lt;/g, "").trim();
// Details: everything the engine wrote about the event, every roll with it. An event of one line that the line already tells has none.
const hasDetails = (e) => e.lines.length > 1 || !["line", "spot", "nolos", "crippled", "power", "dead", "turn"].includes(e.k);
const EV_OPEN = new Set();                                 // the events whose Details are open, "<list>:<number>"
function eventRow(e, key, more) {
  const open = EV_OPEN.has(key), d = hasDetails(e);
  return `<div class="ev${more && more.cur ? " cur" : ""}"${more && more.go != null ? ` data-tt-go="${more.go}"` : ""}><span class="evt">${eventText(e)}${eventFlags(e).map(([c, w, u]) => ` <i class="evf f-${c}">${u ? `<b>${esc(u)}</b>: ` : ""}${esc(w)}</i>`).join("")}</span>${d ? `<button class="evb" data-act="ev-details" data-ev="${key}" aria-expanded="${open}">Details</button>` : ""}</div>${d ? `<div class="evd" data-evd="${key}"${open ? "" : " hidden"}>${open ? reportHtmlRaw(e.lines) : ""}</div>` : ""}`;
}
function eventsHtml(evs, name) {
  let out = "", sec = null;
  evs.forEach((e, i) => {
    if (e.k === "turn") { out += fmtLine(e.lines[0]); sec = null; return; }
    if (e.sec !== sec && PHASE_NAME[e.sec]) { out += `<div class="rp" data-ph="${e.sec}">${PHASE_NAME[e.sec]}</div>`; sec = e.sec; }
    out += eventRow(e, `${name}:${i}`);
  });
  return nameHtml(out);
}
let EV_LISTS = {};                                         // the events on show, by list: "rep" (the report), "fire" (the combat report), "rec" (REC's Log)
function evDetails(b) {
  const key = b.dataset.ev, [name, i] = key.split(":"), box = b.closest(".ev").nextElementSibling, open = box.hidden;
  if (open) { EV_OPEN.add(key); box.innerHTML = nameHtml(reportHtmlRaw(EV_LISTS[name][+i].lines)); } else EV_OPEN.delete(key);
  box.hidden = !open; b.setAttribute("aria-expanded", String(open));
}
function renderReport() {
  const r = $("report"); if (!r.firstChild) r.innerHTML = '<div id="rbox"><div class="rgrip" data-act="rgrip" data-flick="1" title="Tap or pull up: full height"><span class="gbar"></span></div><div id="rhead"><b id="rtitle">Report</b></div><div id="rbody"></div></div>';
  const fresh = r.dataset.mode === "fire";
  $("rtitle").textContent = fresh ? "Combat report" : "Report"; S.repTitle = $("rtitle").textContent;   // shown on the Active bar (the report's own title bar is hidden)
  r.classList.toggle("nodice", !O.dice);
  const list = fresh ? "fire" : "rep"; EV_LISTS[list] = eventsOf(fresh ? S.fresh : S.shown);
  $("rbody").innerHTML = eventsHtml(EV_LISTS[list], list) || '<div class="rd">Nothing to report yet.</div>';
  // the Report button opens the whole log at NOW, its newest lines (the owner, 2026-12-20: "When opening the log via the report button. Jump to now in the
  // log."); the lines of a fresh combat report start at the top, in the order they happened
  $("rbody").scrollTop = fresh ? 0 : $("rbody").scrollHeight;
}
const repName = () => (typeof TT !== "undefined" && TT.isOpen() ? "REC" : S.repTitle || "Report");   // the panel's name on the Active bar
// the Report button is the report's Close button while it is open (chrome() writes the same two states when it redraws the panel)
function syncRepBtn() { const b = $("rep-btn"), open = repOpen(); if (b) { b.textContent = open ? "Close" : "Report"; b.dataset.act = open ? "report-close" : "report"; b.classList.toggle("fresh", !open && !!S.repNew); }
  // the report's title rides on the Active bar while it is open (its own title bar is gone, the owner 2026-12-09)
  const t = document.querySelector("#app .line.act .t"); if (t) { let rt = t.querySelector(".rt"); if (open && !rt) { t.insertAdjacentHTML("beforeend", ' &middot; <b class="rt"></b>'); rt = t.querySelector(".rt"); }
    if (rt) { if (open) rt.textContent = repName(); else { rt.previousSibling && rt.previousSibling.nodeType === 3 && (rt.previousSibling.textContent = rt.previousSibling.textContent.replace(/ \u00b7 $/, "")); rt.remove(); } } } }
function openReport(fire) {
  // upright, the report and the wings share the room between the two bars: the report closes them (and a wing opened closes the report)
  if (!UI.wide && (UI.wing.L || UI.wing.R)) { UI.wing = { L: 0, R: 0 }; drawWings(); }
  S.repNew = false;   // the marked Report button (new lines held back during a fire-phase question) is answered by opening it
  const r = $("report"); r.dataset.mode = fire ? "fire" : "all"; renderReport(); r.style.display = "block"; syncRepBtn();
  if (typeof TT !== "undefined") TT.sync();
}
// the combat report's lines are kept until it is CLOSED: clearing them on opening made the next redraw show "Nothing to report yet" (found 2026-12-01)
function closeReport() { S.fresh = []; for (const k of [...EV_OPEN]) if (k.startsWith("fire:")) EV_OPEN.delete(k); $("report").style.display = "none"; $("report").dataset.full = ""; syncRepBtn(); if (typeof TT !== "undefined") TT.sync(); }
// A CLICK OUTSIDE THE OPEN REPORT CLOSES IT, and only that (the owner, 2026-12-20: "after a phase ends and the report pops up, clicking outside of the
// report will automatically close it"): the click is taken in the capture phase, and one on the map or any other place that is not a control is stopped, so it does
// not also select a hex or a unit underneath. A control (a button, the Menu and its items) does its own job as well: it is a click the player meant.
// The buttons that open and close the report keep their own job, and so does the REC strip (moving through the battle is not leaving its report).
// ONLY A PRESS THAT BEGAN WHILE THE REPORT WAS OPEN counts (the owner, 2026-12-23: "Show the report button closes it.  Then doesnt reopen it."): a control acts
// when the finger lifts (play_controls.js, pointerup) and the browser sends the `click` after that, so the very press that had just opened the report
// (Show the report, the Menu's Report, Go back in time) closed it again. A click with no press (the keyboard) goes by the report as it is.
const inReport = (e) => !!e.target.closest('#report, #rep-btn, #tt-strip, [data-act="report"], [data-act="report-close"]');
let outPress = null;   // the last press: did it begin outside an open report?
document.addEventListener("pointerdown", (e) => { outPress = repOpen() && !inReport(e); }, true);
document.addEventListener("click", (e) => {
  const began = e.detail === 0 || outPress === null ? repOpen() : outPress; outPress = null;
  if (!began || !repOpen() || inReport(e)) return;
  closeReport();
  if (!e.target.closest("button, [data-act], #menu, input, select, a")) { e.stopPropagation(); e.preventDefault(); }
}, true);
function toggleReport() { const r = $("report"); if (r.style.display === "block") closeReport(); else openReport(!!S.repNew); }   // a marked button opens on the new lines
function applyLook() { document.documentElement.setAttribute("data-theme", O.look); document.body.setAttribute("data-theme", O.look); document.body.classList.toggle("help", !!O.help); }   // body.help shows the help notes (P39)
window.addEventListener("resize", () => { if (S.board) { chrome(); refocus(); } else chrome(); });
applyLook();
// THE TABLETOP VIEW (P10, build step 2: a board preview, no units yet): chosen in the Menu, remembered on this device, or forced with ?view=3d / ?view=top
$("ztilt").onclick = () => { MV.free(false); MV.cycleTilt(); camButtons(); };
// THE FREE CAMERA AND THE ORBIT (tabletop.js): never remembered, every game opens with the camera as it always was
function camButtons() { $("zfree").setAttribute("aria-pressed", !!MV.free()); $("zorbit").setAttribute("aria-pressed", !!MV.orbit()); }
$("zfree").onclick = () => { MV.free(!MV.free()); camButtons(); };
$("zorbit").onclick = () => { MV.onOrbit(camButtons); MV.orbit(!MV.orbit()); camButtons(); };
// the map controls behind ONE toggle (the owner, 2026-11-29, P18 item 6); open to begin with, the choice is remembered on this device
{ const zm = document.querySelector("#topline .zm"), zb = $("zmore"), show = () => { const on = pref("zc", "1") !== "0"; zm.style.display = on ? "" : "none"; zb.classList.toggle("off", !on); };
  zb.onclick = () => { setPref("zc", pref("zc", "1") === "0" ? "1" : "0"); show(); }; show(); }
// 3D is the default (the owner, 2026-11-25: "3D is the way to go. 2D is the fallback"); a device without WebGL keeps the flat map and says so only when 3D was asked for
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
  // BACK TO A FINISHED BATTLE from a timeline that was not kept (tt_layer.js `abandon`): shown again as it ended, from what this tab holds of it
  // (tt_layer.js is loaded after this file: the load event waits for it)
  if (resume === "over") { if (document.readyState !== "complete") await new Promise((ok) => addEventListener("load", ok)); await TT.originReady; if (TT.backToEnd()) { history.replaceState(null, "", location.pathname); return; } }
  if (resume === "try") { if (document.readyState !== "complete") await new Promise((ok) => addEventListener("load", ok)); await TT.originReady; }   // the bars of a timeline on trial show the battle it came from
  // back to a battle that was being watched, from a timeline of it that was not kept
  let watched = null;
  if (resume === "watch") { if (document.readyState !== "complete") await new Promise((ok) => addEventListener("load", ok)); await TT.originReady; watched = TT.backToWatch(); history.replaceState(null, "", location.pathname); resume = null; }
  // CAME BACK BY ITSELF = nobody pressed Resume just now: the front page's automatic resume (?back=1), or this page opened again with no request (below).
  // A request in the address (?resume=1) counts once: it is taken out of the address when the game is up, so the same page reloaded or restored by the
  // phone later is a return too (the owner, 2026-12-22: "when I reopened the game the "Welcome back" pop up did not").
  let cameBack = !!qs.get("back");
  // COMING BACK (a phone that was switched off, a tab the browser dropped): this page is opened again with nothing to start. If a game was
  // left unfinished it is resumed here, straight to the question, not through the Lab's front page.
  if (!GAME && !resume && !watched) { try { if (!localStorage.getItem("bm_play_setup") && localStorage.getItem(SAVE_KEY)) { resume = "1"; cameBack = true; } } catch (e) { /* storage off */ } }
  // the desktop Lab starts a game the same way the browser build does (the Lab leaves the setup in localStorage, this page starts the battle): saves,
  // REC, Modify and resuming are then the same page code in both builds; ?game=N (a game the desktop server started itself) still works
  let hasSetup = false; try { hasSetup = !!localStorage.getItem("bm_play_setup"); } catch (e) { /* storage off */ }
  if (!GAME && (window.LAB_WASM || resume || hasSetup || watched)) {
    let setup = null, seed, orders = null, savedFile = null, sim = 1;
    if (resume) {
      // RESUME BATTLE: the saved game (this browser's, or a file the Lab opened), played back to where it stopped
      let f = null; try { f = JSON.parse(localStorage.getItem(resume === "try" || resume === "over" ? "bm_try" : SAVE_KEY) || "null"); } catch (e) { f = null; }
      if (resume === "over") { f = (f && f.parent) || null; try { localStorage.removeItem("bm_try"); } catch (e) { /* storage off */ } }
      if (f && f.online) { setPhase("online game"); ask('<h3>An online game</h3><div class="msg">This game was played against another person. It can only be taken up again from the lobby: open the Units tab on the device that holds the connection and press Return to game.</div><div class="row"><button data-act="lab">Return to setup</button></div>'); return; }
      if (!f || !(f.battlerom_game || f.combatlab_game) || !f.orders) { setPhase("no saved game"); ask('<h3>No saved game</h3><div class="msg">This browser holds no game to resume.</div><div class="row"><button data-act="lab">Return to setup</button></div>'); return; }
      setup = f.setup; seed = f.seed; orders = f.orders; S.setup = setup; savedFile = f; sim = f.sim || 1;   // the seed stays text: a battle's seed passes JavaScript's exact-integer limit
      setPhase("Resuming the battle...");
    } else if (watched) { setup = S.setup = watched.setup; seed = watched.seed; sim = watched.sim || 1; setPhase("Back to the battle..."); }
    else {
      try { setup = JSON.parse(localStorage.getItem("bm_play_setup") || "null"); localStorage.removeItem("bm_play_setup"); } catch (e) { /* storage off */ }
      if (setup) { S.setup = setup; setPhase("Starting the battle..."); }   // kept for Get Results (the stored copy is used up here so a reload does not start a second battle)
      // a batch battle played again (lab_results.js: the Viewer's `watchBattle`, or a crashed one's Replay): that battle's own seed and number, so it goes the same way
      const again = setup && (setup.crash_replay || setup.viewer);
      if (again) { seed = again.seed != null ? String(again.seed) : undefined; sim = again.sim || 1; }
      // WATCH (the Lab's Watch: a team set to Human with no units): the bots' battle is shown as it is played (play_playback.js)
      if (setup && (setup.teams || []).some((t) => t.bot === "human") && !(setup.teams || []).some((t) => t.bot === "human" && (t.units || []).length)) PB.watch = SAVE.watching = true;
    }
    // an earlier timeline that was a watched battle is watched again (a list with no answer and no new driver in it: nobody will be asked anything)
    if (setup && resume && !orders.events.length && !(setup.teams || []).some((t) => t.bot === "human" && (t.units || []).length)) PB.watch = SAVE.watching = true;
    if (setup) {
      ownUnits(setup);
      const r = await api("play_start", { setup, seed, resume: orders, sim });
      if (r.error) { setPhase("could not start"); ask(`<div class="err">${esc(r.error)}</div>`); return; }
      GAME = r.game; COLOURS = r.colours || {};
      // from here the page writes the save: a resumed game carries on the list it was resumed from
      SAVE.setup = setup; SAVE.sim = sim; SAVE.seed = seed != null ? seed : r.seed; SAVE.human = (setup.teams || []).filter((t) => t.bot === "human").map((t) => t.name);
      SAVE.events = orders ? orders.events.slice() : []; SAVE.crash = (savedFile && savedFile.crash) || null;
      if (resume === "try") { SAVE.candidate = true; SAVE.from = savedFile.from || { kind: "live", step: 0 }; }   // a new timeline on trial: nothing is written to the save until the first answer is held (tt_layer.js)
      if (orders) { SAVE.marks = (savedFile.marks || []).slice(); SAVE.parent = savedFile.parent || null; SAVE.child = savedFile.child || null; }
      if (orders) { while (SAVE.events.length && SAVE.events[SAVE.events.length - 1].query) SAVE.events.pop(); if (SAVE.events.length && SAVE.events[SAVE.events.length - 1].post) SAVE.events.pop(); SAVE.marks = SAVE.marks.filter((m) => m.at < SAVE.events.length); }   // as the engine does: the waiting question comes again
    }
  }
  if (!GAME) { setPhase("No game"); ask('<h3>No game</h3><div class="msg">Start one from the setup (set a team to Human, then Play).</div><div class="row"><button data-act="lab">Return to setup</button></div>'); } else {
    loop();
    // a game that came back by itself: said each time, with a way to the main menu
    if (resume === "1") history.replaceState(null, "", location.pathname);
    if (cameBack) { showCard('<b>Welcome back</b><div class="msg">Your game was left unfinished and has been picked up where it stopped. Close this to keep playing, or go to the main menu.</div><div class="row"><button class="sm" data-act="lab">Main menu</button></div>'); }
  }
}
// AN ONLINE WATCHER (play.html?online=1&watch=1, opened by the lobby of a page that joined with "Watch a game"): no engine runs here. The host's
// page sends its battle's steps (lab_online.js `feedOut`) as numbered game events: a start, the steps, the end; they are shown as the Lab's Watch
// shows a bots' battle (play_playback.js). A page that joined late, or fell behind, shows the steps without animating them until it has caught up.
function onlineWatchBoot() {
  PB.watch = SAVE.watching = true; S.watchOnline = true;
  PB.behind = () => PB.q.length + ONL.peer.gameQ.length > 50;
  setPhase("Watching · waiting for the battle");
  ONL.peer.on((m) => { if (m.t === "state" && !S.over) setPhase(String(S.phaseText || "Watching").replace(/ · connection lost$/, "") + (m.state === "open" ? "" : " · connection lost")); });
  (async () => {
    for (;;) {
      let ev = await ONL.peer.nextGame();
      try { ev = ONLINE_SAFE.step(ev); } catch (e) { console.error(e); continue; }          // the host's page is not trusted (online_safe.js)
      if (ev.w === "start") { S.setup = ev.setup; continue; }
      if (ev.f) { PB.got++; PB.q.push(ev.f); pbDrain(); continue; }
      if (ev.e) {
        while (PB.busy || PB.q.length) await new Promise((r) => setTimeout(r, 200));
        S.log = []; S.shown = []; S.queue = []; S.fresh = [];   // the end's log is the whole battle's, shown again from the start
        finish(ev.e); return;
      }
    }
  })();
}
function onlineBoot() {
  if (ONL && new URLSearchParams(location.search).get("watch")) { onlineWatchBoot(); return; }
  if (!ONL) { setPhase("No online game"); ask('<h3>No online game</h3><div class="msg">An online game is started from the Units tab (Play online) and this page must stay open beside that tab: it keeps the connection.</div><div class="row"><button data-act="lab">Return to setup</button></div>'); return; }
  setPhase("Online: waiting for both players to press Ready");
  ask(`<h3>Online game</h3><div class="msg">Waiting for you and <b>${esc(ONL.peerName || "the other player")}</b> to press Ready in the lobby tab. Keep that tab open: it holds the connection.</div>`);
  ONL.peer.on((m) => {
    // REJOIN: the other machine holds moves of this side that this browser did not keep: the two games cannot be put back in step from here
    if (m.t === "ahead") { setPhase("OUT OF STEP: this browser lost its last move"); ask(`<h3>This browser lost its last move</h3><div class="msg">${esc(ONL.peerName || "The other player")} already has ${m.have} of your moves, but this browser kept only ${m.mine}, so the game cannot go on from here. Use Menu, Download the online log, and send it with a note of what happened just before (a closed tab, a crash).</div>`); return; }
    if (m.t === "room-gone") { setPhase(S.phaseText + " · the game's room has closed"); return; }
    if (m.t === "fp") { if (Number.isInteger(m.seq) && FP.theirs.size < 200000) { FP.theirs.set(m.seq, m); fpCompare(m.seq); } return; } if (m.t === "state") { drawMenu(); if (!S.over && GAME) setPhase(S.phaseText.replace(/ · connection lost$/, "") + (m.state === "open" ? "" : " · connection lost")); } });
  // `saved` (P32, the owner 2026-12-11: "Starting up a multiplayer game from a save"): the saved game FILE this online game starts from. Both machines play its order
  // list back to where it stopped (the engine does, silently), then the teams its list names (a `branch` with `at_resume`) are handed to the two players
  window.startOnline = async (setup, seed, myTeam, slot, resume, saved) => {
    S.setup = setup; S.myTeam = myTeam; setPhase(resume ? "Returning to the battle..." : "Starting the battle...");
    let f = null;
    if (resume) {
      // THE GAME PAGE CAME BACK: the first one was closed or left; the game is played again from this browser's save up to where it stopped, and
      // the connection (held by the lobby tab) is told how many of the other player's events were applied, so the rest are sent again
      try { f = JSON.parse(localStorage.getItem(SAVE_KEY) || "null"); } catch (e) { f = null; }
      if (!f || !f.online || !f.orders || String(f.seed) !== String(seed)) { setPhase("could not return"); ask('<h3>Could not return</h3><div class="msg">This browser holds no saved copy of this online game. The game cannot be taken up here.</div>'); return; }
      S.recvApplied = f.online.recv || 0; ONL.peer.rewindTo(S.recvApplied);
    }
    ownUnits(setup);
    const r = await api("play_start", resume ? { setup, seed, resume: f.orders } : saved ? { setup, seed, resume: saved.orders } : { setup, seed });
    if (r.error) { setPhase("could not start"); ask(`<div class="err">${esc(r.error)}</div>`); return; }
    GAME = r.game; COLOURS = r.colours || {};
    SAVE.setup = setup; SAVE.seed = r.seed; SAVE.human = (setup.teams || []).filter((t) => t.bot === "human").map((t) => t.name); SAVE.events = resume ? f.orders.events.slice() : saved ? saved.orders.events.slice() : [];
    if (resume) { SAVE.marks = (f.marks || []).slice(); while (SAVE.events.length && SAVE.events[SAVE.events.length - 1].query) SAVE.events.pop(); if (SAVE.events.length && SAVE.events[SAVE.events.length - 1].post) SAVE.events.pop(); SAVE.marks = SAVE.marks.filter((m) => m.at < SAVE.events.length); SAVE.baseline = (f.online && f.online.base) || 0; S.seqBase = SAVE.events.filter((e) => e.post).length - SAVE.baseline; S.fpSkipFirst = true; }
    else if (saved) {
      // the list as the engine takes it up: the waiting question is asked again. The questions already in it are not counted in the numbers the two machines compare
      SAVE.marks = (saved.marks || []).slice(); while (SAVE.events.length && SAVE.events[SAVE.events.length - 1].query) SAVE.events.pop(); if (SAVE.events.length && SAVE.events[SAVE.events.length - 1].post) SAVE.events.pop(); SAVE.marks = SAVE.marks.filter((m) => m.at < SAVE.events.length);
      SAVE.baseline = SAVE.events.filter((e) => e.post).length;
      S.takeover = SAVE.events.some((e) => e.branch && e.branch.at_resume);   // the first question tells where the teams were handed over (play_questions.js `loop`)
    }
    loop();
  };
  // an online game is not left by accident: the browser asks before this page closes or goes elsewhere (the lobby tab can bring a closed page back, but the other player waits)
  addEventListener("beforeunload", (e) => { if (!S.over && GAME) { e.preventDefault(); e.returnValue = ""; } });
}
chrome();
boot();
window.__bm = S; window.__ui = UI;
