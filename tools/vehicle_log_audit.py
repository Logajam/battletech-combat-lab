"""tools/vehicle_log_audit.py - reads battle logs with vehicles in them and checks every line against the rules, on its own tables.

    python tools/vehicle_log_audit.py LOG.txt [LOG.txt ...]        # logs of `btsim ... --log 1 --out LOG.txt`, the setup beside each as LOG.json

The tables here are written from the rules, not from the engine's code, so a slip in one shows against the other. Pages are Total Warfare unless
another book is named. Prints each problem once with how often and where, and what it checked (a check that never fired proves nothing)."""
import collections
import concurrent.futures
import json
import math
import re
import sys

import infantry_log_audit
import proto_log_audit
import lam_log_audit
import quadvee_log_audit

STRUCK = {"front": "Front", "rear": "Rear", "left": "Left", "right": "Right"}
MODE_AMM = {"Stationary": 0, "Cruise": 1, "Flank": 2, "Jump": 3}
# p.193: roll -> (place, extra) for each column; S = the side struck
HIT = {
    "front": {2: ("S", "c"), 3: ("S", "m"), 4: ("S", "m"), 5: ("Right", "m"), 6: ("S", ""), 7: ("S", ""), 8: ("S", ""), 9: ("Left", "m"), 10: ("T", ""), 11: ("T", ""), 12: ("T", "c")},
    "rear": {2: ("S", "c"), 3: ("S", "m"), 4: ("S", "m"), 5: ("Left", "m"), 6: ("S", ""), 7: ("S", ""), 8: ("S", ""), 9: ("Right", "m"), 10: ("T", ""), 11: ("T", ""), 12: ("T", "c")},
    "side": {2: ("S", "c"), 3: ("S", "m"), 4: ("S", "m"), 5: ("Front", "m"), 6: ("S", ""), 7: ("S", ""), 8: ("S", "c"), 9: ("Rear", "m"), 10: ("T", ""), 11: ("T", ""), 12: ("T", "c")},
}
# p.194
CRIT = {
    "Front": ["Driver Hit", "Weapon Malfunction", "Stabilizer", "Sensors", "Commander Hit", "Weapon Destroyed", "Crew Killed"],
    "Side": ["Cargo/Infantry Hit", "Weapon Malfunction", "Crew Stunned", "Stabilizer", "Weapon Destroyed", "Engine Hit", "Fuel Tank"],
    "Rear": ["Weapon Malfunction", "Cargo/Infantry Hit", "Stabilizer", "Weapon Destroyed", "Engine Hit", "Ammunition", "Fuel Tank"],
    "Turret": ["Stabilizer", "Turret Jam", "Weapon Malfunction", "Turret Locks", "Weapon Destroyed", "Ammunition", "Turret Blown Off"],
}
MOTIVE_FROM = {"front": 0, "rear": 1, "left": 2, "right": 2}
MOTIVE_WORD = ["no effect", "minor", "moderate", "heavy", "major"]


BOARDS, LEVELS = {}, {}


def paved(setup, *hexes):
    """Is every one of these hexes road, pavement or a bridge (the +1 MP of p.50 needs the first and the last to be)?"""
    name = setup["DEFAULT_BOARD_PATH"]
    if name not in BOARDS:
        at = SETUP_UNITS + "/" + name.split("/")[-1]
        BOARDS[name] = {x[1]: x[2] for x in re.finditer(r'^hex (\d{4}) \S+ "([^"]*)"', open(at, errors="replace").read(), re.M)}
        LEVELS[name] = {x[1]: int(x[2]) for x in re.finditer(r"^hex (\d{4}) (-?\d+) ", open(at, errors="replace").read(), re.M)}
    return all(re.search("road|pavement|bridge", BOARDS[name].get(h, "road" if not h.isdigit() else "")) for h in hexes)


def terrain(setup, label):
    paved(setup)
    return BOARDS[setup["DEFAULT_BOARD_PATH"]].get(label, "")


def level_of(setup, label):
    paved(setup)
    return LEVELS[setup["DEFAULT_BOARD_PATH"]].get(label, 0)


def barred(setup, motion, text, label):
    """What this motive type may not drive into (pp.52-53, the owner's word on floating hulls aside), or "" - a road through it is fine."""
    here = terrain(setup, label)
    if re.search("road|pavement|bridge", here) and motion not in ("Naval", "Hydrofoil", "Submarine"):
        return ""
    woods = max([int(x) for x in re.findall(r"\b(?:woods|jungle):(\d)", here)] or [0])
    water = max([int(x) for x in re.findall(r"\bwater:(\d)", here)] or [0])
    if motion in ("Naval", "Hydrofoil", "Submarine"):
        return "" if water else "ground that is not water"
    floats = re.search("amphibi|flotation", text, re.I)
    if woods >= (2 if motion == "Tracked" or re.search("monocycle|bicycle", text, re.I) else 1):
        return f"woods {woods}"
    if water >= 1 and motion not in ("Hover", "WiGE") and not floats and "ice" not in here:
        return f"water {water}"
    if motion == "Wheeled" and re.search(r"\b(rough|rubble):", here):
        return "rough or rubble"
    return ""


