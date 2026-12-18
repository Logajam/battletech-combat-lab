//! Two Core Rules audit fixes of 2026-12-18 (rules audit F-2 and F-3; the owner: "+1 piloting applies if its anywhere. -1 Running only
//! applies if its on the leg." and "stats for light and heavy plasma rifles are in core rules. Add them, and make sure we're using the
//! naming convention megamek would use").
//! F-2 cause: the +1 piloting modifier for hardened armor looked at the LEG locations only, like the running-MP rule next to it.
//! F-3 cause: the equipment table had no row for either rifle, so a unit carrying one did not load as such.
use std::fs;
use std::path::PathBuf;

use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::equipment::EquipmentDb;
use btsim_core::mech_state::{running_mp_at, ArmorType, Mech};
use btsim_core::mtf_parser::parse_mtf;
use btsim_core::piloting_rolls::special_case_modifier;
use btsim_core::weapon_profiles::expected_target_heat;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The Griffin GRF-1N of the pack, its text passed through `edit` (line by line) before it is read.
fn griffin_text(edit: &dyn Fn(&str) -> String) -> String {
    let out = std::process::Command::new("unzip").args(["-p", root().join("data/meks.zip").to_str().unwrap(), "meks/3039u/Griffin GRF-1N.mtf"]).output().unwrap();
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout).lines().map(edit).collect::<Vec<_>>().join("\n")
}

fn load(text: &str) -> (Battle, String) {
    let mut log = String::new();
    let m: Mech = parse_mtf(EquipmentDb::shared(), text, &mut log).unwrap();
    let defaults: serde_json::Value = serde_json::from_str(&fs::read_to_string(root().join("engine/defaults/config.json")).unwrap()).unwrap();
    let board = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
    (Battle::new(Config::from_json(&defaults), board, vec![m], Box::new(TapeDice::new(vec![]))), log)
}

#[test]
fn hardened_armor_anywhere_adds_one_to_piloting_but_only_a_leg_lowers_running_mp() {
    let (mut b, _) = load(&griffin_text(&|l| l.to_string()));
    let m = &mut b.units[0];
    let plain_run = running_mp_at(m, 1.5);
    assert_eq!(special_case_modifier(m), 0, "standard armor: no modifier");
    // hardened on the torso only
    let legs: Vec<String> = m.leg_locations.clone();
    for loc in m.armor_type.keys().cloned().collect::<Vec<_>>() {
        m.armor_type.insert(loc.clone(), if legs.contains(&loc) { ArmorType::Standard } else { ArmorType::Hardened });
    }
    assert_eq!(special_case_modifier(m), 1, "hardened armor on the torso and head still makes every piloting roll +1");
    assert_eq!(running_mp_at(m, 1.5), plain_run, "...but only a leg lowers the running MP");
    // hardened on one leg only
    for loc in m.armor_type.keys().cloned().collect::<Vec<_>>() {
        m.armor_type.insert(loc.clone(), if loc == legs[0] { ArmorType::Hardened } else { ArmorType::Standard });
    }
    assert_eq!(special_case_modifier(m), 1, "hardened armor on a leg: +1 too");
    assert_eq!(running_mp_at(m, 1.5), plain_run - 1, "hardened armor on a leg: -1 running MP");
}

/// The Griffin with its PPC (3 slots, Right Arm) replaced by `heavy`, and its LRM 10 (2 slots, Right Torso) by `light`.
fn griffin_with_plasma() -> Battle {
    let text = griffin_text(&|l| match l {
        "PPC" => "ISHeavyPlasmaRifle".into(),
        "PPC, Right Arm" => "ISHeavyPlasmaRifle, Right Arm".into(),
        "LRM 10" => "ISLightPlasmaRifle".into(),
        "LRM 10, Right Torso" => "ISLightPlasmaRifle, Right Torso".into(),
        other => other.to_string(),
    });
    let (b, log) = load(&text);
    assert!(!log.contains("WARNING"), "the unit file did not load cleanly: {log}");
    b
}

#[test]
fn a_unit_with_a_light_and_a_heavy_plasma_rifle_loads_with_the_core_rules_numbers() {
    let mut b = griffin_with_plasma();
    let find = |b: &Battle, n: &str| b.units[0].items.iter().position(|i| i.name.replace(' ', "") == n).unwrap_or_else(|| panic!("{n} did not load as one item"));
    let heavy = find(&b, "ISHeavyPlasmaRifle");
    let light = find(&b, "ISLightPlasmaRifle");
    for (id, heat, dmg) in [(heavy, 12, 12), (light, 4, 4)] {
        let it = &b.units[0].items[id];
        assert_eq!((it.heat, it.damage_per_shot), (Some(heat), Some(dmg)), "{}: heat and damage (Core p.249)", it.name);
    }
    // the rifles' hit puts heat on the target (p.189): heavy 2D6, light 1D3
    assert_eq!(expected_target_heat(&mut b, 0, heavy), 7.0);
    assert_eq!(expected_target_heat(&mut b, 0, light), 2.0);
}

/// The unit MegaMek Suite 0.51.01.15 saved with both rifles (the owner sent it, 2026-12-18, to settle the names): the weapon names are
/// `ISLightPlasmaRifle` / `ISHeavyPlasmaRifle`, the ammunition `...Ammo` with NO space, and the Weapons block says "Light Plasma Rifle".
/// Cause of the earlier doubt: nothing in the pack carried either rifle, so the spelling was a guess; a name the table does not know is
/// reported in the load log, not dropped silently, which is what this test reads.
#[test]
fn the_megamek_file_with_both_plasma_rifles_loads_weapons_and_ammunition() {
    let text = fs::read_to_string(root().join("engine/core/tests/fixtures/rifle_mek.mtf")).unwrap();
    let (b, log) = load(&text);
    assert!(!log.contains("WARNING") && !log.to_lowercase().contains("unknown") && !log.to_lowercase().contains("unrecogni"), "the file did not load cleanly: {log}");
    let names: Vec<String> = b.units[0].items.iter().map(|i| i.name.replace(' ', "")).collect();
    for n in ["ISLightPlasmaRifle", "ISHeavyPlasmaRifle", "ISLightPlasmaRifleAmmo", "ISHeavyPlasmaRifleAmmo"] {
        assert_eq!(names.iter().filter(|x| *x == n).count(), 1, "{n} is one item: {names:?}");
    }
    // the Weapons block's display names resolve to the same two weapons
    assert_eq!(b.units[0].items.iter().filter(|i| i.name.replace(' ', "").ends_with("PlasmaRifle")).count(), 2, "{names:?}");
}
