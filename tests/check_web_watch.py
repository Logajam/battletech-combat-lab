"""
tests/check_web_watch.py - WATCHING TWO BOTS FIGHT (the owner, 2026-12-15: "The base idea is to be able to watch 2 bots fight, which means slowing
down their actions to something that can be followed").

    python tests/check_web_watch.py

The Lab's Watch is a team set to Human with no units: that person only watches, and the bots' battle is shown on the play page as it is played
(engine: play_session.rs `take_human_teams` and the live step feed; page: play_playback.js). A battle of two bot teams is started on the real
engine with a watcher, at the fastest playback speed, and the page is followed to the end: the map is built from the feed, the playback bar
shows, a unit is seen moving hex by hex, an attack line is drawn with its weapons listed in the unit card, a moved unit shows its path and TMM, every unit
its pilot's skills, weapons, slot names and heat sinks (all of a player's unit state: play_session.rs `board_state`), the declared attack
lines stay through the fire phase, and the battle ends with no page error.
Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
"""
import json, os, shutil, socket, subprocess, sys, tempfile

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")
SETUP = {"teams": [
    {"name": "Watcher", "bot": "human", "units": []},
    {"name": "Red", "colour": "#4b8fd8", "bot": "gladiator", "units": [{"unit": "Hunchback HBK-4G.mtf", "gunnery": 4, "piloting": 5}, {"unit": "Griffin GRF-1N.mtf", "gunnery": 4, "piloting": 5}]},
    {"name": "Blue", "colour": "#d86a4b", "bot": "princess", "units": [{"unit": "Awesome AWS-8Q.mtf", "gunnery": 4, "piloting": 5}, {"unit": "Jenner JR7-D.mtf", "gunnery": 4, "piloting": 5}]}],
    "board": "16x17_Grassland_1.board", "battles": 1, "seed": 7, "max_turns": 3}

