# Mech-vs-Mech Integration — Project Map

Single source of truth for the project's state, the owner's decisions and the standing instructions.
Section 0 = where we are and the open work (read first). Sections 1-3 = scope, turn structure, the four
piles. Section 4 points to the backlog (`INTEGRATION__BACKLOG.md`); 4a = arcs. Section 5 = the owner's decisions
(implementation may not override). Section 6 = every bot decision point, the Princess clone, the Memo.
Section 7 = standing instructions. The Change Record is `INTEGRATION__CHANGE_RECORD.md`; the session
history is `INTEGRATION__HISTORY.md`; task write-ups are `INTEGRATION__TASK_SPECS.md`; the Rust translation plan
is `INTEGRATION__RUST_PORT.md`; what a battle's state is: `INTEGRATION__STATE.md`.

**Naming:** `mechsim/` and `pathfinder/` hold the two source projects' modules; `INTEGRATION__*` = this
project's files. Never let one source project's file overwrite the other's same-named file.

---


## WHAT BATTLEROM IS (the owner, 2026-12-08) — read before Section 0, and push back on work that cuts against it

Written from the owner's answers on 2026-12-08, his words in quotes. It outranks Claude's own sense of priorities; the owner's later calls
outrank it (update this section when he changes it).

**What it is for.** BattleROM analyses battles. The core is the simulator: battles played many times over under the rules, to collect
data that is ACCURATE. "Right now we're making sure we can get the data and that the data is accurate. Once we have that data,
crunching it is easy." The statistics are the final result, shaped by what the owner finds interesting.

**The game is a byproduct, with two jobs.** It is detail work, so it takes most of the attention now, but it is not the point. (1) It is a
feedback route: a person playing shows whether the engine behaves correctly (a game is too small a sample for statistics). (2) Because
battles can be recorded, recreated and changed, it becomes a tool for a player to learn. It is a sandbox: a player uses whichever tools
they like, "or they can just play a game on their bathroom breaks".

**Bots** are a research project and a tool at once. They drive the Monte Carlo data collection ("A simulation is only as good as the bot
who runs it"), give a person something to test themselves against, and building them is the owner's own exploration of the game. He hopes
others will build their own bots to match against ours. Bots showing their reasoning (heat maps) is in scope, on the back burner.

**Data stays local.** The tools and outputs are for anyone to use, and a result ("Team A vs Team B, here are the results") should
be a file that can be saved and shared. Nothing is ever sent back to the owner or anywhere else: "Data and results are local unless the
file is shared." Accuracy is judged by the book first, then MegaMek's source, then the owner (confirmed 2026-12-08).

**Who it is for.** It will be released publicly: a gift to the community. There is no browser-based way to play networked BattleTech;
BattleROM fills that gap. The name BattleROM is the one rights risk the owner sees, and he accepts it.

**MegaMek.** Not an enemy; the focus differs enough for both to coexist. BattleROM aims to do more, above all in its UI; MegaMek is the
more stable platform. Goals: READ, WRITE and PRODUCE the files the MegaMek system uses (a game saved here can be played on there), and in
the long term connect to a MegaMek-hosted game. Our code is not expected to become part of MegaMek, though they may use its ideas. The owner
would like the project's work to be recognised. Files: we read MegaMek units and map sheets, and saved forces from MekBay (players build
their lists there and load them into BattleROM, so we need no unit-list format of our own; a .mul should follow easily). Reading a
MegaMek saved game is on the list; so are our own saved games, loadable in an online game too. Both are less critical than most things.
Other people's bots: later, likely "I made a bot. It's in this repo. Come look at it."

**Public release** when connecting, setting up and playing a game works smoothly; the analysis tools keep improving after it. The full
finish line: the main page and its tabs reach an acceptable UI; the game runs accurately; the viewer's UI is easy to use with complete
controls; online play is solid; saving and manipulating games works as intended. Record, Observe, Meddle today: replays work, recording
is coming along ("we just keep finding more things to record"), stepping in and meddling needs work, after basic game play is finished.

**Scope now.** 'Mech-on-'Mech. "Nailing it down" has two halves: the rules (the better half so far) and the CONTROLS. The present work
is the second: "I know I can do a thing. I want to do the thing. The controls are missing or behaving incorrectly" (for example TAG,
artillery and targeting hexes; gaps found that way, like not being able to target a hex, get fixed). Later: Total Warfare's rules and
the other unit types.

**When they compete: accuracy first.** Speed is good enough now (faster later is welcome). The UI is still REQUIRED: a program run from
a command line would never be used, by anyone, the owner included. "UI is all about making sure the player has the information they need
now, and the ability to quickly, and intuitively program what actions they want to take. While also accurately making sure all
available options are open to them and that they have agency."

## 0. WHERE WE ARE (2026-11-24, end of session 35; backlog lines re-checked against the code 2026-12-01) — read this first

**The owner plays the BROWSER version (the website), 2026-11-24: "I'm exclusively using the browser based version for now."** A fix reaches him only when the
website is published (`tools/publish_public.py --push`, then `tools/publish_web_lab.py --push`); test play fixes on the browser build (`check_web_play.py`).

**Pick up here (2026-12-03):** the open work is `INTEGRATION__BACKLOG.md` (one file since 2026-12-03); start with its Bugs and P21. The guard is the reference list `engine/reference/battles.txt`. Earlier pick-up notes: Change Record 2026-12-01 and INTEGRATION__HISTORY.md.

