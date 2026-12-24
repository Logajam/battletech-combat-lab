# Total Warfare review: vehicles, infantry and ProtoMechs

Every rule in the Total Warfare chapters below that says something about a vehicle, infantry or a ProtoMech, read beside the code (2026-12-23, first pass, by the
session that built these units: a second reader has not checked it yet). The rule comes from the library's summary, then the page; where the Core Rulebook covers the
topic, Core is what the code follows and what it was compared with. Rules are described in our own words; the pages are the source.

Status: **OK** = read beside the code, no difference left. **FIXED** = the review found a fault; it is put right and has a test (`engine/core/tests/tw_review.rs`).
**CORE** = Core covers it, for every unit. **GAP** = not built, on the backlog (Section 2, C6b vehicles, C6d infantry, C6f ProtoMechs). **RULED** = the owner's decision
(`INTEGRATION__UNIT_TYPES_PLAN.md`). **OUT** = out of scope (aerospace, airships, rail, buildings one can enter).

## What the review found

| Fault | Page | Put right in |
|---|---|---|
| 'Mechs could charge vehicles; only vehicles may | 148 | `move_attacks.rs` |
| A Death From Above on a vehicle was rolled on the side it came from; it lands on the Front column | 150 | `dfa.rs`, `move_attacks.rs` |
| A Death From Above on a vehicle, infantry or a ProtoMech asked for a jump as high as over a standing 'Mech; they are one level tall | 149, 99 | `move_attacks.rs` |
| A unit thrown down onto infantry could strike it, and falling infantry could strike others; neither happens. A large support vehicle is 3 easier to fall on | 152 | `domino.rs` |
| TAG could designate infantry; only the hex it stands in may be | 142 | `tag.rs` |
| Infantry could use its TAG and make a leg or swarm attack in one turn | 220 | `tag.rs`, `anti_mech.rs` |
| A swarm of suits with UMUs drowned when its 'Mech went under water | 222 | `anti_mech.rs` |
| iNarc pods stayed on a vehicle for good; a turn without moving or firing, with a crew that is not stunned, takes them off | 139 | `electronics.rs` |
| A WiGE could not set down on water of Depth 0 | 55 | `flight.rs` |
| A prone 'Mech could do nothing to what shares its hex; now one punch at a vehicle, or a thrash among infantry | 151 | `physical.rs` |

The cause most of them share: a rule written for 'Mechs against 'Mechs was reused for the new unit types, and what Total Warfare adds for those was not asked at that spot.

## Movement (pp.48-69)

| Rule | Page | Status | Code |
|---|---|---|---|
| Costs of each terrain by motive type; what is barred | 52 | OK (open questions: backlog C6a) | `vehicle_move.rs`, `infantry.rs` |
| Level changes, minimum movement, facing changes, backward movement | 48-51 | OK | `vehicle_move.rs`, `terrain_rules.rs` |
| Cruising, Flank, jumping vehicles and infantry | 53 | OK | `vehicle_move.rs` |
| VTOLs: elevation, cost, no backward Flank | 54 | OK; hiding below treetops along a road: GAP | `flight.rs` |
| WiGEs: take-off, landing, five hexes, slopes | 55-56 | FIXED (Depth 0); holding its height over a drop: GAP | `flight.rs` |
| Ships and submarines | 56 | OK; a person's choice of depth: GAP | `vehicle_move.rs`, `dive.rs` |
| Under water: ProtoMechs, suits with UMUs, mechanized battle armor | 56-57 | OK; riders on a 'Mech that goes under: GAP | `craft.rs`, `water.rs` |
| Stacking, by elevation too | 57-59 | OK | `hex_share.rs` |
| Driving rolls: who rolls, for what | 59-61 | OK; "MechWarrior" rolls CORE | `piloting_rolls.rs`, `vehicle_move.rs` |
| Pavement bonus | 61 | OK | `vehicle_move.rs` |
| Skidding | 62-66 | RULED: left out (`SKIDDING`, off) | |
| Sideslips, their collisions, VTOL and WiGE crashes | 67-68 | OK; dodging a large support vehicle, only the first of several units met: GAP | `flight.rs` |
| Bridges | 62 | OUT | |

## Weapon attacks (pp.98-128)

