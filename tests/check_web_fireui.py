"""
tests/check_web_fireui.py - THE FIRING AND MOVEMENT CONTROLS OF THE PLAY PAGE (the owner, 2026-12-05).

    python tests/check_web_fireui.py [--rebuild]

The real play page (play.html, the browser build, a phone-sized window) with a person's team:
  1. NEXT TARGET (action bar, context button 3, firing phase): it steps through the enemies lowest base to-hit number first, a clockwise sweep
     among equals, and the camera is sent to each one (`MV.centreOn`, the view's own angle and distance), not framed with the shooter;
  1b. THE AUTOMATIC TWIST (2026-12-16): planning a weapon that needs a twist turns the sprite; a planned weapon the stance leaves out greys;
  2. STRIKE: a 'Mech with three Gauss rifles, only one of which bears on the target without a twist-free line: tiers 1 and 2 pick weapons
     (they did nothing and only tier 3 fired) and tier 3 still does;
  3. AMMUNITION: picking the LB-X's cluster bin switches the shot to cluster rounds and the weapon's target number follows (-1);
  3c. HEAT ROLL POP-UP (2026-12-12): weapons that would end the turn at a heat calling for a roll make Commit ask first, with each roll's number;
  4. NEXT UNIT (context button 3, movement phase): it steps through the units that still have to move and the camera goes to each;
  4b. ACTIVATION ORDER (2026-12-16): the first unit selected each phase follows last turn's order, movement and fire apart.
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
// the default start (walking on): the same force as `gauss` with no placed-start setting
SETUPS.walkon = { ...SETUPS.gauss, options: {} };
async function open(b, name) {
  const page = await (await b.newContext({ viewport: { width: 420, height: 800 } })).newPage();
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
    if (k === 'deploy') await page.evaluate(() => send({ hex: S.req.hexes ? S.req.hexes[0] : '0101', facing: 'S' }));
    else if (k === 'move_order') { if (answers && answers.stopAtOrder) return false; await page.evaluate(() => send({ unit: S.req.candidates[0] })); }
    else if (k === 'movement') await page.evaluate(() => { const u = unit(S.req.unit); send({ hex: u.hex, facing: u.facing, mode: 'Stand Still' }); });
    await page.waitForTimeout(600);
  }
  return false;
}
(async () => {
  const b = await chromium.launch();
  // ---- 1 and 2: three Gauss rifles; three enemies
  let { page, errs } = await open(b, 'gauss');
  ok(await until(page, 'target'), 'the firing phase is reached');
  // THE WEAPONS LIST IS A WINDOW IN THE LEFT WING'S AREA (the owner, 2026-12-19): the left wing shuts by itself, the list is not inside a panel, it ends above the
  // action bar, and a wing opened over it covers it; going wide and back keeps the wing's state, the list closing hands the wing back (wide)
  const wl = await page.evaluate(() => { UI.wl = 'list'; chrome(); const r = (id) => document.getElementById(id).getBoundingClientRect(), lb = r('wlistbox'), af = r('afloat'), o = {};
    o.shown = !document.getElementById('wlistbox').hidden && !!document.querySelector('#wlistbox .wb'); o.inPanel = !!document.querySelector('#pnE .wlist, #pnF .wlist'); o.wingShut = !document.getElementById('wingL').classList.contains('open');
    o.aboveBar = lb.bottom <= af.top + 0.5; o.rows = document.querySelectorAll('#wlistbox .wb').length;
    UI.wing.L = 1; chrome(); o.covered = document.getElementById('wingL').classList.contains('open') && +getComputedStyle(document.getElementById('wingL')).zIndex > +getComputedStyle(document.getElementById('wlistbox')).zIndex;
    UI.wing.L = 0; UI.wl = 'ring'; chrome(); o.gone = document.getElementById('wlistbox').hidden; return o; });
  ok(wl.shown && !wl.inPanel && wl.wingShut && wl.aboveBar && wl.rows > 0 && wl.covered && wl.gone, 'the weapons list is a window of its own: shown, in no panel, left wing shut, above the action bar, covered by a wing opened over it: ' + JSON.stringify(wl));
  const nt = await page.locator('[data-act="nexttarget"]').count();
  ok(nt === 1, 'the third context button is Next target in the firing phase');
  ok(await page.evaluate(() => [...document.querySelectorAll('#afloat button')].every((x) => x.getBoundingClientRect().right <= window.innerWidth + 0.5)), 'every action bar button is on screen with Next target showing');
  const order = await page.evaluate(() => sweepOrder().map((e) => e.id));
  const tns = await page.evaluate(() => sweepOrder().map((e) => ((S.fire.pvt.get(e.id) || {}).req || {}).base_tn));
  ok(order.length === 3 && tns.every((t, i) => i === 0 || t == null || tns[i - 1] == null || tns[i - 1] <= t), 'the sweep lists the enemies by base to-hit number, lowest first: ' + JSON.stringify([order, tns]));
  const seen = [];
  for (let i = 0; i < 4; i++) { await page.evaluate(() => { window.__centred.length = 0; }); await page.locator('[data-act="nexttarget"]').click(); await page.waitForTimeout(500); seen.push(await page.evaluate(() => ({ t: S.fire.tcur, c: window.__centred.slice(-1)[0], h: tgtOf(S.fire.tcur).hex }))); }
  ok(JSON.stringify(seen.slice(0, 3).map((x) => x.t).sort()) === JSON.stringify(order.slice().sort()) && seen[3].t === seen[0].t, 'the button visits every enemy once and wraps round: ' + JSON.stringify(seen.map((x) => x.t)));
  ok(seen.every((x) => x.c === x.h), 'the camera is sent to the selected enemy each time: ' + JSON.stringify(seen));
  // ---- 1b: THE AUTOMATIC TWIST, SHOWN WHILE PLANNING (the owner, 2026-12-16): a weapon that bears only with a twist turns the sprite's torso when it is
  // planned; a second weapon the stance cannot also bring to bear greys on the grid, is not counted, and a tap takes it off the plan
  {
    const r = await page.evaluate(() => {
      UI.twist = null; UI.flip = false; clearAll();
      // The stances are set here, in the engine's twists shape ({twist, flip, out}), so the check does not depend on where the units stand:
      // as the unit stands w is out of arc; a right twist brings w to bear and leaves v out; a left twist leaves both out.
      const ok = (w) => w.in_range && w.tn != null && !w.jammed;
      for (const e of S.req.enemies) {
        setTcur(e.id); const D = S.decl; if (!D || !S.fire.pvt.get(e.id)) continue;
        const rows = D.rows.filter(ok); if (rows.length < 2) continue;
        const w = rows[0], v = rows[1];
        S.fire.full.set(e.id, [{ twist: 0, flip: false, out: [w.id] }, { twist: 1, flip: false, out: [v.id] }, { twist: -1, flip: false, out: [w.id, v.id] }]);
        const me = activeUnit(), legs = me.facing;
        toggleWeapon(w);
        const one = { st: fireStance(), torso: torsoFacing(activeUnit()), legs, wst: weaponState(w), n: fireTotals().n };
        toggleWeapon(v);
        const two = { st: fireStance(), torso: torsoFacing(activeUnit()), wst: weaponState(w), vst: weaponState(v), n: fireTotals().n, planned: S.fire.assign.size };
        toggleWeapon(w);
        const three = { wst: weaponState(w), planned: S.fire.assign.size, has: S.fire.assign.has(w.id) };
        clearAll(); S.fire.full.delete(e.id);
        return { target: e.id, w: w.name, v: v.name, one, two, three };
      }
      return null;
    });
    ok(!!r, 'a target with two weapons that can be planned');
    if (r) {
      ok(r.one.st && (r.one.st.twist || r.one.st.flip) && r.one.torso !== r.one.legs && r.one.wst === 'on' && r.one.n === 1,
        'planning the weapon that needs a twist turns the sprite with the automatic twist, before anything is declared: ' + JSON.stringify(r));
      ok(r.two.wst === 'out' && r.two.vst === 'on' && r.two.n === 1 && r.two.planned === 2,
        'planning a second weapon the twist cannot also bring to bear: the stance the shot will take leaves the first greyed and uncounted: ' + JSON.stringify(r));
      ok(!r.three.has && r.three.planned === 1, 'a tap on the greyed planned weapon takes it off the plan: ' + JSON.stringify(r));
    }
    await page.evaluate(() => { UI.twist = null; UI.flip = false; clearAll(); });
  }
  // strike tiers
  const tiers = [];
  for (let t = 0; t < 3; t++) { await page.locator('[data-act="strike"]').first().click(); await page.waitForTimeout(700); tiers.push(await page.evaluate(() => S.decl && S.decl.sel.size)); }
  ok(tiers[0] > 0 && tiers[1] > 0 && tiers[2] > 0, 'Strike tiers 1, 2 and 3 each pick weapons: ' + JSON.stringify(tiers));
  ok(errs.length === 0, 'no page error (gauss): ' + errs.join(' | '));
  // ---- 3: the LB-X cluster bin
  ({ page, errs } = await open(b, 'lbx'));
  ok(await until(page, 'target'), 'the firing phase is reached (LB-X)');
  const w = await page.evaluate(() => { const r = S.decl.rows.find((x) => /LB/.test(x.name) && (x.bins || []).length > 1); return r && { id: r.id, tn: r.tn, bins: r.bins.map((x) => x.id), mode: r.mode }; });
  ok(!!w, 'the Shadow Hawk has an LB-X with two ammunition bins');
  if (w) {
    const res = [];
    for (const bid of w.bins) { await page.evaluate(([i, x]) => setWeapons({ bins: { [i]: x } }), [w.id, bid]); await page.waitForTimeout(1500); res.push(await page.evaluate((i) => { const r = S.decl.rows.find((x) => x.id === i); return { tn: r.tn, mode: r.mode, modes: r.modes.map((m) => m.label + ':' + m.tn) }; }, w.id)); }
    const cl = res.find((r) => /cluster/i.test(r.mode));
    ok(!!cl && cl.tn === Math.min(...res.map((r) => r.tn)) && new Set(res.map((r) => r.tn)).size === 2, 'picking the cluster bin changes the shot and its target number follows: ' + JSON.stringify(res));
  }
  // ---- 3b: the to-hit table in G.A.T.O.R. order (the owner, 2026-12-10): every separate item, no line for a modifier that is not there
  {
    const t = await page.evaluate(() => { const D = S.decl, w = D.rows.find((x) => x.tn != null && x.parts); if (!w) return null; const d = document.createElement('div'); d.innerHTML = tnTableHtml(D.req, w); return { tn: w.tn, parts: w.parts, letters: [...d.querySelectorAll('td.gl')].map((x) => x.textContent), rows: [...d.querySelectorAll('tr:not(.tot)')].map((r) => r.textContent), total: d.querySelector('tr.tot').textContent }; });
    ok(!!t, 'a weapon row carries its to-hit number in parts');
    if (t) {
      ok(t.parts.reduce((a, p) => a + p[1], 0) === t.tn, 'the parts add up to the number: ' + JSON.stringify(t.parts));
      ok(t.letters[0] === 'G' && [...t.letters].join('') === [...t.letters].sort((x, y) => 'GATOR'.indexOf(x) - 'GATOR'.indexOf(y)).join(''), 'the letters run G, A, T, O, R: ' + t.letters.join(''));
      ok(t.rows.every((r, i) => i === 0 || !/[+-]0$/.test(r)), 'no item that is nothing is listed: ' + JSON.stringify(t.rows));
      ok(!t.rows.some((r) => /stealth|prone|cover|sensors/i.test(r)), 'no title for a modifier that is not there: ' + JSON.stringify(t.rows));
      ok(!t.rows.some((r) => /^other/.test(r.slice(1))), 'no leftover "other" line: ' + JSON.stringify(t.rows));
    }
  }
  // ---- 3c: THE HEAT ROLL POP-UP (the owner, 2026-12-12): weapons picked that would end the turn at a heat that calls for a roll make Fire! ask first,
  // a tap or a hold alike, with each roll's number from the engine's own `heat_risks`; Back to planning sends nothing, Fire sends the fire
  {
    const risks = await page.evaluate(() => { const a = activeUnit(); return a && a.heat_risks; });
    ok(!!risks && JSON.stringify(risks.shutdown) === '[[26,10],[22,8],[18,6],[14,4]]' && risks.shutdown_auto === 30 && risks.ammo.length === 3 && risks.life_support.length === 0,
      'the engine sends the unit its heat rolls (shutdown steps, automatic at 30, ammunition while a live bin is left, no life support hit): ' + JSON.stringify(risks));
    await page.locator('[data-act="strike"]').first().click(); await page.waitForTimeout(700);
    await page.evaluate(() => { window.__sent = 0; const o = window.send; window.send = (...x) => { window.__sent++; return o(...x); }; });
    const calm = await page.evaluate(() => ({ n: S.decl.sel.size, h: heatIfFired(), risk: fireHeatRisk() }));
    ok(calm.n > 0 && calm.h < 14 && calm.risk === null, 'a plan that ends the turn below the first roll asks nothing: ' + JSON.stringify(calm));
    // the same plan with the unit carrying heat in: heat 20 at the end of the turn (shutdown 6+, ammunition 4+)
    const hot = await page.evaluate(() => { S.decl.req.heat = 1000; S.decl.req.heat -= heatIfFired() - 20; return { h: heatIfFired(), risk: fireHeatRisk() }; });
    ok(hot.h === 20 && hot.risk && JSON.stringify(hot.risk.z) === JSON.stringify(['shutdown: avoid on 6+', 'ammunition explosion: avoid on 4+']), 'heat 20 calls for the shutdown and ammunition rolls: ' + JSON.stringify(hot));
    await page.locator('[data-act="commit"]').click(); await page.waitForTimeout(400);
    const box = await page.evaluate(() => { const b = document.querySelector('[data-act="heat-cfm"][data-v="1"]'), c = b && b.closest('.cfm'); return { up: !!b, text: c ? c.textContent : '', sent: window.__sent }; });
    ok(box.up && /Heat 20 at the end of the turn/.test(box.text) && /Shutdown: avoid on 6\+/.test(box.text) && /Ammunition explosion: avoid on 4\+/.test(box.text) && box.sent === 0,
      'a tap on Commit opens the pop-up with the heat and each roll, and sends nothing: ' + JSON.stringify(box));
    await page.locator('[data-act="heat-cfm"][data-v="0"]').click(); await page.waitForTimeout(300);
    const back = await page.evaluate(() => ({ up: !!document.querySelector('[data-act="heat-cfm"]'), sent: window.__sent, n: S.decl && S.decl.sel.size }));
    ok(!back.up && back.sent === 0 && back.n === calm.n, 'Back to planning closes it, sends nothing and keeps the weapons picked: ' + JSON.stringify(back));
    await page.evaluate(() => commitNow()); await page.waitForTimeout(300);   // the hold
    const held = await page.evaluate(() => ({ up: !!document.querySelector('[data-act="heat-cfm"]'), sent: window.__sent }));
    ok(held.up && held.sent === 0, 'holding Commit asks too: ' + JSON.stringify(held));
    await page.locator('[data-act="heat-cfm"][data-v="1"]').click(); await page.waitForTimeout(300);
    ok(await page.evaluate(() => window.__sent) > 0, 'Fire in the pop-up sends the fire');
  }
  ok(errs.length === 0, 'no page error (LB-X): ' + errs.join(' | '));
  // ---- 4: next unit in the movement phase (two own units)
  ({ page, errs } = await open(b, 'two'));
  ok(await until(page, 'move_order') && await page.evaluate(() => __bm.req && __bm.req.kind) === 'move_order', 'the movement order question is asked');
  ok(await page.locator('[data-act="nextunit"]').count() === 1, 'the third context button is Next unit in the movement phase');
  ok(await page.evaluate(() => [...document.querySelectorAll('#afloat button')].every((x) => x.getBoundingClientRect().right <= window.innerWidth + 0.5)), 'every action bar button is on screen with Next unit showing');
  const sels = [];
  for (let i = 0; i < 3; i++) { await page.evaluate(() => { window.__centred.length = 0; }); await page.locator('[data-act="nextunit"]').click(); await page.waitForTimeout(800); sels.push(await page.evaluate(() => ({ s: S.sel, c: window.__centred.slice(-1)[0], h: (unit(S.sel) || {}).hex }))); }
  ok(new Set(sels.map((x) => x.s)).size === 2 && sels[2].s === sels[0].s, 'Next unit cycles through the two units: ' + JSON.stringify(sels.map((x) => x.s)));
  ok(sels.every((x) => x.c === x.h && x.h), 'the camera goes to each unit as it is selected: ' + JSON.stringify(sels));
  // ---- 4b: ACTIVATION ORDER (the owner, 2026-12-16): next turn begins with the unit that went first last turn, movement and fire each by its own order
  {
    const r = await page.evaluate(() => {
      const c = S.req.candidates.slice(); if (c.length < 2) return null;
      S.log.push('\n=== TURN 7 ==='); actNote('move', c[1]); actNote('move', c[0]); actNote('fire', c[0]); actNote('fire', c[1]);
      S.log.push('\n=== TURN 8 ===');
      const firsts = { move: actFirst('move', c), fire: actFirst('fire', c), onlyLeft: actFirst('move', [c[0]]) };
      HANDLERS.move_order(S.req);
      return { c, firsts, sel: S.sel };
    });
    ok(!!r, 'two units to order');
    if (r) {
      ok(r.firsts.move === r.c[1] && r.sel === r.c[1], 'the movement phase begins with the unit that moved first last turn: ' + JSON.stringify(r));
      ok(r.firsts.fire === r.c[0], 'the firing phase keeps its own order: ' + JSON.stringify(r));
      ok(r.firsts.onlyLeft === r.c[0], 'once that unit has gone, the next in last turn\'s order is first: ' + JSON.stringify(r));
    }
  }
  ok(errs.length === 0, 'no page error (movement): ' + errs.join(' | '));
  // ---- walking on is the default (Core p.37; the owner, 2026-12-10): a unit still off the map draws a route through waypoints
  {
    const { page, errs } = await open(b, 'walkon');
    let entering = false;
    for (let i = 0; i < 40 && !entering; i++) {
      const st = await page.evaluate(() => ({ k: __bm.req && __bm.req.kind, entry: !!(__bm.mv && __bm.mv.entry) }));
      if (st.k === 'move_order') await page.evaluate(() => send({ unit: S.req.candidates[0] }));
      else if (st.k === 'movement' && st.entry) entering = true;
      await page.waitForTimeout(400);
    }
    ok(entering, 'a unit that starts off the map is asked to walk on');
    if (entering) {
      const r = await page.evaluate(async () => {
        const walks = S.mv.options.filter((o) => o.mode === 'Walk'), h1 = walks.sort((a, b) => a.mp - b.mp)[Math.floor(walks.length / 2)].hex;
        await pickDest(h1);
        const first = { way: S.way.slice(), path: (S.path || []).length };
        const h2 = Object.keys(S.wrIdx || {}).find((h) => h !== h1);
        if (h2) await pickDest(h2);
        return { first, way: S.way.slice(), path: (S.path || []).length, dest: S.dest, h2 };
      });
      ok(r.first.way.length === 1 && r.first.path > 0, 'tapping a hex for a unit walking on plots a route from the edge: ' + JSON.stringify(r.first));
      ok(r.h2 && r.way.length === 2 && r.dest === r.h2 && r.path >= r.first.path, 'a second tap adds a waypoint and the route goes on: ' + JSON.stringify(r));
    }
    ok(errs.length === 0, 'no page error (walk-on route): ' + errs.join('; '));
  }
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
        nf = os.path.join(d, "fireui.js"); open(nf, "w").write(NODE)
        p = subprocess.run(["node", nf, f"http://127.0.0.1:{srv.server_address[1]}"], capture_output=True, text=True, env={**os.environ, "NODE_PATH": node_path}, timeout=900)
    print(p.stdout); print(p.stderr[-1500:])
    bad = [l for l in p.stdout.splitlines() if l.startswith(("FAIL", "CRASH"))]
    print("PASS" if not bad and p.returncode == 0 else "FAIL")
    return 0 if not bad and p.returncode == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
