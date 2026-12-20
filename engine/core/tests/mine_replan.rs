//! A mine that goes off under a walker stops the move there and the unit plans again from that hex with the MP it has left (the owner,
//! 2026-12-20; Core p.156 says only that the minefield attacks at once; switch MINE_HIT_REPLAN). Also the root cause found on the way: the walk was
//! skipped on a flat board, so no mine ever went off. Input: the 2 v 2 mirror from engine/reference/scenarios.zip with a minefield in every hex.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::gladiator_bots::GladiatorBots;
use btsim_core::hex_munitions::Minefield;
use btsim_core::orchestrator::{play_on, start_battle};
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn mined_log(replan: bool) -> Vec<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("mine_replan_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let sc = Scenario::load(&dir.join("hy_2v2_grass"));
    let mut b: Battle = sc.battle(Box::new(PcgDice::new(3)));
    b.cfg.set("MINE_HIT_REPLAN", serde_json::json!(replan));
    let mut marks = |_: &mut Battle, _: i64, _: &str| {};
    let mut play = start_battle(&mut b, 2, &mut marks);
    let labels: Vec<String> = b.board.hexes.keys().cloned().collect();
    for l in labels {
        b.minefields.push(Minefield { hex: l, owner: "Red".into(), clusters: 1 });
    }
    play_on(&mut b, &mut GladiatorBots, &mut play, &mut marks);
    b.log.lines.clone()
}

#[test]
fn a_mine_hit_stops_the_walk_and_the_unit_picks_again_from_there() {
    let log = mined_log(true);
    let stops = log.iter().filter(|l| l.contains("stopped by a mine")).count();
    let again = log.iter().filter(|l| l.contains("after the mine")).count();
    assert!(log.iter().any(|l| l.contains("minefield attacks") && l.contains("HIT")), "a mine hits somebody on a flat board (the walk is no longer skipped)");
    for (i, l) in log.iter().enumerate().filter(|(_, l)| l.contains("stopped by a mine")).take(2) { eprintln!("{}", log[i.saturating_sub(2)..(i + 4).min(log.len())].join("\n")); let _ = l; }
    assert!(stops > 0 && again > 0, "stops {stops}, new picks {again}");
}

#[test]
fn with_the_switch_off_the_walk_goes_on_as_before() {
    let log = mined_log(false);
    assert!(!log.iter().any(|l| l.contains("stopped by a mine")));
}
