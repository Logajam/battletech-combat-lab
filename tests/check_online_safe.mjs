// tests/check_online_safe.mjs - what the other player of an online game sends is read by engine/lab/web/online_safe.js: only known fields, of their own kind, inside
// their limits, come out. Run: node tests/check_online_safe.mjs   (exit code 0 = passed). The engine's side of it: engine/core/tests/names_inside.rs, check_lab_server.py.
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const root = dirname(dirname(fileURLToPath(import.meta.url))), S = createRequire(import.meta.url)(join(root, "engine/lab/web/online_safe.js"));
let failed = 0;
const ok = (c, what) => { if (!c) { failed++; console.log("  FAIL  " + what); } };
const refused = (f, what) => { try { f(); ok(false, what + ": taken"); } catch (e) { ok(e instanceof Error, what); } };
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const atlas = readFileSync(join(root, "data/Atlas AS7-K.mtf"), "utf8"), map = readFileSync(join(root, "data/16x17_Grassland_1.board"), "utf8");
const TAG = `<img src=x onerror=alert(1)>`;
const good = () => ({ teams: [0, 1].map((i) => ({ name: "Team " + i, colour: "#aa3322", bot: "human", settings: { PROTOS_PER_ACTIVATION: 5 }, zone: { boxes: [false, false, false, !i, false, !!i, false, false, false], walk_on: true, place: false },
  units: [{ unit: "Atlas AS7-K.mtf", gunnery: 3, piloting: 4, ammo: { "Left Torso:3": "Inferno" }, start: { hidden: true }, crew2: { gunnery: 4, piloting: 5 }, c3: { parent: "Team 0" }, aboard: "", suits: 4 }, { unit: "custom:Mordel bm 1", mtf_text: atlas, custom: "Mordel bm 1", gunnery: 4, piloting: 5 }] })),
  zone_mode: "rulebook", zone_opposite: false, board: { grid: [["16x17_Grassland_1.board", "maps/A B/16x17 X.board"]], name: "My map" }, battles: 20, seed: 7, threads: 0, max_turns: 100, options: { VEHICLES: true, TURN_LIMIT: 3, DUKE_BEHAVIOR: { aggressiveness: 5 } }, maps: { "16x17_Grassland_1.board": map } });

// an honest setup comes out as it went in, and cleaning it again changes nothing (both players must play the same one)
const once = S.setup(good());
for (const k of Object.keys(good())) ok(same(sorted(once[k]), sorted(good()[k])), "an honest setup keeps its " + k);
ok(same(once, S.setup(once)), "cleaning twice is cleaning once");
function sorted(v) { return Array.isArray(v) ? v.map(sorted) : v && typeof v === "object" ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, sorted(v[k])])) : v; }

