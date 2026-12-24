// THE UNITS THAT ARE NOT PLAIN 'MECHS, on the play page: vehicles, infantry, battle armor, ProtoMechs, QuadVees and LAMs. The engine sends `kind` (what never
// changes) and `ut` (its state) with such a unit and nothing with a 'Mech (core/src/unit_card.rs), so with only 'Mechs in play nothing here does anything.
// One global, `PT`; the other page files ask it for what differs. Plan: INTEGRATION__UNIT_TYPES_PLAN.md Sections 8 and 9.
const PT = (() => {
  const norm = (x) => String(x || "").toLowerCase().replace(/[^a-z0-9]/g, "");
  const fam = (u) => (u && u.kind ? u.kind.family : null), ut = (u) => (u && u.ut) || {};
  const other = (u) => !!fam(u) && fam(u) !== "mech";           // no 'Mech at all: no heat, no torso, other locations
  const driven = (u) => fam(u) === "vehicle" || ut(u).form === "Vehicle", inAir = (u) => ut(u).form === "AirMech";
  // INSIDE or CLINGING to another unit: it has no place of its own on the map; its carrier shows a count. A trailer being towed stands on the map
  const hosted = (u) => !!(ut(u).host && ut(u).host[1] !== "towed");
  const onMap = (u) => !!u.hex && !u.destroyed && !hosted(u);
  const cargo = (u) => S.units.filter((x) => !x.destroyed && hosted(x) && x.ut.host[0] === u.id);

  // ---- words
  const modeWord = (u, m) => (fam(u) === "infantry" || fam(u) === "armor" ? ({ Walk: "Move", Run: "Move", "Stand Still": "Stationary" }[m] || m) : driven(u) || inAir(u) ? ({ Walk: "Cruise", Run: "Flank", "Stand Still": "Stationary" }[m] || m) : m);
  const crewWord = (u) => (fam(u) === "vehicle" ? "Crew" : fam(u) === "infantry" || fam(u) === "armor" ? "Troopers" : "Pilot");
  const skill2 = (u) => (fam(u) === "vehicle" ? "driving" : fam(u) === "infantry" || fam(u) === "armor" ? "anti-'Mech" : "piloting");
  const crewText = (u) => { const f = fam(u), second = f === "infantry" || f === "armor" ? u.kind.anti_mech : f === "proto" ? null : u.piloting; return `${u.gunnery ?? "?"}${second == null ? "" : " / " + second}`; };
  const typeText = (u) => { const k = u.kind; if (!k) return ""; const w = { infantry: "Infantry", "battle armor": "Battle armor", protomech: k.quad ? "ProtoMech, four-legged" : "ProtoMech", quadvee: "QuadVee", lam: "Land-Air 'Mech" }[k.type] || k.type.replace(/^./, (c) => c.toUpperCase()) + (k.trailer ? " trailer" : k.support ? " support vehicle" : " vehicle");
    return w + (k.motive ? `, ${k.motive.toLowerCase()}` : "") + (ut(u).form ? `, ${ut(u).form} mode` : ""); };
  const weight = (u) => (fam(u) === "infantry" || fam(u) === "armor" ? `${ut(u).men ?? "?"} of ${u.kind.strength}` : `${(u.kind || {}).tons ?? u.tons ?? "?"}`);
  const moveText = (u) => (driven(u) || inAir(u) ? `cruise ${u.walk} / flank ${u.run}` : fam(u) === "infantry" || fam(u) === "armor" ? `ground ${u.walk}` : `walk ${u.walk} / run ${u.run}`) + (u.jump ? ` / jump ${u.jump}` : "");
  // THE LEVEL A UNIT IS AT. The engine sends `ut.level` measured from the hex under it (negative: under water). The people playing count a flyer's level on the
  // map's own scale, the one the hexes and the up / down arrows are numbered in, so the hex's level is added. null: it stands on the ground or floats
  const ground = (hex) => ((S.board && S.board.hexes[gnd(hex)]) || {}).l || 0;
  const mapLevel = (u) => { const l = ut(u).level; return l == null || !u.hex ? null : l < 0 ? l : ground(u.hex) + l; };
  const levelWord = (u) => { const l = mapLevel(u); return l == null ? "" : ut(u).level < 0 ? `Depth ${-l}` : `Level ${l}`; };
  // A VTOL (the vehicle, and infantry on rotors) flies level: what passes under it does not lift or drop it. A WiGE and an AirMech follow the ground
  const rotor = (u) => !!(u && u.kind) && (u.kind.type === "VTOL" || u.kind.motive === "VTOL");
  const over = (hex, at) => Math.max(0, at - ground(hex));                  // `ut.level` of a flyer at map level `at` over this hex
  // the map level a move is flown at: it climbs or comes down first (flight.rs), so the level it ends at; one that lands stays up until it is there
  const flownAt = (u, end) => (!rotor(u) ? null : [end, u].map((x) => (x.hex && ut(x).level > 0 ? ground(x.hex) + ut(x).level : null)).find((l) => l != null) ?? null);
  // the words beside the unit on the map: [text, colour, opacity, tip]. `map`: its level is left out, the map has the marker for it (play_map.js `levelMark`)
  const flags = (u, map) => {
    if (!u.kind) return [];
    const out = (ut(u).tags || []).map((t) => [t, t === "STUNNED" ? "#ffd400" : "#e07468", 1, { IMMOBILE: "it cannot move for the rest of the battle", STUNNED: "its crew is stunned", "CREW KILLED": "its crew is dead" }[t] || t]);
    if (ut(u).floor > 0) out.unshift([`FLOOR ${ut(u).floor}`, "#9fd3ff", 1, "the floor of the building it is on; the ground floor is 0"]);
    const l = map ? "" : levelWord(u); if (l) out.unshift([l, "#9fd3ff", 1, ut(u).level > 0 ? `${ut(u).level} above the ground here` : "levels under water"]);
    if (ut(u).form && ut(u).form !== "'Mech") out.push([ut(u).form === "AirMech" ? "AIRMECH" : "VEHICLE", "#9fd3ff", 1, "the mode it is in"]);
    const c = cargo(u), foe = c.filter((x) => x.ut.host[1] === "swarm" && x.team !== u.team), own = c.length - foe.length;
    if (own) out.push([`CARRIES ${own}`, "#8fe0a0", 1, c.filter((x) => !foe.includes(x)).map((x) => `${x.name} ${x.mech}`).join(", ")]);
    if (foe.length) out.push([`SWARMED`, "#ff7a3c", 1, foe.map((x) => `${x.name} ${x.mech}`).join(", ")]);
    return out;
  };
  const swarmFlag = (u) => (u.kind ? [] : (() => { const c = cargo(u); if (!c.length) return []; const foe = c.some((x) => x.ut.host[1] === "swarm" && x.team !== u.team); return [[foe ? "SWARMED" : `CARRIES ${c.length}`, foe ? "#ff7a3c" : "#8fe0a0", 1, c.map((x) => `${x.name} ${x.mech}`).join(", ")]]; })());

  // ---- pictures (MegaMek's, spritemap_units.js; loaded only when such a unit is in the battle)
  let asked = false;
  const load = (then) => { if (asked) return; asked = true; const t = document.createElement("script"); t.src = "spritemap_units.js"; t.onload = then; document.head.appendChild(t); };
  const wanted = () => S.units.some((u) => u.kind);
  function pic(u) {      // the address of its picture; null: ask the 'Mechs' list
    if (!u.kind) return null;
    load(() => { if (S.board) redraw(); });
    const M = window.UNIT_SPRITE_MAP; if (!M) return "";
    const f = (n) => (n ? "sprites_units/" + encodeURIComponent(n) : null), K = M.kinds, k = u.kind;
    if (k.family === "mech") {
      if (ut(u).form === "Vehicle") return f(M.names[norm(u.mech) + "vehicle"] || K["quadvee vehicle"]);
      if (ut(u).form === "AirMech") { const n = norm(u.mech), X = window.MECH_SPRITE_MAP; if (X) { const hit = X.exact[n + "airmek"] || Object.entries(X.chassis).filter(([c]) => c.endsWith("airmek") && n.startsWith(c.slice(0, -6))).map(([, v]) => v)[0]; if (hit) return "sprites/" + encodeURIComponent(hit); } return f(K.airmech); }
      return null;
    }
    const t = k.type, big = t === "tracked" ? ((k.tons || 0) > 75 ? "tracked assault" : (k.tons || 0) > 55 ? "tracked heavy" : t) : t === "wheeled" && (k.tons || 0) > 55 ? "wheeled heavy" : t;
    return f(M.names[norm(u.mech)] || K[big] || K[t]);
  }

  // ---- WHERE A UNIT STANDS IN ITS HEX (spec Sa). Alone: the middle, as ever. With a 'Mech or a large vehicle: that one two thirds of the hex, the others a third
  // each on the far side. Two or three without one: half the hex each, in alternate corners. Four: the heaviest takes the large place.
  // {dx, dy: from the hex's centre in hex radii; r: the base's radius in hex radii, null = the size it has alone; lv: levels tall; up: levels its foot is above the ground}
  // (the large one's place and the small ones' are set so that no two bases touch and none leaves the hex; checked in tests/check_web_tabletop.py)
  const LARGE = [-0.37, 0], SMALL = [[2 / 3, 0], [0.365, -0.57], [0.365, 0.57]], SMALL_R = 0.3, HALF = [[0.5, 0], [-0.25, -Math.sqrt(3) / 4], [-0.25, Math.sqrt(3) / 4]], DRAWN = 0.94;
  // INFANTRY STANDS ON A ROUND BASE WITH NO FRONT (the owner, 2026-12-24: "infantry bases should be circles, and have no facing marker on the base, unless they're doing something that locks them to
  // a facing"): it has no facing (TW p.214) but for a platoon that serves field guns or an artillery piece (`faces`, unit_card.rs; TO:AUE p.123)
  const round = (u) => fam(u) === "infantry" || fam(u) === "armor", faces = (u) => !round(u) || !!ut(u).faces;
  const tall = (u) => (!u.kind ? 2 : fam(u) === "mech" ? (ut(u).form === "'Mech" ? 2 : 1) : u.kind.large ? 2 : 1);
  const alone = (u) => ({ dx: 0, dy: 0, r: fam(u) === "proto" || fam(u) === "infantry" || fam(u) === "armor" ? 0.5 : null, lv: tall(u), up: Math.max(0, ut(u).level || ut(u).floor || 0) });
  let memo = { key: null, map: new Map() };
  function places() {
    const list = S.units.filter(onMap), key = list.map((u) => `${u.id},${u.hex},${ut(u).level || 0},${ut(u).floor || 0},${ut(u).form || ""}`).join(";");
    if (key === memo.key) return memo.map;
    const by = new Map(), out = new Map();
    for (const u of list) { if (!by.has(u.hex)) by.set(u.hex, []); by.get(u.hex).push(u); }
    for (const here of by.values()) {
      if (here.length === 1) { out.set(here[0].id, alone(here[0])); continue; }
      const heavy = (u) => (fam(u) === "infantry" || fam(u) === "armor" ? 0 : u.tons || 0), full = (u) => !u.kind || fam(u) === "mech" || u.kind.large;
      const rest = [...here].sort((a, b) => (full(b) ? 1 : 0) - (full(a) ? 1 : 0) || heavy(b) - heavy(a) || a.id - b.id), one = full(rest[0]) || here.length > 3;
      const set = (u, [dx, dy], r) => out.set(u.id, { ...alone(u), dx, dy, r: r * (round(u) ? 0.88 : 1) });
      if (one) set(rest.shift(), LARGE, 2 / 3 * DRAWN);
      rest.forEach((u, i) => { if (one) set(u, SMALL[i % 3], i < 3 ? SMALL_R : 0.2); else set(u, HALF[i % 3], 1 / 2 * DRAWN); });
    }
    memo = { key, map: out }; return out;
  }
  const place = (u) => places().get(u.id) || alone(u);
  // its base's scale against a base that is alone in its hex (the flat map draws that one at 0.8 of the hex)
  const size = (p) => (p.r == null ? 1 : p.r / 0.8);
  // the height of the top of its base over its tile, in the 3D view's units
  const top = (u, uh) => { if (MV.figured(u)) return MV.figBase(); if (!u.kind) return uh; const p = place(u); return uh * (p.lv + p.up) / 2; };
  // a point of the unit on the screen, (a, b) in radii of ITS base
  // (a figure that is walking is a little off its hex: its marks go with it)
  const pt = (u, a, b, uh) => { const p = place(u), f = size(p), s = MV.figured(u) && MV.figShift(u.id); return s ? P(u.hex, p.dx + a * f + s.x / R, p.dy + b * f + s.z / R, top(u, uh) + s.y) : P(u.hex, p.dx + a * f, p.dy + b * f, top(u, uh)); };
  const outline = (u, k, uh) => Array.from({ length: round(u) ? 24 : 6 }, (_, i) => i * 2 * Math.PI / (round(u) ? 24 : 6)).map((a) => pt(u, k * Math.cos(a), k * Math.sin(a), uh).map((v) => v.toFixed(1)).join(",")).join(" ");
  // the foot of its base on the screen (where a flyer's stand meets it): the base's middle across, and the lowest point of its outline
  const foot = (u, uh) => { const p = place(u), f = size(p), up = u.kind ? uh * p.up / 2 : 0, q = (a, b) => P(u.hex, p.dx + a * f, p.dy + b * f, up); return { x: q(0, 0)[0], y: Math.max(...[0, 1, 2, 3, 4, 5].map((i) => q(Math.cos(i * Math.PI / 3), Math.sin(i * Math.PI / 3))[1])) }; };
  const rim = (u) => (round(u) ? { round: true, faces: faces(u) } : {});
  // what the 3D view needs beyond a 'Mech's (tabletop.js `buildUnits`)
  const piece = (u) => { const p = place(u); if (!u.kind && !p.dx && !p.dy && p.r == null) return {}; return { dx: p.dx, dy: p.dy, r: p.r, lv: p.lv, up: p.up, ...rim(u), ...(u.kind ? { pic: pic(u) || undefined } : {}), ...(turretDir(u) ? { turret: turretDir(u) } : {}) }; };

  // the unit where its move would take it: alone, at the size it has alone
  // (a VTOL at the level it will fly at, over the ground there)
  const ghost = (u, hex) => { if (!u.kind) return {}; const p = alone(u), t = offers(), l = t && t.level, at = !rotor(u) ? null : l && l.word === "Level" ? level().plan : mapLevel(u);
    return { r: p.r, lv: p.lv, up: t && t.land ? 0 : at == null ? p.up : over(hex, at), ...rim(u), pic: pic(u) || undefined }; };

  // ---- turrets: the picture keeps the hull's facing; an amber arrow says where a turned turret points
  const turretDir = (u) => { const pl = typeof plannedStance === "function" ? plannedStance(u) : null; if (fam(u) !== "vehicle") return null; const list = ut(u).turrets || []; if (!list.length) return null;
    const t = pl && !pl.flip ? pl.twist : (list[0] || [])[1] || 0, i = COMPASS.indexOf(u.facing); return i < 0 || !(t % 6) ? null : COMPASS[(i + t + 12) % 6]; };
  const stands = (u) => fam(u) === "vehicle";      // its picture does not turn with the weapons

  // ---- locations
  const GRID = { Front: "LT", Left: "LA", Right: "RA", Rear: "CT", Turret: "RT", "Front Turret": "RL", "Front Left": "LA", "Front Right": "RA", "Rear Left": "LL", "Rear Right": "RL", Body: "HD", Rotor: "HD",
    Torso: "CT", "Main Gun": "HD", Legs: "CT", Squad: "LT", Troopers: "LT" };
  const AB = { Front: "FR", Left: "LS", Right: "RS", Rear: "RR", Turret: "TU", "Front Turret": "FT", "Front Left": "FLS", "Front Right": "FRS", "Rear Left": "RLS", "Rear Right": "RRS", Body: "BD", Rotor: "RO", Torso: "T", "Main Gun": "MG", Legs: "LG", Squad: "SQ", Troopers: "TR" };
  const NAMES = { Left: "Left side", Right: "Right side" };
  const locGrid = (l) => GRID[l] || (/^Trooper /.test(l) ? "LT" : null);
  const locShort = (l) => AB[l] || (/^Trooper (\d+)/.test(l) ? "T" + /(\d+)/.exec(l)[1] : l);
  const locName = (l) => NAMES[l] || l;
  // the small words over a vehicle's weapon columns: which side they are on
  const labels = (u) => { if (fam(u) !== "vehicle") return ""; const seen = new Map(); for (const w of S.wlist[u.id] || []) { const l = [].concat(w.loc || [])[0], g = locGrid(l) || "CT"; if (!seen.has(g)) seen.set(g, locName(l)); }
    return [...seen].map(([g, t]) => `<span class="wlab" data-lab="${g}">${esc(t)}</span>`).join(""); };

  // ---- the Armor tab: seen from above, a pip a point, as the 'Mechs' (play_panels.js `tabArmor`); the damage only a crew, an engine or a turret can take is a red
  // dot where it sits with a line to its words, shown only once it happened
  function armor(u) {
    const f = fam(u), locs = u.locs || {}, mx = S.maxLoc[u.id] || {}, has = (l) => !!(locs[l] || mx[l]), Q = 9, rad = 3.1;
    let rows;
    if (f === "vehicle") rows = has("Front Left") ? [["Front"], ["Front Left", has("Front Turret") ? "Front Turret" : has("Turret") ? "Turret" : null, "Front Right"], ["Rear Left", has("Front Turret") ? "Turret" : null, "Rear Right"], ["Rear"]]
      : [["Front"], ["Left", has("Front Turret") ? "Front Turret" : has("Turret") ? "Turret" : has("Rotor") ? "Rotor" : null, "Right"], has("Front Turret") ? ["Turret"] : has("Turret") && has("Rotor") ? ["Rotor"] : [], ["Rear"]];
    else if (f === "proto") rows = [["Head"], ["Left Arm", "Torso", "Right Arm"], ["Main Gun", "Legs"]];
    else { const all = Object.keys(mx).length ? Object.keys(mx) : Object.keys(locs), n = 3; rows = []; for (let i = 0; i < all.length; i += n) rows.push(all.slice(i, i + n)); }
    rows = rows.map((r) => r.filter((l) => l && has(l))).filter((r) => r.length);
    const cols = (m) => Math.max(5, Math.min(12, Math.ceil(Math.sqrt(((m[0] || 0) + (m[2] || 0)) * 1.6)))), cells = {}, out = [];
    for (const l of rows.flat()) { const v = locs[l] || [0, 0, 0, true], m = mx[l] || v, c = cols(m), n = (x) => (x > 0 ? Math.ceil(x / c) : 0); cells[l] = { v, m, c, w: c * Q + 8, h: 16 + (n(m[0]) + n(m[2])) * Q + 14 }; }
    const G = 4, W0 = Math.max(...rows.map((r) => r.reduce((s, l) => s + cells[l].w + G, -G))) + 4;
    let y = 2; const chunks = tabChunks().filter((c) => c.uid === u.id), now = +((S.log.map((l) => /=== TURN (\d+)/.exec(l)).filter(Boolean).pop() || [])[1] || 0), lines = [];
    for (const r of rows) {
      const w = r.reduce((s, l) => s + cells[l].w + G, -G), h = Math.max(...r.map((l) => cells[l].h)); let x = 2 + (W0 - 4 - w) / 2;
      for (const l of r) {
        const { v, m, c, w: bw } = cells[l]; cells[l].x = x; cells[l].y = y; cells[l].hh = h;
        out.push(`<rect class="p38loc${v[3] ? " dead" : ""}" x="${x}" y="${y}" width="${bw}" height="${h}" rx="4"/><text class="p38lab" x="${x + bw / 2}" y="${y + 11}" text-anchor="middle">${esc(bw < 60 ? locShort(l) : locName(l))}</text>`);
        let yy = y + 16 + Q / 2;
        const block = (left, max, cls, k) => { if (!(max > 0)) return; const lost = max - Math.max(0, left), p = tabPips(max, c, x + 4 + Q / 2, yy, Q, false); p.forEach(([cx, cy], i) => out.push(tabPip(cx, cy, rad, "circle", i < lost ? "p38lost" : cls)));
          for (const q of chunks.filter((z) => z.loc === l && z.f === k)) lines.push(tabOutline(p.slice(q.from, Math.min(q.to, max)), Q, q.turn === now ? "p38chunk now" : "p38chunk")); yy += Math.ceil(max / c) * Q; };
        block(v[0], m[0], "p38a", "a"); block(v[2], m[2], "p38s", "s");
        out.push(`<text class="p38val" x="${x + bw / 2}" y="${y + h - 4}" text-anchor="middle">${v[3] ? "gone" : f === "infantry" ? v[2] : `${v[0]}/${v[2]}`}</text>`); x += bw + G;
      }
      y += h + G;
    }
    // the marks of damage that is not armor
    const hurt = ut(u).hurt || [], spot = (t) => { const at = (l, a, b) => { const c = cells[l] || cells[rows[0][0]]; return [c.x + c.w * a, c.y + c.hh * b]; };
      const loc = Object.keys(cells).sort((a, b) => b.length - a.length).find((l) => t.startsWith(l + " ")); if (loc) return at(loc, 0.85, 0.5);
      return /Motive/.test(t) ? at(cells.Right ? "Right" : "Front Right", 0.9, 0.85) : /Engine/.test(t) ? at("Rear", 0.6, 0.2) : /Crew|Driver|Pilot|Commander|pilot/.test(t) ? at("Front", 0.6, 0.85) : /Sensors/.test(t) ? at("Front", 0.75, 0.15) : /Flight/.test(t) ? at(cells.Rotor ? "Rotor" : "Rear", 0.8, 0.5) : at("Front", 0.5, 0.5); };
    const W = W0 + (hurt.length ? 150 : 0);
    hurt.forEach((t, i) => { const [hx, hy] = spot(t), ty = 12 + i * 15; out.push(`<line class="p38hurt" x1="${hx}" y1="${hy}" x2="${W0 + 6}" y2="${ty - 3}"/><circle class="p38hurt" cx="${hx}" cy="${hy}" r="3.4"/><text class="p38hurt" x="${W0 + 9}" y="${ty}">${esc(t)}</text>`); });
    const legend = `<div class="msg">${f === "infantry" ? "Each dot is a trooper." : "White: armor. Grey: structure. Red: lost, from the top left. Each outline is one hit (this turn's brighter)."}</div>`;
    return `<div class="p38arm"><svg viewBox="0 0 ${W} ${Math.max(y, 14 + hurt.length * 15)}" style="max-width:${W * 1.7}px" role="img" aria-label="Armor diagram">${out.join("")}${lines.join("")}</svg></div>${legend}`;
  }
  // what it carries and where, instead of the 'Mechs' critical slots
  function gear(u) {
    const names = S.critNames[u.id] || {}, dead = (l) => u.locs && u.locs[l] && u.locs[l][3], alive = u.crit_alive || {};
    const one = (l) => { const seen = new Map(); (names[l] || []).forEach((n, i) => { if (TAB_EMPTY(n)) return; const k = n + ((alive[l] || [])[i] === false ? "|x" : ""); seen.set(k, (seen.get(k) || 0) + 1); });
      return seen.size ? `<div><b>${esc(locName(l))}${dead(l) ? ' <span class="err">destroyed</span>' : ""}</b><ul>${[...seen].map(([k, n]) => `<li class="${dead(l) || k.endsWith("|x") ? "x" : ""}">${tabNameFit(k.replace(/\|x$/, ""))}${n > 1 ? " &times;" + n : ""}</li>`).join("")}</ul></div>` : ""; };
    return `<div class="p38crit two">${Object.keys(names).map(one).join("") || '<div class="msg">Nothing listed.</div>'}</div>`;
  }
  const hits = (u) => { const l = [...Object.entries(u.locs || {}).filter(([, v]) => v[3]).map(([k]) => `${esc(locName(k))} destroyed`), ...(ut(u).hurt || []).map(esc)]; return l.length ? `<ul class="p38hits">${l.map((t) => `<li>${t}</li>`).join("")}</ul>` : '<div class="msg">No critical damage yet.</div>'; };
  // who is aboard, and what it rides on (Status tab)
  const aboard = (u) => { const c = cargo(u), h = ut(u).host, on = h && unit(h[0]); if (!c.length && !on) return ""; const w = { swarm: "swarming it", rides: "riding outside", inside: "inside" };
    return `<h4>Aboard</h4><div class="acts">${on ? `<button data-act="ictx" data-u="${on.id}">${h[1] === "towed" ? "Towed by" : h[1] === "swarm" ? "Swarming" : "Aboard"} ${esc(on.name)} ${esc(on.mech)}</button>` : ""}${c.map((x) => `<button data-act="ictx" data-u="${x.id}">${esc(x.name)} ${esc(x.mech)} <small>${w[x.ut.host[1]]}${x.team !== u.team ? ", enemy" : ""}</small></button>`).join("")}</div>`; };

  // ---- a person's choices for the move (types_choice.rs): S.mv.types = {level: {word, now, plan, list: [[level, MP]]}, land, forms, shake, aboard, waiting}
  const offers = () => (S.mv && S.mv.types) || null;
  // sends a choice; the plan drawn so far is drawn again if the way is still open
  async function choose(set) {
    if (!S.mv || !S.req) return;
    const way = [...S.way], id = S.mv.unit;
    if (S.req.kind === "movement") { held = { id, way }; send({ types: set }); return; }
    const r = await query({ q: "types", unit: id, set }); if (r.error) { toast(r.error); return; }
    if (S.sel !== id) return;
    delete S.views[id]; await selectMover(id); if (way.length && S.sel === id) await setWay(way);
  }
  let held = null, press = null;
  async function resume() { const h = held; held = null; if (h && S.mv && S.mv.unit === h.id && h.way.length) await setWay(h.way); }
  // THE UP AND DOWN ARROWS (plan Section 8): on the right corner of the hex the unit moves to, in the turn arrows' style; blue for a level Cruise pays for,
  // yellow for Flank, grey for none. A press is one level; held, half a second's pause and then three a second.
  const level = () => { const l = (offers() && offers().level) || floorNow(); return l ? { ...l, plan: press ? press.at : l.plan } : null; };
  // THE FLOORS OF A BUILDING, on the same arrows (HYBRID_BUILDINGS; hybrid_buildings.rs `on_offer`): where infantry or a ProtoMech ends its move inside one or on its
  // roof. The choice goes with the move's answer, for it costs what the move leaves: S.mv.types.floors = {per: MP a floor, walk, at: {hex: [the floor it comes to,
  // the top one]}, jump: {hex: [floors a jump reaches]}}; the building's levels = its roof
  let floorPlan = null;
  function floorNow() {
    const f = offers() && offers().floors, u = f && unit(S.mv.unit); if (!u || S.attackSel || standing()) return null;
    const hex = S.dest || u.hex, o = S.dest ? optNow() : null, jump = !!o && o.mode === "Jump"; if (S.dest && !o) return null;
    const j = jump ? f.jump[hex] : null, a = jump ? null : f.at[hex]; if (!j && !a) return null;
    const now = j ? j[0] : a[0], left = f.walk - (o ? o.mp : 0), list = j ? j.map((x) => [x, 0]) : Array.from({ length: a[1] + 1 }, (_, i) => [i, Math.abs(i - now) * f.per]).filter((x) => x[0] === now || x[1] <= left);
    const key = [S.seq, u.id, hex, jump].join(), roof = ((S.board.hexes[gnd(hex)] || {}).core || {}).levels;
    return list.length < 2 ? null : { word: "Floor", now, list, key, roof, plan: floorPlan && floorPlan.key === key && list.some((x) => x[0] === floorPlan.at) ? floorPlan.at : now };
  }
  const withFloor = (ans) => { const l = floorNow(); return l && l.plan !== l.now && (ans.stay || ans.hex) ? { ...ans, floor: l.plan } : ans; };
  const floorMp = () => { const l = floorNow(); return l ? l.list.find((x) => x[0] === l.plan)[1] : 0; };
  function step(d) { const l = level(); if (!l) return null; const at = l.list.map((x) => x[0]).sort((a, b) => a - b), i = at.indexOf(l.plan) + d; return at[i] ?? null; }
  const walkOf = () => (S.mv && S.mv.walk) || 0;
  function levelCol(d) { const l = level(), n = step(d); if (n == null) return "#555d66"; const mp = l.list.find((x) => x[0] === n)[1]; return mp <= walkOf() ? "#00e5ff" : "#ffd400"; }
  function drawLevel(layer) {
    const l = level(); if (!l) return;
    const u = unit(S.mv.unit), hex = S.dest || (u && u.hex); if (!hex) return;
    const s = sc(hex), a = P(hex, 0, 0), b = P(hex, 1, 0), m = Math.max(1, Math.min(4, 38 / (Math.hypot(b[0] - a[0], b[1] - a[1]) || 1))), X = 1.05 + 0.25 * m, g = el("g", { "data-level": "1" }, layer);
    const [tx, ty] = P(hex, X, 0), num = el("text", { x: tx, y: ty + 5 * s * m, "text-anchor": "middle", "font-size": 15 * s * m, "font-weight": 800, fill: "#fff", stroke: "#000", "stroke-width": 3 * s, "paint-order": "stroke", "pointer-events": "none" }, g); num.textContent = shown(l);
    for (const d of [1, -1]) {
      const w = el("g", { "data-updown": d, role: "button", "aria-label": d > 0 ? "Up one level" : "Down one level", style: "cursor:pointer" }, g), y = (k) => -d * k * m;
      const [cx, cy] = P(hex, X, y(0.5)); el("circle", { cx, cy, r: R * 0.36 * s * m, fill: "transparent" }, w);
      const tri = el("polygon", { points: `${P(hex, X, y(0.72))} ${P(hex, X - 0.25 * m, y(0.32))} ${P(hex, X + 0.25 * m, y(0.32))}`, fill: levelCol(d), stroke: "#000", "stroke-width": 1.4 * s, "stroke-linejoin": "round" }, w);
      w.addEventListener("pointerdown", (e) => { e.stopPropagation(); e.preventDefault(); hold(d, () => { num.textContent = shown(level()); tri.setAttribute("fill", levelCol(d)); }); });
      w.addEventListener("click", (e) => e.stopPropagation());
    }
  }
  const shown = (l) => (l.word === "Floor" ? (l.plan === l.roof ? "Roof" : `F${l.plan}`) : l.word === "Depth" ? (l.plan ? `D${-l.plan}` : "0") : String(l.plan));
  function hold(d, show) {
    const l = level(); if (!l || press) return;
    const from = l.plan, t0 = performance.now(); press = { at: from };
    const go = () => { const n = step(d); if (n == null) return; press.at = n; sndPlay("toggle_on"); show(); };
    go(); let done = 0;
    const timer = setInterval(() => { const n = Math.floor((performance.now() - t0 - 500) / 333); while (done <= n) { done++; go(); } }, 40);
    const end = () => { clearInterval(timer); removeEventListener("pointerup", end); removeEventListener("pointercancel", end); removeEventListener("keyup", end); const at = press.at; if (at !== from) setLevel(l, at).finally(() => { press = null; chrome(); }); else { press = null; } };
    addEventListener("pointerup", end); addEventListener("pointercancel", end); addEventListener("keyup", end);
  }
  function setLevel(l, at) { if (l.word !== "Floor") return choose({ level: at }); floorPlan = { key: l.key, at }; redraw(); return Promise.resolve(); }
  document.addEventListener("keydown", (e) => { const d = e.key === "PageUp" ? 1 : e.key === "PageDown" ? -1 : 0; if (!d || !level() || !moving()) return; e.preventDefault(); if (!e.repeat) hold(d, () => redraw()); });
  // the buttons: the form, landing, shaking a swarm off, who gets off and on
  function buttons(all) {
    const t = offers(), out = []; if (!t) return out;
    const b = (label, set, on, title) => out.push(`<button data-act="ut-type" data-set="${esc(JSON.stringify(set))}" class="${on ? "on" : ""}"${title ? ` title="${esc(title)}"` : ""}>${esc(label)}</button>`);
    for (const f of t.forms || []) if (all || !f.on) b(f.on ? f.label : `${f.now ? "Stay" : "To"} ${f.label}${f.mp ? ` (${f.mp} MP)` : ""}`, { form: f.now ? null : f.id }, f.on && all);
    if (t.land != null) b("Land there", { land: !t.land }, t.land, "Sets down where the move ends: 1 MP for each level down");
    if (t.shake != null) b("Shake them off", { shake: !t.shake }, t.shake, "Drives erratically: Cruising MP, counted as flank speed, and a roll to throw the infantry off");
    const board = (t.waiting || []).filter((x) => x.on).map((x) => x.id);
    for (const x of t.waiting || []) b(`Load ${short(x.name)}`, { board: x.on ? board.filter((i) => i !== x.id) : [...board, x.id] }, x.on, `It must end its move in the infantry's hex (${x.hex}), with 1 MP left`);
    for (const x of t.aboard || []) b(`Unload ${short(x.name)}`, { unload: x.on ? null : x.id }, x.on, "Gets off where the move ends; one unit a turn");
    return out;
  }
  const short = (n) => { const u = S.units.find((x) => x.name === n); return u ? `${n} ${(u.mech || "").split(" ")[0]}` : n; };
  // the Commit button's words for them
  function commitWords(c) {
    const t = offers(); if (!t || standing()) return c;
    const l = level(), f = (t.forms || []).find((x) => x.on && !x.now), still = !S.dest && !S.attackSel, sub = [];
    if (l && l.plan !== l.now) { const mp = (l.list.find((x) => x[0] === l.plan) || [0, 0])[1], w = l.word === "Floor" ? (l.plan > l.now ? "Go up" : "Go down") : l.word === "Depth" ? (l.plan > l.now ? "Rise" : "Dive") : l.plan > l.now ? "Climb" : "Come down"; if (still) c = { ...c, lab: w, sub: `${mp} MP`, col: mp <= walkOf() ? "#00e5ff" : "#ffd400" }; else sub.push(l.word === "Floor" ? (l.plan === l.roof ? "roof" : `floor ${l.plan}`) : `${l.word.toLowerCase()} ${shown(l)}`); }
    if (f) c = { ...c, lab: f.id === "walk" || f.id === "swim" || f.id === "shore" ? c.lab : still && c.lab === "Stand still" ? "Convert" : `Convert + ${c.lab}` };
    if (t.shake) sub.push("shake off"); if (t.land) sub.push("land");
    if ((t.waiting || []).some((x) => x.on)) sub.push("load"); if ((t.aboard || []).some((x) => x.on)) sub.push("unload");
    return sub.length ? { ...c, sub: `${still && c.sub === "hold to commit" ? "" : c.sub + " · "}${sub.join(" · ")}` } : c;
  }

  // the MP a planned change of level takes, for the MP counter while no hex is chosen
  const climbing = () => { const l = level(); return l ? (l.list.find((x) => x[0] === l.plan) || [0, 0])[1] : 0; };

  const climbs = () => !!level();

  return { climbs, climbing, withFloor, floorMp, choose, resume, drawLevel, buttons, commitWords, other, fam, driven, hosted, onMap, cargo, modeWord, crewWord, skill2, crewText, typeText, weight, moveText, mapLevel, levelWord, over, faces, round, flownAt, flags, swarmFlag, wanted, pic, place, size, top, pt, outline, foot, piece, ghost, turretDir, stands, locGrid, locShort, locName, labels, armor, gear, hits, aboard };
})();
