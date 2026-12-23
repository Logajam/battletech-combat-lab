#!/usr/bin/env python3
"""Packs MegaMek's files of every ground unit that is not a 'Mech (vehicles, infantry, battle armor, ProtoMechs) into data/units.zip, beside data/meks.zip.

    python tools/make_unit_pack.py --mmdata /path/to/mm-data     # a checkout of github.com/MegaMek/mm-data, commit 8100b7b6

Story text and pictures inside the files are left out (the engine never reads them); MegaMek's licence header stays in every file. A file whose type
is out of scope (the owner, 2026-12-22: trains, airships, fixed wing, gun emplacements) is not packed. The rest are, even those the engine still
refuses for a piece of rare gear: the unit list says why. Licence: CC BY-NC-SA 4.0, non-commercial (CREDITS.md). The zip is written the same way every
time (sorted, one date), so making it again changes nothing.

TWINS (the owner, 2026-12-23): infantry and battle armor files that are effectively the same unit are packed once, under the plainest name
(tools/unit_twins.py has the test and his words). `data/unit_twins.tsv` lists every file left out (or renamed) with its name, id and squad size, and the one that stands for it: the old names'
search is checked against it, and tools/make_mekbay_units.py finds MekBay's units with it; the kept file names
those it stands for in an <also> line, which the unit list's search reads. Needs cargo: the engine says what each file is."""
import argparse, json, os, re, subprocess, tempfile, zipfile

import unit_twins

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FOLDERS = ("vehicles", "infantry", "battlearmor", "protomeks")
STORY = re.compile(r"<(capabilities|overview|deployment|history|notes|manufacturer|primaryFactory|systemManufacturers|systemModels|fluffimage|imagefile)>.*?</\1>\r?\n(\r?\n)?", re.S | re.I)
LEFT_OUT = ("rail", "maglev", "airship", "fixed wing", "station keeping", "station_keeping")


def field(text, name):
    m = re.search(rf"<{name}>\s*(.*?)\s*</{name}>", text, re.S | re.I)
    return m.group(1) if m else ""


def put(text, tag, value):
    """The text with that tag's value replaced (added after <Model> when the file has none)."""
    block = f"<{tag}>\n{value}\n</{tag}>"
    text, n = re.subn(rf"<{tag}>.*?</{tag}>", lambda _: block, text, count=1, flags=re.S | re.I)
    return text if n else re.sub(r"(</Model>\r?\n)", lambda m: m.group(1) + "\n" + block + "\n", text, count=1)


def without_twins(out):
    """The files that stay, renamed, and the table of those that do not: [(left out, stays)]."""
    files = dict(out)
    with tempfile.TemporaryDirectory() as tmp:
        for name, text in out:
            if name.startswith(("units/infantry/", "units/battlearmor/")):
                p = os.path.join(tmp, name); os.makedirs(os.path.dirname(p), exist_ok=True); open(p, "w", encoding="utf-8").write(text)
        said = subprocess.run(["cargo", "run", "--profile", "checks", "-q", "-p", "btsim_core", "--example", "unit_state", "--", tmp], cwd=os.path.join(ROOT, "engine"),
                              check=True, capture_output=True, text=True).stdout
    platoons, suits, gone = [], [], []
    for path, state, notes in map(json.loads, said.splitlines()):
        f = unit_twins.fields(files[path])
        if path.startswith("units/battlearmor/"):
            suits.append((path, state, f, notes))
        elif state and "field gun" in unit_twins.full(f).lower() and not state["unit_kind"]["pieces"]:
            gone.append((path, "(its file names a field gun it does not have)")); del files[path]
        elif state:
            platoons.append((path, state, f))
    old = {path: unit_twins.full(unit_twins.fields(text)) for path, text in files.items()}

    def keep(path, name, model, others, troopers=None):
        text = put(put(files[path], "Name", name), "Model", model)
        if troopers:
            text = put(text, "Trooper Count", troopers)
        also = sorted({unit_twins.SIZE.sub("", old[x]).strip() if troopers else old[x] for x in others + [path]} - {f"{name} {model}".strip()})
        if also:
            text = put(text, "also", " | ".join(also))
        del files[path]
        to = re.sub(r"\s*\(Sq[dn]\s*\d\)", "", path) if troopers else path
        assert to not in files or to in others, to
        for x in others:
            del files[x]; gone.append((x, to))
        if to != path:
            gone.append((path, to))
        files[to] = text

    for path, name, model, others in unit_twins.platoons(platoons):
        keep(path, name, model, others)
    for path, name, model, troopers, others in unit_twins.suits(suits):
        keep(path, name, model, others, troopers)
    return sorted(files.items()), sorted(gone)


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
    everything, whole = len(out), dict(out)
    out, gone = without_twins(out)
    with open(os.path.join(ROOT, "data", "unit_twins.tsv"), "w", encoding="utf-8") as f:
        f.write("left out\tthe unit that stands for it\tits name\tits id\tits suits\n")
        whole = {name: unit_twins.fields(text) for name, text in whole.items()}
        for a, b in gone:
            f.write("\t".join([a, b, unit_twins.full(whole[a]), whole[a]["uuid"][0], *whole[a].get("trooper count", ("",))[:1]]) + "\n")
    target = os.path.join(ROOT, "data", "units.zip")
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for name, text in out:
            z.writestr(zipfile.ZipInfo(name, (2026, 1, 1, 0, 0, 0)), text, zipfile.ZIP_DEFLATED, 9)
    print(f"{len(out)} unit files of {everything}, {everything - len(out)} of them twins of another, {os.path.getsize(target) / 1e6:.1f} MB; left out as out of scope: {len(skipped)} ({', '.join(skipped)})")


main()