// names of files: never a path, a drive, a device, a network address
const BAD = ["/etc/passwd", "../x.mtf", "a/../../x", "./x", "a//b", "C:\\Users\\x.mtf", "C:x.mtf", "\\\\host\\share\\x.mtf", "//host/x", "NUL.mtf", "a/com1.board", "x.mtf.", "x ", "", "a\u0000b", "x".repeat(301), null, 5, {}];
for (const n of BAD) {
  ok(!S.fileName(n), "refused as a file name: " + JSON.stringify(n));
  const s = good(); s.teams[0].units[0].unit = n; refused(() => S.setup(s), "a unit named " + JSON.stringify(n));
  if (n !== null) { const b = good(); b.board = n; refused(() => S.setup(b), "a map named " + JSON.stringify(n)); }
  refused(() => S.message({ t: "file", kind: "unit", id: n, text: atlas }), "a file named " + JSON.stringify(n));
}
// a tag of a page put into every value of a setup, one at a time: none comes out, and a colour or a number stays one
const walk = (v, path, out) => { if (v && typeof v === "object") for (const k of Object.keys(v)) walk(v[k], [...path, k], out); else out.push(path); return out; };
const tagged = (x) => { let hit = false; JSON.stringify(x, (k, v) => { if (typeof v === "string" && v.split("\n").some((l) => /<[a-z/!?]/i.test(l) && !/^\s*#/.test(l))) hit = true; return v; }); return hit; };
for (const path of walk(good(), [], [])) {
  for (const bad of [TAG, `4" style="x`, { a: 1 }, 1e308, null]) {
    const s = good(); let at = s; for (const k of path.slice(0, -1)) at = at[k]; at[path.at(-1)] = bad;
    let out = null; try { out = S.setup(s); } catch (e) { continue; }
    ok(!tagged(out), "a tag got through at " + path.join("."));
    ok(out.teams.every((t) => t.colour === undefined || /^#[0-9a-f]{3,6}$/i.test(t.colour)), "a colour is not a colour");
    ok(out.teams.every((t) => t.units.every((u) => Number.isInteger(u.gunnery) && u.gunnery >= 0 && u.gunnery <= 8 && Number.isInteger(u.piloting) && (u.suits === undefined || Number.isInteger(u.suits)))), "a skill is not a number after " + path.join("."));
  }
}
{ const s = good(); s.evil = 1; s.teams[0].evil = 1; s.teams[0].units[0].evil = 1; ok(!/evil/.test(JSON.stringify(S.setup(s))), "an unknown field got through"); }
{ const s = JSON.parse('{"__proto__":{"polluted":1}}'); S.deep(s); S.message({ t: "roster", players: [s], watchers: [s] }); ok({}.polluted === undefined, "a prototype was changed"); }
{ const s = good(); s.teams[0].units = Array(121).fill(s.teams[0].units[0]); refused(() => S.setup(s), "121 units in a team"); }
{ const s = good(); s.teams.push(s.teams[0]); refused(() => S.setup(s), "three teams"); }
{ const s = good(); s.board = { grid: Array(9).fill(Array(9).fill("x.board")) }; refused(() => S.setup(s), "a grid of 81 maps"); }
// a unit's and a map's text
ok(S.unitText(atlas) === atlas, "an honest unit's text is unchanged");
ok(!/<img/.test(S.unitText(atlas.replace("chassis:Atlas", "chassis:" + TAG))), "a tag in a unit's name");
ok(S.unitText("<BlockStart>\n<Name>\nx\n</Name>\n").includes("<Name>"), "a .blk file keeps its own lines");
refused(() => S.unitText("x".repeat(300000)), "a unit of 300 KB"); refused(() => S.unitText(7), "a unit that is a number");
ok(S.mapText(map) === map, "an honest map's text is unchanged");
for (const [n, t] of [["no size", "end"], ["a huge size", map.replace("size 16 17", "size 9999 9999")], ["a hex left out", map.replace(/^hex 0101.*$/m, "")], ["a line that is not a map's", map + "\nhello"], ["a tag", map.replace(/^hex 0101 (\S+) "[^"]*"/m, `hex 0101 $1 "${TAG}"`)], ["2 MB", map + "#".repeat(2e6)], ["a number", 5]]) refused(() => S.mapText(t), "a map with " + n);
// messages: only the kinds there are; nobody can ask for a file
for (const m of [null, 5, "x", [], {}, { t: 5 }, { t: "need", ids: ["Atlas AS7-K.mtf"] }, { t: "units", id: "x" }, { t: "constructor" }, { t: "__proto__" }]) ok(S.message(m) === null, "not a message: " + JSON.stringify(m));
ok(S.message({ t: "hello", name: "\u202eD" + TAG }).name.startsWith("D\u2039img"), "a name in the greeting");
ok(S.message({ t: "ready", on: true, commit: TAG }).commit === null, "a commit that is not one");
refused(() => S.message({ t: "start", seed: TAG, setup: good() }), "a seed that is not a number");
ok(S.message({ t: "seat", seat: "constructor" }).seat === 0, "a seat that is not one");
// a saved game and a watched step
{ const f = S.saved({ battlerom_game: 1, seed: "12345678901234567890", title: TAG, setup: good(), orders: { events: [{ answer: { hex: "0101", note: TAG } }] }, marks: [{ at: 1, label: TAG }], online: { out: [1] }, evil: 1 });
  ok(!tagged(f) && !f.online && !f.evil && f.orders.events[0].answer.hex === "0101" && f.seed === "12345678901234567890", "a saved game"); ok(same(f, S.saved(f)), "a saved game cleaned twice"); }
{ const e = S.step({ e: { winner: TAG, turns: TAG, replay_html: "<p>", log: ["a -> b", "2 < 3", TAG] } }).e; ok(!tagged(e) && e.turns === 0 && e.replay_html === undefined && e.log[0] === "a -> b" && e.log[1] === "2 < 3", "a watched battle's end"); }
ok(S.step({ f: { colour: TAG, units: [{ colour: "#123456" }] } }).f.units[0].colour === "#123456", "a watched step");
{ let d = {}; const top = d; for (let i = 0; i < 100; i++) d = d.a = {}; refused(() => S.step({ f: top }), "a step a hundred deep"); }
console.log(failed ? failed + " FAILED" : "ONLINE SAFE OK"); process.exit(failed ? 1 : 0);
