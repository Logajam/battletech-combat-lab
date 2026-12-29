// BATTLEROM page, part 4 of 7: Map page, map preview, starting zones. The parts: see the top of lab.js.
// ---------------------------------------------------------------- MAP page
// a board's name without its size, which has its own column (the owner, 2026-12-25)
const mapLabel = (b) => b.name.replace(/^\d+x\d+[ _-]*/, "").replace(/\s*\d+x\d+$/, "") || b.name;
// a board or a saved map put into the map being built: the "+" button, or a double-click
function addBoard(id) {
  const m = lab.map;
  lab.peek = null;
  if (m.mode === "playlist") m.playlist.unshift(id);
  else { m.cells[m.cell] = id; m.cell = (m.cell + 1) % m.cells.length; }
  save(); drawBoards();
}
function addSavedMap(i) {
  const m = lab.map, g = savedMaps()[i]; if (!g) return;
  // building a map list: the saved map joins it as ONE entry, like a board (the owner, 2026-12-22: it "just went back to the stitched maps and filled them in")
  if (m.mode === "playlist") {
    const bad = gridProblem(g.cols, g.rows, g.cells);
    if (bad) { setStatus(`"${g.name}" cannot be used: ${bad}`); return; }
    const grid = []; for (let r = 0; r < g.rows; r++) grid.push(g.cells.slice(r * g.cols, (r + 1) * g.cols));
    lab.peek = null; m.playlist.unshift(g.cells.length === 1 ? g.cells[0] : { name: g.name, grid });
    save(); drawBoards(); return;
  }
  lab.peek = null; Object.assign(m, { mode: "stitch", cols: g.cols, rows: g.rows, cells: g.cells.map((c) => (lab.boardById.has(c) ? c : null)), cell: 0 });
  save(); drawBoards();
}
function drawBoards() {
  const words = $("board-search").value.toLowerCase().split(/\s+/).filter(Boolean);
  const size = $("board-size").value;
  const list = lab.boards.filter((b) => !b.hidden && (!size || `${b.width}x${b.height}` === size) && words.every((w) => (b.name + " " + b.source).toLowerCase().includes(w)));
  const m = lab.map;
  const current = m.mode === "playlist" ? null : m.cells[m.cell];
  const body = $("boards").tBodies[0];
  // SAVED MAPS (the owner, 2026-12-21): grids kept with "Save this grid as a map" head the list; a double-click puts one back into the grid
  const saved = savedMaps().map((g, i) => ({ g, i })).filter(({ g }) => words.every((w) => g.name.toLowerCase().includes(w)));
  const plus = (what) => `<td class="add"><button class="btn small" data-add title="Add ${what} to the ${m.mode === "playlist" ? "map list" : "selected position"}">+</button></td>`;
  const savedRows = saved.map(({ g, i }) => `<tr data-map="${i}" class="saved" title="A saved grid: + or double-click to ${m.mode === "playlist" ? "add it to the map list" : "use it"}"><td class="name">${esc(g.name)} <button class="btn small" data-mapdel="${i}" title="Delete this saved map">&times;</button></td>${plus("this saved map")}<td class="num">${g.cols}&times;${g.rows} boards</td><td>Saved map</td></tr>`).join("");
  body.innerHTML = savedRows + list.slice(0, 400).map((b) => `<tr data-id="${esc(b.id)}" class="${b.id === current ? "on" : b.id === lab.peek ? "peek" : ""}"><td class="name">${esc(mapLabel(b))}</td>${plus("this board")}<td class="num">${b.width}&times;${b.height}</td><td>${esc(b.source)}</td></tr>`).join("")
    || `<tr><td colspan="4" class="note">No board matches</td></tr>`;
  // one click previews a board; + or a double-click chooses it (the owner, 2026-11-17: "sometimes I want to see the preview of a map
  // before adding it"). A board added to the map list goes on TOP, so the preview (the list's first map) shows it.
  // the + button's own clicks stay its own: neither a preview of the row nor, on two quick presses, a third board
  body.querySelectorAll("[data-add]").forEach((btn) => {
    const tr = btn.closest("tr");
    btn.addEventListener("click", (e) => { e.stopPropagation(); if (tr.dataset.map !== undefined) addSavedMap(+tr.dataset.map); else addBoard(tr.dataset.id); });
    btn.addEventListener("dblclick", (e) => e.stopPropagation());
  });
  body.querySelectorAll("tr[data-map]").forEach((tr) => tr.addEventListener("dblclick", () => addSavedMap(+tr.dataset.map)));
  body.querySelectorAll("[data-mapdel]").forEach((b) => b.addEventListener("click", (e) => { e.stopPropagation(); const all = savedMaps(); all.splice(+b.dataset.mapdel, 1); savedMapsStore(all); drawBoards(); }));
  body.querySelectorAll("tr[data-id]").forEach((tr) => {
    tr.addEventListener("click", () => {
      lab.peek = tr.dataset.id;
      body.querySelectorAll("tr.peek").forEach((x) => x.classList.remove("peek"));
      if (!tr.classList.contains("on")) tr.classList.add("peek");
      drawPreview();
    });
    tr.addEventListener("dblclick", () => addBoard(tr.dataset.id));
  });
  // which place of the grid the next board goes into: places are numbered left to right, one row after the next
  $("board-place").textContent = m.mode === "playlist" ? "Boards are added to the map list." : `Position ${m.cell + 1} of ${m.cells.length} is selected.`;
  $("map-stitch").checked = m.mode === "stitch";
  $("map-playlist").checked = m.mode === "playlist";
  $("stitch-box").hidden = m.mode !== "stitch";
  $("playlist-box").hidden = m.mode !== "playlist";
  $("playlist-order").value = m.order;
  drawPlaylist();
  $("stitch-cols").value = m.cols; $("stitch-rows").value = m.rows;
  drawStitch();
  return list;
}

