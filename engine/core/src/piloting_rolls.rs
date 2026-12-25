// Translated from mechsim/piloting_rolls.py (session 22).
//! Piloting Skill Rolls: modifiers, falls, stand-up, Movement and Attack Phase triggers, consciousness checks.
//! Every roll reads `b.piloting` (the Python's config.PILOTING, set per mech by `Battle::with_piloting`).

use std::collections::BTreeSet;

use serde_json::{json, Value};

use crate::battle::{Battle, UnitId};
use crate::fasthash::IndexMap;
use crate::damage_resolution::apply_damage;
use crate::hit_location::resolve_hit_location;
use crate::mech_state::*;
use crate::pyfmt::Num;

pub const DAMAGE_20_PLUS_MODIFIER: i64 = 1;
pub const LEG_ACTUATOR_DESTROYED_MODIFIER: i64 = 1;
pub const GYRO_HIT_MODIFIER: i64 = 2;
pub const PREEXISTING_ACTUATOR_MODIFIER: i64 = 1;
pub const PREEXISTING_GYRO_HIT_MODIFIER: i64 = 2;
pub const PREEXISTING_LEG_DESTROYED_MODIFIER: i64 = 4;
pub const QUAD_LEG_DESTROYED_MODIFIER: i64 = 1;
pub const STAND_UP_MODIFIER: i64 = -1;
pub const QUAD_PSR_MODIFIER: i64 = -2;
pub const TRIPOD_PSR_MODIFIER: i64 = -1;
pub const HD_GYRO_HIT_MODIFIER: i64 = 1;
pub const HD_GYRO_JUMP_MODIFIER: i64 = 2;
pub const COCKPIT_PSR_MODIFIER: i64 = 1;

fn sorted_set_json(s: impl Iterator<Item = String>) -> Value {
    let mut v: Vec<String> = s.collect();
    v.sort();
    json!(v)
}

fn destroyed_legs_set(m: &Mech) -> BTreeSet<String> {
    m.leg_locations.iter().filter(|l| m.locations[l.as_str()].destroyed).cloned().collect()
}

/// Destroyed FOOT actuators in a leg (from the record of destroyed slots).
pub fn foot_actuator_hits(m: &Mech, loc: &str) -> i64 {
    m.destroyed_slot_info.iter().filter(|((l, _), info)| l == loc && info.name == "Foot Actuator").count() as i64
}

/// The leg actuators that count for piloting rolls: hip, upper and lower leg, NOT the foot (Core p.99: a destroyed foot actuator forces
/// no PSR and adds no PSR modifier; it costs 1 Walking MP, +1 to kicks, and a PSR at 0 when the 'Mech jumps; Piloting Skill Roll Table
/// p.111, "Jumped with foot actuator hit": 0). `destroyed_leg_actuators` counts all four (it also drives MP and the jump trigger).
/// (Code review 2026-12-11, B2.)
pub fn psr_leg_actuators(m: &Mech) -> IndexMap<String, i64> {
    m.leg_locations.iter().map(|l| (l.clone(), (m.destroyed_leg_actuators.get(l).copied().unwrap_or(0) - foot_actuator_hits(m, l)).max(0))).collect()
}

pub fn snapshot_preexisting_damage(m: &mut Mech) {
    let mut snap = crate::fasthash::IndexMap::default();
    snap.insert("gyro_hits".to_string(), json!(m.gyro_hits));
    snap.insert("destroyed_leg_actuators".to_string(), json!(psr_leg_actuators(m)));
    snap.insert("destroyed_legs".to_string(), sorted_set_json(destroyed_legs_set(m).into_iter()));
    snap.insert("hip_legs".to_string(), sorted_set_json(m.destroyed_hip_locations.iter().cloned()));
    m.preexisting_damage_snapshot = snap;
}

/// Armor points that count toward the 20-damage piloting roll: only whole points (Core p.201, "only full armor pips removed count"),
/// so a half-damaged point of hardened armor still stands.
fn full_points(n: Num) -> Num {
    match n { Num::I(i) => Num::I(i), Num::F(f) => Num::I(f.ceil() as i64) }
}

/// A limb lost without being damaged (blown off by a 12 on the critical roll, or an arm lost with its side torso: Core p.88) loses its
/// structure, but that is not damage taken: it doesn't count toward the 20-damage PSR (p.97). Its structure goes into the phase
/// snapshot's "lost_without_damage", which `resolve_attack_phase_psr` takes off. (Code review 2026-12-11, B8.)
pub fn note_lost_without_damage(m: &mut Mech, loc: &str) {
    if m.pre_attack_phase_snapshot.is_empty() {
        return;
    }
    let left = m.locations[loc].structure;
    if left <= Num::I(0) {
        return;
    }
    let before = m.pre_attack_phase_snapshot.get("lost_without_damage").map_or(Num::I(0), Num::from_json);
    m.pre_attack_phase_snapshot.insert("lost_without_damage".to_string(), (before + left).to_json());
}

pub fn snapshot_pre_attack_phase(m: &mut Mech) {
    let mut total = Num::I(0);
    for v in m.locations.values() {
        total = total + full_points(v.armor) + full_points(v.rear_armor.unwrap_or(Num::I(0))) + v.structure;
    }
    let mut snap = crate::fasthash::IndexMap::default();
    snap.insert("total_armor_structure".to_string(), total.to_json());
    snap.insert("gyro_hits".to_string(), json!(m.gyro_hits));
    snap.insert("destroyed_leg_actuators".to_string(), json!(psr_leg_actuators(m)));
    snap.insert("destroyed_legs".to_string(), sorted_set_json(destroyed_legs_set(m).into_iter()));
    snap.insert("hip_legs".to_string(), sorted_set_json(m.destroyed_hip_locations.iter().cloned()));
    m.pre_attack_phase_snapshot = snap;
}

fn snap_strs(v: &Value) -> BTreeSet<String> {
    v.as_array().map_or_else(BTreeSet::new, |a| a.iter().map(|x| x.as_str().unwrap().to_string()).collect())
}

