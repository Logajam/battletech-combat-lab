"""
tests/check_web_stand.py - STANDING UP, THE PROPPING ARM AND A PUSH ON THE PLAY PAGE (the owner, 2026-12-22; Core pp.44, 51, 67, 83).

    python tests/check_web_stand.py

A person's Griffin goes prone in turn 1, on the real play page, once in a phone-sized window (touch) and once in a desktop one:
  1. the fire phase of a prone 'Mech: a "Prop" button of thumb size over Strike names the arm it props on; a tap props on the other arm, and the weapons
     that can fire change with it (the PPC sits in one arm); the Weapons tab has the same choice;
  2. the next turn's stand: the Stand up button goes walk, run, stay prone; the lit hexes are the walk's and the run's, or only the run's once a run is
     declared; a hex beyond the walking range makes it a run by itself; Undo takes a declared run back first;
  3. the answer sent carries the mode, the log says so, and a failed roll asks again with that mode only;
  4. a push: a box at each arm, one tap lights both, the numbers page says where the target goes instead of a damage number, and the answer is the push.
Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
"""
import json, os, shutil, socket, subprocess, sys, tempfile, urllib.request

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")

SETUP = {"teams": [
    {"name": "Red", "colour": "#4b8fd8", "bot": "human", "units": [{"unit": "Griffin GRF-1N.mtf", "gunnery": 4, "piloting": 7}]},
    {"name": "Blue", "colour": "#d86a4b", "bot": "gladiator", "units": [{"unit": "Hunchback HBK-4G.mtf", "gunnery": 4, "piloting": 5}]}],
    "board": "16x17_Grassland_1.board", "battles": 1, "max_turns": 100}

