// Translated from INTEGRATION__ranged_combat.py (movement_options, _entry_options, prepare_options, turned_option) and
// INTEGRATION__movement_selection.py (reduced_options, occupied_hexes): the end states a mover can reach this turn,
// the Section 5c reduction, and what each state carries that does not depend on where the enemy is.
use crate::state_key::{state_no_xy, StateNo};
use crate::fasthash::{HashMap, HashSet};

use crate::fasthash::IndexMap;

use crate::battle::{Battle, UnitId};
use crate::combat::{classify_movement_mode, fc_to_tmm};
use crate::hex_geometry::{self, State};
use crate::mech_state::*;
use crate::pathfinder::Hex;
use crate::terrain_rules;

/// (x, y, facing, fc, mode, mp_spent)
pub type StateKey = (i64, i64, i64, i64, &'static str, i64);

/// The `mover.path_psrs` / `mover.path_hazard` tables of the Python: what the search noted for each state it yielded.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct PathNotes {
    own: HashMap<StateNo, Note>,
    /// notes shared with an answer that is kept (`settled`): what `own` does not say stands there
    kept: Option<std::sync::Arc<HashMap<StateNo, Note>>>,
    /// do any of them say what the sideslips of a Flank move may cost (slips.rs)? Not for a unit or a bot that does not count them
    pub slips: bool,
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
struct Note {
    psrs: Option<i32>,
    hazard: Option<f64>,
    slip: Option<f64>,
}

impl PathNotes {
    /// _note_psrs: the fewest terrain PSRs (run-only ones count for a Run) and the least hazard damage per state. Returns both as they now stand.
    pub fn note(&mut self, key: StateKey, psrs: (i64, i64), hazard: f64) -> (i64, f64) {
        let n = (psrs.0 + if key.4 == "Run" { psrs.1 } else { 0 }) as i32;
        let e = self.at(&key);
        if e.psrs.is_none_or(|old| n < old) {
            e.psrs = Some(n);
        }
        if hazard != 0.0 {
            if e.hazard.is_none_or(|old| hazard < old) {
                e.hazard = Some(hazard);
            }
        } else if e.hazard.is_some() {
            e.hazard = Some(0.0);
        }
        (e.psrs.unwrap() as i64, e.hazard.unwrap_or(0.0))
    }
    /// The least a Flank move's sideslips may cost, over the ways to this state (as `note` keeps the least hazard).
    fn note_slip(&mut self, key: &StateKey, cost: f64) {
        if key.4 == "Run" {
            self.slips = true;
            let e = self.at(key);
            e.slip = Some(e.slip.map_or(cost, |old| old.min(cost)));
        }
    }
    pub fn slip(&self, key: &StateKey) -> Option<f64> {
        self.get(key)?.slip
    }
    /// The rolls on the way to this state and what it may lose there, hazard and slips as one, for `reduced_options`: no rolls where they are slips and
    /// priced, for then their price says it all.
    fn risks(&self, key: &StateKey) -> (i64, f64) {
        let (n, h) = self.both(key);
        if self.slips { (0, h + self.slip(key).unwrap_or(0.0)) } else { (n, h) }
    }
    fn at(&mut self, key: &StateKey) -> &mut Note {
        let no = state_no_xy(key);
        let kept = &self.kept;
        self.own.entry(no).or_insert_with(|| kept.as_ref().and_then(|k| k.get(&no)).copied().unwrap_or_default())
    }
    #[inline]
    fn get(&self, key: &StateKey) -> Option<Note> {
        let no = state_no_xy(key);
        self.own.get(&no).or_else(|| self.kept.as_ref()?.get(&no)).copied()
    }
    pub fn psrs(&self, key: &StateKey) -> Option<i64> {
        self.get(key)?.psrs.map(|n| n as i64)
    }
    pub fn hazard(&self, key: &StateKey) -> Option<f64> {
        self.get(key)?.hazard
    }
    /// Both, 0 where nothing was noted.
    fn both(&self, key: &StateKey) -> (i64, f64) {
        self.get(key).map_or((0, 0.0), |e| (e.psrs.unwrap_or(0) as i64, e.hazard.unwrap_or(0.0)))
    }
    fn is_empty(&self) -> bool {
        self.own.is_empty() && self.kept.is_none()
    }
    /// The same notes in a form whose copies share them.
    fn settled(self) -> PathNotes {
        if self.kept.is_some() || self.own.is_empty() { self } else { PathNotes { kept: Some(std::sync::Arc::new(self.own)), own: Default::default(), slips: self.slips } }
    }
}

pub fn mode_str(m: &str) -> &'static str {
    match m {
        "Stand Still" => "Stand Still",
        "Walk" => "Walk",
        "Run" => "Run",
        "Jump" => "Jump",
        other => panic!("mode {}", other),
    }
}

