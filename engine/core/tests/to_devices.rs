//! Chaff pod, mine dispenser and booby trap (TO:AUE pp.109, 111, 136-137; the owner, 2026-12-10): the Devices step of the TAG phase, and the booby trap that
//! goes off after a phase's attacks. Input: the 2 v 2 mirror from engine/reference/scenarios.zip; an item of the unit is renamed into the device.
use btsim_core::battle::Battle;
use btsim_core::chaff::{self, DeviceAnswer};
use btsim_core::dice::PcgDice;
use btsim_core::scenario::Scenario;
use btsim_core::{booby, tag};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle() -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("to_devices_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(3)));
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    b.board_changed();
    b.units[0].hex = Some("0505".into());
    b.units[1].hex = Some("0506".into());
    b.units[2].hex = Some("0515".into());
    b.units[3].hex = Some("1501".into());
    b
}

/// Rename the first item of `u` that sits in a slot into `name`; returns its id.
fn give(b: &mut Battle, u: usize, name: &str) -> usize {
    let id = (0..b.units[u].items.len()).find(|i| b.units[u].items[*i].category.as_deref() == Some("weapon") && b.units[u].crits.values().flatten().any(|s| matches!(s, btsim_core::equipment::Slot::Item(x) if x == i))).unwrap();
    b.units[u].items[id].name = name.into();
    b.units[u].items[id].canonical = None;
    id
}

#[test]
fn a_chaff_pod_is_offered_fired_once_and_fills_its_hex_for_the_turn() {
    let mut b = battle();
    let id = give(&mut b, 0, "ISChaffPod");
    let offer = chaff::offer(&mut b, 0).expect("a unit with a pod is offered the Devices step");
    assert_eq!(offer.chaff, vec![id]);
    assert!(chaff::offer(&mut b, 2).is_none(), "a unit with no device is not asked");
    let mut asked = 0;
    tag::device_step(&mut b, &[0, 2], &mut |_, u, _| {
        asked += 1;
        assert_eq!(u, 0);
        Some(DeviceAnswer { chaff: Some(id), mines: vec![], detonate: vec![] })
    });
    assert_eq!(asked, 1);
    assert!(chaff::unit_in_cloud(&b, 0), "the cloud is in the pod's hex");
    assert!(chaff::unit_in_cloud(&b, 0) && !chaff::unit_in_cloud(&b, 2));
    assert!(btsim_core::electronics::in_ecm_hostile_to(&mut b, 2, 0), "the cloud is a one-hex ECM field, hostile to everyone");
    assert!(chaff::offer(&mut b, 0).is_none(), "a pod is fired once");
}

#[test]
fn a_mine_dispenser_lays_two_shots_in_the_start_or_end_hex_only() {
    let mut b = battle();
    let id = give(&mut b, 0, "ISVehicularMineDispenser");
    b.chaff.starts.insert(0, "0504".into());
    let offer = chaff::offer(&mut b, 0).unwrap();
    assert_eq!(offer.mines, vec![id]);
    assert_eq!(offer.mine_hexes, vec!["0504".to_string(), "0505".to_string()], "where the move started and where it ended");
    tag::device_step(&mut b, &[0], &mut |_, _, _| Some(DeviceAnswer { chaff: None, mines: vec![(id, "0504".into())], detonate: vec![] }));
    assert_eq!(b.minefields.len(), 1);
    assert_eq!((b.minefields[0].hex.as_str(), b.minefields[0].clusters), ("0504", 2), "one shot: 10 damage, two groupings of 5");
    b.chaff.starts.insert(0, "0504".into());
    tag::device_step(&mut b, &[0], &mut |_, _, _| Some(DeviceAnswer { chaff: None, mines: vec![(id, "0505".into())], detonate: vec![] }));
    assert_eq!(b.minefields.len(), 2);
    assert!(chaff::offer(&mut b, 0).is_none(), "a dispenser holds two shots");
}

#[test]
fn an_armed_booby_trap_destroys_its_unit_and_hurts_the_ones_near_it_after_the_attacks() {
    let mut b = battle();
    give(&mut b, 0, "ISBoobyTrap");
    assert!(booby::box_json(&b, 0).is_some());
    assert!(booby::box_json(&b, 2).is_none());
    booby::arm(&mut b, 0, true);
    assert!(!b.units[0].destroyed, "nothing happens until the phase's attacks are resolved");
    let armor = |b: &Battle, u: usize| -> f64 { b.units[u].locations.values().map(|l| l.armor.f()).sum() };
    let (near, far) = (armor(&b, 1), armor(&b, 2));
    booby::fire_armed(&mut b);
    assert!(b.is_destroyed(0), "destroyed completely");
    assert!(armor(&b, 1) < near, "the unit one hex away is hurt");
    assert_eq!(armor(&b, 2), far, "ten hexes away is out of the blast");
    booby::arm(&mut b, 1, false);
}

#[test]
fn the_booby_trap_blast_counts_an_adjacent_unit_as_one_hex_away_at_half_damage() {
    let mut b = battle();
    give(&mut b, 0, "ISBoobyTrap");
    let rating = btsim_core::booby::engine_rating(&b, 0);
    booby::arm(&mut b, 0, true);
    booby::fire_armed(&mut b);
    let line = b.log.lines.iter().find(|l| l.contains("radius")).cloned().unwrap_or_default();
    eprintln!("{}", line);
    assert!(line.contains("radius 1"), "an adjacent unit is at radius 1: {}", line);
    assert!(line.contains(&format!("{} area-effect", (rating + 1) / 2)), "half the rating, rounded up: {}", line);
}

#[test]
fn every_neighbour_of_a_hex_is_one_away_in_the_blast() {
    for here in ["0505", "0605", "0515", "1003"] {
        let c = btsim_core::hex_geometry::parse_hex_label(here).unwrap();
        for (dx, dy) in btsim_core::hex_geometry::FACING_DELTAS {
            let n = (c.0 + dx, c.1 + dy);
            assert_eq!(btsim_core::los::hex_distance(c, n), 1, "{} + ({},{})", here, dx, dy);
        }
    }
}

#[test]
fn hex_distance_agrees_with_walking_the_six_neighbours() {
    use std::collections::{HashMap, VecDeque};
    let start = btsim_core::hex_geometry::parse_hex_label("1010").unwrap();
    let mut seen: HashMap<(i64, i64), i64> = HashMap::new();
    let mut q = VecDeque::new();
    seen.insert(start, 0);
    q.push_back(start);
    while let Some(c) = q.pop_front() {
        let d = seen[&c];
        if d >= 4 {
            continue;
        }
        for (dx, dy) in btsim_core::hex_geometry::FACING_DELTAS {
            let n = (c.0 + dx, c.1 + dy);
            if !seen.contains_key(&n) {
                seen.insert(n, d + 1);
                q.push_back(n);
            }
        }
    }
    for (h, d) in seen {
        assert_eq!(btsim_core::los::hex_distance(start, h), d, "{:?}", h);
    }
}
