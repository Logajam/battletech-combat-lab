"use strict";
// MASS REPLAY (the owner, 2026-12-25: "simultaneously play back the events from multiple completed games at once. Its an option in the results tab.
// You can select the games to include from the list of games played out."). The picked battles are played on ONE 3D board at the same time, each
// unit a see-through piece, so games doing the same thing stack up solid and games that part come apart. Nothing is worked out again on screen:
// each battle's history (`history`, the same record a single replay reads) is cut down to what moves, fires and dies, then read like a script.
// The games are kept in step by TURN and PHASE. MOVEMENT IS BY UNIT (the owner, 2026-12-25: "The same unit is being animated sequentially ... which ever
// unit is moved first on a turn, all of those units would be played at once"): one beat a unit, in which every game moves its copy of it, whenever in its
// own turn that game did. Then all the weapons fire together, then the physical attacks, then the turn ends.
// Not shown: buildings coming down in play (each game knocks down different ones, and there is one board), smoke, fire and mines.
// THE BARRAGE (the owner, 2026-12-25: "Barrage should be in each individual game"): every game that reached the turn limit is wiped off the board after its
// last turn. They all reach it at the same beat, so one barrage serves them; it is seeded from the set's first battle (boardart.js `barrage`), its units
// stay until a strike reaches them, and the city comes down with it. A game decided earlier has left the board already and has none.
window.MassReplay = (function () {
  const R = 34, D2R = Math.PI / 180, FACE = { N: 0, NE: 60, SE: 120, S: 180, SW: 240, NW: 300 }, HEADING = ["N", "NE", "SE", "S", "SW", "NW"];
  const MAX_GAMES = 100;                                              // each history is a few MB while it is read, and every unit of every game is drawn
  const BEAT = { move: 0.6, fire: 1.2, phys: 0.9, end: 0.35 };        // seconds at speed 1
  const picked = new Set();
  let pickRun = null, loading = 0, P = null;                          // P: the replay on screen

  // ---------------------------------------------------------------- picking the games (the battle list of the Results tab, lab_results.js fillRange)
  function sync() { if (pickRun !== lab.run) { picked.clear(); pickRun = lab.run; } }
  function count() {
    sync();
    $("mass-go").textContent = `Replay together (${picked.size})`;
    $("mass-go").disabled = !picked.size || !!DEMO;
    $("mass-clear").disabled = !picked.size;
    $("mass-all").disabled = !!DEMO;
  }
  const cell = (sim) => { sync(); return `<td class="pick"><label><input type="checkbox" class="mass-pick" data-pick="${sim}" aria-label="Include battle ${sim} in the mass replay"${picked.has(sim) ? " checked" : ""}></label></td>`; };
  function full() { setStatus(`A mass replay takes at most ${MAX_GAMES} battles`); }
  function wire(table) {
    table.querySelectorAll(".mass-pick").forEach((box) => {
      // THE TICK'S TARGET is its whole cell and the battle's number beside it (the owner, 2026-12-25: "Can't click individual games in the results list for
      // mass replay. It opens up a replay of that game": the box alone was 13 px, and a near miss was the row's own "watch this battle")
      const cell = box.closest("td"), num = cell.nextElementSibling;
      cell.addEventListener("click", (e) => { e.stopPropagation(); if (e.target === cell) box.click(); });   // the label ticks the box by itself
      num.classList.add("pick"); num.addEventListener("click", (e) => { e.stopPropagation(); box.click(); });
      box.addEventListener("change", () => {
        sync();
        if (box.checked && picked.size >= MAX_GAMES) { box.checked = false; full(); }
        else if (box.checked) picked.add(+box.dataset.pick);
        else picked.delete(+box.dataset.pick);
        count();
      });
    });
  }
  // every battle the list shows (the Find battles filter), in order, up to the limit
  async function pickListed() {
    sync();
    const run = lab.run, filter = lab.filter, found = [];
    const walk = async (from, to) => {
      const bucket = bucketFor(to - from + 1), res = await api("results", { run, filter, from, to, bucket });
      if (res.in_range <= 100 || bucket === 1) { found.push(...res.battles.map((b) => b.sim)); return; }
      for (let i = 0; i < (res.buckets || []).length && found.length < MAX_GAMES; i++) if (res.buckets[i]) await walk(from + i * bucket, Math.min(to, from + (i + 1) * bucket - 1));
    };
    await walk(1, lab.runSetup.battles);
    if (lab.run !== run) return;
    picked.clear(); found.slice(0, MAX_GAMES).forEach((s) => picked.add(s));
    document.querySelectorAll("#battle-tree .mass-pick").forEach((b) => { b.checked = picked.has(+b.dataset.pick); });
    count();
    if (found.length > MAX_GAMES) setStatus(`Ticked the first ${MAX_GAMES} battles: a mass replay takes no more`);
  }

  // ---------------------------------------------------------------- one history into its script
  // A state is one array a unit: [hex, facing, prone, destroyed]. A beat is {state at its end, unit (the mover), path, shots [[from, to, hit]]}.
  function script(rec, sim) {
    const names = Object.keys(rec.mechs), at = new Map(names.map((n, i) => [n, i]));
    const read = (s) => names.map((n) => { const u = s.state[n]; return [u.hex, u.facing, u.prone ? 1 : 0, u.destroyed ? 1 : 0]; });
    const turns = [];
    let start = null;
    for (const s of fullStates(rec.steps)) {
      if (s.k === "deploy") { start = read(s); continue; }
      if (!turns[s.turn]) turns[s.turn] = { move: [], fire: null, phys: null, end: null };
      const T = turns[s.turn], events = s.ev ? rec.events.slice(s.ev[0], s.ev[1]) : [];
      const shots = events.filter((e) => (e.k === "ATTACK" || e.k.startsWith("PHYS_")) && at.has(e.u) && at.has(e.o)).map((e) => [at.get(e.u), at.get(e.o), !!e.ok]);
      if (s.k === "move") {
        const u = at.get(s.unit), route = events.find((e) => e.k === "MOVE_PATH" && e.u === s.unit), move = events.find((e) => e.k === "MOVE" && e.u === s.unit);
        // MOVE_PATH: "HEX/S/MP" a step, S = F, B (a hex walked), L, R (a turn in place) or E0-E5 (walked onto the board with that facing)
        const path = route ? route.w.split(" ").map((w) => { const [hex, how] = w.split("/"); return [hex, how]; }) : null;
        T.move.push({ state: read(s), unit: u, path, jump: !!(move && move.s === "jump") });
      } else if (s.k === "fire" || s.k === "fire_end") {
        T.fire = { state: read(s), shots: (T.fire ? T.fire.shots : []).concat(shots) };
      } else if (s.k === "phys" || s.k === "phys_end") {
        T.phys = { state: read(s), shots: (T.phys ? T.phys.shots : []).concat(shots) };
      } else T.end = { state: read(s), shots: [] };
    }
    return { sim, names, start, turns, winner: rec.result.winner, last: rec.result.turns, capped: rec.result.winner === "Draw" && rec.result.turns >= ((lab.runSetup || {}).max_turns || 100) };
  }

  // the games onto one clock: every turn has a movement beat for each unit that moves in any game, then fire, physical and the turn's end
  function timeline(games) {
    const beats = [], maxTurn = Math.max(...games.map((g) => g.turns.length - 1));
    const state = games.map((g) => g.start), frames = games.map(() => []), done = games.map(() => null);
    let clock = 0;
    for (let t = 1; t <= maxTurn; t++) {
      // the units in the order they are first moved: every game's first mover (the first game's ahead), then the second movers not yet listed, and so on
      const moves = Math.max(0, ...games.map((g) => (g.turns[t] ? g.turns[t].move.length : 0))), order = [];
      for (let i = 0; i < moves; i++) for (const g of games) { const m = g.turns[t] && g.turns[t].move[i]; if (m && m.unit !== undefined && !order.includes(m.unit)) order.push(m.unit); }
      const slots = order.map((u) => ["move", u]);
      slots.push(["fire"]);
      if (games.some((g) => g.turns[t] && g.turns[t].phys && g.turns[t].phys.shots.length)) slots.push(["phys"]);
      slots.push(["end"]);
      for (const [kind, u] of slots) {
        const b = beats.length;
        games.forEach((g, n) => {
          const T = g.turns[t], piece = !T ? null : kind === "move" ? T.move.find((m) => m.unit === u) : T[kind];
          const from = state[n];
          // a movement beat changes the one unit; whatever else its step did shows with the fire that follows
          const to = !piece ? from : kind === "move" ? from.map((x, i) => (i === u ? piece.state[i] : x)) : piece.state;
          frames[n][b] = { from, to, unit: piece && kind === "move" ? u : -1, path: piece ? piece.path : null, jump: !!(piece && piece.jump), shots: piece && piece.shots ? piece.shots : [] };
          state[n] = to;
          // the last thing a game does ends it
          if (done[n] === null && (!T ? t > g.last : kind === "end" && t >= g.turns.length - 1)) done[n] = b;
        });
        beats.push({ turn: t, kind, at: clock, len: BEAT[kind] });
        clock += BEAT[kind];
      }
    }
    // a game still open at the last beat (its record ends without a turn's end) is over there
    games.forEach((g, n) => { if (done[n] === null) done[n] = beats.length - 1; });
    // the barrage starts when the last beat of the games on the turn limit is over
    const over = games.flatMap((g, n) => (g.capped ? [beats[done[n]].at + beats[done[n]].len] : []));
    const barrageAt = over.length ? Math.max(...over) : null, T = BoardArt.BARRAGE;
    return { beats, frames, done, barrageAt, length: Math.max(clock + 1, barrageAt === null ? 0 : barrageAt + (T.SPREAD + T.HIT + T.FALL) / 1000 + 0.5) };
  }

  // ---------------------------------------------------------------- the 3D board
  const loadScript = (src) => new Promise((ok, bad) => { const s = document.createElement("script"); s.src = src; s.onload = ok; s.onerror = () => bad(new Error("could not load " + src)); document.head.appendChild(s); });
  async function load3d() {
    if (!window.THREE) await loadScript("three.min.js");
    if (!window.Tabletop) await loadScript("tabletop.js");
    if (!window.MECH_SPRITES) await loadScript("mechsprites.js").catch(() => {});
    if (!window.MECH_SPRITE_MAP) await loadScript("spritemap.js").catch(() => {});
    // the 3D 'Mechs (the desktop Lab does not serve them: its pieces stay pictures)
    if (!window.UNIT_MODELS) await loadScript("unit_models.js").catch(() => {});
    if (!window.UnitFigs) await loadScript("unit_figs.js").catch(() => {});
  }

  // A 'MECH'S MODEL AS ONE SHAPE (unit_figs.js `shapes`, its pieces at rest and joined): hundreds of figures can only be drawn as instances of one mesh a
  // unit, so they glide from hex to hex and do not work their legs
  function modelShape(key) {
    const list = UnitFigs.shapes(key), byName = Object.fromEntries(list.map((q) => [q.name, q])), root = list.find((q) => !q.parent || !byName[q.parent]);
    const points = [], normals = [], tones = [];
    for (const q of list) {
      const move = q === root ? [0, 0, 0] : q.at.map((v, i) => v - root.at[i]);
      const pos = q.g.getAttribute("position").array, nor = q.g.getAttribute("normal").array, col = q.g.getAttribute("color").array;
      for (let i = 0; i < pos.length; i++) { points.push(pos[i] + move[i % 3]); normals.push(nor[i]); tones.push(col[i]); }
    }
    const g = new THREE.BufferGeometry();
    for (const [name, data] of [["position", points], ["normal", normals], ["color", tones]]) g.setAttribute(name, new THREE.Float32BufferAttribute(data, 3));
    return g;
  }

  // Every game's pieces are INSTANCES: one mesh of hex bases for them all, and one mesh of pictures for each unit of the setup. (The play page's
  // own unit drawing makes new meshes whenever a unit moves; hundreds of pieces cannot be drawn that way.)
  function pieces(tt, rec, games, colours, keys) {
    const V = tt.three, names = games[0].names, teams = [...new Set(names.map((n) => rec.teams[n]))];
    const colour = names.map((n) => new THREE.Color(colours[rec.teams[n]] || colourOf(rec.teams[n])));
    const radius = names.map((n) => R * (0.5 + 0.36 * Math.max(0, Math.min(1, ((rec.mechs[n].tons || 50) - 20) / 80))));
    const see = () => ({ transparent: true, depthWrite: false, opacity: 1 });
    const baseGeo = new THREE.CylinderGeometry(1, 1, 1, 6, 1); baseGeo.rotateY(Math.PI / 2);
    const bases = new THREE.InstancedMesh(baseGeo, new THREE.MeshLambertMaterial(see()), games.length * names.length);
    bases.frustumCulled = false; bases.renderOrder = 20; V.scene.add(bases);
    const picGeo = new THREE.PlaneGeometry(1, 72 / 84); picGeo.rotateX(-Math.PI / 2);
    const pics = names.map((n, u) => {
      // a unit with a model stands as that figure on a thin base; the others (vehicles, and 'Mechs without one) keep the picture on a thick base
      const m = keys[u] ? new THREE.InstancedMesh(modelShape(keys[u]), new THREE.MeshLambertMaterial(Object.assign(see(), { vertexColors: true, color: new THREE.Color(0xffffff).lerp(colour[u], 0.3) })), games.length)
        : new THREE.InstancedMesh(picGeo, new THREE.MeshBasicMaterial(Object.assign(see(), { map: V.pictureOf(rec.mechs[n].name) })), games.length);
      m.frustumCulled = false; m.renderOrder = 21; V.scene.add(m); return m;
    });
    games.forEach((g, n) => names.forEach((_, u) => bases.setColorAt(n * names.length + u, colour[u])));
    // weapon fire: one line a shot (from, to), in the shooter's team colour; a miss is fainter
    const MAX_SHOTS = 6000, lineGeo = new THREE.BufferGeometry();
    lineGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(MAX_SHOTS * 6), 3));
    lineGeo.setAttribute("color", new THREE.BufferAttribute(new Float32Array(MAX_SHOTS * 6), 3));
    const lines = new THREE.LineSegments(lineGeo, new THREE.LineBasicMaterial({ vertexColors: true, transparent: true, opacity: 0.5, depthWrite: false, blending: THREE.AdditiveBlending }));
    lines.frustumCulled = false; lines.renderOrder = 25; V.scene.add(lines);
    // a unit destroyed: a short burst where it stood
    const MAX_BLASTS = 400, blasts = new THREE.InstancedMesh(new THREE.IcosahedronGeometry(1, 1), new THREE.MeshBasicMaterial({ color: 0xff9a30, transparent: true, opacity: 0.6, depthWrite: false, blending: THREE.AdditiveBlending }), MAX_BLASTS);
    blasts.frustumCulled = false; blasts.renderOrder = 26; V.scene.add(blasts);
    // the barrage's fireballs: an orange ball and a hot core inside it, a strike
    const MAX_FIRE = 320, ball = (color, opacity) => { const m = new THREE.InstancedMesh(new THREE.IcosahedronGeometry(1, 2), new THREE.MeshBasicMaterial({ color, transparent: true, opacity, depthWrite: false, blending: THREE.AdditiveBlending }), MAX_FIRE); m.frustumCulled = false; m.renderOrder = 27; m.count = 0; V.scene.add(m); return m; };
    const fire = [ball(0xff7a1a, 0.55), ball(0xffd24a, 0.75)];
    const tall = names.map((n) => { const t = Math.max(10, rec.mechs[n].tons || 50); return t > 100 ? 3 * Math.cbrt(Math.min(t, 200) / 200) : 2 * Math.cbrt(t / 100); });   // in levels, as unit_figs.js
    return { V, names, teams, colour, keys, tall, radius, bases, pics, lines, blasts, fire, MAX_SHOTS, MAX_BLASTS, MAX_FIRE, meshes: [bases, ...pics, lines, blasts, ...fire] };
  }

  const ease = (p) => p * p * (3 - 2 * p);
  let spare = null;                                                    // three.js is loaded only when a replay is opened: these are made then
  function scratch() { if (!spare) spare = { m: new THREE.Matrix4(), q: new THREE.Quaternion(), p: new THREE.Vector3(), s: new THREE.Vector3(), up: new THREE.Vector3(0, 1, 0), e: new THREE.Euler() }; return spare; }

  // where a unit of one game is, p of the way through its beat: {x, y (the foot), z, turn (degrees), prone} or null (not on the board)
  function place(V, f, u, p) {
    const a = f.from[u], b = f.to[u], dest = V.hexOf(b[0]) || V.hexOf(a[0]);
    if (!dest) return null;
    const stand = (h, facing, prone) => ({ x: h.x, y: h.top, z: h.z, turn: FACE[facing] || 0, prone });
    if (f.unit !== u || p >= 1) return V.hexOf(b[0]) ? stand(V.hexOf(b[0]), b[1], b[2]) : null;
    if (f.path && f.path.length && !f.jump) {
      // the route's points: where it was, then each step's hex and facing
      const points = [];
      let facing = a[0] ? a[1] : b[1];
      if (V.hexOf(a[0])) points.push([V.hexOf(a[0]), facing]);
      for (const [hex, how] of f.path) {
        if (how && how[0] === "E") facing = HEADING[+how.slice(1)];
        else if (how === "L" || how === "R") facing = HEADING[(HEADING.indexOf(facing) + (how === "R" ? 1 : 5)) % 6];
        const h = V.hexOf(hex); if (h) points.push([h, facing]);
      }
      if (points.length > 1) {
        const x = p * (points.length - 1), i = Math.min(points.length - 2, Math.floor(x)), k = x - i, [h0, f0] = points[i], [h1, f1] = points[i + 1];
        const turn = (FACE[f0] || 0) + ((((FACE[f1] || 0) - (FACE[f0] || 0)) % 360 + 540) % 360 - 180) * k;
        return { x: h0.x + (h1.x - h0.x) * k, y: h0.top + (h1.top - h0.top) * k, z: h0.z + (h1.z - h0.z) * k, turn, prone: a[2] };
      }
    }
    const from = V.hexOf(a[0]) || dest, k = ease(p), over = f.jump ? Math.sin(Math.PI * p) * R * 2.5 : 0;
    return { x: from.x + (dest.x - from.x) * k, y: from.top + (dest.top - from.top) * k + over, z: from.z + (dest.z - from.z) * k, turn: FACE[b[1]] || 0, prone: b[2] };
  }

  // the barrage at time `ms` after it began (below 0: not yet): the hexes struck so far; the fireballs, the falling buildings and the gone trees are set to
  // match, forwards or backwards (the time slider)
  function strikes(ms) {
    const { V, fire, MAX_FIRE } = P.pieces, S = scratch(), { HIT, FALL, BLAST } = BoardArt.BARRAGE, B = P.barrage;
    const struck = new Map();                                          // hex -> when its damage landed
    let balls = 0;
    if (ms >= 0) for (const b of B.plan) {
      const lands = b.from + HIT;
      if (ms >= lands) for (const h of b.hit) if (!struck.has(h) || struck.get(h) > lands) struck.set(h, lands);
      const k = (ms - b.from) / BLAST, h = V.hexOf(b.hex);
      if (k <= 0 || k >= 1 || !h || balls >= MAX_FIRE) continue;
      const r = R * 2.6 * (1 - (1 - Math.min(1, k * 1.15)) ** 2) * (k < 0.5 ? 1 : (1 - k) * 2);
      fire.forEach((m, i) => { const size = r * (i ? 0.55 : 1); S.q.identity(); S.p.set(h.x, h.top + r * 0.3, h.z); S.s.set(size, size * 0.8, size); S.m.compose(S.p, S.q, S.s); m.setMatrixAt(balls, S.m); });
      balls++;
    }
    fire.forEach((m) => { m.count = balls; m.instanceMatrix.needsUpdate = true; });
    // when the last one is down, the board shows their rubble (as the live barrage leaves it); back on the slider, they stand again
    const down = ms >= BoardArt.BARRAGE.SPREAD + HIT + FALL;
    if (down !== B.down) { B.down = down; P.tt.changeBoard(down ? B.rubble : B.standing); B.fallen.clear(); B.razed = 0; V.raze(null); }
    if (!down) for (const l of B.buildings) {
      const t = struck.has(l) ? Math.min(0.999, (ms - struck.get(l)) / FALL) : 0;      // short of 1: tabletop.js would clear every building's dust there
      if (t !== (B.fallen.get(l) || 0)) { B.fallen.set(l, t); V.collapse([l], t); }
    }
    const flat = [...struck.keys()].filter((l) => !B.isBuilding.has(l));
    if (flat.length !== B.razed) { V.raze(null); if (flat.length) V.raze(flat); B.razed = flat.length; }
    return struck;
  }

  function draw() {
    const { V, names, keys, tall, radius, bases, pics, lines, blasts, colour, MAX_SHOTS, MAX_BLASTS } = P.pieces, { beats, frames, done } = P.line;
    const S = scratch(), baseH = V.baseH;
    let b = 0, hi = beats.length - 1;
    while (b < hi) { const mid = (b + hi + 1) >> 1; if (beats[mid].at <= P.t) b = mid; else hi = mid - 1; }
    const beat = beats[b], since = P.t - beat.at, p = Math.min(1, Math.max(0, since / beat.len));
    const lp = lines.geometry.attributes.position, lc = lines.geometry.attributes.color;
    let shot = 0, burst = 0, running = 0, wiped = 0;
    const barrageMs = P.line.barrageAt === null ? -1 : (P.t - P.line.barrageAt) * 1000, struck = P.line.barrageAt === null ? new Map() : strikes(barrageMs);
    const put = (mesh, i, x, y, z, turn, sx, sy, sz) => { S.q.setFromAxisAngle(S.up, -turn * D2R); S.p.set(x, y, z); S.s.set(sx, sy, sz); S.m.compose(S.p, S.q, S.s); mesh.setMatrixAt(i, S.m); };
    const hide = (mesh, i) => put(mesh, i, 0, 0, 0, 0, 0, 0, 0);
    P.games.forEach((g, n) => {
      const f = frames[n][b], end = done[n], over = b > end || (b === end && p >= 1);
      if (!over) running++;
      // a finished game leaves the board, the winners too, over the second after its last beat
      // (a game on the turn limit stays where it stands for the barrage to take)
      const last = beats[end], gone = P.clear && !g.capped ? Math.min(1, Math.max(0, P.t - (last.at + last.len))) : 0;
      const where = names.map((_, u) => (f.to[u][3] && (f.from[u][3] || p > 0.7) ? null : g.capped && over && struck.has(String(f.to[u][0]).replace(/i$/, "")) ? null : place(V, f, u, p)));
      if (g.capped && over && where.every((w) => !w)) wiped++;
      names.forEach((_, u) => {
        const w = where[u], i = n * names.length + u;
        if (!w || gone >= 1) { hide(bases, i); hide(pics[u], n); }
        else {
          const r = radius[u] * (1 - gone * 0.5);
          if (keys[u]) {
            const h = R * 0.08, s = ((baseH / 2) * tall[u] - h) / 10 * (1 - gone);   // the crown at the figure's height over the tile
            put(bases, i, w.x, w.y + h / 2, w.z, 0, r, h * (1 - gone), r);
            const an = w.turn * D2R, down = w.prone ? 1 : 0, back = down * 4.6 * s;      // prone: flat on its front, in the middle of its base
            S.e.set(down * 86 * D2R, (180 - w.turn) * D2R, 0, "YXZ"); S.q.setFromEuler(S.e);
            S.p.set(w.x - Math.sin(an) * back, w.y + h + down * 1.1 * s, w.z + Math.cos(an) * back); S.s.set(s, s, s); S.m.compose(S.p, S.q, S.s); pics[u].setMatrixAt(n, S.m);
          } else {
            const h = (w.prone ? baseH / 2 : baseH) * (1 - gone);
            put(bases, i, w.x, w.y + h / 2, w.z, 0, r, h, r);
            put(pics[u], n, w.x, w.y + h + 0.6, w.z, w.turn, r * 2.1, 1, r * 2.1);
          }
        }
        if (f.to[u][3] && !f.from[u][3] && p > 0.7 && p < 1 && burst < MAX_BLASTS) {
          const h = V.hexOf(f.to[u][0] || f.from[u][0]), k = (p - 0.7) / 0.3;
          if (h) put(blasts, burst++, h.x, h.top + baseH, h.z, 0, R * (0.4 + 1.2 * k), R * (0.4 + 1.2 * k), R * (0.4 + 1.2 * k));
        }
      });
      if (!f.shots.length || p >= 1 || gone >= 1) return;
      for (const [from, to, hit] of f.shots) {
        const a = V.hexOf(f.from[from][0]), z = V.hexOf(f.from[to][0]);
        if (!a || !z || shot >= MAX_SHOTS) continue;
        const k = (hit ? 1 : 0.35) * Math.min(1, p * 4) * Math.min(1, (1 - p) * 3), c = colour[from];
        lp.setXYZ(shot * 2, a.x, a.top + baseH + 4, a.z); lp.setXYZ(shot * 2 + 1, z.x, z.top + baseH + 4, z.z);
        lc.setXYZ(shot * 2, c.r * k, c.g * k, c.b * k); lc.setXYZ(shot * 2 + 1, c.r * k, c.g * k, c.b * k);
        shot++;
      }
    });
    lines.geometry.setDrawRange(0, shot * 2); lp.needsUpdate = lc.needsUpdate = true;
    blasts.count = burst; blasts.instanceMatrix.needsUpdate = true;
    bases.instanceMatrix.needsUpdate = true; pics.forEach((m) => { m.instanceMatrix.needsUpdate = true; });
    V.render();
    const phase = { move: "Movement", fire: "Weapon fire", phys: "Physical attacks", end: "End of turn" }[beat.kind];
    const tally = {};
    P.games.forEach((g, n) => { if (b > done[n] || (b === done[n] && p >= 1)) tally[g.winner] = (tally[g.winner] || 0) + 1; });
    $("mass-what").textContent = `Turn ${beat.turn}, ${phase.toLowerCase()}. ${running} of ${P.games.length} games still running.`
      + (Object.keys(tally).length ? " Finished: " + Object.entries(tally).map(([w, k]) => `${w} ${k}`).join(", ") + "." : "")
      + (barrageMs >= 0 ? ` Turn limit: the barrage (${wiped} game${wiped === 1 ? "" : "s"} wiped).` : "");
  }

  function tick(now) {
    if (!P) return;
    const dt = Math.min(0.1, (now - (P.now || now)) / 1000);
    P.now = now;
    if (P.playing) {
      P.t = Math.min(P.line.length, P.t + dt * P.speed);
      if (P.t >= P.line.length) play(false);
      $("mass-time").value = P.t;
      P.dirty = true;
    }
    if (P.dirty) { P.dirty = false; draw(); }
    P.raf = requestAnimationFrame(tick);
  }
  function play(on) {
    if (!P) return;
    if (on && P.t >= P.line.length) P.t = 0;
    P.playing = on; P.dirty = true;
    $("mass-play").textContent = on ? "Pause" : "Play";
  }
  function opacity(v) {
    if (!P) return;
    const [bases, ...pics] = P.pieces.meshes.slice(0, -4);
    bases.material.opacity = v; pics.forEach((m) => { m.material.opacity = Math.min(1, v * 1.4); });
    P.dirty = true;
  }

  // ---------------------------------------------------------------- open and close
  async function open() {
    sync();
    const sims = [...picked].sort((a, b) => a - b), run = lab.run;
    if (!sims.length) return;
    close();
    const mine = ++loading, host = $("mass-board"), what = $("mass-what");
    $("page-mass").hidden = false;
    $("mass-controls").hidden = true;
    what.textContent = `Reading ${sims.length} battles...`;
    try {
      await load3d();
      // each battle is played again from its seed and cut down at once; the desktop Lab does four at a time, the browser build one
      const recs = new Array(sims.length);
      let next = 0, read = 0, first = null;
      const worker = async () => {
        while (next < sims.length && mine === loading) {
          const i = next++, rec = await api("history", { run, sim: sims[i] });
          if (rec.error) throw new Error(`battle ${sims[i]}: ${rec.error}`);
          const hexes = JSON.stringify(rec.board.hexes);
          if (!first) first = { board: rec.board, hexes, mechs: rec.mechs, teams: rec.teams, colours: rec.colours || {} };
          recs[i] = { hexes, script: script(rec, sims[i]) };
          if (mine === loading) what.textContent = `Reading battles: ${++read} of ${sims.length}`;
        }
      };
      await Promise.all(Array.from({ length: window.LAB_WASM ? LAB_WASM.readers : 4 }, worker));
      if (window.LAB_WASM) LAB_WASM.releaseReaders();      // each holds a whole engine
      if (mine !== loading) return;
      // one board only: a run over several maps shows the games on the first picked battle's map
      const games = recs.filter((r) => r.hexes === recs[0].hexes).map((r) => r.script);
      const left = recs.length - games.length;
      const head = first.hexes === recs[0].hexes ? first : await api("history", { run, sim: sims[0] });
      if (mine !== loading) return;
      // the set's first battle seeds the barrage: the same set, the same barrage, whichever of its battles are ticked
      const one = await api("results", { run, filter: {}, from: 1, to: 1, bucket: 1 });
      if (mine !== loading) return;
      const seed = (((one || {}).battles || [])[0] || {}).seed || (lab.runSetup || {}).seed || 1;
      const labels = Object.keys(head.board.hexes), buildings = labels.filter((l) => head.board.hexes[l].b);
      const tt = Tabletop.create(host, { settings: { cut: false, fx: false } });
      tt.setBoard(head.board);
      const keys = await Promise.all(games[0].names.map((n) => (window.UnitFigs && !head.mechs[n].kind ? UnitFigs.ready(head.mechs[n].name) : null)));
      if (mine !== loading) { tt.dispose(); return; }
      P = { tt, games, line: timeline(games), pieces: pieces(tt, head, games, head.colours || {}, keys), t: 0, speed: +$("mass-speed").value, clear: $("mass-clearover").checked, playing: false, dirty: true };
      const rubble = Object.assign({}, head.board, { hexes: Object.assign({}, head.board.hexes) });
      for (const l of buildings) {
        const h = head.board.hexes[l], f = Object.fromEntries(Object.entries(h.f || {}).filter(([n]) => n !== "building" && n !== "fire" && !n.startsWith("bldg_")));
        rubble.hexes[l] = { l: BoardArt.groundOf(h), f: Object.assign(f, { rubble: "1" }) };
      }
      P.barrage = { plan: BoardArt.barrage(labels, seed, BoardArt.sides(head)), buildings, isBuilding: new Set(buildings), fallen: new Map(), razed: 0, down: false, standing: head.board, rubble };
      $("mass-time").max = P.line.length; $("mass-time").value = 0;
      const see = Math.round(100 * Math.max(0.25, Math.min(1, 1.8 / Math.sqrt(games.length))));
      $("mass-see").value = see; opacity(see / 100);
      $("mass-controls").hidden = false;
      $("mass-note").textContent = left ? `${left} of the ticked battles were fought on another map and are left out.` : "";
      play(true);
      P.raf = requestAnimationFrame(tick);
    } catch (e) {
      if (mine === loading) what.textContent = "The mass replay could not be made: " + e.message;
    }
  }
  function close() {
    loading++;
    $("page-mass").hidden = true;
    if (!P) return;
    cancelAnimationFrame(P.raf);
    for (const m of P.pieces.meshes) { P.tt.three.scene.remove(m); if (!m.geometry.userData.keep) m.geometry.dispose(); m.material.dispose(); }
    P.tt.dispose();
    P = null;
  }

  // ---------------------------------------------------------------- the controls; the camera by hand
  function camera(host) {
    const down = new Map();                                            // pointer id -> where it is
    host.addEventListener("contextmenu", (e) => e.preventDefault());
    host.addEventListener("wheel", (e) => { if (!P) return; e.preventDefault(); P.tt.zoom(Math.exp(e.deltaY * 0.0012), e.clientX, e.clientY); }, { passive: false });
    host.addEventListener("pointerdown", (e) => { host.setPointerCapture(e.pointerId); down.set(e.pointerId, { x: e.clientX, y: e.clientY }); });
    host.addEventListener("pointermove", (e) => {
      const was = down.get(e.pointerId); if (!was || !P) return;
      const now = { x: e.clientX, y: e.clientY }; down.set(e.pointerId, now);
      if (down.size > 1) { const [a, b] = [...down.values()]; P.tt.pinch(a, b); return; }
      if (e.buttons & 2 || e.shiftKey) P.tt.orbitBy(now.x - was.x, now.y - was.y); else P.tt.panBy(now.x - was.x, now.y - was.y, now.x, now.y);
    });
    const up = (e) => { if (down.delete(e.pointerId) && down.size < 2 && P) P.tt.pinchEnd(); };
    host.addEventListener("pointerup", up);
    host.addEventListener("pointercancel", up);
  }
  function start() {
    $("mass-go").addEventListener("click", open);
    $("mass-all").addEventListener("click", pickListed);
    $("mass-clear").addEventListener("click", () => { picked.clear(); document.querySelectorAll("#battle-tree .mass-pick").forEach((b) => { b.checked = false; }); count(); });
    $("mass-close").addEventListener("click", close);
    $("mass-play").addEventListener("click", () => play(P && !P.playing));
    $("mass-time").addEventListener("input", () => { if (!P) return; play(false); P.t = +$("mass-time").value; });
    $("mass-speed").addEventListener("change", () => { if (P) P.speed = +$("mass-speed").value; });
    $("mass-see").addEventListener("input", () => opacity(+$("mass-see").value / 100));
    $("mass-clearover").addEventListener("change", () => { if (P) { P.clear = $("mass-clearover").checked; P.dirty = true; } });
    const cams = () => { $("mass-orbit").setAttribute("aria-pressed", !!(P && P.tt.orbit())); $("mass-free").setAttribute("aria-pressed", !!(P && P.tt.free())); };
    $("mass-orbit").addEventListener("click", () => { if (!P) return; P.tt.onOrbit(cams); P.tt.orbit(!P.tt.orbit()); cams(); });
    $("mass-free").addEventListener("click", () => { if (!P) return; P.tt.free(!P.tt.free()); cams(); });
    $("mass-go").addEventListener("click", cams);
    camera($("mass-board"));
  }
  start();

  return { cell, wire, count, close };
})();