/// A hex's name, shared rather than copied: lists of options and candidates, and the keys that look them up, are copied many times a turn, and a String
/// in each made a new piece of memory every time (speed, 2026-12-22). It hashes and compares as the text does, so nothing's order changes.
pub type Label = std::rc::Rc<str>;

/// One mover end state with everything about it that does not depend on where the defender is (`_Option`).
#[derive(Clone, Debug)]
pub struct Opt {
    pub x: i64,
    pub y: i64,
    pub facing: i64,
    pub label: Label,
    pub facing_compass: &'static str,
    pub fc: i64,
    pub mode: &'static str,
    pub mp_spent: i64,
    pub amm: i64,
    pub move_heat: i64,
    pub tmm: i64,
    pub void_mod: i64,
}

impl Opt {
    pub fn hex_xy(&self) -> (i64, i64) {
        (self.x, self.y)
    }
    /// This state's number, whatever the MP spent (`Candidate::key4`).
    pub fn key4(&self) -> crate::state_key::StateNo {
        crate::state_key::state_no(&self.label, self.facing_compass, self.mode, self.fc, 0)
    }
    /// This state's number (`Candidate::key5`).
    pub fn key5(&self) -> crate::state_key::StateNo {
        crate::state_key::state_no(&self.label, self.facing_compass, self.mode, self.fc, self.mp_spent)
    }
    pub fn key(&self) -> StateKey {
        (self.x, self.y, self.facing, self.fc, self.mode, self.mp_spent)
    }
    /// The pick dict {hex, facing, mode, fc, mp_spent}.
    pub fn pick(&self) -> crate::ranged_combat::Pick {
        crate::ranged_combat::Pick { hex: self.label.to_string(), facing: self.facing_compass.to_string(), mode: self.mode.to_string(), fc: self.fc, mp_spent: self.mp_spent, charge: false, dfa: false, route: None, entry: None, stand: None, on: None }
    }
}

/// prepare_options: _Option objects for (x, y, facing, fc, mode, mp_spent) tuples; states with no labeled hex are dropped.
pub fn prepare_options(b: &Battle, u: UnitId, options: &[StateKey]) -> Vec<Opt> {
    let m = &b.units[u];
    let behind = crate::slips::behind(b, u);
    let mut out = Vec::with_capacity(options.len());
    // each hex's name is made once and shared by all its states
    let mut names: HashMap<Hex, Option<Label>> = HashMap::default();
    for &(x, y, facing, fc, mode, mp_spent) in options {
        let Some(label) = names.entry((x, y)).or_insert_with(|| hex_geometry::hex_label(x, y).ok().map(Label::from)).clone() else { continue };
        out.push(Opt {
            x,
            y,
            facing,
            label,
            facing_compass: hex_geometry::facing_to_compass(facing).unwrap(),
            fc,
            mode,
            mp_spent,
            amm: crate::combat::amm_of(m, mode),
            move_heat: crate::heat::movement_heat(m, mode, fc),
            tmm: fc_to_tmm(fc + behind, mode == "Jump").unwrap() + target_size_modifier(m),
            void_mod: crate::equipment_systems::void_signature_modifier(m, Some(fc), Some(mp_spent)),
        });
    }
    out
}

/// turned_option: a copy of state `o` facing `facing` instead.
pub fn turned_option(o: &Opt, facing: i64) -> Opt {
    let mut t = o.clone();
    t.facing = facing;
    t.facing_compass = hex_geometry::facing_to_compass(facing).unwrap();
    t
}

/// The mode of `spent` MP in a move that goes on after a stand (`Battle::stand_walk`): a Walk up to the walking points left, else a Run.
pub fn stand_mode(spent: i64, stand_walk: i64) -> &'static str {
    if spent <= stand_walk { "Walk" } else { "Run" }
}

/// A state with what stands noted for it now.
fn yielded(key: StateKey, notes: &PathNotes) -> Yielded {
    let (n, h) = notes.both(&key);
    (key, n, h)
}

fn blocked_hexes(b: &Battle, u: UnitId) -> HashSet<Hex> {
    crate::ranged_combat::blocked_set(&b.units[u].blocked_hex)
}

/// movement_options: every end state the mover can reach this turn, in the Python's order, noting each state's terrain
/// PSRs and hazard damage in `notes` (not cleared here, like the Python's mover.path_psrs).
pub fn movement_options(b: &Battle, u: UnitId, standup_mp: Option<i64>, entry_edge: Option<&[String]>, backward: bool, notes: &mut PathNotes) -> Vec<StateKey> {
    movement_options_snap(b, u, standup_mp, entry_edge, backward, notes).into_iter().map(|y| y.0).collect()
}

/// A yielded state with the PSR count and hazard the notes held at the moment it was yielded (reduced_options reads them
/// then: a state reached again later by a way with fewer PSRs holds the fewest only afterwards).
pub type Yielded = (StateKey, i64, f64);

