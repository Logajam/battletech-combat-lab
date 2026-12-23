# Buildings: the Core option and the Core/TW hybrid (both built, both off by default), 2026-12-22, fitted to the vehicle code and checked rule by rule 2026-12-23

The owner, 2026-12-22: "We'll go for 2 Options.  Core rule compliant, which works with mechs only, with other units not being able to enter buildings,  And Core/TW hybrid in the house rule section.  Turning on one turns off the other." Then: "Go ahead
and code the core rules only buildings.  Option is default off.  The hybrid will build off of them anyways, it just needs to consider more interactions.  If something needs an answer that causes a hang up, build a switch and build around it."

**His answers to the four questions, the same day, and to three more on 2026-12-23** (Section 7): the class by strength; Core's damage rules in the hybrid too; a weight limit on who gets in; floors for infantry, with the up and down arrows. Sections 1, 5, 6 and 9 follow them.

Pages: Core = Core Rulebook, TW = Total Warfare, TO:AR = Tactical Operations: Advanced Rules. All in our own words.

Contents: 1 the short of it; 2 which class is which type; 3 the two options; 4 the Core option as built; 5 the hybrid, rule by rule; 6 what the hybrid does to each unit; 7 switches, and the questions he answered; 8 decided while building; 9 build order for the hybrid; 10 not in either; 11 doubts, and what the hybrid does not settle yet.

## 1. The short of it

- **Both options off (the default):** a building is what it is today, a solid block with a roof.
- **Core option:** 'Mechs force their way in, buildings are damaged and fall, by Core pp.130-137. Built, switch `CORE_BUILDINGS`, off.
- **Hybrid option:** the same buildings, plus infantry on its floors, vehicles and the other unit types. **Damage is Core's: it does not add up over the game.** Built 2026-12-23 (`engine/core/src/hybrid_buildings.rs`), switch `HYBRID_BUILDINGS`, off. It does something new only where other unit types play (`VEHICLES`). What is not in yet: Section 10.
- **The matchup:** compare what the building can carry and how hard it falls, not its name. Core's Light is as strong as TW's Medium.

## 2. Which Core class is which TW type

The owner's hint: match the classes to TW's classification and Construction Factor (CF). Maps give a TW type and a CF; Core wants one of six classes.

**Three things both books give a number for:**

| Core class | Threshold / Destroy Check | Its roof holds (Core p.134) | A collapse does, per level (half the Threshold, p.137) |
|---|---|---|---|
| Civilian | none: any damage | nothing | nothing |
| Light | 8 / 7+ | a light 'Mech, 35 t | 4 = CF 40 |
| Medium | 10 / 9+ | a medium, 55 t | 5 = CF 50 |
| Heavy | 14 / 10+ | a heavy, 75 t | 7 = CF 70 |
| Hardened | 16 / 11+ | an assault, 100 t | 8 = CF 80 |
| Castle Brian | 20 / 13+ | anything | 10 = CF 100 |

In TW the roof holds as many tons as the building has CF (p.176), and a collapse does a tenth of the CF, and the same again for each level above the unit (p.176; Core counts only the levels above, and a standing 'Mech as two levels tall, so TW's collapse always does more). So the roof and the collapse both turn a Core class into a CF, and they agree up to Heavy.

**TW's own types (p.166):** Light CF 1-15, Medium 16-40, Heavy 41-90, Hardened 91-150; the usual CF is 15, 40, 90 and 120.

| TW type and CF | Core class, **by strength** (the default) | Core class, by name | Building hexes on our maps (9,113 on 120 maps) |
|---|---|---|---|
| Light, up to 15 | **Civilian**: 15 tons on the roof is no 'Mech at all, and nearly any hit flattens it | Light | 1,054 |
| Medium, 16-40 | **Light**: holds 35 t, a collapse of CF 40 | Medium | 2,731 |
| Heavy, 41-65 | **Medium**: holds 55 t | Heavy | 635 |
| Heavy, 66-90 | **Heavy**: holds 75 t | Heavy | 3,166 |
| Hardened, 91 and up | **Hardened**: holds 100 t and more | Hardened | 1,527 |
| Fortress (TO:AR), its CF counted twice | nearly always **Hardened** | by its type | about 128 |

