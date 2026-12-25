//! Starting states per unit (Batch 4, the owner 2026-12-13; Core pp.180, 185): gear can begin the game switched off, a bombast laser can begin
//! charged, a key the unit does not carry is ignored, and a unit with no choice starts as before.
//! Input: the 2 v 2 mirror from engine/reference/scenarios.zip; unit 0's weapons are turned into a Gauss rifle and a bombast laser by hand.
use btsim_core::battle::Battle;
use btsim_core::bombast;
use btsim_core::dice::PcgDice;
use btsim_core::equipment_systems as es;
use btsim_core::scenario::Scenario;
use btsim_core::setup::apply_start_states;
use std::path::PathBuf;

fn battle(tag: &str) -> (Battle, usize, usize) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("start_states_{}_{}", std::process::id(), tag));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(5)));
    let ws = btsim_core::damage_resolution::get_weapons(&b.units[0]);
    let (g, l) = (ws[0], ws[1]);
    b.units[0].items[g].name = "ISGaussRifle".into();
    b.units[0].items[g].canonical = Some("ISGAUSSRIFLE".into());
    b.units[0].items[l].name = "ISBombastLaser".into();
    b.units[0].items[l].canonical = Some("ISBOMBASTLASER".into());
    (b, g, l)
}

#[test]
fn gear_can_begin_switched_off_and_a_bombast_laser_begin_charged() {
    let (mut b, g, l) = battle("a");
    assert!(!es::item_off(&b.units[0], g));
    assert!(!bombast::charged(&b, 0, l), "uncharged unless the knob says charged");
    apply_start_states(&mut b, 0, &[(format!("item:{}", g), false), (format!("bombast:{}", l), true)]);
    assert!(es::item_off(&b.units[0], g), "the Gauss rifle begins switched off (p.180)");
    assert!(bombast::charged(&b, 0, l), "the bombast laser begins charged (p.185)");
}

#[test]
fn a_choice_that_names_nothing_the_unit_carries_changes_nothing() {
    let (mut b, g, l) = battle("b");
    apply_start_states(&mut b, 0, &[("item:9999".into(), false), ("bombast:9999".into(), true), ("stealth_armor".into(), false), (format!("bombast:{}", g), true)]);
    assert!(!es::item_off(&b.units[0], g));
    assert!(!bombast::charged(&b, 0, l));
    assert!(b.units[0].systems_off.is_empty());
}

#[test]
fn a_c3_computer_switched_off_drops_the_unit_from_its_network_and_back_on_returns_it() {
    use btsim_core::c3;
    let (mut b, g, _l) = battle("c");
    b.units[0].items[g].name = "ISC3SlaveUnit".into();
    b.units[0].items[g].canonical = Some("ISC3SLAVEUNIT".into());
    b.units[0].items[g].category = Some("equipment".into());
    assert!(es::activated_item(&b.units[0], g).is_some(), "a C3 computer is gear a person can switch (p.180)");
    assert!(c3::kind_of(&b, 0).is_some());
    apply_start_states(&mut b, 0, &[(format!("item:{}", g), false)]);
    assert!(c3::kind_of(&b, 0).is_none(), "switched off it has no C3 now");
    es::set_activated(&mut b, 0, &format!("item:{}", g), true, "test");
    assert!(c3::kind_of(&b, 0).is_some(), "switched on again it is back");
}

