// UNIT FIGURES ON THE 3D BOARD (the owner, 2026-12-24: "I want to at least be 3D in some cases"). A 'Mech whose chassis has a model
// (unit_models.js) stands on a thin base in place of the thick base with a picture on top; every other unit keeps its token. A figure is as
// tall as the token was: up to two levels by its weight (a superheavy up to three). It turns at the waist with a torso twist, walks from hex to hex while a move plays, flies a jump's arc and lies down prone.
// Loaded by mapview.js after tabletop.js, whose V (the scene) it adds to; without either file the board is as it was.
(function () {
  "use strict";
  const D2R = Math.PI / 180, FACE = { N: 0, NE: 60, SE: 120, S: 180, SW: 240, NW: 300 };
  const TWIST_MS = 350, TURN_MS = 220, FALL_MS = 450, SETTLE_MS = 160;   // the torso, a turn of the whole 'Mech, going down / getting up, legs coming together after the last step
  const SWING = 30, BEND = 48, TUCK = 28;                                // degrees: the hip's swing each way, the knee's bend as a foot comes forward, both knees in a jump
  const STRIDE3 = 1.1, RAISE3 = 1.3, SINK3 = 0.65;                       // three legs, out and down like a table's: how far a foot goes each way, how high it is lifted, how far the body sinks so that the hindmost foot still reaches (model units, the 'Mech is 10 tall)
  const STRIDE4 = 1, RAISE4 = 0.9, SINK4 = 0.35, CROUCH4 = 0.5;           // four legs: the same, and how far the body comes down (share of the hips' height) when it is prone: it lies down on its belly
  const STRIDE2 = 1.7, SINK2 = 0.45, LEVEL2 = 0.25;                      // two legs whose hips are far behind or ahead of the feet (the King Crab): swung stiffly one foot would stand in the air (by more than LEVEL2), so they are placed like three
  // the legs and the turn each steps in. Three: left, right, middle (the owner, 2026-12-24: "left right middle is the classic cadence"). Four: a trot, the front leg of one side with the hind leg of the other
  const LEGS = [["L", 0], ["R", 1], ["C", 2], ["FL", 1], ["FR", 0]];
  // the chassis name as the model file has it (tools: FNV-1a, 32 bit)
  const hash = (s) => { let h = 0x811c9dc5; for (const c of s) h = Math.imul(h ^ c.charCodeAt(0), 0x01000193) >>> 0; return h.toString(16).padStart(8, "0"); };
  const found = new Map(), built = new Map(), plain = (s) => s.toLowerCase().replace(/[^a-z0-9]/g, ""), full = (s) => s.toLowerCase().replace(/[^\p{L}\p{N}]/gu, ""), OTHER = /^(II|III|IIC|LAM|Mk)$/;
  // THE LOOKS THE PLAYER SAVED IN THE WARBOOK (warbook.html; the owner, 2026-12-25: "they can save it as a recipe attatched to a specific name"): plain name -> the model's pieces, kept in this browser. A look
  // saved for a full name goes before one for the chassis, and both before the stock model
  let own = {}; const readOwn = () => { try { own = JSON.parse(localStorage.getItem("warbook_models") || "{}") || {}; } catch (e) { own = {}; } if (window.UNIT_MODELS) for (const k of Object.keys(window.UNIT_MODELS.models)) if (k.startsWith("own:")) delete window.UNIT_MODELS.models[k]; };
  readOwn();
  // "Name ABC-1D" -> its model's key: the longest run of whole words from the start that has one, unless a "II" or "IIC" follows (another chassis)
  const keyOf = (mech) => {
    if (found.has(mech)) return found.get(mech);
    const M = window.UNIT_MODELS, w = String(mech || "").split(/\s+/); let key = null;
    if (M) for (let n = w.length; n > 0; n--) { const p = full(w.slice(0, n).join("")); if (Object.hasOwn(own, p) && !(n < w.length && OTHER.test(w[n]))) { key = "own:" + p; M.models[key] = own[p]; found.set(mech, key); return key; } }
    const at = (k) => (M.models[k] ? k : M.files && k in M.files ? M.files[k] : null);   // "" in `files`: a chassis known to have none, so that it does not wear one of a shorter name ("Spirit Walker", the Spirit's)
    if (M) for (let n = w.length; n > 0 && !key; n--) { const k = hash(plain(w.slice(0, n).join(""))); if (at(k) === "") break; if (at(k)) { key = OTHER.test(w[n] || "") ? null : at(k); break; } }
    if (M && !key) { const text = (window.OWN_UNITS || []).find((t) => titleOf(t) === full(String(mech || ""))); if (text) { key = "made:" + full(String(mech)); made.set(key, text); } }
    found.set(mech, key); return key;
  };
  // A DESIGN OF THE PLAYER'S OWN has no file in unit_models/ (those are made ahead, one a chassis in the library). The page puts the unit files of such units in `OWN_UNITS` (play_report.js) and
  // the body is built here from the file, by the warbook's own builder (mech_build.js): the chassis name picks the look, so a design looks the same every time (the owner, 2026-12-26)
  const made = new Map(), titleOf = (t) => { const c = /^chassis:(.*)$/im.exec(t), m = /^model:(.*)$/im.exec(t), old = t.split(/\r?\n/, 3); return full(c ? c[1] + (m ? m[1] : "") : (old[1] || "") + (old[2] || "")); };
  const script = (src) => new Promise((ok, no) => { const s = document.createElement("script"); s.src = src; s.onload = ok; s.onerror = no; document.head.appendChild(s); });
  let builder = null;
  const build = async (key) => { await (builder = builder || (window.MechBuild ? Promise.resolve() : script("mech_blocks.js").then(() => script("mech_build.js")))); const B = window.MechBuild, u = B.parse(made.get(key)); return B.pieces(B.build(u, B.look(u))); };
  const bytes = (b) => Uint8Array.from(atob(b), (c) => c.charCodeAt(0));
  // A MODEL FETCHED WHEN IT IS FIRST NEEDED: `files` (chassis hash -> the name of its file in unit_models/) lists models that did not come with the page. Until its file is here a unit
  // keeps its token; then every board is drawn anew and the page is told ("unit-model"). A file that does not come is not asked for again.
  const asked = new Map(), boards = new Set();
  const fetchModel = (key) => {
    if (asked.has(key)) return asked.get(key);
    const got = (key.startsWith("made:") ? build(key) : fetch("unit_models/" + key + ".json").then((r) => { if (!r.ok) throw new Error(r.status); return r.json(); })).then((m) => { window.UNIT_MODELS.models[key] = m; redo();
      window.dispatchEvent(new CustomEvent("unit-model", { detail: key })); }).catch(() => {});
    asked.set(key, got); return got;
  };
  const redo = () => { for (const V of boards) { if (V.disposed) { boards.delete(V); continue; } if (!V.M) continue; V.buildUnits(); V.request(); } };
  // the warbook, open in another window, saved or deleted a look: every board and picture here wears it at once
  window.addEventListener("storage", (e) => { if (e.key !== "warbook_models" && e.key !== null) return; readOwn(); found.clear(); for (const k of [...built.keys()]) if (k.startsWith("own:")) built.delete(k); redo(); window.dispatchEvent(new CustomEvent("unit-looks")); window.dispatchEvent(new CustomEvent("unit-model")); });
  // the key of a unit's model once its file is here; null: it has none
  const ready = async (mech) => { const k = keyOf(mech); if (k && !window.UNIT_MODELS.models[k]) await fetchModel(k); return k && window.UNIT_MODELS.models[k] ? k : null; };
  // a model's pieces as shapes, made once and shared by every unit that wears it (`keep`: tabletop.js disposeGroup leaves them alone)
  const shapes = (key) => {
    if (built.has(key)) return built.get(key);
    const T = window.THREE, k = window.UNIT_MODELS.unit;
    const list = window.UNIT_MODELS.models[key].map(([name, parent, at, pos, tone]) => {
      const p = Float32Array.from(new Int16Array(bytes(pos).buffer), (v) => v / k), t = bytes(tone), c = new Float32Array(p.length);
      t.forEach((v, i) => c.fill(v / 255, i * 9, i * 9 + 9));
      const g = new T.BufferGeometry(); g.setAttribute("position", new T.BufferAttribute(p, 3)); g.setAttribute("color", new T.BufferAttribute(c, 3)); g.computeVertexNormals(); g.userData.keep = true;
      const e = new T.EdgesGeometry(g, 25); e.userData.keep = true;
      return { name, parent, at, g, e };
    });
    built.set(key, list); return list;
  };
  const near = (a) => ((a % 360) + 540) % 360 - 180;   // an angle as -180 .. 180

  // V: tabletop.js's scene; R: a hex's radius; ST: the view's settings (`models`: on or off)
  function attach(V, R, ST) {
    const T = window.THREE, X = new T.Vector3(1, 0, 0), Q = new T.Quaternion(), P = new T.Vector3(), E = new T.Vector3(), BASE = R * 0.08, figs = (V.figs = new Map());   // unit id -> where it is shown now, where it is going, and its joints
    V.figBase = BASE; V.figPace = 0; V.figMoves = 0;
    boards.add(V);
    V.figured = (u) => { const k = ST.models === false || u.kind || u.pic ? null : keyOf(u.mech); if (k && !window.UNIT_MODELS.models[k]) { fetchModel(k); return null; } return k; };
    // HOW TALL IT STANDS (the owner, 2026-12-24: "20 tonners as just barely 2 levels tall, 100 ton mechs exactly 2 levels tall, and a 200 ton mech exactly 3 levels tall"; the first art project's
    // law): mass goes with the cube of height, inside the rules' band. 20 tons 1.17 levels (just into the second), 55: 1.64, 100: 2; a superheavy 125: 2.56, 200: 3. The LOOK only: the rules
    // count every 'Mech as two levels and every superheavy as three (los.rs). A body may reach past its base (the owner, the same day)
    V.figLevels = (u) => { const t = Math.max(10, u.tons || 50); return t > 100 ? 3 * Math.cbrt(Math.min(t, 200) / 200) : 2 * Math.cbrt(t / 100); };
    V.figTop = (u) => V.baseH / 2 * V.figLevels(u);
    // THE LEVEL GUIDE (the owner, 2026-12-24: "give the base its Hex wirefram with ticks for levels? Nearly transparent, but a guide for measuring levels"): the edges of the space the RULES give the
    // unit, in terrain levels from its tile up (two, a superheavy three, one less when prone), a ring at each level and a tick at each half.
    // Faint on every figure and bright on the selected one (the owner, the same day: "wire frame also becomes part of the 'You have selected this' visual feedback").
    // Never across a 'Mech (the owner: "wire mesh transparent where it would be in front of the model"): every body marks the pixels it is drawn on in the stencil (`MASK`, on its paint), and the
    // guide, drawn after the ground, skips the marked ones. The renderer must be made with `stencil: true` (tabletop.js); without it the lines only cross the body as before
    const MASK = { stencilWrite: true, stencilRef: 1, stencilZPass: T.ReplaceStencilOp }, UNMASKED = { stencilWrite: true, stencilRef: 1, stencilFunc: T.NotEqualStencilFunc };
    const guide = (g, h, r, u, col) => {
      const lv = V.baseH / 2, n = ((u.tons || 0) > 100 ? 3 : 2) - (u.prone ? 1 : 0), p = [], at = (i, y, k = 1) => [h.x + r * k * Math.cos(i * Math.PI / 3), h.top + y, h.z + r * k * Math.sin(i * Math.PI / 3)];
      for (let i = 0; i < 6; i++) { p.push(...at(i, 0), ...at(i, n * lv)); for (let l = 1; l <= n; l++) p.push(...at(i, l * lv), ...at(i + 1, l * lv), ...at(i, (l - 0.5) * lv), ...at(i, (l - 0.5) * lv, 0.88)); }
      const geo = new T.BufferGeometry(); geo.setAttribute("position", new T.Float32BufferAttribute(p, 3));
      const m = new T.LineSegments(geo, new T.LineBasicMaterial({ color: u.sel ? 0xffffff : new T.Color(0xffffff).lerp(col, 0.35), ...UNMASKED, transparent: true, opacity: u.sel ? 0.95 : u.ghost ? 0.15 : 0.4, depthWrite: false })); m.renderOrder = 5; m.userData.guide = n; g.add(m);
    };
    // THE BASE'S OUTLINE, part of the scene so that a leg can stand in front of it (the owner, 2026-12-24: "You can see its own base through its foot"; before, the page drew it over the picture): the
    // team's colour, white and wider on the selected unit, dashed on an enemy
    const rim = (g, h, r, u, col) => {
      const p = [], a = 0.97, b = u.sel ? 1.13 : 1.04, n = u.foe ? 4 : 1, on = u.foe ? 0.62 : 1, y = h.top + BASE + 0.3;
      const at = (i, t, k) => { const c = [i, i + 1].map((j) => [Math.cos(j * Math.PI / 3), Math.sin(j * Math.PI / 3)]); return [h.x + r * k * (c[0][0] + (c[1][0] - c[0][0]) * t), y, h.z + r * k * (c[0][1] + (c[1][1] - c[0][1]) * t)]; };
      for (let i = 0; i < 6; i++) for (let k = 0; k < n; k++) { const s = (k + (1 - on) / 2) / n, e = s + on / n, q = [at(i, s, a), at(i, s, b), at(i, e, b), at(i, e, a)]; p.push(...q[0], ...q[1], ...q[2], ...q[0], ...q[2], ...q[3]); }
      const geo = new T.BufferGeometry(); geo.setAttribute("position", new T.Float32BufferAttribute(p, 3)); g.add(new T.Mesh(geo, new T.MeshBasicMaterial({ color: u.sel ? 0xffffff : col, side: T.DoubleSide })));
    };
    // where the torso is turned to: an amber arrow at the base's edge
    const torsoMark = (g, h, r, u) => { const an = (FACE[u.torso] || 0) * D2R, d = [Math.sin(an), -Math.cos(an)], y = h.top + BASE + 0.9, q = (a, b) => [h.x + (d[0] * a - d[1] * b) * r, y, h.z + (d[1] * a + d[0] * b) * r], geo = new T.BufferGeometry();
      geo.setAttribute("position", new T.Float32BufferAttribute([...q(0.84, 0), ...q(0.6, 0.15), ...q(0.6, -0.15)], 3)); g.add(new T.Mesh(geo, new T.MeshBasicMaterial({ color: 0xffb000, side: T.DoubleSide }))); };
    // how far a model's feet reach from its middle (model units)
    const reach = (key) => Math.max(...shapes(key).filter((p) => p.name.startsWith("ankle_")).map((p) => { const v = p.g.getAttribute("position"); let m = 0; for (let i = 0; i < v.count; i++) m = Math.max(m, Math.hypot(v.getX(i) + p.at[0], v.getZ(i) + p.at[2])); return m; }), 0);
    // put unit u (tabletop.js buildUnits) into the group g, standing on hex h with a base of radius r
    V.addFig = (g, u, h, r, key) => {
      const op = u.ghost ? 0.45 : 1, col = new T.Color(u.colour || "#888"), root = new T.Group(); g.add(root);
      const bg = new T.CylinderGeometry(r, r, BASE, 6, 1); bg.rotateY(Math.PI / 2);
      const base = new T.Mesh(bg, new T.MeshLambertMaterial({ color: col, transparent: !!u.ghost, opacity: op })); base.position.set(h.x, h.top + BASE / 2, h.z); root.add(base);
      if (!u.ghost) V.frontFace(root, h, u, r, BASE, V.baseH / 2);
      if (!u.ghost) { rim(root, h, r, u, col); if (u.torso && u.torso !== u.facing) torsoMark(root, h, r, u); }
      if (ST.guide !== false) guide(root, h, r, u, col);
      const body = new T.Group(), hips = new T.Group(), s = (V.figTop(u) - BASE) / 10;   // its crown, base and all, is at its height over the tile
      body.position.set(h.x, h.top + BASE, h.z); body.scale.setScalar(s); body.add(hips); root.add(body);
      const paint = new T.MeshLambertMaterial({ ...MASK, vertexColors: true, color: new T.Color(0xffffff).lerp(col, 0.3), transparent: !!u.ghost, opacity: op });
      const ink = new T.LineBasicMaterial({ color: 0x14181d, transparent: true, opacity: u.ghost ? 0.25 : 0.7 }), J = {};
      for (const p of shapes(key)) { const q = p.name === "pelvis" ? hips : new T.Group(), o = p.parent && J[p.parent];
        q.userData.at = p.at; if (o) { q.position.set(...p.at.map((v, i) => v - o.userData.at[i])); o.add(q); }
        J[p.name] = q; q.add(new T.Mesh(p.g, paint), new T.LineSegments(p.e, ink)); }
      // the legs: where each joint is, the way it folds (a middle joint that points back folds the other way), and for one of three or four the line its knee folds about
      const three = !!J.hip_C, four = !!J.hip_FL, legs = LEGS.filter(([s]) => J["ankle_" + s]).map(([s, ph]) => { const [H, K, A] = ["hip_", "knee_", "ankle_"].map((k) => new T.Vector3(...J[k + s].userData.at)), out = Math.atan2(A.x, A.z);
        const thigh = K.clone().sub(H), shin = A.clone().sub(K), bend = three || four ? K.clone().sub(H).negate().cross(shin) : null;   // bend: the line the knee folds about, for a leg whose foot is put in its place
        if (bend) { if (bend.length() < 0.01) bend.copy(X); bend.normalize(); }
        const high = (a) => A.clone().sub(H).applyAxisAngle(X, a * SWING * D2R).y;
        return { ph, off: Math.abs(high(1) - high(-1)), hip: J["hip_" + s], knee: J["knee_" + s], ankle: J["ankle_" + s], H, K, A, thigh, shin, out, bend, open: thigh.clone().negate().angleTo(shin), back: K.z < (H.z + A.z) / 2 - 0.05 ? -1 : 1 }; });
      if (legs.length === 2 && legs.some((g) => g.off > LEVEL2)) for (const g of legs) { g.bend = g.K.clone().sub(g.H).negate().cross(g.shin); if (g.bend.length() < 0.01) g.bend.copy(X); g.bend.normalize(); }
      const to = { x: h.x, y: h.top, z: h.z, yaw: FACE[u.facing] || 0, twist: u.torso ? near((FACE[u.torso] || 0) - (FACE[u.facing] || 0)) : 0, down: u.prone ? 1 : 0 };
      const id = u.id, was = u.ghost ? null : figs.get(id), now = performance.now(), f = was && was.key === key ? was : { key, at: { ...to }, tw: {}, foot: -1, step: 0, swing: [0, 0, 0], hold: to.yaw };
      // from where it is shown to where the page now says it is: a step takes the playback's time for one hex; a change with no move playing (an undo, a new turn's state) is there at once
      const go = (k, ms) => { if (f.to && f.to[k] === to[k]) return; if (!f.to || !ms) { f.at[k] = to[k]; delete f.tw[k]; } else f.tw[k] = { a: f.at[k], d: k === "yaw" ? near(to[k] - f.at[k]) : to[k] - f.at[k], t0: now, ms }; };
      f.legs = legs;
      if (f.to) { const far = Math.hypot(to.x - f.at.x, to.z - f.at.z), ms = V.figPace > 0 && far < R * 2.2 ? V.figPace : 0, moved = f.to.x !== to.x || f.to.z !== to.z, turned = f.to.yaw !== to.yaw;
        go("x", ms); go("y", ms); go("z", ms); go("yaw", V.figPace > 0 ? Math.min(TURN_MS, V.figPace) : 0); go("twist", TWIST_MS); go("down", FALL_MS);
        if (V.figPace > 0 && ((moved && ms && far > 1) || (turned && !three))) {
          // ONE STEP A HEX: the next leg swings from behind to the front while the others, on the ground, go back under the 'Mech: two legs change places, of three each goes back by half
          // THREE LEGS DO NOT TURN WITH THEIR FEET (the owner, 2026-12-24: "tripods don't really turn with their feet, they just turn their torso and move forward"): a turn is the
          // torso's alone, the stance keeps the way it stands (`hold`), and the first step is taken by whichever leg is on the left of the new way ahead
          if (three && !f.step) { const off = (g) => Math.abs(near(g.out / D2R + (to.yaw - f.hold) - 60)); f.foot = f.legs.indexOf([...f.legs].sort((a, b) => off(a) - off(b))[0]) - 1 + f.legs.length; }
          const n = three ? 3 : 2, k = moved ? 1 : 0.35, from = f.swing.slice(); f.foot = (f.foot + 1) % n;
          f.step = { t0: now, ms: ms || V.figPace, k, from, to: from.map((v, i) => (i === f.foot ? k : Math.max(-k, v - 2 * k / (n - 1)))) }; } }
      f.to = to; f.legs = legs; f.fly = null; f.root = root; f.body = body; f.J = J; f.r = r; f.s = s;
      f.pull = three || four ? Math.min(three ? 9 : 1, Math.max(0, reach(key) - r * 0.84 / s)) : 0;   // three legs stand wide (four are long, and may stand over a little): on the small base of a shared hex the feet are drawn in, so that they stay on it and off the neighbours'
      if (!u.ghost) figs.set(id, f);
      pose(f, now);
    };
    // units that are gone are forgotten (called when the units are built anew)
    V.keepFigs = (ids) => { for (const k of [...figs.keys()]) if (!ids.has(k)) figs.delete(k); };
    // the joints and the place of one figure at time `now`; true while something still moves
    function pose(f, now) {
      let busy = false;
      for (const k of Object.keys(f.tw)) { const w = f.tw[k], p = Math.min(1, (now - w.t0) / w.ms), e = k === "x" || k === "y" || k === "z" ? p : p * p * (3 - 2 * p); f.at[k] = w.a + w.d * e; if (p >= 1) { f.at[k] = f.to[k]; delete f.tw[k]; } else busy = true; }
      // one step a hex: the legs swing from one side to the other, and come together when no next step follows
      let lift = 0;
      if (f.step) { const p = (now - f.step.t0) / f.step.ms; busy = true;
        if (p < 1) { f.swing = f.step.from.map((v, i) => v + (f.step.to[i] - v) * p); lift = Math.sin(Math.PI * p) * f.step.k; }
        else { const q = (now - f.step.t0 - f.step.ms) / SETTLE_MS; f.swing = f.step.to.map((v) => v * Math.max(0, 1 - q)); if (q >= 1) { f.step = 0; busy = Object.keys(f.tw).length > 0; } } }
      const { J, at, to } = f, fly = f.fly; let x = at.x, y = at.y, z = at.z;
      if (fly) { x = fly.x; y = fly.y; z = fly.z; }
      f.root.position.set(x - to.x, y - to.y, z - to.z);
      const three = f.legs.length === 3, four = f.legs.length === 4, placed = !!f.legs[0]?.bend, STRIDE = four ? STRIDE4 : three ? STRIDE3 : STRIDE2, flat = four ? 0 : at.down, stand = three ? f.hold : at.yaw, ahead = near(at.yaw - stand) * D2R, sink = placed ? (four ? SINK4 : three ? SINK3 : SINK2) * Math.max(...f.swing.map(Math.abs)) : 0;   // stand: the way the hips and the legs face
      if (J.waist_turn) J.waist_turn.rotation.y = -at.twist * D2R - ahead;
      let drop = 0;
      if (f.legs.length) { let low = Infinity;
        f.legs.forEach((g) => { const up = g.ph === f.foot ? lift : 0;
          if (g.bend) {   // ONE THAT IS PLACED (three or four legs, and a few of two): the foot is put where it belongs (on the ground, or lifted to step) and the hip and the knee follow it there
            P.copy(g.A).sub(g.H); P.x -= Math.sin(g.out) * f.pull; P.z -= Math.cos(g.out) * f.pull; if (fly) P.add(!three ? E.set(0, 0.8, 0) : E.set(-Math.sin(g.out) * 0.9, -0.5, -Math.cos(g.out) * 0.9));
            else P.add(E.set(-Math.sin(ahead) * STRIDE * f.swing[g.ph], (three ? RAISE3 : RAISE4) * up + sink + (four ? CROUCH4 * at.down * (g.H.y - g.A.y) : 0), Math.cos(ahead) * STRIDE * f.swing[g.ph]));
            const a = g.thigh.length(), b = g.shin.length(), d = Math.min(P.length(), (a + b) * 0.999), open = Math.acos(Math.max(-1, Math.min(1, (a * a + b * b - d * d) / (2 * a * b))));
            g.knee.quaternion.setFromAxisAngle(g.bend, open - g.open); E.copy(g.shin).applyQuaternion(g.knee.quaternion).add(g.thigh).normalize();
            g.hip.quaternion.setFromUnitVectors(E, P.normalize());
          } else {        // ONE OF TWO: rotation about x > 0 swings a hanging leg back
            g.hip.quaternion.setFromAxisAngle(X, (fly ? -TUCK * 0.6 : -SWING * f.swing[g.ph]) * D2R); g.knee.quaternion.setFromAxisAngle(X, g.back * (fly ? TUCK : BEND * up) * D2R);
          }
          Q.copy(g.hip.quaternion).multiply(g.knee.quaternion); g.ankle.quaternion.copy(Q).invert();   // the sole stays level
          low = Math.min(low, g.H.y + P.copy(g.thigh).applyQuaternion(g.hip.quaternion).y + P.copy(g.shin).applyQuaternion(Q).y - g.A.y); });
        drop = -low; }                                         // the lowest foot stays on the base
      const b = f.body; b.children[0].position.y = drop;
      // prone: flat on its front, in the middle of its base; on four legs it only lies down
      b.rotation.set(flat * 86 * D2R, (180 - stand) * D2R, 0, "YXZ");
      const an = stand * D2R, back = flat * 4.6 * f.s; b.position.set(to.x - Math.sin(an) * back, to.y + BASE + flat * 1.1 * f.s, to.z + Math.cos(an) * back);
      return busy;
    }
    // before every frame (tabletop.js render): true = another frame is wanted
    V.figTick = (now) => { let busy = false; for (const f of figs.values()) if (f.root.parent && (f.step || Object.keys(f.tw).length)) { busy = pose(f, now) || busy; V.figMoves++; } return busy; };
    // a jump: unit `id` is t (0..1) of the way from hex a to hex b, on an arc; `via`: the two hexes (or one twice) its path has in its middle, when it goes
    // round something (play_playback.js `pbVia`): the arc bends over them
    V.figFly = (id, a, b, t, via) => { const f = figs.get(id), p = V.hexOf(a), q = V.hexOf(b); if (!f || !p || !q) return; const d = Math.hypot(q.x - p.x, q.z - p.z);
      const m = via && via.map((h) => V.hexOf(h)), k = m && m[0] && m[1] ? 2 * t * (1 - t) : 0, bx = k ? k * (m[0].x + m[1].x - p.x - q.x) : 0, bz = k ? k * (m[0].z + m[1].z - p.z - q.z) : 0;
      f.fly = { x: p.x + (q.x - p.x) * t + bx, z: p.z + (q.z - p.z) * t + bz, y: p.top + (q.top - p.top) * t + 4 * t * (1 - t) * (R * 1.2 + d * 0.16) };
      f.at.x = f.fly.x; f.at.y = f.fly.y; f.at.z = f.fly.z; f.tw = {}; pose(f, performance.now()); V.figMoves++; };
    // how far a figure is shown from the hex the page has it in (world units), for the marks the page draws round its base
    V.figShift = (id) => { const f = figs.get(id); return f && f.root ? f.root.position : null; };
  }
  window.UnitFigs = { attach, keyOf, ready, shapes };
})();
