const { chromium } = require('playwright'), { spawn } = require('child_process'), fs = require('fs');
const M = 'meks/3039u/', u = (x) => ({ unit: x, gunnery: 4, piloting: 5 });
const R = [M+'Atlas AS7-D.mtf', M+'Warhammer WHM-6R.mtf', M+'Shadow Hawk SHD-2H.mtf', M+'Phoenix Hawk PXH-1.mtf', 'manticore.blk', 'vedette.blk', 'law_platoon.blk', 'sylph.blk'];
const B = [M+'Marauder MAD-3R.mtf', M+'Thunderbolt TDR-5S.mtf', M+'Griffin GRF-1N.mtf', M+'Hunchback HBK-4G.mtf', 'lrm_carrier.blk', 'demolisher2.blk', 'purifier_narc.blk', 'laser_scuba.blk'];
const G = [M+'BattleMaster BLR-1G.mtf', M+'Archer ARC-2R.mtf', 'manticore.blk', M+'Locust LCT-1V.mtf'];
const setup = (r, b, g) => ({ teams: [{ name: 'Spectator', bot: 'human', units: [] }, { name: 'Red', colour: '#c00000', bot: 'gladiator', units: r.map(u) }, { name: 'Blue', colour: '#0000c0', bot: 'princess', units: b.map(u) }, ...(g ? [{ name: 'Green', colour: '#00a000', bot: 'princess', units: g.map(u) }] : [])],
  board: '16x17_Scattered_Woods.board', battles: 1, seed: 1, max_turns: 100, options: { VEHICLES: true } });
