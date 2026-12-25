//! Apollo saturation (Core p.197; the owner, 2026-12-10: "Apollo is a mode choice. It can either fire at a target, or it can have its mode switched
//! to saturation and fire at a hex"): the linked MRM fired at a HEX is an area-effect attack that takes no immobile -4, and damages EVERY unit in
//! the hex, friend or foe. Against a unit the saturation mode is not offered.
//! Input: the 2 v 2 mirror from engine/reference/scenarios.zip; unit 0's first weapon is turned into an Apollo-linked MRM 30 by hand.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::hex_attack::{self, HexChoice};
use btsim_core::scenario::Scenario;
use btsim_core::{attack_resolution, damage_resolution, fire_modes};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle(seed: u64) -> (Battle, usize) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("apollo_sat_{}_{}_{}", std::process::id(), seed, COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(seed)));
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    b.board_changed();
    let ws = damage_resolution::get_weapons(&b.units[0]);
    let (w, link) = (ws[0], ws[1]);
    {
        let it = &mut b.units[0].items[w];
        it.name = "MRM 30".into();
        it.canonical = Some("MRM30".into());
        it.damage_type = Some("Missile".into());
        it.damage_per_shot = Some(1);
        it.rack_size = Some(30);
        it.needs_ammo = Some(false);
        it.weapon_range = Some(btsim_core::equipment::WeaponRange { short: 3, medium: 8, long: 15, min: Some(0) });
        it.apollo = Some(link);
    }
    b.units[0].hex = Some("0512".into());
    b.units[0].facing = "N".into();
    b.units[0].move_mode = "Stand Still".into();
    (b, w)
}

fn armor(b: &Battle, u: usize) -> i64 {
    b.units[u].locations.values().map(|l| (l.armor.f() + l.rear_armor.map_or(0.0, |r| r.f()) + l.structure.f()) as i64).sum()
}

#[test]
fn saturation_is_offered_at_a_hex_only_and_has_no_immobile_modifier() {
    let (mut b, w) = battle(1);
    assert!(fire_modes::is_mrm(&mut b, 0, w) && fire_modes::apollo_live(&b.units[0], w));
    // against a unit: no saturation plan, only standard fire (Apollo cancels the MRM -1)
    let plans = fire_modes::kind_options(&mut b, 0, w, 1);
    assert!(plans.iter().all(|p| p.kind != "saturation") && plans.iter().any(|p| p.apollo), "unit plans: {:?}", plans.iter().map(|p| (&p.kind, p.apollo)).collect::<Vec<_>>());
    // at a hex: the saturation round
    let ctx = hex_attack::prepare(&mut b, 0, "0509", true).unwrap();
    let r = hex_attack::chosen_round(&mut b, 0, w).unwrap();
    assert_eq!(r.plan.kind, "saturation");
    assert_eq!(hex_attack::effect_word(&mut b, 0, w, &r), "area effect");
    let tn = hex_attack::weapon_tn(&mut b, &ctx, w, &r).unwrap();
    let rm = fire_modes::range_mod(&mut b, 0, w, &r.plan, 3).unwrap();
    assert_eq!(tn, ctx.pre_tn + rm + r.plan.tn(), "no immobile -4 (p.197)");
}

#[test]
fn a_saturation_hit_damages_every_unit_in_the_hex_friend_and_foe() {
    for seed in 1..40 {
        let (mut b, w) = battle(seed);
        let target = "0509".to_string();
        // an enemy, a friend of the firer and a second enemy all stand in the hex
        for u in 1..b.units.len() {
            b.units[u].hex = Some(target.clone());
        }
        let before: Vec<i64> = (0..b.units.len()).map(|u| armor(&b, u)).collect();
        let ctx = hex_attack::prepare(&mut b, 0, &target, false).unwrap();
        let mut rep = attack_resolution::SideReport::default();
        let log0 = b.log.lines.len();
        hex_attack::fire(&mut b, &ctx, &HexChoice { weapons: vec![w], twist: None }, &mut rep);
        let text = b.log.lines[log0..].join("\n");
        if !text.contains("saturation: cluster roll") {
            continue; // missed: Apollo never scatters, nothing happens
        }
        assert!(text.contains("area-effect damage to everything in hex"), "{}", text);
        let total: Vec<i64> = (1..b.units.len()).map(|u| before[u] - armor(&b, u)).collect();
        assert!(total.iter().all(|d| *d > 0), "every unit in the hex was hurt: {:?}\n{}", total, text);
        let teams: std::collections::HashSet<_> = (1..b.units.len()).map(|u| b.units[u].team.clone()).collect();
        assert!(b.units[0].team == b.units[1].team || teams.len() > 1, "friend and foe both stand in the hex");
        assert_eq!(armor(&b, 0), before[0], "the firer, outside the hex, is untouched");
        return;
    }
    panic!("no saturation salvo hit in 40 seeds");
}

#[test]
fn an_ams_that_engages_a_saturation_salvo_costs_its_heat() {
    for seed in 1..40 {
        let (mut b, w) = battle(seed);
        let target = "0509".to_string();
        let ws = damage_resolution::get_weapons(&b.units[1]);
        {
            let it = &mut b.units[1].items[ws[0]];
            it.name = "ISLaserAntiMissileSystem".into();
            it.canonical = Some("ISLASERANTIMISSILESYSTEM".into());
            it.needs_ammo = Some(false);
            it.heat = Some(7);
        }
        b.units[1].hex = Some(target.clone());
        b.units[1].facing = "S".into(); // faces the firer, so its AMS arc covers the attacker
        let ctx = hex_attack::prepare(&mut b, 0, &target, false).unwrap();
        let mut rep = attack_resolution::SideReport::default();
        let log0 = b.log.lines.len();
        hex_attack::fire(&mut b, &ctx, &HexChoice { weapons: vec![w], twist: None }, &mut rep);
        let text = b.log.lines[log0..].join("\n");
        if !text.contains("saturation: cluster roll") {
            continue;
        }
        assert!(b.ams_heat_owed.contains(&(1, 7)), "the engaging AMS owes its heat: {:?}\n{}", b.ams_heat_owed, text);
        return;
    }
    panic!("no saturation salvo hit in 40 seeds");
}