# VTOLs (TW p.196), typed from the page: roll -> (place, extra); R = the rotor
VTOL_HIT = {
    "front": {2: ("S", "c"), 3: ("R", ""), 4: ("R", ""), 5: ("Right", ""), 6: ("S", ""), 7: ("S", ""), 8: ("S", ""), 9: ("Left", ""), 10: ("R", ""), 11: ("R", ""), 12: ("R", "c")},
    "rear": {2: ("S", "c"), 3: ("R", ""), 4: ("R", ""), 5: ("Left", ""), 6: ("S", ""), 7: ("S", ""), 8: ("S", ""), 9: ("Right", ""), 10: ("R", ""), 11: ("R", ""), 12: ("R", "c")},
    "side": {2: ("S", "c"), 3: ("R", ""), 4: ("R", ""), 5: ("Front", ""), 6: ("S", ""), 7: ("S", ""), 8: ("S", "c"), 9: ("Rear", ""), 10: ("R", ""), 11: ("R", ""), 12: ("R", "c")},
}
VTOL_CRIT = {
    "Front": ["Co-Pilot", "Weapon Malfunction", "Stabilizer", "Sensors", "Pilot", "Weapon Destroyed", "Crew Killed"],
    "Side": ["Weapon Malfunction", "Cargo/Infantry", "Stabilizer", "Weapon Destroyed", "Engine Damage", "Ammunition", "Fuel Tank"],
    "Rear": ["Cargo/Infantry", "Weapon Malfunction", "Stabilizer", "Weapon Destroyed", "Sensors", "Engine Damage", "Fuel Tank"],
    "Rotor": ["Rotor Damage"] * 3 + ["Flight Stabilizer"] * 2 + ["Rotors Destroyed"] * 2,
}


# large ground vehicles (TW p.206), typed from the page; Right / Left as MegaMek reads them (front right, rear left)
LARGE_HIT = {
    "front": {2: ("S", "c"), 3: ("Front Right", "m"), 4: ("S", "m"), 5: ("S", "m"), 6: ("S", ""), 7: ("S", ""), 8: ("S", ""), 9: ("S", "m"), 10: ("T", ""), 11: ("T", ""), 12: ("T", "c")},
    "rear": {2: ("S", "c"), 3: ("Rear Left", "m"), 4: ("S", "m"), 5: ("S", "m"), 6: ("S", ""), 7: ("S", ""), 8: ("S", ""), 9: ("S", "m"), 10: ("T", ""), 11: ("T", ""), 12: ("T", "c")},
    "front side": {2: ("S", "c"), 3: ("Front", "m"), 4: ("S", "m"), 5: ("S", ""), 6: ("S", ""), 7: ("S", ""), 8: ("S", "c"), 9: ("S", "m"), 10: ("T", ""), 11: ("T", ""), 12: ("T", "c")},
    "rear side": {2: ("S", "c"), 3: ("Rear", "m"), 4: ("S", "m"), 5: ("S", ""), 6: ("S", ""), 7: ("S", ""), 8: ("S", "c"), 9: ("S", "m"), 10: ("T", ""), 11: ("T", ""), 12: ("T", "c")},
}
# the longest range under water (TW p.109)
WET = [("ERMediumLaser", 8), ("ERLargeLaser", 12), ("MediumPulse", 4), ("Medium Laser", 6), ("Large Laser", 9), ("PPC", 10), ("Small Laser", 2)]
LIMIT = {"Tracked": 100, "Wheeled": 80, "Hover": 50, "VTOL": 30, "WiGE": 80, "Naval": 300, "Submarine": 300, "Hydrofoil": 100}


def size_of(text):
    """(large, large support vehicle): over the usual weight limit of its motive type (TW p.206, TO:AUE p.190)."""
    tons = math.ceil(float((re.search(r"<tonnage>\s*([\d.]+)", text) or [0, 0])[1]))
    large = tons > LIMIT.get((re.search(r"<motion_type>\s*(\S+)", text) or [0, ""])[1], 9999)
    return large, large and "SUPPORT" in (re.search(r"<UnitType>\s*(\S+)", text) or [0, ""])[1].upper()


def tmm(hexes):  # p.106 (Core p.65 has the same bands)
    for limit, n in ((2, 0), (4, 1), (6, 2), (9, 3), (17, 4), (24, 5)):
        if hexes <= limit:
            return n
    return 6


def motive_row(total):
    return 0 if total <= 5 else 1 if total <= 7 else 2 if total <= 9 else 3 if total <= 11 else 4


class Tank:
    def __init__(self):
        self.cruise = None
        self.stun, self.stun_from = -1, 999
        self.depth = self.sank = 0
        self.engine = self.gone = self.dead = self.killed = False
        self.boost = self.shutdown = self.sideless = False
        self.dsr = set()
        self.pending = []
        self.mode, self.hexes, self.skid = "Stationary", 0, False
        self.driver = self.commander = False
        self.erratic = None
        self.text = self.motion = ""
        self.up, self.level, self.steady, self.rotor = False, None, False, 0


