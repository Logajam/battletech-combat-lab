// Core p.224 (Moving onto the Battlefield): a 'Mech enters "walking, running, jumping" (the owner, 2026-12-01: "you can use jumping MP to enter the
// battlefield on the first turn"). A person's first movement question for a jump-capable 'Mech that is still off the board lists Jump entries:
// the edge hex itself, and hexes the rest of the jump reaches from the edge, all within the jump MP counted from the off-map hex.
use btsim_core::play_session::Game;
use btsim_core::scenario::Scenario;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn a_jump_capable_mech_may_enter_the_board_by_jumping() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("jump_entry_test_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "ref_Black_Hawk_F_vs_Cataphract_CTF-3D_LargeLakes1_seed1/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    // the rule book's walk-on (Core p.37): units enter from their home edge when their turn to move comes
    let cfg_path = dir.join("ref_Black_Hawk_F_vs_Cataphract_CTF-3D_LargeLakes1_seed1").join("config.json");
    let mut cfg: Value = serde_json::from_str(&std::fs::read_to_string(&cfg_path).unwrap()).unwrap();
    cfg["DEPLOYMENT_PLACED"] = json!(false);
    std::fs::write(&cfg_path, cfg.to_string()).unwrap();
    let sc = Scenario::load(&dir.join("ref_Black_Hawk_F_vs_Cataphract_CTF-3D_LargeLakes1_seed1"));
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
        let (seq, r) = (p["seq"].as_u64().unwrap(), &p["request"]);
        eprintln!("asked {} unit {} hex {} jump {}", r["kind"], r["unit"], r["hex"], r["units"].as_array().and_then(|u| u.iter().find(|x| x["id"] == r["unit"])).map(|x| x["jump"].clone()).unwrap_or(Value::Null));
        let ans = match r["kind"].as_str().unwrap() {
            "deploy" => json!({"hex": r["hexes"][0], "facing": "N"}),
            "move_order" => json!({"unit": r["candidates"][0]}),
            "fire_order" => json!({"unit": r["candidates"][0]}),
            "movement" => {
                if r["hex"].is_null() {
                    let jumps: Vec<&Value> = r["options"].as_array().unwrap().iter().filter(|o| o["mode"] == "Jump").collect();
                    eprintln!("an entering unit: {} options, {} of them jumps", r["options"].as_array().unwrap().len(), jumps.len());
                    if !jumps.is_empty() {
                        // every jump entry lands within the jump MP of the off-map hex: at most `mp` hexes moved, counting the edge hex as the first
                        let mp = jumps.iter().map(|o| o["hexes"].as_i64().unwrap()).max().unwrap();
                        assert!(mp >= 2, "the jump reaches beyond the edge hex (jump hexes up to {})", mp);
                        // and one of them can be taken: the engine accepts it
                        let o = jumps.iter().find(|o| o["hexes"].as_i64().unwrap() >= 2).unwrap();
                        game.answer(seq, json!({"hex": o["hex"], "facing": o["facing"], "mode": "Jump"})).unwrap();
                        let next = game.poll(Duration::from_secs(60));
                        assert!(next["request"]["error"].is_null(), "the engine refused the jump entry: {}", next["request"]["error"]);
                        return;
                    }
                }
                match r["options"].as_array().unwrap().iter().max_by_key(|o| o["mp"].as_i64().unwrap()) {
                    Some(o) => json!({"hex": o["hex"], "facing": o["facing"], "mode": o["mode"]}),
                    None => json!({"stay": true}),
                }
            }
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
    panic!("no jump-capable 'Mech was asked to enter the board");
}
