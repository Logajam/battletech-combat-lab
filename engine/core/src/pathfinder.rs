// Translated from pathfinder/pathfinder.py (session 22). No caches yet (RUST_PORT trap 9): `_BoardCache`, the
// finished-table cache and `forget_board` are speed only and come back in stage 9.
//! The DP engine: the table of (x, y, facing, mp_spent) -> most forward moves achievable landing in that state.

use crate::fasthash::HashSet;

use crate::fasthash::IndexMap;

use crate::board_parser::Board;
use crate::hex_geometry::{hex_label, State, FACING_DELTAS};
use crate::terrain_rules::{self, GroundLimit};

pub type Hex = (i64, i64);

/// A small map from movement points spent to a value, kept as one short array in insertion order. A table's inner maps hold
/// two to six entries, where an `IndexMap` costs a hash table and two allocations for each: the cached tables were 19 % of a
/// big battle's heap (stress test CR-STRESS-1, 2026-12-21). Same answers and the same iteration order as the `IndexMap` it
/// replaces (`insert` over an existing key keeps its place).
#[derive(Clone, Debug)]
pub struct MpMap<V>(Vec<(i64, V)>);

impl<V> Default for MpMap<V> {
    fn default() -> Self {
        MpMap(Vec::new())
    }
}

impl<V> MpMap<V> {
    pub fn get(&self, mp: &i64) -> Option<&V> {
        self.0.iter().find(|e| e.0 == *mp).map(|e| &e.1)
    }
    pub fn contains_key(&self, mp: &i64) -> bool {
        self.0.iter().any(|e| e.0 == *mp)
    }
    pub fn insert(&mut self, mp: i64, v: V) {
        match self.0.iter_mut().find(|e| e.0 == mp) {
            Some(e) => e.1 = v,
            None => self.0.push((mp, v)),
        }
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn keys(&self) -> impl Iterator<Item = &i64> {
        self.0.iter().map(|e| &e.0)
    }
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.0.iter().map(|e| &e.1)
    }
    pub fn iter(&self) -> impl Iterator<Item = (&i64, &V)> {
        self.0.iter().map(|e| (&e.0, &e.1))
    }
}

impl<'a, V> IntoIterator for &'a MpMap<V> {
    type Item = (&'a i64, &'a V);
    type IntoIter = std::iter::Map<std::slice::Iter<'a, (i64, V)>, fn(&'a (i64, V)) -> (&'a i64, &'a V)>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter().map(|e| (&e.0, &e.1))
    }
}

impl<V> std::ops::Index<&i64> for MpMap<V> {
    type Output = V;
    fn index(&self, mp: &i64) -> &V {
        self.get(mp).expect("no entry for this movement point count")
    }
}

