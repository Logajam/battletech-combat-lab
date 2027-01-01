"""
tests/check_web_ui.py - COMBAT LAB IN THE BROWSER, the page as a person uses it (the owner, 2026-11-17: "If we need a test
suite go ahead and make it"). tests/check_web_lab.py proves the browser plays the same battles as the desktop; this one
clicks through the website itself in headless Chromium (Playwright) and checks what a visitor would see:

    python tests/check_web_ui.py [--battles 12] [--rebuild]

  1. the page loads with no page errors, every tab opens, the status line says the data is loaded;
  2. Units: the Unit Browser lists units and its name search narrows the list; an eye opens a unit sheet, two eyes two;
  3. Map: the preview canvas is drawn; Options: the search narrows the list;
  4. a batch run from the Run button finishes, and the win bar and statistics show it;
  5. CAUSE OF DEATH (the owner, 2026-11-17): a click on a unit's "How it ended" row shows exactly the battles where that unit
     ended that way (checked battle by battle against the run's own record), the Find battles form holds that condition,
     the "Survived" row does the same for survivors, and Show all brings every battle back;
  5b. HOW SURE A WIN RATE IS (the owner, 2026-12-22): the 95% range beside each win rate, the "too close to call" line, the bots that played, on opened
     run files (0 wins, all wins, 1 battle, draws, 3 teams, mixed bots), filtered, and in the demo;
  6. a click on a battle opens its replay;
  7. CORES (the owner, 2026-11-17: another program crashed when a run took every cycle): with the threads box at 0 the page
     plays on every core but a quarter of them (at least one left free); a number typed in is used, up to the core count.
     Checked at 1, 2, 4, 8 and 16 reported cores.
Exit code 0 = every check passed; 77 (skipped) when node / Playwright / the web build cannot be had.
"""
import argparse, json, os, shutil, socket, subprocess, sys, tempfile, time

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WEB = os.path.join(REPO_ROOT, "web_lab")


def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p


