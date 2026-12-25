// P38c / Core p.180: a person's activated gear (ECM here) is switched to the state they want: at once before the first move, and in the End
// Phase afterwards. A unit with no wish is untouched (every simulated battle).
use btsim_core::dice::PcgDice;
use btsim_core::equipment_systems as equip;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;

#[test]
fn a_persons_ecm_follows_the_state_they_want() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("activated_gear_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(1)));
    let u = 0;
    // the 'Mechs of this scenario carry no ECM: give unit 0 one (its first item stands in for the suite)
    b.units[u].items[0].name = "ECM Suite".into();
    b.units[u].items[0].category = Some("equipment".into());
    b.units[u].equipment_systems.insert("ecm".into(), vec![0]);
    assert_eq!(equip::activated_item(&b.units[u], 0), Some(("p.200", false)));
    assert!(equip::ecm_live(&b.units[u]), "ECM starts on");
    equip::apply_wanted_activated(&mut b, u, "test");
    assert!(equip::ecm_live(&b.units[u]), "no wish: nothing changes");
    let n = b.units[u].side_name.clone().unwrap();
    b.player.unit_mut(&n).activated.insert(equip::item_key(0), false);
    equip::apply_wanted_activated(&mut b, u, "test");
    assert!(!equip::ecm_live(&b.units[u]), "the wish switches it off");
    assert!(btsim_core::electronics::live_ecm(&b.units[u]).is_empty(), "an ECM switched off jams nobody");
    b.player.unit_mut(&n).activated.insert(equip::item_key(0), true);
    equip::end_turn(&mut b, u);
    assert!(equip::ecm_live(&b.units[u]), "the End Phase applies the wish to switch it back on");
}

#[test]
fn a_deactivated_gauss_rifle_cannot_fire_and_does_not_explode() {
    use btsim_core::damage_resolution::get_weapons;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("activated_gear_w_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(1)));
    let u = 0;
    let w = get_weapons(&b.units[u])[0];
    b.units[u].items[w].name = "Gauss Rifle".into(); // stands in for a Gauss rifle
    b.units[u].items[w].is_explosive = true;
    assert_eq!(equip::activated_item(&b.units[u], w), Some(("p.184", true)));
    let n = b.units[u].side_name.clone().unwrap();
    b.player.unit_mut(&n).activated.insert(equip::item_key(w), false);
    equip::apply_wanted_activated(&mut b, u, "test");
    assert!(equip::item_off(&b.units[u], w));
    assert!(!get_weapons(&b.units[u]).contains(&w), "a deactivated weapon is not a weapon of the unit's");
    b.player.unit_mut(&n).activated.insert(equip::item_key(w), true);
    equip::end_turn(&mut b, u);
    assert!(get_weapons(&b.units[u]).contains(&w), "switched on again in the End Phase");
}

// Nova CEWS (paste of the owner, 2026-12-09): two drop-downs link units; a link wished before the first move holds at once; at most three units; +2 heat while it works;
// off = no network and no heat; only a hostile Nova degrades it.
#[test]
fn nova_cews_networks_follow_the_persons_links() {
    use btsim_core::c3;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("activated_gear_n_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(1)));
    let team = b.units[0].team.clone();
    for u in 0..4 {
        b.units[u].team = team.clone();
        b.units[u].items[0].name = "Nova CEWS".into();
        b.units[u].items[0].canonical = None;
        b.units[u].items[0].category = Some("equipment".into());
    }
    assert_eq!(c3::kind_of(&b, 0), Some(c3::Kind::Nova));
    let base = equip::stealth_heat(&b.units[0]);
    assert!(base >= 2, "a working Nova CEWS adds 2 heat");
    assert_eq!(equip::nova_connect(&mut b, 0, 1), Ok("NOVA0".to_string()));
    assert!(equip::nova_connect(&mut b, 1, 2).is_ok(), "the third unit joins");
    assert!(equip::nova_connect(&mut b, 2, 3).is_err(), "a Nova network holds three units");
    for u in 0..3 {
        equip::apply_wanted_activated(&mut b, u, "test");
    }
    assert_eq!(c3::configured_network(&b, 0).len(), 3);
    assert!(c3::configured_network(&b, 3).len() < 2);
    equip::nova_reset(&mut b, &team);
    for u in 0..3 {
        equip::end_turn(&mut b, u);
    }
    assert!(c3::configured_network(&b, 0).len() < 2, "reset takes the network apart in the End Phase");
    // switched off: no heat, no network member
    let n = b.units[0].side_name.clone().unwrap();
    b.player.unit_mut(&n).activated.insert(equip::item_key(0), false);
    equip::apply_wanted_activated(&mut b, 0, "test");
    assert_eq!(equip::stealth_heat(&b.units[0]), base - 2);
    assert_eq!(c3::kind_of(&b, 0), None);
}

#[test]
fn a_nova_cews_ecm_reaches_three_hexes() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("activated_gear_r_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(1)));
    b.units[0].items[0].name = "Nova CEWS".into();
    b.units[0].items[0].canonical = None;
    b.units[0].items[0].category = Some("equipment".into());
    b.units[0].ecm_suites = vec![0];
    assert_eq!(btsim_core::electronics::field_radius(&b.units[0]), 3);
}
