//! Bombast laser charging and the auto-charge choice (Core p.185; the owner, 2026-12-10: "bombast charge and capacitor are mode options too. Give an
//! auto charge option that activates whenever you don't fire the weapon"): charge instead of firing, fire a charged laser at any Damage Value with
//! no extra to-hit number, the charge is spent by the shot, and a critical hit to an idle charged laser explodes it.
//! Input: the 2 v 2 mirror from engine/reference/scenarios.zip; unit 0's first weapon is turned into a bombast laser by hand.
use btsim_core::battle::Battle;
use btsim_core::bombast;
use btsim_core::dice::PcgDice;
use btsim_core::fire_modes;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle() -> (Battle, usize) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("bombast_charge_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(5)));
    let w = btsim_core::damage_resolution::get_weapons(&b.units[0])[0];
    b.units[0].items[w].name = "ISBombastLaser".into();
    b.units[0].items[w].canonical = Some("ISBOMBASTLASER".into());
    (b, w)
}

fn kinds(b: &mut Battle, w: usize) -> Vec<(String, i64)> {
    fire_modes::kind_options(b, 0, w, 2).into_iter().map(|p| (p.kind.clone(), p.tn())).collect()
}

#[test]
fn an_uncharged_laser_pays_the_to_hit_number_and_a_charged_one_does_not() {
    let (mut b, w) = battle();
    assert_eq!(kinds(&mut b, w), vec![("8".into(), 0), ("12".into(), 1), ("16".into(), 2)]);
    b.units[0].items[w].charged = Some(true);
    assert_eq!(kinds(&mut b, w), vec![("8c".into(), 0), ("12c".into(), 0), ("16c".into(), 0)], "charged: all three levels, no extra number");
    let p = &fire_modes::kind_options(&mut b, 0, w, 2)[2];
    assert_eq!(fire_modes::damage_per(&mut b, 0, w, p), Some(16));
    assert_eq!(fire_modes::heat(&mut b, 0, w, p), 12, "heat follows the Damage Value, charged or not");
}

#[test]
fn charging_instead_of_firing_by_choice_or_automatically_and_the_charge_is_spent_by_a_shot() {
    let (mut b, w) = battle();
    let name = b.units[0].side_name.clone().unwrap();
    // left alone it does not charge
    bombast::declare(&mut b, 0, &[], true);
    bombast::end_phase(&mut b, 0);
    assert!(!bombast::charged(&b, 0, w));
    // the Charge button
    b.player.unit_mut(&name).charge.insert("ISBombastLaser".into());
    bombast::declare(&mut b, 0, &[w], true);
    bombast::end_phase(&mut b, 0);
    assert!(!bombast::charged(&b, 0, w), "fired this turn, so it cannot be charging");
    bombast::declare(&mut b, 0, &[], true);
    bombast::end_phase(&mut b, 0);
    assert!(bombast::charged(&b, 0, w), "charged instead of firing");
    // firing a charged laser spends the charge
    bombast::declare(&mut b, 0, &[w], true);
    bombast::end_phase(&mut b, 0);
    assert!(!bombast::charged(&b, 0, w));
    // auto-charge: whenever it is not fired
    b.player.unit_mut(&name).charge.clear();
    b.player.unit_mut(&name).auto_charge.insert("ISBombastLaser".into());
    bombast::declare(&mut b, 0, &[w], true);
    bombast::end_phase(&mut b, 0);
    assert!(!bombast::charged(&b, 0, w), "auto-charge does not charge a laser that is fired");
    bombast::declare(&mut b, 0, &[], true);
    bombast::end_phase(&mut b, 0);
    assert!(bombast::charged(&b, 0, w), "auto-charge charges it on the turn it is not fired");
    // a unit that cannot act does not charge
    b.units[0].items[w].charged = Some(false);
    bombast::declare(&mut b, 0, &[], false);
    bombast::end_phase(&mut b, 0);
    assert!(!bombast::charged(&b, 0, w));
}

#[test]
fn a_critical_hit_explodes_a_charged_laser_that_was_not_fired() {
    let (mut b, w) = battle();
    let before = b.units[0].explosions;
    bombast::crit_hit(&mut b, 0, "Left Arm", w);
    assert_eq!(b.units[0].explosions, before, "an uncharged laser does not explode");
    b.units[0].items[w].charged = Some(true);
    b.units[0].items[w].firing = Some(true);
    bombast::crit_hit(&mut b, 0, "Left Arm", w);
    assert_eq!(b.units[0].explosions, before, "declared firing this phase: the charge is spent, no explosion");
    b.units[0].items[w].firing = Some(false);
    bombast::crit_hit(&mut b, 0, "Left Arm", w);
    assert_eq!(b.units[0].explosions, before + 1);
    assert!(!bombast::charged(&b, 0, w));
}

#[test]
fn the_start_setting_lets_a_bombast_laser_begin_charged() {
    let (mut b, w) = battle();
    bombast::attach(&mut b, 0);
    assert!(!bombast::charged(&b, 0, w), "no setting saved (old scenario) or default: begins uncharged");
    b.cfg.set("STUB_BOMBAST_START", serde_json::json!("charged"));
    bombast::attach(&mut b, 0);
    assert!(bombast::charged(&b, 0, w), "STUB_BOMBAST_START = charged: begins charged (p.185)");
}
