"""
tests/check_web_c3.py - THE TEAM NETWORK EDITOR in the Configure team window (the owner, 2026-12-09: the mockup "That works"; Core p.198-199).

    python tests/check_web_c3.py

On the real Lab page (the combatlab server's own pages) a team with C3 Masters, Slaves, C3i units and Nova units (picked from the library by what they
carry) is configured by tapping and dragging, and the links the engine will read (`u.c3`) are checked:
  1. tap a Master, tap the Company slot; drag a Master into a lance slot; tap a Slave into that lance: the links follow (parent_ui);
  2. a Slave dropped under an empty lance is refused with a message; a Master into a lance that holds Slaves is refused (and the other way round);
     a lance of all Masters (the book's All-C3 Master Network) is accepted under a Company Master;
  3. the small x takes a Lance Master out and its Slaves go back to the list; a thirteenth unit in one network is refused;
  4. a Master with a spare Master computer leaves a ghost lance leader in a lance slot, one for each spare computer; another Master replaces it;
  5. C3i: two units dropped in make one network (net "A"), a seventh is refused; Nova: networks of three, named N1...;
  6. AUTO-CONFIGURE: the Master with the most computers (then the highest BV) is the Company, lance Masters come in BV order, the Slaves are dealt so
     the lances' BV totals are as even as they can be, excess units start more networks, and Undo brings the earlier setup back;
  7. no page error.
Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
"""
import os, shutil, socket, subprocess, sys, tempfile

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")

