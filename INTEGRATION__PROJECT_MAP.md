# Mech-vs-Mech Integration — Project Map

Single source of truth for the project's state, Daniel's decisions and the standing instructions.
Section 0 = where we are and the open work (read first). Sections 1-3 = scope, turn structure, the four
piles. Section 4 / 4a = open items and readings by topic, arcs. Section 5 = Daniel's decisions
(implementation may not override). Section 6 = every bot decision point, the Princess clone, the Memo.
Section 7 = standing instructions. The Change Record is `INTEGRATION__CHANGE_RECORD.md`; the session
history is `INTEGRATION__HISTORY.md`; task write-ups are `INTEGRATION__TASK_SPECS.md`; the Rust translation plan
is `INTEGRATION__RUST_PORT.md`; what a battle's state is: `INTEGRATION__STATE.md`.

**Naming:** `mechsim/` and `pathfinder/` hold the two source projects' modules; `INTEGRATION__*` = this
project's files. Never let one source project's file overwrite the other's same-named file.

---


## 0. WHERE WE ARE (2026-11-24, end of session 35; backlog lines re-checked against the code 2026-12-01) — read this first

**Daniel plays the BROWSER version (the website), 2026-11-24: "I'm exclusively using the browser based version for now."** A fix reaches him only when the
website is published (`tools/publish_public.py --push`, then `tools/publish_web_lab.py --push`); test play fixes on the browser build (`check_web_play.py`).

**Pick up here (2026-12-01):** still open: Daniel's scope call on GROUND TARGETING (see the KNOWN ISSUE under P15 below; Section 4 engine pass item 4); the parked fire-screen ideas B6-B8 (`reference_art/battlerom_ui/parked_fire_screen_B6_B7_B8.patch`); PLAYER_DECISIONS Section 24 items 9, 12, 14, 22, 23, 26-28 and the Section 25 audit list; the engine-pass leftovers (Forced Withdrawal, on hold; the TO:AR moves); the optional Initiative Die (wish list). Newest additions to the backlog: P17 and P18 (2026-11-29) and the laser insulator rule (Section 4 known issues, 2026-11-25). The answer key is retired as a standard (Daniel, 2026-11-24); the guard is the reference list `engine/reference/battles.txt` (68 battles). The session 35 / 36 pick-up note that stood here is word for word in the Change Record, 2026-12-01. Session 26's pick-up note is in INTEGRATION__HISTORY.md.

