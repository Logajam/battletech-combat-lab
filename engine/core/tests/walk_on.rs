//! Walking onto the board (`move_options::walk_on`; the owner's report of 2026-12-23, a run of fast VTOLs that took longer to play than to watch). A unit may
//! come on by every hex of its edge and every facing; that search is made once for all units of a kind while nothing on the board changes, and the rolls
//! and the route of the move it picks are read from it. These tests hold the kept answer against one worked out afresh.
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::equipment::EquipmentDb;
use btsim_core::fasthash::HashSet;
use btsim_core::hex_geometry::{facing_to_compass, hex_label, State};
use btsim_core::mech_state::{compute_running_mp, ground_limit, Mech};
use btsim_core::move_options::{reduced_options, StateKey};
use btsim_core::pathfinder::{build_movement_table, Search};
use btsim_core::ranged_combat::{path_notes, path_to, Pick};
use btsim_core::unit_kind::parse_unit;

const WARRIOR: &str = include_str!("vehicles/warrior_h7.blk"); // a VTOL, Cruise 9, Flank 14
const MANTICORE: &str = include_str!("vehicles/manticore.blk"); // tracked, 4 / 6

fn load(text: &str, side: &str, n: usize) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some(side.into());
    m.side_name = Some(format!("{side} {n}"));
    m
}

/// 16 x 17, some woods and rough ground, everybody still off it.
fn battle(units: Vec<Mech>) -> (Battle, Vec<String>) {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let mut hexes = serde_json::Map::new();
    for x in 1..=16 {
        for y in 1..=17 {
            let features = match (x * 7 + y * 5) % 11 {
                0 => serde_json::json!({"woods": ["1"], "foliage_elev": ["2"]}),
                1 => serde_json::json!({"rough": ["1"]}),
                _ => serde_json::json!({}),
            };
            hexes.insert(format!("{x:02}{y:02}"), serde_json::json!({"level": (x * y) % 13 / 11, "features": features, "impassable": false}));
        }
    }
    let board = Board::from_json(&serde_json::json!({"width": 16, "height": 17, "hexes": hexes}));
    let edge = (1..=16).map(|x| format!("{x:02}17")).collect();
    (Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(vec![]))), edge)
}

fn pick(s: &StateKey) -> Pick {
    Pick { hex: hex_label(s.0, s.1).unwrap(), facing: facing_to_compass(s.2).unwrap().into(), mode: s.4.into(), fc: s.3, mp_spent: s.5, charge: false, dfa: false, route: None, entry: None, stand: None, on: None }
}

#[test]
fn units_of_a_kind_ask_once_and_each_kind_gets_its_own_answer() {
    let (b, edge) = battle(vec![load(WARRIOR, "Red", 1), load(WARRIOR, "Red", 2), load(MANTICORE, "Red", 3)]);
    let none = HashSet::default();
    let first = reduced_options(&b, 0, &none, None, Some(&edge));
    assert!(first.0.len() > 1000, "a VTOL can go almost anywhere: {}", first.0.len());
    let second = reduced_options(&b, 1, &none, None, Some(&edge));
    assert_eq!(b.walk_on_memo.borrow().len(), 1, "the second VTOL's answer is the first's");
    assert!(first == second);
    let tank = reduced_options(&b, 2, &none, None, Some(&edge));
    assert_eq!(b.walk_on_memo.borrow().len(), 2);
    assert!(tank.0.len() < first.0.len() / 3);
    // a hex left out takes its own ends away and nothing else
    let out: HashSet<(i64, i64)> = [(first.0[0].0, first.0[0].1)].into_iter().collect();
    let fewer = reduced_options(&b, 1, &out, None, Some(&edge)).0;
    assert!(fewer == first.0.iter().filter(|s| !out.contains(&(s.0, s.1))).copied().collect::<Vec<_>>() && fewer.len() < first.0.len());
}

#[test]
fn the_board_or_the_unit_changing_asks_again() {
    let (mut b, edge) = battle(vec![load(WARRIOR, "Red", 1), load(WARRIOR, "Red", 2)]);
    let none = HashSet::default();
    let whole = reduced_options(&b, 0, &none, None, Some(&edge)).0.len();
    b.units[1].vehicle_mut().unwrap().cruise_mp = 3;
    assert!(reduced_options(&b, 1, &none, None, Some(&edge)).0.len() < whole / 2, "a damaged rotor does not get the whole one's answer");
    b.board_changed();
    assert!(b.walk_on_memo.borrow().is_empty());
}

#[test]
fn the_kept_answer_gives_the_rolls_and_the_route_the_search_gives() {
    for text in [WARRIOR, MANTICORE] {
        let (b, edge) = battle(vec![load(text, "Red", 1)]);
        let states = reduced_options(&b, 0, &HashSet::default(), None, Some(&edge)).0;
        for s in states.iter().step_by(states.len() / 40) {
            let p = pick(s);
            let kept = (path_notes(&b, 0, &p, None, Some(&edge)), path_to(&b, 0, &p, None, Some(&edge)));
            let memo = b.walk_on_memo.take();
            let fresh = (path_notes(&b, 0, &p, None, Some(&edge)), path_to(&b, 0, &p, None, Some(&edge)));
            b.walk_on_memo.replace(memo);
            assert!(kept.0 .0.is_some() && kept == fresh, "{s:?}: {kept:?}, afresh {fresh:?}");
            let route = kept.1.expect("a route");
            assert_eq!(route[0].0, "enter");
            assert_eq!((route.last().unwrap().1, route.last().unwrap().2), ((s.0, s.1, s.2), s.5));
        }
    }
}

#[test]
fn one_search_used_for_many_starts_answers_as_a_new_one_each_time() {
    let (b, _) = battle(vec![load(WARRIOR, "Red", 1), load(MANTICORE, "Red", 2)]);
    let blocked: HashSet<(i64, i64)> = [(4, -8), (5, -9)].into_iter().collect();
    for u in 0..2 {
        let m = &b.units[u];
        let (limit, run) = (ground_limit(m), compute_running_mp(m));
        let mut search = Search::new(&b.board, limit, &blocked);
        for (i, start) in [(0, 0, 0), (3, -5, 2), (8, -20, 5), (15, -33, 4), (3, -5, 2)].into_iter().enumerate() {
            // (tables with and without routes in turn: they count PSRs differently for a 'Mech)
            let kept = search.table(start.0, start.1, start.2, run, Some(3), i % 2 == 0).unwrap();
            let new = build_movement_table(start.0, start.1, start.2, run, Some(&b.board), Some(3), limit, i % 2 == 0, &blocked).unwrap();
            assert!(kept.iter().count() > 5);
            assert!(kept.iter().eq(new.iter()), "{start:?}");
            let states: Vec<State> = kept.iter().map(|(s, _)| s).collect();
            assert!(states.iter().all(|s| kept.get(s) == new.get(s) && kept.get(s).is_some()));
            assert!(kept.get(&(start.0, start.1 + 1, start.2)).is_none(), "between two hexes is no hex");
        }
    }
}