**By name is one step off for the two small types.** A TW Light building would be Core Light: Threshold 8 and a roof for 35-ton 'Mechs, when TW gives it 15 tons. That is why strength is the default, and the owner's choice ("Being able to say a light building acts as if it has 35 CF is fine."). The setting `BUILDING_CLASSES` turns to names.

**A Core class as a CF.** Where a TW rule needs a number, the class gives the tons its roof holds: Civilian 15, Light 35, Medium 55, Heavy 75, Hardened 100, Castle Brian no limit. It never falls during a battle.

**How many average volleys it takes.** For volleys of 15 to 40 points, the CF that falls after the same number of attackers as Core's check, on average: Light about 20-25, Medium 45-55, Heavy 85, Hardened 145. So on shots alone the books agree with
the strength reading, except that Core's Hardened is a touch tougher.

## 3. The two options and how they fit the game

- **Core buildings** sits in the Options tab, folder Buildings, with the class reading under it (greyed out while it is off).
- **Hybrid buildings** sits in House rules. **Turning one on turns the other off**; both may be off. In a settings file with both true the hybrid is the one that is played: it holds all of the Core option.
- The Core option stays 'Mechs only even when other unit types are in the battle: for them a building is solid, with a roof (Core pp.131, 143 lets a vehicle into a garage only, and maps do not mark garages).
- One engine for both. `buildings.rs` holds every rule; the hybrid adds per-unit rules and floors beside it, and changes none of the Core paths. The place inside a building ("0810i") is already a place any unit can stand in.

## 4. The Core option as built

| Rule | Core | In the game |
|---|---|---|
| Going in | p.132 | +1 MP, at ground level; from outside only. Up only by jump jets; roofs join roofs |
| Forced entry | pp.132-133 | piloting roll at +1; failed: no fall, a Destroy Check at once. A 'Mech forces its own weight class and less. The Entry button also lets it **fail on purpose** ("Smash") |
| Careful entry | p.133 | one hex straight ahead as the whole move, Running, no roll, any class but Castles Brian |
| How many fit | p.132 | one inside and one on the roof; one in all for a one-level building |
| Roof too weak | pp.134-135 | Destroy Check on arrival, +2 for each class over |
| Damage | p.135 | each attacker's damage in a phase against the Threshold, then 2D6, +1 for each 10 past 20. A check it passes forgets the damage |
| Shot at inside | p.136 | +2; a one-level building gives partial cover instead, and what the cover stops hurts the building |
| Collapse | pp.136-137 | half the Threshold for each level overhead; the one on the roof falls all the way; rubble |
| Civilian | pp.130, 132 | falls to any damage and to any 'Mech; no roll |
| Bots | - | all six walk into buildings, price a weak roof as a risk, and shoot at 'Mechs inside. None attacks a building for its own sake |

Reaches people as: a building you are in turns to glass in 3D and shows a small pair of 'Mechs in 2D when one is on the roof; INSIDE on the unit; class, Threshold and Destroy Check number in the Hex tab.

## 5. The hybrid, rule by rule

His order of books holds: Core first; "Core rules only cover mechs. Rules for other units still follow from TW and onward"; and TW's own per-unit exceptions win ("Use all four"). The hybrid is a house rule, so where the two make a worse game together it may choose.

