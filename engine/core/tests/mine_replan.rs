//! A mine that goes off under a walker stops the move there and the unit plans again from that hex with the MP it has left (the owner,
//! 2026-12-20; Core p.156 says only that the minefield attacks at once; switch MINE_HIT_REPLAN). Also the root cause found on the way: the walk was
//! skipped on a flat board, so no mine ever went off. Input: the 2 v 2 mirror from engine/reference/scenarios.zip with a minefield in every hex.
use btsim_core::attack_resolution::{DeclChoice, DeclCtx};
use btsim_core::battle::Battle;
use btsim_core::fire_modes::Planner;
use btsim_core::dice::PcgDice;
use btsim_core::gladiator_bots::GladiatorBots;
use btsim_core::hex_munitions::Minefield;
use btsim_core::mech_state::ArcAction;
use btsim_core::orchestrator::{play_on, start_battle, BotSet, PathGate};
use btsim_core::physical::PhysOption;
use btsim_core::ranged_combat::Pick;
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
        b.minefields.push(Minefield { hex: l, owner: "Red".into(), clusters: 1, kind: "conventional".into(), armed: 0 });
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

/// Two 'Mechs never end a move in one hex (Core p.48). A mover that falls in a friend's hex pushes the friend out (a domino), stands, and chooses the rest of
/// its move: it must be told where the friend is NOW (`orchestrator::set_move_context`), or it may pick the very hex the friend was pushed into.
struct FallsOnAFriend {
    told: Vec<(Vec<String>, String)>,
}
impl BotSet for FallsOnAFriend {
    fn choose_foe(&mut self, _: &mut Battle, _: usize) -> Option<usize> {
        None
    }
    fn choose_target(&mut self, _: &mut Battle, _: usize) -> Option<usize> {
        None
    }
    fn fire_pick_active(&mut self, _: &mut Battle) -> bool {
        false
    }
    fn fire_pick(&mut self, _: &mut Battle, _: &[usize]) -> usize {
        unreachable!()
    }
    fn choose_declaration(&mut self, _: &mut Battle, _: &DeclCtx, _: &mut Planner, _: usize, _: usize) -> DeclChoice {
        unreachable!()
    }
    fn choose_physical(&mut self, _: &mut Battle, _: usize, _: usize) -> Option<(i64, Vec<PhysOption>, ArcAction)> {
        unreachable!()
    }
    fn records_declared_damage(&self, _: &Battle, _: usize) -> bool {
        false
    }
    fn choose_movement(&mut self, b: &mut Battle, mover: usize, _: usize, _: bool, standup_mp: Option<i64>, _: Option<&[String]>) -> (Option<Pick>, String, PathGate) {
        if standup_mp.is_some() {
            let held = b.units[mover].other_unit_hexes.clone().unwrap();
            self.told.push((held.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect(), b.units[1].hex.clone().unwrap()));
            return (None, "stays".into(), PathGate::default());
        }
        let pick = Pick { hex: "0507".into(), facing: "N".into(), mode: "Run".into(), fc: 2, mp_spent: 3, charge: false, dfa: false, route: None, entry: None, stand: None, on: None };
        (Some(pick), "through the friend's hex".into(), PathGate { psrs: Some(1), hazard: None })
    }
}

#[test]
fn a_mover_is_told_where_a_pushed_friend_went() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("mine_replan_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let sc = Scenario::load(&dir.join("hy_2v2_grass"));
    let mut seen = 0;
    for seed in 1..=40 {
        let mut b: Battle = sc.battle(Box::new(PcgDice::new(seed)));
        b.board.hexes.get_mut("0508").unwrap().features.0.insert("rubble".into(), vec!["1".into()]);
        b.board.psr_terrain = Default::default();
        b.board_changed();
        for (u, hex) in ["0509", "0508", "1501", "1502"].iter().enumerate() {
            b.units[u].hex = Some(hex.to_string());
            b.units[u].facing = "N".into();
        }
        let mut bots = FallsOnAFriend { told: Vec::new() };
        btsim_core::orchestrator::phase_movement(&mut b, &mut bots, 0, 2, 1, true);
        for (held, friend) in bots.told {
            assert!(held.contains(&friend) && !held.contains(&"0508".to_string()), "seed {seed}: the friend is in {friend}, the mover is told {held:?}");
            seen += 1;
        }
    }
    assert!(seen > 0, "the mover fell on its friend and chose again");
}