fn snap_actuators(v: &Value, loc: &str) -> i64 {
    v.get(loc).and_then(|x| x.as_i64()).unwrap_or(0)
}

/// live_hip_legs for a snapshot's sets.
fn live_hip_legs_snap(destroyed: &BTreeSet<String>, hips: &BTreeSet<String>) -> usize {
    hips.iter().filter(|l| !destroyed.contains(*l)).count()
}

/// The damage a 'Mech carries, as the piloting-roll modifiers read it: gyro hits, PSR-counting leg actuators (no foot), destroyed
/// legs, legs with a destroyed hip.
struct DamageState {
    gyro_hits: i64,
    actuators: IndexMap<String, i64>,
    destroyed: BTreeSet<String>,
    hips: BTreeSet<String>,
}

impl DamageState {
    fn now(m: &Mech) -> DamageState {
        DamageState { gyro_hits: m.gyro_hits, actuators: psr_leg_actuators(m), destroyed: destroyed_legs_set(m), hips: m.destroyed_hip_locations.iter().cloned().collect() }
    }
    /// From a snapshot (`snapshot_pre_attack_phase`); None if no snapshot was taken.
    fn of(snap: &IndexMap<String, Value>) -> Option<DamageState> {
        if snap.is_empty() {
            return None;
        }
        let actuators = snap["destroyed_leg_actuators"].as_object().map_or_else(IndexMap::default, |o| o.iter().map(|(k, v)| (k.clone(), v.as_i64().unwrap_or(0))).collect());
        Some(DamageState { gyro_hits: snap["gyro_hits"].as_i64().unwrap(), actuators, destroyed: snap_strs(&snap["destroyed_legs"]), hips: snap.get("hip_legs").map_or_else(BTreeSet::new, snap_strs) })
    }
}

/// The damage modifiers of a damage state, as named items: gyro, leg actuators, legs (Core p.111, Preexisting Damage).
fn damage_items(m: &Mech, d: &DamageState) -> crate::tn_parts::Parts {
    use crate::tn_parts::put;
    let mut p: crate::tn_parts::Parts = Vec::new();
    if let Some(v) = m.vehicle() {
        put(&mut p, "motive damage and driver hits", v.driving_modifier());
        return p;
    }
    if m.kind_data.is_some() {
        return p;
    }
    if crate::convert::rolls(m) {
        return crate::convert::driving_items(m);
    }
    put(&mut p, "a LAM pilot's hits", crate::airmech::pilot_items(m));
    if crate::airmech::aloft(m).is_some() {
        p.extend(crate::airmech::flight_items(m, d.gyro_hits));
        return p;
    }
    put(&mut p, "gyro hits taken earlier", d.gyro_hits * if has_hd_gyro(m) { HD_GYRO_HIT_MODIFIER } else { PREEXISTING_GYRO_HIT_MODIFIER });
    let mut act = 0;
    for loc in &m.leg_locations {
        if !d.destroyed.contains(loc) {
            act += d.actuators.get(loc).copied().unwrap_or(0) * PREEXISTING_ACTUATOR_MODIFIER;
        }
    }
    put(&mut p, "leg actuators destroyed earlier", act);
    let lost = d.destroyed.len() as i64;
    if is_quad(m) {
        put(&mut p, "legs destroyed earlier", if lost <= 2 { lost * QUAD_LEG_DESTROYED_MODIFIER } else { PREEXISTING_LEG_DESTROYED_MODIFIER });
        if live_hip_legs_snap(&d.destroyed, &d.hips) > 0 {
            put(&mut p, "a quad with a hip out keeps a leg", -PREEXISTING_ACTUATOR_MODIFIER);
        }
    } else {
        put(&mut p, "legs destroyed earlier", lost * PREEXISTING_LEG_DESTROYED_MODIFIER);
    }
    p
}

/// The modifier for the damage the 'Mech carries NOW (Core p.110: damage already taken adds its modifier to every later PSR, the
/// same turn included; the p.110 example adds an earlier gyro hit to a later kick's roll). Code review 2026-12-11, B1: this used to
/// read the turn-start snapshot, so damage from an earlier phase of the same turn added nothing.
pub fn preexisting_modifier(m: &Mech) -> i64 {
    damage_items(m, &DamageState::now(m)).iter().map(|(_, v)| v).sum()
}

/// The damage modifier for an Attack Phase PSR: the damage carried at the START of the phase (`pre_attack_phase_snapshot`); this
/// phase's new damage is counted by its own triggers (`resolve_attack_phase_psr`), not twice.
fn phase_start_items(m: &Mech) -> crate::tn_parts::Parts {
    DamageState::of(&m.pre_attack_phase_snapshot).map_or_else(Vec::new, |d| damage_items(m, &d))
}

/// Hardened armor on ANY location makes every piloting roll +1 (the owner, 2026-12-18, rules audit F-2: "+1 piloting applies if its anywhere";
/// the -1 Running MP is the leg-only one, `mech_state::running_mp_at`). The check used to look at the leg locations only: the one cause behind
/// a 'Mech with hardened torso armor and plain legs rolling at the plain target number.
pub fn has_hardened_armor_anywhere(m: &Mech) -> bool {
    m.armor_type.values().any(|t| *t == ArmorType::Hardened)
}

pub fn special_case_modifier(m: &Mech) -> i64 {
    let mut total = 0;
    if m.vehicle().is_some_and(|v| v.erratic) {
        total += 1; // driving erratically (TW p.222)
    }
    if has_hardened_armor_anywhere(m) {
        total += 1;
    }
    if (m.mech_type == "quad" || m.mech_type == "quadvee" && !crate::convert::rolls(m)) && destroyed_leg_count(m) == 0 {
        total += QUAD_PSR_MODIFIER;
    }
    if m.mech_type == "tripod" && destroyed_leg_count(m) == 0 {
        total += TRIPOD_PSR_MODIFIER;
    }
    total += tripod_pilot_modifier(m);
    if leg_aes_working(m) && !crate::convert::rolls(m) {
        total -= 2;
    }
    if has_small_cockpit(m) || has_torso_cockpit(m) {
        total += COCKPIT_PSR_MODIFIER;
    }
    total += torso_cockpit_sensor_penalty(m);
    total += crate::advanced_weapons::interference(m);
    if m.modular_armor.iter().any(|id| m.items[*id].modular_points.unwrap_or(0) > 0) {
        total += 1;
    }
    total
}

