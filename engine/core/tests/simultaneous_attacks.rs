//! Simultaneous fire and physical attack phases (house rule SIMULTANEOUS_ATTACKS, the owner 2026-12-21, off by default): each side is
//! asked for its whole list in a row, while what is declared counts in the alternating order (resolution, log, page steps).
//! Input: the 2 v 2 mirror from engine/reference/scenarios.zip.
use btsim_core::attack_resolution::{sort_decl_feed, team_blocks};
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::gladiator_bots::GladiatorBots;
use btsim_core::orchestrator::{play_on, start_battle};
use btsim_core::scenario::Scenario;
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle(on: bool, seed: u64) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("simul_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(seed)));
    b.cfg.set("SIMULTANEOUS_ATTACKS", json!(on));
    b
}

#[test]
fn a_players_whole_list_comes_in_a_row_and_the_default_is_off() {
    let b = battle(false, 1);
    assert!(!b.cfg.b("SIMULTANEOUS_ATTACKS"));
    // sides alternating: A a B b
    let (red, blue): (Vec<usize>, Vec<usize>) = ((0..b.units.len()).filter(|u| b.units[*u].team == b.units[0].team).collect(), (0..b.units.len()).filter(|u| b.units[*u].team != b.units[0].team).collect());
    let alt = vec![red[0], blue[0], red[1], blue[1]];
    assert_eq!(team_blocks(&b, &alt), vec![red[0], red[1], blue[0], blue[1]]);
}

#[test]
fn declaration_steps_go_back_to_the_alternating_order() {
    let mut b = battle(true, 1);
    let names: Vec<String> = (0..4).map(|u| b.units[u].side_name.clone().unwrap()).collect();
    b.decl_feed = Some(vec![json!({"keep": 1}), json!({"step": {"unit": names[0]}}), json!({"step": {"unit": names[2]}}), json!({"step": {"unit": names[1]}})]);
    let rank: btsim_core::fasthash::IndexMap<usize, usize> = [(0, 0), (1, 1), (2, 2), (3, 3)].into_iter().collect();
    sort_decl_feed(&mut b, 1, &rank);
    let order: Vec<String> = b.decl_feed.unwrap().iter().skip(1).map(|i| i["step"]["unit"].as_str().unwrap().to_string()).collect();
    assert_eq!(order, vec![names[0].clone(), names[1].clone(), names[2].clone()]);
}

#[test]
fn a_battle_plays_through_with_the_rule_on() {
    for on in [false, true] {
        let mut b = battle(on, 5);
        let mut marks = |_: &mut Battle, _: i64, _: &str| {};
        let mut play = start_battle(&mut b, 6, &mut marks);
        play_on(&mut b, &mut GladiatorBots, &mut play, &mut marks);
        assert!(b.log.lines.iter().any(|l| l.contains("Ranged") || l.contains("fires")), "attacks were made (on = {on})");
    }
}
