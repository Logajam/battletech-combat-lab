"use strict";
// BATTLEROM play page, part 3 of 6: the overlay UI: panels, placard, attack boxes, inspector, pages. The parts: see the top of play.js.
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
const phaseKey = () => { const k = S.req && S.req.kind; return ["target", "declaration", "spot", "tag", "homing"].includes(k) ? "fire" : k === "physical" ? "phys" : k === "end_phase" ? "end" : "move"; };
const PHASE_LABEL = { move: "Movement", fire: "Weapon Attack", phys: "Physical Attack", end: "End Phase" };
const activeUnit = () => unit(S.req && S.req.unit != null ? S.req.unit : S.sel);
// the to-hit number the engine gives for a unit as a target of the active unit right now (the weapon attack's base, or the physical attack's)
function targetTn(id) {
  if (S.fire) { const e = S.fire.pvt.get(id); return e && e.req ? e.req.base_tn : null; }
  if (S.req && S.req.kind === "physical") { const p = physOpts().find((o) => o.target === id && !o.blocked); return p ? p.tn : null; }
  return null;
}
const tnText = (n) => (n == null ? "—" : String(Math.max(2, n)));      // the real number, even above 12 (Daniel, 2026-12-06: no "×")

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
  return `<button class="mpw" data-act="mpw"><span class="big">MP ${Math.max(0, max - used)}<small>/${max}</small></span><span class="ht${h.end > heatLimit(u) ? " over" : ""}">Heat &nbsp;<br>${heatLine(h.cur, h.diss, h.end).replace(/ /g, "")}</span><span class="sm">TMM +${S.attackSel ? S.attackSel.tmm ?? 0 : o ? o.tmm : 0}</span><span class="hint">${canJump ? (j ? "tap: back to ground" : "tap: Jump") : "hold: more moves"}</span></button>`;
}
// THE FOLDER TAB on the widget's outer edge, upper right (Daniel, 2026-12-03): "Jump" in the movement phase, only for a unit that jumps (lit when
// jump mode is on, grey when jumping is not active); "Flush" in the heat phases, only for a unit with coolant pods or a radical heat sink (grey when
// not needed, hazard colour while heat would remain, green once the mode is switched on).
function tabHtml() {
  const u = activeUnit(), k = phaseKey(); if (!u || !S.req) return "";
  if (k === "fire" || k === "phys" || k === "end") {
    const e = eq(u), pods = (e.coolant || {}).pods, rad = (e.radical || {}).has; if (!pods && !rad) return "";
    const end = k === "fire" ? fireHeatParts().end : k === "end" ? S.req.heat.projected : Math.max(0, (u.heat || 0) + (u.move_heat || 0) - (u.sinks ?? 0));
    const on = pods ? e.coolant.mode === "now" : !!e.radical.on, st = on ? "on" : end > 0 ? "haz" : "off";
    return `<button class="mtab flush ${st}" data-act="flush" title="${on ? "Flush is ON: tap to switch it off" : "Use the coolant pods / radical heat sinks this turn"}">Flush</button>`;
  }
  if (!(u.jump > 0)) return "";
  const v = S.mv, canJump = !!v && v.jump > 0 && !standing() && !(u.prone && !S.standOn), j = canJump && jumpOn();
  return `<button class="mtab jump ${j ? "on" : canJump ? "ready" : "off"}" data-act="mpw" title="${j ? "Jump mode is ON: tap to go back to the ground moves" : canJump ? "Tap to switch to jump mode" : "Jumping is not available now"}">Jump</button>`;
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
  // no Mech / Hex toggle in the TAG step (Daniel, 2026-12-07): it follows the shooting phase's tap cycle: first tap the unit, the next tap its hex
  // THE SPOT TOGGLE (Daniel, 2026-12-03): the unit firing now spots the target in view; again to stop. Only when a friend could use it
  if (S.req && S.req.kind === "target" && S.fire && (spotting(S.fire.unit, S.fire.tcur) || spotCount(S.fire.tcur))) {
    const on = spotting(S.fire.unit, S.fire.tcur);
    return `<button class="more ctx${on ? " on" : ""}" data-act="spot" title="${on ? "Stop spotting this target" : "Spot this target for a friend's indirect fire"}">Spot</button>`; // on = yellow (the label stays short: the bar is phone-wide)
  }
  return `<button class="more ctx idle" disabled aria-hidden="true" tabindex="-1"></button>`;   // idle: the slot stays, so the heat widget never grows into it
}
// option 3 (phones: between option 2 and Undo / Clear): nothing assigned yet, so it sits idle
// in the firing phase it is NEXT TARGET (Daniel, 2026-12-05): lowest base to-hit number first, a clockwise sweep among equals (sweepOrder)
function ctx3Html() {
  // in the Movement Phase it is NEXT UNIT (Daniel, 2026-12-05): the next of your units that still has to move; the camera goes to it
  if (S.req && S.req.kind === "move_order" && S.cands && S.cands.length > 1) return `<button class="more ctx" data-act="nextunit" title="Next unit that still has to move">Next unit</button>`;
  // the TAG step has it too (Daniel, 2026-12-07): the next of the unit's TAG targets, nearest first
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
  if (r.kind === "tag") { const c = tagCand(), tn = tagTn(c), f = tagFree(); if (f) return { lab: "TAG!", sub: `hex ${f.hex} · ${f.tn}+`, col: "#e0503c" }; return c && tn != null ? { lab: "TAG!", sub: `${c.name} · ${S.tag.aim === "hex" ? "hex" : "'Mech"} ${tn}+`, col: "#e0503c" } : { lab: "Skip TAG", sub: "hold to commit", col: "#8795a5" }; }
  if (["boost", "jump_boost", "spot", "homing"].includes(r.kind)) return { lab: "Answer", sub: "the question above", col: "#8795a5", dis: true };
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
// the Report button is the report's Close button while the report is open (Daniel, 2026-12-05: "Its close button should be in the same spot as the report button")
const repOpen = () => { const r = $("report"); return !!r && r.style.display === "block"; };
function chrome() {
  const app = $("app"), W = app.clientWidth, H = app.clientHeight, wide = W >= H, k = phaseKey(), u = activeUnit();
  UI.wide = wide; if (wide && !UI.wingInit) { UI.wingInit = 1; UI.wing = { L: 1, R: 1 }; }   // landscape / PC: the wings start OPEN (Daniel, 2026-11-29, P18 item 2)
  app.classList.toggle("wide", wide); app.classList.toggle("tall", !wide); app.classList.toggle("d3", MV.is3d());
  const mine = S.units.filter((x) => x.team === S.myTeam), foes = S.units.filter((x) => x.team !== S.myTeam && S.myTeam != null);
  const tline = `<div class="tbar c3"><button data-act="menu">Menu</button><b>BattleROM</b><button class="rec" data-act="rec" title="Time travel: go back to an earlier question and play it again">&#9679; REC</button></div>`;
  const estrip = `<div class="srow"><button class="arr" data-act="step" data-team="f" data-d="-1" aria-label="Previous enemy">&lsaquo;</button><div class="chips" id="estrip">${foes.map(echip).join("")}</div><button class="arr" data-act="step" data-team="f" data-d="1" aria-label="Next enemy">&rsaquo;</button></div>`;
  const lastL = `<div class="line last"><span class="k">Last</span><span class="t">${lastText()}</span><button data-act="inspect" ${UI.last ? "" : "disabled"}>Inspect</button></div>`;
  const actL = `<div class="line act"><span class="k">Active</span><span class="t">${u ? `<b>${esc(u.name)}</b> ${esc(u.mech || "")}${u.prone ? " &middot; prone" : ""}` : '<span class="msg">waiting</span>'}</span><button data-act="${repOpen() ? "report-close" : "report"}" id="rep-btn">${repOpen() ? "Close" : "Report"}</button></div>`;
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
  $("afloat").innerHTML = `<div class="l"><span class="mpwrap">${mpwHtml()}${tabHtml()}</span><span class="opt">${ctxBtnHtml()}</span></div><div class="cc">${strikeHtml()}${commitHtml()}</div><div class="r"><span class="opt">${moreHtml()}</span><span class="opt ctx3">${ctx3Html()}</span><span class="ud">${udHtml()}</span></div>`;
  $("ring").innerHTML = (UI.wl === "ring" && !UI.pickHex ? boxes.join("") : "") + ctxHtml();
  $("phase").innerHTML = turnText();
  drawWings(); drawInsp(); drawMenu(); drawSelCard();
  layoutPanels(); placeOverlay(); drawDebug(); drawIds();
  if (typeof TT !== "undefined") TT.sync();   // REC layer: its strip, the report's tabs, the Report / Inspect buttons kept on top of their panels
}
// THE DEBUG INFO (Daniel, 2026-12-06: "The information is for you so when I send a screen shot you have more details"): window and map-area size in
// pixels, the orientation, the panel insets, the phase and question, and in 3D the camera (where it looks, its angles and distance, where it stands)
// with the on-screen scale at the active unit (what sizes dashes and lines). Menu: "Debug info", on by default.
function drawDebug() {
  const d = $("dbg"); if (!d) return; d.hidden = !O.dbg; if (!O.dbg) return;
  const app = $("app"), I = UI.ins, cam = MV.camInfo && MV.camInfo(), u = activeUnit(), f = (x) => (typeof x === "number" ? Math.round(x * 10) / 10 : x);
  const L = [`window ${innerWidth}x${innerHeight} px  map ${app.clientWidth}x${app.clientHeight}  dpr ${devicePixelRatio}  ${UI.wide ? "landscape" : "upright"}`,
    `insets l${I.l} r${I.r} t${I.t} b${I.b}  wings L${UI.wing.L} R${UI.wing.R}  ${MV.is3d() ? "3D" : "flat"}  seq ${S.seq}`,
    `phase ${phaseKey()}  question ${S.req ? S.req.kind : "-"}  active ${u ? u.name + " " + (u.hex || "") : "-"}  scale@active ${u && u.hex ? f(sc(u.hex)) : "-"}`];
  if (cam) L.push(`camera looks at x${f(cam.tx)} z${f(cam.tz)}  yaw ${f(cam.yaw)}  tilt ${f(cam.tilt)}  dist ${f(cam.dist)}  persp ${f(cam.persp)}`, `camera at x${f(cam.x)} y${f(cam.y)} z${f(cam.z)}`);
  d.textContent = L.join("\n");
}
// THE LABEL OVERLAY (Daniel, 2026-12-06: "Overlay the UI with labels (except the Menu) so I can more clearly define what I'm talking about"): a small tag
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
// THE EXPANDED PLACARD of the selected unit (Daniel, 2026-11-29, P18): a card at the top right of the map area with what the little placards leave out;
// it is the unit last clicked, else the active one. A tap opens or folds it; a long press on it opens the inspector's Summary.
function drawSelCard() {
  const c = $("selcard"), id = UI.last && UI.last.kind === "unit" ? UI.last.id : (activeUnit() || {}).id, u = id != null ? unit(id) : null;
  if (!u || !u.hex || !S.board) { c.hidden = true; return; }
  const f = fracs(u), mine = u.team === S.myTeam, col = teamColour(u), open = UI.selOpen != null ? UI.selOpen : UI.wide;
  const st = [u.destroyed ? "destroyed" : "", u.shutdown ? "shut down" : "", u.prone ? "prone" : "", u.moved ? "moved" : ""].filter(Boolean).join(", ") || "ready";
  // the same LEFT / RIGHT bars as the placards (play_map.js `sideFrac`): armour and structure split at the middle, each side wearing in from its
  // outer edge (Daniel, 2026-12-06: "do the Armor and structure bars inside it use the double sided HP bars the placards do?" They did not)
  const half = (v, cl) => `<div class="bar2"><i class="l"><b style="width:${Math.round(v.l * 100)}%;background:${cl(v.l)}"></b></i><i class="r"><b style="width:${Math.round(v.r * 100)}%;background:${cl(v.r)}"></b></i></div>`;
  const aCol = (v) => (v > 0.5 ? "#6fbf86" : v > 0.25 ? "#dba94a" : "#e07468"), sCol = (v) => (v > 0.5 ? "#8fb2d4" : "#e07468");
  const sa = { l: sideFrac(u, "a", "Left"), r: sideFrac(u, "a", "Right") }, ss = { l: sideFrac(u, "s", "Left"), r: sideFrac(u, "s", "Right") };
  // the to-hit number and the range from the ACTIVE unit, in the placard's two light boxes, to the right of the Pilot / Move / Heat lines
  const me = activeUnit(), tn = me && me.id !== u.id ? targetTn(u.id) : null, rng = me && me.hex && me.id !== u.id ? dist(me.hex, u.hex) : null;
  const boxes = me && me.id !== u.id ? `<div class="bxs"><span class="bx" title="To-hit number against this unit from ${esc(me.name)}">${tn == null ? "-" : tnText(tn) + "+"}</span><span class="bx rg" title="${rng} hex${rng === 1 ? "" : "es"} from ${esc(me.name)}">${rng}h</span></div>` : "";
  c.style.borderTop = `3px solid ${col}`;
  c.innerHTML = `<div class="nm" style="color:${col}"><span class="car" title="${open ? "Tap to fold this card" : "Tap to open this card"}">${open ? "&#9662;" : "&#9656;"}</span> ${esc(u.name || "")} ${esc(u.mech || "")}</div>` + (open ? `<div class="sub">${mine ? "yours" : "enemy"} &middot; ${st} &middot; faces ${esc(u.facing || "?")}</div>
    <div class="kvw"><div class="kv2"><span>Pilot</span><span>${u.gunnery ?? "?"} / ${u.piloting ?? "?"}${u.pilot_hits ? ` (${u.pilot_hits} hit${u.pilot_hits > 1 ? "s" : ""})` : ""}</span><span>Move</span><span>${u.walk}/${u.run}${u.jump ? "/" + u.jump : ""}</span><span>Heat</span><span>${u.heat || 0}${u.sinks != null ? ` (sinks ${u.sinks})` : ""}</span></div>${boxes}</div>
    <div class="kv2" style="grid-template-columns:auto 1fr"><span>Armor ${Math.round(f.a * 100)}%</span><span>${half(sa, aCol)}</span><span>Struct ${Math.round(f.s * 100)}%</span><span>${half(ss, sCol)}</span></div>` : "");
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
    // a CLOSED wing gives its column back (Daniel, 2026-12-06: the closed wing's area went blank but the map stayed out of it): the panel shrinks to
    // its own lines and the map's clear area grows into the column; the action bar follows the clear area
    const openL = $("wingL").classList.contains("open"), openR = $("wingR").classList.contains("open"), insL = openL ? side : 0, insR = openR ? side : 0;
    const ah = place(insL + 6, W - insL - insR - 12, 6);
    UI.ins = { l: insL, r: insR, t: 0, b: ah + 12 };
    // each open wing fills what its panel leaves (the wings are no longer sheets over the map in this layout)
    for (const sd of ["L", "R"]) {
      const w = $(`wing${sd}`), pn = $(sd === "L" ? "pnE" : "pnF"); let top = 0;
      pn.style.bottom = "0"; pn.style.height = "";
      for (const c of pn.children) if (!c.classList.contains("grow")) top = Math.max(top, c.offsetTop + c.offsetHeight);
      w.style.top = top + "px"; w.style.bottom = "0"; w.style.width = side + "px";
      if (H - top < 90) w.classList.remove("open");
      if (!w.classList.contains("open")) { pn.style.bottom = "auto"; pn.style.height = top + "px"; }
    }
  }
  else {
    for (const sd of ["L", "R"]) { const w = $("wing" + sd); w.style.top = ""; w.style.bottom = ""; w.style.width = ""; } const fb = $("pnF").offsetHeight, ah = place(6, W - 12, fb + 6); UI.ins = { l: 0, r: 0, t: $("pnE").offsetHeight, b: fb + ah + 12 }; }
  const I = UI.ins, cw = W - I.l - I.r;
  const m = $("menu"), mb = document.querySelector('#pnE [data-act="menu"]'); if (m && mb) { const r = mb.getBoundingClientRect(); m.style.left = Math.max(6, r.left) + "px"; m.style.top = (r.bottom + 4) + "px"; }
  const t = $("toast"); t.style.left = (I.l + cw / 2) + "px"; t.style.top = (I.t + 8) + "px";
  const a = $("ask"); a.style.left = (I.l + 6) + "px"; a.style.top = (I.t + 44) + "px"; a.style.bottom = "auto"; a.style.maxWidth = Math.min(440, cw - 12) + "px";
  // the move confirmation sits just above the Commit button (Daniel, 2026-11-28: "The warning should also be just above the commit button"), and is
  // CENTRED on it (Daniel, 2026-12-05): its two equal buttons make the dividing line between them the box's middle, so the line is over the Commit button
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
const HEX_EFFECT = { none: "no effect (the ground does not care)", fire: "heat toward a fire (4 in a phase lights woods, p.123)", minefield: "lays a minefield", "area effect": "area-effect damage", smoke: "smoke", inferno: "inferno fire", homing: "homes on a TAG-designated target within 8 hexes of the hex when it arrives; fails if there is none" };
// the round the weapon will draw from, when it is not standard (a small tag on its box in the fire phase)
const binTag = (w) => { const sel = (w.bins || []).find((b) => b.selected) || (w.bins || [])[0]; return sel && sel.munition && sel.munition !== "standard" ? munName(sel.munition) : ""; };
function attackBoxes() {
  const k = phaseKey();
  // THE TAG STEP IS A TAG-ONLY WEAPONS PHASE (Daniel, 2026-12-06): the same grid as the Weapon Attack Phase; the TAG is the one live box (its number is the
  // selected target's), every other weapon is greyed; clicking the TAG box picks the nearest target, or puts the pick away
  if (k === "fire" && S.req && S.req.kind === "tag" && S.tag) {
    const c = tagCand(), f = tagFree(), tn = f ? f.tn : tagTn(c), list = S.wlist[S.req.unit] || [], isTag = (w) => /TAG\s*$/i.test(w.name || "");
    return list.map((w) => {
      const live = isTag(w), st = !live ? "out" : (c || f) && tn != null ? "on" : "rdy";
      return `<div class="wb ${st}" data-act="${live ? "tagwb" : "none"}" data-w="${w.id}" data-loc="${locOf(w)}" title="${esc(w.name)}${live ? (f ? " &middot; hex " + esc(f.hex) : c ? " &middot; " + esc(c.name) + (S.tag.aim === "hex" ? "'s hex" : "") : " &middot; tap a target") : " &middot; not used in the TAG step"}">${esc(weaponLabel(w.name))}<span class="tn">${live ? tnText(tn) : "—"}</span></div>`;
    });
  }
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
    <div class="f">View</div>${it("Tabletop view (3D)", "view3d", "", MV.mode === "3d")}${it("Colour-blind mode", "cvd", "", O.cvd)}${it("Range rings for the weapon", "rings", "", O.rings)}${it("Line-of-sight shade", "los", "", O.los)}${it("Debug info", "dbg", "", O.dbg)}${it("Label the widgets", "ids", "", O.ids)}${it("Hex numbers", "labels", "", O.labels)}${it("Attack lines (the latest turn)", "atk", "", O.atk)}
    ${ONL ? `<div class="f">Online</div>${it(ONL.peer.state === "open" ? "Connected to " + esc(ONL.peerName || "the other player") : "Connection lost", "online-info")}${it(ONL.peer.state === "open" ? "Reconnect (if the game is stuck)" : "Reconnect", "online-reconnect")}${it("Download the online log", "online-log")}${it("Leave the online game", "online-leave")}` : ""}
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
    if (v && !v.entry && v.walk > 0 && !standing() && !jumpOn()) acts.push(`<button data-act="opt" data-k="back" class="${S.backOn ? "on" : ""}">Back up</button>`);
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
      <h4>View</h4><div class="acts">${b("view3d", null, "Tabletop view (3D)", MV.mode === "3d")}${b("cvd", null, "Colour-blind mode", O.cvd)}${b("rings", null, "Range rings", O.rings)}${b("los", null, "Line-of-sight shade", O.los)}${b("dbg", null, "Debug info", O.dbg)}${b("ids", null, "Label the widgets", O.ids)}${b("labels", null, "Hex numbers", O.labels)}${b("atk", null, "Attack lines", O.atk)}${b("dice", null, "Dice details in the report", O.dice)}</div>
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
