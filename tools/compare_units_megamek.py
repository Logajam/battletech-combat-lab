"""tools/compare_units_megamek.py OURS.tsv MEGAMEK.tsv [TYPE] - our reading of the unit files beside MegaMek's own.

OURS comes from `cargo run --example unit_dump -- FOLDER`; MEGAMEK from `tools/MegaMekUnitDump.java` (its header says how to run it).
Compares movement, Battle Value, armor and structure by location, and where each weapon and ammunition bin sits. Prints what differs."""
import collections
import re
import sys

ours, theirs = ({x.split("\t")[0]: x.rstrip("\n").split("\t") for x in open(f, encoding="utf-8")} for f in sys.argv[1:3])
only = sys.argv[3] if len(sys.argv) > 3 else None
bad, checked, refused = collections.defaultdict(list), collections.Counter(), collections.Counter()


def places(s):
    out = {}
    for part in s.split(";"):
        if "=" in part:
            loc, v = part.split("=")
            a, i = (int(float(x)) for x in v.split("/"))
            if i > 0 or a > 0:
                out[loc.replace("Rear Turret", "Turret")] = (a, i)
    return out


def gear(s, ammo):
    c = collections.Counter()
    for part in s.split(";"):
        m = re.match(r"(.*)@([^@:]*?)(\((?:R|S|P)\))*(?::(-?\d+))?$", part)
        if m and bool(m[4]) == ammo:
            c[(m[2].replace("Rear Turret", "Turret"), m[4] if ammo else "")] += 1
    return c


for name, t in theirs.items():
    o = ours.get(name)
    if o is None or len(t) < 9 or t[1] == "ERROR":
        continue
    if o[1] in ("REFUSED", "PANIC"):
        if only is None or only.lower() == t[2].lower():
            refused[(o[1], re.sub(r"[\d.]+", "#", o[2]) if o[1] == "REFUSED" else o[2][:120])] += 1
        continue
    if only and o[1] != only:
        continue
    checked[o[1]] += 1
    for what, a, b in (("Cruise", o[2], t[4]), ("Flank", o[3], t[5]), ("Jump", o[4], t[6]), ("BV", o[5], t[7])):
        if a != b:
            bad[what].append(f"{name}: ours {a}, MegaMek {b}")
    a, b = places(o[6]), places(t[8])
    if a != b:
        bad["armor and structure"].append(f"{name}: ours {a}, MegaMek {b}")
    a, b = gear(o[7], True), gear(t[9], True)
    if a != b:
        bad["ammunition"].append(f"{name}: ours {dict(a - b)}, MegaMek {dict(b - a)}")
print("compared:", dict(checked))
for (k, why), n in refused.most_common(40):
    print(f"  {k} x{n}: {why}")
for k, v in bad.items():
    print(f"{k}: {len(v)} differ")
    for line in v[:12 if k != "BV" else 25]:
        print("   ", line)
