// Translated from INTEGRATION__physical_gear.py (session 22): talons, spikes, lances, vibroblades, shields.
use std::collections::BTreeSet;

use serde_json::Value;

use crate::battle::{Battle, UnitId};
use crate::damage_resolution::{apply_damage, explosion_structure, resolve_slot_hit};
use crate::equipment::{ItemId, Slot};
use crate::mech_state::{mech_shields, shield_row, DamageType, Mech, SlotInfo};
use crate::pyfmt::Num;

pub const SPIKE_REDUCTION: i64 = 4;
pub const SPIKE_RETALIATION: i64 = 2;
pub const SPIKE_CHARGE_BONUS: i64 = 2;
pub const TALON_MULTIPLIER: f64 = 1.5;
pub const LANCE_AP_TN: i64 = 9;
pub const LANCE_CHARGE_AP_TN: i64 = 5;
pub const TORSOS: [&str; 3] = ["Left Torso", "Right Torso", "Center Torso"];

fn norm(name: &str) -> String {
    name.replace([' ', '-'], "").to_uppercase()
}

/// Live Equipment in `loc` whose name holds `fragment`, one per instance (first-slot order).
fn live(mech: &Mech, loc: &str, fragment: &str) -> Vec<ItemId> {
    let mut seen: Vec<ItemId> = Vec::new();
    for s in mech.crits.get(loc).into_iter().flatten() {
        if let Slot::Item(i) = s {
            if norm(&mech.items[*i].name).contains(fragment) && !seen.contains(i) {
                seen.push(*i);
            }
        }
    }
    seen
}

fn foot_lost(mech: &Mech, leg: &str) -> bool {
    mech.destroyed_slot_info.iter().any(|((l, _), info)| l == leg && info.name == "Foot Actuator")
}

// ---- talons ---------------------------------------------------------------------------------------------------------
pub fn talon_legs(mech: &Mech) -> Vec<String> {
    mech.leg_locations.iter().filter(|leg| !mech.locations[leg.as_str()].destroyed && !live(mech, leg, "TALONS").is_empty() && !foot_lost(mech, leg)).cloned().collect()
}

pub fn dfa_talons(mech: &Mech) -> bool {
    let need = if mech.leg_locations.len() > 2 { 2 } else { mech.leg_locations.len() };
    talon_legs(mech).len() >= need
}

pub fn with_talons(damage: i64) -> i64 {
    (damage as f64 * TALON_MULTIPLIER + 0.5) as i64
}

// ---- spikes -----------------------------------------------------------------------------------------------------------
pub fn spike_clusters(mech: &Mech, loc: &str) -> usize {
    live(mech, loc, "SPIKES").len()
}

pub fn torso_spike_clusters(mech: &Mech) -> usize {
    TORSOS.iter().filter(|t| mech.locations.contains_key(**t)).map(|t| spike_clusters(mech, t)).sum()
}

/// p.196: a physical attack's damage to a spiked location -4, minimum 1. Returns (damage, spiked?).
pub fn spike_reduce(b: &mut Battle, target: UnitId, loc: &str, damage: i64, label: &str) -> (i64, bool) {
    if damage <= 0 || spike_clusters(&b.units[target], loc) == 0 {
        return (damage, false);
    }
    let cut = 1.max(damage - SPIKE_REDUCTION);
    let line = format!(
        "      Spikes at {}'s {}: {} -> {}{} (p.196).",
        b.units[target].side_name.clone().unwrap_or_default(),
        loc,
        damage,
        cut,
        if label.is_empty() { String::new() } else { format!(" ({})", label) }
    );
    b.log(line);
    (cut, true)
}

