//! FORCED WITHDRAWAL (Core p.230) with the Core list of crippling damage (Core p.228). An optional rule, switched off by default
//! (FORCED_WITHDRAWAL; the owner, 2026-12-11: "Core list, switch off"). With the switch off nothing here runs and nothing changes.
//!
//! Crippled (Core p.228), a 'Mech:
//! - two engine critical hits;
//! - two destroyed limbs, at least one of them a leg;
//! - one destroyed side torso. A 'Mech with a standard or compact fusion engine makes a Piloting Skill Roll (with its damage
//!   modifiers) when this first applies: on a success it ignores this item for the rest of the battle (the torso still counts
//!   as one lost limb, and a second lost torso cannot be ignored). A failure does not make it fall.
//!
//! A crippled unit withdraws (Core p.230). Each turn it:
//! - may not stand still;
//! - spends at least half the MP of the movement mode it uses (rounding up) and ends at least one hex closer to its home edge,
//!   if it can (backing up is allowed; MASC and superchargers need not be used). When no move does all that, it takes a move that
//!   ends closer if there is one, and otherwise any move that is not standing still;
//! - still attacks as usual;
//! - leaves the battlefield when it starts its move on its home edge and can move (it is then out of the battle and counts as
//!   destroyed, as Core's scoring does for a withdrawing unit);
//! - surrenders in the End Phase (counts as destroyed) after two turns in a row in which it could not end closer.
//!
//! Simplifications: "spends half its MP moving closer" is checked as the MP spent and the end hex, not step by step. A unit
//! with no home edge (placed by the scenario) withdraws toward the board edge farthest from the enemy when it becomes crippled.
//! A unit placed anywhere on the map ("Centre" zone) withdraws toward the nearest board edge. The half Victory Points a side
//! wins back for a unit that gets off its home edge are not counted (the engine keeps no Victory Points).
use crate::battle::{Battle, UnitId};
use crate::los::hex_distance;
use crate::move_options::Yielded;

pub fn on(b: &Battle) -> bool {
    // an older setup or saved game has no such setting: off
    b.cfg.has("FORCED_WITHDRAWAL") && b.cfg.get("FORCED_WITHDRAWAL").as_bool().unwrap_or(false)
}

fn standard_or_compact_fusion(b: &Battle, u: UnitId) -> bool {
    let desc = b.units[u].engine_desc.as_deref().unwrap_or("").to_uppercase();
    !["XL", "LIGHT", "ICE", "I.C.E", "FUEL", "FISSION", "PRIMITIVE"].iter().any(|w| desc.contains(w))
}

/// The Core p.228 test. Rolls the torso PSR the first time a side torso is lost (standard or compact fusion engine).
fn crippled_core(b: &mut Battle, u: UnitId) -> bool {
    if b.units[u].proto().is_some() {
        return crate::proto::withdraws(b, u);
    }
    if b.units[u].kind_data.is_some() {
        return crate::mech_state::is_crippled(&b.units[u]); // TW p.258
    }
    if b.units[u].engine_hits >= 2 {
        return true;
    }
    let m = &b.units[u];
    let limbs: Vec<&String> = m.limb_locations.iter().filter(|l| m.locations.get(l.as_str()).is_some_and(|v| v.destroyed)).collect();
    let legs = limbs.iter().filter(|l| l.contains("Leg")).count();
    let torsos = ["Left Torso", "Right Torso"].iter().filter(|t| m.locations.get(**t).is_some_and(|v| v.destroyed)).count();
    // a torso the PSR let it keep fighting with counts as one lost limb (not a leg)
    let lost_limbs = limbs.len() + if b.units[u].withdraw_torso_saved && torsos >= 1 { 1 } else { 0 };
    if lost_limbs >= 2 && legs >= 1 {
        return true;
    }
    if torsos >= 2 {
        return true;
    }
    if torsos == 1 {
        if b.units[u].withdraw_torso_saved {
            return false;
        }
        if b.units[u].withdraw_torso_rolled || !standard_or_compact_fusion(b, u) {
            return true;
        }
        b.units[u].withdraw_torso_rolled = true;
        let m = &b.units[u];
        let needed = m.piloting + crate::piloting_rolls::preexisting_modifier(m) + crate::piloting_rolls::special_case_modifier(m);
        let roll = b.roll_2d6();
        let nm = b.units[u].side_name.clone().unwrap_or_default();
        let ok = roll >= needed;
        b.log(format!("  [Forced withdrawal] {}: lost a side torso - Piloting Skill Roll to keep fighting (Core p.228) needs {}, rolled {}: {}.",
            nm, needed, roll, if ok { "it fights on (the torso counts as one lost limb)" } else { "failed (no fall)" }));
        if ok {
            b.units[u].withdraw_torso_saved = true;
            return false;
        }
        return true;
    }
    false
}

fn xy(label: &str) -> Option<(i64, i64)> {
    crate::hex_geometry::parse_hex_label(label).ok()
}

/// Hexes from `label` to the unit's home edge (its nearest edge hex).
pub fn edge_distance(b: &Battle, u: UnitId, label: &str) -> Option<i64> {
    let here = xy(label)?;
    b.units[u].home_edge_row.as_ref()?.iter().filter_map(|h| xy(h)).map(|e| hex_distance(here, e)).min()
}

