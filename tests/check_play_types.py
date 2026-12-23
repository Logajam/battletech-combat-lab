"""
tests/check_play_types.py - a person plays vehicles, infantry, ProtoMechs, QuadVees and LAMs (types_choice.rs, plan Sections 8 and 9): the choices the play page
offers for them, driven through the Lab server's play calls with no browser.

    python tests/check_play_types.py

Five short battles side by side: a VTOL that climbs, hovers and lands; a submarine that dives and comes up; an APC that lets its platoon off and takes one on; a LAM
and a QuadVee that change form and change their minds; battle armor that swarms a 'Mech and a tank, which try to be rid of it. Each checks what was offered,
what the log says happened, and that the order list plays the same battle again.
Exit code 0 = every check passed.
"""
import concurrent.futures
import json
import os
import subprocess
import sys
import time
import traceback

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from check_lab_server import LAB, REPO_ROOT, Lab, free_port  # noqa: E402

V = "units/vehicles/3039u/"
FAILED = []
ARMOR = "units/battlearmor/3058Uu/Elemental BA [Flamer].blk"
FOOT = "units/infantry/AFFS/Foot Platoon (AFFS) (Laser 3067+).blk"
GRASS = "16x17_Grassland_1.board"


def check(what, ok, more=""):
    print(("  ok    " if ok else "  FAIL  ") + what + ("" if ok or not more else ": " + more), flush=True)
    if not ok:
        FAILED.append(what)


def setup(red, blue, board=GRASS, turns=4, **options):
    def team(name, bot, units):
        return {"name": name, "colour": "#4b8fd8", "bot": bot, "units": [{"unit": u, "gunnery": 4, "piloting": 5, **more} for u, more in units]}
    return {"teams": [team("Red", "human", red), team("Blue", "gladiator", blue)], "board": board, "battles": 1, "seed": 5, "max_turns": turns, "options": {"VEHICLES": True, "DEPLOYMENT_PLACED": True, **options}}


