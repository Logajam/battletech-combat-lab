"""tools/quadvee_log_audit.py - the QuadVee part of `tools/vehicle_log_audit.py` (run that one).

It follows every QuadVee through a battle log: which form it is in, what the change cost, what it may do in that form. Expectations typed from
Interstellar Operations pp.133-134 and the pages it sends to, not from the engine's code."""
import re


class Sheet:
    def __init__(self, text, vehicle):
        head = lambda k: (re.search(rf"^{k}:(.*)$", text, re.I | re.M) or [None, ""])[1].strip()
        self.walk = int(head("walk mp"))
        self.wheels = head("motive").lower().startswith("wheel")
        self.vehicle = vehicle
        self.changed = False  # this turn
        self.price = 0
        self.heat = 0
        self.leg_crits = 0
        self.hurt = False  # a critical hit or a lost location: its MP are no longer the plain ones
        self.gyro = 0
        self.out = set()


class Watch:
    def __init__(self, sheets, bad, seen, barred):
        self.sheets, self.bad, self.seen, self.barred = sheets, bad, seen, barred
        self.target = None

    def turn(self):
        for s in self.sheets.values():
            s.changed, s.price = False, 0

    def line(self, line):
        S, bad, seen = self.sheets, self.bad, self.seen
        if not S:
            return
        if m := re.match(r"\s*\[Resolve\] (.+?) -> (.+?): (.+)", line):
            self.target = m[2]
        if m := re.match(r"\s*(.+?) hits (\S+ \d+|\S+?)(?:'s .+?)? for \d+", line):
            self.target = m[2]
        if m := re.match(r"\s*\[Movement\] (.+?): converts to ('Mech|Vehicle) mode(?: \((tracks|wheels)\))? \((\d+) MP; its own attacks \+(\d+)", line):
            s = S[m[1]]
            seen["conversions"] += 1
            if (m[2] == "Vehicle") == s.vehicle:
                bad("it converts to the form it is in", line)
            if m[2] == "Vehicle" and (m[3] == "wheels") != s.wheels:
                bad("tracks and wheels confused", line)
            if int(m[4]) != 2 + s.leg_crits:
                bad(f"a change costs 2 MP and 1 for each critical hit to its legs' gear, here {2 + s.leg_crits} (IO p.133)", line)
            if int(m[5]) != 3:
                bad("+3 to hit in the turn of a change (IO p.133)", line)
            s.vehicle, s.changed, s.price = m[2] == "Vehicle", True, int(m[4])
        if m := re.match(r"\s*\[Movement\] (.+?): (.+?) -> (\S+) (\S+), ([\w ]+?) \((\d+) MP, (\d+) hexes, (\d+) heat; budget walk (\d+) / run (\d+) / jump (\d+).*?\)(.*)", line):
            if m[1] in S:
                self.move(S[m[1]], m, line)
        if m := re.match(r"\s*\[Ranged\] (.+?) -> .+?: range \d+, base TN \d+ \((.*?)\); firing", line):
            if m[1] in S:
                s = S[m[1]]
                plus = int((re.search(r"converting (\d+)", m[2]) or [0, 0])[1])
                seen["QuadVee volleys"] += 1
                if plus != (3 if s.changed else 0):
                    bad("+3 on its own attacks in the turn of a change, and in no other (IO p.133)", line)
                alone = int((re.search(r"the gunner is out (\d+)", m[2]) or [0, 0])[1])
                if alone != (2 if "gunner" in s.out and "pilot" not in s.out else 0):
                    bad("the pilot fires at +2 without a gunner, and only then (IO p.133)", line)
        if (m := re.match(r"\s*\[Ranged\] .+? -> (.+?): range .*partial cover", line)) and m[1] in S and S[m[1]].vehicle:
            bad("no partial cover in Vehicle mode (IO p.134; TW p.102)", line)
        if (m := re.match(r"\s*\[Ranged\] (.+?) twists its torso (\d) hexsides? \w+", line)) and m[1] in S:
            s, far = S[m[1]], int(m[2])
            seen["QuadVee torso turns"] += 1
            if far > [3, 2, 1][min(s.gyro, 2)]:
                bad("its torso turns 3 hexsides, 2 with a damaged gyro, 1 without one (IO p.133)", line)
        if (m := re.match(r"\s*\[Physical\] (.+?) -> (.+?): (.+?) needs", line)) and m[1] in S and S[m[1]].vehicle and "charge" not in m[3].lower():
            bad("in Vehicle mode it may only charge (IO p.134)", line)
        if (m := re.match(r"\s*\[Physical\] .+? -> (.+?): (.+?) needs \d+ \((.*?)\)", line)) and m[1] in S and S[m[1]].vehicle:
            seen["blows at a QuadVee on its tracks"] += 1
        if (m := re.match(r"\s*(.+?): (?:Movement|Attack) Phase PSR", line)) and m[1] in S and S[m[1]].vehicle:
            bad("no roll against falling in Vehicle mode (IO p.133)", line)
        if (m := re.search(r"/\d+ Criticals: (.+?)(?: slot)? hit\.", line)) and self.target in S:
            s = S[self.target]
            s.hurt = True
            if re.fullmatch(r"Hip|Upper Leg Actuator|Lower Leg Actuator|Foot Actuator|Conversion Gear|Tracks|Wheels", m[1]):
                s.leg_crits += 1
            if m[1] == "Gyro":
                s.gyro += 1
        if (m := re.match(r"\s*(.+?)'s .+ floods", line)) and m[1] in S:
            S[m[1]].hurt = True
        if (m := re.match(r"\s*-- end of turn \d+: (.+?) @ .*mode(?: \(\w+\))?, pilot(, out)? / gunner hits (\d+)(, out)?", line)) and m[1] in S:
            S[m[1]].out = {w for w, x in (("pilot", m[2]), ("gunner", m[4])) if x}
        if "DESTROYED" in line and self.target in S:
            S[self.target].hurt = True
        if (m := re.match(r"\s*\[Heat\] (.+?): \d+ \+ .* -> (\d+)", line)) and m[1] in S:
            S[m[1]].heat = int(m[2])
        if m := re.search(r"consciousness check \((\w+), \d+ pilot hits\)", line):
            seen["QuadVee crew checks"] += 1

    def move(self, s, m, line):
        bad, seen = self.bad, self.seen
        mode, mp, hexes, walk, run, jump, rest = m[5], int(m[6]), int(m[7]), int(m[9]), int(m[10]), int(m[11]), m[12]
        words = ("Cruise", "Flank", "Stationary") if s.vehicle else ("Walk", "Run", "Stand Still", "Jump")
        seen["QuadVee moves in Vehicle mode" if s.vehicle else "QuadVee moves in 'Mech mode"] += 1
        if ("Vehicle mode" in rest) != s.vehicle:
            bad("the move line names the wrong form", line)
        if mode not in words:
            bad(f"in this form it moves by {words}", line)
        if s.vehicle and jump:
            bad("no Jumping MP in Vehicle mode (IO p.133)", line)
        began = s.vehicle != s.changed  # the MP of the turn are those of the form it began in
        plain = max(0, s.walk + (s.wheels and began) - s.heat // 5)
        if not s.hurt and walk != plain and "stood up" not in line and walk != 0:
            bad(f"its Walking / Cruising MP should be {plain} (IO p.133, heat {s.heat})", line)
        if s.vehicle and run != (walk * 3 + 1) // 2 and not s.changed:
            bad("Flank MP are one and a half times Cruise, no booster helps", line)
        if s.changed and (mp < s.price or mode in ("Stand Still", "Stationary")):
            bad("the change is paid out of the turn's MP (IO p.133)", line)
        if mp > run + (s.vehicle and not s.changed) and "stood up" not in line:  # (the road bonus)
            bad("it moved further than its MP", line)
        if s.vehicle and hexes and (why := self.barred("Wheeled" if s.wheels else "Tracked", m[3])) and "water" not in why:
            bad(f"in Vehicle mode it may not enter {why}", line)
