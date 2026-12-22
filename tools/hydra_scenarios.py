"""Builds the mirror match-ups Hydra is judged on (INTEGRATION__HYDRA.md, Section 4) into engine/fixtures/hy_*.

    python tools/hydra_scenarios.py [--house gladiator|princess] [--later | --duels | --missiles | --gear]

A mirror match-up has the same 'Mechs on both sides, so the pilot is the only difference. Each folder is a scenario for
btsim / tools/hydra_trial.py. Built by the Rust engine (`btsim --setup SETTINGS.json --write-scenario DIR`, the same
setup the Combat Lab uses, checked equal to the Python's by cl1_setup); until 2026-11-20 by the retired Python's
tools/port_scenario.py.

--later (2026-12-19): the LATER-ERA set instead, engine/fixtures/hl_*: 'Mechs from data/meks.zip (3050-3058) that carry
what the 3025 set has none of - MASC and a supercharger, Ultra / Rotary / LB-X autocannon, ECM, a C3 network, TAG and Narc,
XL engines, Clan weapons - so a bot is judged on the gear the engine now plays, not only on 3025 'Mechs.
"""
import json, os, shutil, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LANCE = ["Atlas AS7-K.mtf", "Hunchback HBK-4G.mtf", "Griffin GRF-1N.mtf", "Jenner JR7-D.mtf"]
HEAVY = ["Awesome AWS-8Q.mtf", "Archer ARC-2R.mtf", "Cataphract CTF-3D.mtf", "Catapult CPLT-C1.mtf"]
MIXED = ["Atlas AS7-K.mtf", "Awesome AWS-8Q.mtf", "Archer ARC-2R.mtf", "Hunchback HBK-4G.mtf", "Griffin GRF-1N.mtf", "Dervish DV-6M.mtf",
         "Jenner JR7-D.mtf", "Commando COM-2D.mtf", "Locust LCT-1V.mtf", "Catapult CPLT-C1.mtf", "Cataphract CTF-3D.mtf", "Kintaro KTO-19.mtf"]
SETS = {
    # name: (the 'Mechs of ONE side, the board, the seed that places them)
    "duel_griffin": (["Griffin GRF-1N.mtf"], "16x17_Grassland_1.board", 3),
    "duel_hunchback_woods": (["Hunchback HBK-4G.mtf"], "16x17_Scattered_Woods.board", 4),
    "duel_awesome_hills": (["Awesome AWS-8Q.mtf"], "16x17_Desert_Hills.board", 5),
    "2v2_grass": (["Griffin GRF-1N.mtf", "Hunchback HBK-4G.mtf"], "16x17_Grassland_1.board", 6),
    "4v4_lance_grass": (LANCE, "16x17_Grassland_1.board", 7),
    "4v4_lance_woods": (LANCE, "16x17_Scattered_Woods.board", 8),
    "4v4_heavy_hills": (HEAVY, "16x17_Grasslands_Rolling_Hills_1.board", 9),
    "8v8_valley": (LANCE + HEAVY, "32x17_Caustic_Valley_Lava.board", 10),
    "12v12_valley": (MIXED, "32x17_Caustic_Valley_Lava.board", 11),
}

# the later-era set: unit files are under data/meks.zip (meks/<era>/<name>.mtf), unpacked into a scratch folder for setup
C3_LANCE = ["Avatar AV1-OC", "Owens OW-1", "Centurion CN9-D5", "Hermes HER-4K"]  # C3 Master + three Slaves, MASC, RAC, UAC, ECM, TAG
CLAN_STAR = ["Mad Cat (Timber Wolf) C", "Thresher", "Black Lanner Prime", "Cauldron-Born (Ebon Jaguar) A"]  # UAC, MASC, ECM, Clan lasers
SUPPORT = ["Raven RVN-3L", "Stealth STH-3S", "Exterminator EXT-5E", "JagerMech JM7-F"]  # ECM, TAG, Narc / iNarc, MASC, RAC
LATER = {
    "duel_cataphract_woods": (["Cataphract CTF-3LL"], "16x17_Scattered_Woods.board", 21),  # MASC, LB 10-X, plasma rifle, XL
    "duel_jagermech_hills": (["JagerMech JM7-F"], "16x17_Desert_Hills.board", 22),  # two Rotary AC/5, Guardian ECM
    "duel_hachiwara_grass": (["Hachiwara HCA-4T"], "16x17_Grassland_1.board", 23),  # supercharger, Ultra AC/10, M-Pods
    "2v2_hatchetman_centurion": (["Hatchetman HCT-6D", "Centurion CN9-D5"], "16x17_Grassland_1.board", 24),  # RAC, ECM, MASC
    "4v4_c3_hills": (C3_LANCE, "16x17_Grasslands_Rolling_Hills_1.board", 25),
    "4v4_clan_woods": (CLAN_STAR, "16x17_Scattered_Woods.board", 26),
    "8v8_valley": (C3_LANCE + SUPPORT, "32x17_Caustic_Valley_Lava.board", 27),
}

