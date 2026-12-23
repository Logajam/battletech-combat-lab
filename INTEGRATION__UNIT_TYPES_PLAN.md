# Plan: vehicles, infantry, ProtoMechs, QuadVees and LAMs in BattleROM (2026-12-22)

**Status: a plan. Nothing here is built. The build of tracked vehicles was given the word on 2026-12-22: start at `INTEGRATION__UNIT_TYPES_HANDOFF.md`.** Asked for by the owner, 2026-12-22: plan every
other ground unit type "Including all motive types", say "What rules are the same, what is different, where do those differences hook into
the existing program", find MegaMek's unit and sprite files, and list the questions that need his input and "Actions/choices created by the
new units which will need to find homes".

Read from: this repo at `b5361f6`; the rules library's page-cited summaries (never the books' own words); MegaMek `4a420bd` and its data
repo `mm-data` `8100b7b6`. Nothing was built or run except file counts. Books: Core (Core Rulebook), IO (Interstellar Operations: Alternate
Eras), TO:AR / TO:AUE (Tactical Operations), TM (TechManual), TW (Total Warfare).

Contents: 1 the plan in short; 2 the owner's answers; 3 files; 4 which book wins; 5 the five hidden assumptions; 6 each unit type; 7 what cuts across
all of them; 8 the up / down arrows; 9 new actions and their homes; 10 build order; 11 risks; 12 tests; 13 assumed without asking; 14 gaps; 15 the first build spec's questions; 16 buildings, Core beside TW.

---

## 1. The plan in short

- **Everything needed is in MegaMek's data.** 4,765 vehicles, infantry, battle armor and ProtoMech files, with pictures for nearly all. There is
  no ready-made zip in its repo (MegaMek packs one at release), so we pack our own. LAMs and QuadVees are already in `data/meks.zip`, only refused.
- **The engine's trouble is not rules, it is five assumptions** (Section 5): every unit is a 'Mech; a place is a hex and a facing; one unit to a hex;
  one unit is one activation; and an unknown case quietly falls back to a 'Mech answer.
- **Build order (the owner, 2026-12-22: tracked first, one type at a time, each published when done):** groundwork, tracked, wheeled, hover, several units in a hex,
  VTOLs with the arrows, ships and submarines, WiGE, large support vehicles and trailers, battle armor, conventional infantry, carriers, ProtoMechs, QuadVees, LAMs, with buildings on
  their own track. Each stage ends with a game that works and 'Mech battles unchanged to the byte.
- **First: tracked vehicles.** 500 combat vehicles for the least new state: no elevation, no carrying, one unit, one activation.
- **Riskiest:** elevation in the movement search, and infantry sharing a hex with the enemy.
- **The owner's up / down arrows work as he drew them**, on the right of the hex (Section 8).
- **74 new actions or choices** (Section 9): 31 already have a control, 32 are a new button on a pattern we have, 11 are new. The menu gains
  nothing. The crowded spots are a full hex and the unit strip.

---

## 2. The owner's answers (2026-12-22)

All 14 questions are answered, in the owner's words. Nothing is open.

1. **First type:** "If you mean which first, Tracked.  If you mean which ones, don't forget WiGE and VTOL, and naval and submarine." So tracked first, and every motive type is in.
2. **Shipping:** "We'll do one at a time." Each type is published when it is finished.
3. **Core's shared rules for every unit** (line of sight, terrain modifiers, secondary targets): "Yes.  Unless TW has a specific per unit exception, then ask." Four exceptions were found and asked; the owner,
   2026-12-22: "Use all four". **So TW wins in these four:**

   | # | TW's exception | Page | Core's shared rule would say |
   |---|---|---|---|
   | a | Only a standing 'Mech ever gets partial cover: never a vehicle, infantry or a ProtoMech | TW 102-103, 107 | cover for any unit behind a one-level rise (p.66), if "'Mech" is read as any unit |
   | b | Surface ships and submerged units can see and attack each other through the surface; other units above the water cannot | TW 102, 108 | no attack crosses the water line (p.62) |
   | c | A VTOL in flight gets no woods modifier for the hex it is over, unless it is following a road below the treetops | TW 196 | +1 or +2 for a target in a woods hex (p.66) |
   | d | A large support vehicle pays nothing for extra targets | TW 206 | +1 for each secondary target (p.64) |

   A WiGE one level up does get its own woods hex (TW 199), so it needs no exception. Not clashes, so not asked: battle armor's flat +1 for extra targets (TW 219, the same as Core); one target for a platoon and no attacker movement modifier for infantry
   (TW 106, 108, 214), which are rules of the unit itself; three primary targets for a QuadVee with a gunner, which is IO's (p.133) and IO outranks both here.
4. **LAMs:** "Yes." 'Mech and AirMech modes now; Fighter mode, and what the 2 bimodal LAMs could do with it, waits for aerospace.
5. **Bots:** "Most bots should be able to use vehicles.  Its a case of the bot knowing what positions can be moved to, and how to evaluate the units toughness." Checked in the code, and right: see Section 7a.
   The first draft said that asking for every bot doubles each stage. That was wrong for vehicles.
6. **Buildings:** "Yes.  Though setting up buildings may be in order soonish." Later that day, after seeing the two rule sets: "we'll kick the can down the road and not
   include buildings that can be entered yet." So every new type treats a building as 'Mechs do today: solid, blocks sight, the roof can be stood on. Section 16 waits.
   REOPENED the same day for 'Mechs: Core's building rules are built as an option, off by default, and a Core and TW hybrid for the other units is designed: `INTEGRATION__BUILDINGS_PLAN.md`.
7. **Left out:** "Trains would require tracks, gun emplacements buildings, airships and fixed wing need aerospace rules.  Trailers and beast infantry are in scope." So out until their ground exists: trains
   (8 files), gun emplacements (1,035), airships and fixed-wing (9). In: trailers (23 files) and beast infantry (100).
8. **Arrows:** "Yes to all 3.  Limit the hold climb rate to something a human can react to." The elevation number between them, holding one keeps climbing at a speed a person can stop on, the route climbs by
   itself where it must. Always on the right. Section 8.
9. **Water notes:** "Nope.  Last i checked water exists and has rules, but submarine movement was the missing piece.  VTOL movement solves that." So submarines and 'Mech UMUs (T17) use the VTOL's
   elevation and arrows, counted downward, and T17 no longer waits.
10. **Full hexes:** "Yes." Tap steps through the units, press and hold lists them.
11. **ProtoMechs:** "5 half sized hex bases per chip/activation.  Will need a team configuration setting to allow those numbers to be adjusted.  Default is 5 to 1 though." Section 6h.
12. **Convert:** "Inspector based additional action." It joins "In this hex you can also" on the inspector's Hex tab.
13. **Boarding and unloading:** "Yes." Buttons beside the carrier on the map, Load above Unload when both are there. Section 9e has his later words on the context buttons.
14. **A-Pods and B-Pods:** "Core rules are useless here.  Based on the TW rules, make them an active weapon that attacks all enemy infantry in the hex.  They have the the property of moving that attacking unit
    ahead of infantry in the log, and having that specific attack being applied before an infantry attack swarms or whatnot." Section 6k. Later the same day he set A-Pods apart: a default
    "Armed" mode in the Weapons tab, going off automatically. Nothing is asked during the other side's turn any more.

---

## 3. Files: what we have, what MegaMek has

### 3a. In this repo now

- `data/meks.zip`: 4,434 entries, 'Mechs only. The 23 LAMs and 13 QuadVees are in it; `mtf_parser::determine_mech_type` refuses them.
- `engine/lab/web/sprites/`: 3,448 'Mech pictures, listed by `spritemap.js`, made by `tools/make_mechsprites_all.py` from MegaMek's `mekset.txt`.
- No vehicle, infantry, battle armor or ProtoMech file or picture.

### 3b. MegaMek's data repo (`github.com/MegaMek/mm-data`)

Unit files, `data/mekfiles/`:

| Folder | Units | Size on disk | Without the story text, compressed as one file |
|---|---|---|---|
| `vehicles` | 1,453 | 13 MB | 158 KB |
| `infantry` | 2,038 | 8.3 MB | 95 KB |
| `battlearmor` | 1,188 | 9.9 MB | 81 KB |
| `protomeks` | 86 | 0.8 MB | 8 KB |
| `ge` (gun emplacements) | 1,035 | 4.4 MB | later |

Motive types, all present:

