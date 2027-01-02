// Translated from pathfinder/combat.py (session 22). Part 1: the to-hit table and constants the rules code reads; the
// movement scoring (build_jump_states, evaluate_combat_hexes, compute_score) follows with the bots.

pub const AMM_STILL: i64 = 0;
pub const AMM_WALK: i64 = 1;
pub const AMM_RUN: i64 = 2;
pub const AMM_JUMP: i64 = 3;
pub const RANGE_MOD_SHORT: i64 = 0;
pub const RANGE_MOD_MEDIUM: i64 = 2;
pub const RANGE_MOD_LONG: i64 = 4;
pub const RATIO_EPSILON: f64 = 0.001;
pub const SEVERITY_CAP: f64 = 2.0;

pub fn mode_to_amm(mode: &str) -> i64 {
    match mode {
        "Stand Still" => AMM_STILL,
        "Walk" => AMM_WALK,
        "Run" => AMM_RUN,
        "Jump" => AMM_JUMP,
        other => panic!("KeyError: {}", other),
    }
}

/// The attacker movement modifier of THIS unit's move: infantry has none (TW p.214).
pub fn amm_of(m: &crate::mech_state::Mech, mode: &str) -> i64 {
    if m.infantry().is_some() { 0 } else { crate::airmech::attacker_modifier(m, mode).unwrap_or_else(|| mode_to_amm(mode)) }
}

/// P(2d6 roll >= tn). tn<=2 always hits; tn>12 is an automatic miss.
pub fn hit_probability(tn: i64) -> f64 {
    if tn <= 2 {
        return 1.0;
    }
    if tn > 12 {
        return 0.0;
    }
    let n = [36.0, 35.0, 33.0, 30.0, 26.0, 21.0, 15.0, 10.0, 6.0, 3.0, 1.0][(tn - 2) as usize];
    n / 36.0
}

/// Forward-count -> Target Movement Modifier, +1 if jumped (Core pp.68-69, Target Movement: 18-24 hexes +5, 25 or more +6;
/// code review 2026-12-11, A2: the +6 band was missing).
pub fn fc_to_tmm(fc: i64, jumped: bool) -> Result<i64, String> {
    if fc < 0 {
        return Err(format!("forward_count must be >= 0, got {}", fc));
    }
    let mut tmm = 6;
    for (max_fc, t) in [(2, 0), (4, 1), (6, 2), (9, 3), (17, 4), (24, 5)] {
        if fc <= max_fc {
            tmm = t;
            break;
        }
    }
    Ok(tmm + if jumped { 1 } else { 0 })
}

/// Nearest of the 6 facings pointing from from_hex toward to_hex (cube dot-product against each facing's unit vector).
pub fn direction_facing(from_hex: (i64, i64), to_hex: (i64, i64)) -> Result<i64, String> {
    if from_hex == to_hex {
        return Err(format!("Cannot determine a direction from hex ({}, {}) to itself.", from_hex.0, from_hex.1));
    }
    let (f, t) = (crate::hex_geometry::ground(from_hex), crate::hex_geometry::ground(to_hex));
    if f == t {
        return Ok(0); // a building's roof and its inside: straight up or down, no hexside at all
    }
    let (dx, dy) = (t.0 - f.0, t.1 - f.1);
    let q = dx as f64;
    let r = (dy - dx) as f64 / 2.0;
    let s = -q - r;
    let mut best_facing = 0;
    let mut best_dot = f64::NEG_INFINITY;
    for (facing, (fx, fy)) in crate::hex_geometry::FACING_DELTAS.iter().enumerate() {
        let (vq, vr) = (*fx as f64, (*fy - *fx) as f64 / 2.0);
        let vs = -vq - vr;
        let dot = q * vq + r * vr + s * vs;
        if dot > best_dot {
            best_dot = dot;
            best_facing = facing as i64;
        }
    }
    Ok(best_facing)
}

/// 'Walk' if mp_spent fits within the Walking MP budget, else 'Run'.
pub fn classify_movement_mode(mp_spent: i64, walking_mp: i64) -> &'static str {
    if mp_spent == 0 {
        return "Stand Still";
    }
    if mp_spent <= walking_mp { "Walk" } else { "Run" }
}

pub const JUMP_BLOCK_MARGIN: i64 = 1;