/// May the 'Mech's piloting roll be made at all? A shut-down 'Mech, or one whose MechWarrior is unconscious, fails every PSR automatically
/// (Core p.110 / p.117; other-actions "auto_fail"; TW p.59). A tripod's gunner takes over the piloting at its own modifier
/// (`tripod_pilot_modifier`). A command console's second warrior can take the controls only by swapping in the End Phase (p.203).
/// (Code review 2026-12-11, B9: an unconscious pilot used to give +3, the TO:AR ejection table's item, and some paths rolled anyway.)
pub fn psr_auto_fail(m: &Mech) -> Option<&'static str> {
    if m.shutdown {
        Some("shut down")
    } else if all_crew_unconscious(m) {
        Some("all crew unconscious")
    } else if pilot_unconscious(m) && !crate::convert::gunner_can_drive(m) {
        Some("MechWarrior unconscious")
    } else {
        None
    }
}

/// `preexisting_modifier` + `special_case_modifier` as named items (the owner, 2026-12-10: every calculated number shown item by item; tn_parts.rs).
/// The two lists add up to exactly those two functions (a test pins that).
pub fn mech_items(m: &Mech) -> crate::tn_parts::Parts {
    let mut p = damage_items(m, &DamageState::now(m));
    p.extend(special_items(m));
    p
}

/// `special_case_modifier` as named items.
fn special_items(m: &Mech) -> crate::tn_parts::Parts {
    use crate::tn_parts::put;
    let mut p: crate::tn_parts::Parts = Vec::new();
    put(&mut p, "hardened armor", if has_hardened_armor_anywhere(m) { 1 } else { 0 });
    put(&mut p, "quad with every leg", if (m.mech_type == "quad" || m.mech_type == "quadvee" && !crate::convert::rolls(m)) && destroyed_leg_count(m) == 0 { QUAD_PSR_MODIFIER } else { 0 });
    put(&mut p, "tripod with every leg", if m.mech_type == "tripod" && destroyed_leg_count(m) == 0 { TRIPOD_PSR_MODIFIER } else { 0 });
    put(&mut p, if m.shift.is_some() { "the gunner at the controls" } else { "tripod pilot" }, tripod_pilot_modifier(m));
    put(&mut p, "leg AES", if leg_aes_working(m) && !crate::convert::rolls(m) { -2 } else { 0 });
    put(&mut p, "small or torso-mounted cockpit", if has_small_cockpit(m) || has_torso_cockpit(m) { COCKPIT_PSR_MODIFIER } else { 0 });
    put(&mut p, "damaged torso-cockpit sensors", torso_cockpit_sensor_penalty(m));
    put(&mut p, "taser interference", crate::advanced_weapons::interference(m));
    put(&mut p, "modular armor still on", if m.modular_armor.iter().any(|id| m.items[*id].modular_points.unwrap_or(0) > 0) { 1 } else { 0 });
    p
}

/// Name the items of the next `roll_psrs` for unit `u`: its own standing items and the caller's (`extras`, nothing that is zero is kept).
pub fn name_psr(b: &mut Battle, u: UnitId, extras: &[(&str, i64)]) {
    let mut items = mech_items(&b.units[u]);
    for (l, v) in extras {
        crate::tn_parts::put(&mut items, l, *v);
    }
    b.psr_items = items;
}

pub fn fall_damage(m: &Mech) -> i64 {
    (m.mass.unwrap() as f64 / 10.0).ceil() as i64
}

/// Shared fall handler: prone, falling damage in 5-point clusters, the seatbelt check.
pub fn resolve_fall(b: &mut Battle, u: UnitId, cause: &str, levels: i64, side: Option<&str>) {
    if b.units[u].vehicle().is_some() {
        return crate::vehicle_move::drop_down(b, u, levels);
    }
    if b.units[u].infantry().is_some() {
        return crate::infantry_fire::drop_down(b, u, levels);
    }
    if b.units[u].proto().is_some() {
        return crate::proto::drop_down(b, u, levels);
    }
    if crate::airmech::aloft(&b.units[u]).is_some() {
        return crate::airmech::crash(b, u, cause, crate::airmech::missed(&b.units[u]));
    }
    // (a QuadVee on its tracks is hurt by a drop like any 'Mech, but stays on them)
    b.units[u].prone = b.units[u].can_fall();
    crate::anti_mech::host_fell(b, u);
    let levels = levels + crate::buildings::wall_levels(b, u);
    let (side, side_note): (String, String) = match side {
        None => {
            let die = b.pick_number(6);
            let s = if die == 1 { "rear" } else { "front" };
            (s.to_string(), format!("1D6 {}: {}", die, s))
        }
        Some(s) => (s.to_string(), s.to_string()),
    };
    let mut total_damage = fall_damage(&b.units[u]) * (levels + 1);
    let divisor = crate::water::fall_damage_divisor(b, u);
    total_damage = crate::pyfmt::py_floordiv(total_damage, divisor);
    let cause_note = if cause.is_empty() { String::new() } else { format!(" ({})", cause) };
    let (chassis, model) = (b.units[u].chassis.clone(), b.units[u].model.clone());
    b.log(format!(
        "FALL{}: {} {} takes {} falling damage{} ({} table, 5-pt clusters).",
        cause_note, chassis, model, total_damage, if divisor > 1 { " (halved: water, p.115)" } else { "" }, side_note
    ));
    b.ev("FALL").unit(u).sub(if cause.is_empty() { "unknown" } else { cause }).n(total_damage).emit(b);
    let mut remaining = total_damage;
    while remaining > 0 {
        let cluster = remaining.min(5);
        let loc_roll = b.roll_2d6();
        let loc = resolve_hit_location(b, u, loc_roll, &side);
        b.log(format!("  Fall cluster ({} dmg): rolled {} -> {}", cluster, loc_roll, loc));
        crate::damage_resolution::head_hit_pilot(b, u, &loc, cluster, "head hit in a fall");
        apply_damage(b, u, &loc, Num::I(cluster), if side == "rear" { "rear_armor" } else { "armor" }, DamageType::Impact);
        remaining -= cluster;
        if b.is_destroyed(u) {
            return;
        }
    }
    let needed = b.piloting + levels;
    let level_note = if levels != 0 { format!(" (Piloting {} + {} levels)", b.piloting, levels) } else { String::new() };
    if is_immobile(&b.units[u]) || needed > 12 {
        crate::mech_state::pilot_hit(&mut b.units[u], 1, false);
        let why = if is_immobile(&b.units[u]) { "immobile".to_string() } else { format!("needs {}", needed) };
        let ph = b.units[u].pilot_hits;
        b.log(format!("  Seatbelt check: {} - pilot takes 1 hit automatically ({}/6).", why, ph));
        b.ev("PILOT_HIT").unit(u).n(ph).sub("fall").emit(b);
    } else {
        let roll = b.roll_2d6();
        if roll < needed {
            crate::mech_state::pilot_hit(&mut b.units[u], 1, false);
            let ph = b.units[u].pilot_hits;
            b.log(format!("  Seatbelt check: needs {}{}. Rolled {}. FAILED - pilot takes 1 hit ({}/6).", needed, level_note, roll, ph));
            b.ev("PILOT_HIT").unit(u).n(ph).sub("fall").emit(b);
        } else {
            b.log(format!("  Seatbelt check: needs {}{}. Rolled {}. Pilot unharmed.", needed, level_note, roll));
        }
    }
    if console_active(&b.units[u]) {
        let roll = if is_immobile(&b.units[u]) || needed > 12 { None } else { Some(b.roll_2d6()) };
        if roll.is_none_or(|r| r < needed) {
            let sh = b.units[u].secondary_hits.unwrap_or(0) + 1;
            b.units[u].secondary_hits = Some(sh);
            let how = match roll {
                None => "automatic".to_string(),
                Some(r) => format!("rolled {}", r),
            };
            b.log(format!("  Seatbelt check (command console warrior): {} - takes 1 hit ({}/6).", how, sh));
        }
    }
    crate::hazards::after_fall(b, u);
    b.is_destroyed(u);
}

