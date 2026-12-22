# Plan: vehicles, infantry, ProtoMechs, QuadVees and LAMs in BattleROM (2026-12-22)

**Status: a plan. Nothing here is built, and none of it is for the 2026-12-25 release.** Asked for by the owner, 2026-12-22: plan every
other ground unit type "Including all motive types", say "What rules are the same, what is different, where do those differences hook into
the existing program", find MegaMek's unit and sprite files, and list the questions that need his input and "Actions/choices created by the
new units which will need to find homes".

Read from: this repo at `b5361f6`; the rules library's page-cited summaries (never the books' own words); MegaMek `4a420bd` and its data
repo `mm-data` `8100b7b6`. Nothing was built or run except file counts. Books: Core (Core Rulebook), IO (Interstellar Operations: Alternate
Eras), TO:AR / TO:AUE (Tactical Operations), TM (TechManual), TW (Total Warfare).

Contents: 1 the plan in short; 2 questions; 3 files; 4 which book wins; 5 the five hidden assumptions; 6 each unit type; 7 what cuts across
all of them; 8 the up / down arrows; 9 new actions and their homes; 10 build order; 11 risks; 12 tests; 13 assumed without asking; 14 gaps.

---

## 1. The plan in short

- **Everything needed is in MegaMek's data.** 4,765 vehicles, infantry, battle armor and ProtoMech files, with pictures for nearly all. There is
  no ready-made zip in its repo (MegaMek packs one at release), so we pack our own. LAMs and QuadVees are already in `data/meks.zip`, only refused.
- **The engine's trouble is not rules, it is five assumptions** (Section 5): every unit is a 'Mech; a place is a hex and a facing; one unit to a hex;
  one unit is one activation; and an unknown case quietly falls back to a 'Mech answer.
