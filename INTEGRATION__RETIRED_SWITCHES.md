# Retired switches (2026-12-03)

The owner and Claude pruned the settings file (`engine/defaults/config.json`) together on 2026-12-03: 153 settings
became 80 (77 after a second round the same day, Section 5). This file is the record of what went, why, and how each removed idea was meant to work, so it can be
rebuilt when bot intelligence is a field of research again (the owner: "Bot intelligence will be an active field of
research again someday"). Nothing here is rulebook text.

Where the old code is: the Python engine held every one of these (the last commit before it was removed is the
parent of `2959de7`, 2026-11-20: `git show 2959de7^:INTEGRATION__legate.py`, `INTEGRATION__kill_curve.py`,
`INTEGRATION__peril.py`, `INTEGRATION__stack.py`, `INTEGRATION__tiers.py`, `INTEGRATION__movement_selection.py`,
`INTEGRATION__config.py`). The Rust code removed on 2026-12-03 is in this repository's history at the commit that
added this file. Each switch's full old description is in the appendix at the end, word for word as it stood in
`engine/defaults/config_notes.json`.

## 1. Python leftovers: nothing read them (deleted)

The Rust engine never read these. Most belonged to the Python engine's own machinery, and command-line options do
their jobs now (`btsim --history` for replays, `--stream` and `trial_records/` for battle records).

- Paths and debugging: `_HERE`, `MECHSIM_DIR`, `MANUAL_ROLLS` (roll the dice by hand), `USE_TMM`, `TIMING`,
  `PROFILE_FUNCTIONS`, `PROMPT_FOR_MAP`, `MTF_FILETYPES` (the old file picker), `_LOOSE_RNG`.
- The Python's compiled speed module and its checks: `USE_FASTCORE`, `FASTCORE_PRICING`, `FASTCORE_MOVEMENT`,
  `FASTCORE_LOS`, `WEAPONS_CACHE_VERIFY`, `FIRE_TABLE_VERIFY`.
- Output the Python wrote: `REPLAY_BATTLES`, `REPLAY_DIR`, `STATS`, `STATS_DIR`, `SAVE_STATE_TURNS`,
  `SAVE_STATE_BATTLES`, `SAVE_STATE_DIR`, `SAVE_STATE_ROUND_TRIP`.
- Pictures never built: `RENDER_TURN_STATIC`, `RENDER_TURN_GIF`, `RENDER_MOVEMENT_HEATMAP`, `HEATMAP_TEAM`,
  `HEATMAP_TURN`, `GENERATE_LETHALITY_GRAPH`, `LETHALITY_GRAPH_FIXED_DIMENSIONS`, `SAVE_RUN_STATS`.
- Copies of the cluster table in other shapes: `CLUSTER_HITS_TABLE_COLUMNS`, `_CLUSTER_TABLE_ROWS` (the live
  `CLUSTER_HITS_TABLE` stays).

### The kill curve (deleted; its idea kept for the Results tab)

`KILL_CURVE_GROUP`, `KILL_CURVE_TRIALS`, `KILL_CURVE_MAX_DAMAGE`, `KILL_CURVE_WEIGHT`, `KILL_CURVE_PROGRESS_WEIGHT`,
`STUB_MISSION_KILL`. Python only (2026-10-29). How it worked: for a 'Mech in its current damage state, and for the
side being hit, run about 100 quick trials that pour 5-point groups into it through the engine's own damage code
(so criticals, ammo explosions and head hits count) until it is mission-killed or 200 points have landed. The
result is a curve: the chance of a mission kill after N more points. "Mission kill" was a stub: destroyed, or
also "no ranged weapon left that can fire". Gladiator's "fire director" (`STUB_GLADIATOR_TARGET = "kill_curve"`)
used it to pick targets: each enemy's damage a turn x (the kill chance my shots add on top of what teammates
already declared + the share of a kill my damage pays toward later turns). Result: level with Princess's firing
plan, not better, so the stand-in stayed the default; never translated to Rust.

The owner's call: "Kill curve is only interesting if it has ideas that could be useful for unit stats in the results
tab." It has one: the curve itself is a per-'Mech toughness figure ("damage to mission-kill: median N points from
the front, M from the rear"), measured with the real damage rules rather than a sum of armor. Kept as a wish in
`INTEGRATION__BACKLOG.md` Section 2.

