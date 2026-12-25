//! A homing Arrow IV round fired at a HEX (Core p.190; the owner, 2026-12-06): its payload (`artillery::homing_payload`) is worked out when the round
//! arrives: the nearest enemy a friendly TAG designated this turn within 8 hexes of the hex, none: it fails and nothing happens; a designated 'Mech: 4+ is
//! 20 damage to it and 5 to the rest of its hex, 3 or less 5 to everything in its hex; a designated hex: 5 to everything in it.
//! Input: the Arrow IV unit of the `cov_arrow_tag` scenario (engine/reference/scenarios.zip).
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::hex_geometry;
use btsim_core::scenario::Scenario;
use btsim_core::spotting::Spot;
use std::path::PathBuf;

fn arrow_battle(seed: u64) -> (Battle, usize, usize, usize) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!("homing_hex_{}_{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "cov_arrow_tag/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("cov_arrow_tag")).battle(Box::new(PcgDice::new(seed)));
    for u in 0..b.units.len() {
        for w in btsim_core::damage_resolution::get_weapons(&b.units[u]) {
            if btsim_core::weapon_profiles::is_arrow(&mut b, u, w) {
                let t = (0..b.units.len()).find(|t| b.units[*t].team != b.units[u].team).unwrap();
                return (b, u, w, t);
            }
        }
    }
    panic!("no Arrow IV in the scenario");
}

fn hp(b: &Battle, u: usize) -> f64 {
    b.units[u].locations.values().map(|l| l.armor.f() + l.structure.f()).sum::<f64>()
}

/// the attacker's hex and the target's, both on the board
fn place(b: &mut Battle, a: usize, t: usize) -> ((i64, i64), (i64, i64)) {
    let mut keys: Vec<String> = b.board.hexes.keys().cloned().collect();
    keys.sort();
    b.units[a].hex = Some(keys[0].clone());
    b.units[t].hex = Some(keys[keys.len() / 2].clone());
    (hex_geometry::parse_hex_label(&keys[0]).unwrap(), hex_geometry::parse_hex_label(&keys[keys.len() / 2]).unwrap())
}

#[test]
fn a_homing_round_with_no_tagged_target_fails_and_nothing_happens() {
    let (mut b, a, w, t) = arrow_battle(31);
    let (from, at) = place(&mut b, a, t);
    let before = hp(&b, t);
    btsim_core::artillery::homing_payload(&mut b, a, w, at, from, 1, 1, &mut btsim_core::artillery::nearest_pick);
    assert_eq!(hp(&b, t), before, "no designation: no damage");
    assert!(b.log.lines.iter().any(|l| l.contains("fails")), "the log says it failed");
}

#[test]
fn a_homing_round_homes_on_a_designated_mech_within_eight_hexes_of_the_hex() {
    for seed in [31, 32, 33, 34] {
        let (mut b, a, w, t) = arrow_battle(seed);
        let (from, at) = place(&mut b, a, t);
        b.units[t].tag_designated = Some("mech".into());
        b.spots.push(Spot { spotter: a, target: t, fires: true, tag: true });
        let before = hp(&b, t);
        btsim_core::artillery::homing_payload(&mut b, a, w, at, from, 1, 1, &mut btsim_core::artillery::nearest_pick);
        // a hit: 20 damage; a miss: 5 area damage to everything in its hex: either way it is hurt, and a hit hurts more
        let lost = before - hp(&b, t);
        assert!(lost == 5.0 || lost >= 20.0, "seed {}: lost {}", seed, lost);
    }
}

#[test]
fn a_designated_hex_takes_five_area_damage_whatever_stands_in_it() {
    let (mut b, a, w, t) = arrow_battle(35);
    let (from, at) = place(&mut b, a, t);
    b.units[t].tag_designated = Some("hex".into());
    b.spots.push(Spot { spotter: a, target: t, fires: true, tag: true });
    let before = hp(&b, t);
    btsim_core::artillery::homing_payload(&mut b, a, w, at, from, 1, 1, &mut btsim_core::artillery::nearest_pick);
    assert_eq!(before - hp(&b, t), 5.0, "the 20 has nothing to hurt; the 5 hits what is in the hex");
}