- **Build order:** groundwork, ground vehicles, stacking, elevation (VTOL / WiGE / ships / submarines / 'Mech UMUs), battle armor, conventional
  infantry, carriers, ProtoMechs, QuadVees, LAMs, then the rest. Each stage ends with a game that works and 'Mech battles unchanged to the byte.
- **First: tracked, wheeled and hover combat vehicles.** 1,044 units for the least new state: no elevation, no carrying, one unit, one activation.
- **Riskiest:** elevation in the movement search, and infantry sharing a hex with the enemy.
- **The owner's up / down arrows work as he drew them**, on the right of the hex (Section 8).
- **73 new actions or choices** (Section 9): 30 already have a control, 28 are a new button on a pattern we have, 15 are new. The menu gains
  nothing. The crowded spots are the MP widget's folder tab and a full hex.

---

## 2. Questions that need the owner

Each has a recommendation; "yes" to it is a full answer. **Question 8 is answered; the owner has not read the other 13 yet (2026-12-22), so they stay open.** What the answer changes is in italics.

1. **First type:** tracked, wheeled and hover combat vehicles first? Recommend yes. *Changes the order of stages 1 to 4.*
2. **Shipping:** publish each unit type when it is finished, or hold them for one big update? Recommend each as it finishes. *Changes how early
   real play finds the problems; holding means one very large test.*
3. **Shared rules:** Core only covers 'Mechs, but some rules serve every unit at once: line of sight, terrain modifiers, secondary targets. Use Core's
   version for tanks and infantry too? Recommend yes, and keep Total Warfare for anything about the other unit itself, a 'Mech's physical attack on it
   included. *Otherwise a 'Mech and a tank looking at each other over water can get two different answers (Section 4).*
4. **LAMs:** build 'Mech and AirMech modes now and leave Fighter mode until there is aerospace? Recommend yes. *21 of the 23 LAMs become playable; the 2
   bimodal ones have no AirMech mode, so they would play as plain 'Mechs.*
5. **Bots:** is it fine if only Princess and CASPAR drive the new units at first? Recommend yes; they are ports, and MegaMek's bots already handle
   these units. Every bot must still be able to shoot AT them. *Asking for all bots at once roughly doubles each stage.*
6. **Buildings:** may infantry's first version stay out of buildings, with entering them as a later stage (stage 10)? Recommend yes. *Buildings are solid terrain today
   (backlog C2), and that is its own large job, but city maps will feel wrong until it is done.*
7. **Left for later:** trailers, trains, gun emplacements, airships and fixed-wing support craft, beast-mounted infantry. Agree? Recommend yes.
   *Pulling one in adds a small stage; emplacements need the building work first. Field guns stay in: 688 of the 2,038
   infantry files have them.*
8. **Arrows: ANSWERED 2026-12-22.** "Yes to all 3.  Limit the hold climb rate to something a human can react to." So: the elevation number between them, holding one keeps climbing at a
   speed a person can stop on, and the route climbs by itself where it must. Always on the right. *Section 8.*
9. **Water notes:** do you still have the water-movement notes from your MegaMek conversation? Recommend going with the arrows if not. *They were the thing
   'Mech underwater movement (T17) was waiting for. I searched past sessions and chats and did not find them.*
10. **Full hexes:** a tap on a hex with several units steps through them, and press and hold lists them? Recommend yes. *Up to four units can share a hex.*
11. **ProtoMech Points:** five separate tokens, but one chip in the unit strip and one turn for all five? Recommend yes. *The alternative is a stack that moves
    as one, which the rules do not allow (TW p.184).*
12. **Convert (QuadVee, LAM):** a second folder tab on the MP widget, beside Jump? Recommend yes. *The other homes are the context button, which is
    already Stand up and Spot, or More, which hides a move that costs half the turn.*
13. **Boarding and unloading:** buttons beside the carrier on the map, like Charge? Recommend yes. *The other home is the inspector's Hex tab: tidier, but three
    taps deeper.*
14. **Choices during the other side's turn** (B-Pods and the like): set in advance as standing orders, not asked in a popup? Recommend yes. *A popup stops the other
    player's turn, and would stop play by turns over days completely.*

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
| Water between shooter and target | does not block (pp.58, 62) | blocks (p.100 on) | Core: one line of sight for both ends (question 3) |
| Secondary target | +1 in every arc (p.64) | +1 front, +2 side and rear (p.108) | Core (question 3) |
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
| Physical | may only charge; 'Mechs kick them, punch only if higher | TW 144-151 | `physical.rs` options and levels |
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
(+0 to +2 to hit); large ones have six sides, stand 2 levels tall and fill their hex (TW 204-207). Trailers, trains, airships and fixed-wing: later (question 7).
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
platoons need 6d; microlite and microcopter need 6b.
**Field guns** (TO:AUE 122-123, an advanced rule; 688 files): vehicle-size guns with a facing, each needing its crew alive.
**Hook:** a damage converter in front of `apply_damage`, so every weapon must answer "what are you against infantry"; that table is most of the work.

### 6h. ProtoMechs (86)

**Same:** arcs and torso twist, 'Mech weapon rules, jumping, UMUs, 1-level height like a prone 'Mech's.

Different: five to a **Point** that moves together (each on its own path) and declares fire as one unit (TW 184); hit table with near misses, no side or rear (185); damage crosses boxes
that each cause an effect, and every crossing hurts the pilot (185-186); no heat; never falls, skids or makes a piloting roll (59, 184); main gun or arm weapons, not both (184); no physical
attacks but a frenzy in the same hex (187); counts as a vehicle when stacking (57). Quads have a main-gun turret; **gliders** fly like a small AirMech up to 12 levels at 1 MP a level (IO 99).
**Hook:** A4 is the real work; then `blk_parser`, crit boxes, BV (TM 306-307).

### 6i. QuadVees (13)

A four-legged 'Mech in both modes for hits, criticals, heat and BV (IO 133-134, 193). New: the torso turns all the way round while the gyro is whole; converting costs 2 MP and up and
gives +3 to hit that turn; Vehicle mode moves by the tracked or wheeled rules, is 1 level tall, ignores falling rolls, cannot jump and may only charge; two crew with their own hits.
**Hook:** `mode` on the unit, tracked and wheeled movement from 6a, `Turret` arcs, the command console's second crew member (`crew2`) for the gunner. Leftover `quadvee` branches
are still in the code (left out 2026-12-18 at the owner's word).

### 6j. LAMs (23)

'Mech mode is a 'Mech with two extra criticals (landing gear, avionics). **AirMech mode** (21 Standard LAMs): walks at a third of its speed; or flies as a modified WiGE at three
times its jump MP, climbing at 1 MP a level, with 5 MP to take off or hover, a rising attacker modifier, no torso twist, kicks and punches in the air at half damage, a ram, and crash
rolls (IO 108-114). Converting halves movement and gives +3 to hit (106-107). Two skill sets. **Fighter mode** needs altitude, thrust and the low-altitude map: aerospace, not this
plan (question 4). **Hook:** after VTOL and WiGE, mostly a mix of the two.

---

## 7. What cuts across all of them

| Area | What changes | Where |
|---|---|---|
| Activation | carried infantry takes no turn; a Point is one turn; a dismounted unit is done | `forces::Activation`; Core p.41 and TW p.39 unequal numbers |
| Stacking | 2 a side, 4 a hex, one 'Mech, counted by level; entering an enemy's hex ends the move, except a 'Mech among infantry only | `forces`, `blocked_xy`, `domino` (vehicles and infantry are displaced, they do not fall) |
| Bots | (a) every bot must value the new targets; (b) driving them is per bot | (a) `move_eval`, `fire_order`, each bot's kill estimate; (b) port `InfantryCombatHelper`, `InfantryPathRanker` and vehicle branches for Princess and CASPAR; the team list greys out a bot that cannot drive a unit in it |
| Hydra, Gladiator | they price moves by 'Mech future damage; blind to swarms and infantry damage | after the type is stable, in their own sessions |
| Duke, BTTT | ports of 'Mech bots; keep them true to their originals | greyed out for new units |
| Unit list | a type filter, motive type, trooper count; "sinks" and "engine" columns empty | `lab/src/catalog.rs`, `describe.rs`, `lab_units.js` advanced search |
| Unit editor | reads `.blk` files as custom units; editing them stays 'Mech-only at first | `custom_units.js`, `lab_editor.js` |
| Armor panel | one drawing per kind: vehicle from above, troopers as rows, platoon as a count, ProtoMech boxes | `play_panels.js` `tabArmor`, `TAB_CELLS` |
| Weapon boxes on the map | placed by 'Mech location (`LOC2`); vehicles need front / side / rear / turret places, or every weapon lands on Center Torso | `play_panels.js` `placeOverlay` |
| 3D tabletop | flat pictures as for 'Mechs without a model; elevation lifts the picture on a thin stalk with a shadow on its hex | `tabletop.js` |
| Reports | "falls", "shuts down", "MechWarrior" wording | `events.rs`, `play_report.js`, `lab_results.js` |
| Results | death causes and the critical-slot picture are 'Mech-only | `runs.rs`, `results.rs` |
| Search speed | an elevation makes the movement search several times bigger for the few flying units; facing-free infantry makes it 6 times smaller | `pathfinder.rs` |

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
also makes destinations follow the page's own rule, "anything selected becomes the centre". Built with stage 3, or sooner by itself.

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
| WiGE | up from the ground = take off; past a drop, up = hold the level; down = land | 5; 2 a hex | TW 55-56 |
| Hover, ships, 'Mechs without UMUs, jump troops | never shown | | |

Taking off and landing are the same arrows at level 0, so they need no button. A waypoint keeps the level it was given. On a PC: Page Up and Page Down.

### 8c. Other ideas looked at

A slider beside the map: easier for ten levels, but away from the hex and one more panel. Buttons in the action bar: always reachable, but the bar has no free slot (Section 9c).
A dial round the hex: collides with the facing arrows. **The owner's arrows are the best of these**, because the choice belongs to a place on the map.

**Engine side:** `State` gains a level, for units that have one. To hold the cost: only levels that matter at a hex (ground, just clear of its cover, the current level, the chosen level) are searched for bots;
a person's picks ask about one hex at a time.

---

## 9. New actions and choices, and where they live

The owner, 2026-12-22: "Will need a list of Actions/choices created by the new units which will need to find homes." This continues
`INTEGRATION__UI_DECISION_HOMES.md` with the same homes, checked against today's play page.

**How often:** E most turns for that unit, S sometimes, R rare. **Have it:** Yes = the control exists and only needs new content; Part = an existing pattern, new button; No = new.
**Who:** Own = the unit's player on that unit's turn; Other = a choice made during the other side's action. **?** = its home is a question for the owner (Section 2).

### 9a. Before the battle, and deployment

| # | Action or choice | Units, modes | Who | Rule | How often | Have it | Home |
|---|---|---|---|---|---|---|---|
| N1 | Pick units by type and motive type | all | Own | | once | Part | Units page: a type filter beside class and tons |
| N2 | Crew skills under their own names (driving; anti-'Mech for infantry) | all but 'Mechs | Own | TW 40 | once | Yes | Configure window, the two skill boxes renamed |
| N3 | Second skill set or second crew member | LAM, QuadVee | Own | IO 106, 133 | once | Yes | Configure window (the command console's second warrior boxes) |
| N4 | Ammunition for vehicle bins and battle armor missiles, infernos and torpedoes included | vehicles, BA, ProtoMechs | Own | TW 140, 229 | once | Yes | Configure window, Ammunition |
| N5 | Which infantry starts aboard which carrier | infantry, BA, carriers | Own | TW 223-227 | once | No | Configure window of the CARRIER: "Carries", a pick list. Then they deploy as one |
| N6 | Which ProtoMechs form a Point | ProtoMechs | Own | TW 184 | once | No | Automatic in fives, in list order; drag in the team list to change |
| N7 | Starting mode | QuadVee, LAM | Own | IO 106, 133 | once | Yes | Configure window, Starting states |
| N8 | Starting level or depth | VTOL, submarine, UMU | Own | TW 54, 56 | once | Part | Deployment: the up / down arrows on the placed unit |
| N9 | Place several units in one hex | all | Own | TW 57 | S | Part | Deployment, a tap on a hex that has room |
| N10 | Place a Point's five members one after another | ProtoMechs | Own | TW 184 | once | Yes | Deployment, five placings in a row |
| N11 | Which trailers a tractor pulls | support vehicles (later) | Own | TW 205 | once | No | with N5, later |

### 9b. Movement phase

| # | Action or choice | Units, modes | Who | Rule | How often | Have it | Home |
|---|---|---|---|---|---|---|---|
| N12 | Cruise or Flank | vehicles, AirMech, WiGE | Own | TW 48 | E | Yes | from the route; the MP widget says Cruise / Flank |
| N13 | Go up or down | VTOL, submarine, UMU, glider, AirMech | Own | TW 54-56, IO 99, 108 | E | No | **the up / down arrows (question 8)** |
| N14 | Take off | WiGE, AirMech, glider, VTOL | Own | TW 54-55 | S | No | the up arrow at level 0 |
| N15 | Land | the same | Own | TW 54-55 | S | No | the down arrow; grey where it cannot land |
| N16 | Hold level past a drop | WiGE | Own | TW 55-56 | S | No | the up arrow |
| N17 | Hover in place | AirMech, glider | Own | IO 99, 108 | S | Part | Commit with no route: "Hover, 5 MP" instead of "Stand still" |
| N18 | Accept a skid, sideslip, crash, bog or terrain risk | vehicles, AirMech | Own | TW 60-68 | S | Yes | the hazard box before Commit |
| N19 | Charge (ram) | vehicles, QuadVee Vehicle mode | Own | TW 148 | S | Yes | Charge button by the target |
| N20 | AirMech ram, with a roll to dare it first | AirMech | Own | IO 112 | R | Part | the same button, "Ram"; the roll in the confirm box |
| N21 | **Convert to another mode** | QuadVee, LAM | Own | IO 106-107, 133 | S | No | **? question 12:** a second folder tab on the MP widget |
| N22 | Pick which mode | Standard LAM (3 modes later) | Own | IO 107 | S | No | the same tab steps through what is legal |
| N23 | Choose ground, jump, VTOL or UMU movement for the turn | BA, infantry, ProtoMechs, UMU 'Mechs | Own | TW 48, 214 | E | Part | the Jump folder tab, relabelled with the unit's other mode |
| N24 | Myomer booster | ProtoMechs | Own | TW 187 | S | Yes | the MASC question |
| N25 | **Board a carrier** (at the end of the carrier's move, same hex, takes the infantry's whole move) | infantry, BA | Own | TW 223-224, 226 | S | No | **? question 13:** "Board" by the friendly carrier on the map, as Charge appears by an enemy |
| N26 | Which carrier, when two are there | infantry, BA | Own | TW 223 | R | Part | a button by each |
| N27 | **Unload, and which squad** | carriers | Own | TW 224-225, 207 | S | No | **? question 13:** "Unload" by the carrier's ghost, one button a squad; Commit then says "Cruise + unload" |
| N28 | Which next hex they land in, when the carrier's hex is full or the carrier is large | carriers | Own | TW 57-58, 224 | R | Part | green hexes to tap, as in deployment |
| N29 | Drop jump troops in flight | VTOL with infantry | Own | TW 225 | R | Part | N27 |
| N30 | Jettison missile launchers so it can jump, or detach a weapon pack | IS battle armor | Own | TW 214, 225 | R | Part | inspector, Hex tab, "In this hex you can also" |
| N31 | Move or fire this turn, not both | heavy-weapon platoons with 0 MP | Own | TW 213 | E | Yes | nothing to press: moving greys the weapon, and the MP widget says so |
| N32 | Enter an enemy's hex, which ends the move | infantry, all | Own | TW 57 | S | Yes | the map; the hex shows as a last hex |
| N33 | Shake off a swarm by erratic driving | vehicles | Own | TW 222 | R | Part | the context button (vehicles never use Stand up) |
| N34 | Shake off a swarm by jumping or dropping prone | 'Mechs | Own | TW 222 | S | Yes | Jump and Drop prone, with the extra roll in the hazard box |
| N35 | Move the five members of a Point in any order | ProtoMechs | Own | TW 184 | E | Part | the chosen member's token; Next unit steps through the Point first |
| N36 | Enter a building, and on which floor | infantry, BA (later) | Own | TW 168-169 | S | Part | tap the building; the up / down arrows choose the floor |
| N37 | Unhitch trailers | tractors (later) | Own | TW 205 | R | Part | inspector, Hex tab |

### 9c. Weapon Attack Phase

| # | Action or choice | Units, modes | Who | Rule | How often | Have it | Home |
|---|---|---|---|---|---|---|---|
| N38 | Turn the turret | vehicles, quad ProtoMech | Own | TW 98-99, 105 | E | Yes | the torso-twist arrows, all six sides |
| N39 | Turn the second turret | about 15 vehicles | Own | TW 105 | R | Part | a second ring, shown when one of its weapons is chosen |
| N40 | Turn the torso all the way round | QuadVee | Own | IO 133 | E | Yes | the torso-twist arrows |
| N41 | Clear a jammed turret instead of firing | vehicles | Own | TW 195 | S | Part | a row in the Weapons tab, like Unjam; the turret's boxes read "jammed" |
| N42 | Repair one malfunctioning weapon instead of firing | vehicles, VTOL | Own | TW 195-196 | S | Yes | the Unjam switch; pick one |
| N43 | Fire at a unit in its own hex | infantry, BA | Own | TW 214 | S | Part | tap it as a target; needs question 10 |
| N44 | **Leg attack instead of firing** | infantry, BA | Own | TW 220-221 | S | Part | a box in the ring round the target, "Leg", exclusive with the weapons, as physical attacks are drawn |
| N45 | **Swarm instead of firing** | infantry, BA | Own | TW 220-221 | S | Part | the same, "Swarm" |
| N46 | Swarmers: attack the unit or the friendly riders on it | infantry, BA | Own | TW 220, 223 | R | Yes | targets as usual |
| N47 | Swarmers: let go | infantry, BA | Own | TW 220 | R | Part | inspector, Hex tab |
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
| N59 | **B-Pods and A-Pods against an infantry attack** | 'Mechs, vehicles | **Other** | TW 130 | R | No | **? question 14:** a standing order in the Weapons tab, "Use against infantry: always / battle armor only / never" |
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

**Count:** 73. Yes 30, Part 28, No 15. Of the 15 new ones, the up / down arrows take four and two are automatic.

### 9e. Where it would get crowded

- **The menu: nothing is added.** It holds looks, sound, game files and troubleshooting, and no turn action should go there.
- **More (the three dots), which opens the inspector's Hex tab.** Its list has Back up, Drop prone, Eject and Pick up a club, all 'Mech-only. New: jettison, let go, unhitch. Because a
  tank never sees the 'Mech ones, **no unit gets more than four**. Safe while it lists only what this unit can do now.
- **The context button** (left of Commit) is one slot for Stand up and Spot. Erratic driving fits there. Convert, Board and Unload do not: a prone LAM would want two at once.
- **The MP widget's folder tab** is the tight one. It is Jump in the Movement Phase and Flush later. A LAM wants Jump and Convert; UMU battle armor wants Jump and Swim. Two tabs, stacked, is the most
  it can hold on a phone. That is why take-off, landing and hovering went to the arrows and Commit.
- **The right side of a hex** can now hold facing arrows, the up / down pair and Unload buttons. Buttons about a unit go below it, as Charge does, so they do not meet.
- **A full hex:** up to four tokens and, with a swarm, more in one place. A 'Mech keeps at least half the hex and up to three others share the rest (the standing idea in
  `INTEGRATION__BATTLEROM_UI.md`). Riders and swarmers show as a small count on the carrier, not as tokens. The inspector's Hex tab already has "Pick one".
- **The unit strip:** a company with infantry is 20 chips or more. A Point is one chip with five dots; riders show inside their carrier's chip.
- **Weapon boxes:** a ProtoMech or squad has few, so they are less crowded than a 'Mech.

### 9f. Homes with no obvious answer

| Choice | Options | Pick |
|---|---|---|
| Convert (N21) | second folder tab; context button; More | second folder tab: costs MP, so it belongs with movement, and is lit while on |
| Board and Unload (N25, N27) | by the carrier on the map; More; drag the squad onto the carrier | by the carrier: visible only when legal, two taps |
| Several units in a hex (N43) | tap steps through, hold lists; a fan of tokens opens; always a list | tap steps, hold lists: no new window, and the list exists |
| B-Pods (N59) | standing order; popup | standing order: online play never waits on it |
| A Point's turn (N35, N53) | five plans, one commit each; one commit for all | one commit each, with "2 of 5": a mistake costs one, not five |

---

## 10. Build order

Sizes are relative: S is about one of last month's rules batches, M two or three, L five or so, XL more. Every stage: engine, page, tests, at least one bot able to play it, and
'Mech reference battles unchanged. It starts after the release and after Hydra's branch is merged, because stage 0 touches files that branch uses.

| Stage | What | Size | Needs | Playable at the end |
|---|---|---|---|---|
| 0 | **Groundwork.** `UnitKind`, the questions file, loud errors, the 105-ton test, `.blk` reader, unit and picture packs, credits | M | the release; Hydra merged | 'Mechs exactly as before |
| 1 | **Ground vehicles:** tracked, wheeled, hover; turrets, motive damage, vehicle criticals, skids, charges, 'Mech physicals against them, BV, armor picture, Princess and CASPAR | L | 0 | 1,044 combat vehicles, and most of the 150 small and medium support vehicles |
| 2 | **Several units in a hex:** stacking, picking, displacement, same-hex attacks allowed where legal | M | 1 | tanks beside 'Mechs |
| 3 | **Elevation:** VTOL, then ships and submarines with 'Mech UMUs (T17), then WiGE; the arrows; line of sight and physicals by level | XL | 1, 2 | every vehicle motive type |
| 4 | **Battle armor:** squads, all-round fire, leg attacks, swarms, brushing off, B-Pods | L | 2 (3 for the 23 VTOL and UMU suits) | combined arms |
| 5 | **Conventional infantry:** the damage converter, platoon attacks, all motive types; then field guns (688 platoons) | L | 4 | 1,900 or so platoons |
| 6 | **Carriers:** boarding, unloading, riding on Omnis, rolls when the carrier dies | M | 4, 5 | armored personnel carriers do their job |
| 7 | **ProtoMechs:** Points, boxes, frenzy, quads, gliders | M | 2 (3 for gliders) | all 86 |
| 8 | **QuadVees:** convert, Vehicle mode, two crew | S | 1 | all 13 |
| 9 | **LAMs:** 'Mech and AirMech modes | M | 3, 8 | 21 of 23 fully |
| 10 | **Infantry in buildings**, with backlog C2 | L | 5 | city fights |
| 11 | Hydra and Gladiator learn each type; large support vehicles, trailers, trains, gun emplacements, beast infantry | M to L | 1 to 10 | the rest |

**Why vehicles first.** Infantry alone needs stacking, same-hex fights and the damage converter before one platoon works. VTOLs need elevation. ProtoMechs need group turns. Ground vehicles need only
"not a 'Mech", which every other type needs too, and give 1,044 units people know. **Why QuadVees could jump the line:** after stage 1 they are the smallest stage. Say so if you want them early.

---

## 11. Riskiest parts

1. **Elevation in the movement search (stage 3).** The search's speed work assumes a place is a hex and a facing. A careless extra dimension slows every bot. Guard: units without elevation keep today's
   exact code path; time it with the stress harness.
2. **Same-hex fights (stages 2 and 4).** Eight places refuse them on purpose, and direction, range and arcs have no meaning at range 0. Infantry breaks that everywhere at once.
3. **Damage against infantry (stage 5).** Every weapon in the game needs an answer. A missing one must be an error, not "normal damage".
4. **Bots shooting at the new units (every stage).** A 'Mech bot that prices a platoon by its "armor" will waste a Gauss rifle on it or ignore it.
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
- **New reference battles:** one per motive type, one mixed company, one deep-water map (T17 asked for one), each bot against vehicles it cannot drive.
- **Page:** the arrows on a destination at the map's right edge, on an upright phone, with units on both neighbours, in 2D and 3D; a hold that is let go on a named level stops there, on a slow phone too; picking each of four units in a hex by touch.
- **Online:** both seats end with the same state after a battle with every type; reconnect in the middle of a Point's turn.
- **Speed:** 'Mech battles no slower; a 12-a-side mixed battle on a phone.

---

## 13. Taken as decided, without asking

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
| Height of a submarine for line of sight | TW 99 | 3 |
| Sideslipping into infantry; sideslip and buildings | TW 67-68 | 1, 3 |
| Falling under water: is the damage halved once or twice | TW 57 | 3 |
| Extra +1 for a jumping squad entering a building: in the example, not the rule | TW 168-169 | 10 |
| 0-MP platoons making anti-'Mech attacks | TW 213, 220 | 5 |
| Survival rolls of infantry on a destroyed ship | TW 223-224 | 6 |
| Large support vehicles and 100-ton-plus carriers carrying battle armor | TW 223, 227 | 6, 11 |
| Which column a frenzy uses against a vehicle | TW 187 | 7 |
| Myomer booster: the text and the example read differently | TW 187 | 7 |
