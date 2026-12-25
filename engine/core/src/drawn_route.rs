//! DRAWN ROUTES (the owner, 2026-11-24: "Follow the route as drawn. I suspect the engine might not be avoiding hazards, simply accepting
//! their cost to get to desired hexes instead of looking for a way around the hazard. Follow as drawn lets the humans avoid hazards at
//! least."). This replaces the 2026-11-22 ruling that the unit takes the engine's own best route to the last waypoint.
//!
//! A person draws a ground move through numbered waypoints on the play page. The route is: from the unit's start, the cheapest way
//! (the movement DP, `pathfinder.rs`) to waypoint 1, then from there to waypoint 2, and so on, then the turns that finish it facing
//! the chosen way. The page draws that route, `way_query` (play_session.rs) shows what it costs and where it can go on from its end,
//! and when the move is committed THIS SAME route becomes the pick's `route`: the unit walks exactly those steps
//! (`orchestrator::walk_path`), rolling every terrain PSR and hazard where the route puts it. Mode, hexes moved (so TMM), movement
//! heat, PSRs and hazard are those of the route walked, not of some other route to the same hex.
//!
//! ONE CODE PATH: the route drawn, the numbers shown and the route walked all come from `chain`, `reach` and `finish` here, and every
//! number is read off a replay of the steps through `step_walk::Walker` (the DP's own rules, `tests/step_walk.rs`), so what the page
//! shows cannot differ from what the engine does. Nothing here rolls dice or changes a unit.
//!
//! Ground moves only: no jumps, stand-ups, entries from the edge or charges. Backward steps are not drawn (the DP table is built
//! without them, as before).
use std::collections::BTreeMap;

use crate::battle::{Battle, UnitId};
use crate::fasthash::{HashMap, HashSet};
use crate::hex_geometry::{self, State};
use crate::mech_state::{compute_running_mp, compute_walk_mp};
use crate::pathfinder::{Hex, MovementTable, Search};
use crate::ranged_combat::{blocked_set, Pick};
use crate::step_walk::{steps_of_path, Step, WalkState, Walker};
use crate::terrain_rules::{GroundLimit, Mover};

/// A route as the DP gives it: (step name, state after, MP spent so far).
pub type Path = Vec<(&'static str, State, i64)>;

/// What a unit's ground move may do on this board, gathered once: its walls (a mobile enemy's hex), level limit and MP.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitWalk {
    pub blocked: HashSet<Hex>,
    pub level_limit: GroundLimit,
    pub walk: i64,
    pub run: i64,
    /// where the unit stands now: (x, y, facing); for a unit still off the map, the edge hex and facing it enters at
    pub start: State,
    /// MP already spent when the walk starts: the cost of stepping onto the edge hex (0 for a unit on the map). Every MP a walk
    /// reports counts it; the route's own numbers (chain, steps) count from `start`.
    pub off: i64,
    /// Some(start) for a unit entering the board (a drawn route then carries it: `Pick::entry`)
    pub entered: Option<State>,
    /// a unit that stood up this move (the owner, 2026-12-13): the walk is the MP left after standing, counted from the stand
    pub stand: bool,
    /// a charge's last step, into the target's hex (not walked: the unit stops next to it, but its MP count): taken off the budget, added to the total
    pub tail: i64,
    /// what `off` paid for is done already (a change of form): it counts even when no step follows
    pub due: bool,
}

impl UnitWalk {
    /// None: the unit is not on the map.
    pub fn of(b: &Battle, u: UnitId) -> Option<UnitWalk> {
        let m = &b.units[u];
        let start = hex_geometry::state_from_label(m.hex.as_deref()?, &m.facing).ok()?;
        // a take-off or a dive is paid for before the first step (`flight`, `dive`): it is part of `off`, and the walk itself is level
        let (level_limit, climb) = b.ground_limit(u).level_flight();
        Some(UnitWalk {
            blocked: blocked_set(&m.blocked_hex),
            level_limit,
            walk: compute_walk_mp(m),
            run: compute_running_mp(m),
            start,
            off: climb,
            entered: None,
            stand: false,
            tail: 0,
            due: crate::convert::first_cost(m) > 0,
        })
    }