#[test]
fn a_designated_target_more_than_eight_hexes_from_the_hex_is_not_found() {
    let (mut b, a, w, t) = arrow_battle(36);
    let (from, at) = place(&mut b, a, t);
    b.units[t].tag_designated = Some("mech".into());
    b.spots.push(Spot { spotter: a, target: t, fires: true, tag: true });
    // send the round to a hex far from the target
    let far = b.board.hexes.keys().filter_map(|k| hex_geometry::parse_hex_label(k).ok()).find(|p| btsim_core::los::hex_distance(*p, at) > 8).expect("a hex more than 8 away");
    let before = hp(&b, t);
    btsim_core::artillery::homing_payload(&mut b, a, w, far, from, 1, 1, &mut btsim_core::artillery::nearest_pick);
    assert_eq!(hp(&b, t), before);
}

#[test]
fn with_several_designated_targets_the_pick_chooses_which_one_the_round_goes_to() {
    let (mut b, a, w, t) = arrow_battle(37);
    let (_, at) = place(&mut b, a, t);
    // the firing 'Mech stands next to the hex, so it is a second designated target (its hex), farther from the round's hex than the 'Mech
    let near = b.board.hexes.keys().find(|k| btsim_core::los::hex_distance(hex_geometry::parse_hex_label(k).unwrap(), at) == 1).cloned().expect("a hex next to the target");
    b.units[a].hex = Some(near.clone());
    let from = hex_geometry::parse_hex_label(&near).unwrap();
    b.units[t].tag_designated = Some("mech".into());
    b.units[a].tag_designated = Some("hex".into());
    b.spots.push(Spot { spotter: a, target: t, fires: true, tag: true });
    b.spots.push(Spot { spotter: a, target: a, fires: true, tag: true });
    let before = hp(&b, t);
    let mut seen: Vec<(usize, usize, usize)> = Vec::new();
    let mut pick = |_: &mut Battle, _: usize, _: usize, c: &[btsim_core::artillery::HomingCand], n: usize, of: usize| {
        seen.push((c.len(), n, of));
        assert_eq!(c[0].target, t, "nearest first");
        1
    };
    btsim_core::artillery::homing_payload(&mut b, a, w, at, from, 2, 3, &mut pick);
    assert_eq!(seen, vec![(2, 2, 3)], "asked once, with the round's place in the plan");
    assert_eq!(hp(&b, t), before, "the round did not go to the nearer 'Mech");
    assert!(b.log.lines.iter().any(|l| l.contains("assigned")), "the log names the assignment");
}

#[test]
fn a_single_designated_target_is_assigned_without_a_question() {
    let (mut b, a, w, t) = arrow_battle(38);
    let (from, at) = place(&mut b, a, t);
    b.units[t].tag_designated = Some("hex".into());
    b.spots.push(Spot { spotter: a, target: t, fires: true, tag: true });
    let mut pick = |_: &mut Battle, _: usize, _: usize, _: &[btsim_core::artillery::HomingCand], _: usize, _: usize| -> usize { panic!("nobody to ask") };
    btsim_core::artillery::homing_payload(&mut b, a, w, at, from, 1, 1, &mut pick);
}

#[test]
fn homing_may_go_to_a_hex_nobody_sees_and_a_standard_round_may_not() {
    let (mut b, a, w, t) = arrow_battle(39);
    b.cfg.set("HOMING_BLIND_FIRE", serde_json::Value::Bool(true));
    let (from, _) = place(&mut b, a, t);
    // a hex between 7 and 17 away with no line of sight from the launcher
    let keys: Vec<String> = b.board.hexes.keys().cloned().collect();
    let blind = keys
        .iter()
        .find(|k| {
            let p = hex_geometry::parse_hex_label(k).unwrap();
            let d = btsim_core::los::hex_distance(from, p);
            (7..=17).contains(&d) && !btsim_core::los::trace_los_to_hex(from, p, &b.board, btsim_core::attack_resolution::los_height(&b.units[a])).map(|t| t.result.los).unwrap_or(true)
        })
        .cloned();
    let blind = blind.expect("no hex 7-17 away out of line of sight: the scenario changed (KEEPER K6 never skips itself)");
    b.units[t].hex = Some(keys.iter().find(|k| **k != blind).unwrap().clone());
    let ctx = btsim_core::hex_attack::prepare(&mut b, a, &blind, true).expect("homing may go to a hex nobody sees");
    let rounds = btsim_core::hex_attack::rounds(&mut b, a, w);
    let homing = rounds.iter().find(|r| r.munition == "homing").expect("the launcher carries homing rounds");
    assert!(btsim_core::hex_attack::weapon_tn(&mut b, &ctx, w, homing).is_ok(), "the homing round is allowed");
    if let Some(std) = rounds.iter().find(|r| r.munition == "standard") {
        assert!(btsim_core::hex_attack::weapon_tn(&mut b, &ctx, w, std).is_err(), "a standard round still needs a spotter");
    }
}

