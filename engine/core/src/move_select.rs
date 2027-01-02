// Translated from INTEGRATION__movement_selection.py and INTEGRATION__future_damage.py: where Gladiator ends its
// Movement Phase. Objective, exposure, PSR costs, the two-ply look-ahead with its short-list / grid reply model, the
// closing fallback. Legate's view of the other enemies (INTEGRATION__legate) is not here (several-enemy battles).
use crate::move_options::Label;
use crate::fasthash::{HashMap, HashSet};

use crate::fasthash::IndexMap;

use crate::arcs;
use crate::battle::{Battle, UnitId};
use crate::damage_resolution::get_weapons;
use crate::hex_geometry;
use crate::los::hex_distance;
use crate::mech_state::*;
use crate::move_attacks::{self};
use crate::move_eval::{Candidate, MoveEvaluator};
use crate::move_options::{self, Opt, PathNotes, StateKey};
use crate::state_key::StateNo;
use crate::physical::{PhysPlanner, Worth};
use crate::ranged_combat::Pick;
use crate::pyfmt::Fx;
use crate::structure_weight as sw;

pub const SIDES: [&str; 4] = ["front", "left", "right", "rear"];

fn side_ix(s: &str) -> usize {
    match s {
        "front" => 0,
        "left" => 1,
        "right" => 2,
        _ => 3,
    }
}

/// x rounded to n decimals: exactly what printing it with n decimals and reading it back gives, without the text (speed, 2026-12-22: the text was
/// about 5% of a battle). x * 10^n is off by less than one step of the scaled number, so unless it lies that close to a half the nearest whole
/// number is certain; a whole number below 2^53 divided by an exact power of ten is the same double the text would read as. Anything else takes the text.
fn round_n(x: f64, n: usize) -> f64 {
    const POW: [f64; 13] = [1.0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12];
    if let Some(p) = POW.get(n) {
        let scaled = x * p;
        let size = scaled.abs();
        if size < 4e15 && ((size - size.floor()) - 0.5).abs() > size * f64::EPSILON {
            return scaled.round() / p;
        }
    }
    round_by_text(x, n)
}

fn round_by_text(x: f64, n: usize) -> f64 {
    format!("{:.*}", n, x).parse().unwrap()
}

#[cfg(test)]
mod round_tests {
    use super::*;

    #[test]
    fn quick_rounding_equals_the_text() {
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed };
        let same = |x: f64, n: usize| assert_eq!(round_n(x, n).to_bits(), round_by_text(x, n).to_bits(), "{x:e} to {n}");
        for x in [0.0, -0.0, 1e-12, -1e-12, 0.5, 1.5, 2.5, -2.5, 0.125, 1.005, 2.675, 1e15, 1e17, 1e300, 4e6, f64::MIN_POSITIVE] {
            for n in 0..14 { same(x, n); }
        }
        for _ in 0..400_000 {
            let n = (next() % 13) as usize;
            let unit = (next() >> 11) as f64 / (1u64 << 53) as f64;
            let x = (unit - 0.5) * 10f64.powi((next() % 12) as i32 - 4);
            same(x, n);
            // halves, and the doubles either side of them
            let half = ((next() % 2_000_001) as f64 - 1_000_000.0 + 0.5) / 10f64.powi(n as i32);
            same(half, n);
            same(f64::from_bits(half.to_bits() + 1), n);
            same(f64::from_bits(half.to_bits() - 1), n);
        }
    }
}

fn round9(x: f64) -> f64 {
    round_n(x, 9)
}

// =============================================================================================================
// future damage
// =============================================================================================================
/// The highest TMM the mech can earn (p.57): from its Running MP with any working MASC / supercharger, or its Jumping MP + 1.
pub fn best_tmm(b: &mut Battle, u: UnitId) -> i64 {
    let mult = crate::equipment_systems::boost_multiplier(b, u, false);
    let saved = b.units[u].run_mp_multiplier;
    b.units[u].run_mp_multiplier = mult;
    let run = compute_running_mp(&b.units[u]);
    b.units[u].run_mp_multiplier = saved;
    let mut tmm = crate::damage_resolution::tmm_from_mp(run);
    let jump = compute_jump_mp(&b.units[u]);
    if jump > 0 {
        tmm = tmm.max(crate::damage_resolution::tmm_from_mp(jump) + 1);
    }
    tmm
}

fn max_distance(b: &Battle, u: UnitId, weapons: &[usize]) -> i64 {
    let mut longest = 1;
    for &w in weapons {
        if let Some(r) = &b.units[u].items[w].weapon_range {
            longest = longest.max(r.long);
        }
    }
    longest.min(30)
}

/// _ranged_for: ranged(distance, held) = the best heat-limited expected damage at that distance with the target dead
/// ahead, in movement-score units.
struct RangedFor {
    attacker: UnitId,
    target: UnitId,
    cond: Option<(i64, HashSet<usize>, String)>,
    fixed: Option<(HashSet<usize>, i64)>,
    /// the to-hit number in `fixed` before `extra_tn` and the limits
    unclamped: i64,
    adjust: std::rc::Rc<crate::attack_resolution::Adjuster>,
    planner: crate::fire_modes::Planner<'static>,
    scale_on: bool,
    scales: Option<HashMap<usize, f64>>,
    /// (the weapons out of it, distance, `vehicle_fire::stabilizer_stamp`) -> damage
    memo: HashMap<(Vec<usize>, i64, i64), f64>,
    move_heat: i64,
    pub amm: i64,
    pub tmm: i64,
    legs: Vec<(String, i64)>,
    extra_tn: i64,
    dissipation: i64,
    other: i64,
}

impl RangedFor {
    fn new(b: &mut Battle, attacker: UnitId, target: UnitId, extra_tn: i64) -> RangedFor {
        let mode = b.cfg.s("MOVEMENT_LIFETIME_ATTACKER_MODE").to_string();
        let amm = crate::combat::amm_of(&b.units[attacker], &mode);
        let move_heat = crate::heat::movement_heat(&b.units[attacker], &mode, 1);
        let tmm = best_tmm(b, target);
        let legs = arcs::leg_offsets(&b.units[attacker]);
        let cond = crate::attack_resolution::firing_conditions(b, attacker);
        let adjust = std::rc::Rc::new(crate::attack_resolution::tn_adjuster(b, attacker, target, None, 0));
        let planner = crate::fire_modes::Planner::new_shared(attacker, target, adjust.clone(), 0.0);
        let scale_on = b.cfg.f("MOVEMENT_STRUCTURE_WEIGHT") != 1.0;
        let dissipation = compute_heat_dissipation(&b.units[attacker]);
        let other = crate::heat::other_heat(b, attacker);
        RangedFor { attacker, target, cond, fixed: None, unclamped: 0, adjust, planner, scale_on, scales: None, memo: HashMap::default(), move_heat, amm, tmm, legs, extra_tn, dissipation, other }
    }

    /// The same estimate at another to-hit modifier: what does not depend on it is kept.
    fn set_extra_tn(&mut self, extra_tn: i64) {
        self.extra_tn = extra_tn;
        self.memo.clear();
        if let Some((_, pre_tn)) = &mut self.fixed {
            *pre_tn = crate::weapon_selection::PRE_TN_MIN.max(crate::weapon_selection::PRE_TN_MAX.min(self.unclamped + extra_tn));
        }
    }

    fn ranged(&mut self, b: &mut Battle, distance: i64, held: &HashSet<usize>) -> f64 {
        let Some(cond) = self.cond.clone() else { return 0.0 };
        if self.fixed.is_none() {
            let target_xy = (0, 2 * distance);
            let key = arcs::key_for(&arcs::arcs_between((0, 0), target_xy), 0, &arcs::no_action(), &self.legs);
            let mut blocked: HashSet<usize> = cond.1.clone();
            blocked.extend(crate::ammo::unavailable_weapons(&b.units[self.attacker]));
            blocked.extend(crate::fire_modes::jammed_ids(&b.units[self.attacker]));
            blocked.extend(crate::weapon_profiles::array_gun_ids(b, self.attacker));
            let m = &b.units[self.attacker];
            blocked.extend(arcs::unavailable(m, &get_weapons(m), &self.adjust.locs, &key));
            let a = &b.units[self.attacker];
            let pre = a.gunnery + self.amm + self.tmm + a.heat_fire_modifier + cond.0 + crate::equipment_systems::own_attack_modifier(a);
            let pre_tn = crate::weapon_selection::PRE_TN_MIN.max(crate::weapon_selection::PRE_TN_MAX.min(pre + self.extra_tn));
            self.fixed = Some((blocked, pre_tn));
            self.unclamped = pre;
        }
        let (blocked, pre_tn) = self.fixed.clone().unwrap();
        let mut unavailable: Vec<usize> = blocked.union(held).copied().collect();
        unavailable.sort();
        let mk = (unavailable.clone(), distance, crate::vehicle_fire::stabilizer_stamp(&b.units[self.attacker]));
        if let Some(v) = self.memo.get(&mk) {
            return *v;
        }
        if self.scale_on && self.scales.is_none() {
            let weapons = get_weapons(&b.units[self.attacker]);
            self.scales = Some(sw::multipliers(b, self.attacker, &weapons, self.target, "front").into_iter().collect());
        }
        let unavail: HashSet<usize> = unavailable.iter().copied().collect();
        let (min_heat, max_heat) = (b.units[self.attacker].min_heat, b.units[self.attacker].max_heat);
        let scale = if self.scale_on { self.scales.as_ref() } else { None };
        let adj = self.adjust.clone();
        let got = crate::weapon_selection::select_weapons_scaled(b, self.attacker, distance, pre_tn, min_heat, max_heat, self.dissipation, self.move_heat, self.other, Some(&*adj), &unavail, scale, Some(&mut self.planner), Some("front")).1;
        self.memo.insert(mk, got);
        got
    }
}

