// Translated from pathfinder/pathfinder.py (session 22); the search and its table on plain arrays since 2026-12-23 (CR-WALK-ON-SPEED), same answers in
// the same order.
//! The DP engine: the table of (x, y, facing, mp_spent) -> most forward moves achievable landing in that state.

use crate::fasthash::HashSet;

use crate::fasthash::IndexMap;

use crate::board_parser::Board;
use crate::hex_geometry::{hex_label, State, FACING_DELTAS, INSIDE_X};
use crate::terrain_rules::{self, GroundLimit};

pub type Hex = (i64, i64);

/// One way of ending a move in a state: the MP it takes, the most hexes forward it can count for that many MP, and what that way asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct End {
    pub mp: i32,
    pub fc: i32,
    /// terrain PSRs of the way, whatever the mode, and those of a run only (0 in a table without `psrs`)
    pub always: i32,
    pub run_only: i32,
    /// expected damage of the hexes entered
    pub hazard: f64,
    /// what the sideslips on the way may cost at Flank speed (slips.rs); 0 where they are not counted
    pub slip: f64,
}

/// The states a search reached, in the order it first reached them (the Python dict's insertion order), each with its ways of ending there from the
/// fewest MP up. One flat block: a fast flyer reaches thousands of states with a dozen ways each, and an `IndexMap` of maps for each number spent most
/// of a big battle's time on hashing (the owner's report of 2026-12-23; before that a tenth of its memory, CR-STRESS-1).
#[derive(Clone, Debug, Default)]
pub struct MovementTable {
    states: Vec<State>,
    /// where each state's ends begin in `ends`, and one more for the end of the last
    first: Vec<u32>,
    ends: Vec<End>,
    /// a state's number + 1 by its place and facing (`Span`), 0 = not reached
    at: Vec<u32>,
    span: Span,
    /// was the search one that counts PSRs and hazards?
    pub psrs: bool,
    /// a table built with `keep_parents`: the search's nodes by MP spent, and the node behind each of `ends`
    ways: Option<(Vec<Vec<Way>>, Vec<u32>)>,
}

/// What a table keeps of a `Node`: the last step of a way.
#[derive(Clone, Copy, Debug)]
struct Way {
    x: i32,
    y: i32,
    prev: u32,
    prev_mp: u16,
    facing: u8,
    step: u8,
}

impl MovementTable {
    fn no(&self, state: &State) -> Option<usize> {
        let place = self.span.place(state.0, state.1)?;
        let no = *self.at.get(place * 6 + usize::try_from(state.2).ok().filter(|f| *f < 6)?)?;
        // (the place of a point that is no hex center is that of a hex beside it)
        (no > 0 && self.states[no as usize - 1] == *state).then(|| no as usize - 1)
    }
    fn of(&self, no: usize) -> &[End] {
        &self.ends[self.first[no] as usize..self.first[no + 1] as usize]
    }
    /// The ways of ending in `state`; None when the move cannot.
    pub fn get(&self, state: &State) -> Option<&[End]> {
        self.no(state).map(|n| self.of(n))
    }
    /// The way of ending in `state` that takes `mp` MP.
    pub fn end(&self, state: &State, mp: i64) -> Option<&End> {
        self.get(state)?.iter().find(|e| e.mp as i64 == mp)
    }
    /// The fewest MP that end a move in `state`.
    pub fn fewest(&self, state: &State) -> Option<i64> {
        self.get(state)?.iter().map(|e| e.mp as i64).min()
    }
    pub fn iter(&self) -> impl Iterator<Item = (State, &[End])> {
        self.states.iter().enumerate().map(|(n, s)| (*s, self.of(n)))
    }

    /// PathTable.path: [(step, (x, y, facing), mp after)] from the start to `state` at `mp` (needs keep_parents).
    pub fn path(&self, state: State, mp: i64) -> Vec<(&'static str, State, i64)> {
        let (layers, won) = self.ways.as_ref().expect("keep_parents");
        let n = self.no(&state).expect("a state the search reached");
        let i = self.first[n] as usize + self.of(n).iter().position(|e| e.mp as i64 == mp).expect("an end at this MP");
        let (mut mp, mut node) = (mp, won[i]);
        let mut out = Vec::new();
        while node != NONE {
            let k = &layers[mp as usize][node as usize];
            if k.prev == NONE {
                break;
            }
            out.push((STEPS[k.step as usize], (k.x as i64, k.y as i64, k.facing as i64), mp));
            (mp, node) = (k.prev_mp as i64, k.prev);
        }
        out.reverse();
        out
    }