// ---------------------------------------------------------------- the map preview (CL14)
// Heights are shown the way MegaMek's board view does: a colour ramp from the low ground (dark green) up through
// yellow and brown to white, so a ridge or a pit reads at a glance; terrain is laid over the height colour.
const levelColour = BoardArt.levelColour;
const boardCache = new Map();
function parseBoardText(text) {
  const b = { w: 0, h: 0, hexes: new Map() };
  for (const line of text.split("\n")) {
    const size = /^size\s+(\d+)\s+(\d+)/.exec(line);
    if (size) { b.w = +size[1]; b.h = +size[2]; continue; }
    const hex = /^hex\s+(\d{2})(\d{2})\s+(-?\d+)\s+"([^"]*)"/.exec(line);
    if (!hex) continue;
    const feats = {};
    for (const part of hex[4].split(";")) { const [name, ...rest] = part.split(":"); if (name) feats[name.trim()] = rest; }
    b.hexes.set(`${+hex[1]},${+hex[2]}`, { level: +hex[3], f: feats });
  }
  return b;
}
async function getBoard(id) {
  if (!boardCache.has(id)) boardCache.set(id, api("board", { id }).then((r) => (r.error ? null : parseBoardText(r.text))));
  return boardCache.get(id);
}
// the place of the chosen map: [{board, ox, oy}] with its total size, or null when it is not ready
async function mapParts() {
  const m = lab.map;
  if (lab.peek && lab.boardById.has(lab.peek)) { const b = await getBoard(lab.peek); if (b) return { w: b.w, h: b.h, cells: [{ board: b, ox: 0, oy: 0 }], peek: true }; }
  if (m.mode === "playlist") {
    const id = (m.playlist || [])[0];
    if (id && id.grid) return gridParts(id.grid[0].length, id.grid.length, id.grid.flat());
    const b = id && (await getBoard(id)); return b ? { w: b.w, h: b.h, cells: [{ board: b, ox: 0, oy: 0 }] } : null;
  }
  return gridParts(m.cols, m.rows, m.cells);
}
// the same for a grid of boards, row by row
async function gridParts(cols, rows, ids) {
  if (gridProblem(cols, rows, ids)) return null;
  const boards = await Promise.all(ids.map(getBoard));
  if (boards.some((b) => !b)) return null;
  const cells = []; let oy = 0, W = 0;
  for (let r = 0; r < rows; r++) {
    let ox = 0;
    for (let c = 0; c < cols; c++) { const b = boards[r * cols + c]; cells.push({ board: b, ox, oy }); ox += b.w; }
    W = ox; oy += boards[r * cols].h;
  }
  return { w: W, h: oy, cells };
}
// draw a map into a canvas as wide as its box; zones = [{boxes: [9 booleans, row by row from NW], colour, label}] shades the starting zones
function paintMap(canvas, parts, zones) {
  const dpr = window.devicePixelRatio || 1, cssW = Math.max(200, canvas.parentElement.clientWidth - 20);
  const R = cssW / (1.5 * parts.w + 0.5), SQ = Math.sqrt(3);
  const cssH = SQ * R * (parts.h + 0.5);
  canvas.style.height = `${cssH}px`; canvas.width = Math.round(cssW * dpr); canvas.height = Math.round(cssH * dpr);
  const g = canvas.getContext("2d"); g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, cssW, cssH);
  const centre = (c, r) => [R + (c - 1) * 1.5 * R, (SQ / 2) * R + (r - 1) * SQ * R + (c % 2 === 0 ? (SQ / 2) * R : 0)];
  const path = (x, y, k) => { g.beginPath(); for (let i = 0; i < 6; i++) { const a = Math.PI / 3 * i; g.lineTo(x + k * R * Math.cos(a), y + k * R * Math.sin(a)); } g.closePath(); };
  BoardArt.paintHexes(g, parts.cells, R);
  // starting zones. PLACED: a shade over the hexes of the team's boxes. WALK ON: the hexes the engine really lets a unit
  // enter from (the owner, 2026-11-17: "The highlighted entry boxes should match the actual deployment area based on the
  // deployment depth options, including the anti-stuck options"): the entry band DEPLOYMENT_DEPTH deep, solid; the extra rows
  // out to DEPLOYMENT_STUCK_DEPTH, faint with a dashed edge, are used only by a unit that could not get out of the first band.
  // Then the team's name in the middle of each box.
  const { depth: dd, stuck: sd } = deployDepths();
  (zones || []).forEach((z, zi) => {
    if (z.walk_on) {
      const near = entryHexes(z.boxes, parts.w, parts.h, dd), far = sd > dd ? entryHexes(z.boxes, parts.w, parts.h, sd) : new Set();
      for (const k of far) {
        if (near.has(k)) continue;
        const [c, r] = k.split(",").map(Number), [x, y] = centre(c, r); path(x, y, 1);
        g.fillStyle = z.colour + "22"; g.fill(); g.setLineDash([2, 2]); g.strokeStyle = z.colour; g.lineWidth = 1; g.stroke(); g.setLineDash([]);
      }
      for (const k of near) { const [c, r] = k.split(",").map(Number), [x, y] = centre(c, r); path(x, y, 1); g.fillStyle = z.colour + "88"; g.fill(); }
    } else {
      for (let r = 1; r <= parts.h; r++) for (let c = 1; c <= parts.w; c++) {
        const box = Math.min(2, Math.floor(((r - 1) * 3) / parts.h)) * 3 + Math.min(2, Math.floor(((c - 1) * 3) / parts.w));
        if (z.place || !z.boxes[box]) continue;
        const [x, y] = centre(c, r); path(x, y, 1);
        g.fillStyle = z.colour + "55"; g.fill();
      }
    }
    g.font = `bold ${Math.max(10, Math.round(R * 0.9))}px sans-serif`; g.textAlign = "center";
    z.boxes.forEach((on, box) => {
      if (!on) return;
      const bx = (box % 3 + 0.5) / 3, by = (Math.floor(box / 3) + 0.5) / 3;
      const lx = cssW * bx, ly = cssH * by + (zi - (zones.length - 1) / 2) * Math.max(11, R);
      g.fillStyle = "rgba(255,255,255,.85)"; g.fillRect(lx - g.measureText(z.label).width / 2 - 3, ly - R * 0.8, g.measureText(z.label).width + 6, R * 1.05);
      g.fillStyle = z.colour; g.fillText(z.label, lx, ly);
    });
  });
}
// The deployment depths in force: the Options page's value, else the option's default (0 and 3).
function deployDepths() {
  const val = (k, d) => { const v = lab.options && lab.options[k]; if (v !== undefined && v !== "") return +v; const o = (lab.registry || []).find((x) => x.key === k); return o ? +o.default : d; };
  return { depth: val("DEPLOYMENT_DEPTH", 0), stuck: val("DEPLOYMENT_STUCK_DEPTH", 3) };
}
// The hexes ("col,row") a walk-on zone enters from, up to `depth` in: the same rule as the engine's
// deployment::zone_entry_band. A side box (N, E, S, W) = that whole edge; a corner box = the two edges meeting there, each from
// the corner to its half-way point (the middle hex of an odd length is in both halves); the centre = none.
function entryHexes(boxes, w, h, depth) {
  const BY_BOX = [[["N", 1], ["W", 1]], [["N", 0]], [["N", 2], ["E", 1]], [["W", 0]], [], [["E", 0]], [["S", 1], ["W", 2]], [["S", 0]], [["S", 2], ["E", 2]]];
  const out = new Set();
  boxes.forEach((on, k) => {
    if (!on) return;
    for (const [edge, part] of BY_BOX[k]) {
      const len = edge === "N" || edge === "S" ? w : h;
      for (let along = 1; along <= len; along++) {
        if ((part === 1 && along * 2 > len + 1) || (part === 2 && along * 2 < len + 1)) continue;
        for (let d = 0; d <= depth; d++) {
          const [c, r] = edge === "N" ? [along, 1 + d] : edge === "S" ? [along, h - d] : edge === "W" ? [1 + d, along] : [w - d, along];
          if (c >= 1 && c <= w && r >= 1 && r <= h) out.add(`${c},${r}`);
        }
      }
    }
  });
  return out;
}
let previewToken = 0;
async function drawPreview() {
  const token = ++previewToken, canvas = $("map-preview");
  const parts = await mapParts();
  if (token !== previewToken) return;
  canvas.hidden = !parts; $("map-legend").hidden = !parts;
  const pb = lab.peek && lab.boardById.get(lab.peek);
  $("board-chosen").innerHTML = pb ? `<p><b>Previewing ${esc(mapLabel(pb))}</b> (${pb.width}&times;${pb.height})<br><span class="note">Press its + or double-click it to choose it; it is not chosen yet.</span></p>` : mapCheck().text;
  if (!parts) return;
  paintMap(canvas, parts, lab.zonesOverlay ? lab.zonesOverlay() : null);
  $("map-legend").innerHTML = [-2, 0, 2, 4, 6, 8, 10].map((l) => `<span><i style="background:${levelColour(l)}"></i>${l === 10 ? "10+" : l}</span>`).join("") +
    (lab.zonesOverlay && lab.zonesOverlay() && lab.zonesOverlay().some((z) => z.walk_on) ? (() => { const { depth, stuck } = deployDepths(); return `<span><i style="background:#88888888"></i>Walk-on entry (${depth ? `${depth + 1} rows deep` : "edge row"})</span>${stuck > depth ? `<span><i style="background:#88888822;outline:1px dashed #888"></i>Only for a unit stuck in the first rows (to ${stuck + 1} deep)</span>` : ""}`; })() : "") + `<span><i style="background:#1e5ac8"></i>Water</span><span><i style="background:#2d5a2a"></i>Woods</span><span><i style="background:#6e6e6e"></i>Road / paving</span><span><i style="background:#5a3c1e"></i>Rough</span><span><i style="background:#3c3c46"></i>Building</span>`;
}

