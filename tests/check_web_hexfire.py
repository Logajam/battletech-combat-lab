"""
tests/check_web_hexfire.py - A HEX AS A TARGET OF THE FIRE PHASE ON THE PLAY PAGE (P20, the owner 2026-12-03; Core pp.56, 64, 123, 182).

    python tests/check_web_hexfire.py

A person's Viking VKG-3A (an Arrow IV launcher and lasers) plays on the real play page in a phone-sized window. In the fire phase the
person taps an empty hex twice to target it, as they would an enemy (there is no separate "fire at a hex?" question any more): the
weapon rows are the hex's (to-hit numbers with the immobile -4, what a hit does to a hex). The Arrow IV goes at a far hex (the primary
target), the lasers at a near one (a secondary target, split fire), and Fire! sends both declarations. The log shows each shot rolled,
the Arrow IV round bursting or scattering, and a laser that hits doing nothing ("the ground does not care") with no damage printed.
Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
"""
import json, os, shutil, socket, subprocess, sys, tempfile, urllib.request

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")

VIKING = open(os.path.join(ENGINE, "fixtures", "_mtf", "meks", "3060u", "Viking VKG-3A.mtf"), encoding="utf-8").read()
SETUP = {"teams": [
    {"name": "Red", "colour": "#4b8fd8", "bot": "human", "units": [{"unit": "Viking VKG-3A", "mtf_text": VIKING, "gunnery": 4, "piloting": 5}]},
    {"name": "Blue", "colour": "#d86a4b", "bot": "gladiator", "units": [{"unit": "Hunchback HBK-4G.mtf", "gunnery": 4, "piloting": 5}]}],
    "options": {"DEPLOYMENT_PLACED": True}, "board": "16x17_Grassland_1.board", "battles": 1, "seed": 11, "max_turns": 100}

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
    if (k === 'hex_fire') break;
    if (k === 'target') { got = true; break; }
    if (k === 'deploy') { await page.locator('[data-deploy]').first().dispatchEvent('click'); await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(300); continue; }
    if (k === 'movement' || k === 'move_order') {
      await page.waitForSelector('[data-reach]', { timeout: 20000 });
      const nreach = await page.locator('[data-reach]').count();
      // the farthest lit hex that is not a back-up-only hex (tapping one of those switches Back up on and the unit keeps its facing)
      for (let t = 1; t <= Math.min(nreach, 12); t++) { await page.locator('[data-reach]').nth(nreach - t).dispatchEvent('click'); await page.waitForTimeout(400); const bo = await page.evaluate(() => ({ on: S.backOn, way: S.way.length, dest: !!S.dest })); if (!bo.on) break;
        // The owner, 2026-12-07: a hex lit because the unit can back into it, tapped with Back up off, is gone to by backing up (it did nothing)
        ok(bo.way === 1 && bo.dest, 'tapping a hex only reachable by backing up switches Back up on and plans the move ' + JSON.stringify(bo)); await page.evaluate(() => { clearPlan(); redrawNow(); }); }
      // face into the board: the launcher's arc must have hexes in it (a unit deployed on the edge looks off the map)
      if (await page.locator('[data-arrow="S"]').count()) { await page.locator('[data-arrow="S"]').first().dispatchEvent('click'); await page.waitForTimeout(300); }
      await page.waitForSelector('[data-act="commit"]:not([disabled])'); await hold(); await page.waitForTimeout(500); continue;
    }
    if (k === 'spot' || k === 'tag') { await page.evaluate(() => send(window.__bm.req.kind === 'spot' ? { target: null } : { target: null })); await page.waitForTimeout(300); continue; }
    await page.waitForTimeout(400);
  }
  // KEEPER K7 begin (INTEGRATION__KEEPERS.md: never loosen; a change needs the owner)
  ok(got && (await kind()) !== 'hex_fire', 'no separate "fire at a hex?" question: the fire phase opens on the target question');
  // KEEPER K7 end
  if (got) {
    // an empty hex far out straight ahead (the Arrow IV's 7-17 hexes) and a near one, both in the forward arc
    const pick = await page.evaluate(() => {
      const me = unit(S.fire.unit), taken = new Set(S.units.filter((u) => u.hex && !u.destroyed).map((u) => u.hex)), dir = NB_OF[me.facing];
      const line = []; let cur = me.hex; for (let n = 0; n < 12; n++) { const nx = neighbours(cur)[dir]; if (!S.board.hexes[nx]) break; line.push(nx); cur = nx; }
      const far = line.slice(7).reverse().find((h) => !taken.has(h)), near = line.slice(1, 3).find((h) => !taken.has(h));
      return { far, near, facing: me.facing, len: line.length };
    });
    ok(pick.far && pick.near, 'hexes to target: ' + JSON.stringify(pick));
    const tapTwice = async (h) => { await page.evaluate((h) => hexTap(h), h); await page.waitForTimeout(100); await page.evaluate((h) => hexTap(h), h);
      await page.waitForFunction((h) => S.fire && S.fire.tcur === 'hex:' + h && S.decl && S.decl.req.hex_target === h, h, { timeout: 15000 }); };
    await tapTwice(pick.far);
    const rows = await page.evaluate(() => S.decl.rows.map((w) => ({ id: w.id, name: w.name, tn: w.tn, in: w.in_range, effect: w.effect })));
    const ar = rows.find((w) => /arrow/i.test(w.name));
    ok(ar && ar.in && ar.effect === 'area effect', 'the hex has weapon rows; the Arrow IV can fire at it: ' + JSON.stringify(ar));
    // the Arrow IV's bands for the rings: minimum 6, close shot to 17, the distant shot beyond (p.182), so the page can draw them
    const arr = await page.evaluate(() => { const w = S.decl.rows.find((x) => /arrow/i.test(x.name)); return w && w.ranges; });
    ok(arr && arr.min === 6 && arr.short === 17 && arr.long >= 18, 'the Arrow IV row carries range bands for the rings: ' + JSON.stringify(arr));
    // KEEPER K14 begin (INTEGRATION__KEEPERS.md: never loosen; a change needs the owner)
    // the Arrow IV selected: its two range edges are outlined on the map, the minimum range in red and the near range in green, and no others
    const rl = await page.evaluate(() => { const keep = S.decl.focus, was = [O.rings, O.cvd]; S.decl.focus = S.decl.rows.find((x) => /arrow/i.test(x.name)).id; O.rings = true; O.cvd = false;
      const g = el('g', {}, svg); drawRings(g); const c = [...g.querySelectorAll('path')].map((p) => p.getAttribute('stroke'));
      g.remove(); S.decl.focus = keep; [O.rings, O.cvd] = was; return { min: c.includes(MM_RANGE.min), near: c.includes(MM_RANGE.short), other: c.includes(MM_RANGE.medium) || c.includes(MM_RANGE.long) }; });
    ok(rl.min && rl.near && !rl.other, 'the selected Arrow IV shows its minimum and near range lines: ' + JSON.stringify(rl));
    // KEEPER K14 end
    // homing is a round for a hex too (p.190): it is listed beside the standard round, and its number is the flat 4+
    const hm = await page.evaluate(() => { const w = S.decl.rows.find((x) => /arrow/i.test(x.name)); return w && { modes: (w.modes || []).map((m) => m.label), mode: w.mode }; });
    ok(hm && hm.modes.includes('homing') && hm.modes.includes('standard'), 'the Arrow IV lists the homing round beside the standard one: ' + JSON.stringify(hm));
    const lz = rows.find((w) => /laser/i.test(w.name));
    ok(lz && lz.effect === 'none', 'a laser does nothing to a hex: ' + JSON.stringify(lz));
    await page.evaluate((ids) => { S.decl.sel = new Set(ids); syncAssign(); }, rows.filter((w) => /arrow/i.test(w.name) && w.in).map((w) => w.id));
    await tapTwice(pick.near);
    const near = await page.evaluate(() => S.decl.rows.filter((w) => /laser/i.test(w.name) && w.in_range).map((w) => w.id));
    ok(near.length > 0, 'lasers can fire at the near hex');
    await page.evaluate((ids) => { for (const id of ids) S.decl.sel.add(id); syncAssign(); }, near);
    await page.waitForTimeout(400);
    await page.evaluate(() => fireGo());
    await page.waitForFunction((h) => window.__bm.log.join('\n').includes('-> hex ' + h), pick.near, { timeout: 30000 }).catch(() => {});
    const log = await page.evaluate(() => window.__bm.log.join('\n'));
    ok(log.includes('-> hex ' + pick.far), 'the Arrow IV declaration on the far hex is in the log');
    ok(log.includes('-> hex ' + pick.near) && /secondary target/.test(log), 'the lasers at the near hex, a secondary target (+1)');
    ok(new RegExp('at hex ' + pick.far + '.*needs \\d+( \\(.*?\\))?, rolled \\d+').test(log), 'the Arrow IV shot was rolled');
    ok(/the shell bursts on|Missed by \d+: scatters/.test(log), 'the round burst on a hex or scattered');
    const laserLines = log.split('\n').filter((l) => /laser.* at hex /i.test(l));
    ok(laserLines.length > 0, 'the laser shots were rolled: ' + laserLines.length);
    if (/laser.* at hex .*HIT/i.test(log)) ok(/the ground does not care/.test(log), 'a laser that hits the ground does nothing');
    ok(!/hex .*\d+ damage to/i.test(log), 'no damage printed for the ground');
  }
  await page.waitForFunction(() => window.__bm.req && window.__bm.req.effects, null, { timeout: 60000 }).catch(() => {});
  // FIRE, MINES AND SMOKE ON THE MAP (the owner, 2026-12-03): the engine sends what lies on the board with every question; the flat map draws a
  // moving sprite for each (SVG animation), and the same set reaches the tabletop
  const eff = await page.evaluate(() => { const e = window.__bm.req && window.__bm.req.effects; return e ? Object.keys(e).join(',') : null; });
  ok(eff === 'fires,mines,smoke,sensors,pods', 'the question carries the board effects: ' + eff);
  // the ammunition loaded for each weapon reaches the unit's weapon list (the owner, 2026-12-03)
  const am = await page.evaluate(() => { const wl = (typeof S !== 'undefined' && S.wlist) || {}; const w = Object.values(wl).flat().find((x) => /Arrow/i.test(x.name) && x.ammo); return w ? JSON.stringify(w.ammo) : null; });
  ok(am && /munition/.test(am) && /"bins":\d/.test(am), 'the weapon list carries the ammunition loaded: ' + am);
  const sp = await page.evaluate(() => { const hs = Object.keys(S.board.hexes).slice(40, 43); MV.setEffects({ fires: [hs[0]], mines: [[hs[1], 3]], smoke: [[hs[2], 2]] });
    const L = svg.querySelectorAll('g')[1]; return { kids: MV.layers.fx.children.length, anims: MV.layers.fx.querySelectorAll('animate,animateTransform').length, text: MV.layers.fx.textContent }; });
  ok(sp.kids === 3 && sp.anims > 20, 'three sprites with animation on the flat map: ' + JSON.stringify(sp));
  ok(/15/.test(sp.text), 'the minefield shows its damage box (3 clusters x 5 = 15)');
  const zs = await page.evaluate(() => { const vis = (c) => [...MV.layers.fx.querySelectorAll(c)].some((e) => e.style.display !== 'none'); MV.setEffects({ mines: [[Object.keys(S.board.hexes)[41], 3]] }); MV.setDetail(); const a = [vis('.mine-det'), vis('.mine-sym')]; return { a, k: MV.k() }; });
  ok(zs.a[0] !== zs.a[1], 'a minefield shows either its detail or its hazard symbol, never both: ' + JSON.stringify(zs));
  await page.evaluate(() => MV.setEffects({ fires: [], mines: [], smoke: [] }));
  ok((await page.evaluate(() => MV.layers.fx.children.length)) === 0, 'the sprites go when the effects do');
  // KEEPER K5 begin (INTEGRATION__KEEPERS.md: never loosen; a change needs the owner)
  // THE HOMING QUESTION (Core p.190; Daniel, 2026-12-06): one question per round, each target a button in the question box, "n of m" and what is left
  const hq = await page.evaluate(() => {
    const us = S.units.filter((u) => u.hex).slice(0, 2); window.__sent = []; window.send = (a) => { window.__sent.push(a); };
    HANDLERS.homing({ kind: 'homing', unit: us[0].id, name: us[0].name, weapon: 'Arrow IV', number: 2, of: 3, candidates: [{ id: us[0].id, name: us[0].name, aim: 'mech', hex: us[0].hex, distance: 2 }, { id: us[1].id, name: us[1].name, aim: 'hex', hex: us[1].hex, distance: 5 }] });
    const box = document.getElementById('ask'), html = box.innerHTML, b = [...box.querySelectorAll('button[data-act="homing"]')];
    return { n: b.length, both: /2 of 3/.test(html) && /2 rounds? still to assign/.test(html), hex: /Hex /.test(b[1] ? b[1].textContent : ''), id: b[1] && +b[1].dataset.t };
  });
  ok(hq.n === 2 && hq.both && hq.hex, 'the homing question lists each target as a button, a designated hex as the hex, with the round number and what is left ' + JSON.stringify(hq));
  await page.click('#ask button[data-act="homing"]:nth-of-type(2)'); await page.waitForTimeout(100);
  const hs = await page.evaluate(() => window.__sent);
  ok(hs.length === 1 && hs[0].target === hq.id, 'a button answers with that target ' + JSON.stringify(hs));
  // KEEPER K5 end
  // the homing question holds the combat report back like the other fire questions (the owner, 2026-12-07: the report popped up before he could assign the round)
  const held = await page.evaluate(() => { const q0 = S.queue.length; S.queue.push({ l: "  [Ranged] test line", s: "ranged" }); const shown0 = S.shown.length; releaseLog("homing"); const r = { held: S.queue.length === q0 + 1 && S.shown.length === shown0 }; S.queue.pop(); return r; });
  ok(held.held, 'a homing question keeps the ranged-phase report queued ' + JSON.stringify(held));
  // the TAG step has a Next target button when there is more than one target, and the Move tab offers Back up while the unit is only being looked over (move_order)
  const tg = await page.evaluate(() => { const keep = [S.req, S.tag, S.mv]; S.req = { kind: "tag", unit: 0, candidates: [{ id: 0, name: "A", distance: 3 }, { id: 1, name: "B", distance: 5 }] }; S.tag = { sel: 0, aim: "mech" }; const html = ctx3Html(); [S.req, S.tag, S.mv] = keep; return /data-act="tagnext"/.test(html); });
  ok(tg, 'the TAG step offers a Next target button');
  // KEEPER K1 begin (INTEGRATION__KEEPERS.md: never loosen; a change needs the owner)
  // a BARE hex in the TAG step (Daniel, 2026-12-07): a tap on a listed hex picks it, Commit would send {hex}, a second tap puts it away; the held TAG report waits for the step to end
  const fh = await page.evaluate(() => { const keep = [S.req, S.tag], u = S.units.find((x) => x.hex) || S.units[0]; S.req = { kind: "tag", unit: u.id, candidates: [], hexes: [{ hex: "0505", tn: 6, weapon: "TAG" }] }; S.tag = { sel: null, aim: "mech" }; const t1 = tagTap("0505"), f1 = tagFree() && tagFree().hex, t2 = tagTap("0909"); tagTap("0505"); const f2 = tagFree(); S.queue.push({ l: "  [TAG] x", s: "tag" }); const n0 = S.queue.length; releaseLog("tag"); const held = S.queue.length === n0; releaseLog("spot"); const out = { t1, f1, t2, f2, held, freed: S.queue.length === 0 }; [S.req, S.tag] = keep; return out; });
  ok(fh.t1 && fh.f1 === "0505" && !fh.t2 && !fh.f2, 'a tap on a listed bare hex picks it for TAG, a tap elsewhere is not the TAG step\'s, a second tap puts it away ' + JSON.stringify(fh));
  ok(fh.held && fh.freed, 'the TAG report is held while TAG questions go on and released at the next kind of question ' + JSON.stringify(fh));
  // KEEPER K1 end
  // KEEPER K11 begin (INTEGRATION__KEEPERS.md: never loosen; a change needs the owner)
  // TWIST OR FLIP BEFORE TAG (Core p.53; Daniel, 2026-12-12): the TAG step draws a twist arrow per twist on offer and the curved arm-flip arrow; picking
  // one makes the step's targets that stance's and Commit carries its twist / flip; FLIP shows by a unit whose arms are reversed
  const tw = await page.evaluate(() => {
    const keep = [S.req, S.tag], u = S.units.find((x) => x.hex) || S.units[0], e = S.units.find((x) => x.hex && x.id !== u.id) || u;
    const r = { kind: "tag", unit: u.id, name: u.name, candidates: [], hexes: [], stances: [{ twist: 1, flip: false, candidates: [{ id: e.id, name: e.name, tn_mech: 7, tn_hex: null, distance: 3 }], hexes: [] }, { twist: 0, flip: true, candidates: [], hexes: [{ hex: "0505", tn: 6, weapon: "TAG" }] }] };
    S.req = r; HANDLERS.tag(r); redrawNow();
    const arrows = document.querySelectorAll('[data-arrow]').length, flipA = document.querySelectorAll('[data-arrow="flip"]').length;
    tagStance(0); const t1 = { n: S.req.candidates.length, sel: S.tag.sel === e.id, ans: JSON.stringify(tagStanceAnswer()) };
    tagStance(1); const f1 = { n: S.req.candidates.length, hexes: S.req.hexes.length, ans: JSON.stringify(tagStanceAnswer()) };
    tagStance(null); const back = { n: S.req.candidates.length, ans: JSON.stringify(tagStanceAnswer()) };
    [S.req, S.tag] = keep; u.flip = true; redrawNow(); const flag = !!document.querySelector('[data-flag="FLIP"]'); delete u.flip; redrawNow();
    return { arrows, flipA, t1, f1, back, flag };
  });
  ok(tw.arrows >= 2 && tw.flipA === 1, 'the TAG step draws the twist arrows and one arm-flip arrow when the engine offers them ' + JSON.stringify(tw));
  ok(tw.t1.n === 1 && tw.t1.sel && tw.t1.ans === '{"twist":1}' && tw.f1.n === 0 && tw.f1.hexes === 1 && tw.f1.ans === '{"flip":true}' && tw.back.n === 0 && tw.back.ans === '{}', 'a twist or flip before TAG makes its targets the step\'s and Commit carries it ' + JSON.stringify(tw));
  ok(tw.flag, 'a unit with its arms flipped shows FLIP by it on the map');
  // KEEPER K11 end
  const bk = await page.evaluate(() => { const u = S.units.find((x) => x.team === S.myTeam && x.walk > 0) || S.units[0]; const keep = [S.req, S.mv, S.myTeam, S.sel]; S.myTeam = u.team; S.sel = u.id; S.req = { kind: "move_order", candidates: [u.id] }; S.mv = { unit: u.id, walk: 4, run: 6, jump: 0, entry: false, options: [] }; let html = ""; try { html = tabPage("Hex", u.id, u.hex, false); } catch (e) { html = "ERR " + e.message; } [S.req, S.mv, S.myTeam, S.sel] = keep; return html; });
  ok(/Back up/.test(bk), 'the Hex tab offers Back up while a unit is looked over, before its move question (it was a Move page button until the tabs went live) ' + bk.slice(0, 120));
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
