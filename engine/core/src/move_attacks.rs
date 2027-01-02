// Translated from INTEGRATION__movement_attacks.py: the attacks a mech declares in the Movement Phase (charges, death
// from above) as movement-picker options - Pose, MoverIndex, values, scored_options, best_by_mode.
use crate::fasthash::{HashMap, HashSet};

use crate::fasthash::IndexMap;

use crate::battle::{Battle, UnitId};
use crate::hex_geometry;
use crate::los::hex_distance;
use crate::mech_state::*;
use crate::move_eval::{Candidate, MoveEvaluator};
use crate::move_options::{self, PathNotes};
use crate::movement_attacks as ma;
use crate::ranged_combat::Pick;
use crate::terrain_rules;
use crate::water;

pub use ma::can_be_attacked;

const STANDING_HEIGHT: i64 = 2;

/// Hexes other units stand in (the unit's `other_unit_hexes`, set by the turn loop; empty when not set): a charge or
/// DFA may not stop in one - "no 'Mech can deliberately violate" the stacking limit (Core p.49). Session 25: the stop
/// lists did not check, and a charge could end on a friend's hex (found by Hydra's trials). Same in the Python.
fn held_hexes(b: &Battle, mover: UnitId) -> Vec<String> {
    match &b.units[mover].other_unit_hexes {
        Some(serde_json::Value::Array(a)) => a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).filter(|s| !s.is_empty()).collect(),
        Some(serde_json::Value::String(s)) if !s.is_empty() => vec![s.clone()],
        _ => Vec::new(),
    }
}

/// Where a (possibly hypothetical) target stands for these attacks.
#[derive(Clone, Debug)]
pub struct Pose {
    pub label: String,
    pub xy: (i64, i64),
    pub facing: i64,
    pub tmm: i64,
    pub prone: bool,
    pub superheavy: bool,
    /// infantry: nobody charges it (TW p.148)
    pub men: bool,
    /// a vehicle: only another vehicle may charge it (TW p.148)
    pub vehicle: bool,
    /// how many levels a jump must clear to come down on it (TW p.149)
    pub height: i64,
    /// its state in or on the water there (`water::state_in`)
    pub water: &'static str,
}

fn jump_over(m: &Mech, prone: bool) -> i64 {
    if m.kind_data.is_some() {
        m.height().levels
    } else {
        (if is_superheavy(m) { 3 } else { STANDING_HEIGHT }) - prone as i64
    }
}

pub fn pose_of(b: &Battle, u: UnitId) -> Pose {
    let m = &b.units[u];
    Pose {
        label: m.hex.clone().unwrap(),
        xy: hex_geometry::parse_hex_label(m.hex.as_deref().unwrap()).unwrap(),
        facing: hex_geometry::compass_to_facing(&m.facing).unwrap(),
        tmm: crate::attack_resolution::target_tmm(m) + crate::mech_state::large_target_blow(m),
        prone: m.prone,
        superheavy: is_superheavy(m),
        men: m.infantry().is_some() || m.proto().is_some(),
        vehicle: m.vehicle().is_some(),
        height: jump_over(m, m.prone),
        water: water::state(b, u),
    }
}

pub fn pose_at(b: &Battle, label: &str, facing_compass: &str, fc: i64, mode: &str, target: Option<UnitId>) -> Pose {
    Pose {
        label: label.to_string(),
        xy: hex_geometry::parse_hex_label(label).unwrap(),
        facing: hex_geometry::compass_to_facing(facing_compass).unwrap(),
        tmm: crate::combat::fc_to_tmm(fc, mode == "Jump").unwrap() + target.map_or(0, |t| target_size_modifier(&b.units[t]) + crate::mech_state::large_target_blow(&b.units[t])),
        prone: false,
        superheavy: target.is_some_and(|t| is_superheavy(&b.units[t])),
        men: target.is_some_and(|t| b.units[t].infantry().is_some() || b.units[t].proto().is_some()),
        vehicle: target.is_some_and(|t| b.units[t].vehicle().is_some()),
        height: target.map_or(STANDING_HEIGHT, |t| jump_over(&b.units[t], false)),
        water: target.map_or_else(|| water::state_at(&b.board, Some(label), false, false), |t| water::state_in(b, t, label, false)),
    }
}

