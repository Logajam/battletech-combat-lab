//! A vehicle's own side of a ranged attack (spec T4, T6): when it cannot fire, what its damage does to its numbers, and the Weapon Attack Phase
//! its crew may spend clearing a stuck turret or a malfunctioning weapon (TW pp.192-196, 206).

use crate::battle::{Battle, UnitId};
use crate::damage_resolution::get_weapons;
use crate::equipment::ItemId;
use crate::fasthash::HashSet;
use crate::mech_state::Mech;
use crate::tn_parts::{put, Parts};

/// Why this vehicle makes no weapon attack this turn, or None.
pub fn silent(m: &Mech) -> Option<&'static str> {
    let v = m.vehicle()?;
    if v.stunned(m.turn_number) {
        Some("its crew is stunned, TW p.195")
    } else if v.sensor_hits >= 4 {
        Some("its sensors are gone, TW p.195")
    } else if v.clearing == Some(m.turn_number) {
        Some("its crew is busy clearing a jam, TW p.195")
    } else if v.flight.is_some_and(|f| f.crashed_turn == Some(m.turn_number)) {
        Some("it crashed this turn, TW p.68")
    } else {
        None
    }
}

/// The modifiers every one of its attacks has, named: sensors +1 a hit, the commander +1 (TW pp.194-195), no or basic fire control on a support
/// vehicle +2 / +1 (TW p.206), a haywire pod +1 (Core p.193).
pub fn condition_parts(b: &Battle, u: UnitId) -> Parts {
    let mut p: Parts = Vec::new();
    let Some(v) = b.units[u].vehicle() else { return p };
    put(&mut p, "damaged sensors", v.sensor_hits);
    put(&mut p, "commander hit", i64::from(v.commander_hit));
    if let Some(f) = &v.flight {
        put(&mut p, "co-pilot hit", i64::from(f.co_pilot_hit));
        put(&mut p, "flight stabilizer", i64::from(f.stabilizer_hit));
    }
    put(&mut p, "poor fire control", v.fire_control);
    put(&mut p, "it skidded this turn", i64::from(crate::vehicle_move::skidded(&b.units[u])));
    put(&mut p, "haywire pod", if crate::electronics::haywire_on(&b.units[u]) { 1 } else { 0 });
    p
}

/// `attack_resolution::firing_conditions` for a vehicle: (to-hit modifier, weapons that cannot fire, the note), or None.
pub fn conditions(b: &Battle, u: UnitId) -> Option<(i64, HashSet<ItemId>, String)> {
    let m = &b.units[u];
    if silent(m).is_some() {
        return None;
    }
    let v = m.vehicle()?;
    let mut out: HashSet<ItemId> = v.malfunctions.iter().copied().collect();
    out.extend(get_weapons(m).into_iter().filter(|w| !crate::vehicle_crits::weapon_works(m, *w)));
    out.extend(crate::tow::blocked_weapons(m));
    let parts = condition_parts(b, u);
    let note = parts.iter().map(|(l, n)| format!("{} {:+}", l, n)).collect::<Vec<_>>().join(", ");
    Some((parts.iter().map(|x| x.1).sum(), out, note))
}

/// The end-of-turn line of a vehicle: what is left of it and its damage, in its own words.
pub fn status(b: &mut Battle, u: UnitId) -> String {
    let gone = b.is_destroyed(u);
    let b = &*b;
    let m = &b.units[u];
    let v = m.vehicle().expect("a vehicle");
    let mut flags: Vec<String> = Vec::new();
    if m.shutdown {
        flags.push("SHUT DOWN".into());
    }
    let mut hurt = |on: bool, what: &str| {
        if on {
            flags.push(what.to_string());
        }
    };
    hurt(v.engine_hit, "engine dead");
    hurt(v.motive_gone, "cannot move");
    hurt(v.commander_hit, "commander hit");
    hurt(v.driver_hit, if v.motive.rotor() { "pilot hit" } else { "driver hit" });
    if let Some(d) = v.dive.filter(|d| d.at > 0) {
        hurt(true, &format!("under water, Depth {}", d.at));
    }
    if let Some(f) = &v.flight {
        hurt(true, &f.at.map_or("landed".to_string(), |l| format!("elevation {}", l)));
        hurt(f.co_pilot_hit, "co-pilot hit");
        hurt(f.stabilizer_hit, "flight stabilizer hit");
    }
    hurt(v.stunned_through.is_some_and(|t| t > m.turn_number), "crew stunned next turn");
    hurt(v.sensor_hits > 0, &format!("sensor hits {}", v.sensor_hits));
    hurt(!v.stabilizers.is_empty(), &format!("stabilizers hit: {}", v.stabilizers.join(", ")));
    hurt(!v.malfunctions.is_empty(), &format!("weapons jammed: {}", v.malfunctions.iter().map(|i| m.items[*i].name.clone()).collect::<Vec<_>>().join(", ")));
    for t in &v.turrets {
        let which = if v.turrets.len() > 1 { format!("{} ", t.location) } else { "turret ".to_string() };
        hurt(t.locked, &format!("{}locked", which));
        hurt(t.jammed && !t.locked, &format!("{}jammed", which));
    }
    if gone {
        flags.push(format!("DESTROYED ({})", m.cause_of_death.clone().unwrap_or_else(|| "None".into())));
    }
    let cruise = crate::mech_state::compute_walk_mp(m);
    format!(
        "{} @ {} {}: HP {}, cruise {} / flank {}{}",
        m.side_name.clone().unwrap_or_default(),
        m.hex.clone().unwrap_or_else(|| "None".into()),
        m.facing,
        crate::pyfmt::py_fmt_g(crate::attack_resolution::total_hp(m).f()),
        cruise,
        crate::mech_state::compute_running_mp(m),
        if flags.is_empty() { String::new() } else { format!(" [{}]", flags.join(", ")) }
    )
}

