"""
tests/check_web_declplay.py - EACH ATTACK PLAYS AS IT IS DECLARED, IN A GAME AGAINST A BOT (the owner, 2026-12-16: "I declare, it plays the
animation. The enemy declares, it plays the animation for that attack. The purpose of the animation is to keep the player aware of what is
happening.").

    python tests/check_web_declplay.py

A person (two units) plays a bot (two units) on an open board, with playback on. In the weapon attack phase the declarations alternate between
the sides; the page notes, in order, each question it is asked and each declaration it plays (play_playback.js `pbDecl`, a held fire included).
The check: between two of the person's declarations in one phase the page has already played the bot's declaration made between them, and the
person's own declaration is played before the next question is shown, not all at once when the phase's declarations are complete.
check_web_watch.py covers a battle of two bots. Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
"""
import json, os, shutil, socket, subprocess, sys, tempfile, urllib.request

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")
SETUP = {"teams": [
    {"name": "Red", "colour": "#4b8fd8", "bot": "human", "units": [{"unit": "Hunchback HBK-4G.mtf", "gunnery": 4, "piloting": 5}, {"unit": "Griffin GRF-1N.mtf", "gunnery": 4, "piloting": 5}]},
    {"name": "Blue", "colour": "#d86a4b", "bot": "gladiator", "units": [{"unit": "Awesome AWS-8Q.mtf", "gunnery": 4, "piloting": 5}, {"unit": "Jenner JR7-D.mtf", "gunnery": 4, "piloting": 5}]}],
    "board": "16x17_Grassland_1.board", "battles": 1, "seed": 7, "max_turns": 3}