class Game:
    """A battle played by the script: `moves` answers a movement question (it may change its mind first), `picks` a choice out of a list."""

    def __init__(self, lab, the_setup, moves, picks=lambda r: len(r["options"]) - 1, resume=None):
        self.lab, self.moves, self.picks, self.asked, self.log, self.errors = lab, moves, picks, [], [], []
        self.gid = lab.api("play_start", {"setup": the_setup, "seed": the_setup["seed"], **({"resume": resume} if resume else {})})["game"]
        self.run()

    def answer(self, a):
        self.lab.api("play_answer", {"game": self.gid, "seq": self.seq, "answer": a})

    def query(self, q):
        return self.lab.api("play_query", {"game": self.gid, "query": q})

    def run(self):
        for _ in range(3000):
            p = self.lab.api("play_poll", {"game": self.gid, "wait_ms": 30000})
            if p["state"] == "waiting":
                continue
            if p["state"] == "failed":
                raise SystemExit("the engine stopped: " + p["error"])
            if p["state"] == "done":
                self.end = p["end"]
                self.log += p["end"].get("log") or []
                return
            r, self.seq = p["request"], p["seq"]
            self.log += r.get("log") or []
            if r.get("error"):
                self.errors.append(r["error"])
            k = r["kind"]
            self.asked.append((k, r))
            if k == "deploy":
                self.answer({"hex": r["hexes"][len(r["hexes"]) // 2], "facing": "S"})
            elif k in ("move_order", "fire_order"):
                self.answer({"unit": r["candidates"][0]})
            elif k == "movement":
                self.answer(self.moves(self, r) or {"stay": True})
            elif k == "choice":
                self.answer({"pick": self.picks(r)})
            elif k == "stand_up":
                self.answer({"stand": True})
            elif k == "boost":
                self.answer({"use": False})
            elif k == "end_phase":
                self.answer({})
            elif k == "declaration":
                self.answer({"weapons": []})
            else:
                self.answer({"target": None, "kind": None, "attacks": []})
        raise SystemExit("the battle did not end: " + str(self.errors[-1:]) + str([(k, r.get("name"), r.get("types")) for k, r in self.asked[:6]]))

    def said(self, *words):
        return any(all(w in line for w in words) for line in self.log)


def same_again(lab, g, the_setup, name):
    again = Game(lab, the_setup, g.moves, resume=g.end["orders"])
    same = [json.dumps(again.end[k], sort_keys=True) == json.dumps(g.end[k], sort_keys=True) for k in ("winner", "turns", "units", "replay")]
    check("%s: the order list plays the same battle" % name, all(same), str(same))


def farthest(r, mode):
    o = [x for x in r["options"] if x["mode"] == mode]
    return max(o, key=lambda x: x["hexes"], default=None)


def go(o, **more):
    return {"hex": o["hex"], "facing": o["facing"], "mode": o["mode"], **more} if o else None


def vtol(lab):
    s = setup([("units/vehicles/Rec Guides ilClan/Vol 28/Warrior Attack Helicopter H-7F.blk", {})], [("Griffin GRF-1N.mtf", {})])
    seen = {}

    def moves(g, r):
        n = seen["n"] = seen.get("n", 0) + 1
        lv = r["types"].get("level")
        if n == 1:
            seen["first"] = lv
            return {"types": {"level": lv["now"] + 3}}
        if n == 2:
            seen["options"] = farthest(r, "Walk")
            seen["plan"] = lv["plan"] - lv["now"]
            return {"stay": True}
        if n == 3:
            seen["second"] = lv
            return {"types": {"level": 2 if any(x[0] == 2 for x in lv["list"]) else lv["list"][0][0], "land": True}}
        if n == 4:
            near = [x for x in r["options"] if x["mode"] == "Run" and 1 <= x["hexes"] <= 2]
            return go(near[0]) if near and not r.get("error") else {"stay": True}
        if n == 5 and r.get("error"):
            return {"stay": True}
        return go(farthest(r, "Walk"))

    g = Game(lab, s, moves)
    check("VTOL: levels are offered with their MP", seen["first"]["word"] == "Level" and [seen["first"]["now"], 0] in seen["first"]["list"] and seen["plan"] == 3, json.dumps(seen["first"])[:200])
    check("VTOL: climbs on the spot for 3 MP", g.said("climbs to elevation", "3 MP"))
    check("VTOL: comes down and lands", g.said("comes down to elevation") and g.said("lands at"), str(g.errors))
    same_again(lab, g, s, "VTOL")


def submarine(lab):
    s = setup([(V + "Neptune Submarine.blk", {})], [("Griffin GRF-1N.mtf", {})], board=WATER)
    seen = {"n": 0}

    def moves(g, r):
        seen["n"] += 1
        lv = r.get("types", {}).get("level")
        if lv and "first" not in seen:
            seen["first"] = lv
            return {"types": {"level": -1}}
        if lv and seen.get("down") and "up" not in seen:
            seen["up"] = lv
            return {"types": {"level": 0}}
        if "first" in seen and "down" not in seen:
            seen["down"] = True
        return go(farthest(r, "Walk"))

    g = Game(lab, s, moves)
    check("submarine: depths are offered", seen.get("first", {}).get("word") == "Depth", json.dumps(seen.get("first"))[:200])
    check("submarine: dives, and comes up when told", g.said("dives to Depth 1") and g.said("surfaces"))
    same_again(lab, g, s, "submarine")


def carrier(lab):
    s = setup([(V + "Maxim Heavy Hover Transport.blk", {}), (FOOT, {"aboard": "Red 1"})], [("Griffin GRF-1N.mtf", {})])
    seen = {"n": 0}

    def moves(g, r):
        t = r.get("types") or {}
        if "Red 1" not in r["name"]:
            return {"stay": True}
        seen["n"] += 1
        if t.get("aboard") and "off" not in seen:
            seen["off"] = t["aboard"]
            return {"types": {"unload": t["aboard"][0]["id"]}}
        if t.get("waiting") and "on" not in seen:
            seen["on"] = t["waiting"]
            return {"types": {"board": [t["waiting"][0]["id"]]}}
        return {"stay": True}

    g = Game(lab, s, moves)
    check("carrier: its platoon is offered to get off, then on", bool(seen.get("off")) and bool(seen.get("on")), str(seen))
    check("carrier: the platoon got off and on again", g.said("gets off") and g.said("gets into"))
    same_again(lab, g, s, "carrier")


def forms(lab):
    s = setup([("LAMS/Phoenix Hawk LAM PHX-HK2.mtf", {}), ("QuadVees/Boreas A.mtf", {})], [("Griffin GRF-1N.mtf", {})])
    s["teams"][0]["units"][0]["unit"], s["teams"][0]["units"][1]["unit"] = LAM, VEE
    seen = {}

    def moves(g, r):
        me = seen.setdefault(r["unit"], {"n": 0})
        me["n"] += 1
        t = (r.get("types") or {}).get("forms") or []
        other = next((f for f in t if not f["now"]), None)
        me.setdefault("forms", t)
        me.setdefault("walk", r["walk"])
        if me["n"] in (1, 3) and other:
            return {"types": {"form": other["id"]}}
        if me["n"] == 2:
            me["on"] = [f["id"] for f in t if f["on"]]
            me["other"] = r["walk"]
            return {"types": {"form": None}}
        if me["n"] == 3:
            me["back"] = r["walk"]
        return go(farthest(r, "Walk"))

    g = Game(lab, s, moves)
    for u, me in seen.items():
        check("form of unit %s: offered, tried, taken back and taken" % u, len(me["forms"]) >= 2 and me["on"] != [f["id"] for f in me["forms"] if f["now"]], json.dumps(me)[:300])
    check("forms: the log has one change for each", sum("convert" in x and "[Movement]" in x and "begins to convert to AirMech" in x for x in g.log) == 1 and sum("converts to Vehicle mode" in x or "converts to 'Mech mode" in x for x in g.log) >= 1)
    same_again(lab, g, s, "forms")


def close(lab):
    """Both sides are the script's: battle armor closes in on a 'Mech and a tank that stay where they are until they are swarmed."""
    s = setup([(ARMOR, {}), (ARMOR, {})], [("Griffin GRF-1N.mtf", {}), (V + "Manticore Heavy Tank.blk", {})], turns=12)
    s["teams"][1]["bot"] = "human"
    seen = {}

    def moves(g, r):
        me = next(u for u in r["units"] if u["id"] == r["unit"])
        t = r.get("types") or {}
        if me["team"] == "Red":
            foes = [u for u in r["units"] if u["team"] != "Red" and u["hex"] and not u.get("destroyed")]
            foe = foes[r["unit"] % len(foes)] if foes else None
            return go(min(r["options"], key=lambda o: (dist(o["hex"], foe["hex"]), o["mp"]), default=None)) if foe else None
        if t.get("shake") is False:
            seen["shake"] = True
            return {"types": {"shake": True}}
        return go(farthest(r, "Run")) if t.get("shake") else None

    def picks(r):
        seen.setdefault(r["what"], r)
        return next((k for k, o in enumerate(r["options"]) if "warm" in o), 0)

    g = Game(lab, s, moves, picks)
    check("close quarters: a swarm is offered and made", "assault" in seen and g.said("declares a"), str(list(seen)))
    check("close quarters: the 'Mech is asked to brush them off, the tank to shake them", "sweep" in seen and "shake" in seen and g.said("drives erratically"), str(list(seen)))
    same_again(lab, g, s, "close quarters")


def dist(a, b):
    def cube(h):
        x, y = int(h[:2]), int(h[2:4])
        z = y - (x + (x & 1)) // 2
        return x, z, -x - z
    return max(abs(p - q) for p, q in zip(cube(a), cube(b)))


WATER = GRASS
LAM = VEE = None


def main():
    global WATER, LAM, VEE
    port = free_port()
    proc = subprocess.Popen([os.environ.get("COMBATLAB_BIN", LAB), "--no-browser", "--port", str(port)], env={**os.environ, "BTSIM_ROOT": REPO_ROOT}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        for _ in range(100):
            try:
                lab = Lab(port)
                lab.api("info")
                break
            except OSError:
                time.sleep(0.2)
        names = [u["id"] for u in lab.api("list_units", {"others": True})["units"]]
        LAM = next(n for n in names if "PHX-HK2.mtf" in n)
        VEE = next(n for n in names if "Boreas A.mtf" in n)
        WATER = next(b["id"] for b in lab.api("list_boards")["boards"] if "IshiyamaNESW16" in b["id"])
        with concurrent.futures.ThreadPoolExecutor(3) as pool:
            jobs = [pool.submit(f, lab) for f in ([globals()[a] for a in sys.argv[1:]] or [vtol, submarine, carrier, forms, close])]
            for j in jobs:
                if j.exception():
                    traceback.print_exception(j.exception())
                    FAILED.append("stopped")
    finally:
        proc.terminate()
    print("check_play_types: " + ("all checks passed" if not FAILED else "%d FAILED" % len(FAILED)))
    return 1 if FAILED else 0


if __name__ == "__main__":
    sys.exit(main())
