"""tools/proto_log_audit.py - the ProtoMech part of `tools/vehicle_log_audit.py` (run that one).

It keeps its own record sheet for every ProtoMech, filled in from the unit file, and follows each log line on it. Expectations typed from the rules,
not from the engine's code: Total Warfare pp.184-187 and 258, Interstellar Operations pp.100-101, the Battle Armor pages for the frenzy."""
import math
import re

# p.185: roll -> place; None = a near miss
HIT = {2: "Main Gun", 3: None, 4: "Right Arm", 5: "Legs", 6: "Torso", 7: "Torso", 8: "Torso", 9: "Legs", 10: "Left Arm", 11: None, 12: "Head"}
SPECIAL = {2: "Main Gun", 3: "Legs", 4: "Legs", 5: "Right Arm", 6: "Torso", 7: "Torso", 8: "Torso", 9: "Left Arm", 10: "Legs", 11: "Legs", 12: "Head"}
BOXES = {"Head": 2, "Torso": 3, "Right Arm": 2, "Left Arm": 2, "Legs": 3}
PLACES = ["Head", "Torso", "Right Arm", "Left Arm", "Legs", "Main Gun"]


class Sheet:
    def __init__(self, text):
        tag = lambda name: (re.search(rf"<{name}>\s*([^<]*?)\s*</{name}>", text, re.I) or [None, ""])[1]
        self.walk = int(tag("cruiseMP"))
        self.quad = tag("motion_type").lower() == "quad"
        self.tons = int(float(tag("tonnage")))
        self.has_gun = bool(re.search(r"<Main Gun Equipment>\s*[A-Za-z]", text))
        gear = re.sub(r"[ -]", "", " ".join(re.findall(r"Equipment>(.*?)</", text, re.S)).lower())
        self.booster, self.melee = "myomerbooster" in gear, "quadmelee" in gear
        self.crossed = dict.fromkeys(BOXES, 0)
        self.gone = set()
        self.pilot = 0
        self.hurt = False  # the attack being resolved has crossed a box off
        self.dead = self.lost = False
        self.mode, self.hexes = "Stationary", 0
        self.point = None
        self.fired = set()
        self.place = {}  # weapon name -> the places that hold one
        self.weapons = {}
        for place in PLACES + ["Body"]:
            for w in tag(place + " Equipment").splitlines():
                name = re.sub(r"[^a-z0-9]", "", re.sub(r"\(.*?\)|:.*", "", w.lower()))
                if name:
                    self.place.setdefault(name, set()).add(place)

    def walk_now(self):
        n = self.crossed["Legs"]
        return [self.walk, self.walk - 1, math.ceil(self.walk / 2), 0][min(n, 3)]  # each box's own effect, off the MP it was built with

    def place_for(self, roll, special):
        p = (SPECIAL if special else HIT)[roll]
        if p == "Main Gun" and not self.has_gun:
            return "Torso"
        return "Legs" if self.quad and p in ("Right Arm", "Left Arm") else p


