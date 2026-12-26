"use strict";
// BATTLEROM play page, part 5 of 6: unit pages, the press system, keys, confirmations. The parts: see the top of play.js.
// ---------------------------------------------------------------- what the pages show of a unit (the old dock's tabs, now in the inspector and the
// wings): its weapons, its armour as pips, its equipment switches
// the ammunition loaded for a weapon (the owner, 2026-12-03): "Thunder x3 (24), Semi-guided x1 (8), Standard x2 (16)"; bins = the count of bins of that kind
const munName = (m) => { const t = String(m || "standard").replace(/_/g, " "); return t.charAt(0).toUpperCase() + t.slice(1); };
const rangeText = (r) => (r ? `${r.min ?? "-"}/${r.short}/${r.medium}/${r.long}` : "?");
const dmgText = (w) => (w.damage ? w.damage : w.rack ? w.rack + " msl" : "-");
function equipBody(u) {
  const e = eq(u), mine = u.team === S.myTeam; if (!mine) return '<div class="msg">Enemy unit: view only.</div>';
  // online (S1, 2026-12-11): a switch set while the other player's question shows would be applied at a different point of the battle on
  // their machine, so the switches wait for this player's own question
  if (S.theirs) return '<div class="msg">The switches can be set when the next question is yours. The other player is answering now.</div>';
  const headAmmo = ((S.critNames[u.id] || {}).Head || []).some((n) => /ammo/i.test(n));
  const rows = [];
  if (!u.no_heat) rows.push(`<div class="sw"><label>Heat sinks off</label><button class="sm" data-act="sw-sinks" data-d="-1">&minus;</button><b>${e.sinks.off}</b> of ${e.sinks.working}<button class="sm" data-act="sw-sinks" data-d="1">+</button><button class="sm" data-act="sw-sinks" data-d="auto">Automatic</button><span class="msg">${e.sinks.chosen ? "set by you" : "automatic"}</span></div>`);
  // FLUSH (the owner, 2026-12-09): coolant pods and radical heat sinks are used at will, for this turn's Heat Phase only (Core pp.102-103, 208);
  // the Flush flag and the End Phase question come here. Pods: one line, like an ammo choice; radical sinks: the roll they need now.
  if (e.jettison) rows.push(`<div class="sw"><label>Missile launchers</label><button class="sm" data-act="sw-jettison" data-u="${u.id}">Jettison</button></div>`);
  rows.push(`<div id="flushsec"></div>`);
  if (e.coolant.pods) rows.push(coolantRow(e));
  if (e.radical.has) rows.push(radicalRow(e));
  if (e.boost.has) rows.push(`<div class="sw"><label>MASC / supercharger</label><span class="msg"><span class="hlp">Used when the route needs it (orange hexes). </span>Next roll ${e.boost.tn}+.</span></div>`);
  { const pr = PT.other(u) ? "" : powerRow(e); if (pr) rows.push(pr); }   // voluntary shutdown: set any time, done in the next End Phase (p.105)
  for (const j of e.jammed || []) rows.push(`<div class="sw"><label>${esc(j.name)} jammed</label><button class="sm ${j.unjam ? "on" : ""}" data-act="sw-unjam1" data-name="${esc(j.name)}">${j.unjam ? "Clear it next turn" : "Leave it"}</button></div>`);
  for (const c of e.capacitors || []) rows.push(`<div class="sw"><label>${esc(c.name)} ${c.bombast ? "bombast laser" : "capacitor"}${c.charged ? " (charged)" : ""}</label><button class="sm ${c.charge ? "on" : ""}" data-act="sw-cap" data-name="${esc(c.name)}">&#9889; ${c.charge ? "Charge" : "Fire normally"}</button> <button class="sm ${c.auto ? "on" : ""}" data-act="sw-auto" data-name="${esc(c.name)}">auto</button></div>`);
  // AUTO EJECT: no row until ejection is built (P39 item 18); the warning for ammunition in the head stays
  if (headAmmo) rows.push(`<div class="sw"><label>Auto eject</label><span class="msg"><b class="warnt">&#9888; This unit carries ammunition in the head and auto eject is off.</b></span></div>`);
  return rows.join("");
}
// a coolant pod line: Hold, or flush one pod (by location) in this turn's Heat Phase
function coolantRow(e, uid) {
  const c = e.coolant, pick = c.mode === "now" ? (c.pod ?? (c.list[0] || {}).id) : "", us = uid != null ? ` data-u="${uid}"` : "";
  return `<div class="sw"><label>Coolant pods (${c.pods})</label><select data-act="sw-pod"${us}><option value="" ${pick === "" ? "selected" : ""}>Hold</option>${(c.list || []).map((p) => `<option value="${p.id}" ${pick === p.id ? "selected" : ""}>Flush ${esc(LOCAB[p.loc] || p.loc || "?")} this turn</option>`).join("")}</select></div>`;
}
// the radical heat sink line: On for this turn shows the roll that keeps it working (it rises with each turn of use)
function radicalRow(e, uid) {
  const r = e.radical, us = uid != null ? ` data-u="${uid}"` : "";
  if (!r.live) return `<div class="sw"><label>Radical heat sinks</label><span class="msg">destroyed</span></div>`;
  return `<div class="sw"><label>Radical heat sinks</label><button class="sm ${r.on ? "on" : ""}" data-act="sw-rad" data-v="${r.on ? 0 : 1}"${us}>${r.on ? "On this turn" : "Off"}</button>${r.on ? `<span class="msg">needs <b>${r.tn}+</b></span>` : ""}</div>`;
}
// a Nova network change touches several units: ask again for each of the team's Nova units so every tab shows the same network
async function novaSwitch(sw, uid) {
  await setSwitch(sw, uid);
  for (const m of ((eq(unit(uid)) || {}).nova || { mates: [] }).mates) await setSwitch({}, m.id);
}
// prop on `limb`, or on the next one; the fire screen's weapons and numbers are asked again (a weapon in the propping limb cannot fire)
async function propPick(uid, limb) {
  const p = propOf(unit(uid)); if (!p || p.locked) return;
  const at = p.limbs.findIndex((l) => l.loc === p.now), to = limb || p.limbs[(at + 1) % p.limbs.length].loc;
  const e = await setSwitch({ prop: to }, uid); if (!e) return;
  sndPlay("toggle_on"); if (e.prop) toast(`Propped on the ${limbName(e.prop.now)}`);
  if ((activeUnit() || {}).id === uid && phaseKey() === "fire") { if (S.decl) await setWeapons({}); else if (S.fire) await refreshPreview(); redraw(); }
}
async function setSwitch(sw, uid) {
  if (S.theirs) { toast("The switches can be set when the next question is yours."); return null; }
  const id = uid ?? S.sel, r = await query({ q: "switches", unit: id, switches: sw });
  if (r.error) { toast(r.error); return null; }
  const u = unit(id); if (u) u.equipment = r.equipment;
  if (S.req && S.req.kind === "end_phase") S.req.equipment = r.equipment;
  if (S.req && S.req.kind === "end_phase") HANDLERS.end_phase(S.req);
  chrome();
  return r.equipment;
}

