//! Nova CEWS Battle Value (the owner, 2026-12-09): +5% for each Nova unit on the team, at most +35%, no network needed.
//! Input: the `cov_arrow_tag` scenario's Blue, whose TAG item is renamed to a Nova CEWS.
use btsim_core::battle::Battle;
use btsim_core::c3::nova_bv_increase;
use btsim_core::dice::PcgDice;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;

#[test]
fn a_nova_unit_earns_five_percent_per_nova_on_its_team_without_a_network() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("c3novabv_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "cov_arrow_tag/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b: Battle = Scenario::load(&dir.join("cov_arrow_tag")).battle(Box::new(PcgDice::new(1)));
    let a = b.unit_index("Blue");
    let other = (0..b.units.len()).find(|&u| u != a).unwrap();
    assert_eq!(nova_bv_increase(&b, a), 0.0, "no Nova, no bonus");
    let w = btsim_core::damage_resolution::get_weapons(&b.units[a]).into_iter().next().unwrap();
    b.units[a].items[w].name = "CLNCEWS".into();
    b.units[a].items[w].canonical = None;
    assert_eq!(nova_bv_increase(&b, a), 0.0, "a lone Nova earns nothing: two or more are needed");
    assert_eq!(nova_bv_increase(&b, other), 0.0, "a unit without a Nova gets nothing");
    assert!((btsim_core::c3::nova_bv_pct(7) - 0.35).abs() < 1e-9 && (btsim_core::c3::nova_bv_pct(12) - 0.35).abs() < 1e-9 && (btsim_core::c3::nova_bv_pct(2) - 0.10).abs() < 1e-9 && btsim_core::c3::nova_bv_pct(1) == 0.0, "+5% each, capped at 35%");
}
