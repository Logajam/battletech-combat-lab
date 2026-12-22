# Buildings: the Core option (built) and the Core/TW hybrid (design), 2026-12-22

The owner, 2026-12-22: "We'll go for 2 Options.  Core rule compliant, which works with mechs only, with other units not being able to enter buildings,  And Core/TW hybrid in the house rule section.  Turning on one turns off the other." Then: "Go ahead
and code the core rules only buildings.  Option is default off.  The hybrid will build off of them anyways, it just needs to consider more interactions.  If something needs an answer that causes a hang up, build a switch and build around it."

Pages: Core = Core Rulebook, TW = Total Warfare, TO:AR = Tactical Operations: Advanced Rules. All in our own words.

Contents: 1 the short of it; 2 which class is which type; 3 the two options; 4 the Core option as built; 5 the hybrid, rule by rule; 6 what the hybrid does to each unit; 7 switches and open questions; 8 decided while building; 9 build order for the hybrid; 10 not in either.

## 1. The short of it

- **Both options off (the default):** a building is what it is today, a solid block with a roof.
- **Core option:** 'Mechs force their way in, buildings are damaged and fall, by Core pp.130-137. Built, switch `CORE_BUILDINGS`, off.
- **Hybrid option:** the same buildings, plus infantry, vehicles and the other unit types, and **damage that adds up over the game**. A design; it needs those unit types first.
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

In TW the roof holds as many tons as the building has CF (p.176), and a collapse does a tenth of the CF for each level (p.177). So the roof and the collapse both turn a Core class into a CF, and they agree up to Heavy.

**TW's own types (p.166):** Light CF 1-15, Medium 16-40, Heavy 41-90, Hardened 91-150; the usual CF is 15, 40, 90 and 120.

| TW type and CF | Core class, **by strength** (the default) | Core class, by name | Building hexes on our maps (9,113 on 120 maps) |
|---|---|---|---|
| Light, up to 15 | **Civilian**: 15 tons on the roof is no 'Mech at all, and nearly any hit flattens it | Light | 1,054 |
| Medium, 16-40 | **Light**: holds 35 t, a collapse of CF 40 | Medium | 2,731 |
| Heavy, 41-65 | **Medium**: holds 55 t | Heavy | 635 |
| Heavy, 66-90 | **Heavy**: holds 75 t | Heavy | 3,166 |
| Hardened, 91 and up | **Hardened**: holds 100 t and more | Hardened | 1,527 |
| Fortress (TO:AR), its CF counted twice | nearly always **Hardened** | by its type | about 128 |

**By name is one step off for the two small types.** A TW Light building would be Core Light: Threshold 8 and a roof for 35-ton 'Mechs, when TW gives it 15 tons. That is why strength is the default. The setting `BUILDING_CLASSES` turns to names.

**How many average volleys it takes.** For volleys of 15 to 40 points, the CF that falls after the same number of attackers as Core's check, on average: Light about 20-25, Medium 45-55, Heavy 85, Hardened 145. So on shots alone the books agree with
the strength reading, except that Core's Hardened is a touch tougher.

## 3. The two options and how they fit the game