## 2. Gladiator / Legate experiments (code deleted, results kept)

The owner: "Save a record of the experiment and results, but otherwise kill the code." None of these was translated
to Rust: since the translation each was a guard that stopped the battle if it was switched on. The numbers are
Princess wins / draws / Gladiator wins over the same 20 seeds unless said otherwise; the full tables and the
diagnosis are in `INTEGRATION__BOTS.md` ("Team awareness", "Diagnosis", "Cohesion reward", "Peril, stacked
coverage and the tiers").

| Experiment (switches) | How it worked | Result |
|---|---|---|
| Herding (`LEGATE_HERDING`, `LEGATE_HERD_WEIGHT` 2.0, `LEGATE_HERD_UNSEEN_GAP` 6) | A spot an enemy can reach costs extra damage points for each hex it lies beyond every teammate's support (a teammate's medium range, long if it stands still, and only if that teammate can see one of those enemies). | 8 / 8 / 4, the same as the baseline then; on the fire-split default 9 / 4 / 7 v 8 / 4 / 8. Changed half the battles but not the results. |
| Cohesion (`LEGATE_COHESION` + `_REWARD` {short 2, medium 1, long 0.25}, `_MUTUAL` 1, `_SCALE` 1, `_MAX_ALLIES`, `_THREATENED_ONLY`, `_PAIRING` "ally" / "either") | Each ally whose short / medium / long bracket covers a spot makes it worth 2 / 1 / 0.25 damage points, mutual support 1 more. Refinements: count only the best N allies; no support needed where no enemy reaches; "either" pairing so a fire-support unit behind a brawler counts as in position. | Groups the force as intended (Gladiator units alone in turns 11+: 45% down to 4-20%), but no setting beat none: x0.5 / x1 / x2 9/6/5, 11/4/5, 12/5/3; best refined 8 / 6 / 6 v baseline 8 / 4 / 8. |
| Team value (`LEGATE_TEAM_VALUE` "sum" / "product", `LEGATE_TEAM_FIRE_MODEL` "greedy") | The enemy's fire this turn is spread over the whole team (each enemy at the unit it hurts most and that isn't already doomed), with the mover at the spot being scored; the move is worth the team's future damage ("sum": each unit's life-left term x its chance of living through the turn; "product": the owner's sum of future damage x sum of future vulnerability over the team's size). | "sum" 12 / 4 / 4, "product" 17 / 3 / 0 (baseline 8 / 8 / 4); re-tested on the fire-split default 2026-11-07: "sum" 14 / 0 / 6, "product" 11 / 1 / 8 v 11 / 1 / 8. Makes Gladiator over-commit. |
| Exchange (`LEGATE_TEAM_EXCHANGE`, `_WEIGHT` 1.0; only with a team value) | Our fire is spread over the enemy the same way, and the enemy's future damage it removes counts too ("some of us may die, but that's a sacrifice I'm willing to make"). | "sum" + exchange 18 / 1 / 1, then 18 / 1 / 1 again on the fire-split default. Worst of the set. |
| Peril in the move score (`PERIL` "peak" / "mean", `PERIL_BLEND` 1.0) | The enemies other than the mover's foe are priced from the whole of where each COULD end (its movement footprint with line of sight and cover), the most any one spot would deal or the average, instead of at Legate's one estimated spot. | Not better (2026-11-07). The peril map itself lives on: it drives TRIAGE, which is the default. |
| Stacked coverage (`STACK`, `STACK_WEIGHT` 1.0, `STACK_QUANTILE`) | A spot earns the coverage it adds: the team's summed damage over each enemy's footprint, capped at that enemy's HP, averaged (or read at a low quantile). | Battles end sooner, no more wins (2026-11-07). |
| Tiered movement order (`MOVE_ORDER` "tiered"; also "random" / "reverse" test values) | Gladiator units move in tiers: stand-still units first (farthest first), then units whose footprint is outside the enemy's, then units that may be flanked, then units that cannot escape (slower first inside a tier); tiers 2 and 3 plan against the enemy that could flank them. | Built in Python 2026-11-07 (`INTEGRATION__tiers`), not adopted; Hydra has its own move order (S3). The default, Princess's move index, stays. |