NODE = r"""
const { chromium } = require('playwright');
const PORT = +process.argv[2], GAME = process.argv[3], COLOURS = process.argv[4], PHONE = process.argv[5] === 'phone';
const out = []; const ok = (c, m) => { out.push((c ? 'PASS ' : 'FAIL ') + (PHONE ? 'phone: ' : 'desktop: ') + m); };
(async () => {
  const b = await chromium.launch();
  const ctx = await b.newContext(PHONE ? { viewport: { width: 390, height: 780 }, hasTouch: true, isMobile: true } : { viewport: { width: 1366, height: 800 } });
  const page = await ctx.newPage(), errs = []; page.on('pageerror', (e) => errs.push(String(e)));
  await page.goto(`http://127.0.0.1:${PORT}/play.html?game=${GAME}&colours=${encodeURIComponent(COLOURS)}`);
  // what is under a control's middle: the control itself (nothing covers it), inside the window, big enough for a thumb, its text not cut off
  const usable = (sel) => page.evaluate((s) => { const e = document.querySelector(s); if (!e) return { why: 'missing' }; const r = e.getBoundingClientRect(), t = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
    return { w: Math.round(r.width), h: Math.round(r.height), inside: r.x >= 0 && r.y >= 0 && r.right <= innerWidth && r.bottom <= innerHeight, top: !!t && (t === e || e.contains(t)), cut: e.scrollWidth > e.clientWidth + 1, text: e.textContent }; }, sel);
  const good = (u) => !u.why && u.h >= 30 && u.w >= 34 && u.inside && u.top && !u.cut;
  const tap = async (sel) => { const q = await page.locator(sel).first().boundingBox(), x = q.x + q.width / 2, y = q.y + q.height / 2; if (PHONE) await page.touchscreen.tap(x, y); else await page.mouse.click(x, y); await page.waitForTimeout(700); };
  const hold = async () => { const q = await page.locator('.commit').first().boundingBox(); await page.mouse.move(q.x + q.width / 2, q.y + q.height / 2); await page.mouse.down(); await page.waitForTimeout(900); await page.mouse.up(); await page.waitForTimeout(400); if (await page.locator('#ask [data-act="cfm"][data-v="1"]').count()) await page.locator('#ask [data-act="cfm"][data-v="1"]').first().click(); };
  const next = async (seq) => { await page.waitForFunction((s) => window.__bm && ((__bm.req && __bm.seq !== s) || __bm.over), seq, { timeout: 60000 }); await page.waitForTimeout(400); if (await page.evaluate(() => document.getElementById('report').style.display === 'block')) await page.locator('[data-act="report-close"]').first().click(); return page.evaluate(() => ({ kind: __bm.req && __bm.req.kind, seq: __bm.seq, over: __bm.over })); };
  const send = (a) => page.evaluate((x) => send(x), a);
  const plan = () => page.evaluate(() => { const idx = Object.values((usesWay() ? S.wrIdx : S.reachIdx || reachIndex(S.mv)) || {}).flat(), n = (m) => new Set(idx.filter((o) => o.mode === m).map((o) => o.hex)).size;
    return { on: S.standOn, btn: document.querySelector('[data-act="standup"]').textContent, lab: document.querySelector('.commit .lab').textContent, sub: document.querySelector('.commit .sub').textContent, mp: document.querySelector('.mpw .big').textContent, walk: n('Walk'), run: n('Run'), dest: S.dest }; });
  const shot = async (n) => { if (process.env.STAND_SHOTS) await page.screenshot({ path: `${process.env.STAND_SHOTS}/${PHONE ? 'phone' : 'desktop'}_${n}.jpg`, type: 'jpeg', quality: 45 }); };
  let seq = -1, prop = false, stands = 0;
  for (let i = 0; i < 60 && stands < 2; i++) {
    const q = await next(seq); if (q.over) break; seq = q.seq;
    if (q.kind === 'deploy') await page.evaluate(() => send({ hex: S.req.hexes[Math.floor(S.req.hexes.length / 2)], facing: 'S' }));
    else if (q.kind === 'move_order' || q.kind === 'fire_order') await page.evaluate(() => send({ unit: S.req.candidates[0] }));
    else if (q.kind === 'movement') await page.evaluate(() => { const o = S.req.options.filter((x) => x.mode === 'Walk' && x.facing === 'S').sort((a, b) => b.hexes - a.hexes)[0]; send(S.req.standup_mp != null || !o ? { stay: true } : { hex: o.hex, facing: o.facing, mode: o.mode, prone: true }); });
    else if (q.kind === 'target') {
      const p = await page.evaluate(() => { const u = unit(S.req.unit); return u.prone ? u.equipment.prop : null; });
      if (p && !prop) {
        prop = true;
        await page.waitForFunction(() => !!document.querySelector('.prop'), null, { timeout: 15000 }).catch(() => {});
        await page.waitForTimeout(600);
        const u = await usable('[data-act="prop"]'); ok(good(u), 'the Prop button can be read and pressed: ' + JSON.stringify(u)); await shot('prop');
        const strike = await page.evaluate(() => { const a = document.querySelector('.strike:not(.prop)'), c = document.querySelector('.strike.prop'); if (!a || !c) return true; const x = a.getBoundingClientRect(), y = c.getBoundingClientRect(); return y.bottom <= x.top; });
        ok(strike, 'and stands clear of Strike');
        const guns = () => page.evaluate(() => { const p = unit(S.req.unit).equipment.prop; return { now: p.now, silent: p.limbs.find((l) => l.loc === p.now).weapons.map((w) => w.name), rows: ((S.decl || {}).rows || []).map((w) => [w.name, w.tn != null]) }; });
        const g0 = await guns(); await tap('[data-act="prop"]'); const g1 = await guns();
        const ppc = (g) => (g.rows.find((r) => /PPC/.test(r[0])) || [])[1];
        ok(g0.now !== g1.now, `a tap props on the other arm: ${g0.now} -> ${g1.now}`);
        ok(g0.silent.length === 0 && g1.silent.some((n) => /PPC/.test(n)), 'left alone it props on the arm with nothing to lose: ' + JSON.stringify([g0.silent, g1.silent]));
        if (g0.rows.length) ok(ppc(g0) === true && ppc(g1) === false, 'the PPC falls silent when its arm holds the \'Mech up: ' + JSON.stringify([g0.rows, g1.rows]));
        else out.push('NOTE no target in view this turn: the weapon rows were not compared');
        await tap('[data-act="more"]'); const tabs = await page.evaluate(() => [...document.querySelectorAll('#insp [data-act="prop"][data-v]')].map((e) => ({ v: e.dataset.v, on: e.classList.contains('on'), h: e.getBoundingClientRect().height }))); await shot('prop_tab');
        ok(tabs.length === 2 && tabs.filter((t) => t.on).length === 1 && tabs.find((t) => t.on).v === g1.now && tabs.every((t) => t.h >= 30), 'the Weapons tab has the same choice: ' + JSON.stringify(tabs));
        await page.evaluate(() => { UI.insp.open = 0; chrome(); });
      }
      await send({ target: null });
    }
    else if (q.kind === 'stand_up') {
      await page.waitForFunction(() => S.mv, null, { timeout: 15000 }); await page.waitForTimeout(500); stands++;
      const r = await page.evaluate(() => ({ again: S.req.again, modes: S.req.modes, run: S.req.run }));
      if (stands === 1) {
        ok(JSON.stringify(r.modes) === '["Walk","Run"]' && r.run === 8, 'a Griffin (5/8) may stand walking or running: ' + JSON.stringify(r));
        const u = await usable('[data-act="standup"]'); ok(good(u), 'the Stand up button can be read and pressed: ' + JSON.stringify(u));
        const p0 = await plan(); await shot('stand0');
        await tap('[data-act="standup"]'); const p1 = await plan(); await shot('stand_walk'); const u1 = await usable('[data-act="standup"]');
        await tap('[data-act="standup"]'); const p2 = await plan(); await shot('stand_run'); const u2 = await usable('[data-act="standup"]');
        await tap('[data-act="standup"]'); const p3 = await plan();
        const mp = await page.evaluate(() => { const q = document.querySelector('.mpw').getBoundingClientRect(), g = document.createRange(); g.selectNodeContents(document.querySelector('.mpw .big')); const r = g.getBoundingClientRect(); return { left: Math.round(r.left - q.left), room: Math.round(q.right - r.right) }; });
        ok(mp.room >= 0 && mp.left >= 0, 'the MP display beside it can be read: ' + JSON.stringify(mp));
        ok(good(u1) && good(u2), 'its labels fit: ' + JSON.stringify([u1, u2]));
        ok(!p0.on && p1.on && p2.on && !p3.on && /walk/.test(p1.btn) && /run/.test(p2.btn), 'it goes stay prone, walk, run, stay prone: ' + JSON.stringify([p0, p1, p2, p3]));
        ok(p1.walk > 0 && p1.run > p1.walk && p2.walk === 0 && p2.run >= p1.run, 'the walk\'s hexes are lit apart from the run\'s until a run is declared');
        ok(/3\/3/.test(p1.mp) && /6\/6/.test(p2.mp), 'the MP left after standing: 3 walking, 6 running');
        // a hex beyond the walk
        const far = await page.evaluate(() => { const by = {}; for (const o of S.mv.options) (by[o.hex] = by[o.hex] || []).push(o); const h = Object.keys(by).filter((k) => by[k].every((o) => o.mode === 'Run')); return h[0]; });
        await page.locator(`[data-reach="${far}"]`).first().dispatchEvent('click'); await page.waitForFunction((h) => S.dest === h, far, { timeout: 10000 }).catch(() => {}); await page.waitForTimeout(400);
        const f = await plan(); ok(f.on && f.lab === 'Stand + Run' && /run/.test(f.btn), 'a hex beyond the walk makes it a run: ' + JSON.stringify(f)); await shot('stand_far');
        await page.locator('[data-act="clear"]').first().click(); await page.waitForTimeout(700);
        // a hex within the walk; declared a run by hand; Undo takes that back first
        const near = await page.evaluate(() => { const o = S.mv.options.filter((x) => x.mode === 'Walk' && x.hexes > 0).sort((a, b) => b.hexes - a.hexes)[0]; return o.hex; });
        const go = async () => { await page.locator(`[data-reach="${near}"]`).first().dispatchEvent('click'); await page.waitForFunction((h) => S.dest === h, near, { timeout: 10000 }).catch(() => {}); await page.waitForTimeout(400); };
        await go(); const n1 = await plan(); await tap('[data-act="standup"]'); const n2 = await plan();
        ok(n1.lab === 'Stand + Walk' && n2.lab === 'Stand + Run' && n2.dest === near, 'a hex within the walk is a walk, and a run once declared: ' + JSON.stringify([n1, n2]));
        await page.locator('[data-act="clear"]').first().click(); await page.waitForTimeout(700); await go();
        const n3 = await plan(); ok(n3.lab === 'Stand + Walk', 'Clear takes the declared run back too: ' + JSON.stringify(n3)); await shot('stand_near');
        await hold(); await page.waitForTimeout(1200);
        const log = await page.evaluate(() => S.log.join('\n')); ok(/stands up walking \(5 MP\)/.test(log), 'the engine stands it up walking');
      } else {
        ok(r.again && JSON.stringify(r.modes) === '["Walk"]' && r.run === 3, 'after a failed try only the walk is left, with 3 MP: ' + JSON.stringify(r)); await shot('stand_again');
        await tap('[data-act="standup"]'); const a = await plan(); await tap('[data-act="standup"]'); const c = await plan();
        ok(/walk/.test(a.btn) && a.run === 0 && !c.on, 'the button only turns the stand on and off: ' + JSON.stringify([a, c]));
      }
      if (stands === 1) { const q2 = await next(seq); if (q2.kind !== 'stand_up') { out.push('NOTE it stood at the first try'); break; } seq = -1; }
    }
    else if (q.kind === 'boost' || q.kind === 'jump_boost') await send({ use: false });
    else if (q.kind === 'tag' || q.kind === 'spot') await send({ target: null });
    else if (q.kind === 'physical') await send({ kind: null });
    else await send({});
  }
  ok(prop, 'the prone \'Mech was asked for its fire'); ok(stands > 0, 'and for its stand');
  await page.waitForTimeout(1500);   // the last real question's own look-ups are answered
  // 4. a push, on a made-up question: the engine's own list is tested in core_cert.rs
  await page.evaluate(() => { const me = S.units.find((u) => u.team === S.myTeam), foe = S.units.find((u) => u.team !== S.myTeam);
    const arm = ['Left Arm', 'Right Arm']; window.__sent = null; window.send = (a) => { window.__sent = a; };
    S.seq = 1e6; me.prone = false; take({ units: S.units, log: [], kind: 'physical', name: me.name, unit: me.id, target: foe.id, target_name: foe.name, base_tn: 5, kinds: [], attacks: [...arm.map((l) => ({ kind: 'punch', name: `punch (${l})`, limb: [l], target: foe.id, tn: 5, damage: 6, heat: 0, effect: null })), { kind: 'push', name: 'push', limb: arm, target: foe.id, tn: 4, damage: 0, heat: 0, effect: 'to 0503' }], blocked: [] }); });
  await page.waitForTimeout(900); await shot('push');
  const pushes = await page.evaluate(() => [...document.querySelectorAll('[data-act="pb"][data-key^="push|"]')].map((e) => { const r = e.getBoundingClientRect(), t = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2); return { w: Math.round(r.width), h: Math.round(r.height), top: !!t && (t === e || e.contains(t)), text: e.textContent }; }));
  ok(pushes.length === 2 && pushes.every((p) => p.top && /Push/.test(p.text) && p.h >= 18), 'a Push box at each arm, nothing over it: ' + JSON.stringify(pushes));
  await tap('[data-act="pb"][data-key^="push|"]');
  const lit = await page.evaluate(() => ({ on: document.querySelectorAll('[data-act="pb"][data-key^="push|"].on').length, lab: document.querySelector('.commit .lab').textContent, table: physTnHtml() }));
  ok(lit.on === 2 && /Attack/.test(lit.lab), 'one tap lights the push at both arms'); ok(/to 0503/.test(lit.table) && !/<td class="n">0<\/td>/.test(lit.table), 'the numbers page says where the target goes');
  await shot('push_on'); await hold(); await page.waitForTimeout(300);
  const sent = await page.evaluate(() => window.__sent); ok(sent && sent.attacks && sent.attacks.length === 1 && sent.attacks[0].kind === 'push', 'Commit sends the push: ' + JSON.stringify(sent));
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
        js = os.path.join(tempfile.mkdtemp(), "stand.js"); open(js, "w").write(NODE)
        good = True
        for screen, seed in (("phone", 11), ("desktop", 12)):
            text, passed = play(port, js, screen, seed)
            print(text); good = good and passed
        return 0 if good else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