| Kind | Counts |
|---|---|
| Combat vehicles | tracked 500, hover 300, wheeled 244, VTOL 131, WiGE 22, submarine 10, naval 5, hydrofoil 5 |
| Support vehicles | wheeled 70, tracked 72, hover 28, VTOL 24, WiGE 14, rail 8, submarine 5, naval 4, hydrofoil 2, fixed-wing 9 |
| Battle armor | jump 612, ground 553, VTOL 13, UMU 10 |
| Conventional infantry | tracked 450, wheeled 415, motorized 405, foot 333, jump 187, hover 141, beast 100, SCUBA 2, submarine 2, microlite 2, microcopter 1 |
| ProtoMechs | biped 78, quad 5, glider 3 |

Pictures, `data/images/units/` (84 x 72 PNG, the size we use):

| Kind | Pictures these units use | Size | Units with no picture of their own |
|---|---|---|---|
| Vehicles | 1,057 | 2.1 MB | 20, mostly trailers and trains |
| Infantry | 120 | 0.1 MB | 121; MegaMek's default picture serves |
| Battle armor | 496 | 0.9 MB | 7 |
| ProtoMechs | 71 | 0.1 MB | 0 |

LAMs have separate pictures for 'Mech, AirMech and Fighter; QuadVees have a vehicle picture. `defaults/` has a default for every motive type.
Wreck pictures exist too (190).

**No unit zip in the repo:** MegaMek's build makes one from the loose files. We make our own, with a tool beside `make_mechsprites_all.py` that pins the
commit. **One text pack per type, story text removed, is about 0.35 MB for all 4,765 units**; the same units as a normal zip are 5.0 MB, because a zip
compresses each small file alone. Pictures stay loaded one at a time, as now.

### 3c. Licence

- All 5,938 unit files checked carry MegaMek's header: Creative Commons BY-NC-SA 4.0. `LICENSE.assets` says the same, and covers the pictures.
  `CREDITS.md` already covers MegaMek units and pictures under it (settled 2026-11-27).
- Needed: add the new folders to `CREDITS.md` and to `sprites/`'s credit file; keep each file's header lines; and **say that the files were changed**
  (story text removed), which the licence asks for. The artists' names are in `mekset.txt`'s comments: keep them.
- Anything ported from MegaMek's code (the bots) is GPL v3, as Princess is.

### 3d. Reading the files

`.blk` is a list of `<tag>` blocks, unlike `.mtf`: a second parser. `equipment.json` does not know every name in them:

| Kind | Different equipment names | Unknown to us |
|---|---|---|
| Vehicles | 526 | 78 (chassis changes, fire control, torpedo ammunition) |
| Infantry | 132 | 35 (armor kits) |
| ProtoMechs | 108 | 72 (small missile racks, small ammunition lots) |
| Battle armor | 165 | 157 (nearly everything) |

---

## 4. Which book wins

The owner's order: "Core>Campaign>IntOps>StratOps>Tacops>Techmanual>Totalwarfare"; "Core rules only cover mechs. Rules for other units still follow
from TW and onward."; "Interactions between mechs and other units would be the same way."

So: TW for vehicles, infantry and ProtoMechs; IO for LAMs (pp.105-114), QuadVees (pp.133-134) and quad / glider / ultraheavy ProtoMechs (pp.98-102);
TO:AUE for beast infantry and field guns; TM pp.302-316 for BV, with IO pp.192-193 for LAMs, QuadVees and the newer ProtoMechs.

**Core's own vehicles and infantry (Battlefield Support Assets, Core pp.140-143) are not used.** They are a simplified form, not record-sheet units.

Where the two books differ and both kinds of unit are involved:

| Rule | Core | TW | Proposed winner |
|---|---|---|---|
| Water between shooter and target | does not block (pp.58, 62) | blocks (p.100 on) | Core: one line of sight for both ends (answer 3), except ships and submarines through the surface: TW (exception b) |
| Secondary target | +1 in every arc (p.64) | +1 front, +2 side and rear (p.108) | Core (answer 3), except large support vehicles, which pay nothing: TW (exception d) |
| 'Mech kicks or punches | -1 (p.77) | kick -2, punch 0 (p.144 on) | 'Mech against 'Mech Core; against anything else TW |
| Charge damage | p.78 | p.148 | the same split |
| Depth 2+ water | +2 MP (pp.48, 122) | +3 MP (p.52) | 'Mechs Core; others TW |
| Range under water | one bracket up (p.127) | its own table (p.108) | 'Mechs Core; ships and submarines TW |
| Hull breach | 2-4 (p.88) | 10+ (p.121) | the same odds; one code path |
| Stacking | one 'Mech to a hex (pp.48-49) | 2 a side, 4 in all, one 'Mech (pp.57-58) | Core between 'Mechs, TW with the rest: they agree |
| Cluster table | columns 'Mechs use (p.74) | extra odd columns (p.116) | Core's columns, plus TW's where Core has none (battle armor, platoons) |
| Crippled | the 'Mech list (p.228) | lists for the rest (p.258) | each its own; Forced Withdrawal stays an option |
| Buildings | Core's damage model (pp.130-136) | infantry inside, by percent (p.172) | Core's building, TW's effect on the infantry inside |

---

## 5. The five hidden assumptions, and the design that removes them

| # | Assumption | Where it lives | What breaks |
|---|---|---|---|
| A1 | Every unit is a 'Mech | `mech_state.rs` (`Mech::new`, `STRUCTURE_TABLE`, legs, gyro, heat); 'Mech location names in about 240 engine and page lines, "prone" in about 130, heat in about 120 | hit tables, criticals, falls, heat, BV, bots, armor picture |
| A2 | A place is a hex and a facing | `pathfinder.rs` (`State`, `SearchKey`), `los.rs` (height 1 or 2 from the ground), `water.rs` (depth worked out from the hex) | VTOL, WiGE, submarine, UMU, glider, AirMech |
| A3 | One unit to a hex | `forces::unit_in_hex` returns the first; `occupied_labels`; `blocked_xy`; `domino.rs`; eight places refuse a same-hex attack (`attack_resolution` x3, `hex_attack`, `physical`, `play_session`, `princess_fire`, `move_eval`); `combat::direction_facing` errors | infantry, swarms, stacks, picking on the map |
| A4 | One unit is one activation with one of everything | `forces::Activation`, `can_select_move / fire`, `move_index`; the page asks for one unit's move, then the next | ProtoMech Points, carried infantry, trailers |
| A5 | An unknown case gets a 'Mech answer in silence | `hit_location.rs` falls back to Center Torso; any odd facing is front or rear; 105 tons or more is a superheavy 'Mech; `mode_to_amm` panics on a new mode name | a tank with a Center Torso hit and nobody told |

### 5a. The design

1. **Keep one unit list and one struct; add a kind.** `Battle.units` stays `Vec<Mech>`; `Mech` gains `kind: UnitKind` (BattleMech, Vehicle, BattleArmor,
   Infantry, ProtoMech), `motive`, `elevation`, `mode` and one boxed `kind_data` for what only that kind has (motive damage, crew hits, troopers, Point
   number). *Why not a new type per kind:* bots, saves, online play and the page all hold a unit's index. Splitting the list means rewriting them all at once.
   *Why not rename `Mech`:* it touches nearly every file and collides with every open branch, for no change in play. Rename later, alone, if ever.
   QuadVees and LAMs stay kind BattleMech with a `mode`, as the books treat them.
2. **Questions, not type checks.** One file of small answers (`tracks_heat`, `can_fall`, `twist_kind`, `height`, `stack_class`, `can_be_kicked`, `arcs`,
   `physical_options`, `initiative_group`) that everything else asks. Rust's `match` with no catch-all makes the compiler list every place a new kind has no answer.
3. **No silent fallback.** Hit location, facing, movement mode and the `.blk` reader return an error that names the unit. A file with something not modelled
   does not load, as with 'Mechs now.
4. **New fields are written only when they are not the 'Mech default** (`mech_json.rs`, `bridge.rs` UNIT_FIELDS, `history::unit_state`, `play_session::units_json`),
   so old saves, replays and the 68 reference battles stay the same to the byte.
5. **Locations stay string-keyed** (`IndexMap`): the vehicle's "Front" or the trooper's "Trooper 3" need no new container. Good luck, worth using.

### 5b. What needs no change

Dice, the order recording behind saves, replays and online play, the relay (it passes messages and never reads rules, so no redeploy), map loading, the to-hit
breakdown window, weapons themselves, ammunition, C3, ECM, TAG, Narc, artillery flight, mines, smoke and fire. Both online players need the same build, as now.

