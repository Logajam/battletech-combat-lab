"""
tests/check_web_perf.py - THE PERFORMANCE RECORDER (the owner, 2026-12-16: "Could we add such a thing to watch a game and generate a report on whats
going on? Then give the report to you?").

    python tests/check_web_perf.py

Two bot teams play a short battle with a watcher (as tests/check_web_watch.py), in the 3D tabletop view at normal playback speed with the camera
following, the way the owner watched when the frame rate fell. Menu > Troubleshooting > Record performance is pressed before the first step and
pressed again at the battle's end. Checked: the Troubleshooting section holds Debug info, Label the widgets and the recorder; the report has its
parts (frames, where the time went, what the page was doing, the longest frames, the timeline, markers) with frames, 3D renders and engine steps
counted; stopping puts every wrapped function back; the report names no team; the page has no error.
Then the 3D view's own economy (2026-12-16): a settled camera follow asks for no new frames, and the automatic quality steps down on slow
frames, makes a new canvas without smoothing that still draws, and steps back up on quick ones (to a level it left once only after a longer run,
not to one it left twice). Rebuilds (the owner's second report, 2026-12-16: ~1 s frames after every rebuild): rebuilding the board and the units builds
no new shader program and loses none, the old groups are disposed after the next draw, a unit moving on clear ground rebuilds nothing of the board,
into woods or rough only the trees and rocks, the same units synced again rebuild nothing, and the report counts rebuilds, new shader programs and what the graphics chip holds.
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
  // the engine's steps are held back until the recorder runs: a bot battle can come in one poll, and the recorder must see it arrive
  let recOn = false; await page.route('**/api/play_poll', async (route) => { while (!recOn) await new Promise((r) => setTimeout(r, 50)); route.continue(); });
  await page.goto(`http://127.0.0.1:${PORT}/play.html?view=3d`);
  await page.waitForFunction(() => typeof PERFREC !== 'undefined' && typeof MV !== 'undefined', null, { timeout: 30000 });
  // press Record performance through the Menu's own action at once, before the engine's first steps arrive (a bot battle can come in one go)
  await page.evaluate(() => { const d = document.createElement('div'); d.dataset.act = 'perf-rec'; d.className = 'item'; document.getElementById('menu').appendChild(d); UI.menu = true; d.click(); });
  ok(await page.evaluate(() => PERFREC.on()), 'Record performance starts the recorder');
  recOn = true;
  // the Troubleshooting section: Debug info, the widget labels and the recorder, not in View any more
  const menu = await page.evaluate(() => { UI.menu = true; MENU_OPEN.add('View'); MENU_OPEN.add('Troubleshooting'); drawMenu();
    const secs = [...document.querySelectorAll('#menu .sec')].map((e) => e.textContent.replace(/^\W+/, '').trim());
    const items = [...document.querySelectorAll('#menu .item')].map((e) => e.dataset.act);
    const r = { secs, items }; MENU_OPEN.delete('View'); MENU_OPEN.delete('Troubleshooting'); UI.menu = false; drawMenu(); return r; });
  ok(menu.secs.includes('Troubleshooting') && ['dbg', 'ids', 'perf-rec'].every((a) => menu.items.includes(a)), 'the Menu has a Troubleshooting section with Debug info, Label the widgets and Record performance: ' + JSON.stringify(menu.secs));
  const keep = await page.evaluate(() => ({ drawMap: window.drawMap, chrome: window.chrome }));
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
  ok(/3D quality \(set automatically\): (level|.* at the start)/.test(T), 'the report gives the 3D quality level');
  // DRAW ONLY ON CHANGE: the playback's camera follow, once settled, asks for no more 3D frames
  // (reliable: it follows until the camera has not moved for 20 calls in a row, up to 2000, before counting; a failure shows the camera's values)
  const settle = await page.evaluate(() => { const V = MV.three(), h = S.units.find((u) => u.hex).hex, c = V.cam;
    const sig = () => [c.tx, c.tz, c.dist, c.yaw, c.tilt].map((v) => v.toFixed(4)).join('/');
    const tilt0 = c.tilt, yaw0 = c.yaw;   // after the recorded playback: the camera's tilt within its limits (a negative frame step once flung it far past)
    MV.followStart(); MV.follow(h, h, 0, -1.5); const tiltNeg = c.tilt; MV.followEnd(false);   // a negative step is taken as none
    MV.followStart(); let still = 0, calls = 0, last = sig();
    while (still < 20 && calls < 2000) { MV.follow(h, h, 0, 0.1); calls++; const s = sig(); still = s === last ? still + 1 : 0; last = s; }
    let n = 0; const seen = []; const rq = V.request; V.request = () => { n++; rq(); };
    for (let i = 0; i < 30; i++) { const left = MV.follow(h, h, 0, 0.1); if (seen.length < 3) seen.push(sig() + ' left ' + left); }
    V.request = rq; const off = !!(V.aim && V.aim.off); MV.followEnd(false); return { n, calls, off, seen, tilt0, yaw0, tiltNeg }; });
  ok(settle.tilt0 >= 0 && settle.tilt0 <= 70 && Number.isFinite(settle.yaw0) && settle.tiltNeg === settle.tilt0, 'the playback leaves the 3D camera within its limits, and a negative frame step moves it not at all: ' + JSON.stringify([settle.tilt0, settle.yaw0, settle.tiltNeg]));
  ok(settle.n === 0, 'a settled camera follow asks for no new 3D frames: ' + JSON.stringify(settle));
  // AUTOMATIC 3D QUALITY: a slow judgement steps down; the smoothing-off level makes a new canvas that still draws; quick frames step back up,
  // but not to a level left for being slow
  const q = await page.evaluate(async () => {
    const V = MV.three(), o = {}, wait = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    const qNote0 = V.qNote; V.qNote = () => {};   // no judgement from the page's own frames while this part steps the levels by hand
    o.levels = V.levels.map((l) => l.join('/')); o.start = V.q.level;
    V.setQuality(0, 'check'); V.q.left.clear(); V.qJudge(300); o.afterSlow = V.q.level;
    const noAA = V.levels.findIndex((l) => !l[1]); V.setQuality(noAA, 'check'); await wait();
    const gl = V.renderer.getContext(); o.aa = gl.getContextAttributes().antialias; o.canvases = document.querySelectorAll('.tabletop-gl').length;
    V.render(); o.calls = V.renderer.info.render.calls; const bw = gl.drawingBufferWidth, bh = gl.drawingBufferHeight, px = new Uint8Array(bw * bh * 4); gl.readPixels(0, 0, bw, bh, gl.RGBA, gl.UNSIGNED_BYTE, px); o.alpha = 0; for (let i = 3; i < px.length; i += 4) if (px[i] > o.alpha) o.alpha = px[i];   // anywhere on the canvas (the camera may be turned away from the middle)
    o.ratio = V.renderer.getPixelRatio(); o.want = V.levels[noAA][0];
    for (let i = 0; i < 3; i++) V.qJudge(5); o.quickBlocked = V.q.level;          // the level above was left once: three quick judgements are not enough
    for (let i = 0; i < 7; i++) V.qJudge(5); o.quickUp = V.q.level; o.noAA = noAA;  // ten are
    V.q.left.set(o.quickUp - 1, 2); for (let i = 0; i < 12; i++) V.qJudge(5); o.twiceBlocked = V.q.level;   // a level left twice stays left
    // REBUILDS (the owner's second report: ~1 s frames after every rebuild): a rebuilt board or units build no new shader program, the old ones are
    // disposed after the draw, a move off clear ground rebuilds nothing of the board, the frames of a rebuild are not judged
    let st = 0, pr = 0; const bs = V.buildStatic, bp = V.buildProps; V.buildStatic = function () { st++; return bs.apply(this, arguments); }; V.buildProps = function () { pr++; return bp.apply(this, arguments); };
    V.render(); const had = new Set(V.renderer.info.programs);
    V.buildStatic(); V.buildUnits(); o.retiredBefore = (V.retired || []).length; o.skip = V.q.skip; V.render(); o.retiredAfter = (V.retired || []).length;
    o.newProgs = V.renderer.info.programs.filter((x) => !had.has(x)).length; o.lostProgs = [...had].filter((x) => !V.renderer.info.programs.includes(x)).length;
    st = 0; pr = 0; const occ = (MV.keep.occL || []).slice(), M = V.M, propT = (h) => h.woods || h.jungle || h.rough || h.rubble || h.sand;
    const clear = M.list.find((h) => !propT(h) && !occ.includes(h.l)), wood = M.list.find((h) => propT(h) && !occ.includes(h.l));
    MV.setOccupied(occ.concat([clear.l])); o.clearMove = [st, pr]; MV.setOccupied(occ);
    st = 0; pr = 0; if (wood) { MV.setOccupied(occ.concat([wood.l])); o.woodMove = [st, pr]; MV.setOccupied(occ); } else o.woodMove = 'no such hex';
    V.buildStatic = bs; V.buildProps = bp;
    // single redraws that draw quickly try the level above once a visit (a question waiting draws only now and then), not one already left
    V.setQuality(3, 'check'); V.q.left.clear(); V.q.skip = 0; let t = 1e6; const lone = () => { for (let i = 0; i < 36; i++) { V.q.cont = false; qNote0(t, t + 2); t += 1000; } };
    lone(); o.loneUp = V.q.level; V.q.left.set(V.q.level - 1, 1); V.q.good = 0; lone(); o.loneStay = V.q.level;
    // THE PAGE'S OWN DRAWING IS NOT THE CHIP'S (2026-12-19): 30 continuous frames 120 ms apart, 110 ms of each the page's marks (MV.busy), leave the level
    // alone; the same gaps with no page work are slow frames and step it down
    V.setQuality(0, 'check'); V.q.left.clear(); V.q.skip = 0; V.q.good = 0; V.q.busy = 0; let tb = 2e6;
    for (let i = 0; i < 30; i++) { V.q.cont = true; MV.busy(110); qNote0(tb, tb + 2); tb += 120; } o.busyLevel = V.q.level;
    for (let i = 0; i < 30; i++) { V.q.cont = true; qNote0(tb, tb + 2); tb += 120; } o.gapLevel = V.q.level;
    { syncTabletop(); const bu = V.buildUnits; let nu = 0; V.buildUnits = function () { nu++; return bu.apply(this, arguments); }; syncTabletop(); syncTabletop(); o.sameUnits = nu; V.buildUnits = bu; }
    o.pics = 0; if (V.units) V.units.traverse((m) => { if (m.material && m.material.map) o.pics++; }); o.onMap = S.units.filter((u) => u.hex && !u.destroyed).length;
    drawDebug(); o.dbg = /3D quality \d\/\d/.test(document.getElementById('dbg').textContent);
    return o; });
  ok(q.afterSlow === 1 && q.levels.length >= 3, 'slow frames step the quality down one level: ' + JSON.stringify(q.levels) + ' -> ' + q.afterSlow);
  ok(q.aa === false && q.canvases === 1 && q.calls > 0 && q.alpha > 0 && q.ratio === q.want, 'with smoothing off the view makes one new canvas that still draws the board: ' + JSON.stringify(q));
  ok(q.quickBlocked === q.noAA && q.quickUp === q.noAA - 1 && q.twiceBlocked === q.quickUp, 'quick frames step back up, to a level left once only after a longer run, not to one left twice: ' + [q.quickBlocked, q.quickUp, q.twiceBlocked]);
  ok(q.newProgs === 0 && q.lostProgs === 0, 'rebuilding the board and the units keeps the shader programs and builds no new one: ' + q.newProgs + ' new, ' + q.lostProgs + ' lost');
  ok(q.retiredBefore >= 2 && q.retiredAfter === 0, 'the old board and units are disposed after the next draw: ' + q.retiredBefore + ' then ' + q.retiredAfter);
  ok(q.skip >= 2, 'the frames that draw a rebuild are not judged by the automatic quality: skip ' + q.skip);
  ok(q.sameUnits === 0, 'syncing the same units again rebuilds nothing: ' + q.sameUnits);
  ok(q.loneUp === 2 && q.loneStay === 2, 'quick single redraws try the level above, but not one already left: ' + q.loneUp + ', ' + q.loneStay);
  ok(q.busyLevel === 0 && q.gapLevel >= 1, 'the page\'s own drawing time between two frames is not blamed on the chip, an empty gap that long is: ' + q.busyLevel + ', ' + q.gapLevel);
  ok(q.clearMove[0] === 0 && q.clearMove[1] === 0, 'a unit moving on clear ground rebuilds nothing of the board: ' + q.clearMove);
  ok(q.woodMove === 'no such hex' || (q.woodMove[0] === 0 && q.woodMove[1] === 1), 'a unit moving into woods or rough rebuilds only the trees and rocks: ' + q.woodMove);
  ok(/3D units rebuild .* times\)/.test(T) && /New 3D shader programs built while recording: \d+/.test(T) && /held \d+\/\d+\/\d+/.test(T), 'the report counts rebuilds, new shader programs and what the graphics chip holds');
  ok(q.dbg, 'Debug info shows the 3D quality level');
  ok(q.pics >= q.onMap && q.onMap > 0, 'every unit on the map has its picture in the 3D scene: ' + q.pics + ' of ' + q.onMap);
  ok(errs.length === 0, 'no page error ' + errs.join(' '));
  const num = (re) => ((re.exec(T) || [])[1] || '?');
  console.log('TIMES: perf recorder, software-drawn 3D: ' + num(/Average ([\d.]+) frames a second/) + ' fps, median frame ' + num(/median ([\d.]+) ms, 95th/) + ' ms; ' + num(/3D quality \(set automatically\): ([^\n]+)/));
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
