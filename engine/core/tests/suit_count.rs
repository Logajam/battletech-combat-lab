//! How many suits a battle armor squad has (FORCES "suits", `infantry::with_suits`): any number from one to six, whatever the file says; and the setting
//! gives the same unit as the game data's own file of that size.
use btsim_core::equipment::EquipmentDb;
use btsim_core::infantry::with_suits;
use btsim_core::unit_kind::parse_unit;

/// A squad of our own with one gun a suit, a support weapon and an oddity of the first trooper's; `n` troopers, each with its line.
fn squad(n: i64) -> String {
    let each: String = (1..=n).map(|t| format!("<Trooper {t} Equipment>\n{}ISBAFlamer:RA\n</Trooper {t} Equipment>\n", if t == 1 { "ISBAECM:Body\n" } else { "" })).collect();
    format!("<UnitType>\nBattleArmor\n</UnitType>\n<Name>\nTest\n</Name>\n<Model>\nSuit\n</Model>\n<year>\n3060\n</year>\n<type>\nIS Level 2\n</type>\n<motion_type>\nJump\n</motion_type>\n\
             <cruiseMP>\n1\n</cruiseMP>\n<jumpingMP>\n3\n</jumpingMP>\n<Trooper Count>\n{n}\n</Trooper Count>\n<weightclass>\n2\n</weightclass>\n<chassis>\nbiped\n</chassis>\n\
             <armor_type>\n28\n</armor_type>\n<armor>\n10\n</armor>\n{each}")
}

fn state(text: &str) -> serde_json::Value {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.assign_addresses();
    m.to_json(&|u| u.to_string())
}

#[test]
fn a_squad_of_any_size_is_the_file_of_that_size() {
    for file in [1, 4, 5, 6] {
        for n in 1..=6 {
            let text = squad(file);
            let set = with_suits(&text, n).unwrap();
            // a file of one suit has only the first trooper's line to copy, oddity and all
            if file > 1 || n == 1 {
                assert_eq!(state(&set), state(&squad(n)), "a file of {file} set to {n}");
            }
            let m = parse_unit(EquipmentDb::shared(), &set, &mut String::new()).unwrap();
            assert_eq!(m.infantry().unwrap().strength, n);
        }
    }
}

#[test]
fn only_one_to_six_and_only_battle_armor() {
    for n in [0, 7, -1] {
        assert!(with_suits(&squad(4), n).unwrap_err().contains("one to six"));
    }
    let tank = "<UnitType>\nTank\n</UnitType>\n";
    assert_eq!(with_suits(tank, 9).unwrap(), tank);
}
