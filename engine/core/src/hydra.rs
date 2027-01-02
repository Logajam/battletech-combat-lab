//! Hydra, the third bot (INTEGRATION__HYDRA.md is the plan: read it first). One planner for a whole team; every
//! decision is scored in one currency, the PRICE of a point of damage, and prices come from a small forecast of how the
//! battle ends. The blocks below carry the plan's names: LEDGER -> FORECAST -> PRICES, then MOVER and FIRE PLAN, which
//! ask the engine (the EXCHANGE ORACLE, `MoveEvaluator` / `dry_declare_as`) what damage flows and multiply by prices.
//!
//! Rust only: there is no Python version of this bot and no exact-match test. It is judged by results (plan, Section 4).
//!
//! SWITCHES, all ON by default since 2026-11-12 (the owner: "Leave them all on"; together they beat the first version, see
//! INTEGRATION__HYDRA.md Section 7 "All five together"). Each is turned OFF by `btsim --set` with the value in brackets:
//!   HYDRA_PLAYOUT          the S5a movement play-out             ["reply": the first version's single reply]
//!   HYDRA_MOVEMENT_ATTACKS S4 charges and death from above       [false]
//!   HYDRA_MOVE_ORDER       S3 least to lose first, deciders last ["index": the engine's move index]
//!   HYDRA_WAITING          a unit out ahead may decline a bad trade [false]
//!   HYDRA_HOLDS            how many spots to wait at are played out like the trades (2026-12-22) [0]
//!   HYDRA_FORECAST_EXACT   the Forecast ends when one side has nothing left (2026-12-22) [false]
//!   HYDRA_ATTENTION        the Oracle's attention share          ["range": the range rule]
//!   HYDRA_LOBBED           artillery, and indirect fire through a spotter that could yet get there (2026-12-22) [false]
//!   HYDRA_LOOKAHEAD        a lone unit weighs the next turn's ground too (2026-12-22) [0]
//!   HYDRA_KEEP_RANGE       a side that is faster and shoots further stays out of reach (2026-12-23; hydra_range.rs) [false]
//!   HYDRA_BASE             a trade is judged against the exchange at the ranges the units stand at (2027-01-01; hydra_range.rs) ["best": every gun at its best range]
use crate::move_options::Label;
use crate::battle::{Battle, UnitId};
use crate::fasthash::HashMap;
use crate::hex_geometry;
use crate::los::hex_distance;
use crate::mech_state::{compute_walk_mp, is_immobile};
use crate::move_eval::MoveEvaluator;
use crate::move_options::{self, Opt};
use crate::move_select::{self, Side};
use crate::ranged_combat::Pick;

/// Hydra's memory for one battle (`Battle::hydra`).
#[derive(Default)]
pub struct HydraState {
    /// the attention figures (`AttentionMemo`), kept across the move decisions of a phase (emptied when a phase starts)
    pub(crate) attn: AttentionMemo,
    /// the most `guns` each unit has shown this battle (a shut-down unit keeps part of its worth)
    best_guns: HashMap<UnitId, f64>,
    /// this Weapon Attack Phase's plan, per team: attacker -> target (emptied when the phase starts)
    fire: HashMap<String, HashMap<UnitId, Option<UnitId>>>,
    /// this Weapon Attack Phase's spotting plan, per team: spotter -> (target, also fires) (emptied when the phase starts)
    spots: HashMap<String, HashMap<UnitId, (UnitId, bool)>>,
    /// S3 MOVE ORDER: this Movement Phase's (guns, price) per unit, per team (emptied when the phase starts)
    order: HashMap<String, HashMap<UnitId, (f64, f64)>>,
    /// WAITING: per unit, (the turn it last declined battle, how many turns in a row it has)
    waited: HashMap<UnitId, (i64, i64)>,
    /// the next turn's ground: per unit, (the turn it last held its fire for a better one, how many times this battle)
    held: HashMap<UnitId, (i64, i64)>,
    /// where a unit could go and spot from: (the unit, its hex, its facing, its running MP) -> hexes and the movement modifier of getting
    /// there (`could_spot_from`; emptied when a phase starts)
    lookouts: HashMap<(UnitId, String, String, i64), std::rc::Rc<Vec<((i64, i64), i64)>>>,
    /// who can keep out of whose reach (hydra_range.rs; emptied when a phase starts)
    pub(crate) range: crate::hydra_range::RangeMemo,
    /// C3: per networked Hydra unit, the expected damage of its planned shots this battle (with the network, without)
    c3_shots: HashMap<UnitId, (f64, f64)>,
}

impl HydraState {
    /// The Weapon Attack Phase begins: last turn's fire plans are void.
    pub fn start_fire_phase(&mut self) {
        self.attn = AttentionMemo::default();
        self.lookouts.clear();
        self.range = Default::default();
        self.fire.clear();
        self.spots.clear();
    }

    /// The Movement Phase begins: last turn's move-order prices are void.
    pub fn start_movement_phase(&mut self) {
        self.attn = AttentionMemo::default();
        self.lookouts.clear();
        self.range = Default::default();
        self.order.clear();
    }
}

// =============================================================================================================
// LEDGER: what every unit is worth right now
// =============================================================================================================
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub unit: UnitId,
    /// damage it can still absorb
    pub life: f64,
    /// damage a turn it puts out when it has a shot (with its C3 network's bonus while the network works)
    pub guns: f64,
    /// its C3 network, if it is in a working one now (`Net`)
    pub net: Option<Net>,
}

/// A unit's C3 network in the ledger (2026-11-21, the owner: Hydra should think about "how would I program the desired
/// outcome"). `bonus`: the part of its guns the network gives; `group`: the network (its lowest unit id); `anchor`: the
/// unit it depends on (a Slave's Master), if any. The Forecast takes the bonus away when the anchor is destroyed or no
/// partner is left (Core p.198), so a Master is priced for the bonuses its loss would end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Net {
    pub bonus: f64,
    pub group: UnitId,
    pub anchor: Option<UnitId>,
    /// the anchor's life undamaged (its life now is in its own entry)
    pub anchor_full: f64,
}

/// What a network adds to a unit's shots before any of them is measured: 4%, the gain measured on Hydra's own C3 lance
/// (2026-11-21: Cyclops / Hatamoto-Chi / Centurion / Clint v Atlas / Awesome / Archer / Cataphract, 20 battles, 1,143
/// planned shots priced with and without the network: +3%, +6%, +3%, +0%). It also stands for an enemy's network, whose
/// shots Hydra does not plan.
pub const C3_PRIOR_GAIN: f64 = 0.04;
/// How much expected damage the prior counts for: a unit's own measurement takes over after a few turns of shots.
pub const C3_PRIOR_WEIGHT: f64 = 50.0;

/// The share a unit's network adds to its shots: its measured shots (with the network v without) blended with the prior.
fn c3_gain(b: &Battle, u: UnitId) -> f64 {
    let (on, off) = b.hydra.c3_shots.get(&u).copied().unwrap_or((0.0, 0.0));
    ((on - off) + C3_PRIOR_GAIN * C3_PRIOR_WEIGHT) / (off + C3_PRIOR_WEIGHT)
}

/// A unit that cannot fire this turn (shut down, no enemy to measure against) still counts for this much of its best.
const DORMANT_GUNS: f64 = 0.5;
/// No unit is worth less than this in guns (a disarmed 'Mech still kicks).
const MIN_GUNS: f64 = 1.0;

/// A unit's life in the ledger: armor + k x internal structure of the locations still standing. k is Hydra's own setting
/// HYDRA_LIFE_STRUCTURE_WEIGHT (S6 second pass, session 25); without it, Gladiator's MOVEMENT_STRUCTURE_WEIGHT through
/// `orchestrator::effective_hp` (the first version's life, shared with Gladiator).
fn life_of(b: &Battle, u: UnitId) -> f64 {
    if !b.cfg.has("HYDRA_LIFE_STRUCTURE_WEIGHT") || b.units[u].kind_data.is_some() {
        return crate::orchestrator::effective_hp(b, u);
    }
    let k = b.cfg.f("HYDRA_LIFE_STRUCTURE_WEIGHT");
    let mut sum = 0.0;
    for v in b.units[u].locations.values() {
        if !v.destroyed {
            sum += v.armor.f() + v.rear_armor.map_or(0.0, |r| r.f()) + k * v.structure.f();
        }
    }
    sum
}

/// A unit's life undamaged (`life_of` with every location at its full armor and structure): what a C3 Master's life is
/// measured against in the Forecast (`net_loss`).
fn full_life_of(b: &Battle, u: UnitId) -> f64 {
    if b.units[u].kind_data.is_some() {
        let mut whole = b.units[u].clone();
        for (l, e) in whole.locations.iter_mut() {
            e.armor = crate::pyfmt::Num::I(b.units[u].max_armor[l]);
            e.structure = crate::pyfmt::Num::I(b.units[u].max_structure[l]);
            e.destroyed = false;
        }
        return crate::unit_kind::life(&whole);
    }
    let k = if b.cfg.has("HYDRA_LIFE_STRUCTURE_WEIGHT") { b.cfg.f("HYDRA_LIFE_STRUCTURE_WEIGHT") } else { b.cfg.f("MOVEMENT_STRUCTURE_WEIGHT") };
    let m = &b.units[u];
    let armor: i64 = m.max_armor.values().sum::<i64>() + m.max_rear_armor.values().sum::<i64>();
    let structure: i64 = m.max_structure.values().sum();
    armor as f64 + k * structure as f64
}

/// (my team's entries, the enemy's entries): every unit still fighting, on or off the board.
pub fn ledger(b: &mut Battle, me: UnitId) -> (Vec<Entry>, Vec<Entry>) {
    ledger_as(b, me, true)
}

/// `ledger`; with `remember` false it only reads (the best guns seen are used, not raised).
fn ledger_as(b: &mut Battle, me: UnitId, remember: bool) -> (Vec<Entry>, Vec<Entry>) {
    let team = b.units[me].team.clone();
    let alive = crate::forces::standing(b);
    let per_turn = b.cfg.f("MOVEMENT_LIFETIME_INITIATIVE");
    let (mut mine, mut theirs) = (Vec::new(), Vec::new());
    for &u in &alive {
        let foe = alive.iter().copied().find(|v| b.units[*v].team != b.units[u].team);
        let mut guns = match foe {
            Some(f) => move_select::future_damage(b, u, f) / if per_turn > 0.0 { per_turn } else { 1.0 },
            None => 0.0,
        };
        let best = if remember {
            let best = b.hydra.best_guns.entry(u).or_insert(0.0);
            if guns > *best {
                *best = guns;
            }
            *best
        } else {
            b.hydra.best_guns.get(&u).copied().unwrap_or(0.0).max(guns)
        };
        guns = guns.max(DORMANT_GUNS * best).max(MIN_GUNS);
        // C3: the network's share on top, kept apart so the Forecast can take it away when the network breaks
        let net = crate::c3::link(b, u).map(|(group, anchor)| Net { bonus: guns * c3_gain(b, u).max(0.0), group, anchor, anchor_full: anchor.map_or(0.0, |a| full_life_of(b, a)) });
        if let Some(n) = &net {
            guns += n.bonus;
        }
        let e = Entry { unit: u, life: life_of(b, u).max(1.0), guns, net };
        if b.units[u].team == team { mine.push(e) } else { theirs.push(e) }
    }
    (mine, theirs)
}

// =============================================================================================================
// FORECAST: how the battle ends from here, as pure attrition
// =============================================================================================================
/// The share of a side's `guns` that lands in one forecast step.
const STEP_FIRE: f64 = 0.5;
const MAX_STEPS: usize = 60;

/// One side's fire for a step, poured onto the other side's units in kill order (most guns removed per point of damage
/// first); what is left over after a kill carries on to the next.
fn pour(fire: f64, targets: &[(f64, f64)], hits: &mut [f64]) {
    // no fire to pour (the calibrated shape has FOCUS 0, so every step pours 0): nothing to order; the loop below would stop at its first unit
    if fire <= 0.0 {
        return;
    }
    let mut order: Vec<usize> = (0..targets.len()).filter(|i| targets[*i].0 > 0.0).collect();
    order.sort_by(|x, y| crate::fcmp::fcmp(targets[*y].1 / targets[*y].0, targets[*x].1 / targets[*x].0).then(x.cmp(y)));
    let mut left = fire;
    for i in order {
        if left <= 0.0 {
            break;
        }
        let take = left.min(targets[i].0);
        hits[i] += take;
        left -= take;
    }
}

/// The Forecast's shape (S6 calibration, session 25; tools/hydra_calibrate.py fits it on finished battles):
/// FOCUS - the share of a side's fire poured in kill order; the rest is spread over the enemy in proportion to life left;
/// FADE  - a unit's guns shrink with its life, guns x (life / life at the start) ^ FADE (0: full guns until destroyed);
/// STEP  - the share of a side's guns that lands in one step;
/// EXACT - the last step ends the moment one side has nothing left (2026-12-22). Without it the battle ran on to the end of a whole
///         step, so a point of damage was worth much or nothing depending on whether it happened to save the winner that step: in a
///         4 v 4 a 2% change in one side's life moved a unit's price from 2.0 to 0.2 (HYDRA.md "Prices that hold still").
/// Settings HYDRA_FORECAST_FOCUS / _FADE / _STEP / _EXACT. DEFAULT (calibrated, session 25): FOCUS 0, FADE 0, STEP 0.5. The fit on
/// 1,092 recorded battles (tools/hydra_calibrate.py): with 9+ units alive, spread fire describes real battles 20% better
/// than perfect focus (error 0.040 v 0.050); FADE only made it worse; STEP hardly matters. In battle (same seeds) the
/// six team match-ups went 176-145 -> 224-103 v Gladiator and 248-130 -> 266-110 v Princess; duels are unchanged (one
/// target: nothing to focus). `Shape::FIRST` (1, 0, 0.5) is the first version's (perfect focus).
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub focus: f64,
    pub fade: f64,
    pub step: f64,
    pub exact: bool,
}

impl Shape {
    pub const FIRST: Shape = Shape { focus: 1.0, fade: 0.0, step: STEP_FIRE, exact: false };
    /// the calibrated default
    pub const CALIBRATED: Shape = Shape { focus: 0.0, fade: 0.0, step: STEP_FIRE, exact: true };

    pub fn of(b: &Battle) -> Shape {
        let get = |k: &str, d: f64| if b.cfg.has(k) { b.cfg.f(k) } else { d };
        let d = Shape::CALIBRATED;
        Shape { focus: get("HYDRA_FORECAST_FOCUS", d.focus), fade: get("HYDRA_FORECAST_FADE", d.fade), step: get("HYDRA_FORECAST_STEP", d.step), exact: if b.cfg.has("HYDRA_FORECAST_EXACT") { b.cfg.b("HYDRA_FORECAST_EXACT") } else { d.exact } }
    }
}

/// Fire spread over the targets in proportion to the life each has left (the unfocused share of a side's fire).
fn spread(fire: f64, targets: &[(f64, f64)], hits: &mut [f64]) {
    let total: f64 = targets.iter().filter(|t| t.0 > 0.0).map(|t| t.0).sum();
    if total <= 0.0 {
        return;
    }
    for (i, t) in targets.iter().enumerate() {
        if t.0 > 0.0 {
            hits[i] += fire * t.0 / total;
        }
    }
}

/// The margin: what side A has left minus what side B has left once one of them is gone (each unit counted as guns x
/// life), as a share of what both began with. Each entry is (life, guns). The first version's shape (perfect focus).
pub fn forecast(a: &[(f64, f64)], b: &[(f64, f64)]) -> f64 {
    forecast_with(a, b, &Shape::FIRST)
}

/// `forecast` with a given shape. With `Shape::FIRST` it does exactly the first version's arithmetic.
pub fn forecast_with(a: &[(f64, f64)], b: &[(f64, f64)], shape: &Shape) -> f64 {
    forecast_net(a, b, &[], &[], shape)
}

