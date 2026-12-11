//! Narc-guided indirect fire with no spotter (Core p.70 and p.193; code review G-A2): Narc missiles that can fire indirectly may fire at a
//! target carrying a working Narc homing pod with no spotter; only Narc missiles fly, the number takes indirect +1 and the target hex's own
//! terrain, and the direct Narc -1 / +2 cluster bonus is not given. Without a pod (or Narc ammunition) and with no spotter, no attack.
//! Input: the 2 v 2 mirror (Griffins and Hunchbacks) from engine/reference/scenarios.zip, on a flat board with a wall between.
use btsim_core::attack_resolution::{self, Prep};
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::electronics;
use btsim_core::mech_state::NarcPod;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Red 1 (a Griffin: LRM 10) at 0505 facing the line, Blue 1 at 0510, a level-6 wall across 0507.
fn battle() -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("narc_indirect_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(3)));
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    for (label, h) in b.board.hexes.iter_mut() {
        if label.ends_with("07") {
            h.level = 6;
        }
    }
    b.board_changed();
    b.units[0].hex = Some("0505".into());
    b.units[0].facing = "S".into();
    b.units[2].hex = Some("0510".into());
    b.units[1].hex = Some("0101".into());
    b.units[3].hex = Some("0115".into());
    b
}

fn lrm(b: &Battle) -> usize {
    btsim_core::damage_resolution::get_weapons(&b.units[0]).into_iter().find(|w| b.units[0].items[*w].name.contains("LRM")).expect("the Griffin carries an LRM")
}

fn load_narc(b: &mut Battle) {
    let w = lrm(b);
    for bin in btsim_core::ammo::bins_for(&b.units[0], w) {
        b.units[0].items[bin].munition = Some("narc".into());
    }
}

fn pod(b: &mut Battle) {
    let owner = b.units[0].side_name.clone().unwrap();
    b.units[2].narc_pods.push(NarcPod { kind: "homing".into(), effective: true, location: "Center Torso".into(), owner });
}

fn prep(b: &mut Battle) -> Option<Box<attack_resolution::DeclCtx>> {
    match attack_resolution::prepare_declaration(b, 0, 2, true) {
        Prep::Ready(c) => Some(c),
        Prep::Done => None,
    }
}

#[test]
fn no_line_of_sight_and_no_spotter_holds_fire() {
    let mut b = battle();
    assert!(prep(&mut b).is_none());
    load_narc(&mut b);
    assert!(prep(&mut b).is_none(), "Narc ammunition alone, with no pod on the target, needs a spotter");
}

#[test]
fn narc_missiles_fire_indirectly_at_a_narc_pod_with_no_spotter() {
    let mut b = battle();
    load_narc(&mut b);
    pod(&mut b);
    let c = prep(&mut b).expect("an indirect Narc attack");
    assert!(c.indirect);
    assert!(c.spotter.is_none());
    let w = lrm(&b);
    assert!(!c.unavailable.contains(&w), "the LRM may fire");
    for o in btsim_core::damage_resolution::get_weapons(&b.units[0]) {
        if o != w {
            assert!(c.unavailable.contains(&o), "only the Narc launcher's missiles fly indirectly");
        }
    }
    // the flat target hex adds nothing; indirect +1 is in the base number
    assert_eq!(c.los_modifier, 0);
    let ctl = electronics::control_for(&mut b, 0, w, 2, "narc");
    assert_eq!((ctl.tn, ctl.cluster), (0, 0), "no direct Narc -1 / +2 cluster on an indirect shot");
}

#[test]
fn with_line_of_sight_narc_keeps_its_direct_bonus() {
    let mut b = battle();
    for h in b.board.hexes.values_mut() {
        h.level = 0;
    }
    b.board_changed();
    load_narc(&mut b);
    pod(&mut b);
    let c = prep(&mut b).expect("a direct attack");
    assert!(!c.indirect);
    let w = lrm(&b);
    let ctl = electronics::control_for(&mut b, 0, w, 2, "narc");
    assert_eq!(ctl.tn, -1);
}
