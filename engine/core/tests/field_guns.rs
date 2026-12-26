//! Field guns and field artillery (TO:AUE pp.122-123). The expectations are worked out by hand: a motorized platoon of 28 with two Ultra AC/10s of 13 tons
//! each (26 troopers serve both), and one of 28 with a Thumper of 15 tons.
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::equipment::{EquipmentDb, ItemId};
use btsim_core::mech_state::{compute_walk_mp, DamageType, Mech};
use btsim_core::unit_kind::parse_unit;
use btsim_core::{infantry, infantry_fire};

const GUNS: &str = include_str!("vehicles/field_guns_uac10.blk");
const THUMPER: &str = include_str!("vehicles/field_thumper.blk");

fn load(text: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some("Red".into());
    m.side_name = Some("Red 1".into());
    m
}

fn battle(m: Mech) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let board = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
    Battle::new(Config::from_json(&config), board, vec![m], Box::new(TapeDice::new(vec![])))
}

fn pieces(b: &Battle) -> Vec<ItemId> {
    b.units[0].infantry().unwrap().pieces.iter().map(|p| p.item).collect()
}

/// The field pieces that may fire now.
fn ready(b: &Battle) -> usize {
    let (_, out, _) = infantry_fire::conditions(b, 0).unwrap();
    pieces(b).iter().filter(|w| !out.contains(w)).count()
}

#[test]
fn a_gun_needs_its_tons_in_men() {
    let mut b = battle(load(GUNS));
    assert_eq!(ready(&b), 2);
    infantry::lose(&mut b, 0, 2, DamageType::Ballistic); // 26 left: just enough
    assert_eq!(ready(&b), 2);
    infantry::lose(&mut b, 0, 1, DamageType::Ballistic); // 25: the second gun is out
    assert_eq!(ready(&b), 1);
    infantry::lose(&mut b, 0, 13, DamageType::Ballistic); // 12: both are, and the men fight on with their rifles
    assert_eq!(ready(&b), 0);
    let (_, out, _) = infantry_fire::conditions(&b, 0).unwrap();
    assert!(!out.contains(&b.units[0].infantry().unwrap().guns[0].item));
}

#[test]
fn guns_stand_still_to_fire_and_not_into_their_own_hex() {
    let mut b = battle(load(GUNS));
    b.units[0].mp_spent = 1;
    assert_eq!(ready(&b), 0, "moved this turn");
    b.units[0].mp_spent = 0;
    b.units[0].hex = Some("0101".into());
    assert_eq!(infantry_fire::barred(&b, 0, "0101"), pieces(&b));
    assert!(infantry_fire::barred(&b, 0, "0105").is_empty());
}

#[test]
fn every_gun_target_lies_in_one_arc() {
    let mut m = load(GUNS);
    m.hex = Some("0505".into());
    let mut b = battle(m);
    let guns = pieces(&b);
    // north first, then a target to the south-east: one facing still holds both
    btsim_core::split_fire::record_aim(&mut b, 0, btsim_core::split_fire::Aim::Hex("0501".into()), &guns[..1], 0);
    assert!(!infantry_fire::barred(&b, 0, "0907").contains(&guns[1]));
    btsim_core::split_fire::record_aim(&mut b, 0, btsim_core::split_fire::Aim::Hex("0907".into()), &guns[1..], 0);
    // west-north-west shares an arc with north, but not with the south-east as well
    assert!(infantry_fire::barred(&b, 0, "0103").contains(&guns[0]));
    assert!(b.units[0].infantry().unwrap().gun_facing.is_some());
    btsim_core::arcs::end_turn(&mut b.units[0]);
    assert_eq!(b.units[0].infantry().unwrap().gun_facing, None);
}

#[test]
fn guns_or_rifles_not_both() {
    let b = battle(load(GUNS));
    let (guns, own) = (pieces(&b), b.units[0].infantry().unwrap().guns[0].item);
    let mut all = vec![own, guns[0], guns[1]];
    assert_eq!(infantry_fire::one_crew(&b.units[0], &mut all, &mut |w| if w == own { 5.0 } else { 3.0 }), Some("own weapons"));
    assert_eq!(all, guns);
    let mut all = vec![own, guns[0]];
    assert_eq!(infantry_fire::one_crew(&b.units[0], &mut all, &mut |w| if w == own { 5.0 } else { 3.0 }), Some("field guns"));
    assert_eq!(all, [own]);
}

#[test]
fn an_artillery_piece_slows_its_platoon_while_it_is_served() {
    let mut b = battle(load(THUMPER));
    assert_eq!(compute_walk_mp(&b.units[0]), 1);
    infantry::lose(&mut b, 0, 14, DamageType::Ballistic); // 14 left of the 15 it needs
    assert_eq!(compute_walk_mp(&b.units[0]), 2, "motorized, in encumbering armor");
}

#[test]
fn battle_values() {
    // MegaMek's own reports: 410 and 115
    assert_eq!(load(GUNS).infantry().unwrap().base_value, 410);
    assert_eq!(load(THUMPER).infantry().unwrap().base_value, 115);
}
