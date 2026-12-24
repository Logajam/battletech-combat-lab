//! 'Mechs that change shape: QuadVees (IO pp.133-134), and what they share with Land-Air 'Mechs (airmech.rs). Such a unit stays a 'Mech for hits, criticals, heat and Battle Value; `Mech::shift` holds what is
//! different: the form it is in, the change it is paying for, and its second crew member. No other 'Mech has one, so its battles are as they were.
//!
//! The change is announced and made before the first step (IO p.133: "at the start of the unit's movement"), which is legal every time; the MP it does not
//! use take the unit on in its new form. How much it may spend in all is what the form it began the turn in had.

use serde_json::{json, Value};

use crate::battle::{Battle, UnitId};
use crate::board_parser::Hex;
use crate::mech_state::{self as ms, Mech};
use crate::terrain_rules::{GroundLimit, Mover};
use crate::tn_parts::{put, Parts};
use crate::unit_kind::{Chassis, Motive};

/// What the unit is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// a four-legged 'Mech
    Mech,
    /// a QuadVee on its tracks or wheels
    Vehicle,
    /// a LAM in AirMech mode
    Air,
}

/// The form it is in, and what changing costs it this turn.
#[derive(Clone, Debug, PartialEq)]
pub struct Shift {
    pub form: Form,
    /// wheels instead of tracks
    pub wheels: bool,
    /// the turn of its last change
    pub changed: Option<i64>,
    /// while it moves in the turn of a change: the MP of the change, and the Walking and Running MP it began the turn with
    pub paying: Option<(i64, i64, i64)>,
    /// it stands where its form cannot drive: 0 MP, though it is no immobile target (IO p.133)
    pub grounded: bool,
    /// the gunner's own hits (the pilot's are `Mech::pilot_hits`)
    pub gunner_hits: i64,
    /// a LAM's own part; None: a QuadVee
    pub wing: Option<crate::airmech::Wing>,
}

/// MP to change form (IO p.133), and the least it takes to kill a warrior.
const CONVERSION_MP: i64 = 2;
const DEAD: i64 = 6;
/// Added to its own attacks in the turn of a change (IO p.133).
pub const CONVERTING_MODIFIER: i64 = 3;
/// For the one of the two who does the other's work (IO p.133).
pub const ALONE_MODIFIER: i64 = 2;
/// A track or wheel gone, on every Driving Skill Roll. The book gives none for a QuadVee; MegaMek uses the vehicles' heavy motive damage.
const TRACK_LOST_MODIFIER: i64 = 3;
/// How many targets count as primary ones while the gunner has nothing else to do (IO p.133).
const PRIMARY_TARGETS: i64 = 3;

impl Shift {
    pub fn quadvee(wheels: bool) -> Shift {
        Shift { form: Form::Mech, wheels, changed: None, paying: None, grounded: false, gunner_hits: 0, wing: None }
    }

    pub fn lam(bimodal: bool) -> Shift {
        Shift { wing: Some(crate::airmech::Wing { bimodal, ..Default::default() }), ..Shift::quadvee(false) }
    }

    pub fn to_json(&self) -> Value {
        let mut v = json!({"vehicle": self.form == Form::Vehicle, "wheels": self.wheels, "changed": self.changed, "paying": self.paying.map(|p| [p.0, p.1, p.2]), "grounded": self.grounded, "gunner_hits": self.gunner_hits});
        if let Some(w) = &self.wing {
            v["wing"] = w.to_json();
            v["air"] = json!(self.form == Form::Air);
        }
        v
    }

    pub fn from_json(v: &Value) -> Shift {
        let yes = |k: &str| v[k].as_bool().unwrap_or(false);
        Shift {
            form: if yes("vehicle") { Form::Vehicle } else if yes("air") { Form::Air } else { Form::Mech },
            wheels: yes("wheels"),
            changed: v["changed"].as_i64(),
            paying: v["paying"].as_array().map(|p| (p[0].as_i64().unwrap(), p[1].as_i64().unwrap(), p[2].as_i64().unwrap())),
            grounded: yes("grounded"),
            gunner_hits: v["gunner_hits"].as_i64().unwrap_or(0),
            wing: v.get("wing").map(crate::airmech::Wing::from_json),
        }
    }
}