| Question | Core | TW | **The hybrid takes** | Why |
|---|---|---|---|---|
| **Does damage add up?** | no: a volley under the Threshold does nothing, ever | yes: every point comes off the CF | **Core, for everyone** | The owner: "Use Core rules damage.  Infantry can be SOL." Threshold, Destroy Check, and a building that stands forgets the phase. Nothing is kept from turn to turn |
| **When does it fall?** | Destroy Check | CF gone | **Core** | as in the Core option |
| **Can infantry hurt it?** | no: attacks by its infantry cards do nothing to any building, a civilian one included (pp.135, 146) | yes, like anyone | **yes, by Core's Threshold:** each unit is one attacker, its damage in the phase is held against the Threshold, then the Destroy Check; short of it, nothing | The owner, 2026-12-23, on "Infantry can be SOL": "Means that if the infantry can't do enough damage to hurt a building they're shit out of luck." At most, 28 riflemen do 15, machine gunners 16, an SRM platoon of 24 does 12 (TW p.216). **Every trooper's shot hits**, as every missile does ("Let them hit.  We'll just follow core rules cluster damage."), and **any damage flattens a civilian building** ("Let it be flattened, just to be consistent with rules."; both 2026-12-23) |
| Class during play | fixed | the type is fixed, the CF falls | **fixed** | there is no CF to wear down |
| 'Mech going in | +1 MP, roll at +1, its own class or less | +1 to +4 MP, roll 0 to +5, any building; damage to the 'Mech on a failure | **Core** | One cost to remember, and Core comes first for 'Mechs |
| Shot at inside | +2 to hit | no modifier; the building takes CF/10 off each hit | **Core's +2, for every unit type** | Both together would count the walls twice; and taking CF/10 off each hit makes a cluster weapon useless against a Hardened building |
| **Infantry inside, shot at from outside** | - (cards only: a harder Destroy Check for the card) | nobody aims at them: they aim at the building, on the floor the infantry is on, and the infantry takes part of what the building takes (p.172) | **aimed at like any unit, at +2, and TW's share of the damage by the building's type** (Section 5a) | The owner, 2026-12-23: "Target the infantry, Give infantry the +2, and give them the TW damage reduction based on building type." The building itself takes nothing from such a shot, as from a shot at a 'Mech inside (confirmed 2026-12-23) |
| Vehicle going in | garage only | any building, any weight, ground floor, a driving roll; damage and a motive roll on failure | **Core's price and roll** (+1 MP, driving roll at +1), **Core's weight class limit** (Section 5b) and a Destroy Check on a failure; from **TW** that it may go in at all, ground floor only, and the motive roll | His third answer: "IIRC you needed to have a certain weight class to enter a building." TW has no such limit; Core's keeps one table for everybody with an engine |
| VTOL, WiGE, ships | a VTOL card never lands (p.143) | never inside (p.167); a VTOL may land on a roof (p.54) | **TW** | TW's per-unit rule |
| Infantry going in | 1 MP, no roll; motorized and mechanized stay outside, garages apart (p.143) | 1 MP; mechanized 2, ProtoMech 2; no roll (p.168) | **TW** | TW's per-unit rule: motorized and mechanized get in |
| **Infantry on upper floors** | "inside", on no particular level (p.143) | a floor each, 1 MP a floor (p.169) | **TW: floors** | The owner: "Add floors, use the VTOL up down arrows". Section 5c |
| Roof | Destroy Check by class | falls at once when the tons pass the CF | **Core**; units that share a roof or a floor add up their weight classes, light 1 to assault 4, infantry nothing; +2 for each class over what the building holds (p.134) | The owner, 2026-12-23: "add up the weight classes on the roof (1 for light 2 for medium...)" |
| VTOL, WiGE over or on a building | a VTOL card never lands | a WiGE over it brings it down if a quarter of its tons is over the CF (p.168) | **a WiGE passing over counts as a light unit**, so only civilian buildings fall; landed on the roof, either counts its own class. A WiGE may pass onto a building one level up or down and keeps its 1 above it | The owner, 2026-12-23: "A wige counts as a light unit if it passes over a building." |
| Artillery and other blasts, on the building | once (pp.135, 155) | double for the floor hit (p.173) | **once.** Aimed at the ground of the hex: the building and those inside; aimed at the building: the roof | The owner, 2026-12-23: "Arty will do single damage vs buildings." |
| Ramming by a vehicle | a 'Mech cannot charge one; it may fail its entry on purpose (p.133) | may charge it (p.148) | **no charge; a tank may drive in and fail on purpose, as a 'Mech may** | The owner, 2026-12-23: "No charges, They can drive through it like a mech attempting to collapse it though." |
| Basements | none | a 2D6 table | **none** | Core dropped them; a hidden roll that swallows a 'Mech adds a table and a state to every building for a rare event |
| Collapse damage | half the Threshold for each level above; conventional infantry in the hex is destroyed outright, battle armor as a 'Mech one level tall (pp.137, 145) | CF/10, and again for each level above; three times for infantry, twice for battle armor and mechanized (p.176) | **Core's amount for each level above the floor the unit is on, plus the fall; no multiples** | The owner took the multiples out, 2026-12-23. A point is a trooper (TW p.176: as an attack from infantry); the fall is TW p.151 |
| Fortress, Castle Brian | 20 / 13+ | TO:AR: capital scale | **Core's Castle Brian** and a CF counted twice | No capital scale in the game |