/// The board edge farthest from the enemy (a unit the scenario placed has no home edge of its own).
fn edge_away_from_enemy(b: &Battle, u: UnitId) -> Vec<String> {
    let team = b.units[u].team.clone();
    let enemy: Vec<(i64, i64)> = (0..b.units.len())
        .filter(|&e| !b.units[e].destroyed && b.units[e].team != team)
        .filter_map(|e| b.units[e].hex.as_deref().and_then(xy))
        .collect();
    let mut best: Option<(i64, Vec<String>)> = None;
    for edge in crate::deployment::EDGE_NAMES {
        let row = crate::orchestrator::edge_hexes(b, edge);
        let pts: Vec<(i64, i64)> = row.iter().filter_map(|l| xy(l)).collect();
        // the edge whose nearest enemy is farthest away (ties: the first edge, N E S W)
        let score = enemy.iter().map(|e| pts.iter().map(|p| hex_distance(*p, *e)).min().unwrap_or(0)).min().unwrap_or(0);
        if best.as_ref().is_none_or(|(s, _)| score > *s) {
            best = Some((score, row));
        }
    }
    best.map(|(_, r)| r).unwrap_or_default()
}

/// After every phase: units that are newly crippled start to withdraw.
pub fn check_all(b: &mut Battle) {
    if !on(b) {
        return;
    }
    for u in 0..b.units.len() {
        if b.units[u].destroyed || b.units[u].withdrawing || b.units[u].hex.is_none() {
            continue;
        }
        if crippled_core(b, u) {
            b.units[u].withdrawing = true;
            if b.units[u].home_edge_row.as_ref().is_none_or(|r| r.is_empty()) {
                b.units[u].home_edge_row = Some(edge_away_from_enemy(b, u));
            }
            let nm = b.units[u].side_name.clone().unwrap_or_default();
            b.log(format!("  [Forced withdrawal] {} is crippled (Core p.228) and withdraws toward its home edge (Core p.230).", nm));
        }
    }
}

/// At the start of a withdrawing unit's move: on its home edge and able to move, it leaves the battlefield. True when it left.
pub fn leaves_battlefield(b: &mut Battle, u: UnitId) -> bool {
    if !on(b) || !b.units[u].withdrawing || b.units[u].prone {
        return false;
    }
    let Some(h) = b.units[u].hex.clone() else { return false };
    if edge_distance(b, u, &h) != Some(0) || crate::mech_state::compute_walk_mp(&b.units[u]) < 1 {
        return false;
    }
    let nm = b.units[u].side_name.clone().unwrap_or_default();
    b.units[u].destroyed = true;
    b.units[u].cause_of_death = Some("Withdrew (Forced Withdrawal)".into());
    b.units[u].hex = None;
    b.log(format!("  [Forced withdrawal] {} leaves the battlefield from {} over its home edge (Core p.230).", nm, h));
    true
}

/// The moves a withdrawing unit may make (Core p.230): `states` from movement_options, cut down.
pub fn allowed(b: &Battle, u: UnitId, states: Vec<Yielded>, walk: i64, run: i64, jump: i64) -> Vec<Yielded> {
    if !on(b) || !b.units[u].withdrawing {
        return states;
    }
    let Some(here) = b.units[u].hex.clone() else { return states };
    let Some(d0) = edge_distance(b, u, &here) else { return states };
    let dist = |st: &Yielded| -> i64 {
        let (x, y) = (st.0 .0, st.0 .1);
        crate::hex_geometry::hex_label(x, y).ok().and_then(|l| edge_distance(b, u, &l)).unwrap_or(i64::MAX)
    };
    let moving: Vec<Yielded> = states.iter().filter(|st| st.0 .4 != "Stand Still").cloned().collect();
    let half = |mode: &str| -> i64 {
        let mp = match mode { "Run" => run, "Jump" => jump, _ => walk };
        (mp + 1) / 2
    };
    let full: Vec<Yielded> = moving.iter().filter(|st| dist(st) < d0 && st.0 .5 >= half(st.0 .4)).cloned().collect();
    if !full.is_empty() {
        return full;
    }
    let closer: Vec<Yielded> = moving.iter().filter(|st| dist(st) < d0).cloned().collect();
    if !closer.is_empty() {
        return closer;
    }
    if !moving.is_empty() {
        return moving;
    }
    states
}

/// After a withdrawing unit's move: did it end closer to its home edge? Two turns in a row without counts toward surrender.
pub fn after_move(b: &mut Battle, u: UnitId, from: Option<&str>) {
    if !on(b) || !b.units[u].withdrawing || b.units[u].destroyed {
        return;
    }
    let (Some(f), Some(t)) = (from, b.units[u].hex.clone()) else { return };
    let closer = match (edge_distance(b, u, f), edge_distance(b, u, &t)) {
        (Some(a), Some(c)) => c < a,
        _ => true,
    };
    let nm = b.units[u].side_name.clone().unwrap_or_default();
    if closer {
        b.units[u].withdraw_fails = 0;
    } else {
        b.units[u].withdraw_fails += 1;
        b.log(format!("  [Forced withdrawal] {} could not get closer to its home edge ({} turn{} in a row).", nm, b.units[u].withdraw_fails, if b.units[u].withdraw_fails == 1 { "" } else { "s" }));
    }
}

/// End Phase: a withdrawing unit that could not get closer two turns in a row surrenders (counts as destroyed).
pub fn end_phase(b: &mut Battle, u: UnitId) {
    if !on(b) || !b.units[u].withdrawing || b.units[u].destroyed || b.units[u].withdraw_fails < 2 {
        return;
    }
    let nm = b.units[u].side_name.clone().unwrap_or_default();
    b.units[u].destroyed = true;
    b.units[u].cause_of_death = Some("Surrendered (Forced Withdrawal)".into());
    b.log(format!("  [End] {} could not withdraw two turns in a row and surrenders (Core p.230).", nm));
}
