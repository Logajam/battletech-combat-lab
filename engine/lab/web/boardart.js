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
  function paintHexes(g, cells, R) {
    const centre = (c, r) => [R + (c - 1) * 1.5 * R, (SQ / 2) * R + (r - 1) * SQ * R + (c % 2 === 0 ? (SQ / 2) * R : 0)];
    const path = (x, y, k) => { g.beginPath(); for (let i = 0; i < 6; i++) { const a = Math.PI / 3 * i; g.lineTo(x + k * R * Math.cos(a), y + k * R * Math.sin(a)); } g.closePath(); };
    const showLevels = R >= 11;
    // ROADS RUN BETWEEN HEXES (2026-12-19, the owner on the 2D map: "hexes with dots in them, but not the connections"). The board export gives a hex's
    // features by their first parameter only, so which sides a road leaves by (the exit mask of the board file, `road:1:36`) is not known here: like the 3D
    // tabletop (tabletop.js), a road joins the road or pavement hexes beside it. Every hex of every board in `cells` is looked up by its place on the whole
    // map, so a road also crosses the join of two boards.
    const all = new Map();
    for (const { board, ox, oy } of cells) for (const [key, hex] of board.hexes) { const [c0, r0] = key.split(",").map(Number); all.set(`${c0 + ox},${r0 + oy}`, hex.f); }
    // the six neighbours of a hex, east-side clockwise from the north: this map's even columns stand half a hex lower (`centre` above)
    const sideOf = (c, r) => (c % 2 === 0 ? [[c, r - 1], [c + 1, r], [c + 1, r + 1], [c, r + 1], [c - 1, r + 1], [c - 1, r]] : [[c, r - 1], [c + 1, r - 1], [c + 1, r], [c, r + 1], [c - 1, r], [c - 1, r - 1]]);
    const paved = (f) => f && (f.road || f.pavement);
    for (const { board, ox, oy } of cells) {
      for (const [key, hex] of board.hexes) {
        const [c0, r0] = key.split(",").map(Number), c = c0 + ox, r = r0 + oy, [x, y] = centre(c, r), f = hex.f;
        path(x, y, 1); g.fillStyle = levelColour(hex.level); g.fill();
        const wood = f.woods || f.jungle, water = f.water && f.water[0] !== "0";
        // depth 0 water (a ford, a puddle) is no obstacle but is still water: a light blue tint (Daniel, 2026-12-10)
        if (f.water && !water) { g.fillStyle = "rgba(30,90,200,.28)"; path(x, y, 1); g.fill(); }
        if (water) { g.fillStyle = `rgba(30,90,200,${Math.min(0.85, 0.45 + 0.15 * (+f.water[0] || 1))})`; path(x, y, 1); g.fill(); }
        if (f.magma) { g.fillStyle = "rgba(220,60,10,.7)"; path(x, y, 1); g.fill(); }
        if (f.hazardous_liquid) { g.fillStyle = "rgba(130,40,170,.6)"; path(x, y, 1); g.fill(); }
        if (f.pavement) { g.fillStyle = "rgba(110,110,110,.55)"; path(x, y, 1); g.fill(); }
        else if (f.road) {
          // the road: a band from the middle to the middle of each side that has a road or pavement beside it, and a round joint in the middle
          g.strokeStyle = "rgba(95,95,100,.9)"; g.lineWidth = Math.max(1.2, R * 0.34); g.lineCap = "butt";
          sideOf(c, r).forEach(([nc, nr], i) => {
            if (!paved(all.get(`${nc},${nr}`))) return;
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
  window.BoardArt = { levelColour, paintHexes };
})();