pub fn movement_options_snap(b: &Battle, u: UnitId, standup_mp: Option<i64>, entry_edge: Option<&[String]>, backward: bool, notes: &mut PathNotes) -> Vec<Yielded> {
    let mut states = movement_options_all(b, u, standup_mp, entry_edge, backward, notes);
    if entry_edge.is_none() && standup_mp.is_none() && crate::withdrawal::on(b) && b.units[u].withdrawing {
        keep_out_of_own_men(b, u, &mut states);
        let m = &b.units[u];
        states = crate::withdrawal::allowed(b, u, states, compute_walk_mp(m), compute_running_mp(m), crate::water::jump_mp(b, u));
    }
    only_open(b, u, &mut states);
    states
}

/// No move ends in a civilian building the unit's own men are in.
fn keep_out_of_own_men(b: &Battle, u: UnitId, states: &mut Vec<Yielded>) {
    let men = crate::hybrid_buildings::own_men_inside(b, u);
    if !men.is_empty() {
        let here = b.units[u].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok());
        states.retain(|st| Some((st.0 .0, st.0 .1)) == here || !men.contains(&(st.0 .0, st.0 .1)));
    }
}

/// Takes out the ends that are closed to `u` whatever its MP: a building with its own men in it, and all but a walk while it clears a jam.
fn only_open(b: &Battle, u: UnitId, states: &mut Vec<Yielded>) {
    keep_out_of_own_men(b, u, states);
    if crate::fire_modes::walk_only_for_unjam(&b.units[u]) {
        states.retain(|st| st.0 .4 == "Stand Still" || st.0 .4 == "Walk");
    }
}