    /// A prone unit that has just stood up in `facing` (free, p.51) with `left` MP to walk (the MP after the stand; its walk counts from there).
    pub fn of_standup(b: &Battle, u: UnitId, facing: i64, left: i64) -> Option<UnitWalk> {
        let m = &b.units[u];
        let (x, y, _) = hex_geometry::state_from_label(m.hex.as_deref()?, &m.facing).ok()?;
        Some(UnitWalk { blocked: blocked_set(&m.blocked_hex), level_limit: b.ground_limit(u), walk: b.stand_walk_of(u), run: left, start: (x, y, facing), off: 0, entered: None, stand: true, tail: 0, due: false })
    }

    /// The mode of a move that has cost `total` MP (the whole move, the entering step and a charge's last step counted): a move after a stand
    /// is in the mode declared before it (`Battle::stand_walk`).
    pub fn mode_of(&self, total: i64) -> &'static str {
        if self.stand {
            crate::move_options::stand_mode(total, self.walk)
        } else {
            crate::combat::classify_movement_mode(self.whole(total), self.walk)
        }
    }

    /// What a route of `total` MP costs in all. One that takes no step at all leaves the unit as it is: no take-off, no dive.
    pub fn whole(&self, total: i64) -> i64 {
        if total == 0 && self.entered.is_none() && !self.due { self.tail } else { total + self.off + self.tail }
    }

    /// The walk a pick's route was drawn for: from where the unit stands, from its edge hex, or from the facing it stood in.
    pub fn of_pick(b: &Battle, u: UnitId, pick: &Pick) -> Option<UnitWalk> {
        match (pick.entry, pick.stand) {
            (Some(start), _) => UnitWalk::at_entry(b, u, start),
            (None, Some((f, left))) => UnitWalk::of_standup(b, u, f, left),
            _ => UnitWalk::of(b, u),
        }
    }

    /// A unit that has not entered the board, walking on at edge hex and facing `start` (Core p.37, p.224: its MP are counted from
    /// the first full hex, so stepping onto the edge hex costs that hex's MP). None: the hex cannot be entered.
    pub fn at_entry(b: &Battle, u: UnitId, start: State) -> Option<UnitWalk> {
        let m = &b.units[u];
        let (_, off) = crate::buildings::walk_on(b, u, hex_geometry::ground_label(&hex_geometry::hex_label(start.0, start.1).ok()?))?;
        let run = compute_running_mp(m);
        if off > run {
            return None;
        }
        Some(UnitWalk { blocked: blocked_set(&m.blocked_hex), level_limit: b.ground_limit(u).on_board(), walk: compute_walk_mp(m), run, start, off, entered: Some(start), stand: false, tail: 0, due: false })
    }

    /// Every edge hex and facing the unit could walk on at (not a blocked hex, the step in affordable).
    pub fn entry_starts(b: &Battle, u: UnitId, edge: &[String]) -> Vec<State> {
        let blocked = blocked_set(&b.units[u].blocked_hex);
        let mut out = Vec::new();
        for label in edge {
            let Some((place, _)) = crate::buildings::walk_on(b, u, label) else { continue };
            let Ok((x, y)) = hex_geometry::parse_hex_label(&place) else { continue };
            if blocked.contains(&(x, y)) {
                continue;
            }
            for f in 0..6 {
                if UnitWalk::at_entry(b, u, (x, y, f)).is_some() {
                    out.push((x, y, f));
                }
            }
        }
        out
    }

    /// The walks from all of them.
    fn entries(b: &Battle, u: UnitId, edge: &[String]) -> Vec<UnitWalk> {
        UnitWalk::entry_starts(b, u, edge).into_iter().filter_map(|start| UnitWalk::at_entry(b, u, start)).collect()
    }

    /// The piloting rolls and hazard of stepping onto the edge hex (what `entry_options` adds to the walk's own): (always, on a run, hazard).
    pub fn entry_gate(&self, b: &Battle) -> (i64, i64, f64) {
        if self.entered.is_none() {
            return (0, 0, 0.0);
        }
        let Some(info) = hex_geometry::hex_label(self.start.0, self.start.1).ok().and_then(|l| b.board.hexes.get(&l)) else { return (0, 0, 0.0) };
        let (a, r) = if self.level_limit.mover == crate::terrain_rules::Mover::Mech { crate::terrain_rules::step_psrs(None, info, false) } else { (0, 0) };
        (a, r, crate::terrain_rules::step_hazard(info, 2))
    }

    /// The walker for this unit's move (the same limits `ranged_combat::path_to` searches with).
    pub fn walker<'a>(&'a self, b: &'a Battle) -> Walker<'a> {
        Walker { board: &b.board, blocked: &self.blocked, level_limit: self.level_limit, budget: self.run - self.off - self.tail, backward_mp: if self.walk - self.off > 0 { Some(self.walk - self.off) } else { None } }
    }

    /// The MP left after `spent` on the route, and the walking points among them a leg may use to back up (Core p.51: backward steps use walking
    /// points only, so they stop at the walk points still unspent; None = no backing up, the way every leg was drawn before the Back up button).
    fn left(&self, spent: i64, back: bool) -> (i64, Option<i64>) {
        (self.run - self.off - self.tail - spent, Some(self.walk - self.off - spent).filter(|w| back && *w > 0))
    }
}