/// One unit's C3 network in the Forecast (indices into its own side): (bonus, network, the unit it depends on and that
/// unit's life undamaged).
type NetIx = Option<(f64, UnitId, Option<(usize, f64)>)>;

/// How much of unit `i`'s network bonus is lost this step (Core p.198: a Slave drops out when its Master is destroyed; a
/// network with no partner left gives nothing). The Forecast is an expectation, not a play-out: in its calibrated shape
/// fire is spread by the life each unit has left, so a side's units all fall together and a hard "the Master is
/// destroyed" step would never single the Master out. So a Slave keeps its bonus in proportion to the life its Master
/// has left (the less of it stands, the likelier it is gone by the next turn), and loses it all when the Master or every
/// partner is down.
fn net_loss(s: &[(f64, f64)], nets: &[NetIx], i: usize) -> f64 {
    let Some(Some((bonus, group, anchor))) = nets.get(i) else { return 0.0 };
    let partners = nets.iter().enumerate().filter(|(j, n)| *j != i && s[*j].0 > 0.0 && n.is_some_and(|n| n.1 == *group)).count();
    if partners == 0 {
        return *bonus;
    }
    match anchor {
        Some((a, full)) if *full > 0.0 => bonus * (1.0 - (s[*a].0 / full).clamp(0.0, 1.0)),
        Some(_) => *bonus,
        None => 0.0,
    }
}

/// `forecast_with` with each side's C3 networks (`nets_a` / `nets_b`, one per unit, or empty for none): a unit's bonus
/// leaves its guns when its network breaks.
pub fn forecast_net(a: &[(f64, f64)], b: &[(f64, f64)], nets_a: &[NetIx], nets_b: &[NetIx], shape: &Shape) -> f64 {
    let (a0, b0) = (a.to_vec(), b.to_vec());
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    let worth = |s: &[(f64, f64)]| s.iter().map(|(l, g)| l.max(0.0) * g).sum::<f64>();
    let start = worth(&a) + worth(&b);
    if start <= 0.0 {
        return 0.0;
    }
    // a side's guns this step (FADE: shrunk with the life each unit has left)
    let guns = |s: &[(f64, f64)], s0: &[(f64, f64)], nets: &[NetIx]| -> f64 {
        let lost: f64 = if nets.is_empty() { 0.0 } else { (0..s.len()).filter(|i| s[*i].0 > 0.0).map(|i| net_loss(s, nets, i)).sum() };
        let full = if shape.fade == 0.0 {
            s.iter().filter(|u| u.0 > 0.0).map(|u| u.1).sum::<f64>()
        } else {
            s.iter().zip(s0).filter(|(u, _)| u.0 > 0.0).map(|(u, u0)| u.1 * (u.0 / u0.0).powf(shape.fade)).sum::<f64>()
        };
        full - lost
    };
    for _ in 0..MAX_STEPS {
        let fire_a: f64 = guns(&a, &a0, nets_a) * shape.step;
        let fire_b: f64 = guns(&b, &b0, nets_b) * shape.step;
        if fire_a <= 0.0 || fire_b <= 0.0 {
            break;
        }
        // THE LAST STEP ends the moment one side has nothing left (`Shape::exact`)
        let left = |s: &[(f64, f64)]| s.iter().map(|u| u.0.max(0.0)).sum::<f64>();
        let cut = if shape.exact { (left(&b) / fire_a).min(left(&a) / fire_b).min(1.0) } else { 1.0 };
        let (fire_a, fire_b) = (fire_a * cut, fire_b * cut);
        let (mut hits_b, mut hits_a) = (vec![0.0; b.len()], vec![0.0; a.len()]);
        if shape.focus >= 1.0 {
            pour(fire_a, &b, &mut hits_b);
            pour(fire_b, &a, &mut hits_a);
        } else {
            pour(fire_a * shape.focus, &b, &mut hits_b);
            spread(fire_a * (1.0 - shape.focus), &b, &mut hits_b);
            pour(fire_b * shape.focus, &a, &mut hits_a);
            spread(fire_b * (1.0 - shape.focus), &a, &mut hits_a);
        }
        for (u, h) in b.iter_mut().zip(&hits_b) {
            u.0 -= h;
        }
        for (u, h) in a.iter_mut().zip(&hits_a) {
            u.0 -= h;
        }
        if cut < 1.0 {
            break;
        }
    }
    (worth(&a) - worth(&b)) / start
}

// =============================================================================================================
// PRICES: what one point of damage on each unit is worth
// =============================================================================================================
/// unit -> price. For an enemy: how far a point of damage on it moves the margin my way. For a friend: how far a point
/// of damage on it moves the margin against me.
pub fn prices(mine: &[Entry], theirs: &[Entry]) -> HashMap<UnitId, f64> {
    prices_with(mine, theirs, &Shape::FIRST)
}

/// `prices` with a given Forecast shape.
pub fn prices_with(mine: &[Entry], theirs: &[Entry], shape: &Shape) -> HashMap<UnitId, f64> {
    let a: Vec<(f64, f64)> = mine.iter().map(|e| (e.life, e.guns)).collect();
    let b: Vec<(f64, f64)> = theirs.iter().map(|e| (e.life, e.guns)).collect();
    // C3 networks, as indices into each side (none at all: the plain Forecast, as before networks existed)
    let ix = |side: &[Entry]| -> Vec<NetIx> {
        if side.iter().all(|e| e.net.is_none()) {
            return vec![];
        }
        side.iter().map(|e| e.net.map(|n| (n.bonus, n.group, n.anchor.and_then(|a| side.iter().position(|x| x.unit == a)).map(|i| (i, n.anchor_full))))).collect()
    };
    let (na, nb) = (ix(mine), ix(theirs));
    let forecast_with = |a: &[(f64, f64)], b: &[(f64, f64)], shape: &Shape| forecast_net(a, b, &na, &nb, shape);
    let base = forecast_with(&a, &b, shape);
    let total: f64 = a.iter().chain(b.iter()).map(|(l, g)| l * g).sum();
    let mut out = HashMap::default();
    for (side, entries) in [(0, mine), (1, theirs)] {
        for (i, e) in entries.iter().enumerate() {
            let bite = e.life.min((0.15 * e.life).max(10.0));
            let (mut a2, mut b2) = (a.clone(), b.clone());
            if side == 0 { a2[i].0 -= bite } else { b2[i].0 -= bite }
            let moved = (forecast_with(&a2, &b2, shape) - base).abs() / bite;
            // never free: at the least, the unit's own guns x the damage, on the margin's scale
            let floor = 0.25 * e.guns / total.max(1.0);
            out.insert(e.unit, moved.max(floor));
        }
    }
    // scaled so the mean price is 1: scores then read as points of damage
    let mean = out.values().sum::<f64>() / out.len().max(1) as f64;
    if mean > 0.0 {
        for v in out.values_mut() {
            *v /= mean;
        }
    }
    out
}

// =============================================================================================================
// MOVER: where one unit goes
// =============================================================================================================
/// How much of an enemy's attention a friend at `dist` hexes draws, next to a unit it has a clear shot at (the attention
/// share's rough alternative; replaceable by the oracle when the cost allows).
fn range_factor(dist: i64) -> f64 {
    if dist <= 9 { 1.0 } else if dist <= 15 { 0.6 } else if dist <= 21 { 0.3 } else { 0.0 }
}

/// ATTENTION SHARE: what else enemy `e` could be shooting at instead of the mover - the most (friend's price x damage
/// on that friend) over the mover's friends. Two estimates:
///   * the first version (default): the enemy's guns x `range_factor` of the distance, a rough range rule;
///   * HYDRA_ATTENTION = "oracle" (session 25): the EXCHANGE ORACLE's expected damage of `e` on the friend as both
///     stand (the engine's own to-hit, range, arcs, cover and line of sight), with `e` as a ghost if it has not moved
///     (in its hex, having walked, facing the friend) and the friend where it is now.
fn elsewhere_of(b: &mut Battle, memo: &mut AttentionMemo, e: UnitId, friends: &[UnitId], price: &HashMap<UnitId, f64>, guns: &HashMap<UnitId, f64>) -> f64 {
    let Some(e_xy) = xy(b, e) else { return 0.0 };
    let oracle = !(b.cfg.has("HYDRA_ATTENTION") && b.cfg.s("HYDRA_ATTENTION") == "range");
    let mut most = 0.0f64;
    for &f in friends {
        let Some(f_xy) = xy(b, f) else { continue };
        let dmg = if oracle { memo.damage(b, e, f, e_xy, f_xy) } else { guns.get(&e).copied().unwrap_or(0.0) * range_factor(hex_distance(e_xy, f_xy)) };
        most = most.max(price.get(&f).copied().unwrap_or(1.0) * dmg);
    }
    most
}

/// One decision's store of `attention_damage` figures (speed only, 2026-11-19: building a `MoveEvaluator` for every
/// enemy-friend pair, again for every play-out spot, was ~78% of a 12 v 12 Hydra battle). The play-out poses only a few
/// responders per spot, so most pairs stand exactly as they did for the last spot. A figure is reused when both units
/// stand as they did (hex, facing, how they moved, heat of moving, moved yet): the estimate reads nothing else that a pose
/// changes, with one exception - a push's worth asks whether the hex behind the target is taken (`physical.rs`,
/// `domino::occupant`), which only matters when the two are adjacent, so adjacent pairs are always worked out afresh.
/// Lives for the phase (2026-12-22; it was one decision): the key adds `move_select::fd_fingerprint` of the two units, so damage, heat and falls change it. Set BTSIM_HYDRA_MEMO_CHECK=1 to recompute
/// every reused figure and stop on any difference (the cross-check used to accept this).
type PoseSig = (Option<String>, String, String, i64, i64, i64, bool);

#[derive(Default)]
pub(crate) struct AttentionMemo {
    figures: HashMap<(UnitId, UnitId, PoseSig, PoseSig, u64), f64>,
}

fn pose_sig(b: &Battle, u: UnitId) -> PoseSig {
    let m = &b.units[u];
    (m.hex.clone(), m.facing.clone(), m.move_mode.clone(), m.move_fc, m.mp_spent, m.movement_heat, m.moved_this_turn)
}

impl AttentionMemo {
    fn damage(&mut self, b: &mut Battle, e: UnitId, f: UnitId, e_xy: (i64, i64), f_xy: (i64, i64)) -> f64 {
        if hex_distance(e_xy, f_xy) <= 1 {
            return attention_damage(b, e, f, e_xy, f_xy);
        }
        let key = (e, f, pose_sig(b, e), pose_sig(b, f), move_select::fd_fingerprint(b, e, f));
        if let Some(&v) = self.figures.get(&key) {
            if memo_check() {
                let fresh = attention_damage(b, e, f, e_xy, f_xy);
                assert!(fresh.to_bits() == v.to_bits(), "Hydra attention memo differs: {} on {}: kept {} fresh {}", e, f, v, fresh);
            }
            return v;
        }
        let v = attention_damage(b, e, f, e_xy, f_xy);
        self.figures.insert(key, v);
        v
    }
}

fn memo_check() -> bool {
    static CHECK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CHECK.get_or_init(|| std::env::var("BTSIM_HYDRA_MEMO_CHECK").is_ok_and(|v| v == "1"))
}

/// The Oracle's expected damage of enemy `e` on friend `f` this turn, both where they stand (see `elsewhere_of`).
fn attention_damage(b: &mut Battle, e: UnitId, f: UnitId, e_xy: (i64, i64), f_xy: (i64, i64)) -> f64 {
    // a friend out of every weapon's reach of the enemy, even after the enemy walks, draws nothing
    if hex_distance(e_xy, f_xy) > move_select::max_range(b, e) + compute_walk_mp(&b.units[e]).max(0) {
        return 0.0;
    }
    let fixed = b.units[e].moved_this_turn || is_immobile(&b.units[e]);
    let key: crate::move_options::StateKey = if fixed {
        let m = &b.units[e];
        let mode: &'static str = match m.move_mode.as_str() {
            "Walk" => "Walk",
            "Run" => "Run",
            "Jump" => "Jump",
            _ => "Stand Still",
        };
        (e_xy.0, e_xy.1, hex_geometry::compass_to_facing(&m.facing).unwrap_or(0), m.move_fc, mode, m.mp_spent)
    } else {
        let walked = compute_walk_mp(&b.units[e]).max(0);
        let facing = if e_xy == f_xy { 0 } else { crate::combat::direction_facing(e_xy, f_xy).unwrap_or(0).rem_euclid(6) };
        (e_xy.0, e_xy.1, facing, walked, if walked > 0 { "Walk" } else { "Stand Still" }, walked)
    };
    let mut ev = MoveEvaluator::new(b, e, f).with_c3(b);
    let prepared = ev.prepare(b, &[key]);
    if prepared.is_empty() {
        return 0.0;
    }
    let m = &b.units[f];
    let (label, facing, fc, mode, mp) = (m.hex.clone().unwrap(), m.facing.clone(), m.move_fc, m.move_mode.clone(), m.mp_spent);
    ev.evaluate(b, &label, &facing, fc, &mode, mp, &prepared, true).iter().map(|c| c.dealt).fold(0.0, f64::max)
}

/// WAITING (switch HYDRA_WAITING, session 25): a unit may decline battle at most this many turns in a row.
const MAX_WAITS: i64 = 2;
/// The best spots to wait at that are played out beside the trades, at most (HYDRA_HOLDS; 0: a wait is rated from the exchange table,
/// as before 2026-12-22).
const PLAYED_HOLDS: usize = 4;

/// A friend this many hexes further from the enemy than the mover is still COMING (the mover is out ahead of it).
const BEHIND: i64 = 3;

/// Is a friend still COMING: not on the board yet, or on it, able to move, and at least BEHIND hexes further from its
/// nearest enemy than the mover is from its own (so the mover is out in front of its line)? Returns (any coming, the board
/// positions of those on the board). First try (out of every enemy's reach, `legate::can_matter`) never held in the mirror
/// match-ups: both forces enter together and all are in reach from the first turn.
fn coming_friends(b: &mut Battle, mover: UnitId, enemies: &[UnitId]) -> (bool, Vec<(i64, i64)>) {
    let nearest = |b: &Battle, p: (i64, i64)| enemies.iter().filter_map(|e| xy(b, *e)).map(|q| hex_distance(p, q)).min().unwrap_or(0);
    let Some(m) = xy(b, mover) else { return (false, Vec::new()) };
    let front = nearest(b, m);
    let mut any = false;
    let mut at = Vec::new();
    let friends: Vec<UnitId> = crate::forces::standing(b).into_iter().filter(|u| *u != mover && b.units[*u].team == b.units[mover].team).collect();
    for f in friends {
        match xy(b, f) {
            None => any = true,
            Some(p) => {
                if !is_immobile(&b.units[f]) && nearest(b, p) >= front + BEHIND {
                    any = true;
                    at.push(p);
                }
            }
        }
    }
    (any, at)
}

/// THE REPLY's budget: about this many "what would it answer" searches per move, shared out over the enemies weighed, and
/// never more than REPLY_MAX spots re-scored. Under 2 spots the reply is skipped (a big battle: the table speaks alone).
const REPLY_BUDGET: usize = 64;
const REPLY_MAX: usize = 64;


/// WHERE DAMAGE LANDS: the engine's exposure factors of a unit, in the order front / left / right / rear: how much worse
/// a hit from that side is than one from the front, from the armor and structure left there. Every damage figure in an
/// exchange is multiplied by the factor of the side it arrives on, so a unit turns its weak side away and seeks the
/// enemy's. (2026-11-11 trial, 2 v 2 and 4 v 4 woods, 80 battles each: 69-64 with it, 59-70 without.)
fn soft(e: [f64; 4]) -> [f64; 4] {
    e
}
fn side_ix(s: &str) -> usize {
    match s {
        "front" => 0,
        "left" => 1,
        "right" => 2,
        _ => 3,
    }
}

fn xy(b: &Battle, u: UnitId) -> Option<(i64, i64)> {
    b.units[u].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok())
}