/// A unit's INDIRECT-FIRE damage on a target at a distance (Core p.70), for Hydra's movement (hydra.rs, 2026-11-21): the
/// `RangedFor` estimate with only the weapons that can fire indirectly (`spotting::can_fire_indirect`), the attacker's
/// movement modifier `amm` and the target's `tmm` as the move being weighed has them (not RangedFor's lifetime figures:
/// its own run and the target's best TMM, which on top of the indirect modifiers leave next to nothing), and the indirect
/// modifiers as `extra_tn` (+1 indirect, the spotter's movement, +1 if it also fires, terrain along the spotter's line).
pub struct IndirectProfile {
    rf: RangedFor,
    held: HashSet<usize>,
}

impl IndirectProfile {
    /// None: the unit has no weapon that can fire indirectly.
    pub fn new(b: &mut Battle, attacker: UnitId, target: UnitId, amm: i64, tmm: i64, extra_tn: i64) -> Option<IndirectProfile> {
        let weapons = get_weapons(&b.units[attacker]);
        let held: HashSet<usize> = weapons.iter().copied().filter(|w| !crate::spotting::can_fire_indirect(b, attacker, *w)).collect();
        if held.len() == weapons.len() {
            return None;
        }
        let mut rf = RangedFor::new(b, attacker, target, extra_tn);
        rf.amm = amm;
        rf.tmm = tmm;
        Some(IndirectProfile { rf, held })
    }

    pub fn at(&mut self, b: &mut Battle, distance: i64) -> f64 {
        let held = self.held.clone();
        self.rf.ranged(b, distance, &held)
    }
}

/// What a unit's fire is worth on a target it has walked or run up to, by the target's movement modifier and the distance, worked out as
/// asked (Hydra's estimate of an enemy that has yet to move). The attacker is taken at a run.
pub struct DirectProfile {
    rf: RangedFor,
    by_tmm: HashMap<(i64, i64), f64>,
    far: i64,
    none: HashSet<usize>,
}

impl DirectProfile {
    pub fn new(b: &mut Battle, attacker: UnitId, target: UnitId) -> DirectProfile {
        let mut rf = RangedFor::new(b, attacker, target, 0);
        rf.amm = crate::combat::amm_of(&b.units[attacker], "Run");
        rf.tmm = 0;
        let weapons = get_weapons(&b.units[attacker]);
        let far = max_distance(b, attacker, &weapons);
        DirectProfile { rf, by_tmm: HashMap::default(), far, none: HashSet::default() }
    }

    /// The best it could do from any distance of `near..=far` against a target with movement modifier `tmm`.
    pub fn within(&mut self, b: &mut Battle, tmm: i64, near: i64, far: i64) -> f64 {
        let mut best = 0.0f64;
        for d in near..=far.min(self.far) {
            let v = match self.by_tmm.get(&(tmm, d)) {
                Some(v) => *v,
                None => {
                    if self.rf.extra_tn != tmm {
                        self.rf.set_extra_tn(tmm);
                    }
                    let v = self.rf.ranged(b, d, &self.none);
                    self.by_tmm.insert((tmm, d), v);
                    v
                }
            };
            best = best.max(v);
        }
        best
    }
}

/// attacker's future damage per turn against target, in movement-score units.
/// What `future_damage` reads of one unit that can change inside a phase (a fall, a mine, lava, heat): hashed with the other unit's.
pub(crate) fn fd_fingerprint(b: &Battle, a: UnitId, t: UnitId) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = crate::fasthash::FxHasher::default();
    for u in [a, t] {
        let m = &b.units[u];
        (m.current_heat, m.heat_fire_modifier, m.heat_mp_penalty, m.shutdown, m.prone, m.destroyed, m.moved_this_turn, m.pilot_hits).hash(&mut h);
        // the critical slots lost and the rounds left (2026-12-22): a critical hit can take a weapon, a heat sink or an actuator and leave
        // armor and structure as they were, and a declared shot spends its round at once; without these a figure from before either
        // was still handed out until the phase ended
        for slots in m.crits.values() {
            slots.iter().filter(|s| matches!(s, crate::equipment::Slot::Name(n) if n == "DESTROYED")).count().hash(&mut h);
        }
        // gear a bot switches between two decisions (2026-12-22, with Hydra's gear): stealth systems, a raised shield, a charged capacitor or bombast
        // laser, the Blue Shield, triple-strength myomer, a pod that has begun to work, and the
        // places that still round damage up this phase
        (m.round_capable.iter().filter(|x| *x.1).count(), &m.systems_off, m.shield_raised.as_ref().and_then(|v| v.as_str()), m.pfd_active, m.tsm_active, m.radical_on).hash(&mut h);
        m.narc_pods.iter().filter(|p| p.effective).count().hash(&mut h);
        for e in &m.items {
            if e.shots_left.is_some() || e.jammed.is_some() || e.charged.is_some() || e.fired_once.is_some() || e.pod_used.is_some() || e.shield_dc.is_some() || e.modular_points.is_some() || e.tsemp_recharge_until.is_some() {
                (e.shots_left, e.jammed, e.exploded, e.charged, e.fired_once, e.pod_used, e.shield_dc, e.shield_da, e.modular_points, e.tsemp_recharge_until).hash(&mut h);
            }
        }
        // a vehicle's own state (its MP, crew, turrets and malfunctions)
        if let Some(v) = m.vehicle() {
            (v.cruise_mp, v.motive_minor, v.motive_moderate, v.motive_heavy, v.motive_gone, v.driver_hit, v.commander_hit, v.crew_killed).hash(&mut h);
            (v.stunned_through, v.stunned_since, v.engine_hit, v.sensor_hits, &v.stabilizers, &v.malfunctions, v.clearing, v.skidded_turn, v.erratic).hash(&mut h);
            v.turrets.iter().for_each(|t| (t.jammed, t.locked, t.pointing).hash(&mut h));
        }
        if let Some(d) = m.proto() {
            (d.boxes, d.burning, d.point).hash(&mut h);
        }
        if let Some(d) = m.infantry() {
            (d.dented, d.burning, &d.struck).hash(&mut h);
            d.guns.iter().for_each(|g| (g.shots, g.salvo).hash(&mut h));
        }
        for (k, l) in &m.locations {
            (k, l.destroyed, l.armor.f().to_bits(), l.rear_armor.map(|r| r.f().to_bits()), l.structure.f().to_bits()).hash(&mut h);
        }
    }
    // units whose gear reaches over other units (an ECM field, an anti-missile system, a C3 network): where they stand, and where these two do
    b.indirect_pairs.contains(&(a, t)).hash(&mut h); // a shot declared over a hill gets no Artemis guidance (`electronics::control_for`)
    let far = far_reaching(b);
    if !far.is_empty() {
        for u in far.iter().copied().chain([a, t]) {
            let m = &b.units[u];
            (u, &m.hex, m.destroyed, m.shutdown, &m.systems_off, m.ams_used.is_some()).hash(&mut h);
        }
    }
    h.finish()
}

/// The units that started the battle with gear that changes a shot between two others (ECM, an anti-missile system, C3), worked out once.
fn far_reaching(b: &Battle) -> std::rc::Rc<Vec<UnitId>> {
    if let Some(v) = b.far_reaching.borrow().as_ref() {
        return v.clone();
    }
    let any = |u: UnitId| {
        let m = &b.units[u];
        !m.ecm_suites.is_empty() || m.items.iter().any(|e| {
            let n = e.name.replace([' ', '-'], "").to_uppercase();
            n.contains("AMS") || n.contains("ANTIMISSILE") || n.contains("C3") || n.contains("NOVA")
        })
    };
    let v = std::rc::Rc::new((0..b.units.len()).filter(|u| any(*u)).collect::<Vec<_>>());
    *b.far_reaching.borrow_mut() = Some(v.clone());
    v
}

/// `future_damage_fresh`, kept for the rest of the phase while neither unit's state has changed (`fd_fingerprint`). BTSIM_VERIFY_FD=1 computes it
/// again on every hit and stops at a difference: how the fingerprint was checked to leave every result as it was.
pub fn future_damage(b: &mut Battle, attacker: UnitId, target: UnitId) -> f64 {
    let fp = fd_fingerprint(b, attacker, target);
    let kept = b.fd_memo.borrow().get(&(attacker, target)).copied();
    if let Some((f, v)) = kept {
        if f == fp {
            if std::env::var_os("BTSIM_VERIFY_FD").is_some() {
                let fresh = future_damage_fresh(b, attacker, target);
                assert!(fresh.to_bits() == v.to_bits(), "future_damage memo differs: {attacker} on {target}: kept {v}, fresh {fresh}");
            }
            return v;
        }
    }
    let v = future_damage_fresh(b, attacker, target);
    b.fd_memo.borrow_mut().insert((attacker, target), (fp, v));
    v
}

