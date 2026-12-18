//! Passive buildings (the owner, 2026-10-21: "Can't be entered. Blocks LOS. Can be jumped onto").
//! A live game on the 2x2 board ModCan11 / City (Skyscraper) over Scrapyard (Lava) / ModCan03 (2026-12-18) had a Crusader and a Hussar
//! walk on along the Scrapyard's row of 5-level buildings and shoot from the roof. Cause: a roof let a walk-on in because the one
//! `terrain_rules::step_cost(None, ..)` call served both a unit PLACED at the start (a roof is allowed, RULES_REVIEW F31) and a unit
//! WALKING onto the board (it is not: the Python had a line for it that the 2026-10-21 deployment change turned off for both).
use std::fs;
use std::path::PathBuf;

use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::{stitch_boards, Board};
use btsim_core::config::Config;
use btsim_core::equipment::EquipmentDb;
use btsim_core::hex_geometry::{hex_label, parse_hex_label};
use btsim_core::los::{has_los, mech_height};
use btsim_core::move_options::{movement_options, PathNotes};
use btsim_core::mtf_parser::parse_mtf;
use btsim_core::terrain_rules::prepare_board;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn unzip_p(zip: &str, name: &str) -> String {
    let out = std::process::Command::new("unzip").args(["-p", root().join(zip).to_str().unwrap(), name]).output().unwrap();
    assert!(out.status.success(), "{name} is not in {zip}");
    String::from_utf8_lossy(&out.stdout).to_string()
}

/// The reported board: [ModCan11, City (Skyscraper)] over [Scrapyard (Lava), ModCan03], buildings passive.
fn board() -> Board {
    let names = ["buildingsnobasement/ModCan11 16x17.board", "Map Set 6/16x17 City (Skyscraper).board", "Solaris VII Maps/16x17 Scrapyard (Lava).board", "buildingsnobasement/ModCan03 16x17.board"];
    let files: Vec<(String, String)> = names.iter().map(|n| (n.to_string(), unzip_p("data/maps.zip", n))).collect();
    let mut b = stitch_boards(&files, 2, 2, &mut String::new()).unwrap();
    prepare_board(&mut b, true, false).unwrap();
    b
}

fn battle_with(unit: &str) -> Battle {
    let mut log = String::new();
    let m = parse_mtf(EquipmentDb::shared(), &unzip_p("data/meks.zip", unit), &mut log).unwrap();
    let defaults: serde_json::Value = serde_json::from_str(&fs::read_to_string(root().join("engine/defaults/config.json")).unwrap()).unwrap();
    Battle::new(Config::from_json(&defaults), board(), vec![m], Box::new(TapeDice::new(vec![])))
}

/// The west edge of the stitched board, every row.
fn west_edge(b: &Battle) -> Vec<String> {
    (1..=b.board.height).map(|y| format!("01{:02}", y)).collect()
}

#[test]
fn the_reported_board_has_its_buildings() {
    let b = board();
    for l in ["0118", "0618", "0818"] {
        let h = &b.hexes[l];
        assert!(h.building && h.level == 5, "{l} is a 5-level building roof, not read as clear ground");
    }
}

#[test]
fn a_walking_mech_cannot_walk_on_over_a_building() {
    // the Crusader and the Hussar of the report; a Crusader runs 6
    for unit in ["meks/Rec Guides ilClan/Vol 17/Crusader CRD-7D.mtf", "meks/3050U/Hussar HSR-900-D.mtf"] {
        let b = battle_with(unit);
        let edge = west_edge(&b);
        assert!(edge.iter().any(|l| b.board.hexes[l].building), "the west edge has building hexes");
        let mut notes = PathNotes::default();
        let states = movement_options(&b, 0, None, Some(&edge), false, &mut notes);
        assert!(!states.is_empty(), "{unit}: the mech can walk on");
        for k in &states {
            let label = hex_label(k.0, k.1).unwrap();
            assert!(!b.board.hexes[&label].building || k.4 == "Jump", "{unit}: walked on to {label} (a building roof), mode {}", k.4);
        }
    }
}

#[test]
fn a_jumping_mech_may_land_on_a_roof_p50() {
    let b = battle_with("meks/3039u/Griffin GRF-1N.mtf");
    let edge = west_edge(&b);
    let mut notes = PathNotes::default();
    let states = movement_options(&b, 0, None, Some(&edge), false, &mut notes);
    assert!(states.iter().any(|k| k.4 == "Jump" && b.board.hexes[&hex_label(k.0, k.1).unwrap()].building), "a jump may land on a roof");
}

#[test]
fn a_building_blocks_the_line_of_sight_of_a_mech_on_the_ground() {
    let b = board();
    let h = mech_height(false, false);
    let (a, t) = (parse_hex_label("0517").unwrap(), parse_hex_label("0521").unwrap()); // the ground on both sides of the roof row y=18
    assert!(b.hexes["0517"].level < 5 && !b.hexes["0517"].building && !b.hexes["0521"].building);
    assert!(!has_los(a, t, &b, h, h).unwrap().los, "the roofs of row 18 stand between them");
    // the same line over a board where the row is not there is clear (the building is what blocks)
    let mut flat = board();
    for y in 18..=20 {
        let hx = flat.hexes.get_mut(&format!("05{:02}", y)).unwrap();
        hx.building = false;
        hx.level = hx.ground_level.unwrap_or(0);
    }
    assert!(has_los(a, t, &flat, h, h).unwrap().los || flat.hexes["0517"].level > 2, "without the building the line is open");
}
