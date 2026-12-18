//! Core rules audit F-13 (2026-12-18, Core p.240 "Terrain Modifiers"): a superheavy never gets a to-hit modifier from standing in a Level 1
//! foliage hex, even prone, but the two-level woods, jungle and smoke still hide it.
//! Cause: the target's own-hex modifier looked only at the terrain's density and ignored the target's height.
use btsim_core::board_parser::Board;
use btsim_core::hex_geometry::parse_hex_label;
use btsim_core::los::{has_los, mech_height, STANDING};
use serde_json::json;

fn board(target_features: serde_json::Value) -> Board {
    let hex = |f: serde_json::Value| json!({"level": 0, "impassable": false, "features": f});
    let mut hexes = serde_json::Map::new();
    hexes.insert("0101".to_string(), hex(json!({})));
    hexes.insert("0201".to_string(), hex(target_features));
    Board::from_json(&json!({"width": 3, "height": 3, "hexes": hexes}))
}

fn modifier(b: &Board, prone: bool, superheavy: bool) -> i64 {
    has_los(parse_hex_label("0101").unwrap(), parse_hex_label("0201").unwrap(), b, STANDING, mech_height(prone, superheavy)).unwrap().modifier
}

#[test]
fn level_one_foliage_gives_a_superheavy_nothing_standing_or_prone() {
    let b = board(json!({"woods": ["1"], "foliage_elev": ["1"]}));
    assert_eq!(modifier(&b, false, true), 0, "standing superheavy");
    assert_eq!(modifier(&b, true, true), 0, "prone superheavy");
    assert_eq!(modifier(&b, false, false), 1, "an ordinary 'Mech in the same foliage keeps its modifier");
}

#[test]
fn two_level_woods_still_hide_a_superheavy() {
    let b = board(json!({"woods": ["2"]}));
    assert_eq!(modifier(&b, false, true), 2, "standing superheavy in heavy woods");
    assert_eq!(modifier(&b, true, true), 2, "prone superheavy in heavy woods");
}