fn movement_options_all(b: &Battle, u: UnitId, standup_mp: Option<i64>, entry_edge: Option<&[String]>, backward: bool, notes: &mut PathNotes) -> Vec<Yielded> {
    let m = &b.units[u];
    if let Some(edge) = entry_edge {
        return entry_options(b, u, edge, notes, &mut Ways::default());
    }
    let mut out: Vec<Yielded> = Vec::new();
    let (sx, sy, start_facing) = hex_geometry::state_from_label(m.hex.as_deref().unwrap(), &m.facing).unwrap();
    let mut standup = standup_mp;
    let (mut starts, run_budget, jump_mp, walk, backward_mp): (Vec<i64>, i64, i64, i64, Option<i64>);
    if standup_mp.is_none() {
        let w = compute_walk_mp(m);
        walk = w;
        starts = vec![start_facing];
        run_budget = compute_running_mp(m);
        jump_mp = crate::water::jump_mp(b, u);
        // (a vehicle driving erratically counts as at flank speed: no backing up, TW pp.50, 222)
        backward_mp = if backward && w > 0 && !m.vehicle().is_some_and(|v| v.erratic) { Some(w) } else { None };
    } else {
        walk = 0;
        starts = restart_facings(m, start_facing);
        run_budget = standup_mp.unwrap();
        jump_mp = 0;
        // walking points may go backward (p.46), after a stand as before it
        backward_mp = if backward && b.stand_walk_of(u) > 0 { Some(b.stand_walk_of(u)) } else { None };
    }
    let stand_walk = b.stand_walk_of(u);
    let mode_for = |spent: i64, standup: bool| -> &'static str {
        if standup { stand_mode(spent, stand_walk) } else { classify_movement_mode(spent, walk) }
    };
    let standup_flag = standup_mp.is_some();
    let level_limit = crate::slips::ground_limit(b, u);
    let mut seen: HashSet<StateNo> = HashSet::default();
    let blocked = blocked_hexes(b, u);
    let mut mode_standup_flag = standup_flag;
    if m.jump_only == Some(true) {
        // Bogged down after ground movement (TO:AR p.60): stay, or jump out.
        starts = vec![];
        standup = Some(0);
        // mode_for was bound with standup_mp None: classify as for a ground move
        mode_standup_flag = false;
        out.push(((sx, sy, start_facing, 0, mode_for(0, false), 0), 0, 0.0));
    }
    for f0 in &starts {
        let table = b.movement_table(sx, sy, *f0, run_budget, backward_mp, level_limit, &blocked);
        for ((x, y, facing), col) in table.iter() {
            for e in col {
                let (mp_spent, fc) = (e.mp as i64, e.fc as i64);
                let key: StateKey = (x, y, facing, fc, mode_for(mp_spent, mode_standup_flag), mp_spent);
                let mut noted = if table.psrs { notes.note(key, (e.always as i64, e.run_only as i64), e.hazard) } else { notes.both(&key) };
                if level_limit.slips.is_some() {
                    notes.note_slip(&key, e.slip);
                    noted = notes.risks(&key);
                }
                if seen.insert(state_no_xy(&key)) {
                    out.push((key, noted.0, noted.1));
                }
            }
        }
    }
    // a vehicle that starts on pavement and keeps to it has 1 MP more (TW p.61)
    if let Some(paved) = crate::vehicle_move::paved_limit(m, b.board.hexes.get(m.hex.as_deref().unwrap()), level_limit) {
        let table = b.movement_table(sx, sy, start_facing, run_budget + 1, backward_mp.map(|w| w + 1), paved, &blocked);
        for ((x, y, facing), col) in table.iter() {
            for e in col {
                let (mp_spent, fc) = (e.mp as i64, e.fc as i64);
                let key: StateKey = (x, y, facing, fc, classify_movement_mode(mp_spent, walk + 1), mp_spent);
                let mut noted = if table.psrs { notes.note(key, (e.always as i64, e.run_only as i64), e.hazard) } else { notes.both(&key) };
                if level_limit.slips.is_some() {
                    notes.note_slip(&key, e.slip);
                    noted = notes.risks(&key);
                }
                if seen.insert(state_no_xy(&key)) {
                    out.push((key, noted.0, noted.1));
                }
            }
        }
    }
    if standup.is_none() {
        if let Some(got) = crate::ranged_combat::minimum_move(b, u, sx, sy, start_facing, run_budget, &|k| seen.contains(&state_no_xy(k)), level_limit) {
            let key: StateKey = got;
            // _minimum_move notes its PSRs itself (only on a board that has PSR terrain)
            if !crate::convert::driven(m) && terrain_rules::has_psr_terrain(&b.board) {
                let here = &b.board.hexes[m.hex.as_deref().unwrap()];
                let label = hex_geometry::hex_label(key.0, key.1).unwrap();
                let info = &b.board.hexes[&label];
                notes.note(key, terrain_rules::step_psrs(Some(here), info, false), terrain_rules::step_hazard(info, 2));
            }
            out.push(yielded(key, notes));
        }
        // CAREFUL ENTRY into the building straight ahead (Core p.133): the whole move, no roll
        if m.jump_only != Some(true) {
            if let Some(key) = crate::buildings::careful_entry(b, u, (sx, sy), start_facing, run_budget) {
                *notes.at(&key) = Note { psrs: Some(0), hazard: None, slip: None };
                if seen.insert(state_no_xy(&key)) {
                    out.push((key, 0, 0.0));
                } else if let Some(o) = out.iter_mut().find(|o| o.0 == key) {
                    (o.1, o.2) = (0, 0.0);
                }
            }
        }
    }
    // on mechanical jump boosters the unit cannot steer in flight: it lands facing the way it took off (TO:AUE p.105)
    // (infantry has no facing to choose, TW p.214, and its jump must take it out of the hex)
    let afoot = m.infantry().is_some();
    let boosters = m.jump_boosters_on || afoot;
    let driven = crate::convert::driven(m);
    if jump_mp > 0 {
        for (&(x, y, facing), &fc) in b.jump_states(sx, sy, jump_mp).iter() {
            if (boosters && facing != start_facing) || (driven && !(crate::vehicle_move::may_land(m, b.board.info_xy(x, y).unwrap()) && crate::buildings::clears(b, u, (sx, sy), (x, y), jump_mp))) {
                continue;
            }
            let k = (x, y, facing, fc, "Jump", jump_mp);
            note_landing(b, &k, &level_limit, notes);
            out.push(yielded(k, notes));
        }
        for ((x, y), fc) in crate::hybrid_buildings::jump_ins(b, u, (sx, sy), jump_mp) {
            let k = (x, y, start_facing, fc, "Jump", jump_mp); // (infantry has no facing)
            let hazard = crate::hybrid_buildings::jump_in_hazard(b, u, (x, y));
            notes.at(&k).hazard = Some(hazard);
            out.push((k, 0, hazard));
        }
        for facing in (0..6).filter(|f| !afoot && (!boosters || *f == start_facing)) {
            let k = (sx, sy, facing, 0, "Jump", 1);
            out.push(yielded(k, notes));
        }
    }
    out
}

/// CORE_BUILDINGS: what landing a jump on a roof too weak for the unit risks (Core p.134), noted like a hazard of the way.
fn note_landing(b: &Battle, k: &StateKey, limit: &terrain_rules::GroundLimit, notes: &mut PathNotes) {
    if !b.board.interiors {
        return;
    }
    if let Some(h) = b.board.info_xy(k.0, k.1).map(|i| crate::buildings::roof_hazard(None, i, &limit.buildings)).filter(|h| *h > 0.0) {
        notes.at(k).hazard = Some(h);
    }
}

/// A way onto the board: the edge hex, the facing it is entered with, and the MP entering takes.
pub type WayOn = (i64, i64, i64, i64);

/// What `entry_options` notes of the ways on it tries.
#[derive(Default)]
struct Ways {
    /// each way on, with how many ends had been found before it was tried
    tried: Vec<(usize, WayOn)>,
    /// for a unit that sideslips: the way on that leads to an end of a Flank move at the least price of its slips (slips.rs) and then with the fewest rolls
    /// for them, the first of those that do; with that price and number
    safest: HashMap<StateNo, (f64, i32, WayOn)>,
}