**What changes play most:** (1) infantry in a Hardened building takes nothing from direct fire outside, and no siege wears the building down: go in after it, or bring the building down with a volley of 16 or more and an 11+ (easier by 1 for each 10 points past 20);
(2) tanks can drive into buildings of their weight; (3) infantry chooses its floor.

**A worked case.** A building with CF 40 on the map (TW Medium, Core Light) and a rifle platoon on its second floor. An LRM 20 at the platoon, +2 for the building, hits with 12 missiles. The platoon's share is 50%, 6 points, which TW's table for missiles turns into 2 troopers; the building takes nothing.
The same LRM 20 at the building hits with all 20 (Core p.135): over the Threshold of 8, so at the end of the phase it falls on a 7+; if it stands, it is as good as new.

### 5a. How much less infantry inside takes

| Core class (by strength) | TW type | Shot at from outside (TW p.172) | Attacked from inside the same building (TW p.175) |
|---|---|---|---|
| Civilian | Light | 75% | 100% |
| Light | Medium | 50% | 100% |
| Medium, Heavy | Heavy | 25% | 75% |
| Hardened | Hardened | nothing | 50% |

- The share is taken from the attack's damage, halves rounded up (p.172). It goes by the TW type on the map.
- **Then the usual infantry table** (TW p.216) turns points into troopers: direct fire a tenth, cannon clusters a tenth + 1, pulse a tenth + 2, missiles a fifth, rounded up. TW's own example: a large pulse laser on a Medium building passes on 5, 3 troopers; an AC/20 passes on 10, 1 trooper.
- **Machine guns and flamers lose their edge from outside:** a weapon that sprays counts as ordinary direct fire at its normal damage (pp.172, 216-217). **Inside the same building** battle armor's do all their dice (a platoon's are another type, the owner says, and stay on the platoon's own table), no share taken off, at +2 to hit (the owner, 2026-12-23: "Full damage, still a +2 to hit"; TW p.175 halves the dice).
- **'Mechs and tanks against infantry in their own building** (the owner, 2026-12-23: "Need point blank weapons, if the Infantry is on the same level as the mech or tank.  Else can still do a stomp attack if the infantry is on the ground floor."): no ordinary weapons on ANY floor: "Non infantry units can not shoot into their own hexes, and I'm not going to make an exception.  The best they can do is activate some A-pods." So TW p.175's exception for buildings is out. What is left: pods (Core p.146), and a 'Mech's kick or stomp on the ground floor (TW p.147). The roof and every floor are the same hex for this.
- **Between roof and inside:** +2 against infantry inside, nothing against infantry on the roof, and the shares from outside apply (confirmed 2026-12-23).
- **Where a shot from another floor lands:** TW's tables (p.175).
- **Infernos:** the building's type sets the share of the missiles that count (p.142). **Standing in a burning building:** TO:AR p.43, for a unit without heat: moving into or ending its move there, 8+ on 2D6 or it is destroyed. TW itself has no rule for it; Core's cards take 10 (p.148).
- **Battle armor** takes the share in groups of 5, each on a random trooper (p.172).
- Double damage in the open (p.216) does not apply inside.
- An attacker who cannot see the infantry's floor can aim at the building only (p.172).
- **Blasts on the people inside take no share off**, whatever the building: "Give it all to them.  But not doubled." (the owner, 2026-12-23). One trooper a point, where TW takes two (p.216). Everyone on the floor it bursts on takes all of it, those on the next floors up and down half (p.173).
- Checked against the rules library's summary of these pages and the official errata sheet (v11.01), which confirms the 75% for Heavy and the halved dice from inside. Not against the printed pages.