---

## 6. Each unit type

"Same" means the 'Mech code serves as it stands.

### 6a. Ground combat vehicles: tracked, wheeled, hover (1,044)

**Same:** weapon to-hit arithmetic, ranges, movement modifiers, clusters, weapon modes and ammunition, C3 / ECM / TAG / Narc, initiative, deployment, turning at
1 MP a hexside, backward movement.

| Topic | Different | Page | Hook |
|---|---|---|---|
| Locations | Front, Right, Left, Rear, Turret, sometimes a second turret; no head, legs or rear armor | TW 192-193 | `mech_state`, new `blk_parser`, armor panel |
| Damage | does not transfer; losing any location destroys the vehicle | TW 128, 192 | `damage_resolution::transfer_map`, `is_destroyed` |
| Hits | table by side struck; some results are also criticals or motive hits | TW 193 | `hit_location` |
| Criticals | 2D6 table for each side, not slots; an effect that cannot apply moves down the table | TW 193-196 | new `vehicle_crits`; `check_critical` branches on kind |
| Motive damage | 2D6 with a modifier for motive type and side; +1 to driving rolls, -1 MP, half MP, immobile; takes effect at the end of the phase | TW 192-193 | same; end-of-phase queue |
| Crew | commander, driver, stunned (cruise only and no attacks next turn), killed; no consciousness rolls | TW 194-195 | replaces the pilot-hit path |
| Movement | Cruise and Flank; one level a hex at 2 MP; +1 MP for a whole move on pavement; no backward movement when flanking | TW 48-52, 61 | `terrain_rules::step_cost`, `GroundLimit`, mode names |
| Terrain | wheeled barred from rough, rubble and woods; hover from woods; no vehicle in heavy woods; hover crosses water, the others may enter Depth 0 only | TW 52 | `terrain_cost` by motive type |
| Skid and sideslip | a driving roll after turning at flank speed; hover sideslips instead | TW 62-68 | `piloting_rolls`, `step_psrs`, `domino` |
| Never | falls, is prone, stands up, jumps (a few have jets), punches or kicks | TW 144 | the "prone" code; Stand up button |
| Turret | turns to any side when declaring fire; can jam or lock | TW 98-99, 105-106, 195 | `arcs.rs` already has `Turret` for 'Mechs; torso arrows |
| Arcs | side weapons fire only to the side; no partial cover; 1 level tall | TW 99, 102, 105 | `arcs`, `los` |
| Heat | none; infernos and other heat weapons do something else to them | TW 141-142, 158 | `phase_heat` skips; `heat_weapons` effects |
| Physical | may only charge; 'Mechs kick them, punch one only from a level below it, and may not charge them | TW 144-151 | `physical.rs` options and levels |
| Destroyed / crippled | crew killed, engine, ammunition, any location; crippled by one side's armor gone or all weapons lost | TW 194-195, 258 | `is_destroyed`, `withdrawal.rs` |
| BV | its own method and type factor | TM 307-309, 316 | `battle_value.rs`, new branch |

### 6b. VTOL (131 combat, 24 support)

As 6a, and: always at an **elevation**; 1 MP a level, any number in a hex; must be at least 1 above the hex to move or turn; cannot be at or below treetops or roofs;
lands only on clear ground, pavement or a big enough roof (TW 54-55). A rotor replaces the turret, with its own tables; damage to it is cut to a tenth, and each hit costs
1 Cruise MP (196-198). Harder to hit while airborne; flak weapons get their bonus (114, 117). May not fire into its own hex (196). 'Mechs hit it by relative level (198).
Crashes (68). Up and down arrows. **Hook:** all of A2, plus `physical.rs` level table.

### 6c. WiGE (22 combat, 14 support)

As hover, and: taking off costs 5 MP and puts it 1 level up; it must move 5 hexes a turn or it lands; it follows the ground up 1 level for free and cannot meet a
2-level rise; it sinks to the ground's shape unless it pays 2 MP a hex to hold its level; landing is free, on clear or paved hexes only (TW 55-56). No backward movement.
Its own to-hit and motive modifiers (199). **Hook:** a route rule, not a free choice of level: the arrows offer "hold level" where it may.

### 6d. Naval, hydrofoil (surface) and submarine (20 combat, 11 support)

Surface: water of Depth 1 or more only, 1 MP a hex whatever the depth, vehicle tables, hull checks on the hull but not the turret (TW 56, 198). Submarine: 1 MP a level of
depth; must be off the bottom to move or turn; changing depth by more than its Cruise MP risks motive damage; torpedoes and underwater ranges (TW 56, 108, 138).
**Hook:** A2, `water.rs` (state from the unit's own depth, not the hex's), `los` under water. **'Mech UMUs (T17) and battle armor UMUs come with it**: the same depth, the same
arrows. Maps: 78 of our 346 maps have Depth 2 or more, 27 have Depth 3 or more, so submarines are a small-audience unit on today's maps.

### 6e. Support vehicles (219 ground, naval, VTOL and WiGE)

As the combat vehicle of the same motive type, and: a barrier rating that weak armor fails against big hits, causing extra criticals; basic, advanced or no fire control
(+0 to +2 to hit); large ones have six sides, stand 2 levels tall and fill their hex (TW 204-207). Trailers follow their tractor and act as part of it, or as their own unit when large (TW 205). Trains wait for rail
tracks on maps; airships and fixed-wing wait for aerospace.
**Hook:** the 105-ton "superheavy" test (A5) must be gone first.

### 6f. Battle armor (1,188)

**Same:** weapon ranges and most weapon effects; jumping; most of the to-hit arithmetic.

| Topic | Different | Page | Hook |
|---|---|---|---|
| Body | 4, 5 or 6 troopers, each with armor plus one; no criticals; a hit rolls a random trooper | TW 219 | locations "Trooper 1..6"; `apply_damage` |
| Attack | one roll for the squad's weapon, then the cluster table for how many troopers hit | TW 218 | `attack_resolution`, `cluster` |
| Facing | none: fires all round, into its own hex too; never pays for turning | TW 214 | `arcs`, `pathfinder` (one facing, 6 times fewer states), facing arrows hidden |
| Movement | 1 to 3 ground MP or jump, VTOL or UMU; no attacker movement modifier; never a piloting roll | TW 59, 214 | `terrain_rules`, `mode_to_amm` |
| Against 'Mechs | leg attack and swarm, on a separate anti-'Mech skill; the swarm lasts from turn to turn | TW 220-223 | new `anti_mech.rs`; ends A3's same-hex refusals |
| Riding | on OmniMechs, OmniVehicles, or anything with magnetic clamps; the rider's place blocks some weapons and can take the hit | TW 226-228 | new `carriers.rs`; `hit_location` interception |
| Being hit | +1 to hit; area effect hits every trooper | TW 117, 219 | `attack_resolution`, `artillery` |
| BV | its own method | TM 310-311 | `battle_value` |

### 6g. Conventional infantry (2,038)

As battle armor for facing, own-hex fire and movement, and: **one attack a platoon**, whose damage comes from a table by troopers left (TW 214-216); damage against them is
**turned into troopers lost by weapon type**, with dice for machine guns and flamers, doubled in clear terrain, halved or doubled for mechanized platoons (216-217); each weapon
type has its own range modifiers (215); heavy-weapon platoons with 0 MP either move or fire (213); platoons mount carriers (223-226) and hide in buildings (168-175, later).
Motive types: foot, jump, motorized and mechanized (tracked, wheeled, hover) are numbers on the same rules; mechanized platoons use vehicle terrain limits. SCUBA and submarine
platoons need 6d; microlite and microcopter need 6b. **Beast infantry** (100 files, TO:AUE 106-108) is the same platoon with an animal's movement (most walk, the Branth flies, the Orca swims), a
bite at range 0, a divisor on damage taken, and a size that makes the biggest easier to hit and unable to swarm.
**Field guns** (TO:AUE 122-123, an advanced rule; 688 files): vehicle-size guns with a facing, each needing its crew alive.
**Hook:** a damage converter in front of `apply_damage`, so every weapon must answer "what are you against infantry"; that table is most of the work.

### 6h. ProtoMechs (86)

**Same:** arcs and torso twist, 'Mech weapon rules, jumping, UMUs, 1-level height like a prone 'Mech's.