#[test]
fn a_bare_hex_a_tag_designated_takes_five_area_damage_and_artillery_makes_a_hex_worth_a_tag() {
    let (mut b, a, w, t) = arrow_battle(37);
    let (from, at) = place(&mut b, a, t);
    // The owner, 2026-12-07: artillery on the team makes any hex worth a TAG
    let team = b.units[a].team.clone();
    assert!(btsim_core::tag::hex_use(&mut b, &team).0, "an Arrow IV on the team: any hex");
    // a TAG hit on the hex the target stands in, with no unit "designated": the hex alone is the designation
    let label = b.units[t].hex.clone().unwrap();
    b.hex_spots.push(btsim_core::spotting::HexSpot { spotter: a, hex: label.clone(), fires: true, tag: true });
    let cands = btsim_core::artillery::homing_candidates(&mut b, a, at);
    assert_eq!(cands.len(), 1);
    assert_eq!(cands[0].hex.as_deref(), Some(label.as_str()));
    let before = hp(&b, t);
    btsim_core::artillery::homing_payload(&mut b, a, w, at, from, 1, 1, &mut btsim_core::artillery::nearest_pick);
    assert_eq!(before - hp(&b, t), 5.0);
}

#[test]
fn a_tag_unit_on_an_artillery_team_has_bare_hexes_to_designate() {
    let (mut b, a, _w, t) = arrow_battle(38);
    place(&mut b, a, t);
    // the Arrow IV unit's team gets a TAG carrier: any unit with a TAG, else skip
    let tagger = (0..b.units.len()).find(|&u| !btsim_core::tag::tags(&mut b, u).is_empty());
    let Some(u) = tagger else { return };
    let mut keys: Vec<String> = b.board.hexes.keys().cloned().collect();
    keys.sort();
    b.units[u].hex = Some(keys[keys.len() / 3].clone());
    let n = btsim_core::tag::hex_targets(&mut b, u).len();
    assert!(n > 0, "a TAG carrier whose team has artillery should find hexes in range (found {})", n);
    // the roll itself: a hit spots and designates the hex (tag.rs `designate_hex`), a miss leaves nothing
    let hex = btsim_core::tag::hex_targets(&mut b, u)[0].hex.clone();
    btsim_core::tag::designate_hex(&mut b, u, &hex);
    assert!(b.log.lines.iter().any(|l| l.contains("[TAG]") && l.contains(&hex)), "the TAG roll is logged");
}

#[test]
fn a_nemesis_pod_lying_next_to_the_target_draws_the_homing_round_on_one_to_three() {
    // The owner, 2026-12-12 (a forum ruling): a Nemesis pod fired at a hex still attracts fire; next to the intended target it draws an Arrow IV homing
    // round as a Nemesis-tagged 'Mech would (Core p.194: 1D6, 1-3), and the round bursts in that hex
    let (mut drawn, mut kept) = (0, 0);
    for seed in 40..60 {
        let (mut b, a, w, t) = arrow_battle(seed);
        let (from, at) = place(&mut b, a, t);
        b.units[t].tag_designated = Some("mech".into());
        b.spots.push(Spot { spotter: a, target: t, fires: true, tag: true });
        let mut keys: Vec<String> = b.board.hexes.keys().cloned().collect();
        keys.sort();
        let next = keys.into_iter().find(|k| btsim_core::los::hex_distance(hex_geometry::parse_hex_label(k).unwrap(), at) == 1).unwrap();
        btsim_core::electronics::place_hex_pod(&mut b, t, &next);
        btsim_core::electronics::activate_hex_pods(&mut b);
        let before = hp(&b, t);
        btsim_core::artillery::homing_payload(&mut b, a, w, at, from, 1, 1, &mut btsim_core::artillery::nearest_pick);
        if b.log.lines.iter().any(|l| l.contains(&format!("lying in hex {}", next))) {
            drawn += 1;
            assert_eq!(hp(&b, t), before, "seed {}: drawn away, the target is not hurt", seed);
        } else {
            kept += 1;
            assert!(b.log.lines.iter().any(|l| l.contains("keeps its target")), "seed {}: the 4-6 is logged", seed);
            assert!(hp(&b, t) < before, "seed {}: kept, the target is hurt", seed);
        }
    }
    assert!(drawn > 0 && kept > 0, "both outcomes over 20 seeds (drawn {}, kept {})", drawn, kept);
}
