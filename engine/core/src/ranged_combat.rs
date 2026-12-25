// Translated from INTEGRATION__ranged_combat.py (session 22). Part 1 (the engine's): the ground path to a picked end
// state (`path_to`) and the terrain PSRs / hazard damage the search noted for it (`path_notes`), which gate the
// movement subphase. The scoring (MoveEvaluator, option lists) follows with the bots.
use crate::fasthash::HashSet;

use serde_json::Value;

use crate::battle::{Battle, UnitId};
use crate::combat::classify_movement_mode;
use crate::hex_geometry::{self, State};
use crate::mech_state::*;
use crate::pathfinder::{build_movement_table, Hex};
use crate::terrain_rules;

/// The picked end state: {"hex", "facing", "mode", "fc", "mp_spent"}.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    pub hex: String,
    pub facing: String,
    pub mode: String,
    pub fc: i64,
    pub mp_spent: i64,
    pub charge: bool,
    pub dfa: bool,
    /// A route drawn by a person (waypoints): the unit walks exactly these steps, rolling each PSR and hazard where the route puts it
    /// (`drawn_route.rs`, `orchestrator::walk_path`). None: the engine picks its own best route to the end state (every bot).
    pub route: Option<Vec<crate::step_walk::Step>>,
    /// A drawn route of a unit that has not entered the board yet: the edge hex and facing it enters at (the route's steps go on
    /// from there; the entering step's cost is that hex's). None for every other pick.
    pub entry: Option<State>,
    /// A drawn route of a unit that stood up this move: (the facing it stood in, the MP it had left after standing). The route's steps go on
    /// from there, and its MP count from the stand (the owner, 2026-12-13: stand-up moves take waypoints). None for every other pick.
    pub stand: Option<(i64, i64)>,
    /// The enemy a bot's charge or death from above goes for, when it is not the target it was handed (Hydra weighs them all).
    pub on: Option<crate::battle::UnitId>,
}

/// pathfinder._blocked_set(mover.blocked_hex): None, one (x, y), or a set of them.
pub fn blocked_set(v: &Option<Value>) -> HashSet<Hex> {
    let mut out = HashSet::default();
    match v {
        Some(Value::Array(a)) if !a.is_empty() => {
            if a[0].is_i64() {
                out.insert((a[0].as_i64().unwrap(), a[1].as_i64().unwrap()));
            } else {
                for p in a {
                    out.insert((p[0].as_i64().unwrap(), p[1].as_i64().unwrap()));
                }
            }
        }
        _ => {}
    }
    out
}

/// Minimum Movement (p.49): a 'Mech with at least 1 MP may run into the hex directly in front of it even without the
/// MP it would normally cost. Returns the (x, y, facing, fc, mode, mp_spent) state or None.
pub fn minimum_move(b: &Battle, u: UnitId, sx: i64, sy: i64, facing: i64, run_budget: i64, seen: &dyn Fn(&crate::move_options::StateKey) -> bool, level_limit: terrain_rules::GroundLimit) -> Option<crate::move_options::StateKey> {
    // it counts as running, which a stunned crew may not do (TW pp.49, 195); infantry's is part of the search (pathfinder.rs)
    if run_budget < 1 || b.units[u].infantry().is_some() || b.units[u].vehicle().is_some_and(|v| v.stunned(b.units[u].turn_number)) {
        return None;
    }
    let (dx, dy) = hex_geometry::FACING_DELTAS[facing as usize];
    let (gx, gy) = hex_geometry::ground((sx, sy));
    let (fx, fy) = b.board.step_for(&level_limit, (sx, sy), (gx + dx, gy + dy));
    let blocked = blocked_set(&b.units[u].blocked_hex);
    if blocked.contains(&(fx, fy)) {
        return None;
    }
    let label = hex_geometry::hex_label(fx, fy).ok()?;
    let info = b.board.hexes.get(&label)?;
    let here = &b.board.hexes[b.units[u].hex.as_deref().unwrap()];
    let cost = terrain_rules::step_cost(Some(here), info, level_limit, false)?;
    if cost <= run_budget {
        return None;
    }
    let key = (fx, fy, facing, 1, "Run", run_budget);
    if seen(&key) {
        return None;
    }
    Some(key)
}

