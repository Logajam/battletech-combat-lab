// BOARD ART: the one way a map's hexes are painted, shared by the Lab's map preview (lab.js) and the play page (play.js), so a
// map looks the same in the map browser and in a game. Heights are shown the way MegaMek's board view does: a colour ramp from
// the low ground (dark green) up through yellow and brown to white, so a ridge or a pit reads at a glance; terrain is laid
// over the height colour.
"use strict";
(function () {
  const SQ = Math.sqrt(3);
  const LEVEL_RAMP = { "-3": "#2f4d2c", "-2": "#3e6335", "-1": "#55803f", 0: "#76a35a", 1: "#98b865", 2: "#bfc86e", 3: "#dbc77a", 4: "#d2ad6a", 5: "#c4915c", 6: "#b07a52", 7: "#9c6a4b", 8: "#8a5c46", 9: "#c9b6ab", 10: "#e6ddd8", 11: "#ffffff" };
  const levelColour = (l) => LEVEL_RAMP[Math.max(-3, Math.min(11, l))];
  // paint the hexes of `cells` ([{board: {hexes: Map "col,row" -> {level, f}}, ox, oy}]) into the 2D context g, hexes of radius R
  // THE SIDES A ROAD IS DRAWN TO (the owner, 2026-12-25: "Lets only draw roads if the road connects to another matching exit on a road"), shared by the flat
  // map and the 3D board (tabletop.js). Sides run 0 = north, clockwise. `mine` = the hex's exit mask (the board file's `road:1:36`), null when the file gives
  // none (it then joins any road beside it). `beside` = the six neighbours: undefined = off the map (a listed exit runs out to the edge), false = no road,
  // else that road's mask or null.
  const roadSides = (mine, beside) => [0, 1, 2, 3, 4, 5].filter((d) => {
    if (mine !== null && !((mine >> d) & 1)) return false;
    const o = beside[d];
    return o === undefined ? mine !== null : o !== false && (o === null || !!((o >> ((d + 3) % 6)) & 1));
  });
  // a road feature's exit mask: [type, mask] from a board file or the engine; null without one
  const roadMask = (road) => (road.length > 1 ? +road[1] : null);

  function paintHexes(g, cells, R) {
    const centre = (c, r) => [R + (c - 1) * 1.5 * R, (SQ / 2) * R + (r - 1) * SQ * R + (c % 2 === 0 ? (SQ / 2) * R : 0)];
    const path = (x, y, k) => { g.beginPath(); for (let i = 0; i < 6; i++) { const a = Math.PI / 3 * i; g.lineTo(x + k * R * Math.cos(a), y + k * R * Math.sin(a)); } g.closePath(); };
    const showLevels = R >= 11;
    // ROADS RUN BETWEEN HEXES (2026-12-19, the owner on the 2D map: "hexes with dots in them, but not the connections"), by `roadSides` below. Every hex of
    // every board in `cells` is looked up by its place on the whole map, so a road also crosses the join of two boards.
    const all = new Map();
    for (const { board, ox, oy } of cells) for (const [key, hex] of board.hexes) { const [c0, r0] = key.split(",").map(Number); all.set(`${c0 + ox},${r0 + oy}`, hex.f); }
    // the six neighbours of a hex, east-side clockwise from the north: this map's even columns stand half a hex lower (`centre` above)
    const sideOf = (c, r) => (c % 2 === 0 ? [[c, r - 1], [c + 1, r], [c + 1, r + 1], [c, r + 1], [c - 1, r + 1], [c - 1, r]] : [[c, r - 1], [c + 1, r - 1], [c + 1, r], [c, r + 1], [c - 1, r], [c - 1, r - 1]]);
    for (const { board, ox, oy } of cells) {
      for (const [key, hex] of board.hexes) {
        const [c0, r0] = key.split(",").map(Number), c = c0 + ox, r = r0 + oy, [x, y] = centre(c, r), f = hex.f;
        path(x, y, 1); g.fillStyle = levelColour(hex.level); g.fill();
        const wood = f.woods || f.jungle, water = f.water && f.water[0] !== "0";
        // depth 0 water (a ford, a puddle) is no obstacle but is still water: a light blue tint (the owner, 2026-12-10)
        if (f.water && !water) { g.fillStyle = "rgba(30,90,200,.28)"; path(x, y, 1); g.fill(); }
        if (water) { g.fillStyle = `rgba(30,90,200,${Math.min(0.85, 0.45 + 0.15 * (+f.water[0] || 1))})`; path(x, y, 1); g.fill(); }
        if (f.magma) { g.fillStyle = "rgba(220,60,10,.7)"; path(x, y, 1); g.fill(); }
        if (f.hazardous_liquid) { g.fillStyle = "rgba(130,40,170,.6)"; path(x, y, 1); g.fill(); }
        if (f.pavement) { g.fillStyle = "rgba(110,110,110,.55)"; path(x, y, 1); g.fill(); }
        if (f.road) {
          // the road: a band from the middle to the middle of each side it connects by, and a round joint in the middle
          g.strokeStyle = "rgba(95,95,100,.9)"; g.lineWidth = Math.max(1.2, R * 0.34); g.lineCap = "butt";
          const beside = sideOf(c, r).map(([nc, nr]) => { const o = all.get(`${nc},${nr}`); return o === undefined ? undefined : o.road ? roadMask(o.road) : false; });
          roadSides(roadMask(f.road), beside).forEach((i) => {
            const a = Math.PI / 3 * i - Math.PI / 2;   // the side's direction: i = 0 is the north side, then clockwise
            g.beginPath(); g.moveTo(x, y); g.lineTo(x + Math.cos(a) * (SQ / 2) * R, y + Math.sin(a) * (SQ / 2) * R); g.stroke();
          });
          g.fillStyle = "rgba(95,95,100,.9)"; g.beginPath(); g.arc(x, y, Math.max(0.6, R * 0.17), 0, 7); g.fill();
        }
        if (f.rough || f.rubble) { g.fillStyle = "rgba(90,60,30,.45)"; for (let i = 0; i < 3; i++) { g.beginPath(); g.arc(x + (i - 1) * R * 0.4, y + (i % 2 ? 0.25 : -0.25) * R, R * 0.15, 0, 7); g.fill(); } }
        if (f.sand) { g.fillStyle = "rgba(240,215,110,.5)"; path(x, y, 1); g.fill(); }
        if (f.ice) { g.fillStyle = "rgba(220,245,255,.65)"; path(x, y, 1); g.fill(); }
        if (wood) { g.fillStyle = `rgba(15,80,25,${String(wood[0]) === "1" ? 0.5 : 0.75})`; path(x, y, 0.72); g.fill(); }
        if (f.building) drawBuilding(g, x, y, R, (f.bldg_class && f.bldg_class[0]) || [null, "light", "medium", "heavy", "hardened"][+(f.building[0] || 0)] || "medium");
        path(x, y, 1); g.strokeStyle = "rgba(0,0,0,.28)"; g.lineWidth = 0.6; g.stroke();
        if (showLevels && hex.level !== 0) { g.fillStyle = hex.level > 8 || hex.level < -1 ? "#fff" : "#222"; g.font = `${Math.round(R * 0.5)}px sans-serif`; g.textAlign = "center"; g.fillText(hex.level, x, y + R * 0.7); }
      }
    }
  }
  // A BUILDING ON THE FLAT MAP, by its Core class (the owner, 2026-12-24): darker and more heavily edged the stronger it is; a civilian one has a red
  // roof, a hardened one and a Castle Brian corner blocks
  const BLD = { civilian: ["#c9a87f", "#9e523c", 0.04], light: ["#aebfd0", "#e8f0f6", 0.05], medium: ["#6a6f7a", "#2c2f36", 0.07], heavy: ["#53505a", "#1d1c22", 0.13], hardened: ["#3c414d", "#121419", 0.16], "Castle Brian": ["#282b31", "#08090b", 0.2] };
  function drawBuilding(g, x, y, R, cls) {
    const [fill, edge, w] = BLD[cls] || BLD.medium, l = x - R * 0.45, t = y - R * 0.4, bw = R * 0.9, bh = R * 0.8;
    g.fillStyle = fill; g.fillRect(l, t, bw, bh); g.strokeStyle = edge; g.lineWidth = R * w; g.strokeRect(l, t, bw, bh);
    if (cls === "civilian") { g.beginPath(); g.moveTo(l, t); g.lineTo(x, y); g.lineTo(l + bw, t); g.moveTo(l, t + bh); g.lineTo(x, y); g.lineTo(l + bw, t + bh); g.stroke(); }
    if (cls === "hardened" || cls === "Castle Brian") { g.fillStyle = edge; const s = R * (cls === "hardened" ? 0.22 : 0.3); for (const cx of [l, l + bw]) for (const cy of [t, t + bh]) g.fillRect(cx - s / 2, cy - s / 2, s, s); }
  }
  // THE LAST BARRAGE's strikes, one plan for the live page (play_playback.js) and the mass replay (lab_mass.js). CURTAIN FIRE (the owner, 2026-12-25: "go
  // from team 1's starting side to team 2's starting side using curtain fire. Just a wave of explosions that go across the map with buildings falling behind
  // them"): a strike covers a hex and its six neighbours, which tile the board with no gap; one more in eight falls at random ("a few random ones to break up
  // the grid"), and each lands when the wave reaches it. SEEDED: "use the first run in a set's Seed to determine the randomnes".
  // Times in ms: the wave crosses in SPREAD, a blast's damage lands HIT into it, a building then takes FALL to come down (under 6 s in all).
  const TIMES = { SPREAD: 4500, HIT: 225, FALL: 1200, BLAST: 1125 };
  const flat = (c, r) => [1.5 * c, Math.sqrt(3) * (r + (c % 2 ? 0 : 0.5))];   // a hex's place, in hex radii
  // where the first two teams of a replay record started: [from, to] places, or null
  function sides(record) {
    const start = record && (record.steps || []).find((s) => s.k === "deploy"); if (!start) return null;
    const teams = record.team_order || [...new Set(Object.values(record.teams || {}))];
    const middle = (team) => {
      const at = Object.entries(start.state).filter(([n, u]) => record.teams[n] === team && u.hex).map(([, u]) => { const h = u.hex.replace(/i$/, ""), k = h.length / 2; return flat(+h.slice(0, k), +h.slice(k)); });
      return at.length ? [0, 1].map((i) => at.reduce((sum, q) => sum + q[i], 0) / at.length) : null;
    };
    const from = middle(teams[0]), to = middle(teams[1]);
    return from && to ? [from, to] : null;
  }
  function barrage(labels, seed, ends) {
    let state = 2166136261; for (const ch of String(seed)) state = Math.imul(state ^ ch.charCodeAt(0), 16777619);
    const random = () => { state = (state + 0x6d2b79f5) | 0; let x = Math.imul(state ^ (state >>> 15), 1 | state); x = (x + Math.imul(x ^ (x >>> 7), 61 | x)) ^ x; return ((x ^ (x >>> 14)) >>> 0) / 4294967296; };
    const half = labels[0].length / 2, on = new Set(labels), at = new Map(labels.map((l) => [(+l.slice(0, half)) + "," + (+l.slice(half)), l]));
    const around = (c, r) => [[c, r], [c, r - 1], [c, r + 1], ...[c - 1, c + 1].flatMap((x) => (c % 2 ? [[x, r - 1], [x, r]] : [[x, r], [x, r + 1]]))];
    const flower = (c, r) => around(c, r).map(([x, y]) => at.get(x + "," + y)).filter((l) => on.has(l));
    let w = 0, h = 0; for (const l of labels) { w = Math.max(w, +l.slice(0, half)); h = Math.max(h, +l.slice(half)); }
    const out = [], sorted = [...labels].sort();
    for (let c = 0; c <= w + 1; c++) for (let r = 0; r <= h + 1; r++) {
      const s = r - Math.floor((c - 1) / 2); if ((((c + 3 * s) % 7) + 7) % 7) continue;
      const hit = flower(c, r); if (hit.length) out.push({ hex: at.get(c + "," + r) || hit[0], hit, place: flat(c, r) });
    }
    for (let k = Math.ceil(out.length / 8); k > 0; k--) { const l = sorted[Math.floor(random() * sorted.length)], c = +l.slice(0, half), r = +l.slice(half); out.push({ hex: l, hit: flower(c, r), place: flat(c, r) }); }
    // the wave's heading: from the first team's start to the second's; west to east where that is unknown or they started together
    let dx = ends ? ends[1][0] - ends[0][0] : 1, dy = ends ? ends[1][1] - ends[0][1] : 0;
    if (Math.hypot(dx, dy) < 3) { dx = 1; dy = 0; }
    const along = out.map((b) => b.place[0] * dx + b.place[1] * dy), near = Math.min(...along), span = Math.max(...along) - near || 1;
    out.forEach((b, i) => { b.from = ((along[i] - near) / span) * (TIMES.SPREAD - 250) + random() * 250; });   // a ragged front, not a ruled line
    return out.sort((a, b) => a.from - b.from);
  }

  // the level a building's hex stands on: a board's `l` is its ROOF (history.rs `board`), and rubble lies on the ground
  const groundOf = (hex) => (hex.core ? hex.core.ground : hex.l - (+((hex.f || {}).bldg_elev) || 2));

  window.BoardArt = { levelColour, paintHexes, barrage, sides, BARRAGE: TIMES, groundOf, roadSides };
})();