/// Is it a QuadVee on its tracks or wheels?
#[inline]
pub fn rolls(m: &Mech) -> bool {
    m.shift.as_ref().is_some_and(|s| s.form == Form::Vehicle)
}

/// Does it carry a gunner beside its pilot, each with hits of their own: a QuadVee?
#[inline]
pub fn two_crew(m: &Mech) -> bool {
    m.shift.as_ref().is_some_and(|s| s.wing.is_none())
}

/// Does it drive, fly or march by rules of its own instead of walking as a 'Mech: no Piloting Skill Roll on the way, no fall?
#[inline]
pub fn driven(m: &Mech) -> bool {
    m.kind_data.is_some() || rolls(m) || crate::airmech::flying(m)
}

/// Did it change form this turn?
pub fn changing(m: &Mech) -> bool {
    m.shift.as_ref().is_some_and(|s| s.changed == Some(m.turn_number))
}

fn motive(s: &Shift) -> Motive {
    if s.wheels { Motive::Wheeled } else { Motive::Tracked }
}

/// It drives by the rules for its tracks or wheels, but wades as a 'Mech does (IO p.133).
fn chassis() -> Chassis {
    Chassis { wades: true, ..Chassis::default() }
}

/// Its ground, in the form it is in: None, that of every four-legged 'Mech.
pub fn ground_limit(m: &Mech) -> Option<GroundLimit> {
    let s = m.shift.as_ref()?;
    if s.wing.is_some() {
        return crate::airmech::ground_limit(m);
    }
    (s.form == Form::Vehicle).then(|| GroundLimit { value: 1, mover: Mover::Vehicle(motive(s), chassis()), ..crate::terrain_rules::max_level_change(false, false) })
}

/// The MP of the change it is making, spent before its first step.
pub fn first_cost(m: &Mech) -> i64 {
    m.shift.as_ref().and_then(|s| s.paying).map_or(0, |p| p.0)
}

/// Could it drive in this hex?
fn drivable(m: &Mech, info: &Hex) -> bool {
    let s = m.shift.as_ref().unwrap();
    crate::terrain_rules::is_paved(info) || info.building || crate::vehicle_move::terrain_cost(info, motive(s), chassis()).is_some()
}

/// Legs whose track or wheel is gone, with the leg or without it.
pub fn tracks_lost(m: &Mech) -> i64 {
    let gone = |l: &str| m.locations[l].destroyed || m.destroyed_slot_info.iter().any(|((at, _), i)| at == l && matches!(i.name.as_str(), "Tracks" | "Wheels"));
    m.leg_locations.iter().filter(|l| gone(l)).count() as i64
}

/// Cruising MP before heat: a quarter less for each track or wheel lost (TW p.143; IO p.133), with nothing off for the legs' actuators.
fn cruise(m: &Mech) -> i64 {
    let base = m.base_walk_mp + i64::from(m.shift.as_ref().unwrap().wheels);
    base - (base * tracks_lost(m) + 3) / 4
}

/// Its Walking or Cruising MP where a change of form makes them other than a 'Mech's; None: a 'Mech's.
pub fn walk_mp(m: &Mech) -> Option<i64> {
    let s = m.shift.as_ref()?;
    if s.wing.is_some() {
        let walk = ms::legs_walk_mp(m);
        return crate::airmech::mp(m, (walk, 0)).map(|p| p.0);
    }
    if let Some((_, walk, _)) = s.paying {
        return Some(walk);
    }
    if s.grounded || (s.form == Form::Mech && ms::gyro_destroyed(m)) {
        return Some(0); // (IO p.133: with its gyro gone it has no MP as a 'Mech)
    }
    (s.form == Form::Vehicle).then(|| own_cruise(m))
}

fn own_cruise(m: &Mech) -> i64 {
    let shields_and_armor = i64::from(m.modular_armor.iter().any(|id| m.items[*id].modular_points.unwrap_or(0) > 0));
    crate::mech_state::hauled(m, (cruise(m) - shields_and_armor - m.heat_mp_penalty - m.imp_mp.unwrap_or(0) - i64::from(m.bola_hit_turn.is_some()) - i64::from(m.ridden == Some(true))).max(0))
}

