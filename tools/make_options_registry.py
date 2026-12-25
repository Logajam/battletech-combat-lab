"""
tools/make_options_registry.py - the Combat Lab's Options tab list (CL15), generated rather than typed twice.

    python tools/make_options_registry.py            # writes engine/lab/web/options.json

Reads every setting of engine/defaults/config.json, takes its words from engine/defaults/config_notes.json (our own wording;
until 2026-11-20 they were the comments of the retired Python's INTEGRATION__config.py, copied out once), puts it in a
folder (Game setup > rules / deployment / placeholders / technical, or Bot features > one folder per bot), and marks it
ACTIVE when the Rust engine reads that setting by name. A setting the Rust engine never reads is listed but greyed out
with a "not active yet" tag (the owner, 2026-11-14). Settings the Lab sets itself (seed, turn cap, board, teams...) are
left out. Run it again after settings are added, then rebuild
combatlab: options.json is built into the program.
"""
import glob
import json
import os
import re

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULTS = os.path.join(ROOT, "engine", "defaults", "config.json")
NOTES = os.path.join(ROOT, "engine", "defaults", "config_notes.json")
OUT = os.path.join(ROOT, "engine", "lab", "web", "options.json")

# set by the Lab's own pages, per team, or internal: never listed
LEFT_OUT = {"DATA_DIR", "NUM_SIMULATIONS", "MAX_TURNS", "SEED", "WORKERS", "DEFAULT_BOARD_PATH", "STITCH_MAPS",
            "STITCH_BOARDS", "STITCH_GRID_COLS", "STITCH_GRID_ROWS", "DEPLOYMENT", "FORCES", "FORCE_DEFAULTS",
            "MECH_RED_MTF", "MECH_BLUE_MTF", "MECH_RED_CONFIG", "MECH_BLUE_CONFIG", "BOT", "PILOTING",
            # the owner, 2026-12-21: the Maps tab decides where each team starts (the Lab always sends zones, so the engine never rolls for a home edge: HOME_EDGE_CHOICE
            # is read only by a setup with no zones, btsim's own); and three switches that are just the rules, kept in config.json as research knobs
            # (`btsim --set`) with the rule as the default: a mine hit stops the move, a homing Arrow IV may fire at a hex nobody sees (Core p.190), declarations go one unit at a time
            "HOME_EDGE_CHOICE", "MINE_HIT_REPLAN", "HOMING_BLIND_FIRE", "SECRET_DECLARATIONS"}
# Not options, so never listed (the owner, 2026-12-03): the bots' tuning ("Group 6. Agreed": only Princess's behavior sliders are
# a player's choice) and the stubs ("hide the stubs. Just include them in the 'We need to make this better' list", backlog
# Section 3 STUBS). They stay in engine/defaults/config.json as research knobs for `btsim --set` A/Bs.
HIDDEN_FOLDERS = {"Gladiator", "Legate", "Hydra", "Placeholders (stubs)"}
# PASSIVE_BUILDINGS: with CORE_BUILDINGS a real choice (2026-12-22), the old locked line said nothing any more
# SKIDDING and the ones after it belong to the other unit types (VEHICLES, on the page as "Combined Arms"): knobs for `btsim --set`, or set elsewhere
HIDDEN = {"PRINCESS_GROUP", "PASSIVE_BUILDINGS", "SKIDDING", "PROTOS_PER_ACTIVATION", "BOTS_ENTER_ENEMY_HEXES", "BOTS_COUNT_SLIPS", "LOAD_CARRIERS"}
TECHNICAL = ("VERBOSE",)
RULES = {"FLOATING_CRITICALS", "FIGHT_TO_THE_DEATH", "INITIATIVE_DIE", "FORCED_WITHDRAWAL", "DOMINO_DODGE"}
# the owner, 2026-12-21: Level 1 foliage goes under a Tactical Operations header; passive buildings (the Core Rulebook's building rules are not optional, Core pp.128-136)
# and Narc homing for the force (the owner's own call) are house rules
TACOPS = {"LEVEL_1_FOLIAGE"}
CORE = {"CORE_BUILDINGS", "BUILDING_CLASSES"}
HOUSE = {"HYBRID_BUILDINGS", "PASSIVE_BUILDINGS", "NARC_HOMING_FOR_FORCE", "SIMULTANEOUS_ATTACKS"}
# Shown greyed out with an "only choice for now" tag (the engine reads them, but only one value works): setting -> why
# (the owner, 2026-12-03: passive buildings stay visible, greyed out, "since its not really a choice").
LOCKED = {}
# Greyed out until another option is on: setting -> the ones of which it needs any
NEEDS = {"BUILDING_CLASSES": ["CORE_BUILDINGS", "HYBRID_BUILDINGS"]}
# Turning one on turns the other off (the owner, 2026-12-22)
EXCLUDES = {"CORE_BUILDINGS": "HYBRID_BUILDINGS", "HYBRID_BUILDINGS": "CORE_BUILDINGS"}
GLADIATOR = ("MOVEMENT_", "TRIAGE", "GLADIATOR_", "STUB_GLADIATOR_TARGET",
             "TARGET_HEAT_WORTH", "TASER_EFFECT_WORTH", "TSEMP_EFFECT_WORTH", "IMP_EFFECT_WORTH")