// a map list's entry in words: a board's name, or a saved map's own name
const listedName = (x) => (x && x.grid ? x.name : (lab.boardById.has(x) ? mapLabel(lab.boardById.get(x)) : x));
function drawPlaylist() {
  const m = lab.map, ol = $("playlist").tBodies[0];
  ol.innerHTML = m.playlist.length ? m.playlist.map((id, i) => {
    const b = lab.boardById.get(id);
    return `<tr><td class="n">${i + 1}.</td><td${id.grid ? ` title="${esc(mapName(id.name, { board: id }))}"` : ""}>${esc(listedName(id))}</td><td class="note">${id.grid ? `${id.grid[0].length}&times;${id.grid.length} boards` : b ? `${b.width}&times;${b.height}` : ""}</td>
      <td class="b"><button class="btn small" data-up="${i}" ${i ? "" : "disabled"} title="Earlier">&#9650;</button></td><td class="b"><button class="btn small" data-down="${i}" ${i < m.playlist.length - 1 ? "" : "disabled"} title="Later">&#9660;</button></td><td class="b"><button class="btn small" data-del="${i}" title="Remove">&times;</button></td></tr>`;
  }).join("") : `<tr><td class="note">No maps yet: press + on boards or saved maps in the list.</td></tr>`;
  const move = (i, to) => { const [x] = m.playlist.splice(i, 1); m.playlist.splice(to, 0, x); save(); drawBoards(); };
  ol.querySelectorAll("[data-up]").forEach((b) => b.addEventListener("click", () => move(+b.dataset.up, +b.dataset.up - 1)));
  ol.querySelectorAll("[data-down]").forEach((b) => b.addEventListener("click", () => move(+b.dataset.down, +b.dataset.down + 1)));
  ol.querySelectorAll("[data-del]").forEach((b) => b.addEventListener("click", () => { m.playlist.splice(+b.dataset.del, 1); save(); drawBoards(); }));
}

