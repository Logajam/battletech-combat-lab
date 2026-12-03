// ONLINE PLAY, step 1 (core/src/seat_link.rs): two machines each run the whole battle, each answering only its own team's
// questions and getting the other team's answers over a `Net`. Both must end with the SAME battle (same end, same history
// record, same order list), and each machine's person must have been asked only about its own team.
// Uses the 2 v 2 mirror from engine/reference/scenarios.zip.
use btsim_core::dice::PcgDice;
use btsim_core::play_session::{play_blocking, Incoming, Link};
use btsim_core::scenario::Scenario;
use btsim_core::seat_link::{self, SeatLink};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

fn two_v_two(test: &str) -> Scenario {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("seat_link_test_{}_{}", std::process::id(), test));
    let ok = std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success();
    assert!(ok, "unzip of the reference scenarios failed");
    Scenario::load(&dir.join("hy_2v2_grass"))
}

/// A scripted person: answers each question put to it the way the play_session test's player does, and keeps what it was asked.
struct Scripted {
    last: Mutex<Value>,
    /// (kind, team, remote) of every question posted to this screen
    seen: Arc<Mutex<Vec<(String, String, bool)>>>,
}

impl Link for Scripted {
    fn post(&self, request: &Value) {
        let team = seat_link::request_team(request).unwrap_or_default();
        self.seen.lock().unwrap().push((request["kind"].as_str().unwrap().to_string(), team, request["remote"] == true));
        *self.last.lock().unwrap() = request.clone();
    }
    fn wait(&self) -> Incoming {
        let r = self.last.lock().unwrap().clone();
        assert!(r["remote"] != true, "the screen was asked to answer the other player's question");
        Incoming::Answer(match r["kind"].as_str().unwrap() {
            "deploy" => json!({"hex": r["hexes"][0], "facing": "N"}),
            "move_order" => json!({"unit": r["candidates"][0]}),
            "fire_order" => json!({"unit": r["candidates"][0]}),
            "movement" => match r["options"].as_array().unwrap().iter().max_by_key(|o| o["mp"].as_i64().unwrap()) {
                Some(o) => json!({"hex": o["hex"], "facing": o["facing"], "mode": o["mode"]}),
                None => json!({"stay": true}),
            },
            "target" => json!({"target": r["enemies"][0]["id"]}),
            "declaration" => json!({"weapons": r["weapons"].as_array().unwrap().iter().filter(|w| w["in_range"] == true && w["needs_twist"] == false).map(|w| w["id"].clone()).collect::<Vec<_>>()}),
            "physical" => json!({"kind": r["kinds"][0]["kind"]}),
            "stand_up" => json!({"stand": true}),
            "boost" => json!({"use": false}),
            "spot" | "tag" => json!({"target": null}),
            "end_phase" => json!({}),
            k => panic!("unknown kind {}", k),
        })
    }
    fn reply(&self, _reply: Value) {}
}

#[test]
fn two_seats_play_one_battle() {
    let sc = Arc::new(two_v_two("two"));
    let b = sc.battle(Box::new(PcgDice::new(1)));
    let mut teams: Vec<String> = Vec::new();
    for u in &b.units {
        let t = u.team.clone().unwrap();
        if !teams.contains(&t) {
            teams.push(t);
        }
    }
    assert_eq!(teams.len(), 2);
    let (net_a, net_b) = seat_link::pair();
    let (net_a, net_b) = (Arc::new(net_a), Arc::new(net_b));
    let mut handles = Vec::new();
    let mut screens = Vec::new();
    for (i, net) in [net_a, net_b].into_iter().enumerate() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        screens.push(seen.clone());
        let (sc, teams, mine) = (sc.clone(), teams.clone(), teams[i].clone());
        handles.push(std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
            let me: Arc<dyn Link> = Arc::new(Scripted { last: Mutex::new(Value::Null), seen });
            let link = Arc::new(SeatLink::new(me, net, &mine));
            play_blocking(link, &sc, 5, &teams, &json!({}), None)
        }).unwrap());
    }
    let ends: Vec<Value> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    for k in ["winner", "turns", "destroyed", "units", "decisions", "replay", "orders"] {
        assert_eq!(ends[0][k], ends[1][k], "the two machines ended with a different '{}'", k);
    }
    assert!(ends[0]["orders"]["events"].as_array().unwrap().len() > 20, "the orders hold the game");
    for (i, seen) in screens.iter().enumerate() {
        let seen = seen.lock().unwrap();
        let (own, other): (Vec<_>, Vec<_>) = seen.iter().partition(|(_, t, remote)| !*remote && *t == teams[i]);
        assert!(own.len() > 5 && other.len() > 5, "seat {} was asked {} own and {} other questions", i, own.len(), other.len());
        assert!(other.iter().all(|(_, t, remote)| *remote && *t != teams[i]), "a question of the other team reached seat {} unmarked", i);
    }
    // and the two-seat battle is the battle the one-machine game plays with both teams human
    eprintln!("two seats: winner {} in {} turns, {} orders", ends[0]["winner"], ends[0]["turns"], ends[0]["orders"]["events"].as_array().unwrap().len());
}
