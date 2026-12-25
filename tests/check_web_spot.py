"""
tests/check_web_spot.py - THE SPOTTING ACTION ON THE PLAY PAGE (the owner, 2026-12-03: "Spotting is a special action. Its the player's job to
assign spotters before the Indirect fire units are assigned targets"; Core pp.62, 70).

    python tests/check_web_spot.py

The person plays two Viking VKG-3As (Arrow IV launchers: each can fire indirectly, so each can spot for the other) on a hilly board, in a phone-sized window.
There is no spotting question: while a unit is asked for its target, the page finds a target that unit could spot for
a friend without a line of sight (the engine's `spotters` query) and checks the action bar's order (widget, Spot, Commit centred and
biggest, more, Undo over Clear). One tap on Spot makes the unit firing now spot the target; with weapons assigned, the hazard warning gives
their new to-hit numbers; the spotted hex gets a hazard-bar outline; a second tap unspots. SHOT_DIR=dir saves screenshots.
Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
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
  let found = null, sawSpotQ = false, foSeen = 0;
  for (let i = 0; i < 160 && !found; i++) {
    await page.waitForFunction(() => window.__bm && (window.__bm.req || window.__bm.over), null, { timeout: 60000 });
    if (await page.evaluate(() => !!window.__bm.over)) break;
    const k = await kind();
    foSeen = Math.max(foSeen, await page.evaluate(() => (S.fo && S.fo.candidates.length) || 0));
    if (k === 'spot') sawSpotQ = true;
    if (k === 'deploy') { await page.locator('[data-deploy]').first().dispatchEvent('click'); await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(300); continue; }
    if (k === 'movement' || k === 'move_order') {
      await page.waitForSelector('[data-reach]', { timeout: 20000 });
      await page.locator('[data-reach]').nth(i % 3).dispatchEvent('click'); await page.waitForTimeout(300);
      await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(400); continue;
    }
    if (k === 'target') {
      await page.waitForFunction(() => S.fire && S.fire.pvt.size > 0, null, { timeout: 20000 }).catch(() => {});
      // a target one of the person's units could spot for a friend: the enemies first (the preview counts their spotters), then every hex
      // (best: one the unit asked now could spot itself, so the warning about its own to-hit numbers can be checked too)
      found = await page.evaluate(async () => {
        let first = null; const me = S.fire.unit, mine = (c) => c.find((x) => x.unit === me && !x.acted);
        for (const e of S.req.enemies) { const r = await query({ q: 'spotters', target: e.id }); if (r.spotters && r.spotters.length) { const f = { t: e.id, c: r.spotters, n: spotCount(e.id) }; if (mine(r.spotters)) return f; first = first || f; } }
        for (const l of Object.keys(S.board.hexes)) { const r = await query({ q: 'spotters', target: 'hex:' + l }); if (r.spotters && r.spotters.length) { const f = { t: 'hex:' + l, c: r.spotters, n: null }; if (mine(r.spotters)) return f; first = first || f; } }
        return null;
      });
      if (!found) { await page.evaluate(() => send({ target: null })); await page.waitForTimeout(300); }
      continue;
    }
    if (k === 'tag') { await page.evaluate(() => send({ target: null })); await page.waitForTimeout(300); continue; }
    if (k === 'declaration') { await page.evaluate(() => send({ weapons: [] })); await page.waitForTimeout(300); continue; }
    if (k === 'physical') { await page.evaluate(() => send({ attacks: [] })); await page.waitForTimeout(300); continue; }
    if (k === 'end_phase') { await page.evaluate(() => send({})); await page.waitForTimeout(300); continue; }
    await page.waitForTimeout(300);
  }
  ok(foSeen >= 2, 'P21 (b): a person with several units picks who declares fire next from the target screen itself (candidates seen: ' + foSeen + ')');
  ok(!sawSpotQ, 'no spotting question: spotting is an action of the target step');
  ok(!!found, 'a target that the unit firing now could spot for a friend: ' + JSON.stringify(found && { t: found.t, c: found.c.map((c) => c.name + ' for ' + c.users.join('/')) }));
  if (found) {
        // THE ACTION BAR (the owner, 2026-12-03): widget, option 1, Commit in the centre and the biggest, option 2, Undo over Clear
    await page.evaluate((t) => setTcur(t), found.t); await page.waitForTimeout(700);
    const bar = await page.evaluate(() => { const r = (q) => { const e = document.querySelector('#afloat ' + q); return e ? e.getBoundingClientRect() : null; };
      const af = document.getElementById('afloat').getBoundingClientRect(), w = r('.mpw'), o1 = r('[data-act="spot"]'), c = r('.commit'), o2 = r('[data-act="more"]'), u = r('[data-act="undo"]'), x = r('[data-act="clear"]');
      return { order: !!(w && o1 && c && o2 && u && x) && w.right <= o1.left && o1.right <= c.left && c.right <= o2.left && o2.right <= u.left + 1, stack: !!(u && x) && Math.abs(u.left - x.left) < 2 && u.bottom <= x.top + 1,
        centre: c ? Math.abs((c.left + c.right) / 2 - (af.left + af.right) / 2) : 99, big: !!(c && o1 && o2 && w) && c.height > o2.height && c.height >= w.height && c.height > o1.height }; });
    ok(bar.order && bar.stack, 'the action bar: widget, Spot, Commit, more, Undo over Clear: ' + JSON.stringify(bar));
    ok(bar.centre < 3 && bar.big, 'Commit sits in the centre and is the biggest button: ' + JSON.stringify(bar));
    await page.screenshot({ path: process.env.SHOT_DIR ? process.env.SHOT_DIR + '/spot1_bar.png' : '/dev/null' }).catch(() => {});
    // weapons assigned first, then Spot: the warning with the new numbers
    await page.evaluate(() => { const w = S.decl && S.decl.rows.find((x) => x.in_range && x.tn != null); if (w) { S.decl.sel.add(w.id); syncAssign(); } });
    await page.waitForTimeout(500);
    const me = await page.evaluate(() => S.fire.unit);
    await page.locator('#afloat [data-act="spot"]').first().click();
    await page.waitForFunction((u) => (S.spots || []).some((p) => p.spotter === u), me, { timeout: 10000 }).catch(() => {});
    const spots = await page.evaluate(() => S.spots);
    ok(spots.some((p) => p.spotter === me && p.target === found.t), 'one tap: the unit firing now spots the target in view: ' + JSON.stringify(spots));
    await page.waitForTimeout(500);
    const warned = await page.evaluate(() => (document.querySelector('#ask') || {}).textContent || '');
    if (await page.evaluate(() => S.fire.assign.size > 0)) ok(/spots/.test(warned) && /\+1/.test(warned) && /→/.test(warned), 'weapons were assigned: a hazard warning with their new to-hit numbers: ' + warned.slice(0, 160));
    await page.screenshot({ path: process.env.SHOT_DIR ? process.env.SHOT_DIR + '/spot2_warning.png' : '/dev/null' }).catch(() => {});
    await page.evaluate(() => ask('')); await page.waitForTimeout(300);
    ok(await page.evaluate(() => [...document.querySelectorAll('#map polygon')].some((p) => p.getAttribute('stroke') === '#ffd400' && p.getAttribute('stroke-dasharray'))), 'the spotted hex has a hazard-bar outline');
    ok(await page.evaluate(() => !!document.querySelector('#afloat [data-act="spot"].on')), 'the button shows the spot is on (yellow)');
    await page.screenshot({ path: process.env.SHOT_DIR ? process.env.SHOT_DIR + '/spot3_outline.png' : '/dev/null' }).catch(() => {});
    await page.locator('#afloat [data-act="spot"]').first().click();
    await page.waitForFunction((u) => !(S.spots || []).some((p) => p.spotter === u), me, { timeout: 10000 }).catch(() => {});
    ok(await page.evaluate((u) => !(S.spots || []).some((p) => p.spotter === u), me), 'a second tap: unspotted');
  }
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
        d = tempfile.mkdtemp(); js = os.path.join(d, "spot.js"); open(js, "w").write(NODE)
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        try:
            p = subprocess.run(["node", js, str(port), str(r["game"]), json.dumps(r["colours"])], capture_output=True, text=True, env=env, timeout=240)
        except subprocess.TimeoutExpired as e:
            print((e.stdout or b'').decode()[-30000:]); return 1
        print(p.stdout.strip()); print(p.stderr.strip()[-600:])
        return 0 if p.returncode == 0 and "FAIL" not in p.stdout else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
