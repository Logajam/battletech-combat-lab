// Translated from INTEGRATION__ranged_combat.py: MoveEvaluator (what a mover's end states are worth against a defender
// pinned at any hex), the heat-limited scorer it uses, and _with_physical. The Python's FireTable / scorer sharing and
// speed memos are caches of pure functions: here one memo per side stands in for them.
use crate::move_options::Label;
use crate::state_key::{bits, state_no, word, StateNo};
use crate::fasthash::{HashMap, HashSet};
use std::rc::Rc;

use crate::arcs::{self, ArcKey};
use crate::attack_resolution::{self as ar, Adjuster};
use crate::battle::{Battle, UnitId};
use crate::damage_resolution::get_weapons;
use crate::equipment::ItemId;
use crate::fire_modes::{self, Planner};
use crate::hex_geometry;
use crate::los::{self, hex_distance, Height};
use crate::mech_state::*;
use crate::move_options::Opt;
use crate::physical::{self, PhysOption, PhysPlanner, Reach, Worth};
use crate::water;

pub const IMMOBILE_TMM: i64 = -4;
const PRE_TN_MIN: i64 = crate::weapon_selection::PRE_TN_MIN;
const PRE_TN_MAX: i64 = crate::weapon_selection::PRE_TN_MAX;

/// One (hex, facing, mode) state a mover could reach, with expected damage in both directions (MovementCandidate).
#[derive(Clone, Debug)]
pub struct Candidate {
    pub hex: Label,
    pub facing: &'static str,
    pub mode: &'static str,
    pub fc: i64,
    pub mp_spent: i64,
    pub distance: i64,
    pub dealt: f64,
    pub received: f64,
    pub movement_heat: i64,
    pub side_on_defender: &'static str,
    pub side_on_mover: &'static str,
    pub attack: &'static str,
}

impl Candidate {
    /// The state it is for, whatever the MP spent (`Opt::key4`).
    pub fn key4(&self) -> StateNo {
        state_no(&self.hex, self.facing, self.mode, self.fc, 0)
    }
    /// The state it is for (`Opt::key5`).
    pub fn key5(&self) -> StateNo {
        state_no(&self.hex, self.facing, self.mode, self.fc, self.mp_spent)
    }
}

/// What water, or its own partial cover, does to one firing line: Dry = nothing; Blocked = no attack crosses the water line; Case = some weapons cannot fire.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Wet {
    Dry,
    Blocked,
    Case(usize),
}

impl Wet {
    fn number(self) -> u64 {
        match self {
            Wet::Dry => 0,
            Wet::Blocked => 1,
            Wet::Case(i) => i as u64 + 2,
        }
    }
}

struct WetCase {
    state: &'static str,
    blocked: Vec<ItemId>,
    bonus: i64,
}

/// keyed by the number of the unavailable-weapons list (`FireSide::lists`), not the list itself (code review E4)
type Memo = HashMap<(u64, u64), f64>;

/// (what is scored: a list of weapons or a class of arcs; distance, target number, movement heat, side struck, AMS count, water case, C3) as two numbers.
/// `water` is any number under 2^16 that settles the water case.
#[allow(clippy::too_many_arguments)]
#[inline]
fn fire_key(what: usize, distance: i64, pre_tn: i64, heat: i64, side: &str, ams_k: i64, water: u64, c3: C3, moving: i64) -> (u64, u64) {
    debug_assert!(what < 1 << 32 && water < 1 << 16 && (0..4).contains(&moving));
    let link = c3.map_or(0, |(d, jammed)| bits(d, 14) << 2 | (jammed as u64) << 1 | 1);
    ((what as u64) << 32 | bits(distance, 16) << 16 | bits(pre_tn, 8) << 8 | bits(ams_k, 8), (moving as u64) << 62 | bits(heat, 16) << 46 | word(side) << 32 | water << 16 | link)
}

/// C3 (p.198; c3.rs): the closest network partner's distance to the target and whether its link is degraded; None = no
/// network help (always None unless the evaluator was made `with_c3`).
type C3 = Option<(i64, bool)>;

/// scorer_getter + _make_heat_limited_scorer for one (firer, target) pair.
struct FireSide {
    who: UnitId,
    target: UnitId,
    base_adjust: Adjuster,
    blocked: HashSet<ItemId>,
    scale_on: bool,
    weapons: Vec<ItemId>,
    usable: Vec<ItemId>,
    /// STUB_MUNITION_POLICY is "random"
    random_munitions: bool,
    torpedoes: HashSet<ItemId>,
    dissipation: i64,
    other: i64,
    planners: HashMap<(i64, &'static str, C3), (Rc<Adjuster>, Planner<'static>)>,
    scales: HashMap<&'static str, HashMap<ItemId, f64>>,
    memo: Memo,
    /// (arc key, held weapons, water case) -> the number of its unavailable-weapons list. Found by a hash of the three, with no
    /// copies made, then checked in full (code review E4: the key, the held list and the answer were copied on every call)
    unavail: HashMap<u64, Vec<(ArcKey, Vec<ItemId>, Wet, u32)>>,
    /// the unavailable-weapons lists by content -> number, and by number (sorted)
    list_ids: HashMap<Vec<ItemId>, u32>,
    lists: Vec<Vec<ItemId>>,
    /// the same lists as sets, for the weapon choice
    list_sets: Vec<Rc<HashSet<ItemId>>>,
    /// (class of arc keys, water case, only the widest) -> the lists worth scoring for that class (`best`)
    class_lists: HashMap<(usize, Wet, bool), Rc<Vec<u32>>>,
}

/// True when every weapon of `a` is in `b` (both sorted).
fn within(a: &[ItemId], b: &[ItemId]) -> bool {
    a.len() <= b.len() && a.iter().all(|w| b.binary_search(w).is_ok())
}

