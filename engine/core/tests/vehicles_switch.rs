//! The `VEHICLES` switch (the unit-type groundwork's G7) and saves (G6): switched off, every unit that is no plain 'Mech is refused by name; switched on, a battle
//! with one of every type plays, and what each unit has become is written and read back without a loss.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::mech_state::Mech;
use btsim_core::gladiator_bots::GladiatorBots;
use btsim_core::orchestrator::{play_on, start_battle};
use btsim_core::scenario::{MemoryFiles, Scenario, SetupPaths};
use serde_json::{json, Value};
use std::path::PathBuf;

const PLAIN: &str = "Griffin GRF-1N.mtf";
const BOARD: &str = "16x17_Grassland_1.board";

/// (file, the words of its refusal)
const OTHERS: [(&str, &str); 12] = [
    ("manticore.blk", "tracked"),
    ("lrm_carrier.blk", "tracked"),
    ("cyllaros.mtf", "quadvee"),
    ("phoenix_hawk_lam.mtf", "lam"),
    ("law_platoon.blk", "infantry"),
    ("field_guns_uac10.blk", "infantry"),
    ("golem_rock.blk", "battle armor"),
    ("sylph.blk", "battle armor"),
    ("branth_riders.blk", "infantry"),
    ("centaur.blk", "protomech"),
    ("siren4.blk", "protomech"),
    ("procyon_quad.blk", "protomech"),
];

fn paths() -> SetupPaths {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let read = |p: PathBuf| std::fs::read_to_string(&p).unwrap_or_else(|_| panic!("{} missing", p.display()));
    let mut files: std::collections::HashMap<String, String> =
        OTHERS.iter().map(|(f, _)| (f.to_string(), read(root.join("engine/core/tests/vehicles").join(f)))).collect();
    for f in [PLAIN, BOARD] {
        files.insert(f.to_string(), read(root.join("data").join(f)));
    }
    let defaults = read(root.join("engine/defaults/config.json"));
    let mut paths = SetupPaths::at(&root);
    paths.memory = Some(MemoryFiles { defaults, files });
    paths
}

fn setup(red: &[&str], blue: &[&str], switch: Value, bot: &str) -> Result<Scenario, String> {
    let side = |team: &str, units: &[&str]| units.iter().map(|u| json!({"team": team, "mtf": u, "gunnery": 4, "piloting": 5, "bot": bot})).collect::<Vec<_>>();
    let forces: Vec<Value> = side("Red", red).into_iter().chain(side("Blue", blue)).collect();
    let mut settings = json!({"FORCES": forces, "DEFAULT_BOARD_PATH": BOARD});
    if !switch.is_null() {
        settings["VEHICLES"] = switch;
    }
    Scenario::from_settings(&settings, &paths())
}

#[test]
fn switched_off_every_other_type_is_refused_by_name() {
    assert!(setup(&[PLAIN], &[PLAIN], Value::Null, "gladiator").is_ok());
    for (file, word) in OTHERS {
        for off in [Value::Null, json!(false)] {
            let said = setup(&[PLAIN], &[file], off, "gladiator").err().unwrap_or_else(|| panic!("{file} was let in"));
            assert!(said.contains(word) && said.contains("VEHICLES"), "{file}: {said}");
        }
        assert!(setup(&[PLAIN], &[file], json!(true), "gladiator").is_ok(), "{file}");
    }
}

/// The types can be released one at a time.
#[test]
fn a_list_of_types_lets_in_those_alone() {
    for (file, word) in OTHERS {
        assert_eq!(setup(&[PLAIN], &[file], json!("tracked, infantry"), "gladiator").is_ok(), ["tracked", "infantry"].contains(&word), "{file}");
    }
}

fn saved(b: &Battle) -> Vec<Value> {
    b.units.iter().map(|m| m.to_json(&|u| u.to_string())).collect()
}

/// Six turns with every type on the board, over three bots.
#[test]
fn what_a_battle_makes_of_each_type_survives_a_save() {
    let files: Vec<&str> = OTHERS.iter().map(|(f, _)| *f).collect();
    for (seed, bot) in [(1, "gladiator"), (2, "princess"), (3, "hydra")] {
        let mut b = setup(&files[..6], &files[6..], json!(true), bot).unwrap().battle(Box::new(PcgDice::new(seed)));
        let mut marks = |_: &mut Battle, _: i64, _: &str| {};
        let mut play = start_battle(&mut b, 6, &mut marks);
        play_on(&mut b, &mut GladiatorBots, &mut play, &mut marks); // (each unit's own bot answers)
        assert!(b.units.iter().any(|m| m.turn_number >= 6 || m.destroyed));
        for (m, j) in b.units.iter().zip(saved(&b)) {
            let back = Mech::from_json(&j, &|n| n.parse().unwrap());
            assert_eq!(back.to_json(&|u| u.to_string()), j, "{} with {bot}", m.chassis);
        }
    }
}
