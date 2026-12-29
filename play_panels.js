"use strict";
// BATTLEROM play page, part 3 of 6: the overlay UI: panels, placard, attack boxes, inspector, pages. The parts: see the top of play.js.
// ---------------------------------------------------------------- THE OVERLAY UI (the owner, 2026-11-26; INTEGRATION__UI_SYNC.md Section 14)
// The map fills the screen. Two panels lie over it: sideways, your enemy's side on the LEFT and yours on the RIGHT; upright, a band above (the
// enemy's side) and one below (yours). The square between them is the clear area: the camera frames it, the weapons stand round its middle.
// There is no unit sheet: its jobs are in the inspector (top half, opened by a long press) and the two wings (side drawers). Built from the
// frame mockup version 2.5 (reference_art/battlerom_ui/battlerom_frame_mockup.html); every number here is the engine's.
const UI = { wing: { L: 0, R: 0 }, insp: { open: 0, tab: "Context", hex: null, uid: null, why: "" }, menu: false, last: null, wl: pref("wl", "ring"), ins: { l: 0, r: 0, t: 0, b: 0 }, wide: false,
  cyc: null, twist: null, flip: false, pickHex: null, atkSel: null, lim: {}, aimOpen: false, focusW: null, done: new Set(), aord: [], mine: [] };
// which phase the question belongs to: "move" (deployment and movement), "fire" (spotting, TAG, weapons), "phys" (physical attacks), "end"
const phaseKey = () => { const k = S.req && S.req.kind; if (k === "shield" || k === "choice") return S.req.phase === "Physical" ? "phys" : S.req.phase === "Movement" ? "move" : "fire"; return ["target", "declaration", "spot", "tag", "device", "homing"].includes(k) ? "fire" : k === "physical" ? "phys" : k === "end_phase" || k === "bin_tie" ? "end" : "move"; };
const PHASE_LABEL = { move: "Movement", fire: "Weapon Attack", phys: "Physical Attack", end: "End Phase" };
const activeUnit = () => unit(S.req && S.req.unit != null ? S.req.unit : S.sel);
// the to-hit number the engine gives for a unit as a target of the active unit right now (the weapon attack's base, or the physical attack's)
function targetTn(id) {
  if (S.fire) { const e = S.fire.pvt.get(id); return e && e.req ? e.req.base_tn : null; }
  if (S.req && S.req.kind === "physical") { const p = physOpts().find((o) => o.target === id && !o.blocked); return p ? p.tn : null; }
  return null;
}
const tnText = (n) => (n == null ? "—" : String(Math.max(2, n)));      // the real number, even above 12 (the owner, 2026-12-06: no "×")