    /// From the ends as they were found: (state number, end, node), any one state's in order of MP.
    fn put_together(states: Vec<State>, found: &[(u32, End, u32)], psrs: bool, layers: Option<Vec<Vec<Way>>>) -> MovementTable {
        let mut first = vec![0u32; states.len() + 1];
        for (s, ..) in found {
            first[*s as usize + 1] += 1;
        }
        for i in 1..first.len() {
            first[i] += first[i - 1];
        }
        let mut next = first.clone();
        let mut ends = vec![End::default(); found.len()];
        let mut won = if layers.is_some() { vec![NONE; found.len()] } else { Vec::new() };
        for (s, e, node) in found {
            let i = next[*s as usize] as usize;
            next[*s as usize] += 1;
            ends[i] = *e;
            if layers.is_some() {
                won[i] = *node;
            }
        }
        let span = Span::around(&states);
        let mut at = vec![0u32; span.places() * 6];
        for (n, s) in states.iter().enumerate() {
            at[span.place(s.0, s.1).unwrap() * 6 + s.2 as usize] = n as u32 + 1;
        }
        MovementTable { states, first, ends, at, span, psrs, ways: layers.map(|l| (l, won)) }
    }
}

/// Numbers for the hexes of a rectangle, so that what is known of each stands in a plain array. The insides of buildings
/// (`hex_geometry::INSIDE_X`) have numbers of their own after those of the hexes.
#[derive(Clone, Copy, Debug, Default)]
struct Span {
    x0: i64,
    top: i64,
    cols: i64,
    rows: i64,
    inside: bool,
}

impl Span {
    fn of_board(board: &Board) -> Span {
        let (cols, rows, inside) = board.extent();
        Span { x0: 0, top: 0, cols, rows, inside }
    }
    fn around(states: &[State]) -> Span {
        let (mut x0, mut x1, mut y0, mut y1, mut inside) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN, false);
        for s in states {
            let (x, y) = crate::hex_geometry::ground((s.0, s.1));
            inside |= x != s.0;
            (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
        }
        if x0 > x1 { Span::default() } else { Span { x0, top: y1, cols: x1 - x0 + 1, rows: ((y1 - y0) >> 1) + 1, inside } }
    }
    fn places(&self) -> usize {
        (self.cols * self.rows) as usize * if self.inside { 2 } else { 1 }
    }
    /// (y falls by 2 from hex to hex down a column)
    #[inline]
    fn place(&self, x: i64, y: i64) -> Option<usize> {
        let (within, x) = if x >= INSIDE_X { (true, x - INSIDE_X) } else { (false, x) };
        let (col, row) = (x - self.x0, (self.top - y) >> 1);
        if col < 0 || col >= self.cols || row < 0 || row >= self.rows || (within && !self.inside) {
            return None;
        }
        Some((col * self.rows + row) as usize + if within { (self.cols * self.rows) as usize } else { 0 })
    }
}

/// Phase 1: uniform 1-MP layered sweep, unbounded plane.
fn build_flat(start_x: i64, start_y: i64, start_facing: i64, mp_budget: i64) -> MovementTable {
    let mut numbers: IndexMap<State, u32> = IndexMap::default();
    let mut found: Vec<(u32, End, u32)> = Vec::new();
    let mut record = |state: State, mp: i64, fc: i64| {
        let n = numbers.len() as u32;
        found.push((*numbers.entry(state).or_insert(n), End { mp: mp as i32, fc: fc as i32, ..End::default() }, NONE));
    };
    let start_state = (start_x, start_y, start_facing);
    record(start_state, 0, 0);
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
            record(state, mp + 1, fc);
        }
        layer = next_layer;
    }
    MovementTable::put_together(numbers.into_keys().collect(), &found, false, None)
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

