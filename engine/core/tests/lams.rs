//! Land-Air 'Mechs (IO pp.105-114; Turn Modes: TO:AR pp.23-24). The expectations are worked out by hand from the pages.
use btsim_core::airmech::{self, Turn};
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::battle_value::battle_value;
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::convert::{self, Form, Shift};
use btsim_core::equipment::{EquipmentDb, Slot};
use btsim_core::hex_geometry::{hex_label, state_from_label};
use btsim_core::mech_state::{self, compute_jump_mp, compute_running_mp, compute_walk_mp, ground_limit, Mech};
use btsim_core::pathfinder::build_movement_table;
use btsim_core::unit_kind::parse_unit;

const PHOENIX: &str = include_str!("vehicles/phoenix_hawk_lam.mtf"); // Standard, 50 tons, walks 5, jumps 5
const STINGER: &str = include_str!("vehicles/stinger_lam.mtf"); // Standard, 30 tons, walks 6, jumps 6
const SHADOW: &str = include_str!("vehicles/shadow_hawk_lam_x2.mtf"); // Bimodal, 55 tons, walks 4, jumps 4

fn load(text: &str, side: &str, hex: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some(side.into());
    m.side_name = Some(format!("{side} 1"));
    m.hex = Some(hex.into());
    m.facing = "S".into();
    m.turn_number = 3;
    (m.gunnery, m.piloting) = (4, 5);
    m.shift.as_mut().unwrap().wing.as_mut().unwrap().other_piloting = 3;
    m
}

/// Open ground, 9 by 20, but water 1 deep in 0310 and a hill 4 high in 0512.
fn battle(units: Vec<Mech>, dice: Vec<i64>) -> Battle {
    taped(units, dice.into_iter().map(|sum| ('r', 0, sum)).collect())
}

fn taped(units: Vec<Mech>, dice: Vec<(char, i64, i64)>) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let mut hexes = serde_json::Map::new();
    for x in 1..=9 {
        for y in 1..=20 {
            let hex = match (x, y) {
                (3, 10) => serde_json::json!({"level": -1, "surface_level": 0, "depth": 1, "features": {"water": ["1"]}, "impassable": false}),
                (5, 12) => serde_json::json!({"level": 4, "features": {}, "impassable": false}),
                _ => serde_json::json!({"level": 0, "features": {}, "impassable": false}),
            };
            hexes.insert(format!("{x:02}{y:02}"), hex);
        }
    }
    let board = Board::from_json(&serde_json::json!({"width": 9, "height": 20, "hexes": hexes}));
    Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(dice)))
}

fn airmech(mut m: Mech) -> Mech {
    m.shift.as_mut().unwrap().form = Form::Air;
    m
}

/// An AirMech in the air at the start of its move.
fn in_the_air(m: Mech, dice: Vec<i64>) -> Battle {
    aloft_with(m, dice.into_iter().map(|sum| ('r', 0, sum)).collect())
}

fn aloft_with(m: Mech, dice: Vec<(char, i64, i64)>) -> Battle {
    let mut b = taped(vec![airmech(m)], dice);
    b.units[0].shift.as_mut().unwrap().wing.as_mut().unwrap().flies = true;
    airmech::set_level(&mut b, 0, Some(1));
    b
}

fn moved(b: &mut Battle, mode: &str, mp: i64, hexes: i64) {
    let m = &mut b.units[0];
    (m.move_mode, m.mp_spent, m.move_fc) = (mode.into(), mp, hexes);
    airmech::start_move(b, 0, mp);
}

fn num(n: &btsim_core::pyfmt::Num) -> f64 {
    match n {
        btsim_core::pyfmt::Num::I(i) => *i as f64,
        btsim_core::pyfmt::Num::F(f) => *f,
    }
}

fn lose(b: &mut Battle, loc: &str, name: &str) {
    let m = &b.units[0];
    let at = m.crits[loc].iter().enumerate().position(|(i, s)| !m.destroyed_slot_info.contains_key(&(loc.to_string(), i)) && match s { Slot::Item(id) => m.items[*id].name == name, Slot::Name(n) => n == name });
    let at = at.unwrap_or_else(|| panic!("no {name} in {loc}"));
    btsim_core::damage_resolution::destroy_slot_quietly(b, 0, loc, at);
}