def audit(path, out, seen):
    setup = json.load(open(path[:-4] + ".json"))
    doc = json.load(open(path))
    count, num, kind = collections.Counter(e["team"] for e in setup["FORCES"]), collections.Counter(), {}
    for e in setup["FORCES"]:
        num[e["team"]] += 1
        kind[e["team"] + (f" {num[e['team']]}" if count[e["team"]] > 1 else "")] = e["mtf"]
    texts = {n: open(SETUP_UNITS + "/" + f, errors="replace").read() for n, f in kind.items() if f.endswith(".blk")}
    foot = {n for n, x in texts.items() if re.search(r"<UnitType>\s*(Infantry|BattleArmor)\b", x)}
    small = {n for n, x in texts.items() if re.search(r"<UnitType>\s*ProtoMek\b", x)}
    tanks = {n: Tank() for n in texts if n not in foot and n not in small}
    for n, t in tanks.items():
        t.text = open(SETUP_UNITS + "/" + kind[n], errors="replace").read()
        t.motion = re.search(r"<motion_type>\s*(\S+)", t.text)[1]
        t.up, t.took = t.motion in ("VTOL", "WiGE"), False
        t.boost = bool(re.search("supercharger|vtol ?jet ?booster", t.text, re.I))
    lines = [x for log in doc["logs"] for x in log["lines"]]
    turn, target, attacker, last_loc, side = 0, None, None, None, None
    hex_turn, here_now = None, {}

    def bad(what, line):
        out[what].append((path.split("/")[-1], turn, line.strip()[:260]))

    trains, head_of, left = {}, {}, set()  # tractor -> its trailers, front to back; trailer -> its tractor (TW p.205)
    tons_of = lambda n: float(re.search(r"<tonnage>\s*([\d.]+)", texts[n])[1])

    def towed(n, mp):
        """Cruising MP with its trailers behind it (TW p.205)."""
        pulled = sum(tons_of(x) for x in trains.get(n, []))
        return mp if not pulled else mp // 2 if pulled > tons_of(n) / 4 else mp - min(3, mp // 2)

    def part_of(n):
        """Whom a trailer counts with for the room in a hex (TW p.57): the first with its tractor, then two and two."""
        head = head_of.get(n)
        if not head:
            return n
        groups = [[head]]
        for x in trains[head]:
            big = size_of(texts[x])[0]
            if not big and (len(groups[-1]) == 1 and not size_of(texts[groups[-1][0]])[0] or len(groups) == 1 and len(groups[0]) == 1):
                groups[-1].append(x)
            else:
                groups.append([x])
        return next(g[0] for g in groups if n in g)

    men = infantry_log_audit.Watch({n: infantry_log_audit.Foot(texts[n]) for n in foot}, kind, setup, terrain, bad, seen, SETUP_UNITS)

    began = lambda n, mode="vehicle_mode": next(e for e, x in zip(setup["FORCES"], kind) if x == n).get("start", {}).get(mode, False)
    quads = {n: open(SETUP_UNITS + "/" + f, errors="replace").read() for n, f in kind.items() if f.endswith(".mtf")}
    changers = quadvee_log_audit.Watch({n: quadvee_log_audit.Sheet(x, began(n)) for n, x in quads.items() if re.search("^config:.*quadvee", x, re.I | re.M)}, bad, seen, lambda motion, h: barred(setup, motion, "", h))
    lams = lam_log_audit.Watch({n: lam_log_audit.Sheet(x, began(n, "airmech_mode")) for n, x in quads.items() if re.search("^config: *lam", x, re.I | re.M)}, bad, seen)
    men.driving = lambda n: n in changers.sheets and changers.sheets[n].vehicle
    protos = proto_log_audit.Watch({n: proto_log_audit.Sheet(texts[n]) for n in small}, bad, seen, list(kind))

    for i, line in enumerate(lines):
        if m := re.match(r"\s*=== TURN (\d+)", line):
            turn = int(m[1])
            changers.turn()
            lams.turn()
            continue
        men.line(i, line, lines, turn)
        protos.line(i, line, lines, turn)
        changers.line(line)
        lams.line(line)
        who = next((n for n in sorted(kind, key=len, reverse=True) if re.match(r"\s*(\[[^\]]+\] )?" + re.escape(n) + r"\b(?! \d)", line)), None)
        t = tanks.get(who)
        if t is not None:
            if re.search(r"\[Heat\]|PSR trigger|falls\.|stands up|\bprone\b|torso|Consciousness", line) and "FALL" not in line and "target" not in line:
                bad("a 'Mech-only line for a vehicle", line)
            if t.dead and re.match(r"\s*\[(Movement|Ranged|Physical)\]", line):
                bad("a destroyed vehicle acts", line)
        if (m := re.match(r"\s*\[Movement\] (.+?) drives erratically", line)) and m[1] in tanks:
            tanks[m[1]].erratic = turn
        if m := re.match(r"\s*\[Ranged\] .+? -> (.+?): the SWARM does", line):
            target, side = m[1], None
        for t in tanks.values():
            if t.erratic == turn and t.mode == "Cruise":
                t.mode = "Flank"
        # ---- movement
        if (m := re.match(r"\s*\[Movement\] (.+?): (?:.* - skips movement|.*crew.* cannot|.*no legal move)", line)) and m[1] in tanks:
            tanks[m[1]].mode, tanks[m[1]].hexes = "Stationary", 0
        if (m := re.match(r"\s*(?:\[Movement\] )?(.+?): sideslip roll", line)) or (m := re.match(r"\s*(?:\[\w+\] )*(.+?): skid roll", line)):
            if m[1] in tanks and (tanks[m[1]].motion in ("Hover", "VTOL", "WiGE")) != ("sideslip" in line):
                bad("the wrong roll for its motive type: hovercraft slip, ground vehicles skid (pp.62, 67)", line)
        if m := re.match(r"\s*(.+?) SIDESLIPS (\d+) hex", line):
            seen["sideslips"] += 1
            target, side = m[1], None
            roll = next((x for x in reversed(lines[max(0, i - 4):i]) if re.search(r"[Rr]olled? (\d+)", x)), "")
            need = re.search(r"(?:needs?|TN)\D*(\d+)", roll) or re.search(r"(?:needs?|TN)\D*(\d+)", lines[i - 2])
            got = re.search(r"[Rr]olled? (\d+)", roll)
            if need and got:
                seen["sideslip distances"] += 1
                if int(m[2]) > int(need[1]) - int(got[1]):
                    bad("slipped further than the roll failed by (p.67)", line + " // " + roll)
        if (m := re.match(r"\s*(?:\[\w+\] )*(.+?): (?:entered|starts its Movement Phase in)", line)) and m[1] in kind:
            target, side = m[1], None
        if (m := re.match(r"\s*(.+?) slides into ground it cannot drive on", line)) and m[1] in tanks:
            tanks[m[1]].gone, tanks[m[1]].cruise = True, 0
        if (m := re.match(r"\s*\[Movement\] (.+?): takes off", line)) and m[1] in tanks:
            t = tanks[m[1]]
            seen["take-offs"] += 1
            if t.up:
                bad("took off while in the air", line)
            t.up = t.took = True
        if (m := re.match(r"\s*\[Movement\] (.+?) entered (\d+) hex.*(LANDS|must land)", line)) and m[1] in tanks:
            t = tanks[m[1]]
            seen["WiGE landings"] += 1
            if t.hexes >= 5 or t.took or not t.up or int(m[2]) != t.hexes:
                bad("landed though it need not (p.55)", line)
            t.up = False
        if (m := re.match(r"\s*Crash: \d+ to (.+)\.$", line)) and m[1] in kind:
            target, side = m[1], None
        if (m := re.match(r"\s*(.+?) is down in one piece at", line)) and m[1] in tanks and tanks[m[1]].motion == "WiGE":
            tanks[m[1]].up = False
        if (m := re.match(r"\s*\[Movement\] (.+?): (surfaces|(?:dives|rises) to Depth (\d+)) \((\d+) MP; TW p.56", line)) and m[1] in tanks:
            t, d = tanks[m[1]], int(m[3] or 0)
            seen["changes of depth"] += 1
            if t.motion != "Submarine" or abs(d - t.depth) != int(m[4]):
                bad("1 MP a level, submarines only (p.56)", line)
            t.depth, t.sank = d, int(m[4])
        if m := re.match(r"\s*Hull breach check, (\w+)(?: at the waterline)?(?:, hit from under water)?.*rolled (\d+) - (BREACHED|holds)", line):
            seen["hull breach checks"] += 1
            if "waterline" in line and ((int(m[2]) <= (4 if "from under water" in line else 2)) != (m[3] == "BREACHED") or "Turret" in m[1]):
                bad("a ship is breached on the lowest roll only, and never at a turret (p.198)", line)
        if "SINKS" in line:
            seen["sunk hovercraft"] += 1
        if m := re.match(r"\s*\[Movement\] (.+?): (?:skid roll|.* SKIDS|.*skids)", line):
            target, side = m[1], None
        if (m := re.match(r"\s*\[Movement\] (.+?): .*, (\w+) after (\d+) MP \((\d+) hexes\) with a (?:mine|sideslip)", line)) and m[1] in tanks:
            t = tanks[m[1]]
            t.mode, t.hexes = m[2], int(m[4])
        if m := re.match(r"\s*Deployment: (.+?) is hitched behind (.+?) \(", line):
            trains.setdefault(m[2], []).append(m[1])
            head_of[m[1]] = m[2]
            seen["trailers hitched"] += 1
            if sum(tons_of(x) for x in trains[m[2]]) > tons_of(m[2]):
                bad("trailers heavier than their tractor (p.205)", line)
        if (m := re.match(r"\s*(.+?) is no longer pulled", line)) and m[1] in head_of:
            trains[head_of.pop(m[1])].remove(m[1])
            left.add(m[1])  # it stays where it lost its tractor, room or not
            tanks[m[1]].gone = True
            tanks[m[1]].hexes = 0
            seen["trailers left behind"] += 1
        if m := re.match(r"\s*\[Movement\] (.+?): pulled by (.+?) to (\S*) (\S+), (\S.*?) \((\d+) hexes", line):
            t, h = tanks[m[1]], tanks[m[2]]
            seen["trailers pulled"] += 1
            t.mode, t.hexes = h.mode, h.hexes
            if head_of.get(m[1]) != m[2] or int(m[6]) != h.hexes or m[5] not in (h.mode, "Stationary"):
                bad("a trailer moves as its tractor does (p.205)", line)
        if (m := re.match(r"\s*\[Movement\] (.+?): .* after (\d+) MP \((\d+) hexes\) of a planned (\w+)", line)) and m[1] in tanks:
            t = tanks[m[1]]
            seen["moves cut short"] += 1
            t.mode, t.hexes, t.skid = m[4], int(m[3]), "skid" in line.lower()
        if (m := re.match(r"\s*\[Movement\] (.+?): (.+?) -> (\S+) (\S+), (Stationary|Cruise|Flank|Walk|Run|Jump|Stand Still) \((\d+) MP, (\d+) hexes; cruise (\d+) / flank (\d+)\)(.*)", line)) and m[1] in tanks:
            t = tanks[m[1]]
            mode, mp, hexes, cruise, flank = m[5], int(m[6]), int(m[7]), int(m[8]), int(m[9])
            seen["moves"] += 1
            if t.erratic == turn:
                seen["erratic moves"] += 1
                if flank != cruise:
                    bad("Cruising MP while it drives erratically (p.222)", line)
                mode, flank = "Flank" if mode == "Cruise" else mode, math.ceil(cruise * 1.5)
            if mode not in MODE_AMM:
                bad("a vehicle's mode is a 'Mech's", line)
            if mode == "Cruise" and mp > cruise + (1 if paved(setup, m[2].split()[0], m[3]) else 0):
                bad("cruised further than its Cruising MP", line)
            if mode == "Flank" and mp > flank + (1 if paved(setup, m[2].split()[0], m[3]) else 0):
                bad("moved further than its Flanking MP (p.48)", line)
            if t.steady:
                if mode == "Flank":
                    bad("flew at flank with its flight stabilizer hit (p.198)", line)
            elif t.stun_from < turn <= t.stun:
                seen["stunned moves"] += 1
                if mode == "Flank":
                    bad("a stunned crew moved at flank (p.195)", line)
            elif turn > t.stun and not (t.motion == "WiGE" and not t.up and cruise <= 1) and not t.gone and not t.engine and flank != math.ceil(cruise * 1.5) and not (t.boost and flank == cruise * 2):
                bad("flank is not cruise x 1.5 rounded up (p.48)", line)
            if t.motion == "WiGE" and not t.up and cruise <= 1:
                seen["WiGE crawling (1 Ground MP)"] += 1
            elif t.cruise is not None and cruise != towed(m[1], t.cruise) and not t.gone and not t.engine:
                bad(f"Cruising MP is not what the motive damage left", line)
            if t.cruise is None and trains.get(m[1]) and cruise not in (towed(m[1], int(re.search(r"<cruiseMP>\s*(\d+)", texts[m[1]])[1])) - x for x in (0, 1)):
                bad("Cruising MP with its trailers (p.205)", line)
            if m[1] in head_of:
                bad("a hitched trailer moves by itself (p.205)", line)
            if (t.engine or t.gone) and (mp or hexes):
                bad("a vehicle that cannot move moved (pp.193, 195)", line)
            if hexes and t.motion != "VTOL" and (why := barred(setup, t.motion, t.text, m[3])):
                bad(f"a {t.motion} vehicle drove into {why} (pp.52-53)", line)
            if t.depth or t.sank:
                seen["moves under water"] += 1
                deep = max([int(x) for x in re.findall(r"\bwater:(\d+)", terrain(setup, m[3]))] or [0])
                if t.depth and deep <= t.depth or mp < hexes + t.sank:
                    bad(f"off the bottom, and 1 MP a hex and a level (p.56): Depth {t.depth} of {deep}", line)
                t.sank = 0
            if "water:" in terrain(setup, m[3]) and hexes:
                seen["moves onto water"] += 1
            if mode == "Jump":
                seen["jumps"] += 1
                jets = len(re.findall(r"^\s*(?:IS|CL|Clan)?\s*Vehicle\s*Jump\s*Jet", t.text, re.I | re.M))
                if hexes > jets:
                    bad(f"jumped {hexes} hexes on {jets} jump jets (TO:AUE p.161)", line)
                after = " ".join(lines[i + 1:i + 25])
                if "landing from a jump" not in after and "estroyed" not in after and "DESTROYED" not in after:
                    bad("no motive roll on landing from a jump (TO:AUE p.161)", line)
            if mode == "Flank" and "backward" in m[10]:
                bad("backed up at flank (p.50)", line)
            t.mode, t.hexes = mode, hexes
            if t.motion == "WiGE" and mode == "Jump":
                t.up = False
        if m := re.match(r"\s*-- end of turn (\d+): (.+?) @ (\d+)(?: \S+)?: (?:HP|\d+/)(.*)", line):
            if "DESTROYED" in m[4] and m[2] in head_of:
                trains[head_of.pop(m[2])].remove(m[2])
            # how many share a hex (pp.57-58): two a side, four in all, one 'Mech, level for level; 'Mechs alone never
            if m[1] != hex_turn:
                hex_turn, here_now = m[1], {}
            rider = men.feet.get(m[2])
            if rider and (rider.aboard or rider.host):
                pass  # it has no hex of its own
            elif "DESTROYED" not in m[4]:
                at = re.search(r"elevation (-?\d+)", m[4])
                sunk = re.search(r"under water, Depth (\d+)", m[4])
                low = int(at[1]) if at else level_of(setup, m[3]) - int(sunk[1] if sunk else 0)
                me = (m[2].split()[0], "V" if m[2] in texts else "M", low, low + (2 if m[2] not in texts and "PRONE" not in m[4] or m[2] in texts and size_of(texts[m[2]])[0] else 1), m[2])
                there = [o for o in here_now.get(m[3], []) if o[2] < me[3] and me[2] < o[3]]
                if m[2] in left or m[2] in head_of and part_of(m[2]) != m[2] or m[2] in head_of and head_of[m[2]] in [o[4] for o in there]:
                    continue  # part of its tractor or of the trailer before it (or closed up behind the tractor, with no hex behind it yet)
                here_now.setdefault(m[3], []).append(me)
                if there:
                    seen["shared hexes"] += 1
                    whole = [o for o in there + [me] if o[4] in texts and size_of(texts[o[4]])[1]]
                    if whole and any(o[4] not in men.feet for o in there + [me] if o is not whole[0]):
                        bad(f"shares a hex with a large support vehicle (p.57): {there}", line)
                    if len(there) > 3 or sum(o[0] == me[0] for o in there) > 1 or sum(o[1] == "M" for o in there + [me]) > 1:
                        bad(f"over the stacking limit (p.57): with {there}", line)
        if (m := re.match(r"\s*-- end of turn \d+: (.+?) @ (\S+) (\S+): HP (\S+), cruise (\d+) / flank (\d+)(.*)", line)) and m[1] in tanks:
            t = tanks[m[1]]
            t.cruise = t.cruise if t.engine or trains.get(m[1]) else int(m[5])
            t.shutdown = "SHUT DOWN" in m[7]
            if t.motion == "VTOL":
                at = re.search(r"elevation (-?\d+)", m[7])
                t.up, was, t.level = bool(at), t.level, int(at[1]) if at else None
                here = terrain(setup, m[2])
                if at and "DESTROYED" not in m[7]:
                    seen["turns in the air"] += 1
                    top = level_of(setup, m[2]) + (2 if re.search(r"\b(woods|jungle):", here) and "foliage_elev:1" not in here else 0)
                    if t.level <= top:
                        bad(f"flies at {t.level} in a hex that reaches {top} (p.54)", line)
            if t.motion == "WiGE" and "DESTROYED" not in m[7]:
                at = re.search(r"elevation (-?\d+)", m[7])
                if bool(at) != t.up:
                    bad("in the air or not, against what its move and hits say", line)
                if at:
                    seen["turns in the air"] += 1
                    if t.hexes < 5 and not t.took:
                        bad(f"stays up after {t.hexes} hexes (p.55)", line)
                    roof = int((re.search(r"bldg_elev:(\d+)", terrain(setup, m[2])) or [0, 0])[1])  # (over a building, HYBRID_BUILDINGS)
                    if int(at[1]) not in (level_of(setup, m[2]) + 1, level_of(setup, m[2]) + roof + 1) and "bridge" not in terrain(setup, m[2]):
                        bad("a WiGE flies 1 level above its hex (p.55)", line)
                t.up, t.took = bool(at), False
            t.skid = False
            if "DESTROYED" in m[7]:
                t.dead = True
        # ---- firing
        if m := re.match(r"\s*\[Ranged\] (.+?) -> (.+?): range (\d+), base TN (-?\d+) \((.*?)\); firing (.*)", line):
            attacker, target = m[1], m[2]
            parts = m[5]
            t = tanks.get(attacker)
            wet = lambda n: n in tanks and tanks[n].motion in ("Naval", "Hydrofoil", "Submarine") or n in men.feet and men.feet[n].swim and "water:" in terrain(setup, men.feet[n].hex or "")
            guns = re.findall(r"'([^']*)'", m[6])
            if guns and (t is not None and t.depth or target in tanks and tanks[target].depth):
                seen["shots under water or through the surface"] += 1
                for a, z in ((attacker, target), (target, attacker)):
                    if a in tanks and tanks[a].depth and not wet(z) and "water" not in line and kind[z].endswith(".blk"):
                        bad("only ships and what is under water fire through the surface (exception b)", line)
                if t is not None and t.depth:
                    for w in guns:
                        reach = 99 if re.search(r"SRT|LRT|Torpedo", w) else next((r for k, r in WET if re.search(k, w)), 0)
                        if int(m[3]) > reach:
                            bad(f"{w} does not reach that far under water (p.109)", line)
            if t is not None:
                seen["declarations"] += 1
                if t.stun_from < turn <= t.stun:
                    bad("a stunned crew attacks (p.195)", line)
                if "weapon heat" in line and "-> hex" not in line:
                    bad("a vehicle counts heat", line)
                want = MODE_AMM.get(t.mode, 0)
                got = sum(int(x) for x in re.findall(r"A you [a-z ]+ (-?\d+)", parts))
                if want != got:
                    bad(f"attacker movement modifier {got}, should be {want}", line)
            v = tanks.get(target)
            if v is not None and "distant" not in line:
                want = tmm(v.hexes) + (1 if v.mode == "Jump" else 0)
                got = sum(int(x) for x in re.findall(r"T target's movement (-?\d+)", parts))
                if v.up:
                    want += 1
                    seen["shots at a flyer"] += 1
                    if v.motion == "VTOL" and "woods in the target" in parts or v.motion == "VTOL" and "target's hex" in parts:
                        bad("woods or smoke below count for a flyer (p.196)", line)
                if size_of(texts[target])[1]:
                    want -= 1  # a large support vehicle (TW p.110)
                    seen["shots at a large support vehicle"] += 1
                if v.engine or v.gone or v.shutdown or head_of.get(target) and (tanks[head_of[target]].engine or tanks[head_of[target]].gone) or target not in head_of and "<trailer>" in texts[target]:
                    want -= 4  # both apply (Core p.64)
                    seen["shots at an immobile vehicle"] += 1
                if not v.skid and want != got:
                    bad(f"target movement modifier {got}, should be {want}", line)
                if "partial cover" in parts:
                    bad("a vehicle has partial cover (the owner, 2026-12-22: only a standing 'Mech)", line)
        if m := re.match(r"\s*(?:\[Artillery\] |\[Resolve\] )?(.+?)(?:'s hex)?(?:: | takes | is (?:in|next to) the impact).*area-effect damage", line):
            target = m[1] if m[1] in kind else target
        if m := re.match(r"\s*\[Resolve\] (.+?) -> (.+?): (.*)", line):
            attacker, target = m[1], m[2]
        if m := re.match(r"\s*(?:\[Movement\] )?(.+?) enters (?:hex )?\d+: .*(?:minefield|mine)", line):
            target = m[1] if m[1] in kind else target
        if m := re.match(r"\s*\[Physical\] (.+?) charges (.+?):", line):
            attacker, target = m[1], m[2]
            seen["charges"] += 1
        if m := re.match(r"\s*(kick|punch|club|hatchet|sword|mace|.*?) (?:\(.*?\) )?hits (.+?) for \d+\.$", line):
            target = m[2] if m[2] in kind else target
        if m := re.match(r"\s*Charge(?: \(attacker\))?: \d+ to (.+?)(?:'s .*)?\.$", line):
            target = m[1] if m[1] in kind else target
        if m := re.match(r"\s*\[Physical\] (.+?) -> (.+?): (.+?) needs", line):
            attacker, target = m[1], m[2]
            if attacker in tanks and "charge" not in m[3].lower():
                bad("a vehicle makes a physical attack that is not a charge (p.144)", line)
            if target in tanks:
                seen["physical attacks on vehicles"] += 1
                if "push" in m[3].lower():
                    bad("a vehicle is pushed", line)
        # ---- where hits land
        if m := re.search(r"Hit location roll (\d+) \(([\w ]+) table\): ((?:Front|Rear)(?: Left| Right)?|Left|Right|Turret|Rotor)( \(with a (critical|motive) roll\))?\.", line):
            roll, side = int(m[1]), m[2]
            air = target in tanks and tanks[target].motion == "VTOL"
            six = not air and target in tanks and size_of(texts[target])[0]
            column = side if side in ("front", "rear") else (side.split()[0] + " side") if six else "side"
            place, extra = (VTOL_HIT if air else LARGE_HIT if six else HIT)[column][roll]
            f = open(SETUP_UNITS + "/" + kind[target]).read() if target in tanks else ""
            turret = "Turret" in f and len(re.findall(r"<armor>\s*([\d\s]+?)</armor>", f.replace("<Armor>", "<armor>"))[0].split()) > (5 if air else 6 if six else 4)
            if air and turret and roll == 4:
                place = "T"
            if place == "R":
                seen["rotor hits"] += 1
                if "Narc" not in lines[i + 1] and "strikes the infantry" not in lines[i + 1] and "Inferno" not in line and "Crash" not in lines[i - 1]:
                    near = " ".join(lines[i + 1:i + 5])
                    if n := re.search(r"Rotor hit: (\d+) damage counts as (\d+)", near):
                        if int(n[2]) != math.ceil(int(n[1]) / 10):
                            bad("a rotor hit is a tenth, rounded up (p.197)", near)
                    else:
                        bad("a rotor hit without its line", line + near)
            want = "Rotor" if place == "R" else (side.title() if six else STRUCK[side]) if place == "S" or (place == "T" and not turret) else "Turret" if place == "T" else place
            seen["hit locations"] += 1
            if want != m[3] or {"c": "critical", "m": "motive", "": None}[extra] != m[5]:
                bad(f"hit location {roll} on the {side} column: should be {want} {extra} (p.193)", line)
            last_loc = m[3]
            if extra == "m" and "strikes the infantry" not in lines[i + 1] and "SWARM does 0" not in lines[i - 1]:
                rest = "\n".join(lines[i + 1:i + 14])
                if "Narc" not in lines[i + 1] and "Motive System Damage" not in rest and "DESTROYED" not in rest and "destroyed" not in rest:
                    bad("no motive roll after a dagger result", line)
        if m := re.search(r"Two turrets: 1D6 (\d) - the (front|rear) turret", line):
            if (int(m[1]) <= 3) != (m[2] == "front"):
                bad("the wrong turret of two (TO:AUE p.159)", line)
        # ---- motive damage
        if m := re.search(r"^\s*(.+?): Motive System Damage \((.*?)\): (\d+)(.*?) = (-?\d+): (.*?)(?: damage|\.)", line):
            seen["motive rolls"] += 1
            target = m[1]
            raw, total, word = int(m[3]), int(m[5]), m[6]
            if "hit location" in m[2] and side and target in tanks:
                kinds = {"Tracked": 0, "Naval": 0, "Submarine": 0, "Wheeled": 2, "Hover": 3, "Hydrofoil": 3, "WiGE": 4}
                f = open(SETUP_UNITS + "/" + kind[target]).read()
                mt = re.search(r"<motion_type>\s*(\S+)", f)[1]
                want = raw + MOTIVE_FROM.get(side, 2) + kinds.get(mt, 0)
                if "armored motive" not in m[4] and want != total:
                    bad(f"motive roll total should be {want} (p.193)", line)
            if MOTIVE_WORD[motive_row(total)] != word:
                bad(f"motive total {total} should be {MOTIVE_WORD[motive_row(total)]} (p.193)", line)
            if target in tanks:
                tanks[target].pending.append(motive_row(total))
        if (m := re.match(r"\s*\[Motive\] (.+?): Cruising MP (\d+) -> (\d+), Driving Skill Rolls \+(\d+)(.*)", line)) and m[1] in tanks:
            t = tanks[m[1]]
            mp = int(m[2])
            if t.motion == "VTOL":
                t.pending = [p for p in t.pending if p == 5]
                mp = max(0, mp - len(t.pending))
                if int(m[4]) != 3 * t.steady + 2 * t.driver:
                    bad("a VTOL's Driving Skill modifier (pp.197-198)", line)
                if mp != int(m[3]):
                    bad(f"{len(t.pending)} rotor hits and damages should leave {mp}", line)
                seen["rotor MP losses"] += 1
                t.pending, t.cruise = [], mp
                continue
            for row in t.pending:
                if row == 2:
                    mp = max(0, mp - 1)
                elif row == 3:
                    mp = math.ceil(mp / 2)
                elif row == 4:
                    mp, t.gone = 0, True
                if row in (1, 2, 3):
                    t.dsr.add(row)
            seen["motive results"] += 1
            if mp != int(m[3]):
                bad(f"motive damage {t.pending} should leave {mp} Cruising MP", line)
            if sum(t.dsr) + (2 if t.driver else 0) + (1 if t.commander else 0) != int(m[4]):
                bad(f"Driving Skill modifier should be +{sum(t.dsr)} (each once, p.193)", line)
            if ("IMMOBILE" in m[5]) != t.gone and not t.engine:
                bad("immobile only on the table's last row (p.193)", line)
            t.pending, t.cruise = [], mp
        # ---- criticals
        if m := re.search(r"^\s*(?:(.+?): )critical roll at its (Front Turret|Front|Rear|Left|Right|Turret|Rotor) \((.*?)\): (.*)\.", line):
            seen["critical rolls"] += 1
            target = m[1]
            total = int(re.match(r"-?\d+", m[4])[0])
            col = (VTOL_CRIT if target in tanks and tanks[target].motion == "VTOL" and "Turret" not in m[2] else CRIT)["Side" if m[2] in ("Left", "Right") else "Turret" if "Turret" in m[2] else m[2]]
            nxt = " | ".join(lines[i + 1:i + 3])
            if total <= 5:
                if "No critical hit" not in nxt:
                    bad("a critical roll of 5 or less does something (p.194)", line + " // " + nxt)
            elif c := re.search(r"CRITICAL HIT at .*?: (.*?)\.", nxt):
                want = col[min(total, 12) - 6]
                moved = "moves down" in nxt or "cannot apply" in nxt
                same = c[1].startswith(want) or (want in ("Fuel Tank",) and "Engine" in c[1]) or (want == "Ammunition" and "Weapon Destroyed" in c[1])
                seen["critical results"] += 1
                if not moved and not same:
                    bad(f"critical {total} at {m[2]} should be {want} (p.194)", nxt)
                if moved and c[1] not in " ".join(col) and not any(c[1].startswith(x) for x in col):
                    bad("moved to a result not in the column", nxt)
        if re.search(r"MISFEEDS|internal explosion damage in", line):
            target = attacker  # a weapon blew up in the vehicle that fired it
        if (m := re.match(r"\s*(.+?) (?:sets down at|is down in one piece)", line)) and m[1] in tanks:
            target = m[1]
        if target in tanks:
            t = tanks[target]
            if m := re.search(r"Crew stunned through turn (\d+)", line):
                t.stun_from = t.stun_from if turn <= t.stun else turn
                t.stun = max(t.stun, int(m[1]))
                if t.stun <= turn:
                    bad("a stun that covers no later turn (p.194)", line)
            if t.motion == "WiGE" and re.search("sets down at|is down in one piece", line):
                t.up = False
                t.cruise = 0 if "sets down" in line else t.cruise
            if "CRASHES" in line:
                target, side = who, None
            if t.motion == "WiGE" and "CRASHES" in line:
                seen["crashes"] += 1
                n = re.search(r"(\d+) hexes x (\d+) tons / 10 = (\d+)", line)
                if math.ceil(int(n[1]) * int(n[2]) / 10) != int(n[3]):
                    bad("crash damage (p.68)", line)
            if t.motion == "VTOL":
                if "Rotor hit:" in line or "One more Cruising MP" in line:
                    t.pending.append(5)
                if "CRITICAL HIT" in line and "Flight Stabilizer" in line:
                    t.steady = True
                if "CRITICAL HIT" in line and ": Pilot Hit" in line:
                    t.driver = True
                if "sets down at" in line and "cannot move for the rest" in line:
                    t.gone = True
                if "sets down at" in line or "is down in one piece" in line:
                    seen["landings"] += 1
                    t.up, t.gone, t.cruise = False, "sets down" in line, 0 if "sets down" in line else t.cruise
                if "CRASHES" in line:
                    seen["crashes"] += 1
                    n = re.search(r"(\d+) hexes x (\d+) tons / 10 = (\d+)", line)
                    if math.ceil(int(n[1]) * int(n[2]) / 10) != int(n[3]):
                        bad("crash damage (p.68)", line)
                if "cannot move for the rest of the battle" in line:
                    t.gone = True
            if m := re.search(r"CRITICAL HIT at .*?: (Driver|Commander) Hit", line):
                setattr(t, m[1].lower(), True)
            if re.search(r"skid|SKID", line) and "SKIDDING" not in setup:
                bad("skids are left out (the owner, 2026-12-22)", line)
            if m := re.search(r"skid|SKID", line):
                t.skid = True
            if t.motion == "WiGE" and re.search("sets down at|CRASHES", line):
                t.gone = t.gone or t.engine or t.cruise == 0
            if "The engine is dead" in line:
                t.engine = True
            if re.search(r"^\s*(Front|Rear|Left|Right|Turret|Front Turret|Rotor) DESTROYED!$", line.rstrip()):
                if not any("vehicle is destroyed" in x for x in lines[i:i + 5]):
                    bad("a location is gone and the vehicle fights on (p.193)", line)
        if "transfer" in line and "does not transfer" not in line and target in tanks and re.search(r"(Front|Rear|Left|Right|Turret) (to|->)", line):
            bad("damage transfers in a vehicle (p.128)", line)


SETUP_UNITS = "."


def units_at(where):
    global SETUP_UNITS
    SETUP_UNITS = where


def one(path):
    out, seen = collections.defaultdict(list), collections.Counter()
    audit(path, out, seen)
    return dict(out), seen


def main():
    global SETUP_UNITS
    args = sys.argv[1:]
    if args[0] == "--units":
        SETUP_UNITS, args = args[1], args[2:]
    out, seen = collections.defaultdict(list), collections.Counter()
    with concurrent.futures.ProcessPoolExecutor(initializer=units_at, initargs=(SETUP_UNITS,)) as pool:
        for found, checked in pool.map(one, args, chunksize=8):
            seen.update(checked)
            for k, v in found.items():
                out[k] += v
    print(f"{len(args)} battles; checked: " + ", ".join(f"{v} {k}" for k, v in seen.most_common()))
    for k, v in sorted(out.items(), key=lambda x: -len(x[1])):
        print(f"PROBLEM x{len(v)}: {k}\n    {v[0][0]} turn {v[0][1]}: {v[0][2]}")
    print("no problems" if not out else f"{len(out)} kinds of problem")
    return 1 if out else 0


if __name__ == "__main__":
    sys.exit(main())
