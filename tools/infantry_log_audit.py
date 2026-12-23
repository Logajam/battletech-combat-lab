"""tools/infantry_log_audit.py - the infantry half of `tools/vehicle_log_audit.py` (run that one): conventional platoons and battle armor.

Expectations typed from the rules, not from the engine's code: Total Warfare pp.212-222 and TO:AUE pp.129-130."""
import json
import math
import re

ROOT = __file__.rsplit("/", 2)[0]
CLUSTER = {}
for _row, _line in enumerate(re.findall(r"^    \[([\d, ]+)\], // \d+$", open(ROOT + "/engine/core/src/damage_resolution.rs").read(), re.M)[:11]):
    for _n, _hit in enumerate(_line.split(",")):
        CLUSTER[_row + 2, _n + 1] = int(_hit)
# burst-fire dice of p.217: (a name, dice of a 'Mech's or a vehicle's weapon, dice for each battle armor hit; 0.5 = half of one die)
BURST = [("heavyflamer", 6, 4), ("erflamer", 2, 2), ("firedrake", None, 3), ("bearhunter", None, 3), ("lightmachinegun", 1, .5), ("heavymachinegun", 3, 2), ("machinegun", 2, 1), ("ersmallpulse", 1, 1), ("smallpulse", 2, 2), ("smallxpulse", 2, 2), ("micropulse", 2, 2), ("personnelgauss", 2, 2), ("apgauss", 2, 2), ("flamer", 4, 3),
         ("lightrecoilless", None, 1), ("mediumrecoilless", None, 2), ("heavyrecoilless", None, 2), ("mortar", None, 1), ("automaticgrenade", None, .5), ("microgrenade", None, .5), ("heavygrenade", None, 1)]
# tons of the guns men tow, the longest name first
TONS = [("sniper", 20), ("thumpercannon", 10), ("snipercannon", 15), ("thumper", 15), ("clarrowiv", 12), ("arrowiv", 15), ("lightautocannon2", 4), ("lightautocannon5", 5), ("autocannon20", 14), ("autocannon10", 12), ("autocannon5", 8), ("autocannon2", 6),
        ("islbxac20", 14), ("islbxac10", 11), ("islbxac5", 8), ("islbxac2", 6), ("cllbxac20", 12), ("cllbxac10", 10), ("cllbxac5", 7), ("cllbxac2", 5), ("isultraac20", 15), ("isultraac10", 13), ("isultraac5", 9), ("isultraac2", 7),
        ("clultraac20", 12), ("clultraac10", 10), ("clultraac5", 7), ("clultraac2", 5), ("isrotaryac5", 10), ("isrotaryac2", 8), ("clrotaryac5", 10), ("clrotaryac2", 8), ("clprotomechac8", 5.5), ("clprotomechac4", 4.5), ("clprotomechac2", 3.5),
        ("lightgauss", 12), ("silverbullet", 15), ("issbgr", 15), ("magshot", .5), ("apgauss", .5), ("clgauss", 12), ("gauss", 15), ("hypervelocityautocannon10", 14), ("hypervelocityautocannon5", 12), ("hypervelocityautocannon2", 8), ("hvac10", 14), ("hvac5", 12), ("hvac2", 8), ("riflecannonheavy", 8), ("riflecannonmedium", 5), ("riflecannonlight", 3), ("primitiveprototypeautocannon", 8), ("lac5", 5), ("lac2", 4)]
TONS.sort(key=lambda x: -len(x[0]))
GUN = re.compile(r"(?i)autocannon|\bAC\b|AC/|gauss|thumper|sniper|arrow|rifle \(cannon|lb |ultra|rotary|HVAC|magshot|hyper")
HARD = re.compile(r"\b(woods|jungle|smoke|foliage_elev|heavy_industrial|fortified|fuel_tank)[:_]")


class Foot:
    def __init__(self, text):
        self.text = text
        tag = lambda name: (re.search(rf"<{name}>\s*([^<]*?)\s*</{name}>", text, re.I) or [None, ""])[1]
        self.suits = tag("UnitType") == "BattleArmor"
        self.men = int(tag("Trooper Count")) if self.suits else int(tag("squad_size")) * int(tag("squadn"))
        self.jump = int(tag("jumpingMP") or 0)
        self.motion = tag("motion_type")
        self.jump = self.jump or int(self.motion.lower() == "jump")
        implants = tag("augmentation").split()
        self.shunt = "artificial_pain_shunt" in implants
        self.sharp = any(x in implants for x in ("enh_mm_implants", "cyber_imp_laser"))
        # disposable weapons (TO:AUE p.116): the name, and its damage in the TM's infantry weapons table
        self.once = {"Rocket Launcher (LAW)": .53, "Rocket Launcher (V-LAW)": .48, "Pulse Laser (Dragonsbane Disposable)": .16, "InfantryGrenade": .48, "InfantryGrenadeInferno": .19}.get(tag("disposableWeapon"))
        self.thrown_away = False
        # VTOL, UMU and submarine MP: (TO:AUE pp.106, 136, 153; the file's own for suits)
        beast = self.motion.lower().replace("beast:", "").strip()
        word = "vtol" if beast in ("microlite", "microcopter", "branth") else "umu" if beast in ("submarine", "motorized scuba", "orca", "hipposaur") else beast
        self.fly = {"microlite": 6, "microcopter": 5 - int(tag("Secondary") != ""), "branth": 6}.get(beast, self.jump) if word == "vtol" else 0
        self.swim = {"submarine": 3, "motorized scuba": 2, "orca": 5, "hipposaur": 2}.get(beast, self.jump) if word == "umu" else 0
        self.walks = {"submarine": 0, "orca": 0}.get(beast, 1)
        self.depth = self.sank = 0
        self.size = {"elephant": 1, "orca": 1, "hipposaur": 2}.get(beast, 0)
        self.bite = {"coventry kangaroo": (1, 1), "branth": (2, 1), "odessan raxx": (1, 1), "tabiranth": (1, 1), "elephant": (1, 1), "orca": (2, 1), "hipposaur": (10, 4)}.get(beast)
        self.mechanized = not self.suits and self.motion.lower() in ("tracked", "wheeled", "hover", "microlite", "microcopter", "submarine")
        self.armor = [int(re.split(r"\s+", tag("armor"))[0])] * self.men if self.suits else None
        self.left = self.men
        self.hexes, self.mode, self.dead, self.moved_mp = 0, "Stationary", False, 0
        self.hex = None
        self.struck = set()
        self.half = 0
        self.burning = 0
        self.host = self.since = self.thrown = None
        self.aboard, self.outside = None, False
        self.clamps = "magneticclamp" in re.sub(r"[ -]", "", text.lower())
        self.motor = self.motion.lower() == "motorized"
        self.magnets = "clawmagnet" in text.lower()
        # field guns and artillery (TO:AUE p.123): each piece and the troopers it needs, counted off in the order of the list
        towed = [] if self.suits else [x.strip() for x in (re.search(r"(?s)<Field Guns Equipment>(.*?)</", text) or ["", ""])[1].split("\n") if x.strip() and "ammo" not in x.lower()]
        crews = [next(math.ceil(t) for k, t in TONS if k in re.sub(r"[^a-z0-9]", "", x.lower())) for x in towed]
        self.artillery = any(re.search("(?i)thumper|sniper|long ?tom|arrow", x) for x in towed)
        self.crews = [min(self.men, c if self.artillery else max(2, c)) for c in crews]

    def served(self):
        return sum(sum(self.crews[:i + 1]) <= self.left for i in range(len(self.crews)))