/// state -> {mp_spent: max forward_count}, in the Python dict's insertion order. With `psrs` set it is a PathTable.
#[derive(Clone, Debug, Default)]
pub struct MovementTable {
    pub entries: IndexMap<State, MpMap<i64>>,
    /// PathTable: psrs[state][mp] = (always, run_only)
    pub psrs: Option<IndexMap<State, MpMap<(i64, i64)>>>,
    /// PathTable: expected damage of the hexes entered
    pub hazards: IndexMap<State, MpMap<f64>>,
    /// what the sideslips on the way may cost at Flank speed (slips.rs), where they are counted and are not nothing
    pub slips: IndexMap<State, MpMap<f64>>,
    /// PathTable with keep_parents: {(search key, mp): (previous key, previous mp, step)}
    pub parents: Option<IndexMap<(SearchKey, i64), (SearchKey, i64, &'static str)>>,
    /// PathTable with keep_parents: {(state, mp): the search key that won the table entry}. Only `path()` reads it, and `path()`
    /// needs `parents`, so a table built without parents (every one the battle caches) leaves it empty.
    pub best_keys: IndexMap<(State, i64), SearchKey>,
}

/// (x, y, facing, last direction (0 none, +1 forward, -1 backward), moved backward yet)
pub type SearchKey = (i64, i64, i64, i64, bool);

fn record(table: &mut MovementTable, state: State, mp: i64, forward_count: i64) {
    let col = table.entries.entry(state).or_default();
    match col.get(&mp) {
        Some(&old) if forward_count <= old => {}
        _ => {
            col.insert(mp, forward_count);
        }
    }
}

/// Phase 1: uniform 1-MP layered sweep, unbounded plane.
fn build_flat(start_x: i64, start_y: i64, start_facing: i64, mp_budget: i64) -> MovementTable {
    let mut table = MovementTable::default();
    let start_state = (start_x, start_y, start_facing);
    record(&mut table, start_state, 0, 0);
    let mut layer: IndexMap<State, i64> = IndexMap::default();
    layer.insert(start_state, 0);
    for mp in 0..mp_budget {
        let mut next_layer: IndexMap<State, i64> = IndexMap::default();
        let push = |state: State, forward_count: i64, next_layer: &mut IndexMap<State, i64>| match next_layer.get(&state) {
            Some(&e) if forward_count <= e => {}
            _ => {
                next_layer.insert(state, forward_count);
            }
        };
        for (&(x, y, facing), &fc) in layer.iter() {
            let (dx, dy) = FACING_DELTAS[facing as usize];
            push((x + dx, y + dy, facing), fc + 1, &mut next_layer);
            push((x, y, (facing - 1).rem_euclid(6)), fc, &mut next_layer);
            push((x, y, (facing + 1).rem_euclid(6)), fc, &mut next_layer);
        }
        for (&state, &fc) in next_layer.iter() {
            record(&mut table, state, mp + 1, fc);
        }
        layer = next_layer;
    }
    table
}

/// `hex_info(x, y)`: None for a blocked hex or one off the board.
fn hex_info<'a>(board: &'a Board, blocked: &HashSet<Hex>, x: i64, y: i64) -> Option<&'a crate::board_parser::Hex> {
    if blocked.contains(&(x, y)) {
        return None;
    }
    board.info_xy(x, y)
}

fn start_label(x: i64, y: i64) -> Result<String, String> {
    Ok(crate::pyfmt::py_repr_str(&hex_label(x, y)?))
}

