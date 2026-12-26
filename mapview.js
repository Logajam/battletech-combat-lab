"use strict";
// MAP VIEW: the one place that knows how a board is drawn and how the camera sees it (PROJECT_MAP P10, 3D tabletop, build step 1).
// play.js asks it where a hex is (`centre`), the corners of a hex (`pts`), the layers to draw into (`layers`), how big a screen pixel is
// (`k`), and it moves the camera through `fit`, `focusOn`, `zoom` and `panBy`; it never touches the SVG's viewBox itself.
// This is the flat top-down SVG view the page has always had, moved here unchanged (the owner's rule for step 1: nothing changes visibly).
// The 3D tabletop view (tabletop.js: WebGL under a transparent SVG) takes the same calls, so the page's drawing code does not care which view it
// was given; the top-down view stays as the Top-down option and the fallback. `setMode("3d")` loads three.js and tabletop.js the first time it is
// asked (a page that never asks never downloads them) and falls back to the flat view when WebGL is not there.
(function () {
  const R = 34, SQ3 = Math.sqrt(3), NS = "http://www.w3.org/2000/svg";
  const el = (tag, attrs, parent) => { const e = document.createElementNS(NS, tag); for (const k in attrs) e.setAttribute(k, attrs[k]); if (parent) parent.appendChild(e); return e; };
  // hooks.rescale(): called (after a pause) when a zoom has changed the size of a screen pixel enough that screen-constant marks (placards) are redrawn
  // hooks.camera(): called (at most once a frame) when the tabletop camera moved: what the page draws over the 3D board is projected, so it is drawn again
  function create(svg, hooks) {
    hooks = hooks || {};
    const mv = { R, svg, bounds: null, view: null, layers: null, mode: "top" };
    let board = null, tt = null, loading = null, lastD = 0;
    let kLast = 0, kTimer = null;

    // ---- geometry (flat-topped hexes, even columns half a hex lower, N up)
    const parse = (l) => { const h = l.length / 2; return [parseInt(l.slice(0, h), 10), parseInt(l.slice(h), 10)]; };   // "CCRR", or "CCCRRR" past 99 (engine hex_geometry.rs label_of)
    mv.centre = (l) => { const [c, r] = parse(l); return [R + (c - 1) * 1.5 * R, (SQ3 / 2) * R + (r - 1) * SQ3 * R + (c % 2 === 0 ? (SQ3 / 2) * R : 0)]; };
    mv.pts = (cx, cy, k = 1) => [0, 1, 2, 3, 4, 5].map((i) => `${(cx + R * k * Math.cos(Math.PI / 3 * i)).toFixed(1)},${(cy + R * k * Math.sin(Math.PI / 3 * i)).toFixed(1)}`).join(" ");

    // ---- the board: empty layers, the terrain painted once into an image, one transparent hit polygon (and number) for every hex.
    // board = { width, height, hexes: { label: { l: level, f: features, b: building } } }; opts.labels = print the hex numbers
    // HEX NUMBERS (flat map). Written for the hexes IN VIEW only, and only while a number is big enough to read (stress test CR-STRESS-1, 2026-12-21:
    // a 256x272 stitched board would have carried 70,000 of them): `drawLabels` runs after every pan and zoom and fills one group.
    const LABEL_MAX_K = 1.6, LABEL_MAX_N = 2500;   // view units per screen pixel above which numbers are left out (8-unit text is under 5 px); most numbers drawn at once
    let labelsOn = false, lblKey = "";
    const drawLabels = () => {
      if (!mv.layers || !mv.view) return;
      let g = mv.layers.map.querySelector("g.hexlbls");
      if (!labelsOn || mv.k() > LABEL_MAX_K) { if (g) g.remove(); lblKey = ""; return; }
      const v = mv.view, c0 = Math.max(1, Math.floor((v.x - R) / (1.5 * R))), c1 = Math.ceil((v.x + v.w) / (1.5 * R)) + 1;
      const r0 = Math.max(1, Math.floor(v.y / (SQ3 * R))), r1 = Math.ceil((v.y + v.h) / (SQ3 * R)) + 1, key = [c0, c1, r0, r1].join();
      if (key === lblKey && g) return;
      lblKey = key; if (g) g.remove();
      g = el("g", { class: "hexlbls", "pointer-events": "none" }, mv.layers.map);
      let n = 0;
      for (let c = c0; c <= c1 && n < LABEL_MAX_N; c++) for (let r = r0; r <= r1 && n < LABEL_MAX_N; r++) {
        const label = hexName(c, r); if (!board || !board.hexes[label]) continue;
        const [x, y] = mv.centre(label), t = el("text", { x, y: y - R * 0.62, "text-anchor": "middle", "font-size": 8, fill: "#000", "fill-opacity": ".55", "font-family": "ui-monospace,monospace", class: "hexlbl" }, g);
        t.textContent = label; n++;
      }
    };
    const hexName = (c, r) => { const n = Math.max(2, String(Math.max(c, r)).length); return String(c).padStart(n, "0") + String(r).padStart(n, "0"); };
    // the hex numbers of the flat map on or off without painting the board again (the picture was made again, and encoded, for every press of Labels)
    mv.setLabels = (on) => { labelsOn = !!on; lblKey = ""; drawLabels(); };
    // BUILDINGS THAT CAME DOWN (CORE_BUILDINGS): the one way the board itself changes. The effects of a question or a step carry them all, `down`: [hex, its
    // level now, 1 = rubble]; the hexes are changed in place (the page reads the same object) and put back when a step before the fall is looked at.
    const stood = new Map(); let downKey = "";
    const applyDown = (list) => {
      const k = JSON.stringify(list || []); if (!board || k === downKey || (!downKey && k === "[]")) return; downKey = k;
      for (const [l, h] of stood) board.hexes[l] = h; stood.clear();
      for (const [l, lev, rub] of list || []) {
        const h = board.hexes[l]; if (!h) continue; stood.set(l, h);
        const f = {}; for (const [n, v] of Object.entries(h.f || {})) if (n !== "building" && n !== "fire" && !n.startsWith("bldg_")) f[n] = v;
        if (rub) f.rubble = "1"; board.hexes[l] = { l: lev, f };
      }
      if (mv.layers) paintTerrain(); if (tt) tt.changeBoard(board);
    };
    mv.setBoard = (brd, opts) => {
      if (brd !== board) { stood.clear(); downKey = ""; }
      board = brd; svg.innerHTML = ""; labelsOn = !!(opts && opts.labels); lblKey = "";
      const W = brd.width, H = brd.height;
      mv.bounds = [0, 0, R * 2 + (W - 1) * 1.5 * R, SQ3 * R * H + (SQ3 / 2) * R];
      mv.layers = { map: el("g", {}, svg), fx: el("g", {}, svg), dyn: el("g", {}, svg), top: el("g", {}, svg) };   // fx: fire, mines and smoke on the ground, under the units
      paintTerrain();
      for (const label of Object.keys(brd.hexes).sort()) {
        const [x, y] = mv.centre(label), g = el("g", { "data-hex": label }, mv.layers.map);
        el("polygon", { points: mv.pts(x, y), fill: "transparent" }, g);
      }
      if (tt) { hideFlat(); tt.setBoard(brd); } else mv.fit();
      drawLabels();
      if (mv.keepEff) mv.setEffects(mv.liveEff, true);
    };
    // the terrain is painted by the same code as the Lab's map preview (boardart.js), into an image under the interactive layer
    const paintTerrain = () => {
      const brd = board, hexes = new Map();
      for (const label of Object.keys(brd.hexes)) {
        const h = brd.hexes[label], f = {};
        for (const [k, v] of Object.entries(h.f || {})) f[k] = [String(v)];
        if (f.road && h.x !== undefined) f.road.push(String(h.x));
        if (h.b) { f.building = []; if (h.core) f.bldg_class = [h.core.class]; }
        hexes.set(parse(label).join(","), { level: h.l || 0, f });
      }
      // THE PICTURE'S SIZE IS CAPPED (code review 2026-12-17): at 2x a 4x4 splice is about 53 million pixels, more than a phone's browser will make a
      // canvas of (iOS: 16.7 million) and a long stop for the PNG; the scale falls so that the picture keeps to MAX_PIXELS and MAX_SIDE
      const MAX_PIXELS = 16e6, MAX_SIDE = 8192;
      const SC = Math.min(2, Math.sqrt(MAX_PIXELS / (mv.bounds[2] * mv.bounds[3])), MAX_SIDE / Math.max(mv.bounds[2], mv.bounds[3])), cv = document.createElement("canvas");
      cv.width = Math.ceil(mv.bounds[2] * SC); cv.height = Math.ceil(mv.bounds[3] * SC);
      const g2 = cv.getContext("2d"); g2.scale(SC, SC);
      BoardArt.paintHexes(g2, [{ board: { hexes }, ox: 0, oy: 0 }], R);
      const old = mv.layers.map.querySelector("image"), im = el("image", { href: cv.toDataURL("image/png"), x: 0, y: 0, width: mv.bounds[2], height: mv.bounds[3], "pointer-events": "none" });
      if (old) old.replaceWith(im); else mv.layers.map.appendChild(im);
    };

    // ---- the camera: a viewBox over the board (pan and zoom only)
    mv.k = () => (mv.mode === "3d" && tt ? 1 : (mv.view ? mv.view.w : svg.viewBox.baseVal.width || 1) / (svg.getBoundingClientRect().width || 1));   // view units per screen pixel (1 over the 3D board)
    mv.markScale = () => { kLast = mv.k(); };                                                                          // placards were drawn at this scale
    const applyView = () => {
      const v = mv.view; svg.setAttribute("viewBox", `${v.x} ${v.y} ${v.w} ${v.h}`);
      // the placards keep one size on the screen, so they are drawn again (after a pause) when the zoom changes
      const k = v.w / (svg.getBoundingClientRect().width || 1); if (mv.setDetail) mv.setDetail(); drawLabels();
      if (kLast && Math.abs(k - kLast) / kLast > 0.08) { clearTimeout(kTimer); kTimer = setTimeout(() => { if (hooks.rescale) hooks.rescale(); }, 120); }
    };
    // THE CLEAR AREA (the owner, 2026-11-26; INTEGRATION__UI_SYNC.md Section 14, A4): the page's panels lie over the map's edges; `ins` is how far
    // they reach in from each side (screen pixels), and a fit or a focus frames the rest. The flat view puts a box of the board in that rectangle.
    mv.ins = { l: 0, r: 0, t: 0, b: 0 };
    const clearRect = () => { const r = svg.getBoundingClientRect(), I = mv.ins, W = r.width || 1, H = r.height || 1; return { W, H, l: I.l, t: I.t, w: Math.max(40, W - I.l - I.r), h: Math.max(40, H - I.t - I.b) }; };
    // the flat camera glides too (P18: it pans, never snaps); a hand on the map stops the glide
    let glide = null;
    const glideTo = (to) => {
      if (glide) { cancelAnimationFrame(glide); glide = null; }
      const from = mv.view; if (!from || !isFinite(from.x) || (Math.abs(from.x - to.x) + Math.abs(from.y - to.y) + Math.abs(from.w - to.w)) < 1e-6) { mv.view = to; applyView(); return; }
      const t0 = performance.now(), D = 250;
      const step = (now) => { const p = Math.min(1, (now - t0) / D), e = 1 - Math.pow(1 - p, 3); mv.view = { x: from.x + (to.x - from.x) * e, y: from.y + (to.y - from.y) * e, w: from.w + (to.w - from.w) * e, h: from.h + (to.h - from.h) * e }; applyView(); glide = p < 1 ? requestAnimationFrame(step) : null; };
      glide = requestAnimationFrame(step);
    };
    const stopGlide = () => { if (glide) { cancelAnimationFrame(glide); glide = null; } };
    const showBox = (x0, y0, w, h) => {
      const c = clearRect(), k = Math.max(w / c.w, h / c.h), cx = x0 + w / 2, cy = y0 + h / 2;
      glideTo({ x: cx - (c.l + c.w / 2) * k, y: cy - (c.t + c.h / 2) * k, w: c.W * k, h: c.H * k });
    };
    // zoom in on a set of hexes (labels) with a margin, as the first view of a game: your own units, not the whole board
    mv.focusOn = (labels, marginHexes) => {
      if (!mv.bounds || !labels.length) return mv.fit();
      const m = (marginHexes || 4) * R * 1.5;
      const pts = labels.map(mv.centre), xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]);
      const x0 = Math.min(...xs) - m, x1 = Math.max(...xs) + m, y0 = Math.min(...ys) - m, y1 = Math.max(...ys) + m;
      showBox(x0, y0, x1 - x0, y1 - y0);
    };
    mv.fit = () => {
      if (!mv.bounds) return;
      const b = mv.bounds; showBox(b[0] - 4, b[1] - 4, b[2] + 8, b[3] + 8);
    };
    // bring a hex to the middle of the clear area at the same zoom
    mv.centreOn = (l) => { if (!mv.view) return; const c = clearRect(), k = mv.view.w / c.W, p = mv.centre(l); glideTo({ ...mv.view, x: p[0] - (c.l + c.w / 2) * k, y: p[1] - (c.t + c.h / 2) * k }); };
    // SPECTATOR PLAYBACK: the point a fraction t of the way from hex a to hex b in the middle of the clear area, at once (called every frame while
    // an attack line grows, so the camera follows its tip)
    mv.lookBetween = (a, b, t) => {
      if (!mv.view) return; stopGlide(); const c = clearRect(), k = mv.view.w / c.W, pa = mv.centre(a), pb = mv.centre(b);
      mv.view = { ...mv.view, x: pa[0] + (pb[0] - pa[0]) * t - (c.l + c.w / 2) * k, y: pa[1] + (pb[1] - pa[1]) * t - (c.t + c.h / 2) * k }; applyView();
    };
    // zoom by factor f (below 1 zooms in) about a client point (the middle of the map when none is given)
    mv.zoom = (f, cx, cy) => {
      stopGlide(); const v = mv.view, r = svg.getBoundingClientRect();
      const I = mv.ins, px = cx == null ? (I.l + (r.width - I.l - I.r) / 2) / r.width : (cx - r.left) / r.width, py = cy == null ? (I.t + (r.height - I.t - I.b) / 2) / r.height : (cy - r.top) / r.height;
      const nw = Math.max(120, Math.min(mv.bounds[2] * 3, v.w * f)), nh = nw * v.h / v.w;
      mv.view = { x: v.x + (v.w - nw) * px, y: v.y + (v.h - nh) * py, w: nw, h: nh };
      applyView();
    };
    // drag the map by a screen distance (a finger's move)
    mv.panBy = (dx, dy) => {
      stopGlide(); const r = svg.getBoundingClientRect();
      mv.view.x -= dx * mv.view.w / r.width; mv.view.y -= dy * mv.view.h / r.height; applyView();
    };

    // ---- the two views behind one set of calls. The flat view's camera is above; the tabletop's is tabletop.js.
    const flat = { fit: mv.fit, focusOn: mv.focusOn, zoom: mv.zoom, panBy: mv.panBy, centreOn: mv.centreOn, lookBetween: mv.lookBetween };
    const is3d = () => mv.mode === "3d" && !!tt;
    const hideFlat = () => { if (mv.layers) { mv.layers.map.style.display = "none"; mv.layers.fx.style.display = "none"; } };   // (the tabletop draws its own fire, mines and smoke)   // the flat terrain image and hex hit polygons; the layers the page draws into stay and are drawn projected
    // ---- geometry for the page's drawing, the same calls in both views. Flat: board units (a hex is R = 34 across the middle). Tabletop: screen
    // pixels of the svg, which is sized to the map there; a hex's points are projected at the top of its tile. Offsets are in hex radii (dx east,
    // dy south) and `up` is world units above the tile top, so a point drawn on the ground follows the ground. `scale(label)` is view units per
    // board unit at that hex (1 in the flat view): lengths that were written in board units (a stroke, a radius, a text size) are multiplied by it.
    // a point behind the camera (or absurdly far off the screen) has no place: it is sent far away, and a polygon with such a corner is left empty
    const OFF = -99999, good = (p) => p && p.ok && Math.abs(p.x) < 50000 && Math.abs(p.y) < 50000;
    mv.at = (l, up) => { if (is3d()) { const p = tt.project(l, 0, 0, up || 0, true); return good(p) ? [p.x, p.y] : [OFF, OFF]; } return mv.centre(l); };
    mv.pt = (l, dx, dy, up) => { if (is3d()) { const p = tt.project(l, dx, dy, up || 0, true); return good(p) ? [p.x, p.y] : [OFF, OFF]; } const c = mv.centre(l); return [c[0] + R * dx, c[1] + R * dy]; };
    mv.top = (l) => (is3d() ? tt.top(l) : 0);
    mv.is3d = is3d;
    mv.dropDepth = (l) => (is3d() ? tt.dropDepth(l) : 0); mv.raised = (l) => (is3d() ? tt.raised(l) : false);
    // the units, the hexes they stand on (woods get a ring of trees round the base) and the points the cut-away keeps in view. Kept here so that
    // entering the 3D view later shows them too; the flat view draws units itself.
    const keep = { units: [], occ: "", focus: [] };
    mv.setUnits = (list) => { keep.units = list; if (tt) tt.setUnits(list); };
    mv.setOccupied = (labels) => { const k = labels.slice().sort().join(","); if (k === keep.occ) return; keep.occ = k; keep.occL = labels; if (tt) tt.setOccupied(labels); };
    mv.setFocus = (list) => { keep.focus = list; if (tt) tt.setFocus(list); };
    mv.keep = keep;
    // ---- FIRE, MINES AND SMOKE on the ground. eff = { fires: [hex], mines: [[hex, clusters]], smoke: [[hex, 1 light | 2 heavy]] } from the engine's
    // question. The flat view draws moving sprites (SVG animation) in its fx layer; the tabletop gets the same as flames, mine marks and smoke puffs.
    // Drawn again only when the set changes.
    const sprite = (L, kind, hex, n) => {
      const [x, y] = mv.centre(hex), g = el("g", { transform: `translate(${x.toFixed(1)} ${y.toFixed(1)})`, "pointer-events": "none" }, L), an = (t, a, v, d, extra) => { const e = el(t, Object.assign({ attributeName: a, values: v, dur: d + "s", repeatCount: "indefinite" }, extra || {}), null); return e; };
      if (kind === "fire") {
        const glow = el("circle", { r: R * 0.8, fill: "#ff5a14", "fill-opacity": ".22" }, g); glow.appendChild(an("animate", "fill-opacity", ".14;.34;.14", 1.3)); glow.appendChild(an("animate", "r", `${R * 0.7};${R * 0.84};${R * 0.7}`, 1.3));
        // five tongues of flame (a teardrop each: wide at the foot, pointed at the top), each flickering on its own beat
        [[-0.34, 0.2, 0.62, "#e8420e", 0.7, 0], [0.32, 0.22, 0.55, "#f0560f", 0.6, 0.3], [0, 0.26, 0.8, "#f26a14", 0.55, 0.15], [-0.12, 0.17, 0.5, "#ffa11e", 0.45, 0.5], [0.14, 0.12, 0.34, "#ffd23a", 0.4, 0.2]].forEach(([dx, w, h, col, dur, ph], k) => {
          const f = el("g", { transform: `translate(${(dx * R).toFixed(1)} ${(R * 0.34).toFixed(1)})` }, g), b = w * R, t = h * R * 1.3;
          const fl = el("path", { d: `M${-b},0 C${-b * 1.1},${-t * 0.4} ${-b * 0.2},${-t * 0.55} 0,${-t} C${b * 0.2},${-t * 0.55} ${b * 1.1},${-t * 0.4} ${b},0 Z`, fill: col, "fill-opacity": ".92" }, f);
          fl.appendChild(an("animateTransform", "transform", "1 1;0.82 1.22;1.08 0.9;0.9 1.12;1 1", dur * 1.6, { type: "scale", begin: `-${ph}s` }));
        });
        // embers rising off the fire
        for (let k = 0; k < 3; k++) { const e = el("circle", { r: 1.6, fill: "#ffd23a", cx: (k - 1) * R * 0.25, cy: 0 }, g); e.appendChild(an("animate", "cy", `${R * 0.1};${-R * 0.75}`, 1.4 + k * 0.3, { begin: `-${k * 0.5}s` })); e.appendChild(an("animate", "opacity", "0.9;0", 1.4 + k * 0.3, { begin: `-${k * 0.5}s` })); }
      } else if (kind === "mines") {
        // CLOSE: a dashed red field with three spiked mines whose lights blink, and a white box with the damage the field deals to a unit that
        // triggers it (5 a cluster, Core p.156, one attack per entry). FAR: just a small red hazard triangle (see setDetail).
        const det = el("g", { class: "mine-det" }, g), sym = el("g", { class: "mine-sym" }, g);
        const ring = el("circle", { r: R * 0.82, fill: "rgba(200,40,40,.16)", stroke: "#ff5a4a", "stroke-width": 1.6, "stroke-dasharray": "5 4" }, det); ring.appendChild(an("animateTransform", "transform", "0;360", 24, { type: "rotate" }));
        [[-0.3, -0.2], [0.3, -0.22], [0, 0.3]].forEach(([dx, dy], k) => { const m = el("g", { transform: `translate(${(dx * R).toFixed(1)} ${(dy * R).toFixed(1)})` }, det);
          for (let i = 0; i < 8; i++) { const a = i * Math.PI / 4; el("line", { x1: Math.cos(a) * 5.4, y1: Math.sin(a) * 5.4, x2: Math.cos(a) * 8, y2: Math.sin(a) * 8, stroke: "#15171b", "stroke-width": 1.6 }, m); }
          el("circle", { r: 5.4, fill: "#15171b" }, m); const l = el("circle", { r: 2.1, fill: "#ff4b3a" }, m); l.appendChild(an("animate", "fill-opacity", "1;.15;1", 1.2, { begin: `-${k * 0.4}s` })); });
        const dmg = String(n * 5), bw = 8 + dmg.length * 6.2;
        el("rect", { x: R * 0.5 - bw / 2, y: R * 0.5, width: bw, height: 13, rx: 3, fill: "#fff", stroke: "#15171b", "stroke-width": 1 }, det);
        const t = el("text", { x: R * 0.5, y: R * 0.5 + 10, "text-anchor": "middle", "font-size": 10, "font-weight": 800, fill: "#15171b", "font-family": "ui-monospace,monospace" }, det); t.textContent = dmg;
        el("path", { d: `M0,${-R * 0.26} L${R * 0.25},${R * 0.19} L${-R * 0.25},${R * 0.19} Z`, fill: "#ff3b30", stroke: "#fff", "stroke-width": 2.2, "stroke-linejoin": "round" }, sym);
        el("rect", { x: -1.1, y: -R * 0.12, width: 2.2, height: R * 0.17, fill: "#fff" }, sym); el("circle", { cy: R * 0.11, r: 1.3, fill: "#fff" }, sym);
      } else if (kind === "smoke") {
        // puffs that swell, drift up and fade; heavy smoke is darker and more of it
        const heavy = n >= 2, cnt = heavy ? 6 : 4;
        for (let k = 0; k < cnt; k++) { const dx = (Math.sin(k * 2.1) * 0.35) * R, c = el("circle", { r: R * (heavy ? 0.3 : 0.24), cx: dx, cy: (Math.cos(k * 1.7) * 0.25) * R, fill: heavy ? "#6f747c" : "#a4aab2", stroke: heavy ? "#2c3036" : "#3a4048", "stroke-width": heavy ? 1.2 : 2, opacity: 0 }, g), d = heavy ? 5 : 6.5;
          c.appendChild(an("animate", "opacity", `0;${heavy ? 0.8 : 0.55};0`, d, { begin: `-${(k * d / cnt).toFixed(2)}s` })); c.appendChild(an("animate", "cy", `${R * 0.25};${-R * 0.45}`, d, { begin: `-${(k * d / cnt).toFixed(2)}s` })); c.appendChild(an("animate", "r", `${R * 0.18};${R * (heavy ? 0.42 : 0.32)}`, d, { begin: `-${(k * d / cnt).toFixed(2)}s` })); }
      }
    };
    // close in the minefields show their mines and damage box, far out only the hazard triangle (a hex is about 30 screen pixels across the middle
    // at the switch)
    mv.setDetail = () => { if (!mv.layers || !mv.layers.fx) return; const close = R / mv.k() >= 30; for (const e of mv.layers.fx.querySelectorAll(".mine-det")) e.style.display = close ? "" : "none"; for (const e of mv.layers.fx.querySelectorAll(".mine-sym")) e.style.display = close ? "none" : ""; };
    // THE LAST BARRAGE's ruins (the owner, 2026-12-25: "Buildings should stay dead in the battle over phase"): [hex, level, rubble] laid over whatever
    // effects the page sets after, until setWiped(null). The battle's own data is not touched.
    mv.setWiped = (down) => { mv.wipedDown = down; mv.setEffects(mv.liveEff || {}, true); };
    mv.setEffects = (eff, force) => {
      mv.liveEff = eff || {};
      if (mv.wipedDown) eff = { fires: [], mines: [], smoke: [], down: [...((eff && eff.down) || []).filter(([l]) => !mv.wipedDown.some((d) => d[0] === l)), ...mv.wipedDown] };
      const k = JSON.stringify(eff || {}); if (!force && k === mv.keepEffKey) return; mv.keepEffKey = k; mv.keepEff = eff || {}; applyDown(mv.keepEff.down);
      if (mv.layers && mv.layers.fx) { const L = mv.layers.fx; L.innerHTML = ""; const e = mv.keepEff;
        for (const [h, d] of e.smoke || []) sprite(L, "smoke", h, d);   // smoke first: fire and mines show through it
        for (const h of e.fires || []) sprite(L, "fire", h);
        for (const [h, n] of e.mines || []) sprite(L, "mines", h, n); mv.setDetail(); }
      if (tt && board) tt.setEffects(mv.keepEff);
    };
    mv.hexPts = (l, k = 1, up = 0) => {
      if (!is3d()) { const c = mv.centre(l); return mv.pts(c[0], c[1], k); }
      const ps = [0, 1, 2, 3, 4, 5].map((i) => tt.project(l, k * Math.cos(Math.PI / 3 * i), k * Math.sin(Math.PI / 3 * i), up, true));
      return ps.every(good) ? ps.map((p) => `${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(" ") : "0,0 0,0 0,0 0,0 0,0 0,0";   // six corners, all at 0,0 (a hex off the 3D view): callers index all six
    };
    // the 3D camera, for the debug readout (the owner, 2026-12-06): where it looks, its angles and distance, and where it stands in the world
    mv.busy = (ms) => { if (is3d() && tt && tt.busy) tt.busy(ms); };   // the page tells how long its own drawing took, so the 3D quality does not blame the chip for it (tabletop.js qNote)
    mv.three = () => (is3d() && tt ? tt.three : null);   // the 3D view's internals (its renderer): the performance recorder, perf_rec.js
    mv.camInfo = () => { if (!is3d() || !tt.three) return null; const c = tt.camera, p = tt.three.camera.position; return { tx: c.tx, ty: c.ty, tz: c.tz, yaw: c.yaw, tilt: c.tilt, dist: c.dist, persp: c.persp, x: p.x, y: p.y, z: p.z }; };
    mv.scale = (l) => { if (!is3d()) return 1; const p = tt.project(l, 0, 0, 0); return p ? p.scale : 1; };
    // 'Mechs shown as figures (unit_figs.js): only in the 3D view, only those with a model
    mv.figured = (u) => is3d() && !u.kind && tt.figured(u); mv.figTop = (u) => (is3d() ? tt.figTop(u) : 0); mv.figBase = () => (is3d() ? tt.figBase() : 0); mv.figShift = (id) => (is3d() ? tt.figShift(id) : null);
    mv.figPace = (ms) => { if (is3d()) tt.figPace(ms); }; mv.figFly = (id, a, b, t) => { if (is3d()) tt.figFly(id, a, b, t); };
    mv.unitHeight = () => (is3d() ? tt.unitHeight() : 0);                         // the height of a unit's base above its tile (world units)
    // labels far to near (a polygon drawn later is on top, and takes the tap): the flat view keeps the order it was given
    mv.order = (labels) => { if (!is3d()) return labels; return labels.map((l) => { const p = tt.project(l, 0, 0, 0, true); return [l, p ? p.d : 0]; }).sort((a, b) => b[1] - a[1]).map((a) => a[0]); };
    // the svg over the 3D board has the size of the board's host: one view unit is one pixel
    mv.syncView = () => { if (!is3d()) return; const r = svg.getBoundingClientRect(); svg.setAttribute("viewBox", `0 0 ${Math.max(1, r.width)} ${Math.max(1, r.height)}`); };
    mv.fit = () => (is3d() ? tt.fit() : flat.fit());
    mv.centreOn = (l) => (is3d() ? tt.centreOn(l) : flat.centreOn(l));
    mv.lookBetween = (a, b, t) => (is3d() ? tt.lookBetween(a, b, t) : flat.lookBetween(a, b, t));
    // where the camera is, to go back to it after a spectator playback (`camSet` glides there; a view of the other kind is left alone)
    mv.camGet = () => (is3d() ? { d3: true, ...tt.camGet() } : mv.view ? { d3: false, ...mv.view } : null);
    mv.camSet = (c) => { if (!c || c.d3 !== is3d()) return; if (c.d3) tt.camSet(c); else glideTo({ x: c.x, y: c.y, w: c.w, h: c.h }); };
    // SPECTATOR PLAYBACK FOLLOWS THE ACTION BY TURNING (the owner, 2026-12-16: pan and tilt, not dolly and truck; the camera's place stays put unless
    // the player moves it). The tabletop turns in place (tabletop.js `aimStart`). The flat view, seen from straight above, has no angle to turn: it
    // stays still while the action is well inside the clear area, slides only as far as it must to keep it there, and slides back at the end.
    // A hand on the camera ends the following for that action, and the camera stays where the player put it.
    // followStart(); then follow(a, b, t, dt) every frame (a point t of the way from hex a to hex b; dt seconds): returns how far it still has to go
    // (0 when it is there); followEnd(back): back = return to where it started.
    let fl = null;
    const viewSig = () => (mv.view ? [mv.view.x, mv.view.y, mv.view.w].map((v) => v.toFixed(2)).join(",") : "");
    mv.followStart = () => { if (is3d()) return tt.aimStart(); stopGlide(); fl = mv.view ? { from: { ...mv.view }, sig: viewSig(), off: false } : null; };
    mv.follow = (a, b, t, dt) => {
      if (is3d()) return tt.aimStep(a, b, t, dt);
      if (!fl || fl.off || !mv.view) return 0;
      if (viewSig() !== fl.sig) { fl.off = true; return 0; }
      const pa = mv.centre(a), pb = mv.centre(b || a); if (!pa || !pb) return 0;
      const c = clearRect(), k = mv.view.w / c.W, px = pa[0] + (pb[0] - pa[0]) * t, py = pa[1] + (pb[1] - pa[1]) * t;
      const x0 = mv.view.x + c.l * k, y0 = mv.view.y + c.t * k, w = c.w * k, h = c.h * k, mx = w * 0.18, my = h * 0.18;
      const dx = px < x0 + mx ? px - (x0 + mx) : px > x0 + w - mx ? px - (x0 + w - mx) : 0;
      const dy = py < y0 + my ? py - (y0 + my) : py > y0 + h - my ? py - (y0 + h - my) : 0;
      if (!dx && !dy) return 0;
      const go = 1 - Math.exp(-Math.max(0, +dt || 0) / 0.12);   // never a negative step (it would push the view away)
      mv.view = { ...mv.view, x: mv.view.x + dx * go, y: mv.view.y + dy * go }; applyView(); fl.sig = viewSig();
      return Math.hypot(dx, dy) * (1 - go) / k;           // screen pixels still to go
    };
    mv.followEnd = (back) => {
      if (is3d()) return back ? tt.aimBack() : null;
      const f = fl; fl = null; if (back && f && !f.off && viewSig() === f.sig) glideTo(f.from);
    };
    // the panels' reach over the map (pixels from each edge of the map's box); true when it changed
    mv.setInsets = (ins) => { const n = { l: Math.round(ins.l || 0), r: Math.round(ins.r || 0), t: Math.round(ins.t || 0), b: Math.round(ins.b || 0) }, o = mv.ins;
      const changed = n.l !== o.l || n.r !== o.r || n.t !== o.t || n.b !== o.b; mv.ins = n; if (tt) tt.setInsets(n); return changed; };
    mv.focusOn = (labels, m) => (is3d() ? tt.focusOn(labels, m) : flat.focusOn(labels, m));
    mv.zoom = (f, cx, cy) => (is3d() ? tt.zoom(f, cx, cy) : flat.zoom(f, cx, cy));
    // a finger moved the map by (dx, dy) and is now at client (x, y)
    mv.panBy = (dx, dy, x, y) => (is3d() ? tt.panBy(dx, dy, x, y) : flat.panBy(dx, dy));
    // two fingers at client points a and b, called on every move; flat: a pinch zoom, tabletop: pinch, twist, pan and tilt. pinchEnd when a finger lifts.
    mv.pinch = (a, b) => {
      if (is3d()) return tt.pinch(a, b);
      const d = Math.hypot(a.x - b.x, a.y - b.y); if (lastD) flat.zoom(lastD / d, (a.x + b.x) / 2, (a.y + b.y) / 2); lastD = d;
    };
    mv.pinchEnd = () => { lastD = 0; if (is3d()) tt.pinchEnd(); };
    mv.orbitBy = (dx, dy) => { if (is3d()) tt.orbitBy(dx, dy); };            // right-drag: turn and tilt (tabletop only)
    mv.riseBy = (dy) => { if (is3d()) tt.riseBy(dy); };                      // both buttons: the camera up and down (tabletop only)
    mv.hexAt = (x, y) => (is3d() ? tt.hexAt(x, y) : null);                    // the hex under a client point (tabletop only; the flat view's hexes are elements)
    mv.project = (label, dx, dy, up) => (is3d() ? tt.project(label, dx, dy, up) : null);
    mv.preset = (n) => { if (is3d()) tt.preset(n); };
    // the free camera (no limits; only the player's hand moves it) and the orbit; under() = seen from below the ground, where a tap is no order (tabletop.js)
    mv.free = (on) => is3d() && tt.free(on); mv.orbit = (on) => is3d() && tt.orbit(on); mv.under = () => is3d() && tt.under(); mv.onOrbit = (f) => { if (tt) tt.onOrbit(f); };
    mv.cycleTilt = () => { if (is3d()) tt.cycleTilt(); };
    mv.setting = (patch) => { if (tt) tt.set(patch); };
    mv.tabletop = () => tt;
    window.addEventListener("unit-model", () => { if (is3d() && hooks.rescale) hooks.rescale(); });   // a unit's 3D model has come (unit_figs.js): its marks move from a token's height to a figure's
    // ---- the mode: "top" (the flat SVG view) or "3d" (the tabletop). Resolves to the mode in force: "top" when the 3D view could not start.
    const loadScript = (src) => new Promise((ok, bad) => { const s = document.createElement("script"); s.src = src; s.onload = ok; s.onerror = () => bad(new Error("could not load " + src)); document.head.appendChild(s); });
    mv.setMode = async (mode, settings) => {
      if (mode === mv.mode) return mv.mode;
      if (mode === "3d") {
        try {
          if (!loading) loading = (async () => { if (!window.THREE) await loadScript("three.min.js?v=6888e878"); if (!window.Tabletop) await loadScript("tabletop.js?v=6888e878"); if (!window.UNIT_MODELS) await loadScript("unit_models.js?v=6888e878").catch(() => {}); if (!window.UnitFigs) await loadScript("unit_figs.js?v=6888e878").catch(() => {}); if (!window.MECH_SPRITES) await loadScript("mechsprites.js?v=6888e878").catch(() => {}); if (!window.MECH_SPRITE_MAP) await loadScript("spritemap.js?v=6888e878").catch(() => {}); })();
          await loading;
          const host = document.createElement("div"); host.id = "tabletop"; host.style.cssText = "position:absolute;inset:0;overflow:hidden";
          svg.parentElement.insertBefore(host, svg); tt = window.Tabletop.create(host, { settings }); tt.setInsets(mv.ins);
          let sig = "", moves = 0; tt.onRender = () => { const c = tt.camera, s = [c.tx, c.ty, c.tz, c.yaw, c.tilt, c.dist, c.persp, host.clientWidth, host.clientHeight, tt.three.figMoves || 0].map((v) => Math.round(v * 100) / 100).join(","); if (s === sig) return; sig = s; mv.syncView(); const walk = (tt.three.figMoves || 0) !== moves; moves = tt.three.figMoves || 0; if (hooks.camera) hooks.camera(walk); };   // walk: a figure moved, so its marks are drawn in this very frame, not the next
        } catch (e) { loading = null; if (tt) { tt.dispose(); tt = null; } const h = document.getElementById("tabletop"); if (h) h.remove(); return mv.mode; }
        mv.mode = "3d"; svg.style.background = "transparent"; svg.style.position = "absolute"; svg.style.inset = "0"; svg.parentElement.classList.add("tabletop");
        hideFlat(); mv.syncView(); if (board) tt.setBoard(board); if (board) { tt.setEffects(mv.keepEff || {}); tt.setUnits(keep.units); if (keep.occL) tt.setOccupied(keep.occL); tt.setFocus(keep.focus); }
      } else {
        if (tt) { tt.dispose(); const h = document.getElementById("tabletop"); if (h) h.remove(); tt = null; }
        mv.mode = "top"; svg.style.background = ""; svg.style.position = ""; svg.style.inset = ""; svg.parentElement.classList.remove("tabletop");
        if (mv.layers) { mv.layers.map.style.display = ""; mv.layers.fx.style.display = ""; } flat.fit();
      }
      return mv.mode;
    };
    return mv;
  }
  window.MapView = { create, R };
})();