fn future_damage_fresh(b: &mut Battle, attacker: UnitId, target: UnitId) -> f64 {
    if b.units[attacker].shutdown || is_immobile(&b.units[attacker]) {
        return 0.0;
    }
    let mut rf = RangedFor::new(b, attacker, target, 0);
    let weapons = get_weapons(&b.units[attacker]);
    let none = HashSet::default();
    let mut best = f64::NEG_INFINITY;
    for d in 1..=max_distance(b, attacker, &weapons) {
        let v = rf.ranged(b, d, &none);
        if v > best {
            best = v;
        }
    }
    if !b.units[attacker].prone {
        let pair = arcs::arcs_between((0, 0), (0, 2));
        let w = Worth::new(b, target, true);
        let mut planner = PhysPlanner::new(b, attacker, Some(w));
        let base = crate::physical::base_tn(&b.units[attacker], rf.amm, rf.tmm, 0, 0);
        let ranged_best = { let r1 = rf.ranged(b, 1, &none); if r1 > best { r1 } else { best } };
        let legs = rf.legs.clone();
        let mut f = |b: &mut Battle, _key: &arcs::ArcKey, held: &HashSet<usize>| rf.ranged(b, 1, held);
        best = crate::move_eval::with_physical(b, &mut planner, ranged_best, &[arcs::no_action()], &legs, &pair, 0, 0, false, base, "front", Some(&mut f), None, None, None, Default::default());
    }
    b.cfg.f("MOVEMENT_LIFETIME_INITIATIVE") * best
}

/// range_profile: [damage at distance 0, 1, 2, ...] on `target`, target dead ahead, in movement-score units; empty for a
/// unit that cannot fire. One list for each of `extra_tns`, a to-hit modifier on top of the usual: all else is worked out once
/// for the lot (speed, 2026-12-22).
pub fn range_profiles(b: &mut Battle, attacker: UnitId, target: UnitId, extra_tns: std::ops::Range<i64>) -> Vec<Vec<f64>> {
    if b.units[attacker].shutdown || is_immobile(&b.units[attacker]) {
        return extra_tns.map(|_| vec![]).collect();
    }
    let mut rf = RangedFor::new(b, attacker, target, extra_tns.start);
    let weapons = get_weapons(&b.units[attacker]);
    let none = HashSet::default();
    let far = max_distance(b, attacker, &weapons);
    let mut all = Vec::new();
    for extra in extra_tns {
        rf.set_extra_tn(extra);
        let mut out = vec![0.0];
        for d in 1..=far {
            out.push(rf.ranged(b, d, &none));
        }
        all.push(out);
    }
    all
}

// =============================================================================================================
// exposure, PSR costs, the objective
// =============================================================================================================
fn exposure_factors(b: &Battle, u: UnitId) -> [f64; 4] {
    if !b.cfg.b("MOVEMENT_EXPOSURE_WEIGHTING") {
        return [1.0; 4];
    }
    let vuln: Vec<f64> = SIDES.iter().map(|s| sw::vulnerability(&sw::hit_spread(b, u, s, None))).collect();
    let reference = vuln[0];
    if reference <= 0.0 {
        return [1.0; 4];
    }
    let (lo, hi) = (b.cfg.f("MOVEMENT_EXPOSURE_MIN"), b.cfg.f("MOVEMENT_EXPOSURE_MAX"));
    let mut f = [0.0; 4];
    for i in 0..4 {
        f[i] = lo.max(hi.min(vuln[i] / reference));
    }
    f[0] = 1.0;
    f
}

fn psr_costs(b: &Battle, u: UnitId) -> (f64, f64) {
    if !b.cfg.b("MOVEMENT_PSR_COST") {
        return (0.0, 0.0);
    }
    let m = &b.units[u];
    let mut out = [0.0, 0.0];
    for (i, (_, psr_mode)) in [("Run", "running"), ("Jump", "jump")].iter().enumerate() {
        let Some(target) = crate::piloting_rolls::movement_psr_target_number(m, psr_mode) else { continue };
        let p_stand = crate::combat::hit_probability(target).powf(crate::piloting_rolls::movement_psr_count(m, psr_mode) as f64);
        out[i] = (1.0 - p_stand) * crate::piloting_rolls::fall_damage(m) as f64;
    }
    (out[0], out[1])
}

pub fn terrain_psr_odds(b: &Battle, u: UnitId) -> Option<(f64, f64)> {
    if !b.cfg.b("MOVEMENT_PSR_COST") {
        return None;
    }
    let m = &b.units[u];
    let target = m.piloting + crate::piloting_rolls::preexisting_modifier(m) + crate::piloting_rolls::special_case_modifier(m);
    Some((1.0 - crate::combat::hit_probability(target), crate::piloting_rolls::fall_damage(m) as f64))
}

/// Added to the Ratio fallback's denominator so a spot with no return fire doesn't divide by zero (was the setting
/// MOVEMENT_RATIO_EPSILON).
pub const RATIO_EPSILON: f64 = 0.001;
/// How many of the best net hexes the grid search follows uphill from (was the setting MOVEMENT_SEARCH_STARTS, always 1).
pub const SEARCH_STARTS: usize = 1;

/// How a side scores its own spots. "Lifetime" (Multi against several foes) is the score; Ratio is only the starting
/// value of a Side and the fallback for a unit with no foe. The MOVEMENT_OBJECTIVE switch ("ratio" as the score) was
/// retired 2026-12-03 (the owner; INTEGRATION__RETIRED_SWITCHES.md).
#[derive(Clone, Debug)]
pub enum Objective {
    Ratio { eps: f64 },
    Lifetime { hp: f64, mine: f64, theirs: f64 },
    /// legate.MultiLifetime: the same score against several foes
    Multi { hp: f64, mine: f64, theirs: f64 },
}

impl Objective {
    pub fn score(&self, dealt: f64, received: f64, dealt_mult: f64, received_mult: f64, extras: f64) -> f64 {
        match self {
            Objective::Ratio { eps } => (dealt * dealt_mult) / (received * received_mult + extras + eps),
            Objective::Lifetime { hp, mine, theirs } | Objective::Multi { hp, mine, theirs } => {
                let left = hp - (received * received_mult + extras);
                dealt * dealt_mult + if left > 0.0 { left / theirs * mine } else { 0.0 }
            }
        }
    }
}

#[derive(Clone)]
pub struct Side {
    pub unit: UnitId,
    pub exposure: [f64; 4],
    psr_run: f64,
    psr_jump: f64,
    terrain: Option<(f64, f64)>,
    pub notes: PathNotes,
    pub objective: Objective,
    hazard_terrain: bool,
}

impl Side {
    pub fn new(b: &Battle, u: UnitId, psr_applies: bool) -> Side {
        let psr_applies = psr_applies && !crate::convert::driven(&b.units[u]); // only 'Mechs fall
        let (psr_run, psr_jump) = if psr_applies { psr_costs(b, u) } else { (0.0, 0.0) };
        let terrain = if psr_applies { terrain_psr_odds(b, u) } else { None };
        let psr_terrain = crate::terrain_rules::has_psr_terrain(&b.board);
        // (with buildings in play, a roof that may give way and a door to break down are hazards too)
        let hazard_terrain = psr_terrain && (b.board.interiors || crate::terrain_rules::has_hazard_terrain(&b.board));
        Side { unit: u, exposure: exposure_factors(b, u), psr_run, psr_jump, terrain, notes: PathNotes::default(), objective: Objective::Ratio { eps: RATIO_EPSILON }, hazard_terrain }
    }

    pub fn exp(&self, side: &str) -> f64 {
        self.exposure[side_ix(side)]
    }

    fn noted(&self, mode: &str, fc: i64, label: &str, facing: &str, mp: i64) -> f64 {
        let (x, y) = hex_geometry::parse_hex_label(label).unwrap();
        let f = hex_geometry::compass_to_facing(facing).unwrap();
        self.notes.hazard(&(x, y, f, fc, move_options::mode_str(mode), mp)).unwrap_or(0.0)
    }

    /// spot_hazard: expected damage from hazardous terrain.
    pub fn spot_hazard(&self, b: &Battle, mode: &str, fc: i64, label: &str, facing: Option<&str>, mp: Option<i64>) -> f64 {
        if !self.hazard_terrain {
            return 0.0;
        }
        let Some(info) = b.board.hexes.get(label) else { return 0.0 };
        let legs = b.units[self.unit].leg_locations.len().max(1) as i64;
        let mut out = crate::terrain_rules::step_hazard(info, legs);
        if mode == "Jump" {
            out += crate::terrain_rules::step_hazard(info, legs);
            if b.board.interiors && facing.is_some() && mp.is_some() {
                out += self.noted(mode, fc, label, facing.unwrap(), mp.unwrap()); // the roof it lands on (`note_landing`)
            }
        } else if (mode == "Walk" || mode == "Run") && facing.is_some() && mp.is_some() {
            out += self.noted(mode, fc, label, facing.unwrap(), mp.unwrap());
        }
        out
    }

    /// What the sideslips on the way there may cost (slips.rs).
    fn slip_cost(&self, mode: &str, fc: i64, label: &str, facing: &str, mp: i64) -> f64 {
        if mode != "Run" || !self.notes.slips {
            return 0.0;
        }
        let (x, y) = hex_geometry::parse_hex_label(label).unwrap();
        let f = hex_geometry::compass_to_facing(facing).unwrap();
        self.notes.slip(&(x, y, f, fc, "Run", mp)).unwrap_or(0.0)
    }

    /// Expected fall damage from this move's PSRs, and what its sideslips may cost.
    pub fn psr_cost(&self, b: &Battle, mode: &str, fc: i64, label: &str, facing: &str, mp: i64) -> f64 {
        let mut cost = 0.0;
        if mode == "Run" && fc >= 1 {
            cost = self.psr_run;
        } else if mode == "Jump" {
            cost = self.psr_jump;
        }
        cost += self.spot_hazard(b, mode, fc, label, Some(facing), Some(mp));
        cost += self.slip_cost(mode, fc, label, facing, mp);
        let Some((fail, fall)) = self.terrain else { return cost };
        if mode == "Jump" {
            let depth = crate::water::depth_at(&b.board, Some(label));
            if depth >= 1 {
                cost += fail * fall * (depth + 1) as f64 / 2.0;
            }
            if b.board.hexes[label].features.has("rubble") {
                cost += fail * fall;
            }
        } else if mode == "Walk" || mode == "Run" {
            let (x, y) = hex_geometry::parse_hex_label(label).unwrap();
            let f = hex_geometry::compass_to_facing(facing).unwrap();
            let n = self.notes.psrs(&(x, y, f, fc, move_options::mode_str(mode), mp)).unwrap_or(0);
            if n != 0 {
                cost += (1.0 - (1.0 - fail).powf(n as f64)) * fall;
            }
        }
        cost
    }

