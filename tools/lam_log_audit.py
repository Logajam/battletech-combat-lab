"""tools/lam_log_audit.py - the Land-Air 'Mech part of `tools/vehicle_log_audit.py` (run that one).

It follows every LAM through a battle log: which mode it is in, whether it is in the air, its MP, heat, turns and shots. Expectations typed from
Interstellar Operations pp.106-114 and Tactical Operations: Advanced Rules pp.23-24, not from the engine's code."""
import re


class Sheet:
    def __init__(self, text, air):
        head = lambda k: (re.search(rf"^{k}:(.*)$", text, re.I | re.M) or [None, ""])[1].strip()
        self.walk, self.jump, self.tons = int(head("walk mp")), int(head("jump mp")), int(head("mass"))
        self.bimodal = head("lam").lower().startswith("bimodal")
        self.air = air and not self.bimodal
        self.aloft = self.air  # it starts in the air
        self.heat = 0
        self.hurt = False  # a critical hit or a lost location: its MP are no longer the plain ones
        self.arm_or_gyro = False
        self.new_turn()

    def new_turn(self):
        self.changing = self.changed = self.up = self.flew = self.down = self.hovered = False
        self.began_aloft = self.aloft
        self.moved = None
        self.spent = 0
        self.flank = False


class Watch:
    def __init__(self, sheets, bad, seen):
        self.sheets, self.bad, self.seen, self.target = sheets, bad, seen, None

    def turn(self):
        for s in self.sheets.values():
            s.new_turn()

    def line(self, line):
        S, bad, seen = self.sheets, self.bad, self.seen
        if not S:
            return
        if m := re.match(r"\s*\[Resolve\] (.+?) -> (.+?): (.+)", line):
            self.target = m[2]
        if m := re.match(r"\s*(.+?) hits (\S+ \d+|\S+?)(?:'s .+?)? for \d+", line):
            self.target = m[2]
        if (m := re.match(r"\s*\[Movement\] (.+?): begins to convert to ('Mech|AirMech) mode .*\+(\d)", line)) and m[1] in S:
            s = S[m[1]]
            seen["LAM changes begun"] += 1
            s.changing = True
            if (m[2] == "AirMech") == s.air:
                bad("it converts to the mode it is in", line)
            if s.bimodal:
                bad("a Bimodal LAM has no AirMech mode (IO p.106)", line)
            if s.arm_or_gyro:
                bad("no change of mode with a damaged gyro, shoulder or arm actuator (IO pp.106-107)", line)
            if int(m[3]) != 3:
                bad("+3 to hit in the turn of a change (IO p.106)", line)
        if (m := re.match(r"\s*\[Movement\] (.+?): is now in ('Mech|AirMech) mode", line)) and m[1] in S:
            s = S[m[1]]
            if not s.changing or (m[2] == "AirMech") == s.air:
                bad("a change nobody announced", line)
            if m[2] == "'Mech" and s.aloft:
                bad("it must land before it is a 'Mech again (IO p.108)", line)
            s.air, s.changed = m[2] == "AirMech", True
        if (m := re.match(r"\s*\[Movement\] (.+?): takes off \((\d+) MP", line)) and m[1] in S:
            s = S[m[1]]
            seen["AirMech take-offs"] += 1
            if not s.air or s.aloft or int(m[2]) != 5:
                bad("only an AirMech on the ground takes off, for 5 MP (IO p.108)", line)
            s.aloft = s.up = True
        if (m := re.match(r"\s*\[Movement\] (.+?): (.+?) -> (\S+) (\S+), ([\w ]+?) \((\d+) MP, (\d+) hexes, (\d+) heat; budget walk (\d+) / run (\d+) / jump (\d+).*?\)(.*)", line)) and m[1] in S:
            self.move(S[m[1]], m, line)
        if (m := re.match(r"\s*\[Movement\] (.+?): .+ after (\d+) MP \((\d+) hexes\)", line)) and m[1] in S:
            s = S[m[1]]
            s.spent, s.moved, s.flew, s.flank = int(m[2]), int(m[3]), s.aloft, "Flank" in line
        if (m := re.match(r"\s*\[Movement\] (.+?): hovers for 5 MP more \((\w+), (\d+) MP, (\d+) heat", line)) and m[1] in S:
            s = S[m[1]]
            s.flank = m[2] == "Flank"
            seen["AirMech hovers"] += 1
            s.hovered = s.flew = True
            if not s.aloft or s.changing or s.up or (s.moved is not None and s.moved >= 5):
                bad("nothing asked it to hover (IO p.108)", line)
            if int(m[3]) != s.spent + 5:
                bad(f"hovering costs 5 MP on top of {s.spent}", line)
            s.spent = int(m[3])
            self.flight_heat(int(m[3]), int(m[4]), line)
        if (m := re.match(r"\s*\[Movement\] (.+?) entered (\d+) hex(?:es)? and LANDS at \S+ \((.+?);", line)) and m[1] in S:
            s = S[m[1]]
            seen["AirMech landings"] += 1
            if not s.aloft or (s.up and not s.changing) or (int(m[2]) >= 5 and not s.changing):
                bad("it lands after fewer than five hexes, or to be a 'Mech (IO p.108)", line)
            s.aloft, s.down, s.flew = False, True, s.spent > 0  # (no AirMech MP spent: nothing of a flight is left)
        if (m := re.match(r"\s*(.+?) CRASHES at", line)) and m[1] in S:
            s = S[m[1]]
            seen["AirMech crashes"] += 1
            if not s.aloft:
                bad("it was not in the air", line)
            s.aloft, s.down, s.hurt = False, True, True
        if m := re.match(r"\s*\[Movement\] (.+?): turn at \S+ after (\d+) straight hex(?:es)?, turn mode (\d+).*?: needs (\d+) \((.*?)\)\. Rolled (\d+)", line):
            seen["turns inside the turn mode"] += 1
            if int((re.search(r"turn mode (\d+)\b(?!.*turn mode)", m[5]) or [0, -1])[1]) != int(m[3]) - int(m[2]):
                bad("the roll is harder by the hexes it falls short (TO:AR p.23)", line)
            if m[1] in S and not S[m[1]].aloft:
                bad("turn modes are for an AirMech in the air", line)
        if m := re.match(r"\s*Failed maneuver: (\d+) \+ (\d+) missed by( \+ 1 light)? = (\d+): (.+?) \(TO", line):
            seen["failed maneuvers"] += 1
            total = int(m[1]) + int(m[2]) + bool(m[3])
            word = "minor" if total <= 7 else "moderate" if total <= 9 else "serious" if total <= 11 else "slides on"
            if int(m[4]) != total or word not in m[5]:
                bad(f"{total} on the Failed Maneuver Table is: {word} (TO:AR p.24)", line)
        if m := re.match(r"\s*\[Ranged\] (.+?) -> (.+?): range \d+, base TN \d+ \((.*?)\); firing", line):
            plus = lambda what: int((re.search(what + r" (-?\d+)", m[3]) or [0, 0])[1])
            if m[1] in S:
                s = S[m[1]]
                seen["LAM volleys"] += 1
                if plus("converting") != (3 if s.changing else 0):
                    bad("+3 on its own attacks in the turn of a change, and in no other (IO p.106)", line)
                if s.flew and s.spent and plus("you (?:cruised|moved at flank|stood still)") != (4 if s.flank else 3):
                    bad(f"an AirMech on its jets fires at +3 Cruising, +4 at Flank (IO p.112)", line)
            if m[2] in S:
                s = S[m[2]]
                if s.air and "partial cover" in m[3]:
                    bad("no partial cover in AirMech mode (IO p.112)", line)
                if s.moved is not None and (s.flew or s.aloft):
                    seen["shots at a flying AirMech"] += 1
                    want = 1 + sum(s.moved >= n for n in (3, 5, 7, 10, 18, 25))
                    got = plus("target's movement") + plus("in the air") + plus("airborne")
                    if got != want:
                        bad(f"{s.moved} hexes and in the air: +{want}, not +{got} (IO p.112)", line)
        if (m := re.match(r"\s*\[Ranged\] (.+?) twists its torso", line)) and m[1] in S and S[m[1]].air:
            bad("an AirMech does not turn its torso (IO p.112)", line)
        if (m := re.match(r"\s*\[Physical\] (.+?) -> (.+?): (.+?) needs", line)) and m[1] in S and S[m[1]].flew:
            bad("blows after a flight are not built: none should be struck", line)
        if (m := re.match(r"\s*(.+?): (?:Movement|Attack) Phase PSR.*?\((.*?)\)", line)) and m[1] in S and S[m[1]].aloft and re.search(r"\bhip|leg act|\bfoot", m[2]):
            bad("its legs do not matter in the air (IO p.110)", line)
        if (m := re.search(r"/\d+ Criticals: (.+?)(?: slot)? hit\.", line)) and self.target in S:
            S[self.target].hurt = True
            if re.fullmatch(r"Gyro|Shoulder|Upper Arm Actuator|Lower Arm Actuator", m[1]):
                S[self.target].arm_or_gyro = True
        if (m := re.match(r"\s*(.+?)'s .+ floods", line)) and m[1] in S:
            S[m[1]].hurt = True
        if (m := re.match(r"\s*-- end of turn \d+: (.+?) @ .*?(AirMech|'Mech) mode(, in the air)?", line)) and m[1] in S:
            s = S[m[1]]
            if (m[2] == "AirMech") != s.air or bool(m[3]) != s.aloft:
                bad(f"the status line disagrees with the log: air {s.air}, aloft {s.aloft}", line)
        if "DESTROYED" in line and self.target in S:
            S[self.target].hurt = True
        if (m := re.match(r"\s*\[Heat\] (.+?): \d+ \+ .* -> (\d+)", line)) and m[1] in S:
            S[m[1]].heat = int(m[2])

    def flight_heat(self, mp, heat, line):
        if heat != (2 * mp + 3) // 6:
            self.bad(f"{mp} MP on its jets make {(2 * mp + 3) // 6} heat: a third, to the nearest (IO p.113)", line)

    def move(self, s, m, line):
        bad, seen = self.bad, self.seen
        mode, mp, hexes, heat, walk, run, jump, rest = m[5], int(m[6]), int(m[7]), int(m[8]), int(m[9]), int(m[10]), int(m[11]), m[12]
        s.spent, s.moved, s.flank = mp, hexes, mode == "Flank"
        flies = mode in ("Cruise", "Flank") or (s.aloft and mode == "Stationary")
        s.flew = flies and (mp > 0 or s.aloft)
        seen["AirMech flights" if flies else "AirMech moves on its legs" if s.air else "LAM moves in 'Mech mode"] += 1
        if ("AirMech mode" in rest) != s.air:
            bad("the move line names the wrong mode", line)
        if flies and not s.air:
            bad("only an AirMech has Cruising MP (IO p.108)", line)
        if s.air and (jump or mode == "Jump"):
            bad("an AirMech does not jump (IO p.108)", line)
        half = 2 if s.changing else 1
        if not s.hurt and "stood up" not in line and walk:
            legs = max(0, s.walk - s.heat // 5)
            third = (legs + 2) // 3
            want = ((3 * s.jump) // half, ((9 * s.jump + 1) // 2) // half) if flies or (s.air and walk > 3) else (third // half, ((third * 3 + 1) // 2) // half) if s.air else (legs // half, ((legs * 3 + 1) // 2) // half)
            if (walk, run) != want:
                bad(f"its MP should be {want} (IO pp.106, 108; heat {s.heat})", line)
        if mp > run + 0 and "stood up" not in line and mode != "Jump":
            bad("it moved further than its MP", line)
        if flies and mp:
            self.flight_heat(mp, heat, line)
            if mode == "Cruise" and mp > walk:
                bad("that is more than its Cruising MP", line)