## 3. Movement-search alternatives (code removed, design kept)

The owner: "Can be removed from active code if present, but archive how they're supposed to work." Every reference
battle ran on the defaults, so removing these changed no result.

- **IF/THEN as a unit's own search** (`MOVEMENT_SEARCH = "if_then"`, `MOVEMENT_IF_THEN_STEPS` 0,
  `MOVEMENT_IF_THEN_NEIGHBOUR_CLIMB` true). Python only; in Rust it stopped the battle. The mover and its foe take
  turns answering each other's best spot (IF I go here THEN it goes there...): with 0 steps, stop when an attempt
  scores no better and keep the one before; with N steps, up to N attempts. Then climb from the best attempt's hex
  to better neighbouring hexes by the two-ply score (the owner, 2026-10-28: "I like option 2"). Its purpose (the owner,
  2026-10-28): not a single 'Mech's default but, in multi-unit games, a rough threat vector for the farther units
  while stronger searches handle the immediate threats. **That purpose is served today by Legate**, whose
  pre-move estimate is exactly this back and forth for every unit at once (`LEGATE_ITERATIONS`, on by default;
  PROJECT_MAP Section 5, "Multi-unit aware bot").
- **Short-Short** (`MOVEMENT_SHORT_LIST_GRID`). With the "short_list" own search, run the grid search ("guess and
  follow") over the short-list hexes instead of scoring them all, since short-list hexes tend to be continuous.
  Closed "no" by the owner (2026-11-20: "Short-Short was worse than Short [Grid]"; first mover 91.0% of the best
  range v 96.1%).
- **Grid spin** (`MOVEMENT_GRID_SPIN` "clockwise" / "counterclockwise"). The grid search first scores a 1-in-7
  net of hexes; the range-3 net hexes are "2 hexes out, then 1 turning clockwise", or the mirror image. Now fixed
  at clockwise (`k = 3` in `move_select::grid_search`; the mirror is `k = 5`).
- **Ratio objective** (`MOVEMENT_OBJECTIVE` "ratio" / "lifetime", `MOVEMENT_RATIO_EPSILON` 0.001). "ratio" scores
  a spot as dealt / (received + PSR cost + 0.001) (the owner, 2026-10-19); "lifetime" (the default since
  2026-10-21) as dealt + (HP left after this turn / the enemy's future damage a turn) x my future damage a turn.
  Lifetime is now the only score. The ratio form stays in the code as the starting value and the fallback for a
  unit with no foe (`move_select::RATIO_EPSILON`), as before.
- **Search starts** (`MOVEMENT_SEARCH_STARTS` 1). How many of the best net hexes the grid search follows uphill
  from; always 1, now the constant `move_select::SEARCH_STARTS`.

## 4. Rules that are just rules (switch removed, the rule always applies)

The owner: "Aren't those all just... rules? don't need them to be options." The rule always applies; where it gives
the player a choice, the bot makes it.

- `CHARGES`, `DFA` (Core pp.78-80) and `CLUB_PICKUP` (p.79): always allowed; the bots decide whether to.
- `AIMED_SHOT_LOCATION` (p.70, shots at an immobile target): always allowed; where to aim is the attacker's
  choice, so a bot decision: Center Torso (`attack_resolution::AIMED_SHOT_LOCATION`; PROJECT_MAP Section 6).
- `TSM_MIN_HEAT` 9 and `AMS_HEAT_LIMIT` 13: bot set-up, not rules (the owner: "Its just part of the bots"):
  constants `setup::TSM_MIN_HEAT`, `ams::AMS_HEAT_LIMIT`.
- `POOL_CLUSTER_DAMAGE` (the owner's house rule of 2026-10-20: all cluster damage of one grouping size from one
  attacker summed, then split into groups; off since 2026-10-21, "Follow the rules, not my calls"). Removed: each
  attack's hits are grouped on their own (Core pp.74, 87), as MegaMek does.

## 5. Round 2, the same day: built in, and hidden from the Lab

- `CLUSTER_HITS_TABLE` (the owner: "I am concerned that the cluster table is somehow an option. Yes. Build it in."): the
  Cluster Hits Table is now `damage_resolution::CLUSTER_SHOTS` / `CLUSTER_HITS` (Core p.74), the same numbers.
- `FOE_CHOICE` ("nearest" was its only value): built into `forces.rs`.
- `ESCALATING_CYCLE_ON_ODD_TURNS` (bot set-up for the escalating-use stub): "on" turns are the odd turns,
  `equipment_systems::cycle_on`.
- Hidden from the Lab's Options tab, kept in `engine/defaults/config.json` as research knobs for `btsim --set`: every
  Gladiator, Legate and Hydra setting, `PRINCESS_GROUP`, and the stubs (the owner: "Group 6. Agreed"; "hide the stubs. Just
  include them in the 'We need to make this better' list"). The tab now lists 11 settings: the rules, deployment,
  `VERBOSE` and Princess's behavior sliders.

## Appendix: the old descriptions, word for word

A few were split mid-sentence across neighbouring settings when they were first copied out of the Python's
comments (for example `MANUAL_ROLLS` / `USE_TMM`, and `MOVE_ORDER`, which also carries `GLADIATOR_FIRE_ORDER`'s
words); they are kept as they stood.

- `_HERE` = `"/home/user/battletech-monte-carlo-sim"` (no description)
- `MECHSIM_DIR` = `"/home/user/battletech-monte-carlo-sim/mechsim"` (no description)
- `MANUAL_ROLLS` = `false`: debugging aid - prompts for each roll instead of
- `USE_TMM` = `true`: rolling randomly. Only sane with NUM_SIMULATIONS=1.
- `REPLAY_BATTLES` = `0`: Battle replays (2026-10-20, INTEGRATION__replay): battles 1..REPLAY_BATTLES of a run are each saved as a self-contained HTML page in REPLAY_DIR (relative = under the repo root) - a hex map to step through, both mechs' damage and heat, and the log of each step. 0 = none.
- `REPLAY_DIR` = `"replays"` (no description)
- `STATS` = `false`: Battle statistics (2026-11-06, INTEGRATION__stats): every battle keeps an event log (each shot and physical attack, each unit's state at every turn's end, deaths) and the batch writes one HTML report from them (INTEGRATION__stats_report) into STATS_DIR (relative = under the repo root). It only reads the battle, so results are identical on or off; the reference-battle checks and the benchmark switch it off.
- `STATS_DIR` = `"stats"` (no description)
- `SAVE_STATE_TURNS` = `[]`: Saved states (2026-11-03, INTEGRATION__saved_state): at the end of the turns listed, battles 1..SAVE_STATE_BATTLES of a run each write a file to SAVE_STATE_DIR holding everything needed to play on from there - the units, the board as it stands, the dice and the bots' memories. Load one with `python INTEGRATION__saved_state.py <file>` to play the rest of the battle. SAVE_STATE_TURNS: () = none; (3, 5) = after turns 3 and 5; "all" = every turn.
- `SAVE_STATE_BATTLES` = `1` (no description)
- `SAVE_STATE_DIR` = `"saved_states"` (no description)
- `SAVE_STATE_ROUND_TRIP` = `false`: Test switch (tests/check_reference_logs.py --round-trip): after EVERY turn the battle is saved, reloaded from the saved text, and played on from the reloaded copy. The log must match a battle that never stopped, byte for byte.
- `USE_FASTCORE` = `true`: Compiled hot loops (2026-11-03, trial): use the Rust module `fastcore` (built from fastcore/ with maturin) where it is installed. Speed only - the same answers as the Python; False (or not installed) = pure Python.
- `FASTCORE_PRICING` = `true`: With fastcore: let the Rust fire table price a missile / special weapon itself when the planner can describe it in numbers (fire_modes.Planner.price_spec), instead of asking the planner row by row (2026-11-06; same answers - FIRE_TABLE_VERIFY checks). False = the Rust calls the planner back.
- `FASTCORE_MOVEMENT` = `true`: With fastcore: the walking end states of a mover (ranged_combat._movement_options: the movement table, its states and their terrain PSRs) come from the Rust search (fastcore.PathBoard) on a board with terrain PSRs and no live hazards. 2026-11-06; same answers - tests/test_fastcore.py compares.
- `WEAPONS_CACHE_VERIFY` = `false`: Test switch (tests/test_fire_tables.py): every damage_resolution.get_weapons answer that comes from its cache is compared with a fresh scan of the mech's slots (2026-11-06).
- `FASTCORE_LOS` = `true`: With fastcore: the line of sight between two hexes (los_cache.pair_info's trace, Core pp.56-58) comes from the Rust copy (fastcore.LosBoard). 2026-11-06; same answers - tests/test_fastcore.py compares every pair.
- `FIRE_TABLE_VERIFY` = `false`: Test switch (tests/test_fire_tables.py): every weapon choice a shared fire table answers in movement scoring is recomputed from scratch and must match (slow); the tables are also kept from turn to turn, so the key must catch every change of state.
- `TIMING` = `false`: Where the time goes (2026-10-21, INTEGRATION__timing): TIMING prints a table of the time spent in each part of the turn after every batch (it only reads the clock - results don't change). PROFILE_FUNCTIONS = N also lists the N functions with the most time of their own (cProfile; about 2x slower). 0 = off.
- `PROFILE_FUNCTIONS` = `0` (no description)
- `PROMPT_FOR_MAP` = `false`: Ported from PATHFINDER__config.py. orchestrator._load_map() loads DEFAULT_BOARD_PATH (one board), or - with STITCH_MAPS - the boards named in STITCH_BOARDS laid out row-major in a STITCH_GRID_COLS x STITCH_GRID_ROWS grid (board_parser.stitch_boards; 2026-10-28, for company-size fights). PROMPT_FOR_MAP = True asks a person for the map at the start of a run (INTEGRATION__map_picker: one board or a stitched grid, from data/ and the data/maps.zip pack; Enter repeats last time's pick) and writes the answer into the settings below. Headless runs keep the configured map.
- `RENDER_TURN_STATIC` = `true`: Ported from PATHFINDER__config.py / MECHSIM__config.py. Not called from anywhere yet - useful for a single debug game, not a real Monte Carlo batch.
- `RENDER_TURN_GIF` = `true` (no description)
- `RENDER_MOVEMENT_HEATMAP` = `true` (no description)
- `HEATMAP_TEAM` = `"Red"` (no description)
- `HEATMAP_TURN` = `0` (no description)
- `GENERATE_LETHALITY_GRAPH` = `true` (no description)
- `LETHALITY_GRAPH_FIXED_DIMENSIONS` = `null` (no description)
- `SAVE_RUN_STATS` = `true` (no description)
- `CLUSTER_HITS_TABLE_COLUMNS` = `[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 2...`: COMPLEXITY FLAG: roll_2d6()'s bulk-numpy-cache + MANUAL_ROLLS + set_active_rng fallback chain has real reasoning behind it (perf history, seeding gotchas) - trimmed to essentials here per the 2-sentence rule; flagging that the full history lives in MECHSIM__config.py's old HELP tags if it's ever needed.
- `_CLUSTER_TABLE_ROWS` = `{"2": [1, 1, 1, 1, 1, 2, 2, 3, 3, 3, 4, 4, 4, 5, 5, 5, 5, 6, 6, 6, 7, 7, 7, 8...` (no description)
- `_LOOSE_RNG` = `null` (no description)
- `MTF_FILETYPES` = `[["MegaMek unit files", "*.mtf"], ["All files", "*.*"]]` (no description)
- `STUB_MISSION_KILL` = `"destroyed"`: A mission kill for the kill curve (INTEGRATION__kill_curve; 2026-10-29, the owner: "an immobile, weaponless torso with a leg on the ground is still dangerous, if it can spot ... the weight for spotting has not been evaluated yet"). An immobile 'Mech is already destroyed under the default rules (FIGHT_TO_THE_DEATH off). "destroyed"         - destroyed only: a 'Mech with no gun that can still move, kick or spot fights on. "no_ranged_weapons" - also once no ranged weapon is left that can fire (spotting worth nothing).
- `KILL_CURVE_GROUP` = `5`: The kill curve (INTEGRATION__kill_curve, 2026-10-29): the chance a 'Mech is mission-killed by N more points of damage from its current state, from a small Monte Carlo on the engine's damage code.
- `KILL_CURVE_TRIALS` = `100`: trials a curve (one side of one 'Mech in one damage state; cached)
- `KILL_CURVE_MAX_DAMAGE` = `200`: a trial stops here (more than a turn's fire on one 'Mech)
- `KILL_CURVE_WEIGHT` = `"output"`: What counts as a mission kill ("no longer able to support its teams combat operations", the owner 2026-10-29) is a STUB while spotting has no worth: see STUB_MISSION_KILL below. An enemy's worth in the fire director: "output" (its damage a turn, INTEGRATION__future_damage - the owner: "Expected damage output from the target / its vulnerability") or "none" (every kill alike).
- `KILL_CURVE_PROGRESS_WEIGHT` = `1.0`: Softening in the fire director (2026-10-29): what a share of a kill paid toward later turns is worth beside kill chance added this turn (mine / the damage the enemy still needs). 1 = a full kill's worth of softening counts as a kill now; near 0, only kills this turn count (a long shot that adds 1% on a hurt enemy then beats a full volley into a fresh one).
- `LEGATE_COHESION` = `false`: Herding (INTEGRATION__legate._Herd, 2026-10-29, the owner's shape): a spot an enemy can reach costs LEGATE_HERD_WEIGHT damage for each hex it lies beyond the support of every teammate that can see one of those enemies (support: the end of the teammate's medium bracket, long if it stands still); no teammate sees one: LEGATE_HERD_UNSEEN_GAP hexes. Placeholder weights; off by default (A/B 2026-10-29). Cohesion (INTEGRATION__legate._Cohesion, 2026-10-30, the owner: "Reward staying within a range braket of its allies, stronger at short, much weaker at long. And how many allies are in mutual support range."): for each teammate (where it will end), a spot inside its short / medium / long bracket (its best weapon for each) earns LEGATE_COHESION_REWARD[bracket], and one in mutual support range (within both units' support_range: medium, long when standing still) LEGATE_COHESION_MUTUAL more; damage points, taken off the damage the spot is expected to take; all times LEGATE_COHESION_SCALE. Placeholder weights.
- `LEGATE_COHESION_REWARD` = `{"short": 2.0, "medium": 1.0, "long": 0.25}` (no description)
- `LEGATE_COHESION_MUTUAL` = `1.0` (no description)
- `LEGATE_COHESION_SCALE` = `1.0` (no description)
- `LEGATE_COHESION_MAX_ALLIES` = `null`: Refinements (2026-10-30, after the first cohesion A/B balled the force up): only the LEGATE_COHESION_MAX_ALLIES best-rewarding teammates count (None = all), and with LEGATE_COHESION_THREATENED_ONLY a spot no enemy (at its estimated spot) can reach needs no support and counts as fully supported.
- `LEGATE_COHESION_THREATENED_ONLY` = `false` (no description)
- `LEGATE_COHESION_PAIRING` = `"ally"`: Whose brackets pair two units (2026-10-30, the owner: "A fire support unit in the back will feel like its out of position because its not in cohesion with a short ranged back stabber up front. The back stabber however will feel fine since it has covering fire."): "ally" - the teammate's brackets (does it cover me) and mutual support inside BOTH support ranges (the shorter pulls everyone in); "either" - the better covering of the two (whichever unit covers the other) and support inside EITHER support range.
- `LEGATE_HERDING` = `false`: 2 a hex changed half the battles but not the results (A/B 2026-10-29)
- `LEGATE_HERD_WEIGHT` = `2.0` (no description)
- `LEGATE_HERD_UNSEEN_GAP` = `6` (no description)
- `LEGATE_TEAM_VALUE` = `null`: The team's future damage in a Gladiator's move score (INTEGRATION__legate._TeamFire, 2026-10-29, the owner: "aware of the expected distribution of enemy fire ... how that distribution changed across its entire force, and the expected loss of future damage"): the enemy's fire this turn is distributed over the whole team with the mover at the spot being scored, and the score is dealt + the team's future damage - "sum" (each unit's life-left term, times its chance of living through the turn) or "product" (the owner's SUM(future damage) x SUM(future vulnerability), over the team's size); None = off (the mover's own term).
- `LEGATE_TEAM_FIRE_MODEL` = `"greedy"`: whom each enemy shoots: its most-hurt target not already doomed
- `LEGATE_TEAM_EXCHANGE` = `true`: The exchange (2026-10-29, the owner: "a valid tactic is to saturate them with targets while swarming them down ... 'some of us may die, but that's a sacrifice I'm willing to make'"): with a team value, also count the enemy's future damage our team's fire takes off the board this turn (our fire distributed by the same rule, each enemy's kill curve), times LEGATE_TEAM_EXCHANGE_WEIGHT - so a move is worth our team's future damage plus the enemy's we remove.
- `LEGATE_TEAM_EXCHANGE_WEIGHT` = `1.0` (no description)
- `PERIL` = `"off"`: PERIL (2026-11-07, the owner's peril heat map; INTEGRATION__peril): how Legate prices the damage a spot takes from the enemies OTHER than the mover's foe. "off" (default): each at the one spot Legate estimates it ends in (or its real spot once it has moved). "peak" / "mean": from the whole of where it COULD end (its movement footprint, line of sight and cover applied) - the most any one spot would deal there, or the average over its spots. PERIL_BLEND = the share the field takes, the point estimate the rest (1.0 = the field only). Placeholder weights; only with Legate on.
- `PERIL_BLEND` = `1.0` (no description)
- `STACK` = `false`: STACK (2026-11-07, the owner: stack the team's damage maps on a target's movement profile up to what kills it; INTEGRATION__stack): a candidate spot earns STACK_WEIGHT x the coverage it adds - the team's summed damage over each enemy's footprint, capped at that enemy's HP, averaged (STACK_QUANTILE None) or read at a low quantile - on top of the damage it deals. Only with Legate on. Placeholder weight; off by default.
- `STACK_WEIGHT` = `1.0` (no description)
- `STACK_QUANTILE` = `null` (no description)
- `MOVE_ORDER` = `"index"`: Gladiator's firing order within its side's selections (2026-10-29, the owner: "Big guns first followed by smaller guns. Its the same rule used on a mech, just applied to the entire formation."): "big_guns_first" (most expected damage at any enemy now declares first) or "roster" (list order). Which of a side's units takes its Movement Phase selection next (the owner, 2026-11-07: "how much does order matter at all"). "index" (default): Princess's move index, the higher first (forces.move_index). "random": a deterministic shuffle (seeded from the units' names and hexes, so it never touches the battle's dice). "reverse": the LOWEST index first. A test switch, for baseline_battery.py --move-order. "tiered" (the owner's design, 2026-11-07, INTEGRATION__tiers): for Gladiator units - stand-still units first (farthest first), then units whose movement footprint is outside the enemy's, then units that may be flanked, then units that cannot escape (slower first inside a tier); tiers 2 and 3 plan their two-ply against the highest-threat enemy that could flank them; applies when entering the battlefield too.
- `MOVEMENT_IF_THEN_STEPS` = `0`: "if_then": 0 = the climb (stop when an attempt scores no better, keep the one before); N > 0 = up to N attempts whatever they score, stopping early on a hex it already tried, then the best-scoring attempt (the owner, 2026-10-28: "run like 10 to 15 steps").
- `MOVEMENT_IF_THEN_NEIGHBOUR_CLIMB` = `true`: "if_then": True = after the back and forth, climb from the best attempt's hex to better neighbouring hexes by the two-ply score (the owner, 2026-10-28: "I like option 2"). IF/THEN isn't meant as a single 'Mech's default search (the owner, 2026-10-28): in multi-unit games it gives the threat vector of farther units, while stronger searches handle the immediate threats.
- `MOVEMENT_SHORT_LIST_GRID` = `false`: Short-Short (own search "short_list", 2026-10-27): True = the owner's grid search ("guess and follow") over the short-list hexes instead of scoring them all (the owner: "if short list hexes tend to be continuous ... a grid search prune on them would reduce the total that need to be checked").
- `MOVEMENT_GRID_SPIN` = `"clockwise"`: "grid": which of the two mirror-image 1-in-7 nets (2026-10-21, the owner's spin A/B). The range-3 net hexes are "2 hexes out, then 1 turning clockwise" or "... counter-clockwise".
- `MOVEMENT_OBJECTIVE` = `"lifetime"`: Which movement objective scores a spot (the owner, 2026-10-20 - an option to test): "ratio"    - dealt / (received + PSR cost + MOVEMENT_RATIO_EPSILON) (the owner, 2026-10-19) "lifetime" - dealt + (my HP left after this turn / the enemy's future damage per turn) x my future damage per turn: the damage this mech can expect to deal before it is destroyed. Fights when this turn's trade beats the trades it can expect later; a spot that gets it destroyed (or pushed off the board) keeps only its dealt. Future damage: INTEGRATION__future_damage. HP is armor + rear armor + MOVEMENT_STRUCTURE_WEIGHT x structure (the same units as dealt / received).
- `MOVEMENT_RATIO_EPSILON` = `0.001`: added to the denominator so no-return-fire spots don't divide by zero
- `MOVEMENT_SEARCH_STARTS` = `1`: "grid": how many of the best net hexes to follow uphill from
- `POOL_CLUSTER_DAMAGE` = `false`: Cluster damage pooling (the owner, 2026-10-20: "all cluster damage of a specific size is added up and then applied. So 2 LRM 20's that both rolled for 12 damage would do 5,5,5,5,4"). True: in a Ranged phase, every Cluster hit's damage from one attacker with the same grouping size (and damage type) is summed, then split into groupings. False: each attack's hits are grouped on their own (Core pp.74, 87 read per attack). Default False since 2026-10-21 (the owner: "Follow the rules, not my calls") - the rules as written.
- `CHARGES` = `true`: Charge attacks (Core p.78, INTEGRATION__charge, 2026-10-20): the mover may charge an enemy that has finished moving, when a charge in that movement mode beats the best ordinary attack and its score beats the normal pick.
- `DFA` = `true`: Death from above (Core pp.79-80, INTEGRATION__dfa, 2026-10-20): same decision.
- `CLUB_PICKUP` = `true`: Picking up clubs (Core p.79, INTEGRATION__clubs). ON since 2026-10-21 (the owner: "Clubs do not block weapons fire ... May as well have mechs pick them up if they have nothing better to do"): a mech that fires nothing in a Ranged phase picks up a club in its hex. Was off (2026-10-20). A smarter decision waits for the bot's future-capability planning (PROJECT_MAP Section 6, "Memo").
- `AIMED_SHOT_LOCATION` = `"Center Torso"`: Aimed shots at immobile targets (shut down / crew unconscious, Core p.70): the location every eligible weapon aims at, or None for no aimed shots. "Head" uses +3 instead of the -4 immobile modifier.
- `TSM_MIN_HEAT` = `9`: Triple-strength myomer is driven by min_heat (the owner): a TSM mech's min_heat is raised to at least this (TSM works at 9+ heat), and its max_heat to at least its min_heat.
- `AMS_HEAT_LIMIT` = `13`: Anti-Missile Systems (Core p.206, INTEGRATION__ams): an AMS engages the incoming missile hits it can, unless that would leave the mech's projected end-of-turn heat above max(its max_heat, AMS_HEAT_LIMIT). 13 = the last heat level with no shutdown roll (p.104). Matters mostly for laser AMS (7 heat IS / 5 Clan per engagement; a standard AMS makes 1).
- `CLUSTER_HITS_TABLE` = `"(the Core table, now damage_resolution::CLUSTER_HITS)"` (no description)
- `FOE_CHOICE` = `"nearest"`: Whom each bot plans its movement against (its "foe"; the other enemies are not modeled by the movement scoring - independent bots) and fires at. "nearest": the nearest enemy (a fire target must also be in sight). Section 6, 'Target choice'.
- `ESCALATING_CYCLE_ON_ODD_TURNS` = `true`: Radical heat sinks, MASC, supercharger: Escalating Failure systems, used on a 1-turn-on / 1-turn-off cycle (the owner). True = "on" turns are the odd turns (1, 3, 5...); False = even turns. (Since 2026-10-20 whether to use them is a stub - STUB_ESCALATING_USE below; "cycle" follows this setting.)
