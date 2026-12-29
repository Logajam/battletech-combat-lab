"""
tests/check_web_online.py - ONLINE PLAY (P6; the owner, 2026-12-01): two browsers, each with its own Combat Lab page, connect with the pasted
codes, fill in their own teams on the shared Units tab, press Ready, and play ONE battle together (both pages run the whole battle and trade
only the answers, play.js `remoteWait`). The two battles must end the same: the same log, the same final units.

    python tests/check_web_online.py [--rebuild]

Needs node + Playwright (global) and a built web_lab/ (built when missing). Serves web_lab/ with the isolation headers a service worker adds on
a real host. The browsers connect over the loopback (no STUN server is reachable from a test container; local candidates are enough).
Exit code 0 = passed; 77 = skipped (no node / Playwright).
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
const base = process.argv[2], relay = process.argv[3];
const errs = [];
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const fail = (m) => { console.log("FAIL " + m); process.exitCode = 1; };
// the scripted player (the same policy as check_web_play.py), run inside the play page
const AUTO = `(() => {
  const POLICY = (r) => {
    const k = r.kind;
    if (k === "deploy") return { hex: r.hexes[0], facing: "N" };
    if (k === "move_order" || k === "fire_order") return { unit: r.candidates[0] };
    if (k === "movement") { let best = null; for (const o of r.options) { const key = (o.mode === "Run" ? 1 : 0) * 1e6 + o.mp; if (!best || key > best.key) best = { key, o }; } return best ? { hex: best.o.hex, facing: best.o.facing, mode: best.o.mode } : { stay: true }; }
    if (k === "target") return { target: r.secondary ? null : r.enemies[0].id };
    if (k === "declaration") return { weapons: r.weapons.filter((w) => w.in_range && !w.needs_twist).map((w) => w.id) };
    if (k === "stand_up") return { stand: true };
    if (k === "boost" || k === "jump_boost") return { use: false };
    if (k === "spot" || k === "tag") return { target: null };
    if (k === "end_phase") return {};
    return { kind: r.kinds.length ? r.kinds[0].kind : null };
  };
  window.__asked = [];
  setInterval(() => {
    const r = __bm.req;
    if (!r || __bm.over || window.__lastSeq === __bm.seq) return;
    window.__lastSeq = __bm.seq;
    { const id = r.unit != null ? r.unit : (r.candidates || [])[0]; const u = (r.units || []).find((x) => x.id === id); window.__asked.push(r.kind + ":" + (u ? u.team : "?")); }
    // what a person's fingers do: two quick queries at once (the engine takes one at a time), then the answer
    if (r.unit != null) { query({ q: "equipment", unit: r.unit }); query({ q: "switches", unit: r.unit, switches: {} }); query({ q: "equipment", unit: r.unit }); }
    send(POLICY(r));
  }, 40);
})()`;
(async () => {
  const b = await chromium.launch({ args: ["--disable-features=WebRtcHideLocalIpsWithMdns"] });
  const lab = async (name, useRelay) => {
    const ctx = await b.newContext({ viewport: { width: 1280, height: 900 } });
    const p = await ctx.newPage();
    await ctx.addInitScript((n) => { let k = n; crypto.getRandomValues = (a) => { for (let i = 0; i < a.length; i++) { k = (Math.imul(k, 1664525) + 1013904223) >>> 0; a[i] = k; } return a; }; }, name === "Dana" ? 12345 : 67890);
    p.on("pageerror", (e) => errs.push(name + ": " + e));
    await p.goto(base + "/index.html" + "?relay=" + (useRelay ? encodeURIComponent(relay) : "off"));
    await p.waitForFunction(() => window.crossOriginIsolated && window.__online && typeof lab !== "undefined" && lab.units && lab.units.length && lab.teams.length, null, { timeout: 90000 });
    await p.evaluate((n) => { const e = document.getElementById("user-name"); e.value = n; e.dispatchEvent(new Event("change")); }, name);
    return { ctx, p, name };
  };
  const ro = (p) => p.waitForFunction(() => [...document.querySelectorAll("textarea")].some((t) => t.readOnly && t.value.startsWith("BR")), null, { timeout: 30000 }).then(() => p.evaluate(() => [...document.querySelectorAll("textarea")].find((t) => t.readOnly && t.value.startsWith("BR")).value));
  const btn = (p, text) => p.getByRole("button", { name: text, exact: true }).click();
  const waitOn = (x) => x.p.waitForFunction(() => window.__online.on, null, { timeout: 90000 });

  // ---- 1. the long codes still work (no relay on these pages): host code -> guest, reply -> host
  {
    const X = await lab("Xena", false), Y = await lab("Yuri", false);
    await X.p.click("#online-btn"); await btn(X.p, "Host a game");
    const code = await ro(X.p); console.log("CODE LENGTH host " + code.length);
    await Y.p.click("#online-btn"); await btn(Y.p, "Join a game");
    await Y.p.locator("textarea:not([readonly])").first().fill(code); await btn(Y.p, "Join");
    const reply = await ro(Y.p);
    await X.p.locator("textarea:not([readonly])").first().fill(reply); await btn(X.p, "Connect");
    await waitOn(X); await waitOn(Y);
    console.log("LONG CODES CONNECTED");
    await X.ctx.close(); await Y.ctx.close();
  }

  // KEEPER K24 begin
  // ---- DIFFERENT UNIT LISTS (the owner, 2026-12-28: "Connection is being refused because the unit counts differ. That needs to stop"): the host has
  // Combined Arms on and picks a vehicle and a 'Mech the joiner does not have on file; the joiner gets temporary copies, takes the host's options,
  // plays the same battle, and after leaving has their own options and team again, with the unit list as it was
  {
    const X = await lab("Hana", false), Y = await lab("Juno", false);
    await X.p.evaluate(() => { lab.options.VEHICLES = true; save(); UT.sync(); drawOptions(); });
    await X.p.waitForFunction(() => lab.units.some((u) => u.kind === "tracked"), null, { timeout: 60000 });
    const lost = "Atlas AS7-K.mtf";
    const before = await Y.p.evaluate((id) => {
      lab.units = lab.units.filter((u) => u.id !== id); lab.byId.delete(id);                   // a unit this browser does not have on file
      lab.options = { FIGHT_TO_THE_DEATH: true }; lab.teams[0].units = []; addUnits(lab.teams[0], ["Locust LCT-1V.mtf"]); save(); drawTeams();
      return { units: lab.units.length, options: JSON.stringify(lab.options), first: lab.teams[0].units.map((u) => u.id).join() };
    }, lost);
    await X.p.click("#online-btn"); await btn(X.p, "Host a game");
    const code = await ro(X.p);
    await Y.p.click("#online-btn"); await btn(Y.p, "Join a game");
    await Y.p.locator("textarea:not([readonly])").first().fill(code); await btn(Y.p, "Join");
    const reply = await ro(Y.p);
    await X.p.locator("textarea:not([readonly])").first().fill(reply); await btn(X.p, "Connect");
    await waitOn(X); await waitOn(Y);
    const tank = await X.p.evaluate(() => lab.units.find((u) => u.kind === "tracked" && u.ok !== false && u.tons >= 40).id);
    await X.p.evaluate(([a, t]) => { lab.teams[0].units = []; addUnits(lab.teams[0], [a, t]); save(); drawTeams(); }, [lost, tank]);
    await Y.p.evaluate(() => { lab.teams[1].units = []; addUnits(lab.teams[1], ["Awesome AWS-8Q.mtf"]); save(); drawTeams(); });
    await X.p.waitForFunction(() => lab.teams[1].units.length === 1 && lab.teams[1].units[0].id === "Awesome AWS-8Q.mtf", null, { timeout: 30000 });
    await Y.p.waitForFunction((t) => lab.teams[0].units.length === 2 && lab.teams[0].units.some((u) => (u.base || u.id) === t) && lab.teams[0].units.every((u) => u.bv != null) && !__online.waiting.size && lab.vehicles, tank, { timeout: 90000 })
      .catch(async () => { console.log("JUNO STATE " + JSON.stringify(await Y.p.evaluate(() => ({ teams: lab.teams.map((t) => t.units.map((u) => u.id)), wait: [...__online.waiting], err: document.getElementById("run-error").textContent })))); throw new Error("the joiner did not get the host's units"); });
    const got = await Y.p.evaluate((id) => ({ names: lab.teams[0].units.map((u) => u.name), listed: lab.byId.has(id), opts: lab.options.VEHICLES === true && !lab.options.FIGHT_TO_THE_DEATH }), lost);
    console.log("Juno sees " + JSON.stringify(got));
    if (got.listed) fail("the temporary copy was added to the joiner's unit list");
    if (!got.opts) fail("the joiner is not using the host's options");
    if (got.names.some((n) => /modified/i.test(n))) fail("a temporary copy is shown as a modified unit: " + got.names);
    await X.p.click("#ready-btn"); await Y.p.click("#ready-btn");
    const frames = [];
    for (const x of [X, Y]) { await x.p.waitForSelector("#game-frame", { state: "attached", timeout: 60000 }); frames.push(await (await x.p.$("#game-frame")).contentFrame()); }
    for (const p of frames) await p.waitForFunction(() => window.__bm && window.__bm.units && window.__bm.units.length === 3, null, { timeout: 90000 });
    for (const p of frames) await p.evaluate(AUTO);
    for (const p of frames) await p.waitForFunction(() => window.__bm.seq >= 8 || window.__bm.over, null, { timeout: 120000 });
    const n = Math.min(...await Promise.all(frames.map((p) => p.evaluate(() => __bm.log.length))));
    const logs = await Promise.all(frames.map((p) => p.evaluate((k) => ({ log: JSON.stringify(__bm.log.slice(0, k)), desync: window.__desync || null }), n)));
    if (logs[0].log !== logs[1].log || logs.some((l) => l.desync)) fail("the battles with a temporary copy differ");
    for (const x of [X, Y]) await x.p.evaluate(() => { window.confirm = () => true; });
    await Y.p.evaluate(() => __online.leaveGame());
    const after = await Y.p.evaluate(() => ({ units: lab.units.length, options: JSON.stringify(lab.options), first: lab.teams[0].units.map((u) => u.id).join(), mine: lab.teams[1].units.map((u) => u.id).join(), vehicles: lab.vehicles }));
    if (after.units !== before.units || after.options !== before.options || after.first !== before.first || after.mine !== "Awesome AWS-8Q.mtf" || after.vehicles) fail("the joiner's own setup was not put back: " + JSON.stringify({ before, after }));
    console.log("DIFFERENT UNIT LISTS OK");
    await X.ctx.close(); await Y.ctx.close();
  }
  // KEEPER K24 end

  // ---- 2. the short room code (through the relay): the host reads out five characters, the guest types them, nothing is pasted
  const A = await lab("Dana", true), B = await lab("Sam", true);
  await A.p.click("#online-btn"); await btn(A.p, "Host a game");
  await A.p.waitForSelector("#online-short", { timeout: 30000 });
  const room = (await A.p.textContent("#online-short")).trim();
  console.log("ROOM CODE " + room);
  if (!/^[A-Z2-9]{5}$/.test(room)) fail("the room code is not five characters: " + room);
  await B.p.click("#online-btn"); await btn(B.p, "Join a game");
  await B.p.locator("textarea:not([readonly])").first().fill(room); await btn(B.p, "Join");
  await waitOn(A); await waitOn(B);
  console.log("CONNECTED");

  // ---- A MALICIOUS OTHER PLAYER (the owner, 2026-12-28: "preventing malicious actors from doing anything malicious"): a file is never sent because it was asked for;
  // what is not the joiner's to say (the saved game, the seats, the map, the start) changes nothing; tags and paths in a team are refused or defused. The desktop
  // program's side, and shared maps: tests/check_lab_online.py
  {
    await A.p.evaluate(() => { window.__out = []; const s0 = __online.peer._raw; __online.peer._raw = function (m) { window.__out.push(m && m.t); return s0.call(this, m); }; });
    const before = await A.p.evaluate(() => JSON.stringify([lab.map.cells, lab.options, lab.teams[0].units.map((u) => u.id)]));
    await B.p.evaluate(() => {
      const raw = (m) => __online.peer.send(m), good = setup(), tag = '<img src=x class=evil>';
      raw({ t: "need", ids: ["/etc/passwd", "../defaults.json", "Atlas AS7-K.mtf"] });
      raw({ t: "setup", setup: { ...good, board: "maps/x.board", options: { FIGHT_TO_THE_DEATH: true } } });
      raw({ t: "saved", i: 0, n: 1, seat: 1, data: JSON.stringify({ battlerom_game: 1, seed: 1, setup: good, orders: { events: [] } }) });
      raw({ t: "seat", seat: 1 }); raw({ t: "start", setup: good, seed: 5 });
      raw({ t: "roster", players: 5, watchers: [{ name: tag, on: tag }] }); raw(null); raw(7); raw({ t: 5 });
      raw({ t: "team", team: { ...good.teams[1], units: [{ unit: "C:\\x\\y.mtf" }] } });
      raw({ t: "team", team: { ...good.teams[1], colour: '"><img src=x class=evil>', units: [{ unit: "Locust LCT-1V.mtf", gunnery: tag, piloting: '5"><img src=x class=evil>' }, { unit: tag, mtf_text: "chassis:" + tag + "\nmodel:" + tag + "\nMass:20", custom: tag }] } });
    });
    await A.p.waitForFunction(() => lab.teams[1].units.length === 2, null, { timeout: 20000 }).catch(() => fail("the team with tags in it was not shown at all"));
    const st = await A.p.evaluate(() => ({ now: JSON.stringify([lab.map.cells, lab.options, lab.teams[0].units.map((u) => u.id)]), evil: document.querySelectorAll(".evil").length, out: window.__out, save: !!__online.save, started: __online.started }));
    if (st.now !== before || st.save || st.started) fail("the joiner changed what is the host's: " + JSON.stringify([before, st.now, st.save, st.started]));
    if (st.evil) fail(st.evil + " tags of the other player's got into the page");
    if (st.out.some((t) => t === "file" || t === "units" || t === "part")) fail("a file was sent because it was asked for: " + st.out);
    // no Ready was pressed by the host here, so a joiner that says it is ready does not start anything; put the joiner's own team back
    await B.p.evaluate(() => { __online.lastSent = null; save(); });
    console.log("MALICIOUS JOINER OK");
  }

  // ---- the shared Units tab: each fills their own team; the other's shows, locked, under their name
  await A.p.evaluate(() => { lab.teams[0].units = []; addUnits(lab.teams[0], ["Atlas AS7-K.mtf", "Griffin GRF-1N.mtf"]); });
  await B.p.evaluate(() => { lab.teams[1].units = []; addUnits(lab.teams[1], ["Awesome AWS-8Q.mtf", "Hunchback HBK-4G.mtf"]); });
  for (const x of [A, B]) {
    await x.p.waitForFunction(() => lab.teams.length === 2 && lab.teams[0].units.length === 2 && lab.teams[1].units.length === 2, null, { timeout: 30000 }).catch(async () => {
      console.log(x.name + " STATE " + JSON.stringify(await x.p.evaluate(() => ({ teams: lab.teams.map((t) => [t.name, t.units.length]), on: __online.on, role: __online.role, peer: __online.peer && __online.peer.state }))));
      throw new Error("the teams did not sync");
    });
    const st = await x.p.evaluate(() => ({ names: lab.teams.map((t) => t.name), inert: [0, 1].map((i) => document.getElementById("wt-" + i).closest(".win.team").inert), bots: lab.teams.map((t) => t.bot) }));
    console.log(x.name + " sees " + JSON.stringify(st));
    if (st.names.join() !== "Dana,Sam") fail(x.name + ": team names are " + st.names);
    const mine = x === A ? 0 : 1;
    if (st.inert[mine] || !st.inert[1 - mine]) fail(x.name + ": the locks are wrong " + st.inert);
    if (st.bots.join() !== "human,human") fail(x.name + ": bots are " + st.bots);
    // an online game is two teams, fixed: no adding or removing, and the page shows the player's own team (the owner, 2026-12-02)
    const lk = await x.p.evaluate(() => ({ add: document.getElementById("team-add").disabled, rm: [...document.querySelectorAll('[id^="trm-"]')].every((b) => b.disabled), cur: lab.cur, locked: !!lab.locked }));
    if (!lk.add || !lk.rm || !lk.locked || lk.cur !== mine) fail(x.name + ": the team lock is wrong " + JSON.stringify(lk));
  }

  // ---- the Lobby button shows everyone connected; the player's own team box renames them (the owner, 2026-12-05)
  await B.p.click("#online-btn");
  const roster = await B.p.evaluate(() => [...document.querySelectorAll("#online-roster .roster-row")].map((r) => r.textContent));
  if (roster.length !== 2 || !roster[0].includes("Dana") || !roster[1].includes("Sam") || !roster[1].includes("(you)")) fail("the lobby roster is wrong: " + JSON.stringify(roster));
  await B.p.keyboard.press("Escape");
  if (await B.p.evaluate(() => document.getElementById("tname-1").disabled)) fail("the player's own team name is locked");
  await B.p.fill("#tname-1", "Samwise"); await B.p.dispatchEvent("#tname-1", "change");
  await A.p.waitForFunction(() => lab.teams[1].name === "Samwise" && document.querySelector("#online-roster").textContent.includes("Samwise"), null, { timeout: 20000 }).catch(() => fail("the rename in the team box did not reach the other player"));
  await B.p.fill("#tname-1", "Sam"); await B.p.dispatchEvent("#tname-1", "change");
  await A.p.waitForFunction(() => lab.teams[1].name === "Sam", null, { timeout: 20000 }).catch(() => fail("the name did not go back"));
  console.log("LOBBY ROSTER AND RENAME OK");

  // ---- A WATCHER (the owner, 2026-12-15: "players without forces watch a game between humans ... more players then there are teams. (still need a
  // ready check from everyone.)"): a third person types the same room code under "Watch a game"; the host's page lets them in; they see both teams,
  // locked, and the people; the game waits for their Ready too; their page shows the battle the host's page sends and ends with the same result
  const W = await lab("Wren", true);
  await W.p.click("#online-btn"); await btn(W.p, "Watch a game");
  await W.p.locator("textarea:not([readonly])").first().fill(room); await btn(W.p, "Watch");
  await waitOn(W);
  await W.p.waitForFunction(() => __online.role === "watcher" && lab.teams.length === 2 && lab.teams[0].units.length === 2 && lab.teams[1].units.length === 2 && __online.roster, null, { timeout: 60000 })
    .catch(async () => { console.log("WREN STATE " + JSON.stringify(await W.p.evaluate(() => ({ teams: lab.teams.map((t) => [t.name, t.units.length]), role: __online.role, roster: __online.roster })))); throw new Error("the watcher did not get the setup"); });
  {
    const st = await W.p.evaluate(() => ({ names: lab.teams.map((t) => t.name), inert: [0, 1].map((i) => document.getElementById("wt-" + i).closest(".win.team").inert), map: document.getElementById("page-map").inert }));
    console.log("Wren sees " + JSON.stringify(st));
    if (st.names.join() !== "Dana,Sam") fail("the watcher's team names are " + st.names);
    if (!st.inert[0] || !st.inert[1] || !st.map) fail("the watcher can change the setup: " + JSON.stringify(st));
  }
  for (const x of [A, B]) await x.p.waitForFunction(() => document.getElementById("online-roster").textContent.includes("Wren"), null, { timeout: 30000 }).catch(() => fail(x.name + " does not list the watcher"));
  {
    const wr = await W.p.evaluate(() => [...document.querySelectorAll("#online-roster .roster-row")].map((r) => r.textContent));
    if (wr.length !== 3 || !wr[0].includes("Dana") || !wr[1].includes("Sam") || !wr[2].includes("Wren") || !wr[2].includes("(you)")) fail("the watcher's roster is wrong: " + JSON.stringify(wr));
  }
  console.log("WATCHER JOINED");

  // ---- Ready on both sides (each click opens the play page), then the game
  // (the game is a frame over the lobby page, not a new tab: a phone put the lobby's background tab to sleep and the game stopped receiving)
  const gameFrame = async (x) => { await x.p.waitForSelector("#game-frame", { state: "attached", timeout: 60000 }); return (await (await x.p.$("#game-frame")).contentFrame()); };
  // The owner, 2026-12-05: pressing and holding the big PLAY button while connected took a player into their own hotseat game. Online it is the
  // READY button, and a Ready flag shows in the title bar of the team box (no game starts until both are ready)
  if ((await B.p.textContent("#commit-btn .lab")).trim() !== "Ready") fail("the big button online is not Ready: " + await B.p.textContent("#commit-btn .lab"));
  await A.p.click("#ready-btn");
  await B.p.waitForFunction(() => { const f = document.getElementById("rf-0"); return f && f.textContent.includes("Ready") && !f.textContent.includes("Not"); }, null, { timeout: 20000 });
  const flagB = await B.p.evaluate(() => [document.getElementById("rf-0").textContent, document.getElementById("rf-1").textContent]);
  if (!flagB[1].includes("Not")) fail("the guest's own flag should say Not ready: " + flagB);
  const bb = await (await B.p.$("#commit-btn")).boundingBox();
  await B.p.mouse.move(bb.x + bb.width / 2, bb.y + bb.height / 2); await B.p.mouse.down(); await B.p.waitForTimeout(2500); await B.p.mouse.up();
  // both players are ready, the watcher is not: no game yet
  await sleep(4000);
  if (await A.p.$("#game-frame")) fail("the game started before the watcher was ready");
  if (!/Wren/.test(await A.p.textContent("#online-status"))) fail("the host's status does not say who is not ready: " + await A.p.textContent("#online-status"));
  await W.p.click("#ready-btn");
  let pa = await gameFrame(A); let pb = await gameFrame(B);
  let pw = await gameFrame(W);
  if (A.p.context().pages().length !== 1) fail("a new tab opened for the game");
  for (const p of [pa, pb]) await p.waitForFunction(() => typeof window.startOnline === "function", null, { timeout: 60000 });
  for (const p of [pa, pb]) await p.waitForFunction(() => window.__bm && window.__bm.setup, null, { timeout: 60000 });
  console.log("STARTED");
  // ---- Menu > Lab from inside the game: the frame is hidden, the game goes on behind the lobby, Return to game shows it again
  await pa.evaluate(() => toLab("index.html", "hide"));
  await A.p.waitForFunction(() => document.getElementById("game-frame").style.display === "none" && document.querySelector("#ready-btn .l").textContent === "Return to game", null, { timeout: 20000 })
    .catch(() => fail("hiding the game did not offer Return to game"));
  await A.p.click("#ready-btn");
  if (await A.p.evaluate(() => document.getElementById("game-frame").style.display) === "none") fail("Return to game did not show the game again");
  console.log("HIDE AND RETURN OK");
  for (const p of [pa, pb]) await p.evaluate(AUTO);
  // ---- the game page is closed by accident in the middle of the battle: the lobby brings it back, the battle goes on and ends the same
  // (the owner, 2026-12-02: "returning to an online match should be more robust; I can escape too easily and can't get back")
  await pa.waitForFunction(() => window.__bm.seq >= 12 || window.__bm.over, null, { timeout: 120000 });
  const seqAtClose = await pa.evaluate(() => window.__bm.seq);
  await sleep(600);
  await A.p.evaluate(() => document.getElementById("game-frame").remove());
  await A.p.waitForFunction(() => document.querySelector("#ready-btn .l").textContent === "Return to game" && !document.getElementById("ready-btn").disabled, null, { timeout: 20000 })
    .catch(async () => { console.log("DANA LOBBY " + JSON.stringify(await A.p.evaluate(() => ({ t: document.querySelector("#ready-btn .l").textContent, started: window.__online.started, st: document.getElementById("online-status").textContent })))); throw new Error("the lobby never offered Return to game"); });
  console.log("DANA'S GAME PAGE CLOSED AT QUESTION " + seqAtClose + "; the lobby offers Return to game");
  await A.p.click("#ready-btn");
  const pa2 = await gameFrame(A);
  await pa2.waitForFunction(() => window.__bm && window.__bm.units && window.__bm.units.length && typeof window.__bm.seq === "number", null, { timeout: 60000 })
    .catch(async () => { console.log("DANA RETURN STUCK " + JSON.stringify(await pa2.evaluate(() => ({ phase: window.__bm && window.__bm.phaseText, ask: (document.getElementById("ask") || {}).innerText, seq: window.__bm && window.__bm.seq })))); console.log("DANA SAVE EVENTS " + JSON.stringify(await A.p.evaluate(() => { try { const g = JSON.parse(localStorage.getItem("bm_save") || "null"); return g && g.orders.events.slice(0, 16); } catch (e) { return String(e); } }))); throw new Error("the returned page never loaded the game"); });
  console.log("DANA RETURNED, SEQ " + await pa2.evaluate(() => window.__bm.seq));
  pa = pa2;
  await pa.evaluate(AUTO);
  // ---- the connection is cut in the middle of the battle: both sides come back by themselves through the same relay room, with nothing typed
  // (P31; the owner, 2026-12-11), and the battle then goes on and ends the same on both (the checks below)
  {
    const s0 = await pa.evaluate(() => window.__bm.seq);
    await pa.waitForFunction((n) => window.__bm.seq >= n + 4 || window.__bm.over, s0, { timeout: 120000 });
    for (const x of [A, B]) await x.p.evaluate(() => { window.__autoSeen = 0; __online.peer.on((m) => { if (m.t === "auto" && m.on) window.__autoSeen++; }); });
    await A.p.evaluate(() => { __online.peer.pc.close(); });
    const t0 = Date.now();
    for (const x of [A, B]) {
      await x.p.waitForFunction(() => __online.peer.state === "open" && __online.peer.room && __online.peer.room.gen >= 1, null, { timeout: 120000, polling: 500 })
        .catch(async () => { console.log(x.name + " NOT RECONNECTED " + JSON.stringify(await x.p.evaluate(() => ({ st: __online.peer.state, room: __online.peer.room && { gen: __online.peer.room.gen, role: __online.peer.room.role }, auto: __online.peer.autoActive, log: __online.peer.log.slice(-12) })))); throw new Error("no automatic reconnect"); });
    }
    const seen = [await A.p.evaluate(() => window.__autoSeen), await B.p.evaluate(() => window.__autoSeen)];
    if (!seen[0] || !seen[1]) fail("a side never started an automatic reconnect: " + seen);
    console.log("AUTO RECONNECT OK in " + Math.round((Date.now() - t0) / 1000) + " s");
    await pa.evaluate(() => { __bm.__afterCut = __bm.seq; });
  }
  // ---- REJOIN (the owner, 2026-12-12: "Real trick is to have both players disconnect at the same time and still reconnect 30 minutes later"): BOTH players
  // close the whole page (lobby and game, not just the game) in the middle of the battle. The guest opens BattleROM again first, the host some seconds
  // later: each page goes back into the lobby and the game by itself, reconnects through the SAME room with nothing typed, and the battle goes on and
  // ends the same on both. (A reload stands in for closing and reopening: the browser's storage stays, the page's memory does not. The long wait is
  // the relay's part: tests/check_relay_reconnect.mjs keeps a room through half an hour and a day.)
  {
    const cut = await pa.evaluate(() => __bm.__afterCut);
    await pa.waitForFunction((n) => window.__bm.seq >= n + 4 || window.__bm.over, cut, { timeout: 120000 });
    if (!(await pa.evaluate(() => window.__bm.over))) {
      const genBefore = await A.p.evaluate(() => __online.peer.room.gen);
      const codeBefore = await A.p.evaluate(() => __online.peer.room.code);
      for (const x of [A, B]) x.p.on("dialog", (d) => d.accept().catch(() => {}));     // "leave this page?" (the game page asks): yes
      await B.p.reload();
      await sleep(8000);
      await A.p.reload();
      const t0 = Date.now();
      for (const x of [A, B]) {
        await x.p.waitForFunction((g) => window.__online && __online.on && __online.peer && __online.peer.state === "open" && __online.peer.room && __online.peer.room.gen > g, genBefore, { timeout: 180000, polling: 500 })
          .catch(async () => { console.log(x.name + " NOT REJOINED " + JSON.stringify(await x.p.evaluate(() => ({ on: window.__online && __online.on, st: __online.peer && __online.peer.state, room: __online.peer && __online.peer.room, rec: localStorage.getItem("battlerom.online.game") && "kept", log: __online.peer ? __online.peer.log.slice(-12) : [], err: document.getElementById("run-error").textContent })))); throw new Error("no rejoin after both pages closed"); });
      }
      for (const x of [A, B]) if ((await x.p.evaluate(() => __online.peer.room.code)) !== codeBefore) fail(x.name + " rejoined through another room");
      pa = await gameFrame(A); pb = await gameFrame(B);
      for (const p of [pa, pb]) await p.waitForFunction(() => window.__bm && window.__bm.units && window.__bm.units.length && typeof window.__bm.seq === "number", null, { timeout: 90000 })
        .catch(async () => { console.log("REJOIN GAME STUCK " + JSON.stringify(await p.evaluate(() => ({ phase: window.__bm && window.__bm.phaseText, ask: (document.getElementById("ask") || {}).innerText })))); throw new Error("a rejoined page never loaded the game"); });
      for (const p of [pa, pb]) await p.evaluate(AUTO);
      console.log("REJOIN OK in " + Math.round((Date.now() - t0) / 1000) + " s, at question " + await pa.evaluate(() => window.__bm.seq));
    }
  }
  const dump = async () => { for (const [p, n] of [[pa, "Dana"], [pb, "Sam"]]) console.log(n + " STUCK " + JSON.stringify(await p.evaluate(() => ({ seq: __bm.seq, req: __bm.req && __bm.req.kind, phase: __bm.phaseText, log: __bm.log.length, last: __bm.log.slice(-2), asked: window.__asked.length, state: window.opener && window.opener.__online.peer.state, q: window.opener.__online.peer.gameQ.length, got: window.opener.__online.peer.gotGame, sent: window.opener.__online.peer.outbox.length })))); };
  await Promise.all([pa, pb].map((p) => p.waitForFunction(() => window.__bm.over, null, { timeout: 420000, polling: 500 }))).catch(async (e) => { await dump(); throw e; });
  const ends = [];
  for (const p of [pa, pb]) ends.push(await p.evaluate(() => ({ log: __bm.log, units: JSON.stringify(__bm.units), asked: window.__asked })));
  console.log("LOG LINES " + ends[0].log.length + " / " + ends[1].log.length + "; asked here " + ends[0].asked.length + " / " + ends[1].asked.length);
  if (!ends[0].log.length) fail("no log");
  if (JSON.stringify(ends[0].log) !== JSON.stringify(ends[1].log)) fail("the two battle logs differ");
  if (ends[0].units !== ends[1].units) fail("the final units differ");
  // each page was asked about its OWN team only (the other team's questions came over the connection)
  if (!ends[0].asked.length || !ends[1].asked.length) fail("one player was never asked anything");
  if (ends[0].asked.some((x) => !x.endsWith(":Dana"))) fail("Dana's page was asked about another team: " + ends[0].asked.filter((x) => !x.endsWith(":Dana")).slice(0, 3));
  if (ends[1].asked.some((x) => !x.endsWith(":Sam"))) fail("Sam's page was asked about another team: " + ends[1].asked.filter((x) => !x.endsWith(":Sam")).slice(0, 3));
  for (const x of [A, B]) {
    await x.p.waitForFunction(() => !window.__online.started, null, { timeout: 20000 }).catch(() => fail(x.name + ": the lobby still says in a game"));
  }
  // the watcher's page (opened again from the host's new stream after the host's reload) ends with the same result
  {
    pw = await gameFrame(W);
    await pw.waitForFunction(() => window.__bm && window.__bm.over, null, { timeout: 180000, polling: 500 })
      .catch(async () => { console.log("WREN STUCK " + JSON.stringify(await W.p.evaluate(() => ({ st: __online.peer.state, room: __online.peer.room && __online.peer.room.gen, got: __online.peer.gotGame, q: __online.peer.gameQ.length, feed: __online.feedId, log: __online.peer.log.slice(-10) })))); throw new Error("the watcher's page never saw the end"); });
    const we = await pw.evaluate(() => ({ winner: __bm.end && __bm.end.winner, units: JSON.stringify(__bm.units), board: !!__bm.board, watch: PB.watch, got: PB.got }));
    const he = await pa.evaluate(() => ({ winner: __bm.end && __bm.end.winner, units: JSON.stringify(__bm.units) }));
    console.log("WATCHER SAW " + we.got + " steps, winner " + we.winner);
    if (!we.board || !we.watch || !we.got) fail("the watcher's page did not show the battle: " + JSON.stringify({ board: we.board, watch: we.watch, got: we.got }));
    if (we.winner !== he.winner || we.units !== he.units) fail("the watcher's end differs from the host's");
    if (await W.p.evaluate(() => localStorage.getItem("bm_save"))) fail("the watcher's page wrote a saved game");
    await W.p.evaluate(() => window.closeGameFrame());
    await W.p.click("#online-btn"); await W.p.click("#online-leave");
    await W.ctx.close();
    console.log("WATCHER OK");
  }
  for (const p of [pa, pb]) { const d = await p.evaluate(() => window.__desync || null); if (d) fail("the pages reported being out of step: " + JSON.stringify(d)); }
  // ---- STARTING FROM A SAVED GAME (P32; the owner, 2026-12-11): a one-person game against a bot is played a little way and saved; the host loads the file
  // into the lobby, the guest takes the bot's team over from the saved point, and the battle then ends the same on both machines
  {
    const Z = await lab("Zed", false);
    const setup = await Z.p.evaluate(() => {
      lab.teams[0].units = []; lab.teams[1].units = [];
      addUnits(lab.teams[0], ["Atlas AS7-K.mtf", "Griffin GRF-1N.mtf"]); addUnits(lab.teams[1], ["Awesome AWS-8Q.mtf", "Hunchback HBK-4G.mtf"]);
      lab.teams[0].name = "Rook"; lab.teams[0].bot = "human"; lab.teams[1].name = "Pawn"; lab.teams[1].bot = "gladiator";
      const s = setup(); s.seed = 4711; s.battles = 1; return s;
    });
    await Z.p.evaluate((st) => localStorage.setItem("bm_play_setup", JSON.stringify(st)), setup);
    await Z.p.goto(base + "/play.html");
    await Z.p.waitForFunction(() => window.__bm && window.__bm.req, null, { timeout: 90000 });
    await Z.p.evaluate(AUTO.replace(/if \(r\.unit != null\) \{ query.*\n/, ""));       // one person alone: no look-ups racing the answer (online they go through one line)
    await Z.p.waitForFunction(() => window.__bm.seq >= 14 || window.__bm.over, null, { timeout: 120000 });
    // the page's own look-ups (reach, preview) are left out of the list: a look-up the page fires the instant an answer goes can be written down before the
    // question it belongs to (the page learns of a question a moment after the engine posts it), and a list in that order is not played back. Nothing here needs them.
    const file = await Z.p.evaluate(() => { const f = saveFile(true); if (f) f.orders.events = f.orders.events.filter((e) => !e.query); return f && JSON.stringify(f); });
    if (!file) throw new Error("the one-person game gave no save");
    const path = require("path").join(require("os").tmpdir(), "p32_" + process.pid + ".json");
    require("fs").writeFileSync(path, file);
    await Z.ctx.close();
    console.log("SAVE MADE, " + file.length + " bytes");
    for (const x of [A, B]) await x.p.evaluate(() => window.closeGameFrame());          // the finished game is still shown over the lobby
    await A.p.click("#online-btn");
    await A.p.waitForSelector("#saved-ui:not([hidden])", { timeout: 10000 }).catch(() => fail("the host sees no 'start from a saved game' choice"));
    await A.p.setInputFiles("#saved-file", path);
    await B.p.waitForFunction(() => window.__online.save && lab.teams.map((t) => t.name).join() === "Rook,Pawn", null, { timeout: 30000 })
      .catch(async () => { console.log("SAVE NOT RECEIVED " + JSON.stringify(await B.p.evaluate(() => ({ save: !!__online.save, names: lab.teams.map((t) => t.name), err: document.getElementById("run-error").textContent })))); throw new Error("the saved game did not reach the guest"); });
    const seats = await Promise.all([A, B].map((x) => x.p.evaluate(() => ({ seat: __online.seat, st: document.getElementById("online-status").textContent, inert: [0, 1].map((i) => document.getElementById("wt-" + i).closest(".win.team").inert) }))));
    console.log("SAVED SEATS " + JSON.stringify(seats));
    if (!/you play Rook/.test(seats[0].st) || !/you play Pawn/.test(seats[1].st)) fail("the seats are not Rook for the host and Pawn for the guest: " + seats.map((x) => x.st));
    if (!seats.every((x) => x.inert.every(Boolean))) fail("a saved game's teams are not locked: " + JSON.stringify(seats.map((x) => x.inert)));
    await A.p.keyboard.press("Escape");
    // Ready on both sides, then the game
    await A.p.click("#ready-btn"); await B.p.click("#ready-btn");
    const fa = await gameFrame(A), fb = await gameFrame(B);
    for (const p of [fa, fb]) await p.waitForFunction(() => window.__bm && window.__bm.setup && window.__bm.units && window.__bm.units.length, null, { timeout: 90000 })
      .catch(async () => { console.log("SAVED START STUCK " + JSON.stringify(await p.evaluate(() => ({ phase: __bm.phaseText, ask: (document.getElementById("ask") || {}).innerText })))); throw new Error("a page never started the saved game"); });
    console.log("SAVED GAME STARTED, host question " + await fa.evaluate(() => window.__bm.seq));
    for (const p of [fa, fb]) await p.evaluate(AUTO);
    await Promise.all([fa, fb].map((p) => p.waitForFunction(() => window.__bm.over, null, { timeout: 420000, polling: 500 }))).catch(async (e) => {
      for (const [p, n] of [[fa, "Dana"], [fb, "Sam"]]) console.log(n + " SAVED STUCK " + JSON.stringify(await p.evaluate(() => ({ seq: __bm.seq, req: __bm.req && __bm.req.kind, phase: __bm.phaseText, asked: window.__asked.length, desync: window.__desync || null }))));
      throw e; });
    const ee = [];
    for (const p of [fa, fb]) ee.push(await p.evaluate(() => ({ log: __bm.log, units: JSON.stringify(__bm.units), asked: window.__asked, desync: window.__desync || null })));
    console.log("SAVED GAME ENDED: asked " + ee[0].asked.length + " / " + ee[1].asked.length);
    if (JSON.stringify(ee[0].log) !== JSON.stringify(ee[1].log) || ee[0].units !== ee[1].units) fail("the two battles of the saved start differ");
    if (!ee[0].asked.length || !ee[1].asked.length) fail("a player of the saved start was never asked anything: " + ee.map((x) => x.asked.length));
    if (ee[0].asked.some((x) => !x.endsWith(":Rook"))) fail("the host was asked about the wrong team: " + ee[0].asked.filter((x) => !x.endsWith(":Rook")).slice(0, 3));
    if (ee[1].asked.some((x) => !x.endsWith(":Pawn"))) fail("the guest was asked about the wrong team: " + ee[1].asked.filter((x) => !x.endsWith(":Pawn")).slice(0, 3));
    if (ee.some((x) => x.desync)) fail("the saved start went out of step: " + JSON.stringify(ee.map((x) => x.desync)));
    for (const x of [A, B]) await x.p.waitForFunction(() => !window.__online.started && !window.__online.save, null, { timeout: 20000 }).catch(() => fail(x.name + ": the lobby still holds the saved game"));
    console.log("SAVED START OK");
    try { require("fs").unlinkSync(path); } catch (e) { /* gone */ }
    await A.p.evaluate(() => window.closeGameFrame()); await B.p.evaluate(() => window.closeGameFrame());
  }
  // Leave puts the lobby bar away (it used to stay up with a Lobby button that no longer closed it)
  await B.p.evaluate(() => window.closeGameFrame());          // the finished game is still shown over the lobby
  await B.p.click("#online-btn");
  if (!(await B.p.evaluate(() => document.getElementById("online-box").classList.contains("open")))) fail("the Lobby button did not open the lobby bar");
  await B.p.click("#online-leave");
  if (await B.p.evaluate(() => document.getElementById("online-box").classList.contains("open"))) fail("the lobby bar stayed up after Leave");
  console.log("LEAVE CLOSES THE BAR OK");
  // THE OTHER SIDE IS TOLD (the owner, 2026-12-19: Team 2 left on purpose, Team 1 stayed locked in a dead game): B's Leave sent "bye" over the link, so A's
  // online side ends by itself and A's lobby is a normal offline setup, with a line saying who left
  await A.p.waitForFunction(() => !window.__online.on, null, { timeout: 15000 }).catch(() => fail("the host's online side did not end when the guest left"));
  const afterLeave = await A.p.evaluate(() => ({ btn: document.getElementById("online-btn").querySelector(".l").textContent, err: document.getElementById("run-error").textContent, peer: !!window.__online.peer }));
  if (afterLeave.btn !== "Host / Join" || !/left the game/.test(afterLeave.err) || afterLeave.peer) fail("the host was not put back to a normal offline setup: " + JSON.stringify(afterLeave));
  console.log("LEAVE TELLS THE OTHER SIDE OK");
  if (errs.length) fail("page errors:\n" + errs.join("\n"));
  await b.close();
  console.log(process.exitCode ? "FAILED" : "ONLINE OK");
})().catch((e) => { console.log("CRASH " + (e && e.stack || e)); process.exit(1); });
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
    js = os.path.join(d, "online.js"); open(js, "w").write(NODE)
    node_path = subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()
    if not os.path.isdir(os.path.join(node_path, "playwright")):
        print("SKIPPED: no global Playwright for node"); return 77
    env = {**os.environ, "NODE_PATH": node_path}
    relay_js = os.path.join(REPO_ROOT, "online_relay", "dev_server.js")
    relay_proc = subprocess.Popen(["node", relay_js, "0"], stdout=subprocess.PIPE, text=True, env=env)
    relay_port = relay_proc.stdout.readline().strip().split()[-1]
    try:
        r = subprocess.run(["node", js, base, f"http://127.0.0.1:{relay_port}"], capture_output=True, text=True, env=env, timeout=1500)
    finally:
        relay_proc.terminate()
    sys.stdout.write(r.stdout); sys.stderr.write(r.stderr[-2000:])
    if "Cannot find module 'playwright'" in r.stderr:
        print("SKIPPED: no Playwright for node"); return 77
    ok = r.returncode == 0 and "ONLINE OK" in r.stdout
    print("PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
