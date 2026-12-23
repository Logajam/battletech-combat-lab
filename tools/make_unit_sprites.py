#!/usr/bin/env python3
"""Copies MegaMek's top-down image of every unit in data/units.zip (vehicles, infantry, battle armor, ProtoMechs) into engine/lab/web/sprites_units/, the
images UNCHANGED (only the file names are made plain), and writes engine/lab/web/spritemap_units.js, the map from a unit's name to its picture with
MegaMek's stand-in picture for each way of moving. The 'Mechs' own pictures are tools/make_mechsprites_all.py's.

    python tools/make_unit_sprites.py --mmdata /path/to/mm-data     # a checkout of github.com/MegaMek/mm-data (data/images/units + mekset.txt)

Licence: CC BY-NC-SA 4.0, non-commercial only (sprites_units/CREDITS.txt, with the artists MegaMek names in mekset.txt). Never relicense them. Run again
after data/units.zip changes."""
import argparse, json, os, re, shutil, zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "engine", "lab", "web")
norm = lambda s: re.sub(r"[^a-z0-9]", "", s.lower())
# the stand-ins MegaMek uses for a unit with no picture of its own (its MekTileset.java), under the words the engine uses for a unit's kind
KINDS = {"tracked": "default_tracked", "tracked heavy": "default_tracked_heavy", "tracked assault": "default_tracked_assault", "wheeled": "default_wheeled",
         "wheeled heavy": "default_wheeled_heavy", "hover": "default_hover", "VTOL": "default_vtol", "WiGE": "default_wige", "naval": "default_naval",
         "hydrofoil": "default_hydrofoil", "submarine": "default_submarine", "infantry": "default_infantry", "battle armor": "default_ba", "protomech": "default_proto",
         "airmech": "default_lam_airmek", "quadvee vehicle": "default_quadvee_vehicle"}

ap = argparse.ArgumentParser(); ap.add_argument("--mmdata", required=True); a = ap.parse_args()
units = os.path.join(a.mmdata, "data", "images", "units")
exact, chassis, credits, head = {}, {}, [], True
for line in open(os.path.join(units, "mekset.txt"), encoding="utf-8", errors="replace"):
    if line.startswith("#"):
        c = line[1:].strip()
        head = head and not c.startswith("The format")      # the credits stand at the top of the file, before the notes on its format
        # an email address in the credit list is left out: the name is the credit
        if head and c and c != "Credits:": credits.append(re.sub(r"\s*\S+@\S+", "", c) or c.split("@")[0])
        continue
    m = re.match(r'^(exact|chassis)\s+"([^"]+)"\s+"([^"]+)"', line)
    if m and os.path.exists(os.path.join(units, m.group(3))): (exact if m.group(1) == "exact" else chassis)[norm(m.group(2))] = m.group(3)

files, names, own, none = {}, {}, 0, 0
def plain(path):
    """The plain file name an image goes under: its folder and name in small letters, digits and underscores."""
    if path not in files:
        n = re.sub(r"[^a-z0-9]+", "_", os.path.splitext(path)[0].lower()).strip("_"); k = n; i = 2
        while k + ".png" in files.values(): k = f"{n}_{i}"; i += 1
        files[path] = k + ".png"
    return files[path]
z = zipfile.ZipFile(os.path.join(ROOT, "data", "units.zip"))
for n in sorted(z.namelist()):
    text = z.read(n).decode("utf-8", "replace")
    field = lambda k: (re.search(rf"<{k}>\s*(.*?)\s*</{k}>", text, re.S) or [None, ""])[1]
    c, full = field("Name"), f"{field('Name')} {field('Model')}".strip()
    # by its own name, else by the names of the files it stands for (<also>, tools/unit_twins.py; MegaMek names a battle armor file with its squad's size)
    called = [full] + [x for x in field("also").split(" | ") if x]
    path = next((exact[norm(x + s)] for x in called for s in ("", "(Sqd4)", "(Sqd5)", "(Sqd6)") if norm(x + s) in exact), None) or chassis.get(norm(c))
    if path: names[norm(full)] = plain(path); own += 1
    else: none += 1
kinds = {k: plain(exact[norm(v)]) for k, v in KINDS.items()}
dst = os.path.join(OUT, "sprites_units"); shutil.rmtree(dst, ignore_errors=True); os.makedirs(dst)
for path, f in sorted(files.items()): shutil.copyfile(os.path.join(units, path), os.path.join(dst, f))
open(os.path.join(dst, "CREDITS.txt"), "w").write(
    "MegaMek top-down unit images, unchanged (only the file names are made plain). (C) The MegaMek Team and the unit image artists, licensed under\n"
    "Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International (CC BY-NC-SA 4.0): https://creativecommons.org/licenses/by-nc-sa/4.0/\n"
    "Source: https://github.com/MegaMek/mm-data (data/images/units, named by mekset.txt). Non-commercial use only; do not relicense.\n"
    "BattleTech, MechWarrior and BattleMech are trademarks of their owners; this is an unofficial fan work.\n\n"
    "Artists named in MegaMek's mekset.txt:\n" + "\n".join("  " + c for c in credits) + "\n")
# one entry for the names that share a picture with a shorter name would save little: gzip does that
open(os.path.join(OUT, "spritemap_units.js"), "w").write(
    "// Unit name -> MegaMek image in sprites_units/, for every unit that is not a 'Mech, and MegaMek's stand-in for each way of moving (made by\n"
    "// tools/make_unit_sprites.py; images CC BY-NC-SA 4.0, see sprites_units/CREDITS.txt). Names have everything but letters and digits dropped, lower case.\n"
    "window.UNIT_SPRITE_MAP = " + json.dumps({"names": names, "kinds": kinds}, separators=(",", ":"), sort_keys=True) + ";\n")
size = sum(os.path.getsize(os.path.join(dst, f)) for f in files.values())
print(f"{len(files)} images ({size / 1e6:.1f} MB); {own} units with a picture, {none} on the stand-in of their kind")
