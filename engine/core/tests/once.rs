//! WORKED OUT ONCE (the owner's rule of 2026-12-23, CLAUDE.md): the reach of every waiting unit, the hexes a jump can come down in, and the route a person
//! is drawing are kept while nothing they rest on changes. These tests hold what is kept against the same question asked afresh.
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::combat::build_jump_states;
use btsim_core::config::Config;
use btsim_core::drawn_route::{chain_back, entry_chains, finish_back, finish_entry, reach_back, Onward, UnitWalk};
use btsim_core::equipment::EquipmentDb;
use btsim_core::hex_geometry::{hex_label, parse_hex_label};
use btsim_core::los::hex_distance;
use btsim_core::mech_state::Mech;
use btsim_core::move_options::possible_ends;
use btsim_core::unit_kind::parse_unit;

const WARRIOR: &str = include_str!("vehicles/warrior_h7.blk"); // a VTOL, Cruise 9, Flank 14
const MANTICORE: &str = include_str!("vehicles/manticore.blk"); // tracked, 4 / 6

fn load(text: &str, side: &str, n: usize) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some(side.into());
    m.side_name = Some(format!("{side} {n}"));
    m
}

/// 16 x 17, some rough ground and low hills; `high`: with woods and a few hills nothing gets over.
fn battle(units: Vec<Mech>, high: bool) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let mut hexes = serde_json::Map::new();
    for x in 1..=16 {
        for y in 1..=17 {
            let features = match (x * 7 + y * 5) % 11 {
                0 if high => serde_json::json!({"woods": ["1"], "foliage_elev": ["2"]}),
                1 => serde_json::json!({"rough": ["1"]}),
                _ => serde_json::json!({}),
            };
            let level = if high && (x + 2 * y) % 13 == 0 { 9 } else { (x * y) % 13 / 11 };
            hexes.insert(format!("{x:02}{y:02}"), serde_json::json!({"level": level, "features": features, "impassable": false}));
        }
    }
    let board = Board::from_json(&serde_json::json!({"width": 16, "height": 17, "hexes": hexes}));
    Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(vec![])))
}

#[test]
fn every_waiting_unit_s_reach_is_kept_however_many_wait() {
    let mut b = battle((0..24).map(|n| load(MANTICORE, if n % 2 == 0 { "Red" } else { "Blue" }, n)).collect(), true);
    for u in 0..24 {
        b.units[u].hex = Some(format!("{:02}{:02}", 1 + u % 12, 2 + u / 12 * 8));
        b.units[u].facing = "N".into();
    }
    let first: Vec<_> = (0..24).map(|u| possible_ends(&b, u)).collect();
    let kept: Vec<_> = b.reach_memo.borrow().iter().map(|(_, r)| r.clone()).collect();
    assert_eq!(kept.len(), 24);
    let second: Vec<_> = (0..24).map(|u| possible_ends(&b, u)).collect();
    assert!(first == second);
    assert!(b.reach_memo.borrow().iter().zip(&kept).all(|((_, now), then)| std::sync::Arc::ptr_eq(now, then)), "nobody's was worked out again");
    b.units[3].facing = "S".into();
    assert!(possible_ends(&b, 3) != first[3], "one that has turned is asked again");
}

#[test]
fn a_jump_looks_at_the_hexes_in_reach_and_finds_them_all_in_the_map_s_order() {
    let b = battle(vec![], true);
    let all: Vec<(i64, i64)> = b.board.hexes.keys().map(|l| parse_hex_label(l).unwrap()).collect();
    for from in ["0101", "1601", "0117", "0809", "1617", "0716"] {
        let at = parse_hex_label(from).unwrap();
        for mp in [1, 3, 6, 40] {
            let near: Vec<_> = b.board.near(at.0, at.1, mp).into_iter().map(|(h, _)| h).filter(|h| hex_distance(at, *h) <= mp).collect();
            assert_eq!(near, all.iter().copied().filter(|h| hex_distance(at, *h) <= mp).collect::<Vec<_>>(), "{from}, {mp} MP");
            let landed = build_jump_states(&b.board, at.0, at.1, mp).unwrap();
            assert!(landed.iter().all(|(s, n)| hex_distance(at, (s.0, s.1)) == *n && (1..=mp).contains(n)));
            let order: Vec<usize> = landed.keys().map(|s| all.iter().position(|h| *h == (s.0, s.1)).unwrap()).collect();
            assert!(order.is_sorted());
            assert!(landed.len() < near.len() * 6, "a level 9 hill is too high for a jump of {mp}, or the start itself is left out");
            assert!(*b.jump_states(at.0, at.1, mp) == landed && *b.jump_states(at.0, at.1, mp) == landed);
        }
    }
}

#[test]
fn a_route_drawn_tap_by_tap_is_the_route_drawn_at_once() {
    for (text, most) in [(WARRIOR, 24), (MANTICORE, 16)] {
        let mut b = battle(vec![load(text, "Red", 1)], false);
        let mut reached = 0;
        let edge: Vec<String> = (1..=16).map(|x| format!("{x:02}17")).collect();
        let p = |l: &str| parse_hex_label(l).unwrap();
        // taps: a waypoint more each time, the last one taken back, another in its place, and the first one moved
        let taps = [vec![p("0715")], vec![p("0715"), p("0814")], vec![p("0715"), p("0814"), p("0814")], vec![p("0715")], vec![p("0715"), p("0614")], vec![p("0914")]];
        for off in [true, false] {
            b.units[0].hex = (!off).then(|| "0817".into());
            b.units[0].facing = "N".into();
            for backs in [vec![], vec![false, true, false]] {
                for way in &taps {
                    let ask = |b: &Battle| -> Result<String, String> {
                        if off {
                            let chains = entry_chains(b, 0, &edge, way, &backs)?;
                            // the searches the starts share find what each finds by itself
                            let mut onward = Onward::after(b, &chains, true);
                            for (uw, c) in chains.iter().take(40) {
                                let shared: Vec<_> = onward.ends(b, uw, c, &|_, _, _| true).into_iter().map(|e| (e.state, e.mode, e.mp, e.path)).collect();
                                let alone: Vec<_> = reach_back(b, uw, c, true).into_iter().map(|e| (e.state, e.mode, e.mp, e.path)).collect();
                                assert!(shared == alone);
                            }
                            let done = finish_entry(b, 0, &edge, way, &backs, false, chains[0].1.facing, "").map(|d| (d.pick, d.psrs, d.hazard));
                            Ok(format!("{chains:?} {done:?}"))
                        } else {
                            let c = chain_back(b, &UnitWalk::of(b, 0).unwrap(), way, &backs)?;
                            let done = finish_back(b, 0, way, &backs, false, c.facing, "").map(|d| (d.pick, d.psrs, d.hazard));
                            Ok(format!("{c:?} {done:?}"))
                        }
                    };
                    let kept = ask(&b);
                    reached += kept.is_ok() as usize;
                    assert!(b.drawing.borrow().is_some());
                    let drawing = b.drawing.take();
                    assert!(kept == ask(&b), "{} {:?}", off, way.iter().map(|h| hex_label(h.0, h.1)).collect::<Vec<_>>());
                    b.drawing.replace(drawing);
                }
            }
        }
        assert!(reached >= most, "{reached} of 24 routes");
        b.board_changed();
        assert!(b.drawing.borrow().is_none());
    }
}
