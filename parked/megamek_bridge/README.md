# MegaMek bridge - PARKED (the owner, 2026-12-10)

"Full back burner on the bridge. Remove it from the tests. Store it in a nice spot for us to come back to later."
Why: MegaMek has added a hack that mimics walking onto the board; using the bridge means working out how to deal with it.

What is here (nothing is deleted; it all worked when parked):
- `INTEGRATION__MEGAMEK_BRIDGE.md` - the plan, stages B1-B7 and the owner's design calls (read first).
- `java/` - the Java side (`btbridge`), `build.sh`, scenarios; was `megamek_bridge/`.
- `tools/megamek_bridge_games.py`, `tools/megamek_decision_replay.py` - play and replay games.
- `tests/check_bridge_parity.py` - the parity check; it is NOT in `run_checks.py` any more. `tests/check_rust_reference.py --parity` still runs it.

Still in the engine (compiled, harmless): `engine/core/src/bridge.rs` and `btsim decide`.
To bring it back: add `check_bridge_parity.py --quick` to the "engine" group of `tests/run_checks.py`.
