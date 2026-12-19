//! Duke, the translation of MakaMek's bot (`duke.rs`): it plays whole battles with its own notes, makes no physical attack (as MakaMek's),
//! is deterministic, plays unlike Gladiator, reads its team's sliders, and orders its moves by MakaMek's roles. Uses the duel and the 4 v 4
//! from engine/reference/scenarios.zip.
use btsim_core::scenario::Scenario;
use serde_json::json;
use std::path::PathBuf;

fn scenario(test: &str, name: &str) -> Scenario {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("duke_test_{}_{}", std::process::id(), test));
    let ok = std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), &format!("{}/*", name), "-d", dir.to_str().unwrap()]).status().unwrap().success();
    assert!(ok, "unzip of the reference scenarios failed");
    Scenario::load(&dir.join(name))
}

/// The scenario with `team`'s units driven by Duke.
fn with_duke(mut sc: Scenario, team: &str) -> Scenario {
    for u in sc.units.as_object_mut().unwrap().values_mut() {
        if u["team"] == team {
            u["bot"] = json!(btsim_core::duke::BOT_ID);
        }
    }
    sc
}

#[test]
fn a_duke_team_plays_a_whole_battle_with_its_own_notes_and_no_physical_attack() {
    let sc = with_duke(scenario("battle", "hy_4v4_lance_woods"), "Red");
    let (res, log) = sc.run(5, true);
    assert!(res.turns_taken > 1, "the battle played");
    assert!(log.iter().any(|l| l.contains("[Movement select] Red") && l.contains("Duke: score")), "Duke's own notes are in the log");
    assert!(log.iter().any(|l| l.contains("[Ranged] Red") && l.contains("fires")), "Duke fires");
    assert!(!log.iter().any(|l| l.contains("[Physical] Red")), "MakaMek's bot makes no physical attack, and neither does Duke");
    assert!(!log.iter().any(|l| l.contains("[Ranged] Red") && l.contains("club")), "nor does it pick up a club");
}

#[test]
fn the_same_seed_gives_the_same_duke_battle_and_it_is_not_gladiators_battle() {
    let a = with_duke(scenario("same", "hy_duel_griffin"), "Red");
    let (r1, l1) = a.run(9, true);
    let (r2, l2) = a.run(9, true);
    assert_eq!(l1, l2, "deterministic");
    assert_eq!(r1.turns_taken, r2.turns_taken);
    let plain = scenario("plain", "hy_duel_griffin");
    let (_, lp) = plain.run(9, true);
    assert_ne!(l1, lp, "a Duke team does not play like a Gladiator team");
}

#[test]
fn the_aggressiveness_slider_changes_where_duke_moves() {
    let mut cautious = with_duke(scenario("cautious", "hy_4v4_lance_woods"), "Red");
    cautious.config["DUKE_BEHAVIOR"] = json!({"aggressiveness": 0, "heat_limit": 5, "ammo_thrift": 3});
    let mut bold = with_duke(scenario("bold", "hy_4v4_lance_woods"), "Red");
    bold.config["DUKE_BEHAVIOR"] = json!({"aggressiveness": 10, "heat_limit": 5, "ammo_thrift": 3});
    let (_, lc) = cautious.run(3, true);
    let (_, lb) = bold.run(3, true);
    assert!(lc.iter().any(|l| l.contains("Duke: score") && l.contains("= 0.00 x offensive")), "aggressiveness 0 reads as 0.00");
    assert!(lb.iter().any(|l| l.contains("Duke: score") && l.contains("= 1.00 x offensive")), "aggressiveness 10 reads as 1.00");
    assert_ne!(lc, lb, "fully cautious and fully aggressive play differently");
}

#[test]
fn settings_default_to_makameks_values() {
    use btsim_core::duke::{settings, Settings};
    use btsim_core::dice::PcgDice;
    let sc = scenario("settings", "hy_duel_griffin");
    let b = sc.battle(Box::new(PcgDice::new(1)));
    let s = settings(&b);
    assert_eq!(s, Settings::default());
    assert_eq!((s.aggressiveness, s.heat_limit, s.ammo_thrift, s.rear_arc_first, s.flank_bonus), (0.5, 5, 3.0, true, true));
}

