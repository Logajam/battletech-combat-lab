//! Three bugs from the backlog, fixed 2026-12-24 (the owner: "bugs in the backlog that need to be corrected").
use btsim_core::attack_resolution::{self as ar, prepare_declaration, Prep};
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::equipment::EquipmentDb;
use btsim_core::fire_modes::Planner;
use btsim_core::mech_state::Mech;
use btsim_core::move_attacks::MoverIndex;
use btsim_core::move_options::PathNotes;
use btsim_core::unit_kind::parse_unit;
use btsim_core::weapon_selection::select_weapons_to_fire;
use std::collections::HashSet;

const SALADIN: &str = include_str!("vehicles/saladin.blk"); // a hovercraft, Cruise 8

fn load(text: &str, side: &str, n: usize, hex: &str, facing: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some(side.into());
    m.side_name = Some(format!("{side} {n}"));
    m.hex = Some(hex.into());
    m.facing = facing.into();
    m
}

/// Two hovercraft on 16 x 17 of level, clear ground.
fn battle(a: &str, t: &str) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let mut hexes = serde_json::Map::new();
    for x in 1..=16 {
        for y in 1..=17 {
            hexes.insert(format!("{x:02}{y:02}"), serde_json::json!({"level": 0, "features": {}, "impassable": false}));
        }
    }
    let board = Board::from_json(&serde_json::json!({"width": 16, "height": 17, "hexes": hexes}));
    let units = vec![load(SALADIN, "Red", 1, a, "N"), load(SALADIN, "Blue", 1, t, "S")];
    Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(vec![])))
}

/// A hit stabilizer adds the movement of the move being tried (TW p.195); a planner serves many moves. Saved prices must follow it.
#[test]
fn a_kept_price_follows_the_move_being_tried() {
    let mut b = battle("0812", "0808");
    let locations: Vec<String> = b.units[0].locations.keys().cloned().collect();
    b.units[0].vehicle_mut().unwrap().stabilizers = locations;
    let adjust = std::rc::Rc::new(ar::tn_adjuster(&b, 0, 1, None, 0));
    let mut kept = Planner::new_shared(0, 1, adjust.clone(), 0.0);
    let ask = |b: &mut Battle, p: &mut Planner, mode: &str| {
        b.units[0].move_mode = mode.into();
        let held: HashSet<usize, btsim_core::fasthash::FxBuild> = Default::default();
        let got = select_weapons_to_fire(b, 0, 4, 7, 0, 30, 10, 0, 0, Some(&*adjust), &held, Some(p)).1;
        got
    };
    let walking = ask(&mut b, &mut kept, "Walk");
    let running = ask(&mut b, &mut kept, "Run");
    let fresh = ask(&mut b, &mut Planner::new_shared(0, 1, adjust.clone(), 0.0), "Run");
    assert!(walking > running, "the test unit's damage does not depend on the move: {walking} {running}");
    assert_eq!(running.to_bits(), fresh.to_bits());
}

/// Core p.46 and p.78: a move with a step back in it is a walk, so the walking MP pay for the step into the target's hex too.
#[test]
fn a_charge_run_up_to_backwards_is_a_walk() {
    let walk = 8;
    let mut backed = 0;
    for target in (1..=16).flat_map(|x| (1..=17).map(move |y| format!("{x:02}{y:02}"))).filter(|h| h != "0805") {
        let mut b = battle("0805", &target);
        b.units[1].moved_this_turn = true;
        let index = MoverIndex::new(&b, 0, None, &mut PathNotes::default());
        let pose = btsim_core::move_attacks::pose_of(&b, 1);
        for pick in index.charge_states(&b, &pose) {
            // (a few forward charges have no route found at all, before and after this fix: not this test's question)
            let Some(route) = btsim_core::ranged_combat::path_to(&b, 0, &pick, None, None) else { continue };
            if route.iter().any(|step| step.0 == "backward") {
                backed += 1;
                assert!(pick.mp_spent <= walk, "{} MP with a step back in it: {:?}", pick.mp_spent, route);
            }
        }
    }
    assert!(backed > 0, "no charge here backs up, so the test proves nothing");
}

/// Core p.117: with nobody awake there is no attack, in a battle of 'Mechs as much as any other.
#[test]
fn an_unconscious_crew_declares_no_attack() {
    let mut b = battle("0812", "0808");
    assert!(matches!(prepare_declaration(&mut b, 0, 1, true), Prep::Ready(_)));
    for crew in b.units[0].crew.values_mut() {
        crew.unconscious = true;
    }
    assert!(matches!(prepare_declaration(&mut b, 0, 1, true), Prep::Done));
    assert!(btsim_core::hex_attack::prepare(&mut b, 0, "0808", true).is_err());
}

/// CR-MINE-START: a move that starts on a hex of its own closed list is searched from there all the same. Hydra weighs a flyer's end over a
/// minefield and asks where it could go next turn while this turn's closed (mined) hexes are still on the unit.
#[test]
fn a_units_own_hex_is_never_closed_to_it() {
    let b = battle("0805", "0812");
    let closed: btsim_core::fasthash::HashSet<(i64, i64)> = [btsim_core::hex_geometry::state_from_label("0805", "N").map(|s| (s.0, s.1)).unwrap()].into_iter().collect();
    let limit = btsim_core::slips::ground_limit(&b, 0);
    let table = btsim_core::pathfinder::build_movement_table(closed.iter().next().unwrap().0, closed.iter().next().unwrap().1, 0, 4, Some(&b.board), None, limit, false, &closed);
    assert!(table.is_ok(), "{:?}", table.err());
}

/// A unit walking on says which way it faces as it comes onto the board (the pages drew it in its off-board facing until its last hex).
#[test]
fn an_entry_step_carries_its_facing() {
    let text = btsim_core::step_walk::route_text(&[("enter", (1, -1, 3), 1), ("forward", (1, -2, 3), 2)], 0);
    let codes: Vec<&str> = text.split(' ').map(|e| e.split('/').nth(1).unwrap()).collect();
    assert_eq!(codes, ["E3", "F"]);
}
