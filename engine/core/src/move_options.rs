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
#[derive(Default, Clone)]
pub struct PathNotes {
    pub psrs: HashMap<StateKey, i64>,
    pub hazard: HashMap<StateKey, f64>,
    /// what the sideslips of a Flank move may cost (slips.rs); empty for a unit or a bot that does not count them
    pub slips: HashMap<StateKey, f64>,
}

impl PathNotes {
    /// _note_psrs: the fewest terrain PSRs (run-only ones count for a Run) and the least hazard damage per state.
    pub fn note(&mut self, key: StateKey, psrs: (i64, i64), hazard: f64) {
        let n = psrs.0 + if key.4 == "Run" { psrs.1 } else { 0 };
        match self.psrs.get(&key) {
            Some(old) if *old <= n => {}
            _ => {
                self.psrs.insert(key, n);
            }
        }
        if hazard != 0.0 {
            match self.hazard.get(&key) {
                Some(old) if *old <= hazard => {}
                _ => {
                    self.hazard.insert(key, hazard);
                }
            }
        } else if self.hazard.contains_key(&key) {
            self.hazard.insert(key, 0.0);
        }
    }
}

impl PathNotes {
    /// The least a Flank move's sideslips may cost, over the ways to this state (as `note` keeps the least hazard).
    fn note_slip(&mut self, key: StateKey, table: &crate::pathfinder::MovementTable, mp: i64) {
        if key.4 == "Run" {
            let cost = table.slips.get(&(key.0, key.1, key.2)).and_then(|c| c.get(&mp)).copied().unwrap_or(0.0);
            self.slips.entry(key).and_modify(|old| *old = old.min(cost)).or_insert(cost);
        }
    }
    /// The rolls on the way to this state, for `reduced_options`: none where they are slips and priced, for then their price says it all.
    fn rolls(&self, key: &StateKey) -> i64 {
        if self.slips.is_empty() { self.psrs.get(key).copied().unwrap_or(0) } else { 0 }
    }
    /// The hazard and the slips of the way to this state, as one expected loss.
    fn loss(&self, key: &StateKey) -> f64 {
        self.hazard.get(key).copied().unwrap_or(0.0) + if self.slips.is_empty() { 0.0 } else { self.slips.get(key).copied().unwrap_or(0.0) }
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
    for &(x, y, facing, fc, mode, mp_spent) in options {
        let Ok(label) = hex_geometry::hex_label(x, y) else { continue };
        out.push(Opt {
            x,
            y,
            facing,
            label: label.into(),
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
    let men = crate::hybrid_buildings::own_men_inside(b, u);
    if !men.is_empty() {
        let here = b.units[u].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok());
        states.retain(|st| Some((st.0 .0, st.0 .1)) == here || !men.contains(&(st.0 .0, st.0 .1)));
    }
    if entry_edge.is_none() && standup_mp.is_none() && crate::withdrawal::on(b) {
        let m = &b.units[u];
        states = crate::withdrawal::allowed(b, u, states, compute_walk_mp(m), compute_running_mp(m), crate::water::jump_mp(b, u));
    }
    if crate::fire_modes::walk_only_for_unjam(&b.units[u]) {
        return states.into_iter().filter(|st| st.0 .4 == "Stand Still" || st.0 .4 == "Walk").collect();
    }
    states
}

fn movement_options_all(b: &Battle, u: UnitId, standup_mp: Option<i64>, entry_edge: Option<&[String]>, backward: bool, notes: &mut PathNotes) -> Vec<Yielded> {
    let m = &b.units[u];
    if let Some(edge) = entry_edge {
        return entry_options(b, u, edge, notes);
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
        for ((x, y, facing), col) in &table.entries {
            let psrs = table.psrs.as_ref().and_then(|p| p.get(&(*x, *y, *facing)));
            let hz = table.hazards.get(&(*x, *y, *facing));
            for (mp_spent, fc) in col {
                let key: StateKey = (*x, *y, *facing, *fc, mode_for(*mp_spent, mode_standup_flag), *mp_spent);
                if let Some(p) = psrs {
                    notes.note(key, p[mp_spent], hz.and_then(|h| h.get(mp_spent)).copied().unwrap_or(0.0));
                }
                if level_limit.slips.is_some() {
                    notes.note_slip(key, &table, *mp_spent);
                }
                if seen.insert(state_no_xy(&key)) {
                    out.push((key, notes.rolls(&key), notes.loss(&key)));
                }
            }
        }
    }
    // a vehicle that starts on pavement and keeps to it has 1 MP more (TW p.61)
    if let Some(paved) = crate::vehicle_move::paved_limit(m, b.board.hexes.get(m.hex.as_deref().unwrap())) {
        let table = b.movement_table(sx, sy, start_facing, run_budget + 1, backward_mp.map(|w| w + 1), paved, &blocked);
        for ((x, y, facing), col) in &table.entries {
            let psrs = table.psrs.as_ref().and_then(|p| p.get(&(*x, *y, *facing)));
            let hz = table.hazards.get(&(*x, *y, *facing));
            for (mp_spent, fc) in col {
                let key: StateKey = (*x, *y, *facing, *fc, classify_movement_mode(*mp_spent, walk + 1), *mp_spent);
                if let Some(p) = psrs {
                    notes.note(key, p[mp_spent], hz.and_then(|h| h.get(mp_spent)).copied().unwrap_or(0.0));
                }
                if seen.insert(state_no_xy(&key)) {
                    out.push((key, notes.psrs.get(&key).copied().unwrap_or(0), notes.hazard.get(&key).copied().unwrap_or(0.0)));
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
            out.push((key, notes.psrs.get(&key).copied().unwrap_or(0), notes.hazard.get(&key).copied().unwrap_or(0.0)));
        }
        // CAREFUL ENTRY into the building straight ahead (Core p.133): the whole move, no roll
        if m.jump_only != Some(true) {
            if let Some(key) = crate::buildings::careful_entry(b, u, (sx, sy), start_facing, run_budget) {
                notes.psrs.insert(key, 0);
                notes.hazard.remove(&key);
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
        for ((x, y, facing), fc) in crate::combat::build_jump_states(&b.board, sx, sy, jump_mp).unwrap() {
            if (boosters && facing != start_facing) || (driven && !(crate::vehicle_move::may_land(m, b.board.info_xy(x, y).unwrap()) && crate::buildings::clears(b, u, (sx, sy), (x, y), jump_mp))) {
                continue;
            }
            let k = (x, y, facing, fc, "Jump", jump_mp);
            note_landing(b, &k, &level_limit, notes);
            out.push((k, notes.psrs.get(&k).copied().unwrap_or(0), notes.hazard.get(&k).copied().unwrap_or(0.0)));
        }
        for ((x, y), fc) in crate::hybrid_buildings::jump_ins(b, u, (sx, sy), jump_mp) {
            let k = (x, y, start_facing, fc, "Jump", jump_mp); // (infantry has no facing)
            notes.hazard.insert(k, crate::hybrid_buildings::jump_in_hazard(b, u, (x, y)));
            out.push((k, 0, notes.hazard[&k]));
        }
        for facing in (0..6).filter(|f| !afoot && (!boosters || *f == start_facing)) {
            let k = (sx, sy, facing, 0, "Jump", 1);
            out.push((k, notes.psrs.get(&k).copied().unwrap_or(0), notes.hazard.get(&k).copied().unwrap_or(0.0)));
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
        notes.hazard.insert(*k, h);
    }
}

fn entry_options(b: &Battle, u: UnitId, edge: &[String], notes: &mut PathNotes) -> Vec<Yielded> {
    let m = &b.units[u];
    let (walk, run) = (compute_walk_mp(m), compute_running_mp(m));
    let mut seen: HashSet<StateNo> = HashSet::default();
    let mut out = Vec::new();
    let blocked = blocked_hexes(b, u);
    let level_limit = crate::slips::ground_limit(b, u).on_board();
    let afoot = m.infantry().is_some();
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
            let table = b.movement_table(ex, ey, f0, run - cost, None, level_limit, &blocked);
            for ((x, y, facing), col) in &table.entries {
                let psrs = table.psrs.as_ref().and_then(|p| p.get(&(*x, *y, *facing)));
                let hz = table.hazards.get(&(*x, *y, *facing));
                for (spent, fc) in col {
                    let total = spent + cost;
                    let key: StateKey = (*x, *y, *facing, fc + 1, classify_movement_mode(total, walk), total);
                    if let Some(p) = psrs {
                        let (a, r) = p[spent];
                        notes.note(key, (a + ea, r + er), hz.and_then(|h| h.get(spent)).copied().unwrap_or(0.0) + eh);
                    }
                    if level_limit.slips.is_some() {
                        notes.note_slip(key, &table, *spent);
                    }
                    if seen.insert(state_no_xy(&key)) {
                        out.push((key, notes.rolls(&key), notes.loss(&key)));
                    }
                }
            }
        }
    }
    // ENTERING BY JUMPING (Core p.224, "Moving onto the Battlefield": a 'Mech enters with its desired movement mode, "walking, running,
    // jumping"; Daniel, 2026-12-01: "you can use jumping MP to enter the battlefield on the first turn"). The off-map hex counts as one hex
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
                    out.push((k, notes.psrs.get(&k).copied().unwrap_or(0), notes.hazard.get(&k).copied().unwrap_or(0.0)));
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
                            out.push((k, notes.psrs.get(&k).copied().unwrap_or(0), notes.hazard.get(&k).copied().unwrap_or(0.0)));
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
    boosters: bool,
    walk_only: bool,
    void: bool,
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
            boosters: m.jump_boosters_on,
            walk_only: crate::fire_modes::walk_only_for_unjam(m),
            void: crate::equipment_systems::active_stealth(m).contains(&"void_signature"),
        })
    }
}

/// The most answers `Battle::reach_memo` holds; the oldest goes first.
const REACH_MEMO_MAX: usize = 16;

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
            assert!(f.0 == got.0 && f.1.psrs == got.1.psrs && f.1.hazard == got.1.hazard, "a unit's kept reach went stale (unit {})", u);
        }
        return (*got).clone();
    }
    let got = std::sync::Arc::new(fresh());
    let mut memo = b.reach_memo.borrow_mut();
    if memo.len() >= REACH_MEMO_MAX {
        memo.remove(0);
    }
    memo.push((key, got.clone()));
    (*got).clone()
}

