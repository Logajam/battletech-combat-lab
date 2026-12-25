#!/usr/bin/env python3
"""tests/check_web_warbook.py - THE WARBOOK on the website, as a person uses it (the owner, 2026-12-25: "a static unit preview image to the view unit, and configure unit windows, with the
Edit Warbook button near it. The editor can open up its own window"), in headless Chromium against web_lab/:

  1. View unit (the eye of the Unit Browser) and Configure unit show the 'Mech's picture with the button beside it; a unit that is no 'Mech has neither;
  2. the button opens the warbook in a window of its own, on that unit, in its team's colour;
  3. a changed look is saved under the name, the picture in the open windows changes, the 3D board wears it for every variant of the chassis (and for no other chassis); deleting it brings the stock model back;
  4. a drawn model and one made from the name both open, a menu and a number change them, Undo takes it back, a code made there opens as the same look; the orbit and the free camera work;
  5. no page error.
Exit code 0 = passed, 77 = skipped (no node, Playwright or web build).
"""
import json, os, shutil, subprocess, sys, tempfile, threading

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from check_web_tabletop import WEB, Isolated, Quiet, free_port  # noqa: E402

NODE = r"""
const { chromium } = require('playwright');
(async () => {
  const base = process.argv[2], out = { errors: [] };
  const b = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', '--enable-webgl'] });
  const ctx = await b.newContext({ viewport: { width: 1200, height: 860 } });
  ctx.on('page', (p) => { p.on('pageerror', (e) => out.errors.push(String(e))); p.on('console', (m) => { if (m.type() === 'error' && !/WebGL|GPU/i.test(m.text())) out.errors.push(m.text().slice(0, 160)); }); });
  const p = await ctx.newPage(); await p.goto(base + '/index.html'); await p.waitForFunction(() => window.lab === undefined ? typeof lab !== 'undefined' && lab.units && lab.units.length > 100 : true, null, { timeout: 60000 });
  await p.waitForTimeout(500);
  const src = (q) => p.evaluate((q) => { const i = document.querySelector(q + ' .unit-pic-at img'); return i ? i.src : null; }, q), pic = async (q) => { await p.waitForSelector(q + ' .unit-pic-at img', { timeout: 30000 }).catch(() => {}); return src(q); };
  // 1
  const id = await p.evaluate(() => lab.units.find((u) => u.name === 'Atlas AS7-D').id); await p.evaluate((id) => openSheet(id, null, null), id);
  const sheet = await pic('.dialog.sheet'); out.sheet = [(sheet || '').length > 4000, await p.locator('.dialog.sheet [data-warbook]').count()];
  await p.evaluate((id) => { const t = lab.teams[0]; t.colour = '#d86a4b'; addUnits(t, [id]); openUnitConfig(0, t.units.length - 1); }, id); const conf = await pic('.dialog.unitcfg'); out.config = [(conf || '').length > 4000, conf !== sheet, await p.locator('.dialog.unitcfg [data-warbook]').count()];
  // 2
  const [w] = await Promise.all([ctx.waitForEvent('page'), p.click('.dialog.unitcfg [data-warbook]')]); const up = (q) => q.waitForFunction(() => window.__wb && window.__wb.now().mech, null, { timeout: 60000 }); await up(w); await w.waitForTimeout(400);
  out.opened = await w.evaluate(() => [document.getElementById('unit').value, document.getElementById('from').value, __wb.V.unitList[0].colour]);
  // 4
  const look = () => w.evaluate(() => JSON.stringify(__wb.now().look)), l0 = await look(), num = w.locator('.slide input[type=number]').first(); await num.fill('7'); await num.press('Tab'); const l1 = await look();
  await w.locator('#fields select').first().selectOption({ index: 2 }); const l2 = await look(); await w.click('#undo'); const l3 = await look(); out.edit = [l1 !== l0, l2 !== l1, l3 === l1];
  await w.click('#copy'); const code = await w.inputValue('#code'); await w.click('#reset'); const l4 = await look(); await w.fill('#code', code); await w.click('#paste'); out.code = [l4 === l0, (await look()) === l1];
  await w.click('#orbit'); await w.waitForTimeout(700); const y = await w.evaluate(() => __wb.tt.camera.yaw); await w.click('#view'); await w.click('#free'); for (let i = 0; i < 12; i++) await w.click('#closer'); out.camera = [Math.abs(y - 24) > 2, await w.evaluate(() => __wb.tt.camera.dist) < 10]; await w.click('#free');
  // 3
  const key = (n) => p.evaluate((n) => UnitFigs.keyOf(n), n), k0 = await key('Atlas AS7-K'); await w.click('#save'); out.said = await w.textContent('#say'); await p.waitForTimeout(900);
  out.saved = [k0, await key('Atlas AS7-K'), await key('Atlas II AS7-D-H'), (await src('.dialog.unitcfg')) !== conf, (await src('.dialog.sheet')) !== sheet];
  await p.reload(); await p.waitForTimeout(800); await p.evaluate(() => UnitPreview.picture('Atlas AS7-K', '#8a97a5')); out.again = await key('Atlas AS7-K');
  await w.click('#del'); await w.click('#del'); await p.waitForTimeout(600); out.gone = (await key('Atlas AS7-K')) === k0;
  // one made from the name, and a name nobody has
  const bare = await w.evaluate(() => { const r = __wb.rows().find((r) => !__wb.drawnBy.get(r[0]) && ![...__wb.drawnBy.values()].some((d) => d.chassis === r[1])); return (r[1] + ' ' + r[2]).trim(); });
  await w.goto(base + '/warbook.html?unit=' + encodeURIComponent(bare)); await up(w); out.rolled = await w.evaluate(() => [document.getElementById('fromrow').hidden, !!__wb.now().look.plan]);
  await w.goto(base + '/warbook.html?unit=Nobody'); await up(w); out.nobody = [await w.textContent('#say'), await w.inputValue('#unit')];
  out.style = await w.evaluate(() => [getComputedStyle(document.querySelector('.titlebar')).backgroundColor, getComputedStyle(document.getElementById('panel')).backgroundColor]);
  await b.close(); console.log('RESULT ' + JSON.stringify(out));
})();
"""


