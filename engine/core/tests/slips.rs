//! What the bots think a sideslip may cost (slips.rs; TW pp.67-68), held against what the engine then does to the unit.
use btsim_core::attack_resolution::total_hp;
use btsim_core::battle::Battle;
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::dice::PcgDice;
use btsim_core::equipment::EquipmentDb;
use btsim_core::hex_geometry::parse_hex_label;
use btsim_core::mech_state::Mech;
use btsim_core::move_options::{prepare_options, reduced_options};
use btsim_core::move_select::effective_hp;
use btsim_core::unit_kind::parse_unit;
use btsim_core::{drawn_route, ranged_combat, slips, vehicle_move};

const WARRIOR: &str = include_str!("vehicles/warrior_h7.blk"); // a VTOL of 21 tons
const SALADIN: &str = include_str!("vehicles/saladin.blk"); // a hovercraft of 35 tons
const SWALLOW: &str = include_str!("vehicles/swallow.blk"); // a WiGE
const MANTICORE: &str = include_str!("vehicles/manticore.blk"); // tracked

fn load(text: &str, side: &str, hex: &str, facing: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    (m.team, m.side_name, m.hex, m.facing) = (Some(side.into()), Some(side.into()), Some(hex.into()), facing.into());
    (m.gunnery, m.piloting) = (4, 5);
    m
}

const SIZE: i64 = 9;

/// Clear ground with a wood in 0403, a hill two levels high in 0605, a tower of 4 levels in 0307 and a pit two deep in 0707.
fn battle(text: &str, hex: &str, facing: &str, more: serde_json::Value) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    for (k, v) in more.as_object().unwrap() {
        config[k] = v.clone();
    }
    let mut hexes = serde_json::Map::new();
    for x in 1..=SIZE {
        for y in 1..=SIZE {
            let (level, features) = match (x, y) {
                (4, 3) => (0, serde_json::json!({"woods": ["2"], "foliage_elev": ["2"]})),
                (6, 5) => (2, serde_json::json!({})),
                (3, 7) => (0, serde_json::json!({"building": ["3"], "bldg_cf": ["90"], "bldg_elev": ["4"]})),
                (7, 7) => (-2, serde_json::json!({})),
                _ => (0, serde_json::json!({})),
            };
            hexes.insert(format!("{x:02}{y:02}"), serde_json::json!({"level": level, "features": features, "impassable": false}));
        }
    }
    let mut board = Board::from_json(&serde_json::json!({"width": SIZE, "height": SIZE, "hexes": hexes}));
    btsim_core::terrain_rules::prepare_board(&mut board, true, false).unwrap();
    Battle::new(Config::from_json(&config), board, vec![load(text, "Red", hex, facing), load(MANTICORE, "Blue", "0909", "N")], Box::new(PcgDice::new(7)))
}

/// Every roll of the dice, played: the loss the engine makes of it, weighed by its odds, and in how many of them it was destroyed.
fn played(b: &mut Battle, fresh: &Mech, dir: i64, moved: i64) -> (f64, i64) {
    let (life, hp) = (effective_hp(b, 0), total_hp(fresh).f());
    let (mut loss, mut dead) = (0.0, 0);
    for roll in 2..=12i64 {
        let ways = 6 - (7 - roll).abs();
        let far = (fresh.piloting - roll).clamp(0, moved - 1);
        if far == 0 {
            continue;
        }
        b.units[0] = fresh.clone();
        vehicle_move::sideslip(b, 0, dir, far, moved);
        let m = &b.units[0];
        let cost = if m.destroyed { life } else { hp - total_hp(m).f() + if m.vehicle().unwrap().motive_gone { life / 2.0 } else { 0.0 } };
        dead += if m.destroyed { ways } else { 0 };
        loss += cost * ways as f64 / 36.0;
    }
    (loss, dead)
}

