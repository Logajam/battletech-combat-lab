"""
tests/check_web_flyers.py - UNITS IN THE AIR CAN BE SEEN (the owner, 2026-12-23: "A vtol's stand needs a what level the vtol is at marker (right under
the vtol)", "Or below the placard in 2D mode", "Mouse control for moving the camera vertically?", "The bot decided to fly it's vtols higher then i can see").

    python tests/check_web_flyers.py

A person with a VTOL and a 'Mech against a bot with two VTOLs, over the tallest city map (they fly at level 32), on the real play page, in a phone window and a desktop one:
  1. every VTOL carries its level, on the map's own scale (hex + height over it): in 3D right under its base, big enough to read, in the flat map under its placard;
  2. it flies level while a move is played back: the marker keeps its number over every hex it passes;
  3. a tap on a VTOL brings the VTOL into the clear part of the picture, not only the hex far below it;
  4. desktop: left and right button held together move the camera straight up and down; it turns, tilts and pans nothing, opens no inspector and no menu, and letting go
     of one button first ends in no pan and no turn; the other gestures still do what they did.
BLD_SHOTS=dir (the public check run sets it) saves pictures of the page as fly_<size>_<what>.jpg.
Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
"""
import json, os, shutil, socket, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from check_web_buildings import ENGINE, LAB, REPO, play  # noqa: E402

VTOL = "units/vehicles/Rec Guides ilClan/Vol 28/Warrior Attack Helicopter H-7F.blk"
SETUP = {"teams": [
    {"name": "Red", "colour": "#4b8fd8", "bot": "human", "units": [{"unit": VTOL, "gunnery": 4, "piloting": 5}, {"unit": "Griffin GRF-1N.mtf", "gunnery": 4, "piloting": 5}]},
    {"name": "Blue", "colour": "#d86a4b", "bot": "gladiator", "units": [{"unit": VTOL, "gunnery": 4, "piloting": 5}, {"unit": VTOL, "gunnery": 4, "piloting": 5}]}],
    "board": "maps/buildingsnobasement/cityskyscraper.board", "battles": 1, "max_turns": 12, "options": {"VEHICLES": True}}