- **Core buildings** sits in the Options tab, folder Buildings, with the class reading under it (greyed out while it is off).
- **Hybrid buildings** will sit in House rules. **Turning one on turns the other off**; both may be off. In the settings file that is one check in one place: with both true, the hybrid is the one that gives way, and the log says so.
- The Core option stays 'Mechs only even when other unit types are in the battle: for them a building is solid, with a roof (Core pp.131, 143 lets a vehicle into a garage only, and maps do not mark garages).
- One engine for both. `buildings.rs` holds every rule; the hybrid adds a CF ledger and per-unit rules beside it, and changes none of the Core paths. The place inside a building ("0810i") is already a place any unit can stand in.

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
| **Does damage add up?** | no: a volley under the Threshold does nothing, ever | yes: every point comes off the CF | **TW's ledger, for shots and blows** | The largest change to play. Infantry and light tanks do 2 to 10 points a volley: by Core they could never bring down even a Light building, and a platoon in one would be safe from them for ever. TW's ledger also makes a long siege mean something |
| **When does it fall?** | Destroy Check | CF gone | **CF gone, for damage. Core's Destroy Check for what a 'Mech does with its body:** a failed entry, a displacement, a roof too weak | Core's check is one roll, quick and tense, and no sum of tons is needed. The CF left sets the class, so a worn building is easier to break into and its roof holds less |
| Start of the ledger | - | the map's CF | **the map's CF** | Maps already state it |
| Class during play | fixed | the type is fixed, the CF falls | **read again from the CF left** (Section 2's bands) | One number then runs everything: Threshold, who may force it, what the roof holds, how hard it falls |
| 'Mech going in | +1 MP, roll at +1, its own class or less | +1 to +4 MP, roll 0 to +5, any building; damage to the 'Mech on a failure | **Core** | One cost to remember, and Core comes first for 'Mechs |
| Shot at inside | +2 to hit | no modifier; the building takes CF/10 off each hit | **Core's +2, for 'Mechs, vehicles and ProtoMechs** | Both together would count the walls twice; and taking CF/10 off each hit makes a cluster weapon useless against a Hardened building |
| **Infantry inside** | - (cards only) | nobody outside aims at them: they aim at the building, and the infantry takes 75 / 50 / 25 / 0 % of what the building takes, by its type (p.172) | **TW, whole; no +2 on top** | It is TW's per-unit rule, it uses the building as a target the game already has, and with the ledger the house wears down round them. The percent goes by the map's TW type and does not change as the CF falls |
| Vehicle going in | garage only | any building, ground floor, a driving roll; damage and a motive roll on failure | **TW**, with Core's rule for who may force what (weight class) | His answer that TW rules other units. Without it tanks have no use for a city |
| VTOL, WiGE, ships | - | never inside | **TW** | A VTOL may land on a roof |
| Infantry going in | 1 MP | 1 MP; mechanized 2, ProtoMech 2; no roll | **TW** | the same thing in both |
| Infantry on upper floors | no floors | a floor each | **No floors at first: a unit is inside or on the roof** | See question 2 |
| Roof | Destroy Check by class | falls at once when the tons pass the CF | **Core**; several units on one roof count together, by tons | Tons matter only once two units share a hex |
| Basements | none | a 2D6 table | **none** | Core dropped them; a hidden roll that swallows a 'Mech adds a table and a state to every building for a rare event |
| Collapse damage | half the Threshold a level | CF/10 a level; three times for infantry, twice for battle armor and mechanized (p.177) | **Core for the class it had, TW's three and two times** | nearly the same numbers (Section 2); the multiples are TW's per-unit rule |
| Fortress, Castle Brian | 20 / 13+ | TO:AR: capital scale | **Core's Castle Brian** and a CF counted twice | No capital scale in the game |

**What changes play most:** (1) damage that sticks; (2) infantry in a Hardened building takes nothing from outside until the building falls, so it must be dug out or the building brought down; (3) tanks can drive into buildings.

**A worked case.** A building with CF 40 (TW Medium, Core Light) and a rifle platoon in it. An LRM 20 aimed at the building hits with all 20 (Core p.135): the building is down to CF 20, and 10 points go on to the platoon, through TW's table for weapons against
infantry. A second volley like it takes the building down at the end of the phase, and the platoon takes the collapse three times over. By Core's rules alone the first volley would be one Destroy Check at 7+, and a passed check would leave no mark.

## 6. What the hybrid needs from each unit type

| Unit | Goes in | Inside | When it falls |
|---|---|---|---|
| 'Mech | Core, as built | as built | as built |
| Tracked, wheeled, hover | +1 MP and a driving roll at +1; a failure is a motive roll and a Destroy Check | ground floor, turret works, +2 to hit | collapse damage; on the roof, the fall as well (TW pp.176-177) |
| Conventional infantry, battle armor | 1 MP (mechanized 2), no roll | TW's percent of what the building takes; attacked from inside the same building 100 / 100 / 75 / 50 % | three times the damage; battle armor and mechanized twice |
| ProtoMech | 2 MP, no roll | +2 to hit | as a 'Mech, on its own hit table |
| VTOL | roof only | - | falls |
| Gun emplacement | is the building | TO:AR | goes with it |

## 7. Switches and open questions

| | Question | Now | Suggested |
|---|---|---|---|
| **Q1**, switch `BUILDING_CLASSES` | Read a map building's class from its **strength** (CF) or its **name**? | strength | strength |
| **Q2**, for the hybrid | Infantry on a chosen floor, or only "inside" and "on the roof"? | not built | only inside and roof at first: floors matter to infantry against infantry only |
| **Q3**, for the hybrid | May tanks force a way into any building their weight class allows, or garages only? | not built | any |
| **Q4**, for the hybrid | Does damage add up over the game (TW), or is each phase its own (Core)? | not built | adds up |

## 8. Decided while building (the owner can overrule any)

1. A fortress hex counts its CF twice (it takes half damage, TO:AR p.113). No map building is read as a Castle Brian: the rules for one are in, but maps do not name any.
2. A gun emplacement hex is a solid wall: nobody goes in; a 'Mech pushed at it gets Core's check for walls (p.131).
3. A 'Mech that enters the map through a building hex starts inside, by forced entry. Nobody is placed on a roof that will not hold it, and nobody inside: Core allows that only when the mission says so (p.132).
4. A jump goes through a civilian building, and brings it down, only when it cannot clear it.
5. A blast treats the buildings in the hexes around it as it treats the one it hits: the building and those inside, not the roof.
6. When a building falls round a 'Mech in the middle of its move, it plans the rest again with the MP it has left, as after a mine.
7. A 'Mech stopped by that (or by a mine) in a hex another 'Mech stands in pushes it out, as a fall there does. The book has no rule. This one also holds with the option off.
8. Several 'Mechs' damage never adds up (Core says each attacker's), and a building that stood forgets the phase.

## 9. Build order for the hybrid

Needs hex sharing (spec S1-S6) and at least one other unit type.

| Step | What | Size |
|---|---|---|
| H1 | The option, the two that turn each other off, the CF ledger in `buildings.rs`, class read again as it wears; the Hex tab shows CF left | M |
| H2 | Tracked vehicles: in, inside, out, collapse | M |
| H3 | Infantry and battle armor: in, TW's percent, shots that also wear the building | M |
| H4 | Bots: a building as a place for infantry, and as a target when someone is inside | M |
| H5 | Gun emplacements as units, turrets | M |

## 10. In neither yet

Starting a battle inside a building; a person punching or kicking a building itself; bridges, fuel tanks and elevators (20 maps with buildings are refused for these); garages and turrets (maps do not mark them); fire spreading from building to building.