This section is the current state and the open work, nothing else. The story of how it got here is in
`INTEGRATION__HISTORY.md` (the old Section 0, word for word, with the owner's quotes and every number) and
`INTEGRATION__CHANGE_RECORD.md` (every change, newest first). Keep this section short: when something is done,
move its line to the Change Record instead of adding a paragraph here.

**What it is.** `.mtf` units in, turn-by-turn battles on a real hex board under the Core Rulebook, a batch summary
and statistics page out. Any number of units on any number of teams (`config.FORCES`), each driven by one of two
bots: Gladiator (this project's) or Princess (a MegaMek clone); a third, Hydra, and a fourth, CASPAR (MegaMek's Mutual Support bot, Princess-based), exist in the Rust engine only. The owner owns rules and scope; Claude owns the code
and the GitHub logistics (Section 7).

### Session setup and the checks

- **The engine is Rust (`engine/`):** `cd engine && cargo build --release -p btsim`; batches with
  `engine/target/release/btsim SCENARIO_DIR --battles N`, or `btsim --setup SETTINGS.json [--write-scenario DIR]` to build
  one from settings (the Hydra mirror set: `tools/hydra_scenarios.py`). The Python engine was REMOVED 2026-11-20 (the owner:
  "dead code the python"; backlog N11; it is in git history, Change Record "PYTHON ENGINE REMOVED"). Its answers are the
  frozen answer key `engine/answer_key.tar.xz`, unpacked into the git-ignored `engine/fixtures/` by
  `tools/unpack_answer_key.py` (run_checks does it); since 2026-11-24 it is only INPUT (units, boards, settings) for `cl1_setup`, `stage6_attach` and
  `cl2_history`, no longer the standard the engine must match (`stage6_battles.rs` was removed). Settings: `engine/defaults/config.json`, their words in
  `engine/defaults/config_notes.json`.
- **The website checks need the WASM target (the owner, 2026-12-01: "WASM exists. you just need to activate it"):** in any session that will run `check_web_ui.py` / `check_web_lab.py` / `check_web_play.py` / `check_web_tabletop.py` (`run_checks.py` at the Lab-page or engine level, or `--full`), first run `rustup target add wasm32-unknown-unknown` (a few seconds, through the proxy). Without it `check_web_ui.py` is silently SKIPPED with a NOTE, which looks like a pass.
- `pip install -r requirements.txt` (the tools and the art code). The rules library is the private repo `logajam/battletech-rules-index`, cloned
  OUTSIDE this repo (Core Rulebook in `base/core-rules/*.md`, a `[p.N]` marker comes before page N's text;
  `summary/core-rules/*.yaml` is the fast read); never copy its text here (CLAUDE.md). Unzip `data/meks.zip` / `data/maps.zip` outside the repo when needed.
- MegaMek's source, when a rule or the Princess clone needs it: `git clone --depth 1 --filter=blob:none --sparse
  https://github.com/MegaMek/megamek.git` works through the proxy (Section 6, "Princess clone").
- **After any change:** `python tests/run_checks.py` picks the checks from what changed since origin/main (levels:
  docs / art / Lab pages / engine; `--list` says why); `--full` before every merge of engine, tool or check code, run once by GitHub on the public pull request, not locally as well (the owner, 2026-12-22) (a web-files-only change runs the targeted level; every publish runs `--full`: the owner, 2026-12-18). The engine level: the Rust reference set
  (`check_rust_reference.py`: the 68 battles (62 chosen for event coverage, 6 for BTTT's bot) of the reference LIST `engine/reference/battles.txt` (chosen 2026-11-24 for event coverage; every event type in at least 3, the check fails at zero) from the pool in `engine/reference/scenarios.zip`, logs in `engine/reference/logs/`, events in `engine/reference/events/`;
  `--update` for a Rust change meant to alter results; `--parity` also runs every battle in full under the bridge's
  parity check, a thorough but slower run), the bridge's `check_bridge_parity.py --quick`, the engine's cargo tests (some read the
  frozen answer key's units, boards and settings as inputs; none compares battles with it any more), `check_bv_megamek.py`, `check_lab_server.py --battles 4`, and the website (`check_web_ui.py`, then
  `check_web_lab.py --battles 4`). The checks' build is made once up front (one `build` line; D8), the heavy Rust checks then run one at a time and the website group after them; `--full` takes ~18 minutes after an engine change (D8 trimmed it from 22). The turn cap is 100
  (`scenario::STANDARD_MAX_TURNS`, the owner 2026-11-12); 2 battles reach it: the Asymptote mirror (the
  stall, backlog A1) and a first-version Hydra battle.
  A speed-only change must keep every reference log. A change MEANT to alter results: `--update` on the reference check,
  and say so in the Change Record. Art-only work runs only the three token tests (Section 7).
- Rust bot trials: `tools/hydra_trial.py` (Hydra v the house bot, both seats; `--no-baseline`) and `tools/round_robin.py`
  (every bot v every bot). Every battle is recorded in `trial_records/` as it ends (`btsim --stream`; a crash is recorded
  with its seed and the set goes on; the same command again plays only what is missing); `tools/replay_undecided.py`
  plays only a trial's capped battles on. The owner: 40 battles a seating for a decision, 400 a match-up to rule out a fluke.
- Show the owner battles as replays: `btsim ... --history N`, publish the page from `replays/` with the Artifact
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
| Hydra | Third bot, Rust only: one planner a team, damage priced by a forecast of the battle's end. COMPLETE (the owner, 2026-11-12: "this concludes building Hydra"). All five planner switches on: ahead of Gladiator and Princess in team battles, level in the duels (400-battle check) | `engine/core/src/hydra.rs`, `INTEGRATION__HYDRA.md` |
| Speed (old) | REMOVED 2026-11-20 with the Python engine (`fastcore/` sped up the Python) | git history |
| Combat Lab art | Skeleton-and-shell faceted models, block library, workbench | `_tokens`, `_shell*`, `tools/token_*`, `INTEGRATION__COMBAT_LAB*.md` |

**Defaults that matter for the bots:** Legate on; fire split "proportional", this turn too; triage on (since
2026-11-08); Gladiator's target = Princess's choice borrowed (`STUB_GLADIATOR_TARGET = "princess_plan"`; the fire
director "kill_curve" is level with it, not better); big guns fire first; move order = Princess's index (Hydra picks its own, S3). OFF
because they did not win more: Peril in the move score, stacked coverage, herding, cohesion, team value, exchange.

**Yardstick** (Princess Red v Gladiator Blue, 12 v 12, 32 x 17 field, 100 battles, 100-turn cap): with triage
Gladiator 51 / Princess 47 / 2 draws, 'Mechs left 2.32 / 2.39; without, 42 / 56 / 2 (`INTEGRATION__BOTS.md`).
A 20-battle set swings several wins either way - compare against the 100-battle row.

### Open work (the backlog) and the REVIEW QUEUE

MOVED 2026-12-03 to `INTEGRATION__BACKLOG.md` (the owner: "Merge then purge"): every open bug, wish, idea, rules check and
the REVIEW QUEUE are there and nowhere else. Finished items were purged (Change Record "THE BACKLOG IN ONE FILE").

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

## 2. TURN STRUCTURE (the owner, 2026-07-25 — build target)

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
| Initiative | `orchestrator.roll_initiative()` | **REAL**, owner-confirmed 2026-08-31. |
| Movement | `orchestrator._phase_movement()` | **REAL:** damage- and heat-aware MP (TSM, MASC/supercharger), immobile (shut down / unconscious) skip, full Walk/Run/Jump envelope with expected dealt/received per spot (`INTEGRATION__ranged_combat.evaluate_going_second`), unconscious-skip, stand-up (`resolve_stand_up`) then move on with the remaining MP (p.51), movement PSR for Run 1+ hex / Jump (`check_movement_psr`; none for Walk, p.111), consciousness checks. The pick: `INTEGRATION__movement_selection.choose`. |
| Ranged Combat | `INTEGRATION__attack_resolution.py` | **REAL:** LOS, rear arc (only rear-mounted weapons fire into it), TN = gunnery + AMM + TMM(actual hexes moved; -4 if immobile) + LOS + range + heat + weapon / targeting computer / arm-crit / sensor / prone modifiers, shut-down mechs don't fire, heat- and ammo-constrained weapon selection, real to-hit rolls, attack direction from geometry, cluster table with Core groupings (Streak, MRM), hit location, damage, crits, explosions, floating TAC, head hits, aimed shots, ammo use, Attack Phase PSR, consciousness. Both sides declare before damage lands (simultaneous). **STUBS:** `unknown_damage_type`, `unconfirmed_weapon_data`, `ammo_data`. |
| Physical Combat | `INTEGRATION__physical.run_physical_phase()` | **REAL (Core pp.76-83):** all seven attack types - punches, kicks, physical weapons, clubs (`INTEGRATION__clubs`), pushes, charges and death from above (`INTEGRATION__charge` / `INTEGRATION__dfa`, declared in Movement via `INTEGRATION__movement_attacks`); bot picks the most expected damage, weighted by hit table. |
| Heat | `orchestrator._phase_heat()` → `INTEGRATION__heat.resolve_heat_phase()` | **REAL (2026-10-19, Core Rulebook pp.102-107):** heat carries over; += movement heat (Walk 1 / Run 2 / Jump, Improved JJ, XXL, super-cooled myomer) + weapon heat + engine-hit heat (5/10) + stealth heat − dissipation (+3 Partial Wing, radical heat sinks, coolant pods); then shutdown roll or restart, ammo and inferno explosion rolls (re-rolled after inferno heat), life-support pilot hits, and next turn's MP / to-hit / TSM effects. End Phase: heat sinks switched off to hold min_heat. **STUB:** `heat_explosion_bin` (bin tie-break needs shot counts). |
| End | `orchestrator._phase_end()` | **REAL:** wake-up rolls, crippled tracking, destruction check. |

Resolved 2026-10-18 (the owner): TMM uses **actual hexes moved**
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

MOVED 2026-12-03 to `INTEGRATION__BACKLOG.md` (bugs, rules readings the owner may overrule, stubs, map terrain waiting on
rules). The resolved notes that stood here are in the Change Record and in git history (main at `df62a86`).

## 4a. TORSO TWISTING (and firing arcs)

*Everything about torso twists and arc changes in one place. Code:
`INTEGRATION__arcs.py` (its docstring is the rule summary with page cites);
rules text: `rules/Battletech_Rule_Reference_Index.zip`, combat-part1 entries
CR-CMB1-FIRING-ARCS, ARCS-TORSO-TWIST, TORSO-TWIST, REVERSING ARMS; appendices-a-c
(tripods, quads). Tests: `tests/test_arcs.py` (10 checks) plus the arc checks in
`tests/test_movement_selection.py`.*

**Firing arcs (p.60, the owner's diagram):**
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

**Not modeled / not reachable** (re-checked 2026-12-12, gripe list audit: TAG designation with its own twist / flip,
split fire with the primary target in the forward arc (p.64), pushes (p.83, `physical::push_option`, by the 'Mech's
facing) and shoulder / quad turrets (`arcs::mech_turrets`) are all built now):
- Hidden-unit point-blank shots (p.230) need hidden units, which the sim does not have (backlog Section 6, P33 (d)).

**Claude's calls (not settled by the rules - the owner may overrule):**
- A rear-mounted weapon in a flipped arm still fires only to the rear.
- The Physical phase never chooses to flip (it only takes punches away).
- Turrets: the locked direction is the last one declared before the crit.

**Gotchas:**
- The rear arc is now 120 deg. The owner's 2026-07-20 one-hexside (60 deg) rule
  is superseded by the p.60 diagram (identical at range 1); PATHFINDER's
  `combat.in_rear_arc` (not wired) still has the old rule. Listed for the owner
  under Section 4 "Core Rulebook vs existing MECHSIM rules".
- Attack DIRECTION (front/left/right/rear hit tables, p.73) is a different
  thing from firing arcs and is unaffected by twists.
- History: Change Record, 2026-10-19 entries "Firing arcs and torso twists"
  and "Arc actions".

---

## 5. DECISIONS LOG (the owner's calls — implementation may not override)

- **P10 reversed (the owner, 2026-11-25):** the map view is a 3D tabletop, not a flat squashed one: hills rise, buildings and trees stand, units stand on
  raised hex bases with MegaMek's top-down sprite ("Bases need to remain hexs. It helps with the concept of Front."; "the tall base seems a
  reasonable fill in until we figure out better art"; bigger 'Mechs get bigger bases). MegaMek's sprites may be used: "sprites are licensed as allowed
  to be used for non commercial purposes, which is us". Details: Section 0, P10.

- **The owner's list (2026-11-20):** Short-Short stays off ("Short-Short was worse than Short [Grid] and thus it has not been
  used since"; first mover 91.0% of range v Short Grid 96.1%, Change Record): the open call is closed. Princess v0.50.07 to
  be removed ("I don't think we're ever going to use 50.07 princess again"). Princess needs AMS on / off and ammo
  conservation. NARC RULE: "if a team has Narc or iNarc with homing beacon ammo on its side, all standard LRM and SRM ammo
  in their force is replaced with Narc homing ammo. Ammo choice can be changed later." Unit windows: "That edit unit stats
  button is going to have to go a layer deeper under a configure unit button." C3: "setting up the network will have to be
  part of that configuration window. Note that connecting to a network increases a units BV." Underwater movement and
  firing: build it. Evade is TacOps (TO:AR p.16); searchlights wait for a night option; Tactical Genius "someday maybe".
  The list is backlog N (Section 0).

- **Split fire, indirect fire, on-board artillery (the owner, 2026-11-20):** "Lets start with functionality that princess
  probably needs. Split fire, indirect fire, and artillery." Then: "split fire yes. Completeness and the wiring in place
  for when our bots expand their minds." "We are not incorporating Support or asset rules unless we get really bored and
  want to be completionists. Artillery has to be on board with what the units can use." "Be sure to have stub markers for
  features Gladiator and Hydra don't know how to do or use yet so we remember to come back and fix them." So: the engine
  gets split fire (Core p.64), indirect fire with spotting (p.70, p.62) and artillery the units carry (Arrow IV close and
  distant, artillery cannons, Thumper / Sniper; pp.182-183); no Battlefield Support (pp.149-156) or Assets. Princess /
  CASPAR follow MegaMek (single target for an ordinary 'Mech; indirect fire, spotting, artillery targeting). Every one of
  these Gladiator / Hydra can't yet use is a loud stub (INTEGRATION__stubs / stubs.rs, counted) and a Section 6 row.

- **Hydra is complete (the owner, 2026-11-12):** "I think this concludes building Hydra." Fable's list is all built.
  "cheap runs against inferior opponents means you learn nothing. Leave them all on": Hydra plays with all five planner
  switches on (S5a play-out, S4 charges / DFA, S3 move order, Waiting, Oracle attention share); each stays a switch with an
  OFF value (top of `engine/core/src/hydra.rs`), and reference battles keep each OFF path played.
- **Standard turn cap 100 (the owner, 2026-11-12):** "Set the standard game cap to 100 rounds" (it was 50), in the Rust engine
  (`scenario::STANDARD_MAX_TURNS`). The frozen Python and its recorded fixtures keep 50. A battle at the cap is still "a
  possible flaw" and prints a NOTE. Only stalled battles need replaying when the cap moves ("you only need to run the
  stalled out games").
- **Trial records always on (the owner, 2026-11-12):** "we need to keep records of results per individual game seed";
  "the results of each run is recorded when its done. This lets you quickly find crashes, and easily restart a set".
  Every trial battle is kept (`trial_records/`), written as it ends; a crash is recorded and the set goes on. Per-unit
  fate (turn destroyed, by which attack and attacker) is TABLED: "We'll table that level of statistics for later."
- **Ruling out a fluke (the owner, 2026-11-12):** "Cast a wider net ... Maybe 400 games each. Lets rule out fluke." A
  surprising result in one match-up gets 400 battles (200 a seating, fresh seeds) before it is called real.
- **Illegal moves are refused, not repaired (the owner, 2026-11-12):** "Think its simpler to just say 'No, that's not a
  legal move.'" - a stop a unit may not end on (another unit's hex, Core p.49) is not offered.
- **The Python is effectively dead code (the owner, 2026-11-11):** "Its effectively dead code now, I don't intend to use it
  for anything." It stays as the frozen answer key; rule fixes are still made in both engines while the exact-match
  tests use it. The Rust checks itself with its own reference battles (`tests/check_rust_reference.py`).

- **Battle statistics (the owner, 2026-11-06):** the report is an HTML page (like the replays), one per batch.
  Teams get a limited set (win / loss, units standing and force remaining over time, survivors at the end, first
  kill timing, focus fire), the per-unit detail stays per unit. "Technically stats are useful even in a single
  game just to get a summary of events", so it is on for every battle by default (`config.STATS`), and it is
  switched off for the reference-battle checks and the speed benchmark. Dropped from the lists the other AIs
  gave: damage per ton and the other generic efficiency numbers ("an artifact of the other AI's generalizing");
  BV-based efficiency stays only in team / matchup views.

- **Map seams (the owner, 2026-11-06):** "It should follow Megamek's
  conventions." Stitched boards abut (MegaMek BoardUtilities.combine); only an
  odd-width board gets one blank column after it. Replaces the 2026-07-20 rule
  (a blank row / column at every seam).

- **Multi-unit battles (the owner, 2026-10-28):** "Multiple units that can be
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
- **IF/THEN's purpose (the owner, 2026-10-28):** "this will not be a default
  search patern for an individual mech. In multi-unit games it is used to get
  a general idea of threat vector of farther away units while stronger
  searches deal with more immediate threats to avoid full N! computation
  explosions." Legate's pre-move estimate does this for every unit; the single-unit
  option (`MOVEMENT_SEARCH = "if_then"`, never translated to Rust) was retired 2026-12-03
  (`INTEGRATION__RETIRED_SWITCHES.md`). Studies of
  it: "only run the more interesting test series. We're after general feel,
  not full stats" (`tests/pick_quality.py --pickers`, a few battles).
- **Multi-unit aware bot - the owner's groundwork (2026-10-28):** two layers.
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
- **Equipment wiring (the owner, 2026-10-21):** "Wire in equipment that requires
  choice (Like capacitors) but defer the actual bot decision making for
  later." - each choice is options + a stub (Section 6 row). "Active probes
  and TAG could have a use in a 1 on 1 fight when smoke and homing ammo is
  included." "Thumper And Sniper Artillery use the same rules as Arrow IV.
  Thumper uses a 15/5 damage profile as a difference. Their homing ammo does
  10 (Sniper) and 5 (Thumper) on a hit. Plus 5 AE damage to all units in the
  target hex. Thats enough for basic wiring, we'll post the full rules
  later."
- **Clubs (the owner, 2026-10-21):** "Clubs do not block weapons fire. Though
  Firing weapons in either arm does preclude the club attack that turn. May
  as well have mechs pick them up if they have nothing better to do." -
  `CLUB_PICKUP` on (the switch retired 2026-12-03: always on, the owner "just rules"). PPC capacitor charging: "a bot logic question that
  requires its own session" (Pick up here 8).
- **Rules over house rules (the owner, 2026-10-21):** "Follow the rules, not my
  calls." - quads' leg damage now follows pp.238-239 (F43);
  `POOL_CLUSTER_DAMAGE` defaults to False (rules as written; removed 2026-12-03, the owner). Kept on
  purpose: `FIGHT_TO_THE_DEATH` off - "it saves time when the situation is
  hopeless". (Section 7 standing prompt.)
- **PSR special cases (the owner, 2026-10-21):** "Stand up, tripod, jumping, 4
  legged mechs should all have answers in the rules. Clear them please." -
  rules as written (RULES_REVIEW F42). This replaces his 2026-07-16 tripod
  -2 and 2026-07-17 pilot-unconscious +3 for tripods (+2, p.236; a QuadVee
  keeps +3 - not a Core unit).
- **Line of sight (the owner, 2026-10-21):** "Go ahead and make sure the LOS
  rules match those in the rules and fix prone mechs." - the Core Rulebook's
  LOS (pp.56-58, 66) replaces his simplified 2026-07-19 rules (RULES_REVIEW
  D8 decided, F41).
- **Deployment and movement calls (the owner, 2026-10-21):**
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

- **Map calls (the owner, 2026-10-21, after the survey of MegaMek's 192 16x17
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

- **Session 3 calls (the owner, 2026-10-20):**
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
    2026-10-21: "Follow the rules, not my calls"; removed 2026-12-03).
  - "Fixing non functional weapons just became top priority" (done); specialty
    ammo deferred.
  - Later ideas: a best-solution lookup table per weapon by range and starting
    TN; cluster weapons' value raised by their crit odds against the target's
    armor (`INTEGRATION__HISTORY.md`, "Pick up here" item 1).

- **Rules review calls (the owner, 2026-10-20):** "We've entered the realm of
  optional rules" - each becomes a config switch. Floating Criticals: a
  true/false switch, default true (`FLOATING_CRITICALS`). Gyro destroyed and
  both legs destroyed: "Fight to the death" - True follows the rules as
  written; False (default) follows the owner's rules and "declare[s] a fight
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
  (odd turns on; `equipment_systems::cycle_on`, a setting until 2026-12-03). TSM is controlled by min_heat =
  9 (`setup::TSM_MIN_HEAT`, a setting until 2026-12-03; Claude also raises max_heat to at least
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
- **Movement objective default (the owner, 2026-10-21):** "lifetime" with the
  history blend K = 3 is the default ("Switch this system to the new
  default"); "ratio" stays available. No destruction filter ("Works for
  pushes. Doesn't work elsewhere"); a desperate mech may take chances late.
- **Movement objective option (the owner, 2026-10-20):** after the board-edge
  finding (Section 4), the owner's design, built as an option to test against the
  ratio ("Go for it as an option. Then we test a few batches of battles and see
  if the results change dramatically"): score = damage now + (turns I survive)
  x (my future damage per turn); turns I survive = HP left after this turn /
  the enemy's future damage per turn; future damage per turn = .5 (odds of
  winning initiative) x perfect expected damage, "Gunnery+Best enemy TMM as the
  target number vs the optimum damage potential of the attacking mech". Claude's
  readings agreed before building: heat-limited (sustainable, at the present
  heat), the attacker assumed to walk (+1), kicks / punches at range 1, the same
  structure-weighted units as dealt / received. The only score since 2026-12-03 (the "ratio" option retired).
- **Movement selection (the owner, 2026-10-19):** objective = damage dealt /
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
- **Movement attacks are anticipated (the owner, 2026-10-20):** "First mover
  needs to anticipate being charged, or any other incorporated attacks."
  The two-ply modeled reply runs the same charge / DFA decision the real
  second mover does (gate, score, beat its best ordinary reply) against each
  first-mover spot; ranged fire and every physical attack (pushes included)
  were already in the reply's numbers.
- **Pushes (the owner, 2026-10-20):** "It does no damage on its own, but can be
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
- **Charges (the owner, 2026-10-20):** "gate that decision tree to ask if a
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
- **Physical attacks weighted by hit table (the owner, 2026-10-20):** punches and
  kicks "use different hit tables so would have different scoring modifiers".
  `physical.Worth`: the table's own armor exposure and structure bonus, in
  movement scoring and the Physical-phase choice; the Ranged-phase fire-or-punch
  choice stays raw like its gun side. Not moved into the weapon list: profiling
  showed no speed gain (the owner's condition was "if it would speed up").
- **Firing arcs and torso twists (the owner's p.60 diagram, 2026-10-19):** see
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
| Duke: movement | `duke.rs` `choose_movement` | MakaMek's bot, translated (the owner, 2026-12-19). Every reachable spot (walk / run / jump, each facing, the longest path) scored against every enemy where it stands: offensive = per enemy the best twist's sum of chance to hit x whole damage of every weapon (no heat limit) x the arc bonus (rear 2, side 1.5); defensive = the enemies' return fire the same way. Fewest enemies in the rear arc first, then A x offensive - (1 - A) x defensive (A = aggressiveness), then more hexes, then walk / run / jump. Settings `DUKE_BEHAVIOR` (aggressiveness 5 = 0.5, heat limit 5, ammo thrift 3), `DUKE_REAR_ARC_FIRST`, `DUKE_FLANK_BONUS`. |
| Duke: which unit moves next; firing order | `duke.rs` `move_pick` / `move_priority`; `gladiator_bots.rs` `fire_pick` | MakaMek's roles: LRM boat (20+ LRM tubes) 90, scout (walk 6+) 20, brawler (walk under 4) 30, jumper 25, other 50; +30 when no enemy is left to move, a brawler -30 while enemies still move; prone 0. Declarations in roster order. |
| Duke: whom to shoot, which weapons | `duke.rs` `choose_target` / `choose_declaration` | The enemy whose best twist scores most (same sum, arc bonus); weapons by chance to hit then damage, skipping one that takes projected heat less dissipation over the heat limit (5); an ammo weapon only at a chance of 3 / (shots left + 3) or better. No physical attacks, no club pick-up, no spotting (the owner: "So no physical attacks."). Deployment: the engine's. |
| Duke: voluntary shutdown / restart | `duke.rs` `power_request`, `heat.rs` `overheat_checks` | MakaMek's `EndPhaseEngine` through the person's voluntary shutdown (Core p.105; the owner, 2026-12-19): shut down at heat 25+, or 23+ with ammunition; a shut-down Duke restarts only when automatic or at 50%+ (needs 7 or less). |
| Multi-unit: activation order within a side | `forces.move_index` / `forces.movement_order` | Princess's move index (MegaMek `calculateMoveIndex`: distance to the nearest enemy over the fastest move; far, slow units first) for every bot; a unit still off the board goes first. Ranged declaration: Gladiator's FIRING ORDER, `bots.fire_pick`, `config.GLADIATOR_FIRE_ORDER` (2026-10-29, the owner: "Big guns first followed by smaller guns. Its the same rule used on a mech, just applied to the entire formation.") - "big_guns_first" (default): within each of its side's selections, the Gladiator with the most expected damage at any enemy now (`kill_curve.firepower`, the dry run of its weapon choice) declares first, so smaller guns see the big guns' fire in the damage map; ranked after TAG designation; only when a side has 2+ Gladiators. "roster": list order. Princess units and the physical phase: roster order. TIERED ORDER (`config.MOVE_ORDER = "tiered"`, `INTEGRATION__tiers`, the owner 2026-11-07, default "index"): for a side's Gladiator units - tier 0 stand-still (Legate's estimate of the unit's own end spot is its hex), farthest from its enemy first; tier 1 safe (its movement footprint, every hex it could end on, is completely outside the union of the enemy's); tier 2 may be flanked (overlap); tier 3 trapped (all inside); slower first inside tiers 1-3; fixed at the start of the Movement Phase; also when entering the battlefield (entry hexes as the footprint; no "off the board first"). Tiers 2 and 3 plan their two-ply against the highest-threat enemy that could flank them (`legate.foe_for` pool = the enemies whose footprint reaches a hex next to one the unit could end on). Placeholders: the enemy footprint is the whole side's union; a "flank" is any reach to a neighbouring hex, not to the side / rear arc. |
| Multi-unit: Initiative and Unequal Numbers with 3+ sides | `forces.initiative_order`, `forces.activation_sequence` | The book (pp.39-41) covers two sides. Here: every side rolls 2D6, the LOWEST acts first, only tied sides re-roll; each side takes ceil(its eligible units / the smallest other side's) selections at a time, tallied at the start of each round - exactly the book's table for two sides, and MegaMek's `TurnOrdered.generateTurnOrder` (ceil(turns / min)). Shut-down / unconscious (and, moving, immobile) units are left out of the tally and go ahead of their side's first selection. |
| Multi-unit: whom a bot plans movement against (its "foe") | `bots.choose_foe` -> `forces.choose_foe` (nearest; `config.FOE_CHOICE` built in 2026-12-03) | "nearest": the nearest standing enemy on the board (ties by roster order), else one not yet on the board. Gladiator's movement scoring sees that ONE enemy (independent bots) unless Legate is on (next row). Princess takes it as the start of a `princess_group.Group`: every enemy on the board is weighed (below). |
| Legate: Gladiator against the whole enemy force | `INTEGRATION__legate` (`config.LEGATE`, `LEGATE_ITERATIONS`), `movement_selection._legate_extras` | The owner's design, 2026-10-28. At the start of the Movement Phase, for each side with a Gladiator and 2+ enemies on the board: IF/THEN for all units at once - round 0 everyone holds still, each round the enemy units answer, then the asking side's own units; a unit scores each spot (the grid search) with the picker score ("lifetime") against the WHOLE opposing force at its estimated spots: damage taken = the SUM over opposing units, damage dealt = the MAX, future damage rates likewise (`MultiLifetime`). Two units wanting a hex: the higher score keeps it, the other takes its next best, which can displace a third (cascade, `resolve`), settled before the next round; a unit that picks a hex it already tried is locked at its best attempt (closed to the others too). 12 rounds at most (`LEGATE_ITERATIONS`); the enemy units' best attempts are the estimate. Each Gladiator then plans against the enemy that would score highest against it (each at its estimated spot, its real spot once moved) among those yet to move (all moved: the most threatening), runs its normal search against that foe, and every spot is also scored against the other enemies at their estimated / real spots (taken adds up, dealt is the best). Fire at the weapons phase is unchanged (it already looks at every enemy). Off, or a duel: byte-identical. FIRE SPLIT (`config.LEGATE_FIRE_SPLIT`, 2026-10-29): in the life-left estimate each enemy's future rate on me counts times `legate.fire_share` - "proportional": my slice of what that enemy could deal across my standing team (those it can matter to) - or "none" (all of it, the first version). THIS TURN (`config.LEGATE_SPLIT_THIS_TURN`, `legate.now_share`, 2026-10-30): the same share on each enemy's damage this turn, in the move score and the estimate; default with "proportional" since the 2026-10-30 A/B. HERDING (`config.LEGATE_HERDING`, `legate._Herd`, the owner's shape 2026-10-29): a spot that an enemy (at its estimated spot) can reach costs `LEGATE_HERD_WEIGHT` damage a hex beyond the support of every teammate that can see one of those enemies (LOS from the teammate's estimated / real end spot); support = the end of its medium bracket, long if it stands still; no teammate sees one: `LEGATE_HERD_UNSEEN_GAP` hexes; added to the damage taken. COHESION (`config.LEGATE_COHESION`, `legate._Cohesion`, the owner 2026-10-30: "Reward staying within a range braket of its allies, stronger at short, much weaker at long. And how many allies are in mutual support range"): for each teammate (its estimated / real end spot) a spot inside the teammate's short / medium / long bracket (best weapon for each, `legate.brackets`) earns `LEGATE_COHESION_REWARD` 2 / 1 / 0.25 damage points, and inside mutual support (within both units' `support_range`: medium, long when standing still at the spot) `LEGATE_COHESION_MUTUAL` 1 more; summed over the teammates, times `LEGATE_COHESION_SCALE`, taken off the damage taken; no LOS test. Options: `LEGATE_COHESION_MAX_ALLIES` (only the best N teammates count), `LEGATE_COHESION_THREATENED_ONLY` (a spot no enemy can reach counts as fully supported), `LEGATE_COHESION_PAIRING` "either" (the owner's fire-support point: judged by whichever unit covers the other, support inside either support range) v "ally". Off by default (A/B 2026-10-30). TEAM VALUE (`config.LEGATE_TEAM_VALUE`, off by default until A/B'd; `legate._TeamFire`, the owner 2026-10-29): with the mover at the spot being scored, each enemy (estimated spot) shoots the unit it hurts most (movement evaluator, per pair) among those not already doomed by the fire assigned before it (`LEGATE_TEAM_FIRE_MODEL` "greedy", enemies in order of their biggest damage); the score becomes dealt + the team's future damage TV, "sum" = sum over the team of (1 - kill-curve chance at the damage drawn) x (effective HP - damage drawn) / theirs x mine, "product" = the owner's SUM(future damage) x SUM(future vulnerability) / team size; carried into the objective as a cost in the mover's HP (`Extras.team_cost`, added to the PSR cost); the mover's damage taken is what it draws under that distribution. |
| Multi-unit: whom a unit shoots / fights | `bots.choose_target` -> `forces.choose_target` (Gladiator) / `princess_group.choose_target` (Princess) / `kill_curve.choose_target` (Gladiator's fire director) | One target a turn. Gladiator with 2+ enemies on the board: `config.STUB_GLADIATOR_TARGET` (2026-10-29). "kill_curve" is Gladiator's own FIRE DIRECTOR (2026-10-29, the owner: "splitting fire to wreck 2 units is better then hard killing 1 and grazing the other"): each enemy scores worth x [f(declared + mine) - f(declared)], f = its kill curve (`INTEGRATION__kill_curve`: chance of a mission kill from N more damage, 5-point groups, on the side this unit hits), declared = the team's damage map, worth = the enemy's damage a turn (`KILL_CURVE_WEIGHT`), plus a tiny kill-progress tie-break; its declaration is counted for the teammates after it. What counts as a mission kill: **STUB** `stubs.stub_mission_kill`, `config.STUB_MISSION_KILL` ("destroyed" default / "no_ranged_weapons"; spotting has no worth yet). The stub choices (**STUB** `stubs.stub_gladiator_target`, the owner: "a good test to stub in until we teach gladiator how to focus fire and account for target saturation"): "princess_plan" (default) borrows Princess's choice below, scored through Princess's fire control (`bots.princess_eyes`), and Gladiator's own declaration goes into the team's damage map (`bots.records_declared_damage`); it still picks its own weapons. "nearest" is the old pick: an enemy in sight beats one not, then one a weapon can bear on (arcs and torso twist, `attack_resolution.weapons_can_bear`), then the nearest. Princess: the enemy whose firing plan has the highest utility (a dry run of the real weapon choice, `declare_attacks(dry=True)`), the damage friends already declared counted (next row). Physical attacks: the declared charge / DFA target, else an adjacent enemy. No secondary targets (p.64): a plan has one target, as in MegaMek's ordinary Princess. |
| Princess: fire distribution | `princess_fire.overkill_fraction`, `princess_fire.assign_damage`, `princess_group.choose_target` | `FireControl.calcDamageAllocationUtility`: an enemy the team's earlier declarations are expected to destroy (damage >= its total HP) scores 100 x -30 (the unit fires at another, or nothing); below half its HP nothing is charged; between, the fraction of its HP x -30. The damage map is per team, filled as each unit declares in order (`Princess.damageMap`), emptied at the start of every Ranged Attack Phase, and ignored in a movement guess. |
| Princess: movement in a battle | `princess_group.Group`, `princess_modern._rank` / `princess._rank` | rankPath over ALL enemies: my firing and physical damage the best of any one, damage taken summed; distance / aggression / facing against the closest enemy by adjusted distance (an enemy yet to move counts farther by its walking MP); facing the closest enemy if beside the spot, else the median of the 4 closest (Weiszfeld, `facing_enemies`); an enemy too far for either side to reach adds nothing (`can_matter`, speed only). Posture is the FORCE's (`force_posture`: once a round, the enemy's mean distance to the centre of the team, kept in `princess_memory`). |
| Princess: mutual support, crowding | `princess_group.Group.support_mod` / `crowding_mod`, `princess_memory` | Mutual support (v0.50.07 "herd mentality"): distance from the end spot to the force's HOT SPOT (heat map: each Princess move credits its end hex with BV - 100 x max(jump, walk) MP; fades each turn - halves where none of the force stands, -200 where one does; the nearest of the top-rated hexes) else the friends' average position; x `mutual_support` (index 0-10 -> 0.1..2.0, default 5 = 1.0). Crowding (`anti_crowding`, default 0 = off, MegaMek's default): 10 / (11 - slider) per unit within ceil(1.3 x slider) hexes (friends, the mover itself at its start included) or within 60% of its range (enemies). `config.PRINCESS_GROUP = False` turns both off. |
| Battle Value | `INTEGRATION__battle_value.battle_value` | BV 2.0 from MegaMek's `BVCalculator` / `MekBVCalculator` / `HeatTrackingBVCalculator`; item values from MegaMek's classes (`tools/build_equipment_bv.py` -> `mechsim/equipment_bv.json`). Exact on the Atlas AS7-D 1,897, Locust LCT-1V 432, Commando COM-2D 541 and Jenner JR7-D 875; as built (`current=False`) or as it stands (`current=True`), with or without the pilot skill. (Rust, 2026-11-20: matches MegaMek 0.51.01.7 on 99.98% of the library (1 of 4,204 differs: an illegal design); armored components and Blue Shield now modeled; not modeled: C3 / TAG bonuses, LAMs, RISC extras; `tests/check_bv_megamek.py`, `engine/reference/megamek_bv_known_gaps.tsv`.) |
| Multi-unit: home edges for 3+ teams | `orchestrator._edges_for_teams` | Two teams: p.37 (loser picks, winner gets the opposite). More: lowest deployment roll picks, then the opposite edge, then the two edges across (clockwise of the pick), round again past four teams (a free for all shares edges). Book silent. |
| Multi-unit: stepping out of a domino effect | `config.DOMINO_DODGE` (off) | A 'Mech that passes the domino PSR MAY step one hex forward / back (p.114). MegaMek's bots never do (`BotClient` answers "no action", TODO there), so neither does this one; True makes it step aside whenever a legal hex is free (forward first). |
| Movement selection | `INTEGRATION__movement_selection.choose` | Spot (hex + facing + mode) maximizing the objective - "lifetime" + history blend (row below; the "ratio" option, retired 2026-12-03, was dealt×exposure / (received×exposure + movement-PSR cost + .001)); first mover scores each spot by the second mover's modeled reply (two-ply, at its MASC / supercharger speed). Which spots are scored: `MOVEMENT_SEARCH` (a mech's own pick) and `MOVEMENT_ASSUMED_ENEMY_SEARCH` (the first mover's modeled reply), per side in `MECH_*_CONFIG` "search" / "assumes_enemy_search" - "grid" (DEFAULT since 2026-10-21, the owner's guess and follow: a 1-in-7 hex net from the mover's own hex, `MOVEMENT_GRID_SPIN`, then uphill from the best `MOVEMENT_SEARCH_STARTS` net hexes; a second mover always also looks at the 6 hexes around the enemy - `_grid_search`) or "exhaustive" (every spot, "perfect"); for a first mover's own pick also "if_then" (the owner's IF/THEN, 2026-10-28 - `_if_then_search`: hold still first ("If I hold still then..."), then best spot against that spot's modeled reply, back and forth while the two-ply score rises; keeps the last attempt that rose; also stops on a repeated spot; `MOVEMENT_IF_THEN_STEPS` = fixed steps instead; then `MOVEMENT_IF_THEN_NEIGHBOUR_CLIMB` climbs to better neighbouring hexes; a second mover scores every spot. The owner: meant for multi-unit threat vectors of farther units, not a single 'Mech's default); for the modeled reply also "short_list" (DEFAULT since 2026-10-24, the owner's simple short list: hexes next to the first mover, the replier's own, and at the ranges where either side's damage drops most - `short_list_distances`, `MOVEMENT_SHORT_LIST_DROPS` - each mode once at its best TMM, facing the first mover). Knobs: config MOVEMENT SETTINGS. |
| Movement objective (+ history blend, `MOVEMENT_LIFETIME_HISTORY_K`) | `move_select::link` / `legate::objective_for` | "lifetime" only since 2026-12-03 (the "ratio" option retired, `INTEGRATION__RETIRED_SWITCHES.md`; ratio stays as the no-foe fallback). Lifetime: dealt + (effective HP left / enemy future damage) x own future damage (`INTEGRATION__future_damage`: 0.5 x best heat-limited expected damage at gunnery + walking +1 + the target's best TMM, kicks / punches at range 1). Each side scores its own spots with it, the modeled reply too |
| LOS exactly between two hexes (p.56) | `pathfinder/los._evaluate` (`worse_key`) | The target's controller picks the hex; the bot always takes the MORE obstructive one (blocking first, then woods). The pick is the same from either end (checked on all 12,060 such pairs of the 16x17 board), so p.56's "used for all attacks between those two 'Mechs ... for the rest of that turn" holds without storing it. Not modeled: a target choosing the clearer hex to shoot back better; p.56's random pick for a non-player target (a hex attack takes the more obstructive one too). Partial / off-board hexes are never picked (p.56: "LOS cannot be shifted so that it passes through a partial hex") |
| Movement-PSR cost | `movement_selection.psr_costs` | P(fail) × fall damage, only for Run / Jump with a Movement-Phase PSR trigger; damage-caused PSRs ignored (the owner) |
| Armor-exposure weighting | `movement_selection.exposure_factors` | Per-side vulnerability from current armor + structure (front = 1.0, clamped) |
| No-LOS / out-of-range movement fallback | `movement_selection.closing_fallback` | Ported as-is from `combat_turn._closing_fallback` (cases A/B1/B2); nearest-to-enemy otherwise |
| Heat-constrained weapon selection | `INTEGRATION__weapon_selection.py` | Which weapons fire this turn, built and wired |
| Heat ammo explosion bin (controller's choice) | `INTEGRATION__stubs.stub_heat_explosion_bin` | **STUB.** Which of several equally destructive, equally full bins explodes (random). |
| AMS engagements | `INTEGRATION__ams.engage` | Which missile hits each AMS takes (the ones it cuts most first; a Narc pod counts half its worth - 1D6 4+ - and nothing once a pod is on), cheapest-heat AMS first; skips an engagement that would end the turn above max(max_heat, `config.AMS_HEAT_LIMIT` = 13). Expected damage (weapon choice, movement) scales each missile weapon toward its engaged value by min(1, engagements / missile weapons) |
| Ammunition kind / guidance / Apollo mode per shot | `fire_modes.Planner` -> **STUB** `stubs.stub_munition_choice` | LB-X slug / cluster, ATM standard / ER / HE (iATM also IMP / IIW), inferno / standard missiles, MML LRM / SRM, Artemis / Narc-equipped / standard missiles, Narc homing / explosive pods, Apollo standard / saturation, bombast 8 / 12 / 16. Research (the owner 2026-10-20); default "greedy" |
| Rate of fire (Ultra / Rotary AC) | `fire_modes.Planner` -> **STUB** `stubs.stub_rate_of_fire` | Research; default "max" |
| Unjam a Rotary AC | `fire_modes.declare_unjams` -> **STUB** `stubs.stub_unjam` | Research; default: always try unless prone |
| Narc beacon worth | `electronics.pod_value`, priced by `fire_modes.Planner` | A homing pod is worth one turn of the owner's extra Narc-missile damage (the owner) - 0 once a pod is on or the target has ECM; explosive pods their damage. Not in movement scoring |
| Worth of heat put on the enemy | `config.TARGET_HEAT_WORTH`, `fire_modes.Planner.value` | 0.5 damage per heat point - placeholder until the owner sets it |
| Worth of a Taser hit's effect (TO:AUE p.158) | `config.TASER_EFFECT_WORTH`, `fire_modes.Planner.value` | 5 damage - placeholder until the owner sets it (2026-10-27) |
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
| Split fire (secondary targets) | `stubs.stub_split_fire` (Rust, `split_fire.rs`) | STUB (`STUB_SPLIT_FIRE`, default "never"; "spare_weapons": every other enemy in sight, nearest first, with the weapons not yet used): Princess / CASPAR fire an ordinary 'Mech at one target as MegaMek does (its MultiTargetFireControl is only for Multi-Tasker / dedicated gunner / Multi-Trac); Gladiator / Hydra don't know how to split fire yet (the owner, 2026-11-20) |
| Fire distant artillery (Gladiator) | `stubs.stub_distant_artillery` (Rust, `artillery.rs`) | STUB (`STUB_DISTANT_ARTILLERY`, default "never"; "at_target": offer an Arrow IV / Thumper / Sniper shot at a target 18+ hexes away, at its hex now, valued as if it stays there): the bots' own artillery targeting is built elsewhere (Princess / CASPAR: MegaMek's `ArtilleryTargetingControl`, borrowed by Hydra 2026-11-21; Gladiator: none yet, the owner 2026-11-20) |
| Fire distant artillery (Princess / CASPAR / Hydra) | `princess_artillery::distant_aim` (Rust; called from `fire_modes` when a distant shot is offered) | MegaMek `ArtilleryTargetingControl` (2026-11-20, N2): candidate hexes = the target led toward our force for the 1-turn flight + every hex within 2; value = blast damage x 1/(run MP+1) x (+1 enemy, -2 friend), a teammate's aimed hex x0.2; hold unless the best is above 0 and 2+ enemies stand within 2 hexes of the target; the shot goes to the chosen hex (`artillery::announce`). Not ported: MegaMek's separate Targeting Phase over every enemy, fire missions, counter-battery, ADA; ties keep the first (MegaMek: random of the top 5) |
| Spot for indirect fire (Gladiator) | `stubs.stub_spot` (Rust, `spotting.rs`) | STUB (`STUB_SPOT`, default "never" - the owner, 2026-11-20: "who told those units to spot? The logic for it is supposed to be being built elsewhere" - so no unit spots until its bot decides; a TAG hit still spots, p.70; "when_useful": spot the enemy it sees that the most friends can't see but could hit indirectly, nearest first; it keeps firing, +1 to its own attacks) - EVERY bot for now (session 30, Core p.70 / p.62). Princess / CASPAR: MegaMek's `FireControl.getSpotAction` (spot instead of a shot under 1 point; task in progress). Hydra: its own team plan (row below). Gladiator: no rule of its own yet (the owner, 2026-11-20) |
| Spot for indirect fire (Princess / CASPAR) | `BotSet::choose_spot` -> `spotting::princess_spot` (Rust; bridge method `choose_spot`) | MegaMek `FireControl.getSpotAction` + Princess's fire turn (2026-11-20, N2): firing for useful damage (>= 1.0 expected, her own dry-priced plan) she spots only with a working command console (spots and fires; p.203: no Spotter Attacking modifier); otherwise she spots the closest enemy she can see (ties: one at random from the battle's dice) and holds her trivial fire; with no plan, only if she is not unjamming. Not ported: Haywire iNarc (no rule yet), the TSM-switching shot |
| Spot for indirect fire (Hydra) | `BotSet::choose_spot` -> `hydra::choose_spot` / `plan_spots` (Rust; bridge method `choose_spot`) | Hydra's own (2026-11-21, the owner: "Update Hydra to incorporate the new rules"): one plan a team a phase, as its fire plan; a spot's worth = the spotter's best priced shot with the +1 (or 0 if it holds fire) less its shot now, plus each Hydra friend without line of sight that now does better on the spotted enemy by indirect fire (engine dry declarations, prices from the Forecast); best spot first, repeat while one gains over 1% of the spotter's shot. Not planned: movement toward spotting / indirect positions (the `indirect_unplanned` stub still counts it) |
| Indirect fire in movement (Hydra) | `hydra::indirect_exchange` (Rust) | Hydra's own (2026-11-21, second pass): a hex with no line of sight to an enemy deals the mover's indirect weapons when a friend sees that enemy and takes the enemy's when one of its friends sees the hex; a hex that sees an enemy no friend sees gains the indirect damage it opens for hidden friends. `move_select::IndirectProfile` with the move's own movement modifiers. Friends taken where they stand |
| C3 in the ledger (Hydra) | `hydra::c3_gain`, `Entry.net`, `forecast_net` (Rust) | Hydra's own (2026-11-21): a networked unit's guns carry its network bonus, measured on its own planned shots (prior 4%); the Forecast scales a Slave's bonus by its Master's life left, so a Master is priced for the network it carries |
| AMS on / off (Princess / CASPAR) | `bot_heat_equipment::set_ams_modes` (End Phase, inside `BotSet::manage_heat_equipment`; off = "ams:<item>" in `systems_off`, `ams::systems` skips it) | MegaMek `Princess.setAMSModes` (2026-11-20, N3): a laser AMS off at 14+ heat, else on; an ammo AMS with its loaded bin empty (MegaMek reads the weapon's original shots, 0) may go off on 2d6 >= 12 - bravery, -4 undamaged / -2 light / +1 moderate / +12 heavy / +8 crippled, only when that is under 10. Core p.206 leaves each engagement to the defender; Gladiator / Hydra engage always |
| Ammo conservation (Princess / CASPAR) | `princess_fire::ammo_conservation`, applied in `FireControl::choose` when not guessing | MegaMek `Princess.calcAmmoConservation` (2026-11-20, N3): a weapon fires only if its hit chance beats a threshold: 0.01 without ammo; one-shot (35 - 2 x hyper aggression)/100; else max(0.01, 0.6/(8a+4) + 4/(4n^2(a+2) + 4/(a+1))) with n = shots left per launcher sharing them |
| Gladiator / Hydra plan for indirect fire | `warn_stub("indirect_unplanned")` in `attack_resolution::prepare_declaration` | REMINDER STUB (counted, changes nothing): they fire indirectly when the shot is there (any enemy without line of sight with a friendly spotter), but neither their movement nor their target choice plans for indirect fire or for spotting (the owner, 2026-11-20: "stub markers for features Gladiator and Hydra don't know how to do or use yet") |
| TAG aim | `stubs.stub_tag_aim` | STUB (`STUB_TAG_AIM`, default "mech"; "hex" / "easier"): designate the enemy or the ground it stands on (the owner 2026-10-21: ground is easier, homing then does 5 AE to the 'Mech - "a bot logic question") |
| Club pick-up | `INTEGRATION__clubs.maybe_pick_up` | ON (always since 2026-12-03; was `config.CLUB_PICKUP`, the owner 2026-10-21): picks one up on a turn it fires nothing; smarter use waits for the Memo below |
| DFA miss: where the target steps | `INTEGRATION__dfa.resolve` | The open hex with the smallest drop |
| Home edge | `config.HOME_EDGE_CHOICE` | Which edge the deployment-roll loser picks (default random) |
| Escalating Failure use (radical heat sinks, MASC, supercharger) | `equipment_systems.use_escalating` -> **STUB** `stubs.stub_escalating_use` | Research (the owner 2026-10-20); default "cycle" = the owner's 1-turn-on / 1-turn-off |
| Coolant pod trigger | `INTEGRATION__heat._extra_cooling` | One pod when heat would stay above min_heat, not on a radical turn |
| Heat-sink switching | `INTEGRATION__heat.choose_heat_sink_deactivation` | End Phase: how many sinks stay on so min_heat can be reached |
| Aimed shot location | `attack_resolution::AIMED_SHOT_LOCATION` | Where shots at immobile targets aim: Center Torso (a setting until 2026-12-03; the owner: aimed shots are just the rule; the location is a bot decision to teach, backlog STUBS) |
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

### Princess clone (the owner, 2026-10-27) - as built

**Two versions, `config.PRINCESS_VERSION`** (the owner, 2026-10-27: "Clone the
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
[Session 30 (the owner, 2026-11-19: "If both are supposed to use it in megamek, it should be ported for both"): DEPLOYMENT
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
**P** = ported (where), **T16** = ported in T16 (2026-11-20), **N** = not ported, with the reason. Rows marked "**THE OWNER**" are rules the engine
lacks: listed for a scope call, not built. Row order follows the files.

| MegaMek (class.method) | What it does | Status |
|---|---|---|
| BotClient.getStartingCoordsArray, getFirstValidCoords, calculateEdgeAccessFitness, potentialBuildingDamage, getDeployDamage, isBlockedByKnownUnit | Deployment hex fitness | **P** `princess_deploy.rs` (session 30); stacking and train fit checks N (no trains, one board) |
| Princess.calculateDeployment, getEntityToDeploy, rankDeploymentCoords, rankKernelAroundCoords, getDeploymentFacing, getEnemyDeploymentCenter, prioritizeDeploymentCoords | Zone / hazard / room-to-move deployment | **P** `princess_deploy.rs`; CASPAR's zone placement `caspar.rs` |
| Princess.calculateMoveTurn, getMovePathsAndSetNecessaryTargets, getPathRanker (BasicPathRanker) | Choose the movement path | **P** `princess_modern::choose_as` (v0.50.07 ranker `princess.rs`); the "move to contact" re-rank and `forceMoveToContact` N |
| Princess.calculateMoveIndex | Move order: distance / speed, prone x1.1, fleeing x2, commander x0.5, stealth x1/3, type multipliers | **P** `forces::move_index` (distance / speed, prone); **T16** stealth x1/3 (stealth armor or Void Signature on, Princess family only); fleeing, commander N (no withdrawal, no commander flag); tank / infantry / civilian N (only 'Mechs) |
| Princess.getEntityToMove, getEntityToFire, initFiringEntities | Which unit acts next | **P** (engine activation order, `forces::Activation`) |
| Princess.embellishPath -> unjamRAC | Unjam a jammed RAC when the path walks and expected damage < 5 | **T16** `fire_modes::princess_declare_unjam` + `walk_only_for_unjam` |
| embellishPath -> evadeIfNotFiring, turnOnSearchLight, unloadTransportedInfantry, launchFighters, abandonShip / shouldAbandon, FLEE step | Aero evade, searchlight, transport, abandon, flee | **N** no engine rule: evade and searchlight (**THE OWNER** if wanted), transports, fighters, abandon ship; flee = forced withdrawal below |
| Princess.calculateFiringTurn: getBestFiringPlan, loadAmmo, sortPlan, damageMap, firing-mode changes | The firing plan | **P** `princess_fire.rs`, `bot_targets.rs` |
| Princess.calculateFiringTurn: aimed shot (checkForEnhancedTargeting, getAimedShotLocation, calculateAimedShotLocation, setAttackAsAimedOrCalled, calcEnhancedTargetingMaxTN, isBigGun) | Aim at an immobile 'Mech's weakest location | **T16** `bot_aimed_shots.rs` (immobile targets; no aim at partial cover) |
| same: aimed shot at a MOBILE target with a targeting computer | TC aim, +3 | **N** no engine rule (**THE OWNER**) |
| same: called shots (getCalledShotDirection, calculateCalledShotDirection, `ADVANCED_COMBAT_TAC_OPS_CALLED_SHOTS`) | Called shots | **N** no engine rule (**THE OWNER**) |
| calculateFiringTurn: skip firing (hidden, forced withdrawal, nothing worth firing) | Hold fire | skip when nothing worth firing **P**; hidden and withdrawal **N** |
| calculateFiringTurn: split fire / multi-target plans, searchlight before firing | | **N** the engine fires at one target per unit (**THE OWNER**: split fire) |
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
| Princess.decideToRerollInitiative, shouldRerollInitiative, countWins, expectedScoreOnReroll (BotClient version too) | Tactical Genius initiative reroll | **N** no Tactical Genius in the engine (**THE OWNER**) |
| BotClient.deployMinefields, performMinefieldDeployment | Lay minefields | **N** no minefields |
| Princess.performVictorySetupTurn / ground objects, control points | Scenario objectives | **N** none |
| Princess aero: AeroGroundPathFinder, aerospace focus / ground order, isAtmosphericAerospace, launchFighters | Aerospace | **N** no aerospace |
| Princess swarm / coverage: SwarmContext, EnemyTracker, CoverageValidator, SwarmCenterManager, updateSwarmContext | Swarm movement | **N** multi-unit infantry / convoy logic |
| BotClient.getStrandedEntities, connectOwnTrains, deployTrain, calculatePrePhaseTurn (ghost targets), calculateTargetingOffBoardTurn | Transports, trains, ghost targets, off-board | **N** no engine rule |
| Princess.getBehaviorSettings, setBehaviorSettings, fallBack / fleeBoard / holdPosition accessors | The behaviour sliders | **P** `config.PRINCESS_BEHAVIOR` (fall shame, bravery, hyper-aggression, self-preservation; herd and favor TMM are 0 in a duel) |
| BotClient / Princess chat, messages, game log, GUI, packet handling, revealEntities, die, correctName | Client plumbing | n/a |

Open from this audit: (1) AMS modes and ammo conservation are small and buildable (nothing in the engine blocks them); (2) forced
withdrawal needs the crippled rules (backlog B); (3) **THE OWNER**: evade, searchlight, Tactical Genius reroll, split fire, TC aim at a mobile
target, called shots, each a rule the engine lacks.

### Memo: the bot must weigh how an action changes its FUTURE capabilities (the owner, 2026-10-20)

Every decision so far is greedy for the current turn. Several need the bot to
ask what an action does to what it can do on later turns:
- **Clubs.** Picking up a tree costs the Ranged phase and (the owner, "IIRC")
  the arm and front-torso weapons while it's held; "the question is if the
  utility of having a club is greater than the weapons you're armed with. The
  answer is almost always no - I've never seen anyone use a tree as a club."
  Pick-up is ON since 2026-10-21 (only on turns with nothing better to do) until this exists.
- **MASC / superchargers.** Each use raises the failure target number and a
  failure wrecks the legs / engine; using them is a trade between this turn's
  MP and next turns' risk. Today: a stub (`STUB_ESCALATING_USE`), default
  the owner's 1-on / 1-off cycle.
- **Rotary autocannons** (and Ultras): more shots now vs jams that take the
  weapon away later. The rules are built (2026-10-20); the rate is a stub
  (`STUB_RATE_OF_FIRE`), as are the ammunition kind and unjamming.
- Likely the same shape: radical heat sinks, coolant pods, ammo spending
  ("they'll need their own logic suite on if it's worth using up limited
  ammo"), heat build-up vs a shutdown later, and possibly the hanging-back
  movement problem (`INTEGRATION__HISTORY.md`, "Pick up here" item 2).
- **Breach risk in water (2026-10-21, G21 - notes only, the owner: "Save the
  notes but don't implement it yet. Its related to an Idea I have for how to
  cost cluster weapons and the use of risky equipment. That is also for
  another session").** Today a spot in water is scored for its benefits
  (submerged heat sinks, partial cover, the water line) and its falls
  (halved), but not for hull breaches (p.127). Claude's plan, which the owner
  called "close to what I'm thinking": for each underwater location that
  would take damage at a spot, add P(breach) = 1/6 (2-4 on 2D6) x that
  location's breach cost; price a breach as losing everything in the
  location (as the bot already values a destroyed location - a breached leg
  counts as destroyed, a torso's engine / gyro slots); a location with no
  armor left breaches for certain the moment it goes under. Wait for
  the owner's cluster-weapon / risky-equipment costing idea - the same shape
  (expected value of a chance of a big loss) should serve all three.
Not designed yet - the owner: "when we get to figuring out how the bot should
think." A natural shape is a value for the mech's state at the end of the
turn (weapons usable, heat, jam / failure risk, a club in hand) added to the
turn's score, so a decision sees what it gives up.

---

## 7. STANDING PROMPTS

- (The owner, 2026-12-08: "My problem for the moment is features that seem to disappear ... Do you have a method to avoid mutation like
  that?" and, to the method proposed, "Please do.") **Keepers.** Every feature the owner asked for and got gets a keeper in
  `INTEGRATION__KEEPERS.md`: his words, and a test (`engine/core/tests/keepers.rs` for new end-to-end ones, or a marked section of a website
  check) whose code is fingerprinted. Every method he replaced gets a tombstone. `tests/check_keepers.py` runs on every change
  (`run_checks.py`). A failing keeper or a changed fingerprint goes to the owner; a session never loosens, deletes or re-stamps one by itself.
  A keeper is written when he confirms a PLAY TEST LIST item (BACKLOG Section 8) or makes a design call that is built.

- (The owner, 2026-11-24, on the answer key: "The answer key is there to prevent unintended changes. Its not there to hold us back.") **Every
  deliberate change that alters a saved battle gets a Change Record line naming the battles and the reason.** A change meant to alter results:
  run `python tests/check_rust_reference.py --update`, then write the line (which of the reference list's battles changed, and why: a rule, a
  bot, a scenario). So a reference failure is always either explained by a line in the Change Record or a real bug. The reference list is
  `engine/reference/battles.txt`, chosen so that every event type (INTEGRATION__EVENTS.md) happens in at least 3 battles (the check fails if
  one drops to zero); change the list with `tools/choose_reference_set.py` and name every dropped battle in the Change Record.

- (The owner, 2026-11-04) **Art changes run only the art checks.** "I'd also stop with the 50 checks. We're not messing with the
  core code, we're messing with visual assets that would plug into the program, but are otherwise separate. Run only checks
  that are related to that." For Combat Lab visuals (INTEGRATION__tokens / token_mesh / shell / shell_items / shell_facet,
  tools/token_*, data/token_*): tests/test_token_shell.py, test_token_joined.py, test_token_volume.py. Engine changes still run
  tests/run_checks.py.

- (The owner, 2026-10-28) **Label every session's work for review.** "Label the
  work you did today with a note to have a higher level model review it when
  there are spare cycles, make that a standard order going forward." At the
  end of each session, add what was built to the REVIEW QUEUE (`INTEGRATION__BACKLOG.md` Section 7), and mark
  its Change Record entries "REVIEW PENDING (higher-level model)". A reviewer
  clears the line when done.
- (The owner, 2026-10-28) **A question the rules can't answer: MegaMek first, then
  the owner.** "If you encounter a question that can't be answered in the rules,
  consult how megamek does it, then me if its still a question." (MegaMek's
  source: `add_repo` / clone `MegaMek/megamek` - Section 0's setup.) Used so
  far: the Unequal Numbers split for more than two sides (`TurnOrdered`:
  each side takes ceil(its turns / the smallest side's)), and the domino-effect
  dodge (MegaMek's bots never step aside - `BotClient`).
- (The owner, 2026-10-21) **"Follow the rules, not my calls."** Where the Core
  Rulebook answers a question and an earlier call of the owner's differs, the
  rulebook wins - change the code (or the switch's default) and say so. The
  exception is a switch he keeps for SPEED, not as a rules opinion:
  `FIGHT_TO_THE_DEATH` stays off ("it saves time when the situation is
  hopeless"), with the rules-as-written version one switch away.
- (The owner, 2026-10-19: "nuke those standing instructions - Claude Code did
  good work with little to go on." The old "don't run code until told
  'compile'" and "one test pass" gates are retired: build, test and run freely;
  ask only when a real rules/scope call is the owner's.)
- Never hardcode a BT numeric rule from memory — check the rules library
  (below) and cite the page; if the library doesn't settle it, ask the owner.
- The rules library is the private repo `logajam/battletech-rules-index`
  (Core Rulebook base layer in `base/core-rules/*.md`), cloned outside this
  repo; check rules against it and cite the page in the code. Its text never
  goes into this repo (the owner, 2026-11-13).
- Keep source-project file prefixes; never let one overwrite the other.
- Name which pile new code belongs to; if it doesn't fit, say so.
- New pile-4 decision points get a Section 6 row.
- Backlog Section 3 / Section 5 items aren't Claude's to resolve by inference — stop and ask.
- The owner owns BT rules/scope; Claude owns implementation (structure,
  naming, data shape, algorithm choice) — don't reflect ordinary
  implementation calls back as questions.
- Monte Carlo batches multiply per-call cost — default to compute-once/
  cache over recompute-on-every-read; name which shape a choice takes.
- The owner reads code, doesn't write it — clean, explicit, commented over
  dense/clever. Don't "fix" a Known Issue without checking it's actually
  a bug first. Sign work in the Change Record (`INTEGRATION__CHANGE_RECORD.md`).
- Placeholders go in `INTEGRATION__stubs.py` as loud, counted stubs with
  config knobs — never as silent defaults.
- (The owner, 2026-10-20) **Claude runs the GitHub logistics**: develop on the
  session branch, commit with clear messages, push, open a PR to `main` and
  merge it once every test passes - the owner doesn't use GitHub. Tell him in
  plain words what changed; don't make him handle branches or PRs.
- (The owner, 2026-10-20) A decision with a cheap test that rules most cases
  out goes FIRST in the decision tree ("gate that decision tree ... before
  thinking about it") - e.g. charges / DFAs only get scored if they beat the
  best ordinary attack in that movement mode.
- (The owner, 2026-10-20) Don't pause at natural checkpoints waiting for a
  "continue" - keep working through the agreed list; stop only for his calls.
- (The owner, 2026-10-20) "We've entered the realm of optional rules. Which
  means more things to set up when configuring a run." Optional rules and
  owner-vs-Core differences become switches in `INTEGRATION__config.py`'s
  OPTIONAL RULES section (his default first, the rules as written available).
- (The owner, 2026-10-20: "probably need to establish a briefer way to get a
  clean baseline") The baseline is one command, `python tests/run_checks.py`;
  a new test file or reference battle joins it automatically - keep new
  checks quick.
- (The owner, 2026-10-21) Test battles stop at 50 turns: "No real fight should
  last that long. If it does it deserves to be noted as a possible flaw." A
  reference battle that hits the cap prints a NOTE; batch summaries flag
  battles that hit config.MAX_TURNS.
- (The owner, 2026-10-21) A/B batch size: "We really need to do smaller test
  batches. like 20 runs is probably enough to show a major change ... Can do
  longer tests if something looks very off, or if we're establishing a longer
  baseline during down time." Default `tests/ab_batches.py 20 ...`; battle n of
  a batch always gets the same seed, so 20 battles repeat the first 20 of an
  older batch (compare against its saved rows in `run_stats/ab/`). Judge
  totals (wins, damage, HP, turns), not "same winner": one different move
  re-rolls the rest of a battle.
- (The owner, 2026-10-21) Another instance may be working in parallel (maps):
  merge `origin/main` before merging, regenerate reference logs rather than
  hand-merging them.
- Measure speed on the fixed benchmark (`tests/benchmark_turns.py`) before and
  after; a change only for speed must leave every result identical.
- Reference logs: regenerate (`--update`) only for changes meant to alter
  results, and say so in the Change Record.
- (The owner, 2026-10-20) A bot decision that is still research (rate of fire,
  MASC, ammo kind...) is built as OPTIONS (the rules) plus a loud stub that
  picks - don't invent a "real" policy for it without him.
- (The owner, 2026-10-20) Known issues he names go in `INTEGRATION__BACKLOG.md` Section 1 (Bugs; was Section 4's "Known issues
  to fix later" list), not fixed on the spot unless he says so.
- New weapons / equipment: check the item's equipment.json row against the
  Core tables (pp.248-254) - slots, damage, range, heat, shots per ton - and
  its ammo-bin names against `ammo.parse_bin`; the data had many gaps.
  Multi-slot items whose row says 1 slot get read as one weapon per slot
  (HVACs, mortars, TSEMPs, Improved ACs / missiles all did) - check the
  parsed weapon count against the unit's Weapons list.
- (The owner, 2026-10-28) "Build what could be used. Custom units are and will
  be a thing" - build every option of a rule a unit could carry (all ammo
  kinds, effects for every unit column a 'Mech can be), not only what
  `data/meks.zip` carries today.
- (The owner, 2026-10-28) Bot studies: "only run the more interesting test
  series. We're after general feel, not full stats" - name only the pickers
  / settings that matter and use few battles; a full battery only when he
  asks for one.
- (The owner, 2026-10-28) Stats a rulebook paste or table doesn't give (slots,
  shots per ton, a weapon's range / heat): "megamek's values to use" -
  borrow from MegaMek's source (main branch) and cite it in the
  equipment.json note / the code. Rules text the owner pastes counts as the
  library (cite the book and page he gives).

---

## 8. CHANGE RECORD

Moved to `INTEGRATION__CHANGE_RECORD.md` (2026-11-10), word for word. New entries go at the top of that
file. "Change Record" anywhere in the code or the documents means that file.
