//! A C3 Master, plain or Boosted, works as a TAG (Core p.199, p.200; the owner, 2026-12-09). Input: the `cov_arrow_tag` scenario's Blue, whose TAG item
//! is renamed to each C3 item in turn (the master carries a TAG's range brackets in the equipment table too).
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::scenario::Scenario;
use btsim_core::{damage_resolution, tag};
use std::path::PathBuf;

fn blue_with_item_named(name: &str) -> (Battle, usize) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("c3tag_{}_{}", std::process::id(), name.replace(' ', "_")));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "cov_arrow_tag/*", "-d", dir.to_str().unwrap()]).status().unwrap().success(), "unzip failed");
    let mut b = Scenario::load(&dir.join("cov_arrow_tag")).battle(Box::new(PcgDice::new(1)));
    let a = b.unit_index("Blue");
    let w = damage_resolution::get_weapons(&b.units[a]).into_iter().find(|&w| tag::is_tag(&mut b, a, w)).expect("Blue has a TAG: the scenario changed");
    b.units[a].items[w].name = name.into();
    b.units[a].items[w].canonical = None;
    (b, a)
}

#[test]
fn every_c3_master_works_as_a_tag_and_nothing_else_does() {
    for (name, works) in [("ISC3MasterUnit", true), ("ISC3MasterBoostedSystemUnit", true), ("C3 Master with TAG", true), ("C3 Computer (Master)", true),
                          ("ISC3SlaveUnit", false), ("ISC3iUnit", false), ("ISC3EmergencyMaster", false), ("ISC3BoostedSystemSlaveUnit", false)] {
        let (mut b, a) = blue_with_item_named(name);
        assert_eq!(!tag::tags(&mut b, a).is_empty(), works, "{}: TAG ability", name);
    }
}
