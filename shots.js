const { chromium } = require('playwright'), { spawn } = require('child_process'), fs = require('fs');
const M = 'meks/3039u/', u = (x) => ({ unit: x, gunnery: 4, piloting: 5 });
const R = [M+'Atlas AS7-D.mtf', M+'Warhammer WHM-6R.mtf', M+'Shadow Hawk SHD-2H.mtf', M+'Phoenix Hawk PXH-1.mtf', 'manticore.blk', 'vedette.blk', 'law_platoon.blk', 'sylph.blk'];
const B = [M+'Marauder MAD-3R.mtf', M+'Thunderbolt TDR-5S.mtf', M+'Griffin GRF-1N.mtf', M+'Hunchback HBK-4G.mtf', 'lrm_carrier.blk', 'demolisher2.blk', 'purifier_narc.blk', 'laser_scuba.blk'];
const G = [M+'BattleMaster BLR-1G.mtf', M+'Archer ARC-2R.mtf', 'manticore.blk', M+'Locust LCT-1V.mtf'];
const setup = (r, b, g) => ({ teams: [{ name: 'Spectator', bot: 'human', units: [] }, { name: 'Red', colour: '#c00000', bot: 'gladiator', units: r.map(u) }, { name: 'Blue', colour: '#0000c0', bot: 'princess', units: b.map(u) }, ...(g ? [{ name: 'Green', colour: '#00a000', bot: 'princess', units: g.map(u) }] : [])],
  board: '16x17_Scattered_Woods.board', battles: 1, seed: 1, max_turns: 100, options: { VEHICLES: true } });
const base0 = 'http://127.0.0.1:8123/play.html?view=top'; const log = []; const say = (...a) => { console.log(...a); log.push(a.map((x) => typeof x === 'string' ? x : JSON.stringify(x)).join(' ')); };
(async () => {
  const srv = spawn('engine/target/release/combatlab', ['--no-browser', '--port', '8123'], { stdio: 'inherit' });
  // the page as it is on main, for the before pictures and the comparisons
  fs.cpSync('engine/lab/web', 'webbase', { recursive: true }); for (const f of fs.readdirSync('shots_base')) fs.copyFileSync('shots_base/' + f, 'webbase/' + f);
  const srv0 = spawn('engine/target/release/combatlab', ['--no-browser', '--port', '8124', '--web', 'webbase'], { stdio: 'inherit' });
  await new Promise((r) => setTimeout(r, 4000));
  const b = await chromium.launch(), at = (old) => `http://127.0.0.1:${old ? 8124 : 8123}/play.html?view=top`;
  const run = async (name, st, turn, shoot, old) => { const base = at(old);
    const page = await (await b.newContext({ viewport: { width: 1920, height: 950 } })).newPage(); page.on('pageerror', (e) => say('PAGEERROR', name, String(e)));
    try {
      await page.goto(base + '&none=1'); await page.evaluate((s) => { localStorage.setItem('bm_play_setup', s); localStorage.setItem('bm_playback', '1'); localStorage.setItem('bm_view', 'top'); }, JSON.stringify(st));
      await page.goto(base); await page.waitForFunction(() => PB.watch && S.board && S.units.length, null, { timeout: 60000 });
      await page.evaluate(() => { PB.speed = 60; });
      await page.waitForFunction((t) => { const n = +((S.log.map((l) => /=== TURN (\d+)/.exec(l)).filter(Boolean).pop() || [])[1] || 0); if (S.over || (n >= t && PB.anim && PB.anim.fire !== false && UI.mine.length > 1)) { PB.paused = true; PB.speed = 1; return true; } return false; }, turn, { timeout: 150000, polling: 20 });
      const cap = async (f, w, h, prep) => { await page.setViewportSize({ width: w, height: h }); await page.waitForTimeout(500); if (prep) await page.evaluate(prep); await page.evaluate(() => { chrome(); MV.fit(); }); await page.waitForTimeout(500);
        say(f, await page.evaluate(() => [...document.querySelectorAll('.wing.open .wbody, .insp.open .ib')].map((e) => ({ in: e.parentElement.id, w: e.clientWidth, have: e.clientHeight, need: e.scrollHeight, lvl: (e.querySelector('.tcards') || {}).className, cards: e.querySelectorAll('.tcard').length })))); await page.screenshot({ path: `out/${f}.png` }); };
      await shoot(page, cap);
    } catch (e) { say('FAILED', name, String(e)); await page.screenshot({ path: `out/${name}-failed.png` }).catch(() => 0); }
    await page.close();
  };
  const status = () => { tabSetWing('L', { tab: 'Status' }); tabSetWing('R', { tab: 'Status' }); openInsp('Team', null, null, ''); }, team = () => { UI.insp.open = 0; tabSetWing('L', { tab: 'Team' }); tabSetWing('R', { tab: 'Team' }); UI.last = null; };
  await run('replay', setup(R.slice(0, 4), B.slice(0, 4)), 2, async (page, cap) => {
    await page.evaluate(() => { PB.speed = 60; PB.paused = false; }); await page.waitForFunction(() => S.over && S.end && S.end.replay, null, { timeout: 120000 });
    await page.evaluate(() => localStorage.setItem('bm_replay', JSON.stringify({ record: S.end.replay, setup: S.setup, orders: S.end.orders || null, seed: S.end.seed })));
    await page.goto(base0 + '&replay=1'); await page.waitForFunction(() => document.body.classList.contains('tt-replay') && S.units.length, null, { timeout: 30000 }); await page.waitForTimeout(1500);
    await cap('replay-1366', 1366, 650); for (let i = 0; i < 3; i++) { await page.click('[data-tt="bigback"]'); await page.waitForTimeout(200); } await cap('replay-back-1366', 1366, 650);
  });
  srv0.kill(); fs.writeFileSync('out/log.txt', log.join('\n')); await b.close(); srv.kill();
})();
