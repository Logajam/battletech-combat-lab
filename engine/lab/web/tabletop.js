"use strict";
// TABLETOP: the 3D board view (PROJECT_MAP P10, build step 2): the board, its terrain and the camera, drawn with WebGL (three.js, vendored:
// three.min.js). Perspective camera over a table (holotable or wood), hexes that rise by level with a bevel toward lower hexes, water as an
// anti-hill under a translucent surface, roads that run through hexes, pavement, woods and jungle, rocks, rubble, magma, hazardous liquid,
// buildings with windows and a band at every internal level. The code is the mockup of reference_art/battlerom_ui/battlerom_holotable_mockup.html
// (the tested, approved look), taking the engine's board JSON ({width, height, hexes: {label: {l, f, b}}}) and moved into a module.
// This step draws the board only: no units, routes or placards yet (step 3), so the page shows it as a PREVIEW. mapview.js loads this lazily, so
// the page that never asks for the 3D view never downloads three.js.
// Heights: one level is `relief` percent of 0.17 of a hex radius (280% = 0.34 inch for a 1.25 inch hex; the owner's table terrain: 0.5 to 0.75 inch).
(function () {
  const R = 34, SQ3 = Math.sqrt(3), D2R = Math.PI / 180;
  const tmpV = new THREE.Vector3(), tmpW = new THREE.Vector3();
  const spriteTex = {}, FACE = { N: 0, NE: 60, SE: 120, S: 180, SW: 240, NW: 300 };   // textures that outlive a rebuild (none yet: unit sprites come in step 3); disposeGroup keeps these
  const name = (c, r) => { const n = Math.max(2, String(Math.max(c, r)).length); return String(c).padStart(n, "0") + String(r).padStart(n, "0"); };
  const parse = (l) => { const h = l.length / 2; return [parseInt(l.slice(0, h), 10), parseInt(l.slice(h), 10)]; };   // "CCRR", or "CCCRRR" past 99 (engine hex_geometry.rs label_of)
  const centre = (c, r) => [R + (c - 1) * 1.5 * R, (SQ3 / 2) * R + (r - 1) * SQ3 * R + (c % 2 === 0 ? (SQ3 / 2) * R : 0)];
  const nbrs = (l) => { const [c, r] = parse(l), lo = c % 2 === 0; return [name(c + 1, r + (lo ? 1 : 0)), name(c, r + 1), name(c - 1, r + (lo ? 1 : 0)), name(c - 1, r + (lo ? 0 : -1)), name(c, r - 1), name(c + 1, r + (lo ? 0 : -1))]; };
  const RAMP = ["#2f4d2c", "#3e6335", "#55803f", "#76a35a", "#98b865", "#bfc86e", "#dbc77a", "#d2ad6a", "#c4915c", "#b07a52", "#9c6a4b", "#8a5c46", "#c9b6ab", "#e6ddd8"];
  const lvCol = (l) => RAMP[Math.max(-3, Math.min(10, l)) + 3];
  const hash = (a, b) => { let h = (a * 374761393 + b * 668265263) | 0; h = (h ^ (h >>> 13)) * 1274126177; return ((h ^ (h >>> 16)) >>> 0) / 4294967295; };

  // ---- the engine's board JSON into the hexes this view draws. A feature's value is its first parameter; a water hex's `l` is its SURFACE and
  // `water` its depth; `b` marks a building and its `l` is the ROOF (the engine raises a passive building to its roof level, so a unit on it stands on `l`): the body is drawn DOWN from the roof by `bldg_elev` levels, never up from it (2026-12-18: drawn up from the roof, the units were inside it). Road exits are not sent yet, so a road joins the roads and
  // pavement next to it (the exit mask of the board file, `road:1:36`, is a later addition to the board export).
  const num = (v) => (v === undefined || v === null ? 0 : (isNaN(+v) ? 1 : +v));
  const has = (f, k) => f[k] !== undefined && f[k] !== null;
  function normalise(board) {
    const W = board.width, H = board.height, hexes = new Map(), list = [];
    for (const label of Object.keys(board.hexes).sort()) {
      const b = board.hexes[label], f = b.f || {}, [c, r] = parse(label), [x, z] = centre(c, r);
      const h = { c, r, l: label, lev: b.l || 0, x, z, i: list.length, woods: num(f.woods), foliage: 0, water: num(f.water), wet: has(f, "water"), road: has(f, "road") ? { mask: b.x === undefined ? null : b.x } : null, pav: has(f, "pavement"),
        magma: num(f.magma), rough: has(f, "rough"), haz: has(f, "hazardous_liquid"), jungle: num(f.jungle), sand: has(f, "sand"), swamp: has(f, "swamp"), mud: has(f, "mud"),
        rubble: has(f, "rubble"), ice: has(f, "ice"), snow: has(f, "snow"), fire: num(f.fire), smoke: 0, mines: false, limb: false, bldcf: has(f, "bldg_cf") ? num(f.bldg_cf) : 90,
        bld: b.b ? { h: b.core ? b.core.levels : has(f, "bldg_elev") ? num(f.bldg_elev) : 2, cls: (b.core && b.core.class) || OLD_BLD[num(f.building)] || "medium" } : null, tag: null };
      hexes.set(label, h); list.push(h);
    }
    return { W, H, hexes, list, BW: R * 2 + (W - 1) * 1.5 * R, BH: SQ3 * R * H + (SQ3 / 2) * R };
  }

  // THE BUILDING CLASSES' LOOKS (the owner, 2026-12-24: "show off the different tiers of buildings"; Core p.130's six classes). `wall` / `roof` colours;
  // windows a face: `cols` across, `ww` wide (of a hex radius), `wh` high (of a level), 0 cols = none; `band` the floor lines; `lip` a dark cap under the
  // roof edge (of a hex radius); `post` corner buttresses' thickness; `pitch` a pointed roof's height; `skirt` a sloped armoured base (of the height)
  const BLD_LOOK = {
    civilian: { wall: 0xd9c29b, roof: 0x9e523c, cols: 2, ww: 0.17, wh: 0.46, band: null, pitch: 0.5 },
    light: { wall: 0xc4d8ea, roof: 0xe8f0f6, cols: 3, ww: 0.22, wh: 0.72, band: 0xf2f6fa },
    medium: { wall: 0x979da8, roof: 0xbfc4cd, cols: 2, ww: 0.2, wh: 0.5, band: 0x3d424b },
    heavy: { wall: 0x747079, roof: 0x8d8992, cols: 2, ww: 0.13, wh: 0.34, band: 0x34323a, lip: 0.15 },
    hardened: { wall: 0x555a66, roof: 0x6d727e, cols: 2, ww: 0.26, wh: 0.14, band: null, lip: 0.2, post: 0.17 },
    "Castle Brian": { wall: 0x3e4249, roof: 0x565b64, cols: 0, ww: 0, wh: 0, band: null, lip: 0.24, post: 0.24, skirt: 0.38 },
  };
  const OLD_BLD = [null, "light", "medium", "heavy", "hardened"];   // a board with no Core class: MegaMek's `building:1..4`
  const DEFAULTS = { relief: 280, glass: 40, bevel: true, trees: "cone", skin: "holo", props: true, fx: true, cut: true, models: true };
  const PRESETS = { top: { tilt: 0, yaw: 0, persp: 20 }, seat: { tilt: 56, yaw: 0, persp: 72 }, corner: { tilt: 54, yaw: 35, persp: 72 }, para: { tilt: 55, yaw: 45, persp: 0 } };

  // host: the element the canvas goes into (it fills it); opts.settings: any of DEFAULTS
  function create(host, opts) {
    opts = opts || {};
    const ST = Object.assign({}, DEFAULTS, opts.settings || {});
    const V = { host, w: 1, h: 1, ins: { l: 0, r: 0, t: 0, b: 0 }, baseH: R * 0.22, cam: Object.assign({ tx: 0, ty: 0, tz: 0, yaw: 0, dist: 1000 }, PRESETS.seat), pending: false, ghostKey: "", disposed: false, occupied: null, focus: null };
    // THE CANVAS AND ITS RENDERER. Smoothing (antialias) is fixed when a WebGL canvas is made, so turning it off (the automatic quality below)
    // makes a new canvas and renderer in the old one's place; the scene, its shapes and its pictures carry over (each renderer loads them itself).
    V.makeRenderer = (aa) => {
      const old = V.renderer, oc = V.canvas, c = document.createElement("canvas");
      c.className = "tabletop-gl"; c.style.cssText = "position:absolute;inset:0;width:100%;height:100%;display:block;pointer-events:none";
      if (oc && oc.parentNode === host) host.insertBefore(c, oc); else host.appendChild(c);
      V.canvas = c; V.aa = aa;
      V.renderer = new THREE.WebGLRenderer({ canvas: c, antialias: aa, alpha: true, stencil: true, powerPreference: "high-performance" }); V.renderer.setClearColor(0x000000, 0);
      if (old) { old.dispose(); try { old.forceContextLoss(); } catch (e) { /* already lost */ } oc.remove(); }
    };
    // AUTOMATIC 3D QUALITY (the owner, 2026-12-16, after his performance report showed 76% of the time in the 3D draw on an Intel HD Graphics 400:
    // "Some of those go into the why would this even be a setting? ... In this case, I think automation is the way to go."). No setting: the view
    // measures its own frames and, when they stay slow, steps down one level: first fewer pixels (pixel ratio 1 on a scaled screen), then no
    // smoothing, then fewer pixels again. It steps back up when frames are quick: at once to a level it never left, after a longer run (about 30 s of
    // quick drawing) to a level it left once, and not this visit to one it left twice. The frames that draw a rebuilt board or units are not judged
    // (V.rebuilt): their cost is the rebuild, not the screen size, and judging them sent a slow chip to the lowest level (the owner's second report).
    // The level reached is remembered on this device (localStorage bm_q3d) so the next visit starts there. Debug info and the recorder show it.
    const QTOP = Math.min(window.devicePixelRatio || 1, 2);
    V.levels = [[QTOP, true], [Math.min(QTOP, 1), true], [Math.min(QTOP, 1), false], [Math.min(QTOP, 0.75), false], [Math.min(QTOP, 0.5), false]]
      .filter((l, i, a) => i === 0 || l[0] !== a[i - 1][0] || l[1] !== a[i - 1][1]);
    const Q_SLOW = 50, Q_QUICK = 20;          // ms a frame: slower than 20 frames a second steps down; quicker than 50 (three times running) steps up
    V.q = { level: 0, iv: [], ms: [], t0: 0, skip: 3, good: 0, left: new Map(), lone: [], changes: [], prevStart: 0, prevEnd: 0, cont: false };
    // a visit starts one level better than the one remembered, so a level reached on a bad day (or before a fix) is tried again
    try { const k = +localStorage.getItem("bm_q3d"); if (k > 1) V.q.level = Math.min(k - 1, V.levels.length - 1); } catch (e) { /* no storage */ }
    V.makeRenderer(V.levels[V.q.level][1]); V.renderer.setPixelRatio(V.levels[V.q.level][0]);
    V.setQuality = (lv, why) => {
      const Q = V.q, L = V.levels[lv]; if (!L || lv === Q.level) return;
      if (lv > Q.level) Q.left.set(Q.level, (Q.left.get(Q.level) || 0) + 1);
      Q.changes.push({ t: performance.now(), from: Q.level, to: lv, why }); if (Q.changes.length > 20) Q.changes.shift();
      Q.level = lv; Q.iv = []; Q.ms = []; Q.lone = []; Q.skip = 3; Q.good = 0; Q.t0 = 0;
      try { localStorage.setItem("bm_q3d", String(lv)); } catch (e) { /* no storage */ }
      if (L[1] !== V.aa) V.makeRenderer(L[1]);
      V.renderer.setPixelRatio(L[0]); if (V.w > 1) V.size(); V.request();
    };
    // one judgement: cost = how long a frame of continuous drawing took (ms)
    V.qJudge = (cost) => {
      const Q = V.q;
      if (cost > Q_SLOW) { Q.good = 0; if (Q.level < V.levels.length - 1) V.setQuality(Q.level + 1, `frames took ${Math.round(cost)} ms`); return; }
      const tries = Q.left.get(Q.level - 1) || 0;   // how often this visit left the level above for being slow
      if (cost < Q_QUICK && Q.level > 0 && tries < 2) { if (++Q.good >= (tries ? 10 : 3)) V.setQuality(Q.level - 1, `frames took ${Math.round(cost)} ms`); return; }
      Q.good = 0;
    };
    // after each render: only frames drawn one after another count (a camera turning, a unit moving), not a single redraw after a click.
    // The frame's cost is the longer of the time between two such renders and the render's own time (on some browsers the draw call waits for the chip).
    const med = (a) => a.slice().sort((x, y) => x - y)[a.length >> 1];
    V.qNote = (t0, t1) => {
      const Q = V.q, cont = Q.cont && t0 - Q.prevStart < 5000; Q.cont = false;
      // THE PAGE'S OWN SCRIPT TIME IS NOT THE CHIP'S (2026-12-19, the owner's recording): the gap between two renders holds whatever the page did in it (the marks
      // over the map, the panels: `busy`, told by the page through MapView.busy). Counted whole, a slow redraw of the marks (100 ms with a movement question open)
      // read as a slow chip and sent a quick chip down to pixel ratio 0.5. The frame's cost is the gap less the page's work.
      const busy = Q.busy || 0; Q.busy = 0;
      const iv = Math.max(0, t0 - Q.prevStart - busy); Q.prevStart = t0; Q.prevEnd = t1;
      if (document.hidden) return;
      if (Q.skip > 0) { Q.skip--; return; }                     // the first frames after a change load shaders and pictures again
      // A SINGLE REDRAW (a click, a question set up) says little about the chip, but when 36 of them each draw in under 10 ms the view tries the
      // level above, once a visit: while a question waits the view draws only now and then, and a low level would otherwise never be left
      // (the owner's third report, 2026-12-16: 44 fps waiting for him, still at the lowest level remembered from the slow session).
      if (!cont) { Q.lone.push(t1 - t0); if (Q.lone.length >= 12) { const c = med(Q.lone); Q.lone = []; if (c < Q_QUICK / 2 && Q.level > 0 && !Q.left.get(Q.level - 1)) V.qJudge(c); } return; }
      if (!Q.t0) Q.t0 = t0;
      Q.iv.push(iv); Q.ms.push(t1 - t0);
      if (Q.iv.length >= 24 || (Q.iv.length >= 6 && t1 - Q.t0 > 3000)) { const cost = Math.max(med(Q.iv), med(Q.ms)); Q.iv = []; Q.ms = []; Q.t0 = 0; V.qJudge(cost); }
    };
    V.qInfo = () => { const L = V.levels[V.q.level]; return { level: V.q.level, of: V.levels.length, ratio: L[0], aa: L[1], changes: V.q.changes.slice() }; };
    V.scene = new THREE.Scene(); V.camera = new THREE.PerspectiveCamera(40, 1, 1, 100000); V.ray = new THREE.Raycaster(); V.plane = new THREE.Plane(new THREE.Vector3(0, 1, 0), 0);
    V.scene.add(new THREE.AmbientLight(0xffffff, 0.62)); const dl = new THREE.DirectionalLight(0xffffff, 0.55); dl.position.set(-300, 600, -200); V.scene.add(dl);
    V.request = () => { if (V.pending || V.disposed) return; V.pending = true; if (V.q && performance.now() - V.q.prevEnd < 40) V.q.cont = true; requestAnimationFrame(() => { V.pending = false; if (!V.disposed) V.render(); }); };
    const fovOf = (p) => 6 + p * 0.5;
    // a point of the table (x, z board units, y up) on the screen, in host pixels; ok = in front of the camera
    V.P = (x, y, z, out) => { const o = out || {}, cam = V.camera, m = cam.matrixWorldInverse.elements, cp = cam.position;
      o.ok = m[2] * x + m[6] * y + m[10] * z + m[14] < -cam.near;   // the view-space depth, worked out in place (a vector was cloned for it)
      tmpV.set(x, y, z).project(cam); o.x = (tmpV.x * 0.5 + 0.5) * V.w; o.y = (1 - (tmpV.y * 0.5 + 0.5)) * V.h; o.d = Math.hypot(cp.x - x, cp.y - y, cp.z - z); return o; };
    // the point of the ground plane under a host pixel
    V.groundAt = (px, py) => { V.ray.setFromCamera({ x: (px / V.w) * 2 - 1, y: -(py / V.h) * 2 + 1 }, V.camera); const o = new THREE.Vector3(); return V.ray.ray.intersectPlane(V.plane, o) ? o : null; };
    // THE CAMERA'S SIGNATURE is compared number by number against the last one (no string is built): the page projects thousands of points a frame
    // (play_questions.js drawMap), each one asks for the camera first, and a 13-field string made each time was a large part of that cost
    // `ty` is the height the camera looks at (0 = the table): raised, the camera and its look go up together, level with the units in the air (THE FLYERS, below)
    V.applyCam = () => { const c = V.cam, I = V.ins, M = V.M, a = V.camNum || (V.camNum = new Array(13).fill(NaN));
      const n0 = c.tx, n1 = c.tz, n2 = c.yaw, n3 = c.tilt, n4 = c.dist, n5 = c.persp, n6 = V.w, n7 = V.h, n8 = M ? M.BW : -1, n9 = M ? M.BH : -1, n10 = I.l, n11 = I.r, n12 = I.t, n13 = I.b;
      if (a[0] === n0 && a[1] === n1 && a[2] === n2 && a[3] === n3 && a[4] === n4 && a[5] === n5 && a[6] === n6 && a[7] === n7 && a[8] === n8 && a[9] === n9 && a[10] === n10 && a[11] === n11 && a[12] === n12 && V.camB === n13 && V.camTy === c.ty) return;
      a[0] = n0; a[1] = n1; a[2] = n2; a[3] = n3; a[4] = n4; a[5] = n5; a[6] = n6; a[7] = n7; a[8] = n8; a[9] = n9; a[10] = n10; a[11] = n11; a[12] = n12; V.camB = n13; V.camTy = c.ty; V.camVer = (V.camVer || 0) + 1;
      const th = c.tilt * D2R, ps = c.yaw * D2R, cam = V.camera; cam.fov = fovOf(c.persp);
      cam.position.set(c.tx + Math.sin(th) * Math.sin(ps) * c.dist, c.ty + Math.cos(th) * c.dist, c.tz + Math.sin(th) * Math.cos(ps) * c.dist);
      if (c.tilt >= 0 && c.tilt <= 70) cam.up.set(-Math.sin(ps), 0, -Math.cos(ps)); else cam.up.set(-Math.cos(th) * Math.sin(ps), Math.sin(th), -Math.cos(th) * Math.cos(ps));   // past level (the free camera) the plain "up" would turn the picture over
      cam.lookAt(c.tx, c.ty, c.tz); cam.near = V.free ? Math.max(0.05, c.dist * 0.02) : Math.max(1, c.dist * 0.04); cam.far = c.dist * 10 + c.ty * 3 + (V.M ? Math.max(V.M.BW, V.M.BH) * 2 : 0); cam.aspect = V.w / V.h;
      // OVERLAY LAYOUT (the owner, 2026-11-26; INTEGRATION__UI_SYNC.md Section 14, A4): the panels cover the screen's sides (or top and bottom); the image
      // centre is moved to the middle of the clear area between them, so the camera's target sits there and taps still line up
      { const I = V.ins, dx = (I.l - I.r) / 2, dy = (I.t - I.b) / 2; if (dx || dy) cam.setViewOffset(V.w, V.h, -dx, -dy, V.w, V.h); else cam.clearViewOffset(); }
      cam.updateProjectionMatrix(); cam.updateMatrixWorld(); };
    V.fxTick = (tm) => { for (const f of V.fx || []) f(tm); };
    // lava, magma cracks and hazardous liquid move slowly: a light loop at 30 frames a second, only while there is something to move
    V.startAnim = () => { if (V.animOn || V.disposed) return; V.animOn = true; let last = 0; const loop = (now) => { if (V.disposed || !ST.fx || !(V.fx && V.fx.length)) { V.animOn = false; return; } if (now - last > 33 && !V.gesture && !V.pending && !document.hidden) { last = now; V.fxTick(now / 1000); V.draw(); } requestAnimationFrame(loop); }; requestAnimationFrame(loop); };
    V.size = () => { const r = host.getBoundingClientRect(); V.w = Math.max(10, r.width); V.h = Math.max(10, r.height); V.renderer.setSize(V.w, V.h, false); V.canvas.style.width = V.w + "px"; V.canvas.style.height = V.h + "px"; };
    // THE FREE CAMERA (the owner, 2026-12-25: "the camera should have an override button so you can get the shots you want, even if there is a chance the graphics break"; "Free camera would
    // also be an option in a live game"): V.free = no limits on where the camera goes, and nothing but the player's hand (and the orbit) moves it.
    // FROM BELOW THE GROUND IS GLASS (the owner, the same day: "Just let me look at it from below, make the ground and hex transparent"): the tiles, what stands on them and the figures' bases; the
    // units stay solid. Looked over before every picture, because both groups are built anew as units move. V.under: is the camera below the ground now?
    const glass = new Map(), gone = new Set();
    V.isUnder = () => { if (!V.M || !(V.free || V.cam.tilt > 90)) return false; const p = V.camera.position; let at = null, near = R * R; for (const h of V.M.list) { const d = (h.x - p.x) ** 2 + (h.z - p.z) ** 2; if (d < near) { near = d; at = h; } } return p.y < (at ? at.top : 0) + 0.5; };
    V.draw = () => { V.under = V.isUnder();
      if (!V.under) { if (glass.size + gone.size) { for (const [m, o] of glass) Object.assign(m, o); for (const o of gone) o.visible = true; glass.clear(); gone.clear(); } }
      else { const body = new Set(), clear = (o) => { if (!o.isMesh || body.has(o)) return; for (const m of [o.material].flat()) if (m.isShaderMaterial) { if (o.visible) { o.visible = false; gone.add(o); } } else if (!glass.has(m)) { glass.set(m, { transparent: m.transparent, opacity: m.opacity, depthWrite: m.depthWrite }); m.transparent = true; m.opacity = Math.min(m.opacity, 0.12); m.depthWrite = false; } };
        if (V.stat) V.stat.traverse(clear);
        for (const f of V.figs ? V.figs.values() : []) { for (const j of Object.values(f.J)) for (const o of j.children) body.add(o); f.root.traverse(clear); } }
      V.renderer.render(V.scene, V.camera); };
    // THE FREE CAMERA GOES ROUND WHAT IS SELECTED (the owner, 2026-12-25: "Free cam needs to pivot around the currently selected object. Its controls are harder to use then the
    // normal camera controls somehow"): turning, tilting, the orbit and (with a unit selected) the zoom move the camera about that unit, which stays where it is on the
    // screen; with nothing selected, about the ground in the middle of the view. Before, they turned about wherever the camera's own target had drifted to, often mid-air.
    V.selPoint = () => { const u = (V.unitList || []).find((x) => x.sel), h = u && V.hexOf(u.hex); if (!h) return null; const d = V.figShift && V.figShift(u.id);
      return { x: h.x + (d ? d.x : 0), y: h.top + (d ? d.y : 0) + V.baseH / 2, z: h.z + (d ? d.z : 0) }; };
    V.pivot = () => { V.applyCam(); const I = V.ins; return V.selPoint() || V.groundAt(I.l + (V.w - I.l - I.r) / 2, I.t + (V.h - I.t - I.b) / 2) || { x: V.cam.tx, y: V.cam.ty, z: V.cam.tz }; };
    // `change` turns or tilts the camera; the target is carried round the pivot with it (kept at the same place in the camera's own right, up and back)
    V.turnAbout = (P, change) => { V.applyCam(); const c = V.cam, m = V.camera.matrixWorld.elements, d = [c.tx - P.x, c.ty - P.y, c.tz - P.z], at = [0, 4, 8].map((i) => d[0] * m[i] + d[1] * m[i + 1] + d[2] * m[i + 2]);
      change(); V.applyCam(); const n = V.camera.matrixWorld.elements, back = (j) => at[0] * n[j] + at[1] * n[4 + j] + at[2] * n[8 + j]; c.tx = P.x + back(0); c.ty = P.y + back(1); c.tz = P.z + back(2); };
    // the free camera's turn and tilt: from straight down to (almost) straight up from below; past either end the picture would flip over
    V.freeTurn = (yaw, tilt) => V.turnAbout(V.pivot(), () => { V.cam.yaw = yaw; V.cam.tilt = Math.max(0, Math.min(178, tilt)); });
    // THE ORBIT (the owner, 2026-12-24: "Free orbit option for the camera"): the camera goes round what it looks at by itself, ORBIT degrees a second. Turning or moving it by hand stops it; the zoom does not
    const ORBIT = 12;
    V.setOrbit = (on) => { on = !!on; if (on === !!V.orbit) return; V.orbit = on; if (V.onOrbit) V.onOrbit(on); if (!on) return; const me = (V.orbitRun = {}); let last = performance.now();
      const step = (now) => { if (V.orbitRun !== me || !V.orbit || V.disposed) return; const yaw = (V.cam.yaw + ORBIT * Math.min(0.1, Math.max(0, now - last) / 1000)) % 360; if (V.free) V.freeTurn(yaw, V.cam.tilt); else V.cam.yaw = yaw; last = now; V.request(); requestAnimationFrame(step); }; requestAnimationFrame(step); };
    // the picture follows a hand that moved (dx, dy) pixels, whatever the camera looks at (the free camera may have no ground under the finger)
    const slide = (dx, dy) => { V.applyCam(); const c = V.cam, m = V.camera.matrixWorld.elements, k = 2 * c.dist * Math.tan(V.camera.fov * D2R / 2) / V.h, go = (i) => (-dx * m[i] + dy * m[4 + i]) * k; c.tx += go(0); c.ty += go(1); c.tz += go(2); };
    const clampT = () => { const c = V.cam; if (!V.M) return; if (V.free) { c.dist = Math.max(0.5, Math.min(20000, c.dist)); return; } c.tx = Math.max(-R, Math.min(V.M.BW + R, c.tx)); c.tz = Math.max(-R, Math.min(V.M.BH + R, c.tz)); c.tilt = Math.max(0, Math.min(70, c.tilt)); c.dist = Math.max(R * 5, Math.min(Math.max(V.M.BW, V.M.BH, V.flyTop()) * 4, c.dist)); c.ty = Math.max(0, Math.min(V.tyMax(), c.ty)); };

    // ---- THE FLYERS (the owner, 2026-12-23: "The bot decided to fly it's vtols higher then i can see easily"). The camera could only look at the table itself: a tap,
    // a pick and the playback turned it to the hex UNDER a unit, so a VTOL clear of a city's roofs (level 32 on the skyscraper maps) was above the picture, and
    // nothing could lift the camera to it. It now looks at the flyer, and can rise (`ty`). With nothing in the air all of it is as it was.
    // flyers(): the units in the air: {hex, x, z, y: the middle of the base, top}
    V.flyers = () => { if (V.flyKey === V.unitList && V.flyM === V.M && V.flyH === V.baseH) return V.flyL; V.flyKey = V.unitList; V.flyM = V.M; V.flyH = V.baseH; const lv = V.baseH / 2; V.flyL = [];
      for (const u of (V.M && V.unitList) || []) { const h = u.up > 0 && V.hexOf(u.hex); if (h) V.flyL.push({ hex: u.hex, x: h.x + R * (u.dx || 0), z: h.z + R * (u.dy || 0), y: h.top + lv * (u.up + (u.lv || 2) / 2), top: h.top + lv * (u.up + (u.lv || 2)) }); }
      return V.flyL; };
    V.flyTop = () => V.flyers().reduce((m, f) => Math.max(m, f.top), 0);
    V.tyMax = () => Math.max(V.maxTop || 0, V.flyTop()) + R * 6;
    // the height of what is at a hex: a flyer's over it, else the table's (as ever)
    V.heightAt = (label) => V.flyers().reduce((m, f) => (f.hex === label ? Math.max(m, f.y) : m), 0);
    // the height to look at (for the camera now in V.cam) that has the hex and the flyer over it in the clear area: the nearest to where the player put it
    // (V.handTy, 0 unless they raised it); both when they fit, else the flyer
    V.riseFor = (h) => {
      const c = V.cam, I = V.ins, o = {}, base = V.handTy || 0, fly = V.flyers().filter((f) => f.hex === h.l), m = Math.min(70, (V.h - I.t - I.b) * 0.16), step = R / 2, n = Math.ceil(V.tyMax() / step);
      const seen = (x, y, z) => { V.P(x, y, z, o); return o.ok && o.d > R * 4 && o.y > I.t + m && o.y < V.h - I.b - m && o.x > I.l && o.x < V.w - I.r; };
      for (const both of fly.length ? [true, false] : [true]) for (let i = 0; i <= n; i++) for (const s of i ? [1, -1] : [1]) {
        const ty = base + s * i * step; if (ty < 0 || ty > V.tyMax()) continue;
        c.ty = ty; V.applyCam(); if ((!both || seen(h.x, h.top, h.z)) && fly.every((f) => seen(f.x, f.top, f.z))) return ty; }
      return base; };

    // ---- fit the camera to a rectangle of the board (world units), leaving room for the info bar and the action cluster
  V.fitRegion = (x0, z0, x1, z1) => { const c = V.cam, I = V.ins, padT = I.t + Math.min(40, V.h * 0.08), padB = I.b + Math.min(40, V.h * 0.08), top = V.maxTop + R * 2.2, pts = [];
    for (const x of [x0, x1]) for (const z of [z0, z1]) for (const y of [V.bot, top]) pts.push([x, y, z]);
    // with flyers over it, the camera looks at the height that shows them and the ground from nearest
    const fly = V.flyers().filter((f) => f.top > R * 3 && f.x > x0 - R && f.x < x1 + R && f.z > z0 - R && f.z < z1 + R), up = fly.reduce((m, f) => Math.max(m, f.top), 0);
    for (const f of fly) for (const [dx, dz] of [[-R, 0], [R, 0], [0, -R], [0, R]]) pts.push([f.x + dx, f.top, f.z + dz]);
    c.tx = (x0 + x1) / 2; c.tz = (z0 + z1) / 2; c.ty = 0; V.handTy = 0; let d = 200; const o = {};
    const fits = () => { V.cam.dist = d; V.applyCam(); return pts.every((p) => { V.P(p[0], p[1], p[2], o); return o.ok && o.x > I.l + 6 && o.x < V.w - I.r - 6 && o.y > padT && o.y < V.h - padB; }); };
    let best = null; for (let i = 0; i <= (fly.length ? 6 : 0); i++) { c.ty = up * i / 8; d = 200; while (!fits() && d < 1e7) d *= 1.1; if (!best || d < best[0] * 0.99) best = [d, c.ty]; }
    [V.dist0, c.ty] = best; c.dist = best[0]; V.applyCam(); };

    V.fitAll = () => V.fitRegion(-R, -R, V.M.BW + R, V.M.BH + R);
    // THE CAMERA PANS, IT NEVER SNAPS (the owner, 2026-11-29, P18 camera item): a move to a new centre or framing glides there in a quarter of a second;
    // any touch of the camera by hand (pan, zoom, turn) stops the glide at once
    V.stopAnim = () => { if (V.camAnim) { cancelAnimationFrame(V.camAnim); V.camAnim = null; } };
    V.glide = (apply) => {
      const c = V.cam, keys = ["tx", "ty", "tz", "dist"], from = {}, to = {}; V.stopAnim(); keys.forEach((k) => { from[k] = c[k]; });
      apply(); keys.forEach((k) => { to[k] = c[k]; });
      if (keys.every((k) => Math.abs(to[k] - from[k]) < 1e-6) || !V.M) return;
      keys.forEach((k) => { c[k] = from[k]; });
      const t0 = performance.now(), D = 250;
      const step = (now) => { const p = Math.min(1, (now - t0) / D), e = 1 - Math.pow(1 - p, 3); keys.forEach((k) => { c[k] = from[k] + (to[k] - from[k]) * e; }); V.request(); V.camAnim = p < 1 ? requestAnimationFrame(step) : null; if (p >= 1) V.reframe(); };
      V.camAnim = requestAnimationFrame(step);
    };
    // a framing made before its flyers were there, or before they climbed, is made again, if nobody has moved the camera since: V.framed = {again, sig, top}
    V.reframe = () => { const F = V.framed; if (!F || !V.M || V.free || V.aim || V.camAnim || V.gesture) return; if (F.sig !== aimSig()) V.framed = null; else if (V.flyTop() > F.top + 1) F.again(); };

    // ---- the board and everything that stays still while the camera moves
  // RETIRE, DON'T DISPOSE AT ONCE (the owner's second report, 2026-12-16: a ~1 s draw after every rebuild, at any resolution): three.js deletes a
  // shader program as soon as no material uses it, so disposing the old board before the new one is drawn threw away every program the board
  // used and the next frame compiled them all again (slow on Windows graphics, ANGLE over Direct3D). A retired group leaves the scene now and is
  // disposed after the next draw, when the new materials hold the same programs. V.rebuilt() also tells the automatic quality not to judge by it.
  V.retire = (g) => { if (!g) return; if (g.parent) g.parent.remove(g); (V.retired = V.retired || []).push(g); if (V.retired.length > 12) V.disposeGroup(V.retired.shift()); };
  V.flushRetired = () => { if (!V.retired || !V.retired.length) return; const r = V.retired; V.retired = []; r.forEach(V.disposeGroup); };
  V.rebuilt = () => { V.rebuilds = (V.rebuilds || 0) + 1; if (V.q) V.q.skip = Math.max(V.q.skip, 2); };
  V.disposeGroup = (g) => { if (!g) return; g.traverse((o) => { if (o.geometry && !o.geometry.userData.keep) o.geometry.dispose(); if (o.material) (Array.isArray(o.material) ? o.material : [o.material]).forEach((m) => { if (m.map && m.map !== null && !Object.values(spriteTex).includes(m.map)) m.map.dispose(); m.dispose(); }); }); V.scene.remove(g); };
  V.buildStatic = () => {
    V.falls = null; V.clearDust && V.clearDust();   // a rebuilt board has nothing still falling
    V.retire(V.stat); V.rebuilt(); const g = (V.stat = new THREE.Group()); V.scene.add(g); const holo = ST.skin === "holo", HZh = R * 0.17 * ST.relief / 100, list = V.M.list; let bot = -R * 0.6;
    // water is an anti-hill: the ground lies below the level by the depth, the surface sits at the level
    const minT = Math.min(0, ...list.map((h) => (h.lev - h.water) * HZh)); bot = Math.min(bot, minT - R * 0.3);
    V.bot = bot; V.maxTop = 0; for (const h of list) { h.ground = (h.lev - h.water) * HZh; h.surf = h.lev * HZh; h.top = Math.max(bot + R * 0.2, h.ground); h.ov = h.water ? Math.max(h.surf, h.top) : h.top; if (h.top > V.maxTop) V.maxTop = h.top; }
    const apoR = R * SQ3 / 2, ramps = [], rampAt = new Map(), rampH = new Map();
    // the sides each road is drawn to (boardart.js `roadSides`), turned into this view's order of neighbours (nbrs: SE first)
    for (const h of list) { h.exits = []; if (!h.road) continue; const near = nbrs(h.l), beside = [0, 1, 2, 3, 4, 5].map((d) => { const o = V.M.hexes.get(near[(d + 4) % 6]); return !o ? undefined : o.road ? o.road.mask : false; });
      h.exits = BoardArt.roadSides(h.road.mask, beside).map((d) => (d + 4) % 6); }
    for (const h of list) { if (!h.road) continue; nbrs(h.l).forEach((n, i) => { const o = V.M.hexes.get(n); if (!o || !o.road || o.top <= h.top + 0.5) return; const step = o.top - h.top; if (step > HZh * 1.35 + 1) return; if (!(h.exits.includes(i) || o.exits.includes((i + 3) % 6))) return;
        const drop = ST.bevel ? R * 0.13 : 0, rise = step - drop, r = { L: h, H: o, i, step, rise, drop, len: Math.min(apoR * 0.9, Math.max(R * 0.3, rise)) }; ramps.push(r); rampAt.set(h.i + ":" + i, r); rampH.set(o.i + ":" + ((i + 3) % 6), r); }); }
    const D0 = R * 0.13, DI = R * 0.17; V.D0 = D0;
    for (const h of list) { h.mask = 0; if (ST.bevel) nbrs(h.l).forEach((n, i) => { const o = V.M.hexes.get(n); if (!o || o.top < h.top - 1) h.mask |= 1 << i; }); h.mask &= ~(h.noBevel || 0); }
    const cg = new THREE.CylinderGeometry(R, R, 1, 6, 1); cg.rotateY(Math.PI / 2); cg.clearGroups(); cg.addGroup(36, 18, 0); cg.addGroup(0, 36, 1);
    const gl = holo ? ST.glass / 100 : 0, solidMats = [new THREE.MeshLambertMaterial({ transparent: gl > 0, opacity: 1 - gl * 0.15 }), new THREE.MeshLambertMaterial({ transparent: gl > 0, opacity: 1 - gl * 0.7, depthWrite: gl < 0.45 })];
    const ghostMats = [new THREE.MeshLambertMaterial({ transparent: true, opacity: 0.26, depthWrite: false }), new THREE.MeshLambertMaterial({ transparent: true, opacity: 0.1, depthWrite: false })];
    V.tilesS = new THREE.InstancedMesh(cg, solidMats, list.length); V.tilesG = new THREE.InstancedMesh(cg, ghostMats, list.length); V.tilesG.renderOrder = 3; V.tilesS.frustumCulled = V.tilesG.frustumCulled = false;
    const tcol = (h) => { const L = (x) => new THREE.Color(x), c = L(lvCol(h.lev - h.water)); if (h.water) c.lerp(L(0x1d4f78), 0.55); else if (h.wet) c.lerp(L(0x3f7fb0), 0.35); if (h.sand) c.lerp(L(0xe4cd86), 0.8); if (h.swamp) c.lerp(L(0x4f6b4a), 0.65); if (h.mud) c.lerp(L(0x6b4a2f), 0.75); if (h.rubble) c.lerp(L(0x8d8a84), 0.6); if (h.rough) c.lerp(L(0x8a6f4d), 0.45); if (h.ice) c.lerp(L(0xcfeaf5), 0.8); if (h.snow) c.lerp(L(0xf2f6fa), 0.85); if (h.magma) c.lerp(L(h.magma >= 2 ? 0xc8420f : 0x3b2118), 0.85); if (h.haz) c.lerp(L(0x4a2a5e), 0.5); if (h.jungle) c.lerp(L(0x2f7a45), 0.4); if (holo) c.lerp(L(0x7fb5c8), 0.18); return c; };
    V.tileCol = list.map(tcol); g.add(V.tilesS, V.tilesG);
    V.tall = list.filter((h) => h.top > R * 0.3);
    // the cap of each tile: a thin slab whose top edge slopes down (a bevel) toward every lower neighbour; one shape per pattern of lower edges
    const capGeo = (mask) => { const a = R * SQ3 / 2, nrm = [], P = [], V0 = []; for (let i = 0; i < 6; i++) { const th = (60 * i + 30) * D2R; nrm.push([Math.cos(th), Math.sin(th)]); const tv = 60 * i * D2R; V0.push([R * Math.cos(tv), R * Math.sin(tv)]); }
      const off = (i) => ((mask >> i) & 1 ? DI : 0); for (let i = 0; i < 6; i++) { const j = (i + 5) % 6, a1 = nrm[j][0], b1 = nrm[j][1], c1 = a - off(j), a2 = nrm[i][0], b2 = nrm[i][1], c2 = a - off(i), det = a1 * b2 - a2 * b1; P.push([(c1 * b2 - c2 * b1) / det, (a1 * c2 - a2 * c1) / det]); }
      const g0 = [], g1 = [], nr0 = [], nr1 = []; const tri = (A, B, C, ex, pos, nor) => { let ux = B[0] - A[0], uy = B[1] - A[1], uz = B[2] - A[2], vx = C[0] - A[0], vy = C[1] - A[1], vz = C[2] - A[2], nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx; if (nx * ex[0] + ny * ex[1] + nz * ex[2] < 0) { [B, C] = [C, B]; nx = -nx; ny = -ny; nz = -nz; } const L = Math.hypot(nx, ny, nz) || 1; for (const p of [A, B, C]) { pos.push(p[0], p[1], p[2]); nor.push(nx / L, ny / L, nz / L); } };
      for (let i = 0; i < 6; i++) { const k = (i + 1) % 6; tri([0, 0, 0], [P[i][0], 0, P[i][1]], [P[k][0], 0, P[k][1]], [0, 1, 0], g0, nr0);
        const fl = (mask >> i) & 1, tgt = fl ? [g0, nr0] : [g1, nr1], ex = fl ? [nrm[i][0] * D0, DI, nrm[i][1] * D0] : [nrm[i][0], 0, nrm[i][1]], Pi = [P[i][0], 0, P[i][1]], Pk = [P[k][0], 0, P[k][1]], Vk = [V0[k][0], -D0, V0[k][1]], Vi = [V0[i][0], -D0, V0[i][1]];
        tri(Pi, Pk, Vk, ex, tgt[0], tgt[1]); tri(Pi, Vk, Vi, ex, tgt[0], tgt[1]); }
      const bgm = new THREE.BufferGeometry(), pos = g0.concat(g1), nor = nr0.concat(nr1); bgm.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3)); bgm.setAttribute("normal", new THREE.Float32BufferAttribute(nor, 3)); bgm.addGroup(0, g0.length / 3, 0); if (g1.length) bgm.addGroup(g0.length / 3, g1.length / 3, 1); return bgm; };
    V.caps = {}; const byMask = {}; for (const h of list) (byMask[h.mask] = byMask[h.mask] || []).push(h.i);
    for (const m in byMask) { const mesh = new THREE.InstancedMesh(capGeo(+m), solidMats, byMask[m].length); mesh.frustumCulled = false; mesh.userData.all = byMask[m]; g.add(mesh); V.caps[m] = mesh; }
    // terrain decals, merged by kind
    const dec = {}; const addFan = (k, h, s, off) => { s = Math.min(s, 0.84); const a = (dec[k] = dec[k] || []); const y = h.top + (off || 0.45); for (let i = 0; i < 6; i++) { const t0 = Math.PI / 3 * i, t1 = Math.PI / 3 * (i + 1); a.push(h.x, y, h.z, h.x + R * s * Math.cos(t0), y, h.z + R * s * Math.sin(t0), h.x + R * s * Math.cos(t1), y, h.z + R * s * Math.sin(t1)); } };
    for (const h of list) { if (h.woods) addFan("woods" + Math.min(3, h.woods), h, 0.82); if (h.jungle) addFan("jungle", h, 0.82); }
    const DM = { water1: [0x1e5ac8, 0.5], water2: [0x1e5ac8, 0.72], road: [0x6e6e6e, 0.7], pav: [0x6e6e6e, 0.55], rough: [0x5a3c1e, 0.4], magma: [0xe0480f, 0.85], haz: [0x8228aa, 0.7], jungle: [0x1f8a3d, 0.5], woods1: [0x3aa04a, 0.38], woods2: [0x0f5019, 0.55], woods3: [0x06300d, 0.72], bld: [0x3c3c46, 0.7] };
    for (const k in dec) { const bg = new THREE.BufferGeometry(); bg.setAttribute("position", new THREE.Float32BufferAttribute(dec[k], 3)); const m = new THREE.Mesh(bg, new THREE.MeshBasicMaterial({ color: DM[k][0], transparent: true, opacity: DM[k][1], depthWrite: false, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1 })); m.frustumCulled = false; m.renderOrder = 1; g.add(m); }
    // --- roads run through the hex to the edges they connect to; pavement is a slab with a curb where it ends
    const flat = (pos, ax, az, bx, bz, w, y, y1) => { if (y1 === undefined) y1 = y; let dx = bx - ax, dz = bz - az; const L = Math.hypot(dx, dz) || 1; dx /= L; dz /= L; const nx = -dz * w / 2, nz = dx * w / 2; pos.push(ax + nx, y, az + nz, ax - nx, y, az - nz, bx + nx, y1, bz + nz, ax - nx, y, az - nz, bx - nx, y1, bz - nz, bx + nx, y1, bz + nz); };
    const mkFlat = (pos, col, op, ro, extra) => { if (!pos.length) return null; const bg2 = new THREE.BufferGeometry(); bg2.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3)); const m = new THREE.Mesh(bg2, new THREE.MeshBasicMaterial(Object.assign({ color: col, transparent: op < 1, opacity: op, depthWrite: false, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 }, extra || {}))); m.frustumCulled = false; m.renderOrder = ro; g.add(m); return m; };
    const fanAt = (pos, h, k, y) => { for (let i = 0; i < 6; i++) { const t0 = Math.PI / 3 * i, t1 = Math.PI / 3 * (i + 1); pos.push(h.x, y, h.z, h.x + R * k * Math.cos(t0), y, h.z + R * k * Math.sin(t0), h.x + R * k * Math.cos(t1), y, h.z + R * k * Math.sin(t1)); } };
    const roadP = [], roadC = [], pavP = [], curbP = [], apo = R * SQ3 / 2, edgeMid = (h, i) => { const th = Math.PI / 3 * i + Math.PI / 6; return [h.x + Math.cos(th) * apo, h.z + Math.sin(th) * apo]; };
    for (const h of list) {
      if (h.pav) { const y = h.top + 0.7; fanAt(pavP, h, 0.96, y); nbrs(h.l).forEach((n, i) => { const o = V.M.hexes.get(n); if (o && o.pav) return; const t0 = Math.PI / 3 * i, t1 = Math.PI / 3 * (i + 1); flat(curbP, h.x + R * 0.9 * Math.cos(t0), h.z + R * 0.9 * Math.sin(t0), h.x + R * 0.9 * Math.cos(t1), h.z + R * 0.9 * Math.sin(t1), R * 0.07, y + 0.3); }); }
      if (h.road) { const y = h.top + 1.1;
        for (const i of h.exits) { const m = edgeMid(h, i), rp = rampAt.get(h.i + ":" + i);
          if (rp) { const th = Math.PI / 3 * i + Math.PI / 6, sx = m[0] - Math.cos(th) * rp.len, sz = m[1] - Math.sin(th) * rp.len, yh = rp.H.top - rp.drop + 1.1; flat(roadP, h.x, h.z, sx, sz, R * 0.34, y); flat(roadP, sx, sz, m[0], m[1], R * 0.34, y, yh); flat(roadC, h.x, h.z, sx, sz, R * 0.045, y + 0.25); flat(roadC, sx, sz, m[0], m[1], R * 0.045, y + 0.25, yh + 0.25); }
          else if (rampH.get(h.i + ":" + i)) { const rh = rampH.get(h.i + ":" + i), th = Math.PI / 3 * i + Math.PI / 6, sx = m[0] - Math.cos(th) * R * 0.17, sz = m[1] - Math.sin(th) * R * 0.17; flat(roadP, h.x, h.z, sx, sz, R * 0.34, y); flat(roadP, sx, sz, m[0], m[1], R * 0.34, y, y - rh.drop); flat(roadC, h.x, h.z, sx, sz, R * 0.045, y + 0.25); flat(roadC, sx, sz, m[0], m[1], R * 0.045, y + 0.25, y - rh.drop + 0.25); }
          else { flat(roadP, h.x, h.z, m[0], m[1], R * 0.34, y); flat(roadC, h.x, h.z, m[0], m[1], R * 0.045, y + 0.25); } } fanAt(roadP, h, 0.2, y); } }
    if (ramps.length) { const pos = [], nor = [], col = [], tri3 = (A, B, C, ex, c) => { let ux = B[0] - A[0], uy = B[1] - A[1], uz = B[2] - A[2], vx = C[0] - A[0], vy = C[1] - A[1], vz = C[2] - A[2], nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx; if (nx * ex[0] + ny * ex[1] + nz * ex[2] < 0) { [B, C] = [C, B]; nx = -nx; ny = -ny; nz = -nz; } const L2 = Math.hypot(nx, ny, nz) || 1; for (const q of [A, B, C]) { pos.push(q[0], q[1], q[2]); nor.push(nx / L2, ny / L2, nz / L2); col.push(c.r, c.g, c.b); } };
      for (const r of ramps) { const th = Math.PI / 3 * r.i + Math.PI / 6, nx = Math.cos(th), nz = Math.sin(th), tx = -nz, tz = nx, Mx = r.L.x + nx * apo, Mz = r.L.z + nz * apo, W = R * 0.55, yb = r.H.top - r.drop, ys = r.L.top + 0.2, c = V.tileCol[r.L.i], dk = c.clone().multiplyScalar(0.72);
        const A1 = [Mx + tx * W / 2, yb, Mz + tz * W / 2], A2 = [Mx - tx * W / 2, yb, Mz - tz * W / 2], S1 = [Mx - nx * r.len + tx * W / 2, ys, Mz - nz * r.len + tz * W / 2], S2 = [Mx - nx * r.len - tx * W / 2, ys, Mz - nz * r.len - tz * W / 2];
        tri3(A1, A2, S2, [0, 1, 0], c); tri3(A1, S2, S1, [0, 1, 0], c); tri3(A1, S1, [A1[0], ys, A1[2]], [tx, 0, tz], dk); tri3(A2, S2, [A2[0], ys, A2[2]], [-tx, 0, -tz], dk); }
      const rg = new THREE.BufferGeometry(); rg.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3)); rg.setAttribute("normal", new THREE.Float32BufferAttribute(nor, 3)); rg.setAttribute("color", new THREE.Float32BufferAttribute(col, 3)); const rm = new THREE.Mesh(rg, new THREE.MeshLambertMaterial({ vertexColors: true })); rm.frustumCulled = false; g.add(rm); }
    mkFlat(pavP, 0x6d7179, 0.92, 1); mkFlat(curbP, 0xb3b8c0, 0.95, 1); mkFlat(roadP, 0x4d5057, 0.96, 1); mkFlat(roadC, 0xd9c36a, 0.85, 1);
    // --- water: the ground sits below by the depth, a translucent surface at the level, light lines tying surface to ground
    const wP = { 1: [], 2: [], 3: [] }, tether = [], hazP = [], lavaP = [], crustP = [], crackP = [], hazRing = [];
    const postSeen = new Set(); const isW = (l) => { const o = V.M.hexes.get(l); return !!(o && o.water); };
    for (const h of list) { if (h.water) { const k = Math.min(3, h.water), y = h.surf, nb = nbrs(h.l); fanAt(wP[k], h, 0.995, y);
        for (let i = 0; i < 6; i++) { const t0 = Math.PI / 3 * i, t1 = Math.PI / 3 * (i + 1), x0 = h.x + R * Math.cos(t0), z0 = h.z + R * Math.sin(t0), x1 = h.x + R * Math.cos(t1), z1 = h.z + R * Math.sin(t1);
          if (!isW(nb[i])) tether.push(x0, y, z0, x1, y, z1);                                   // the shoreline, once
          if (!isW(nb[(i + 5) % 6]) || !isW(nb[i])) { const key = x0.toFixed(1) + "," + z0.toFixed(1); if (!postSeen.has(key)) { postSeen.add(key); tether.push(x0, h.top + 0.5, z0, x0, y, z0); } } } }
      if (h.magma >= 2) fanAt(lavaP, h, 0.97, h.top + 0.8); else if (h.magma === 1) { fanAt(crustP, h, 0.97, h.top + 0.8); for (let k = 0; k < 5; k++) { const an = hash(h.c * 3 + k, h.r) * 6.28, an2 = an + (hash(h.c, h.r * 3 + k) - 0.5) * 1.6; flat(crackP, h.x + Math.cos(an) * R * 0.1, h.z + Math.sin(an) * R * 0.1, h.x + Math.cos(an2) * R * 0.78, h.z + Math.sin(an2) * R * 0.78, R * 0.05, h.top + 1.2); } }
      if (h.haz) { const y = h.top + R * 0.07; fanAt(hazP, h, 0.97, y); for (let i = 0; i < 6; i++) { const t0 = Math.PI / 3 * i, t1 = Math.PI / 3 * (i + 1); hazRing.push(h.x + R * 0.97 * Math.cos(t0), y + 0.4, h.z + R * 0.97 * Math.sin(t0), h.x + R * 0.97 * Math.cos(t1), y + 0.4, h.z + R * 0.97 * Math.sin(t1)); } } }
    [1, 2, 3].forEach((k) => mkFlat(wP[k], 0x2c78dc, [0, 0.36, 0.5, 0.64][k], 2.4));
    const lineMesh = (pos, col, op, add = true) => { if (!pos.length) return null; const lg2 = new THREE.BufferGeometry(); lg2.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3)); const m = new THREE.LineSegments(lg2, new THREE.LineBasicMaterial({ color: col, transparent: true, opacity: op, blending: add ? THREE.AdditiveBlending : THREE.NormalBlending, depthWrite: false })); m.frustumCulled = false; m.renderOrder = 2.6; g.add(m); return m; };
    lineMesh(tether, 0xe4f1ff, 0.3, false); lineMesh(hazRing, 0xe3a8ff, 0.8);
    V.fx = []; const lavaM = mkFlat(lavaP, 0xff6a1a, 0.92, 1), crustM = mkFlat(crustP, 0x2a1610, 0.93, 1), crackM = mkFlat(crackP, 0xff7a22, 0.9, 1), hazM = mkFlat(hazP, 0xa545d8, 0.62, 2.4);
    if (lavaM) V.fx.push((tm) => { const k = 0.5 + 0.5 * Math.sin(tm * 1.6); lavaM.material.color.setRGB(1, 0.32 + 0.28 * k, 0.06); });
    if (crackM) V.fx.push((tm) => { crackM.material.opacity = 0.55 + 0.45 * (0.5 + 0.5 * Math.sin(tm * 2.1)); });
    if (hazM) V.fx.push((tm) => { hazM.material.opacity = 0.55 + 0.12 * Math.sin(tm * 1.3); });
    // hex grid lines on the tile tops
    const lp = [], lpw = [], gridAt = new Map(); for (const h of list) if (!h.water) { gridAt.set(h.i, gridAt.size * 36); } for (const h of list) for (let i = 0; i < 6; i++) { const a = Math.PI / 3 * i, b = Math.PI / 3 * (i + 1); const yy = (h.water ? h.surf : h.top) + 0.3 - (!h.water && (h.mask >> i) & 1 ? D0 : 0); (h.water ? lpw : lp).push(h.x + R * Math.cos(a), yy, h.z + R * Math.sin(a), h.x + R * Math.cos(b), yy, h.z + R * Math.sin(b)); }
    const lg = new THREE.BufferGeometry(); lg.setAttribute("position", new THREE.Float32BufferAttribute(lp, 3)); const lines = new THREE.LineSegments(lg, new THREE.LineBasicMaterial(holo ? { color: 0xa8cfdc, transparent: true, opacity: 0.34, blending: THREE.AdditiveBlending, depthWrite: false } : { color: 0x000000, transparent: true, opacity: 0.3, depthWrite: false })); lines.frustumCulled = false; lines.renderOrder = 2; g.add(lines); V.gridLines = { line: lines, at: gridAt, y0: lp.slice() }; V.gridMat = lines.material; V.gridOp0 = lines.material.opacity; lineMesh(lpw, 0xcfe6ff, 0.07, false);
    // standing props: a group of their own inside the board, so a unit moving onto or off a wooded hex rebuilds only them (V.buildProps)
    const HZt = Math.max(R * 0.12, HZh); V.propCtx = { list, HZh, gl }; V.props = null; V.buildProps();
    // effects: fire and smoke move slowly (a low-poly flicker, a drifting fade); mines and a lost limb are flat symbols laid on the hex
    const symTex = (key, draw) => { if (spriteTex[key]) return spriteTex[key]; const cv2 = document.createElement("canvas"); cv2.width = cv2.height = 128; draw(cv2.getContext("2d")); const tx = new THREE.CanvasTexture(cv2); spriteTex[key] = tx; return tx; };   // drawn once, kept across rebuilds
    const mineTex = symTex("_mine", (c2) => { c2.fillStyle = "rgba(200,40,40,.22)"; c2.beginPath(); c2.arc(64, 64, 60, 0, 7); c2.fill(); c2.strokeStyle = "#ff5a4a"; c2.lineWidth = 6; c2.setLineDash([14, 9]); c2.beginPath(); c2.arc(64, 64, 58, 0, 7); c2.stroke(); c2.setLineDash([]); for (const [x, y] of [[44, 50], [84, 48], [64, 84]]) { c2.fillStyle = "#15171b"; c2.beginPath(); c2.arc(x, y, 15, 0, 7); c2.fill(); c2.strokeStyle = "#15171b"; c2.lineWidth = 4; for (let k = 0; k < 8; k++) { const a2 = k * Math.PI / 4; c2.beginPath(); c2.moveTo(x + Math.cos(a2) * 15, y + Math.sin(a2) * 15); c2.lineTo(x + Math.cos(a2) * 22, y + Math.sin(a2) * 22); c2.stroke(); } c2.fillStyle = "#ff4b3a"; c2.beginPath(); c2.arc(x, y, 6, 0, 7); c2.fill(); } });
    const limbTex = symTex("_limb", (c2) => { c2.fillStyle = "rgba(16,18,22,.9)"; c2.beginPath(); c2.arc(64, 64, 58, 0, 7); c2.fill(); c2.strokeStyle = "#ffb000"; c2.lineWidth = 7; c2.stroke(); c2.fillStyle = "#ffb000"; c2.beginPath(); c2.moveTo(34, 86); c2.lineTo(62, 58); c2.lineTo(74, 70); c2.lineTo(46, 98); c2.closePath(); c2.fill(); c2.beginPath(); c2.moveTo(70, 52); c2.lineTo(96, 40); c2.lineTo(100, 52); c2.lineTo(80, 66); c2.closePath(); c2.fill(); c2.strokeStyle = "#ffe08a"; c2.lineWidth = 4; c2.beginPath(); c2.moveTo(58, 42); c2.lineTo(66, 54); c2.lineTo(58, 60); c2.lineTo(66, 70); c2.stroke(); });
    const flameG = new THREE.ConeGeometry(1, 1, 5); flameG.translate(0, 0.5, 0); const puffG = new THREE.IcosahedronGeometry(1, 1);
    for (const h of list) {
      if (h.fire) { const glow = []; fanAt(glow, h, 0.8, h.top + 0.9); mkFlat(glow, 0xff5a14, 0.4, 5);
        [[0, 0.24, 0xe8420e, 0.17, 0.9], [2.1, 0.24, 0xf0560f, 0.15, 0.8], [4.2, 0.22, 0xf26a14, 0.14, 0.75], [1, 0, 0xffa11e, 0.12, 0.6], [3.4, 0.12, 0xffd23a, 0.09, 0.45]].forEach(([an, rad, col, rr, hh], k) => { const m = new THREE.Mesh(flameG, new THREE.MeshBasicMaterial({ color: col, transparent: true, opacity: 0.92, depthWrite: false })); m.renderOrder = 6; g.add(m); const ph = hash(h.c + k, h.r) * 6.28;
          V.fx.push((tm) => { m.position.set(h.x + Math.cos(an) * R * rad, h.top, h.z + Math.sin(an) * R * rad); const f = 0.78 + 0.3 * Math.sin(tm * 6.5 + ph) + 0.1 * Math.sin(tm * 11 + ph * 2); m.scale.set(R * rr * (1.05 - 0.15 * f), HZt * (hh / 0.9) * 1.15 * f, R * rr * (1.05 - 0.15 * f)); m.rotation.z = 0.14 * Math.sin(tm * 3 + ph); m.rotation.y = tm * 1.2 + ph; }); }); }
      if (h.smoke) { const heavy = h.smoke >= 2, n = heavy ? 8 : 4, cap = 2 * HZt; for (let k = 0; k < n; k++) { const m = new THREE.Mesh(puffG, new THREE.MeshBasicMaterial({ color: heavy ? 0x6f747c : 0x9ea4ac, transparent: true, opacity: 0, depthWrite: false })); m.renderOrder = 7; g.add(m); const ol = new THREE.Mesh(puffG, new THREE.MeshBasicMaterial({ color: heavy ? 0x2c3036 : 0x4b5560, side: THREE.BackSide, transparent: true, opacity: 0, depthWrite: false })); ol.renderOrder = 7; g.add(ol); const ph = k / n + hash(h.c, k) * 0.1;   // ol: a dark rim round the puff (a back-facing copy a little larger), stronger on light smoke
          V.fx.push((tm) => { const f = (tm * 0.1 + ph) % 1, s2 = R * (0.3 + 0.2 * f) * (heavy ? 1.2 : 1); m.position.set(h.x + Math.sin(tm * 0.5 + ph * 9) * R * 0.2 + f * R * 0.25 + (k % 2 ? 0.2 : -0.15) * R, h.top + s2 * 0.45 + f * Math.max(0, cap - s2 * 1.3), h.z + Math.cos(tm * 0.4 + ph * 7) * R * 0.18); m.scale.set(s2, s2 * 0.7, s2); m.material.opacity = (heavy ? 0.82 : 0.55) * Math.min(1, 3.2 * Math.sin(Math.PI * f)) * (0.8 + 0.2 * Math.sin(tm * 1.7 + ph * 11)); ol.position.copy(m.position); ol.scale.copy(m.scale).multiplyScalar(heavy ? 1.06 : 1.08); ol.material.opacity = Math.min(1, m.material.opacity * (heavy ? 0.8 : 1.1)); }); } }
      if (h.haz) for (let k = 0; k < 3; k++) { const m = new THREE.Mesh(puffG, new THREE.MeshBasicMaterial({ color: 0xe1a6ff, transparent: true, opacity: 0.7, depthWrite: false })); m.renderOrder = 7; g.add(m); const ph = hash(h.c + k, h.r) * 6.28; V.fx.push((tm) => { const f = (tm * 0.35 + ph) % 1; m.position.set(h.x + Math.cos(ph * 3 + k * 2) * R * 0.45, h.top + R * 0.07 + f * R * 0.35, h.z + Math.sin(ph * 5 + k) * R * 0.4); const s2 = R * 0.07 * (1 - 0.4 * f); m.scale.set(s2, s2, s2); m.material.opacity = 0.75 * (1 - f); }); }
      if (h.mines) { const m = new THREE.Mesh(new THREE.PlaneGeometry(R * 1.6, R * 1.6), new THREE.MeshBasicMaterial({ map: mineTex, transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -3, polygonOffsetUnits: -3 })); m.rotation.x = -Math.PI / 2; m.position.set(h.x, h.top + 1.4, h.z); m.renderOrder = 6; g.add(m); }
      if (h.limb) { const m = new THREE.Mesh(new THREE.PlaneGeometry(R * 0.55, R * 0.55), new THREE.MeshBasicMaterial({ map: limbTex, transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -3, polygonOffsetUnits: -3 })); m.rotation.x = -Math.PI / 2; m.position.set(h.x + R * 0.52, h.top + 1.6, h.z - R * 0.42); m.renderOrder = 6; g.add(m); } }
    // the floor
    const ext = Math.max(V.M.BW, V.M.BH), fkey = holo ? "_floor1" : "_floor0"; let ft = spriteTex[fkey];   // the floor's picture is drawn once a look, kept across rebuilds
    if (!ft) { const fl = document.createElement("canvas"); fl.width = fl.height = 256; const f2 = fl.getContext("2d");
    if (holo) { f2.fillStyle = "rgba(0,0,0,0)"; f2.clearRect(0, 0, 256, 256); f2.strokeStyle = "rgba(120,200,230,.28)"; f2.lineWidth = 2; f2.strokeRect(1, 1, 254, 254); f2.strokeStyle = "rgba(120,200,230,.1)"; f2.lineWidth = 1; for (let i = 64; i < 256; i += 64) { f2.beginPath(); f2.moveTo(i, 0); f2.lineTo(i, 256); f2.moveTo(0, i); f2.lineTo(256, i); f2.stroke(); } }
    else { for (let y = 0; y < 256; y += 32) { f2.fillStyle = ["#6b4a30", "#5a3d27", "#74533a", "#62432b"][(y / 32) % 4]; f2.fillRect(0, y, 256, 32); f2.fillStyle = "rgba(0,0,0,.45)"; f2.fillRect(0, y, 256, 2); for (let k = 0; k < 40; k++) { f2.fillStyle = `rgba(0,0,0,${0.03 + 0.05 * Math.random()})`; f2.fillRect(Math.random() * 256, y + 3 + Math.random() * 27, 20 + Math.random() * 60, 1); } } }
    ft = spriteTex[fkey] = new THREE.CanvasTexture(fl); ft.wrapS = ft.wrapT = THREE.RepeatWrapping; }
    const fs = ext * 5, rep = fs / (holo ? 190 : 260); ft.repeat.set(rep, rep);
    const floor = new THREE.Mesh(new THREE.PlaneGeometry(fs, fs), holo ? new THREE.MeshBasicMaterial({ map: ft, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending }) : new THREE.MeshLambertMaterial({ map: ft })); floor.rotation.x = -Math.PI / 2; floor.position.set(V.M.BW / 2, bot - R * 0.35, V.M.BH / 2); floor.renderOrder = 0; g.add(floor);
    if (holo) { const rim = [[-R, -R], [V.M.BW + R, -R], [V.M.BW + R, V.M.BH + R], [-R, V.M.BH + R]], rp = []; for (let i = 0; i < 4; i++) { const a = rim[i], b = rim[(i + 1) % 4]; rp.push(a[0], bot - R * 0.3, a[1], b[0], bot - R * 0.3, b[1]); } const rg = new THREE.BufferGeometry(); rg.setAttribute("position", new THREE.Float32BufferAttribute(rp, 3)); g.add(new THREE.LineSegments(rg, new THREE.LineBasicMaterial({ color: 0x8fe0ff, transparent: true, opacity: 0.8, blending: THREE.AdditiveBlending }))); }
    else { const sl = new THREE.Mesh(new THREE.BoxGeometry(V.M.BW + 2 * R * 0.55, R * 0.3, V.M.BH + 2 * R * 0.55), new THREE.MeshLambertMaterial({ color: 0x3b4a3a })); sl.position.set(V.M.BW / 2, bot - R * 0.15, V.M.BH / 2); g.add(sl); }
    V.ghostKey = "#"; V.applyGhost(new Set()); V.fxTick(1.3); if (ST.fx) V.startAnim();
  };
  // the standing props (trees, jungle, rocks, rubble, dunes, buildings): where a hex holds a unit they stand in a ring around its edge (V.occupied),
  // so they are rebuilt when units move, but nothing else of the board is (the owner's report 2026-12-16: a whole-board rebuild on every move cost ~1 s a frame)
  V.buildProps = () => {
    if (V.props) V.retire(V.props); const g = (V.props = new THREE.Group()); V.stat.add(g); const { list, HZh, gl } = V.propCtx; V.rebuilt();
    // standing props, instanced; each knows its hex so a tile that fades to glass takes them with it
    V.propSets = []; const addProps = (geo, mat, items) => { if (!items.length) return; const mesh = new THREE.InstancedMesh(geo, mat, items.length); mesh.frustumCulled = false; g.add(mesh); V.propSets.push({ mesh, items }); return mesh; };
    const occ = (V.occupied || new Set()), HZt = Math.max(R * 0.12, HZh), Cc = (x) => new THREE.Color(x);
    if (ST.props) {
      const coneG = new THREE.ConeGeometry(1, 1, 7); coneG.translate(0, 0.5, 0); const domeG = new THREE.SphereGeometry(1, 9, 7), rockG = new THREE.DodecahedronGeometry(1, 0), prismG = new THREE.CylinderGeometry(R * 1.012, R * 1.012, 1, 6); prismG.rotateY(Math.PI / 2); prismG.translate(0, 0.5, 0); const plateG = new THREE.CylinderGeometry(R * 0.97, R * 1.012, 1, 6); plateG.rotateY(Math.PI / 2); plateG.translate(0, 0.5, 0);
      const postG = new THREE.BoxGeometry(1, 1, 1); postG.translate(0, 0.5, 0);   // (stands on its foot: nothing of a building rises above the roof a unit stands on)
      const pitchG = new THREE.ConeGeometry(R * 1.012, 1, 6); pitchG.rotateY(Math.PI / 2); pitchG.translate(0, 0.5, 0); const skirtG = new THREE.CylinderGeometry(R * 1.02, R * 1.16, 1, 6); skirtG.rotateY(Math.PI / 2); skirtG.translate(0, 0.5, 0);
      const trunkG = new THREE.CylinderGeometry(1, 1, 1, 6); trunkG.translate(0, 0.5, 0); const vineG = new THREE.CylinderGeometry(1, 1, 1, 4); vineG.translate(0, -0.5, 0); const boxG = new THREE.BoxGeometry(1, 1, 1), trunkC = Cc(0x5a3f28), vineC = Cc(0x1f6a33), girderC = [0x6e4b3a, 0x7d5642, 0x5c4538].map(Cc), jungP2 = [0x4fc765, 0x62d977, 0x3fb950].map(Cc);
      const treeP = [null, [0x56ad63, 0x6cc07a, 0x48985a], [0x1f5a2b, 0x2c7a3b, 0x17481f], [0x0f3a16, 0x16521f, 0x0b2c11]].map((q) => q && q.map(Cc)), jungP = [0x2f9e44, 0x3fb950, 0x1f8a3d].map(Cc), rockP = [0x8b7d6b, 0x7a6e5f, 0x9a8f80].map(Cc), rubP = [0x9a9892, 0x85837e, 0xaaa8a2].map(Cc), duneP = [0xdcc27a, 0xcfb56c].map(Cc);
      const trees = [], domes = [], rocks = [], blds = [], plates = [], wins = [], bands = [], trunks = [], vines = [], slabs = [], girders = [], pitches = [], skirts = [], posts = [], ringAt = (h, n, k, rad) => { const an = k * (2 * Math.PI / n) + 0.5 + hash(h.c, k) * 0.2; return [h.x + Math.cos(an) * R * rad, h.z + Math.sin(an) * R * rad]; };
      const addTree = (h, x, z, rr, hh, wl, shade, k) => { const col = treeP[wl][Math.floor(shade * 3)], round = ST.trees === "round" || (ST.trees === "mixed" && hash(h.c * 5 + k, h.r + 2) > 0.5);
        if (!round) { trees.push({ h, x, y: h.top, z, sx: rr, sy: hh, sz: rr, col }); return; }
        const tr = hh * 0.42, br = rr * 1.2; trunks.push({ h, x, y: h.top, z, sx: R * 0.04, sy: tr, sz: R * 0.04, col: trunkC }); domes.push({ h, x, y: h.top + tr + br * 0.85, z, sx: br, sy: br * 1.05, sz: br, col }); };
      for (const h of list) { const isOcc = occ.has(h.l);
        if (h.woods) { const lv = Math.max(1, h.foliage || 2), th = Math.max(R * 0.4, lv * HZt), wl = Math.min(3, h.woods), nT = [0, 2, 3, 4][wl];
          if (isOcc) { const nr = [0, 4, 6, 7][wl]; for (let k = 0; k < nr; k++) { const sm = wl === 1 && k % 2 ? 0.72 : 1, p = ringAt(h, nr, k, 0.84), rr = R * 0.17 * sm; addTree(h, p[0], p[1], rr, th * sm * (0.9 + 0.2 * hash(h.r, k)), wl, hash(h.c + k, h.r * 3), k); } }
          else for (let k = 0; k < nT; k++) { const base = wl === 1 ? [[-0.24, 0.06], [0.28, -0.1]][k] : [Math.cos(k * 2.1 + h.c) * 0.38, Math.sin(k * 1.7 + h.r) * 0.34], sm = wl === 1 && k === 1 ? 0.68 : 1, rr = R * (wl === 1 ? 0.2 : 0.21 + 0.03 * wl) * sm; addTree(h, h.x + base[0] * R, h.z + base[1] * R, rr, th * sm * (wl === 1 ? 1 : 0.85 + 0.3 * hash(h.c * 7 + k, h.r)), wl, hash(h.c + k, h.r * 3), k); } }
        if (h.jungle) { const wl = Math.min(3, h.jungle), n = [0, 3, 4, 5][wl], th = Math.max(R * 0.45, Math.max(1, h.foliage || 2) * HZt) * 0.85;
          for (let k = 0; k < n; k++) { const p = isOcc ? ringAt(h, n + 1, k, 0.84) : [h.x + Math.cos(k * 2.3 + h.c) * R * 0.4, h.z + Math.sin(k * 1.9 + h.r) * R * 0.36], rr = R * (isOcc ? 0.15 : 0.25 + 0.03 * wl), tr = th * 0.5, tw = R * (isOcc ? 0.03 : 0.045);
            trunks.push({ h, x: p[0], y: h.top, z: p[1], sx: tw, sy: tr, sz: tw, col: trunkC });
            domes.push({ h, x: p[0], y: h.top + tr, z: p[1], sx: rr, sy: rr * 0.55, sz: rr, col: jungP[k % 3] });                       // the lower canopy
            domes.push({ h, x: p[0] + rr * 0.1, y: h.top + tr + rr * 0.5, z: p[1], sx: rr * 0.66, sy: rr * 0.5, sz: rr * 0.66, col: jungP2[k % 3] }); // the upper canopy
            if (!isOcc) for (let v = 0; v < 4; v++) { const an = v * 1.57 + k; vines.push({ h, x: p[0] + Math.cos(an) * rr * 0.88, y: h.top + tr - rr * 0.05, z: p[1] + Math.sin(an) * rr * 0.88, sx: R * 0.012, sy: tr * (0.5 + 0.3 * hash(k, v)), sz: R * 0.012, col: vineC }); } } }
        if (h.rough) { const n = isOcc ? 5 : 4;
          for (let k = 0; k < n; k++) { const p = isOcc ? ringAt(h, n, k, 0.84) : [h.x + Math.cos(k * 2.4 + h.c) * R * (0.2 + 0.4 * hash(h.c, k)), h.z + Math.sin(k * 1.7 + h.r) * R * (0.2 + 0.4 * hash(h.r, k + 3))], rr = R * (isOcc ? 0.07 : 0.085 + 0.05 * hash(h.c + k, h.r)); rocks.push({ h, x: p[0], y: h.top + rr * 0.25, z: p[1], sx: rr * 1.15, sy: rr * 0.85, sz: rr, ry: hash(k, h.c) * 6.28, col: rockP[k % 3] }); } }
        if (h.rubble) { const n = isOcc ? 5 : 6;
          for (let k = 0; k < n; k++) { const p = isOcc ? ringAt(h, n, k, 0.84) : [h.x + Math.cos(k * 2.4 + h.c) * R * (0.15 + 0.42 * hash(h.c, k)), h.z + Math.sin(k * 1.7 + h.r) * R * (0.15 + 0.4 * hash(h.r, k + 3))], rr = R * (isOcc ? 0.09 : 0.13 + 0.07 * hash(h.c + k, h.r));
            if (k % 2 === 0 || isOcc) rocks.push({ h, x: p[0], y: h.top + rr * 0.35, z: p[1], sx: rr * 1.2, sy: rr * 0.8, sz: rr, ry: hash(k, h.c) * 6.28, col: rubP[k % 3] });
            else slabs.push({ h, x: p[0], y: h.top + rr * 0.4, z: p[1], sx: rr * 2.0, sy: rr * 0.38, sz: rr * 1.5, ry: hash(h.r, k) * 6.28, rz: (hash(k, h.r) - 0.5) * 0.7, col: rubP[(k + 1) % 3] }); }
          if (!isOcc && hash(h.c * 3, h.r * 7) > 0.45) { const gl = R * (0.55 + 0.25 * hash(h.r, h.c)); girders.push({ h, x: h.x + R * 0.05, y: h.top + R * 0.2, z: h.z - R * 0.05, sx: gl, sy: R * 0.045, sz: R * 0.06, ry: hash(h.c, h.r) * 6.28, rz: 0.3 + 0.3 * hash(h.r, h.c + 1), col: girderC[(h.c + h.r) % 3] }); } }
        if (h.sand && !isOcc) for (let k = 0; k < 2; k++) rocks.push({ h, x: h.x + (k ? 0.26 : -0.22) * R, y: h.top, z: h.z + (k ? -0.12 : 0.14) * R, sx: R * 0.36, sy: R * 0.1, sz: R * 0.2, ry: 0.5 + k, col: duneP[k] });
        if (h.bld) { // its walls stand just outside the hex's own column (which reaches the roof), so the class is what is seen
          const k = BLD_LOOK[h.bld.cls] || BLD_LOOK.medium, W = R * 1.012, bh = Math.max(R * 0.4, Math.max(1, h.bld.h) * HZt), by = h.top - bh; h.bh = bh;
          blds.push({ h, x: h.x, y: by, z: h.z, sx: 1, sy: bh, sz: 1, col: Cc(k.wall) });
          if (k.pitch) pitches.push({ h, x: h.x, y: h.top, z: h.z, sx: 1, sy: R * k.pitch, sz: 1, col: Cc(k.roof) });
          else plates.push({ h, x: h.x, y: h.top, z: h.z, sx: 1, sy: R * 0.06, sz: 1, col: Cc(k.roof) });
          if (k.skirt) skirts.push({ h, x: h.x, y: by, z: h.z, sx: 1, sy: bh * k.skirt, sz: 1, col: Cc(k.wall).multiplyScalar(0.8) });
          if (k.post) for (let i = 0; i < 6; i++) { const t = Math.PI / 3 * i, w = R * k.post; posts.push({ h, x: h.x + W * Math.cos(t), y: by, z: h.z + W * Math.sin(t), sx: w, sy: bh, sz: w, ry: -t, col: Cc(k.wall).multiplyScalar(0.72) }); }
          const rows = Math.max(1, Math.floor(bh / HZt)), nbb = nbrs(h.l); for (let i = 0; i < 6; i++) { const nb2 = V.M.hexes.get(nbb[i]); // a neighbouring building hides the part of this wall it covers (its body runs from its roof down by its height); the rest of the face, above a lower roof or below a raised floor, is open air and gets windows (the owner, 2026-12-19: "Build it now", the tall-window fix)
            const covLo = nb2 && nb2.bld ? nb2.top - Math.max(R * 0.4, Math.max(1, nb2.bld.h) * HZt) : 0, covHi = nb2 && nb2.bld ? nb2.top : -1, covered = (yy) => yy > covLo - 0.01 && yy < covHi + 0.01; const th = Math.PI / 3 * i + Math.PI / 6, nx = Math.cos(th), nz = Math.sin(th), tx = -nz, tz = nx, rr0 = W * SQ3 / 2 + 0.3;
            for (let rw = 0; rw < rows; rw++) { if (covered(by + (rw + 0.5) * HZt)) continue; for (let cl = 0; cl < k.cols; cl++) { const off = (cl - (k.cols - 1) / 2) * R * (k.cols > 2 ? 0.28 : 0.46), lit = hash(h.c * 13 + i * 5 + rw, h.r * 7 + cl * 2 - 1) > 0.82; wins.push({ h, x: h.x + nx * rr0 + tx * off, y: by + (rw + 0.5) * HZt, z: h.z + nz * rr0 + tz * off, sx: R * k.ww, sy: HZt * k.wh, sz: 0.9, ry: -(th + Math.PI / 2), col: lit ? Cc(0xf2d27a) : Cc(0x1c2a3a) }); } }
            if (k.band != null) for (let n = 1; n < rows; n++) if (!covered(by + n * HZt)) bands.push({ h, x: h.x + nx * rr0, y: by + n * HZt - R * 0.02, z: h.z + nz * rr0, sx: W, sy: R * 0.04, sz: 1.3, ry: -(th + Math.PI / 2), col: Cc(k.band) });
            if (k.lip && !covered(h.top - R * k.lip / 2)) bands.push({ h, x: h.x + nx * rr0, y: h.top - R * k.lip / 2, z: h.z + nz * rr0, sx: W * 1.04, sy: R * k.lip, sz: R * 0.1, ry: -(th + Math.PI / 2), col: Cc(k.wall).multiplyScalar(0.6) }); } } }
      addProps(coneG, new THREE.MeshLambertMaterial({}), trees); addProps(trunkG, new THREE.MeshLambertMaterial({}), trunks); addProps(vineG, new THREE.MeshLambertMaterial({}), vines); addProps(boxG, new THREE.MeshPhongMaterial({ flatShading: true, shininess: 0, specular: 0x000000 }), slabs); addProps(boxG, new THREE.MeshPhongMaterial({ flatShading: true, shininess: 0, specular: 0x000000 }), girders); addProps(domeG, new THREE.MeshLambertMaterial({}), domes); addProps(rockG, new THREE.MeshPhongMaterial({ flatShading: true, shininess: 0, specular: 0x000000 }), rocks);
      addProps(prismG, new THREE.MeshLambertMaterial({ transparent: gl > 0, opacity: 1 - gl * 0.25 }), blds);
      addProps(plateG, new THREE.MeshLambertMaterial({}), plates); addProps(boxG, new THREE.MeshBasicMaterial({}), wins); addProps(boxG, new THREE.MeshLambertMaterial({}), bands);
      addProps(pitchG, new THREE.MeshLambertMaterial({}), pitches); addProps(skirtG, new THREE.MeshLambertMaterial({}), skirts); addProps(postG, new THREE.MeshLambertMaterial({}), posts);
      V.bldEdges = null; const be = [], beAt = new Map(); for (const b of blds) { const y = b.y + b.sy + 0.4, h = b.h; beAt.set(h.i, be.length); for (let i = 0; i < 6; i++) { const t0 = Math.PI / 3 * i, t1 = Math.PI / 3 * (i + 1); be.push(h.x + R * 1.012 * Math.cos(t0), y, h.z + R * 1.012 * Math.sin(t0), h.x + R * 1.012 * Math.cos(t1), y, h.z + R * 1.012 * Math.sin(t1)); } }
      if (be.length) { const eg = new THREE.BufferGeometry(); eg.setAttribute("position", new THREE.Float32BufferAttribute(be, 3)); const ln = new THREE.LineSegments(eg, new THREE.LineBasicMaterial({ color: 0xe3e8ef, transparent: true, opacity: 0.8 })); ln.frustumCulled = false; g.add(ln); V.bldEdges = { line: ln, at: beAt, y0: be.slice() }; } }
    V.ghostKey = "#";   // the next render places the new props (applyGhost)
  };
  // tiles: solid, or glass where they hide a unit, the route or the target
  V.applyGhost = (ghost) => {
    const key = [...ghost].sort((a, b) => a - b).join(","); if (key === V.ghostKey) return; V.ghostKey = key; const list = V.M.list, m4 = new THREE.Matrix4(), q = new THREE.Quaternion(), p = new THREE.Vector3(), s = new THREE.Vector3(); let ns = 0, ng = 0;
    const sunk = (h) => { const fl = V.falls && V.falls.get(h.i); return fl ? fl.f * (h.bh || 0) : 0; };   // a building coming down takes its column with it
    const sIds = []; for (const h of list) { if (ghost.has(h.i)) { p.set(h.x, (h.top + V.bot) / 2, h.z); s.set(1, h.top - V.bot, 1); m4.compose(p, q, s); V.tilesG.setMatrixAt(ng, m4); V.tilesG.setColorAt(ng++, V.tileCol[h.i]); } else { const tp = h.top - V.D0 - sunk(h); p.set(h.x, (tp + V.bot) / 2, h.z); s.set(1, tp - V.bot, 1); m4.compose(p, q, s); V.tilesS.setMatrixAt(ns, m4); V.tilesS.setColorAt(ns, V.tileCol[h.i]); sIds[ns++] = h.i; } }
    V.tilesS.userData.ids = sIds; s.set(1, 1, 1);
    for (const m in V.caps) { const mesh = V.caps[m], ids = []; let n = 0; for (const i of mesh.userData.all) { if (ghost.has(i)) continue; const h = list[i]; p.set(h.x, h.top - sunk(h), h.z); m4.compose(p, q, s); mesh.setMatrixAt(n, m4); mesh.setColorAt(n, V.tileCol[i]); ids[n++] = i; } mesh.count = n; mesh.userData.ids = ids; mesh.instanceMatrix.needsUpdate = true; if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true; }
    V.tilesS.count = ns; V.tilesG.count = ng; V.tilesS.instanceMatrix.needsUpdate = V.tilesG.instanceMatrix.needsUpdate = true; if (V.tilesS.instanceColor) V.tilesS.instanceColor.needsUpdate = true; if (V.tilesG.instanceColor) V.tilesG.instanceColor.needsUpdate = true;
    { const q2 = new THREE.Quaternion(), eul = new THREE.Euler(0, 0, 0, "YXZ"); for (const ps of V.propSets || []) { ps.items.forEach((it, i) => { if (ghost.has(it.h.i) || (V.razed && V.razed.has(it.h.i))) s.set(0, 0, 0); else s.set(it.sx, it.sy, it.sz); q2.setFromEuler(eul.set(0, it.ry || 0, it.rz || 0)); p.set(it.x, it.y, it.z); const fl = V.falls && V.falls.get(it.h.i);
      if (fl) { const base = it.h.top - (it.h.bh || 0); p.set(it.x + fl.dx, base + (it.y - base) * (1 - fl.f), it.z + fl.dz); s.y *= 1 - fl.f; }
      m4.compose(p, q2, s); ps.mesh.setMatrixAt(i, m4); ps.mesh.setColorAt(i, it.col); }); ps.mesh.instanceMatrix.needsUpdate = true; if (ps.mesh.instanceColor) ps.mesh.instanceColor.needsUpdate = true; } }
  };
  // A BUILDING COMES DOWN (the owner, 2026-12-24: "how do we animate a building collapse?"): at fraction t it shakes, then drops floor by floor into its hex
  // while dust spreads from its foot; at 1 it is flat and the dust is gone. The rubble and the changed hex arrive with the board (changeBoard).
  V.collapse = (labels, t) => {
    if (!V.M) return; if (!V.falls) V.falls = new Map(); if (!V.dust) { V.dust = new THREE.Group(); V.scene.add(V.dust); }
    const puffG = V.puffG || (V.puffG = new THREE.IcosahedronGeometry(1, 1));
    for (const l of labels) {
      const h = V.M.hexes.get(l); if (!h || !h.bld || !h.bh) continue;
      const u = Math.max(0, Math.min(1, (t - 0.18) / 0.62)), f = u * u, shake = t < 0.8 ? R * 0.035 * (1 - u * 0.6) : 0;
      V.falls.set(h.i, { f, dx: Math.sin(t * 97) * shake, dz: Math.cos(t * 131) * shake });
      for (const e of [V.bldEdges, V.gridLines]) { const at = e && e.at.get(h.i);   // the roof's edge and its grid outline come down with it
        if (at !== undefined) { const a = e.line.geometry.attributes.position, base = h.top - h.bh; for (let k = at; k < at + 36; k += 3) a.array[k + 1] = base + (e.y0[k + 1] - base) * (1 - f); a.needsUpdate = true; } }
      let puffs = (V.puffs || (V.puffs = new Map())).get(l) || [];
      if (!puffs.length) for (let k = 0; k < 14; k++) { const m = new THREE.Mesh(puffG, new THREE.MeshLambertMaterial({ color: k % 3 ? 0xb3a996 : 0x8f877a, transparent: true, opacity: 0, depthWrite: false })); m.userData = { hex: l, k }; m.renderOrder = 7; V.dust.add(m); puffs.push(m); }
      V.puffs.set(l, puffs);
      const d = Math.max(0, Math.min(1, (t - 0.2) / 0.8));
      for (const m of puffs) { const k = m.userData.k, an = k * 2.4 + hash(h.c, k), out = R * (0.55 + 0.75 * d * (0.5 + hash(k, h.r))), size = R * (0.16 + 0.36 * d) * (0.7 + 0.6 * hash(h.r, k));
        m.position.set(h.x + Math.cos(an) * out, h.top - h.bh + size * 0.6 + d * R * 0.55 * hash(k, k + h.c), h.z + Math.sin(an) * out); m.scale.set(size, size * 0.75, size); m.material.opacity = d > 0 && t < 1 ? 0.85 * Math.min(1, d * 5) * (1 - d * d) : 0; }
    }
    if (t >= 1) V.clearDust();
    V.ghostKey = "#"; V.request();
  };
  // hexes whose standing props are gone (the last barrage); null puts every one back
  V.raze = (labels) => { if (!V.M) return; if (!labels) V.razed = null; else { if (!V.razed) V.razed = new Set(); for (const l of labels) { const h = V.M.hexes.get(l); if (h) V.razed.add(h.i); } } V.ghostKey = "#"; V.request(); };
  V.clearDust = () => { if (V.puffs) V.puffs.clear(); if (!V.dust) return; for (const m of [...V.dust.children]) { m.material.dispose(); V.dust.remove(m); } };
  const holo2 = () => ST.skin === "holo";
  // THE PLACE INSIDE A BUILDING ("0810i", CORE_BUILDINGS): the building's hex with its top at the ground instead of the roof
  V.hexOf = (l) => { if (!V.M || !l) return undefined; const h = V.M.hexes.get(l); if (h || l[l.length - 1] !== "i") return h; const g = V.M.hexes.get(l.slice(0, -1)); if (!g || !g.bld) return g;
    return Object.assign(Object.create(g), { l, top: g.top - g.bld.h * R * 0.17 * ST.relief / 100 }); };
  // a building with a unit in it is glass, cut-away on or off: whoever is inside is in plain sight of both players
  V.computeGhost = () => { const ghost = new Set(); for (const u of V.unitList || []) if (u.hex && u.hex[u.hex.length - 1] === "i") { const h = V.M && V.M.hexes.get(u.hex.slice(0, -1)); if (h) ghost.add(h.i); }
    if (!ST.cut || !V.focus || !V.tall.length) return ghost; const a = {}, b = {}, o = {}, cp = V.camera.position;
    for (const f of V.focus) { V.P(f.x, f.y, f.z, a);
      for (const h of V.tall) { if (h.l === f.hex || h.top <= f.y + R * 0.15) continue; V.P(h.x, h.top, h.z, b); if (b.d >= a.d - R * 0.3) continue; if (Math.abs(a.x - b.x) > 140) continue; V.P(h.x + R, h.top, h.z, o); const rp = Math.hypot(o.x - b.x, o.y - b.y); V.P(h.x, V.bot, h.z, o);
        if (Math.abs(a.x - b.x) < rp * 1.08 && a.y > b.y - rp * 0.9 && a.y < o.y + rp * 0.5) ghost.add(h.i); } }
    return ghost; };

    // ---- units: bases and pictures (they change often, so they are a group of their own, apart from the board)
    // a unit's picture: the exact model in MegaMek's list (sprites/, spritemap.js), else its chassis, else one of the packed few, else none
    const spriteFor = (mech) => { const norm = (s) => String(s || "").toLowerCase().replace(/[^a-z0-9]/g, ""), n = norm(mech), M = window.MECH_SPRITE_MAP;
      if (M) { if (M.exact[n]) return "f:" + M.exact[n]; let best = null; for (const k of Object.keys(M.chassis)) if (n.startsWith(k) && (!best || k.length > best.length)) best = k; if (best) return "f:" + M.chassis[best]; }
      const S = window.MECH_SPRITES || {}; let best = null; for (const k of Object.keys(S)) { const q = norm(k); if (q && n.startsWith(q) && (!best || q.length > norm(best).length)) best = k; } return best; };
    const texOf = (key) => { if (spriteTex[key]) return spriteTex[key]; const img = new Image(), tx = new THREE.Texture(img); tx.anisotropy = 4; img.onload = () => { tx.needsUpdate = true; V.request(); };
      img.src = key === "_generic" ? genericSprite() : key.startsWith("h:") ? key.slice(2) : key.startsWith("f:") ? "sprites/" + encodeURIComponent(key.slice(2)) : window.MECH_SPRITES[key]; spriteTex[key] = tx; return tx; };
    V.pictureOf = (mech) => texOf(spriteFor(mech) || "_generic");   // the same picture for a piece drawn elsewhere (lab_mass.js)
    // a plain top-down 'Mech for a unit with no picture: head, torso, arms and legs
    const genericSprite = () => { const c = document.createElement("canvas"); c.width = 84; c.height = 72; const x = c.getContext("2d"); x.fillStyle = "#e8ebef"; x.strokeStyle = "#0c0f13"; x.lineWidth = 2;
      for (const r of [[34, 8, 16, 10], [26, 26, 8, 26], [50, 26, 8, 26], [34, 24, 16, 30], [34, 54, 6, 14], [44, 54, 6, 14]]) { x.fillRect(...r); x.strokeRect(...r); } return c.toDataURL(); };
    const baseR = (u) => (u.r ? R * u.r : R * (0.5 + 0.36 * Math.max(0, Math.min(1, ((u.tons || 50) - 20) / 80))));
    // the white ring round the selected unit's base (a figure draws its own: unit_figs.js `rim`)
    const selRing = (g, h, r, bh, round) => { const rg = new THREE.Mesh(new THREE.RingGeometry(r * 1.02, r * 1.12, round ? 32 : 6), new THREE.MeshBasicMaterial({ color: 0xffffff })); rg.geometry.rotateZ(Math.PI / 6); rg.rotation.x = -Math.PI / 2; rg.position.set(h.x, h.top + bh + 0.4, h.z); g.add(rg); };
    V.buildUnits = () => {
      V.baseH = 2 * R * 0.17 * ST.relief / 100;   // a 'Mech stands two levels tall (the owner, 2026-11-27: "Mech bases ... need to be 2 levels tall"): the base is as tall as two levels of terrain
      if (V.units) { V.retire(V.units); V.units = null; V.rebuilt(); }
      if (V.keepFigs) V.keepFigs(new Set((V.unitList || []).map((u) => u.id)));
      if (!V.M || !V.unitList || !V.unitList.length) return;
      const g = (V.units = new THREE.Group()); V.scene.add(g);
      for (const u of V.unitList) { const h0 = V.hexOf(u.hex); if (!h0) continue;
        const h = u.dx || u.dy || u.up ? Object.assign(Object.create(h0), { x: h0.x + R * (u.dx || 0), z: h0.z + R * (u.dy || 0), top: h0.top + V.baseH / 2 * (u.up || 0) }) : h0;
        if (u.up) { const st = new THREE.Mesh(new THREE.CylinderGeometry(R * 0.05, R * 0.05, h.top - h0.top, 6), new THREE.MeshLambertMaterial({ color: 0xcfe3f6, transparent: true, opacity: u.ghost ? 0.3 : 0.75 })); st.position.set(h.x, (h.top + h0.top) / 2, h.z); g.add(st); }   // in the air: a stem down to its hex
        const fig = V.figured && V.figured(u); if (fig) { V.addFig(g, u, h, baseR(u), fig); continue; }   // a 'Mech with a model stands as a figure on a thin base (unit_figs.js)
        // `lv`: levels tall, `up`: levels its foot is above the ground, `r` / `dx` / `dy`: a base that shares its hex (play_types.js `piece`); a plain 'Mech sends none
        const bh = u.lv ? V.baseH * u.lv / 2 * (u.prone ? 0.5 : 1) : u.prone ? V.baseH / 2 : V.baseH,   // a prone BattleMech is one level tall, a standing one two (the owner, 2026-12-03)
          r = baseR(u), col = new THREE.Color(u.colour || "#888");
        const geo = new THREE.CylinderGeometry(r, r, bh, u.round ? 32 : 6, 1); geo.rotateY(Math.PI / 2);   // flat-top like the tiles
        const base = new THREE.Mesh(geo, new THREE.MeshLambertMaterial({ color: col, transparent: !!u.ghost, opacity: u.ghost ? 0.4 : 1, depthWrite: !u.ghost })); base.position.set(h.x, h.top + bh / 2, h.z); g.add(base); if (!u.ghost && u.faces !== false) frontFace(g, h, u, r, bh);   // u.ghost: the preview of a move (P18), see-through, no front stripes
        const key = u.pic ? "h:" + u.pic : spriteFor(u.mech) || "_generic", w = r * 2.1, pg = new THREE.PlaneGeometry(w, w * 72 / 84); pg.rotateX(-Math.PI / 2);
        const pic = new THREE.Mesh(pg, new THREE.MeshBasicMaterial({ map: texOf(key), transparent: true, opacity: u.ghost ? 0.6 : u.prone ? 0.55 : 1, depthWrite: false }));
        pic.position.set(h.x, h.top + bh + 0.6, h.z); pic.rotation.y = u.faces === false ? 0 : -(FACE[u.torso || u.facing] || 0) * D2R; pic.renderOrder = 4; g.add(pic);   // the picture turns with a torso twist (u.torso), the base with the legs
        if (u.turret) { const an = (FACE[u.turret] || 0) * D2R, d = [Math.sin(an), -Math.cos(an)], n = [-d[1], d[0]], yy = h.top + bh + 0.9, a = r * 0.7, c = r * 0.3, hw = r * 0.2, ar = new THREE.Mesh(new THREE.BufferGeometry(), new THREE.MeshBasicMaterial({ color: 0xffb000, side: THREE.DoubleSide }));   // where its turret points
          ar.geometry.setAttribute("position", new THREE.Float32BufferAttribute([h.x + d[0] * a, yy, h.z + d[1] * a, h.x + d[0] * c + n[0] * hw, yy, h.z + d[1] * c + n[1] * hw, h.x + d[0] * c - n[0] * hw, yy, h.z + d[1] * c - n[1] * hw], 3)); ar.renderOrder = 7; g.add(ar); }
        if (u.sel) selRing(g, h, r, bh, u.round); } };
    // THE BASE'S FRONT (the owner, 2026-11-26: "texture the facings of the hex bases to say this side front"; 2026-11-28: "'This way front'. Black and
    // white downward pointing chevron pattern. At the ground the pattern makes a right turn and continues a bit in front of the unit"): a black and
    // white chevron band down the base's front face; at the foot it folds out flat onto the tile and runs on in front of the unit, the same band,
    // so the V's point at the ground and then away from the 'Mech. One repeating texture, its coordinate running down the wall and on along the ground.
    let frontTex = null;
    const frontFace = (V.frontFace = (group, h, u, r, bh, pic) => {
      if (!frontTex) { const c = document.createElement("canvas"); c.width = 64; c.height = 64; const x = c.getContext("2d"); x.fillStyle = "#f6f8fa"; x.fillRect(0, 0, 64, 64); x.fillStyle = "#0c0f13";
        for (const y0 of [0, 32]) { x.beginPath(); x.moveTo(0, y0); x.lineTo(32, y0 + 18); x.lineTo(64, y0); x.lineTo(64, y0 + 11); x.lineTo(32, y0 + 29); x.lineTo(0, y0 + 11); x.closePath(); x.fill(); }   // V's pointing down the picture
        frontTex = new THREE.CanvasTexture(c); frontTex.wrapS = frontTex.wrapT = THREE.RepeatWrapping; if (V.renderer && V.renderer.capabilities) frontTex.anisotropy = Math.min(8, V.renderer.capabilities.getMaxAnisotropy()); spriteTex._front = frontTex; }
      const an = (FACE[u.facing] || 0) * D2R, d = [Math.sin(an), -Math.cos(an)], m = [-d[1], d[0]], a = r * (u.round ? 1 : Math.cos(Math.PI / 6)) + 0.5, wd = r * (u.round ? 0.3 : 0.48), per = pic || bh / 2;   // per: the world height of one 64 px picture (two V's)
      const quad = (pts, uvs, ro) => { const mesh = new THREE.Mesh(new THREE.BufferGeometry(), new THREE.MeshBasicMaterial({ map: frontTex, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 }));
        mesh.geometry.setAttribute("position", new THREE.Float32BufferAttribute(pts.flat(), 3)); mesh.geometry.setAttribute("uv", new THREE.Float32BufferAttribute(uvs.flat(), 2)); mesh.geometry.setIndex([0, 1, 2, 0, 2, 3]); mesh.renderOrder = ro; group.add(mesh); };
      const c0 = [h.x + d[0] * a, h.z + d[1] * a], yb = h.top + 0.2, yt = h.top + bh;
      const L = r * 0.55, c1 = [h.x + d[0] * (a + L), h.z + d[1] * (a + L)], vb = 0, vt = (yt - yb) / per, vg = -L / per;
      // the wall: bottom to top, v from 0 up; the ground strip: from the foot outward, v from 0 on down, so the band runs on unbroken
      quad([[c0[0] - m[0] * wd, yb, c0[1] - m[1] * wd], [c0[0] + m[0] * wd, yb, c0[1] + m[1] * wd], [c0[0] + m[0] * wd, yt, c0[1] + m[1] * wd], [c0[0] - m[0] * wd, yt, c0[1] - m[1] * wd]], [[0, vb], [1, vb], [1, vt], [0, vt]], 4);
      quad([[c0[0] - m[0] * wd, yb + 0.35, c0[1] - m[1] * wd], [c0[0] + m[0] * wd, yb + 0.35, c0[1] + m[1] * wd], [c1[0] + m[0] * wd, yb + 0.35, c1[1] + m[1] * wd], [c1[0] - m[0] * wd, yb + 0.35, c1[1] - m[1] * wd]], [[0, vb], [1, vb], [1, vg], [0, vg]], 5);
      const n = [-d[1], d[0]], y = h.top + bh + 0.7, tip = [h.x + d[0] * r * 0.98, h.z + d[1] * r * 0.98], b0 = [h.x + d[0] * r * 0.62, h.z + d[1] * r * 0.62], w = r * 0.2;
      const tri = new THREE.Mesh(new THREE.BufferGeometry(), new THREE.MeshBasicMaterial({ color: 0xffffff, side: THREE.DoubleSide }));
      tri.geometry.setAttribute("position", new THREE.Float32BufferAttribute([tip[0], y, tip[1], b0[0] + n[0] * w, y, b0[1] + n[1] * w, b0[0] - n[0] * w, y, b0[1] - n[1] * w], 3)); tri.renderOrder = 6; group.add(tri);
    });
    if (window.UnitFigs) window.UnitFigs.attach(V, R, ST);
    // THE GRID FADES as the map zooms out, so the lines do not take over (the owner, 2026-11-26; Section 14, L4)
    const gridFade = () => { if (!V.gridMat) return; const o1 = {}, o2 = {}; V.P(V.cam.tx, 0, V.cam.tz, o1); V.P(V.cam.tx + R, 0, V.cam.tz, o2); const rpx = Math.hypot(o2.x - o1.x, o2.y - o1.y);
      V.gridMat.opacity = V.gridOp0 * Math.max(0.12, Math.min(1, (rpx - 6) / 26)); };
    V.render = () => { V.applyCam(); gridFade(); if (V.M && V.unitList && !V.units) V.buildUnits(); if (V.figTick && V.figTick(performance.now())) V.request(); const gk = V.computeGhost(); V.applyGhost(gk); const t0 = performance.now(); V.draw(); V.flushRetired(); V.lastInfo = V.renderer.info.render; if (tt.onRender) tt.onRender(); V.qNote(t0, performance.now()); };

    // ---- the public calls (the map view, mapview.js, forwards to these). Client coordinates in, host pixels inside.
    const local = (x, y) => { const r = host.getBoundingClientRect(); return { x: x - r.left, y: y - r.top }; };
    let two = null;
    const ro = new ResizeObserver(() => { if (V.disposed) return; V.size(); V.request(); }); ro.observe(host);
    // the game's effects onto the hexes: a hex on fire in the board file stays on fire; smoke and mines come only from the game
    const applyEff = () => { const e = V.eff || {}; if (!V.M) return; const fires = new Set(e.fires || []), mines = new Set((e.mines || []).map((m) => m[0])), sm = new Map(e.smoke || []);
      for (const h of V.M.list) { if (h.fire0 === undefined) h.fire0 = h.fire; h.fire = h.fire0 || (fires.has(h.l) ? 1 : 0); h.mines = mines.has(h.l); h.smoke = sm.get(h.l) || 0; } };
    // the playback aim (tt.aimStart): the camera looking from the fixed eye (V.aim) at yaw, tilt (degrees); its target is where that look meets the
    // ground, so the eye does not move. aimSig says whether anyone else (the player's hand) has moved the camera since the aim last set it.
    const AIM_NEAR = 2 * R * SQ3, AIM_RATE = 240, AIM_LAG = 0.12;
    const aimSig = () => { const c = V.cam; return [c.tx, c.ty, c.tz, c.dist, c.yaw, c.tilt].map((v) => v.toFixed(3)).join(","); };
    const aimApply = (yaw, tilt) => {
      const A = V.aim, c = V.cam, th = tilt * D2R, ps = yaw * D2R, eh = A.ey - c.ty, out = eh * Math.tan(th);   // eh: the eye's height over what it looks at
      c.yaw = yaw; c.tilt = tilt; c.tx = A.ex - out * Math.sin(ps); c.tz = A.ez - out * Math.cos(ps); c.dist = eh / Math.cos(th);
      // no clampT here: its limit on where the target may lie would move the eye when the look runs off the table's edge (tilt is kept to 0..70 by aimStep)
      // DRAW ONLY ON CHANGE: once the camera has turned to the action, the playback's follow keeps calling this every frame; a look that moved
      // the camera by less than the signature shows (0.001) asks for no new frame, so a settled camera leaves the graphics chip idle
      const sig = aimSig(), moved = sig !== A.sig; A.sig = sig; if (moved) V.request();
    };
    const tt = {
      settings: ST, onRender: null,
      // the board: build it and look at all of it
      setBoard(board) { V.M = normalise(board); V.size(); V.eff = V.eff || {}; applyEff(); V.buildStatic(); V.buildUnits(); tt.fit(); },
      // the same board with some hexes changed (a building came down): built again under the same camera
      changeBoard(board) { V.M = normalise(board); applyEff(); V.buildStatic(); V.buildUnits(); V.request(); },
      // fire, mines and smoke laid on the ground by the game (not the board file's own): { fires: [hex], mines: [[hex, n]], smoke: [[hex, 1|2]] }
      setEffects(e) { const k = JSON.stringify(e || {}); if (k === V.effKey) return; V.effKey = k; V.eff = e || {}; if (V.M) { applyEff(); V.buildStatic(); V.request(); } },
      // set a setting (relief, glass, bevel, trees, skin, props, fx, cut) and rebuild what depends on it
      set(patch) { Object.assign(ST, patch); V.baseH = 2 * R * 0.17 * ST.relief / 100; if (V.M) { V.size(); V.buildStatic(); if ("models" in patch) V.buildUnits(); V.request(); } },
      // hexes (labels) with a unit on them: a woods hex then gets a ring of small trees round the base (step 3 fills this)
      // a unit moved: only the props of a hex whose holder changed can change (trees stand back around a unit), and only on such terrain
      setOccupied(labels) { const was = V.occupied || new Set(), now = new Set(labels); V.occupied = now; if (!V.M || !V.propCtx || !ST.props) return;
        const moved = [...now].filter((l) => !was.has(l)).concat([...was].filter((l) => !now.has(l)));
        if (moved.some((l) => { const h = V.M.hexes.get(l); return h && (h.woods || h.jungle || h.rough || h.rubble || h.sand); })) { V.buildProps(); V.request(); } },
      // points the cut-away keeps visible: tiles in front of them fade to glass (step 3 fills this)
      setFocus(list) { V.focus = (list || []).map((f) => { const h = V.hexOf(f.label); return h ? { x: h.x, y: h.top + (f.up || 0), z: h.z, hex: f.label } : null; }).filter(Boolean); V.request(); },
      fit() { if (!V.M || V.free) return; V.size(); V.fitAll(); V.framed = { again: () => V.glide(() => tt.fit()), sig: aimSig(), top: V.flyTop() }; V.request(); },
      // the panels' cover of the host (pixels from each edge): the camera frames what is left (Section 14, A4)
      setInsets(ins) { const I = V.ins, n = { l: Math.round(ins.l || 0), r: Math.round(ins.r || 0), t: Math.round(ins.t || 0), b: Math.round(ins.b || 0) }; if (n.l === I.l && n.r === I.r && n.t === I.t && n.b === I.b) return false; V.ins = n; V.request(); return true; },
      // bring a hex to the middle of the clear area, keeping the zoom (a weapon turned on: Section 14, I3)
      centreOn(label) { const h = V.hexOf(label); if (!h || V.free) return; V.glide(() => { V.cam.tx = h.x; V.cam.tz = h.z; clampT(); V.cam.ty = V.riseFor(h); }); V.request(); },
      // spectator playback: the point a fraction t of the way from hex a to hex b, at once (every frame while an attack line grows)
      lookBetween(a, b, t) { const A = V.hexOf(a), B = V.hexOf(b); if (!A || !B || V.free) return; V.stopAnim(); V.cam.tx = A.x + (B.x - A.x) * t; V.cam.tz = A.z + (B.z - A.z) * t; clampT(); V.request(); },
      collapse(labels, t) { V.collapse(labels, t); },
      raze(labels) { V.raze(labels); },
      camGet() { const c = V.cam; return { tx: c.tx, ty: c.ty, tz: c.tz, dist: c.dist }; },
      camSet(c) { if (V.free) return; V.glide(() => { V.cam.tx = c.tx; V.cam.tz = c.tz; V.cam.ty = c.ty || 0; V.cam.dist = c.dist; clampT(); }); V.request(); },
      // SPECTATOR PLAYBACK FOLLOWS BY TURNING, NOT BY MOVING (the owner, 2026-12-16: "I want to Pan and Tilt to follow the action. What is currently
      // happening is Dolly and Truck. The location of the camera stays constant (Unless moved by the player.), It's angle is the variable that
      // changes to track motion."). `aimStart` notes where the camera's eye is; each `aimStep` turns (yaw) and tilts it, from that same eye, toward
      // a point of the table, and `aimBack` turns it back to the angles it started at. No zoom: the lens stays as it is, so far action looks smaller.
      //  - the camera tilts up only as far as it is allowed to (clampT, 70 degrees from straight down): action past that sits above the middle;
      //  - it turns the short way round, at most PB_TURN_RATE degrees a second, and eases in (the aim lags a little, so hex-by-hex hops don't jerk);
      //  - within AIM_NEAR of the spot right under the eye it only tilts, keeping its heading (a point passing under the eye would spin it round);
      //  - a hand on the camera (pan, zoom, turn) between two steps ends the following: the camera stays where the player put it and does not go back.
      aimStart() {
        V.stopAnim();                        // a glide still under way would read as a hand on the camera
        const c = V.cam, th = c.tilt * D2R, ps = c.yaw * D2R;
        V.aim = { ex: c.tx + Math.sin(th) * Math.sin(ps) * c.dist, ey: c.ty + Math.cos(th) * c.dist, ez: c.tz + Math.sin(th) * Math.cos(ps) * c.dist, yaw: c.yaw, tilt: c.tilt, off: false, sig: "" };
        V.aim.sig = aimSig();
      },
      // one frame toward the hex point a fraction t of the way from hex a to hex b; dt = seconds of playback; returns how far (degrees) it still has to turn
      aimStep(a, b, t, dt) {
        const A = V.aim, P = V.hexOf(a), Q = V.hexOf(b || a); if (!A || A.off || !P || !Q || V.free) return 0;
        dt = Math.max(0, +dt || 0);                           // a negative step would turn away from the point, further each frame
        if (aimSig() !== A.sig) { A.off = true; return 0; }   // the player moved the camera
        const c = V.cam, x = P.x + (Q.x - P.x) * t, z = P.z + (Q.z - P.z) * t, dx = A.ex - x, dz = A.ez - z, h = Math.hypot(dx, dz);
        const ya = V.heightAt(a), down = Math.max(1, A.ey - (ya + (V.heightAt(b || a) - ya) * t));   // how far below the eye it is: a flyer is up in the air, not on its hex
        let yaw = c.yaw, tilt;
        if (h > AIM_NEAR) { yaw = Math.atan2(dx, dz) / D2R; tilt = Math.atan2(h, down) / D2R; }
        else { const ps = c.yaw * D2R, along = dx * Math.sin(ps) + dz * Math.cos(ps); tilt = Math.max(0, Math.atan2(along, down) / D2R); }
        tilt = Math.max(0, Math.min(70, tilt));
        let dy = ((yaw - c.yaw) % 360 + 540) % 360 - 180;     // the short way round
        const dtl = tilt - c.tilt, left = Math.hypot(dy, dtl), ease = 1 - Math.exp(-dt / AIM_LAG), cap = AIM_RATE * dt;
        const go = left > 1e-6 ? Math.min(left * ease, cap) / left : 0;
        aimApply(c.yaw + dy * go, c.tilt + dtl * go);
        return left * (1 - go);
      },
      // turn back to where the camera looked when aimStart was called, over a quarter of a second (not if the player took the camera)
      aimBack() {
        const A = V.aim; V.aim = null; if (!A || A.off || V.free || aimSig() !== A.sig) return;
        V.aim = A; const y0 = V.cam.yaw, t0 = V.cam.tilt, dy = ((A.yaw - y0) % 360 + 540) % 360 - 180, dtl = A.tilt - t0, s0 = performance.now(), D = 250;
        V.stopAnim();
        const step = (now) => { if (V.aim !== A || aimSig() !== A.sig) { V.camAnim = null; if (V.aim === A) V.aim = null; return; } const p = Math.min(1, (now - s0) / D), e = 1 - Math.pow(1 - p, 3);
          aimApply(y0 + dy * e, t0 + dtl * e); V.camAnim = p < 1 ? requestAnimationFrame(step) : null; if (p >= 1) V.aim = null; };
        V.camAnim = requestAnimationFrame(step);
      },
      // fit the hexes (labels) with a margin of marginHexes, never closer than about twelve hexes across
      focusOn(labels, marginHexes) {
        if (V.free) return;
        if (!V.M || !labels.length) return tt.fit();
        const hs = labels.map((l) => V.hexOf(l)).filter(Boolean); if (!hs.length) return tt.fit();
        const m = (marginHexes || 4) * 1.5 * R, xs = hs.map((h) => h.x), zs = hs.map((h) => h.z); let x0 = Math.min(...xs) - m, x1 = Math.max(...xs) + m, z0 = Math.min(...zs) - m, z1 = Math.max(...zs) + m;
        const minW = 12 * 1.5 * R; if (x1 - x0 < minW) { const c = (x0 + x1) / 2; x0 = c - minW / 2; x1 = c + minW / 2; } if (z1 - z0 < minW * 0.7) { const c = (z0 + z1) / 2; z0 = c - minW * 0.35; z1 = c + minW * 0.35; }
        V.size(); V.glide(() => { V.fitRegion(Math.max(-R, x0), Math.max(-R, z0), Math.min(V.M.BW + R, x1), Math.min(V.M.BH + R, z1)); V.framed = { again: () => tt.focusOn(labels, marginHexes), sig: aimSig(), top: V.flyTop() }; }); V.request();
      },
      preset(nameKey) { const p = PRESETS[nameKey]; if (!p) return; Object.assign(V.cam, p); clampT(); V.request(); },
      cycleTilt() { const a = [0, 34, 56], n = a.find((x) => x > V.cam.tilt + 3); V.cam.tilt = n === undefined ? a[0] : n; V.request(); },
      // zoom by f (below 1 zooms in) about a client point, keeping the ground under it
      zoom(f, cx, cy) { V.stopAnim(); V.applyCam();
        if (V.free) { const P = V.selPoint(), q = P || cx == null ? null : local(cx, cy), d = V.cam.dist; V.cam.dist *= f; clampT(); const g = V.cam.dist / d;
          if (P) { const c = V.cam; c.tx = P.x + (c.tx - P.x) * g; c.ty = P.y + (c.ty - P.y) * g; c.tz = P.z + (c.tz - P.z) * g; } if (q) slide((q.x - V.ins.l - (V.w - V.ins.l - V.ins.r) / 2) * (g - 1) / g, (q.y - V.ins.t - (V.h - V.ins.t - V.ins.b) / 2) * (g - 1) / g); return V.request(); }
        const p = cx == null ? { x: V.ins.l + (V.w - V.ins.l - V.ins.r) / 2, y: V.ins.t + (V.h - V.ins.t - V.ins.b) / 2 } : local(cx, cy), g0 = V.groundAt(p.x, p.y); V.cam.dist *= f; clampT(); V.applyCam(); const g1 = V.groundAt(p.x, p.y); if (g0 && g1) { V.cam.tx += g0.x - g1.x; V.cam.tz += g0.z - g1.z; } clampT(); V.request(); },
      // a finger (or the mouse) at client (x, y) has moved by (dx, dy): the ground follows it
      panBy(dx, dy, x, y) { V.setOrbit(false); V.stopAnim(); V.applyCam();
        // the free camera: a drag moves over the ground as the normal camera's does (up the screen is forward, the height stays); looking level or from below there is no ground to drag, so it moves in the picture's own plane
        if (V.free) { const c = V.cam; if (c.tilt < 75) { const k = 2 * c.dist * Math.tan(V.camera.fov * D2R / 2) / V.h, a = c.yaw * D2R, up = dy / Math.max(0.4, Math.cos(c.tilt * D2R)); c.tx += k * (-dx * Math.cos(a) - up * Math.sin(a)); c.tz += k * (dx * Math.sin(a) - up * Math.cos(a)); } else slide(dx, dy); return V.request(); }
        const p = local(x, y), g0 = V.groundAt(p.x - dx, p.y - dy), g1 = V.groundAt(p.x, p.y); if (g0 && g1) { V.cam.tx += g0.x - g1.x; V.cam.tz += g0.z - g1.z; clampT(); } V.request(); },
      // right-drag: turn and tilt
      // the free camera on or off; off = back inside the limits, at a tilt the board is played from. `under()`: is it below the ground (a tap there is no order)?
      free(on) { if (on === undefined) return !!V.free; if (!!on === !!V.free) return !!on; V.stopAnim(); V.aim = null; V.free = !!on; V.camNum = null; if (!on) { V.cam.tilt = Math.min(56, Math.max(0, V.cam.tilt)); clampT(); V.handTy = V.cam.ty; } V.request(); return V.free; },
      under() { return !!V.under; },
      orbit(on) { if (on !== undefined) V.setOrbit(on); return !!V.orbit; }, onOrbit(f) { V.onOrbit = f; },
      orbitBy(dx, dy) { V.setOrbit(false); V.stopAnim(); if (V.free) V.freeTurn(V.cam.yaw - dx * 0.4, V.cam.tilt - dy * 0.3); else { V.cam.yaw -= dx * 0.4; V.cam.tilt -= dy * 0.3; } clampT(); V.request(); },
      // both buttons held: the camera goes straight up as the mouse goes up, and down with it, at twice the hand's pace on the screen (a sweep of the mouse reaches the highest flyer)
      riseBy(dy) { V.stopAnim(); const c = V.cam; c.ty -= dy * 4 * c.dist * Math.tan(fovOf(c.persp) * D2R / 2) / V.h / Math.max(0.4, Math.sin(c.tilt * D2R)); clampT(); V.handTy = c.ty; V.request(); },
      // two fingers at client points a and b (called on every move): pinch, twist and pan together with the ground held under the fingers; two
      // fingers moving up or down together tilt. The first call pins the ground under the fingers; the kind of gesture is decided once both have moved.
      pinch(a, b) {
        const A = local(a.x, a.y), B = local(b.x, b.y);
        if (!two) { V.setOrbit(false); V.stopAnim(); V.applyCam(); two = { lock: null, A0: A, B0: B, gA: V.groundAt(A.x, A.y), gB: V.groundAt(B.x, B.y), tilt0: V.cam.tilt }; V.gesture = true; return; }
        // the free camera: the picture goes with the middle of the fingers, their distance zooms, their turn turns, and both going up or down together tilt as ever
        if (V.free && two.lock === "free") { const w = two.was, l0 = Math.hypot(w.A.x - w.B.x, w.A.y - w.B.y), l1 = Math.hypot(A.x - B.x, A.y - B.y); let tw = Math.atan2(B.y - A.y, B.x - A.x) - Math.atan2(w.B.y - w.A.y, w.B.x - w.A.x); tw = Math.atan2(Math.sin(tw), Math.cos(tw));
          two.was = { A, B }; slide((A.x + B.x - w.A.x - w.B.x) / 2, (A.y + B.y - w.A.y - w.B.y) / 2); V.freeTurn(V.cam.yaw + tw / D2R, V.cam.tilt); if (l1 > 10 && l0 > 10) V.cam.dist *= l0 / l1; clampT(); return V.request(); }
        two.was = { A, B };
        const g = two, d = Math.hypot(A.x - B.x, A.y - B.y), d0 = Math.hypot(g.A0.x - g.B0.x, g.A0.y - g.B0.y);
        if (!g.lock) { const v1 = { x: A.x - g.A0.x, y: A.y - g.A0.y }, v2 = { x: B.x - g.B0.x, y: B.y - g.B0.y }, m1 = Math.hypot(v1.x, v1.y), m2 = Math.hypot(v2.x, v2.y);
          let tw = Math.atan2(B.y - A.y, B.x - A.x) - Math.atan2(g.B0.y - g.A0.y, g.B0.x - g.A0.x); tw = Math.atan2(Math.sin(tw), Math.cos(tw)); const pinchAmt = Math.abs(d - d0);
          if (m1 > 8 && m2 > 8) g.lock = (v1.x * v2.x + v1.y * v2.y) / (m1 * m2) > 0.85 && Math.abs(v1.y + v2.y) > 1.4 * Math.abs(v1.x + v2.x) && pinchAmt < 14 && Math.abs(tw) < 0.2 ? "tilt" : "free";
          else if (pinchAmt > 16 || Math.abs(tw) > 0.25 || Math.max(m1, m2) > 40) g.lock = "free"; }
        if (g.lock === "tilt") { const t = g.tilt0 - ((A.y + B.y) / 2 - (g.A0.y + g.B0.y) / 2) * 0.3; if (V.free) V.freeTurn(V.cam.yaw, t); else V.cam.tilt = t; clampT(); }
        else if (g.lock === "free" && g.gA && g.gB) { V.applyCam();
          for (let it = 0; it < 4; it++) { const A1 = V.groundAt(A.x, A.y), B1 = V.groundAt(B.x, B.y); if (!A1 || !B1) break;
            const v0 = { x: g.gB.x - g.gA.x, z: g.gB.z - g.gA.z }, v1 = { x: B1.x - A1.x, z: B1.z - A1.z }, da = Math.atan2(v0.x * v1.z - v0.z * v1.x, v0.x * v1.x + v0.z * v1.z), l0 = Math.hypot(v0.x, v0.z), l1 = Math.hypot(v1.x, v1.z);
            V.cam.yaw += da / D2R; if (l1 > 1) V.cam.dist *= l0 / l1; clampT(); V.applyCam(); const cn = V.groundAt((A.x + B.x) / 2, (A.y + B.y) / 2); if (cn) { V.cam.tx += (g.gA.x + g.gB.x) / 2 - cn.x; V.cam.tz += (g.gA.z + g.gB.z) / 2 - cn.z; } clampT(); V.applyCam(); } }
        V.request();
      },
      pinchEnd() { two = null; V.gesture = false; V.request(); },
      // the hex under a client point, or null
      hexAt(cx, cy) { if (!V.M || !V.tilesS || V.under) return null; const p = local(cx, cy); V.applyCam(); const meshes = [V.tilesS, ...Object.values(V.caps)];
        // a ray through the exact centre of a hex can slip between the six triangles that meet there: try a fraction of a pixel to each side too
        for (const [ox, oy] of [[0, 0], [0.7, 0], [-0.7, 0], [0, 0.7], [0, -0.7]]) { V.ray.setFromCamera({ x: ((p.x + ox) / V.w) * 2 - 1, y: -((p.y + oy) / V.h) * 2 + 1 }, V.camera);
          const hit = V.ray.intersectObjects(meshes, false); if (hit.length) { const i = hit[0].object.userData.ids[hit[0].instanceId]; if (i !== undefined) return V.M.list[i].l; } }
        return null; },
      // `noScale` leaves out the second point that measures the scale (a mark that only needs WHERE: most of them; the scale is `scale()`'s).
      // a point of a hex on the screen: dx, dy in hex radii from its centre (east, south), up in world units above the tile top. Host pixels, the scale of the hex there (pixels per board unit).
      project(label, dx, dy, up, noScale) { const h = V.hexOf(label); if (!h) return null; V.applyCam(); const o = V.P(h.x + (dx || 0) * R, h.top + (up || 0), h.z + (dy || 0) * R); if (noScale) return o; const e = V.P(h.x + (dx || 0) * R + R, h.top + (up || 0), h.z + (dy || 0) * R); o.scale = Math.hypot(e.x - o.x, e.y - o.y) / R; return o; },
      // the units: [{id, hex, facing, torso, tons, colour, mech, mine, prone, sel}] (torso: the way a twisted torso faces, else left out). Each stands on a hex base (a hex, bigger for a heavier 'Mech, as thick as
      // unitHeight()) in its team colour with MegaMek's top-down picture on top, turned to the facing. The page draws the placard, outline and arrows.
      // the page sends the units on every redraw; the same units in the same places, facings and states rebuild nothing
      setUnits(list) { const k = JSON.stringify(list || []); if (k === V.unitKey && V.units) return; V.unitKey = k; V.unitList = list || []; V.buildUnits();
        V.reframe(); V.request(); },
      // FIGURES (unit_figs.js): is this unit one, how thick its base is, how far it is shown from its hex while it walks; how long a hex takes; a jump's flight
      figured(u) { return !!(V.figured && V.figured(u)); }, figBase() { return V.figBase || 0; }, figTop(u) { return V.figTop ? V.figTop(u) : V.baseH; }, figShift(id) { return V.figShift ? V.figShift(id) : null; },
      figPace(ms) { V.figPace = ms; }, figFly(id, a, b, t, via) { if (V.figFly) { V.figFly(id, a, b, t, via); V.request(); } },
      // the thickness of a unit's base (world units): marks that belong on top of a unit are drawn this far above its tile
      unitHeight() { return V.baseH; },
      // how far a hex's tile top stands above the table floor (world units): the length of its drop-line
      dropDepth(label) { const h = V.hexOf(label); return h ? Math.max(0, h.top - V.bot) : 0; },
      top(label) { const h = V.hexOf(label); return h ? h.top : 0; },   // the tile top's height (world units): lines meant to run level are drawn at one height, not one per tile
      raised(label) { const h = V.hexOf(label); return !!h && h.top > R * 0.3; },
      render() { V.render(); }, resize() { V.size(); V.request(); }, info() { return V.lastInfo; }, quality() { return V.qInfo(); }, busy(ms) { if (V.q) V.q.busy = (V.q.busy || 0) + ms; },
      camera: V.cam, three: V,
      dispose() { V.disposed = true; V.orbit = false; V.animOn = false; ro.disconnect(); V.flushRetired(); V.disposeGroup(V.stat); V.disposeGroup(V.units); V.renderer.dispose(); try { V.renderer.forceContextLoss(); } catch (e) { /* already lost */ } V.canvas.remove(); },
    };
    return tt;
  }
  window.Tabletop = { create, PRESETS, DEFAULTS };
})();
