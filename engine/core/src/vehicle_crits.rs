//! Damage to a ground vehicle (spec T1, T5-T7): where a hit lands, critical hits, motive damage and what each result does (TW pp.192-196).
//!
//! Every die here is rolled only for a vehicle: a battle of 'Mechs never reaches this file. A vehicle does not transfer damage: a location whose
//! structure is gone destroys it (TW p.128). Motive damage waits in `VehicleData::motive_pending` and counts from the end of the phase (TW p.193).

use crate::battle::{Battle, UnitId};
use crate::damage_resolution::{apply_damage, get_weapons};
use crate::equipment::{ItemId, Slot};
use crate::mech_state::{ArmorType, DamageType, Mech, SlotInfo};
use crate::pyfmt::Num;
use crate::vehicle_tables::{crit_column, motive_row, motive_side_modifier, vtol_crit_column, Crit, Extra, ROTOR};

/// What an attack brings beside its damage.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shot {
    /// armor-piercing ammunition: its modifier to the critical roll it always makes (TW pp.140, 192)
    pub armor_piercing: Option<i64>,
    /// a torpedo: a hit on a turret, out of the water, is rolled again (TW p.138)
    pub torpedo: bool,
}

fn name(b: &Battle, u: UnitId) -> String {
    b.units[u].side_name.clone().unwrap_or_default()
}

fn letters(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_uppercase()
}

/// Does the vehicle carry this item (letters and digits of its name, upper case), working or not?
pub fn carries(m: &Mech, what: &str) -> bool {
    m.crits.values().flatten().any(|s| match s {
        Slot::Item(id) => letters(&m.items[*id].name).contains(what),
        Slot::Name(n) => letters(n).contains(what),
    })
}

/// One hit of `damage` on a vehicle struck on `side`: location, damage, then the location roll's own critical or motive roll. Returns the
/// location. `damage` 0 is an attack that only brings effects (an inferno: `inferno_hit`).
pub fn strike(b: &mut Battle, u: UnitId, damage: i64, damage_type: DamageType, side: &str, tag: &str, shot: Shot) -> String {
    let roll = b.roll_2d6();
    let (mut loc, mut extra) = locate(b, u, roll, side, tag);
    while shot.torpedo && loc.contains("Turret") {
        b.log("      A torpedo cannot hit what is out of the water: the location is rolled again (TW p.138).");
        let roll = b.roll_2d6();
        (loc, extra) = locate(b, u, roll, side, tag);
    }
    let left = crate::anti_mech::share_hit(b, u, &loc, false, damage, damage_type);
    if left > 0 || damage <= 0 {
        strike_at(b, u, &loc, extra, left, damage_type, side, shot);
    }
    loc
}

/// Where a 2D6 hit location roll lands (TW p.193), the turret die for two turrets included (TO:AUE p.159).
pub fn locate(b: &mut Battle, u: UnitId, roll: i64, side: &str, tag: &str) -> (String, Extra) {
    let turrets = b.units[u].vehicle().map_or(0, |v| v.turrets.len());
    let (loc, extra) = crate::vehicle_tables::hit(b.units[u].vehicle().unwrap(), roll, side).unwrap_or_else(|e| panic!("{}", e));
    let mut loc = loc.to_string();
    let note = match extra {
        Extra::None => "",
        Extra::Critical => " (with a critical roll)",
        Extra::Motive => " (with a motive roll)",
    };
    b.log(format!("      {}Hit location roll {} ({} table): {}{}.", tag, roll, side, loc, note));
    if loc == "Turret" && turrets > 1 {
        let die = b.pick_number(6);
        if die <= 3 {
            loc = "Front Turret".to_string();
        }
        b.log(format!("      Two turrets: 1D6 {} - the {} (TO:AUE p.159).", die, if die <= 3 { "front turret" } else { "rear turret" }));
    }
    (loc, extra)
}

