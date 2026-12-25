# Weapon name widths (names, abbreviations, ammo types)

Work in progress: standardising the names of weapons, equipment and ammo for the weapons grid and the Weapons tab,
before any code changes. No engine or page code was changed.

- `weapon_name_widths_v3.xlsx`: the current sheet (names by width, Words, Shortening rules, Ammo types, Dropped, Changes).
- `make_v3.py` (builds v3 from `make_v2.py` and the owner's edited workbook) and `make_v2.py` (builds from the equipment table).
  The scripts still point at the paths they were run from (`/root/.claude/uploads/...`, the session scratchpad); the same
  input files are kept in `input/`. Point the `SRC` / `HIS` / `OUT` constants at them to re-run.
- Source of names: `mechsim/equipment.json`; ammo types from `engine/core/src/ammo.rs`.