// ---- the panels
function lastText() {
  const L = UI.last, a = activeUnit(); if (!L) return '<span class="msg">tap a hex or an enemy</span>';
  if (L.kind === "unit") { const u = unit(L.id); if (!u) return ""; const d = a && a.hex && u.hex ? dist(a.hex, u.hex) : null, tn = u.team !== S.myTeam ? targetTn(u.id) : null;
    return `<b>${esc(u.name)}</b> ${esc(u.mech || "")}${tn != null ? ` &middot; TN <b>${tnText(tn)}</b>` : ""}${d != null && u.team !== S.myTeam ? ` &middot; ${d} hex${d === 1 ? "" : "es"}` : ""}${u.shutdown ? " &middot; shut down" : ""}${u.prone ? " &middot; prone" : ""}${u.destroyed ? " &middot; destroyed" : ""}`; }
  const h = S.board && S.board.hexes[L.l]; if (!h) return "";
  return `<b>Hex ${L.l}</b> &middot; ${levelText(h)}${terrainText(h) !== "clear" ? " &middot; " + esc(terrainText(h)) : ""}`;
}
const levelText = (h) => (h.core ? `ground ${h.core.ground || 0}, roof ${h.l || 0}` : `level ${h.l || 0}`);
// a building with a Core class (CORE_BUILDINGS): what it is and what it takes to bring it down
const bldText = (c) => `${c.class} ${c.wall ? "wall" : "building"}, ${c.levels} level${c.levels === 1 ? "" : "s"}${c.class === "civilian" ? "" : ` (Threshold ${c.threshold}, Destroy Check ${c.tn}+)`}`;
function terrainText(h) { const f = h.f || {}; if (h.core) return [...Object.keys(f).filter((k) => !/^bldg_|^road_|elev|^building$/.test(k)).map((k) => k.replace(/_/g, " ")), bldText(h.core)].join(", "); return Object.entries(f).filter(([k]) => !/^bldg_|^road_|elev/.test(k)).map(([k, v]) => `${k.replace(/_/g, " ")}${v && v !== true && v !== 0 ? " " + v : ""}`).join(", ") + (h.b ? (Object.keys(f).length ? ", " : "") + "building" : "") || "clear"; }
function echip(u) {
  const sel = UI.last && UI.last.kind === "unit" && UI.last.id === u.id, tg = (S.fire && S.fire.tcur === u.id) || (S.req && S.req.kind === "physical" && physTarget() === u.id);
  return `<div class="echip${sel ? " sel" : ""}${tg ? " tgt" : ""}${u.destroyed ? " dead" : ""}" data-act="chip" data-u="${u.id}" title="${esc(u.name + " " + (u.mech || ""))}" style="color:${teamColour(u)}">${esc(short(u))}${u.shutdown ? " &#9211;" : ""}<b>${Math.round(fracOf(u) * 100)}%</b></div>`;
}
const doneNow = (u) => (phaseKey() === "move" ? movedMark(u) : UI.done.has(u.id));
function fchip(u) {
  return `<div class="fchip${u.id === (activeUnit() || {}).id ? " sel" : ""}${doneNow(u) ? " done" : ""}${u.destroyed ? " dead" : ""}" data-act="chip" data-u="${u.id}"><b style="color:${teamColour(u)}">${doneNow(u) ? "&#10003; " : ""}${esc(u.mech || u.name)}</b><span class="msg">${esc(u.name)}${u.prone ? " &middot; prone" : ""}${u.shutdown ? " &middot; off" : ""}</span><span class="bar"><i style="width:${Math.round(fracOf(u) * 100)}%"></i></span></div>`;
}
// heat (the owner, 2026-11-26): "current heat count (total heat dissipation): end of heat phase total"
const heatLine = (cur, diss, end) => `${cur} (${diss}): ${end}`;
function moveHeatParts() {
  const u = activeUnit() || {}, o = S.mv && S.dest ? optNow() : null, mh = o ? o.heat || 0 : 0, diss = u.sinks ?? 0, cur = u.heat || 0;
  return { cur, diss, mh, end: Math.max(0, cur + mh - diss) };
}
function fireHeatParts() {
  // the count the unit stands at NOW in the fire phase: what it carried in, plus what its movement made, plus each weapon that is picked to fire
  // (the owner, 2026-11-27: running 10 double sinks' worth of nothing shows 2; four ER medium lasers then show 7, 12, 17, 22)
  const D = S.decl; if (!D) { const u = activeUnit() || {}, c = (u.heat || 0) + (u.move_heat || 0) + (u.other_heat || 0); return { cur: c, diss: u.sinks ?? 0, end: Math.max(0, c - (u.sinks ?? 0)), gen: (u.move_heat || 0) + (u.other_heat || 0) }; }
  const r = D.req, w = S.fire ? fireTotals().heat : [...D.sel].reduce((a, id) => a + ((D.rows.find((x) => x.id === id) || {}).heat || 0), 0);
  const o = r.other_heat || 0;   // active systems (stealth, Nova, engine damage...) count too
  return { cur: r.heat + r.move_heat + o + w, diss: r.dissipation, gen: r.move_heat + o + w, end: heatIfFired() };
}
const heatLimit = (u) => (u && UI.lim[u.id] != null ? UI.lim[u.id] : 4);   // Fire! shows a warning above this end-of-turn heat (the Heat tab sets it; 5 is the scale's first step, Core p.103)
function mpwHtml() {
  const u = activeUnit(), k = phaseKey();
  if (!u || !S.req) return `<button class="mpw" data-act="mpw" disabled><span class="big">${u ? "Heat " + (u.heat || 0) : "&nbsp;"}</span></button>`;
  if (u.no_heat && (k === "fire" || k === "phys" || k === "end")) return `<button class="mpw" data-act="mpw"><span class="big">${esc(PT.crewText(u))}</span><span class="sm">${u.moved ? `${esc(PT.modeWord(u, u.move_mode || "moved"))}${u.tmm != null ? " · TMM +" + u.tmm : ""}` : ""}</span><span class="hint">hold: more</span></button>`;   // no heat track: its crew and its move
  if (k === "fire" || k === "phys" || k === "end") {
    const h = k === "fire" ? fireHeatParts() : { cur: (u.heat || 0) + (u.move_heat || 0), diss: u.sinks ?? 0, end: k === "end" ? S.req.heat.projected : Math.max(0, (u.heat || 0) + (u.move_heat || 0) - (u.sinks ?? 0)), gen: 0 };
    const hot = k === "fire" && h.gen > h.diss, pods = (eq(u).coolant || {}).pods, now = (eq(u).coolant || {}).mode === "now";
    return `<button class="mpw${hot && !now ? " hot" : ""}" data-act="mpw"><span class="big two">Heat<br>${heatLine(h.cur, h.diss, h.end)}</span>${hot && pods ? `<span class="hint on">${now ? "coolant pod: will use" : "tap: use a coolant pod?"}</span>` : ""}</button>`;
  }
  const v = S.mv;
  if (!v) return `<button class="mpw" data-act="mpw"><span class="big">${u.moved ? "Moved" : `MP ${u.run}`}</span><span class="sm">${u.kind ? esc(PT.moveText(u)) : `walk ${u.walk}${u.jump ? " · jump " + u.jump : ""}`}</span><span class="hint">hold: more</span></button>`;
  const o = S.dest ? optNow() : null, j = jumpOn(), max = S.attackSel ? mvBudget(S.attackSel.mode) : o ? mvBudget(o.mode) : j ? v.jump : mvGround(), used = S.attackSel ? (S.drawnMp != null ? S.drawnMp : S.attackSel.mp) : o ? o.mp + PT.floorMp() : 0, h = moveHeatParts();
  const up = o || S.attackSel ? 0 : PT.climbing();
  const canJump = v.jump > 0 && !standing() && !(u.prone && !S.standOn);
  return `<button class="mpw" data-act="mpw"><span class="big">MP ${Math.max(0, max - used - up)}<small>/${max}</small></span>${u.no_heat ? "" : `<span class="ht${h.end > heatLimit(u) ? " over" : ""}">Heat &nbsp;<br>${heatLine(h.cur, h.diss, h.end).replace(/ /g, "")}</span>`}<span class="sm">TMM +${S.attackSel ? S.attackSel.tmm ?? 0 : o ? o.tmm : 0}</span><span class="hint">${canJump ? (j ? "tap: back to ground" : "tap: Jump") : "hold: more moves"}</span></button>`;
}
// THE FOLDER TAB on the widget's outer edge, upper right (the owner, 2026-12-03): "Jump" in the movement phase, only for a unit that jumps (lit when
// jump mode is on, grey when jumping is not active); "Flush" in the heat phases, only for a unit with coolant pods or a radical heat sink (grey when
// not needed, hazard colour while the turn would end above the heat tolerance, green once a flush is chosen). Tapping it opens the
// unit's equipment at the flush lines (the owner, 2026-12-09).
function tabHtml() {
  const u = activeUnit(), k = phaseKey(); if (!u || !S.req) return "";
  if (k === "fire" || k === "phys" || k === "end") {
    const e = eq(u), pods = (e.coolant || {}).pods, rad = (e.radical || {}).has; if (!pods && !rad) return "";
    const end = k === "fire" ? fireHeatParts().end : k === "end" ? S.req.heat.projected : Math.max(0, (u.heat || 0) + (u.move_heat || 0) - (u.sinks ?? 0));
    const on = (pods && e.coolant.mode === "now") || !!(e.radical || {}).on, st = on ? "on" : end > heatLimit(u) ? "haz" : "off";
    return `<button class="mtab flush ${st}" data-act="flush" title="${on ? "Flush is ON this turn: tap to see or change it" : "Coolant pods / radical heat sinks: tap to choose"}">Flush</button>`;
  }
  if (!(u.jump > 0)) return "";
  const v = S.mv, canJump = !!v && v.jump > 0 && !standing() && !(u.prone && !S.standOn), j = canJump && jumpOn();
  return `<button class="mtab jump ${j ? "on" : canJump ? "ready" : "off"}" data-act="mpw" title="${j ? "Jump mode is ON: tap to go back to the ground moves" : canJump ? "Tap to switch to jump mode" : "Jumping is not available now"}">Jump</button>`;
}
const STRIKE_LABEL = ["Strike", "Alpha Strike!", "ALPHA STRIKE!"];
// the Strike / Alpha Strike button, ABOVE Commit in the fire phase (the owner, 2026-11-29, P18 item 8; on 2026-11-27 it sat beside the heat display)
function strikeHtml() {
  if (phaseKey() === "fire" && S.decl && S.req && S.req.kind !== "spot" && S.req.kind !== "tag") return `<button class="strike" data-act="strike" title="the weapons worth their heat, then everything in range, then everything with the best twist">${STRIKE_LABEL[S.decl.strike % 3]}</button>`;
  return "";
}
const standLab = () => (S.standOn ? `Stand: ${standDecl().toLowerCase()}` : "Stand up");
// THE PROPPING ARM (Core p.67; the owner, 2026-12-22): a prone 'Mech fires propped up on one arm, whose weapons stay silent; its player picks which (a
// quad short of a leg: which leg, p.238). A button over Strike, in thumb reach, from the start of the unit's fire: each tap props on the next limb. The
// Weapons tab has it too, at any time. Once the first target is declared the limb stands for the rest of the turn's fire: greyed.
const propOf = (u) => (u && u.team === S.myTeam ? eq(u).prop : null) || null;
const limbName = (l) => l.toLowerCase();
function propHtml() {
  const u = activeUnit(), p = propOf(u); if (!p || phaseKey() !== "fire" || !S.req || !["target", "declaration"].includes(S.req.kind)) return "";
  return `<button class="strike prop" data-act="prop" data-u="${u.id}" ${p.locked ? "disabled" : ""} title="Tap to prop on the other limb">Prop: ${esc(limbName(p.now))}</button>`;
}
// the same choice in the Weapons tab: a button for each limb, with the weapons it would keep silent
function propTab(u) {
  const p = propOf(u); if (!p) return "";
  return `<h4>Prone: prop on</h4><div class="acts">${p.limbs.map((l) => `<button data-act="prop" data-u="${u.id}" data-v="${esc(l.loc)}" class="${l.loc === p.now ? "on" : ""}" ${p.locked ? "disabled" : ""}>${esc(limbName(l.loc))}${l.weapons.length ? `<br><small>no ${esc(l.weapons.map((w) => shortName(w.name)).join(", "))}</small>` : ""}</button>`).join("")}</div>`;
}
// option 1: the context button of the moment (Stand up while a prone unit is asked; Spot in the fire phase), or nothing
function ctxBtnHtml() {
  if (S.req && S.req.kind === "stand_up") return `<button class="more ctx stand${S.standOn ? " on" : ""}" data-act="standup" title="Stay prone, stand walking or stand running">Stand<br>${S.standOn ? standDecl().toLowerCase() : "up"}</button>`;
  // HOW A MOVE GOES INTO A BUILDING (CORE_BUILDINGS): forced, on purpose too hard, or with care; each tap steps to the next one this plan allows
  if (moving() && !standing() && intoBuilding()) { const how = isCareful() ? "Careful" : S.entryHow === "smash" ? "Smash" : "Force"; return `<button class="more ctx${how === "Force" ? "" : " on"}" data-act="entry" title="How it enters the building: force a way in, careful entry (the whole move), or fail on purpose to bring it down">${how}<br>entry</button>`; }
  // no Mech / Hex toggle in the TAG step (the owner, 2026-12-07): it follows the shooting phase's tap cycle: first tap the unit, the next tap its hex.
  // REPLACED, DO NOT BRING BACK: tombstone T1 in INTEGRATION__KEEPERS.md (tests/check_keepers.py fails if the toggle returns)
  // THE SPOT TOGGLE (the owner, 2026-12-03): the unit firing now spots the target in view; again to stop. Only when a friend could use it
  if (S.req && S.req.kind === "target" && S.fire && (spotting(S.fire.unit, S.fire.tcur) || spotCount(S.fire.tcur))) {
    const on = spotting(S.fire.unit, S.fire.tcur);
    return `<button class="more ctx${on ? " on" : ""}" data-act="spot" title="${on ? "Stop spotting this target" : "Spot this target"}">Spot</button>`; // on = yellow (the label stays short: the bar is phone-wide)
  }
  return `<button class="more ctx idle" disabled aria-hidden="true" tabindex="-1"></button>`;   // idle: the slot stays, so the heat widget never grows into it
}
// option 3 (phones: between option 2 and Undo / Clear): nothing assigned yet, so it sits idle
// in the firing phase it is NEXT TARGET (the owner, 2026-12-05): lowest base to-hit number first, a clockwise sweep among equals (sweepOrder)
function ctx3Html() {
  // in the Movement Phase it is NEXT UNIT (the owner, 2026-12-05): the next of your units that still has to move; the camera goes to it
  if (S.req && S.req.kind === "move_order" && S.cands && S.cands.length > 1) return `<button class="more ctx" data-act="nextunit" title="Next unit that still has to move">Next unit</button>`;
  // the TAG step has it too (the owner, 2026-12-07): the next of the unit's TAG targets, nearest first
  if (S.req && S.req.kind === "tag" && S.tag && S.req.candidates.length > 1) return `<button class="more ctx" data-act="tagnext" title="Next TAG target: nearest first">Next target</button>`;
  if (S.req && S.req.kind === "target" && S.fire && S.req.enemies.length > 1) return `<button class="more ctx" data-act="nexttarget" title="Next target: lowest base to-hit number first, then clockwise round the shooter">Next target</button>`;
  return `<button class="more ctx idle" disabled aria-hidden="true" tabindex="-1"></button>`;
}
// option 2: more actions (the inspector)
function moreHtml() { return `<button class="more" data-act="more" aria-label="More actions" title="More actions (the inspector)">&#8943;</button>`; }
// COMMIT: hold to commit (650 ms); the label follows the plan (F3), its colour the move or the attack (F4), a warning for a known chance (F5)
function commitState() {
  const r = S.req, k = phaseKey(), u = activeUnit();
  if (!r) return S.over ? { lab: "Battle over", col: "#8795a5", dis: true } : { lab: "Working", sub: "the engine", col: "#8795a5", dis: true };
  if (r.kind === "deploy") return S.dp && S.dp.hex ? { lab: "Place", sub: `${S.dp.hex} facing ${S.dp.facing}`, col: "#00e5ff" } : { lab: "Place", sub: "tap a green hex", col: "#8795a5", dis: true };
  if (k === "end") return { lab: "Continue", sub: "hold to commit", col: "#8795a5" };
  if (r.kind === "device") { const s = devSummary(); return s ? { lab: "Use", sub: s, col: "#e0503c" } : { lab: "Skip devices", sub: "hold to commit", col: "#8795a5" }; }
  if (r.kind === "tag") { const c = tagCand(), tn = tagTn(c), f = tagFree(); if (f) return { lab: "TAG!", sub: `hex ${f.hex} · ${f.tn}+${tagStanceText()}`, col: "#e0503c" }; return c && tn != null ? { lab: "TAG!", sub: `${c.name} · ${S.tag.aim === "hex" ? "hex" : "'Mech"} ${tn}+${tagStanceText()}`, col: "#e0503c" } : { lab: "Skip TAG", sub: "hold to commit", col: "#8795a5" }; }
  if (["boost", "jump_boost", "spot", "homing", "shield", "choice", "bin_tie"].includes(r.kind)) return { lab: "Answer", sub: "the question above", col: "#8795a5", dis: true };
  if (k === "fire") {
    if (!S.decl && !S.fire) return { lab: "Hold fire", sub: "hold to commit", col: "#8795a5" };
    const T = S.fire ? fireTotals() : null, n = T ? T.n : S.decl.sel.size, t = T ? T.per.size : 1, hp = fireHeatParts();
    return n ? { lab: "Fire!", sub: `${n} weapon${n > 1 ? "s" : ""}${t > 1 ? ` · ${t} targets` : ""}${S.aim && S.aim.loc ? " · aimed " + locAb(S.aim.loc) : ""}`, col: "#e0503c", warn: hp.end > heatLimit(u) } : { lab: "Hold fire", sub: "hold to commit", col: "#8795a5" };
  }
  if (k === "phys") { const n = physOn().length; return n ? { lab: "Attack!", sub: `${n} attack${n > 1 ? "s" : ""}`, col: "#e0503c" } : { lab: "No attack", sub: "hold to commit", col: "#8795a5" }; }
  // movement
  if (r.kind === "move_order" && !S.mv) { const v = S.views[S.sel]; return v && v.seq === S.seq ? { lab: "Move", sub: (unit(S.sel) || {}).prone ? "stand up next" : "plan next", col: modeCol("Walk") } : { lab: "Move", sub: "looking...", col: "#8795a5", dis: true }; }
  if (S.attackSel) return { lab: S.attackSel.kind === "charge" ? "Charge" : "Death from above", sub: `${S.drawnMp != null ? S.drawnMp : S.attackSel.mp} MP`, col: modeCol(S.attackSel.kind === "charge" ? "Run" : "Jump"), warn: true };
  const o = S.dest ? optNow() : null, stand = standing() ? S.standOn : !!(S.pstand && S.order);
  if (standing() && !S.standOn) return { lab: "Stand still", sub: S.prone && S.prone.facing ? "turn to " + S.prone.facing : "hold to commit", col: "#8795a5" };
  if (!o) return PT.commitWords({ lab: stand ? "Stand up" : "Stand still", sub: S.drop ? "then drop prone" : standing() ? standWord() : "hold to commit", col: stand ? modeCol("Walk") : "#8795a5", warn: stand });
  const col = ["Walk", "Run", "Jump"].includes(o.mode) ? modeCol(o.mode) : "#8795a5";
  return PT.commitWords({ lab: stand ? "Stand + " + o.mode : isCareful() ? "Careful entry" : o.mode === "Stand Still" ? "Stand still" : PT.modeWord(u, o.mode), sub: `${o.mp + PT.floorMp()} MP${S.drop ? " · drop prone" : ""}`, col, warn: stand || hazardList(o).length > 0 || (o.boost || 0) > 0 });
}
function commitHtml() {
  const c = commitState(); if (SAVE.candidate) c.lab = "Modify";   // the first answer held in a candidate timeline creates it (REC layer)
  const light = ["#00e5ff", "#ffd400", "#8795a5", "#56B4E9", "#F0E442"].includes(c.col);   // the last two: the colour-blind walk and run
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
// the Report button is the report's Close button while the report is open (the owner, 2026-12-05: "Its close button should be in the same spot as the report button")
const repOpen = () => { const r = $("report"); return !!r && r.style.display === "block"; };
// REC LAYER, PAST STEPS (REC-b, re-checked 2026-12-12): at a past step every panel draw shows the unit as it was then. `redraw` already drew from
// the replay's state (TT.enter); about 30 direct chrome() calls (the inspector, the tabs, the wings) drew from the live S.units. Now chrome
// enters the past state itself for its one draw (TT.enter does nothing when a draw has already entered it, or when REC is closed / live).
function chrome() {
  const back = typeof TT !== "undefined" && TT.past() ? TT.enter() : null;
  try { chromeDraw(); } finally { if (back) back(); }
}
function chromeDraw() {
  const app = $("app"), W = app.clientWidth, H = app.clientHeight, wide = W >= H, k = phaseKey(), u = activeUnit();
  if (!wide && UI.wide) UI.wing = { L: 0, R: 0 };   // turned upright: the wide screen's open wings close (upright a wing and the report never share the map)
  UI.wide = wide; if (wide && !UI.wingInit) { UI.wingInit = 1; UI.wing = { L: 1, R: 1 }; }   // landscape / PC: the wings start OPEN (the owner, 2026-11-29, P18 item 2)
  app.classList.toggle("wide", wide); app.classList.toggle("tall", !wide); app.classList.toggle("d3", MV.is3d());
  const mine = S.units.filter((x) => x.team === S.myTeam), foes = S.units.filter((x) => x.team !== S.myTeam && S.myTeam != null);
  const tline = `<div class="tbar c3"><button data-act="menu">Menu</button><b>BattleROM</b><button class="rec" data-act="rec" title="Time travel: go back to an earlier question and play it again">&#9679; REC</button></div>`;
  const estrip = `<div class="srow"><button class="arr" data-act="step" data-team="f" data-d="-1" aria-label="Previous enemy">&lsaquo;</button><div class="chips" id="estrip">${foes.map(echip).join("")}</div><button class="arr" data-act="step" data-team="f" data-d="1" aria-label="Next enemy">&rsaquo;</button></div>`;
  const iOpen = !!(UI.insp && UI.insp.open);   // the Inspect button is the inspector's Close while it is open, in the same place (as Report is)
  const lastL = `<div class="line last"><span class="k">Last</span><span class="t">${lastText()}</span><button data-act="inspect" ${UI.last || iOpen || noSeat() ? "" : "disabled"}>${iOpen ? "Close" : "Inspect"}</button></div>`;
  const actL = `<div class="line act"><span class="k">Active</span><span class="t">${u ? `<b>${esc(u.name)}</b> ${esc(u.mech || "")}${u.prone ? " &middot; prone" : ""}${repOpen() ? ` &middot; <b class="rt">${esc(repName())}</b>` : ""}` : '<span class="msg">waiting</span>'}</span><button data-act="${repOpen() ? "report-close" : "report"}" id="rep-btn"${!repOpen() && S.repNew ? ' class="fresh" title="New lines in the combat report"' : ""}>${repOpen() ? "Close" : "Report"}</button></div>`;
  const fstrip = `<div class="srow"><button class="arr" data-act="step" data-team="m" data-d="-1" aria-label="Previous unit">&lsaquo;</button><div class="chips" id="strip">${mine.map(fchip).join("")}</div><button class="arr" data-act="step" data-team="m" data-d="1" aria-label="Next unit">&rsaquo;</button></div>`;
  // THE WEAPONS LIST (the owner, 2026-12-19: "It automatically closes the left wing, and uses the same area for its window. The left wing can be reopened,
  // but will cover the weapons list while open."). It used to be a block INSIDE the left panel (wide) or the bottom panel (upright), which pushed the wing
  // down (wide) or sat between the action bar and the unit bar (upright). It is now a window of its own, `#wlistbox`, in the left wing's area (placed in
  // layoutPanels), under the wing: a wing opened over it covers it. While it is up the left wing is shut; when the fire phase ends the wing goes back to
  // how it was (wide screens only: upright the wings close at each phase anyway).
  const boxes = attackBoxes(), listOn = UI.wl === "list" && boxes.length > 0;
  if (listOn && !UI.listSess) { UI.listSess = 1; UI.wingSaved = UI.wing.L; UI.wing.L = 0; }
  else if (UI.listSess && !listOn && (S.over || UI.wl !== "list" || (S.req && phaseKey() !== "fire"))) { UI.listSess = 0; if (wide && UI.wingSaved != null) UI.wing.L = UI.wingSaved; UI.wingSaved = null; }
  const wlb = $("wlistbox"); wlb.hidden = !listOn; wlb.innerHTML = listOn ? `<div class="wlist">${boxes.join("")}</div>` : "";
  // the Last and Active lines are pinned to the map area's top and bottom (the owner, 2026-12-09): upright they end the top panel and start the bottom
  // one; on a wide screen they are bars of their own (#selbar, #actbar) between the side columns
  if (wide) {
    $("pnE").innerHTML = tline + estrip + '<div class="grow"></div>';
    // the turn / phase counter is the right column's top line, a counterweight to the Menu bar (the owner, 2026-12-09)
    $("pnF").innerHTML = `<div class="tbar turnbar"><span class="ph phtxt">${turnText()}</span></div>` + fstrip + '<div class="grow"></div>';
    $("selbar").innerHTML = lastL; $("actbar").innerHTML = actL;
  } else {
    $("pnE").innerHTML = tline + estrip + lastL;
    $("pnF").innerHTML = actL + fstrip;
    $("selbar").innerHTML = ""; $("actbar").innerHTML = "";
  }
  // THE ACTION BAR sits at the bottom of the MAP area in every orientation (the owner, 2026-11-29, P18 item 1), with the Strike button above Commit
  // (item 8: next to the weapon list, above the Commit button)
  // the order (the owner, 2026-12-03): widget, option 1 (the context button: Stand up, Spot), Commit in the centre, option 2 (more: the inspector),
  // Undo over Clear; Strike floats above Commit (a weapons button, not part of the bar)
  $("afloat").innerHTML = `<div class="l"><span class="mpwrap">${mpwHtml()}${tabHtml()}</span><span class="opt">${ctxBtnHtml()}</span></div><div class="cc">${propHtml()}${strikeHtml()}${commitHtml()}</div><div class="r"><span class="opt">${moreHtml()}</span><span class="opt ctx3">${ctx3Html()}</span><span class="ud">${udHtml()}</span></div>`;
  $("ring").innerHTML = (UI.wl === "ring" && !UI.pickHex ? boxes.join("") + (boxes.length && phaseKey() === "fire" && u ? PT.labels(u) : "") : "") + ctxHtml();
  $("phase").innerHTML = turnText();
  drawWings(); drawInsp(); drawMenu(); drawSelCard();
  layoutPanels(); placeOverlay(); drawDebug(); drawIds();
  if (typeof TT !== "undefined") TT.sync();   // REC layer: its strip, the report's tabs, the Report / Inspect buttons kept on top of their panels
}
// THE DEBUG INFO (the owner, 2026-12-06: "The information is for you so when I send a screen shot you have more details"): window and map-area size in
// pixels, the orientation, the panel insets, the phase and question, and in 3D the camera (where it looks, its angles and distance, where it stands)
// with the on-screen scale at the active unit (what sizes dashes and lines). Menu: "Debug info", off by default (the owner, 2026-12-15: a friend could not find how to hide it).
// frames per second, counted by a requestAnimationFrame loop that runs only while the Debug info is on (the screenshot shows the last second's count)
let dbgFrames = 0, dbgFps = null, dbgT0 = 0;
function dbgTick(t) {
  if (!O.dbg) { dbgFps = null; dbgT0 = 0; dbgLoop = false; return; }
  dbgFrames++; if (!dbgT0) dbgT0 = t;
  if (t - dbgT0 >= 1000) { dbgFps = Math.round(dbgFrames * 1000 / (t - dbgT0)); dbgFrames = 0; dbgT0 = t; }
  requestAnimationFrame(dbgTick);
}
let dbgLoop = false;
// the browser's renderer and WebGL version, read once from a scratch canvas (the unmasked names where the browser allows them)
const dbgGl = (() => { let t; return () => t || (t = (() => { try { const g = document.createElement("canvas").getContext("webgl2") || document.createElement("canvas").getContext("webgl"); if (!g) return "no WebGL"; const x = g.getExtension("WEBGL_debug_renderer_info"); return `${g.getParameter(g.VERSION)}  ${x ? g.getParameter(x.UNMASKED_RENDERER_WEBGL) : g.getParameter(g.RENDERER)}`; } catch (e) { return "WebGL unreadable"; } })()); })();
function drawDebug() {
  const d = $("dbg"); if (!d) return; d.hidden = !O.dbg; if (!O.dbg) return;
  const app = $("app"), I = UI.ins, cam = MV.camInfo && MV.camInfo(), u = activeUnit(), f = (x) => (typeof x === "number" ? Math.round(x * 10) / 10 : x);
  const L = [`window ${innerWidth}x${innerHeight} px  map ${app.clientWidth}x${app.clientHeight}  dpr ${devicePixelRatio}  ${UI.wide ? "landscape" : "upright"}`,
    `insets l${I.l} r${I.r} t${I.t} b${I.b}  wings L${UI.wing.L} R${UI.wing.R}  ${MV.is3d() ? "3D" : "flat"}  seq ${S.seq}`,
    `phase ${phaseKey()}  question ${S.req ? S.req.kind : "-"}  active ${u ? u.name + " " + (u.hex || "") : "-"}  scale@active ${u && u.hex ? f(sc(u.hex)) : "-"}`];
  if (cam) L.push(`camera looks at x${f(cam.tx)} y${f(cam.ty)} z${f(cam.tz)}  yaw ${f(cam.yaw)}  tilt ${f(cam.tilt)}  dist ${f(cam.dist)}  persp ${f(cam.persp)}`, `camera at x${f(cam.x)} y${f(cam.y)} z${f(cam.z)}`);
  if (!dbgLoop) { dbgLoop = true; requestAnimationFrame(dbgTick); }
  // effects on the map: the field effects (fire, smoke, mines...) and the fire-shot effects drawn this moment, and the page's drawn nodes
  const fxN = document.querySelectorAll("#app [class*='fx'], #app [data-fx]").length, nodes = document.getElementById("app").getElementsByTagName("*").length;
  L.push(`fps ${dbgFps == null ? "-" : dbgFps}  effects ${fxN}  nodes ${nodes}`, `GL ${dbgGl()}`);
  // the 3D view's automatic quality (tabletop.js): level, pixel ratio, smoothing
  const V3 = MV.three && MV.three(), q = V3 && V3.qInfo ? V3.qInfo() : null;
  if (q) L.push(`3D quality ${q.level + 1}/${q.of}  pixel ratio ${q.ratio}  antialias ${q.aa ? "on" : "off"}`);
  d.textContent = L.join("\n");
}
// THE LABEL OVERLAY (the owner, 2026-12-06: "Overlay the UI with labels (except the Menu) so I can more clearly define what I'm talking about"): a small tag
// pinned to the top-left corner of every widget that has an id or an action, with the IDENTIFIER the code uses ("afloat", "selcard", "act:commit"...).
// Menu: "Label the widgets". The Menu itself, the map's own marks and this overlay are left out.
function drawIds() {
  const box = $("ids"); if (!box) return; box.hidden = !O.ids; if (!O.ids) { box.innerHTML = ""; return; }
  const app = $("app"), ar = app.getBoundingClientRect(), seen = new Set(), out = [];
  for (const e of app.querySelectorAll("[id], [data-act]")) {
    if (e.closest("#menu, #ids, #dbg, svg") || e.dataset.act === "menu") continue;
    const r = e.getBoundingClientRect(); if (r.width < 8 || r.height < 8 || !e.offsetParent && getComputedStyle(e).position !== "fixed") continue;
    const name = e.id || `act:${e.dataset.act}${e.dataset.tab ? ":" + e.dataset.tab : ""}`; if (seen.has(name)) continue; seen.add(name);
    out.push(`<span style="left:${Math.round(r.left - ar.left)}px;top:${Math.round(r.top - ar.top)}px">${esc(name)}</span>`);
    if (out.length >= 150) break;
  }
  box.innerHTML = out.join("");
}
// the clear area: what the panels leave of the map (the camera frames it; the weapons stay inside it)
// THE EXPANDED PLACARD of the selected unit (the owner, 2026-11-29, P18): a card at the top right of the map area with what the little placards leave out;
// it is the unit last clicked, else the active one. A tap opens or folds it; a long press on it opens the inspector's Summary.
function drawSelCard() {
  const c = $("selcard"), id = UI.last && UI.last.kind === "unit" ? UI.last.id : (activeUnit() || {}).id, u = id != null ? unit(id) : null;
  // spectator playback (play_playback.js): while another team's attack is shown, the card lists its weapons
  if (PB.card && !(typeof TT !== "undefined" && TT.isOpen())) { c.style.borderTop = "3px solid #ff5a4a"; c.innerHTML = PB.card; c.hidden = false; return; }
  if (!u || !u.hex || !S.board) { c.hidden = true; return; }
  const col = teamColour(u), open = UI.selOpen != null ? UI.selOpen : UI.wide;
  // the to-hit number and the range from the ACTIVE unit, in the placard's two light boxes, to the right of the Pilot / Move / Heat lines
  const me = activeUnit(), tn = me && me.id !== u.id ? targetTn(u.id) : null, rng = me && me.hex && me.id !== u.id ? dist(me.hex, u.hex) : null;
  const boxes = me && me.id !== u.id ? `<div class="bxs"><span class="bx" title="To-hit number against this unit from ${esc(me.name)}">${tn == null ? "-" : tnText(tn) + "+"}</span><span class="bx rg" title="${rng} hex${rng === 1 ? "" : "es"} from ${esc(me.name)}">${rng}h</span></div>` : "";
  c.style.borderTop = `3px solid ${col}`;
  c.innerHTML = `<div class="nm" style="color:${col}"><span class="car" title="${open ? "Tap to fold this card" : "Tap to open this card"}">${open ? "&#9662;" : "&#9656;"}</span> ${esc(u.name || "")} ${esc(u.mech || "")}</div>` + (open ? cardLines(u, u.team === S.myTeam ? "yours" : "enemy", boxes) : "");
  c.hidden = false;
}
// the card's lines under the name (state, pilot / move / heat, the two double bars): the map's unit card and the team cards of a watched battle (teamCards)
function cardLines(u, whose, boxes) {
  const f = fracs(u);
  // the unit's state flags, the twist and flipped arms included (the owner, 2026-12-12: "Do we have state flags on the placards (like a prone flag. Or a flipped flag.)")
  const pl = plannedStance(u);   // a twist or flip picked for the shot being planned shows at once (the owner, 2026-12-12)
  const st = [u.destroyed ? "destroyed" : "", u.shutdown ? "shut down" : "", u.prone ? "prone" : "", PT.other(u) ? (PT.turretDir(u) ? `turret to ${PT.turretDir(u)}` : "") : (pl && !pl.flip ? pl.twist : u.twist) ? `torso twisted ${(pl && !pl.flip ? pl.twist : u.twist) > 0 ? "right" : "left"}` : "", u.flip || (pl && pl.flip) ? "arms flipped" : "", ...(u.kind ? PT.flags(u) : PT.swarmFlag(u)).map((x) => x[0].toLowerCase()), ...podsOf(u).map(([kind, on]) => `${POD_FLAG[kind][0].toLowerCase().replace(" pod", "")} pod${on ? "" : " (works next phase)"}`), u.moved ? "moved" : ""].filter(Boolean).join(", ") || "ready";
  // the same LEFT / RIGHT bars as the placards (play_map.js `sideFrac`): armour and structure split at the middle, each side wearing in from its
  // outer edge (the owner, 2026-12-06: "do the Armor and structure bars inside it use the double sided HP bars the placards do?" They did not)
  // what is lost fills in red, light for armour and dark for structure, as on the placards (play_map.js `BAR`; the owner, 2026-12-16)
  const half = (v, cl, lost) => `<div class="bar2"><i class="l" style="background:${lost}"><b style="width:${Math.round(v.l * 100)}%;background:${cl(v.l)}"></b></i><i class="r" style="background:${lost}"><b style="width:${Math.round(v.r * 100)}%;background:${cl(v.r)}"></b></i></div>`;
  const aCol = () => BAR.a, sCol = () => BAR.s;
  const sa = { l: sideFrac(u, "a", "Left"), r: sideFrac(u, "a", "Right") }, ss = { l: sideFrac(u, "s", "Left"), r: sideFrac(u, "s", "Right") };
  return `<div class="sub${whose || !/^(ready|moved)$/.test(st) ? "" : " calm"}">${whose ? whose + " &middot; " : ""}${st} &middot; faces ${esc(u.facing || "?")}</div>
    <div class="kvw"><div class="kv2"><span>${PT.crewWord(u)}</span><span>${PT.other(u) ? esc(PT.crewText(u)) + (u.ut && u.ut.men != null ? ` (${PT.weight(u)})` : "") : `${u.gunnery ?? "?"} / ${u.piloting ?? "?"}`}${u.pilot_hits ? ` (${u.pilot_hits} hit${u.pilot_hits > 1 ? "s" : ""})` : ""}</span><span>Move</span><span>${u.walk}/${u.run}${u.jump ? "/" + u.jump : ""}</span>${u.no_heat ? `<span>Type</span><span>${esc(PT.typeText(u))}</span>` : `<span>Heat</span><span>${u.heat || 0}${u.sinks != null ? ` (sinks ${u.sinks})` : ""}</span>`}</div>${boxes}</div>
    <div class="kv2" style="grid-template-columns:auto 1fr"><span>Armor ${Math.round(f.a * 100)}%</span><span>${half(sa, aCol, BAR.aLost)}</span><span>Struct ${Math.round(f.s * 100)}%</span><span>${half(ss, sCol, BAR.sLost)}</span></div>`;
}
function layoutPanels() {
  const app = $("app"), W = app.clientWidth, H = app.clientHeight, wide = W >= H;
  // the map's clear area is about HALF the screen's width whatever the shape of the screen (the owner, 2026-11-29, P18 item 3); the wings and the force
  // lists share the two quarters either side of it
  // BUTTONS STAY PROPORTIONAL TO THE SCREEN (the owner, 2026-11-29, P18 item 5: "tiny on PC"): the action bar is drawn at 1x up to a phone-sized window and
  // grows with the window to 1.6x; it is scaled from its bottom left corner, so its box is made narrower by the same factor
  // THE BAR STAYS IN ITS BOX (the owner, 2026-12-09: on a phone held sideways it spilled into the wing columns): when its buttons need more room than the
  // box gives, the whole bar is scaled DOWN until it fits (buttons and fonts alike), never past its box
  const af = $("afloat"), grow = Math.max(1, Math.min(1.6, Math.min(W / 760, H / 520))), place = (left, width, bottom) => {
    af.style.transformOrigin = "left bottom"; af.style.right = "auto"; af.style.left = left + "px"; af.style.bottom = bottom + "px";
    af.style.transform = ""; af.style.width = width + "px";
    const [l, cc, r] = [af.querySelector(".l"), af.querySelector(".cc"), af.querySelector(".r")];
    const need = l && cc && r ? 2 * Math.max(l.scrollWidth, r.scrollWidth) + cc.scrollWidth + 12 : width;
    const k = Math.min(grow, width / Math.max(need, 1));
    af.style.transform = Math.abs(k - 1) > 0.02 ? `scale(${k.toFixed(3)})` : ""; af.style.width = (width / k) + "px";
    return af.getBoundingClientRect().height;
  };
  if (wide) {
    const side = Math.max(168, Math.floor(W * 0.25)); app.style.setProperty("--side", side + "px");
    // a CLOSED wing gives its column back (the owner, 2026-12-06: the closed wing's area went blank but the map stayed out of it): the panel shrinks to
    // its own lines and the map's clear area grows into the column
    const openL = $("wingL").classList.contains("open"), openR = $("wingR").classList.contains("open"), insL = openL ? side : 0, insR = openR ? side : 0;
    const tb = $("selbar").offsetHeight, bb = $("actbar").offsetHeight;
    // the ACTION BAR is pinned to the MAIN map area, between the side columns, like the two unit bars (the owner, 2026-12-09: closing a wing must
    // not move the buttons); only the map's clear area takes the closed column
    const ah = place(side + 6, W - 2 * side - 12, bb + 6);
    UI.ins = { l: insL, r: insR, t: tb, b: bb + ah + 12 };
    // each open wing fills what its panel leaves (the wings are no longer sheets over the map in this layout)
    for (const sd of ["L", "R"]) {
      const w = $(`wing${sd}`), pn = $(sd === "L" ? "pnE" : "pnF"); let top = 0;
      pn.style.bottom = "0"; pn.style.height = "";
      for (const c of pn.children) if (!c.classList.contains("grow")) top = Math.max(top, c.offsetTop + c.offsetHeight);
      w.style.top = top + "px"; w.style.bottom = "0"; w.style.width = side + "px";
      if (H - top < 90) w.classList.remove("open");
      if (!w.classList.contains("open")) { pn.style.bottom = "auto"; pn.style.height = top + "px"; }
      if (sd === "L") { const lb = $("wlistbox"); lb.style.left = "0"; lb.style.width = side + "px"; lb.style.top = top + "px"; lb.style.bottom = "0"; }   // the weapons list: the left wing's area
    }
    if (!$("wlistbox").hidden) UI.ins.l = Math.max(UI.ins.l, side);   // the map's clear area keeps out of it, as of an open wing
  }
  else {
    // upright, the wings lie BETWEEN the two bars (the owner, 2026-12-09): under the top panel's Last line, over the bottom panel's Active line
    // a turn from wide to upright: the panels drop the heights the wide layout gave them (the owner, 2026-12-09: the Active line sat over the Menu line)
    for (const id of ["pnE", "pnF"]) { $(id).style.bottom = ""; $(id).style.height = ""; }
    for (const sd of ["L", "R"]) { const w = $("wing" + sd); w.style.top = $("pnE").offsetHeight + "px"; w.style.bottom = $("pnF").offsetHeight + "px"; w.style.width = ""; } const fb = $("pnF").offsetHeight, ah = place(6, W - 12, fb + 6); UI.ins = { l: 0, r: 0, t: $("pnE").offsetHeight, b: fb + ah + 12 };
    // the weapons list: the left wing's area, never lower than the top of the action bar (it is above the bar, not over it)
    const lb = $("wlistbox"); lb.style.left = "0"; lb.style.width = "50%"; lb.style.top = $("pnE").offsetHeight + "px"; lb.style.bottom = (fb + ah + 12) + "px"; }
  const I = UI.ins, cw = W - I.l - I.r;
  const m = $("menu"), mb = document.querySelector('#pnE [data-act="menu"]'); if (m && mb) { const r = mb.getBoundingClientRect(); m.style.left = Math.max(6, r.left) + "px"; m.style.top = (r.bottom + 4) + "px"; }
  const t = $("toast"); t.style.left = (I.l + cw / 2) + "px"; t.style.top = (I.t + 8) + "px";
  const a = $("ask"); a.style.left = (I.l + 6) + "px"; a.style.top = (I.t + 44) + "px"; a.style.bottom = "auto"; a.style.maxWidth = Math.min(440, cw - 12) + "px";
  // the move confirmation sits just above the Commit button (the owner, 2026-11-28: "The warning should also be just above the commit button"), and is
  // CENTRED on it (the owner, 2026-12-05): its two equal buttons make the dividing line between them the box's middle, so the line is over the Commit button
  // (a general rule: put the buttons close to where the player last pressed)
  const cb = a.querySelector(".cfm") && document.querySelector('#app [data-act="commit"]');
  if (cb) {
    const ar = app.getBoundingClientRect(), r = cb.getBoundingClientRect();
    a.style.left = "0px"; const w = a.offsetWidth;        // its natural width, measured away from the right edge
    const mid = r.left - ar.left + r.width / 2;
    a.style.top = "auto"; a.style.bottom = Math.max(6, ar.bottom - r.top + 6) + "px";
    a.style.left = Math.max(6, Math.min(mid - w / 2, W - w - 6)) + "px";
  }
  const c = $("card"); c.style.left = (I.l + 8) + "px"; c.style.top = (I.t + 44) + "px";
  // the unit card is pinned to the MAIN map area (the owner, 2026-12-09: with the right wing closed it lay over the unit list)
  const sk = $("selcard"), sideR = wide ? parseInt(app.style.getPropertyValue("--side")) || 0 : 0; sk.style.right = (Math.max(I.r, sideR) + 6) + "px"; sk.style.top = (I.t + 40) + "px";
  // the camera widget is pinned to the upper left of the MAIN map area, under the Selected bar: on a wide screen that is right of the left column
  // whether its wing is open or not (with the wing closed the clear area reaches the screen's edge, and the widget sat on the Menu bar; the owner,
  // 2026-12-09)
  const side = wide ? parseInt(app.style.getPropertyValue("--side")) || 0 : 0;
  const z = $("topline"); z.style.left = (Math.max(I.l, side) + 6) + "px"; z.style.right = (Math.max(I.r, side) + 6) + "px"; z.style.top = (I.t + 6) + "px";
  // the inspector hangs from the Selected bar: half the map area, or all of it down to the Active bar (upright: the bottom panel) when pulled full;
  // the Menu bar above stays in sight
  const ins = $("insp"), itop = wide ? $("selbar").offsetHeight : $("pnE").offsetHeight, ibot = wide ? $("actbar").offsetHeight : $("pnF").offsetHeight;
  ins.style.top = itop + "px"; ins.style.left = side + "px"; ins.style.right = side + "px";
  ins.style.setProperty("--ih", Math.round((H - itop - ibot) * 0.5) + "px"); ins.style.setProperty("--ihf", (H - itop - ibot) + "px");
  document.querySelector(".edge.L").style.left = I.l + "px"; document.querySelector(".edge.R").style.right = I.r + "px";
  fitTeamCards();
  if (MV.setInsets(I) && S.board) refocus();
}
// the camera's last framing, done again when the clear area changes (a turn of the phone, a panel that grew)
function refocus() { if (S.lastFocus) MV.focusOn(S.lastFocus[0], S.lastFocus[1]); else MV.fit(); }
const COLX = { LA: -2, LT: -1, HD: 0, CT: 0, RT: 1, RA: 2, LL: -1, RL: 1 };
// every frame: the weapons (or physical attacks) at FIXED places round the middle of the clear area (the owner, 2026-11-26: "Fixed placement on
// screen regardless of where the map is currently looking"), in the active unit's critical-table layout: LA, LT, head above / centre torso
// below, RT, RA; the legs under the side torsos. No location text on them: the place says it.
function placeOverlay() {
  const ring = $("ring"), W = ring.clientWidth, H = ring.clientHeight, I = UI.ins, cx = I.l + (W - I.l - I.r) / 2, cy = I.t + (H - I.t - I.b) / 2;
  // held upright the closed wings' grips stand over the map's edges: the boxes keep inside them (the owner, 2026-12-24: "The weapons grid is a bit wide")
  const edge = UI.wide ? 4 : 24;
  const clampX = (x, w) => Math.max(I.l + edge, Math.min(W - I.r - w - edge, x)), clampY = (y, hh) => Math.max(I.t + 40, Math.min(H - I.b - hh - 4, y));
  // the weapon boxes grow with the screen (a phone is 1, a desktop window up to 1.7): size, spacing and text together
  const sc = wsScale(); ring.style.setProperty("--ws", sc.toFixed(2));
  const boxes = [...ring.querySelectorAll(".wb")], clearW = W - I.l - I.r - 2 * (edge - 4);
  // columns and rows are never narrower or lower than the boxes themselves (the weapon layout was squished on a PC window, the owner 2026-11-29), as far as five columns fit
  let bw = Math.max(0, ...boxes.map((b) => b.offsetWidth)), bh = Math.max(0, ...boxes.map((b) => b.offsetHeight));
  // boxes wider than a fifth of the clear area (long names at a big scale) are drawn smaller until five fit side by side
  if (bw + 8 > clearW / 5 && bw > 0) { const f = Math.max(0.7, (clearW / 5 - 8) / bw); ring.style.setProperty("--ws", (sc * f).toFixed(2)); bw = Math.max(0, ...boxes.map((b) => b.offsetWidth)); bh = Math.max(0, ...boxes.map((b) => b.offsetHeight)); }
  const CW = Math.min(Math.max(68 * sc, bw + 4), (clearW - 8) / 5), RH = Math.max(30 * sc, bh + 4);
  // THE CENTRE STAYS FREE for the target (the owner, 2026-11-29: "Needs to have space for the target in the center"): the head row and the centre torso
  // row stand a gap away from the middle that grows with the boxes, so a placard and a hex fit between them
  const GAP = 18 + 34 * sc;
  const groups = {}; boxes.forEach((b) => { (groups[b.dataset.loc] = groups[b.dataset.loc] || []).push(b); });
  // a vehicle carries many weapons on one side: a tall column splits into the free one outside it (UNIT_TYPES_PLAN 9e)
  if (PT.other(activeUnit())) for (const [l, o] of [["LT", "LA"], ["RT", "RA"], ["CT", "LL"], ["HD", "RL"]]) if ((groups[l] || []).length > 5 && !groups[o]) { groups[o] = groups[l].splice(Math.ceil(groups[l].length / 2)); }
  const count = (l) => (groups[l] || []).length;
  for (const [l, list] of Object.entries(groups)) list.forEach((b, j) => {
    const w = b.offsetWidth; let x, y;
    if (l === "HD") { x = cx; y = cy - GAP - (j + 1) * RH; }
    else if (l === "CT") { x = cx; y = cy + GAP + j * RH; }
    else if (l === "LL" || l === "RL") { x = cx + (l === "LL" ? -1 : 1) * CW; y = cy + Math.max(GAP + 12, count(l === "LL" ? "LT" : "RT") * RH / 2 + 8) + j * RH; }
    else { x = cx + (COLX[l] ?? 0) * CW; y = cy - (list.length * RH) / 2 + j * RH; }
    b.style.transform = `translate(${clampX(x - w / 2, w).toFixed(1)}px,${clampY(y, RH).toFixed(1)}px)`;
    if (j === 0) { const t = ring.querySelector(`.wlab[data-lab="${l}"]`); if (t) { const tw = t.offsetWidth, ty = l === "HD" ? y - (list.length - 1) * RH : y; t.style.transform = `translate(${clampX(x - tw / 2, tw).toFixed(1)}px,${(clampY(ty, RH) - t.offsetHeight - 1).toFixed(1)}px)`; } }
  });
  const spot = (hex, box, down) => { const [x, y] = at(hex), r = svg.getBoundingClientRect(), vb = svg.viewBox.baseVal, sx = r.width / (vb.width || 1), w = box.offsetWidth;
    box.style.transform = `translate(${clampX((x - vb.x) * sx - w / 2, w).toFixed(1)}px,${clampY((y - vb.y) * sx + down, box.offsetHeight + 4).toFixed(1)}px)`; };
  const ob = ring.querySelector(".ctxbox.own"), ou = ob && S.mv && unit(S.mv.unit);
  if (ou && (S.dest || ou.hex)) spot(S.dest || ou.hex, ob, 48);
  const cb = ring.querySelector(".ctxbox:not(.own)");
  if (cb) { const w = cb.offsetWidth;
    if (phaseKey() !== "move") { const nCT = count("CT"); cb.style.transform = `translate(${clampX(cx - w / 2, w).toFixed(1)}px,${clampY(cy + GAP + nCT * RH + 12, 34).toFixed(1)}px)`; }
    else if (UI.last && UI.last.kind === "unit" && unit(UI.last.id) && unit(UI.last.id).hex) spot(unit(UI.last.id).hex, cb, 36); }
}
// context actions ABOUT a unit live by that unit (the owner, 2026-11-26): Aimed shot at an immobile target; Charge / Death from above in reach
function ctxHtml() {
  const b = [];
  if (S.fire && S.decl && S.fire.tcur != null) { const t = unit(S.fire.tcur);
    if (t && aimable(t)) { if (!UI.aimOpen) b.push(`<button data-act="ctx" data-do="aimed">Aimed shot</button>`); else for (const l of aimLocs(t)) if (t.locs && t.locs[l] && !t.locs[l][3] && !(l === "Head" && aimTc(t))) b.push(`<button data-act="ctx" data-do="aimloc" data-loc="${esc(l)}" class="${S.aim && S.aim.loc === l ? "on" : ""}">${LOCAB[l]}</button>`); } }
  if (moving() && !standing() && UI.last && UI.last.kind === "unit" && S.mv && S.mv.attacks) { const id = UI.last.id, list = S.mv.attacks.filter((a) => a.target === id);
    const chg = list.filter((a) => a.kind === "charge"), tooHard = chg.length && chg.every((a) => a.tn > 12);   // 13+ is called off in the Physical phase (p.78): greyed (the owner, 2026-12-12)
    if (chg.length) b.push(`<button data-act="ctx" data-do="charge" data-u="${id}" class="${S.attackSel && S.attackSel.kind === "charge" ? "on" : ""}"${tooHard ? ' disabled title="needs 13+: a charge is called off at 13+"' : ""}>Charge${tooHard ? " (13+)" : ""}</button>`);
    if (list.some((a) => a.kind === "dfa")) b.push(`<button data-act="ctx" data-do="dfa" data-u="${id}" class="${S.attackSel && S.attackSel.kind === "dfa" ? "on" : ""}">Death from above</button>`); }
  // a vehicle's, infantry's, QuadVee's or LAM's choices for the move stand by the hex it goes to
  const own = moving() && !standing() ? PT.buttons(false) : [];
  return (b.length ? `<div class="ctxbox">${b.join("")}</div>` : "") + (own.length ? `<div class="ctxbox own">${own.join("")}</div>` : "");
}
const AIM_LOCS = ["Head", "Center Torso", "Left Torso", "Right Torso", "Left Arm", "Right Arm", "Left Leg", "Right Leg"];
// an aimed shot needs an immobile target (Core p.70): shut down or its MechWarrior out; the engine says so in the preview (aimable)
// a targeting computer's aimed shot at a MOBILE target (Core p.200): no head shots (the engine says so in the preview, aim_tc)
const aimTc = (t) => { const e = S.fire && S.fire.pvt.get(t.id); return !!(e && e.req && e.req.aim_tc); };
// the unit carries a targeting computer: the Weapons tab's one switch (the owner, 2026-12-12) turns every weapon it can serve to aim at once
const hasTc = (u) => Object.values(S.critNames[u.id] || {}).some((l) => l.some((n) => /targeting ?computer/i.test(n)));
// a vehicle's own locations; nobody aims at a part of a ProtoMech (TW p.185) or at one trooper
const aimLocs = (t) => (!PT.other(t) ? AIM_LOCS : PT.driven(t) ? Object.keys(t.locs || {}).filter((l) => ((S.maxLoc[t.id] || {})[l] || [0])[0] > 0) : []);
const aimable = (t) => { const e = S.fire && S.fire.pvt.get(t.id); return aimLocs(t).length > 0 && !!(e && e.req && e.req.aimable); };

// ---- the attack boxes: weapons in the Weapon Attack Phase, physical attacks in the Physical Attack Phase
const LOC2 = { "Head": "HD", "Center Torso": "CT", "Left Torso": "LT", "Right Torso": "RT", "Left Arm": "LA", "Right Arm": "RA", "Left Leg": "LL", "Right Leg": "RL",
  "Front Left Leg": "LA", "Front Right Leg": "RA", "Rear Left Leg": "LL", "Rear Right Leg": "RL", "Center Leg": "CT" };
const locOf = (w) => { const l = [].concat(w.loc || [])[0]; return LOC2[l] || PT.locGrid(l) || "CT"; };
const locAb = (l) => LOCAB[l] || PT.locShort(l);
// a weapon's short name, five characters at most (the owner, 2026-11-26: "a 5 letter cap works for now"): known names, else the initials and the number
// an item that works as a TAG: a TAG, and a C3 master of either kind (Core p.199: it duplicates TAG; not a Slave, a C3i or the Emergency Master; tag.rs `is_tag_name`)
const isTagItem = (n) => /TAG\s*$/i.test(n || "") || (/c3/i.test(n || "") && /master/i.test(n || "") && !/emergency|slave|c3i/i.test(n || ""));
const SHORT = { "machine gun": "MG", "flamer": "Flmr", "gauss rifle": "Gauss", "ppc": "PPC", "er ppc": "ERPPC", "tag": "TAG", "narc": "Narc", "anti-missile system": "AMS", "anti missile system": "AMS", "plasma rifle": "Plsma", "arrow iv": "ArwIV", "improved narc": "iNarc" };
// how much bigger than a phone the weapon boxes are drawn (1 to 1.7, by the clear area's short side); a bigger box has room for a longer name
const wsScale = () => { const r = $("ring"); return Math.max(1, Math.min(1.7, Math.min(r.clientWidth, r.clientHeight) / 430)); };
const LONGER = { medium: "Med", small: "Sm", large: "Lg", pulse: "Pls", heavy: "Hvy", light: "Lt", machine: "M.", "anti-missile": "AMS", system: "Sys" };
// the engine's weapon names run together ("ISERLargeLaser", "ISMediumPulseLaser (R)"): the IS / CL tech prefix goes and the words come apart again
// ("ER Large Laser"), so the short forms and the longer labels below work on words (the boxes overlapped on a PC window with the run-together names)
function plainName(n) {
  return String(n || "").replace(/\s*\((?:R|Rear|OS|I-OS)\)\s*/gi, "").replace(/^(IS|CL)(?=[A-Z0-9])/, "").replace(/([a-z])([A-Z0-9])/g, "$1 $2").replace(/([A-Z]{2,})([A-Z][a-z])/g, "$1 $2").replace(/^(IS|CL|Clan|Inner Sphere)\s+/i, "").trim();
}
function weaponLabel(n) {   // the box's text: the short form on a phone, the fuller name when the box has grown
  const ws = wsScale(), room = ws < 1.25 ? 8 : Math.max(8, Math.round(7 + 4 * (ws - 1.25) / 0.45));
  // THE SHEET'S FORMS FIRST (the owner, 2026-12-15, the abbreviation pass): the longest form of the weapon name width sheet that fits the box's room
  // (8 characters on a phone, up to 11 on a big screen); a name the sheet has not got keeps the page's own short form below
  const wn = wnFit(n, room); if (wn) return wn;
  if (ws < 1.25) return shortName(n);
  const full = plainName(n).replace(/\b[A-Za-z-]+\b/g, (w) => LONGER[w.toLowerCase()] || w).trim();
  return full.slice(0, Math.round(7 + 4 * (ws - 1.25) / 0.45));
}
function shortName(n) {
  const wn = wnFit(n, 8); if (wn) return wn;   // the weapon name width sheet's form for 8 characters, when the sheet has the name (2026-12-15)
  // spellings of one weapon are one name first ("Light Auto Cannon/5" = "LAC/5", "Machine Gun" = "MG", "i Narc" = "Improved Narc", "Mek" = "Mech")
  const s = plainName(n).replace(/\bAuto ?Cannon\b/gi, "AC").replace(/\bMachine Gun\b/gi, "MG").replace(/\bMek\b/g, "Mech").replace(/^i ?Narc\b/i, "Improved Narc"), k = s.toLowerCase();
  if (SHORT[k]) return SHORT[k];
  const num = (s.match(/(\d+)(?!.*\d)/) || [""])[0], words = s.replace(/[\/\-]/g, " ").replace(/\d+/g, " ").split(/\s+/).filter(Boolean);
  if (words.length === 1 && !num) return words[0].slice(0, 8);
  // initials, the known letter groups whole, a long capital word whole (TSEMP), "Micro" as Mc so it never takes Medium's M (the owner, 2026-12-12: the 5-letter cap
  // cost the numbers off "Streak LRM 15" and made "Medium Pulse Laser" and "Micro Pulse Laser" the same box; eight characters now, clashes gone)
  const ini = words.map((w) => (/^micro$/i.test(w) ? "Mc" : /^(ER|LB|AC|SRM|LRM|MRM|ATM|MML|UAC|RAC|LAC|HAG|MG|X)$/i.test(w) || /^[A-Z]{3,}$/.test(w) ? w.toUpperCase() : w[0].toUpperCase())).join("");
  return (ini + num).slice(0, 8);
}
// the weapon rows shown: the declaration's (the target in view); each weapon keeps ITS target (split fire)
function weaponState(w) {
  const F = S.fire, D = S.decl, t = F ? F.assign.get(w.id) : D && D.sel.has(w.id) ? D.req.target : undefined, cur = F ? F.tcur : D && D.req.target;
  if (t != null && t !== cur) return "else";
  if (t === cur && t != null) { const st = F && fireStance(); return st && stanceOut(cur, st).includes(w.id) ? "out" : "on"; }   // planned, but the stance leaves it out of arc
  if (!w.in_range || w.jammed || w.tn == null) return "out";
  if (D && D.charge.has(w.name)) return "out";   // set to charge by hand this turn: greyed (the owner, 2026-12-12); auto-charge does not grey it
  if (UI.twist != null && D && D.req.twists) { const tw = D.req.twists.find((x) => x.twist === UI.twist && !x.flip); if (tw && tw.out.includes(w.id)) return "out"; }   // it cannot bear with the torso twisted that way
  if (UI.flip && D && D.req.twists) { const tw = D.req.twists.find((x) => x.flip); if (tw && tw.out.includes(w.id)) return "out"; }   // nor with the arms flipped (Core p.62)
  return "rdy";
}
// what a hit does to a hex (hex_attack.rs): shown on a weapon's box when the target is a hex
const HEX_EFFECT = { "nemesis pod": "Nemesis pod", none: "nothing", fire: "fire", minefield: "minefield", "area effect": "area effect", smoke: "smoke", inferno: "inferno", homing: "homing round" };
// the round the weapon will draw from, when it is not standard (a small tag on its box in the fire phase)
// THE SHEET'S AMMO TAGS (the owner, 2026-12-15, the abbreviation pass): the "Grid tag" column of the weapon name width sheet's Ammo types tab. The tag shows
// only when the round is not the standard one, except for the families the sheet tags always (ATM, iATM, Arrow IV, artillery, mortars); the sheet gives
// some families their own tag for one round (an MML's Thunder is Thndr, a Clan launcher's mine clearance is MineC, a Narc's homing pod is Home)
const AMMO_TAG = { standard: "Std", narc: "Narc", semiguided: "SG", heat_seeking: "Heat", arad: "ARAD", ftl: "FTL", magnetic_pulse: "MagP", incendiary: "Incen", mine_clearance: "Clear",
  swarm: "Swarm", swarm_i: "Swrm-I", thunder: "T-Std", inferno: "Inf", inferno_iv: "Inf", ax: "Acid", tandem: "Tndm", er: "ER", he: "HE", iiw: "Inf", imp: "IMP", ap: "AP",
  precision: "Prec", flak: "Flak", homing: "Homing", smoke: "Smoke", copperhead: "Homing", airburst: "AB", explosive: "Exp", bola: "Bola", ecm: "ECM", haywire: "Hywr",
  nemesis: "Nems", caseless: "", artemis4: "ArtIV", artemis5: "ArtV" };
function ammoTag(w, m) {
  const n = String(w.name || ""), clan = /^(CL|Clan)/i.test(n), mml = /MML/i.test(n), arrow = /arrow/i.test(n), arty = /sniper|thumper|long ?tom/i.test(n);
  const always = /\bi?ATM/.test(n) || arrow || arty || /mortar/i.test(n);
  if (m === "standard" && !always) return "";
  if (m === "standard" && arty) return "HE";
  if (m === "mine_clearance" && (clan || mml)) return "MineC";
  if (m === "swarm_i" && mml) return "SwrmI";
  if (m === "thunder" && (mml || arrow)) return "Thndr";
  if (m === "homing" && /narc/i.test(n)) return "Home";
  if (m === "explosive" && clan && /narc/i.test(n) && !/improved|^(CL|Clan)\s*i/i.test(n)) return "Expl";
  return m in AMMO_TAG ? AMMO_TAG[m] : munName(m);
}
const binTag = (w) => { const sel = (w.bins || []).find((b) => b.selected) || (w.bins || [])[0]; return sel && sel.munition ? ammoTag(w, sel.munition) : ""; };
function attackBoxes() {
  const k = phaseKey();
  // THE TAG STEP IS A TAG-ONLY WEAPONS PHASE (the owner, 2026-12-06): the same grid as the Weapon Attack Phase; the TAG is the one live box (its number is the
  // selected target's), every other weapon is greyed; clicking the TAG box picks the nearest target, or puts the pick away
  if (k === "fire" && S.req && S.req.kind === "tag" && S.tag) {
    const c = tagCand(), f = tagFree(), tn = f ? f.tn : tagTn(c), list = S.wlist[S.req.unit] || [], isTag = (w) => isTagItem(w.name);
    return list.map((w) => {
      const live = isTag(w), st = !live ? "out" : (c || f) && tn != null ? "on" : "rdy";
      return `<div class="wb ${st}" data-act="${live ? "tagwb" : "none"}" data-w="${w.id}" data-loc="${locOf(w)}" title="${esc(w.name)}${live ? (f ? " &middot; hex " + esc(f.hex) : c ? " &middot; " + esc(c.name) + (S.tag.aim === "hex" ? "'s hex" : "") : " &middot; tap a target") : ""}">${esc(weaponLabel(w.name))}<span class="tn">${live ? tnText(tn) : "—"}</span></div>`;
    });
  }
  if (k === "fire" && S.req && S.req.kind === "device") return devBoxes();
  if (k === "fire" && S.decl && !(S.fire && S.fire.tcur == null)) return [...S.decl.rows.map((w) => {
    const st = weaponState(w), band = String(w.range || "").toLowerCase(), tint = st === "rdy" || st === "on" ? (band.startsWith("med") ? " med" : band.startsWith("lon") ? " lng" : "") : "";
    const to = st === "else" ? tgtOf(S.fire.assign.get(w.id)) : null;
    return `<div class="wb ${st}${tint}${S.decl.focus === w.id ? " foc" : ""}" data-act="wb" data-w="${w.id}" data-loc="${locOf(w)}" title="${esc(w.name)}${w.rear ? " (rear)" : ""}${w.range ? " &middot; " + esc(w.range) : ""}${w.effect ? " &middot; at the hex: " + esc(HEX_EFFECT[w.effect] || w.effect) : ""}${binTag(w) ? " &middot; " + esc(binTag(w)) + " ammunition" : ""}">${esc(weaponLabel(w.name))}${w.rear ? '<span class="n2">r</span>' : ""}${binTag(w) ? `<span class="am">${esc(binTag(w))}</span>` : ""}${to ? `<span class="to">&rarr; ${esc(short(to))}</span>` : ""}<span class="tn" data-act="tn" data-w="${w.id}">${tnText(w.tn)}</span></div>`;
  }), ...boobyBox()];
  if (k === "phys") return [...physBoxesFor().map((b) => physBox(b.o, b.loc)), ...boobyBox()];
  if (k === "fire") {
    // NO SHOT AT THE TARGET IN VIEW (the owner, 2026-12-10): the grid still shows, with every weapon greyed and its number a dash. The layout is how
    // the player sees which unit they are controlling; the dash says there is no shot.
    const id = S.req && S.req.unit != null ? S.req.unit : (activeUnit() || {}).id, list = (id != null && S.wlist[id]) || [];
    const own = list.filter((w) => !w.device).map((w) => `<div class="wb out" data-act="none" data-w="${w.id}" data-loc="${locOf(w)}" title="${esc(w.name)}">${esc(weaponLabel(w.name))}<span class="tn">&mdash;</span></div>`);
    return [...own, ...boobyBox()];   // and the booby trap is on the grid too, with its hazard mask
  }
  return [];
}
// THE BOOBY TRAP (TO:AUE p.109; the owner, 2026-12-10: "Booby trap should still appear in the weapons grid, just with a hazard mask"; "Hazard warning only pops up
// when you commit"): a box among the weapons with a hazard-stripe mask. A tap arms it (a second tap puts it away); Commit then asks first, with a big red button
// (`boobyConfirm` in play_controls.js). It is on the grid even when the unit has nothing to shoot or hit. Armed, it goes off when the phase's attacks are resolved.
const BOOBY_STYLE = "background-image:repeating-linear-gradient(45deg,#111 0 7px,#ffd400 7px 14px);color:#fff;text-shadow:0 0 3px #000,0 0 3px #000";
const boobyReq = () => (S.decl && S.decl.req && S.decl.req.booby) || (S.req && S.req.booby) || null;
const boobyJ = () => (boobyReq() ? { booby: !!S.booby } : {});   // what the answers carry about the trap (the engine keeps it armed or not)
function boobyBox() {
  const b = boobyReq(); if (!b) return [];
  return [`<div class="wb ${S.booby ? "on" : "rdy"}" data-act="booby" data-loc="CT" style="${BOOBY_STYLE}" title="${esc(b.name)}"><span style="white-space:normal;line-height:1.05">BOOBY TRAP</span>${S.booby ? "<span class=\"to\">ARMED</span>" : ""}</div>`];
}
// THE INSPECTOR AND WING TABS (P38; the owner, 2026-12-08 / 2026-12-09; built and reviewed as the tabs mockup, then live code, then folded into this
// file on 2026-12-09, P38d). The tab pages, the wings and the inspector are here; the heat-hazard warnings are in play_questions.js (`tabHazards`,
// `hazardList`) and play_controls.js (`warnText`); `tabAct` takes the tabs' own presses for `act`. Names start with tab / TAB_ (the page's scripts
// share one global scope); the CSS classes and stored preferences keep their p38 names, so nothing stored is lost.
//   1. ONE set of FIVE tabs for the wings and the inspector: Hex, Status, Weapons, Armor, Crits. There is no Actions tab: the few actions that need an
//      extra decision are offered on the Hex tab ("In this hex you can also"); the to-hit math is the inspector's own view (a long press on a to-hit number).
//   2. Each wing has a SUBJECT: Mine (the unit the game is asking about) or Selected (the last unit tapped), kept per phase and side, stored.
//   3. The inspector picks a tab from the context; any tab can then be picked.
//   4. Status = facts, flags, heat with its hazards, the armor / structure bars, weapons (destroyed struck through), physical attacks, crits TAKEN.
//   5. Weapons = controls only: name and location, the ammunition choice (when there is one), the modes (when there are); then the equipment
//      switches (coolant pods, radical heat sinks: the Flush flag opens this tab there).
//   6. Armor: one pip per point inside a 'Mech-shaped outline, rows centred; front armour lost from the upper left, rear from the lower right; each
//      hit's damage outlined as a chunk, all game long (this turn's brighter). The armor / structure kinds come from the engine (armor_kind,
//      structure_kind) and sit beside the head.
//   7. Crits: every filled slot on its own line; three columns in the inspector, two in the wings.
// Things the engine does not send yet are marked with class "p38new" (lilac dashed outline).
const TAB_TABS = ["Hex", "Status", "Weapons", "Armor", "Crits"];
// the old tab names other code still opens the inspector with -> the new tab (Options stays: the menu opens it)
const TAB_OF = { Context: "Hex", Hex: "Hex", Unit: "Status", Target: "Status", Summary: "Status", Heat: "Status", Move: "Hex", Weapons: "Weapons", "To-hit": "To-hit", Attack: "Attack", Armor: "Armor", Crits: "Crits", Actions: "Hex" };
const TAB_PH = { move: "the Movement phase", fire: "the Weapon Attack phase", phys: "the Physical Attack phase", end: "the End Phase" };
// what the wings show before the player has chosen (per phase: left = the enemy side, right = yours)
const TAB_WDEF = { move: { L: ["Status", "sel"], R: ["Hex", "mine"] }, fire: { L: ["Armor", "sel"], R: ["Weapons", "mine"] }, phys: { L: ["Status", "sel"], R: ["Hex", "mine"] }, end: { L: ["Status", "sel"], R: ["Weapons", "mine"] }, watch: { L: ["Team", "sel"], R: ["Team", "sel"] } };
// a stored tab that no longer exists (v2's Actions) falls back to the phase's default
// WATCHING (no unit on the board is this person's: a battle of bots, an online game watched, a replay): the wings and the inspector have a sixth tab, Team,
// first in the row, with the unit cards of one team in each wing (the owner, 2026-12-23: "Need a way to show expanded team unit sumaries in the wings or the
// inspector"). Watching keeps its own choice of tabs ("watch"), so it never changes the ones he plays with.
const noSeat = () => PB.watch || document.body.classList.contains("tt-replay");
const tabRow = () => (noSeat() ? ["Team", ...TAB_TABS] : TAB_TABS);
const tabKey = () => (noSeat() ? "watch" : phaseKey());
const tabWing = (side) => { const k = tabKey(); let v = null; try { v = JSON.parse(pref("p38w_" + k + side, "null")); } catch (e) { v = null; } const d = TAB_WDEF[k][side], t = v && tabRow().includes(v.tab) ? v.tab : d[0]; return { tab: t, subj: (v && v.subj) || d[1], kept: !!v }; };
const tabSetWing = (side, part) => { const k = tabKey(), w = { ...tabWing(side), ...part }; setPref("p38w_" + k + side, JSON.stringify({ tab: w.tab, subj: w.subj })); };
const tabSelected = () => (UI.last && UI.last.kind === "unit" && unit(UI.last.id) ? UI.last.id : UI.view != null && unit(UI.view) ? UI.view : null);

// the pip shapes, as MegaMekLab's PipType.forAT / MekBay's record-sheet-pip-materials.ts choose them (GPL-3.0-or-later, credited; our own code):
// armor: 2 damage per point (Hardened) = diamond; barrier rating below 10 (commercial, industrial) = dashed circle; armor that reduces some kinds
// of damage (Reactive, Reflective, Ferro-Lamellor, Anti-Penetrative Ablation, Heat-Dissipating, Impact-Resistant, Ballistic-Reinforced) =
// pentagon; anything else = circle. Structure: Reinforced = diamond, Composite = dashed circle, else circle.
const TAB_PENTA = ["reactive", "reflective", "ferro-lamellor", "anti-penetrative ablation", "heat-dissipating", "impact-resistant", "ballistic-reinforced"];
function tabArmorShape(kind) { const k = String(kind || "").toLowerCase(); return /hardened/.test(k) ? "diamond" : /commercial|industrial/.test(k) ? "dashed" : TAB_PENTA.some((p) => k.includes(p)) ? "pentagon" : "circle"; }
function tabStructShape(kind) { const k = String(kind || "").toLowerCase(); return /reinforced/.test(k) ? "diamond" : /composite/.test(k) ? "dashed" : "circle"; }
function tabPip(x, y, r, shape, cls) {
  // a double-damage point (Hardened armour, Reinforced structure) is a diamond split in two halves, as MekBay draws it: each half takes one
  // damage mark, the left one first
  if (shape === "diamond") { const d = r * 1.25; return `<polygon class="${cls}" points="${x - 0.4},${y - d} ${x - d - 0.4},${y} ${x - 0.4},${y + d}"/><polygon class="${cls}" points="${x + 0.4},${y - d} ${x + d + 0.4},${y} ${x + 0.4},${y + d}"/>`; }
  if (shape === "pentagon") { const p = []; for (let i = 0; i < 5; i++) { const a = -Math.PI / 2 + i * 2 * Math.PI / 5; p.push(`${(x + r * 1.15 * Math.cos(a)).toFixed(1)},${(y + r * 1.15 * Math.sin(a)).toFixed(1)}`); } return `<polygon class="${cls}" points="${p.join(" ")}"/>`; }
  return `<circle class="${cls}${shape === "dashed" ? " dash" : ""}" cx="${x}" cy="${y}" r="${r}"/>`;
}

// ---- 6. the armor diagram: one pip per point at one fixed size, drawn as a 'Mech (the owner, 2026-12-09):
//   - every row CENTRED in its box (an odd count no longer hangs off the left edge);
//   - FRONT armour (and structure) is lost from the upper left, across, then down; its short row is the LAST, next to the structure;
//   - REAR armour is lost from the lower right, across to the left, then up; its short row is the FIRST, next to the structure;
//   - each hit's damage is outlined as one CHUNK (a 15 then a 5 on the centre torso: two outlines), kept all game; this turn's are brighter.
const TAB_COLS = { Head: 5, "Center Torso": 7, "Left Torso": 6, "Right Torso": 6, "Left Arm": 4, "Right Arm": 4, "Left Leg": 5, "Right Leg": 5 };
// the pip centres of one row block in DAMAGE ORDER (index 0 = the first point lost). rear: the block is read from the bottom right
function tabPips(n, c, x0, y0, P, rear) {
  const rows = Math.ceil(n / c), rem = n % c, out = [];
  if (!rear) for (let r = 0; r < rows; r++) { const cnt = r === rows - 1 && rem ? rem : c, off = (c - cnt) / 2; for (let k = 0; k < cnt; k++) out.push([x0 + (off + k) * P, y0 + r * P]); }
  else for (let rb = 0; rb < rows; rb++) { const r = rows - 1 - rb, cnt = r === 0 && rem ? rem : c, off = (c - cnt) / 2; for (let k = 0; k < cnt; k++) out.push([x0 + (off + cnt - 1 - k) * P, y0 + r * P]); }
  return out;
}
// THE CHUNKS, read from the combat log the page already has (no engine or save-file change): each "N damage incoming to LOC (armor|rear_armor)"
// starts a hit; its "a armor pts destroyed at F (A -> B remaining)" lines (and the structure part "(S -> T/M remaining)") say which points it took,
// location by location as it transfers. The unit is the one whose running count of that location matches A (the [Resolve] line's target first).
// Porting note: the engine's HIT event (damage_resolution.rs) carries the unit by id; a field there would save this parsing.
const tabChunkCache = { n: -1, list: [] };
function tabChunks() {
  if (tabChunkCache.n === S.log.length) return tabChunkCache.list;
  const run = {}, list = []; let turn = 0, tgt = null, loc = null, id = 0;
  const startOf = (u, l) => { const m = (S.maxLoc[u.id] || {})[l]; return m ? { a: m[0], r: m[1] || 0, s: m[2] } : null; };
  const cur = (u, l) => { const k = u.id + "|" + l; if (!run[k]) run[k] = startOf(u, l); return run[k]; };
  for (const line of S.log) {
    let m;
    if ((m = /=== TURN (\d+)/.exec(line))) { turn = +m[1]; continue; }
    if ((m = /\[Resolve\] (.+?) -> (.+?):/.exec(line))) { tgt = m[2]; continue; }
    if ((m = /incoming to (.+?) \((?:armor|rear_armor)\)\./.exec(line))) { loc = m[1]; id++; continue; }
    if ((m = /transfers to ([A-Z][a-z]+(?: [A-Z][a-z]+)?)\./.exec(line))) { loc = m[1]; continue; }
    if (!(m = /armor pts destroyed at (armor|rear_armor) \(([\d.]+) -> ([\d.]+) remaining\)/.exec(line)) || !loc) continue;
    const f = m[1] === "rear_armor" ? "r" : "a", A = +m[2], B = +m[3], st = /damage applied to structure \[[^\]]*\] \(([\d.]+) -> ([\d.]+)\//.exec(line);
    const fits = (u) => { const c = (u.locs || {})[loc] && cur(u, loc); return c && c[f] === A && (!st || c.s === +st[1]); };
    const cands = S.units.filter(fits), u = cands.find((x) => x.name === tgt || x.mech === tgt) || cands[0];
    if (!u) continue;
    const c = cur(u, loc), mx = startOf(u, loc);
    if (A > B) list.push({ uid: u.id, loc, f, from: mx[f] - A, to: mx[f] - B, turn, id });
    c[f] = B;
    if (st) { list.push({ uid: u.id, loc, f: "s", from: mx.s - +st[1], to: mx.s - +st[2], turn, id }); c.s = +st[2]; }
  }
  tabChunkCache.n = S.log.length; tabChunkCache.list = list; return list;
}
// the outline of a set of pips: each cell's side that does not touch another cell of the same chunk
function tabOutline(pts, P, cls) {
  const key = (x, y) => Math.round(x * 2) + "," + Math.round(y * 2), have = new Set(pts.map(([x, y]) => key(x, y))), h = P / 2, seg = [];
  for (const [x, y] of pts) {
    if (!have.has(key(x, y - P))) seg.push(`M${x - h} ${y - h}H${x + h}`);
    if (!have.has(key(x, y + P))) seg.push(`M${x - h} ${y + h}H${x + h}`);
    if (!have.has(key(x - P, y))) seg.push(`M${x - h} ${y - h}V${y + h}`);
    if (!have.has(key(x + P, y))) seg.push(`M${x + h} ${y - h}V${y + h}`);
  }
  return `<path class="${cls}" d="${seg.join("")}"/>`;
}
function tabArmor(u) {
  if (PT.other(u)) return PT.armor(u);
  const mx = S.maxLoc[u.id] || {}, locs = u.locs || {}, P = 9, R = 3.1, kind = { armor: u.armor_kind, structure: u.structure_kind }, ash = tabArmorShape(kind.armor), ssh = tabStructShape(kind.structure);
  const turnNow = +((S.log.map((l) => /=== TURN (\d+)/.exec(l)).filter(Boolean).pop() || [])[1] || 0);
  const chunks = tabChunks().filter((c) => c.uid === u.id);
  // each location's box: width from its pip columns, height from its rows (front, structure, rear)
  const box = {};
  for (const loc of Object.keys(TAB_COLS)) {
    const v = locs[loc], m = mx[loc] || v; if (!v) continue;
    const c = TAB_COLS[loc], rows = (n) => (n > 0 ? Math.ceil(n / c) : 0);
    box[loc] = { v, m, c, w: c * P + 8, h: 16 + (rows(m[0]) + rows(m[2]) + rows(m[1] || 0)) * P + (m[1] > 0 ? 5 : 0) + 4 + 12 };
  }
  const g = (l) => box[l] || { w: 0, h: 0 };
  // place them: head on the centre torso, side torsos beside it, arms beside those (a little lower), legs under the side torsos
  const H = g("Head"), CT = g("Center Torso"), LT = g("Left Torso"), RT = g("Right Torso"), LA = g("Left Arm"), RA = g("Right Arm"), LL = g("Left Leg"), RL = g("Right Leg");
  const gap = 3, xLA = 2, xLT = xLA + LA.w + gap, xCT = xLT + LT.w + gap, xRT = xCT + CT.w + gap, xRA = xRT + RT.w + gap, W = xRA + RA.w + 2;
  const yT = H.h + gap + 2, yA = yT + 14, yL = yT + Math.max(LT.h, RT.h) + gap;
  const at = { Head: [xCT + (CT.w - H.w) / 2, 2], "Center Torso": [xCT, yT], "Left Torso": [xLT, yT], "Right Torso": [xRT, yT], "Left Arm": [xLA, yA], "Right Arm": [xRA, yA],
    "Left Leg": [xLT + (LT.w - LL.w) / 2 + 3, yL], "Right Leg": [xRT + (RT.w - RL.w) / 2 - 3, yL] };
  const Hh = Math.max(yL + Math.max(LL.h, RL.h), yA + Math.max(LA.h, RA.h), yT + CT.h) + 2;
  const out = [], lines = [];
  for (const loc of ["Left Leg", "Right Leg", "Left Arm", "Right Arm", "Left Torso", "Right Torso", "Center Torso", "Head"]) {
    const b = box[loc]; if (!b) continue;
    const [x, y] = at[loc], { v, m, c } = b, ch = loc === "Head" ? 9 : 6;
    let shape;
    if (/Arm/.test(loc)) shape = `${x + ch},${y} ${x + b.w - ch},${y} ${x + b.w},${y + ch} ${x + b.w},${y + b.h - 10} ${x + b.w - 4},${y + b.h} ${x + 4},${y + b.h} ${x},${y + b.h - 10} ${x},${y + ch}`;
    else if (/Leg/.test(loc)) shape = `${x + 3},${y} ${x + b.w - 3},${y} ${x + b.w},${y + b.h - 12} ${x + b.w + 3},${y + b.h} ${x - 3},${y + b.h} ${x},${y + b.h - 12}`;
    else shape = `${x + ch},${y} ${x + b.w - ch},${y} ${x + b.w},${y + ch} ${x + b.w},${y + b.h - ch} ${x + b.w - ch},${y + b.h} ${x + ch},${y + b.h} ${x},${y + b.h - ch} ${x},${y + ch}`;
    out.push(`<polygon class="p38loc${v[3] ? " dead" : ""}" points="${shape}"/><text class="p38lab" x="${x + b.w / 2}" y="${y + 11}" text-anchor="middle">${LOCAB[loc]}</text>`);
    let yy = y + 16 + P / 2;
    const x0 = x + 4 + P / 2, block = (now, max, cls, shp, f, rear) => { if (!(max > 0)) return; const lost = max - Math.max(0, now), pts = tabPips(max, c, x0, yy, P, rear);
      pts.forEach(([cx, cy], i) => out.push(tabPip(cx, cy, R, shp, i < lost ? "p38lost" : cls)));
      for (const k of chunks.filter((q) => q.loc === loc && q.f === f)) lines.push(tabOutline(pts.slice(k.from, Math.min(k.to, max)), P, k.turn === turnNow ? "p38chunk now" : "p38chunk"));
      yy += Math.ceil(max / c) * P; };
    block(v[0], m[0], "p38a", ash, "a", false); block(v[2], m[2], "p38s", ssh, "s", false); if (m[1] > 0) { yy += 5; block(v[1], m[1], "p38a p38r", ash, "r", true); }
    out.push(`<text class="p38val" x="${x + b.w / 2}" y="${y + b.h - 4}" text-anchor="middle">${v[3] ? "gone" : `${v[0]}/${v[2]}${m[1] > 0 ? "/" + v[1] : ""}`}</text>`);
  }
  // the armor and structure kinds, stacked, in the room beside the head (the owner, 2026-12-09)
  const kx = 2, kw = at.Head[0] - 6, kt = (y, k, v) => `<text class="p38kt" x="${kx + 3}" y="${y}"><tspan class="k">${k}</tspan> ${esc(v || "?")}</text>`;
  out.push(`<g><rect class="p38kbox" x="${kx}" y="2" width="${kw}" height="${H.h - 2}" rx="2"/>${kt(13, "Armor", kind.armor)}${kt(25, "Structure", kind.structure)}</g>`);
  const head = "";
  const legend = `<svg class="p38leg" viewBox="0 0 330 16" aria-hidden="true">${tabPip(8, 8, 3.2, "circle", "p38a")}<text x="15" y="11">armour</text>${tabPip(60, 8, 3.2, "circle", "p38s")}<text x="67" y="11">structure</text>${tabPip(122, 8, 3.2, "circle", "p38lost")}<text x="129" y="11">lost</text>
    <path class="p38chunk now" d="M160 3H174V13H160Z"/><text x="178" y="11">one hit</text>${tabPip(225, 8, 3.2, "diamond", "p38a")}<text x="232" y="11">2 per point</text>${tabPip(290, 8, 3.2, "pentagon", "p38a")}<text x="297" y="11">reducing</text></svg>`;
  return `${head}<div class="p38arm"><svg viewBox="0 0 ${W} ${Hh}" role="img" aria-label="Armor diagram">${out.join("")}${lines.join("")}</svg></div>${legend}
    <div class="msg">Front armour, structure (grey), rear armour. Front is lost from the top left, rear from the bottom right. Each outline is one hit (this turn's brighter).</div>`;
}

// ---- P27: the common name of a piece of equipment, not the .mtf name ("IS Ammo LRM-10 Artemis-capable" -> "LRM-10 Artemis"; "ISERLargeLaser" ->
// "ER Large Laser"); used in the crits, the weapon lists and the ammunition drop-downs
const TAB_SHORT = [[/^(?:Fusion |XL |Light |Compact )?Engine$/i, "Engine"], [/^Upper Arm Actuator$/, "Upper arm"], [/^Lower Arm Actuator$/, "Lower arm"], [/^Hand Actuator$/, "Hand"],
  [/^Upper Leg Actuator$/, "Upper leg"], [/^Lower Leg Actuator$/, "Lower leg"], [/^Foot Actuator$/, "Foot"], [/^Shoulder$/, "Shoulder"], [/^Hip$/, "Hip"], [/^Life Support$/, "Life support"],
  [/^Endo Steel$/, "Endo steel"], [/^Ferro-Fibrous$/, "Ferro-fibrous"], [/^ISArtemisIV$/, "Artemis IV"], [/^Jump Jet$/, "Jump jet"], [/^Heat Sink$/, "Heat sink"], [/^Double Heat Sink$|^ISDoubleHeatSink$/, "Double heat sink"]];
// the record sheet's name of an item, fitted to its box: a <span data-wn> that weapon_names.js steps down through the sheet's forms until it fits
// (the crits and the weapon lists cut long names off with "..."; the owner, 2026-12-15, the abbreviation pass)
const tabNameFit = (n) => (wnRow(n) ? `<span data-wn="${esc(n)}">${esc(tabName(n))}</span>` : esc(tabName(n)));
function tabName(n) {
  const t = String(n || "").trim(), am = /^(?:IS|CL|Clan)?\s*Ammo\s+(.+?)\s*$/i.exec(t);
  if (am) return am[1].replace(/\s*Artemis[- ]?(?:IV\s*)?[Cc]apable/, " Artemis").replace(/\s+/g, " ");
  for (const [re, to] of TAB_SHORT) if (re.test(t)) return to;
  return plainName(t).replace(/^IS\s*/, "");
}
// slots that cannot take a critical hit (Core p.94, "inapplicable slots": a hit there is rolled again): CASE, TSM, endo steel and the other
// structure types, ferro-fibrous and the other armour types. Shown greyed (the owner, 2026-12-09)
const TAB_NOCRIT = /\b(CASE|Triple[- ]Strength|TSM|Endo[- ]?(Steel|Composite)?|Composite|Reinforced|Industrial Structure|Ferro|Stealth|Reactive|Reflective|Hardened|Lamellor|Ballistic[- ]Reinforced|Impact[- ]Resistant|Heat[- ]Dissipating|Anti[- ]Penetrative|Ablation)\b/i;
const TAB_SYS = /^(Engine|Gyro|Sensors|Life support|Cockpit|Endo steel|Ferro-fibrous|Shoulder|Upper arm|Lower arm|Hand|Hip|Upper leg|Lower leg|Foot|Jump jet|Heat sink|Double heat sink)$/;
const TAB_EMPTY = (n) => /^-?Empty-?$/i.test(n);
const TAB_LOCNAME = (loc) => ({ Head: "Head", "Center Torso": "Center torso" }[loc] || loc.toLowerCase().replace(/^./, (c) => c.toUpperCase()));
const TAB_AREA = { Head: "hd", "Center Torso": "ct", "Left Torso": "lt", "Right Torso": "rt", "Left Arm": "la", "Right Arm": "ra", "Left Leg": "ll", "Right Leg": "rl" };
// ---- 7. crits: EVERY FILLED SLOT on its own line (the owner, 2026-12-09: the centre torso is Engine x3, Gyro x4, Engine x3, Endo steel x2, not
// one line each), no empty slots, no slot numbers. A hit slot is red and struck; the other slots of a weapon or other item that a hit has
// destroyed are red; a slot that cannot take a critical hit is grey. Two columns; three when the wing is wide enough (p38.css).
function tabCrits(u) {
  if (PT.other(u)) return PT.gear(u);
  const names = S.critNames[u.id] || {}, alive = u.crit_alive || {};
  const col = (loc) => { const list = names[loc]; if (!list) return "";
    const hit = (i) => !!(alive[loc] && alive[loc][i] === false), dead = (u.locs && u.locs[loc] && u.locs[loc][3]);
    // a weapon's run of slots: one hit anywhere in it destroys the item (systems keep their own counts: engine 3, gyro 2...)
    const runHit = (i) => { const n = list[i]; if (TAB_SYS.test(tabName(n)) || TAB_NOCRIT.test(n)) return false; let a = i, b = i; while (a > 0 && list[a - 1] === n) a--; while (b < list.length - 1 && list[b + 1] === n) b++; for (let k = a; k <= b; k++) if (hit(k)) return true; return false; };
    const li = list.map((n, i) => TAB_EMPTY(n) ? "" : TAB_NOCRIT.test(n) ? `<li class="n">${tabNameFit(n)}</li>`
      : `<li class="${hit(i) || dead ? "x" : runHit(i) ? "d" : ""}">${tabNameFit(n)}${/Ammo/i.test(n) ? " ammo" : ""}</li>`).join("");
    return `<div class="a-${TAB_AREA[loc]}"><b>${TAB_LOCNAME(loc)}${dead ? ' <span class="err">destroyed</span>' : ""}</b><ul>${li}</ul></div>`; };
  return `<div class="p38crit">${Object.keys(TAB_AREA).map(col).join("")}</div>
    <div class="msg hlp">Red, struck through: hit. Red: part of an item a hit destroyed.</div>`;
}
// Status: the critical hits TAKEN, one line each (the owner, 2026-12-09: "just a list of critical slots that have already been hit, listed individually")
function tabHits(u) {
  if (PT.other(u)) return PT.hits(u);
  const names = S.critNames[u.id] || {}, alive = u.crit_alive || {}, out = [];
  for (const loc of Object.keys(TAB_AREA)) {
    if (u.locs && u.locs[loc] && u.locs[loc][3]) { out.push(`<li class="x">${TAB_LOCNAME(loc)} destroyed</li>`); continue; }
    (names[loc] || []).forEach((n, i) => { if (alive[loc] && alive[loc][i] === false && !TAB_EMPTY(n)) out.push(`<li>${LOCAB[loc]} &middot; ${tabNameFit(n)}${/Ammo/i.test(n) ? " ammo" : ""}</li>`); });
  }
  return out.length ? `<ul class="p38hits">${out.join("")}</ul>` : '<div class="msg">No critical hits yet.</div>';
}
// is this weapon gone? The engine says so (`destroyed`: a hit slot of this very item, or every location it sits in destroyed; P38a).
// An older recording without the field falls back to "location destroyed".
function tabWDead(u, w) {
  if (typeof w.destroyed === "boolean") return w.destroyed;
  // a declaration row (fire phase) carries no such field: ask the unit's own weapon list by item id
  const own = (S.wlist[u.id] || []).find((x) => x.id === w.id);
  if (own && typeof own.destroyed === "boolean") return own.destroyed;
  return [].concat(w.loc || []).some((l) => u.locs && u.locs[l] && u.locs[l][3]);
}
const tabNoAmmo = (w) => w.ammo && w.ammo.length > 0 && w.ammo.every((a) => !a.shots);

// ---- 4. heat as a bar (the heat scale's steps as ticks, Core p.103), and its hazards now and at the end of the turn
// HEAT LIMIT FOR FIRE! (the old Heat page's setting, lost when the tabs went live): Fire! warns when the plan ends the turn above it, and the End Phase
// offers coolant pods / radical heat sinks only when unexpected heat goes above it. Your own units only.
function tabHeatLimit(u) {
  if (u.team !== S.myTeam) return "";
  return `<div class="acts" title="Fire! shows a warning when the plan ends the turn above this heat; the End Phase offers coolant pods / radical heat sinks only when unexpected heat goes above it">Heat limit for Fire! <button data-act="opt" data-k="lim" data-d="-1">&minus;</button><b style="align-self:center">${heatLimit(u)}</b><button data-act="opt" data-k="lim" data-d="1">+</button></div>`;
}
function tabHeat(u) {
  const T = [[5, "−1 MP"], [8, "+1 to hit"], [10, "−2 MP"], [13, "+2 to hit"], [14, "shutdown 4+"], [15, "−3 MP"], [17, "+3 to hit"], [18, "shutdown 6+"], [19, "ammo 4+"], [20, "−4 MP"], [22, "shutdown 8+"],
    [23, "ammo 6+"], [24, "+4 to hit"], [25, "−5 MP"], [26, "shutdown 10+"], [28, "ammo 8+"], [30, "shutdown"]];
  const a = activeUnit(), mineNow = a && u.id === a.id, h = mineNow && phaseKey() === "fire" ? fireHeatParts() : mineNow && phaseKey() === "move" ? moveHeatParts() : null;
  const pc = (v) => Math.max(0, Math.min(30, v)) / 30 * 100, end = h ? h.end : null;
  // what the heat does now: only the HIGHEST step of each effect applies (Core p.104: not cumulative)
  const mp = tabAt([[25, 5], [20, 4], [15, 3], [10, 2], [5, 1]], u.heat), th = tabAt([[24, 4], [17, 3], [13, 2], [8, 1]], u.heat), now = [mp ? `−${mp} MP` : "", th ? `+${th} to hit` : ""].filter(Boolean);
  const zEnd = end != null ? tabHazards(u, end) : [];
  return `<div class="p38heat">${T.map(([n, t]) => `<span class="tk" style="left:${pc(n)}%"></span>`).join("")}${[0, 5, 10, 15, 20, 25, 30].map((n) => `<span class="tl" style="left:${pc(n)}%">${n}</span>`).join("")}
    ${end != null && end !== u.heat ? `<span class="pl" style="left:${pc(Math.min(u.heat, end))}%;width:${Math.abs(pc(end) - pc(u.heat))}%" title="end of this turn: ${end}"></span>` : ""}<span class="mk" style="left:calc(${pc(u.heat)}% - 1px)"></span></div>
    <div class="msg">Heat <b>${u.heat}</b>${u.sinks != null ? ` &middot; cooling ${u.sinks}` : ""}${end != null ? ` &middot; end of this turn <b>${end}</b>` : ""}${now.length ? ` &middot; now: <b class="err">${now.join(", ")}</b>` : ""}</div>
    ${zEnd.length ? `<div class="p38haz">&#9888; At heat ${end}: ${zEnd.map(esc).join("; ")}</div>` : ""}`;
}
// the status box's flags: a list, so more can be added (the owner: "Carrying: (unit being carried)" is a future need)
function tabFlags(u) {
  const f = [];
  if (u.destroyed) f.push(["destroyed", "err"]); if (u.shutdown) f.push(["shut down", "err"]); if (u.prone) f.push(["prone", "warn"]);
  { const h = (u.ut || {}).host, on = h && unit(h[0]); if (on && h[1] !== "towed") f.push([`${h[1] === "swarm" ? "swarming" : "riding"} ${on.name}`, "warn"]); }
  if (!u.kind && PT.cargo(u).length) f.push([`carrying ${PT.cargo(u).map((x) => x.name).join(", ")}`, "warn"]);
  if (u.kind) for (const x of PT.flags(u)) f.push([x[0].toLowerCase(), /IMMOBILE|STUNNED|KILLED|SWARMED/.test(x[0]) ? "err" : ""]);
  if (u.moved) f.push([`${PT.modeWord(u, u.move_mode || "moved")}${u.tmm != null ? " · TMM +" + u.tmm : ""}`, ""]); else if (u.moved != null) f.push(["not moved yet", ""]);   // null: not known (a watched battle, a past step of REC)
  f.push([`faces ${u.facing}${PT.other(u) ? (PT.turretDir(u) ? ` · turret to ${PT.turretDir(u)}` : "") : u.twist ? " · torso twisted" : ""}`, ""]);
  if (u.flip) f.push(["arms flipped", "warn"]);   // Core p.62: arm weapons fire into the rear arc, no punches, until the End Phase
  if (u.heat >= 5) f.push([`heat ${u.heat}`, "warn"]);
  if (u.pilot_hits) f.push([`pilot hit ${u.pilot_hits}×`, "warn"]);
  return `<div class="p38flags">${f.map(([t, c]) => `<span class="p38flag ${c}">${esc(t)}</span>`).join("")}</div>`;
}
// ---- the Hex tab's "IN THIS HEX YOU CAN ALSO" (the owner, 2026-12-09: the Actions tab goes; the actions that need an extra decision are offered
// where they happen). The audit (INTEGRATION__BACKLOG.md P38 v3): own hex = the unit's own actions (drop prone, eject, stand up, pick up a club,
// unjam, shut down / start up); an enemy's hex = charge / death from above, TAG; an empty hex = TAG or artillery at the hex. Equipment switches
// (coolant pod, radical heat sink, AMS, sinks, capacitors) stay with the Weapons tab's equipment list. Each button is the page's own action.
function tabAlso(l) {
  const a = activeUnit(), k = phaseKey(); if (!a || a.team !== S.myTeam || !S.req || !l) return "";
  const here = S.units.filter((x) => gnd(x.hex) === l && !x.destroyed), foe = here.find((x) => x.team !== S.myTeam), list = S.wlist[a.id] || [];
  const b = (label, attrs, why) => `<button ${attrs}${why ? ` title="${esc(why)}"` : ""}>${label}</button>`, off = (label, why) => `<button disabled class="p38new" title="${esc(why)}">${label}</button><span class="why">${esc(why)}</span>`;
  const it = [];
  if (l === gnd(a.hex)) {
    if (k === "move" && S.mv) {
      // BACK UP (the owner, 2026-11-27: "a Back up movement action is missing in the inspector"): it was a button of the old Move page and was lost
      // when the tabs went live; walking points only, and not while jumping
      it.push(...PT.buttons(true));
      if (canBack()) it.push(`<button data-act="opt" data-k="back" class="${S.backOn ? "on" : ""}">Back up</button>`);
      if (typeof standing === "function" && standing()) { it.push(b(`${standLab()} (${S.req.tn}+)`, 'data-act="standup"')); it.push(b("Eject", 'data-act="stand-eject"')); }
      else { if (!PT.driven(a) && dropOk(null)) it.push(b("Drop prone (+1 MP)", 'data-act="opt" data-k="drop"')); if (!PT.other(a)) it.push(b("Eject", 'data-act="opt" data-k="eject"')); }
    }
    if (k === "fire") {
      // PICK UP A CLUB (R15, pp.56, 79): instead of firing; the engine obeys the button (a person's unit never picks one up by itself)
      const cl = eq(a).modes && eq(a).modes.club;
      if (cl && (cl.can || cl.on)) it.push(`<button data-act="sw-club" data-u="${a.id}" data-v="${cl.on ? 0 : 1}" class="${cl.on ? "on" : ""}" title="Picks up the ${esc(cl.kind || "club")} here instead of firing this turn (pp.56, 79)">${cl.on ? "Will pick up the " : "Pick up the "}${esc(cl.kind || "club")}</button>`);
    }
    for (const j of (eq(a).jammed || [])) it.push(off(`Unjam ${esc(tabName(j.name))}`, "the switch is in the Weapons tab's equipment list"));
  } else if (foe) {
    const at = (S.mv && S.mv.attacks || []).filter((x) => x.target === foe.id);
    if (k === "move" && at.some((x) => x.kind === "charge")) it.push(b("Charge", `data-act="ctx" data-do="charge" data-u="${foe.id}"`));
    if (k === "move" && at.some((x) => x.kind === "dfa")) it.push(b("Death from above", `data-act="ctx" data-do="dfa" data-u="${foe.id}"`));
  } else if (k === "fire") {
    if (list.some((w) => /Arrow|Thumper|Sniper|Long Tom/i.test(w.name || ""))) it.push(off("Artillery at this hex", "pick the hex as the target in the fire phase"));
  }
  return it.length ? `<h4>In this hex you can also</h4><div class="acts p38also">${it.join("")}</div>` : "";
}
// ---- the five pages
function tabPage(tab, uid, hex, inInsp) {
  const u = uid != null ? unit(uid) : null, mine = u && u.team === S.myTeam;
  if (tab === "Hex") {
    const l = gnd(hex || (u && u.hex) || (UI.last && UI.last.kind === "hex" ? UI.last.l : null)), here = l ? S.units.filter((x) => gnd(x.hex) === l && !x.destroyed) : [];
    const pick = here.length > 1 ? `<h4>Pick one</h4><div class="acts">${here.map((x) => `<button data-act="ictx" data-u="${x.id}" class="${u && u.id === x.id ? "on" : ""}">${esc(x.name)} ${esc(x.mech || "")}</button>`).join("")}</div>` : "";
    return pageHtml("Hex", { uid, hex: l }) + pick + tabAlso(l);
  }
  if (!u) return '<p class="msg">Nothing selected: tap a unit.</p>';
  const title = `<h4>${esc(u.name)} ${esc(u.mech || "")}${mine ? "" : " (enemy)"}</h4>`;
  if (tab === "Status") {
    // the facts that do not change in play, the flags (what is true now), heat and its hazards, the plain armor bars (the diagram is the Armor
    // tab: the owner, 2026-12-09), weapons, physical attacks, the critical hits taken
    if (PT.other(u)) {   // no heat, no critical slots; what is aboard
      const men = PT.crewWord(u) === "Troopers", two = PT.crewText(u).includes("/");
      return `${title}<div class="kv"><span>Type</span><span>${esc(PT.typeText(u))}</span><span>${men ? "Troopers" : "Tons"}</span><span>${esc(PT.weight(u))}</span><span>MP</span><span>${esc(PT.moveText(u))}</span><span>${men ? "Skills" : PT.crewWord(u)}</span><span>gunnery ${u.gunnery}${two ? ` / ${PT.skill2(u)} ${men ? u.kind.anti_mech : u.piloting}` : ""}${u.pilot_hits ? `, ${u.pilot_hits} hits` : ""}</span></div>${tabFlags(u)}<h4>Damage</h4>${tabHits(u)}<h4>Armor</h4>${tabArmor(u)}<h4>Weapons</h4>${tabWlist(u)}${PT.aboard(u)}`;
    }
    const facts = `<div class="kv">${u.kind ? `<span>Type</span><span>${esc(PT.typeText(u))}</span>` : ""}<span>Tons</span><span>${u.tons ?? "?"}</span><span>MP</span><span>${u.kind ? esc(PT.moveText(u)) : `walk ${u.walk} / run ${u.run}${u.jump ? " / jump " + u.jump : ""}`}</span><span>Pilot</span><span>gunnery ${u.gunnery} / piloting ${u.piloting}</span></div>`;
    return `${title}${facts}${tabFlags(u)}<h4>Heat</h4>${tabHeat(u)}${tabHeatLimit(u)}<h4>Armor and structure</h4>${armorBars(u)}<h4>Weapons</h4>${tabWlist(u)}<h4>Physical attacks</h4>${tabPhys(u)}<h4>Critical hits</h4>${tabHits(u)}${PT.aboard(u)}`;
  }
  if (tab === "Weapons") return `${title}${propTab(u)}${tabWeapons(u)}${mine ? ((x) => (x ? `<h4>Equipment</h4>${x}` : ""))(equipBody(u) + tabActivated(u)) : ""}`;
  if (tab === "Armor") return `${title}${tabArmor(u)}`;
  if (tab === "Crits") return `${title}${tabCrits(u)}`;
  return "";
}
// ---- the weapon lists. Status: read-only, line 1 = name and stats, line 2 = ammunition (P26); a destroyed weapon is struck through, one out of
// ammunition greyed (the owner, 2026-12-09)
function tabWlist(u) {
  const list = S.wlist[u.id] || []; if (!list.length) return '<div class="msg">No weapons listed.</div>';
  return `<div class="p38w ro"><div class="hd"><span>Weapon</span><span>Loc</span><span>Dmg</span><span>Heat</span><span>Min/S/M/L</span></div>${list.map((w) => `<div class="w${tabWDead(u, w) ? " gone" : tabNoAmmo(w) ? " dry" : ""}">
    <div class="l1"><b>${tabNameFit(w.name)}${w.rear ? " (rear)" : ""}</b><span>${esc([].concat(w.loc || []).map(locAb).join("/"))}</span><span>${dmgText(w)}</span><span>${w.heat ?? "-"}</span><span>${rangeText(w.ranges)}</span></div>
    ${w.ammo && w.ammo.length || w.note ? `<div class="l2">${w.ammo && w.ammo.length ? tabAmmo(w) : ""}${w.note ? " " + esc(w.note) : ""}</div>` : ""}</div>`).join("")}</div>`;
}
const TAB_MUN = { artemis4: "Artemis IV", artemis5: "Artemis V", standard: "Standard" };
const tabAmmo = (w) => w.ammo.map((a) => `${esc(TAB_MUN[a.munition] || munName(a.munition))} ammo: ${a.bins} bin${a.bins === 1 ? "" : "s"}, ${a.shots} shots`).join("; ");
// Weapons: the CONTROLS only (the owner, 2026-12-09: no to-hit number, damage or heat here: they are found elsewhere; the to-hit math is a long
// press on a to-hit number). Per weapon: name and location; the ammunition, when there is a choice; the modes, when there are any. A weapon with
// many settings takes one line per setting (the stacked layout: dial-a-yield's stored design, below).
// THE OPTIONS THAT EXIST (the audit, INTEGRATION__BACKLOG.md P38 v3; what the engine offers a person, play_session.rs declaration rows):
//   mode   = the shot kinds the engine lists for the weapon (fire_modes.rs kind_options: LB-X slug / cluster, MML LRM / SRM, ATM standard / ER /
//            HE, Apollo MRM saturation, Narc kinds, special AC rounds, Thunder at a hex) - a button only when it lists more than one;
//   rate   = Ultra AC x1 / x2, Rotary AC x1-x6 (rate_options);
//   charge = a PPC capacitor;
//   ammo   = which bin feeds the shot, when more than one can.
//   NOT weapon modes: an aimed shot (a TARGET's option, when it is immobile or with a targeting computer, pulse weapons only at an immobile
//   target: Core pp.70, 200; the page's Aimed shot button on the target); indirect fire (the engine uses it by itself when the target is out of
//   sight and a spotter sees it, Core p.70).
const tabDecl = {};
function tabKeepDecl() { const D = S.decl; if (D && D.req && D.rows) tabDecl[D.req.unit] = { rows: JSON.parse(JSON.stringify(D.rows)), req: D.req, strike: D.strike }; }
const TAB_ENERGY = /\b(?:Laser|PPC)\b/i;                       // TO:AR p.100 dial-down (energy weapons): an optional rule, NOT built
const tabYieldOn = () => { try { return localStorage.getItem("p38yield") === "1"; } catch (e) { return false; } };
function tabWeapons(u) {
  const a = activeUnit(), live = !!(S.decl && a && u.id === a.id && S.decl.req && S.decl.req.unit === u.id);
  const src = live ? S.decl : tabDecl[u.id], mine = u.team === S.myTeam;
  if (!mine) return '<p class="msg">Enemy unit: view only.</p>';
  const rowsSrc = src ? src.rows : (S.wlist[u.id] || []), dis = live ? "" : " disabled", f = live ? UI.focusW ?? src.focus : null;
  const rows = rowsSrc.map((w) => {
    const ctl = [];
    if ((w.bins || []).length > 1) { const sel = w.bins.find((b) => b.chosen); ctl.push(`<select class="p38bin" data-w="${w.id}"${dis} title="Which ammo bin to use">
      <option value=""${sel ? "" : " selected"}>Ammo: automatic (${esc(locAb((w.bins.find((b) => b.selected) || w.bins[0]).loc || "?"))} first)</option>${w.bins.map((b) => `<option value="${b.id}"${b.chosen ? " selected" : ""}>${esc(locAb(b.loc || "?"))} ${esc(tabName(b.name))} (${b.shots ?? "?"})</option>`).join("")}</select>`); }
    const modes = [];
    if ((w.modes || []).length > 1) modes.push(`<button class="sm" data-act="mode-w" data-w="${w.id}"${dis}>${esc(w.mode || "mode")}</button>`);
    { const g = u.team === S.myTeam && ((eq(u) || {}).activated || []).find((x) => x.kind === "item:" + w.id);   // an ACTIVATED weapon: its own on / off button (Core p.180)
      if (g) { const now = g.want == null ? g.on : g.want; modes.push(`<button class="sm ${now ? "on" : ""}" data-act="sw-act" data-u="${u.id}" data-k="${g.kind}" data-v="${now ? 0 : 1}">${now ? "Active" : "Off"}${g.want != null && g.want !== g.on ? " (pending)" : ""}</button>`); } }
    if ((w.rates || []).length > 1) modes.push(`<button class="sm" data-act="rate-w" data-w="${w.id}"${dis}>x${w.shots}</button>`);
    if (w.chargeable) {
      modes.push(`<button class="sm ${live && src.charge.has(w.name) ? "on" : ""}" data-act="charge-w" data-w="${w.id}"${dis}>&#9889; charge${w.charged ? " (charged)" : ""}</button>`);
      modes.push(`<button class="sm ${w.auto_charge ? "on" : ""}" data-act="auto-w" data-w="${w.id}"${dis}>auto</button>`);
    }
    // DIAL-A-YIELD (TO:AR p.100; NOT being added now, the owner 2026-12-09, but its UI is kept): a stepper on a line of its own
    const yld = tabYieldOn() && TAB_ENERGY.test(w.name) ? `<div class="l3 yld p38new">Yield <button class="sm" disabled>&minus;</button> <b>${w.damage}</b> dmg &middot; ${w.heat} heat <button class="sm" disabled>+</button></div>` : "";
    // one line for the modes ("Mode 1, mode 2"), or one line each when the weapon has many settings
    const stack = modes.length > 2 || (yld && modes.length);
    const modeHtml = !modes.length ? "" : stack ? modes.map((m) => `<div class="l3">${m}</div>`).join("") : `<div class="l3">${modes.join(" ")}</div>`;
    const gone = tabWDead(u, w), dry = !gone && (w.bins && w.bins.length ? w.bins.every((b) => !b.shots) : tabNoAmmo(w));
    const flag = w.jammed ? ' <b class="err">jammed</b>' : gone ? ' <span class="err">destroyed</span>' : dry ? ' <span class="msg">no ammo</span>' : "";
    return `<div class="w${w.id === f ? " foc" : ""}${live ? "" : " stale"}${gone ? " gone" : dry ? " dry" : ""}"><div class="l1"><b>${tabNameFit(w.name)}${w.rear ? " (rear)" : ""}${flag}</b><span>${esc(PT.other(u) ? locAb([].concat(w.loc || [])[0] || "") : locOf(w))}</span></div>
      ${gone ? "" : (ctl.length ? `<div class="l3">${ctl.join("")}</div>` : "") + modeHtml + yld}</div>`;
  }).join("");
  // THE TARGETING COMPUTER ROW (the owner, 2026-12-12): "Turning the Targeting computer on, just toggles all weapons that can aim to their aim mode ... Aim mode
  // automatically toggles off at the end of the turn" (a new question clears S.aim); weapons that cannot aim fire as they do. The place is the target's (Aimed shot).
  const tcRow = live && S.fire && hasTc(u) ? `<div class="l3"><button class="sm ${S.aim ? "on" : ""}" data-act="ctx" data-do="tcaim">Targeting computer: aim${S.aim ? " at " + esc(LOCAB[S.aim.loc] || S.aim.loc) : ""}</button></div>` : "";
  return `<div class="p38w ctl">${tcRow}<div class="hd"><span>Weapon</span><span>Loc</span></div>${rows}</div>
    ${live ? `<div class="acts"><button data-act="strike">${STRIKE_LABEL[src.strike % 3]}</button></div>` : src ? `<p class="msg hlp">Set these when this unit fires.</p>` : ""}`;
}
// THE "ACTIVATED" GEAR of Core p.180 (the owner, 2026-12-09): "If the mech has equipment that is activated it shows up at the bottom of the weapons tab so
// it can be controlled by the player." It can begin the game active or inactive (a change made before the unit's first move takes hold when the game
// starts) and is reversed in the End Phase. The engine sends the gear and weapons it can switch (`equipment.activated`: kind, name, page, on, want): the
// stealth systems, ECM suites, active probes, Apollo, Artemis, the Watchdog, and the Gauss / improved heavy laser / machine gun array weapons; Blue Shield
// and AMS are added here from their own switches. C3 is not a switch: it needs networks (Backlog P38c).
// Nova CEWS network (Interstellar Operations; the owner 2026-12-09): two drop-downs of the team's Nova units, auto-connected; a network set this turn works
// from the next turn (before the unit's first move: from the start). Reset clears the team's links so a new network can be built.
function tabNova(u, e, first) {
  if (!e || !e.nova || !e.nova.has) return "";
  const list = [{ id: u.id, name: u.name, net: e.nova.want !== undefined && e.nova.want !== null ? e.nova.want : e.nova.net }, ...e.nova.mates];
  const opts = (pick) => list.map((x) => `<option value="${x.id}"${x.id === pick ? " selected" : ""}>${esc(x.name)}${x.net ? ` (${esc(x.net)})` : ""}</option>`).join("");
  const nets = {}; for (const x of list) if (x.net) (nets[x.net] = nets[x.net] || []).push(x.name);
  const shown = Object.keys(nets).map((k) => `${esc(nets[k].join(" + "))}`).join("; ") || "no network";
  const wait = e.nova.want !== undefined && e.nova.want !== e.nova.net;
  return `<div class="p38eqs"><div class="p38eq"><span>Nova network (max 3)</span><span class="why">${shown}${wait ? " &middot; pending" : ""}</span></div>
    <div class="p38eq"><select id="novaA" data-u="${u.id}">${opts(u.id)}</select><select id="novaB" data-u="${u.id}">${opts((e.nova.mates[0] || {}).id)}</select>
    <button class="sm" data-act="nova-link" data-u="${u.id}">Connect</button><button class="sm" data-act="nova-reset" data-u="${u.id}">Reset network</button></div></div>`;
}
function tabActivated(u) {
  const e = u.team === S.myTeam ? eq(u) : null, mine = !!e;
  const first = !u.moved && (+((/Turn (\d+)/.exec(S.phaseText || "") || [])[1]) || 1) === 1;
  const real = ((e && e.activated) || []).map((g) => { const now = g.want == null ? g.on : g.want, wait = g.want != null && g.want !== g.on;
    return `<div class="p38eq"><span>${esc(tabName(g.name))}${g.weapon && g.loc ? ` &middot; ${esc(locOf(g))}` : ""}</span><button class="sm ${now ? "on" : ""}" data-act="sw-act" data-u="${u.id}" data-k="${g.kind}" data-v="${now ? 0 : 1}">${now ? "On" : "Off"}</button><span class="why">${wait ? "pending" : ""}</span></div>`; });
  // Blue Shield (p.207) and each anti-missile system (p.206) have their own switches in the engine; they sit in this list too
  if (e && e.blue_shield && e.blue_shield.has) real.push(`<div class="p38eq"><span>Blue Shield</span><button class="sm ${e.blue_shield.on ? "on" : ""}" data-act="sw-blue" data-u="${u.id}" data-v="${e.blue_shield.on ? 0 : 1}">${e.blue_shield.on ? "On" : "Off"}</button><span class="why"></span></div>`);
  // EQUIPMENT MODES (the owner, 2026-12-12): standing choices for the gear a physical attack uses. Spikes and lances need none (a charge always uses them).
  if (e && e.modes && e.modes.vibro && e.modes.vibro.has) real.push(`<div class="p38eq"><span>Vibroblade</span><button class="sm ${e.modes.vibro.on ? "on" : ""}" data-act="sw-vibro" data-u="${u.id}" data-v="${e.modes.vibro.on ? 0 : 1}">${e.modes.vibro.on ? "Active" : "Off"}</button><span class="why">${e.modes.vibro.on ? "full damage, heat per attack" : "reduced damage, no heat"}</span></div>`);
  if (e && e.modes && e.modes.blade && e.modes.blade.has) real.push(`<div class="p38eq"><span>Retractable blade</span><button class="sm ${e.modes.blade.extend ? "on" : ""}" data-act="sw-blade" data-u="${u.id}" data-v="${e.modes.blade.extend ? 0 : 1}">${e.modes.blade.extend ? "Extend on a hit" : "Keep retracted"}</button><span class="why"></span></div>`);
  if (e && e.modes && e.modes.tool && e.modes.tool.has) real.push(`<div class="p38eq"><span>Front ${esc(e.modes.tool.has)}</span><button class="sm ${e.modes.tool.strike ? "on" : ""}" data-act="sw-tool" data-u="${u.id}" data-v="${e.modes.tool.strike ? 0 : 1}">${e.modes.tool.strike ? "Charge with it" : "Ram"}</button><span class="why"></span></div>`);
  for (const [key, label, on, off] of [["sweep", "Mines in its hex", "Clear them", "Leave them"], ["implants", "Suicide implants", "Fire this turn", "Hold"], ["charge_pause", "Armor capacitors", "Resting", "Charging"]]) {
    const m = e && e.modes && e.modes[key];
    if (m && m.has) real.push(`<div class="p38eq"><span>${label}</span><button class="sm ${m.on ? "on" : ""}" data-act="sw-${key}" data-u="${u.id}" data-v="${m.on ? 0 : 1}">${m.on ? on : off}</button><span class="why"></span></div>`);
  }
  if (e && e.modes && e.modes.shield && e.modes.shield.has) real.push(`<div class="p38eq"><span>Shield</span><button class="sm ${e.modes.shield.mode === "auto" ? "on" : ""}" data-act="sw-shield" data-u="${u.id}" data-v="${e.modes.shield.mode === "auto" ? "choose" : "auto"}">${e.modes.shield.mode === "auto" ? "Automatic" : "Choose"}</button><span class="why">${e.modes.shield.mode === "auto" ? "raised every attack phase" : "asked each attack phase"}</span></div>`);
  for (const a of (e && e.ams) || []) real.push(`<div class="p38eq"><span>${esc(a.name)}</span><button class="sm ${a.off ? "" : "on"}" data-act="sw-ams" data-u="${u.id}" data-id="${a.id}">${a.off ? "Off" : "On"}</button><span class="why"></span></div>`);
  // THE COMMAND CONSOLE (Core p.203; the owner, 2026-12-12): "a spot in the weapon's tab with a dropdown letting you pick which pilot. Show each pilot's skill and
  // hits in that list". The swap happens in the End Phase (before the first move: at once); the one in the back seat takes no ammunition-explosion damage.
  if (e && e.crew) {
    const want = e.crew.want || e.crew.pilot, wait = want !== e.crew.pilot;
    real.push(`<div class="p38eq"><span>Pilot (command console)</span><select class="p38crew" data-u="${u.id}">${e.crew.warriors.map((w) => `<option value="${w.id}"${w.id === want ? " selected" : ""}>${w.id}: Gunnery ${w.gunnery}, Piloting ${w.piloting}, ${w.hits} hit${w.hits === 1 ? "" : "s"}${w.pilot ? " (pilot now)" : ""}</option>`).join("")}</select><span class="why">${wait ? "swaps in the End Phase" : ""}</span></div>`);
  }
  const rows = real.join("");
  return tabNova(u, e, first) + (rows ? `<div class="p38eqs">${rows}</div>` : "");
}
// Status: the physical attacks. In the Physical Attack Phase they are the engine's own list; at other times the base numbers from the book (an
// engine field to add): punch 1 per 10 tons or part, per arm (Core p.82); kick 1 per 5 tons (p.81); both Piloting - 1 before other modifiers
function tabPhys(u) {
  const r = S.req;
  if (r && r.kind === "physical" && r.unit === u.id && r.attacks) {
    // an attack the unit cannot make is greyed, with no reason given (the owner, 2026-12-12: grey out illegal actions rather than explain them)
    const all = [...r.attacks.map((x) => [x.name + (typeof x.target === "string" ? ` (building ${x.target})` : ""), typeof x.target === "string" ? "hits" : tnText(x.tn), physDmg(x), ""]), ...(r.blocked || []).map((x) => [x.name, "—", "", " dry"])];
    return `<div class="p38w ro"><div class="hd ph"><span>Attack</span><span>TN</span><span>Dmg</span><span></span></div>${all.map(([n, tn, d, c]) => `<div class="w${c}"><div class="l1 ph"><b>${esc(n)}</b><span>${tn}</span><span>${d}</span><span></span></div></div>`).join("")}</div>`;
  }
  // outside the phase: the engine's own list against a made-up standing 'Mech in the hex ahead (query "phys_look", P38b): the unit's own numbers
  // (actuator damage, piloting, heat and the like), nothing that belongs to a real target. Asked again when the unit's state changes.
  const look = tabPhysLook(u);
  if (look && look.attacks) {
    const rows = look.attacks.length ? look.attacks.map((x) => `<div class="w"><div class="l1 ph"><b>${esc(x.name)}</b><span>${x.tn}</span><span>${x.damage}</span><span></span></div></div>`).join("") : '<div class="msg">None possible now.</div>';
    return `<div class="p38w ro"><div class="hd ph"><span>Attack</span><span>Own TN</span><span>Dmg</span><span></span></div>${rows}</div>`;
  }
  // an enemy unit, or the answer not here yet: the book's base numbers worked out on the page
  const t = u.tons || 0, pt = (u.piloting ?? 5) - 1;
  return `<div class="p38w ro p38new"><div class="hd ph"><span>Attack</span><span>Base TN</span><span>Dmg</span><span></span></div>
    <div class="w"><div class="l1 ph"><b>Punch (each arm)</b><span>${pt}</span><span>${Math.ceil(t / 10)}</span><span></span></div></div>
    <div class="w"><div class="l1 ph"><b>Kick (each leg)</b><span>${pt}</span><span>${Math.floor(t / 5)}</span><span></span></div></div></div>`;
}
// what entering a hex costs the active unit and its risks (query "entry_look", the owner 2026-12-12: the Hex tab), kept with the state it was asked in
const tabEntrySeen = {};
function tabEntry(u, l) {
  if (!u || u.team !== S.myTeam || !u.hex || !l) return null;
  const key = JSON.stringify([u.id, u.hex, l, u.prone, u.crit_alive]), got = tabEntrySeen[key];
  if (got) return got === "wait" ? null : got;
  tabEntrySeen[key] = "wait";
  const seq = S.seq;
  query({ q: "entry_look", unit: u.id, hex: l }).then((r) => { if (seq !== S.seq || !r || r.error || !r.entry) { delete tabEntrySeen[key]; return; } tabEntrySeen[key] = r.entry; drawWings(); if (typeof drawInsp === "function") drawInsp(); }, () => { delete tabEntrySeen[key]; });
  return null;
}
// the last answer of "phys_look" for a unit, kept with the state it was asked in
const tabPhysSeen = {};
function tabPhysLook(u) {
  if (u.team !== S.myTeam || !u.hex) return null;
  const key = JSON.stringify([u.hex, u.facing, u.prone, u.crit_alive, u.heat, u.move_mode, typeof phaseKey === "function" ? phaseKey() : ""]);
  const got = tabPhysSeen[u.id];
  if (got && got.key === key) return got.r;
  if (!got || got.asked !== key) {
    tabPhysSeen[u.id] = { ...(got || {}), asked: key };
    const seq = S.seq;
    query({ q: "phys_look", unit: u.id }).then((r) => {
      if (seq !== S.seq || !r || r.error || !r.phys) return;
      tabPhysSeen[u.id] = { key, asked: key, r: r.phys }; drawWings(); if (typeof drawInsp === "function") drawInsp();
    }, () => {});
  }
  return got ? got.r : null;     // the previous answer stays up until the new one arrives (no flash)
}
// the ammunition drop-down sends what the bin buttons sent (play_controls.js "bin-pick")
document.addEventListener("change", (e) => { const c = e.target.closest && e.target.closest("select.p38crew"); if (c) { act({ dataset: { act: "sw-crew", u: c.dataset.u, v: c.value } }, "tap"); return; } const s = e.target.closest && e.target.closest("select.p38bin"); if (!s) return; act({ dataset: { act: "bin-pick", w: s.dataset.w, b: s.value } }, "tap"); });

// ---- 1 + 2. the wings
function drawWings() {
  tabKeepDecl();   // every redraw: so the Weapons tab can show a unit's last declaration rows in other phases
  for (const s of ["L", "R"]) {
    const w = $("wing" + s), st = UI.wing[s], ws = tabWing(s);
    w.classList.toggle("open", st > 0); w.classList.toggle("full", st === 2); document.querySelector(".edge." + s).hidden = st > 0;
    w.querySelector(".wh").innerHTML = tabRow().map((t) => `<button data-act="wtab" data-side="${s}" data-tab="${t}" class="${t === ws.tab ? "on" : ""}">${t}</button>`).join("");
    if (!st) continue;
    if (ws.tab === "Team") { putCards(w.querySelector(".wbody"), teamCards(s)); continue; }
    const uid = ws.subj === "mine" ? (activeUnit() || {}).id : tabSelected(), u = unit(uid);
    const subj = `<div class="p38subj">Shows <button class="sm ${ws.subj === "mine" ? "on" : ""}" data-act="p38subj" data-side="${s}" data-v="mine">Mine</button><button class="sm ${ws.subj === "sel" ? "on" : ""}" data-act="p38subj" data-side="${s}" data-v="sel">Selected</button>
      <span class="msg">${u ? esc(u.name + " " + (u.mech || "")) : "nothing selected"}</span></div>`;
    w.querySelector(".wbody").innerHTML = subj + tabPage(ws.tab, uid, ws.tab === "Hex" && u ? u.hex : null, false);
  }
}
// THE TEAM CARDS: every unit of one team as the expanded placard the map shows for the selected unit (cardLines), in the order of the team list. A tap is a
// tap on the unit's chip (it is selected and the map goes to it), a long press opens the inspector on it. The wings show two teams; with more, the arrows
// go round the others (the one in the other wing is passed over).
const teamNames = () => [...new Set(S.units.map((u) => u.team))];
const wteam = (s) => { const T = teamNames(), w = UI.wteam || (UI.wteam = { L: 0, R: 1 }); return T[w[s]] ?? T[s === "L" ? 0 : 1]; };
function teamStep(s, d) { const T = teamNames(), o = wteam(s === "L" ? "R" : "L"); let i = T.indexOf(wteam(s)); do i = (i + d + T.length) % T.length; while (T[i] === o && T.length > 1); UI.wteam[s] = i; }
function teamCards(s) {
  const t = wteam(s), us = S.units.filter((u) => u.team === t); if (!us.length) return '<p class="msg">No team.</p>';
  const col = teamColour(us[0]), sel = UI.last && UI.last.kind === "unit" ? UI.last.id : null, name = (x) => `<span class="un" style="color:${col};--ol:${outlineFor(col)}">${x}</span>`;
  const arr = (d, c) => (teamNames().length > 2 ? `<button class="sm" data-act="wteam" data-side="${s}" data-d="${d}" aria-label="${d < 0 ? "Previous" : "Next"} team">${c}</button>` : "");
  return `<div class="p38subj">${arr(-1, "&lsaquo;")}${name(esc(t))}<span class="msg">${us.filter((u) => !u.destroyed).length} of ${us.length} left</span>${arr(1, "&rsaquo;")}</div>
    <div class="tcards">${us.map((u) => `<div class="selcard tcard${u.id === sel ? " on" : ""}${u.destroyed ? " dead" : ""}" data-act="chip" data-u="${u.id}" style="border-top:3px solid ${col}"><div class="nm">${name(`${esc(u.name || "")} ${esc(u.mech || "")}`)}</div>${cardLines(u, "", "")}</div>`).join("")}</div>`;
}
// the cards of a list too tall for its place close up in steps (play.html `.tcards`): first the same words on fewer lines, then without pilot / move / heat, then
// without the state line of a unit with nothing to report; the selected unit's card stays whole. What still does not fit is scrolled
// (a redraw that changes no card leaves the list alone: `putCards` compares the words, and the steps are tried again only for new words or a new size)
function putCards(b, html) { if (b.tcHtml === html && b.querySelector(".tcards")) return; b.innerHTML = html; b.tcHtml = html; b.tcFit = ""; }
function fitTeamCards() {
  for (const b of document.querySelectorAll("#app .wing.open .wbody, #app .insp.open .ib")) {
    const L = [...b.querySelectorAll(".tcards")]; if (!L.length) continue;
    const size = b.clientWidth + "x" + b.clientHeight; if (b.tcFit === size) continue; b.tcFit = size;
    for (const c of ["", " s1", " s1 s2", " s1 s2 s3"]) { L.forEach((l) => { l.className = "tcards" + c; }); if (b.scrollHeight <= b.clientHeight + 1) break; }
  }
}
// ---- 3. the inspector: a contextual tab, said why
function tabPick(uid, hex) {
  const here = hex ? S.units.filter((x) => gnd(x.hex) === gnd(hex) && !x.destroyed) : [], u = unit(uid), k = phaseKey(), a = activeUnit();
  if (here.length > 1) return ["Hex", `${here.length} units in hex ${hex}: pick one`];
  if (!u) return ["Hex", hex ? `hex ${hex}` : "nothing selected"];
  if (u.team !== S.myTeam) return k === "fire" || k === "phys" ? ["Armor", `an enemy in ${TAB_PH[k]}: where it is hurt`] : ["Status", "an enemy: its sheet"];
  if (a && u.id === a.id) return k === "fire" || k === "end" ? ["Weapons", k === "fire" ? "your unit, firing now" : "your unit in the End Phase: its switches"] : ["Hex", `your unit in ${TAB_PH[k]}: what else it can do here`];
  return ["Status", "your unit, not the one asked now"];
}
function openInsp(tab, hex, uid, why) {
  let t = TAB_OF[tab] || tab, reason = why ? `you pressed ${why}` : "";
  if (tab === "Unit" || tab === "Hex" || tab === "Target") { const [pt, pw] = tabPick(uid, hex || (unit(uid) || {}).hex); t = pt; reason = pw; }
  UI.insp = { open: 1, tab: t, sub: null, hex: hex || null, uid: uid ?? null, why: reason }; if (!UI.wide) UI.wing = { L: 0, R: 0 }; UI.menu = false; chrome();
}
function drawInsp() {
  const I = UI.insp, box = $("insp"); box.classList.toggle("open", I.open > 0); box.classList.toggle("full", I.open === 2); $("icatch").classList.toggle("on", I.open === 1);
  if (!I.open) return;
  // the to-hit math and an attack line's weapons (a long press on a number or a line) are the inspector's own views, not tabs
  const a = activeUnit(), uid = I.uid != null ? I.uid : a && a.id, u = unit(uid), math = I.tab === "To-hit" || I.tab === "Attack";
  // ONE header line: the page and why it opened; the unit's name, TN and range are the Selected bar's words just above (the owner, 2026-12-09)
  box.querySelector(".t1").innerHTML = `${I.tab === "To-hit" ? "To-hit math" : I.tab === "Attack" ? "Attack" : I.tab}${I.hex ? " &middot; hex " + I.hex : ""}`;
  box.querySelector(".t2").innerHTML = I.why ? `<span class="p38why hlp">${esc(I.why)}</span>` : "";   // why it opened on this tab: a help note (P39 item 29)
  // the to-hit math is the inspector's own view (a long press on a to-hit number), not a tab: the tab row stays, none lit
  box.querySelector(".it").innerHTML = (I.tab === "Options" ? [...tabRow(), "Options"] : tabRow()).map((t) => `<button data-act="itab" data-tab="${t}" class="${t === I.tab ? "on" : ""}">${t}</button>`).join("");
  if (I.tab === "Team") { putCards(box.querySelector(".ib"), `<div class="tboth"><div>${teamCards("L")}</div><div>${teamCards("R")}</div></div>`); return; }
  box.querySelector(".ib").innerHTML = I.tab === "Options" ? pageHtml("Options", {}) : math ? pageHtml(I.tab, { uid }) : tabPage(I.tab, uid, I.hex, true);
}
// the tabs' own presses (subject switch, stored tab, tab and context picks): act() (play_controls.js) asks here first; true = handled
function tabAct(t) {
  const d = t.dataset;
  if (d.act === "p38subj") { tabSetWing(d.side, { subj: d.v }); chrome(); return true; }
  if (d.act === "wtab") { tabSetWing(d.side, { tab: d.tab }); chrome(); return true; }
  if (d.act === "wteam") { teamStep(d.side, +d.d); chrome(); return true; }
  if (d.act === "itab") { UI.insp.tab = d.tab; UI.insp.why = ""; chrome(); return true; }
  if (d.act === "ictx") { const id = +d.u, x = unit(id); if (!x) return true; UI.insp.uid = id; UI.last = { kind: "unit", id }; if (S.fire && S.req.enemies.some((e) => e.id === id)) setTcur(id);
    const [pt, pw] = tabPick(id, null); UI.insp.tab = pt; UI.insp.why = pw + " (picked in the hex)"; chrome(); return true; }
  return false;
}

// THE MENU IN SECTIONS THAT OPEN AND CLOSE (the owner, 2026-12-15: "Menu probably needs drop down sections that open when you click on the catagory title. (The ones
// with arrows that point at the title, and then point down when the catagory is expanded."; "Figure out defaults later"): a tap on a section's title opens
// or closes it; every section starts closed, and the ones opened stay open until the page is closed. Report a problem stays outside them, one tap away
const MENU_OPEN = new Set();
// TROUBLESHOOTING (the owner, 2026-12-16: "add another category to menu. 'Trouble shooting' add the new tool there, and move debug info and widget labels
// into that category"): the debug box, the widget labels and the performance recorder (perf_rec.js)
function perfItem(it) {
  if (!window.PERFREC) return "";
  if (PERFREC.on()) return it(`Stop recording performance (${PERFREC.fmt(PERFREC.elapsed())})`, "perf-rec", "", true);
  return it("Record performance", "perf-rec") + (PERFREC.has() ? it("Show the last performance report", "perf-show") : "");
}
// THE CAMERA'S FOLLOWING, one row with two toggles side by side (the owner, 2026-12-20: the setting for watching a game and the one for his own games are
// separate): "Watching" is a battle played by others (bots, a spectator), "My games" the player's own
function camRow() { return `<div class="item duo"><span>Camera follows</span><b class="${PB.followWatch ? "on" : ""}" data-act="camfollow" data-v="watch">Watching</b><b class="${PB.followLive ? "on" : ""}" data-act="camfollow" data-v="live">My games</b></div>`; }
function drawMenu() {
  const m = $("menu"); m.hidden = !UI.menu; if (!UI.menu) return;
  const it = (label, act, extra, on) => `<div class="item ${on ? "on" : ""}" data-act="${act}" ${extra || ""}>${label}</div>`;
  const sec = (title, items) => { const open = MENU_OPEN.has(title);
    return `<div class="f sec${open ? " open" : ""}" data-act="menu-sec" data-v="${esc(title)}" role="button" aria-expanded="${open}"><span class="ar" aria-hidden="true">${open ? "&#9662;" : "&#9656;"}</span>${esc(title)}</div>${open ? items : ""}`; };
  m.innerHTML = `${sec("Look", Object.entries(LOOKS).map(([k, n]) => it(n, "look", `data-v="${k}"`, O.look === k)).join(""))}
    ${sec("View", `${it("Tabletop view (3D)", "view3d", "", MV.mode === "3d")}${it("Colour-blind mode", "cvd", "", O.cvd)}${it("Range rings for the weapon", "rings", "", O.rings)}${it("Line-of-sight shade", "los", "", O.los)}${it("Help notes", "help", "", O.help)}${it("Hex numbers", "labels", "", O.labels)}${it("Attack lines", "atk", "", O.atk)}${it("Field effects (ECM, probes, network waves)", "fx", "", O.fx)}${it("Effect brightness: " + O.fxb + "%", "fxb", "", false)}${camRow()}`)}
    ${sec("Sound", `${it("Sound", "snd", "", SND.on)}${it("Volume: " + SND.vol + "%", "sndv", "", false)}`)}
    ${ONL ? sec("Online", `${it(ONL.peer.state === "open" ? "Connected to " + esc(ONL.peerName || "the other player") : ONL.peer.autoActive ? "Connection lost: reconnecting by itself" : "Connection lost", "online-info")}${it(ONL.peer.state === "open" ? "Reconnect (if the game is stuck)" : "Reconnect", "online-reconnect")}${it("Download the online log", "online-log")}${it("Leave the online game", "online-leave")}`) : ""}
    ${sec("Game", `${it("Report", "report")}${it("Reset controls (also: tap with two fingers)", "reset-controls")}${it("Save game to a file", "save-file")}${SAVE.parent ? it("Back to the earlier timeline", "back-parent") : ""}${SAVE.child ? it("On to the later timeline", "fwd-child") : ""}${it("Game options (also: long press Menu)", "options")}`)}
    ${sec("Troubleshooting", `${it("Debug info", "dbg", "", O.dbg)}${it("Label the widgets", "ids", "", O.ids)}${it("Snapshot (save a report of now)", "snapshot")}${perfItem(it)}`)}
    ${it("Report a problem&hellip;", "bug-report")}${it("Return to setup", "lab")}`;   // outside the sections, so each is one tap from the Menu (keeper K10;
    // The owner, 2026-12-17: "Return to setup" in the top level, below Report a problem, "I use it the most")
}
function toast(msg) { const t = $("toast"); t.textContent = msg; t.hidden = false; clearTimeout(toast.t); toast.t = setTimeout(() => (t.hidden = true), msg.length > 60 ? 4200 : 2600); }

// ---- the pages (one set of tabs, shared by the wings and the inspector)
function armorBars(u) {
  const row = (lab, l, r, cf) => `<span>${lab}</span><i><b style="width:${Math.round(l * 100)}%;background:${cf(l)};margin-left:auto"></b></i><i><b style="width:${Math.round(r * 100)}%;background:${cf(r)}"></b></i>`;
  return `<div class="bars"><span></span><span class="msg">left side</span><span class="msg">right side</span>${row("Armor", sideFrac(u, "a", "Left"), sideFrac(u, "a", "Right"), (v) => (O.cvd ? (v > 0.5 ? "#56B4E9" : v > 0.25 ? "#F0E442" : "#D55E00") : v > 0.5 ? "#6fbf86" : v > 0.25 ? "#dba94a" : "#e07468"))}${row("Structure", sideFrac(u, "s", "Left"), sideFrac(u, "s", "Right"), (v) => (v > 0.5 ? BAR.s : O.cvd ? "#D55E00" : "#e07468"))}</div>`;
}
function pageHtml(tab, ctx) {
  const a = activeUnit(), k = phaseKey(), u = (ctx.uid != null && unit(ctx.uid)) || a;
  if (!u && tab !== "Options" && tab !== "Hex") return '<p class="msg">Nothing to show yet.</p>';
  if (tab === "Hex") {
    const l = gnd(ctx.hex || (UI.last && UI.last.kind === "hex" ? UI.last.l : u && u.hex)), h = l && S.board && S.board.hexes[l]; if (!h) return '<p class="msg">No hex.</p>';
    const here = S.units.filter((x) => gnd(x.hex) === l && !x.destroyed), acts = [];
    if (S.fire) { here.filter((x) => S.req.enemies.some((e) => e.id === x.id)).forEach((x) => acts.push(`<button data-act="opt" data-k="tgtunit" data-u="${x.id}">Target ${esc(x.name)}</button>`));
      acts.push(`<button data-act="opt" data-k="tgthex" data-l="${l}">Target this hex</button>`); if (h.b) acts.push(`<button data-act="opt" data-k="tgthex" data-l="${l}">Target the building</button>`);
      // the spot toggle here too: the unit firing now spots (or stops spotting) a unit in this hex, or the hex
      const me = S.fire.unit;
      here.filter((x) => spotting(me, x.id) || spotCount(x.id)).forEach((x) => acts.push(`<button data-act="spot" data-t="${x.id}">${spotting(me, x.id) ? "Unspot" : "Spot"} ${esc(x.name)}</button>`));
      if (spotting(me, "hex:" + l) || spotCount("hex:" + l) !== 0) acts.push(`<button data-act="spot" data-t="hex:${l}">${spotting(me, "hex:" + l) ? "Unspot" : "Spot"} this hex</button>`); }
    for (const [to, words] of [[l, h.core ? "Plan a move onto the roof" : "Plan a move here"], [l + "i", "Plan a move inside"]]) if (moving() && !here.some((x) => x.hex === to) && reachHas(to)) acts.push(`<button data-act="opt" data-k="moveto" data-l="${to}">${words}</button>`);
    const en = !here.length && a && a.team === S.myTeam ? tabEntry(a, l) : null;
    const enRow = en ? `<span>Entering</span><span>${en.cost == null ? "not allowed from " + esc(en.from) : en.cost + " MP from " + esc(en.from)}</span>${(en.risks || []).map((x) => `<span>Risk</span><span>${esc(x)}</span>`).join("")}` : "";
    return `<h4>Hex ${l}</h4><div class="kv"><span>Level</span><span>${h.core ? levelText(h) : h.l || 0}</span><span>Terrain</span><span>${esc(terrainText(h))}</span>${enRow}${a && a.hex ? `<span>Range</span><span>${dist(a.hex, l)} hex${dist(a.hex, l) === 1 ? "" : "es"} from ${esc(a.name)}</span>` : ""}</div>
      <h4>In this hex</h4>${here.length ? here.map((x) => `<div>${esc(x.name)} ${esc(x.mech || "")}${h.core ? (isIn(x.hex) ? " (inside)" : " (on the roof)") : ""}${x.shutdown ? " (shut down)" : ""}${x.prone ? " (prone)" : ""}</div>`).join("") : '<p class="msg">Nothing.</p>'}
      ${acts.length ? `<h4>Special actions</h4><div class="acts">${acts.join("")}</div>` : ""}`;
  }
  if (tab === "To-hit") {
    // the base number of one of the person's own units (a long press on the to-hit box on its placard): the engine's items, from the active unit
    const fr = UI.tnFriend != null && S.fire && S.fire.friends && S.fire.friends.get(UI.tnFriend);
    if (fr) return `<h4>${esc((unit(fr.id) || {}).name || "")} &middot; range ${fr.distance} &middot; base number</h4>${tnPartsTable(fr.parts, fr.base_tn)}`;
    const D = S.decl, w = D && D.rows.find((x) => x.id === (UI.focusW ?? D.focus));
    if (S.req && S.req.kind === "physical") return physTnHtml();
    // no weapon in focus (a long press on a target's to-hit box): the BASE number, before any weapon's range band or own change, from the engine's breakdown
    if (D && !w && D.req && D.req.breakdown && D.req.base_tn != null) return tnTableHtml(D.req, { name: "Base number (before range)", parts: null, adj: 0, tn: D.req.base_tn });
    if (!D || !w) return '<p class="msg">No weapon is being aimed now.</p>';
    return tnTableHtml(D.req, w);
  }
  if (tab === "Attack") {
    const sel = UI.atkSel;
    if (sel && sel.kind === "past") { const x = (S.atkList || [])[sel.i]; if (x) return `<h4>${esc(x.a)} &rarr; ${esc(x.t)}</h4><p class="msg">turn ${x.turn}, ${x.hits} of ${x.shots} hit</p><div class="cardrep">${reportHtml(x.lines)}</div>`; }
    if (sel && sel.kind === "mine") { const x = UI.mine[sel.i]; if (x) return `<h4>${esc(x.a)} &rarr; ${esc(x.t)} (committed)</h4><table><tr><th>Weapon</th><th>TN</th></tr>${x.w.map((y) => `<tr><td>${esc(y.n)}</td><td class="n">${tnText(y.tn)}</td></tr>`).join("")}</table>${x.w.filter((y) => y.parts).map((y) => `<h4>${esc(y.n)}</h4>${tnPartsTable(y.parts, y.tn)}`).join("")}`; }
    if (S.fire && S.decl) { const T = fireTotals(), F = S.fire, st = fireStance();
      if (!T.n) return '<p class="msg">No weapon is on yet.</p>';
      return [...T.per].map(([t, v]) => { const req = (F.pvt.get(t) || {}).req || { weapons: [] }; return `<h4>${esc((unit(t) || {}).name || t)} &middot; range ${req.distance ?? "?"}${t === primaryOf() ? " &middot; primary" : " &middot; secondary (+1)"}</h4><table><tr><th>Weapon</th><th>TN</th><th>Heat</th></tr>${[...F.assign].filter(([wid, x]) => x === t && !(st && stanceOut(t, st).includes(wid))).map(([wid]) => { const w = req.weapons.find((x) => x.id === wid) || {}; return `<tr><td>${esc(w.name || wid)}</td><td class="n">${tnText(w.tn)}</td><td class="n">${w.heat ?? ""}</td></tr>`; }).join("")}</table><p class="note">about ${v.ev.toFixed(1)} damage</p>`; }).join("");
    }
    if (S.req && S.req.kind === "physical") { const on = physOn(); return on.length ? `<table><tr><th>Attack</th><th>Target</th><th>TN</th><th>Damage</th></tr>${on.map((o) => `<tr><td>${esc(o.name)}</td><td>${esc(physName(o.target))}</td><td class="n">${physTn(o)}</td><td class="n">${physDmg(o)}</td></tr>`).join("")}</table>` : '<p class="msg">No attack is on yet.</p>'; }
    return '<p class="msg">No attack.</p>';
  }
  if (tab === "Options") {
    const b = (act, v, l, on) => `<button data-act="${act}" ${v != null ? `data-v="${v}"` : ""} class="${on ? "on" : ""}">${l}</button>`;
    return `<h4>Weapons in the fire phase</h4><div class="acts">${b("wl", "ring", "Around the target", UI.wl === "ring")}${b("wl", "list", "List", UI.wl === "list")}</div>
      <h4>Look</h4><div class="acts">${Object.entries(LOOKS).map(([k2, n]) => b("look", k2, n, O.look === k2)).join("")}</div>
      <h4>View</h4><div class="acts">${b("view3d", null, "Tabletop view (3D)", MV.mode === "3d")}${b("cvd", null, "Colour-blind mode", O.cvd)}${b("rings", null, "Range rings", O.rings)}${b("los", null, "Line-of-sight shade", O.los)}${b("labels", null, "Hex numbers", O.labels)}${b("atk", null, "Attack lines", O.atk)}${b("fx", null, "Field effects (ECM, probes, network waves)", O.fx)}${b("fxb", null, "Effect brightness: " + O.fxb + "%", false)}${b("dice", null, "Dice details in the report", O.dice)}</div>
      <h4>Troubleshooting</h4><div class="acts">${b("dbg", null, "Debug info", O.dbg)}${b("ids", null, "Label the widgets", O.ids)}${b("snapshot", null, "Snapshot", false)}${window.PERFREC ? b("perf-rec", null, PERFREC.on() ? "Stop recording performance" : "Record performance", PERFREC.on()) : ""}</div>
      <h4>Tabletop looks</h4><div class="acts">${["relief", "glass", "trees", "skin", "models"].map((k2) => `<button data-act="t3" data-k="${k2}">${{ relief: "Height of a level", glass: "Glass of raised tiles", trees: "Trees", skin: "Table", models: "3D 'Mechs (a few so far)" }[k2]}: ${t3name(k2)}</button>`).join("")}${b("t3", null, "Bevel toward lower hexes", t3get().bevel).replace('data-act="t3"', 'data-act="t3" data-k="bevel"')}</div>
      <h4>Game</h4><div class="acts">${b("report", null, "Report", false)}${b("lab", null, "Return to setup", false)}</div>`;
  }
  return "";
}
function reachHas(l) { if (!S.mv) return false; const idx = usesWay() ? S.wrIdx : (S.reachIdx = S.reachIdx || reachIndex(S.mv)); return !!(idx && idx[l]); }
// the number to hit, line by line (long press a to-hit number: Section 14, I4): the engine's own list, in the G.A.T.O.R. order (Core p.63:
// Gunnery, Attacker movement, Target movement, Other, Range). The owner, 2026-12-10: every separate item, and no title for a modifier that is not
// there. The engine sends `w.parts` = [[label, value, letter]] with nothing that is zero in it; the fallback (an older answer) drops zeros too.
function tnTableHtml(req, w) {
  let parts = w.parts;
  if (!parts) {
    const b = req.breakdown || {}, mode = b.attacker_mode || "";
    parts = [["gunnery skill", b.gunnery, "G"], [`you ${{ "Stand Still": "stood still", Walk: "walked", Run: "ran", Jump: "jumped" }[mode] || mode.toLowerCase()}`, b.attacker_movement, "A"], ["target's movement", b.target_movement, "T"],
      ["terrain on the line", b.line_of_sight, "O"], ["your heat", b.heat, "O"], ["target is prone", b.target_prone, "O"], ["stealth", b.stealth, "O"], [b.note || "other", b.other, "O"], [`weapon and range`, (w.adj || 0), "R"]];
  }
  return `<h4>${esc(w.name)} &rarr; ${esc(req.target_name)} &middot; range ${req.distance}</h4>${tnPartsTable(parts, w.tn)}`;
}
// the G.A.T.O.R. table itself: letter, item, value; nothing that is zero (the first line, the skill, always stays)
function tnPartsTable(parts, tn) {
  const sgn = (n) => (n > 0 ? "+" : "") + n;
  const rows = parts.filter((p, i) => i === 0 || p[1]).map((p) => `<tr><td class="gl">${p[2] || ""}</td><td class="lb">${esc(p[0])}</td><td class="n">${p[2] === "G" ? p[1] : sgn(p[1])}</td></tr>`).join("");
  return `<table class="tnt">${rows}<tr class="tot"><td></td><td class="lb">To hit</td><td class="n">${tn != null ? `${Math.max(2, tn)}+ (${Math.round((oddsOf(tn) || 0) * 100)}%)` : "no shot"}</td></tr></table>`;
}

// ---- PHYSICAL ATTACKS work the same way as weapons (the owner, 2026-11-26; Section 14, J): punches in each arm section, push in BOTH arm sections,
// a kick in each leg place. The engine lists every attack the active unit could make on each adjacent enemy (`attacks`: kind, name, limbs,
// target, to-hit, damage) and the ones it cannot make with the reason (`blocked`: Core pp.77, 81-83). One TYPE a turn (p.77); selecting one
// punch activates both arms; a punch may go at a SECONDARY target (turn it off, pick the other target, turn it on again; p.82 lets each arm
// punch a target in its own side arc).
const PH_LOCS = { "Left Arm": "LA", "Right Arm": "RA", "Left Leg": "LL", "Right Leg": "RL", "Front Left Leg": "LA", "Front Right Leg": "RA", "Rear Left Leg": "LL", "Rear Right Leg": "RL" };
const physDmg = (o) => o.effect || o.damage;   // a push does no damage of its own: where it sends the target
const PH_SHORT = { punch: "Punch", kick: "Kick", push: "Push", club: "Club", claw: "Claw" };
// a building beside the unit is a target as a hex is one for its weapons ("hex:0810"): a blow at it always hits (Core p.135)
const physTn = (o) => (o.blocked ? "—" : o.sure ? "hits" : tnText(o.tn)), physName = (t) => { const x = tgtOf(t); return !x ? "" : x.isHex ? `building ${x.hex}` : x.name || ""; };
function physOpts() {
  const r = S.req; if (!r || r.kind !== "physical") return [];
  if (S.phys && S.phys.seq === S.seq) return S.phys.list;
  let list = [];
  if (r.attacks) list = r.attacks.map((a) => (typeof a.target === "string" ? { ...a, target: "hex:" + a.target, sure: true } : a)).map((a) => ({ ...a, key: `${a.kind}|${a.name}|${a.target}` }));
  else for (const k of r.kinds || []) for (const o of k.options) { const m = /\(([^)]+)\)/.exec(o.name); list.push({ kind: k.kind, name: o.name, limb: m ? [m[1]] : k.kind === "push" ? ["Left Arm", "Right Arm"] : [], target: r.target, tn: o.tn, damage: o.damage, heat: o.heat, key: `${k.kind}|${o.name}|${r.target}` }); }
  for (const b of r.blocked || []) list.push({ ...b, blocked: true, key: `${b.kind}|${b.name}|${b.target}|x` });
  S.phys = { seq: S.seq, list, on: new Set(), target: r.target ?? (list[0] || {}).target };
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
  return `<div class="wb ${st}" data-act="pb" data-key="${esc(o.key)}" data-loc="${loc}" title="${esc(o.name)}${o.blocked ? "" : ` · ${o.effect || o.damage + " damage"}`}">${esc(PH_SHORT[o.kind] || shortName(o.name))}${away ? `<span class="to">&rarr; ${esc(tgtOf(o.target)?.isHex ? "bldg" : short(unit(o.target) || {}))}</span>` : ""}<span class="tn" data-act="ptn" data-key="${esc(o.key)}">${o.blocked ? "×" : physTn(o)}</span></div>`;
}
function togglePhys(key) {
  physOpts(); const P = S.phys, o = P.list.find((x) => x.key === key); if (!o) return;
  if (o.blocked) return;   // greyed: no reason given (the owner, 2026-12-12)
  sndPlay(P.on.has(key) ? "toggle_off" : "toggle_on");   // the switch flips (play_sound.js)
  if (P.on.has(key)) { if (o.kind === "push") P.list.filter((x) => x.kind === "push").forEach((x) => P.on.delete(x.key)); else P.on.delete(key); return; }
  // one TYPE a turn (Core p.77): another type clears the rest; a kick is one leg
  for (const k of [...P.on]) { const x = P.list.find((y) => y.key === k); if (!x || x.kind !== o.kind || o.kind === "kick" || o.kind === "push") P.on.delete(k); }
  // one attack per limb: this limb's attack at another target goes
  for (const k of [...P.on]) { const x = P.list.find((y) => y.key === k); if (x && limbsOf(x).some((l) => limbsOf(o).includes(l))) P.on.delete(k); }
  P.on.add(key);
  // selecting one punch activates both (the owner, 2026-11-26), unless the other arm is busy elsewhere, blocked or cannot reach
  if (o.kind === "punch") { const other = P.list.find((x) => x.kind === "punch" && x.target === o.target && !x.blocked && x.key !== key && !limbsOf(x).some((l) => limbsOf(o).includes(l)));
    if (other && ![...P.on].some((k) => { const x = P.list.find((y) => y.key === k); return x && limbsOf(x).some((l) => limbsOf(other).includes(l)); })) P.on.add(other.key); }
  const tu = tgtOf(o.target); if (tu && tu.hex) MV.centreOn(tu.hex);
}
function physSetTarget(id) { physOpts(); if (!S.phys || !physOpts().some((o) => o.target === id)) return false; S.phys.target = id; const tu = tgtOf(id); UI.last = tu && tu.isHex ? { kind: "hex", l: tu.hex } : { kind: "unit", id }; const me = activeUnit(); if (tu && me && tu.hex && me.hex) look([me.hex, tu.hex], 3); return true; }
function physTnHtml() {
  const on = physOn(), list = on.length ? on : physOpts().filter((o) => o.target === physTarget());
  return `<h4>${esc((activeUnit() || {}).name || "")}: physical attacks</h4><table><tr><th>Attack</th><th>Target</th><th>TN</th><th>Damage</th></tr>${list.map((o) => `<tr><td>${esc(o.name)}</td><td>${esc(physName(o.target))}</td><td class="n">${physTn(o)}</td><td class="n">${o.blocked ? "" : physDmg(o)}</td></tr>`).join("")}</table>${list.filter((o) => o.parts && !o.blocked).map((o) => `<h4>${esc(o.name)} &rarr; ${esc((unit(o.target) || {}).name || "")}</h4>${tnPartsTable(o.parts, o.tn)}`).join("")}`;
}
function physCommit() {
  const on = physOn(), r = S.req;
  const by = boobyJ();
  if (!on.length) { send({ kind: null, ...by }); return; }
  if (r.attacks) { send({ attacks: on.map((o) => ({ kind: o.kind, name: o.name, target: isHexKey(o.target) ? hexOfKey(o.target) : o.target })), ...by }); return; }
  send({ kind: on[0].kind, ...by });
}