/// The ends of a move onto the board from any hex of `edge`.
fn entry_options(b: &Battle, u: UnitId, edge: &[String], notes: &mut PathNotes, ways: &mut Ways) -> Vec<Yielded> {
    let m = &b.units[u];
    let (walk, run) = (compute_walk_mp(m), compute_running_mp(m));
    let mut seen: HashSet<StateNo> = HashSet::default();
    let mut out = Vec::new();
    let blocked = blocked_hexes(b, u);
    let level_limit = crate::slips::ground_limit(b, u).on_board();
    let afoot = m.infantry().is_some();
    // one search object for every way on: what a step costs is worked out once, not once for each edge hex and facing
    let mut search = b.search(level_limit, &blocked);
    for label in edge {
        let Some((label, cost)) = crate::buildings::way_on(b, u, label, run) else { continue };
        let info = &b.board.hexes[&label];
        let (ex, ey) = hex_geometry::parse_hex_label(&label).unwrap();
        if blocked.contains(&(ex, ey)) {
            continue;
        }
        let (ea, er) = if crate::convert::driven(m) { (0, 0) } else { terrain_rules::step_psrs(None, info, false) };
        let eh = terrain_rules::step_hazard(info, 2);
        for f0 in entry_facings(m) {
            let table = search.table(ex, ey, f0, run - cost, None, false).unwrap();
            let way = (ex, ey, f0, cost);
            ways.tried.push((out.len(), way));
            for ((x, y, facing), col) in table.iter() {
                for e in col {
                    let total = e.mp as i64 + cost;
                    let key: StateKey = (x, y, facing, e.fc as i64 + 1, classify_movement_mode(total, walk), total);
                    let mut noted = if table.psrs { notes.note(key, (e.always as i64 + ea, e.run_only as i64 + er), e.hazard + eh) } else { notes.both(&key) };
                    if level_limit.sideslips() && key.4 == "Run" {
                        let risk = (e.slip, e.always + e.run_only, way);
                        let least = ways.safest.entry(state_no_xy(&key)).or_insert(risk);
                        if (risk.0, risk.1) < (least.0, least.1) {
                            *least = risk;
                        }
                    }
                    if level_limit.slips.is_some() {
                        notes.note_slip(&key, e.slip);
                        noted = notes.risks(&key);
                    }
                    if seen.insert(state_no_xy(&key)) {
                        out.push((key, noted.0, noted.1));
                    }
                }
            }
        }
    }
    // ENTERING BY JUMPING (Core p.224, "Moving onto the Battlefield": a 'Mech enters with its desired movement mode, "walking, running,
    // jumping"; the owner, 2026-12-01: "you can use jumping MP to enter the battlefield on the first turn"). The off-map hex counts as one hex
    // of the jump (MP are counted from the first full hex), so the 'Mech can land on the edge hex itself or on any hex the rest of its jump
    // reaches from it, facing any way (it chooses its facing as it enters).
    let jump_mp = crate::water::jump_mp(b, u);
    if jump_mp > 0 {
        for label in edge {
            let Some(info) = b.board.hexes.get(label) else { continue };
            let (ex, ey) = hex_geometry::parse_hex_label(label).unwrap();
            if blocked.contains(&(ex, ey)) || info.impassable || !crate::vehicle_move::may_land(m, info) {
                continue;
            }
            for facing in entry_facings(m) {
                let k = (ex, ey, facing, 1, "Jump", 1);
                note_landing(b, &k, &level_limit, notes);
                if seen.insert(state_no_xy(&k)) {
                    out.push(yielded(k, notes));
                }
            }
            if jump_mp > 1 {
                if let Ok(states) = crate::combat::build_jump_states(&b.board, ex, ey, jump_mp - 1) {
                    for ((x, y, facing), fc) in states {
                        if (afoot && facing != 0) || blocked.contains(&(x, y)) || !crate::vehicle_move::may_land(m, b.board.info_xy(x, y).unwrap()) || !crate::buildings::clears(b, u, (ex, ey), (x, y), jump_mp - 1) {
                            continue;
                        }
                        let k = (x, y, facing, fc + 1, "Jump", jump_mp);
                        note_landing(b, &k, &level_limit, notes);
                        if seen.insert(state_no_xy(&k)) {
                            out.push(yielded(k, notes));
                        }
                    }
                }
            }
        }
    }
    out
}

/// The facings a move that starts over in the middle of the turn may begin with: any for a 'Mech that has just stood up, its own for a vehicle (one that
/// met a mine or slipped).
pub fn restart_facings(m: &crate::mech_state::Mech, facing: i64) -> Vec<i64> {
    if crate::convert::driven(m) { vec![facing] } else { (0..6).collect() }
}

/// The facings a unit may enter the board with: infantry has none to choose.
pub fn entry_facings(m: &crate::mech_state::Mech) -> std::ops::Range<i64> {
    if m.infantry().is_some() { 0..1 } else { 0..6 }
}

