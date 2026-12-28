"""
tests/check_web_tabletop.py - THE 3D TABLETOP VIEW IN THE BROWSER BUILD (PROJECT_MAP P10, build step 2: the board preview).

    python tests/check_web_tabletop.py [--rebuild]

Needs node + Playwright and a built web_lab/ (built when missing; it needs the wasm32 target). Serves web_lab/ the way a real host does and
drives the real play page (play.html) in headless Chromium with software WebGL:
  1. the flat view (?view=top) does NOT download three.js; with no choice made the 3D view is the default (the owner, 2026-11-25), and a browser without WebGL quietly keeps the flat map;
  2. ?view=3d loads three.js and tabletop.js, builds the board from the engine's own board data (one tile for every hex, the terrain art in
     place), and draws it (the canvas is not empty);
  3. the camera answers the page's gestures through the map view: the wheel zooms, one finger pans, a right-drag turns and tilts, two fingers
     twist and tilt, the tilt button cycles, the fit button fits; a long press on a hex opens the hex card (the view finds the hex under the
     finger); the Menu item switches back to the flat view and the flat layers are shown again;
  4. a browser with no WebGL keeps the flat map, says so, and has no page error.
Exit code 0 = every check passed; 77 = skipped (no node / Playwright / wasm32 target).
"""
import argparse, http.server, json, os, shutil, socket, subprocess, sys, tempfile, threading

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WEB = os.path.join(REPO_ROOT, "web_lab")
SETUP = {"teams": [
    {"name": "Red", "colour": "#4b8fd8", "bot": "human", "units": [{"unit": "Atlas AS7-K.mtf", "gunnery": 4, "piloting": 5}]},
    {"name": "Blue", "colour": "#d86a4b", "bot": "gladiator", "units": [{"unit": "Awesome AWS-8Q.mtf", "gunnery": 4, "piloting": 5}]}],
    "board": "16x17_Military_Base_1.board", "battles": 1, "seed": 11, "max_turns": 100}


def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p


class Quiet(http.server.ThreadingHTTPServer):
    def handle_error(self, request, client_address):   # a browser closing a connection is not an error here
        pass