#[test]
fn battle_values_are_megameks() {
    for (text, bv) in [(PHOENIX, 1555), (STINGER, 1073), (SHADOW, 994)] {
        let b = battle(vec![load(text, "Red", "0505")], vec![]);
        assert_eq!(battle_value(&b, 0), bv);
    }
}

#[test]
fn mp_in_each_mode() {
    let mps = |m: &Mech| (compute_walk_mp(m), compute_running_mp(m), compute_jump_mp(m));
    let m = load(PHOENIX, "Red", "0505");
    assert_eq!(mps(&m), (5, 8, 5));
    let m = airmech(m);
    assert_eq!(mps(&m), (2, 3, 0), "a third of 5 up, and half as much again up; no jumps");
    let b = in_the_air(load(PHOENIX, "Red", "0505"), vec![]);
    assert_eq!(mps(&b.units[0]), (15, 23, 0), "three for each Jumping MP, and half as much again up");
}

#[test]
fn a_lost_jet_costs_one_cruising_mp_and_a_lost_side_torso_all() {
    let mut b = in_the_air(load(STINGER, "Red", "0505"), vec![]);
    assert_eq!(airmech::cruise(&b.units[0]), 18);
    let loc = b.units[0].crits.iter().find(|(_, s)| s.iter().any(|s| matches!(s, Slot::Item(id) if b.units[0].items[*id].name.contains("Jump Jet")))).unwrap().0.clone();
    let at = b.units[0].crits[&loc].iter().position(|s| matches!(s, Slot::Item(id) if b.units[0].items[*id].name.contains("Jump Jet"))).unwrap();
    btsim_core::damage_resolution::destroy_slot_quietly(&mut b, 0, &loc, at);
    assert_eq!(airmech::cruise(&b.units[0]), 17);
    b.units[0].locations.get_mut("Left Torso").unwrap().destroyed = true;
    assert_eq!(airmech::cruise(&b.units[0]), 0);
}

#[test]
fn a_change_halves_the_mp_and_is_done_at_the_end_of_the_move() {
    let mut b = battle(vec![load(PHOENIX, "Red", "0505")], vec![]);
    assert!(airmech::may_change(&b, 0));
    airmech::begin_change(&mut b, 0);
    let m = &b.units[0];
    assert_eq!((compute_walk_mp(m), compute_running_mp(m), compute_jump_mp(m), convert::firing_modifier(m)), (2, 4, 0, 3), "half of 5 and of 8, down; +3 to its fire");
    assert!(!airmech::air(m), "not yet");
    airmech::end_move(&mut b, 0);
    assert!(airmech::air(&b.units[0]) && airmech::aloft(&b.units[0]).is_none());
    assert_eq!(convert::firing_modifier(&b.units[0]), 3, "for the whole turn");
}

#[test]
fn what_keeps_it_from_changing() {
    for (loc, name, may) in [("Left Arm", "Hand Actuator", true), ("Left Arm", "Lower Arm Actuator", false), ("Right Arm", "Shoulder", false), ("Left Leg", "Hip", true)] {
        let mut b = battle(vec![load(PHOENIX, "Red", "0505")], vec![]);
        lose(&mut b, loc, name);
        assert_eq!(airmech::may_change(&b, 0), may, "{name}");
    }
    let mut b = battle(vec![load(PHOENIX, "Red", "0505")], vec![]);
    b.units[0].gyro_hits = 1;
    assert!(!airmech::may_change(&b, 0), "a gyro hit");
    assert!(!airmech::may_change(&battle(vec![load(PHOENIX, "Red", "0310")], vec![]), 0), "in water");
    assert!(!airmech::may_change(&battle(vec![load(SHADOW, "Red", "0505")], vec![]), 0), "a Bimodal LAM has no AirMech mode");
}

#[test]
fn the_skill_in_the_air_is_the_aerospace_one() {
    let mut b = in_the_air(load(PHOENIX, "Red", "0505"), vec![]);
    assert_eq!(b.units[0].piloting, 3);
    airmech::set_level(&mut b, 0, Some(1));
    assert_eq!(b.units[0].piloting, 3, "still in the air: no second exchange");
    airmech::set_level(&mut b, 0, None);
    assert_eq!(b.units[0].piloting, 5);
}