/// MP the hex a unit walks onto the board into takes, or None: with 1 MP infantry may always enter one it is allowed in (Minimum Movement, TW p.49).
pub fn way_on(m: &crate::mech_state::Mech, info: &crate::board_parser::Hex, run: i64) -> Option<i64> {
    let cost = terrain_rules::walk_on_cost(info, crate::mech_state::entry_limit(m), false)?;
    if m.infantry().is_some() && run > 0 { Some(cost.min(run)) } else { Some(cost).filter(|c| *c <= run) }
}

/// Everything besides the board that `reduced_options` reads for a unit already on the board and not standing up, with no hexes left out.
#[derive(Clone, Debug, PartialEq)]
pub struct ReachKey {
    hex: String,
    facing: String,
    mp: [i64; 3],
    level_limit: terrain_rules::GroundLimit,
    blocked: Vec<Hex>,
    jump_only: Option<bool>,
    /// on jump boosters, may only walk, void-signature, erratic, stunned
    is: [bool; 5],
    /// buildings its own men are in
    closed: Vec<Hex>,
    /// a unit that is no 'Mech: where such a one may come down asks more about it than stands here
    who: Option<UnitId>,
}
pub type Reached = (Vec<StateKey>, PathNotes);

impl ReachKey {
    fn of(b: &Battle, u: UnitId) -> Option<ReachKey> {
        let m = &b.units[u];
        let mut blocked: Vec<Hex> = blocked_hexes(b, u).into_iter().collect();
        blocked.sort();
        Some(ReachKey {
            hex: m.hex.clone()?,
            facing: m.facing.clone(),
            mp: [compute_walk_mp(m), compute_running_mp(m), crate::water::jump_mp(b, u)],
            level_limit: crate::slips::ground_limit(b, u),
            blocked,
            jump_only: m.jump_only,
            is: [
                m.jump_boosters_on,
                crate::fire_modes::walk_only_for_unjam(m),
                crate::equipment_systems::active_stealth(m).contains(&"void_signature"),
                m.vehicle().is_some_and(|v| v.erratic),
                m.vehicle().is_some_and(|v| v.stunned(m.turn_number)),
            ],
            closed: crate::hybrid_buildings::own_men_inside(b, u),
            who: Some(u).filter(|_| m.kind_data.is_some()),
        })
    }
}

/// The most answers `Battle::reach_memo` holds; the oldest goes first. One for every unit: with fewer than the units that wait
/// for their move, each answer was dropped just before it was asked for again (16 until 2026-12-23: 24 a side worked them all out for every mover).
fn reach_memo_max(b: &Battle) -> usize {
    b.units.len().max(16)
}

/// `reduced_options` for an enemy (or a friend) whose move is being guessed at: where it could end, no hex left out. Kept until the board or
/// anything in `ReachKey` changes (speed, 2026-12-22: every unit that moved first worked out every waiting enemy's reach again). With
/// BTSIM_CHECK_CACHES set, every kept answer is checked against a fresh one.
pub fn possible_ends(b: &Battle, u: UnitId) -> Reached {
    let fresh = || reduced_options(b, u, &HashSet::default(), None, None);
    // a withdrawing unit's moves also depend on the way home
    let key = if crate::withdrawal::on(b) { None } else { ReachKey::of(b, u) };
    let Some(key) = key else { return fresh() };
    let kept = b.reach_memo.borrow().iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone());
    if let Some(got) = kept {
        if crate::fasthash::check_caches() {
            let f = fresh();
            assert!(f.0 == got.0 && f.1.settled() == got.1, "a unit's kept reach went stale (unit {})", u);
        }
        return (*got).clone();
    }
    let (states, notes) = fresh();
    let got = std::sync::Arc::new((states, notes.settled()));
    let mut memo = b.reach_memo.borrow_mut();
    if memo.len() >= reach_memo_max(b) {
        memo.remove(0);
    }
    memo.push((key, got.clone()));
    (*got).clone()
}

/// WALKING ONTO THE BOARD, KEPT. A unit that comes on in its first turn may do it by every hex of its edge and every facing: on a big map a search for each
/// of some two hundred ways on, and for a fast flyer each of them covers the whole map. The same question used to be asked again for what the chosen
/// move asks for, and by every unit of the same kind in turn (the owner's report of 2026-12-23: 19 of a battle's 28 seconds). So the answer is kept while
/// units walk on: `Battle::walk_on_memo`.
pub struct WalkOn {
    /// the ends after the reduction, none left out for another unit
    states: Vec<StateKey>,
    notes: PathNotes,
    /// the way on a unit takes to each of `states`: the first that leads there, or the one with the least to lose in a sideslip (`Ways::safest`)
    ways: HashMap<StateNo, WayOn>,
}

