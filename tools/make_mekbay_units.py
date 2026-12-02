"""
tools/make_mekbay_units.py - the table that turns a MekBay saved force into units (Daniel, 2026-12-02: "start studying the force list problem").

A MekBay saved force names a stock 'Mech only by its catalog UUID (no name, no MUL id). MekBay's catalog is public
(https://next.mekbay.com/online-assets/generated/units.zip, MegaMek's unit data, every unit file named <uuid>.mtf / .blk, plus a
unit-summaries.json with chassis, model, tons), but its server sends no CORS headers, so a web page cannot read it. So this tool turns it
into a small table the Lab page loads when a force is read:

    python tools/make_mekbay_units.py [--zip PATH | --download] [--out engine/lab/web/mekbay_units.json]

  {"v": 1, "built": "<date>", "units": [[uuid, "Chassis Model", tons], ...]}   (BattleMechs only: the .mtf files)

The page matches each name against the Lab's own unit list (lab_units name = "chassis model"), so nothing here depends on unit file names or
build ids. A name the Lab does not have is reported to the player by name. Only facts are copied (a UUID, a name, a weight), no unit file.
Read the catalog again after MekBay's catalog changes (the table is dated).
"""
import argparse
import datetime
import json
import os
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
    rows = []
    for u in json.loads(z.read("unit-summaries.json")):
        if u["uuid"] + ".mtf" not in names:
            continue                                  # vehicles, ProtoMechs, buildings (.blk): the engine plays 'Mechs
        name = f'{u["chassis"]} {u["model"]}'.strip()
        rows.append([u["uuid"], name, u["tons"]])
    rows.sort(key=lambda r: r[1].lower())
    os.makedirs(os.path.dirname(a.out), exist_ok=True)
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump({"v": 1, "built": datetime.date.today().isoformat(), "units": rows}, f, ensure_ascii=False, separators=(",", ":"))
    print(f"{len(rows)} units -> {a.out} ({os.path.getsize(a.out) // 1024} KB)")


if __name__ == "__main__":
    main()