/// p.110 Multiple Rolls: `count` PSRs one at a time at Piloting + modifier; the first failure is a fall.
/// +1 to any PSR the 'Mech makes while in an ice hex (Core p.124 with errata v0.1: no PSR for entering ice, but every PSR made in the
/// hex is harder; Piloting Skill Roll Table p.111). Added by `roll_psrs` and the stand-up roll. (Code review 2026-12-11, G-A1.)
pub fn ice_modifier(b: &Battle, u: UnitId) -> i64 {
    if crate::airmech::aloft(&b.units[u]).is_some() {
        return 0;
    }
    match b.units[u].hex.as_ref().and_then(|h| b.board.hexes.get(h)) {
        Some(info) if info.features.has("ice") => 1,
        _ => 0,
    }
}

pub fn roll_psrs(b: &mut Battle, count: i64, modifier: i64, what: &str) -> bool {
    roll_psrs_margin(b, count, modifier, what) >= 0
}

/// `roll_psrs` with the margin: 0 or more passed, less than 0 the points it failed by.
pub fn roll_psrs_margin(b: &mut Battle, count: i64, modifier: i64, what: &str) -> i64 {
    // a vehicle's driving roll fails without a fall, and its caller says what comes of it
    let vehicle = b.psr_unit.is_some_and(|u| b.units[u].vehicle().is_some() || crate::airmech::aloft(&b.units[u]).is_some());
    let (failed, passed) = if vehicle { ("", "") } else { ("falls.", "remains standing.") };
    roll_psrs_words(b, count, modifier, what, failed, passed)
}

/// `roll_psrs` for a roll whose failure is not a fall: the words the log ends with, failed and passed.
pub fn roll_psrs_as(b: &mut Battle, count: i64, modifier: i64, what: &str, failed: &str, passed: &str) -> bool {
    roll_psrs_words(b, count, modifier, what, failed, passed) >= 0
}

fn roll_psrs_words(b: &mut Battle, count: i64, modifier: i64, what: &str, failed: &str, passed: &str) -> i64 {
    let end = |word: &str, what: &str| if what.is_empty() { format!("  {}.", word) } else { format!("  {} - {}", word, what) };
    // no roll for a shut-down 'Mech or an unconscious MechWarrior: it fails (psr_auto_fail; B9)
    if let Some(why) = b.psr_unit.and_then(|u| psr_auto_fail(&b.units[u])) {
        b.psr_items.clear();
        let name = b.psr_unit.and_then(|u| b.units[u].side_name.clone()).unwrap_or_default();
        b.log(format!("{}{}: {} - fails automatically (p.110).", if name.is_empty() || what.contains(&name) { String::new() } else { format!("{}: ", name) }, what, why));
        b.log(end("Failed", if failed.is_empty() { "falls." } else { failed }));
        return -12;
    }
    let ice = b.psr_unit.map_or(0, |u| ice_modifier(b, u));
    let needed = b.piloting + modifier + ice;
    // the line says WHOSE roll it is (a label already naming the unit is left alone); a leading "[Tag]" stays first
    let what = &match b.psr_unit.and_then(|u| b.units[u].side_name.clone()) {
        Some(n) if !what.contains(&n) => match what.strip_prefix('[').and_then(|r| r.split_once("] ")) {
            Some((tag, rest)) => format!("[{}] {}: {}", tag, n, rest),
            None => format!("{}: {}", n, what),
        },
        _ => what.to_string(),
    };
    // the number in its named items: the caller's (`psr_items`), else its whole modifier as one line (callers that have not named theirs yet)
    let named = std::mem::take(&mut b.psr_items);
    let mut p: crate::tn_parts::Parts = vec![(b.psr_unit.map_or("piloting skill", |u| crate::tn_parts::skill_word(&b.units[u])).to_string(), b.piloting)];
    if named.is_empty() {
        crate::tn_parts::put(&mut p, "modifiers for this roll", modifier);
    } else {
        p.extend(named);
    }
    crate::tn_parts::put(&mut p, "standing on ice", ice);
    let tn_text = crate::tn_parts::text(&crate::tn_parts::close(p, needed, "other"));
    for i in 1..=count {
        let roll = b.roll_2d6();
        let idx = if count > 1 { format!(" {}/{}", i, count) } else { String::new() };
        b.log(format!("{}{}: needs {} ({}). Rolled {}.", what, idx, needed, tn_text, roll));
        if roll < needed {
            crate::airmech::note_miss(b, needed - roll);
            let more = if i < count { format!(" ({} more not rolled.)", count - i) } else { String::new() };
            b.log(format!("{}{}", end("Failed", failed), more));
            return roll - needed;
        }
    }
    b.log(end("Succeeded", passed));
    0
}