    pub fn psr_for_opt(&self, b: &Battle, o: &Opt) -> f64 {
        self.psr_cost(b, o.mode, o.fc, &o.label, o.facing_compass, o.mp_spent)
    }

    pub fn psr_for_cand(&self, b: &Battle, c: &Candidate) -> f64 {
        self.psr_cost(b, c.mode, c.fc, &c.hex, c.facing, c.mp_spent)
    }

    pub fn psr_for_pick(&self, b: &Battle, p: &Pick) -> f64 {
        self.psr_cost(b, &p.mode, p.fc, &p.hex, &p.facing, p.mp_spent)
    }

    /// The objective: score of (dealt, received) with their exposure multipliers and the PSR / extras term.
    pub fn obj(&self, dealt: f64, received: f64, dealt_mult: f64, received_mult: f64, extras: f64) -> f64 {
        self.objective.score(dealt, received, dealt_mult, received_mult, extras)
    }

    pub fn note(&self, dealt: f64, received: f64, dealt_mult: f64, received_mult: f64, extras: f64, how: &str) -> String {
        let score = self.obj(dealt, received, dealt_mult, received_mult, extras);
        match &self.objective {
            Objective::Ratio { eps } => {
                format!("score {} = dealt {} x{} / (received {} x{} + PSR {} + {}) [{}]", Fx(score, 3), Fx(dealt, 2), Fx(dealt_mult, 2), Fx(received, 2), Fx(received_mult, 2), Fx(extras, 2), crate::pyfmt::py_float_str(*eps), how)
            }
            Objective::Lifetime { hp, mine, theirs } => {
                format!("score {} = dealt {} x{} + (HP {} - received {} x{} - PSR {}) / enemy future {} x my future {} [{}]", Fx(score, 3), Fx(dealt, 2), Fx(dealt_mult, 2), Fx(*hp, 1), Fx(received, 2), Fx(received_mult, 2), Fx(extras, 2), Fx(*theirs, 2), Fx(*mine, 2), how)
            }
            Objective::Multi { hp, mine, theirs } => {
                format!("score {} = dealt {} x{} + (HP {} - received {} x{} - PSR {}) / enemies' future on me {} x my best future {} [{}]", Fx(score, 3), Fx(dealt, 2), Fx(dealt_mult, 2), Fx(*hp, 1), Fx(received, 2), Fx(received_mult, 2), Fx(extras, 2), Fx(*theirs, 2), Fx(*mine, 2), how)
            }
        }
    }
}

pub fn effective_hp(b: &Battle, u: UnitId) -> f64 {
    if b.units[u].kind_data.is_some() {
        return crate::unit_kind::life(&b.units[u]);
    }
    let k = b.cfg.f("MOVEMENT_STRUCTURE_WEIGHT");
    // Python: sum(...) of floats
    crate::pyfmt::py_sum(b.units[u].locations.values().filter(|v| !v.destroyed).map(|v| v.armor.f() + v.rear_armor.map_or(0.0, |r| r.f()) + k * v.structure.f()))
}

/// battle_record: (HP the enemy has really lost, HP I have really lost, turns fought) so far.
pub fn battle_record(b: &Battle, me: UnitId, them: UnitId) -> (f64, f64, i64) {
    let (mine, theirs) = (b.units[me].hp_log.as_ref(), b.units[them].hp_log.as_ref());
    let (Some(mine), Some(theirs)) = (mine, theirs) else { return (0.0, 0.0, 0) };
    if mine.is_empty() || theirs.is_empty() {
        return (0.0, 0.0, 0);
    }
    let turns = mine.len().min(theirs.len()) as i64 - 1;
    let first = (1..=turns).find(|t| mine[*t as usize] < mine[*t as usize - 1] || theirs[*t as usize] < theirs[*t as usize - 1]);
    let fought = match first {
        None => 0,
        Some(f) => turns - f + 1,
    };
    (theirs[0] - theirs[turns as usize], mine[0] - mine[turns as usize], fought)
}

fn lifetime(b: &mut Battle, me: UnitId, them: UnitId) -> Objective {
    let floor = b.cfg.f("MOVEMENT_LIFETIME_FUTURE_FLOOR");
    let hp = effective_hp(b, me);
    let mut mine = future_damage(b, me, them);
    let mut theirs = future_damage(b, them, me);
    if let Some(k) = b.cfg.get("MOVEMENT_LIFETIME_HISTORY_K").as_f64() {
        let (dealt, taken, fought) = battle_record(b, me, them);
        let f = fought as f64;
        mine = (k * mine + dealt) / (k + f);
        theirs = (k * theirs + taken) / (k + f);
    }
    Objective::Lifetime { hp, mine: mine.max(floor), theirs: theirs.max(floor) }
}

/// _link: give both sides their objective for this pick.
pub fn link(b: &mut Battle, me: &mut Side, them: &mut Side) {
    me.objective = lifetime(b, me.unit, them.unit);
    them.objective = lifetime(b, them.unit, me.unit);
}

// =============================================================================================================
// tie-breaking randomness
// =============================================================================================================
/// The battle's seeded random pick for ties; a replay check passes the recorded pick instead (no dice are drawn).
pub struct Ties<'a> {
    pub recorded: Option<&'a Pick>,
    pub missed: bool,
}

impl Ties<'_> {
    fn pick(&mut self, b: &mut Battle, pool: &[&Opt]) -> usize {
        match self.recorded {
            None => (b.pick_number(pool.len() as i64) - 1) as usize,
            Some(r) => match pool.iter().position(|o| *o.label == *r.hex && o.facing_compass == r.facing && o.mode == r.mode && o.fc == r.fc && o.mp_spent == r.mp_spent) {
                Some(i) => i,
                None => {
                    // a recorded charge / DFA is not one of the ordinary pick's tied spots: nothing to compare there
                    if !(r.charge || r.dfa) {
                        self.missed = true;
                    }
                    0
                }
            },
        }
    }
}

fn nearest_to<'a>(b: &mut Battle, options: &'a [Opt], target_xy: (i64, i64), rng: Option<&mut Ties>) -> &'a Opt {
    let nearest = options.iter().map(|o| hex_distance(o.hex_xy(), target_xy)).min().unwrap();
    let pool: Vec<&Opt> = options.iter().filter(|o| hex_distance(o.hex_xy(), target_xy) == nearest).collect();
    match rng {
        Some(r) if pool.len() > 1 => pool[r.pick(b, &pool)],
        _ => pool[0],
    }
}

// =============================================================================================================
// closing fallback
// =============================================================================================================
/// The ranges of the weapons that can fire now: an empty launcher or a jammed gun has no range (2026-11-21, the owner: "If
/// gladiator is pricing weapons that cant actually fire, please fix that too"; before, an Archer with its LRMs spent
/// thought itself in range at 15 hexes and never closed to its lasers' 9).
fn weapon_ranges(b: &mut Battle, u: UnitId) -> Vec<(usize, crate::equipment::WeaponRange)> {
    let spent: HashSet<usize> = crate::ammo::unavailable_weapons(&b.units[u]).into_iter().chain(crate::fire_modes::jammed_ids(&b.units[u])).collect();
    let mut out = Vec::new();
    for w in get_weapons(&b.units[u]) {
        if spent.contains(&w) {
            continue;
        }
        if let Some(r) = b.units[u].items[w].weapon_range.clone() {
            if !crate::weapon_rules::is_ams(b, u, w) {
                out.push((w, r));
            }
        }
    }
    out
}

pub fn max_range(b: &mut Battle, u: UnitId) -> i64 {
    weapon_ranges(b, u).iter().map(|(_, r)| r.long).max().unwrap_or(0)
}

/// MegaMek's reading of a unit's longest range, for the Princess clone (MegaMek `ArtilleryReach.maxWeaponRange`, main
/// 3f9f2fd): every weapon `isReady` - not destroyed, not jammed - EMPTY LAUNCHERS INCLUDED (isReady does not look at ammo).
pub fn max_range_megamek(b: &mut Battle, u: UnitId) -> i64 {
    let jammed: HashSet<usize> = crate::fire_modes::jammed_ids(&b.units[u]).into_iter().collect();
    let mut longest = 0;
    for w in get_weapons(&b.units[u]) {
        if jammed.contains(&w) || crate::weapon_rules::is_ams(b, u, w) {
            continue;
        }
        if let Some(r) = &b.units[u].items[w].weapon_range {
            longest = longest.max(r.long);
        }
    }
    longest
}

fn bracket(distance: i64, r: &crate::equipment::WeaponRange) -> i64 {
    if distance <= r.short {
        0
    } else if distance <= r.medium {
        1
    } else if distance <= r.long {
        2
    } else {
        3
    }
}

/// How much of its life a unit that only closes in may stake on a sideslip, over the least it must.
const CLOSING_STAKE: f64 = 0.05;