/// THE SEARCHES OF ONE QUESTION. A unit coming on may do it by every hex of its edge and every facing, and most of those ways on arrive at a waypoint
/// facing one of the same six ways, only with more or fewer points left. What can be done with fewer points is part of what can be done with more, so one
/// search with the most points answers for all of them.
struct Searches<'a> {
    search: Search<'a>,
    /// (from, MP for backing up) -> the most points any asker has there, and the table once it is made
    made: HashMap<From, (i64, Option<MovementTable>)>,
    /// does one search answer for fewer points too? Not for infantry, whose first step may cost all it has, or a WiGE, which must fly so far or stay
    shares: bool,
}

/// (x, y, facing), the MP for backing up, and the points left where they cannot be shared.
type From = (State, Option<i64>, i64);

impl<'a> Searches<'a> {
    /// `goal`: only the way to this hex is asked for.
    fn of(b: &'a Battle, uw: &'a UnitWalk, goal: Option<Hex>) -> Searches<'a> {
        let shares = !matches!(uw.level_limit.mover, Mover::Foot(..) | Mover::Skimmer { .. });
        let mut search = b.search(uw.level_limit, &uw.blocked);
        search.goal = goal;
        Searches { search, made: Default::default(), shares }
    }
    fn key(&self, from: State, left: (i64, Option<i64>)) -> From {
        (from, left.1, if self.shares { 0 } else { left.0 })
    }
    /// Says that a table from here will be asked for.
    fn will_ask(&mut self, from: State, left: (i64, Option<i64>)) {
        let most = &mut self.made.entry(self.key(from, left)).or_insert((left.0, None)).0;
        *most = left.0.max(*most);
    }
    /// The table of a way on from here. It may hold ends for more points than are `left`: they are for the caller to leave out.
    fn table_from(&mut self, from: State, left: (i64, Option<i64>)) -> Option<&MovementTable> {
        if left.0 < 0 {
            return None;
        }
        let key = self.key(from, left);
        let (most, table) = self.made.get_mut(&key).expect("a table that was asked for");
        if table.is_none() {
            *table = self.search.table(from.0, from.1, from.2, *most, left.1, true).ok();
        }
        table.as_ref()
    }
}

/// Walks `path` from the unit's start through the step walker: the state at its end (hexes moved, MP, PSRs, hazard) and the steps.
/// None if the walker refuses a step (it never does for a route the DP built: `tests/step_walk.rs`).
pub fn replay(b: &Battle, uw: &UnitWalk, path: &Path) -> Option<(WalkState, Vec<Step>)> {
    let steps = steps_of_path(uw.start.2, path);
    let w = uw.walker(b);
    let start = w.start(uw.start.0, uw.start.1, uw.start.2).ok()?;
    let states = w.walk(&start, &steps).ok()?;
    Some((states.last().cloned().unwrap_or(start), steps))
}

/// The DP's name for a step (`MovementTable::path`): "turn" has no direction, the lateral shifts name their side.
fn step_name(s: Step) -> &'static str {
    match s {
        Step::Forward => "forward",
        Step::Backward => "backward",
        Step::LateralLeft => "lateral_left",
        Step::LateralRight => "lateral_right",
        Step::BackLateralLeft => "lateral_left_back",
        Step::BackLateralRight => "lateral_right_back",
        Step::TurnLeft | Step::TurnRight | Step::TurnLeft2 | Step::TurnRight2 | Step::TurnAbout => "turn",
    }
}

/// A route given as steps, back in the DP's shape ((name, state after, MP so far)): what `walk_path` walks. None if a step is refused.
pub fn path_of_steps(b: &Battle, uw: &UnitWalk, steps: &[Step]) -> Option<Path> {
    let w = uw.walker(b);
    let start = w.start(uw.start.0, uw.start.1, uw.start.2).ok()?;
    let states = w.walk(&start, steps).ok()?;
    Some(steps.iter().zip(states.iter()).map(|(s, st)| (step_name(*s), st.state(), st.mp)).collect())
}