/// Its Running or Flank MP, the same way.
pub fn run_mp(m: &Mech) -> Option<i64> {
    let s = m.shift.as_ref()?;
    if s.wing.is_some() {
        let walk = ms::legs_walk_mp(m);
        return crate::airmech::mp(m, (walk, (walk * 3 + 1) / 2)).map(|p| p.1);
    }
    if let Some((_, _, run)) = s.paying {
        return Some(run);
    }
    walk_mp(m).map(|w| (w * 3 + 1) / 2)
}

/// What a change costs now: 2 MP and 1 for each critical hit to a leg's actuators, conversion gear, track or wheel (IO p.133).
pub fn cost(m: &Mech) -> i64 {
    let counts = |n: &str| crate::damage_resolution::LEG_ACTUATOR_NAMES.contains(&n) || matches!(n, "Conversion Gear" | "Tracks" | "Wheels");
    CONVERSION_MP + m.destroyed_slot_info.iter().filter(|((l, _), i)| m.leg_locations.contains(l) && counts(&i.name)).count() as i64
}

/// The Walking and Running MP it may put into a change: as it is, but a lost gyro does not count, nor ground it cannot drive on (else it could never get
/// out of its trap, which the book does not say).
fn purse(m: &Mech) -> (i64, i64) {
    let mut free = m.clone();
    free.gyro_hits = 0;
    let s = free.shift.as_mut().unwrap();
    (s.grounded, s.paying) = (false, None);
    (ms::compute_walk_mp(&free), ms::compute_running_mp(&free))
}

/// May it change form now (IO p.133; not while it lies on the ground, which is MegaMek's reading)?
pub fn may_change(b: &Battle, u: UnitId) -> bool {
    let m = &b.units[u];
    let Some(s) = &m.shift else { return false };
    if s.wing.is_some() {
        return crate::airmech::may_change(b, u);
    }
    m.hex.is_some() && !m.prone && s.paying.is_none() && !changing(m) && !ms::is_immobile(m) && crate::water::state(b, u) != crate::water::SUBMERGED && cost(m) <= purse(m).1
}

/// It changes form: the rest of this turn it is the other thing.
pub fn change(b: &mut Battle, u: UnitId) {
    if let Some(line) = change_now(b, u) {
        b.log(line);
    }
}

/// The same without a word in the log: the line that belongs there.
pub fn change_now(b: &mut Battle, u: UnitId) -> Option<String> {
    let (walk, run) = purse(&b.units[u]);
    let (price, turn) = (cost(&b.units[u]), b.units[u].turn_number);
    let s = b.units[u].shift.as_mut().unwrap();
    s.form = if s.form == Form::Mech { Form::Vehicle } else { Form::Mech };
    (s.changed, s.paying, s.grounded) = (Some(turn), Some((price, walk, run)), false);
    let (what, nm) = (form_name(&b.units[u]), b.units[u].name_of());
    let line = format!("  [Movement] {}: converts to {} ({} MP; its own attacks +{} this turn; IO p.133).", nm, what, price, CONVERTING_MODIFIER);
    ground(b, u);
    Some(line)
}

pub fn form_name(m: &Mech) -> &'static str {
    match m.shift.as_ref().map(|s| (s.form, s.wheels)) {
        Some((Form::Vehicle, true)) => "Vehicle mode (wheels)",
        Some((Form::Vehicle, false)) => "Vehicle mode (tracks)",
        Some((Form::Air, _)) => "AirMech mode",
        _ => "'Mech mode",
    }
}

/// Can its form move over the ground it stands on? Without that it has no MP left, not even what it saved for this turn.
fn ground(b: &mut Battle, u: UnitId) {
    let Some(info) = b.units[u].hex.as_ref().and_then(|h| b.board.hexes.get(h)) else { return };
    let stuck = rolls(&b.units[u]) && !drivable(&b.units[u], info);
    let s = b.units[u].shift.as_mut().unwrap();
    s.grounded = stuck;
    if let (true, Some(p)) = (stuck, s.paying.as_mut()) {
        (p.1, p.2) = (p.1.min(p.0), p.0);
    }
}