Different: five to a **Point** that moves together (each on its own path) and declares fire as one unit (TW 184); hit table with near misses, no side or rear (185); damage crosses boxes
that each cause an effect, and every crossing hurts the pilot (185-186); no heat; never falls, skids or makes a piloting roll (59, 184); main gun or arm weapons, not both (184); no physical
attacks but a frenzy in the same hex (187); counts as a vehicle when stacking (57). Quads have a main-gun turret; **gliders** fly like a small AirMech up to 12 levels at 1 MP a level (IO 99).
**On the map (the owner, 2026-12-22):** each ProtoMech has its own half-size hex base; five share one chip in the unit strip and one activation. **A team setting, "ProtoMechs per activation", default 5**, in the
Configure team window, saved with the setup and sent to the other player online. The book's number is 5 (TW 184); any other is a house rule, so Results and the copied summary name it when changed.
Damaged Points move what is left and never merge. **Hook:** A4 is the real work; then `blk_parser`, crit boxes, BV (TM 306-307).

### 6i. QuadVees (13)

A four-legged 'Mech in both modes for hits, criticals, heat and BV (IO 133-134, 193). New: the torso turns all the way round while the gyro is whole; converting costs 2 MP and up and
gives +3 to hit that turn; Vehicle mode moves by the tracked or wheeled rules, is 1 level tall, ignores falling rolls, cannot jump and may only charge; two crew with their own hits.
**Hook:** `mode` on the unit, tracked and wheeled movement from 6a, `Turret` arcs, the command console's second crew member (`crew2`) for the gunner. Leftover `quadvee` branches
are still in the code (left out 2026-12-18 at the owner's word).

### 6j. LAMs (21 files: 19 Standard, 2 Bimodal)

'Mech mode is a 'Mech with two extra criticals (landing gear, avionics). **AirMech mode** (19 Standard LAMs): walks at a third of its speed; or flies as a modified WiGE at three
times its jump MP, climbing at 1 MP a level, with 5 MP to take off or hover, a rising attacker modifier, no torso twist, kicks and punches in the air at half damage, a ram, and crash
rolls (IO 108-114). Converting halves movement and gives +3 to hit (106-107). Two skill sets. **Fighter mode** needs altitude, thrust and the low-altitude map: aerospace, not this
plan (answer 4). **Hook:** after VTOL and WiGE, mostly a mix of the two.

### 6k. A-Pods and B-Pods (on 'Mechs and vehicles)

Two rulings by the owner, 2026-12-22, on TW p.130. Neither pod interrupts anyone.

**B-Pods: an active weapon (answer 14).** An ordinary one-shot weapon: a box in the Weapon Attack Phase, live when enemy infantry is in the unit's hex, chosen with the rest of the unit's fire.

- **It hits all enemy infantry in the hex,** battle armor and conventional.
- **It goes first.** The firing unit is moved ahead of the infantry in the order attacks resolve and in the log, and the pod's attack is applied before any leg or swarm attack is rolled. Troopers it kills are not
  there to attack, and swarmers it hits come off (TW 130).
- Default taken, not asked: TW's two damage sizes stay. The full one on a unit that declared a leg or swarm attack or is swarming, the lesser one on other infantry in the hex. The declarations are known by the
  time it resolves.
- Because it is declared, it can be wasted on infantry that only meant to shoot.
- **Where this leaves TW on purpose:** TW sets it off in answer to an infantry attack, lets one pod hit a single unit, and ties it to where it is mounted.

**A-Pods: armed, and automatic.** "if Apods only activate if a leg or swarm attack happens, then give them a default "Armed" mode in the weapons tab and have them go off automatically." They do: the only other
trigger in TW is a point-blank shot by hidden infantry, and hidden units are not in this plan.

- **Weapons tab:** a button that reads "Armed" (the default) or "Off", on the pattern of today's on / off button for activated weapons. No box in the fire declaration.
- **It goes off by itself** when a conventional platoon makes a leg or swarm attack on the unit, before that attack's to-hit roll: 1D6 - 1, at least 1, to **every conventional platoon in the hex, the owner's own side
  included** (TW 130; the owner, 2026-12-22: "They attack your own units").
- **Every armed A-Pod on the unit goes off at the first such attack** (the owner, 2026-12-22: "All at once"), each rolling its own damage. A platoon that attacks later meets none.
- Default taken: it stays quiet when only battle armor attacks, which it cannot hurt. So "Off" has a use: a unit standing among its own platoons.

**Hook:** `weapon_profiles.rs` already lists APOD and BPOD, and `fire_modes.rs` gives both 0 damage today; the B-Pod needs a "resolves first" group in the fire phase of `orchestrator.rs` and the order of
`events.rs`; the A-Pod needs a trigger where a leg or swarm attack resolves (`anti_mech.rs`) and the button in `play_panels.js` `tabWeapons`. Bots: fire a B-Pod when enemy infantry is in the hex; A-Pods stay armed.
B-Pods come with stage 9, A-Pods with stage 10.

---

## 7. What cuts across all of them

| Area | What changes | Where |
|---|---|---|
| Activation | carried infantry takes no turn; a Point is one turn; a dismounted unit is done | `forces::Activation`; Core p.41 and TW p.39 unequal numbers |
| Stacking | 2 a side, 4 a hex, one 'Mech, counted by level; entering an enemy's hex ends the move, except a 'Mech among infantry only | `forces`, `blocked_xy`, `domino` (vehicles and infantry are displaced, they do not fall) |
| Bots | all six drive vehicles from the first vehicle stage; infantry's own choices come per bot | Section 7a |
| Unit list | a type filter, motive type, trooper count; "sinks" and "engine" columns empty | `lab/src/catalog.rs`, `describe.rs`, `lab_units.js` advanced search |
| Unit editor | reads `.blk` files as custom units; editing them stays 'Mech-only at first | `custom_units.js`, `lab_editor.js` |
| Armor panel | one drawing per kind: vehicle from above, troopers as rows, platoon as a count, ProtoMech boxes | `play_panels.js` `tabArmor`, `TAB_COLS` |
| Weapon boxes on the map | placed by 'Mech location (`LOC2`); vehicles need front / side / rear / turret places, or every weapon lands on Center Torso | `play_panels.js` `placeOverlay` |
| 3D tabletop | flat pictures as for 'Mechs without a model; elevation lifts the picture on a thin stalk with a shadow on its hex | `tabletop.js` |
| Reports | "falls", "shuts down", "MechWarrior" wording | `events.rs`, `play_report.js`, `lab_results.js` |
| Results | death causes and the critical-slot picture are 'Mech-only | `runs.rs`, `results.rs` |
| Search speed | an elevation makes the movement search several times bigger for the few flying units; facing-free infantry makes it 6 times smaller | `pathfinder.rs` |

### 7a. The bots

The owner's two needs, against the code:

- **Where it can go: mostly shared already.** Princess, CASPAR, Gladiator, Hydra and Duke all take their reachable spots from the engine (`move_options.rs`). Once the engine moves a tank by its own rules, they see
  the right spots with no change. BTTT walks its own path a step at a time and needs the step costs by motive type and a level.
- **How tough it is: one shared figure to replace.** Gladiator and Legate use `effective_hp` (all armor plus a share of all structure); Hydra has a variant; Princess has `total_hp` and a kill estimate that walks the
  'Mech's locations by name. Adding up all armor is wrong for a vehicle, which dies when ANY side is gone or its crew or ammunition goes, and for a platoon, whose life is troopers. So: one `toughness(unit, side)` for each kind,
  used by all, with the 'Mech's figure unchanged. Duke and BTTT do not weigh toughness at all, so they need nothing here.
- **Small things:** no standing up, no heat limit, a turret instead of a torso twist, no backing up at flank speed.
- **Not free:** swarms, leg attacks, boarding, converting. Each bot gets a plain shared choice first (attack when it is the better expected damage; ride when far away), and its own later. Princess and CASPAR port
  MegaMek's (`InfantryCombatHelper`, `InfantryPathRanker`).
- Hydra's own judgement of the new types is work for its own sessions, with its usual evidence.

A bot that cannot use a type yet is greyed out for a team that has one, by type, so the list of exceptions stays visible and shrinks.

---

## 8. The up and down arrows

**The owner's design (2026-12-22):** "the solution to submarine movement and VTOLs should be Larger up/down arrows to the right of a hex that control moving in a
vertical axis. Stylistically they're the same as the facing arrows just bigger and probably elongated in the vertical direction."

**It fits, and for a good reason.** The facing arrows already work by asking the engine which end states a hex has and stepping through them. Elevation can be one more field of the
same answer: up is the next reachable level at this hex, down the one below. Same colours (blue Cruise, yellow Flank, dark grey when not allowed), same black outline, drawn by the same
code (`play_questions.js` `arrowRing`), no second system.

**There is a natural gap.** Our hexes have flat tops, so no hexside points straight right: the right side is a corner between the NE and SE facing arrows.

### 8a. Checked against today's page (2026-12-22)

**Room at an edge: not a problem.** The first draft of this section said the arrows run out of room at the right edge and should flip to the left. The owner: "The map can be moved away from the
edge, and the hex you just selected is at the center of the screen". The code agrees: selecting a unit centres its hex in the part of the map no panel covers (`play_questions.js` `selectMover`,
`mapview.js` `centreOn`); the flat map pans with no limit, and the 3D table far enough to centre any hex, by one finger or the mouse. **The arrows stay on the right. No flip.**

