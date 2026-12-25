"""
tests/check_web_custom.py - CUSTOM UNITS on the Lab page (custom_units.js; the owner, 2026-12-01: "Phones need custom mechs"), in a real browser
(headless Chromium through Playwright), with Mordel.Net's API stood in for by a scripted answer (no real key, no network):

    python tests/check_web_custom.py [--rebuild]

  0. (MekBay saved forces, section 6) a force's units come from `getForce`: stock units by UUID through mekbay_units.json and the Lab's own unit list, custom designs from the
     record itself, pilots from crew[0]; a list over two pages with Alpha Strike forces left out;
  0. (MekBay, section 5 below) the same for MekBay's custom units, over its WebSocket, with a scripted stand-in whose replies follow what the real
     server answered when the owner's account was asked (2026-12-02): `register` -> a `userState` push, `listCustomUnits` -> `customUnitsList`
     {units, nextCursor}, `getCustomUnits` -> `customUnitBatch` {designs, missing, remaining}; a design's `data` is base64 of zlib-deflated text
     and its `hash` the SHA-1 (base64url) of that text;
  1. the Accounts box (Menu): Mordel.Net and MekBay are two sections, both active at once; the Mordel key is sent in the X-API-Key header (never in
     the address), the list asks for all four of Mordel's types (type=bm,im,cv,pm; vehicles and ProtoMechs are shown with Combined Arms on, and counted with it off) and "owner=me" (the player's own units; searching all of Mordel.Net is off), the linked
     account is a Source in the Add units picker, the saved key and list survive a reload and are used at start-up, a 429 answer is waited out;
     one Mordel unit is added by its number or its pasted address (the owner, 2026-12-02); both accounts refresh at most once a day, "Refresh now" per account;
  2. selected units are added to the team as custom units: the file's text travels in the entry, the engine gives it a Battle Value, it keeps its own
     name ("modified" is not added), and it comes back after a reload;
  3. the setup carries it (mtf_text + the custom mark), a second page that applies that setup (what the online lobby does) holds the same unit, and
     the browser's engine plays a battle with it;
  4. a picked .mtf file (a phone has no folder to copy into) is added the same way; a broken file answers in words.
BLD_SHOTS=dir (the public check run sets it) saves pictures of the account's list as custom_<size>_mordel.png.
Needs node + Playwright (global) and a built web_lab/ (built when missing). Exit code 0 = passed; 77 = skipped (no node / Playwright).
"""
import argparse
import http.server
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import zipfile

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
const [base, atlasFile, tableFile, twinsFile, tankFile, vtolFile, protoFile] = process.argv.slice(2);
const atlas = fs.readFileSync(atlasFile, 'utf8');
const KEY = 'mn_' + '0123456789abcdef'.repeat(4);
const unitText = (chassis, model) => atlas.replace(/^chassis:.*$/m, 'chassis:' + chassis).replace(/^model:.*$/m, 'model:' + model);
const TANK = fs.readFileSync(tankFile, 'utf8').replace(/(<Name>\s*)[^<]*/, '$1Mekbaytank\n').replace(/(<Model>\s*)[^<]*/, '$1MT-1\n');
const LIST = [
  { unit_type_short: 'bm', id: 11, name: 'Fakeone FK-1', mul_id: null, designer: 'Tester', privacy: 'public', canon: false, tons: 100, battle_value: 1500, created: 5, updated: 9 },
  { unit_type_short: 'bm', id: 12, name: 'Faketwo FK-2', designer: 'Tester', privacy: 'private', canon: false, tons: 100, battle_value: 1500, created: 6, updated: null },
  { unit_type_short: 'im', id: 13, name: 'Haulx HX-1', designer: 'Tester', privacy: 'public', canon: false, tons: 50, battle_value: 400, created: 7, updated: null },
  { unit_type_short: 'cv', id: 11, name: 'Mordeltank VT-1', designer: 'Tester', privacy: 'private', canon: false, tons: 60, battle_value: 993, created: 8, updated: null },
  { unit_type_short: 'cv', id: 22, name: 'Mordelcopter VC-1', designer: 'Tester', privacy: 'public', canon: false, tons: 21, battle_value: 295, created: 8, updated: null },
  { unit_type_short: 'cv', id: 23, name: 'Mordeltrain VR-1', designer: 'Tester', privacy: 'public', canon: false, tons: 60, battle_value: 900, created: 8, updated: null },
  { unit_type_short: 'pm', id: 31, name: 'Mordelproto VP-1', designer: 'Tester', privacy: 'public', canon: false, tons: 5, battle_value: 200, created: 8, updated: null },
];
// (a .blk file under another name; the ProtoMech's says "ProtoMech", MegaMek's older word, and the train is of a kind the engine does not play)
const blkText = (file, name, model) => fs.readFileSync(file, 'utf8').replace(/(<Name>\s*)[^<]*/, `$1${name}\n`).replace(/(<Model>\s*)[^<]*/, `$1${model}\n`);
const BLK = { 'cv/11': blkText(tankFile, 'Mordeltank', 'VT-1'), 'cv/22': blkText(vtolFile, 'Mordelcopter', 'VC-1'), 'cv/23': blkText(tankFile, 'Mordeltrain', 'VR-1').replace(/(<motion_type>\s*)\w+/i, '$1Rail'),
  'pm/31': blkText(protoFile, 'Mordelproto', 'VP-1').replace(/(<UnitType>\s*)ProtoMek/, '$1ProtoMech') };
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
  mbDesign(3, TANK, { format: 'blk' }), mbDesign(5, mbText(mbUuid(5), 'Mekbayfive', 'MB-5'), { badHash: true })];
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
      return route.fulfill({ status: 200, headers: { ...cors, 'Content-Type': 'application/json' }, body: JSON.stringify({ status: 'OK', count: LIST.length, next_cursor: null, units: LIST.filter((u) => (url.searchParams.get('type') || 'bm,cv,im,pm').split(',').includes(u.unit_type_short)) }) });
    }
    const v = url.pathname.match(/units\/((?:cv|pm)\/\d+)\/files\/megamek/);
    if (v && BLK[v[1]]) return route.fulfill({ status: 200, headers: { ...cors, 'Content-Type': 'text/plain; charset=utf-8' }, body: BLK[v[1]] });
    const m = url.pathname.match(/units\/(bm|im)\/(\d+)\/files\/megamek/);
    if (m) {
      if (!rateLimitedOnce) { rateLimitedOnce = true; return route.fulfill({ status: 429, headers: { ...cors, 'Retry-After': '1', 'Content-Type': 'application/json' }, body: '{"status":"Error","message":"slow down"}' }); }
      const name = { 11: ['Fakeone', 'FK-1'], 12: ['Faketwo', 'FK-2'], 13: ['Haulx', 'HX-1'], 14: ['Fourteen', 'FT-14'] }[m[2]];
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

  // the item sits in a Menu section that opens with a tap on its title (2026-12-15); the section stays open once opened
  const dlg = async (pg) => { await pg.click('#menu-btn'); if (!(await pg.evaluate(() => document.getElementById('cu-open').closest('details').open))) await pg.click('#menu .msec:has(#cu-open) > summary'); await pg.click('#cu-open'); };
  const rowsOf = (pg) => pg.evaluate(() => [...document.querySelectorAll('#cu-list tbody tr')].map((r) => [...r.cells].map((c) => c.textContent).join('|')));
  const sources = (pg) => pg.evaluate(() => [...document.querySelectorAll('#ub-source option')].map((o) => o.value));
  // ---- 1. Mordel.Net: the key is linked in the Accounts box (a section of its own); the player's own mechs load by themselves
  await dlg(p);
  check(await p.isVisible('#custom'), 'the Accounts box opens');
  check(await p.isVisible('#acct-mordel') && await p.isVisible('#acct-mekbay'), 'Mordel.Net and MekBay have a section each');
  check(await p.evaluate(() => !document.getElementById('cu-scope')), 'there is no search of all of Mordel.Net any more');
  await p.fill('#mo-key', KEY);
  await p.click('#mo-link');
  await p.waitForFunction(() => /Linked: 3 'Mechs,/.test(document.getElementById('mo-status').textContent), null, { timeout: 20000 });
  check(/Combined Arms is off: 3 vehicles, 1 ProtoMech from Mordel\.Net/.test(await p.textContent('#cu-more2')) && await p.isVisible('#cu-more2 button'), 'Combined Arms is off: what is left out is counted, with a button to switch it on: ' + await p.textContent('#cu-more2'));
  const listCall = seen.find((s) => s.path.startsWith('/api/v1/units?'));
  check(listCall && listCall.key === KEY, 'the key goes in the X-API-Key header');
  check(listCall && /type=bm(,|%2C)im(,|%2C)cv(,|%2C)pm&/.test(listCall.path) && listCall.path.includes('owner=me'), 'the list asks for every type, the player\'s own: ' + (listCall && listCall.path));
  check(seen.every((s) => !/key|mn_/i.test(s.path)), 'the key never appears in an address');
  check(seen.filter((s) => s.path.startsWith('/api/v1/units?')).length === 1, 'one list request, nothing else of Mordel.Net is searched');
  check(await p.evaluate(() => localStorage.getItem('battlerom.mordel.key')) === KEY, 'the key is kept in this browser');
  await p.click('#cu-close');
  // the picker offers the account as a Source
  await p.click('#tadd-0');
  check(await p.isVisible('#ub-source') && (await sources(p)).includes('mordel'), 'the picker shows a Source choice once an account is linked: ' + JSON.stringify(await sources(p)));
  await p.selectOption('#ub-source', 'mordel');
  await p.waitForFunction(() => document.querySelectorAll('#cu-list tbody tr').length === 3, null, { timeout: 20000 });
  await p.fill('#ub-name', 'fake');
  check(await p.locator('#cu-list tbody tr').count() === 2, 'the picker\'s name search narrows the account\'s list');
  // the ADVANCED SEARCH applies to the account list too (the owner, 2026-12-07: "the custom units just sit on top of the filtered list")
  await p.evaluate(() => { adv.weapons = [{ name: 'Arrow IV', min: 1 }]; drawBrowser(); });
  check(await p.locator('#cu-list tbody tr').count() === 0, 'a weapon search turns away linked units that have no such weapon on record');
  await p.evaluate(() => { adv.weapons = []; drawBrowser(); });
  check(await p.locator('#cu-list tbody tr').count() === 2, 'with the search cleared the account list is back to what the name search shows');
  // the account list has the library list's eye and its double click (the owner, 2026-12-07: "No eye preview symbols there")
  check(await p.locator('#cu-list tbody tr [data-eye]').count() === await p.locator('#cu-list tbody tr').count(), 'every row of the account list has a preview eye');
  const n0 = await p.evaluate(() => lab.teams[lab.addTo].units.length);
  await p.locator('#cu-list tbody tr').nth(0).dblclick();
  await p.waitForFunction((n) => lab.teams[lab.addTo].units.length > n, n0, { timeout: 20000 }).then(() => check(true, 'a double click on a row of the account list adds that unit'), () => check(false, 'a double click on a row of the account list adds that unit'));
  await p.evaluate((n) => { lab.teams[lab.addTo].units.length = n; drawTeams(); }, n0); await p.locator('#cu-list tbody tr').nth(0).click();   // put things back: the unit out, the row unticked
  await p.fill('#ub-name', '');

  // ---- 2. add two (one is turned away once with a 429 and waited out)
  await p.locator('#cu-list tbody tr').nth(0).click();
  await p.locator('#cu-list tbody tr').nth(1).click();
  check((await p.textContent('#ub-add')).includes('(2)'), 'Add selected counts the ticked rows');
  await p.click('#ub-add');
  await p.waitForFunction(() => lab.teams[0].units.filter((u) => u.custom).length === 2, null, { timeout: 40000 });
  const units = await p.evaluate(() => lab.teams[0].units.filter((u) => u.custom).map((u) => ({ id: u.id, name: u.name, bv: u.bv, src: u.src, hasText: /Fakeone|Faketwo/.test(u.mtf) })));
  check(units.length === 2 && units.every((u) => u.hasText && typeof u.bv === 'number' && u.bv > 0), 'two custom units on the team, text carried, Battle Value from the engine: ' + JSON.stringify(units));
  check(units.every((u) => !/modified/i.test(u.name)) && units[0].id === 'custom:Mordel bm 11', 'a custom unit keeps its own name and source id');
  check(await p.evaluate(() => document.getElementById('cu-status').textContent.includes('2 units added')), 'the picker says what was added');
  // The owner, 2026-12-03: the ticked rows stay lit after an add (the same mech again), and "All" is the first Source
  check(await p.locator('#cu-list tbody tr.picked').count() === 2, 'the rows stay ticked after Add selected');
  check(await p.evaluate(() => { const r = document.querySelector('#cu-list tbody tr.picked'); return !!r && getComputedStyle(r).backgroundColor !== getComputedStyle(document.querySelector('#cu-list tbody tr:not(.picked)') || r).backgroundColor || document.querySelectorAll('#cu-list tbody tr').length === document.querySelectorAll('#cu-list tbody tr.picked').length; }), 'a ticked row looks different from the others');
  check(await p.isVisible('#cu-more') && await p.evaluate(() => document.getElementById('cu-more').getBoundingClientRect().top < document.getElementById('cu-wrap').getBoundingClientRect().top), 'the picker says over its list what Combined Arms leaves out: ' + await p.textContent('#cu-more'));
  check((await sources(p))[0] === 'all', 'the first Source choice is All: ' + JSON.stringify(await sources(p)));

  // ---- 3. reload: the team, the key and the saved list come back, and the source is there without asking again
  await p.reload();
  await p.waitForFunction(() => window.crossOriginIsolated && typeof lab !== 'undefined' && lab.units && lab.units.length && lab.teams.length, null, { timeout: 90000 });
  await p.waitForTimeout(800);
  const back = await p.evaluate(() => lab.teams[0].units.filter((u) => u.custom).map((u) => ({ n: u.name, bv: u.bv, src: u.src })));
  check(back.length === 2 && back.every((u) => !/modified/i.test(u.n) && u.src.startsWith('Mordel bm ')), 'after a reload the custom units are still on the team, still custom: ' + JSON.stringify(back));
  check((await sources(p)).includes('mordel'), 'after a reload the Mordel source is there by itself (the saved list)');
  check(seen.filter((s) => s.path.startsWith('/api/v1/units?')).length === 1, 'the saved list is used after the reload (Mordel asked once for the list, not again)');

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
  const before = await p.evaluate(() => lab.teams[0].units.length);
  await p.setInputFiles('#ub-fileinput', [{ name: 'Filed FD-1.mtf', mimeType: 'text/plain', buffer: Buffer.from(unitText('Filed', 'FD-1')) }]);
  await p.waitForFunction((n) => lab.teams[lab.addTo].units.length > n || lab.teams[0].units.length > n, before, { timeout: 20000 });
  const filed = await p.evaluate(() => lab.teams.flatMap((t) => t.units).filter((u) => u.src && u.src.startsWith('file ')).map((u) => u.name));
  check(filed.length === 1 && filed[0].includes('Filed'), 'a picked .mtf file is added as a custom unit: ' + JSON.stringify(filed));
  const bad = await p.evaluate(() => customFromText('this is not a unit', 'file x'));
  check(bad.error && typeof bad.error === 'string', 'a broken file answers in words: ' + bad.error);

  // ---- 4b. ONE Mordel unit by its address or its number (the owner, 2026-12-02), and only mechs
  await dlg(p);
  await p.fill('#mo-one', 'https://mordel.net/tro.php?a=vt&ut=im&id=13'); await p.click('#mo-add');
  await p.waitForFunction(() => lab.teams[lab.addTo].units.some((u) => u.src === 'Mordel im 13'), null, { timeout: 20000 });
  check(seen.some((s) => s.path === '/api/v1/units/im/13/files/megamek' && s.key === KEY), 'a pasted Mordel address adds that one unit through the API, with the key in the header');
  await p.fill('#mo-one', '14'); await p.click('#mo-add');
  await p.waitForFunction(() => lab.teams[lab.addTo].units.some((u) => u.src === 'Mordel bm 14'), null, { timeout: 20000 });
  check(seen.some((s) => s.path === '/api/v1/units/bm/14/files/megamek'), 'a bare number adds that BattleMech');
  await p.waitForFunction(() => document.getElementById('mo-one').value === '', null, { timeout: 5000 });
  const nOne = seen.length;
  await p.fill('#mo-one', 'https://mordel.net/tro.php?a=vt&ut=cv&id=11'); await p.click('#mo-add'); await p.waitForFunction(() => /Not added/.test(document.getElementById('cu-notes').textContent), null, { timeout: 5000 }).catch(() => {});      // (no one answers the question: Playwright says no)
  { const t = await p.textContent('#cu-notes'); check(/Not added: Combined Arms is off/.test(t) && seen.length === nOne, 'a vehicle\'s address asks about Combined Arms; "no" adds nothing and asks Mordel.Net nothing: ' + t + ' / ' + (seen.length - nOne) + ' new requests'); }
  await p.fill('#mo-one', 'nonsense'); await p.click('#mo-add');
  check(/not a Mordel/.test(await p.textContent('#cu-notes')) && seen.length === nOne, 'something that is not a unit id or address is refused in words');
  await p.click('#cu-close');

  // ---- 5. MekBay, linked while Mordel stays linked (both active at once): the user id, a list over two pages, designs in batches with
  // `remaining`, decode + hash, what is left out and why; the saved forces come with it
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
  await dlg(p);
  check(await p.isVisible('#cu-mbwarn'), 'the MekBay section carries the warning about the user id');
  mbSeen.length = 0; mbOpened = 0; mbClosed = 0;
  await p.fill('#mb-id', MB_ID);
  await p.click('#mb-link');
  await p.waitForFunction(() => /Linked: 2 custom mechs and 2 saved forces/.test(document.getElementById('mb-status').textContent), null, { timeout: 40000 });
  const reg = mbSeen.find((m) => m.action === 'register');
  check(reg && reg.uuid === MB_ID && reg.version === 2 && reg.forcePersistenceRevision === 2 && reg.sessionId && reg.requestId, 'the first message is `register` with the user id, protocol 2 and a session id: ' + JSON.stringify(reg && Object.keys(reg)));
  const asks = mbSeen.filter((m) => m.action !== 'register');
  check(asks.length >= 4 && asks.every((m) => m.accountUuid === MB_ID && m.requestId), 'every request carries accountUuid and a request id (' + asks.map((m) => m.action).join(',') + ')');
  check(new Set(mbSeen.map((m) => m.requestId)).size === mbSeen.length, 'request ids are unique');
  check(asks.filter((m) => m.action === 'listCustomUnits').length === 2 && asks.filter((m) => m.action === 'listCustomUnits')[1].cursor === 'c1', 'the list is read page by page with the cursor');
  check(asks.filter((m) => m.action === 'getCustomUnits').length >= 2, 'designs are asked for again when the reply leaves some in `remaining`');
  const fl = mbSeen.filter((m) => m.action === 'listForces');
  check(fl.length === 2 && fl[0].pageSize === 50 && fl[0].forcePersistenceRevision === 2 && fl[1].afterInstanceId === FORCES.f1.instanceId && fl[1].afterTimestamp === FORCES.f1.timestamp, 'the force list is read page by page with the cursor: ' + JSON.stringify(fl.map((m) => [m.afterInstanceId || null, m.afterTimestamp || null])));
  const mbNotes = await p.evaluate(() => document.getElementById('cu-notes').textContent);
  const mbMore = await p.textContent('#cu-more2');
  check(/integrity/.test(mbNotes) && /1 custom unit from MekBay/.test(mbMore), 'a design that fails its hash and a vehicle design are left out, with the reason: ' + mbNotes.replace(/\n/g, ' / ') + ' // ' + mbMore);
  check(/1 Alpha Strike/.test(mbNotes), 'an Alpha Strike force is counted and left out');
  check(!/0000000004/.test(mbNotes), 'a deleted unit is not asked for');
  await p.waitForTimeout(400);
  check(mbClosed === mbOpened && mbOpened === 2, 'each connection is closed after its list (opened ' + mbOpened + ', closed ' + mbClosed + ')');
  check(await p.evaluate(() => localStorage.getItem('battlerom.mekbay.id')) === MB_ID, 'the user id is kept in this browser');
  await p.click('#cu-close');
  // both accounts at once in the picker
  await p.click('#tadd-0');
  const srcs = await sources(p);
  check(['library', 'mordel', 'mekbay-units', 'mekbay-forces'].every((v) => srcs.includes(v)), 'both accounts are in the picker at once: ' + JSON.stringify(srcs));
  await p.selectOption('#ub-source', 'mekbay-units');
  const rowsText = await rowsOf(p);
  check(rowsText.length === 2 && rowsText[0].includes('Mekbayone|MB-1|') && rowsText[0].endsWith('mine') && rowsText[1].endsWith('subscribed'), 'the list shows the two designs with their names, unit and model in their own columns: ' + JSON.stringify(rowsText));
  await p.locator('#cu-list tbody tr').nth(0).click();
  await p.click('#ub-add');
  await p.waitForFunction(() => lab.teams[lab.addTo].units.some((u) => u.src && u.src.startsWith('MekBay ')), null, { timeout: 30000 });
  const mb1 = await p.evaluate(() => lab.teams[lab.addTo].units.filter((u) => u.src && u.src.startsWith('MekBay ')).map((u) => ({ id: u.id, name: u.name, bv: u.bv, text: /Mekbayone/.test(u.mtf) })));
  check(mb1.length === 1 && mb1[0].id === 'custom:MekBay ' + mbUuid(1) && mb1[0].text && mb1[0].bv > 0, 'a MekBay design is added as a custom unit with a Battle Value: ' + JSON.stringify(mb1));
  // ---- 6. MekBay saved forces, from the picker
  mbSeen.length = 0;
  await p.selectOption('#ub-source', 'mekbay-forces');
  const frows = await rowsOf(p);
  check(frows.length === 2 && frows[0].startsWith('|FORCE|Test Lance||4|3000') && frows[1].startsWith('|FORCE|Unnamed force (1 unit)||1'), 'the list shows the forces with their unit counts: ' + JSON.stringify(frows));
  check(await p.evaluate(() => document.querySelector('#cu-list thead th:nth-child(5)').textContent) === 'Units', 'the column says Units for forces');
  const before6 = await p.evaluate(() => lab.teams[lab.addTo].units.length);
  await p.locator('#cu-list tbody tr').nth(0).click();
  await p.click('#ub-add');
  await p.waitForFunction((n) => lab.teams[lab.addTo].units.length === n + 3, before6, { timeout: 30000 });
  const got = await p.evaluate((n) => lab.teams[lab.addTo].units.slice(n).map((u) => ({ id: u.id, name: u.name, g: u.gunnery, p: u.piloting, custom: !!u.custom })), before6);
  const labIds = await p.evaluate((names) => names.map((nm) => (lab.units.find((u) => u.name.toLowerCase().replace(/\s+/g, ' ').trim() === nm.toLowerCase().replace(/\s+/g, ' ').trim()) || {}).id), stock.map((x) => x[1]));
  check(got[0].id === labIds[0] && got[0].g === 3 && got[0].p === 4, 'a stock unit is found through the table and gets its pilot\'s skills (3/4): ' + JSON.stringify(got[0]));
  check(got[1].id === labIds[1] && got[1].g === 4 && got[1].p === 5, 'a pilot with no skills saves at 4/5: ' + JSON.stringify(got[1]));
  check(got[2].custom && got[2].name === 'Forcecustom FC-1' && got[2].g === 2 && got[2].p === 5, 'a custom design comes from the force record, pilot from the first filled seat (2/5): ' + JSON.stringify(got[2]));
  const fnotes = await p.evaluate(() => document.getElementById('cu-status').textContent);
  check(/0ff00000/.test(fnotes), 'a unit the table does not know is named in the notes: ' + fnotes);
  await p.waitForTimeout(400);
  check(mbClosed === mbOpened, 'every MekBay connection was closed (opened ' + mbOpened + ', closed ' + mbClosed + ')');
  // ---- 6b. the other unit types and MekBay's own way of writing Clan names; a share link (the owner, 2026-12-23: "interface with Mekbay force lists")
  const T = JSON.parse(fs.readFileSync(tableFile, 'utf8')), idOf = (n) => T.units.find((u) => u[1] === n)[0];
  const twins = fs.readFileSync(twinsFile, 'utf8').trim().split('\n').slice(1).map((l) => l.split('\t')), twin = (n) => twins.find((t) => t[2] === n);
  const trio = twin('Elemental Battle Armor [Flamer](Sqd3)'), foot = twin('Foot Platoon (CCAF) (Rifle 2367+)');
  const tank = T.others.find((o) => o[1].endsWith('/Manticore Heavy Tank.blk'))[0], aero = T.strange.find((s) => s[2] === 'Aero');
  const lam = T.units.find((u) => u[3] && /LAM/.test(u[1]));
  const crew = (g, pi) => [{ id: 'x', g, p: pi }];
  const mixed = [[tank, crew(3, 4)], [foot[3], crew(5, 6)], [trio[3], crew(2)], [idOf('Daishi (Dire Wolf) Prime'), crew()], [lam[0], crew()], [aero[0], crew()]];
  FORCES.f3 = forceRecord('01a00000-1111-7000-8000-000000000003', 'Combined', [...mixed.map(([u, c]) => ({ id: '~u', uuid: packId(u), crew: c })), { id: '~u', uuid: packId(mbUuid(3)), customDesign: 0, crew: crew(1, 2) }],
    [{ uuid: mbUuid(3), format: 'blk', source: TANK }]);
  const asked = []; let answer = false; p.on('dialog', (d) => { asked.push(d.message()); answer ? d.accept() : d.dismiss(); });
  const paste = async (link) => { await p.evaluate(() => { document.getElementById('custom').hidden = false; }); const n = await p.evaluate(() => lab.teams[lab.addTo].units.length); await p.fill('#mb-one', link); await p.click('#mb-add');
    await p.waitForFunction(() => !document.getElementById('mb-add').disabled && !/^Reading/.test(document.getElementById('cu-notes').textContent), null, { timeout: 90000 });
    return p.evaluate((n) => ({ units: lab.teams[lab.addTo].units.slice(n).map((u) => ({ id: u.id, name: u.name, g: u.gunnery, p: u.piloting, suits: u.suits, custom: !!u.custom })), notes: document.getElementById('cu-notes').textContent, on: !!lab.vehicles }), n); };
  await p.click('#picker-close').catch(() => {});
  let m = await paste('https://mekbay.com/?instance=' + FORCES.f3.instanceId);
  check(!m.on && m.units.length === 1 && m.units[0].id.includes('Daishi'), 'the player said no to Combined Arms: the \'Mech alone comes, found by the name with the Clan name in it: ' + JSON.stringify(m.units));
  check(/holds 5 units/.test(asked[0]) && (m.notes.match(/Combined Arms is off/g) || []).length === 5, 'the question names how many; each unit left out is named: ' + asked[0] + ' // ' + m.notes.replace(/\n/g, ' / '));
  answer = true; m = await paste('https://mekbay.com/?instance=enemy:' + FORCES.f3.instanceId);
  check(m.on && m.units.length === 6, 'yes switches Combined Arms on and brings them all: ' + JSON.stringify(m.units));
  const by = (id) => m.units.find((u) => u.id === id) || {};
  check(m.units[0].id.endsWith('/Manticore Heavy Tank.blk') && m.units[0].g === 3 && m.units[0].p === 4, 'the tank, with its crew\'s skills');
  check(by(foot[1]).g === 5 && m.notes.includes(foot[2] + ': plays as '), 'a platoon that was left out as a double plays as the one that stands for it, and the page says so');
  check(by(trio[1]).suits === 3 && !m.notes.includes('Elemental'), 'a squad of three comes with three suits');
  check(by(m.units[4].id).name && /LAM/.test(m.units[4].name) && m.units[5].custom && m.units[5].name === 'Mekbaytank MT-1' && m.units[5].g === 1, 'the Land-Air \'Mech, and a tank of the player\'s own design');
  check(m.notes.includes(aero[1] + ': aerospace units do not play'), 'the aerospace unit is named as one that cannot play');
  m = await paste('https://mekbay.com/?gs=cbt&units=' + encodeURIComponent('Recon;12~' + tank + ':2:3,' + trio[3] + '|' + idOf('Atlas AS7-D') + ':5:5') + '&name=Linked');
  check(m.units.length === 3 && m.units[0].g === 2 && m.units[0].p === 3 && m.units[1].suits === 3 && m.units[1].g === 4 && m.units[2].name === 'Atlas AS7-D' && m.units[2].g === 5, 'a share link that holds its units: ' + JSON.stringify(m.units));
  m = await paste('https://example.com/?units=' + tank); check(!m.units.length && /not a MekBay force link/.test(m.notes), 'another site\'s address is refused in words');
  check(/Linked: 3 custom units/.test(await p.textContent('#mb-status')), 'with Combined Arms on the account\'s own .blk design is in the list: ' + await p.textContent('#mb-status'));
  // a unit this page's list leaves out (equipment the engine does not have; build_web_lab.py) is named, with the reason
  const lost = await p.evaluate((o) => o.filter((x) => !lab.byId.has(x[1])), T.others);
  check(lost.length > 0 && lost.length < T.others.length / 8, lost.length + ' of the ' + T.others.length + ' other units in the table are not in this page\'s list');
  m = await paste('https://mekbay.com/?gs=cbt&units=' + lost[0][0]);
  check(!m.units.length && /part of its equipment is not built here yet/.test(m.notes), 'such a unit is named with the reason: ' + m.notes);
  // ---- 6c. EVERY old name finds the unit that stands for it, as typed in full
  const noHit = await p.evaluate((rows) => rows.filter(([, to, name]) => { const u = lab.byId.get(to); return u && nameHit(u, nameWords(name)) === null; }).map((r) => r[2]), twins);
  check(!noHit.length && twins.length > 1800, 'all ' + twins.length + ' old names find the unit that stands for them' + (noHit.length ? ': NOT ' + noHit.length + ' ' + noHit.slice(0, 8).join('; ') : ''));
  check(await p.evaluate((to) => nameHit(lab.byId.get(to), nameWords('zzz')) === null && nameHit(lab.byId.get(to), nameWords('CCAF Rifle 2367+')) !== '', foot[1]), 'an old name is told from the unit\'s own');
  // ---- 6d. MORDEL.NET'S VEHICLES AND PROTOMECHS (the owner, 2026-12-23: "I need my tanks too"), and the picker's filters over an account ("tried to filter by
  // "Move as VTOL"  no vtols showed up": with Source on All, no Moves as or Kind could match anything)
  check(/Linked: 3 'Mechs, 3 vehicles, 1 ProtoMech,/.test(await p.textContent('#mo-status')) && !(await p.isVisible('#cu-more2')), 'on: the account shows all of its units: ' + await p.textContent('#mo-status'));
  await p.evaluate(() => { document.getElementById('custom').hidden = true; }); await p.click('#tadd-0'); await p.fill('#ub-name', '');
  const counts = () => p.evaluate(() => Object.fromEntries(TYPE_CHOICES().map((o) => [o.key, { n: +o.text.match(/\((\d+)\)/)[1], grey: o.grey, on: o.on }])));
  await p.evaluate(() => { window.TYPE_CHOICES = () => [...document.querySelector('#ut-bar [data-utf=family]').options].map((o) => ({ key: o.value, text: o.textContent, grey: o.disabled, on: o.selected })); });
  const chooseType = (k) => p.selectOption('#ut-bar [data-utf=family]', k);
  await p.selectOption('#ub-source', 'all'); await chooseType('vehicle');
  const listed = async () => +(await p.textContent('#cu-count')).split(' ')[0];
  const inLibrary = (key, v) => p.evaluate(([key, v]) => lab.units.filter((u) => u.ok && u.family === 'vehicle' && u[key] === v).length, [key, v]);
  for (const [key, field, own] of [['motive', 'kind', { tracked: 2, VTOL: 1 }], ['hull', 'hull', { combat: 3 }]]) {      // (`own`: the account's; MekBay's one tank is tracked too)
    for (const v of await p.evaluate((k) => [...document.querySelector(`[data-utf=${k}]`).options].map((o) => o.value).filter(Boolean), key)) {
      await p.selectOption(`[data-utf=${key}]`, v); const want = await inLibrary(field, v) + (own[v] || 0);
      await p.waitForFunction((n) => +document.getElementById('cu-count').textContent.split(' ')[0] === n, want, { timeout: 15000 }).catch(() => {});
      check(want > 0 && await listed() === want, `Source All, ${key} ${v}: ${await listed()} of ${want}`);
    }
    await p.selectOption(`[data-utf=${key}]`, '');
  }
  await p.selectOption('#ub-source', 'mordel'); await p.waitForTimeout(200);
  let ct = await counts();
  check(ct[''].on && ct[''].n === 7 && ct.mek.n === 3 && ct.vehicle.n === 3 && ct.proto.n === 1 && ct.infantry.grey && ct.armor.grey && (await rowsOf(p)).length === 7, 'the account alone opens on every type, and a type it has none of is greyed out: ' + JSON.stringify(ct));
  await chooseType('vehicle');
  const grey = await p.evaluate(() => [...document.querySelector('[data-utf=motive]').options].filter((o) => o.disabled).map((o) => o.value));
  check(grey.includes('hover') && !grey.includes('VTOL') && !grey.includes('tracked') && (await rowsOf(p)).length === 3, 'a way of moving that none of them has is greyed out: ' + grey.join());
  if (process.env.BLD_SHOTS) for (const [size, vp] of [['computer', { width: 1280, height: 900 }], ['phone', { width: 390, height: 844 }]]) { await p.setViewportSize(vp); await p.waitForTimeout(400); await p.screenshot({ path: `${process.env.BLD_SHOTS}/custom_${size}_mordel.png` }); }
  await p.setViewportSize({ width: 1280, height: 900 });
  const n6 = await p.evaluate(() => lab.teams[lab.addTo].units.length); await chooseType('');
  for (const nm of ['Mordeltank', 'Mordelcopter', 'Mordeltrain', 'Mordelproto']) await p.locator('#cu-list tbody tr', { hasText: nm }).click();
  await p.click('#ub-add'); await p.waitForFunction(() => /added to/.test(document.getElementById('cu-status').textContent), null, { timeout: 30000 });
  const mine = await p.evaluate((n) => lab.teams[lab.addTo].units.slice(n).map((u) => [u.name, u.kind, u.bv > 0, u.src]), n6), said6 = await p.textContent('#cu-status');
  check(JSON.stringify(mine) === JSON.stringify([['Mordeltank VT-1', 'tracked', true, 'Mordel cv 11'], ['Mordelcopter VC-1', 'VTOL', true, 'Mordel cv 22'], ['Mordelproto VP-1', 'protomech', true, 'Mordel pm 31']]), 'a tank, a VTOL and a ProtoMech go into the team: ' + JSON.stringify(mine));
  check(/3 units added/.test(said6) && /Mordeltrain VR-1: Rail vehicles are not modelled yet/.test(said6), 'one the engine cannot play is named with the reason: ' + said6);
  const fought = await p.evaluate(async (n) => { const s = setup(), t = s.teams[lab.addTo]; t.units = t.units.slice(n).map(({ aboard, ...u }) => u); s.teams[1 - lab.addTo].units = [{ unit: 'Awesome AWS-8Q.mtf', gunnery: 4, piloting: 5 }]; s.battles = 1; s.board = '16x17_Grassland_1.board';
    const r = await LAB_WASM.api('run', { setup: s }); if (r.error) return r.error; let g; do { await new Promise((x) => setTimeout(x, 100)); g = await LAB_WASM.api('progress', { run: r.run }); } while (!g.finished);
    const f = await LAB_WASM.api('results', { run: r.run, from: 1, to: 9 }); return (f.battles || []).length === 1 && !(f.crashed || []).length ? 'ok' : JSON.stringify(f).slice(0, 300); }, n6);
  check(fought === 'ok', 'and the browser\'s engine plays a battle with them: ' + fought);
  await p.selectOption('#ub-source', 'library'); check((await counts()).vehicle.on, 'back at the library its own type is chosen again'); await chooseType('mek'); await p.click('#picker-close').catch(() => {});
  // switched off again for the rest
  await p.evaluate(() => { document.getElementById('custom').hidden = true; lab.teams.forEach((t) => { t.units = t.units.filter((u) => !(lab.byId.get(u.id) || {}).kind && !UT.isBlk(u.mtf)); }); lab.options.VEHICLES = false; save(); UT.sync(); drawTeams(); CU.refresh(); });
  check(/Linked: 2 custom mechs/.test(await p.textContent('#mb-status')), 'off again: the list is \'Mechs only');
  // ---- 7. start-up and refresh: a page that opens with fresh saved lists does not ask the servers again; "Refresh now" does, per account
  const moLists = seen.filter((s) => s.path.startsWith('/api/v1/units?')).length, mbOpen0 = mbOpened;
  await p.reload();
  await p.waitForFunction(() => window.crossOriginIsolated && typeof lab !== 'undefined' && lab.units && lab.units.length && lab.teams.length, null, { timeout: 90000 });
  await p.waitForTimeout(1500);
  const srcs2 = await sources(p);
  check(['mordel', 'mekbay-units', 'mekbay-forces'].every((v) => srcs2.includes(v)), 'both accounts are back at start-up from the saved lists: ' + JSON.stringify(srcs2));
  check(seen.filter((s) => s.path.startsWith('/api/v1/units?')).length === moLists && mbOpened === mbOpen0, 'fresh lists (under a day old) are not asked for again at start-up');
  await dlg(p);
  await p.click('#mo-refresh');
  await p.waitForFunction(() => /Linked: 3 'Mechs,/.test(document.getElementById('mo-status').textContent), null, { timeout: 20000 });
  await p.waitForTimeout(1500);
  check(seen.filter((s) => s.path.startsWith('/api/v1/units?')).length === moLists + 1 && mbOpened === mbOpen0, 'Mordel\'s Refresh now asks Mordel.Net again and leaves MekBay alone');
  await p.click('#mb-refresh');
  await p.waitForFunction(() => /Linked: 2 custom mechs and 2 saved forces/.test(document.getElementById('mb-status').textContent), null, { timeout: 30000 });
  await p.waitForTimeout(500);
  check(mbOpened === mbOpen0 + 2, 'MekBay\'s Refresh now asks MekBay again (opened ' + mbOpened + ', was ' + mbOpen0 + ')');
  // ---- forget both
  await p.click('#mo-forget'); await p.click('#mb-forget');
  check(await p.evaluate(() => localStorage.getItem('battlerom.mordel.key')) === null, 'Forget key removes the Mordel key');
  check(await p.evaluate(() => localStorage.getItem('battlerom.mekbay.id')) === null, 'Forget removes the MekBay user id');
  check((await sources(p)).join() === 'library', 'with nothing linked the picker offers only the Library');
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
    if a.rebuild or not os.path.exists(os.path.join(WEB, "battlerom.wasm")):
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
    tank = os.path.join(d, "tank.blk")
    with zipfile.ZipFile(os.path.join(REPO_ROOT, "data", "units.zip")) as z, open(tank, "wb") as f:
        # the table of MekBay's units (tools/make_mekbay_units.py) must be as new as the unit pack: every unit it names is in it, every unit in it is named
        named = {o[1] for o in json.load(open(os.path.join(REPO_ROOT, "engine", "lab", "web", "mekbay_units.json"), encoding="utf-8"))["others"]}
        if named != set(z.namelist()):
            print(f"FAIL mekbay_units.json and data/units.zip differ: {sorted(named ^ set(z.namelist()))[:5]} (run tools/make_mekbay_units.py)"); return 1
        f.write(z.read("units/vehicles/3039u/Manticore Heavy Tank.blk"))
        vtol, proto = os.path.join(d, "vtol.blk"), os.path.join(d, "proto.blk")
        for path, name in ((vtol, "units/vehicles/3039u/Warrior H-7 Attack Helicopter.blk"), (proto, "units/protomeks/3060/Centaur 2.blk")):
            open(path, "wb").write(z.read(name))
    r = subprocess.run(["node", js, base, atlas, os.path.join(WEB, "mekbay_units.json"), os.path.join(REPO_ROOT, "data", "unit_twins.tsv"), tank, vtol, proto], capture_output=True, text=True, env=env, timeout=900)
    sys.stdout.write(r.stdout); sys.stderr.write(r.stderr[-2000:])
    if "Cannot find module 'playwright'" in r.stderr:
        print("SKIPPED: no Playwright for node"); return 77
    ok = r.returncode == 0 and "CUSTOM OK" in r.stdout
    print("PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
