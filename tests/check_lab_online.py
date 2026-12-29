"""
tests/check_lab_online.py - TWO COPIES OF THE DESKTOP PROGRAM PLAY EACH OTHER (2026-12-29).

    python tests/check_lab_online.py

Each program has its own data folder. The host's holds a map and a unit the joiner does not have, and a unit both have under one name with different contents.
  1. SHARING: the joiner gets the host's map and units for the game, both play the same battle, nothing is written into the joiner's folder, and nothing of it is in
     the joiner's lists after leaving.
  2. Messages that do not keep to the rules change nothing: a file that is asked for, a start nobody agreed to, a map or unit that is not one.
  3. The dice are the two players' together.
Needs node + Playwright (global). Exit code 0 = passed; 77 = skipped.
"""
import os
import shutil
import socket
import subprocess
import sys
import tempfile

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO_ROOT, "engine")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")

NODE = r"""
const { chromium } = require('playwright'); 
const [hostUrl, joinUrl] = process.argv.slice(2), errs = [];
const fail = (m) => { console.log("FAIL " + m); process.exitCode = 1; }, ok = (c, m) => { console.log((c ? "  ok    " : "  FAIL  ") + m); if (!c) process.exitCode = 1; };
(async () => {
  const b = await chromium.launch({ args: ["--disable-features=WebRtcHideLocalIpsWithMdns"] });
  const open = async (url, name) => {
    const p = await (await b.newContext({ viewport: { width: 1280, height: 900 } })).newPage();
    p.on("pageerror", (e) => errs.push(name + ": " + e)); p.on("dialog", (d) => d.accept().catch(() => {}));
    await p.goto(url + "/index.html?relay=off");
    await p.waitForFunction(() => window.__online && typeof lab !== "undefined" && lab.units.length && lab.teams.length, null, { timeout: 60000 });
    await p.evaluate((n) => { const e = document.getElementById("user-name"); e.value = n; e.dispatchEvent(new Event("change")); }, name);
    return p;
  };
  const btn = (p, t) => p.getByRole("button", { name: t, exact: true }).click();
  const code = (p) => p.waitForFunction(() => { const t = [...document.querySelectorAll("textarea")].find((x) => x.readOnly && x.value.startsWith("BR")); return t && t.value; }, null, { timeout: 30000 }).then((h) => h.jsonValue());
  const join = async (H, J) => {
    await H.click("#online-btn"); await btn(H, "Host a game"); const c = await code(H);
    await J.click("#online-btn"); await btn(J, "Join a game"); await J.locator("textarea:not([readonly])").first().fill(c); await btn(J, "Join");
    const r = await code(J); await H.locator("textarea:not([readonly])").first().fill(r); await btn(H, "Connect");
    for (const p of [H, J]) await p.waitForFunction(() => __online.on, null, { timeout: 30000 });
  };
  const frame = async (p) => { await p.waitForSelector("#game-frame", { state: "attached", timeout: 60000 }); return (await p.$("#game-frame")).contentFrame(); };
  const H = await open(hostUrl, "Hana"), J = await open(joinUrl, "Juno");

  // ---- 1. sharing
  const lists = () => J.evaluate(() => JSON.stringify([lab.units.length, lab.boards.length, lab.boardById.size, lab.byId.size]));
  const before = await lists();
  ok(await J.evaluate(() => !lab.boardById.has("Hana_Pass.board") && !lab.byId.has("Hana Special.mtf") && lab.byId.has("Shared Name.mtf")), "the joiner lacks the host's map and unit, and has its own Shared Name");
  await join(H, J);
  await H.evaluate(() => { Object.assign(lab.map, { mode: "stitch", cols: 2, rows: 1, cells: ["Hana_Pass.board", "16x17_Grassland_1.board"] }); lab.teams[0].units = []; addUnits(lab.teams[0], ["Hana Special.mtf", "Shared Name.mtf"]); save(); drawTeams(); });
  await J.evaluate(() => { lab.teams[1].units = []; addUnits(lab.teams[1], ["Awesome AWS-8Q.mtf"]); save(); drawTeams(); });
  await H.waitForFunction(() => lab.teams[1].units.length === 1 && lab.teams[1].units[0].id === "Awesome AWS-8Q.mtf", null, { timeout: 30000 });
  await J.waitForFunction(() => lab.teams[0].units.length === 2 && lab.teams[0].units.every((u) => u.mtf) && lab.lent.has("Hana_Pass.board") && mapCheck().ok, null, { timeout: 30000 }).catch(async () => fail("not shared: " + JSON.stringify(await J.evaluate(() => [lab.teams[0].units.map((u) => [u.id, !!u.mtf]), [...lab.lent.keys()], [...__online.got.keys()], document.getElementById("run-error").textContent]))));
  const names = await J.evaluate(() => lab.teams[0].units.map((u) => u.name).join());
  ok(/Special/.test(names) && /HostsOwn/.test(names), "the joiner sees the host's own files: " + names);
  ok(await J.evaluate(() => !lab.lent.has("16x17_Grassland_1.board")), "a map both have is not lent");
  ok(await H.evaluate(() => lab.teams[1].units.every((u) => !u.mtf)), "a unit both have is not carried as text");
  await H.click("#ready-btn"); await J.click("#ready-btn");
  const f = [await frame(H), await frame(J)];
  for (const p of f) await p.waitForFunction(() => window.__bm && __bm.units && __bm.units.length === 3 && __bm.board, null, { timeout: 60000 }).catch(async () => fail("not started: " + await p.evaluate(() => __bm.phaseText + " " + document.getElementById("ask").innerText)));
  for (const p of f) await p.evaluate(() => { setInterval(() => { const r = __bm.req; if (!r || __bm.over || window.__n === __bm.seq) return; window.__n = __bm.seq; const k = r.kind;
    send(k === "deploy" ? { hex: r.hexes[0], facing: "N" } : k === "move_order" || k === "fire_order" ? { unit: r.candidates[0] } : k === "movement" ? (r.options.length ? { hex: r.options[0].hex, facing: r.options[0].facing, mode: r.options[0].mode } : { stay: true }) : k === "target" ? { target: null }
      : k === "declaration" ? { weapons: [] } : k === "stand_up" ? { stand: true } : k === "boost" || k === "jump_boost" ? { use: false } : k === "spot" || k === "tag" ? { target: null } : k === "end_phase" ? {} : { kind: null }); }, 40); });
  for (const p of f) await p.waitForFunction(() => __bm.seq >= 12 || __bm.over, null, { timeout: 90000 }).catch(async () => fail("stuck: " + await p.evaluate(() => __bm.phaseText)));
  const n = Math.min(...await Promise.all(f.map((p) => p.evaluate(() => __bm.log.length)))), got = await Promise.all(f.map((p) => p.evaluate((k) => [JSON.stringify(__bm.log.slice(0, k)), !!window.__desync, __bm.board.width || __bm.board.w], n)));
  ok(n > 0 && got[0][0] === got[1][0] && !got[0][1] && !got[1][1], `both play the same battle on the lent map (${n} log lines)`);
  await J.evaluate(() => __online.leaveGame());
  await H.waitForFunction(() => !__online.on, null, { timeout: 20000 });
  ok(await lists() === before && await J.evaluate(() => lab.lent.size === 0 && !lab.boardById.has("Hana_Pass.board")), "nothing of the host's is in the joiner's lists after the game");

  // ---- 2. a page that does not keep to the rules: everything below is sent as it is, past the page's own checks
  await join(H, J);
  await H.evaluate(() => { lab.teams[0].units = []; addUnits(lab.teams[0], ["Atlas AS7-K.mtf"]); Object.assign(lab.map, { mode: "stitch", cols: 1, rows: 1, cells: ["16x17_Grassland_1.board"] }); save(); drawTeams(); });
  await J.evaluate(() => { lab.teams[1].units = []; addUnits(lab.teams[1], ["Awesome AWS-8Q.mtf"]); save(); drawTeams(); });
  await H.waitForFunction(() => lab.teams[1].units.length === 1, null, { timeout: 20000 }); await J.waitForFunction(() => lab.teams[0].units.length === 1, null, { timeout: 20000 });
  await J.evaluate(() => { window.__out = []; const s0 = __online.peer._raw; __online.peer._raw = function (m) { window.__out.push(JSON.stringify(m)); return s0.call(this, m); }; });
  await H.evaluate(() => { const s = setup(); for (const m of [{ t: "need", ids: ["Awesome AWS-8Q.mtf"] }, { t: "start", setup: s, seed: 5 }]) __online.peer.send(m); });
  await J.waitForTimeout(1500);
  ok(await J.evaluate(() => !__online.started && !window.__out.some((t) => /"file"|"units"/.test(t))), "a file that is asked for is not sent, and a game this player is not ready for does not start");
  // a map and units that are not what they say
  await H.evaluate(() => { const p = __online.peer, s = setup(); p.send({ t: "file", kind: "map", id: "big.board", text: "size 9999 9999\nend" }); p.send({ t: "file", kind: "unit", id: "bad.mtf", text: "not a unit <img src=x class=evil>" });
    p.send({ t: "setup", setup: { ...s, board: "big.board", teams: [{ ...s.teams[0], units: [{ unit: "bad.mtf" }] }, s.teams[1]] } }); });
  await J.waitForFunction(() => __online.waiting.size === 2, null, { timeout: 15000 }).catch(() => {});
  await J.click("#ready-btn"); await J.waitForTimeout(500);
  ok(await J.evaluate(() => __online.waiting.size === 2 && !__online.meReady && !document.querySelector(".evil")), "a map and a unit that cannot be read are refused, by name, and Ready waits: " + await J.evaluate(() => document.getElementById("run-error").textContent));

  // ---- 3. a seed that is not the one the two players' numbers give
  await H.evaluate(() => { __online.lastSent = null; save(); }); await J.waitForFunction(() => __online.waiting.size === 0 && lab.teams[0].units.length === 1 && lab.map.cells[0] === "16x17_Grassland_1.board", null, { timeout: 15000 });
  await H.evaluate(() => { const s0 = __online.peer.send; __online.peer.send = function (m) { return s0.call(this, m.t === "start" ? { ...m, seed: 5 } : m); }; });
  await H.click("#ready-btn"); await J.click("#ready-btn"); await J.waitForTimeout(2500);
  ok(await J.evaluate(() => !__online.started && /dice seed/.test(document.getElementById("run-error").textContent)), "a seed the host picked itself is refused");

  if (errs.length) fail("page errors:\n" + errs.join("\n"));
  await b.close(); console.log(process.exitCode ? "FAILED" : "LAB ONLINE OK");
})().catch((e) => { console.log("CRASH " + (e && e.stack || e)); process.exit(1); });
"""