/// The route through the waypoints: where it ends, how it faces, what it has cost and every step.
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    pub at: (i64, i64),
    pub facing: i64,
    pub spent: i64,
    pub path: Path,
    /// EVERY facing the route can arrive at the last waypoint in, the cheapest route for each, lowest facing first: (facing, MP spent,
    /// route). `facing` / `spent` / `path` above are the cheapest of them. The way on from the last waypoint is searched from all of them
    /// (bug B2, the owner 2026-12-07: "back one hex, turn right, back another" arrives facing the other way at the same cost as a back-lateral
    /// shift; searching on only from the cheapest arrival lost that facing, so its turn buttons never appeared).
    pub ends: Vec<(i64, i64, Path)>,
}

/// The cheapest route from the unit's start through every waypoint in turn (any facing at each; the cheapest total wins, the lowest facing
/// on a tie). Err: why not, in words for the page.
pub fn chain(b: &Battle, uw: &UnitWalk, waypoints: &[(i64, i64)]) -> Result<Chain, String> {
    if waypoints.is_empty() {
        return Err("which waypoints?".to_string());
    }
    chain_back(b, uw, waypoints, &[])
}

/// `chain`, where leg i (the way to waypoint i) may back up if `backs[i]` (the Back up button was on when it was drawn). No waypoints is
/// allowed: the chain is then the unit's own start (the page asks for the places it can back up to from where it stands).
pub fn chain_back(b: &Battle, uw: &UnitWalk, waypoints: &[(i64, i64)], backs: &[bool]) -> Result<Chain, String> {
    chains(b, std::slice::from_ref(uw), waypoints, backs)[0].clone().ok_or(NO_WAY.to_string())
}

const NO_WAY: &str = "that hex cannot be reached through the waypoints with the points you have";

/// THE ROUTE BEING DRAWN, KEPT between one tap and the next: each tap adds a waypoint to the ones before it, asks again for the same ones (which way to face,
/// what to roll) or takes the last one back. Kept on the battle until the board changes, for the one unit whose route is being drawn.
#[derive(Debug)]
pub struct Drawing {
    /// everything besides the board that the searches read: the ways the unit may start
    walks: Vec<UnitWalk>,
    /// each waypoint, whether its leg may back up, and the way there from each of `walks` (None: there is none)
    legs: Vec<(Hex, bool, Chains)>,
}

type Chains = std::sync::Arc<Vec<Option<Chain>>>;

/// The route through `waypoints` from each of `walks`, which are all of one unit and differ only in where they start.
fn chains(b: &Battle, walks: &[UnitWalk], waypoints: &[(i64, i64)], backs: &[bool]) -> Chains {
    let asked = |i: usize| (waypoints[i], backs.get(i).copied().unwrap_or(false));
    let mut drawing = b.drawing.borrow_mut().take().filter(|d| d.walks == walks).unwrap_or_else(|| Drawing { walks: walks.to_vec(), legs: Vec::new() });
    let same = (0..waypoints.len().min(drawing.legs.len())).take_while(|i| (drawing.legs[*i].0, drawing.legs[*i].1) == asked(*i)).count();
    drawing.legs.truncate(same);
    let start = || -> Chains { std::sync::Arc::new(walks.iter().map(|uw| Some(Chain { at: (uw.start.0, uw.start.1), facing: uw.start.2, spent: 0, path: vec![], ends: vec![(uw.start.2, 0, vec![])] })).collect()) };
    if crate::fasthash::check_caches() {
        let mut fresh = start();
        for (to, back, kept) in &drawing.legs {
            fresh = std::sync::Arc::new(leg(b, walks, &fresh, *to, *back));
            assert!(fresh == *kept, "a drawn route went stale");
        }
    }
    let mut got = drawing.legs.last().map_or_else(start, |l| l.2.clone());
    for i in same..waypoints.len() {
        let (to, back) = asked(i);
        got = std::sync::Arc::new(leg(b, walks, &got, to, back));
        drawing.legs.push((to, back, got.clone()));
    }
    *b.drawing.borrow_mut() = Some(drawing);
    got
}

