//! iNarc specialty pods (Core pp.193-194; the owner, 2026-12-10: "We should have what's needed to get the other iNarc ammo working"): an ECM pod puts
//! its carrier in a hostile ECM field, a haywire pod adds +1 to the carrier's ranged attacks and stops it spotting, a Nemesis pod draws Artemis IV /
//! Narc / semi-guided missiles onto the tagged friend standing on the line. A Nemesis pod lying in a HEX does the same (the owner, 2026-12-12: "Nemesis pods
//! that are fired at a hex still attract fire", a forum ruling).
//! Input: the 2 v 2 mirror (Red 1, Red 2 against Blue 1, Blue 2) from engine/reference/scenarios.zip.
use btsim_core::attack_resolution;
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::electronics;
use btsim_core::electronics::NemesisPull;
use btsim_core::mech_state::NarcPod;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle() -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("inarc_pods_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(3)));
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    b.board_changed();
    b
}

fn pod(b: &mut Battle, on: usize, owner: usize, kind: &str, effective: bool) {
    let owner = b.units[owner].side_name.clone().unwrap();
    let location = b.units[on].locations.keys().next().unwrap().clone();
    b.units[on].narc_pods.push(NarcPod { kind: kind.into(), effective, location, owner });
}

#[test]
fn an_ecm_pod_puts_its_carrier_in_a_hostile_field_once_it_takes_effect() {
    let mut b = battle();
    let (red, blue) = (0, 2);
    assert_ne!(b.units[red].team, b.units[blue].team);
    b.units[red].hex = Some("0505".into());
    b.units[blue].hex = Some("0515".into());
    assert!(!electronics::in_ecm_hostile_to(&mut b, red, red));
    pod(&mut b, red, blue, "ecm", false);
    assert!(!electronics::in_ecm_hostile_to(&mut b, red, red), "a pod takes effect the phase after it hits (p.193)");
    for p in b.units[red].narc_pods.iter_mut() {
        p.effective = true;
    }
    assert!(electronics::in_ecm_hostile_to(&mut b, red, red), "the carrier counts as inside a hostile field");
    assert!(electronics::artemis_blocked(&mut b, red, blue), "its Artemis is spoiled");
    assert!(!electronics::in_ecm_hostile_to(&mut b, blue, blue), "the pod has no radius and works on its carrier only");
}

#[test]
fn a_haywire_pod_adds_one_to_ranged_attacks_and_stops_spotting() {
    let mut b = battle();
    b.units[0].hex = Some("0505".into());
    let before = attack_resolution::firing_conditions(&mut b, 0).unwrap().0;
    pod(&mut b, 0, 2, "haywire", true);
    let after = attack_resolution::firing_conditions(&mut b, 0).unwrap();
    assert_eq!(after.0, before + 1);
    assert!(after.2.contains("haywire"));
    assert!(!btsim_core::spotting::can_spot(&mut b, 0), "a haywired unit cannot spot");
}

#[test]
fn a_nemesis_pod_on_a_friend_in_the_line_draws_artemis_narc_and_semi_guided_missiles() {
    let mut b = battle();
    // Red 1 (unit 0) fires at Blue 1 (unit 2) down a column; Red 2 (unit 1) stands on the line
    b.units[0].hex = Some("0512".into());
    b.units[2].hex = Some("0508".into());
    b.units[1].hex = Some("0510".into());
    b.units[3].hex = Some("1501".into());
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "narc"), None, "no pod, no draw");
    pod(&mut b, 1, 2, "nemesis", false);
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "narc"), None, "a pod works from the phase after it hits");
    for p in b.units[1].narc_pods.iter_mut() {
        p.effective = true;
    }
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "narc"), Some(NemesisPull::Unit(1)));
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "artemis4"), Some(NemesisPull::Unit(1)));
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "semiguided"), Some(NemesisPull::Unit(1)));
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "standard"), None, "plain missiles are not drawn");
    b.units[1].hex = Some("0610".into()); // off the line
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "narc"), None, "the tagged friend must be on the line of sight");
}

fn hex_pod(b: &mut Battle, hex: &str, owner: usize) {
    electronics::place_hex_pod(b, owner, hex);
}

#[test]
fn a_nemesis_pod_lying_in_a_hex_on_the_line_draws_the_missiles_into_that_hex() {
    let mut b = battle();
    b.units[0].hex = Some("0512".into());
    b.units[2].hex = Some("0508".into());
    b.units[1].hex = Some("1501".into());
    b.units[3].hex = Some("1502".into());
    hex_pod(&mut b, "0510", 2);
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "narc"), None, "a pod in a hex works from the phase after it lands, too");
    electronics::activate_hex_pods(&mut b);
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "narc"), Some(NemesisPull::Hex("0510".into())));
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "artemis4"), Some(NemesisPull::Hex("0510".into())));
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "standard"), None, "plain missiles are not drawn");
    // Blue's own missiles are not drawn by Blue's pod
    b.units[2].hex = Some("0512".into());
    b.units[0].hex = Some("0508".into());
    assert_eq!(electronics::nemesis_redirect(&mut b, 2, 0, "narc"), None, "a pod draws only its enemies' missiles");
}

#[test]
fn a_hex_pod_off_the_line_draws_nothing_and_the_nearest_pod_on_the_line_wins() {
    let mut b = battle();
    b.units[0].hex = Some("0512".into());
    b.units[2].hex = Some("0506".into());
    b.units[3].hex = Some("1502".into());
    hex_pod(&mut b, "0611", 2);
    electronics::activate_hex_pods(&mut b);
    b.units[1].hex = Some("1501".into());
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "narc"), None, "the pod's hex is off the line");
    // a tagged friend at 0508 and a pod lying at 0510: the pod is nearer the attacker
    b.units[1].hex = Some("0508".into());
    pod(&mut b, 1, 2, "nemesis", true);
    hex_pod(&mut b, "0510", 2);
    electronics::activate_hex_pods(&mut b);
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "narc"), Some(NemesisPull::Hex("0510".into())));
    // the pod moved further than the friend: the friend is drawn
    b.chaff.hex_pods.retain(|p| p.hex != "0510");
    hex_pod(&mut b, "0507", 2);
    electronics::activate_hex_pods(&mut b);
    assert_eq!(electronics::nemesis_redirect(&mut b, 0, 2, "narc"), Some(NemesisPull::Unit(1)));
}