/// Everything besides the board that `walk_on` reads.
#[derive(Clone, Debug, PartialEq)]
pub struct WalkOnKey {
    edge: Vec<String>,
    mp: [i64; 3],
    limit: terrain_rules::GroundLimit,
    entry_limit: terrain_rules::GroundLimit,
    blocked: Vec<Hex>,
    closed: Vec<Hex>,
    /// driven, on foot, in the air, goes into buildings, may only walk, void-signature
    is: [bool; 6],
}

/// The most answers `Battle::walk_on_memo` holds (two teams of two kinds of unit); the oldest goes first.
const WALK_ON_MEMO_MAX: usize = 4;

impl WalkOnKey {
    fn of(b: &Battle, u: UnitId, edge: &[String]) -> Option<WalkOnKey> {
        let m = &b.units[u];
        let jump = crate::water::jump_mp(b, u);
        if jump > 0 && m.kind_data.is_some() {
            return None; // (where such a unit may come down asks more about it than stands here)
        }
        let mut blocked: Vec<Hex> = blocked_hexes(b, u).into_iter().collect();
        blocked.sort();
        Some(WalkOnKey {
            edge: edge.to_vec(),
            mp: [compute_walk_mp(m), compute_running_mp(m), jump],
            limit: crate::slips::ground_limit(b, u),
            entry_limit: crate::mech_state::entry_limit(m),
            blocked,
            closed: crate::hybrid_buildings::own_men_inside(b, u),
            is: [
                crate::convert::driven(m),
                m.infantry().is_some(),
                m.airborne().is_some(),
                crate::buildings::goes_in(m),
                crate::fire_modes::walk_only_for_unjam(m),
                crate::equipment_systems::active_stealth(m).contains(&"void_signature"),
            ],
        })
    }
}

/// `u`'s answer if it is kept: for a caller that needs one state of it and has a shorter way to that.
fn walk_on_kept(b: &Battle, key: &WalkOnKey) -> Option<std::sync::Arc<WalkOn>> {
    b.walk_on_memo.borrow().iter().find(|(k, _)| k == key).map(|(_, w)| w.clone())
}

fn walk_on(b: &Battle, u: UnitId, edge: &[String]) -> std::sync::Arc<WalkOn> {
    let fresh = || {
        let (mut notes, mut ways) = (PathNotes::default(), Ways::default());
        let mut all = entry_options(b, u, edge, &mut notes, &mut ways);
        // a state found while one way on was tried belongs to it: `path_to` takes the first that leads there, or the safest for a unit that sideslips
        let mut starts = ways.tried.iter().peekable();
        let mut now = None;
        let mut first: HashMap<StateNo, Option<WayOn>> = HashMap::default();
        first.reserve(all.len());
        for (i, st) in all.iter().enumerate() {
            while starts.peek().is_some_and(|(n, _)| *n <= i) {
                now = starts.next().map(|(_, w)| *w);
            }
            first.insert(state_no_xy(&st.0), now.filter(|_| st.0 .4 != "Jump"));
        }
        only_open(b, u, &mut all);
        let states = reduce(b, u, all, &notes, &HashSet::default());
        let safest = ways.safest;
        let ways = states.iter().filter_map(|st| Some((state_no_xy(st), safest.get(&state_no_xy(st)).map(|x| x.2).or(first[&state_no_xy(st)])?))).collect();
        std::sync::Arc::new(WalkOn { states, notes: notes.settled(), ways })
    };
    let Some(key) = WalkOnKey::of(b, u, edge) else { return fresh() };
    if let Some(got) = walk_on_kept(b, &key) {
        if crate::fasthash::check_caches() {
            let f = fresh();
            assert!(f.states == got.states && f.notes == got.notes && f.ways == got.ways, "a kept walk onto the board went stale (unit {})", u);
        }
        return got;
    }
    let got = fresh();
    let mut memo = b.walk_on_memo.borrow_mut();
    if memo.len() >= WALK_ON_MEMO_MAX {
        memo.remove(0);
    }
    memo.push((key, got.clone()));
    got
}

/// What `walk_on` noted for `state` (see `ranged_combat::path_notes`); None when no answer is kept for the unit as it is.
pub fn walk_on_notes(b: &Battle, u: UnitId, edge: &[String], state: &StateKey) -> Option<(Option<i64>, Option<f64>)> {
    let w = walk_on_kept(b, &WalkOnKey::of(b, u, edge)?)?;
    Some((w.notes.psrs(state), w.notes.hazard(state)))
}

/// The way on a unit takes to `state`, if that is known.
pub fn way_on_to(b: &Battle, u: UnitId, edge: &[String], state: &StateKey) -> Option<WayOn> {
    walk_on_kept(b, &WalkOnKey::of(b, u, edge)?)?.ways.get(&state_no_xy(state)).copied()
}

