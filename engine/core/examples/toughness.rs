//! How much damage a unit really takes before it is out, against what the bots' figures say (INTEGRATION__UNIT_TYPES_HANDOFF.md Section 9).
//!     cargo run --profile checks --example toughness -- FOLDER FILE [FILE ...]
//! For each unit, each side and three kinds of fire (5-point groups, 15-point and 20-point hits), 200 fresh copies are shot until destroyed by the
//! engine's own damage code, ten hits a phase. Printed: the median damage dealt (and the 10th and 90th of a hundred), the median until it could
//! not move, and the predictions.
use btsim_core::battle::{Battle, UnitId};
use btsim_core::dice::PcgDice;
use btsim_core::damage_resolution as dr;
use btsim_core::equipment::EquipmentDb;
use btsim_core::pyfmt::Num;

fn fresh(cfg: &btsim_core::config::Config, text: &str, seed: u64) -> Battle {
    let mut m = btsim_core::unit_kind::parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.side_name = Some("T".into());
    m.team = Some("T".into());
    let board = btsim_core::board_parser::Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
    let mut b = Battle::new(cfg.clone(), board, vec![m], Box::new(PcgDice::new(seed)));
    btsim_core::ammo::attach_ammo(&mut b, 0);
    btsim_core::advanced_equipment::attach(&mut b, 0);
    b
}

fn hit(b: &mut Battle, u: UnitId, damage: i64, side: &str) {
    let kind = btsim_core::mech_state::DamageType::Ballistic;
    if b.units[u].vehicle().is_some() {
        btsim_core::vehicle_crits::strike(b, u, damage, kind, side, "", Default::default());
        return;
    }
    let roll = b.roll_2d6();
    let loc = btsim_core::hit_location::resolve_hit_location(b, u, roll, side);
    let rear = side == "rear" && b.units[u].locations[&loc].rear_armor.is_some();
    let was = b.units[u].locations[&loc].structure;
    dr::apply_damage(b, u, &loc, Num::I(damage), if rear { "rear_armor" } else { "armor" }, kind);
    if b.units[u].locations[&loc].structure < was && !b.units[u].locations[&loc].destroyed {
        dr::check_critical(b, u, &loc, false, 0);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    let cfg = btsim_core::config::Config::from_json(&config);
    println!("{:34} {:6} {:>5} | {:>16} {:>7} | {:>6} {:>6} {:>6}", "unit", "side", "hits", "to destroy", "to stop", "life", "1/vuln", "tough");
    for f in &args[1..] {
        let text = std::fs::read_to_string(format!("{}/{}", args[0], f)).unwrap();
        for side in ["front", "left", "rear"] {
            for size in [5, 15, 20] {
                let (mut kill, mut stop) = (Vec::new(), Vec::new());
                for seed in 0..200 {
                    let mut b = fresh(&cfg, &text, seed);
                    let (mut dealt, mut stopped, mut n) = (0, None, 0);
                    while !b.is_destroyed(0) && dealt < 3000 {
                        hit(&mut b, 0, size, side);
                        dealt += size;
                        n += 1;
                        if n % 10 == 0 && b.units[0].vehicle().is_some() {
                            btsim_core::vehicle_crits::end_of_phase(&mut b, 0);
                        }
                        if stopped.is_none() && b.units[0].vehicle().is_some_and(|v| v.engine_hit || v.motive_gone || v.motive_pending.contains(&4)) {
                            stopped = Some(dealt);
                        }
                    }
                    kill.push(dealt);
                    stop.push(stopped.unwrap_or(dealt).min(dealt));
                }
                kill.sort();
                stop.sort();
                let b = fresh(&cfg, &text, 1);
                let spread = btsim_core::structure_weight::hit_spread(&b, 0, side, None);
                println!("{:34} {:6} {:>5} | {:>6} ({:>3}-{:>3}) {:>7} | {:>6.0} {:>6.0} {:>6.0}", &f[..f.len().min(34)], side, size, kill[100], kill[20], kill[180], stop[100],
                    btsim_core::orchestrator::effective_hp(&b, 0), 1.0 / btsim_core::structure_weight::vulnerability(&spread),
                    if b.units[0].vehicle().is_some() { btsim_core::unit_kind::toughness(&b.units[0], side) } else { 0.0 });
            }
        }
    }
}
