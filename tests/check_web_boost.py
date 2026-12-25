"""
tests/check_web_boost.py - MASC / SUPERCHARGER ON THE MOVE SCREEN (the owner, 2026-12-02; Core pp.45, 204).

    python tests/check_web_boost.py

A person's 'Mech with BOTH a MASC and a supercharger (data/TEST_Heat_Gear.mtf, walk 5) moves on the real play page in a phone-sized window:
  1. the hexes only the systems reach are tinted orange, and the plain running speed is not changed;
  2. a hex that needs ONE system: tapping Commit pops the warning up just ABOVE the Commit button, listing MASC and the supercharger each
     with the number its roll needs, a choice between them, and the move is made with the one picked (only that one is rolled);
  3. a hex that needs BOTH: the pop-up lists both with their numbers and no choice;
  4. an ordinary running hex: Commit makes no boost pop-up and nothing is rolled.
Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
"""
import json, os, shutil, socket, subprocess, sys, tempfile, urllib.request

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")

SETUP = {"teams": [
    {"name": "Red", "colour": "#4b8fd8", "bot": "human", "units": [{"unit": "TEST_Heat_Gear.mtf", "gunnery": 4, "piloting": 5}]},
    {"name": "Blue", "colour": "#d86a4b", "bot": "gladiator", "units": [{"unit": "Hunchback HBK-4G.mtf", "gunnery": 4, "piloting": 5}]}],
    "board": "16x17_Grassland_1.board", "battles": 1, "seed": 11, "max_turns": 100}

