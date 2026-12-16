"use strict";
// BATTLEROM play page, part 2 of 6: geometry, the map, units on the map. The parts: see the top of play.js.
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
      // a long press on an enemy's to-hit box opens the inspector at the number's math (Daniel, 2026-12-12), on that enemy as the target
      const pill = e.target.closest("[data-tn-pill]");
      if (pill && S.fire) { timer = setTimeout(() => { timer = null; moved = true; const pid = +pill.dataset.tnPill; UI.tnFriend = S.fire.friends && S.fire.friends.has(pid) && !S.fire.pvt.has(pid) ? pid : null; if (UI.tnFriend == null && pid !== S.fire.tcur) setTcur(pid); openInsp("To-hit", null, null, "a long press on a to-hit number"); }, LONG_MS); return; }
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
    if (e.target.closest("[data-reach],[data-arrow],[data-arrow-now],[data-deploy],[data-tn-pill],[data-atk],[data-mine],[data-stop],[data-aimhex]")) return;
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
  if (u.hex) MV.centreOn(u.hex);       // a tap on any unit, in any phase, centres the camera on it (Daniel, 2026-12-06)
  if (S.req && S.req.kind === "tag" && S.tag && u.hex && tagTap(u.hex)) return;
  if (S.req && S.req.kind === "device" && u.hex && devTap(u.hex)) return;
  if (S.fire && S.req.enemies.some((e) => e.id === id)) { hexTap(u.hex); return; }
  if (S.req && S.req.kind === "physical") { if (!physSetTarget(id)) UI.last = { kind: "unit", id }; redraw(); return; }
  if (moving() || standing()) { onUnitTap(id); return; }
  UI.last = { kind: "unit", id }; if (u.hex) MV.centreOn(u.hex); redraw();   // anything selected becomes the centre (P18 camera item)
}
// a tap on a hex. THE TAP CYCLE (Daniel, 2026-11-26; Section 14, H2, H3): in the attack phases, taps on one hex step through its enemy units,
// then a building, then the ground; an empty hex needs two taps (the first only selects it, and the weapons step aside)
function hexTap(l) {
  if (S.decl && S.decl.aimFor) { setAim(l); return; }
  if (S.req && S.req.kind === "tag" && S.tag && tagTap(l)) return;
  if (S.req && S.req.kind === "device" && devTap(l)) return;
  if (S.fire) {
    const foes = S.units.filter((u) => u.hex === l && !u.destroyed && S.req.enemies.some((e) => e.id === u.id)).map((u) => u.id), again = UI.cyc && UI.cyc.l === l;
    if (!foes.length) {
      if (again && UI.pickHex === l) { UI.cyc = null; setTcur("hex:" + l); }
      else { UI.cyc = { l, i: -1 }; UI.pickHex = l; UI.last = { kind: "hex", l }; toast("Tap again to target this hex"); }
      redraw(); return;
    }
    // the units in the hex one after the other, then THE HEX ITSELF (Daniel, 2026-12-06: with a 'Mech standing in the hex, a second tap did not reach the
    // hex, so an Arrow IV could not be aimed at it): the last step of the cycle is the ground, and the next tap starts over at the first unit
    const n = foes.length + 1, i = again ? (UI.cyc.i + 1) % n : 0; UI.cyc = { l, i }; UI.pickHex = null;
    if (i === foes.length) { toast(`Target the hex ${l} itself: tap again for ${foes.length > 1 ? "the first unit" : "the unit"}`); setTcur("hex:" + l); return; }
    toast(foes.length > 1 ? `Target ${i + 1} of ${foes.length} in ${l} (then the hex): tap again for the next` : `Tap again to target the hex ${l} itself`);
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
// the still radio wave between two screen points (Daniel, 2026-12-10: "keep the wave form, but have it be static"); also the remote sensors' link
function netWave(x1, y1, x2, y2, kind, k) {
  const len = Math.hypot(x2 - x1, y2 - y1) || 1, ux = (x2 - x1) / len, uy = (y2 - y1) / len, nx = -uy, ny = ux;
  const wl = (kind === "nova" ? 15 : 26) * k, amp = (kind === "c3i" ? 4 : kind === "nova" ? 4.5 : 5.5) * k, n = Math.max(12, Math.floor(len / (3 * k))); let d = "";
  for (let i = 0; i <= n; i++) {
    const s = i / n * len, env = Math.min(1, Math.min(s, len - s) / (16 * k)), w = Math.sin(s / wl * Math.PI * 2) * amp * env * (0.75 + 0.25 * Math.sin(s * 0.05 / k));
    d += (i ? "L" : "M") + (x1 + ux * s + nx * w).toFixed(1) + " " + (y1 + uy * s + ny * w).toFixed(1);
  }
  return d;
}
// REMOTE C3 SENSORS (TO:AUE p.111; Daniel, 2026-12-10: "Need a symbol and to show its network connection"): a small antenna-on-a-diamond mark in the hex, in the
// team's colour (faint until it switches on), and the same wave to its Master. The engine's `effects.sensors` lists [hex, master unit, working, team].
function drawSensors(layer, sel, k) {
  for (const [hex, mi, on, team] of (S.effects && S.effects.sensors) || []) {
    if (S.myTeam != null && team !== S.myTeam) continue;
    const m = S.units.find((u) => u.id === mi); if (!hex || at(hex, 0)[0] < -9000) continue;
    const [x1, y1] = at(hex, 0), col = m ? teamColour(m) : "#9fe", alpha = (O.fx ? fxO((sel.has(mi) ? 0.83 : 0.4) * (on ? 1 : 0.45)) : (on ? 1 : 0.35)), r = 7 * k;
    const g = el("g", { "pointer-events": "none", "data-sensor": hex }, layer);
    if (m && m.hex && at(m.hex, 0)[0] > -9000) {
      const [x2, y2] = at(m.hex, 0), d = netWave(x1, y1, x2, y2, "c3", k);
      el("path", { d, fill: "none", stroke: "rgba(12,4,30,.9)", "stroke-width": 3.6 * k, "stroke-opacity": Math.min(1, alpha * 0.9), "stroke-linejoin": "round" }, g);
      el("path", { d, fill: "none", stroke: col, "stroke-width": 1.8 * k, "stroke-opacity": alpha, "stroke-linejoin": "round" }, g);
    }
    el("polygon", { points: `${x1},${y1 - r} ${x1 + r},${y1} ${x1},${y1 + r} ${x1 - r},${y1}`, fill: "rgba(12,4,30,.85)", stroke: col, "stroke-width": 1.6 * k, "stroke-opacity": Math.max(.5, alpha) }, g);
    el("path", { d: `M${x1} ${y1 + r * 0.45}L${x1} ${y1 - r * 0.75}M${x1 - r * 0.45} ${y1 - r * 0.3}Q${x1} ${y1 - r * 0.95} ${x1 + r * 0.45} ${y1 - r * 0.3}`, fill: "none", stroke: col, "stroke-width": 1.4 * k, "stroke-opacity": Math.max(.6, alpha), "stroke-linecap": "round" }, g);
  }
}
// NARC / iNARC PODS (Daniel, 2026-12-12): the flag each kind shows by a unit carrying one, its colour and what it does
const POD_FLAG = {
  homing: ["NARC", "#6fd3ff", "Narc homing pod: Narc-equipped missiles home on it"],
  ecm: ["ECM POD", "#b48cff", "iNarc ECM pod: the unit counts as inside a hostile ECM field"],
  haywire: ["HAYWIRE", "#ff9a5c", "iNarc haywire pod: +1 to the unit's ranged attacks, and it cannot spot"],
  nemesis: ["NEMESIS", "#ff5ec4", "iNarc Nemesis pod: draws its enemies' Narc, Artemis IV and semi-guided missiles, and Arrow IV homing rounds"],
};
// the unit's pods, one a kind (a working one wins): [kind, working, fired by]
function podsOf(u) {
  const by = new Map();
  for (const [kind, on, owner] of u.pods || []) { if (!POD_FLAG[kind]) continue; const o = by.get(kind); if (!o || (on && !o[1])) by.set(kind, [kind, on, owner]); }
  return [...by.values()];
}
// NEMESIS PODS LYING IN HEXES (Daniel, 2026-12-12: "Nemesis pods that are fired at a hex still attract fire", a forum ruling; engine electronics.rs `HexPod`):
// a small pod mark in a corner of the hex, in the colour of the team that fired it, faint until it works. The engine's `effects.pods` lists
// [hex, the side that fired it, working, team]. Everyone sees them (a pod on the ground is no secret).
function drawHexPods(layer) {
  const k = MV.is3d() ? 1 : MV.k();
  for (const [hex, owner, on, team] of (S.effects && S.effects.pods) || []) {
    if (!hex || at(hex, 0)[0] < -9000) continue;
    const m = S.units.find((u) => u.name === owner) || S.units.find((u) => u.team === team), col = m ? teamColour(m) : POD_FLAG.nemesis[1];
    const [x, y] = P(hex, -0.5, 0.42), r = 6 * k, op = on ? 1 : 0.5;
    const g = el("g", { "pointer-events": "none", "data-hex-pod": hex, opacity: op }, layer);
    el("rect", { x: x - r, y: y - r * 0.62, width: 2 * r, height: 1.24 * r, rx: r * 0.62, fill: "rgba(12,4,30,.85)", stroke: POD_FLAG.nemesis[1], "stroke-width": 1.6 * k }, g);
    el("circle", { cx: x, cy: y, r: r * 0.36, fill: col }, g);
    const t = el("title", {}, g); t.textContent = `Nemesis pod in hex ${hex} (fired by ${owner})${on ? "" : ", works from the next phase"}: draws the enemy's Narc, Artemis IV and semi-guided missiles on a line through it, and Arrow IV homing rounds aimed next to it`;
  }
}
// C3 / C3i / Nova NETWORK LINES (Daniel, 2026-12-09: "lines showing the network between units on the map", MegaMek's way): a line from each unit to the units it
// is linked to (a unit's `c3_to`, c3.rs `map_links`), in the team's colour with a dark edge; a Master-Slave link is solid, a C3i link dashed long, a Nova link
// dotted. A link that is not working now (an end shut down, off the board or cut off by stealth) is faint. A person sees their own team's networks only.
function drawNetLines(layer) {
  const sel = typeof fxSelected === "function" ? fxSelected() : new Set(), k = MV.is3d() ? 1 : MV.k();
  for (const a of S.units) {
    if (!a.c3_to || !a.c3_to.length || !a.hex || (S.myTeam != null && a.team !== S.myTeam)) continue;
    for (const [oi, kind, on] of a.c3_to) {
      const b = S.units.find((u) => u.id === oi); if (!b || !b.hex) continue;
      if (at(a.hex, 0)[0] < -9000 || at(b.hex, 0)[0] < -9000) continue;
      const [x1, y1] = at(a.hex, 0), [x2, y2] = at(b.hex, 0), d = netWave(x1, y1, x2, y2, kind, k);
      const hi = sel.has(a.id) || sel.has(oi), alpha = (O.fx ? fxO((hi ? 0.83 : 0.33) * (on ? 1 : 0.45)) : (on ? 1 : 0.3)), dash = "";   // never dashed: a dashed wave falls apart into bits (Daniel, 2026-12-10); the kinds differ by their wave instead
      const g = el("g", { "pointer-events": "none", "data-net": `${a.id}-${oi}` }, layer);
      el("path", { d, fill: "none", stroke: "rgba(12,4,30,.9)", "stroke-width": 3.6 * k, "stroke-opacity": Math.min(1, alpha * 0.9), "stroke-linejoin": "round", "stroke-dasharray": dash }, g);
      el("path", { d, fill: "none", stroke: teamColour(a), "stroke-width": 1.8 * k, "stroke-opacity": alpha, "stroke-linejoin": "round", "stroke-dasharray": dash }, g);
    }
  }
  drawSensors(layer, sel, k);
}
function drawAttackLines(layer) {
  if (!O.atk) return;
  S.atkList = attacksOfLatestTurn();
  const byName = (n) => S.units.find((u) => u.name === n), uh = 0;   // on the ground, and fixed-pixel strokes: see drawShotLine (Daniel, 2026-12-06)
  S.atkList.forEach((a, i) => {
    const A = byName(a.a), T = byName(a.t); if (!A || !T || !A.hex || !T.hex) return;
    if (at(A.hex, uh)[0] < -9000 || at(T.hex, uh)[0] < -9000) return;   // an end behind the camera has no place on the screen
    const s = (sc(A.hex) + sc(T.hex)) / 2, [x1, y1] = at(A.hex, uh), [x2, y2] = at(T.hex, uh), len = Math.hypot(x2 - x1, y2 - y1) || 1, nx = -(y2 - y1) / len * 4 * s, ny = (x2 - x1) / len * 4 * s;
    const sel = new Set([(activeUnit() || {}).id, UI.last && UI.last.kind === "unit" ? UI.last.id : -1]), hi = sel.has(A.id) || sel.has(T.id);
    const col = teamColour(A), g = el("g", { "data-atk": i, style: "cursor:pointer", opacity: hi ? "1" : ".35" }, layer);
    const p = [x1 + nx, y1 + ny, x2 + nx - (x2 - x1) / len * R * s * 0.55, y2 + ny - (y2 - y1) / len * R * s * 0.55];
    el("line", { x1: p[0], y1: p[1], x2: p[2], y2: p[3], stroke: "transparent", "stroke-width": 14 }, g);
    el("line", { x1: p[0], y1: p[1], x2: p[2], y2: p[3], stroke: "#000", "stroke-width": 5.5, "stroke-opacity": ".55", "pointer-events": "none" }, g);
    el("line", { x1: p[0], y1: p[1], x2: p[2], y2: p[3], stroke: col, "stroke-width": 3.2, "stroke-dasharray": a.kind === "weapons" ? "" : "2 3", "pointer-events": "none" }, g);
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
// the plain stand-in figure. A torso twist turns the picture with the torso (torsoFacing; the base's arrow stays with the legs). The two script files are loaded the first time the flat map is drawn, and the map is drawn again when they are in.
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
    if (pic) { const w = R * 1.6, h = w * 72 / 84; el("image", { href: pic, x: x - w / 2, y: y - h / 2, width: w, height: h, transform: `rotate(${SPRITE_FACE[torsoFacing(u)] || 0} ${x} ${y})`, "pointer-events": "none" }, g); }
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
    // ARMS FLIPPED: a small amber arrow to the REAR on the base (the way the arm weapons point now), beside the FLIP flag
    if (u.flip) { const F = ["N", "NE", "SE", "S", "SW", "NW"], rf = F[(F.indexOf(u.facing) + 3) % 6]; tri(DIR[rf] || DIR.S, 0.62, 0.36, 5, "#ffb000", 1); const tt = el("title", {}, g); tt.textContent = "arms flipped: arm weapons face the rear"; }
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
    // the unit last selected stays solid in every phase, even one that has moved or while the weapons are up (Daniel, 2026-12-12: "The placard for the last thing you selected should stop being transparent")
    const lastSel = !!(UI.last && UI.last.kind === "unit" && UI.last.id === u.id);
    const gp = el("g", { opacity: lastSel ? 1 : pop }, g);
    if (far) el("line", { x1: x, y1: y, x2: px + W / 2, y2: py + (spot[1] < 0 ? H : 0), stroke: col, "stroke-width": 1.4 * k, "pointer-events": "none" }, gp);
    const cardH = small ? 17 * k : H;
    el("rect", { x: px, y: py, width: W, height: cardH, rx: 3 * k, fill: "#0c0f13", "fill-opacity": ".88", stroke: col, "stroke-width": 1.6 * k }, gp);
    const t = el("text", { x: px + 5 * k, y: py + 13 * k, "font-size": 11 * k, "font-weight": 700, fill: "#fff", "pointer-events": "none" }, gp); t.textContent = short(u) + (u.name ? " " + u.name.replace(/^\D*/, "") : "");
    if (S.fire && S.req && S.req.kind === "target" && (S.req.enemies.some((e) => e.id === u.id) || (S.fire.friends && S.fire.friends.has(u.id)))) drawTnPill(layer, u, px + W + 2 * k, py, k, cardH);
    // a unit that has moved shows its TMM where an enemy's to-hit number goes, until the fire phase begins (Daniel, 2026-11-27)
    // its outline and number wear the colour of the movement mode used this turn, the move arrows' own (modeCol, colour-blind palette included; P24, Daniel 2026-12-07)
    if (movedMark(u) && u.tmm != null) { const bw = 36 * k, bh = 15 * k, tg = el("g", { "pointer-events": "none" }, layer), mc = modeCol(u.move_mode);
      el("rect", { x: px + W + 3 * k, y: py, width: bw, height: bh, rx: 3 * k, fill: "#0c0f13", "fill-opacity": ".88", stroke: mc === "#99a" ? "#8fb2d4" : mc, "stroke-width": 1.6 * k }, tg);
      const tx = el("text", { x: px + W + 3 * k + bw / 2, y: py + 11 * k, "text-anchor": "middle", "font-size": 9.5 * k, "font-weight": 700, fill: mc === "#99a" ? "#cfe3f6" : mc }, tg); tx.textContent = "TMM " + (u.tmm > 0 ? "+" : "") + u.tmm; }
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
    // STATE FLAGS by the unit, stacked (Daniel, 2026-12-12: "Do we have state flags on the placards (like a prone flag. Or a flipped flag.)"):
    // PRONE, OFF (shut down) and FLIP (arms reversed, Core p.62: arm weapons fire into the rear arc until the End Phase). A torso twist has its arrow.
    // FLIP also while the person has the arms flipped for the shot being planned (Daniel, 2026-12-12: "the flipped Flag showing up on the placard when you
    // push the arrow pointed to the rear"), before the engine has the declaration
    const flags = [[u.prone, "PRONE", "#ffd400"], [u.shutdown, "OFF", "#e07468"], [u.flip || plannedFlip(u), "FLIP", "#ffb000"]].filter((x) => x[0]);
    // NARC / iNARC PODS stuck to the unit (Daniel, 2026-12-12: "Might need an icon for something with a narc pod attached to it"): one flag a kind, in the
    // pod's colour, faint until the pod works (the phase after it hit, p.193); the flag's tip names the kind and who fired it
    for (const [kind, on, owner] of podsOf(u)) flags.push([true, POD_FLAG[kind][0], POD_FLAG[kind][1], on ? 1 : 0.5, `${POD_FLAG[kind][2]} (fired by ${owner})${on ? "" : ": works from the next phase"}`]);
    flags.forEach(([, txt, fc, op, tip], i) => { const p = el("text", { x: x + 16 * s, y: y - (18 - 10 * i) * s, "font-size": 8 * s, fill: fc, "fill-opacity": op == null ? 1 : op, "font-weight": 700, stroke: "#000", "stroke-width": 2 * s, "paint-order": "stroke", "data-flag": txt }, g); p.textContent = txt; if (tip) { const t = el("title", {}, p); t.textContent = tip; } });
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
