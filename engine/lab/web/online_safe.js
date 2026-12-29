// WHAT THE OTHER PLAYER SENDS IS CHECKED HERE FIRST (2026-12-29; the owner, 2026-12-28: "preventing malicious actors from doing anything malicious").
// The page at the other end of an online game may not be ours: its messages can hold anything. Every message of the lobby and every setup, saved game and
// watched step goes through this file before any other code sees it, and only what is written down here comes out: a known field, of its own kind, inside its
// limits. A field nobody listed is dropped. A new thing to send needs a line here (tests/check_online_safe.mjs holds the rules).
//
// Both machines must play the same battle, so the sender runs its own setup through the same functions: cleaning twice gives the same as cleaning once.
"use strict";
(function () {
  const MAX = { teams: 2, units: 120, cells: 64, playlist: 200, unitText: 256 * 1024, mapText: 1024 * 1024, files: 600, filesTotal: 24 * 1024 * 1024, savedText: 40 * 1024 * 1024, name: 24 };
  const isObj = (v) => !!v && typeof v === "object" && !Array.isArray(v);
  const own = (o, k) => (Object.prototype.hasOwnProperty.call(o, k) ? o[k] : undefined);
  const refuse = (why) => { throw new Error(why); };

  // text for the screen: no control characters, no marks that turn the writing direction round, and nothing the page could take for a tag
  const untag = (s) => s.replace(/<(?=[a-z\/!?]|$)/gi, "\u2039");
  const plain = (s) => untag(s.replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f\u200e\u200f\u202a-\u202e\u2066-\u2069]/g, ""));
  const text = (v, max) => (typeof v === "string" || typeof v === "number" ? plain(String(v).replace(/[\r\n\t]+/g, " ")).slice(0, max) : "");
  const whole = (v, lo, hi, d) => { const n = typeof v === "string" && /^-?\d{1,15}$/.test(v) ? +v : v; return typeof n === "number" && Number.isFinite(n) ? Math.min(hi, Math.max(lo, Math.round(n))) : d; };
  const colour = (v) => (typeof v === "string" && /^#[0-9a-f]{3}([0-9a-f]{3})?$/i.test(v) ? v : undefined);
  // the battle's seed: a whole number, written out (it can pass JavaScript's exact numbers)
  const seed = (v) => (/^\d{1,20}$/.test(String(v)) ? String(v) : refuse("The battle's seed is not a number."));

  // THE NAME OF A UNIT OR A MAP: the engine's own rule (scenario.rs `plain_name`): inside the data folder, never a path, a drive or a device
  const DEVICE = /^(con|prn|aux|nul|conin\$|conout\$|com.|lpt.)$/i;
  const fileName = (v) => typeof v === "string" && v.length > 0 && v.length <= 300 && !/[\u0000-\u001f\u007f\\:*?"<>|]/.test(v)
    && v.split("/").every((p) => p && !/[. ]$/.test(p) && !DEVICE.test(p.split(".")[0].trimEnd()));

  // A UNIT FILE'S TEXT. Whether it is a real unit is the engine's to say (`unit_eval`); here it is held to a size and its lines can hold no tag of a page (a .blk file's
  // own <Name> lines and any file's # comments stay as they are)
  function unitText(v) {
    if (typeof v !== "string" || !v.length || v.length > MAX.unitText) refuse("A unit that was sent is too large or empty.");
    return v.split("\n").map((l) => (/^\s*#/.test(l) || /^\s*<\/?[\w .\-'()&]+>\s*$/.test(l) ? l.replace(/[\u0000-\u0008\u000e-\u001f]/g, "") : plain(l))).join("\n");
  }
  // A MAP FILE'S TEXT: only the lines a map is made of. The engine reads it again, whole (board_parser.rs `check_sent_map`)
  function mapText(v) {
    if (typeof v !== "string" || v.length > MAX.mapText) refuse("A map that was sent is too large.");
    const size = /^size[ \t]+(\d{1,4})[ \t]+(\d{1,4})[ \t]*\r?$/m.exec(v);
    if (!size || +size[1] < 1 || +size[1] > 200 || +size[2] < 1 || +size[2] > 200) refuse("A map that was sent has no size, or is over 200 hexes.");
    let hexes = 0;
    for (const raw of v.split("\n")) {
      const l = raw.trim();
      if (!l || l[0] === "#" || l === "end" || /^(size|tag|option)\s/.test(l)) continue;
      if (!/^hex\s+\d{4,6}\s+-?\d{1,3}\s+"[^"<>]*"\s+"[^"<>]*"$/.test(l)) refuse("A map that was sent is not a map file.");
      hexes++;
    }
    if (hexes !== size[1] * size[2]) refuse("A map that was sent does not have all its hexes.");
    return v;
  }
  const mapSize = (t) => { const m = /^size[ \t]+(\d+)[ \t]+(\d+)/m.exec(t); return { width: +m[1], height: +m[2] }; };

  // A TABLE OF SMALL VALUES (ammunition, a unit's starting states, an option that is a table): names to on/off, numbers and words
  function small(v, depth) {
    if (typeof v === "boolean" || v === null) return v;
    if (typeof v === "number") return Number.isFinite(v) ? v : 0;
    if (typeof v === "string") return text(v, 120);
    if (depth <= 0) return undefined;
    if (Array.isArray(v)) return v.slice(0, 100).map((x) => small(x, depth - 1)).filter((x) => x !== undefined);
    if (isObj(v)) return Object.fromEntries(Object.keys(v).slice(0, 200).filter((k) => k.length <= 120 && k !== "__proto__").map((k) => [plain(k), small(v[k], depth - 1)]).filter((e) => e[1] !== undefined));
    return undefined;
  }
  const table = (v, ok) => { if (!isObj(v)) return undefined; const t = small(v, 1), e = Object.entries(t).filter(([, x]) => ok(x)); return e.length ? Object.fromEntries(e) : undefined; };
  // The settings: a name of capitals. The engine says which exist, of what kind, and refuses the ones that are not a player's (runs.rs `check_option`)
  const options = (v) => (isObj(v) ? Object.fromEntries(Object.keys(v).slice(0, 400).filter((k) => /^[A-Z][A-Z0-9_]{0,60}$/.test(k)).map((k) => [k, small(v[k], 3)]).filter((e) => e[1] !== undefined)) : {});
  const put = (o, k, v) => { if (v !== undefined) o[k] = v; return o; };

  function unit(u) {
    if (!isObj(u)) refuse("A unit that was sent could not be read.");
    // a unit that brings its own text has a label ("custom:Mordel bm 123"); one that does not is named by its file, and then only a file's name will do
    const has = own(u, "mtf_text") !== undefined, name = has ? text(u.unit, 300) || "custom" : own(u, "unit");
    if (!has && !fileName(name)) refuse("A unit that was sent has a name that is not a unit's.");
    const o = { unit: name };
    if (has) o.mtf_text = unitText(u.mtf_text);
    if (own(u, "custom")) o.custom = text(u.custom, 80) || "custom";
    o.gunnery = whole(u.gunnery, 0, 8, 4); o.piloting = whole(u.piloting, 0, 8, 5);
    put(o, "ammo", table(u.ammo, (x) => typeof x === "string")); put(o, "start", table(u.start, (x) => typeof x === "boolean"));
    if (isObj(u.crew2)) o.crew2 = { gunnery: whole(u.crew2.gunnery, 0, 8, 4), piloting: whole(u.crew2.piloting, 0, 8, 5) };
    if (typeof u.aboard === "string") o.aboard = text(u.aboard, 80);
    if (u.suits !== undefined) put(o, "suits", whole(u.suits, 1, 6, undefined));
    if (isObj(u.c3)) { const c = typeof u.c3.net === "string" ? { net: text(u.c3.net, 60) } : typeof u.c3.parent === "string" ? { parent: text(u.c3.parent, 80) } : undefined; put(o, "c3", c); }
    return o;
  }
  function team(t) {
    if (!isObj(t) || !Array.isArray(t.units)) refuse("A team that was sent could not be read.");
    if (t.units.length > MAX.units) refuse(`A team that was sent has over ${MAX.units} units.`);
    const name = text(t.name, 60), o = { name: name.trim() ? name : "Team" };          // not trimmed: `aboard` and the C3 links name a unit by its team's name
    put(o, "colour", colour(t.colour)); o.bot = /^[a-z]{1,20}$/.test(t.bot) ? t.bot : "human";
    const own_ = options(t.settings); if (Object.keys(own_).length) o.settings = own_;
    o.units = t.units.map(unit);
    if (isObj(t.zone)) o.zone = { boxes: Array.from({ length: 9 }, (_, i) => !!(Array.isArray(t.zone.boxes) && t.zone.boxes[i])), walk_on: t.zone.walk_on !== false, place: !!t.zone.place };
    return o;
  }
  const mapName = (v) => (fileName(v) ? v : refuse("A map that was sent has a name that is not a map's."));
  function grid(g) {
    const rows = g.grid, cols = Array.isArray(rows) && Array.isArray(rows[0]) ? rows[0].length : 0;
    if (!cols || rows.length * cols > MAX.cells || rows.some((r) => !Array.isArray(r) || r.length !== cols)) refuse("The map that was sent could not be read.");
    const o = { grid: rows.map((r) => r.map((x) => (x === null ? null : mapName(x)))) };
    if (own(g, "name")) o.name = text(g.name, 80);
    return o;
  }
  function board(b) {
    if (b === null || b === undefined) return null;                 // no map chosen yet
    if (typeof b === "string") return mapName(b);
    if (isObj(b) && Array.isArray(b.playlist)) return { playlist: b.playlist.slice(0, MAX.playlist).map((x) => (typeof x === "string" ? mapName(x) : isObj(x) ? grid(x) : refuse("The map list that was sent could not be read."))), order: b.order === "shuffle" ? "shuffle" : "sequence" };
    if (isObj(b) && b.grid) return grid(b);
    return refuse("The map that was sent could not be read.");
  }
  function boardIds(b) {
    const flat = (x) => (typeof x === "string" ? [x] : x && x.grid ? x.grid.flat() : []);
    return [...new Set((b && b.playlist ? b.playlist.flatMap(flat) : flat(b)).filter(Boolean))];
  }
  function maps(v, ids) {
    const o = {}; if (!isObj(v)) return o;
    for (const id of ids) if (own(v, id) !== undefined) o[id] = mapText(v[id]);
    return o;
  }
  // A WHOLE SETUP (lab.js `setup`)
  function setup(s) {
    if (!isObj(s) || !Array.isArray(s.teams) || s.teams.length !== MAX.teams) refuse("The setup that was sent could not be read.");
    const o = { teams: s.teams.map(team), zone_mode: ["switch", "swap", "fixed", "rotating", "random", "rulebook"].includes(s.zone_mode) ? s.zone_mode : "rulebook", zone_opposite: !!s.zone_opposite,
      board: board(s.board), battles: whole(s.battles, 1, 100000, 20), seed: /^\d{1,20}$/.test(String(s.seed)) ? s.seed : 0, threads: whole(s.threads, 0, 256, 0), max_turns: whole(s.max_turns, 1, 1000, 100) };
    if (s.full_power === true) o.full_power = true;
    const opts = options(s.options); if (Object.keys(opts).length) o.options = opts;
    const m = maps(s.maps, boardIds(o.board)); if (Object.keys(m).length) o.maps = m;
    return o;
  }

  // ANYTHING ELSE, LEFT IN ITS SHAPE (a saved game's order list, the steps of a watched battle): every text in it can hold no tag, and it cannot be endless
  function deep(v, room) {
    room = room || { nodes: 3000000, depth: 0 };
    if (typeof v === "string") return plain(v);
    if (typeof v !== "object" || v === null) return v;
    if (--room.nodes < 0 || room.depth > 60) refuse("What was sent is too large.");
    room.depth++;
    let o;
    if (Array.isArray(v)) o = v.map((x) => deep(x, room));
    else { o = {}; for (const k of Object.keys(v)) if (k !== "__proto__") o[plain(k)] = k === "colour" ? colour(v[k]) : deep(v[k], room); }
    room.depth--;
    return o;
  }
  // A SAVED GAME (play.js `saveFile`): what a game is started from, and nothing else of the file
  function saved(f) {
    if (!isObj(f) || !(f.battlerom_game || f.combatlab_game) || !isObj(f.orders) || !Array.isArray(f.orders.events)) refuse("That is not a BattleROM saved game.");
    const o = { battlerom_game: 1, title: text(f.title, 120), seed: seed(f.seed), setup: setup(f.setup), orders: deep(f.orders), marks: Array.isArray(f.marks) ? deep(f.marks) : [] };
    if (f.sim !== undefined) o.sim = whole(f.sim, 1, 1e9, 1);
    return o;
  }
  // one step of the battle a watcher is shown, from the host's page
  function step(m) {
    if (!isObj(m)) refuse("A step that was sent could not be read.");
    if (m.w === "start") return { w: "start", setup: setup(m.setup), seed: seed(m.seed), names: (Array.isArray(m.names) ? m.names : []).slice(0, 2).map((n) => text(n, 60)) };
    if (isObj(m.f)) return { f: deep(m.f) };
    if (isObj(m.e)) { const e = deep(m.e); delete e.replay_html; e.turns = whole(e.turns, 0, 100000, 0); return { e }; }
    return {};
  }
  const person = (p) => ({ name: text(isObj(p) ? p.name : "", MAX.name), ready: !!(isObj(p) && p.ready) });
  const hex64 = (v) => (typeof v === "string" && /^[0-9a-f]{64}$/.test(v) ? v : null);

  // THE LOBBY'S MESSAGES: each kind there is, with its fields. Any other message is not one (null)
  const KINDS = {
    hello: (m) => ({ name: text(m.name, MAX.name).trim() || "Player", proto: whole(m.proto, 0, 1000, 0), build: text(m.build, 64), released: text(m.released, 40), engine: m.engine === "desktop" || m.engine === "browser" ? m.engine : "unknown" }),
    file: (m) => ({ kind: m.kind === "map" ? "map" : "unit", id: fileName(m.id) ? m.id : refuse("A file that was sent has a name that is not a unit's or a map's."), text: typeof m.text === "string" ? m.text : null }),
    setup: (m) => ({ setup: setup(m.setup) }),
    team: (m) => ({ team: team(m.team) }),
    saved: (m) => ({ i: whole(m.i, 0, 9999, 0), n: whole(m.n, 1, 1100, 1), seat: m.seat === 1 ? 1 : 0, data: typeof m.data === "string" ? m.data.slice(0, 40000) : "" }),
    nosaved: () => ({}),
    seat: (m) => ({ seat: m.seat === 1 ? 1 : 0 }),
    ready: (m) => ({ on: !!m.on, commit: hex64(m.commit) }),
    reveal: (m) => ({ r: whole(m.r, 0, 0xffffffff, 0), nonce: text(m.nonce, 40) }),
    start: (m) => (m.saved ? { saved: true, seed: seed(m.seed) } : { saved: false, seed: seed(m.seed), setup: setup(m.setup) }),
    abort: (m) => ({ why: text(m.why, 300) }),
    roster: (m) => ({ players: (Array.isArray(m.players) ? m.players : []).slice(0, 2).map(person), watchers: (Array.isArray(m.watchers) ? m.watchers : []).slice(0, 16).map((w) => ({ ...person(w), seat: whole(isObj(w) ? w.seat : 0, 0, 99, 0), on: !!(isObj(w) && w.on) })) }),
    whost: (m) => ({ feedId: text(m.feedId, 40) || null, started: !!m.started }),
    wsync: () => ({}),
  };
  function message(m) {
    if (!isObj(m) || typeof m.t !== "string" || !Object.prototype.hasOwnProperty.call(KINDS, m.t)) return null;
    return { t: m.t, ...KINDS[m.t](m) };
  }

  const SAFE = { MAX, message, setup, team, saved, step, deep, text, fileName, unitText, mapText, mapSize, boardIds };
  if (typeof module !== "undefined" && module.exports) module.exports = SAFE; else window.ONLINE_SAFE = SAFE;
})();
