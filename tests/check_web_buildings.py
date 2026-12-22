"""
tests/check_web_buildings.py - BUILDINGS BY THE CORE RULES ON THE PLAY PAGE (option CORE_BUILDINGS; Core pp.130-137; engine buildings.rs).

    python tests/check_web_buildings.py

A person's two 'Mechs on a city map, on the real play page, once in a phone-sized window (touch) and once in a desktop one:
  1. the lit hexes of a ground move hold places inside buildings; a tap plans a way in; the Entry button beside Commit goes force, smash and (straight ahead,
     as the whole move) careful, and Commit's question names the forced entry's number or that it fails on purpose;
  2. the answers sent carry it, and the 'Mech ends inside: the map says so, the Hex tab names the building's class, its Threshold and Destroy Check number;
  3. in the 3D view the building round a 'Mech inside is glass and the 'Mech stands on the ground in it;
  4. a building that comes down leaves the map (and comes back when an earlier step is looked at), with rubble where the rules leave any.
Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
"""
import json, os, shutil, socket, subprocess, sys, tempfile, urllib.request

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")

SETUP = {"teams": [
    {"name": "Red", "colour": "#4b8fd8", "bot": "human", "units": [{"unit": "Griffin GRF-1N.mtf", "gunnery": 4, "piloting": 5}, {"unit": "Atlas AS7-K.mtf", "gunnery": 4, "piloting": 5}]},
    {"name": "Blue", "colour": "#d86a4b", "bot": "gladiator", "units": [{"unit": "Hunchback HBK-4G.mtf", "gunnery": 4, "piloting": 5}]}],
    "board": "maps/buildingsnobasement/citydowntown.board", "battles": 1, "max_turns": 100, "options": {"CORE_BUILDINGS": True}}