// ---------------------------------------------------------------- starting zones (CL14)
// A zone is a set of the nine boxes of a 3 x 3 cut of the board (NW N NE / W C E / SW S SE). Edge = the eight outer boxes,
// Anywhere = all nine. Every unit WALKS ON (Core p.37) from the stretch of the border its boxes name (the owner, 2026-12-10: "the zones
// define the limits of the edge that a unit can enter from"; a corner box = half of each of its two edges). The Centre button is
// manual placement: the team's units start wherever they like before the first movement phase, and the engine does not limit them.
// Every team has its own; the one dropdown (Switch sides / Fixed / Rotating / Random) is for a bot-on-bot run.
const BOX_LABELS = ["NW", "N", "NE", "W", "C", "E", "SW", "S", "SE"];
// THE LAST START BOX STAYS ON (the owner, 2026-12-17: a team with no box ticked refused to start; "Last box stays on"). A team always has somewhere to start: a tap
// that would turn off its last box does nothing, the Clear button is gone, and `zoneOf`, which every reader of a team's zone goes through, puts a team's default
// side back if it finds none (a saved game or setup from before this rule, an older browser's saved page, the Core Rulebook mode, where Place does not count).
const rulebookZones = () => !!lab.deploy && lab.deploy.mode === "rulebook";
const zoneEmpty = (z, rb) => !z.boxes.some(Boolean) && (rb || !z.place);   // no side ticked, and (Place not counting or off)
const defaultSide = (ti) => [3, 5, 1, 7][ti];   // W, E, N, S: team 1 .. 4; later teams start anywhere along the edge
function zoneOf(t, ti) {
  if (!t.zone) { const boxes = new Array(9).fill(false); const d = defaultSide(ti); if (d === undefined) boxes.fill(true); else boxes[d] = true; t.zone = { boxes, walk_on: d !== undefined, place: false }; }
  const z = t.zone;
  if (!Array.isArray(z.boxes) || z.boxes.length !== 9) z.boxes = new Array(9).fill(false);
  if (zoneEmpty(z, rulebookZones())) { const d = defaultSide(ti); if (d === undefined) z.boxes = [true, true, true, true, false, true, true, true, true]; else z.boxes[d] = true; }
  return z;
}
// a tap on one box of a team's grid: false (and nothing changes) when it would leave the team with none
function toggleZoneBox(z, k) {
  const next = { boxes: z.boxes.slice(), place: !!z.place };
  if (k === 4) next.place = !next.place; else next.boxes[k] = !next.boxes[k];
  if (zoneEmpty(next, rulebookZones())) return false;
  z.boxes = next.boxes; if (k === 4) { z.place = next.place; z.walk_on = !next.place; }
  return true;
}
function zoneGrid(ti, mini) {
  const t = lab.teams[ti], z = zoneOf(t, ti);
  const wrap = document.createElement("div");
  wrap.className = mini ? "zone-team zone-mini" : "zone-team";
  wrap.dataset.zteam = ti;
  const set = (fn) => { fn(zoneOf(lab.teams[ti], ti)); zonesChanged(); };
  // ONE grid for both places (the owner, 2026-12-17: "Replace with the 3x3 grid used on the map tab"): the Map page's grid and the small one on a
  // team box are this same code and the same buttons; the small one only drops the team name and the Edge / Anywhere row, and writes the
  // centre box as "P" (its full name is the tooltip) so the box can stay finger-sized.
  const label = (n, k) => (k === 4 ? (mini ? "P" : "Place") : n);
  const tip = (n, k) => (k === 4 ? "Manual placement: the units start wherever the team likes on the map" : "Zone " + n);
  wrap.innerHTML = `${mini ? "" : `<div class="zname" data-zname></div>`}
    <div class="zone-grid" role="group" aria-label="Where this team starts">${BOX_LABELS.map((n, k) => `<button type="button" data-box="${k}" title="${tip(n, k)}">${label(n, k)}</button>`).join("")}</div>
    ${mini ? "" : `<div class="zone-tools"><button class="btn small" type="button" data-edge>Edge</button><button class="btn small" type="button" data-any>Anywhere</button></div>`}`;
  wrap.querySelectorAll("[data-box]").forEach((b) => b.addEventListener("click", () => { if (lab.deploy.mode === "rulebook" && +b.dataset.box === 4) return; set((z) => { toggleZoneBox(z, +b.dataset.box); }); }));
  if (!mini) {
    wrap.querySelector("[data-edge]").addEventListener("click", () => set((z) => { z.boxes = [true, true, true, true, false, true, true, true, true]; }));
    wrap.querySelector("[data-any]").addEventListener("click", () => set((z) => { z.boxes = [true, true, true, true, false, true, true, true, true]; z.place = false; z.walk_on = true; }));
  }
  return wrap;
}
// bring every grid (the Map page's and the small ones on the team panels) up to date with the state
function paintZoneGrids() {
  const off = lab.deploy.mode === "rulebook";
  document.querySelectorAll("[data-zteam]").forEach((w) => {
    const ti = +w.dataset.zteam, t = lab.teams[ti];
    if (!t) return;
    const z = zoneOf(t, ti);
    w.querySelectorAll("[data-box]").forEach((b) => {
      const k = +b.dataset.box, on = k === 4 ? !!z.place : z.boxes[k];
      b.classList.toggle("on", on); b.style.background = on ? t.colour : "";
      b.setAttribute("aria-pressed", on ? "true" : "false");
      if (k === 4) b.disabled = off;   // the Core Rulebook mode: the sides stay, Place is off (everyone walks on)
    });
    const zn = w.querySelector("[data-zname]"); if (zn) { zn.textContent = `Team ${ti + 1}: ${t.name}`; zn.style.borderLeftColor = t.colour; }
  });
}
function zonesProblem() {
  const rb = lab.deploy.mode === "rulebook";   // the Core Rulebook mode walks on: a team needs a side, Place does not count
  const t = lab.teams.findIndex((x, i) => (rb || !zoneOf(x, i).place) && !zoneOf(x, i).boxes.some(Boolean));
  return t >= 0 ? `${lab.teams[t].name} has no starting zone chosen.` : "";
}
function zonesChanged() {
  save(); paintZoneGrids();
  const p = zonesProblem();
  $("zone-note").innerHTML = p ? `<span class="err">${esc(p)}</span>` : zoneNote();
  drawPreview();
}
function zoneNote() {
  const n = lab.teams.length;
  return { rulebook: "Every unit walks on during its first Movement Phase, from its own team's side below (Place is not used).",
    switch: n === 2 ? "Each battle the two teams trade zone setups (battle 2 gives team 1 team 2's limits, then they trade back), so a map's bias cancels out." : `Each battle the zone setups move one team along: battle 2 gives team 2 team 1's setup, and after ${n} battles each team has its own again.`,
    fixed: "Each team starts in its own zone every battle.",
    rotating: "Each team cycles through the boxes it has highlighted, one per battle, clockwise from its default side (west for team 1, east for team 2), so every combination of the teams' boxes comes up.",
    random: "Each battle, each team starts in one box drawn from the boxes it has highlighted." }[lab.deploy.mode];
}
function drawZones() {
  const box = $("zone-grids");
  box.innerHTML = "";
  lab.teams.forEach((t, ti) => box.appendChild(zoneGrid(ti, false)));
  $("zone-mode").value = lab.deploy.mode;
  const opp = $("zone-opposite"), two = lab.teams.length === 2;
  opp.checked = !!lab.deploy.opposite && two; opp.disabled = !(two && lab.deploy.mode === "random");
  $("zone-opposite-tag").hidden = two;
  zonesChanged();
}
lab.zonesOverlay = () => (lab.deploy.mode === "rulebook" ? lab.teams.map((t, ti) => ({ boxes: zoneOf(t, ti).boxes, place: false, walk_on: true, colour: t.colour, label: t.name })) : lab.teams.map((t, ti) => ({ boxes: zoneOf(t, ti).place ? [false, false, false, false, true, false, false, false, false] : zoneOf(t, ti).boxes, place: !!zoneOf(t, ti).place, walk_on: !zoneOf(t, ti).place, colour: t.colour, label: t.name })));