| Rule | Page | Status | Code |
|---|---|---|---|
| Unit heights, line of sight | 99-102 | OK, with the owner's four exceptions | `los.rs`, `unit_kind.rs` |
| Partial cover for standing 'Mechs only | 102 | RULED | `los.rs` |
| Water: ships, submarines, torpedoes | 102-109 | OK, RULED (through the surface) | `water.rs` |
| Turrets, arcs, second turret | 104-106 | OK | `vehicle_fire.rs` |
| Attacker movement; none for infantry | 106, 214 | OK | `combat.rs` |
| Target movement, airborne, immobile | 107, 110 | OK | `mech_state.rs`, `attack_resolution.rs` |
| Second target: 1 harder; none for large support vehicles, nor a platoon's field guns | 108, 206 | OK, RULED | `split_fire.rs` |
| Large support vehicles are easier to hit | 110 | OK | `mech_state.rs` |
| Aimed shots at vehicles; none at infantry or ProtoMechs | 110, 185 | OK | `attack_resolution.rs` |
| Indirect fire, spotting | 111 | CORE; infantry spots without a movement modifier: OK | `combat.rs` |
| Weapon types against infantry: AE, AI, burst, heat | 113-114, 216-217 | OK | `infantry_fire.rs` |
| Hull breaches | 121, 198 | OK (open question 4, C6a) | `water.rs` |
| Dumping ammunition | 104 | GAP | |
| What destroys a unit that is no 'Mech | 128 | OK | `unit_kind.rs` |

## Equipment (pp.129-143)

| Rule | Page | Status | Code |
|---|---|---|---|
| A-Pods, B-Pods | 130 | RULED (plan 6k) | `pods.rs` |
| Anti-missile systems, probes, ECM, C3, Artemis, targeting computers | 129-143 | CORE; on vehicles OK | `electronics.rs` |
| Bulldozer (halves a charge from the front), backhoe, combine, saws, drills, pile driver, dumper, hoists, bridge layer, wrecking ball as weapons of a vehicle | 130-143 | OK for the bulldozer's charge and a front-mounted saw, drill, rock cutter or pile driver; the rest GAP (C6b) | `charge.rs`, `vehicle_crits.rs` |
| CASE on vehicles | 133 | OK | `vehicle_crits.rs` |
| Machine gun arrays; a ProtoMech's fires into its front arc only | 137 | GAP for that arc | |
| MASC, superchargers on vehicles | 137 | OK | `equipment_systems.rs` |
| Torpedoes | 138 | OK | `water.rs` |
| Narc refuses infantry; iNarc pods come off a resting vehicle | 138-139 | FIXED | `electronics.rs` |
| Plasma weapons on each unit type | 139 | OK | `infantry_fire.rs`, `vehicle_fire.rs` |
| Armor-piercing, flechette, fragmentation, cluster | 140-141 | OK | `infantry_fire.rs` |
| Infernos on vehicles, infantry, ProtoMechs | 141-142 | OK; suits loading infernos themselves: GAP | `vehicle_fire.rs`, `infantry_fire.rs`, `proto.rs` |
| TAG | 142 | FIXED | `tag.rs` |
| Stealth armor on vehicles | 142 | OK | `equipment_systems.rs` |

## Physical attacks (pp.144-153)

| Rule | Page | Status | Code |
|---|---|---|---|
| Who may make which attack; infantry and ProtoMechs as targets | 144, 187 | OK | `physical.rs`, `proto.rs` |
| Easier against large support vehicles, harder against infantry | 144, 110 | OK | `physical.rs` |
| Kick, punch, club, physical weapon at a vehicle; in the same hex on a random side | 145-147, 150 | OK | `physical.rs`, `hex_share.rs` |
| Push: standing 'Mechs only | 147 | OK | `physical.rs` |
| Charges: whom; damage; where; a vehicle's motive roll | 148 | FIXED | `move_attacks.rs`, `charge.rs` |
| Death From Above | 149-150 | FIXED; on a flying VTOL: GAP | `dfa.rs` |
| Different levels | 150 | OK | `physical.rs` |
| A prone 'Mech's punch and thrash | 151 | FIXED; seen in battles: the thrash only | `physical.rs` |
| Displacement, infantry falling, domino effect | 151-153 | OK | `domino.rs`, `infantry_fire.rs` |
| Accidental falls from above | 152 | FIXED | `domino.rs` |
| Any blow kills a VTOL's rotor | 198 | OK; a charge against one that has landed: GAP | `vehicle_crits.rs` |

## Combat vehicles (pp.192-199)

