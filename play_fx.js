"use strict";
// FIELD EFFECTS on the map (the owner, 2026-12-10, after a long mockup session: "Visual effect + border is our language"):
//   ECM            a blue WALL standing on the field's outer edge (solid at the ground, fading to nothing 3 levels up, shimmering), a ground line
//                  with a dark edge, and "jamming" dashes inside the field: short horizontal dashes that stay horizontal ON THE SCREEN whatever the
//                  camera does, jumping through a loop of 8 fixed patterns 5 times a second (no random numbers in play: the patterns are fixed).
//   Active probe   violet rings that spread slowly from the unit out to its edge (hex-shaped, like the field), a glow strongest at the unit and
//                  fading to nothing by 95% of the radius, a soft reverse-fade rim along the edge, a thin border and a wall like the ECM's.
// They are quiet background information: they rest at 22% and come up to full strength only while their unit is the one being looked at. The
// exception: where hostile ECM cuts a network link, the ECM wall brightens at that spot. The ECM's dashes rest at 25% of the border's resting
// strength; the probe's rim rests at about a fifth of its centre. Network links (play_map.js drawNetLines) keep the same rule (rest 1/3).
// The engine sends each unit's `ecm_r` and `probe_r` (hexes; 0 = none). Everything is drawn into the SVG layer with the page's own projection
// (`P`, `at`), so the same code serves the flat map and the 3D tabletop (the wall only stands up in 3D). Names here start with `fx` / `FX`.
const FX = { rest: 0.22, dash: [], timer: 0, perim: new Map(), board: null, labels: [] };
const fxNear = (hex) => R * sc(hex) > 110;   // zoomed right in: the animated parts are left still (they are enormous on screen and made the view choppy)
const FX_ECM = "#5fb6ff", FX_PRB = "#b48cff";   // violet (the owner, 2026-12-10): the probe's old yellow merged with the run hexes
(() => {
  const css = document.createElement("style");
  css.textContent = ".fx-shim{animation:fx-shim 3.6s ease-in-out infinite}@keyframes fx-shim{0%,100%{opacity:.62}50%{opacity:1}}.fx-hot{animation:fx-hot .7s ease-in-out infinite}@keyframes fx-hot{0%,100%{opacity:.6}50%{opacity:1}}";
  document.head.appendChild(css);
})();
// the brightness the player chose in the options (percent); every opacity below goes through fxO
const fxB = () => (+O.fxb || 100) / 100, fxO = (x) => Math.min(1, x * fxB());
const fxH = (a, b) => { const x = Math.sin(a * 127.1 + b * 311.7) * 43758.5453; return x - Math.floor(x); };
// the ids of the units being looked at: the one acting, the one selected, the one last tapped
function fxSelected() {
  const a = typeof activeUnit === "function" ? activeUnit() : null;
  return new Set([S.sel, a && a.id, typeof UI !== "undefined" && UI.last && UI.last.kind === "unit" ? UI.last.id : null].filter((x) => x != null));
}
// the cells within r of a hex and the edges of that set that face outside it (an edge is [hex label, side 0..5]; side i is the one polygon corners i and i+1 bound)
function fxPerim(hex, r) {
  if (FX.board !== S.board) { FX.board = S.board; FX.perim.clear(); FX.labels = Object.keys(S.board.hexes); }
  const key = hex + ":" + r; let v = FX.perim.get(key); if (v) return v;
  const set = new Set(FX.labels.filter((l) => dist(l, hex) <= r)), edges = [];
  for (const l of set) { const nb = neighbours(l); for (let i = 0; i < 6; i++) if (!set.has(nb[i])) edges.push([l, i]); }
  v = { set, edges }; FX.perim.set(key, v); return v;
}
const fxCorner = (l, i, up, f = 1) => P(l, f * Math.cos(Math.PI / 3 * i), f * Math.sin(Math.PI / 3 * i), up);
const fxOff = (p) => p[0] < -9000;
// a closed polygon path from points, or "" when one of them is behind the camera
function fxPoly(pts) { if (pts.some(fxOff)) return ""; return "M" + pts.map((p) => p[0].toFixed(1) + " " + p[1].toFixed(1)).join("L") + "Z"; }
const fxEdgeLine = (edges, up) => edges.map(([l, i]) => { const a = fxCorner(l, i, up), b = fxCorner(l, i + 1, up); return fxOff(a) || fxOff(b) ? "" : `M${a[0].toFixed(1)} ${a[1].toFixed(1)}L${b[0].toFixed(1)} ${b[1].toFixed(1)}`; }).join("");
// a band of wall on every edge, from height y0 to y1 (world units)
const fxWallBand = (edges, y0, y1) => edges.map(([l, i]) => fxPoly([fxCorner(l, i, y0), fxCorner(l, i + 1, y0), fxCorner(l, i + 1, y1), fxCorner(l, i, y1)])).join("");
// a strip along the edge, from f0 to f1 of the way to the middle of the edge's own cell (the soft rim of the probe)
const fxRimBand = (edges, f0, f1) => edges.map(([l, i]) => fxPoly([fxCorner(l, i, 0, 1 - f0), fxCorner(l, i + 1, 0, 1 - f0), fxCorner(l, i + 1, 0, 1 - f1), fxCorner(l, i, 0, 1 - f1)])).join("");
function fxPath(parent, d, attrs) { if (!d) return null; return el("path", Object.assign({ d, "pointer-events": "none" }, attrs), parent); }

