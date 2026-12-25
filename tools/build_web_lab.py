#!/usr/bin/env python3
"""Builds COMBAT LAB IN THE BROWSER: a folder of static files (`web_lab/`) any web host can serve, where the visitor's
own computer plays the battles (engine/wasm; INTEGRATION__COMBAT_LAB_WEB.md).

    python tools/build_web_lab.py [--out web_lab] [--skip-wasm]

What it does:
  1. builds the engine as WebAssembly (cargo, target wasm32-unknown-unknown) unless --skip-wasm;
  2. asks the desktop Lab (engine/target/release/combatlab, started on a spare port) for its unit and board lists, so the
     web lists are the very ones the desktop shows;
  3. keeps only boards that are 16x17 (the standard map sheet; the owner, 2026-11-14: "prune out all the maps that aren't
     standard 16x17") and only units the engine can play and whose equipment it models (units with unmodeled equipment are left out; the owner, 2026-11-15);
  4. strips the fluff from unit files (history, overview, capabilities, deployment, manufacturers: lines the engine
     never reads; tests/check_web_lab.py plays the same battles with and without to prove it);
     Every unit that is not a plain 'Mech (the entries with a `kind`) goes into files of its own, units.pack.gz and catalog_units.json, which the page
     fetches only when the VEHICLES setting is on: the first download stays as it is;
  5. writes data.pack.gz (every unit and board in one gzip block: per file name length, name, content length, content,
     4 + 4 bytes little-endian, as the desktop's unit pack), catalog.json (the lists), the pages and the module.
"""
import argparse, gzip, json, os, re, shutil, struct, subprocess, sys, time, urllib.request, zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# lines of a unit file that are only fluff: no engine code reads them (checked by tests/check_web_lab.py)
FLUFF = ("history", "overview", "capabilities", "deployment", "manufacturer", "primaryfactory", "systemmanufacturer", "systemmode", "notes", "imagefile", "fluffimage")
FLUFF_RE = re.compile(r"^(" + "|".join(FLUFF) + r"):", re.I)


def strip_fluff(text):
    return "".join(l for l in text.splitlines(True) if not FLUFF_RE.match(l))


def ask(port, name, body=None):
    req = urllib.request.Request(f"http://127.0.0.1:{port}/api/{name}", data=json.dumps(body or {}).encode(), method="POST")
    return json.loads(urllib.request.urlopen(req, timeout=600).read())


# terrain the engine reads but cannot play yet, and every terrain name it reads (engine/core/src/terrain_rules.rs
# UNSUPPORTED_FEATURES, board_parser.rs KNOWN_FEATURE_NAMES: keep these in step with them)
UNSUPPORTED_TERRAIN = {"bridge", "bridge_cf", "bridge_elev", "fuel_tank", "fuel_tank_cf", "fuel_tank_elev", "fuel_tank_magn", "elevator"}
KNOWN_TERRAIN = {"woods", "jungle", "rough", "rubble", "sand", "mud", "swamp", "water", "road", "pavement", "building",
                 "bldg_elev", "bldg_cf", "bldg_class", "bldg_armor", "bldg_basement_type", "bridge", "bridge_cf", "bridge_elev",
                 "fuel_tank", "fuel_tank_cf", "fuel_tank_elev", "fuel_tank_magn", "magma", "hazardous_liquid", "fortified",
                 "impassable", "elevator", "planted_fields", "arms", "legs", "ground_fluff", "foliage_elev", "fluff",
                 "bldg_fluff", "road_fluff"}
