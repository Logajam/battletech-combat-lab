"""
tests/check_web_custom.py - CUSTOM UNITS on the Lab page (custom_units.js; Daniel, 2026-12-01: "Phones need custom mechs"), in a real browser
(headless Chromium through Playwright), with Mordel.Net's API stood in for by a scripted answer (no real key, no network):

    python tests/check_web_custom.py [--rebuild]

  1. the Custom units box: the key is sent in the X-API-Key header (never in the address), the list asks for mechs only (type=bm,im) and "owner=me"
     for the player's own units, the saved key and list survive a reload, a 429 answer is waited out;
  2. selected units are added to the team as custom units: the file's text travels in the entry, the engine gives it a Battle Value, it keeps its own
     name ("modified" is not added), and it comes back after a reload;
  3. the setup carries it (mtf_text + the custom mark), a second page that applies that setup (what the online lobby does) holds the same unit, and
     the browser's engine plays a battle with it;
  4. a picked .mtf file (a phone has no folder to copy into) is added the same way; a broken file answers in words.
Needs node + Playwright (global) and a built web_lab/ (built when missing). Exit code 0 = passed; 77 = skipped (no node / Playwright).
"""
import argparse
import http.server
import os
import shutil
import subprocess
import sys
import tempfile
import threading

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WEB = os.path.join(REPO_ROOT, "web_lab")