# the browser half: drives the page, prints one "RESULT {json}" line of what it saw
NODE = r"""
const { chromium } = require('playwright');
(async () => {
  const [url, battlesArg] = process.argv.slice(2);
  const battles = +battlesArg;
  const out = { checks: [], errors: [] };
  const check = (name, ok, detail) => out.checks.push({ name, ok: !!ok, detail: detail === undefined ? "" : String(detail) });
  // the Play / Run button needs a press and hold (the Viewer's commit style; the owner, 2026-12-02)
  // the Runs box floats open from the Runs button
  const setRuns = async (p, n) => { if (!(await p.isVisible("#battles"))) await p.click("#runs-btn"); await p.fill("#battles", String(n)); await p.keyboard.press("Tab"); };
  const hold = async (p, ms = 900) => { const b = await p.locator("#commit-btn").boundingBox(); await p.mouse.move(b.x + b.width / 2, b.y + b.height / 2); await p.mouse.down(); await p.waitForTimeout(ms); await p.mouse.up(); };
  const b = await chromium.launch();
  try {
    // ---- the thread rule, at several core counts (navigator.hardwareConcurrency set before the page's scripts run)
    for (const cores of [1, 2, 4, 8, 16]) {
      const ctx = await b.newContext({ bypassCSP: true });
      await ctx.addInitScript((c) => Object.defineProperty(Navigator.prototype, "hardwareConcurrency", { get: () => c }), cores);
      const p = await ctx.newPage();
      await p.goto(url); await p.waitForFunction(() => window.crossOriginIsolated, null, { timeout: 20000 }).catch(() => {}); await p.waitForLoadState('load');
      await p.waitForFunction(() => window.LAB_WASM && document.getElementById("loaded").textContent.length > 0, null, { timeout: 120000 });
      const r = await p.evaluate(async () => {
        const units = (await LAB_WASM.api("list_units", {})).units;
        const id = (n) => units.find((u) => u.id === n) ? n : units[0].id;
        const setup = { teams: [{ name: "Red", bot: "gladiator", units: [{ unit: id("Locust LCT-1V.mtf") }] }, { name: "Blue", bot: "gladiator", units: [{ unit: id("Locust LCT-1V.mtf") }] }],
          board: "16x17_Grassland_1.board", battles: 40, seed: 3, max_turns: 5 };
        const auto = await LAB_WASM.api("estimate", { setup: { ...setup, threads: 0 } });
        const two = await LAB_WASM.api("estimate", { setup: { ...setup, threads: 2 } });
        const many = await LAB_WASM.api("estimate", { setup: { ...setup, threads: 99 } });
        const full = await LAB_WASM.api("estimate", { setup: { ...setup, threads: 2, full_power: true } });
        return { auto: auto.threads, two: two.threads, many: many.threads, full: full.threads, err: auto.error || two.error || many.error };
      });
      const want = Math.max(1, cores - Math.max(1, Math.floor(cores / 4)));
      check(`${cores} cores: automatic plays on ${want}`, r.auto === want, `got ${r.auto}${r.err ? " / " + r.err : ""}`);
      check(`${cores} cores: 2 typed in plays on ${Math.min(2, cores)}`, r.two === Math.min(2, cores), `got ${r.two}`);
      check(`${cores} cores: 99 typed in is capped at ${cores}`, r.many === cores, `got ${r.many}`);
      check(`${cores} cores: Full power plays on all ${cores}`, r.full === cores, `got ${r.full}`);
      await ctx.close();
    }

    // ---- the page as a visitor uses it
    const ctx = await b.newContext({ bypassCSP: true, viewport: { width: 1600, height: 1000 } });
    const p = await ctx.newPage();
    p.on("pageerror", (e) => out.errors.push(e.message));
    await p.goto(url); await p.waitForFunction(() => window.crossOriginIsolated, null, { timeout: 20000 }).catch(() => {}); await p.waitForLoadState('load');
    await p.waitForFunction(() => window.LAB_WASM && document.querySelectorAll("#ub-list tbody tr").length > 0, null, { timeout: 120000 });
    check("the page loads and the Unit Browser lists units", true, await p.locator("#ub-list tbody tr").count());
    // "LAST UPDATED" in the title bar (the owner, 2026-12-07, P25): the date comes from build.json
    await p.waitForFunction(() => /LAST UPDATED \d{4}-\d\d-\d\d/.test(document.getElementById("mode").textContent), null, { timeout: 10000 }).catch(() => {});
    check("the title bar says when the build was last updated (no ALPHA tag), to the minute (P30, 2026-12-09)", /^LAST UPDATED \d{4}-\d\d-\d\d \d\d:\d\d$/.test(await p.locator("#mode").textContent()), await p.locator("#mode").textContent());

    for (const tab of ["map", "options", "results", "units"]) {      // the Viewer is a layer opened from Results, not a tab
      await p.click(`#tab-${tab}`);
      check(`the ${tab} tab opens`, await p.isVisible(`#page-${tab}`));
    }

    // the unit picker (the old Unit Browser) opens from a team's Add unit button
    await p.click("#tadd-0");
    check("Add unit opens the picker for that team", await p.isVisible("#picker") && /Add units to Red/.test(await p.textContent("#picker-title")), await p.textContent("#picker-title"));
    // Unit Browser search and sheets
    const before = await p.locator("#ub-list tbody tr").count();
    await p.fill("#ub-name", "Atlas AS7");
    await p.waitForTimeout(400);
    const rows = await p.locator("#ub-list tbody tr").count();
    check("the name search narrows the Unit Browser", rows > 0 && rows < before, `${before} -> ${rows}`);
    // every word typed must be in the name ("jav r": Javelins with an r in the name; the owner, 2026-11-17)
    await p.fill("#ub-name", "jav r");
    await p.waitForTimeout(400);
    const javr = await p.evaluate(() => [...document.querySelectorAll("#ub-list tbody tr")].map((tr) => tr.children[2].title));
    check("\"jav r\" lists only names with both words, and some", javr.length > 0 && javr.every((n) => /jav/i.test(n) && /r/i.test(n)), javr.slice(0, 4).join("; "));
    const jav = await p.evaluate(async () => (await LAB_WASM.api("list_units", {})).units.filter((u) => /jav/i.test(u.name) && /r/i.test(u.name)).length);
    check("\"jav r\" lists every such unit", javr.length === Math.min(jav, 400), `${javr.length} listed, ${jav} in the catalogue`);
    // UNIT AND MODEL are two columns (the owner, 2026-12-07), capped at the 95th percentile rounded up to 5 (15 and 20)
    const cols = await p.evaluate(() => { const h = [...document.querySelectorAll("#ub-list thead th")].map((t) => t.textContent.trim()), tr = document.querySelector("#ub-list tbody tr"), a = tr.children[2].textContent, m = tr.children[3].textContent; return { h: h.slice(2, 5), joined: (a + " " + m).trim() === tr.children[2].title, cap: getComputedStyle(tr.children[2].firstChild).maxWidth }; });
    check("the unit list has a Unit and a Model column, capped (15 and 20 characters)", cols.h[0] === "Unit" && cols.h[1] === "Model" && cols.joined && cols.cap !== "none", JSON.stringify(cols));
    // ADVANCED SEARCH, weapons (the owner, 2026-12-07): one "Arrow IV" in the list (the unit files also spell it "Arrow IV System"), no weapon twice, and
    // a searched weapon narrows the list (typed, or picked from the list, which some phones report as "change")
    await p.evaluate(() => openPicker(0)); await p.fill("#ub-name", ""); await p.click("#ub-adv-btn"); await p.click("#adv-add-weapon");
    // the page's own drop-down list (the owner, 2026-12-09: no <datalist>, which hands the field to the keyboard's autofill): its names are wlistLabels()
    const wopts = await p.evaluate(() => wlistLabels());
    check("the weapon list names no weapon twice and has one Arrow IV", new Set(wopts).size === wopts.length && wopts.filter((v) => /^arrow iv/i.test(v) && !/clan|\(/i.test(v)).length === 1, wopts.filter((v) => /^arrow iv/i.test(v)).join(" / "));
    const all = await p.evaluate(() => document.getElementById("ub-count").textContent);
    await p.fill('[data-w="0"]', "Arrow IV");
    await p.waitForTimeout(400);
    const one = await p.evaluate(() => document.getElementById("ub-count").textContent);
    check("an Arrow IV search narrows the unit list", all !== one && /^\d+ units?/.test(one) && parseInt(one) > 0 && parseInt(one) < 400, `${all} -> ${one}`);
    await p.fill('[data-w="0"]', "ER Large Laser"); await p.waitForTimeout(300);
    await p.evaluate(() => { const i = document.querySelector('[data-w="0"]'); i.value = "Arrow IV System"; i.dispatchEvent(new Event("change", { bubbles: true })); });
    await p.waitForTimeout(300);
    check("a name picked from the list (a change event) filters too, and the old spelling still finds the Arrow IV", (await p.evaluate(() => document.getElementById("ub-count").textContent)) === one);
    await p.click('[data-wd="0"]'); await p.evaluate(() => { document.getElementById("adv").hidden = true; });
    // TOUCH (the owner, 2026-12-07): a double tap on a unit adds it, a long press opens its sheet, and the rows are not draggable on a touch screen (a swipe must scroll)
    await p.fill("#ub-name", "Atlas AS7"); await p.waitForTimeout(400);
    const tg = await p.evaluate(async () => {
      const tr = document.querySelector("#ub-list tbody tr"), r = tr.children[2].getBoundingClientRect(), x = r.left + 10, y = r.top + 5, n0 = lab.teams[lab.addTo].units.length;
      const fire = (t) => tr.dispatchEvent(new PointerEvent(t, { bubbles: true, pointerType: "touch", clientX: x, clientY: y, button: 0, isPrimary: true }));
      const wait = (ms) => new Promise((r) => setTimeout(r, ms));
      for (let i = 0; i < 2; i++) { fire("pointerdown"); fire("pointerup"); await wait(100); }
      await wait(300);
      const added = lab.teams[lab.addTo].units.length - n0; let opened = null; const keep = window.openSheet; window.openSheet = (id) => { opened = id; };
      fire("pointerdown"); await wait(900); fire("pointerup"); window.openSheet = keep;
      return { added, opened: !!opened };
    });
    // the eye stays in view when the list is scrolled sideways (the owner, 2026-12-07: it was off screen to the left)
    const sideways = await p.evaluate(() => { document.getElementById("ub-name").value = ""; const L = document.getElementById("ub-lib"); L.style.width = "300px"; adv.weapons = [{ name: "Arrow IV", min: 1 }]; drawBrowser(); L.scrollLeft = 300; const e = document.querySelector("#ub-list [data-eye]").getBoundingClientRect(), l = L.getBoundingClientRect(), r = { sl: L.scrollLeft, in: e.left >= l.left && e.right <= l.right }; adv.weapons = []; L.style.width = ""; drawBrowser(); return r; });
    check("the preview eye stays in view when the unit list is scrolled sideways", sideways.sl > 0 && sideways.in, JSON.stringify(sideways));
    check("a double tap adds the unit and a long press opens its sheet", tg.added === 1 && tg.opened, JSON.stringify(tg));
    await p.fill("#ub-name", "Atlas AS7");
    await p.waitForTimeout(400);
    await p.locator("#ub-list tbody tr [data-eye]").nth(0).click();
    await p.waitForSelector(".dialog.sheet", { timeout: 30000 });
    await p.locator("#ub-list tbody tr [data-eye]").nth(1).click();
    await p.waitForTimeout(1500);
    check("two eyes open two unit sheets", await p.locator(".dialog.sheet").count() === 2, await p.locator(".dialog.sheet").count());
    const sheetText = await p.locator(".dialog.sheet").first().innerText();
    check("a unit sheet shows the unit", /Atlas/.test(sheetText), sheetText.slice(0, 80));
    while (await p.locator(".dialog.sheet").count()) await p.locator(".dialog.sheet .closebox").first().click();
    // a unit added from the picker lands in the team shown under it
    const nBefore = await p.evaluate(() => lab.teams[0].units.length);
    await p.fill("#ub-name", "Locust LCT-1V"); await p.waitForTimeout(400);
    await p.locator("#ub-list tbody tr").first().click(); await p.click("#ub-add");
    check("Add selected puts the unit in the team", await p.evaluate(() => lab.teams[0].units.length) === nBefore + 1);
    // The owner, 2026-12-03: the chosen row stays lit after an add (the same mech again), and Add selected can be pressed twice
    check("the chosen row stays highlighted after Add selected", await p.locator("#ub-list tbody tr.on").count() === 1);
    await p.click("#ub-add");
    check("pressing Add selected again adds the same unit again", await p.evaluate(() => lab.teams[0].units.length) === nBefore + 2);
    // Previous unit / Next unit on the configuration sheet: keeps the design and opens the neighbour, round the ends
    await p.evaluate((i) => openSheet(lab.teams[0].units[i].id, 0, i), nBefore);
    await p.waitForSelector(".dialog.sheet #sh-next", { timeout: 30000 });
    await p.click(".dialog.sheet #sh-next");
    await p.waitForFunction((t) => { const e = document.querySelector(".dialog.sheet .sheet-title-text"); return e && e.textContent.includes("editing") && lab.teams[0].units.length; }, null, { timeout: 30000 });
    check("Next unit opens one sheet (the old one closes)", await p.locator(".dialog.sheet").count() === 1);
    await p.click(".dialog.sheet #sh-prev");
    await p.waitForSelector(".dialog.sheet #sh-prev", { timeout: 30000 });
    check("Previous unit opens one sheet", await p.locator(".dialog.sheet").count() === 1);
    while (await p.locator(".dialog.sheet").count()) await p.locator(".dialog.sheet .closebox").first().click();
    await p.evaluate(() => { lab.teams[0].units.pop(); lab.teams[0].units.pop(); save(); drawTeams(); });
    await p.fill("#ub-name", "");
    await p.click("#picker-close");
    check("Done closes the picker", !(await p.isVisible("#picker")));
    // the picker sits above the team it adds to, as wide as that team's panel (the owner, 2026-12-02)
    for (const ti of [0, 1]) {
      await p.click(`#tadd-${ti}`);
      const fit = await p.evaluate((i) => { const pk = document.getElementById("picker"), col = document.getElementById("teams").children[i], panel = col.querySelector(".win.team");
        return { inCol: pk.parentElement === col && col.firstElementChild === pk, dw: Math.abs(pk.getBoundingClientRect().width - panel.getBoundingClientRect().width) }; }, ti);
      check(`the picker for team ${ti + 1} sits at the top of its column, as wide as the team panel`, fit.inCol && fit.dw < 3, JSON.stringify(fit));
      await p.click("#picker-close");
    }
    // the title bar: Menu at the left, the lockup (words and logo) at the right
    const tb = await p.evaluate(() => { const m = document.getElementById("menu-btn").getBoundingClientRect(), l = document.querySelector(".lockup").getBoundingClientRect(), w = innerWidth; return { menuLeft: m.left < 40, lockRight: l.right > w - 40, words: [...document.querySelectorAll(".words > *")].map((e) => e.textContent).join(" ") }; });
    check("Menu at the far left, the logo and BattleROM / Research. / Observe. / Meddle. at the right", tb.menuLeft && tb.lockRight && tb.words === "BattleROM Research. Observe. Meddle.", JSON.stringify(tb));

    // Map preview, Options search
    await p.click("#tab-map");
    await p.waitForTimeout(1500);
    const drawn = await p.evaluate(() => { const c = document.getElementById("map-preview"); if (!c || !c.width) return 0;
      const d = c.getContext("2d").getImageData(0, 0, c.width, c.height).data; const seen = new Set(); for (let i = 0; i < d.length; i += 4 * 97) seen.add(d[i] + "," + d[i + 1] + "," + d[i + 2]); return seen.size; });
    check("the map preview is drawn", drawn > 3, `${drawn} colours sampled`);
    // the website carries the desktop program's lists, or the two cannot play each other online (the owner, 2026-12-25: "Unlock the phone's list.")
    const boards = await p.evaluate(async () => (await LAB_WASM.api("list_boards", {})).boards);
    const units = await p.evaluate(async () => (await LAB_WASM.api("list_units", {})).units.map((u) => u.id));
    const texts = await p.evaluate(async (ids) => { const out = []; for (const id of ids) out.push((await LAB_WASM.api("board", { id })).text || ""); return out; }, boards.map((b) => b.id));
    const broken = boards.filter((b, i) => /[";](bridge|elevator|fuel_tank)[a-z_]*:/.test(texts[i])).map((b) => b.name);
    check("no website board has bridges, fuel tanks or elevators (the download's rule too)", !broken.length, broken.slice(0, 5).join(", "));
    check("the website has every working board, and every unit but the Asymptote", boards.length > 250 && units.length > 4000 && !units.some((i) => /Asymptote/.test(i)), boards.length + " boards, " + units.length + " units");
    // one click previews, a double-click chooses
    await p.click("#map-stitch");
    const chosenBefore = await p.evaluate(() => lab.map.cells[lab.map.cell]);
    const rowsB = p.locator("#boards tbody tr[data-id]");
    const other = await rowsB.evaluateAll((trs, cur) => trs.map((t) => t.dataset.id).find((id) => id !== cur), chosenBefore);
    await p.locator(`#boards tbody tr[data-id="${other}"]`).click();
    await p.waitForTimeout(300);
    check("one click on a board previews it without choosing it", (await p.evaluate(() => lab.map.cells[lab.map.cell])) === chosenBefore && /Previewing/.test(await p.textContent("#board-chosen")));
    await p.locator(`#boards tbody tr[data-id="${other}"]`).dblclick();
    await p.waitForTimeout(300);
    check("a double-click chooses it", (await p.evaluate(() => lab.map.cells[lab.map.cell])) === other && !/Previewing/.test(await p.textContent("#board-chosen")));
    // the map list: a double-clicked board goes on top; the rows are a table, so the buttons line up
    await p.click("#map-playlist");
    await p.click("#playlist-clear");
    const ids = await rowsB.evaluateAll((trs) => trs.slice(0, 3).map((t) => t.dataset.id));
    for (const id of ids) await p.locator(`#boards tbody tr[data-id="${id}"]`).dblclick();
    const pl = await p.evaluate(() => lab.map.playlist);
    check("the newest map in the list goes on top", JSON.stringify(pl) === JSON.stringify([...ids].reverse()), JSON.stringify(pl));
    const xs = await p.evaluate(() => [...document.querySelectorAll("#playlist [data-del]")].map((b) => Math.round(b.getBoundingClientRect().left)));
    check("the map list's remove buttons line up", xs.length === 3 && new Set(xs).size === 1, JSON.stringify(xs));
    await p.click("#playlist-clear");
    await p.click("#map-stitch");
    // the grid starts 1 x 1 (a single board) and a grid can be saved as a map, which heads the board list and comes back with a double-click
    check("the grid starts as 1 x 1", await p.evaluate(() => lab.map.cols === 1 && lab.map.rows === 1));
    check("there is no single-board choice", (await p.locator("#map-one").count()) === 0);
    await p.evaluate(() => { window.prompt = () => "UI test map"; }); await p.click("#stitch-save");
    check("a saved grid heads the board list", (await p.locator('#boards tbody tr.saved').count()) >= 1);
    // A SAVED MAP IN THE MAP LIST (the owner, 2026-12-22: it "just went back to the stitched maps and filled them in"): it joins as one entry, and is played
    const mapBefore = await p.evaluate(() => JSON.stringify(lab.map));
    const pair = await p.evaluate(() => { const b = lab.boards.filter((x) => x.width === 16 && x.height === 17).slice(0, 3), odd = lab.boards.find((x) => x.height !== 17);
      savedMapsStore([{ name: "River pass", cols: 2, rows: 1, cells: [b[0].id, b[1].id] }, { name: "Misfit", cols: 2, rows: 1, cells: [b[0].id, odd.id] }]);
      Object.assign(lab.map, { mode: "playlist", playlist: [b[2].id], order: "sequence" }); drawBoards(); return b.map((x) => x.id); });
    const savedRow = (nm) => p.locator("#boards tbody tr.saved", { hasText: nm });
    await savedRow("Misfit").dblclick(); await p.waitForTimeout(200);
    check("a saved map whose boards do not fit is refused in words", (await p.evaluate(() => lab.map.playlist.length)) === 1 && /Misfit.*same height/.test(await p.textContent("#status")), await p.textContent("#status"));
    await savedRow("River pass").dblclick(); await p.waitForTimeout(500);
    const joined = await p.evaluate(() => ({ mode: lab.map.mode, list: lab.map.playlist, shown: document.getElementById("playlist").textContent, preview: !document.getElementById("map-preview").hidden }));
    check("a saved map double-clicked while building a map list joins the list as one map", joined.mode === "playlist" && JSON.stringify(joined.list) === JSON.stringify([{ name: "River pass", grid: [[pair[0], pair[1]]] }, pair[2]]) && /River pass/.test(joined.shown) && joined.preview, JSON.stringify(joined).slice(0, 400));
    const cyc = await p.evaluate(async () => { const s = { ...setup(), battles: 4, seed: 7, max_turns: 2 }, r = await api("run", { setup: s }); if (r.error) return r;
      for (let i = 0; i < 200; i++) { const z = await api("results", { run: r.run, filter: {}, from: 1, to: 4 }); if (z.all.battles + z.crashed.length >= 4) return { maps: z.battles.map((b) => b.board), crashed: z.crashed.length, name: mapName("River pass", s) }; await new Promise((ok) => setTimeout(ok, 250)); } return "slow"; });
    check("a run takes turns between the saved map and the board, under the saved name", cyc.crashed === 0 && JSON.stringify(cyc.maps) === JSON.stringify(["River pass", pair[2], "River pass", pair[2]]) && /^River pass \(2 wide by 1 deep: /.test(cyc.name), JSON.stringify(cyc));
    await p.evaluate(() => { document.getElementById("map-stitch").click(); }); await savedRow("River pass").dblclick(); await p.waitForTimeout(200);
    check("in Stitched mode the saved map still fills the grid, and goes under its name", await p.evaluate(() => lab.map.mode === "stitch" && lab.map.cols === 2 && setup().board.name === "River pass"));
    await p.evaluate((m) => { savedMapsStore([]); lab.map = JSON.parse(m); save(); drawBoards(); }, mapBefore);
    // walk-on entry: the page's highlight uses the engine's rule (core/tests/zone_entry.rs has the same cases)
    const ent = await p.evaluate(() => {
      const b = (on) => { const x = new Array(9).fill(false); on.forEach((k) => { x[k] = true; }); return x; };
      return { n: entryHexes(b([1]), 16, 17, 0).size, w2: entryHexes(b([3]), 16, 17, 2).size, nw: [...entryHexes(b([0]), 16, 17, 0)].sort(), c: entryHexes(b([4]), 16, 17, 3).size };
    });
    const nwWant = [...Array.from({ length: 8 }, (_, i) => `${i + 1},1`), ...Array.from({ length: 8 }, (_, i) => `1,${i + 2}`)].sort();
    check("walk-on N enters from the whole north edge", ent.n === 16, ent.n);
    check("walk-on W, 2 deep, is 3 columns of every row", ent.w2 === 51, ent.w2);
    check("walk-on NW enters from half of each edge", JSON.stringify(ent.nw) === JSON.stringify(nwWant), JSON.stringify(ent.nw));
    check("the centre has no walk-on entry", ent.c === 0, ent.c);
    await p.click("#tab-options");
    const allOpts = await p.locator("#page-options .opt:visible").count();
    await p.fill("#opt-search", "thread");
    await p.waitForTimeout(300);
    const someOpts = await p.locator("#page-options .opt:visible").count();
    check("the Options search narrows the list", someOpts >= 1 && someOpts < allOpts, `${allOpts} -> ${someOpts}`);
    await p.fill("#opt-search", "");
    // the two building options: "Turning on one turns off the other." (the owner, 2026-12-22); the class reading goes with either
    const bld = async () => { await p.waitForTimeout(150); return p.evaluate(() => [document.getElementById("opt-CORE_BUILDINGS").checked, document.getElementById("opt-HYBRID_BUILDINGS").checked, !document.getElementById("opt-BUILDING_CLASSES").disabled].join()); };
    const flip = (k) => p.evaluate((x) => document.getElementById("opt-" + x).click(), k);
    const b0 = await bld(); await flip("CORE_BUILDINGS"); const b1 = await bld(); await flip("HYBRID_BUILDINGS"); const b2 = await bld(); await flip("CORE_BUILDINGS"); const b3 = await bld(); await flip("CORE_BUILDINGS"); const b4 = await bld();
    check("Core buildings and Hybrid buildings turn each other off", [b0, b1, b2, b3, b4].join(" ") === "false,false,false true,false,true false,true,true true,false,true false,false,false", [b0, b1, b2, b3, b4].join(" "));

    // the team strip, Remove team, an empty bot team, and the Play / Run button (the owner, 2026-12-02)
    await p.click("#tab-units");
    check("the strip has a chip for each team and a plus", (await p.locator("#team-chips [data-team]").count()) === 2 && await p.isVisible("#team-add"));
    await p.click("#team-add");
    check("the plus chip adds a team", (await p.evaluate(() => lab.teams.length)) === 3 && (await p.locator("#team-chips [data-team]").count()) === 3);
    check("an empty bot team is left out of the setup", (await p.evaluate(() => setup().teams.length)) === 2);
    check("with two teams that have units the button reads Run", /^Run \d+/.test(await p.textContent("#commit-btn .lab")), await p.textContent("#commit-btn .lab"));
    await p.click("#trm-2");
    check("Remove team takes the team out (and the last two cannot go)", (await p.evaluate(() => lab.teams.length)) === 2 && await p.isDisabled("#trm-0"));
    const hasHuman = await p.evaluate(() => lab.info.bots.includes("human"));
    if (hasHuman) {
      await p.selectOption("#tbot-1", "human");
      check("a Human team turns the button into Play", (await p.textContent("#commit-btn .lab")) === "Play", await p.textContent("#commit-btn .lab"));
      check("the Runs counter greys out and shows 1", await p.isDisabled("#runs-btn") && (await p.textContent("#runs-val")) === "1");
      await p.selectOption("#tbot-1", "gladiator");
      check("a bot again: Run N and the counter is back", /^Run /.test(await p.textContent("#commit-btn .lab")) && !(await p.isDisabled("#runs-btn")));
      // SPECTATE (the owner, 2026-12-16): with only bots, the spare slot is a Spectate toggle; on, the big button reads Watch, Runs shows 1, and the game
      // handed to the play page carries an empty person's team (no Team 3 on the setup page); off, Run N and the count come back
      check("only bots: the spare slot is Spectate", (await p.textContent("#ready-btn .l")) === "Spectate" && !(await p.isDisabled("#ready-btn")));
      await p.click("#ready-btn");
      check("Spectate on: Watch, the Runs counter shows 1, the button stays pressed", (await p.textContent("#commit-btn .lab")) === "Watch" && await p.isDisabled("#runs-btn") && (await p.textContent("#runs-val")) === "1" && (await p.getAttribute("#ready-btn", "aria-pressed")) === "true");
      check("Spectate adds no team to the setup page", (await p.evaluate(() => lab.teams.length)) === 2);
      const handed = await p.evaluate(async () => { const o = window.openPlay; window.openPlay = () => {}; try { localStorage.removeItem("bm_play_setup"); await playGame(); } finally { window.openPlay = o; } const s = JSON.parse(localStorage.getItem("bm_play_setup") || "null"); return s && { n: s.teams.length, watch: s.teams.filter((t) => t.bot === "human" && !t.units.length).length, battles: s.battles, err: document.getElementById("run-error").textContent }; });
      check("the watched game carries an empty person's team and one battle", !!handed && handed.watch === 1 && handed.n === 3 && handed.battles === 1, JSON.stringify(handed));
      await p.click("#ready-btn");
      check("Spectate off: Run N and the counter is back", /^Run /.test(await p.textContent("#commit-btn .lab")) && !(await p.isDisabled("#runs-btn")) && (await p.getAttribute("#ready-btn", "aria-pressed")) === "false");
      await p.selectOption("#tbot-1", "human");
      check("a person's team: no Spectate in the spare slot", (await p.getAttribute("#ready-btn", "data-mode")) !== "spectate");
      await p.selectOption("#tbot-1", "gladiator");
    }
    // a short press does not start a run (the button needs a hold)
    const bx = await p.locator("#commit-btn").boundingBox();
    await p.mouse.move(bx.x + bx.width / 2, bx.y + bx.height / 2); await p.mouse.down(); await p.waitForTimeout(100); await p.mouse.up(); await p.waitForTimeout(300);
    check("a short press does not start a run", (await p.evaluate(() => lab.run)) == null && /hold/i.test(await p.textContent("#run-error")), await p.textContent("#run-error"));
    // Full power: the box turns the threads box off and goes into the setup
    await p.click("#tab-options");
    await p.check("#full-power");
    check("Full power disables the threads box and shows its warning", await p.isDisabled("#threads") && /potato/.test(await p.textContent("#full-power-warn")));
    check("Full power goes into the run's setup", await p.evaluate(() => setup().full_power === true));
    await p.uncheck("#full-power");
    check("without it the setup has no full_power", await p.evaluate(() => !setup().full_power && !document.getElementById("threads").disabled));
    // Cancel: a long run stopped from the status bar's button keeps what finished and stops at once
    await p.click("#tab-units");
    await setRuns(p, 5000);
    await hold(p);
    await p.waitForFunction(() => { const t = document.getElementById("progress-text").textContent || ""; return /^\d+ \//.test(t) && +t.split(" ")[0] >= 2; }, null, { timeout: 120000 });
    check("the status bar shows Cancel run while a run plays", await p.isVisible("#cancel-btn-2"));
    const t0 = Date.now();
    await p.click("#cancel-btn-2");
    await p.waitForFunction(() => /cancelled/.test(document.getElementById("progress-text").textContent), null, { timeout: 30000 });
    const doneAt = await p.textContent("#progress-text");
    check("Cancel run stops the run within seconds", Date.now() - t0 < 10000 && +doneAt.split(" ")[0] < 5000, doneAt);
    await p.waitForTimeout(1500);
    check("after Cancel no more battles are added", (await p.textContent("#progress-text")).split(" ")[0] === doneAt.split(" ")[0] && !(await p.isVisible("#cancel-btn-2")));
    // a batch from the Run button (the default setup: Atlas + Griffin v Awesome + Hunchback)
    await p.click("#tab-options");
    await p.fill("#seed", "4242");
    await p.fill("#threads", "0");
    await p.click("#tab-units");
    await setRuns(p, battles);
    await hold(p);
    await p.waitForFunction((n) => (document.getElementById("progress-text").textContent || "").startsWith(`${n} / ${n}`), battles, { timeout: 600000 });
    await p.waitForFunction(() => /Batch finished/.test(document.getElementById("status").textContent), null, { timeout: 60000 });
    check("a batch run from the Run button finishes", true, await p.textContent("#progress-text"));
    check("the win bar and statistics show", await p.locator("#winbar div").count() >= 2 && (await p.textContent("#stats")).includes("Wins"));
    const run = await p.evaluate(() => lab.run);
    const record = await p.evaluate(async (run) => (await LAB_WASM.api("save_run", { run })).lines, run);
    check("the run's record holds every battle", record.length === battles, record.length);

    // cause of death -> those battles
    await p.click("#unit-stats-box summary");
    await p.waitForSelector("#unit-stats tr.cause-row", { state: "attached", timeout: 60000 });
    await p.evaluate(() => document.querySelectorAll("#unit-stats details").forEach((d) => { d.open = true; }));
    const causeRows = await p.evaluate(() => [...document.querySelectorAll("#unit-stats tr.cause-row")].map((tr, i) => ({ i, unit: tr.dataset.unit, cause: tr.dataset.cause })));
    const destroyedRow = causeRows.find((r) => r.cause);
    check("the unit statistics list causes of death as links", !!destroyedRow, causeRows.length + " rows");
    const listed = async () => p.evaluate(() => [...document.querySelectorAll("#battle-tree tbody tr")].map((tr) => +tr.dataset.sim).sort((a, b) => a - b));
    const tryRow = async (row, want, what) => {
      await p.evaluate((i) => document.querySelectorAll("#unit-stats tr.cause-row")[i].click(), row.i);
      await p.waitForFunction(() => /battles match/.test(document.getElementById("filter-note").textContent), null, { timeout: 30000 });
      await p.waitForTimeout(500);
      const shown = await listed();
      const expect = want.map((l) => l.sim).sort((a, b) => a - b);
      check(`${what}: the battle list shows exactly those battles`, JSON.stringify(shown) === JSON.stringify(expect), `shown ${JSON.stringify(shown)} want ${JSON.stringify(expect)}`);
      const note = await p.textContent("#filter-note");
      check(`${what}: the note counts them`, note.startsWith(`${expect.length} of ${battles}`), note);
      const cond = await p.evaluate(() => [...document.querySelectorAll("#f-units .cond")].map((r) => ({ unit: r.querySelector(".c-unit").value, state: r.querySelector(".c-state").value, cause: r.querySelector(".c-cause").value })));
      check(`${what}: the Find battles form holds the condition`, cond.length === 1 && cond[0].unit === row.unit && cond[0].cause === (row.cause || ""), JSON.stringify(cond));
    };
    if (destroyedRow) {
      await tryRow(destroyedRow, record.filter((l) => l.units[destroyedRow.unit] && l.units[destroyedRow.unit].destroyed && (l.units[destroyedRow.unit].cause || "unknown") === destroyedRow.cause), `"${destroyedRow.cause}" (${destroyedRow.unit})`);
      // a second cause that shares words with another, if the run has one, must still match only itself
      const others = causeRows.filter((r) => r.cause && r !== destroyedRow);
      if (others.length) {
        const r2 = await p.evaluate((u) => [...document.querySelectorAll("#unit-stats tr.cause-row")].map((tr, i) => ({ i, unit: tr.dataset.unit, cause: tr.dataset.cause })).filter((r) => r.unit === u.unit && r.cause === u.cause)[0], others[0]);
        await p.click("#f-clear"); await p.waitForTimeout(500);
        await p.evaluate(() => document.querySelectorAll("#unit-stats details").forEach((d) => { d.open = true; }));
        const fresh = await p.evaluate((u) => { const all = [...document.querySelectorAll("#unit-stats tr.cause-row")]; const i = all.findIndex((tr) => tr.dataset.unit === u.unit && tr.dataset.cause === u.cause); return i < 0 ? null : { i, unit: u.unit, cause: u.cause }; }, others[0]);
        if (fresh) await tryRow(fresh, record.filter((l) => l.units[fresh.unit] && l.units[fresh.unit].destroyed && (l.units[fresh.unit].cause || "unknown") === fresh.cause), `"${fresh.cause}" (${fresh.unit})`);
      }
    }
    await p.click("#f-clear"); await p.waitForTimeout(500);
    await p.evaluate(() => document.querySelectorAll("#unit-stats details").forEach((d) => { d.open = true; }));
    const survived = await p.evaluate(() => { const all = [...document.querySelectorAll("#unit-stats tr.cause-row")]; const i = all.findIndex((tr) => tr.dataset.cause === ""); return i < 0 ? null : { i, unit: all[i].dataset.unit, cause: "" }; });
    if (survived) await tryRow(survived, record.filter((l) => l.units[survived.unit] && !l.units[survived.unit].destroyed), `"Survived" (${survived.unit})`);
    await p.click("#f-clear");
    await p.waitForTimeout(500);
    check("Show all brings every battle back", (await listed()).length === battles && (await p.textContent("#filter-note")).startsWith(`${battles} battles`), await p.textContent("#filter-note"));

    // THE BREAKDOWN (the owner, 2026-12-22): by map, by start, how close, the spreadsheet file and Copy summary, each against the run's own record
    const sum = (a) => a.reduce((x, y) => x + y, 0);
    const res = await p.evaluate(async (run) => (await LAB_WASM.api("results", { run, filter: {}, from: 1, to: 1 })), run);
    const bd = res.breakdown, names = Object.keys(res.summary.teams);
    check("the breakdown by map and by start holds every battle once", sum(bd.by_map.map((r) => r.battles)) === battles && sum(bd.by_start.map((r) => r.battles)) === battles
      && bd.by_start.every((r) => record.filter((l) => JSON.stringify(l.zones) === JSON.stringify(r.start) && l.winner === names[0]).length === r.wins[names[0]]), JSON.stringify(bd).slice(0, 400));
    check("the strength columns hold every win and the length columns every battle", names.every((t) => sum(bd.strength[t]) === res.summary.teams[t].wins) && sum(bd.turns.counts) === battles);
    check("the breakdown is on the page", await p.isVisible("#breakdown") && (await p.locator("#breakdown .bd-cols").count()) >= 2 && /Battle length/.test(await p.textContent("#breakdown")));
    const csv = await p.evaluate(async (run) => runCsv(await LAB_WASM.api("save_run", { run })), run);
    const csvRows = csv.trim().split("\r\n").map((l) => l.split(","));
    check("the spreadsheet file has a row a battle, all the same width, with the record's winners and whole seeds", csvRows.length === battles + 1 && csvRows.every((r) => r.length === csvRows[0].length)
      && csvRows.slice(1).every((r, i) => { const l = record.find((x) => x.sim === +r[0]); return l && r[1] === "seed " + l.seed && r[2] === l.winner && +r[3] === l.turns; }), csvRows.slice(0, 2).join(" | "));
    check("a spreadsheet cell cannot be a formula, and commas and quotes are kept", await p.evaluate(() => csvCell("=1+1") === "'=1+1" && csvCell('a,"b"') === ['"a,', 'b', '"'].join('""') && csvCell(-3) === "-3" && csvCell(null) === ""));
    const said = await p.evaluate(async (run) => { let got = ""; Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText: async (t) => { got = t; } } }); await copySummary(); return got; }, run);
    check("Copy summary names the teams, units, bots, result and seed", names.every((t) => said.includes(`${t}, played by `) && said.includes(`${t} won ${res.summary.teams[t].wins} (`)) && /Atlas/.test(said) && /Batch seed 4242, build \w/.test(said) && !/undefined|null|Unknown unit/.test(said), said);
    const shown = await p.evaluate(async () => { Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText: async () => { throw new Error("no"); } } }); await copySummary(); const o = document.getElementById("summary-text"), r = { seen: !o.hidden, text: o.value }; o.hidden = true; return r; });
    check("a browser that refuses the copy shows the summary to copy by hand", shown.seen && shown.text === said);
    check("a stitched map is named by its boards, row by row", await p.evaluate(() => mapName("stitched map", { board: { grid: [["a_1.board", "b"], ["c", "d"]] } }) === "stitched map (2 wide by 2 deep: a 1 + b / c + d)" && mapName("Pass", { board: { playlist: ["x", { name: "Pass", grid: [["a", "b"]] }] } }) === "Pass (2 wide by 1 deep: a + b)" && mapName("a_1", {}) === "a 1"));
    // a team name with spaces keeps its own unit folder (it was cut at the first space, so two Clans shared one folder)
    const clans = await p.evaluate(async (run) => { const f = await LAB_WASM.api("save_run", { run }); const [a, b] = f.setup.teams.map((t) => t.name), to = { [a]: "Clan Wolf", [b]: "Clan Jade Falcon" };
      const key = (o) => Object.fromEntries(Object.entries(o || {}).map(([k, v]) => { const t = [a, b].find((x) => k === x || k.startsWith(x + " ")); return [t ? to[t] + k.slice(t.length) : k, v]; }));
      f.setup.teams.forEach((t) => { t.name = to[t.name]; }); f.lines.forEach((l) => { l.winner = to[l.winner] || l.winner; l.teams = key(l.teams); l.units = key(l.units); l.zones = key(l.zones); });
      const r = await LAB_WASM.api("load_run", { file: f }); if (r.error) return r.error;
      const u = (await LAB_WASM.api("results", { run: r.run, filter: {}, from: 1, to: 1, unit_stats: true })).unit_stats; return { got: Object.entries(u).map(([t, x]) => `${t}:${Object.keys(x).length}`).sort().join(), want: f.setup.teams.map((t) => `${t.name}:${t.units.length}`).sort().join() }; }, run);
    check("unit statistics keep teams with spaces in their names apart", clans.got === clans.want && /^Clan Jade Falcon:\d+,Clan Wolf:\d+$/.test(clans.got), JSON.stringify(clans));
    // LONG RUNS (the owner, 2026-12-22: "someone who starts a 100,000 run actually finishes it this week"). A big file holds its battles packed, and opens the same
    const packed = await p.evaluate(async (run) => {
      const f = await LAB_WASM.api("save_run", { run }), n = 2100, lines = Array.from({ length: n }, (_, i) => ({ ...f.lines[i % f.lines.length], sim: i + 1, seed: String(i * 7919 + 1) }));
      const a = await LAB_WASM.api("load_run", { file: { ...f, setup: { ...f.setup, battles: n }, lines } }), g = await LAB_WASM.api("save_run", { run: a.run });
      const b = await LAB_WASM.api("load_run", { file: g }), ask = async (r) => { for (;;) { const z = await LAB_WASM.api("results", { run: r, filter: { min_turns: 2 }, from: 1, to: n, bucket: 100, unit_stats: true }); if (z.counted === z.stored) { delete z.progress; return JSON.stringify(z); } } };
      const rows = await LAB_WASM.api("rows", { run: b.run, after: 2000 }), hurt = JSON.parse(JSON.stringify(g)); hurt.pieces[1].data = hurt.pieces[1].data.slice(0, 5000);
      return { plain: g.lines.length, pieces: g.pieces.length, stored: g.stored, same: (await ask(a.run)) === (await ask(b.run)), rows: rows.rows.map((l) => l.sim + ":" + l.seed).join() === lines.slice(2000).map((l) => l.sim + ":" + l.seed).join(),
        size: JSON.stringify(g.pieces).length / JSON.stringify(lines).length, hurt: (await LAB_WASM.api("load_run", { file: hurt })).error };
    }, run);
    check("a run file of 2,100 battles is packed, opens to the same results, and is under a quarter of the size", packed.plain === 0 && packed.pieces === 5 && packed.stored === 2100 && packed.same && packed.rows && packed.size < 0.25, JSON.stringify(packed));
    check("a damaged run file is refused in words", /damaged or cut short/.test(packed.hurt || ""), packed.hurt);
    // a run cut off by a closed tab goes on where it stopped, and ends with the very battles an uncut run has
    { const q = await (await b.newContext({ viewport: { width: 1200, height: 900 } })).newPage(); const errs = []; q.on("pageerror", (e) => errs.push(e.message)); q.on("dialog", (d) => d.accept());
      const ready = async () => { await q.waitForFunction(() => window.LAB_WASM && window.crossOriginIsolated && document.querySelectorAll("#ub-list tbody tr").length > 0, null, { timeout: 60000 }); await q.waitForTimeout(500); };
      await q.goto(url); await ready();
      // asks until FN says yes (waitForFunction does not wait for an async function's answer)
      const until = async (fn, ms) => { for (const end = Date.now() + ms; Date.now() < end; await q.waitForTimeout(100)) if (await q.evaluate(fn)) return true; return false; };
      const bare = (f) => JSON.stringify(f.lines.map((l) => ({ ...l, seconds: 0 })));
      const start = () => q.evaluate(async () => { KEPT_RUNS.times.first = 400; KEPT_RUNS.times.again = 400; const s = { ...setup(), battles: 60, seed: 99, max_turns: 5, threads: 2 }, r = await api("run", { setup: s }); watchRun(r.run, s); show("results"); return r.run; });
      const done = async () => { await until(async () => (await api("progress", { run: lab.run })).finished, 180000); return q.evaluate(async () => api("save_run", { run: lab.run })); };
      await start(); const whole = await done(); await q.waitForFunction(() => document.querySelectorAll("#kept-list .kept").length === 1 && /finished/.test(document.getElementById("kept-list").textContent), null, { timeout: 20000 }).catch(() => {});
      check("a finished run is kept, and can be opened or deleted but not continued", (await q.locator('#kept-list [data-kept="open"]').count()) === 1 && (await q.locator('#kept-list [data-kept="go"]').count()) === 0 && !(await q.isVisible("#kept-bar")));
      await q.click('#kept-list [data-kept="drop"]'); await q.waitForFunction(() => document.getElementById("kept-runs").hidden, null, { timeout: 10000 });
      await start(); await until(async () => { const r = (await api("kept_runs", {})).runs[0]; return !!r && r.playing && r.stored >= 8; }, 60000);
      check("the page says the run is being saved", await q.waitForFunction(() => /Saved in this browser at/.test(document.getElementById("progress-text").textContent), null, { timeout: 5000 }).then(() => true, () => false));
      await q.reload(); await ready();
      const bar = await q.waitForSelector("#kept-bar:not([hidden])", { timeout: 15000 }).then((e) => e.textContent(), () => ""), had = await q.evaluate(async () => (await api("kept_runs", {})).runs[0]);
      check("after the page closed in the middle, a line says the run was cut off and how far it got", /cut off/.test(bar) && bar.includes(`${had.stored} of 60 battles`) && had.stored >= 8 && had.stored < 60, bar + JSON.stringify([had.stored, had.playing]));
      await q.evaluate(() => { document.querySelector('#kept-bar [data-kept="go"]').click(); }); await q.waitForFunction(() => lab.run != null, null, { timeout: 20000 });
      const two = await done();
      check("Continue plays only the battles that were left, and the run ends exactly as an uncut one", two.lines.length === 60 && bare(two) === bare(whole), `${two.lines.length} battles`);
      await until(async () => { const r = (await api("kept_runs", {})).runs; return r.length === 1 && r[0].finished && r[0].stored === 60; }, 15000);
      const old = await q.evaluate(async () => { const r = (await api("kept_runs", {})).runs[0]; await KEPT_RUNS.save({ ...r, build: "older", finished: false }, null); const go = await api("kept_open", { key: r.key, go_on: true }), look = await api("kept_open", { key: r.key }); return { n: r.stored, go: go.error, look: (await api("results", { run: look.run, filter: {}, from: 1, to: 60 })).all.battles }; });
      check("a run begun on an older version is not mixed with this one, but can be opened", /was updated/.test(old.go || "") && old.look === 60 && old.n === 60, JSON.stringify(old));
      check("long runs: no page errors", errs.length === 0, errs.join(" | "));
      await q.context().close(); }
    // HOW SURE A WIN RATE IS, and who played (the owner, 2026-12-22). The arithmetic first: the 95% Wilson interval and the coin-toss test, against known values
    const near = (r, lo, hi) => r && Math.abs(r[0] - lo) < 0.0006 && Math.abs(r[1] - hi) < 0.0006;
    const W = await p.evaluate(() => ({ even: wilson95(10, 20), none: wilson95(0, 20), all: wilson95(20, 20), one: wilson95(1, 1), zero: wilson95(0, 0), big: wilson95(50000, 100000),
      p: [[10, 10], [15, 5], [14, 6], [4, 0], [6, 0], [1, 0], [0, 0], [50500, 49500]].map(([a, b]) => leadByChance(a, b)) }));
    check("win rate range: 10 of 20 is 29.9% to 70.1%", near(W.even, 0.2993, 0.7007), W.even);
    check("win rate range: 0 wins of 20 is 0% to 16.1%, all 20 is 83.9% to 100%", near(W.none, 0, 0.1611) && near(W.all, 0.8389, 1) && W.none[0] === 0 && W.all[1] === 1, [W.none, W.all]);
    check("win rate range: 1 of 1 battle is 20.7% to 100%, and no battles has none", near(W.one, 0.2065, 1) && W.zero === null, W.one);
    check("win rate range: 100,000 battles still work out", near(W.big, 0.4969, 0.5031), W.big);
    const wantP = [1, 0.0414, 0.1153, 0.125, 0.03125, 1, 1, 0.00158];
    check("the chance of a lead (sign test): 15-5 is not chance, 14-6 and 4-0 could be, 100,000 battles work out", W.p.every((x, i) => Math.abs(x - wantP[i]) < 0.0002), W.p);
    // then the tab itself, on run files opened as a person opens them: this run's battles with the winners (and the teams) set by hand
    const saved = await p.evaluate(async (run) => LAB_WASM.api("save_run", { run }), run);
    const line0 = saved.lines[0], [T1, T2] = saved.setup.teams.map((t) => t.name);
    const tabNow = async (pg = p) => pg.evaluate(() => ({ call: document.getElementById("win-call").textContent, note: document.getElementById("win-note").textContent, filter: document.getElementById("filter-note").textContent,
      teams: Object.fromEntries([...document.querySelectorAll("#stats fieldset")].map((f) => [f.querySelector("legend").textContent.replace("\u25A0", "").trim(), Object.fromEntries([...f.querySelectorAll("dt")].map((d) => [d.textContent, d.nextElementSibling.textContent]))])) }));
    const openFile = async (winners, change) => {
      const f = JSON.parse(JSON.stringify({ ...saved, crashed: [], capped: [] }));
      f.lines = winners.map((w, i) => ({ ...JSON.parse(JSON.stringify(line0)), sim: i + 1, winner: w }));
      f.setup.battles = f.battles = winners.length;
      if (change) change(f);
      await p.evaluate(() => { document.getElementById("status").textContent = ""; document.getElementById("stats").innerHTML = ""; });
      await p.setInputFiles("#open-run-input", { name: "run.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(f)) });      // its question (put the setup into the pages too?) is answered No
      await p.waitForFunction(() => document.querySelector("#stats fieldset") || /error|not |unknown/i.test(document.getElementById("status").textContent), null, { timeout: 30000 });
      return { ...(await tabNow()), status: await p.textContent("#status") };
    };
    const rep = (o) => Object.entries(o).flatMap(([w, n]) => Array(n).fill(w));
    let r = await openFile(rep({ [T1]: 11, [T2]: 9 }));
    check("Results: 11 to 9 shows the range beside the percentage and is too close to call at 20 battles", r.teams[T1].Wins === "11 (55%, range 34% to 74%)" && /^Too close to call at 20 battles: .*could be chance/.test(r.call), JSON.stringify(r));
    r = await openFile(rep({ [T1]: 20 }));
    check("Results: all wins and 0 wins show their ranges, and no 'too close' line", r.teams[T1].Wins === "20 (100%, range 84% to 100%)" && r.teams[T2].Wins === "0 (0%, range 0% to 16%)" && r.call === "", JSON.stringify(r));
    r = await openFile([T1]);
    check("Results: 1 battle is too close to call, with a wide range", r.teams[T1].Wins === "1 (100%, range 21% to 100%)" && /^Too close to call at 1 battle:/.test(r.call), JSON.stringify(r));
    r = await openFile(rep({ [T1]: 6, Draw: 14 }));
    check("Results: draws count in the win rate (6 of 20 is 30%) but not in the lead (6 to 0 decided)", r.teams[T1].Wins.startsWith("6 (30%, range ") && r.call === "" && /a draw is not a win/.test(r.note), JSON.stringify(r));
    r = await openFile(rep({ [T1]: 3, [T2]: 1, Draw: 4 }));
    check("Results: a close lead with draws says how many battles were decided", /^Too close to call at 8 battles \(4 decided\)/.test(r.call), r.call);
    r = await openFile(rep({ Draw: 3 }));
    check("Results: only draws is too close to call", /every one was a draw/.test(r.call), r.call);
    r = await openFile(rep({ [T1]: 4, [T2]: 3, Third: 3 }), (f) => {
      f.setup.teams.push({ ...f.setup.teams[1], name: "Third", bot: "caspar" });
      for (const l of f.lines) l.teams.Third = l.teams[T2];
    });
    check("Results: 3 teams each show a range and their bot, with no two-team line", r.teams.Third && r.teams.Third.Wins === "3 (30%, range 11% to 60%)" && r.teams.Third["Played by"] === "Caspar" && r.call === "", JSON.stringify(r));
    // the bots come from the FILE: its bots differ from the ones on the Units page, which still holds the setup of the run before
    r = await openFile(rep({ [T1]: 5, [T2]: 5 }), (f) => { f.setup.teams[0].bot = "hydra"; f.setup.teams[1].bot = "princess"; });
    const page0 = await p.evaluate(() => lab.teams.map((t) => t.bot));
    check("Results: a reopened file shows its own bots, not the Units page's", r.teams[T1]["Played by"] === "Hydra" && r.teams[T2]["Played by"] === "Princess" && !page0.includes("hydra"), JSON.stringify([r.teams, page0]));
    r = await openFile([T1], (f) => { f.setup.teams[0].units[0].bot = "princess"; f.setup.teams[1].drivers = ["human", "gladiator"]; });
    check("Results: mixed bots in a team are listed", r.teams[T1]["Played by"] === "Princess + Gladiator (mixed)" && r.teams[T2]["Played by"] === "Human + Gladiator (mixed)", JSON.stringify(r.teams));
    const again = await p.evaluate(async () => (await LAB_WASM.api("save_run", { run: lab.run })).setup.teams[1].drivers);
    check("Results: who played is kept when the file is saved again", JSON.stringify(again) === '["human","gladiator"]', JSON.stringify(again));
    // filtered: a selected subset
    await openFile(rep({ [T1]: 11, [T2]: 9 }));
    await p.selectOption("#f-winner", T1); await p.click("#f-apply");
    await p.waitForFunction(() => /battles match/.test(document.getElementById("filter-note").textContent), null, { timeout: 30000 });
    r = await tabNow();
    check("Results: filtered battles show a range and are labelled a selected subset, not the matchup", r.teams[T1].Wins === "11 (100%, range 74% to 100%)" && /selected subset.*not the matchup/i.test(r.call) && !/Too close/.test(r.call), JSON.stringify(r));
    await p.click("#f-clear"); await p.waitForFunction(() => /^Too close/.test(document.getElementById("win-call").textContent), null, { timeout: 30000 });
    // THE DEMO (tools/make_lab_demo.py) works its summary out on the page (demoSummary): on the same battles it must show what the engine's shows
    const real = await openFile(saved.lines.map((l) => l.winner), (f) => { f.lines = saved.lines; });
    const demo = await p.evaluate(async () => ({ info: await LAB_WASM.api("info", {}), units: (await LAB_WASM.api("list_units", {})).units, boards: (await LAB_WASM.api("list_boards", {})).boards }));
    const dctx = await b.newContext({ bypassCSP: true, viewport: { width: 1600, height: 1000 } }), dp = await dctx.newPage();
    dp.on("pageerror", (e) => out.errors.push("demo: " + e.message));
    await dctx.addInitScript((d) => { window.LAB_DEMO = d; }, { ...demo, lines: saved.lines, unitLabels: {}, setup: saved.setup, seconds: 1, histories: {}, viewer: "", banner: "", estimate: { per_battle: 1, threads: 1 }, autorun: true });
    await dp.goto(url);
    await dp.waitForFunction((n) => document.getElementById("filter-note").textContent.startsWith(`${n} battles`), battles, { timeout: 60000 });
    const shownDemo = await tabNow(dp);
    check("the demo shows the same win rates, ranges, bots and lead line as the engine's results", JSON.stringify([shownDemo.call, shownDemo.note, shownDemo.teams[T1], shownDemo.teams[T2]]) === JSON.stringify([real.call, real.note, real.teams[T1], real.teams[T2]]), JSON.stringify([shownDemo, real]));
    await dctx.close();
    // back to the run played above, for the checks that follow
    await p.evaluate(async (run) => { lab.run = run; await drawResults(); }, run);

    // a battle's replay
    await p.locator("#battle-tree tbody tr").first().click();
    // the Viewer is the play page WATCHING the battle as it is played again (2026-12-31): it shows steps while the engine is still at work
    await p.waitForFunction(() => { const f = document.getElementById("replay-frame"); try { return !!(f && /play\.html/.test(f.getAttribute("src") || "") && f.contentWindow.eval('typeof PB !== "undefined" && PB.watch && PB.hist.length > 0')); } catch (e) { return false; } }, null, { timeout: 120000 });
    check("a click on a battle opens its replay", await p.isVisible("#page-replay"));
    // KEEPER K10 begin: Report a problem on the front page, in the Viewer's bar and in the play page's Menu, opening a filled-in GitHub issue
    const issueOf = (href) => ({ ok: /^https:\/\/github\.com\/Logajam\/battletech-combat-lab\/issues\/new\?title=/.test(href || "") && (href || "").length < 7100, body: decodeURIComponent(((href || "").split("&body=")[1]) || "") });
    check("K10: the Viewer's bar has Report a problem", await p.isVisible("#viewer-report"));
    await p.click("#viewer-report"); await p.waitForTimeout(300);
    const vrep = issueOf(await p.getAttribute("#report-bug", "href"));
    check("K10: from the Viewer it opens the report, filled in with the battle in the Viewer", await p.isVisible("#report") && vrep.ok && /\| Battle in the Viewer \| battle \d+/.test(vrep.body) && /\| Browser \|/.test(vrep.body), vrep.body.slice(0, 300));
    await p.click("#report-close");
    const prep = await p.evaluate(() => { const w = document.getElementById("replay-frame").contentWindow; return w.eval('UI.menu = true; drawMenu(); const has = !!document.querySelector("#menu [data-act=bug-report]"); UI.menu = false; drawMenu(); problemCard(); ({ has, href: (document.querySelector("#card a.go") || {}).href || "" })'); });
    const pbody = issueOf(prep.href);
    check("K10: the play page's Menu has Report a problem, and its card links a filled-in issue with the dice seed", prep.has && pbody.ok && /\| Dice seed \|/.test(pbody.body) && /\| Screen \|/.test(pbody.body), pbody.body.slice(0, 300));
    await p.click("#viewer-close");
    check("K10: Report a problem shows on the front page's info line (Daniel, 2026-12-11: \"It needs to come back\")", await p.isVisible("#report-btn"));
    await p.click("#report-btn"); await p.waitForTimeout(300);
    const frep = issueOf(await p.getAttribute("#report-bug", "href"));
    check("K10: it opens a GitHub issue filled in with the build, browser, screen and game mode", await p.isVisible("#report") && frep.ok && /\| Build \| \w/.test(frep.body) && /\| Browser \|/.test(frep.body) && /\| Game mode \| local/.test(frep.body), frep.body.slice(0, 300));
    await p.click("#report-close");
    // KEEPER K10 end
    await p.click("#report-btn"); await p.waitForTimeout(200);
    check("Report a problem offers Copy report and Download report for a player without a GitHub account", await p.isVisible("#report-copy") && await p.isVisible("#report-download") && await p.evaluate(() => /\| Build \|/.test(BUGREPORT.text(lab.reportOpts))));
    await p.click("#report-close");
    check("Back closes the Viewer", !(await p.isVisible("#page-replay")));
    await ctx.close();
    // a phone: the Map tab's spare slot is "Preview map" and it opens the chosen map as a sheet
    const mctx = await b.newContext({ bypassCSP: true, viewport: { width: 390, height: 780 }, isMobile: true, hasTouch: true });
    const mp = await mctx.newPage();
    await mp.goto(url); await mp.waitForFunction(() => window.LAB_WASM && document.getElementById("loaded").textContent.length > 0, null, { timeout: 120000 });
    await mp.click("#tab-map");
    await mp.waitForFunction(() => { const l = document.querySelector("#ready-btn .l"); return l && l.textContent === "Preview map"; }, null, { timeout: 15000 }).catch(() => {});   // a slow machine (CI) relabels later than 400 ms
    await mp.waitForTimeout(200);
    check("on a phone's Map tab the spare slot reads Preview map", (await mp.textContent("#ready-btn .l")) === "Preview map" && await mp.isVisible("#ready-btn"));
    await mp.click("#ready-btn"); await mp.waitForTimeout(500);
    check("Preview map opens the chosen map as a sheet", await mp.evaluate(() => document.getElementById("chosen-box").classList.contains("open")));
    await mp.click("#map-peek-close"); await mp.click("#tab-units"); await mp.waitForTimeout(300);
    // off the Map tab it goes back to what it is there: with only bots in the game, Spectate (the owner, 2026-12-16)
    check("on the Units tab the spare slot is Spectate again (only bots play)", await mp.isVisible("#ready-btn") && (await mp.textContent("#ready-btn .l")) === "Spectate", await mp.textContent("#ready-btn .l"));
    // THE STATUS BAR NEVER HIDES WHAT IT SAYS (the owner, 2026-12-17: "Game isnt starting when I hold down run or watch"): the one-line bar once gave the
    // board name and the loaded count the whole line, so on a phone every refusal was set but had no width and Run looked dead. On an upright phone: the bar
    // is ONE line, a short tap on Run answers in words that can be READ (width, inside the screen), and a start with a team's start boxes all unticked is
    // refused in words, still on the Lab page.
    const seen = () => mp.evaluate(() => { const e = document.getElementById("run-error"), r = e.getBoundingClientRect(); return { text: e.textContent, w: r.width, left: r.left, right: r.right, top: r.top, bottom: r.bottom, vw: window.innerWidth, vh: window.innerHeight, bar: document.getElementById("infobar").getBoundingClientRect().height, path: location.pathname }; });
    for (const w of [360, 390, 412]) {
      await mp.setViewportSize({ width: w, height: 780 }); await mp.waitForTimeout(200);
      const bar = await mp.evaluate(() => document.getElementById("infobar").getBoundingClientRect().height);
      check(`the status bar is one line on a ${w} px phone`, bar < 40, bar);
    }
    await mp.setViewportSize({ width: 390, height: 780 }); await mp.waitForTimeout(200);
    const cb = await mp.locator("#commit-btn").boundingBox(); await mp.touchscreen.tap(cb.x + cb.width / 2, cb.y + cb.height / 2); await mp.waitForTimeout(300);
    let sn = await seen();
    check("a short tap on Run says why nothing started, in words a phone can read", /hold/i.test(sn.text) && sn.w > 150 && sn.left >= 0 && sn.right <= sn.vw && sn.top >= 0 && sn.bottom <= sn.vh, JSON.stringify(sn));
    await mp.click("#run-error"); sn = await seen();
    check("a tap on the message clears it", sn.text === "", JSON.stringify(sn));
    // THE WARNING NEVER COVERS THE BOX IT IS ABOUT (the owner, 2026-12-19: joining an online game, the warning that asks for a name hid the "Your name" box):
    // the toast and the online box both float at the bottom edge of the bar, and the toast (z-index above) sat on the box. It now rises above an open box.
    for (const [w, h] of [[390, 780], [1280, 800]]) {
      await mp.setViewportSize({ width: w, height: h }); await mp.waitForTimeout(200);
      const cover = await mp.evaluate(async () => {
        document.getElementById("online-box").classList.add("open"); document.getElementById("run-error").textContent = "Type your name in the Online box first: it becomes your team's name.";
        await new Promise((r) => setTimeout(r, 300));
        const e = document.getElementById("run-error").getBoundingClientRect(), n = document.getElementById("user-name").getBoundingClientRect();
        const out = { toastBottom: e.bottom, nameTop: n.top, nameBottom: n.bottom, toastTop: e.top, covers: e.bottom > n.top + 1 && e.top < n.bottom - 1 };
        document.getElementById("online-box").classList.remove("open"); document.getElementById("run-error").textContent = "";
        return out;
      });
      check(`the name warning does not cover the "Your name" box (${w} px wide)`, !cover.covers && cover.nameBottom > cover.nameTop, JSON.stringify(cover));
    }
    // THE COMMANDER LIST (the owner, 2026-12-23: "instead of bot change it to commander.  Put human at the top, Then the bots in order of elo"): the team box and the
    // Configure team window say Commander, Human is first, and the longer word is cut off on no screen.
    for (const [w, h] of [[390, 780], [844, 390], [1280, 800]]) {
      await mp.setViewportSize({ width: w, height: h }); await mp.waitForTimeout(200);
      const c = await mp.evaluate(() => {
        document.getElementById("tab-units").click();
        const box = document.querySelector("#tbot-0"), label = box.closest(".fld").querySelector("span"), pen = document.createElement("canvas").getContext("2d");
        pen.font = getComputedStyle(box).font;
        openTeamConfig(0);
        const cfg = document.querySelector('.teamcfg [data-f="bot"]'), said = cfg.closest("label").firstChild.textContent.trim();
        const list = (el) => [...el.options].map((o) => o.textContent), out = { label: label.textContent, said, list: list(box), same: list(cfg).join() === list(box).join(),
          labelNeeds: label.scrollWidth, labelHas: label.clientWidth, wordNeeds: Math.max(...list(box).map((x) => pen.measureText(x).width)), boxHas: box.clientWidth };
        document.querySelector(".teamcfg .closebox").click();
        return out;
      });
      check(`the Commander list: its name, Human first, nothing cut off (${w} px wide)`, c.label === "Commander" && c.said === "Commander" && c.list[0] === "Human" && c.same && c.list.length > 2
        && c.labelNeeds <= c.labelHas + 1 && c.wordNeeds + 16 <= c.boxHas, JSON.stringify(c));
    }
    await mp.setViewportSize({ width: 390, height: 780 }); await mp.waitForTimeout(200);
    // LAST START BOX STAYS ON (the owner, 2026-12-17: a team with none ticked was refused at the start, and "Last box stays on"): a tap on a team's only lit box does nothing,
    // on the team box's grid and on the Map page's; every other way to a team with none (an old saved page, the Core Rulebook mode, where Place does not count) puts its side back.
    const zs = () => mp.evaluate(() => ({ boxes: lab.teams[0].zone.boxes.slice(), place: !!lab.teams[0].zone.place, lit: [...document.querySelectorAll('#teams [data-zteam="0"] [data-box].on')].map((b) => +b.dataset.box) }));
    await mp.evaluate(() => { lab.teams[0].zone = null; zoneOf(lab.teams[0], 0); save(); paintZoneGrids(); });
    await mp.tap('#teams [data-zteam="0"] [data-box="3"]'); await mp.waitForTimeout(200);
    let z0 = await zs();
    check("a tap on a team's only lit start box (team box) does nothing", z0.boxes[3] === true && z0.boxes.filter(Boolean).length === 1 && z0.lit.includes(3), JSON.stringify(z0));
    await mp.tap('#teams [data-zteam="0"] [data-box="1"]'); await mp.tap('#teams [data-zteam="0"] [data-box="3"]'); await mp.waitForTimeout(200); z0 = await zs();
    check("with two lit, one can be turned off", !z0.boxes[3] && z0.boxes[1], JSON.stringify(z0));
    await mp.tap('#teams [data-zteam="0"] [data-box="1"]'); await mp.waitForTimeout(200); z0 = await zs();
    check("and then the last one stays on", z0.boxes[1] === true && z0.boxes.filter(Boolean).length === 1, JSON.stringify(z0));
    await mp.tap('#teams [data-zteam="0"] [data-box="4"]'); await mp.tap('#teams [data-zteam="0"] [data-box="1"]'); await mp.waitForTimeout(200); z0 = await zs();
    check("Place alone counts as a start: with Place on, the last side box can go", z0.place === true && z0.boxes.filter(Boolean).length === 0, JSON.stringify(z0));
    await mp.tap('#teams [data-zteam="0"] [data-box="4"]'); await mp.waitForTimeout(200); z0 = await zs();
    check("and then Place, now the last, stays on", z0.place === true && z0.boxes.filter(Boolean).length === 0, JSON.stringify(z0));
    const healed = await mp.evaluate(() => { lab.teams[0].zone = { boxes: new Array(9).fill(false), walk_on: true, place: false }; const sent = setup().teams[0].zone; const a = sent.boxes.some(Boolean); lab.teams[0].zone = { boxes: new Array(9).fill(false), walk_on: false, place: true }; lab.deploy.mode = "rulebook"; const b = setup().teams[0].zone.boxes.some(Boolean); lab.deploy.mode = "switch"; lab.teams[0].zone = null; zoneOf(lab.teams[0], 0); return { a, b, p: zonesProblem() }; });
    check("a team found with no box (an old saved page, or only Place in the Core Rulebook mode) gets its side back, so nothing is refused", healed.a && healed.b && healed.p === "", JSON.stringify(healed));
    await mp.evaluate(() => { save(); drawZones(); paintZoneGrids(); const g = document.querySelector('#zone-grids [data-zteam="0"]'); window.__mapGrid = !!g && !g.querySelector("[data-none]"); });
    check("the Map page's grid has no Clear button", await mp.evaluate(() => window.__mapGrid));
    // a hold's refusal for the checks below: the map is not ready (a state the page can still be in)
    const mapWas = await mp.evaluate(() => { const o = JSON.stringify(lab.map); Object.assign(lab.map, { mode: "stitch", cols: 1, rows: 1, cells: ["no-such.board"], cell: 0 }); return o; });
    await hold(mp); await mp.waitForTimeout(600); sn = await seen();
    check("a refused start gives words you can read, on the Lab page", /map is not ready/i.test(sn.text) && sn.w > 150 && sn.right <= sn.vw && sn.path.indexOf("play") < 0, JSON.stringify(sn));
    // THE HOLD ON A REAL PHONE (the owner's log, 2026-12-17: a hold sent pointercancel 26 ms in, because the button let the browser take the touch as a scroll; others began on
    // the button's inner text): the button takes no scroll or zoom, a hold that starts on its own text and drifts 40 px still completes, and a hold the phone takes over is stopped in
    // words. The map is still not ready here, so a completed hold ends in that refusal instead of starting a run.
    check("the Run button takes no browser scroll or zoom (touch-action none)", (await mp.evaluate(() => getComputedStyle(document.getElementById("commit-btn")).touchAction)) === "none");
    await mp.evaluate(() => { window.__hl = []; const o = window.LOG; window.LOG = (k, t) => { window.__hl.push(k + ": " + t); return o && o(k, t); }; document.getElementById("run-error").textContent = ""; });
    const lb = await mp.locator("#commit-btn .lab").boundingBox(), cdp = await mp.context().newCDPSession(mp), lx = lb.x + lb.width / 2, ly = lb.y + lb.height / 2;
    await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: lx, y: ly }] });
    for (let i = 1; i <= 9; i++) { await mp.waitForTimeout(120); await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: lx, y: ly - 4.5 * i }] }); }
    await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] }); await mp.waitForTimeout(500);
    sn = await seen(); let hl = await mp.evaluate(() => window.__hl);
    check("a touch hold that starts on the button's own text and drifts 40 px still completes", hl.some((x) => /hold complete/.test(x)) && /map is not ready/i.test(sn.text), JSON.stringify({ hl, text: sn.text }));
    check("the refusal a hold ends in is written to the diagnostic log", hl.some((x) => /message: .*map is not ready/i.test(x)), JSON.stringify(hl));
    await mp.evaluate(() => { window.__hl.length = 0; const b = document.getElementById("commit-btn"); document.getElementById("run-error").textContent = ""; b.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerId: 9, button: 0, clientX: 10, clientY: 10 })); });
    await mp.waitForTimeout(60);
    await mp.evaluate(() => document.getElementById("commit-btn").dispatchEvent(new PointerEvent("pointercancel", { bubbles: true, pointerId: 9 })));
    await mp.waitForTimeout(900); sn = await seen(); hl = await mp.evaluate(() => window.__hl);
    check("a hold the phone takes over (pointercancel) is stopped in words and starts nothing", /took the touch/i.test(sn.text) && !hl.some((x) => /hold complete/.test(x)), JSON.stringify({ hl, text: sn.text }));
    await mp.evaluate((was) => { lab.map = JSON.parse(was); save(); drawBoards(); document.getElementById("run-error").textContent = ""; }, mapWas);
    // THE TEAM LIST ON AN UPRIGHT PHONE (the owner, 2026-12-15): unit and model in their own columns; Gunnery and Piloting have up and down arrows,
    // and their columns are exactly the box plus its arrows wide, so Configure and Remove show without scrolling sideways. Tried with the
    // library's longest unit name in the team, at the common phone widths.
    await mp.evaluate(() => { const t = lab.teams[lab.cur], long = lab.units.filter((u) => u.ok).sort((a, b) => b.name.length - a.name.length)[0]; t.units.push(unitEntry(long.id)); save(); drawTeams(); });
    const heads = await mp.evaluate(() => [...document.querySelectorAll(".tcol.cur .list thead th")].map((th) => th.textContent.trim()));
    check("the team list has Unit and Model in their own columns", heads.includes("Unit") && heads.includes("Model"), JSON.stringify(heads));
    for (const w of [360, 390, 412]) {
      await mp.setViewportSize({ width: w, height: 780 }); await mp.waitForTimeout(300);
      const fit = await mp.evaluate(() => {
        const col = document.querySelector(".tcol.cur"), l = col && col.querySelector(".list"); if (!l) return { ok: false, why: "no team list" };
        const rights = [...col.querySelectorAll("[data-config], [data-remove]")].map((b) => b.getBoundingClientRect().right);
        const th = col.querySelector("th.skill").getBoundingClientRect().width, step = col.querySelector(".step").getBoundingClientRect().width;
        const box = col.querySelector(".step input").getBoundingClientRect().width, arr = col.querySelector(".step .arr").getBoundingClientRect().width;
        return { ok: rights.length > 0 && rights.every((r) => r <= window.innerWidth) && l.scrollWidth <= l.clientWidth + 1, exact: Math.abs(th - (box + arr)) < 0.6 && Math.abs(step - (box + arr)) < 0.6,
          vw: window.innerWidth, maxRight: Math.max(...rights), sw: l.scrollWidth, cw: l.clientWidth, th, box, arr };
      });
      check(`an upright phone ${w} px wide shows every Configure and Remove button without scrolling sideways`, fit.ok, JSON.stringify(fit));
      check(`at ${w} px the Gunnery and Piloting columns are exactly the box plus its arrows wide`, fit.exact, JSON.stringify(fit));
    }
    const g0 = await mp.evaluate(() => lab.teams[lab.cur].units[0].gunnery);
    await mp.click(`.tcol.cur button[data-step="g-${await mp.evaluate(() => lab.cur)}-0"][data-by="${g0 >= 8 ? -1 : 1}"]`); await mp.waitForTimeout(200);
    const g1 = await mp.evaluate(() => lab.teams[lab.cur].units[0].gunnery);
    check("a Gunnery arrow moves the skill by one (the team list redraws with it)", g1 === g0 + (g0 >= 8 ? -1 : 1), `${g0} -> ${g1}`);
    const greyed = await mp.evaluate(() => { const u = lab.teams[lab.cur].units[0]; u.piloting = 0; drawTeams(); const ti = lab.cur; return { dn: document.querySelector(`button[data-step="p-${ti}-0"][data-by="-1"]`).disabled, up: document.querySelector(`button[data-step="p-${ti}-0"][data-by="1"]`).disabled }; });
    check("an arrow that would pass 0 or 8 is greyed out", greyed.dn && !greyed.up, JSON.stringify(greyed));
    await mctx.close();
    // AN ABANDONED GAME COMES BACK BY ITSELF (the owner, 2026-12-02): a game kept in the browser, a fresh visit -> straight back into it; asking for the Lab again in that tab stays
    const rctx = await b.newContext({ bypassCSP: true, viewport: { width: 800, height: 700 } });
    await rctx.addInitScript(() => { try { if (!localStorage.getItem("bm_seeded")) { localStorage.setItem("bm_seeded", "1"); localStorage.setItem("bm_save", "{}"); } } catch (e) { /* no storage */ } });
    const rp = await rctx.newPage();
    await rp.goto(url);
    await rp.waitForURL(/play\.html\?resume=1/, { timeout: 30000 }).then(() => check("a kept game takes a fresh visit straight back into it", true)).catch(() => check("a kept game takes a fresh visit straight back into it", false, rp.url()));
    await rp.goto(url); await rp.waitForTimeout(2500);
    check("the same tab asking for the Lab again stays on the Lab", /index\.html|\/$/.test(new URL(rp.url()).pathname) && !/play\.html/.test(rp.url()), rp.url());
    await rctx.close();
    // ---- 2D MAP ROADS (2026-12-19, the owner: "hexes with dots in them, but not the connections"): a road is a band between the hexes beside it, not a dot in each
    {
      const rd = await b.newContext({ bypassCSP: true }); const q = await rd.newPage(); await q.goto(url); await q.waitForFunction(() => window.BoardArt, null, { timeout: 20000 });
      const road = await q.evaluate(() => {
        const R = 20, SQ = Math.sqrt(3), cv = document.createElement("canvas"); cv.width = 400; cv.height = 300; const g = cv.getContext("2d");
        const centre = (c, r) => [R + (c - 1) * 1.5 * R, (SQ / 2) * R + (r - 1) * SQ * R + (c % 2 === 0 ? (SQ / 2) * R : 0)];
        const mk = (f) => ({ level: 0, f });
        // a road down column 1 (rows 1-3), another along the next two columns that ends beside it (2,1) -> not joined to (1,3); one lone road hex at (5,3)
        const hexes = new Map([["1,1", mk({ road: "1" })], ["1,2", mk({ road: "1" })], ["1,3", mk({ road: "1" })], ["3,1", mk({})], ["5,3", mk({ road: "1" })], ["3,3", mk({})]]);
        BoardArt.paintHexes(g, [{ board: { hexes }, ox: 0, oy: 0 }], R);
        const px = (x, y) => { const d = g.getImageData(Math.round(x), Math.round(y), 1, 1).data; return [d[0], d[1], d[2]]; };
        const grey = (p) => Math.abs(p[0] - p[1]) < 14 && Math.abs(p[1] - p[2]) < 14 && p[0] < 130;
        const [x1, y1] = centre(1, 1), [x2, y2] = centre(1, 2), [x3, y3] = centre(1, 3), [x5, y5] = centre(5, 3), [x4, y4] = centre(3, 1);
        const q1 = (ax, ay, bx, by) => grey(px(ax + (bx - ax) * 0.3, ay + (by - ay) * 0.3)) && grey(px(ax + (bx - ax) * 0.7, ay + (by - ay) * 0.7));   // a quarter in from each end, off the hexes' shared edge (its outline blends)
        return { between: q1(x1, y1, x2, y2), between2: q1(x2, y2, x3, y3), joint: grey(px(x2, y2)), lone: grey(px(x5, y5)), beside: grey(px(x1 + R * 0.5, y1 + R * 0.6)), bare: grey(px(x4, y4)) };
      });
      check("2D map: a road is drawn between the road hexes beside it, not as a dot in each", road.between && road.between2 && road.joint && road.lone && !road.beside && !road.bare, JSON.stringify(road));
      await rd.close();
    }
  } catch (e) {
    check("the page run did not stop early", false, e.message.split("\n").slice(0, 6).join(" | "));
    if (process.env.WEB_UI_SHOT) { try { for (const c of b.contexts()) for (const pg of c.pages()) await pg.screenshot({ path: process.env.WEB_UI_SHOT }); } catch (x) { /* no picture */ } }
  }
  console.log("RESULT " + JSON.stringify(out));
  await b.close();
})();
"""