/// The hexes a unit coming onto the board may end its move in, in the order the search finds them.
pub fn walk_on_hexes(b: &Battle, u: UnitId, edge: &[String]) -> Vec<Hex> {
    let mut seen = HashSet::default();
    walk_on(b, u, edge).states.iter().map(|s| (s.0, s.1)).filter(|h| seen.insert(*h)).collect()
}

/// reduced_options: the reachable end states after the Section 5c reduction, in a stable order. `exclude`: the hexes
/// occupied by other units (cannot be ended in). Returns the states and the PSR / hazard notes of this search.
pub fn reduced_options(b: &Battle, u: UnitId, exclude: &HashSet<(i64, i64)>, standup_mp: Option<i64>, entry_edge: Option<&[String]>) -> (Vec<StateKey>, PathNotes) {
    if let Some(edge) = entry_edge {
        // (each hex is reduced by itself, so leaving hexes out afterwards leaves the rest as it was)
        let w = walk_on(b, u, edge);
        return (w.states.iter().filter(|s| !exclude.contains(&(s.0, s.1))).copied().collect(), w.notes.clone());
    }
    let mut notes = PathNotes::default();
    let all = movement_options_snap(b, u, standup_mp, None, true, &mut notes);
    (reduce(b, u, all, &notes, exclude), notes)
}

/// The Section 5c reduction of the states a search yielded, with its notes.
fn reduce(b: &Battle, u: UnitId, all: Vec<Yielded>, notes: &PathNotes, exclude: &HashSet<(i64, i64)>) -> Vec<StateKey> {
    let void = crate::equipment_systems::active_stealth(&b.units[u]).contains(&"void_signature");
    // the states that end alike (same hex, facing and mode; with a void signature the same hexes moved and MP too), as numbers
    let base = |st: &StateKey| if void { state_no_xy(st) } else { state_no_xy(&(st.0, st.1, st.2, (st.3 > 0) as i64, st.4, 0)) };
    // best: of those with the same hazard and PSR count, the one with the most hexes moved forward for the fewest MP
    let mut best: IndexMap<(StateNo, u64, i64), (StateKey, f64)> = IndexMap::default();
    for (st, n, h) in all {
        // (the notes as they stood when the state was read: see Yielded)
        if exclude.contains(&(st.0, st.1)) {
            continue;
        }
        let key = (base(&st), if h == 0.0 { 0 } else { h.to_bits() }, n);
        match best.entry(key) {
            indexmap::map::Entry::Occupied(mut e) => {
                let cur = &e.get().0;
                if st.3 > cur.3 || (st.3 == cur.3 && st.5 < cur.5) {
                    e.insert((st, h));
                }
            }
            indexmap::map::Entry::Vacant(e) => {
                e.insert((st, h));
            }
        }
    }
    if notes.is_empty() {
        return best.into_values().map(|v| v.0).collect();
    }
    // by base: a path with fewer PSRs and no more hazard is no worse
    let mut by_base: IndexMap<StateNo, Vec<((f64, i64), StateKey)>> = IndexMap::default();
    for ((base, _, n), (st, h)) in &best {
        by_base.entry(*base).or_default().push(((*h, *n), *st));
    }
    let mut kept = Vec::new();
    for variants in by_base.values() {
        for ((h, n), st) in variants {
            let dominated = variants.iter().any(|((g, m), o)| (*m, *g) != (*n, *h) && *m <= *n && *g <= *h && o.3 >= st.3 && o.5 <= st.5);
            if dominated {
                continue;
            }
            kept.push(*st);
        }
    }
    kept
}

/// The hexes a mover may not end in (occupied_hexes): other_unit_hexes when set, else just the other unit's hex.
pub fn occupied_hexes(b: &Battle, mover: UnitId, other: UnitId) -> HashSet<(i64, i64)> {
    let labels: Vec<String> = match &b.units[mover].other_unit_hexes {
        Some(serde_json::Value::Array(a)) => a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect(),
        Some(serde_json::Value::String(s)) => vec![s.clone()],
        _ => b.units[other].hex.iter().cloned().collect(),
    };
    let mut full: HashSet<(i64, i64)> = labels.iter().filter(|l| !l.is_empty()).map(|l| hex_geometry::parse_hex_label(l).unwrap()).collect();
    if mover != other && !(b.cfg.has("BOTS_ENTER_ENEMY_HEXES") && b.cfg.b("BOTS_ENTER_ENEMY_HEXES")) && b.units.iter().any(|m| m.kind_data.is_some()) {
        // a bot does not choose to end beside an enemy, where neither can shoot the other (a person may: `play_session` asks with `other` = `mover`);
        // staying where it is remains open to it when an enemy has come into its own hex or clings to it
        let team = &b.units[mover].team;
        full.extend(b.units.iter().filter(|m| m.team != *team && !m.destroyed && !m.aloft() && m.hex != b.units[mover].hex).filter_map(|m| m.hex.as_deref()).filter_map(|h| hex_geometry::parse_hex_label(h).ok()));
    }
    full
}

pub type StateXY = State;
