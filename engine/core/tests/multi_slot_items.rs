//! Multi-slot items are ONE item (Core p.92: a critical hit to one slot of a multi-slot item disables the whole item; its other slots
//! only absorb further hits). The unit file lists such an item once per slot, and the loader used to make every line an item of its own
//! (the Core Rules audit of 2026-12-17, N1-N3: double heat sinks, probes, the targeting computer). Each test loads a real unit of the
//! pack and hits its slots with `destroy_slot_quietly`, the call a critical hit ends in.
use std::fs;
use std::path::PathBuf;

use btsim_core::attack_resolution::has_targeting_computer;
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::damage_resolution::destroy_slot_quietly;
use btsim_core::equipment::{EquipmentDb, Slot};
use btsim_core::mech_state::{compute_heat_dissipation, Mech};
use btsim_core::mtf_parser::parse_mtf;
use btsim_core::smoke::probe;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// One unit of the pack (`data/meks.zip`), as a battle of one.
fn battle_of(unit: &str) -> Battle {
    let out = std::process::Command::new("unzip").args(["-p", root().join("data/meks.zip").to_str().unwrap(), unit]).output().unwrap();
    assert!(out.status.success(), "{unit} is not in the pack");
    let mut log = String::new();
    let m: Mech = parse_mtf(EquipmentDb::shared(), &String::from_utf8_lossy(&out.stdout), &mut log).unwrap();
    assert!(!log.contains("WARNING: expected"), "{unit}: a multi-slot item was cut short: {log}");
    let defaults: serde_json::Value = serde_json::from_str(&fs::read_to_string(root().join("engine/defaults/config.json")).unwrap()).unwrap();
    let board = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
    Battle::new(Config::from_json(&defaults), board, vec![m], Box::new(TapeDice::new(vec![])))
}

/// (location, slot index) of every slot whose item's name contains `part`, first item's slots first.
fn slots_of(b: &Battle, part: &str) -> Vec<(String, usize)> {
    let m = &b.units[0];
    let mut first: Option<usize> = None;
    let mut found = Vec::new();
    for (loc, slots) in &m.crits {
        for (i, s) in slots.iter().enumerate() {
            if let Slot::Item(id) = s {
                if m.items[*id].name.replace(' ', "").contains(part) && first.is_none_or(|f| f == *id) {
                    first = Some(*id);
                    found.push((loc.clone(), i));
                }
            }
        }
    }
    found
}

#[test]
fn an_inner_sphere_double_sink_is_one_item_of_three_slots() {
    let mut b = battle_of("meks/3050U/Catapult CPLT-K2K.mtf");
    let full = compute_heat_dissipation(&b.units[0]);
    let slots = slots_of(&b, "DoubleHeatSink");
    assert_eq!(slots.len(), 3, "the first Inner Sphere double sink takes 3 slots (Core p.253): {slots:?}");
    destroy_slot_quietly(&mut b, 0, &slots[0].0, slots[0].1);
    assert_eq!(compute_heat_dissipation(&b.units[0]), full - 2, "one hit destroys the sink: 2 points of cooling (Core p.98)");
    for (loc, i) in &slots[1..] {
        destroy_slot_quietly(&mut b, 0, loc, *i);
    }
    assert_eq!(compute_heat_dissipation(&b.units[0]), full - 2, "the other two slots of the same sink cost nothing more");
}

#[test]
fn a_clan_double_sink_is_one_item_of_two_slots() {
    let mut b = battle_of("meks/3050U/Falcon FLC-6C.mtf");
    let full = compute_heat_dissipation(&b.units[0]);
    let slots = slots_of(&b, "DoubleHeatSink");
    assert_eq!(slots.len(), 2, "a Clan double sink takes 2 slots (Core p.254): {slots:?}");
    for (loc, i) in &slots {
        destroy_slot_quietly(&mut b, 0, loc, *i);
    }
    assert_eq!(compute_heat_dissipation(&b.units[0]), full - 2);
}

#[test]
fn one_critical_hit_switches_a_bloodhound_probe_off() {
    let mut b = battle_of("meks/3058Uu/Firestarter FS9-OX.mtf");
    assert!(probe(&b.units[0]).is_some(), "the probe works at full health");
    let slots = slots_of(&b, "Bloodhound");
    assert_eq!(slots.len(), 3, "a Bloodhound takes 3 slots (Core p.250)");
    destroy_slot_quietly(&mut b, 0, &slots[1].0, slots[1].1);
    assert!(probe(&b.units[0]).is_none(), "one hit to any of its slots disables it");
}

#[test]
fn one_critical_hit_switches_a_targeting_computer_off() {
    let mut b = battle_of("meks/3050U/Axman AXM-4D.mtf");
    assert!(has_targeting_computer(&b.units[0]));
    let slots = slots_of(&b, "TargetingComputer");
    assert!(slots.len() > 1, "a targeting computer fills several slots: {slots:?}");
    destroy_slot_quietly(&mut b, 0, &slots[0].0, slots[0].1);
    assert!(!has_targeting_computer(&b.units[0]), "one hit disables the computer; the other slots must not keep it working");
}

#[test]
fn a_chainsaw_is_one_item_of_five_slots() {
    let b = battle_of("meks/3075/Lumberjack LM1A.mtf");
    let m = &b.units[0];
    let saw = m.items.iter().find(|i| i.name.contains("Chainsaw")).expect("a chainsaw");
    assert_eq!((saw.slots_occupied, saw.slots_needed), (5, Some(5)), "{:?}", m.items.iter().map(|i| (i.name.clone(), i.slots_occupied)).collect::<Vec<_>>());
}
