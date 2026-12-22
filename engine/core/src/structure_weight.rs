// Translated from INTEGRATION__structure_weight.py (session 22): damage that reaches internal structure counts for more.
use crate::battle::{Battle, UnitId};
use crate::damage_resolution::transfer_map;
use crate::equipment::ItemId;
use crate::hit_location::table_for;
use crate::pyfmt::Num;
use crate::weapon_rules::{damage_groupings, is_cluster};

/// One row of a hit spread: the chance of the roll, and what is left of the location it strikes on the side fired at. The two numbers are
/// read when the spread is made (speed, 2026-12-22: each row held the location's name, looked up twice more for every sum), so a spread is
/// for the unit as it stands: make a new one after damage.
pub struct Row {
    p: f64,
    armor: f64,
    structure: f64,
}
pub type Spread = Vec<Row>;

fn p_2d6(roll: i64) -> f64 {
    (6 - (roll - 7).abs()) as f64 / 36.0
}

/// The location a 2D6 roll strikes as a LOOKAHEAD sees it: no dice, no log lines (a tripod's leg sub-roll reads the raw
/// table; a destroyed torso-cockpit head is handled in `hit_spread` by its re-roll's average).
fn lookahead_location(b: &Battle, u: UnitId, roll: i64, side: &str) -> &'static str {
    if b.units[u].mech_type == "tripod" {
        let table = table_for(side);
        return table.iter().find(|(r, _)| *r == roll).map_or("Center Torso", |(_, l)| *l);
    }
    crate::hit_location::once_pure(b, u, roll, side)
}

/// The `Row`s for a shot on `side` of `mech` from its CURRENT state; `rolls` = another table.
pub fn hit_spread(b: &Battle, u: UnitId, side: &str, rolls: Option<&[(f64, &'static str)]>) -> Spread {
    let mech = &b.units[u];
    let mut base: Vec<(f64, &'static str)> = Vec::with_capacity(11);
    match rolls {
        Some(r) => base.extend_from_slice(r),
        None => {
            for roll in 2..=12 {
                base.push((p_2d6(roll), lookahead_location(b, u, roll, side)));
            }
            // A torso-cockpit 'Mech whose head is gone re-rolls head results (Core p.203): take the re-roll's exact
            // average - drop the Head rows, scale the rest by 1 / (1 - P(head)). Session 25; the Python does the same.
            if mech.mech_type != "tripod" && crate::hit_location::head_gone_torso_cockpit(b, u) {
                let p_head = crate::pyfmt::py_sum(base.iter().filter(|(_, l)| *l == "Head").map(|(p, _)| *p));
                base = base.into_iter().filter(|(_, l)| *l != "Head").map(|(p, l)| (p / (1.0 - p_head), l)).collect();
            }
        }
    }
    let mut spread = Vec::with_capacity(base.len());
    for (p, struck) in base {
        // a destroyed location passes the hit on; off the end of the chain, or a location this mech lacks, is no row
        let mut state = mech.locations.get(struck);
        let mut loc = struck;
        while state.is_some_and(|s| s.destroyed) {
            state = transfer_map(loc).and_then(|next| {
                loc = next;
                mech.locations.get(next)
            });
        }
        let Some(state) = state else { continue };
        let armor = if side == "rear" { state.rear_armor.unwrap_or(state.armor) } else { state.armor };
        spread.push(Row { p, armor: armor.f(), structure: state.structure.f() });
    }
    spread
}

/// sum of P(roll) / durability(location) over a hit_spread.
pub fn vulnerability(spread: &Spread) -> f64 {
    // Python: sum(...) of floats
    crate::pyfmt::py_sum(spread.iter().map(|r| r.p / (r.armor + r.structure).max(1.0)))
}

/// Worth of `damage` landing on a location with this armor / structure.
pub fn worth(damage: f64, armor: f64, structure: f64, k: f64) -> f64 {
    let armor_part = damage.min(armor);
    let structure_part = (damage - armor_part).min(structure);
    let rest = damage - armor_part - structure_part;
    armor_part + k * structure_part + rest
}

/// Expected worth of one hit of `damage` rolled on `spread` (a roll that leaves the mech counts flat).
pub fn spread_worth(spread: &Spread, damage: f64, k: f64) -> f64 {
    // Python: two sum(...) calls of floats
    let covered: f64 = crate::pyfmt::py_sum(spread.iter().map(|r| r.p));
    let sum = crate::pyfmt::py_sum(spread.iter().map(|r| r.p * worth(damage, r.armor, r.structure, k)));
    damage * (1.0 - covered) + sum
}

/// Damage amounts of the separate location rolls one hit of `weapon` makes.
pub fn weapon_groups(b: &Battle, u: UnitId, w: ItemId) -> Result<Vec<Num>, String> {
    let total = crate::expected_damage::expected_damage_per_hit(b, u, w, 0)?;
    if !is_cluster(b, u, w) {
        return Ok(vec![total]);
    }
    Ok(damage_groupings(b, u, w, total))
}

/// {weapon: multiplier} of `attacker_weapons` fired at `target`'s `side` (no cache: speed only, stage 9).
pub fn multipliers(b: &Battle, attacker: UnitId, attacker_weapons: &[ItemId], target: UnitId, side: &str) -> Vec<(ItemId, f64)> {
    let k = b.cfg.f("MOVEMENT_STRUCTURE_WEIGHT");
    let spread = hit_spread(b, target, side, None);
    let mut result = Vec::new();
    // the damage groups already priced: a missile launcher's groups are alike, and so are two of the same weapon
    let mut priced: Vec<(f64, f64)> = Vec::new();
    let mut worth_of = |d: f64| match priced.iter().find(|(damage, _)| damage.to_bits() == d.to_bits()) {
        Some((_, v)) => *v,
        None => {
            let v = spread_worth(&spread, d, k);
            priced.push((d, v));
            v
        }
    };
    for &w in attacker_weapons {
        if b.units[attacker].items[w].damage_per_shot.is_none() {
            continue;
        }
        let groups = weapon_groups(b, attacker, w).unwrap();
        let raw = crate::pyfmt::py_sum_num(groups.iter().copied()).f();
        if raw <= 0.0 {
            result.push((w, 1.0));
            continue;
        }
        let sum = crate::pyfmt::py_sum(groups.iter().map(|d| worth_of(d.f())));
        result.push((w, sum / raw));
    }
    result
}