NODE = r"""
const { chromium } = require('playwright');
const PORT = +process.argv[2], GAME = process.argv[3], COLOURS = process.argv[4];
const out = []; const ok = (c, m) => { out.push((c ? 'PASS ' : 'FAIL ') + m); };
(async () => {
  const b = await chromium.launch(); const page = await (await b.newContext({ viewport: { width: 390, height: 780 }, deviceScaleFactor: 1 })).newPage();
  const errs = []; page.on('pageerror', (e) => errs.push(String(e)));
  await page.goto(`http://127.0.0.1:${PORT}/play.html?game=${GAME}&colours=${encodeURIComponent(COLOURS)}`);
  const hold = async () => { const bb = await page.locator('[data-act="commit"]').first().boundingBox(); await page.mouse.move(bb.x + bb.width / 2, bb.y + bb.height / 2); await page.mouse.down(); await page.waitForTimeout(900); await page.mouse.up(); };
  const kind = () => page.evaluate(() => window.__bm.req && window.__bm.req.kind);
  // deploy, then the first movement question
  for (let i = 0; i < 40; i++) {
    await page.waitForFunction(() => window.__bm && (window.__bm.req || window.__bm.over), null, { timeout: 60000 });
    const k = await kind();
    if (k === 'deploy') { await page.locator('[data-deploy]').first().dispatchEvent('click'); await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(300); continue; }
    if (k === 'movement' || k === 'move_order') { await page.waitForSelector('[data-reach]', { timeout: 20000 }); await page.waitForFunction(() => window.__bm.mv); break; }
    await page.waitForTimeout(300);
  }
  const mv = await page.evaluate(() => ({ run: __bm.mv.run, boost: __bm.mv.boost, opts: __bm.mv.options.map((o) => ({ hex: o.hex, facing: o.facing, mode: o.mode, mp: o.mp, boost: o.boost })) }));
  ok(mv.boost && mv.boost.systems.length === 2, 'both systems are offered: ' + JSON.stringify(mv.boost && mv.boost.systems));
  ok(mv.run === 8 && mv.boost.run[1] === 10 && mv.boost.run[2] === 13, 'plain run 8, one system 10, both 13: ' + JSON.stringify([mv.run, mv.boost.run]));
  const orange = await page.locator('[fill="#f88c00"]').count();   // one path for all the tinted hexes (play_questions.js drawReach), not a polygon each
  ok(orange > 0, 'hexes that need the systems are tinted orange (' + orange + ')');
  const tap = async (hex) => { if (await page.locator('[data-act="clear"]:not([disabled])').count()) { await page.locator('[data-act="clear"]').first().click(); await page.waitForTimeout(300); } for (let i = 0; i < 3; i++) { await page.locator(`[data-reach="${hex}"]`).first().dispatchEvent('click'); if (await page.waitForFunction((h) => String(__bm.dest) === String(h), hex, { timeout: 5000 }).then(() => true, () => false)) break; } await page.waitForTimeout(300); };   // the page has taken the hex as the destination before Commit (a slow machine was still on the last one)
  // a hex's need depends on the facing it ends in (a turn costs MP): the hexes to try are the ones EVERY way to end in needs `n` (the orange ones)
  const byHex = {}; for (const o of mv.opts) (byHex[o.hex] = byHex[o.hex] || []).push(o);
  const pick = (n) => { const h = Object.keys(byHex).find((k) => Math.min(...byHex[k].map((o) => o.mode === 'Walk' ? 0 : o.boost)) === n); return h ? byHex[h][0] : undefined; };
  // 4. an ordinary run: no boost pop-up
  const plain = mv.opts.find((o) => o.mode === 'Run' && o.boost === 0 && o.mp >= 7); await tap(plain.hex);
  await page.locator('[data-act="commit"]').first().click(); await page.waitForTimeout(500);
  ok(await page.locator('#ask .bst').count() === 0, 'a hex within the plain run: no MASC / supercharger pop-up');
  // 3. a hex that needs both systems: both listed, no choice
  if (await page.locator('#ask [data-act="cfm"][data-v="0"]').count()) { await page.locator('#ask [data-act="cfm"][data-v="0"]').first().click(); await page.waitForTimeout(300); }   // back from the plain run's confirmation, if it asked
  const two = pick(2); ok(!!two, 'a hex needing both systems exists');
  await tap(two.hex); await page.locator('[data-act="commit"]').first().click(); await page.waitForSelector('#ask .bst', { timeout: 15000 });
  const t2 = await page.evaluate(() => ({ radios: document.querySelectorAll('#ask input[name="bsel"]').length, text: document.getElementById('ask').innerText }));
  ok(t2.radios === 0 && /MASC/.test(t2.text) && /Supercharger/.test(t2.text) && /both/.test(t2.text), 'needs both: both listed, no choice: ' + t2.text.replace(/\n/g, ' | ').slice(0, 160));
  // The owner, 2026-12-05: the pop-up is centred over the Commit button, so the line between Go and Back to planning is over it
  const geo = await page.evaluate(() => { const c = document.querySelector('[data-act="commit"]').getBoundingClientRect(), g = document.querySelector('#ask [data-act="cfm"][data-v="1"]').getBoundingClientRect(), b = document.querySelector('#ask [data-act="cfm"][data-v="0"]').getBoundingClientRect(); return { commit: c.left + c.width / 2, line: (g.right + b.left) / 2, above: g.bottom <= c.top + 2 }; });
  ok(Math.abs(geo.commit - geo.line) < 4 && geo.above, 'the line between Go and Back is over the Commit button: ' + JSON.stringify(geo));
  await page.locator('#ask [data-act="cfm"][data-v="0"]').click();
  // 2. one system
  const one = pick(1); await tap(one.hex);
  await page.locator('[data-act="commit"]').first().click(); await page.waitForSelector('#ask .bst', { timeout: 15000 });
  const info = await page.evaluate(() => { const a = document.getElementById('ask').getBoundingClientRect(), c = document.querySelector('[data-act="commit"]').getBoundingClientRect(); return { aBottom: a.bottom, cTop: c.top, radios: [...document.querySelectorAll('#ask input[name="bsel"]')].map((i) => i.value), text: document.getElementById('ask').innerText.replace(/\s+/g, ' ') }; });
  ok(info.radios.length === 2 && info.radios.includes('masc') && info.radios.includes('supercharger'), 'one system needed: both listed with a choice ' + JSON.stringify(info.radios));
  ok(/MASC[^\n]*3\+/.test(info.text) && /Supercharger[^\n]*3\+/.test(info.text), 'each with its roll number: ' + info.text.replace(/\n/g, ' | ').slice(0, 200));
  ok(info.aBottom <= info.cTop + 1, `the pop-up sits above the Commit button (bottom ${Math.round(info.aBottom)} <= top ${Math.round(info.cTop)})`);
  if (process.env.SHOT) await page.screenshot({ path: process.env.SHOT });
  await page.locator('#ask input[value="supercharger"]').check();
  await page.locator('#ask [data-act="cfm"][data-v="1"]').click();
  await page.waitForFunction(() => window.__bm.log.join('\n').includes('Supercharger (turn 1'), null, { timeout: 20000 }).catch(() => {});
  const log = await page.evaluate(() => window.__bm.log.join('\n'));
  console.log('LOGTAIL ' + log.split('\n').slice(-6).join(' // ') + ' KIND ' + await kind() + ' ERR ' + await page.evaluate(() => window.__bm.req && window.__bm.req.error));
  ok(/Supercharger \(turn 1/.test(log) && !/MASC \(turn/.test(log), 'only the picked system (the supercharger) was rolled');
  ok(errs.length === 0, 'no page error ' + errs.join(' '));
  console.log(out.join('\n')); await b.close();
})().catch((e) => { console.log(out.join('\n')); console.log('FAIL script: ' + e); process.exit(1); });
"""


def main():
    if not shutil.which("node"):
        print("SKIPPED: no node"); return 77
    subprocess.run(["cargo", "build", "--release", "-q", "-p", "combatlab"], cwd=ENGINE, check=True, capture_output=True)
    s = socket.socket(); s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]; s.close()
    proc = subprocess.Popen([LAB, "--no-browser", "--port", str(port), "--web", os.path.join(ENGINE, "lab", "web")], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=dict(os.environ, BTSIM_ROOT=REPO))
    try:
        if "running" not in proc.stdout.readline():
            print("FAIL: combatlab did not start"); return 1
        req = urllib.request.Request(f"http://127.0.0.1:{port}/api/play_start", data=json.dumps({"setup": SETUP}).encode(), method="POST")
        r = json.loads(urllib.request.urlopen(req, timeout=60).read())
        if r.get("error"):
            print("FAIL: play_start:", r["error"]); return 1
        d = tempfile.mkdtemp(); js = os.path.join(d, "boost.js"); open(js, "w").write(NODE)
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        p = subprocess.run(["node", js, str(port), str(r["game"]), json.dumps(r["colours"])], capture_output=True, text=True, env=env, timeout=240)
        print(p.stdout.strip()); print(p.stderr.strip()[-600:])
        return 0 if p.returncode == 0 and "FAIL" not in p.stdout else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