/// A hash of (arc key, held weapons, water case) that does not depend on the order of the held set (`FireSide::unavail`).
fn unavail_hash(key: &ArcKey, held: &HashSet<ItemId>, wet: Wet) -> u64 {
    use std::hash::{Hash, Hasher};
    // Speed (2026-12-17 profile: SipHash here was 1.8% of a 4 v 4 Hydra battle, 3.6M calls): the engine's own FxHasher
    // (fasthash.rs). The value only picks a bucket whose entries are compared in full, so no result can change.
    let mut h = crate::fasthash::FxHasher::default();
    key.hash(&mut h);
    wet.hash(&mut h);
    let mut items: u64 = held.len() as u64;
    for &i in held {
        // splitmix64 of each id, summed: the same for any order
        let mut z = (i as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        items = items.wrapping_add(z ^ (z >> 31));
    }
    items.hash(&mut h);
    h.finish()
}

impl FireSide {
    fn new(b: &mut Battle, who: UnitId, target: UnitId, adjust: Adjuster, blocked: HashSet<ItemId>, scale_on: bool) -> FireSide {
        let weapons = get_weapons(&b.units[who]);
        let usable: Vec<ItemId> = weapons.iter().copied().filter(|w| !blocked.contains(w)).collect();
        let torpedoes: HashSet<ItemId> = usable.iter().copied().filter(|w| crate::weapon_rules::is_torpedo(&b.units[who], *w)).collect();
        let dissipation = compute_heat_dissipation(&b.units[who]);
        let other = crate::heat::other_heat(b, who);
        FireSide { who, target, base_adjust: adjust, blocked, scale_on, weapons, usable, random_munitions: b.cfg.s("STUB_MUNITION_POLICY") == "random", torpedoes, dissipation, other, planners: HashMap::default(), scales: HashMap::default(), memo: HashMap::default(), unavail: HashMap::default(), list_ids: HashMap::default(), lists: Vec::new(), list_sets: Vec::new(), class_lists: HashMap::default() }
    }

    /// scorer(key, held, ams_k, wet)(distance, pre_tn, move_heat, side) -> expected damage (worth) of the weapons the
    /// heat-limited choice would fire.
    #[allow(clippy::too_many_arguments)]
    fn score(&mut self, b: &mut Battle, cases: &[WetCase], key: &ArcKey, held: &HashSet<ItemId>, ams_k: i64, wet: Wet, distance: i64, pre_tn: i64, move_heat: i64, side: &'static str, c3: C3) -> f64 {
        let list_id = self.list_of(b, cases, key, held, wet);
        self.score_list(b, cases, list_id, ams_k, wet, distance, pre_tn, move_heat, side, c3)
    }

    /// The best `score` over a class's arc keys (`Classes`), nothing held; below everything when there are none.
    /// Speed (2026-12-22): keys that leave the same weapons out are scored once, and where the choice is Gladiator's own with no heat floor, a key that
    /// leaves out all another does and more is not scored: whatever it can fire the other can too, at the same prices, and the knapsack over more
    /// weapons is never worth less (each step takes the larger of two sums, and rounding keeps order). Not so for another bot's fire control, nor with
    /// a heat floor (which pads the choice), nor where a munition is drawn at random (the order of asking matters).
    #[allow(clippy::too_many_arguments)]
    fn best(&mut self, b: &mut Battle, cases: &[WetCase], cls: usize, keys: &[ArcKey], ams_k: i64, wet: Wet, distance: i64, pre_tn: i64, move_heat: i64, side: &'static str, c3: C3) -> f64 {
        let widest = b.fire_ctl.is_none() && b.units[self.who].min_heat <= 0 && !self.random_munitions;
        let lists = match self.class_lists.get(&(cls, wet, widest)) {
            Some(l) => l.clone(),
            None => {
                let mut ids: Vec<u32> = Vec::new();
                for key in keys {
                    let id = self.list_of(b, cases, key, &HashSet::default(), wet);
                    if !ids.contains(&id) {
                        ids.push(id);
                    }
                }
                if widest {
                    let all = ids.clone();
                    ids.retain(|i| !all.iter().any(|j| j != i && within(&self.lists[*j as usize], &self.lists[*i as usize])));
                }
                let ids = Rc::new(ids);
                self.class_lists.insert((cls, wet, widest), ids.clone());
                ids
            }
        };
        let mut best = f64::NEG_INFINITY;
        for id in lists.iter() {
            let v = self.score_list(b, cases, *id, ams_k, wet, distance, pre_tn, move_heat, side, c3);
            if v > best {
                best = v;
            }
        }
        if crate::fasthash::check_caches() {
            let every = keys.iter().map(|k| self.score(b, cases, k, &HashSet::default(), ams_k, wet, distance, pre_tn, move_heat, side, c3)).fold(f64::NEG_INFINITY, |m, v| if v > m { v } else { m });
            assert_eq!(best.to_bits(), every.to_bits(), "a skipped arc key scored more (unit {}, distance {}, number {})", self.who, distance, pre_tn);
        }
        best
    }

    /// `arc_unavailable`, by the weapon list and places read once (speed, 2026-12-22).
    fn out_of_arc(&self, b: &Battle, key: &ArcKey) -> HashSet<ItemId> {
        let m = &b.units[self.who];
        let got = arcs::unavailable(m, &self.weapons, &self.base_adjust.locs, key);
        if crate::fasthash::check_caches() {
            assert_eq!(got, ar::arc_unavailable(m, key), "a unit's weapons changed while its fire was being estimated (unit {})", self.who);
        }
        got
    }

    /// The number of the unavailable-weapons list of (arc key, held weapons, water case).
    fn list_of(&mut self, b: &Battle, cases: &[WetCase], key: &ArcKey, held: &HashSet<ItemId>, wet: Wet) -> u32 {
        let uh = unavail_hash(key, held, wet);
        let found = self.unavail.get(&uh).and_then(|bucket| bucket.iter().find(|(k, h, w, _)| *w == wet && k == key && h.len() == held.len() && h.iter().all(|i| held.contains(i))).map(|e| e.3));
        match found {
            Some(id) => id,
            None => {
                let mut set: HashSet<ItemId> = self.blocked.clone();
                set.extend(self.out_of_arc(b, key));
                set.extend(held.iter().copied());
                match wet {
                    Wet::Case(i) => set.extend(cases[i].blocked.iter().copied()),
                    _ => set.extend(self.torpedoes.iter().copied()),
                }
                let mut v: Vec<ItemId> = set.into_iter().collect();
                v.sort();
                let next = self.lists.len() as u32;
                let id = *self.list_ids.entry(v.clone()).or_insert(next);
                if id == next {
                    self.list_sets.push(Rc::new(v.iter().copied().collect()));
                    self.lists.push(v);
                }
                let mut held_sorted: Vec<ItemId> = held.iter().copied().collect();
                held_sorted.sort();
                self.unavail.entry(uh).or_default().push((key.clone(), held_sorted, wet, id));
                id
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn score_list(&mut self, b: &mut Battle, cases: &[WetCase], list_id: u32, ams_k: i64, wet: Wet, distance: i64, pre_tn: i64, move_heat: i64, side: &'static str, c3: C3) -> f64 {
        let (w_state, bonus) = match wet {
            Wet::Case(i) => (cases[i].state, cases[i].bonus),
            _ => (water::GROUND, 0),
        };
        // (the water state's heat bonus is packed beside the list's number)
        let mk = fire_key((bits(bonus, 8) << 24 | list_id as u64) as usize, distance, pre_tn, move_heat, side, ams_k, word(w_state), c3, crate::vehicle_fire::stabilizer_stamp(&b.units[self.who]));
        debug_assert!(list_id < 1 << 24);
        if let Some(v) = self.memo.get(&mk) {
            return *v;
        }
        // the planner of this (AMS count, water state)
        let pk = (ams_k, w_state, c3);
        if !self.planners.contains_key(&pk) {
            let mut adj = ar::with_range_adjuster(self.base_adjust.clone(), &b.units[self.who], w_state);
            if c3.is_some() {
                adj.c3 = c3;
            }
            let adj = Rc::new(adj);
            let share = fire_modes::ams_share(b, self.who, ams_k, &self.usable);
            let planner = Planner::new_shared(self.who, self.target, adj.clone(), share);
            self.planners.insert(pk, (adj, planner));
        }
        if self.scale_on && !self.scales.contains_key(side) {
            let weapons = get_weapons(&b.units[self.who]);
            let s: HashMap<ItemId, f64> = crate::structure_weight::multipliers(b, self.who, &weapons, self.target, side).into_iter().collect();
            self.scales.insert(side, s);
        }
        let scale = if self.scale_on { self.scales.get(side) } else { None };
        let (adj, planner) = self.planners.get_mut(&pk).unwrap();
        let adj: Rc<Adjuster> = adj.clone();
        let unavail_set = self.list_sets[list_id as usize].clone();
        let (min_heat, max_heat) = (b.units[self.who].min_heat, b.units[self.who].max_heat);
        let got = crate::weapon_selection::select_weapons_scaled(b, self.who, distance, pre_tn, min_heat, max_heat, self.dissipation + bonus, move_heat, self.other, Some(&*adj), &unavail_set, scale, Some(planner), Some(side)).1;
        self.memo.insert(mk, got);
        got
    }
}

/// The LOS facts of one line a -> t: (LOS result, entry hexside at t, distance, the arcs of a -> t).
#[derive(Clone, Copy, Debug)]
pub struct PairInfo {
    pub los: los::LOSResult,
    pub entry_dir: i64,
    pub distance: i64,
    pub arcs: [i64; 6],
    /// the target end has partial cover (Core p.66): its leg hits strike the cover (N8)
    pub cover: bool,
    /// the firing end has partial cover on this line: its leg weapons cannot fire (Core p.61)
    pub own_cover: bool,
}

pub fn pair_info(b: &Battle, a: (i64, i64), t: (i64, i64), ah: Height, th: Height) -> Option<PairInfo> {
    let _m = crate::memtag::scope("los_memo");
    // INTEGRATION__los_cache.pair_info: each line is traced once and remembered until the smoke changes (Battle::
    // board_changed empties the table). The Python keeps one table per height pair and empties only the standing /
    // standing one when smoke changes; this empties them all (RUST_PORT "Found on the way" 7).
    let key = (a, t, ah, th);
    if let Some(hit) = b.los_memo.borrow().get(&key) {
        return *hit;
    }
    // two generations (stress test CR-STRESS-1, 2026-12-21: reuse recorded, 16v16 and 32v32): a line in the older map is a hit and moves
    // to the newer one, so lines still being asked for survive and the rest fall off when the newer map fills
    let older = b.los_old.borrow_mut().remove(&key);
    if let Some(hit) = older {
        insert_line(b, key, hit);
        return hit;
    }
    let info = match los::trace_los_path(a, t, &b.board, ah, th) {
        Ok(trace) => {
            let steps = &trace.steps;
            let entry_dir = if steps.len() >= 2 { crate::combat::direction_facing(t, steps[steps.len() - 2].hex).unwrap() } else { 0 };
            let cover = steps.last().is_some_and(|s| s.partial_cover > 0);
            Some(PairInfo { los: trace.result, entry_dir, distance: hex_distance(a, t), arcs: arcs::arcs_between(a, t), cover, own_cover: trace.own_cover })
        }
        Err(_) => None,
    };
    insert_line(b, key, info);
    info
}

type LineKey = ((i64, i64), (i64, i64), Height, Height);

/// Put a line in the newer map; when that fills, it becomes the older map and the previous older one is dropped.
fn insert_line(b: &Battle, key: LineKey, info: Option<PairInfo>) {
    let mut memo = b.los_memo.borrow_mut();
    memo.insert(key, info);
    if memo.len() >= LOS_MEMO_MAX {
        *b.los_old.borrow_mut() = std::mem::take(&mut *memo);
    }
}

/// The most lines in each generation of `Battle::los_memo` / `los_old`, so up to twice this are held (about 19 MB at 100,000): bounds
/// memory on big boards. 50,000 kept 73.0 % hits of a possible 73.6 % in a 16v16 battle, all 81.4 % at 32v32 (it was 250,000, emptied whole).
pub const LOS_MEMO_MAX: usize = 50_000;

/// ams.Coverage: how many attacks one mech's AMS could engage from a shooter in each arc.
pub struct Coverage {
    ams: Vec<ItemId>,
    locs: HashMap<ItemId, Vec<String>>,
    legs: Vec<(String, i64)>,
    action: crate::mech_state::ArcAction,
    memo: HashMap<([i64; 6], i64), i64>,
    mech: UnitId,
}

impl Coverage {
    pub fn new(b: &mut Battle, u: UnitId) -> Coverage {
        let ams = if crate::ams::can_engage(&b.units[u]) { crate::ams::systems(b, u) } else { vec![] };
        let locs: HashMap<ItemId, Vec<String>> = if ams.is_empty() { HashMap::default() } else { ar::weapon_locations(&b.units[u]).into_iter().collect() };
        let legs = if ams.is_empty() { vec![] } else { arcs::leg_offsets(&b.units[u]) }; // (asked only where there is an AMS)
        Coverage { ams, locs, legs, action: arcs::current_action(&b.units[u]), memo: HashMap::default(), mech: u }
    }
    pub fn any(&self) -> bool {
        !self.ams.is_empty()
    }
    pub fn engagements(&mut self, b: &Battle, shooter_arcs: &[i64; 6], facing: i64) -> i64 {
        if self.ams.is_empty() {
            return 0;
        }
        let k = (*shooter_arcs, facing);
        if let Some(v) = self.memo.get(&k) {
            return *v;
        }
        let key = arcs::key_for(shooter_arcs, facing, &self.action, &self.legs);
        let blocked = arcs::unavailable(&b.units[self.mech], &self.ams, &self.locs, &key);
        let usable: Vec<ItemId> = self.ams.iter().copied().filter(|w| !blocked.contains(w)).collect();
        let got = crate::ams::engagement_capacity(&b.units[self.mech], &usable);
        self.memo.insert(k, got);
        got
    }
}

struct HexRow {
    atk_to_def: PairInfo,
    def_to_atk: PairInfo,
    distance: i64,
    a_to_d: [i64; 6],
    d_to_a: [i64; 6],
    side_on_def: &'static str,
    dealt_hex: i64,
    received_hex: i64,
    r_keys: Rc<Vec<ArcKey>>,
    r_cls: usize,
    k_def: i64,
    wet_dealt: Wet,
    wet_received: Wet,
    c3_dealt: C3,
    c3_received: C3,
    by_facing: [Option<(&'static str, Rc<Vec<ArcKey>>, usize, i64)>; 6],
    entry_at_atk: i64,
}

/// What `evaluate` returns plus nothing else; kept as a struct so the first/second mover roles read alike.
pub struct MoveEvaluator {
    pub mover: UnitId,
    pub defender: UnitId,
    defender_immobile: bool,
    mover_cond: Option<(i64, HashSet<ItemId>, String)>,
    defender_cond: Option<(i64, HashSet<ItemId>, String)>,
    mover_side: FireSide,
    defender_side: FireSide,
    water_depths: Option<crate::fasthash::IndexMap<String, i64>>,
    wet_cases: Vec<WetCase>,
    wet_index: HashMap<(bool, i64, bool, i64, bool, bool, bool), Wet>,
    /// has the mover / the defender a weapon in a leg (only then does its own cover matter to its fire, Core p.61)?
    legs_armed: [bool; 2],
    mover_arcs: Rc<(Vec<ArcAction>, Vec<(String, i64)>)>,
    defender_arcs: Rc<(Vec<ArcAction>, Vec<(String, i64)>)>,
    pub mover_physical: bool,
    pub defender_physical: bool,
    mover_planner: PhysPlanner,
    defender_planner: PhysPlanner,
    best_dealt: Memo,
    best_received: Memo,
    /// C3 partners of the mover and of the defender (`with_c3`; None = not counted, or no network)
    mover_net: Option<crate::c3::Partners>,
    defender_net: Option<crate::c3::Partners>,
    mover_classes: Classes,
    defender_classes: Classes,
    mover_own: i64,
    defender_own: i64,
    mover_ams: Coverage,
    defender_ams: Coverage,
}

/// _ArcClasses: sorts (target arcs, facing) pairs by the set of ArcKeys they give.
#[derive(Default)]
struct Classes {
    by_keys: HashMap<Vec<ArcKey>, (usize, Rc<Vec<ArcKey>>)>,
    /// the answer by its input (code review E3): one evaluator side always passes the same actions and legs, so (target arcs,
    /// facing) settles the keys; a repeat costs a lookup, not a fresh list of ArcKeys (each with a set of leg names) and its copy
    by_input: HashMap<([i64; 6], i64), (usize, Rc<Vec<ArcKey>>)>,
}

impl Classes {
    fn of(&mut self, actions: &[ArcAction], legs: &[(String, i64)], target_arcs: &[i64; 6], facing: i64) -> (usize, Rc<Vec<ArcKey>>) {
        if let Some((n, keys)) = self.by_input.get(&(*target_arcs, facing)) {
            return (*n, keys.clone());
        }
        let got = self.classify(actions, legs, target_arcs, facing);
        self.by_input.insert((*target_arcs, facing), (got.0, got.1.clone()));
        got
    }
    fn classify(&mut self, actions: &[ArcAction], legs: &[(String, i64)], target_arcs: &[i64; 6], facing: i64) -> (usize, Rc<Vec<ArcKey>>) {
        let keys: Vec<ArcKey> = arcs::arc_keys(target_arcs, facing, actions, legs).into_iter().map(|(k, _)| k).collect();
        let n = self.by_keys.len();
        let e = self.by_keys.entry(keys.clone()).or_insert_with(|| (n, Rc::new(keys)));
        (e.0, e.1.clone())
    }
}

fn clamp_tn(t: i64) -> i64 {
    if t > PRE_TN_MAX { PRE_TN_MAX } else if t < PRE_TN_MIN { PRE_TN_MIN } else { t }
}

impl MoveEvaluator {
    pub fn new(b: &mut Battle, mover: UnitId, defender: UnitId) -> MoveEvaluator {
        let _m = crate::memtag::scope("move_evaluator");
        let defender_immobile = is_immobile(&b.units[defender]);
        let mover_cond = ar::firing_conditions(b, mover);
        let defender_cond = ar::firing_conditions(b, defender);
        let mover_blocked: HashSet<ItemId> = mover_cond.as_ref().map(|c| c.1.clone()).unwrap_or_default().into_iter().chain(crate::ammo::unavailable_weapons(&b.units[mover])).chain(fire_modes::jammed_ids(&b.units[mover])).chain(crate::weapon_profiles::array_gun_ids(b, mover)).collect();
        let defender_blocked: HashSet<ItemId> = defender_cond.as_ref().map(|c| c.1.clone()).unwrap_or_default().into_iter().chain(crate::ammo::unavailable_weapons(&b.units[defender])).chain(fire_modes::jammed_ids(&b.units[defender])).chain(crate::weapon_profiles::array_gun_ids(b, defender)).collect();
        let mover_aim = ar::aimed_shot_location(b, defender, false);
        let mover_adjust = ar::tn_adjuster(b, mover, defender, mover_aim.as_deref(), 0);
        let defender_adjust = ar::tn_adjuster(b, defender, mover, None, 0);
        let weighting = b.cfg.f("MOVEMENT_STRUCTURE_WEIGHT") != 1.0;
        let mover_side = FireSide::new(b, mover, defender, mover_adjust, mover_blocked, weighting);
        let defender_side = FireSide::new(b, defender, mover, defender_adjust, defender_blocked, weighting);
        let water_depths = {
            let d = water::hexes_by_depth(&b.board);
            if d.is_empty() { None } else { Some(d) }
        };
        let mover_arcs = Rc::new((arcs::arc_options(&b.units[mover], "ranged"), arcs::leg_offsets(&b.units[mover])));
        let defender_arcs = Rc::new((arcs::arc_options(&b.units[defender], "ranged"), arcs::leg_offsets(&b.units[defender])));
        let mover_physical = !(b.units[mover].shutdown || is_immobile(&b.units[mover]));
        let defender_physical = !(b.units[defender].shutdown || b.units[defender].prone || defender_immobile);
        let mw = Worth::new(b, defender, true);
        let dw = Worth::new(b, mover, true);
        let mover_planner = PhysPlanner::new(b, mover, Some(mw));
        let defender_planner = PhysPlanner::new(b, defender, Some(dw));
        let mover_own = crate::equipment_systems::own_attack_modifier(&b.units[mover]);
        let defender_own = crate::equipment_systems::own_attack_modifier(&b.units[defender]);
        let mover_ams = Coverage::new(b, mover);
        let defender_ams = Coverage::new(b, defender);
        MoveEvaluator {
            mover,
            defender,
            defender_immobile,
            mover_cond,
            defender_cond,
            mover_side,
            defender_side,
            water_depths,
            wet_cases: vec![],
            wet_index: HashMap::default(),
            legs_armed: [mover, defender].map(|u| !ar::leg_weapons(&b.units[u]).is_empty()),
            mover_arcs,
            defender_arcs,
            mover_physical,
            defender_physical,
            mover_planner,
            defender_planner,
            best_dealt: HashMap::default(),
            best_received: HashMap::default(),
            mover_classes: Classes::default(),
            defender_classes: Classes::default(),
            mover_own,
            defender_own,
            mover_ams,
            defender_ams,
            mover_net: None,
            defender_net: None,
        }
    }

    /// Count C3 networks in this evaluator's estimates (Hydra, 2026-11-21: "Update Hydra to incorporate the new rules"): the
    /// mover's shots read their range modifier from its closest partner that would see the defender, and the defender's
    /// from its own partners' distance to each hex the mover might take (Core p.198-199, as `c3::best` for a real attack).
    /// Only Hydra asks for it, so Gladiator's, Legate's and Princess's estimates (and every reference battle) stay as
    /// they were.
    pub fn with_c3(mut self, b: &mut Battle) -> MoveEvaluator {
        self.mover_net = crate::c3::Partners::of(b, self.mover);
        self.defender_net = crate::c3::Partners::of(b, self.defender);
        self
    }

    /// _wet: the water case of `firer` at f_label shooting `target` at t_label. `walled`: the firer has partial cover of its own on this line.
    #[allow(clippy::too_many_arguments)]
    fn wet(&mut self, b: &Battle, firer_is_mover: bool, f_label: &str, f_prone: bool, t_label: &str, t_prone: bool, walled: bool) -> Wet {
        let walled = walled && self.legs_armed[if firer_is_mover { 0 } else { 1 }];
        let depth = |l: &str| self.water_depths.as_ref().and_then(|d| d.get(l).copied()).unwrap_or(0);
        let (f_depth, t_depth) = (depth(f_label), depth(t_label));
        if f_depth == 0 && t_depth == 0 && !walled {
            return Wet::Dry;
        }
        let (firer, target) = if firer_is_mover { (self.mover, self.defender) } else { (self.defender, self.mover) };
        let line = f_depth > 0 && t_depth > 0 && get_weapons(&b.units[firer]).iter().any(|w| crate::weapon_rules::is_torpedo(&b.units[firer], *w)) && water::water_line(&b.board, f_label, t_label);
        let key = (firer_is_mover, f_depth, f_prone, t_depth, t_prone, line, walled);
        if let Some(c) = self.wet_index.get(&key) {
            return *c;
        }
        let f_state = water::fire_state_in(b, firer, f_label, f_prone);
        let t_state = water::fire_state_in(b, target, t_label, t_prone);
        let weapons = get_weapons(&b.units[firer]);
        let locs = ar::weapon_locations(&b.units[firer]);
        let case = match water::blocked_weapon_ids(&b.units[firer], &weapons, &locs, f_state, t_state, line) {
            None => Wet::Blocked,
            Some(mut blocked) => {
                if walled {
                    blocked.extend(ar::leg_weapons(&b.units[firer]));
                }
                let mut bl: Vec<ItemId> = blocked.into_iter().collect();
                bl.sort();
                self.wet_cases.push(WetCase { state: f_state, blocked: bl, bonus: water::dissipation_bonus(b, firer, Some(f_state)) });
                Wet::Case(self.wet_cases.len() - 1)
            }
        };
        self.wet_index.insert(key, case);
        case
    }

    /// _physical_water: (the physical attack kinds water allows - None = all, the target's water state - None = land).
    fn physical_water(&self, b: &Battle, a_label: &str, a_prone: bool, t_label: &str, t_prone: bool, a: UnitId, t: UnitId) -> (Option<Vec<&'static str>>, Option<&'static str>) {
        if self.water_depths.is_none() {
            return (None, None);
        }
        let t_state = water::state_in(b, t, t_label, t_prone);
        (water::physical_allowed(water::state_in(b, a, a_label, a_prone), t_state), if t_state == water::GROUND { None } else { Some(t_state) })
    }

    /// The partial cover of a target at a place against the blows of an attacker at another (unit, hex, lying down).
    fn cover(&self, b: &Battle, covered: bool, a: (UnitId, &str, bool), t: (UnitId, &str, bool)) -> physical::Cover {
        if !covered {
            return physical::Cover::default();
        }
        let state = |u: (UnitId, &str, bool)| if self.water_depths.is_none() { water::GROUND } else { water::state_in(b, u.0, u.1, u.2) };
        physical::Cover::of(covered, state(a), state(t), &b.units[t.0])
    }

    pub fn prepare(&self, b: &Battle, options: &[crate::move_options::StateKey]) -> Vec<Opt> {
        crate::move_options::prepare_options(b, self.mover, options)
    }

    /// Every prepared state with LOS to a defender standing at (def_hex_label, def_facing_compass) having moved
    /// def_mode / def_fc hexes / def_mp_spent MP.
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate(&mut self, b: &mut Battle, def_hex_label: &str, def_facing_compass: &str, def_fc: i64, def_mode: &str, def_mp_spent: i64, prepared: &[Opt], physical_reply: bool) -> Vec<Candidate> {
        let (mover, defender) = (self.mover, self.defender);
        let def_hex = hex_geometry::parse_hex_label(def_hex_label).unwrap();
        let def_facing = hex_geometry::compass_to_facing(def_facing_compass).unwrap();
        let (defender_tmm, def_move_heat);
        if self.defender_immobile {
            defender_tmm = IMMOBILE_TMM + target_size_modifier(&b.units[defender]);
            def_move_heat = 0;
        } else {
            defender_tmm = crate::combat::fc_to_tmm(def_fc, def_mode == "Jump").unwrap() + target_size_modifier(&b.units[defender]);
            def_move_heat = crate::heat::movement_heat(&b.units[defender], def_mode, def_fc);
        }
        let def_amm = crate::combat::amm_of(&b.units[defender], def_mode);
        let dealt_stealth = crate::equipment_systems::void_signature_modifier(&b.units[defender], Some(def_fc), Some(def_mp_spent)) + self.mover_own;
        let no_return_fire = b.units[defender].shutdown || self.defender_cond.is_none();
        let dealt_base = match &self.mover_cond {
            None => 0,
            Some(c) => b.units[mover].gunnery + defender_tmm + b.units[mover].heat_fire_modifier + dealt_stealth + c.0,
        };
        let received_base = if no_return_fire { 0 } else { b.units[defender].gunnery + def_amm + b.units[defender].heat_fire_modifier + self.defender_own + self.defender_cond.as_ref().unwrap().0 };
        let prone_def = b.units[defender].prone;
        let d_height = b.units[defender].height_when(prone_def);
        let m_height = b.units[mover].height_when(false);
        let mover_ams_on = self.mover_ams.any();
        let defender_ams_on = self.defender_ams.any();
        let mut results: Vec<Candidate> = Vec::with_capacity(prepared.len());
        // each hex's row, and the place in `rows` of each hex and of the hex of the option before (they mostly come hex by hex)
        let mut rows: Vec<Option<Box<HexRow>>> = Vec::new();
        let mut per_hex: HashMap<u64, usize> = HashMap::default();
        let mut last: Option<(&Label, usize)> = None;
        let (mover_arcs, defender_arcs) = (self.mover_arcs.clone(), self.defender_arcs.clone());
        let (mover_actions, mover_legs) = (&mover_arcs.0, &mover_arcs.1);
        let (defender_actions, defender_legs) = (&defender_arcs.0, &defender_arcs.1);
        // the same for every candidate: looked up once (code review E5)
        let cover_legs = (!b.cfg.has("MOVEMENT_COVER_LEGS") || b.cfg.b("MOVEMENT_COVER_LEGS")) && !b.units[mover].is_princess_family();
        for o in prepared {
            let at = match last {
                Some((label, at)) if Rc::ptr_eq(label, &o.label) => at,
                _ => match per_hex.get(&crate::state_key::pack_label(&o.label)) {
                    Some(at) => *at,
                    None => {
                        let row = self.hex_row(b, o, def_hex, def_hex_label, def_facing, dealt_base, received_base, prone_def, defender_ams_on, no_return_fire, m_height, d_height, defender_actions, defender_legs);
                        rows.push(row);
                        per_hex.insert(crate::state_key::pack_label(&o.label), rows.len() - 1);
                        rows.len() - 1
                    }
                },
            };
            last = Some((&o.label, at));
            let Some(h) = rows[at].as_mut() else { continue };
            if h.by_facing[o.facing as usize].is_none() {
                let side = ar::side_by_relative_hexside((h.entry_at_atk - o.facing).rem_euclid(6));
                let (cls, keys) = self.mover_classes.of(mover_actions, mover_legs, &h.a_to_d, o.facing);
                let k = if mover_ams_on { self.mover_ams.engagements(b, &h.a_to_d, o.facing) } else { 0 };
                h.by_facing[o.facing as usize] = Some((side, keys, cls, k));
            }
            let (side_on_mover, keys, cls, k_mov) = h.by_facing[o.facing as usize].clone().unwrap();
            let (distance, side_on_def, k_def, wet_dealt, wet_received, c3_dealt, c3_received) = (h.distance, h.side_on_def, h.k_def, h.wet_dealt, h.wet_received, h.c3_dealt, h.c3_received);
            let mut pre_tn = 0;
            let mut dealt;
            if self.mover_cond.is_none() || wet_dealt == Wet::Blocked {
                dealt = 0.0;
            } else {
                pre_tn = clamp_tn(h.dealt_hex + o.amm);
                let mk = fire_key(cls, distance, pre_tn, o.move_heat, side_on_def, k_def, wet_dealt.number(), c3_dealt, crate::vehicle_fire::stabilizer_stamp(&b.units[mover]));
                dealt = match self.best_dealt.get(&mk) {
                    Some(v) => *v,
                    None => {
                        let best = self.mover_side.best(b, &self.wet_cases, cls, &keys, k_def, wet_dealt, distance, pre_tn, o.move_heat, side_on_def, c3_dealt);
                        self.best_dealt.insert(mk, best);
                        best
                    }
                };
            }
            let mut pre_tn2 = 0;
            let mut received;
            if no_return_fire || wet_received == Wet::Blocked {
                received = 0.0;
            } else {
                pre_tn2 = clamp_tn(h.received_hex + o.tmm + o.void_mod);
                let mk = fire_key(h.r_cls, distance, pre_tn2, def_move_heat, side_on_mover, k_mov, wet_received.number(), c3_received, crate::vehicle_fire::stabilizer_stamp(&b.units[defender]));
                received = match self.best_received.get(&mk) {
                    Some(v) => *v,
                    None => {
                        let best = self.defender_side.best(b, &self.wet_cases, h.r_cls, &h.r_keys, k_mov, wet_received, distance, pre_tn2, def_move_heat, side_on_mover, c3_received);
                        self.best_received.insert(mk, best);
                        best
                    }
                };
            }
            // PARTIAL COVER (Core p.66; N8, rules review G9): a leg hit on a target behind partial cover strikes the cover,
            // so only the hits that land elsewhere count (the cover's +1 to hit is already in the line's modifier)
            // Princess / CASPAR reuse this evaluator for their estimates, and MegaMek's Princess does not discount cover: theirs stay
            if cover_legs && h.atk_to_def.cover && dealt > 0.0 {
                dealt *= 1.0 - crate::hit_location::leg_share(&b.units[defender], side_on_def);
            }
            if cover_legs && h.def_to_atk.cover && received > 0.0 {
                received *= 1.0 - crate::hit_location::leg_share(&b.units[mover], side_on_mover);
            }
            if distance == 1 {
                let (a_level, d_level) = (b.level_at(mover, &o.label), b.level_at(defender, def_hex_label));
                let (a_to_d, d_to_a, atk_mod, def_mod) = (h.a_to_d, h.d_to_a, h.atk_to_def.los.modifier, h.def_to_atk.los.modifier);
                if self.mover_physical {
                    let base = physical::base_tn(&b.units[mover], o.amm, defender_tmm, atk_mod, ar::prone_target_modifier(&b.units[defender], 1));
                    let cover = self.cover(b, h.atk_to_def.cover, (mover, &o.label, false), (defender, def_hex_label, prone_def));
                    let push = self.mover_planner.push_plan(b, (o.x, o.y), o.facing, a_level, defender, def_hex_label, d_level, base, side_on_def);
                    let (allowed, t_water) = self.physical_water(b, &o.label, false, def_hex_label, prone_def, mover, defender);
                    let ranged = self.mover_cond.is_some() && wet_dealt != Wet::Blocked;
                    let side = &mut self.mover_side;
                    let cases = &self.wet_cases;
                    let (mh, mv) = (o.move_heat, pre_tn);
                    let mut ranged_for = |b: &mut Battle, key: &ArcKey, held: &HashSet<ItemId>| side.score(b, cases, key, held, k_def, wet_dealt, distance, mv, mh, side_on_def, c3_dealt);
                    dealt = with_physical(b, &mut self.mover_planner, dealt, mover_actions, mover_legs, &a_to_d, o.facing, d_level - a_level, prone_def, base, side_on_def, if ranged { Some(&mut ranged_for) } else { None }, push, allowed, t_water, cover);
                }
                if self.defender_physical && physical_reply {
                    let base = physical::base_tn(&b.units[defender], def_amm, o.tmm, def_mod, 0);
                    let cover = self.cover(b, h.def_to_atk.cover, (defender, def_hex_label, prone_def), (mover, &o.label, false));
                    let push = self.defender_planner.push_plan(b, def_hex, def_facing, d_level, mover, &o.label, a_level, base, side_on_mover);
                    let (allowed, t_water) = self.physical_water(b, def_hex_label, prone_def, &o.label, false, defender, mover);
                    let ranged = !no_return_fire && wet_received != Wet::Blocked;
                    let side = &mut self.defender_side;
                    let cases = &self.wet_cases;
                    let (dh, dv) = (def_move_heat, pre_tn2);
                    let mut ranged_for = |b: &mut Battle, key: &ArcKey, held: &HashSet<ItemId>| side.score(b, cases, key, held, k_mov, wet_received, distance, dv, dh, side_on_mover, c3_received);
                    received = with_physical(b, &mut self.defender_planner, received, defender_actions, defender_legs, &d_to_a, def_facing, a_level - d_level, false, base, side_on_mover, if ranged { Some(&mut ranged_for) } else { None }, push, allowed, t_water, cover);
                }
            }
            results.push(Candidate { hex: o.label.clone(), facing: o.facing_compass, mode: o.mode, fc: o.fc, mp_spent: o.mp_spent, distance, dealt, received, movement_heat: o.move_heat, side_on_defender: side_on_def, side_on_mover, attack: "" });
        }
        results
    }

    /// _hex_row: what depends on the mover's hex alone; None when the hex cannot be used.
    #[allow(clippy::too_many_arguments)]
    fn hex_row(&mut self, b: &Battle, o: &Opt, def_hex: (i64, i64), def_hex_label: &str, def_facing: i64, dealt_base: i64, received_base: i64, prone_def: bool, defender_ams_on: bool, no_return_fire: bool, m_height: Height, d_height: Height, defender_actions: &[ArcAction], defender_legs: &[(String, i64)]) -> Option<Box<HexRow>> {
        let atk_hex = o.hex_xy();
        if atk_hex == def_hex {
            return None;
        }
        let atk_to_def = pair_info(b, atk_hex, def_hex, m_height, d_height)?;
        let def_to_atk = pair_info(b, def_hex, atk_hex, d_height, m_height)?;
        if !atk_to_def.los.los {
            return None;
        }
        let distance = atk_to_def.distance;
        let side_on_def = ar::side_by_relative_hexside((atk_to_def.entry_dir - def_facing).rem_euclid(6));
        let wet_dealt = self.wet(b, true, &o.label, false, def_hex_label, prone_def, atk_to_def.own_cover);
        let wet_received = self.wet(b, false, def_hex_label, prone_def, &o.label, false, def_to_atk.own_cover);
        let dealt_hex = dealt_base + atk_to_def.los.modifier + if prone_def { ar::prone_target_modifier(&b.units[self.defender], distance) } else { 0 };
        let received_hex = received_base + def_to_atk.los.modifier;
        let (r_cls, r_keys) = if no_return_fire { (0, Rc::new(vec![])) } else { self.defender_classes.of(defender_actions, defender_legs, &def_to_atk.arcs, def_facing) };
        let k_def = if defender_ams_on { self.defender_ams.engagements(b, &def_to_atk.arcs, def_facing) } else { 0 };
        Some(Box::new(HexRow {
            a_to_d: atk_to_def.arcs,
            d_to_a: def_to_atk.arcs,
            entry_at_atk: def_to_atk.entry_dir,
            atk_to_def,
            def_to_atk,
            distance,
            side_on_def,
            dealt_hex,
            received_hex,
            r_keys,
            r_cls,
            k_def,
            wet_dealt,
            wet_received,
            c3_dealt: self.mover_net.as_ref().and_then(|n| n.distance_to(b, def_hex, d_height)),
            c3_received: if no_return_fire { None } else { self.defender_net.as_ref().and_then(|n| n.distance_to(b, atk_hex, m_height)) },
            by_facing: Default::default(),
        }))
    }
}

/// _with_physical: best expected damage from a spot next to the enemy counting the Physical phase too. `cover`: the partial
/// cover `base` counts, as these blows meet it (`physical::over_cover`).
#[allow(clippy::too_many_arguments)]
pub fn with_physical(b: &mut Battle, planner: &mut PhysPlanner, ranged_best: f64, actions: &[ArcAction], legs: &[(String, i64)], pair_arcs: &[i64; 6], facing: i64, diff: i64, target_prone: bool, base: i64, side: &str, mut ranged_for: Option<&mut dyn FnMut(&mut Battle, &ArcKey, &HashSet<ItemId>) -> f64>, push: Option<(f64, PhysOption)>, allowed: Option<Vec<&'static str>>, t_water: Option<&'static str>, cover: physical::Cover) -> f64 {
    let mut best = ranged_best;
    if !physical::reachable(diff, planner.frame) {
        return best;
    }
    let push = if allowed.as_ref().is_some_and(|a| !a.contains(&"push")) { None } else { push };
    for (key, reach) in planner.cases(b, pair_arcs, facing, actions, legs) {
        let plans = planner.plans_in_case(b, reach, diff, target_prone, base, side, &allowed, t_water, cover);
        for plan in plans.iter() {
            if plan.limbs.is_empty() || plan.value <= 0.0 {
                continue;
            }
            if plan.value + ranged_best <= best {
                break; // plans are best first; ranged can't beat ranged_best
            }
            let total = match ranged_for.as_deref_mut() {
                None => plan.value,
                Some(f) => {
                    let held = planner.held(b, &plan.limbs);
                    f(b, &key, &held) + plan.value
                }
            };
            if total > best {
                best = total;
            }
        }
    }
    if let Some((value, o)) = push {
        let limbs: Vec<String> = physical::ARMS.iter().map(|s| s.to_string()).collect();
        let _ = o;
        let total = match ranged_for {
            None => value,
            Some(f) => {
                let held = planner.held(b, &limbs);
                f(b, &arcs::key_for(pair_arcs, facing, &actions[0], legs), &held) + value
            }
        };
        if total > best {
            best = total;
        }
    }
    best
}

/// A state's pick dict is in move_options::Opt::pick; the reach signature type is re-exported for the callers.
pub type ReachSig = Reach;
