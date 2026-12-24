//! Infantry against a 'Mech or a vehicle in its own hex (TW pp.220-223): leg attacks, swarms, and how a swarmed unit gets rid of them.
//!
//! Both are declared in the Weapon Attack Phase in place of fire, and rolled after everybody has declared, once the target's pods have gone off (the
//! owner, 2026-12-22: plan Section 6k). A leg attack does its damage at once. A swarm only gains a hold: from the next turn on it does damage in every
//! Weapon Attack Phase without a roll, rides along, and is no target, until it is thrown off, knocked down or its host is gone.

use crate::battle::{Battle, UnitId};
use crate::damage_resolution::{apply_damage, check_critical, head_hit_pilot};
use crate::hex_share::Class;
use crate::infantry::{self, Fire};
use crate::infantry_fire::{self, Count};
use crate::mech_state::{is_immobile, DamageType, Mech};
use crate::pyfmt::Num;
use crate::tn_parts::{put, Parts};

const LEG_DAMAGE: i64 = 4;
const SWARM_GROUP: i64 = 2;
/// To the Piloting roll that throws a swarm off with an arm or by a jump (TW pp.221-222); a vehicle that flies has the easier one.
const THROW_OFF: i64 = 4;
const THROW_OFF_FLYING: i64 = 2;

/// The two attacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assault {
    Legs,
    Swarm,
}

impl Assault {
    pub fn word(self) -> &'static str {
        match self {
            Assault::Legs => "LEG ATTACK",
            Assault::Swarm => "SWARM",
        }
    }
}

/// One attack a unit may make now: on whom, which, and its target number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Offer {
    pub target: UnitId,
    pub what: Assault,
    pub tn: i64,
}

impl Offer {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({"target": self.target, "swarm": self.what == Assault::Swarm, "tn": self.tn})
    }
    pub fn from_json(v: &serde_json::Value) -> Offer {
        Offer { target: v["target"].as_u64().unwrap() as UnitId, what: if v["swarm"] == true { Assault::Swarm } else { Assault::Legs }, tn: v["tn"].as_i64().unwrap() }
    }
}

// ---- who holds on to whom -------------------------------------------------------------------------------------------
/// The unit this infantry clings to.
pub fn host_of(m: &Mech) -> Option<UnitId> {
    m.infantry().and_then(|d| d.swarming).map(|s| s.0)
}

pub fn swarming(b: &Battle, u: UnitId) -> bool {
    host_of(&b.units[u]).is_some()
}

/// The infantry that clings to `host`.
pub fn swarmer_of(b: &Battle, host: UnitId) -> Option<UnitId> {
    b.units.iter().position(|m| host_of(m) == Some(host) && !m.destroyed)
}

/// Was it thrown off or knocked down this turn: it neither moves nor attacks for the rest of it (TW p.222)?
pub fn thrown_now(m: &Mech) -> bool {
    m.infantry().is_some_and(|d| d.thrown == Some(m.turn_number)) || m.proto().is_some_and(|d| d.thrown == Some(m.turn_number))
}

// ---- may it, and at what number ---------------------------------------------------------------------------------------
/// The Leg Attacks and Swarm Attacks Tables (TW p.221): None, too few troopers.
fn table(m: &Mech, what: Assault) -> Option<i64> {
    let n = infantry::alive(m);
    let suits = m.infantry()?.suits;
    match (what, suits) {
        (Assault::Legs, true) => [None, Some(7), Some(5), Some(2)].get(n as usize).copied().unwrap_or(Some(0)),
        (Assault::Swarm, true) => (n > 0).then_some(if n >= 4 { 2 } else { 5 }),
        (Assault::Legs, false) => match n { 22.. => Some(0), 16.. => Some(2), 10.. => Some(5), 5.. => Some(7), _ => None },
        (Assault::Swarm, false) => match n { 22.. => Some(2), 16.. => Some(5), _ => None },
    }
}

/// Can this unit make such attacks at all (TW pp.213, 220): no mechanized platoon, no suit with missile launchers still on the body?
pub fn able(m: &Mech) -> bool {
    m.infantry().is_some_and(|d| d.anti_mech && d.mechanized.is_none() && d.swarming.is_none() && d.aboard.is_none() && infantry::may_jump(d)) && !m.destroyed && !infantry::serves_pieces(m) // (field guns: TO:AUE p.123)
}

