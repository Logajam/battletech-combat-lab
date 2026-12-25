// EQUIPMENT MODES (the owner, 2026-12-12; soon plan Batch 2 item 2): a person's spikes always count in a charge; a vibroblade and a retractable blade
// follow the person's standing choice; a bot's unit keeps the stub's rule.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;

fn battle() -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("equipment_modes_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(5)))
}

#[test]
fn a_persons_spikes_always_count_and_their_blade_choices_are_kept() {
    let mut b = battle();
    let name = b.units[0].side_name.clone().unwrap();
    let bot = b.units[1].side_name.clone().unwrap();
    // a bot's unit: the knob decides (STUB_CHARGE_SPIKES), the person's rule is not in force
    let bot_rule = b.cfg.b("STUB_CHARGE_SPIKES");
    assert_eq!(btsim_core::stubs::stub_charge_spikes(&mut b, &bot, 1), bot_rule);
    // a person's unit: always
    b.player.unit_mut(&name);
    assert!(btsim_core::stubs::stub_charge_spikes(&mut b, &name, 1), "a person's spikes are applied to a charge automatically");
    // the vibroblade follows the person's setting, either way
    b.player.unit_mut(&name).vibro = Some(true);
    assert!(btsim_core::stubs::stub_vibroblade(&mut b, &name, "Vibroblade", false));
    b.player.unit_mut(&name).vibro = Some(false);
    assert!(!btsim_core::stubs::stub_vibroblade(&mut b, &name, "Vibroblade", false));
    assert_eq!(b.player.unit(&name).unwrap().blade_extend, None, "the retractable blade extends unless the person said otherwise");
}
