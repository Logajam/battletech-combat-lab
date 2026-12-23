//! Infantry that flies or swims, and beast riders (TW pp.54, 56, 109, 117, 219; TO:AUE pp.106-108, 153). The expectations are worked out by hand from the pages.
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::craft;
use btsim_core::equipment::EquipmentDb;
use btsim_core::mech_state::{compute_walk_mp, ground_limit, target_size_modifier, Mech};
use btsim_core::terrain_rules::step_cost;
use btsim_core::unit_kind::parse_unit;
use btsim_core::{flight, water, weapon_selection};

const SYLPH: &str = include_str!("vehicles/sylph.blk"); // battle armor, VTOL 5
const UNDINE: &str = include_str!("vehicles/undine.blk"); // battle armor, UMU 3, walks 1
const SCUBA: &str = include_str!("vehicles/laser_scuba.blk"); // motorized SCUBA, rifles that reach 2 / 4 / 6
const MERMEN: &str = include_str!("vehicles/submarine_platoon.blk"); // mechanized SCUBA, 3 MP, none on land
const BRANTH: &str = include_str!("vehicles/branth_riders.blk"); // winged beasts, VTOL 6

fn load(text: &str, side: &str, n: usize, hex: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some(side.into());
    m.side_name = Some(format!("{side} {n}"));
    m.hex = Some(hex.into());
    m
}

/// Rows 01 to 04 are water 2 deep, the rest is clear ground.
fn battle(units: Vec<Mech>) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let mut hexes = serde_json::Map::new();
    for x in 1..=9 {
        for y in 1..=9 {
            let hex = if y > 4 { serde_json::json!({"level": 0, "features": {}, "impassable": false}) } else { serde_json::json!({"level": -2, "surface_level": 0, "depth": 2, "features": {"water": ["2"]}, "impassable": false}) };
            hexes.insert(format!("{x:02}{y:02}"), hex);
        }
    }
    let board = Board::from_json(&serde_json::json!({"width": 9, "height": 9, "hexes": hexes}));
    Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(vec![])))
}

fn cost(b: &Battle, from: &str, to: &str) -> Option<i64> {
    step_cost(b.board.hexes.get(from), &b.board.hexes[to], ground_limit(&b.units[0]), false)
}

fn swim(b: &mut Battle, at: i64) {
    let c = b.units[0].infantry_mut().unwrap().craft.as_mut().unwrap();
    (c.on, c.at, c.plan) = (true, Some(at), at);
}

#[test]
fn a_flying_suit_flies() {
    let mut b = battle(vec![load(SYLPH, "Red", 1, "0505"), load(BRANTH, "Red", 2, "0506")]);
    flight::ready(&b.board, &mut b.units);
    assert_eq!((compute_walk_mp(&b.units[0]), compute_walk_mp(&b.units[1])), (5, 6));
    assert!(b.units[0].airborne().is_some() && b.units[1].airborne().is_some());
    assert_eq!(cost(&b, "0505", "0504"), Some(1), "over water as over land (TW p.54)");
    assert_eq!(target_size_modifier(&b.units[0]), 2, "+1 airborne and +1 battle armor (TW pp.117, 219)");
    assert_eq!(target_size_modifier(&b.units[1]), 1, "+1 airborne");
}

#[test]
fn a_swimmer_walks_on_land_and_swims_in_water() {
    let mut b = battle(vec![load(UNDINE, "Red", 1, "0505"), load(UNDINE, "Blue", 1, "0502")]);
    b.units[1].infantry_mut().unwrap().craft.as_mut().unwrap().at = Some(0);
    assert_eq!((compute_walk_mp(&b.units[0]), cost(&b, "0505", "0504")), (1, None), "on foot no infantry enters water (TW p.52)");
    craft::choose(&mut b, 0);
    assert_eq!((compute_walk_mp(&b.units[0]), cost(&b, "0505", "0504")), (3, Some(1)), "an enemy in the water beside it: on its UMUs");
    b.units[0].hex = Some("0504".into());
    craft::end_move(&mut b, 0);
    assert_eq!(b.units[0].infantry().unwrap().craft.unwrap().at, Some(0));
    assert_eq!(water::fire_state(&b, 0), water::AFLOAT);
    b.units[1].hex = Some("0509".into());
    b.units[1].infantry_mut().unwrap().craft.as_mut().unwrap().at = None;
    craft::choose(&mut b, 0);
    assert_eq!(compute_walk_mp(&b.units[0]), 1, "nobody left in the water: ashore on foot");
}

#[test]
fn a_diver_pays_a_point_a_level() {
    let mut b = battle(vec![load(MERMEN, "Red", 1, "0502")]);
    swim(&mut b, 0);
    assert_eq!(compute_walk_mp(&b.units[0]), 3);
    b.units[0].infantry_mut().unwrap().craft.as_mut().unwrap().plan = 1;
    assert_eq!(ground_limit(&b.units[0]).level_flight().1, 1);
    craft::start_move(&mut b, 0, 2);
    assert_eq!(water::fire_state(&b, 0), water::SUBMERGED);
    assert!(b.log.lines.iter().any(|l| l.contains("dives to Depth 1 (1 MP")), "{:?}", b.log.lines);
    assert_eq!(cost(&b, "0504", "0505"), None, "under water nobody steps ashore");
}

#[test]
fn a_platoons_weapons_reach_half_as_far_under_water() {
    let mut b = battle(vec![load(SCUBA, "Red", 1, "0502")]);
    let gun = btsim_core::damage_resolution::get_weapons(&b.units[0])[0];
    let at = |b: &Battle| [1, 2, 3, 4, 6, 7].map(|d| weapon_selection::weapon_range_mod(b, 0, gun, d));
    swim(&mut b, 0);
    assert_eq!(at(&b), [Some(0), Some(0), Some(2), Some(2), Some(4), None], "afloat: 2 / 4 / 6");
    swim(&mut b, 1);
    assert_eq!(at(&b), [Some(0), Some(2), Some(4), None, None, None], "under water: 1 / 2 / 3 (TO:AUE p.153)");
}

#[test]
fn it_survives_a_save() {
    let mut b = battle(vec![load(SCUBA, "Red", 1, "0502"), load(BRANTH, "Red", 2, "0506")]);
    swim(&mut b, 1);
    for u in 0..2 {
        let d = b.units[u].infantry().unwrap();
        let gun = d.guns[0].item;
        let back = btsim_core::infantry::InfantryData::from_json(&d.to_json(&|_| String::new()), &|_| gun);
        assert_eq!((back.craft, back.beast), (d.craft, d.beast));
    }
    assert_eq!(b.units[1].infantry().unwrap().beast.unwrap().name, "Branth");
}