/// The EXCHANGE ORACLE for one enemy: per prepared option, (damage I deal it, damage it deals me). An enemy that has
/// moved is taken where it stands (fixed pose); one that has not is a ghost: in its hex, having walked, turned to face
/// each option.
fn exchange(b: &mut Battle, ev: &mut MoveEvaluator, mover: UnitId, enemy: UnitId, prepared: &[Opt], index: &HashMap<crate::state_key::StateNo, usize>, my_exp: &[f64; 4], its_exp: &[f64; 4]) -> Vec<(f64, f64)> {
    let mut out = vec![(0.0, 0.0); prepared.len()];
    let label = b.units[enemy].hex.clone().unwrap();
    let e_xy = hex_geometry::parse_hex_label(&label).unwrap();
    let fixed = b.units[enemy].moved_this_turn || is_immobile(&b.units[enemy]);
    let mut put = |cands: Vec<crate::move_eval::Candidate>| {
        for c in cands {
            if let Some(&i) = index.get(&c.key4()) {
                out[i] = (c.dealt * its_exp[side_ix(c.side_on_defender)], c.received * my_exp[side_ix(c.side_on_mover)]);
            }
        }
    };
    if fixed {
        let (facing, fc, mode, mp) = (b.units[enemy].facing.clone(), b.units[enemy].move_fc, b.units[enemy].move_mode.clone(), b.units[enemy].mp_spent);
        put(ev.evaluate(b, &label, &facing, fc, &mode, mp, prepared, true));
    } else {
        let walked = compute_walk_mp(&b.units[enemy]).max(0);
        let mode = if walked > 0 { "Walk" } else { "Stand Still" };
        let mut groups: Vec<Vec<Opt>> = vec![Vec::new(); 6];
        for o in prepared {
            let f = if o.hex_xy() == e_xy { 0 } else { crate::combat::direction_facing(e_xy, o.hex_xy()).unwrap_or(0) };
            groups[(f.rem_euclid(6)) as usize].push(o.clone());
        }
        for (f, group) in groups.iter().enumerate() {
            if group.is_empty() {
                continue;
            }
            let compass = hex_geometry::facing_to_compass(f as i64).unwrap();
            put(ev.evaluate(b, &label, compass, walked, mode, walked, group, true));
        }
    }
    indirect_exchange(b, &mut IndirectKept::default(), mover, enemy, prepared, &mut out, my_exp, its_exp);
    let hexes: Vec<(i64, i64)> = prepared.iter().map(|o| o.hex_xy()).collect();
    for (o, hurt) in out.iter_mut().zip(artillery_danger(b, mover, enemy, &hexes)) {
        o.1 = o.1.max(hurt * my_exp[0]); // its heat pays for the shell or for its other weapons, not for both
    }
    out
}

/// The modifier a spotter at `at` (height `h`, attacker movement modifier `amm`) adds to indirect fire on a target at
/// `t` (height `th`): +1 indirect, its movement, +1 as it is assumed to fire too, the terrain along its line (Core p.70).
/// None: it would not see the target.
fn spot_extra(b: &Battle, at: (i64, i64), h: crate::los::Height, amm: i64, t: (i64, i64), th: crate::los::Height) -> Option<i64> {
    let line = crate::move_eval::pair_info(b, at, t, h, th)?;
    line.los.los.then(|| crate::spotting::INDIRECT_MODIFIER + amm + crate::spotting::SPOTTER_ATTACKING_MODIFIER + line.los.modifier)
}

/// The best spotter's modifier among `spotters` (each where it stands; one that has moved this turn at its movement
/// modifier, one still to move at a walk's) for a target at `t`.
fn best_spot_extra(b: &Battle, spotters: &[UnitId], t: (i64, i64), th: crate::los::Height) -> Option<i64> {
    spotters
        .iter()
        .filter_map(|&f| {
            let at = xy(b, f)?;
            let amm = if b.units[f].moved_this_turn { crate::combat::amm_of(&b.units[f], &b.units[f].move_mode) } else { 1 };
            spot_extra(b, at, crate::attack_resolution::los_height(&b.units[f]), amm, t, th)
        })
        .min()
}

/// FIRE FROM OUT OF SIGHT (switch HYDRA_LOBBED, 2026-12-22): does Hydra count a hex an enemy could get a spotter to as spotted, artillery as a
/// danger, and the indirect fire of an enemy that has yet to move?
fn lobbed_counts(b: &Battle) -> bool {
    !(b.cfg.has("HYDRA_LOBBED") && !b.cfg.b("HYDRA_LOBBED"))
}

/// Every hex `u` could end its move in, with the smallest movement modifier it could have there (the attacker's, which a spotter passes on).
fn could_spot_from(b: &mut Battle, u: UnitId) -> std::rc::Rc<Vec<((i64, i64), i64)>> {
    let m = &b.units[u];
    let key = (u, m.hex.clone().unwrap_or_default(), m.facing.clone(), crate::mech_state::compute_running_mp(m));
    if let Some(l) = b.hydra.lookouts.get(&key) {
        return l.clone();
    }
    let mut side = Side::new(b, u, true);
    let mut at: HashMap<(i64, i64), i64> = HashMap::default();
    for o in move_select::opponent_options(b, u, &mut side) {
        let amm = crate::combat::amm_of(&b.units[u], o.4);
        at.entry((o.0, o.1)).and_modify(|a| *a = (*a).min(amm)).or_insert(amm);
    }
    // the easiest spots first: a hex is asked about until one of them sees it
    let mut l: Vec<((i64, i64), i64)> = at.into_iter().collect();
    l.sort_by_key(|(xy, amm)| (*amm, *xy));
    let l = std::rc::Rc::new(l);
    b.hydra.lookouts.insert(key, l.clone());
    l
}

/// A hex an enemy could move to see counts as spotted (the owner, 2026-12-22: "I would consider any hex that could be seen by an enemy as
/// potentially spotted"): the modifiers of the first such spotter, of those still to move. None: no enemy can get a line to it.
fn possible_spot_extra(b: &mut Battle, spotters: &[UnitId], t: (i64, i64), th: crate::los::Height) -> Option<i64> {
    if !lobbed_counts(b) {
        return None;
    }
    let mut best: Option<i64> = None;
    for &f in spotters {
        if b.units[f].moved_this_turn || b.units[f].hex.is_none() {
            continue;
        }
        let h = b.units[f].height_when(false);
        let from = could_spot_from(b, f);
        if let Some(x) = from.iter().filter(|(at, _)| *at != t).find_map(|(at, amm)| spot_extra(b, *at, h, *amm, t, th)) {
            best = Some(best.map_or(x, |b| b.min(x)));
        }
    }
    best
}

/// The modifiers of the first place a unit yet to move could see `t` from, over standing at a walk (what `artillery_danger` starts from).
fn own_line(b: &mut Battle, u: UnitId, t: (i64, i64), th: crate::los::Height) -> Option<i64> {
    if b.units[u].moved_this_turn {
        return None;
    }
    let h = b.units[u].height_when(false);
    let near = crate::weapon_profiles::ARROW_RANGE.0;
    let from = could_spot_from(b, u);
    from.iter().filter(|(at, _)| hex_distance(*at, t) >= near).find_map(|(at, amm)| crate::move_eval::pair_info(b, *at, t, h, th).filter(|l| l.los.los).map(|l| l.los.modifier + amm - 1))
}

/// ARTILLERY AT THE HEX (Core pp.182-183; the owner, 2026-12-22, on units that wait: "What happens if an enemy decides to use indirect fire or
/// artillery"). Arrow IV, Thumper and Sniper are fired at a hex, so the evaluator, which weighs shots at a unit, read 0 for them everywhere.
/// Here each of the enemy's launchers with a round left counts for what it is expected to do to a unit in the hex (the callers take that or its
/// other fire, whichever is more: one heat budget pays for one of them): Gunnery + 4, its movement and
/// the line's terrain, or the spotter's modifiers where it has no line itself (a spotter it has or could have: `possible_spot_extra`); never the
/// target's movement. A hit is the full damage; a miss by 1 or 2 lands next door and is the splash. 7 to 17 hexes, give or take the enemy's own
/// walk while it has yet to move.
fn artillery_danger(b: &mut Battle, mover: UnitId, enemy: UnitId, hexes: &[(i64, i64)]) -> Vec<f64> {
    let mut out = vec![0.0; hexes.len()];
    if !lobbed_counts(b) {
        return out;
    }
    if b.units[enemy].shutdown || is_immobile(&b.units[enemy]) && crate::mech_state::all_crew_unconscious(&b.units[enemy]) {
        return out;
    }
    let gone = crate::ammo::unavailable_weapons(&b.units[enemy]);
    let mut shells: Vec<(f64, f64)> = Vec::new();
    for w in crate::damage_resolution::get_weapons(&b.units[enemy]) {
        if !gone.contains(&w) && crate::weapon_profiles::is_arrow(b, enemy, w) {
            shells.push((crate::weapon_profiles::arrow_damage(b, enemy, w) as f64, crate::weapon_profiles::splash(b, enemy, w) as f64));
        }
    }
    let Some(e_xy) = xy(b, enemy) else { return out };
    if shells.is_empty() {
        return out;
    }
    let e_h = crate::attack_resolution::los_height(&b.units[enemy]);
    let m_h = b.units[mover].height_when(false);
    let their_friends: Vec<UnitId> = crate::forces::standing(b).into_iter().filter(|&f| f != enemy && b.units[f].team == b.units[enemy].team && b.units[f].hex.is_some() && !b.units[f].shutdown).collect();
    let (slack, amm) = if b.units[enemy].moved_this_turn || is_immobile(&b.units[enemy]) {
        (0, crate::combat::amm_of(&b.units[enemy], &b.units[enemy].move_mode))
    } else {
        (compute_walk_mp(&b.units[enemy]).max(0), 1)
    };
    // one launcher shells one hex: each of the side's units carries its share of it (without this all of a lance ran from the same shell)
    let targets = crate::forces::standing(b).into_iter().filter(|&u| b.units[u].team == b.units[mover].team && b.units[u].hex.is_some()).count().max(1) as f64;
    let (near, far) = crate::weapon_profiles::ARROW_RANGE;
    let base = b.units[enemy].gunnery + crate::weapon_profiles::ARROW_TN + amm + b.units[enemy].heat_fire_modifier;
    let mut at: HashMap<(i64, i64), f64> = HashMap::default();
    for (i, &to) in hexes.iter().enumerate() {
        let hurt = match at.get(&to) {
            Some(v) => *v,
            None => {
                let d = hex_distance(to, e_xy);
                let mut hurt = 0.0;
                if d + slack >= near && d - slack <= far {
                    let line = crate::move_eval::pair_info(b, to, e_xy, m_h, e_h);
                    let extra = match line {
                        Some(l) if l.los.los => Some(l.los.modifier),
                        // the launcher itself may yet walk to where it sees the hex, or a friend spots it
                        _ => own_line(b, enemy, to, m_h).or_else(|| best_spot_extra(b, &their_friends, to, m_h).or_else(|| possible_spot_extra(b, &their_friends, to, m_h))),
                    };
                    if let Some(x) = extra {
                        let hit = crate::combat::hit_probability(base + x);
                        let close = crate::combat::hit_probability(base + x - 2) - hit;
                        let share = crate::artillery::splash_share(&b.board, to, m_h); // (a shell next door may not reach it: Core p.181)
                        hurt = shells.iter().map(|(full, splash)| hit * full + close * share * splash).sum::<f64>() / targets;
                    }
                }
                at.insert(to, hurt);
                hurt
            }
        };
        out[i] = hurt;
    }
    out
}

/// The indirect-fire estimates of one pair of units (`move_select::IndirectProfile`; None: no indirect weapons), kept while neither
/// unit's state changes: by (the attacker's movement modifier, the target's, the spotting modifiers).
#[derive(Default)]
struct IndirectKept {
    dealt: HashMap<(i64, i64, i64), Option<crate::move_select::IndirectProfile>>,
    theirs: HashMap<(i64, i64, i64), Option<crate::move_select::IndirectProfile>>,
    hidden: HashMap<(UnitId, i64, i64, i64), Option<crate::move_select::IndirectProfile>>,
}

/// INDIRECT FIRE IN THE EXCHANGE (2026-11-21; the owner: think about "how would I program the desired outcome"). The engine's
/// evaluator prices direct fire only, so a hex with no line of sight to `enemy` used to read 0 dealt and 0 received: a
/// hidden LRM boat did nothing, and hiding was perfectly safe even from enemy LRMs with a spotter. Here (Core p.70):
///   * DEALT from a hidden hex: the mover's indirect weapons, if a friend sees the enemy now (the best such spotter's
///     modifiers; it is assumed to spot, as Hydra's spot plan then decides by price);
///   * RECEIVED in a hidden hex: the enemy's indirect weapons, if one of its friends sees that hex or could move to see it;
///   * SPOTTING from a hex that sees the enemy: when no friend sees it now, the indirect damage this unit's line would
///     open for each hidden friend (one that sees no enemy at all where it stands: the LRM boat waiting for a spotter),
///     added to what the hex deals the enemy.
/// Friends and the enemy's friends are taken where they stand (as the rest of the Mover takes unmoved units). A unit
/// with no indirect weapons, or a battle with none, is untouched.
fn indirect_exchange(b: &mut Battle, kept: &mut IndirectKept, mover: UnitId, enemy: UnitId, prepared: &[Opt], out: &mut [(f64, f64)], my_exp: &[f64; 4], its_exp: &[f64; 4]) {
    let Some(e_xy) = xy(b, enemy) else { return };
    let e_h = crate::attack_resolution::los_height(&b.units[enemy]);
    let m_h = b.units[mover].height_when(false);
    let standing = crate::forces::standing(b);
    let team = b.units[mover].team.clone();
    let alive = |b: &Battle, u: UnitId| b.units[u].hex.is_some() && !b.units[u].shutdown;
    let friends: Vec<UnitId> = standing.iter().copied().filter(|&f| f != mover && b.units[f].team == team && alive(b, f)).collect();
    let their_friends: Vec<UnitId> = standing.iter().copied().filter(|&f| f != enemy && b.units[f].team == b.units[enemy].team && alive(b, f)).collect();
    let enemies: Vec<UnitId> = standing.iter().copied().filter(|&f| b.units[f].team != team && alive(b, f)).collect();
    // movement modifiers as the direct-fire evaluator takes them: the enemy where it stands at its move this turn (one
    // still to move at a walk, as the ghost pose has it); the mover's own per hex below
    let size = |b: &Battle, u: UnitId| crate::mech_state::target_size_modifier(&b.units[u]);
    let (e_tmm, e_amm) = if b.units[enemy].moved_this_turn || is_immobile(&b.units[enemy]) {
        let jump = b.units[enemy].move_mode == "Jump";
        (crate::combat::fc_to_tmm(b.units[enemy].move_fc, jump).unwrap_or(0) + size(b, enemy), crate::combat::amm_of(&b.units[enemy], &b.units[enemy].move_mode))
    } else {
        let walked = compute_walk_mp(&b.units[enemy]).max(0);
        (crate::combat::fc_to_tmm(walked, false).unwrap_or(0) + size(b, enemy), crate::combat::amm_of(&b.units[enemy], if walked > 0 { "Walk" } else { "Stand Still" }))
    };
    // the friend's spot of this enemy now (the same for every hidden hex of the mover)
    let our_spot = best_spot_extra(b, &friends, e_xy, e_h);
    // the hidden friends a spot of this enemy would serve (only when no friend sees it now)
    let mut hidden: Vec<(UnitId, i64)> = Vec::new();
    if our_spot.is_none() {
        for &f in &friends {
            let Some(f_xy) = xy(b, f) else { continue };
            let f_h = crate::attack_resolution::los_height(&b.units[f]);
            let sees_any = enemies.iter().any(|&e| xy(b, e).is_some_and(|p| crate::move_eval::pair_info(b, f_xy, p, f_h, crate::attack_resolution::los_height(&b.units[e])).is_some_and(|i| i.los.los)));
            if !sees_any && !crate::spotting::indirect_capable(b, f).is_empty() {
                hidden.push((f, hex_distance(f_xy, e_xy)));
            }
        }
    }
    let mut received_at: HashMap<Label, Option<i64>> = HashMap::default();
    for (i, o) in prepared.iter().enumerate() {
        let o_xy = o.hex_xy();
        if o_xy == e_xy {
            continue;
        }
        let Some(line) = crate::move_eval::pair_info(b, o_xy, e_xy, m_h, e_h) else { continue };
        let d = hex_distance(o_xy, e_xy);
        if line.los.los {
            // a hex that sees the enemy: the spot it would give the hidden friends
            for &(f, fd) in &hidden {
                let extra = crate::spotting::INDIRECT_MODIFIER + o.amm + crate::spotting::SPOTTER_ATTACKING_MODIFIER + line.los.modifier;
                // the hidden friend at its move this turn (one still to move, standing still to fire)
                let f_amm = if b.units[f].moved_this_turn { crate::combat::amm_of(&b.units[f], &b.units[f].move_mode) } else { 0 };
                let p = kept.hidden.entry((f, f_amm, e_tmm, extra)).or_insert_with(|| crate::move_select::IndirectProfile::new(b, f, enemy, f_amm, e_tmm, extra));
                if let Some(p) = p.as_mut() {
                    out[i].0 += p.at(b, fd) * its_exp[0];
                }
            }
            continue;
        }
        // a hidden hex: indirect fire both ways
        if let Some(extra) = our_spot {
            let p = kept.dealt.entry((o.amm, e_tmm, extra)).or_insert_with(|| crate::move_select::IndirectProfile::new(b, mover, enemy, o.amm, e_tmm, extra));
            if let Some(p) = p.as_mut() {
                out[i].0 += p.at(b, d) * its_exp[0];
            }
        }
        let extra = match received_at.get(&o.label) {
            Some(x) => *x,
            None => {
                let x = best_spot_extra(b, &their_friends, o_xy, m_h).or_else(|| possible_spot_extra(b, &their_friends, o_xy, m_h));
                received_at.insert(o.label.clone(), x);
                x
            }
        };
        if let Some(extra) = extra {
            let p = kept.theirs.entry((e_amm, o.tmm, extra)).or_insert_with(|| crate::move_select::IndirectProfile::new(b, enemy, mover, e_amm, o.tmm, extra));
            if let Some(p) = p.as_mut() {
                out[i].1 += p.at(b, d) * my_exp[0];
            }
        }
    }
}