/// The ground path to a picked end state: [(step, (x, y, facing), mp after)] - step "enter" (onto the board, first),
/// "forward", "backward" or "turn" - or None when no such path is found.
/// What the routes of ONE unit's picks are worked out from, for a caller that asks for many of them while nothing changes (`path_to_cached`).
#[derive(Default)]
pub struct TableCache {
    /// from (x, y, facing) on so many MP and MP backward, on paved hexes only or not
    tables: crate::fasthash::HashMap<(i64, i64, i64, i64, Option<i64>, bool), crate::pathfinder::MovementTable>,
    /// the unit itself, read at the first asking: its MP alone take longer to work out than a route does to read off a table
    walker: Option<Walker>,
}

#[derive(Clone, Debug, PartialEq)]
struct Walker {
    blocked: HashSet<Hex>,
    level_limit: terrain_rules::GroundLimit,
    walk: i64,
    run: i64,
}

impl Walker {
    fn of(b: &Battle, u: UnitId, entering: bool) -> Walker {
        let m = &b.units[u];
        let level_limit = crate::slips::ground_limit(b, u);
        Walker { blocked: blocked_set(&m.blocked_hex), level_limit: if entering { level_limit.on_board() } else { level_limit }, walk: compute_walk_mp(m), run: compute_running_mp(m) }
    }
}

pub fn path_to(b: &Battle, u: UnitId, pick: &Pick, standup_mp: Option<i64>, entry_edge: Option<&[String]>) -> Option<Vec<(&'static str, State, i64)>> {
    path_to_cached(b, u, pick, standup_mp, entry_edge, &mut TableCache::default())
}

/// The walking points a unit going on after a stand may spend backward (`Battle::stand_walk`): none when it runs.
fn stand_back(b: &Battle, u: UnitId) -> Option<i64> {
    Some(b.stand_walk_of(u)).filter(|w| *w > 0)
}