# the duel lab (--duels, 2026-12-22): cheap mirror duels of many 'Mechs, for judging one unit's own decisions (heat, ammunition, weapons,
# range) over hundreds of battles; a change that shows here still has to hold in the team sets
DUELS = {
    "warhammer": (["Warhammer WHM-6R"], "16x17_Desert_Hills.board", 31),
    "marauder": (["Marauder MAD-3R"], "16x17_Scattered_Woods.board", 32),
    "rifleman": (["Rifleman RFL-3N"], "16x17_Hilltops_1.board", 33),
    "battlemaster": (["BattleMaster BLR-1G"], "16x17_Grassland_1.board", 34),
    "thunderbolt": (["Thunderbolt TDR-5S"], "16x17_Grasslands_Rolling_Hills_1.board", 35),
    "crusader": (["Crusader CRD-3R"], "16x17_Scattered_Woods.board", 36),
    "stalker": (["Stalker STK-3F"], "16x17_Desert_Hills.board", 37),
    "centurion": (["Centurion CN9-A"], "16x17_Grassland_1.board", 38),
    # jumpers
    "wolverine": (["Wolverine WVR-6R"], "16x17_Desert_Hills.board", 51),
    "shadowhawk": (["Shadow Hawk SHD-2H"], "16x17_Scattered_Woods.board", 52),
    "phoenixhawk": (["Phoenix Hawk PXH-1"], "16x17_Hilltops_1.board", 53),
    "catapult": (["Catapult CPLT-C1"], "16x17_Grassland_1.board", 54),
    "jenner": (["Jenner JR7-D"], "16x17_Grasslands_Rolling_Hills_1.board", 55),
    # pairs: the smallest battles where a unit's choice falls on a friend
    "pair_warhammer_marauder": (["Warhammer WHM-6R", "Marauder MAD-3R"], "16x17_Desert_Hills.board", 41),
    "pair_thunderbolt_rifleman": (["Thunderbolt TDR-5S", "Rifleman RFL-3N"], "16x17_Scattered_Woods.board", 42),
    "pair_battlemaster_wolverine": (["BattleMaster BLR-1G", "Wolverine WVR-6R"], "16x17_Grasslands_Rolling_Hills_1.board", 43),
    "pair_crusader_centurion": (["Crusader CRD-3R", "Centurion CN9-A"], "16x17_Grassland_1.board", 44),
}

# the missile set (--missiles, 2026-12-22): lances that fire over hills and at hexes, for judging what Hydra makes of indirect fire and artillery
MISSILE_LANCE = ["Archer ARC-2R", "Catapult CPLT-C1", "Bombardier BMB-12D", "Jenner JR7-D"]
ARROW_LANCE = ["Catapult CPLT-C3", "Griffin GRF-1N", "Hunchback HBK-4G", "Jenner JR7-D"]
MISSILES = {
    "lrm_hills": (MISSILE_LANCE, "16x17_Desert_Hills.board", 61),
    "lrm_hilltops": (MISSILE_LANCE, "16x17_Hilltops_1.board", 62),
    "lrm_woods": (MISSILE_LANCE, "16x17_Scattered_Woods.board", 63),
    "arrow_hills": (ARROW_LANCE, "16x17_Desert_Hills.board", 64),
    "arrow_hilltops": (ARROW_LANCE, "16x17_Hilltops_1.board", 65),
}