#[test]
fn five_hexes_keep_it_up_and_fewer_bring_it_down() {
    let mut b = in_the_air(load(PHOENIX, "Red", "0505"), vec![]);
    moved(&mut b, "Walk", 10, 5);
    airmech::end_move(&mut b, 0);
    let m = &b.units[0];
    assert_eq!((airmech::aloft(m), m.movement_heat, airmech::flew(m)), (Some(1), 3, true), "10 MP / 3 = 3.3");
    let mut b = in_the_air(load(PHOENIX, "Red", "0505"), vec![]);
    moved(&mut b, "Run", 20, 4);
    airmech::end_move(&mut b, 0);
    let m = &b.units[0];
    assert_eq!((airmech::aloft(m), m.movement_heat, airmech::flew(m)), (None, 7, true), "20 MP / 3 = 6.7; it lands for nothing");
    assert_eq!((airmech::attacker_modifier(m, "Walk"), airmech::attacker_modifier(m, "Run")), (Some(3), Some(4)), "on the ground again, but it flew this turn");
    assert_eq!((mech_state::target_size_modifier(m), m.can_punch_kick()), (1, false));
    b.units[0].turn_number += 1;
    let m = &b.units[0];
    assert_eq!((airmech::flew(m), mech_state::target_size_modifier(m)), (false, 0), "not in the next");
}

#[test]
fn it_hovers_over_water_for_five_mp() {
    let mut b = in_the_air(load(PHOENIX, "Red", "0310"), vec![]);
    moved(&mut b, "Walk", 3, 2);
    airmech::end_move(&mut b, 0);
    let m = &b.units[0];
    assert_eq!((airmech::aloft(m), m.mp_spent, m.movement_heat), (Some(1), 8, 3), "3 + 5 MP; 8 / 3 = 2.7");
}

#[test]
fn a_damaged_leg_makes_the_landing_a_roll() {
    // a hip: +2 (1 and 1 for the actuator it is), the foot +1; aerospace piloting 3
    for (dice, crashes) in [(7, false), (5, true)] {
        // (the fall: its side on 1D6, two groups of damage, the pilot)
        let mut b = aloft_with(load(PHOENIX, "Red", "0505"), vec![('r', 0, dice), ('p', 6, 3), ('r', 0, 7), ('r', 0, 7), ('r', 0, 11)]);
        lose(&mut b, "Left Leg", "Foot Actuator");
        lose(&mut b, "Left Leg", "Hip");
        b.units[0].shift.as_mut().unwrap().wing.as_mut().unwrap().turning = true; // it must come down
        moved(&mut b, "Walk", 3, 0);
        airmech::end_move(&mut b, 0);
        assert_eq!((airmech::aloft(&b.units[0]), b.units[0].prone), (None, crashes), "3 + 3 = 6, a {dice}");
    }
}

#[test]
fn turn_modes_and_failed_maneuvers() {
    let b = in_the_air(load(PHOENIX, "Red", "0505"), vec![]);
    assert_eq!([4, 5, 14, 15, 23].map(|mp| airmech::turn_mode(&b.units[0], mp)), [0, 1, 2, 3, 4], "MP / 5");
    let b = in_the_air(load(STINGER, "Red", "0505"), vec![]);
    assert_eq!([5, 14, 27].map(|mp| airmech::turn_mode(&b.units[0], mp)), [0, 1, 4], "one less for a light 'Mech");
    // aerospace piloting 3, a move of 15 MP (mode 3), one straight hex: 3 + 2 = 5
    let turn = |dice: Vec<i64>, straight: i64| airmech::turn_roll(&mut in_the_air(load(PHOENIX, "Red", "0505"), dice), 0, straight, 15, 8, "0505");
    assert_eq!(turn(vec![], 3), Turn::Made, "no roll");
    assert_eq!(turn(vec![5], 1), Turn::Made);
    // a 3 misses by 2
    assert_eq!(turn(vec![3, 5], 1), Turn::Failed, "5 + 2 = 7");
    assert_eq!(turn(vec![3, 7], 1), Turn::Over(false), "9");
    assert_eq!(turn(vec![3, 8], 1), Turn::Over(true), "10");
    assert_eq!(turn(vec![3, 10], 1), Turn::Skids(2), "12: as many hexes as it missed by");
}