/// A search state's "last move" for a vehicle that has made a risky turn (`vehicle_move::turn_risks`) since it last entered a hex: entering the next one
/// asks for a Driving Skill Roll if it is at Flank speed (TW pp.62, 67).
pub(crate) const TURNED_AT_SPEED: i64 = 2;

/// A lateral shift costs this much more than a step ahead into the same hex (Core p.236, p.238).
pub const LATERAL_SHIFT_EXTRA_MP: i64 = 1;

/// The four hexes a lateral shift can reach, as (offset of the hexside from the facing, is it backward movement): front-left (-1) and
/// front-right (+1) are forward shifts; rear-left (-2) and rear-right (+2) are backward ones (a 'Mech must walk to make them).
pub const LATERAL_OFFSETS: [(i64, bool, &str); 4] = [(-1, false, "lateral_left"), (1, false, "lateral_right"), (-2, true, "lateral_left_back"), (2, true, "lateral_right_back")];

/// "No node", "no way back".
const NONE: u32 = u32::MAX;

/// The names of the steps a route is made of (`MovementTable::path`); `LATERAL_OFFSETS` has the last four in this order.
const STEPS: [&str; 7] = ["forward", "backward", "turn", LATERAL_OFFSETS[0].2, LATERAL_OFFSETS[1].2, LATERAL_OFFSETS[2].2, LATERAL_OFFSETS[3].2];
const FORWARD: u8 = 0;
const BACKWARD: u8 = 1;
const TURN: u8 = 2;
const LATERAL: u8 = 3;

/// Where the search has been at some MP spent, and the best way there. What tells two apart is the place, the facing, `last` and `used_back` (the
/// Python's search key); `slot` is a number for all of it.
#[derive(Clone, Copy, Debug)]
struct Node {
    hazard: f64, // 0 or less: the expected damage, taken off
    /// the price of the sideslips behind it (slips.rs), and of the one its next step would risk after a turn at speed
    slip: (f64, f64),
    x: i32,
    y: i32,
    slot: u32,
    place: u32,
    /// the node before, in the layer of `prev_mp`
    prev: u32,
    prev_mp: i32,
    fc: i32,
    always: i16,
    run_only: i16,
    /// the last move: 0 none, 1 forward, -1 backward, `TURNED_AT_SPEED`; an AirMech counts the hexes since its last turn in the tens, up to its turn mode (airmech.rs)
    last: i16,
    facing: u8,
    used_back: bool,
    step: u8,
}

/// What a way is judged by: its hazard (as `Node::hazard`), the price of its slips, its hexes forward and its PSRs.
type Worth = (f64, f64, i32, i32);

/// Is way `a` better than `b`: less damage, then less to lose in a slip, then more hexes forward, then fewer PSRs?
#[inline]
fn better(a: Worth, b: Worth) -> bool {
    if a.0 != b.0 {
        return a.0 > b.0;
    }
    if a.1 != b.1 {
        return a.1 < b.1;
    }
    if a.2 != b.2 {
        return a.2 > b.2;
    }
    a.3 < b.3
}

impl Node {
    #[inline]
    fn worth(&self) -> Worth {
        (self.hazard, self.slip.0 + self.slip.1, self.fc, self.always as i32 + self.run_only as i32)
    }
}

impl End {
    #[inline]
    fn worth(&self) -> Worth {
        (-self.hazard, self.slip, self.fc, self.always + self.run_only)
    }
}

/// A step from one place in one direction, worked out once a search: where it leads and what it asks for.
#[derive(Clone, Copy, Default)]
struct Step {
    hazard: f64,
    x: i32,
    y: i32,
    place: u32,
    /// -1: not allowed
    cost: i16,
    always: i8,
    run_only: i8,
    known: bool,
    /// may only be cruised into (`vehicle_move::cruise_only`)
    slow: bool,
}

/// The arrays of a search, kept from one to the next: all zeros between two searches, which is quicker to put back than to make again.
#[derive(Default)]
struct Scratch {
    /// arrays for `Layer`s: a node's number + 1 in its layer, by `Node::slot`
    slots: Vec<Vec<u32>>,
    nodes: Vec<Vec<Node>>,
    /// by place, forward or backward, and direction
    steps: Vec<Step>,
    stepped: Vec<u32>,
    /// a state's number + 1, by place and facing
    states: Vec<u32>,
}