/// The number for this attack, in its parts, if `u` stood in `target`'s hex; None: it may not be made.
pub fn number(b: &Battle, u: UnitId, target: UnitId, what: Assault) -> Option<Parts> {
    let (m, t) = (&b.units[u], &b.units[target]);
    if m.infantry().is_some_and(|d| d.craft.is_some_and(|c| c.at.is_some())) {
        return None; // from the air or the water: not built (INTEGRATION__BACKLOG.md C6b)
    }
    if what == Assault::Swarm && m.infantry().is_some_and(|d| d.beast.is_some_and(|x| x.size > 0)) {
        return None; // (TO:AUE p.106)
    }
    if !able(m) || t.destroyed || t.team == m.team || t.airborne().is_some() || t.hex.is_none() {
        return None;
    }
    if t.proto().is_some() {
        return None; // (TW p.187)
    }
    if m.weapons_fired_this_turn.as_ref().is_some_and(|f| f.iter().any(|w| crate::tag::is_tag_name(&m.items[*w].name.to_uppercase()))) {
        return None; // not in the turn it used its TAG (TW p.220)
    }
    match (t.class(), what) {
        (Class::Infantry, _) | (Class::Vehicle, Assault::Legs) => return None,
        _ => {}
    }
    if what == Assault::Swarm && swarmer_of(b, target).is_some() || b.assaults.iter().any(|a| a.1 == target && a.2 == what) {
        return None; // one swarm on a unit, one attack of each kind a turn
    }
    let hex = t.hex.clone().unwrap();
    // at the elevation of its legs: a 'Mech in water, or a ship, stands where these cannot
    if !infantry::may_stand(m.infantry().unwrap(), &b.board.hexes[&hex]) {
        return None;
    }
    // a mechanical booster cannot be steered in the air: no anti-'Mech attack in the turn the suits jumped with it (TO:AUE p.99)
    if m.move_mode == "Jump" && m.infantry().is_some_and(|d| d.mech_jump) {
        return None;
    }
    let mut p: Parts = vec![("anti-'Mech skill".to_string(), infantry::anti_mech_skill(m))];
    put(&mut p, "troopers in the attack", table(m, what)?);
    // enhanced prosthetic limbs (IO p.84)
    put(&mut p, "grappler lines", if m.infantry().is_some_and(|d| d.has("grapple")) { -2 } else { 0 });
    put(&mut p, "climbing claws", if m.infantry().is_some_and(|d| d.has("claws")) { -1 } else { 0 });
    let still = if is_immobile(t) { -4 } else { 0 };
    put(&mut p, "target's movement", crate::attack_resolution::target_tmm(t) - still);
    put(&mut p, "target is immobile", still);
    put(&mut p, "terrain in the hex", crate::los::target_hex_modifier(crate::hex_geometry::parse_hex_label(&hex).unwrap(), &b.board).unwrap_or(0));
    put(&mut p, "target is prone", if t.prone { -2 } else { 0 });
    put(&mut p, "IndustrialMech", if t.is_industrial.unwrap_or(false) && t.class() == Class::Mech { -1 } else { 0 });
    if what == Assault::Swarm {
        put(&mut p, "target is a vehicle", if t.class() == Class::Vehicle || crate::convert::rolls(t) { -2 } else { 0 });
        if t.ridden.is_some() {
            put(&mut p, "battle armor rides on it", crate::carriers::guard_modifier(b, u, target));
        }
        put(&mut p, "magnetic claws", if m.infantry().unwrap().magnets { -1 } else { 0 });
    }
    Some(p)
}

fn total(p: &Parts) -> i64 {
    p.iter().map(|x| x.1).sum()
}

/// Every such attack open to `u` where it stands.
pub fn offers(b: &Battle, u: UnitId) -> Vec<Offer> {
    let mut v = Vec::new();
    if !able(&b.units[u]) || thrown_now(&b.units[u]) || b.units[u].hex.is_none() {
        return v;
    }
    for target in 0..b.units.len() {
        if b.units[target].hex != b.units[u].hex || b.units[u].indoors && !crate::hybrid_buildings::level_with(b, u, target) {
            continue;
        }
        for what in [Assault::Swarm, Assault::Legs] {
            if let Some(p) = number(b, u, target, what) {
                v.push(Offer { target, what, tn: total(&p) });
            }
        }
    }
    v
}

