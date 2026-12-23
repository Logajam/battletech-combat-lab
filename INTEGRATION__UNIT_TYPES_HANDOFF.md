# Handoff: building vehicles, then the other unit types (2026-12-22)

**For the Claude Code session that builds them.** The owner, 2026-12-22: "Time to start on vehicles", "write a detailed report that a Claude Code session can use to start building the additional units into the program."
Everything here was checked against `main` at `5f711a37`, the rules library at `36edb0c`, and MegaMek's data at `8100b7b6`. Line numbers are from that commit: search by name if one has moved.

**Three documents, one job each.** This one is the way in: how to work, where the code bends and breaks, the data, the traps. When they differ, this one is the newest.

| File | What it holds |
|---|---|
| `INTEGRATION__UNIT_TYPES_SPEC_1.md` ("the spec") | The first build, step by step: G0-G7 groundwork, T1-T12 tracked vehicles, S1-S6 sharing a hex, the page, the release, the browser limit |
| `INTEGRATION__UNIT_TYPES_PLAN.md` ("the plan") | All unit types: the owner's answers in his words (Sections 2, 15), which book wins (4), the design (5), each type (6), actions and their buttons (9), build order (10) |
| This file | Everything the two above do not say |

Contents: 1 the job; 2 how each step is judged; 3 setting up; 4 branches, checks, merging; 5 the design in the code; 6 what breaks first; 7 the unit files; 8 the steps, with what the spec leaves out;
9 how tough a tank is; 10 rules looked up; 11 traps; 12 after tracked vehicles; 13 when to stop and ask; 14 the first day.

---

## 1. The job

Build the spec, in its order: **G0 to G7, T1 to T12 (with the bots, Ta, and the page, Tb), S1 to S6, R.** Then the next unit type, one at a time (Section 12).

**What the owner has decided, and is not open:**

- Tracked vehicles first. One type at a time: each finished before the next starts.
- Every bot drives vehicles. Princess, CASPAR, Gladiator, Hydra and Duke get their reachable spots from the engine; BTTT walks its own.
- Two units a side in a hex comes before the first tank is published.
- Vehicles, and every other new type, stay out of buildings for now. Core's building rules for 'Mechs only are BUILT as an option that is off (`CORE_BUILDINGS`, `buildings.rs`; the owner, 2026-12-22: "works with mechs only, with other units not being able to enter buildings").
  A Core and TW mix for the other units is a design so far (`INTEGRATION__BUILDINGS_PLAN.md` Sections 5-9), not yours to build. What to do with a vehicle while the option is on: give it a `buildings::Limit` whose `entry` is -1 (`limit_of`; 0 would still let it into a civilian building), so no building lets it in, and pick
  its roof by weight class. A place inside a building is a label of its own ("0810i"; `hex_geometry.rs` `inside`): geometry takes the mark off (`ground`), "where does it stand" keeps it.
- The weapon grid's places, the smaller bases, the armor picture from above, one unit list with type buttons, Vehicle Effectiveness as an option that is off (spec Tb, Sa, T12).
- Rules order: "Core>Campaign>IntOps>StratOps>Tacops>Techmanual>Totalwarfare", "Core rules only cover mechs. Rules for other units still follow from TW and onward." Four places where TW beats Core are in the plan, Section 2, answer 3.
- Players know the rules. No rules help text in the game, only how to work the controls. An illegal action is greyed out, not explained.
- Every type meets the browser limit (spec Ra). It is never waved through.

**What must not change: a battle of 'Mechs only.** Same dice in the same order, same log, same saved bytes, same speed. This is the first thing to check at every step.

