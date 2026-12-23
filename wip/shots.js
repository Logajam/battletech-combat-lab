const { chromium } = require('playwright'); const fs = require('fs');
const [,, port, tag, out] = process.argv, row = (t, id, name, tons, bv) => ({ unit_type_short: t, id, name, designer: 'Me', privacy: 'public', canon: false, tons, battle_value: bv, created: 5, updated: 9 });
const LIST = [row('bm', 11, 'Night Runner NR-1', 45, 1201), row('bm', 12, 'Old Faithful OF-7', 75, 1610), row('cv', 21, 'Badger Heavy Tank', 60, 993), row('cv', 22, 'Kestrel Gunship', 21, 295), row('cv', 23, 'Otter Hover Tank', 35, 594), row('pm', 31, 'Imp 2', 5, 153)];
(async () => {
  const b = await chromium.launch();
  for (const [size, viewport] of [['computer', { width: 1300, height: 850 }], ['phone', { width: 390, height: 844 }]]) {
    const ctx = await b.newContext({ viewport, isMobile: size === 'phone', hasTouch: size === 'phone', deviceScaleFactor: size === 'phone' ? 2 : 1 });
    await ctx.route('https://www.mordel.net/**', (r) => { const u = new URL(r.request().url()), t = (u.searchParams.get('type') || '').split(','); const h = { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'X-API-Key' };
      return r.request().method() === 'OPTIONS' ? r.fulfill({ status: 204, headers: h }) : r.fulfill({ status: 200, headers: { ...h, 'Content-Type': 'application/json' }, body: JSON.stringify({ units: LIST.filter((x) => t.includes(x.unit_type_short)), next_cursor: null }) }); });
    await ctx.addInitScript(() => { localStorage.setItem('battlerom.mordel.key', 'mn_' + '0123456789abcdef'.repeat(4)); });
    const p = await ctx.newPage(), shot = async (n) => { await p.waitForTimeout(500); await p.screenshot({ path: `${out}/${size}_${n}_${tag}.png` }); };
    await p.goto(`http://127.0.0.1:${port}/index.html`); await p.waitForFunction(() => lab.units && lab.units.length && lab.registry && lab.teams.length);
    await p.locator('.tab', { hasText: 'Units' }).first().click(); await p.locator('button', { hasText: '+ Add unit' }).first().click(); await p.waitForTimeout(800);
    await p.selectOption('#ub-source', 'mordel'); await shot('4off');
    await p.evaluate(() => { lab.options.VEHICLES = true; save(); UT.sync(); }); await p.waitForFunction(() => lab.units.some((u) => u.kind)); await shot('3mordel');
    await p.selectOption('#ub-source', 'all'); await p.evaluate(() => { UT.pick.family = 'vehicle'; UT.pick.motive = 'VTOL'; pickedChanged(); }); await p.waitForTimeout(1500); await shot('2vtol');
    await p.selectOption('#ub-source', 'library'); await p.evaluate(() => { UT.pick.motive = ''; pickedChanged(); }); await shot('1vehicles');
  }
  await b.close();
})().catch((e) => { console.log(e); process.exit(1); });
