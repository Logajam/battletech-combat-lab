"""
tests/check_web_custom.py - CUSTOM UNITS on the Lab page (custom_units.js; Daniel, 2026-12-01: "Phones need custom mechs"), in a real browser
(headless Chromium through Playwright), with Mordel.Net's API stood in for by a scripted answer (no real key, no network):

    python tests/check_web_custom.py [--rebuild]

  0. (MekBay saved forces, section 6) a force's units come from `getForce`: stock units by UUID through mekbay_units.json and the Lab's own unit list, custom designs from the
     record itself, pilots from crew[0]; a list over two pages with Alpha Strike forces left out;
  0. (MekBay, section 5 below) the same for MekBay's custom units, over its WebSocket, with a scripted stand-in whose replies follow what the real
     server answered when Daniel's account was asked (2026-12-02): `register` -> a `userState` push, `listCustomUnits` -> `customUnitsList`
     {units, nextCursor}, `getCustomUnits` -> `customUnitBatch` {designs, missing, remaining}; a design's `data` is base64 of zlib-deflated text
     and its `hash` the SHA-1 (base64url) of that text;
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
const zlib = require('zlib');
const nodeCrypto = require('crypto');
const [base, atlasFile, tableFile] = process.argv.slice(2);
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
// ---- MekBay's stand-in: the manifest and designs of the account, a design's data as the real server sends it
const MB_ID = '11111111-2222-4333-8444-555555555555';
const sha1u = (buf) => nodeCrypto.createHash('sha1').update(buf).digest('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
const mbUuid = (n) => `01a00000-0000-7000-8000-00000000000${n}`;
const mbText = (uuid, chassis, model) => `uuid:${uuid}\ngenerator:MekBay test\n` + unitText(chassis, model);
const mbDesign = (n, text, o = {}) => { const buf = Buffer.from(text, 'utf8');
  return { uuid: mbUuid(n), hash: o.badHash ? 'AAAAAAAAAAAAAAAAAAAAAAAAAAA' : sha1u(buf), owned: !o.sub, subscribed: !!o.sub, deleted: false, ownerId: 'owner', createdAt: 1, updatedAt: 2, format: o.format || 'mtf', data: zlib.deflateSync(buf).toString('base64') }; };
const MB = [mbDesign(1, mbText(mbUuid(1), 'Mekbayone', 'MB-1')), mbDesign(2, mbText(mbUuid(2), 'Mekbaytwo', 'MB-2'), { sub: true }),
  mbDesign(3, 'a vehicle', { format: 'blk' }), mbDesign(5, mbText(mbUuid(5), 'Mekbayfive', 'MB-5'), { badHash: true })];
const MB_DELETED = { uuid: mbUuid(4), hash: null, owned: true, subscribed: false, deleted: true, subscriberCount: 0 };
const mbManifest = (d) => ({ uuid: d.uuid, hash: d.hash, owned: d.owned, subscribed: d.subscribed, deleted: false, ...(d.owned ? { subscriberCount: 0 } : {}) });
const mbSeen = []; let mbClosed = 0, mbOpened = 0;
// ---- MekBay saved forces: packed ids (16 bytes as 22 base64url characters), a force record as the real server returned one
const packId = (uuid) => Buffer.from(uuid.replace(/-/g, ''), 'hex').toString('base64url');
const forceRecord = (id, name, unitsIn, designs) => ({ version: 2, timestamp: 1795843975096, instanceId: id, type: 'cbt', name, bv: 3000,
  ...(designs ? { customDesigns: { encoding: 'deflate', data: zlib.deflateSync(Buffer.from(JSON.stringify(designs))).toString('base64'), previews: designs.map((d) => ['Preview ' + d.uuid.slice(-1), '', '', '']) } } : {}),
  units: unitsIn, groups: [{ id: '~' + packId(mbUuid(9)), unitIndices: unitsIn.map((_, i) => i) }], cbt: { r: 1 } });
const forceSummary = (rec) => ({ version: 2, instanceId: rec.instanceId, name: rec.name, type: rec.type, bv: rec.bv, timestamp: rec.timestamp,
  groups: [{ units: rec.units.map((u) => [u.uuid, u.customDesign != null ? { customDesign: u.customDesign } : {}]) }] });
const table = JSON.parse(fs.readFileSync(tableFile, 'utf8')).units;
let FORCES = null;      // set once the page has told which table units its own list has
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
  // MekBay: a scripted server on its WebSocket address, answering as the real one did (requests are matched by requestId)
  await ctx.routeWebSocket('wss://mekbay.com/ws', (ws) => {
    mbOpened++;
    ws.onClose(() => { mbClosed++; });
    ws.onMessage((raw) => {
      const m = JSON.parse(String(raw)); mbSeen.push(m);
      const reply = (o) => ws.send(JSON.stringify({ ...o, requestId: m.requestId }));
      if (m.action === 'register') { ws.send(JSON.stringify({ action: 'userState', publicId: 'p', displayName: 'Tester', hasOAuth: false })); ws.send(JSON.stringify({ action: 'lobbyResumeResult', resumed: false })); }
      else if (m.action === 'listCustomUnits') {
        if (!m.cursor) reply({ action: 'customUnitsList', units: [mbManifest(MB[0]), MB_DELETED], nextCursor: 'c1' });
        else reply({ action: 'customUnitsList', units: MB.slice(1).map(mbManifest), nextCursor: null });
      } else if (m.action === 'getCustomUnits') {
        // at most two designs a reply; the rest come back in `remaining` and are asked for again
        const want = m.unitUuids, give = want.slice(0, 2), rest = want.slice(2);
        reply({ action: 'customUnitBatch', designs: MB.filter((d) => give.includes(d.uuid)), missing: [], remaining: rest });
      } else if (m.action === 'listForces') {
        if (!m.afterInstanceId) reply({ action: 'forceList', data: [forceSummary(FORCES.f1)], nextCursor: FORCES.f1.instanceId, nextTimestamp: FORCES.f1.timestamp });
        else reply({ action: 'forceList', data: [{ version: 2, instanceId: 'as-1', name: 'Alpha', type: 'as', bv: 1, timestamp: 5, groups: [] }, forceSummary(FORCES.f2)] });
      } else if (m.action === 'getForce') {
        const rec = Object.values(FORCES).find((f) => f.instanceId === m.instanceId);
        reply({ action: 'forceData', data: rec || null, owned: true, instanceId: m.instanceId });
      } else reply({ action: 'error', code: 'unknown', message: 'unknown action' });
    });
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
  await p.click('#menu-btn'); await p.click('#cu-open');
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
  await p.click('#menu-btn'); await p.click('#cu-open'); await p.click('#cu-load');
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
  await p.click('#menu-btn'); await p.click('#cu-open'); await p.click('#cu-forget');
  check(await p.evaluate(() => localStorage.getItem('combatlab.mordel.key')) === null, 'Forget key removes it');
  // ---- 5. MekBay: the user id, a list over two pages, designs in batches with `remaining`, decode + hash, what is left out and why
  await p.selectOption('#cu-scope', 'mekbay');
  check(await p.isVisible('#cu-mbwarn'), 'choosing MekBay shows the warning about the user id');
  await p.fill('#cu-key', MB_ID);
  await p.click('#cu-load');
  await p.waitForFunction(() => document.querySelectorAll('#cu-list tbody tr').length === 2, null, { timeout: 30000 });
  const reg = mbSeen.find((m) => m.action === 'register');
  check(reg && reg.uuid === MB_ID && reg.version === 2 && reg.forcePersistenceRevision === 2 && reg.sessionId && reg.requestId, 'the first message is `register` with the user id, protocol 2 and a session id: ' + JSON.stringify(reg && Object.keys(reg)));
  const asks = mbSeen.filter((m) => m.action !== 'register');
  check(asks.length >= 4 && asks.every((m) => m.accountUuid === MB_ID && m.sessionId === reg.sessionId && m.requestId), 'every request carries accountUuid, the session id and a request id (' + asks.map((m) => m.action).join(',') + ')');
  check(new Set(mbSeen.map((m) => m.requestId)).size === mbSeen.length, 'request ids are unique');
  check(asks.filter((m) => m.action === 'listCustomUnits').length === 2 && asks.filter((m) => m.action === 'listCustomUnits')[1].cursor === 'c1', 'the list is read page by page with the cursor');
  check(asks.filter((m) => m.action === 'getCustomUnits').length >= 2, 'designs are asked for again when the reply leaves some in `remaining`');
  await p.waitForFunction(() => document.getElementById('cu-notes').textContent.length > 0, null, { timeout: 10000 });
  const mbNotes = await p.evaluate(() => document.getElementById('cu-notes').textContent);
  check(/integrity/.test(mbNotes) && /\.blk/.test(mbNotes), 'a design that fails its hash and a vehicle design are left out, with the reason: ' + mbNotes.replace(/\n/g, ' / '));
  check(!/0000000004/.test(mbNotes), 'a deleted unit is not asked for');
  await p.waitForTimeout(400);
  check(mbClosed === mbOpened && mbOpened === 1, 'the connection is closed after the list (opened ' + mbOpened + ', closed ' + mbClosed + ')');
  const rowsText = await p.evaluate(() => [...document.querySelectorAll('#cu-list tbody tr')].map((r) => r.cells[1].textContent + '|' + r.cells[4].textContent));
  check(rowsText.length === 2 && rowsText[0].startsWith('Mekbayone MB-1|mine') && rowsText[1].startsWith('Mekbaytwo MB-2|subscribed'), 'the list shows the two designs with their names: ' + JSON.stringify(rowsText));
  await p.locator('#cu-list tbody tr').nth(0).click();
  await p.click('#cu-add');
  await p.waitForFunction(() => lab.teams[lab.addTo].units.some((u) => u.src && u.src.startsWith('MekBay ')), null, { timeout: 30000 });
  const mb1 = await p.evaluate(() => lab.teams[lab.addTo].units.filter((u) => u.src && u.src.startsWith('MekBay ')).map((u) => ({ id: u.id, name: u.name, bv: u.bv, text: /Mekbayone/.test(u.mtf) })));
  check(mb1.length === 1 && mb1[0].id === 'custom:MekBay ' + mbUuid(1) && mb1[0].text && mb1[0].bv > 0, 'a MekBay design is added as a custom unit with a Battle Value: ' + JSON.stringify(mb1));
  check(await p.evaluate(() => localStorage.getItem('combatlab.mekbay.id')) === MB_ID, 'the user id is kept in this browser');
  await p.click('#cu-forget');
  check(await p.evaluate(() => localStorage.getItem('combatlab.mekbay.id')) === null, 'Forget removes the user id');
  // ---- 6. MekBay saved forces
  const labNames = await p.evaluate(() => lab.units.map((u) => u.name.toLowerCase().replace(/\s+/g, ' ').trim()));
  const count = {}; labNames.forEach((n) => { count[n] = (count[n] || 0) + 1; });
  const stock = table.filter(([u, n]) => count[n.toLowerCase().replace(/\s+/g, ' ').trim()] === 1).slice(0, 2);
  check(stock.length === 2, 'two MekBay units that the Lab has too (' + stock.map((x) => x[1]).join(', ') + ')');
  const ghost = '0ff00000-0000-7000-8000-000000000001';
  const designs = [{ uuid: mbUuid(7), format: 'mtf', source: mbText(mbUuid(7), 'Forcecustom', 'FC-1') }];
  FORCES = { f1: forceRecord('01a00000-1111-7000-8000-000000000001', 'Test Lance', [
      { id: '~u' + packId(mbUuid(8)), uuid: packId(stock[0][0]), crew: [{ id: '~' + packId(mbUuid(6)), g: 3, p: 4 }] },
      { id: '~u' + packId(mbUuid(8).replace(/8$/, 'a')), uuid: packId(stock[1][0]), crew: [{ id: '~' + packId(mbUuid(6).replace(/6$/, 'b')) }] },
      { id: '~u' + packId(mbUuid(8).replace(/8$/, 'c')), uuid: packId(mbUuid(7)), customDesign: 0, crew: [null, { id: '~' + packId(mbUuid(6).replace(/6$/, 'd')), g: 2 }] },
      { id: '~u' + packId(mbUuid(8).replace(/8$/, 'e')), uuid: packId(ghost), crew: [{ id: '~' + packId(mbUuid(6).replace(/6$/, 'f')) }] },
    ], designs),
    f2: forceRecord('01a00000-1111-7000-8000-000000000002', '', [{ id: '~u' + packId(mbUuid(8).replace(/8$/, '1')), uuid: packId(stock[0][0]), crew: [{ id: '~' + packId(mbUuid(6).replace(/6$/, '2')) }] }]) };
  mbSeen.length = 0;
  await p.selectOption('#cu-scope', 'mekbay-forces');
  await p.fill('#cu-key', MB_ID);
  await p.click('#cu-load');
  await p.waitForFunction(() => document.querySelectorAll('#cu-list tbody tr').length === 2, null, { timeout: 30000 });
  const fl = mbSeen.filter((m) => m.action === 'listForces');
  check(fl.length === 2 && fl[0].pageSize === 50 && fl[0].forcePersistenceRevision === 2 && fl[1].afterInstanceId === FORCES.f1.instanceId && fl[1].afterTimestamp === FORCES.f1.timestamp, 'the force list is read page by page with the cursor: ' + JSON.stringify(fl.map((m) => [m.afterInstanceId, m.afterTimestamp])));
  const frows = await p.evaluate(() => [...document.querySelectorAll('#cu-list tbody tr')].map((r) => [...r.cells].map((c) => c.textContent).join('|')));
  check(frows.length === 2 && frows[0].startsWith('FORCE|Test Lance|4|3000') && frows[1].startsWith('FORCE|Unnamed force (1 unit)|1'), 'the list shows the forces with their unit counts: ' + JSON.stringify(frows));
  check(await p.evaluate(() => document.getElementById('cu-notes').textContent.includes('1 Alpha Strike')), 'an Alpha Strike force is counted and left out');
  check(await p.evaluate(() => document.querySelector('#cu-list thead th:nth-child(3)').textContent) === 'Units', 'the column says Units for forces');
  const before6 = await p.evaluate(() => lab.teams[lab.addTo].units.length);
  await p.locator('#cu-list tbody tr').nth(0).click();
  await p.click('#cu-add');
  await p.waitForFunction((n) => lab.teams[lab.addTo].units.length === n + 3, before6, { timeout: 30000 });
  const got = await p.evaluate((n) => lab.teams[lab.addTo].units.slice(n).map((u) => ({ id: u.id, name: u.name, g: u.gunnery, p: u.piloting, custom: !!u.custom })), before6);
  const labIds = await p.evaluate((names) => names.map((nm) => (lab.units.find((u) => u.name.toLowerCase().replace(/\s+/g, ' ').trim() === nm.toLowerCase().replace(/\s+/g, ' ').trim()) || {}).id), stock.map((x) => x[1]));
  check(got[0].id === labIds[0] && got[0].g === 3 && got[0].p === 4, 'a stock unit is found through the table and gets its pilot\'s skills (3/4): ' + JSON.stringify(got[0]));
  check(got[1].id === labIds[1] && got[1].g === 4 && got[1].p === 5, 'a pilot with no skills saved plays at 4/5: ' + JSON.stringify(got[1]));
  check(got[2].custom && got[2].name === 'Forcecustom FC-1' && got[2].g === 2 && got[2].p === 5, 'a custom design comes from the force record, pilot from the first filled seat (2/5): ' + JSON.stringify(got[2]));
  const fnotes = await p.evaluate(() => document.getElementById('cu-notes').textContent);
  check(/0ff00000/.test(fnotes), 'a unit the table does not know is named in the notes: ' + fnotes.replace(/\n/g, ' / '));
  await p.waitForTimeout(400);
  check(mbClosed === mbOpened, 'every MekBay connection was closed (opened ' + mbOpened + ', closed ' + mbClosed + ')');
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
    r = subprocess.run(["node", js, base, atlas, os.path.join(WEB, "mekbay_units.json")], capture_output=True, text=True, env=env, timeout=900)
    sys.stdout.write(r.stdout); sys.stderr.write(r.stderr[-2000:])
    if "Cannot find module 'playwright'" in r.stderr:
        print("SKIPPED: no Playwright for node"); return 77
    ok = r.returncode == 0 and "CUSTOM OK" in r.stdout
    print("PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
