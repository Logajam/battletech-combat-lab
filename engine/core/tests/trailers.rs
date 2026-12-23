//! Tractors and trailers (TW pp.57, 205; TM p.98). The expectations are worked out by hand from the pages.
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::equipment::EquipmentDb;
use btsim_core::hex_geometry::parse_hex_label;
use btsim_core::mech_state::{compute_running_mp, compute_walk_mp, is_immobile, Mech};
use btsim_core::unit_kind::parse_unit;
use btsim_core::{forces, hex_share, tow};

const FURY: &str = include_str!("vehicles/fury_cx17.blk"); // an 80-ton tracked tank with a hitch, 4 / 6
const GUN: &str = include_str!("vehicles/gun_trailer_lrm.blk"); // a 35-ton wheeled trailer, one hitch in front
const CARRIAGE: &str = include_str!("vehicles/ammo_carriage.blk"); // a 10-ton tracked trailer, a hitch at both ends
const MANTICORE: &str = include_str!("vehicles/manticore.blk"); // no hitch

fn load(text: &str, side: &str, n: usize, hex: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some(side.into());
    m.side_name = Some(format!("{side} {n}"));
    m.hex = Some(hex.into());
    m.facing = "N".into();
    m
}

fn battle(units: Vec<Mech>) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let mut hexes = serde_json::Map::new();
    for x in 1..=9 {
        for y in 1..=9 {
            hexes.insert(format!("{x:02}{y:02}"), serde_json::json!({"level": 0, "features": {}, "impassable": false}));
        }
    }
    let board = Board::from_json(&serde_json::json!({"width": 9, "height": 9, "hexes": hexes}));
    Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(vec![])))
}

/// The Fury (0) with two ammunition carriages (1, 2) and a gun trailer (3) at the end.
fn train() -> Battle {
    let mut b = battle(vec![load(FURY, "Red", 1, "0503"), load(CARRIAGE, "Red", 2, "0901"), load(CARRIAGE, "Red", 3, "0901"), load(GUN, "Red", 4, "0901"), load(MANTICORE, "Red", 5, "0901"), load(MANTICORE, "Blue", 1, "0507")]);
    tow::hitch_at_start(&mut b);
    tow::sync(&mut b);
    b
}

fn mp(m: &Mech) -> (i64, i64) {
    (compute_walk_mp(m), compute_running_mp(m))
}

#[test]
fn trailers_slow_their_tractor() {
    let mut b = battle(vec![load(FURY, "Red", 1, "0503"), load(CARRIAGE, "Red", 2, "0503"), load(CARRIAGE, "Red", 3, "0503"), load(CARRIAGE, "Red", 4, "0503")]);
    assert_eq!(mp(&b.units[0]), (4, 6));
    assert!(is_immobile(&b.units[1]), "a trailer nobody pulls");
    tow::hitch(&mut b, 0, 1);
    tow::hitch(&mut b, 0, 2);
    assert_eq!(mp(&b.units[0]), (2, 3), "20 of 80 tons, a quarter: 3 MP or half of 4, whichever is less");
    tow::hitch(&mut b, 0, 3);
    assert_eq!(mp(&b.units[0]), (2, 3), "more than a quarter: half");
    let v = b.units[0].vehicle_mut().unwrap();
    v.cruise_mp = 8;
    v.tow.tons = 20.0;
    assert_eq!(mp(&b.units[0]), (5, 8), "3 is less than half of 8");
}

#[test]
fn a_train_is_made_up_and_stands_in_a_row() {
    let b = train();
    assert_eq!(b.units[0].vehicle().unwrap().tow.train, [1, 2, 3], "those that can pull go first; 55 of 80 tons");
    assert_eq!([0, 1, 2, 3].map(|u: usize| b.units[u].hex.clone().unwrap()), ["0503", "0503", "0504", "0504"], "the first with its tractor, two together behind it (TW p.57)");
    assert_eq!([0, 1, 2, 3].map(|u: usize| tow::takes_room(&b, u)), [true, false, true, false]);
    assert!([1, 2, 3].iter().all(|&u: &usize| !is_immobile(&b.units[u])));
    assert!(b.units[0].vehicle().unwrap().tow.wheels, "a wheeled trailer in the train: only where wheels go (TM p.98)");
}

