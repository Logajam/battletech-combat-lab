//! The explosion graphic's events (the owner, 2026-12-19: area-effect weapons get an explosion where they land; artillery and booby traps one big
//! blast to the radius, airburst and Apollo saturation a ripple of small bursts, mines small bursts at ground level). The page draws what the
//! engine's BLAST events say: `what` = the centre hex, `sub` = the style, `n` = the radius in hexes.
//! Input: the 2 v 2 mirror from engine/reference/scenarios.zip.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle() -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("blast_events_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(1)));
    b.events_on();
    b
}

fn hex(l: &str) -> (i64, i64) {
    btsim_core::hex_geometry::parse_hex_label(l).unwrap()
}

fn blasts(b: &Battle) -> Vec<(String, String, i64)> {
    btsim_core::events::events_json(b).as_array().unwrap().iter().filter(|e| e["k"] == "BLAST")
        .map(|e| (e["w"].as_str().unwrap_or("").to_string(), e["s"].as_str().unwrap_or("").to_string(), e["n"].as_i64().unwrap_or(0))).collect()
}

#[test]
fn an_artillery_landing_in_a_hex_is_one_big_blast_there() {
    let mut b = battle();
    btsim_core::artillery::area_strike(&mut b, 0, hex("0505"), hex("0508"), 10, 0, None);
    let got = blasts(&b);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].1, "big");
    assert_eq!(got[0].2, 0, "no splash: only its own hex");
    let mut b = battle();
    btsim_core::artillery::area_strike(&mut b, 0, hex("0505"), hex("0508"), 10, 1, None);
    assert_eq!(blasts(&b)[0].2, 1, "splash one hex out: the blast grows to radius 1");
}

#[test]
fn a_shell_on_the_unit_it_was_aimed_at_names_it_the_page_showed_that_blast_with_the_arrow() {
    let mut b = battle();
    btsim_core::artillery::area_strike(&mut b, 0, hex("0505"), hex("0508"), 10, 1, Some(0));
    assert_eq!(blasts(&b).len(), 1);
    let ev = btsim_core::events::events_json(&b);
    assert!(ev.as_array().unwrap().iter().any(|e| e["k"] == "BLAST" && e.get("o").is_some()), "{ev}");
}