**Not in this job:** publishing the site and redeploying the relay (the owner's word each time), aerospace, trains, gun emplacements.

---

## 2. How each step is judged

The owner, 2026-12-22, on vehicle work: "Still has to pass checks.  Still need to review the log, and check to make sure the results match the expectations." So a green check run is a third of it. For every step of the spec:

1. **Before running anything, write down what should happen,** with numbers and pages: "Manticore, cruise 4, enters light woods one level up: 1 + 1 + 2 = 4 MP, so it can go no further this turn." Work it from the rules record, not from the code just written.
2. **Run it.** A cargo test for the case, then a real battle.
3. **Read the log of that battle, line by line, for the thing the step added.** `btsim ... --log 1 --out FILE` keeps the first battle's log in the file.
4. **Compare, and write both down.** A difference is a bug in the code or in the expectation: find out which, and say so.

Keep it in the step's Change Record entry as a small table: expected, seen, page. An expectation written after the run does not count.

Good expectations to write, one per step at least:

| Step | Example |
|---|---|
| T1 | A Scorpion's front (16 armor, 3 structure) takes 20 from the front: destroyed, one point left over, nothing moves to another location |
| T2 | The same tank on road and off, up one level, turned away from heavy woods and Depth 1 water |
| T4 | A turret weapon reaches all six sides once the turret turns; a front gun does not follow it |
| T5 | 36,000 rolls on each column land where 2D6 says (22 in 36 on the side struck from the front with a turret) |
| T6 | Two major hits in one phase: the -4 for an immobile target starts in the next phase, not for the second shooter |
| T7 | A crew stunned in turn 3 makes no attack in turn 4 and may only cruise; it is itself again in turn 5 |
| T11 | Our BV beside MegaMek's for each file, and the list of those that differ with the reason |

---

## 3. Setting up a session

```bash
rustup target add wasm32-unknown-unknown          # once a session, or the website checks are skipped with a NOTE that looks like a pass
# OUTSIDE this repo, so nothing of theirs is ever committed here:
git clone https://github.com/logajam/battletech-rules-index      # private: attach it with add_repo first
git clone --depth 1 https://github.com/MegaMek/mm-data           # unit files and pictures, about 1.7 GB on disk; pin 8100b7b6 in the pack tool
git clone --depth 1 https://github.com/MegaMek/megamek           # only to see how MegaMek reads a file or settles a gap
```

Read, in this order: `CLAUDE.md`; `INTEGRATION__PROJECT_MAP.md` "WHAT BATTLEROM IS" and Section 0; this file; the spec; the plan's Sections 2, 4, 5 and 6a.
Then the rules: `summary/total-warfare/combat-vehicles.yaml` is the fast read (records named `TW-CV-...`), `ground-movement.yaml` (`TW-GMOVE-...`), `combat-part3-physical-attacks.yaml` (`TW-PHYS-...`), and `combat-part1-a.yaml` (arcs, turrets, aimed shots).

**A rule comes from its record, never from memory, and its words never go into this repo:** cite the page, describe it in your own words. A record that says `known_gap` is a real gap: see how MegaMek does it, then ask only if that leaves a question.

---

## 4. Branches, checks, merging

- **Build on one branch of your own** (the session branch), and take `main` in often: other sessions merge into it. Look at open pull requests before touching a file that many use.
- **Merge each step into `main` when it is finished:** its checks pass and its results match what you expected (Section 2). There is no waiting for the 2026-12-25 release (the owner, 2026-12-22: "we're not protecting the release any more.  Much."). G steps show nothing; T and S steps
  merge with `VEHICLES` off. `main` may be published on any day, so a step that is not finished stays on your branch. Never carry the whole of stage 1 on one branch: small merges, each one working.
- **The building session worked in the same engine code** (movement cost, line of sight, damage to hexes, the option files: `buildings.rs`, `hex_geometry.rs`, `terrain_rules.rs`, `los.rs`, `domino.rs`, `movement_attacks.rs`, `orchestrator.rs`, `play_session.rs`, `play_questions.js`, `play_map.js`, `mapview.js`, `tabletop.js`). Take `main` in before you start each step and again before you merge, and keep edits in shared functions small. If both of you
  need the same function changed, look at what is on `main` first and build on that.
- **Checks run on the public repo** (`CLAUDE.md`, "Checks run on the PUBLIC repo"): copy the tree without the `PRIVATE_PATHS` of `tools/publish_public.py` to a branch there, let its checks pass, compare the two trees with `git ls-tree -r`, then merge the
  private pull request with a merge commit. Never wait on the private repo's own GitHub checks. Hold the full suite until a merge; run single checks while building.
- **Before a merge of game code:** `python tools/rules_cert.py --mine`, once (`CLAUDE.md`, "Certified rules"). Many of these steps touch code that certified 'Mech rules rest on. A 'Mech rule that still does the same gets `--stamp`. Never `--stamp all`, and it never holds up a merge.
- **Keepers:** read the entry before changing code one covers. A failing keeper is a question for the owner, never a test to loosen.
- **Names:** look a new global, query, action or preference up in `INTEGRATION__WIRING.md` first; regenerate it after. A new `BotSet` method goes into `bridge.rs` too, or the parity check misses it.
- **Write-up:** Change Record entries newest first, marked REVIEW PENDING; finished items out of the backlog; new wishes and bugs into the backlog only.
- **In repo text he is "the owner".** No names, no email addresses.
- **Never run `check_rust_reference.py --update` to make a 'Mech battle pass.** If one differs, the change is wrong. New battles with vehicles are added to `engine/reference/battles.txt` (spec R, step 1), beside the old ones.

---

## 5. The design, in the code

The plan's Section 5a stands: one `Vec<Mech>`, one struct, a `kind`, and questions instead of type checks. What the plan does not say, found by reading the code for this handoff:

### 5a. Put the vehicle's equipment in `crits`. Most of the engine then works by itself

Weapons, ammunition, ECM, C3, TAG, AMS, CASE and targeting computers are all found by walking `mech.crits`: `damage_resolution::get_weapons` (line 20), `attack_resolution::weapon_locations` (191), `ammo.rs` (212, 324, 378), `electronics.rs` (89, 535),
`fire_modes.rs` (475), and more. A vehicle has no critical slots, but nothing stops it from having the lists:

- `crits["Front" | "Right" | "Left" | "Rear" | "Turret" | "Front Turret" | "Body"]`, **one `Slot::Item` per piece of equipment**, no filler and no "Engine" or "Gyro" entries.
- "Body" is in `crits` and **not** in `locations`: nothing can hit it. So any code that takes a key from `crits` and indexes `locations` with it must be found and guarded. There are about 120 places that index a location map by a variable; `damage_resolution.rs` (31),
  `attack_resolution.rs` (12) and `physical_gear.rs` (11) have the most.
- `mtf_parser::build_crit_list` turns names into `Equipment` and is worth calling for one line at a time. Given a single line for a seven-slot gun it makes a one-slot item, which is what a vehicle wants. Check that nothing takes the short group for a damaged weapon (`slots_needed` is kept on the item).
- The vehicle's critical table then picks from these lists: "Weapon Destroyed" takes a weapon out of the list for the side that was hit.
- `Mech::bv_view` holds a second reading of the file for BV. Leave it empty for a vehicle; T11 has its own method.

### 5b. Places where today's design already fits

| Need | Already there |
|---|---|
| Which side is struck | `attack_resolution::side_by_relative_hexside` (117): one front hexside, two each side, one rear. Exactly the vehicle's |
| A turret on any of six sides | `arcs::Turret::Offset`, made for quad 'Mechs, with `turret_last_offset` for a lock |
| Damage that does not transfer | `damage_resolution::transfer_map` (124) answers None for a name it does not know |
| One level tall | `los_height` (134) through `mech_height(prone, superheavy)`: a prone 'Mech's answer |
| Movement by motive type | `terrain_rules::GroundLimit`, already handed to `step_cost` (177): the motive type goes in it. `terrain_cost` (82) takes only "superheavy" today and needs it too |
| Something at the end of each phase | `orchestrator::after_phase` (1587), called after movement, ranged, physical and heat: motive damage takes effect there |
| Being pushed into a full hex | `domino.rs` (`occupant`, `displace_into_occupied`, `push_out`) |
| Clearing a turret jam or a malfunction instead of firing | the Unjam row in the Weapons tab |

### 5c. New files

`unit_kind.rs` (the questions, G1), `blk_parser.rs` (G4), `vehicle_crits.rs` (T7), and `vehicle_tables.rs` for the hit, motive and critical tables, so that they are read and checked in one place. Each table cites its page.

### 5d. The questions file

`match` on `UnitKind` with no catch-all arm, so that the next kind added fails to compile until it has an answer. Never `if kind == Vehicle` at the place that needs to know: ask a question there. `mech_type` is a string today
("biped", "quad", "tripod", "quadvee") read in about 70 places: leave it to 'Mechs, and do not add
"vehicle" to it. Mind what those places do with a value they do not know: nearly all ask "is it a quad? a tripod?" and treat everything else as a biped. That is the same quiet wrong answer as in Section 6, so each needs the kind asked first.

---

## 6. What breaks first

A quick trial on 2026-12-22 (a throwaway copy, thrown away): a rough `.blk` reader, two Vedettes against a Manticore and a Griffin, each bot in turn. **The tanks loaded and deployed.** Then, in order:

1. `mech_state::is_destroyed` crashed at once for every bot: it looks up "Center Torso".
2. With that, `is_crippled` and the hit table answered for vehicles, Gladiator and Duke played one battle to its end without a crash.
3. Princess, CASPAR, Hydra and BTTT crashed in the Physical Attack Phase at `physical_gear.rs:158`: a kick at a tank looks for a leg.

The trial stopped there, at the owner's word. Nobody read those logs, no rule was right yet, and finishing without a crash proves nothing.

**Crashes: names looked up without asking.** All of them today:

| File and line | Looks up |
|---|---|
| `mech_state.rs` 1045, 1050, 1112, and the torso and limb loops below it | Center Torso, Head, side torsos |
| `mech_state.rs` 897, 912, 1032; `orchestrator.rs` 1231 | the crew named "pilot", "gunner" (give a vehicle's crew a "pilot", or answer first) |
| `physical.rs` 85, `physical_gear.rs` 158 | Head; the limb a blow lands on |
| `booby.rs` 62, `equipment_systems.rs` 707 | Center Torso |

**Worse than a crash: a wrong answer nobody hears.** A crash gets fixed. These play on:

| Where | What it says about a tank |
|---|---|
| `hit_location::lookup` (27) | any roll it does not know is Center Torso |
| `hit_location::table_for` (19) | the front table for the rear too. Right for a 'Mech; a vehicle's rear column swaps its two sides |
| `arcs.rs` `unavailable` (325) | a "left arm" weapon also fires forward. A tank's side weapon does not: it needs its own weapon class, not the arm's |
| `princess_fire::struck` (147) | an empty list, because no 'Mech location is found: so no kill chance and no criticals, ever |
| `princess::armor_bias` (194) | both sides equal: Princess never turns her good side |
| `hydra_gear::vital_places` | nothing on a tank is vital. It is the opposite: every location is |
| `bot_aimed_shots.rs`, `AIMED_SHOT_LOCATION` | aims at a torso, arm or leg |
| `bot_heat_equipment.rs` 181-189 | counts limbs and torsos to judge how hurt it is |
| `mech_state::is_superheavy` (130) | 105 tons or more is a superheavy 'Mech |
| `play_panels.js` `locOf` (428) | an unknown place on the weapon grid is CT |

Do G2 before T1, so these speak up. The files with the most 'Mech location names are `mech_state.rs` (38 lines), `hit_location.rs` (24), `physical.rs` (20), `bot_aimed_shots.rs` (16), `princess_fire.rs` (14) and `damage_resolution.rs` (13).

---

## 7. The unit files

**Scope: 552 files.** MegaMek has 572 tracked files (500 `Tank`, 62 `SupportTank`, 10 `LargeSupportTank`); 20 are over 100 tons or large and wait. (An earlier count of 562 in the spec was wrong.) Of the 552: 45 are Omni, 11 are trailers, 17 have
no cruising MP at all (mostly trailers: they must load and stand still, not be refused), 69 have a barrier rating, 20 have a sponson or pintle weapon.

**Format.** Blocks of `<tag>` ... `</tag>`, one value a line, blank values allowed (the Vedette's `<Model>` is empty). Story text (`capabilities`, `overview`, `deployment`, `history`) is most of the file: leave it out of the pack and say in the credits that it was left out.

| Tag | Meaning |
|---|---|
| `UnitType` | `Tank`, `SupportTank`, `LargeSupportTank` |
| `Name`, `Model`, `year`, `type`, `role`, `tonnage` | `type` carries the tech base ("IS Level 1") |
| `motion_type`, `cruiseMP` | flank is cruise x 1.5, rounded up |
| `armor` | 4, 5 or 6 numbers, in this order: Front, **Right**, Left, Rear, Turret, second turret. More than 6 means over 100 tons |
| `Front / Right / Left / Rear / Turret / Body Equipment` | one item a line |
| `Rear Turret Equipment`, `Front Turret Equipment` | files with two turrets. The rear one is the main turret |
| `engine_type` | 0 fusion, 1 ICE, 2 XL, 3 XXL, 4 light, 5 compact, 6 fuel cell, 7 fission, 8 none, 13 external |
| `armor_type` | 0 standard, 1 ferro-fibrous, 2 reactive, 3 reflective, 4 hardened, 5 light ferro, 6 heavy ferro, 7 patchwork, 16 ferro-lamellor, 22 vehicle stealth, 26 ballistic-reinforced, 43-51 support armor of barrier rating 2-10 |
| `barrating`, `internal_type`, `omni` | as named |

**Structure is not in the file:** a tenth of the tonnage, rounded up, in every location; Body has none (TM pp.98-99; MegaMek `Tank.autoSetInternal`).

**Marks on an equipment line,** taken off in this order: `:SIZE:n`, `:ShotsN#` (rounds in the lot), `:OMNI`, `(PT)` pintle, `(ST)` sponson, then a facing `(F)`, `(FL)`, `(FR)`, `(RL)`, `(RR)`, `(R)`. A name not found is tried again with "IS " or "Clan " in front.

**Names we do not know: 22, in 76 files.** The other 476 files resolve in full against `mechsim/equipment.json` (counted with a small script, not with the Rust lookup, which may know a few more).

| Name | Files | What to do |
|---|---|---|
| Armored Chassis | 34 | matters for support vehicles: TW p.207 |
| Advanced / Basic Fire Control | 25 / 13 | to-hit +0 / +1; none is +2 (TW p.206) |
| Tractor, Trailer chassis | 13, 6 | no effect until trailers |
| Environmental sealing | 10 | no effect on today's maps |
| Amphibious chassis | 2 | changes which water it may enter |
| Drone carrier control 5, escape pod 4, manipulator 4, mobile field base 2, snowmobile and ultra-light chassis 1 each | | look up; load with a note where it does nothing in play |
| Infantry-scale guns (6 kinds) | about 9 | leave the file out, with the reason, until infantry weapons exist |
| Torpedo ammunition | 6 | the launchers are known; add the lots |

**A file with something not modelled does not load, and says why.** The refusals are a list in the repo. `tools/build_web_lab.py` already leaves out units whose warnings mention unmodelled equipment (`UNMODELED`): give the `.blk` reader's warnings the same words.

**Where files enter the program** (each only knows `.mtf` today): `scenario::from_settings` (151), `setup::attach_mech_config` (44), `lab/src/catalog.rs` (`UNIT_PACK`, `ensure`, `index_units`; raise the list number in its signature or old caches stay),
`lab/src/describe.rs` (six calls of `parse_mtf`), `lab/src/main.rs` (429, 499), `wasm/src/lib.rs` (`scratch_id` ends in `.mtf`), `tools/build_web_lab.py` (101-106 `meks.zip`, 180-183 pictures), `custom_units.js`.
Make one function that looks at the text, not at the name, and picks the reader; call it at all of these.

**Pictures:** `data/images/units/mekset.txt`, the `vehicles` lines. 84 x 72, as now. All but about 20 vehicles have their own; `defaults/` has one per motive type.

---

## 8. The steps, with what the spec leaves out

Read each step in the spec; this adds the hooks and the answers. Rules records are named there.

### G. Groundwork

- **G0** `tools/stress_harness.py` has no switch for a mixed list yet (`MIXED` is a constant, arguments are read by hand in `main`). Measure the baseline before touching the engine: afterwards it cannot be measured again.
- **G1** A boxed `kind_data: Option<Box<...>>`, so that a 'Mech carries one empty pointer. `Mech` is copied often by the bots' look-ahead, so its size is speed: compare `tools/stress_harness.py` before and after.
- **G2** `combat::mode_to_amm` (14) panics on an unknown name today: that is already loud. `combat::direction_facing` (53) returns an error for the same hex: keep it, S4 needs it.
- **G6** `mech_json.rs`, `bridge.rs` `UNIT_FIELDS` (212, the fields that change during a battle), `history::unit_state`, `play_session::units_json` (739). A field that moves during a battle and is not in `UNIT_FIELDS` makes the parity check fail, which is the point of it.
- **G7** Off means a vehicle file is refused at every door in Section 7, not only hidden in the list.

### T. Tracked vehicles

- **T1** `apply_damage` (328): stop at the location, record the kill, no transfer line. The log line's words matter: `play_panels.js` `tabChunks` reads "N damage incoming to LOC (armor)" and "armor pts destroyed at" to draw the armor picture's damage outlines.
- **T2** Up or down one level costs 2 MP, not 1 (`step_cost` uses `ELEVATION_COST_PER_LEVEL`). A road lets it cross ground it is barred from, as long as it stays on the road (TW p.61). Light woods, rough and rubble +1. The extra MP for pavement is for a move that starts on it and never leaves it, so the search must know: put it in the search as a second budget, not as a correction afterwards.
  Modes stay "Walk" and "Run" inside the engine, and are shown as Cruise and Flank.
- **T3** (Left out since 2026-12-22 at the owner's word: the `SKIDDING` setting, off. Sideslips stay.) Driving rolls are only for skids and for driving through a building's hex, not for damage taken. Skid length is half the hexes moved so far, rounded up. Motive damage from it is rolled at once.
- **T4** The turret weapon's arc is the front arc turned with the turret. TAG and other body equipment that fires uses the front arc. Two turrets: the main (rear) one turns all round, the front one may not fire to the rear; a turret hit is then shared by a 1D6 (TO:AUE p.159). A sponson covers its side from
  dead ahead to dead behind, and does not jam (TO:AUE p.160).
- **T5** The column for the side struck is known before the roll. No turret: a turret result lands on the side struck. The stars and daggers on the table are two separate things: a possible critical, and a possible motive hit. The motive roll is made even when armor stops the shot.
- **T6** Each kind of driving penalty counts once, six at most in all, but the MP loss counts every time. No MP left is not the same as immobile: only the top result gives attackers the -4. Queue it and let `after_phase` apply it.
- **T7** Two ways in. (a) A starred location roll: one roll on that side's column. (b) Damage that reaches structure: one roll on the column, with no "8 or more" first, unlike a 'Mech. `check_critical` (455) must branch before its own roll, or the dice go wrong.
  "Weapon Destroyed" asks who chooses: a die decides between the player who was hit and the one who fired, so it is a question on the page, a stub that picks for a bot, and a new `BotSet` method.
  An ammunition hit counts all ammunition aboard. With CASE it goes to the rear armor and stuns the crew.
- **T9** No heat track, so no heat phase, and heat weapons do something else to it (Section 10; the flamers are still to look up).
- **T10** **The spec used to say a 'Mech may charge a vehicle. It may not** (TW p.148): only a vehicle charges a vehicle. A 'Mech may kick it at the same level, kick or stomp it in its own hex, land on it, and punch it **only from one level below it** (p.150: easy to read the wrong way round). Kick -2, punch +0.
  No piloting roll for the vehicle. A charge that hits also rolls motive damage at once. A few vehicles carry a physical weapon and may use it (p.144).
- **T11** The checking list needs MegaMek's own numbers for the 552 files: `tests/check_bv_megamek.py` tells how the 'Mech list was made.

### S. Sharing a hex

- **S1** `forces::unit_in_hex` (6) returns the first one it finds. Change its name when it returns a list, so that every caller fails to compile and gets looked at.
- **S2** Entering an enemy's hex ends the move. Next turn the unit may leave as usual.
- **S4** In one hex: no weapon attack. A 'Mech may kick or stomp a vehicle, and a prone 'Mech may punch one; the side struck is rolled at random (TW pp.147, 151). `attack_side` (140) and `direction_facing` need two different hexes, so ask the same-hex question first.

### Page

- `play_panels.js`: `LOC2` (426) and `locOf` (428) place weapons; the armor picture is `tabArmor` (627) with its sizes in `TAB_COLS` (580) and the crits tab's in `TAB_AREA` (693). (The plan says `TAB_CELLS`; no such name exists.) Give a vehicle its own drawing function; do not bend the 'Mech's.
- `play_questions.js` `torsoFacing` (1250) turns the picture: for a vehicle it returns the hull's facing, in 2D and in `tabletop.js`.
- `units_json` sends "sinks", "max_heat" and "heat_risks" for each unit: send nothing for a vehicle rather than zeros, and let the page leave the row out.

---

## 9. How tough a tank is

The owner, 2026-12-22: "The lighter bots will do as well as you'd expect.  The heavier bots will probably need a lesson in measuring the toughness of a tank." And on testing it: "I'd just have that measurement part be part of the claude code session." So it is a step of yours, **Ta-1, after T7** (before it, tanks do not die by the rules).

### 9a. Why today's figure is wrong

The planning bots price a unit's life as all its armor plus twice its structure, over every location (`effective_hp`). Armor on a 'Mech is nearly all used before it dies. A tank dies when **one** location is gone. By arithmetic alone (armor plus structure of the side struck, divided by the share of
hits that land there; 22 in 36 with a turret, 28 in 36 without), before criticals and motive damage shorten it further:

| Tank | What `effective_hp` says | Damage from the front until the front should be gone | From the side | From the rear |
|---|---|---|---|---|
| Vedette, 50 t | 146 | 41 | 38 | 41 |
| Manticore, 60 t | 236 | 79 | 64 | 52 |
| Demolisher (Mk. II), 80 t | 240 | 79 | 62 | 46 |
| LRM Carrier, 60 t | 96 | 23 | 23 | 23 |
| Scorpion, 25 t | 94 | 31 | 23 | 21 |

Three to five times too tough, and not by one factor: so a constant will not fix it. This is a sum, not a measurement.

**And it can be out of the fight while its armor is nearly whole.** Per hit from the side, 7 in 36 bring a critical roll. For a tracked vehicle the chance that one hit leaves it immobile is about 1 in 100 from the front, 3 in 100 from the rear, and 6 in 100 from the side, whatever the damage was. So many small hits
can stop a tank that one big hit would not. A 'Mech has nothing like it, so no bot looks for it.

An immobile tank still shoots, so it is not dead: it is a gun that cannot turn its hull, at -4 to hit. Do not price it as gone.

### 9b. Where each bot measures it

| Bot | Where | What assumes a 'Mech |
|---|---|---|
| Gladiator | `move_select::effective_hp` (532) in `lifetime`; `structure_weight::multipliers` (101) for what each weapon's damage is worth | the sum over all locations. `hit_spread` serves as it is, once `hit_location::once_pure` knows the vehicle table |
| Legate | `move_select::effective_hp` at `legate.rs` 159, 548, 757 | the same; 757 is its peril against toughness |
| Hydra | `life_of` (119), `full_life_of` (138), 988; `hydra_gear.rs` `aims` (195) and `vital_places` | the same, and "center torso, head, XL side torso" as the only places that kill. Its Forecast wears guns down with life: a tank keeps all its guns until it dies |
| Princess, CASPAR | `princess_fire::total_hp` (127), `struck` (147), `weapon_crits_and_kill` (180), `punch_through_mod` (407), `falling_damage` (444); `princess::armor_bias` (194); `princess_modern.rs` 419 (what a breach costs) | names of 'Mech locations; kills only by center torso and head; falls. MegaMek's own Princess has an answer for tanks: read it first (`FireControl`, `WeaponFireInfo`), since these two are ports |
| Duke, BTTT | nowhere | nothing to do |
| Shared | `orchestrator::effective_hp` (1610), a second copy of the same sum; `movement_attacks::displacement_worth` (167); `bridge.rs` 128; `scenario.rs` 345 | the life curve of the Lab's charts too: say what "life" means for a tank there |

### 9c. The work

1. **One function, `toughness(b, unit, side)`,** in `unit_kind.rs` or beside it. For a 'Mech it returns exactly today's figure (the reference battles prove it). For a vehicle, the damage still needed from that side until it is out. Two starting points, both from numbers already in the code:
   the smallest, over the locations, of (armor + structure) / (chance of being hit); and 1 / `structure_weight::vulnerability`, which comes out lower because it adds up every way to die. Then take off for criticals, for motive damage and for crew hits already taken.
2. **Measure before choosing.** Ten tanks, light to assault, with and without a turret. For each: one fixed attacker at a fixed range that cannot be hurt, each of front, side and rear, small groups (LRM 20) and one big hit (Gauss, AC/20). At least 200 battles a case, own seeds.
   Record the damage dealt and the turns taken until it is destroyed, and until it is immobile or disarmed. The same with five 'Mechs, so there is something to compare with.
3. **Put the prediction beside the result:** predicted damage to kill, real median, real spread; per bot, the turns it expects against the turns it takes. Write the expectations first (Section 2).
4. **Aim for the predictions within a quarter of the median, on the whole table, and in the right order** (a Demolisher after a Vedette, a side shot before a front shot). That number is a first setting, not the owner's: tell him what came out.
5. **Then the bots, one at a time,** each on the same seeds before and after, 20 battles a setting. Hydra and Gladiator use one number for a whole unit, not one for each side: start with the side the enemy can see, and say what was tried.
6. **What to watch for in play:** a bot that will not finish a tank with one side open; a bot that wastes a Gauss rifle on an immobile, disarmed one; a bot that parks its own tanks side-on.

Hydra's judgement is Hydra's own affair: a change there needs its reasons and its evidence against the alternatives (`INTEGRATION__HYDRA.md`), and must not be tuned to beat the other bots only.

---

## 10. Rules looked up

These were open in the spec. Read the record before building; this says where and which way it goes.

| Question | Answer | Where |
|---|---|---|
| A 'Mech and a vehicle in one hex | Kick or stomp yes, side at random. A prone 'Mech may punch it, side at random. A standing one may not, unless it is a level lower | TW pp.147, 151 |
| May a unit leave a hex it shares with an enemy? | Yes, next turn, as usual. Entering is what ends a move | TW pp.57-58 |
| May a 'Mech charge a vehicle? | No. A vehicle may charge 'Mechs and vehicles | TW p.148 (MegaMek agrees) |
| Death from above on a vehicle | Yes, on its front column | TW pp.149-150 |
| Heat added to a vehicle | Nothing happens; only heat trackers take it | TW p.113 |
| Inferno missiles | Each missile that hits: a roll on the critical column of the location, at -2 for a combat vehicle, unmodified for most support vehicles | TW pp.141-142 |
| Plasma rifle, plasma cannon | Extra dice of damage in groups of five | TW pp.139-140 |
| Taser, EMP mines | Their own rolls and lengths | TO:AUE pp.158, 177 |
| Armor-piercing ammunition | Always rolls on the critical column | TW pp.140, 192 |
| Hardened armor; armored motive; ferro-lamellor; vehicle stealth | -2 on criticals and +1 to driving; -2 on motive rolls; a hit reduced to nothing may still hurt the motive system; its own range modifiers | TO:AUE pp.91-95 |
| Two turrets; sponsons | See T4 | TO:AUE pp.159-160 |
| Aimed shots at a vehicle | Yes when it is immobile (the record on immobile targets names vehicles), and with a targeting computer when it is not. On its own location table: only a 'Mech's head has a special rule | `TW-CMB1-FIRING-AT-IMMOBILE-TARGETS`, `TW-CMB1-AIMED-SHOTS` p.110; p.143 |
| Pushed or falling down levels | A vehicle does not fall over: from two levels up it takes a tenth of its tonnage, times the levels plus one; into water it may not enter, it is destroyed | TW pp.151-152 |
| Pushed into a full hex | It dodges with a driving roll, or is moved on | TW pp.152-153 |
| Support vehicles | No, basic or advanced fire control: +2, +1, +0. A single hit bigger than the barrier rating brings a critical even through armor | TW pp.206-207 |
| Vehicle Effectiveness | No critical on a side 8, no motive roll on a 9, no direction modifier, motive type modifiers one lower | TO:AR p.105 |
| BV | Defence: armor x 2.5 (less by barrier rating), structure x 1.5, defensive gear, times 0.9 for tracked, times the movement factor. Offence: weapons, ammunition and half the tonnage, times the speed factor; the rear half counts half; no heat | TM pp.307-308; chassis changes TO:AUE p.193 |

Not looked up: what the flamers (heavy, vehicle, extended-range) and any heat weapon newer than TW do to a vehicle beyond the lines above, and whether the T3 collision rules (`TW-GMOVE-SKID-COLLISION-CASES` pp.63-64) leave anything unsaid when both units in a hex are vehicles.

---

## 11. Traps

1. **Dice order.** One new roll in a 'Mech's path changes every battle after it. New rolls go behind the kind question, never in front of it.
2. **Two copies of a thing.** `effective_hp` exists twice. The look-ahead (`once_pure`, `hit_spread`) and the real roll (`resolve_hit_location`) are separate code: change both, and test that they agree.
3. **A side called "rear".** For a 'Mech it means the front table and rear armor. A vehicle has a rear location with its own armor, and no `rear_armor` anywhere.
4. **Right before Left** in the armor numbers. A swap shows nowhere until someone counts pips: test it on a tank whose sides differ.
5. **"Unit" in a saved game.** Players' saves and replays from before this work must open. Test with a real old save, not with one written by the new code.
6. **An empty crew list.** "Pilot unconscious" is asked in many places. A vehicle's answer is no, and a killed crew is its own state.
7. **A trailer has no MP.** Movement code that divides by it, or a bot that must move, will find out.
8. **Certified code.** 'Mech rules pinned by tests sit in the same functions. Add a branch beside them; do not reshape them on the way.
9. **The page trusts the engine's words.** Several page parts read the log's text. Change a line's words and search `engine/lab/web` for them.
10. *(Settled: the joined branch went into `main` on 2026-12-23, so take `main`.)* **Buildings are on `main` since 2026-12-22, and they changed functions vehicles change too.** The two are already joined (2026-12-23): **take in branch `claude/buildings-on-vehicles`, not `main`.** It is the vehicle branch up to `bccbc767` with `main` merged in, every clash settled in favour of the vehicle code's shape; later vehicle
    commits merge on top (four did, three small clashes). What to know in it: `GroundLimit` has a `buildings` field, so write a limit as `GroundLimit { .., ..max_level_change(false, false) }`; a step ends at `Board::step_for(limit, from, to)`, which sends only 'Mechs inside; `mech_state::entry_limit` carries the building limit; `buildings::way_on` is
    the way onto the map; `buildings::goes_in` says who may enter; `roll_psrs_margin` and `roll_psrs_as` are one function underneath. A vehicle's charge now rolls for its sideslips on the way (CR-CHARGE-RUN).
    Found in the vehicle code while joining, left as they are: (a) `flight::start_move` runs before the route is searched, so a WiGE that takes off in a battle with fires or mines logs "path to ... not found" and walks none of its hexes; (b) a 'Mech whose charge pushes a tank out of a shared hex can end in that hex with another 'Mech;
    (c) the new `omni` key fails `cl1_setup` and `stage6_attach`, both in the checks list, and `to_munitions.rs` no longer compiles (`options_at` takes a `Frame`).
11. **The up and down arrows are shared.** Infantry on the floors of a building will use the VTOLs' arrows (the owner, 2026-12-22): build them as `INTEGRATION__BUILDINGS_PLAN.md` 5c says. Infantry's floors themselves are not your job yet.
12. **Do not widen the job.** Something wrong with 'Mechs found on the way goes into the backlog, unless it blocks a step.

---

## 12. After tracked vehicles

The order is in the plan, Section 10: wheeled, hover, VTOL (the up and down arrows), submarines and ships, WiGE, large support vehicles and trailers, battle armor, conventional infantry, carriers, ProtoMechs, QuadVees, LAMs. **One at a time.** For each:

1. Write its build spec first, as `INTEGRATION__UNIT_TYPES_SPEC_2.md` and so on, in the shape of the first: small steps, rules records, places in the code, "done when". The plan's Section 6 has the differences and pages, Section 9 the buttons, Section 14 the gaps in the library.
2. Put its open questions to the owner in one short list, each with a suggested answer, before building.
3. Build, judge each step as in Section 2, measure toughness as in Section 9 (a platoon's life is its troopers), meet the browser limit.
4. Report, and wait for his word before the next one is published.

**What to keep in mind now, so later types do not undo this work:** the questions file must be able to answer "no facing" (infantry), "how high" with a number that changes during a turn (VTOL, submarine), and "which mode" (QuadVee, LAM). The list in a hex (S1) will hold carried troops and swarming squads. An activation will one day be five
ProtoMechs. Do not build any of it now; do not write anything that says it can never be.

Wheeled and hover are small once tracked works: barred terrain and motive modifiers, and the sideslip. They can share a spec.

---

## 13. When to stop and ask

Decide by yourself, and say what you decided: names, file layout, which existing pattern to follow, wording, anything the book or MegaMek settles.

Ask the owner:

- A rule that the library leaves open and MegaMek does not settle, or where MegaMek and the book differ.
- A new button, screen or setting that the plan's Section 9 does not already give a home.
- A design choice of his that turns out not to work. Say why, and what you would do.
- The browser limit missed.
- Turning `VEHICLES` on, publishing, the relay.

One question at a time, short, with a suggested answer. Keep building what does not hang on it.

---

## 14. The first day

1. Set up (Section 3). Run the 'Mech reference battles once on an untouched tree, so that a later difference is yours and not the machine's.
2. G0: measure and write the baseline into the spec, Section Ra, with the machine used.
3. G1 with its tests, reference battles the same to the byte, speed the same.
4. G2, then G3.
5. G4 far enough to load the Vedette, the Manticore and the LRM Carrier (turret, turret with missiles, no turret), then all 552 with the list of refusals.
6. Tell the owner in a few plain sentences what stands and what is next.