/// What a swarm does each turn (TW p.223): battle armor every weapon on its arms but missiles and anti-personnel weapons, a platoon its whole volley.
pub fn swarm_damage(m: &Mech) -> i64 {
    let Some(d) = m.infantry() else { return 0 };
    let mut sum = 0.0;
    for g in d.guns.iter().filter(|g| g.on_arm && !(d.suits && g.weak)) {
        let n = infantry::firing(m, g) as f64;
        sum += match g.fire {
            _ if g.special == infantry::Special::Taser => 0.0, // a shot of its own, not a swarm's
            Fire::Suit { each, rack: 0 } => each as f64 * n,
            Fire::Suit { each, rack } if g.special == infantry::Special::Lbx => (each * rack) as f64 * n, // (TO:AUE p.98)
            Fire::Volley { per, .. } if !d.suits => per * n,
            _ => 0.0,
        };
    }
    sum.round() as i64 + d.vibro_claws.min(2) + booster_damage(m)
}

/// What a Myomer Booster adds to a leg or swarm attack that lands: 2 a trooper still fighting (TO:AUE p.99).
fn booster_damage(m: &Mech) -> i64 {
    if m.infantry().is_some_and(|d| d.boosted) { 2 * infantry::alive(m) } else { 0 }
}

// ---- what the bots make of it -----------------------------------------------------------------------------------------
/// What a roll on the critical hits table is worth, in points of damage: a hit on 8 or more, and what it takes with it.
const CRITICAL_WORTH: f64 = 6.0;
/// The turns a swarm that has caught hold is taken to last.
const SWARM_TURNS: f64 = 2.0;

fn chance(tn: i64) -> f64 {
    if tn > 12 { 0.0 } else { crate::combat::hit_probability(tn) }
}

pub fn worth(b: &Battle, u: UnitId, what: Assault, tn: i64) -> f64 {
    let m = &b.units[u];
    let d = m.infantry().expect("infantry");
    let good = match what {
        Assault::Legs => (LEG_DAMAGE + d.vibro_claws.min(2) + booster_damage(m)) as f64 + CRITICAL_WORTH,
        Assault::Swarm => SWARM_TURNS * (swarm_damage(m) as f64 + if d.suits { CRITICAL_WORTH } else { 0.0 }),
    };
    chance(tn) * good
}

/// What its weapons would do to `target` from the same hex, or from next to it.
fn fire_worth(b: &Battle, u: UnitId, target: UnitId) -> f64 {
    let m = &b.units[u];
    let tn = m.gunnery + crate::attack_resolution::target_tmm(&b.units[target]);
    let d = m.infantry().expect("infantry");
    let of = |once: bool| -> f64 { d.guns.iter().filter(|g| g.special.alone() == once && infantry::firing(m, g) > 0 && g.shots != Some(0)).map(|g| infantry_fire::expected_damage(b, u, g.item).unwrap_or(0.0) * chance(tn + g.tn)).sum() };
    of(false).max(of(true))
}

/// A STUB for every bot: the attack worth the most, if that is more than its weapons would do.
pub fn stub_assault(b: &mut Battle, u: UnitId, offers: &[Offer]) -> Option<usize> {
    let best = offers.iter().enumerate().map(|(i, o)| (i, worth(b, u, o.what, o.tn) - fire_worth(b, u, o.target))).filter(|x| x.1 > 0.0).max_by(|x, y| x.1.partial_cmp(&y.1).unwrap().then(y.0.cmp(&x.0)))?;
    Some(best.0)
}

/// A STUB for every bot: sweep with each arm whose chance is even or better, or with the best one when the swarm hurts more than a miss would.
pub fn stub_brush(b: &mut Battle, u: UnitId, arms: &[Sweep]) -> Vec<String> {
    let Some(s) = swarmer_of(b, u) else { return Vec::new() };
    let hurt = swarm_damage(&b.units[s]) as f64 + CRITICAL_WORTH;
    arms.iter().filter(|a| chance(a.tn) * hurt > (1.0 - chance(a.tn)) * a.damage as f64).map(|a| a.arm.clone()).collect()
}

