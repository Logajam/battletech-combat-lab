//! Hydra keeps the range when it can (core/src/hydra_range.rs; the owner, 2026-12-23: VTOLs with "both range and speed vs the tanks ... should just
//! be sitting out of range sniping at them").
use btsim_core::battle::Battle;
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::dice::PcgDice;
use btsim_core::equipment::EquipmentDb;
use btsim_core::gladiator_bots::GladiatorBots;
use btsim_core::hydra;
use btsim_core::hydra_range::{could_do, standoff, typical_turn};
use btsim_core::mech_state::Mech;
use btsim_core::orchestrator::{play_on, start_battle};
use btsim_core::scenario::{MemoryFiles, Scenario, SetupPaths};
use btsim_core::unit_kind::parse_unit;
use serde_json::json;
use std::path::PathBuf;

const WARRIOR: &str = include_str!("vehicles/warrior_h7.blk"); // a VTOL, 9 / 14; here with a PPC in place of its guns
const DEMOLISHER: &str = include_str!("vehicles/demolisher2.blk"); // slow, two big short-ranged guns
const SALADIN: &str = include_str!("vehicles/saladin.blk"); // fast, an AC/20
const MANTICORE: &str = include_str!("vehicles/manticore.blk"); // as slow as the Demolisher, with a PPC

fn sniper() -> String {
    WARRIOR.replace("SRM 4\nAutocannon/2", "PPC")
}

fn load(text: &str, team: &str, n: usize, hex: &str, facing: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    (m.team, m.side_name, m.hex, m.facing) = (Some(team.into()), Some(format!("{team} {n}")), Some(hex.into()), facing.into());
    (m.gunnery, m.piloting) = (4, 5);
    m.bot = if team == "Red" { "hydra".into() } else { "princess".into() };
    m
}

const WIDE: i64 = 32;
const HIGH: i64 = 34;

/// Open ground two maps by two, Red along the top and Blue along the bottom.
fn battle(red: &[&str], blue: &[&str], keep: bool, seed: u64) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    config["HYDRA_KEEP_RANGE"] = serde_json::json!(keep);
    let mut hexes = serde_json::Map::new();
    for x in 1..=WIDE {
        for y in 1..=HIGH {
            hexes.insert(format!("{x:02}{y:02}"), serde_json::json!({"level": 0, "features": {}, "impassable": false}));
        }
    }
    let mut board = Board::from_json(&serde_json::json!({"width": WIDE, "height": HIGH, "hexes": hexes}));
    btsim_core::terrain_rules::prepare_board(&mut board, true, false).unwrap();
    let side = |units: &[&str], team: &str, row: i64, facing: &str| -> Vec<Mech> { units.iter().enumerate().map(|(i, t)| load(t, team, i + 1, &format!("{:02}{:02}", 10 + 4 * i, row), facing)).collect() };
    let mut units = side(red, "Red", 3, "S");
    units.extend(side(blue, "Blue", 25, "N"));
    Battle::new(Config::from_json(&config), board, units, Box::new(PcgDice::new(seed)))
}

#[test]
fn the_faster_unit_with_the_longer_gun_holds_the_range_and_nobody_else_does() {
    let s = sniper();
    let mut b = battle(&[&s, SALADIN], &[DEMOLISHER, &s], true, 1);
    let (vtol, hover, tank, other_vtol) = (0, 1, 2, 3);
    let over_tank = standoff(&mut b, vtol, tank);
    assert_eq!(over_tank.hold, 1.0, "{over_tank:?}");
    assert!(over_tank.keeps > 0.1 && over_tank.keeps < 1.0, "it gives up its best shots out there: {over_tank:?}");
    assert_eq!(standoff(&mut b, tank, vtol).hold, 0.0, "the tank is slow");
    assert_eq!(standoff(&mut b, hover, tank).hold, 0.0, "fast, but its gun reaches no further");
    assert_eq!(standoff(&mut b, vtol, other_vtol).hold, 0.0, "neither is faster");
}

