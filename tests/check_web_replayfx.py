"""
tests/check_web_replayfx.py - FIRE, MINES AND SMOKE IN A REPLAY (the owner, 2026-12-03: "Keeping track of extra features on the battlefield is needed").

    python tests/check_web_replayfx.py

The replay is the play page's REC layer (play.html?replay=1). Each recorded step may carry "fx" (history.rs `effects`: fires, mines, smoke). A
game of two bots is played to the end on the real engine, a minefield, a fire and smoke are written into its steps, and the replay page is
opened: at a past step the map shows them, and back at the live end (no fx) it shows none. Needs node + Playwright + cargo.
Exit 0 = pass, 77 = skipped.
"""
import json, os, shutil, socket, subprocess, sys, tempfile, time, urllib.request

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")
SETUP = {"teams": [
    {"name": "Red", "colour": "#4b8fd8", "bot": "gladiator", "units": [{"unit": "Hunchback HBK-4G.mtf", "gunnery": 4, "piloting": 5}]},
    {"name": "Blue", "colour": "#d86a4b", "bot": "gladiator", "units": [{"unit": "Hunchback HBK-4G.mtf", "gunnery": 4, "piloting": 5}]}],
    "board": "16x17_Grassland_1.board", "battles": 1, "seed": 5, "max_turns": 8}

NODE = r"""
const { chromium } = require('playwright');
const PORT = +process.argv[2], REC = require('fs').readFileSync(process.argv[3], 'utf8');   // a file: a record is too long for one argument (128 KB on Linux)
const out = []; const ok = (c, m) => { out.push((c ? 'PASS ' : 'FAIL ') + m); };
(async () => {
  const b = await chromium.launch(); const page = await (await b.newContext({ viewport: { width: 1000, height: 700 } })).newPage();
  const errs = []; page.on('pageerror', (e) => errs.push(String(e)));
  await page.goto(`http://127.0.0.1:${PORT}/play.html?replay=0`);
  await page.evaluate((rec) => localStorage.setItem('bm_replay', rec), REC);
  await page.goto(`http://127.0.0.1:${PORT}/play.html?replay=1`);
  await page.waitForFunction(() => typeof TT !== 'undefined' && TT._st && TT._st.steps && TT._st.steps.length > 3, null, { timeout: 60000 });
  await page.evaluate(() => { const st = TT._st; st.ti = st.pi = st.si = 0; redrawNow(); });
  await page.waitForTimeout(500);
  const past = await page.evaluate(() => ({ idx: TT.past(), eff: JSON.stringify(S.effects), kids: MV.layers.fx.children.length, flat: !MV.is3d() }));
  ok(past.idx === true, 'a past step is shown');
  ok(past.kids === 3, 'the past step shows its fire, minefield and smoke: ' + JSON.stringify(past));
  await page.evaluate(() => { const st = TT._st; st.ti = st.turns.length; st.pi = st.si = 0; redrawNow(); });
  await page.waitForTimeout(300);
  const live = await page.evaluate(() => ({ idx: TT.past(), kids: MV.layers.fx.children.length }));
  ok(live.idx === false && live.kids === 0, 'back at the live end the map shows none: ' + JSON.stringify(live));
  ok(errs.length === 0, 'no page error ' + errs.join(' '));
  console.log(out.join('\n')); await b.close();
})().catch((e) => { console.log(out.join('\n')); console.log('FAIL script: ' + e); process.exit(1); });
"""


def api(port, name, body):
    req = urllib.request.Request(f"http://127.0.0.1:{port}/api/{name}", data=json.dumps(body).encode(), method="POST")
    return json.loads(urllib.request.urlopen(req, timeout=120).read())


def main():
    if not shutil.which("node"):
        print("SKIPPED: no node"); return 77
    subprocess.run(["cargo", "build", "--release", "-q", "-p", "combatlab"], cwd=ENGINE, check=True, capture_output=True)
    s = socket.socket(); s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]; s.close()
    proc = subprocess.Popen([LAB, "--no-browser", "--port", str(port), "--web", os.path.join(ENGINE, "lab", "web")], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=dict(os.environ, BTSIM_ROOT=REPO))
    try:
        if "running" not in proc.stdout.readline():
            print("FAIL: combatlab did not start"); return 1
        rec = api(port, "history", {"setup": SETUP, "seed": 5, "sim": 1})   # a battle played again from its seed (the Lab's Replay tab does the same)
        if rec.get("error") or not rec.get("steps"):
            print("FAIL: history:", rec.get("error")); return 1
        end = {"orders": None, "seed": rec.get("seed")}
        hexes = sorted(rec["board"]["hexes"])
        fx = {"fires": [hexes[40]], "mines": [[hexes[41], 3]], "smoke": [[hexes[42], 2]]}
        for st in rec["steps"][:-1]:
            st["fx"] = fx
        meta = {"record": rec, "setup": SETUP, "orders": end.get("orders"), "seed": end.get("seed")}
        d = tempfile.mkdtemp(); js = os.path.join(d, "r.js"); open(js, "w").write(NODE); rf = os.path.join(d, "replay.json"); open(rf, "w").write(json.dumps(meta))
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        q = subprocess.run(["node", js, str(port), rf], capture_output=True, text=True, env=env, timeout=240)
        print(q.stdout.strip()); print(q.stderr.strip()[-600:])
        return 0 if q.returncode == 0 and "FAIL" not in q.stdout else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