This section is the current state and the open work, nothing else. The story of how it got here is in
`INTEGRATION__HISTORY.md` (the old Section 0, word for word, with Daniel's quotes and every number) and
`INTEGRATION__CHANGE_RECORD.md` (every change, newest first). Keep this section short: when something is done,
move its line to the Change Record instead of adding a paragraph here.

**What it is.** `.mtf` units in, turn-by-turn battles on a real hex board under the Core Rulebook, a batch summary
and statistics page out. Any number of units on any number of teams (`config.FORCES`), each driven by one of two
bots: Gladiator (this project's) or Princess (a MegaMek clone); a third, Hydra, and a fourth, CASPAR (MegaMek's Mutual Support bot, Princess-based), exist in the Rust engine only. Daniel owns rules and scope; Claude owns the code
and the GitHub logistics (Section 7).

### Session setup and the checks

- **The engine is Rust (`engine/`):** `cd engine && cargo build --release -p btsim`; batches with
  `engine/target/release/btsim SCENARIO_DIR --battles N`, or `btsim --setup SETTINGS.json [--write-scenario DIR]` to build
  one from settings (the Hydra mirror set: `tools/hydra_scenarios.py`). The Python engine was REMOVED 2026-11-20 (Daniel:
  "dead code the python"; backlog N11; it is in git history, Change Record "PYTHON ENGINE REMOVED"). Its answers are the
  frozen answer key `engine/answer_key.tar.xz`, unpacked into the git-ignored `engine/fixtures/` by
  `tools/unpack_answer_key.py` (run_checks does it); since 2026-11-24 it is only INPUT (units, boards, settings) for `cl1_setup`, `stage6_attach` and
  `cl2_history`, no longer the standard the engine must match (`stage6_battles.rs` was removed). Settings: `engine/defaults/config.json`, their words in
  `engine/defaults/config_notes.json`.
- **The website checks need the WASM target (Daniel, 2026-12-01: "WASM exists. you just need to activate it"):** in any session that will run `check_web_ui.py` / `check_web_lab.py` / `check_web_play.py` / `check_web_tabletop.py` (`run_checks.py` at the Lab-page or engine level, or `--full`), first run `rustup target add wasm32-unknown-unknown` (a few seconds, through the proxy). Without it `check_web_ui.py` is silently SKIPPED with a NOTE, which looks like a pass.
- `pip install -r requirements.txt` (the tools and the art code). The rules library is the private repo `logajam/battletech-rules-index`, cloned
  OUTSIDE this repo (Core Rulebook in `base/core-rules/*.md`, a `[p.N]` marker comes before page N's text;
  `summary/core-rules/*.yaml` is the fast read); never copy its text here (CLAUDE.md). Unzip `data/meks.zip` / `data/maps.zip` outside the repo when needed.
- MegaMek's source, when a rule or the Princess clone needs it: `git clone --depth 1 --filter=blob:none --sparse
  https://github.com/MegaMek/megamek.git` works through the proxy (Section 6, "Princess clone").
- **After any change:** `python tests/run_checks.py` picks the checks from what changed since origin/main (levels:
  docs / art / Lab pages / engine; `--list` says why); `--full` before every merge of code. The engine level: the Rust reference set
  (`check_rust_reference.py`: the 68 battles (62 chosen for event coverage, 6 for BTTT's bot) of the reference LIST `engine/reference/battles.txt` (chosen 2026-11-24 for event coverage; every event type in at least 3, the check fails at zero) from the pool in `engine/reference/scenarios.zip`, logs in `engine/reference/logs/`, events in `engine/reference/events/`;
  `--update` for a Rust change meant to alter results; `--parity` also runs every battle in full under the bridge's
  parity check, a thorough but slower run), the bridge's `check_bridge_parity.py --quick`, the engine's cargo tests (some read the
  frozen answer key's units, boards and settings as inputs; none compares battles with it any more), `check_bv_megamek.py`, `check_lab_server.py --battles 4`, and the website (`check_web_ui.py`, then
  `check_web_lab.py --battles 4`). Heavy checks run one at a time. The turn cap is 100
  (`scenario::STANDARD_MAX_TURNS`, Daniel 2026-11-12); 2 battles reach it: the Asymptote mirror (the
  stall, backlog A1) and a first-version Hydra battle.
  A speed-only change must keep every reference log. A change MEANT to alter results: `--update` on the reference check,
  and say so in the Change Record. Art-only work runs only the three token tests (Section 7).
- Rust bot trials: `tools/hydra_trial.py` (Hydra v the house bot, both seats; `--no-baseline`) and `tools/round_robin.py`
  (every bot v every bot). Every battle is recorded in `trial_records/` as it ends (`btsim --stream`; a crash is recorded
  with its seed and the set goes on; the same command again plays only what is missing); `tools/replay_undecided.py`
  plays only a trial's capped battles on. Daniel: 40 battles a seating for a decision, 400 a match-up to rule out a fluke.
- Show Daniel battles as replays: `btsim ... --history N`, publish the page from `replays/` with the Artifact
  tool, give him the link.

### What is built (details: README, CALL_GRAPH, RULES_REVIEW, BOTS)

| Area | State | Where |
|---|---|---|
| Rules engine | Core Rulebook 'Mech combat: movement and terrain (water, hazards, passive buildings), LOS, ranged, all seven physical attacks, heat, damage / crits / PSRs, every Core weapon and most equipment; TO:AUE / TO:AR terrain and gear; IntOps weapons; ultralights and superheavies. 4,204 of 4,227 MegaMek units load (not the 23 LAMs); 174 of 192 16x17 maps play | `INTEGRATION__*`, `mechsim/`, `pathfinder/`; `INTEGRATION__RULES_REVIEW.md` (fixed F1-F71, open G rows) |
| Multi-unit battles | Teams, Initiative for any number of sides, stacking, domino effect, stitched boards | `INTEGRATION__forces`, `_domino`, `orchestrator.run_skirmish` |
| Gladiator | "Lifetime" move score, Short Grid search, two-ply first mover; in team battles Legate (enemy estimate, fire split), triage tiers, tiered movement order option, fire director option | `_movement_selection`, `_legate`, `_triage`, `_tiers`, `_kill_curve`, `_peril`, `_vision` |
| Princess | The modern MegaMek clone (the v0.50.07 one removed 2026-11-20); group behaviours; Battle Value; T16 heat equipment, unjam, aimed shots; spotting, distant artillery, AMS modes, ammo conservation | `engine/core/src/princess*.rs`, `bot_*.rs`, `battle_value.rs` |
| Choices still stubs | Rate of fire, ammo kind, MASC / supercharger, unjam, capacitors, shields, TAG... (loud, counted) | `INTEGRATION__stubs.py`, Section 6 |
| Output | Batch summary, timing table, replays, battle statistics page (stages 1-3 of 5), saved states (end of a turn) | `_results`, `_timing`, `_replay`, `_stats*`, `_saved_state` |
| Rust engine | The whole engine and both default bots, exact against the Python on 63 fixtures and ~830 random battles; `btsim` batches about 10x the Python's speed a core. Not translated: the switches that are off by default | `engine/`, `INTEGRATION__RUST_PORT.md`, `engine/REVIEW_BRIEF.md` |
| Hydra | Third bot, Rust only: one planner a team, damage priced by a forecast of the battle's end. COMPLETE (Daniel, 2026-11-12: "this concludes building Hydra"). All five planner switches on: ahead of Gladiator and Princess in team battles, level in the duels (400-battle check) | `engine/core/src/hydra.rs`, `INTEGRATION__HYDRA.md` |
| Speed (old) | REMOVED 2026-11-20 with the Python engine (`fastcore/` sped up the Python) | git history |
| Combat Lab art | Skeleton-and-shell faceted models, block library, workbench | `_tokens`, `_shell*`, `tools/token_*`, `INTEGRATION__COMBAT_LAB*.md` |

**Defaults that matter for the bots:** Legate on; fire split "proportional", this turn too; triage on (since
2026-11-08); Gladiator's target = Princess's choice borrowed (`STUB_GLADIATOR_TARGET = "princess_plan"`; the fire
director "kill_curve" is level with it, not better); big guns fire first; move order = Princess's index (Hydra picks its own, S3). OFF
because they did not win more: Peril in the move score, stacked coverage, herding, cohesion, team value, exchange.

**Yardstick** (Princess Red v Gladiator Blue, 12 v 12, 32 x 17 field, 100 battles, 100-turn cap): with triage
Gladiator 51 / Princess 47 / 2 draws, 'Mechs left 2.32 / 2.39; without, 42 / 56 / 2 (`INTEGRATION__BOTS.md`).
A 20-battle set swings several wins either way - compare against the 100-battle row.

### Open work (the backlog)

In brackets: the item's old "Pick up here" label, under which `INTEGRATION__HISTORY.md` has the full text. Task
write-ups a smaller model can act on are in `INTEGRATION__TASK_SPECS.md` (T numbers).

**P. Daniel's goal list (2026-11-24; his words; mostly NOT yet specced or built; after the answer key, see "Pick up here" above; handed to a stronger model to sort):** read
`INTEGRATION__UI_DESIGN_NOTES.md` (two second-hand design summaries), `INTEGRATION__UI_DECISION_HOMES.md` (every action and its
home, plus the MegaMek bridge section; Daniel's rulings are in Section 10) and `reference_art/battlerom_ui/weapon_grid_sketch.html`
(the fire-phase layout he ruled on). Suggested order: P3a (finish the table: rulebook page and MegaMek class per row, then the
state diagram), P11 (one order format), then P3 / P10 / P2 / P4, P5 (download and website button), P12 / P9 (tournaments and Elo),
P8 (BTTT), P13 / P14 (joke button and community links), P6 / P7 (peer to peer, MegaMek bridge from the website). Daniel's warning:
moving the mockup into the live game "was less than successful", so settle homes on paper first.

- P1. Load custom units (own `.mtf` files) when the Lab runs from the website (browser build). Daniel, 2026-11-29: also from the player's own computer. MAIN ROUTE (Daniel's idea, 2026-11-29): the page asks for the player's custom-unit FOLDER and reads every `.mtf` in it and its subfolders (a `.mtf` is a 'Mech; skip `.blk` and say how many were skipped; skip units our library already has, e.g. when the folder is MegaMek's own data folder). Browser support differs (from memory, TEST FIRST on the browsers that matter): Chrome / Edge / Opera on a computer can ask for a folder (`showDirectoryPicker`), remember it and offer a re-scan button (permission may be asked again each visit); Firefox / Safari only offer the older read-a-chosen-folder-once box (`webkitdirectory`), so the player re-picks each visit; phones and tablets are unreliable, so the fallback there is a zip upload or a multi-file pick / drag and drop. Units read stay in the browser's storage; nothing is uploaded. Groundwork exists: a setup unit may carry its `.mtf` text (`mtf_text`, `engine/wasm/src/lib.rs` `plan_of`, `lab.js`); what is missing is the picker, the checks and the "unsupported equipment" report (see P17).
- P17. BRING YOUR OWN UNITS AND FORCES FROM OTHER APPS (Daniel, 2026-11-29; PLANNING ONLY, nothing built; study of MekBay and Mordel.net, 2026-11-29). GOAL: a player builds a force elsewhere and runs it in BattleROM with little effort. ROUTES, easiest first: (a) P1 file pick of `.mtf` files (any tool, MegaMekLab included). (b) `.MUL` FORCE LOADER: MekBay (github.com/MegaMek/mekbay, GPL-3.0-or-later, its `src/app/utils/mul-file.util.ts`) exports a force as a MegaMek `.mul` (units by chassis + model, crew gunnery / piloting, optional damage); read it in Rust (`engine/core` or `engine/wasm`), match each unit by name to our `.mtf` library, REPORT every unit not found or not supported (never drop one silently), pass crew skills through, skip damage state at first. Our code has no `.mul` reader today. (c) MORDEL.NET IMPORT: read-only REST API (`https://www.mordel.net/api/v1`, `X-API-Key` header, one personal key per member the user pastes in; no OAuth, no delegated access; 120 points a minute; CORS open, so the browser page can call it with the key kept in the browser; `GET /units` pages, `GET /units/{type}/{id}/files/megamek` returns the `.mtf` / `.blk`; FrankenMechs return 422; no forces / lances / `.mul`). Its terms of use were NOT read (the Policy and Reference pages): ask the site's owner before building. (d) MEKBAY ACCOUNT SYNC (units and forces on every device): MekBay syncs over a private WebSocket and login service at mekbay.com (`ws.service.ts`); its server is not in any MegaMek repo and it has no public API, so DO NOT reverse-engineer it: ask the MekBay team (Drake) for a read-only export or API. MekBay's "custom units" are extra unit-server catalogs (a URL serving `units.json`, merged into the catalog); it has NO unit designer in the main repo; a construction beta on next.mekbay.com was not found. Unread, may matter: `megameklab` (the unit designer), `mekbay-data`, `api-data`. RISKS: library coverage (how often a generated force names a unit we lack), unit types (our engine plays 'Mechs; vehicles / infantry / aero must be refused plainly), equipment our engine does not model. FIRST STEP when compute allows: compare MekBay's unit list with our `.mtf` library to measure coverage. Not wanted from MekBay: its BV and rules code (same as MegaMek). Credit MegaMek's `.mul` format in `CREDITS.md` when built.
- P18. PLAY PAGE FLAWS LIST (Daniel, 2026-11-29; BATCHES 1 AND 2 BUILT 2026-12-01, REVIEW PENDING, Change Record: items 1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, the camera items and the inspector's five tabs are done, 12 was already there; STILL OPEN: 4 (beyond the camera centring) and the weapons ring's room for the target; Daniel's own words are in INTEGRATION__UI_FLAWS_2026-11-29.md, the text below is the first paraphrase). LAYOUT: (1) the action button bar sits at the BOTTOM of the map area in every orientation (in landscape / PC the corner placement is far from where the action is). (2) Landscape and PC: the side wings default OPEN (can still be closed to show more map). (3) Landscape and PC: the map takes about 50% of the screen width (about a third today), so its width stays constant when a phone rotates; desktop may get its own rules; may clash with the wings' space, so consider vertical force lists and menu bars. (4) The selected unit and the selected target stay on the map area in every orientation. (5) Buttons scale with the screen (tiny on PC); the weapons layout needs room for the target in the centre (squished on PC): same proportional-layout idea. (6) Map controls could live behind ONE toggle button to save space. (7) WASD map panning in PC mode. (8) Strike button goes next to the weapon list, above the Commit button. (9) The to-hit math is more compact, not full screen width. (10) An expanded placard of the selected unit. CAMERA: it pans (never snaps) to whatever it should centre on; anything selected is centred; clicking a hex makes it the new centre. MOVEMENT AND FIRE TOOLS: (11) turn arrows: show the CURRENT facing as a black arrow among the turn-direction arrows. (12) Fire phase: torso-twist arrows on the active unit, like the turn arrows. (13) Firing-arc lines are too loud: draw only the edges of the side arcs. BUG: (14) the Strike / Alpha Strike button picked only 2 medium lasers on an Asymptote; it should pick 4 (check the pick against the unit's weapon list and arc / range). LOG: (15) the log must include movement-phase events (Daniel is falling and cannot see why); damage events in the movement phase also raise a pop-up when they happen, since that is when the player can rethink the rest of their MP. INSPECTOR (too many tabs; proposed set): 1 Context (the objects in the hex plus the extra actions available there; picking an object targets it and changes the other tabs), 2 Summary (pilot, movement, heat, weapons with ammo counts, critical hits taken, other such as cargo), 3 Armor diagram, 4 Critical hit locations (3 and 4 may merge into a scrolling record sheet), 5 Actions this turn (only what is knowable: fire declared and the to-hit numbers, not the results yet). Several items touch P10 (3D map) and `project_tabletop_goals`; check them against that goal list before building.
- P15. MISSING PRIMARY FEATURES (Daniel, 2026-11-27). ONE PROBLEM, "keep track of what happened in a game exactly": replay a human game + saved game state + branching timelines (the time-travel suite; all sit on P11 / P2 / P4 / E2 (6)). GOAL, in Daniel's order: (1) REPLAY OF A HUMAN-vs-BOT GAME: after the results page, "Watch replay" plays the game just played. BUILT 2026-11-27 (play_session.rs records a History as it is played; the end carries `replay` and `replay_html`; play.js `watchReplay`); REVIEW PENDING. (2) A SAVE FORMAT (FIRST SLICE BUILT 2026-11-27: `RecordingLink` / `ReplayLink`, the end of a played game carries `orders`; a recorded human game replays to the identical battle, tested; SAVE FILE + RESUME BATTLE BUILT the same day: the page keeps the list in the browser, Menu > Save game to a file, Lab > Resume battle / Open game file; layout and what is next: `INTEGRATION__ORDER_FORMAT.md`; REVIEW PENDING): starting conditions + ordered answers (P11) + seeds + engine version + optional snapshots. (3) TIME TRAVEL (REC LAYER: Phase A engine and Phase B view part built 2026-11-27, `engine/lab/web/tt_layer.js`; Phase C meddling and Phase D (the Replay tab is the REC page, Play from here) and Phase F (the desktop Lab: same page code) built the same day; PUBLISHED to the public repo and site 2026-11-27) (FIRST SLICE BUILT 2026-11-27: `{"reseed"}` event, REC button lists questions, Go back here, Back to the earlier / On to the later timeline; `INTEGRATION__ORDER_FORMAT.md` "Time travel"; REVIEW PENDING): cut the record at an earlier turn, new seed, play on (P4). SNAPSHOTS (Daniel's idea, 2026-11-27): a per-phase snapshot of the battle state PLUS every bot's memory block (`BotMemory` in INTEGRATION__STATE.md: Princess / Caspar heat map and posture, Legate's estimate and friends' declared damage, tiers, fire control) restores a game fast; the record stays the truth, snapshots are checkpoints. Test: resume from a snapshot, the rest of the battle must equal the uninterrupted one (the 62 reference battles). Also wanted: (b) PEER-TO-PEER from the browser = P6, BOTH PLAYERS ONLINE AT THE SAME TIME (decided 2026-11-27); (c) LOAD CUSTOM UNITS in the browser = P1. HAND-OFF FOR THE NEXT MODEL (the REC / Replay redesign): `INTEGRATION__TIMELINE_SYNC.md`. PLAY BY EMAIL: DROPPED FOR NOW, stays on the WISH LIST (it needs a mailbox server, or hand-passed order blobs: a turn is a small blob once P11 exists).
- FIXED 2026-12-03 (P20 below): GROUND TARGETING is now an ordinary attack in the Ranged Attack Phase (`hex_attack.rs`). Old issue (Daniel, 2026-11-27): it was only a page flow with no engine attack at an empty hex.
- P20. FIRING AT A HEX IS PART OF THE FIRE PHASE, NOT ITS OWN ACTION (Daniel, 2026-12-03; BUILT 2026-12-03 in `hex_attack.rs` (Change Record "A hex is a target in the fire phase"), REVIEW PENDING; first PARKED: "I'm going to say park targeting hexes. Save how its supposed to work."). The first build (`hex_fire.rs`, now removed, a separate "fire at a hex?" question that offers only an Arrow IV and a thunder LRM) is the WRONG SHAPE. HOW IT IS SUPPOSED TO WORK, in Daniel's words: "Firing at a hex is not a unique and separate action. It happens during the firing phase. You target the hex, and fire at it with weapons. If say a laser is shot it will do nothing at this point. Still gets a to hit roll. Log even says it deals 6 damage. And if we're being funny we say that the ground does not care. If you fire an LRM with landmine ammo, then you still do the tohit roll thing, and if you hit the landmines are placed in the target hex." Then: "Weapons that produce heat and inferno missiles could light some hexes on fire." So: (1) a hex is a TARGET like a unit, chosen in the normal target / weapon declaration (the weapon grid), and ANY weapon in range and arc can be assigned to it; (2) every weapon gets its ordinary to-hit roll (range, firing conditions; which target modifiers a hex has is a rules question for the library: Core pp.182-183, 193, and Tactical Operations for fire); (3) a hit has an EFFECT only if the weapon or round has one: thunder-LRM / mine rounds place a minefield, Arrow IV rounds their area effect, smoke, inferno; an ordinary weapon does NOTHING to the ground (the log must NOT print damage for it); (4) heat-producing weapons (energy weapons, flamers) and inferno missiles may LIGHT FIRES in the hex (rule and chance: look up Core / TO fire rules in the library; woods and buildings matter); (5) the heat and ammunition of the shot are spent as for any shot. Related: the combat report pop-up opens by itself in the fire phase (Daniel 2026-12-03: "Not sure why the combat report popped up"; it opens when shots resolve, over the map and the question box) and may need to stay closed while a question is open. Bots never target hexes.
- P20 FOLLOW-UP, A BUILDING IS ITS OWN TARGET (Daniel, 2026-12-03: "Technically a building is a different target then the hex, even though it has terrain like qualities."; NOT built). The book agrees: a target can be a building, a unit or a hex (Core p.56); each building hex is a separate target, seen if any level of it is seen, immobile -4, no attack direction; from an adjacent hex a ranged attack always hits; cluster weapons that hit roll the best Cluster Hits result (all on p.136). Today `hex_attack.rs` treats a building hex as a hex (no damage to the building; heat toward setting it alight is counted). To build: a third `Aim` (building), damage to its Construction Factor, the adjacent auto-hit and the full cluster, and the page offering the building as a target.
- SPRITE LICENCE (2026-11-27, SETTLED): using every stock unit's MegaMek sprite is allowed; limits: keep the credit, no relicensing, no commercial use. Wording: `CREDITS.md` ("MegaMek's asset licence, CONFIRMED"). Full line: Change Record 2026-12-01.
- P15 WISH LIST (Daniel, 2026-11-27; NOT built): after a meddle, run a full Monte Carlo set from that point to show how the odds of the final outcome changed compared to the original start. (Superseded in scope by P19, the Oracle, which includes this.)
- P19. THE ORACLE: "PLAY OUT THE GAME FROM HERE" (Daniel, 2026-12-01; IDEAS LIST, NOT built, not scheduled; he said "this goes on the ideas list rather than building it now"). One new feature for the time-travel / replay system (P15, P4): from any position of a game, or from a constructed starting position, hand BOTH sides to bots and play the game out many times. USES: (1) FOR A PLAYER, a read on how strong the current game state is and where the outcome shifted: "fast read of your odds right now" (pick the bot for each side and the number of simulations, get the expected win rates back), or a full run from the end state of EVERY turn, drawn as a graph of probable win ratio per turn, so the turn where the odds swung shows. (2) FOR THE CHECKS (Claude's note, same day): a scripted human-v-human game on a fixed seed that forces the features we watch (physical attacks, charges, prone and careful stand, torso twist, arm flip, drawn routes, lateral shifts, jump boosters), then both teams handed to bots and N seeds played out from there, compared with saved logs (`--update` like `check_rust_reference.py`). The reference list already covers every event type through bot choices; this would add the player-only choices bots rarely make. It adds coverage, not speed (the bots still finish the battles: roughly one to two minutes on top of the reference check). HOW IT FITS WHAT EXISTS: the record of a human game replays to the identical battle (`RecordingLink` / `ReplayLink`), a team can be handed to Gladiator or Princess mid-game (`INTEGRATION__ORDER_FORMAT.md`, "Time travel"), and `tests/check_play.py` already scripts a human team through the play calls. OPEN: (a) Hydra, CASPAR and BTTT cannot be handed a team mid-game (they need per-team structures built at the start), so the first version offers Gladiator and Princess only, until the bot-memory SNAPSHOTS of P15 are built (a snapshot restores a game without replaying the record up to the point); (b) the cost of the per-turn graph is turns x simulations battles (about 40 simulations a point is Daniel's rule for a decision); (c) the odds are the odds under the two chosen bots, not under the humans: the page must say so; (d) a change in the number of dice a feature rolls shifts every later battle, so a failing check says "something changed", not what.
- P2. Save the starting conditions of a run to a file, probably with the units in use bundled inside it, so a run can be
  shared easily (and loaded back). DONE (checked 2026-12-01): the Lab's Save run / Open a run file (E7 (a), CL20) carries the setup, battles,
  crashes and dropped unit files; the play page's save file (P15, 2026-11-27) carries starting conditions plus the ordered answers.
  Still open from E7 (a): `btsim` cannot open a run file, and the file does not name the Lab version.
- P3. Play UI: when playing, rely on long presses to open extra options (touch-first; see O1 / `INTEGRATION__BATTLEROM_UI.md`). Daniel's fuller design discussion (second-hand summary): `INTEGRATION__UI_DESIGN_NOTES.md`; reconcile with the BattleROM mockup first.
- P3b. UI SESSION SYNC (2026-11-26): `INTEGRATION__UI_SYNC.md` is the hand-off for the UI session (live page inventory, the new "Yesterday the Map, Today the UI" concept vs the earlier rulings, conflicts, questions for Daniel, build order). Read it before P3 / P3a.
- P3c. THE OVERLAY UI, BUILT (Daniel, 2026-11-26; session 37): the live play page now has the agreed layout (`INTEGRATION__UI_SYNC.md` Section 12) and every item of the build checklist (Section 14; its "Build status" note lists what the engine needed and the choices made). Open: attacking a HEX or a BUILDING (checklist H2-H4) needs an engine feature (building damage, hex targets): Daniel's call. The mockup `reference_art/battlerom_ui/battlerom_frame_mockup.html` (source `frame_build/`) is kept for the next round of improvements.
- P3d. UI IDEAS FOR LATER (Daniel, 2026-11-26; `INTEGRATION__UI_SYNC.md` Sections 13 / 13a): vibration and sounds; enemy-turn replay with the camera following the enemy's move (step by step, a trail) and its shots (the arrow followed, a pop-up with what fired and the to-hit numbers), then back to the player's view; VARIABLE replay speed (longer moves spend less time per hex); movement animation (bases hop from hex to hex, jump over the map); the hexes along an attack line that change the to-hit number highlighted.
- P3a. BEFORE ANY UI GRAPHICS: write the play UI's interaction/state diagram (every decision, transition, context action and
  confirm path), then audit it against the Core Rulebook (library, pages cited) so every legal action has a discoverable
  control. Source: `INTEGRATION__UI_DESIGN_NOTES.md` section 6.
  FIRST STEP (Daniel, 2026-11-24, next session): list EVERY decision a player can make and give each one a HOME (which screen
  part: map, placard, expanded placard, detail sheet / Inspector, action cluster, long press, menu). Start from
  `INTEGRATION__PLAYER_DECISIONS.md` Sections 4-9 and 12-14 (the existing decision audit; its Section 24 is Daniel's bug list)
  and the vocabulary in `INTEGRATION__BATTLEROM_UI.md` Section 2. Daniel's warning: moving the mockup into the live game was
  "less than successful", so settle homes on paper first, then build. Output: one table file; Daniel rules on the conflicts.
  DRAFT 2 (2026-11-24, same day: Daniel's weapon-overlay ruling, rows F26-F30 and the MegaMek section; see the file's Section 10 item 2 and the live sketch `reference_art/battlerom_ui/weapon_grid_sketch.html`). DRAFT 1 WRITTEN 2026-11-24: `INTEGRATION__UI_DECISION_HOMES.md` (about 110 rows, Section 10 lists the rulings needed). The
  on-screen data sheet is going away: its job moves to the Inspector (long press), Daniel 2026-11-24. Section 12 adds what the MegaMek bridge expects to be sent. REVIEW PENDING.
- P11. ONE ORDER FORMAT (Daniel, 2026-11-24: "saving, sharing and branching for free is the winning combo"): one typed,
  versioned schema for every decision answer (move, fire with twist / flip / ammo / mode, physical, switches), used by live
  play (`play_answer`), the MegaMek bridge (`pick_json`, `decl_json`, `phys_json`, `path_steps`), bots, saved games and
  replays. A saved game = starting conditions + the ordered answer list (P2); an alternate timeline = that list cut at an
  earlier turn (P4). Starts from `human_bots.rs` `Decision` / `Controller` (already the typed list; its `Choice` catch-all is
  free text and must become typed fields). Needs: a schema version from day one, input validation, the 68 reference battles
  unchanged. FIRST SLICE BUILT 2026-11-27 (`RecordingLink` / `ReplayLink`, a recorded human game replays to the identical battle; `INTEGRATION__ORDER_FORMAT.md`, see P15; REVIEW PENDING). First step: compare `play_answer` with the bridge's shapes and write the schema from the decision-homes table
  (`INTEGRATION__UI_DECISION_HOMES.md`). Build order: after P3a, before P2 / P4.
- P4. Alternate timelines in a game (branch from an earlier turn and play on; ties to the "going back in time and changing
  history on a separate branch" note in Section 0 and the saved-state work, CL6). FIRST SLICE BUILT 2026-11-27 as P15 step 3 (the
  `{"reseed"}` event, REC layer, Go back here, Back to the earlier / On to the later timeline; REVIEW PENDING); what is left is listed in P15.
- P5a. BTTT IS BACK AND MAY GO PUBLIC (Daniel, 2026-11-25: "We have permission to use BTTT live now."): restored to main from `archive/bttt_removal.patch`, the publish holds are lifted, the next publish ships it (with the batch of engine changes; Daniel: no push to live yet, a UI session first).
- P5. KEEP THE DOWNLOAD UP TO DATE and add a download button to the website (Daniel, 2026-11-24). Rebuild on the `downloads`
  branch each time code changes; the public-repo front-page link (E6) is still held until Daniel says so. STATE (checked 2026-12-01):
  `CombatLab-alpha-3.zip` was built 2026-11-25 (it includes BTTT; Daniel, 2026-12-01: BTTT is allowed to be live, so that is NOT a hold); the website has no download button yet. Daniel, 2026-12-01: STORE THE ZIP ON THE PUBLIC REPO, fetched the same way he fetches it from the private repo (the `downloads` branch). Daniel, 2026-12-01: a download button is fine so long as the program and the website stay IN SYNC on the live site (same build for both; plan: one publish step builds the zip and the site from the same commit and both show the same build stamp).
- Secondary wants (Daniel, 2026-11-24, same day):
  - P6. NEXT ACTUAL GOAL (Daniel, 2026-12-01: "going multiplayer online is our next actual goal"). Plan so far: lockstep (each browser runs the same engine and exchanges only the ordered answers, `INTEGRATION__ORDER_FORMAT.md`), WebRTC data channel, signalling by pasted code or QR (no server of ours), a public STUN server for address discovery, dice seed built from both sides, simultaneous declarations committed then revealed; a TURN relay (a small server) only for networks STUN cannot cross. STEP 1 BUILT 2026-12-01 (REVIEW QUEUE `s38-seats`): `seat_link.rs` routes each team's questions to its own machine and relays answers (two-thread test passes; Change Record 2026-12-01). Daniel's rulings 2026-12-01 (rows O1-O9 in `INTEGRATION__UI_DECISION_HOMES.md` Section 9a): one Play online button, shared Units tab, each player fills their own team under a user name, both press Play, reconnect in the Menu; ONE TEAM PER PLAYER, bot allies and more than two players wait for a joint design. STEP 2 BUILT 2026-12-01 (REVIEW QUEUE `s38-online`): `online.js`, `lab_online.js` and the router in `play.js`; `tests/check_web_online.py` passes. Next: try it between two real devices, then a relay Worker for blocked networks, commit-then-reveal for declarations, reconnect test. Peer-to-peer connection from the website ("pier to pier"). Needs the player UI up to snuff first (P3 / O1); not a
    concern yet.
  - P7. Bridge connection to MegaMek from the website (the bridge exists for the desktop, `INTEGRATION__MEGAMEK_BRIDGE.md`).
  - P8. DONE (Daniel, 2026-12-01: "P8 is done already"; the step walker and the BTTT-style bot are built, see P15 and P16 below; the text that follows is the study's record). BTTT raid ("go through BTTT's pockets for loose change"): look at what BTTT does that we don't; study its bot ("kidnap
    their bot") and decide whether it is worth adding to the bot collection; borrow its beveled hexes for level changes. Source:
    https://github.com/Raptor007/BTTT (Daniel: keep what we take; he warned the author; BTTT's bot defends the hexes in a
    head-to-head "trial of possession"). Licence: none found (per GPT, to be confirmed by
    reading the repo); with no licence the author keeps all rights, so get the author's written OK (a repo issue or message)
    before copying code or art, or re-implement the ideas ourselves. Credit it in `CREDITS.md` either way.
    READ 2026-11-24 (session 36; the clone is at `/home/user/raptor007/bttt`, OUTSIDE this repo, never copy from it). **Licence: confirmed none** (no LICENSE file, nothing in `ReadMe.txt`;
    the project is GPL-incompatible to copy from). **Its bot** (`Sources/BotAI.cpp`, 654 lines, original, not MegaMek-derived): a one-turn greedy expected-damage bot. Movement walks a path toward
    each enemy one step at a time (turn when the enemy leaves the front arc, step forward, walk round obstructions; never backward; all six jump facings) and scores EVERY position along it:
    damage x to-hit `(11 - max(0, TN-2))/11` x cluster factor, divided by `1 + 0.25 x the enemy's movement` while that enemy has not moved, x1.5 behind the target, plus small bonuses (closer 0.1/hex,
    height 0.01, trees +1, partial cover +0.5 / +1.25 once the enemy has moved, defence-movement bonus, a PSR-risk penalty for running or jumping damaged, MASC / supercharger streak penalty) doubled into
    the score. Firing drops the lowest damage-per-heat weapon until predicted heat stays under net heat + 5 (always at least one shot; spots for indirect fire when nothing else shoots); torso twist
    by trying centre / left / right. Mech to move is picked AT RANDOM (its own FIXME); no team coordination, no look-ahead. **Verdict:** a weak baseline opponent, not a strong bot; its ideas worth
    testing inside our bots are the "enemy has not moved yet" discount and damage-per-heat weapon dropping (cover is already in ours, Daniel). Its sounds (`Sounds/*.wav`) are MechWarrior-like: do NOT use.
    Other BTTT ideas filed in C7 (optional rules to check, 3+ teams, biome maps, UI ideas). See P15 (the step walker, built) and P16 (the bot, built 2026-11-25).
  - STEP WALKER (BUILT 2026-11-24, session 36; REVIEW QUEUE `s36-stepwalk`; `step_walk.rs`, routes walked as drawn since 2026-11-25). Full text: Change Record 2026-12-01.
  - P16. BTTT-STYLE BASELINE BOT (BUILT 2026-11-25, session 36; REVIEW QUEUE `s36-bttt`; `bttt.rs`, `btsim --bttt TEAM`; a weak baseline, not a bot to improve unless Daniel asks). Description: `INTEGRATION__BOTS.md`; trial numbers and full text: Change Record 2026-12-01.
  - P9. Grand tournament: start an Elo ranking for all the mechs (`tools/round_robin.py` is the nearest existing tool; needs a
    plan for the bot used, scenario, and seeds, and a progress file per the long-set SOP).
- P10. 3D TABLETOP MAP VIEW (REVERSES the 2026-11-24 "flat, squashed, nothing stands up" version; Daniel, 2026-11-25: "And yes it does reverse it.
  You convinced me."). Goal (Daniel): the feel of sitting at a table looking at the map. Design record, step list and open points are in the
  Change Record entry of 2026-11-25 (map mockups); mockups: `reference_art/battlerom_ui/battlerom_tabletop_mockup.html` (v2, SVG) and
  `battlerom_holotable_mockup.html` (v3.1, WebGL / three.js r128, the real boards: 16x17 sheets, 2x1 / 1x2 / 2x2 splices up to 4x4, the 32x17
  file, 50x50 blank). DECIDED: a real perspective camera; hexes rise by level as stacked tiles; HOLOTABLE skin (translucent sides, grid floor,
  "reach into the scifi tropes") with a wood table as an option; units stand on a raised HEX base (a hex, so the facing shows as a side) that
  takes no more than 3/4 of the hex and grows with the unit's weight (about 1/2 for a light 'Mech), two levels high as a stand-in for a 'Mech's
  height until there is real art, with MegaMek's top-down sprite flat on top, turned to the facing; trees ring an occupied woods hex so the
  terrain still shows; the placards become CARDS lying in front of the unit at a fixed size on the table, shrinking with the camera and collapsing
  to a tag below a readable size; tiles that hide a unit, the route or the target fade to glass (cut-away); drop-lines from a raised base to a
  ground footprint; every occupied hex outlined in its team colour, the selected one white. CAMERA: one finger pans; two fingers pinch, twist
  and pan together with the ground held under the fingers; two fingers moving up or down together tilt (0-70 degrees); a tilt button; full 360
  degree spin; mouse right-drag orbits, wheel zooms; presets. Renderer: WebGL (three.js, MIT, vendored, credited in `CREDITS.md`) with the
  top-down SVG renderer kept as the fallback and the Top-down option. SCOPE (Daniel: "just the map display, with a bit of placard work"): unit
  control, dock, weapon panel, report and strips stay; every `draw*` of `play.js` that paints on the map goes through a projection layer; the
  browser tests call a picking function instead of clicking SVG shapes. BUILD ORDER: (1) a projection layer ("hex label to screen point and
  scale", "screen point to hex"), the SVG renderer first, nothing changes visibly; (2) the WebGL board, terrain and camera, no units; (3) units,
  outlines and the route / reach / arrows / range overlays; (4) cards, hex labels, cut-away; (5) gestures, looks, phone layouts. DATA (Daniel,
  Galaxy S22 Ultra, 2026-11-25): 60 fps average and the slowest 1% at 16.8 ms at 2x pixels on both 32x34 (1,088 hexes) and 64x68 (4,352
  hexes), 34 to 40 draw calls: map size does not matter. Re-run on Adaptive refresh (120 Hz screen), 64x68: 102 fps average, slowest 1% 16.8 ms
  (one missed frame in a hundred; likely the per-frame label / card updates and the layer rebuild on zoom: skip label updates mid-gesture and reuse the
  elements in the build), so the headroom is real. DECIDED (Daniel, 2026-11-25): one finger pans when the thing touched is a hex (a drag that starts on a unit is the drag-to-move preview); the card
  placard change is accepted; replay gets the same viewer later (a side quest: the focus is the human GUI, "so that people feel good about controlling
  their game"). HEIGHTS (Daniel, 2026-11-25): a hex is 1.25 in flat to flat, a level is 0.5 to 0.75 in in table terrain, a 'Mech is 2 levels tall and a
  table model fits the hex with little room to spare; our bases are deliberately smaller and the level height may be subdued. The mockup's relief
  slider is calibrated in inches a level (default 0.34 in, up to about 0.75); trees, buildings and the 2-level base all use the same level height, so
  the picture agrees with the rules at any scale (a 4-level building is twice a 'Mech's height). BEVEL (Daniel, 2026-11-25: "Bevel level changes slightly
  towards the lower level ... would also help say 'This way down' ... in 2D from above"): every tile edge with a lower neighbour (or the board edge) slopes down a
  little (cap slab per pattern of lower edges, `capGeo` in the mockup); the Top-down camera stays an option and shows the slope as shading. GLASS (Daniel, 2026-11-25: "hexes floating over other hexes"): tile sides were about 60% see-through;
  now a Glass slider, default 40% (Daniel: "at about 40% I can still see through them, but they also have presence"); the holo look comes from the grid lines, rim and floor. Relief and Glass are
  DISPLAY preferences (the game's Menu, View, remembered on the device, like the looks), not rules Options. WOODS (Daniel, 2026-11-25: "heavy is both darker green with 3 trees. Light is lighter
  green with 2 trees one smaller than the other"): light = lighter ground tint and two trees, one smaller; heavy = darker tint and three; ultra-heavy (level 3, none on the shipped boards) darker still
  with four; an occupied woods hex gets a ring of small trees, 4 / 6 / 7 by weight.
  TERRAIN ART (Daniel, 2026-11-25; built in the mockup v3.6, a "Terrain gallery" map shows every type): WATER is an anti-hill (the ground sits below the level by the depth, a translucent surface at the level, light
  lines tie surface to ground); ROADS are continuous (the `road:1:36` exit mask, bits N, NE, SE, S, SW, NW, else joined to neighbouring road or pavement); PAVEMENT a slab with a curb where it ends; ROUGH and RUBBLE
  low-poly rocks; MAGMA lava (animated) and crust (cracks); HAZARDOUS LIQUID a purple pool with bubbles; BUILDINGS "square greyish hills", a grey block at its `bldg_elev` levels, more opaque than hills (shade by
  `bldg_cf`), nothing finer for now; JUNGLE round canopies; SAND dunes; SWAMP, MUD, ICE, SNOW tints; FIRE (slow low-poly flicker) and SMOKE (drifting, shifting transparency); MINES a flat sprite on the hex; a BLOWN-OFF
  LIMB a symbol in the hex corner; unit bases are SOLID, not glass. Round 2 (Daniel, 2026-11-25): water outlines were too bright and stacked, so only the shoreline and its corner posts are drawn, dim, and the interior grid is faint, letting the lake bed show; roads that cross a
  level get a RAMP wedge on the lower hex (a one-sided bevel; a symmetrical one on both hexes is not built) and the higher hex keeps a square edge there; buildings are one joined mass (full-hex blocks) with a roof slab
  and a parapet rim (Daniel: "buildings lost their square tops": if true rectangular roofs were meant, say so); rough rocks smaller; fire about a level high; smoke thicker and no taller than 2 levels; JUNGLE has a
  trunk, a double canopy and vines; round (ball) trees are an alternative to cones (Display options, Trees: Conifer, Round, Mixed); RUBBLE is a collapsed building: big chunks, broken slabs and the odd rusty girder. Round 3 (Daniel, 2026-11-25): the road RAMP is SHARED ("if you share the ramp you save available area in both hexes"): the higher hex keeps its normal bevel, the lower adds a short narrow wedge (0.3 to 0.9 of a hex
  apothem, 0.55 of a hex wide, only for a step of about one level); a heavy 'Mech base (0.75 of the hex) can still touch the wedge; HEX BUILDINGS stay ("Lets keep hex buildings"), with WINDOWS on the outer
  faces (a few lit) and a LEVEL LINE (band) at every internal floor ("Buildings do have distinct internal levels"). Building RULES (units inside, floors, basements, `bldg_cf`, `bldg_class`) are a later job: the
  cut-away is the natural way to show a unit inside (the block fades to glass when occupied); the shipped boards carry `bldg_elev`, `bldg_cf` and, in the pack, `bldg_basement_type`. ENGINE STATE (checked 2026-11-25): active = hazardous liquid (`hazards.rs`, a damage roll), jungle, sand, rubble, swamp, mud (`terrain_rules.rs`), smoke
  (`smoke.rs`, light / heavy until a turn); NOT modelled = fire terrain, minefields, ice, snow, rapids, a limb lying on a hex, so that art is gallery-only until the rules exist. The shipped boards hold none of the
  jungle / sand / swamp / mud / rubble / ice / snow / fire (the 346-board pack does). OPEN: the two-placard design (DECISION_HOMES Section 10); an LOS line must come from the engine; the Lab map preview and the replay viewer could share the renderer later; the holo palette must keep
  clear of the movement colours (Walk is cyan). BUILD STATUS (2026-11-25, session 36): STEP 1 DONE (the projection layer, REVIEW QUEUE `s36-mapview`): `engine/lab/web/mapview.js` (`MapView.create(svg)`: `centre`, `pts`, `setBoard`, `layers`, `k`, `fit`, `focusOn`, `zoom`, `panBy`) holds the flat SVG view moved out of `play.js`, which no longer touches the viewBox; 33 screenshots of a scripted battle (deploy, move order, waypoints, zoom, fit, target, fire) are the same before and after (`tests/play_page_visual.js`, `tests/compare_shots.py`). STEP 2 DONE (REVIEW QUEUE `s36-tabletop`): `engine/lab/web/tabletop.js` (the WebGL board, terrain art and camera, from the approved mockup, taking the engine's board JSON) and the vendored `three.min.js` (r128, MIT), loaded LAZILY by `MapView.setMode("3d")` (the flat page never downloads them; no WebGL = the flat map stays, with a card); in the page: Menu, View, "Tabletop view (preview)" (remembered, or `?view=3d`), a tilt button, wheel zoom, one finger pans, right-drag orbits, two fingers pinch + twist + pan with the ground held under them and tilt together, a long press on a hex opens its card (`hexAt`). It draws the BOARD ONLY (the flat SVG layers step aside), so it was a PREVIEW then. DEFAULT VIEW (Daniel, 2026-11-25: "3D is the way to go. 2D is the fallback."): with no choice made the play page opens in 3D; a device without WebGL keeps the flat map quietly (a card only when 3D was asked for); `?view=top` or Menu, View picks the flat map and it is remembered. Files shipped by `tools/build_web_lab.py` / `publish_web_lab.py` (now 11 pages in `main.rs`). `tests/check_web_tabletop.py` (in `run_checks.py`'s web checks) drives it in headless Chromium with software WebGL. NOT YET: road exit directions (the board export drops the mask of `road:1:36`, so roads join neighbouring road / pavement hexes), fire / smoke / mines / limbs (no data), tree height from `foliage_elev` (the export drops it), display settings in the Menu (the module takes relief, glass, bevel, trees, skin; the page uses the defaults). STEP 3 DONE (2026-11-25, `s36-units3d`): every map drawing in `play.js` (units, outlines, route, reach, turn arrows, range bands, deploy, targets, to-hit pills, shot and attack lines, aim) now uses label-based calls (`at`, `P`, `HP`, `sc` = `MV.at / pt / hexPts / scale`): the flat view is the same drawing (scale 1), the 3D view projects the same marks over the board and draws them again when the camera moves (`hooks.camera`); units are WebGL pieces (a hex base, bigger for a heavier 'Mech, in the team colour, with MegaMek's top-down picture turned to the facing; `mechsprites.js`, made by `tools/make_mechsprites.py`; a plain figure when there is no picture); the placard is a card of fixed WORLD size (it shrinks as the camera pulls back and drops its bars when small); the cut-away focuses on the units and the route being planned. `PAGES` is now 12. STEP 4/5 DONE in part (same day): hex numbers in 3D (only where a hex is big enough to read), drop-lines from a unit on a raised hex to the table, Menu, View, "Tabletop looks" (height of a level, glass, trees, table, bevel; remembered on the device, `bm_t_*`); a polygon with a corner behind the camera is left empty (it had painted the screen). LEFT: phone layout polish (upright / landscape), the cut-away tuned on real play, (2026-11-25, REPLAY DONE: `INTEGRATION__replay_viewer.html` has a 3D button, shown only when `tabletop.js` can be fetched from beside the page, so in the Lab and the website and not in a saved file opened alone; it loads the same three.js / `tabletop.js` / `mechsprites.js`, draws units as table pieces with a tag above, trails and heat map projected; wheel, drag, right-drag and two fingers move the camera; the looks follow the play page's saved settings.) Phone / UI layout polish is Daniel's next project (hold). Build after P3a.
- P12. TOURNAMENT / BATTLE-SERIES SETUP IN THE LAB, no Claude needed (Daniel, 2026-11-24): set up a series of battles or a
  tournament to run in sequence, up to massive runs that sort every mech by Elo (feeds P9). Plan: a Lab "Tournament" page: pick
  the pool (all mechs, or filters: weight, era, BV band), format (round robin, or Swiss / adaptive pairing so thousands of
  mechs need roughly N log N battles, not N squared), battles per pairing with sides swapped (side bias), bot, map,
  seeds; it runs in the background through the existing resumable record path (`btsim --stream`, `trial_records/progress/`,
  the long-set SOP) and shows a live Elo table you can export. Build on `tools/round_robin.py` / `tools/fair_duels.py`.
  DECIDED (Daniel, 2026-11-24): every pairing swaps sides; Elo is BV-BLIND (it never sees Battle Value). Purpose: the ratings
  feed Daniel's valuation system (`battle_value.rs`), e.g. by comparing each mech's Elo with its BV to find over- and
  under-valued mechs. So keep per-mech records (win / loss / draw, damage, turns) beside the rating, not just the rating.
  Open: duels (1v1) versus lance fights may rank differently; which pairings to use is a design question for the plan.
  Huge runs belong on the desktop build (native speed), not the browser build.
- P13. JOKE: a "Pay Your Bills" button on the website's front page (Daniel, 2026-11-24), in the gold "Premium content" mobile-game
  sheen (shimmer sweep, bevel, glow). It leads to a page saying the program is free (GPL v3 or later) and suggesting a
  donation to charity instead. Daniel picks the charity (no payment is taken by us, no tracking). Keep it small and
  obviously a gag; check it reads well on a phone and in the dark look.
- P14. COMMUNITY CROSS-LINKS research (Daniel, 2026-11-24; feeds P13's page): find (a) charities with a BattleTech link (e.g.
  charity drives or events run by the community), (b) artists for hire in the BattleTech community, (c) content creators.
  Output: a short "Elsewhere in the community" page. Rules for the research: list only what a live page confirms (date and URL
  checked per entry); public businesses, official channels and people who advertise their work, not private individuals; the
  wording is Daniel's (he may endorse whom he likes); artists and creators may ask for removal; no artwork copied, links only. Daniel approves the final list.
- Context: the newest download is alpha-3 (`downloads` branch, `CombatLab-alpha-3.zip`, 2026-11-25, private: includes BTTT); alpha-2 (public) predates all work since 2026-11-14.

**O. BattleROM play screen (Daniel's design, 2026-11-21; NOT scheduled: design stage)**
- O1. THE FRONT END FOR PLAYER-CONTROLLED FORCES: designed as an interactive phone-first mockup, saved at
  `reference_art/battlerom_ui/battlerom_play_mockup.html`; the words for each part of the screen, Daniel's decisions and the
  ideas-for-later list are in `INTEGRATION__BATTLEROM_UI.md` (read it before touching the Lab's play pages). Needs: the engine
  queries listed there (section 6), the setup list screens in the Win95 look, a decision on the BattleROM name and a new
  repo, and Daniel's answers to its section 8. All numbers in the mockup are samples.
- O2. BATTLEROM FIRST PLAYABLE SLICE (2026-11-21, built; REVIEW PENDING; THE BROWSER BUILD WORKS TOO since 2026-11-22, Section 18 of the same
  file): a person plays a team against bots in the Combat Lab, desktop or browser (set a team's bot to Human, press Play; `engine/lab/web/play.html`). Engine: `core/src/human_bots.rs`,
  `core/src/play_session.rs`; Lab calls `play_start` / `play_poll` / `play_answer`. Status table and the ordered list of what is
  NOT built (waypoints, charge / DFA, stand-up button, weapon modes and ammo order, equipment switches, spot / TAG / artillery,
  take-control in replay, declaration order, the mockup's look, the browser build, saving a game): `INTEGRATION__PLAYER_DECISIONS.md`
  Section 16 (second pass, Section 17: charge / DFA, stand up, route preview, weapon modes, ammo bins, equipment switches, End
  Phase question, spot, TAG, artillery aim, firing arcs, detail sheet, looks, colour-blind mode). Still not built: waypoint
  steering (DONE 2026-11-25: the unit walks the route as drawn, Section 4), going prone, ejection / voluntary shutdown, hex-only artillery, placard placement, sprites, formatted combat report,
  and (Daniel: skip) take-control / declaration order / option changes (5), the browser build (7); saving a game is "spare compute".
  The audit of every player decision and Daniel's answers: the same file, Sections 1-15.

**N. Daniel's list of 2026-11-20 (in this order unless he says otherwise; decisions in Section 5, same date)**
- N1-N6 (Daniel's list of 2026-11-20): ALL BUILT 2026-11-20 (Narc homing ammo, Princess's spotting and artillery, AMS and ammo conservation, Princess v0.50.07 removed, Configure unit / team windows, C3 networks). Full text with the not-ported notes: Change Record 2026-12-01; the builds themselves: Change Record 2026-11-20.
- N7. UNDERWATER MOVEMENT AND FIRING: WAITS ON DANIEL (2026-11-20). Core's underwater combat is built (F36 / G6); the gap is
  TO:AUE's 'Mech UMUs (submarine-like movement under water). Plan, rules found and four design questions: TASK_SPECS T17.
  Needs Daniel's water-movement notes from his other conversation (C7b) first.
- N8, N9: BUILT 2026-11-20 (leg hits lost to partial cover in the bots' estimate; charging after a backward step). Full text: Change Record 2026-12-01.
- N10. SPECIAL AMMUNITION: ALL CORE OPTIONS BUILT 2026-12-02 (Change Record "The rest of the Core ammunition options"): autocannon armor-piercing, precision, caseless and flak; semi-guided LRMs (direct fire); acid SRMs; Arrow IV smoke, inferno and thunder; thunder LRMs (with fire hexes, thinning smoke and minefields); all chosen per bin (Configure unit). HEX FIRE BUILT 2026-12-02 (a person aims an Arrow IV or thunder LRM at any hex; Change Record "Firing at a hex"). LEFT: distant Arrow IV fire at a hex; drawing fire and minefields on the board; clearing minefields (p.156); setting woods alight with inferno SRMs (p.123); semi-guided indirect fire and its partial-cover leg rule; iNarc ECM / haywire / Nemesis pods; the Arrow IV homing TAG surcharge in BV (Core errata v0.1); bots choosing any of the new rounds.
- LATER / ONLY WITH AN OPTION: Evading movement (TO:AR p.16: +1 to be hit, +2 heat, no attacks; a TacOps rule);
  searchlights (with a night option); Tactical Genius (a special pilot ability, not in the indexed books).

**H. Hydra - still to improve** (Claude's own list, Daniel 2026-11-21: "make a note for yourself on the improvements
hydra still needs"; the second pass's story and numbers: `INTEGRATION__HYDRA.md` "The new rules, second pass")
- H1. A VALUE FOR A ROUND OF AMMUNITION (first). A round is worth its expected use later; Hydra prices damage now and spends
  ammo for free. Evidence: its own distant artillery aim (fire whenever priced damage > 0) fired 5x as often and lost the
  trade (damage ratio 1.28 / 1.57 v 1.87 / 1.82 with MegaMek's aim), and LRM units plink indirectly at TN 8-10. Feeds: the
  fire choice (Gladiator's knapsack under Hydra), a Hydra-priced artillery aim (then retire the borrowed MegaMek one), the
  ledger's guns (ammo left). Measure: rounds spent per point of damage, and wins.
- H2. HIDING FOR A SPOT THAT NEVER COMES. The mover counts a hidden hex's indirect fire when a friend sees the enemy NOW;
  that friend may move away or not spot. Arrow IV lance: 796 hidden turns holding fire in 40 battles. Ideas: weigh the
  spotter by whether it has moved; let the spot plan and the mover agree (move order: spotter first, S3); count a spot
  only from a friend whose own best spot this is.
- H3. C3 STANDOFF. The network's value is long guns standing back while a partner holds line of sight; Hydra brawls, so
  the measured gain is 3-6%. Partners are taken where they stand (unmoved ones too). Ideas: move the forward node first;
  test on bigger maps (32x17) where long range exists. Enemy networks use the 4% prior: measure them from their attacks.
- H4. STALEMATES AT THE CAP. A lone cornered Archer v two Gladiator 'Mechs trading lasers at 9 hexes to turn 100 (both
  bots holding back); hydra_nowait_red 8v8 valley reaches the cap since 2026-11-21. Look at the endgame when Hydra is
  outnumbered: hold, close, or withdraw.
- H5. 8v8 VALLEY SLIPPED in the second pass (21-11 -> 19-17, 40 seeds): check with more seeds before reading anything in.
- H6. Small things seen on the way: the Forecast's coarse step makes even sides' margins 0 (both fall in one step, prices
  floor out); the indirect estimate takes an unmoved enemy at a walk; the spotter value counts only when no friend sees
  the enemy (a better-placed second spotter is worth nothing to it).
- H7. RAC UNJAMMING (Daniel, 2026-11-21: "Add it to the list"). Hydra has no unjam decision: it uses the shared stub
  (`stubs::stub_unjam`, STUB_UNJAM on), so every jammed Rotary AC is declared at the start of the Movement Phase unless
  prone or shut down, and that 'Mech is then held to stand still / walk BEFORE Hydra plans its move (p.183). Build:
  price "unjam this turn" as the gun's worth to the Forecast over the turns left (chance of clearing at Gunnery + 3)
  against what the walk-only limit costs this turn (the best running / jumping move's value lost); decide per 'Mech
  inside the team plan. Princess / CASPAR use MegaMek's rule (`princess_declare_unjam`: walking move, expected damage < 5).

**R. Research: fair duels** (Daniel, 2026-11-19/20; `tools/fair_duels.py`, Change Record 2026-11-20 "FAIR DUELS")
- FAIR for every bot (each bot's score within 0.5 +- 0.09 over 120 battles; 480 a pair, every map x edge x bot three times):
  Archer ARC-2R v Catapult CPLT-C1; Awesome AWS-8Q v Bombardier BMB-14K; Awesome AWS-8Q v Cataphract CTF-3LL; Commando COM-2D
  v Locust LCT-1V (the pilot's); Clint CLNT-2-3T (Denton) v Trebuchet TBT-5N; Wolfhound WLF-1B v Hoplite HOP-4B; Chameleon
  CLN-7V v Koschei KSC-3L; Locust LCT-3V v Sentinel STN-3K; Locust LCT-1V v Sentinel STN-1S; Banshee BNC-3MC v Wolverine
  WVR-6M; Javelin JVN-10F v Shadow Hawk SHD-2K; Javelin JVN-10F v Von Rohrs VON 4RH-5; Jenner JR7-D v Scorpion SCP-1N; Koschei
  KSC-3L v Jenner JR7-F (Smith). Even overall but split by bot (e.g. Atlas AS7-S2 v Hammerhead: Hydra 0.40, Princess 0.60).
- VALUE SYSTEM (`tools/duel_value.py`, 2026-11-20): BV corrected by each 'Mech's numbers predicts never-fought duels better
  than BV (mean error 0.12 v 0.16, 80 pairs); a 'Mech's own battle rating is far better still (0.045). Durability is most of
  duel strength; short-range damage next; speed little.
- VALUE SYSTEM ROUND 2 (2026-11-20; `duel_value.py battery` / `fit2`, 48,000 battles on 3,000 random pairs): from the engine's
  own numbers (`btsim profile`), random held-out pairs: BV 0.152 mean error, value system 0.125, BV + numbers + match-ups 0.114
  (noise floor 0.07); never-seen 'Mechs: 0.137 v 0.100. Next: the fitted value as a per-'Mech table Daniel can read; CASPAR's
  range curve skips variable-damage weapons (Snub-Nose PPC, VSP, Heavy Gauss) - check MegaMek's DamageProfile.
- NEXT (not started): the BV question proper - fit a duel-strength model (ratings v BV and v the unit's numbers) and show where
  BV is off and by how much; more pools (TRO 3039, Clan); 2 v 2 to see whether duel fairness carries to teams. A duel is not
  the battle BV was built for (forces), so read any BV correction with that in mind.
- CONTROLLED TESTS (PARKED 2026-11-20 for engine work; hardened and ferro-lamellor DONE, stealth waits on T16; Daniel 2026-11-20): measure one feature by editing it onto known 'Mechs, everything
  else unchanged, the way the Lab's unit editor does (it writes a changed .mtf; a script can do the same). Daniel's calls:
  FREE UPGRADES ("I build the designer that way on purpose to allow illegal designs for such testing"); HARDENED ARMOR FIRST
  (same points, armor type switched); FULLY CHAOTIC DICE, not paired seeds ("the bots make decisions based on how heavy their
  armor is. Once one moves to a different spot the seed no longer matters"); tripods are harder (the editor has no switch).
  Plan: ~20 base 'Mechs across classes and styles, original and edited copy each v the same 10 opponents, 16 battles a pair
  (about 6,400 battles), restart-safe via `fair_duels.run_cells`; report the rating change per 'Mech and whether x2 is right.
  Daniel: hardened also costs -1 Running MP (and +1 PSR, Core p.202), so it is not a clean armor test. Proposed: a third
  version C = original + only the hardened penalties (a test-only engine switch, off by default; the .mtf cannot do -1 run):
  B - A = the rules-as-written package, C - A = the penalty, B - C = the armor (absorption + the TAC -2). ~9,600 battles.
  DECIDED (Daniel): "May as well go with rules as written": A v B only, no engine switch. Optional cheap extra D = standard
  armor doubled per location (.mtf only; Daniel: "also not quite the same": no TAC -2, no run/PSR penalty, single points
  differ): B - D = the rule's other parts. Included unless Daniel drops it (~3,200 more battles).
  DONE 2026-11-20 (Change Record "CONTROLLED TEST OF HARDENED ARMOR"): hardened +1.18 log-odds, doubled +1.07, BV says +0.70;
  the formula with hardened counted x2 predicts +1.18.
  FERRO-LAMELLOR DONE 2026-11-20: +0.69 log-odds, about x1.6 armor (hardened about x2.2); BV predicts +0.18. Daniel: reactive
  and reflective depend on the opponent's weapons (and some damage types reactive is for are not active yet): not tested.
  Next: heat sinks, jump, TC. CORRECTION: stealth armor DOES work (equipment_systems::active_stealth: +1 medium / +2 long,
  10 heat, needs live ECM; absorbs as standard), ALWAYS ON while the ECM works (the 2026-10-19 "default on"; no bot toggle).

**A. Gladiator - the bot**
- **A1. The move score does not see a win, a clock or the walk back** (review 2026-11-10; [000000 (a)], [0]
  anti-stall). One cause behind the end-game stand-off, the mirror stall and the cap draws: the score has no
  enemy HP in it (a kill earns only its damage points), waiting costs nothing, and a spot far out of range keeps
  the full future term. To build as a switch and A/B (spec T1). Daniel's ruling stands: no special last-enemy mode.
- A2. Triage knobs: the 25% share, the weights (hot x2, cool x1.5), peak v mean [000000 (b)] - after A1 (T7).
- A3. Physical attack value in the move score looks about 2x high [000000 (j)] - probe first (T4).
- A4. Cohesion groups the force but does not win [00000]; team value / exchange re-tested, no gain. Re-test after A1.
- A5. Peril leftovers [000000 (c)-(i)]: arcs for units that stand still; smoke rebuild of the visibility table
  (`vision.invalidate` exists, nothing calls it); the ~2x turn cost; Legate reading terrain; holding back until
  the force can engage together; tiered movement order refinements.
- A6. Team awareness topics [0000] (Daniel's designs, to talk through): drawing fire for a weak unit, movement
  order, active choices priced in one currency, indirect fire and spotting (also settles `STUB_MISSION_KILL`).
- A7. Research decisions [3, 4, 8]: rate of fire, MASC, ammo kind, ammo conservation, PPC capacitors, the
  future-capability Memo (Section 6); placeholders `TARGET_HEAT_WORTH`, `TASER_` / `TSEMP_` / `IMP_EFFECT_WORTH`.
- A8. Not priced in movement scoring [6, 7]: attack-caused PSRs, mud's -1, hull-breach risk (G21: DON'T BUILD
  YET, Daniel). (AUDIT 2026-11-17: "being pushed off the board edge" was stale for Gladiator - it has priced it since
  2026-10-20: its own push / charge / DFA by `displacement_worth`, the enemy's push next to it through the physical
  planner in `move_eval`, and, moving first, the enemy's charge / DFA in the two-ply reply (`move_select` modeled_reply);
  1 off-the-map loss in 100 WHM v JVN battles. HYDRA did not price an unmoved enemy's charge / DFA: fixed the same day,
  `hydra::edge_risk`, always on, no switch (Daniel).)
- A9. Measurement (review 2026-11-10): judge A/Bs by a per-battle margin, not win counts (T2); a small scenario
  suite so the bot is not tuned to one roster and field (T3).

**B. Princess clone** [00] - still to clone when the project has the rules: forced withdrawal, artillery / TAG
standoff, sprinting, multi-target fire, unit orders.
BUILDING (Daniel, 2026-11-20; Section 5 "Split fire, indirect fire, on-board artillery"): (1) indirect fire + spotting,
engine then Princess / CASPAR's choices (MegaMek FireControl: indirect mode, `getSpotAction`, MIN_USEFUL_FIRING_DAMAGE 1.0);
(2) on-board artillery: distant Arrow IV (18+ hexes, lands next turn), Princess's ArtilleryTargetingControl; (3) split
fire in the engine (Princess / CASPAR single-target as MegaMek does for an ordinary 'Mech: its MultiTargetFireControl is
only for Multi-Tasker / dedicated gunner / Multi-Trac). Stubs for what Gladiator / Hydra don't use.
FOUND 2026-11-20 (Daniel: "Why wasn't this already included for Princess? What other features are we missing still?"): the
clone was built from MegaMek's `client/bot/princess/` folder; the bot code ABOVE it (`BotClient`, `BotHeatEquipmentManager`,
run for Princess and CASPAR alike) was never ported, and the engine-wide "default on" for heat equipment (2026-10-19) hid it.
Missing from there: STEALTH ARMOR on / off (end of turn: off above a heat of 13 + d7-ish, TSM 'Mechs on while closing / off
adjacent, on when most enemy BV is unseen, else off when the mean distance to the seen enemies <= 5 + 0..4); Null / Void
Signature and Chameleon shed when hot (shutdown range) and restored when cool; radical heat sink used only when needed and
better than even (ours: a fixed 1-on / 1-off cycle for every bot); Nova CEWS (no engine rule). Princess's path extras
(`embellishPath`): RAC unjam by its own rule (ours: STUB_UNJAM for every bot), evade and searchlight (no engine rules).
Aimed / called shot choice (Princess has its own picker). Tactical Genius initiative re-roll (no engine rule). A full
line-by-line audit of `BotClient` + `Princess` + `BotHeatEquipmentManager` is still to do; Gladiator / Hydra stealth by a
Legate-style End Phase forecast ON HOLD (Daniel, 2026-11-20: "we'll hold off on Gladiator and Hydra"). The MegaMek-bot work
is TASK_SPECS T16 (Daniel: for Sonnet). Short-Short as the default search: CLOSED, no (Daniel, 2026-11-20; Section 5).
MegaMek's CASPAR (read 2026-11-12, MegaMek main `c743b3f`; re-read 2026-11-18 at `7fa46c5`): `class Caspar extends Princess`. CLONED
2026-11-18 as the FOURTH BOT, "caspar" (Rust only; Daniel: "incorporate it as a 4th bot"): `engine/core/src/caspar.rs` plus
`princess_modern::choose_as`. It is the Princess clone with MegaMek's Mutual Support doctrine swapped in (formation penalty, cover
bonus, closing tempo in turns at own speed, river charge for a defending force) and Mutual Support deployment / zone-facing for
placed units. Not ported (a simulation has none): aerospace, takeoff / landing, player unit orders, forced withdrawal. Pick it in
the Lab or the website's team bot list, or `btsim ... --caspar TEAM`. Our bots can also meet the real Princess and CASPAR through the bridge (E4).

**C. Rules and units**
- C1. Crippled / forced withdrawal [5] - an option plus a picker override. Crippled DETECTION is built (`is_crippled`, BattleMech Manual definition, `orchestrator.rs`; the battle report records `crippled_at`); the withdrawal behaviour is not started.
- C2. Full building rules, bridges, fuel tanks [7, G22] - Daniel: "probably a discussion first".
- C3. Spotting / indirect fire, C3, special munitions (G16), G18 choices, G12; fire, snow / ice, temperatures;
  LAMs; TO:AR optional weather [11].
- C4. Deferred by Daniel [10]: 'Mech UMUs, the chain whip grapple, industrial tools.
- C5. Rules library: Interstellar Operations is not indexed yet (T9); TechManual skipped for now (the unit editor's
  construction numbers wait on it). (Audit 2026-11-17: "refresh the zip" is obsolete - the zip was removed 2026-11-13 and
  the rules repo, with TO:AUE and TO:AR, is read directly.)
- C6. Other unit types; scenario features (objectives, fog of war).
- C7. IDEAS LIST (Daniel, 2026-11-17: "no action taken now"). (a) DYNAMIC MAPS: the elevator terrain is meant to change the level
  of hexes between turns (TO:AR's industrial elevators; the engine refuses them today, `terrain_rules::UNSUPPORTED_FEATURES`,
  and the website leaves such maps out); a board whose hexes change during the battle. (b) WATER MOVEMENT: some maps should
  have units moving through / on water in ways the sim does not play yet; Daniel worked out how in another conversation (about
  improving MegaMek), to be brought over when this is picked up.
  (c) DYNAMIC REPLAY (Daniel, 2026-11-24; after "3D models worth a damn"): replay the last turn or game with units shooting while they move, shots timed to the step where a hit is
  possible (a unit popping out between two stands of trees), misses scorching the terrain. Needs the actual route of every move (MOVE_PATH, built) and a step at which each shot becomes
  possible (line of sight opening along the route: a per-step query, not built). (d) SOUNDS, original only (never BTTT's: MechWarrior-like; a generic synthesized laser exists as a prototype,
  `pew.py`, session scratch only): lasers, PPCs, autocannon, missiles, impacts, explosions, footsteps, heat warning. (e) JOKE SOUNDS as an opt-in switch ("Authentic 1987 Sound Mode" or similar,
  `config.json` + `config_notes.json` + the Options tab) with the good set as the default: the joke only works if the good set is good and the terrible one is a matching swap. (f) BTTT's optional
  rules to check against our switches: snake-eyes always fails, floating criticals, enhanced missile defence (AMS-reduced clusters stay at 2 or more hits), engine explosions on 10+, one-armed prone
  fire, enhanced flamers; also 3+ teams with turn interleaving, procedural biome maps from an integer seed, step-by-step damage narration. (g) LINE-OF-SIGHT HIGHLIGHT (the shot line, the hexes that
  hurt or block it) goes with the quick-and-easy shooting screen work. (h) TMM beside the moved checkbox on the unit list, and a warning symbol for units that have not moved (their TMM is not
  known yet: show no number for them, as BTTT marks such shots with an asterisk); to settle with Daniel when it is built.

**D. Engine, speed, state**
- D1. THE RUST TRANSLATION: DONE and reviewed (sessions 22-24); the Python engine was removed 2026-11-20. Full text: Change Record 2026-12-01.
- D2. One battle-state object and stable unit numbers in place of memory-address keys (about 300 `id()` uses; two
  real bugs came from them). Design DONE: `INTEGRATION__STATE.md`. The Rust translation builds it directly; the
  Python is changed (T6) only if the translation is dropped. DONE (checked 2026-12-01): the Rust engine builds it (`Battle`, `UnitId`); the Python is gone.
- D3. Saved states [16]: saves inside a turn; a replay from a loaded state; a readable state; `--round-trip` in
  run_checks.
- D4. Tidy the switches (148 settings): move the experiments that lost out of the scoring path - Daniel's call
  first, they are his designs (T8).
- D5. Automatic checks on GitHub for every push (T10).

**E. Output, GUI, art**
- **E-bench. Benchmark battery** (Daniel, 2026-11-19). Stage 1 (1 v 1, six matchups, 4,800 battles) and stage 2 (4 v 4 lance mirrors, six maps, 2,400 battles) DONE; the mirrors show no clear map bias (only Grassland 1 W v E, p = 0.02, to watch). 12 v 12 on Grassland 1 twice DONE (all 10 pairings; Hydra's speed pass changed no results); no map bias at 12 v 12. Daniel's asks along the way: a deeper edge-bias study later (the numbers are preliminary); BV as a predictor of win rate (first look in `tools/benchmark_report.py`: r = 0.53). LATER (Daniel 2026-11-19): a dedicated CASPAR v Princess comparison run (they swapped order between 1 v 1 and 4 v 4); no timing table wanted. IDEA, Daniel 2026-11-19: a TOURNAMENT TAB in the Combat Lab: list sets of runs, run them, tally them, perhaps loading the sets from saved run files.
- E2b. DANIEL'S TWEAKS, 2026-11-20 (session 31): done. Full text: Change Record 2026-12-01.
- E1. Battle statistics: stages 4-5 (Change Record "BATTLE STATISTICS", Section 5).
- E2. Combat Lab GUI [12, 14]: HTML front end behind an `.exe` (Daniel); setup shell first; MegaMek save import
  to test later. `INTEGRATION__COMBAT_LAB.md`.
  BUILD ORDER as spec sheets CL1-CL10 (session 24, on the Rust engine): `INTEGRATION__COMBAT_LAB_SPECS.md`. CL1-CL5 DONE
  (session 25; Daniel, 2026-11-12: "something I can interact with as a normal person who does not code"): `btsim --setup`,
  battle histories (`btsim --history N`), the Lab program `engine/target/release/combatlab` (local server + pages:
  Units, Map, Options, Results, Replay), demo page `tools/make_lab_demo.py`, Windows alpha `tools/package_lab.py`.
  STAGE 1 REACHED (Daniel, 2026-11-13: "we have achieved stage 1, It works" - alpha-1 on his PC, downloads branch).
  Part A's notes DONE (audit 2026-11-17): start positions per team and the side swap (CL14 zones, rotating mode), BV
  following the skills (aq). NEXT: CL6 (battle from a saved state).
- E2a. DANIEL'S LIST, 2026-11-15 (session 27; he is still adding to it). DONE: armor 0 in the browser, team-column scroll,
  dynamic browser columns, Add-to row, one-line start zones, resizable windows / columns, sort triangles (Change Record).
  STAGES 1-2 OF (1) DONE 2026-11-15 (Change Record "UNIT EDITOR STAGE 2"; what is missing is listed there). Modified units are
  temporary: saved only inside a saved run (Daniel).
  Browser version has the editor too; Config (biped / quad / tripod) done. Round 3 (eye previews, tray, witch hunt) done; the TechManual-based pieces (MASC and armor slot rules, a full custom designer) wait for TechManual (Daniel: "we might accidentally make a fully functional custom unit designer"). Quirks, role, omni pods: fluff, not wanted (Daniel).
  (1) UNIT PREVIEW AND EDITOR: DONE (stages 1-3 above). TO BUILD: (2) TacOps
  OPTIONAL RULES in the option list: floating crits (a toggle), stackpole, others to come (implementation "next week").
  (3) Total Warfare NON-AEROSPACE units ("next week"). (4) WISHLIST: the grabbable unit icon looks like the actual unit;
  Daniel is weighing MegaMek's token art against a better stylised version of our own (licence: CREDITS.md).
  (5) DONE 2026-11-20 (visible grab strip on docked windows; Daniel to confirm on his PC). WAS: WISHLIST, BUILD THE NEXT TIME WE WORK ON THE WEBSITE (Daniel, 2026-11-19: "Add the feature the next time we actually
  work on the website"): every window adjustable straight away, without moving it first. Today the sideways resize
  (`lab.js` `dockWidth`, pull request 282) works for him only after the window has been dragged out and floated ("works. But
  only after you move the box"): docked windows must resize in both directions in place, on every window (teams, Unit
  Browser, and the rest), with no extra step. Trace first why the docked edge did not answer for him (it did in a headless
  test: maybe the edge is too thin to find, or his browser picks the native corner instead).
  (6) TO DO, NOT SCHEDULED (Daniel, 2026-11-19, "assume temporarily ... that the ability to control forces by the player is
  added"): PLAYER-CONTROLLED FORCES, and with them a game that SURVIVES THE PAGE CLOSING (a phone screen off, the tab killed,
  the site closed mid-battle; "the player would expect to return to their active game when they have 5 minutes"). Sketch
  talked through with Daniel (not decided): save after every player decision and on `visibilitychange` / `pagehide` (phones
  skip `unload`) to IndexedDB; save the whole battle state (dice stream and bot memories included, INTEGRATION__STATE.md),
  plus the setup, seed and decision list, and the engine version; ask `navigator.storage.persist()`; a service worker keeps
  the wasm that started the game, so a site update cannot break a game in progress; on opening, offer "Resume battle";
  export / import a save file as the backup (and the way to move a game to another device). Storage is per site: the
  public site and the claude.ai artifact keep separate saves. iPhone Safari may clear a site's storage after about a week
  unused unless it is added to the home screen (check when built). Daniel's lean (2026-11-19, thinking aloud, not decided): the ONLINE
  version stays light and does not try to make human-played battles reproducible (save the current state only); the
  DOWNLOADED version keeps full records, with going back in time and changing history on a separate branch. Point for
  then: a branch replayed with one stream of dice gets different luck after the change. DECIDED (Daniel, 2026-11-19):
  "A timeline branch activates a new rng seed, which is recorded for that timeline." A timeline = its parent, the turn it
  splits at, its own new seed (from the split on), and its choices; each timeline replays exactly.
- E3b. Low-poly reference models (session 27, Daniel 2026-11-16): the TRO 3025 'Mechs redrawn as low-poly models (800 triangles) as the source for the block dictionary and override list. 3 of 34 built as raw shapes. T15a BLOCKS DONE (session 28, 2026-11-17: 58 of 59 block types; hand/claw_clamp waits for a picture; every block judged from above too, against MegaMek's top-down sprites kept as reference only in `reference_art/megamek_sprites/`). First pass: the taxonomy pruned (`block_taxonomy.json` `prune_1`: 93 types -> 60 blocks in 38 presets, 20 merges for Daniel to veto) and the common dozen built as generators at HIGH and LOW (`tools/lowpoly_blocks.py`, `reference_art/blocks/`), each with its reference crop and Claude's verdict. NEXT: T15c (INTEGRATION__TASK_SPECS.md), the Catapult's lessons as a per-unit pipeline (measure, build HD, checks, self-review, five-view review, simplify). Then: the rest of the taxonomy's blocks, then retrofit the three models, then the other 31 (T15b) (Opus), the AI turnaround sheets for all 34 are filed in `reference_art/ai_sheets/` (2026-11-16). PRIVATE (`reference_art/`). Done work: Change Record 2026-11-16 (the END OF SESSION 27 paragraph). Decisions waiting on Daniel: should an old unit look old (dating); the 20 merges of `prune_1` (veto any by name); whether the dozen look right. Daniel, 2026-11-17: the earlier token / shell art (E3, E3a) is on the back burner; work from `reference_art/` only.
- E3a. Art direction (session 24): why the models read as stacked blocks, and jobs A1-A8 in order -
  `INTEGRATION__COMBAT_LAB_ART_SPECS.md` (nothing built).
- E4. MegaMek bridge (Daniel, 2026-11-12): our bots play in a live MegaMek game - Daniel against Hydra in MegaMek's
  screen, Hydra against the real Princess and CASPAR, an outside check on our rules. Spec:
  `INTEGRATION__MEGAMEK_BRIDGE.md` (task T14, stages B0-B7). B0-B5 DONE: our engine plays in MegaMek (Hydra, Gladiator or our
  Princess as a MegaMek player; `tools/megamek_bridge_games.py`). SHELVED (Daniel, 2026-11-12) for the Combat Lab GUI;
  where to pick up, with Daniel's design for playing against the bot: the bridge spec Section 8b (Combat Lab CL10).
- E5. ATTRIBUTIONS AND LICENCE NOTICES: DONE (Daniel, 2026-11-13); the project is GPL v3 or later (`LICENSE`, `CREDITS.md`). Full text: Change Record 2026-12-01.
- E6. PUBLIC REPOSITORY (Daniel, 2026-11-13: "sanitize the combatlab repo so we can make the repo publicly viewable";
  then "we'll let this be the public facing version. I think our actual work should stay in the private repo").
  The PUBLIC copy is github.com/Logajam/battletech-combat-lab; the WORK stays here (private, the archive of every pull
  request too). `python tools/publish_public.py --push` updates it from this repo's main: the whole history rewritten
  (no `rules/` in any version; no personal email), checked, pushed. Deterministic: each publish adds commits on top.
  Why a separate repo: this one's history held the rulebook text (since 2026-10-19), and GitHub keeps every pull
  request's commits, which only GitHub Support can delete. Publish when Daniel wants the public copy updated (e.g. with
  each Combat Lab download). FIRST PUBLISH 2026-11-13 (647 commits; checked on GitHub: no `rules/` in any version). LAST PUBLISH 2026-11-21, four times (code and website: Configure team / unit windows, C3, special ammunition; then Hydra and the new rules; then Hydra's second pass and the usable-weapon range fix; then the docked Unit Browser's size grip; the session must attach the public repo with `add_repo` before `--push`). NEXT: the Combat Lab downloads
  go on the public repo (a download link on its front page), but not yet: Daniel, 2026-11-13, "Lets refine before making
  it too public".
- E7. COMBAT LAB: SAVED RUNS AND CRASHED BATTLES (Daniel, 2026-11-13, after a crash in a 100-battle run). (a) "We need the
  capacity to save runs so its easier for me to just hand you a set so you can look at it": a run (its setup: teams,
  units, skills, bots, board, base seed, battle count, turn cap; and its battle list) saved to one file Daniel can send,
  and opened again by the Lab and by `btsim`. Today the setup has to be retyped by hand, and the team ORDER matters (Red
  listed first gives different battles than Blue first; it took three tries to rebuild his run). The file should also
  name the Lab version and include any added unit files (the Asymptote IIC was a dropped file). (b) "Seeds that give
  errors should still be listed for replay": today a crashed battle goes to the run's separate `crashed` list
  (`runs.rs`), not the battle list, so it vanishes from the page (battle 73 was simply missing). It should appear in
  the list, marked as an error with its message, and its replay should play up to the crash (needs a history that
  survives the panic: `run_history` keeps what it has recorded when the battle panics). AUDIT 2026-11-17: (a) DONE in the Lab
  (CL20, session 26: Save run / Open a run file, with the setup, every battle, the crashes and dropped unit files); NOT done:
  `btsim` cannot open a run file, and the file does not name the Lab version. (b) PARTLY: a crashed battle is listed in its own
  "Crashed battles" box with its seed, message, Replay and Copy seed (and the report button flashes); its replay does not
  yet play up to the crash (it says the battle crashes again). Note:
  `tests/check_lab_server.py` (in run_checks) rebuilds `combatlab` in the session; that is a local test build, not a release
  (Daniel, 2026-11-13: "Do not recompile the combatlab program" until more fixes are in).
- E3. 3D art [15] (paused): next the weapon-block stockpile, then bird-body torso / head blocks, the 47 chart
  chassis, directional hardpoints.

**Daniel's own list of next topics (2026-11-06):** individual bot logic; group bot logic; more speed; GUI; Combat
Lab functionality; 3D art.

### REVIEW QUEUE (Daniel's standing order, 2026-10-28; Section 7)

Work waiting for a higher-level model's review. Items (a)-(l) were cleared 2026-11-06. When a review is done,
remove the line and note it in the Change Record.
- **(s38-p18) PLAY PAGE FLAWS, BATCHES 1 AND 2** (2026-12-01; batch 2: `inspHtml` / `INSP_TABS`, `drawSelCard`, the action bar's scale in `layoutPanels`): `play.js` (action bar in both layouts, wings as panel columns, `strikePick` heat arithmetic, `releaseLog` movement events, WASD, map-controls toggle, black current-facing arrow, quieter arcs, report lines cleared on close), `play.html` (CSS), `mapview.js` and `tabletop.js` (camera glide). Check the wing layout at odd window shapes, and that the glide never fights a hand on the camera.
- **(s39-hexfire) FIRING AT A HEX** (2026-12-02): `hex_fire.rs` (new), `attack_resolution.rs` (`RangedBot::hex_shot`, phase hook, `hex_fired`), `orchestrator.rs`, `human_bots.rs`, `play_session.rs` (`hex_fire` question), `play.js` (`hfRender`, tint, tap), `run_checks.py`, tests `ammo_options.rs`, `check_web_hexfire.py`. Check: a thunder LRM shot on the page; the heat budget when a hex shot and unit shots share a turn. SUPERSEDED 2026-12-03: `hex_fire.rs` was replaced by `hex_attack.rs` (next item).
- **(s40-hexattack) A HEX IS A TARGET IN THE FIRE PHASE** (2026-12-03, P20): `hex_attack.rs` (new), `los.rs` (`trace_los_to_hex`, p.58 rule), `split_fire.rs` (`Aim`), `spotting.rs` (a spotter may spot a hex), `attack_resolution.rs` (`RangedBot::aim_of` / `next_secondary_aim` / `hex_declaration` / `choose_spot_aim`, fire at the end of the phase), `orchestrator.rs`, `human_bots.rs`, `play_session.rs`, `bridge.rs`, `play.js`; tests `engine/core/tests/hex_attack.rs`, `check_web_hexfire.py`. Check: the to-hit pieces against Core pp.58, 64, 66, 70, 182-183, 193; fire thresholds p.123 / p.136; that the bots never reach a hex (68 reference battles unchanged). Not built: damage to a building, rapid fire / capacitor shots at a hex, arc lists in the hex weapon rows.
- **(s40-spotaction) SPOTTING AS AN ACTION, TAG ONLY WHEN IT HELPS** (2026-12-03, Daniel): `spotting.rs` (person's spotting action, `tag_helps_team`), `play_session.rs` (`spotters` / `spot` queries, `spots` in the target question and preview, no spot question), `human_bots.rs` (TAG gate), `attack_resolution.rs` / `battle.rs` (`ranged_acted`), `play.js` (Spot toggle on the action bar and in the inspector; hazard-bar outline; warning; the bar's order), `play.html` (bar CSS); `attack_resolution.rs` (automatic no-fire spots; 'Mech mortar with line of sight through a spotter, `Adjuster.mortar`); tests `hex_attack.rs`, `check_play.py`, `check_web_spot.py`. Check: p.70 terms in `spot_terms`; that a person cannot get a spot's benefit without its +1 (a unit that fired cannot spot); TO:AUE p.136 mortar choice (partial cover ignored in the comparison).
- **(s39-ammo) THE REST OF THE CORE AMMUNITION OPTIONS** (2026-12-02): `hex_munitions.rs` (fire, smoke IV, inferno IV, minefields), `fire_modes.rs` (flak, hex-effect plans, thunder missile TN), `damage_resolution.rs` (acid), `electronics.rs`, `ammo.rs` (bin choices), `smoke.rs` (thinning), `heat.rs`, `hazards.rs`, `attack_resolution.rs` (landing), `bridge.rs` (state), `lab.js` (labels), test `ammo_options.rs`. Check: a person firing each round on the play page; whether bots mishandle a unit loaded with them.
- **(s39-armor) ARMOR TYPES TO THE BOOK (Core pp.201-202), REACTIVE ARMOR BUILT, JUMP TINT = MEGAMEK RED** (2026-12-02): `armor_rules.rs`, `damage_resolution.rs` (`reactive_crit_roll`), `attack_resolution.rs` (`tac_check`), `mech_state.rs` (`Impact`, `Hazard` damage types), `piloting_rolls.rs`, `hazards.rs`, `play.js`, test `armor_types.rs`. Check: the reactive critical second roll on a real battle log, and AX missiles / stealth armor / fire-hex heat (not built or not re-checked).
- **(s39-boost) MASC / SUPERCHARGER CHOSEN WITH THE DESTINATION, HAZARD POP-UP ABOVE COMMIT, LASER INSULATOR** (2026-12-02): `play_session.rs` (`move_view` / `with_boosts` / `boost_named`, `Screen::movement` + `movement_once`), `equipment_systems.rs` (`roll_chosen_boosters`, `run_mp_by_boosters`), `orchestrator.rs` (`person_boosts`, `take_boost_failures`), `human_bots.rs`, `electronics.rs` (`attach_laser_insulators`), `attack_resolution.rs`, `play.js` (`moveLuck`, `boostPlan`, `confirmMove`, orange tint), tests `boost_choice.rs`, `laser_insulator.rs`, `check_web_boost.py`. Check: a re-asked move after a failed roll on a real game, and the insulator on a real unit (none in the library).
- **(s39-fx) FIRE, MINES AND SMOKE DRAWN AND KEPT IN THE REPLAY** (2026-12-03): `history.rs` (`effects`, a step's `fx`), `play_session.rs`, `mapview.js` / `tabletop.js` / `play.js` / `tt_layer.js` (sprites, damage box, hazard sign), `check_web_hexfire.py`, `check_web_replayfx.py`, `run_checks.py` (parallel web checks). Change Record 2026-12-03. REVIEW PENDING (higher-level model).
- **(s39-teamui) TEAM-BUILDING DETAILS** (2026-12-03): `lab.js`, `custom_units.js`, `lab.css` (All source, lit rows, rows stay ticked, Previous / Next unit, packed lists), `play.js` / `play.html` (JUMP chip on the MP widget). Change Record 2026-12-03. REVIEW PENDING (higher-level model).
- **(s39-screens) COOLING = TOTAL DISSIPATION, OUTLINED REPORT NAMES, LOADED AMMO ON THE WEAPON LIST, P20 HEX TARGETING PARKED** (2026-12-03): `play_session.rs`, `history.rs` (`sinks` = total dissipation), `play.js`, `play.html`, `check_web_hexfire.py`. Change Record 2026-12-03. REVIEW PENDING (higher-level model).
- **(s38-frame2) FRONT PAGE, SECOND BUILD** (2026-12-02): `custom_units.js` (two accounts, picker Source), `lab.js`, `lab_online.js`, `online.js` (`rewindTo`), `play.js` (answer order in `api1`, online save and return, `gseq`), tests `check_web_custom.py` / `check_web_online.py` / `check_web_ui.py`. Check on real devices: the online return (a phone with the screen off, a browser that drops the game tab), the window where an answer is saved but not yet sent, MekBay start-up loading beside an open MekBay tab, and the Mordel once-a-day refresh against the rate limit.
- **(s38-frame) BATTLEROM FRONT PAGE** (2026-12-02; no new capabilities): `index.html`, `lab.css`, `lab.js`, `lab_online.js`, `tools/make_lab_demo.py`, the checklist `INTEGRATION__BATTLEROM_UI_CHECKLIST.md`, `tests/check_web_ui.py` / `check_web_online.py` / `check_web_custom.py`. Check on a real phone: scrolling, the picker, landscape, the action bar, the Menu; the automatic resume of an abandoned game (once per tab session) against "Resume game"; the online lock (two teams, fixed); that every KEEP row of the checklist still works. Not built: observer seats (engine), Viewer playback speed, the long-press demo, phone passes for Accounts / Options / Results, the real logo.
- **(s38-custom) CUSTOM UNITS A + B** (2026-12-01): `custom_units.js`, `lab.js` (`modifiedEntry` custom mark, `addFiles` fallback, `setup()` / `restore` / `applySetup`), `tests/check_web_custom.py`. Check: Battle Value of many Mordel units against the site's number (the 2% note), the unit sheet's editor on a custom unit, that an online guest with the SAME custom unit text gets identical battles (the text rides in the setup; a hash check is not built), and the IndexedDB cache when storage is blocked (private window). MEKBAY C1 BUILT 2026-12-02 (own units from the player's MekBay id; tried on the real server). Check: the warning text, whether a second session on the same id disturbs the player's MekBay tab, and that the `next`-only protocol still matches when MekBay's main site gets custom units. MEKBAY SAVED FORCES (C2) BUILT 2026-12-02 (`mekbay_units.json` from `tools/make_mekbay_units.py`; tried on the real server with a custom-design force, stock units only against the scripted server): check a real force with stock 'Mechs and pilot skills, the 877 MekBay units the Lab's pack lacks, and re-make the table when MekBay's catalog changes. Mordel has no saved forces in its API.
- **(s38-online) ONLINE PLAY STEP 2** (2026-12-01): `online.js`, `lab_online.js`, `play.js` router (`remoteWait`, `reqTeam`, `startOnline`), `tests/check_web_online.py`. Check the resend after a dropped connection (written, never exercised), the Ready flow when a pop-up is blocked, and that no Lab edit path bypasses `save()` (the lobby sends on `save()`).
- **(s38-seats) ONLINE PLAY STEP 1, TWO SEATS** (2026-12-01): `engine/core/src/seat_link.rs` and `tests/seat_link.rs`. Check that a rejected answer (asked again with an error) stays in step on both machines, and what happens when a seat leaves mid-question (the battle panics with a message today).
- **(s37-play-b4) PLAY PAGE BATCH 4** (2026-11-28): `damage_resolution.rs` `get_case_tier` (Clan CASE everywhere; two reference battles updated on purpose), `play_session.rs` `route_rolls` + `way` `rolls` query, `drawn_route.rs` `route_path`, `play.js` (`attacksOfLatestTurn`, `luckLines`, `drawTnPill`, `drawArcLines`, `layoutPanels`), `tabletop.js` `frontFace` (chevron band), `mapview.js` / `tabletop.js` `top`. Look at: the rolls list matches `orchestrator::walk_path` cause for cause; the level arc lines. Change Record 2026-11-28.
- **(s37-uiframe) THE OVERLAY UI DESIGN: LAYOUT TABLE, FRAME MOCKUP 2.5, BUILD CHECKLIST** (2026-11-26): `INTEGRATION__UI_SYNC.md` Sections 10-14 (Daniel's rulings round by round, the layout table, the checklist), `reference_art/battlerom_ui/battlerom_frame_mockup.html` and `frame_build/` (design only, sample data). Look at: whether the checklist (Section 14) captures every ruling in Sections 10-12e; the physical-attack rules cited (Core pp.77, 81-83) and the open punch-target question (12c); the camera view offset used to centre the clear area (`build.py`).
- **(s37-uibuild) THE OVERLAY UI ON THE LIVE PLAY PAGE + ITS ENGINE CHANGES** (2026-11-26): `engine/lab/web/play.html`, `play.js` (rewritten UI layer: panels, action buttons, press system, inspector, wings, weapon / physical boxes), `mapview.js` / `tabletop.js` (insets, view offset, base front panel, grid fade); engine: `orchestrator.rs` (`stand_deciding`, `prone_mp_left`, `decides_each_stand`), `piloting_rolls.rs` (`resolve_stand_attempt`), `physical.rs` (`PhysOption::target`), `play_session.rs` (physical `attacks` / `blocked`, `physical_blocked_why`, aimed shot queries, `sinks`), `attack_resolution.rs` (`person_aim`), `player_choices.rs` (`aimed`); `tests/check_web_play.py` part 3 rewritten. Look at: the stand bookkeeping after a fall partway through a move (MP left when the move had started with a stand); the blocked-reason order against Core pp.77, 81-83; split physical targets in the resolution loop (side and base TN per target).
- **(s36-units3d) P10 BUILD STEP 3, UNITS AND OVERLAYS IN 3D** (2026-11-25): `play.js` (the draw functions converted to `at / P / HP / sc`; `drawMap` split from `redraw`; `syncTabletop`; `onCamera`), `mapview.js` (`at`, `pt`, `hexPts`, `scale`, `order`, `syncView`, `setUnits`, `setOccupied`, `setFocus`), `tabletop.js` (`setUnits`, `unitHeight`, cheaper `applyCam`), `mechsprites.js`, `tools/make_mechsprites.py`, `main.rs`, the build scripts, `check_web_tabletop.py`. Look at: that the flat drawing is unchanged (33 screenshots: a few edge pixels differ from rounding in the new arithmetic, nothing visible); the facing / twist triangles (`tri` in `drawUnits`); placard sizing `cardF`; the cost of `setOccupied` (rebuilds the board's static group each time unit hexes change); that every `MV.order` call keeps the flat order.
- **(s36-tabletop) P10 BUILD STEP 2, THE 3D BOARD** (2026-11-25): `engine/lab/web/tabletop.js` (new, about 290 lines, mostly the mockup's board code), `three.min.js` (vendored), `mapview.js` (the mode switch, `pinch`, `hexAt`, `project`), `play.js` (the Menu item, `?view=3d`, gestures through `MV`, right-drag, the long press on a hex in 3D), `play.html`, `main.rs` (`PAGES`, 11), the two web build scripts, `tests/check_web_tabletop.py`, `tests/run_checks.py`, `CREDITS.md`. Look at: that `tabletop.js` is the mockup's `buildStatic` / `applyGhost` / `computeGhost` moved with only the data source changed (`normalise`); the two-finger solver (`pinch`: ground pinned at touch-down, four iterations a move); `hexAt` retrying at a fraction of a pixel (a ray through a hex centre slips between the fan triangles); that the flat view is untouched (33 screenshots the same, `tests/play_page_visual.js`); lazy loading.
- **(s36-mapview) P10 BUILD STEP 1, THE MAP VIEW** (2026-11-25): `engine/lab/web/mapview.js` (new), `play.js` (geometry, layers and camera now through `MV`), `play.html`, `engine/lab/src/main.rs` (`PAGES`, 9 files), `tools/build_web_lab.py`, `tools/publish_web_lab.py`, `tests/play_page_visual.js`, `tests/compare_shots.py`. Look at: that `mapview.js` is the old code moved, not rewritten (`setBoard` = old `buildMap`, `focusOn` / `fit` / `zoom` word for word, `panBy` = the old pan); the `rescale` hook that redraws the placards; that nothing in `play.js` reads `svg.viewBox` or `S.view` any more.
- **(s36-map3d) 3D TABLETOP MAP MOCKUPS** (2026-11-25): `reference_art/battlerom_ui/battlerom_tabletop_mockup.html` and `battlerom_holotable_mockup.html` (design only, no
  engine code, no `play.js` change; sample forces and numbers). Look at: the two-finger gesture solver (the ground pinned under the fingers at touch-down, four
  iterations a frame; `twoTick`), the cut-away test (`computeGhost`), the drop-lines, that trees and buildings use the map's own `foliage_elev` / `bldg_elev` levels,
  the splice rule (copied from `lab.js` `mapParts`), and the credits for the sprites and boards embedded in the page.
- **(s36-bttt) BTTT'S BOT, RE-IMPLEMENTED** (2026-11-25): `engine/core/src/bttt.rs` (`choose_movement`, `plan_move`, `walk_toward`, `Limits`, `value_at`, `position_bonus`, `psr_modifiers`, `wants_boost`, `choose_weapons`, `choose_target`, `choose_declaration`, `choose_tag`, `choose_spot`, `move_pick`), `equipment_systems::resolve_movement_boosters` (asks `bttt::wants_boost` for a BTTT unit), the TAG and spot dispatch in `gladiator_bots.rs`, the dispatch in `gladiator_bots.rs`, `drawn_route::route_gate`,
  the route in the bridge's pick JSON (`bridge.rs` `pick_json` / `pick_back`; routes now survive a replayed answer), `Scenario::bttt_teams`, `btsim --bttt`, `lab/src/runs.rs` BOTS, `lab.js` (`botLabel`), `tests/bttt.rs`, the three `bttt_*` reference battles and their
  `check_rust_reference.py` variants. Look at: whether the position bonus's units (a level 0.01, woods +1 or +2, cover 0.5 / 1.25) mean here what they meant there; that damage per hit is the engine's expected value, not BTTT's 0.6 x cluster size; the hash that stands in for
  "random" unit order; the jump landing (a position past the running MP, valued by the engine's own jump rules); the arc edges (60 degrees counts as front, exactly 120 as side). BTTT against each bot, both seatings of two mirror scenarios (`hy_duel_griffin`, `hy_4v4_lance_woods`), 20 battles a seating, seed 1, `tools/round_robin.py --bots bttt,gladiator,princess,hydra,caspar` (records `bttt_baseline_2026-11-25`): BTTT wins 18% of the decided battles against Gladiator (14 - 63, 3 undecided), 31% against Princess (25 - 55), 11% against Hydra (9 - 70, 1 undecided), 39% against CASPAR (31 - 49), and 19 - 21 against itself (Red - Blue); its strength-left margin is -0.12, -0.15, -0.18 and -0.07 against them. Two scenarios and 80 battles a pair: a first look, not a ranking (Daniel: 40 a seating for a decision, 400 a match-up for a fluke).
- **(s36-drawn) ROUTES WALKED AS DRAWN** (2026-11-25): `engine/core/src/drawn_route.rs` (`chain`, `reach`, `finish`, `replay`, `path_of_steps`), `ranged_combat::Pick.route`, `play_session.rs` (`way_query` rebuilt on it; the
  movement answer's `waypoints`; `Chosen::Drawn`), `orchestrator.rs` (`walk_path` and `move_route` take `pick.route`), `engine/lab/web/play.js` (`doCommit` sends the waypoints; the waypoint texts), `tests/drawn_route.rs`,
  `check_play.py` ("drawn"). Look at: the route is the cheapest way to each waypoint in turn, then turns, so a player's "detour" is only as detailed as their waypoints; a drawn route is saved in the decision list
  with the pick (`Decision::Movement`), not yet in a typed order format (P11); backward steps are not drawable; the way entries' TMM / heat come from `move_options::prepare_options` on the route's (hexes, mode, MP).
- **(s36-stepwalk) STEP WALKER AND MOVE_PATH** (2026-11-24): `engine/core/src/step_walk.rs`, `engine/core/tests/step_walk.rs`, `orchestrator.rs` (`move_route`, `emit_move_path`; the route is found BEFORE the unit
  moves, only with events on, and cut where a move stopped early), `events.rs` (MOVE_PATH, `EVENT_VERSION` 2), `INTEGRATION__EVENTS.md`, `check_events.py` (MOVE_PATH follows its MOVE), the 62 reference event
  files re-saved (logs unchanged; the only change is the added MOVE_PATH lines). Look at: whether `step_walk`'s backward-step rule (the DP's PSR builder's, a superset of its plain builder's) is the one
  to keep; MOVE_PATH shows the engine's best route, not a route a unit "walked" (the rules check only a move's two ends, and plain-ground moves are never walked); charges and jumps have none;
  the `Err` kinds are coarse (a finer "why not" for the UI would need reasons from `terrain_rules::step_cost`).
- **(s36-reference) REFERENCE LIST BY EVENT COVERAGE; ANSWER KEY RETIRED** (2026-11-24): `tools/event_coverage.py`, `tools/choose_reference_set.py`, `tools/make_event_scenarios.py` (the `ev_*` scenarios), `engine/reference/battles.txt`,
  `check_rust_reference.py` (list, coverage rule, `--all --out`, `--times`, `--history`), `stage6_battles.rs` removed, the docs that called the answer key the standard. Look at: whether the safeguards (every Hydra / CASPAR
  variant on a small scenario, every weapon fired, every piece of gear fielded) are the right ones or too many (62 battles; the event-only minimum with the long battles is 24); whether N = 3 should count battles or events;
  the dropped battles' list in the Change Record (Hydra on 12 v 12 and CASPAR on 8 v 8 are no longer played).
- **(s36-events) EVENT RECORDS AND SEARCH, PART 1** (2026-11-24): `events.rs` and every hook (grep `b.ev(`; orchestrator, attack_resolution, damage_resolution, piloting_rolls, physical, charge, dfa, tag, spotting,
  hazards, heat), `btsim --events / --events-out / --events-list`, `scenario::run_events`, `history.rs` (events in the record), `trial_records.py` sidecars, `check_rust_reference.py` (events compared), `search_events.py`,
  `events_query.js` + the replay viewer's panel and `sync_events_query.py`, `check_events.py`. Look at: whether each hook writes what its kind says in every path that reaches it (HIT's `d` is the
  damage the location took, not the weapon's; CRIT misses a component lost with a destroyed location; MOVE's water / building comparison sees only a move's two ends); the cost of events on Hydra playouts (they are dropped on clone).
- **(s35-work) SESSION 35 WORK ORDER** (2026-11-24): the engine pass (`attack_resolution` at_hex -4 and terrain, `orchestrator` prone_turn / drop_to_ground /
  eject_pilot and their `BotSet` hooks, heat.rs voluntary shutdown with `player_choices` power_request / held_off), the report (`[Resolve]` and `Slot roll` lines,
  play.js `reportHtml` / `fmtDamage`, Dice details option), Get Results (`results::battle_line` moved from lab/src/runs.rs; lab.js `openPlayedGame`), physical.rs
  `tally_physical`, play.js awareness (moved marks, `turnStatus`, twist arrow, `drawAttackLines` / `attackCard`, jump toggle) and the left / right placard bars
  (`sideFrac`). Look at: the eject landing modifiers (planetary conditions not modelled); whether a charge's "hit" in the statistics should come from the roll
  (today: damage dealt > 0); the attack lines' parsing of the report lines.
- **(s35-bugs2) INITIATIVE DICE AND TAG REPORT** (2026-11-24): `forces::initiative_order` (`Battle::initiative_throws`), `orchestrator::log_initiative`, `attack_resolution::weapon_attack_parts`
  (the parts must sum to the TAG number: the leftover goes to "other"), tag.rs `roll_designation`'s line, `stage6_battles.rs` `known_changes`, play.js report section "tag". Reference logs updated
  (only those two kinds of line changed, checked line by line).
- **(s35-bugs) PLAY BUG HUNT** (2026-11-24): bugs B10 / B15, A2, B11, B13 of PLAYER_DECISIONS Section 24. `play.js`: the Fire! plan's `at` / `scriptLive` (answers only the
  question after its own), `standPlan` and the stand_up handler (stand planned with the move), turning in place (`onUnitTap` on the mover, the ring in `drawTurnArrows` with nothing chosen),
  `inspect` / `DOCK.unit` and `HOLD_SLOP` (long press opens the Inspector). `play_session.rs`: `Screen::stand_plan`, the stand_up question's reach / path queries and "plan" answer,
  TAG out of `weapon_rows`. Look at: the stand plan assumes a first-try stand (a later success re-asks the move with the reason); whether the plan's `at` check holds on the browser
  build's question numbers (it passed `check_web_play.py`). Tests: `check_web_play.py` part 5, `check_play.py` (stand plan, no TAG row).
- **(s34-ui) PLAY UI DESIGN SESSION, DOCS AND SKETCH ONLY** (2026-11-24): `INTEGRATION__UI_DECISION_HOMES.md` (about 115 rows; Section 12 = what the MegaMek bridge expects, items marked verify come from memory, NOT from MegaMek's source), `INTEGRATION__UI_DESIGN_NOTES.md` (second-hand Gemini and GPT summaries), `reference_art/battlerom_ui/weapon_grid_sketch.html` (live sketch, v3), backlog items P1-P14 in Section 0. Look at: the slot-row reading of "legs go in the arm columns" (checked against no unit file), the 26 px one-slot button size, the MegaMek rows marked verify, and whether the sketch's drag rules (paint inside the overlay, carry outside) survive a real phone.
- **(s33-play) BATTLEROM FIRST PLAYABLE SLICE** (2026-11-21; 2026-11-22 second round: `DeployHook`, `MoveView`, `boardart.js`, Section 19 of PLAYER_DECISIONS; browser build 2026-11-22: `Link` trait in `play_session.rs`, `PageLink` and `play_run` in `engine/wasm/src/lib.rs`, `engine/wasm/web/playworker.js` / `coi.js` / `coi-sw.js`, the play calls in `engine.js`, `tests/check_web_play.py`. Look at: that blocking a worker on `Atomics.wait` is safe if the tab is hidden or throttled for hours; the service-worker reload on first visit; the localStorage hand-over from the Lab page to the play page): `engine/core/src/human_bots.rs`, `play_session.rs` (+ tests `human_bots`, `play_session`), Lab calls in `engine/lab/src/main.rs`, pages `engine/lab/web/play.html` / `play.js`, `tests/check_play.py`. Look at: that a Human unit's decisions never reach the normal bots' state (the pass-through test covers only a controller that forwards everything); the friend-occupied-hex filter in the movement query (a crash was found and fixed there); the automatic twist choice (first arc action that lets every picked weapon fire; assumes the engine lists "no change" first); the physical attack answer (current arc action, no twist choice); `player_choices.rs` (the stubs / ammo / heat code look there first for a person's units: check that an empty store changes nothing, as the 91 reference battles show); the new `BotSet` hooks (`before_move`, `wants_stand_up`, `end_phase`, `choose_tag`, `move_pick_forecast`) and `tag::designation_units`' new parameter; `ammo::auto_bin` (Daniel's order) and `ams_off` no longer needing `heat_managed`.
- **(s33-ui) BATTLEROM PLAY SCREEN MOCKUP AND DESIGN RECORD** (2026-11-21): `reference_art/battlerom_ui/battlerom_play_mockup.html`, `INTEGRATION__BATTLEROM_UI.md` (design only, no engine change). Look at: the MegaMek facts that are marked NOT VERIFIED (walk = `Color.CYAN`, which constant each movement mode uses, the Esc binding), the grouping rule for weapons (name, arc, ammo bin, mode, TN must all match), the stacking limits and hazard text (placeholders), the contrast figures, and that nothing in the mockup is taken as a rule.
- **(s31-hydra2) HYDRA SECOND PASS + WEAPON RANGE FIX** (2026-11-21): `hydra::indirect_exchange`, `Entry.net` / `c3_gain` / `forecast_net` / `net_loss`, `c3::without` / `link`, `move_select::IndirectProfile` / `weapon_ranges` (usable weapons only, every bot) / `max_range_megamek`, `spotting::reaches_indirectly`. Look at: the indirect profile's movement modifiers (enemy at a walk when unmoved), the Slave-bonus expectation in `net_loss`, the spotter value counted only when no friend sees the enemy, Princess's range against MegaMek's `isReady`.
- **(s31-hydra) HYDRA AND THE NEW RULES** (2026-11-21): `hydra::plan_spots` / `choose_spot` (team spotting plan), `MoveEvaluator::with_c3` + `c3::Partners` (C3 range in Hydra's movement estimates, per hex both ways), Hydra on `princess_artillery::distant_aim` (`fire_modes`). Look at: the greedy spot plan's value (friends' gain vs the spotter's own +1), the C3 partners taken where they stand (unmoved ones too), the memo keys that now carry the C3 figure.
- **(s31-n10) AUTOCANNON MUNITIONS** (2026-11-20): `ammo::bin_choices` / `munition_multiplier`, `electronics::control_for` (precision), `fire_modes::has_special_ac_round` / bin_kinds (caseless only), the caseless break and the AP check in attack_resolution (`armor_and_structure`). Look at: the caseless critical (here: a crit check of 8+ wrecks the whole gun, the book applies crits slot by slot), a RAC with a broken caseless feed could later be unjammed.
- **(s31-n9) CHARGE AFTER A BACKWARD STEP** (2026-11-20): `move_attacks::MoverIndex::new` (backward-only stops, priced as a one-hex charge).
- **(s31-n8) LEG HITS IN PARTIAL COVER** (2026-11-20): `hit_location::leg_share`, `move_eval` (PairInfo.cover, the dealt / received discount, not for Princess-family movers), `MOVEMENT_COVER_LEGS`. Look at: the two new capped reference battles.
- **(s31-n6) C3 NETWORKS** (2026-11-20): `c3.rs` (kind_of, check_networks, configured / active network, best, ECM degradation, bv_increase), the Adjuster's `c3` (attack_resolution), `battle_value` x (1 + increase), `describe::unit_c3`, the team window's C3 section (`drawC3`, `c3Members` / `c3Increase` on the page). Look at: the ECM rule's "a Master in ECM degrades its Slaves", company networks when a lance Master falls, a Master+Slave unit's choice.
- **(s31-n5) PER-TEAM SETTINGS, AMMO PER BIN, CONFIGURE WINDOWS** (2026-11-20): `team_settings.rs` (the settings swap while a unit decides; Legate per team), `setup.rs` "ammo" + `ammo::bin_choices` / `choose_bin_munition` (`Equipment::munition_chosen`), `describe::unit_bins`, `runs.rs` (`check_option`, TEAM_SETTINGS), `lab.js` (`openTeamConfig`, `openUnitConfig`, `behaviourSliders`, the option-row store). Look at: decisions made for several units at once (fire order, Hydra's move order) read the battle's settings; an enemy is modelled with the deciding team's settings.
- **(s31-n3) PRINCESS AMS MODES AND AMMO CONSERVATION** (2026-11-20): `bot_heat_equipment::set_ams_modes` / `damage_level` / `ams_off`, `princess_fire::ammo_conservation`. Look at: the faithful port of MegaMek quirks (the shared mode across AMS, the heavy-damage fall-through, the 0 original shots), `damage_level` against MegaMek's Mek.isDmg*.
- **(s31-n2) PRINCESS SPOTTING AND ARTILLERY** (2026-11-20): `spotting::princess_spot` + `BotSet::choose_spot` (bridge `choose_spot`), the command-console exception (`spotting::console_spots_free`, p.203), `princess_artillery.rs`. Look at: the dry pricing of her plan in `GladiatorBots::choose_spot` (quiet log, no dice?), the aim memory keyed by positions, the hex-based candidates around the chosen target only.
- **(s31-bv) BV READING KEPT APART** (2026-11-20): `mtf_parser::BvReading` / `parse_mtf_for_bv`, `Mech::bv_view`, `battle_value::bv_slots`. Look at: whether Princess should get the BV reading in battles whose units come from a units.json (they have no `bv_view`, so 224 units weigh by the older BV there).
- **(s30-14) INDIRECT FIRE, DISTANT ARTILLERY, SPLIT FIRE** (session 30): `spotting.rs`, `artillery.rs`, `split_fire.rs`, their hooks in `attack_resolution` (prepare / finish / run_ranged_phase), `electronics::control_for` (no Artemis indirectly), the stubs STUB_SPOT / STUB_DISTANT_ARTILLERY / STUB_SPLIT_FIRE (all "never"). Look at: the spotter pick (lowest modifier), the AMS list split and merge per target, the area strike's hit side for units in the impact hex, the twist lock during secondaries.
- **(s32-1) T16 MEGAMEK BOTS' BRAINS, STEPS 1-4** (session 32, branch `claude/task-t16-specs-ecse6a`, merged 2026-11-20 with session 30's fire-support work): `bot_heat_equipment.rs` (stealth / concealment / radical heat sink; new unit fields `heat_managed`, `systems_off`, `radical_on`; `BotSet::manage_heat_equipment`), `fire_modes::princess_declare_unjam` / `walk_only_for_unjam`, `bot_aimed_shots.rs`, the stealth x1/3 in `forces::move_index`, the audit table (Section 6). Look at: the two dice draws use the battle's dice (Daniel OK'd: reproducibility); "big gun" stands in for `getDamage(5) >= 10`; expected damage for the unjam test is firing + physical; every positioned enemy counts as visible for the stealth range test; bridge answers carry no unjam / aim fields yet. Validation (re-record the Princess / CASPAR reference battles, parity, the A/B, `feature_test.py` stealth) waits for the engine work in the other session (Daniel, 2026-11-20); the step-4 move-index change has not been run at all. Change Record: four 2026-11-20 session-32 entries.
- **(s30-13) HARDENED ARMOR CONTROLLED TEST** (session 30): `tools/feature_test.py` (the draw, the .mtf edits into data/_modified/feature_test/, the report). Look at: the armor-line edit ("Armor:" key only) and the doubled version past each location's legal maximum (intended: free upgrades).
- **(s30-12) ASYMPTOTE CHALLENGE** (session 30): `duel_value.py` `fit_all` / `challenge_cells` / `stage_challenge` (predict, addendum, play, score). Look at: `challenge_cells` gives the 4 battles over 96 all to Gladiator; the armor-x2 addendum touches only the challenger.
- **(s30-11) DUEL VALUE ROUND 2 + SNUB-NOSE CAPACITOR** (session 30): `btsim profile` (main.rs; variable-damage pricing), `capacitor::charge_bonus` / `set_charged` (Core p.188, TO:AUE p.148), `duel_value.py` `big_pool` / `battery` / `features2` / `fit2`. Look at: the sustained-damage greedy pick, the held-out-'Mech split (hashing), whether the match-up list is worth keeping.
- **(s30-10) DUEL VALUE SYSTEM** (session 30): `tools/duel_value.py` (profile: damage by range, heat scaling, ammo turns; the logistic fit; the test-pair draw). Look at: the selection effect in `predict` (pairs chosen on the value model's own guess) and the missile cluster factor.
- **(s30-9) FAIR DUELS + QUAD PRONE FIRE** (session 30): `tools/fair_duels.py` (cell design, edge / seat balance, Bradley-Terry, candidate choice, resume), `attack_resolution::prone_fire` (Core p.238). Look at: whether the FAIR test (every bot within 2 standard errors) is the right bar with 60 pairs tested (some pass or fail by chance).
- **(s30-8) HYDRA ATTENTION MEMO** (session 30): `hydra::AttentionMemo` (`pose_sig`, the adjacent-pair exception, `memo_check`). Look at: anything else the Oracle estimate reads from units other than the two (a new rule could break the memo; run with BTSIM_HYDRA_MEMO_CHECK=1 after estimate changes).
- **(s30-7) TURRET CHECK SPEED-UP** (session 30): `arcs::norm_ends_with` and its callers (`has_quad_turret`, `mech_turrets`, `mech_turret_locked`, `turret_locked`), test `arcs::norm_tests`. Look at: that it matches `norm(..).ends_with` for every name (non-ASCII falls back).
- **(s30-10) DEPLOYMENT PLACED + IN TURNS** (session 30): `orchestrator::place_in_turns` / `place_unit` / `walk_on_edge`, `deploy_teams`, `deploy_zones`, `deployment::facing_toward` rounding, `DEPLOYMENT_PLACED`. Look at: MegaMek's real turn counts for uneven teams (the code uses units / smallest team); the 3-unit-wide edge boxes `edge_boxes` give Princess's deployment (it reads which side it is on); whether placed starts change the bot ranking (re-run the battery).
- **(s30-9) BENCHMARK BATTERY, STAGES 1-2** (session 30): `tools/benchmark_bots.py`, `tools/benchmark_report.py`, `trial_records/benchmark_1v1_*.jsonl`. Look at: whether the edge read from the deployment log is right when a unit has a deeper start; the cell seeds being shared across pairings (p-values optimistic); the six-map choice.
- **(s30-1) PRINCESS / CASPAR DEPLOYMENT, MEGAMEK'S** (session 30): `engine/core/src/princess_deploy.rs` (fitness, cluster maps, hazard scan, room-to-move kernel, facing), its call in `orchestrator::deploy_zones`, `caspar::prefer_formation` now a full stable order, `attack_resolution::weapon_attack_tns`. Look at: the 3-MP walk search v MegaMek's ShortestPathFinder (ties between equal-MP paths, turn limits not modelled); jump kernel as "every landable hex within 3"; zone-to-edge mapping for the far-edge test; the team-at-a-time deployment order.
- **(s30-6) BRIDGE PHYSICAL / CHARGE / DFA + REFUSALS** (session 30): `HydraBridge` (`ourPhysical` twist, `buildMovementAttack`, `explainRefusal`), `bridge.rs` (`path_steps` charge and prone turns, the cannot-stand answer, the twist lock in `apply_megamek_view`), `damage_resolution::slot_loss_effects` leg actuators, `orchestrator::turn_while_down_choice`, the runner's bridge logs. Look at: charges and DFA in a played game (none yet); whether other effects of `slot_loss_effects` lag the combat path's.
- **(s30-5) LINE OF SIGHT, THE TRUE LINE** (session 30): `mm_line.rs` (moved from caspar.rs; `los_steps`, the split variant), `los::hex_line` (+ shape cache, no-text coordinate conversion), the adjacency test in `trace_los_path`'s `intervenes`, `LOSResult.distance` = hex distance, `hex_line_sampled` kept for `combat::build_jump_states` and `move_attacks`. Look at: the 30-degree test (MegaMek's whole-degree rounding); an off-board hex in a split pair (only the on-board side is walked); whether the jump-path check should use the true line too.
- **(s30-4) BRIDGE RULES ALIGNMENT** (session 30): `bridge::Session::start` (FIGHT_TO_THE_DEATH on), `apply_megamek_view` heat effects, the no-enemy Stand Still. Look at: other end-of-phase state our engine sets that MegaMek's view does not carry (the heat was one).
- **(s30-3) TIE-BREAK + DECISION REPLAY** (session 30): the RankedPath tie-break in `princess_modern::rank`, `tools/megamek_decision_replay.py`, MEGAMEK_BRIDGE Section 3e. Look at: whether `o.fc` is MegaMek's getHexesMoved for every move kind (jumps, backward steps); the replay's rebuilt "before the move" state.
- **(s30-2) CASPAR WATER LINE + BRIDGE "done"** (session 30): `caspar::mm_intervening` (+ the `libm` atan), `GameView.state` "done", `bridge.rs`. Look at: the "done" rule for phases other than Movement.
- **(s28-7) ITERATIVE PASS v DRAWINGS** (session 28): `reference_art/blocks/comparison_pass1.md` (the list and the rules), the ITERATION 1 / 2 rules in `tools/lowpoly_assemble.py`. Look at: whether the unit-file arm rule overrides the drawings too often; `leg_ratio`'s numbers were read off the drawings by eye.
- **(s28-8) COMMANDO HD** (session 28): `tools/lowpoly_hd.py commando()`, `reference_art/models_hd/Commando COM-2D.json`. Look at: the ready arm pose (the sheet hangs the arms); the laser on the forearm's outer face; the FIVE_VIEWS front/rear mirror fix.
- **(s28-9) HD REVIEW + COMMANDO ROUNDS** (session 28): `reference_art/blocks/HD_REVIEW.md` (the block plan and slot budgets), the Commando's review rounds (principles 26-32), `lowpoly_hd.turnaround`. Look at: the slot-budget table; whether the block split is the right granularity.
- **(s28-10) HD BLOCKS + ATLAS FIRST PASS** (session 28): the HD blocks in `tools/lowpoly_hd.py` (`axle_cap`, `limb`, `splay_legs`, `waist_joint`, `wrap_glass`, `helmet`, `pelvis_briefs`, `pelvis_box`, `torso_stack`, `slung_body`, `skull_head`), `tools/lowpoly_fingerprint.py`, `tools/lowpoly_stress.py`, the fire-cut check, `atlas()`. Look at: the block parameters (enough for the Centurion?); the stress test's face search.
- **(s31-2) BV VS MEGAMEK** (session 31): `engine/core/src/battle_value.rs` (every change is listed in the Change Record entry), `mtf_parser.rs` (variable-size items, prototype slots), `mechsim/equipment.json` slot edits, `tests/check_bv_megamek.py`. Look at the slot edits: they change play, not just BV.
- **(s31-1) LAB TWEAKS + UNIT STATISTICS + MEGAMEK OPTIONS LIST** (session 31): `CHOICES` in `tools/make_options_registry.py` (check each menu against the engine's accepted words), `Tally.track` / `SideStats.locations` (6 numbers) / `crit_names` / `crit_alive` (battle.rs, results.rs, orchestrator.rs `finish`, attack_resolution.rs `run_ranged_phase`), `runs.rs` unit_stats, lab.js `showCritMap` and the location table, ETA in the progress text, `.win.team::after` grips. `INTEGRATION__MEGAMEK_OPTIONS.md`: Daniel's sort of 252 MegaMek options and the proposed prune of our list.
- **(s28-11) ATLAS HD + CHECKLIST + ATLAS BLOCKS** (session 28): `atlas()` rounds 1-5, `tools/lowpoly_articulate.py`, `tools/lowpoly_checklist.py`, the measuring test's `measure_explained`, and the Atlas taken apart into 18 placeable blocks (`place_block`). Look at: whether each block's anchor is a sensible point to place it by; the checklist's by-eye verdicts.
- **(s28-6) SOCKET SKELETON + VIEWER** (session 28): `tools/lowpoly_assemble.py` (fit / plug / seat / settle, the two builds, the one-piece check), `tools/lowpoly_viewer_template.html`. Look at: the seat rays' aim points (hand-chosen fractions of the chest box); the AABB contact test is coarse (boxes, not surfaces).
- **(s28-5) BLOCK LIBRARY SECOND BATCH (46 blocks, top references, groups without stand-ins)** (session 28): the new generators in `tools/lowpoly_blocks.py` (GENERATORS2), `library.json` `top_reference` / `outline_min` / `not_built`, `reference_art/megamek_sprites/`, `tools/lowpoly_groups.py` heavy and bird. Look at: the verdicts against the sheets; the LOW budgets (the Javelin-kit figure is 950 at LOW).
- **(s28-4) BLOCK LIBRARY FIRST PASS + TAXONOMY PRUNE** (session 28): `tools/lowpoly_blocks.py` (12 generators, depth-buffer renderer with crease outlines, outline match, `check`, `page`), `reference_art/blocks/library.json` (crops, cameras, params, budgets, verdicts), `block_taxonomy.json` `prune_1`, `tests/test_lowpoly_ref.py` runs the block check (now on the art level of `run_checks.py`). Look at: whether the verdicts are honest against the sheets; the generators' shared-angle claims (shin / thigh `facet_section`); the merges.
- **(s28-3) HYDRA EDGE RISK + CHECK LEVELS** (session 28): `hydra::would_be_chargers` / `edge_risk`; `run_bridge_checked`'s log and `btsim --bridge-parity --log`; `check_rust_reference.py --parity`; the levels in `run_checks.py` (`kind_of`, `plan`).
- **(s28-2) WALK-ON ZONES + LAB ROUND** (session 28): ENGINE `deployment::entry_segments` / `zone_entry_band` (walk-on zones), `tests/zone_entry.rs`; `entryHexes` / `deployDepths` and the zone paint in lab.js; `Player.stop` (browser cancel) in engine.js; the board filter in `build_web_lab.py`.
- **(s28-1) CAUSE FILTER, CORES, WEB UI TESTS** (session 28): `runs::matches` `cause_is`, `runs::threads_for`, `main.rs::lower_priority` (the Windows FFI), `engine.js` `autoThreads`, `filterByCause` in lab.js, `tests/check_web_ui.py`, the web line in `run_checks.py`.
- **(s27-1) LOW-POLY REFERENCE MODELS** (session 27): `reference_art/` (private: the 34 originals, 36 AI sheets, 3 models + sheets, `units.json`, `block_taxonomy.json` with mount points, pruning policy and dating, `extra_art/`), `tools/lowpoly_ref.py`, `tests/test_lowpoly_ref.py`, `PRIVATE_PATHS` + `public_files` in `tools/publish_public.py` (the public-copy tree check now ignores private paths: run `publish_public.py` once WITHOUT `--push` after the merge to confirm). Three models (Commando, Javelin, Spider) built as raw shapes. Work is on the session branch `claude/youthful-euler-vv1pfc`, pushed, NOT yet merged to `main` (no PR opened: Daniel was still reviewing). Next: task T15 (`INTEGRATION__TASK_SPECS.md`). Judge the likeness, not the triangle count.
- **(s26-9) COMBAT LAB IN THE BROWSER** (session 26): `engine/wasm`, `engine/wasm/web/*.js`, `tools/build_web_lab.py`, `tests/check_web_lab.py`, `SetupPaths.memory` in `scenario.rs`, the wasm32 gates in `lab/src/runs.rs`. The worker-crash path (WebAssembly panics abort; `worker.js` records the seed and restarts the instance) is written but NOT yet exercised: no known unit crashes the engine to try it on. `add_unit` still missing.
- **(s26-1) REPLAY HEAT MAPS (PRINCESS)** (session 26): `history.rs::heat_now` + the viewer's Heat map box. Terrain-blind reach; Gladiator / Hydra maps still open (CL6 / CL7).
- **(s26-2) COMBAT LAB RESULTS STATS + RUN FILE** (session 26): engine `Battle.tally` / `SideStats` additions (results only), `runs.rs` unit_stats / causes / export / restore, `main.rs` save_run / load_run, Results page. OPEN FOR OPUS: CL18's live conditions (design in COMBAT_LAB_V2_TASKS).
- **(s26-3) REPLAY LOG REGROUPING** (session 26): `INTEGRATION__replay_viewer.html` `regroupRanged` (presentation only, falls back to the engine's order if the lines do not pair).
- **(s26-4) SALVO FIRING ORDER** (session 26): `attack_resolution.rs::salvo_key` + the sort in `finish_declaration`; hidden `_FIRE_ORDER_LISTED` for the Python-fixture tests; `armored_slots` added to bridge UNIT_FIELDS; Rust reference logs regenerated.
- **(s26-5) COMBAT LAB MAP TAB + ZONE DEPLOYMENT** (session 26): ENGINE `deployment.rs` zone_* fns, `orchestrator.rs::deploy_zones` (only with DEPLOY_ZONES; defaults untouched), `runs.rs::Plan`, Map page in lab.js. Read the engine part first.
- **(s26-6) COMBAT LAB UNIT FILTERS** (session 26): `tools/make_availability.py`, `engine/lab/web/availability.json`, catalog.rs details, `buildAdvanced` / `passes` in lab.js. Availability follows MegaMek's RATGenerator with stated simplifications.
- **(s26-7) COMBAT LAB OPTIONS TAB** (session 26): `tools/make_options_registry.py`, `engine/lab/web/options.json`, `runs.rs::apply_options`, Options page in lab.js. Lab server and pages only.
- **(s26-8) COMBAT LAB WINDOWS + UNITS TAB** (session 26): `engine/lab/web` index.html / lab.css / lab.js (floating panels, `wireWindow`, `classIcon`, docked three-column Units page). Pages only.
- **(ab) HYDRA S6 SECOND PASS** (session 25): `hydra::life_of` (`HYDRA_LIFE_STRUCTURE_WEIGHT`), armor / structure in `scenario::snapshot`, `fit2`.
- **(ac) HYDRA S3 MOVE ORDER** (session 25): `hydra::move_pick` / `picks_move_order` (`HYDRA_MOVE_ORDER = "stake"`, off), the new `BotSet::move_pick` socket used by the turn loop's pick (and so by the move queue), `ledger_as` (read-only ledger). Two reference battles (86).
- **(ad) HYDRA WAITING + ATTENTION SHARE** (session 25): `HYDRA_WAITING` (`coming_friends`, `HydraState::waited`) and `HYDRA_ATTENTION = "oracle"` (`elsewhere_of`, `attention_damage`), both off. Four reference battles (90).
- **(ag) WALKING FALL INTO AN OCCUPIED HEX + STREAMED TRIALS** (session 25): `domino.fell_into_occupied` (both engines, MegaMek's rule), `btsim --stream` (per-battle lines, crash catching, resume), progress files in `trial_records/progress/`.
- **(ar) PUBLIC COPY** (session 25): `tools/publish_public.py` (the filter-repo rewrite and its checks: no `rules/` path, no personal email, tree equal to main) and the removal of the rulebook zip (docs now point at the rules repo).
- **(au) PUSHES CHECKED** (session 26, Core p.83): mutual push only for a pair in `physical::resolve_pushes`, one charge / DFA / push per target (`already_charged_or_dfad`, `Battle::pushed_this_phase`, bridge state), pushes' already-displaced rule.
- **(at) DISPLACEMENT AFTER ALL PHYSICAL ATTACKS** (session 26, Core p.76): `charge::resolve_damage` / `resolve_displacement`, `dfa::resolve_damage` / `resolve_displacement`, the order in `physical::run_physical_units`, the already-displaced rule (MegaMek's).
- **(as) NO CHARGE / DFA ON A 'MECH THAT IS ITSELF CHARGING OR DFA-ING** (session 26): `movement_attacks::can_be_attacked` (Core p.78), `engine/core/tests/charge_targets.rs`. Fixed a Combat Lab crash (two 'Mechs charging each other).
- **(aq) BV FOLLOWS THE SKILLS** (session 25): `battle_value::SKILL_TABLE` made public, `unitBv` in `lab.js`, `tests/bv_skills.rs`.
- **(ap) LICENCE AND CREDITS** (session 25): `CREDITS.md` wording (MegaMek, trademarks, `rules/` excluded), `tools/third_party_licenses.py`.
- **(ao) COMBAT LAB ALPHA** (session 25): `tools/package_lab.py`, `catalog::unpack_solid`, `SetupPaths::find`.
- **(an) COMBAT LAB SECOND PASS** (session 25): `runs::matches` / `results` pieces, the board grid in `scenario_of`, `lab.js` (Unit Browser, stitched map, nested list).
- **(am) COMBAT LAB CL2-CL5** (session 25): `history.rs` (the replay record; `Log::printed`), `tests/cl2_history.rs` + `port_record.py --replay-data`, the Lab program `engine/lab` (catalog, runs, the std-only HTTP server: check the request parsing and that it stays on 127.0.0.1), the pages `engine/lab/web`, `tests/check_lab_server.py`.
- **(al) MEGAMEK BRIDGE B3-B5** (session 25): `GameView` / `HydraBridge` orders, `apply_megamek_view`, the view-mode measurement - check the view's field list against what MegaMek's Entity really reports (slot indices, ammo addresses, `delta_distance`), and the standoff finding.
- **(ak) COMBAT LAB CL1** (session 25): `Scenario::from_settings`, `engine/defaults/config.json`, `tests/cl1_setup.rs`.
- **(aj) MEGAMEK BRIDGE B2 + B3 (Rust half)** (session 25): `megamek_bridge/` (Java), `bridge.rs` compact state - check the field lists' completeness argument and the Java launcher against MegaMek's ScenarioGameRunner.
- **(ai) MEGAMEK BRIDGE B1** (session 25): `engine/core/src/bridge.rs`, `btsim decide`, `--bridge-parity`, `tests/check_bridge_parity.py` - check the signal list is complete (a bot call added later must be added to `bridge::call` and the `Recorder`), and the state's completeness argument (unit dumps + the fields `state_json` lists).
- **(ah) MEGAMEK BRIDGE SPEC** (session 25): `INTEGRATION__MEGAMEK_BRIDGE.md` - check its read of MegaMek's source and the design before Sonnet builds it (T14).
- **(af) HYDRA ALL-ON + TURN CAP 100** (session 25): the five switches' default flipped in `hydra.rs` (OFF values listed there), `scenario::STANDARD_MAX_TURNS`, reference variants reworked (86).
- **(ae) TRIAL RECORDS** (session 25): `tools/trial_records.py` (every hydra_trial / round_robin battle kept in `trial_records/`, always on), `btsim --sims` / `--max-turns`, `tools/replay_undecided.py`. TABLED (Daniel, 2026-11-12, "We'll table that level of statistics for later"): each unit's fate per battle (turn destroyed, by which attack and attacker) in the records.
- **(aa) HYDRA S6, FORECAST CALIBRATION** (session 25): `hydra::Shape` / `forecast_with` / `prices_with`, `scenario::run_recorded`,
  `btsim --ledger`, `tools/hydra_calibrate.py`; default FOCUS 0. Also the stacking fix in `movement_attacks` (both engines).
- **(z) HYDRA S4, CHARGES AND DFA** (session 25): `hydra::movement_attack` / `weigh_lines_only` (switch `HYDRA_MOVEMENT_ATTACKS`), 2 reference battles.
- **(y) S5a PLAY-OUT AND THE ROUND ROBIN** (session 25): `hydra::playout` / `weigh_lines` (switch `HYDRA_PLAYOUT`), `btsim --set`,
  `tools/round_robin.py`, 3 S5a reference battles; results `INTEGRATION__HYDRA.md` Sections 5-6.
- **(x) HYDRA S5a GROUNDWORK** (session 25): `engine/core/src/playout.rs` (move queue, pose, witness), the queue in
  `orchestrator.rs`'s movement loop, the witness around `hydra::choose_movement`, `engine/core/tests/playout.rs`.
- **(w) RUST REFERENCE BATTLES** (session 25): `tests/check_rust_reference.py`, the frozen inputs, the hook in `run_checks.py`.
- **(v) SESSION 25 TIDY-UP** (2026-11-11; Change Record "SESSION 25"): the lookahead-dice fix in both engines
  (`structure_weight.hit_spread`, `structure_weight.rs`), the six-crew-hits rule (`piloting_rolls.rs`), the warning clean-up.
- **(u) HYDRA, THE THIRD BOT** (session 24, Rust only) - plan `INTEGRATION__HYDRA.md`, code `engine/core/src/hydra.rs`. Second pass 2026-11-11 (exposure, lone unit may hide, reply 64; full table re-run in session 25: 285 - 245 head to head, HYDRA.md Section 5). First version built and
  measured (Change Record "HYDRA"); DONE: Hydra building concluded 2026-11-12 (items (v)-(ag)); results in `INTEGRATION__HYDRA.md` Sections 5-8. To review: the Forecast and Prices,
  the Mover's score, the Fire Plan's overkill rule.
- **(t) RUST PORT STAGES 1-9** - REVIEWED in session 24 (Change Record "RUST ENGINE REVIEWED"): two engine bugs fixed, 3-5x faster, random-battle
  check added. What is left of it for a later look: the five Python findings below it in Section 4 (Daniel's call), and the session-24 changes
  themselves (the caches `los_memo` / `table_memo` / `Equipment::memo` and when `Battle::board_changed` empties them; `pyfmt::py_sum`).
- **(s) RUST PORT STAGE 0** (session 22; Change Record "RUST PORT STAGE 0 DONE"). Review: the decision seam changes nothing in
  normal play (`INTEGRATION__decisions.decide` calls `compute()`; the `choose_declaration` move in `attack_resolution._declare`
  is the same code); the recorder's hooks only read; the replay's completeness argument (an exact replay with the bots off proves
  the decision list holds everything the engine needs from them); the coverage list `engine/COVERAGE_GAPS.md`.
- **(m) BATTLE STATISTICS** (session 20). Review: the three engine hooks only read (`attack_resolution.
  run_ranged_phase`, `physical.run_physical_units`, the orchestrator's turn loop); per-attack damage is a total-HP
  difference around each attack (a hit that sets off an ammo explosion counts the explosion); kill credit = the
  first attack that leaves the target destroyed; the analysis in `INTEGRATION__stats_report.py` (Wilson interval,
  percentiles, the "held at its final state" curves); the page (`INTEGRATION__stats_viewer.html`).
- **(n) RUST SPEED WORK** (session 20; Change Records "RUST PORT STEP 1" to "STEP 6", "RUST EVALUATE LOOP: TRIED,
  MEASURED, NOT KEPT", "DECISION"). Review: each Rust copy is the Python's step for step - `fastcore.FastTable`
  (`weapon_selection.FireTable.choose`; `fire_modes.Planner.price_spec`), `PathBoard`
  (`pathfinder._build_terrain_psr`, `ranged_combat._movement_options`, incl. the entry-order quirk where the
  picker reads a state's FIRST PSR count), `LosBoard` (`los._evaluate`), `hex_distance` (round half to even); the
  Python caches (`damage_resolution.get_weapons` / `derived`, `structure_weight.multipliers`, `_ScorerContext`,
  `fire_state`'s `_damage_state`) invalidate on the right events (slot loss, turn start, battle start; smoke for
  the LOS snapshot); the new tests (`test_fastcore.py`, `test_fire_tables.py` with `FIRE_TABLE_VERIFY` and
  `WEAPONS_CACHE_VERIFY`) really exercise the Rust (they fail on a silent fall back, except as noted in the
  movement-search entry).
- **(o) TIERED MOVEMENT ORDER** (2026-11-07). Review: `INTEGRATION__tiers` (the four tiers from the footprints;
  `pick`; `flankers_of`), the hooks in `forces.movement_order`, `orchestrator` and `legate.foe_for`,
  `tests/test_tiers.py`; the two placeholders (union footprint, any-neighbour flank).
- **(p) THE PERIL LINE** (2026-11-07 / 08: `INTEGRATION__vision`, `_peril`, `_stack`, `_triage`; triage on by
  default). Its Change Record entries are marked REVIEW PENDING; it had no queue line until this clean-up.
- (q) THE MAP CLEAN-UP itself (2026-11-10): documents only, no code; check nothing was lost in the move.
- (r) THE PLANS written 2026-11-10: `INTEGRATION__RUST_PORT.md`, `INTEGRATION__STATE.md`, spec T1's formula
  (`INTEGRATION__TASK_SPECS.md`). Worth a second look before a long build starts on them.

---

## 1. SCOPE

Two fully-specified mechs (parsed `.mtf` + pilot skills) + one map →
repeated simulated battles, full turn-by-turn movement/positioning/LOS/
to-hit/per-location damage-crit-PSR resolution, until destruction or
turn-limit → reset, repeat, aggregate stats (win rate, survivor
condition, attacks-to-kill, cause-of-death).

Neither source project alone does this: PATHFINDER has real positioning/
to-hit but a flat-float placeholder HP pool; MECHSIM has real per-location
damage/crit/PSR but only fires an abstract table at one static mech (no
opponent, no positioning, no to-hit). **As of 2026-10-18 the integration
does both, with stubs where rules are missing.**

---

## 2. TURN STRUCTURE (Daniel, 2026-07-25 — build target)

1. Pick map, pick mechs.
2. **Initiative** — roll; loser acts first this turn.
3. **Movement** — turn 1: loser enters from their edge, winner from
   opposite edge; turn 2+: continue from position. Loser moves first both
   cases.
4. **Ranged Combat** — loser fires first, winner second; effects resolve
   simultaneously.
5. **Physical Combat** — if eligible. *(deferred — see Section 4)*
6. **Heat** — heat effects applied (Core Rulebook pp.102-107, 2026-10-19).
7. **End Phase** — cleanup. *(scoped to unconscious-pilot recovery roll only
   — see Section 4)*

| Phase | Where | Status (2026-10-18) |
|---|---|---|
| Deployment | `orchestrator._deploy_home_edges()` | **REAL (Core p.37):** deployment roll, loser picks a home edge (`config.HOME_EDGE_CHOICE`), winner opposite; mechs enter along it on turn 1. `config.DEPLOYMENT = "fixed_hexes"` keeps fixed starts. |
| Initiative | `orchestrator.roll_initiative()` | **REAL**, Daniel-confirmed 2026-08-31. |
| Movement | `orchestrator._phase_movement()` | **REAL:** damage- and heat-aware MP (TSM, MASC/supercharger), immobile (shut down / unconscious) skip, full Walk/Run/Jump envelope with expected dealt/received per spot (`INTEGRATION__ranged_combat.evaluate_going_second`), unconscious-skip, stand-up (`resolve_stand_up`) then move on with the remaining MP (p.51), movement PSR for Run 1+ hex / Jump (`check_movement_psr`; none for Walk, p.111), consciousness checks. The pick: `INTEGRATION__movement_selection.choose`. |
| Ranged Combat | `INTEGRATION__attack_resolution.py` | **REAL:** LOS, rear arc (only rear-mounted weapons fire into it), TN = gunnery + AMM + TMM(actual hexes moved; -4 if immobile) + LOS + range + heat + weapon / targeting computer / arm-crit / sensor / prone modifiers, shut-down mechs don't fire, heat- and ammo-constrained weapon selection, real to-hit rolls, attack direction from geometry, cluster table with Core groupings (Streak, MRM), hit location, damage, crits, explosions, floating TAC, head hits, aimed shots, ammo use, Attack Phase PSR, consciousness. Both sides declare before damage lands (simultaneous). **STUBS:** `unknown_damage_type`, `unconfirmed_weapon_data`, `ammo_data`. |
| Physical Combat | `INTEGRATION__physical.run_physical_phase()` | **REAL (Core pp.76-83):** all seven attack types - punches, kicks, physical weapons, clubs (`INTEGRATION__clubs`), pushes, charges and death from above (`INTEGRATION__charge` / `INTEGRATION__dfa`, declared in Movement via `INTEGRATION__movement_attacks`); bot picks the most expected damage, weighted by hit table. |
| Heat | `orchestrator._phase_heat()` → `INTEGRATION__heat.resolve_heat_phase()` | **REAL (2026-10-19, Core Rulebook pp.102-107):** heat carries over; += movement heat (Walk 1 / Run 2 / Jump, Improved JJ, XXL, super-cooled myomer) + weapon heat + engine-hit heat (5/10) + stealth heat − dissipation (+3 Partial Wing, radical heat sinks, coolant pods); then shutdown roll or restart, ammo and inferno explosion rolls (re-rolled after inferno heat), life-support pilot hits, and next turn's MP / to-hit / TSM effects. End Phase: heat sinks switched off to hold min_heat. **STUB:** `heat_explosion_bin` (bin tie-break needs shot counts). |
| End | `orchestrator._phase_end()` | **REAL:** wake-up rolls, crippled tracking, destruction check. |

Resolved 2026-10-18 (Daniel): TMM uses **actual hexes moved**
(`combat.fc_to_tmm`), not MECHSIM's max-available-MP `compute_tmm()`.

Open question, not decided: does "winner sees loser's result before their
own fire resolves" matter for a headless batch sim with no bot reading it
mid-phase? (Current build: no — both declare first, then both resolve.)

---

## 3. FOUR-PILE FRAMEWORK

1. **When in the turn** (turn-flow control)
2. **Who am I** (mech state)
3. **Where am I** (map/LOS/movement)
4. **What am I doing** (bot decisions — cross-cutting, not a module; see Section 6)

| Pile | Files |
|---|---|
| 1 | `INTEGRATION__orchestrator.py`, `INTEGRATION__results.py`, `INTEGRATION__stubs.py` (registry). Reference only, not imported: `PATHFINDER__combat_turn.py`, `MECHSIM__sim_runner.py` (see Section 5). |
| 2 | `INTEGRATION__heat.py`, `MECHSIM__mech_state.py`, `damage_resolution.py`, `armor_rules.py`, `piloting_rolls.py`, `hit_location.py`, `mtf_parser.py`, `equipment.py`/`.json`, `INTEGRATION__config.py`, `INTEGRATION__attack_resolution.py` (resolution half) |
| 3 | `PATHFINDER__hex_geometry.py`, `board_parser.py`, `terrain_rules.py`, `pathfinder.py`, `los.py`, `combat.py` (movement/rear-arc/TMM pieces) |
| 4 | Scattered — see Section 6, not a file |

---

## 4. OPEN ITEMS

**Combat Lab window sizing (Daniel, 2026-11-21):** the docked Unit Browser's new corner grip and draggable sides (PR 316)
"behave oddly" for Daniel (Firefox), but he said they are not worth fixing on their own, since the layout is up for change
anyway (a square resize handle and a phone-friendly layout are under discussion). Fold into that redesign; not yet decided.

**Movement-selection follow-ups (Daniel, 2026-10-19):**
- Terrain that forces a piloting roll on entry, and mine fields: add expected
  damage to the spot's cost (denominator), as the movement PSR already does.
- (Built 2026-10-19: internal-structure weighting, see Change Record.) Still
  open there: aimed shots at immobile targets, and using the same weighting in
  the real Ranged Combat weapon choice (movement scoring only for now).

**Stubs (all in `INTEGRATION__stubs.py`, knobs in `INTEGRATION__config.py` STUB SETTINGS).**
Each docstring carries a TODO naming what to check (MegaMek names in those
TODOs are from memory — grep before relying on them).

| Stub | What it does instead | Needs |
|---|---|---|
| `unknown_damage_type` | null damage_type → BALLISTIC | equipment.json curation (weapons not in the Core tables) |
| `unconfirmed_weapon_data` | Loud warning; weapon never fires | equipment.json curation - special-rules weapons (MG arrays, TAG, SRTs, HAG damage, MML modes, plasma, VSP damage...) |
| `ammo_data` | Unlimited ammo for a weapon with no shots_per_ton (HVAC, Improved AC - not in the Core tables) | shots_per_ton from Tactical Operations tables |
| `heat_explosion_bin` | Heat ammo explosion: bins still tied on damage value AND shots left picked at random; unknown-damage bins count as 0 | A controller policy (pile 4) |
| `munition_choice` | Which ammunition kind / guidance / Apollo mode fires: `STUB_MUNITION_POLICY` "greedy" (most expected damage this shot; ties keep standard) / "standard" / "random" | Research (Daniel 2026-10-20) |
| `rate_of_fire` | Ultra / Rotary AC shots: `STUB_RATE_OF_FIRE` "max" / "single" / "greedy" (jam risk not priced) | Research |
| `unjam` | Try to unjam a jammed Rotary AC (stand still / walk only): `STUB_UNJAM` True unless prone | Research |
| `escalating_use` | MASC / supercharger / radical heat sinks used this turn: `STUB_ESCALATING_USE` "cycle" (Daniel's 1-on / 1-off) / "always" / "never" | Research |

Replaced by Core Rulebook rules 2026-10-19 (Change Record): `attack_direction`
(p.73), `cluster_grouping` (pp.87, 181), `post_standup_movement` (p.51),
`walk_movement_psr` (p.111), `to_hit_modifiers_not_applied` (pp.66-67, 97-98,
184-200), `rear_mounted_weapons` (p.60), `ammo` / `one_shot` (pp.72-73, 95,
180-182), `deployment` (p.37), `physical_combat` (pp.76-83, partly).

**Rules gaps with no runtime flag** (the current list is printed in every
summary - `INTEGRATION__results.KNOWN_MISSING_RULES`; refreshed 2026-10-28,
the older items here had been built): the twist / flip a TAG designation
uses up; special munitions (G16, deferred); bombast charging, HAG flak,
distant Arrow IV (G18); full buildings / bridges (G22, deferred); fire,
snow / ice, extreme temperatures; heat decisions (cooldown, voluntary
shutdown); domino effects (no third mech). Units that don't load: LAMs
(ultralights and superheavies load since 2026-10-28).

**Core Rulebook vs existing MECHSIM rules - Daniel to decide** (found
2026-10-19 while replacing stubs; MECHSIM left unchanged because these are
confirmed project rules, not stubs):
- (Decided 2026-10-20, see Section 5: multiple PSRs one per trigger, the
  seatbelt check, fall side, Floating Criticals and fight-to-the-death are
  settled.)
- RESOLVED 2026-10-21 (Daniel: "Stand up, tripod, jumping, 4 legged mechs
  should all have answers in the rules. Clear them please." - rules as
  written, RULES_REVIEW F42): standing up -1 per attempt (p.51); tripod -1
  with no leg destroyed plus its dedicated pilot -1 / +2 disabled (pp.236-
  237); leg destroyed +4 (p.111); quads -2 only with all four legs, +1 per
  lost leg for the first two, no PSR to stand with all four legs, one lost
  leg forces no run / jump PSR (pp.238-239).
- RESOLVED 2026-10-21 (Daniel: "Follow the rules, not my calls" - built,
  RULES_REVIEW F43): his 2026-07-12 quad leg rules
  (`mech_state._damage_walk_mp`, `legs_gone`: a quad's lost legs count one
  fewer, so 2 lost legs = Walking MP 1 and 3 = destroyed) differ from the
  appendix (p.238): 1 lost leg -1 Walking MP, 2 lost legs -2 (the effects
  of a hip hit), 3 = a biped with one leg lost (still moves), 4 = both legs
  lost. Now the book's.
- Rear arc: Daniel's 2026-07-20 rule was one hexside (60 degrees); the p.60
  Firing Arcs Diagram (screenshot, 2026-10-19) shows 120 degrees, and
  `INTEGRATION__arcs.py` now follows the diagram (agrees at range 1).
  PATHFINDER's `combat.in_rear_arc` (not wired) still has the old rule.

**AMS readings - Daniel may overrule (Claude, 2026-10-20, `INTEGRATION__ams`):**
- p.206 says an AMS covers "the attack direction covered by the firing arc of
  the location in which the AMS is mounted". Read as: the attacker stands
  inside the AMS's firing arc, worked out like a weapon in that location
  (torso twist, flipped arms, rear-mounted "(R)" AMS). So a left-arm AMS
  covers the forward and left side arcs, a rear-mounted one only the rear.
- "Cannot be engaged if the MechWarrior controlling it is unconscious": read
  as the whole crew (a tripod's gunner can still engage with the pilot out).
  A shut-down mech can't engage either (p.104: activated equipment doesn't
  work, no actions).

**Artemis / Narc / ECM readings - Daniel may overrule (Claude, 2026-10-20, `INTEGRATION__electronics`):**
- A Narc homing pod's worth (Daniel: "the expected increase in damage from its
  opponents missile systems if it lands"): taken as ONE turn's gain, at this
  turn's range and to-hit numbers, heat ignored. The pod lasts the battle, so
  this undervalues it - a natural job for the future-capability Memo.
- Stealth armor / Void-Signature "suffers effects as if in the radius of a
  hostile ECM suite" (pp.202, 209): read as jamming the mech's OWN Artemis
  (an attacker inside hostile ECM), not attacks on it nor pods on it - that
  imaginary field is hostile to the stealthed mech, not to its enemy. And its
  real ECM is off, so attacks on it keep their Artemis / Narc bonuses.
- 31 units carry an Artemis FCS but only standard ammo (e.g. Longbow LGB-0W,
  Hunchback HBK-5SS) - probably sloppy MegaMek files. Rules as written
  (p.197): no bonus without Artemis-equipped missiles, so they get none.
- MegaMek says which launcher an FCS belongs to only by putting it in the
  same location; linked in slot order there (a leftover FCS goes to a
  launcher with none).

**Movement objective vs lethal spots (Claude, 2026-10-20 - RESOLVED
2026-10-21: Daniel's "lifetime" objective with the history blend is the
default; edge deaths 45 -> ~13 per 100. Its side effect, mirror-match stalls,
is Pick up here 0):** Daniel asked why the Hammerhead stands on
the board edge so much (37 of its 57 losses in a 100-battle batch were pushes
or displacement off the board). Traced on seed 2167380083587462785, turn 4:
the push IS priced (the Kontio's modeled reply pushes for 146 = the
Hammerhead's whole remaining armor + structure), but the fast Kontio's
modeled reply from 453 of the Hammerhead's 482 spots is a free shot from
outside its arcs, so those spots score dealt 0 / received (0.4 to 23) = 0,
while the 29 edge spots score 27.8 / 146 = 0.19 and win. dealt / received
can't tell "take 0.4" from "die" once dealt is 0. Options for Daniel:
(a) a lethal guard - a spot whose expected received reaches the mech's
remaining HP (or a push off the board) ranks below every other spot;
(b) a smoothed ratio (dealt + k) / (received + k), so received still counts
when dealt is 0; (c) a difference, dealt - received. Replay of that battle:
https://claude.ai/artifact/NJUknRiK1fcZzUv4A1fndX

**Crew at 6 hits with the unit still standing (found by Hydra's trials, 2026-11-11).** A unit with several crew can reach 6 crew hits and not be
destroyed; the consciousness check then had no table entry and crashed. Placeholder (stub `crew_six_hits`, `piloting_rolls.rs`): that crew member is
out for the battle, no roll. RESOLVED session 25 from the book: six hits = dead (Core p.117, the Consciousness table's 6 column reads
"Dead"), so no roll; the console's secondary warrior takes over (p.203). Stub removed.

**The Rust has moved away from the Python's frozen answers (found 2026-11-20 while retiring the Python, N11; RESOLVED 2026-11-24: `stage6_battles.rs` was removed and
the reference list is the guard).** These Rust tests compared against the answer key and FAILED, identically on `main` before N11 (none is in `run_checks.py`): `stage6_battles`
(41 of 63 battles no longer replay: the deployment draws a different dice call at call 4 in every reference and team battle,
target / foe choices differ, a few hit-location tables differ), `cl2_history` (its Python replay records were left out of the
key for that reason), `stage2_los` (hex_line and LOS step lists differ on large boards), `stage3_units` (a parse warning the
Python printed is not printed), `bv_check` (the BV now matches MegaMek, not the Python: superseded by `check_bv_megamek.py`).
Many are the Rust's deliberate changes since 2026-11-11 (deployment placed / in turns, spotting, split fire, T16, BV, rules
fixed Rust-only), but nobody has checked each one: some could be bugs. The Rust reference battles (`check_rust_reference.py`)
are the regression guard now. To look at one: `cargo test --release -p btsim_core --test stage6_battles` (it names each).

**Known issues found by the Rust review (session 24, 2026-11-11; the Python is frozen during the port, so none is changed).**
**DANIEL, 2026-11-11: fix these in the Python AFTER the port is otherwise complete ("We'll leave correcting the python code for future you"); the
lookahead dice are not a worry as long as both engines are wired the same way (they are: the Rust copies the quirk and draws from the battle's dice
too - only the number of draws differs, which shows in an exact replay and not in batch statistics). The switches that are off by default stay
untranslated "until they're actually needed". What is left of the port is finishing work for smaller models.**
- FIXED session 25 in both engines (Daniel: "a free floating dice outside of the seed"): the lookahead now takes the re-roll's
  exact average (Head rows dropped, the rest scaled by 1 / (1 - P(head))), draws no dice and prints nothing. Was: a bot's lookahead rolls REAL dice: `structure_weight.hit_spread` calls `hit_location.resolve_hit_location`, which re-rolls a head result on a unit
  whose head is destroyed and whose cockpit is in the torso (Core p.203) with `config.roll_2d6` and logs each re-roll. So a bot that is only thinking
  uses up battle dice and prints dozens of "Head already destroyed ... re-rolled" lines (fixture `fza_240`: 47 in one move). Suggested fix: in the
  lookahead, spread a head result over the other rolls instead of rolling.
- Crash: `weapon_selection._finish_choice` compares `w.heat <= remaining_budget` for a weapon whose heat is None (a profile weapon priced by the
  Planner, in the min-heat padding). Met with Parash 2 (Princess) v Uraeus UAE-7R (Gladiator), `tools/port_fuzz.py exact 182 1`.
- Crash: `capacitor.set_charged` adds to `ppc.base_damage` when it is None (Phoenix Hawk PXH-7KJ "Jasmine"), `tools/port_fuzz.py exact 242 1`.
- Crash (read from the code; the Rust had the same and is fixed): `ranged_combat.path_to` with `entry_edge` builds a table from an edge hex an
  enemy stands on - "Start hex ... is not on the loaded board".
- `smoke._changed` empties only the standing / standing LOS cache (`geo_cache.board(_BOARD)`): lines cached for a prone attacker or target keep
  their pre-smoke answer.

**Known issues found against MegaMek (session 30, Claude; MEGAMEK_BRIDGE Section 3e):**
- ~~LINE OF SIGHT sampled one point per hex step~~ FIXED session 30 (Daniel: "Tier 1 bug"): `los::hex_line` is the true
  centre-to-centre line (`mm_line.rs`, MegaMek's trace, checked on every pair of an 11 x 11 board); the old sampled line
  stays only for jump paths and a death from above's last hex (`hex_line_sampled`). The Rust's LOS no longer matches the
  frozen Python. Still open from the bridge: two unexplained Run refusals (1207, 0704).
- When CASPAR / Princess moves after its foe, MegaMek's estimate of that moved foe (BasicPathRanker.evaluateMovedEnemy)
  can be far from ours and from MegaMek's own to-hit (one traced case: 45 dealt / 0 taken in MegaMek, 2 / 5 in ours, 25
  actually taken). Most of the remaining 24% of moves that differ. To trace: MegaMek's FireControl guess for that case.
- ~~64 of Hydra's ~220 moves refused by MegaMek~~ TRACED and fixed (MEGAMEK_BRIDGE 3e): a gyro-less enemy written off by
  FIGHT_TO_THE_DEATH off, and heat effects never applied in bridge games. Standing-up facing FIXED (sent as turns after GET_UP).
  Later refusals traced too (a lost hip, a GET_UP with the gyro gone, an unlocked twist; MEGAMEK_BRIDGE 3e); one Run
  refusal (to 1207) not reproduced - the per-game bridge logs now keep MegaMek's reason if it recurs.
- `caspar_red__hy_8v8_valley` reached the 100-turn cap after the tie-break fix (a possible flaw, Daniel). RE-CHECKED 2026-12-02: it no longer does; the one reference battle that prints the turn-cap NOTE now is `hydra_nowait_red__hy_8v8_valley` (same board, Hydra without waiting).

**BattleROM bugs and features list (Daniel, 2026-11-22, night): 29 items recorded; 2, 10, 11 (TAG), 13, 15 fixed 2026-11-24** - `INTEGRATION__PLAYER_DECISIONS.md` Section 24 (movement: jump toggle, stand-up undo and free turn,
moved-unit signal, initiative in the title bar; firing: ground target with the -4, Fire! with nothing selected, Alpha Strike button, red Fire!, partial fill, a skipped attack phase when a torso twist
would bring a target into sight, one shot per weapon per turn, long-press on an enemy; TAG: commit button, two reports of TAG ending the person's whole ranged phase, TN in the report; reports: hit-by-hit
effects, who / who, critical slots highlighted, opens at the latest phase, Get Results; physical attacks: the ranged weapons table, best limbs only, their damage in the results' per-weapon stats; left / right health bars; REC as the replay bar; Play
and Replay one tab or not (Daniel's question); heat maps as toggles; an audit of the whole conversation for missed details).

**ENGINE PASS FOR MISSING OPTIONS (Daniel, 2026-11-24: "With turning on the ground missing, I think were going to have to do an engine pass
to add in missing options. But lets continue bug fixes. We'll probaby find more holes along the way.")** Holes found so far, to add to as the bug hunt
goes on: (1) DONE 2026-11-24: a person's 'Mech that stays prone may turn on the ground, 1 MP a hexside (Core p.51; `BotSet::prone_turn`, the stand_up answer's "facing"; bots always try to stand, unchanged);
(2) MOVED TO THE WISH LIST (Daniel, 2026-11-24: "Optional initiative die goes on the wish list for when we add more game options"): the optional
Initiative Die (Core, Initiative Phase section); (3) DONE 2026-11-24, the MegaMek / bridge movement-options audit (Section 24 item 2): MegaMek's `MoveStepType` (enums/MoveStepType.java) against
the engine, for 'Mechs. Have: forward, backward, turns, get up, jump, charge, DFA, unjam (a declaration, not a step). MISSING, Core: GO_PRONE (drop to the
ground, p.51), voluntary SHUTDOWN / STARTUP (an End Phase choice, p.105), LATERAL shifts for quads (p.238; the engine loads quads), leaving the battlefield
by the home edge under the optional Forced Withdrawal rules (FLEE; p.230 / missions). MISSING, TO:AR / TO:AUE (later books, the library has them):
CAREFUL_STAND, HULL_DOWN, EJECT (Core has no ejection rule; TO:AR's advanced combat does), mechanical jump boosters. Bridge (DECISION_HOMES Section 12):
charge / DFA and the arm flip are sent as MegaMek's own fallback, not our choice. Not 'Mech moves (vehicles, aircraft, infantry, cargo): not listed. (4) bug B5, attacking a hex (the ground): Core p.64 makes a hex an immobile target (-4), p.66 drops the target hex's terrain modifier,
the adjacent-hex rule changes for hex targets (p.65), and area-effect weapons never take the -4 (p.180). The engine has no ranged attack on a hex at all
(only distant artillery aims and TAG); it matters for buildings, minefields, artillery and TAG. (5) DONE 2026-11-24: `weapon_attack_tns` with `at_hex`
(TAG at the hex) now takes the -4 and leaves out the target hex's woods / smoke (p.64-66; not for area-effect weapons, p.180). No reference battle changed.
(6) DONE 2026-11-24 for a person's units (bots unchanged): dropping to the ground (Core p.51; the movement answer's "prone": true, a toggle in the move
sheet), voluntary shutdown and restart (Core p.105; the End Phase / Inspector switch "power"; a unit shut down by choice is asked every End Phase and
stays down until restarted), ejection (TO:AR p.164-165; the movement answer "eject": true behind a confirm card; the landing roll with the terrain, prone,
unconscious and head-damage modifiers; the engine has no infantry, so the abandoned 'Mech leaves the battle and the MechWarrior on foot is not played on;
auto-eject on an ammunition explosion and ejecting from a prone 'Mech's stand question are not built). (Quad lateral shifts and the mechanical jump boosters were built 2026-11-25, `tests/lateral_moves.rs` / `jump_boosters.rs`; re-checked 2026-12-02.) Still open: Forced
Withdrawal by the home edge (p.230), and the TO:AR hull down (careful stand and the jump boosters are built; Daniel, 2026-12-02: the Tactical Operations options can stay on hold).

**SESSION 35 WORK ORDER (Daniel, 2026-11-24), in this order, then publish the website:** (1) the design-record audit only (Section 24 item 25);
(2) the engine pass above (TAG at a hex, turning while prone, ground targeting, the movement audit, drop / shut down / eject); (3) the reports (items
17-21, 24a); (4) movement and turn flow (items 3, 4) plus, new: "a clear signal of torso twists made by both sides"; "Attack lines drawn for both
sides (So you can see what is shooting at you. Long press on the attack line to get details of that attack.)"; "Jump toggle in the movement tracker
in the lower left of the screen. (That area is slated to become a conditional button and information spot. Switches movement modes, activates RHS or
Coolant pods. Maybe others. Details later)"; (5) the left / right health bars (item 24). Daniel: "a lot of that is needed for situational awareness
and options to make the game playable. And I don't think any of it will conflict with my goals to rework the UI." Event records get simplified in
another conversation afterwards.

**THE ANSWER KEY HAS DRIFTED (found 2026-11-24, Claude; RESOLVED the same day: the test was removed, see Section 7):** `engine/core/tests/stage6_battles.rs` (the Rust v the frozen Python answer key, battle by
battle) is NOT in `run_checks.py`, and on main 41 of its 63 battles already fail (the 'ref_' and 'team_' battles at dice call 4-5, many 'cov_'
battles later): intended engine changes since the key was frozen. Daniel, 2026-11-24: "The answer key is there to prevent unintended changes. Its not
there to hold us back." Known, deliberate differences are listed in that test's `known_changes`; the failing battles need sorting (re-freeze the
key from today's engine, or list each change). RESOLVED: `stage6_battles.rs` was removed; the reference list (62 battles) is the guard.

**Minor bug fixes (Daniel, 2026-11-25):**
- ~~**'Mech bases being 2 levels high did not make it into the live version.**~~ FIXED 2026-11-27 (`tabletop.js`: `V.baseH = 2 * R * 0.17 * relief / 100`, re-checked 2026-12-02).

**Known issues to fix later (Daniel, 2026-12-01, from his first online test; "this goes into a bug report to be dealt with later"):**
- ONLINE: the two games drifted apart in short order (both sides "waiting for the other"). Claude's fix, built 2026-12-01 but NOT confirmed by Daniel: a person's queries and answer go through one line (a second quick query used to run on the other machine but be refused here), only queries the engine took are sent, and a fingerprint of every question is compared between the machines (the page now says "The two games have drifted apart" with the question number). If it happens again, the saved game file and what he did just before are the evidence.
- ONLINE reconnect (Daniel, 2026-12-01, first real test, PC host + phone): the phone chose Leave, then Play online again, and the PC's Menu Reconnect joined the phone's NEW lobby: a fresh game, both had to press Ready again, and the phone said the PC must press Ready on the Units tab (hidden behind the play window). By design (Leave ends the game; a reload loses it), but: (1) tell a player in a lobby when the other is waiting for their Ready (and bring the Lab tab forward), (2) a way to resume a left game from the shared event record, (3) an automatic test of the proper path (nobody leaves: Menu, Reconnect on both sides, resend, the game goes on). (4) The first real stall: Thunder's last fire answer never reached the phone (a lost message or a stuck apply); fixed by a 4-second resend ask, plus the Menu "Download the online log".
- ONLINE: the connection codes are long (574 characters in the local test) and a pasted link opens inside Discord or Messenger's own browser. BUILT 2026-12-01: a short room code through a small relay (`online_relay/`, README has the deploy steps); STILL NEEDS Daniel to put it on Cloudflare (`npx wrangler login`, `npx wrangler deploy`) and tell Claude the address for `DEFAULT_RELAY` in `online.js`.
- ~~MOVEMENT, SUPERCHARGER / MASC~~ FIXED 2026-12-02 (Change Record, engine bug pass 1): the extra MP is reachable, the hexes that need it are tinted orange (MegaMek's MASC colour), the systems are rolled only if the chosen move needs them, and when one of two is enough the hazard pop-up lists both with their numbers and lets the player pick.
- MOVEMENT SCREEN LAYOUT (Daniel's ideas): the hazard warning ABOVE the commit button is DONE 2026-12-02 (a tap on Commit pops the card up just above it, and so does a hold). STILL NOT RULED ON: a bigger, more prominent commit button; Undo stacked above Cancel; the secondary mode button to the right of the commit button, or a smaller heat widget with a second contextual button.
- ENTERING THE BOARD BY JUMPING (Core p.224): was not allowed; built 2026-12-01 (`move_options.rs` `entry_options`, test `jump_entry.rs`), reference battles unchanged.

**Re-checked 2026-12-02 (Daniel: "double check that these are current"):** still open and present in the code: the REC layer list below except the last item (the old replay viewer is no longer the Replay tab: the front page's Viewer replaced it); entering or leaving a candidate timeline still reloads the play page (`tt_layer.js` `location.href`); the replay record still travels in localStorage (`bm_replay`); a mid-game switch to hydra / caspar / bttt is still not offered (`play.js` has no such switch); the Report / Inspect copy buttons (`#tt-repcopy`, `#tt-inspcopy`) still exist (their overlap with the report text was NOT re-seen on a screen); the Gladiator walk-on deployment report (2026-11-21) was NOT reproduced since. REACTIVE ARMOR (Daniel, 2026-12-02): FIXED the same day with the other armor types (Change Record "Armor types brought to the book"); the finding was: half modelled and not as the book has it: `armor_rules.rs` halves the whole attack's damage (round down, minimum 1) for missile and area-effect damage, while the book (Core p.202, library `weapons-equipment-part2.md`) says each armor point absorbs TWO points of damage from AE and M attacks, single leftover points still destroying one point (so 5 damage destroys 3 points, not 2.5 halved), and the critical-hit side (a critical to a reactive slot forces a second 2D6; on a 2 all armor in the location is destroyed and the structure takes 1 more) is not built (only the backlog line "Reactive Armor's full secondary crit roll"). 

**Known issues to fix later (REC layer, 2026-11-27, Claude; the build prompt said log them, not fix them):**
- The Report button (a fixed copy, `#tt-repcopy`) and the Inspect button (`#tt-inspcopy`) sit on top of the report panel / the inspector and cover whatever text is under them.
- At a past REC step the wings and the inspector still show LIVE data for a unit (only the board, strips and chips are drawn from the past state).
- The report as the bottom half of the screen is small in landscape on a phone (about 195 px) and covers the commit button there; the map above it is usable.
- A mid-game switch of a team to hydra / caspar / bttt is not offered (they need per-team structures built at the start of the battle).
- Entering and leaving a candidate timeline (Meddle here, Live) reloads the play page (the original save is never overwritten; a second game in the worker would avoid the reload).
- The replay record travels in the browser's localStorage (`bm_replay`, and in `bm_play_result` for Get Results): a very long battle may not fit (about 5 MB); Get Results then goes without the replay, and Watch replay says so. IndexedDB would lift the limit.
- The old `INTEGRATION__replay_viewer.html` is no longer what the Replay tab shows (it stays for the published demo page, `tools/make_lab_demo.py`).

**Known issues to fix later (Daniel, 2026-11-21):**
- **Gladiator vs Gladiator ran a deployment step with the Core Rulebook's "walk on" setting active.**
  Daniel saw a deployment step in a Gladiator-vs-Gladiator battle where the units should have walked
  on from the map edge, so the decision loop may not honour the walk-on setting (or it calls the
  deployment decision regardless). NOT yet traced; Daniel: "leave Gladiator as a bug to fix later".
  When picked up: reproduce with `btsim` on the same seed, then read the deployment path in the
  Gladiator decision loop before changing anything.
- **Waypoint routes are walked as drawn - FIXED 2026-11-25** (Daniel, 2026-11-24: "Follow the route as drawn ... Follow as drawn lets the humans avoid hazards at least"; this replaced his 2026-11-22 ruling that the engine's own route to the last hex was fine). The page sends the waypoints with the move; `drawn_route.rs` rebuilds the same route (the cheapest way to each waypoint in turn, then the turns to the chosen facing), the pick carries it (`Pick.route`) and `orchestrator::walk_path` walks exactly those steps, rolling each PSR and taking each hazard where the route puts it. Mode, hexes moved (TMM), heat, PSRs and hazard shown are those of that route. Still open: backward steps inside a waypoint leg (the tables are built without them, so a hex that is cheapest to reach in reverse cannot be a waypoint), jumps, stand-up and entry moves (no waypoints), charges. The 2026-11-22 text, for the record: the unit took the engine's own best route (most hexes moved).
- **Ejection and voluntary shutdown are not modelled** (Daniel, 2026-11-21: "leave out for the moment ... make sure they're a known short fall"). UI plan: Shut down on the engine's critical-stats page, Eject on the cockpit (`INTEGRATION__PLAYER_DECISIONS.md` Section 12). Other unit types (vehicles, infantry) also later.
- **Laser insulator's critical-hit rule is not modelled** (Daniel, 2026-11-25: "Add the laser insulator to the known bugs list for later disposal"). Found in the MegaMek 0.51.01.14 wellness check:
  an insulated laser takes a critical hit when its attack roll is an unmodified 2 and a 2D6 roll then comes up 8+ (TO:AUE p.134 per MegaMek's `EnergyWeaponHandler.checkInsulator`: a critical slot of the laser on a 'Mech, the
  laser itself on units that count the insulator as part of the weapon). The engine knows the insulator only for Battle Value (`battle_value.rs`, F_LASER_INSULATOR: heat -1, minimum 1). Not yet checked in the engine: whether the
  insulator's heat reduction is applied in play. When picked up: read TO:AUE p.134 from the rules library first (not from memory), then add it as a switch-free rule or an option per Section 7, with a reference battle.

**Known issues to fix later (found session 13, Claude):**
- ~~FLAKY CHECK~~ FIXED 2026-10-29 (Claude): it was `test_superheavy.py`
  `superheavy_slots` - the ammo blast rolled its critical-hit checks with live
  dice, and about 1 run in 20 a critical set off another bin (one pilot hit
  more than the check expected). The check now pins those rolls to a miss
  (old version: 3 failures in 60 runs; new: 0 in 30). Earlier notes:
  One `tests/run_checks.py` run once reported "40 of 41 checks passed, 1
  FAILED" and the failing line was not captured; the next ~10 runs were all
  green. A flaky check somewhere (a shared cache or file written by two checks
  running side by side is the first suspect). If it shows again, keep the
  output. Seen once more 2026-10-29 ("41 of 42 ... 1 FAILED", output cut by a
  `tail -1`; the next 3 runs green).
- (found session 14, Claude) `mech_state.is_crippled` (logged as "now
  CRIPPLED" in the End Phase, nothing else reads it) uses the BattleMech
  Manual list Daniel quoted; the Core Rulebook's Crippling Damage ('Mechs,
  p.228) is a different, shorter list (two engine hits; two destroyed limbs
  with a leg among them; a destroyed torso, which a standard or compact fusion
  engine may ignore on a Piloting Skill Roll). Only matters once forced
  withdrawal is built (Daniel, 2026-10-29: crippled means "that pilot should
  run" - not a mission kill).

**Known issues to fix later (Daniel, 2026-10-20):**
- **Split items in a shared location (cleanup sweep; Daniel, 2026-10-21).**
  `mtf_parser._join_split_items` joins the parts of an item split across 2
  or 3 locations by name and slot count. Two of the same item that both put
  slots in one location (two Thumpers sharing the centre torso, possible on a
  superheavy) run together there into one part, so neither adds up and both
  stay short (a WARNING, not a silent mix-up). The Uni ATAE-70 ArtilleryMech
  (its Thumper 1 + 7 + 7 across three torsos) is an illegal design, not
  labeled as one (Daniel). Let the code sit until the cleanup sweep.
- ~~**Scatter vs the firing arc.**~~ FIXED 2026-10-21 (Claude): a missed
  Arrow IV / artillery cannon walks its scatter path a hex at a time and
  lands in the last hex still inside the launcher's firing arc (pp.182-183,
  `attack_resolution._resolve_area_miss` / `_in_firing_arc`: the mech's
  facing and this turn's twist / flip / turret). Held back all the way, it
  lands in the target's hex and deals the full area-effect damage.
  `tests/test_weapons.py` arrow_iv_scatter_held_by_firing_arc.
- ~~**Machine gun array ammo.**~~ FIXED 2026-10-21 (Claude): each gun still
  takes its own round, but guns sharing a bin used to each count the whole
  bin, so a bin with 1 round left fired every gun in the array. Now the
  rounds are counted once for all the guns (`fire_modes.mga_firing_guns`,
  `take_array_rounds`). Tested: shared bin, 1 / 2 / 0 rounds left, a
  destroyed gun drops out (`tests/test_weapons.py` machine_gun_array_ammo).

**Map terrain waiting on rules (Daniel is hunting them, 2026-10-21; updated
2026-10-27 - magma, hazardous liquid, ultra-heavy woods, fortified, planted
fields and impassable hexes now play from TO:AR, RULES_REVIEW F57-F59):** these
stop a map loading (`terrain_rules.UNSUPPORTED_FEATURES`); counts are of the
192 16x17 maps in `data/maps.zip` (`python tests/survey_maps.py`):
- Bridges - 11 maps. In the Core Rulebook (pp.53, 131: paved bridges are
  roads, otherwise buildings; under-bridge movement; capacity, collapse), but
  they lean on the full building rules.
- Fuel tanks - 6; hazardous liquid - 3; ultra-heavy woods (density 3) - 3;
  fortified hexes - 2; planted fields - 2; elevators - 1; impassable - 1;
  magma - 1 (the Core Rulebook only mentions it in passing and points to
  *MapPack: Volcanic*). None of
  these are in the rules library.
- Solaris arena maps (e.g. Hartford Gardens, Scrapyard) are walled: their
  east / west edges are all building, so a home-edge deployment there means
  neither mech can enter (both destroyed, p.37). Arenas need a deployment
  zone inside - Daniel's call.
- Not blocking, ignored: MegaMek "arms" / "legs" terrain (severed limbs lying
  in a hex, 4 maps) - pick-up isn't on (clubs, p.79).

**Weapon-use readings (Claude, 2026-10-20, `INTEGRATION__fire_modes`):**
- DECIDED (Daniel): an attack on a hex (Apollo saturation, Arrow IV) takes no
  target modifiers - no TMM, not even the immobile -4 - "so its usually gunnery
  + range + LOS blockers". MML LRM rounds group by 5 (the p.250 C7/C9 is a
  typo), SRM by 2. ATM ER / HE use the launcher's shots per ton.
- DECIDED (Daniel: "Arrow IV to hit sounds correct"): the attacker's own
  modifiers (movement, heat, sensors) and LOS apply; range, target movement,
  immobile, prone-target and target stealth don't (hex attack). Area-effect
  damage on a 'Mech: 5-point groupings (pp.87, 182). Scatter stays inside
  the firing arc (fixed 2026-10-21, see "Known issues" above).
- Machine gun arrays: one round from each gun fired, shared bins counted
  once (fixed 2026-10-21, see "Known issues").
- Heat on the target (flamers, plasma) is priced at `TARGET_HEAT_WORTH` (0.5
  damage a point) - a placeholder for Daniel; without it a plasma cannon (no
  damage) would never fire.
- Unjam attempts are declared at the start of the Movement Phase for both
  mechs (the rule only says "during the Movement Phase").
- The Core Ultra AC has no jam rule (only the Rotary jams) - followed as written.

**TODO noted in code:** a failed movement PSR drops the mech in its END hex;
in tabletop play it falls where the check was failed
(`orchestrator._phase_movement`).

**Other open items:**
- `config.PROMPT_FOR_MAP` works (2026-10-28, `INTEGRATION__map_picker`): a console menu; the GUI will call the same library.
- `STITCH_MAPS` works (2026-10-28): `STITCH_BOARDS` names the boards, row-major.
- ~~Full `MECHSIM__equipment.json` not available (only the 14-entry
  mini)~~ RESOLVED 2026-10-19: the full DB is now `mechsim/equipment.json`
  (689 entries, 166 verified; 279 weapons, 144 with damage stats). Improved
  Jump Jets and Endo Steel are recognized; jump-jet crits now reduce jump MP.
  Its `_meta.entry_count` says 1086 - stale, the file holds 689.
- 2026-10-19 rulebook fill pass (see Change Record): 176/279 weapons now have
  damage + heat + range (was 144). ISLBXAC10 fires (as a flat slug - LB-X
  cluster mode still not modeled). Still unfilled, by design: special-rules
  weapons (ATM/iATM, HAG, MML, VSP, Heavy Gauss, Snub-Nose PPC, artillery,
  Narc, mortars, plasma, TSEMP, AMS, pods, MG arrays, Silver Bullet Gauss),
  footnoted damage cells (flamers, Nail/Rivet Gun), one-shot launchers
  (stats copied from base launchers 2026-10-19 - see Change Record),
  and items with no table row. `shots_per_ton` filled 2026-10-19 (107 weapons; ammo is tracked).
- ~~Minimum range not applied~~ RESOLVED 2026-10-19: penalty applied in
  `weapon_selection._weapon_range_mod` (+1 per hex inside minimum; missing
  `range.min` = 0). One-shot launchers carry their base launcher's stats;
  the fire-once limit is enforced since 2026-10-19 (`INTEGRATION__ammo`).
- Pile 1 reconciliation: `sim_runner._resolve_hit`/`resolve_weapon_attack`
  are absorbed (`INTEGRATION__attack_resolution`). `combat_turn`'s two-ply
  search and closing-fallback are NOT — don't delete `combat_turn.py` until
  movement selection replaces them or Daniel decides they're not wanted.

**Weapon data model gaps:** LB-X/Ultra/Rotary cluster math,
HAG range damage, Artemis, ammo variants (inferno effect on targets). The
one-shot fire-once limit is enforced since 2026-10-19.

**Cross-cutting hazard — RESOLVED 2026-10-18:** the
load-MECHSIM-then-purge-then-load-PATHFINDER workaround in
`INTEGRATION__weapon_selection.py` deleted `INTEGRATION__config`'s own
`config` registration and made the next `import config` fail (confirmed by
a live import test). Removed. Both directories now go on `sys.path` once.
No PATHFINDER module used by the battle loop imports `config`.

**Deferred by explicit scope call, not gaps:**
- End Phase beyond unconscious-pilot recovery (heat restarts happen in the
  Heat Phase, p.105; voluntary End Phase shutdown is a bot decision, not built).

**Source-project backlog** (not integration-blocking, real but unwired):
- MECHSIM: Clan free CASE auto-injection at parse time; Reactive Armor's
  full secondary crit roll (only flat halving is wired); Modular Armor;
  Shields (no spec); Superheavy/Compact engine 2-hit exception; LAM/exotic
  Config types; `equipment.json` curation (166/689 entries verified,
  rest generic padding); PSR special cases (quad-all-legs, AES-in-legs,
  Tripod, small/torso cockpit) specified but not implemented, cockpit-type/AES
  not parsed.
- PATHFINDER: impassable-hex detection (`.board` always reports `False`,
  no confirmed rule); bridges (refused at map load since 2026-10-21 - see
  "Map terrain waiting on rules"); ~~elevation cap on single-step movement~~
  (built 2026-10-21, pp.46-47); LOS rule-6 tie-break is a placeholder pending a real
  evaluation function; closing-turn reweighting formula undesigned;
  persistent cross-call LOS/damage-EV cache (currently rebuilt per
  candidate); JSON export of search-state (deferred).

**Known Issues (unresolved):**
1. `equipment.json`'s `category` field only has `weapon`/`ammo`/`misc` —
   heat sinks are `misc`; finding them needs a name match, not a category
   filter.
2. ~~Pathfinder's LOS tie-break is an explicit placeholder~~ - 2026-10-21:
   the target picks one side of a border line for the whole line (p.56),
   the side worse for the attacker (RULES_REVIEW F41).
3. ~~MECHSIM's PSR system has only ever been smoke-tested against the
   hardcoded fixture mech~~ — 2026-10-18: now exercised against real parsed
   .mtf units (Attack Phase 20+ damage, leg actuator, hip-triggered movement
   PSR, falls, failed stand-up, consciousness) in live battles.
4. MegaMek export quirk: a location's armor-type crit slots can appear
   in a *different* location's crit list — always read armor type from
   the location's own header line, never infer from crit contents.

---

## 4a. TORSO TWISTING (and firing arcs)

*Everything about torso twists and arc changes in one place. Code:
`INTEGRATION__arcs.py` (its docstring is the rule summary with page cites);
rules text: `rules/Battletech_Rule_Reference_Index.zip`, combat-part1 entries
CR-CMB1-FIRING-ARCS, ARCS-TORSO-TWIST, TORSO-TWIST, REVERSING ARMS; appendices-a-c
(tripods, quads). Tests: `tests/test_arcs.py` (10 checks) plus the arc checks in
`tests/test_movement_selection.py`.*

**Firing arcs (p.60, Daniel's diagram):**
- The angle of the centre-to-centre line from the attacker's facing.
  Forward within 60 deg (120 wide), left/right side 60-120 deg (60 wide each),
  rear beyond 120 deg (120 wide). A hex on a boundary goes to the forward arc
  (vs a side arc) or the side arc (vs the rear arc). All 15 labelled hexes on
  the diagram are reproduced by `tests/test_movement_selection.py`.
- Weapons by arc: forward = everything but rear-mounted; left/right side =
  that side's arm weapons (a weapon split torso/arm is forward-only); rear =
  rear-mounted only. Prone doesn't change arcs.
- Leg weapons use the legs' forward arc (the facing). Tripods (p.236): the
  left / right leg arcs start two hexsides left / right of the front, the
  centre leg's at the front.

**Arc actions - what a mech declares at the start of attack declaration,
Ranged or Physical phase (p.61):** `arcs.ArcAction(twist, flip, turret)`.
- **Torso twist (p.62):** one hexside left or right; a **tripod any hexside**
  (p.236). Shifts head, torso and arm weapons, punches, clubs and physical
  weapons; never leg weapons, kicks, the facing, or how the mech is hit (p.73).
  Prone mechs and quads can't twist.
- **Reversing (flipping) arms (p.62):** only a design with neither hand nor
  lower arm actuators in BOTH arms and no torso/arm split weapon (all or
  nothing, FAQ p.243; losing actuators to damage doesn't qualify; losing an arm
  doesn't disqualify the other). Arm weapons then fire only into the rear arc;
  no punches or arm physical weapons. Not while prone.
- **Quad Turret (pp.61, 205):** weapons marked "(T)" on the crit line (now kept
  by `mtf_parser` as `Equipment.turret_mounted`) fire into the turret's forward
  arc, turned any number of hexsides at each declaration; this is separate from
  the once-a-turn twist/flip. A crit on the turret slot locks it at the
  direction it last had (`turret_last_offset`).
- **Once a turn:** a twist OR a flip, not both; once declared it stands for the
  rest of the turn (`arc_action_locked`). A mech that declared neither in the
  Ranged phase may twist in the Physical phase (p.76). End Phase: torso
  forward, arms back (`arcs.end_turn`, called from `orchestrator._phase_end`).

**Physical Attack Phase (`INTEGRATION__physical.py`, pp.76-83, 237):** arcs come
from `arcs.arcs_between` (the old nearest-hexside code is gone). Punches and arm
physical weapons use the twisted torso's forward / that arm's side arc; kicks the
legs' forward arc. Tripods attack physically only into the twisted torso's
forward arc, kicks included, never into a side arc.

**Who picks (bot choices, pile 4):**
- Ranged: `attack_resolution.declare_attacks` tries every legal action and keeps
  the one with the most expected damage; no change wins ties; if nothing fires,
  nothing is declared (so the Physical phase may still twist). Next to the
  target (2026-10-19) it scores each action together with each physical plan
  that can follow: ranged fire without the weapons in the punching / kicking
  limbs + the plan's expected damage, since the twist stands for both phases
  and a limb that attacks physically can't have fired (pp.62, 76, 82). The log
  says when weapons are held back for a punch.
- Physical: `physical.choose_attack` re-picks with what actually happened (fired
  weapons, falls): every twist still allowed x attack type, most expected damage.
- Movement scoring (`ranged_combat.MoveEvaluator`) takes each side's best
  action per spot, physical plans included for spots next to the enemy (both
  ways). That is the real rule: twists are declared at attack declaration,
  after movement (p.61). `physical.Planner` caches the options per reach case
  (cost: about 2.5 s a turn on the default battle, was ~1.9).

**Not modeled / not reachable:**
- TAG designation (p.53) uses up the turn's twist/flip, but TAG never fires
  yet (`stubs.unconfirmed_weapon_data`); `arcs.declare` is the hook if it does.
- Shoulder / head turrets are Tactical Operations equipment, not Core: their
  "(T)" weapons are treated as fixed forward.
- Primary target in the forward arc (p.64) and hidden-unit point-blank shots
  (p.230) need more than one enemy / hidden units - the sim has neither.
- Push (p.83) ignores twists - pushes aren't built.

**Claude's calls (not settled by the rules - Daniel may overrule):**
- A rear-mounted weapon in a flipped arm still fires only to the rear.
- The Physical phase never chooses to flip (it only takes punches away).
- Turrets: the locked direction is the last one declared before the crit.

**Gotchas:**
- The rear arc is now 120 deg. Daniel's 2026-07-20 one-hexside (60 deg) rule
  is superseded by the p.60 diagram (identical at range 1); PATHFINDER's
  `combat.in_rear_arc` (not wired) still has the old rule. Listed for Daniel
  under Section 4 "Core Rulebook vs existing MECHSIM rules".
- Attack DIRECTION (front/left/right/rear hit tables, p.73) is a different
  thing from firing arcs and is unaffected by twists.
- History: Change Record, 2026-10-19 entries "Firing arcs and torso twists"
  and "Arc actions".

---

## 5. DECISIONS LOG (Daniel's calls — implementation may not override)

- **P10 reversed (Daniel, 2026-11-25):** the map view is a 3D tabletop, not a flat squashed one: hills rise, buildings and trees stand, units stand on
  raised hex bases with MegaMek's top-down sprite ("Bases need to remain hexs. It helps with the concept of Front."; "the tall base seems a
  reasonable fill in until we figure out better art"; bigger 'Mechs get bigger bases). MegaMek's sprites may be used: "sprites are licensed as allowed
  to be used for non commercial purposes, which is us". Details: Section 0, P10.

- **Daniel's list (2026-11-20):** Short-Short stays off ("Short-Short was worse than Short [Grid] and thus it has not been
  used since"; first mover 91.0% of range v Short Grid 96.1%, Change Record): the open call is closed. Princess v0.50.07 to
  be removed ("I don't think we're ever going to use 50.07 princess again"). Princess needs AMS on / off and ammo
  conservation. NARC RULE: "if a team has Narc or iNarc with homing beacon ammo on its side, all standard LRM and SRM ammo
  in their force is replaced with Narc homing ammo. Ammo choice can be changed later." Unit windows: "That edit unit stats
  button is going to have to go a layer deeper under a configure unit button." C3: "setting up the network will have to be
  part of that configuration window. Note that connecting to a network increases a units BV." Underwater movement and
  firing: build it. Evade is TacOps (TO:AR p.16); searchlights wait for a night option; Tactical Genius "someday maybe".
  The list is backlog N (Section 0).

- **Split fire, indirect fire, on-board artillery (Daniel, 2026-11-20):** "Lets start with functionality that princess
  probably needs. Split fire, indirect fire, and artillery." Then: "split fire yes. Completeness and the wiring in place
  for when our bots expand their minds." "We are not incorporating Support or asset rules unless we get really bored and
  want to be completionists. Artillery has to be on board with what the units can use." "Be sure to have stub markers for
  features Gladiator and Hydra don't know how to do or use yet so we remember to come back and fix them." So: the engine
  gets split fire (Core p.64), indirect fire with spotting (p.70, p.62) and artillery the units carry (Arrow IV close and
  distant, artillery cannons, Thumper / Sniper; pp.182-183); no Battlefield Support (pp.149-156) or Assets. Princess /
  CASPAR follow MegaMek (single target for an ordinary 'Mech; indirect fire, spotting, artillery targeting). Every one of
  these Gladiator / Hydra can't yet use is a loud stub (INTEGRATION__stubs / stubs.rs, counted) and a Section 6 row.

- **Hydra is complete (Daniel, 2026-11-12):** "I think this concludes building Hydra." Fable's list is all built.
  "cheap runs against inferior opponents means you learn nothing. Leave them all on": Hydra plays with all five planner
  switches on (S5a play-out, S4 charges / DFA, S3 move order, Waiting, Oracle attention share); each stays a switch with an
  OFF value (top of `engine/core/src/hydra.rs`), and reference battles keep each OFF path played.
- **Standard turn cap 100 (Daniel, 2026-11-12):** "Set the standard game cap to 100 rounds" (it was 50), in the Rust engine
  (`scenario::STANDARD_MAX_TURNS`). The frozen Python and its recorded fixtures keep 50. A battle at the cap is still "a
  possible flaw" and prints a NOTE. Only stalled battles need replaying when the cap moves ("you only need to run the
  stalled out games").
- **Trial records always on (Daniel, 2026-11-12):** "we need to keep records of results per individual game seed";
  "the results of each run is recorded when its done. This lets you quickly find crashes, and easily restart a set".
  Every trial battle is kept (`trial_records/`), written as it ends; a crash is recorded and the set goes on. Per-unit
  fate (turn destroyed, by which attack and attacker) is TABLED: "We'll table that level of statistics for later."
- **Ruling out a fluke (Daniel, 2026-11-12):** "Cast a wider net ... Maybe 400 games each. Lets rule out fluke." A
  surprising result in one match-up gets 400 battles (200 a seating, fresh seeds) before it is called real.
- **Illegal moves are refused, not repaired (Daniel, 2026-11-12):** "Think its simpler to just say 'No, that's not a
  legal move.'" - a stop a unit may not end on (another unit's hex, Core p.49) is not offered.
- **The Python is effectively dead code (Daniel, 2026-11-11):** "Its effectively dead code now, I don't intend to use it
  for anything." It stays as the frozen answer key; rule fixes are still made in both engines while the exact-match
  tests use it. The Rust checks itself with its own reference battles (`tests/check_rust_reference.py`).

- **Battle statistics (Daniel, 2026-11-06):** the report is an HTML page (like the replays), one per batch.
  Teams get a limited set (win / loss, units standing and force remaining over time, survivors at the end, first
  kill timing, focus fire), the per-unit detail stays per unit. "Technically stats are useful even in a single
  game just to get a summary of events", so it is on for every battle by default (`config.STATS`), and it is
  switched off for the reference-battle checks and the speed benchmark. Dropped from the lists the other AIs
  gave: damage per ton and the other generic efficiency numbers ("an artifact of the other AI's generalizing");
  BV-based efficiency stays only in team / matchup views.

- **Map seams (Daniel, 2026-11-06):** "It should follow Megamek's
  conventions." Stitched boards abut (MegaMek BoardUtilities.combine); only an
  odd-width board gets one blank column after it. Replaces the 2026-07-20 rule
  (a blank row / column at every seam).

- **Multi-unit battles (Daniel, 2026-10-28):** "Multiple units that can be
  assigned to multiple teams. The ideal ranges would probably be a 4 unit
  lance and a 12 unit company vs like forces. But a 20 unit free for all or a
  3 way battle between different lances are also possibilities that need to be
  covered by the general solution. For the moment we're just getting to the
  point where we can unleash a group of bots to operate independently. (Or as
  a group if Princess already has that wired in waiting to go.)" - built as
  `config.FORCES`; Princess has no group mode wired in here (its mutual
  support, fire distribution and formations are the unbuilt Pick up here 00
  items), so the bots run independently. "If you encounter a question that
  can't be answered in the rules, consult how megamek does it, then me if its
  still a question" (Section 7).
- **IF/THEN's purpose (Daniel, 2026-10-28):** "this will not be a default
  search patern for an individual mech. In multi-unit games it is used to get
  a general idea of threat vector of farther away units while stronger
  searches deal with more immediate threats to avoid full N! computation
  explosions." It stays an option (`MOVEMENT_SEARCH = "if_then"`). Studies of
  it: "only run the more interesting test series. We're after general feel,
  not full stats" (`tests/pick_quality.py --pickers`, a few battles).
- **Multi-unit aware bot - Daniel's groundwork (2026-10-28):** two layers.
  (1) A PRE-MOVE phase, not the real movement: IF/THEN run for all units at
  once ("One side can move all of their units at once, Then the other starts
  a counter move"), up to ~12 rounds; a unit whose answer stops changing
  locks and costs nothing more. It "mimics a humans estimate of potential and
  threat zones"; no unlocking ("This is not their actual move phase").
  (2) The real movement adds "What is tactically important right now": units
  in that "right now" group get the strong search (Short Grid style) against
  the few enemies that matter; every other unit "can skip their entire short
  list value and just plug in either their final movement location or their
  IF/THEN location as the likely threat vector". Purpose: avoid the joint-
  position explosion (every unit's spot x every enemy's reply). Open design
  points for when it is built (Claude): what puts a unit in "right now"
  (range, line of sight, threat, ...); a target model for who shoots whom
  (focus fire), so a unit doesn't assume the whole enemy force fires at it.
- **Equipment wiring (Daniel, 2026-10-21):** "Wire in equipment that requires
  choice (Like capacitors) but defer the actual bot decision making for
  later." - each choice is options + a stub (Section 6 row). "Active probes
  and TAG could have a use in a 1 on 1 fight when smoke and homing ammo is
  included." "Thumper And Sniper Artillery use the same rules as Arrow IV.
  Thumper uses a 15/5 damage profile as a difference. Their homing ammo does
  10 (Sniper) and 5 (Thumper) on a hit. Plus 5 AE damage to all units in the
  target hex. Thats enough for basic wiring, we'll post the full rules
  later."
- **Clubs (Daniel, 2026-10-21):** "Clubs do not block weapons fire. Though
  Firing weapons in either arm does preclude the club attack that turn. May
  as well have mechs pick them up if they have nothing better to do." -
  `CLUB_PICKUP` on. PPC capacitor charging: "a bot logic question that
  requires its own session" (Pick up here 8).
- **Rules over house rules (Daniel, 2026-10-21):** "Follow the rules, not my
  calls." - quads' leg damage now follows pp.238-239 (F43);
  `POOL_CLUSTER_DAMAGE` defaults to False (rules as written). Kept on
  purpose: `FIGHT_TO_THE_DEATH` off - "it saves time when the situation is
  hopeless". (Section 7 standing prompt.)
- **PSR special cases (Daniel, 2026-10-21):** "Stand up, tripod, jumping, 4
  legged mechs should all have answers in the rules. Clear them please." -
  rules as written (RULES_REVIEW F42). This replaces his 2026-07-16 tripod
  -2 and 2026-07-17 pilot-unconscious +3 for tripods (+2, p.236; a QuadVee
  keeps +3 - not a Core unit).
- **Line of sight (Daniel, 2026-10-21):** "Go ahead and make sure the LOS
  rules match those in the rules and fix prone mechs." - the Core Rulebook's
  LOS (pp.56-58, 66) replaces his simplified 2026-07-19 rules (RULES_REVIEW
  D8 decided, F41).
- **Deployment and movement calls (Daniel, 2026-10-21):**
  - "A mech's level before it enters is undefined. So it can enter on top of
    those level 5 walls. But it could also get stuck up there which is bad.
    (I think defining stuck as no path to the other side of the map is
    possible for this unit.)"
  - "Add a deployment option. Default is 0 with a 'I can't enter/stuck
    terrain' override. Its value is the number of hexes in from the edge that
    a mech can start its movement. The override sets it at 3."
  - "Expanding the simplifications is the next task. Which might require a
    new subphase. There is a difference between planning where you want to
    go which the picker does. And actually getting there, which is needed
    when piloting skill rolls are required for entering terrain. A failure
    and subsequent results would cause that mech to recalculate its movement
    starting from its current state."
  - (Later, 2026-10-21) "Think buildings are deferred for another session
    later. Add them to the list." - Pick up here item 7.
  - Breach-risk pricing (G21): "Your plan is close to what I'm thinking.
    Save the notes but don't implement it yet" - tied to his idea for
    costing cluster weapons and risky equipment, another session (Section 6
    Memo).
  - Breached slots / ammo and halved physical damage in movement scoring:
    "wiring and logic jobs that don't need calls, just the effort to fix
    them."

- **Map calls (Daniel, 2026-10-21, after the survey of MegaMek's 192 16x17
  maps):**
  - Easy map fixes approved: MegaMek "option" lines, depth-0 water, stacked
    terrain costs, jungle, the 2-level climbing limit.
  - Water rules (partial cover, running PSR, heat sinks, underwater combat):
    "Also Yes as the next task."
  - Buildings: "set an option (Set to on) to treat buildings as passive
    terrain. Blocks LOS. Can't be entered. Can be jumped onto (But not
    climbed onto IIRC)" - built as `config.PASSIVE_BUILDINGS` (default True).
    The full Core building rules come next, "probably a discussion first".
  - The rest (bridges, ultra-heavy woods, MegaMek-only terrain): "We're
    after full functionality in the end. So you'll have to let me know what
    is still causing problems so I can go hunt down rules. I know ultra heavy
    is easy enough to add. Bridges are probably a pain."

- **Session 3 calls (Daniel, 2026-10-20):**
  - Build order: AMS, then "Artemis and Narc. Since they both affect Missiles
    and are affected by ECM in similar ways." A Narc pod's "damage value" (to
    an AMS, and so to the bot) is the expected increase in damage from its
    owner's missiles if it lands; none once one has landed.
  - "Work on including the functionality of choice, but use a stub for the
    actual decision": rate of fire, MASC use and which ammo (Apollo mode
    included) are research - the stubs stay until the research is done.
  - An attack on a hex takes no target modifiers (no TMM, not even immobile):
    "usually gunnery + range + LOS blockers". Arrow IV to-hit as built is
    correct.
  - MML LRM mode groups by 5, SRM by 2 (table C7 / C9 is a typo); ATM ER / HE
    use the launcher's shots per ton.
  - Heavy Gauss 25 / 20 / 10; VSP damage S / M / L 5/4/3, 9/7/5, 11/9/7; HAG a
    5-point cluster weapon, +2 Cluster roll at short, -2 at long.
  - "All cluster damage of a specific size is added up and then applied" -
    built as optional rule `POOL_CLUSTER_DAMAGE`, default True (False since
    2026-10-21: "Follow the rules, not my calls").
  - "Fixing non functional weapons just became top priority" (done); specialty
    ammo deferred.
  - Later ideas: a best-solution lookup table per weapon by range and starting
    TN; cluster weapons' value raised by their crit odds against the target's
    armor (`INTEGRATION__HISTORY.md`, "Pick up here" item 1).

- **Rules review calls (Daniel, 2026-10-20):** "We've entered the realm of
  optional rules" - each becomes a config switch. Floating Criticals: a
  true/false switch, default true (`FLOATING_CRITICALS`). Gyro destroyed and
  both legs destroyed: "Fight to the death" - True follows the rules as
  written; False (default) follows Daniel's rules and "declare[s] a fight
  done when one mech is rendered immobile" (`FIGHT_TO_THE_DEATH`; Claude's
  reading: immobile for good - destroyed gyro, both legs - not a shutdown or
  an unconscious pilot, which can recover). "Related to this concept is
  forced withdrawal and crippled. But that's both an option and adding a bot
  movement picker override" - later. Multiple PSRs and the seatbelt check:
  "Follow the rules as written." Fall side (1D6, 1 = rear): "Add that
  functionality."

- **Gunnery/piloting skill:** config-level input, not derived from `.mtf`.
- **HP scalar for scoring:** total remaining armor + structure. Adjustable later.
- **Weapon data model:** `equipment.json` is the single source once a
  mech's crit layout exists; no separate Pathfinder weapon dict.
  `Equipment` carries weapon/heat-sink stats extracted once at parse time
  (compute-once — see Section 7 performance rule), not re-queried per read.
- **Outer batch-loop / turn-flow controller:** new orchestrator files, not
  either existing driver. Old files stay as reference only, removed once
  new files are assembled.
- **Pile 1 reconciliation (2026-08-30):** `PATHFINDER__combat_turn.py` and
  `MECHSIM__sim_runner.py` are cannibalized into the integration then
  deleted from this project. Both remain intact in their own source projects.
- **Pile-4 extraction:** no dedicated bot module — logic lives in whichever
  file makes that decision; Section 6 is the tracking index.
- **RNG:** single `INTEGRATION__rng.BattleRNG` (NumPy `Generator`-backed,
  optional seed), owned by whatever drives a battle. Wired 2026-08-30;
  every dice roll in the battle loop now draws from it (except the tripod
  leg sub-roll, see Section 4). Same seed → byte-identical log (verified
  2026-10-18).
- **Heat-constrained weapon selection:** expected damage = P(hit) ×
  E[damage|hit]. `min_heat` = active goal, `max_heat` = hard ceiling.
  Two-phase selector. Built and tested; wired into Ranged Combat 2026-10-18.
- **Heat budget (2026-10-18):** "Max heat is dissipation + the set value" —
  weapon heat budget = max_heat + dissipation − current heat − movement
  heat, i.e. max_heat caps the end-of-turn heat level. Heat is saved state,
  carried turn to turn. Movement heat: Walk 1, Run 2, Jump
  max(3, Improved JJ ? ceil(hexes jumped/2) : hexes jumped).
- **Cooldown (2026-10-18):** when to hold fire and cool back to zero is bot
  logic — later. Currently a mech at max_heat stays there.
- **TMM source (2026-10-18):** actual hexes moved this turn
  (`combat.fc_to_tmm`, +1 if jumped). MECHSIM `compute_tmm()` not used.
- **Minimum range (2026-10-19):** +1 to-hit per hex inside minimum range,
  i.e. (min - range) + 1; a weapon with no listed minimum has minimum 0.
- **One-shot launchers (2026-10-19):** same range and damage stats as their
  primary launcher; they may only fire once (not enforced yet).
- **Engine-hit heat (2026-10-19, confirmed):** a hit taken this turn adds
  its heat in that turn's Heat Phase; after that the 5 (or 10) comes out of
  the weapon heat budget every turn.
- **Heat equipment defaults (2026-10-19):** player choices are "default on"
  for now - stealth systems always active, coolant pods used (Claude's
  reading of "on": when heat would stay above min_heat). Radical heat sinks,
  MASC and superchargers run a 1-turn-on / 1-turn-off cycle
  (`config.ESCALATING_CYCLE_ON_ODD_TURNS`). TSM is controlled by min_heat =
  9 (`config.TSM_MIN_HEAT`; Claude also raises max_heat to at least
  min_heat). Heat sinks are switched off in the End Phase from the mech's
  most possible heat (weapons + movement + damage) so min_heat can be
  reached.
- **min_heat (2026-10-19):** the floor on end-of-Heat-Phase heat (the mech
  "wants to sit at a minimum of" it), mirror of max_heat. Was: minimum
  weapon heat generated per turn.
- **Stub conventions (2026-10-18):** every placeholder is its own function in
  `INTEGRATION__stubs.py`, warns loudly every run, is counted into the
  results, keeps its knobs in config. (The movement stub is gone since
  2026-10-19.) Hit table default `mechsim_random`.
- **Movement objective default (Daniel, 2026-10-21):** "lifetime" with the
  history blend K = 3 is the default ("Switch this system to the new
  default"); "ratio" stays available. No destruction filter ("Works for
  pushes. Doesn't work elsewhere"); a desperate mech may take chances late.
- **Movement objective option (Daniel, 2026-10-20):** after the board-edge
  finding (Section 4), Daniel's design, built as an option to test against the
  ratio ("Go for it as an option. Then we test a few batches of battles and see
  if the results change dramatically"): score = damage now + (turns I survive)
  x (my future damage per turn); turns I survive = HP left after this turn /
  the enemy's future damage per turn; future damage per turn = .5 (odds of
  winning initiative) x perfect expected damage, "Gunnery+Best enemy TMM as the
  target number vs the optimum damage potential of the attacking mech". Claude's
  readings agreed before building: heat-limited (sustainable, at the present
  heat), the attacker assumed to walk (+1), kicks / punches at range 1, the same
  structure-weighted units as dealt / received. `config.MOVEMENT_OBJECTIVE`.
- **Movement selection (Daniel, 2026-10-19):** objective = damage dealt /
  (damage received + .001). Two-ply so both sides move intelligently. The old
  `combat_turn` closing fallback ported as-is ("working system first, improve
  later"). Armor-exposure weighting by the real hit direction (thin armor on
  a side makes shots on it count more, both ways). Partial cover is already in
  to-hit. Cooldown relies on max_heat. Expected damage from falling is added to
  the denominator, ONLY for Movement-Phase PSRs (not PSRs caused by damage);
  mines / lava / terrain PSRs are a future addition. Dropping `compute_score()`'s
  HP-awareness is fine for now. Internal-structure damage counts k = 2x
  armor damage, per weapon x hit-location table, no chaining
  (`MOVEMENT_STRUCTURE_WEIGHT`). A Void-Signature mech's low-movement spots
  get its TN bonus (it keeps every movement variant). Claude's choices inside
  that: the opponent's modeled reply uses the same rule (greedy, not
  searched); the PSR cost is P(fail) x ceil(mass/10) for Run (1+ hex) / Jump
  when a trigger exists; exposure factors clamp to [0.5, 3.0].
- **Movement attacks are anticipated (Daniel, 2026-10-20):** "First mover
  needs to anticipate being charged, or any other incorporated attacks."
  The two-ply modeled reply runs the same charge / DFA decision the real
  second mover does (gate, score, beat its best ordinary reply) against each
  first-mover spot; ranged fire and every physical attack (pushes included)
  were already in the reply's numbers.
- **Pushes (Daniel, 2026-10-20):** "It does no damage on its own, but can be
  used to push a mech off a cliff causing falling damage, or push a mech off
  the map, which should probably be evaluated as taking 100% damage. Its a
  case of the threat of it affects choices, and it will almost never be
  used." Implemented: value = P(hit) x (the target's remaining armor +
  structure off the board; the fall's worth 2+ levels down; else 0), a
  physical plan using both arms. The same displacement worth is added to
  charges and DFAs that hit.
- **Clubs (Claude's call, 2026-10-20):** picked up only on a turn the mech
  fires nothing anyway (it costs the whole Ranged phase); limb / girder before
  tree. Not planned for in movement (a mech doesn't walk into woods to fetch
  one).
- **Death from above (Claude's calls, 2026-10-20):** the jump must clear the
  target's LOS level (hex + 2 standing / 1 prone) within the jump MP; a
  DFA'er that fell in the Ranged phase lands without a second fall (the rule
  says resolve a failed DFA instead of the fall); on a miss the target steps
  to the open hex with the smallest drop.
- **Charges (Daniel, 2026-10-20):** "gate that decision tree to ask if a
  charge at this movement mode does more damage than normal attacks and
  physicals before thinking about it." Implemented: per movement mode, a charge
  is only scored if its expected worth beats the best ordinary (ranged +
  physical) dealt any spot in that mode offers; survivors are scored by the
  usual objective with the charger's return fire, the target's physical attacks
  and its own expected self-damage as received, and taken only if they beat
  the normal pick. Claude's calls: the attacker's self-damage lands on its
  front; the bot always aborts a TN 13+ charge; the charge PSRs (+2 both) and
  displacement aren't in the score. Note: the ratio objective punishes a
  charge's guaranteed self-damage, so a charge wins mostly when every ordinary
  spot takes return fire too (weak-gunned heavy chargers vs big targets).
- **Physical attacks weighted by hit table (Daniel, 2026-10-20):** punches and
  kicks "use different hit tables so would have different scoring modifiers".
  `physical.Worth`: the table's own armor exposure and structure bonus, in
  movement scoring and the Physical-phase choice; the Ranged-phase fire-or-punch
  choice stays raw like its gun side. Not moved into the weapon list: profiling
  showed no speed gain (Daniel's condition was "if it would speed up").
- **Firing arcs and torso twists (Daniel's p.60 diagram, 2026-10-19):** see
  `INTEGRATION__arcs.py`'s docstring - 120-degree forward and rear arcs,
  60-degree sides, boundary hexes to the non-rear arc; this supersedes the
  2026-07-20 one-hexside rear arc. Each side takes its best twist. Details
  and to-do: Section 4a.

---

## 6. PILE 4 — DECISION-MAKING INDEX (cross-cutting, not a module)

| Decision point | Lives in | Decides |
|---|---|---|
| BTTT: movement | `bttt.rs` `choose_movement` / `plan_move` / `walk_toward` / `value_at` / `wants_boost` | Raptor007's bot, re-implemented (P8, P16). Walk toward each enemy a step at a time (a turn the opposite way to the step before cancels it), value every position on the way, keep the best path, walk it exactly. BTTT's speeds: walk, run, MASC / supercharger, then a jump only when the path outcosts them and the hex distance is within the jump MP; MASC / supercharger asked for only when the path needs them. Never backward. |
| BTTT: whom to shoot, which weapons, which twist; TAG; spotting | `bttt.rs` `choose_target` / `choose_declaration` / `choose_weapons` / `choose_tag` / `choose_spot` | The enemy with the best value now; the best torso action (centre, left, right; arms flipped for a rear target with no twist); weapons dropped, lowest damage per heat first, until the shot's heat plus net heat is under 5 (never the last weapon); a Narc launcher worth 20 or 0. TAG: its own phase, TAG weapons only. A unit with nothing to shoot spots for the nearest enemy. Physical attacks: Gladiator's. |
| BTTT: which unit moves next | `bttt.rs` `move_pick` | BTTT picks at random; here a hash of the turn and the candidates (a dice draw could not be replayed from recorded answers). |
| Multi-unit: activation order within a side | `forces.move_index` / `forces.movement_order` | Princess's move index (MegaMek `calculateMoveIndex`: distance to the nearest enemy over the fastest move; far, slow units first) for every bot; a unit still off the board goes first. Ranged declaration: Gladiator's FIRING ORDER, `bots.fire_pick`, `config.GLADIATOR_FIRE_ORDER` (2026-10-29, Daniel: "Big guns first followed by smaller guns. Its the same rule used on a mech, just applied to the entire formation.") - "big_guns_first" (default): within each of its side's selections, the Gladiator with the most expected damage at any enemy now (`kill_curve.firepower`, the dry run of its weapon choice) declares first, so smaller guns see the big guns' fire in the damage map; ranked after TAG designation; only when a side has 2+ Gladiators. "roster": list order. Princess units and the physical phase: roster order. TIERED ORDER (`config.MOVE_ORDER = "tiered"`, `INTEGRATION__tiers`, Daniel 2026-11-07, default "index"): for a side's Gladiator units - tier 0 stand-still (Legate's estimate of the unit's own end spot is its hex), farthest from its enemy first; tier 1 safe (its movement footprint, every hex it could end on, is completely outside the union of the enemy's); tier 2 may be flanked (overlap); tier 3 trapped (all inside); slower first inside tiers 1-3; fixed at the start of the Movement Phase; also when entering the battlefield (entry hexes as the footprint; no "off the board first"). Tiers 2 and 3 plan their two-ply against the highest-threat enemy that could flank them (`legate.foe_for` pool = the enemies whose footprint reaches a hex next to one the unit could end on). Placeholders: the enemy footprint is the whole side's union; a "flank" is any reach to a neighbouring hex, not to the side / rear arc. |
| Multi-unit: Initiative and Unequal Numbers with 3+ sides | `forces.initiative_order`, `forces.activation_sequence` | The book (pp.39-41) covers two sides. Here: every side rolls 2D6, the LOWEST acts first, only tied sides re-roll; each side takes ceil(its eligible units / the smallest other side's) selections at a time, tallied at the start of each round - exactly the book's table for two sides, and MegaMek's `TurnOrdered.generateTurnOrder` (ceil(turns / min)). Shut-down / unconscious (and, moving, immobile) units are left out of the tally and go ahead of their side's first selection. |
| Multi-unit: whom a bot plans movement against (its "foe") | `bots.choose_foe` -> `forces.choose_foe`, `config.FOE_CHOICE` | "nearest": the nearest standing enemy on the board (ties by roster order), else one not yet on the board. Gladiator's movement scoring sees that ONE enemy (independent bots) unless Legate is on (next row). Princess takes it as the start of a `princess_group.Group`: every enemy on the board is weighed (below). |
| Legate: Gladiator against the whole enemy force | `INTEGRATION__legate` (`config.LEGATE`, `LEGATE_ITERATIONS`), `movement_selection._legate_extras` | Daniel's design, 2026-10-28. At the start of the Movement Phase, for each side with a Gladiator and 2+ enemies on the board: IF/THEN for all units at once - round 0 everyone holds still, each round the enemy units answer, then the asking side's own units; a unit scores each spot (the grid search) with the picker score ("lifetime") against the WHOLE opposing force at its estimated spots: damage taken = the SUM over opposing units, damage dealt = the MAX, future damage rates likewise (`MultiLifetime`). Two units wanting a hex: the higher score keeps it, the other takes its next best, which can displace a third (cascade, `resolve`), settled before the next round; a unit that picks a hex it already tried is locked at its best attempt (closed to the others too). 12 rounds at most (`LEGATE_ITERATIONS`); the enemy units' best attempts are the estimate. Each Gladiator then plans against the enemy that would score highest against it (each at its estimated spot, its real spot once moved) among those yet to move (all moved: the most threatening), runs its normal search against that foe, and every spot is also scored against the other enemies at their estimated / real spots (taken adds up, dealt is the best). Fire at the weapons phase is unchanged (it already looks at every enemy). Off, or a duel: byte-identical. FIRE SPLIT (`config.LEGATE_FIRE_SPLIT`, 2026-10-29): in the life-left estimate each enemy's future rate on me counts times `legate.fire_share` - "proportional": my slice of what that enemy could deal across my standing team (those it can matter to) - or "none" (all of it, the first version). THIS TURN (`config.LEGATE_SPLIT_THIS_TURN`, `legate.now_share`, 2026-10-30): the same share on each enemy's damage this turn, in the move score and the estimate; default with "proportional" since the 2026-10-30 A/B. HERDING (`config.LEGATE_HERDING`, `legate._Herd`, Daniel's shape 2026-10-29): a spot that an enemy (at its estimated spot) can reach costs `LEGATE_HERD_WEIGHT` damage a hex beyond the support of every teammate that can see one of those enemies (LOS from the teammate's estimated / real end spot); support = the end of its medium bracket, long if it stands still; no teammate sees one: `LEGATE_HERD_UNSEEN_GAP` hexes; added to the damage taken. COHESION (`config.LEGATE_COHESION`, `legate._Cohesion`, Daniel 2026-10-30: "Reward staying within a range braket of its allies, stronger at short, much weaker at long. And how many allies are in mutual support range"): for each teammate (its estimated / real end spot) a spot inside the teammate's short / medium / long bracket (best weapon for each, `legate.brackets`) earns `LEGATE_COHESION_REWARD` 2 / 1 / 0.25 damage points, and inside mutual support (within both units' `support_range`: medium, long when standing still at the spot) `LEGATE_COHESION_MUTUAL` 1 more; summed over the teammates, times `LEGATE_COHESION_SCALE`, taken off the damage taken; no LOS test. Options: `LEGATE_COHESION_MAX_ALLIES` (only the best N teammates count), `LEGATE_COHESION_THREATENED_ONLY` (a spot no enemy can reach counts as fully supported), `LEGATE_COHESION_PAIRING` "either" (Daniel's fire-support point: judged by whichever unit covers the other, support inside either support range) v "ally". Off by default (A/B 2026-10-30). TEAM VALUE (`config.LEGATE_TEAM_VALUE`, off by default until A/B'd; `legate._TeamFire`, Daniel 2026-10-29): with the mover at the spot being scored, each enemy (estimated spot) shoots the unit it hurts most (movement evaluator, per pair) among those not already doomed by the fire assigned before it (`LEGATE_TEAM_FIRE_MODEL` "greedy", enemies in order of their biggest damage); the score becomes dealt + the team's future damage TV, "sum" = sum over the team of (1 - kill-curve chance at the damage drawn) x (effective HP - damage drawn) / theirs x mine, "product" = Daniel's SUM(future damage) x SUM(future vulnerability) / team size; carried into the objective as a cost in the mover's HP (`Extras.team_cost`, added to the PSR cost); the mover's damage taken is what it draws under that distribution. |
| Multi-unit: whom a unit shoots / fights | `bots.choose_target` -> `forces.choose_target` (Gladiator) / `princess_group.choose_target` (Princess) / `kill_curve.choose_target` (Gladiator's fire director) | One target a turn. Gladiator with 2+ enemies on the board: `config.STUB_GLADIATOR_TARGET` (2026-10-29). "kill_curve" is Gladiator's own FIRE DIRECTOR (2026-10-29, Daniel: "splitting fire to wreck 2 units is better then hard killing 1 and grazing the other"): each enemy scores worth x [f(declared + mine) - f(declared)], f = its kill curve (`INTEGRATION__kill_curve`: chance of a mission kill from N more damage, 5-point groups, on the side this unit hits), declared = the team's damage map, worth = the enemy's damage a turn (`KILL_CURVE_WEIGHT`), plus a tiny kill-progress tie-break; its declaration is counted for the teammates after it. What counts as a mission kill: **STUB** `stubs.stub_mission_kill`, `config.STUB_MISSION_KILL` ("destroyed" default / "no_ranged_weapons"; spotting has no worth yet). The stub choices (**STUB** `stubs.stub_gladiator_target`, Daniel: "a good test to stub in until we teach gladiator how to focus fire and account for target saturation"): "princess_plan" (default) borrows Princess's choice below, scored through Princess's fire control (`bots.princess_eyes`), and Gladiator's own declaration goes into the team's damage map (`bots.records_declared_damage`); it still picks its own weapons. "nearest" is the old pick: an enemy in sight beats one not, then one a weapon can bear on (arcs and torso twist, `attack_resolution.weapons_can_bear`), then the nearest. Princess: the enemy whose firing plan has the highest utility (a dry run of the real weapon choice, `declare_attacks(dry=True)`), the damage friends already declared counted (next row). Physical attacks: the declared charge / DFA target, else an adjacent enemy. No secondary targets (p.64): a plan has one target, as in MegaMek's ordinary Princess. |
| Princess: fire distribution | `princess_fire.overkill_fraction`, `princess_fire.assign_damage`, `princess_group.choose_target` | `FireControl.calcDamageAllocationUtility`: an enemy the team's earlier declarations are expected to destroy (damage >= its total HP) scores 100 x -30 (the unit fires at another, or nothing); below half its HP nothing is charged; between, the fraction of its HP x -30. The damage map is per team, filled as each unit declares in order (`Princess.damageMap`), emptied at the start of every Ranged Attack Phase, and ignored in a movement guess. |
| Princess: movement in a battle | `princess_group.Group`, `princess_modern._rank` / `princess._rank` | rankPath over ALL enemies: my firing and physical damage the best of any one, damage taken summed; distance / aggression / facing against the closest enemy by adjusted distance (an enemy yet to move counts farther by its walking MP); facing the closest enemy if beside the spot, else the median of the 4 closest (Weiszfeld, `facing_enemies`); an enemy too far for either side to reach adds nothing (`can_matter`, speed only). Posture is the FORCE's (`force_posture`: once a round, the enemy's mean distance to the centre of the team, kept in `princess_memory`). |
| Princess: mutual support, crowding | `princess_group.Group.support_mod` / `crowding_mod`, `princess_memory` | Mutual support (v0.50.07 "herd mentality"): distance from the end spot to the force's HOT SPOT (heat map: each Princess move credits its end hex with BV - 100 x max(jump, walk) MP; fades each turn - halves where none of the force stands, -200 where one does; the nearest of the top-rated hexes) else the friends' average position; x `mutual_support` (index 0-10 -> 0.1..2.0, default 5 = 1.0). Crowding (`anti_crowding`, default 0 = off, MegaMek's default): 10 / (11 - slider) per unit within ceil(1.3 x slider) hexes (friends, the mover itself at its start included) or within 60% of its range (enemies). `config.PRINCESS_GROUP = False` turns both off. |
| Battle Value | `INTEGRATION__battle_value.battle_value` | BV 2.0 from MegaMek's `BVCalculator` / `MekBVCalculator` / `HeatTrackingBVCalculator`; item values from MegaMek's classes (`tools/build_equipment_bv.py` -> `mechsim/equipment_bv.json`). Exact on the Atlas AS7-D 1,897, Locust LCT-1V 432, Commando COM-2D 541 and Jenner JR7-D 875; as built (`current=False`) or as it stands (`current=True`), with or without the pilot skill. (Rust, 2026-11-20: matches MegaMek 0.51.01.7 on 99.98% of the library (1 of 4,204 differs: an illegal design); armored components and Blue Shield now modeled; not modeled: C3 / TAG bonuses, LAMs, RISC extras; `tests/check_bv_megamek.py`, `engine/reference/megamek_bv_known_gaps.tsv`.) |
| Multi-unit: home edges for 3+ teams | `orchestrator._edges_for_teams` | Two teams: p.37 (loser picks, winner gets the opposite). More: lowest deployment roll picks, then the opposite edge, then the two edges across (clockwise of the pick), round again past four teams (a free for all shares edges). Book silent. |
| Multi-unit: stepping out of a domino effect | `config.DOMINO_DODGE` (off) | A 'Mech that passes the domino PSR MAY step one hex forward / back (p.114). MegaMek's bots never do (`BotClient` answers "no action", TODO there), so neither does this one; True makes it step aside whenever a legal hex is free (forward first). |
| Movement selection | `INTEGRATION__movement_selection.choose` | Spot (hex + facing + mode) maximizing the objective - DEFAULT "lifetime" + history blend (row below), or "ratio": dealt×exposure / (received×exposure + movement-PSR cost + .001); first mover scores each spot by the second mover's modeled reply (two-ply, at its MASC / supercharger speed). Which spots are scored: `MOVEMENT_SEARCH` (a mech's own pick) and `MOVEMENT_ASSUMED_ENEMY_SEARCH` (the first mover's modeled reply), per side in `MECH_*_CONFIG` "search" / "assumes_enemy_search" - "grid" (DEFAULT since 2026-10-21, Daniel's guess and follow: a 1-in-7 hex net from the mover's own hex, `MOVEMENT_GRID_SPIN`, then uphill from the best `MOVEMENT_SEARCH_STARTS` net hexes; a second mover always also looks at the 6 hexes around the enemy - `_grid_search`) or "exhaustive" (every spot, "perfect"); for a first mover's own pick also "if_then" (Daniel's IF/THEN, 2026-10-28 - `_if_then_search`: hold still first ("If I hold still then..."), then best spot against that spot's modeled reply, back and forth while the two-ply score rises; keeps the last attempt that rose; also stops on a repeated spot; `MOVEMENT_IF_THEN_STEPS` = fixed steps instead; then `MOVEMENT_IF_THEN_NEIGHBOUR_CLIMB` climbs to better neighbouring hexes; a second mover scores every spot. Daniel: meant for multi-unit threat vectors of farther units, not a single 'Mech's default); for the modeled reply also "short_list" (DEFAULT since 2026-10-24, Daniel's simple short list: hexes next to the first mover, the replier's own, and at the ranges where either side's damage drops most - `short_list_distances`, `MOVEMENT_SHORT_LIST_DROPS` - each mode once at its best TMM, facing the first mover). Knobs: config MOVEMENT SETTINGS. |
| Movement objective option (+ history blend, `MOVEMENT_LIFETIME_HISTORY_K`) | `movement_selection._Ratio` / `_Lifetime` (`config.MOVEMENT_OBJECTIVE`) | "ratio" (default, above) or "lifetime": dealt + (effective HP left / enemy future damage) x own future damage (`INTEGRATION__future_damage`: 0.5 x best heat-limited expected damage at gunnery + walking +1 + the target's best TMM, kicks / punches at range 1). Each side scores its own spots with it, the modeled reply too |
| LOS exactly between two hexes (p.56) | `pathfinder/los._evaluate` (`worse_key`) | The target's controller picks the hex; the bot always takes the MORE obstructive one (blocking first, then woods). The pick is the same from either end (checked on all 12,060 such pairs of the 16x17 board), so p.56's "used for all attacks between those two 'Mechs ... for the rest of that turn" holds without storing it. Not modeled: a target choosing the clearer hex to shoot back better; p.56's random pick for a non-player target (a hex attack takes the more obstructive one too). Partial / off-board hexes are never picked (p.56: "LOS cannot be shifted so that it passes through a partial hex") |
| Movement-PSR cost | `movement_selection.psr_costs` | P(fail) × fall damage, only for Run / Jump with a Movement-Phase PSR trigger; damage-caused PSRs ignored (Daniel) |
| Armor-exposure weighting | `movement_selection.exposure_factors` | Per-side vulnerability from current armor + structure (front = 1.0, clamped) |
| No-LOS / out-of-range movement fallback | `movement_selection.closing_fallback` | Ported as-is from `combat_turn._closing_fallback` (cases A/B1/B2); nearest-to-enemy otherwise |
| Heat-constrained weapon selection | `INTEGRATION__weapon_selection.py` | Which weapons fire this turn, built and wired |
| Heat ammo explosion bin (controller's choice) | `INTEGRATION__stubs.stub_heat_explosion_bin` | **STUB.** Which of several equally destructive, equally full bins explodes (random). |
| AMS engagements | `INTEGRATION__ams.engage` | Which missile hits each AMS takes (the ones it cuts most first; a Narc pod counts half its worth - 1D6 4+ - and nothing once a pod is on), cheapest-heat AMS first; skips an engagement that would end the turn above max(max_heat, `config.AMS_HEAT_LIMIT` = 13). Expected damage (weapon choice, movement) scales each missile weapon toward its engaged value by min(1, engagements / missile weapons) |
| Ammunition kind / guidance / Apollo mode per shot | `fire_modes.Planner` -> **STUB** `stubs.stub_munition_choice` | LB-X slug / cluster, ATM standard / ER / HE (iATM also IMP / IIW), inferno / standard missiles, MML LRM / SRM, Artemis / Narc-equipped / standard missiles, Narc homing / explosive pods, Apollo standard / saturation, bombast 8 / 12 / 16. Research (Daniel 2026-10-20); default "greedy" |
| Rate of fire (Ultra / Rotary AC) | `fire_modes.Planner` -> **STUB** `stubs.stub_rate_of_fire` | Research; default "max" |
| Unjam a Rotary AC | `fire_modes.declare_unjams` -> **STUB** `stubs.stub_unjam` | Research; default: always try unless prone |
| Narc beacon worth | `electronics.pod_value`, priced by `fire_modes.Planner` | A homing pod is worth one turn of the owner's extra Narc-missile damage (Daniel) - 0 once a pod is on or the target has ECM; explosive pods their damage. Not in movement scoring |
| Worth of heat put on the enemy | `config.TARGET_HEAT_WORTH`, `fire_modes.Planner.value` | 0.5 damage per heat point - placeholder until Daniel sets it |
| Worth of a Taser hit's effect (TO:AUE p.158) | `config.TASER_EFFECT_WORTH`, `fire_modes.Planner.value` | 5 damage - placeholder until Daniel sets it (2026-10-27) |
| Worth of a TSEMP hit's effect / of IMP missile effects (Interstellar Operations) | `config.TSEMP_EFFECT_WORTH`, `config.IMP_EFFECT_WORTH`, `fire_modes.Planner._advanced_worth` | 5 damage a TSEMP hit; 2 a level of IMP effect - placeholders (2026-10-28). The firer's own TSEMP interference isn't priced |
| Worth of a nail / rivet gun hit | `advanced_weapons.nail_worth` | 3.5 x the chance the hit lands on a location with no front armor left (2026-10-28) |
| Closing in on a hazardous board | `movement_selection._safest` (closing fallback, nearest spot) | only the spots with the least hazard damage (2026-10-27) |
| Ammo bin to draw from | `INTEGRATION__ammo.spend` | The bin with the fewest shots left (empties bins sooner) |
| Prop arm when firing prone | `INTEGRATION__attack_resolution.prone_fire` | The arm whose weapons matter least |
| Physical attack type | `INTEGRATION__physical.choose_attack` | Twist (if still allowed) + attack type (punch / kick / physical weapon / club / push) with the most expected worth, weighted by hit table (`physical.Worth`) |
| Ranged fire vs the physical attack that follows | `attack_resolution.declare_attacks` (`_physical_planner`) | Next to the target: best (arc action, physical plan) by ranged expected damage without the attacking limbs' weapons + the plan's expected damage (raw on both sides) |
| Torso twist / arm flip / turret | `declare_attacks`, `physical.choose_attack`, `ranged_combat.MoveEvaluator` | Most expected damage; no change wins ties (Section 4a) |
| Charge / death from above | `movement_selection._movement_attack_pick`, `_modeled_reply`; `INTEGRATION__movement_attacks` | Gate per movement mode (beat the best ordinary attack), then the objective must beat the ordinary pick; both movers (two-ply) |
| Push value | `physical.push_option`, `movement_attacks.displacement_worth` | P(hit) x (target HP off the board / fall worth 2+ levels down / else 0) |
| Turning while down | `orchestrator._turn_while_down` | A prone mech that can't stand (fight to the death): fewest hexside turns that put the enemy in its forward arc, else a side arc; none if nothing improves (1 per turn with a destroyed gyro, p.98). The two-ply reply model doesn't anticipate it |
| Charge with spikes | `stubs.stub_charge_spikes` | STUB (`STUB_CHARGE_SPIKES`, default always): declare torso spikes for a charge (p.196) - +2 damage a cluster vs losing clusters |
| Raise a shield | `stubs.stub_raise_shield` | STUB (`STUB_RAISE_SHIELD`, default never): raise at the start of an attack phase (p.195) - more cover vs nothing behind it attacks |
| Activate a vibroblade | `stubs.stub_vibroblade` | STUB (`STUB_VIBROBLADE`, default on): fixed damage + heat vs tonnage damage (p.196) |
| Command console swap | `stubs.stub_console_swap` | STUB (`STUB_CONSOLE_SWAP`, default when the pilot is out or more hurt): End Phase seat swap (p.203) |
| Blue Shield on / off | `stubs.stub_blue_shield` | STUB (`STUB_BLUE_SHIELD`, default "on"): switched at the start and each End Phase (p.207); Memo: only against PPCs, and weigh the stealth it negates |
| PPC capacitor at the start | `stubs.stub_capacitor_start` | STUB (`STUB_CAPACITOR_START`, default "empty"): start the battle charged (p.188); Memo: the PPC-charging bot session |
| Charge a PPC capacitor | `stubs.stub_capacitor_charge` | STUB (`STUB_CAPACITOR_CHARGE`, default "never"; "when_idle" = whenever the PPC isn't fired): charge instead of firing (p.188); Memo: weigh 5 heat now and each turn held against +5 damage, and let weapon choice see the holding heat |
| Fire TAG | `stubs.stub_fire_tag` | STUB (`STUB_FIRE_TAG`, default "when_useful": the 'Mech has homing artillery rounds): designate the enemy before the Ranged Attack Phase (p.200); Memo: the twist / flip TAG may use first, semi-guided rounds |
| Split fire (secondary targets) | `stubs.stub_split_fire` (Rust, `split_fire.rs`) | STUB (`STUB_SPLIT_FIRE`, default "never"; "spare_weapons": every other enemy in sight, nearest first, with the weapons not yet used): Princess / CASPAR fire an ordinary 'Mech at one target as MegaMek does (its MultiTargetFireControl is only for Multi-Tasker / dedicated gunner / Multi-Trac); Gladiator / Hydra don't know how to split fire yet (Daniel, 2026-11-20) |
| Fire distant artillery (Gladiator) | `stubs.stub_distant_artillery` (Rust, `artillery.rs`) | STUB (`STUB_DISTANT_ARTILLERY`, default "never"; "at_target": offer an Arrow IV / Thumper / Sniper shot at a target 18+ hexes away, at its hex now, valued as if it stays there): the bots' own artillery targeting is built elsewhere (Princess / CASPAR: MegaMek's `ArtilleryTargetingControl`, borrowed by Hydra 2026-11-21; Gladiator: none yet, Daniel 2026-11-20) |
| Fire distant artillery (Princess / CASPAR / Hydra) | `princess_artillery::distant_aim` (Rust; called from `fire_modes` when a distant shot is offered) | MegaMek `ArtilleryTargetingControl` (2026-11-20, N2): candidate hexes = the target led toward our force for the 1-turn flight + every hex within 2; value = blast damage x 1/(run MP+1) x (+1 enemy, -2 friend), a teammate's aimed hex x0.2; hold unless the best is above 0 and 2+ enemies stand within 2 hexes of the target; the shot goes to the chosen hex (`artillery::announce`). Not ported: MegaMek's separate Targeting Phase over every enemy, fire missions, counter-battery, ADA; ties keep the first (MegaMek: random of the top 5) |
| Spot for indirect fire (Gladiator) | `stubs.stub_spot` (Rust, `spotting.rs`) | STUB (`STUB_SPOT`, default "never" - Daniel, 2026-11-20: "who told those units to spot? The logic for it is supposed to be being built elsewhere" - so no unit spots until its bot decides; a TAG hit still spots, p.70; "when_useful": spot the enemy it sees that the most friends can't see but could hit indirectly, nearest first; it keeps firing, +1 to its own attacks) - EVERY bot for now (session 30, Core p.70 / p.62). Princess / CASPAR: MegaMek's `FireControl.getSpotAction` (spot instead of a shot under 1 point; task in progress). Hydra: its own team plan (row below). Gladiator: no rule of its own yet (Daniel, 2026-11-20) |
| Spot for indirect fire (Princess / CASPAR) | `BotSet::choose_spot` -> `spotting::princess_spot` (Rust; bridge method `choose_spot`) | MegaMek `FireControl.getSpotAction` + Princess's fire turn (2026-11-20, N2): firing for useful damage (>= 1.0 expected, her own dry-priced plan) she spots only with a working command console (spots and fires; p.203: no Spotter Attacking modifier); otherwise she spots the closest enemy she can see (ties: one at random from the battle's dice) and holds her trivial fire; with no plan, only if she is not unjamming. Not ported: Haywire iNarc (no rule yet), the TSM-switching shot |
| Spot for indirect fire (Hydra) | `BotSet::choose_spot` -> `hydra::choose_spot` / `plan_spots` (Rust; bridge method `choose_spot`) | Hydra's own (2026-11-21, Daniel: "Update Hydra to incorporate the new rules"): one plan a team a phase, as its fire plan; a spot's worth = the spotter's best priced shot with the +1 (or 0 if it holds fire) less its shot now, plus each Hydra friend without line of sight that now does better on the spotted enemy by indirect fire (engine dry declarations, prices from the Forecast); best spot first, repeat while one gains over 1% of the spotter's shot. Not planned: movement toward spotting / indirect positions (the `indirect_unplanned` stub still counts it) |
| Indirect fire in movement (Hydra) | `hydra::indirect_exchange` (Rust) | Hydra's own (2026-11-21, second pass): a hex with no line of sight to an enemy deals the mover's indirect weapons when a friend sees that enemy and takes the enemy's when one of its friends sees the hex; a hex that sees an enemy no friend sees gains the indirect damage it opens for hidden friends. `move_select::IndirectProfile` with the move's own movement modifiers. Friends taken where they stand |
| C3 in the ledger (Hydra) | `hydra::c3_gain`, `Entry.net`, `forecast_net` (Rust) | Hydra's own (2026-11-21): a networked unit's guns carry its network bonus, measured on its own planned shots (prior 4%); the Forecast scales a Slave's bonus by its Master's life left, so a Master is priced for the network it carries |
| AMS on / off (Princess / CASPAR) | `bot_heat_equipment::set_ams_modes` (End Phase, inside `BotSet::manage_heat_equipment`; off = "ams:<item>" in `systems_off`, `ams::systems` skips it) | MegaMek `Princess.setAMSModes` (2026-11-20, N3): a laser AMS off at 14+ heat, else on; an ammo AMS with its loaded bin empty (MegaMek reads the weapon's original shots, 0) may go off on 2d6 >= 12 - bravery, -4 undamaged / -2 light / +1 moderate / +12 heavy / +8 crippled, only when that is under 10. Core p.206 leaves each engagement to the defender; Gladiator / Hydra engage always |
| Ammo conservation (Princess / CASPAR) | `princess_fire::ammo_conservation`, applied in `FireControl::choose` when not guessing | MegaMek `Princess.calcAmmoConservation` (2026-11-20, N3): a weapon fires only if its hit chance beats a threshold: 0.01 without ammo; one-shot (35 - 2 x hyper aggression)/100; else max(0.01, 0.6/(8a+4) + 4/(4n^2(a+2) + 4/(a+1))) with n = shots left per launcher sharing them |
| Gladiator / Hydra plan for indirect fire | `warn_stub("indirect_unplanned")` in `attack_resolution::prepare_declaration` | REMINDER STUB (counted, changes nothing): they fire indirectly when the shot is there (any enemy without line of sight with a friendly spotter), but neither their movement nor their target choice plans for indirect fire or for spotting (Daniel, 2026-11-20: "stub markers for features Gladiator and Hydra don't know how to do or use yet") |
| TAG aim | `stubs.stub_tag_aim` | STUB (`STUB_TAG_AIM`, default "mech"; "hex" / "easier"): designate the enemy or the ground it stands on (Daniel 2026-10-21: ground is easier, homing then does 5 AE to the 'Mech - "a bot logic question") |
| Club pick-up | `INTEGRATION__clubs.maybe_pick_up` | ON (`config.CLUB_PICKUP`, Daniel 2026-10-21): picks one up on a turn it fires nothing; smarter use waits for the Memo below |
| DFA miss: where the target steps | `INTEGRATION__dfa.resolve` | The open hex with the smallest drop |
| Home edge | `config.HOME_EDGE_CHOICE` | Which edge the deployment-roll loser picks (default random) |
| Escalating Failure use (radical heat sinks, MASC, supercharger) | `equipment_systems.use_escalating` -> **STUB** `stubs.stub_escalating_use` | Research (Daniel 2026-10-20); default "cycle" = Daniel's 1-turn-on / 1-turn-off |
| Coolant pod trigger | `INTEGRATION__heat._extra_cooling` | One pod when heat would stay above min_heat, not on a radical turn |
| Heat-sink switching | `INTEGRATION__heat.choose_heat_sink_deactivation` | End Phase: how many sinks stay on so min_heat can be reached |
| Aimed shot location | `config.AIMED_SHOT_LOCATION` | Where shots at immobile targets aim (default Center Torso) |
| Candidate reduction | `movement_selection.reduced_options` | Max FC (min MP) per (hex, facing, mode, fc>0); Void-Signature exempt |
| Best-reply selection | `movement_selection._modeled_reply` | Wired (two-ply) |
| `compute_score()` | `PATHFINDER__combat.py` | Not wired (reference; built on flat HP/weapon dicts) |
| LOS border-line side | `pathfinder/los.py` | The target picks the side worse for the attacker, whole line (p.56; F41) |
| Closing-turn detection | `movement_selection.closing_fallback` | Wired (ported) |

| Which bot decides for a unit | `INTEGRATION__bots.bot_for` (`config.BOT`, `MECH_*_CONFIG["bot"]`) | "gladiator" (DEFAULT - every row above) or "princess" (the clone below). Routed through `bots`: the Movement Phase pick (`choose_movement`), the weapon choice (`fire_control` around `attack_resolution.declare_attacks`' arc loop) and the physical attack (`choose_physical`). Every other row (ammunition kind, rate of fire, MASC, AMS, heat sinks, clubs, aimed shots...) is shared |
| Princess: movement | `INTEGRATION__princess_modern.choose` ("modern", DEFAULT) / `INTEGRATION__princess.choose` ("0.50.07") - `config.PRINCESS_VERSION` | BasicPathRanker.rankPath (below) |
| Princess: posture | `INTEGRATION__princess_modern.posture` | ATTACK, or DEFEND while the enemy closes 0.5+ hexes a round (3-round window); once a round, kept on `mech.princess_memory` |
| Princess: weapons and twist | `INTEGRATION__princess_fire.FireControl` via `weapon_selection.fire_control` | FireControl's plan utility and heat plans (below); the twist / flip with the best utility |
| Princess: physical attack | `INTEGRATION__princess_fire.choose_physical` | PhysicalCalculator.getBestPhysicalAttack (below); no new twist |

### Princess clone (Daniel, 2026-10-27) - as built

**Two versions, `config.PRINCESS_VERSION`** (Daniel, 2026-10-27: "Clone the
entire modern suit for Princess"): **"modern"** (DEFAULT) = MegaMek main at
commit `fd2edfb` (2026-10-26), cloned with `git clone --depth 1 --filter=
blob:none --sparse https://github.com/MegaMek/megamek.git` (git works through
the proxy; `megamek/src/megamek/client/bot` is 55k lines, mostly aerospace,
infantry, artillery, formations, convoys - not used by a 'Mech duel). A 'Mech
still gets `BasicPathRanker` (Princess.getPathRanker), the same validation,
FireControl and PhysicalCalculator; what changed is in
`INTEGRATION__princess_modern` (ranker: posture, close-range incentive,
squaring up, position hold + water sustain boost, movement / cover discounts,
physical threat weights, water hazard) and `INTEGRATION__princess_fire`
(tolerance with movement heat and the TSM ceiling, the TSM heat incentive,
crits / kills by damage on a hit). Module docstrings have the formulas.
**"0.50.07"** = the classic ranker below, kept (it reproduces the earlier
recorded runs exactly). Not ported from modern, beyond the v0.50.07 list
below: standoff for artillery / TAG 'Mechs, sprinting, unit orders, mutual
support / crowding / formations (no friends in a duel), forced withdrawal,
the enemy / friendly memory (FightMemory, EnemyTracker - multi-unit).
[Session 13: mutual support, crowding, the friendly heat map and the damage map
ARE ported now - `INTEGRATION__princess_group`; formations are CASPAR's.]
[Session 30 (Daniel, 2026-11-19: "If both are supposed to use it in megamek, it should be ported for both"): DEPLOYMENT
in a placed zone is MegaMek's bot deployment for Princess and CASPAR alike, `engine/core/src/princess_deploy.rs`
(BotClient.getStartingCoordsArray's hex fitness - height for the unit's range, the shots it would take and give,
woods, deep water, building damage, a way to the far edge; then Princess.rankDeploymentCoords' hazard scan of the
front ~20 hexes and rankKernelAroundCoords' room to move; Princess.getDeploymentFacing). Decision point: where a
Princess-family unit stands and faces at deployment. Gladiator and Hydra keep the shared zone placement.]

Reference: MegaMek **v0.50.07** `megamek/src/megamek/client/bot/princess/`
(+ `client/bot/PhysicalCalculator.java`, `princess/geometry/`). Fetch with
curl from `raw.githubusercontent.com/MegaMek/megamek/v0.50.07/...` (github.com
itself is blocked, raw is not). Chosen over `main` / v0.51: the classic ranker
(2,074-line `BasicPathRanker`), before the postures, doctrine and standoff
layers. Behavior: `config.PRINCESS_BEHAVIOR`, sliders 0-10, default 5 =
MegaMek's "DEFAULT" (fall shame 500, bravery 1.5, hyper-aggression 2.5,
self-preservation 15). The RULES stay the project's (to-hit, LOS, arcs,
cluster hits, ammunition kinds, AMS, water) - Princess's own parts are the
CHOICES. The module docstrings have the formulas; in short:
- **Movement** (`INTEGRATION__princess`): utility = -P(fall) x fall shame +
  [P(success) x (my fire + my physical) x bravery - damage taken] -
  hexes to the enemy x hyper-aggression - 50 x hexsides off the ideal facing
  beyond 1 (the ideal turns toward the better-armored side). Enemy already
  moved: both sides' guessed firing-plan utility from the real positions
  (Princess's FireControl in guess mode inside a `MoveEvaluator`, so the
  project's to-hit and twists) + kicks that hit more often than not. Enemy
  still to move: summed weapon damage at the range of the closest hex of its
  reachable area (MegaMek's `ConvexBoardArea` / `HexLine`, ported) x 0.25,
  + a flank kick; mine only if its whole area is inside my firing wedge.
  Spots out of range (or farther, if not in range now) and spots under the
  fall tolerance (0.75) are dropped first. One ply - no look-ahead.
- **Fire control** (`INTEGRATION__princess_fire.FireControl`): plan utility =
  (expected damage + 10 x expected criticals + 50 x kill chance) x
  log10(2 x target's range-1 damage + 10) - 30 x damage / target HP (when
  0.5+) - 5 x heat over (sinks - heat - stealth heat + 5). Heat plans built
  level by level; best utility, nothing if no plan beats 0. Princess ignores
  `max_heat` / `min_heat` (they are Gladiator's).
- **Physical** (`choose_physical`): punch (each arm / both), kick, club /
  physical weapon, push, each P(hit) x damage x punch-through bonus; kicks
  + the target's fall - its own from a miss; a push = the target's fall (its
  armor off the board). Best above 0.
- **Not ported** (each a candidate follow-up): charges and DFA (v0.50.07
  Princess never declares them); forced withdrawal / self-preservation (no
  crippled rules yet, Pick up here 5); herding, crowding, favor-higher-TMM
  (0 in a duel at the default sliders); hazards on the path's middle hexes
  (end hex only: water, rubble, mud); MASC odds in P(success); RAC unjamming
  and spin-up; ammo conservation; the "move to contact" re-rank; Princess's
  centre-of-board aim before the enemy enters (it heads for the enemy's home
  edge, as Gladiator does); damage already assigned by friends (a duel).
- **Known difference from MegaMek**: ties keep the first spot in the
  project's order (MegaMek's TreeSet keeps the first path it ranked).

### Princess clone: audit against MegaMek's `BotClient.java` and `Princess.java` (T16 step 4, 2026-11-20)

Source: MegaMek main at `0cc7d65` (2026-11-18), `megamek/src/megamek/client/bot/BotClient.java` (1,944 lines) and `princess/Princess.java`
(6,109 lines). Method: every method of both files listed, each read where it decides something, then matched to the Rust clone. Status:
**P** = ported (where), **T16** = ported in T16 (2026-11-20), **N** = not ported, with the reason. Rows marked "**DANIEL**" are rules the engine
lacks: listed for a scope call, not built. Row order follows the files.

| MegaMek (class.method) | What it does | Status |
|---|---|---|
| BotClient.getStartingCoordsArray, getFirstValidCoords, calculateEdgeAccessFitness, potentialBuildingDamage, getDeployDamage, isBlockedByKnownUnit | Deployment hex fitness | **P** `princess_deploy.rs` (session 30); stacking and train fit checks N (no trains, one board) |
| Princess.calculateDeployment, getEntityToDeploy, rankDeploymentCoords, rankKernelAroundCoords, getDeploymentFacing, getEnemyDeploymentCenter, prioritizeDeploymentCoords | Zone / hazard / room-to-move deployment | **P** `princess_deploy.rs`; CASPAR's zone placement `caspar.rs` |
| Princess.calculateMoveTurn, getMovePathsAndSetNecessaryTargets, getPathRanker (BasicPathRanker) | Choose the movement path | **P** `princess_modern::choose_as` (v0.50.07 ranker `princess.rs`); the "move to contact" re-rank and `forceMoveToContact` N |
| Princess.calculateMoveIndex | Move order: distance / speed, prone x1.1, fleeing x2, commander x0.5, stealth x1/3, type multipliers | **P** `forces::move_index` (distance / speed, prone); **T16** stealth x1/3 (stealth armor or Void Signature on, Princess family only); fleeing, commander N (no withdrawal, no commander flag); tank / infantry / civilian N (only 'Mechs) |
| Princess.getEntityToMove, getEntityToFire, initFiringEntities | Which unit acts next | **P** (engine activation order, `forces::Activation`) |
| Princess.embellishPath -> unjamRAC | Unjam a jammed RAC when the path walks and expected damage < 5 | **T16** `fire_modes::princess_declare_unjam` + `walk_only_for_unjam` |
| embellishPath -> evadeIfNotFiring, turnOnSearchLight, unloadTransportedInfantry, launchFighters, abandonShip / shouldAbandon, FLEE step | Aero evade, searchlight, transport, abandon, flee | **N** no engine rule: evade and searchlight (**DANIEL** if wanted), transports, fighters, abandon ship; flee = forced withdrawal below |
| Princess.calculateFiringTurn: getBestFiringPlan, loadAmmo, sortPlan, damageMap, firing-mode changes | The firing plan | **P** `princess_fire.rs`, `bot_targets.rs` |
| Princess.calculateFiringTurn: aimed shot (checkForEnhancedTargeting, getAimedShotLocation, calculateAimedShotLocation, setAttackAsAimedOrCalled, calcEnhancedTargetingMaxTN, isBigGun) | Aim at an immobile 'Mech's weakest location | **T16** `bot_aimed_shots.rs` (immobile targets; no aim at partial cover) |
| same: aimed shot at a MOBILE target with a targeting computer | TC aim, +3 | **N** no engine rule (**DANIEL**) |
| same: called shots (getCalledShotDirection, calculateCalledShotDirection, `ADVANCED_COMBAT_TAC_OPS_CALLED_SHOTS`) | Called shots | **N** no engine rule (**DANIEL**) |
| calculateFiringTurn: skip firing (hidden, forced withdrawal, nothing worth firing) | Hold fire | skip when nothing worth firing **P**; hidden and withdrawal **N** |
| calculateFiringTurn: split fire / multi-target plans, searchlight before firing | | **N** the engine fires at one target per unit (**DANIEL**: split fire) |
| Princess.calcAmmoConservation | Per-weapon target-number ceiling from ammo left, behavior and battle length | **N**: the clone fires without ammo scarcity (listed since 2026-10-27). Buildable from the engine's ammo counts (candidate follow-up) |
| Princess.setAMSModes (called from endOfTurnProcessing), flagManualAMSUse | AMS on / off / manual: laser AMS off at 14+ heat, ammo AMS off by a dice test when low on ammo | **N**: the engine's AMS (`ams.rs`) is always on; no AMS mode. Candidate follow-up (a per-unit switch like `systems_off`) |
| BotClient CFR_AMS_ASSIGN / CFR_APDS_ASSIGN | Which incoming attack an AMS takes (highest expected damage) | **N** as a bot call: the engine's AMS engagement is automatic (`ams.rs`) |
| BotClient CFR_HIDDEN_PBS: calculatePointBlankShot | A hidden unit's point-blank shot | **N** no hidden units |
| BotClient CFR_TAG_TARGET: pickTagTarget | Which TAG-designated hex an artillery piece takes | **N**: the engine's TAG (`tag.rs`) has one designation and no artillery bot choice (artillery / TAG standoff stays on backlog B) |
| BotClient.endOfTurnProcessing -> BotHeatEquipmentManager | Heat equipment on / off | **T16** `bot_heat_equipment.rs` (stealth armor, Chameleon, Null, Void, radical heat sink; Nova CEWS N: no engine rule) |
| Princess.endOfTurnProcessing: checkForDishonoredEnemies, checkForBrokenEnemies, refreshCrippledUnits, ForcedWithdrawalTracker, sendDishonoredData, updateReturnFirePermission, checkMorale, wantsToFallBack, mustFleeBoard, canRecoverMobility, isImmobilized, recurringHeat, isStandingInFire, canJumpClear | Forced withdrawal, honor, flee the board | **N** no crippled / withdrawal rules (Pick up here 5; backlog B). The largest remaining gap |
| endOfTurnProcessing: updateEnemyHeatMaps, updateFriendlyHeatMap, getMemory().forget | Enemy / friendly heat maps, memory | **P** `princess_memory.rs` (`end_of_turn`) |
| Princess.getShootAndScootPath, isEnemyWithinStandoff, getHoldPositionPath, getDisplacePath, getMoveTowardHexPath | Artillery shoot-and-scoot, hold, displace | **N** artillery / hold orders (backlog B); displace-related memory in `princess_memory.rs` only |
| Princess.getUnitOrdersFollower, OrdersRadio, followsUnitOrders, chooseDeploymentAnchor | Player unit orders, formations | **N** none in a simulation; formations are CASPAR's doctrine (`caspar.rs`) |
| Princess.decideToRerollInitiative, shouldRerollInitiative, countWins, expectedScoreOnReroll (BotClient version too) | Tactical Genius initiative reroll | **N** no Tactical Genius in the engine (**DANIEL**) |
| BotClient.deployMinefields, performMinefieldDeployment | Lay minefields | **N** no minefields |
| Princess.performVictorySetupTurn / ground objects, control points | Scenario objectives | **N** none |
| Princess aero: AeroGroundPathFinder, aerospace focus / ground order, isAtmosphericAerospace, launchFighters | Aerospace | **N** no aerospace |
| Princess swarm / coverage: SwarmContext, EnemyTracker, CoverageValidator, SwarmCenterManager, updateSwarmContext | Swarm movement | **N** multi-unit infantry / convoy logic |
| BotClient.getStrandedEntities, connectOwnTrains, deployTrain, calculatePrePhaseTurn (ghost targets), calculateTargetingOffBoardTurn | Transports, trains, ghost targets, off-board | **N** no engine rule |
| Princess.getBehaviorSettings, setBehaviorSettings, fallBack / fleeBoard / holdPosition accessors | The behaviour sliders | **P** `config.PRINCESS_BEHAVIOR` (fall shame, bravery, hyper-aggression, self-preservation; herd and favor TMM are 0 in a duel) |
| BotClient / Princess chat, messages, game log, GUI, packet handling, revealEntities, die, correctName | Client plumbing | n/a |

Open from this audit: (1) AMS modes and ammo conservation are small and buildable (nothing in the engine blocks them); (2) forced
withdrawal needs the crippled rules (backlog B); (3) **DANIEL**: evade, searchlight, Tactical Genius reroll, split fire, TC aim at a mobile
target, called shots, each a rule the engine lacks.

### Memo: the bot must weigh how an action changes its FUTURE capabilities (Daniel, 2026-10-20)

Every decision so far is greedy for the current turn. Several need the bot to
ask what an action does to what it can do on later turns:
- **Clubs.** Picking up a tree costs the Ranged phase and (Daniel, "IIRC")
  the arm and front-torso weapons while it's held; "the question is if the
  utility of having a club is greater than the weapons you're armed with. The
  answer is almost always no - I've never seen anyone use a tree as a club."
  Pick-up is ON since 2026-10-21 (only on turns with nothing better to do) until this exists.
- **MASC / superchargers.** Each use raises the failure target number and a
  failure wrecks the legs / engine; using them is a trade between this turn's
  MP and next turns' risk. Today: a stub (`STUB_ESCALATING_USE`), default
  Daniel's 1-on / 1-off cycle.
- **Rotary autocannons** (and Ultras): more shots now vs jams that take the
  weapon away later. The rules are built (2026-10-20); the rate is a stub
  (`STUB_RATE_OF_FIRE`), as are the ammunition kind and unjamming.
- Likely the same shape: radical heat sinks, coolant pods, ammo spending
  ("they'll need their own logic suite on if it's worth using up limited
  ammo"), heat build-up vs a shutdown later, and possibly the hanging-back
  movement problem (`INTEGRATION__HISTORY.md`, "Pick up here" item 2).
- **Breach risk in water (2026-10-21, G21 - notes only, Daniel: "Save the
  notes but don't implement it yet. Its related to an Idea I have for how to
  cost cluster weapons and the use of risky equipment. That is also for
  another session").** Today a spot in water is scored for its benefits
  (submerged heat sinks, partial cover, the water line) and its falls
  (halved), but not for hull breaches (p.127). Claude's plan, which Daniel
  called "close to what I'm thinking": for each underwater location that
  would take damage at a spot, add P(breach) = 1/6 (2-4 on 2D6) x that
  location's breach cost; price a breach as losing everything in the
  location (as the bot already values a destroyed location - a breached leg
  counts as destroyed, a torso's engine / gyro slots); a location with no
  armor left breaches for certain the moment it goes under. Wait for
  Daniel's cluster-weapon / risky-equipment costing idea - the same shape
  (expected value of a chance of a big loss) should serve all three.
Not designed yet - Daniel: "when we get to figuring out how the bot should
think." A natural shape is a value for the mech's state at the end of the
turn (weapons usable, heat, jam / failure risk, a club in hand) added to the
turn's score, so a decision sees what it gives up.

---

## 7. STANDING PROMPTS

- (Daniel, 2026-11-24, on the answer key: "The answer key is there to prevent unintended changes. Its not there to hold us back.") **Every
  deliberate change that alters a saved battle gets a Change Record line naming the battles and the reason.** A change meant to alter results:
  run `python tests/check_rust_reference.py --update`, then write the line (which of the reference list's battles changed, and why: a rule, a
  bot, a scenario). So a reference failure is always either explained by a line in the Change Record or a real bug. The reference list is
  `engine/reference/battles.txt`, chosen so that every event type (INTEGRATION__EVENTS.md) happens in at least 3 battles (the check fails if
  one drops to zero); change the list with `tools/choose_reference_set.py` and name every dropped battle in the Change Record.

- (Daniel, 2026-11-04) **Art changes run only the art checks.** "I'd also stop with the 50 checks. We're not messing with the
  core code, we're messing with visual assets that would plug into the program, but are otherwise separate. Run only checks
  that are related to that." For Combat Lab visuals (INTEGRATION__tokens / token_mesh / shell / shell_items / shell_facet,
  tools/token_*, data/token_*): tests/test_token_shell.py, test_token_joined.py, test_token_volume.py. Engine changes still run
  tests/run_checks.py.

- (Daniel, 2026-10-28) **Label every session's work for review.** "Label the
  work you did today with a note to have a higher level model review it when
  there are spare cycles, make that a standard order going forward." At the
  end of each session, add what was built to Section 0's REVIEW QUEUE, and mark
  its Change Record entries "REVIEW PENDING (higher-level model)". A reviewer
  clears the line when done.
- (Daniel, 2026-10-28) **A question the rules can't answer: MegaMek first, then
  Daniel.** "If you encounter a question that can't be answered in the rules,
  consult how megamek does it, then me if its still a question." (MegaMek's
  source: `add_repo` / clone `MegaMek/megamek` - Section 0's setup.) Used so
  far: the Unequal Numbers split for more than two sides (`TurnOrdered`:
  each side takes ceil(its turns / the smallest side's)), and the domino-effect
  dodge (MegaMek's bots never step aside - `BotClient`).
- (Daniel, 2026-10-21) **"Follow the rules, not my calls."** Where the Core
  Rulebook answers a question and an earlier call of Daniel's differs, the
  rulebook wins - change the code (or the switch's default) and say so. The
  exception is a switch he keeps for SPEED, not as a rules opinion:
  `FIGHT_TO_THE_DEATH` stays off ("it saves time when the situation is
  hopeless"), with the rules-as-written version one switch away.
- (Daniel, 2026-10-19: "nuke those standing instructions - Claude Code did
  good work with little to go on." The old "don't run code until told
  'compile'" and "one test pass" gates are retired: build, test and run freely;
  ask only when a real rules/scope call is Daniel's.)
- Never hardcode a BT numeric rule from memory — check the rules library
  (below) and cite the page; if the library doesn't settle it, ask Daniel.
- The rules library is the private repo `logajam/battletech-rules-index`
  (Core Rulebook base layer in `base/core-rules/*.md`), cloned outside this
  repo; check rules against it and cite the page in the code. Its text never
  goes into this repo (Daniel, 2026-11-13).
- Keep source-project file prefixes; never let one overwrite the other.
- Name which pile new code belongs to; if it doesn't fit, say so.
- New pile-4 decision points get a Section 6 row.
- Section 4/5 items aren't Claude's to resolve by inference — stop and ask.
- Daniel owns BT rules/scope; Claude owns implementation (structure,
  naming, data shape, algorithm choice) — don't reflect ordinary
  implementation calls back as questions.
- Monte Carlo batches multiply per-call cost — default to compute-once/
  cache over recompute-on-every-read; name which shape a choice takes.
- Daniel reads code, doesn't write it — clean, explicit, commented over
  dense/clever. Don't "fix" a Known Issue without checking it's actually
  a bug first. Sign work in the Change Record (`INTEGRATION__CHANGE_RECORD.md`).
- Placeholders go in `INTEGRATION__stubs.py` as loud, counted stubs with
  config knobs — never as silent defaults.
- (Daniel, 2026-10-20) **Claude runs the GitHub logistics**: develop on the
  session branch, commit with clear messages, push, open a PR to `main` and
  merge it once every test passes - Daniel doesn't use GitHub. Tell him in
  plain words what changed; don't make him handle branches or PRs.
- (Daniel, 2026-10-20) A decision with a cheap test that rules most cases
  out goes FIRST in the decision tree ("gate that decision tree ... before
  thinking about it") - e.g. charges / DFAs only get scored if they beat the
  best ordinary attack in that movement mode.
- (Daniel, 2026-10-20) Don't pause at natural checkpoints waiting for a
  "continue" - keep working through the agreed list; stop only for his calls.
- (Daniel, 2026-10-20) "We've entered the realm of optional rules. Which
  means more things to set up when configuring a run." Optional rules and
  Daniel-vs-Core differences become switches in `INTEGRATION__config.py`'s
  OPTIONAL RULES section (his default first, the rules as written available).
- (Daniel, 2026-10-20: "probably need to establish a briefer way to get a
  clean baseline") The baseline is one command, `python tests/run_checks.py`;
  a new test file or reference battle joins it automatically - keep new
  checks quick.
- (Daniel, 2026-10-21) Test battles stop at 50 turns: "No real fight should
  last that long. If it does it deserves to be noted as a possible flaw." A
  reference battle that hits the cap prints a NOTE; batch summaries flag
  battles that hit config.MAX_TURNS.
- (Daniel, 2026-10-21) A/B batch size: "We really need to do smaller test
  batches. like 20 runs is probably enough to show a major change ... Can do
  longer tests if something looks very off, or if we're establishing a longer
  baseline during down time." Default `tests/ab_batches.py 20 ...`; battle n of
  a batch always gets the same seed, so 20 battles repeat the first 20 of an
  older batch (compare against its saved rows in `run_stats/ab/`). Judge
  totals (wins, damage, HP, turns), not "same winner": one different move
  re-rolls the rest of a battle.
- (Daniel, 2026-10-21) Another instance may be working in parallel (maps):
  merge `origin/main` before merging, regenerate reference logs rather than
  hand-merging them.
- Measure speed on the fixed benchmark (`tests/benchmark_turns.py`) before and
  after; a change only for speed must leave every result identical.
- Reference logs: regenerate (`--update`) only for changes meant to alter
  results, and say so in the Change Record.
- (Daniel, 2026-10-20) A bot decision that is still research (rate of fire,
  MASC, ammo kind...) is built as OPTIONS (the rules) plus a loud stub that
  picks - don't invent a "real" policy for it without him.
- (Daniel, 2026-10-20) Known issues he names go in Section 4's "Known issues
  to fix later" list, not fixed on the spot unless he says so.
- New weapons / equipment: check the item's equipment.json row against the
  Core tables (pp.248-254) - slots, damage, range, heat, shots per ton - and
  its ammo-bin names against `ammo.parse_bin`; the data had many gaps.
  Multi-slot items whose row says 1 slot get read as one weapon per slot
  (HVACs, mortars, TSEMPs, Improved ACs / missiles all did) - check the
  parsed weapon count against the unit's Weapons list.
- (Daniel, 2026-10-28) "Build what could be used. Custom units are and will
  be a thing" - build every option of a rule a unit could carry (all ammo
  kinds, effects for every unit column a 'Mech can be), not only what
  `data/meks.zip` carries today.
- (Daniel, 2026-10-28) Bot studies: "only run the more interesting test
  series. We're after general feel, not full stats" - name only the pickers
  / settings that matter and use few battles; a full battery only when he
  asks for one.
- (Daniel, 2026-10-28) Stats a rulebook paste or table doesn't give (slots,
  shots per ton, a weapon's range / heat): "megamek's values to use" -
  borrow from MegaMek's source (main branch) and cite it in the
  equipment.json note / the code. Rules text Daniel pastes counts as the
  library (cite the book and page he gives).

---

## 8. CHANGE RECORD

Moved to `INTEGRATION__CHANGE_RECORD.md` (2026-11-10), word for word. New entries go at the top of that
file. "Change Record" anywhere in the code or the documents means that file.
