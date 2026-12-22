//! STANDING UP KEEPS THE DECLARED MODE (Core pp.44, 51; the owner, 2026-12-22): a prone 'Mech declares walk or run before its first attempt, and
//! that mode holds for the attempts, for the rest of its move, for its heat and for its to-hit modifier, whether it gets up or not. Input: the
//! 2 v 2 mirror (engine/reference/scenarios.zip).
use btsim_core::attack_resolution::{DeclChoice, DeclCtx};
use btsim_core::battle::{Battle, UnitId};
use btsim_core::dice::PcgDice;
use btsim_core::fire_modes::Planner;
use btsim_core::gladiator_bots::GladiatorBots;
use btsim_core::human_bots::{Controller, HumanBots, PassThrough, PhysicalChoice};
use btsim_core::mech_state::{compute_running_mp, compute_walk_mp};
use btsim_core::orchestrator::{phase_movement, prone_mp_left, PathGate};
use btsim_core::play_session::Game;
use btsim_core::ranged_combat::Pick;
use btsim_core::scenario::Scenario;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

fn two_v_two(test: &str) -> Scenario {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("stand_mode_{}_{}", std::process::id(), test));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    Scenario::load(&dir.join("hy_2v2_grass"))
}

/// Stands its unit in the mode the test names, moves as far as it may afterwards, and notes what it was asked with.
struct Stander {
    walk: bool,
    /// the MP it was offered at each stand question
    offered: Vec<i64>,
    /// (MP left, the modes of every move offered) at each movement question
    moves: Vec<(i64, Vec<&'static str>)>,
}

impl Controller for Stander {
    fn decides_each_stand(&self) -> bool {
        true
    }
    fn stand_up(&mut self, b: &mut Battle, mover: UnitId) -> bool {
        self.offered.push(prone_mp_left(&b.units[mover]));
        true
    }
    fn stands_walking(&mut self, _b: &mut Battle, _mover: UnitId) -> bool {
        self.walk
    }
    fn move_order(&mut self, b: &mut Battle, c: &[UnitId], inner: &mut GladiatorBots) -> UnitId {
        PassThrough.move_order(b, c, inner)
    }
    fn movement(&mut self, b: &mut Battle, mover: UnitId, _: UnitId, _: bool, standup_mp: Option<i64>, _: Option<&[String]>, _: &mut GladiatorBots) -> (Option<Pick>, String, PathGate) {
        let mut notes = Default::default();
        let states = btsim_core::move_options::movement_options(b, mover, standup_mp, None, true, &mut notes);
        let modes: std::collections::BTreeSet<&'static str> = states.iter().map(|s| s.4).collect();
        self.moves.push((standup_mp.unwrap_or(-1), modes.into_iter().collect()));
        let opts = btsim_core::move_options::prepare_options(b, mover, &states);
        let far = opts.iter().max_by_key(|o| (o.fc, -o.mp_spent)).map(|o| o.pick());
        (far, "the farthest".into(), PathGate::default())
    }
    fn target(&mut self, b: &mut Battle, a: UnitId, inner: &mut GladiatorBots) -> Option<UnitId> {
        PassThrough.target(b, a, inner)
    }
    fn declaration(&mut self, b: &mut Battle, ctx: &DeclCtx, p: &mut Planner, a: UnitId, t: UnitId, inner: &mut GladiatorBots) -> DeclChoice {
        PassThrough.declaration(b, ctx, p, a, t, inner)
    }
    fn physical(&mut self, b: &mut Battle, a: UnitId, t: UnitId, inner: &mut GladiatorBots) -> PhysicalChoice {
        PassThrough.physical(b, a, t, inner)
    }
}

/// Unit 0 lies prone at the start of its Movement Phase and stands in `walk` mode; how many attempts it failed is in the log.
fn stand(sc: &Scenario, seed: u64, walk: bool) -> (Battle, HumanBots<Stander>) {
    let mut b = sc.battle(Box::new(PcgDice::new(seed)));
    if b.units[0].hex.is_none() {
        b.units[0].hex = Some("0808".into());
    }
    b.units[0].prone = true;
    let mut bots = HumanBots::new(Stander { walk, offered: vec![], moves: vec![] }, [0usize]);
    phase_movement(&mut b, &mut bots, 0, 1, 1, true);
    (b, bots)
}

#[test]
fn a_walk_stays_a_walk_and_a_run_a_run_failed_attempts_included() {
    let sc = two_v_two("modes");
    let full = compute_walk_mp(&sc.battle(Box::new(PcgDice::new(1))).units[0]);
    let (mut walked_after_failing, mut stayed_down) = (0, 0);
    for seed in 0..60 {
        for walk in [true, false] {
            let (mut b, bots) = stand(&sc, seed, walk);
            let dead = b.is_destroyed(0);
            let m = &b.units[0];
            let (mode, budget) = if walk { ("Walk", compute_walk_mp(m)) } else { ("Run", compute_running_mp(m)) };
            assert!(b.stand_walk.is_none(), "nothing is left behind for the next unit");
            if dead || compute_walk_mp(m) != full {
                continue; // a fall broke a leg actuator: other MP than it declared with
            }
            assert_eq!(m.move_mode, mode, "seed {seed}");
            assert_eq!(m.movement_heat, if walk { 1 } else { 2 }, "heat of a {mode}, seed {seed}");
            let fails = b.log.lines.iter().filter(|l| l.contains("Failed to stand")).count() as i64;
            // each attempt takes 2 MP of the declared mode, and each question offers what is left
            for (i, mp) in bots.ctl.offered.iter().enumerate() {
                assert_eq!(*mp, if i == 0 { compute_running_mp(m) } else { budget - 2 * i as i64 }, "question {i}, {mode}, seed {seed}");
            }
            match bots.ctl.moves.first() {
                Some((left, modes)) => {
                    assert_eq!(*left, budget - 2 * (fails + 1), "{mode}, seed {seed}");
                    assert_eq!(modes, &vec![mode], "every move offered is in the declared mode, seed {seed}");
                    walked_after_failing += (walk && fails > 0) as i64;
                }
                None => stayed_down += 1,
            }
        }
    }
    eprintln!("stand_mode: {walked_after_failing} walked after a failed attempt, {stayed_down} never got to move");
    assert!(walked_after_failing > 0, "some seed fails once, stands and walks on");
}

/// The page's own flow: drop prone, next turn plan the stand (the views of both declarations), declare a walk and see it walk.
#[test]
fn the_page_plans_and_declares_the_mode() {
    let sc = two_v_two("page");
    let team = sc.battle(Box::new(PcgDice::new(1))).units[0].team.clone().unwrap();
    let game = Game::start(Arc::new(sc), 5, vec![team], Value::Null, None);
    let wait = Duration::from_secs(60);
    let mut asked = 0;
    let mut checked = false;
    for _ in 0..2000 {
        let p = game.poll(wait);
        match p["state"].as_str().unwrap() {
            "waiting" => continue,
            "asked" | "question" | "request" => {}
            "done" => break,
            "failed" => panic!("{}", p["error"]),
            _ => {}
        }
        let seq = p["seq"].as_u64().unwrap();
        let r = &p["request"];
        let ans = match r["kind"].as_str().unwrap() {
            "deploy" => json!({"hex": r["hexes"][0], "facing": "N"}),
            "move_order" | "fire_order" => json!({"unit": r["candidates"][0]}),
            "movement" if r["standup_mp"].is_i64() => {
                let modes: std::collections::BTreeSet<&str> = r["options"].as_array().unwrap().iter().map(|o| o["mode"].as_str().unwrap()).collect();
                assert_eq!(modes.into_iter().collect::<Vec<_>>(), vec!["Walk"], "declared a walk");
                checked = true;
                break;
            }
            "movement" => json!({"stay": true, "prone": true}),
            "stand_up" if r["again"] == true => {
                assert_eq!(r["modes"], json!(["Walk"]), "after a failed attempt the mode is locked");
                json!({"stand": true})
            }
            "stand_up" => {
                assert_eq!(r["modes"], json!(["Walk", "Run"]));
                let unit = r["unit"].clone();
                let left = r["run"].as_i64().unwrap() - 2;
                let plan = game.query(json!({"q": "reach", "unit": unit}), wait)["view"].clone();
                let (walk, run) = (plan["walk"].as_i64().unwrap(), plan["run"].as_i64().unwrap());
                assert_eq!(left, run - 2);
                for o in plan["options"].as_array().unwrap() {
                    let mp = o["mp"].as_i64().unwrap();
                    assert_eq!(o["mode"], if mp <= walk - 2 { "Walk" } else { "Run" }, "planning: a walk when it fits ({mp} MP)");
                }
                let forced = game.query(json!({"q": "reach", "unit": unit, "run": true}), wait)["view"].clone();
                assert!(forced["options"].as_array().unwrap().iter().all(|o| o["mode"] == "Run"), "declared a run outright");
                let o = plan["options"].as_array().unwrap().iter().filter(|o| o["mode"] == "Walk").max_by_key(|o| o["hexes"].as_i64()).unwrap().clone();
                let way = game.query(json!({"q": "way", "unit": unit, "waypoints": [o["hex"]]}), wait);
                assert!(way["reach"].as_array().is_some_and(|a| a.iter().any(|x| x["mode"] == "Walk") && a.iter().any(|x| x["mode"] == "Run")), "{way}");
                if asked == 0 {
                    // a walk cannot carry a running move
                    let far = plan["options"].as_array().unwrap().iter().find(|o| o["mode"] == "Run").unwrap().clone();
                    game.answer(seq, json!({"stand": true, "mode": "Walk", "plan": {"hex": far["hex"], "facing": far["facing"], "mode": "Run"}})).unwrap();
                    let again = game.poll(wait);
                    assert!(again["request"]["error"].is_string(), "asked again: {}", again["request"]["error"]);
                    asked += 1;
                    continue;
                }
                json!({"stand": true, "mode": "Walk"})
            }
            "target" => json!({"target": null}),
            "declaration" => json!({"weapons": []}),
            "physical" => json!({"kind": null}),
            "boost" | "jump_boost" => json!({"use": false}),
            "spot" | "tag" => json!({"target": null}),
            "end_phase" => json!({}),
            k => panic!("unknown kind {}", k),
        };
        game.answer(seq, ans).unwrap();
    }
    assert!(checked, "a unit stood up walking and was asked for its move");
}
