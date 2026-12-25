//! C3 Remote Sensor Launcher (TO:AUE p.111; the owner, 2026-12-10). Input: the 2 v 2 mirror from engine/reference/scenarios.zip; a C3 Master / Slave
//! pair is made by naming items on units 0 and 1 (the network code reads the items' names).
use btsim_core::battle::Battle;
use btsim_core::c3rs;
use btsim_core::dice::PcgDice;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle() -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("to_c3rs_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(3)));
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    b.board_changed();
    // unit 0 a C3 Master, unit 1 its Slave; both on the board, the enemy (unit 2) far from them
    let mut item = b.units[0].items[0].clone();
    item.name = "ISC3MasterComputer".into();
    item.canonical = None;
    b.units[0].items.push(item.clone());
    item.name = "ISC3SlaveUnit".into();
    b.units[1].items.push(item);
    let master = b.units[0].side_name.clone();
    b.units[1].c3_parent = master;
    assert_eq!(b.units[0].team, b.units[1].team, "units 0 and 1 are on one team");
    b.units[0].hex = Some("0505".into());
    b.units[1].hex = Some("0501".into());
    b.units[2].hex = Some("0510".into());
    b
}

fn turn(b: &Battle) -> i64 {
    b.units[0].turn_number
}

#[test]
fn a_sensor_works_for_three_turns_after_the_launch_turn() {
    let s = c3rs::Sensor { owner: 0, team: None, hex: "0507".into(), master: 0, placed: 5 };
    assert!(!s.works(5), "it switches on the turn after the launch");
    assert!(s.works(6) && s.works(7) && s.works(8));
    assert!(!s.works(9) && !s.deployed(9));
    assert!(s.deployed(5));
}

#[test]
fn a_launch_joins_its_own_network_and_stops_when_the_network_is_full() {
    let mut b = battle();
    assert_eq!(c3rs::candidates(&mut b, 1), vec![0], "the Slave's own network is its Master's");
    assert_eq!(c3rs::candidates(&mut b, 0), vec![0]);
    let round = c3rs::round_name(&b, 0);
    let t = turn(&b);
    c3rs::launch(&mut b, 1, &round, "0508", 8, true);
    c3rs::launch(&mut b, 1, &round, "0509", 8, true);
    assert_eq!(b.chaff.sensors.len(), 2, "one Slave + two sensors = the Master's three");
    c3rs::launch(&mut b, 1, &round, "0507", 8, true);
    assert_eq!(b.chaff.sensors.len(), 2, "a full network takes no more");
    assert!(c3rs::candidates(&mut b, 1).is_empty());
    assert!(b.chaff.sensors.iter().all(|s| s.placed == t && s.master == 0));
}

#[test]
fn a_missed_launch_or_a_roll_of_two_destroys_the_pod() {
    let mut b = battle();
    let round = c3rs::round_name(&b, 0);
    c3rs::launch(&mut b, 1, &round, "0508", 5, false);
    c3rs::launch(&mut b, 1, &round, "0508", 2, true);
    assert!(b.chaff.sensors.is_empty());
}

#[test]
fn a_working_sensor_gives_its_network_the_range_from_its_hex() {
    let mut b = battle();
    let round = c3rs::round_name(&b, 0);
    c3rs::launch(&mut b, 1, &round, "0508", 8, true);
    let t0 = turn(&b);
    // on the launch turn the sensor is off: the Slave (unit 1) sees nothing better than its Master's distance of 5
    let before = btsim_core::c3::best(&mut b, 1, 2).map(|x| x.0);
    for u in 0..b.units.len() {
        b.units[u].turn_number = t0 + 1;
    }
    let after = btsim_core::c3::best(&mut b, 1, 2).map(|x| x.0);
    assert_eq!(after, Some(2), "the sensor in 0508 is 2 hexes from the target in 0510");
    assert_ne!(before, Some(2));
    for u in 0..b.units.len() {
        b.units[u].turn_number = t0 + 4;
    }
    assert_ne!(btsim_core::c3::best(&mut b, 1, 2).map(|x| x.0), Some(2), "gone after three turns");
}

#[test]
fn a_weapon_of_more_than_two_damage_that_hits_the_hex_destroys_an_enemy_sensor() {
    let mut b = battle();
    let round = c3rs::round_name(&b, 0);
    c3rs::launch(&mut b, 1, &round, "0508", 8, true);
    let w = (0..b.units[2].items.len()).find(|i| b.units[2].items[*i].damage_type.is_some()).unwrap();
    b.units[2].items[w].damage_type = Some("Energy".into());
    b.units[2].items[w].damage_per_shot = Some(2);
    c3rs::struck(&mut b, 2, w, "0508", 5);
    assert_eq!(b.chaff.sensors.len(), 1, "2 points is not more than 2");
    b.units[2].items[w].damage_per_shot = Some(3);
    c3rs::struck(&mut b, 2, w, "0508", 1);
    assert_eq!(b.chaff.sensors.len(), 1, "a margin of 1 does not reach the small sensor");
    c3rs::struck(&mut b, 2, w, "0508", 2);
    assert!(b.chaff.sensors.is_empty());
}

#[test]
fn a_real_launcher_carries_its_pods_as_ammo_and_is_a_hex_only_weapon() {
    use btsim_core::equipment::EquipmentDb;
    use btsim_core::mtf_parser::parse_mtf;
    let mut b = battle();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fixtures/_mtf/meks/XTRs/ComStar/Tessen TSN-X-4.mtf");
    let text = std::fs::read_to_string(&path).expect("the unpacked fixtures hold the Tessen");
    let mut out = String::new();
    let mech = parse_mtf(&EquipmentDb::load(), &text, &mut out).unwrap();
    b.units[1] = mech;
    btsim_core::ammo::attach_ammo(&mut b, 1);
    let w = c3rs::launchers(&b, 1);
    assert_eq!(w.len(), 1);
    assert!(c3rs::is_launcher(&b, 1, w[0]));
    assert_eq!(b.units[1].items[w[0]].needs_ammo, Some(true));
    let bins = btsim_core::ammo::bins_for(&b.units[1], w[0]);
    assert_eq!(bins.len(), 4, "four ISC3Sensors slots, a ton each");
    assert_eq!(b.units[1].items[bins[0]].shots_left, Some(4), "4 pods a ton (the owner)");
    assert_eq!(b.units[1].items[bins[0]].explosion_damage, 8, "2 damage per unfired pod");
}