def stale():
    """True when web_lab/ is missing or older than any file it is built from (the engine, the Lab's code and pages, the
    browser glue, the build script), so the check never passes on an old build."""
    built = os.path.join(WEB, "battlerom.wasm")
    if not os.path.exists(built):
        return True
    when = os.path.getmtime(built)
    for d in ("engine/core/src", "engine/lab/src", "engine/lab/web", "engine/wasm", "engine/defaults"):
        for root, _, files in os.walk(os.path.join(REPO_ROOT, d)):
            if any(os.path.getmtime(os.path.join(root, f)) > when for f in files):
                return True
    return os.path.getmtime(os.path.join(REPO_ROOT, "tools", "build_web_lab.py")) > when


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--battles", type=int, default=12)
    ap.add_argument("--rebuild", action="store_true", help="rebuild web_lab/ first (tools/build_web_lab.py)")
    a = ap.parse_args()
    if not shutil.which("node"):
        print("SKIP: node is needed"); return 77
    node_path = subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()
    if not os.path.isdir(os.path.join(node_path, "playwright")):
        print("SKIP: Playwright is not installed"); return 77
    if a.rebuild or stale():
        if not shutil.which("cargo"):
            print("SKIP: no web build and no cargo to make one"); return 77
        r = subprocess.run([sys.executable, os.path.join(REPO_ROOT, "tools", "build_web_lab.py")], capture_output=True, text=True)
        if r.returncode:
            print("SKIP: the web build could not be made (is the wasm32 target installed?)\n" + r.stdout[-800:] + r.stderr[-800:]); return 77
    port = free_port()
    web = subprocess.Popen([sys.executable, "-m", "http.server", str(port), "--bind", "127.0.0.1", "--directory", WEB], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        time.sleep(0.5)
        with tempfile.TemporaryDirectory() as tmp:
            nf = os.path.join(tmp, "ui.js"); open(nf, "w").write(NODE)
            t0 = time.time()
            p = subprocess.run(["node", nf, f"http://127.0.0.1:{port}/index.html", str(a.battles)], capture_output=True, text=True,
                               env={**os.environ, "NODE_PATH": node_path}, timeout=1800)
            took = time.time() - t0
    finally:
        web.terminate()
    line = next((l for l in p.stdout.splitlines() if l.startswith("RESULT ")), None)
    if not line:
        print("FAIL: the page gave no result\n", p.stdout[-2000:], p.stderr[-2000:]); return 1
    out = json.loads(line[7:])
    failures = 0
    for c in out["checks"]:
        print(f"{'ok  ' if c['ok'] else 'FAIL'} {c['name']}" + (f"  ({c['detail']})" if c["detail"] and not c["ok"] else ""))
        failures += 0 if c["ok"] else 1
    if out["errors"]:
        print("FAIL page errors:", out["errors"]); failures += 1
    print(f"({len(out['checks'])} checks in {took:.0f} s)")
    print("ALL PASSED" if not failures else f"{failures} FAILED")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
