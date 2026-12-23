"""THE COMMANDER TOURNAMENT: every bot against every other bot, over varied forces on varied maps, and an Elo rating for each (2026-12-23).

    python tools/commander_elo.py                          the whole benchmark (format v1), then the ratings
    python tools/commander_elo.py --report                 the ratings again from the records, no battles played
    python tools/commander_elo.py --list                   the match-ups and the number of battles, nothing played
    options: --label NAME (default: today's date; names the records file)   --records FILE   --format v1
             --bots gladiator,princess,...   --battles 5 (a cell)   --jobs 4   --only MATCHUP[,MATCHUP]   --json OUT.json

Why it exists: the owner, 2026-12-23: "Put human at the top, Then the bots in order of elo. You'll probably have to run a small tournament with
a variety of forces on a variety of maps to get that elo. Save that tournament format as a benchmark for us." The order of `runs::BOTS`
(engine/lab/src/runs.rs) is the Commander list in the Team window, and it comes from this tool. Results so far: INTEGRATION__BOTS.md.

THE FORMAT (v1). 15 match-ups, each on its own map. Eleven are mirrors (both sides field the same 'Mechs, so the commander is the only
difference); four are uneven (different forces of nearly equal Battle Value, which also asks how a commander uses what it is given). For
every pair of bots, every match-up is played in four cells: two SEATS (the bots change sides, so each commands both forces) x two AXES
(home edges north / south and east / west). The four cells of a match-up use the same seeds for every pair, and the two seats of an axis
share theirs, so each bot gets the other's deployment roll, home edge and first dice. 5 battles a cell = 20 a match-up = 300 a pair;
six bots make 15 pairs, 4,500 battles, 1,500 a bot. Every setting is the engine's default (what the website plays); bots at their defaults.

THE RATING. Bradley-Terry by maximum likelihood on the Elo scale (400 points = ten to one; the ratings that best explain all results at once,
so no order of play and no K factor); a draw is half a win each. PRINCESS IS FIXED AT 1500, so ratings from two runs can be compared: she
is MegaMek's bot translated, not one we improve. Two errors are printed, both 95%:
  dice      how far the rating would move if the same match-ups were played again with other dice;
  match-ups how far it would move with 15 OTHER match-ups of the same sort (whole match-ups drawn at random): the honest one for "which
            bot is stronger", and the wider one.
"sure" is the share of those match-up draws in which the bot stays above the next one down: under 95%, the two are too close to separate.

ADDING TO IT. A published format never changes, or its ratings stop being comparable: new forces (vehicles, buildings) go in a new format
(v2 = dict(V1, name=...)), whose match-ups may carry "settings" (engine settings, e.g. {"VEHICLES": True}). A new bot only needs its name in
--bots: the cells already recorded are not played again. Battles are kept in trial_records/, a line a cell as it ends; the same command
after a stop plays only what is missing. Cells of another engine version in the same file are refused (use a new --label).
"""
import concurrent.futures, datetime, itertools, json, math, os, random, subprocess, sys, tempfile, zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import benchmark_bots  # noqa: E402  data_root(): the packed units and boards unpacked beside the repo
import trial_records   # noqa: E402  packed records files

ROOT = benchmark_bots.ROOT
BTSIM = benchmark_bots.BTSIM
BOTS = ["gladiator", "princess", "hydra", "caspar", "bttt", "duke"]
ANCHOR, ANCHOR_ELO = "princess", 1500
AXES = {"NS": "N", "EW": "E"}

