"""
tests/check_web_rec.py - THE REC LAYER ON REAL BATTLES (tt_layer.js): looking back, changing an action, and thinking better of it.

    python tests/check_web_rec.py

The owner, 2026-12-23, reviewing a battle: "Picked a mech to change its firing plan.  Next target did not target any of the enemy units", and "I think I got locked
into a truncated timeline despite not commiting to a modify plan". Real battles are played in the browser build (the engine there takes one query at a time, which
is what refused the targets), at phone and desktop size, and Meddle is pressed on a shot of
  1. a game still being played, 2. a battle that is over, 3. a battle that was only watched, 4. a replay, 5. a bot battle being watched, before it is over.
Each time: the first screen has a shot at every enemy it lists, Next target steps through them, the bars still show the whole battle, another action of it can be
picked, and closing REC goes back to the battle as it was (another saved game in this browser is left alone).
BLD_SHOTS=dir (the public check run sets it) saves pictures of the page as rec_<size>_<what>.jpg.
Needs node + Playwright + the built web_lab/. Exit 0 = pass, 77 = skipped.
"""
import http.server, json, os, shutil, subprocess, sys, tempfile, threading

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(REPO, "tests"))
from check_web_play import Isolated, WEB, free_port  # noqa: E402  (the same server as the play page's check: the headers a real host sends)

RED = [{"unit": "Atlas AS7-K.mtf", "gunnery": 4, "piloting": 5}, {"unit": "Griffin GRF-1N.mtf", "gunnery": 4, "piloting": 5}]
BLUE = [{"unit": "Awesome AWS-8Q.mtf", "gunnery": 4, "piloting": 5}, {"unit": "Hunchback HBK-4G.mtf", "gunnery": 4, "piloting": 5}]
BASE = {"options": {}, "board": "16x17_Grassland_1.board", "battles": 1, "seed": 11, "max_turns": 5}
def setup(red, blue, watcher=False, **kw):
    teams = ([{"name": "Watcher", "bot": "human", "units": []}] if watcher else []) + [{"name": "Red", "colour": "#4b8fd8", "bot": red, "units": RED}, {"name": "Blue", "colour": "#d86a4b", "bot": blue, "units": BLUE}]
    return {**BASE, "teams": teams, **kw}
SETUPS = {"live": setup("human", "gladiator", max_turns=12), "over": setup("human", "gladiator"), "watch": setup("gladiator", "princess", True), "replay": setup("gladiator", "princess")}