/// path_to, plus the facing the route starts from: for a unit standing up, the facing it chose as it stood (Core:
/// any facing, free), which the route's steps do not show (the MegaMek bridge sends it as turns after GET_UP).
pub fn path_to_with_start(b: &Battle, u: UnitId, pick: &Pick, standup_mp: Option<i64>) -> Option<(i64, Vec<(&'static str, State, i64)>)> {
    let m = &b.units[u];
    let (sx, sy, start_facing) = hex_geometry::state_from_label(m.hex.as_deref()?, &m.facing).ok()?;
    let path = path_to(b, u, pick, standup_mp, None)?;
    if standup_mp.is_none() {
        return Some((start_facing, path));
    }
    // which stand-up facing the route was found from: the one whose table holds the pick at that cost
    let blocked = blocked_set(&m.blocked_hex);
    let (x, y) = hex_geometry::parse_hex_label(&pick.hex).unwrap();
    let state: State = (x, y, hex_geometry::compass_to_facing(&pick.facing).unwrap());
    let level_limit = crate::slips::ground_limit(b, u);
    for f0 in crate::move_options::restart_facings(m, start_facing) {
        let table = build_movement_table(sx, sy, f0, standup_mp.unwrap(), Some(&b.board), stand_back(b, u), level_limit, true, &blocked).unwrap();
        if table.end(&state, pick.mp_spent).is_some_and(|e| e.fc as i64 == pick.fc) {
            return Some((f0, path));
        }
    }
    Some((start_facing, path))
}

/// A charge's run as the walk it is: up to the hex it stops in. The pick itself counts the last step, into the target's hex (Core p.78), which
/// is made in the Physical Attack Phase, so its hexes and MP match no route to where the 'Mech stops. One pick for each cost that last step can
/// have (the target may be on a building's roof or inside it); no hexes left means they are not known (a run with a step back in it, `MoverIndex::new`).
/// Any other pick is its own walk.
fn walked_part(b: &Battle, u: UnitId, pick: &Pick) -> Vec<Pick> {
    if !pick.charge {
        return vec![pick.clone()];
    }
    let stop = hex_geometry::parse_hex_label(&pick.hex).unwrap();
    let (gx, gy) = hex_geometry::ground(stop);
    let (dx, dy) = hex_geometry::FACING_DELTAS[hex_geometry::compass_to_facing(&pick.facing).unwrap() as usize];
    let (from, limit) = (b.board.info_xy(stop.0, stop.1), crate::mech_state::ground_limit(&b.units[u]));
    let ahead = (gx + dx, gy + dy);
    let mut costs: Vec<i64> = [ahead, hex_geometry::inside(ahead)].iter().filter_map(|t| terrain_rules::step_cost(from, b.board.info_xy(t.0, t.1)?, limit, false)).collect();
    costs.dedup();
    costs.into_iter().filter(|c| *c <= pick.mp_spent).map(|c| Pick { fc: pick.fc - 1, mp_spent: pick.mp_spent - c, charge: false, ..pick.clone() }).collect()
}

/// path_to with the searched tables kept in `cache` (PathBook): asking for many picks from one spot searches once.
pub fn path_to_cached(b: &Battle, u: UnitId, pick: &Pick, standup_mp: Option<i64>, entry_edge: Option<&[String]>, cache: &mut TableCache) -> Option<Vec<(&'static str, State, i64)>> {
    walked_part(b, u, pick).iter().find_map(|p| walk_to(b, u, p, standup_mp, entry_edge, cache, pick.charge && p.fc == 0))
}

/// `path` from the edge hex and facing `at`, with the step onto it that took `cost` MP.
fn onto_the_board(at: State, cost: i64, path: Vec<(&'static str, State, i64)>) -> Vec<(&'static str, State, i64)> {
    std::iter::once(("enter", at, cost)).chain(path.into_iter().map(|(s, st, mm)| (s, st, mm + cost))).collect()
}

/// The route of a pick that is a walk. `any_fc`: its hexes are not known, any route of its cost will do.
fn walk_to(b: &Battle, u: UnitId, pick: &Pick, standup_mp: Option<i64>, entry_edge: Option<&[String]>, cache: &mut TableCache, any_fc: bool) -> Option<Vec<(&'static str, State, i64)>> {
    let m = &b.units[u];
    let (x, y) = hex_geometry::parse_hex_label(&pick.hex).unwrap();
    let state: State = (x, y, hex_geometry::compass_to_facing(&pick.facing).unwrap());
    let (fc, mp) = (pick.fc, pick.mp_spent);
    let TableCache { tables, walker } = cache;
    let walker = walker.get_or_insert_with(|| Walker::of(b, u, entry_edge.is_some()));
    if crate::fasthash::check_caches() {
        assert!(*walker == Walker::of(b, u, entry_edge.is_some()), "unit {} changed while its routes were being asked for", u);
    }
    let (blocked, level_limit, walk, run) = (&walker.blocked, walker.level_limit, walker.walk, walker.run);
    let mut table_for = |x0: i64, y0: i64, f0: i64, budget: i64, backward_mp: Option<i64>| -> *const crate::pathfinder::MovementTable {
        let e = tables.entry((x0, y0, f0, budget, backward_mp, false)).or_insert_with(|| build_movement_table(x0, y0, f0, budget, Some(&b.board), backward_mp, level_limit, true, blocked).unwrap());
        e as *const _
    };
    if let Some(edge) = entry_edge {
        // the way on that leads there, when the options were worked out for this very walk
        if let Some((ex, ey, f0, cost)) = crate::move_options::way_on_to(b, u, edge, &(x, y, state.2, fc, crate::move_options::mode_str(&pick.mode), mp)) {
            let table = unsafe { &*table_for(ex, ey, f0, run - cost, None) };
            if table.end(&state, mp - cost).is_some_and(|e| e.fc as i64 == fc - 1) {
                return Some(onto_the_board((ex, ey, f0), cost, table.path(state, mp - cost)));
            }
        }
        // the way on whose sideslips may cost the least (slips.rs) and ask for the fewest rolls, which is the one the pick was priced by and `path_notes`
        // counted; the first for a unit that does not sideslip
        let mut best: Option<((f64, i32), Vec<(&'static str, State, i64)>)> = None;
        for label in edge {
            let Some((label, cost)) = crate::buildings::way_on(b, u, label, run).filter(|w| w.1 <= mp) else { continue };
            let (ex, ey) = hex_geometry::parse_hex_label(&label).unwrap();
            if blocked.contains(&(ex, ey)) {
                // An enemy stands on this edge hex: nothing enters there (the options and path_notes skip it too).
                // The Python has no such check and raises ValueError here ("Start hex ... is not on the loaded
                // board") - found by a random batch, RUST_PORT "Found on the way" 9.
                continue;
            }
            for f0 in crate::move_options::entry_facings(m) {
                let table = unsafe { &*table_for(ex, ey, f0, run - cost, None) };
                if let Some(e) = table.end(&state, mp - cost).filter(|e| e.fc as i64 == fc - 1) {
                    let risked = if pick.mode == "Run" && level_limit.sideslips() { (e.slip, e.always + e.run_only) } else { (0.0, 0) };
                    if best.as_ref().is_some_and(|(least, _)| risked >= *least) {
                        continue;
                    }
                    let way = onto_the_board((ex, ey, f0), cost, table.path(state, mp - cost));
                    if risked == (0.0, 0) {
                        return Some(way);
                    }
                    best = Some((risked, way));
                }
            }
        }
        return best.map(|(_, way)| way);
    }
    let (sx, sy, start_facing) = hex_geometry::state_from_label(m.hex.as_deref().unwrap(), &m.facing).unwrap();
    let (starts, budget, backward_mp): (Vec<i64>, i64, Option<i64>) = match standup_mp {
        None => (vec![start_facing], run, if walk > 0 { Some(walk) } else { None }),
        Some(s) => (crate::move_options::restart_facings(m, start_facing), s, stand_back(b, u)),
    };
    if standup_mp.is_none() {
        if crate::buildings::is_careful(b, u, pick, true) {
            return Some(vec![("forward", state, mp)]);
        }
        let (dx, dy) = hex_geometry::FACING_DELTAS[start_facing as usize];
        let (gx, gy) = hex_geometry::ground((sx, sy));
        let (fx, fy) = b.board.step_for(&level_limit, (sx, sy), (gx + dx, gy + dy));
        if fc == 1 && pick.mode == "Run" && state == (fx, fy, start_facing) && mp == budget && minimum_move(b, u, sx, sy, start_facing, budget, &|_| false, level_limit).is_some() {
            return Some(vec![("forward", state, mp)]);
        }
    }
    if crate::vehicle_move::uses_road_bonus(m, &pick.mode, mp) {
        let paved = crate::vehicle_move::paved_limit(m, b.board.hexes.get(m.hex.as_deref().unwrap()), level_limit)?;
        let back = backward_mp.map(|w| w + 1);
        let table = tables.entry((sx, sy, start_facing, budget + 1, back, true)).or_insert_with(|| build_movement_table(sx, sy, start_facing, budget + 1, Some(&b.board), back, paved, true, blocked).unwrap());
        return table.end(&state, mp).is_some_and(|e| e.fc as i64 == fc).then(|| table.path(state, mp));
    }
    for f0 in starts {
        let table = unsafe { &*table_for(sx, sy, f0, budget, backward_mp) };
        if table.end(&state, mp).is_some_and(|e| any_fc || e.fc as i64 == fc) {
            return Some(table.path(state, mp));
        }
    }
    None
}

/// What the movement search noted for the pick's state: (terrain PSRs - the fewest over the searches that reach it, in
/// the pick's mode - and the hazard damage, the least). The orchestrator's movement subphase rolls them (`mover.
/// path_psrs[key]` / `mover.path_hazard[key]`, the Python's search tables).
pub fn path_notes(b: &Battle, u: UnitId, pick: &Pick, standup_mp: Option<i64>, entry_edge: Option<&[String]>) -> (Option<i64>, Option<f64>) {
    let m = &b.units[u];
    let blocked = blocked_set(&m.blocked_hex);
    let (x, y) = hex_geometry::parse_hex_label(&pick.hex).unwrap();
    let facing = hex_geometry::compass_to_facing(&pick.facing).unwrap();
    let level_limit = crate::slips::ground_limit(b, u);
    let level_limit = if entry_edge.is_some() { level_limit.on_board() } else { level_limit };
    let (mut psrs, mut hazard): (Option<i64>, Option<f64>) = (None, None);
    let note = |psrs: &mut Option<i64>, hazard: &mut Option<f64>, a: i64, r: i64, hz: f64| {
        let n = a + if pick.mode == "Run" { r } else { 0 };
        if psrs.is_none_or(|o| n < o) {
            *psrs = Some(n);
        }
        if hz != 0.0 {
            if hazard.is_none_or(|o| hz < o) {
                *hazard = Some(hz);
            }
        } else if hazard.is_some() {
            *hazard = Some(0.0);
        }
    };
    if let Some(edge) = entry_edge {
        if pick.mode == "Jump" {
            return (None, None);
        }
        let key = (x, y, facing, pick.fc, crate::move_options::mode_str(&pick.mode), pick.mp_spent);
        if let Some(noted) = crate::move_options::walk_on_notes(b, u, edge, &key) {
            return noted;
        }
        let (walk, run) = (compute_walk_mp(m), compute_running_mp(m));
        let mut search = b.search(level_limit, &blocked);
        for label in edge {
            let Some((label, cost)) = crate::buildings::way_on(b, u, label, run) else { continue };
            let info = &b.board.hexes[&label];
            let (ex, ey) = hex_geometry::parse_hex_label(&label).unwrap();
            let spent = pick.mp_spent - cost;
            if blocked.contains(&(ex, ey)) || classify_movement_mode(pick.mp_spent, walk) != pick.mode {
                continue;
            }
            let (ea, er) = if crate::convert::driven(m) { (0, 0) } else { terrain_rules::step_psrs(None, info, false) };
            let eh = terrain_rules::step_hazard(info, 2);
            for f0 in crate::move_options::entry_facings(m) {
                let table = search.table(ex, ey, f0, run - cost, None, false).unwrap();
                if let Some(e) = table.end(&(x, y, facing), spent).filter(|e| table.psrs && e.fc as i64 + 1 == pick.fc) {
                    note(&mut psrs, &mut hazard, e.always as i64 + ea, e.run_only as i64 + er, e.hazard + eh);
                }
            }
        }
        return (psrs, hazard);
    }
    if standup_mp.is_none() && crate::buildings::is_careful(b, u, pick, true) {
        return (Some(0), None);
    }
    let (sx, sy, start_facing) = hex_geometry::state_from_label(m.hex.as_deref().unwrap(), &m.facing).unwrap();
    let (starts, run_budget, backward_mp, walk): (Vec<i64>, i64, Option<i64>, i64) = match standup_mp {
        None => {
            let walk = compute_walk_mp(m);
            (vec![start_facing], compute_running_mp(m), if walk > 0 { Some(walk) } else { None }, walk)
        }
        Some(s) => (crate::move_options::restart_facings(m, start_facing), s, stand_back(b, u), 0),
    };
    if crate::vehicle_move::uses_road_bonus(m, &pick.mode, pick.mp_spent) {
        let start = b.board.hexes.get(m.hex.as_deref().unwrap());
        if let Some(paved) = crate::vehicle_move::paved_limit(m, start, level_limit) {
            let table = b.movement_table(sx, sy, start_facing, run_budget + 1, backward_mp.map(|w| w + 1), paved, &blocked);
            if let Some(e) = table.end(&(x, y, facing), pick.mp_spent).filter(|_| table.psrs) {
                note(&mut psrs, &mut hazard, e.always as i64, e.run_only as i64, e.hazard);
            }
        }
        return (psrs, hazard);
    }
    let walked = walked_part(b, u, pick);
    for f0 in starts {
        let table = b.movement_table(sx, sy, f0, run_budget, backward_mp, level_limit, &blocked);
        if let Some(col) = table.get(&(x, y, facing)) {
            for e in col {
                let (spent, fc) = (e.mp as i64, e.fc as i64);
                let mode = if standup_mp.is_none() { classify_movement_mode(spent, walk) } else { crate::move_options::stand_mode(spent, b.stand_walk_of(u)) };
                // (a charge is run in the mode its whole cost makes it)
                if table.psrs && walked.iter().any(|p| (fc == p.fc || pick.charge && p.fc == 0) && spent == p.mp_spent) && (pick.charge || mode == pick.mode) {
                    note(&mut psrs, &mut hazard, e.always as i64, e.run_only as i64, e.hazard);
                }
            }
        }
    }
    // Minimum Movement's one step notes its own terrain PSRs (when the board has any)
    if standup_mp.is_none() && psrs.is_none() {
        if let Some(key) = minimum_move(b, u, sx, sy, start_facing, run_budget, &|_| false, level_limit) {
            if key == (x, y, facing, pick.fc, crate::move_options::mode_str(&pick.mode), pick.mp_spent) && !crate::convert::driven(m) && terrain_rules::has_psr_terrain(&b.board) {
                let here = &b.board.hexes[m.hex.as_deref().unwrap()];
                let info = &b.board.hexes[&pick.hex];
                let (a, r) = terrain_rules::step_psrs(Some(here), info, false);
                note(&mut psrs, &mut hazard, a, r, terrain_rules::step_hazard(info, 2));
            }
        }
    }
    (psrs, hazard)
}