fn each_turn(text: &str, level: Option<i64>, mut check: impl FnMut(&str, f64, f64, i64)) {
    let mut b = battle(text, "0101", "N", serde_json::json!({}));
    if let Some(l) = level {
        let f = b.units[0].vehicle_mut().unwrap().flight.as_mut().unwrap();
        (f.at, f.plan) = (Some(l), Some(l));
    }
    let start = b.units[0].clone();
    for (x, y) in (1..=SIZE).flat_map(|x| (1..=SIZE).map(move |y| (x, y))) {
        let hex = format!("{x:02}{y:02}");
        if ["0403", "0307", "0909", "0605", "0707"].contains(&hex.as_str()) {
            continue;
        }
        for (dir, moved) in (0..6).flat_map(|d| [2, 4, 7].map(|m| (d, m))) {
            let mut fresh = start.clone();
            fresh.hex = Some(hex.clone());
            b.units[0] = fresh.clone();
            let limit = slips::ground_limit(&b, 0);
            let price = slips::price(&b.board, &limit, &limit.slips.unwrap(), parse_hex_label(&hex).unwrap(), dir, moved);
            let (loss, dead) = played(&mut b, &fresh, dir, moved);
            check(&format!("{hex} heading {dir} after {moved}"), price, loss, dead);
        }
    }
}

/// Above everything only the map's edge ends it, and the price is exact. At treetop level so do the wood, the hill and the tower: the price calls every
/// such crash the end, and one in forty is not.
#[test]
fn a_helicopter_that_slips_off_the_map_or_into_something_loses_all_it_has() {
    for (level, least) in [(None, 100), (Some(2), 150)] {
        let (mut priced, mut real, mut turns) = (0.0, 0.0, 0);
        each_turn(WARRIOR, level, |at, price, loss, _| {
            assert_eq!(price > 0.0, loss > 0.0, "{at}: priced {price}, the dice make it {loss}");
            assert!(level.is_some() || (price - loss).abs() < 0.1, "{at}: priced {price}, the dice make it {loss}"); // (its life is a whole number in the price)
            (priced, real, turns) = (priced + price, real + loss, turns + i64::from(price > 0.0));
        });
        assert!(turns > least, "{turns} turns at a price");
        assert!((priced / real - 1.0).abs() < 0.04, "priced {priced} in all, the dice make it {real}");
    }
}

/// Off the map is the end of a hovercraft; a hill, a wall and a drop are a knock, and a hard one may be the end too (TW pp.63, 151); in the wood it is
/// stuck for good.
#[test]
fn a_hovercraft_lives_through_most_of_it() {
    let (mut lost, mut hurt, mut priced, mut real) = (0, 0, 0.0, 0.0);
    each_turn(SALADIN, None, |at, price, loss, dead| {
        assert_eq!(price > 0.0, loss > 0.0, "{at}: priced {price}, the dice make it {loss}");
        assert!((price - loss).abs() < 3.5, "{at}: priced {price}, the dice make it {loss}");
        (priced, real) = (priced + price, real + loss);
        (lost, hurt) = (lost + i64::from(dead > 0), hurt + i64::from(dead == 0 && price > 0.0));
    });
    assert!(lost > 50 && hurt > 20, "{lost} {hurt}");
    assert!((priced / real - 1.0).abs() < 0.04, "priced {priced} in all, the dice make it {real}");
}

/// A WiGE crashes in woods and at a wall (TW pp.55, 68).
#[test]
fn a_wige_pays_wherever_something_happens_to_it() {
    each_turn(SWALLOW, None, |at, price, loss, dead| {
        assert_eq!(price > 0.0, loss > 0.0, "{at}: priced {price}, the dice make it {loss}");
        assert!(dead == 0 || price > 0.0, "{at}");
    });
}

