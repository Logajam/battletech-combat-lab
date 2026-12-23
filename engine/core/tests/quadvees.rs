//! QuadVees (IO pp.133-134). The expectations are worked out by hand from the pages.
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::convert::{self, Form};
use btsim_core::equipment::{EquipmentDb, Slot};
use btsim_core::mech_state::{compute_jump_mp, compute_running_mp, compute_walk_mp, ground_limit, Mech};
use btsim_core::terrain_rules::step_cost;
use btsim_core::unit_kind::parse_unit;
use btsim_core::water;

const CYLLAROS: &str = include_str!("vehicles/cyllaros.mtf"); // tracks, walks 5
const NOTOS: &str = include_str!("vehicles/notos_a.mtf"); // wheels, walks 5

fn load(text: &str, side: &str, hex: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some(side.into());
    m.side_name = Some(format!("{side} 1"));
    m.hex = Some(hex.into());
    m.facing = "S".into();
    m.turn_number = 3;
    m
}

/// Open ground, but light woods in 0302, heavy woods in 0303, rough in 0304, water 1 deep in 0305 and 2 deep in 0306.
fn battle(units: Vec<Mech>, dice: Vec<i64>) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let mut hexes = serde_json::Map::new();
    for x in 1..=9 {
        for y in 1..=9 {
            let hex = match (x, y) {
                (3, 2) => serde_json::json!({"level": 0, "features": {"woods": ["1"]}, "impassable": false}),
                (3, 3) => serde_json::json!({"level": 0, "features": {"woods": ["2"]}, "impassable": false}),
                (3, 4) => serde_json::json!({"level": 0, "features": {"rough": ["1"]}, "impassable": false}),
                (3, 5) | (3, 6) => serde_json::json!({"level": 4 - y, "surface_level": 0, "depth": y - 4, "features": {"water": [(y - 4).to_string()]}, "impassable": false}),
                _ => serde_json::json!({"level": 0, "features": {}, "impassable": false}),
            };
            hexes.insert(format!("{x:02}{y:02}"), hex);
        }
    }
    let board = Board::from_json(&serde_json::json!({"width": 9, "height": 9, "hexes": hexes}));
    Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(dice.into_iter().map(|sum| ('r', 0, sum)).collect())))
}

fn on_tracks(mut m: Mech) -> Mech {
    m.shift.as_mut().unwrap().form = Form::Vehicle;
    m
}

/// Crosses off one critical slot of a location by its name.
fn lose(b: &mut Battle, loc: &str, name: &str) {
    let m = &b.units[0];
    let at = m.crits[loc].iter().position(|s| match s { Slot::Item(id) => m.items[*id].name == name, Slot::Name(n) => n == name }).unwrap_or_else(|| panic!("no {name} in {loc}"));
    btsim_core::damage_resolution::destroy_slot_quietly(b, 0, loc, at);
}

#[test]
fn wheels_give_one_more_cruise_mp_and_nothing_jumps() {
    for (text, walk, run, cruise, flank) in [(CYLLAROS, 5, 8, 5, 8), (NOTOS, 5, 8, 6, 9)] {
        let m = load(text, "Red", "0505");
        assert_eq!((compute_walk_mp(&m), compute_running_mp(&m)), (walk, run));
        let v = on_tracks(m);
        assert_eq!((compute_walk_mp(&v), compute_running_mp(&v), compute_jump_mp(&v)), (cruise, flank, 0));
    }
}

#[test]
fn the_change_is_paid_from_the_mp_of_the_form_it_began_in() {
    let mut b = battle(vec![load(NOTOS, "Red", "0505")], vec![]);
    assert!(convert::may_change(&b, 0));
    assert_eq!(convert::cost(&b.units[0]), 2);
    convert::change(&mut b, 0);
    let m = &b.units[0];
    assert!(convert::rolls(m) && convert::changing(m));
    assert_eq!((compute_walk_mp(m), compute_running_mp(m)), (5, 8), "the turn's MP are still the 'Mech's, not 6 and 9");
    assert_eq!(convert::first_cost(m), 2);
    assert_eq!(convert::firing_modifier(m), 3);
    assert!(!convert::may_change(&b, 0), "once a turn");
    convert::end_move(&mut b, 0);
    assert_eq!((b.units[0].move_mode.as_str(), b.units[0].mp_spent), ("Walk", 2), "a change without a step is a move");
    b.units[0].turn_number += 1;
    let m = &b.units[0];
    assert_eq!((compute_walk_mp(m), convert::firing_modifier(m), convert::first_cost(m)), (6, 0, 0), "from the next turn on its own MP and no penalty");
}