// ---- JUMP PATHS (Core pp.50-51, 242; TW p.53) ------------------------------------------------------------------------------
// A jump takes the fewest hexes there are to its goal. Several paths are often equally short, and the player picks one: the jump is legal if ANY of them
// is clear, and only a goal all of whose shortest paths are blocked is out of reach. (Until 2027-01-01 only the straight line was looked at, which
// refused the book's own example on p.50; the owner: "You can jump around small mountains sometimes.") Along a straight row of hexes there is one path.

/// The hexes a jump passes over when it has to go round something: none when the straight line will do. For the page, which draws the hop.
pub fn jump_detour(b: &crate::battle::Battle, from: &str, to: &str, jump_mp: i64) -> Vec<String> {
    use crate::hex_geometry::{ground, hex_label, parse_hex_label};
    let (Ok(a), Ok(t)) = (parse_hex_label(from), parse_hex_label(to)) else { return Vec::new() };
    let Some(path) = crate::buildings::jump_route(&b.board, a, t, jump_mp) else { return Vec::new() };
    let line = crate::los::hex_line_sampled(ground(a), ground(t));
    if path.iter().zip(&line).all(|(h, step)| step.contains(h)) {
        return Vec::new();
    }
    path[1..path.len() - 1].iter().filter_map(|h| hex_label(h.0, h.1).ok()).collect()
}

type JumpBoard = crate::board_parser::Board;
type JumpHex = crate::board_parser::Hex;

/// What a jump from one hex meets on its way.
struct JumpRules {
    /// the first level it cannot pass over
    too_high: i64,
    /// it starts inside a building: its first hex may not be another building (p.132)
    from_inside: bool,
}

impl JumpRules {
    fn of(start: &JumpHex, jump_mp: i64) -> JumpRules {
        JumpRules { too_high: start.level + jump_mp + JUMP_BLOCK_MARGIN, from_inside: start.interior }
    }
    /// May it pass over (or come down in) this hex, `step` hexes from the start? A civilian building is as if it were not there (p.132; it does not
    /// survive it: buildings.rs `jump_breaks`).
    fn open(&self, info: &JumpHex, step: i64) -> bool {
        let height = if crate::buildings::is_civilian(info) { info.ground_level.unwrap_or(info.level) } else { info.level };
        height < self.too_high && !(step == 1 && self.from_inside && info.bld.is_some())
    }
}

/// Every (x, y, facing) state reachable by jumping, given jump_mp: {state: forward_count} in board-hex order.
pub fn build_jump_states(board: &JumpBoard, start_x: i64, start_y: i64, jump_mp: i64) -> Result<crate::fasthash::IndexMap<(i64, i64, i64), i64>, String> {
    use crate::hex_geometry::{ground, hex_label, FACING_DELTAS};
    use crate::los::hex_distance;
    let start_hex = (start_x, start_y);
    let start_info = board.info_xy(start_x, start_y).ok_or_else(|| format!("Jump start hex {} is not on the loaded board.", crate::pyfmt::py_repr_str(&hex_label(start_x, start_y).unwrap_or_default())))?;
    if start_info.impassable {
        return Err(format!("Jump start hex {} is marked impassable.", crate::pyfmt::py_repr_str(&hex_label(start_x, start_y).unwrap())));
    }
    let rules = JumpRules::of(start_info, jump_mp);
    let mut states = crate::fasthash::IndexMap::default();
    let (gx, gy) = ground(start_hex);
    let near = board.near(gx, gy, jump_mp);
    // Worked out ring by ring: a hex can be jumped over if it is open and some hex one step nearer the start can be. One look at each hex in reach and its
    // neighbours, whatever the distance (the straight line was traced anew for every goal).
    let side = 2 * jump_mp + 1;
    let slot = |x: i64, y: i64| -> Option<usize> {
        let (i, j) = (x - gx + jump_mp, y - gy + 2 * jump_mp);
        (i >= 0 && i < side && j >= 0 && j < 2 * side).then(|| (i * 2 * side + j) as usize)
    };
    let mut passed = vec![false; (2 * side * side) as usize];
    passed[slot(gx, gy).unwrap()] = true;
    let mut rings: Vec<Vec<(i64, i64, bool)>> = vec![Vec::new(); jump_mp as usize + 1];
    for &(h, info) in &near {
        // (the place inside a building is no hex of the map: nobody jumps over it or into it)
        let d = hex_distance((gx, gy), h);
        if d >= 1 && d <= jump_mp && ground(h) == h {
            rings[d as usize].push((h.0, h.1, rules.open(info, d)));
        }
    }
    for (d, ring) in rings.iter().enumerate().skip(1) {
        for &(x, y, open) in ring {
            if !open {
                continue;
            }
            let reached = FACING_DELTAS.iter().any(|(dx, dy)| slot(x + dx, y + dy).is_some_and(|i| passed[i]) && hex_distance((gx, gy), (x + dx, y + dy)) == d as i64 - 1);
            if reached {
                passed[slot(x, y).unwrap()] = true;
            }
        }
    }
    for (cand, info) in near {
        if info.impassable || cand == start_hex {
            continue;
        }
        // CORE_BUILDINGS: a jump never ends inside a building, nor on the roof straight above (it needs a first hex, Core p.132)
        if board.interiors && (info.interior || cand == (gx, gy)) {
            continue;
        }
        if ground(cand) != cand || !slot(cand.0, cand.1).is_some_and(|i| passed[i]) {
            continue;
        }
        let dist = hex_distance(start_hex, cand);
        for facing in 0..6 {
            states.insert((cand.0, cand.1, facing), dist);
        }
    }
    Ok(states)
}