thread_local! {
    static SCRATCH: std::cell::RefCell<Scratch> = Default::default();
}

/// What the search has found at one number of MP spent, in the order it found it.
#[derive(Default)]
struct Layer {
    nodes: Vec<Node>,
    slots: Vec<u32>,
}

/// THE MOVEMENT SEARCH of one kind of mover over one board: Dial's algorithm (a layer of states for each number of MP spent), bounded by the board's edge.
/// A unit that walks onto the board is searched for from every edge hex and facing it may come on by, so what a step costs is kept from one start to the
/// next (`table` may be asked many times).
pub struct Search<'a> {
    board: &'a Board,
    limit: GroundLimit,
    blocked: &'a HashSet<Hex>,
    span: Span,
    hazardous: bool,
    /// no 'Mech piloting rolls (TW p.59)
    vehicle: bool,
    /// an AirMech on its jets: (turn mode, its first turns with no room ahead)
    jets: Option<(i64, bool)>,
    /// a flyer pays for its climb first and then flies level (flight.rs); the hazards of the ground are nothing to it
    climb: Option<i64>,
    /// how many numbers `last` can have (`last_no`)
    lasts: usize,
    /// what the kept steps were worked out for (`step`): PSRs counted or not
    counted: bool,
    scratch: Scratch,
    /// for a caller that only asks how to get to this hex, whichever way it faces there: a search ends once every facing there has its cheapest way. What
    /// its table then holds of other hexes is not all of it.
    pub goal: Option<Hex>,
}

impl Drop for Search<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return; // (the arrays may be half used)
        }
        self.forget_steps();
        SCRATCH.with(|kept| *kept.borrow_mut() = std::mem::take(&mut self.scratch));
    }
}

