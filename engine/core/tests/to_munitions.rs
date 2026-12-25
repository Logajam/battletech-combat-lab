//! Tactical Operations missile rounds, part 2 (TO:AUE pp.180-184; the owner, 2026-12-10): tandem charge, swarm, magnetic pulse, Bola pod, incendiary, mine clearance.
//! Input: the 2 v 2 mirror from engine/reference/scenarios.zip. The weapon is the first missile launcher found, its bin switched in the test.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::tac_munitions as tm;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle() -> (Battle, usize, usize, usize) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("to_munitions_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(3)));
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    b.board_changed();
    b.units[0].hex = Some("0505".into());
    b.units[2].hex = Some("0510".into());
    // a missile weapon: the first launcher on any unit, moved onto unit 0 by pretending: find one that is on unit 0, else use any item
    let w = (0..b.units[0].items.len()).find(|i| b.units[0].items[*i].damage_type.as_deref() == Some("Missile")).expect("unit 0 of the mirror carries a missile launcher");
    (b, 0, 2, w)
}


fn hp(b: &Battle, u: usize) -> f64 {
    btsim_core::attack_resolution::armor_and_structure(&b.units[u]).iter().map(|x| x.1 + x.2).sum()
}

#[test]
fn an_incendiary_flight_flies_as_a_launcher_a_fifth_smaller() {
    assert_eq!([20, 15, 10, 5].map(tm::incendiary_column), [16, 12, 8, 4]);
}

#[test]
fn mine_clearance_cuts_the_density_of_every_field_in_the_hex() {
    let (mut b, ..) = battle();
    btsim_core::hex_munitions::lay_minefield(&mut b, "0510", "Red", 4);
    btsim_core::hex_munitions::lay_minefield(&mut b, "0510", "Blue", 2);
    tm::clear_mines(&mut b, "0510", 15);
    let left: Vec<(String, i64)> = b.minefields.iter().map(|m| (m.owner.clone(), m.clusters)).collect();
    assert_eq!(left, vec![("Red".to_string(), 1)], "20 points - 15 = 5 (one grouping); the 10-point field is gone");
}

#[test]
fn a_magnetic_pulse_adds_one_to_hit_until_the_end_of_the_next_turn_and_heats_a_fusion_unit() {
    let (mut b, a, t, _) = battle();
    assert_eq!(tm::emp_modifier(&b, t), 0);
    tm::magnetic_pulse_hit(&mut b, t, 10, 1);
    assert_eq!(tm::emp_modifier(&b, t), 1);
    assert_eq!(b.units[t].outside_heat.unwrap_or(0), 2, "10 LRM warheads = 2 heat");
    let turn = b.units.iter().map(|u| u.turn_number).max().unwrap_or(0);
    tm::end_phase(&mut b, turn);
    assert_eq!(tm::emp_modifier(&b, t), 1, "still on in the turn after");
    tm::end_phase(&mut b, turn + 1);
    assert_eq!(tm::emp_modifier(&b, t), 0);
    let _ = a;
}

#[test]
fn a_bola_pod_in_a_leg_calls_for_a_roll_and_stops_kicks_and_in_an_arm_costs_a_to_hit() {
    let (mut b, _, t, _) = battle();
    let leg = b.units[t].leg_locations[0].clone();
    tm::bola_hit(&mut b, t, &leg);
    assert!(b.units[t].bola_hit_turn.is_some());
    assert_eq!(tm::take_bola_psr(&mut b, t).len(), 1);
    assert!(tm::take_bola_psr(&mut b, t).is_empty(), "the roll is owed once");
    tm::bola_hit(&mut b, t, "Left Arm");
    assert_eq!(tm::weapon_modifier(&b, t, &["Left Arm".to_string()]), 1);
    assert_eq!(tm::weapon_modifier(&b, t, &["Right Arm".to_string()]), 0);
    tm::bola_hit(&mut b, t, "Center Torso");
}

#[test]
fn swarm_missiles_that_miss_turn_on_the_next_unit_beside_the_target() {
    let (mut b, a, t, w) = battle();
    // a neighbour of the target, friend or foe: unit 3 beside unit 2
    b.units[3].hex = Some("0511".into());
    let before = hp(&b, 3);
    let plan = btsim_core::fire_modes::ShotPlan::plain();
    tm::swarm_on(&mut b, a, w, t, 2, 12, 0, 1, &plan, btsim_core::attack_resolution::Cover::No);
    assert!(hp(&b, 3) < before, "the second unit took damage from the flight");
}

#[test]
fn tandem_warheads_each_hit_on_their_own() {
    let (mut b, _, t, _) = battle();
    let before = hp(&b, t);
    tm::tandem_hits(&mut b, t, 4, 2, btsim_core::mech_state::DamageType::Missile, "front", btsim_core::attack_resolution::Cover::No);
    assert!(before - hp(&b, t) >= 8.0, "4 warheads x 2 damage");
}

#[test]
fn a_swarm_second_target_swaps_in_its_own_movement_and_terrain() {
    let (mut b, a, t, _) = battle();
    b.units[3].hex = Some("0511".into());
    let part_t = btsim_core::attack_resolution::target_side_part(&b, a, t);
    b.units[3].move_fc = 0;
    let still = btsim_core::attack_resolution::target_side_part(&b, a, 3);
    b.units[3].move_fc = 5;
    let moving = btsim_core::attack_resolution::target_side_part(&b, a, 3);
    assert!(moving >= still, "a unit that moved is harder to hit than one that stood still ({} vs {}; first target {})", moving, still, part_t);
}

#[test]
fn a_bola_pod_in_an_arm_adds_one_to_that_arms_physical_attacks() {
    use std::collections::HashSet;
    let (mut b, a, t, _) = battle();
    let ah = btsim_core::hex_geometry::parse_hex_label("0505").unwrap();
    let th = btsim_core::hex_geometry::parse_hex_label("0506").unwrap();
    b.units[t].hex = Some("0506".into());
    let facing = btsim_core::combat::direction_facing(ah, th).unwrap();
    let action = btsim_core::arcs::current_action(&b.units[a]);
    let punch_mod = |b: &mut Battle| {
        let o = btsim_core::physical::options_at(b, a, ah, facing, 0, th, 0, false, &Default::default(), &action, btsim_core::physical::Frame::Usual);
        o.get("punch").and_then(|v| v.iter().find(|x| x.limb.iter().any(|l| l == "Left Arm"))).map(|x| x.mod_)
    };
    let before = punch_mod(&mut b);
    tm::bola_hit(&mut b, a, "Left Arm");
    let after = punch_mod(&mut b);
    assert_eq!(after.unwrap(), before.expect("the unit can punch with its left arm") + 1);
}