| Rule | Page | Status | Code |
|---|---|---|---|
| Attack directions, hit tables for ground units, VTOLs | 192-197 | OK | `vehicle_tables.rs` |
| Motive damage and its modifiers | 193, 199 | OK | `vehicle_tables.rs` |
| When a critical hit is rolled; one that cannot apply moves on | 193-194 | OK | `vehicle_crits.rs` |
| All fifteen critical hits of a ground vehicle | 194-196 | OK; "Weapon Destroyed" picks the best weapon, not the owner's choice: GAP | `vehicle_crits.rs` |
| Rotor hits, all VTOL critical hits, explosions, forced landings | 197-198 | OK | `vehicle_crits.rs`, `flight.rs` |
| Ships: hull integrity | 198 | OK | `water.rs` |
| WiGEs: modifiers, motive and engine damage | 199 | OK | `flight.rs` |

## Support vehicles (pp.204-207)

| Rule | Page | Status | Code |
|---|---|---|---|
| Airships, fixed wing, rail | 204-206 | OUT | |
| Tractors and trailers | 205 | OK; pushing, Unhitch by a person: GAP | `tow.rs` |
| Fire control, several targets | 206 | OK | `blk_parser.rs`, `split_fire.rs` |
| Hit table of the large ones | 206 | OK | `vehicle_tables.rs` |
| Penetrating critical hits by barrier rating; armored chassis | 206-207 | OK | `vehicle_crits.rs` |
| Carrying, mounting, dismounting | 207 | OK for troop space; how many may use the doors in a turn: GAP | `carriers.rs` |

## Infantry (pp.212-229)

| Rule | Page | Status | Code |
|---|---|---|---|
| Movement, no facing, terrain, jumping | 213-214 | OK | `infantry.rs` |
| Platoon attacks: range table, cluster roll, groups of two | 214-216 | OK | `infantry_fire.rs` |
| Losses by the kind of weapon, burst fire, open ground, mechanized | 216-217 | OK | `infantry_fire.rs` |
| Battle armor attacks, missiles, anti-personnel weapons, second targets | 218-219 | OK | `infantry_fire.rs` |
| Vibro-claws | 218 | GAP | |
| Attacks against battle armor; area effect | 219 | OK | `infantry_fire.rs` |
| Leg and swarm attacks, their tables and modifiers | 220-223 | OK; FIXED (TAG) | `anti_mech.rs` |
| Fighting a swarm off: arms, jumps, falls, erratic driving | 221-222 | OK; dropping prone on purpose, help from friendly battle armor: GAP | `anti_mech.rs` |
| A swarm in water | 222 | FIXED | `anti_mech.rs` |
| Hits on a swarmed unit | 222-223 | OK | `anti_mech.rs` |
| Carriers: getting on and off, by VTOL, who dies with it | 223-226 | OK; what a ship charges, dumped ammunition: GAP | `carriers.rs` |
| Mechanized battle armor: places, damage, falls | 226-228 | OK; a carrier walking into a building knocks riders off: OK (p.227) | `carriers.rs` |
| Probe, ECM, camouflage, improved sensors, magnetic clamps, Narc, squad support weapon, light TAG, fire resistance | 228-229 | OK | `infantry.rs`, `electronics.rs` |
| Bomb rack, pop-up mines, inferno and multi-purpose missiles | 228-229 | OK for the bomb rack and pop-up mines; suits loading inferno or multi-purpose missiles: GAP (C6d) | `infantry_fire.rs` |

## ProtoMechs (pp.184-187)

| Rule | Page | Status | Code |
|---|---|---|---|
| Points: deployment, moving and firing as one | 184 | OK | `proto.rs` |
| Movement, arcs, main gun or arms | 184 | OK | `proto.rs` |
| Hit tables, near misses | 184-185 | OK | `proto.rs` |
| Damage, transfer, every critical hit | 185-186 | OK (open questions: C6e) | `proto.rs` |
| Frenzy, targets of physical attacks | 187 | OK | `proto.rs` |
| Myomer Booster | 187 | OK | `proto.rs` |

## Heat, buildings, playing the game

| Rule | Page | Status | Code |
|---|---|---|---|
| Vehicles, infantry and ProtoMechs keep no heat scale | 158 | OK | `heat.rs` |
| Buildings that can be entered or attacked from inside | 166-179 | OUT (the owner, 2026-12-22) | |
| Order of movement and fire, uneven numbers | 36-39 | CORE | `orchestrator.rs` |
| An untrained platoon's Anti-'Mech Skill of 8 | 40 | OK | `infantry.rs` |
| The other average skills (support crews 5 and 5, Clan crews a point worse, trained motorized and jump troops 6) | 40 | GAP: every unit starts at 4 and 5; the Configure window sets it | |
| Damage to ProtoMech pilots and vehicle crews | 41 | OK | `proto.rs`, `vehicle_crits.rs` |