NODE = r"""
const { chromium } = require('playwright');
const PORT = +process.argv[2], GAME = process.argv[3], COLOURS = process.argv[4], PHONE = process.argv[5] === 'phone';
const out = []; const ok = (c, m) => { out.push((c ? 'PASS ' : 'FAIL ') + (PHONE ? 'phone: ' : 'desktop: ') + m); };
(async () => {
  const b = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--enable-webgl', '--ignore-gpu-blocklist'] });
  const ctx = await b.newContext(PHONE ? { viewport: { width: 390, height: 780 }, hasTouch: true, isMobile: true } : { viewport: { width: 1366, height: 800 } });
  await ctx.addInitScript(() => { try { localStorage.setItem('bm_playback', '1'); localStorage.setItem('bm_pbspeed', '4'); } catch (e) { /* no storage */ } });
  const page = await ctx.newPage(), errs = []; page.on('pageerror', (e) => errs.push(String(e)));
  await page.goto(`http://127.0.0.1:${PORT}/play.html?view=3d&game=${GAME}&colours=${encodeURIComponent(COLOURS)}`);
  const shot = async (n) => { if (process.env.BLD_SHOTS) await page.screenshot({ path: `${process.env.BLD_SHOTS}/fly_${PHONE ? 'phone' : 'desktop'}_${n}.jpg`, type: 'jpeg', quality: 82 }).catch(() => {}); };
  const next = async (seq) => { await page.waitForFunction((s) => window.__bm && ((__bm.req && __bm.seq !== s) || __bm.over) && !(typeof PB !== 'undefined' && PB.busy), seq, { timeout: 90000 }); await page.waitForTimeout(300); if (await page.evaluate(() => document.getElementById('report').style.display === 'block')) await page.locator('[data-act="report-close"]').first().click(); return page.evaluate(() => ({ kind: __bm.req && __bm.req.kind, seq: __bm.seq, over: !!__bm.over })); };
  // every VTOL: its marker, where the marker is, where its base is
  const plates = () => page.evaluate(() => { redraw(); const I = MV.ins, r = document.getElementById('map').getBoundingClientRect();
    return S.units.filter((u) => u.hex && !u.destroyed && u.kind && u.kind.type === 'VTOL' && u.ut.level != null).map((u) => { const g = document.querySelector(`[data-level-of="${u.id}"]`), q = (e) => { const b = e.getBoundingClientRect(); return { l: b.left - r.left, t: b.top - r.top, r: b.right - r.left, b: b.bottom - r.top, w: b.width, h: b.height }; };
      const base = document.querySelector(`[data-unit="${u.id}"] polygon`), card = document.querySelector(`[data-placard="${u.id}"]`), B = base && q(base), clear = (p) => p && p.l > I.l && p.r < r.width - I.r && p.t > I.t && p.b < r.height - I.b;
      return { id: u.id, team: u.team, want: 'Level ' + (S.board.hexes[u.hex].l + u.ut.level), text: g && g.textContent, plate: g && q(g), base: B, card: card && q(card), seen: clear(B), flags: [...document.querySelectorAll(`[data-unit="${u.id}"] [data-flag]`)].map((e) => e.dataset.flag) }; }); });
  // (after two frames, and with the camera put where its settings say: the place `camInfo` tells is that of the last frame drawn, which on a busy machine is an older one)
  const cam = () => page.evaluate(async () => { for (let i = 0; i < 2; i++) await new Promise((r) => requestAnimationFrame(r)); MV.tabletop().three.applyCam(); const c = MV.camInfo(); return { tx: c.tx, ty: c.ty || 0, tz: c.tz, yaw: c.yaw, tilt: c.tilt, dist: c.dist, y: c.y }; });
  const near = (a, c, keys) => keys.every((k) => Math.abs(a[k] - c[k]) < 0.01);
  // the map level of each VTOL at every hex the playback puts it on
  await page.waitForFunction(() => typeof pbSet === 'function' && typeof S !== 'undefined'); await page.evaluate(() => { window.__fl = []; const f = pbSet; pbSet = (n, p) => { f(n, p); const u = S.units.find((x) => x.name === n); if (p.hex && u && u.kind && u.kind.type === 'VTOL' && PB.busy) __fl.push([n, S.turn || 0, __bm.seq, p.hex, u.ut.level == null ? null : S.board.hexes[p.hex].l + u.ut.level]); }; });
  let seq = -1, looked = false, moved = 0;
  for (let i = 0; i < 60 && !(looked && moved >= 3); i++) {
    const q = await next(seq); if (q.over) break; seq = q.seq;
    if (q.kind === 'deploy') await page.evaluate(() => send({ hex: S.req.hexes[Math.floor(S.req.hexes.length / 2)], facing: 'S' }));
    else if (q.kind === 'move_order' || q.kind === 'fire_order') await page.evaluate(() => send({ unit: S.req.candidates[0] }));
    else if (q.kind === 'movement') { moved++; await page.waitForTimeout(500); if (moved === 1) await shot('move'); await page.evaluate(() => { const o = S.req.options.filter((x) => x.mode === 'Walk' || x.mode === 'Run').sort((a, c) => c.hexes - a.hexes)[0]; send(o ? { hex: o.hex, facing: o.facing, mode: o.mode } : { stay: true }); }); }
    else if (q.kind === 'target' && !looked) {
      looked = true; await page.waitForFunction(() => document.querySelector('#tabletop canvas'), null, { timeout: 30000 }).catch(() => {});
      if (!(await page.evaluate(() => MV.is3d()))) { out.push('NOTE no WebGL here: only the flat map was looked at'); }
      else {
        await page.evaluate(() => { S.lastFocus = null; MV.fit(); }); await page.waitForTimeout(900); await shot('3d_all');
        let p = await plates(); ok(p.length >= 2 && p.every((x) => x.seen), 'the whole view holds every VTOL: ' + JSON.stringify(p.map((x) => [x.text, x.seen])));
        ok(p.every((x) => x.text === x.want && !x.flags.some((f) => /^[+]/.test(f))), '3D: every VTOL says its level, once: ' + JSON.stringify(p.map((x) => [x.text, x.want, x.flags])));
        ok(p.every((x) => x.plate && x.plate.t >= x.base.t && x.plate.t - x.base.b < 60 && x.plate.l < (x.base.l + x.base.r) / 2 && x.plate.r > (x.base.l + x.base.r) / 2 && x.plate.h >= 11), '3D: the marker is right under the base and can be read: ' + JSON.stringify(p.map((x) => x.plate && [Math.round(x.plate.t - x.base.b), Math.round(x.plate.w), Math.round(x.plate.h)])));
        ok(p.every((x) => x.card && Math.hypot((x.card.l + x.card.r - x.base.l - x.base.r) / 2, (x.card.t + x.card.b - x.base.t - x.base.b) / 2) < 170), '3D: the placard is beside the VTOL, not on the ground under it: ' + JSON.stringify(p.map((x) => x.card && [Math.round(x.card.l - x.base.l), Math.round(x.card.t - x.base.t)])));
        // close in, a tap on a VTOL
        await page.evaluate(() => { MV.tabletop().camera.dist = 620; const u = S.units.find((x) => x.team !== S.myTeam && x.hex && x.ut && x.ut.level != null); window.__t = u.id; unitTap(u.id); }); await page.waitForTimeout(900); await shot('3d_tap');
        const id = await page.evaluate(() => __t), hit = (await plates()).find((x) => x.id === id); ok(hit && hit.seen, 'close in, a tap on a VTOL shows the VTOL: ' + JSON.stringify(hit && [hit.text, hit.base]));
        await page.evaluate(() => { const u = S.units.find((x) => x.hex && !x.kind); unitTap(u.id); }); await page.waitForTimeout(900); const g0 = await cam(); ok(g0.ty === 0, 'and a tap on a unit on the ground looks at the ground again: ' + JSON.stringify(g0));
        if (!PHONE) {
          // both buttons
          const box = await page.locator('#map').boundingBox(), x = box.x + box.width / 2, y = box.y + box.height * 0.6; await page.evaluate(() => { window.__menus = 0; document.addEventListener('contextmenu', (e) => { if (!e.defaultPrevented) __menus++; }); });
          for (const [first, second] of [['left', 'right'], ['right', 'left']]) {
            const c0 = await cam(); await page.mouse.move(x, y); await page.mouse.down({ button: first }); await page.mouse.down({ button: second }); await page.mouse.move(x + 30, y - 160, { steps: 8 }); await page.waitForTimeout(700); const c1 = await cam();
            ok(c1.ty > c0.ty + 100 && Math.abs((c1.y - c0.y) - (c1.ty - c0.ty)) < 0.5 && near(c0, c1, ['tx', 'tz', 'yaw', 'tilt', 'dist']), `${first} then ${second} button: the camera goes straight up, and nothing else changes: ` + JSON.stringify([c0, c1]));
            if (first === 'left') await shot('3d_raised');
            await page.mouse.move(x + 30, y - 60, { steps: 5 }); await page.waitForTimeout(200); const c2 = await cam(); ok(c2.ty < c1.ty - 50, 'and down again: ' + JSON.stringify([c1.ty, c2.ty]));
            await page.mouse.up({ button: first }); await page.mouse.move(x - 60, y - 20, { steps: 4 }); await page.waitForTimeout(150); const c3 = await cam(); await page.mouse.up({ button: second }); await page.waitForTimeout(300);
            ok(near(c2, c3, ['tx', 'ty', 'tz', 'yaw', 'tilt', 'dist']) && near(c3, await cam(), ['tx', 'ty', 'tz', 'yaw', 'tilt', 'dist']), 'letting go of one button first moves nothing');
          }
          const st = await page.evaluate(() => ({ insp: document.getElementById('insp').classList.contains('open'), menus: __menus })); ok(!st.insp && !st.menus, 'no inspector and no browser menu: ' + JSON.stringify(st));
          const a = await cam(); await page.mouse.move(x, y); await page.mouse.down({ button: 'right' }); await page.mouse.move(x + 80, y - 30, { steps: 5 }); await page.mouse.up({ button: 'right' }); await page.waitForTimeout(200); const c = await cam(); ok(c.yaw !== a.yaw && c.tilt !== a.tilt && c.ty === a.ty, 'the right button alone still turns and tilts');
          await page.mouse.move(x, y); await page.mouse.down(); await page.mouse.move(x + 60, y + 30, { steps: 5 }); await page.mouse.up(); await page.waitForTimeout(200); const d = await cam(); ok((d.tx !== c.tx || d.tz !== c.tz) && d.yaw === c.yaw && d.ty === c.ty, 'the left button alone still pans');
          await page.evaluate(() => MV.fit()); await page.waitForTimeout(300);
        }
      }
      await page.evaluate(() => MV.setMode('top')); await page.waitForTimeout(900); await page.evaluate(() => { const l = S.units.filter((u) => u.hex && u.kind).map((u) => u.hex); MV.focusOn(l, 2); }); await page.waitForTimeout(900);
      const f = await plates(); await shot('flat'); ok(f.length >= 2 && f.every((x) => x.text === x.want && x.plate && x.card && x.plate.t >= x.card.b && x.plate.t - x.card.b < 6 && x.plate.l >= x.card.l && x.plate.r <= x.card.r), 'flat map: the level stands under the placard: ' + JSON.stringify(f.map((x) => [x.text, x.want, x.plate && Math.round(x.plate.t - x.card.b)])));
      await page.evaluate(() => MV.setMode('3d')); await page.waitForTimeout(900); await page.evaluate(() => send({ target: null }));
    }
    else if (q.kind === 'target') await page.evaluate(() => send({ target: null }));
    else if (q.kind === 'declaration') await page.evaluate(() => send({ weapons: [] }));
    else if (q.kind === 'physical') await page.evaluate(() => send({ kind: null }));
    else if (q.kind === 'stand_up') await page.evaluate(() => send({ stand: true }));
    else if (q.kind === 'choice') await page.evaluate(() => send({ pick: 0 }));
    else await page.evaluate(() => send({}));
  }
  ok(looked, 'a fire phase was reached');
  const fl = await page.evaluate(() => __fl), runs = {}; for (const [n, , s, h, l] of fl) (runs[n + '/' + s] = runs[n + '/' + s] || []).push([h, l]);
  const long = Object.values(runs).filter((r) => r.length > 3); ok(long.length && long.every((r) => new Set(r.map((x) => x[1])).size === 1), 'a VTOL flies level in the playback: ' + JSON.stringify(long.slice(0, 2)));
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
        js = os.path.join(tempfile.mkdtemp(), "flyers.js"); open(js, "w").write(NODE)
        with ThreadPoolExecutor(2) as pool:
            done = list(pool.map(lambda x: play(port, js, x[0], x[1], SETUP), (("phone", 21), ("desktop", 22))))
        for text, _ in done:
            print(text)
        return 0 if all(p for _, p in done) else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