// =============================================================================================================
// EDGE RISK (the owner, 2026-11-17, after the WHM-6R v JVN-10F study: a third of the Hydra Warhammer's losses were a
// Javelin charging it off the map; a 'Mech displaced off the battlefield is destroyed, Core p.113)
// =============================================================================================================
/// An enemy that has not moved yet and could still charge or jump on this unit: (unit, where, running MP, jumping MP,
/// piloting).
fn would_be_chargers(b: &mut Battle, enemies: &[UnitId]) -> Vec<(UnitId, (i64, i64), i64, i64, i64)> {
    let alive: Vec<UnitId> = enemies.iter().copied().filter(|e| !b.is_destroyed(*e)).collect();
    alive
        .into_iter()
        .filter(|e| {
            let m = &b.units[*e];
            m.hex.is_some() && !m.moved_this_turn && !m.prone && !m.shutdown && !is_immobile(m)
        })
        .map(|e| {
            let m = &b.units[e];
            let run = crate::mech_state::compute_running_mp(m).max(0);
            let jump = crate::water::jump_mp(b, e).max(0); // (from where it stands: no jets under water, Core p.50)
            (e, xy(b, e).unwrap(), run, jump, m.piloting)
        })
        .collect()
}

/// The hex next to `h` in facing direction `d`.
fn beside(h: (i64, i64), d: i64) -> (i64, i64) {
    let (dx, dy) = hex_geometry::FACING_DELTAS[d.rem_euclid(6) as usize];
    let h = hex_geometry::ground(h);
    (h.0 + dx, h.1 + dy)
}

/// The chance that standing at `o` this unit is charged or jumped on (DFA) off the map this turn: the best hit chance of
/// any would-be charger that can reach a hex next to `o` from which the attack's push (attacker's hex -> target's hex,
/// as `charge.rs` / `dfa.rs` displace) leads off the board. Reach is counted in hexes (terrain ignored: the threat is
/// taken at its largest); the hit chance is the attack's to-hit number at its simplest: piloting + the attacker's
/// movement modifier (running +2 for a charge, jumping +3 for a DFA) + this spot's TMM. 0 on a spot no push can clear.
fn edge_risk(b: &Battle, o: &Opt, chargers: &[(UnitId, (i64, i64), i64, i64, i64)]) -> f64 {
    if chargers.is_empty() {
        return 0.0;
    }
    let mut p: f64 = 0.0;
    for d in 0..6i64 {
        // the attacker would stand on the neighbour in direction d and push the other way, (d + 3) mod 6
        // (by coordinates, no hex names built: this is asked of every spot; speed, 2026-12-22)
        let (n_xy, off) = (beside(o.hex_xy(), d), beside(o.hex_xy(), d + 3));
        if b.board.info_xy(n_xy.0, n_xy.1).is_none() || b.board.info_xy(off.0, off.1).is_some() {
            continue;
        }
        for (_, e_xy, run, jump, piloting) in chargers {
            let dist = hex_distance(*e_xy, n_xy);
            if *run >= 0 && dist <= *run {
                p = p.max(crate::combat::hit_probability(piloting + 2 + o.tmm));
            }
            if *jump > 0 && dist <= *jump {
                p = p.max(crate::combat::hit_probability(piloting + 3 + o.tmm));
            }
        }
    }
    p
}

/// The movement pick for a Hydra unit and the note the log prints. `other` is the foe the engine named (used only where
/// the engine's own helpers want one).
pub fn choose_movement(b: &mut Battle, mover: UnitId, other: UnitId, moves_first: bool, standup_mp: Option<i64>, entry_edge: Option<&[String]>) -> (Option<Pick>, String) {
    // HYDRA_CHECK (playout::Witness): thinking must leave the battle exactly as it found it - no dice, no log, no state.
    // Not around the hand-off before any enemy is on the board: that is Gladiator's march, whose tie-break is a real,
    // seeded random choice (move_select::Ties), not thinking.
    let any_enemy_here = crate::forces::enemies_of(b, mover).into_iter().any(|e| b.units[e].hex.is_some());
    let witness = if any_enemy_here { crate::playout::Witness::take(b) } else { None };
    let mut memo = std::mem::take(&mut b.hydra.attn);
    let out = choose_movement_inner(b, &mut memo, mover, other, moves_first, standup_mp, entry_edge);
    b.hydra.attn = memo;
    if let Some(w) = witness {
        w.check(b, &format!("Hydra's move choice for {}", b.units[mover].side_name.clone().unwrap_or_default()));
    }
    out
}

