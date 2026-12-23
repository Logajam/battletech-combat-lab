//! Battle armor weapons with rules of their own (TW p.229; TO:AUE pp.98-99, 157-158). The expectations are worked out by hand from the pages.
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::equipment::EquipmentDb;
use btsim_core::infantry::Special;
use btsim_core::mech_state::{compute_walk_mp, DamageType, Mech};
use btsim_core::unit_kind::parse_unit;
use btsim_core::{advanced_weapons, infantry, infantry_fire};

const GOLEM: &str = include_str!("vehicles/golem_rock.blk"); // four assault suits, Ground MP 2, two weapon packs and a one-shot SRM 5 a suit
const PURIFIER: &str = include_str!("vehicles/purifier_narc.blk"); // four suits, a compact Narc with two pods each, Jumping MP 3
const NEPHILIM: &str = include_str!("vehicles/nephilim_capteam.blk"); // four assault suits with a taser each

fn load(text: &str, side: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some(side.into());
    m.side_name = Some(format!("{side} 1"));
    m.hex = Some(if side == "Red" { "0101" } else { "0109" }.into());
    m
}

fn battle(units: Vec<Mech>, dice: Vec<(char, i64, i64)>) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let board = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
    Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(dice)))
}

#[test]
fn weapon_packs_slow_a_squad_until_they_are_dropped() {
    let mut b = battle(vec![load(GOLEM, "Red"), load(GOLEM, "Blue")], vec![]);
    let d = b.units[0].infantry().unwrap();
    assert!(d.packs && !infantry::may_jump(d));
    assert_eq!(compute_walk_mp(&b.units[0]), 1, "2 MP less 2 for a heavy suit is 1 at least (TO:AUE pp.98-99)");
    infantry::end_packs(&mut b, 0);
    assert!(b.units[0].infantry().unwrap().packs, "its rifles still have work to do");
    for g in b.units[0].infantry_mut().unwrap().guns.iter_mut().filter(|g| g.pack) {
        g.shots = Some(0);
    }
    infantry::end_packs(&mut b, 0);
    assert!(!b.units[0].infantry().unwrap().packs);
    assert_eq!(compute_walk_mp(&b.units[0]), 2);
}

#[test]
fn every_suit_has_its_own_narc() {
    let mut b = battle(vec![load(PURIFIER, "Red")], vec![]);
    let d = b.units[0].infantry().unwrap();
    let tools: Vec<_> = d.tools.iter().map(|t| (t.item, t.carriers.clone(), t.shots)).collect();
    assert_eq!(tools.iter().map(|t| (t.1.clone(), t.2)).collect::<Vec<_>>(), (1..=4).map(|t| (vec![t], Some(2))).collect::<Vec<_>>());
    assert!(!infantry::may_jump(d), "it must fire or drop its pods first (TW p.229)");
    for (item, ..) in &tools[1..] {
        infantry::spend_tool(&mut b.units[0], *item);
        infantry::spend_tool(&mut b.units[0], *item);
    }
    assert!(!infantry::may_jump(b.units[0].infantry().unwrap()));
    let (_, out, _) = infantry_fire::conditions(&b, 0).unwrap();
    assert!(!out.contains(&tools[0].0) && out.contains(&tools[1].0), "an empty launcher is silent");
    infantry::hurt_suit(&mut b, 0, 1, 1000, DamageType::Ballistic); // the last pods go with the suit that carried them
    assert!(infantry::may_jump(b.units[0].infantry().unwrap()));
}

#[test]
fn one_taser_a_turn_and_each_suit_once() {
    let mut b = battle(vec![load(NEPHILIM, "Red")], vec![]);
    let taser = b.units[0].infantry().unwrap().guns.iter().find(|g| g.special == Special::Taser).unwrap().item;
    for left in (0..4).rev() {
        infantry_fire::fire(&mut b, 0, taser);
        let g = b.units[0].infantry().unwrap().gun(taser).unwrap();
        assert_eq!((g.salvo, g.shots), (4 - left, Some(left)), "trooper by trooper (TO:AUE p.158)");
    }
    assert!(infantry_fire::conditions(&b, 0).unwrap().1.contains(&taser));
}

#[test]
fn what_a_taser_does_to_battle_armor() {
    let alive = |b: &Battle, u| infantry::alive(&b.units[u]);
    // 8: nothing; 9: a suit is out for good (a die picks it)
    let mut b = battle(vec![load(NEPHILIM, "Red"), load(PURIFIER, "Blue")], vec![('r', 0, 8), ('r', 0, 9), ('p', 4, 2)]);
    advanced_weapons::taser_hit(&mut b, 0, 1, 1);
    assert_eq!(alive(&b, 1), 4);
    advanced_weapons::taser_hit(&mut b, 0, 1, 1);
    assert_eq!(alive(&b, 1), 3);
}

#[test]
fn a_tasers_feedback() {
    let mut b = battle(vec![load(NEPHILIM, "Red")], vec![('r', 0, 7), ('r', 0, 6)]);
    advanced_weapons::taser_feedback(&mut b, 0, 2); // 7: the squad is shaken for three turns
    assert_eq!(infantry_fire::condition_parts(&b, 0).iter().map(|p| p.1).sum::<i64>(), 1);
    advanced_weapons::taser_feedback(&mut b, 0, 2); // 6: trooper 2 burns out
    assert!(!infantry::suit_alive(&b.units[0], 2) && infantry::alive(&b.units[0]) == 3);
}