pub fn can_stand(m: &Mech) -> bool {
    if gyro_destroyed(m) {
        return false;
    }
    let legs_lost = destroyed_leg_count(m);
    let arms_lost = ["Left Arm", "Right Arm"].iter().filter(|l| m.locations.get(**l).is_some_and(|x| x.destroyed)).count() as i64;
    if is_quad(m) {
        return legs_lost < 4;
    }
    legs_lost < 2 && !(legs_lost == 1 && arms_lost == 2)
}

/// Which Movement Phase PSR trigger applies moving in `mode` ("running" / "jump"), or None.
pub fn movement_psr_trigger(m: &Mech, mode: &str) -> Option<&'static str> {
    if crate::convert::rolls(m) || crate::airmech::flying(m) {
        return None; // no rolls against falling in Vehicle mode (IO p.133), nor on its jets
    }
    if m.gyro_hits > 0 && (mode == "jump" || !has_hd_gyro(m)) {
        return Some("gyro hit");
    }
    if is_quad(m) {
        return quad_trigger(m, mode);
    }
    if mode == "jump" && m.leg_locations.iter().any(|l| m.destroyed_leg_actuators.get(l).copied().unwrap_or(0) > 0 || m.locations[l.as_str()].destroyed) {
        return Some("leg actuator/leg destroyed while jumping");
    }
    if mode == "running" && m.leg_locations.iter().any(|l| m.destroyed_hip_locations.contains(l) || m.locations[l.as_str()].destroyed) {
        return Some("Hip/leg destroyed while running");
    }
    None
}

fn quad_counts(m: &Mech, mode: &str) -> i64 {
    let lost = destroyed_leg_count(m);
    if mode == "running" {
        return hip_effects(m) + if lost >= 3 { 1 } else { 0 };
    }
    let live: Vec<&String> = m.leg_locations.iter().filter(|l| !m.locations[l.as_str()].destroyed).collect();
    let hips = live_hip_legs(m);
    let damaged: Vec<&&String> = live.iter().filter(|l| m.destroyed_leg_actuators.get(l.as_str()).copied().unwrap_or(0) > if hips.contains(l) { 1 } else { 0 }).collect();
    let hip_only = hips.iter().filter(|l| !damaged.iter().any(|d| ***d == **l)).count() as i64;
    damaged.len() as i64 + 0.max(hip_only - 1) + if lost >= 2 { 1 } else { 0 }
}

fn quad_trigger(m: &Mech, mode: &str) -> Option<&'static str> {
    if (mode == "running" || mode == "jump") && quad_counts(m, mode) != 0 {
        Some("a quad's leg damage")
    } else {
        None
    }
}

/// How many Movement Phase PSRs moving in `mode` forces.
pub fn movement_psr_count(m: &Mech, mode: &str) -> i64 {
    if movement_psr_trigger(m, mode).is_none() {
        return 0;
    }
    let mut count = if m.gyro_hits > 0 && (mode == "jump" || !has_hd_gyro(m)) { 1 } else { 0 };
    if is_quad(m) {
        return count + quad_counts(m, mode);
    }
    for loc in &m.leg_locations {
        if m.locations[loc.as_str()].destroyed {
            count += 1;
        } else if mode == "jump" && m.destroyed_leg_actuators.get(loc).copied().unwrap_or(0) > 0 {
            count += 1;
        } else if mode == "running" && m.destroyed_hip_locations.contains(loc) {
            count += 1;
        }
    }
    count
}

pub fn hd_gyro_jump_adjust(m: &Mech, mode: &str) -> i64 {
    if mode == "jump" && has_hd_gyro(m) && m.gyro_hits > 0 {
        HD_GYRO_JUMP_MODIFIER - m.gyro_hits * HD_GYRO_HIT_MODIFIER
    } else {
        0
    }
}

/// Target number of the Movement Phase PSR this mech would make moving in `mode`, or None.
pub fn movement_psr_target_number(m: &Mech, mode: &str) -> Option<i64> {
    movement_psr_trigger(m, mode)?;
    Some(m.piloting + preexisting_modifier(m) + special_case_modifier(m) + hd_gyro_jump_adjust(m, mode))
}

/// Movement Phase PSR trigger: true if the mech remains standing.
pub fn check_movement_psr(b: &mut Battle, u: UnitId, mode: &str, cause: Option<&str>) -> bool {
    let trigger = match movement_psr_trigger(&b.units[u], mode) {
        None => return true,
        Some(t) => t,
    };
    let m = &b.units[u];
    let modifier = preexisting_modifier(m) + special_case_modifier(m) + hd_gyro_jump_adjust(m, mode);
    let count = movement_psr_count(m, mode);
    let mut items = mech_items(m);
    crate::tn_parts::put(&mut items, "heavy-duty gyro hit, jumping", hd_gyro_jump_adjust(m, mode));
    b.psr_items = items;
    if !roll_psrs(b, count, modifier, &format!("Movement Phase PSR ({} mode, {})", mode, trigger)) {
        let c = cause.map(|s| s.to_string()).unwrap_or_else(|| format!("failed Movement Phase PSR ({})", mode));
        resolve_fall(b, u, &c, 0, None);
        return false;
    }
    true
}