// ---- the jamming dashes: horizontal on the screen, 8 fixed patterns in a loop. bb: the screen box of the field; k: layer units per screen pixel
function fxDashes(bb, k, f) {
  const row = 9 * k, rows = Math.ceil((bb.y1 - bb.y0) / row); let d = "";
  for (let r = 0; r < rows; r++) {
    if (fxH(r, f * 3.1) < 0.8) continue;
    const y = bb.y0 + r * row + row / 2, per = (60 + fxH(r, 5) * 90) * k, len = per * (0.15 + 0.15 * fxH(r, 9)), off = (fxH(r, f) * 4000 * k) % per;
    for (let x = bb.x0 - per + off; x < bb.x1; x += per) d += `M${x.toFixed(1)} ${y.toFixed(1)}h${len.toFixed(1)}`;
  }
  return d;
}
function fxTick() {
  const f = Math.floor(performance.now() / 200) % 8;
  for (const e of FX.dash) if (e.el.isConnected) e.el.setAttribute("d", fxDashes(e.bb, e.k, f));
}

// ---- where hostile ECM spoils something: a network link, or an Artemis / Narc attack (see below): [{ecm: the ECM unit's id, hex: the first hex of the field the link runs into}]
function fxCube(l) { const [c, r] = parse(l), x = c - 1, z = (r - 1) - (x - (x & 1)) / 2; return [x, -x - z, z]; }
function fxLabel(q) { const x = q[0], z = q[2], c = x + 1, r = z + (x - (x & 1)) / 2 + 1; return hexName(c, r); }
function fxLine(a, b) {
  const p = fxCube(a), q = fxCube(b), n = Math.max(1, dist(a, b)), out = [];
  for (let i = 0; i <= n; i++) {
    const t = i / n, f = [p[0] + (q[0] - p[0]) * t + 1e-6, p[1] + (q[1] - p[1]) * t + 1e-6, p[2] + (q[2] - p[2]) * t - 2e-6];
    let rx = Math.round(f[0]), ry = Math.round(f[1]), rz = Math.round(f[2]); const dx = Math.abs(rx - f[0]), dy = Math.abs(ry - f[1]), dz = Math.abs(rz - f[2]);
    if (dx > dy && dx > dz) rx = -ry - rz; else if (dy > dz) ry = -rx - rz; else rz = -rx - ry;
    out.push(fxLabel([rx, ry, rz]));
  }
  return out;
}
function fxHot() {
  const out = [], ecms = S.units.filter((u) => u.ecm_r > 0 && u.hex && !u.destroyed);
  if (!ecms.length) return out;
  for (const a of S.units) {
    if (!a.c3_to || !a.c3_to.length || !a.hex || (S.myTeam != null && a.team !== S.myTeam)) continue;
    for (const [oi] of a.c3_to) {
      const b = unit(oi); if (!b || !b.hex) continue;
      for (const e of ecms) {
        if (e.team === a.team) continue;
        const ia = dist(a.hex, e.hex) <= e.ecm_r, ib = dist(b.hex, e.hex) <= e.ecm_r; if (!ia && !ib) continue;
        const from = ia ? b.hex : a.hex, to = ia ? a.hex : b.hex, line = fxLine(from, to);   // walk from the end outside the field in
        out.push({ ecm: e.id, hex: line.find((l) => dist(l, e.hex) <= e.ecm_r) || to });
      }
    }
  }
  // an attack that ECM spoils (Core p.200: only when the attacker or the target STANDS in a hostile field; a line merely drawn through one does nothing):
  // Artemis IV / V are lost when either end is inside, a Narc pod's homing when the target is. The attacks of the latest turn, and the one being declared now.
  const pairs = [], byName = (n) => S.units.find((u) => u.name === n), r = S.req;
  if (typeof attacksOfLatestTurn === "function") for (const x of attacksOfLatestTurn()) { const A = byName(x.a), T = byName(x.t); if (A && T) pairs.push([A, T]); }
  if (r && (r.kind === "declaration" || r.kind === "target")) { const A = unit(r.unit), tk = r.kind === "target" && S.fire && S.fire.tcur != null ? S.fire.tcur : r.target, T = typeof tk === "number" ? unit(tk) : null; if (A && T) pairs.push([A, T]); }
  for (const [A, T] of pairs) {
    if (!A.hex || !T.hex || !(A.artemis || A.narc)) continue;
    for (const e of ecms) {
      if (e.team === A.team) continue;
      const ia = dist(A.hex, e.hex) <= e.ecm_r, it = dist(T.hex, e.hex) <= e.ecm_r;
      if (!(A.artemis && (ia || it)) && !(A.narc && it)) continue;
      const line = fxLine(ia ? T.hex : A.hex, ia ? A.hex : T.hex);   // from the end outside the field in; both inside: at the target
      out.push({ ecm: e.id, hex: (ia && it) ? T.hex : (line.find((l) => dist(l, e.hex) <= e.ecm_r) || T.hex) });
    }
  }
  return out;
}

