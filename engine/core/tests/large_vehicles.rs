//! Large support vehicles (TW pp.57, 99, 110, 206) and superheavy combat vehicles (TO:AUE p.190), and infantry weapons on small support vehicles
//! (TW p.215). The expectations are worked out by hand from the pages.
use btsim_core::arcs;
use btsim_core::attack_resolution as ar;
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::hex_geometry::parse_hex_label;
use btsim_core::equipment::{EquipmentDb, Slot};
use btsim_core::mech_state::{target_size_modifier, Mech};
use btsim_core::unit_kind::parse_unit;
use btsim_core::vehicle_tables::{hit, motive_side_modifier, spread, Extra};
use btsim_core::{carriers, hex_share, infantry_fire, split_fire};

const GULLTOPPR: &str = include_str!("vehicles/gulltoppr.blk"); // a superheavy tracked OmniVehicle
const DEVASTATOR: &str = include_str!("vehicles/devastator2.blk"); // a superheavy tank, no turret: guns in front, on both flanks and behind
const BRUNEL: &str = include_str!("vehicles/brunel_lrm.blk"); // a 150-ton wheeled support truck, no turret
const NORTH: i64 = 3; // facing "N", as the engine numbers it
const HOVERBIKE: &str = include_str!("vehicles/hoverbike_laser.blk"); // two support lasers, a small support vehicle
const PURIFIER: &str = include_str!("vehicles/purifier_narc.blk"); // battle armor
const MANTICORE: &str = include_str!("vehicles/manticore.blk"); // an ordinary tank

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

fn xy(label: &str) -> (i64, i64) {
    parse_hex_label(label).unwrap()
}

/// The hex two away from 0505 through a hexside, counted clockwise from the front of a unit that faces north.
fn two_off(side: i64) -> (i64, i64) {
    let step = |h: String| btsim_core::movement_attacks::neighbour(&h, (NORTH + side) % 6).unwrap();
    xy(&step(step("0505".to_string())))
}

#[test]
fn six_sides_with_their_own_table() {
    let m = load(BRUNEL, "Red", 1, "0505");
    assert_eq!(m.locations.keys().map(|s| s.as_str()).collect::<Vec<_>>(), ["Front", "Front Right", "Front Left", "Rear Right", "Rear Left", "Rear"]);
    let v = m.vehicle().unwrap();
    // rolls 2 to 12 on the page's four columns; no turret, so 10 to 12 strike the side attacked
    let column = |side: &str| (2..=12).map(|r| hit(v, r, side).unwrap()).collect::<Vec<_>>();
    use Extra::{Critical as C, Motive as M, None as N};
    let row = |odd: &'static str, own: &'static str, extras: [Extra; 11]| (0..11).map(|i| (if i == 1 { odd } else { own }, extras[i])).collect::<Vec<_>>();
    assert_eq!(column("front"), row("Front Right", "Front", [C, M, M, M, N, N, N, M, N, N, C]));
    assert_eq!(column("rear"), row("Rear Left", "Rear", [C, M, M, M, N, N, N, M, N, N, C]));
    assert_eq!(column("front left"), row("Front", "Front Left", [C, M, M, N, N, N, C, M, N, N, C]));
    assert_eq!(column("rear right"), row("Rear", "Rear Right", [C, M, M, N, N, N, C, M, N, N, C]));
    assert_eq!((motive_side_modifier("rear left"), motive_side_modifier("front right"), motive_side_modifier("rear")), (2, 2, 1));
    for side in ["front", "left", "right", "rear", "rear left"] {
        assert!((spread(v, side).iter().map(|x| x.1).sum::<f64>() - 1.0).abs() < 1e-9, "{side}");
    }
}

#[test]
fn each_hexside_has_its_own_side() {
    let b = battle(vec![load(BRUNEL, "Red", 1, "0505"), load(MANTICORE, "Blue", 1, "0505")]);
    let from = [0, 1, 2, 3, 4, 5].map(two_off);
    let sides = |u| from.iter().map(|&a| ar::attack_side_on(&b, u, a, xy("0505"), NORTH, ar::standing(), ar::standing())).collect::<Vec<_>>();
    assert_eq!(sides(0), ["front", "front right", "rear right", "rear", "rear left", "front left"]);
    assert_eq!(sides(1), ["front", "right", "right", "rear", "left", "left"]);
}

#[test]
fn a_support_vehicle_is_easier_to_hit_and_a_superheavy_tank_is_not() {
    let (truck, tank, small) = (load(BRUNEL, "Red", 1, "0101"), load(GULLTOPPR, "Red", 1, "0101"), load(MANTICORE, "Red", 1, "0101"));
    assert_eq!([&truck, &tank, &small].map(|m| m.height().levels), [2, 2, 1], "both stand two levels tall (TW p.99, TO:AR p.77)");
    assert_eq!([&truck, &tank, &small].map(target_size_modifier), [-1, 0, 0]);
    assert_eq!([&truck, &tank].map(btsim_core::mech_state::large_target_blow), [-1, 0], "2 easier in all for a blow (TW p.110)");
    assert!(!truck.lies_low() && small.lies_low());
    assert!(!truck.can_have_partial_cover(), "never, whatever its height (TW p.102)");
}