/// Each of `from` taken on to the hex `to`.
fn leg(b: &Battle, walks: &[UnitWalk], from: &[Option<Chain>], to: Hex, back: bool) -> Vec<Option<Chain>> {
    let Some(uw) = walks.first() else { return Vec::new() };
    let mut searches = Searches::of(b, uw, Some(to));
    // (a hex further off than the points left is out of reach: every step costs at least one)
    let within = |at: (i64, i64), left: i64| crate::los::hex_distance(at, to) <= left;
    for (uw, c) in walks.iter().zip(from) {
        for (c, (f, spent, _)) in c.iter().flat_map(|c| c.ends.iter().map(move |e| (c, e))) {
            let left = uw.left(*spent, back);
            if within(c.at, left.0) {
                searches.will_ask((c.at.0, c.at.1, *f), left);
            }
        }
    }
    let mut out = Vec::with_capacity(walks.len());
    for (uw, c) in walks.iter().zip(from) {
        let Some(c) = c else {
            out.push(None);
            continue;
        };
        // facing at `to` -> (MP spent, the route so far)
        let mut next: BTreeMap<i64, (i64, Path)> = BTreeMap::new();
        for (f, spent, route) in &c.ends {
            let left = uw.left(*spent, back);
            if !within(c.at, left.0) {
                continue;
            }
            let Some(t) = searches.table_from((c.at.0, c.at.1, *f), left) else { continue };
            for f2 in 0..6 {
                let state = (to.0, to.1, f2);
                let Some(mp) = t.fewest(&state).filter(|mp| *mp <= left.0) else { continue };
                if next.get(&f2).is_some_and(|(have, _)| *have <= spent + mp) {
                    continue;
                }
                next.insert(f2, (spent + mp, on_from(route, *spent, t.path(state, mp))));
            }
        }
        let ends: Vec<(i64, i64, Path)> = next.into_iter().map(|(f, (spent, path))| (f, spent, path)).collect();
        out.push(ends.iter().min_by_key(|(_, spent, _)| *spent).cloned().map(|(facing, spent, path)| Chain { at: to, facing, spent, path, ends }));
    }
    out
}

/// `route`, which cost `spent`, and `way` after it.
fn on_from(route: &Path, spent: i64, way: Path) -> Path {
    route.iter().copied().chain(way.into_iter().map(|(name, st, mm)| (name, st, spent + mm))).collect()
}

/// The numbers of one way to end the move.
pub struct End {
    pub state: State,
    pub hex: String,
    pub facing: &'static str,
    pub mode: &'static str,
    pub mp: i64,
    /// the whole route: the chain, then the way on from its end
    pub path: Path,
    pub walked: WalkState,
    pub steps: Vec<Step>,
}

/// Every (hex, facing, mode) the move can end in from the end of the chain with the points left, the cheapest of each, with the whole
/// route (the chain, then the way on) and its numbers read off a replay.
pub fn reach(b: &Battle, uw: &UnitWalk, chain: &Chain) -> Vec<End> {
    reach_back(b, uw, chain, false)
}

/// `reach`, with the way on from the chain's end allowed to back up (`back`). The way on is searched from every facing the chain can arrive
/// in (`Chain::ends`): each (hex, facing, mode) keeps the cheapest total over all of them (the lowest arrival facing on a tie, the order
/// `finish_with` picks in too, so what the page shows is what the unit walks).
pub fn reach_back(b: &Battle, uw: &UnitWalk, chain: &Chain, back: bool) -> Vec<End> {
    let from = [(uw.clone(), chain.clone())];
    let ends = Onward::after(b, &from, back).ends(b, uw, chain, &|_, _, _| true);
    ends
}

/// `reach_back` for each of several starts of one unit, which share their searches.
pub struct Onward<'a> {
    searches: Searches<'a>,
    back: bool,
}