// ---- tied ammo bins (p.107): a person's pick, a bot's seeded random pick ----
#[test]
fn a_person_picks_among_tied_ammo_bins_and_a_bot_gets_the_random_stub() {
    let (mut b, _g, _l) = battle("d");
    // two bins of one kind with the same load: copy the first live bin over the second
    let u = (0..b.units.len()).find(|&u| btsim_core::heat::live_ammo_bins(&b.units[u], None).len() >= 2).expect("a unit with two bins");
    let bins = btsim_core::heat::live_ammo_bins(&b.units[u], None);
    let (a, c) = (bins[0].1, bins[1].1);
    let copy = b.units[u].items[a].clone();
    b.units[u].items[c] = copy;
    let all = btsim_core::heat::live_ammo_bins(&b.units[u], None);
    let two: Vec<_> = all.iter().filter(|x| x.1 == a || x.1 == c).cloned().collect();
    assert_eq!(two.len(), 2);
    let r = btsim_core::heat::choose_exploding_bin_with(&mut b, u, &two, &mut |_, _, t| Some(1.min(t.len() - 1)));
    assert_eq!(r, two[1], "the person's pick (second of the tied bins) explodes");
    let r0 = btsim_core::heat::choose_exploding_bin_with(&mut b, u, &two, &mut |_, _, _| Some(0));
    assert_eq!(r0, two[0]);
    // a bot is not asked: the seeded random stub picks one of the two
    let rb = btsim_core::heat::choose_exploding_bin_with(&mut b, u, &two, &mut |_, _, _| None);
    assert!(rb == two[0] || rb == two[1]);
}

// ---- the command console's second warrior (p.203): own skills, swapped with the seat ----
#[test]
fn the_command_console_warriors_swap_skills_with_their_seats_and_the_wish_picks_the_pilot() {
    use btsim_core::mech_state as ms;
    let (mut b, _g, _l) = battle("e");
    b.units[0].cockpit_type = Some("Command Console".into());
    b.units[0].gunnery = 4;
    b.units[0].piloting = 5;
    b.units[0].secondary_skills = Some((2, 3));
    assert!(ms::console_active(&b.units[0]));
    ms::swap_warriors(&mut b.units[0]);
    assert_eq!((b.units[0].gunnery, b.units[0].piloting), (2, 3), "warrior B pilots: B's skills");
    assert_eq!(b.units[0].secondary_skills, Some((4, 5)));
    assert!(b.units[0].console_b_pilots);
    ms::swap_warriors(&mut b.units[0]);
    assert_eq!((b.units[0].gunnery, b.units[0].piloting), (4, 5));
    // a person's wish: B should pilot -> the stub says swap; with A already piloting and A wished, no swap
    let nm = b.units[0].side_name.clone().unwrap();
    b.player.unit_mut(&nm).console_pilot = Some("B".into());
    assert!(btsim_core::stubs::stub_console_swap(&mut b, &nm, 0, 0, false));
    b.player.unit_mut(&nm).console_pilot = Some("A".into());
    assert!(!btsim_core::stubs::stub_console_swap(&mut b, &nm, 3, 0, false), "the wish beats the 'when needed' default");
    // the primary seat destroyed: the second warrior takes over for good, with its skills
    let _ = ms::console_takes_over(&mut b.units[0], "test");
    assert_eq!((b.units[0].gunnery, b.units[0].piloting), (2, 3));
}

#[test]
fn a_half_load_halves_a_bins_rounds_before_a_munition_multiplier() {
    // Core p.37 "Ammo Bin Loads": a bin may carry half its rounds (rounded down); a special munition's multiplier comes after
    use btsim_core::ammo;
    use btsim_core::equipment::Slot;
    let (mut b, _g, _l) = battle("f");
    let loc = b.units[0].crits.iter().find_map(|(l, v)| v.iter().any(|s| matches!(s, Slot::Item(_))).then(|| l.clone())).unwrap();
    let slot = b.units[0].crits[&loc].iter().position(|s| matches!(s, Slot::Item(_))).unwrap();
    let Slot::Item(id) = b.units[0].crits[&loc][slot].clone() else { unreachable!() };
    b.units[0].items[id].category = Some("ammo".into());
    b.units[0].items[id].shots_left = Some(15);
    ammo::halve_bin(&mut b, 0, &loc, slot);
    assert_eq!(b.units[0].items[id].shots_left, Some(7), "15 rounds, half rounded down");
    ammo::halve_bin(&mut b, 0, "NoSuchLocation", 0); // a bin that is not there is a log line, not a crash
}