### 5b. Who may force a way in

| Weight class | Core, forcing in (p.131) | TW (pp.167-168) |
|---|---|---|
| Light, 20-35 t | Light | any building, no limit by weight; a harder roll for a harder type |
| Medium, 40-55 t | Light, Medium | the same |
| Heavy, 60-75 t | Light, Medium, Heavy | the same |
| Assault, 80-100 t, and superheavy | Light to Hardened | the same |

- Any 'Mech or vehicle may go into a civilian building (it falls). Infantry goes in and out without harming it (Core p.143). Nobody forces a Castle Brian. Working triple-strength myomer counts as one class heavier (p.133).
- **Careful entry gets round the limit** (p.133): one hex straight ahead as the whole run, any class but a Castle Brian. A superheavy cannot.
- **Built** for 'Mechs in the Core option (`buildings.rs` `limit_of`, `can_be_forced`, `careful_entry`). For vehicles in the hybrid: the same table by tonnage, no careful entry (it is a 'Mech's rule). Vehicles under 20 tons count as Light.
- Infantry and ProtoMechs: no weight limit in either book.
- In TW weight matters above the ground floor only: a floor or roof falls when the tons on it pass the CF (p.167).

### 5c. Floors

**The rules (TW pp.168-170).** Floor 0 is the ground, the roof is above the last. Foot, jump and motorized infantry and battle armor: 1 ground MP to go in and 1 for each floor; mechanized infantry and ProtoMechs 2. In and up in the same turn if the MP last. From a neighbouring hill or
building, in at the level they stand on. Out without jumping: one level of difference at most. Battle armor and jump platoons that jump may go in at any floor above the ground up to their Jumping MP above where they started, if they saw that floor before moving; that ends their move and needs an Anti-'Mech roll (p.168). 'Mechs and vehicles stay on the ground floor.
Stacking counts by floor. Fighting between floors: +1 for each floor or hex between and for the target's own, +3 at most, no sight past two between (pp.117, 175), on top of the +2 for being inside (the owner, 2026-12-23: "I'm cool with a difference between floors adding additional +1's"). A floor holds what its roof holds, by weight classes added up, and too much is Core's Destroy Check, like a roof.

**The control: the arrows designed for VTOLs and submarines** (`INTEGRATION__UNIT_TYPES_PLAN.md` Section 8), one control for all of them. The owner's design stands: on the right of the hex, like the facing arrows but larger, a number between them.

| | A VTOL, a submarine | Infantry in a building |
|---|---|---|
| Shown | at every hex | only at a building hex it can be in |
| Up, down | the next elevation | the next floor; past the last floor, the roof |
| The number | the elevation | the floor, 0 for the ground |
| Dark grey | out of MP, or may not be there | out of MP, the floor is full, or there is none |
| Aiming | - | nothing: whoever shoots picks the unit, or the building |

*So that both use one:* the page asks the engine which levels the planned hex has, and gets a list of `{level, mp, allowed}`; the answer it sends carries `level`. The arrows know nothing of rotors or stairs. `level` is absolute, as the map counts its hexes and as `Flight::at` counts elevation;
the page writes a floor as its number above the building's ground.

