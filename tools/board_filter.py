"""Boards with terrain the engine does not play yet, left out of the website AND the desktop download (the owner, 2026-11-17: "Maps that have non
functional bits (Bridges, elevators) should be excluded from the web version"; 2026-12-25: "I'd keep the broken maps out of both"). Both builds
use this one rule, so their map lists match and the two can play each other online."""
# engine/core/src/terrain_rules.rs UNSUPPORTED_FEATURES, and the names the board reader knows (board_parser.rs KNOWN_FEATURE_NAMES)
UNSUPPORTED_TERRAIN = {"bridge", "bridge_cf", "bridge_elev", "fuel_tank", "fuel_tank_cf", "fuel_tank_elev", "fuel_tank_magn", "elevator"}
KNOWN_TERRAIN = {"woods", "jungle", "rough", "rubble", "sand", "mud", "swamp", "water", "road", "pavement", "building",
                 "bldg_elev", "bldg_cf", "bldg_class", "bldg_armor", "bldg_basement_type", "bridge", "bridge_cf", "bridge_elev",
                 "fuel_tank", "fuel_tank_cf", "fuel_tank_elev", "fuel_tank_magn", "magma", "hazardous_liquid", "fortified",
                 "impassable", "elevator", "planted_fields", "arms", "legs", "ground_fluff", "foliage_elev", "fluff",
                 "bldg_fluff", "road_fluff"}


def nonfunctional(text):
    """The terrain names in a .board file's text that do not work (empty: the board is fine)."""
    found = set()
    for line in text.splitlines():
        parts = line.split('"')
        if not line.startswith("hex ") or len(parts) < 2:
            continue
        for item in parts[1].split(";"):
            name = item.split(":", 1)[0].strip().lower()
            if name and (name in UNSUPPORTED_TERRAIN or name not in KNOWN_TERRAIN):
                found.add(name)
    return found