fn choose_movement_inner(b: &mut Battle, memo: &mut AttentionMemo, mover: UnitId, other: UnitId, moves_first: bool, standup_mp: Option<i64>, entry_edge: Option<&[String]>) -> (Option<Pick>, String) {
    let enemies: Vec<UnitId> = crate::forces::enemies_of(b, mover).into_iter().filter(|e| b.units[*e].hex.is_some()).collect();
    if enemies.is_empty() {
        // nobody to weigh yet (the enemy has not entered): the engine's march toward its edge
        let mut ties = move_select::Ties { recorded: None, missed: false };
        return move_select::choose(b, mover, other, moves_first, standup_mp, entry_edge, &mut ties);
    }
    let mut me = Side::new(b, mover, standup_mp.is_none());
    let exclude = move_options::occupied_hexes(b, mover, other);
    let (options, notes) = move_options::reduced_options(b, mover, &exclude, standup_mp, entry_edge);
    me.notes = notes;
    let prepared = move_options::prepare_options(b, mover, &options);
    if prepared.is_empty() {
        return (None, "no reachable spot".into());
    }
    let mut index: HashMap<crate::state_key::StateNo, usize> = HashMap::default();
    for (i, o) in prepared.iter().enumerate() {
        index.insert(o.key4(), i);
    }

    let (mine, theirs) = ledger(b, mover);
    let price = prices_with(&mine, &theirs, &Shape::of(b));
    let my_price = price.get(&mover).copied().unwrap_or(1.0);
    let guns: HashMap<UnitId, f64> = theirs.iter().map(|e| (e.unit, e.guns)).collect();

    // only the enemies that can matter this turn are asked about; never none
    let mut relevant: Vec<UnitId> = enemies.iter().copied().filter(|e| b.units[mover].hex.is_none() || crate::legate::can_matter(b, mover, *e)).collect();
    if relevant.is_empty() {
        let near = enemies.iter().copied().min_by_key(|e| match (xy(b, mover), xy(b, *e)) {
            (Some(m), Some(t)) => hex_distance(m, t),
            _ => 0,
        });
        relevant.extend(near);
    }

    let n = prepared.len();
    let my_exp = soft(me.exposure);
    let friends: Vec<UnitId> = mine.iter().map(|e| e.unit).filter(|u| *u != mover && b.units[*u].hex.is_some()).collect();
    // one exchange table per enemy weighed: (enemy, its price, what else it could shoot at, per option (dealt, received))
    let mut tables: Vec<(UnitId, f64, f64, Vec<(f64, f64)>)> = Vec::new();
    // the evaluators made on the way (this unit against each enemy; each enemy that answers against this unit): the look ahead goes on with them
    let mut evs: Evaluators = Default::default();
    for &e in &relevant {
        let its_exp = soft(Side::new(b, e, true).exposure);
        let mut ev = MoveEvaluator::new(b, mover, e).with_c3(b);
        let table = exchange(b, &mut ev, mover, e, &prepared, &index, &my_exp, &its_exp);
        evs.0.insert(e, ev);
        let p_e = price.get(&e).copied().unwrap_or(1.0);
        // what else this enemy could be shooting at: its best friend-target (the attention share)
        let elsewhere = elsewhere_of(b, memo, e, &friends, &price, &guns);
        tables.push((e, p_e, elsewhere, table));
    }
    // (gain, the enemy it is on, cost) of option i; `instead` swaps one enemy's line of the table for a modeled reply
    let weigh = |i: usize, instead: Option<(UnitId, (f64, f64))>| -> (f64, Option<UnitId>, f64) {
        let (mut gain, mut on, mut cost) = (0.0f64, None, 0.0f64);
        for (e, p_e, elsewhere, table) in &tables {
            let (dealt, received) = match instead {
                Some((r, x)) if r == *e => x,
                _ => table[i],
            };
            let g = p_e * dealt;
            if g > gain {
                gain = g;
                on = Some(*e);
            }
            let hurt = my_price * received;
            if hurt > 0.0 {
                cost += hurt * hurt / (hurt + elsewhere);
            }
        }
        (gain, on, cost)
    };
    // risk = the fall chance of getting there, priced; plus the chance of being charged or jumped off the map from there by an
    // enemy still to move, times this unit's whole remaining strength, priced. ALWAYS ON (the owner, 2026-11-17: "Avoiding the
    // edge should be mandatory for Hydra with no way to turn it off"; the HYDRA_EDGE_RISK switch of that morning is gone)
    let chargers = would_be_chargers(b, &enemies);
    let my_whole = crate::attack_resolution::total_hp(&b.units[mover]).f();
    let risks: Vec<f64> = prepared.iter().map(|o| my_price * (me.psr_for_opt(b, o) + edge_risk(b, o, &chargers) * my_whole)).collect();
    // THE SCORE of a spot: what it does to my team's rate of exchange over a typical turn,
    //     (d0 + gain) / (r0 + cost + risk)
    // d0 / r0 = what my whole team (this unit included) deals / takes in a typical turn, priced. In a big force one
    // unit's trade is small next to d0 and r0, and the score asks "is this trade better than the team's average?". In a
    // duel d0 and r0 are this unit's own typical turn, which keeps the score from chasing a tiny free shot over a solid
    // trade. A side that waits scores d0 / r0, so stalling never beats a fair trade.
    let mean = |side: &[Entry]| side.iter().map(|e| price.get(&e.unit).copied().unwrap_or(1.0)).sum::<f64>() / side.len().max(1) as f64;
    // A side that can keep out of the enemy's reach is measured by the turn it can keep, not by both sides' guns at their best range (hydra_range.rs)
    let kept = if crate::hydra_range::is_on(b) { crate::hydra_range::typical_turn(b, &mine, &theirs) } else { None };
    // ... and otherwise by the exchange at the ranges the two sides stand at now, not every gun at its best range (hydra_range::present_turn)
    let present = if kept.is_none() && crate::hydra_range::present_is_on(b) { crate::hydra_range::present_turn(b, &mine, &theirs) } else { None };
    let (my_fire, its_fire) = kept.or(present).unwrap_or_else(|| (mine.iter().map(|e| e.guns).sum(), theirs.iter().map(|e| e.guns).sum()));
    let d0 = STEP_FIRE * mean(&theirs) * my_fire;
    let r0 = STEP_FIRE * mean(&mine) * its_fire;
    let rate = |g: f64, c: f64, risk: f64| (d0 + g) / (r0 + c + risk).max(1e-9);
    // More enemies still to move than the play-out answers for: a side that keeps the range looks at what each of them could come and do
    let wary = kept.is_some() && tables.iter().filter(|t| crate::hydra_range::may_come(b, t.0)).count() > PLAYOUT_RESPONDERS;
    let mut dread = vec![0.0f64; n];
    let mut fear: HashMap<UnitId, Vec<f64>> = HashMap::default(); // per such enemy, what it could do to each spot (priced)
    if wary {
        for (e, _, elsewhere, table) in &tables {
            if !crate::hydra_range::may_come(b, *e) {
                continue;
            }
            let at = xy(b, *e).unwrap();
            let could = crate::hydra_range::could_do(b, *e, mover, prepared.iter().map(|o| (hex_distance(o.hex_xy(), at), o.tmm)));
            let share = |hurt: f64| if hurt > 0.0 { hurt * hurt / (hurt + elsewhere) } else { 0.0 };
            let could: Vec<f64> = could.into_iter().map(|then| share(my_price * then * my_exp[0])).collect();
            for ((i, now), then) in table.iter().enumerate().zip(&could) {
                dread[i] += (then - share(my_price * now.1)).max(0.0);
            }
            fear.insert(*e, could);
        }
    }
    let mut scored: Vec<(f64, usize)> = Vec::new();
    let mut guarded: Vec<(f64, usize)> = Vec::new(); // the same spots, by what could come at them
    let mut ranked: Vec<(f64, usize)> = Vec::new();
    let mut cost = vec![0.0f64; n];
    let mut gains = vec![0.0f64; n];
    for i in 0..n {
        let (g, _, c) = weigh(i, None);
        cost[i] = c;
        gains[i] = g;
        if g > 0.0 {
            scored.push((rate(g, c, risks[i]), i));
            if wary {
                guarded.push((rate(g, c + dread[i], risks[i]), i));
            }
        }
        ranked.push((rate(g, c, risks[i]), i));
    }
    ranked.sort_by(|x, y| crate::fcmp::fcmp(y.0, x.0).then(x.1.cmp(&y.1)));
    scored.sort_by(|x, y| crate::fcmp::fcmp(y.0, x.0).then(x.1.cmp(&y.1)));
    guarded.sort_by(|x, y| crate::fcmp::fcmp(y.0, x.0).then(x.1.cmp(&y.1)));

    // THE REPLY: an enemy that has not moved will answer this move. For the best few spots (one per hex), the unmoved
    // enemy that weighs most on them (the rival) is given its best answer, and the spots are scored again against it.
    let mut reply_note = String::new();
    let mut best: Option<(f64, usize, Option<(UnitId, (f64, f64))>)> = scored.first().map(|(s, i)| (*s, *i, None));
    // S5a: the judged lines of the chosen spot (per enemy (dealt, received), per enemy "elsewhere"), for the note
    let mut best_lines: Option<(HashMap<UnitId, (f64, f64)>, HashMap<UnitId, f64>)> = None;
    // WAITING (below): may this unit decline battle this turn - (the turn, waits in a row so far, where the friends still coming are)
    let may_wait: Option<(i64, i64, Vec<(i64, i64)>)> = if entry_edge.is_none() && !(b.cfg.has("HYDRA_WAITING") && !b.cfg.b("HYDRA_WAITING")) {
        let turn = b.units[mover].turn_number;
        let streak = match b.hydra.waited.get(&mover) {
            Some(&(t, k)) if t == turn => k - 1,
            Some(&(t, k)) if t == turn - 1 => k,
            _ => 0,
        };
        let (coming, at) = if streak < MAX_WAITS { coming_friends(b, mover, &enemies) } else { (false, vec![]) };
        coming.then_some((turn, streak, at))
    } else {
        None
    };
    // the spots to wait at that were played out: (rate, option); None when there was no play-out
    let mut held: Option<Vec<(f64, usize)>> = None;
    let unmoved: Vec<UnitId> = relevant.iter().copied().filter(|e| !(b.units[*e].moved_this_turn || is_immobile(&b.units[*e]))).collect();
    let depth = (REPLY_BUDGET / relevant.len().max(1)).min(REPLY_MAX);
    if !(b.cfg.has("HYDRA_PLAYOUT") && b.cfg.s("HYDRA_PLAYOUT") == "reply") {
        // S5a, THE MOVEMENT PLAY-OUT (INTEGRATION__HYDRA.md Section 6), in place of the reply below.
        if !scored.is_empty() || tables.iter().all(|t| t.2 <= 0.0) {
            let alone = tables.iter().all(|t| t.2 <= 0.0);
            // every spot in rank order, one per hex; the play-out keeps as many as its budget allows. When wary, turn about with the spots that are
            // best against what could come, or the play-out would only see the ones that look safe because nobody has moved yet
            let mut short: Vec<usize> = Vec::new();
            let mut orders: Vec<std::slice::Iter<(f64, usize)>> = vec![if alone { ranked.iter() } else { scored.iter() }];
            if wary {
                orders.push(guarded.iter());
            }
            let mut turn = 0;
            while !orders.is_empty() && short.len() < PLAYOUT_BUDGET {
                turn %= orders.len();
                match orders[turn].find(|(_, i)| !short.iter().any(|j| prepared[*j].hex_xy() == prepared[*i].hex_xy())) {
                    Some((_, i)) => {
                        short.push(*i);
                        turn += 1;
                    }
                    None => {
                        drop(orders.remove(turn));
                    }
                }
            }
            // the best spots to wait at are played out with the rest, in their place in the order
            let played_holds = if b.cfg.has("HYDRA_HOLDS") { b.cfg.i("HYDRA_HOLDS").max(0) as usize } else { PLAYED_HOLDS };
            if may_wait.is_some() && !alone && played_holds > 0 {
                let mut holds: Vec<usize> = Vec::new();
                for (_, i) in &ranked {
                    if gains[*i] <= 0.0 && !short.iter().chain(&holds).any(|j| prepared[*j].hex_xy() == prepared[*i].hex_xy()) {
                        holds.push(*i);
                        if holds.len() == played_holds {
                            break;
                        }
                    }
                }
                for (k, i) in holds.into_iter().enumerate() {
                    short.insert((2 * k + 1).min(short.len()), i); // among the first, so the play-out's budget reaches them
                }
            }
            let mut ahead: Vec<Ahead> = Vec::new();
            let po = playout(b, memo, &fear, mover, &friends, &prepared, &short, &tables, &price, &guns, my_price, &my_exp, &mut evs);
            if let Some((note, scored_short)) = po {
                best = None;
                let mut waits = Vec::new();
                for (i, lines, elsewhere, ended) in scored_short {
                    let (g, _, c) = weigh_lines(&tables, &lines, &elsewhere, my_price, i);
                    let sc = rate(g, c, risks[i]);
                    if gains[i] <= 0.0 && !alone {
                        waits.push((sc, i));
                        continue;
                    }
                    ahead.push(Ahead { rate: sc, option: i, gain: g, cost: c, ended, elsewhere: elsewhere.clone() });
                    if best.is_none_or(|(bs, _, _)| sc > bs) {
                        best = Some((sc, i, None));
                        best_lines = Some((lines, elsewhere));
                    }
                }
                reply_note = note;
                held = (played_holds > 0).then_some(waits);
            } else {
                ahead = short.iter().map(|&i| { let (g, _, c) = weigh(i, None); Ahead { rate: rate(g, c, risks[i]), option: i, gain: g, cost: c, ended: Vec::new(), elsewhere: HashMap::default() } }).collect();
            }
            // the next turn's ground: only for the last (or only) unit of its side (in teams it gained nothing, see LOOKAHEAD_WAITS)
            let looks = mine.len() == 1;
            if let Some((sc, i)) = if looks { look_ahead(b, mover, &prepared, ahead, &tables, my_price, d0, r0, &risks, evs) } else { None } {
                if best.is_none_or(|(_, bi, _)| bi != i) {
                    best = Some((sc, i, None));
                    best_lines = None;
                    reply_note.push_str("; the next turn's ground decided");
                }
            }
        }
    } else if !unmoved.is_empty() && depth >= 2 && !scored.is_empty() {
        let mut short: Vec<usize> = Vec::new();
        // a unit alone (no friend any weighed enemy could turn on) may also stand where it deals nothing
        let alone = tables.iter().all(|t| t.2 <= 0.0);
        for (_, i) in if alone { &ranked } else { &scored } {
            if !short.iter().any(|j| prepared[*j].hex_xy() == prepared[*i].hex_xy()) {
                short.push(*i);
                if short.len() == depth {
                    break;
                }
            }
        }
        let weight_of = |e: UnitId| -> f64 {
            let (_, p_e, _, table) = tables.iter().find(|t| t.0 == e).unwrap();
            short.iter().map(|i| p_e * table[*i].0 + my_price * table[*i].1).sum()
        };
        let rival = unmoved.iter().copied().max_by(|x, y| crate::fcmp::fcmp(weight_of(*x), weight_of(*y)).then(y.cmp(x))).unwrap();
        let p_r = price.get(&rival).copied().unwrap_or(1.0);
        let mut them = Side::new(b, rival, true);
        let rival_exp = soft(them.exposure);
        let replies = move_select::opponent_options(b, rival, &mut them);
        let mut ev2 = MoveEvaluator::new(b, rival, mover).with_c3(b);
        let prepared2 = ev2.prepare(b, &replies);
        best = None;
        for &i in &short {
            let o = &prepared[i];
            // the rival's answer: the most (damage on me at my price - damage on it at its price), seen from its seat
            let mut answer: Option<(f64, (f64, f64))> = None;
            for c in ev2.evaluate(b, &o.label, o.facing_compass, o.fc, o.mode, o.mp_spent, &prepared2, true) {
                let (hits_me, hits_it) = (c.dealt * my_exp[side_ix(c.side_on_defender)], c.received * rival_exp[side_ix(c.side_on_mover)]);
                let v = my_price * hits_me - p_r * hits_it;
                if answer.is_none_or(|(a, _)| v > a) {
                    answer = Some((v, (hits_it, hits_me)));
                }
            }
            let instead = Some((rival, answer.map_or((0.0, 0.0), |(_, x)| x)));
            let (g, _, c) = weigh(i, instead);
            let s = rate(g, c, risks[i]);
            if best.is_none_or(|(bs, _, _)| s > bs) {
                best = Some((s, i, instead));
            }
        }
        reply_note = format!("; {} spots re-scored against {}'s best answer", short.len(), b.units[rival].side_name.clone().unwrap_or_default());
    }
    // S4, MOVEMENT ATTACKS (switch HYDRA_MOVEMENT_ATTACKS, session 25): a charge or a death from above on an enemy that
    // has already moved (or cannot move; Core pp.78-79), priced like any other spot: its exchange with that enemy is the
    // attack's expected damage both ways (self-damage and a missed DFA's fall included, movement_attacks::values) plus
    // the ranged fire from the attack hex; every other weighed enemy's line is the Oracle's at the attack hex.
    if entry_edge.is_none() && !(b.cfg.has("HYDRA_MOVEMENT_ATTACKS") && !b.cfg.b("HYDRA_MOVEMENT_ATTACKS")) {
        let normal = best.map(|(s, _, _)| s);
        if let Some((sc, pick, note)) = movement_attack(b, mover, &mut me, standup_mp, &tables, my_price, &my_exp, d0, r0) {
            if normal.is_none_or(|ns| sc > ns) {
                return (Some(pick), format!("Hydra: {} - rate {:.3} beats {}", note, sc, normal.map_or("nothing".to_string(), |ns| format!("{:.3}", ns))));
            }
        }
    }
    // WAITING (switch HYDRA_WAITING, session 25): the Mover never refuses battle by default. With the switch, while a friend is
    // still coming, the unit may take a spot that deals nothing, scored like any other ((d0 + 0) / (r0 + cost + risk): only a spot
    // no weighed enemy can punish much beats a trade); among equals, the one nearest a coming friend. At most MAX_WAITS turns in a
    // row, so the battle still gets fought. LIKE WITH LIKE (2026-12-22): where the trades were played out, so are the best spots
    // to wait at. Before, a wait was rated against the enemies as they stood while a trade was rated against their answers, so a
    // unit "waited" where the next enemy to move walked up to it; the wait then needed the best trade to be under the team's
    // typical turn as well, a guard it no longer needs.
    if let (Some((best_rate, _, _)), Some((turn, streak, at))) = (best, may_wait) {
        if held.is_some() || best_rate < d0 / r0.max(1e-9) {
            let near = |i: usize| at.iter().map(|p| hex_distance(prepared[i].hex_xy(), *p)).min().unwrap_or(0);
            let spots: Vec<(f64, usize)> = held.unwrap_or_else(|| (0..n).filter(|i| gains[*i] <= 0.0).map(|i| (rate(0.0, cost[i], risks[i]), i)).collect());
            let mut hold: Option<(f64, i64, usize)> = None;
            for (r, i) in spots {
                let d = near(i);
                if hold.is_none_or(|(hr, hd, _)| r > hr + 1e-12 || ((r - hr).abs() <= 1e-12 && d < hd)) {
                    hold = Some((r, d, i));
                }
            }
            if let Some((r, _, i)) = hold {
                if r > best_rate {
                    b.hydra.waited.insert(mover, (turn, streak + 1));
                    let note = format!("Hydra: waits for its friends - rate {:.3} holding beats {:.3}, the best trade (team {:.1} / {:.1}; wait {} of {})", r, best_rate, d0, r0, streak + 1, MAX_WAITS);
                    return (Some(prepared[i].pick()), note);
                }
            }
        }
    }
    if let Some((score, i, instead)) = best {
        if kept.is_some() {
            reply_note.push_str("; keeps the range");
        }
        let o = &prepared[i];
        let (g, on, c) = match &best_lines {
            Some((lines, elsewhere)) => weigh_lines(&tables, lines, elsewhere, my_price, i),
            None => weigh(i, instead),
        };
        let on = on.map_or("nobody".to_string(), |e| b.units[e].side_name.clone().unwrap_or_default());
        let note = format!("Hydra: rate {:.3} = (team {:.1} + gain {:.2} on {}) / (team {:.1} + cost {:.2} + risk {:.2}) ({} of {} enemies weighed, {} spots{})", score, d0, g, on, r0, c, risks[i], relevant.len(), enemies.len(), n, reply_note);
        return (Some(o.pick()), note);
    }

    // no spot deals damage: close on the highest-priced enemy among the nearest, by the least costly route
    let m_xy = xy(b, mover);
    let goal = enemies
        .iter()
        .copied()
        .max_by(|x, y| {
            let key = |e: UnitId| price.get(&e).copied().unwrap_or(1.0) / (1.0 + m_xy.map_or(0, |m| hex_distance(m, xy(b, e).unwrap())) as f64);
            crate::fcmp::fcmp(key(*x), key(*y)).then(y.cmp(x))
        })
        .unwrap();
    let goal_xy = xy(b, goal).unwrap();
    let goal_name = b.units[goal].side_name.clone().unwrap_or_default();
    if let Some(o) = move_select::closing_fallback(b, mover, goal, &me, &prepared, goal_xy, &|_| 0.0, None) {
        return (Some(o.pick()), format!("Hydra: no spot deals damage - closes on {}", goal_name));
    }
    let mut pick: Option<(f64, usize)> = None;
    for i in 0..n {
        let o = &prepared[i];
        let v = -(hex_distance(o.hex_xy(), goal_xy) as f64) - cost[i] - my_price * me.psr_for_opt(b, o) + 0.01 * o.tmm as f64;
        if pick.is_none_or(|(s, _)| v > s) {
            pick = Some((v, i));
        }
    }
    let o = &prepared[pick.unwrap().1];
    (Some(o.pick()), format!("Hydra: no spot deals damage - nearest safe spot to {}", goal_name))
}

// =============================================================================================================
// THE NEXT TURN'S GROUND (switch HYDRA_LOOKAHEAD, 2026-12-22)
// =============================================================================================================
/// A candidate spot for the look ahead: its rate this turn, option index, gain, cost, where the units still to move are expected
/// to end, and what else each enemy could shoot at then.
struct Ahead {
    rate: f64,
    option: usize,
    gain: f64,
    cost: f64,
    ended: Vec<(UnitId, crate::playout::Pose)>,
    elsewhere: HashMap<UnitId, f64>,
}

/// The evaluators of one move decision: this unit against an enemy, by enemy; an enemy against this unit, by enemy.
type Evaluators = (HashMap<UnitId, MoveEvaluator>, HashMap<UnitId, MoveEvaluator>);

/// The enemies one look ahead weighs: the nearest to the spot, at most this many.
const LOOKAHEAD_FOES: usize = 4;
/// The best spots of this turn it looks at, at most (12 and 30 did no better in duels).
const LOOKAHEAD_SPOTS: usize = 8;
/// How much of this turn it may give up for the next: only spots whose rate is within this share of the best one are looked at.
/// Next turn's promise is a guess, and without this limit a unit that can always get somewhere better next turn (a jumper) paid
/// for it every turn and never collected: the Griffin duel went 44 - 73, with it 67 - 49 (INTEGRATION__HYDRA.md "Making the enemy come").
const LOOKAHEAD_BAND: f64 = 0.05;
/// A spot that deals less than this part of the best spot's damage is a wait: the unit holds its fire for a better exchange.
const LOOKAHEAD_FIRE: f64 = 0.5;
/// How many waits a unit has in one battle. Making the enemy come is most of what the look ahead wins (14 duels against Hydra without
/// it: 0 waits level, 3 waits 54%, 8 waits 58%, no limit 58%), but two Hydras with no limit hid from each other to the turn cap.
/// In a team it won nothing, neither for each unit by itself nor for the whole team until first contact, so there it is not used.
const LOOKAHEAD_WAITS: i64 = 8;