impl<'a> Search<'a> {
    pub fn new(board: &'a Board, limit: GroundLimit, blocked: &'a HashSet<Hex>) -> Search<'a> {
        use terrain_rules::Mover;
        let jets = if let Mover::Skimmer { legs, .. } = limit.mover { legs } else { None };
        let climb = if let Mover::Flyer { climb, .. } | Mover::Skimmer { climb, .. } | Mover::Diver { climb, .. } = limit.mover { Some(climb) } else { None };
        let span = Span::of_board(board);
        let mut scratch = SCRATCH.with(|s| s.take());
        if scratch.steps.len() < span.places() * 12 {
            scratch.steps.resize(span.places() * 12, Step::default());
        }
        if scratch.states.len() < span.places() * 6 {
            scratch.states.resize(span.places() * 6, 0);
        }
        Search { board, limit, blocked, span, hazardous: terrain_rules::has_hazard_terrain(board), vehicle: limit.mover != Mover::Mech, jets, climb, lasts: jets.map_or(5, |(mode, _)| 4 * mode.max(0) as usize + 5), counted: false, scratch, goal: None }
    }

    fn forget_steps(&mut self) {
        let s = &mut self.scratch;
        for i in s.stepped.drain(..) {
            s.steps[i as usize] = Step::default();
        }
    }

    /// A number for `Node::last`.
    #[inline]
    fn last_no(&self, last: i64) -> usize {
        (if self.jets.is_some() && last >= 0 { last / 10 * 4 + last % 10 + 1 } else { last + 1 }) as usize
    }
    #[inline]
    fn slot(&self, place: usize, facing: i64, last: i64, used_back: bool) -> u32 {
        (((place * 6 + facing as usize) * self.lasts + self.last_no(last)) * 2 + used_back as usize) as u32
    }

    fn hazard(&self, from: Hex, to: Hex) -> f64 {
        let board = self.board;
        let mut h = if self.hazardous && self.climb.is_none() { terrain_rules::step_hazard(board.info_xy(to.0, to.1).unwrap(), 2) } else { 0.0 };
        if board.interiors && !self.vehicle {
            h += crate::buildings::roof_hazard(board.info_xy(from.0, from.1), board.info_xy(to.0, to.1).unwrap(), &self.limit.buildings);
        }
        if board.interiors && matches!(self.limit.mover, terrain_rules::Mover::Vehicle(..)) {
            h += crate::hybrid_buildings::door_hazard(board.info_xy(to.0, to.1).unwrap());
        }
        h
    }

    /// The step from `node` in direction `dir`. `psrs`: with the PSRs and hazards of it, and a backward one up or down a level (it costs a PSR).
    #[inline]
    fn step(&mut self, node: &Node, dir: i64, backward: bool, psrs: bool) -> Step {
        let i = (node.place as usize * 2 + backward as usize) * 6 + dir as usize;
        let s = self.scratch.steps[i];
        if s.known {
            return s;
        }
        let s = self.work_out(node.x as i64, node.y as i64, dir, backward, psrs);
        self.scratch.steps[i] = s;
        self.scratch.stepped.push(i as u32);
        s
    }

    fn work_out(&self, x: i64, y: i64, dir: i64, backward: bool, psrs: bool) -> Step {
        let board = self.board;
        let no = Step { cost: -1, known: true, ..Step::default() };
        let (dx, dy) = FACING_DELTAS[dir as usize];
        // (`step_for`: for a 'Mech a building hex is its inside or its roof, by where the step comes from; the hex itself without CORE_BUILDINGS)
        let (tx, ty) = if psrs { board.step_for(&self.limit, (x, y), (x + dx, y + dy)) } else { (x + dx, y + dy) };
        let Some(there) = hex_info(board, self.blocked, tx, ty) else { return no };
        let here = board.info_xy(x, y);
        if !psrs && backward && here.is_some_and(|h| h.level != there.level) {
            return no;
        }
        let Some(cost) = terrain_rules::step_cost(here, there, self.limit, backward) else { return no };
        let (always, run_only) = if psrs && !self.vehicle { terrain_rules::step_psrs(here, there, backward) } else { (0, 0) };
        Step {
            hazard: if psrs { self.hazard((x, y), (tx, ty)) } else { 0.0 },
            x: tx as i32,
            y: ty as i32,
            place: self.span.place(tx, ty).expect("a hex of the board") as u32,
            cost: cost as i16,
            always: always as i8,
            run_only: run_only as i8,
            known: true,
            slow: self.vehicle && crate::vehicle_move::cruise_only(self.limit, here, there),
        }
    }

    /// The layer `mp`, made if need be.
    fn layer<'l>(&mut self, layers: &'l mut Vec<Layer>, mp: usize) -> &'l mut Layer {
        if layers.len() <= mp {
            layers.resize_with(mp + 1, Layer::default);
        }
        let l = &mut layers[mp];
        if l.slots.is_empty() {
            l.slots = self.scratch.slots.pop().unwrap_or_default();
            let want = self.span.places() * 6 * self.lasts * 2;
            if l.slots.len() < want {
                l.slots.resize(want, 0);
            }
            if l.nodes.capacity() == 0 {
                l.nodes = self.scratch.nodes.pop().unwrap_or_default();
            }
        }
        l
    }

    /// `node` reached with `mp` MP spent: kept if nothing was there or it is a better way.
    #[inline]
    fn push(&mut self, layers: &mut Vec<Layer>, mp: i64, mut node: Node) {
        node.slot = self.slot(node.place as usize, node.facing as i64, node.last as i64, node.used_back);
        let l = self.layer(layers, mp as usize);
        match l.slots[node.slot as usize] {
            0 => {
                l.nodes.push(node);
                l.slots[node.slot as usize] = l.nodes.len() as u32;
            }
            n => {
                let old = &mut l.nodes[n as usize - 1];
                if better(node.worth(), old.worth()) {
                    *old = node;
                }
            }
        }
    }

    /// The layer's slots go back to the pool, all zeros.
    fn clear(&mut self, l: &mut Layer) {
        let mut slots = std::mem::take(&mut l.slots);
        if !slots.is_empty() {
            for n in &l.nodes {
                slots[n.slot as usize] = 0;
            }
            self.scratch.slots.push(slots);
        }
    }

    /// The table of a move that starts at (x, y) facing `facing`. `backward_mp`: the MP it may use if it backs up (walking only), None = it may not.
    pub fn table(&mut self, start_x: i64, start_y: i64, start_facing: i64, mp_budget: i64, backward_mp: Option<i64>, keep_parents: bool) -> Result<MovementTable, String> {
        use terrain_rules::Mover;
        let (board, blocked, limit, vehicle, jets) = (self.board, self.blocked, self.limit, self.vehicle, self.jets);
        let down = limit.buildings.down; // from an upper floor of a building the way out is by the ground (hybrid_buildings.rs)
        let first = limit.first + down;
        // with no terrain that asks a 'Mech for a PSR the search leaves them out, and never backs up or down a level
        let psrs = keep_parents || limit.mover != Mover::Mech || first > 0 || down > 0 || terrain_rules::has_psr_terrain(board);
        if psrs != self.counted {
            self.forget_steps();
            self.counted = psrs;
        }
        // A UNIT'S OWN HEX IS NEVER CLOSED TO IT: `blocked` is where this move may not GO. A bot asks where a unit could go from a hex it is only weighing
        // (hydra.rs `Ground`), with this move's list still on the unit: a flyer that ends over a minefield (hydra_gear.rs `mined_hexes`) started on that list,
        // and the battle stopped with "not on the loaded board" (CR-MINE-START).
        let start = board.info_xy(start_x, start_y);
        let Some(start_info) = start else {
            let label = start_label(start_x, start_y)?;
            return Err(if psrs { format!("Start hex {} is not on the loaded board.", label) } else { format!("Start hex {} is not on the loaded board \u{2014} can't build a movement table from an off-board start.", label) });
        };
        if !psrs && start_info.impassable {
            return Err(format!("Start hex {} is marked impassable.", start_label(start_x, start_y)?));
        }
        let place = self.span.place(start_x, start_y).expect("a hex of the board");
        let start_node = Node { hazard: 0.0, slip: (0.0, 0.0), x: start_x as i32, y: start_y as i32, slot: 0, place: place as u32, prev: NONE, prev_mp: 0, fc: 0, always: 0, run_only: 0, last: 0, facing: start_facing as u8, used_back: false, step: FORWARD };

        let mut states: Vec<State> = Vec::new();
        // the ends as they are found, and for each state the last of them
        let mut found: Vec<(u32, End, u32)> = Vec::new();
        let mut latest: Vec<u32> = Vec::new();
        let mut layers: Vec<Layer> = Vec::new();
        let mut ways: Vec<Vec<Way>> = Vec::new();
        self.push(&mut layers, self.climb.unwrap_or(first), start_node);
        if self.climb.is_some_and(|c| c > 0) || down > 0 {
            // staying on the ground (or on its floor) is always open to it
            states.push((start_x, start_y, start_facing));
            self.scratch.states[place * 6 + start_facing as usize] = 1;
            latest.push(0);
            found.push((0, End::default(), NONE));
        }
        // (a skimmer's ends are looked through once more after the search)
        let goal = self.goal.filter(|_| !matches!(limit.mover, Mover::Skimmer { .. })).and_then(|g| self.span.place(g.0, g.1)).map(|p| p * 6);
        let mut spent = 0; // the layers the walk below has been through
        while spent <= mp_budget && (spent as usize) < layers.len() && !goal.is_some_and(|g| self.scratch.states[g..g + 6].iter().all(|s| *s != 0)) {
            let mp = spent;
            spent += 1;
            // the layer is taken out while it is walked: every step costs at least 1 MP, so nothing is pushed into it
            let mut layer = std::mem::take(&mut layers[mp as usize]);
            for (i, node) in layer.nodes.iter().enumerate() {
                let (x, y, facing, last) = (node.x as i64, node.y as i64, node.facing as i64, node.last as i64);
                let at = node.place as usize * 6 + facing as usize;
                let end = End { mp: mp as i32, fc: node.fc, always: node.always as i32, run_only: node.run_only as i32, hazard: if node.hazard != 0.0 { -node.hazard } else { 0.0 }, slip: node.slip.0 }; // (a turn made in the hex it ends in risks nothing)
                match self.scratch.states[at] {
                    0 => {
                        states.push((x, y, facing));
                        self.scratch.states[at] = states.len() as u32;
                        latest.push(found.len() as u32);
                        found.push((states.len() as u32 - 1, end, i as u32));
                    }
                    n => {
                        let old = &mut found[latest[n as usize - 1] as usize];
                        if old.1.mp != end.mp {
                            latest[n as usize - 1] = found.len() as u32;
                            found.push((n - 1, end, i as u32));
                        } else if better(end.worth(), old.1.worth()) {
                            (old.1, old.2) = (end, i as u32);
                        }
                    }
                }
                let budget = if node.used_back { backward_mp.unwrap_or(mp_budget) } else { mp_budget };
                if crate::hex_share::stops(blocked, x, y) {
                    continue; // an enemy's hex: the move ends in it (TW p.57)
                }
                // the node one step on: `s` taken as `step`
                let on = |s: &Step, step: u8| Node {
                    hazard: node.hazard - s.hazard,
                    x: s.x,
                    y: s.y,
                    place: s.place,
                    prev: i as u32,
                    prev_mp: mp as i32,
                    always: node.always + s.always as i16,
                    run_only: node.run_only + s.run_only as i16,
                    step,
                    ..*node
                };
                // 0. Infantry walks into any neighbouring hex and has no facing (TW p.214); with 1 MP its whole move may be one step it cannot pay for (p.49)
                if let Mover::Foot(_, fresh) = limit.mover {
                    for dir in 0..6 {
                        let s = self.step(node, dir, false, psrs);
                        if s.cost < 0 {
                            continue;
                        }
                        let cost = if fresh && mp == 0 { (s.cost as i64).min(mp_budget.max(1)) } else { s.cost as i64 };
                        if mp + cost <= mp_budget {
                            self.push(&mut layers, mp + cost, Node { fc: node.fc + 1, last: 1, used_back: false, ..on(&s, FORWARD) });
                        }
                    }
                    continue;
                }
                // 1. Forward move
                let s = self.step(node, facing, false, psrs);
                if s.cost >= 0 {
                    let budget = if s.slow { backward_mp.unwrap_or(-1) } else { budget };
                    let cost = s.cost as i64;
                    if mp + cost <= budget {
                        let mut n = on(&s, FORWARD);
                        n.run_only += i16::from(if jets.is_some() { last % 10 == TURNED_AT_SPEED } else { last == TURNED_AT_SPEED }); // the roll against a skid or a sideslip
                        n.last = jets.map_or(1, |(mode, _)| (last / 10 + 1).min(mode) * 10) as i16;
                        n.fc = if last >= 0 { node.fc + 1 } else { 1 };
                        n.slip = (node.slip.0 + node.slip.1, 0.0);
                        n.used_back |= s.slow;
                        self.push(&mut layers, mp + cost, n);
                    }
                }
                // 2. Backward move (walking only; a level change costs a PSR)
                if let Some(bmp) = backward_mp {
                    let s = self.step(node, (facing + 3) % 6, true, psrs);
                    let cost = s.cost as i64;
                    if cost >= 0 && mp + cost <= bmp {
                        self.push(&mut layers, mp + cost, Node { fc: if last <= 0 { node.fc + 1 } else { 1 }, last: -1, used_back: true, slip: (node.slip.0, 0.0), ..on(&s, BACKWARD) });
                    }
                }
                // 3. / 4. Turning (a tripod turns any number of hexsides for the same 1 MP, Core p.237; mud: a PSR if running, p.124)
                if mp < budget && jets.is_none_or(|(mode, tight)| last / 10 >= mode || (tight && node.fc == 0)) {
                    let here = board.info_xy(x, y).unwrap();
                    // (an AirMech short of its turn mode rolls for the turn itself, TO:AR p.23)
                    let (a, r) = if vehicle || !psrs { (i64::from(jets.is_some_and(|(mode, _)| last / 10 < mode)), 0) } else { terrain_rules::turn_psrs(here) };
                    let before = last;
                    let moved = limit.behind + node.fc as i64;
                    // (a move with a step back in it is no Flank move)
                    let last = if vehicle && !node.used_back && crate::vehicle_move::turn_risks(limit, here, moved) { TURNED_AT_SPEED } else if jets.is_some() { 0 } else { last };
                    let mut slip = node.slip;
                    // (the roll is for the way it was heading before its first turn in this hex)
                    if let Some(risk) = limit.slips.filter(|_| last == TURNED_AT_SPEED && before % 10 != TURNED_AT_SPEED) {
                        slip.1 = crate::slips::price(board, &limit, &risk, (x, y), facing, moved);
                    }
                    let turned = Node {
                        slip, always: node.always + a as i16, run_only: node.run_only + r as i16, last: last as i16, prev: i as u32, prev_mp: mp as i32, step: TURN, ..*node };
                    let ways: &[i64] = if limit.free_facing { &[1, 2, 3, 4, 5] } else { &[5, 1] };
                    for k in ways {
                        self.push(&mut layers, mp + 1, Node { facing: ((facing + k) % 6) as u8, ..turned });
                    }
                }
                // 5. Lateral shifts (tripod, quad: Core pp.236, 238): as a step into that hex, +1 MP, the facing kept; the two rear ones are backward moves
                if limit.lateral {
                    for (k, (off, backward, _)) in LATERAL_OFFSETS.into_iter().enumerate() {
                        let most = if backward { match backward_mp { Some(b) => b, None => continue } } else { budget };
                        let s = self.step(node, (facing + off).rem_euclid(6), backward, psrs);
                        let cost = s.cost as i64 + LATERAL_SHIFT_EXTRA_MP;
                        if s.cost >= 0 && mp + cost <= most {
                            let (dir, same) = if backward { (-1, last <= 0) } else { (1, last >= 0) };
                            self.push(&mut layers, mp + cost, Node { fc: if same { node.fc + 1 } else { 1 }, last: dir, used_back: node.used_back || backward, ..on(&s, LATERAL + k as u8) });
                        }
                    }
                }
            }
            self.clear(&mut layer);
            if keep_parents {
                ways.resize_with(mp as usize + 1, Vec::new); // (a layer with nothing in it has no ways)
                ways[mp as usize] = layer.nodes.iter().map(|n| Way { x: n.x, y: n.y, prev: n.prev, prev_mp: n.prev_mp as u16, facing: n.facing, step: n.step }).collect();
            }
            layer.nodes.clear();
            self.scratch.nodes.push(layer.nodes);
        }
        for l in &mut layers {
            self.clear(l); // (what the budget did not reach)
        }
        for (x, y, facing) in &states {
            self.scratch.states[self.span.place(*x, *y).unwrap() * 6 + *facing as usize] = 0;
        }
        if let Mover::Skimmer { need, legs, .. } = limit.mover {
            only_safe_ends(&mut states, &mut found, board, need, legs.is_some());
        }
        
        Ok(MovementTable::put_together(states, &found, psrs, keep_parents.then_some(ways)))
    }
}

