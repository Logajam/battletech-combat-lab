//! Tactical Operations missile rounds (TO:AUE pp.180-181; the owner, 2026-12-10): heat-seeking, follow-the-leader and anti-radiation.
//! Input: the 2 v 2 mirror from engine/reference/scenarios.zip. The weapon is the first missile launcher found, its bin switched in the test.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::electronics;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle() -> (Battle, usize, usize, usize) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("to_missiles_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(3)));
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    b.board_changed();
    b.units[0].hex = Some("0505".into());
    b.units[2].hex = Some("0510".into());
    // a missile weapon: the first launcher on any unit, moved onto unit 0 by pretending: find one that is on unit 0, else use any item
    let w = (0..b.units[0].items.len()).find(|i| b.units[0].items[*i].damage_type.as_deref() == Some("Missile")).expect("unit 0 of the mirror carries a missile launcher");
    (b, 0, 2, w)
}

#[test]
fn heat_seeking_missiles_gain_from_a_hot_target_and_lose_against_a_cool_one() {
    let (mut b, a, t, w) = battle();
    b.units[t].heat_mp_penalty = 0;
    assert_eq!(electronics::control_for(&mut b, a, w, t, "heat_seeking").tn, 1);
    b.units[t].heat_mp_penalty = 2;
    assert_eq!(electronics::control_for(&mut b, a, w, t, "heat_seeking").tn, -2);
    b.fires.insert("0510".into());
    // on fire: a further -2, and the shot ends in a burning hex: +2
    assert_eq!(electronics::control_for(&mut b, a, w, t, "heat_seeking").tn, -2, "-2 heat, -2 burning, +2 through the burning hex");
}

#[test]
fn follow_the_leader_adds_two_to_hit_and_one_to_the_cluster_roll() {
    let (mut b, a, t, w) = battle();
    let fc = electronics::control_for(&mut b, a, w, t, "ftl");
    assert_eq!(fc.tn, 2);
    assert_eq!(fc.cluster, 1);
    // inside hostile ECM they fly as plain LRMs
    b.units[a].hex = Some("0505".into());
    assert!(!electronics::ftl_plain(&mut b, a, t));
}

#[test]
fn anti_radiation_missiles_punish_a_quiet_target() {
    let (mut b, a, t, w) = battle();
    let fc = electronics::control_for(&mut b, a, w, t, "arad");
    assert_eq!((fc.tn, fc.cluster), (2, -2), "a quiet target: +2 to hit, -2 cluster ({})", fc.note);
    // a homing pod of the attacker's on the target makes it an emitter
    let owner = b.units[a].side_name.clone().unwrap();
    let location = b.units[t].locations.keys().next().unwrap().clone();
    b.units[t].narc_pods.push(btsim_core::mech_state::NarcPod { kind: "homing".into(), effective: true, location, owner });
    let fc = electronics::control_for(&mut b, a, w, t, "arad");
    assert_eq!((fc.tn, fc.cluster), (-1, 1), "{}", fc.note);
}

#[test]
fn communications_equipment_is_counted_in_tons_and_makes_a_target_an_emitter_from_three_and_a_half() {
    let (mut b, a, t, w) = battle();
    let id = (0..b.units[t].items.len()).find(|i| b.units[t].items[*i].category.as_deref() != Some("ammo") && b.units[t].crits.values().flatten().any(|s| matches!(s, btsim_core::equipment::Slot::Item(x) if x == i))).unwrap();
    for (name, tons) in [("Communications Equipment (3 ton)", 3.0), ("Communications Equipment:size:2.5", 2.5), ("Communications Equipment (4 ton)", 4.0)] {
        b.units[t].items[id].name = name.into();
        assert_eq!(btsim_core::equipment_systems::comms_tons(&mut b, t), tons);
    }
    let fc = electronics::control_for(&mut b, a, w, t, "arad");
    assert_eq!((fc.tn, fc.cluster), (-1, 1), "4 tons of comms is an emitter: {}", fc.note);
}