// ---- ECM: dashes in the field, the ground line, the wall
function fxEcm(layer, u, sel, hot) {
  const str = sel.has(u.id) ? 1 : FX.rest, { set, edges } = fxPerim(u.hex, u.ecm_r), d3 = MV.is3d(), k = d3 ? 1 : MV.k(), H = 3 * R * 0.17 * t3get().relief / 100;
  const g = el("g", { "pointer-events": "none", "data-fx": "ecm" + u.id }, layer), mine = hot.filter((h) => h.ecm === u.id);
  const isHot = (l) => mine.some((h) => dist(l, h.hex) <= 1);
  const cool = edges.filter(([l]) => !isHot(l)), warm = edges.filter(([l]) => isHot(l));
  // jamming dashes, clipped to the field
  const cells = [...set].map((l) => { const p = HP(l, 1, 0); return p && !String(p).includes("-9999") ? "M" + p + "Z" : ""; }).join("");
  const xs = [], ys = []; for (const l of set) { const c = at(l, 0); if (!fxOff(c)) { xs.push(c[0]); ys.push(c[1]); } }
  if (xs.length && cells) {
    const pad = R * sc(u.hex) * 1.2, bb = { x0: Math.min(...xs) - pad, x1: Math.max(...xs) + pad, y0: Math.min(...ys) - pad, y1: Math.max(...ys) + pad }, id = "fxc" + u.id;
    // zoomed right in, the field is many screens wide: dashes are drawn only where the screen is (the owner, 2026-12-10: the view turned choppy up close;
    // the dashes were built over the whole field, tens of thousands of them, and rebuilt every 200 ms). In 3D a layer unit is a screen pixel.
    if (d3 && svg.clientWidth) { bb.x0 = Math.max(bb.x0, -30); bb.y0 = Math.max(bb.y0, -30); bb.x1 = Math.min(bb.x1, svg.clientWidth + 30); bb.y1 = Math.min(bb.y1, svg.clientHeight + 30); }
    const cp = el("clipPath", { id }, g); el("path", { d: cells }, cp);
    const dg = el("g", { "clip-path": `url(#${id})`, "pointer-events": "none" }, g), dash = fxPath(dg, fxDashes(bb, k, 0), { stroke: FX_ECM, "stroke-width": 1.8 * k, fill: "none", "stroke-opacity": fxO(sel.has(u.id) ? 0.9 : 0.9 * 0.25 * FX.rest)});
    if (dash) FX.dash.push({ el: dash, bb, k });
  }
  // the ground line, with a dark edge so it reads on pale ground too
  const ground = fxEdgeLine(edges, 0);
  fxPath(g, ground, { stroke: "#000", "stroke-width": 4.5 * k, fill: "none", "stroke-opacity": fxO(0.4 * str), "stroke-linecap": "round" });
  fxPath(g, ground, { stroke: FX_ECM, "stroke-width": 2 * k, fill: "none", "stroke-opacity": fxO(0.9 * str), "stroke-linecap": "round" });
  if (warm.length) fxPath(g, fxEdgeLine(warm, 0), { stroke: "#e8f6ff", "stroke-width": 3.4 * k, fill: "none", class: "fx-hot", "stroke-linecap": "round" });
  // the wall: four bands, each fainter than the one below (opacity ~ (1 - height)^1.7), shimmering slowly
  if (d3) {
    for (const [part, op, cls] of [[cool, str, "fx-shim"], [warm, 1, "fx-hot"]]) {
      if (!part.length) continue;
      const wg = el("g", { opacity: fxO(op), "pointer-events": "none" }, g);
      for (let b = 0; b < 4; b++) {
        const fade = Math.pow(1 - (b + 0.5) / 4, 1.7), p = fxPath(wg, fxWallBand(part, H * b / 4, H * (b + 1) / 4), { fill: FX_ECM, "fill-opacity": fxO(Math.min(1), 0.7 * fade), class: fxNear(u.hex) ? "" : cls });
        if (p) p.style.animationDelay = (-(u.id % 7) * 0.5 - b * 0.3) + "s";
      }
    }
  }
  // a glow where the link is cut
  for (const h of mine) { const c = at(h.hex, 0); if (fxOff(c)) continue; el("circle", { cx: c[0], cy: c[1], r: R * sc(h.hex) * 1.1, fill: "#bfe6ff", "fill-opacity": fxO(0.35), class: "fx-hot", "pointer-events": "none" }, g); }
}