def main():
    if not shutil.which("node"):
        print("SKIPPED: no node"); return 77
    if not os.path.exists(os.path.join(WEB, "warbook.html")):
        print("SKIPPED: no web build with the warbook (python tools/build_web_lab.py)"); return 77
    node_path = subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()
    if subprocess.run(["node", "-e", "require('playwright')"], capture_output=True, env={**os.environ, "NODE_PATH": node_path}).returncode:
        print("SKIPPED: no Playwright"); return 77
    port = free_port(); httpd = Quiet(("127.0.0.1", port), lambda *args, **kw: Isolated(*args, directory=WEB, **kw))
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory() as tmp:
        nf = os.path.join(tmp, "probe.js"); open(nf, "w").write(NODE)
        p = subprocess.run(["node", nf, f"http://127.0.0.1:{port}"], capture_output=True, text=True, env={**os.environ, "NODE_PATH": node_path}, timeout=600)
    line = next((l for l in p.stdout.splitlines() if l.startswith("RESULT ")), None)
    if not line:
        print("FAIL: the browser gave no result\n", p.stdout[-1500:], p.stderr[-1500:]); return 1
    o = json.loads(line[7:]); failures = 0

    def ck(ok, text):
        nonlocal failures
        print(f"{'ok  ' if ok else 'FAIL'} {text}"); failures += 0 if ok else 1

    ck(o["sheet"] == [True, 1], f"View unit shows the 'Mech's picture and the Edit Warbook button ({o['sheet']})")
    ck(o["config"] == [True, True, 1], f"so does Configure unit, in the team's colour ({o['config']})")
    ck(o["opened"] == ["Atlas AS7-D", "drawn", "#d86a4b"], f"the button opens the warbook on that unit, in a window of its own ({o['opened']})")
    ck(all(o["edit"]), f"a number and a menu change the look, Undo takes it back ({o['edit']})")
    ck(all(o["code"]), f"Original look, and a copied code opens as the same look ({o['code']})")
    ck(all(o["camera"]), f"the orbit turns, the free camera goes closer than the limit ({o['camera']})")
    s = o["saved"]
    ck(s[1] == "own:atlas" and s[2] != s[1] and s[3] and s[4] and o["again"] == "own:atlas", f"a saved look is worn by every variant of its chassis and no other, at once and after a reload; the open pictures change ({s}, {o['said']})")
    ck(o["gone"], "a deleted look gives the stock model back")
    ck(o["rolled"] == [True, True] and "No unit called" in o["nobody"][0] and o["nobody"][1] == "Atlas AS7-D", f"a 'Mech without a drawn model opens as rolled from its name; an unknown name says so ({o['rolled']} {o['nobody']})")
    ck(o["style"] == ["rgb(81, 108, 136)", "rgb(223, 227, 232)"], f"the light style of the Lab ({o['style']})")
    ck(not o["errors"], f"no page error ({o['errors'][:3]})")
    print("ALL PASSED" if not failures else f"{failures} FAILED")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
