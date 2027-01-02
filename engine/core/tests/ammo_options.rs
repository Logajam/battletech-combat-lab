// The Core ammunition options added 2026-12-02 (pp.190-193): flak, acid (AX), Smoke IV, Inferno IV, Thunder IV and thunder
// missiles, with the fire (p.123), smoke thinning (p.190) and minefield (p.156) rules they need.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::electronics::{self, FireControl};
use btsim_core::fire_modes::{self, ShotPlan};
use btsim_core::hex_geometry;
use btsim_core::{attack_resolution, hex_attack};
use btsim_core::hex_munitions as hm;
use btsim_core::mech_state::{ArmorType, DamageType};
use btsim_core::pyfmt::Num;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;

fn battle(seed: u64) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!("ammo_options_{}_{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(seed)))
}

/// Stand unit `u` on a hex with all six neighbours on the board, and return it.
fn xy(b: &mut Battle, u: usize) -> (i64, i64) {
    let mut keys: Vec<String> = b.board.hexes.keys().cloned().collect();
    keys.sort();
    for k in keys {
        let c = hex_geometry::parse_hex_label(&k).unwrap();
        if hex_geometry::FACING_DELTAS.iter().all(|(dx, dy)| hex_geometry::hex_label(c.0 + dx, c.1 + dy).is_ok_and(|l| b.board.hexes.contains_key(&l))) {
            b.units[u].hex = Some(k);
            return c;
        }
    }
    panic!("no hex with a full ring");
}

fn plan(munition: &str, kind: &str) -> ShotPlan {
    ShotPlan { guidance: FireControl { munition: munition.into(), ..FireControl::plain() }, ..ShotPlan::with_kind(kind) }
}

#[test]
fn flak_is_a_cluster_of_the_autocannon_rating_in_five_point_groups() {
    let mut b = battle(1);
    let (u, w) = (0, btsim_core::damage_resolution::get_weapons(&b.units[0])[0]);
    b.units[u].items[w].damage_per_shot = Some(20);
    let p = plan("flak", "");
    assert_eq!(fire_modes::damage_per(&mut b, u, w, &p), Some(1), "each cluster hit is 1 point");
    assert_eq!(fire_modes::column(&mut b, u, w, &p), Some(20), "the column is the autocannon's rating");
    assert_eq!(fire_modes::grouping(&mut b, u, w, &p), 5, "grouping C5");
    assert!(!fire_modes::aimable(&mut b, u, w, &p), "no aimed shot with flak");
}

#[test]
fn acid_missiles_do_three_points_against_the_four_armors_and_two_against_the_rest() {
    let mut b = battle(2);
    let loc = "Center Torso".to_string();
    let loc = if b.units[0].locations.contains_key(&loc) { loc } else { b.units[0].locations.keys().next().unwrap().clone() };
    for (armor, expect) in [(ArmorType::Reactive, 3), (ArmorType::FerroLamellor, 3), (ArmorType::BallisticReinforced, 3), (ArmorType::Reflective, 3), (ArmorType::Standard, 2), (ArmorType::Hardened, 1)] {
        b.units[0].armor_type.insert(loc.clone(), armor);
        b.units[0].locations.get_mut(loc.as_str()).unwrap().armor = Num::I(10);
        btsim_core::damage_resolution::apply_damage(&mut b, 0, &loc, Num::I(2), "armor", DamageType::Acid);
        let left = b.units[0].locations[loc.as_str()].armor;
        assert_eq!(left, Num::I(10 - expect), "{:?}", armor);
    }
    // fewer than 3 points of an affected armor left: an ordinary 2-point missile
    b.units[0].armor_type.insert(loc.clone(), ArmorType::Reactive);
    b.units[0].locations.get_mut(loc.as_str()).unwrap().armor = Num::I(2);
    btsim_core::damage_resolution::apply_damage(&mut b, 0, &loc, Num::I(2), "armor", DamageType::Acid);
    assert!(b.units[0].locations[loc.as_str()].armor <= Num::I(1), "an ordinary missile against reactive armor: two points cost one armor point");
}