/// For every bot: infantry walks into the hex of an enemy it can reach when the attack there promises more than its weapons do. Only an enemy that has
/// moved already, or cannot move: another would be gone by then.
pub fn approach(b: &mut Battle, u: UnitId, standup_mp: Option<i64>, entry_edge: Option<&[String]>) -> Option<(crate::ranged_combat::Pick, String)> {
    if !able(&b.units[u]) || b.units[u].hex.is_none() || entry_edge.is_some() {
        return None;
    }
    let full: Vec<String> = crate::forces::occupied_labels(b, u);
    let mut goals: Vec<(f64, UnitId, Offer)> = Vec::new();
    for t in 0..b.units.len() {
        if !b.units[t].moved_this_turn && !is_immobile(&b.units[t]) || b.units[t].hex.as_ref().is_none_or(|h| full.contains(h)) {
            continue;
        }
        for what in [Assault::Swarm, Assault::Legs] {
            if let Some(p) = number(b, u, t, what) {
                let tn = total(&p);
                let gain = worth(b, u, what, tn) - fire_worth(b, u, t);
                if gain > 0.0 {
                    goals.push((gain, t, Offer { target: t, what, tn }));
                }
            }
        }
    }
    if goals.is_empty() {
        return None;
    }
    goals.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap().then(x.1.cmp(&y.1)));
    let exclude = full.iter().filter_map(|l| crate::hex_geometry::parse_hex_label(l).ok()).collect();
    let (states, _) = crate::move_options::reduced_options(b, u, &exclude, standup_mp, entry_edge);
    for (gain, t, o) in goals {
        let xy = crate::hex_geometry::parse_hex_label(b.units[t].hex.as_deref().unwrap()).unwrap();
        let here: Vec<_> = states.iter().filter(|s| (s.0, s.1) == xy).copied().collect();
        // the fewest MP that get it there
        let prepared = crate::move_options::prepare_options(b, u, &here);
        let Some(best) = prepared.iter().min_by_key(|o| (o.pick().mp_spent, o.pick().fc)) else { continue };
        return Some((best.pick(), format!("closes with {} for a {} at {} (worth {:.1} more than its weapons)", b.units[t].name_of(), o.what.word().to_lowercase(), o.tn, gain)));
    }
    None
}

// ---- the Weapon Attack Phase --------------------------------------------------------------------------------------------
/// `u`'s turn to declare. True when that settles it: it clings to its host, was thrown off, or attacks at close quarters.
pub fn declare(b: &mut Battle, u: UnitId, choose: &mut dyn FnMut(&mut Battle, UnitId, &[Offer]) -> Option<usize>) -> bool {
    if b.units[u].infantry().is_none() || b.is_destroyed(u) {
        return false;
    }
    if swarming(b, u) {
        return true; // its damage comes by itself (`resolve`)
    }
    if thrown_now(&b.units[u]) {
        b.log(format!("  [Ranged] {}: thrown off or just off its carrier - no attack this turn (TW pp.222, 224).", b.units[u].name_of()));
        return true;
    }
    let open = offers(b, u);
    if open.is_empty() {
        return false;
    }
    let Some(o) = choose(b, u, &open).and_then(|i| open.get(i).copied()) else { return false };
    b.log(format!("  [Ranged] {} -> {}: declares a {} (TW p.220).", b.units[u].name_of(), b.units[o.target].name_of(), o.what.word()));
    b.assaults.push((u, o.target, o.what));
    true
}

/// Every close attack of the phase, in the order declared: before any weapon's damage lands, since all of it happens at once.
pub fn resolve(b: &mut Battle) {
    if crate::hex_share::mechs_only(b) {
        return;
    }
    let declared = std::mem::take(&mut b.assaults);
    crate::pods::fire_b_pods(b, &declared);
    // swarms that hold since an earlier turn
    for u in 0..b.units.len() {
        let Some((host, since)) = b.units[u].infantry().and_then(|d| d.swarming) else { continue };
        if since < b.units[u].turn_number && !b.is_destroyed(u) && !b.is_destroyed(host) {
            gnaw(b, u, host);
        }
    }
    for (u, target, what) in declared {
        if b.is_destroyed(u) {
            continue; // its pods were quicker
        }
        crate::pods::fire_a_pods(b, u, target);
        if b.is_destroyed(u) || b.is_destroyed(target) {
            continue;
        }
        let line = format!("  [Ranged] {} -> {}: {}", b.units[u].name_of(), b.units[target].name_of(), what.word());
        let Some(parts) = number(b, u, target, what) else {
            b.log(format!("{} - no longer possible.", line));
            continue;
        };
        let tn = total(&parts);
        let roll = b.roll_2d6();
        let hit = roll >= tn;
        b.log(format!("{} needs {} ({}). Rolled {}: {}", line, tn, crate::tn_parts::text(&parts), roll, if hit { "HIT" } else { "MISS" }));
        if !hit {
            continue;
        }
        b.event_actor(Some((u, what.word().to_lowercase())));
        match what {
            Assault::Legs => legs(b, u, target),
            Assault::Swarm => {
                let turn = b.units[u].turn_number;
                b.units[u].infantry_mut().unwrap().swarming = Some((target, turn));
                b.log(format!("    {} swarms {}: it has a hold, and does its damage from next turn on (TW p.220).", b.units[u].name_of(), b.units[target].name_of()));
            }
        }
        b.event_actor(None);
    }
}