NODE = r"""
const { chromium } = require('playwright');
const PORT = +process.argv[2], GAME = process.argv[3], COLOURS = process.argv[4], PHONE = process.argv[5] === 'phone';
const out = []; const ok = (c, m) => { out.push((c ? 'PASS ' : 'FAIL ') + (PHONE ? 'phone: ' : 'desktop: ') + m); };
(async () => {
  const b = await chromium.launch({ args: ['--use-gl=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist'] });
  const ctx = await b.newContext(PHONE ? { viewport: { width: 390, height: 780 }, hasTouch: true, isMobile: true } : { viewport: { width: 1366, height: 800 } });
  const page = await ctx.newPage(), errs = []; page.on('pageerror', (e) => errs.push(String(e)));
  await page.goto(`http://127.0.0.1:${PORT}/play.html?game=${GAME}&colours=${encodeURIComponent(COLOURS)}`);
  const usable = (sel) => page.evaluate((s) => { const e = document.querySelector(s); if (!e) return { why: 'missing' }; const r = e.getBoundingClientRect(), t = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
    return { w: Math.round(r.width), h: Math.round(r.height), inside: r.x >= 0 && r.y >= 0 && r.right <= innerWidth && r.bottom <= innerHeight, top: !!t && (t === e || e.contains(t)), cut: e.scrollWidth > e.clientWidth + 1, text: e.textContent }; }, sel);
  const good = (u) => !u.why && u.h >= 30 && u.w >= 34 && u.inside && u.top && !u.cut;
  const tap = async (sel) => { const q = await page.locator(sel).first().boundingBox(), x = q.x + q.width / 2, y = q.y + q.height / 2; if (PHONE) await page.touchscreen.tap(x, y); else await page.mouse.click(x, y); await page.waitForTimeout(700); };
  const hold = async () => { const q = await page.locator('.commit').first().boundingBox(); await page.mouse.move(q.x + q.width / 2, q.y + q.height / 2); await page.mouse.down(); await page.waitForTimeout(900); await page.mouse.up(); await page.waitForTimeout(700); };
  const next = async (seq) => { await page.waitForFunction((s) => window.__bm && ((__bm.req && __bm.seq !== s) || __bm.over), seq, { timeout: 60000 }); await page.waitForTimeout(400); if (await page.evaluate(() => document.getElementById('report').style.display === 'block')) await page.locator('[data-act="report-close"]').first().click(); return page.evaluate(() => ({ kind: __bm.req && __bm.req.kind, seq: __bm.seq, over: __bm.over })); };
  const send = (a) => page.evaluate((x) => send(x), a);
  const shot = async (n) => { if (process.env.BLD_SHOTS) await page.screenshot({ path: `${process.env.BLD_SHOTS}/${PHONE ? 'phone' : 'desktop'}_${n}.jpg`, type: 'jpeg', quality: 60 }); };
  const go = async (h) => { await page.locator(`[data-reach="${h}"]`).first().dispatchEvent('click'); await page.waitForFunction((x) => S.dest === x, h, { timeout: 10000 }).catch(() => {}); await page.waitForTimeout(500); };
  const entry = () => page.evaluate(() => ({ btn: (document.querySelector('[data-act="entry"]') || {}).textContent, how: S.entryHow, lab: document.querySelector('.commit .lab').textContent, dest: S.dest }));
  let seq = -1, forced = false, careful = false, smashed = false, seen3d = false, fell = null;
  for (let i = 0; i < 90 && !(forced && careful && smashed && seen3d && fell); i++) {
    const q = await next(seq); if (q.over) break; seq = q.seq;
    const down = await page.evaluate(() => (S.effects && S.effects.down) || []);
    if (down.length && !fell) {
      fell = down[0]; const h = await page.evaluate((l) => S.board.hexes[l], fell[0]);
      ok(!h.b && !h.core && h.l === fell[1] && !!(h.f || {}).rubble === !!fell[2], 'a building that came down is off the map: ' + JSON.stringify([fell, h])); await shot('down');
      const back = await page.evaluate((l) => { const e = S.effects; MV.setEffects({ ...e, down: [] }); const was = !!S.board.hexes[l].b; MV.setEffects(e); return [was, !!S.board.hexes[l].b]; }, fell[0]);
      ok(back[0] && !back[1], 'and is there again when an earlier step is looked at');
    }
    if (q.kind === 'deploy') await page.evaluate(() => send({ hex: S.req.hexes[Math.floor(S.req.hexes.length / 2)], facing: 'S' }));
    else if (q.kind === 'move_order') await page.evaluate(() => send({ unit: S.req.candidates[0] }));
    else if (q.kind === 'fire_order') await page.evaluate(() => send({ unit: S.req.candidates[0] }));
    else if (q.kind === 'movement') {
      await page.waitForTimeout(400);
      const plan = await page.evaluate(() => { S.reachIdx = S.reachIdx || reachIndex(S.mv); const ins = Object.keys(S.reachIdx).filter(isIn), here = unit(S.req.unit).hex, civ = (h) => S.board.hexes[gnd(h)].core.class === 'civilian';
        return { here, firm: ins.filter((h) => !civ(h) && h !== here && S.reachIdx[h].some((o) => !o.careful)), careful: S.mv.careful, any: ins.length }; });
      if (plan.careful && !careful && plan.careful.hex !== plan.here) {
        careful = true; await go(plan.careful.hex);
        for (let k = 0; k < 3 && (await entry()).how !== 'careful'; k++) await tap('[data-act="entry"]');
        const e = await entry(); await shot('careful');
        ok(e.how === 'careful' && e.lab === 'Careful entry', 'careful entry is one of the ways in: ' + JSON.stringify(e));
        await hold(); await page.waitForTimeout(900);
        const log = await page.evaluate(() => S.log.join('\n')); ok(/with care: no roll/.test(log), 'and the engine enters with care');
        await shot('inside');
      } else if (plan.firm.length && (!forced || !smashed)) {
        const h = plan.firm[0]; await go(h); const e0 = await entry(), u = await usable('[data-act="entry"]'); await shot('force');
        ok(/Force/.test(e0.btn || '') && good(u), 'a way into a building offers its Entry button: ' + JSON.stringify([e0, u]));
        if (!forced) {
          forced = true; await hold(); const ask = await page.evaluate(() => document.getElementById('ask').innerText); await shot('ask');
          ok(/\d+\+ \(2D6\): forced entry at \d+ \(inside\)\. A failed roll is a Destroy Check/.test(ask), 'Commit asks with the forced entry\'s number: ' + ask.replace(/\s+/g, ' ').slice(0, 220));
        } else {
          smashed = true; await tap('[data-act="entry"]'); const e1 = await entry(); ok(e1.how === 'smash', 'a tap makes it fail on purpose: ' + JSON.stringify(e1));
          await hold(); const ask = await page.evaluate(() => document.getElementById('ask').innerText); ok(/fails on purpose/.test(ask), 'and Commit says so'); await shot('smash');
        }
        if (await page.locator('#ask [data-act="cfm"][data-v="1"]').count()) await page.locator('#ask [data-act="cfm"][data-v="1"]').first().click();
        await page.waitForTimeout(900);
        if (smashed) { const log = await page.evaluate(() => S.log.join('\n')); ok(/fails on purpose/.test(log), 'and the engine brings the wall in'); }
      } else {
        await page.evaluate(() => { const o = S.req.options.filter((x) => x.mode === 'Walk' || x.mode === 'Run').sort((a, c) => c.hexes - a.hexes)[0]; send(o && !o.careful ? { hex: o.hex, facing: o.facing, mode: o.mode } : { stay: true }); });
      }
    }
    else if (q.kind === 'target') {
      const inn = await page.evaluate(() => { const u = S.units.find((x) => x.team === S.myTeam && !x.destroyed && isIn(x.hex)); return u ? { id: u.id, hex: u.hex, core: S.board.hexes[gnd(u.hex)].core } : null; });
      if (inn && !seen3d) {
        seen3d = true;
        const flags = await page.evaluate((id) => [...document.querySelectorAll(`[data-unit="${id}"] [data-flag]`)].map((e) => e.dataset.flag), inn.id); ok(flags.includes('INSIDE'), 'the map marks a \'Mech inside a building');
        const text = await page.evaluate((h) => { const d = document.createElement('div'); d.innerHTML = pageHtml('Hex', { hex: h }); return d.innerText || d.textContent; }, inn.hex.slice(0, -1));
        ok(text.includes(`Threshold ${inn.core.threshold}`) && text.includes('(inside)'), 'the Hex tab names the building and who is in it: ' + text.replace(/\s+/g, ' ').slice(0, 200));
        await page.evaluate(() => MV.setMode('3d')); await page.waitForTimeout(2500);
        const t = await page.evaluate((x) => { const V = MV.tabletop() && MV.tabletop().three; if (!V) return null; redraw(); V.render(); const h = V.M.hexes.get(gnd(x.hex)); return { glass: V.ghostKey.split(',').includes(String(h.i)), drop: h.top - MV.top(x.hex), lev: x.core.levels }; }, inn);
        if (t) { ok(t.glass && t.drop > 0, 'in 3D its building is glass and it stands on the ground: ' + JSON.stringify(t)); await page.evaluate((h) => MV.centreOn(h), inn.hex); await page.waitForTimeout(900); await shot('3d'); } else out.push('NOTE no WebGL here: the 3D view was not looked at');
        await page.evaluate(() => MV.setMode('top')); await page.waitForTimeout(500);
      }
      await send({ target: null });
    }
    else if (q.kind === 'stand_up') await send({ stand: true });
    else if (q.kind === 'boost' || q.kind === 'jump_boost') await send({ use: false });
    else if (q.kind === 'tag' || q.kind === 'spot') await send({ target: null });
    else if (q.kind === 'physical') await send({ kind: null });
    else await send({});
  }
  ok(forced, 'a forced entry was planned'); ok(seen3d, 'a \'Mech was seen inside');
  if (!careful) out.push('NOTE no careful entry came up'); if (!smashed) out.push('NOTE no second building to smash'); if (!fell) out.push('NOTE no building came down');
  ok(errs.length === 0, 'no page error ' + errs.join(' '));
  console.log(out.join('\n')); await b.close();
})().catch((e) => { console.log(out.join('\n')); console.log('FAIL script: ' + e); process.exit(1); });
"""