NODE = r"""
const { chromium } = require('playwright');
const PORT = +process.argv[2];
const out = []; const ok = (c, m) => { out.push((c ? 'PASS ' : 'FAIL ') + m); };
(async () => {
  const b = await chromium.launch(); const page = await (await b.newContext({ viewport: { width: 900, height: 2600 } })).newPage();
  const errs = []; page.on('pageerror', (e) => errs.push(String(e.stack || e).slice(0, 400))); page.on('console', (m) => { if (m.type() === 'error' && !/404/.test(m.text())) errs.push(m.text()); });
  await page.goto(`http://127.0.0.1:${PORT}/index.html`);
  await page.waitForFunction(() => typeof lab !== 'undefined' && lab.units && lab.units.length > 100, null, { timeout: 90000 });
  const sel = await page.evaluate(() => { const f = (re, n) => lab.units.filter((x) => re.test(JSON.stringify(x.weapons))).slice(0, n).map((x) => x.id);
    return { m: f(/ISC3MasterUnit/, 5), s: f(/ISC3SlaveUnit/, 14), c: f(/ISC3iUnit/, 8), n: f(/NCEWS|Nova/, 4) }; });
  ok(sel.m.length >= 5 && sel.s.length >= 14 && sel.c.length >= 8 && sel.n.length >= 4, 'the library has the units this check needs: ' + JSON.stringify([sel.m.length, sel.s.length, sel.c.length, sel.n.length]));
  const open = async (ids) => { await page.evaluate((ids) => { document.querySelectorAll('.dialog.teamcfg').forEach((d) => d.remove()); const t = lab.teams[0]; t.units = []; delete t.c3nets; for (const id of ids) t.units.push(unitEntry(id)); drawTeams(); openTeamConfig(0); }, ids); await page.waitForSelector('.c3e-net', { timeout: 60000 }); };
  const nets = () => page.evaluate(() => JSON.stringify(lab.teams[0].c3nets));
  const links = () => page.evaluate(() => lab.teams[0].units.map((u) => u.c3 || null));
  const msg = () => page.evaluate(() => document.querySelector('.c3msg').textContent);
  // a slot the held unit cannot fill is greyed (class "no") and a drop there does nothing, with no refusal sentence (the owner, 2026-12-12)
  const greyed = (slot) => page.evaluate((s) => document.querySelector(`[data-cs="${s}"]`).classList.contains('no') && document.querySelector('.c3msg').textContent === '', slot);
  const tapPlace = async (u, slot) => { if (await page.evaluate((u) => document.querySelector('.teamcfg-c3')._c3held === u, u)) { await page.click(`[data-cs="${slot}"]`); return; } await page.click(`.c3e-chip[data-cu="${u}"], .c3e-slot [data-cu="${u}"]`); await page.click(`[data-cs="${slot}"]`); };
  const bv = (u) => page.evaluate((u) => unitBv(lab.teams[0].units[u]), u);
  // ---- 1-3: a hand-made C3 network. units: 0-4 Masters, 5-18 Slaves
  await open([...sel.m, ...sel.s.slice(0, 14)]);
  // a drag, in a team small enough that the list and the slots are on the screen together
  await open([sel.m[0], sel.m[1]]);
  await tapPlace(0, 'c3:0:co');
  const s = await (await page.$('.c3e-chip[data-cu="1"]')).boundingBox(), t = await (await page.$('[data-cs="c3:0:la:0"]')).boundingBox();
  await page.mouse.move(s.x + 10, s.y + 10); await page.mouse.down(); await page.mouse.move(s.x + 30, s.y + 30, { steps: 3 }); await page.mouse.move(t.x + 20, t.y + 20, { steps: 6 }); await page.mouse.up();
  ok(JSON.stringify((await links())[1]) === '{"parent_ui":0}', 'a Master dragged into a lance slot under the Company Master: ' + await nets());
  await open([...sel.m, ...sel.s.slice(0, 14)]);
  await tapPlace(0, 'c3:0:co'); await tapPlace(1, 'c3:0:la:0');
  await tapPlace(5, 'c3:0:sl:0:0');
  let L = await links();
  ok(JSON.stringify(L[1]) === '{"parent_ui":0}' && JSON.stringify(L[5]) === '{"parent_ui":1}' && L[0] === null, 'Company 0, lance Master 1 (dragged), Slave 5 under it: ' + JSON.stringify(L.slice(0, 6)));
  await tapPlace(6, 'c3:0:sl:1:0');
  ok(await greyed('c3:0:sl:1:0') && (await links())[6] === null, 'a Slave under an empty lance is refused (greyed slot): ' + await msg());
  await tapPlace(2, 'c3:0:sl:0:1');
  ok(await greyed('c3:0:sl:0:1') && (await links())[2] === null, 'a Master into a lance that holds Slaves is refused (greyed slot): ' + await msg());
  await tapPlace(2, 'c3:0:la:1'); await tapPlace(3, 'c3:0:sl:1:0'); await tapPlace(4, 'c3:0:sl:1:1');
  L = await links();
  ok(JSON.stringify(L[3]) === '{"parent_ui":2}' && JSON.stringify(L[4]) === '{"parent_ui":2}' && JSON.stringify(L[2]) === '{"parent_ui":0}', 'an all-Master lance under the Company Master is accepted: ' + JSON.stringify(L.slice(2, 5)));
  await tapPlace(7, 'c3:0:sl:1:2');
  ok(await greyed('c3:0:sl:1:2') && (await links())[7] === null, 'a Slave into a lance of Masters is refused (greyed slot): ' + await msg());
  await page.click('[data-cx="1"]');
  L = await links();
  ok(L[1] === null && L[5] === null, 'x on a Lance Master takes it out and its Slave goes back to the list: ' + JSON.stringify(L.slice(0, 6)));
  // never more than 12 in one network: the Company + three lance Masters would be 4, then nine Slaves make 13
  await open([...sel.m.slice(0, 4), ...sel.s.slice(0, 14)]);
  await tapPlace(0, 'c3:0:co'); for (let a = 1; a <= 3; a++) await tapPlace(a, `c3:0:la:${a - 1}`);
  for (let i = 0; i < 9; i++) await tapPlace(4 + i, `c3:0:sl:${Math.floor(i / 3)}:${i % 3}`);
  const full = await page.evaluate(() => c3eNetUnits(lab.teams[0].c3nets.c3[0]).size);
  ok(full === 12 && await greyed('c3:0:sl:2:2'), 'the thirteenth unit in one network is refused (' + full + ' placed, greyed slot): ' + await msg());
  // ---- 4: spare Master computer
  await open([...sel.m, ...sel.s.slice(0, 4)]);
  await page.evaluate(() => { lab.teams[0].units[0].c3info.masters = 3; c3eDraw(lab.teams[0], document.querySelector('.teamcfg-c3')); });
  await tapPlace(0, 'c3:0:co');
  const ghosts = await page.evaluate(() => lab.teams[0].c3nets.c3[0].la.filter((v) => v && v.g != null).length);
  ok(ghosts === 2, 'a Master with two spare computers leaves two ghost lance leaders: ' + await nets());
  await tapPlace(5, 'c3:0:sl:0:0');
  ok(JSON.stringify((await links())[5]) === '{"parent_ui":0}', 'a Slave under a ghost lance is linked to the unit itself');
  await tapPlace(1, 'c3:0:la:1');
  const g2 = await page.evaluate(() => lab.teams[0].c3nets.c3[0].la.filter((v) => v && v.g != null).length);
  ok(g2 === 1 && JSON.stringify((await links())[1]) === '{"parent_ui":0}', 'another Master replaces a ghost');
  // ---- 5: C3i and Nova
  await open([...sel.c, ...sel.n]);
  for (let i = 0; i < 6; i++) await tapPlace(i, `ci:0:hx:${i}`);
  L = await links();
  ok([0, 1, 2, 3, 4, 5].every((i) => L[i] && L[i].net === 'A'), 'six C3i units make net A: ' + JSON.stringify(L.slice(0, 7)));
  await tapPlace(6, 'ci:0:hx:0');                                   // all six sockets are full: a seventh unit swaps one out, the net stays at six
  L = await links();
  ok(L.slice(0, 7).filter((x) => x && x.net === 'A').length === 6, 'a seventh unit only swaps one out (six sockets): ' + JSON.stringify(L.slice(0, 7)));
  await page.click('[data-cact="addci"]'); await tapPlace(6, 'ci:1:hx:0'); await tapPlace(7, 'ci:1:hx:1');
  L = await links(); ok(L[6] && L[6].net === 'B' && L[7] && L[7].net === 'B', 'a second C3i network is net B');
  for (let i = 0; i < 3; i++) await tapPlace(8 + i, `nv:0:hx:${i}`);
  L = await links(); ok([8, 9, 10].every((i) => L[i] && L[i].net === 'N1'), 'three Nova units make network N1: ' + JSON.stringify(L.slice(8, 12)));
  await tapPlace(11, 'ci:0:hx:5');
  ok(await greyed('ci:0:hx:5') && !((await links())[11] && (await links())[11].net === 'A'), 'a Nova unit in a C3i socket is refused (greyed socket): ' + await msg());
  // ---- 6: auto-configure
  await open([...sel.m, ...sel.s.slice(0, 14), ...sel.c.slice(0, 7), ...sel.n.slice(0, 4)]);
  await page.evaluate(() => { lab.teams[0].units[3].c3info.masters = 2; c3eDraw(lab.teams[0], document.querySelector('.teamcfg-c3')); });
  await page.click('[data-cact="auto"]');
  const A = await page.evaluate(() => ({ N: lab.teams[0].c3nets, bv: lab.teams[0].units.map((u) => unitBv(u)), m: lab.teams[0].units.map((u) => (u.c3info && u.c3info.masters) || 0) }));
  const first = A.N.c3[0];
  ok(first.co === 3, 'the Master with the most computers (unit 3) is the Company commander: ' + JSON.stringify(first));
  const leaders = first.la.filter((v) => typeof v === 'number');
  const ghost = first.la.filter((v) => v && v.g === 3).length;
  ok(ghost === 1 && leaders.length === 2 && A.bv[leaders[0]] >= A.bv[leaders[1]], 'its spare computer is a ghost lance, the other lance Masters come in BV order: ' + JSON.stringify(first.la));
  const tot = first.la.map((v, a) => (v == null ? null : A.bv[typeof v === 'number' ? v : v.g]) + first.sl[a].filter((x) => x != null).reduce((q, x) => q + A.bv[x], 0));
  const spread = Math.max(...tot) - Math.min(...tot), maxBv = Math.max(...A.bv.slice(5, 19));
  ok(spread <= maxBv * 1.3, 'the lances come out near even (spread ' + spread + ' of totals ' + JSON.stringify(tot) + ')');
  ok(A.N.c3.length >= 1 && A.N.c3.every((n) => { const u = new Set([n.co, ...n.la, ...n.sl.flat()].filter((v) => typeof v === 'number')); return u.size <= 12; }), 'no network holds more than 12');
  ok(A.N.ci.length === 2 && A.N.ci.map((n) => n.hx.filter((x) => x != null).length).sort().join() === '2,5', 'seven C3i units: networks of five and two (no lone unit): ' + JSON.stringify(A.N.ci.map((n) => n.hx)));
  ok(A.N.nv.length === 2 && A.N.nv.map((n) => n.hx.filter((x) => x != null).length).sort().join() === '2,2', 'four Nova units: two networks of two');
  await page.click('[data-cact="undo"]');
  ok((await page.evaluate(() => lab.teams[0].c3nets.c3.every((n) => n.co == null))), 'Undo brings the earlier (empty) setup back');
  ok(errs.length === 0, 'no page error ' + errs.join(' ').slice(0, 300));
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
        d = tempfile.mkdtemp(); js = os.path.join(d, "c3.js"); open(js, "w").write(NODE)
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        p = subprocess.run(["node", js, str(port)], capture_output=True, text=True, env=env, timeout=400)
        print(p.stdout.strip()); print(p.stderr.strip()[-600:])
        return 0 if p.returncode == 0 and "FAIL" not in p.stdout else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