fn legs(b: &mut Battle, u: UnitId, target: UnitId) {
    let loc = crate::physical::location(b, "kick", "front", target);
    let damage = LEG_DAMAGE + b.units[u].infantry().unwrap().vibro_claws.min(2) + booster_damage(&b.units[u]);
    b.log(format!("    The leg attack hits {}'s {} for {}, and rolls for a critical hit (TW p.220).", b.units[target].name_of(), loc, damage));
    apply_damage(b, target, &loc, Num::I(damage), "armor", DamageType::Physical);
    extra_critical(b, target, &loc);
}

/// The roll on the critical hits table that comes with the attack, whatever its damage did.
fn extra_critical(b: &mut Battle, target: UnitId, loc: &str) {
    if !b.is_destroyed(target) && !b.units[target].locations[loc].destroyed {
        b.log(format!("      The attack's own critical hits roll in the {}:", loc));
        check_critical(b, target, loc, false, 0);
    }
}

/// The Swarm Attacks Hit Location Table (TW p.222): (location, from the rear).
pub fn swarm_location(roll: i64, four_legs: bool) -> (&'static str, bool) {
    match (roll, four_legs) {
        (2 | 12, _) => ("Head", false),
        (3, false) | (11, false) | (4 | 10, true) => ("Center Torso", true),
        (4, false) | (5, true) => ("Right Torso", true),
        (5, false) | (3 | 6, true) => ("Right Torso", false),
        (6, false) => ("Right Arm", false),
        (7, _) => ("Center Torso", false),
        (8, false) => ("Left Arm", false),
        (9, false) | (8 | 11, true) => ("Left Torso", false),
        (10, false) | (9, true) => ("Left Torso", true),
        other => panic!("no such roll on the swarm table: {:?}", other),
    }
}

/// A swarm's damage in a later turn (TW p.223).
fn gnaw(b: &mut Battle, u: UnitId, host: UnitId) {
    let damage = swarm_damage(&b.units[u]);
    let suits = b.units[u].infantry().unwrap().suits;
    let kind = b.units[u].infantry().unwrap().guns.iter().find(|g| g.on_arm).map(|g| g.item);
    let kind = kind.map_or(DamageType::Physical, |w| crate::attack_resolution::damage_type_for(b, u, w));
    b.log(format!("  [Ranged] {} -> {}: the SWARM does {} damage, no roll to hit (TW p.223).", b.units[u].name_of(), b.units[host].name_of(), damage));
    b.event_actor(Some((u, "swarm".to_string())));
    let groups: Vec<i64> = if suits { vec![damage] } else { (0..damage / SWARM_GROUP).map(|_| SWARM_GROUP).chain((damage % SWARM_GROUP > 0).then_some(damage % SWARM_GROUP)).collect() };
    for n in groups {
        if b.is_destroyed(host) {
            break;
        }
        let loc = if b.units[host].vehicle().is_some() {
            let side = if b.units[host].vehicle().unwrap().six_sided() {
                ["front left", "front right", "rear left", "rear right"][b.pick_number(4) as usize - 1]
            } else if b.pick_number(2) == 1 {
                "left"
            } else {
                "right"
            };
            let roll = b.roll_2d6();
            let (loc, extra) = crate::vehicle_crits::locate(b, host, roll, side, "");
            if n > 0 {
                crate::vehicle_crits::strike_at(b, host, &loc, extra, n, kind, side, Default::default());
            }
            loc
        } else {
            let roll = b.roll_2d6();
            let (loc, rear) = swarm_location(roll, matches!(b.units[host].mech_type.as_str(), "quad" | "quadvee"));
            b.log(format!("      Swarm location roll {}: {}{} for {}.", roll, loc, if rear { " (rear)" } else { "" }, n));
            if n > 0 {
                head_hit_pilot(b, host, loc, n, "head hit by a swarm");
                apply_damage(b, host, loc, Num::I(n), if rear { "rear_armor" } else { "armor" }, kind);
            }
            loc.to_string()
        };
        if suits {
            extra_critical(b, host, &loc);
        }
    }
    b.event_actor(None);
}