/// Phase 2: bucket-queue (Dial's algorithm) sweep, board-edge bounded; backward moves when `backward_mp` is given.
fn build_terrain_aware(
    start_x: i64,
    start_y: i64,
    start_facing: i64,
    mp_budget: i64,
    board: &Board,
    backward_mp: Option<i64>,
    level_limit: GroundLimit,
    blocked: &HashSet<Hex>,
) -> Result<MovementTable, String> {
    let mut table = MovementTable::default();
    let start_info = match hex_info(board, blocked, start_x, start_y) {
        Some(i) => i,
        None => {
            return Err(format!(
                "Start hex {} is not on the loaded board \u{2014} can't build a movement table from an off-board start.",
                start_label(start_x, start_y)?
            ))
        }
    };
    if start_info.impassable {
        return Err(format!("Start hex {} is marked impassable.", start_label(start_x, start_y)?));
    }
    let start_key: SearchKey = (start_x, start_y, start_facing, 0, false);
    let mut buckets: IndexMap<i64, IndexMap<SearchKey, i64>> = IndexMap::default();
    buckets.entry(0).or_default().insert(start_key, 0);

    fn push(buckets: &mut IndexMap<i64, IndexMap<SearchKey, i64>>, mp: i64, key: SearchKey, fc: i64) {
        let b = buckets.entry(mp).or_default();
        if *b.get(&key).unwrap_or(&-1) < fc {
            b.insert(key, fc);
        }
    }

    for mp in 0..=mp_budget {
        // the bucket is taken, not copied: every step costs at least 1 MP, so nothing is pushed into bucket `mp` while it is walked
        // (the copy was the search's biggest allocation; the table is the same - asserted below)
        let bucket = match buckets.get_mut(&mp) {
            Some(b) if !b.is_empty() => std::mem::take(b),
            _ => continue,
        };
        for (&(x, y, facing, last, used_back), &fc) in bucket.iter() {
            record(&mut table, (x, y, facing), mp, fc);
            let budget = if used_back { backward_mp.unwrap_or(mp_budget) } else { mp_budget };
            let current_info = match hex_info(board, blocked, x, y) {
                Some(i) => i,
                None => continue,
            };
            if crate::hex_share::stops(blocked, x, y) {
                continue; // an enemy's hex: the move ends in it (TW p.57)
            }
            let (dx, dy) = FACING_DELTAS[facing as usize];

            // 1. Forward move
            if let Some(dest) = hex_info(board, blocked, x + dx, y + dy) {
                let _ = dest;
                let cost = terrain_rules::step_cost(board.info_xy(x, y), board.info_xy(x + dx, y + dy).unwrap(), level_limit, false);
                if let Some(cost) = cost {
                    if mp + cost <= budget {
                        push(&mut buckets, mp + cost, (x + dx, y + dy, facing, 1, used_back), if last >= 0 { fc + 1 } else { 1 });
                    }
                }
            }
            // 2. Backward move (walking only, same level only)
            if let Some(bmp) = backward_mp {
                if let Some(dest) = hex_info(board, blocked, x - dx, y - dy) {
                    if dest.level == current_info.level {
                        let cost = terrain_rules::step_cost(board.info_xy(x, y), dest, level_limit, true);
                        if let Some(cost) = cost {
                            if mp + cost <= bmp {
                                push(&mut buckets, mp + cost, (x - dx, y - dy, facing, -1, true), if last <= 0 { fc + 1 } else { 1 });
                            }
                        }
                    }
                }
            }
            // 3. / 4. Turning (a tripod turns any number of hexsides for the same 1 MP, Core p.237)
            if mp < budget {
                for new_facing in turn_targets(facing, level_limit) {
                    push(&mut buckets, mp + 1, (x, y, new_facing, last, used_back), fc);
                }
            }
            // 5. Lateral shifts (tripod, quad: Core pp.236, 238): +1 MP, the facing kept; the two rear ones are backward moves
            if level_limit.lateral {
                for (k, backward, _step_name) in LATERAL_OFFSETS {
                    let (lx, ly) = FACING_DELTAS[((facing + k).rem_euclid(6)) as usize];
                    let (tx, ty) = (x + lx, y + ly);
                    let limit = if backward { match backward_mp { Some(b) => b, None => continue } } else { budget };
                    let Some(dest) = hex_info(board, blocked, tx, ty) else { continue };
                    if backward && dest.level != current_info.level {
                        continue;
                    }
                    let Some(cost) = terrain_rules::step_cost(board.info_xy(x, y), dest, level_limit, backward) else { continue };
                    let cost = cost + LATERAL_SHIFT_EXTRA_MP;
                    if mp + cost <= limit {
                        let (dir, same) = if backward { (-1, last <= 0) } else { (1, last >= 0) };
                        push(&mut buckets, mp + cost, (tx, ty, facing, dir, used_back || backward), if same { fc + 1 } else { 1 });
                    }
                }
            }
        }
    }
    Ok(table)
}

/// A search state's "last move" for a vehicle that has made a risky turn (`vehicle_move::turn_risks`) since it last entered a hex: entering the next one
/// asks for a Driving Skill Roll if it is at Flank speed (TW pp.62, 67).
const TURNED_AT_SPEED: i64 = 2;
/// The same, where only the hexes behind the move make the turn a risky one (it goes on after a slip, or comes onto the map): the search does not count a
/// roll for it, but the walk asks for one if it asks for any, so it has its price (slips.rs).
const TURNED_ON_THE_WAY: i64 = 3;

/// A lateral shift costs this much more than a step ahead into the same hex (Core p.236, p.238).
pub const LATERAL_SHIFT_EXTRA_MP: i64 = 1;

/// The four hexes a lateral shift can reach, as (offset of the hexside from the facing, is it backward movement): front-left (-1) and
/// front-right (+1) are forward shifts; rear-left (-2) and rear-right (+2) are backward ones (a 'Mech must walk to make them).
pub const LATERAL_OFFSETS: [(i64, bool, &str); 4] = [(-1, false, "lateral_left"), (1, false, "lateral_right"), (-2, true, "lateral_left_back"), (2, true, "lateral_right_back")];

/// The facings one turn step may reach: the two neighbours, or (a tripod, Core p.237) every other facing.
pub fn turn_targets(facing: i64, limit: GroundLimit) -> Vec<i64> {
    if limit.free_facing {
        (1..6).map(|k| (facing + k).rem_euclid(6)).collect()
    } else {
        vec![(facing - 1).rem_euclid(6), (facing + 1).rem_euclid(6)]
    }
}

