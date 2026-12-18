//! Free CASE of a Clan 'Mech (the owner, 2026-12-18, rules audit F-1 / RUL-17: "Clan CASE is applied any unit with Clan based structure.
//! So Clan and Mixed Clan."; MegaMek Mek.addClanCase). One Griffin of the pack with each tech base line: Clan and Mixed (Clan Chassis)
//! have CASE in every location without a slot; Inner Sphere and Mixed (IS Chassis) have none. The battle value follows the same rule
//! (`battle_value.rs` `location_case`), so the two Clan kinds agree and the Inner Sphere kinds agree.
use std::fs;
use std::path::PathBuf;

use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::damage_resolution::get_case_tier;
use btsim_core::equipment::EquipmentDb;
use btsim_core::mtf_parser::parse_mtf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The Griffin GRF-1N (LRM ammunition in the right torso) with its `techbase:` line replaced.
fn griffin_with(tech: &str) -> Battle {
    let out = std::process::Command::new("unzip").args(["-p", root().join("data/meks.zip").to_str().unwrap(), "meks/3039u/Griffin GRF-1N.mtf"]).output().unwrap();
    let text: String = String::from_utf8_lossy(&out.stdout).lines().map(|l| if l.starts_with("techbase:") { format!("techbase:{tech}") } else { l.to_string() }).collect::<Vec<_>>().join("\n");
    let mut log = String::new();
    let m = parse_mtf(EquipmentDb::shared(), &text, &mut log).unwrap();
    let defaults: serde_json::Value = serde_json::from_str(&fs::read_to_string(root().join("engine/defaults/config.json")).unwrap()).unwrap();
    let board = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
    Battle::new(Config::from_json(&defaults), board, vec![m], Box::new(TapeDice::new(vec![])))
}

#[test]
fn free_case_follows_a_clan_tech_base_and_a_mixed_clan_one_only() {
    for (tech, free) in [("Clan", true), ("Mixed (Clan Chassis)", true), ("Inner Sphere", false), ("Mixed (IS Chassis)", false)] {
        let b = griffin_with(tech);
        for loc in ["Right Torso", "Left Torso", "Center Torso"] {
            assert_eq!(get_case_tier(&b.units[0], loc), if free { Some("CASE") } else { None }, "{tech}, {loc}");
        }
    }
}

#[test]
fn the_battle_value_gives_the_same_case_to_the_two_clan_kinds_and_the_two_inner_sphere_kinds() {
    let bv = |t: &str| btsim_core::battle_value::battle_value(&griffin_with(t), 0);
    assert_eq!(bv("Clan"), bv("Mixed (Clan Chassis)"), "Clan and Mixed (Clan)");
    assert_eq!(bv("Inner Sphere"), bv("Mixed (IS Chassis)"), "Inner Sphere and Mixed (IS)");
}