/// A hit on `loc` of a swarmed unit (TW pp.222-223): on a 'Mech's torso or anywhere on a vehicle, 5 or 6 on 1D6 strikes the infantry first. Returns what
/// is left for the location.
pub fn share_hit(b: &mut Battle, host: UnitId, loc: &str, rear: bool, damage: i64, kind: DamageType) -> i64 {
    let damage = if b.units[host].ridden.is_some() { crate::carriers::shield_hit(b, host, loc, rear, damage, kind) } else { damage };
    if damage <= 0 || b.units[host].vehicle().is_none() && !loc.contains("Torso") {
        return damage;
    }
    let Some(u) = swarmer_of(b, host) else { return damage };
    let die = b.pick_number(6);
    let nm = b.units[u].name_of();
    if die < 5 {
        b.log(format!("      {} clings to it: 1D6 {}, the hit misses the infantry (TW p.223).", nm, die));
        return damage;
    }
    b.log(format!("      {} clings to it: 1D6 {}, the hit strikes the infantry (TW p.223).", nm, die));
    if b.units[u].is_platoon() {
        infantry_fire::cull(b, u, damage as f64, Count::Points, kind, "as from infantry");
        return 0;
    }
    let up: Vec<usize> = (1..=b.units[u].infantry().unwrap().strength as usize).filter(|t| infantry::suit_alive(&b.units[u], *t)).collect();
    let t = up[if up.len() == 1 { 0 } else { b.pick_number(up.len() as i64) as usize - 1 }];
    let holds = b.units[u].locations[&infantry::suit_name(t)].armor.f() as i64 + 1;
    infantry::hurt_suit(b, u, t, damage, kind);
    if infantry::suit_alive(&b.units[u], t) { 0 } else { (damage - holds).max(0) }
}

// ---- getting rid of them ------------------------------------------------------------------------------------------------
/// An arm that may sweep at the swarm: its number and the punch it carries.
#[derive(Clone, Debug, PartialEq)]
pub struct Sweep {
    pub arm: String,
    pub tn: i64,
    pub damage: i64,
}

impl Sweep {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({"arm": self.arm, "tn": self.tn, "damage": self.damage})
    }
    pub fn from_json(v: &serde_json::Value) -> Sweep {
        Sweep { arm: v["arm"].as_str().unwrap().to_string(), tn: v["tn"].as_i64().unwrap(), damage: v["damage"].as_i64().unwrap() }
    }
}

/// The arms `u` may use against its swarm in the Physical Attack Phase (TW pp.221-222).
pub fn sweeps(b: &Battle, u: UnitId) -> Vec<Sweep> {
    let Some(s) = swarmer_of(b, u) else { return Vec::new() };
    let m = &b.units[u];
    if m.class() != Class::Mech || !m.can_punch_kick() || m.prone || is_immobile(m) || m.charging.is_some() || m.dfa.is_some() {
        return Vec::new();
    }
    let claws = i64::from(b.units[s].infantry().unwrap().magnets);
    let own = crate::piloting_rolls::preexisting_modifier(m) + crate::piloting_rolls::special_case_modifier(m);
    crate::physical::free_arms(m).into_iter().map(|(arm, modifier, damage)| Sweep { arm, tn: m.piloting + own + THROW_OFF + claws + modifier, damage }).collect()
}

