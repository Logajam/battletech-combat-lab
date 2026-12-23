//! Disposable weapons (TO:AUE p.116) and implants (IO pp.77-81) of platoons. The expectations are worked out by hand from the pages.
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::equipment::EquipmentDb;
use btsim_core::infantry::{alive, one_of_two, Fire, Special};
use btsim_core::mech_state::{is_crippled, DamageType, Mech};
use btsim_core::unit_kind::parse_unit;
use btsim_core::{battle_value, infantry, infantry_fire};

const LAW: &str = include_str!("vehicles/law_platoon.blk"); // 28 on foot, a LAW each (0.53)
const DOMINI: &str = include_str!("vehicles/domini_flamer.blk"); // 18, two heavy flamers in six; pain shunts, dermal armor, triple-strength myomer; a kit of 2

fn load(text: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some("Red".into());
    m.side_name = Some("Red 1".into());
    m
}

fn battle(m: Mech) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let board = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
    Battle::new(Config::from_json(&config), board, vec![m], Box::new(TapeDice::new(vec![])))
}

#[test]
fn one_shot_each_at_three_times_the_damage() {
    let mut b = battle(load(LAW));
    let g = b.units[0].infantry().unwrap().guns[1].clone();
    assert_eq!((g.special, g.shots), (Special::Once, Some(1)));
    assert!(matches!(g.fire, Fire::Volley { per, reach: 2, .. } if (per - 1.59).abs() < 1e-9));
    assert!(one_of_two(&b.units[0]));
    infantry_fire::fire(&mut b, 0, g.item);
    let (_, out, _) = infantry_fire::conditions(&b, 0).unwrap();
    assert!(out.contains(&g.item) && !one_of_two(&b.units[0]), "spent for the battle");
}

#[test]
fn never_with_its_own_weapons() {
    let m = load(LAW);
    let (own, once) = { let d = m.infantry().unwrap(); (d.guns[0].item, d.guns[1].item) };
    let pick = |rifles: f64, law: f64| {
        let mut w = vec![own, once];
        infantry_fire::one_crew(&m, &mut w, &mut |x| if x == own { rifles } else { law });
        w
    };
    assert_eq!((pick(2.0, 9.0), pick(9.0, 2.0)), (vec![once], vec![own]));
}

#[test]
fn implants() {
    let mut m = load(DOMINI);
    let d = m.infantry().unwrap();
    assert_eq!(d.divisor, 3.0, "a kit of 2, and 1 for dermal armor");
    assert_eq!(d.walk, 1, "no weapon is too heavy for them");
    assert!(d.shunt && d.myomer);
    m.locations.get_mut(infantry::PLATOON).unwrap().structure = btsim_core::pyfmt::Num::I(3);
    assert_eq!(alive(&m), 3);
    assert!(!is_crippled(&m), "losses do not make them withdraw");
    let mut l = load(LAW);
    l.locations.get_mut(infantry::PLATOON).unwrap().structure = btsim_core::pyfmt::Num::I(14);
    assert!(is_crippled(&l), "half of them gone (TW p.258)");
}

#[test]
fn battle_values_are_megameks() {
    let bv = |t: &str| battle_value::battle_value(&battle(load(t)), 0);
    assert_eq!(bv(LAW), 116);
}

#[test]
fn a_kit_divides_the_losses() {
    let mut b = battle(load(DOMINI));
    infantry_fire::cull(&mut b, 0, 9.0, infantry_fire::Count::Points, DamageType::Energy, "infantry fire");
    assert_eq!(alive(&b.units[0]), 15, "9 / 3");
}