/// Average damage a plasma weapon does to a unit with no heat track over what it does to a 'Mech (`plasma_hit`).
pub fn plasma_extra(b: &mut Battle, attacker: UnitId, w: ItemId) -> f64 {
    let n = crate::weapon_rules::canonical_name(b, attacker, w);
    if n.contains("PLASMACANNON") {
        10.5
    } else if n.contains("PLASMARIFLE") {
        7.0
    } else {
        0.0
    }
}

/// A plasma weapon on a unit with no heat track does more damage instead (TW pp.139-140): a cannon 3D6, a rifle its own and 2D6 more, in 5-point
/// groups. True when it was one of them and the hit is done.
pub fn plasma_hit(b: &mut Battle, attacker: UnitId, target: UnitId, w: ItemId, attack: &crate::attack_resolution::DeclaredAttack) -> bool {
    let n = crate::weapon_rules::canonical_name(b, attacker, w);
    let dice = if n.contains("PLASMACANNON") { 3 } else if n.contains("PLASMARIFLE") { 2 } else { return false };
    let own = if dice == 2 { b.units[attacker].items[w].damage_per_shot.unwrap_or(0) } else { 0 };
    let rolled: i64 = (0..dice).map(|_| b.pick_number(6)).sum();
    let wname = b.units[attacker].items[w].name.clone();
    b.log(format!("    {} hit a unit with no heat track: {}{}D6 ({}) = {} damage in 5-point groups (TW pp.139-140).", wname, if own > 0 { format!("{} + ", own) } else { String::new() }, dice, rolled, own + rolled));
    let dtype = crate::attack_resolution::damage_type_for(b, attacker, w);
    crate::attack_resolution::apply_groups(b, target, own + rolled, 5, dtype, &attack.side, attack.cover, "");
    true
}

/// A stabilizer hit at the weapon's location counts the attacker's movement modifier a second time (TW p.195).
pub fn stabilizer_modifier(m: &Mech, locations: &[String]) -> i64 {
    match m.vehicle() {
        Some(v) if !v.stabilizers.is_empty() && locations.iter().any(|l| v.stabilizers.contains(l)) => crate::combat::mode_to_amm(&m.move_mode),
        _ => 0,
    }
}

/// What `stabilizer_modifier` can add for `m` as it stands: its movement modifier while a stabilizer is hit, else 0. A bot tries one move after
/// another on the unit, so a price or a fire estimate kept across them is filed under this too.
pub fn stabilizer_stamp(m: &Mech) -> i64 {
    match m.vehicle() {
        Some(v) if !v.stabilizers.is_empty() => crate::combat::mode_to_amm(&m.move_mode),
        _ => 0,
    }
}

/// Start of the Weapon Attack Phase: does the crew clear a stuck turret or a malfunction instead of firing (`stubs::stub_clear_jam`)?
pub fn decide_clearing(b: &mut Battle, u: UnitId, bots: &mut dyn crate::orchestrator::BotSet) {
    let turn = b.units[u].turn_number;
    let Some(v) = b.units[u].vehicle_mut() else { return };
    v.clearing = None;
    let stuck = v.turrets.iter().any(|t| t.jammed && !t.locked);
    if (!stuck && v.malfunctions.is_empty()) || b.is_destroyed(u) || silent(&b.units[u]).is_some() {
        return;
    }
    if bots.choose_clear_jam(b, u) {
        b.units[u].vehicle_mut().unwrap().clearing = Some(turn);
        let n = b.units[u].side_name.clone().unwrap_or_default();
        b.log(format!("  [Ranged] {}: its crew spends this phase clearing a jam and fires nothing (TW p.195).", n));
    }
}

/// End of the Weapon Attack Phase: one thing is cleared, a stuck turret first (TW pp.195-196).
pub fn finish_clearing(b: &mut Battle, u: UnitId) {
    let turn = b.units[u].turn_number;
    if b.is_destroyed(u) {
        return;
    }
    let Some(v) = b.units[u].vehicle_mut() else { return };
    if v.clearing != Some(turn) {
        return;
    }
    let mut weapon = None;
    let mut turret = None;
    if let Some(t) = v.turrets.iter_mut().find(|t| t.jammed && !t.locked) {
        t.jammed = false;
        turret = Some(t.location.to_lowercase());
    } else if !v.malfunctions.is_empty() {
        weapon = Some(v.malfunctions.remove(0));
    }
    let n = b.units[u].side_name.clone().unwrap_or_default();
    let what = match (turret, weapon) {
        (Some(t), _) => format!("the {} turns again", t),
        (_, Some(w)) => format!("the {} works again", b.units[u].items[w].name),
        _ => return,
    };
    b.log(format!("  [Ranged] {}: {} (TW p.195).", n, what));
}
