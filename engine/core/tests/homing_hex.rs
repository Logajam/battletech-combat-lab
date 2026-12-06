//! A homing Arrow IV round fired at a HEX (Core p.190; Daniel, 2026-12-06): its payload (`artillery::homing_payload`) is worked out when the round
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
    btsim_core::artillery::homing_payload(&mut b, a, w, at, from);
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
        btsim_core::artillery::homing_payload(&mut b, a, w, at, from);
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
    btsim_core::artillery::homing_payload(&mut b, a, w, at, from);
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
    btsim_core::artillery::homing_payload(&mut b, a, w, far, from);
    assert_eq!(hp(&b, t), before);
}