const log = []; const say = (...a) => { console.log(...a); log.push(a.map((x) => typeof x === 'string' ? x : JSON.stringify(x)).join(' ')); };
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
  await Promise.all([
    run('8v8', setup(R, B), 5, async (page, cap) => {
      await cap('8v8-wings-1920', 1920, 950); await cap('8v8-wings-1536', 1536, 730); await cap('8v8-wings-1366', 1366, 650);
      await cap('8v8-wings-1366-tapped', 1366, 650, () => { UI.last = { kind: 'unit', id: 1 }; });
      await cap('8v8-insp-1920', 1920, 950, status); await cap('8v8-insp-1366', 1366, 650); await cap('8v8-insp-1366-full', 1366, 650, () => { UI.insp.open = 2; });
      await cap('8v8-phone-side', 844, 390, team); await cap('8v8-phone-up', 390, 844); await cap('8v8-phone-up-wings', 390, 844, () => { UI.wing = { L: 1, R: 1 }; }); await cap('8v8-phone-up-insp', 390, 844, () => { UI.wing = { L: 0, R: 0 }; openInsp('Team', null, null, ''); UI.insp.open = 2; });
    }),
    run('4v4', setup(R.slice(0, 4), B.slice(0, 4)), 4, async (page, cap) => { await cap('4v4-wings-1920', 1920, 950); await cap('4v4-wings-1366', 1366, 650); await cap('4v4-insp-1366', 1366, 650, status);
      await page.evaluate(team); await page.evaluate(() => { PB.speed = 60; PB.paused = false; }); await page.waitForFunction(() => S.over, null, { timeout: 120000 }); await page.waitForTimeout(1500);
      await cap('4v4-over-1366', 1366, 650); await page.click('[data-act="rec"]'); await page.waitForTimeout(2500); await cap('4v4-rec-end-1366', 1366, 650); for (let i = 0; i < 4; i++) { await page.click('[data-tt="bigback"]'); await page.waitForTimeout(150); } await cap('4v4-rec-back-1366', 1366, 650); }),
    run('3teams', setup(R.slice(0, 4), B.slice(0, 4), G), 4, async (page, cap) => { await cap('3teams-1366', 1366, 650); await page.click('#wingR [data-act="wteam"][data-d="1"]'); await cap('3teams-1366-next', 1366, 650); }),
  ]);
  // the same moment on main's page
  await Promise.all([run('before', setup(R, B), 5, async (page, cap) => { await cap('before-1920', 1920, 950); await cap('before-1366', 1366, 650); }, true),
    run('duel', setup(R.slice(0, 1), B.slice(0, 1)), 3, async (page, cap) => { await cap('duel-1366', 1366, 650); await cap('duel-1920', 1920, 950); })]);
  // A NORMAL GAME IS THE SAME: a person against a bot, the page's own words and widgets (everything but the map) on both pages
  const dom = async (old) => { const page = await (await b.newContext({ viewport: { width: 1366, height: 768 } })).newPage(), st = { ...setup(R.slice(0, 2), B.slice(0, 2)) }; st.teams = st.teams.slice(1); st.teams[0].bot = 'human';
    await page.goto(at(old) + '&none=1'); await page.evaluate((s) => { localStorage.setItem('bm_play_setup', s); localStorage.setItem('bm_view', 'top'); }, JSON.stringify(st)); await page.goto(at(old)); await page.waitForFunction(() => S.req && S.units.length === 4, null, { timeout: 60000 }); await page.waitForTimeout(1500);
    const out = await page.evaluate(() => { const r = [], app = $('app'), take = (n) => { chrome(); r.push([n, ['pnE', 'pnF', 'selbar', 'actbar', 'selcard', 'wingL', 'wingR', 'insp', 'afloat'].map((i) => $(i).outerHTML).join('\n')]); };
      take('start ' + S.req.kind); for (const u of S.units) { u.hex = u.hex || '0505'; UI.last = { kind: 'unit', id: u.id }; for (const t of ['Hex', 'Status', 'Weapons', 'Armor', 'Crits']) { tabSetWing('L', { tab: t, subj: 'sel' }); tabSetWing('R', { tab: t, subj: 'mine' }); openInsp('Unit', u.hex, u.id, 'x'); UI.insp.tab = t; take(u.name + ' ' + t); } UI.insp.open = 0; take(u.name + ' closed'); } return r; });
    await page.close(); return out; };
  const [n0, n1] = await Promise.all([dom(true), dom(false)]); say('NORMAL GAME', n0.length, 'states, different:', n0.filter((x, i) => x[1] !== n1[i][1]).map((x) => x[0]));
  // THE FRAME RATE: the same battle played at 1x for 12 s, one page after the other, twice; and the time one redraw of the panels takes
  const fps = async (old, w, h) => { const page = await (await b.newContext({ viewport: { width: w, height: h } })).newPage(); await page.goto(at(old) + '&none=1'); await page.evaluate((s) => { localStorage.setItem('bm_play_setup', s); localStorage.setItem('bm_playback', '1'); localStorage.setItem('bm_view', 'top'); }, JSON.stringify(setup(R, B)));
    await page.goto(at(old)); await page.waitForFunction(() => PB.watch && S.board && S.units.length === 16, null, { timeout: 60000 }); await page.evaluate(() => { PB.speed = 60; }); await page.waitForFunction(() => S.log.some((l) => /=== TURN 3/.test(l)), null, { timeout: 60000 });
    const r = await page.evaluate(() => { PB.speed = 1; return new Promise((ok) => { let n = 0, worst = 0, last = performance.now(); const t0 = last; const f = (t) => { n++; worst = Math.max(worst, t - last); last = t; if (t - t0 < 12000) requestAnimationFrame(f); else { const a = performance.now(); for (let i = 0; i < 200; i++) { chrome(); $('app').offsetHeight; } ok({ fps: +(n / ((last - t0) / 1000)).toFixed(1), worst: Math.round(worst), redraw_ms: +((performance.now() - a) / 200).toFixed(2) }); } }; requestAnimationFrame(f); }); });
    await page.close(); return r; };
  for (let i = 0; i < 2; i++) for (const old of [true, false]) say('FRAMES', old ? 'before' : 'after', await fps(old, 1366, 650));
  srv0.kill(); fs.writeFileSync('out/log.txt', log.join('\n')); await b.close(); srv.kill();
})();