/// The best few spots of this turn, scored again with what the NEXT turn offers from there. A spot is where the unit stands
/// when the next Movement Phase opens; one step of cover or range now can hand the enemy the better ground then. For each
/// of the best spots, with everyone where the play-out left them, the next turn is weighed as a coin toss for Initiative:
///   * half the time the enemies have moved and this unit takes its best spot against all of them (the Mover's own score:
///     the best single gain, the summed cost, each enemy by the share of its attention);
///   * half the time each enemy takes its own best answer to this unit where it stands (the play-out's responder).
/// Each unit sees the others where they stand, having walked, turned to face it (the Mover's ghost). The next turn counts
/// HYDRA_LOOKAHEAD (default 1; 0 turns the look off) of this one in the Mover's own score:
///     (d0 + gain + w x next gain) / (r0 + cost + risk + w x next cost)
#[allow(clippy::too_many_arguments)]
fn look_ahead(b: &mut Battle, mover: UnitId, prepared: &[Opt], mut spots: Vec<Ahead>, tables: &[(UnitId, f64, f64, Vec<(f64, f64)>)], my_price: f64, d0: f64, r0: f64, risks: &[f64], mut evs: Evaluators) -> Option<(f64, usize)> {
    let w = if b.cfg.has("HYDRA_LOOKAHEAD") { b.cfg.f("HYDRA_LOOKAHEAD") } else { 1.0 };
    if w <= 0.0 || spots.len() < 2 {
        return None;
    }
    spots.sort_by(|x, y| crate::fcmp::fcmp(y.rate, x.rate).then(x.option.cmp(&y.option)));
    spots.truncate(LOOKAHEAD_SPOTS);
    let floor = spots[0].rate * (1.0 - LOOKAHEAD_BAND);
    // a spot that gives up more than half of the damage on offer is a WAIT, and a unit has only so many in a battle
    let least = spots[0].gain * LOOKAHEAD_FIRE;
    let turn = b.units[mover].turn_number;
    let mut used = b.hydra.held.get(&mover).copied().unwrap_or((-1, 0));
    if used.0 == turn {
        used.1 -= 1; // asked again in the same turn (a re-planned move): the earlier answer does not count
    }
    let may_wait = used.1 < LOOKAHEAD_WAITS;
    if spots[0].gain <= 0.0 && !may_wait {
        return None;
    }
    spots.retain(|a| a.rate >= floor && (may_wait || a.gain >= least));
    if spots.len() < 2 {
        return None;
    }
    let mut best: Option<(f64, f64, usize)> = None;
    let gain_of: HashMap<usize, f64> = spots.iter().map(|a| (a.option, a.gain)).collect();
    let mut grounds: HashMap<UnitId, (Ground, Ground)> = HashMap::default();
    for a in spots {
        let o = &prepared[a.option];
        let mut poses = crate::playout::Poses::new();
        for (u, p) in &a.ended {
            poses.pose(b, *u, &crate::playout::Pose { moved_this_turn: false, ..p.clone() });
        }
        let mut foes: Vec<(i64, UnitId, f64, f64)> = tables.iter().filter_map(|t| xy(b, t.0).map(|p| (hex_distance(p, o.hex_xy()), t.0, t.1, a.elsewhere.get(&t.0).copied().unwrap_or(t.2)))).collect();
        foes.sort_by_key(|f| (f.0, f.1));
        foes.truncate(LOOKAHEAD_FOES);
        for &(_, e, _, _) in &foes {
            if !a.ended.iter().any(|(u, _)| *u == e) {
                let p = crate::playout::Pose::of(b, e);
                poses.pose(b, e, &crate::playout::Pose { moved_this_turn: false, ..p });
            }
        }
        let here = crate::playout::Pose { hex: Some(o.label.to_string()), facing: o.facing_compass.to_string(), move_mode: o.mode.to_string(), move_fc: o.fc, mp_spent: o.mp_spent, movement_heat: o.move_heat, moved_this_turn: false };
        poses.pose(b, mover, &here);
        let (g2, c2) = next_exchange(b, mover, &foes, &mut grounds, &mut evs, my_price, d0, r0);
        poses.restore(b);
        let v = (d0 + a.gain + w * g2) / (r0 + a.cost + risks[a.option] + w * c2).max(1e-9);
        if best.is_none_or(|(bv, _, _)| v > bv) {
            best = Some((v, a.rate, a.option));
        }
    }
    if best.is_some_and(|(_, _, i)| gain_of[&i] <= 0.0 || gain_of[&i] < least) {
        b.hydra.held.insert(mover, (turn, used.1 + 1));
    }
    best.map(|(_, sc, i)| (sc, i))
}

/// One unit's side of the look ahead against one enemy, made once a decision: the evaluator (its figures are kept from spot to
/// spot), both exposures, and the states it can reach from each place it is stood on.
struct Ground {
    who: UnitId,
    at: UnitId,
    ev: MoveEvaluator,
    my_exp: [f64; 4],
    its_exp: [f64; 4],
    indirect: Option<IndirectKept>,
    reach: HashMap<(String, String), std::rc::Rc<Vec<Opt>>>,
}

impl Ground {
    fn new(b: &mut Battle, who: UnitId, at: UnitId, ev: Option<MoveEvaluator>) -> Ground {
        let my_exp = soft(Side::new(b, who, true).exposure);
        let its_exp = soft(Side::new(b, at, true).exposure);
        let ev = ev.unwrap_or_else(|| MoveEvaluator::new(b, who, at).with_c3(b));
        // spotting for a hidden friend is this turn's business (its line is worked out for the mover's own spots): next turn only these two
        let any = !crate::spotting::indirect_capable(b, who).is_empty() || !crate::spotting::indirect_capable(b, at).is_empty();
        let indirect = any.then(IndirectKept::default);
        Ground { who, at, ev, my_exp, its_exp, indirect, reach: HashMap::default() }
    }

    /// The states `who` can reach from where it now stands (posed).
    fn options(&mut self, b: &mut Battle) -> std::rc::Rc<Vec<Opt>> {
        let key = (b.units[self.who].hex.clone().unwrap_or_default(), b.units[self.who].facing.clone());
        if let Some(o) = self.reach.get(&key) {
            return o.clone();
        }
        let mut side = Side::new(b, self.who, true);
        let states = move_select::opponent_options(b, self.who, &mut side);
        let o = std::rc::Rc::new(self.ev.prepare(b, &states));
        self.reach.insert(key, o.clone());
        o
    }

    /// `who`'s line at each of `options` next turn (damage dealt, damage taken, each where it lands), with `at` standing where it is
    /// posed, having walked, turned to face each spot (the ghost of `exchange`; one that cannot move keeps its facing).
    fn lines(&mut self, b: &mut Battle, options: &[&Opt]) -> Vec<(f64, f64)> {
        let label = b.units[self.at].hex.clone().unwrap();
        let there = hex_geometry::parse_hex_label(&label).unwrap();
        let fixed = is_immobile(&b.units[self.at]);
        let walked = if fixed { 0 } else { compute_walk_mp(&b.units[self.at]).max(0) };
        let mode = if walked > 0 { "Walk" } else { "Stand Still" };
        let mut out = vec![(0.0, 0.0); options.len()];
        let mut groups: Vec<(Vec<usize>, Vec<Opt>)> = vec![(Vec::new(), Vec::new()); 6];
        for (k, o) in options.iter().enumerate() {
            if o.hex_xy() == there {
                continue;
            }
            let f = if fixed { hex_geometry::compass_to_facing(&b.units[self.at].facing).unwrap_or(0) } else { crate::combat::direction_facing(there, o.hex_xy()).unwrap_or(0) };
            let g = &mut groups[f.rem_euclid(6) as usize];
            g.0.push(k);
            g.1.push((*o).clone());
        }
        for (f, (at, group)) in groups.iter().enumerate() {
            if group.is_empty() {
                continue;
            }
            let compass = hex_geometry::facing_to_compass(f as i64).unwrap();
            let cands = self.ev.evaluate(b, &label, compass, walked, mode, walked, group, true);
            let mut lines = vec![(0.0, 0.0); group.len()];
            // the candidates come in the group's order; a spot with no line at all is left out
            let mut i = 0;
            for c in cands {
                while i < group.len() && !same_spot(&group[i], &c) {
                    i += 1;
                }
                if i == group.len() {
                    break;
                }
                lines[i] = (c.dealt * self.its_exp[side_ix(c.side_on_defender)], c.received * self.my_exp[side_ix(c.side_on_mover)]);
                i += 1;
            }
            if let Some(kept) = self.indirect.as_mut() {
                indirect_exchange(b, kept, self.who, self.at, group, &mut lines, &self.my_exp, &self.its_exp);
            }
            let hexes: Vec<(i64, i64)> = group.iter().map(|o| o.hex_xy()).collect();
            let shells = artillery_danger(b, self.who, self.at, &hexes);
            for ((k, l), hurt) in at.iter().zip(lines).zip(shells) {
                out[*k] = (l.0, l.1.max(hurt * self.my_exp[0]));
            }
        }
        out
    }
}

/// The spots that face `there` within a hexside (a unit that fights next turn turns to it), on no hex of `taken`.
fn facing_spots<'a>(options: &'a [Opt], there: (i64, i64), taken: &[(i64, i64)]) -> Vec<&'a Opt> {
    options
        .iter()
        .filter(|o| {
            let at = o.hex_xy();
            !taken.contains(&at) && matches!((o.facing - crate::combat::direction_facing(at, there).unwrap_or(0)).rem_euclid(6), 0 | 1 | 5)
        })
        .collect()
}

/// The next turn from where everyone stands (priced damage this unit deals, priced damage it takes): the mean of this unit's best
/// spot against `foes` (distance, enemy, its price, what else it could shoot at) and each foe's best answer to it.
fn next_exchange(b: &mut Battle, mover: UnitId, foes: &[(i64, UnitId, f64, f64)], grounds: &mut HashMap<UnitId, (Ground, Ground)>, evs: &mut Evaluators, my_price: f64, d0: f64, r0: f64) -> (f64, f64) {
    let Some(&(_, nearest, _, _)) = foes.first() else { return (0.0, 0.0) };
    for f in foes {
        if !grounds.contains_key(&f.1) {
            let pair = (Ground::new(b, mover, f.1, evs.0.remove(&f.1)), Ground::new(b, f.1, mover, evs.1.remove(&f.1)));
            grounds.insert(f.1, pair);
        }
    }
    let share = |hurt: f64, els: f64| if hurt > 0.0 { hurt * hurt / (hurt + els) } else { 0.0 };
    let taken: Vec<(i64, i64)> = foes.iter().filter_map(|f| xy(b, f.1)).collect();
    // this unit moves after them
    let options = grounds.get_mut(&nearest).unwrap().0.options(b);
    let near_xy = xy(b, nearest).unwrap();
    let spots = facing_spots(&options, near_xy, &taken);
    let mut sums: Vec<(f64, f64)> = vec![(0.0, 0.0); spots.len()];
    for &(_, e, p_e, els) in foes {
        for (s, l) in sums.iter_mut().zip(grounds.get_mut(&e).unwrap().0.lines(b, &spots)) {
            s.0 = s.0.max(p_e * l.0);
            s.1 += share(my_price * l.1, els);
        }
    }
    let after = sums.iter().copied().max_by(|x, y| crate::fcmp::fcmp((d0 + x.0) / (r0 + x.1).max(1e-9), (d0 + y.0) / (r0 + y.1).max(1e-9))).unwrap_or((0.0, 0.0));
    // they move after this unit
    let mut before = (0.0f64, 0.0f64);
    let here = xy(b, mover).unwrap();
    for &(_, e, p_e, els) in foes {
        let g = &mut grounds.get_mut(&e).unwrap().1;
        let options = g.options(b);
        let spots = facing_spots(&options, here, &[here]);
        let mut best: Option<(f64, (f64, f64))> = None;
        for l in g.lines(b, &spots) {
            let v = my_price * l.0 - p_e * l.1;
            if best.is_none_or(|(bv, _)| v > bv) {
                best = Some((v, l));
            }
        }
        if let Some((_, l)) = best {
            before.0 = before.0.max(p_e * l.1);
            let shells = artillery_danger(b, mover, e, &[here])[0];
            before.1 += share(my_price * l.0.max(shells), els);
        }
    }
    ((after.0 + before.0) / 2.0, (after.1 + before.1) / 2.0)
}

// =============================================================================================================
// S4: MOVEMENT ATTACKS (charge, death from above)
// =============================================================================================================
/// The best charge or death from above of this move, in Hydra's currency: (rate, the pick, a note). None when no
/// weighed enemy can be attacked or no attack deals anything. The rate is the Mover's own score,
/// (d0 + gain) / (r0 + cost + risk), with the target's line replaced by the attack's exchange.
#[allow(clippy::too_many_arguments)]
fn movement_attack(b: &mut Battle, mover: UnitId, me: &mut Side, standup_mp: Option<i64>, tables: &[(UnitId, f64, f64, Vec<(f64, f64)>)], my_price: f64, my_exp: &[f64; 4], d0: f64, r0: f64) -> Option<(f64, Pick, String)> {
    let targets: Vec<UnitId> = tables.iter().map(|t| t.0).filter(|e| {
        let moved = b.units[*e].moved_this_turn;
        crate::move_attacks::can_be_attacked(b, *e, moved)
    }).collect();
    if targets.is_empty() {
        return None;
    }
    let mut index = crate::move_attacks::MoverIndex::new(b, mover, standup_mp, &mut me.notes);
    let mut best: Option<(f64, Pick, String)> = None;
    for &t in &targets {
        let pose = crate::move_attacks::pose_of(b, t);
        let t_exp = soft(Side::new(b, t, true).exposure);
        let target_args = (b.units[t].hex.clone().unwrap(), b.units[t].facing.clone(), b.units[t].move_fc, b.units[t].move_mode.clone(), b.units[t].mp_spent);
        let mut ev = MoveEvaluator::new(b, mover, t).with_c3(b);
        // no gate: every attack state is priced in full (the gate is Gladiator's "beats its best ordinary shot")
        let options = crate::move_attacks::scored_options(b, mover, t, &pose, &index, &mut ev, my_exp, &t_exp, &|_: &Battle, _: &str, _: i64, _: &str, _: &str, _: i64| 0.0, crate::move_attacks::BestMode::Lazy(&[], t_exp), &target_args, &|_: f64, _: f64, _: f64, _: f64, _: f64| 0.0, &["charge", "dfa"]);
        for (_, cand, state, what) in options {
            // the attack's line with its target, damage multiplied by where it lands (as `exchange` does)
            let dealt = cand.dealt * t_exp[side_ix(cand.side_on_defender)];
            let received = cand.received * my_exp[side_ix(cand.side_on_mover)];
            let mut lines: HashMap<UnitId, (f64, f64)> = HashMap::default();
            lines.insert(t, (dealt, received));
            // every other weighed enemy, seen from the attack hex
            let (x, y) = hex_geometry::parse_hex_label(&state.hex).unwrap();
            let key: crate::move_options::StateKey = (x, y, hex_geometry::compass_to_facing(&state.facing).unwrap(), state.fc, crate::move_options::mode_str(&state.mode), state.mp_spent);
            let one = move_options::prepare_options(b, mover, &[key]);
            if one.is_empty() {
                continue;
            }
            let mut idx: HashMap<crate::state_key::StateNo, usize> = HashMap::default();
            idx.insert(one[0].key4(), 0);
            for (e, _, _, _) in tables {
                if *e == t {
                    continue;
                }
                let e_exp = soft(Side::new(b, *e, true).exposure);
                let mut ev = MoveEvaluator::new(b, mover, *e).with_c3(b);
                let line = exchange(b, &mut ev, mover, *e, &one, &idx, my_exp, &e_exp);
                lines.insert(*e, line[0]);
            }
            let (g, _, c) = weigh_lines_only(tables, &lines, my_price);
            let risk = my_price * me.psr_for_pick(b, &state);
            let sc = (d0 + g) / (r0 + c + risk).max(1e-9);
            if best.as_ref().is_none_or(|(bs, _, _)| sc > *bs) {
                let name = b.units[t].side_name.clone().unwrap_or_default();
                best = Some((sc, Pick { on: Some(t), ..state.clone() }, format!("{} on {} (gain {:.2}, cost {:.2}, risk {:.2})", what, name, g, c, risk)));
            }
        }
    }
    index.release();
    best
}

/// (gain, cost) of a spot from a full set of lines (one per weighed enemy), the tables' own "elsewhere" kept.
fn weigh_lines_only(tables: &[(UnitId, f64, f64, Vec<(f64, f64)>)], lines: &HashMap<UnitId, (f64, f64)>, my_price: f64) -> (f64, Option<UnitId>, f64) {
    let (mut gain, mut on, mut cost) = (0.0f64, None, 0.0f64);
    for (e, p_e, els, _) in tables {
        let (dealt, received) = lines.get(e).copied().unwrap_or((0.0, 0.0));
        let g = p_e * dealt;
        if g > gain {
            gain = g;
            on = Some(*e);
        }
        let hurt = my_price * received;
        if hurt > 0.0 {
            cost += hurt * hurt / (hurt + els);
        }
    }
    (gain, on, cost)
}