/// The price of a Flank move is that of the very route the walk will follow, and the search found a way round the risk where there is one: from the middle
/// of the map, going on after five hexes, and coming onto the map.
#[test]
fn a_move_is_priced_by_the_route_it_walks() {
    let edge: Vec<String> = (1..=SIZE).map(|x| format!("{x:02}01")).collect();
    for (behind, enters) in [(0, false), (5, false), (0, true)] {
        let mut b = battle(WARRIOR, "0504", "N", serde_json::json!({}));
        let (mut left, mut on) = (None, None);
        if behind > 0 {
            b.units[0].move_fc = behind;
            b.stand_walk = Some((0, -1));
            left = Some(9);
        }
        if enters {
            b.units[0].hex = None;
            on = Some(&edge[..]);
        }
        let limit = slips::ground_limit(&b, 0);
        let risk = limit.slips.unwrap();
        let (options, notes) = reduced_options(&b, 0, &Default::default(), left, on);
        let (mut some, mut free) = (0, 0);
        for o in prepare_options(&b, 0, &options).iter().filter(|o| o.mode == "Run").step_by(if enters { 17 } else { 1 }) {
            let path = ranged_combat::path_to(&b, 0, &o.pick(), left, on).unwrap();
            let (mut at, mut heading, mut moved) = (parse_hex_label("0504").unwrap(), 0, behind);
            let (mut turned, mut cost): (Option<i64>, f64) = (None, 0.0);
            for (step, (x, y, f), _) in path {
                if step == "turn" {
                    turned = turned.or((moved >= 2).then_some(heading));
                } else {
                    cost += turned.take().map_or(0.0, |dir| slips::price(&b.board, &limit, &risk, at, dir, moved));
                    (at, moved) = ((x, y), moved + 1);
                }
                heading = f;
            }
            assert_eq!(notes.slip(&o.key()).unwrap(), cost, "{:?}", o);
            (some, free) = (some + i64::from(cost > 0.0), free + i64::from(cost == 0.0));
        }
        assert!(some > 0 && free > some / 3, "{some} at a price, {free} free ({behind}, {enters})");
    }
}

/// What a search counts for a Flank move is what the walk will ask: a roll for every turn that risks a slip, whether the move is fresh, goes on after a
/// slip, or comes onto the map (TW p.67). The walk is skipped where no roll is counted, so one that is missing here is never made. For bots that price a
/// slip and for those that do not, and for a route drawn by hand.
#[test]
fn every_risky_turn_is_counted() {
    let edge: Vec<String> = (1..=SIZE).map(|x| format!("{x:02}01")).collect();
    let xy = |h: &str| parse_hex_label(h).unwrap();
    for (text, bot) in [WARRIOR, SALADIN, SWALLOW].iter().flat_map(|t| ["princess", "hydra"].map(|b| (*t, b))) {
        for (behind, enters) in [(0, false), (1, false), (5, false), (0, true)] {
            let mut b = battle(text, "0504", "N", serde_json::json!({}));
            b.units[0].bot = bot.into();
            let (mut left, mut on) = (None, None);
            if behind > 0 {
                b.units[0].move_fc = behind;
                b.stand_walk = Some((0, -1));
                left = Some(6);
            }
            if enters {
                b.units[0].hex = None;
                on = Some(&edge[..]);
            }
            let limit = b.ground_limit(0);
            let start = (!enters).then(|| (xy("0504").0, xy("0504").1, 0));
            let (options, notes) = reduced_options(&b, 0, &Default::default(), left, on);
            let (mut rolled, mut early) = (0, 0);
            for o in prepare_options(&b, 0, &options).iter().filter(|o| o.mode == "Run").step_by(if enters { 41 } else { 1 }) {
                let path = ranged_combat::path_to(&b, 0, &o.pick(), left, on).unwrap();
                let rolls = vehicle_move::rolls_on(&b.board, limit, start, &path);
                // (over several ways onto the map the count is the fewest, and a bot that prices its slips may take one with more rolls and less to lose)
                let counted = if enters && bot == "hydra" { |n: i64| n.min(1) } else { |n: i64| n };
                assert_eq!(notes.psrs(&o.key()).map(counted), Some(counted(rolls)), "{bot}, {behind} hexes behind, enters {enters}: {o:?} by {path:?}");
                assert_eq!(ranged_combat::path_notes(&b, 0, &o.pick(), left, on).0.map(counted), Some(counted(rolls)), "{o:?}");
                rolled += i64::from(rolls > 0);
                early += i64::from(rolls > vehicle_move::rolls_on(&b.board, btsim_core::terrain_rules::GroundLimit { behind: 0, ..limit }, start, &path));
            }
            assert!(rolled > 0, "{bot}, {behind} behind, enters {enters}");
            assert!((early > 0) == (behind > 0 || enters) || enters, "{early} turns that only the hexes behind make risky ({behind}, {enters})");
            // the same for a route a person draws, two waypoints with a turn between them
            for (via, to) in if enters { [("0503", "0605"), ("0303", "0305")] } else { [("0502", "0702"), ("0403", "0203")] } {
                for facing in 0..6 {
                    let (via, to) = ([xy(via), xy(to)], facing);
                    let got = match (left, on) {
                        (_, Some(edge)) => drawn_route::finish_entry(&b, 0, edge, &via, &[], false, to, ""),
                        (Some(left), _) => drawn_route::finish_stand(&b, 0, left, &via, &[], false, to, ""),
                        _ => drawn_route::finish(&b, 0, &via, to, ""),
                    };
                    let Ok(d) = got else { continue };
                    let path = drawn_route::route_path(&b, 0, &d.pick).unwrap();
                    let rolls = if d.pick.mode == "Run" { vehicle_move::rolls_on(&b.board, limit, start, &path) } else { 0 };
                    assert_eq!(d.psrs, rolls, "drawn, {behind} behind, enters {enters}: {path:?}");
                    assert_eq!(drawn_route::route_gate(&b, 0, &d.pick).unwrap().0, rolls);
                    let card = btsim_core::play_session::route_rolls(&b, 0, &path, d.pick.mode == "Run");
                    assert_eq!(card.len() as i64, rolls, "what the confirmation card lists: {card:?}");
                    assert!(card.iter().all(|r| r["cause"] == "sideslip" && r["tn"] == 5), "{card:?}");
                    assert!(behind == 0 || path[0].0 == "turn" || path[0].1 .2 == 0, "it goes on the way it faces: {path:?}");
                }
            }
        }
    }
}

