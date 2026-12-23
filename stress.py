import os,sys,re
sys.path.insert(0,'tests')
import check_web_flyers as F
i=F.NODE.index("  // every VTOL: its marker"); j=F.NODE.index("  console.log(out.join")
F.NODE=F.NODE[:i]+r"""
  await next(-1); await page.waitForTimeout(1500);
  await page.evaluate(() => { window.__o = 0; const f = openInsp; openInsp = (...a) => { __o++; __ev.push(['OPEN', Math.round(performance.now())]); return f(...a); }; window.__ev = []; const m = document.getElementById('map'); for (const k of ['pointerdown', 'pointermove', 'pointerup']) m.addEventListener(k, (e) => __ev.push([k, Math.round(performance.now()), Math.round(e.timeStamp)]), true); });
  let bad = 0, real = 0, n = 0; const seen = [];
  for (; n < 45; n++) { const cx = 683, cy = 420; await page.evaluate(() => { __ev.length = 0; MV.tabletop().three.request(); }); await page.mouse.move(cx, cy); await page.mouse.down();
    const busy = page.evaluate(() => { const t = performance.now(); __ev.push(['busy', Math.round(t)]); while (performance.now() - t < 900); }); await page.mouse.move(cx + 60, cy + 20, { steps: 3 }); await busy; await page.waitForTimeout(500);
    const ev = await page.evaluate(() => __ev), o = ev.find((x) => x[0] === 'OPEN'); if (o) { const d = ev.find((x) => x[0] === 'pointerdown')[1], mv = ev.find((x) => x[0] === 'pointermove' && x[1] >= d), bz = ev.find((x) => x[0] === 'busy'); if (bz[1] - d > 480) real++; else bad++; if (seen.length < 6) seen.push({ down: 0, busy: bz[1] - d, open: o[1] - d, firstMove: mv && [mv[1] - d, mv[2] - d] }); }
    await page.mouse.up(); if (o) await page.keyboard.press('Escape'); await page.waitForTimeout(60); }
  out.push(`STRESS ${n} drags, opened wrongly ${bad}, page busy only after a real half second ${real}: ` + JSON.stringify(seen));
"""+F.NODE[j:]
F.play_=F.play
F.play=lambda p,js,sc,seed,st:F.play_(p,js,'desktop',seed,st)
sys.exit(F.main())
