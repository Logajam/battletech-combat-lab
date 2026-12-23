# Build spec 1: the groundwork, tracked vehicles, and sharing a hex (2026-12-22)

**Status: ready to build. Nothing here is built yet. The owner gave the word on 2026-12-22 ("Time to start on vehicles"), Hydra is merged, and the build runs in a Claude Code session of his. That session starts at `INTEGRATION__UNIT_TYPES_HANDOFF.md`,
which adds the code hooks, the file format, the rules looked up, and how each step is judged. Each finished step merges into `main` with `VEHICLES` off; it does not wait for the 2026-12-25 release (his word, the same day).**
It turns stages 0, 1 and 4 of `INTEGRATION__UNIT_TYPES_PLAN.md` ("the plan") into steps small enough to build, test and merge one at a time. The owner's rulings are in the plan, Sections 2 and 15.
Read the plan's Sections 4 (which book wins), 5 (the design), 6a and 7a first. Rules are named by their record in the rules library (`TW-CV-...`) and page; read the record, never fill in from memory.

**What the player gets:** about 550 tracked vehicles (490 of the 500 combat vehicles, 62 small and medium support vehicles) to play, face, and hand to any bot, that share hexes with 'Mechs as TW has it.
**What must not change:** a battle of 'Mechs only. Same dice, same log, same saved bytes, same speed. The 68 reference battles are run at every step.

**Order:** G0 to G7, then T1 to T12, then S1 to S6, then R. G steps may merge as they finish, because nothing shows. T and S steps merge behind one switch (`VEHICLES`, off) so main always works; R turns it on.
The owner chose to have hex sharing in before the first tanks are published.

---

## G. Groundwork

| Step | Build | Where | Done when |
|---|---|---|---|
| G0 | Measure the browser baseline (Section Ra) and write it down; add the mixed list to the stress harness and the slowed-browser check | `tools/stress_harness.py`, `tests/` | the baseline table is filled in |
| G1 | `UnitKind` (BattleMech, Vehicle; more later), `motive`, and a boxed `kind_data` on `Mech`. One new file, `unit_kind.rs`, of small answers: `tracks_heat`, `can_fall`, `can_twist` (none, one side, all round), `height`, `stack_class`, `can_punch_kick`, `has_pilot_rolls`, `locations`. `match` with no catch-all | `mech_state.rs`, new `unit_kind.rs` | 'Mechs answer as today; reference battles the same to the byte |
| G2 | No quiet 'Mech answers: hit location falling back to Center Torso, an odd facing read as front, an unknown movement name | `hit_location.rs`, `arcs.rs`, `combat::mode_to_amm` | each returns an error naming the unit; a test feeds each a made-up value |
| G3 | "105 tons or more is a superheavy" asks the kind first | `is_superheavy` and its callers (`los.rs`, `water.rs`, `move_attacks.rs`, `gladiator.rs`) | superheavy 'Mech tests pass; a 120-ton vehicle is not a superheavy 'Mech |
| G4 | A `.blk` reader: name, tons, motive, cruise MP, engine, armor by side, equipment by side, turrets, sponsons, omni, trooper space. Unknown equipment means the file does not load, with the reason | new `blk_parser.rs`, beside `mtf_parser.rs` | all 552 tracked files in scope load, or stand in a written list with a reason |
| G5 | The unit pack and pictures. Pack: tracked files only, story text left out, MegaMek's licence header kept. Pictures from the `vehicles` lines of `mekset.txt` | `lab/src/catalog.rs` (`UNIT_PACK`), `tools/make_mechsprites_all.py`, `spritemap.js` | every tracked unit has a picture or is listed; credits name MegaMek for both; the download limit is met |
| G6 | New fields are saved only when they are not the 'Mech default | `mech_json.rs`, `bridge.rs`, `history.rs`, `play_session.rs` | an old save opens and finishes; a vehicle save round-trips |
| G7 | The `VEHICLES` switch, off | `defaults/config.json` | off: the unit list, the page and the bots show no trace (since 2026-12-23 but for its own option, "Combined Arms") |

---

## T. Tracked vehicles

