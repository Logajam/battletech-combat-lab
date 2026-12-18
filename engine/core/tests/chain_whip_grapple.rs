//! Core rules audit F-16 (2026-12-18, TO:AUE p.101): the chain whip's grapple. Cause: only the leg-hit trip bonus was built; an arm hit did nothing more.
use std::fs;
use std::path::PathBuf;

use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::equipment::EquipmentDb;
use btsim_core::grapple;
use btsim_core::mtf_parser::parse_mtf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Two 25-ton units, the dice tape holding `rolls` (2D6 sums) in order.
fn duel(rolls: &[i64]) -> Battle {
    let text = fs::read_to_string(root().join("engine/core/tests/fixtures/flamer_mek.mtf")).unwrap();
    let mut units = Vec::new();
    for _ in 0..2 {
        let mut log = String::new();
        units.push(parse_mtf(EquipmentDb::shared(), &text, &mut log).unwrap());
    }
    let defaults: serde_json::Value = serde_json::from_str(&fs::read_to_string(root().join("engine/defaults/config.json")).unwrap()).unwrap();
    let board = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
    Battle::new(Config::from_json(&defaults), board, units, Box::new(TapeDice::new(rolls.iter().map(|r| ('r', 0, *r)).collect())))
}

#[test]
fn each_weight_class_moves_the_number_by_one() {
    assert_eq!(grapple::weight_modifier(100, 25), -3, "an assault 'Mech grappling a light one: Assault 4 - Light 1 = 3 classes, -1 each");
    assert_eq!(grapple::weight_modifier(25, 100), 3, "a light 'Mech grappling an assault one: +1 each");
    assert_eq!(grapple::weight_modifier(55, 50), 0, "same class");
}

#[test]
fn a_made_roll_grapples_both_units_and_a_missed_one_does_nothing() {
    let mut b = duel(&[7, 4]);
    assert!(grapple::try_grapple(&mut b, 0, 1, "Left Arm", "Right Arm", 7), "7 against 7 holds");
    assert!(grapple::are_grappled(&b, 0, 1) && grapple::are_grappled(&b, 1, 0));
    assert!(b.units[0].grapple.as_ref().unwrap().holder && !b.units[1].grapple.as_ref().unwrap().holder);
    let mut b = duel(&[6]);
    assert!(!grapple::try_grapple(&mut b, 0, 1, "Left Arm", "Right Arm", 7), "6 against 7 misses");
    assert!(b.units[0].grapple.is_none() && b.units[1].grapple.is_none());
}

#[test]
fn grappled_units_attack_each_other_at_minus_two_without_the_held_arms() {
    let mut b = duel(&[12]);
    grapple::try_grapple(&mut b, 0, 1, "Left Arm", "Right Arm", 7);
    assert_eq!(grapple::attack_modifier(&b, 0, 1), -2);
    assert_eq!(grapple::attack_modifier(&b, 1, 0), -2);
    assert_eq!(grapple::blocked_arm(&b, 0, 1).as_deref(), Some("Left Arm"), "the whip's arm");
    assert_eq!(grapple::blocked_arm(&b, 1, 0).as_deref(), Some("Right Arm"), "the entangled arm");
    // the flamer sits in the left arm of the fixture: the holder cannot fire it at its prisoner
    assert_eq!(grapple::blocked_weapon_ids(&b, 0, 1).len(), 1);
    assert!(grapple::blocked_weapon_ids(&b, 1, 0).is_empty());
}

#[test]
fn the_holder_rolls_again_each_later_turn_and_a_miss_frees_the_target() {
    let mut b = duel(&[9, 5]);
    b.units[0].turn_number = 3;
    grapple::try_grapple(&mut b, 0, 1, "Left Arm", "Right Arm", 7);
    grapple::maintain(&mut b, 0); // the same turn: no roll
    assert!(grapple::are_grappled(&b, 0, 1));
    b.units[0].turn_number = 4;
    grapple::maintain(&mut b, 0); // rolls the 5 against 7
    assert!(b.units[0].grapple.is_none() && b.units[1].grapple.is_none(), "the miss frees the target");
}

#[test]
fn a_destroyed_whip_arm_or_entangled_arm_ends_it() {
    let mut b = duel(&[12, 12]);
    grapple::try_grapple(&mut b, 0, 1, "Left Arm", "Right Arm", 7);
    b.units[1].locations.get_mut("Right Arm").unwrap().destroyed = true;
    grapple::check_broken(&mut b, 0);
    assert!(b.units[0].grapple.is_none() && b.units[1].grapple.is_none());
}