// =============================================================================================================
// S5a: THE MOVEMENT PLAY-OUT (INTEGRATION__HYDRA.md Section 6; groundwork in playout.rs)
// =============================================================================================================
/// Candidate spots of the mover played out (the top K, one per hex): K = PLAYOUT_BUDGET / responders, so a duel (one
/// responder) looks as wide as the old reply and a crowded move about as costly. (First cut K = 8 flat lost the
/// Griffin duel 28 - 33 where the reply's 64 spots won 38 - 26.)
const PLAYOUT_BUDGET: usize = 64;
/// Responders: units still to move that can matter, nearest to the mover first, at most this many.
const PLAYOUT_RESPONDERS: usize = 3;

/// (gain, the enemy it is on, cost) of option `i`, with judged lines where the play-out gave them: `lines` replaces an
/// enemy's (dealt, received) at its final pose, `elsewhere` its "what else it could shoot at" from the final picture.
fn weigh_lines(tables: &[(UnitId, f64, f64, Vec<(f64, f64)>)], lines: &HashMap<UnitId, (f64, f64)>, elsewhere: &HashMap<UnitId, f64>, my_price: f64, i: usize) -> (f64, Option<UnitId>, f64) {
    let (mut gain, mut on, mut cost) = (0.0f64, None, 0.0f64);
    for (e, p_e, els, table) in tables {
        let (dealt, received) = lines.get(e).copied().unwrap_or(table[i]);
        let g = p_e * dealt;
        if g > gain {
            gain = g;
            on = Some(*e);
        }
        let hurt = my_price * received;
        if hurt > 0.0 {
            let els = elsewhere.get(e).copied().unwrap_or(*els);
            cost += hurt * hurt / (hurt + els);
        }
    }
    (gain, on, cost)
}

/// A candidate spot as the play-out left it: (option index, judged lines per enemy, judged "elsewhere" per enemy, where each
/// responder ended).
type PlayedOut = (usize, HashMap<UnitId, (f64, f64)>, HashMap<UnitId, f64>, Vec<(UnitId, crate::playout::Pose)>);

/// One responder, prepared once per decision: its reachable spots, seen against its counterpart (an enemy answers the
/// mover; a friend answers the weighed enemy nearest it).
struct Responder {
    unit: UnitId,
    enemy: bool,
    counterpart: UnitId,
    ev: MoveEvaluator,
    spots: Vec<Opt>,
    exp: [f64; 4],
}

/// Is this candidate the evaluator's answer for option `o`? (It answers in the options' order, leaving out spots with no line.)
fn same_spot(o: &Opt, c: &crate::move_eval::Candidate) -> bool {
    o.facing_compass == c.facing && o.mode == c.mode && o.fc == c.fc && o.label == c.hex
}

/// THE PLAY-OUT. For each candidate spot of the mover: the responders, in the order they will move (Battle::move_queue),
/// each pick their best answer against the picture so far and are POSED there; the POSITION JUDGE then reads the final
/// picture: an enemy responder's line is the exchange with the mover from where it ended, and every weighed enemy's
/// "elsewhere" (the friend it could shoot instead) is worked out again from the final positions - so a friend arriving
/// near draws fire. Every pose is undone before the next spot. None when nobody is left to respond.
/// `fear` (hydra_range.rs; empty unless this side keeps the range): what each enemy still to move could do to each spot. At every spot the few of them
/// that could do most answer too, not the nearest few alone.
/// Returns the note and, per candidate spot: (option index, judged lines, judged "elsewhere").
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn playout(b: &mut Battle, memo: &mut AttentionMemo, fear: &HashMap<UnitId, Vec<f64>>, mover: UnitId, friends: &[UnitId], prepared: &[Opt], short: &[usize], tables: &[(UnitId, f64, f64, Vec<(f64, f64)>)], price: &HashMap<UnitId, f64>, guns: &HashMap<UnitId, f64>, my_price: f64, my_exp: &[f64; 4], evs: &mut Evaluators) -> Option<(String, Vec<PlayedOut>)> {
    let weighed: Vec<UnitId> = tables.iter().map(|t| t.0).collect();
    let m_xy = xy(b, mover)?;
    // THE RESPONDERS: still to move, on the board, free to move (prone, immobile, stuck: fixed, never a responder)
    let queue: Vec<UnitId> = crate::playout::move_queue(b).to_vec();
    let mut chosen: Vec<(i64, usize, UnitId, bool)> = Vec::new();
    for (pos, &u) in queue.iter().enumerate() {
        let m = &b.units[u];
        if u == mover || m.hex.is_none() || m.moved_this_turn || m.prone || is_immobile(m) || matches!(m.stuck, Some(Some(_))) {
            continue;
        }
        let enemy = weighed.contains(&u);
        let is_friend = m.team == b.units[mover].team;
        if !enemy && !is_friend {
            continue; // an enemy that cannot matter to this move
        }
        if is_friend && !weighed.iter().any(|e| crate::legate::can_matter(b, u, *e)) {
            continue;
        }
        let d = hex_distance(m_xy, xy(b, u).unwrap());
        chosen.push((d, pos, u, enemy));
    }
    chosen.sort_by_key(|c| (c.0, c.1));
    let others = chosen.split_off(chosen.len().min(PLAYOUT_RESPONDERS));
    // the wary ones: at each spot, the few of the others that could do most to it
    let mut feared: Vec<Vec<UnitId>> = Vec::new();
    if !fear.is_empty() {
        for i in &short[..short.len().min(PLAYOUT_BUDGET / PLAYOUT_RESPONDERS)] {
            let mut could: Vec<(f64, UnitId)> = others.iter().filter_map(|c| fear.get(&c.2).map(|f| (f[*i], c.2))).filter(|c| c.0 > 0.0).collect();
            could.sort_by(|x, y| crate::fcmp::fcmp(y.0, x.0).then(x.1.cmp(&y.1)));
            could.truncate(PLAYOUT_RESPONDERS);
            feared.push(could.into_iter().map(|c| c.1).collect());
        }
    }
    let nearest: Vec<UnitId> = chosen.iter().map(|c| c.2).collect();
    chosen.extend(others.into_iter().filter(|c| feared.iter().any(|f| f.contains(&c.2))));
    if chosen.is_empty() {
        return None;
    }
    chosen.sort_by_key(|c| c.1); // back to the order they move in
    let mut responders: Vec<Responder> = Vec::new();
    for &(_, _, u, enemy) in &chosen {
        let counterpart = if enemy {
            mover
        } else {
            let f_xy = xy(b, u).unwrap();
            *weighed.iter().min_by_key(|e| (hex_distance(f_xy, xy(b, **e).unwrap()), **e)).unwrap()
        };
        let mut side = Side::new(b, u, true);
        let exp = soft(side.exposure);
        let options = move_select::opponent_options(b, u, &mut side);
        let ev = MoveEvaluator::new(b, u, counterpart).with_c3(b);
        let spots = ev.prepare(b, &options);
        responders.push(Responder { unit: u, enemy, counterpart, ev, spots, exp });
    }
    // an enemy that answers can also fire over a hill (LRMs through a spotter) or drop artillery on the hex: what that is worth at each spot
    let spots = (PLAYOUT_BUDGET / responders.len().min(PLAYOUT_RESPONDERS)).max(2);
    let short = &short[..short.len().min(spots)];
    let shorted: Vec<Opt> = short.iter().map(|&i| prepared[i].clone()).collect();
    let hexes: Vec<(i64, i64)> = shorted.iter().map(|o| o.hex_xy()).collect();
    let mut unseen: HashMap<UnitId, Vec<(f64, f64)>> = HashMap::default();
    if lobbed_counts(b) {
        for r in responders.iter().filter(|r| r.enemy) {
            let mut lobbed = vec![(0.0, 0.0); shorted.len()];
            indirect_exchange(b, &mut IndirectKept::default(), mover, r.unit, &shorted, &mut lobbed, my_exp, &r.exp);
            let shells = artillery_danger(b, mover, r.unit, &hexes);
            unseen.insert(r.unit, lobbed.iter().zip(shells).map(|(l, s)| (l.1, s * my_exp[0])).collect());
        }
    }
    let names: Vec<String> = responders.iter().map(|r| b.units[r.unit].side_name.clone().unwrap_or_default()).collect();

    let mut out = Vec::new();
    for (k, &i) in short.iter().enumerate() {
        let o = &prepared[i];
        let mut poses = crate::playout::Poses::new();
        let mut lines: HashMap<UnitId, (f64, f64)> = HashMap::default();
        let mut ended: Vec<(UnitId, crate::playout::Pose)> = Vec::new();
        for r in responders.iter_mut() {
            if !nearest.contains(&r.unit) && !feared[k].contains(&r.unit) {
                continue;
            }
            // where the counterpart stands in the picture so far
            let (c_label, c_facing, c_fc, c_mode, c_mp, c_exp, p_c) = if r.enemy {
                (o.label.to_string(), o.facing_compass.to_string(), o.fc, o.mode.to_string(), o.mp_spent, *my_exp, my_price)
            } else {
                let c = &b.units[r.counterpart];
                (c.hex.clone().unwrap(), c.facing.clone(), c.move_fc, c.move_mode.clone(), c.mp_spent, soft(Side::new(b, r.counterpart, true).exposure), price.get(&r.counterpart).copied().unwrap_or(1.0))
            };
            let p_r = price.get(&r.unit).copied().unwrap_or(1.0);
            // hexes taken: other units where they stand now, the poses so far, and the mover's candidate spot
            let taken: Vec<String> = (0..b.units.len()).filter(|u| *u != r.unit && *u != mover).filter_map(|u| b.units[u].hex.clone()).chain(std::iter::once(o.label.to_string())).collect();
            let mut answer: Option<(f64, crate::move_eval::Candidate, (f64, f64))> = None;
            for c in r.ev.evaluate(b, &c_label, &c_facing, c_fc, &c_mode, c_mp, &r.spots, true) {
                // (damage it deals its counterpart, damage it takes), each where it lands
                let deals = c.dealt * c_exp[side_ix(c.side_on_defender)];
                let takes = c.received * r.exp[side_ix(c.side_on_mover)];
                let v = p_c * deals - p_r * takes;
                if answer.as_ref().is_none_or(|(a, _, _)| v > *a) && !taken.iter().any(|t| **t == *c.hex) {
                    answer = Some((v, c, (deals, takes)));
                }
            }
            if let Some((_, c, (deals, takes))) = answer {
                if r.enemy {
                    // the mover's line with this enemy: (what I deal it, what it deals me)
                    let (lobbed, shells) = unseen.get(&r.unit).map_or((0.0, 0.0), |u| u[k]);
                    lines.insert(r.unit, (takes, deals.max(lobbed).max(shells)));
                }
                let pose = crate::playout::Pose { hex: Some(c.hex.to_string()), facing: c.facing.to_string(), move_mode: c.mode.to_string(), move_fc: c.fc, mp_spent: c.mp_spent, movement_heat: c.movement_heat, moved_this_turn: true };
                poses.pose(b, r.unit, &pose);
                ended.push((r.unit, pose));
            }
        }
        // THE POSITION JUDGE: every weighed enemy's "what else could it shoot at", from the final picture
        let mut elsewhere: HashMap<UnitId, f64> = HashMap::default();
        for &e in &weighed {
            let els = elsewhere_of(b, memo, e, friends, price, guns);
            elsewhere.insert(e, els);
        }
        poses.restore(b);
        out.push((i, lines, elsewhere, ended));
    }
    let note = format!("; play-out of {} spots, responders {}", short.len(), names.join(", "));
    for r in responders {
        if r.enemy {
            evs.1.insert(r.unit, r.ev);
        }
    }
    Some((note, out))
}

// =============================================================================================================
// S3 MOVE ORDER: which of a Hydra side's units moves next (switch HYDRA_MOVE_ORDER = "stake", session 25)
// =============================================================================================================
/// The engine asks a side for one unit at a time (Core p.41: sides alternate, the side that lost Initiative first). The
/// rule: LEAST TO LOSE FIRST, DECIDERS LAST. A unit's STAKE this turn is the priced damage that can flow through it:
///     sum over enemies on the board of  reach x (enemy guns x my price + my guns x enemy price)
/// where reach is `range_factor` of the distance left after the unit's own best move (running or jumping MP). A unit far
/// from everything has little to lose or win wherever it goes, so it commits first; the units in the thick of it move
/// last, when the most enemies have shown where they stand. A unit not on the board has no stake and goes first (as in
/// the engine's own rule). Ties: the earlier candidate (roster order). Only reads the battle: guns are the ledger's
/// without raising the best seen, and prices are worked out once per team per Movement Phase.
pub fn move_pick(b: &mut Battle, candidates: &[UnitId]) -> UnitId {
    let team = b.units[candidates[0]].team.clone().unwrap_or_default();
    if !b.hydra.order.contains_key(&team) {
        let (mine, theirs) = ledger_as(b, candidates[0], false);
        let price = prices_with(&mine, &theirs, &Shape::of(b));
        let worth: HashMap<UnitId, (f64, f64)> = mine.iter().chain(theirs.iter()).map(|e| (e.unit, (e.guns, price.get(&e.unit).copied().unwrap_or(1.0)))).collect();
        b.hydra.order.insert(team.clone(), worth);
    }
    let enemies: Vec<UnitId> = crate::forces::enemies_of(b, candidates[0]).into_iter().filter(|e| b.units[*e].hex.is_some()).collect();
    let worth = &b.hydra.order[&team];
    let stake = |u: UnitId| -> f64 {
        let Some(at) = xy(b, u) else { return 0.0 };
        let reach = crate::mech_state::compute_running_mp(&b.units[u]).max(crate::water::jump_mp(b, u)); // (from where it stands, Core p.50)
        let (my_guns, my_price) = worth.get(&u).copied().unwrap_or((MIN_GUNS, 1.0));
        let mut sum = 0.0;
        for &e in &enemies {
            let Some(there) = xy(b, e) else { continue };
            let (its_guns, its_price) = worth.get(&e).copied().unwrap_or((MIN_GUNS, 1.0));
            let r = range_factor((hex_distance(at, there) - reach).max(0));
            sum += r * (its_guns * my_price + my_guns * its_price);
        }
        sum
    };
    let mut best = candidates[0];
    let mut best_v = stake(best);
    for &u in &candidates[1..] {
        let v = stake(u);
        if v < best_v {
            best = u;
            best_v = v;
        }
    }
    best
}

/// Is S3 on for this side's pick? Every candidate is Hydra's and the switch says "stake".
pub fn picks_move_order(b: &Battle, candidates: &[UnitId]) -> bool {
    !(b.cfg.has("HYDRA_MOVE_ORDER") && b.cfg.s("HYDRA_MOVE_ORDER") == "index") && candidates.iter().all(|u| b.units[*u].bot == "hydra")
}

// =============================================================================================================
// FIRE PLAN: who shoots whom, for the whole team at once
// =============================================================================================================
/// Damage past this multiple of a target's remaining life counts for nothing (dice are dice: aim a little over).
const OVERKILL: f64 = 1.5;