# Typed-in settings that take one of a few words (the owner, 2026-11-20: "any options that want you to type in something ... should
# be drop down menus"). Each list is what the Rust engine ACCEPTS today (read from its match arms / asserts, 2026-11-20): a word the
# Python config knew but the engine never took ("if_then", "kill_curve") is left out, so the menu never offers a crash.
# A setting listed here with one word has only one working value so far. [value, label] pairs; None value = JSON null.
CHOICES = {
    "HOME_EDGE_CHOICE": [["random", "Random"], ["N", "North"], ["E", "East"], ["S", "South"], ["W", "West"]],
    "STUB_BLUE_SHIELD": [["on", "On"], ["off", "Off"]],
    "STUB_CAPACITOR_CHARGE": [["never", "Never"], ["when_idle", "When the PPC isn't fired"]],
    "STUB_BOMBAST_START": [["uncharged", "Uncharged"], ["charged", "Charged"]],
    "STUB_CAPACITOR_START": [["empty", "Empty"], ["charged", "Charged"]],
    "STUB_CONSOLE_SWAP": [["when_needed", "When needed"], ["never", "Never"]],
    "STUB_ESCALATING_USE": [["cycle", "1 turn on, 1 turn off"], ["always", "Always"], ["never", "Never"]],
    "STUB_FIRE_TAG": [["when_useful", "When useful"], ["always", "Always"], ["never", "Never"]],
    "STUB_MUNITION_POLICY": [["greedy", "Most expected damage"], ["standard", "Standard ammunition"], ["random", "Random"]],
    "STUB_RAISE_SHIELD": [["never", "Never"], ["always", "Always"]],
    "STUB_RATE_OF_FIRE": [["max", "Maximum shots"], ["single", "One shot"], ["greedy", "Most expected damage"]],
    "STUB_TAG_AIM": [["mech", "The 'Mech"], ["hex", "The hex"], ["easier", "The easier target number"]],
    "STUB_UNKNOWN_DAMAGE_TYPE": [["BALLISTIC", "Ballistic"], ["ENERGY", "Energy"], ["MISSILE", "Missile"], ["AREA_EFFECT", "Area effect"],
                                 ["PHYSICAL", "Physical"], ["REENGINEERED", "Reengineered"]],
    "STUB_VIBROBLADE": [["on", "On"], ["off", "Off"]],
    "BUILDING_CLASSES": [["strength", "By construction factor"], ["name", "By name"]],
    "GLADIATOR_FIRE_ORDER": [["big_guns_first", "Big guns first"], ["roster", "Roster order"]],
    "MOVEMENT_ASSUMED_ENEMY_SEARCH": [["short_list", "Short list"], ["grid", "Grid"]],
    "MOVEMENT_LIFETIME_ATTACKER_MODE": [["Stand Still", "Stand still"], ["Walk", "Walk"], ["Run", "Run"], ["Jump", "Jump"]],
    "MOVEMENT_SEARCH": [["grid", "Short Grid"], ["short_list", "Short list"]],
    "STUB_GLADIATOR_TARGET": [["princess_plan", "Princess's firing plan"], ["nearest", "Nearest"]],
    "LEGATE_FIRE_SPLIT": [["proportional", "Proportional"], ["none", "None"]],
}