/// The mover's reachable states for movement attacks, built once.
pub struct MoverIndex {
    mover: UnitId,
    standup_mp: Option<i64>,
    walk: i64,
    budget: i64,
    level_limit: terrain_rules::GroundLimit,
    /// (x, y, facing) -> the ways to stop there: (hexes moved for the charge, MP spent, the most MP a charge from there may cost in all)
    ground: IndexMap<(i64, i64, i64), Vec<(i64, i64, i64)>>,
    jump_mp: i64,
    start_label: Option<String>,
    start_xy: Option<(i64, i64)>,
    jump_hexes: HashSet<(i64, i64)>,
    /// what damage is worth against each unit, kept for this one choice of a move (nobody is hurt while it is made)
    worths: std::cell::RefCell<HashMap<UnitId, crate::physical::Worth>>,
}

impl MoverIndex {
    /// `movement_attacks::table_worth`, remembering each unit's worths.
    fn table_worth(&self, b: &Battle, damage: i64, u: UnitId, table: &str, side: &str) -> f64 {
        let mut worths = self.worths.borrow_mut();
        let got = ma::table_worth_by(b, worths.entry(u).or_insert_with(|| crate::physical::Worth::new(b, u, false)), damage, table, side);
        if crate::fasthash::check_caches() {
            assert_eq!(got.to_bits(), ma::table_worth(b, damage, u, table, side).to_bits(), "unit {} changed while a move was being chosen", u);
        }
        got
    }

    pub fn new(b: &Battle, mover: UnitId, standup_mp: Option<i64>, notes: &mut PathNotes) -> MoverIndex {
        let m = &b.units[mover];
        let walk = compute_walk_mp(m);
        let budget = if standup_mp.is_none() { compute_running_mp(m) } else { standup_mp.unwrap() };
        let level_limit = b.ground_limit(mover);
        let mut ground: IndexMap<(i64, i64, i64), Vec<(i64, i64, i64)>> = IndexMap::default();
        for (x, y, facing, fc, mode, mp) in move_options::movement_options(b, mover, standup_mp, None, false, notes) {
            if mode != "Jump" {
                ground.entry((x, y, facing)).or_default().push((fc, mp, budget));
            }
        }
        // CHARGING AFTER A BACKWARD STEP (Core p.78: a charge needs no straight line and no run - only the MP to enter the
        // target's hex, facing it; walking may go backward, p.46; backlog N9, rules review G12): the stops only a walk with
        // backward steps reaches are added. The table does not say which way such a path last moved, and the movement
        // modifier counts only the hexes since the last reversal (p.65), so the planner counts their charge as one hex (fc 0,
        // + 1 for the target's hex): never more damage than the rules give. The engine's resolution counts the real path.
        // A move with a step back in it is a walk from end to end (p.46: a unit that runs may not back up), so the walking MP pay
        // for the last step too.
        if standup_mp.is_none() {
            for (x, y, facing, _fc, mode, mp) in move_options::movement_options(b, mover, standup_mp, None, true, notes) {
                if mode == "Jump" || mode == "Run" {
                    continue;
                }
                let e = ground.entry((x, y, facing)).or_default();
                if !e.iter().any(|(_, m, _)| *m <= mp) {
                    e.push((0, mp, walk));
                }
            }
        }
        let jump_mp = if standup_mp.is_none() && !m.prone { water::jump_mp(b, mover) } else { 0 };
        let start_label = m.hex.clone();
        let start_xy = start_label.as_deref().map(|h| hex_geometry::parse_hex_label(h).unwrap());
        let mut jump_hexes = HashSet::default();
        if jump_mp > 0 && start_label.is_some() {
            let (sx, sy) = start_xy.unwrap();
            jump_hexes = b.jump_states(sx, sy, jump_mp).keys().map(|(x, y, _)| (*x, *y)).collect();
        }
        MoverIndex { mover, standup_mp, walk, budget, level_limit, ground, jump_mp, start_label, start_xy, jump_hexes, worths: Default::default() }
    }

