//! Hydra's gear decisions (core/src/hydra_gear.rs, 2026-12-22): it walks round minefields, and it charges a PPC's capacitor only with heat its sinks
//! would have thrown away. Input: the 2 v 2 mirror from engine/reference/scenarios.zip.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::gladiator_bots::GladiatorBots;
use btsim_core::hex_munitions::Minefield;
use btsim_core::orchestrator::{play_on, start_battle};
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle(seed: u64) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("hydra_gear_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(seed)))
}

/// Every third column mined for half its length: how many walks set a mine off.
fn mines_entered(bot: &str) -> usize {
    let mut entered = 0;
    for seed in 1..=3 {
        let mut b = battle(seed);
        for u in 0..b.units.len() {
            b.units[u].bot = bot.into();
        }
        b.cfg.set("MINE_HIT_REPLAN", serde_json::json!(true)); // a mine that hits stops the walk there: the line counted below
        let mut marks = |_: &mut Battle, _: i64, _: &str| {};
        let mut play = start_battle(&mut b, 2, &mut marks);
        let labels: Vec<String> = b.board.hexes.keys().cloned().collect();
        for l in labels {
            let (x, y) = btsim_core::hex_geometry::parse_hex_label(&l).unwrap();
            if x % 3 == 0 && y % 4 < 2 {
                b.minefields.push(Minefield { hex: l, owner: "Red".into(), clusters: 1, kind: "conventional".into(), armed: 0 });
            }
        }
        play_on(&mut b, &mut GladiatorBots, &mut play, &mut marks);
        // a fall or a push may still put a 'Mech on a mine; what is counted is a mine that stopped a walk
        entered += b.log.lines.iter().filter(|l| l.contains("stopped by a mine")).count();
    }
    entered
}

#[test]
fn hydra_walks_round_the_mines_others_walk_into() {
    let (hydra, gladiator) = (mines_entered("hydra"), mines_entered("gladiator"));
    assert_eq!(hydra, 0, "Hydra walked into a mine");
    assert!(gladiator > 0, "the mines lie where 'Mechs walk ({gladiator})");
}
