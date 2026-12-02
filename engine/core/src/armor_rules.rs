// Translated from mechsim/armor_rules.py (session 22).
//! Armor-type x damage-type dispatch: how much of an attack's damage armor absorbs, and what continues to structure.
//! Damage and pools are `Num` (int or float): the Python's `/` makes floats, `//` keeps ints.

use crate::mech_state::{ArmorType, DamageType, StructureType};
use crate::pyfmt::{py_max, py_min, Num};

fn ceil_div(damage: Num, n: f64) -> i64 {
    (damage.f() / n).ceil() as i64
}

/// Damage that no armor type reacts to: the re-engineered laser's, and magma / hazardous liquid (not a weapon type).
pub fn ignores_armor_type(damage_type: DamageType) -> bool {
    matches!(damage_type, DamageType::Reengineered | DamageType::Hazard)
}

/// Armor that takes two points of damage per armor point from certain attacks (Core pp.201-202, "absorbs up to two points"):
/// reactive from AE and M, ballistic-reinforced from DB and M, laser-reflective from flamers, lasers, PPCs and plasma (Energy).
fn absorbs_two_per_point(armor_type: ArmorType, damage_type: DamageType) -> bool {
    match armor_type {
        ArmorType::Reactive => matches!(damage_type, DamageType::Missile | DamageType::AreaEffect),
        ArmorType::BallisticReinforced => matches!(damage_type, DamageType::Missile | DamageType::Ballistic),
        ArmorType::Reflective => damage_type == DamageType::Energy,
        _ => false,
    }
}

/// Armor-type effects that change the ATTACK's own damage value, applied BEFORE armor absorbs anything.
/// Only ferro-lamellor (p.202: -1 per 5 points or fraction, per hit) and impact-resistant armor (p.202) cut the damage itself;
/// reactive, ballistic-reinforced and laser-reflective armor work in `consume_armor` (two points per armor point).
pub fn reduce_attack_damage_for_armor(armor_type: ArmorType, damage_type: DamageType, damage: Num) -> Num {
    if armor_type == ArmorType::FerroLamellor {
        return py_max(damage - Num::I(ceil_div(damage, 5.0)), Num::I(0));
    }
    if armor_type == ArmorType::ImpactResistant && damage > Num::I(0) {
        // falls, collisions and building collapses: halved, rounding down; physical attacks: -1 per 3 points or fraction; least 1
        if damage_type == DamageType::Impact {
            return py_max(damage.floordiv(Num::I(2)), Num::I(1));
        }
        if damage_type == DamageType::Physical {
            return py_max(damage - Num::I(ceil_div(damage, 3.0)), Num::I(1));
        }
    }
    damage
}

/// (armor points destroyed, damage that continues to structure).
pub fn consume_armor(armor_type: ArmorType, damage_type: DamageType, damage: Num, armor_pool: Num) -> (Num, Num) {
    if armor_type == ArmorType::Hardened {
        // p.201: a point is destroyed only after two full points of damage (single points are recorded as half points)
        let destroyed = py_min(damage.div(Num::I(2)), armor_pool);
        let overflow = py_max(damage - armor_pool * Num::I(2), Num::I(0));
        return (destroyed, overflow);
    }
    if absorbs_two_per_point(armor_type, damage_type) {
        // "Single points of damage, whether from a 1-damage source or left over from a larger attack, still destroy one point"
        let destroyed = py_min(Num::I(ceil_div(damage, 2.0)), armor_pool);
        let overflow = py_max(damage - armor_pool * Num::I(2), Num::I(0));
        return (destroyed, overflow);
    }
    if armor_type == ArmorType::Reflective && matches!(damage_type, DamageType::Physical | DamageType::AreaEffect | DamageType::Impact) {
        // p.202: these sources are doubled (each point of damage destroys two armor points; one armor point left, one destroyed)
        let capacity_in_damage_points = Num::I(ceil_div(armor_pool, 2.0));
        let damage_absorbed_points = py_min(damage, capacity_in_damage_points);
        let destroyed = py_min(damage_absorbed_points * Num::I(2), armor_pool);
        let overflow = py_max(damage - damage_absorbed_points, Num::I(0));
        return (destroyed, overflow);
    }
    let consumed = py_min(damage, armor_pool);
    (consumed, py_max(damage - armor_pool, Num::I(0)))
}

/// (structure points destroyed, damage overflowing beyond this pool).
pub fn consume_structure(structure_type: StructureType, damage: Num, structure_pool: Num) -> (Num, Num) {
    if structure_type == StructureType::Reinforced {
        let destroyed = py_min(damage.div(Num::I(2)), structure_pool);
        let overflow = py_max(damage - structure_pool * Num::I(2), Num::I(0));
        return (destroyed, overflow);
    }
    if structure_type == StructureType::Composite {
        let capacity_in_damage_points = Num::I(ceil_div(structure_pool, 2.0));
        let damage_absorbed_points = py_min(damage, capacity_in_damage_points);
        let destroyed = py_min(damage_absorbed_points * Num::I(2), structure_pool);
        let overflow = py_max(damage - damage_absorbed_points, Num::I(0));
        return (destroyed, overflow);
    }
    let consumed = py_min(damage, structure_pool);
    (consumed, py_max(damage - structure_pool, Num::I(0)))
}

/// -2 if armor is Hardened AND present (p.201; ablation armor ignores the through-armor critical instead, see `ignores_tac`); -1 blanket if structure is Reinforced.
pub fn crit_roll_modifier(structure_type: StructureType, armor_type: Option<ArmorType>, armor_present: bool) -> i64 {
    let mut modifier = 0;
    if armor_present && matches!(armor_type, Some(ArmorType::Hardened)) {
        modifier -= 2;
    }
    if structure_type == StructureType::Reinforced {
        modifier -= 1;
    }
    modifier
}

/// Pre-armor-CONSUMPTION effective damage: the damage-reducing armor effects, only while armor is left.
pub fn effective_damage(armor_type: ArmorType, damage_type: DamageType, damage: Num, armor_pool: Num) -> Num {
    if armor_pool > Num::I(0) {
        reduce_attack_damage_for_armor(armor_type, damage_type, damage)
    } else {
        damage
    }
}

/// Anti-penetrative ablation armor (p.201): through-armor critical checks are ignored while armor remains.
pub fn ignores_tac(armor_type: ArmorType, armor_present: bool) -> bool {
    armor_present && armor_type == ArmorType::AntiPenetrativeAblation
}