#[test]
fn it_fills_its_hex() {
    let units = vec![load(BRUNEL, "Red", 1, "0505"), load(MANTICORE, "Red", 2, "0507"), load(PURIFIER, "Red", 3, "0507"), load(PURIFIER, "Red", 4, "0505"), load(PURIFIER, "Blue", 1, "0507")];
    let mut b = battle(units);
    let full = |b: &mut Battle, u| hex_share::full_labels(b, u).contains(&"0505".to_string());
    assert!(full(&mut b, 1), "a friendly tank");
    assert!(full(&mut b, 2), "a second friendly squad");
    assert!(!full(&mut b, 4), "an enemy squad may come in (TW p.57)");
    assert!(hex_share::closed_or_stop(&mut b, 1).contains(&xy("0505")), "and nobody drives through, friend or not");
    b.units[0] = load(GULLTOPPR, "Red", 1, "0505");
    assert!(!hex_share::closed_or_stop(&mut b, 1).contains(&xy("0505")), "a superheavy tank stacks as any tank (TO:AUE p.190)");
}

#[test]
fn two_squads_ride_a_superheavy_omnivehicle() {
    let mut units = vec![load(GULLTOPPR, "Red", 1, "0505")];
    units.extend((2..=4).map(|n| load(PURIFIER, "Red", n, "0505")));
    let mut b = battle(units);
    b.units[0].vehicle_mut().unwrap().troop_space = 0.0;
    for u in 1..=2 {
        assert_eq!(carriers::room(&b, u, 0), Some(true));
        b.units[u].infantry_mut().unwrap().aboard = Some(carriers::Aboard { carrier: 0, outside: true });
        b.units[0].ridden = Some(false);
    }
    assert_eq!(carriers::riders(&b, 0), [1, 2]);
    assert_eq!(carriers::room(&b, 3, 0), None, "no third");
}

#[test]
fn a_large_support_vehicle_fires_at_many() {
    let mut b = battle(vec![load(BRUNEL, "Red", 1, "0101"), load(GULLTOPPR, "Red", 2, "0102")]);
    split_fire::record(&mut b, 0, 1, &[], 0);
    assert_eq!((split_fire::modifier(&b, 0), split_fire::modifier(&b, 1)), (0, 1));
}

#[test]
fn its_side_weapons_fire_to_that_side() {
    let m = load(DEVASTATOR, "Red", 1, "0505");
    let on = |place: &str| m.crits[place].iter().find_map(|s| if let Slot::Item(i) = s { Some(*i) } else { None }).unwrap();
    let (sponson, gun, gauss, srm) = (on("Front Right"), m.crits["Front Right"].iter().filter_map(|s| if let Slot::Item(i) = s { Some(*i) } else { None }).nth(1).unwrap(), on("Front"), on("Rear"));
    // (through the front corners is still the front arc, TW p.104: straight to a flank is a step through each of its two hexsides)
    let between = |p: i64, q: i64| {
        let step = |h: String, side: i64| btsim_core::movement_attacks::neighbour(&h, (NORTH + side) % 6).unwrap();
        xy(&step(step("0505".to_string(), p), q))
    };
    let bears = |to: (i64, i64)| {
        let key = arcs::key_for(&arcs::arcs_between(xy("0505"), to), NORTH, &arcs::current_action(&m), &arcs::leg_offsets(&m));
        let out = ar::arc_unavailable(&m, &key);
        [sponson, gun, gauss, srm].map(|w| !out.contains(&w))
    };
    assert_eq!(bears(two_off(0)), [true, false, true, false], "dead ahead: the front guns, and the sponson that covers its whole side (TO:AUE p.160)");
    assert_eq!(bears(between(1, 2)), [true, true, false, false], "to the right");
    assert_eq!(bears(two_off(3)), [true, false, false, true], "behind");
    assert_eq!(bears(between(5, 4)), [false; 4], "to the left");
}

#[test]
fn an_infantry_weapon_on_a_hoverbike_fires_as_one_trooper() {
    let b = battle(vec![load(HOVERBIKE, "Red", 1, "0101")]);
    let guns = &b.units[0].vehicle().unwrap().small_arms;
    assert_eq!(guns.len(), 2);
    let w = guns[0].item;
    // range class 3: base range 3 hexes, so 9 is its last (TW p.215); one trooper does 0.84, rounded to 1
    assert!(matches!(infantry_fire::range_mod(&b.units[0], w, 9), Some(Some(_))));
    assert_eq!(infantry_fire::range_mod(&b.units[0], w, 10), Some(None));
    assert_eq!(btsim_core::battle_value::battle_value(&b, 0), 50, "MegaMek's figure");
}

#[test]
fn infantry_gets_on_a_large_support_vehicle_from_the_hex_beside_it() {
    let mut b = battle(vec![load(BRUNEL, "Red", 1, "0505"), load(PURIFIER, "Red", 2, "0504"), load(PURIFIER, "Red", 3, "0503"), load(MANTICORE, "Red", 4, "0705"), load(PURIFIER, "Red", 5, "0704")]);
    for u in [0, 3] {
        b.units[u].vehicle_mut().unwrap().troop_space = 20.0;
    }
    assert_eq!(carriers::may_board(&b, 0).iter().map(|x| x.unit).collect::<Vec<_>>(), [1], "TW p.207");
    assert!(carriers::may_board(&b, 3).is_empty(), "an ordinary tank takes on what stands in its own hex");
    b.board.hexes.get_mut("0504").unwrap().level = 1;
    assert!(carriers::may_board(&b, 0).is_empty(), "only from its own level");
}
