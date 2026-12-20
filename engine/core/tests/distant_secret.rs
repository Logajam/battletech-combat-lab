//! A distant artillery shot keeps its target hex secret until it lands (Core p.182: the player "secretly" records it; the owner, 2026-12-20). The
//! log every viewer reads (the other side's combat report, a watcher's feed) must not name the hex when the shot is announced, only when it lands.
//! Input: the 2 v 2 mirror from engine/reference/scenarios.zip.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle() -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("distant_secret_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(1)));
    b.events_on();
    let mut marks = |_: &mut Battle, _: i64, _: &str| {};
    let _ = btsim_core::orchestrator::start_battle(&mut b, 2, &mut marks);
    b
}

#[test]
fn the_announcement_does_not_name_the_hex_and_nothing_else_does_either() {
    let mut b = battle();
    let at = btsim_core::hex_geometry::parse_hex_label("0508").unwrap();
    let before = b.log.lines.len();
    btsim_core::artillery::announce_at(&mut b, 0, 0, at, 8, 10, 0, "standard");
    let lines: Vec<String> = b.log.lines[before..].to_vec();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("DISTANT") && lines[0].contains("secret") && !lines[0].contains("0508"), "{}", lines[0]);
    let events = btsim_core::events::events_json(&b).to_string();
    assert!(!events.contains("0508"), "no event names the hex: {events}");
    assert_eq!(b.pending_artillery.len(), 1, "the shot is kept for next turn, with its hex");
    assert_eq!(b.pending_artillery[0].impact, at);
}