/// The sweeps a 'Mech declared, one after another, both of them whatever the first does.
pub fn sweep(b: &mut Battle, u: UnitId, arms: &[Sweep]) {
    let nm = b.units[u].name_of();
    let Some(s) = swarmer_of(b, u) else { return };
    let sn = b.units[s].name_of();
    for a in arms {
        if b.is_destroyed(u) {
            return;
        }
        let roll = b.roll_2d6();
        let good = roll >= a.tn;
        b.log(format!("  [Physical] {} sweeps at {} with its {}: needs {}. Rolled {}: {} (TW p.221).", nm, sn, a.arm, a.tn, roll, if good { "OFF" } else { "MISS" }));
        if good {
            if host_of(&b.units[s]) == Some(u) {
                release(b, s, "thrown off");
            }
            if !b.is_destroyed(s) {
                b.event_actor(Some((u, "punch".to_string())));
                infantry_hit(b, s, a.damage);
                b.event_actor(None);
            }
        } else {
            let loc = crate::physical::location(b, "punch", "front", u);
            b.log(format!("    It strikes its own {} for {}.", loc, a.damage));
            head_hit_pilot(b, u, &loc, a.damage, "head hit by its own fist");
            apply_damage(b, u, &loc, Num::I(a.damage), "armor", DamageType::Physical);
        }
    }
}

/// One blow or fall, as infantry fire counts it: whole points off a platoon, all on one suit.
pub(crate) fn infantry_hit(b: &mut Battle, u: UnitId, damage: i64) {
    infantry_fire::new_attack(b, u);
    if b.units[u].is_platoon() {
        infantry_fire::cull(b, u, damage as f64, Count::Points, DamageType::Physical, &format!("{} damage, as from infantry", damage));
    } else {
        infantry_fire::struck(b, u, damage, DamageType::Physical, "", false);
    }
}

/// `n` points on every trooper.
fn each_trooper(b: &mut Battle, u: UnitId, n: i64) {
    if n <= 0 || b.is_destroyed(u) {
        return;
    }
    b.log(format!("    Every trooper of {} takes {} (TW p.222).", b.units[u].name_of(), n));
    if b.units[u].is_platoon() {
        let all = infantry::alive(&b.units[u]);
        infantry::lose(b, u, all * n, DamageType::Impact);
        return;
    }
    for t in 1..=b.units[u].infantry().unwrap().strength as usize {
        if infantry::suit_alive(&b.units[u], t) {
            infantry::hurt_suit(b, u, t, n, DamageType::Impact);
        }
    }
}

/// The infantry lets go or is made to: it is on the ground in its host's hex and does nothing more this turn. Ground it may not stand on kills it.
fn release(b: &mut Battle, u: UnitId, how: &str) {
    let turn = b.units[u].turn_number;
    let host = host_of(&b.units[u]);
    let d = b.units[u].infantry_mut().unwrap();
    d.swarming = None;
    d.thrown = Some(turn);
    if let Some(h) = host.and_then(|h| b.units[h].hex.clone()) {
        b.units[u].hex = Some(h);
    }
    let hex = b.units[u].hex.clone().unwrap();
    b.log(format!("    {} is {} and lies in {}: it does nothing more this turn (TW p.222).", b.units[u].name_of(), how, hex));
    if !infantry::may_stand(b.units[u].infantry().unwrap(), &b.board.hexes[&hex]) {
        b.log("    It cannot live there (TW p.222).");
        wipe(b, u);
        return;
    }
    crate::domino::fell_into_occupied(b, u, None);
}

pub(crate) fn wipe(b: &mut Battle, u: UnitId) {
    if b.units[u].is_platoon() {
        let all = infantry::alive(&b.units[u]);
        infantry::lose(b, u, all, DamageType::Hazard);
        return;
    }
    for t in 1..=b.units[u].infantry().unwrap().strength as usize {
        if infantry::suit_alive(&b.units[u], t) {
            infantry::hurt_suit(b, u, t, 1000, DamageType::Hazard);
        }
    }
}

/// Its host falls: the swarm goes down with it (TW p.222).
pub fn host_fell(b: &mut Battle, host: UnitId) {
    if b.units[host].ridden.is_some() {
        crate::carriers::carrier_fell(b, host);
    }
    let Some(u) = swarmer_of(b, host) else { return };
    release(b, u, "knocked off by the fall");
    if !b.is_destroyed(u) {
        let hurt = b.roll_2d6();
        b.log(format!("    2D6 = {} damage to it.", hurt));
        infantry_hit(b, u, hurt);
    }
}

