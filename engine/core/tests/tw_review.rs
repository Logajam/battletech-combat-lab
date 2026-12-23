//! What the rule-by-rule review of Total Warfare found wrong or missing (INTEGRATION__CHANGE_RECORD.md, CR-UNIT-TYPES). The expectations are worked out by
//! hand from the pages named at each.
use btsim_core::anti_mech::{self, Assault};
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::electronics;
use btsim_core::equipment::EquipmentDb;
use btsim_core::flight::may_land_on;
use btsim_core::mech_state::Mech;
use btsim_core::move_attacks::{pose_of, MoverIndex};
use btsim_core::unit_kind::{parse_unit, Motive};
use btsim_core::{dfa, domino, physical};

const MANTICORE: &str = include_str!("vehicles/manticore.blk"); // tracked, 60 tons
const VEDETTE: &str = include_str!("vehicles/vedette.blk"); // tracked, 50 tons
const PHOENIX: &str = include_str!("vehicles/phoenix_hawk_lam.mtf"); // a 'Mech of 50 tons, both hands
const UNDINE: &str = include_str!("vehicles/undine.blk"); // suits with UMUs
const GOLEM: &str = include_str!("vehicles/golem_rock.blk"); // suits
const PLATOON: &str = include_str!("vehicles/law_platoon.blk");

fn load(text: &str, side: &str, hex: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some(side.into());
    m.side_name = Some(format!("{side} {hex}"));
    m.hex = Some(hex.into());
    m.facing = "S".into();
    (m.gunnery, m.piloting) = (4, 5);
    m
}

/// Clear ground, but water 2 deep in column 01 and a hill 3 high in 0505. `dice`: ('r', 0, a 2D6 total) or ('p', faces, a die).
fn battle(units: Vec<Mech>, dice: Vec<(char, i64, i64)>) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let mut hexes = serde_json::Map::new();
    for x in 1..=9 {
        for y in 1..=9 {
            let hex = match (x, y) {
                (1, _) => serde_json::json!({"level": -2, "surface_level": 0, "depth": 2, "features": {"water": ["2"]}, "impassable": false}),
                (5, 5) => serde_json::json!({"level": 3, "features": {}, "impassable": false}),
                _ => serde_json::json!({"level": 0, "features": {}, "impassable": false}),
            };
            hexes.insert(format!("{x:02}{y:02}"), hex);
        }
    }
    let board = Board::from_json(&serde_json::json!({"width": 9, "height": 9, "hexes": hexes}));
    Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(dice)))
}

fn charges(b: &Battle, mover: usize, target: usize) -> usize {
    MoverIndex::new(b, mover, None, &mut Default::default()).charge_states(b, &pose_of(b, target)).len()
}

/// TW p.148.
#[test]
fn a_mech_does_not_charge_a_vehicle_but_a_vehicle_charges_both() {
    let b = battle(vec![load(PHOENIX, "Red", "0303"), load(MANTICORE, "Blue", "0306"), load(VEDETTE, "Red", "0309")], vec![]);
    assert_eq!(charges(&b, 0, 1), 0);
    assert!(charges(&b, 2, 1) > 0);
    assert!(charges(&b, 1, 0) > 0);
}

/// TW pp.149-150: a tank is one level tall and takes the blow on its Front column.
#[test]
fn a_death_from_above_on_a_tank() {
    let b = battle(vec![load(PHOENIX, "Red", "0303"), load(MANTICORE, "Blue", "0306")], vec![]);
    assert_eq!((pose_of(&b, 1).height, pose_of(&b, 0).height), (1, 2));
    assert_eq!(dfa::table_and_side(false, true, "rear"), ("standard", "front"));
    assert_eq!(dfa::table_and_side(false, false, "left"), ("punch", "left"));
    assert_eq!(dfa::table_and_side(true, false, "left"), ("standard", "rear"));
}

/// TW p.152: whoever drops into a hex of infantry does not strike it; a tank there is struck at on 7.
#[test]
fn nothing_falls_on_infantry() {
    let mut b = battle(vec![load(PHOENIX, "Red", "0505"), load(PLATOON, "Blue", "0506")], vec![]);
    assert!(!domino::displace_into_occupied(&mut b, 0, "0506", 3, 3, "pushed"));
    assert_eq!(b.units[0].hex.as_deref(), Some("0506"));
    assert_eq!(b.units[1].hex.as_deref(), Some("0506"), "they share it");
    let mut b = battle(vec![load(PLATOON, "Red", "0505"), load(MANTICORE, "Blue", "0506")], vec![]);
    assert!(!domino::displace_into_occupied(&mut b, 0, "0506", 3, 3, "pushed"), "nor does infantry fall on anyone");
}