/// STUB for every bot: which form does it want? On its tracks or wheels while they are faster, or while its gyro is hit and would have it roll for every
/// run; on its legs when they are as fast and the enemy is near enough to be kicked, or when the ground ahead bars it. Changing pays only when it leaves
/// something to move with. (A person's: `types_choice`.)
fn stub_form(b: &mut Battle, u: UnitId) -> Form {
    let now = b.units[u].shift.as_ref().unwrap().form;
    let speed = |f: Form| {
        let mut m = b.units[u].clone();
        let s = m.shift.as_mut().unwrap();
        (s.form, s.paying, s.grounded) = (f, None, false);
        ms::compute_walk_mp(&m)
    };
    let (legs, wheels) = (speed(Form::Mech), speed(Form::Vehicle));
    let here = b.units[u].hex.clone().unwrap();
    let at = crate::hex_geometry::parse_hex_label(&here).unwrap();
    let foes: Vec<i64> = crate::forces::enemies_of(b, u).into_iter().filter_map(|e| b.units[e].hex.as_deref().map(|h| crate::los::hex_distance(at, crate::hex_geometry::parse_hex_label(h).unwrap()))).collect();
    let near = foes.into_iter().min().unwrap_or(99);
    let m = &b.units[u];
    if b.board.hexes.get(&here).is_some_and(|i| !drivable(m, i)) {
        return Form::Mech;
    }
    // it can go nowhere from here on tracks: every way out is wood, water or a cliff
    let mut on_tracks = m.clone();
    on_tracks.shift.as_mut().unwrap().form = Form::Vehicle;
    let limit = ground_limit(&on_tracks).unwrap();
    let ways = (0..6).filter_map(|d| crate::movement_attacks::neighbour(&here, d)).filter(|n| b.board.hexes.get(n).is_some_and(|to| crate::terrain_rules::step_cost(b.board.hexes.get(&here), to, limit, false).is_some())).count();
    if ways < 3 {
        return Form::Mech;
    }
    if wheels > legs || m.gyro_hits > 0 {
        return if near <= CLOSE && wheels <= legs && now == Form::Mech { now } else { Form::Vehicle };
    }
    if legs > wheels || near <= CLOSE { Form::Mech } else { now }
}

/// Near enough for a kick next turn.
const CLOSE: i64 = 3;

/// The start of its move: does it change form?
pub fn choose(b: &mut Battle, u: UnitId, turn: i64) {
    if b.units[u].shift.is_none() || b.units[u].hex.is_none() {
        return;
    }
    if !two_crew(&b.units[u]) {
        crate::airmech::choose(b, u, turn);
        return;
    }
    b.units[u].turn_number = turn;
    ground(b, u);
    if crate::types_choice::person(b, u) {
        return; // (`types_choice`)
    }
    let want = stub_form(b, u);
    let m = &b.units[u];
    if want == m.shift.as_ref().unwrap().form || !may_change(b, u) {
        return;
    }
    let (walk, _) = purse(m);
    if cost(m) < walk || m.shift.as_ref().unwrap().grounded {
        change(b, u);
    }
}

/// The change is paid for: what is left of the move is counted from here.
pub fn paid(b: &mut Battle, u: UnitId) {
    if let Some(p) = b.units[u].shift.as_mut().and_then(|s| s.paying.as_mut()) {
        p.0 = 0;
    }
}

/// One that changed form and took no step has still moved: it walked, or ran when the change cost more than its Walking MP.
pub fn no_step(m: &mut Mech) {
    crate::airmech::settle_heat(m);
    let Some((_, walk, _)) = m.shift.as_ref().and_then(|s| s.paying) else { return };
    if m.move_mode == "Stand Still" {
        let price = cost(m);
        m.move_mode = if price > walk { "Run" } else { "Walk" }.to_string();
        m.mp_spent = price;
        m.movement_heat = crate::heat::movement_heat(m, &m.move_mode.clone(), 0);
    }
}

/// Its move is over.
pub fn end_move(b: &mut Battle, u: UnitId) {
    if crate::airmech::wing(&b.units[u]).is_some() {
        crate::airmech::end_move(b, u);
        return;
    }
    if b.units[u].shift.as_ref().is_none_or(|s| s.paying.is_none()) {
        return;
    }
    no_step(&mut b.units[u]);
    b.units[u].shift.as_mut().unwrap().paying = None;
    if b.units[u].hex.is_some() {
        ground(b, u);
    }
}