/// Movement Phase stand-up retry loop; returns the running MP left (0 if still prone).
pub fn resolve_stand_up(b: &mut Battle, u: UnitId, mp_available: Option<i64>) -> i64 {
    stand_up_tries(b, u, mp_available, false).0
}

/// ONE attempt to stand, for a person's unit (the owner, 2026-11-26, INTEGRATION__UI_SYNC.md Section 14 G3: a failed roll is reported and the
/// player decides again from where the 'Mech lies; Core p.51 allows repeated attempts while the MP last). Returns (running MP left, stood):
/// after a failed attempt the MP left are those after the 2 it cost, and the unit is prone.
pub fn resolve_stand_attempt(b: &mut Battle, u: UnitId, mp_available: Option<i64>) -> (i64, bool) {
    stand_up_tries(b, u, mp_available, true)
}

/// The stand-up attempts: until one succeeds or the MP run out (the bots), or just one (`once`, a person's unit).
fn stand_up_tries(b: &mut Battle, u: UnitId, mp_available: Option<i64>, once: bool) -> (i64, bool) {
    if !can_stand(&b.units[u]) {
        b.log("Cannot stand (destroyed gyro, or too many legs / arms lost - pp.51, 98). Remains prone.");
        return (0, false);
    }
    if b.units[u].pilot_hits >= 5 {
        b.log("Pilot has 5+ hits - remaining prone rather than risk a stand attempt.");
        return (0, false);
    }
    let mut running_mp = match mp_available {
        None => compute_running_mp(&b.units[u]),
        Some(m) => m,
    };
    if running_mp <= 0 {
        b.log("No running MP available - cannot attempt to stand (minimum movement rule). Remains prone.");
        return (0, false);
    }
    let mut attempt = 0;
    loop {
        attempt += 1;
        if attempt > 1 {
            if running_mp < 2 {
                b.log("Insufficient MP (<2) remaining for another stand attempt. Remains prone.");
                return (0, false);
            }
            if b.units[u].pilot_hits >= 5 {
                b.log("Pilot reached 5 hits from a failed stand attempt - stopping, remains prone.");
                return (0, false);
            }
        }
        running_mp = 0.max(running_mp - 2);
        let (roll, needed): (Option<i64>, i64);
        if is_quad(&b.units[u]) && destroyed_leg_count(&b.units[u]) == 0 {
            b.log(format!("Stand attempt {}: a quad with no leg destroyed stands without a PSR (p.238).", attempt));
            b.ev("STAND_ATTEMPT").unit(u).ok(true).emit(b);
            roll = None;
            needed = 0;
        } else {
            let m = &b.units[u];
            let modifier = preexisting_modifier(m) + special_case_modifier(m) + STAND_UP_MODIFIER + ice_modifier(b, u);
            needed = b.piloting + modifier;
            let r = b.roll_2d6();
            roll = Some(r);
            let mut items = vec![(crate::tn_parts::skill_word(&b.units[u]).to_string(), b.piloting)];
            items.extend(mech_items(&b.units[u]));
            items.push(("standing up".to_string(), STAND_UP_MODIFIER));
            crate::tn_parts::put(&mut items, "standing on ice", ice_modifier(b, u));
            let text = crate::tn_parts::text(&crate::tn_parts::close(items, needed, "other"));
            b.log(format!("Stand attempt {}: needs {} ({}). Rolled {}.", attempt, needed, text, r));
            b.ev("STAND_ATTEMPT").unit(u).tn(needed).roll(r).ok(r >= needed).emit(b);
        }
        if let Some(r) = roll {
            if r < needed {
                b.log("  Failed to stand.");
                resolve_fall(b, u, "failed to stand", 0, None);
                if b.is_destroyed(u) {
                    return (0, false);
                }
                if once {
                    return (running_mp, false);
                }
                continue;
            }
        }
        b.units[u].prone = false;
        let (chassis, model) = (b.units[u].chassis.clone(), b.units[u].model.clone());
        let mode = if b.stand_walk_of(u) >= 0 { "walking" } else { "running" }; // the mode declared before the first attempt (p.51)
        b.log(format!("  Success - {} {} is standing (remaining {} MP {}).", chassis, model, mode, running_mp));
        // Standing is part of the unit's walk or run (Core p.51): a run's PSR (damaged gyro or hip, p.98) comes with the end-of-movement
        // checks, and only if the unit's move is a run. (Code review 2026-12-11, B7: a running PSR was rolled here at once, before any
        // move, and then the end-of-movement checks were skipped.)
        return (running_mp, true);
    }
}

/// CAREFUL STAND (TO:AR p.22, "Careful Stand"): the 'Mech spends its whole Movement Phase standing, ONE attempt,
/// and counts as having walked. With more than 2 Walking MP the Piloting Skill Roll is -2; with 1 or 2 there is no modifier.
/// A failed roll is a fall (no second try this turn). Returns true if the 'Mech is standing afterwards. The caller sets the mode and
/// leaves no MP to spend.
pub fn resolve_careful_stand(b: &mut Battle, u: UnitId) -> bool {
    if !can_stand(&b.units[u]) {
        b.log("Cannot stand (destroyed gyro, or too many legs / arms lost - pp.51, 98). Remains prone.");
        return false;
    }
    if b.units[u].pilot_hits >= 5 {
        b.log("Pilot has 5+ hits - remaining prone rather than risk a stand attempt.");
        return false;
    }
    let walk = compute_walk_mp(&b.units[u]);
    if walk <= 0 {
        b.log("No Walking MP - cannot attempt a careful stand. Remains prone.");
        return false;
    }
    if is_quad(&b.units[u]) && destroyed_leg_count(&b.units[u]) == 0 {
        b.log("Careful stand: a quad with no leg destroyed stands without a PSR (p.238).");
        b.ev("STAND_ATTEMPT").unit(u).ok(true).emit(b);
    } else {
        let m = &b.units[u];
        let careful = if walk > CAREFUL_STAND_FREE_MP { CAREFUL_STAND_MODIFIER } else { 0 };
        let modifier = preexisting_modifier(m) + special_case_modifier(m) + STAND_UP_MODIFIER + careful;
        let needed = b.piloting + modifier;
        let r = b.roll_2d6();
        let mut items = vec![(crate::tn_parts::skill_word(&b.units[u]).to_string(), b.piloting)];
        items.extend(mech_items(&b.units[u]));
        items.push(("standing up".to_string(), STAND_UP_MODIFIER));
        crate::tn_parts::put(&mut items, "taking its time (TO:AR p.22)", careful);
        let text = crate::tn_parts::text(&crate::tn_parts::close(items, needed, "other"));
        b.log(format!("Careful stand: needs {} ({}). Rolled {}.", needed, text, r));
        b.ev("STAND_ATTEMPT").unit(u).tn(needed).roll(r).ok(r >= needed).emit(b);
        if r < needed {
            b.log("  Failed to stand.");
            resolve_fall(b, u, "failed to stand", 0, None);
            return false;
        }
    }
    b.units[u].prone = false;
    let (chassis, model) = (b.units[u].chassis.clone(), b.units[u].model.clone());
    b.log(format!("  Success - {} {} is standing (it walked: the whole Movement Phase was spent).", chassis, model));
    true
}