/// TW p.55: a WiGE on water stands on clear ground, however shallow.
#[test]
fn a_wige_sets_down_on_shallows() {
    let hex = |depth: i64| {
        let b = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {"0101": {"level": 0, "depth": depth, "features": {"water": [depth.to_string()]}, "impassable": false}}}));
        b.hexes["0101"].clone()
    };
    for depth in 0..=2 {
        assert!(may_land_on(&hex(depth), Motive::Wige, Default::default()), "depth {depth}");
        assert!(!may_land_on(&hex(depth), Motive::Vtol, Default::default()), "depth {depth}");
    }
}

/// TW p.222: a swarm drowns with its 'Mech, but not suits that swim.
#[test]
fn a_swarm_with_umus_lives_under_water() {
    for (text, lives) in [(UNDINE, true), (GOLEM, false)] {
        let mut b = battle(vec![load(PHOENIX, "Red", "0105"), load(text, "Blue", "0105")], vec![]);
        b.units[1].infantry_mut().unwrap().swarming = Some((0, 1));
        anti_mech::ride(&mut b);
        assert_eq!(b.is_destroyed(1), !lives, "{}", b.units[1].chassis);
    }
}

/// TW p.151: 50 tons / 3 = 17 to infantry in the hex, by itself; then a Piloting roll or the damage of a fall. One fist at a tank, at +2.
#[test]
fn a_prone_mech_and_what_shares_its_hex() {
    let mut b = battle(vec![load(PHOENIX, "Red", "0303"), load(GOLEM, "Blue", "0303"), load(MANTICORE, "Blue", "0303"), load(PHOENIX, "Blue", "0304")], vec![]);
    assert!(!physical::attack_options(&mut b, 0, 1, None).contains_key("thrash"), "not standing");
    b.units[0].prone = true;
    let o = physical::attack_options(&mut b, 0, 1, None);
    assert_eq!(o.len(), 1);
    assert_eq!(o["thrash"][0].damage.f(), 17.0);
    assert_eq!(physical::base_tn_for(&b, 0, 1) + o["thrash"][0].mod_, 2, "it cannot miss");
    b.units[0].prone = false;
    b.units[0].prone = true;
    let o = physical::attack_options(&mut b, 0, 2, None);
    assert_eq!((o.len(), o["prone punch"].len()), (1, 2), "either fist, one of them");
    assert_eq!((o["prone punch"][0].damage.f(), o["prone punch"][0].mod_), (5.0, 1), "a punch is -1 (Core p.77), prone +2");
    assert!(physical::attack_options(&mut b, 0, 3, None).is_empty(), "nothing at a 'Mech (Core p.77)");
    b.units[0].locations.get_mut("Left Arm").unwrap().destroyed = true;
    assert!(physical::attack_options(&mut b, 0, 2, None).is_empty(), "no arm to prop it up");
}

/// TW pp.151, 216: a thrash is left out of the division by ten: a trooper a point, twice as many in the open.
#[test]
fn a_thrash_takes_a_trooper_a_point() {
    let mut b = battle(vec![load(PHOENIX, "Red", "0303"), load(PLATOON, "Blue", "0303")], vec![]);
    let men = |b: &Battle| btsim_core::infantry::alive(&b.units[1]);
    let before = men(&b);
    btsim_core::infantry_fire::frenzied(&mut b, 1, 4, "thrash");
    let kit = b.units[1].infantry().unwrap().divisor; // (its armor divides that: TW p.216, TO:AUE p.129)
    assert_eq!(before - men(&b), (8.0 / kit).ceil() as i64);
}

/// TW pp.142, 220: TAG cannot designate infantry, and infantry that has used its own makes no leg attack that turn.
#[test]
fn tag_and_infantry() {
    let mut b = battle(vec![load(PHOENIX, "Red", "0304"), load(PLATOON, "Blue", "0304")], vec![]);
    b.units[1].infantry_mut().unwrap().anti_mech = true; // (trained for it)
    assert!(anti_mech::number(&b, 1, 0, Assault::Swarm).is_some());
    let any = 0;
    b.units[1].items[any].name = "Light TAG".into();
    b.units[1].weapons_fired_this_turn = Some([any].into_iter().collect());
    assert!(anti_mech::number(&b, 1, 0, Assault::Swarm).is_none());
}

/// TW p.139: a tank that rests for a turn sheds its iNarc pods, not a Narc beacon.
#[test]
fn a_resting_tank_sheds_its_inarc_pods() {
    let mut b = battle(vec![load(MANTICORE, "Red", "0303"), load(VEDETTE, "Blue", "0306")], vec![]);
    let owner = b.units[1].side_name.clone().unwrap();
    for kind in ["haywire", "homing"] {
        electronics::attach_pod(&mut b.units[0], "Front", &owner, kind);
    }
    b.units[0].move_mode = "Walk".into();
    electronics::shed_pods(&mut b, 0);
    assert_eq!(b.units[0].narc_pods.len(), 2, "it moved");
    b.units[0].move_mode = "Stand Still".into();
    electronics::shed_pods(&mut b, 0);
    assert_eq!(b.units[0].narc_pods.iter().map(|p| p.kind.as_str()).collect::<Vec<_>>(), ["homing"], "a beacon of a unit without an iNarc launcher stays");
}
