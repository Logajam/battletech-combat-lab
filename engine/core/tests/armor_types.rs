// Armor types against Core pp.201-202 (the library's "Structural Components: Armor"): the two-points-per-armor-point types,
// impact-resistant, ferro-lamellor, ablation and the reactive armor critical-slot rule.
use btsim_core::armor_rules::*;
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::damage_resolution::resolve_critical;
use btsim_core::equipment::Slot;
use btsim_core::mech_state::{ArmorType as A, DamageType as D, StructureType};
use btsim_core::pyfmt::Num;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;

fn i(n: i64) -> Num { Num::I(n) }

/// (armor points destroyed, damage on to structure) for one hit of `dmg` on a pool of `pool`, after the pre-armor reduction.
fn hit(a: A, d: D, dmg: i64, pool: i64) -> (i64, i64) {
    let eff = effective_damage(a, d, i(dmg), i(pool));
    let (x, y) = consume_armor(a, d, eff, i(pool));
    (x.f() as i64, y.f() as i64)
}

#[test]
fn reactive_armor_takes_two_points_per_armor_point_from_missiles_and_area_effect() {
    assert_eq!(hit(A::Reactive, D::Missile, 6, 10), (3, 0));
    assert_eq!(hit(A::Reactive, D::AreaEffect, 5, 10), (3, 0), "an odd point still destroys one armor point");
    assert_eq!(hit(A::Reactive, D::Missile, 1, 10), (1, 0), "a single point destroys one");
    assert_eq!(hit(A::Reactive, D::Missile, 5, 1), (1, 3), "one armor point stops two, three go through");
    assert_eq!(hit(A::Reactive, D::Ballistic, 6, 10), (6, 0), "other weapons hit it like standard armor");
    assert_eq!(hit(A::Reactive, D::Energy, 6, 10), (6, 0));
}

#[test]
fn ballistic_reinforced_takes_two_points_per_armor_point_from_ballistic_and_missiles() {
    assert_eq!(hit(A::BallisticReinforced, D::Ballistic, 10, 10), (5, 0));
    assert_eq!(hit(A::BallisticReinforced, D::Missile, 7, 10), (4, 0));
    assert_eq!(hit(A::BallisticReinforced, D::AreaEffect, 6, 10), (6, 0), "AE is not DB or M");
    assert_eq!(hit(A::BallisticReinforced, D::Energy, 4, 10), (4, 0));
}

#[test]
fn laser_reflective_halves_energy_and_doubles_the_rest() {
    assert_eq!(hit(A::Reflective, D::Energy, 3, 10), (2, 0), "3 energy points: one armor point stops two, the odd one destroys another");
    assert_eq!(hit(A::Reflective, D::Energy, 10, 10), (5, 0));
    assert_eq!(hit(A::Reflective, D::Physical, 3, 10), (6, 0), "physical attacks are doubled");
    assert_eq!(hit(A::Reflective, D::AreaEffect, 3, 10), (6, 0));
    assert_eq!(hit(A::Reflective, D::Impact, 3, 10), (6, 0), "falls and collisions are doubled");
    assert_eq!(hit(A::Reflective, D::Physical, 3, 5), (5, 0), "the last armor point takes a point alone");
    assert_eq!(hit(A::Reflective, D::Ballistic, 3, 10), (3, 0));
}

#[test]
fn impact_resistant_armor_cuts_falls_collisions_and_physical_attacks() {
    assert_eq!(hit(A::ImpactResistant, D::Impact, 5, 20), (2, 0), "a 5-point cluster becomes 2");
    assert_eq!(hit(A::ImpactResistant, D::Impact, 1, 20), (1, 0), "least 1");
    assert_eq!(hit(A::ImpactResistant, D::Physical, 7, 20), (4, 0), "-1 per 3 points or fraction: 7 - 3");
    assert_eq!(hit(A::ImpactResistant, D::Physical, 1, 20), (1, 0));
    assert_eq!(hit(A::ImpactResistant, D::Ballistic, 7, 20), (7, 0));
}

#[test]
fn ferro_lamellor_takes_one_off_per_five_points_or_fraction() {
    assert_eq!(hit(A::FerroLamellor, D::Ballistic, 10, 20), (8, 0));
    assert_eq!(hit(A::FerroLamellor, D::Ballistic, 11, 20), (8, 0));
    assert_eq!(hit(A::FerroLamellor, D::Missile, 1, 20), (0, 0), "a 1-point hit is cut to nothing");
    assert_eq!(hit(A::FerroLamellor, D::Ballistic, 10, 0), (0, 10), "no armor left, no effect");
}

#[test]
fn hardened_armor_needs_two_points_per_armor_point() {
    assert_eq!(hit(A::Hardened, D::Ballistic, 10, 10), (5, 0));
    assert_eq!(hit(A::Hardened, D::Ballistic, 25, 10), (10, 5), "overflow after the pool's double capacity");
}

#[test]
fn only_hardened_armor_lowers_the_critical_roll_and_ablation_ignores_the_tac() {
    assert_eq!(crit_roll_modifier(StructureType::Standard, Some(A::Hardened), true), -2);
    assert_eq!(crit_roll_modifier(StructureType::Standard, Some(A::Hardened), false), 0);
    assert_eq!(crit_roll_modifier(StructureType::Standard, Some(A::AntiPenetrativeAblation), true), 0);
    assert!(ignores_tac(A::AntiPenetrativeAblation, true));
    assert!(!ignores_tac(A::AntiPenetrativeAblation, false));
    assert!(!ignores_tac(A::Hardened, true));
}

fn battle(tape: Vec<(char, i64, i64)>) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("armor_types_{}_{}", std::process::id(), tape.len()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(TapeDice::new(tape)))
}

/// A battle with unit 0's Left Torso reactive-armored and every slot of it a reactive armor slot.
fn reactive_torso(tape: Vec<(char, i64, i64)>) -> (Battle, String) {
    let mut b = battle(tape);
    let loc = b.units[0].crits.keys().find(|k| k.contains("Torso") || k.as_str() == "LT").cloned().expect("a torso").to_string();
    b.units[0].armor_type.insert(loc.clone(), A::Reactive);
    for s in b.units[0].crits.get_mut(&loc).unwrap().iter_mut() {
        *s = Slot::Name("IS Reactive".to_string());
    }
    (b, loc)
}

#[test]
fn a_critical_on_reactive_armor_with_a_second_roll_of_two_strips_the_armor_and_costs_a_structure_point() {
    let (mut b, loc) = reactive_torso(vec![('r', 0, 2), ('r', 0, 5)]);
    let (armor0, structure0) = { let l = &b.units[0].locations[loc.as_str()]; (l.armor, l.structure) };
    assert!(armor0 > i(0));
    // the 1-point structure hit that follows can roll a critical check of its own: give it a roll of 2 (no critical)
    resolve_critical(&mut b, 0, &loc, false, 1, 1);
    let l = &b.units[0].locations[loc.as_str()];
    assert_eq!(l.armor, i(0), "all armor gone");
    assert!(l.structure < structure0, "one more point of structure damage");
}

#[test]
fn a_second_roll_other_than_two_leaves_reactive_armor_alone() {
    let (mut b, loc) = reactive_torso(vec![('r', 0, 7)]);
    let before = b.units[0].locations[loc.as_str()].armor;
    resolve_critical(&mut b, 0, &loc, false, 1, 1);
    assert_eq!(b.units[0].locations[loc.as_str()].armor, before);
}