/// reduced_options: the reachable end states after the Section 5c reduction, in a stable order. `exclude`: the hexes
/// occupied by other units (cannot be ended in). Returns the states and the PSR / hazard notes of this search.
pub fn reduced_options(b: &Battle, u: UnitId, exclude: &HashSet<(i64, i64)>, standup_mp: Option<i64>, entry_edge: Option<&[String]>) -> (Vec<StateKey>, PathNotes) {
    let void = crate::equipment_systems::active_stealth(&b.units[u]).contains(&"void_signature");
    let mut notes = PathNotes::default();
    // best: IndexMap keyed (x, y, facing, mode, fc>0 | (fc, mp), hazard, psrs)
    type K = (i64, i64, i64, &'static str, i64, i64, u64, i64);
    let mut best: IndexMap<K, StateKey> = IndexMap::default();
    let all = movement_options_snap(b, u, standup_mp, entry_edge, true, &mut notes);
    // the notes as they stand when each state is read (see Yielded), kept for the dominance step below
    let mut snap: HashMap<StateNo, (i64, f64)> = HashMap::default();
    for (st, n, h) in all {
        snap.insert(state_no_xy(&st), (n, h));
        let (x, y, facing, fc, mode, mp_spent) = st;
        if exclude.contains(&(x, y)) {
            continue;
        }
        let (k4, k5) = if void { (fc, mp_spent) } else { ((fc > 0) as i64, 0) };
        let (n, h) = (n, h);
        let key: K = (x, y, facing, mode, k4, k5, if h == 0.0 { 0 } else { h.to_bits() }, n);
        match best.get(&key) {
            Some(cur) if !(fc > cur.3 || (fc == cur.3 && mp_spent < cur.5)) => {}
            _ => {
                best.insert(key, st);
            }
        }
    }
    if notes.psrs.is_empty() && notes.hazard.is_empty() {
        return (best.into_values().collect(), notes);
    }
    // by base (everything but hazard and PSR count): a path with fewer PSRs and no more hazard is no worse
    let mut by_base: IndexMap<(i64, i64, i64, &'static str, i64, i64), Vec<((f64, i64), StateKey)>> = IndexMap::default();
    for (key, st) in &best {
        let h = snap[&state_no_xy(st)].1;
        by_base.entry((key.0, key.1, key.2, key.3, key.4, key.5)).or_default().push(((h, key.7), *st));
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
    (kept, notes)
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
