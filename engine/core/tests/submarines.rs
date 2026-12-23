//! Submarines (TW pp.56, 99, 102, 109, 198). The expectations are worked out by hand from the pages.
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::dive::{self, Dive};
use btsim_core::equipment::EquipmentDb;
use btsim_core::hex_geometry::parse_hex_label;
use btsim_core::los::has_los;
use btsim_core::mech_state::{ground_limit, Mech};
use btsim_core::terrain_rules::step_cost;
use btsim_core::unit_kind::{parse_unit, KindData};
use btsim_core::water;

const NEPTUNE: &str = include_str!("vehicles/neptune.blk"); // a submarine, Cruise 3
const MONITOR: &str = include_str!("vehicles/monitor.blk"); // a ship
const MANTICORE: &str = include_str!("vehicles/manticore.blk"); // a tank

fn load(text: &str, side: &str, n: usize, hex: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some(side.into());
    m.side_name = Some(format!("{side} {n}"));
    m.hex = Some(hex.into());
    m.facing = "S".into();
    m
}

/// Nine rows of water 3 deep, but row 05 only 1 deep, and dry land from row 08 on.
fn battle(units: Vec<Mech>, dice: Vec<i64>) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let mut hexes = serde_json::Map::new();
    for x in 1..=9 {
        for y in 1..=9 {
            let deep = if y == 5 { 1 } else { 3 };
            let hex = if y >= 8 { serde_json::json!({"level": 0, "features": {}, "impassable": false}) } else { serde_json::json!({"level": -deep, "surface_level": 0, "depth": deep, "features": {"water": [deep.to_string()]}, "impassable": false}) };
            hexes.insert(format!("{x:02}{y:02}"), hex);
        }
    }
    let board = Board::from_json(&serde_json::json!({"width": 9, "height": 9, "hexes": hexes}));
    Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(dice.into_iter().map(|sum| ('r', 0, sum)).collect())))
}

fn put(m: &mut Mech, at: i64, plan: i64) {
    m.vehicle_mut().unwrap().dive = Some(Dive { at, plan });
}

fn sees(b: &Battle, a: usize, t: usize) -> bool {
    let at = |u: usize| parse_hex_label(b.units[u].hex.as_deref().unwrap()).unwrap();
    has_los(at(a), at(t), &b.board, b.units[a].height(), b.units[t].height()).unwrap().los
}

#[test]
fn it_must_keep_off_the_bottom() {
    let mut b = battle(vec![load(NEPTUNE, "Red", 1, "0502")], vec![]);
    let cost = |b: &Battle, from: &str, to: &str| step_cost(b.board.hexes.get(from), &b.board.hexes[to], ground_limit(&b.units[0]), false);
    assert_eq!(cost(&b, "0504", "0505"), Some(1), "afloat: Depth 1 is enough");
    assert_eq!(cost(&b, "0507", "0508"), None, "not onto the land");
    put(&mut b.units[0], 0, 2);
    assert_eq!(ground_limit(&b.units[0]).level_flight().1, 2, "1 MP a level");
    assert_eq!(cost(&b, "0502", "0503"), Some(1), "1 MP whatever the depth");
    assert_eq!(cost(&b, "0504", "0505"), None, "the bed is in the way");
    put(&mut b.units[0], 3, 3);
    assert_eq!(cost(&b, "0502", "0503"), None, "resting on the bottom, it can neither move nor turn");
}

#[test]
fn diving_past_its_cruise_strains_the_drive() {
    let mut b = battle(vec![load(NEPTUNE, "Red", 1, "0502")], vec![2]);
    b.units[0].vehicle_mut().unwrap().cruise_mp = 2;
    put(&mut b.units[0], 0, 3);
    dive::start_move(&mut b, 0, 3);
    assert_eq!(b.units[0].vehicle().unwrap().dive.unwrap().at, 3);
    assert!(b.log.lines.iter().any(|l| l.contains("Motive System Damage")), "one roll on the motive table (TW p.56): {:?}", b.log.lines);
}