#[test]
fn a_side_is_measured_by_the_turn_it_can_keep_only_if_all_of_it_can() {
    let s = sniper();
    let turn = |red: &[&str], blue: &[&str]| {
        let mut b = battle(red, blue, true, 1);
        let (mine, theirs) = hydra::ledger(&mut b, 0);
        let guns = |side: &[hydra::Entry]| side.iter().map(|e| e.guns).sum::<f64>();
        (typical_turn(&mut b, &mine, &theirs), guns(&mine), guns(&theirs))
    };
    let (kept, mine, theirs) = turn(&[&s, &s, &s], &[DEMOLISHER, DEMOLISHER]);
    let (dealt, met) = kept.expect("three snipers in the air against two slow tanks");
    assert!(dealt < mine && dealt > 0.0 && met < 0.2 * theirs, "dealt {dealt} of {mine}, met {met} of {theirs}");
    assert!(turn(&[&s, &s, MANTICORE], &[DEMOLISHER, DEMOLISHER]).0.is_none(), "the tank among them would be left to take the fire");
    assert!(turn(&[DEMOLISHER, DEMOLISHER], &[&s, &s]).0.is_none(), "the slow side does not choose the range");
    // even sides: the sums are the same, and a last bit of rounding between them must not read as keeping the range
    for (n, m) in (1..=5).flat_map(|n| (1..=5).map(move |m| (n, m))) {
        assert!(turn(&vec![MANTICORE; n], &vec![MANTICORE; m]).0.is_none(), "{n} v {m} of the same tank");
    }
}

#[test]
fn an_enemy_still_to_move_is_feared_as_far_as_it_can_come() {
    let s = sniper();
    let mut b = battle(&[&s], &[DEMOLISHER], true, 1);
    let reach = btsim_core::move_select::max_range(&mut b, 1) + btsim_core::hydra_range::fastest(&b, 1);
    let hurt = could_do(&mut b, 1, 0, [(1, 3), (reach, 3), (reach + 1, 3)].into_iter());
    assert!(hurt[0] >= hurt[1] && hurt[1] >= 0.0 && hurt[2] == 0.0, "{hurt:?} at 1, {reach} and {} hexes", reach + 1);
    assert!(could_do(&mut b, 1, 0, [(reach - 6, 0)].into_iter())[0] > 0.0);
}

/// Eight turns of three flying snipers against five Demolishers (more than the play-out's usual three answers, so the wary part is played too) on
/// two maps of grass and desert: (what the VTOLs lost, what the tanks lost), over a few seeds. Built the way the website builds a battle, so the units are fitted out in full.
fn eight_turns(keep: bool) -> (f64, f64) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap_or_else(|_| panic!("{p} missing"));
    let boards = ["16x17_Grassland_1.board", "16x17_Desert_Hills.board"];
    let mut files: std::collections::HashMap<String, String> = boards.iter().map(|f| (f.to_string(), read(&format!("data/{f}")))).collect();
    files.insert("sniper.blk".into(), sniper());
    files.insert("demolisher2.blk".into(), DEMOLISHER.into());
    let mut paths = SetupPaths::at(&root);
    paths.memory = Some(MemoryFiles { defaults: read("engine/defaults/config.json"), files });
    let side = |n: usize, team: &str, unit: &str, bot: &str| vec![json!({"team": team, "mtf": unit, "gunnery": 4, "piloting": 5, "bot": bot}); n];
    let forces: Vec<_> = side(3, "Red", "sniper.blk", "hydra").into_iter().chain(side(5, "Blue", "demolisher2.blk", "princess")).collect();
    let mut settings = json!({"FORCES": forces, "VEHICLES": true, "HYDRA_KEEP_RANGE": keep, "STITCH_MAPS": true, "STITCH_BOARDS": boards, "STITCH_GRID_COLS": 2, "STITCH_GRID_ROWS": 1});
    if !keep {
        // "without" is Hydra as it was before the range rule: the exchange as it stands (2027-01-01, HYDRA_BASE) also keeps VTOLs out of the tanks' reach
        settings["HYDRA_BASE"] = json!("best");
    }
    let scenario = Scenario::from_settings(&settings, &paths).unwrap();
    let hp = |b: &Battle, team: &str| b.units.iter().filter(|m| m.team.as_deref() == Some(team)).map(|m| btsim_core::attack_resolution::total_hp(m).f()).sum::<f64>();
    let (mut lost, mut dealt) = (0.0, 0.0);
    for seed in 1..=12 {
        let mut b = scenario.battle(Box::new(PcgDice::new(seed)));
        let before = (hp(&b, "Red"), hp(&b, "Blue"));
        let mut marks = |_: &mut Battle, _: i64, _: &str| {};
        let mut play = start_battle(&mut b, 8, &mut marks);
        play_on(&mut b, &mut GladiatorBots, &mut play, &mut marks);
        lost += before.0 - hp(&b, "Red");
        dealt += before.1 - hp(&b, "Blue");
    }
    (lost, dealt)
}

#[test]
fn snipers_in_the_air_hurt_the_tanks_and_are_hardly_hurt() {
    let (kept, went_in) = (eight_turns(true), eight_turns(false));
    println!("(VTOLs lost, tanks lost): keeping the range {kept:?}, without {went_in:?}");
    assert!(kept.1 > 0.5 * went_in.1, "it still fights: {kept:?}");
    assert!(kept.0 < 0.75 * went_in.0, "keeping the range {kept:?}, without {went_in:?}");
}