def folder(key):
    """(top tab, folder) of a setting."""
    if key.startswith("PRINCESS_"):
        return "Bot features", "Princess"
    if key == "LEGATE" or key.startswith("LEGATE_"):
        return "Bot features", "Legate"
    if key.startswith("HYDRA_"):
        return "Bot features", "Hydra"
    if key.startswith("DUKE_"):
        return "Bot features", "Duke"
    if key.startswith(GLADIATOR):
        return "Bot features", "Gladiator"
    if key == "VEHICLES":
        return "Game setup", "Combined Arms"
    if key in RULES:
        return "Game setup", "Rules"
    if key in CORE:
        return "Game setup", "Buildings"
    if key in TACOPS:
        return "Game setup", "Tactical Operations"
    if key in HOUSE:
        return "Game setup", "House rules"
    if key.startswith("STUB_"):
        return "Game setup", "Placeholders (stubs)"
    if key in ("HOME_EDGE_CHOICE", "DEPLOYMENT_DEPTH", "DEPLOYMENT_STUCK_DEPTH", "DEPLOYMENT_PLACED"):
        return "Game setup", "Deployment"
    if key.startswith(TECHNICAL):
        return "Game setup", "Technical and debugging"
    return "Game setup", "Other"


def comments():
    """setting name -> its description (engine/defaults/config_notes.json; add a line there with each new setting)."""
    return json.load(open(NOTES, encoding="utf-8"))


# The words a PLAYER reads on the Options tab (the owner, 2026-12-12, help text pass: no page numbers, no "why we follow this rule", only
# how the setting changes the game). config_notes.json keeps the developers' notes (history, sources, the owner's calls) and is the fallback
# for a setting not listed here. The first sentence is the one shown under the setting; the rest is its tooltip.
PLAYER_TEXT = {
    # Player text (help text pass, the owner 2026-12-12): players know the BattleTech rules, so a book rule's switch shows its title only ("");
    # a setting that is the program's own (deployment, house rules) says in a line what it does.
    "VEHICLES": "Adds vehicles, infantry, battle armor, ProtoMechs, QuadVees and Land-Air 'Mechs (new and little tested, expect bugs). Off: only 'Mechs can be chosen and played.",
    "DEPLOYMENT_DEPTH": "How many hexes in from its home edge a unit may start (0: the edge hexes only).",
    "DEPLOYMENT_PLACED": "Place every unit before turn 1 instead of walking it on. Each unit starts where its bot would put it.",
    "DEPLOYMENT_STUCK_DEPTH": "How far in a unit may start when no hex within Deployment depth gives it a way across the map.",
    "HOME_EDGE_CHOICE": "The edge the loser of the deployment roll takes.",
    "DOMINO_DODGE": "On: a 'Mech that keeps its footing when another is shoved into its hex may step one hex forward or back out of the way instead of being pushed on. Off: it is always pushed on.",
    "SECRET_DECLARATIONS": "Off (the book): declarations go one unit at a time and later ones see earlier ones. On: each player sees only their own team's declared attacks until the phase's declarations are all made.",
    "SIMULTANEOUS_ATTACKS": "Off (the book): the fire and physical attack phases alternate declarations one unit at a time, and later declarations see earlier ones. On: each player declares every unit's attacks in one go; nobody sees the other side's declarations until both sides have committed their last one, then the animation plays. The log reads as if the sides had alternated.",
    "FIGHT_TO_THE_DEATH": "On: a 'Mech that can't move again fights on from where it lies until it has no weapon left. Off: it counts as destroyed.",
    "VERBOSE": "Adds detail to the battle log: which slots a critical hit could land on, and when a move had to back up. Changes no result.",
    "FLOATING_CRITICALS": "On: a hit location roll of 2 is rolled again to find where the shot lands, and the critical-hit chance goes there. Off: a 2 stays on the torso it hit, with one extra critical-hit check there.",
    "FORCED_WITHDRAWAL": "On: a crippled 'Mech must retreat. It can't stand still, spends at least half its movement getting closer to its home edge, leaves the map from that edge, and counts as destroyed if it can't get closer two turns running. It still fires. Off: units fight on however damaged.",
    "HOMING_BLIND_FIRE": "Arrow IV homing rounds may fire at a hex out of sight with no spotter.",
    "INITIATIVE_DIE": "",
    "LEVEL_1_FOLIAGE": "",
    "NARC_HOMING_FOR_FORCE": "A team with Narc homing ammo loads Narc missiles in all its standard LRM / SRM bins.",
    "CORE_BUILDINGS": "Core Rulebook buildings: 'Mechs can enter them, fight from inside and bring them down. Off: buildings are solid terrain that nothing damages.",
    "HYBRID_BUILDINGS": "Buildings for every unit: the Core Rulebook's, with Total Warfare's rules for units that aren't 'Mechs. Turns Core buildings off.",
    "BUILDING_CLASSES": "How a map's buildings become Core classes: by construction factor (15 or less Civilian, to 40 Light, to 65 Medium, to 90 Heavy, more Hardened) or by the name they carry.",
}