**One gap, small:** tapping a lit hex as the DESTINATION does not centre it. The tap goes straight to `pickDest`, which never moves the camera, while a tap on any unit or unlit hex does. So a
destination near the side of the screen can have its arrows (the facing arrows too, today) partly out of view until the player drags the map. *Smallest fix:* one `MV.centreOn(h)` in `pickDest`, which
also makes destinations follow the page's own rule, "anything selected becomes the centre". Built with stage 5, or sooner by itself.

**Over the neighbours: the same as today.** The facing arrows already reach into the next hexes, and their tap circles cover about 18% of the hex each one points at, on purpose, so that a unit there
cannot take the tap. An up or down arrow tucked against the hex's right corner (about 1.05 to 1.5 R out, R being centre to corner) covers about 12% of the neighbour above or below it. The rest of that hex still
takes taps. Drawn on the top layer, for the hex being planned only, as the facing arrows are. Where it overlaps the edge of a facing arrow's tap circle, the arrow drawn wins, as grown arrows do now.
They scale with the hex like the facing arrows; too small to tap means zoom in, as now.

**Many levels: two additions.** A VTOL clearing a level 4 hill with trees needs seven taps up. Hold an arrow to keep climbing (or sinking), and **the route climbs by itself**: tap a hex and the unit gets the cheapest
legal level along the way. Most turns then need no arrow at all; the arrows are for choosing to be higher or lower than that.

**How fast a hold climbs.** The owner, 2026-12-22: "Limit the hold climb rate to something a human can react to." So a person must be able to let go on the level they want. *Suggested, not the owner's numbers, to
be tuned by hand once built:* one level on the press, a pause of about half a second, then about 3 levels a second, never speeding up, stopping at the last level the unit can afford or may
enter. The number between the arrows changes with every level. The rate runs on the clock, not the frame rate, so a slow phone and a fast PC climb alike.

**Between the arrows: the level, as a number** ("+3", or "-2" under water). This does not go against "no MP counts on the arrows" (2026-12-15): it is where the unit is, not a cost.
Without it there is no telling level 3 from level 4 on a flat map. MP stays in the MP widget. The unit's token carries the same small number when nobody is planning.

### 8b. How each unit uses them

| Unit | Up / down | MP | Rules |
|---|---|---|---|
| VTOL (vehicle, battle armor, microlite, microcopter) | free, ground to its MP | 1 a level | TW 54 |
| Submarine; 'Mech, ProtoMech or battle armor with UMUs; SCUBA | surface to bottom | 1 a level | TW 56, TO:AUE |
| Glider ProtoMech | up to 12 above the ground; needs 4 MP to fly | 1 a level | IO 99 |
| AirMech LAM | up to 25 above the ground | 1 a level, 5 to take off | IO 108 |
| **Infantry and battle armor in a building** (the owner, 2026-12-22: "Add floors, use the VTOL up down arrows") | the floor, ground to roof; shooters choose the floor to aim at with the same arrows | 1 a floor, mechanized 2 | TW 169, 172; `INTEGRATION__BUILDINGS_PLAN.md` 5c |
| WiGE | up from the ground = take off; past a drop, up = hold the level; down = land | 5; 2 a hex | TW 55-56 |
| Hover, ships, 'Mechs without UMUs, jump troops | never shown | | |

Taking off and landing are the same arrows at level 0, so they need no button. A waypoint keeps the level it was given. On a PC: Page Up and Page Down.

### 8c. Other ideas looked at

A slider beside the map: easier for ten levels, but away from the hex and one more panel. Buttons in the action bar: always reachable, but the bar has no free slot (Section 9c).
A dial round the hex: collides with the facing arrows. **The owner's arrows are the best of these**, because the choice belongs to a place on the map.

**One control for all of them:** the page asks which levels the planned hex has (`{level, mp, allowed}`) and answers with `level`; whoever comes first, VTOLs or infantry on floors, builds it so (`INTEGRATION__BUILDINGS_PLAN.md` 5c).

**Engine side:** `State` gains a level, for units that have one. To hold the cost: only levels that matter at a hex (ground, just clear of its cover, the current level, the chosen level) are searched for bots;
a person's picks ask about one hex at a time.

---

## 9. New actions and choices, and where they live

The owner, 2026-12-22: "Will need a list of Actions/choices created by the new units which will need to find homes." This continues
`INTEGRATION__UI_DECISION_HOMES.md` with the same homes, checked against today's play page.

**How often:** E most turns for that unit, S sometimes, R rare. **Have it:** Yes = the control exists and only needs new content; Part = an existing pattern, new button; No = new.
**Who:** Own = the unit's player on that unit's turn; Other = a choice made during the other side's action (only automatic ones are left).

### 9a. Before the battle, and deployment

