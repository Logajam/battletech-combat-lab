//! Core rules audit F-11 (2026-12-18, p.184): a heavy flamer's ammunition explodes for 5 per shot left.
//! Cause: every bin took its explosion size from the fed weapon's damage a shot, and the heavy flamer's damage (4) is not its explosion rate (5).
use std::fs;
use std::path::PathBuf;

use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::equipment::EquipmentDb;
use btsim_core::mtf_parser::parse_mtf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn load(text: &str) -> Battle {
    let mut log = String::new();
    let m = parse_mtf(EquipmentDb::shared(), text, &mut log).unwrap();
    let defaults: serde_json::Value = serde_json::from_str(&fs::read_to_string(root().join("engine/defaults/config.json")).unwrap()).unwrap();
    let board = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
    Battle::new(Config::from_json(&defaults), board, vec![m], Box::new(TapeDice::new(vec![])))
}

#[test]
fn a_heavy_flamer_bin_explodes_for_five_a_shot() {
    let text = fs::read_to_string(root().join("engine/core/tests/fixtures/flamer_mek.mtf")).unwrap();
    let mut b = load(&text);
    btsim_core::ammo::attach_ammo(&mut b, 0);
    let bin = b.units[0].items.iter().find(|i| i.category.as_deref() == Some("ammo")).expect("the heavy flamer bin");
    let left = bin.shots_left.expect("shots left");
    assert!(left > 0, "a full bin");
    assert_eq!(bin.explosion_damage, 5 * left, "5 per shot left (p.184), not 4");
}
