//! Drawn routes for a unit that stood up and for a charge (the owner, 2026-12-13: "standing and charge routes drawn from waypoints"): the stand-up
//! route counts from the MP left after standing and is in the mode declared before the stand (Core pp.44, 51), from whichever facing the unit stood in; a charge's route ends at the stop
//! hex and the step into the target's hex (not walked) counts in its MP, mode and hexes moved. Input: the 2 v 2 mirror (engine/reference/scenarios.zip).
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::drawn_route::*;
use btsim_core::scenario::Scenario;
use btsim_core::{hex_geometry, los};
use std::path::PathBuf;

fn battle(test: &str) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("drawn_stand_charge_{}_{}", std::process::id(), test));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(1)));
    // unit 0 starts on the first clear hex that has clear hexes round it
    let mut keys: Vec<String> = b.board.hexes.keys().cloned().collect();
    keys.sort();
    let at = keys
        .into_iter()
        .find(|k| {
            let xy = hex_geometry::parse_hex_label(k).unwrap();
            hex_clear(&b, k) && (0..6).all(|d| { let n = btsim_core::princess_geometry::neighbor(xy, d); hex_geometry::hex_label(n.0, n.1).is_ok_and(|l| b.board.hexes.contains_key(&l) && hex_clear(&b, &l)) })
        })
        .expect("a start hex");
    b.units[0].hex = Some(at);
    b
}

fn hex_clear(b: &Battle, k: &str) -> bool {
    let h = &b.board.hexes[k];
    !h.impassable && !h.building && btsim_core::terrain_rules::terrain_cost(&h.features, false) == Ok(0)
}

/// a clear hex `d` away from `from` that the unit could walk to on this board
fn hex_away(b: &Battle, from: (i64, i64), d: i64) -> (i64, i64) {
    let mut keys: Vec<&String> = b.board.hexes.keys().collect();
    keys.sort();
    for k in keys {
        let h = &b.board.hexes[k];
        let xy = hex_geometry::parse_hex_label(k).unwrap();
        if !h.impassable && !h.building && los::hex_distance(from, xy) == d && btsim_core::terrain_rules::terrain_cost(&h.features, false) == Ok(0) {
            return xy;
        }
    }
    panic!("no clear hex {} away", d);
}

#[test]
fn a_stand_up_move_takes_waypoints_counted_from_the_stand_in_the_declared_mode() {
    let mut b = battle("stand");
    let start = hex_geometry::parse_hex_label(b.units[0].hex.as_deref().unwrap()).unwrap();
    b.units[0].prone = true;
    let wp = hex_away(&b, start, 2);
    let left = 4;
    let (uw, chain) = stand_chains(&b, 0, left, &[wp], &[]).expect("a route to a hex two away with 4 MP").remove(0);
    assert!(uw.stand && chain.spent <= left, "counted from after the stand: {}", chain.spent);
    let d = finish_stand(&b, 0, left, &[wp], &[], false, chain.facing, "").expect("finished facing the way it arrives");
    assert_eq!(d.pick.mode, "Run", "declared a run (nothing else said): a run whatever it costs");
    b.stand_walk = Some((0, left));
    let w = finish_stand(&b, 0, left, &[wp], &[], false, chain.facing, "Walk").expect("the same move, declared a walk");
    assert_eq!((w.pick.mode.as_str(), w.pick.mp_spent), ("Walk", d.pick.mp_spent), "declared a walk: a walk for the same points");
    assert!(finish_stand(&b, 0, left, &[wp], &[], false, chain.facing, "Run").is_err(), "and never a run");
    b.stand_walk = None;
    assert!(d.pick.stand.is_some() && d.pick.route.is_some(), "the pick carries the facing it stood in and its steps");
    assert!(d.pick.mp_spent <= left);
    // the page's confirmation card and the walk both rebuild the route from the pick alone
    assert!(route_path(&b, 0, &d.pick).is_some());
    assert!(route_gate(&b, 0, &d.pick).is_some());
}

#[test]
fn a_charge_on_a_drawn_route_counts_the_step_into_the_target() {
    let b = battle("charge");
    let start = hex_geometry::parse_hex_label(b.units[0].hex.as_deref().unwrap()).unwrap();
    let stop = hex_away(&b, start, 2);
    // the unit would end facing some way; the step into the target's hex costs 1 MP here
    let plain = finish_charge(&b, 0, &[stop], &[], 0, 0).expect("the same route with no last step");
    let charge = finish_charge(&b, 0, &[stop], &[], 0, 1).expect("with the last step");
    assert!(charge.pick.charge && !plain.pick.charge, "a tail makes it a charge");
    assert_eq!(charge.pick.mp_spent, plain.pick.mp_spent + 1, "the step into the target's hex counts in the MP");
    assert_eq!(charge.pick.fc, plain.pick.fc + 1, "and in the hexes moved");
    assert!(charge.pick.route.is_some() && route_path(&b, 0, &charge.pick).is_some());
}
