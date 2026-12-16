"""
tests/check_web_perf.py - THE PERFORMANCE RECORDER (Daniel, 2026-12-16: "Could we add such a thing to watch a game and generate a report on whats
going on? Then give the report to you?").

    python tests/check_web_perf.py

Two bot teams play a short battle with a watcher (as tests/check_web_watch.py), in the 3D tabletop view at normal playback speed with the camera
following, the way Daniel watched when the frame rate fell. Menu > Troubleshooting > Record performance is pressed before the first step and
pressed again at the battle's end. Checked: the Troubleshooting section holds Debug info, Label the widgets and the recorder; the report has its
parts (frames, where the time went, what the page was doing, the longest frames, the timeline, markers) with frames, 3D renders and engine steps
counted; stopping puts every wrapped function back; the report names no team; the page has no error.
The whole report is PRINTED, so the CI log shows how this build behaves on a software-drawn 3D view (not a real graphics chip).
Needs node + Playwright + cargo. Exit 0 = pass, 77 = skipped.
"""
import json, os, shutil, socket, subprocess, sys, tempfile

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")
SETUP = {"teams": [
    {"name": "Watcher", "bot": "human", "units": []},
    {"name": "Redteamname", "colour": "#4b8fd8", "bot": "gladiator", "units": [{"unit": "Hunchback HBK-4G.mtf", "gunnery": 4, "piloting": 5}, {"unit": "Griffin GRF-1N.mtf", "gunnery": 4, "piloting": 5}]},
    {"name": "Blueteamname", "colour": "#d86a4b", "bot": "princess", "units": [{"unit": "Awesome AWS-8Q.mtf", "gunnery": 4, "piloting": 5}, {"unit": "Jenner JR7-D.mtf", "gunnery": 4, "piloting": 5}]}],
    "board": "16x17_Grassland_1.board", "battles": 1, "seed": 7, "max_turns": 2}

NODE = r"""
const { chromium } = require('playwright');
const PORT = +process.argv[2], SETUP = process.argv[3];
const out = []; const ok = (c, m) => { out.push((c ? 'PASS ' : 'FAIL ') + m); };
(async () => {
  const b = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', '--enable-webgl'] });
  const page = await (await b.newContext({ viewport: { width: 1280, height: 617 }, deviceScaleFactor: 1.5 })).newPage();
  const errs = []; page.on('pageerror', (e) => errs.push(String(e)));
  await page.goto(`http://127.0.0.1:${PORT}/play.html?none=1`);
  await page.evaluate((s) => { localStorage.setItem('bm_play_setup', s); localStorage.setItem('bm_playback', '1'); localStorage.setItem('bm_pbspeed', '1'); localStorage.setItem('bm_pbfollow', '1'); localStorage.setItem('bm_view', '3d'); localStorage.setItem('bm_dbg', '1'); }, SETUP);
  await page.goto(`http://127.0.0.1:${PORT}/play.html?view=3d`);
  await page.waitForFunction(() => typeof PERFREC !== 'undefined' && typeof MV !== 'undefined', null, { timeout: 30000 });
  // the Troubleshooting section: Debug info, the widget labels and the recorder, not in View any more
  const menu = await page.evaluate(() => { UI.menu = true; MENU_OPEN.add('View'); MENU_OPEN.add('Troubleshooting'); drawMenu();
    const secs = [...document.querySelectorAll('#menu .sec')].map((e) => e.textContent.replace(/^\W+/, '').trim());
    const items = [...document.querySelectorAll('#menu .item')].map((e) => e.dataset.act);
    const r = { secs, items }; MENU_OPEN.delete('View'); MENU_OPEN.delete('Troubleshooting'); UI.menu = false; drawMenu(); return r; });
  ok(menu.secs.includes('Troubleshooting') && ['dbg', 'ids', 'perf-rec'].every((a) => menu.items.includes(a)), 'the Menu has a Troubleshooting section with Debug info, Label the widgets and Record performance: ' + JSON.stringify(menu.secs));
  const keep = await page.evaluate(() => ({ drawMap: window.drawMap, chrome: window.chrome }));
  // press Record performance through the Menu's own action, before the battle's first step is shown
  await page.evaluate(() => { const d = document.createElement('div'); d.dataset.act = 'perf-rec'; d.className = 'item'; document.getElementById('menu').appendChild(d); UI.menu = true; d.click(); });
  ok(await page.evaluate(() => PERFREC.on()), 'Record performance starts the recorder');
  await page.waitForFunction(() => typeof PB !== 'undefined' && PB.watch && S.board && S.units && S.units.length === 4, null, { timeout: 60000 });
  ok(await page.evaluate(() => MV.is3d()), 'the watched battle is in the 3D view');
  await page.waitForFunction(() => S.over, null, { timeout: 400000 });
  await page.waitForTimeout(1500);
  const wrapped = await page.evaluate(() => !!(window.drawMap.__perfOrig && window.chrome.__perfOrig));
  ok(wrapped, 'while recording, the drawing functions are measured');
  await page.evaluate(() => { const d = document.createElement('div'); d.dataset.act = 'perf-rec'; d.className = 'item'; document.getElementById('menu').appendChild(d); UI.menu = true; d.click(); });
  const r = await page.evaluate(() => ({ on: PERFREC.on(), has: PERFREC.has(), text: PERFREC.text(), card: (document.getElementById('card').textContent || '').slice(0, 200),
    unwrapped: !window.drawMap.__perfOrig && !window.chrome.__perfOrig && !window.take.__perfOrig && !window.pbTake.__perfOrig && !(MV.three() && MV.three().renderer.render.__perfOrig) }));
  ok(!r.on && r.has, 'pressed again, it stops and keeps the report');
  ok(/Performance report/.test(r.card), 'the report card shows: ' + r.card.slice(0, 60));
  ok(r.unwrapped, 'stopping puts every measured function back');
  const T = r.text;
  for (const part of ['FRAMES', 'WHERE THE TIME WENT', 'BY WHAT THE PAGE WAS DOING', 'THE 12 LONGEST FRAMES', 'TIMELINE', 'MARKERS']) ok(T.includes(part), 'the report has ' + part);
  const frames = +((/(\d+) frames/.exec(T) || [])[1] || 0);
  ok(frames > 50, 'frames are counted: ' + frames);
  ok(/3D render \(camera, units, draw\)/.test(T) && /3D draw call/.test(T), 'the 3D render and its draw call are measured');
  ok(/engine sent \d+ step/.test(T) && /playback, camera following/.test(T), 'engine steps and the playback with the camera following are marked');
  ok(!/Redteamname|Blueteamname|Hunchback|Griffin/.test(T), 'the report names no team and no unit');
  ok(T.length < 60000, 'the report is small enough to paste: ' + T.length + ' characters');
  ok(errs.length === 0, 'no page error ' + errs.join(' '));
  console.log(out.join('\n'));
  console.log('----- THE REPORT (software-drawn 3D in a headless browser, not a real graphics chip) -----\n' + T + '\n----- END OF THE REPORT -----');
  await b.close();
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
        d = tempfile.mkdtemp(); js = os.path.join(d, "p.js"); open(js, "w").write(NODE)
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        q = subprocess.run(["node", js, str(port), json.dumps(SETUP)], capture_output=True, text=True, env=env, timeout=600)
        print(q.stdout.strip()); print(q.stderr.strip()[-600:])
        head = q.stdout.split("----- THE REPORT")[0]
        return 0 if q.returncode == 0 and "FAIL" not in head else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