*How far the vehicle work is (on `main` since 2026-12-23, setting `VEHICLES`, off):* every unit type fights in the engine, submarines under water included (`dive.rs`, whose depth the same arrows are to set); the page has not been touched, so **the arrows still do not exist**. A VTOL flies at one elevation the engine picks at the start
(`flight.rs` `cruising_level`); "choosing their height by hand" is on its not-built list (backlog C6b). What is there to build the arrows on: `Flight::plan`, the elevation it means to fly at, which an answer's `level` would set, and `Flight::at`, where it is. Whichever comes first builds the arrows in the form above,
in `play_questions.js` beside `arrowRing`; the other adds its list of levels.

*In the engine, as designed on the vehicle code and built so* (`Mech::floor`, `los::Rides::Floor`; the floor is the unit's, not `InfantryData`'s, because ProtoMechs have one too) (the owner, 2026-12-22: "Now that the vehicle session is much farther along, have the building work conform to it."):

| What floors need | What the vehicle code has | So |
|---|---|---|
| Where a unit's feet are | `los::Rides`: `Ground`, `Surface`, `Skim`, `Air(level)`, asked through `Battle::level_at` | one more, `Floor(n)`: the inside's ground level + n. Sight, blasts and falls ask `level_at` already |
| Two a side and four in all on each floor | `hex_share.rs` counts who shares an elevation (TW p.57), by `level_at` | nothing to add: floors are elevations |
| The floor a platoon is on, and the one it wants | `InfantryData`, with its own save code | two numbers there, as `at` and `plan` are in `Flight` |
| MP by floor | `Mover::Foot`, searched hex by hex; `infantry::step_cost` | the way in and the floors in one step's price (1 + floors, mechanized 2 each); up and down without leaving the hex is a step of its own |
| Who may go in | `GroundLimit::buildings`, from `buildings::limit_of`; today -1, never, for everything but a 'Mech | the hybrid gives tanks their weight class there (5b), and `terrain_rules::step_cost` lets the movers it names through |
| Losses inside | `infantry_fire.rs` turns points into troopers by weapon class | the share of 5a is taken before it |
| Carriers, riders | `carriers.rs`; riders rolling to stay on as they drive in (TW p.227) are on its not-built list | with H2 |

The place inside a building stays one ("0810i"). Whoever asks who stands there asks for the floor too.

## 6. What the hybrid needs from each unit type

| Unit | Goes in | Inside | When it falls |
|---|---|---|---|
| 'Mech | Core, as built | as built | as built |
| Tracked, wheeled, hover | its weight class and lighter (5b): +1 MP and a driving roll at +1; a failure, also on purpose, is a motive roll and a Destroy Check | ground floor, turret works, +2 to hit | collapse damage; on the roof, the fall only, as a 'Mech (Core p.137) |
| Conventional infantry, battle armor | 1 MP (mechanized 2), no roll, any class; then 1 a floor | the shares in 5a; its attacks count against a building like anyone's | the damage for the floors above it, and the fall; battle armor riding a unit by TW's rule for riders (p.227), and off only if the carrier falls |
| ProtoMech | 2 MP, no roll | +2 to hit | as a 'Mech, on its own hit table |
| VTOL, WiGE | roof only, as its own weight class; a WiGE passing over is a light unit | - | falls |
| Gun emplacement | is the building | TO:AR | goes with it |

## 7. Switches, and the questions he answered (2026-12-22)

