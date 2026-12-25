// Walking on is the default (Core p.37; the owner, 2026-12-10), and a person's walk-on move draws a route like any other
// (`drawn_route::entry_chain` / `finish_entry`): waypoints from the edge, the entering step counted, the route walked as drawn.
use btsim_core::play_session::Game;
use btsim_core::scenario::Scenario;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn a_unit_walking_on_can_be_given_waypoints_and_walks_the_route_drawn() {
    let name = "ref_Black_Hawk_F_vs_Cataphract_CTF-3D_LargeLakes1_seed1";
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("entry_route_test_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), &format!("{}/*", name), "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let cfg_path = dir.join(name).join("config.json");
    let mut cfg: Value = serde_json::from_str(&std::fs::read_to_string(&cfg_path).unwrap()).unwrap();
    cfg["DEPLOYMENT_PLACED"] = json!(false);
    std::fs::write(&cfg_path, cfg.to_string()).unwrap();
    let sc = Scenario::load(&dir.join(name));
    let b = sc.battle(Box::new(btsim_core::dice::PcgDice::new(1)));
    let team = b.units[0].team.clone().unwrap();
    let game = Game::start(Arc::new(sc), 3, vec![team], Value::Null, None);
    let mut drawn: Option<(u64, String)> = None; // (unit, the hex the drawn route ends on)
    for _ in 0..400 {
        let p = game.poll(Duration::from_secs(60));
        match p["state"].as_str().unwrap() {
            "done" | "failed" => break,
            "waiting" => continue,
            _ => {}
        }
        let (seq, r) = (p["seq"].as_u64().unwrap(), &p["request"]);
        if let Some((unit, hex)) = &drawn {
            // the question after the drawn entry: the unit stands where the route ended
            assert!(r["error"].is_null(), "the engine refused the drawn entry: {}", r["error"]);
            if let Some(u) = r["units"].as_array().and_then(|us| us.iter().find(|x| x["id"].as_u64() == Some(*unit))) {
                assert_eq!(u["hex"].as_str(), Some(hex.as_str()), "the unit stands on the last hex of the route it drew");
                return;
            }
        }
        let ans = match r["kind"].as_str().unwrap() {
            "deploy" => json!({"hex": r["hexes"][0], "facing": "N"}),
            "move_order" => json!({"unit": r["candidates"][0]}),
            "fire_order" => json!({"unit": r["candidates"][0]}),
            "movement" if r["hex"].is_null() && drawn.is_none() => {
                let unit = r["unit"].as_u64().unwrap();
                let walks: Vec<&Value> = r["options"].as_array().unwrap().iter().filter(|o| o["mode"] == "Walk").collect();
                let mid = walks.iter().max_by_key(|o| o["mp"].as_i64().unwrap()).unwrap();
                let via = mid["hex"].as_str().unwrap();
                let way = game.query(json!({"q": "way", "unit": unit, "waypoints": [via]}), Duration::from_secs(60));
                assert!(way["error"].is_null(), "a waypoint is allowed for a unit walking on: {}", way["error"]);
                assert!(way["legs"].as_array().is_some_and(|l| l.len() >= 1), "the route has its legs, the entering step first: {}", way);
                assert_eq!(way["legs"].as_array().unwrap().last().unwrap()["hex"].as_str(), Some(via), "the route reaches the waypoint");
                let end = way["reach"].as_array().unwrap().iter().find(|o| o["mode"] == "Walk").expect("somewhere to go on to from the waypoint");
                // the entering step's MP count: the way to the waypoint costs at least the first leg
                assert!(way["legs"][0]["mp"].as_i64().unwrap() >= 1, "the entering step costs MP");
                drawn = Some((unit, end["hex"].as_str().unwrap().to_string()));
                json!({"hex": end["hex"], "facing": end["facing"], "mode": end["mode"], "waypoints": [via, end["hex"]]})
            }
            "movement" => match r["options"].as_array().unwrap().iter().max_by_key(|o| o["mp"].as_i64().unwrap()) {
                Some(o) => json!({"hex": o["hex"], "facing": o["facing"], "mode": o["mode"]}),
                None => json!({"stay": true}),
            },
            "target" => json!({"target": r["enemies"][0]["id"]}),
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
    panic!("no unit was asked to walk on and draw a route");
}

// The owner, 2026-12-21: entering to reach a hill hex that two edge hexes can reach (they differ in the final facing), with no waypoint of
// the player's yet: the destination tapped is the only waypoint, and its facings must be every facing ANY entry makes (the lit options), not
// only those of the cheapest entry. Cause: `way` searched on from the cheapest start alone.
#[test]
fn a_destination_offers_the_facings_of_every_entry_that_reaches_it() {
    let name = "ref_Black_Hawk_F_vs_Cataphract_CTF-3D_LargeLakes1_seed1";
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("entry_route_union_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), &format!("{}/*", name), "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let cfg_path = dir.join(name).join("config.json");
    let mut cfg: Value = serde_json::from_str(&std::fs::read_to_string(&cfg_path).unwrap()).unwrap();
    cfg["DEPLOYMENT_PLACED"] = json!(false);
    std::fs::write(&cfg_path, cfg.to_string()).unwrap();
    let sc = Scenario::load(&dir.join(name));
    let b = sc.battle(Box::new(btsim_core::dice::PcgDice::new(1)));
    let team = b.units[0].team.clone().unwrap();
    let game = Game::start(Arc::new(sc), 3, vec![team], Value::Null, None);
    for _ in 0..400 {
        let p = game.poll(Duration::from_secs(60));
        match p["state"].as_str().unwrap() {
            "done" | "failed" => break,
            "waiting" => continue,
            _ => {}
        }
        let r = &p["request"];
        match r["kind"].as_str().unwrap() {
            "deploy" => { game.answer(p["seq"].as_u64().unwrap(), json!({"hex": r["hexes"][0], "facing": "N"})).unwrap(); }
            "move_order" => { game.answer(p["seq"].as_u64().unwrap(), json!({"unit": r["candidates"][0]})).unwrap(); }
            "fire_order" => { game.answer(p["seq"].as_u64().unwrap(), json!({"unit": r["candidates"][0]})).unwrap(); }
            "movement" if r["hex"].is_null() => {
                let unit = r["unit"].as_u64().unwrap();
                let opts = r["options"].as_array().unwrap();
                let mut checked = 0;
                let mut hexes: Vec<&str> = opts.iter().filter(|o| o["mode"] == "Walk").map(|o| o["hex"].as_str().unwrap()).collect();
                hexes.sort();
                hexes.dedup();
                for h in hexes {
                    let way = game.query(json!({"q": "way", "unit": unit, "waypoints": [h]}), Duration::from_secs(60));
                    assert!(way["error"].is_null(), "{}: {}", h, way["error"]);
                    let facings = |list: &Vec<Value>| -> std::collections::BTreeSet<String> { list.iter().filter(|o| o["hex"] == h && o["mode"] == "Walk").map(|o| o["facing"].as_str().unwrap().to_string()).collect() };
                    let lit = facings(opts);
                    let got = facings(way["reach"].as_array().unwrap());
                    assert!(got.is_superset(&lit), "{}: the way query offers {:?}, the lit options {:?}", h, got, lit);
                    checked += 1;
                }
                assert!(checked > 0);
                return;
            }
            _ => panic!("unexpected question {}", r["kind"]),
        }
    }
    panic!("never asked a walk-on move");
}