EXTRA_BOARDS = {"BigBlank.board"}          # kept whatever its size (the owner, 2026-11-17: "Add the 50x50 blank map")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=os.path.join(ROOT, "web_lab"))
    ap.add_argument("--skip-wasm", action="store_true")
    ap.add_argument("--b64", action="store_true", help="also write data.pack.b64.txt (for a host that will not serve .gz files; engine.js falls back to it)")
    ap.add_argument("--port", type=int, default=0, help="the desktop Lab's port while the lists are read (default 8797)")
    a = ap.parse_args()
    engine = os.path.join(ROOT, "engine")
    wasm = os.path.join(engine, "target", "wasm32-unknown-unknown", "release", "combatlab_wasm.wasm")
    # the build's name goes into every saved run file (runs.rs `export`), so a bug report says which code played it
    try:
        stamp = subprocess.check_output(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, text=True).strip()
    except Exception:
        stamp = "unknown"
    env = {**os.environ, "COMBATLAB_BUILD": stamp}
    if not a.skip_wasm:
        subprocess.check_call(["cargo", "build", "--release", "--target", "wasm32-unknown-unknown", "-p", "combatlab_wasm"], cwd=engine, env=env)
    # the desktop Lab is built EVERY time, --skip-wasm too: it writes the unit list (catalog.json), so a stale one ships an old list (the owner,
    # 2026-12-09: the unit picker showed everything under Unit and nothing under Model; an old list has no chassis / model fields). cargo skips it when
    # nothing changed.
    subprocess.check_call(["cargo", "build", "--release", "-p", "combatlab"], cwd=engine, env=env)
    lab = os.path.join(engine, "target", "release", "combatlab")
    # THE SERVER MUST BE OURS (2026-12-09): the published site of 2026-12-07 carried a unit list with no chassis / model although its own code
    # (dbb95b8) writes them. The lists were read from a fixed port (8797); a Lab left running there from earlier answered, while the new one,
    # finding the port taken, crashed without a word. Now the lists are read from the address the new server itself prints.
    import re as _re
    server = subprocess.Popen([lab, "--no-browser", "--port", str(a.port or 8797)], env={**os.environ, "BTSIM_ROOT": ROOT},
                              stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    for _ in range(20):
        line = server.stdout.readline()
        m = _re.search(r"http://127\.0\.0\.1:(\d+)/", line or "")
        if m or not line:
            break
    if not m:
        server.terminate(); sys.exit("the desktop Lab just built did not say where it runs")
    a.port = int(m.group(1))
    try:
        for _ in range(120):
            try:
                info = ask(a.port, "info")
                break
            except Exception:
                time.sleep(0.5)
        else:
            sys.exit("the desktop Lab did not start")
        units = ask(a.port, "list_units", {"others": True})["units"]
        # the unit picker shows the chassis and the model in their own columns: a list without them is a stale or broken build
        split = sum(1 for u in units if u.get("chassis"))
        if split < 0.95 * len(units):
            sys.exit(f"the unit list has chassis / model for only {split} of {len(units)} units: the desktop Lab is out of date")
        boards = ask(a.port, "list_boards")["boards"]
    finally:
        server.terminate()
    # the files
    data = os.path.join(ROOT, "data")
    meks = zipfile.ZipFile(os.path.join(data, "meks.zip"))
    others = zipfile.ZipFile(os.path.join(data, "units.zip"))
    maps = zipfile.ZipFile(os.path.join(data, "maps.zip"))

    def unit_text(i):
        if i.startswith("meks/"):
            return meks.read(i).decode("utf-8", "replace")
        if i.startswith("units/"):
            return others.read(i).decode("utf-8", "replace")
        return open(os.path.join(data, i), encoding="utf-8", errors="replace").read()

    def board_text(i):
        if i.startswith("maps/"):
            return maps.read(i[len("maps/"):]).decode("utf-8", "replace")
        return open(os.path.join(data, i), encoding="utf-8", errors="replace").read()

    # the website carries only units whose equipment the engine models (the owner, 2026-11-15: "any units with unmodeled equipment should
    # be removed from the website version"; the desktop Lab keeps them all). The engine says so itself, in the `warnings` it
    # gives each unit (engine/lab/src/describe.rs): an equipment item it does not know, an armor or structure type it does not
    # model (industrial, commercial, primitive...), or equipment whose special rules are only partly modelled.
    UNMODELED = ("unrecognized component", "unrecognized global armor type", "unrecognized armor type", "unrecognized structure type",
                 "equipment with special rules not yet fully modeled", "no effect in play yet")
    unmodeled = [u for u in units if u.get("ok") and any(k in w for w in u.get("warnings", []) for k in UNMODELED)]
    # NOT ON THE PUBLIC LIST (the owner, 2026-12-25: "Need to remove the asymptote from the public list."): project files the desktop Lab and the tests keep
    NOT_ON_SITE = {"Asymptote II iJ Mpulse.mtf"}
    assert NOT_ON_SITE <= {u["id"] for u in units}, "a unit named in NOT_ON_SITE is gone or renamed"
    skip = {u["id"] for u in unmodeled} | NOT_ON_SITE
    playable = [u for u in units if u.get("ok") and u["id"] not in skip]
    kept_units, kept_others = [u for u in playable if not u.get("kind")], [u for u in playable if u.get("kind")]
    print(f"left out for unmodeled equipment: {len(unmodeled)} units ({sum(1 for u in unmodeled if u.get('kind'))} of them not 'Mechs)")
    # boards: the standard 16x17 sheet (the owner, 2026-11-14), plus the 50x50 blank map (BigBlank, the owner 2026-11-17); and none
    # with terrain the engine does not play yet (the owner, 2026-11-17: "Maps that have non functional bits (Bridges, elevators)
    # should be excluded from the web version"): bridges, fuel tanks, elevators (engine/core/src/terrain_rules.rs
    # UNSUPPORTED_FEATURES), or any terrain name the board reader does not know (board_parser.rs KNOWN_FEATURE_NAMES).
    def nonfunctional(text):
        found = set()
        for line in text.splitlines():
            parts = line.split('"')
            if not line.startswith("hex ") or len(parts) < 2:
                continue
            for item in parts[1].split(";"):
                name = item.split(":", 1)[0].strip().lower()
                if name and (name in UNSUPPORTED_TERRAIN or name not in KNOWN_TERRAIN):
                    found.add(name)
        return found
    sized = [b for b in boards if (b["width"], b["height"]) == (16, 17) or b["id"] in EXTRA_BOARDS]
    dropped = {}
    kept_boards = []
    for b in sized:
        bad = nonfunctional(board_text(b["id"]))
        if bad:
            for n in bad:
                dropped[n] = dropped.get(n, 0) + 1
        else:
            kept_boards.append(b)
    print(f"boards left out for terrain the engine does not play: {len(sized) - len(kept_boards)} ({', '.join(f'{k} {v}' for k, v in sorted(dropped.items()))})")
    print(f"units {len(kept_units)} of {len(units)} (the rest the engine cannot play, or carry equipment it does not model); boards {len(kept_boards)} of {len(boards)} (16x17 and BigBlank only)")
    files, raw, stripped = [], 0, 0
    for u in kept_units:
        t = unit_text(u["id"])
        s = strip_fluff(t)
        raw += len(t); stripped += len(s)
        files.append((u["id"], s))
    other_files = [(u["id"], strip_fluff(unit_text(u["id"]))) for u in kept_others]
    for b in kept_boards:
        files.append((b["id"], board_text(b["id"])))
    print(f"unit files {raw/1e6:.1f} MB -> {stripped/1e6:.1f} MB after the fluff")
    def pack(files):
        block = bytearray()
        for name, text in files:
            n, t = name.encode(), text.encode()
            block += struct.pack("<I", len(n)) + n + struct.pack("<I", len(t)) + t
        return gzip.compress(bytes(block), 9, mtime=0)
    out = a.out
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    packed = pack(files)
    with open(os.path.join(out, "data.pack.gz"), "wb") as f:
        f.write(packed)
    packed_others = pack(other_files)
    with open(os.path.join(out, "units.pack.gz"), "wb") as f:
        f.write(packed_others)
    json.dump({"units": kept_others}, open(os.path.join(out, "catalog_units.json"), "w"), separators=(",", ":"))
    if a.b64:
        import base64
        open(os.path.join(out, "data.pack.b64.txt"), "w").write(base64.b64encode(packed).decode())
        open(os.path.join(out, "units.pack.b64.txt"), "w").write(base64.b64encode(packed_others).decode())
    # a unit's list entry without what only the desktop's own pages use is the same; keep the entry whole
    catalog = {"units": kept_units, "boards": kept_boards,
               "info": {"bots": info["bots"], "default_board": info["default_board"], "skill_table": info["skill_table"]}}
    json.dump(catalog, open(os.path.join(out, "catalog.json"), "w"), separators=(",", ":"))
    shutil.copy(os.path.join(engine, "defaults", "config.json"), os.path.join(out, "defaults.json"))
    for n in ("manifest.json", "icon-192.png", "icon-512.png", "logo.svg", "icon-maskable-192.png", "icon-maskable-512.png", "apple-touch-icon.png", "favicon-32.png", "index.html", "play.html", "app_height.js", "play.js", "play_map.js", "play_fx.js", "play_panels.js", "play_questions.js", "play_playback.js", "play_sound.js", "play_controls.js", "play_report.js", "tt_layer.js", "perf_rec.js", "boardart.js", "lab_log.js", "bug_report.js", "weapon_names.js", "mapview.js", "tabletop.js", "unit_figs.js", "unit_models.js", "warbook.html", "warbook.js", "mech_build.js", "mech_table.js", "mech_blocks.js", "unit_preview.js", "warbook_units.json", "warbook_drawn.json", "mechsprites.js", "spritemap.js", "spritemap_units.js", "three.min.js", "lab.css", "lab.js", "lab_types.js", "play_types.js", "lab_units.js", "lab_options.js", "lab_map.js", "lab_results.js", "lab_breakdown.js", "lab_mass.js", "lab_editor.js", "lab_start.js", "manual.js", "custom_units.js", "online.js", "lab_online.js", "options.json", "mekbay_units.json", "availability.json"):
        shutil.copy(os.path.join(engine, "lab", "web", n), os.path.join(out, n))
    # MegaMek's own picture of every stock 'Mech (tools/make_mechsprites_all.py), loaded one at a time by the 3D view; unchanged, with their credit file
    # the sound list and its clips (play_sound.js; tests/check_sounds.py)
    shutil.rmtree(os.path.join(out, "sounds"), ignore_errors=True); shutil.copytree(os.path.join(engine, "lab", "web", "sounds"), os.path.join(out, "sounds"))
    shutil.rmtree(os.path.join(out, "sprites"), ignore_errors=True); shutil.copytree(os.path.join(engine, "lab", "web", "sprites"), os.path.join(out, "sprites"))
    shutil.copytree(os.path.join(engine, "lab", "web", "sprites_units"), os.path.join(out, "sprites_units"))
    # the 'Mechs' 3D models, one file each, fetched when a unit first needs its own (unit_figs.js)
    shutil.rmtree(os.path.join(out, "unit_models"), ignore_errors=True); shutil.copytree(os.path.join(engine, "lab", "web", "unit_models"), os.path.join(out, "unit_models"))
    for n in ("wasmio.js", "kept_runs.js", "engine.js", "worker.js", "playworker.js", "coi.js", "coi-sw.js"):
        shutil.copy(os.path.join(engine, "wasm", "web", n), os.path.join(out, n))
    shutil.copy(wasm, os.path.join(out, "battlerom.wasm"))
    # "Last updated" in the title bar (the owner, 2026-12-07, P25; P30, 2026-12-09: down to the minute): the BUILD time in UTC (two builds the same
    # day differ), and the code's short name; the page shows it in the reader's own time zone (lab_start.js)
    import datetime
    updated = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    try:
        sha = subprocess.check_output(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, text=True).strip()
    except Exception:
        sha = "unknown"
    open(os.path.join(out, "build.json"), "w").write(json.dumps({"updated": updated, "build": sha}))
    # the Manual tab's "last updated" date of each bot (manual.js): from the code's own history, so it cannot go stale
    sys.path.insert(0, os.path.join(ROOT, "tools")); import make_manual_dates
    open(os.path.join(out, "manual_dates.json"), "w").write(json.dumps(make_manual_dates.dates(ROOT)))
    # the page loads the glue before lab.js
    html = open(os.path.join(out, "index.html"), encoding="utf-8").read()
    # coi.js first: it makes the page cross-origin isolated (a service worker adds the headers), which BattleROM's play worker
    # needs for the shared memory its battle waits in
    html = html.replace('<script src="lab.js"></script>', '<script src="coi.js"></script>\n<script src="wasmio.js"></script>\n<script src="kept_runs.js"></script>\n<script src="engine.js"></script>\n<script src="lab.js"></script>')
    open(os.path.join(out, "index.html"), "w", encoding="utf-8").write(html)
    # the play page: the same glue, then play.js (which starts the battle in a worker of its own)
    play = open(os.path.join(out, "play.html"), encoding="utf-8").read()
    play = play.replace('<script src="play.js"></script>', '<script src="coi.js"></script>\n<script src="wasmio.js"></script>\n<script src="engine.js"></script>\n<script src="play.js"></script>')
    open(os.path.join(out, "play.html"), "w", encoding="utf-8").write(play)
    stamp_build(out, sha)
    for n in sorted(os.listdir(out)):
        print(f"  {n:20} {os.path.getsize(os.path.join(out, n))/1e6:7.2f} MB")


# ONE BUILD AT A TIME IN THE BROWSER (the owner, 2026-12-16: a fix published at 7:34 AM did not show in his game at 7:52 AM). The host lets a browser
# keep each file for 10 minutes, and each file was cached on its own: a page loaded soon after a publish could run new scripts with the old engine,
# or old scripts with the new one. Every script, style sheet and engine file the pages load is asked for with the build's name after it
# ("?v=<sha>"), so a page runs one build whole. coi-sw.js keeps its plain name (a service worker's address is its identity).
STAMPED = ("battlerom.wasm", "data.pack.gz", "data.pack.b64.txt", "units.pack.gz", "units.pack.b64.txt", "catalog.json", "catalog_units.json", "defaults.json", "playworker.js", "worker.js", "wasmio.js")


def stamp_build(out, sha):
    import re
    v = "?v=" + (re.sub(r"[^0-9A-Za-z]", "", sha or "") or "x")
    for page in ("index.html", "play.html", "warbook.html"):
        p = os.path.join(out, page)
        html = open(p, encoding="utf-8").read()
        html = re.sub(r'(<script src=")([\w.-]+\.js)(")', lambda m: m.group(1) + m.group(2) + v + m.group(3), html)
        html = re.sub(r'(<link rel="stylesheet" href=")([\w.-]+\.css)(")', lambda m: m.group(1) + m.group(2) + v + m.group(3), html)
        open(p, "w", encoding="utf-8").write(html)
    for js in ("engine.js", "playworker.js", "worker.js"):
        p = os.path.join(out, js)
        text = open(p, encoding="utf-8").read()
        for n in STAMPED:
            text = text.replace('"' + n + '"', '"' + n + v + '"')
        open(p, "w", encoding="utf-8").write(text)
    # the scripts the pages load later by themselves (the 3D view and the 'Mech pictures)
    for js in ("mapview.js", "play_map.js"):
        p = os.path.join(out, js)
        text = open(p, encoding="utf-8").read()
        text = re.sub(r'((?:loadScript|add)\(")([\w.-]+\.js)("\))', lambda m: m.group(1) + m.group(2) + v + m.group(3), text)
        open(p, "w", encoding="utf-8").write(text)


if __name__ == "__main__":
    main()