    pub fn release(&mut self) {}

    /// Stop next to the target facing it with the MP to enter its hex (p.78); best (most hexes, least MP) per (hex, mode).
    pub fn charge_states(&self, b: &Battle, pose: &Pose) -> Vec<Pick> {
        let hexes = &b.board.hexes;
        if b.units[self.mover].vehicle().is_some_and(|v| v.motive.flies()) || b.units[self.mover].infantry().is_some() || b.units[self.mover].proto().is_some() || crate::airmech::flying(&b.units[self.mover]) || pose.men {
            return vec![]; // a VTOL rams only by accident (TW p.67); infantry and ProtoMechs neither charge nor are charged (pp.148, 187); an AirMech in the air rams instead (IO p.112, BACKLOG)
        }
        if pose.vehicle && b.units[self.mover].vehicle().is_none() {
            return vec![]; // a vehicle is charged by vehicles only (TW p.148)
        }
        let t_info = &hexes[&pose.label];
        let mut best: IndexMap<(String, i64, &'static str), (i64, i64)> = IndexMap::default();
        let held = held_hexes(b, self.mover);
        // (with CORE_BUILDINGS a neighbouring building can be charged from its roof or from inside)
        let places = (0..6).filter_map(|d| ma::neighbour(&pose.label, d).map(|n| (d, n))).flat_map(|(d, n)| {
            let within = crate::buildings::at(&b.board, &n).map(|_| (d, hex_geometry::inside_label(&n)));
            std::iter::once((d, n)).chain(within)
        });
        for (d, n) in places {
            if !hexes.contains_key(&n) {
                continue;
            }
            if held.contains(&n) {
                continue; // another unit stands there: no 'Mech may end its move in it (stacking, p.49)
            }
            let (nx, ny) = hex_geometry::parse_hex_label(&n).unwrap();
            let facing = (d + 3) % 6;
            let Some(states) = self.ground.get(&(nx, ny, facing)) else { continue };
            if states.is_empty() {
                continue;
            }
            let Some(cost) = terrain_rules::step_cost(Some(&hexes[&n]), t_info, self.level_limit, false) else { continue };
            let allowed = water::physical_allowed(water::state_in(b, self.mover, &n, false), pose.water);
            if allowed.as_ref().is_some_and(|a| !a.contains(&"charge")) {
                continue;
            }
            for (fc, mp, most) in states {
                let total = mp + cost;
                if total > *most {
                    continue;
                }
                let mode = if self.standup_mp.is_some() { move_options::stand_mode(total, b.stand_walk_of(self.mover)) } else { crate::combat::classify_movement_mode(total, self.walk) };
                let key = (n.clone(), facing, mode);
                let cand = (fc + 1, -total);
                if !best.contains_key(&key) || cand > best[&key] {
                    best.insert(key, cand);
                }
            }
        }
        best.into_iter().map(|((n, f, m), (fc, neg))| Pick { hex: n, facing: hex_geometry::facing_to_compass(f).unwrap().to_string(), mode: m.to_string(), fc, mp_spent: -neg, charge: true, dfa: false, route: None, entry: None, stand: None, on: None }).collect()
    }

    /// A jump that can land on the target's hex, stopping in the hex next to it along the path.
    pub fn dfa_states(&self, b: &Battle, pose: &Pose) -> Vec<Pick> {
        // a 'Mech inside a building is safe from one, unless it stands in a Level 1 building (Core p.136)
        let inside = &b.board.hexes[&pose.label];
        if inside.interior && (pose.prone || inside.bld.is_none_or(|x| x.levels > 1)) {
            return vec![];
        }
        if self.jump_hexes.is_empty() || !self.jump_hexes.contains(&hex_geometry::ground(pose.xy)) {
            return vec![];
        }
        // mechanical jump boosters may not be used for a Death From Above (TO:AUE p.105)
        if b.units[self.mover].jump_boosters_on || b.units[self.mover].kind_data.is_some() {
            return vec![];
        }
        if pose.water == water::SUBMERGED {
            return vec![];
        }
        let start_xy = self.start_xy.unwrap();
        let dist = hex_distance(start_xy, pose.xy);
        let hexes = &b.board.hexes;
        let need = hexes[&pose.label].level + pose.height - hexes[self.start_label.as_ref().unwrap()].level;
        if dist > self.jump_mp || need > self.jump_mp {
            return vec![];
        }
        // it hangs beside its target on the path it took (p.79): of the shortest paths it may take, one that ends on a free hex if there is one, then the
        // straightest
        let held = held_hexes(b, self.mover);
        let taken = |h: (i64, i64)| hex_geometry::hex_label(h.0, h.1).is_ok_and(|l| held.contains(&l));
        let goal = hex_geometry::ground(pose.xy);
        let Some(path) = crate::combat::jump_path(&b.board, start_xy, goal, self.jump_mp, &|h, _| i64::from(hex_distance(h, goal) == 1 && taken(h))) else { return vec![] };
        let stop = if dist == 1 { start_xy } else { path[path.len() - 2] };
        let label = hex_geometry::hex_label(stop.0, stop.1).unwrap();
        if held.contains(&label) {
            return vec![]; // the jump would end on another unit's hex (stacking, p.49)
        }
        let facing = crate::combat::direction_facing(stop, pose.xy).unwrap();
        vec![Pick { hex: label, facing: hex_geometry::facing_to_compass(facing).unwrap().to_string(), mode: "Jump".to_string(), fc: dist, mp_spent: dist, charge: false, dfa: true, route: None, entry: None, stand: None, on: None }]
    }
}

/// (dealt worth, attacker self-damage worth, P(hit), TN, raw damage, side on target, may the target attack it physically?).
pub fn values(b: &Battle, mover: UnitId, target: UnitId, pose: &Pose, state: &Pick, index: &MoverIndex) -> (f64, f64, f64, i64, i64, &'static str, bool) {
    let table_worth = |damage: i64, u: UnitId, table: &str, side: &str| index.table_worth(b, damage, u, table, side);
    let a_xy = hex_geometry::parse_hex_label(&state.hex).unwrap();
    let h = crate::attack_resolution::standing();
    let side = crate::attack_resolution::attack_side(b, a_xy, pose.xy, pose.facing, h, h);
    let direction = crate::combat::direction_facing(a_xy, pose.xy).unwrap();
    let t_water = pose.water;
    let wet = |table: &str, s: &str| water::physical_value_factor(&b.units[target], t_water, table, s);
    let (m, t) = (&b.units[mover], &b.units[target]);
    if state.charge {
        let tn = crate::charge::to_hit(b, mover, &state.mode, target, a_xy, pose.xy, pose.tmm);
        let p = ma::hit_chance(tn);
        let dmg = crate::charge::target_damage(m, crate::combat::fc_to_tmm(state.fc, false).unwrap());
        let dealt = p * (table_worth(dmg, target, "standard", side) * wet("standard", side) + ma::displacement_worth(b, target, &pose.label, direction).f());
        let self_cost = p * table_worth(crate::charge::attacker_damage(t), mover, "standard", "front");
        return (dealt, self_cost, p, tn, dmg, side, true);
    }
    let tn = crate::dfa::to_hit(b, mover, target, pose.tmm);
    let p = ma::hit_chance(tn);
    let dmg = crate::dfa::target_damage(m);
    let (table, t_side) = crate::dfa::table_and_side(pose.prone, pose.vehicle, side);
    let dealt = p * (table_worth(dmg, target, table, t_side) * wet(table, t_side) + ma::displacement_worth(b, target, &pose.label, direction).f());
    let self_cost = p * table_worth(crate::dfa::attacker_damage(m), mover, "kick", "front") + (1.0 - p) * table_worth(crate::dfa::miss_fall_damage(m), mover, "standard", "rear");
    (dealt, self_cost, p, tn, dmg, side, false)
}

/// Best ordinary dealt (x the target's exposure for that side) per mode - the gate; computed only if a state needs it.
pub enum BestMode<'a> {
    Lazy(&'a [Candidate], [f64; 4]),
}

fn side_ix(s: &str) -> usize {
    match s {
        "front" => 0,
        "left" => 1,
        "right" => 2,
        _ => 3,
    }
}

pub fn best_by_mode(cands: &[Candidate], target_exposure: &[f64; 4]) -> HashMap<&'static str, f64> {
    let mut best: HashMap<&'static str, f64> = HashMap::default();
    for c in cands {
        let v = c.dealt * target_exposure[side_ix(c.side_on_defender)];
        if v > best.get(c.mode).copied().unwrap_or(0.0) {
            best.insert(c.mode, v);
        }
    }
    best
}

