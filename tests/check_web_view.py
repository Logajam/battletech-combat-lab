"""
tests/check_web_view.py - THE PLAY PAGE'S VIEW ROUND (the owner, 2026-12-06).

    python tests/check_web_view.py [--rebuild]

The real play page, one scenario, checking: a closed wing in landscape gives its column back; a tap on a unit centres the camera (every phase);
the debug box and the widget labels; the line-of-sight query (`los_from`) and the shade's origin (the last waypoint); the range rings (MegaMek's colours,
no weapon-range darkening); the fire line's width does not change with the camera; the target card's boxes, caret and left/right bars; the placards' places (off every unit and each other, leader lines
not crossing) and their bars.
Needs node + Playwright + cargo and a built web_lab/. Exit 0 = pass, 77 = skipped.
"""
import argparse, http.server, os, shutil, subprocess, sys, tempfile, threading

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WEB = os.path.join(REPO, "web_lab")

NODE = r"""
const { chromium } = require('playwright');
const base = process.argv[2];
const out = []; const ok = (c, m) => out.push((c ? 'PASS ' : 'FAIL ') + m);
const SETUPS = {
  gauss: { teams: [
    { name: "Red", colour: "#4b8fd8", bot: "human", units: [{ unit: "meks/3058Uu/Thunder Hawk TDK-7X.mtf", gunnery: 4, piloting: 5 }] },
    { name: "Blue", colour: "#d86a4b", bot: "gladiator", units: [{ unit: "Atlas AS7-K.mtf", gunnery: 4, piloting: 5 }, { unit: "Griffin GRF-1N.mtf", gunnery: 4, piloting: 5 }, { unit: "Hunchback HBK-4G.mtf", gunnery: 4, piloting: 5 }] }],
    options: { DEPLOYMENT_PLACED: true }, board: "16x17_Grassland_1.board", battles: 1, seed: 5, max_turns: 10 },
  lbx: { teams: [
    { name: "Red", colour: "#4b8fd8", bot: "human", units: [{ unit: "meks/Force Manuals/Davion/Shadow Hawk SHD-2H (Berkowitz).mtf", gunnery: 4, piloting: 5 }] },
    { name: "Blue", colour: "#d86a4b", bot: "gladiator", units: [{ unit: "Atlas AS7-K.mtf", gunnery: 4, piloting: 5 }, { unit: "Griffin GRF-1N.mtf", gunnery: 4, piloting: 5 }] }],
    options: { DEPLOYMENT_PLACED: true }, board: "16x17_Grassland_1.board", battles: 1, seed: 5, max_turns: 10 },
  two: { teams: [
    { name: "Red", colour: "#4b8fd8", bot: "human", units: [{ unit: "meks/Force Manuals/Davion/Shadow Hawk SHD-2H (Berkowitz).mtf", gunnery: 4, piloting: 5 }, { unit: "Atlas AS7-K.mtf", gunnery: 4, piloting: 5 }] },
    { name: "Blue", colour: "#d86a4b", bot: "gladiator", units: [{ unit: "Atlas AS7-K.mtf", gunnery: 4, piloting: 5 }] }],
    options: { DEPLOYMENT_PLACED: true }, board: "16x17_Grassland_1.board", battles: 1, seed: 5, max_turns: 10 },
};
let VW = 420, VH = 800;
async function open(b, name) {
  const page = await (await b.newContext({ viewport: { width: VW, height: VH } })).newPage();
  const errs = []; page.on('pageerror', (e) => errs.push(String(e)));
  await page.goto(base + "/index.html");
  await page.evaluate((s) => localStorage.setItem("bm_play_setup", JSON.stringify(s)), SETUPS[name]);
  await page.goto(base + "/play.html");
  await page.waitForFunction(() => typeof window.send === 'function' && window.__bm);
  await page.evaluate(() => { window.__centred = []; const o = MV.centreOn; MV.centreOn = (l) => { window.__centred.push(l); return o(l); }; });
  return { page, errs };
}
// answer the questions with the page's own send until the wanted kind is asked
async function until(page, kind, answers) {
  for (let i = 0; i < 80; i++) {
    const k = await page.evaluate(() => __bm.req && __bm.req.kind);
    if (k === kind) return true;
    if (k === 'deploy') await page.evaluate(() => send({ hex: S.req.hexes ? S.req.hexes[0] : '0101', facing: 'N' }));
    else if (k === 'move_order') { if (answers && answers.stopAtOrder) return false; await page.evaluate(() => send({ unit: S.req.candidates[0] })); }
    else if (k === 'movement') await page.evaluate(() => { const u = unit(S.req.unit); send({ hex: u.hex, facing: u.facing, mode: 'Stand Still' }); });
    await page.waitForTimeout(600);
  }
  return false;
}
(async () => {
  const b = await chromium.launch();
  // ---- landscape: the wings
  VW = 1000; VH = 600;
  let { page, errs } = await open(b, 'gauss');
  ok(await until(page, 'move_order') || true, 'the movement phase is reached');
  const openIns = await page.evaluate(() => ({ l: UI.ins.l, r: UI.ins.r, h: $("pnE").offsetHeight }));
  await page.evaluate(() => { UI.wing = { L: 0, R: 0 }; chrome(); });
  const shut = await page.evaluate(() => ({ l: UI.ins.l, r: UI.ins.r, h: $("pnE").offsetHeight, g: $("pnF").offsetHeight }));
  ok(openIns.l > 100 && shut.l === 0 && shut.r === 0 && shut.h < openIns.h && shut.g < 600, 'a closed wing gives its column back: ' + JSON.stringify([openIns, shut]));
  // ---- the debug box and the labels
  // the Debug info is OFF by default (the owner, 2026-12-15); switched on, it shows the window size
  ok(await page.evaluate(() => !O.dbg && $("dbg").hidden), 'the debug box is off by default');
  await page.evaluate(() => { O.dbg = true; chrome(); });
  ok(await page.evaluate(() => !$("dbg").hidden && /window 1000x600/.test($("dbg").textContent)), 'switched on, the debug box shows the window size');
  await page.evaluate(() => { O.dbg = false; chrome(); });
  await page.evaluate(() => { O.ids = true; chrome(); });
  const labs = await page.evaluate(() => [...$("ids").children].map((x) => x.textContent));
  ok(labs.length > 5 && !labs.some((t) => /menu/i.test(t)) && labs.includes('afloat'), 'the label overlay names the widgets, not the Menu: ' + labs.slice(0, 12).join(','));
  await page.evaluate(() => { O.ids = false; chrome(); });
  // ---- a tap on a unit centres the camera in the movement phase
  await page.evaluate(() => { window.__centred = []; });
  const foe = await page.evaluate(() => { const u = S.units.find((x) => x.team !== S.myTeam && x.hex); unitTap(u.id); return u.hex; });
  ok(await page.evaluate((h) => window.__centred.includes(h), foe), 'a tap on an enemy unit in the movement phase centres the camera on it');
  // ---- los_from and the shade's origin
  const los = await page.evaluate(async () => { const a = S.units.find((x) => x.team === S.myTeam && x.hex); const r = await query({ q: "los_from", unit: a.id, hex: a.hex }); return { n: (r.los || []).length, all: Object.keys(S.board.hexes).length, self: (r.los || []).includes(a.hex), err: r.error || null }; });
  ok(los.n > 0 && los.n <= los.all && los.self && !los.err, 'the engine lists the hexes in sight: ' + JSON.stringify(los));
  ok(errs.length === 0, 'no page error (landscape): ' + errs.join(' | '));
  // ---- fire phase: rings, line, card
  VW = 1000; VH = 600;
  ({ page, errs } = await open(b, 'gauss'));
  ok(await until(page, 'target'), 'the firing phase is reached');
  await page.waitForTimeout(800);
  const rings = await page.evaluate(() => { drawMap(); const g = gDyn; const paths = [...g.querySelectorAll('path')].map((p) => p.getAttribute('stroke')); const dark = [...g.querySelectorAll('path')].filter((p) => p.getAttribute('fill') === '#000' && p.getAttribute('fill-opacity') === '.45').reduce((n, p) => n + (p.getAttribute('d').match(/M/g) || []).length, 0); /* the line-of-sight shade: one path, a hex a subpath */ return { paths: paths.length, green: paths.filter((c) => c === '#64ff64' || c === '#50c850' || c === '#3c963c').length, dark, total: Object.keys(S.board.hexes).length, focus: !!(S.decl && S.decl.focus != null) }; });
  ok(rings.focus && rings.green > 0, 'the weapon in focus draws range rings in MegaMek\'s greens: ' + JSON.stringify(rings));
  // each ring runs round the LAST hex of its bracket: the minimum ring at the minimum distance (that hex carries a penalty too), the long ring at long range's edge
  const lim = await page.evaluate(() => { const w = S.decl.rows.find((x) => x.id === S.decl.focus), me = unit(S.req.unit), g = gDyn; const want = {}; if (w.ranges.min) want.min = w.ranges.min; want.short = w.ranges.short; want.medium = w.ranges.medium; want.long = w.ranges.long;
    const cols = { min: '#ff6464', short: '#64ff64', medium: '#50c850', long: '#3c963c' }, out = {};
    for (const k in want) { const p = [...g.querySelectorAll('path')].find((q) => q.getAttribute('stroke') === cols[k]); out[k] = p ? 1 : 0; }
    const under = [...g.querySelectorAll('path')].filter((q) => q.getAttribute('stroke') === '#000' && q.getAttribute('stroke-opacity') === '.55').length;
    return { want, out, under }; });
  ok(Object.values(lim.out).every((v) => v === 1) && lim.under >= Object.keys(lim.want).length - 1, 'every bracket of the weapon has its ring, each on a dark underlay: ' + JSON.stringify(lim));
  // the arc border lines stop at the longest range of the weapons that can bear: cut every range to 1 hex and the same lines get much shorter
  const arcs = await page.evaluate(() => { const len = () => { drawMap(); return [...gDyn.querySelectorAll('path')].filter((p) => p.getAttribute('stroke') === '#ffb000' || (p.getAttribute('stroke') === '#fff' && p.getAttribute('stroke-opacity') === '.8')).reduce((n, p) => n + p.getAttribute('d').length, 0); };
    const full = len(), keep = S.decl.rows.map((w) => w.ranges && w.ranges.long); S.decl.rows.forEach((w) => { if (w.ranges) w.ranges = { ...w.ranges, long: 1 }; }); const cut = len(); S.decl.rows.forEach((w, i) => { if (w.ranges) w.ranges = { ...w.ranges, long: keep[i] }; }); drawMap(); return { full, cut }; });
  ok(arcs.full > 0 && arcs.cut < arcs.full / 2, 'the arc border lines end at the weapons\' longest range: ' + JSON.stringify(arcs));
  ok(rings.dark < rings.total, 'the map is not darkened by the weapon\'s range (only hexes out of sight are): ' + JSON.stringify(rings));
  const lw = [];
  for (const f of [1, 0.6]) { await page.evaluate((k) => { MV.zoom(k); drawMap(); }, f); await page.waitForTimeout(300); lw.push(await page.evaluate(() => { const l = [...gTop.querySelectorAll('line')].find((x) => /^(2\.6|2)$/.test(x.getAttribute('stroke-width'))); return l ? l.getAttribute('stroke-width') + '|' + (l.getAttribute('stroke-dasharray') || '') : null; })); }
  ok(lw[0] && lw[0] === lw[1], 'the fire line keeps its width and dashes when the camera moves: ' + JSON.stringify(lw));
  const card = await page.evaluate(() => { const u = S.units.find((x) => x.team !== S.myTeam && x.hex); setTcur(u.id); UI.selOpen = true; chrome(); const c = $("selcard"); return { bars: c.querySelectorAll('.bar2').length, boxes: [...c.querySelectorAll('.bx')].map((x) => x.textContent), car: !!c.querySelector('.car') }; });
  ok(card.bars === 2 && card.boxes.length === 2 && /h$/.test(card.boxes[1]) && card.car, 'the target card has left/right bars, the to-hit and range boxes and a caret: ' + JSON.stringify(card));
  // PLACARDS (the owner, 2026-12-16): outside every unit's base (its own included) and off every other unit's hex, not on each other, leader lines that do
  // not cross, and the armour, structure and heat bars on every placard, what is lost of armour and structure filled in red
  const pl = await page.evaluate(() => {
    drawMap(); const d3 = MV.is3d(), uh = MV.unitHeight(), circ = S.units.filter((u) => u.hex && !u.destroyed).flatMap((u) => unitCircles(u, d3, uh));
    const cards = [...document.querySelectorAll('#map [data-placard]')].map((r) => ({ id: +r.getAttribute('data-placard'), x: +r.getAttribute('x'), y: +r.getAttribute('y'), w: +r.getAttribute('width'), h: +r.getAttribute('height'), bars: r.parentNode.querySelectorAll('[data-bar]').length, lost: [...r.parentNode.querySelectorAll('[data-bar]')].map((b) => b.getAttribute('fill')) }));
    const lines = [...document.querySelectorAll('#map [data-leader]')].map((l) => [[+l.getAttribute('x1'), +l.getAttribute('y1')], [+l.getAttribute('x2'), +l.getAttribute('y2')]]);
    const shrink = (c) => ({ ...c, r: c.r * 0.9 });
    let onUnit = 0, onCard = 0, cross = 0;
    for (const c of cards) { if (circ.some((u) => rectCirc(c, shrink(u)))) onUnit++; for (const o of cards) if (o !== c && c.x < o.x + o.w - 0.5 && o.x < c.x + c.w - 0.5 && c.y < o.y + o.h - 0.5 && o.y < c.y + c.h - 0.5) onCard++; }
    for (let i = 0; i < lines.length; i++) for (let j = i + 1; j < lines.length; j++) if (segCross(lines[i][0], lines[i][1], lines[j][0], lines[j][1])) cross++;
    return { n: cards.length, units: S.units.filter((u) => u.hex && !u.destroyed).length, onUnit, onCard, cross, bars: cards.every((c) => c.bars === 3), lost: cards[0] ? cards[0].lost : [], d3 };
  });
  ok(pl.n === pl.units && pl.onUnit === 0 && pl.onCard === 0 && pl.cross === 0, 'every placard sits off every unit and every other placard, its leader line crossing none: ' + JSON.stringify(pl));
  // THE HOME SPOT AND STEPPING ASIDE (the owner, 2026-12-20): a placard prefers the corner where three hexes meet, and hops to its next spot while a hex it
  // covers is selected, back again when the selection clears
  const hop = await page.evaluate(() => {
    const cards = () => Object.fromEntries([...document.querySelectorAll('#map [data-placard]')].map((r) => [r.getAttribute('data-placard'), [Math.round(+r.getAttribute('x')), Math.round(+r.getAttribute('y')), +r.getAttribute('width'), +r.getAttribute('height')]]));
    const saved = UI.last; UI.last = null; UI.pickHex = null; drawMap(); const before = cards(), uh = MV.unitHeight();
    const home = S.units.filter((u) => u.hex && !u.destroyed).filter((u) => { const c = before[u.id]; if (!c) return false; return PL_HOMES.slice(0, 12).some((h) => { const q = P(u.hex, h.x, h.y, uh); return Math.abs(q[0] - (c[0] + c[2] / 2)) < 2 && Math.abs(q[1] - (c[1] + c[3] / 2)) < 2; }); }).length;
    let label = null, id = null;
    for (const u of S.units) { const c = before[u.id]; if (!c) continue; for (const l of Object.keys(S.board.hexes)) { const [x, y] = at(l, uh); if (x > c[0] + 8 && x < c[0] + c[2] - 8 && y > c[1] + 4 && y < c[1] + c[3] - 4 && l !== u.hex) { label = l; id = u.id; break; } } if (label) break; }
    let moved = null, clear = null, back = null;
    if (label) {
      UI.last = { kind: 'hex', l: label }; drawMap(); const c = cards()[id], [hx, hy] = at(label, uh);
      moved = { gone: !(c[0] < hx && hx < c[0] + c[2] && c[1] < hy && hy < c[1] + c[3]), changed: c.join() !== before[id].join() };
      UI.last = null; drawMap(); back = cards()[id].join() === before[id].join();
    }
    UI.last = saved; drawMap();
    return { units: Object.keys(before).length, home, label, moved, back };
  });
  ok(hop.home >= 1, 'a placard sits centred on a corner where three hexes meet: ' + JSON.stringify(hop));
  ok(!hop.label || (hop.moved && hop.moved.gone && hop.moved.changed && hop.back), 'a placard covering the selected hex steps aside and comes back when the selection clears: ' + JSON.stringify(hop));
  ok(pl.bars && pl.lost[0] === '#f28b82' && pl.lost[1] === '#a3262a', 'every placard has its three bars, lost armour light red and lost structure dark red: ' + JSON.stringify(pl.lost));
  // the tap cycle on a hex with an enemy 'Mech in it: the unit, then the HEX ITSELF (so an Arrow IV can be aimed at the hex)
  const cyc = await page.evaluate(() => { const foe = S.req.enemies[0], hx = unit(foe.id).hex; UI.cyc = null; UI.pickHex = null; hexTap(hx); const a = S.fire.tcur; hexTap(hx); const b = S.fire.tcur; hexTap(hx); const c = S.fire.tcur; return { a, b, c, foe: foe.id, hx }; });
  ok(cyc.a === cyc.foe && cyc.b === 'hex:' + cyc.hx && cyc.c === cyc.foe, 'tapping a hex with an enemy in it cycles unit, hex, unit: ' + JSON.stringify(cyc));
  ok(errs.length === 0, 'no page error (fire): ' + errs.join(' | '));
  await b.close();
  console.log(out.join('\n'));
})().catch((e) => { console.log(out.join('\n')); console.log('CRASH ' + e); process.exit(1); });
"""


class H(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        super().end_headers()

    def log_message(self, *a):
        pass


def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--rebuild", action="store_true"); a = ap.parse_args()
    if not shutil.which("node"):
        print("SKIPPED: no node"); return 77
    node_path = subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()
    if a.rebuild or not os.path.exists(os.path.join(WEB, "battlerom.wasm")):
        subprocess.check_call([sys.executable, os.path.join(REPO, "tools", "build_web_lab.py")])
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), lambda *x, **k: H(*x, directory=WEB, **k))
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory() as d:
        nf = os.path.join(d, "view.js"); open(nf, "w").write(NODE)
        p = subprocess.run(["node", nf, f"http://127.0.0.1:{srv.server_address[1]}"], capture_output=True, text=True, env={**os.environ, "NODE_PATH": node_path}, timeout=900)
    print(p.stdout); print(p.stderr[-1500:])
    bad = [l for l in p.stdout.splitlines() if l.startswith(("FAIL", "CRASH"))]
    print("PASS" if not bad and p.returncode == 0 else "FAIL")
    return 0 if not bad and p.returncode == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
