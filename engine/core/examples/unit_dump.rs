//! Every `.blk` file under a folder, and every `.mtf` in a folder of QuadVees or LAMs, as the engine reads it, one line each: file, type, tons, Cruise, Flank, Jump, Battle Value, armor and structure
//! by location, equipment by location. `tools/compare_units_megamek.py` sets it beside what MegaMek makes of the same files.
//!     cargo run --release --example unit_dump -- FOLDER > ours.tsv
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::equipment::{EquipmentDb, Slot};

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let root = std::path::PathBuf::from(std::env::args().nth(1).expect("a folder"));
    let mut files = Vec::new();
    let mut open = vec![root.clone()];
    while let Some(d) = open.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { open.push(p) } else if p.extension().is_some_and(|x| x == "blk") || p.extension().is_some_and(|x| x == "mtf") && ["QuadVees", "LAMs", "LAMS"].iter().any(|d| p.parent().is_some_and(|f| f.ends_with(d))) { files.push(p) }
        }
    }
    files.sort();
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let cfg = btsim_core::config::Config::from_json(&config);
    for f in files {
        let name = f.strip_prefix(&root).unwrap().to_string_lossy().to_string();
        let text = String::from_utf8_lossy(&std::fs::read(&f).unwrap()).to_string();
        let line = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<String, String> {
            let mut m = btsim_core::unit_kind::parse_unit(EquipmentDb::shared(), &text, &mut String::new())?;
            m.gunnery = 4;
            m.piloting = 5;
            let board = btsim_core::board_parser::Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
            let mut b = Battle::new(cfg.clone(), board, vec![m], Box::new(TapeDice::new(vec![])));
            btsim_core::ammo::attach_ammo(&mut b, 0);
            btsim_core::advanced_equipment::attach(&mut b, 0);
            let m = &b.units[0];
            let places: Vec<String> = m.locations.iter().map(|(l, v)| format!("{}={}/{}", l, v.armor.f(), v.structure.f())).collect();
            let mut gear = Vec::new();
            for (l, slots) in &m.crits {
                for s in slots {
                    match s {
                        Slot::Item(id) => gear.push(format!("{}@{}{}", m.items[*id].name, l, m.items[*id].shots_left.map_or(String::new(), |n| format!(":{}", n)))),
                        Slot::Name(n) if n != "-Empty-" => gear.push(format!("{}@{}", n, l)),
                        _ => {}
                    }
                }
            }
            let walk = btsim_core::mech_state::compute_walk_mp(m);
            let men = m.infantry().map_or(String::new(), |d| {
                let volley = d.guns.iter().find_map(|g| match g.fire { btsim_core::infantry::Fire::Volley { per, reach, .. } => Some(format!("{:.4}/{}", per, reach)), _ => None });
                format!("\t{}/{}/{}/{}\t{}", d.strength, d.divisor, d.anti_mech, volley.unwrap_or_default(), d.base_value)
            });
            Ok(format!("{}\t{}\t{}\t{}\t{}\t{}\t{}{}", btsim_core::unit_kind::type_word(m).unwrap_or("mech"), walk, btsim_core::mech_state::compute_running_mp(m), m.base_jump_mp,
                btsim_core::battle_value::battle_value(&b, 0), places.join(";"), gear.join(";"), men))
        }));
        match line {
            Ok(Ok(l)) => println!("{}\t{}", name, l),
            Ok(Err(e)) => println!("{}\tREFUSED\t{}", name, e),
            Err(e) => println!("{}\tPANIC\t{}", name, e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()),
        }
    }
}