| | Question | His answer | So |
|---|---|---|---|
| **1**, switch `BUILDING_CLASSES` | A map building's class from its strength (CF) or its name? | "That's fine.  Being able to say a light building acts as if it has 35 CF is fine." | **strength**, the default as built. The switch stays |
| **2**, hybrid | Does damage add up over the game (TW), or is each phase its own (Core)? | "Use Core rules damage.  Infantry can be SOL." | **Core.** The ledger is out of the design. The suggestion was the other way |
| **3**, hybrid | May tanks force a way into any building their weight class allows, or garages only? | "Entrance.  IIRC you needed to have a certain weight class to enter a building.  That's built in?" | Yes: Core's rule, built in for 'Mechs. **Tanks get the same limit** (5b) |
| **4**, hybrid | Infantry on a chosen floor, or only inside and on the roof? | "Add floors, use the VTOL up down arrows" | **floors** (5c). The suggestion was the other way |
| **5**, hybrid, 2026-12-23 | Does infantry fire do nothing to buildings? | "Means that if the infantry can't do enough damage to hurt a building they're shit out of luck." | It counts like anyone's, by the Threshold. The first reading (nothing at all) was wrong |
| **6**, hybrid, 2026-12-23 | Tanks get Core's weight class limit too, in neither book? | "Same thing I'd do." | **yes** (5b) |
| **7**, hybrid, 2026-12-23 | Does artillery do a building double damage? | "Arty will do single damage vs buildings.  Part of the explanation text was that mech scale buildings are tough." | **once** |
| **8**, hybrid, 2026-12-23 | His notes on the 67 rules, row by row | quoted in Sections 5 to 6 where they decide something; the rest: riders "we'll skip the falling off part unless the mech falls down"; saws and tools "Stub it", plasma "as per against a non heat tracking unit" (TW p.139: rifle 10 + 2D6, cannon 3D6); infantry "can still shoot" a civilian building; careful entry "would pop up as an option"; Castles Brian "Good enough for now. may have to revisit."; tanks onto roofs "Core for tanks too.  Except WiGEs" | in |

His two questions in them: a building can be punched and kicked (always hits, Core p.135, TW p.171), and the page offers it (Section 8, 14); a wall is a hex nobody enters willingly, that can be walked along on top, and a push into it is a Destroy Check (Core p.131).

A 1-level building with a 'Mech in it still has room for six other units, as he counts it: two enemies on the ground and two on the roof, one friend on each, the 'Mech standing on both levels. TW's stacking by elevation (p.57, `hex_share.rs`) gives the same.

## 8. Decided while building (the owner can overrule any)