/// A careful stand with more Walking MP than this earns the -2 (TO:AR: "more than 2 Walking MP").
pub const CAREFUL_STAND_FREE_MP: i64 = 2;
pub const CAREFUL_STAND_MODIFIER: i64 = -2;

/// After each attack phase. forced_triggers: extra (reason, modifier) PSR triggers that aren't damage.
pub fn resolve_attack_phase_psr(b: &mut Battle, u: UnitId, forced_triggers: &[(String, i64)]) {
    attack_phase_psr(b, u, forced_triggers, false);
    crate::airmech::check(b, u);
}

/// The weapon attack phase's PSRs: as `resolve_attack_phase_psr`, but a 'Mech with a DFA declared does not fall here (p.79; B5).
pub fn resolve_weapon_phase_psr(b: &mut Battle, u: UnitId, forced_triggers: &[(String, i64)]) {
    attack_phase_psr(b, u, forced_triggers, true);
    crate::airmech::check(b, u);
}

fn attack_phase_psr(b: &mut Battle, u: UnitId, forced_triggers: &[(String, i64)], weapon_phase: bool) {
    if b.is_destroyed(u) || b.units[u].prone || !b.units[u].can_fall() {
        return;
    }
    let snap = b.units[u].pre_attack_phase_snapshot.clone();
    if snap.is_empty() {
        return;
    }
    let mut modifier = 0;
    let mut trig: crate::tn_parts::Parts = Vec::new();
    let mut rolls = 0;
    let mut automatic_fall = false;

    let airborne = crate::airmech::aloft(&b.units[u]).is_some();
    let mut current_total = Num::I(0);
    for v in b.units[u].locations.values() {
        current_total = current_total + full_points(v.armor) + full_points(v.rear_armor.unwrap_or(Num::I(0))) + v.structure;
    }
    let damage_this_phase = Num::from_json(&snap["total_armor_structure"]) - current_total - snap.get("lost_without_damage").map_or(Num::I(0), Num::from_json);
    if damage_this_phase >= Num::I(20) {
        // an AirMech in the air: 1 for every full 20 points (IO p.110)
        let plus = if airborne { (0..).take_while(|n| damage_this_phase >= Num::I(20 * (n + 1))).count() as i64 } else { DAMAGE_20_PLUS_MODIFIER };
        modifier += plus;
        trig.push(("20 or more armor and structure lost this phase".to_string(), plus));
        rolls += 1;
        b.log(format!("PSR trigger: {} armor+structure lost this phase (>=20) -> {:+}.", damage_this_phase.py_str(), plus));
    }
    let snap_destroyed = snap_strs(&snap["destroyed_legs"]);
    let legs = if airborne { Vec::new() } else { b.units[u].leg_locations.clone() }; // (its legs do not keep it up in the air)
    let mut newly_destroyed: Vec<String> = Vec::new();
    for loc in &legs {
        if snap_destroyed.contains(loc) {
            continue;
        }
        if b.units[u].locations[loc.as_str()].destroyed {
            newly_destroyed.push(loc.clone());
            automatic_fall = true;
            b.log(format!("PSR trigger: {} destroyed this phase -> automatic fall.", loc));
        }
    }
    for loc in &legs {
        if snap_destroyed.contains(loc) || newly_destroyed.contains(loc) {
            continue;
        }
        // hip, upper and lower leg only: a foot actuator forces no PSR (B2), and the snapshot counts the same way
        let mut new_actuators = psr_leg_actuators(&b.units[u]).get(loc).copied().unwrap_or(0) - snap_actuators(&snap["destroyed_leg_actuators"], loc);
        let snap_hips = snap.get("hip_legs").map_or_else(BTreeSet::new, snap_strs);
        if is_quad(&b.units[u]) && new_actuators > 0 && b.units[u].destroyed_hip_locations.contains(loc) && !snap_hips.contains(loc) && live_hip_legs(&b.units[u]).len() == 1 {
            new_actuators -= 1;
        }
        if new_actuators > 0 {
            modifier += new_actuators * LEG_ACTUATOR_DESTROYED_MODIFIER;
            trig.push((format!("leg actuator destroyed at {} this phase", loc), new_actuators * LEG_ACTUATOR_DESTROYED_MODIFIER));
            rolls += 1;
            b.log(format!("PSR trigger: {} leg actuator(s) destroyed at {} this phase -> {:+}, one roll.", new_actuators, loc, new_actuators * LEG_ACTUATOR_DESTROYED_MODIFIER));
        }
    }
    let new_gyro_hits = b.units[u].gyro_hits - snap["gyro_hits"].as_i64().unwrap();
    if new_gyro_hits > 0 {
        if gyro_destroyed(&b.units[u]) {
            automatic_fall = true;
            b.log("PSR trigger: Gyro destroyed this phase -> automatic fall.");
        } else if has_hd_gyro(&b.units[u]) {
            modifier += new_gyro_hits * HD_GYRO_HIT_MODIFIER;
            trig.push(("heavy-duty gyro hit this phase".to_string(), new_gyro_hits * HD_GYRO_HIT_MODIFIER));
            b.log(format!("Heavy-duty gyro hit this phase: no PSR forced, {:+} to any PSR (p.204).", new_gyro_hits * HD_GYRO_HIT_MODIFIER));
        } else {
            modifier += GYRO_HIT_MODIFIER;
            trig.push(("gyro hit this phase".to_string(), GYRO_HIT_MODIFIER));
            rolls += 1;
            b.log(format!("PSR trigger: Gyro hit this phase -> {:+}.", GYRO_HIT_MODIFIER));
        }
    }
    for (reason, m) in forced_triggers {
        trig.push((reason.to_string(), *m));
        modifier += m;
        rolls += 1;
        b.log(format!("PSR trigger: {} -> {:+}.", reason, m));
    }
    if rolls == 0 && !automatic_fall {
        return;
    }
    let earlier = phase_start_items(&b.units[u]);
    modifier += earlier.iter().map(|(_, v)| v).sum::<i64>() + special_case_modifier(&b.units[u]);
    if automatic_fall {
        b.log("Automatic fall this phase.");
        resolve_fall(b, u, "automatic fall", 0, None);
        return;
    }
    if let Some(why) = psr_auto_fail(&b.units[u]) {
        let mut cap = why.to_string();
        cap = cap[..1].to_uppercase() + &cap[1..].to_lowercase();
        b.log(format!("{} - Attack Phase PSR auto-fails.", cap));
        if !(weapon_phase && dfa_holds_fall(b, u)) {
            resolve_fall(b, u, &format!("auto-fail ({})", why), 0, None);
        }
        return;
    }
    let mut items = trig;
    items.extend(earlier);
    items.extend(special_items(&b.units[u]));
    b.psr_items = items;
    if !roll_psrs(b, rolls, modifier, "Attack Phase PSR") && !(weapon_phase && dfa_holds_fall(b, u)) {
        resolve_fall(b, u, "failed Attack Phase PSR", 0, None);
    }
}

