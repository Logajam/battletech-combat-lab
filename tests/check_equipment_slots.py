"""
tests/check_equipment_slots.py - the equipment table's slot counts against the unit files (2026-12-17, the Core Rules audit's N1-N3).

    python tests/check_equipment_slots.py

A unit file lists an item once per critical slot. The loader (`mtf_parser.rs`) puts the lines of one item together using the slot
count of the item's row in `mechsim/equipment.json`; a row left at the placeholder 1 made every line its own item, so one critical hit
could destroy a double heat sink three times over, and a probe survived two hits of three. This check reads every unit of the pack
(`data/meks.zip`) and fails when:
  1. a row with a slot count k above 1 meets units that mostly list its lines a number of times that is not a multiple of k (the count is
     wrong; an item split across locations still adds up, so a unit counts all its locations together). `SPLIT_OK` lists the rows
     whose units are known not to add up (variants that share a row);
  2. a weapon or piece of equipment (not ammo, armor or structure) that the table gives 1 slot is listed, in at least five units, always
     as exactly g lines with g above 1 (it looks like one multi-slot item: put the real count in the table, or, if its size depends on the unit,
     name it in `VARIABLE` here AND in `VARIABLE_SIZE_FRAGMENTS` of `mtf_parser.rs`).
Exit code 0 = every check passed.
"""
import collections
import json
import os
import re
import sys
import zipfile
from functools import reduce
from math import gcd

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LOC = re.compile(r"^(Left Arm|Right Arm|Left Torso|Right Torso|Center Torso|Head|Left Leg|Right Leg|Front Left Leg|Front Right Leg|"
                 r"Rear Left Leg|Rear Right Leg|Center Leg|Front Left Leg|Rear Left Leg):\s*$")
# Size depends on the unit (a physical weapon or targeting computer grows with tonnage, a shield by type): the run IS the item.
VARIABLE = ("hatchet", "sword", "mace", "lance", "claw", "retractableblade", "vibroblade", "shield", "targetingcomputer", "hyperlaser",
            "buzzsaw", "talons", "masc", "aes", "tripplestrength", "triplestrengthmyomer", "supercooledmyomer", "cargo", "jumpjet",
            "communicationsequipment", "coolantpod", "searchlight", "extendedfueltank", "narcpods", "inarcpods", "fluidgunammo",
            "partialwing", "mechanicaljumpbooster", "heatsink", "vehicularminedispenser", "isstealth")
# Slot counts the Core Rulebook's equipment tables give (pp.250-254) for items that the unit files cannot prove (a unit may carry two
# heat sinks side by side, so a table row left at 1 slot looks the same as 3 items of 1 slot). Machine gun array weight (N3) too.
CORE_SLOTS = {"isdoubleheatsink": 3, "cldoubleheatsink": 2, "bloodhoundactiveprobe": 3, "isc3boostedsystemslaveunit": 2,
              "isc3iunit": 2, "isc3masterunit": 5, "isc3slaveunit": 1, "isc3masterboostedsystemunit": 6, "radicalheatsinksystem": 3}
CORE_TONS = {"ismga": 0.5, "clmga": 0.25}  # p.253, p.254
# The Beagle probe: the Core table prints 1 slot (p.250), every one of the 138 unit files that carry one lists 2 lines; the table row
# follows the unit files, and the difference is an open question for the owner (INTEGRATION__RULES_REVIEW.md).
# Armor and structure types, and systems spread one slot to a location (the unit lists them as lines of their own, and a 'Mech counts
# them all together): not items of the kind this check is about.
NOT_AN_ITEM = ("ferro", "endo", "reactive", "reflective", "impact", "heat-dissipating", "ablation", "hardened", "stealth", "lamellor",
               "composite", "reinforced", "ballistic", "quadvee", "tracks", "nullsignature", "voidsignature", "chameleon")
# Rows above 1 slot whose units split the item across locations (the loader joins the parts): runs need not be multiples.
SPLIT_OK = ("improvedjumpjet", "laserheatsink", "cltargetingcomputer", "istargetingcomputer", "isc3masterunit", "clgaussrifle",
            "isc3sensors", "isc3remotesensorlauncher", "mediumbridgelayer", "talons", "isrischyperlaser", "isangelecmsuite",
            "isguardianecmsuite", "isfluidgun", "isc3masterboostedsystemunit", "improvedsrm6", "enhancedlrm5", "radicalheatsinksystem",
            "harjeliiiself-repairsystem", "isnarcbeacon", "isimprovednarc", "watchdogecmsuite")


