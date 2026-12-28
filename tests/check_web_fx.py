"""
tests/check_web_fx.py - THE FIELD EFFECTS ON THE MAP (the owner, 2026-12-10: ECM wall and jamming dashes, Active Probe pings, still network waves).

    python tests/check_web_fx.py [--rebuild]

Needs node + Playwright and a built web_lab/ (built when missing). Starts a battle in which BOTH sides field a Revenant UBM-2R4 (Guardian ECM and a Beagle
Active Probe), opens the real play page and checks, in the flat map and in the 3D tabletop:
  1. the engine sends each unit's `ecm_r` (6) and `probe_r` (a range above 0);
  2. an ECM field and a probe field are drawn for them (`data-fx` groups), the ECM's dashes are drawn and CHANGE over time (the loop of fixed patterns),
     the dashes stay horizontal (every segment is `h`), and the probe has its three rings;
  3. in 3D the wall is drawn (the bands are taller than the ground line); in the flat map there is no wall;
  4. a unit's effects come up to full strength when it is selected and rest at 22% otherwise;
  5. the network lines are still waves (no animation) and no page error.
Exit code 0 = every check passed; 77 = skipped (no node / Playwright / wasm32 target).
"""
import argparse, http.server, json, os, socket, subprocess, sys, tempfile, threading

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WEB = os.path.join(REPO_ROOT, "web_lab")
SETUP = {"teams": [
    {"name": "Red", "colour": "#4b8fd8", "bot": "human", "units": [{"unit": "meks/3145/Republic/Revenant UBM-2R4.mtf", "gunnery": 4, "piloting": 5}, {"unit": "Griffin GRF-1N.mtf", "gunnery": 4, "piloting": 5}]},
    {"name": "Blue", "colour": "#d86a4b", "bot": "gladiator", "units": [{"unit": "meks/3145/Republic/Revenant UBM-2R4.mtf", "gunnery": 4, "piloting": 5}]}],
    "board": "16x17_Grassland_1.board", "battles": 1, "seed": 11, "max_turns": 100}


def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p


class Quiet(http.server.ThreadingHTTPServer):
    def handle_error(self, request, client_address):
        pass


