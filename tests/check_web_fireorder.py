"""
tests/check_web_fireorder.py - P21 (b), CHOOSING THE FIRE ORDER ON THE PLAY PAGE (the owner, 2026-12-03).

Two human Vikings v a Hunchback, phone-sized window. At the fire step the page shows the target screen of the unit first in line; a tap on the other
unit selects it (nothing is sent); a plan is not a declaration until Commit; declared fire shows as arrows; a long press on one lists weapons and target
numbers only. Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
"""
import json, os, shutil, socket, subprocess, sys, tempfile, urllib.request

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")

VIKING = open(os.path.join(ENGINE, "fixtures", "_mtf", "meks", "3060u", "Viking VKG-3A.mtf"), encoding="utf-8").read()
SETUP = {"teams": [
    {"name": "Red", "colour": "#4b8fd8", "bot": "human", "units": [{"unit": "Viking VKG-3A", "mtf_text": VIKING, "gunnery": 4, "piloting": 5},
                                                                     {"unit": "Viking VKG-3A", "mtf_text": VIKING, "gunnery": 4, "piloting": 5}]},
    {"name": "Blue", "colour": "#d86a4b", "bot": "gladiator", "units": [{"unit": "Hunchback HBK-4G.mtf", "gunnery": 4, "piloting": 5}]}],
    "board": "16x17_Hilltops_1.board", "battles": 1, "seed": 5, "max_turns": 100}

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
  let done = false;
  for (let i = 0; i < 200 && !done; i++) {
    await page.waitForFunction(() => window.__bm && (window.__bm.req || window.__bm.over), null, { timeout: 60000 });
    if (await page.evaluate(() => !!window.__bm.over)) break;
    // the combat report covers the action bar now (the owner, 2026-12-05): its Close is the Report button
    if (await page.evaluate(() => document.getElementById('report').style.display === 'block')) { await page.locator('[data-act="report-close"]').first().click(); await page.waitForTimeout(150); }
    const k = await kind();
    if (k === 'deploy') { await page.locator('[data-deploy]').first().dispatchEvent('click'); await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(300); continue; }
    if (k === 'movement' || k === 'move_order') {
      await page.waitForSelector('[data-reach]', { timeout: 20000 });
      await page.locator('[data-reach]').nth(i % 3).dispatchEvent('click'); await page.waitForTimeout(300);
      await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(400); continue;
    }
    if (k === 'target' && await page.evaluate(() => !!(S.req && S.req.fo))) {
      const a = await page.evaluate(() => ({ n: S.fo.candidates.length, unit: S.req.unit, seq: S.seq }));
      ok(a.n >= 2, 'fire step: two units to choose from (' + a.n + ')');
      const other = await page.evaluate(() => S.fo.candidates.find((c) => c !== S.req.unit));
      await page.evaluate((u) => foSelect(u), other); await page.waitForTimeout(300);
      const s2 = await page.evaluate(() => ({ unit: S.req.unit, seq: S.seq, fo: !!S.req.fo }));
      ok(s2.unit === other && s2.unit !== a.unit && s2.seq === a.seq && s2.fo, 'selecting the other unit changes the screen and sends nothing: ' + JSON.stringify(s2));
      // a tap on the unit on the MAP selects it too, as the chip does (the owner, 2026-12-20: "It was unit B's turn to shoot. I selected unit C instead. The weapons grid
      // did not update": the map tap had no fire-order branch), and the weapons grid is that unit's
      await page.evaluate((u) => unitTap(u), a.unit); await page.waitForTimeout(300);
      const s3 = await page.evaluate(() => ({ unit: S.req.unit, grid: (S.wlist[S.req.unit] || []).length, seq: S.seq }));
      ok(s3.unit === a.unit && s3.seq === a.seq, 'a tap on a unit on the map selects it for the fire step, as its chip does: ' + JSON.stringify(s3));
      // plan: a weapon with a shot on either unit; Commit by long press = the unit is declared
      let planned = false;
      for (const u of [other, a.unit]) {
        await page.evaluate((x) => foSelect(x), u);
        await page.waitForFunction(() => S.fire && S.fire.pvt.size > 0, null, { timeout: 20000 }).catch(() => {});
        await page.waitForTimeout(400);
        planned = await page.evaluate(() => { const w = S.decl && S.decl.rows.find((x) => x.in_range && x.tn != null); if (w) { S.decl.sel.add(w.id); syncAssign(); } return !!w; });
        if (planned) break;
      }
      if (!planned) { await page.evaluate(() => send({ target: null })); await page.waitForTimeout(300); continue; }
      await page.waitForTimeout(400);
      const before = await page.evaluate(() => S.seq);
      await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(800);
      await page.waitForFunction((s) => S.seq > s && !!S.req, before, { timeout: 20000 }).catch(() => {});   // the next question has arrived (a slow machine sits between questions longer)
      // the next question (or the same phase) carries what has been declared: arrows are on the board
      const st = await page.evaluate(() => ({ decl: (S.req && S.req.declared) || [], mine: document.querySelectorAll('#map [data-mine]').length }));
      ok(st.decl.length >= 1 && st.mine >= 1, 'declared fire fills the board with arrows: ' + JSON.stringify(st));
      ok(await page.evaluate(() => (S.req.declared || []).every((d) => d.w.every((w) => w.name && 'tn' in w && !('roll' in w) && !('hit' in w)))), 'the engine list holds weapons and target numbers, no rolls');
      // the declared arrow's box holds the number of weapons alone, and its line is wider than the plan's (the owner, 2026-12-16)
      const ab = await page.evaluate(() => { const b = document.querySelector('#map [data-mine-box]'), l = document.querySelector('#map [data-mine-line]'); return { txt: b ? b.parentNode.querySelector('text').textContent : null, w: l ? +l.getAttribute('stroke-width') : 0 }; });
      ok(/^\d+$/.test(ab.txt || '') && ab.w > 3, "a declared arrow's box shows the number of weapons alone, on a wide line: " + JSON.stringify(ab));
      await page.locator('#map [data-mine]').first().dispatchEvent('pointerdown', { bubbles: true, button: 0 }).catch(() => {});
      const mine = page.locator('#map [data-mine]').first();
      await mine.waitFor({ state: 'visible', timeout: 10000 }).catch(() => {});
      await mine.scrollIntoViewIfNeeded().catch(() => {});
      const box = await mine.boundingBox();
      if (!box) { ok(false, 'the planned shot arrow is on screen (' + await page.locator('#map [data-mine]').count() + ' arrows)'); done = true; continue; }
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2); await page.mouse.down(); await page.waitForTimeout(900); await page.mouse.up(); await page.waitForTimeout(400);
      const insp = await page.evaluate(() => (document.querySelector('#insp') || document.body).innerText);
      ok(/(Autocannon|Laser|MML|SRM|LRM|PPC|Gauss)[^\n]*\t\d+/.test(insp), 'a long press on an arrow lists the weapons and their target numbers');   // any number: the play path (and so the range) differs between builds
      ok(!/\broll(ed)?\b|damage|hit location/i.test(insp.slice(0, 600)), 'it shows no rolls and no results');
      await page.screenshot({ path: process.env.SHOT_DIR ? process.env.SHOT_DIR + '/fo1.png' : '/dev/null' }).catch(() => {});
      done = true; continue;
    }
    if (k === 'target' || k === 'tag') { await page.evaluate(() => send({ target: null })); await page.waitForTimeout(300); continue; }
    if (k === 'declaration') { await page.evaluate(() => send({ weapons: [] })); await page.waitForTimeout(300); continue; }
    if (k === 'physical') { await page.evaluate(() => send({ attacks: [] })); await page.waitForTimeout(300); continue; }
    if (k === 'end_phase') { await page.evaluate(() => send({})); await page.waitForTimeout(300); continue; }
    await page.waitForTimeout(300);
  }
  ok(done, 'reached a fire step with a plannable shot');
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
        d = tempfile.mkdtemp(); js = os.path.join(d, "fo.js"); open(js, "w").write(NODE)
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        try:
          p = subprocess.run(["node", js, str(port), str(r["game"]), json.dumps(r["colours"])], capture_output=True, text=True, env=env, timeout=280)
        except subprocess.TimeoutExpired as e:
          print((e.stdout or b'').decode()[-1500:]); return 1
        print(p.stdout.strip()); print(p.stderr.strip()[-600:])
        return 0 if p.returncode == 0 and "FAIL" not in p.stdout else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