def folder(at, files):
    """A copy of the program's folder: its own loose files, the packs shared."""
    os.makedirs(os.path.join(at, "engine", "defaults"))
    for n in os.listdir(os.path.join(ENGINE, "defaults")):
        shutil.copy(os.path.join(ENGINE, "defaults", n), os.path.join(at, "engine", "defaults", n))
    os.symlink(os.path.join(ENGINE, "lab"), os.path.join(at, "engine", "lab"))
    data, src = os.path.join(at, "data"), os.path.join(REPO_ROOT, "data")
    os.makedirs(data)
    for n in os.listdir(src):
        if n.endswith((".mtf", ".board")):
            shutil.copy(os.path.join(src, n), os.path.join(data, n))
    for n, text in files.items():
        with open(os.path.join(data, n), "w") as f:
            f.write(text)
    return at


def start(root):
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]
    p = subprocess.Popen([LAB, "--no-browser", "--port", str(port)], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=dict(os.environ, BTSIM_ROOT=root))
    if "running" not in p.stdout.readline():
        raise SystemExit("combatlab did not start")
    return p, f"http://127.0.0.1:{port}"


def main():
    if not shutil.which("node"):
        print("SKIPPED: no node"); return 77
    node_path = subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()
    if not os.path.isdir(os.path.join(node_path, "playwright")):
        print("SKIPPED: no global Playwright for node"); return 77
    subprocess.run(["cargo", "build", "--release", "-q", "-p", "combatlab"], cwd=ENGINE, check=True, capture_output=True)
    read = lambda n: open(os.path.join(REPO_ROOT, "data", n)).read()
    atlas, board = read("Atlas AS7-K.mtf"), read("16x17_Grassland_1.board")
    with tempfile.TemporaryDirectory() as tmp:
        host = folder(os.path.join(tmp, "host"), {"Hana_Pass.board": board.replace('hex 0505 0', 'hex 0505 2'), "Hana Special.mtf": atlas.replace("chassis:Atlas", "chassis:Special"),
                                                  "Shared Name.mtf": atlas.replace("chassis:Atlas", "chassis:HostsOwn")})
        joiner = folder(os.path.join(tmp, "joiner"), {"Shared Name.mtf": atlas.replace("chassis:Atlas", "chassis:JoinersOwn")})
        was = sorted(os.listdir(os.path.join(joiner, "data")))
        procs = []
        try:
            p1, u1 = start(host); procs.append(p1)
            p2, u2 = start(joiner); procs.append(p2)
            js = os.path.join(tmp, "pair.js")
            with open(js, "w") as f:
                f.write(NODE)
            r = subprocess.run(["node", js, u1, u2], capture_output=True, text=True, env={**os.environ, "NODE_PATH": node_path}, timeout=600)
        finally:
            for p in procs:
                p.terminate()
        sys.stdout.write(r.stdout); sys.stderr.write(r.stderr[-2000:])
        same = sorted(os.listdir(os.path.join(joiner, "data"))) == was
        print(("  ok    " if same else "  FAIL  ") + "nothing was written into the joiner's data folder")
    ok = r.returncode == 0 and "LAB ONLINE OK" in r.stdout and same
    print("PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
