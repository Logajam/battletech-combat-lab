"""
tests/check_web_arms.py - COMBINED ARMS, the option that lets units that are not 'Mechs in (the owner, 2026-12-23: "I'd add an option to the options tab, "Combined
Arms" default off"), and a battle armor squad's size ("Can be configured down to 1 and up to 6 via unit configuration").

    python tests/check_web_arms.py

On the real set-up page: off, there is no trace of the other units; on, they can be found (also under the name of a file they stand for), put in a team and sent;
the choice and a squad's size last over a reload; switching off asks before it takes units out of the teams; a saved setup that holds such units switches it on and
loses none of them. BLD_SHOTS=dir (the public check run sets it) saves pictures of the picker as arms_<size>_<what>.png. Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
"""
import os, shutil, socket, subprocess, sys, tempfile

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")

NODE = r"""
const { chromium } = require('playwright');
const ok = (c, m) => console.log((c ? 'PASS ' : 'FAIL ') + m);
(async () => {
  const b = await chromium.launch(), p = await (await b.newContext({ viewport: { width: 1300, height: 850 } })).newPage(), errs = [], said = [];
  let yes = true; p.on('dialog', (d) => { said.push(d.message()); yes ? d.accept() : d.dismiss(); }); p.on('pageerror', (e) => errs.push(String(e))); p.setDefaultTimeout(20000);
  const ready = () => p.waitForFunction(() => lab.units && lab.units.length && lab.registry && lab.teams.length);
  const here = () => p.waitForFunction(() => lab.units.some((u) => u.kind));
  const st = () => p.evaluate(() => ({ others: lab.units.filter((u) => u.kind).length, bar: !!document.getElementById('ut-bar'), team: lab.teams[0].units.map((u) => u.name), bv: lab.teams[0].units.map(unitBv), sent: setup() }));
  const flip = async () => { await p.locator('.tab', { hasText: 'Options' }).first().click(); await p.locator('#opt-VEHICLES').click(); await p.waitForTimeout(300); };
  await p.goto(`http://127.0.0.1:${process.argv[2]}/index.html`); await ready();
  let s = await st(); ok(!s.others && !s.bar && !s.sent.options, 'off to begin with: no other units, nothing sent');
  ok(/Combined Arms/.test(await p.locator('label[for="opt-VEHICLES"]').textContent()), 'the option is called Combined Arms');
  await flip(); await here(); s = await st(); ok(s.others > 2000 && s.sent.options.VEHICLES === true, `on: ${s.others} more units, and the setup says so`);
  await p.locator('.tab', { hasText: 'Units' }).first().click(); await p.locator('button', { hasText: '+ Add unit' }).first().click();
  for (const [t, n] of [['Vehicles', 'manticore heavy tank'], ['Infantry', 'galatean'], ['Battle Armor', 'cavalier battle armor [laser]'], ['Battle Armor', 'gnome battle armor']]) {
    await p.locator('.ut-types button', { hasText: t }).first().click(); await p.locator('#ub-name').fill(n); await p.waitForTimeout(400);
    await p.locator('#ub-list tbody tr td:nth-child(3)').first().click(); await p.locator('#browser button', { hasText: 'Add selected' }).click(); await p.waitForTimeout(200);
  }
  await p.locator('button', { hasText: 'Done' }).first().click(); s = await st();
  if (process.env.BLD_SHOTS) for (const [size, viewport] of [['computer', { width: 1300, height: 850 }], ['phone', { width: 390, height: 844 }]]) {
    const q = await (await b.newContext({ viewport, isMobile: size === 'phone', hasTouch: size === 'phone' })).newPage(); await q.goto(p.url());
    await q.waitForFunction(() => lab.units && lab.units.length && lab.registry && lab.teams.length); await q.evaluate(() => { lab.options.VEHICLES = true; save(); UT.sync(); }); await q.waitForFunction(() => lab.units.some((u) => u.kind));
    await q.locator('.tab', { hasText: 'Units' }).first().click(); await q.locator('button', { hasText: '+ Add unit' }).first().click(); await q.waitForTimeout(300); await q.screenshot({ path: `${process.env.BLD_SHOTS}/arms_${size}_mechs.png` });
    await q.evaluate(() => { UT.pick.family = 'vehicle'; UT.pick.motive = 'VTOL'; pickedChanged(); }); await q.waitForTimeout(300); await q.screenshot({ path: `${process.env.BLD_SHOTS}/arms_${size}_vtols.png` }); await q.close();
  }
  ok(s.team.length === 6 && /^Motorized Platoon/.test(s.team[3]) && /^IS Standard/.test(s.team[4]), 'four units added, two found by the name of a twin: ' + s.team.slice(2).join('; '));
  const size = () => p.evaluate(() => lab.teams[0].units.slice(4).map((u) => UT.suits(u))); ok(JSON.stringify(await size()) === '[4,5]', 'an Inner Sphere squad starts with 4 suits, a Clan one with 5');
  const five = s.bv[5]; await p.locator('[data-config="5"]').first().click(); const box = p.locator('select[data-f="suits"]'); await box.waitFor();
  ok((await box.locator('option').allTextContents()).join() === '1,2,3,4,5,6', 'the Configure window offers 1 to 6');
  await box.selectOption('2'); await p.waitForTimeout(300); s = await st(); ok(s.bv[5] < five / 2 && s.sent.teams[0].units[5].suits === 2, `2 suits: Battle Value ${five} -> ${s.bv[5]}, and sent`);
  const says = await p.evaluate(async () => (await api('history', { setup: { ...setup(), battles: 1 }, seed: 3 })).error || ''); ok(!says, 'the engine plays it ' + says);
  await p.reload(); await ready(); s = await st(); ok(s.team.length === 6 && s.sent.teams[0].units[5].suits === 2 && s.others > 2000, 'all of it lasts over a reload');
  yes = false; await flip(); s = await st(); ok(said.length === 1 && s.team.length === 6 && await p.locator('#opt-VEHICLES').isChecked(), 'switching off asks; "no" changes nothing');
  const kept = s.sent; yes = true; await flip(); s = await st(); ok(s.team.length === 2 && !s.others && !s.bar && !s.sent.options, '"yes": the units are gone from the list and the team');
  await p.evaluate((k) => applySetup(k), kept); s = await st(); ok(JSON.stringify(s.sent.teams) === JSON.stringify(kept.teams), 'a saved setup comes back whole before the list is here');
  await here(); await p.waitForTimeout(300); s = await st(); ok(JSON.stringify(s.sent.teams) === JSON.stringify(kept.teams) && s.bv.every((x) => x > 0), '... and after');
  ok(!errs.length, 'no page error ' + errs.join(' ')); await b.close();
})().catch((e) => { console.log('FAIL script: ' + e); process.exit(1); });
"""


def main():
    if not shutil.which("node"):
        print("SKIPPED: no node"); return 77
    subprocess.run(["cargo", "build", "--release", "-q", "-p", "combatlab"], cwd=ENGINE, check=True, capture_output=True)
    s = socket.socket(); s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]; s.close()
    proc = subprocess.Popen([LAB, "--no-browser", "--port", str(port), "--web", os.path.join(ENGINE, "lab", "web")], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=dict(os.environ, BTSIM_ROOT=REPO))
    try:
        if "running" not in proc.stdout.readline():
            print("FAIL: combatlab did not start"); return 1
        js = os.path.join(tempfile.mkdtemp(), "arms.js"); open(js, "w").write(NODE)
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        p = subprocess.run(["node", js, str(port)], capture_output=True, text=True, env=env, timeout=240)
        print(p.stdout.strip()); print(p.stderr.strip()[-600:])
        return 0 if p.returncode == 0 and "FAIL" not in p.stdout else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