/// The host is a LAM that has changed form (IO p.106): the swarm is forced off as if it fell two levels, a platoon hurt by the machinery as well. False:
/// nobody clung to it.
pub fn host_converts(b: &mut Battle, host: UnitId) -> bool {
    let Some(u) = swarmer_of(b, host) else { return false };
    release(b, u, "forced off by the change of form");
    if !b.is_destroyed(u) {
        crate::infantry_fire::drop_down(b, u, 2);
        if b.units[u].is_platoon() && !b.is_destroyed(u) {
            let hurt = b.pick_number(6);
            b.log(format!("    1D6 = {} damage to it from the moving parts (IO p.106).", hurt));
            infantry_hit(b, u, hurt);
        }
    }
    true
}

/// The host has jumped (TW p.222).
pub fn host_landed(b: &mut Battle, host: UnitId) {
    let Some(u) = swarmer_of(b, host) else { return };
    let m = &b.units[host];
    let claws = i64::from(b.units[u].infantry().unwrap().magnets);
    let tn = m.piloting + crate::piloting_rolls::preexisting_modifier(m) + crate::piloting_rolls::special_case_modifier(m) + THROW_OFF + claws;
    let far = m.mp_spent;
    if throw_off(b, host, u, tn, "lands from its jump") {
        each_trooper(b, u, far);
    }
}

fn throw_off(b: &mut Battle, host: UnitId, u: UnitId, tn: i64, what: &str) -> bool {
    let roll = b.roll_2d6();
    b.log(format!("  [Movement] {} {} with {} on it: needs {}. Rolled {}: {} (TW p.222).", b.units[host].name_of(), what, b.units[u].name_of(), tn, roll, if roll >= tn { "OFF" } else { "they hold on" }));
    if roll < tn {
        return false;
    }
    release(b, u, "shaken off");
    true
}

/// May this vehicle drive erratically to be rid of its swarm: one that can still go at flank speed (TW p.222)?
pub fn may_shake(b: &Battle, u: UnitId) -> bool {
    let m = &b.units[u];
    m.vehicle().is_some() && swarmer_of(b, u).is_some() && !is_immobile(m) && crate::mech_state::compute_running_mp(m) > crate::mech_state::compute_walk_mp(m)
}

/// The end of a vehicle's erratic move, if it moved: the roll, and what those thrown off take.
pub fn shaken(b: &mut Battle, host: UnitId) {
    let Some(v) = b.units[host].vehicle_mut() else { return };
    if !std::mem::take(&mut v.erratic) || b.is_destroyed(host) || b.units[host].mp_spent == 0 {
        return;
    }
    let Some(u) = swarmer_of(b, host) else { return };
    let m = &b.units[host];
    let up = m.airborne();
    let claws = i64::from(b.units[u].infantry().unwrap().magnets);
    let tn = m.piloting + crate::piloting_rolls::preexisting_modifier(m) + crate::piloting_rolls::special_case_modifier(m) + if up.is_some() { THROW_OFF_FLYING } else { THROW_OFF } + claws;
    if throw_off(b, host, u, tn, "ends its erratic maneuvers") {
        let soft = up.is_some() && b.units[u].base_jump_mp > 0;
        each_trooper(b, u, if soft { 0 } else { up.unwrap_or(1).max(1) });
    }
}

/// Keeps every swarm where its host is, and ends those whose host is gone.
pub fn ride(b: &mut Battle) {
    if crate::hex_share::mechs_only(b) {
        return;
    }
    crate::carriers::sync(b);
    for u in 0..b.units.len() {
        let Some(host) = host_of(&b.units[u]) else { continue };
        if b.is_destroyed(u) {
            b.units[u].infantry_mut().unwrap().swarming = None;
            continue;
        }
        if b.is_destroyed(host) || b.units[host].hex.is_none() {
            let up = b.units[host].airborne().unwrap_or(0);
            release(b, u, "left without its host");
            if b.units[u].base_jump_mp == 0 {
                each_trooper(b, u, up);
            }
            continue;
        }
        b.units[u].hex = b.units[host].hex.clone();
        let depth = crate::water::depth_at(&b.board, b.units[host].hex.as_deref());
        let swims = b.units[u].infantry().is_some_and(|d| d.craft.is_some_and(|c| c.water)); // (suits with UMUs hold their breath: TW p.222)
        if !swims && b.units[host].class() == Class::Mech && depth >= if b.units[host].prone { 1 } else { 2 } {
            b.log(format!("    {} goes under with {} (TW p.222).", b.units[u].name_of(), b.units[host].name_of()));
            wipe(b, u);
            b.units[u].infantry_mut().unwrap().swarming = None;
        }
    }
}
