#!/usr/bin/env python3
"""Packs MegaMek's files of every ground unit that is not a 'Mech (vehicles, infantry, battle armor, ProtoMechs) into data/units.zip, beside data/meks.zip.

    python tools/make_unit_pack.py --mmdata /path/to/mm-data     # a checkout of github.com/MegaMek/mm-data, commit 8100b7b6

Story text and pictures inside the files are left out (the engine never reads them); MegaMek's licence header stays in every file. A file whose type
is out of scope (the owner, 2026-12-22: trains, airships, fixed wing, gun emplacements) is not packed. The rest are, even those the engine still
refuses for a piece of rare gear: the unit list says why. Licence: CC BY-NC-SA 4.0, non-commercial (CREDITS.md). The zip is written the same way every
time (sorted, one date), so making it again changes nothing."""
import argparse, os, re, zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FOLDERS = ("vehicles", "infantry", "battlearmor", "protomeks")
STORY = re.compile(r"<(capabilities|overview|deployment|history|notes|manufacturer|primaryFactory|systemManufacturers|systemModels|fluffimage|imagefile)>.*?</\1>\r?\n(\r?\n)?", re.S | re.I)
LEFT_OUT = ("rail", "maglev", "airship", "fixed wing", "station keeping", "station_keeping")


def field(text, name):
    m = re.search(rf"<{name}>\s*(.*?)\s*</{name}>", text, re.S | re.I)
    return m.group(1) if m else ""


def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--mmdata", required=True); a = ap.parse_args()
    base = os.path.join(a.mmdata, "data", "mekfiles")
    out, skipped = [], []
    for folder in FOLDERS:
        for d, _, names in os.walk(os.path.join(base, folder)):
            for n in sorted(names):
                if not n.endswith(".blk"):
                    continue
                p = os.path.join(d, n)
                text = open(p, encoding="utf-8", errors="replace").read()
                if field(text, "motion_type").lower() in LEFT_OUT or field(text, "UnitType").lower() in ("gunemplacement", "fixedwingsupport"):
                    skipped.append(n); continue
                if "CC BY-NC-SA" not in text:
                    raise SystemExit(f"{p}: no licence header")
                out.append(("units/" + os.path.relpath(p, base).replace(os.sep, "/"), STORY.sub("", text)))
    out.sort()
    target = os.path.join(ROOT, "data", "units.zip")
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for name, text in out:
            z.writestr(zipfile.ZipInfo(name, (2026, 1, 1, 0, 0, 0)), text, zipfile.ZIP_DEFLATED, 9)
    print(f"{len(out)} unit files, {os.path.getsize(target) / 1e6:.1f} MB; left out as out of scope: {len(skipped)} ({', '.join(skipped)})")


main()