/// _safest: the prepared states with the least hazard damage, and with no more than `CLOSING_STAKE` to lose in a sideslip (slips.rs).
fn safest<O: std::borrow::Borrow<Opt>>(b: &Battle, side: &Side, options: Vec<O>) -> Vec<O> {
    let options = if !side.notes.slips {
        options
    } else {
        let cost = |o: &Opt| side.slip_cost(o.mode, o.fc, &o.label, o.facing_compass, o.mp_spent);
        let most = options.iter().map(|o| cost(o.borrow())).fold(f64::INFINITY, f64::min) + CLOSING_STAKE * effective_hp(b, side.unit);
        options.into_iter().filter(|o| cost(o.borrow()) <= most).collect()
    };
    if options.is_empty() || !side.hazard_terrain {
        return options;
    }
    let hazard = |o: &Opt| round_n(side.spot_hazard(b, o.mode, o.fc, &o.label, Some(o.facing_compass), Some(o.mp_spent)), 6);
    let priced: Vec<(f64, O)> = options.into_iter().map(|o| (hazard(o.borrow()), o)).collect();
    let low = priced.iter().map(|(h, _)| *h).fold(f64::INFINITY, f64::min);
    priced.into_iter().filter(|(h, _)| *h == low).map(|(_, o)| o).collect()
}

/// closing_fallback: the option the mover closes the range with, or None.
pub fn closing_fallback(b: &mut Battle, mover: UnitId, other: UnitId, side: &Side, options: &[Opt], enemy_xy: (i64, i64), dealt_for: &dyn Fn(&Opt) -> f64, exclude_xy: Option<(i64, i64)>) -> Option<Opt> {
    // the weapons that can fire now (weapon_ranges): a spent launcher no longer sets the closing distance
    let ranges = weapon_ranges(b, mover);
    let mut longest: Option<&crate::equipment::WeaponRange> = None;
    for (_, r) in &ranges {
        if longest.is_none_or(|l| r.long > l.long) {
            longest = Some(r);
        }
    }
    let weapon = longest?.clone();
    let mover_xy = b.units[mover].hex.as_deref().map(|h| hex_geometry::parse_hex_label(h).unwrap());
    let initial_bracket = match mover_xy {
        Some(m) => bracket(hex_distance(m, enemy_xy), &weapon),
        None => 3,
    };
    let pool: Vec<&Opt> = safest(b, side, options.iter().filter(|o| Some(o.hex_xy()) != exclude_xy).collect());
    if max_range(b, mover) < max_range(b, other) || initial_bracket == 3 {
        let mut best: Option<(&Opt, f64, i64)> = None;
        for &o in &pool {
            let br = bracket(hex_distance(o.hex_xy(), enemy_xy), &weapon);
            if br >= initial_bracket {
                continue;
            }
            let denom = initial_bracket - br;
            let score = dealt_for(o) / denom as f64;
            let better = match &best {
                None => true,
                Some((_, bs, bd)) => score > *bs || (score == *bs && denom > *bd),
            };
            if better {
                best = Some((o, score, denom));
            }
        }
        return best.map(|(o, _, _)| o.clone());
    }
    // Case B2: already in range, so LOS is the problem.
    let other_prone = b.units[other].prone;
    // the hex nearest the mover, at this range or longer, that sees the enemy (the board's first of equals). Its line is traced only when it is nearer
    // than the best so far: the farther ones cannot win whatever they see (speed, 2026-12-22: every hex's line was asked for, 4% of a battle)
    let mut seed: Option<((i64, i64), i64)> = None;
    let (own, theirs) = (plain_height(b, mover, false), plain_height(b, other, other_prone));
    for (label, hex) in &b.board.hexes {
        if hex.impassable {
            continue;
        }
        let cell = hex_geometry::parse_hex_label(label).unwrap();
        if Some(cell) == mover_xy {
            continue;
        }
        let dist = hex_distance(cell, mover_xy.unwrap());
        if seed.is_some_and(|(_, sd)| dist >= sd) || bracket(hex_distance(cell, enemy_xy), &weapon) < initial_bracket {
            continue;
        }
        if crate::move_eval::pair_info(b, cell, enemy_xy, own, theirs).is_some_and(|p| p.los.los) {
            seed = Some((cell, dist));
        }
    }
    let (seed_xy, _) = seed?;
    let mut best: Option<(&Opt, i64)> = None;
    for &o in &pool {
        if bracket(hex_distance(o.hex_xy(), enemy_xy), &weapon) < initial_bracket {
            continue;
        }
        let dist = hex_distance(o.hex_xy(), seed_xy);
        if best.as_ref().is_none_or(|(_, bd)| dist < *bd) {
            best = Some((o, dist));
        }
    }
    best.map(|(o, _)| o.clone())
}

// =============================================================================================================
// searches
// =============================================================================================================
pub fn own_search(b: &Battle, u: UnitId) -> String {
    b.units[u].move_search.clone().unwrap_or_else(|| b.cfg.s("MOVEMENT_SEARCH").to_string())
}

pub fn assumed_enemy_search(b: &Battle, u: UnitId) -> String {
    b.units[u].assumes_enemy_search.clone().unwrap_or_else(|| b.cfg.s("MOVEMENT_ASSUMED_ENEMY_SEARCH").to_string())
}

/// The places in the hex beside `h`: the hex, and with CORE_BUILDINGS the inside of a building there.
fn places(b: &Battle, h: (i64, i64), d: (i64, i64)) -> Vec<(i64, i64)> {
    let g = hex_geometry::ground(h);
    let n = (g.0 + d.0, g.1 + d.1);
    if b.board.interiors && b.board.info_xy(n.0, n.1).is_some_and(|i| i.bld.is_some()) { vec![n, hex_geometry::inside(n)] } else { vec![n] }
}

/// The owner's "guess and follow": the rows of a search over the reachable HEXES instead of every state.
#[allow(clippy::too_many_arguments)]
pub fn grid_search<R>(b: &mut Battle, prepared: &[Opt], score_hex: &mut dyn FnMut(&mut Battle, &[Opt]) -> Vec<(f64, R)>, start_xy: (i64, i64), starts: usize, target_xy: Option<(i64, i64)>) -> Vec<(f64, R)> {
    let mut by_hex: IndexMap<(i64, i64), Vec<Opt>> = IndexMap::default();
    for c in prepared {
        by_hex.entry(c.hex_xy()).or_default().push(c.clone());
    }
    let mut hex_best: IndexMap<(i64, i64), f64> = IndexMap::default();
    let mut scored: Vec<(f64, R)> = Vec::new();
    let mut look = |b: &mut Battle, h: (i64, i64), hex_best: &mut IndexMap<(i64, i64), f64>, scored: &mut Vec<(f64, R)>| {
        if hex_best.contains_key(&h) || !by_hex.contains_key(&h) {
            return;
        }
        let rows = score_hex(b, &by_hex[&h]);
        let best = rows.iter().map(|r| round9(r.0)).fold(f64::NEG_INFINITY, f64::max);
        scored.extend(rows);
        hex_best.insert(h, best);
    };
    // the clockwise net ("2 hexes out, then 1 turning clockwise"); its mirror image (k = 5) was the retired
    // MOVEMENT_GRID_SPIN option (INTEGRATION__RETIRED_SWITCHES.md)
    let k: i64 = 3;
    let colour = |h: (i64, i64)| -> i64 {
        let h = hex_geometry::ground(h);
        let (q, r) = (h.0, (h.1 - h.0).div_euclid(2));
        (q + k * r).rem_euclid(7)
    };
    let net = colour(start_xy);
    let keys: Vec<(i64, i64)> = by_hex.keys().copied().collect();
    for h in &keys {
        if colour(*h) == net {
            look(b, *h, &mut hex_best, &mut scored);
        }
    }
    look(b, start_xy, &mut hex_best, &mut scored);
    if let Some(t) = target_xy {
        for (dx, dy) in hex_geometry::FACING_DELTAS.iter() {
            for n in places(b, t, (*dx, *dy)) {
                look(b, n, &mut hex_best, &mut scored);
            }
        }
    }
    if hex_best.is_empty() && !by_hex.is_empty() {
        look(b, *by_hex.keys().next().unwrap(), &mut hex_best, &mut scored);
    }
    let mut order: Vec<(i64, i64)> = hex_best.keys().copied().collect();
    order.sort_by(|x, y| crate::fcmp::fcmp(-hex_best[x], -hex_best[y]));
    for mut h in order.into_iter().take(starts) {
        loop {
            let nbrs: Vec<(i64, i64)> = hex_geometry::FACING_DELTAS.iter().flat_map(|d| places(b, h, *d)).collect();
            for n in &nbrs {
                look(b, *n, &mut hex_best, &mut scored);
            }
            let mut nxt: Option<(i64, i64)> = None;
            for n in &nbrs {
                if let Some(v) = hex_best.get(n) {
                    if nxt.is_none_or(|m| *v > hex_best[&m]) {
                        nxt = Some(*n);
                    }
                }
            }
            match nxt {
                Some(n) if hex_best[&n] > hex_best[&h] => h = n,
                _ => break,
            }
        }
    }
    scored
}

// =============================================================================================================
// the "simple short list"
// =============================================================================================================
fn damage_drops(b: &mut Battle, u: UnitId, count: usize) -> HashSet<i64> {
    let pre_tn = b.cfg.i("MOVEMENT_SHORT_LIST_PRE_TN");
    let weapons = get_weapons(&b.units[u]);
    let mut max_distance = 0;
    for &w in &weapons {
        if let Some(r) = &b.units[u].items[w].weapon_range {
            max_distance = max_distance.max(r.long);
        }
    }
    let mut by_distance: IndexMap<i64, f64> = IndexMap::default();
    for &w in &weapons {
        for d in 0..=max_distance {
            if let Some(v) = crate::attack_resolution::table_value(b, u, w, d, pre_tn) {
                *by_distance.entry(d).or_insert(0.0) += v;
            }
        }
    }
    if by_distance.is_empty() {
        return HashSet::default();
    }
    let top = *by_distance.keys().max().unwrap();
    let mut drops: Vec<(f64, i64)> = (1..=top).map(|d| (by_distance.get(&d).copied().unwrap_or(0.0) - by_distance.get(&(d + 1)).copied().unwrap_or(0.0), d)).collect();
    drops.sort_by(|x, y| crate::fcmp::fcmp(y.0, x.0).then(y.1.cmp(&x.1)));
    drops.into_iter().take(count).filter(|(drop, _)| *drop > 0.0).map(|(_, d)| d).collect()
}