type PsrFn<'a> = &'a dyn Fn(&Battle, &str, i64, &str, &str, i64) -> f64;

/// [(score, candidate, state, note)] for the movement attacks that pass the gate, best first.
#[allow(clippy::too_many_arguments)]
pub fn scored_options(b: &mut Battle, mover: UnitId, target: UnitId, pose: &Pose, index: &MoverIndex, ev: &mut MoveEvaluator, mover_exposure: &[f64; 4], target_exposure: &[f64; 4], psr_cost: PsrFn, best_mode: BestMode, target_args: &(String, String, i64, String, i64), objective: &dyn Fn(f64, f64, f64, f64, f64) -> f64, allowed: &[&str]) -> Vec<(f64, Candidate, Pick, String)> {
    let mut out: Vec<(f64, Candidate, Pick, String)> = Vec::new();
    let mut states: Vec<Pick> = Vec::new();
    if allowed.contains(&"charge") && !pose.prone {
        states.extend(index.charge_states(b, pose));
    }
    if allowed.contains(&"dfa") {
        states.extend(index.dfa_states(b, pose));
    }
    let mut best_map: Option<HashMap<&'static str, f64>> = None;
    for state in states {
        if best_map.is_none() {
            let BestMode::Lazy(cands, exp) = &best_mode;
            best_map = Some(best_by_mode(cands, exp));
        }
        let (dealt_abs, self_cost, p, tn, dmg, side, physical_reply) = values(b, mover, target, pose, &state, index);
        if dealt_abs <= best_map.as_ref().unwrap().get(state.mode.as_str()).copied().unwrap_or(0.0) + 1e-12 {
            continue; // the gate
        }
        let (x, y) = hex_geometry::parse_hex_label(&state.hex).unwrap();
        let prepared = ev.prepare(b, &[(x, y, hex_geometry::compass_to_facing(&state.facing).unwrap(), state.fc, move_options::mode_str(&state.mode), state.mp_spent)]);
        let cands = ev.evaluate(b, &target_args.0, &target_args.1, target_args.2, &target_args.3, target_args.4, &prepared, physical_reply);
        let base = match cands.into_iter().next() {
            Some(c) => c,
            None => Candidate { hex: state.hex.as_str().into(), facing: hex_geometry::facing_to_compass(hex_geometry::compass_to_facing(&state.facing).unwrap()).unwrap(), mode: move_options::mode_str(&state.mode), fc: state.fc, mp_spent: state.mp_spent, distance: 1, dealt: 0.0, received: 0.0, movement_heat: 0, side_on_defender: side, side_on_mover: "front", attack: "" },
        };
        let t_mult = { let v = target_exposure[side_ix(side)]; if v != 0.0 { v } else { 1.0 } };
        let m_mult = { let v = mover_exposure[side_ix(base.side_on_mover)]; if v != 0.0 { v } else { 1.0 } };
        let mut cand = base.clone();
        cand.dealt = dealt_abs / t_mult;
        cand.received = base.received + self_cost / m_mult;
        cand.side_on_defender = side;
        cand.attack = if state.charge { "charge" } else { "dfa" };
        let score = objective(cand.dealt, cand.received, t_mult, m_mult, psr_cost(b, &state.mode, state.fc, &state.hex, &state.facing, state.mp_spent));
        let kind = if state.charge { "CHARGE" } else { "DFA" };
        out.push((score, cand, state, format!("{} (TN {}, P {}, {} dmg)", kind, tn, crate::pyfmt::Fx(p, 2), dmg)));
    }
    out.sort_by(|a, c| crate::fcmp::fcmp(-a.0, -c.0));
    out
}