// the stitched map: a grid of places; the chosen place gets the next board clicked in the list
function drawStitch() {
  const m = lab.map;
  const g = $("stitch-grid");
  g.style.gridTemplateColumns = `repeat(${m.cols}, minmax(0, 1fr))`;
  g.innerHTML = m.cells.map((id, i) => {
    const b = lab.boardById.get(id);
    return `<button class="cell ${i === m.cell ? "on" : ""}" data-i="${i}">${m.cells.length > 1 ? `<span class="place">${i + 1}</span>` : ""}${b ? `${esc(mapLabel(b))}<br><span class="note">${b.width}&times;${b.height}</span>` : "<span class=\"note\">(choose)</span>"}</button>`;
  }).join("");
  g.querySelectorAll(".cell").forEach((c) => c.addEventListener("click", () => { m.cell = +c.dataset.i; drawBoards(); }));
  const { text, ok } = mapCheck();
  $("board-chosen").innerHTML = text;
  $("where").textContent = ok ? `Board: ${ok}` : "Board: not ready (see Map)"; $("where").title = $("where").textContent;
  drawPreview();
}

// why these boards cannot be stitched ("" = they can): every place filled, the same height along a row, the same width down a column
function gridProblem(cols, rows, ids) {
  const at = (r, c) => lab.boardById.get(ids[r * cols + c]);
  if (ids.some((c) => !lab.boardById.has(c))) return "Every place in the grid needs a board.";
  for (let r = 0; r < rows; r++) for (let c = 1; c < cols; c++) if (at(r, c).height !== at(r, 0).height) return `Row ${r + 1}: the boards are not all the same height.`;
  for (let c = 0; c < cols; c++) for (let r = 1; r < rows; r++) if (at(r, c).width !== at(0, c).width) return `Column ${c + 1}: the boards are not all the same width.`;
  return "";
}
// what the map will be, or why it can't be
function mapCheck() {
  const m = lab.map;
  if (m.mode === "playlist") {
    const n = m.playlist.length;
    return n ? { ok: `${n} map${n === 1 ? "" : "s"} in a list (${m.order === "shuffle" ? "shuffled" : "in order"})`, text: `<p><b>${n} map${n === 1 ? "" : "s"} cycled through</b><br>${m.playlist.map((id) => esc(listedName(id))).slice(0, 6).join("<br>")}${n > 6 ? `<br>and ${n - 6} more` : ""}<br><span class="note">The preview shows the first.</span></p>` } : { text: `<p class="err">The map list is empty.</p>` };
  }
  const at = (r, c) => lab.boardById.get(m.cells[r * m.cols + c]);
  const bad = gridProblem(m.cols, m.rows, m.cells);
  if (bad) return { text: `<p class="err">${bad}</p>` };
  let w = 0, h = 0;
  for (let c = 0; c < m.cols; c++) w += at(0, c).width;
  for (let r = 0; r < m.rows; r++) h += at(r, 0).height;
  if (m.cols * m.rows === 1) { const b = at(0, 0); return { ok: `${mapLabel(b)} (${b.width}×${b.height})`, text: `<p><b>${esc(mapLabel(b))}</b><br>${b.width} &times; ${b.height} hexes<br>${esc(b.lent ? "Lent for this game" : b.source === "project" ? "Project folder" : "Map pack: " + b.source)}</p>` }; }
  return { ok: `${m.cols * m.rows} boards stitched (${w}×${h})`, text: `<p><b>${m.cols * m.rows} boards stitched together</b><br>${w} &times; ${h} hexes</p>` };
}