impl<'a> Onward<'a> {
    pub fn after(b: &'a Battle, chains: &'a [(UnitWalk, Chain)], back: bool) -> Onward<'a> {
        let mut searches = Searches::of(b, &chains[0].0, None);
        for (uw, c) in chains {
            for (f, spent, _) in &c.ends {
                searches.will_ask((c.at.0, c.at.1, *f), uw.left(*spent, back));
            }
        }
        Onward { searches, back }
    }

    /// The ends of one of the starts that are `wanted`, asked with an end's state, mode and MP before its route is worked out.
    pub fn ends(&mut self, b: &Battle, uw: &UnitWalk, chain: &Chain, wanted: &dyn Fn(State, &'static str, i64) -> bool) -> Vec<End> {
        // (hex x, y, facing, mode) -> (total MP, MP of the way on, which arrival)
        let mut best: BTreeMap<(i64, i64, i64, &'static str), (i64, i64, usize)> = BTreeMap::new();
        for (k, (f, spent, _)) in chain.ends.iter().enumerate() {
            let left = uw.left(*spent, self.back);
            let Some(t) = self.searches.table_from((chain.at.0, chain.at.1, *f), left) else { continue };
            for ((x, y, f2), col) in t.iter() {
                for mp in col.iter().map(|e| e.mp as i64).filter(|mp| *mp <= left.0) {
                    let total = spent + mp;
                    let e = best.entry((x, y, f2, uw.mode_of(total))).or_insert((i64::MAX, mp, k));
                    if total < e.0 {
                        *e = (total, mp, k);
                    }
                }
            }
        }
        let mut out = Vec::with_capacity(best.len());
        for ((x, y, f2, mode), (total, leg_mp, k)) in best {
            let (state, mp) = ((x, y, f2), uw.whole(total) - uw.tail);
            if !wanted(state, mode, mp) {
                continue;
            }
            let (f, spent, route) = &chain.ends[k];
            let Some(t) = self.searches.table_from((chain.at.0, chain.at.1, *f), uw.left(*spent, self.back)) else { continue };
            let path = on_from(route, *spent, t.path(state, leg_mp));
            let Some((walked, steps)) = replay(b, uw, &path) else { continue };
            let (Ok(hex), Ok(facing)) = (hex_geometry::hex_label(x, y), hex_geometry::facing_to_compass(f2)) else { continue };
            out.push(End { state, hex, facing, mode, mp, path, walked, steps });
        }
        out
    }
}

/// What the page committed: the pick (with its route) and the PSRs and hazard of that route (what `PathGate` carries).
pub struct Drawn {
    pub pick: Pick,
    pub psrs: i64,
    pub hazard: f64,
}

/// The route through `waypoints` finished facing `facing` (0-5) in `mode` ("Walk" or "Run"), as the pick the unit will walk. Err: in words
/// for the page.
pub fn finish(b: &Battle, mover: UnitId, waypoints: &[(i64, i64)], facing: i64, mode: &str) -> Result<Drawn, String> {
    finish_back(b, mover, waypoints, &[], false, facing, mode)
}

/// `finish` for a route drawn with the Back up button: `backs` per leg, `back_reach` for the way on from the last waypoint. No waypoints is
/// allowed when `back_reach` is on (a move that only backs up from where the unit stands).
pub fn finish_back(b: &Battle, mover: UnitId, waypoints: &[(i64, i64)], backs: &[bool], back_reach: bool, facing: i64, mode: &str) -> Result<Drawn, String> {
    let uw = UnitWalk::of(b, mover).ok_or("the unit is not on the map")?;
    finish_cheapest(b, &[uw], waypoints, backs, back_reach, facing, mode)
}

/// `finish_back` from each of the ways a unit may start (on the map, at an edge hex, in a standing facing): the cheapest finished route wins, the first on a tie.
fn finish_cheapest(b: &Battle, walks: &[UnitWalk], waypoints: &[(i64, i64)], backs: &[bool], back_reach: bool, facing: i64, mode: &str) -> Result<Drawn, String> {
    let chains = chains(b, walks, waypoints, backs);
    let mut why = NO_WAY.to_string();
    let Some(uw) = walks.first() else { return Err(why) };
    let mut searches = Searches::of(b, uw, None);
    for (uw, c) in walks.iter().zip(chains.iter()) {
        for (c, (f, spent, _)) in c.iter().flat_map(|c| c.ends.iter().map(move |e| (c, e))) {
            searches.will_ask((c.at.0, c.at.1, *f), uw.left(*spent, back_reach));
        }
    }
    let mut best: Option<Drawn> = None;
    for (uw, c) in walks.iter().zip(chains.iter()) {
        match c.as_ref().ok_or(NO_WAY.to_string()).and_then(|c| finish_with(b, uw, c, &mut searches, back_reach, facing, mode)) {
            Ok(d) if best.as_ref().is_none_or(|x| d.pick.mp_spent < x.pick.mp_spent) => best = Some(d),
            Ok(_) => {}
            Err(e) => why = e,
        }
    }
    best.ok_or(why)
}

/// The route `ch` finished facing `facing` in `mode`.
fn finish_with(b: &Battle, uw: &UnitWalk, ch: &Chain, searches: &mut Searches, back_reach: bool, facing: i64, mode: &str) -> Result<Drawn, String> {
    let state = (ch.at.0, ch.at.1, facing);
    // the cheapest way to end here facing that way whose total puts the move in the mode asked for (a longer one spins on the spot), over
    // every facing the route can arrive in (`Chain::ends`; the lowest arrival facing on a tie, as `reach_back` picks)
    let mut best: Option<(i64, Path)> = None;
    for (f, spent, route) in &ch.ends {
        let left = uw.left(*spent, back_reach);
        let Some(t) = searches.table_from((ch.at.0, ch.at.1, *f), left) else { continue };
        let Some(mp) = t.get(&state).and_then(|col| col.iter().map(|e| e.mp as i64).filter(|mp| *mp <= left.0).filter(|mp| mode.is_empty() || uw.mode_of(spent + mp) == mode).min()) else { continue };
        if best.as_ref().is_none_or(|(total, ..)| spent + mp < *total) {
            best = Some((spent + mp, on_from(route, *spent, t.path(state, mp))));
        }
    }
    let (_, path) = best.ok_or_else(|| format!("that facing in {} mode is not possible on this route", mode))?;
    let (walked, steps) = replay(b, uw, &path).ok_or("the route is not walkable")?;
    let total = uw.whole(walked.mp);
    let mode_name = uw.mode_of(walked.mp);
    let run = mode_name == "Run";
    let (ea, er, eh) = uw.entry_gate(b);
    Ok(Drawn {
        pick: Pick {
            hex: hex_geometry::hex_label(ch.at.0, ch.at.1)?,
            facing: hex_geometry::facing_to_compass(facing)?.to_string(),
            mode: mode_name.to_string(),
            // an entering unit's first hex counts as a hex moved (the same count `entry_options` makes)
            fc: walked.forward_count + uw.entered.is_some() as i64 + (uw.tail > 0) as i64,
            mp_spent: total,
            charge: uw.tail > 0,
            dfa: false,
            route: Some(steps),
            entry: uw.entered,
            stand: if uw.stand { Some((uw.start.2, uw.run)) } else { None },
            on: None,
        },
        psrs: walked.always_psrs + ea + if run { walked.run_psrs + er } else { 0 },
        hazard: walked.hazard + eh,
    })
}

/// A unit not yet on the board, with the places it can walk on from (`edge`): the walk and the chain through `waypoints` from the
/// cheapest edge hex and facing that can make it (the total MP, the entering step included, decides; the lowest hex on a tie).
pub fn entry_chain(b: &Battle, mover: UnitId, edge: &[String], waypoints: &[(i64, i64)], backs: &[bool]) -> Result<(UnitWalk, Chain), String> {
    entry_chains(b, mover, edge, waypoints, backs).map(|mut v| v.remove(0))
}

/// Every walk-on start (edge hex and facing) that can make the route through `waypoints`, cheapest first (the lowest hex on a tie). The
/// page's options at the last waypoint are the union over all of them: the owner, 2026-12-21: "Since there are no waypoints on the map
/// selected by me yet, the engine should be presenting both options as valid" (two edge hexes reach one hill hex, the difference is the
/// final facing; offering only the cheapest start's facings hid the other and, when the cheapest start leaves no MP, every turn arrow).
pub fn entry_chains(b: &Battle, mover: UnitId, edge: &[String], waypoints: &[(i64, i64)], backs: &[bool]) -> Result<Vec<(UnitWalk, Chain)>, String> {
    if waypoints.is_empty() {
        return Err("which waypoints?".to_string());
    }
    let walks = UnitWalk::entries(b, mover, edge);
    let mut all: Vec<(UnitWalk, Chain)> = chains(b, &walks, waypoints, backs).iter().cloned().zip(walks.iter()).filter_map(|(c, uw)| Some((uw.clone(), c?))).collect();
    if all.is_empty() {
        return Err(NO_WAY.to_string());
    }
    all.sort_by_key(|(uw, c)| uw.off + c.spent);   // stable: the order entry_starts gives breaks a tie
    Ok(all)
}

/// `finish_back` for a unit entering the board: tried from every edge hex and facing, the cheapest finished route wins.
pub fn finish_entry(b: &Battle, mover: UnitId, edge: &[String], waypoints: &[(i64, i64)], backs: &[bool], back_reach: bool, facing: i64, mode: &str) -> Result<Drawn, String> {
    if waypoints.is_empty() {
        return Err("which waypoints?".to_string());
    }
    finish_cheapest(b, &UnitWalk::entries(b, mover, edge), waypoints, backs, back_reach, facing, mode)
}

/// The steps of the route a pick carries, as a path (None: it carries none): what the confirmation card works its piloting rolls out from.
/// A route that enters the board begins with the "enter" step onto its edge hex, and its MP count that step.
pub fn route_path(b: &Battle, mover: UnitId, pick: &Pick) -> Option<Path> {
    let steps = pick.route.as_ref()?;
    let uw = UnitWalk::of_pick(b, mover, pick)?;
    let path = path_of_steps(b, &uw, steps)?;
    if uw.entered.is_none() {
        return Some(path);
    }
    let mut out: Path = vec![("enter", uw.start, uw.off)];
    out.extend(path.into_iter().map(|(name, st, mp)| (name, st, mp + uw.off)));
    Some(out)
}

/// The PSRs and hazard of the route a pick carries (None: it carries none), what `orchestrator::walk_path` is to roll: the route's own, not
/// the search's cheapest to the same end.
pub fn route_gate(b: &Battle, mover: UnitId, pick: &Pick) -> Option<(i64, f64)> {
    let steps = pick.route.as_ref()?;
    let uw = UnitWalk::of_pick(b, mover, pick)?;
    let path = path_of_steps(b, &uw, steps)?;
    let (walked, _) = replay(b, &uw, &path)?;
    let (ea, er, eh) = uw.entry_gate(b);
    let run = pick.mode == "Run";
    Some((walked.always_psrs + ea + if run { walked.run_psrs + er } else { 0 }, walked.hazard + eh))
}

/// The facings the rest of a move may begin in: any for a 'Mech that stands up, its own for a vehicle that slipped or met a mine.
fn restart_facings(b: &Battle, u: UnitId) -> Vec<i64> {
    let m = &b.units[u];
    crate::move_options::restart_facings(m, hex_geometry::compass_to_facing(&m.facing).unwrap_or(0))
}

/// A prone unit standing up with `left` MP to walk after the stand: the chain through `waypoints` from each of the six facings it may stand in
/// (any facing is free, Core p.51) that can make it, the cheapest first (the lowest facing on a tie). The owner, 2026-12-13: stand-up moves take
/// waypoints. No waypoints is allowed (a move that only backs up), as in `chain_back`.
pub fn stand_chains(b: &Battle, mover: UnitId, left: i64, waypoints: &[(i64, i64)], backs: &[bool]) -> Result<Vec<(UnitWalk, Chain)>, String> {
    let walks: Vec<UnitWalk> = restart_facings(b, mover).into_iter().filter_map(|f| UnitWalk::of_standup(b, mover, f, left)).collect();
    let mut all: Vec<(UnitWalk, Chain)> = chains(b, &walks, waypoints, backs).iter().cloned().zip(walks.iter()).filter_map(|(c, uw)| Some((uw.clone(), c?))).collect();
    if all.is_empty() {
        return Err(NO_WAY.to_string());
    }
    all.sort_by_key(|(_, c)| c.spent);
    Ok(all)
}

/// `finish_back` for a unit that stood up: tried from each standing facing, the cheapest finished route in `mode` wins ("" = any mode).
pub fn finish_stand(b: &Battle, mover: UnitId, left: i64, waypoints: &[(i64, i64)], backs: &[bool], back_reach: bool, facing: i64, mode: &str) -> Result<Drawn, String> {
    let walks: Vec<UnitWalk> = restart_facings(b, mover).into_iter().filter_map(|f| UnitWalk::of_standup(b, mover, f, left)).collect();
    finish_cheapest(b, &walks, waypoints, backs, back_reach, facing, mode)
}

/// A charge on a drawn route (the owner, 2026-12-13): the unit walks `waypoints` to the stop hex (the last one), ends facing the target, and the
/// step into the target's hex (`tail` MP, not walked) counts in its total, its mode and its hexes moved. The pick is a charge.
pub fn finish_charge(b: &Battle, mover: UnitId, waypoints: &[(i64, i64)], backs: &[bool], facing: i64, tail: i64) -> Result<Drawn, String> {
    let mut uw = UnitWalk::of(b, mover).ok_or("the unit is not on the map")?;
    uw.tail = tail;
    if uw.run - uw.tail < 0 {
        return Err("the charge costs more than the points you have".to_string());
    }
    let d = finish_cheapest(b, &[uw.clone()], waypoints, backs, false, facing, "")?;
    if d.pick.mp_spent > uw.run {
        return Err("the charge costs more than the points you have".to_string());
    }
    Ok(d)
}