NODE = r"""
const { chromium } = require('playwright');
const [,, base, setupFile, SIZE] = process.argv, SETUPS = JSON.parse(require('fs').readFileSync(setupFile, 'utf8')), PHONE = SIZE === 'phone';
const out = []; const ok = (c, m) => out.push((c ? 'PASS ' : 'FAIL ') + SIZE + ': ' + m);
const POLICY = (r) => { const k = r.kind;
  if (k === "deploy") return { hex: r.hexes[0], facing: "S" };
  if (k === "move_order" || k === "fire_order") return { unit: r.candidates[0] };
  if (k === "movement") { let best = null; for (const o of r.options) { const key = (o.mode === "Run" ? 1e6 : 0) + o.mp; if (!best || key > best.key) best = { key, o }; } return best ? { hex: best.o.hex, facing: best.o.facing, mode: best.o.mode } : { stay: true }; }
  if (k === "target") return { target: r.secondary ? null : r.enemies[0].id };
  if (k === "declaration") return { weapons: r.weapons.filter((w) => w.in_range && !w.needs_twist).map((w) => w.id) };
  if (k === "stand_up") return { stand: true };
  if (k === "boost" || k === "jump_boost") return { use: false };
  if (k === "spot" || k === "tag") return { target: null };
  if (k === "end_phase") return {};
  return { kind: r.kinds[0].kind }; };
(async () => {
  const b = await chromium.launch(), ctx = await b.newContext({ bypassCSP: true, viewport: PHONE ? { width: 390, height: 780 } : { width: 1280, height: 800 }, deviceScaleFactor: PHONE ? 2 : 1 });
  const page = await ctx.newPage(), errs = []; page.on('pageerror', (e) => errs.push(String(e) + ' @ ' + String(e.stack).split('\n').slice(1, 3).join(' < ')));
  const shot = async (n) => { if (process.env.BLD_SHOTS) await page.screenshot({ path: `${process.env.BLD_SHOTS}/rec_${SIZE}_${n}.jpg`, type: 'jpeg', quality: 82 }).catch(() => {}); };
  const waitQ = (b4) => page.waitForFunction((b) => window.__bm && ((window.__bm.req && window.__bm.seq !== b) || window.__bm.over), b4, { timeout: 120000 });
  const stepOnce = async () => { await waitQ(-1); const b4 = await page.evaluate((src) => { if (__bm.over) return null; const s = __bm.seq; send(eval(src)(__bm.req)); return s; }, '(' + POLICY.toString() + ')'); if (b4 != null) await waitQ(b4); return b4 != null; };
  const start = async (name) => { await page.goto(base + '/index.html'); await page.evaluate((s) => { for (const k of ['bm_save', 'bm_try', 'bm_replay']) localStorage.removeItem(k); sessionStorage.removeItem('bm_from'); localStorage.setItem('bm_view', 'top'); localStorage.setItem('bm_play_setup', JSON.stringify(s)); }, SETUPS[name]); await page.goto(base + '/play.html?view=top'); await page.waitForFunction(() => typeof send === 'function' && window.__bm); };
  const closeRep = async () => { if (await page.evaluate(() => repOpen())) await page.locator('[data-act="report-close"]').first().click(); };
  const recOpen = () => page.waitForFunction(() => typeof TT !== 'undefined' && TT.isOpen() && TT._st.steps.length > 0, null, { timeout: 60000 });
  // the bars moved to a step as a hand would (their input events)
  const goTo = (i) => page.evaluate((i) => { const q = TT.placeOf(i); for (const [id, v] of [['tt-a', q.ti], ['tt-p', q.pi], ['tt-b', q.si]]) { const e = document.getElementById(id); e.value = v; e.dispatchEvent(new Event('input', { bubbles: true })); if (typeof redrawNow === 'function') redrawNow(); } }, i);
  const rec = () => page.evaluate(() => { const st = TT._st, L = st.steps[st.steps.length - 1]; return { n: st.steps.length, last: L && L.turn, turns: st.turns.length }; });
  // a shot by the second enemy unit to fire in the second turn or later: the unit whose plan is changed
  const pick = (w) => page.evaluate((w) => { const f = TT._st.steps.map((s, i) => [s, i]).filter(([s]) => s.k === 'fire' && s.unit && s.target && s.turn >= 2); const q = f[Math.min(w, f.length - 1)]; return q && { i: q[1], unit: q[0].unit, target: q[0].target, turn: q[0].turn }; }, w);
  const changeIt = async (tag, name, whole) => {
    const p = await pick(1); await goTo(p.i); await page.waitForTimeout(400); await shot(tag + '_past');
    await page.locator('#tt-strip [data-tt="meddle"]:not([disabled])').click();
    await page.waitForURL(/resume=try/, { timeout: 30000 });
    await page.waitForFunction(() => window.__bm && __bm.req && SAVE.candidate, null, { timeout: 120000 }); await recOpen(); await page.waitForTimeout(1500); await shot(tag + '_modify');
    const see = () => page.evaluate(() => { const F = S.fire, r = S.req || {}; return { kind: r.kind, unit: (S.units.find((u) => u.id === r.unit) || {}).name, enemies: (r.enemies || []).length, seen: F ? r.enemies.filter((e) => F.pvt.has(e.id)).length : 0, panel: repOpen(), at: F && F.tcur, aims: F && (S.units.find((u) => u.id === F.tcur) || {}).name, rows: S.decl ? S.decl.rows.length : 0 }; });
    const a = await see(); ok(a.kind === 'target' && a.unit === p.unit && a.aims === p.target, `${name}: Meddle opens on that unit's own firing plan, at the target it had: ` + JSON.stringify([p, a]));
    ok(a.enemies > 1 && a.seen === a.enemies && !a.panel, `${name}: its targets are ready at once (no aiming at the ground first), and no panel lies over them: ` + JSON.stringify(a));
    const seen = [a.at]; let rows = a.rows; for (let k = 0; k < a.enemies; k++) { await page.locator('[data-act="nexttarget"]').first().click({ timeout: 4000 }).catch(() => {}); await page.waitForTimeout(250); const q = await see(); seen.push(q.at); rows = Math.max(rows, q.rows); }
    ok(new Set(seen).size === a.enemies && rows > 0, `${name}: Next target steps through every enemy, with the weapons that can shoot: ` + JSON.stringify([seen, rows]));
    const w2 = await rec(); ok(w2.n === whole.n && w2.last === whole.last, `${name}: the bars still show the whole battle: ` + JSON.stringify([whole, w2]));
    // a look at the end of it, and back to the plan
    await goTo(w2.n - 1); await page.waitForTimeout(300); await shot(tag + '_modify_look'); ok(await page.evaluate(() => TT.past() && S.req && S.req.kind === 'target'), `${name}: the bars move over the battle's last action while the plan waits`);
    await page.evaluate(() => { const a = document.getElementById('tt-a'); a.value = a.max; a.dispatchEvent(new Event('input', { bubbles: true })); });
    ok(await page.evaluate(() => !TT.past() && !!S.fire), `${name}: the end of the bar is the plan again`);
    return p;
  };
  const changeAnother = async (name, whole) => {   // a second thought: another action of the same battle, straight from the plan that was not kept
    const q = await pick(2); await goTo(q.i); await page.waitForTimeout(300); await Promise.all([page.waitForNavigation({ timeout: 30000 }), page.locator('#tt-strip [data-tt="meddle"]:not([disabled])').click()]);
    await page.waitForFunction(() => window.__bm && __bm.req && SAVE.candidate, null, { timeout: 120000 }); await recOpen(); await page.waitForTimeout(800);
    const r = await page.evaluate(() => ({ unit: (S.units.find((u) => u.id === S.req.unit) || {}).name, branches: SAVE.events.filter((e) => e.branch).length })), w = await rec();
    ok(r.unit === q.unit && r.branches === 1 && w.n === whole.n, `${name}: another action can be picked instead, still from the whole battle: ` + JSON.stringify([q, r, w]));
  };
  // THE LINES: the report and REC's Log tell the battle one line per event, in order; Details opens that event's own rolls under it; a tap on a line goes to it
  const lines = async (tag, name) => {
    const a = await page.evaluate(() => { const L = S.log, E = eventsOf(L), seen = new Set(E.flatMap((e) => e.at)), kept = (l) => l.trim() && !/Movement select|Firing order|fires in order|back for the Physical/.test(l);
      return { lost: L.filter((l, i) => kept(l) && !seen.has(i)).slice(0, 3), n: E.length, bad: E.filter((e) => /undefined|NaN|null/.test(eventText(e))).length }; });
    ok(!a.lost.length && !a.bad && a.n > 20, `${name}: every line of the log belongs to an event: ` + JSON.stringify(a));
    await page.locator('#tt-tabs [data-tt-tab="report"]').click();
    const b = await page.evaluate(() => { const T = (q) => [...document.querySelectorAll(q)].map((e) => e.innerText.replace(/\s+/g, ' ').trim()); return { rep: T('#rbody .ev .evt'), log: T('#tt-list .ev .evt'), think: /score \d|utility|Princess \(/.test(document.getElementById('rbody').innerText) }; });
    ok(b.rep.length > 20 && !b.think && ['runs|walks|cruises|flanks|jumps|stands', 'shoots at', 'is at \\d+ heat'].every((w) => b.rep.some((t) => new RegExp(w).test(t))), `${name}: the report reads as lines: ` + JSON.stringify([b.rep.length, b.rep.slice(0, 9)]));
    await page.locator('#tt-tabs [data-tt-tab="log"]').click();
    const k = await page.evaluate(() => TT._st.evs.findIndex((e) => e.k === 'fire' && e.lines.some((l) => /-> HIT/.test(l)))); const row = page.locator(`#tt-list [data-tt-go="${k}"]`);
    await row.locator('.evt').click(); await page.waitForTimeout(300);
    const c = await page.evaluate((k) => ({ cur: (document.querySelector('#tt-list .ev.cur') || { dataset: {} }).dataset.ttGo, at: TT._st.steps.indexOf(TT._st.steps[TT._st.evStep[k]]) >= 0 && TT.past() }), k); ok(+c.cur === k && c.at, `${name}: a tap on a line goes to it: ` + JSON.stringify([k, c]));
    await row.locator('[data-act="ev-details"]').click(); await page.waitForTimeout(200); await shot(tag + '_details');
    const d = await page.evaluate((k) => { const e = document.querySelector(`#tt-list [data-evd="rec:${k}"]`); return { open: !e.hidden, text: e.innerText.replace(/\s+/g, ' ').slice(0, 160), rolls: (e.innerText.match(/rolled \d+/g) || []).length, want: TT._st.evs[k].lines.filter((l) => /needs \d+.*rolled/.test(l)).length }; }, k);
    ok(d.open && d.rolls >= d.want && d.want > 0, `${name}: Details shows that event's rolls: ` + JSON.stringify(d));
    await row.locator('[data-act="ev-details"]').click(); ok(await page.evaluate((k) => document.querySelector(`#tt-list [data-evd="rec:${k}"]`).hidden, k), `${name}: Details closes again`);
    const f = await page.evaluate(() => [...document.querySelectorAll('#tt-list .evf')].map((e) => e.innerText).reduce((o, t) => { o[t] = (o[t] || 0) + 1; return o; }, {}));
    const want = await page.evaluate(() => ({ struct: S.log.some((l) => /applied to structure \[[^\]]+\] \((\d+) -> (?!\1)/.test(l)), crit: S.log.some((l) => /Criticals: .+ hit\./.test(l)) }));
    const K = Object.keys(f), gone = K.some((t) => / destroyed$/.test(t));   // a destroyed location stands in for its own critical hits and structure damage
    ok((K.some((t) => /^Structure/.test(t)) || (want.struct && gone)) === want.struct && (K.some((t) => /^Critical/.test(t)) || (want.crit && gone)) === want.crit, `${name}: the lines are flagged: ` + JSON.stringify([f, want]));
    // a flag is as wide as its words ("Critical" used to run across the line: its class had another meaning on this page)
    const wide = await page.evaluate(() => [...document.querySelectorAll('#tt-list .evf')].filter((e) => getComputedStyle(e).display !== 'inline-block' || e.offsetWidth > 14 + e.innerText.length * 9).map((e) => [e.innerText, e.offsetWidth]).slice(0, 3)); ok(!wide.length, `${name}: every flag is as wide as its words: ` + JSON.stringify(wide));
  };
  // THE FLAGS' RULES, on lines as the engine writes them (the owner, 2026-12-23: "Only show new events.  A location destroyed event would override the critical events in that
  // location."; "can also use an xN multiplier"), and A MISS SHOWS NO OTHER SHOT'S DAMAGE
  const rules = async () => {
    const r = await page.evaluate(() => {
      const hit = (loc) => [`      Hit location roll 7 (front table): ${loc}.`, `5 damage (MISSILE) incoming to ${loc} (armor).`], struct = (a, b) => `  [STANDARD/MISSILE] 0 armor pts destroyed at armor (0 -> 0 remaining). ${a - b} damage applied to structure [STANDARD] (${a} -> ${b}/12 remaining).`;
      const crit = (loc, w) => [`    1/1 Criticals: ${w} hit.`, `      Current crit slots in ${loc}: ['DESTROYED']`], F = (lines, k, u) => eventFlags({ k: k || 'fire', u: u || 'Red 1', o: 'Blue 1', lines }).map(([, w, u]) => (u ? u + ': ' : '') + w).join('; ');
      const boom = ["    IS Ammo AC/20 destroyed at Left Torso - EXPLOSION (40 dmg)! Pilot takes 1 hit (1/6).", '    Explosion reaches Left Torso. No CASE present - 20 damage to structure.', '    5 structure damage taken (0/12 remaining).', '    Left Torso DESTROYED! (explosion)', '  Left Arm also destroyed (side torso rule).'];
      const head = [...hit('Head'), '      Head hit - pilot takes 1 hit (2/6), regardless of armor.'];
      const rep = (rolls, res) => { const d = document.createElement('div'); d.innerHTML = reportHtmlRaw(['  [Ranged] Red 1 -> Blue 1: range 5, base TN 6 (G gunnery skill 4); firing []', ...rolls, ...res]); return [...d.children].map((c) => (c.className === 'rr' ? 'damage' : /rs (hit|miss)/.test(c.className) ? c.className.slice(3) : '')).filter(Boolean).join(); };
      const lrm = ['  [Resolve] Red 1 -> Blue 1: LRM 20', '    LRM 20 hit: cluster roll 6 on the 20-column table -> 12 connect (12 dmg).', ...hit('Right Arm')], M = '    LRM 20: needs 9 (G gunnery skill 4), rolled 3 -> miss', H = '    LRM 20: needs 9 (G gunnery skill 4), rolled 10 -> HIT';
      return { two: F([...hit('Left Arm'), struct(9, 4), ...crit('Left Arm', 'Shoulder'), ...hit('Left Arm'), struct(4, 1), ...crit('Left Arm', 'Upper Arm Actuator')]),
        gone: F([...hit('Left Arm'), struct(9, 4), ...crit('Left Arm', 'Shoulder'), ...hit('Right Leg'), struct(9, 4), ...crit('Right Leg', 'Hip'), ...hit('Left Arm'), struct(4, 0), '  Left Arm DESTROYED!']),
        boom: F([...hit('Left Torso'), struct(9, 5), ...crit('Left Torso', 'IS Ammo AC/20 slot'), ...boom]), head: F([...head, ...head, ...head]), fall: F(['FALL (hexes fallen: 0): Blue 1 takes 5 falling damage', '  Seatbelt check: needs 5. Rolled 4. FAILED - pilot takes 1 hit (1/6).'], 'psr', 'Blue 1'), none: F(hit('Left Arm')),
        charge: F(["    Charge: 5 to Blue 1's Center Torso.", '5 damage (PHYSICAL) incoming to Center Torso (armor).', struct(9, 4), "    Charge (attacker): 5 to Red 1's Right Leg.", '5 damage (PHYSICAL) incoming to Right Leg (armor).', struct(9, 4)], 'phys'),
        missFirst: rep([M, H], lrm), hitFirst: rep([H, M], lrm), homing: rep(['    Arrow IV: needs 9 (G gunnery skill 4), rolled 3 -> miss', M, H], ['  [Resolve] Red 1 -> Blue 1: Arrow IV', "    Arrow IV homing missile misses (rolled 3): it strikes Blue 1's hex for 5 area-effect damage.", ...hit('Left Leg'), ...lrm]) };
    });
    ok(r.two === 'Critical x2; Structure', 'flags: the same thing twice is one flag with a count: ' + r.two); ok(r.gone === 'Left Arm destroyed; Critical; Structure', 'flags: a destroyed location stands in for its own criticals and structure damage, not for another location\'s: ' + r.gone);
    ok(r.boom === 'Ammo explosion; Left Torso destroyed; Pilot hit', 'flags: an explosion that destroys the location: ' + r.boom); ok(r.head === 'Head hit x3', 'flags: three head hits are one flag: ' + r.head); ok(r.fall === 'Pilot hit' && r.none === '', 'flags: a fall that hurts the pilot, and a hit with nothing to flag: ' + JSON.stringify([r.fall, r.none]));
    ok(r.charge === 'Structure; Red 1: Structure', 'flags: a charge hurts both, and the attacker\'s flag says so: ' + r.charge);
    ok(r.missFirst === 'miss,hit,damage' && r.hitFirst === 'hit,damage,miss' && r.homing === 'miss,damage,miss,hit,damage', 'a missed missile rack shows no damage, the rack that hit shows its own, and a homing miss what it did to the hex: ' + JSON.stringify([r.missFirst, r.hitFirst, r.homing]));
  };
  // a move: who moves is the team's own choice, so the page picks the unit whose line it was, and its move is on the map at once
  const changeMove = async (name) => {
    const q = await page.evaluate(() => { const i = TT._st.steps.findIndex((s) => s.k === 'move' && s.turn >= 2 && s.unit); return { i, unit: TT._st.steps[i].unit }; }); await goTo(q.i); await page.waitForTimeout(300);
    await Promise.all([page.waitForNavigation({ timeout: 30000 }), page.locator('#tt-strip [data-tt="meddle"]:not([disabled])').click()]);
    await page.waitForFunction(() => window.__bm && __bm.req && SAVE.candidate && S.mv, null, { timeout: 120000 }); const r = await page.evaluate(() => ({ kind: S.req.kind, unit: (S.units.find((u) => u.id === (S.req.unit ?? S.sel)) || {}).name, view: !!S.mv }));
    ok(/^move/.test(r.kind) && r.unit === q.unit && r.view, `${name}: Meddle on a move opens on that unit's move: ` + JSON.stringify([q, r]));
  };
  // THE THREE BARS and PLAY: turn, phase, event; Play goes on from the event on show by itself, a touch of a bar stops it
  const bars = async (tag, name) => {
    const set = (id, v) => page.evaluate(([id, v]) => { const e = document.getElementById(id); e.value = v; e.dispatchEvent(new Event('input', { bubbles: true })); if (typeof redrawNow === 'function') redrawNow(); return document.getElementById('tt-read').innerText.replace(/\s+/g, ' '); }, [id, v]);
    const seen = [await set('tt-a', 2)]; const n = await page.evaluate(() => +document.getElementById('tt-p').max); for (let k = 1; k <= n; k++) seen.push(await set('tt-p', k));
    ok(n >= 2 && new Set(seen).size === seen.length && seen.every((t) => /Turn 2/.test(t)), `${name}: the phase bar goes from phase to phase of the turn: ` + JSON.stringify(seen));
    await set('tt-p', 0); const p0 = await page.evaluate(() => document.querySelector('#tt-list .ev.cur').dataset.ttGo); await page.locator('#tt-strip [data-tt="play"]').click(); await page.waitForTimeout(4500); await shot(tag + '_playing');
    const p1 = await page.evaluate(() => document.querySelector('#tt-list .ev.cur').dataset.ttGo); await set('tt-b', 0); const p2 = await page.evaluate(() => document.querySelector('#tt-list .ev.cur').dataset.ttGo); await page.waitForTimeout(2500); const p3 = await page.evaluate(() => document.querySelector('#tt-list .ev.cur').dataset.ttGo);
    ok(+p1 > +p0 + 1 && p3 === p2, `${name}: Play moves the timeline along, and a touch of a bar stops it: ` + JSON.stringify([p0, p1, p2, p3]));
    await page.locator('#tt-strip [data-tt="live"]').click(); ok(await page.evaluate(() => !TT.past()), `${name}: Live is the end`);
  };
  // a finished battle that ran to its turn limit plays its barrage first: wait for the card
  const quiet = () => page.waitForFunction(() => typeof PB !== 'undefined' && !PB.busy && /Battle over|No (saved )?game/.test(document.getElementById('ask').textContent), null, { timeout: 120000 }).catch(() => {});
  const recBtn = async () => { await closeRep(); await page.locator('[data-act="rec"]').first().click(); };
  const part = async (name, f) => { try { await f(); } catch (e) { ok(false, `${name}: played through: ` + String(e).slice(0, 500)); await shot(name.replace(/\W+/g, '_') + '_stopped'); } };
  await part('a game being played', async () => {
    // 1. a game still being played
    await start('live'); await rules(); for (let i = 0; i < 60; i++) { if (!(await stepOnce())) break; if (await page.evaluate(() => __bm.req && __bm.req.kind === 'move_order' && S.log.some((l) => /=== TURN 4/.test(l)))) break; }
    await closeRep(); await page.waitForTimeout(600); await shot('live');
    const l0 = await page.evaluate(() => ({ kind: __bm.req.kind, save: JSON.parse(localStorage.getItem('bm_save')).orders.events.length })); await recBtn(); await recOpen(); const lw = await rec(); await lines('live', 'a game being played'); await bars('live', 'a game being played');
    await changeIt('live', 'a game being played', lw); await changeAnother('a game being played', lw); await changeMove('a game being played');
    await recBtn(); await page.waitForURL(/resume=1|play\.html$/, { timeout: 30000 }); await page.waitForFunction(() => window.__bm && __bm.req && !SAVE.candidate, null, { timeout: 120000 });
    const l1 = await page.evaluate(() => ({ kind: __bm.req.kind, save: JSON.parse(localStorage.getItem('bm_save')).orders.events.length })); await recBtn(); await recOpen();
    ok(l1.kind === l0.kind && l1.save === l0.save && (await rec()).n === lw.n, 'a game being played: closing REC goes back to it as it was: ' + JSON.stringify([l0, l1]));
  });
    // 2 and 3. a battle that is over: played, and watched
  for (const [n, name] of [['over', 'a finished battle'], ['watch', 'a watched battle']]) await part(name, async () => {
      await start(n); while (await stepOnce()); await quiet(); await page.waitForTimeout(500); await shot(n + '_end'); await closeRep();
      const e0 = await page.evaluate(() => ({ end: document.getElementById('ask').innerText.split('.')[0], units: JSON.stringify([S.units.map((u) => [u.name, u.hex, u.destroyed]), [...document.querySelectorAll('.echip b')].map((e) => e.innerText)]) }));
      await page.locator('#ask [data-act="rec"]').click(); await recOpen(); const w = await rec();
      await lines(n, name); await changeIt(n, name, w); if (n === 'over') await changeAnother(name, w);
      await recBtn(); await page.waitForFunction(() => window.__bm && !SAVE.candidate && (__bm.over || /No (saved )?game/.test(document.getElementById('ask').innerText)), null, { timeout: 120000 }).catch(() => {}); await quiet(); await page.waitForTimeout(600); await shot(n + '_back');
      const e1 = await page.evaluate(() => ({ end: document.getElementById('ask').innerText.split('.')[0], units: JSON.stringify([S.units.map((u) => [u.name, u.hex, u.destroyed]), [...document.querySelectorAll('.echip b')].map((e) => e.innerText)]), over: S.over }));
      ok(e1.over && e1.end === e0.end && e1.units === e0.units, `${name}: closing REC goes back to its end, the damage with it: ` + JSON.stringify([e0.end, e1.end, e0.units === e1.units ? '' : [e0.units, e1.units]]));
      if (e1.over) { await closeRep(); await page.locator('#ask [data-act="rec"]').click(); await recOpen(); ok((await rec()).n === w.n, `${name}: and REC has all of it again: ` + JSON.stringify([w, await rec()])); }
  });
  await part('a replay', async () => {
    // 4. a replay, with another game waiting in this browser
    await start('replay'); await page.goto(base + '/index.html'); await page.waitForFunction(() => window.LAB_WASM && window.crossOriginIsolated, null, { timeout: 60000 });
    await page.evaluate(async (s) => { localStorage.removeItem('bm_play_setup'); const r = await LAB_WASM.api('history', { setup: s, seed: 11, sim: 1 }); localStorage.setItem('bm_replay', JSON.stringify({ record: r, setup: s, orders: null, seed: r.seed })); localStorage.setItem('bm_save', '{"another":"game"}'); }, SETUPS.replay);
    await page.goto(base + '/play.html?replay=1&view=top'); await recOpen(); const rw = await rec(); await shot('replay'); await lines('replay', 'a replay'); await bars('replay', 'a replay'); await changeIt('replay', 'a replay', rw); await changeAnother('a replay', rw);
    await recBtn(); await page.waitForURL(/index\.html/, { timeout: 30000 }).catch(() => {});
    await page.waitForFunction(() => { const f = document.getElementById('replay-frame'); try { return f.contentWindow.eval('TT._st.steps.length') > 0; } catch (e) { return false; } }, null, { timeout: 90000 }).catch(() => {});
    const rb = await page.evaluate(() => { const f = document.getElementById('replay-frame'); let n = 0; try { n = f.contentWindow.eval('TT._st.steps.length'); } catch (e) { n = 0; } return { n, save: localStorage.getItem('bm_save') }; });
    ok(rb.n === rw.n && rb.save === '{"another":"game"}', 'a replay: closing REC goes back to the replay, and the other saved game is left alone: ' + JSON.stringify([rw, rb]));
  });
  await part('a battle being watched', async () => {
    // 5. a bot battle while the bots still play: REC opens at once, on what has been shown so far; the battle waits, and goes on when REC is closed; Meddle works in it too
    await page.evaluate(() => { localStorage.setItem('bm_playback', '1'); localStorage.setItem('bm_pbspeed', '4'); }); await start('watch');
    const until = (t) => page.waitForFunction((t) => PB.watch && PB.busy && S.log.some((l) => l.includes('=== TURN ' + t)) && PB.anim, t, { timeout: 120000 }), n = () => page.evaluate(() => PB.hist.length);
    await until(3); const t0 = Date.now(); await recBtn(); await recOpen(); const took = Date.now() - t0, w = await rec(), n0 = await n(); await page.waitForTimeout(1500); await shot('watching');
    const s = await page.evaluate(() => ({ over: S.over, live: !TT.past(), rows: document.querySelectorAll('#tt-list .ev').length, bar: getComputedStyle(document.getElementById('pbbar')).display, turn: S.log.map((l) => +(/=== TURN (\d+)/.exec(l) || [])[1]).filter(Boolean).pop() }));
    ok(took < 3000 && w.n > 5 && s.rows > 20 && s.live && !s.over && s.bar === 'none' && w.last <= s.turn, 'a battle being watched: REC opens at once, on what has been shown: ' + JSON.stringify([took, w, s])); ok((await n()) === n0, 'a battle being watched: it waits while REC is open: ' + n0);
    await lines('watching', 'a battle being watched'); await recBtn(); await page.waitForFunction((n0) => PB.hist.length > n0 + 2, n0, { timeout: 30000 }); ok(!(await page.evaluate(() => TT.isOpen())), 'a battle being watched: it goes on when REC is closed');
    await recBtn(); await recOpen(); const w2 = await rec(), seen = await n(); ok(w2.n > w.n, 'a battle being watched: opened again, REC has what came since: ' + JSON.stringify([w, w2])); await changeIt('watching', 'a battle being watched', w2);
    await recBtn(); await page.waitForFunction((seen) => window.PB !== null && typeof PB !== 'undefined' && PB.watch && !SAVE.candidate && PB.hist.length >= seen, seen, { timeout: 60000 }).catch(() => {}); await shot('watching_back');
    const e = await page.evaluate(() => ({ watch: PB.watch, n: PB.hist.length, over: !!S.over, save: localStorage.getItem('bm_try') })); ok(e.watch && e.n >= seen && !e.save, 'a battle being watched: closing REC goes back to it, where it was: ' + JSON.stringify([seen, e]));
    await page.evaluate(() => localStorage.removeItem('bm_playback'));
  });
  ok(!errs.length, 'no page error: ' + errs.slice(0, 3).join(' | '));
  console.log(out.join('\n')); await b.close();
})();
"""