1. A fortress hex counts its CF twice (it takes half damage, TO:AR p.113). No map building is read as a Castle Brian: the rules for one are in, but maps do not name any.
2. A gun emplacement hex is a solid wall: nobody goes in; a 'Mech pushed at it gets Core's check for walls (p.131).
3. A 'Mech that enters the map through a building hex starts inside, by forced entry. Nobody is placed on a roof that will not hold it, and nobody inside: Core allows that only when the mission says so (p.132).
4. A jump goes through a civilian building, and brings it down, only when it cannot clear it.
5. A blast treats the buildings in the hexes around it as it treats the one it hits: the building and those inside, not the roof.
6. When a building falls round a 'Mech in the middle of its move, it plans the rest again with the MP it has left, as after a mine.
7. A 'Mech stopped by that (or by a mine) in a hex another 'Mech stands in pushes it out, as a fall there does. The book has no rule. This one also holds with the option off.
8. Several 'Mechs' damage never adds up (Core says each attacker's), and a building that stood forgets the phase.

**Core option, in a battle with other units** (2026-12-23, on the joined branch, Section 9). Core gives no rules for them, so these follow his "other units not being able to enter buildings":

9. Tanks, infantry and ProtoMechs go round. A push against a building does not move a tank (a 'Mech goes inside); one that has to make room and has only the building behind it is lost, as in front of a cliff.
10. Jumpers may land on a roof that is not civilian. They do not crash through a civilian building as a 'Mech does: too high for the jump, it is in the way.
11. A VTOL or WiGE flies over a building it clears, puts no weight on it and does not fall with it. Landed on the roof, it does both.
12. Infantry riding on a 'Mech, or swarming it, is carried in with it. It cannot get off in there by choice; shaken off, it stands inside, is hurt by a collapse like any other unit, and walks out.
13. From inside a building of two levels or more a VTOL straight above is out of sight, as someone on the roof is.

**Both options, on the page** (2026-12-23):

14. A blow at the building beside a 'Mech: a punch, a kick, or what it holds, where the building stands at the height of that limb. It always hits, and one unit's blows of the phase count together against the Threshold. Never at the building the 'Mech is in, lying down, or by a push. With no enemy to hit the page asks
only where it plainly means something: an enemy in or on that building, or the 'Mech's own weapons hit it this turn. Otherwise every 'Mech in a city would be asked every turn. With an enemy in reach the buildings are always among the targets.
15. A person's infantry goes up or down only where the arrows say; with no choice it stays on the floor it comes to: the ground floor, or for a jump the lowest it sees. Roof and floors are one scale: the step above the top floor is the roof.

## 9. Build order for the hybrid

Needs hex sharing (spec S1-S6) and at least one other unit type: **both are in the vehicle code now.**

**Finished on its branch, not merged** (the owner, 2026-12-23 11:54 UTC: "it can complete work on its branch.  just can't merge until the vehicle side merges its updates."). `claude/buildings-hybrid` is joined with the vehicle session's website branch, because the floors use that branch's up and down arrows: one set for heights, depths and floors.
Before the merge: the vehicle session's own merge to `main`, then join `main`, run everything again, and the rule certifications (Change Record CR-BUILDINGS-HYBRID).

**Built 2026-12-23**, H1 to H4 but for what Section 10 lists; the Change Record's CR-BUILDINGS-HYBRID says how it was checked.

| Step | What | Size |
|---|---|---|
| H1 | **in:** the option, and the two that turn each other off; a person's punch, kick or club at a building (both options) | S |
| H2 | **in:** tracked, wheeled and hover vehicles: in by weight class, inside, out, collapse; WiGEs over low roofs | M |
| H3 | **in:** infantry, battle armor and ProtoMechs: in, floors, jumping in, being aimed at, the shares in 5a, fighting inside, fire; the up and down arrows for a person's (`types_choice.rs` `floors`, `play_types.js`), a bot's go where they see the most | L |
| H4 | **in:** bots go in and pick floors, price the walls, a weak roof and a door to break down, and keep out of civilian buildings their own infantry is in. Not in: bringing a building down on somebody | M |
| H5 | Gun emplacements as units, turrets | M |

## 10. In neither yet

Starting a battle inside a building; bridges, fuel tanks and elevators (20 maps with buildings are refused for these); garages and turrets (maps do not mark them); fire spreading from building to building; bots shooting at a building to bring it down.

**In the hybrid, not built:** going from an upper floor straight onto a hill or a building next door (TW p.169: the way out is by the ground floor now); battle armor with VTOL movement flying in at a floor; QuadVees on their tracks, large support vehicles and trains (they stay out);
riders rolling to stay on when their carrier drives in (the owner: skip it unless the 'Mech falls); TW's tables for where a shot from another floor lands on battle armor (p.175; a trooper is a trooper).

## 11. Doubts, and what the hybrid does not settle yet

From reading TW's building chapter rule by rule beside Core (2026-12-23). **The owner settled three of them the same day** (infantry against civilian buildings, a platoon's hits, blasts on infantry inside: Sections 5 and 5a). The rest is built as the right-hand column says; he can overrule any.

**Not settled**

| Question | Core | TW | Suggestion |
|---|---|---|---|
| More than half of a large building gone | the rest stands; the rule is for bridges (p.131) | the rest falls (pp.167, 176) | Core |
| A tank skids into a building | pushed in, a Destroy Check (p.133) | a skid hits like a charge (p.63) | as a push |
| Punches and kicks at vehicles and infantry inside | allowed at 'Mechs (p.136) | not from outside (p.171) | vehicles as Core does 'Mechs, infantry from inside only |
| Infantry in a civilian building that falls | a platoon dies, battle armor takes 5 a level from 4 levels up (p.146) | - | Core; Section 5's formula would do nothing there |
| A ProtoMech's 1 point to each hex and floor | - | yes (pp.168-169) | dropped: it only ever matters in a civilian building |

**Unclear in the book, or in our summary of it**

- Blasts over seven hexes: the floors next to the target floor take full damage, not half (p.173).
- Jumping in: the example adds +1 for the jump (p.169), the rule does not (p.168).