/// A WiGE lands at the end of a move of fewer than five hexes, which is a crash where it cannot land (TW p.55): such ends are not offered. When nothing
/// else is left it may only stay where it is.
fn only_safe_ends(states: &mut Vec<State>, found: &mut Vec<(u32, End, u32)>, board: &Board, need: i64, legs: bool) {
    if need < 1 {
        return;
    }
    let ground: Vec<bool> = states
        .iter()
        .map(|s| {
            let info = board.info_xy(s.0, s.1).unwrap();
            if legs { crate::airmech::may_land_on(info) } else { crate::flight::may_land_on(info, crate::unit_kind::Motive::Wige, Default::default()) }
        })
        .collect();
    let start = states.first().copied();
    found.retain(|(s, e, _)| e.fc as i64 >= need || ground[*s as usize]);
    let mut left = vec![false; states.len()];
    found.iter().for_each(|(s, ..)| left[*s as usize] = true);
    let mut numbers = vec![0u32; states.len()];
    let mut n = 0;
    for (i, l) in left.iter().enumerate() {
        numbers[i] = n;
        n += *l as u32;
    }
    found.iter_mut().for_each(|f| f.0 = numbers[f.0 as usize]);
    let mut keep = left.into_iter();
    states.retain(|_| keep.next().unwrap());
    if let (true, Some(s)) = (states.is_empty(), start) {
        states.push(s);
        found.push((0, End::default(), NONE));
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
    Search::new(board, level_limit, blocked).table(start_x, start_y, start_facing, mp_budget, backward_mp, keep_parents)
}
