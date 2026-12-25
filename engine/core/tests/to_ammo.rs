//! TO:AUE ammunition built on 2026-12-13 (the owner): 'Mech mortar rounds (shaped charge = the default, airburst), the missile rounds on MMLs, and Copperhead shells.
//! Input: the `to_mortar`, `to_mml` and `to_copperhead` scenarios of engine/reference/scenarios.zip (`tools/make_to_ammo_scenarios.py`).
use btsim_core::ammo;
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::equipment::Slot;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle(name: &str, seed: u64) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("to_ammo_{}_{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), &format!("{}/*", name), "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join(name)).battle(Box::new(PcgDice::new(seed)));
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    b.board_changed();
    b
}

/// the ammunition bins of unit `u` that feed `feeds`: (item, munition, kind)
fn bins(b: &Battle, u: usize, feeds: &str) -> Vec<(usize, String, String)> {
    (0..b.units[u].items.len())
        .filter(|i| b.units[u].items[*i].category.as_deref() == Some("ammo") && b.units[u].items[*i].feeds.as_deref() == Some(feeds))
        .map(|i| (i, b.units[u].items[i].munition.clone().unwrap_or_default(), b.units[u].items[i].kind.clone().unwrap_or_default()))
        .collect()
}

fn hp(b: &Battle, u: usize) -> f64 {
    b.units[u].locations.values().map(|l| l.armor.f() + l.structure.f()).sum::<f64>()
}

fn first_weapon(b: &mut Battle, u: usize, pat: &str) -> usize {
    btsim_core::damage_resolution::get_weapons(&b.units[u]).into_iter().find(|w| b.units[u].items[*w].name.contains(pat)).unwrap_or_else(|| panic!("no {} on unit {}", pat, u))
}

/// choose a bin's round through the setup call, as the unit's configure window does
fn load(b: &mut Battle, u: usize, id: usize, munition: &str) {
    let (loc, slot) = b.units[u].crits.iter().find_map(|(l, v)| v.iter().position(|s| matches!(s, Slot::Item(i) if *i == id)).map(|p| (l.clone(), p))).expect("the bin sits in a slot");
    ammo::choose_bin_munition(b, u, &loc, slot, munition);
}

// ---- 'Mech mortars -------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_mortar_bin_named_by_its_round_code_loads_that_round_and_a_plain_one_is_shaped_charge() {
    let b = battle("to_mortar", 1);
    let all = bins(&b, 0, "Clan Mech Mortar-8");
    assert_eq!(all.len(), 6, "six one-ton bins (Osteon A)");
    assert_eq!(all.iter().filter(|x| x.1 == "airburst").count(), 3, "AB bins: airburst");
    assert_eq!(all.iter().filter(|x| x.1 == "standard").count(), 3, "SC bins: shaped charge, the round a mortar fires when none is named (TO:AUE p.185)");
}

#[test]
fn a_mortar_bin_may_be_loaded_with_shaped_charge_or_airburst_in_the_setup() {
    let mut b = battle("to_mortar", 2);
    let (id, ..) = bins(&b, 0, "Clan Mech Mortar-8").into_iter().find(|x| x.1 == "standard").unwrap();
    assert_eq!(ammo::bin_choices(&b, 0, id), vec!["standard", "airburst"]);
    load(&mut b, 0, id, "airburst");
    assert_eq!(b.units[0].items[id].munition.as_deref(), Some("airburst"));
    load(&mut b, 0, id, "standard");
    assert_eq!(b.units[0].items[id].munition.as_deref(), Some("standard"));
    // the other four rounds of TO:AUE pp.185-187 are not built and are not offered
    assert!(!ammo::bin_choices(&b, 0, id).contains(&"flare"));
}

#[test]
fn the_unbuilt_mortar_codes_keep_their_own_names_so_they_are_not_mistaken_for_shaped_charge() {
    assert_eq!([ammo::mortar_munition("SC"), ammo::mortar_munition("AB"), ammo::mortar_munition("AP"), ammo::mortar_munition("FL"), ammo::mortar_munition("SG"), ammo::mortar_munition("SM")],
        ["standard", "airburst", "mortar_ap", "flare", "mortar_semiguided", "mortar_smoke"]);
    assert!(ammo::mortar_round_unbuilt("flare") && !ammo::mortar_round_unbuilt("airburst") && !ammo::mortar_round_unbuilt("standard"));
}

#[test]
fn airburst_shells_are_never_offered_against_a_unit_only_shaped_charge_is() {
    let mut b = battle("to_mortar", 3);
    let w = first_weapon(&mut b, 0, "Mortar");
    let plans = btsim_core::fire_modes::kind_options(&mut b, 0, w, 1);
    assert!(!plans.is_empty(), "the shaped-charge bins still fire at units");
    assert!(plans.iter().all(|p| p.munition() != "airburst"));
    // with every bin airburst the mortar has no shot at a unit at all
    for (id, ..) in bins(&b, 0, "Clan Mech Mortar-8") {
        load(&mut b, 0, id, "airburst");
    }
    assert!(btsim_core::fire_modes::kind_options(&mut b, 0, w, 1).is_empty(), "an airburst-only mortar cannot be aimed at a unit");
}

#[test]
fn an_airburst_volley_does_one_damage_a_shell_to_every_unit_in_the_hex() {
    let mut b = battle("to_mortar", 4);
    let w = first_weapon(&mut b, 0, "Mortar");
    b.units[0].hex = Some("0505".into());
    b.units[1].hex = Some("0510".into());
    let at = btsim_core::hex_geometry::parse_hex_label("0510").unwrap();
    let before = hp(&b, 1);
    btsim_core::hex_munitions::airburst(&mut b, 0, w, at);
    assert_eq!(before - hp(&b, 1), 8.0, "a Mortar-8 volley: 8 shells, 1 point each");
    assert!(b.log.lines.iter().any(|l| l.contains("airburst")), "the log names it");
    // a unit in another hex is untouched
    let mine = hp(&b, 0);
    btsim_core::hex_munitions::airburst(&mut b, 0, w, at);
    assert_eq!(hp(&b, 0), mine);
}

#[test]
fn an_airburst_round_is_offered_at_a_hex_and_has_no_immobile_bonus() {
    let mut b = battle("to_mortar", 5);
    let w = first_weapon(&mut b, 0, "Mortar");
    for (id, ..) in bins(&b, 0, "Clan Mech Mortar-8") {
        load(&mut b, 0, id, "airburst");
    }
    let rounds = btsim_core::hex_attack::rounds(&mut b, 0, w);
    assert_eq!(rounds.iter().map(|r| r.munition.as_str()).collect::<Vec<_>>(), vec!["airburst"]);
    assert_eq!(btsim_core::hex_attack::effect_word(&mut b, 0, w, &rounds[0]), "area effect");
}

// ---- MML rounds ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn an_mml_bin_takes_the_rounds_of_the_launcher_it_is_loaded_as() {
    let mut b = battle("to_mml", 6);
    let all = bins(&b, 0, "ISMML9");
    let lrm = all.iter().find(|x| x.2 == "lrm").expect("an LRM bin").0;
    let srm = all.iter().find(|x| x.2 == "srm").expect("an SRM bin").0;
    let l = ammo::bin_choices(&b, 0, lrm);
    let s = ammo::bin_choices(&b, 0, srm);
    for m in ["standard", "narc", "semiguided", "heat_seeking", "arad", "ftl", "magnetic_pulse", "incendiary", "mine_clearance", "swarm", "swarm_i"] {
        assert!(l.contains(&m), "LRM mode: {}", m);
    }
    for m in ["standard", "narc", "inferno", "ax", "heat_seeking", "arad", "magnetic_pulse", "mine_clearance", "tandem"] {
        assert!(s.contains(&m), "SRM mode: {}", m);
    }
    assert!(!l.contains(&"tandem") && !s.contains(&"swarm") && !s.contains(&"ftl"), "tandem is an SRM round; swarm and follow-the-leader are LRM rounds");
    assert!(!l.contains(&"thunder"), "an MML 9 is under class 10 and lays no minefield (Core p.193)");
    load(&mut b, 0, srm, "tandem");
    assert_eq!(b.units[0].items[srm].munition.as_deref(), Some("tandem"));
    load(&mut b, 0, lrm, "swarm");
    assert_eq!(b.units[0].items[lrm].munition.as_deref(), Some("swarm"));
}

#[test]
fn an_mml_loaded_with_special_rounds_offers_them_as_shot_options() {
    for seed in 1..=4u64 {
        let mut b = battle("to_mml", 40 + seed);
        let all = bins(&b, 0, "ISMML9");
        for (id, _, kind) in &all {
            load(&mut b, 0, *id, if kind == "lrm" { "swarm" } else { "tandem" });
        }
        let w = first_weapon(&mut b, 0, "MML");
        let plans = btsim_core::fire_modes::kind_options(&mut b, 0, w, 1);
        assert!(plans.iter().any(|p| p.munition() == "swarm" || p.munition() == "tandem"), "the special rounds are shot options: {:?}", plans.iter().map(|p| p.munition().to_string()).collect::<Vec<_>>());
    }
}

// ---- Copperhead ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_sniper_bin_named_copperhead_loads_copperhead_shells_and_may_be_switched() {
    let mut b = battle("to_copperhead", 7);
    let all = bins(&b, 0, "ISSniper");
    assert!(!all.is_empty());
    assert!(all.iter().all(|x| x.1 == "copperhead"), "{:?}", all);
    let id = all[0].0;
    assert_eq!(ammo::bin_choices(&b, 0, id), vec!["standard", "copperhead"]);
    load(&mut b, 0, id, "standard");
    assert_eq!(b.units[0].items[id].munition.as_deref(), Some("standard"));
}

#[test]
fn a_copperhead_shell_is_a_round_for_a_hex_like_the_homing_arrow() {
    let mut b = battle("to_copperhead", 8);
    let w = first_weapon(&mut b, 0, "Sniper");
    let rounds = btsim_core::hex_attack::rounds(&mut b, 0, w);
    assert!(rounds.iter().any(|r| r.munition == "copperhead"));
    let r = rounds.iter().find(|r| r.munition == "copperhead").unwrap();
    assert_eq!(btsim_core::hex_attack::effect_word(&mut b, 0, w, r), "homing");
}

#[test]
fn a_copperhead_shell_hits_a_designated_target_for_the_pieces_damage_and_misses_for_five_area_damage() {
    let (mut hits, mut misses) = (0, 0);
    for seed in 50..70u64 {
        let mut b = battle("to_copperhead", seed);
        let w = first_weapon(&mut b, 0, "Sniper");
        b.units[0].hex = Some("0505".into());
        b.units[1].hex = Some("0510".into());
        let from = btsim_core::hex_geometry::parse_hex_label("0505").unwrap();
        let at = btsim_core::hex_geometry::parse_hex_label("0510").unwrap();
        b.units[1].tag_designated = Some("mech".into());
        b.spots.push(btsim_core::spotting::Spot { spotter: 0, target: 1, fires: true, tag: true });
        let before = hp(&b, 1);
        btsim_core::artillery::homing_payload(&mut b, 0, w, at, from, 1, 1, &mut btsim_core::artillery::nearest_pick);
        match before - hp(&b, 1) {
            x if x == 10.0 => hits += 1,   // a Sniper's Copperhead: 10 direct-fire damage (TO:AUE p.167, table p.226)
            x if x == 5.0 => misses += 1,  // 3 or less: 5 area-effect damage to the hex
            x => panic!("seed {}: lost {}", seed, x),
        }
    }
    assert!(hits > 0 && misses > 0, "both outcomes over 20 seeds: {} hits, {} misses", hits, misses);
}

#[test]
fn an_airburst_shot_at_a_hex_is_four_higher_than_shaped_charge_and_a_hit_burns_the_whole_volley() {
    // the hex holds the target; a shaped-charge shot at a hex takes the immobile -4 (Core p.64), an airburst one never does (TO:AUE p.185)
    let mut b = battle("to_mortar", 9);
    let w = first_weapon(&mut b, 0, "Mortar");
    b.units[0].hex = Some("0805".into());
    b.units[0].facing = "N".into();
    b.units[1].hex = Some("0802".into());
    let ctx = btsim_core::hex_attack::prepare(&mut b, 0, "0802", false).expect("a hex three away can be aimed at");
    let rounds = btsim_core::hex_attack::rounds(&mut b, 0, w);
    let standard = rounds.iter().find(|r| r.munition == "standard").cloned().expect("shaped charge bins are loaded");
    let ab_bins: Vec<usize> = bins(&b, 0, "Clan Mech Mortar-8").into_iter().filter(|x| x.1 == "airburst").map(|x| x.0).collect();
    assert!(!ab_bins.is_empty());
    let airburst = btsim_core::hex_attack::rounds(&mut b, 0, w).into_iter().find(|r| r.munition == "airburst").expect("airburst bins are loaded");
    let tn_std = btsim_core::hex_attack::weapon_tn(&mut b, &ctx, w, &standard).unwrap();
    let tn_ab = btsim_core::hex_attack::weapon_tn(&mut b, &ctx, w, &airburst).unwrap();
    assert_eq!(tn_ab - tn_std, 4, "no immobile -4 for the airburst");
    // fire it (pick the airburst through the bin the person picked) over several seeds: a hit costs the target exactly the 8 shells
    let mut hit_once = false;
    for seed in 70..90u64 {
        let mut b = battle("to_mortar", seed);
        let w = first_weapon(&mut b, 0, "Mortar");
        b.units[0].hex = Some("0805".into());
        b.units[0].facing = "N".into();
        b.units[1].hex = Some("0802".into());
        for (id, ..) in bins(&b, 0, "Clan Mech Mortar-8") {
            load(&mut b, 0, id, "airburst");
        }
        let ctx = btsim_core::hex_attack::prepare(&mut b, 0, "0802", false).unwrap();
        let before = hp(&b, 1);
        let mut rep = btsim_core::attack_resolution::SideReport::default();
        let log_at = b.log.lines.len();
        btsim_core::hex_attack::fire(&mut b, &ctx, &btsim_core::hex_attack::HexChoice { weapons: vec![w], twist: None }, &mut rep);
        let text = b.log.lines[log_at..].join("\n");
        if text.contains("HIT") {
            hit_once = true;
            assert_eq!(before - hp(&b, 1), 8.0, "{}", text);
        } else {
            assert_eq!(before, hp(&b, 1), "a miss goes nowhere: {}", text);
        }
    }
    assert!(hit_once, "a hit in 20 seeds");
}

// ---- what the play page shows (the owner, 2026-12-13: "the name of the ammo bin did not update in the weapons tab or the critical tab") --------

#[test]
fn a_bin_loaded_with_a_special_round_is_named_for_it_on_the_play_page_and_a_plain_bin_keeps_its_name() {
    let b = battle("to_mortar", 1);
    let all = bins(&b, 0, "Clan Mech Mortar-8");
    let ab = all.iter().find(|x| x.1 == "airburst").unwrap().0;
    let sc = all.iter().find(|x| x.1 == "standard").unwrap().0;
    let named = btsim_core::mech_state::loaded_name(&b.units[0].items[ab]);
    assert!(named.starts_with(&b.units[0].items[ab].name) && named.ends_with("(Airburst)"), "{}", named);
    assert_eq!(btsim_core::mech_state::loaded_name(&b.units[0].items[sc]), b.units[0].items[sc].name, "a standard bin keeps the file's name");
    // the Crits tab's slot names carry it too
    let any = b.units[0].crits.keys().any(|l| btsim_core::mech_state::display_crits_loaded(&b.units[0], l).iter().any(|n| n.ends_with("(Airburst)")));
    assert!(any, "an airburst bin's slot reads as airburst");
}