fn plan_fire(b: &mut Battle, team: &str) -> HashMap<UnitId, Option<UnitId>> {
    let shooters: Vec<UnitId> = crate::forces::standing(b).into_iter().filter(|u| b.units[*u].team.as_deref() == Some(team) && b.units[*u].bot == "hydra" && b.units[*u].hex.is_some()).collect();
    let mut plan: HashMap<UnitId, Option<UnitId>> = HashMap::default();
    let Some(&first) = shooters.first() else { return plan };
    let (mine, theirs) = ledger(b, first);
    let price = prices_with(&mine, &theirs, &Shape::of(b));
    let mut room: HashMap<UnitId, f64> = theirs.iter().map(|e| (e.unit, OVERKILL * e.life)).collect();
    // the oracle: each shooter's expected damage on each enemy it can hit
    let mut shots: Vec<(UnitId, Vec<(UnitId, f64)>)> = Vec::new();
    for &u in &shooters {
        let mut row = Vec::new();
        for e in crate::bot_targets::candidates(b, u) {
            if let Some((_, dmg, _)) = crate::bot_targets::dry_declare_as(b, u, e, false) {
                if dmg > 0.0 {
                    row.push((e, dmg));
                }
            }
        }
        shots.push((u, row));
    }
    // the biggest priced bite first; each takes room off its target, so spare guns move on
    let mut open: Vec<usize> = (0..shots.len()).collect();
    while !open.is_empty() {
        let mut best: Option<(f64, usize, UnitId, f64)> = None;
        for &s in &open {
            for &(e, dmg) in &shots[s].1 {
                let counted = dmg.min(room.get(&e).copied().unwrap_or(0.0).max(0.0));
                let v = price.get(&e).copied().unwrap_or(1.0) * (counted + 0.01 * dmg);
                if best.is_none_or(|(bv, _, _, _)| v > bv) {
                    best = Some((v, s, e, dmg));
                }
            }
        }
        match best {
            Some((_, s, e, dmg)) => {
                // C3: what the network added to this shot (the same declaration without it), for the ledger's bonus
                let u = shots[s].0;
                if crate::c3::link(b, u).is_some() {
                    let off = crate::c3::without(|| crate::bot_targets::dry_declare_as(b, u, e, false)).map_or(0.0, |x| x.1);
                    let tally = b.hydra.c3_shots.entry(u).or_insert((0.0, 0.0));
                    tally.0 += dmg;
                    tally.1 += off;
                }
                plan.insert(shots[s].0, Some(e));
                *room.entry(e).or_insert(0.0) -= dmg;
                open.retain(|x| *x != s);
            }
            None => {
                // nothing to hit: the engine's default (the nearest enemy), so the phase's bookkeeping still runs
                for &s in &open {
                    let u = shots[s].0;
                    let t = crate::forces::choose_target(b, u, true, false);
                    plan.insert(u, t);
                }
                open.clear();
            }
        }
    }
    plan
}

/// The enemy a Hydra unit fires at this phase: its line of the team's plan (made at the first ask of the phase).
pub fn choose_target(b: &mut Battle, attacker: UnitId) -> Option<UnitId> {
    let team = b.units[attacker].team.clone().unwrap_or_default();
    if !b.hydra.fire.contains_key(&team) {
        let plan = plan_fire(b, &team);
        b.hydra.fire.insert(team.clone(), plan);
    }
    match b.hydra.fire[&team].get(&attacker) {
        Some(t) => *t,
        None => crate::forces::choose_target(b, attacker, true, false),
    }
}

/// HYDRA'S OWN ARTILLERY (Core pp.182-183; 2026-12-22): the hex 7 to 17 away this unit's launchers do the most good at, and the launchers to fire
/// there. In the Ranged Attack Phase everyone has moved, so a shell at a hex is a shot at a unit that no movement spoils: Gunnery + 4, the
/// line's terrain, +1 when the unit has already fired at another target. Worth: the full damage on the hex and the splash next door, each at
/// its unit's price, friends counted against it; a miss is counted as nothing. A launcher fires only with the heat the unit has left under its
/// cap, a standard round, and, once the torso's twist is fixed, only where it bears.
pub fn shell_hex(b: &mut Battle, attacker: UnitId) -> Option<(String, Vec<crate::equipment::ItemId>)> {
    use crate::hex_attack as ha;
    if b.units[attacker].bot != "hydra" || !lobbed_counts(b) {
        return None;
    }
    let from = xy(b, attacker)?;
    let mut gone = crate::ammo::unavailable_weapons(&b.units[attacker]);
    let state = crate::split_fire::state_of(b, attacker).cloned();
    gone.extend(state.iter().flat_map(|s| s.used.iter().copied()));
    let launchers: Vec<crate::equipment::ItemId> = crate::damage_resolution::get_weapons(&b.units[attacker]).into_iter().filter(|w| !gone.contains(w) && crate::weapon_profiles::is_arrow(b, attacker, *w)).collect();
    if launchers.is_empty() {
        return None;
    }
    let (mine, theirs) = ledger(b, attacker);
    let price = prices_with(&mine, &theirs, &Shape::of(b));
    let units: Vec<(UnitId, (i64, i64), f64)> = crate::forces::standing(b).into_iter().filter_map(|u| {
        let p = price.get(&u).copied().unwrap_or(1.0);
        xy(b, u).map(|at| (u, at, if b.units[u].team == b.units[attacker].team { -p } else { p }))
    }).collect();
    // the heat still free under the unit's cap
    let moved = b.units[attacker].movement_heat;
    let free = crate::heat::weapon_heat_budget(b, attacker, moved) - state.as_ref().map_or(0, |s| s.heat);
    let (near, far) = crate::weapon_profiles::ARROW_RANGE;
    // where: every enemy's hex and the hexes round it (one shell between two units splashes both)
    let mut spots: Vec<(i64, i64)> = Vec::new();
    for (_, at, p) in &units {
        if *p > 0.0 {
            for h in {
                let at = hex_geometry::ground(*at);
                std::iter::once(at).chain(hex_geometry::FACING_DELTAS.iter().map(move |d| (at.0 + d.0, at.1 + d.1)))
            } {
                let d = hex_distance(from, h);
                if (near..=far).contains(&d) && !spots.contains(&h) {
                    spots.push(h);
                }
            }
        }
    }
    let mut best: Option<(f64, String, Vec<crate::equipment::ItemId>)> = None;
    for h in spots {
        let Ok(label) = hex_geometry::hex_label(h.0, h.1) else { continue };
        let Ok(ctx) = ha::prepare(b, attacker, &label, true) else { continue };
        // whom a shell there would reach (Core p.181)
        let level = crate::artillery::burst_level(&b.board, h, false);
        let under: Vec<(i64, f64)> = units.iter().filter(|(_, at, _)| hex_distance(*at, h) <= 1).filter(|(u, _, _)| crate::artillery::blast_hits(b, h, level, *u).is_some()).map(|(_, at, p)| (hex_distance(*at, h), *p)).collect();
        let bears = |b: &Battle, w: &crate::equipment::ItemId| {
            if !ctx.secondary {
                // its first declaration: any twist it may still make
                return ctx.arc_choices.iter().any(|(k, _)| !crate::attack_resolution::arc_unavailable(&b.units[attacker], k).contains(w));
            }
            let facing = hex_geometry::compass_to_facing(&b.units[attacker].facing).unwrap_or(0);
            let key = crate::arcs::key_for(&crate::arcs::arcs_between(from, h), facing, &crate::arcs::current_action(&b.units[attacker]), &crate::arcs::leg_offsets(&b.units[attacker]));
            !crate::attack_resolution::arc_unavailable(&b.units[attacker], &key).contains(w)
        };
        let mut left = free;
        let (mut worth, mut firing) = (0.0, Vec::new());
        for &w in &launchers {
            let Some(r) = ha::chosen_round(b, attacker, w) else { continue };
            if r.munition != "standard" || !bears(b, &w) {
                continue;
            }
            let heat = crate::fire_modes::heat(b, attacker, w, &r.plan);
            let Ok(tn) = ha::weapon_tn(b, &ctx, w, &r) else { continue };
            let (full, splash) = (crate::weapon_profiles::arrow_damage(b, attacker, w) as f64, crate::weapon_profiles::splash(b, attacker, w) as f64);
            let blast: f64 = under.iter().map(|(d, p)| if *d == 0 { p * full } else { p * splash }).sum();
            let v = crate::combat::hit_probability(tn) * blast;
            if v > 0.0 && heat <= left {
                left -= heat;
                worth += v;
                firing.push(w);
            }
        }
        if !firing.is_empty() && best.as_ref().is_none_or(|(bv, _, _)| worth > *bv) {
            best = Some((worth, label, firing));
        }
    }
    best.map(|(_, l, w)| (l, w))
}

/// SPOTTING (Core p.70; spotting.rs; 2026-11-21, the owner: "Update Hydra to incorporate the new rules"). Hydra plans the
/// team's spots together, as it plans the team's fire (`plan_fire`), and prices them the same way: by the damage the team
/// deals, each point at its target's price.
///   * every Hydra unit's best priced shot is known (`best_shot`: the engine's own dry declaration, against each enemy);
///   * a spot of enemy E by unit U is worth: U's best shot with the spotter's +1 on it (or nothing, if U holds its fire),
///     less U's best shot now; plus, for each Hydra friend with no line of sight to E, how much better E, now hit
///     indirectly (the +1 on that fire too when U also fires), is than that friend's best shot now;
///   * the best spot is added, the shots it changes are updated, and the next is sought, until no spot gains more
///     than 1% of the spotter's own shot (so a tie never costs a shot). A friend whose best shot a spot has already
///     raised gains nothing from a second spot of the same target unless that one gives it a lower modifier.
/// The spots are put in `b.spots` for the asking and taken out again; the engine declares them in initiative order
/// (`spotting::declare_spotting` asks each unit; `choose_spot` answers from the plan). Only Hydra friends are counted:
/// theirs is the fire plan this feeds (a friend of another bot picks its own target).
fn plan_spots(b: &mut Battle, team: &str) -> HashMap<UnitId, (UnitId, bool)> {
    let mut plan: HashMap<UnitId, (UnitId, bool)> = HashMap::default();
    let units: Vec<UnitId> = crate::forces::standing(b).into_iter().filter(|&u| b.units[u].team.as_deref() == Some(team) && b.units[u].bot == "hydra" && b.units[u].hex.is_some()).collect();
    // who could spot whom (an enemy it sees that a friend without line of sight could hit indirectly)
    let mut options: Vec<(UnitId, UnitId)> = Vec::new();
    for &u in &units {
        if crate::spotting::spot_of(b, u).is_some() || !crate::spotting::can_spot(b, u) {
            continue; // a TAG spot already, or it may not spot
        }
        for c in crate::spotting::spot_candidates(b, u) {
            options.push((u, c.0));
        }
    }
    if options.is_empty() {
        return plan;
    }
    let (mine, theirs) = ledger(b, units[0]);
    let price = prices_with(&mine, &theirs, &Shape::of(b));
    let worth = |e: UnitId| price.get(&e).copied().unwrap_or(1.0);
    // each unit's best priced shot among its targets now (what the team fire plan could get from it)
    let best_shot = |b: &mut Battle, who: UnitId| -> f64 {
        let mut best = 0.0f64;
        for e in crate::bot_targets::candidates(b, who) {
            if let Some((_, dmg, _)) = crate::bot_targets::dry_declare_as(b, who, e, false) {
                best = best.max(worth(e) * dmg);
            }
        }
        best
    };
    let mut shot: HashMap<UnitId, f64> = HashMap::default();
    for &u in &units {
        let v = best_shot(b, u);
        shot.insert(u, v);
    }
    let added_before = b.spots.len();
    loop {
        // (gain, spotter, target, fires, the friends' new best shots)
        let mut best: Option<(f64, UnitId, UnitId, bool, Vec<(UnitId, f64)>)> = None;
        for &(u, e) in &options {
            if plan.contains_key(&u) {
                continue;
            }
            for fires in [true, false] {
                b.spots.push(crate::spotting::Spot { spotter: u, target: e, fires, tag: false });
                let own = if fires { best_shot(b, u) } else { 0.0 };
                let mut gain = own - shot[&u];
                let mut raised = Vec::new();
                for &f in &units {
                    if f == u || plan.get(&f).is_some_and(|s| !s.1) || !matches!(crate::spotting::sight(b, f, e), Some((false, _))) {
                        continue; // itself, a friend holding fire to spot, or one that sees E (it fires directly)
                    }
                    if let Some((_, dmg, _)) = crate::bot_targets::dry_declare_as(b, f, e, false) {
                        let v = worth(e) * dmg;
                        if v > shot[&f] {
                            gain += v - shot[&f];
                            raised.push((f, v));
                        }
                    }
                }
                b.spots.pop();
                if gain > 0.01 * shot[&u].max(1e-9) && best.as_ref().is_none_or(|x| gain > x.0) {
                    best = Some((gain, u, e, fires, raised));
                }
            }
        }
        let Some((_, u, e, fires, raised)) = best else { break };
        plan.insert(u, (e, fires));
        b.spots.push(crate::spotting::Spot { spotter: u, target: e, fires, tag: false });
        shot.insert(u, if fires { best_shot(b, u) } else { 0.0 });
        for (f, v) in raised {
            shot.insert(f, v);
        }
    }
    b.spots.truncate(added_before);
    plan
}

/// The spot a Hydra unit declares this phase, if any: its line of the team's spotting plan (made at the first ask).
pub fn choose_spot(b: &mut Battle, u: UnitId) -> Option<(UnitId, bool)> {
    let team = b.units[u].team.clone().unwrap_or_default();
    if !b.hydra.spots.contains_key(&team) {
        let plan = plan_spots(b, &team);
        b.hydra.spots.insert(team.clone(), plan);
    }
    b.hydra.spots[&team].get(&u).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forecast_is_even_for_equal_sides_and_favors_the_stronger() {
        let a = [(100.0, 20.0), (100.0, 20.0)];
        assert!(forecast(&a, &a).abs() < 1e-9);
        let weak = [(100.0, 20.0)];
        assert!(forecast(&a, &weak) > 0.0);
        assert!(forecast(&weak, &a) < 0.0);
    }

    #[test]
    fn a_c3_master_is_priced_for_the_network_it_carries() {
        // four equal 'Mechs, a 20% network bonus each; unit 0 is the Master the three Slaves depend on
        let net = |anchor| Some(Net { bonus: 4.0, group: 0, anchor, anchor_full: 100.0 });
        let mine = [
            Entry { unit: 0, life: 100.0, guns: 24.0, net: net(None) },
            Entry { unit: 1, life: 100.0, guns: 24.0, net: net(Some(0)) },
            Entry { unit: 2, life: 100.0, guns: 24.0, net: net(Some(0)) },
            Entry { unit: 3, life: 100.0, guns: 24.0, net: net(Some(0)) },
        ];
        // a stronger enemy, so the Forecast has a winner
        let theirs: Vec<Entry> = (4..8).map(|u| Entry { unit: u, life: 140.0, guns: 24.0, net: None }).collect();
        for shape in [Shape::FIRST, Shape::CALIBRATED] {
            let p = prices_with(&mine, &theirs, &shape);
            assert!(p[&0] > p[&1], "{:?} {:?}", shape, p);
        }
        // and with no network the four are priced alike
        let plain: Vec<Entry> = mine.iter().map(|e| Entry { net: None, guns: 20.0, ..*e }).collect();
        let p = prices_with(&plain, &theirs, &Shape::CALIBRATED);
        assert!((p[&0] - p[&1]).abs() < 1e-9, "{:?}", p);
    }

    #[test]
    fn a_scratch_does_not_turn_the_prices_over() {
        // the ledger of a mixed lance; one side a little lighter each time: every price moves a little, none jumps
        let lance = [(330.0, 24.0), (190.0, 14.0), (170.0, 15.0), (350.0, 27.0)];
        let side = |first: UnitId, k: f64| -> Vec<Entry> { lance.iter().enumerate().map(|(i, (l, g))| Entry { unit: first + i, life: l * k, guns: *g, net: None }).collect() };
        let theirs = side(4, 1.0);
        let mut last = prices_with(&side(0, 1.0), &theirs, &Shape::CALIBRATED);
        for k in 1..=20 {
            let now = prices_with(&side(0, 1.0 - 0.01 * k as f64), &theirs, &Shape::CALIBRATED);
            for (u, p) in &now {
                assert!((p - last[u]).abs() < 0.05, "unit {} went from {} to {} when its side lost 1%", u, last[u], p);
            }
            last = now;
        }
    }

    #[test]
    fn the_nearly_dead_big_gun_is_priced_highest() {
        let e = |unit, life, guns| Entry { unit, life, guns, net: None };
        let mine = [e(0, 100.0, 20.0), e(1, 100.0, 20.0)];
        let theirs = [e(2, 100.0, 20.0), e(3, 20.0, 30.0)];
        let p = prices(&mine, &theirs);
        assert!(p[&3] > p[&2], "{:?}", p);
    }
}