/// p.196: the attacker takes 2 damage split evenly over the location(s) that delivered the attack.
pub fn spike_retaliation(b: &mut Battle, attacker: UnitId, delivered_by: &[&str]) {
    let locs: Vec<&str> = delivered_by.iter().copied().filter(|l| b.units[attacker].locations.contains_key(*l)).collect();
    if locs.is_empty() {
        return;
    }
    let share = SPIKE_RETALIATION / locs.len() as i64;
    for loc in locs {
        if b.is_destroyed(attacker) {
            return;
        }
        let line = format!("      Spikes: {} takes {} to its {} (p.196).", b.units[attacker].side_name.clone().unwrap_or_default(), share, loc);
        b.log(line);
        apply_damage(b, attacker, loc, Num::I(share), "armor", DamageType::Physical);
    }
}

/// The declared choice (p.196) - only a 'Mech with torso spikes has it.
pub fn use_spikes_in_charge(b: &mut Battle, attacker: UnitId) -> bool {
    let clusters = torso_spike_clusters(&b.units[attacker]);
    if clusters == 0 {
        return false;
    }
    let name = b.units[attacker].side_name.clone().unwrap_or_default();
    crate::stubs::stub_charge_spikes(b, &name, clusters as i64)
}

pub fn charge_spike_bonus(attacker: &Mech, used: bool) -> i64 {
    if used { SPIKE_CHARGE_BONUS * torso_spike_clusters(attacker) as i64 } else { 0 }
}

/// p.196: offensive spikes - each time a spiked location takes damage from the charge, 1D6: on a 1 one cluster there
/// is destroyed.
pub fn spike_wear(b: &mut Battle, attacker: UnitId, loc: &str) {
    let clusters = live(&b.units[attacker], loc, "SPIKES");
    if clusters.is_empty() {
        return;
    }
    let die = b.pick_number(6);
    if die == 1 {
        let spike = clusters[0];
        let idx = b.units[attacker].crits[loc].iter().position(|s| *s == Slot::Item(spike)).unwrap();
        let line = format!("      Spikes at {}'s {}: 1D6 1 - the cluster is destroyed (p.196).", b.units[attacker].side_name.clone().unwrap_or_default(), loc);
        b.log(line);
        resolve_slot_hit(b, attacker, loc, idx, &Slot::Item(spike), 1, 1);
    }
}

// ---- lance --------------------------------------------------------------------------------------------------------------
pub fn lances(mech: &Mech) -> Vec<ItemId> {
    ["Left Arm", "Right Arm"].iter().flat_map(|arm| live(mech, arm, "LANCE")).collect()
}

/// p.194: 2D6 >= tn deals 1 point of internal structure damage to `loc` (no TSM) and so a critical-hit check.
pub fn lance_ap_check(b: &mut Battle, target: UnitId, loc: &str, tn: i64, why: &str) {
    if b.is_destroyed(target) || b.units[target].locations[loc].destroyed {
        return;
    }
    let roll = b.roll_2d6();
    let name = b.units[target].side_name.clone().unwrap_or_default();
    if roll < tn {
        b.log(format!("      Lance armor-piercing check ({}): needs {}, rolled {} - no effect (p.194).", why, tn, roll));
        return;
    }
    b.log(format!("      Lance armor-piercing check ({}): needs {}, rolled {} - 1 point to {}'s {} internal structure (p.194).", why, tn, roll, name, loc));
    explosion_structure(b, target, loc, Num::I(1), 0);
}

/// True if a hit on `loc` took armor but no internal structure: `before` = (armor + rear armor, structure).
pub fn armor_only(target: &Mech, loc: &str, before: (Num, Num)) -> bool {
    let v = &target.locations[loc];
    let armor_now = v.armor + v.rear_armor.unwrap_or(Num::I(0));
    armor_now < before.0 && v.structure == before.1
}

pub fn snapshot(target: &Mech, loc: &str) -> (Num, Num) {
    let v = &target.locations[loc];
    (v.armor + v.rear_armor.unwrap_or(Num::I(0)), v.structure)
}