#[allow(clippy::too_many_arguments)]
pub fn strike_at(b: &mut Battle, u: UnitId, loc: &str, extra: Extra, damage: i64, damage_type: DamageType, side: &str, shot: Shot) {
    struck(b, u, loc, extra, damage, damage_type, side, shot);
    // a bulldozer blade in the place struck is wrecked on 2D6 of 2 (TW p.131)
    if damage > 0 && !b.is_destroyed(u) {
        let blade = crate::charge::work_gear(&b.units[u], "BULLDOZER").find(|(l, _)| l.as_str() == loc).map(|(_, i)| i);
        if let Some(slot) = blade {
            if b.roll_2d6() == 2 {
                b.log(format!("      The bulldozer blade on the {} is wrecked (TW p.131).", loc));
                crate::damage_resolution::destroy_slot_quietly(b, u, loc, slot);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn struck(b: &mut Battle, u: UnitId, loc: &str, extra: Extra, damage: i64, damage_type: DamageType, side: &str, shot: Shot) {
    b.blow = (damage, damage_type);
    let damage = if loc == ROTOR { rotor_hit(b, u, damage, damage_type) } else { damage };
    let armor_type = if crate::armor_rules::ignores_armor_type(damage_type) { ArmorType::Standard } else { b.units[u].armor_type.get(loc).copied().unwrap_or(ArmorType::Standard) };
    let armor_before = b.units[u].locations[loc].armor;
    let armored = armor_before > Num::I(0);
    let hurts = !armored || crate::armor_rules::effective_damage(armor_type, damage_type, Num::I(damage), armor_before) > Num::I(0);
    apply_damage(b, u, loc, Num::I(damage), "armor", damage_type);
    if b.is_destroyed(u) {
        return;
    }
    let armor_modifier = crate::armor_rules::crit_roll_modifier(b.units[u].structure_type, Some(armor_type), armored);
    // PENETRATING CRITICAL (support vehicles, TW pp.206-207): a hit over the armor's rating, armor left or not
    let (barrier, chassis) = b.units[u].vehicle().map_or((None, false), |v| (v.barrier.filter(|_| v.support), v.armored_chassis));
    if let Some(bar) = barrier {
        if damage > bar && !(chassis && bar >= 10) {
            critical_roll(b, u, loc, if chassis { -1 } else { 0 }, &format!("{} damage against armor rated {} (TW p.206)", damage, bar));
        }
    }
    if let Some(ap) = shot.armor_piercing {
        // hardened, reactive and ferro-lamellor armor take the piercing away (TO:AUE pp.91-94); laser-reflective adds 2
        let blocked = armored && matches!(armor_type, ArmorType::Hardened | ArmorType::Reactive | ArmorType::FerroLamellor);
        if blocked {
            b.log(format!("      Armor-piercing round against {} armor: no armor-piercing check (TO:AUE pp.91-94).", armor_type.name()));
        } else if !b.is_destroyed(u) {
            let more = if barrier.is_some_and(|bar| bar < 10) { 2 } else { 0 } + if armored && armor_type == ArmorType::Reflective { 2 } else { 0 };
            critical_roll(b, u, loc, ap + more, "armor-piercing round (TW p.192)");
        }
    }
    if b.is_destroyed(u) {
        return;
    }
    match extra {
        Extra::None => {}
        Extra::Critical if !hurts => b.log(format!("      Damage reduced to zero by {} armor at {}: no critical roll (TO:AUE p.92).", armor_type.name(), loc)),
        Extra::Critical => critical_roll(b, u, loc, armor_modifier, "the hit location roll"),
        Extra::Motive => motive_roll(b, u, side, 0, "the hit location roll"),
    }
}

/// A hit on the rotor (TW p.197): a tenth of a weapon's damage grouping, rounded up, and a Cruising MP at the end of the phase. Damage that is no
/// weapon's (a crash, a fall) counts in full.
fn rotor_hit(b: &mut Battle, u: UnitId, damage: i64, damage_type: DamageType) -> i64 {
    if damage <= 0 {
        return damage;
    }
    b.units[u].vehicle_mut().unwrap().motive_pending.push(ROTOR_ROW);
    if matches!(damage_type, DamageType::Impact | DamageType::Hazard) {
        return damage;
    }
    let left = (damage + 9) / 10;
    b.log(format!("      Rotor hit: {} damage counts as {}, and 1 Cruising MP is lost at the end of the phase (TW p.197).", damage, left));
    left
}

/// The entry of `VehicleData::motive_pending` for a lost Cruising MP that is no roll on the motive table: a rotor hit.
const ROTOR_ROW: i64 = 5;

/// Inferno missiles on a vehicle (TW pp.141-142): each forces a roll on the critical column of a location of its own, at -2 (a support vehicle
/// without armored chassis and armor rated 10: no modifier). They do no damage.
pub fn inferno_hit(b: &mut Battle, u: UnitId, missiles: i64, side: &str) {
    let v = b.units[u].vehicle().expect("an inferno hit on a vehicle");
    let modifier = if v.support && !(v.armored_chassis && v.barrier.is_some_and(|x| x >= 10)) { 0 } else { -2 };
    for i in 1..=missiles {
        if b.is_destroyed(u) {
            return;
        }
        let roll = b.roll_2d6();
        let (loc, _) = locate(b, u, roll, side, &format!("Inferno missile {}: ", i));
        critical_roll(b, u, &loc, modifier, "an inferno missile (TW p.142)");
    }
}

/// One roll on the critical column of `loc` (TW p.194), and what it brings.
pub fn critical_roll(b: &mut Battle, u: UnitId, loc: &str, modifier: i64, why: &str) {
    let raw = b.roll_2d6();
    let total = (raw + modifier).min(12);
    let shown = if modifier != 0 { format!("{} ({} {:+})", raw + modifier, raw, modifier) } else { raw.to_string() };
    b.log(format!("      {}: critical roll at its {} ({}): {}.", name(b, u), loc, why, shown));
    // reactive armor (TO:AUE p.94): any critical hit to a location it still protects may set all of it off
    let reactive = b.units[u].armor_type.get(loc) == Some(&ArmorType::Reactive) && b.units[u].locations[loc].armor > Num::I(0);
    if total < 6 {
        b.log("        No critical hit.");
        return;
    }
    let flies = b.units[u].vehicle().is_some_and(|v| v.motive.rotor());
    let column = if flies { vtol_crit_column(loc) } else { crit_column(loc) }.unwrap_or_else(|| panic!("no critical column for {}", loc));
    // a result that does not apply moves down the column, from the bottom back to the top (TW p.193)
    let start = (total - 6) as usize;
    let mut found = None;
    for k in 0..7 {
        let i = (start + k) % 7;
        if applies(&b.units[u], loc, column[i]) {
            found = Some((i, k));
            break;
        }
    }
    let Some((i, moved)) = found else {
        b.log("        Nothing left in that column to hit - no effect (TW p.193).");
        return;
    };
    let mut crit = column[i];
    // the table's note: no ammunition aboard makes this a Weapon Destroyed
    if crit == Crit::Ammunition && ammo_aboard(&b.units[u]).is_empty() {
        b.log("        No ammunition aboard: treated as Weapon Destroyed (TW p.194).");
        crit = Crit::WeaponDestroyed;
    }
    let skipped: Vec<&str> = (0..moved).map(|k| column[(start + k) % 7].name()).collect();
    if !skipped.is_empty() {
        b.log(format!("        {} cannot apply - moves down the column to {} (TW p.193).", skipped.join(", "), i + 6));
    }
    b.log(format!("        CRITICAL HIT at {}: {}.", loc, crit.name()));
    b.ev("CRIT").unit(u).loc(loc).sub("Vehicle").what(crit.name()).emit(b);
    take(b, u, loc, crit);
    if reactive && !b.is_destroyed(u) {
        let r = b.roll_2d6();
        if r == 2 {
            b.log(format!("        Reactive armor: rolled 2 - all armor at {} is destroyed and its structure takes 1 more point (TO:AUE p.94).", loc));
            b.units[u].locations.get_mut(loc).unwrap().armor = Num::I(0);
            apply_damage(b, u, loc, Num::I(1), "armor", DamageType::Hazard);
        } else {
            b.log(format!("        Reactive armor: rolled {} - it holds (TO:AUE p.94).", r));
        }
    }
}

/// The working weapons mounted at `loc`.
pub fn weapons_at(m: &Mech, loc: &str) -> Vec<ItemId> {
    let here: Vec<ItemId> = m.crits.get(loc).into_iter().flatten().filter_map(|s| if let Slot::Item(id) = s { Some(*id) } else { None }).collect();
    get_weapons(m).into_iter().filter(|w| here.contains(w)).collect()
}

/// Ammunition that would go up: (item, location), every bin with shots left, wherever it is kept. One-shot launchers do not count (TW p.194).
fn ammo_aboard(m: &Mech) -> Vec<ItemId> {
    let mut out = Vec::new();
    for s in m.crits.values().flatten() {
        if let Slot::Item(id) = s {
            let it = &m.items[*id];
            if it.category.as_deref() == Some("ammo") && it.is_explosive && !it.exploded && it.explosion_damage > 0 && !out.contains(id) {
                out.push(*id);
            }
        }
    }
    out
}

fn burns(m: &Mech) -> bool {
    m.engine_desc.as_deref().unwrap_or("").contains("ICE")
}

/// Can this result happen to the vehicle as it stands (TW p.193)?
fn applies(m: &Mech, loc: &str, crit: Crit) -> bool {
    let v = m.vehicle().expect("a vehicle");
    let turret_free = v.turret(loc).is_some_and(|t| !t.locked);
    match crit {
        Crit::Driver | Crit::Commander | Crit::CrewStunned | Crit::CrewKilled => !v.crew_killed,
        Crit::Sensors => v.sensor_hits < 4,
        Crit::Stabilizer => !v.stabilizers.iter().any(|s| s == loc) && !weapons_at(m, loc).is_empty(),
        Crit::WeaponMalfunction => weapons_at(m, loc).iter().any(|w| !v.malfunctions.contains(w)),
        Crit::WeaponDestroyed => !weapons_at(m, loc).is_empty(),
        // (cargo that is no infantry is not kept track of: nothing in a battle depends on it)
        Crit::CargoInfantry => v.loaded,
        // a trailer has no engine of its own to hit
        Crit::Engine => !v.engine_hit && m.engine_desc.as_deref() != Some("None"),
        Crit::FuelTank if v.motive.rotor() => burns(m) || !v.motive_gone,
        Crit::FuelTank => burns(m) || (!v.engine_hit && m.engine_desc.as_deref() != Some("None")),
        Crit::Ammunition => !ammo_aboard(m).is_empty() || !weapons_at(m, loc).is_empty(),
        Crit::TurretJam | Crit::TurretLocks => turret_free,
        Crit::TurretBlownOff => true,
        Crit::Pilot | Crit::CoPilot => !v.crew_killed,
        Crit::EngineDamage => !v.motive_gone,
        Crit::RotorDamage | Crit::RotorsDestroyed => true,
        Crit::FlightStabilizer => !v.flight.is_some_and(|f| f.stabilizer_hit),
    }
}

/// What a critical result does (TW pp.194-196).
fn take(b: &mut Battle, u: UnitId, loc: &str, crit: Crit) {
    match crit {
        Crit::Driver => {
            if b.units[u].vehicle().unwrap().driver_hit {
                b.log("        The driver was already hit: the crew is stunned instead (TW p.195).");
                stun(b, u, false);
            } else {
                b.units[u].vehicle_mut().unwrap().driver_hit = true;
                b.log("        +2 to every Driving Skill Roll from now on (TW p.195).");
            }
        }
        Crit::Commander => {
            if b.units[u].vehicle().unwrap().commander_hit {
                b.log("        The commander was already hit: the crew is stunned instead (TW p.194).");
                stun(b, u, false);
            } else {
                b.units[u].vehicle_mut().unwrap().commander_hit = true;
                b.log("        +1 to every to-hit roll and Driving Skill Roll from now on, and the crew is stunned (TW p.194).");
                stun(b, u, true);
            }
        }
        Crit::CrewStunned => stun(b, u, false),
        Crit::CrewKilled => kill_crew(b, u),
        Crit::Sensors => {
            let v = b.units[u].vehicle_mut().unwrap();
            v.sensor_hits += 1;
            let n = v.sensor_hits;
            b.log(if n < 4 { format!("        Sensors: {} hit(s), +{} to hit (TW p.195).", n, n) } else { "        Sensors: 4 hits - the vehicle can make no more weapon attacks (TW p.195).".to_string() });
        }
        Crit::Stabilizer => {
            b.units[u].vehicle_mut().unwrap().stabilizers.push(loc.to_string());
            b.log(format!("        Weapons at {} count the attacker's movement modifier twice from now on (TW p.195).", loc));
        }
        Crit::WeaponMalfunction => {
            let pool: Vec<ItemId> = weapons_at(&b.units[u], loc).into_iter().filter(|w| !b.units[u].vehicle().unwrap().malfunctions.contains(w)).collect();
            let w = if pool.len() == 1 { pool[0] } else { pool[(b.pick_number(pool.len() as i64) - 1) as usize] };
            b.units[u].vehicle_mut().unwrap().malfunctions.push(w);
            let n = b.units[u].items[w].name.clone();
            b.log(format!("        {} malfunctions: it cannot fire until the crew spends a Weapon Attack Phase clearing it (TW p.195).", n));
        }
        Crit::WeaponDestroyed => {
            let pool = weapons_at(&b.units[u], loc);
            let die = b.pick_number(6);
            let own = die <= 3;
            let w = if pool.len() == 1 { pool[0] } else { crate::stubs::stub_weapon_destroyed(b, u, &pool, own) };
            let n = b.units[u].items[w].name.clone();
            b.log(format!("        {} destroyed: 1D6 {} - {} chooses (TW p.195).", n, die, if own { "the vehicle's own player" } else { "the attacker" }));
            let explosive = b.units[u].items[w].is_explosive && !b.units[u].items[w].exploded && !crate::equipment_systems::item_off(&b.units[u], w);
            lose_item(b, u, w);
            if explosive {
                b.units[u].items[w].exploded = true;
                let d = b.units[u].items[w].explosion_damage;
                b.log(format!("        {} explodes as ammunition would (TW p.195).", n));
                explode(b, u, loc, d);
            }
        }
        Crit::CargoInfantry => {
            let (damage, kind) = b.blow;
            crate::carriers::cargo_hit(b, u, damage, kind);
        }
        Crit::Engine => hit_engine(b, u),
        Crit::FuelTank => {
            if burns(&b.units[u]) {
                b.log("        The fuel explodes: the vehicle is destroyed (TW p.195).");
                wreck(b, u, "Fuel Tank Explosion");
            } else {
                b.log("        No fuel tank to burn: treated as an engine hit (TW pp.195, 197).");
                if b.units[u].vehicle().unwrap().motive.rotor() { crate::flight::engine_damage(b, u) } else { hit_engine(b, u) }
            }
        }
        Crit::Ammunition => {
            let bins = ammo_aboard(&b.units[u]);
            let total: i64 = bins.iter().map(|i| b.units[u].items[*i].explosion_damage).sum();
            let names: Vec<String> = bins.iter().map(|i| b.units[u].items[*i].name.clone()).collect();
            b.log(format!("        All ammunition aboard explodes: {} for {} damage (TW p.194).", names.join(", "), total));
            for i in bins {
                b.units[u].items[i].exploded = true;
                lose_item(b, u, i);
            }
            explode(b, u, loc, total);
        }
        Crit::TurretJam => {
            let v = b.units[u].vehicle_mut().unwrap();
            let t = v.turrets.iter_mut().find(|t| t.location == loc).unwrap();
            if t.has_jammed {
                t.locked = true;
                b.log(format!("        The {} jams a second time: it is locked where it points for good (TW p.195).", loc.to_lowercase()));
            } else {
                t.jammed = true;
                t.has_jammed = true;
                b.log(format!("        The {} is stuck where it points until the crew spends a Weapon Attack Phase freeing it (TW p.195).", loc.to_lowercase()));
            }
        }
        Crit::Pilot => crate::flight::pilot_hit(b, u),
        Crit::CoPilot => {
            if b.units[u].vehicle().unwrap().flight.unwrap().co_pilot_hit {
                b.log("        The co-pilot was already hit: the crew is killed (TW p.197).");
                kill_crew(b, u);
            } else {
                b.units[u].vehicle_mut().unwrap().flight.as_mut().unwrap().co_pilot_hit = true;
                b.log("        +1 to every to-hit roll from now on (TW p.197).");
            }
        }
        Crit::EngineDamage => crate::flight::engine_damage(b, u),
        Crit::RotorDamage => {
            b.units[u].vehicle_mut().unwrap().motive_pending.push(ROTOR_ROW);
            b.log("        One more Cruising MP is lost at the end of the phase (TW p.197).");
        }
        Crit::FlightStabilizer => {
            b.units[u].vehicle_mut().unwrap().flight.as_mut().unwrap().stabilizer_hit = true;
            b.log("        No faster than Cruise, +3 to Driving Skill Rolls and +1 to every to-hit roll from now on (TW p.198).");
        }
        Crit::RotorsDestroyed => {
            b.log("        The rotor is gone, and the vehicle with it (TW p.197).");
            wreck(b, u, "Rotor Destroyed");
        }
        Crit::TurretLocks => {
            lock_turret(b, u, loc);
        }
        Crit::TurretBlownOff => {
            b.log("        The turret is blown off: the vehicle is destroyed (TW p.195).");
            wreck(b, u, "Turret Blown Off");
        }
    }
}

fn lock_turret(b: &mut Battle, u: UnitId, loc: &str) {
    let v = b.units[u].vehicle_mut().unwrap();
    if let Some(t) = v.turrets.iter_mut().find(|t| t.location == loc) {
        t.locked = true;
    }
    b.log(format!("        The {} is locked where it points for the rest of the battle (TW p.195).", loc.to_lowercase()));
}

/// The crew can do nothing but drive at Cruise next turn; another stun adds a turn; with driver and commander both hit already it kills them (TW
/// pp.194-195). `first_commander_hit`: this stun is part of the commander's own hit, so it is not a later one.
fn stun(b: &mut Battle, u: UnitId, first_commander_hit: bool) {
    let turn = b.units[u].turn_number;
    let v = b.units[u].vehicle_mut().unwrap();
    if v.driver_hit && v.commander_hit && !first_commander_hit {
        b.log("        Driver and commander are both down already: the crew is killed (TW p.195).");
        kill_crew(b, u);
        return;
    }
    // still stunned from an earlier turn: it goes on, and longer; else it starts next turn
    if v.stunned_through.is_none_or(|t| t < turn) {
        v.stunned_since = Some(turn);
    }
    let through = v.stunned_through.unwrap_or(turn).max(turn) + 1;
    v.stunned_through = Some(through);
    b.log(format!("        Crew stunned through turn {}: no faster than Cruise and no attacks (TW p.195).", through));
}

pub(crate) fn kill_crew(b: &mut Battle, u: UnitId) {
    b.units[u].vehicle_mut().unwrap().crew_killed = true;
    b.log("        The crew is killed: the vehicle is out of the battle (TW p.195).");
    wreck(b, u, "Crew Killed");
}

/// No more movement, no turning turret, no energy or pulse weapons; an immobile target (TW p.195).
pub fn hit_engine(b: &mut Battle, u: UnitId) {
    b.log("        The engine is dead: the vehicle cannot move or turn, its turret is locked and its energy weapons are silent; it is an immobile target (TW p.195).");
    let v = b.units[u].vehicle_mut().unwrap();
    v.engine_hit = true;
    for t in v.turrets.iter_mut() {
        t.locked = true;
    }
    if b.units[u].airborne().is_some() {
        crate::flight::engine_damage(b, u);
    }
}

pub(crate) fn wreck(b: &mut Battle, u: UnitId, cause: &str) {
    b.units[u].vehicle_mut().unwrap().wrecked_by = Some(cause.to_string());
    b.is_destroyed(u);
}

/// Takes an item out of its slot, as a critical hit does on a 'Mech.
fn lose_item(b: &mut Battle, u: UnitId, item: ItemId) {
    let m = &mut b.units[u];
    let nm = m.items[item].name.clone();
    let places: Vec<(String, usize)> = m.crits.iter().flat_map(|(l, s)| s.iter().enumerate().filter(|(_, x)| **x == Slot::Item(item)).map(|(i, _)| (l.clone(), i)).collect::<Vec<_>>()).collect();
    for (l, i) in places {
        m.destroyed_slot_info.insert((l.clone(), i), SlotInfo { name: nm.clone(), instance_id: Some(item) });
        m.crits.get_mut(&l).unwrap()[i] = Slot::name("DESTROYED");
    }
}

/// CASE anywhere on a vehicle covers all of it (one item, kept in the body); a Clan vehicle always has it.
pub fn has_case(m: &Mech) -> bool {
    let tech = m.tech_base.as_deref().unwrap_or("");
    tech.starts_with("Clan") || tech.contains("(Clan") || m.crits.values().flatten().any(|s| match s {
        Slot::Item(id) => letters(&m.items[*id].name).ends_with("CASE") || letters(&m.items[*id].name).ends_with("CASEII"),
        Slot::Name(n) => n == "CASE" || n == "CASE II",
    })
}

/// An explosion inside at `loc` (TW p.194): into its structure; with CASE, off the rear armor instead, the rest lost and the crew stunned.
pub fn explode(b: &mut Battle, u: UnitId, loc: &str, damage: i64) {
    b.units[u].explosions += 1;
    if has_case(&b.units[u]) {
        let rear = b.units[u].locations["Rear"].armor;
        let lost = crate::pyfmt::py_min(rear, Num::I(damage));
        b.units[u].locations.get_mut("Rear").unwrap().armor = rear - lost;
        b.log(format!("        CASE: {} rear armor lost ({} left), the rest of the blast is vented; the crew is stunned (TW p.194).", lost.py_str(), (rear - lost).py_str()));
        stun(b, u, false);
        return;
    }
    let before = b.units[u].locations[loc].structure;
    let after = crate::pyfmt::py_max(Num::I(0), before - Num::I(damage));
    b.log(format!("        No CASE: {} damage to the structure at {} ({} -> {}).", damage, loc, before.py_str(), after.py_str()));
    let l = b.units[u].locations.get_mut(loc).unwrap();
    l.structure = after;
    if after <= Num::I(0) {
        l.destroyed = true;
        b.log(format!("        {} DESTROYED! (explosion)", loc));
        wreck(b, u, "Ammunition Explosion");
    } else {
        critical_roll(b, u, loc, 0, "structure damage from the explosion");
    }
}

/// One roll on the Motive System Damage Table (TW p.193). It counts from the end of the phase (`end_of_phase`), unless `now`.
pub fn motive_roll(b: &mut Battle, u: UnitId, side: &str, extra: i64, why: &str) {
    let v = b.units[u].vehicle().expect("a vehicle");
    let from = motive_side_modifier(side);
    let kind = v.motive.motive_damage_modifier();
    let motive = v.motive.name();
    motive_roll_with(b, u, &[(from, side), (kind, motive), (extra, "other")], why);
}

/// `motive_roll` with its modifiers given; an armored motive system counts on every roll.
pub fn motive_roll_with(b: &mut Battle, u: UnitId, modifiers: &[(i64, &str)], why: &str) {
    let armored = if carries(&b.units[u], "ARMOREDMOTIVESYSTEM") { -2 } else { 0 };
    let raw = b.roll_2d6();
    let total = raw + armored + modifiers.iter().map(|m| m.0).sum::<i64>();
    let row = motive_row(total);
    let mut parts = vec![raw.to_string()];
    for &(n, what) in modifiers.iter().chain(&[(armored, "armored motive system")]) {
        if n != 0 {
            parts.push(format!("{:+} {}", n, what));
        }
    }
    let result = match row {
        0 => "no effect",
        1 => "minor damage (+1 to Driving Skill Rolls)",
        2 => "moderate damage (-1 Cruising MP, +2 to Driving Skill Rolls)",
        3 => "heavy damage (half Cruising MP, +3 to Driving Skill Rolls)",
        _ => "major damage (no movement for the rest of the battle)",
    };
    b.log(format!("      {}: Motive System Damage ({}): {} = {}: {}{}.", name(b, u), why, parts.join(" "), total, result, if row > 0 { ", from the end of this phase (TW p.193)" } else { "" }));
    if row > 0 {
        b.units[u].vehicle_mut().unwrap().motive_pending.push(row);
    }
}

/// Motive damage taken this phase starts to count (TW p.193).
pub fn end_of_phase(b: &mut Battle, u: UnitId) {
    take_effect(b, u);
    // a hovercraft that can never move again floats on its air cushion alone: over water of Depth 1 or more it sinks (TW p.193)
    let sinks = b.units[u].vehicle().is_some_and(|v| v.motive == crate::unit_kind::Motive::Hover && (v.motive_gone || v.engine_hit));
    if sinks && !b.units[u].destroyed && crate::water::depth_at(&b.board, b.units[u].hex.as_deref()) >= 1 {
        let nm = name(b, u);
        b.units[u].destroyed = true;
        b.units[u].cause_of_death = Some("Sank".into());
        b.log(format!("    {} is immobile over water at {} and SINKS - destroyed (TW p.193).", nm, b.units[u].hex.clone().unwrap_or_default()));
    }
}

fn take_effect(b: &mut Battle, u: UnitId) {
    let Some(v) = b.units[u].vehicle_mut() else { return };
    if v.motive_pending.is_empty() {
        return;
    }
    if v.trailer {
        v.motive_pending.clear(); // no motive system of its own to lose: it is pulled or it stands still
        return;
    }
    let before = v.cruise_mp;
    for row in std::mem::take(&mut v.motive_pending) {
        match row {
            1 => v.motive_minor = true,
            2 => {
                v.motive_moderate = true;
                v.cruise_mp = (v.cruise_mp - 1).max(0);
            }
            3 => {
                v.motive_heavy = true;
                v.cruise_mp = (v.cruise_mp + 1) / 2;
            }
            ROTOR_ROW => v.cruise_mp = (v.cruise_mp - 1).max(0),
            _ => {
                v.motive_gone = true;
                v.cruise_mp = 0;
            }
        }
    }
    let (after, gone, dsr) = (v.cruise_mp, v.motive_gone, v.driving_modifier());
    if b.is_destroyed(u) {
        return;
    }
    let nm = name(b, u);
    b.log(format!(
        "  [Motive] {}: Cruising MP {} -> {}, Driving Skill Rolls {:+}{} (TW p.193).",
        nm,
        before,
        after,
        dsr,
        if gone { " - IMMOBILE for the rest of the battle" } else if after == 0 && b.units[u].airborne().is_none() { " - it cannot move any more, but is not an immobile target" } else { "" }
    ));
    if after == 0 && b.units[u].airborne().is_some() {
        let rotor = b.units[u].aloft();
        b.log(format!("    {} has no MP left in the air: {}.", nm, if rotor { "as an engine damage result (TW p.197)" } else { "it crashes (TW p.199)" }));
        crate::flight::engine_damage(b, u);
    }
}

/// The one question the rest of the engine asks when a vehicle may be gone (`mech_state::is_destroyed`): its cause, or None.
pub fn cause_of_loss(m: &Mech) -> Option<String> {
    let v = m.vehicle()?;
    if let Some(c) = &v.wrecked_by {
        return Some(c.clone());
    }
    if let Some((l, _)) = m.locations.iter().find(|(_, s)| s.destroyed) {
        return Some(format!("{} Destroyed", l));
    }
    // it can never move or shoot again: nothing is left of it in this battle (as a legless, weaponless 'Mech)
    if (v.engine_hit || v.motive_gone) && !get_weapons(m).into_iter().any(|w| weapon_works(m, w)) {
        return Some("Immobile, No Working Weapons".into());
    }
    None
}

/// Will this weapon ever fire again: sensors left, and an engine to feed an energy weapon (TW p.195)?
pub fn weapon_works(m: &Mech, w: ItemId) -> bool {
    let Some(v) = m.vehicle() else { return true };
    v.sensor_hits < 4 && !(v.engine_hit && needs_engine(m, w))
}

/// "Energy and pulse weapons" of the Engine Hit result (TW p.195).
pub fn needs_engine(m: &Mech, w: ItemId) -> bool {
    m.items[w].damage_type.as_deref() == Some("Energy")
}
