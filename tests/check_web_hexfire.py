"""
tests/check_web_hexfire.py - FIRING AT A HEX ON THE PLAY PAGE (Daniel, 2026-12-02; Core p.182).

    python tests/check_web_hexfire.py

A person's Viking VKG-3A (an Arrow IV launcher) plays on the real play page in a phone-sized window. After the move the page asks
"fire at a hex?" before the unit targets: pick the Arrow IV, tap an empty hex in range and arc, Fire. The round is rolled and lands (a hit,
or a scatter), the shot is in the battle log, and the weapon is not offered again that turn. Needs node + Playwright + cargo.
Exit 0 = pass, 77 = skipped.
"""
import json, os, shutil, socket, subprocess, sys, tempfile, urllib.request

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")

VIKING = open(os.path.join(ENGINE, "fixtures", "_mtf", "meks", "3060u", "Viking VKG-3A.mtf"), encoding="utf-8").read()
SETUP = {"teams": [
    {"name": "Red", "colour": "#4b8fd8", "bot": "human", "units": [{"unit": "Viking VKG-3A", "mtf_text": VIKING, "gunnery": 4, "piloting": 5}]},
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
  let got = false;
  for (let i = 0; i < 80 && !got; i++) {
    await page.waitForFunction(() => window.__bm && (window.__bm.req || window.__bm.over), null, { timeout: 60000 });
    const k = await kind();
    if (k === 'hex_fire') { got = true; break; }
    if (k === 'deploy') { await page.locator('[data-deploy]').first().dispatchEvent('click'); await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(300); continue; }
    if (k === 'movement' || k === 'move_order') {
      await page.waitForSelector('[data-reach]', { timeout: 20000 });
      await page.locator('[data-reach]').last().dispatchEvent('click'); await page.waitForTimeout(400);
      // face into the board: the launcher's arc must have hexes in it (a unit deployed on the edge looks off the map)
      if (await page.locator('[data-arrow="S"]').count()) { await page.locator('[data-arrow="S"]').first().dispatchEvent('click'); await page.waitForTimeout(300); }
      await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(500); continue;
    }
    await page.waitForTimeout(400);
  }
  ok(got, 'the page asks "fire at a hex?" for the Arrow IV launcher');
  if (got) {
    const q = await page.evaluate(() => ({ text: document.getElementById('ask').innerText, opts: window.__bm.req.options, own: window.__bm.units.find((u) => u.id === window.__bm.req.unit).hex }));
    ok(/fire at a hex/i.test(q.text) && /Arrow ?IV/i.test(q.text), 'the question lists the Arrow IV: ' + q.text.replace(/\n/g, ' | ').slice(0, 120));
    const fireBtn = page.locator('[data-act="hf-fire"]');
    ok(await fireBtn.isDisabled(), 'Fire is off until a hex is tapped');
    // the hexes the page says the launcher can reach (range and arc)
    const cands = await page.evaluate(() => __bm.req.options[0].hexes.slice(0, 30));
    ok(cands.length > 0, 'hexes in range exist: ' + cands.length);
    let shot = false;
    for (const h of cands.slice(0, 40)) {
      if (!(await page.locator('[data-act="hf-fire"]').count())) break;
      await page.evaluate((h) => hexTap(h), h); await page.waitForTimeout(150);
      if (await fireBtn.isDisabled()) continue;
      await fireBtn.click();
      await page.waitForFunction((h) => window.__bm.log.join('\n').includes('at hex ' + h) || window.__bm.log.join('\n').includes('hex ' + h + ' is out of'), h, { timeout: 15000 }).catch(() => {});
      const log = await page.evaluate(() => window.__bm.log.join('\n'));
      if (log.includes('at hex ' + h)) { shot = true; ok(/Rolled \d+ - (HIT|missed)/.test(log), 'the round was rolled and landed or scattered'); break; }
    }
    if (!shot) console.log('LOG ' + (await page.evaluate(() => window.__bm.log.slice(-8).join(' // '))));
    ok(shot, 'a shot at an empty hex was fired and is in the log');
    const k2 = await kind();
    ok(k2 !== 'hex_fire' || !(await page.evaluate(() => window.__bm.req.options.some((o) => /Arrow/i.test(o.name)))), 'the launcher is not offered again');
  }
  // FIRE, MINES AND SMOKE ON THE MAP (Daniel, 2026-12-03): the engine sends what lies on the board with every question; the flat map draws a
  // moving sprite for each (SVG animation), and the same set reaches the tabletop
  const eff = await page.evaluate(() => { const e = window.__bm.req && window.__bm.req.effects; return e ? Object.keys(e).join(',') : null; });
  ok(eff === 'fires,mines,smoke', 'the question carries the board effects: ' + eff);
  const sp = await page.evaluate(() => { const hs = Object.keys(S.board.hexes).slice(40, 43); MV.setEffects({ fires: [hs[0]], mines: [[hs[1], 3]], smoke: [[hs[2], 2]] });
    const L = svg.querySelectorAll('g')[1]; return { kids: MV.layers.fx.children.length, anims: MV.layers.fx.querySelectorAll('animate,animateTransform').length, text: MV.layers.fx.textContent }; });
  ok(sp.kids === 3 && sp.anims > 20, 'three sprites with animation on the flat map: ' + JSON.stringify(sp));
  ok(/15/.test(sp.text), 'the minefield shows its damage box (3 clusters x 5 = 15)');
  const zs = await page.evaluate(() => { const vis = (c) => [...MV.layers.fx.querySelectorAll(c)].some((e) => e.style.display !== 'none'); MV.setDetail(); const a = [vis('.mine-det'), vis('.mine-sym')]; return { a, k: MV.k() }; });
  ok(zs.a[0] !== zs.a[1], 'a minefield shows either its detail or its hazard symbol, never both: ' + JSON.stringify(zs));
  await page.evaluate(() => MV.setEffects({ fires: [], mines: [], smoke: [] }));
  ok((await page.evaluate(() => MV.layers.fx.children.length)) === 0, 'the sprites go when the effects do');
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
        d = tempfile.mkdtemp(); js = os.path.join(d, "hexfire.js"); open(js, "w").write(NODE)
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        p = subprocess.run(["node", js, str(port), str(r["game"]), json.dumps(r["colours"])], capture_output=True, text=True, env=env, timeout=240)
        print(p.stdout.strip()); print(p.stderr.strip()[-600:])
        return 0 if p.returncode == 0 and "FAIL" not in p.stdout else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