# where the comment above a setting is shared with its neighbour, the words are given here instead
OVERRIDES = {
    "PRINCESS_BEHAVIOR": "Princess's behavior sliders (MegaMek BehaviorSettings, each 0-10); 5 is MegaMek's default behavior.",
    "DUKE_BEHAVIOR": "Duke's sliders, each 0-10. Aggressiveness: how much it weighs damage dealt against damage taken when it moves (5 is even). Heat limit: the most heat over its sinks a volley may leave. Ammo thrift: higher saves ammunition for better shots.",
    "DUKE_REAR_ARC_FIRST": "On: a spot with fewer enemies behind it always wins. Off: it ignores who is behind it.",
    "DUKE_FLANK_BONUS": "On: shots into the rear count double and into a side 1.5 times, both ways. Off: every side counts the same.",
}


def humanise(key):
    if key == "VEHICLES":            # the owner's name for it (2026-12-23)
        return "Combined Arms"
    words = key.lower().split("_")
    return " ".join([words[0].capitalize()] + words[1:])


def short(text):
    text = re.sub(r"\s+", " ", text).strip()
    cut = re.search(r"(?<=[.!?])\s", text)
    first = text[: cut.start()] if cut and cut.start() > 20 else text
    return first if len(first) <= 200 else first[:197].rstrip() + "..."


def main():
    defaults = json.load(open(DEFAULTS, encoding="utf-8"))
    src = "".join(open(f, encoding="utf-8").read() for f in glob.glob(os.path.join(ROOT, "engine", "**", "*.rs"), recursive=True)
                  if "/target/" not in f)
    words = comments()
    registry = []
    for key, value in defaults.items():
        if key in LEFT_OUT or key.startswith("_"):
            continue
        kind = "bool" if isinstance(value, bool) else "int" if isinstance(value, int) else "number" if isinstance(value, float) else \
            "text" if isinstance(value, str) else "json"
        top, sub = folder(key)
        if sub in HIDDEN_FOLDERS or key in HIDDEN:
            continue
        text = PLAYER_TEXT[key] if key in PLAYER_TEXT else (OVERRIDES.get(key) or words.get(key, ""))
        registry.append({"key": key, "label": humanise(key), "top": top, "folder": sub, "kind": kind, "default": value,
                         "short": short(text) if text else "", "text": text, "active": f'"{key}"' in src})
        if key in CHOICES:
            registry[-1]["choices"] = CHOICES[key]
        if key in NEEDS:
            registry[-1]["needs"] = NEEDS[key]
        if key in EXCLUDES:
            registry[-1]["excludes"] = EXCLUDES[key]
        if key in LOCKED:
            registry[-1]["locked"] = LOCKED[key]
    order = {"Game setup": 0, "Bot features": 1}
    registry.sort(key=lambda r: (order[r["top"]], r["folder"], r["key"]))
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(registry, f, indent=0)
    folders = {}
    for r in registry:
        k = (r["top"], r["folder"])
        a, n = folders.get(k, (0, 0))
        folders[k] = (a + r["active"], n + 1)
    for (top, sub), (a, n) in sorted(folders.items(), key=lambda kv: (order[kv[0][0]], kv[0][1])):
        print(f"{top:13} {sub:26} {a:3} active of {n}")
    print(f"{len(registry)} settings, {sum(1 for r in registry if not r['short'])} with no description -> {OUT}")


if __name__ == "__main__":
    main()