// ---- vibroblades --------------------------------------------------------------------------------------------------------
pub fn vibro_row(size: &str) -> (i64, i64) {
    match size {
        "SMALL" => (7, 3),
        "MEDIUM" => (10, 5),
        "LARGE" => (14, 7),
        other => panic!("KeyError: {}", other),
    }
}

pub fn vibro_size(mech: &Mech, slot: ItemId) -> &'static str {
    let n = norm(&mech.items[slot].name);
    ["SMALL", "MEDIUM", "LARGE"].into_iter().find(|s| n.contains(s)).unwrap_or("MEDIUM")
}

/// (damage, heat, activated?) for a vibroblade attack.
pub fn vibro_attack(b: &mut Battle, u: UnitId, slot: ItemId, deactivated_damage: i64, tsm: bool) -> (i64, i64, bool) {
    let (damage, heat) = vibro_row(vibro_size(&b.units[u], slot));
    let name = b.units[u].side_name.clone().unwrap_or_default();
    let blade = b.units[u].items[slot].name.clone();
    if crate::stubs::stub_vibroblade(b, &name, &blade, false) {
        return (damage, heat, true);
    }
    (deactivated_damage.min(damage) * if tsm { 2 } else { 1 }, 0, false)
}

// ---- shields -------------------------------------------------------------------------------------------------------------
pub fn shield_bash_for(size: &str) -> i64 {
    match size {
        "SMALL" => 1,
        "MEDIUM" => 2,
        "LARGE" => 3,
        other => panic!("KeyError: {}", other),
    }
}

fn side_of(arm: &str) -> (&'static str, &'static str) {
    if arm == "Left Arm" { ("Left Torso", "Left Leg") } else { ("Right Torso", "Right Leg") }
}

/// The shield's Damage Capacity left (kept on the Equipment instance).
fn capacity(b: &mut Battle, u: UnitId, shield: ItemId, size: &str) -> i64 {
    if b.units[u].items[shield].shield_dc.is_none() {
        b.units[u].items[shield].shield_dc = Some(shield_row(size).2);
    }
    b.units[u].items[shield].shield_dc.unwrap()
}

/// The arm whose shield is raised this phase, or None.
pub fn raised_arm(mech: &Mech) -> Option<String> {
    mech.shield_raised.as_ref().and_then(|v| v.as_str()).map(|s| s.to_string())
}

/// Locations a RAISED shield on `arm` protects (p.195).
pub fn covered(mech: &Mech, arm: &str) -> BTreeSet<String> {
    let (torso, leg) = side_of(arm);
    let mut locs: Vec<&str> = vec![arm, "Center Torso", torso];
    if mech.mech_type != "tripod" || leg != "Center Leg" {
        locs.push(leg);
    }
    locs.into_iter().filter(|l| mech.locations.contains_key(*l)).map(|s| s.to_string()).collect()
}

/// The arms whose shield could be raised now (capacity left).
pub fn raisable(b: &mut Battle, u: UnitId) -> Vec<String> {
    let mut shields: Vec<String> = Vec::new();
    for (arm, s, size) in mech_shields(&b.units[u]) {
        if capacity(b, u, s, size) > 0 {
            shields.push(arm);
        }
    }
    shields
}

/// End of a person's move: raise a shield in the Movement Phase? Only a person is asked (`ask` says None for a bot: nothing changes).
pub fn raise_in_movement(b: &mut Battle, u: UnitId, ask: &mut dyn FnMut(&mut Battle, UnitId, &[String]) -> Option<Option<String>>) {
    b.shield_moved.retain(|x| *x != u);
    b.units[u].shield_raised = Some(Value::Null);
    let shields = raisable(b, u);
    if shields.is_empty() || b.units[u].prone || b.is_destroyed(u) {
        return;
    }
    if let Some(Some(arm)) = ask(b, u, &shields) {
        let name = b.units[u].side_name.clone().unwrap_or_default();
        b.units[u].shield_raised = Some(Value::String(arm.clone()));
        b.shield_moved.push(u);
        b.log(format!("  [Movement] {} raises its {} shield (p.195).", name, arm));
    }
}