NODE = r"""
const { chromium } = require('playwright');
const PORT = +process.argv[2], SETUP = process.argv[3];
const out = []; const ok = (c, m) => { out.push((c ? 'PASS ' : 'FAIL ') + m); };
(async () => {
  const b = await chromium.launch(); const page = await (await b.newContext({ viewport: { width: 1100, height: 750 } })).newPage();
  const errs = []; page.on('pageerror', (e) => errs.push(String(e)));
  // THE ONE-TIME DEBUG INFO RESET (the owner, 2026-12-19): a saved "on" from an earlier visit is cleared once; a later "on" stays (a page of its own, no battle)
  {
    const p2 = await (await b.newContext({ viewport: { width: 900, height: 600 } })).newPage(), u2 = `http://127.0.0.1:${PORT}/play.html?view=top&none=1`;
    const dbg = async () => { await p2.waitForFunction(() => typeof O !== 'undefined'); return p2.evaluate(() => O.dbg); };
    await p2.goto(u2); await p2.evaluate(() => { localStorage.removeItem('bm_dbg_reset'); localStorage.setItem('bm_dbg', '1'); });
    await p2.reload(); ok((await dbg()) === false && (await p2.evaluate(() => localStorage.getItem('bm_dbg_reset'))) === '1', 'a debug info saved on by an earlier version is switched off once, and the reset is noted');
    await p2.evaluate(() => localStorage.setItem('bm_dbg', '1')); await p2.reload();
    ok((await dbg()) === true, 'debug info turned on after the reset stays on at the next visit');
    await p2.close();
  }
  await page.goto(`http://127.0.0.1:${PORT}/play.html?view=top&none=1`);
  await page.evaluate((s) => { localStorage.setItem('bm_play_setup', s); localStorage.setItem('bm_playback', '1'); localStorage.setItem('bm_pbspeed', '4'); localStorage.setItem('bm_view', 'top'); }, SETUP);
  await page.goto(`http://127.0.0.1:${PORT}/play.html?view=top`);
  // what playback showed, noted every 30 ms while the battle runs
  await page.evaluate(() => {
    const seen = (window.__seen = { bar: false, moveSteps: 0, line: false, lineGrew: false, card: 0, hexes: {}, cards: 0, bare: 0, holds: 0, lastCard: null });
    setInterval(() => {
      if (typeof PB === 'undefined') return;
      const bar = document.getElementById('pbbar'); if (bar && bar.offsetParent !== null) seen.bar = true;
      if (PB.anim) { seen.line = true; if (PB.anim.t > 0 && PB.anim.t < 1) seen.lineGrew = true; }
      const c = document.querySelectorAll('.selcard .pbw').length; if (c > seen.card) seen.card = c;
      // every attack shown lists its weapons (the phase's later attacks once showed an empty card: their records come with the first)
      if (PB.card && PB.card !== seen.lastCard) { if (PB.card.includes('class="pbh"')) seen.holds++; else { seen.cards++; if (!PB.card.includes('class="pbw"')) seen.bare++; } } seen.lastCard = PB.card;
      for (const u of (S.units || [])) { const h = (seen.hexes[u.label] = seen.hexes[u.label] || []); if (u.hex && h[h.length - 1] !== u.hex) h.push(u.hex); }
      // what a player's page shows of the battle, here too (the owner, 2026-12-16, watching bots): the moved unit's path and its TMM on the placard in
      // the movement phase, the pilots' skills, and the declared attack lines that stay through the fire phase (long press for their numbers)
      const us = S.units || [];
      if (us.some((u) => u.moved && u.route && u.route.length >= 2)) seen.route = true;
      if (typeof movedMark === 'function' && us.some((u) => movedMark(u) && u.tmm != null)) seen.tmm = true;
      if (us.length && us.every((u) => u.gunnery != null && u.piloting != null && u.walk > 0)) seen.skills = true;
      if (UI.mine.length && document.querySelector('[data-mine-line]')) { seen.mine = Math.max(seen.mine || 0, UI.mine.length); if (UI.mine.some((m) => m.w.length && m.w[0].parts)) seen.mineParts = true; }
      if (PB.inMove && UI.mine.length) seen.mineInMove = (seen.mineInMove || 0) + 1;
      // the rest of what a player's questions bring of each unit (the owner, 2026-12-17: the issues may share one cause; play_session.rs `board_state`):
      // its weapons and slot names (Weapons and Criticals tabs), its heat sinks and its armour kind
      if (us.length && us.every((u) => (S.wlist[u.id] || []).length && Object.keys(S.critNames[u.id] || {}).length && u.sinks > 0 && u.armor_kind)) seen.sheet = true;
    }, 30);
  });
  await page.waitForFunction(() => typeof PB !== 'undefined' && PB.watch && S.board && S.units && S.units.length === 4, null, { timeout: 60000 });
  ok(true, 'the watched battle builds its map from the live feed');
  await page.waitForFunction(() => typeof PB !== 'undefined' && PB.watch && S.board && S.units && S.units.length === 4, null, { timeout: 60000 });
  // THE TEAM CARDS (the owner, 2026-12-23: "Need a way to show expanded team unit sumaries in the wings or the inspector"): each wing has one team's unit
  // cards, the inspector both teams', every card inside its place at each size; a tap on a card selects its unit; with two teams there is nothing to go round
  const cards = () => page.evaluate(() => { chrome(); const f = (sel) => [...document.querySelectorAll(sel)], at = (e) => e.getBoundingClientRect(), box = (id) => f('#' + id + ' .tcard').map((c) => [+c.dataset.u, at(c).right <= at($(id)).right + 1, !!c.querySelector('.bar2')]);
    return { L: box('wingL'), R: box('wingR'), I: box('insp'), open: f('.wing.open').length, arrows: f('[data-act="wteam"]').length, tabs: f('#wingL .wh button').map((b) => b.dataset.tab).join() }; });
  const good = (l) => l.length > 0 && l.every((c) => c[1] && c[2]), ids = (l) => l.map((c) => c[0]).join();
  for (const [w, h] of [[1100, 750], [1920, 950], [844, 390]]) { await page.setViewportSize({ width: w, height: h }); await page.waitForTimeout(150); const c = await cards();
    ok(ids(c.L) === '0,1' && ids(c.R) === '2,3' && good(c.L) && good(c.R) && !c.arrows && c.tabs === 'Team,Hex,Status,Weapons,Armor,Crits', `watching, each wing shows one team's unit cards (${w}x${h}): ` + JSON.stringify(c)); }
  await page.setViewportSize({ width: 390, height: 844 }); await page.waitForTimeout(150); await page.evaluate(() => { UI.last = null; chrome(); }); await page.click('[data-act="inspect"]');
  const up = await cards(); ok(up.I.length === 4 && good(up.I) && !up.open, 'upright, Inspect opens both teams\' cards in the inspector, with the wings shut: ' + JSON.stringify(up));
  await page.click('#insp .tcard[data-u="2"]'); ok(await page.evaluate(() => UI.last && UI.last.id === 2 && !!document.querySelector('#insp .tcard.on[data-u="2"] .kvw')), 'a tap on a card selects its unit');
  ok(await page.evaluate(() => { const T = S.units.map((u) => u.team); S.units[1].team = 'Third'; const a = [wteam('L'), wteam('R')]; teamStep('R', 1); const b = [wteam('L'), wteam('R')]; teamStep('R', 1); const c = wteam('R'); S.units.forEach((u, i) => { u.team = T[i]; }); UI.wteam = null; return a.concat(b, c).join(); }) === 'Red,Third,Red,Blue,Third', 'with three teams a wing goes round the teams the other wing does not show');
  ok(await page.evaluate(() => { const w = PB.watch, m = S.myTeam; PB.watch = false; const t = tabRow().join(), k = tabKey(); PB.watch = w; return t + '|' + k; }) === 'Hex,Status,Weapons,Armor,Crits|move', 'a game with a player in it has no Team tab');
  await page.evaluate(() => { UI.insp.open = 0; UI.last = null; }); await page.setViewportSize({ width: 1100, height: 750 });
  await page.waitForFunction(() => S.over && !PB.busy && /Battle over/.test(document.getElementById('ask').textContent), null, { timeout: 240000 });
  await page.evaluate(() => pbBarrageUndo());      // this battle ends on its turn limit: the checks below want the board as the game left it
  // THE EXPLOSIONS (the owner, 2026-12-19): the three styles are played on the live page, each over a hex, and drawn (circles / a ring in the top layer)
  const bl = await page.evaluate(async () => {
    const hex = S.units[0].hex, heard = [], hook = PB.blast; PB.blast = (e) => heard.push(e.style + ':' + e.n);
    const res = {}; PB.on = true; PB.speed = 4;
    for (const [style, n] of [['big', 1], ['ripple', 0], ['mine', 0]]) {
      let drew = 0, maxR = 0; const timer = setInterval(() => { const g = document.querySelectorAll('#gtop circle, #gtop ellipse, svg circle, svg ellipse'); if (PB.blasts.length) { drew = Math.max(drew, g.length); } }, 20);
      await pbBlast([{ hex, style, n }]); clearInterval(timer);
      res[style] = { drew, left: PB.blasts.length };
    }
    PB.blast = hook; res.heard = heard; res.hook = typeof hook === 'function';
    res.pieces = blastPieces({ style: 'big', n: 3, t: 0.5, seed: 1 }).map((p) => p.r);
    res.small = blastPieces({ style: 'ripple', n: 0, t: 0.3, seed: 1 }).length;
    return res;
  });
  ok(bl.big.drew > 0 && bl.ripple.drew > 0 && bl.mine.drew > 0 && !bl.big.left && !bl.ripple.left && !bl.mine.left, 'big, ripple and mine blasts are drawn and then gone: ' + JSON.stringify(bl));
  ok(bl.heard.join() === 'big:1,ripple:0,mine:0' && bl.hook, 'each blast calls the explosion sound hook with its style and radius: ' + bl.heard.join());
  // KEEPER K13 begin (INTEGRATION__KEEPERS.md: never loosen; a change needs the owner)
  // the artillery blast's look and sound are approved and locked: the code of the three explosion sounds, the blast's drawing and its timings, as one fingerprint
  const lock = await page.evaluate(() => { const h = (t) => { let x = 5381; for (let i = 0; i < t.length; i++) x = ((x * 33) ^ t.charCodeAt(i)) >>> 0; return x.toString(16); };
    return h([SND_SYNTH.blast_big, SND_SYNTH.blast_ripple, SND_SYNTH.blast_mine, blastPieces, pbBlastLen, JSON.stringify(PB_BLAST_MS), PB_RIPPLE_N, PB_RIPPLE_GAP].map(String).join('|').replace(/\s+/g, ' ')); });
  ok(lock === '44e676e4', 'the artillery blast animation and sound are as the owner approved them (2026-12-21: "The artillery animation effect and sound is good. Lock it in."): ' + lock);
  // KEEPER K13 end
  // every sound builds its nodes without an error, on a real (silent) audio context (the page checks play no sound, so this builds them offline)
  const snd = await page.evaluate(() => { const oc = new OfflineAudioContext(1, 44100, 44100), out = oc.createGain(), bad = []; out.connect(oc.destination);
    for (const [k, f] of Object.entries(SND_SYNTH)) { try { const e = f(oc, out, 0.01, { ms: 600, n: 1 }); if (!e) bad.push(k + ': no end node'); } catch (e) { bad.push(k + ': ' + e.message); } }
    return { n: Object.keys(SND_SYNTH).length, bad, weapon: typeof PB.attackSound }; });
  ok(!snd.bad.length && snd.n >= 10 && snd.weapon === 'object', 'every sound builds (clicks, footfalls, blasts; no weapon shots, the owner 2026-12-21): ' + JSON.stringify(snd));
  // THE FOOTSTEP'S VOICE (the owner, 2026-12-21): lighter units higher and softer, more hexes faster, the second foot a little higher and softer
  const fv = await page.evaluate(async () => { await SND.manReady; return { listed: Object.keys(SND.man.events).length, heavy: sndStepVoice({ tons: 100, n: 1, hexes: 1 }), light: sndStepVoice({ tons: 20, n: 1, hexes: 1 }), far: sndStepVoice({ tons: 100, n: 1, hexes: 12 }), foot2: sndStepVoice({ tons: 100, n: 2, hexes: 1 }) }; });
  ok(fv.listed >= 50 && fv.heavy.rate === 1 && fv.heavy.gain === 1 && fv.light.rate > 1.25 && fv.light.gain <= 0.55 && fv.far.rate > fv.heavy.rate && Math.abs(fv.foot2.rate / fv.heavy.rate - 1.05) < 1e-9 && Math.abs(fv.foot2.gain - 0.85) < 1e-9, 'the footstep: light units higher and softer, long moves faster, the second foot +5 % and x0.85: ' + JSON.stringify(fv));
  // a blast is drawn at least PB_BLAST_MIN_HEX pixels per hex radius, so a strike on a far hex of the 3D view is still seen (the owner, 2026-12-20: "very, very tiny")
  const big = await page.evaluate(() => { const hex = S.units[0].hex; PB.blasts = [{ hex, style: 'big', n: 1, t: 0.4, seed: 1 }]; const g = document.querySelector('#gtop') || document.querySelector('svg'); drawMap(); const r = [...document.querySelectorAll('circle[fill="#ff7a1a"]')].map((c) => +c.getAttribute('r')); PB.blasts = []; drawMap(); return { r: Math.max(0, ...r), min: PB_BLAST_MIN_HEX }; });
  ok(big.r >= big.min * 2, 'a big blast of radius 1 is drawn wider than two hex radii at the smallest hex size: ' + JSON.stringify(big));
  const sz = await page.evaluate(() => ({ b0: pbBlastLen({ style: 'big', n: 0 }), b1: pbBlastLen({ style: 'big', n: 1 }), b3: pbBlastLen({ style: 'big', n: 3 }), rip: blastPieces({ style: 'ripple', n: 0, t: 1, seed: 1 }).length, ripAll: PB_RIPPLE_N, synth: typeof SND_SYNTH.blast_big === 'function' && typeof SND_SYNTH.blast_ripple === 'function' }));
  ok(sz.b0 < sz.b1 && sz.b1 < sz.b3 && sz.ripAll >= 8 && sz.synth, 'a bigger blast lasts longer (a booby trap\'s 3 hexes most), and a ripple is a fast run of 8 pops: ' + JSON.stringify(sz));
  ok(Math.max(...bl.pieces) > 3 && bl.small >= 1, 'a big blast grows beyond its radius in hexes and a ripple is several small bursts');
  // WHEN THEY PLAY (the owner, 2026-12-20: "All explosion animations need to play at the end of the attack phase ... in declaration order, but you don't
  // have to wait for the first animation to end before starting the next. The only exception ... Mines"): waiting blasts stay quiet through a unit's
  // fire step, a mine goes off at once, and the phase's end plays the waiting ones one after another, the second starting before the first is over
  const tm = await page.evaluate(async () => {
    const hexes = S.units.map((u) => u.hex).filter(Boolean), t0 = performance.now(), heard = [], hook = PB.blast;
    PB.blast = (e) => heard.push({ s: e.style, at: performance.now() - t0, hex: e.hex });
    PB.on = true; PB.skip = false; PB.speed = 4; PB.pend = [{ hex: hexes[0], style: 'big', n: 1 }, { hex: hexes[1], style: 'ripple', n: 0 }];
    const step = (k, events) => ({ step: { k, turn: 1, phase: 'x' }, events });
    PB.q.push(step('fire', [])); await pbDrain();
    const early = heard.length, pendKept = PB.pend.length;
    PB.q.push(step('move', [{ k: 'BLAST', w: hexes[2], s: 'mine', n: 0 }])); await pbDrain();
    const afterMine = heard.map((h) => h.s).join();
    PB.q.push(step('fire_end', [{ k: 'BLAST', w: hexes[0], s: 'big', n: 3 }])); await pbDrain();
    PB.blast = hook;
    return { early, pendKept, afterMine, order: heard.slice(1).map((h) => h.s).join(), gap: heard.length > 2 ? heard[2].at - heard[1].at : -1, left: PB.pend.length };
  });
  ok(tm.early === 0 && tm.pendKept === 2, 'a unit\'s fire step plays no explosion and keeps the waiting ones: ' + JSON.stringify(tm));
  ok(tm.afterMine === 'mine', 'a mine goes off at once, in its move step: ' + tm.afterMine);
  ok(tm.order === 'big,ripple,big' && tm.left === 0, 'the phase\'s end plays the waiting explosions in order, then the ones the step brought: ' + tm.order);
  ok(tm.gap >= 0 && tm.gap < 700, 'the next explosion starts before the first is over: ' + tm.gap);
  // KEEPER K14 begin (INTEGRATION__KEEPERS.md: never loosen; a change needs the owner)
  // the camera turns to the hex a shell was AIMED at, not to where it scattered; a player's target marker stays until that shell's explosion plays
  const am = await page.evaluate(async () => {
    const hexes = S.units.map((u) => u.hex).filter(Boolean), was = [pbBlast, PB.followWatch, S.strikes, PB.blast, PB.followLive]; let aim = null;
    PB.followWatch = PB.followLive = true; PB.blast = () => {}; PB.on = true; PB.skip = false; PB.speed = 4; PB.pend = [];
    pbBlast = async () => { aim = PB.aim && PB.aim.a; };
    PB.q.push({ step: { k: 'fire_end', turn: 1, phase: 'x' }, events: [{ k: 'BLAST', w: hexes[2], a: hexes[0], s: 'big', n: 1, x: 9101 }] }); await pbDrain();
    pbBlast = was[0]; PB.followWatch = was[1]; PB.followLive = was[4];
    S.strikes = [{ hex: hexes[0], weapon: 'Arrow IV', by: 'x', lands: 2 }];
    takeBoard({ units: S.units, kind: 'declaration', strikes: [] });   // the next question no longer names the shell: it has landed in the engine
    const kept = S.strikes.length;
    await pbBlast([{ hex: hexes[2], aim: hexes[0], style: 'big', n: 0 }]);
    const after = S.strikes.length; S.strikes = was[2]; PB.blast = was[3];
    return { aimed: aim === hexes[0] && hexes[0] !== hexes[2], kept, after };
  });
  ok(am.aimed && am.kept === 1 && am.after === 0, 'the camera looks at the targeted hex, and the target marker stays until the shell lands: ' + JSON.stringify(am));
  // KEEPER K14 end
  // KEEPER K18 begin (INTEGRATION__KEEPERS.md: never loosen; a change needs the owner)
  // VEHICLES MOVE WITHOUT SOUND: one move (a step, a facing tick, a step, then a jump) played for a 'Mech, a vehicle and a QuadVee in vehicle form
  const quiet = await page.evaluate(async () => {
    const units = S.units, was = [PB.footstep, PB.turnstep, PB.jumpstart, PB.on, PB.skip, PB.speed], name = units[0].name, at = units[0].hex, to = units[1].hex; let heard = [];
    PB.footstep = (e) => heard.push(e.jump ? 'land' : 'step'); PB.turnstep = () => heard.push('turn'); PB.jumpstart = () => heard.push('rocket');
    PB.on = true; PB.skip = false; PB.speed = 4; const res = {};
    for (const [who, patch] of [['mech', {}], ['vehicle', { kind: { family: 'vehicle', type: 'tracked' } }], ['quadvee', { kind: { family: 'mech', type: 'quadvee' }, ut: { form: 'Vehicle' } }]]) {
      heard = [];
      for (const [mode, events] of [['Walk', [{ k: 'MOVE_PATH', u: name, s: 'Walk', w: `${to}/F/1 ${to}/L/2 ${at}/F/3` }]], ['Jump', [{ k: 'MOVE', u: name, s: 'Jump' }]]]) {
        S.units = units.map((u) => (u.name === name ? { ...u, facing: 'N', prone: false, ...patch } : u));
        await pbMove({ step: { k: 'move', unit: name, state: { [name]: { hex: mode === 'Jump' ? to : at, facing: 'N', ...(patch.ut ? { ut: patch.ut } : {}) } } }, events });
      }
      res[who] = heard.join();
    }
    S.units = units; [PB.footstep, PB.turnstep, PB.jumpstart, PB.on, PB.skip, PB.speed] = was; PB.anim = null; PB.aim = null; drawMap();
    return res; });
  ok(quiet.mech === 'step,turn,step,rocket,land', "a 'Mech's move is heard: " + quiet.mech);
  ok(quiet.vehicle === '' && quiet.quadvee === '', 'a vehicle (and a QuadVee in vehicle form) moves without sound: ' + JSON.stringify(quiet));
  // KEEPER K18 end
  // EACH EXPLOSION PLAYS ONCE (the owner, 2026-12-20: 12 explosions heard where 6 were possible): a declaration's records reach the page twice, so the engine numbers
  // them ("x") and a number already taken is not queued again; a record with no number counts as new
  const dd = await page.evaluate(async () => {
    const hexes = S.units.map((u) => u.hex).filter(Boolean), heard = [], hook = PB.blast; PB.blast = (e) => heard.push(e.style);
    PB.on = true; PB.skip = false; PB.speed = 4; PB.pend = []; PB.blastSeen = new Set();
    const ev = { k: 'BLAST', w: hexes[0], s: 'big', n: 1, x: 9001 };
    PB.q.push({ step: { k: 'fire_end', turn: 1, phase: 'x' }, events: [ev] }); await pbDrain();
    PB.q.push({ step: { k: 'fire_end', turn: 1, phase: 'x' }, events: [ev, { ...ev, x: 9002 }] }); await pbDrain();
    PB.blast = hook;
    return { heard: heard.length, again: pbNewBlast({ x: 9002 }), fresh: pbNewBlast({ x: 9003 }), plain: pbNewBlast({}) && pbNewBlast({}) };
  });
  ok(dd.heard === 2 && !dd.again && dd.fresh && dd.plain, 'a numbered explosion seen before is not played again (2 played of 3 records): ' + JSON.stringify(dd));
  // SKIP ENDS WITH ITS PHASE (the owner, 2026-12-21: one press of Skip let the bots finish the game, because the queue held every phase): the phase that was
  // playing is skipped (its explosion is not heard), the next phase plays as normal (its explosion is heard)
  const sk = await page.evaluate(async () => {
    const hexes = S.units.map((u) => u.hex).filter(Boolean), heard = [], hook = PB.blast; PB.blast = (e) => heard.push(e.hex);
    PB.on = true; PB.speed = 4; PB.pend = []; PB.blastSeen = new Set();
    PB.curKey = '7/a'; PB.skipKey = '7/a'; PB.skip = true;
    PB.q.push({ step: { k: 'fire_end', turn: 7, phase: 'a' }, events: [{ k: 'BLAST', w: hexes[0], s: 'big', n: 1, x: 9101 }] },
      { step: { k: 'fire_end', turn: 7, phase: 'b' }, events: [{ k: 'BLAST', w: hexes[1], s: 'big', n: 1, x: 9102 }] });
    await pbDrain();
    PB.blast = hook;
    return { heard, second: hexes[1], first: hexes[0], skip: PB.skip };
  });
  ok(sk.heard.length === 1 && sk.heard[0] === sk.second && !sk.skip, 'Skip passes over the phase that was playing and stops there: ' + JSON.stringify(sk));
  // THE BIG BLAST IS SOLID (the owner: "invisible to solid ... about a 2, and we need a 7"): full strength while it spreads, a fade only after
  const sol = await page.evaluate(() => ({ a1: blastPieces({ style: 'big', n: 1, t: 0.3, seed: 1 })[0].a, a2: blastPieces({ style: 'big', n: 1, t: 0.9, seed: 1 })[0].a }));
  ok(sol.a1 >= 0.95 && sol.a2 < 0.4, 'a big blast holds full strength through its first part and fades after: ' + JSON.stringify(sol));
  // THE CAMERA'S FOLLOWING IS TWO SETTINGS (the owner: turning it off to watch a bot game also turned it off in his own games)
  const fol = await page.evaluate(() => { const w0 = PB.watch; PB.watch = true; pbSetFollow('watch', false); const a = pbFollows(); PB.watch = false; const b = pbFollows(); PB.watch = true; pbSetFollow('watch', true); const c = pbFollows(); PB.watch = w0; return { a, b, c, menu: /data-v="watch"/.test(camRow()) && /data-v="live"/.test(camRow()) }; });
  ok(fol.a === false && fol.b === true && fol.c === true && fol.menu, 'watching and own games follow the camera separately, both in the Menu: ' + JSON.stringify(fol));
  const r = await page.evaluate(() => ({ seen: window.__seen, phase: S.phaseText, log: S.log.length, follow: pbFollows(), speed: PB.speed, footstep: 'footstep' in PB, sound: 'attackSound' in PB }));
  ok(r.seen.bar, 'the playback bar shows while the bots play');
  const most = Math.max(...Object.values(r.seen.hexes).map((h) => h.length));
  ok(most >= 5, 'a unit is seen moving hex by hex (most hexes one unit passed through: ' + most + ')');
  ok(r.seen.line && r.seen.lineGrew, 'an attack line is drawn and grows toward its target');
  ok(r.seen.card >= 1, 'the unit card lists the weapons of an attack (' + r.seen.card + ' rows at most)');
  ok(r.seen.cards >= 3 && r.seen.bare === 0, 'every attack shown lists its weapons (' + r.seen.cards + ' attacks seen, ' + r.seen.bare + ' with none)');
  ok(r.seen.holds >= 1, 'a unit that holds fire gets its turn in the declarations (' + r.seen.holds + ' seen)');
  ok(!!r.seen.route, 'a moved unit carries the path of its move');
  ok(!!r.seen.tmm, 'a moved unit shows its TMM on the placard in the movement phase');
  ok(!!r.seen.skills, 'every unit has its gunnery, piloting and MP (the unit card showed ?/?)');
  ok(r.seen.mine >= 2 && r.seen.mineParts, 'declared attack lines stay on the board with their numbers (' + (r.seen.mine || 0) + ' at most)');
  ok(!r.seen.mineInMove, 'the attack lines go when the next phase begins');
  ok(!!r.seen.sheet, 'every unit has its weapons, slot names, heat sinks and armour kind, as a player\'s page has them');
  ok(r.footstep && r.sound, 'the footstep and weapon sound hooks are there');
  ok(/Battle over/.test(r.phase) && r.log > 10, 'the battle ends and its log is shown: ' + r.phase);
  // THE SAME CARDS IN A REPLAY (2026-12-23): the record carries the pilots' skills and each step's MP; at first the cards there read "Pilot ? / ?, Move 0/0"
  await page.evaluate(() => localStorage.setItem('bm_replay', JSON.stringify({ record: S.end.replay, setup: S.setup || null, orders: S.end.orders || null, seed: S.end.seed })));
  await page.goto(`http://127.0.0.1:${PORT}/play.html?view=top&replay=1`); await page.waitForFunction(() => document.body.classList.contains('tt-replay') && document.querySelectorAll('.wing .tcard').length === 4, null, { timeout: 30000 });
  await page.click('[data-tt="bigback"]'); await page.waitForTimeout(200);
  const rp = await page.evaluate(() => [...document.querySelectorAll('.wing .tcard .kvw')].map((e) => e.textContent.replace(/\s+/g, ' ').trim()));
  ok(rp.length === 4 && rp.every((t) => /Pilot4 \/ 5/.test(t) && /Move[1-9]\d*\/[1-9]/.test(t)), 'a replay\'s unit cards have the pilot\'s skills and the MP of the step shown: ' + JSON.stringify(rp));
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
        d = tempfile.mkdtemp(); js = os.path.join(d, "w.js"); open(js, "w").write(NODE)
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        q = subprocess.run(["node", js, str(port), json.dumps(SETUP)], capture_output=True, text=True, env=env, timeout=400)
        print(q.stdout.strip()); print(q.stderr.strip()[-600:])
        return 0 if q.returncode == 0 and "FAIL" not in q.stdout else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