/// The hexes of a slip count for the target movement modifier (TW p.67), and the bot knows it when it plans the rest of the move.
#[test]
fn a_slip_leaves_its_hexes_behind_the_unit() {
    let mut b = battle(WARRIOR, "0504", "N", serde_json::json!({}));
    let at = parse_hex_label("0504").unwrap();
    let tmm = |b: &Battle| prepare_options(b, 0, &[(at.0, at.1, 0, 0, "Run", 0)])[0].tmm;
    let still = tmm(&b);
    b.units[0].move_fc = 7;
    b.stand_walk = Some((0, -1));
    assert_eq!(tmm(&b), still + 3);
}

/// Duke is its author's, Princess and CASPAR have MegaMek's way; the setting may be a team's own.
#[test]
fn who_counts_slips() {
    let b = battle(WARRIOR, "0504", "N", serde_json::json!({}));
    let counts = |more: serde_json::Value, bot: &str| {
        let mut b = battle(WARRIOR, "0504", "N", more);
        b.units[0].bot = bot.into();
        slips::ground_limit(&b, 0).slips.is_some()
    };
    assert!(slips::ground_limit(&b, 1).slips.is_none(), "a tank does not slip");
    for bot in ["gladiator", "hydra"] {
        assert!(counts(serde_json::json!({}), bot), "{bot}");
        assert!(!counts(serde_json::json!({"BOTS_COUNT_SLIPS": false}), bot), "{bot}");
        assert!(!counts(serde_json::json!({"TEAM_SETTINGS": {"Red": {"BOTS_COUNT_SLIPS": false}}}), bot), "{bot}");
    }
    for bot in ["duke", "princess", "caspar", "bttt"] {
        assert!(!counts(serde_json::json!({}), bot), "{bot}");
    }
}
