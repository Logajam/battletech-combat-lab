//! ECM spoils Artemis and Narc by RADIUS (Core p.200; the owner, 2026-12-10: "The engine should always follow the book ... the guy next to the guy with
//! ECM gets protection too"): an attacker or a target standing within a hostile ECM unit's radius is covered, not just the carrier itself.
//! Input: the `cov_arrow_tag` scenario's two units, Blue given an ECM suite.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::electronics::in_ecm_hostile_to;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;

#[test]
fn a_unit_within_the_radius_of_hostile_ecm_is_covered_and_one_outside_is_not() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("ecmrad_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "cov_arrow_tag/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b: Battle = Scenario::load(&dir.join("cov_arrow_tag")).battle(Box::new(PcgDice::new(1)));
    let blue = b.unit_index("Blue");
    let other = (0..b.units.len()).find(|&u| u != blue).unwrap();
    assert_ne!(b.units[blue].team, b.units[other].team, "the two units are on different teams");
    let w = btsim_core::damage_resolution::get_weapons(&b.units[blue]).into_iter().next().unwrap();
    b.units[blue].items[w].name = "ISGuardianECMSuite".into();
    b.units[blue].items[w].canonical = None;
    b.units[blue].ecm_suites = vec![w];
    b.units[blue].hex = Some("0505".into());
    b.units[other].hex = Some("0506".into());   // right next to the carrier
    assert!(in_ecm_hostile_to(&mut b, other, other), "the unit next to the ECM carrier is inside its field");
    assert!(in_ecm_hostile_to(&mut b, other, blue), "the carrier is inside its own field, which is hostile to the other team");
    assert!(!in_ecm_hostile_to(&mut b, blue, blue), "a field is not hostile to its own team");
    b.units[other].hex = Some("0511".into());   // six hexes away: the edge of the field
    assert!(in_ecm_hostile_to(&mut b, other, other), "six hexes away is still inside");
    b.units[other].hex = Some("0512".into());   // seven hexes away
    assert!(!in_ecm_hostile_to(&mut b, other, other), "seven hexes away is outside");
}
