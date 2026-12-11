//! The optional Initiative Die (Core p.39; switch INITIATIVE_DIE, off by default; code review G-A5): the side that loses Initiative holds a die
//! showing 1 and adds it to its next roll; each further loss turns it up by 1 to at most 6; when it wins it gives the die up and the other side
//! starts one at 1. Off, the rolls are plain 2D6 and no die is kept.
//! Input: the 2 v 2 mirror from engine/reference/scenarios.zip.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::forces;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle(seed: u64) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("initiative_die_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(seed)))
}

fn teams(b: &Battle) -> Vec<String> {
    let all: Vec<usize> = (0..b.units.len()).collect();
    forces::team_names(b, &all)
}

#[test]
fn off_keeps_no_die() {
    let mut b = battle(1);
    b.cfg.set("INITIATIVE_DIE", serde_json::json!(false));
    let t = teams(&b);
    for _ in 0..5 {
        forces::turn_initiative_order(&mut b, &t);
    }
    assert!(b.initiative_die.is_empty());
}

#[test]
fn the_loser_holds_the_die_and_turns_it_up_until_it_wins() {
    for seed in 1..20 {
        let mut b = battle(seed);
        b.cfg.set("INITIATIVE_DIE", serde_json::json!(true));
        let t = teams(&b);
        assert_eq!(t.len(), 2);
        let mut last_loser: Option<String> = None;
        for _ in 0..30 {
            let before = b.initiative_die.clone();
            let order = forces::turn_initiative_order(&mut b, &t);
            let (loser, winner) = (order[0].clone(), order[1].clone());
            // the throws shown include the bonus of the side holding the die
            let first = &b.initiative_throws[0];
            for (team, v) in first {
                let bonus = before.get(team).copied().unwrap_or(0);
                assert!((2 + bonus..=12 + bonus).contains(v), "{} rolled {} with +{}", team, v, bonus);
            }
            assert!(!b.initiative_die.contains_key(&winner), "the winner holds no die");
            let expect = if last_loser.as_deref() == Some(loser.as_str()) { (before[&loser] + 1).min(forces::INITIATIVE_DIE_MAX) } else { 1 };
            assert_eq!(b.initiative_die[&loser], expect);
            assert_eq!(b.initiative_die.len(), 1);
            last_loser = Some(loser);
        }
    }
}