/// A 'Mech that has declared a DFA and fails a PSR in the weapon attack phase does not fall then: its DFA is resolved in the
/// physical attack phase as a miss, and it falls as for a failed DFA, in the target's hex (Core p.79-80). Returns true when that
/// applies (the fall is held for the DFA). (Code review 2026-12-11, B5: it used to fall at once, in its own hex.)
fn dfa_holds_fall(b: &mut Battle, u: UnitId) -> bool {
    if b.units[u].dfa.is_none() {
        return false;
    }
    b.units[u].dfa_psr_failed = true;
    let n = b.units[u].side_name.clone().unwrap_or_default();
    b.log(format!("  {} has a DFA declared: it does not fall now - the DFA will miss and it falls as for a failed DFA (p.79).", n));
    true
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
    }
}

/// Consciousness checks after the Movement / Attack Phase PSR step.
pub fn resolve_consciousness_checks(b: &mut Battle, u: UnitId, phase_label: &str) {
    if b.is_destroyed(u) {
        return;
    }
    let roles: Vec<String> = b.units[u].crew.keys().cloned().collect();
    for role in roles {
        if !b.units[u].crew[&role].check_pending {
            continue;
        }
        b.units[u].crew.get_mut(&role).unwrap().check_pending = false;
        let hits = crate::convert::hits_of(&b.units[u], &role);
        if hits >= 6 {
            // Six hits: the MechWarrior is dead, not unconscious (Core p.117: "The sixth hit is lethal"; the Consciousness
            // table's 6 column reads "Dead"), so there is no roll. The unit can still stand only with a Cockpit Command
            // Console (`is_destroyed` keeps it), whose secondary warrior takes over in the End Phase (Core p.203).
            // Was a loud placeholder (`crew_six_hits`) until session 25 found the rule; the Python crashed here.
            b.units[u].crew.get_mut(&role).unwrap().unconscious = true;
            b.log(format!("{} consciousness check ({}, {} pilot hits): killed, no roll.", phase_label, role, hits));
            continue;
        }
        let needed = consciousness_target_number(hits).unwrap_or_else(|e| panic!("{}", e));
        let roll = b.roll_2d6();
        b.log(format!("{} consciousness check ({}, {} pilot hits): needs {}. Rolled {}.", phase_label, role, hits, needed, roll));
        b.ev("CONSCIOUSNESS").unit(u).tn(needed).roll(roll).ok(roll >= needed).n(hits).emit(b);
        if roll < needed {
            let st = b.units[u].crew.get_mut(&role).unwrap();
            st.unconscious = true;
            st.went_out_this_turn = true;
            b.log(format!("  {} knocked unconscious.", capitalize(&role)));
        } else {
            b.log(format!("  {} stays conscious.", capitalize(&role)));
        }
    }
}

/// End Phase wake-up rolls (1-turn decay).
pub fn resolve_end_phase_wakeup(b: &mut Battle, u: UnitId) {
    if b.is_destroyed(u) {
        return;
    }
    let roles: Vec<String> = b.units[u].crew.keys().cloned().collect();
    for role in &roles {
        let st = b.units[u].crew[role].clone();
        let hits = crate::convert::hits_of(&b.units[u], role);
        if st.unconscious && !st.went_out_this_turn && (hits < 6 || !crate::convert::two_crew(&b.units[u])) {
            let needed = consciousness_target_number(hits).unwrap_or_else(|e| panic!("{}", e));
            let roll = b.roll_2d6();
            b.log(format!("End Phase wake-up check ({}, {} pilot hits): needs {}. Rolled {}.", role, hits, needed, roll));
            b.ev("CONSCIOUSNESS").unit(u).tn(needed).roll(roll).ok(roll >= needed).n(hits).sub("wakeup").emit(b);
            if roll >= needed {
                b.units[u].crew.get_mut(role).unwrap().unconscious = false;
                b.log(format!("  {} wakes up.", capitalize(role)));
            } else {
                b.log(format!("  {} remains unconscious.", capitalize(role)));
            }
        }
    }
    for st in b.units[u].crew.values_mut() {
        st.went_out_this_turn = false;
    }
}