#[test]
fn smoke_iv_fills_the_hex_and_its_ring_with_heavy_smoke_that_thins_then_clears() {
    let mut b = battle(3);
    let at = xy(&mut b, 0);
    let label = hex_geometry::hex_label(at.0, at.1).unwrap();
    hm::smoke_iv(&mut b, at, 2);
    assert!(b.board.hexes[&label].smoke.is_none(), "not before the next phase (p.190)");
    btsim_core::smoke::settle(&mut b);
    let s = b.board.hexes[&label].smoke.clone().expect("smoke in the struck hex");
    assert_eq!(s.density, btsim_core::smoke::HEAVY);
    assert!(hm::hex_and_ring(&b, at).len() >= 4, "the ring is on the board");
    for l in hm::hex_and_ring(&b, at) {
        assert_eq!(b.board.hexes[&l].smoke.as_ref().unwrap().density, btsim_core::smoke::HEAVY, "{}", l);
    }
    btsim_core::smoke::end_phase(&mut b, 2);
    assert_eq!(b.board.hexes[&label].smoke.as_ref().unwrap().density, btsim_core::smoke::HEAVY, "still heavy in the turn it was made");
    btsim_core::smoke::end_phase(&mut b, 3);
    assert_eq!(b.board.hexes[&label].smoke.as_ref().unwrap().density, btsim_core::smoke::LIGHT, "light in the End Phase of the next turn");
    btsim_core::smoke::end_phase(&mut b, 4);
    assert!(b.board.hexes[&label].smoke.is_none(), "gone the turn after");
}

#[test]
fn inferno_iv_sets_the_hex_and_ring_on_fire_and_heats_the_units_in_them() {
    let mut b = battle(4);
    let at = xy(&mut b, 0);
    let label = hex_geometry::hex_label(at.0, at.1).unwrap();
    assert_eq!(hm::fire_heat_phase(&b, 0), 0);
    hm::inferno_iv(&mut b, at);
    assert!(b.fires.contains(&label));
    assert_eq!(b.units[0].outside_heat, Some(hm::INFERNO_IV_HEAT), "10 heat to the unit in the hex");
    assert_eq!(hm::fire_heat_phase(&b, 0), 5, "5 heat for standing in a burning hex at the start of the Heat Phase");
    assert!(b.board.hexes[&label].smoke.is_some(), "a hex on fire counts as light smoke");
}

#[test]
fn a_minefield_attacks_a_unit_that_enters_and_loses_a_grouping_when_it_hits() {
    let (mut hits, mut misses) = (0, 0);
    for seed in 1..60u64 {
        let mut b = battle(seed);
        let at = xy(&mut b, 0);
        let label = hex_geometry::hex_label(at.0, at.1).unwrap();
        hm::lay_minefield(&mut b, &label, "Red", 6);
        assert_eq!(b.minefields[0].tn(), 7, "a Heavy field needs 7");
        let total = |b: &Battle| b.units[0].locations.values().map(|l| l.armor.f() + l.structure.f() + l.rear_armor.map_or(0.0, |r| r.f())).sum::<f64>();
        let before = total(&b);
        hm::trigger(&mut b, 0, &label);
        if b.minefields.first().map_or(0, |m| m.clusters) == 5 {
            hits += 1;
            assert!(total(&b) < before, "a hit hurts");
        } else {
            misses += 1;
            assert_eq!(b.minefields[0].clusters, 6, "a miss changes nothing");
            assert_eq!(total(&b), before);
        }
    }
    assert!(hits > 0 && misses > 0, "both outcomes occur ({} hits, {} misses)", hits, misses);
}

#[test]
fn minefields_of_one_side_combine_up_to_six_groupings_and_density_follows_the_count() {
    let mut b = battle(5);
    hm::lay_minefield(&mut b, "0101", "Red", 2);
    assert_eq!(b.minefields[0].density(), "Light");
    assert_eq!(b.minefields[0].tn(), 9);
    hm::lay_minefield(&mut b, "0101", "Red", 2);
    assert_eq!((b.minefields[0].clusters, b.minefields[0].density(), b.minefields[0].tn()), (4, "Medium", 8));
    hm::lay_minefield(&mut b, "0101", "Red", 4);
    assert_eq!((b.minefields[0].clusters, b.minefields[0].density()), (6, "Heavy"), "never more than 6");
    hm::lay_minefield(&mut b, "0101", "Blue", 2);
    assert_eq!(b.minefields.len(), 2, "the other side's field is its own");
    assert_eq!((hm::thunder_missile_clusters(5), hm::thunder_missile_clusters(10), hm::thunder_missile_clusters(15), hm::thunder_missile_clusters(20)), (0, 2, 2, 4));
}

#[test]
fn thunder_missiles_aim_at_the_hex_with_the_immobile_target_bonus_and_arrow_rounds_do_not() {
    let missile = ShotPlan { guidance: FireControl { munition: "thunder".into(), note: "thunder missiles (lay a minefield)".into(), ..FireControl::plain() }, ..ShotPlan::with_kind("artillery") };
    assert!(missile.thunder_missile());
    assert_eq!(missile.tn(), fire_modes::THUNDER_MISSILE_TN);
    let arrow = plan("thunder", "artillery");
    assert!(!arrow.thunder_missile());
    assert!(fire_modes::is_hex_effect(&arrow) && fire_modes::is_hex_effect(&missile));
    let _ = electronics::FireControl::plain();
}