def strip(n):
    n = n.strip()
    changed = True
    while changed:
        changed = False
        for s in ("(R)", "(OMNIPOD)", "(T)", "(SPLIT)", "(ARMORED)"):
            if n.upper().endswith(s):
                n = n[: -len(s)].strip()
                changed = True
    return n


def collect(table):
    """{table key: Counter of run lengths} over every location block of every unit of the pack."""
    alias = {}
    for k, e in table.items():
        for a in [e["canonical_name"], k] + e.get("aliases", []):
            alias[re.sub(r"[ \-]", "", a).lower()] = k
    runs = collections.defaultdict(collections.Counter)
    totals = collections.defaultdict(collections.Counter)  # key -> Counter of "lines of this item in one unit"
    with zipfile.ZipFile(os.path.join(REPO, "data", "meks.zip")) as z:
        files = [n for n in z.namelist() if n.lower().endswith(".mtf")]
        for n in files:
            blocks, cur = [], None
            for line in z.read(n).decode("utf-8", "replace").splitlines():
                if LOC.match(line):
                    cur = []
                    blocks.append(cur)
                elif ":" in line and not line.startswith("-"):
                    cur = None
                elif cur is not None and line.strip():
                    cur.append(strip(line))
            per_unit = collections.Counter()
            for b in blocks:
                i = 0
                while i < len(b):
                    j = i
                    while j + 1 < len(b) and b[j + 1] == b[i]:
                        j += 1
                    key = alias.get(re.sub(r"[ \-]", "", b[i]).lower())
                    if key:
                        runs[key][j - i + 1] += 1
                        per_unit[key] += j - i + 1
                    i = j + 1
            for key, c in per_unit.items():
                totals[key][c] += 1
    return runs, totals, len(files)


def main():
    table = json.load(open(os.path.join(REPO, "mechsim", "equipment.json")))["entries"]
    runs, totals, n_units = collect(table)
    bad_multiple, looks_multi = [], []
    for key, c in sorted(runs.items()):
        e = table[key]
        k = e["slots"]
        if any(v in key for v in VARIABLE):
            continue
        if k > 1 and key not in SPLIT_OK:
            off = {r: n for r, n in totals[key].items() if r % k}
            # a few unit files carry a slip or a prototype variant that shares the row: only a row that most of its units
            # disagree with is wrong (more than 10 percent of them, and at least 3 units)
            if sum(off.values()) >= 3 and sum(off.values()) > 0.1 * sum(totals[key].values()):
                bad_multiple.append((key, k, off))
        if k == 1 and e.get("category") != "ammo" and not any(v in key for v in NOT_AN_ITEM):
            t = totals[key]
            # every unit that has it lists exactly g lines (g above 1), in at least 5 units: one item of g slots
            if len(t) == 1 and sum(t.values()) >= 5 and next(iter(t)) > 1:
                looks_multi.append((key, next(iter(t)), dict(t)))
    wrong_core = [(k, want, table[k]["slots"]) for k, want in CORE_SLOTS.items() if k in table and table[k]["slots"] != want]
    wrong_tons = [(k, want, table[k].get("tonnage")) for k, want in CORE_TONS.items() if k in table and table[k].get("tonnage") != want]
    print(f"{n_units} unit files, {len(runs)} table rows met")
    ok1, ok2 = not bad_multiple, not looks_multi
    print(("  ok    " if ok1 else "  FAIL  ") + "every multi-slot row meets only runs that are a multiple of its slot count")
    for b in bad_multiple:
        print("        ", b)
    print(("  ok    " if ok2 else "  FAIL  ") + "no 1-slot row is always met as a run of 2 or more lines (a placeholder count)")
    for b in looks_multi:
        print("        ", b)
    ok3 = not wrong_core and not wrong_tons
    print(("  ok    " if ok3 else "  FAIL  ") + "the rows the Core tables size agree with them (slots, machine gun array tonnage)")
    for b in wrong_core + wrong_tons:
        print("        ", b, "(item, the book's value, the table's)")
    print("all checks passed" if ok1 and ok2 and ok3 else "FAILED")
    return 0 if ok1 and ok2 and ok3 else 1


if __name__ == "__main__":
    sys.exit(main())