U39, U50, U58 = "meks/3039u/", "meks/3050U/", "meks/3058Uu/"
# name: (kind, side 1, side 2 or None for a mirror, board). BV = Battle Value of a side at 4/5.
V1 = {
    # duels
    "duel_warhammer": ("duel", [U39 + "Warhammer WHM-6R"], None, "16x17_Desert_Hills"),
    "duel_phoenix_hawk": ("duel", [U39 + "Phoenix Hawk PXH-1"], None, "Map Set 4/16x17 Heavy Forest 1"),
    "duel_jenner": ("duel", ["Jenner JR7-D"], None, "16x17_Grassland_1"),
    "duel_marauder_catapult": ("duel", [U39 + "Marauder MAD-3R"], ["Catapult CPLT-C1"], "16x17_Hilltops_1"),   # BV 1363 v 1399
    # two or three a side
    "pair_thunderbolt_wolverine": ("pair", [U39 + "Thunderbolt TDR-5S", U39 + "Wolverine WVR-6R"], None, "Map Set 2/16x17 Lake Area"),
    "two_assaults_v_three_mediums": ("pair", ["Awesome AWS-8Q", U39 + "Stalker STK-3F"],                       # BV 3164 v 3110
                                     [U39 + "Centurion CN9-A", U39 + "Wolverine WVR-6R", U39 + "Shadow Hawk SHD-2H"], "16x17_Scattered_Woods"),
    # lances
    "lance_mixed": ("lance", ["Atlas AS7-K", "Hunchback HBK-4G", "Griffin GRF-1N", "Jenner JR7-D"], None, "16x17_Grasslands_Rolling_Hills_1"),
    "lance_fast": ("lance", ["Jenner JR7-D", U39 + "Phoenix Hawk PXH-1", U39 + "Spider SDR-5V", "Locust LCT-1V"], None, "16x17_Large_Lakes_1"),
    "lance_assault": ("lance", [U39 + "Atlas AS7-D", "Awesome AWS-8Q", U39 + "BattleMaster BLR-1G", U39 + "Stalker STK-3F"], None, "16x17_Military_Base_1"),
    "lance_missile": ("lance", ["Archer ARC-2R", "Catapult CPLT-C1", U50 + "Bombardier BMB-12D", "Jenner JR7-D"], None, "Map Set 5/16x17 Deep Canyon 1"),
    "lance_c3": ("lance", [U58 + "Avatar AV1-OC", U58 + "Owens OW-1", U50 + "Centurion CN9-D5", U50 + "Hermes HER-4K"], None, "Map Set 2/16x17 City Ruins"),
    "lance_clan": ("lance", [U50 + "Mad Cat (Timber Wolf) C", U58 + "Thresher", U58 + "Black Lanner Prime", U58 + "Cauldron-Born (Ebon Jaguar) A"], None,
                   "Deserts/16x17 Badlands 1"),
    "two_clan_v_three_inner_sphere": ("lance", [U50 + "Mad Cat (Timber Wolf) Prime", U50 + "Ryoken (Stormcrow) Prime"],    # BV 4810 v 4752
                                      ["Atlas AS7-K", U50 + "Centurion CN9-D5", U58 + "Owens OW-1"], "Map Set 3/16x17 Desert Sinkhole 1"),
    "four_heavies_v_six_lighter": ("lance", [U39 + "Warhammer WHM-6R", U39 + "Marauder MAD-3R", U39 + "Crusader CRD-3R", "Archer ARC-2R"],   # BV 5456 v 5539
                                   ["Hunchback HBK-4G", "Griffin GRF-1N", U39 + "Phoenix Hawk PXH-1", "Jenner JR7-D", U39 + "Panther PNT-9R", "Commando COM-2D"],
                                   "Map Set 5/16x17 Open Terrain 1"),
    # eight a side, on a two-map board
    "eight_a_side": ("eight", ["Atlas AS7-K", "Hunchback HBK-4G", "Griffin GRF-1N", "Jenner JR7-D", "Awesome AWS-8Q", "Archer ARC-2R", "Cataphract CTF-3D", "Catapult CPLT-C1"],
                     None, "32x17_Caustic_Valley_Lava"),
}
FORMATS = {"v1": {"battles": 5, "matchups": V1}}


# ---------------------------------------------------------------------------------------------------------------- playing
def git(*args):
    return subprocess.run(["git", "-C", ROOT, *args], capture_output=True, text=True).stdout.strip()


def engine_id():
    """What the battles depend on: the git trees of the engine's code and its default settings ("+" = changed and not committed)."""
    parts = ["engine/core", "engine/defaults"]
    trees = [git("rev-parse", f"HEAD:{p}")[:10] for p in parts]
    return "-".join(trees) + ("+" if git("status", "--porcelain", "--", *parts) else "")