// ---- the whole path: an Arrow IV launcher firing each hex round at a target ----------------------------------------------
fn arrow_battle(seed: u64) -> (Battle, usize, usize, usize) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1000);
    let dir = std::env::temp_dir().join(format!("ammo_arrow_{}_{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "cov_arrow_tag/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("cov_arrow_tag")).battle(Box::new(PcgDice::new(seed)));
    for u in 0..b.units.len() {
        for w in btsim_core::damage_resolution::get_weapons(&b.units[u]) {
            if btsim_core::weapon_profiles::is_arrow(&mut b, u, w) {
                let target = (0..b.units.len()).find(|t| *t != u).unwrap();
                return (b, u, w, target);
            }
        }
    }
    panic!("no Arrow IV in the scenario");
}

fn fire(b: &mut Battle, a: usize, w: usize, t: usize, munition: &str) {
    use btsim_core::attack_resolution::{resolve_one_attack, Cover, DeclaredAttack};
    let guidance = electronics::control_for(b, a, w, t, munition);
    let attack = DeclaredAttack { weapon: w, target: t, tn: 7, roll: 12, hit: true, side: "front".into(), aimed_at: None, cover: Cover::No, ams: None, apds: None, screen: 0, fire: Some(ShotPlan { guidance, ..ShotPlan::with_kind("artillery") }), pod_value: 0.0 };
    resolve_one_attack(b, a, t, &attack);
}

#[test]
fn an_arrow_iv_launcher_lays_smoke_fire_and_a_minefield_on_the_targets_hex() {
    for (munition, seed) in [("smoke", 11), ("inferno_iv", 12), ("thunder", 13)] {
        let (mut b, a, w, t) = arrow_battle(seed);
        // put the target on the board's middle and the launcher well away
        let c = xy(&mut b, t);
        let label = hex_geometry::hex_label(c.0, c.1).unwrap();
        let hp = |b: &Battle| b.units[t].locations.values().map(|l| l.armor.f() + l.structure.f()).sum::<f64>();
        let before = hp(&b);
        fire(&mut b, a, w, t, munition);
        assert_eq!(hp(&b), before, "{} does no damage", munition);
        match munition {
            "smoke" => {
                btsim_core::smoke::settle(&mut b); // the end of the phase
                assert_eq!(b.board.hexes[&label].smoke.as_ref().unwrap().density, btsim_core::smoke::HEAVY)
            }
            "inferno_iv" => assert!(b.fires.contains(&label) && b.units[t].outside_heat == Some(10)),
            _ => assert_eq!((b.minefields.len(), b.minefields[0].clusters, b.minefields[0].hex.clone()), (1, 6, label)),
        }
    }
}

// ---- firing at a hex (hex_attack.rs; T1, 2026-12-12: these two were written for hex_fire.rs, removed with the hex-attack rework, P20) --
/// A hex 7 to 17 hexes from unit `a` that `w` can be fired at with `round` (in range, arc and line of sight), with its attack context.
fn hex_for(b: &mut Battle, a: usize, w: usize, round: &str) -> (String, hex_attack::HexCtx) {
    let c = xy(b, a);
    let mut keys: Vec<String> = b.board.hexes.keys().cloned().collect();
    keys.sort();
    for k in keys {
        let d = btsim_core::los::hex_distance(c, hex_geometry::parse_hex_label(&k).unwrap());
        if !(7..=17).contains(&d) {
            continue;
        }
        let Ok(ctx) = hex_attack::prepare(b, a, &k, false) else { continue };
        let Some(r) = hex_attack::rounds(b, a, w).into_iter().find(|r| r.munition == round) else { continue };
        if hex_attack::weapon_tn(b, &ctx, w, &r).is_ok() {
            return (k, ctx);
        }
    }
    panic!("no hex in range, arc and sight");
}

#[test]
fn a_person_can_fire_an_arrow_iv_at_an_empty_hex_and_the_round_has_its_effect() {
    for munition in ["standard", "smoke", "inferno_iv", "thunder"] {
        let (mut b, a, w, _t) = arrow_battle(21);
        // load the launcher's first bin with the round under test (the second, homing, bin stays) and pick it, as the weapon grid's mode does
        for it in b.units[a].items.iter_mut() {
            if it.category.as_deref() == Some("ammo") && it.munition.as_deref() == Some("standard") {
                it.munition = Some(munition.to_string());
            }
        }
        let name = b.units[a].side_name.clone().unwrap_or_default();
        b.player.unit_mut(&name).munition.insert(w, munition.to_string());
        assert!(hex_attack::rounds(&mut b, a, w).iter().any(|r| r.munition == munition), "{} is offered", munition);
        assert_eq!(hex_attack::chosen_round(&mut b, a, w).map(|r| r.munition), Some(munition.to_string()), "the pick is the round fired");
        let (hex, ctx) = hex_for(&mut b, a, w, munition);
        let mut rep = attack_resolution::SideReport::default();
        let fired = hex_attack::fire(&mut b, &ctx, &hex_attack::HexChoice { weapons: vec![w], twist: None }, &mut rep);
        assert_eq!(fired, vec![w], "{} is fired", munition);
        assert!(rep.weapon_heat >= 0);
        // the weapon is spent for the phase: the hex is the unit's primary target and the launcher is used
        let st = btsim_core::split_fire::state_of(&b, a).unwrap();
        assert_eq!(st.primary, btsim_core::split_fire::Aim::Hex(hex.clone()));
        assert!(st.used.contains(&w));
        let log = b.log.lines.join("\n");
        assert!(log.contains(&format!("-> hex {}", hex)), "{}", log);
    }
}

