// MASC / supercharger on the play page (the owner, 2026-12-02; Core pp.45, 204): the movement screen offers every hex the working systems could
// reach and says how many of them each hex needs; the systems are named with the destination and rolled only if the move needs them.
use btsim_core::play_session::Game;
use btsim_core::scenario::Scenario;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

fn scenario(name: &str) -> Scenario {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("boost_choice_{}_{}_{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst), name));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), &format!("{}/*", name), "-d", dir.to_str().unwrap()]).status().unwrap().success());
    Scenario::load(&dir.join(name))
}

/// Answer everything plainly until the first movement question of a unit that has a working MASC / supercharger; return (game, seq, request).
fn first_boost_question(name: &str) -> (Arc<Game>, u64, Value) {
    let sc = scenario(name);
    let b = sc.battle(Box::new(btsim_core::dice::PcgDice::new(1)));
    let teams: Vec<String> = b.units.iter().filter_map(|u| u.team.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    let game = Game::start(Arc::new(sc), 1, teams, Value::Null, None);
    for _ in 0..600 {
        let p = game.poll(Duration::from_secs(60));
        match p["state"].as_str().unwrap() {
            "done" | "failed" => break,
            "waiting" => continue,
            _ => {}
        }
        let (seq, r) = (p["seq"].as_u64().unwrap(), p["request"].clone());
        if r["kind"] == "movement" && r["boost"]["systems"].as_array().is_some_and(|s| !s.is_empty()) {
            return (game, seq, r);
        }
        let ans = match r["kind"].as_str().unwrap() {
            "deploy" => json!({"hex": r["hexes"][0], "facing": "N"}),
            "move_order" => json!({"unit": r["candidates"][0]}),
            "fire_order" => json!({"unit": r["candidates"][0]}),
            "movement" => json!({"stay": true}),
            "target" => json!({"target": null}),
            "declaration" => json!({"weapons": []}),
            "physical" => json!({"kind": null}),
            "stand_up" => json!({"stand": true}),
            "boost" | "jump_boost" => json!({"use": false}),
            "spot" | "tag" => json!({"target": null}),
            "end_phase" => json!({}),
            k => panic!("unknown kind {}", k),
        };
        game.answer(seq, ans).unwrap();
    }
    panic!("no unit with a MASC / supercharger was asked to move");
}

fn opt(r: &Value, boost: i64) -> Option<Value> {
    r["options"].as_array().unwrap().iter().filter(|o| o["mode"] == "Run" && o["boost"] == boost).max_by_key(|o| o["mp"].as_i64().unwrap()).cloned()
}

#[test]
fn hexes_beyond_the_plain_run_are_offered_and_marked() {
    let (_g, _seq, r) = first_boost_question("cov_masc_always");
    let run = r["run"].as_i64().unwrap();
    let by = r["boost"]["run"].as_array().unwrap();
    assert_eq!(by[0].as_i64().unwrap(), run, "`run` is the plain Running MP");
    assert!(by[1].as_i64().unwrap() > run, "a MASC gives more");
    assert_eq!(by[1], by[2], "one system: a second booster adds nothing");
    let far = opt(&r, 1).expect("a hex that needs the MASC is offered");
    assert!(far["mp"].as_i64().unwrap() > run && far["mp"].as_i64().unwrap() <= by[1].as_i64().unwrap());
    assert!(r["options"].as_array().unwrap().iter().all(|o| o["boost"] != 2), "no hex needs a second system the unit lacks");
    assert!(opt(&r, 0).is_some(), "ordinary hexes need nothing");
    // every hex within the plain run is marked 0
    assert!(r["options"].as_array().unwrap().iter().filter(|o| o["mp"].as_i64().unwrap() <= run).all(|o| o["boost"] == 0));
}

#[test]
fn a_move_that_needs_no_booster_never_rolls_one() {
    let (g, seq, r) = first_boost_question("cov_masc_always");
    let o = opt(&r, 0).unwrap();
    // naming the MASC anyway changes nothing: it is not switched on for nothing
    g.answer(seq, json!({"hex": o["hex"], "facing": o["facing"], "mode": o["mode"], "boost": ["masc"]})).unwrap();
    let next = g.poll(Duration::from_secs(60));
    assert!(next["request"]["error"].is_null(), "{}", next["request"]["error"]);
    assert!(!next["request"]["log"].to_string().contains("MASC (turn"), "no MASC roll: {}", next["request"]["log"]);
}

#[test]
fn a_move_that_needs_the_masc_rolls_it_after_the_choice_and_a_failure_asks_again() {
    let (g, seq, r) = first_boost_question("cov_masc_always");
    let far = opt(&r, 1).unwrap();
    // a system the unit does not have is refused with a reason
    g.answer(seq, json!({"hex": far["hex"], "facing": far["facing"], "mode": "Run", "boost": ["supercharger"]})).unwrap();
    let again = g.poll(Duration::from_secs(60));
    assert!(again["request"]["error"].as_str().unwrap_or("").contains("not working"), "{}", again["request"]["error"]);
    let seq2 = again["seq"].as_u64().unwrap();
    // naming nothing: the rules' default picks the system (here the only one)
    g.answer(seq2, json!({"hex": far["hex"], "facing": far["facing"], "mode": "Run"})).unwrap();
    let next = g.poll(Duration::from_secs(60));
    let log = next["request"]["log"].to_string();
    assert!(log.contains("MASC (turn 1 in a row)"), "the MASC was rolled: {}", log);
    if log.contains("FAILS") {
        assert_eq!(next["request"]["kind"], "movement", "after a failed roll the move is asked again");
        assert!(next["request"]["error"].as_str().unwrap().contains("failed"), "{}", next["request"]["error"]);
        assert!(next["request"]["boost"].is_null(), "no second try: the system was used this turn");
        let plain = next["request"]["run"].as_i64().unwrap();
        assert!(next["request"]["options"].as_array().unwrap().iter().filter(|o| o["mode"] == "Run").all(|o| o["mp"].as_i64().unwrap() <= plain));
    } else {
        assert_ne!(next["request"]["kind"], "movement", "the move was made");
    }
}