// ---- Active probe: rings, centre glow, soft rim, border, wall
function fxProbe(layer, u, sel) {
  // the probe's own scale (the owner, 2026-12-10): its 100% setting looks like the old 75%, so every opacity below is three quarters of what the setting says
  const fxO = (x) => Math.min(1, x * fxB() * 0.75);
  const str = sel.has(u.id) ? 1 : FX.rest, isSel = str === 1, r = u.probe_r, { edges } = fxPerim(u.hex, r), d3 = MV.is3d(), k = d3 ? 1 : MV.k(), H = 3 * R * 0.17 * t3get().relief / 100;
  const c = at(u.hex, 0), ex = P(u.hex, 1, 0, 0), ey = P(u.hex, 0, 1, 0); if (fxOff(c) || fxOff(ex) || fxOff(ey)) return;
  const g = el("g", { "pointer-events": "none", "data-fx": "probe" + u.id }, layer);
  // the ground plane around the unit, in hex radii (one unit = the hex's radius)
  const mg = el("g", { transform: `matrix(${(ex[0] - c[0]).toFixed(3)} ${(ex[1] - c[1]).toFixed(3)} ${(ey[0] - c[0]).toFixed(3)} ${(ey[1] - c[1]).toFixed(3)} ${c[0].toFixed(1)} ${c[1].toFixed(1)})` }, g);
  const A = 2 * r + 1;   // the field's corners, in hex radii
  // the glow at the unit: strongest there, none by 95% of the radius (0.6 at the unit, curve ~ (1-d)^1.5)
  el("circle", { r: A * 0.95, fill: "url(#fx-pg)", opacity: str }, mg);
  // rings: three hexes spreading out, one every 3 seconds (a ring lasts 9); the start comes from the clock so a redraw doesn't restart them
  const hexPts = [0, 1, 2, 3, 4, 5].map((i) => `${(A * Math.cos(Math.PI / 3 * i)).toFixed(2)},${(A * Math.sin(Math.PI / 3 * i)).toFixed(2)}`).join(" "), now = performance.now() / 1000;
  for (let j = 0; j < (fxNear(u.hex) ? 0 : 3); j++) {
    const ring = el("polygon", { points: hexPts, fill: "none", stroke: FX_PRB, "stroke-width": 2, "vector-effect": "non-scaling-stroke", "pointer-events": "none", opacity: 0 }, mg), t0 = -((now + j * 3) % 9);
    el("animateTransform", { attributeName: "transform", type: "scale", from: "0.03", to: "0.95", dur: "9s", begin: t0.toFixed(2) + "s", repeatCount: "indefinite" }, ring);
    el("animate", { attributeName: "opacity", values: `0;${fxO(0.55 * str).toFixed(2)};${fxO(0.3 * str).toFixed(2)};0`, keyTimes: "0;0.08;0.6;1", dur: "9s", begin: t0.toFixed(2) + "s", repeatCount: "indefinite" }, ring);
  }
  // the soft rim: the glow's fall-off in reverse, along the edge (peak 0.34; a fifth of the centre's strength at rest)
  const rim = 0.34 * str * (isSel ? 1 : 0.35);
  [[0, 0.34, 1], [0.34, 0.67, 0.5], [0.67, 1, 0.18]].forEach(([f0, f1, w]) => fxPath(g, fxRimBand(edges, f0, f1), { fill: FX_PRB, "fill-opacity": fxO(rim * w)}));
  // the border: a dark edge and a thin line
  const line = fxEdgeLine(edges, 0);
  fxPath(g, line, { stroke: "#201400", "stroke-width": 4.5 * k, fill: "none", "stroke-opacity": fxO(isSel ? 0.4 : 0.15), "stroke-linecap": "round" });
  fxPath(g, line, { stroke: FX_PRB, "stroke-width": 2 * k, fill: "none", "stroke-opacity": fxO(isSel ? 0.22 : Math.min(1), str * 0.18), "stroke-linecap": "round" });
  // the wall, like the ECM's but calmer
  if (d3) {
    const wg = el("g", { opacity: fxO(str), "pointer-events": "none" }, g);
    for (let b = 0; b < 4; b++) {
      const fade = Math.pow(1 - (b + 0.5) / 4, 1.7), p = fxPath(wg, fxWallBand(edges, H * b / 4, H * (b + 1) / 4), { fill: FX_PRB, "fill-opacity": fxO(Math.min(1), 0.7 * fade), class: fxNear(u.hex) ? "" : "fx-shim" });
      if (p) p.style.animationDelay = (-(u.id % 7) * 0.5) + "s";
    }
  }
}

function drawFieldFx(layer) {
  if (!O.fx || !S.board || !S.units) return;
  FX.dash = [];
  const sel = fxSelected(), hot = fxHot(), mineOnly = (u) => S.myTeam == null || u.team === S.myTeam;
  const defs = el("defs", {}, layer), grad = el("radialGradient", { id: "fx-pg" }, defs);
  [[0, 0.6], [0.3, 0.28], [0.6, 0.08], [1, 0]].forEach(([o, a]) => el("stop", { offset: o, "stop-color": FX_PRB, "stop-opacity": a }, grad));
  for (const u of S.units) if (u.hex && !u.destroyed && u.probe_r > 0 && mineOnly(u)) fxProbe(layer, u, sel);
  for (const u of S.units) if (u.hex && !u.destroyed && u.ecm_r > 0) fxEcm(layer, u, sel, hot);
  if (FX.dash.length && !FX.timer) FX.timer = setInterval(fxTick, 200);
  else if (!FX.dash.length && FX.timer) { clearInterval(FX.timer); FX.timer = null; }   // nothing to animate: no timer (it ran for the page's life)
}