// SAVED MAPS: a short record of which board sits in each place of a grid (places may be empty), kept on this device (the owner, 2026-12-21)
const SAVED_MAPS_KEY = "battlerom_saved_maps";
function savedMaps() { try { const v = JSON.parse(localStorage.getItem(SAVED_MAPS_KEY) || "[]"); return Array.isArray(v) ? v : []; } catch (e) { return []; } }
function savedMapsStore(list) { try { localStorage.setItem(SAVED_MAPS_KEY, JSON.stringify(list)); } catch (e) { /* the list stays as it was */ } }
function saveGridAsMap() {
  const m = lab.map;
  const name = (window.prompt("Name for this map", `Grid ${m.cols}x${m.rows}`) || "").trim();
  if (!name) return;
  const all = savedMaps().filter((g) => g.name !== name);       // the same name replaces the older map
  all.unshift({ name, cols: m.cols, rows: m.rows, cells: [...m.cells] });
  savedMapsStore(all); drawBoards(); setStatus(`Saved the map "${name}"`);
}
function resizeStitch() {
  const m = lab.map;
  const cols = Math.max(1, Math.min(8, +$("stitch-cols").value || 1)), rows = Math.max(1, Math.min(8, +$("stitch-rows").value || 1));
  const cells = [];
  for (let r = 0; r < rows; r++) for (let c = 0; c < cols; c++) cells.push(r < m.rows && c < m.cols ? m.cells[r * m.cols + c] : null);
  Object.assign(m, { cols, rows, cells, cell: 0 });
  save(); drawBoards();
}

function randomMap() {
  const list = drawBoards();
  if (!list.length) return;
  const m = lab.map;
  if (m.mode === "playlist") m.playlist.unshift(list[Math.floor(Math.random() * list.length)].id);
  else {
    // one size for every place, so the boards always fit together
    const sizes = [...new Set(list.map((b) => `${b.width}x${b.height}`))];
    const size = sizes[Math.floor(Math.random() * sizes.length)];
    const same = list.filter((b) => `${b.width}x${b.height}` === size);
    m.cells = m.cells.map(() => same[Math.floor(Math.random() * same.length)].id);
  }
  save(); drawBoards();
}
