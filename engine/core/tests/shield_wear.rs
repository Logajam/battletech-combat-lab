//! Core rules audit F-6 (2026-12-18, Core pp.195-196; the owner's words the same day: "Any attack that hits a location protected by the shield
//! has its damage value reduced by the shields DA. The DC is then reduced by 1 for every damage cluster that is blocked.").
//! Cause: the shield took its Damage Capacity off by the damage absorbed (not 1 per cluster), and nothing wore it down from actuator, slot
//! or floating critical hits.
use std::fs;
use std::path::PathBuf;

use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::equipment::EquipmentDb;
use btsim_core::mech_state::mech_shields;
use btsim_core::mtf_parser::parse_mtf;
use btsim_core::physical_gear as gear;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The small fixture 'Mech with a Medium Shield (DA 5, DC 18) in the left arm.
fn shielded() -> Battle {
    let text = fs::read_to_string(root().join("engine/core/tests/fixtures/flamer_mek.mtf")).unwrap();
    let text = text.replace("Weapons:1\nHeavy Flamer, Left Arm", "Weapons:0").replace("ISHeavyFlamer\nISHeavyFlamerAmmo\n-Empty-", "ISMediumShield\nISMediumShield\nISMediumShield\nISMediumShield\nISMediumShield");
    let mut log = String::new();
    let m = parse_mtf(EquipmentDb::shared(), &text, &mut log).unwrap();
    let defaults: serde_json::Value = serde_json::from_str(&fs::read_to_string(root().join("engine/defaults/config.json")).unwrap()).unwrap();
    let board = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
    let b = Battle::new(Config::from_json(&defaults), board, vec![m], Box::new(TapeDice::new(vec![])));
    assert_eq!(mech_shields(&b.units[0]).len(), 1, "the fixture carries one shield: {log}");
    b
}

fn dc_da(b: &Battle) -> (i64, i64) {
    let (_, id, _) = mech_shields(&b.units[0]).remove(0);
    (b.units[0].items[id].shield_dc.unwrap_or(18), b.units[0].items[id].shield_da.unwrap_or(5))
}

#[test]
fn a_hit_loses_the_absorbance_and_the_shield_loses_one_capacity() {
    let mut b = shielded();
    assert_eq!(gear::shield_absorb(&mut b, 0, "Left Arm", 10, "front"), 5, "10 - DA 5");
    assert_eq!(dc_da(&b), (17, 5), "DC 18 -> 17: one cluster blocked");
}

#[test]
fn many_small_clusters_do_nothing_to_the_mech_but_wear_the_shield() {
    let mut b = shielded();
    for _ in 0..4 {
        assert_eq!(gear::shield_absorb(&mut b, 0, "Left Arm", 3, "front"), 0, "3 < DA 5: all blocked");
    }
    assert_eq!(dc_da(&b), (14, 5), "4 clusters = 4 capacity, however little they did");
}

#[test]
fn rear_hits_and_unprotected_locations_pass_through() {
    let mut b = shielded();
    assert_eq!(gear::shield_absorb(&mut b, 0, "Left Arm", 7, "rear"), 7);
    assert_eq!(gear::shield_absorb(&mut b, 0, "Right Torso", 7, "front"), 7, "not behind a raised shield");
    assert_eq!(dc_da(&b), (18, 5));
}

#[test]
fn a_shoulder_hit_costs_two_and_other_actuators_one_of_each() {
    let mut b = shielded();
    gear::actuator_hit(&mut b, 0, "Left Arm", "Upper Arm Actuator");
    assert_eq!(dc_da(&b), (17, 4));
    gear::actuator_hit(&mut b, 0, "Left Arm", "Shoulder");
    assert_eq!(dc_da(&b), (15, 2));
    gear::actuator_hit(&mut b, 0, "Right Arm", "Shoulder"); // no shield on that arm
    assert_eq!(dc_da(&b), (15, 2));
}

#[test]
fn a_slot_hit_costs_one_absorbance_and_five_capacity() {
    let mut b = shielded();
    let (_, id, _) = mech_shields(&b.units[0]).remove(0);
    gear::slot_crit(&mut b, 0, "Left Arm", id);
    assert_eq!(dc_da(&b), (13, 4));
}

#[test]
fn a_floating_critical_to_the_shield_arm_is_dealt_to_the_shield() {
    let mut b = shielded();
    assert!(gear::floating_crit(&mut b, 0, "Left Arm"));
    assert_eq!(dc_da(&b), (13, 4), "as if a slot were destroyed, none marked off");
    assert!(!gear::floating_crit(&mut b, 0, "Right Arm"), "an unshielded location takes its critical as usual");
}

#[test]
fn at_zero_the_shield_stops_absorbing_and_its_mobility_penalty_goes() {
    let mut b = shielded();
    let before = btsim_core::mech_state::compute_walk_mp(&b.units[0]);
    for _ in 0..3 {
        gear::floating_crit(&mut b, 0, "Left Arm"); // -5 DC each: 18 -> 13 -> 8 -> 3, DA 5 -> 2
    }
    assert!(!mech_shields(&b.units[0]).is_empty(), "still there at DC 3");
    gear::floating_crit(&mut b, 0, "Left Arm"); // DC 0
    assert!(mech_shields(&b.units[0]).is_empty(), "spent");
    assert_eq!(gear::shield_absorb(&mut b, 0, "Left Arm", 9, "front"), 9, "it no longer absorbs");
    assert!(btsim_core::mech_state::compute_walk_mp(&b.units[0]) >= before, "the medium shield's -1 Walking MP is gone");
}
