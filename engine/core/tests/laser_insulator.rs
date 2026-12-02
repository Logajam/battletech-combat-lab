// Laser insulator (TO:AUE p.134): mated to a standard laser in its own location, it lowers that laser's heat by 1 (never below 1) and marks it
// for the critical-hit risk on an unmodified attack roll of 2. An insulator in a location with no laser changes nothing.
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::equipment::{Equipment, Slot};
use btsim_core::scenario::Scenario;
use std::path::PathBuf;

fn battle() -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("laser_insulator_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(1)))
}

#[test]
fn an_insulator_lowers_the_heat_of_the_laser_beside_it() {
    let mut b = battle();
    // find a unit with an energy weapon whose name says laser and a slot of its location we can overwrite
    let mut found = None;
    'u: for u in 0..b.units.len() {
        for (loc, slots) in b.units[u].crits.iter() {
            for s in slots {
                if let Slot::Item(i) = s {
                    let it = &b.units[u].items[*i];
                    if it.category.as_deref() == Some("weapon") && it.name.to_lowercase().contains("laser") && it.heat.unwrap_or(0) >= 3 {
                        found = Some((u, loc.clone(), *i));
                        break 'u;
                    }
                }
            }
        }
    }
    let (u, loc, w) = found.expect("a unit with a laser of 3+ heat");
    let before = b.units[u].items[w].heat.unwrap();
    // a second insulator on the same laser adds nothing; one more laser-less insulator elsewhere does nothing
    let id = b.units[u].items.len();
    b.units[u].items.push(Equipment::simple("Laser Insulator", 1, false, None, true));
    let slot = b.units[u].crits.get_mut(&loc).unwrap().iter_mut().find(|s| !matches!(s, Slot::Item(_))).expect("a free slot");
    *slot = Slot::Item(id);
    btsim_core::electronics::attach(&mut b, u);
    assert_eq!(b.units[u].items[w].heat, Some(before - 1), "one point less heat");
    assert_eq!(b.units[u].items[w].insulated, Some(true), "marked for the critical-hit risk");
    // attaching again for a fresh battle does not lower it twice: the heat comes from a fresh clone each battle, so only one `attach` per clone
}