/// Start of an attack phase: raise a shield? Sets mech.shield_raised for this phase and returns it.
pub fn declare_raise(b: &mut Battle, u: UnitId, phase: &str, ask: &mut dyn FnMut(&mut Battle, UnitId, &[String]) -> Option<Option<String>>) -> Option<String> {
    // a shield raised in the Movement Phase stays up through the ranged phase; a unit that declared a charge or a death from above
    // has no new say in either phase (a charge counts the shield only if it was raised in Movement; Daniel, 2026-12-12)
    let moved = b.shield_moved.contains(&u);
    let committed = b.units[u].charging.is_some() || b.units[u].dfa.is_some();
    if (moved && phase == "Ranged") || committed {
        if !moved {
            b.units[u].shield_raised = Some(Value::Null);
        }
        return raised_arm(&b.units[u]);
    }
    b.units[u].shield_raised = Some(Value::Null);
    let shields = raisable(b, u);
    if !shields.is_empty() && !b.units[u].prone {
        let name = b.units[u].side_name.clone().unwrap_or_default();
        // a person's unit: the page answers (mode "auto" raises, "choose" asks); None = no opinion, the stub decides (bots)
        let said = ask(b, u, &shields);
        let arm = match said {
            Some(a) => a,
            None => crate::stubs::stub_raise_shield(b, &name, phase, &shields),
        };
        if let Some(arm) = arm {
            b.units[u].shield_raised = Some(Value::String(arm.clone()));
            b.log(format!("  [{}] {} raises its {} shield (p.195).", phase, name, arm));
        }
    }
    raised_arm(&b.units[u])
}

pub fn lower(mech: &mut Mech) {
    mech.shield_raised = Some(Value::Null);
}

/// Locations that can't attack this phase behind a raised shield (p.195).
pub fn raised_blocks(mech: &Mech) -> BTreeSet<String> {
    match raised_arm(mech) {
        Some(arm) => covered(mech, &arm),
        None => BTreeSet::new(),
    }
}

/// Damage from outside to `loc` after the target's shields (p.195). Rear-hit-zone attacks bypass them.
pub fn shield_absorb(b: &mut Battle, target: UnitId, loc: &str, damage: i64, side: &str) -> i64 {
    if damage <= 0 || side == "rear" {
        return damage;
    }
    let raised = raised_arm(&b.units[target]);
    for (arm, shield, size) in mech_shields(&b.units[target]) {
        if loc != arm && !(raised.as_deref() == Some(arm.as_str()) && covered(&b.units[target], &arm).contains(loc)) {
            continue;
        }
        let dc = capacity(b, target, shield, size);
        if dc <= 0 {
            continue;
        }
        let took = damage.min(shield_row(size).1).min(dc);
        b.units[target].items[shield].shield_dc = Some(dc - took);
        let line = format!(
            "      {}'s {} shield ({}) absorbs {} of {} at {} (capacity left {}, p.195).",
            b.units[target].side_name.clone().unwrap_or_default(),
            size.to_lowercase(),
            arm,
            took,
            damage,
            loc,
            dc - took
        );
        b.log(line);
        if dc - took <= 0 {
            wreck(b, target, &arm, shield);
        }
        return damage - took;
    }
    damage
}

/// A shield whose Damage Capacity is used up is gone (its slots destroyed).
fn wreck(b: &mut Battle, u: UnitId, arm: &str, shield: ItemId) {
    let line = format!("      {}'s {} shield is destroyed (capacity used up).", b.units[u].side_name.clone().unwrap_or_default(), arm);
    b.log(line);
    let name = b.units[u].items[shield].name.clone();
    let m = &mut b.units[u];
    let n = m.crits[arm].len();
    for idx in 0..n {
        if m.crits[arm][idx] == Slot::Item(shield) {
            m.destroyed_slot_info.insert((arm.to_string(), idx), SlotInfo { name: name.clone(), instance_id: Some(shield) });
            m.crits.get_mut(arm).unwrap()[idx] = Slot::name("DESTROYED");
        }
    }
    if raised_arm(m).as_deref() == Some(arm) {
        m.shield_raised = Some(Value::Null);
    }
}