class Isolated(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        super().end_headers()

    def log_message(self, *a):
        pass


NODE = r"""
const { chromium } = require('playwright');
const fs = require('fs');
const [base, atlasFile] = process.argv.slice(2);
const atlas = fs.readFileSync(atlasFile, 'utf8');
const KEY = 'mn_' + '0123456789abcdef'.repeat(4);
const unitText = (chassis, model) => atlas.replace(/^chassis:.*$/m, 'chassis:' + chassis).replace(/^model:.*$/m, 'model:' + model);
const LIST = [
  { unit_type_short: 'bm', id: 11, name: 'Fakeone FK-1', mul_id: null, designer: 'Tester', privacy: 'public', canon: false, tons: 100, battle_value: 1500, created: 5, updated: 9 },
  { unit_type_short: 'bm', id: 12, name: 'Faketwo FK-2', designer: 'Tester', privacy: 'private', canon: false, tons: 100, battle_value: 1500, created: 6, updated: null },
  { unit_type_short: 'im', id: 13, name: 'Haulx HX-1', designer: 'Tester', privacy: 'public', canon: false, tons: 50, battle_value: 400, created: 7, updated: null },
];
const errs = [], seen = [];
const fail = (m) => { console.log('FAIL ' + m); process.exitCode = 1; };
const check = (c, m) => { if (!c) fail(m); else console.log('ok   ' + m); };
let rateLimitedOnce = false;
(async () => {
  const b = await chromium.launch();
  const ctx = await b.newContext({ viewport: { width: 1280, height: 900 } });
  // Mordel.Net, scripted: CORS open as the real one, the first unit file turned away once with a 429
  await ctx.route('https://www.mordel.net/**', async (route) => {
    const req = route.request(), url = new URL(req.url());
    const cors = { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'X-API-Key', 'Access-Control-Expose-Headers': 'Retry-After' };
    if (req.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: cors });
    seen.push({ path: url.pathname + url.search, key: req.headers()['x-api-key'] });
    if (url.pathname === '/api/v1/units') {
      return route.fulfill({ status: 200, headers: { ...cors, 'Content-Type': 'application/json' }, body: JSON.stringify({ status: 'OK', count: LIST.length, next_cursor: null, units: LIST }) });
    }
    const m = url.pathname.match(/units\/(bm|im)\/(\d+)\/files\/megamek/);
    if (m) {
      if (!rateLimitedOnce) { rateLimitedOnce = true; return route.fulfill({ status: 429, headers: { ...cors, 'Retry-After': '1', 'Content-Type': 'application/json' }, body: '{"status":"Error","message":"slow down"}' }); }
      const name = { 11: ['Fakeone', 'FK-1'], 12: ['Faketwo', 'FK-2'], 13: ['Haulx', 'HX-1'] }[m[2]];
      return route.fulfill({ status: 200, headers: { ...cors, 'Content-Type': 'text/plain; charset=utf-8' }, body: unitText(name[0], name[1]) });
    }
    return route.fulfill({ status: 404, headers: cors, body: '{}' });
  });
  const open = async (c) => {
    const p = await c.newPage();
    p.on('pageerror', (e) => errs.push(String(e)));
    await p.goto(base + '/index.html');
    await p.waitForFunction(() => window.crossOriginIsolated && typeof lab !== 'undefined' && lab.units && lab.units.length && lab.teams.length, null, { timeout: 90000 });
    return p;
  };
  const p = await open(ctx);

  // ---- 1. the box: key, list, search
  await p.click('#cu-open');
  check(await p.isVisible('#custom'), 'the Custom units box opens');
  await p.fill('#cu-key', KEY);
  await p.click('#cu-load');
  await p.waitForFunction(() => document.querySelectorAll('#cu-list tbody tr').length === 3, null, { timeout: 20000 });
  const listCall = seen.find((s) => s.path.startsWith('/api/v1/units?'));
  check(listCall && listCall.key === KEY, 'the key goes in the X-API-Key header');
  check(listCall && /type=bm,im|type=bm%2Cim/.test(listCall.path) && listCall.path.includes('owner=me'), 'the list asks for mechs only, the player\'s own: ' + (listCall && listCall.path));
  check(seen.every((s) => !/key|mn_/i.test(s.path)), 'the key never appears in an address');
  check(await p.evaluate(() => localStorage.getItem('combatlab.mordel.key')) === KEY, 'the key is kept in this browser');
  await p.fill('#cu-search', 'fake');
  check(await p.locator('#cu-list tbody tr').count() === 2, 'the name search narrows the list');
  await p.fill('#cu-search', '');

  // ---- 2. add two (one is turned away once with a 429 and waited out)
  await p.locator('#cu-list tbody tr').nth(0).click();
  await p.locator('#cu-list tbody tr').nth(1).click();
  await p.click('#cu-add');
  await p.waitForFunction(() => lab.teams[0].units.filter((u) => u.custom).length === 2, null, { timeout: 40000 });
  const units = await p.evaluate(() => lab.teams[0].units.filter((u) => u.custom).map((u) => ({ id: u.id, name: u.name, bv: u.bv, src: u.src, hasText: /Fakeone|Faketwo/.test(u.mtf) })));
  check(units.length === 2 && units.every((u) => u.hasText && typeof u.bv === 'number' && u.bv > 0), 'two custom units on the team, text carried, Battle Value from the engine: ' + JSON.stringify(units));
  check(units.every((u) => !/modified/i.test(u.name)) && units[0].id === 'custom:Mordel bm 11', 'a custom unit keeps its own name and source id');
  check(await p.evaluate(() => document.getElementById('cu-status').textContent.includes('2 added')), 'the box says what was added');

  // ---- 3. reload: the team, the key and the saved list come back
  await p.reload();
  await p.waitForFunction(() => window.crossOriginIsolated && typeof lab !== 'undefined' && lab.units && lab.units.length && lab.teams.length, null, { timeout: 90000 });
  await p.waitForTimeout(500);
  const back = await p.evaluate(() => lab.teams[0].units.filter((u) => u.custom).map((u) => ({ n: u.name, bv: u.bv, src: u.src })));
  check(back.length === 2 && back.every((u) => !/modified/i.test(u.n) && u.src.startsWith('Mordel bm ')), 'after a reload the custom units are still on the team, still custom: ' + JSON.stringify(back));
  await p.click('#cu-open'); await p.click('#cu-load');
  await p.waitForFunction(() => document.querySelectorAll('#cu-list tbody tr').length === 3, null, { timeout: 20000 });
  const listCalls = seen.filter((s) => s.path.startsWith('/api/v1/units?')).length;
  check(listCalls === 1, 'the saved list is used after the reload (Mordel asked once for the list, not again)');

  // ---- the setup carries it; a second page that applies it holds the same unit; the engine plays it
  const setup = await p.evaluate(() => { const s = setup(); s.teams[1].units = [{ unit: 'Awesome AWS-8Q.mtf', gunnery: 4, piloting: 5 }]; s.battles = 2; s.seed = 3; s.board = '16x17_Grassland_1.board'; s.teams[0].units = s.teams[0].units.filter((u) => u.custom).slice(0, 1); return s; });
  check(setup.teams[0].units[0].mtf_text && setup.teams[0].units[0].custom === 'Mordel bm 11', 'the setup carries the unit text and its source');
  const ctx2 = await b.newContext({ viewport: { width: 1280, height: 900 } });
  const q = await open(ctx2);
  await q.evaluate((s) => applySetup(s), setup);
  const other = await q.evaluate(() => lab.teams[0].units.map((u) => ({ custom: u.custom, n: u.name, src: u.src, bv: u.bv })));
  check(other.length === 1 && other[0].custom && other[0].src === 'Mordel bm 11' && !/modified/i.test(other[0].n), 'a second page applying the setup holds the same custom unit: ' + JSON.stringify(other));
  const res = await q.evaluate(async (s) => {
    const r = await LAB_WASM.api('run', { setup: s });
    if (r.error) return { error: r.error };
    let pr;
    do { await new Promise((t) => setTimeout(t, 100)); pr = await LAB_WASM.api('progress', { run: r.run }); } while (!pr.finished);
    const full = await LAB_WASM.api('results', { run: r.run, from: 1, to: 100 });
    return { battles: (full.battles || []).length, crashed: (full.crashed || []).length };
  }, setup);
  check(!res.error && res.battles === 2 && res.crashed === 0, 'the browser engine plays battles with the custom unit: ' + JSON.stringify(res));

  // ---- 4. a picked file (what a phone does) and a broken one
  await p.evaluate(() => { document.getElementById('custom').hidden = true; });
  const before = await p.evaluate(() => lab.teams[0].units.length);
  await p.setInputFiles('#ub-fileinput', [{ name: 'Filed FD-1.mtf', mimeType: 'text/plain', buffer: Buffer.from(unitText('Filed', 'FD-1')) }]);
  await p.waitForFunction((n) => lab.teams[lab.addTo].units.length > n || lab.teams[0].units.length > n, before, { timeout: 20000 });
  const filed = await p.evaluate(() => lab.teams.flatMap((t) => t.units).filter((u) => u.src && u.src.startsWith('file ')).map((u) => u.name));
  check(filed.length === 1 && filed[0].includes('Filed'), 'a picked .mtf file is added as a custom unit: ' + JSON.stringify(filed));
  const bad = await p.evaluate(() => customFromText('this is not a unit', 'file x'));
  check(bad.error && typeof bad.error === 'string', 'a broken file answers in words: ' + bad.error);

  // ---- forget the key
  await p.click('#cu-open'); await p.click('#cu-forget');
  check(await p.evaluate(() => localStorage.getItem('combatlab.mordel.key')) === null, 'Forget key removes it');
  check(errs.length === 0, 'no page errors' + (errs.length ? ': ' + errs.join(' | ') : ''));
  await b.close();
  console.log(process.exitCode ? 'FAILED' : 'CUSTOM OK');
})().catch((e) => { console.log('CRASH ' + (e && e.stack || e)); process.exit(1); });
"""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--rebuild", action="store_true")
    a = ap.parse_args()
    if not shutil.which("node"):
        print("SKIPPED: no node"); return 77
    if a.rebuild or not os.path.exists(os.path.join(WEB, "combatlab.wasm")):
        subprocess.check_call([sys.executable, os.path.join(REPO_ROOT, "tools", "build_web_lab.py")])
    handler = lambda *args, **kw: Isolated(*args, directory=WEB, **kw)
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{srv.server_address[1]}"
    d = tempfile.mkdtemp()
    js = os.path.join(d, "custom.js"); open(js, "w").write(NODE)
    node_path = subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()
    if not os.path.isdir(os.path.join(node_path, "playwright")):
        print("SKIPPED: no global Playwright for node"); return 77
    env = {**os.environ, "NODE_PATH": node_path}
    atlas = os.path.join(REPO_ROOT, "data", "Atlas AS7-K.mtf")
    r = subprocess.run(["node", js, base, atlas], capture_output=True, text=True, env=env, timeout=900)
    sys.stdout.write(r.stdout); sys.stderr.write(r.stderr[-2000:])
    if "Cannot find module 'playwright'" in r.stderr:
        print("SKIPPED: no Playwright for node"); return 77
    ok = r.returncode == 0 and "CUSTOM OK" in r.stdout
    print("PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