def main():
    if not shutil.which("node"):
        print("SKIP: node is needed"); return 77
    node_path = subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()
    if not os.path.isdir(os.path.join(node_path, "playwright")):
        print("SKIP: Playwright is not installed"); return 77
    if not os.path.exists(os.path.join(WEB, "battlerom.wasm")):
        subprocess.check_call([sys.executable, os.path.join(REPO, "tools", "build_web_lab.py")])
    port = free_port()
    httpd = http.server.ThreadingHTTPServer(("127.0.0.1", port), lambda *a, **kw: Isolated(*a, directory=WEB, **kw))
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    bad = 0
    with tempfile.TemporaryDirectory() as tmp:
        sf, nf = os.path.join(tmp, "setups.json"), os.path.join(tmp, "rec.js")
        json.dump(SETUPS, open(sf, "w")); open(nf, "w").write(NODE)
        runs = [(size, subprocess.Popen(["node", nf, f"http://127.0.0.1:{port}", sf, size], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env={**os.environ, "NODE_PATH": node_path})) for size in ("phone", "desktop")]
        for size, p in runs:
            o, e = p.communicate(timeout=900); print(o.strip())
            if p.returncode or "FAIL" in o or "PASS" not in o:
                bad += 1; print(e[-1500:])
    httpd.shutdown()
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