/// +damage to a punch with `arm` from its shield (p.195).
pub fn shield_bash(mech: &Mech, arm: &str) -> i64 {
    mech_shields(mech).iter().filter(|(a, _, _)| a == arm).map(|(_, _, size)| shield_bash_for(size)).sum()
}


/// Does the unit carry a vibroblade / a retractable blade (the equipment modes' rows)?
pub fn has_vibroblade(m: &Mech) -> bool {
    m.items.iter().any(|i| norm(&i.name).contains("VIBROBLADE"))
}
pub fn has_retractable_blade(m: &Mech) -> bool {
    m.items.iter().any(|i| i.name.replace([' ', '-'], "").to_uppercase().contains("RETRACTABLEBLADE"))
}

/// A working retractable blade in this arm (no slot of it hit), the first in the arm's slot list.
pub fn blade_in_arm(m: &Mech, arm: &str) -> Option<ItemId> {
    let dead: BTreeSet<ItemId> = m.destroyed_slot_info.values().filter_map(|i| i.instance_id).collect();
    m.crits.get(arm)?.iter().find_map(|s| match s {
        Slot::Item(i) if !dead.contains(i) && m.items[*i].name.replace([' ', '-'], "").to_uppercase().contains("RETRACTABLEBLADE") => Some(*i),
        _ => None,
    })
}

/// RETRACTABLE BLADE with a punch (Core p.195; code review G-B2): when a punch from an arm with a blade hits, the blade is extended and
/// retracted: one critical hit check in the location struck (on top of the usual one when structure was damaged, so two in all), then
/// 1D6: on a 1 the blade is destroyed (its topmost slot is marked off). The controller may choose not to; every unit here always does.
pub fn blade_punch(b: &mut Battle, attacker: UnitId, arm: &str, target: UnitId, loc: &str) {
    let Some(blade) = blade_in_arm(&b.units[attacker], arm) else { return };
    if b.is_destroyed(target) {
        return;
    }
    // the person's choice for the unit (Daniel, 2026-12-12): kept retracted, no critical check and no blade roll
    let name = b.units[attacker].side_name.clone().unwrap_or_default();
    if b.player.unit(&name).and_then(|c| c.blade_extend) == Some(false) {
        b.log(format!("      The retractable blade in the {} stays retracted (the controller's choice, p.195).", arm));
        return;
    }
    let t = &b.units[target];
    let armor_type = *t.armor_type.get(loc).unwrap_or(&crate::mech_state::ArmorType::Standard);
    let present = t.locations[loc].armor > Num::I(0);
    let modifier = crate::armor_rules::crit_roll_modifier(t.structure_type, Some(armor_type), present);
    let gone = t.locations[loc].destroyed;
    b.log(format!("      The retractable blade is extended in the punch: a critical hit check in {} (p.195).", loc));
    crate::damage_resolution::check_critical(b, target, loc, gone, modifier);
    let roll = b.pick_number(6);
    if roll != 1 {
        b.log(format!("      Blade check: rolled {} - the blade holds.", roll));
        return;
    }
    b.log(format!("      Blade check: rolled 1 - the retractable blade in the {} is destroyed (p.195).", arm));
    if let Some(i) = b.units[attacker].crits[arm].iter().position(|s| matches!(s, Slot::Item(x) if *x == blade)) {
        let slot = b.units[attacker].crits[arm][i].clone();
        resolve_slot_hit(b, attacker, arm, i, &slot, 1, 1);
    }
}