class Watch:
    def __init__(self, sheets, bad, seen, order):
        self.sheets, self.bad, self.seen, self.order = sheets, bad, seen, order
        self.target = self.place = self.last = None
        self.resolving = None
        points = {}
        for n in order:
            if n in sheets:
                side = n.split()[0]
                points[side] = points.get(side, 0) + 1
                sheets[n].point = (side, (points[side] - 1) // 5)
        self.moved, self.moving = {}, None

    def new_attack(self, target):
        self.settle()
        self.target, self.place = target, None

    def settle(self):
        """The attack is over: it must have cost the pilot a point if it crossed a shaded box off."""
        for s in self.sheets.values():
            s.hurt = False

    def line(self, i, line, lines, turn):
        S, bad, seen = self.sheets, self.bad, self.seen
        if not S:
            return
        if m := re.match(r"\s*\[Resolve\] (.+?) -> (.+?): (.+)", line):
            self.new_attack(m[2])
            return
        if m := re.match(r"\s*\[Ranged\] .+? -> (.+?): the SWARM does", line):
            self.new_attack(m[1])
        if "HAZARD" in line:
            self.target = self.place = None
        if (m := re.match(r"\s*\[Physical\] (.+?) -> (.+?): (\S+)", line)):
            self.new_attack(m[2])
            if m[1] in S:
                seen["frenzy attacks"] += 1
                if m[3] != "frenzy":
                    bad("a ProtoMech's only physical attack is a frenzy (TW p.187)", line)
                else:
                    self.frenzy(S[m[1]], m[1], m[2], line)
            elif m[2] in S and re.search(r"charge|swarm|leg attack", m[3], re.I):
                bad("a ProtoMech cannot be charged, swarmed or leg-attacked (TW pp.187, 220)", line)
        if m := re.match(r"\s*(.+?) hits (.+?) for \d+", line):
            self.new_attack(m[2])
        if (m := re.match(r"\s*(.+?)(?: enters \S+: |: entered | is next to the impact|is \d+ hex\S* from the impact|is in the impact hex|: landed in |: starts its Movement Phase in )", line)) or (m := re.match(r"\s*(.+?) (?:drops \d+ level|falls)", line)):
            self.new_attack(m[1])
        if "Fall cluster" in line or "IMPACT" in line:
            self.target = self.place = None
        if "Torso DESTROYED!" in line and self.target in S and "Left" not in line and "Right" not in line:
            S[self.target].lost = True
        # ---- movement
        if m := re.match(r"\s*\[Movement\] ([A-Z]\w* \d+): ", line):
            self.move_order(m[1], line)
        if (m := re.match(r"\s*\[Movement\] (.+?): (.+?) -> (\S+) (\S+), (Walk|Run|Jump|Stand Still) \((\d+) MP, (\d+) hexes; walk (\d+) / run (\d+) / jump (\d+)\)", line)) and m[1] in S:
            s, mode, mp, hexes, walk, run, jump = S[m[1]], m[5], int(m[6]), int(m[7]), int(m[8]), int(m[9]), int(m[10])
            seen["ProtoMech moves"] += 1
            s.mode, s.hexes = mode, hexes
            if walk != s.walk_now():
                bad(f"Walking MP should be {s.walk_now()} (TW p.186)", line)
            if run != (walk * 2 if s.booster else math.ceil(walk * 1.5)):
                bad("Running MP is Walking x 1.5 rounded up, x 2 with a Myomer Booster (TW p.187)", line)
            if mode == "Walk" and mp > walk or mode == "Run" and mp > run or mode == "Jump" and hexes > jump:
                bad("moved further than its MP", line)
            if s.booster and mode == "Run" and mp > math.ceil(walk * 1.5):
                seen["Myomer Booster moves"] += 1
                if "used its Myomer Booster" not in " ".join(lines[i + 1:i + 12]):
                    bad("no Myomer Booster roll (TW p.187)", line)
        if (m := re.match(r"\s*\[Movement\] (.+?): used its Myomer Booster - 2D6 (\d+): (.*)", line)) and m[1] in S:
            seen["Myomer Booster rolls"] += 1
            if (int(m[2]) == 2) != ("1 point" in m[3]):
                bad("the Myomer Booster hurts on a 2 (TW p.187)", line)
            S[m[1]].pilot += int(m[2]) == 2
        if (m := re.match(r"\s*\[Movement\] (.+?): drags itself round", line)) and m[1] in S:
            seen["legless turns"] += 1
            if S[m[1]].crossed["Legs"] < 3 or {"Right Arm", "Left Arm"} <= S[m[1]].gone:
                bad("only a legless ProtoMech with an arm drags itself round (TW p.186)", line)
        who = re.match(r"\s*(?:\[[^\]]+\] )?([A-Z]\w* \d+)\b", line)
        if who and who[1] in S:
            if re.search(r"\[Heat\]|PSR trigger|stands up|\bprone\b|Consciousness.*heat", line) and " -> " not in line:
                bad("a 'Mech-only line for a ProtoMech", line)
            if S[who[1]].dead and re.match(r"\s*\[(Movement|Ranged|Physical)\]", line) and "Firing order" not in line:
                bad("a destroyed ProtoMech acts", line)
        # ---- its fire
        if (m := re.match(r"\s*\[Ranged\] (.+?) -> (.+?): range (\d+), base TN .*? firing (\[.*?\])", line)) and m[1] in S:
            s = S[m[1]]
            seen["ProtoMech volleys"] += 1
            sure = set()
            for w in re.findall(r"'([^']*)'", m[4]):
                p = s.place.get(re.sub(r"[^a-z0-9]", "", w.lower()), set())
                if len(p) == 1:
                    sure |= p
            if "Main Gun" in sure and sure & {"Right Arm", "Left Arm"}:
                bad("arm weapons and the main gun fire in the same turn (TW p.184)", line)
            if "Main Gun" in sure and not s.quad and {"Right Arm", "Left Arm"} <= s.gone:
                bad("the main gun fires with both arms gone (TW p.186)", line)
            if sure and sure <= s.gone:
                bad("a weapon fires from a place that is gone (TW p.186)", line)
            self.shooter = s
            head = s.crossed["Head"]
            if (n := int((re.search(r"damaged sensors (\d)", line) or [0, 0])[1])) != head:
                bad(f"the head's boxes should add {head} (TW p.186)", line)
        if (m := re.match(r"\s+(\S.*?): needs (\d+) \((.*?)\), rolled", line)) and getattr(self, "shooter", None) and "[Ranged]" in self.volley(i, lines):
            s = self.shooter
            if "long range" in m[3] and s.crossed["Head"] >= 2:
                bad("fires at long range without a head (TW p.186)", line)
            p = s.place.get(re.sub(r"[^a-z0-9]", "", m[1].lower()), set())
            if len(p) == 1:
                p = next(iter(p))
                arms = s.crossed["Right Arm"] + s.crossed["Left Arm"]
                want = arms if p == "Main Gun" else min(s.crossed.get(p, 0), 1) if "Arm" in p else 0
                got = int((re.search(r"damaged arm (\d)", m[3]) or [0, 0])[1])
                seen["arm modifiers"] += bool(want)
                if got != want:
                    bad(f"arm damage should add {want} (TW p.186)", line)
        elif re.match(r"\s*\[(Ranged|Resolve)\]", line) and " -> " in line and re.match(r"\s*\[\w+\] (.+?) -> ", line)[1] not in S:
            self.shooter = None
        # ---- hits
        s = S.get(self.target)
        if m := re.search(r"(Special )?ProtoMech Hit Location Table roll (\d+): (.+?)\.?(?: - no damage.*)?$", line):
            seen["ProtoMech hit locations"] += 1
            if s is None:
                bad("a ProtoMech hit location for something else", line)
                return
            want = s.place_for(int(m[2]), bool(m[1]))
            got = None if "near miss" in m[3] else m[3].strip(". ")
            seen["near misses"] += got is None
            if want != got:
                bad(f"should be {want or 'a near miss'} (TW p.185)", line)
            self.place = got
        if (m := re.match(r"\s*Critical roll at the (.+?): (\d+)(?: \((\d+) ([+-]\d+)\))? - (.*?)\.?$", line)) and s is not None:
            seen["ProtoMech critical rolls"] += 1
            n = int(m[2])
            want = "none" if n <= 7 else "1 critical hit" if n <= 9 else "2 critical hits" if n <= 11 else "3 critical hits" if m[1] == "Torso" else "blown off"
            if m[5] != want:
                bad(f"should be {want} (Core p.91)", line)
        if (m := re.match(r"\s*(Head|Torso|Right Arm|Left Arm|Legs) box (\d) of (\d): (.*)", line)) and s is not None:
            seen["boxes crossed off"] += 1
            s.crossed[m[1]] += 1
            if int(m[2]) != s.crossed[m[1]] or int(m[3]) != BOXES[m[1]]:
                bad(f"box {s.crossed[m[1]]} of {BOXES[m[1]]} is next", line)
            if s.crossed[m[1]] == BOXES[m[1]]:
                s.gone.add(m[1])
            if m[1] == "Legs" and (w := re.search(r"Walking MP now (\d+)", m[4])) and int(w[1]) != s.walk_now():
                bad(f"Walking MP should be {s.walk_now()} (TW p.186)", line)
        if m := re.match(r"\s*A shaded box: (.+?)'s pilot takes 1 point \((\d)/6", line):
            seen["points on a pilot"] += 1
            t = S[m[1]]
            if t.lost:
                return  # it is gone already, its pilot with it
            t.pilot += 1
            if t.hurt:
                bad("one point for each attack, however many boxes (TW p.185)", line)
            t.hurt = True
            if int(m[2]) != t.pilot:
                bad(f"the pilot has {t.pilot} points", line)
        if (m := re.match(r"\s*(\d+) damage \(.*\) incoming to (.+?) \(", line)) and s is not None and self.place and m[2] != self.place and "transfer" not in lines[i - 1]:
            bad(f"the hit was on the {self.place}", line)
        if (m := re.search(r"damage remains, transfers to (\w+)|damage transfers to (\w+)", line)) and s is not None:
            seen["ProtoMech transfers"] += 1
            if (m[1] or m[2]) not in ("Torso", "nowhere"):
                bad("everything transfers to the torso (TW p.185)", line)
        if (m := re.match(r"\s*Infernos on (.+?) \(\d+/\d+\): roll (\d+), (.+?)(?: is destroyed| - |\.)", line)) and m[1] in S:
            seen["inferno rolls on ProtoMechs"] += 1
            self.new_attack(m[1])
            want = S[m[1]].place_for(int(m[2]), False)
            if (want or "a near miss") not in m[3]:
                bad(f"should be {want or 'a near miss'} (TW p.142)", line)
        # ---- the end of the turn
        if m := re.match(r"\s*-- end of turn (\d+): (.+?) @ \S+ \S+: HP (\d+), walk (\d+) / run (\d+) / jump (\d+)(?: \[(.*)\])?", line):
            if (s := S.get(m[2])) is None:
                return
            seen["ProtoMechs at a turn's end"] += 1
            self.settle()
            notes = m[7] or ""
            gone = "DESTROYED" in notes
            if not gone:
                if int(m[4]) != s.walk_now():
                    bad(f"Walking MP should be {s.walk_now()} (TW p.186)", line)
                if s.crossed["Torso"] >= 3 or s.pilot >= 6:
                    bad("it should be destroyed (TW pp.41, 186)", line)
                for p, n in s.crossed.items():
                    if int((re.search(rf"{p} (\d)/", notes) or [0, 0])[1]) != n:
                        bad(f"{p} should have {n} boxes crossed off", line)
            s.dead = gone
            s.mode, s.hexes = "Stationary", 0
            self.moved, self.moving = {}, None

    def volley(self, i, lines):
        """The declaration a to-hit line belongs to."""
        return next((x for x in reversed(lines[max(0, i - 25):i]) if re.match(r"\s*\[\w+\] .+? -> ", x)), "")

    def move_order(self, who, line):
        """A Point's ProtoMechs move one after the other (TW p.184)."""
        s = self.sheets.get(who)
        now = s.point if s else who
        if "skips movement" in line:
            return
        if now != self.moving and "aboard" not in line:
            if s and self.moved.get(now):
                self.bad("a Point's ProtoMechs did not move one after the other (TW p.184)", line)
            self.seen["Points moved together"] += bool(s)
            self.moving = now
        self.moved[now] = True

    def frenzy(self, s, me, target, line):
        """p.187: base 4, damage by weight."""
        m = re.search(r"needs (\d+) \((.*?)\), rolled (\d+) -> (\w+) \((\d+) dmg", line)
        if not m:
            return
        base = 1 if s.tons <= 5 else 2 if s.tons < 10 else 3
        want = base + (2 * math.ceil(s.tons / 5) if s.melee else 0)
        if int(m[5]) != want:
            self.bad(f"a frenzy of {s.tons} tons does {want} (TW p.187, IO p.100)", line)
        parts = [int(x.replace("+", "")) for x in re.findall(r" ([+-]?\d+)(?= \+|$)", m[2])]
        if "frenzy 4" not in m[2] or sum(parts) != int(m[1]):
            self.bad("its number is not 4 and the modifiers named (TW p.187)", line)
        if s.mode in ("Walk", "Run", "Jump") and not re.search({"Walk": "you walked 1", "Run": "you ran 2", "Jump": "you jumped 3"}[s.mode], m[2]):
            self.bad("its own movement is missing (TW p.187)", line)
        if (int(m[3]) >= int(m[1])) != (m[4] == "HIT"):
            self.bad("hit or miss?", line)