NODE = r"""
const { chromium } = require('playwright');
const PORT = +process.argv[2], GAME = process.argv[3], COLOURS = process.argv[4];
const out = []; const ok = (c, m) => { out.push((c ? 'PASS ' : 'FAIL ') + m); };
(async () => {
  const b = await chromium.launch(); const page = await (await b.newContext({ viewport: { width: 1100, height: 750 } })).newPage();
  const errs = []; page.on('pageerror', (e) => errs.push(String(e)));
  await page.goto(`http://127.0.0.1:${PORT}/play.html?view=top&none=1`);
  await page.evaluate(() => { localStorage.setItem('bm_playback', '1'); localStorage.setItem('bm_pbspeed', '4'); localStorage.setItem('bm_view', 'top'); });
  await page.goto(`http://127.0.0.1:${PORT}/play.html?game=${GAME}&view=top&colours=${encodeURIComponent(COLOURS)}`);
  await page.waitForFunction(() => typeof take === 'function' && typeof pbDecl === 'function', null, { timeout: 60000 });
  // the order of what the page does: each question taken, each declaration played (its unit and its side)
  await page.evaluate(() => {
    const T = (window.__tl = []);
    const t0 = window.take; window.take = function (r) { T.push({ q: r.kind, unit: r.unit, fo: r.kind === 'fire_order' }); return t0.apply(this, arguments); };
    const d0 = window.pbDecl; window.pbDecl = function (it) { const st = it.step || {}, u = (S.units || []).find((x) => x.name === st.unit); T.push({ decl: st.unit, of: st.of, mine: !!u && u.team === S.myTeam, turn: st.turn }); return d0.apply(this, arguments); };
  });
  // a long press on the visible Commit (the button is drawn again when the page redraws, so its box is read again until it is there)
  const hold = async () => {
    let bb = null;
    for (let t = 0; t < 50 && !bb; t++) { const c = page.locator('[data-act="commit"]:not([disabled]):visible').first(); bb = (await c.count()) ? await c.boundingBox().catch(() => null) : null; if (!bb) await page.waitForTimeout(200); }
    if (!bb) throw new Error('no Commit to press: ' + JSON.stringify(await page.evaluate(() => ({ kind: S.req && S.req.kind, seq: S.seq, commits: document.querySelectorAll('[data-act="commit"]').length }))));
    await page.mouse.move(bb.x + bb.width / 2, bb.y + bb.height / 2); await page.mouse.down(); await page.waitForTimeout(900); await page.mouse.up();
    // a move that needs a piloting roll (or a boost), or fire that ends the turn hot, asks once more before it goes: say yes
    await page.waitForTimeout(400);
    const yes = page.locator('[data-act="cfm"][data-v="1"]:visible, [data-act="heat-cfm"][data-v="1"]:visible').first();
    if (await yes.count()) { await yes.click(); await page.waitForTimeout(300); }
  };
  // the question last answered: the loop waits for a NEW one (a held Commit can leave the answered question in place while the person's own action
  // plays, and the next question may come only after the bot has thought and its moves have played; the first CI run stopped on such a stale question)
  let last = -1;
  // a run that has not ended by 360 s (a passing one takes about 30) stops here and prints what the page held, before the 420 s limit kills it unseen
  const T0 = Date.now(), seen = [];
  // and if the page itself stops answering (a script that never returns), this still says where it was
  setTimeout(() => { console.log('STUCK (the page did not answer) after 380 s; questions seen: ' + seen.slice(-30).join(' ') + '\npage errors: ' + errs.join(' | ').slice(0, 800)); process.exit(1); }, 380000).unref();
  const stuck = async (why) => {
    const st = await page.evaluate(() => { const S = window.__bm || {}; return { kind: S.req && S.req.kind, unit: S.req && S.req.unit, seq: S.seq, over: !!S.over, phase: S.phaseText,
      pb: typeof PB !== 'undefined' ? { on: PB.on, busy: PB.busy, paused: PB.paused, skip: PB.skip, queue: PB.queue && PB.queue.length } : null,
      commit: document.querySelectorAll('[data-act="commit"]:not([disabled])').length, report: document.getElementById('report').style.display, timeline: (window.__tl || []).slice(-10) }; }).catch((e) => String(e));
    console.log('STUCK (' + why + ') after ' + Math.round((Date.now() - T0) / 1000) + ' s; questions seen: ' + seen.slice(-30).join(' ') + '\n' + JSON.stringify(st).slice(0, 2500) + '\npage errors: ' + errs.join(' | ').slice(0, 800));
    process.exit(1);
  };
  for (let i = 0; i < 300; i++) {
    if (Date.now() - T0 > 360000) await stuck('time');
    await page.waitForFunction((l) => window.__bm && (window.__bm.over || (window.__bm.req && window.__bm.seq !== l)), last, { timeout: 90000 }).catch(() => {});
    await page.waitForFunction(() => window.__bm && (window.__bm.req || window.__bm.over), null, { timeout: 90000 }).catch(() => stuck('no question for 90 s'));
    last = await page.evaluate(() => window.__bm.seq);
    if (await page.evaluate(() => !!window.__bm.over)) break;
    if (await page.evaluate(() => document.getElementById('report').style.display === 'block')) { await page.locator('[data-act="report-close"]').first().click(); await page.waitForTimeout(150); }
    const k = await page.evaluate(() => window.__bm.req && window.__bm.req.kind); seen.push(k + '@' + Math.round((Date.now() - T0) / 1000));
    if (k === 'deploy') { await page.locator('[data-deploy]').first().dispatchEvent('click'); await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(300); continue; }
    if (k === 'movement' || k === 'move_order') {
      // the lit hexes, or the unit's move view without any (a unit that cannot move this turn: its reach query answers an error and Commit keeps it
      // where it is; the third CI run met one in turn 3)
      const ready = () => page.waitForFunction(() => { const S = window.__bm; if (document.querySelector('[data-reach]')) return true; if (S.req && S.req.kind === 'movement') return !!S.mv; const v = S.views && S.views[S.sel]; return !!v && v.seq === S.seq; }, null, { timeout: 45000 });
      try { await ready(); }
      catch (e) {
        // what the page held when no hex to move to showed
        const why = await page.evaluate(() => { const svg = document.querySelector('#map svg, svg'); const box = (x) => { if (!x) return null; const r = x.getBoundingClientRect(); return [Math.round(r.width), Math.round(r.height)]; };
          return { kind: S.req && S.req.kind, unit: S.req && S.req.unit, sel: S.sel, view: S.views && S.views[S.sel] ? { seq: S.views[S.sel].seq, error: S.views[S.sel].error } : null, seq: S.seq, mv: !!S.mv, reach: document.querySelectorAll('[data-reach]').length,
            d3: MV.is3d(), svg: box(svg), report: document.getElementById('report').style.display, pb: { on: PB.on, skip: PB.skip, busy: PB.busy }, timeline: (window.__tl || []).slice(-8) }; });
        throw new Error('no hex to move to: ' + JSON.stringify(why));
      }
      // in the move order, a unit with no hexes lit hands the turn to another that has some
      if (!(await page.locator('[data-reach]').count()) && k === 'move_order') {
        const others = await page.evaluate(() => (S.req.candidates || []).filter((c) => c !== S.sel));
        for (const o of others) { await page.evaluate((x) => selectMover(x), o); await ready().catch(() => {}); if (await page.locator('[data-reach]').count()) break; }
      }
      if (await page.locator('[data-reach]').count()) { await page.locator('[data-reach]').nth(i % 3).dispatchEvent('click'); await page.waitForTimeout(300); }
      else { await page.evaluate(() => commitNow()); await page.waitForTimeout(400); continue; }   // nothing lit: Commit's own answer (stay, or the unit chosen)
      await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(400); continue;
    }
    // the person's attack: the first weapon in range at the target shown, or hold fire
    if (k === 'target' || k === 'fire_order') {
      const planned = await page.evaluate(() => { const w = S.decl && S.decl.rows && S.decl.rows.find((x) => x.in_range && x.tn != null); if (w) { S.decl.sel.add(w.id); syncAssign(); } return !!w; });
      if (planned && await page.locator('[data-act="commit"]:not([disabled])').count()) { await hold(); await page.waitForTimeout(300); continue; }
      await page.evaluate(() => send({ target: null })); await page.waitForTimeout(300); continue;
    }
    // a fallen unit's turn opens with the stand-up question: stand (the loop did not answer it, so a run where a unit fell waited 90 s at a time until the limit)
    if (k === 'stand_up') { await page.evaluate(() => send({ stand: true })); await page.waitForTimeout(300); continue; }
    if (k === 'tag') { await page.evaluate(() => send({ target: null })); await page.waitForTimeout(300); continue; }
    if (k === 'declaration') { await page.evaluate(() => send({ weapons: [] })); await page.waitForTimeout(300); continue; }
    if (k === 'physical') { await page.evaluate(() => send({ attacks: [] })); await page.waitForTimeout(300); continue; }
    if (k === 'end_phase') { await page.evaluate(() => send({})); await page.waitForTimeout(300); continue; }
    await page.waitForTimeout(300);
  }
  const tl = await page.evaluate(() => window.__tl);
  // a run of the person's weapon attack questions with nothing else asked between them: one phase's declarations
  const runs = []; let cur = null;
  for (const e of tl) {
    if (e.q) { if (e.q === 'target' || e.q === 'fire_order') { if (!cur) runs.push((cur = [])); cur.push(e); } else cur = null; }
    else if (cur && e.of === 'fire') cur.push(e);
  }
  let between = 0, ownBefore = 0, two = 0;
  for (const r of runs) {
    const qs = r.map((e, i) => (e.q ? i : -1)).filter((i) => i >= 0);
    if (qs.length < 2) continue;
    two++;
    for (let j = 0; j + 1 < qs.length; j++) {
      const mid = r.slice(qs[j] + 1, qs[j + 1]);
      if (mid.some((e) => e.decl && !e.mine)) between++;
      if (mid.some((e) => e.decl && e.mine)) ownBefore++;
    }
  }
  ok(two >= 1, 'the person declared two attacks in one weapon attack phase (' + two + ' phases)');
  ok(between >= 1, "the bot's declaration plays between two of the person's declarations (" + between + ' times)');
  ok(ownBefore >= 1, "the person's own declaration plays before their next question (" + ownBefore + ' times)');
  ok(tl.some((e) => e.decl), 'declarations were played (' + tl.filter((e) => e.decl).length + ')');
  ok(errs.length === 0, 'no page error ' + errs.join(' '));
  if (out.some((l) => l.startsWith('FAIL'))) console.log(JSON.stringify(tl.filter((e) => e.decl || e.q === 'target' || e.q === 'fire_order')).slice(0, 3000));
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
        d = tempfile.mkdtemp(); js = os.path.join(d, "dp.js"); open(js, "w").write(NODE)
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        try:
            p = subprocess.run(["node", js, str(port), str(r["game"]), json.dumps(r["colours"])], capture_output=True, text=True, env=env, timeout=420)
        except subprocess.TimeoutExpired as e:
            print((e.stdout or b"").decode()[-1500:]); return 1
        print(p.stdout.strip()); print(p.stderr.strip()[-600:])
        return 0 if p.returncode == 0 and "FAIL" not in p.stdout else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