#[test]
fn it_follows_the_hexes_its_tractor_came_through() {
    let mut b = train();
    b.units[0].hex = Some("0502".into());
    b.units[0].facing = "N".into();
    b.moved_route.insert(0, vec!["0403".into(), "0402".into(), "0502".into()]);
    tow::moved(&mut b, 0, Some("0503"));
    assert_eq!([0, 1, 2, 3].map(|u: usize| b.units[u].hex.clone().unwrap()), ["0502", "0502", "0402", "0402"]);
    assert_eq!((b.units[1].facing.as_str(), b.units[2].facing.as_str()), ("N", "NE"), "each looks at the hex in front of it");
}

#[test]
fn one_turn_for_the_whole_train() {
    let mut b = train();
    let mut act = forces::Activation::new(&mut b, &["Blue".to_string(), "Red".to_string()], |_| true);
    let mut order = Vec::new();
    while let Some(u) = act.next(&mut b, &mut |_, c| c[0]) {
        order.push(u);
    }
    assert_eq!(order, [5, 0, 1, 2, 3, 4], "one of Blue's, then two turns of Red's: the train and the tank");
}

#[test]
fn a_hitch_is_in_the_way() {
    let b = train();
    let rear_guns = |u: usize| tow::blocked_weapons(&b.units[u]).len();
    assert_eq!(rear_guns(4), 0);
    let mut front = load(MANTICORE, "Blue", 2, "0501");
    front.facing = "S".into();
    let mut b2 = train();
    b2.units.push(front); // unit 6 stands in front of the train, unit 5 behind it
    assert!(!tow::in_the_way(&b2, 6, 0) && tow::in_the_way(&b2, 6, 1), "from the front only the tractor (TW p.205)");
    assert!(!tow::in_the_way(&b2, 5, 3) && tow::in_the_way(&b2, 5, 2), "from behind only the last");
    assert!(tow::in_the_way(&b2, 1, 6), "no trailer fires over its own hitch");
    assert!(!tow::in_the_way(&b2, 3, 5), "nothing hangs behind the last");
    assert!(tow::in_the_way(&b2, 2, 5));
    let side = parse_hex_label("0803").unwrap();
    assert_ne!(side, parse_hex_label("0503").unwrap());
    b2.units[5].hex = Some("0803".into());
    assert!([0, 1].iter().all(|&u| !tow::in_the_way(&b2, 5, u)), "from the side any of them");
}

#[test]
fn a_wreck_lets_go_of_what_is_behind_it() {
    let mut b = train();
    b.units[2].destroyed = true;
    tow::sync(&mut b);
    assert_eq!(b.units[0].vehicle().unwrap().tow.train, [1]);
    assert!(is_immobile(&b.units[3]) && !is_immobile(&b.units[1]), "TW p.205");
    assert_eq!(b.units[0].vehicle().unwrap().tow.tons, 10.0);
    b.units[0].destroyed = true;
    tow::sync(&mut b);
    assert!(is_immobile(&b.units[1]));
}

#[test]
fn a_train_leaves_room_for_one_more_in_each_hex() {
    let mut b = train();
    let full = hex_share::full_labels(&mut b, 4);
    assert!(!full.contains(&"0503".to_string()) && !full.contains(&"0504".to_string()), "each of its hexes holds one vehicle (TW p.57)");
}

#[test]
fn a_train_is_saved_and_read_back() {
    let b = train();
    for u in 0..4 {
        let v = b.units[u].vehicle().unwrap();
        assert_eq!(btsim_core::tow::Tow::from_json(&v.tow.to_json()), v.tow);
    }
}
