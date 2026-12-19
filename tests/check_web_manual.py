"""
tests/check_web_manual.py - THE MANUAL TAB (the owner, 2026-12-19: a front-page tab left of Units with the features, the controls and the bots).

    python tests/check_web_manual.py

On a desktop-sized page and a phone-sized one (390 x 780): the tab is the first of the strip, Units is still the page that opens, a tap on Manual
shows its sections (all closed but the overview), a section opens on tap, every bot has its description, source and a last-updated date (a real date,
from the built site's manual_dates.json), no section is wider than the screen (no sideways scroll on the phone), and the page has no error.
Serves web_lab/ (made by tools/build_web_lab.py: run_checks.py builds it first), else the source pages (then the dates are only checked to say why they
are missing). Exit code 0 = passed; 77 when node / Playwright / the Lab server are not to be had.
"""
import os, shutil, socket, subprocess, sys, tempfile

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")
BUILT = os.path.join(REPO, "web_lab")
WEB = BUILT if os.path.exists(os.path.join(BUILT, "manual_dates.json")) else os.path.join(ENGINE, "lab", "web")

NODE = r"""
const { chromium } = require('playwright');
const PORT = +process.argv[2], DATES = !!process.argv[3], FILE = process.argv[3];
const out = []; const ok = (c, m) => out.push((c ? 'PASS ' : 'FAIL ') + m);
(async () => {
  const b = await chromium.launch();
  for (const [name, vp] of [['desktop', { width: 1100, height: 760 }], ['phone', { width: 390, height: 780 }]]) {
    const page = await (await b.newContext({ viewport: vp, hasTouch: name === 'phone', serviceWorkers: 'block' })).newPage();
    const errs = []; page.on('pageerror', (e) => errs.push(String(e)));
    // the desktop Lab's server hands out only its own pages: the build's data file is given to the page from the disk, as the site's server gives it
    if (DATES) await page.route('**/manual_dates.json', (r) => r.fulfill({ path: FILE, contentType: 'application/json' }));
    await page.goto(`http://127.0.0.1:${PORT}/index.html`);
    await page.waitForSelector('.tabs .tab');
    const tabs = await page.$$eval('.tabs .tab', (t) => t.map((x) => x.textContent.trim()));
    ok(tabs[0] === 'Manual' && tabs[1] === 'Units' && tabs.length === 5, name + ': Manual is the first tab, left of Units: ' + tabs.join(' | '));
    ok(await page.evaluate(() => !document.getElementById('page-units').hidden && document.getElementById('page-manual').hidden), name + ': the page opens on Units');
    // the tabs answer only once the page has started (a slow machine takes a while): press until it shows
    for (let i = 0; i < 40 && await page.evaluate(() => document.getElementById('page-manual').hidden); i++) { await page.click('#tab-manual'); await page.waitForTimeout(500); }
    ok(await page.evaluate(() => !document.getElementById('page-manual').hidden && document.getElementById('page-units').hidden), name + ': a tap on Manual shows it');
    const secs = await page.$$eval('.man-sec', (s) => s.map((x) => ({ id: x.id, open: x.open })));
    ok(secs.some((x) => x.id === 'man-custom') && secs.length >= 10 && secs.filter((s) => s.open).map((s) => s.id).join() === 'man-overview', name + ': ' + secs.length + ' sections, only the overview open');
    await page.click('#man-controls > summary');
    ok(await page.evaluate(() => document.getElementById('man-controls').open && document.querySelector('#man-controls .man-body').getBoundingClientRect().height > 50), name + ': a tap on a heading opens its section');
    await page.click('#man-bots > summary');
    await page.waitForTimeout(500);
    const bots = await page.$$eval('.man-bot', (e) => e.map((x) => ({ n: x.querySelector('h4').textContent, src: /Source:/.test(x.textContent), date: (x.querySelector('.man-date') || { textContent: x.textContent.includes('MegaMek 0.51.01.14') ? '0.51 version' : '' }).textContent })));
    ok(bots.map((x) => x.n).join() === 'Gladiator,Princess,Hydra,Caspar,BTTT,Duke' && bots.every((x) => x.src), name + ': every bot has a description and a source');
    if (DATES) ok(bots.every((x) => /\d{4}|0\.51 version/.test(x.date)), name + ': every bot has a last-updated date: ' + bots.map((x) => x.date).join(' | '));
    else ok(bots.every((x) => x.date.length > 0), name + ': without a build the date says so');
    const wide = await page.evaluate(() => { const m = document.getElementById('page-manual'); return { sw: m.scrollWidth, cw: m.clientWidth }; });
    ok(wide.sw <= wide.cw + 1, name + ': no sideways scroll (' + wide.sw + ' in ' + wide.cw + ')');
    await page.evaluate(() => document.querySelectorAll('.man-sec').forEach((d) => (d.open = true)));
    const wide2 = await page.evaluate(() => { const m = document.getElementById('page-manual'); return { sw: m.scrollWidth, cw: m.clientWidth }; });
    ok(wide2.sw <= wide2.cw + 1, name + ': all sections open: no sideways scroll (' + wide2.sw + ' in ' + wide2.cw + ')');
    ok(errs.length === 0, name + ': no page error ' + errs.join(' | '));
    if (name === 'phone') await page.screenshot({ path: process.argv[4], fullPage: false });
    await page.context().close();
  }
  console.log(out.join('\n')); await b.close();
})().catch((e) => { console.log(out.join('\n')); console.log('FAIL script: ' + e); process.exit(1); });
"""


def main():
    if not shutil.which("node") or not os.path.exists(LAB):
        print("SKIPPED: no node or no combatlab build"); return 77
    s = socket.socket(); s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]; s.close()
    proc = subprocess.Popen([LAB, "--no-browser", "--port", str(port), "--web", WEB], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=dict(os.environ, BTSIM_ROOT=REPO))
    try:
        if "running" not in proc.stdout.readline():
            print("FAIL: combatlab did not start"); return 1
        d = tempfile.mkdtemp(); js = os.path.join(d, "m.js"); open(js, "w").write(NODE)
        shot = os.environ.get("MANUAL_SHOT", os.path.join(d, "phone.png"))
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        q = subprocess.run(["node", js, str(port), os.path.join(BUILT, "manual_dates.json") if WEB == BUILT else "", shot], capture_output=True, text=True, env=env, timeout=240)
        print(q.stdout.strip()); print(q.stderr.strip()[-600:])
        return 0 if q.returncode == 0 and "FAIL" not in q.stdout else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