class Isolated(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        super().end_headers()

    def log_message(self, *a):
        pass


NODE = r"""
const { chromium } = require('playwright');
(async () => {
  const [base, setupFile] = process.argv.slice(2); const setup = JSON.parse(require('fs').readFileSync(setupFile));
  const out = { errors: [] };
  const b = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', '--enable-webgl'] });
  const open = async (query) => {
    const ctx = await b.newContext({ viewport: { width: 1000, height: 760 } });
    const page = await ctx.newPage(); page.on('pageerror', (e) => out.errors.push(String(e))); page.on('console', (m) => { if (m.type() === 'error' && !/WebGL|GPU/i.test(m.text())) out.errors.push(m.text()); });
    await page.goto(base + '/index.html'); await page.evaluate((s) => localStorage.setItem('bm_play_setup', JSON.stringify(s)), setup);
    await page.goto(base + '/play.html' + query);
    await page.waitForFunction(() => window.__bm && (window.__bm.req || window.__bm.over), null, { timeout: 120000 });
    await page.evaluate(() => { const spots = ['0506', '0508', '0910', '1012', '0612']; S.units.forEach((u, i) => { if (!u.hex) u.hex = spots[i % spots.length]; }); redrawNow(); });
    await page.waitForTimeout(900);
    return page;
  };
  const look = (page) => page.evaluate(async () => {
    const q = (s) => [...document.querySelectorAll(s)];
    const r = { ecm_r: S.units.map((u) => u.ecm_r), probe_r: S.units.map((u) => u.probe_r) };
    r.ecmGroups = q('[data-fx^="ecm"]').length; r.probeGroups = q('[data-fx^="probe"]').length;
    const dash = q('[data-fx^="ecm"] g[clip-path] path')[0];
    r.dash = !!dash; r.dashD1 = dash ? dash.getAttribute('d') : '';
    r.dashHorizontal = dash ? /^(M[-\d. ]+h[-\d.]+)+$/.test(dash.getAttribute('d') || 'M0 0h1') : false;
    r.rings = q('[data-fx^="probe"] polygon').length;
    r.wall = q('[data-fx] path.fx-shim').length;
    const strengths = (grp) => q('[data-fx^="' + grp + '"]').map((g) => { const ls = [...g.querySelectorAll(':scope > path')].filter((p) => p.getAttribute('stroke') && p.getAttribute('stroke').startsWith('#5f') || p.getAttribute('stroke') === '#ffd630'); return ls.length ? +ls[0].getAttribute('stroke-opacity') : -1; });
    r.ecmLine = strengths('ecm'); r.probeLine = strengths('probe');
    r.netAnimated = q('[data-net] animate, [data-net] animateTransform').length; r.netPaths = q('[data-net] path').length;
    // an Artemis attack declared on an ECM carrier flares that ECM's wall (Core p.200); a unit with neither Artemis nor Narc does not
    const a0 = S.units[0], tg = S.units.find((u) => u.team !== a0.team && u.ecm_r > 0), keep = window.attacksOfLatestTurn;
    window.attacksOfLatestTurn = () => [{ a: a0.name, t: tg.name, kind: 'weapons', shots: 1, hits: 0, lines: [], turn: 1 }];
    a0.artemis = false; a0.narc = false; redrawNow(); r.flareNone = q('.fx-hot').length;
    a0.artemis = true; redrawNow(); r.flareArtemis = q('[data-fx^="ecm"] .fx-hot').length;
    a0.artemis = false; a0.narc = true; redrawNow(); r.flareNarc = q('[data-fx^="ecm"] .fx-hot').length;
    window.attacksOfLatestTurn = keep; a0.narc = false; redrawNow();
    // the patterns loop every 1.6 s, so ONE later look can land on the first one again: look until it differs (at most 3 s)
    for (let i = 0; i < 30; i++) { await new Promise((res) => setTimeout(res, 100)); const d2 = q('[data-fx^="ecm"] g[clip-path] path')[0]; r.dashD2 = d2 ? d2.getAttribute('d') : ''; if (r.dashD2 !== r.dashD1) break; }
    return r;
  });
  for (const view of ['top', '3d']) {
    const page = await open('?view=' + view);
    const first = await look(page);
    // select the first unit (a Raven): its effects come up
    await page.evaluate(() => { const u = S.units[0]; S.sel = u.id; redrawNow(); });
    await page.waitForTimeout(300);
    const sel = await look(page);
    out[view] = { first, sel }; await page.close();
  }
  console.log(JSON.stringify(out)); await b.close();
})();
"""


def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--rebuild", action="store_true"); a = ap.parse_args()
    if shutil_which("node") is None:
        print("SKIP: no node"); return 77
    if a.rebuild or not os.path.exists(os.path.join(WEB, "battlerom.wasm")):
        subprocess.check_call([sys.executable, os.path.join(REPO_ROOT, "tools", "build_web_lab.py")])
    port = free_port(); os.chdir(WEB); srv = Quiet(("127.0.0.1", port), Isolated); threading.Thread(target=srv.serve_forever, daemon=True).start()
    d = tempfile.mkdtemp(); js = os.path.join(d, "t.js"); sf = os.path.join(d, "s.json"); open(js, "w").write(NODE); json.dump(SETUP, open(sf, "w"))
    env = dict(os.environ); g = subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip(); env["NODE_PATH"] = g
    p = subprocess.run(["node", js, f"http://127.0.0.1:{port}", sf], capture_output=True, text=True, env=env, timeout=600)
    if p.returncode != 0 or not p.stdout.strip():
        print(p.stdout, p.stderr); return 77 if "Cannot find module" in p.stderr else 1
    out = json.loads(p.stdout.strip().splitlines()[-1]); fails = []

    def check(ok, msg):
        print(("PASS " if ok else "FAIL ") + msg)
        if not ok: fails.append(msg)
    check(not out["errors"], "no page error " + str(out["errors"][:2]))
    for view in ("top", "3d"):
        f, s = out[view]["first"], out[view]["sel"]
        check(6 in f["ecm_r"] and 4 in f["probe_r"], f"[{view}] the engine sends ecm_r 6 and probe_r 4 ({f['ecm_r']}, {f['probe_r']})")
        check(f["ecmGroups"] >= 2 and f["probeGroups"] >= 1, f"[{view}] ECM fields ({f['ecmGroups']}) and the probe field ({f['probeGroups']}) are drawn")
        check(f["dash"] and f["dashHorizontal"], f"[{view}] the jamming dashes are drawn and every dash is horizontal")
        check(f["dashD2"] != f["dashD1"], f"[{view}] the dashes change over time (the loop of fixed patterns)")
        check(f["rings"] == 3 * f["probeGroups"], f"[{view}] the probe has its three rings ({f['rings']})")
        check((f["wall"] > 0) == (view == "3d"), f"[{view}] the wall stands up in 3D only ({f['wall']} bands)")
        check(f["netAnimated"] == 0, f"[{view}] the network waves do not animate ({f['netPaths']} paths)")
        check(f["flareNone"] == 0 and f["flareArtemis"] > 0 and f["flareNarc"] > 0, f"[{view}] ECM flares for an Artemis or Narc attack on an ECM carrier, and not otherwise ({f['flareNone']}, {f['flareArtemis']}, {f['flareNarc']})")
        lv = [x for x in s["ecmLine"] if x >= 0]
        check(lv and min(lv) < 0.25 and max(lv) >= 0.85, f"[{view}] one ECM unit is looked at (full strength) and the other rests at 22% ({lv})")
    return 1 if fails else 0


def shutil_which(n):
    import shutil; return shutil.which(n)


if __name__ == "__main__":
    sys.exit(main())
