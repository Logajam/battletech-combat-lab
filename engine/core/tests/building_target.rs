//! A building is a target of its own (Core p.56; the owner, 2026-12-03: "Technically a building is a different target then the hex", and
//! 2026-12-19: build it in to be ready for later). What the engine does so far at a building hex: a ranged attack from an ADJACENT hex always
//! hits it, a hit says what it would do to the building's Construction Factor (damage is not applied: buildings are passive terrain, backlog C2),
//! and the declaration names a building. At a plain hex nothing changes ("the ground does not care").
//! Input: the 2 v 2 mirror from engine/reference/scenarios.zip; unit 0's first weapon is turned into a medium laser by hand.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::hex_attack::{self, HexChoice};
use btsim_core::scenario::Scenario;
use btsim_core::{attack_resolution, damage_resolution};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn battle(seed: u64, building_at: Option<(&str, Option<&str>)>) -> (Battle, usize) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("bldg_target_{}_{}_{}", std::process::id(), seed, COUNTER.fetch_add(1, Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(seed)));
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    if let Some((hex, cf)) = building_at {
        let h = b.board.hexes.get_mut(hex).unwrap();
        h.features.0.insert("building".into(), vec!["2".into()]);
        if let Some(cf) = cf {
            h.features.0.insert("bldg_cf".into(), vec![cf.into()]);
        }
    }
    b.board_changed();
    let w = damage_resolution::get_weapons(&b.units[0])[0];
    {
        let it = &mut b.units[0].items[w];
        it.name = "Medium Laser".into();
        it.canonical = Some("MEDIUMLASER".into());
        it.damage_type = Some("Direct Fire".into());
        it.damage_per_shot = Some(5);
        it.needs_ammo = Some(false);
        it.apollo = None;
        it.weapon_range = Some(btsim_core::equipment::WeaponRange { short: 3, medium: 6, long: 9, min: Some(0) });
    }
    b.units[0].hex = Some("0512".into());
    b.units[0].facing = "N".into();
    b.units[0].move_mode = "Stand Still".into();
    (b, w)
}

fn shoot(b: &mut Battle, w: usize, hex: &str) -> String {
    let ctx = hex_attack::prepare(b, 0, hex, false).unwrap();
    let mut rep = attack_resolution::SideReport::default();
    let log0 = b.log.lines.len();
    hex_attack::fire(b, &ctx, &HexChoice { weapons: vec![w], twist: None }, &mut rep);
    b.log.lines[log0..].join("\n")
}

#[test]
fn a_building_hex_is_known_as_a_building_with_its_construction_factor() {
    let (mut b, _) = battle(1, Some(("0511", None)));
    assert_eq!(hex_attack::prepare(&mut b, 0, "0511", true).unwrap().building, Some(90), "no bldg_cf in the file: 90");
    let (mut b, _) = battle(1, Some(("0511", Some("45"))));
    let ctx = hex_attack::prepare(&mut b, 0, "0511", true).unwrap();
    assert_eq!(ctx.building, Some(45));
    assert_eq!(hex_attack::decl_json(&mut b, &ctx)["target_name"], "building in hex 0511");
    let (mut b, _) = battle(1, None);
    assert_eq!(hex_attack::prepare(&mut b, 0, "0511", true).unwrap().building, None);
}

#[test]
fn a_shot_from_the_next_hex_always_hits_the_building_and_says_what_it_would_do() {
    for seed in 1..20 {
        let (mut b, w) = battle(seed, Some(("0511", Some("45"))));
        let text = shoot(&mut b, w, "0511");
        assert!(text.contains("always hit"), "seed {seed}: adjacent attacks on a building always hit (p.56):\n{text}");
        assert!(text.contains("Construction Factor 45") && text.contains("5 damage"), "seed {seed}:\n{text}");
    }
}

#[test]
fn from_further_away_the_roll_decides_and_a_plain_hex_is_unchanged() {
    let (mut b, w) = battle(3, Some(("0509", None)));
    let text = shoot(&mut b, w, "0509");
    assert!(!text.contains("always hit"), "{text}");
    let (mut b, w) = battle(3, None);
    let text = shoot(&mut b, w, "0511");
    assert!(text.contains("the ground does not care") || text.contains("miss"), "{text}");
    assert!(!text.contains("Construction Factor"), "{text}");
}