#[test]
fn ships_and_boats_see_each_other_through_the_surface_and_nobody_else_does() {
    let mut b = battle(vec![load(NEPTUNE, "Red", 1, "0502"), load(MONITOR, "Blue", 1, "0504"), load(NEPTUNE, "Blue", 2, "0507"), load(MANTICORE, "Blue", 3, "0508")], vec![]);
    put(&mut b.units[0], 1, 1);
    assert!(sees(&b, 0, 1) && sees(&b, 1, 0), "exception b");
    put(&mut b.units[2], 1, 1);
    assert!(sees(&b, 0, 2), "the bed between them is one level down, as they are: flat ground to them");
    put(&mut b.units[0], 2, 2);
    put(&mut b.units[2], 2, 2);
    assert!(!sees(&b, 0, 2), "two levels down, that bed is a hill");
    put(&mut b.units[0], 0, 0);
    assert!(sees(&b, 0, 2), "from the surface it looks over it");
    let state = |b: &Battle, u: usize| water::fire_state(b, u);
    assert_eq!((state(&b, 0), state(&b, 2), state(&b, 3)), (water::AFLOAT, water::SUBMERGED, water::GROUND));
    assert!(water::blocked_weapon_ids(&b.units[3], &[], &Default::default(), water::GROUND, water::SUBMERGED, false).is_none(), "a tank on the shore cannot shoot at a boat under water");
}

#[test]
fn its_weapons_have_other_ranges_under_water() {
    let mut b = battle(vec![load(NEPTUNE, "Red", 1, "0502")], vec![]);
    let find = |b: &Battle, n: &str| btsim_core::damage_resolution::get_weapons(&b.units[0]).into_iter().find(|w| b.units[0].items[*w].name.contains(n)).unwrap();
    let (laser, torpedo) = (find(&b, "Large Laser"), find(&b, "LRT"));
    let at = |b: &Battle, w, d| btsim_core::weapon_selection::weapon_range_mod(b, 0, w, d);
    assert_eq!([3, 5, 6, 10, 15].map(|d| at(&b, laser, d)), [Some(0), Some(0), Some(2), Some(2), Some(4)], "afloat: 5 / 10 / 15");
    put(&mut b.units[0], 1, 1);
    assert_eq!([3, 5, 6, 9, 10].map(|d| at(&b, laser, d)), [Some(0), Some(2), Some(2), Some(4), None], "under water: 3 / 6 / 9 (TW p.109)");
    assert_eq!(at(&b, torpedo, 7), Some(0), "a torpedo keeps its own (TW p.138)");
}

#[test]
fn a_hull_is_breached_more_easily_from_below() {
    let check = |below: bool, at: i64, dice: Vec<i64>, place: &str| {
        let mut b = battle(vec![load(MONITOR, "Red", 1, "0502"), load(NEPTUNE, "Blue", 1, "0504")], dice);
        put(&mut b.units[1], at, at);
        b.shot_below = below;
        let u = usize::from(at > 0);
        water::check_breach(&mut b, u, place);
        b.log.lines.iter().any(|l| l.contains("BREACHED"))
    };
    assert!(!check(false, 0, vec![3], "Front"), "a ship shot at from the surface: only on a 2");
    assert!(check(false, 0, vec![2], "Front"));
    assert!(check(true, 0, vec![4], "Front"), "from under water: 2 to 4 (TW p.198)");
    assert!(check(false, 1, vec![4], "Rear"), "a boat under water: 2 to 4, everywhere");
    assert!(!check(false, 1, vec![5], "Rear"));
}

#[test]
fn its_depth_is_saved() {
    let mut m = load(NEPTUNE, "Red", 1, "0502");
    let saved = |m: &Mech| match m.kind_data.as_deref() { Some(KindData::Vehicle(v)) => v.to_json(&|i| i.to_string()), _ => unreachable!() };
    assert!(saved(&m).get("dive").is_none(), "nothing to say on the surface");
    put(&mut m, 2, 1);
    assert_eq!(saved(&m)["dive"], serde_json::json!([2, 1]));
}