def cells(fmt, bots, battles, only):
    """[(key, match-up, bot A, bot B, seat, axis, seed, battles)]; seat 0: A commands side 1 (Red). A, B in alphabetical order, so a cell's
    name never depends on the order of the list."""
    out = []
    for name in fmt["matchups"]:
        if only and name not in only:
            continue
        for a, b in itertools.combinations(sorted(bots), 2):
            for axis in AXES:
                seed = 1 + zlib.crc32(f"{name}|{axis}".encode()) % 1_000_000      # the same for both seats and every pair
                for seat in (0, 1):
                    out.append((f"{name}|{a}|{b}|{seat}|{axis}", name, a, b, seat, axis, seed, battles))
    return out


def play(cell, fmt, root):
    key, name, a, b, seat, axis, seed, battles = cell
    kind, side1, side2, board, *more = fmt["matchups"][name]
    red, blue = (a, b) if seat == 0 else (b, a)
    forces = [{"team": team, "mtf": m + ".mtf", "count": 1, "bot": bot} for team, side, bot in (("Red", side1, red), ("Blue", side2 or side1, blue)) for m in side]
    settings = {**(more[0] if more else {}), "FORCES": forces, "DEFAULT_BOARD_PATH": board + ".board", "HOME_EDGE_CHOICE": AXES[axis]}
    with tempfile.TemporaryDirectory() as tmp:
        spec, out = os.path.join(tmp, "settings.json"), os.path.join(tmp, "out.json")
        with open(spec, "w") as f:
            json.dump(settings, f)
        done = subprocess.run([BTSIM, "--setup", spec, "--battles", str(battles), "--seed", str(seed), "--threads", "1", "--out", out],
                              env={**os.environ, "BTSIM_ROOT": root}, capture_output=True, text=True)
        if done.returncode:
            raise SystemExit(f"{key}: btsim failed\n{done.stderr[-2000:]}")
        with open(out) as f:
            res = json.load(f)
    who = {"Red": red, "Blue": blue}
    left = lambda r, t: round(r["teams"][t]["final_hp"] / max(r["teams"][t]["max_hp"], 1), 3)      # noqa: E731
    results = [{"sim": r["sim"], "seed": r["seed"], "won": who.get(r["winner"]), "turns": r["turns"], "left": {who[t]: left(r, t) for t in who}} for r in res["results"]]
    if len(results) != battles:
        raise SystemExit(f"{key}: {len(results)} of {battles} battles came back (a crash?)\n{json.dumps(res)[-1500:]}")
    return {"cell": key, "matchup": name, "kind": kind, "board": board, "red": red, "blue": blue, "axis": axis, "seed": seed, "battles": battles,
            "seconds": round(res["seconds"], 1), "results": results}


def read_records(path):
    if not trial_records.exists(path):
        return []
    with trial_records.read(path) as f:
        return [json.loads(line) for line in f if line.strip()]


# ---------------------------------------------------------------------------------------------------------------- rating
def ratings(score, bots):
    """Elo by maximum likelihood. score[a][b] = what a scored against b (a win 1, a draw 0.5). Half a draw is added to every pair that met, so
    a bot that lost every battle still gets a (very low) finite rating."""
    s = {a: {b: score[a][b] + (0.25 if score[a][b] + score[b][a] else 0) for b in bots if b != a} for a in bots}
    p = {b: 1.0 for b in bots}
    for _ in range(2000):
        new = {}
        for a in bots:
            won = sum(s[a].values())
            new[a] = won / max(sum((s[a][b] + s[b][a]) / (p[a] + p[b]) for b in s[a]), 1e-12)
        mean = math.exp(sum(math.log(v) for v in new.values()) / len(new))
        new = {b: v / mean for b, v in new.items()}
        moved = max(abs(math.log(new[b] / p[b])) for b in bots)
        p = new
        if moved < 1e-7:
            break
    base = p.get(ANCHOR) or 1.0
    return {b: ANCHOR_ELO + 400 * math.log10(p[b] / base) for b in bots}


