"""Scenarios for the TO:AUE ammo tests (airburst / shaped-charge mortars, MML rounds, Copperhead shells; the owner, 2026-12-13).

Builds three scenario folders through `btsim --setup` and adds them to engine/reference/scenarios.zip (the inputs of
engine/core/tests/to_ammo.rs). The 'Mechs come from data/meks.zip; a unit file is edited IN MEMORY (a temp copy) to load the round the test needs:
  to_mortar      Osteon A (three Clan Mech Mortar-8): three of its six mortar bins become airburst ("Clan Ammo AB Mortar-8")
  to_mml         Akuma AKU-2XK (ISMML9, LRM and SRM bins), against an Atlas
  to_copperhead  Orion ON1-K (Muller) (ISSniper artillery): its Sniper bin becomes Copperhead ("ISSniper Copperhead Ammo")
Usage: python tools/make_to_ammo_scenarios.py --add-to-zip
"""
import json, os, subprocess, sys, tempfile, zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BTSIM = os.path.join(ROOT, "engine", "target", "release", "btsim")
DATA = os.path.join(ROOT, "data")
MEKS = zipfile.ZipFile(os.path.join(DATA, "meks.zip"))


def unit_text(name):
    """The text of a unit file from data/ or from data/meks.zip."""
    p = os.path.join(DATA, name)
    if os.path.exists(p):
        return open(p, encoding="utf-8", errors="replace").read()
    hits = [n for n in MEKS.namelist() if n.endswith("/" + name) or n == name]
    if not hits:
        raise SystemExit(f"{name}: not in data/ or data/meks.zip")
    return MEKS.read(hits[0]).decode("utf-8", errors="replace")


def edited(tmp, name, edits):
    """A temp copy of the unit file with each (old, new, count) text replaced; returns its path."""
    text = unit_text(name)
    for old, new, count in edits:
        assert text.count(old) >= max(count, 1), (name, old, text.count(old))
        text = text.replace(old, new, count)
    path = os.path.join(tmp, name)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)
    return path


def force(team, path, hexl, facing):
    return {"team": team, "mtf": path, "hex": hexl, "facing": facing, "bot": "gladiator", "max_heat": 30}


def build(out_dir, tmp):
    osteon = edited(tmp, "Osteon A.mtf", [("Clan Ammo SC Mortar-8 (omnipod)", "Clan Ammo AB Mortar-8 (omnipod)", 3)])
    orion = edited(tmp, "Orion ON1-K (Muller).mtf", [("ISSniperAmmo", "ISSniper Copperhead Ammo", -1)])
    atlas = os.path.join(DATA, "Atlas AS7-K.mtf")
    akuma = os.path.join(DATA, "Akuma AKU-2XK.mtf")
    scenarios = {
        "to_mortar": [force("Red", osteon, "0808", "SE"), force("Blue", atlas, "1308", "NW")],
        "to_mml": [force("Red", akuma, "0808", "SE"), force("Blue", atlas, "1308", "NW")],
        "to_copperhead": [force("Red", orion, "0808", "SE"), force("Blue", atlas, "1608", "NW")],
    }
    for name, forces in scenarios.items():
        folder = os.path.join(out_dir, name)
        os.makedirs(folder, exist_ok=True)
        settings = {"FORCES": forces, "DEFAULT_BOARD_PATH": "16x17_Grassland_1.board", "SEED": 1, "DEPLOYMENT": "fixed_hexes", "MAX_TURNS": 30}
        spec = os.path.join(folder, "settings.json")
        with open(spec, "w") as f:
            json.dump(settings, f)
        subprocess.run([BTSIM, "--setup", spec, "--write-scenario", folder, "--battles", "0"], check=True, stdout=subprocess.DEVNULL)
        os.remove(spec)
        print(f"built {name}")
    return list(scenarios)


def main(argv):
    if "--add-to-zip" not in argv:
        raise SystemExit(__doc__)
    out, tmp = tempfile.mkdtemp(), tempfile.mkdtemp()
    names = build(out, tmp)
    zpath = os.path.join(ROOT, "engine", "reference", "scenarios.zip")
    with zipfile.ZipFile(zpath) as z:
        keep = {n: z.read(n) for n in z.namelist() if n.split("/")[0] not in names}
    with zipfile.ZipFile(zpath, "w", zipfile.ZIP_DEFLATED) as z:
        for n in sorted(keep):
            z.writestr(n, keep[n])
        for name in names:
            for f in sorted(os.listdir(os.path.join(out, name))):
                if f != "meta.json":   # the reference zip holds config, units and board only
                    z.write(os.path.join(out, name, f), f"{name}/{f}")
    print(f"added {len(names)} scenarios to {zpath}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