class Isolated(http.server.SimpleHTTPRequestHandler):
    """Static files plus the headers that make a page cross-origin isolated (what coi-sw.js adds on a real host)."""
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
  const open = async (query, noWebgl, st) => {
    const ctx = await b.newContext({ viewport: { width: 1000, height: 760 } });
    if (noWebgl) await ctx.addInitScript(() => { const g = HTMLCanvasElement.prototype.getContext; HTMLCanvasElement.prototype.getContext = function (t, ...a) { return /webgl/i.test(t) ? null : g.call(this, t, ...a); }; });
    const page = await ctx.newPage(); page.on('pageerror', (e) => out.errors.push(String(e))); page.on('console', (m) => { if (m.type() === 'error' && !/WebGL|GPU/i.test(m.text())) out.errors.push(m.text().slice(0, 160)); });
    await page.goto(base + '/index.html'); await page.evaluate((s) => localStorage.setItem('bm_play_setup', JSON.stringify(s)), st || setup);
    await page.goto(base + '/play.html' + query);
    await page.waitForFunction(() => window.__bm && (window.__bm.req || window.__bm.over), null, { timeout: 120000 });
    return page;
  };
  // ---- 1: the flat view is the default and loads no three.js
  let page = await open('?view=top');
  out.flat = await page.evaluate(() => ({ mode: MV.mode, three: typeof THREE !== 'undefined', tabletop: !!document.getElementById('tabletop'), hexes: document.querySelectorAll('#map [data-hex]').length }));
  await page.close();
  page = await open(''); await page.waitForFunction(() => MV.mode === '3d', null, { timeout: 20000 }).catch(() => {});
  out.dflt = await page.evaluate(() => ({ mode: MV.mode }));
  await page.close();
  // ---- 2 and 3: ?view=3d
  page = await open('?view=3d');
  await page.waitForFunction(() => document.querySelector('#tabletop canvas'), null, { timeout: 30000 }); await page.waitForTimeout(1500);
  out.t3d = await page.evaluate(() => { const V = MV.tabletop().three, c = document.querySelector('#tabletop canvas'); return { mode: MV.mode, hexes: V.M.list.length, tiles: V.tilesS.count + V.tilesG.count, caps: Object.keys(V.caps).length, props: (V.propSets || []).length, canvas: [c.width, c.height], flatHidden: MV.layers.map.style.display === 'none' }; });
  // the picture is not empty: count the pixels that differ from the corner's background
  out.pixels = await page.evaluate(async () => { const c = document.querySelector('#tabletop canvas'); MV.tabletop().render(); const t = document.createElement('canvas'); t.width = 64; t.height = 32; const g = t.getContext('2d'); g.drawImage(c, 0, 0, 64, 32); const d = g.getImageData(0, 0, 64, 32).data; let n = 0; for (let i = 0; i < d.length; i += 4) if (d[i + 3] > 20 && (d[i] > 40 || d[i + 1] > 40 || d[i + 2] > 40)) n++; return n; });
  const cam = () => page.evaluate(() => { const c = MV.tabletop().camera; return { yaw: c.yaw, tilt: c.tilt, dist: c.dist, tx: c.tx, tz: c.tz }; });
  const box = await page.locator('#map').boundingBox(), cx = box.x + box.width / 2, cy = box.y + box.height / 2;
  const c0 = await cam(); await page.mouse.move(cx, cy); await page.mouse.wheel(0, -300); await page.waitForTimeout(250); const c1 = await cam(); out.wheel = [c0.dist, c1.dist];
  await page.mouse.down(); await page.mouse.move(cx + 80, cy + 40, { steps: 6 }); await page.mouse.up(); await page.waitForTimeout(200); const c2 = await cam(); out.pan = [c1.tx, c1.tz, c2.tx, c2.tz];
  await page.mouse.move(cx, cy); await page.mouse.down({ button: 'right' }); await page.mouse.move(cx + 100, cy - 40, { steps: 6 }); await page.mouse.up({ button: 'right' }); await page.waitForTimeout(200); const c3 = await cam(); out.orbit = [c2.yaw, c2.tilt, c3.yaw, c3.tilt];
  const two = (kind) => page.evaluate(async (kind) => {
    const el = document.getElementById('map'), r = el.getBoundingClientRect(), mk = (type, id, x, y) => el.dispatchEvent(new PointerEvent(type, { pointerId: id, pointerType: 'touch', clientX: r.left + x, clientY: r.top + y, bubbles: true, button: 0, buttons: 1 }));
    const cx = r.width / 2, cy = r.height / 2, A = [cx - 80, cy], B = [cx + 80, cy]; mk('pointerdown', 11, ...A); mk('pointerdown', 12, ...B);
    for (let i = 1; i <= 14; i++) { const f = i / 14; let a, b; if (kind === 'twist') { const th = 35 * f * Math.PI / 180; a = [cx - 80 * Math.cos(th), cy - 80 * Math.sin(th)]; b = [cx + 80 * Math.cos(th), cy + 80 * Math.sin(th)]; } else { a = [A[0], A[1] + 60 * f]; b = [B[0], B[1] + 60 * f]; }
      mk('pointermove', 11, ...a); mk('pointermove', 12, ...b); await new Promise((r) => setTimeout(r, 10)); }
    mk('pointerup', 11, 0, 0); mk('pointerup', 12, 0, 0); }, kind);
  await two('twist'); await page.waitForTimeout(200); const c4 = await cam(); out.twist = [c3.yaw, c4.yaw];
  await two('tilt'); await page.waitForTimeout(200); const c5 = await cam(); out.tilt = [c4.tilt, c5.tilt];
  // FIGURES (unit_figs.js): a 'Mech whose chassis has a model stands as one, any other keeps its token; the torso turns alone; a step ends where the page put the unit; the switch puts the token back
  out.figs = await page.evaluate(async () => {
    const V = MV.tabletop().three, M = window.UNIT_MODELS, wait = (ms) => new Promise((r) => setTimeout(r, ms)), r = { models: M ? Object.keys(M.models).length : 0 };
    // units with a model, found through the catalog: the lightest and the heaviest on two legs, and the one on three
    const all = (await (await fetch('catalog.json')).json()).units.filter((c) => M.models[window.UnitFigs.keyOf(c.name)] && !c.kind).sort((a, b) => a.tons - b.tons || (a.name < b.name ? -1 : 1)), legs3 = (c) => JSON.stringify(M.models[window.UnitFigs.keyOf(c.name)].map((q) => q[0])).includes('hip_C');
    const two = all.filter((c) => !legs3(c)), LIGHT = two[0], HEAVY = two.find((c) => c.chassis === 'Flashman').name /* its crown is its highest point: no antenna over it */, THREE_LEGS = all.find(legs3).name;
    // every 'Mech of the site has a body (the owner, 2026-12-25: "I want all the models on the public site"); its file comes when the unit is first shown
    { const cat = (await (await fetch('catalog.json')).json()).units.filter((c) => !c.kind); r.without = cat.filter((c) => !window.UnitFigs.keyOf(c.name)).map((c) => c.name).slice(0, 5); const far = cat.find((c) => !M.models[window.UnitFigs.keyOf(c.name)]), was = MV.figured({ mech: far.name }); await window.UnitFigs.ready(far.name); r.fetched = [was, MV.figured({ mech: far.name })]; }
    const u = { id: 901, hex: '0808', facing: 'N', torso: 'NE', tons: 40, colour: '#4b8fd8', mech: LIGHT.name }, w = { ...u, id: 902, hex: '0303', mech: 'Nobody X', torso: 'N' }, was = V.unitList;
    const show = (l) => { MV.tabletop().setUnits(l); MV.tabletop().render(); };
    r.three = MV.figured({ ...u, mech: THREE_LEGS }); r.which = [MV.figured(u), MV.figured(w), MV.figured({ ...u, kind: { type: 'tracked' } }), MV.figured({ ...u, mech: LIGHT.chassis + ' II X-1' })];
    show([u, w]); await wait(500); let f = V.figs.get(901); r.figs = V.figs.size; r.pieces = Object.keys(f.J).length; r.twist = Math.round(f.J.waist_turn.rotation.y * 180 / Math.PI); r.legs = f.J.hip_L.rotation.x;
    MV.figPace(300); show([{ ...u, hex: '0809' }, w]); V.figTick(performance.now() + 120); /* the step's middle, by the figure's own clock: a slow machine could be past its end after a real wait */ f = V.figs.get(901); r.mid = [Math.round(f.root.position.z), Math.abs(f.J.hip_L.rotation.x) > 0.02]; await wait(900); MV.tabletop().render(); r.end = [Math.round(f.root.position.z), +f.J.hip_L.rotation.x.toFixed(3)]; MV.figPace(0);
    { const tall = (t, m) => { show([{ ...u, id: 904, tons: t, mech: m, torso: 'N' }]); const b = V.figs.get(904).body; return (new THREE.Box3().setFromObject(b).max.y - b.position.y + V.figBase) / (V.baseH / 2); }; r.levels = [20, 100, 125, 200].map((t) => tall(t, HEAVY)).map((v) => Math.round(v * 100) / 100); }
    { const wire = (more) => { show([{ ...u, id: 905, ...more }]); let m = null; V.figs.get(905).root.traverse((o) => { if (o.userData.guide) m = o; }); r.wireMesh = m; return m ? [m.userData.guide, m.material.opacity] : null; }; r.guide = [wire({ tons: 55 }), wire({ tons: 55, sel: true }), wire({ tons: 125 }), wire({ tons: 55, prone: true })];
      // count the guide's own pixels, painted magenta: as drawn, with the mask off, with the body away
      wire({ tons: 100 }); const m = r.wireMesh, b = V.figs.get(905).body, cv = document.createElement('canvas'), src = V.renderer.domElement; delete r.wireMesh; cv.width = src.width; cv.height = src.height;
      const cx = cv.getContext('2d', { willReadFrequently: true }), count = () => { V.renderer.render(V.scene, V.camera); cx.clearRect(0, 0, cv.width, cv.height); cx.drawImage(src, 0, 0); const d = cx.getImageData(0, 0, cv.width, cv.height).data; let n = 0; for (let i = 0; i < d.length; i += 4) if (d[i] > 180 && d[i + 1] < 90 && d[i + 2] > 180) n++; return n; };
      m.material.color.set(0xff00ff); m.material.opacity = 1; const drawn = count(); m.material.stencilFunc = THREE.AlwaysStencilFunc; m.material.needsUpdate = true; const across = count(); b.visible = false; r.wirePx = [drawn, across, count()]; b.visible = true; }
    // the feet of a three-legged one on the small base of a shared hex: how far the farthest corner of a foot is out, in base radii (1 = the edge of the hex base)
    { show([{ ...u, id: 906, tons: 125, mech: THREE_LEGS, r: 0.627, dx: -0.37, dy: 0 }]); const f = V.figs.get(906), c = f.body.position, v = new THREE.Vector3(); let far = 0; f.root.updateMatrixWorld(true);
      for (const s of ['L', 'R', 'C']) f.J['ankle_' + s].traverse((o) => { if (!o.isMesh) return; const a = o.geometry.getAttribute('position'); for (let i = 0; i < a.count; i++) { v.fromBufferAttribute(a, i).applyMatrix4(o.matrixWorld);
        for (let k = 0; k < 6; k++) { const an = (30 + 60 * k) * Math.PI / 180; far = Math.max(far, ((v.x - c.x) * Math.cos(an) + (v.z - c.z) * Math.sin(an)) / (f.r * Math.cos(Math.PI / 6))); } } });
      r.feet = Math.round(far * 100) / 100; }
    // bases that share a hex: a 'Mech and three others, two tanks, two 'platoons': none may touch another or leave the hex; infantry is round and has a front only when it serves guns
    { const keepU = S.units, mk = (id, family, ut) => ({ id, name: 'x' + id, mech: 'x', hex: '0808', facing: 'N', tons: family ? 50 : 75, team: 0, kind: family ? { family, type: 'tracked', tons: 50, strength: 28 } : undefined, ut: ut || {} });
      const corners = (u) => { const p = PT.place(u), n = PT.round(u) ? 24 : 6; return Array.from({ length: n }, (_, i) => [p.dx + (p.r || 0.8) * Math.cos(i * 2 * Math.PI / n), p.dy + (p.r || 0.8) * Math.sin(i * 2 * Math.PI / n)]); };
      const span = (P, x, y) => { const v = P.map((q) => q[0] * x + q[1] * y); return [Math.min(...v), Math.max(...v)]; };
      const apart = (A, B) => { let best = -9; for (let d = 0; d < 180; d += 2) { const x = Math.cos(d * Math.PI / 180), y = Math.sin(d * Math.PI / 180), a = span(A, x, y), b = span(B, x, y); best = Math.max(best, a[0] - b[1], b[0] - a[1]); } return best; };
      const tile = Array.from({ length: 6 }, (_, k) => [Math.cos((30 + 60 * k) * Math.PI / 180), Math.sin((30 + 60 * k) * Math.PI / 180)]);
      r.shared = [['', 'vehicle', 'vehicle', 'infantry'], ['', 'infantry', 'infantry', 'infantry'], ['', 'vehicle', 'vehicle', 'vehicle'], ['vehicle', 'vehicle'], ['infantry', 'vehicle', 'infantry']].map((set, n) => {
        S.units = set.map((f, i) => mk(950 + 10 * n + i, f)); const C = S.units.map(corners); let gap = 9, out = -9; C.forEach((A, i) => { C.forEach((B, j) => { if (j > i) gap = Math.min(gap, apart(A, B)); }); tile.forEach(([x, y]) => { out = Math.max(out, span(A, x, y)[1] - Math.sqrt(3) / 2); }); });
        return [Math.round(gap * 1000) / 1000, Math.round(out * 1000) / 1000]; });
      const foot = mk(860, 'infantry'), guns = mk(861, 'infantry', { faces: true }), tank = mk(862, 'vehicle'); S.units = [foot]; r.front = [foot, guns, tank].map((q) => [PT.round(q), PT.faces(q)]);
      show([foot, guns, tank].map((q, i) => ({ id: q.id, hex: ['0808', '0810', '0812'][i], facing: 'N', tons: 50, colour: '#4b8fd8', mech: 'x', ...PT.piece(q) }))); r.fronts = V.units.children.filter((o) => o.material && o.material.map && o.material.map === V.units.children.map((c) => c.material && c.material.map).find((m) => m && m.wrapS === THREE.RepeatWrapping)).length;
      S.units = keepU; }
    // three legs: left, right, middle, and the two that do not step stay on the ground
    const t3 = (hex) => show([{ ...u, id: 903, mech: THREE_LEGS, torso: 'N', facing: 'S', hex }]); r.steps = []; r.lifted = []; t3('0808'); MV.figPace(200);
    for (const hex of ['0809', '0810', '0811', '0812']) { t3(hex); const f3 = V.figs.get(903); r.steps.push('LRC'[f3.foot]); V.figTick(performance.now() + 100); f3.root.updateMatrixWorld(true);
      const y = ['L', 'R', 'C'].map((s) => f3.J['ankle_' + s].getWorldPosition(new THREE.Vector3()).y), lo = Math.min(...y), size = V.baseH / 10; r.lifted.push(y.map((v) => (v - lo > 0.5 * size ? 1 : v - lo < 0.05 * size ? 0 : '?')).join('')); V.figTick(performance.now() + 230); }
    { const f3 = V.figs.get(903), was = f3.body.rotation.y; show([{ ...u, id: 903, mech: THREE_LEGS, torso: 'SW', facing: 'SW', hex: '0812' }]); V.figTick(performance.now() + 900); r.turn3 = [Math.round((f3.body.rotation.y - was) * 180 / Math.PI), Math.round(f3.J.waist_turn.rotation.y * 180 / Math.PI)]; }
    MV.figPace(0);
    MV.tabletop().set({ models: false }); r.off = MV.figured(u); MV.tabletop().set({ models: true }); show(was || []); return r; });
  // THE FREE CAMERA AND THE ORBIT (tabletop.js)
  { await page.click('#zfit'); await page.waitForTimeout(400); const st = () => page.evaluate(() => { const c = MV.tabletop().camera; return { tilt: c.tilt, dist: c.dist, tx: c.tx, yaw: c.yaw, under: MV.under() }; }), f = (out.free = {});
    f.was = await page.evaluate(() => [MV.free(), MV.orbit()]); await page.click('#zfree'); f.on = await page.evaluate(() => MV.free());
    await page.evaluate(() => { const T = MV.tabletop(), c = T.camera; c.dist = 300; T.orbitBy(0, -360); T.render(); }); const low = await st(); f.tilt = low.tilt; f.under = low.under;
    const look = () => page.evaluate(() => { const V = MV.tabletop().three, op = [], solid = []; V.stat.traverse((o) => { if (o.isMesh && o.visible) op.push(...[o.material].flat().map((m) => m.opacity)); }); for (const g of V.figs.values()) for (const j of Object.values(g.J)) for (const o of j.children) if (o.isMesh) solid.push(o.material.opacity); return { op: Math.max(...op), solid: Math.min(1, ...solid) }; });
    const l = await look(); f.glass = l.op <= 0.121; f.solid = l.solid === 1; f.hexAt = await page.evaluate(([x, y]) => MV.hexAt(x, y), [cx, cy]);
    f.tap = await page.evaluate(([x, y]) => { let n = 0; const s = document.getElementById('map'), on = (e) => { if (!e.defaultPrevented) n++; }; for (const t of [s.firstElementChild || s, s]) { t.addEventListener('click', on); t.dispatchEvent(new MouseEvent('click', { clientX: x, clientY: y, bubbles: true, cancelable: true })); t.removeEventListener('click', on); } return n; }, [cx, cy]);
    f.held = await page.evaluate(async () => { const c = MV.tabletop().camera, a = [c.tx, c.tz, c.dist, c.tilt].join(); MV.centreOn('0101'); MV.focusOn(['0101', '0202'], 2); MV.fit(); MV.followStart(); MV.follow('0101', '0202', 0.5, 0.2); MV.followEnd(true); await new Promise((r) => setTimeout(r, 400)); return a === [c.tx, c.tz, c.dist, c.tilt].join(); });
    await page.evaluate(() => { for (let i = 0; i < 30; i++) MV.zoom(0.8); }); f.near = (await st()).dist; await page.click('#zfree'); await page.waitForFunction(() => !MV.under(), null, { timeout: 5000 }).catch(() => {}); await page.waitForTimeout(200); const b2 = await st(); f.back = [b2.tilt, b2.dist, b2.under]; f.clear = (await look()).op > 0.5;
    await page.click('#zfit'); await page.waitForTimeout(400); const y0 = (await st()).yaw; await page.click('#zorbit'); await page.waitForTimeout(1500); const y1 = (await st()).yaw, on = await page.evaluate(() => MV.orbit());
    await page.mouse.move(cx, cy); await page.mouse.down({ button: 'right' }); await page.mouse.move(cx + 30, cy, { steps: 3 }); await page.mouse.up({ button: 'right' }); f.orbit = [Math.abs(y1 - y0), on, ...(await page.evaluate(() => [MV.orbit(), document.getElementById('zorbit').getAttribute('aria-pressed') === 'true']))]; await page.click('#zfit'); await page.waitForTimeout(400); }
  // a drag whose moves reach a page that is busy for longer than a long press (a slow 3D frame) is still a drag: it opened the inspector (CR-SLOW-DRAG)
  await page.mouse.move(cx, cy); await page.mouse.down(); const busy = page.evaluate(() => { const t = performance.now(); while (performance.now() - t < 900); }); await page.mouse.move(cx + 60, cy + 20, { steps: 3 }); await busy; await page.waitForTimeout(700);
  out.slowDrag = await page.evaluate(() => ({ opened: document.getElementById('insp').classList.contains('open') })); await page.mouse.up(); if (out.slowDrag.opened) await page.keyboard.press('Escape'); await page.waitForTimeout(300);
  await page.locator('#ztilt').click(); await page.waitForTimeout(150); const c6 = await cam(); out.tiltBtn = [c5.tilt, c6.tilt];
  await page.locator('#zfit').click(); await page.waitForTimeout(300); out.fit = await cam();
  out.hexAt = await page.evaluate(([x, y]) => MV.hexAt(x, y), [cx, cy]);
  await page.mouse.move(cx, cy); await page.mouse.down();
  // held until the card opens, 10 s at most: on a busy machine one slow 3D frame outlasted a fixed 0.9 s, so the page saw press and release together
  await page.waitForFunction(() => document.getElementById('insp').classList.contains('open'), null, { timeout: 10000 }).catch(() => {});
  await page.mouse.up(); await page.waitForTimeout(200);
  // the overlay UI (Section 14, L5): a long press opens the inspector on that hex
  out.card = await page.evaluate(() => { const c = document.getElementById('insp'); return c.classList.contains('open') ? c.querySelector('.t2').textContent.replace(/^(Hex|Context) · /, "").replace(/^hex/, "Hex").slice(0, 30) : null; });
  await page.keyboard.press('Escape');
  // units: pieces in the scene, the page's marks projected over them, and redrawn when the camera moves
  out.units = await page.evaluate(async () => {
    MV.setUnits([{ id: 1, hex: '0909', facing: 'SE', tons: 100, colour: '#4b8fd8', mech: 'Atlas AS7-K', sel: true }, { id: 2, hex: '0910', facing: 'N', tons: 35, colour: '#d86a4b', mech: 'Nobody X' }]);
    const V = MV.tabletop().three, n0 = V.units ? V.units.children.length : 0; await new Promise((r) => setTimeout(r, 300));   // counted at once: a model that comes makes the page draw its own units again
    const poly = () => document.querySelector('#map polygon[points]'); const at = MV.at('0909'), p = MV.pt('0909', 1, 0);
    const tl = (() => { const d = document.createElement('div'); d.innerHTML = pageHtml('Options', {}); return d.querySelectorAll('[data-act="t3"]').length; })(); localStorage.setItem('bm_t_relief', '400'); MV.setting({ relief: 400 }); await new Promise((r) => setTimeout(r, 200));
    return { looks: tl, relief: MV.tabletop().settings.relief, pieces: n0, sprites: Object.keys(window.MECH_SPRITES || {}).length, at, east: p[0] - at[0], scale: MV.scale('0909'), k: MV.k(), hexPts: MV.hexPts('0909').split(' ').length };
  });
  await page.click('#pnE [data-act="menu"]'); await page.locator('#menu [data-act="menu-sec"][data-v="View"]').click(); await page.locator('#menu [data-act="view3d"]').click(); await page.waitForTimeout(600);
  out.back = await page.evaluate(() => ({ mode: MV.mode, canvas: !!document.getElementById('tabletop'), flatShown: MV.layers.map.style.display !== 'none', pref: localStorage.getItem('bm_view') }));
  await page.close();
  // ---- 5 (2026-12-18): a building is drawn DOWN from its roof. The engine's `l` of a building hex IS the roof level (a unit on it stands on it);
  // the page drew the body up from there, so a 'Mech on a roof was drawn inside the building. Nothing of a building may rise above its roof.
  page = await open('?view=3d', false, Object.assign({}, setup, { board: 'maps/buildingsnobasement/ModCan03 16x17.board' }));
  await page.waitForFunction(() => document.querySelector('#tabletop canvas'), null, { timeout: 30000 }); await page.waitForTimeout(1500);
  out.bld = await page.evaluate(() => { const V = MV.tabletop().three, R = V.propCtx ? V.propCtx.HZh : 0; let n = 0, over = 0, worst = 0, below = 0;
    for (const set of V.propSets) for (const it of set.items) { if (!it.h || !it.h.bld) continue; const top = it.y + (it.sy || 0); n++; if (top > it.h.top + R * 0.5 + 1) { over++; worst = Math.max(worst, top - it.h.top); } if (it.y < it.h.top - 0.5) below++; }
    return { hexes: V.M.list.filter((h) => h.bld).length, pieces: n, over, worst, below, hz: R }; });
  // KEEPER K19 begin (INTEGRATION__KEEPERS.md: never loosen; a change needs the owner)
  // THE SIX CLASSES LOOK DIFFERENT: the same building given each Core class in turn is drawn with its own wall colour
  out.classes = await page.evaluate(() => { const T = MV.tabletop(), V = T.three, l = V.M.list.find((x) => x.bld).l, was = S.board.hexes[l], walls = [];
    for (const k of ['civilian', 'light', 'medium', 'heavy', 'hardened', 'Castle Brian']) { S.board.hexes[l] = { ...was, core: { class: k, levels: 2 } }; T.changeBoard(S.board);
      const h = V.M.hexes.get(l); walls.push(V.propSets.flatMap((p) => p.items).find((it) => it.h === h).col.getHexString()); }
    S.board.hexes[l] = was; T.changeBoard(S.board); return walls; });
  // A BUILDING COMING DOWN, in 3D (the owner, 2026-12-24): the playback drops it into its hex with dust round it, and a rebuilt board has nothing still falling
  out.fall = await page.evaluate(async () => { const T = MV.tabletop(), V = T.three, h = V.M.list.find((x) => x.bld), was = T.collapse, drawn = [];
    T.collapse = (l, t) => { drawn.push(t); was.call(T, l, t); };   // every frame the playback draws (a slow machine draws few: a timer would miss them)
    PB.on = true; PB.skip = false; PB.speed = 4;
    PB.q.push({ step: { k: 'fire_end', turn: 1, phase: 'x' }, events: [{ k: 'BUILDING_DOWN', w: h.l, n: 2, x: 990001 }] }); await pbDrain(); T.collapse = was;
    const flat = V.falls.get(h.i).f; T.collapse([h.l], 0.6); const f = V.falls.get(h.i).f, dust = V.dust.children.length; T.changeBoard(S.board);
    return { frames: drawn.length, first: drawn[0], last: drawn[drawn.length - 1], flat, f, dust, after: !!V.falls, left: V.dust.children.length }; });
  // KEEPER K19 end
  // the owner, 2026-12-19: no window or floor band on the part of a wall that touches a neighbouring building (it runs from its roof down by its
  // height), but the part above a lower roof is open air and does get them. A wall piece lying in another building's tile must be OUTSIDE that
  // neighbour's body; `exposed` counts the ones that are (taller building above a shorter one).
  out.shared = await page.evaluate(() => { const V = MV.tabletop().three, M = V.M, R = 34, HZ = Math.max(R * 0.12, V.propCtx.HZh);
    const near = (x, z) => { let best = null, bd = 1e18; for (const h of M.list) { const d = (h.x - x) ** 2 + (h.z - z) ** 2; if (d < bd) { bd = d; best = h; } } return best; };
    let wall = 0, inside = 0, exposed = 0;
    for (const set of V.propSets) for (const it of set.items) { if (!it.h || !it.h.bld || !(it.sz === 0.9 || it.sz === 1.3)) continue; wall++; const o = near(it.x, it.z);
      if (o && o !== it.h && o.bld) { const lo = o.top - Math.max(R * 0.4, Math.max(1, o.bld.h) * HZ), yy = it.y + (it.sy || 0) / 2; if (yy > lo - 0.01 && yy < o.top + 0.01) inside++; else exposed++; } }
    let pairs = 0, taller = 0; for (const h of M.list) if (h.bld) for (const l of [[1,0],[0,1]]) { /* roofs of adjacent building hexes */ } for (const h of M.list) { if (!h.bld) continue; const [c, r] = [h.c, h.r]; for (const nl of [String(c + 1).padStart(2, '0') + String(r).padStart(2, '0'), String(c).padStart(2, '0') + String(r + 1).padStart(2, '0')]) { const o = M.hexes.get(nl); if (o && o.bld) { pairs++; if (Math.abs(o.top - h.top) > 1) taller++; } } }
    return { wall, inside, exposed, pairs, taller, hz: HZ }; });
  // a tall building (roof 8, 8 levels) beside a short one (roof 3, 3 levels, both on the ground): the tall one's wall is open air above the short roof, so it gets windows
  // there and none where the two bodies touch; a taller NEIGHBOUR hides the whole face (nothing of the short one is above its roof)
  out.tall = await page.evaluate(() => { const tt = MV.tabletop(), hx = {}; for (let c = 1; c <= 4; c++) for (let r = 1; r <= 4; r++) hx[String(c).padStart(2, '0') + String(r).padStart(2, '0')] = { l: 0, f: {} };
    hx['0202'] = { l: 8, f: { bldg_elev: 8 }, b: 1 }; hx['0302'] = { l: 3, f: { bldg_elev: 3 }, b: 1 };
    tt.setBoard({ width: 4, height: 4, hexes: hx }); const V = tt.three, M = V.M, R = 34, HZ = Math.max(R * 0.12, V.propCtx.HZh), A = M.hexes.get('0202'), B = M.hexes.get('0302');
    const near = (x, z) => { let best = null, bd = 1e18; for (const h of M.list) { const d = (h.x - x) ** 2 + (h.z - z) ** 2; if (d < bd) { bd = d; best = h; } } return best; };
    const o = { fromA: 0, aboveB: 0, belowRoofB: 0, fromB: 0 };
    for (const set of V.propSets) for (const it of set.items) { if (!it.h || !it.h.bld || !(it.sz === 0.9 || it.sz === 1.3)) continue; const t = near(it.x, it.z), yy = it.y + (it.sy || 0) / 2;
      if (it.h === A) { if (t === B) { o.fromA++; if (yy > B.top) o.aboveB++; else o.belowRoofB++; } } else if (it.h === B && t === A) o.fromB++; }
    return o; });
  await page.close();
  // ---- 4: no WebGL
  page = await open('?view=3d', true); await page.waitForTimeout(1500);
  out.quiet = null; await page.close(); page = await open('', true); await page.waitForTimeout(1500);
  out.quiet = await page.evaluate(() => ({ mode: MV.mode, card: /needs WebGL/.test(document.getElementById('card').textContent), hexes: document.querySelectorAll('#map [data-hex]').length }));
  await page.close(); page = await open('?view=3d', true); await page.waitForTimeout(1500);
  out.nowebgl = await page.evaluate(() => ({ mode: MV.mode, canvas: !!document.getElementById('tabletop'), card: /needs WebGL/.test(document.getElementById('card').textContent), hexes: document.querySelectorAll('#map [data-hex]').length }));
  await page.close();
  // ---- 5: the replay page gets the same tabletop (the Lab shows a replay in an iframe built from the page's text, files taken from beside the Lab)