def play(port, js, screen, seed):
    """One window plays one game. Returns (its lines, whether it passed)."""
    req = urllib.request.Request(f"http://127.0.0.1:{port}/api/play_start", data=json.dumps({"setup": dict(SETUP, seed=seed), "seed": seed}).encode(), method="POST")
    r = json.loads(urllib.request.urlopen(req, timeout=60).read())
    if r.get("error"):
        return "FAIL: play_start: " + r["error"], False
    env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
    p = subprocess.run(["node", js, str(port), str(r["game"]), json.dumps(r["colours"]), screen], capture_output=True, text=True, env=env, timeout=240)
    return (p.stdout.strip() + "\n" + p.stderr.strip()[-600:]).strip(), p.returncode == 0 and "FAIL" not in p.stdout


def main():
    if not shutil.which("node"):
        print("SKIPPED: no node"); return 77
    subprocess.run(["cargo", "build", "--release", "-q", "-p", "combatlab"], cwd=ENGINE, check=True, capture_output=True)
    s = socket.socket(); s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]; s.close()
    proc = subprocess.Popen([LAB, "--no-browser", "--port", str(port), "--web", os.path.join(ENGINE, "lab", "web")], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=dict(os.environ, BTSIM_ROOT=REPO))
    try:
        if "running" not in proc.stdout.readline():
            print("FAIL: combatlab did not start"); return 1
        js = os.path.join(tempfile.mkdtemp(), "buildings.js"); open(js, "w").write(NODE)
        good = True
        for screen, seed in (("phone", 11), ("desktop", 12)):
            text, passed = play(port, js, screen, seed)
            print(text); good = good and passed
        return 0 if good else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
