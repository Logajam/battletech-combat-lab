//! Forced withdrawal (Core p.230) with the Core list of crippling damage (Core p.228); code review G-B3, the owner 2026-12-11: "Core
//! list, switch off". Off: nothing happens. On: a crippled 'Mech withdraws (no standing still, ends closer to its home edge), leaves
//! the battlefield from its home edge, and surrenders after two turns in a row it could not get closer.
//! Input: the 2 v 2 mirror (Griffins and Hunchbacks) from engine/reference/scenarios.zip, on a flat open board.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::move_options::{movement_options, PathNotes};
use btsim_core::scenario::Scenario;
use btsim_core::withdrawal;
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Red 1 at 0510 facing N, its home edge the N row; the others far away.
fn battle(on: bool) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("forced_withdrawal_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(3)));
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    b.board_changed();
    b.cfg.set("FORCED_WITHDRAWAL", json!(on));
    b.units[0].hex = Some("0510".into());
    b.units[0].facing = "N".into();
    b.units[1].hex = Some("1501".into());
    b.units[2].hex = Some("0115".into());
    b.units[3].hex = Some("1515".into());
    let row: Vec<String> = (1..=b.board.width).map(|c| format!("{:02}01", c)).filter(|l| b.board.hexes.contains_key(l)).collect();
    b.units[0].home_edge_row = Some(row);
    b
}

#[test]
fn two_engine_hits_cripple_only_with_the_switch_on() {
    let mut b = battle(false);
    b.units[0].engine_hits = 2;
    withdrawal::check_all(&mut b);
    assert!(!b.units[0].withdrawing, "switch off: no withdrawal");
    let mut b = battle(true);
    withdrawal::check_all(&mut b);
    assert!(!b.units[0].withdrawing, "undamaged: not crippled");
    b.units[0].engine_hits = 2;
    withdrawal::check_all(&mut b);
    assert!(b.units[0].withdrawing, "two engine hits cripple (Core p.228)");
}

#[test]
fn a_side_torso_with_a_standard_engine_gets_one_roll() {
    let mut b = battle(true);
    b.units[0].locations.get_mut("Left Torso").unwrap().destroyed = true;
    withdrawal::check_all(&mut b);
    assert!(b.units[0].withdraw_torso_rolled, "the Core p.228 Piloting Skill Roll is made when the torso is lost");
    let saved = b.units[0].withdraw_torso_saved;
    assert_eq!(b.units[0].withdrawing, !saved);
    // a second torso cannot be ignored
    b.units[0].locations.get_mut("Right Torso").unwrap().destroyed = true;
    withdrawal::check_all(&mut b);
    assert!(b.units[0].withdrawing);
}

#[test]
fn a_withdrawing_unit_only_gets_moves_that_end_closer_to_home() {
    let mut b = battle(true);
    let d0 = withdrawal::edge_distance(&b, 0, "0510").unwrap();
    let dist = |b: &Battle, s: &(i64, i64, i64, i64, &str, i64)| withdrawal::edge_distance(b, 0, &btsim_core::hex_geometry::hex_label(s.0, s.1).unwrap()).unwrap();
    let mut notes = PathNotes::default();
    let free = movement_options(&b, 0, None, None, true, &mut notes);
    assert!(free.iter().any(|s| s.4 == "Stand Still"));
    assert!(free.iter().any(|s| dist(&b, s) > d0), "unrestricted, it may move away from its edge");
    b.units[0].withdrawing = true;
    let mut notes = PathNotes::default();
    let states = movement_options(&b, 0, None, None, true, &mut notes);
    assert!(!states.is_empty());
    for s in &states {
        assert_ne!(s.4, "Stand Still", "may not stand still");
        assert!(dist(&b, s) < d0, "{:?} does not end closer to the home edge", s);
    }
}

#[test]
fn leaving_from_the_home_edge_and_surrender() {
    let mut b = battle(true);
    b.units[0].withdrawing = true;
    assert!(!withdrawal::leaves_battlefield(&mut b, 0), "not on its edge yet");
    b.units[0].hex = Some("0501".into());
    assert!(withdrawal::leaves_battlefield(&mut b, 0));
    assert!(b.units[0].destroyed && b.units[0].hex.is_none());

    let mut b = battle(true);
    b.units[0].withdrawing = true;
    withdrawal::after_move(&mut b, 0, Some("0510"));
    withdrawal::end_phase(&mut b, 0);
    assert!(!b.units[0].destroyed, "one turn without getting closer is not enough");
    withdrawal::after_move(&mut b, 0, Some("0510"));
    withdrawal::end_phase(&mut b, 0);
    assert!(b.units[0].destroyed, "two turns in a row: it surrenders");
}