| Step | Build | Rules | Where |
|---|---|---|---|
| T1 | **Body:** Front, Left, Right, Rear, Turret; a second turret and sponsons where the file has them. One hit location gone is the vehicle gone; nothing transfers | `TW-CMB2-DESTROYED-OTHER-UNITS` p.128 | `damage_resolution.rs`, `is_destroyed` |
| T2 | **Movement:** Cruise and Flank; one level a hex; no water deeper than 0, no heavy woods; pavement bonus; no backing up at flank speed; never prone, never jumps (the few with jets do) | `TW-GMOVE-*` pp.48-53, 61 | `terrain_rules::step_cost`, `GroundLimit`, `pathfinder.rs`, `mode_to_amm` |
| T3 | **LEFT OUT (the owner, 2026-12-22: "leave out skidding on roads. Side slips for hovercraft, wige's and vtols is ok."): the `SKIDDING` setting, off.** Skids: a driving roll after a turn at flank speed; a failed one also rolls motive damage | `TW-GMOVE-SKID*` pp.62-66, `TW-CV-MOVEMENT` p.192 | `piloting_rolls.rs`, `step_walk.rs`; the hazard box |
| T4 | **Arcs and turret:** front weapons front only, side weapons side only, turret three hexsides wide and free to turn all round. Declared with the attack, back to front in the End Phase. Turns toward the planned target by itself; the six arrows overrule it | `TW-CMB1-TORSO-TWIST-TURRET-ROTATION` pp.98-99, `TW-CV-COMBAT-GENERAL` p.192, arcs p.105 | `arcs.rs` (`Turret` exists), `play_questions.js` `drawTwistArrows`, `planStance` |
| T5 | **Being hit:** one front hexside, two a side, one rear; the vehicle hit table; a turret hit with no turret strikes the side attacked. No partial cover (the owner's exception a), 1 level tall | `TW-CV-GROUND-ATTACK-DIRECTION`, `-HIT-LOCATION`, `-HIT-LOCATION-TABLE` pp.192-193 | `hit_location.rs`, `los.rs` |
| T6 | **Motive damage:** rolled when the hit table says so; takes effect at the end of the phase; four steps to immobile | `TW-CV-MOTIVE-SYSTEM-DAMAGE-TABLE` p.193 | end-of-phase queue in `orchestrator.rs` |
| T7 | **Criticals and crew:** one table with a column a side; a result that cannot apply moves down the column; driver, commander, stunned, killed; turret jam and lock; stabilizer; malfunction. A killed crew leaves the vehicle on the map, immobile, counted as destroyed | `TW-CV-GROUND-CRIT*`, `TW-CV-CRIT-*` pp.193-196 | new `vehicle_crits.rs`, called from `check_critical` |
| T8 | **Repairs:** clear one jam or one malfunction instead of firing | `TW-CV-CRIT-TURRET-JAM`, `-WEAPON-MALFUNCTION` p.195 | the present Unjam row in the Weapons tab |
| T9 | **Heat and fire:** no heat track; infernos, plasma and flamers do their vehicle effect | TW pp.141-142, 158 | `heat.rs` skips; `heat_weapons` |
| T10 | **Physical attacks:** vehicles only charge. A 'Mech kicks a vehicle at its level, stomps one in its own hex, punches one only when the 'Mech stands a level lower than the vehicle, or lands on it. It may not charge one (p.148; corrected 2026-12-22) | `TW-PHYS-UNIT-TYPE-LIMITS`, `-KICK`, `-DIFFERENT-LEVELS`, `-CHARGE`, `-DFA` pp.144-151 | `physical.rs`, `move_attacks.rs` |
| T11 | **BV:** the vehicle method, crew skills | `TM-BV1-VEHICLE-*` pp.307-309 | `battle_value.rs`; `check_bv_megamek.py` gets a tracked list |
| T12 | **Option "Vehicle Effectiveness", off by default:** fewer motive rolls, no direction modifier, smaller type modifiers | `TOAR-OCMB-VEH-EFFECTIVENESS`, TO:AR p.105 | Options tab, beside floating criticals; T5 and T6 read it |

### Ta. The bots (with T2 to T7)

- One `toughness(unit, side)` beside `effective_hp`, answered by kind. 'Mech: today's figure, untouched. Vehicle: the damage each side can take before the vehicle dies, weighed by the chance of each side being
  hit from there, cut down for motive damage and crew hits already taken.
- Callers: `orchestrator::effective_hp`, `move_select::effective_hp`, `hydra.rs` (its own variant), `princess_fire::total_hp` and its kill estimate (which walks 'Mech locations by name).
- Reachable spots need nothing for Princess, CASPAR, Gladiator, Hydra and Duke (`move_options.rs`). BTTT walks its own steps: give it the tracked costs and skip its leg, gyro and stand-up code.
- All: no stand up, no heat limit, turret in place of a twist, a killed-crew vehicle is not a target worth shooting.
- **Test:** each of the six plays 100 battles with tanks on both sides, and 100 'Mechs against tanks, with no error and no unit frozen in place. Win rates are written down, not judged.

### Tb. The page

- **Unit list:** one list, type buttons on top ('Mechs, Vehicles; more later), opening on 'Mechs. The "sinks" column is empty for a vehicle. Search, class and BV filters work across types.
- **Names:** Cruise / Flank in the MP widget, "Driving" for the second skill, "crew" for MechWarrior in the log and in Results.
- **Picture:** keeps the direction of the hull. A turned turret shows as the amber arrow a twisted torso has now, drawn from `u.twist` with any of six values. (`torsoFacing` must return the hull for a vehicle, in
  `play_map.js` and `tabletop.js`.) 3D: the flat picture on a base one level tall, as a prone 'Mech has now.
- **Armor tab:** the vehicle from above, front at the top: armor and structure dots for front, sides, rear, turret. Under it a line each for motive, crew, sensors, stabilizers, turret and engine, only when hurt.
- **Tags on the map**, like PRONE and OFF: IMMOBILE, STUNNED, CREW KILLED.
- **The weapon grid** (the owner, 2026-12-22): "Front is left torso, turret is right torso, Left and right side are arms, Rear is the CT location." Checked against the 500 files, and it is the right layout:
  413 have a turret, and the commonest tank by far (185) has only front and turret weapons, so they stand either side of the target and leave it clear. In `LOC2`:

  | Vehicle | Place on the grid | Most weapons on one tank |
  |---|---|---|
  | Left side, left sponson | LA, far left | 4 |
  | Front | LT, left of the target | 10 (SRM Carrier) |
  | Turret | RT, right of the target | 13 (Behemoth II) |
  | Right side, right sponson | RA, far right | 4 |
  | Rear | CT, under the target | 6 |
  | Second (rear) turret, 8 tanks | RL, under the turret column | 4 |

  Two additions. (1) A small "FRONT" and "TURRET" over those two columns: on a 'Mech the place says which part it is, on a tank it would not. (2) A column too tall for the clear area splits in two, outward, so the
  13-weapon turret never runs off a phone.

---

## S. Sharing a hex

**Rules:** `TW-GMOVE-STACKING` pp.57-59, `TW-PHYS-UNIT-DISPLACEMENT` and `-DOMINO-EFFECT` pp.151-152, `TW-CMB1-WEAPON-FIRING-GENERAL` p.103. Two units a side at the end of each Movement Phase, four in all, one 'Mech at most.
Battles of 'Mechs alone keep today's rule.

| Step | Build | Where |
|---|---|---|
| S1 | "Who is in this hex" answers with a list. Every caller says which one it means | `forces::unit_in_hex`, `occupied_labels` |
| S2 | Moving: through friends freely; into an enemy's hex, which ends the move; no end over the limit | `blocked_xy`, `pathfinder.rs`, `move_options.rs`; a full hex is not lit |
| S3 | Being pushed into a full hex: the domino effect, where a vehicle is displaced and does not fall | `domino.rs` |
| S4 | No weapon attack at a unit in the same hex (p.103). Physical attacks there: read the records first; they are the gap below | the eight same-hex refusals the plan lists (A3) |
| S5 | **The bases** (below) | `play_map.js` `drawUnits`, `unitCircles`, `placeCard`; `tabletop.js` units |
| S6 | Picking: a tap steps through the units in the hex, a press and hold lists them; the Hex tab's "Pick one" and the unit strip still work. Same for a target | `play_map.js` tap, `play_panels.js` Hex tab |

### Sa. The bases

The owner, 2026-12-22: "Unit bases shrink when multiple units are in a hex.(Maintain their height) Mech hexes should remain bigger, but space for 3 additional hex bases is required." The demo he remembers is the
**BattleROM Play Mockup** of 2026-11-21 (`reference_art/battlerom_ui/battlerom_play_mockup.html`, `slotsFor`): a large token and up to three small ones. It used circles, two of which overlapped the large one a
little; the game has never had it. With hex bases it fits exactly:

- **A base two thirds of the hex, pushed into one corner, leaves room for three bases one third of the hex in the three corners opposite.** They touch and do not overlap. Draw each at 94% for a gap.
- Centres, in hex radii from the middle, for a flat-topped hex: large (-1/3, 0); small (2/3, 0), (1/3, 0.577), (1/3, -0.577).
- The 'Mech always has the large place. Two or three units and no 'Mech: half-size bases in alternate corners, centres half a radius out. Four and no 'Mech: the heaviest takes the large place.
- **Height never changes:** a 'Mech's base stays two levels tall in 3D, a vehicle's one.
- A unit alone in its hex looks exactly as now. Bases glide to their new places when someone enters or leaves.
- The corner is the same all over the map, so the eye learns it. Facing triangles, turret arrows, tags and tick marks shrink with the base; placards do not.
- A small base is too small to tap on a zoomed-out phone, so S6 does the picking and does not ask for a precise tap.
- ProtoMechs later use the half-size base when alone (the plan, 6h).

**Test:** pictures of 1, 2, 3 and 4 units in a hex, 2D and 3D, phone and PC, beside arrows and placards; no two bases overlap (a geometry check, not by eye).

---

## R. Release

1. The whole public check run on the public repo, with a new reference battle: tracked vehicles and 'Mechs on both sides, one map, sharing hexes.
2. Two seats online finish a mixed battle with the same state; a rejoin in the middle of it.
3. **The browser limit is met** (below).
4. `VEHICLES` on. **The experimental site first, for the owner to play; battlerom.com when he says so.** That needs the move to the BattleROM repo (`INTEGRATION__BATTLEROM_DOMAIN.md`, "Later: the stable repo"): the old
   Combat Lab address, https://logajam.github.io/battletech-combat-lab/, becomes the experimental site again. Until the move it is the same site as battlerom.com.
5. The Manual gets the new controls only, no rules.

### Ra. The browser limit

The owner, 2026-12-22: "Add the limit". Every unit type passes it before it is published, this one and each later one. A type over the limit is fixed first, or the owner raises the number; it is never waved through.

**The baseline** is measured once, just before G1, on that day's main, and written here with the machine used. Each check runs old and new builds on the same machine, one after the other, median of five.

| What | Limit | Measured with |
|---|---|---|
| First download, as sent (program, unit pack, unit list) | at most 15% more for one type; at most 50% more than the baseline for all types together | `tools/build_web_lab.py`, which prints the sizes |
| A battle of 'Mechs only: time | at most 3% more than the baseline (the noise of a run) | `tools/stress_harness.py 12 16 24` |
| A battle of 'Mechs only: peak memory | at most 5% more than the baseline | the same |
| A mixed battle beside a 'Mech battle with as many units a side: time and memory | at most 1.25 times; 1.5 times for types that fly or dive | the same, with a mixed list (a new switch) |
| In a browser slowed to a phone's pace: the longest wait for one bot unit's move, twelve a side, mixed | at most 1.25 times the 'Mech battle's; 1.5 for types that fly or dive | a new check beside `tests/check_web_perf.py`, processor slowed four times |
| Map frames in the same battle: the slowest 1% | no worse than 1.25 times the 'Mech battle's | the page's own performance recorder |

- **Where it stands now** (2026-12-22, from the Change Record; Gladiator, 32x17 map, two turns): 16 a side 2.5 s and 92 MB, 24 a side 5.4 s and 111 MB. The program is about 7 MB before the web server packs it.
- Pictures are outside the download limit: the page fetches one only when a unit in the battle needs it.
- The numbers are a first setting, picked before anything is built. The owner's own phone has the last word at step 4.

---

## Gaps to look up before the step

**All four answered, 2026-12-22, with pages: the handoff, Section 10.** In short: a 'Mech may kick or stomp a vehicle in its own hex, side at random (S4); a unit that shares a hex with an enemy may leave next turn as usual (S2); heat added to a vehicle does nothing, and
infernos, plasma and tasers have their own vehicle effect (T9); two turrets and sponsons are described in words in TO:AUE pp.159-160 (T4; 20 files in scope have a sponson or pintle weapon).

## Left for later, on purpose

Tracked vehicles over 100 tons (10; six sides, TO:AUE 210), large support vehicles (10), troops aboard (56 tanks have the space), trailers (24 tanks have a hitch), minefields beyond what 'Mechs have now, and buildings that can be entered (put off by
the owner, 2026-12-22): a vehicle treats a building as a 'Mech does with `CORE_BUILDINGS` off, solid, blocking sight, with a roof it can stand on where the levels let it on (later: `INTEGRATION__BUILDINGS_PLAN.md`).