// ------------------------------------------------------------------ the crew

/// The gunner's hits, if it carries one.
pub fn gunner_hits(m: &Mech) -> Option<i64> {
    m.shift.as_ref().filter(|s| s.wing.is_none()).map(|s| s.gunner_hits)
}

/// Hits taken by the warrior in `role`.
pub fn hits_of(m: &Mech, role: &str) -> i64 {
    if role == "gunner" { gunner_hits(m).unwrap_or(m.pilot_hits) } else { m.pilot_hits }
}

/// The gunner takes `n` hits: heat, and whatever strikes the head (IO p.134; an ammunition explosion hurts the pilot alone).
pub fn hurt_gunner(m: &mut Mech, n: i64) {
    let Some(s) = m.shift.as_mut() else { return };
    s.gunner_hits += n;
    if let Some(g) = m.crew.get_mut("gunner") {
        g.check_pending |= !g.unconscious;
    }
}

/// Are both warriors dead?
pub fn crew_dead(m: &Mech) -> bool {
    m.pilot_hits >= DEAD && gunner_hits(m).is_none_or(|g| g >= DEAD)
}

/// A hit on the third or fourth slot of its head kills the warrior who sits there (IO p.134). True: nobody is left.
pub fn cockpit_slot_hit(b: &mut Battle, u: UnitId, slot: usize) -> bool {
    const PILOT_SLOT: usize = 2;
    let pilot = slot == PILOT_SLOT;
    let role = if pilot { "pilot" } else { "gunner" };
    let m = &mut b.units[u];
    if pilot { m.pilot_hits = DEAD } else { m.shift.as_mut().unwrap().gunner_hits = DEAD }
    let st = m.crew.get_mut(role).unwrap();
    (st.unconscious, st.check_pending) = (true, false);
    let over = crew_dead(m);
    b.log(format!("      The {}'s place in the cockpit is destroyed - the {} is dead{} (IO p.134).", role, role, if over { "" } else if pilot { "; the gunner takes the controls" } else { "; the pilot fires the weapons too" }));
    over
}

/// Does the second warrior drive when the pilot cannot: a tripod's or a QuadVee's gunner?
pub fn gunner_can_drive(m: &Mech) -> bool {
    m.mech_type == "tripod" || m.mech_type == "quadvee"
}

/// The gunner at the controls (IO p.133), for every Piloting and Driving Skill Roll and physical attack.
pub fn pilot_modifier(m: &Mech) -> i64 {
    if two_crew(m) && m.crew["pilot"].unconscious { ALONE_MODIFIER } else { 0 }
}

/// The pilot at the weapons.
pub fn gunner_modifier(m: &Mech) -> i64 {
    if two_crew(m) && m.crew["gunner"].unconscious { ALONE_MODIFIER } else { 0 }
}

/// Its own attacks in the turn of a change.
pub fn firing_modifier(m: &Mech) -> i64 {
    if changing(m) { CONVERTING_MODIFIER } else { 0 }
}

/// How many more targets than the first may count as primary: three in all while both warriors do their own work.
pub fn free_targets(m: &Mech) -> i64 {
    if two_crew(m) && m.crew.values().all(|c| !c.unconscious) { PRIMARY_TARGETS - 1 } else { 0 }
}

/// What makes its Driving Skill Rolls harder in Vehicle mode.
pub fn driving_items(m: &Mech) -> Parts {
    let mut p: Parts = Vec::new();
    put(&mut p, "a track or wheel is gone", if tracks_lost(m) > 0 { TRACK_LOST_MODIFIER } else { 0 });
    p
}

/// How far its torso turns, in both forms (IO pp.133-134): all the way round, 2 hexsides with a damaged gyro, 1 without one.
pub fn twists(m: &Mech) -> Vec<i64> {
    let hits = m.gyro_hits - i64::from(ms::has_hd_gyro(m));
    if m.prone {
        vec![0]
    } else if ms::gyro_destroyed(m) {
        vec![0, -1, 1]
    } else if hits > 0 {
        vec![0, -1, 1, -2, 2]
    } else {
        vec![0, -1, 1, -2, 2, 3]
    }
}
