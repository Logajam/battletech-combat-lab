# BattleROM

BattleTech battles in your browser: play them yourself, against a bot or a friend online, or let the bots fight many
battles and read the results.

**Status: alpha.** An early version: expect bugs.
**Play it at https://battlerom.com/**. Bugs and ideas: this repository's issue page, or the "Suggestion / bug report" button on the site.

## Build it

The engine is Rust (`engine/`); the pages are in `engine/lab/web` and `engine/wasm/web`.

```
cd engine && cargo build --release
engine/target/release/combatlab     # the desktop program: it opens in your web browser
python tools/build_web_lab.py       # the website, into web_lab/
```

## Licence

GNU GPL v3 or later (`LICENSE`). Units and boards are MegaMek Data, (C) The MegaMek Team, CC BY-NC-SA 4.0: see `CREDITS.md` and `licenses/`.
An unofficial fan project, not affiliated with Microsoft, Topps or Catalyst Game Labs. No rulebook text is included.