# the gear set (--gear, 2026-12-22): 'Mechs whose gear asks its own question each turn (charge a capacitor, raise a shield, which round to load),
# for judging what Hydra answers; the lances put the same gear on a whole side
GEAR = {
    "cap_awesome": (["Awesome AWS-11M"], "16x17_Desert_Hills.board", 71),
    "cap_hachiwara": (["Hachiwara HCA-6P"], "16x17_Scattered_Woods.board", 72),
    "cap_wolfhound": (["Wolfhound WLF-2X"], "16x17_Desert_Hills.board", 85),
    "cap_blackjack": (["Blackjack BJ2-OX"], "16x17_Hilltops_1.board", 86),
    "cap_lance": (["Awesome AWS-11M", "Blackjack BJ2-OX", "Wolfhound WLF-2X", "Highlander HGN-740"], "16x17_Desert_Hills.board", 73),
    "shield_atlas": (["Atlas III AS7-D3"], "16x17_Grassland_1.board", 74),
    "shield_knight": (["Black Knight BLK-NT-3A"], "16x17_Scattered_Woods.board", 75),
    "shield_lance": (["Atlas III AS7-D3", "Black Knight BLK-NT-3A", "Valiant VLN-3T", "Colossus CLS-4S"], "16x17_Desert_Hills.board", 76),
    "lbx_lance": (["Banshee BNC-8S", "Centurion CN9-D3", "Orion ON1-M-DC", "Enfield END-6S"], "16x17_Desert_Hills.board", 77),
    "lbx_centurion": (["Centurion CN9-D3"], "16x17_Grassland_1.board", 78),
    "mml_lance": (["Hunchback HBK-5SS", "Archer ARC-9K", "Thunderbolt TDR-10M", "Viking VKG-3W"], "16x17_Desert_Hills.board", 79),
    "stealth_lance": (["Warhammer WHM-4L", "Vindicator VND-6L", "Raven RVN-5L", "Anubis ABS-4C"], "16x17_Desert_Hills.board", 81),
    "stealth_emperor": (["Emperor EMP-6L"], "16x17_Grassland_1.board", 82),
    "tc_lance": (["Annihilator ANH-3A", "Guillotine GLT-8D", "Panther PNT-12A", "Goliath GOL-5D"], "16x17_Desert_Hills.board", 83),
    "tc_guillotine": (["Guillotine GLT-8D"], "16x17_Grasslands_Rolling_Hills_1.board", 84),
    "atm_lance": (["Linebacker E", "Highlander IIC 2", "Fenris (Ice Ferret) E", "Uller (Kit Fox) E"], "16x17_Scattered_Woods.board", 80),
}


def unpack_later(sets):
    """A scratch data folder holding the later set's unit files (from data/meks.zip) and the boards; returns its path."""
    import tempfile, zipfile
    out = tempfile.mkdtemp(prefix="hydra_later_")
    names = {m for mechs, _, _ in sets.values() for m in mechs}
    with zipfile.ZipFile(os.path.join(ROOT, "data", "meks.zip")) as z:
        found = {}
        for info in z.infolist():
            base = os.path.basename(info.filename)
            if base.endswith(".mtf") and base[:-4] in names and base[:-4] not in found:
                found[base[:-4]] = info.filename
        missing = names - set(found)
        if missing:
            sys.exit(f"not in data/meks.zip: {sorted(missing)}")
        for name, path in found.items():
            with open(os.path.join(out, name + ".mtf"), "wb") as f:
                f.write(z.read(path))
    for _, board, _ in sets.values():
        shutil.copy(os.path.join(ROOT, "data", board), out)
    return out


def main(argv):
    house = argv[argv.index("--house") + 1] if "--house" in argv else "gladiator"
    later = "--later" in argv
    duels = "--duels" in argv
    missiles = "--missiles" in argv
    gear = "--gear" in argv
    sets, prefix = (GEAR, "hg_") if gear else (MISSILES, "hm_") if missiles else (DUELS, "hd_") if duels else (LATER, "hl_") if later else (SETS, "hy_")
    later = later or duels or missiles or gear
    data = unpack_later(sets) if later else None
    for name, (mechs, board, seed) in sets.items():
        mtf = (lambda m: m + ".mtf") if later else (lambda m: m)
        forces = [{"team": t, "mtf": mtf(m), "count": 1, "bot": house} for t in ("Red", "Blue") for m in mechs]
        settings = {"FORCES": forces, "DEFAULT_BOARD_PATH": board, "SEED": seed}
        if data:
            settings["DATA_DIR"] = data
        out = os.path.join(ROOT, "engine", "fixtures", f"{prefix}{name}" + ("" if house == "gladiator" else f"_{house}"))
        os.makedirs(out, exist_ok=True)
        spec = os.path.join(out, "settings.json")
        with open(spec, "w") as f:
            json.dump(settings, f)
        btsim = os.path.join(ROOT, "engine", "target", "release", "btsim")
        subprocess.run([btsim, "--setup", spec, "--write-scenario", out, "--battles", "0"], check=True, stdout=subprocess.DEVNULL)
    if data:
        shutil.rmtree(data)

if __name__ == "__main__":
    main(sys.argv[1:])