#[test]
fn the_search_flies_straight_before_it_turns() {
    let b = in_the_air(load(PHOENIX, "Red", "0501"), vec![]);
    let m = &b.units[0];
    let (x, y, f) = state_from_label("0501", "S").unwrap();
    let t = build_movement_table(x, y, f, compute_running_mp(m), Some(&b.board), None, ground_limit(m), false, &Default::default()).unwrap();
    // facing S, Flank 23 MP: turn mode 4. The first turn is made in 0505, after four hexes, not before.
    for ((x, y, facing), col) in t.iter() {
        if facing != f {
            assert!(col.iter().all(|e| e.fc >= 4), "{} facing {facing}", hex_label(x, y).unwrap());
        }
    }
    let there = |hex: &str| t.get(&state_from_label(hex, "SE").unwrap()).is_some() || t.get(&state_from_label(hex, "S").unwrap()).is_some();
    assert!(t.get(&state_from_label("0505", "SE").unwrap()).is_some() && there("0511"));
    assert!(!there("0512"), "the hill is more than one level up");
}

#[test]
fn one_level_tall_no_twist_and_cooler() {
    let b = in_the_air(load(PHOENIX, "Red", "0505"), vec![]);
    let m = &b.units[0];
    assert_eq!((m.height().levels, m.airborne()), (1, Some(1)));
    assert_eq!(btsim_core::arcs::twist_offsets(m), vec![0]);
    assert_eq!(mech_state::partial_wing_heat_bonus(m), 3);
    assert_eq!(mech_state::partial_wing_heat_bonus(&load(PHOENIX, "Red", "0505")), 0);
}

#[test]
fn a_crash_is_a_fall_from_its_elevation_and_a_slide() {
    // 50 tons: 5 x (1 + 1) = 10, as two groups; then it slides half the 6 hexes it flew: 3 hexes at half of 5 each, 7.5, 8 up
    let mut b = aloft_with(load(PHOENIX, "Red", "0503"), vec![('p', 6, 3), ('r', 0, 7), ('r', 0, 8), ('r', 0, 11), ('r', 0, 7), ('r', 0, 8)]);
    moved(&mut b, "Walk", 6, 6);
    let hp = |b: &Battle| b.units[0].locations.values().map(|l| num(&l.armor) + l.rear_armor.as_ref().map_or(0.0, num)).sum::<f64>();
    let before = hp(&b);
    airmech::crash(&mut b, 0, "a test", 1);
    let m = &b.units[0];
    assert_eq!((airmech::aloft(m), m.prone, m.piloting), (None, true, 5));
    assert_eq!(before - hp(&b), 18.0);
}

#[test]
fn a_saved_lam_comes_back_whole() {
    let b = in_the_air(load(PHOENIX, "Red", "0505"), vec![]);
    let s = b.units[0].shift.clone().unwrap();
    assert_eq!(Shift::from_json(&s.to_json()), *s);
}

/// With no room ahead its first turn comes before its turn mode is done, and is a roll (TO:AR p.23): the search counts it, or the walk would be skipped.
#[test]
fn a_turn_with_no_room_ahead_is_a_roll_the_search_counts() {
    let mut b = in_the_air(load(PHOENIX, "Red", "0519"), vec![]);
    b.units[0].shift.as_mut().unwrap().wing.as_mut().unwrap().boxed_in = true;
    let m = &b.units[0];
    let (x, y, f) = state_from_label("0519", "S").unwrap();
    let t = build_movement_table(x, y, f, compute_running_mp(m), Some(&b.board), None, ground_limit(m), false, &Default::default()).unwrap();
    let mut turned = 0;
    for ((_, _, facing), col) in t.iter().filter(|(s, _)| s.2 != f) {
        turned += col.len();
        assert!(col.iter().all(|e| e.always >= 1), "facing {facing}");
    }
    assert!(turned > 0);
}