#[test]
fn hits_to_its_legs_make_the_change_dearer_but_not_the_cruise() {
    let mut b = battle(vec![load(CYLLAROS, "Red", "0505")], vec![]);
    lose(&mut b, "Front Left Leg", "Foot Actuator");
    lose(&mut b, "Rear Left Leg", "Conversion Gear");
    assert_eq!(convert::cost(&b.units[0]), 4, "2, and 1 for each of the two");
    b.units[0].shift.as_mut().unwrap().form = Form::Vehicle;
    assert_eq!(compute_walk_mp(&b.units[0]), 5, "an actuator does not slow the tracks (IO p.133)");
    lose(&mut b, "Front Right Leg", "Tracks");
    assert_eq!((convert::cost(&b.units[0]), compute_walk_mp(&b.units[0])), (5, 3), "a track lost: a quarter of its MP, 5 - 1.25 rounded down");
}

#[test]
fn it_drives_by_its_tracks_or_wheels_and_wades() {
    let go = |text: &str, to: &str| {
        let b = battle(vec![on_tracks(load(text, "Red", "0205"))], vec![]);
        step_cost(b.board.hexes.get("0205"), &b.board.hexes[to], ground_limit(&b.units[0]), false)
    };
    assert_eq!(go(CYLLAROS, "0302"), Some(2), "tracks take light woods");
    assert_eq!(go(NOTOS, "0302"), None, "wheels do not");
    assert_eq!(go(CYLLAROS, "0303"), None, "no vehicle drives into heavy woods");
    assert_eq!(go(CYLLAROS, "0304"), Some(2));
    assert_eq!(go(NOTOS, "0304"), None, "nor wheels into rough");
    // Depth 1 at a 'Mech's price (IO p.133): 1 and 1 more; and a vehicle's 2 MP for the level down (TW p.52). Two levels at once are too many for it.
    for text in [CYLLAROS, NOTOS] {
        assert_eq!((go(text, "0305"), go(text, "0306")), (Some(4), None));
    }
}

#[test]
fn one_level_tall_and_no_falls() {
    let mut b = battle(vec![load(CYLLAROS, "Red", "0305")], vec![]);
    assert_eq!((b.units[0].height().levels, b.units[0].height().standing), (2, true));
    assert_ne!(water::state(&b, 0), water::SUBMERGED);
    b.units[0].shift.as_mut().unwrap().form = Form::Vehicle;
    let m = &b.units[0];
    assert_eq!((m.height().levels, m.height().standing), (1, false), "IO p.134");
    assert_eq!(water::state(&b, 0), water::SUBMERGED, "Depth 1 covers it");
    assert!(!m.can_fall() && !m.can_punch_kick() && !m.can_have_partial_cover());
}

#[test]
fn its_torso_turns_all_the_way_round() {
    let mut m = load(CYLLAROS, "Red", "0505");
    let far = |m: &Mech| convert::twists(m).into_iter().map(i64::abs).max().unwrap();
    assert_eq!(far(&m), 3);
    m.gyro_hits = 1;
    assert_eq!(far(&m), 2);
    m.gyro_hits = 2;
    assert_eq!(far(&m), 1);
    assert_eq!(compute_walk_mp(&m), 0, "as a 'Mech it stays where it is");
    assert_eq!(compute_walk_mp(&on_tracks(m)), 5, "its tracks need no gyro");
}

#[test]
fn two_warriors_do_each_others_work() {
    let mut b = battle(vec![load(CYLLAROS, "Red", "0505")], vec![]);
    assert_eq!(convert::free_targets(&b.units[0]), 2, "three primary targets (IO p.133)");
    assert!(!convert::cockpit_slot_hit(&mut b, 0, 3), "the gunner's seat: the pilot fights on");
    let m = &b.units[0];
    assert_eq!((convert::gunner_modifier(m), convert::pilot_modifier(m), convert::free_targets(m)), (2, 0, 0));
    assert!(!b.is_destroyed(0));
    assert!(convert::cockpit_slot_hit(&mut b, 0, 2), "and the pilot's: nobody is left");
    assert!(b.is_destroyed(0));
}

#[test]
fn a_saved_battle_keeps_its_form() {
    let mut b = battle(vec![load(NOTOS, "Red", "0505")], vec![]);
    convert::change(&mut b, 0);
    b.units[0].shift.as_mut().unwrap().gunner_hits = 2;
    let back = Mech::from_json(&b.units[0].to_json(&|u| u.to_string()), &|n| n.parse().unwrap());
    assert_eq!(back.shift, b.units[0].shift);
    assert!(back.shift.is_some());
}

#[test]
fn a_plain_quad_has_no_second_form() {
    let text = CYLLAROS.replace("QuadVee", "Quad");
    let m = parse_unit(EquipmentDb::shared(), &text, &mut String::new()).unwrap();
    assert!(m.shift.is_none());
    assert!(m.to_json(&|u| u.to_string()).get("shift").is_none(), "nor a word of it in its save");
}