// The missile launchers go for good (TW p.214); a squad that is picking its move then reaches farther, so the move is asked for afresh.
async function jettison(id) {
  if (!confirm("Jettison the missile launchers? Their missiles are lost.") || !(await setSwitch({ jettison: true }, id))) return;
  if (S.mv && S.mv.unit === id) await PT.choose({});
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
document.addEventListener("change", (e) => { const t = e.target; if (t.dataset && t.dataset.act === "sw-unjam") sendUnjam();
  if (t.dataset && t.dataset.act === "sw-pod") setSwitch(t.value === "" ? { coolant: "hold", coolant_pod: null } : { coolant: "now", coolant_pod: +t.value }, t.dataset.u != null ? +t.dataset.u : undefined); });
function sendUnjam() { const names = [...document.querySelectorAll('[data-act="sw-unjam"]')].filter((c) => c.checked).map((c) => c.dataset.name); setSwitch({ unjam: names }, S.req ? S.req.unit : S.sel); }
// a touch on the uncovered map while the inspector is open ONLY closes it (no move, no target)
$("icatch").addEventListener("pointerdown", (e) => { e.preventDefault(); e.stopPropagation(); UI.insp.open = 0; chrome(); });
// every press of a control makes a sound (play_sound.js): its own (a switch...) or, once handled, `select` when it changed the Last line, else `press`
function act(t, kind, info = {}) { const after = sndBefore(t, kind); try { return act0(t, kind, info); } finally { after(); } }
function act0(t, kind, info = {}) {
  if (tabAct(t)) return;   // the tabs' own presses (play_panels.js)
  const d = t.dataset, a = d.act, D = S.decl, k = phaseKey(), side = d.side;
  // the Menu's on / off items flip a switch (play_sound.js): up when it turns on, down when it turns off (the item is lit while on)
  if (kind === "tap" && SND_MENU_TOGGLES.has(a) && t.closest("#menu")) sndPlay(t.classList.contains("on") ? "toggle_off" : "toggle_on");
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
    case "rec": pbBarrageUndo(); TT.toggle(); return;   // the REC layer (tt_layer.js); the old card list (timeTravelCard) is kept for the branch test until Modify replaces it
    case "branch": $("card").style.display = "none"; branchFrom(+d.at); return;
    case "fwd-child": UI.menu = false; drawMenu(); forwardToChild(); return;
    case "back-parent": UI.menu = false; drawMenu(); backToParent(); return;
    case "step": stepStrip(d.team, +d.d); break;
    case "nexttarget": nextTarget(); break;
    case "nextunit": stepStrip("m", 1); break;
    case "chip": { const id = +d.u, u = unit(id); if (!u) return; if (kind === "long") { openInsp("Unit", u.hex, id, `${u.name} in the strip`); return; } chipTap(id); return; }
    case "inspect": if (UI.insp && UI.insp.open) { UI.insp.open = 0; chrome(); return; }   // a second press closes it (prompt 2.2)
      if (UI.last) { const L = UI.last; openInsp(L.kind === "unit" ? "Unit" : "Hex", L.kind === "unit" ? (unit(L.id) || {}).hex : L.l, L.kind === "unit" ? L.id : null, "the Last line"); } else if (noSeat()) openInsp("Team", null, null, ""); return;
    case "report": UI.menu = false; toggleReport(); return;
    case "bug-report": UI.menu = false; drawMenu(); if (window.BUGREPORT) BUGREPORT.ready().then(problemCard); else problemCard(); return;
    case "report-close": closeReport(); return;
    case "ev-details": evDetails(t); return;   // an event's full rolls, under its line (the report and REC's Log)
    case "card-close": $("card").style.display = "none"; return;
    // ---- the action buttons
    case "mpw": {
      const u = activeUnit(); if (!u || !S.req) return;
      if (kind === "long") { openInsp(k === "move" ? "Move" : "Heat", null, u.id, "the MP / heat display"); return; }
      if (k === "fire") { const e = eq(u), h = fireHeatParts(); if (h.gen > h.diss && e.coolant && e.coolant.pods) setSwitch({ coolant: e.coolant.mode === "now" ? "auto" : "now" }, u.id).then(() => chrome()); else toast("Hold for the Heat tab"); return; }
      if (k !== "move") { toast("Hold for the Heat tab"); return; }
      if (S.mv && S.mv.jump > 0 && !standing()) { S.jumpPref[S.mv.unit] = !jumpOn(); sndPlay(jumpOn() ? "toggle_on" : "toggle_off"); clearPlan(); moveIntro(); redraw(); toast(jumpOn() ? "Jump: only the jumps are lit" : "Back on the ground: walking and running"); return; }
      toast(S.mv && S.mv.jump > 0 ? "Stand up first to jump" : "Hold for more moves"); return; }
    case "more": openInsp(k === "fire" ? "Weapons" : k === "phys" ? "Attack" : k === "end" ? "Heat" : "Move", null, (activeUnit() || {}).id, "the ⋯ button"); return;
    case "standup": if (standing()) standNext(); return;
    case "commit":
      if (kind === "hold") { commitNow(); return; }
      // a tap: the warning pops up just above the Commit button with the choices (the owner, 2026-11-28 / 2026-12-02), Go there or hold the button
      { const c = commitState();
        if (phaseKey() === "fire" && fireHeatRisk()) { heatConfirm(fireHeatRisk()); return; }   // a plan that ends the turn in a heat roll asks, as Fire! held does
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
    // a wing opened on an upright screen closes the report: both lie between the two bars, and one over the other could leave neither closable
    // (the owner, 2026-12-09); on a wide screen the wings have their own columns
    case "edge": if (kind === "tap" || (kind === "flick" && (side === "L" ? info.dx > 20 : info.dx < -20))) { UI.wing[side] = 1; UI.insp.open = 0; if (!UI.wide && repOpen()) closeReport(); } break;
    case "wclose": UI.wing[side] = kind === "tap" && UI.wing[side] === 2 ? 1 : 0; if (!UI.wide && kind === "flick" && (side === "L" ? info.dx > 30 : info.dx < -30)) UI.wing[side] = 2; break;
    case "wmore": if (kind === "tap" || (kind === "flick" && (side === "L" ? info.dx > 20 : info.dx < -20))) UI.wing[side] = 2; else if (kind === "flick") UI.wing[side] = 0; break;
    case "selcard": { const id = UI.last && UI.last.kind === "unit" ? UI.last.id : (activeUnit() || {}).id, u = unit(id); if (kind === "long" && u) { openInsp("Unit", u.hex, id, "the unit card"); return; } UI.selOpen = !(UI.selOpen != null ? UI.selOpen : UI.wide); break; }
    case "iclose": UI.insp.open = 0; break;
    case "ihead": if (kind === "flick") { if (info.dy > 30) UI.insp.open = 2; else if (info.dy < -30) UI.insp.open = 0; } else if (kind === "tap") UI.insp.open = UI.insp.open === 2 ? 1 : 2; break;
    // the report's grip: a tap toggles half / full height; a flick up grows it, a flick down shrinks it (or closes it at half height)
    case "rgrip": { const r = $("report"), full = r.dataset.full === "1";
      if (kind === "tap") r.dataset.full = full ? "" : "1"; else if (kind === "flick") { if (info.dy < -30) r.dataset.full = "1"; else if (info.dy > 30) { if (full) r.dataset.full = ""; else { closeReport(); return; } } }
      if (typeof TT !== "undefined") TT.sync(); return; }
    // ---- page actions
    case "opt": optAct(d); break;
    case "wl": UI.wl = d.v; setPref("wl", d.v); UI.menu = false; break;
    case "options": UI.menu = false; openInsp("Options", null, null, "the menu"); return;
    // ---- the questions' own buttons (the question box, cards)
    case "stand": send({ stand: d.v === "1" }); return;
    case "stand-eject": send({ stand: false, eject: true }); return;     // EJECT from a prone 'Mech (the owner, 2026-12-12)
    case "boost": send({ use: d.v === "1" }); return;
    case "jump-boost": send({ use: d.v === "1" }); return;
    case "spot": ask(""); spotToggle(d.t == null || d.t === "" ? null : isHexKey(d.t) ? d.t : +d.t); return;
    case "spot-ok": ask(""); return;
    case "shield": ask(""); send(d.arm ? { arm: d.arm } : { arm: null }); return;
    case "sw-shield": setSwitch({ shield_mode: d.v }, +d.u); return;               // SHIELD MODE (the owner, 2026-12-12): "choose" (asks each phase) or "auto"
    case "pick": ask(""); send({ pick: +d.k }); return;
    case "ut-type": PT.choose(JSON.parse(d.set)); return;                    // a vehicle's form, landing, passengers (play_types.js)
    case "bin": ask(""); send({ bin: +d.k }); return;
    case "homing": ask(""); send(d.h ? { target: +d.t, hex: d.h } : { target: +d.t }); return;
    case "tagwb": { if (!S.tag) return; if (S.tag.sel != null || S.tag.free) { S.tag.free = null; S.tag.sel = null; } else { const c = [...S.req.candidates].sort((a, b) => (a.distance ?? 99) - (b.distance ?? 99))[0]; if (c) { S.tag.free = null; S.tag.sel = c.id; S.tag.aim = c.tn_mech != null ? "mech" : "hex"; } } chrome(); redraw(); return; }
    case "tagnext": { if (!S.tag) return; const o = [...S.req.candidates].sort((a, b) => (a.distance ?? 99) - (b.distance ?? 99)), i = o.findIndex((c) => c.id === S.tag.sel), c = o[(i + 1) % o.length]; if (c) { S.tag.free = null; S.tag.sel = c.id; S.tag.aim = c.tn_mech != null ? "mech" : "hex"; toast(c.name); look([(unit(c.id) || {}).hex].filter(Boolean), 3); chrome(); redraw(); } return; }
    case "booby": if (!boobyReq()) return; S.booby = !S.booby; chrome(); return;
    case "booby-cfm": ask(""); if (d.v === "1") { S.boobyOk = true; commitNow(); } return;
    case "heat-cfm": ask(""); if (d.v === "1") { S.heatOk = true; commitNow(); } return;
    case "devbox": if (S.dev) devBox(+d.w); return;
    case "devmode": if (S.dev) devMode(); return;
    case "devdet": if (S.dev) devDetonate(d.v); return;
    case "tag": send(d.id === "" ? { target: null } : { target: +d.id, aim: d.aim }); return;
    case "eject-go": $("card").style.display = "none"; if (S.req && S.req.kind === "movement") send({ eject: true }); return;
    case "end-go": send({}); return;
    case "atk-pick": { const list = S.mv.attacks.filter((x) => x.target === S.attackTarget); chooseAttack(list[+d.i]); return; }
    // weapons: modes, rates, capacitors, ammunition feeds, the distant aim, Strike
    case "mode-w": { const w = D.rows.find((x) => x.id === +d.w), i = w.modes.findIndex((m) => m.selected), next = w.modes[(i + 1) % w.modes.length]; setWeapons({ modes: { [w.id]: next.label } }); return; }
    case "rate-w": { const w = D.rows.find((x) => x.id === +d.w), i = w.rates.findIndex((m) => m.selected), next = w.rates[(i + 1) % w.rates.length]; setWeapons({ shots: { [w.id]: next.shots } }); return; }
    case "auto-w": { const w = D.rows.find((x) => x.id === +d.w), on = new Set(D.rows.filter((x) => x.auto_charge).map((x) => x.name)); on.has(w.name) ? on.delete(w.name) : on.add(w.name); setWeapons({ auto_charge: [...on] }); return; }
    case "charge-w": { const w = D.rows.find((x) => x.id === +d.w); D.charge.has(w.name) ? D.charge.delete(w.name) : (D.charge.add(w.name), D.rows.filter((x) => x.name === w.name).forEach((x) => unassign(x))); setWeapons({}); return; }
    case "bin-pick": setWeapons({ bins: { [+d.w]: d.b === "" ? null : +d.b } }); return;
    case "aim-w": D.aimFor = D.aimFor ? null : +d.id; redraw(); return;
    case "strike": { const lv = D.strike % 3; dropAlphaSecondaries(); strikePick(lv === 2 ? 1 : lv); if (lv === 2) alphaTwist(); else if (!D.sel.size) strikeTwisted(lv); D.strike++; afterAssign(); if (lv === 2 && S.fire) alphaSecondaries(); return; }
    // the equipment switches
    // the Flush flag opens the active unit's equipment, at the coolant pod / radical heat sink lines (the owner, 2026-12-09)
    case "flush": { const u = activeUnit(); if (!u) return; openInsp("Weapons", null, u.id, "flush"); requestAnimationFrame(() => { const f = document.getElementById("flushsec"); if (f) f.scrollIntoView({ block: "start" }); }); return; }
    case "sw-cool": setSwitch({ coolant: d.v }, d.u != null ? +d.u : undefined); return;
    case "sw-rad": setSwitch({ radical: d.v === "1" }, d.u != null ? +d.u : undefined); return;
    case "sw-boost": setSwitch({ boost: d.v === "1" }); return;
    case "sw-blue": setSwitch({ blue_shield: d.v === "1" }, d.u != null ? +d.u : undefined); return;
    case "nova-link": { const x = document.getElementById("novaA"), y = document.getElementById("novaB"); if (!x || !y || x.value === y.value) { toast("Pick two different units"); return; }
      novaSwitch({ nova_link: +y.value }, +x.value); return; }
    case "nova-reset": novaSwitch({ nova_reset: true }, +d.u); return;
    case "entry": stepEntry(); return;                      // how the move goes into a building (CORE_BUILDINGS)
    case "prop": propPick(+d.u, d.v); return;               // THE PROPPING ARM of a prone unit (Core p.67; the owner, 2026-12-22)
    case "sw-club": setSwitch({ club: d.v === "1" }, +d.u); return;               // PICK UP A CLUB (the owner, 2026-12-12): instead of firing this turn
    case "sw-jettison": jettison(+d.u); return;
    case "sw-vibro": setSwitch({ vibro: d.v === "1" }, +d.u); return;               // EQUIPMENT MODES (the owner, 2026-12-12): a vibroblade on / off
    case "sw-tool": setSwitch({ tool_strike: d.v === "1" }, +d.u); return;           // a vehicle's front work tool used in its charge
    case "sw-sweep": setSwitch({ sweep: d.v === "1" }, +d.u); return;               // minesweeping engineers clear or leave the mines
    case "sw-implants": setSwitch({ implants: d.v === "1" }, +d.u); return;         // a platoon's suicide implants
    case "sw-charge_pause": setSwitch({ charge_pause: d.v === "1" }, +d.u); return; // discharge armor: rest the capacitors or charge them
    case "sw-blade": setSwitch({ blade_extend: d.v === "1" }, +d.u); return;         // a retractable blade extended on a hit / kept retracted
    case "sw-crew": setSwitch({ console_pilot: d.v }, +d.u); return;           // THE COMMAND CONSOLE (Core p.203): which warrior pilots, from the End Phase
    case "sw-act": setSwitch({ activated: { [d.k]: d.v === "1" } }, +d.u); return;
    case "sw-power": setSwitch({ power: d.v || null }); return;
    case "sw-ams": { const u = unit(d.u != null ? +d.u : S.sel), off = (eq(u).ams || []).filter((x) => (x.id === +d.id ? !x.off : x.off)).map((x) => x.id); setSwitch({ ams_off: off }, u.id); return; }
    case "sw-unjam1": { const u = unit(S.sel), names = (eq(u).jammed || []).filter((x) => (x.name === d.name ? !x.unjam : x.unjam)).map((x) => x.name); setSwitch({ unjam: names }); return; }
    case "sw-auto": { const u = unit(S.sel), names = (eq(u).capacitors || []).filter((x) => (x.name === d.name ? !x.auto : x.auto)).map((x) => x.name); setSwitch({ auto_charge: names }); return; }
    case "sw-cap": { const u = unit(S.sel), names = (eq(u).capacitors || []).filter((x) => (x.name === d.name ? !x.charge : x.charge)).map((x) => x.name); setSwitch({ charge: names }); return; }
    case "sw-sinks": { const u = unit(S.sel), e = eq(u); if (d.d === "auto") setSwitch({ sinks_off: null }); else setSwitch({ sinks_off: Math.max(0, Math.min(e.sinks.working, e.sinks.off + +d.d)) }); return; }
    // the menu and the options
    case "menu-sec": if (MENU_OPEN.has(d.v)) MENU_OPEN.delete(d.v); else MENU_OPEN.add(d.v); drawMenu(); return;   // a section of the Menu opens or closes
    case "look": O.look = d.v; setPref("look", d.v); applyLook(); break;
    case "cvd": O.cvd = !O.cvd; setPref("cvd", O.cvd ? "1" : "0"); break;
    case "fx": O.fx = !O.fx; setPref("fx", O.fx ? "1" : "0"); break;
    case "fxb": { const L = ["50", "75", "100", "150", "200"]; O.fxb = L[(L.indexOf(String(O.fxb)) + 1) % L.length]; setPref("fxb", O.fxb); break; }   // field-effect brightness, percent
    case "atk": O.atk = !O.atk; setPref("atk", O.atk ? "1" : "0"); break;
    case "dice": O.dice = !O.dice; setPref("dice", O.dice ? "1" : "0"); if ($("report").firstChild) renderReport(); break;
    case "dbg": O.dbg = !O.dbg; setPref("dbg", O.dbg ? "1" : "0"); break;
    case "ids": O.ids = !O.ids; setPref("ids", O.ids ? "1" : "0"); break;
    // SOUND (play_sound.js): the switch for every sound, and the volume in steps; turning it on plays the switch, so the level is heard
    case "camfollow": pbSetFollow(d.v === "watch" ? "watch" : "live", d.v === "watch" ? !PB.followWatch : !PB.followLive); sndPlay("toggle_on"); break;
    case "snd": sndSet(!SND.on); if (SND.on) sndPlay("toggle_on"); break;
    case "sndv": sndNextVol(); sndPlay("press"); break;
    // the performance recorder (perf_rec.js): the same item starts it and stops it; stopping shows the report
    case "perf-rec": if (!window.PERFREC) return; UI.menu = false; drawMenu();
      if (PERFREC.on()) { PERFREC.stop(); perfCard(); } else { PERFREC.start(); toast("Recording performance. To stop it and see the report: Menu, Troubleshooting."); }
      break;
    case "snapshot": UI.menu = false; drawMenu(); snapshotNow(); return;
    case "perf-show": UI.menu = false; drawMenu(); perfCard(); return;
    case "perf-copy": if (window.PERFREC && window.BUGREPORT) BUGREPORT.copy(PERFREC.text()).then((ok) => toast(ok ? "Performance report copied: paste it into a message" : "Could not copy here: use Download report")); return;
    case "perf-download": if (window.PERFREC && window.BUGREPORT) BUGREPORT.download(PERFREC.text(), `battlerom-performance-${new Date().toISOString().slice(0, 16).replace(/[:T]/g, "-")}.txt`); return;
    case "help": O.help = !O.help; setPref("help", O.help ? "1" : "0"); applyLook(); break;   // the help notes (class hlp): off by default (P39)
    case "los": O.los = !O.los; setPref("los", O.los ? "1" : "0"); break;
    case "rings": O.rings = !O.rings; setPref("rings", O.rings ? "1" : "0"); break;
    case "labels": O.labels = !O.labels; setPref("labels", O.labels ? "1" : "0"); if (S.board) MV.setLabels(O.labels); break;   // the flat map's numbers on or off; the board is not painted again
    case "t3": { const k2 = d.k; if (k2 === "bevel") setPref("t_bevel", t3get().bevel ? "0" : "1"); else setPref("t_" + k2, String(t3next(k2))); MV.setting(t3get()); break; }
    case "view3d": { UI.menu = false; const want = MV.mode === "3d" ? "top" : "3d";
      MV.setMode(want, t3get()).then((got) => { setPref("view", got); if (want === "3d" && got !== "3d") showCard("<b>The tabletop view needs WebGL</b><div class=\"msg\">This browser or device could not start it, so the flat map stays.</div>"); redraw(); refocus(); }); return; }
    case "lab":
      // an online game: the connection lives in the lobby tab, so the way to it is to switch to that tab; this page stays and goes on
      // THE LINK IS DOWN (the owner, 2026-12-18: after an online game that would not reconnect, "Return to setup" went on reconnecting and a new game could
      // not be set up until the app was closed and Leave pressed): Return to setup asks whether to LEAVE, the one way that ends the session and its reconnect loop
      if (ONL && !S.over && ONL.peer.state !== "open" && ONL.role !== "watcher" && confirm("The connection to the other player is lost.\n\nOK: leave the online game, so a new game can be set up (you can come back to this one: press Host / Join, or open BattleROM again on this device).\nCancel: keep trying to reconnect in the background.")) { UI.menu = false; drawMenu(); try { ONL.leaveGame(); } catch (e) { ONL.peer.close(); } toLab("index.html", "close"); return; }
      if (ONL && !S.over && FRAMED) { UI.menu = false; drawMenu(); toLab("index.html", "hide"); return; }      // the game goes on behind the lobby; Return to game shows it again
      if (ONL && !S.over) { try { window.opener.focus(); } catch (e) { /* no opener */ } UI.menu = false; drawMenu(); showCard('<b>The game goes on here</b><div class="msg">An online game is not left from this page. Switch to the lobby tab to reach the setup; this page stays open, and the lobby can bring it back if it is closed.</div>'); return; }
      toLab("index.html", "close"); return;
    case "save-file": UI.menu = false; drawMenu(); saveToFile(); return;
    case "online-info": return;
    case "online-log": onlineLogDownload(); return;
    case "report-copy": if (window.BUGREPORT && PROBLEM) BUGREPORT.copy(BUGREPORT.text(PROBLEM)).then((ok) => toast(ok ? "Report copied: paste it into a message" : "Could not copy here: use Download report")); return;
    case "report-download": if (window.BUGREPORT && PROBLEM) BUGREPORT.download(BUGREPORT.text(PROBLEM)); return;
    // the same room first (REJOIN: nothing to type); the connect window only when the room is gone
    case "online-reconnect": UI.menu = false; drawMenu(); if (!ONL.peer.retry()) window.onlineConnectDialog(ONL.peer, { only: ONL.role === "host" ? "host" : ONL.role === "watcher" ? "watch" : "join", title: "Reconnect" }); return;
    case "online-leave": UI.menu = false; drawMenu(); if (confirm(ONL.role === "watcher" ? "Stop watching this game?" : "Leave the online game? The other player waits.\n\nYou can come back to it: press Host / Join, or open BattleROM again on this device.")) { try { ONL.leaveGame(); } catch (e) { ONL.peer.close(); } toLab("index.html", "close"); } return;
    case "get-results": getResults(); return;
    case "watch-replay": watchReplay(); return;
    default: return;
  }
  redraw();
}
// WASD PANS THE MAP on a PC (the owner, 2026-11-29, P18 item 7): the keys held move the camera smoothly, W up the screen, S down, A left, D right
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
  if (S.req && S.req.fo) { const c = S.req.candidates, i = Math.max(0, c.indexOf(S.req.unit)); foSelect(c[(i + dir + c.length) % c.length]); return; }
  if (S.req && S.req.kind === "move_order") { const c = S.cands, i = Math.max(0, c.indexOf(S.sel)); selectMover(c[(i + dir + c.length) % c.length]); return; }
  const list = S.units.filter((u) => u.team === S.myTeam && !u.destroyed && !doneNow(u)); if (!list.length) return;
  const cur = UI.last && UI.last.kind === "unit" ? UI.last.id : (activeUnit() || {}).id, i = list.findIndex((u) => u.id === cur), n = list[(i + dir + list.length) % list.length];
  UI.last = { kind: "unit", id: n.id }; if (n.hex) MV.centreOn(n.hex);
}
// a tap on a chip (either strip), a placard or a unit on the map (H1, L2)
function chipTap(id) {
  const u = unit(id); if (!u) return;
  if (u.hex) MV.centreOn(u.hex);       // a tap on any unit chip centres the camera on it too (the owner, 2026-12-06: in all phases)
  if (S.fire && S.req.enemies.some((e) => e.id === id)) { UI.cyc = null; UI.pickHex = null; setTcur(id); return; }
  if (S.req && S.req.kind === "tag" && S.tag && tagPick(id)) return;
  if (S.req && S.req.kind === "physical" && physSetTarget(id)) { redraw(); return; }
  if (S.req && S.req.kind === "move_order" && S.cands.includes(id)) { UI.last = { kind: "unit", id }; selectMover(id); return; }
  if (S.req && S.req.fo && S.req.candidates.includes(id) && id !== S.req.unit) { foSelect(id); return; }   // fire order: a tap on a unit still to declare selects it, its plan starts empty
  UI.last = { kind: "unit", id };
  UI.view = id;                                                             // the Unit and Weapons pages follow the unit last tapped
  if (UI.insp && UI.insp.open && UI.insp.uid != null) UI.insp.uid = id;     // and so does an open inspector
  if (u.team !== S.myTeam && u.hex) MV.centreOn(u.hex);
  redraw();
}
function ctxAct(d) {
  if (d.do === "aimed") { UI.aimOpen = true; redraw(); return; }
  if (d.do === "tcaim") {   // one switch for every weapon the computer serves: the aimed shot at the target in view, default the centre torso
    const t = S.fire && unit(S.fire.tcur);
    if (!t || !aimable(t)) { toast("The target in view cannot be aimed at (no weapon can bear, or it fires indirectly)."); return; }
    S.aim = S.aim ? null : { loc: "Center Torso" }; setWeapons({}); return;
  }
  if (d.do === "aimloc") { S.aim = S.aim && S.aim.loc === d.loc ? null : { loc: d.loc }; setWeapons({}); return; }
  if (d.do === "charge" || d.do === "dfa") {
    const id = +d.u, kind = d.do, list = S.mv.attacks.filter((a) => a.target === id && a.kind === kind);
    if (S.attackSel && S.attackSel.kind === kind && S.attackSel.target === id) { S.attackSel = null; S.attackTarget = null; S.path = null; S.rolls = null; redraw(); return; }
    S.attackTarget = id; S.dest = null;
    const best = list.reduce((x, y) => (y.mp < x.mp ? y : x), list[0]); chooseAttack(best);
    toast(`${kind === "charge" ? "Charge" : "Death from above"} on ${unit(id).name}: to hit ${best.tn}+, ${best.damage} damage, you take ${best.self_damage}. The black hexes are the other places to stop. Hold Commit.`);
  }
}
function optAct(d) {
  const k = d.k;
  if (k === "jump") { S.jumpPref[S.mv.unit] = !jumpOn(); clearPlan(); moveIntro(); return; }
  if (k === "back") { S.backOn = !S.backOn; if (S.backOn) { S.facingHand = false; toast("Back up: tap the hex to back into"); } refreshBack(); return; }
  if (k === "mode") { S.mode = d.m; const os = destOpts().filter((x) => x.mode === S.mode); if (!os.some((x) => x.facing === S.facing)) S.facing = os[0].facing; loadPath(); return; }
  if (k === "drop") { S.drop = !S.drop; return; }
  if (k === "careful") { send({ stand: true, careful: true }); return; }
  if (k === "eject") { showCard(`<b>Eject?</b><div class="msg">This cannot be undone.</div><div class="row"><button class="go" data-act="eject-go">Eject</button><button data-act="card-close">Stay in the cockpit</button></div>`); return; }
  if (k === "lim") { const u = activeUnit(); UI.lim[u.id] = Math.max(0, heatLimit(u) + +d.d); if (u.team === S.myTeam) setSwitch({ tolerance: UI.lim[u.id] }, u.id); return; }   // the engine asks at the End Phase only above it
  if (k === "tgtunit") { UI.insp.open = 0; chipTap(+d.u); return; }
  if (k === "tgthex") { UI.insp.open = 0; if (S.fire) setTcur("hex:" + d.l); else toast("A hex is targeted in the fire phase: pick it there"); chrome(); return; }
  if (k === "moveto") { UI.insp.open = 0; pickDest(d.l); return; }
}
function planWarning() { const k = phaseKey(); if (k === "fire") return `the plan ends the turn at heat ${fireHeatParts().end}, above the limit ${heatLimit(activeUnit())}`; if (S.attackSel) return "a charge or death from above cannot be taken back"; const o = S.dest ? optNow() : null; return [standing() && S.standOn ? `standing needs ${S.req.tn}+` : "", ...(o ? hazardList(o) : []), ...(o && (o.boost || 0) > 0 ? ["needs MASC / supercharger"] : [])].filter(Boolean).join("; "); }
// the page's own warnings, with the heat hazards added: the Commit warning in the Weapon Attack phase, the move's hazard list
function warnText() { const t = planWarning(); if (phaseKey() !== "fire") return t; const a = activeUnit(), h = fireHeatParts().end, z = a ? tabHazards(a, h) : []; return z.length ? `heat ${h} at the end of the turn: ${z.join("; ")}` : t; }
async function commitNow() {
  const r = S.req; if (!r) return; const k = phaseKey();
  if (r.kind === "device") { const d = S.dev; send({ chaff: d.chaff == null ? null : d.chaff, mines: [...d.mines].map(([id, hex]) => ({ id, hex })), detonate: [...d.det] }); return; }
  // an armed booby trap asks first, with a big red button (the box the MASC question uses; the owner, 2026-12-10)
  if (S.booby && boobyReq() && !S.boobyOk && (k === "fire" || k === "phys")) { boobyConfirm(); return; }
  // fire that ends the turn in a heat roll asks first (the owner, 2026-12-12); after the booby trap's question, so a yes there is kept for this one
  if (k === "fire" && !S.heatOk) { const hr = fireHeatRisk(); if (hr) { heatConfirm(hr); return; } }
  S.boobyOk = false; S.heatOk = false;
  if (r.kind === "tag") { const c = tagCand(), f = tagFree(), st = tagStanceAnswer(); send(f ? { hex: f.hex, ...st } : c && tagTn(c) != null ? { target: c.id, aim: S.tag.aim, ...st } : { target: null }); return; }
  if (r.kind === "deploy") { if (S.dp && S.dp.hex) send({ hex: S.dp.hex, facing: S.dp.facing }); return; }
  if (k === "end") { send({}); return; }
  if (k === "fire") { if (S.fire) { if (S.fire.assign.size) fireGo(); else send({ target: null, ...boobyJ() }); return; } if (S.decl) { if (S.decl.sel.size) send({ weapons: [...S.decl.sel], charge: [...S.decl.charge], aim: { ...S.decl.aim }, ...(UI.flip ? { flip: true } : UI.twist != null ? { twist: UI.twist } : {}), ...boobyJ() }); else send({ weapons: [], ...boobyJ() }); } return; }
  if (k === "phys") { UI.done.add(r.unit); physCommit(); return; }
  if (r.kind === "move_order" && (!S.mv || (S.pstand && !S.dest && !S.attackSel))) { send({ unit: S.sel }); return; }   // nothing planned (a prone unit with no plan): choose it, and its own questions follow
  if (!moving() && !standing()) return;
  if (standing() && !S.standOn) { send(S.prone && S.prone.facing ? { stand: false, facing: S.prone.facing } : { stand: false }); return; }
  if (S.attackSel) { const bp = boostPlan(S.attackSel); if (bp) { confirmMove(chargeAns(), [], bp); return; } commitMove(chargeAns()); return; }
  if (!S.dest) { commitMove({ stay: true }); return; }
  if (isCareful()) { const c = carefulNow(); commitMove({ hex: c.hex, facing: c.facing, mode: c.mode, careful: true }); return; }
  const m = await moveLuck(); if (!m) return;
  if ((m.luck.length || m.boost) && !S.cfmGo) { confirmMove(m.ans, m.luck, m.boost); return; }
  S.cfmGo = false; commitMove(m.ans);
}
// The planned move as an answer, with what leaves it to luck (the piloting rolls and hazards) and the MASC / supercharger it needs. Null when
// the plan changed while the route was being asked for.
// the answer for a charge: its target and stop, and the waypoints drawn to it (none: the shortest path)
const chargeAns = () => ({ attack: S.attackSel, ...(S.way.length ? { waypoints: S.way.slice(), backs: S.backs.slice() } : {}) });
async function moveLuck() {
  const o = S.attackSel ? S.attackSel : S.dest ? optNow() : null;
  const ans = S.attackSel ? chargeAns() : { hex: S.dest, facing: S.facing, mode: S.mode, ...(S.way.length ? { waypoints: S.way.slice(), backs: S.backs.slice(), back_reach: S.backOn } : {}), ...(S.entryHow === "smash" && intoBuilding() ? { smash: true } : {}) };
  let rolls = S.rolls || [];
  if (!S.attackSel && S.way.length) { const seq = S.seq, w = await query({ q: "way", unit: S.mv.unit, waypoints: S.way, backs: S.backs, back_reach: S.backOn, rolls: true, facing: S.facing, mode: S.mode, ...runQ() }); if (seq !== S.seq || !S.req) return null; rolls = w.rolls || []; }
  return { ans, luck: S.attackSel ? [] : luckLines(rolls), boost: boostPlan(o) };
}
// MASC / SUPERCHARGER (the owner, 2026-12-02): the systems are chosen with the destination. A move that needs one of two working systems lists both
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
// THE CONFIRMATION before a plan that leans on luck (the owner, 2026-11-27): the standing roll of a prone 'Mech and every hazard on the route, with the
// numbers; Go runs the plan, and a failed roll asks again from where the 'Mech ends up (the engine's own re-ask), Back keeps planning
function luckLines(rolls) {
  const out = [], o = S.dest ? optNow() : null, standTn = standing() ? (S.standOn ? S.req.tn : null) : S.pstand && S.order ? S.pstand.tn : null;
  if (standTn != null) out.push(`Standing up first: a Piloting roll of <b>${standTn}+</b> (2D6). If it fails the 'Mech falls and you plan again from there.`);
  // every piloting roll on the route with its number (the engine's own: skill, damage, gyro and the terrain's modifier)
  for (const r of rolls || []) {
    if (r.cause === "forced entry" && S.entryHow === "smash") { out.push(`Forced entry at ${esc(gnd(r.hex))}: it fails on purpose.`); continue; }
    out.push(`Piloting roll <b>${r.tn}+</b> (2D6): ${esc(r.cause)} at ${esc(hexText(r.hex))}. ${r.cause === "forced entry" ? "A failed roll is a Destroy Check for the building." : r.cause === "sideslip" ? "A failed roll slips on the way it was heading." : r.cause === "tight turn" ? "A failed roll is a fishtail." : "A failed roll is a fall."}`);
  }
  if (o) for (const h of hazardList(o, !!(rolls && rolls.length))) out.push(esc(h));
  return out;
}
function boobyConfirm() {
  const b = boobyReq(), u = activeUnit();
  ask(`<div class="cfm"><h3>&#9888; Set off the booby trap?</h3><div class="msg">${esc(u ? u.name : "This 'Mech")}: blast <b>${b.rating}</b>. This cannot be undone.</div><div class="row"><button class="boom" data-act="booby-cfm" data-v="1">DETONATE</button><button data-act="booby-cfm" data-v="0">Back</button></div></div>`);
  layoutPanels();
}
// the heat roll question: the heat the plan ends the turn at and each roll with its number; Fire goes ahead, Back to planning keeps the plan
function heatConfirm(hr) {
  const cap = (t) => t.charAt(0).toUpperCase() + t.slice(1);
  ask(`<div class="cfm"><h3>&#9888; Heat ${hr.h} at the end of the turn</h3><ul>${hr.z.map((t) => `<li>${esc(cap(t))}</li>`).join("")}</ul><div class="row"><button data-act="heat-cfm" data-v="1">Fire</button><button data-act="heat-cfm" data-v="0">Back to planning</button></div></div>`);
  layoutPanels();
}
function confirmMove(ans, luck, bp) {
  S.cfm = ans; S.cfmBoost = bp || null;
  const fail = bp ? `<div class="msg">If a roll fails, you choose the move again.</div>` : "";
  ask(`<div class="cfm"><h3>${bp ? "Boost and run this move?" : "Run this move?"}</h3>${boostHtml(bp)}${fail}${luck.length ? `<ul>${luck.map((l) => `<li>${l}</li>`).join("")}</ul>` : ""}<div class="row"><button data-act="cfm" data-v="1">Go</button><button data-act="cfm" data-v="0">Back to planning</button></div></div>`);
  layoutPanels();
}
function clearPlan() { S.way = []; S.wrIdx = null; S.backOn = false; S.backs = []; S.dest = null; S.mode = null; S.path = null; S.rolls = null; S.attackSel = null; S.attackTarget = null; S.attackConfirm = false; S.reachIdx = null; S.entryHow = null; }
function clearAll() {
  const k = phaseKey();
  if (k === "fire") { if (S.fire) { S.fire.assign.clear(); S.fire.order = []; S.fire.lastPrimary = null; } if (S.decl) S.decl.sel.clear(); UI.aord = []; afterAssign(); return; }
  if (k === "phys") { if (S.phys) S.phys.on.clear(); redraw(); return; }
  if (S.req && S.req.kind === "deploy" && S.dp) { S.dp.hex = null; redraw(); return; }
  clearPlan(); S.drop = false; if (standing()) { S.standOn = false; if (S.prone) S.prone.facing = null; standAuto(); } else if (S.mv) S.jumpPref[S.mv.unit] = false;
  moveIntro(); redraw();
}
// weapons: on / off at the target in view (I3, I5): a weapon aimed elsewhere comes to this target
function toggleWeapon(w) {
  const D = S.decl, F = S.fire; D.focus = w.id;
  const st = weaponState(w);
  if (st === "on" || (F && F.assign.get(w.id) === F.tcur)) { sndPlay("toggle_off"); unassign(w); afterAssign(); return; }   // a planned weapon greyed by the stance comes off the plan
  // greyed (no shot, jammed, or set to charge by hand this turn): nothing happens and no reason is given (the owner, 2026-12-12)
  if (!w.in_range || w.tn == null || w.jammed || weaponState(w) === "out") { redraw(); return; }
  sndPlay("toggle_on"); D.sel.add(w.id); if (F) F.assign.set(w.id, F.tcur);
  UI.aord = UI.aord.filter((x) => x !== w.id); UI.aord.push(w.id);
  afterAssign();
  const t = unit(F ? F.tcur : D.req.target); if (t && t.hex) MV.centreOn(t.hex);
}
function unassign(w) { const D = S.decl, F = S.fire; D.sel.delete(w.id); if (F) F.assign.delete(w.id); UI.aord = UI.aord.filter((x) => x !== w.id); }
function afterAssign() { if (S.fire) syncAssign(); redraw(); }
