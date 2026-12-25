//! COMBAT LAB CL1 (INTEGRATION__COMBAT_LAB_SPECS.md): a scenario built by Rust from settings alone must equal the one
//! the Python built. For every fixture, the settings that differ from engine/defaults/config.json are handed to
//! `Scenario::from_settings`; its units and board must equal the fixture's units.json and board.json exactly.
use std::fs;
use std::path::PathBuf;

use btsim_core::scenario::{Scenario, SetupPaths};
use serde_json::Value;

fn read_json(p: &PathBuf) -> Value {
    serde_json::from_str(&fs::read_to_string(p).unwrap()).unwrap()
}

/// The first place two JSON values differ, as a path.
fn first_diff(a: &Value, b: &Value, path: &str) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            // fields are read by name, so their order inside an object does not matter (the roster's order does, and is
            // checked on its own below)
            // 2026-12-10 (the owner: "Fix the minimum ranges"): the Rust tables now give the Silver Bullet and Improved Heavy Gauss
            // rifles their minimum range; the frozen Python answer key has none. That one field may be missing on the old side.
            let known_new = |k: &String| path.ends_with("/weapon_range") && k == "min";
            if let Some(k) = x.keys().find(|k| !y.contains_key(*k) && !known_new(k)).or_else(|| y.keys().find(|k| !x.contains_key(*k))) {
                return Some(format!("{}/{}: in one and not the other", path, k));
            }
            x.iter().filter(|(k, _)| y.contains_key(*k)).find_map(|(k, v)| first_diff(v, &y[k], &format!("{}/{}", path, k)))
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x.iter().zip(y).enumerate().find_map(|(i, (v, w))| first_diff(v, w, &format!("{}[{}]", path, i))),
        _ if a == b => None,
        // 2026-12-16 (the owner: "The weapons have basic functionality, they should be included"): the 'Mech mortars, HVACs, iATMs, nail /
        // rivet gun, TSEMPs, reactive armor and the 'Mech Taser lost the "special rules not yet fully modeled" mark that the frozen
        // Python answer key still carries. A mark taken off (rust false, python true) is that change, not a difference.
        (Value::Bool(false), Value::Bool(true)) if path.ends_with("/special_rules") => None,
        // 2026-12-17 (the owner: "Check and fix. Solve problems, not issues."): a multi-slot item (double heat sink, probe, saw,
        // targeting computer ...) is ONE item that fills its slots; the frozen Python answer key makes one item of 1 slot per line.
        // The same item now says how many slots it fills (rust more than python's 1), and the Inner Sphere machine gun array weighs 0.5 (Core p.253).
        (Value::Number(x), Value::Number(y)) if (path.contains("/crits/") || path.contains("/equipment_systems/")) && (path.ends_with("/slots_occupied") || path.ends_with("/slots_needed")) && y.as_i64() == Some(1) && x.as_i64().is_some_and(|n| n > 1) => None,
        // (an item is addressed by its FIRST slot, "Left Torso#2", so a later slot of it names the first, not its own line)
        (Value::String(x), Value::String(y)) if path.ends_with("/_addr") && addr_of_first_slot(x, y) => None,
        (Value::Number(x), Value::Number(y)) if path.contains("/crits/") && path.ends_with("/tonnage") && x.as_f64() == Some(0.5) && y.as_f64() == Some(0.25) => None,
        _ => Some(format!("{}: rust {} python {}", path, a.to_string().chars().take(120).collect::<String>(), b.to_string().chars().take(120).collect::<String>())),
    }
}

/// "Left Torso#2" (rust) against "Left Torso#4" (python): the same location, rust's slot index at or before python's.
fn addr_of_first_slot(rust: &str, python: &str) -> bool {
    match (rust.rsplit_once('#'), python.rsplit_once('#')) {
        (Some((l1, i1)), Some((l2, i2))) => l1 == l2 && matches!((i1.parse::<usize>(), i2.parse::<usize>()), (Ok(a), Ok(b)) if a < b),
        _ => false,
    }
}

#[test]
fn scenarios_built_from_settings_equal_the_python_ones() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let paths = SetupPaths::at(&root);
    let defaults = read_json(&paths.defaults);
    let fixtures = root.join("engine").join("fixtures");
    let mut dirs: Vec<PathBuf> = fs::read_dir(&fixtures).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.join("units.json").exists() && p.join("config.json").exists()).collect();
    dirs.sort();
    let mut failures = Vec::new();
    for d in &dirs {
        let name = d.file_name().unwrap().to_string_lossy().to_string();
        let cfg = read_json(&d.join("config.json"));
        let mut settings = serde_json::Map::new();
        for (k, v) in cfg.as_object().unwrap() {
            if k != "_ACTIVE_RNG" && defaults.get(k) != Some(v) {
                settings.insert(k.clone(), v.clone());
            }
        }
        let built = match std::panic::catch_unwind(|| Scenario::from_settings(&Value::Object(settings.clone()), &paths)) {
            Ok(Ok(s)) => s,
            Ok(Err(e)) => {
                failures.push(format!("{}: {}", name, e));
                continue;
            }
            Err(_) => {
                failures.push(format!("{}: PANIC", name));
                continue;
            }
        };
        let want = read_json(&d.join("units.json"));
        let (rk, pk): (Vec<&String>, Vec<&String>) = (built.units.as_object().unwrap().keys().collect(), want.as_object().unwrap().keys().collect());
        if rk != pk {
            failures.push(format!("{}: roster order: rust {:?} python {:?}", name, rk, pk));
        } else if let Some(diff) = first_diff(&built.units, &want, "units") {
            failures.push(format!("{}: {}", name, diff));
        } else if let Some(diff) = first_diff(&built.board, &read_json(&d.join("board.json")), "board") {
            failures.push(format!("{}: {}", name, diff));
        }
    }
    for f in &failures {
        eprintln!("FAIL {}", f);
    }
    eprintln!("{} of {} fixtures built the same", dirs.len() - failures.len(), dirs.len());
    assert!(failures.is_empty());
}