#[test]
fn move_priority_follows_makameks_roles() {
    use btsim_core::dice::PcgDice;
    use btsim_core::duke::{move_priority, role, Role};
    let sc = scenario("roles", "hy_4v4_lance_woods");
    let mut b = sc.battle(Box::new(PcgDice::new(1)));
    for u in 0..b.units.len() {
        let r = role(&b, u);
        let base = match r {
            Role::LrmBoat => 90.0,
            Role::Scout => 20.0,
            Role::Jumper => 25.0,
            Role::Brawler => 30.0,
            Role::Trooper => 50.0,
        };
        assert_eq!(move_priority(&b, u, 0), base + 30.0, "moving last adds 30");
        let waiting = if r == Role::Brawler { base - 30.0 } else { base };
        assert_eq!(move_priority(&b, u, 2), waiting, "a brawler waits while enemies are still to move");
        b.units[u].prone = true;
        assert_eq!(move_priority(&b, u, 2), 0.0, "a prone unit moves last");
        b.units[u].prone = false;
    }
}

#[test]
fn duke_shuts_down_and_restarts_as_makameks_end_phase_does() {
    use btsim_core::dice::PcgDice;
    use btsim_core::duke::power_request;
    let sc = with_duke(scenario("power", "hy_duel_griffin"), "Red");
    let mut b = sc.battle(Box::new(PcgDice::new(1)));
    let u = (0..b.units.len()).find(|u| btsim_core::duke::is_duke(&b, *u)).unwrap();
    let ammo = btsim_core::damage_resolution::get_weapons(&b.units[u]).into_iter().any(|w| b.units[u].items[w].needs_ammo.unwrap_or(false));
    assert!(ammo, "the Griffin carries an LRM with ammunition");
    // running: shut down at 23+ with ammunition (25+ without); nothing below
    b.units[u].current_heat = 22;
    assert_eq!(power_request(&b, u, false), None);
    b.units[u].current_heat = 23;
    assert_eq!(power_request(&b, u, false), Some(true));
    // shut down: restart when automatic (under 14) or at 50% or better (needs 7 or less), else stay down
    b.units[u].current_heat = 10;
    assert_eq!(power_request(&b, u, true), Some(false), "automatic restart");
    let tn_at = |h: i64| btsim_core::heat::shutdown_avoid_tn(h).unwrap();
    let good = (14..30).find(|h| tn_at(*h) <= 7).unwrap();
    let bad = (14..30).find(|h| tn_at(*h) >= 8).unwrap();
    b.units[u].current_heat = good;
    assert_eq!(power_request(&b, u, true), Some(false), "heat {} needs {}", good, tn_at(good));
    b.units[u].current_heat = bad;
    assert_eq!(power_request(&b, u, true), None, "heat {} needs {}: under 50%", bad, tn_at(bad));
}

#[test]
fn a_hot_duke_shuts_down_through_the_persons_voluntary_shutdown_and_restarts_later() {
    use btsim_core::dice::PcgDice;
    use btsim_core::gladiator_bots::GladiatorBots;
    use btsim_core::heat::resolve_heat_phase;
    let sc = with_duke(scenario("hot", "hy_duel_griffin"), "Red");
    let mut chose = false;
    for seed in 1..=40 {
        let mut b = sc.battle(Box::new(PcgDice::new(seed)));
        let u = (0..b.units.len()).find(|u| btsim_core::duke::is_duke(&b, *u)).unwrap();
        let sinks = btsim_core::mech_state::compute_heat_dissipation(&b.units[u]);
        // heat 24 after this Heat Phase: the shutdown-avoid roll may pass; then Duke (with ammunition) shuts down by choice
        b.units[u].current_heat = 24 + sinks;
        let mut bots = GladiatorBots;
        resolve_heat_phase(&mut b, &mut bots, u, 0);
        if b.log.lines.iter().any(|l| l.contains("SHUT DOWN (by choice, p.105)")) {
            chose = true;
            assert!(b.units[u].shutdown);
            // a later Heat Phase with the heat back under 14: Duke asks to restart, through the same steps, and the plant restarts
            b.units[u].current_heat = 0;
            resolve_heat_phase(&mut b, &mut bots, u, 0);
            assert!(b.log.lines.iter().any(|l| l.contains("restart chosen (p.105)")), "{:?}", &b.log.lines[b.log.lines.len().saturating_sub(4)..]);
            assert!(!b.units[u].shutdown, "restarted");
            break;
        }
    }
    assert!(chose, "in 40 tries at heat 24 the avoid roll passes at least once and Duke then shuts down by choice");
}