type PsrValue = (f64, i64, i64, i64, i64, Slip); // (-hazard, forward_count, -total PSRs, always, run_only, the price of the slips)

/// The price of the sideslips on a route (slips.rs): of those behind it, and of the one its next step would risk after a turn at speed.
type Slip = (f64, f64);

/// Is `a` a better way than `b`: less hazard, then less to lose in a slip, then more hexes, then fewer rolls?
fn better_way(a: &PsrValue, b: &PsrValue) -> bool {
    let (sa, sb) = (a.5 .0 + a.5 .1, b.5 .0 + b.5 .1);
    if a.0 != b.0 {
        a.0 > b.0
    } else if sa != sb {
        sa < sb
    } else if a.1 != b.1 {
        a.1 > b.1
    } else {
        a.2 > b.2
    }
}

/// `_build_terrain_aware` on a board where steps can force terrain PSRs; entries carry PSR counts, hazards, and
/// (keep_parents) the path.
fn build_terrain_psr(
    start_x: i64,
    start_y: i64,
    start_facing: i64,
    mp_budget: i64,
    board: &Board,
    backward_mp: Option<i64>,
    level_limit: GroundLimit,
    keep_parents: bool,
    blocked: &HashSet<Hex>,
) -> Result<MovementTable, String> {
    let hazardous = terrain_rules::has_hazard_terrain(board);
    let vehicle = level_limit.mover != terrain_rules::Mover::Mech; // no 'Mech piloting rolls (TW p.59)
    // a flyer pays for its climb first and then flies level (flight.rs); the hazards of the ground are nothing to it
    let down = level_limit.buildings.down; // from an upper floor of a building the way out is by the ground (hybrid_buildings.rs)
    let first = level_limit.first + down;
    // an AirMech counts the hexes since its last turn in the tens of `last`, up to its turn mode (airmech.rs)
    let jets = if let terrain_rules::Mover::Skimmer { legs, .. } = level_limit.mover { legs } else { None };
    let climb = if let terrain_rules::Mover::Flyer { climb, .. } | terrain_rules::Mover::Skimmer { climb, .. } | terrain_rules::Mover::Diver { climb, .. } = level_limit.mover { Some(climb) } else { None };
    let board_hazard = |from: Hex, to: Hex| -> f64 {
        let mut h = if hazardous && climb.is_none() { terrain_rules::step_hazard(board.info_xy(to.0, to.1).unwrap(), 2) } else { 0.0 };
        if board.interiors && !vehicle {
            h += crate::buildings::roof_hazard(board.info_xy(from.0, from.1), board.info_xy(to.0, to.1).unwrap(), &level_limit.buildings);
        }
        if board.interiors && matches!(level_limit.mover, terrain_rules::Mover::Vehicle(..)) {
            h += crate::hybrid_buildings::door_hazard(board.info_xy(to.0, to.1).unwrap());
        }
        h
    };
    // (cost, always, run_only) of the step; cost None if it isn't allowed
    let board_extra = |fx: i64, fy: i64, tx: i64, ty: i64, backward: bool| -> (Option<i64>, i64, i64) {
        let (here, there) = (board.info_xy(fx, fy), board.info_xy(tx, ty).unwrap());
        let cost = terrain_rules::step_cost(here, there, level_limit, backward);
        match cost {
            None => (None, 0, 0),
            Some(c) => {
                let (a, r) = if vehicle { (0, 0) } else { terrain_rules::step_psrs(here, there, backward) };
                (Some(c), a, r)
            }
        }
    };

    let mut table = MovementTable::default();
    table.psrs = Some(IndexMap::default());
    if keep_parents {
        table.parents = Some(IndexMap::default());
    }
    if hex_info(board, blocked, start_x, start_y).is_none() {
        return Err(format!("Start hex {} is not on the loaded board.", start_label(start_x, start_y)?));
    }
    let start_key: SearchKey = (start_x, start_y, start_facing, 0, false);
    let mut buckets: IndexMap<i64, IndexMap<SearchKey, PsrValue>> = IndexMap::default();
    buckets.entry(climb.unwrap_or(first)).or_default().insert(start_key, (0.0, 0, 0, 0, 0, (0.0, 0.0)));
    if climb.is_some_and(|c| c > 0) || down > 0 {
        // staying on the ground (or on its floor) is always open to it
        let state = (start_x, start_y, start_facing);
        table.entries.entry(state).or_default().insert(0, 0);
        table.psrs.as_mut().unwrap().entry(state).or_default().insert(0, (0, 0));
        table.hazards.entry(state).or_default().insert(0, 0.0);
        if table.parents.is_some() {
            table.best_keys.insert((state, 0), start_key);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        buckets: &mut IndexMap<i64, IndexMap<SearchKey, PsrValue>>,
        parents: &mut Option<IndexMap<(SearchKey, i64), (SearchKey, i64, &'static str)>>,
        mp: i64,
        key: SearchKey,
        value: PsrValue,
        prev_key: SearchKey,
        prev_mp: i64,
        step: &'static str,
    ) {
        let b = buckets.entry(mp).or_default();
        let better = match b.get(&key) {
            None => true,
            Some(old) => better_way(&value, old),
        };
        if better {
            b.insert(key, value);
            if let Some(p) = parents.as_mut() {
                p.insert((key, mp), (prev_key, prev_mp, step));
            }
        }
    }
    for mp in 0..=mp_budget {
        // the bucket is taken, not copied: every step costs at least 1 MP, so nothing is pushed into bucket `mp` while it is walked
        // (the copy was the search's biggest allocation; the table is the same - asserted below)
        let bucket = match buckets.get_mut(&mp) {
            Some(b) if !b.is_empty() => std::mem::take(b),
            _ => continue,
        };
        for (&key, &value) in bucket.iter() {
            let (x, y, facing, last, used_back) = key;
            let (hz, fc, neg, always, run_only, slip) = value;
            let state = (x, y, facing);
            let col = table.entries.entry(state).or_default();
            let replace = match col.get(&mp) {
                None => true,
                Some(&col_fc) => {
                    let (a, r) = table.psrs.as_ref().unwrap()[&state][&mp];
                    let risked = table.slips.get(&state).and_then(|c| c.get(&mp)).copied().unwrap_or(0.0);
                    // (a turn made in the hex it ends in risks nothing)
                    better_way(&(hz, fc, neg, always, run_only, (slip.0, 0.0)), &(-table.hazards[&state][&mp], col_fc, -(a + r), a, r, (risked, 0.0)))
                }
            };
            if replace {
                table.entries.get_mut(&state).unwrap().insert(mp, fc);
                table.psrs.as_mut().unwrap().entry(state).or_default().insert(mp, (always, run_only));
                table.hazards.entry(state).or_default().insert(mp, if hz != 0.0 { -hz } else { 0.0 });
                if slip.0 != 0.0 || table.slips.contains_key(&state) {
                    table.slips.entry(state).or_default().insert(mp, slip.0);
                }
                if table.parents.is_some() {
                    table.best_keys.insert((state, mp), key);
                }
            }
            let budget = if used_back { backward_mp.unwrap_or(mp_budget) } else { mp_budget };
            if crate::hex_share::stops(blocked, x, y) {
                continue; // an enemy's hex: the move ends in it (TW p.57)
            }
            let _current_info = hex_info(board, blocked, x, y);
            // 0. Infantry walks into any neighbouring hex and has no facing (TW p.214); with 1 MP its whole move may be one step it cannot pay for (p.49)
            if let terrain_rules::Mover::Foot(_, fresh) = level_limit.mover {
                for (nx, ny) in FACING_DELTAS.map(|(dx, dy)| board.step_for(&level_limit, (x, y), (x + dx, y + dy))) {
                    if hex_info(board, blocked, nx, ny).is_none() {
                        continue;
                    }
                    let Some(cost) = board_extra(x, y, nx, ny, false).0 else { continue };
                    let cost = if fresh && mp == 0 { cost.min(mp_budget.max(1)) } else { cost };
                    if mp + cost <= mp_budget {
                        push(&mut buckets, &mut table.parents, mp + cost, (nx, ny, facing, 1, false), (hz - board_hazard((x, y), (nx, ny)), fc + 1, neg, always, run_only, slip), key, mp, "forward");
                    }
                }
                continue;
            }
            let (dx, dy) = FACING_DELTAS[facing as usize];

            // 1. Forward move. (`step_for`: for a 'Mech a building hex is its inside or its roof, by where the step comes from; the hex itself without CORE_BUILDINGS)
            let (tx, ty) = board.step_for(&level_limit, (x, y), (x + dx, y + dy));
            if hex_info(board, blocked, tx, ty).is_some() {
                let (cost, a, r) = board_extra(x, y, tx, ty, false);
                let r = r + i64::from(if jets.is_some() { last % 10 == TURNED_AT_SPEED } else { last == TURNED_AT_SPEED }); // the roll against a skid or a sideslip
                let slow = vehicle && crate::vehicle_move::cruise_only(level_limit, board.info_xy(x, y), board.info_xy(tx, ty).unwrap());
                let budget = if slow { backward_mp.unwrap_or(-1) } else { budget };
                if let Some(cost) = cost {
                    if mp + cost <= budget {
                        push(
                            &mut buckets,
                            &mut table.parents,
                            mp + cost,
                            (tx, ty, facing, jets.map_or(1, |(mode, _)| (last / 10 + 1).min(mode) * 10), used_back || slow),
                            (hz - board_hazard((x, y), (tx, ty)), if last >= 0 { fc + 1 } else { 1 }, neg - a - r, always + a, run_only + r, (slip.0 + slip.1, 0.0)),
                            key,
                            mp,
                            "forward",
                        );
                    }
                }
            }
            // 2. Backward move (walking only; a level change costs a PSR).
            if let Some(bmp) = backward_mp {
                let (tx, ty) = board.step_for(&level_limit, (x, y), (x - dx, y - dy));
                if hex_info(board, blocked, tx, ty).is_some() {
                    let (cost, a, r) = board_extra(x, y, tx, ty, true);
                    if let Some(cost) = cost {
                        if mp + cost <= bmp {
                            push(
                                &mut buckets,
                                &mut table.parents,
                                mp + cost,
                                (tx, ty, facing, -1, true),
                                (hz - board_hazard((x, y), (tx, ty)), if last <= 0 { fc + 1 } else { 1 }, neg - a - r, always + a, run_only + r, (slip.0, 0.0)),
                                key,
                                mp,
                                "backward",
                            );
                        }
                    }
                }
            }
            // 3. / 4. Turning (mud: a PSR if running, p.124).
            if mp < budget && jets.is_none_or(|(mode, tight)| last / 10 >= mode || (tight && fc == 0)) {
                let here = board.info_xy(x, y).unwrap();
                let (a, r) = if vehicle { (0, 0) } else { terrain_rules::turn_psrs(here) };
                let before = last;
                let last = if vehicle && last >= 0 && crate::vehicle_move::turn_risks(level_limit, here, fc) { TURNED_AT_SPEED } else if jets.is_some() { 0 } else { last };
                let (mut last, mut slip) = (last, slip);
                if let Some(risk) = level_limit.slips.filter(|_| before >= 0) {
                    let moved = risk.behind + fc;
                    if last != TURNED_AT_SPEED && crate::vehicle_move::turn_risks(level_limit, here, moved) {
                        last = TURNED_ON_THE_WAY;
                    }
                    // (the roll is for the way it was heading before its first turn in this hex)
                    if last >= TURNED_AT_SPEED && !matches!(before % 10, TURNED_AT_SPEED | TURNED_ON_THE_WAY) {
                        slip.1 = crate::slips::price(board, &level_limit, &risk, (x, y), facing, moved);
                    }
                }
                for new_facing in turn_targets(facing, level_limit) {
                    push(
                        &mut buckets,
                        &mut table.parents,
                        mp + 1,
                        (x, y, new_facing, last, used_back),
                        (hz, fc, neg - a - r, always + a, run_only + r, slip),
                        key,
                        mp,
                        "turn",
                    );
                }
            }
            // 5. Lateral shifts (tripod, quad: Core pp.236, 238): as a step into that hex, +1 MP, the facing kept
            if level_limit.lateral {
                for (k, backward, step_name) in LATERAL_OFFSETS {
                    let (lx, ly) = FACING_DELTAS[((facing + k).rem_euclid(6)) as usize];
                    let (tx, ty) = board.step_for(&level_limit, (x, y), (x + lx, y + ly));
                    let limit = if backward { match backward_mp { Some(b) => b, None => continue } } else { budget };
                    if hex_info(board, blocked, tx, ty).is_none() {
                        continue;
                    }
                    let (cost, a, r) = board_extra(x, y, tx, ty, backward);
                    let Some(cost) = cost else { continue };
                    let cost = cost + LATERAL_SHIFT_EXTRA_MP;
                    if mp + cost <= limit {
                        let (dir, same) = if backward { (-1, last <= 0) } else { (1, last >= 0) };
                        push(
                            &mut buckets,
                            &mut table.parents,
                            mp + cost,
                            (tx, ty, facing, dir, used_back || backward),
                            (hz - board_hazard((x, y), (tx, ty)), if same { fc + 1 } else { 1 }, neg - a - r, always + a, run_only + r, slip),
                            key,
                            mp,
                            step_name,
                        );
                    }
                }
            }
        }
    }
    if let terrain_rules::Mover::Skimmer { need, legs, .. } = level_limit.mover {
        only_safe_ends(&mut table, board, need, legs.is_some());
    }
    Ok(table)
}

/// A WiGE lands at the end of a move of fewer than five hexes, which is a crash where it cannot land (TW p.55): such ends are not offered. When nothing
/// else is left it may only stay where it is.
fn only_safe_ends(table: &mut MovementTable, board: &Board, need: i64, legs: bool) {
    let start = table.entries.keys().next().copied();
    let ground = |s: &State| {
        let info = board.info_xy(s.0, s.1).unwrap();
        if legs { crate::airmech::may_land_on(info) } else { crate::flight::may_land_on(info, crate::unit_kind::Motive::Wige, Default::default()) }
    };
    let safe = |s: &State, fc: i64| fc >= need || ground(s);
    if need < 1 || !table.entries.iter().any(|(s, col)| col.iter().any(|(_, fc)| !safe(s, *fc))) {
        return;
    }
    for (s, col) in table.entries.iter_mut() {
        if !ground(s) {
            col.0.retain(|(_, fc)| *fc >= need);
        }
    }
    table.entries.retain(|_, col| !col.is_empty());
    if let (true, Some(s)) = (table.entries.is_empty(), start) {
        table.entries.entry(s).or_default().insert(0, 0);
    }
}

impl MovementTable {
    /// PathTable.path: [(step, (x, y, facing), mp after)] from the start to `state` at `mp` (needs keep_parents).
    pub fn path(&self, state: State, mp: i64) -> Vec<(&'static str, State, i64)> {
        let parents = self.parents.as_ref().expect("keep_parents");
        let mut key = self.best_keys[&(state, mp)];
        let mut mp = mp;
        let mut out = Vec::new();
        while let Some(&(prev_key, prev_mp, step)) = parents.get(&(key, mp)) {
            out.push((step, (key.0, key.1, key.2), mp));
            key = prev_key;
            mp = prev_mp;
        }
        out.reverse();
        out
    }
}

/// `build_movement_table`: `blocked` = hexes no ground step may enter (a mobile enemy's), `board` None = the flat
/// plane. Python caches finished tables; this does not (stage 9).
#[allow(clippy::too_many_arguments)]
pub fn build_movement_table(
    start_x: i64,
    start_y: i64,
    start_facing: i64,
    mp_budget: i64,
    board: Option<&Board>,
    backward_mp: Option<i64>,
    level_limit: GroundLimit,
    keep_parents: bool,
    blocked: &HashSet<Hex>,
) -> Result<MovementTable, String> {
    if !(0..=5).contains(&start_facing) {
        return Err(format!("start_facing must be 0-5, got {}", start_facing));
    }
    if mp_budget < 0 {
        return Err("mp_budget must be non-negative".to_string());
    }
    let board = match board {
        None => return Ok(build_flat(start_x, start_y, start_facing, mp_budget)),
        Some(b) => b,
    };
    if keep_parents {
        return build_terrain_psr(start_x, start_y, start_facing, mp_budget, board, backward_mp, level_limit, true, blocked);
    }
    if level_limit.mover != terrain_rules::Mover::Mech || level_limit.first > 0 || level_limit.buildings.down > 0 || terrain_rules::has_psr_terrain(board) {
        build_terrain_psr(start_x, start_y, start_facing, mp_budget, board, backward_mp, level_limit, false, blocked)
    } else {
        build_terrain_aware(start_x, start_y, start_facing, mp_budget, board, backward_mp, level_limit, blocked)
    }
}

