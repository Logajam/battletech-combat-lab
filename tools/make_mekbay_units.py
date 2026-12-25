"""
tools/make_mekbay_units.py - the table that turns a MekBay saved force into units (the owner, 2026-12-02: "start studying the force list problem").

A MekBay saved force names a stock 'Mech only by its catalog UUID (no name, no MUL id). MekBay's catalog is public
(https://next.mekbay.com/online-assets/generated/units.zip, MegaMek's unit data, every unit file named <uuid>.mtf / .blk, plus a
unit-summaries.json with chassis, model, tons), but its server sends no CORS headers, so a web page cannot read it. So this tool turns it
into a small table the Lab page loads when a force is read:

    python tools/make_mekbay_units.py [--zip PATH | --download] [--out engine/lab/web/mekbay_units.json]

  {"v": 2, "built": "<date>", "units": [[uuid, "Chassis Model", tons, 1 for a Land-Air 'Mech or QuadVee], ...],     the 'Mechs (.mtf)
   "others": [[uuid, our unit's id, suits (0: as the unit says), "its old name" when another unit stands for it], ...],   vehicles, infantry, ...
   "strange": [[uuid, "Chassis Model", "Aero" | "Building" | ...], ...]}                                              what BattleROM has no rules for

The page matches a 'Mech's name against the Lab's own unit list ("chassis model", or "chassis (clan name) model", which is how MekBay writes an
Inner Sphere name's Clan one), so nothing there depends on unit file names or build ids. The other types are matched by id: our files carry
MekBay's ids, and data/unit_twins.tsv says which unit stands for a file that was left out, and how many suits it had (the owner, 2026-12-23). A name the Lab does not have is reported to the player by name. Only facts are copied (a UUID, a name, a weight), no unit file.
Read the catalog again after MekBay's catalog changes (the table is dated).
"""
import argparse
import csv
import datetime
import json
import os
import re
import sys
import urllib.request
import zipfile

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
URL = "https://next.mekbay.com/online-assets/generated/units.zip"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--zip", help="a downloaded units.zip")
    ap.add_argument("--download", action="store_true", help="download it (about 36 MB) from next.mekbay.com")
    ap.add_argument("--out", default=os.path.join(REPO, "engine", "lab", "web", "mekbay_units.json"))
    a = ap.parse_args()
    path = a.zip
    if not path:
        if not a.download:
            sys.exit("give --zip PATH or --download")
        path = os.path.join(os.environ.get("TMPDIR", "/tmp"), "mekbay_units.zip")
        req = urllib.request.Request(URL, headers={"User-Agent": "Mozilla/5.0 BattleROM-tools"})
        with urllib.request.urlopen(req, timeout=300) as r, open(path, "wb") as f:
            f.write(r.read())
    z = zipfile.ZipFile(path)
    names = set(z.namelist())
    ours = {}                                         # MekBay's id -> [our unit, suits, old name]
    with zipfile.ZipFile(os.path.join(REPO, "data", "units.zip")) as pack:
        for n in pack.namelist():
            ours[re.search(r"<uuid>\s*(\S+)", pack.read(n).decode("utf-8", "replace"), re.I)[1]] = [n]
    with open(os.path.join(REPO, "data", "unit_twins.tsv"), encoding="utf-8") as f:
        for _, stands, name, uuid, suits in list(csv.reader(f, delimiter="\t", quoting=csv.QUOTE_NONE))[1:]:
            if stands.startswith("units/"):
                ours[uuid] = [stands, int(suits or 0), name]
    rows, others, strange = [], [], []
    for u in json.loads(z.read("unit-summaries.json")):
        name = f'{u["chassis"]} {u["model"]}'.strip()
        if u["uuid"] + ".mtf" in names:
            rows.append([u["uuid"], name, u["tons"]] + [1] * (u["subtype"].startswith(("Land-Air", "QuadVee"))))
        elif u["uuid"] in ours:
            others.append([u["uuid"], *ours[u["uuid"]]])
        else:
            strange.append([u["uuid"], name, u["type"]])
    for r in (rows, others, strange):
        r.sort(key=lambda r: r[1].lower())
    os.makedirs(os.path.dirname(a.out), exist_ok=True)
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump({"v": 2, "built": datetime.date.today().isoformat(), "units": rows, "others": others, "strange": strange}, f, ensure_ascii=False, separators=(",", ":"))
    print(f"{len(rows)} 'Mechs, {len(others)} other units, {len(strange)} BattleROM has no rules for -> {a.out} ({os.path.getsize(a.out) // 1024} KB)")


if __name__ == "__main__":
    main()