/* the standalone replay page below (srcdoc, inline scripts) is not a site page: it would inherit the site's policy, so this one context bypasses it */
  { const ctx = await b.newContext({ bypassCSP: true, viewport: { width: 1100, height: 800 } }); const rp = await ctx.newPage(); rp.on('pageerror', (e) => out.errors.push('replay: ' + String(e)));
    await rp.goto(base + '/index.html'); await rp.waitForFunction(() => window.crossOriginIsolated, null, { timeout: 20000 }).catch(() => {}); await rp.waitForLoadState('load');
    out.replay = await rp.evaluate(async (setup) => {
      const html = await LAB_WASM.replayHtml({ setup: { ...setup, teams: setup.teams.map((x) => ({ ...x, bot: 'gladiator' })) }, seed: 7, sim: 1 })   /* a replay is played by the bots: nobody plays the human seat */; const fr = document.createElement('iframe'); fr.style.cssText = 'width:1100px;height:800px'; fr.srcdoc = html; document.body.appendChild(fr);
      await new Promise((r) => (fr.onload = r)); const d = fr.contentDocument, w = fr.contentWindow; await new Promise((r) => setTimeout(r, 800));
      const btn = d.getElementById('view3d'), shown = btn && !btn.hidden; if (!shown) return { shown };
      btn.click(); for (let i = 0; i < 60 && !d.querySelector('.tt-host canvas'); i++) await new Promise((r) => setTimeout(r, 200)); await new Promise((r) => setTimeout(r, 500));
      const vb = d.getElementById('board').getAttribute('viewBox'); d.getElementById('next').click(); d.getElementById('next').click(); await new Promise((r) => setTimeout(r, 300));
      const on = { shown, canvas: !!d.querySelector('.tt-host canvas'), vb, marks: d.querySelectorAll('#board g polygon').length };
      btn.click(); await new Promise((r) => setTimeout(r, 300)); on.back = { canvas: !!d.querySelector('.tt-host canvas'), hexes: d.querySelectorAll('#board polygon').length };
      return on; }, setup);
    await ctx.close(); }
  await b.close();
  console.log('RESULT ' + JSON.stringify(out));
})();
"""


def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--rebuild", action="store_true"); a = ap.parse_args()
    if not shutil.which("node"):
        print("SKIP: node is needed"); return 77
    node_path = subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()
    if not os.path.isdir(os.path.join(node_path, "playwright")):
        print("SKIP: Playwright is not installed"); return 77
    stale = os.path.exists(os.path.join(WEB, "battlerom.wasm")) and any(
        os.path.getmtime(os.path.join(REPO_ROOT, "engine", "lab", "web", n)) > os.path.getmtime(os.path.join(WEB, "battlerom.wasm")) for n in ("weapon_names.js", "tabletop.js", "unit_figs.js", "unit_models.js", "mapview.js", "play.js", "play_map.js", "play_fx.js", "play_panels.js", "play_questions.js", "play_playback.js", "play_sound.js", "play_controls.js", "play_report.js", "tt_layer.js", "perf_rec.js", "spritemap.js", "play.html", "../../../INTEGRATION__replay_viewer.html"))
    if a.rebuild or stale or not os.path.exists(os.path.join(WEB, "battlerom.wasm")):
        r = subprocess.run([sys.executable, os.path.join(REPO_ROOT, "tools", "build_web_lab.py")], capture_output=True, text=True)
        if r.returncode != 0:
            print("SKIP: the web build failed here (no wasm32 target?)\n", r.stderr[-400:]); return 77
    port = free_port()
    httpd = Quiet(("127.0.0.1", port), lambda *args, **kw: Isolated(*args, directory=WEB, **kw))
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory() as tmp:
        sf = os.path.join(tmp, "setup.json"); json.dump(SETUP, open(sf, "w")); nf = os.path.join(tmp, "probe.js"); open(nf, "w").write(NODE)
        p = subprocess.run(["node", nf, f"http://127.0.0.1:{port}", sf], capture_output=True, text=True, env={**os.environ, "NODE_PATH": node_path}, timeout=900)
    line = next((l for l in p.stdout.splitlines() if l.startswith("RESULT ")), None)
    if not line:
        print("FAIL: the browser gave no result\n", p.stdout[-1500:], p.stderr[-1500:]); return 1
    o = json.loads(line[7:]); failures = 0

    def ck(ok, text):
        nonlocal failures
        print(f"{'ok  ' if ok else 'FAIL'} {text}"); failures += 0 if ok else 1

    ck(o["flat"]["mode"] == "top" and not o["flat"]["three"] and not o["flat"]["tabletop"] and o["flat"]["hexes"] > 200, f"the flat view (?view=top) loads no three.js ({o['flat']})")
    t = o["t3d"]
    ck(o["dflt"]["mode"] == "3d", f"with no choice made the 3D view is the default ({o['dflt']})")
    ck(o["quiet"]["mode"] == "top" and not o["quiet"]["card"] and o["quiet"]["hexes"] > 200, f"no WebGL and no choice made: the flat map stays, no card ({o['quiet']})")
    ck(t["mode"] == "3d" and t["hexes"] == 272 and t["tiles"] == 272 and t["caps"] > 3 and t["props"] > 3, f"?view=3d builds the board from the engine's data ({t})")
    g = o["figs"]
    ck(g["models"] >= 5 and g["which"] == [True, False, False, False] and g["figs"] == 1 and g["three"] and g["pieces"] == 10 and not g["off"], f"a 'Mech with a model stands as a figure, others keep the token, the switch puts it back ({g})")
    ck(not g["without"] and g["fetched"] == [False, True], f"every 'Mech has a 3D body, fetched when it is first shown (without one: {g['without']}; before and after: {g['fetched']})")
    fc = o["free"]
    ck(fc["was"] == [False, False] and fc["on"] and fc["near"] < 10 and fc["tilt"] > 90 and fc["under"] and fc["glass"] and fc["solid"] and fc["hexAt"] is None and fc["tap"] == 0 and fc["held"], f"the free camera goes close and below, where the ground is glass, the units are solid and a tap is no order; the game leaves it alone ({fc})")
    ck(fc["back"][0] <= 70 and fc["back"][1] >= 170 and not fc["back"][2] and fc["clear"], f"the free camera off: inside the limits again, the ground solid ({fc['back']})")
    ck(fc["orbit"][0] > 3 and fc["orbit"][1] and not fc["orbit"][2] and not fc["orbit"][3], f"the orbit turns the camera until a hand turns it ({fc['orbit']})")
    ck(g["steps"] == ["L", "R", "C", "L"] and g["lifted"] == ["100", "010", "001", "100"], f"three legs step left, right, middle, the other two feet on the ground ({g['steps']} {g['lifted']})")
    ck(all(abs(a - b) < 0.03 for a, b in zip(g["levels"], [1.17, 2, 2.56, 3])), f"height goes by weight: 20 tons just over one level, 100 two, 200 three ({g['levels']})")
    ck([x and x[0] for x in g["guide"]] == [2, 2, 3, 1] and g["guide"][0][1] < 0.5 < 0.9 < g["guide"][1][1], f"the level guide: two levels, a superheavy three, prone one; faint, and bright on the selected unit ({g['guide']})")
    ck(g["wirePx"][1] > g["wirePx"][0] > 0.4 * g["wirePx"][2] > 0, f"the guide shows over the ground and never crosses the body (its pixels as drawn, unmasked, with no body: {g['wirePx']})")
    ck(g["feet"] <= 1.0, f"in a shared hex the three-legged one keeps its feet on its own base ({g['feet']} of its radius)")
    ck(all(gap > 0 and out <= 0.001 for gap, out in g["shared"]), f"no two bases that share a hex touch, and none leaves the hex ({g['shared']})")
    ck(g["front"] == [[True, False], [True, True], [False, True]] and g["fronts"] == 4, f"infantry stands on a round base with no front, but for a platoon that serves guns ({g['front']}, front pieces of the two others: {g['fronts']})")
    ck(g["turn3"] == [0, -60], f"a three-legged one turns its torso and keeps its feet ({g['turn3']})")
    ck(g["twist"] == -60 and g["legs"] == 0 and g["mid"][0] < 0 and g["mid"][1] and g["end"] == [0, 0], f"the torso turns alone, the legs walk from hex to hex and come to rest ({g})")
    ck(t["flatHidden"] and o["pixels"] > 150, f"the flat layers step aside and the picture is not empty ({o['pixels']} lit pixels of 2048)")
    ck(o["wheel"][1] < o["wheel"][0], f"the wheel zooms {o['wheel']}")
    ck(abs(o["pan"][2] - o["pan"][0]) + abs(o["pan"][3] - o["pan"][1]) > 20, f"one finger pans {o['pan']}")
    ck(o["orbit"][2] != o["orbit"][0] and o["orbit"][3] != o["orbit"][1], f"a right-drag turns and tilts {o['orbit']}")
    ck(abs(o["twist"][1] - o["twist"][0]) > 5, f"two fingers twist {o['twist']}")
    ck(o["tilt"][1] != o["tilt"][0], f"two fingers together tilt {o['tilt']}")
    ck(o["tiltBtn"][1] != o["tiltBtn"][0], f"the tilt button cycles {o['tiltBtn']}")
    ck(not o["slowDrag"]["opened"], f"a drag that reaches a busy page late is a drag, not a long press ({o['slowDrag']})")
    ck(o["fit"]["dist"] > 100, f"the fit button fits ({o['fit']['dist']:.0f})")
    ck(o["hexAt"] is not None and o["card"] and o["card"].startswith("Hex "), f"the view finds the hex under a point and a long press opens the inspector on it ({o['hexAt']}, {o['card']})")
    bl = o["bld"]
    ck(bl["hexes"] > 5 and bl["pieces"] > 5 and bl["over"] == 0 and bl["below"] > 0, f"a building is drawn down from its roof, nothing of it above the roof, where a 'Mech on the roof stands ({bl})")
    ck(len(set(o["classes"])) == 6, f"each of the six building classes has its own look ({o['classes']})")
    fl = o["fall"]
    ck(fl["frames"] >= 2 and fl["first"] < 1 and fl["last"] == 1 and 0.2 < fl["f"] < 0.9 and fl["dust"] > 0 and fl["flat"] == 1 and not fl["after"] and fl["left"] == 0, f"a building coming down is seen sinking with dust, and a rebuilt board is clear of it ({fl})")
    sh = o["shared"]
    ck(sh["wall"] > 20 and sh["inside"] == 0, f"no window or floor band is drawn on a wall where two buildings touch ({sh})")
    tl = o["tall"]
    ck(tl["aboveB"] > 0 and tl["belowRoofB"] == 0 and tl["fromB"] == 0, f"a taller building has windows on its wall above a shorter neighbour's roof and none where the walls touch ({tl})")
    rp = o["replay"]
    ck(rp.get("shown") and rp.get("canvas") and rp["marks"] > 0 and rp["vb"].startswith("0 0 ") and not rp["back"]["canvas"] and rp["back"]["hexes"] > 100, f"the replay page's 3D button opens the tabletop and goes back ({rp})")
    u = o["units"]
    ck(u["looks"] == 6 and u["relief"] == 400 and u["pieces"] >= 5 and u["sprites"] > 30 and u["hexPts"] == 6 and u["east"] > 5 and u["scale"] > 0.05 and u["k"] == 1, f"units stand on the table (bases and pictures) and the page's geometry is projected ({u})")
    ck(o["back"]["mode"] == "top" and not o["back"]["canvas"] and o["back"]["flatShown"] and o["back"]["pref"] == "top", f"the Menu item switches back to the flat view ({o['back']})")
    ck(o["nowebgl"]["mode"] == "top" and not o["nowebgl"]["canvas"] and o["nowebgl"]["card"] and o["nowebgl"]["hexes"] > 200, f"with no WebGL the flat map stays and says so ({o['nowebgl']})")
    ck(not o["errors"], f"no page error ({o['errors'][:2]})")
    print("ALL PASSED" if not failures else f"{failures} FAILED")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