fn short_list_distances(b: &mut Battle, replier: UnitId, first_mover: UnitId) -> HashSet<i64> {
    let count = b.cfg.i("MOVEMENT_SHORT_LIST_DROPS") as usize;
    let mut out: HashSet<i64> = HashSet::default();
    out.insert(1);
    out.extend(damage_drops(b, replier, count));
    out.extend(damage_drops(b, first_mover, count).into_iter().map(|d| d + 1));
    out
}

fn own_short_list(b: &mut Battle, mover: UnitId, other: UnitId, prepared: &[Opt], enemy_xy: (i64, i64)) -> Vec<Opt> {
    let distances = short_list_distances(b, mover, other);
    let my_hex = b.units[mover].hex.clone();
    let mut best: IndexMap<(Label, &'static str), ((i64, i64, i64), Opt)> = IndexMap::default();
    for o in prepared {
        if Some(&*o.label) != my_hex.as_deref() && !distances.contains(&hex_distance(o.hex_xy(), enemy_xy)) {
            continue;
        }
        let want = if o.hex_xy() != enemy_xy { crate::combat::direction_facing(o.hex_xy(), enemy_xy).unwrap() } else { o.facing };
        let turn = (o.facing - want).rem_euclid(6).min((want - o.facing).rem_euclid(6));
        let rank = (o.fc, -o.mp_spent, -turn);
        let k = (o.label.clone(), o.mode);
        if !best.contains_key(&k) || rank > best[&k].0 {
            best.insert(k, (rank, o.clone()));
        }
    }
    let kept: Vec<Opt> = best.into_values().map(|(_, o)| o).collect();
    if kept.is_empty() { prepared.to_vec() } else { kept }
}

pub fn search_start(b: &Battle, mover: UnitId, prepared: &[Opt]) -> (i64, i64) {
    match &b.units[mover].hex {
        Some(h) if !h.is_empty() => hex_geometry::parse_hex_label(h).unwrap(),
        _ => prepared[0].hex_xy(),
    }
}

/// One look-ahead's cache for the short-list reply model (_SHORT_LIST): rebuilt for each look-ahead.
#[derive(Default)]
struct ShortListCache {
    best: Vec<Opt>,
    turned: HashMap<(Label, &'static str, i64), Opt>,
    distances: HashSet<i64>,
    built: bool,
}

/// short_list_states: the reply states the first mover looks at when it ends at state c.
fn short_list_states(b: &mut Battle, cache: &mut ShortListCache, c: &Opt, prepared2: &[Opt], other: UnitId, first_mover: UnitId, them: &Side, psr: &mut HashMap<StateNo, f64>) -> Vec<Opt> {
    if !cache.built {
        let mut best: IndexMap<(Label, &'static str), Opt> = IndexMap::default();
        for o in prepared2 {
            let k = (o.label.clone(), o.mode);
            if !best.contains_key(&k) || (o.fc, -o.mp_spent) > (best[&k].fc, -best[&k].mp_spent) {
                best.insert(k, o.clone());
            }
        }
        cache.best = best.into_values().collect();
        cache.turned.clear();
        cache.distances = short_list_distances(b, other, first_mover);
        cache.built = true;
    }
    let other_hex = b.units[other].hex.clone();
    let mut states = Vec::new();
    for o in cache.best.clone() {
        if o.hex_xy() == c.hex_xy() {
            continue;
        }
        if Some(&*o.label) != other_hex.as_deref() && !cache.distances.contains(&hex_distance(o.hex_xy(), c.hex_xy())) {
            continue;
        }
        let facing = crate::combat::direction_facing(o.hex_xy(), c.hex_xy()).unwrap();
        let key = (o.label.clone(), o.mode, facing);
        let state = match cache.turned.get(&key) {
            Some(s) => s.clone(),
            None => {
                let s = move_options::turned_option(&o, facing);
                cache.turned.insert(key, s.clone());
                psr.insert(s.key5(), them.psr_for_opt(b, &s));
                s
            }
        };
        states.push(state);
    }
    states
}

// =============================================================================================================
// the choice
// =============================================================================================================
type PsrMap = HashMap<StateNo, f64>;

pub fn psr_by_state(b: &Battle, side: &Side, prepared: &[Opt]) -> PsrMap {
    prepared.iter().map(|o| (o.key5(), side.psr_for_opt(b, o))).collect()
}

/// _opponent_options: the reachable states a modeled second mover could end in. Fills `them.notes`.
pub fn opponent_options(b: &mut Battle, other: UnitId, them: &mut Side) -> Vec<StateKey> {
    let (x, y, facing) = hex_geometry::state_from_label(b.units[other].hex.as_deref().unwrap(), &b.units[other].facing).unwrap();
    if is_immobile(&b.units[other]) || matches!(b.units[other].stuck, Some(Some(_))) {
        return vec![(x, y, facing, 0, "Stand Still", 0)];
    }
    if b.units[other].prone {
        let tries = crate::piloting_rolls::can_stand(&b.units[other]) && b.units[other].pilot_hits < 5 && compute_running_mp(&b.units[other]) > 0;
        return vec![(x, y, facing, 0, if tries { "Run" } else { "Stand Still" }, 0)];
    }
    let mult = crate::equipment_systems::boost_multiplier(b, other, true);
    let saved = b.units[other].run_mp_multiplier;
    b.units[other].run_mp_multiplier = mult;
    let (opts, notes) = move_options::possible_ends(b, other);
    b.units[other].run_mp_multiplier = saved;
    them.notes = notes;
    opts
}

/// The best candidate of a set of scored rows, ties to the nearer state (first seen otherwise): the modeled reply.
struct ReplyCtx {
    ev2: MoveEvaluator,
    prepared2: Vec<Opt>,
    index2: Option<move_attacks::MoverIndex>,
    reply_psr: PsrMap,
    cache: ShortListCache,
}

#[allow(clippy::too_many_arguments)]
fn modeled_reply(b: &mut Battle, c: &Opt, rc: &mut ReplyCtx, them: &mut Side, me: &Side, mover: UnitId, other: UnitId, terrain_xy: (i64, i64)) -> Option<Candidate> {
    // `me` is the first mover, `them` the second: here the second mover is the one choosing.
    let assumed = assumed_enemy_search(b, mover);
    let other_flag = b.units[other].prone || is_immobile(&b.units[other]);
    let rows: Vec<(f64, Candidate)>;
    {
        let reply_rows = |b: &mut Battle, ev2: &mut MoveEvaluator, them: &Side, me: &Side, states: &[Opt], psr: &PsrMap| -> Vec<(f64, Candidate)> {
            let mut rows = Vec::new();
            for cand in ev2.evaluate(b, &c.label, c.facing_compass, c.fc, c.mode, c.mp_spent, states, true) {
                let p = psr[&cand.key5()];
                rows.push((them.obj(cand.dealt, cand.received, me.exp(cand.side_on_defender), them.exp(cand.side_on_mover), p), cand));
            }
            rows
        };
        // rc's option list and PSR table are lent out for the call and put back (no copies: this runs once for every
        // spot the first mover considers)
        if assumed == "short_list" && !rc.prepared2.is_empty() && !other_flag {
            let prepared2 = std::mem::take(&mut rc.prepared2);
            let mut psr = std::mem::take(&mut rc.reply_psr);
            let states = short_list_states(b, &mut rc.cache, c, &prepared2, other, mover, them, &mut psr);
            rows = reply_rows(b, &mut rc.ev2, them, me, &states, &psr);
            rc.prepared2 = prepared2;
            rc.reply_psr = psr;
        } else if assumed == "grid" && !rc.prepared2.is_empty() {
            let prepared2 = std::mem::take(&mut rc.prepared2);
            let start = hex_geometry::parse_hex_label(b.units[other].hex.as_deref().unwrap()).unwrap();
            let starts = SEARCH_STARTS;
            let psr = std::mem::take(&mut rc.reply_psr);
            {
                let ev2 = &mut rc.ev2;
                let them_ref: &Side = them;
                let mut f = |b: &mut Battle, states: &[Opt]| reply_rows(b, ev2, them_ref, me, states, &psr);
                rows = grid_search(b, &prepared2, &mut f, start, starts, Some(c.hex_xy()));
            }
            rc.prepared2 = prepared2;
            rc.reply_psr = psr;
        } else {
            let prepared2 = std::mem::take(&mut rc.prepared2);
            let psr = std::mem::take(&mut rc.reply_psr);
            rows = reply_rows(b, &mut rc.ev2, them, me, &prepared2, &psr);
            rc.prepared2 = prepared2;
            rc.reply_psr = psr;
        }
    }
    let (scores, cands): (Vec<f64>, Vec<Candidate>) = rows.into_iter().unzip();
    let mut best_score: Option<f64> = None;
    let mut best: Option<&Candidate> = None;
    let mut any_damage = false;
    for (score, cand) in scores.iter().zip(&cands) {
        if cand.dealt > 0.0 {
            any_damage = true;
        }
        let key = round9(*score);
        if best.is_none() || key > best_score.unwrap() {
            best_score = Some(key);
            best = Some(cand);
        } else if key == best_score.unwrap() && cand.distance < best.unwrap().distance {
            best = Some(cand);
        }
    }
    if rc.index2.is_some() {
        // The first mover has finished moving at c, so the second may charge or DFA it.
        let pose = move_attacks::pose_at(b, &c.label, c.facing_compass, c.fc, c.mode, Some(other_target(&rc.ev2)));
        let target_args = (c.label.to_string(), c.facing_compass.to_string(), c.fc, c.mode.to_string(), c.mp_spent);
        let me_exp = me.exposure;
        let special = move_attacks::scored_options(b, other, rc.ev2.defender, &pose, rc.index2.as_ref().unwrap(), &mut rc.ev2, &them.exposure, &me_exp, &|bb: &Battle, mode: &str, fc: i64, hex: &str, facing: &str, mp: i64| them.psr_cost(bb, mode, fc, hex, facing, mp), BestMode::Lazy(&cands, me_exp), &target_args, &|d: f64, r: f64, dm: f64, rm: f64, e: f64| them.obj(d, r, dm, rm, e), &["charge", "dfa"]);
        if let Some(first) = special.into_iter().next() {
            if !any_damage || round9(first.0) > best_score.unwrap() {
                return Some(first.1);
            }
        }
    }
    if any_damage {
        return best.cloned();
    }
    // Nothing deals damage from here: the second mover would fall back to closing.
    let prepared2 = rc.prepared2.clone();
    let fb = closing_fallback(b, other, rc.ev2.defender, them, &prepared2, terrain_xy, &|_| 0.0, Some(terrain_xy));
    let fb = match fb {
        Some(f) => f,
        None => {
            let pool: Vec<Opt> = prepared2.iter().filter(|o| o.hex_xy() != terrain_xy).cloned().collect();
            if pool.is_empty() {
                return None;
            }
            nearest_to(b, &pool, terrain_xy, None).clone()
        }
    };
    // (the last one, where two rows share a state)
    let mut hit = cands.iter().rev().find(|c| c.hex == fb.label && c.facing == fb.facing_compass && c.mode == fb.mode && c.fc == fb.fc).cloned();
    if hit.is_none() && cands.len() < rc.prepared2.len() {
        // A grid search didn't look at the fallback's spot: score it now (None without LOS, as before).
        hit = rc.ev2.evaluate(b, &c.label, c.facing_compass, c.fc, c.mode, c.mp_spent, std::slice::from_ref(&fb), true).into_iter().next();
    }
    hit
}

fn other_target(ev: &MoveEvaluator) -> UnitId {
    ev.defender
}

pub use move_attacks::BestMode;

/// The result of choosing: the pick and its one-line note.
pub struct Choice {
    pub pick: Option<Pick>,
    pub note: String,
}

fn pick_text(p: &Opt) -> Pick {
    p.pick()
}

fn fallback_pick(b: &mut Battle, mover: UnitId, other: UnitId, me: &Side, prepared: &[Opt], enemy_xy: (i64, i64), dealt_for: &dyn Fn(&Opt) -> f64, why: &str, ties: &mut Ties) -> (Pick, String) {
    let fb = closing_fallback(b, mover, other, me, prepared, enemy_xy, dealt_for, None);
    if let Some(f) = fb {
        return (pick_text(&f), format!("{} - closing fallback", why));
    }
    let pool = safest(b, me, prepared.to_vec());
    let o = nearest_to(b, &pool, enemy_xy, Some(ties)).clone();
    (pick_text(&o), format!("{} - closing fallback found nothing; nearest reachable spot to the enemy", why))
}

/// The score rows of the first mover: (score, state, (dealt, received, dm, rm, extras, reply)).
type Payload = (f64, f64, f64, f64, f64, Option<Candidate>);

fn best_by_score<R: Clone>(b: &mut Battle, scored: &[(f64, Opt, R)], enemy_xy: (i64, i64), ties: &mut Ties) -> (Opt, R) {
    let top = scored.iter().map(|(s, _, _)| round9(*s)).fold(f64::NEG_INFINITY, f64::max);
    let tied: Vec<&(f64, Opt, R)> = scored.iter().filter(|(s, _, _)| round9(*s) == top).collect();
    let nearest = tied.iter().map(|t| hex_distance(t.1.hex_xy(), enemy_xy)).min().unwrap();
    let tied: Vec<&(f64, Opt, R)> = tied.into_iter().filter(|t| hex_distance(t.1.hex_xy(), enemy_xy) == nearest).collect();
    let i = if tied.len() > 1 {
        let pool: Vec<&Opt> = tied.iter().map(|t| &t.1).collect();
        ties.pick(b, &pool)
    } else {
        0
    };
    (tied[i].1.clone(), tied[i].2.clone())
}

fn spots_text(checked: usize, total: usize) -> String {
    if checked == total { format!("{} spots", total) } else { format!("{} of {} spots (grid search)", checked, total) }
}

/// choose: the mover's end-of-movement state - (pick, note).
#[allow(clippy::too_many_arguments)]
pub fn choose(b: &mut Battle, mover: UnitId, other: UnitId, moves_first: bool, standup_mp: Option<i64>, entry_edge: Option<&[String]>, ties: &mut Ties) -> (Option<Pick>, String) {
    let (pick, note, score, ctx) = choose_normal(b, mover, other, moves_first, standup_mp, entry_edge, ties);
    if let Some(mut ctx) = ctx {
        if entry_edge.is_none() && move_attacks::can_be_attacked(b, other, !moves_first) {
            if let Some(special) = movement_attack_pick(b, mover, other, standup_mp, score, &mut ctx) {
                return special;
            }
        }
    }
    (pick, note)
}

/// What a normal pick leaves for the charge decision: (ev1, me, them, static candidates).
pub struct NormalCtx {
    ev1: MoveEvaluator,
    me: Side,
    them: Side,
    static_cands: Vec<Candidate>,
}

fn movement_attack_pick(b: &mut Battle, mover: UnitId, other: UnitId, standup_mp: Option<i64>, normal_score: Option<f64>, ctx: &mut NormalCtx) -> Option<(Option<Pick>, String)> {
    let mut index = move_attacks::MoverIndex::new(b, mover, standup_mp, &mut ctx.me.notes);
    let pose = move_attacks::pose_of(b, other);
    let target_args = (b.units[other].hex.clone().unwrap(), b.units[other].facing.clone(), b.units[other].move_fc, b.units[other].move_mode.clone(), b.units[other].mp_spent);
    let me = &ctx.me;
    let them = &ctx.them;
    let static_cands = ctx.static_cands.clone();
    let options = move_attacks::scored_options(b, mover, other, &pose, &index, &mut ctx.ev1, &me.exposure, &them.exposure, &|bb: &Battle, mode: &str, fc: i64, hex: &str, facing: &str, mp: i64| me.psr_cost(bb, mode, fc, hex, facing, mp), BestMode::Lazy(&static_cands, them.exposure), &target_args, &|d: f64, r: f64, dm: f64, rm: f64, e: f64| me.obj(d, r, dm, rm, e), &["charge", "dfa"]);
    index.release();
    if options.is_empty() {
        return None;
    }
    let (score, cand, state, what) = options[0].clone();
    if let Some(ns) = normal_score {
        if score <= ns {
            return None;
        }
    }
    let beats = match normal_score {
        None => "nothing".to_string(),
        Some(ns) => Fx(ns, 3).to_string(),
    };
    let other_name = b.units[other].side_name.clone().unwrap_or_default();
    let psr = me.psr_for_pick(b, &state);
    let note = if !matches!(me.objective, Objective::Ratio { .. }) {
        format!("{} on {}: {} beats {}", what, other_name, me.note(cand.dealt, cand.received, them.exp(cand.side_on_defender), me.exp(cand.side_on_mover), psr, "incl. self-damage"), beats)
    } else {
        format!("{} on {}: score {} = dealt {} x{} / (received {} incl. self-damage x{} + PSR {}) beats {}", what, other_name, Fx(score, 3), Fx(cand.dealt, 2), Fx(them.exp(cand.side_on_defender), 2), Fx(cand.received, 2), Fx(me.exp(cand.side_on_mover), 2), Fx(psr, 2), beats)
    };
    Some((Some(state), note))
}

#[allow(clippy::too_many_arguments)]
fn choose_normal(b: &mut Battle, mover: UnitId, other: UnitId, moves_first: bool, standup_mp: Option<i64>, entry_edge: Option<&[String]>, ties: &mut Ties) -> (Option<Pick>, String, Option<f64>, Option<NormalCtx>) {
    let mut me = Side::new(b, mover, standup_mp.is_none());
    let exclude = move_options::occupied_hexes(b, mover, other);
    let (options, notes) = move_options::reduced_options(b, mover, &exclude, standup_mp, entry_edge);
    me.notes = notes;

    if b.units[other].hex.is_none() {
        // The enemy hasn't entered the board: nothing to shoot or to model. Head for its home edge.
        let edge_row = b.units[other].home_edge_row.clone().filter(|r| !r.is_empty()).or_else(|| b.units[other].home_edge.clone()).unwrap();
        let enemy_label = edge_row[edge_row.len() / 2].clone();
        let enemy_xy = hex_geometry::parse_hex_label(&enemy_label).unwrap();
        let prepared = move_options::prepare_options(b, mover, &options);
        if prepared.is_empty() {
            return (None, "no reachable spot".into(), None, None);
        }
        let fb = closing_fallback(b, mover, other, &me, &prepared, enemy_xy, &|_| 0.0, None);
        let pick = match &fb {
            Some(f) => f.clone(),
            None => nearest_to(b, &prepared, enemy_xy, Some(ties)).clone(),
        };
        return (Some(pick.pick()), format!("no enemy on the board yet - heads for its home edge near {}{}", enemy_label, if fb.is_some() { " (closing fallback)" } else { "" }), None, None);
    }

    let mut them = Side::new(b, other, true);
    link(b, &mut me, &mut them);
    // Legate's view of the enemies other than `other` (duel / Princess / Legate off / no plan: None)
    let mut lx = crate::legate::Extras::for_pick(b, mover, other, &me);
    if let Some(l) = &lx {
        me.objective = l.objective(b, other);
    }
    let enemy_label = b.units[other].hex.clone().unwrap();
    let enemy_xy = hex_geometry::parse_hex_label(&enemy_label).unwrap();
    let mut ev1 = MoveEvaluator::new(b, mover, other);
    let prepared1 = ev1.prepare(b, &options);
    if prepared1.is_empty() {
        return (None, "no reachable spot".into(), None, None);
    }
    let mut prepared_by_key: HashMap<StateNo, usize> = HashMap::default();
    for (i, o) in prepared1.iter().enumerate() {
        prepared_by_key.insert(o.key4(), i);
    }
    let (o_facing, o_fc, o_mode, o_mp) = (b.units[other].facing.clone(), b.units[other].move_fc, b.units[other].move_mode.clone(), b.units[other].mp_spent);
    let own = own_search(b, mover);
    let starts = SEARCH_STARTS;
    let static_cands: Vec<Candidate>;
    {
        let static_rows = |b: &mut Battle, states: &[Opt], ev1: &mut MoveEvaluator, me: &Side, them: &Side| -> Vec<(f64, Candidate)> {
            ev1.evaluate(b, &enemy_label, &o_facing, o_fc, &o_mode, o_mp, states, true).into_iter().map(|cand| (me.obj(cand.dealt, cand.received, them.exp(cand.side_on_defender), me.exp(cand.side_on_mover), me.psr_for_cand(b, &cand)), cand)).collect()
        };
        if !moves_first && own == "short_list" {
            let states = own_short_list(b, mover, other, &prepared1, enemy_xy);
            static_cands = ev1.evaluate(b, &enemy_label, &o_facing, o_fc, &o_mode, o_mp, &states, true);
        } else if !moves_first && own == "grid" {
            let start = search_start(b, mover, &prepared1);
            let (mem, tem) = (&me, &them);
            let ev = &mut ev1;
            let mut f = |b: &mut Battle, s: &[Opt]| static_rows(b, s, ev, mem, tem);
            static_cands = grid_search(b, &prepared1, &mut f, start, starts, Some(enemy_xy)).into_iter().map(|(_, c)| c).collect();
        } else {
            static_cands = ev1.evaluate(b, &enemy_label, &o_facing, o_fc, &o_mode, o_mp, &prepared1, true);
        }
    }
    let static_dealt: HashMap<StateNo, f64> = static_cands.iter().map(|c| (c.key4(), c.dealt)).collect();
    let dealt_for = move |o: &Opt| static_dealt.get(&o.key4()).copied().unwrap_or(0.0);

    let two_ply = moves_first && b.cfg.b("MOVEMENT_TWO_PLY");
    let other_name = b.units[other].side_name.clone().unwrap_or_default();

    if !two_ply {
        let mut scored: Vec<(f64, Opt, Candidate)> = Vec::new();
        for cand in &static_cands {
            let o = prepared1[prepared_by_key[&cand.key4()]].clone();
            let (dm, rm) = (them.exp(cand.side_on_defender), me.exp(cand.side_on_mover));
            let mut c2 = cand.clone();
            if let Some(l) = lx.as_mut() {
                // the other enemies' damage folded into each candidate, so every later use of it agrees
                let (d, r, _, _) = l.adjust(b, &o, cand.dealt, cand.received, dm, rm);
                c2.dealt = d / dm;
                c2.received = r / rm;
            }
            let psr = me.psr_for_cand(b, &c2);
            scored.push((me.obj(c2.dealt, c2.received, dm, rm, psr), o, c2));
        }
        if !scored.is_empty() && scored.iter().any(|(_, _, c)| c.dealt > 0.0) {
            let (o, cand) = best_by_score(b, &scored, enemy_xy, ties);
            let psr = me.psr_for_cand(b, &cand);
            let score = me.obj(cand.dealt, cand.received, them.exp(cand.side_on_defender), me.exp(cand.side_on_mover), psr);
            let note = me.note(cand.dealt, cand.received, them.exp(cand.side_on_defender), me.exp(cand.side_on_mover), psr, &format!("enemy held at {}; {} spots with LOS", enemy_label, scored.len()));
            let ctx = NormalCtx { ev1, me, them, static_cands };
            return (Some(o.pick()), note, Some(score), Some(ctx));
        }
        let (p, n) = fallback_pick(b, mover, other, &me, &prepared1, enemy_xy, &dealt_for, "no spot deals damage", ties);
        let ctx = NormalCtx { ev1, me, them, static_cands };
        return (Some(p), n, None, Some(ctx));
    }

    // --- two-ply: score every spot by the second mover's modeled reply ---
    let ev2 = MoveEvaluator::new(b, other, mover);
    let opp = opponent_options(b, other, &mut them);
    let prepared2 = ev2.prepare(b, &opp);
    let mut index2 = None;
    if !(b.units[other].prone || is_immobile(&b.units[other])) {
        index2 = Some(move_attacks::MoverIndex::new(b, other, None, &mut them.notes));
    }
    let reply_psr = psr_by_state(b, &them, &prepared2);
    let mut rc = ReplyCtx { ev2, prepared2, index2, reply_psr, cache: ShortListCache::default() };
    let n_replies = rc.prepared2.len();
    let own_s = own.as_str();
    let scored: Vec<(f64, Opt, Payload)>;
    {
        let mut score_spot = |b: &mut Battle, c: &Opt, me: &Side, them: &mut Side, rc: &mut ReplyCtx| -> (f64, Opt, Payload) {
            let reply = modeled_reply(b, c, rc, them, me, mover, other, c.hex_xy());
            let (dealt, received, dealt_mult, received_mult);
            match &reply {
                None => {
                    dealt = 0.0;
                    received = 0.0;
                    dealt_mult = 1.0;
                    received_mult = 1.0;
                }
                Some(r) => {
                    dealt = r.received;
                    received = r.dealt;
                    dealt_mult = them.exp(r.side_on_mover);
                    received_mult = me.exp(r.side_on_defender);
                }
            }
            let psr = me.psr_for_opt(b, c);
            let (mut dealt, mut received, mut dealt_mult, mut received_mult) = (dealt, received, dealt_mult, received_mult);
            if let Some(l) = lx.as_mut() {
                let (d, r, dm, rm) = l.adjust(b, c, dealt, received, dealt_mult, received_mult);
                dealt = d;
                received = r;
                dealt_mult = dm;
                received_mult = rm;
            }
            (me.obj(dealt, received, dealt_mult, received_mult, psr), c.clone(), (dealt, received, dealt_mult, received_mult, psr, reply))
        };
        if own_s == "short_list" {
            let states = own_short_list(b, mover, other, &prepared1, enemy_xy);
            scored = states.iter().map(|c| score_spot(b, c, &me, &mut them, &mut rc)).collect();
        } else if own_s == "grid" {
            let start = search_start(b, mover, &prepared1);
            let mut f = |b: &mut Battle, group: &[Opt]| group.iter().map(|c| score_spot(b, c, &me, &mut them, &mut rc)).map(|(s, o, p)| (s, (o, p))).collect::<Vec<_>>();
            scored = grid_search(b, &prepared1, &mut f, start, starts, None).into_iter().map(|(s, (o, p))| (s, o, p)).collect();
        } else {
            scored = prepared1.iter().map(|c| score_spot(b, c, &me, &mut them, &mut rc)).collect();
        }
    }
    let any_dealt = scored.iter().any(|(_, _, p)| p.0 > 0.0);
    if any_dealt {
        let (o, (dealt, received, dm, rm, extras, reply)) = best_by_score(b, &scored, enemy_xy, ties);
        let reply_txt = match &reply {
            Some(r) => format!("; modeled reply {} -> {} {} {}{}", other_name, r.hex, r.facing, r.mode, if r.attack.is_empty() { String::new() } else { format!(" ({})", r.attack.to_uppercase()) }),
            None => "; modeled reply: none with LOS".to_string(),
        };
        let reply_search = match assumed_enemy_search(b, mover).as_str() {
            "grid" => " (grid search)",
            "short_list" => " (short list)",
            _ => "",
        };
        let how = format!("two-ply, {} x {} replies{}{}", spots_text(scored.len(), prepared1.len()), n_replies, reply_search, reply_txt);
        let note = me.note(dealt, received, dm, rm, extras, &how);
        let score = me.obj(dealt, received, dm, rm, extras);
        let ctx = NormalCtx { ev1, me, them, static_cands };
        return (Some(o.pick()), note, Some(score), Some(ctx));
    }
    let (p, n) = fallback_pick(b, mover, other, &me, &prepared1, enemy_xy, &dealt_for, &format!("no spot deals damage even before the reply (two-ply, {} spots)", prepared1.len()), ties);
    let ctx = NormalCtx { ev1, me, them, static_cands };
    (Some(p), n, None, Some(ctx))
}

/// The height the "move toward a line of sight" search uses: a normal 'Mech's for every 'Mech (as it always has), a vehicle's own.
fn plain_height(b: &Battle, u: UnitId, prone: bool) -> crate::los::Height {
    if crate::convert::driven(&b.units[u]) { b.units[u].height() } else { crate::los::mech_height(prone, false) }
}