/// One of the shortest paths a jump of `jump_mp` may take from `from` to `to` (both ends included), or None when every one of them is blocked. Where there is
/// a choice: the one with the least `price` in all (what the jumper would rather not pass over), then the one nearest the straight line.
/// The goal itself is not looked at: `build_jump_states` says where a jump may end, and a death from above has its own height rule (p.79).
pub fn jump_path(board: &JumpBoard, from: (i64, i64), to: (i64, i64), jump_mp: i64, price: &dyn Fn((i64, i64), &JumpHex) -> i64) -> Option<Vec<(i64, i64)>> {
    use crate::hex_geometry::{ground, FACING_DELTAS};
    use crate::los::hex_distance;
    let start = board.info_xy(from.0, from.1)?;
    let rules = JumpRules::of(start, jump_mp);
    let (a, t) = (ground(from), ground(to));
    let n = hex_distance(a, t);
    if n > jump_mp {
        return None;
    }
    // how far off the straight line a hex lies (the area of the triangle it makes with the two ends)
    let off = |h: (i64, i64)| ((h.0 - a.0) * (t.1 - a.1) - (h.1 - a.1) * (t.0 - a.0)).abs();
    // step by step: each hex some shortest path passes, its best price so far and the hex before it
    type Reached = ((i64, i64), (i64, i64), usize);
    let mut steps: Vec<Vec<Reached>> = vec![vec![(a, (0, 0), 0)]];
    for step in 1..n {
        let mut next: Vec<Reached> = Vec::new();
        for (k, (h, cost, _)) in steps[step as usize - 1].iter().enumerate() {
            for (dx, dy) in FACING_DELTAS {
                let c = (h.0 + dx, h.1 + dy);
                if hex_distance(c, t) != n - step {
                    continue;
                }
                let Some(info) = board.info_xy(c.0, c.1).filter(|i| rules.open(i, step)) else { continue };
                let sum = (cost.0 + price(c, info), cost.1 + off(c));
                match next.iter_mut().find(|r| r.0 == c) {
                    Some(r) if r.1 <= sum => {}
                    Some(r) => *r = (c, sum, k),
                    None => next.push((c, sum, k)),
                }
            }
        }
        steps.push(next);
    }
    let mut k = (0..steps.last()?.len()).min_by_key(|i| steps.last().unwrap()[*i].1)?;
    let mut path = if n == 0 { vec![] } else { vec![t] };
    for s in steps.iter().rev() {
        path.push(s[k].0);
        k = s[k].2;
    }
    path.reverse();
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::fc_to_tmm;

    /// Core pp.68-69, Target Movement: every band of hexes moved, and +1 for jumping (code review 2026-12-11, A2: the +6 band).
    #[test]
    fn target_movement_bands() {
        for (fc, tmm) in [(0, 0), (2, 0), (3, 1), (4, 1), (5, 2), (6, 2), (7, 3), (9, 3), (10, 4), (17, 4), (18, 5), (24, 5), (25, 6), (40, 6)] {
            assert_eq!(fc_to_tmm(fc, false).unwrap(), tmm, "{} hexes", fc);
            assert_eq!(fc_to_tmm(fc, true).unwrap(), tmm + 1, "{} hexes jumped", fc);
        }
    }
}
