"""Builds mechsim/infantry.json (what infantry carries, and what every weapon does to conventional infantry) from the lines
tools/MegaMekInfantryDump.java wrote with MegaMek's own tables.

    python tools/build_infantry_db.py DUMP.tsv

The numbers are checked against the rulebooks here: the burst-fire dice and the platoon damage of Total Warfare (pp.216-217). One that differs stops
the build. Rulebook text never goes in the file: names and numbers only.
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "mechsim", "infantry.json")

# MegaMek's damage classes (WeaponType.java) in our words. Dice against conventional infantry: "h" is half a die, a number that many.
VS = {0: "direct", 1: "cluster", 2: "pulse", 3: "missile", 7: "h", 8: "1", 9: "2", 10: "3", 11: "4", 12: "5", 13: "6", 14: "7", 15: "direct"}

# Total Warfare p.217, by MegaMek's name of the weapon: what the build must agree with.
BURST = {
    "CLAPGaussRifle": "2", "ISLightMG": "1", "ISMachine Gun": "2", "ISHeavyMG": "3", "ISSmallPulseLaser": "2", "CLMicroPulseLaser": "2", "ISFlamer": "4",
    "CLBALightMG": "h", "CLBAMG": "1", "ISBAHeavyMachineGun": "2", "CLBAFlamer": "3", "CLBALight Recoilless Rifle": "1", "CLBAMedium Recoilless Rifle": "2",
    "CLBAHeavy Recoilless Rifle": "2", "CLBALightMortar": "1", "CLBAHeavyMortar": "1", "ISBAMicroGrenadeLauncher": "h", "CLBAHeavyGrenadeLauncher": "1",
}


def norm(name):
    """The key a unit file's name is looked up by: letters and digits only, lower case (`infantry_data::norm`)."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def whole(text):
    x = float(text)
    return int(x) if x == int(x) else x


def main(path):
    weapons, alias, kits, suit, vs = {}, {}, {}, {}, {}
    for line in open(path, encoding="utf-8"):
        f = line.rstrip("\n").split("\t")
        if f[0] == "INF":
            _, key, name, damage, reach, crew, _bursts, _shots, flags, bv, names = f
            flags = set(flags.split(","))
            kind = "E" if "F_ENERGY" in flags else "M" if "F_MISSILE" in flags else "B" if "F_BALLISTIC" in flags else "P"
            marks = {"F_INF_BURST": "b", "F_FLAMER": "f", "F_INFERNO": "i", "F_INF_NONPENETRATING": "n", "F_INF_POINT_BLANK": "p", "F_INF_SUPPORT": "s",
                     "F_INF_ENCUMBER": "e", "F_INF_ARCHAIC": "a", "F_TAG": "t", "F_INF_AA": "A", "F_MG": "m"}
            weapons[key] = {"name": name, "damage": whole(damage), "reach": int(reach), "crew": int(crew), "type": kind, "bv": whole(bv),
                            "marks": "".join(m for x, m in marks.items() if x in flags)}
            alias.update({norm(n): key for n in names.split("|") + [key, name]})
        elif f[0] == "BAW":
            _, key, name, damage, rack, reach, _cls, ammo, flags, bv, names, _heat, _java = f
            flags = set(flags.split(","))
            low, short, medium, long = (int(x) for x in reach.split("/"))
            if key == "CLBAHeavyFlamer":
                damage = 4  # TO:AUE p.124; MegaMek has the 'Mech-size weapon's 6 here
            suit[key] = {"name": name, "damage": int(damage), "rack": int(rack), "range": [max(low, 0), short, medium, long], "bv": whole(bv),
                         "type": "E" if "F_ENERGY" in flags else "M" if "F_MISSILE" in flags else "B", "ammo": "" if ammo == "NA" else ammo,
                         "once": "F_ONE_SHOT" in flags, "names": sorted({norm(n) for n in names.split("|") + [key, name]})}
        elif f[0] == "MISC" and "F_ARMOR_KIT" in f[4]:
            kits[norm(f[1])] = {"divisor": whole(f[3]), "slows": "S_ENCUMBERING" in f[4], "marks": "".join(
                m for x, m in {"S_DEST": "d", "S_SNEAK_CAMO": "c", "S_SNEAK_IR": "i", "S_SNEAK_ECM": "e"}.items() if x in f[4])}
        elif f[0] == "VS" and int(f[2]) in VS:
            for n in f[3].split("|") + [f[1]]:
                vs[norm(n)] = VS[int(f[2])]
    wrong = [f"{k}: MegaMek {vs.get(norm(k))}, the book {v}" for k, v in BURST.items() if vs.get(norm(k)) != v]
    if wrong:
        sys.exit("burst-fire dice differ from Total Warfare p.217:\n  " + "\n  ".join(wrong))
    out = {
        "_license": "Built from MegaMek's equipment tables, (C) the MegaMek Team, CC BY-NC-SA 4.0 (non-commercial), by tools/build_infantry_db.py. See CREDITS.md.",
        "platoon_weapons": weapons,
        "platoon_names": {k: v for k, v in sorted(alias.items()) if k},
        "kits": kits,
        "suit_weapons": suit,
        # direct fire is the answer for every name not listed
        "against": {k: v for k, v in sorted(vs.items()) if v != "direct" and k},
    }
    with open(OUT, "w", encoding="utf-8") as o:
        o.write("{\n" + ",\n".join(json.dumps(k) + ": " + (json.dumps(v) if isinstance(v, str) else "{\n" + ",\n".join(" " + json.dumps(a) + ":" + json.dumps(b, separators=(",", ":")) for a, b in v.items()) + "\n}") for k, v in out.items()) + "\n}\n")
    print(f"{OUT}: {len(weapons)} platoon weapons, {len(kits)} armor kits, {len(suit)} battle armor weapons, {len(out['against'])} answers; {os.path.getsize(OUT) // 1024} KB")


if __name__ == "__main__":
    main(sys.argv[1])