#[test]
fn a_hex_shot_out_of_range_is_refused() {
    let (mut b, a, w, _t) = arrow_battle(22);
    let here = b.units[a].hex.clone().unwrap_or_else(|| {
        xy(&mut b, a);
        b.units[a].hex.clone().unwrap()
    });
    // the unit's own hex is inside the launcher's minimum range: no round can be fired there
    let refused = match hex_attack::prepare(&mut b, a, &here, true) {
        Err(_) => true,
        Ok(ctx) => hex_attack::rounds(&mut b, a, w).iter().all(|r| hex_attack::weapon_tn(&mut b, &ctx, w, r).is_err()),
    };
    assert!(refused, "a shot at the unit's own hex is refused");
    assert!(btsim_core::split_fire::state_of(&b, a).is_none_or(|s| s.used.is_empty()), "no shot was made");
}

/// What lies on the board is reported for the pages (and each replay step) as three lists: fires, minefields (hex, clusters) and smoke (hex, density).
#[test]
fn the_board_effects_are_reported_for_the_pages_and_the_replay() {
    use btsim_core::history;
    let mut b = battle(5);
    let e = history::effects(&b);
    assert_eq!((e["fires"].as_array().unwrap().len(), e["mines"].as_array().unwrap().len(), e["smoke"].as_array().unwrap().len()), (0, 0, 0));
    hm::lay_minefield(&mut b, "0303", "Red", 3);
    b.fires.insert("0404".to_string());
    b.board.hexes.get_mut("0505").unwrap().smoke = Some(btsim_core::board_parser::Smoke { density: "2".into(), until: 5, thin_at: 0 });
    let e = history::effects(&b);
    assert_eq!(e["mines"][0][0], "0303");
    assert_eq!(e["mines"][0][1], 3);
    assert_eq!(e["fires"][0], "0404");
    assert_eq!((e["smoke"][0][0].as_str(), e["smoke"][0][1].as_i64()), (Some("0505"), Some(2)));
}

/// The bin a person picks decides the round fired at a hex, as it does at a unit (the owner, 2026-12-12: an iNarc aimed at a hex showed Nemesis from its
/// second bin but fired Haywire). Here the launcher's mode says standard while the bin picked holds homing rounds: the homing round is the one fired,
/// and its shot comes out of that bin.
#[test]
fn a_picked_bin_decides_the_round_fired_at_a_hex() {
    let (mut b, a, w, _t) = arrow_battle(23);
    let bins = btsim_core::ammo::bins_for(&b.units[a], w);
    let homing = *bins.iter().find(|&&i| b.units[a].items[i].munition.as_deref() == Some("homing")).expect("a homing bin");
    let name = b.units[a].side_name.clone().unwrap_or_default();
    b.player.unit_mut(&name).munition.insert(w, "standard".to_string());
    assert_eq!(hex_attack::chosen_round(&mut b, a, w).map(|r| r.munition), Some("standard".to_string()), "with no bin picked the mode decides");
    b.player.unit_mut(&name).bin.insert(w, homing);
    assert_eq!(hex_attack::chosen_round(&mut b, a, w).map(|r| r.munition), Some("homing".to_string()), "the picked bin decides");
    // the weapon row the page shows says the same round as the bin it marks
    let (hex, _ctx) = hex_for(&mut b, a, w, "homing");
    let ctx = hex_attack::prepare(&mut b, a, &hex, true).unwrap();
    let decl = hex_attack::decl_json(&mut b, &ctx);
    let row = decl["weapons"].as_array().unwrap().iter().find(|r| r["id"] == serde_json::json!(w)).expect("the launcher's row").clone();
    assert_eq!(row["mode"], serde_json::json!("homing"), "{}", row);
    let marked: Vec<_> = row["bins"].as_array().unwrap().iter().filter(|x| x["selected"] == serde_json::json!(true)).map(|x| x["munition"].clone()).collect();
    assert_eq!(marked, vec![serde_json::json!("homing")], "{}", row);
}