def tmm(hexes):
    return next((n for limit, n in ((2, 0), (4, 1), (6, 2), (9, 3), (17, 4), (24, 5)) if hexes <= limit), 6)


class Watch:
    driving = staticmethod(lambda name: False)  # is this 'Mech in its Vehicle mode? (`quadvee_log_audit` knows)

    """Fed every line of a log in order by the vehicle checker."""

    def __init__(self, feet, kind, setup, terrain, bad, seen, units):
        self.feet, self.kind, self.setup, self.terrain, self.bad, self.seen = feet, kind, setup, terrain, bad, seen
        self.attacker = self.target = self.weapon = None
        self.volley = None
        self.units = units
        self.assaults, self.declared, self.fists, self.smoke = {}, {}, {}, set()

    def tons(self, f):
        """What a unit takes of a troop space (pp.38, 40)."""
        if f.suits:
            return f.men
        return {"hover": 20, "wheeled": 24}.get(f.motion.lower(), 28) if f.mechanized else 4 if f.jump else 6 if f.motor else 3

    def carried(self, line, before, turn):
        """Passengers and riders (pp.223-228)."""
        feet, bad, seen = self.feet, self.bad, self.seen
        if (m := re.match(r"\s*Deployment: (.+?) starts (aboard|on the outside of) (.+?) \(", line)) or (m := re.match(r"\s*\[Movement\] (.+?) gets (into|on the outside of) (.+?): all", line)):
            f, c = feet[m[1]], m[3]
            seen["boardings"] += 1
            f.outside = "outside" in m[2]
            text = open(self.units + "/" + self.kind[c], errors="replace").read()
            same = [x for x in feet.values() if x.aboard == c and not x.dead and x.outside == f.outside]
            if f.aboard or f.host or m[1].split()[0] != c.split()[0]:
                bad("it is somewhere else, or on the other side", line)
            if f.outside:
                omni = re.search(r"(?im)^config:.*omni|<omni>\s*1", text)
                if not f.suits or len(same) > ("<Front Right Equipment>" in text) or not (omni or f.clamps) or re.search(r"<motion_type>\s*(VTOL|WiGE|Naval|Hydrofoil|Submarine)", text):
                    bad("battle armor, one unit, on an Omni or with clamps, and nothing that flies (pp.226-227)", line)
            else:
                space = sum(float(x) for x in re.findall(r"(?i)troopspace:([\d.]+)", text))
                mass = float((re.search(r"<tonnage>\s*([\d.]+)", text) or [0, 0])[1])
                if sum(self.tons(x) for x in same + [f]) > space or f.mechanized and mass <= 100:
                    bad(f"no room: {space} tons (p.223)", line)
            f.aboard = c
        if m := re.match(r"\s*\[Movement\] (.+?) (gets off|jumps out of) (.+?) at (\w+):", line):
            f = feet[m[1]]
            seen["dismounts"] += 1
            if f.aboard != m[3] or self.assaults.setdefault((turn, m[3], "off"), m[1]) != m[1]:
                bad("aboard that carrier, and one unit a turn (p.224)", line)
            if m[2] == "jumps out of" and not f.jump:
                bad("only a jumper leaves a flying VTOL (p.225)", line)
            f.aboard, f.thrown, f.hex, f.hexes, f.mode = None, turn, m[4], 0, "Jump" if m[2] != "gets off" else "Stationary"
        if m := re.match(r"\s*Trooper (\d) of (.+?) rides there: 1D6 (\d), the hit (strikes|misses)", line):
            seen["hits where someone rides"] += 1
            f, t = feet[m[2]], int(m[1])
            mech = self.kind.get(f.aboard, "").endswith(".mtf")
            place = {1: "Right", 2: "Left" if mech else "Right", 3: "Right" if mech else "Left", 4: "Left", 5: "Center" if mech else "Rear", 6: "Center" if mech else "Rear"}[t]
            if (int(m[3]) >= 5) != (m[4] == "strikes") or f.armor[t - 1] is None or place not in before and "rides there" not in before and "damage:" not in before:
                bad("the trooper's place on the carrier, 5 or 6 (p.227)", before + " // " + line)
            self.target = m[2]
        if m := re.match(r"\s*Trooper (\d) of (.+?) rode on the", line):
            self.target = m[2]
        if m := re.match(r"\s*(.+?) is knocked off by the fall: it", line):
            f = feet[m[1]]
            if not f.outside or not f.aboard:
                bad("it rode on nothing", line)
            f.aboard, f.thrown, f.hexes, f.mode, self.target, f.struck = None, turn, 0, "Stationary", m[1], set()
            seen["riders knocked off"] += 1
        if (m := re.match(r"\s*(\S+ \d+) inside takes the blow", line)) or (m := re.match(r"\s*(\S+ \d+) is thrown about inside", line)):
            seen["blows inside"] += 1
            self.target = m[1]
            feet[m[1]].struck = set()
            if not feet[m[1]].aboard or feet[m[1]].outside:
                bad("it is not inside", line)
        if m := re.match(r"\s*(\S+ \d+) (was aboard|rode on)\b(.*?)(?:: 1D6 (\d) - (it survives|lost)|: lost| and cannot reach)", line):
            f = feet[m[1]]
            seen["carriers lost with infantry"] += 1
            if not f.aboard:
                bad("it was aboard nothing", line)
            text = open(self.units + "/" + self.kind.get(f.aboard, ""), errors="replace").read() if f.aboard else ""
            ship = re.search(r"<motion_type>\s*(Naval|Hydrofoil|Submarine)", text)
            limit = 2 if f.outside else 1 if ship else 3 if re.search(r"<motion_type>\s*(VTOL|WiGE)", text) and not m[3].strip() else 4
            if m[4] and (int(m[4]) <= limit) != (m[5] == "it survives"):
                bad(f"1 to {limit} survives (pp.223, 228)", line)
            f.aboard, f.thrown, f.hexes, f.mode, self.target = None, turn, 0, "Stationary", m[1]
        if m := re.match(r"\s*(.+?) cannot live in", line):
            self.target = m[1]
        # a weapon behind a rider is not fired (p.226)
        if m := re.match(r"\s*\[Ranged\] (\S+ \d+) -> .*firing \[(.*?)\]", line):
            on = next((x for x in feet.values() if x.aboard == m[1] and x.outside and not x.dead), None)
            if on:
                seen["shots of a ridden unit"] += 1
                text = open(self.units + "/" + self.kind[m[1]], errors="replace").read()
                up = [t for t in range(1, on.men + 1) if on.armor[t - 1] is not None]
                if self.kind[m[1]].endswith(".mtf"):
                    hidden = {{1: "Right Torso", 2: "Left Torso", 3: "Right Torso R", 4: "Left Torso R", 5: "Center Torso R", 6: "Center Torso"}[t] for t in up}
                    places = [(x[1], y) for x in re.finditer(r"(?m)^([A-Z][A-Za-z ]+):\s*\n((?:.+\n)+)", text) for y in x[2].split("\n")]
                    free = {re.sub(r"\s*\((R|omnipod|armored|T)\)", "", y, flags=re.I).strip().lower() for p, y in places if p + (" R" if "(R)" in y else "") not in hidden}
                else:
                    hidden = {{1: "right", 2: "right", 3: "left", 4: "left"}.get(t, "rear") for t in up}
                    if "<Front Right Equipment>" in text:
                        hidden = {{1: "front right", 2: "rear right", 3: "front left", 4: "rear left"}.get(t, "rear") for x in feet.values() if x.aboard == m[1] and x.outside and not x.dead for t in range(1, x.men + 1) if x.armor[t - 1] is not None}
                    free = {re.sub(r":.*", "", y).strip().lower() for x in re.finditer(r"(?s)<([\w ]+) Equipment>(.*?)</", text) if x[1].lower() not in hidden for y in x[2].split("\n")}
                for w in re.findall(r"'([^']*)'", m[2]):
                    if w.lower() not in free:
                        bad("a weapon behind a rider is fired (p.226)", line + f" // {w} {sorted(hidden)}")
        for n, f in feet.items():
            if f.aboard and not f.dead and (re.match(r"\s*\[Ranged\] .+? -> " + re.escape(n) + ": (range|declares)", line) or re.match(r"\s*\[Ranged\] " + re.escape(n) + " -> ", line) or re.match(r"\s*\[Movement\] " + re.escape(n) + r": \S+ -> ", line)):
                bad("a passenger takes no part (p.224)", line)

    def close(self, line, before, turn):
        """Leg attacks and swarms (pp.220-223)."""
        feet, bad, seen = self.feet, self.bad, self.seen
        if m := re.match(r"\s*\[Ranged\] (.+?) -> (.+?): declares a (LEG ATTACK|SWARM)", line):
            f = feet[m[1]]
            self.declared[m[1]] = (m[2], m[3], sum(a is not None for a in f.armor) if f.suits else f.left)
            if f.mechanized:
                bad("mechanized infantry makes no such attack (p.220)", line)
            if m[2] in feet or m[3] == "LEG ATTACK" and not self.kind.get(m[2], "").endswith(".mtf"):
                bad("no target for such an attack (p.220)", line)
            if f.host or f.thrown == turn:
                bad("it clings to something, or was thrown off this turn (p.222)", line)
            if self.assaults.setdefault((turn, m[2], m[3]), m[1]) != m[1]:
                bad("one such attack a turn on a unit (p.220)", line)
            if m[3] == "SWARM" and any(x.host == m[2] and not x.dead for x in feet.values()):
                bad("it is swarmed already (p.220)", line)
        if m := re.match(r"\s*\[Ranged\] (.+?) -> (.+?): (LEG ATTACK|SWARM) needs (-?\d+) \((.*)\)\. Rolled (\d+): (HIT|MISS)", line):
            f, parts = feet[m[1]], {k: int(v) for k, v in re.findall(r"[GATOR] ([^+]*?) (-?\d+)(?= \+|$)", m[5])}
            seen["close attacks"] += 1
            if self.declared.get(m[1], (0, 0))[:2] != (m[2], m[3]):
                bad("rolled but not declared", line)
            if sum(parts.values()) != int(m[4]) or (int(m[6]) >= int(m[4])) != (m[7] == "HIT"):
                bad("the parts do not add up", line)
            n = sum(a is not None for a in f.armor) if f.suits else f.left
            if m[3] == "LEG ATTACK":
                want = {1: 7, 2: 5, 3: 2}.get(n, 0) if f.suits else next(x for least, x in ((22, 0), (16, 2), (10, 5), (5, 7), (0, 99)) if n >= least)
            else:
                want = (2 if n >= 4 else 5) if f.suits else next(x for least, x in ((22, 2), (16, 5), (0, 99)) if n >= least)
            if parts.pop("troopers in the attack", 0) != want:
                bad(f"{n} troopers: {want} (p.221)", line)
            skill = parts.pop("anti-'Mech skill", 0)
            if skill not in ((4, 5) if f.suits else (5, 6, 8)):
                bad(f"an anti-'Mech skill of {skill} (p.40)", line)
            vehicle = self.driving(m[2]) or not self.kind.get(m[2], "").endswith(".mtf")  # (a QuadVee on its tracks: IO p.134)
            fixed = {"target is immobile": -4, "target is prone": -2, "IndustrialMech": -1, "magnetic claws": -1, "target is a vehicle": -2}
            for k, v in parts.items():
                if k in fixed and v != fixed[k] or k in ("magnetic claws", "target is a vehicle") and m[3] != "SWARM" or k not in fixed and k not in ("target's movement", "terrain in the hex"):
                    bad(f"no such modifier: {k} {v} (p.221)", line)
            if m[3] == "SWARM" and (vehicle != ("target is a vehicle" in parts) or f.magnets != ("magnetic claws" in parts)):
                bad("-2 against a vehicle, -1 for magnetic claws (p.221)", line)
        if m := re.match(r"\s*(.+?) swarms (.+?): it has a hold", line):
            feet[m[1]].host, feet[m[1]].since = m[2], turn
        if m := re.match(r"\s*The leg attack hits .*'s (.*) for (\d+), and rolls", line):
            seen["leg attacks that hit"] += 1
            if "Leg" not in m[1] or not 4 <= int(m[2]) <= 6:
                bad("4 to 6 points on a leg (p.220)", line)
        if m := re.match(r"\s*\[Ranged\] (.+?) -> (.+?): the SWARM does (\d+)", line):
            seen["turns of swarm damage"] += 1
            if feet[m[1]].host != m[2] or feet[m[1]].since >= turn:
                bad("a swarm does damage from the turn after it caught hold (p.223)", line)
            self.swarm = [int(m[3]), 0, feet[m[1]].suits]
        if m := re.match(r"\s*Swarm location roll (\d+): (.+?)( \(rear\))? for (\d+)\.", line):
            biped = {2: "Head", 3: "Center Torso (rear)", 4: "Right Torso (rear)", 5: "Right Torso", 6: "Right Arm", 7: "Center Torso", 8: "Left Arm", 9: "Left Torso", 10: "Left Torso (rear)", 11: "Center Torso (rear)", 12: "Head"}
            quad = {2: "Head", 3: "Right Torso", 4: "Center Torso (rear)", 5: "Right Torso (rear)", 6: "Right Torso", 7: "Center Torso", 8: "Left Torso", 9: "Left Torso (rear)", 10: "Center Torso (rear)", 11: "Left Torso", 12: "Head"}
            if m[2] + (m[3] or "") not in (biped[int(m[1])], quad[int(m[1])]):
                bad("the swarm table (p.222)", line)
            if int(m[4]) > 2 and not self.swarm[2] or self.swarm[2] and int(m[4]) != self.swarm[0]:
                bad("a platoon's damage in twos, battle armor's in one (p.223)", line)
        if m := re.match(r"\s*\[Physical\] (.+?) sweeps at (.+?) with its (.+?): needs (\d+)\. Rolled (\d+): (OFF|MISS)", line):
            seen["sweeps at a swarm"] += 1
            arms = self.fists.setdefault((turn, m[1]), [])
            if m[3] in arms or (int(m[5]) >= int(m[4])) != (m[6] == "OFF"):
                bad("one roll an arm (p.221)", line)
            arms.append(m[3])
            if feet[m[2]].host != m[1] and len(arms) == 1:
                bad("nothing clings to it", line)
        if m := re.match(r"\s*(.+?) is (thrown off|shaken off|knocked off by the fall|left without its host) and lies in (\w+)", line):
            f = feet[m[1]]
            seen["swarms ended"] += 1
            if not f.host:
                bad("it clung to nothing", line)
            f.host, f.thrown, f.hex, f.hexes, f.mode = None, turn, m[3], 0, "Stationary"
            self.target, f.struck = m[1], set()
        if (m := re.match(r"\s*(.+?) clings to it: 1D6 (\d), the hit (misses|strikes)", line)):
            seen["hits on a swarmed unit"] += 1
            if (int(m[2]) >= 5) != (m[3] == "strikes") or not feet[m[1]].host:
                bad("5 or 6 strikes the infantry (p.223)", line)
            if m[3] == "strikes":
                self.target, self.shared = m[1], re.search(r"\d+", before)
        if (m := re.match(r"\s*Every trooper of (.+?) takes", line)) or (m := re.match(r"\s*(.+?) goes under with", line)):
            self.target = m[1]
        for n, f in feet.items():
            if f.host and re.match(r"\s*\[Ranged\] .+? -> " + re.escape(n) + ": range", line):
                bad("fire at infantry that clings to a unit (p.220)", line)
            if (f.host or f.thrown == turn) and re.match(r"\s*\[Ranged\] " + re.escape(n) + " -> .*: range", line):
                bad("it clings to a unit or was thrown off: no fire (pp.220, 222)", line)
            if (f.host or f.thrown == turn) and re.match(r"\s*\[Movement\] " + re.escape(n) + r": \S+ -> ", line):
                bad("it clings to a unit or was thrown off: no move (p.222)", line)

    def open_ground(self, f):
        """Ground that gives no to-hit modifier (p.216)."""
        if (f.hex or "").endswith("i"):
            return False  # inside a building (HYBRID_BUILDINGS)
        return bool(f.fly) or f.hex not in self.smoke and not HARD.search(self.terrain(self.setup, f.hex) if f.hex else "")

    def line(self, i, line, lines, turn):
        feet, bad, seen = self.feet, self.bad, self.seen
        # a building's walls (HYBRID_BUILDINGS; TW p.172 from outside, p.175 from inside it), halves up
        if m := re.match(r"\s*(.+?) is inside a building: (\d+)% of the damage gets through \(TW p.(\d+)\)", line):
            self.share = int(m[2]) / 100
            if self.share not in ((.75, .5, .25, 0) if m[3] == "172" else (1, .75, .5)):
                bad("no such share for a building's walls", line)
            return
        if (m := re.match(r"\s*\[Movement\] (.+?) goes (?:up|down) to (.+?) of the .+? in (\d{4}) ", line)) and m[1] in feet:
            feet[m[1]].hex = m[3] + ("" if m[2] == "the roof" else "i")
            seen["floors changed"] += 1
        if m := re.match(r"\s*(\d+)(?: of (\d+))? gets through the walls", line):
            whole = int(m[2] or re.findall(r"(?:troopers hit|one infantry weapon) for (\d+)", lines[i - 1])[-1])
            seen["shares through a wall"] += 1
            if int(m[1]) != math.floor(whole * self.share + .5):
                bad(f"{whole} x {self.share} through the walls", line)
            self.walled = int(m[1])
            lines[i] = lines[i - 1]  # what caused the loss stays the line before it
            return
        if m := re.match(r"\s*(\d+) damage in all, (\d+) through the walls", line):
            seen["shares through a wall"] += 1
            if int(m[2]) != math.floor(int(m[1]) * self.share + .5):
                bad(f"{m[1]} x {self.share} through the walls", line)
            return
        if m := re.match(r"\s*Pain shunts: half of (\d+), rounded down \(IO p.77\)", line):
            self.numb = int(m[1])
            seen["pain shunts"] += 1
            if self.target not in feet or not feet[self.target].shunt or not re.search("(?i)flamer|plasma|firedrake", self.weapon + lines[i - 1]):
                bad("half the losses only to flamers, plasma and Firedrakes, and only with pain shunts (IO p.77)", line)
            lines[i] = lines[i - 1]  # what caused the loss stays the line before it
            return
        if m := re.match(r"\s*Heavy smoke fills (\w+) \(from .+ HVAC", line):
            self.smoke.add(m[1])
        if m := re.match(r"\s*\[End\] The smoke at (\w+) clears", line):
            self.smoke.discard(m[1])
        who = next((n for n in sorted(feet, key=len, reverse=True) if re.match(r"\s*(\[[^\]]+\] )?" + re.escape(n) + r"\b(?! \d)", line)), None)
        if who:
            if re.search(r"\[Heat\]|PSR (?!0\.00)|\bfalls\b(?! \d+ levels)|stands up|torso|Consciousness|Motive|critical|breach|turns? to face| twist", line) and "[Movement select]" not in line:
                bad("a line that is not infantry's", line)
            if feet[who].dead and re.match(r"\s*\[(Movement|Ranged|Physical)\]", line) and "firing nothing" not in line:
                bad("a dead infantry unit acts", line)
        if m := re.match(r"\s*\[Movement\] (.+?): (.+?) -> (\w+)( \S+)?, (.+?) \((\d+) MP, (\d+) hexes; (\d+) (?:on foot / (\d+) jumping|(in the air|in the water))\)", line):
            f = feet[m[1]]
            seen["infantry moves"] += 1
            f.hex, f.mode, f.moved_mp, f.hexes = m[3], m[5], int(m[6]), int(m[7])
            deep = max([int(x) for x in re.findall(r"\bwater:(\d+)", self.terrain(self.setup, f.hex))] or [0])
            if m[10]:
                seen["infantry moves " + m[10]] += 1
                if int(m[8]) != (f.fly if m[10] == "in the air" else f.swim) or f.moved_mp > int(m[8]) or f.moved_mp < f.hexes + f.sank:
                    bad(f"1 MP a hex and a level, of {f.fly} in the air or {f.swim} in the water (TW pp.54, 56)", line)
                if m[10] == "in the water" and f.hexes and not deep > f.depth:
                    bad(f"swims at Depth {f.depth} in {deep}", line)
                f.sank = 0
                return
            if f.fly:
                bad("a flyer on foot (the stub keeps it in the air)", line)
            if m[4]:
                bad("infantry has no facing (p.214)", line)
            if f.mode not in ("Stationary", "Move", "Jump"):
                bad("a mode of movement that infantry has not", line)
            if f.mode == "Jump":
                seen["infantry jumps"] += 1
                if f.hexes > int(m[9]) or not f.hexes:
                    bad(f"jumped further than {f.jump} MP, or nowhere", line)
            elif f.artillery and f.served() and f.hexes > 1:
                bad("a platoon with an artillery piece has 1 MP (TO:AUE p.123)", line)
            elif f.moved_mp > max(1, int(m[8])) and f.hexes > 1:
                bad("walked further than its MP", line)
            ground = self.terrain(self.setup, f.hex)
            if f.hexes and (w := re.search(r"\bwater:(\d)", ground)) and int(w[1]) >= 1 and not re.search("bridge|ice", ground) and not (self.feet[m[1]].motion.lower() == "hover"):
                bad("infantry in water (p.52)", line)
        elif (m := re.match(r"\s*\[Movement\] (.+?): .*(?:skips movement|no legal move|stays)", line)) and m[1] in feet:
            feet[m[1]].hexes, feet[m[1]].mode, feet[m[1]].moved_mp = 0, "Stationary", 0
        if (m := re.match(r"\s*\[Movement\] (.+?): (surfaces|(?:dives|rises) to Depth (\d+)) \((\d+) MP; TW p.56", line)) and m[1] in feet:
            f, d = feet[m[1]], int(m[3] or 0)
            seen["infantry's changes of depth"] += 1
            if not f.swim or abs(d - f.depth) != int(m[4]):
                bad("1 MP a level, swimmers only (p.56)", line)
            f.depth, f.sank = d, int(m[4])
        if (m := re.match(r"\s*\[Movement\] (.+?) (goes into the water|comes ashore)\.", line)) and m[1] in feet:
            seen["in and out of the water"] += 1
            if not feet[m[1]].swim or feet[m[1]].depth:
                bad("only swimmers, and at the surface", line)
        if m := re.match(r"\s*The (\w[\w ]*)s add (?:(\d+)D6: )?(\d+) \(TO:AUE p.108\)", line):
            seen["beasts' own damage"] += 1
            dice, points = feet[self.attacker].bite
            if m[2] and (int(m[2]) != dice or not dice <= int(m[3]) <= 6 * dice) or not m[2] and int(m[3]) != points or bool(m[2]) != (self.target in feet and not feet[self.target].suits):
                bad(f"{dice}D6 against platoons, {points} against the rest (TO:AUE p.106)", line)
            self.beast = int(m[3])
            if self.volley:
                self.volley += self.beast
        if m := re.match(r"\s*\[Ranged\] (.+?) -> (.+?): range (\d+), base TN (-?\d+) \((.*?)\); firing (.*)", line):
            a, t, parts = m[1], m[2], m[5]
            self.attacker, self.target = a, t
            if a in feet:
                f = feet[a]
                seen["infantry declarations"] += 1
                if f.depth:
                    seen["infantry's shots from under water"] += 1
                if re.search(r"A you", parts):
                    bad("infantry has no attacker movement modifier (p.214)", line)
                if "weapon heat" in line:
                    bad("infantry counts heat", line)
                shots = re.findall(r"'([^']*)'", m[6])
                if not f.suits and len(shots) > 1 and not f.crews:
                    bad("a platoon makes one attack (p.215)", line)
                if f.crews and (guns := [x for x in shots if GUN.search(x)]):
                    seen["shots of field guns"] += len(guns)
                    if len(guns) != len(shots):
                        bad("field guns and the men's own weapons in one turn (TO:AUE p.123)", line)
                    if f.hexes or f.moved_mp or m[3] == "0":
                        bad("a field gun fires after its platoon moved, or into its own hex (TO:AUE p.123)", line)
                    if len(guns) > f.served():
                        bad(f"{f.left} men serve {f.served()} guns (TO:AUE p.123)", line)
            self.relief = t in feet and feet[t].suits and a in feet
            if t in feet:
                f = feet[t]
                seen["shots at infantry"] += 1
                want = tmm(f.hexes) + (f.mode == "Jump") + f.suits + bool(f.fly) - f.size
                got = sum(int(x) for x in re.findall(r"T target's movement (-?\d+)", parts))
                if want != got:
                    bad(f"infantry's movement modifier {got}, should be {want} (battle armor +1 for all but infantry, p.219)", line)
                if "is prone" in parts:
                    bad("infantry cannot be prone", line)
                if "partial cover" in parts:
                    bad("infantry has partial cover (the owner, 2026-12-22: only a standing 'Mech)", line)
        if re.match(r"\s+(?!\[)\S.*: needs \d+ \(G gunnery", line) and getattr(self, "relief", None) is not None and self.relief != ("infantry against battle armor -1" in line):
            bad("the +1 for battle armor is not for infantry's own shots (p.219)", line)
        if m := re.match(r"\s*\[Resolve\] (.+?) -> (.+?): (.*)", line):
            self.attacker, self.target, self.weapon = m[1], m[2], m[3]
            for f in feet.values():
                f.struck = set()
        if m := re.match(r"\s*\[Physical\] (.+?) -> (.+?): (.+?) needs", line):
            self.attacker, self.target = m[1], m[2]
            if m[1] in feet:
                bad("infantry makes a physical attack (p.144)", line)
            if m[2] in feet:
                seen["physical attacks on infantry"] += 1
                if re.search("push|charge", m[3].lower()):
                    bad("infantry pushed or charged (p.148)", line)
                if "kick" in m[3].lower() and "at infantry 3" not in line and "infantry +3" not in line:
                    bad("a kick at infantry is 3 harder (p.144)", line)
        if m := re.match(r"\s*(\S.*?) (?:\(.*?\) )?hits (.+?) for (\d+)\.$", line):
            if m[2] in feet:
                self.target, self.weapon = m[2], "blow"
                feet[m[2]].struck = set()
        self.carried(line, lines[i - 1], turn)
        self.close(line, lines[i - 1] if i else "", turn)
        # ---- a volley
        if m := re.match(r"\s*(.+?) hit: (.*?) -> (\d+) of (\d+) (troopers hit for (\d+)|suits hit for (\d+) each|missiles connect)", line):
            hits, of = int(m[3]), int(m[4])
            rolls = re.findall(r"cluster roll (\d+)(?: ([+-]\d+))? on the (\d+)-column", m[2])
            if "anti-missile" not in m[2]:
                seen["infantry cluster rolls"] += 1
                columns = sum(int(c) for _, _, c in rolls)
                want = sum(CLUSTER[max(2, min(12, int(r) + int(x or 0))), int(c)] for r, x, c in rolls) + (of - columns)
                if want != hits or of - columns not in (0, 1):
                    bad(f"the Cluster Hits Table gives {want}", line)
            f = feet.get(self.attacker)
            if f and f.once and re.search(r"LAW|Dragonsbane|^\s*Grenade \((Non-)?Incendiary", m[1]):
                seen["disposable weapons"] += 1
                if f.thrown_away:
                    bad("disposable weapons fire once a battle (TO:AUE p.116)", line)
                f.thrown_away = True
                if int(m[6]) != math.floor(3 * f.once * hits + .5 + 1e-9):
                    bad(f"three times {f.once} for each of {hits} (TO:AUE p.116)", line)
            if f and f.suits and of % max(1, f.men) and "suits" in m[5] and of > f.men:
                bad("more suits fire than there are", line)
            if m[6] and self.target not in feet and int(m[6]) > 0:
                self.volley = int(m[6])
        if m := re.search(r"Group (\d+)/(\d+):", line):
            if self.volley:
                if int(m[2]) != math.ceil(self.volley / 2):
                    bad("a platoon's damage lands in 2-point groups (p.215)", line)
                self.volley = None
        # ---- conventional losses
        if (m := re.match(r"\s*(.+?): (.*?)(, x2 in the open)?(?:, / ([\d.]+) for its armor)?(, x2 mechanized|, two a mechanized trooper)? \(TW pp\.215-217\)\.", line)) and m[1] in feet:
            f, said = feet[m[1]], m[2]
            seen["losses worked out"] += 1
            if "infernos" in said:
                n = 3 * int(re.search(r"-> (\d+) missiles", lines[i - 1])[1])
            else:
                if "inside" in lines[i - 1]:
                    if m[3]:
                        bad("nobody is in the open inside a carrier (p.194)", line)
                elif (c := re.search(r"1D6 (\d) -> (\d)", lines[i - 1])) and c[1] != c[2]:
                    pass  # a B-Pod's bystanders: a share of the die, whatever the ground (the owner's ruling, plan 6k)
                elif said == "a taser kills one trooper":
                    if m[3]:
                        bad("a taser takes one trooper, whatever the ground (TO:AUE p.157)", line)
                elif bool(m[3]) != self.open_ground(f):
                    bad("doubled in the open and nowhere else (p.216)", line + " // " + self.terrain(self.setup, f.hex or ""))
                if c := re.match(r"(?:(\d+) x )?(\d+) damage / (\d+)(?: \+ (\d))?$", said):
                    times, d, by, more = int(c[1] or 1), int(c[2]), int(c[3]), int(c[4] or 0)
                    n = (math.ceil(d / by) + more) * times
                    self.walled = None
                    self.kind_of_weapon(by, more, d, lines[i - 1], line)
                elif c := re.match(r"(\d+) area-effect damage x 2", said):
                    n = 2 * int(c[1])
                elif c := re.match(r"burst fire, (\d+)D6 = (\d+)", said):
                    n = int(c[2])
                    if not int(c[1]) <= n <= 6 * int(c[1]):
                        bad("dice", line)
                    self.dice(int(c[1]), lines[i - 1], line)
                elif c := re.match(r"burst fire, (\d+) x half of 1D6 = (\d+)", said):
                    n = int(c[2])
                    self.dice(.5 * int(c[1]), lines[i - 1], line)
                elif said == "infantry fire":
                    back = " ".join(lines[i - 3:i])
                    n = int(re.findall(r"(?:troopers hit|one infantry weapon) for (\d+)", back)[-1]) + int((re.search(r"1D6 (\d) more", lines[i - 1]) or [0, 0])[1]) + int((re.search(r" add \d+D6: (\d+) \(TO:AUE p.108", back) or [0, 0])[1])
                    if (w := getattr(self, "walled", None)) is not None:
                        n, self.walled = w + int((re.search(r"1D6 (\d) more", lines[i - 1]) or [0, 0])[1]), None
                elif c := re.match(r"(\d+) damage(?:, as from infantry| of a frenzy| of a thrash)$", said):
                    n = int(c[1])
                elif said == "a taser kills one trooper":
                    n = 1
                elif said in ("as from infantry", "B-Pod", "A-Pod"):
                    self.expect_loss = None
                    return
                elif said == "plasma":
                    c = re.search(r"hit: (?:(\d+) \+ )?\dD6 \((\d+)\)", lines[i - 1])
                    n = int(c[1] or 0) + int(c[2])
                elif c := re.match(r"plasma, (\d+) x 2 \+ (\d+)D6 = (\d+)$", said):  # a man-portable rifle of battle armor
                    n = int(c[3])
                    if c[1] != c[2] or not 3 * int(c[1]) <= n <= 8 * int(c[1]):
                        bad("dice", line)
                else:
                    bad("a loss nobody explained", line)
                    return
                numb, self.numb = getattr(self, "numb", None), None
                if f.shunt and "burst" not in said and numb is None and re.search("(?i)flamer|plasma|firedrake", self.weapon or "") and "infernos" not in said:
                    bad("pain shunts halve what fire does (IO p.77)", line)
                if numb is not None:
                    if numb != n:
                        bad(f"half of {n}, not of {numb}", line)
                    n //= 2
                n = math.ceil(n * (2 if m[3] else 1) / float(m[4] or 1) - 1e-9)
                few = "infantry" in said or "frenzy" in said or "thrash" in said or "burst" in said or "plasma" in said
                if f.mechanized != bool(m[5]) or m[5] and few != ("two a" in m[5]):
                    bad("mechanized: twice the troopers, or two points a trooper for infantry and burst fire (p.217)", line)
                if f.mechanized and few:
                    points = n + f.half
                    n, f.half = points // 2, points % 2
                elif f.mechanized:
                    n *= 2
            self.expect_loss = (m[1], min(n, f.left))
        if (m := re.match(r"\s*(.+?) loses (\d+) troopers?: (\d+) left", line)) and m[1] in feet:
            f = feet[m[1]]
            want, self.expect_loss = getattr(self, "expect_loss", None), None
            if want and want != (m[1], int(m[2])):
                bad(f"should lose {want[1]}", lines[i - 1] + " // " + line)
            if f.left - int(m[2]) != int(m[3]):
                bad("troopers do not add up", line)
            f.left = int(m[3])
            f.dead = f.left == 0
        # ---- suits
        if (m := re.match(r"\s*(.+?): \d+ groups of 5", line)) and m[1] in feet:
            feet[m[1]].struck = set()  # a pod's blast starts afresh
        if (m := re.match(r"\s*(?:.*: )?trooper (\d) of (.+?) is hit", line)) and m[2] in feet:
            f, n = feet[m[2]], int(m[1])
            seen["suits struck"] += 1
            self.target = m[2]
            if f.armor[n - 1] is None:
                bad("a dead trooper is hit (p.219)", line)
            if n in f.struck and len(f.struck) < sum(a is not None for a in f.armor):
                bad("a trooper is hit twice while others are not (p.219)", line)
            f.struck.add(n)
        if (m := re.match(r"\s*(?:\[Artillery\] |\[Movement\] )?(.+?) (?:is in the impact|is next to|takes \d+ area|falls \d+ levels)", line)) and m[1] in feet:
            self.target = m[1]
        # battle armor tasers (TO:AUE pp.157-158)
        if (m := re.match(r"\s*Taser effect roll (\d+) \(needs 9\): (?:a suit of (.+?) shuts down|no effect on (.+?) \()", line)):
            seen["tasers on battle armor"] += 1
            self.target = m[2] or m[3]
            if (int(m[1]) >= 9) != bool(m[2]):
                bad("a taser stops a suit on 9 and more (TO:AUE p.158)", line)
        if (m := re.match(r"\s*Taser effect roll (\d+) \(shutdown needs (\d+)\): interference - \+(\d)", line)) and int(m[3]) == 1:
            seen["battle armor taser effects"] += 1
            if int(m[2]) not in (11, 12) or int(m[1]) >= int(m[2]):
                bad("a battle armor taser shuts down on 12, or 11 for all but BattleMechs (TO:AUE p.158)", line)
        if (m := re.match(r"\s*Taser feedback roll (\d+): (?:\+1 to (.+?)'s attacks|its capacitor explodes, trooper (\d) of (.+?) is out)", line)):
            seen["taser feedback"] += 1
            self.target = m[4]
            if (int(m[1]) >= 7) != bool(m[2]):
                bad("feedback of a taser: 7 and more shakes the squad, less burns the suit out (TO:AUE p.158)", line)
        if (m := re.match(r"\s*Trooper (\d) takes (\d+) damage: (killed|(\d+) armor left)", line)) and self.target in feet:
            f, n = feet[self.target], int(m[1])
            if f.armor[n - 1] is None:
                bad("a dead trooper takes damage", line)
                return
            left = f.armor[n - 1] - int(m[2])
            if (left < 0) != (m[3] == "killed") or left >= 0 and left != int(m[4]):
                bad(f"{left} armor should be left", line)
            f.armor[n - 1] = left if left >= 0 else None
        if (m := re.match(r"\s*-- end of turn \d+: (.+?) @ (\S+): (\d+)/(\d+) troopers(?: at elevation \d+| under water, Depth \d+)?(?: armor (\S+))?(.*)", line)) and m[1] in feet:
            f = feet[m[1]]
            up = sum(a is not None for a in f.armor) if f.suits else f.left
            f.hex = m[2] if m[2] != "-" else f.hex
            if int(m[4]) != f.men or int(m[3]) != up:
                bad(f"{up} of {f.men} troopers should be alive", line)
            if f.suits and [str(a) if a is not None else "dead" for a in f.armor] != m[5].split("/"):
                bad(f"armor should be {f.armor}", line)
            f.dead = f.dead or "DESTROYED" in m[6]
            if m[2] != "-" and (up == 0) != ("DESTROYED" in m[6]):
                bad("destroyed when the last trooper is, and not before", line)

    def name(self):
        return re.sub(r"[^a-z0-9]", "", (self.weapon or "").lower())

    def dice(self, n, before, line):
        """p.217, a hit of the weapon named in the line before."""
        w = re.sub(r"[^a-z0-9]", "", before.split(" hit")[0].lower())
        w = re.sub("(light|heavy)mg", r"\1machinegun", re.sub("(machinegun|grenadelauncher|recoillessrifle)(light|medium|heavy|micro)", r"\2\1", w))
        w = re.sub("^(is|cl)([lh]?)mga$", lambda m: {"l": "light", "h": "heavy", "": ""}[m[2]] + "machinegunarray", w)
        suits = self.attacker in self.feet and self.feet[self.attacker].suits
        for key, big, small in BURST:
            if key in w or key == "machinegun" and re.search("(^|is|cl)mg", w):
                want = small if suits else big
                hits = int((re.search(r"-> (\d+) of", before) or [0, 1])[1])
                if "array" in w or "mga" in w:
                    hits = int((re.search(r"(\d+) guns", before) or [0, 0])[1]) or n / want
                self.seen["burst-fire dice"] += 1
                if n != want * hits:
                    self.bad(f"should be {want * hits} dice (p.217)", before + " // " + line)
                return
        self.bad("burst fire of a weapon that has none (p.217)", before + " // " + line)

    def kind_of_weapon(self, by, more, damage, before, line):
        if self.weapon == "blow" or "hits" in before or re.search(r"Charge|DFA|falls", before):
            want = (10, 0)
        else:
            w = re.sub(r"[^a-z0-9/]", "", before.split(" hit")[0].lower())
            if "antimissile" not in w and re.search(r"^(is|cl)?(advanced|streak|art|mml|er|enhanced|extended)*(lrm|srm|mrm|atm|iatm|rocket|rl|mml|nlrm|thunderbolt)|missile|torpedo|lrt|srt|mechmortar", w):
                want = (5, 0)
            elif "pulse" in w and not re.search("small|micro", w):
                want = (10, 2)
            elif re.search("hag|silverbullet|sbgr", w) or re.search("lbx|ultra|rotary|rac|uac", w) and more:
                want = (10, 1)
            else:
                want = (10, 0)
        self.seen["weapon classes against infantry"] += 1
        if (by, more) != want:
            self.bad(f"should be damage / {want[0]} + {want[1]} (p.216)", before + " // " + line)