def table(rows, bots):
    """{match-up: {(a, b): [a's wins, b's wins, draws]}} with a < b."""
    out = {}
    for r in rows:
        a, b = sorted((r["red"], r["blue"]))
        if a not in bots or b not in bots:
            continue
        t = out.setdefault(r["matchup"], {}).setdefault((a, b), [0, 0, 0])
        for x in r["results"]:
            t[0 if x["won"] == a else 1 if x["won"] == b else 2] += 1
    return out


def scores(tables, bots):
    s = {a: {b: 0.0 for b in bots} for a in bots}
    for t in tables:
        for (a, b), (wa, wb, d) in t.items():
            s[a][b] += wa + d / 2
            s[b][a] += wb + d / 2
    return s


def spread(values):
    """Half the width of the middle 95%."""
    v = sorted(values)
    return (v[int(0.975 * (len(v) - 1))] - v[int(0.025 * (len(v) - 1))]) / 2


def report(rows, bots, draws=1000):
    by = table(rows, bots)
    names = list(by)
    elo = ratings(scores(by.values(), bots), bots)
    order = sorted(bots, key=lambda b: -elo[b])
    rng = random.Random(1)

    def redrawn_dice(t):
        out = {}
        for pair, c in t.items():
            got = rng.choices((0, 1, 2), weights=c, k=sum(c))
            out[pair] = [got.count(i) for i in (0, 1, 2)]
        return out
    dice = [ratings(scores([redrawn_dice(by[n]) for n in names], bots), bots) for _ in range(draws // 4)]
    other = [ratings(scores([by[n] for n in rng.choices(names, k=len(names))], bots), bots) for _ in range(draws)]   # (their own dice noise is already in them)
    games = {b: [0, 0, 0] for b in bots}
    for t in by.values():
        for (a, b), (wa, wb, d) in t.items():
            for x, w, l in ((a, wa, wb), (b, wb, wa)):
                games[x][0] += w; games[x][1] += l; games[x][2] += d
    out = {"battles": sum(len(r["results"]) for r in rows if r["red"] in bots and r["blue"] in bots), "matchups": len(names), "order": []}
    print(f"\nCOMMANDER RATINGS: {out['battles']} battles, {len(names)} match-ups ({ANCHOR} = {ANCHOR_ELO})")
    print(f"  {'':10s} {'Elo':>5s}  {'dice':>5s}  {'match-ups':>9s}   {'won':>4s} {'lost':>4s} {'draw':>4s}   {'score':>5s}   sure it is above the next")
    for i, b in enumerate(order):
        w, l, d = games[b]
        nxt = order[i + 1] if i + 1 < len(order) else None
        sure = sum(o[b] > o[nxt] for o in other) / len(other) if nxt else None
        # the anchor's own error is nothing by definition: its place is in the "sure" column
        e1, e2 = spread([o[b] for o in dice]), spread([o[b] for o in other])
        sc = (w + d / 2) / max(w + l + d, 1)
        print(f"  {b:10s} {elo[b]:5.0f}  +/-{e1:3.0f}  +/-{e2:6.0f}   {w:4d} {l:4d} {d:4d}   {sc:5.1%}   {'' if sure is None else f'{sure:.1%}' + ('' if sure >= .95 else '  (too close to separate)')}")
        out["order"].append({"bot": b, "elo": round(elo[b]), "error_dice": round(e1), "error_matchups": round(e2), "won": w, "lost": l, "drawn": d,
                             "sure_above_next": sure})
    allt = scores(by.values(), bots)
    print("\nHEAD TO HEAD (the row's score against the column, all match-ups)")
    print("  " + " " * 10 + "".join(f"{b[:9]:>10s}" for b in order))
    for a in order:
        print(f"  {a:10s}" + "".join(f"{'-':>10s}" if a == b else f"{allt[a][b] / max(allt[a][b] + allt[b][a], 1):>10.0%}" for b in order))
    kinds = {}
    for r in rows:
        kinds.setdefault(r["kind"], set()).add(r["matchup"])
    print("\nSCORE BY MATCH-UP (the share of its battles there each commander won)")
    print("  " + " " * 32 + "".join(f"{b[:9]:>10s}" for b in order) + "   turns  s/battle")
    out["by_matchup"] = {}
    for kind, members in kinds.items():
        for n in [x for x in names if x in members] + [None]:
            part = [by[n]] if n else [by[x] for x in names if x in members]
            s = scores(part, bots)
            share = {b: sum(s[b].values()) / max(sum(s[b].values()) + sum(s[o][b] for o in bots), 1) for b in order}
            got = [r for r in rows if r["matchup"] in ([n] if n else members)]
            turns = [x["turns"] for r in got for x in r["results"]]
            label = n or f"= {kind}: Elo"
            if n:
                out["by_matchup"][n] = {b: round(v, 3) for b, v in share.items()}
                print(f"  {label:32s}" + "".join(f"{share[b]:>10.0%}" for b in order) + f"   {sum(turns) / len(turns):5.1f}  {sum(r['seconds'] for r in got) / len(turns):6.2f}")
            else:
                e = ratings(s, bots)
                out.setdefault("by_kind", {})[kind] = {b: round(e[b]) for b in order}
                print(f"  {label:32s}" + "".join(f"{e[b]:>10.0f}" for b in order) + "\n")
    return out


def main(argv):
    def opt(name, default):
        return argv[argv.index(name) + 1] if name in argv else default
    version = opt("--format", "v1")
    fmt = FORMATS[version]
    bots = opt("--bots", ",".join(BOTS)).split(",")
    battles = int(opt("--battles", fmt["battles"]))
    only = [x for x in opt("--only", "").split(",") if x]
    path = opt("--records", os.path.join(trial_records.RECORDS, f"commander_elo_{version}_{opt('--label', datetime.date.today().isoformat())}.jsonl"))
    plan = cells(fmt, bots, battles, only)
    if "--list" in argv:
        for n, (kind, s1, s2, board, *_) in fmt["matchups"].items():
            short = lambda s: ", ".join(m.split("/")[-1] for m in s)      # noqa: E731
            print(f"{kind:6s} {n:32s} {board.split('/')[-1]:36s} {short(s1)}" + (f"  v  {short(s2)}" if s2 else "  (both sides)"))
        print(f"{len(plan)} cells, {sum(c[-1] for c in plan)} battles")
        return
    rows = read_records(path)
    if "--report" not in argv:
        engine = engine_id()
        if any(r["engine"] != engine for r in rows):
            raise SystemExit(f"{path} holds battles of another engine version: give this run its own --label (or read the old one with --report)")
        have = {r["cell"] for r in rows}
        todo = [c for c in plan if c[0] not in have]
        print(f"{len(plan)} cells, {len(plan) - len(todo)} already recorded, {len(todo)} to play -> {os.path.relpath(path, ROOT)}", flush=True)
        root = benchmark_bots.data_root(opt("--data-root", os.path.join(os.path.dirname(ROOT), "btroot")))
        os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
        head = {"tool": "commander_elo", "format": version, "date": datetime.date.today().isoformat(), "commit": git("rev-parse", "--short", "HEAD"), "engine": engine}
        with concurrent.futures.ThreadPoolExecutor(int(opt("--jobs", os.cpu_count() or 1))) as pool:
            waiting = [pool.submit(play, c, fmt, root) for c in todo]
            try:
                for i, w in enumerate(concurrent.futures.as_completed(waiting), 1):
                    r = {**head, **w.result()}
                    with trial_records.open_append(path) as f:
                        f.write(json.dumps(r) + "\n")
                    rows.append(r)
                    if i % 20 == 0 or i == len(todo):
                        print(f"  {i} of {len(todo)} cells  ({r['matchup']}, {r['seconds'] / battles:.1f} s a battle)", flush=True)
            except BaseException:
                pool.shutdown(wait=False, cancel_futures=True)
                raise
    wanted = {c[0] for c in plan}
    out = report([r for r in rows if r["cell"] in wanted], bots)
    if "--json" in argv:
        with open(opt("--json", None), "w") as f:
            json.dump(out, f, indent=1)


if __name__ == "__main__":
    main(sys.argv[1:])