| # | Action or choice | Units, modes | Who | Rule | How often | Have it | Home |
|---|---|---|---|---|---|---|---|
| N1 | Pick units by type and motive type | all | Own | | once | Part | Units page: a type filter beside class and tons |
| N2 | Crew skills under their own names (driving; anti-'Mech for infantry) | all but 'Mechs | Own | TW 40 | once | Yes | Configure window, the two skill boxes renamed |
| N3 | Second skill set or second crew member | LAM, QuadVee | Own | IO 106, 133 | once | Yes | Configure window (the command console's second warrior boxes) |
| N4 | Ammunition for vehicle bins and battle armor missiles, infernos and torpedoes included | vehicles, BA, ProtoMechs | Own | TW 140, 229 | once | Yes | Configure window, Ammunition |
| N5 | Which infantry starts aboard which carrier | infantry, BA, carriers | Own | TW 223-227 | once | No | Configure window of the CARRIER: "Carries", a pick list. Then they deploy as one |
| N6 | How many ProtoMechs share a chip and an activation (default 5), and which | ProtoMechs | Own | TW 184; the owner | once | Part | **Configure team window**, "ProtoMechs per activation"; grouped in list order, drag to change |
| N7 | Starting mode | QuadVee, LAM | Own | IO 106, 133 | once | Yes | Configure window, Starting states |
| N8 | Starting level or depth | VTOL, submarine, UMU | Own | TW 54, 56 | once | Part | Deployment: the up / down arrows on the placed unit |
| N9 | Place several units in one hex | all | Own | TW 57 | S | Part | Deployment, a tap on a hex that has room |
| N10 | Place a Point's five members one after another | ProtoMechs | Own | TW 184 | once | Yes | Deployment, five placings in a row |
| N11 | Which trailers a tractor pulls | tractors, trailers | Own | TW 205 | once | No | with N5, in the tractor's Configure window |

### 9b. Movement phase

| # | Action or choice | Units, modes | Who | Rule | How often | Have it | Home |
|---|---|---|---|---|---|---|---|
| N12 | Cruise or Flank | vehicles, AirMech, WiGE | Own | TW 48 | E | Yes | from the route; the MP widget says Cruise / Flank |
| N13 | Go up or down | VTOL, submarine, UMU, glider, AirMech | Own | TW 54-56, IO 99, 108 | E | No | **the up / down arrows** |
| N14 | Take off | WiGE, AirMech, glider, VTOL | Own | TW 54-55 | S | No | the up arrow at level 0 |
| N15 | Land | the same | Own | TW 54-55 | S | No | the down arrow; grey where it cannot land |
| N16 | Hold level past a drop | WiGE | Own | TW 55-56 | S | No | the up arrow |
| N17 | Hover in place | AirMech, glider | Own | IO 99, 108 | S | Part | Commit with no route: "Hover, 5 MP" instead of "Stand still" |
| N18 | Accept a skid, sideslip, crash, bog or terrain risk | vehicles, AirMech | Own | TW 60-68 | S | Yes | the hazard box before Commit |
| N19 | Charge (ram) | vehicles, QuadVee Vehicle mode | Own | TW 148 | S | Yes | Charge button by the target |
| N20 | AirMech ram, with a roll to dare it first | AirMech | Own | IO 112 | R | Part | the same button, "Ram"; the roll in the confirm box |
| N21 | **Convert to another mode** | QuadVee, LAM | Own | IO 106-107, 133 | S | Part | **inspector, Hex tab, "In this hex you can also"** (answer 12); Commit then reads "Convert + Walk", so it stays in sight |
| N22 | Pick which mode | Standard LAM (3 modes later) | Own | IO 107 | S | Part | the same list, one button a legal mode |
| N23 | Choose ground, jump, VTOL or UMU movement for the turn | BA, infantry, ProtoMechs, UMU 'Mechs | Own | TW 48, 214 | E | Part | the Jump folder tab, relabelled with the unit's other mode |
| N24 | Myomer booster | ProtoMechs | Own | TW 187 | S | Yes | the MASC question |
| N25 | **Load a waiting squad** (at the end of the carrier's move, same hex; 1 MP each from a vehicle, and the squad's whole move) | carriers | Own | TW 223-224, 226 | S | No | "Load" by the carrier's ghost on the map, as Charge appears by an enemy |
| N26 | Which squad, when two wait there | carriers | Own | TW 223 | R | Part | one button a squad |
| N27 | **Unload, and which squad** | carriers | Own | TW 224-225, 207 | S | No | "Unload" by the carrier's ghost, one button a squad, only one of them on (one squad a hex a turn); under Load when both are there; Commit then says "Cruise + unload" |
| N28 | Which next hex they land in, when the carrier's hex is full or the carrier is large | carriers | Own | TW 57-58, 224 | R | Part | green hexes to tap, as in deployment |
| N29 | Drop jump troops in flight | VTOL with infantry | Own | TW 225 | R | Part | N27 |
| N30 | Jettison missile launchers so it can jump, or detach a weapon pack | IS battle armor | Own | TW 214, 220, 225 | R | Part | context button 2, "Jettison", in the Movement and Weapon Attack Phases (needed before a swarm or leg attack too) |
| N31 | Move or fire this turn, not both | heavy-weapon platoons with 0 MP | Own | TW 213 | E | Yes | nothing to press: moving greys the weapon, and the MP widget says so |
| N32 | Enter an enemy's hex, which ends the move | infantry, all | Own | TW 57 | S | Yes | the map; the hex shows as a last hex |
| N33 | Shake off a swarm by erratic driving | vehicles | Own | TW 222 | R | Part | context button 1 (vehicles never use Stand up); the owner: "Works." |
| N34 | Shake off a swarm by jumping or dropping prone | 'Mechs | Own | TW 222 | S | Yes | Jump and Drop prone, with the extra roll in the hazard box |
| N35 | Move the five members of a Point in any order | ProtoMechs | Own | TW 184 | E | Part | the chosen member's token; Next unit steps through the Point first |
| N36 | Enter a building, and on which floor | infantry, BA (later) | Own | TW 168-169 | S | Part | tap the building; the up / down arrows choose the floor |
| N37 | Unhitch trailers (at the end of the Movement Phase) | tractors | Own | TW 205 | R | Part | context button 2, "Unhitch" |

### 9c. Weapon Attack Phase

| # | Action or choice | Units, modes | Who | Rule | How often | Have it | Home |
|---|---|---|---|---|---|---|---|
| N38 | Turn the turret | vehicles, quad ProtoMech | Own | TW 98-99, 105 | E | Yes | the torso-twist arrows, all six sides |
| N39 | Turn the second turret | about 15 vehicles | Own | TW 105 | R | Part | a second ring, shown when one of its weapons is chosen |
| N40 | Turn the torso all the way round | QuadVee | Own | IO 133 | E | Yes | the torso-twist arrows |
| N41 | Clear a jammed turret instead of firing | vehicles | Own | TW 195 | S | Part | a row in the Weapons tab, like Unjam; the turret's boxes read "jammed" |
| N42 | Repair one malfunctioning weapon instead of firing | vehicles, VTOL | Own | TW 195-196 | S | Yes | the Unjam switch; pick one |
| N43 | Fire at a unit in its own hex | infantry, BA | Own | TW 214 | S | Part | tap it as a target; taps step through the hex |
| N44 | **Leg attack instead of firing** | infantry, BA | Own | TW 220-221 | S | Part | a box in the ring round the target, "Leg", exclusive with the weapons, as physical attacks are drawn |
| N45 | **Swarm instead of firing** | infantry, BA | Own | TW 220-221 | S | Part | the same, "Swarm" |
| N46 | Swarmers: attack the unit or the friendly riders on it | infantry, BA | Own | TW 220, 223 | R | Yes | targets as usual |
| N47 | Swarmers: let go (any later Weapon Attack Phase) | infantry, BA | Own | TW 220 | R | Part | context button 2, "Let go" |
| N48 | Swarmers: aim at a location on an immobile target | infantry, BA | Own | TW 220 | R | Yes | Aimed shot |
| N49 | Climb onto a swarmed friend to fight the swarmers | BA | Own | TW 222 | R | Part | N45, on a friend |
| N50 | Split a squad's different weapons between targets | BA | Own | TW 219 | S | Yes | split fire as now |
| N51 | Anti-personnel weapon and its one attack a turn | BA | Own | TW 218 | S | Yes | one more weapon box |
| N52 | Main gun or arm weapons | ProtoMechs | Own | TW 184 | E | Yes | choosing one greys the other |
| N53 | Declare fire for all five members | ProtoMechs | Own | TW 184 | E | Part | one after another; Commit says "Fire! 2 of 5"; the last one ends the Point's turn |
| N54 | Three primary targets | QuadVee with a gunner | Own | IO 133 | S | Yes | split fire with no penalty for the first three |
| N55 | Pop-up mine: how many troopers fire | BA | Own | TW 229 | R | Part | the rate-of-fire button |
| N56 | Drop bomb racks or bombs on the hex below | BA; LAM bays (AirMech) | Own | TW 228, IO 110 | R | Part | target the hex, as artillery does |
| N57 | Torpedo or missile | ships, submarines, BA | Own | TW 138, 229 | S | Yes | the ammunition menu |
| N58 | Lay mines | vehicles, BA | Own | TO:AUE 136-137 | R | Yes | the mine dispenser question, as for 'Mechs |
| N59 | **Fire a B-Pod** at all enemy infantry in the hex | 'Mechs, vehicles | Own | TW 130; the owner (Section 6k) | R | Yes | a weapon box like any other; it resolves before the infantry's attack |
| N74 | Arm A-Pods or turn them off | 'Mechs, vehicles | Own | TW 130; the owner (Section 6k) | once | Part | inspector, Weapons tab: "Armed" (the default) or "Off" |
| N60 | Line of sight between two hexes: which side | all | **Other** | TW 99 | R | Yes | automatic, as now |
| N72 | Field guns or the platoon's own weapons, and only if it did not move | field gun platoons | Own | TO:AUE 123 | E | Yes | choosing one greys the other |
| N73 | Which way the field guns point | field gun platoons | Own | TO:AUE 123 | E | Yes | the torso-twist arrows, all six sides |

### 9d. Physical, End Phase and between turns

| # | Action or choice | Units, modes | Who | Rule | How often | Have it | Home |
|---|---|---|---|---|---|---|---|
| N61 | Brush off swarmers with one arm or both | 'Mechs | Own | TW 221-222 | S | Part | two more physical boxes, "Brush L" and "Brush R" |
| N62 | Kick, stomp or punch at infantry, vehicles, VTOLs | 'Mechs | Own | TW 144-151, 198 | S | Yes | the physical boxes, with those legal at that level |
| N63 | Frenzy | ProtoMechs | Own | TW 187 | S | Part | one physical box |
| N64 | Vibro-claw melee against infantry in the hex | BA | Own | TW 218 | R | Part | one physical box |
| N65 | Physical attacks while flying | AirMech | Own | IO 112-113 | R | Yes | the physical boxes; the crash risk in the hazard box |
| N66 | Order in which damage meets riders on one location | BA riding | Own | TW 227-228 | R | No | automatic: the healthiest first. No control |
| N67 | Where survivors go when a carrier dies in a full hex | infantry, BA | Own, often in the **Other** side's phase | TW 224 | R | No | automatic: the rules name the cheapest hex; ties by dice |
| N68 | Where a unit is pushed when displaced | vehicles, infantry | Own or **Other** | TW 151-152 | R | Yes | automatic, as the domino effect is |
| N69 | iNarc pods: sit still a turn to shed them | vehicles | Own | TW 139 | R | Yes | no control: it happens when it neither moves nor fires |
| N70 | Dump ammunition | vehicles, ProtoMechs, AirMech bays | Own | TW 104, IO 110 | R | No | the End Phase card, with 'Mech ammunition dumping when that is built |
| N71 | Crew leaves the vehicle | vehicles | Own | TO:AR 165 | R | Part | the Eject button's place, only if the option is ever on |

**Count:** 74. Yes 31, Part 32, No 11. Of the 11 new ones, the up / down arrows take four and two are automatic.

### 9e. Where it would get crowded

- **The menu: nothing is added.** It holds looks, sound, game files and troubleshooting, and no turn action should go there.
- **Context button 1** (left of Commit) is Stand up, Spot, and now shaking off a swarm by erratic driving. The owner: "That is context button 1. Works."
- **Context button 2** (right of Commit, today the three dots). The owner, 2026-12-22: "Using 2 to open the inspector seems a waste." So it shows the unit's own rare action when it has one now: Let go, Jettison
  or Unhitch. With none it follows the phase, for every unit, 'Mechs included (his "Sure" to Back up, and "maybe a short cut to the weapons tab during the firing phase"):
  - Movement Phase: **Back up**, the same switch as the inspector's; grey when the unit cannot (standing up, jumping, no walking MP). Units that cannot back up at all keep the three dots.
  - Weapon Attack Phase: **Weapons**, which opens the Weapons tab. The three dots already do this; the name is what is new.
  - Physical Attack and End Phases: the three dots, as today (they open the Attack and Heat tabs).

  Holding it always opens the inspector on the phase's tab, as holding most things on the page does, so a squad showing Let go or Jettison still reaches its weapons. A tractor showing Unhitch backs up from the
  inspector, or by a tap on a hex it can only back into, which already works. This part changes today's 'Mech game, so it is its own item in the backlog (P42) and does not wait for the new units.
  Two at once should be very rare; then the second takes button 3 if that is idle, or waits in the inspector's Hex tab.
- **Context button 3** (Next unit, Next target) keeps its job. All three rare actions come in the Movement or Weapon Attack Phase, which is when it is busy.
- **The inspector's Hex tab** gets only Convert (answer 12). Its list has Back up, Drop prone, Eject and Pick up a club, all 'Mech-only, so **no unit gets more than five** (a Standard LAM: Back up,
  Drop prone, Eject and one or two modes). Safe while it lists only what this unit can do now.
- **Load and Unload** sit by the carrier's ghost, not in the bar. The owner: "If something is loaded, you could use the on screen button to unload same as the load button (Over under if both are available.)"
  Load on top, Unload under it. Both belong to the carrier's own move (TW 223-225, and MegaMek does the same), so they can meet; an earlier draft gave boarding to the squad.
- **The MP widget's folder tab** stays one tab: Jump in the Movement Phase, Flush later. Converting went to the inspector (answer 12), and take-off, landing and hovering to the arrows and Commit. Only UMU battle
  armor that also jumps wants two; its tab steps through its modes.
- **The right side of a hex** can now hold facing arrows, the up / down pair and the Load / Unload buttons. Buttons about a unit go below it, as Charge does, so they do not meet.
- **A full hex:** up to four tokens and, with a swarm, more in one place. A 'Mech keeps at least half the hex and up to three others share the rest (the standing idea in
  `INTEGRATION__BATTLEROM_UI.md`). Riders and swarmers show as a small count on the carrier, not as tokens. The inspector's Hex tab already has "Pick one".
- **The unit strip:** a company with infantry is 20 chips or more. A Point is one chip with five dots; riders show inside their carrier's chip.
- **Weapon boxes:** a ProtoMech or squad has few, so they are less crowded than a 'Mech.

### 9f. Homes that were open, now settled (2026-12-22)

| Choice | The owner's answer |
|---|---|
| Convert (N21, N22) | an extra action in the inspector |
| Load and Unload (N25, N27) | buttons by the carrier on the map, one above the other when both are there |
| Shake off a swarm (N33) | context button 1 |
| Let go, jettison, unhitch (N47, N30, N37) | context button 2, while the unit has one of them |
| Back up; a shortcut to the Weapons tab | context button 2, in the Movement and Weapon Attack Phases, when the unit has no rare action |
| Several units in a hex (N43) | tap steps through, press and hold lists |
| B-Pods (N59) | an active weapon that resolves before the infantry |
| A-Pods (N74) | "Armed" by default in the Weapons tab, automatic |
| ProtoMechs (N6, N35, N53) | five half-size bases to a chip and an activation, adjustable per team; each still commits its own move and fire, Commit counts "2 of 5" |

---

## 10. Build order

Sizes are relative: S is about one of last month's rules batches, M two or three, L five or so, XL more. Every stage: engine, page, tests, bots (all six for vehicles, at least one for the rest), and
'Mech reference battles unchanged. Hydra's branch is merged, and the owner no longer holds this for the release (2026-12-22), so stage 0 can start.

| Stage | What | Size | Needs | Playable at the end |
|---|---|---|---|---|
| 0 | **Groundwork.** `UnitKind`, the questions file, loud errors, the 105-ton test, `.blk` reader, unit and picture packs, credits | M | Hydra merged (done) | 'Mechs exactly as before |
| 1 | **Tracked vehicles:** turrets, motive damage, vehicle criticals, crews, skids, charges, 'Mech physicals against them, BV, armor picture, `toughness` for all six bots; then small and medium tracked support vehicles | L | 0 | 500 combat vehicles, about 60 support |
| 2 | **Wheeled:** its barred terrain and motive modifier | S | 1 | 244 more, about 60 support |
| 3 | **Hover:** crossing water, sideslip | S | 1 | 300 more, 24 support |
| 4 | **Several units in a hex:** stacking, picking, displacement, same-hex attacks where legal | M | 1 | tanks beside 'Mechs |
| 5 | **VTOL:** elevation, the arrows, line of sight and physicals by level, crashes | XL | 4 | 131, and 24 support |
| 6 | **Submarines, ships, hydrofoils, and 'Mech UMUs (T17):** the same elevation, downward | M | 5 | 20, 11 support, and UMU 'Mechs |
| 7 | **WiGE** | S | 3, 5 | 22, and 14 support |
| 8 | **Large support vehicles and trailers** | M | 4 | every ground vehicle but trains |
| 9 | **Battle armor:** squads, all-round fire, leg attacks, swarms, brushing off, B-Pods | L | 4 (5 and 6 for the 23 VTOL and UMU suits) | combined arms |
| 10 | **Conventional infantry:** the damage converter, platoon attacks, A-Pods, every motive type; then field guns (688 platoons); then beast infantry | L | 9 | all 2,038 platoons |
| 11 | **Carriers:** boarding, unloading, riding on Omnis, rolls when the carrier dies | M | 9, 10 | armored personnel carriers do their job |
| 12 | **ProtoMechs:** groups, boxes, frenzy, quads, gliders | M | 4 (7 for gliders) | all 86 |
| 13 | **QuadVees:** convert, Vehicle mode, two crew | S | 2 | all 13 |
| 14 | **LAMs:** 'Mech and AirMech modes | M | 7, 13 | 21 of 23 fully |
| B1 | **Buildings to enter and damage** (backlog C2): BUILT for 'Mechs as an option (`CORE_BUILDINGS`, 2026-12-22); the hybrid for the others: `INTEGRATION__BUILDINGS_PLAN.md` Section 9 | L | hex sharing, 1 | tanks in city fights |
| B2 | **Infantry in buildings, gun emplacements** | M | B1, 10 | the rest of a city |

**Stage 4 now comes straight after stage 1**, before tracked vehicles are published (the owner, B1).

**One at a time:** each stage is merged, tested and published by itself before the next one starts (the owner, answer 2). Publishing still waits for his word each time.

**Not planned here:** trains (no rail on maps), airships, fixed-wing and Fighter mode (aerospace).

**Why QuadVees could jump the line:** after stage 2 they are a small stage. Infantry could also go before the water and WiGE stages, since it needs only stage 4.

---

## 11. Riskiest parts

1. **Elevation in the movement search (stage 5).** The search's speed work assumes a place is a hex and a facing. A careless extra dimension slows every bot. Guard: units without elevation keep today's
   exact code path; time it with the stress harness.
2. **Same-hex fights (stages 4 and 9).** Eight places refuse them on purpose, and direction, range and arcs have no meaning at range 0. Infantry breaks that everywhere at once.
3. **Damage against infantry (stage 10).** Every weapon in the game needs an answer. A missing one must be an error, not "normal damage".
4. **Bots judging the new units (every stage).** A bot that adds up a tank's armor thinks it far tougher than it is; one that prices a platoon by its "armor" will waste a Gauss rifle on it.
5. **Balance looks wrong when BV is wrong.** Each type has its own BV method; MegaMek's numbers check ours for every unit file.
6. **A long branch.** Merge each stage by itself; never carry two.

---

## 12. Tests

- **'Mechs unchanged:** the 68 reference battles and the BV check, at every stage. An old saved game opens and finishes.
- **Files:** every `.blk` loads or is refused with a reason; the refusals are a list in the repo, like the 'Mech one.
- **BV:** `check_bv_megamek.py` grows a list for each type from MegaMek's own calculator.
- **Tables:** each new hit, critical, motive and damage table typed in twice from its page, by different sessions, and compared.
- **Hand-worked cases with pages:** a flank turn that skids; a VTOL over a level 2 hill with trees (TW 55 has a worked example); a swarm, a brush-off that fails; a platoon in the open under a machine gun;
  a carrier destroyed with a squad aboard.
- **New reference battles:** one per motive type, one mixed company, one deep-water map (T17 asked for one), every bot driving vehicles and facing them.
- **Page:** the arrows on a destination at the map's right edge, on an upright phone, with units on both neighbours, in 2D and 3D; a hold that is let go on a named level stops there, on a slow phone too; picking each of four units in a hex by touch.
- **Online:** both seats end with the same state after a battle with every type; reconnect in the middle of a Point's turn.
- **Speed and size:** the browser limit in `INTEGRATION__UNIT_TYPES_SPEC_1.md` Section Ra, passed by every type before it is published (the owner, 2026-12-22: "Add the limit").

---

## 13. Taken as decided, without asking (in the plan since the first version; the owner can overrule any)

- "Infantry" covers conventional infantry and battle armor.
- Total Warfare's standard rules. TO:AR's options (vehicle effectiveness, digging in, hull down, VTOL bombing) stay off the list, like the 'Mech ones on hold.
- Default skills from TW p.40's table: 4 / 5 for vehicle crews like 'Mechs, with its own lines for support vehicles, infantry and Clan crews.
- Custom vehicles and infantry load from a `.blk` file; the editor stays 'Mech-only. MekBay and Mordel.Net imports follow per type.
- Units with no 3D model show their picture, as many 'Mechs do.
- Hidden units, fog of war and morale are not part of this.
- No help text in the game about the new rules; illegal actions are greyed out.

---

## 14. Gaps in the rules library

Places where the page-cited summary does not settle the rule. Check the printed book when the stage starts; do not fill from memory.

| Gap | Page | Stage |
|---|---|---|
| Height of a submarine for line of sight | TW 99 | 6 |
| Sideslipping into infantry; sideslip and buildings | TW 67-68 | 3, 5 |
| Falling under water: is the damage halved once or twice | TW 57 | 6 |
| Extra +1 for a jumping squad entering a building: in the example, not the rule | TW 168-169 | B2 |
| 0-MP platoons making anti-'Mech attacks | TW 213, 220 | 10 |
| Survival rolls of infantry on a destroyed ship | TW 223-224 | 11 |
| Large support vehicles and 100-ton-plus carriers carrying battle armor | TW 223, 227 | 11 |
| Which column a frenzy uses against a vehicle | TW 187 | 12 |
| Myomer booster: the text and the example read differently | TW 187 | 12 |

---

## 15. The build spec: what it covers, and the questions it needs (2026-12-22)

The owner, 2026-12-22: "Ok, whats the next set of questions needed to create this build spec?" The spec is written one round at a time, as the types ship one at a time (answer 2). **This round is stage 0
(groundwork) and stage 1 (tracked vehicles), with stage 4 (several units in a hex) by the owner's answer.** Each later type gets its own short round when it is next. The spec is its own file, with steps small enough to build and check one by one.

### 15a. The owner's answers (2026-12-22)

| # | Question | Answer |
|---|---|---|
| B1 | Sharing a hex before tanks are published? | Yes, and how it looks: "Unit bases shrink when multiple units are in a hex.(Maintain their height) Mech hexes should remain bigger, but space for 3 additional hex bases is required." |
| B2 | Buildings: before, alongside or after? | None of them for now: "we'll kick the can down the road and not include buildings that can be entered yet." Section 16 keeps the two rule sets side by side for later |
| B3 | A turned turret | "Works": the picture stays with the hull, the amber arrow shows the turret. Weapon grid: "Front is left torso, turret is right torso, Left and right side are arms, Rear is the CT location." |
| B4 | The Armor tab from above | "Cool." |
| B5 | One unit list with type buttons | "Also works." |
| B6 | Vehicle Effectiveness, an option, off | "Cool." |
| B7 | The experimental site first | "Good point. We can do that soon when BattleROM properly moves over to its own Repo." |

**The spec is `INTEGRATION__UNIT_TYPES_SPEC_1.md`.** It holds stages 0, 1 and 4 together.

### 15b. Settled without asking (he can overrule any)

- **The turret turns by itself** toward the planned target, as the torso does today; the six arrows overrule it. It is declared with the attack and returns forward in the End Phase (TW 98-99).
- **MekBay and .blk files:** the .blk reader of stage 0 also opens tracked vehicles from the MekBay link, which already receives them and refuses them today (`custom_units.js`). The editor stays 'Mech-only.
- **The 10 tracked vehicles over 100 tons** wait for stage 8: they have six sides and their own tables (TO:AUE 210).
- **The rest of the 500:** second turrets (11) and sponsons (18) are in. The 56 with troop space drive empty until stage 11.
- **A tank whose crew is killed** stays on the map, immobile, and counts as destroyed (TW 194). Immobile and stunned show as tags on the map, like PRONE and OFF.
- **Skills:** 4 gunnery, 5 driving, "Driving" on every label.
- **Damaged systems, weapons to repair and turrets to clear** use the Weapons tab's present Unjam row.

---

## 16. Buildings: Core and TW side by side (put off, 2026-12-22)

**REPLACED by `INTEGRATION__BUILDINGS_PLAN.md` (2026-12-22):** the Core option for 'Mechs is built, the hybrid is designed there, rule by rule. What follows is the first comparison, kept as it was.

**Put off by the owner:** no buildings that can be entered yet, for any unit. Kept for when it comes back.

**The short of it:** Core does answer for vehicles, but only for its Battlefield Support cards: **a vehicle cannot enter a building, except a garage** (pp.131, 143). TW lets any ground vehicle drive in through the wall.

| | Core (pp.130-137, 143-146) | TW (pp.166-179) |
|---|---|---|
| What a building is | a class (Civilian, Light, Medium, Heavy, Hardened, Castles Brian) with a Threshold | a type (Light to Hardened) with a Construction Factor that wears down |
| How it falls | damage of a Threshold or more in a phase from one attacker, then a 2D6 Destroy Check. Nothing is remembered | damage adds up all game until the factor is gone |
| A 'Mech goes in | +1 MP, a piloting roll at +1; failing it risks the building, not a fall. Only classes its weight can force | +1 to +4 MP by type, a piloting roll by type and speed; failing it hurts the 'Mech |
| **A ground vehicle goes in** | **garages only: +1 MP, no roll** | **any building, ground floor only, the 'Mech's roll with driving skill, the same damage if it fails** (pp.167-169) |
| Infantry goes in | foot and jump freely, 1 MP | 1 MP; mechanized 2 |
| Shot at while inside | +2 to hit | no modifier; the building soaks part of each hit |
| Too heavy for the roof | a Destroy Check, harder for each class over | falls at once when the tons pass its factor |
| Basements | none | a 2D6 table |

**The clash is not the vehicle rule, it is the building itself:** one map cannot have a building that counts damage and one that does not. Whichever book owns the building decides the rest.

**Recommendation, for when the owner has read it:** the building is Core's for everyone (class, Threshold, Destroy Check, +2 to hit inside, collapse), as his order says. Then one question is left, and it is TW's per-unit
exception in the sense of answer 3: may a vehicle drive into any building (TW's roll by building type, ground floor only, a failed roll making Core's Destroy Check), or only into a garage (Core's card rule)?
