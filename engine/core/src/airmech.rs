//! Land-Air 'Mechs (IO pp.105-114): the 'Mech and AirMech modes of a Standard LAM, and a Bimodal LAM's 'Mech mode. Fighter Mode belongs to the aerospace
//! maps this game does not have. A LAM stays a 'Mech with a `convert::Shift` whose `wing` holds what is its own: how high it is, how it moves this turn,
//! and the piloting skill it is not using.
//!
//! In the air it is a WiGE (flight.rs) that may set down wherever a 'Mech can stand and may hover, and it always plays by the Turn Modes of TO:AR p.23.
//! It keeps to one elevation above the ground, which is legal every time but not all it may do. Left out, and on the backlog: climbing higher, the ram,
//! blows struck in the air, bombs, and the MP gained by diving.

use serde_json::{json, Value};

use crate::battle::{Battle, UnitId};
use crate::board_parser::Hex;
use crate::convert::Form;
use crate::flight::{STAY_UP, TAKE_OFF};
use crate::hex_geometry;
use crate::mech_state::{self as ms, Mech};
use crate::movement_attacks as ma;
use crate::piloting_rolls as pr;
use crate::terrain_rules::{GroundLimit, Mover};
use crate::tn_parts::{put, Parts};

/// Staying up after fewer than five hexes costs this much more (IO p.108).
const HOVER: i64 = 5;
/// AirMech Cruise and Flank for the attacker (IO p.112), where the engine says Walk and Run.
const CRUISED: i64 = 3;
const FLANKED: i64 = 4;
/// A light 'Mech's turn mode is one less (TO:AR p.23), and its failed maneuvers one worse (p.24).
const LIGHT_TONS: i64 = 35;
/// No LAM is heavier than a medium 'Mech (IO p.114), so the other weight classes never come up.
const SPINS_OUT: i64 = 12;

/// What only a LAM has.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Wing {
    /// no AirMech mode
    pub bimodal: bool,
    /// the level it is at, while it is in the air
    pub at: Option<i64>,
    /// this turn it moves on its jets, on AirMech MP, not on its legs
    pub flies: bool,
    /// the last turn it spent AirMech MP: what that means for fire and blows holds for the whole turn, landed or a 'Mech again (IO p.112)
    pub flew: Option<i64>,
    pub took_off: bool,
    /// hexes behind it when its move is taken up again
    pub flown: i64,
    pub hovered: bool,
    /// it has too little room ahead to go straight on: the route search may turn it at once, with the roll
    pub boxed_in: bool,
    /// a failed turn: it must enter a hex before it turns again (TO:AR p.24)
    pub fishtailed: bool,
    /// what its last failed roll missed by, for the slide after a crash
    pub missed: i64,
    /// it changes form at the end of this move
    pub turning: bool,
    /// the piloting skill it does not use now: the aerospace one on the ground, the 'Mech one in the air (IO p.106)
    pub other_piloting: i64,
}

impl Wing {
    pub fn to_json(&self) -> Value {
        json!({"bimodal": self.bimodal, "at": self.at, "flies": self.flies, "flew": self.flew, "took_off": self.took_off, "flown": self.flown, "hovered": self.hovered, "boxed_in": self.boxed_in, "fishtailed": self.fishtailed, "missed": self.missed, "turning": self.turning, "other_piloting": self.other_piloting})
    }

    pub fn from_json(v: &Value) -> Wing {
        let yes = |k: &str| v[k].as_bool().unwrap_or(false);
        Wing {
            bimodal: yes("bimodal"),
            at: v["at"].as_i64(),
            flies: yes("flies"),
            flew: v["flew"].as_i64(),
            took_off: yes("took_off"),
            flown: v["flown"].as_i64().unwrap_or(0),
            hovered: yes("hovered"),
            boxed_in: yes("boxed_in"),
            fishtailed: yes("fishtailed"),
            missed: v["missed"].as_i64().unwrap_or(0),
            turning: yes("turning"),
            other_piloting: v["other_piloting"].as_i64().unwrap_or(0),
        }
    }
}

#[inline]
pub fn wing(m: &Mech) -> Option<&Wing> {
    m.shift.as_ref()?.wing.as_ref()
}

fn wing_mut(b: &mut Battle, u: UnitId) -> &mut Wing {
    b.units[u].shift.as_mut().and_then(|s| s.wing.as_mut()).expect("a LAM")
}

/// Is it in AirMech mode?
#[inline]
pub fn air(m: &Mech) -> bool {
    m.shift.as_ref().is_some_and(|s| s.form == Form::Air)
}

/// Is it an AirMech that moves on its jets this turn?
#[inline]
pub fn flying(m: &Mech) -> bool {
    air(m) && wing(m).is_some_and(|w| w.flies)
}

/// Did it spend AirMech MP this turn? It counts as airborne for whoever fires at it, landed or not (IO p.112).
pub fn flew(m: &Mech) -> bool {
    wing(m).is_some_and(|w| w.flew == Some(m.turn_number))
}

/// The level it is at in the air.
#[inline]
pub fn aloft(m: &Mech) -> Option<i64> {
    wing(m)?.at
}

/// One level tall in AirMech mode, riding one above the ground while it is up.
pub fn height(m: &Mech) -> crate::los::Height {
    let rides = if aloft(m).is_some() { crate::los::Rides::Skim } else { crate::los::Rides::Ground };
    crate::los::Height { rides, ..crate::los::mech_height(true, false) }
}

/// In the air or down again; the two piloting skills change places (IO p.106).
pub fn set_level(b: &mut Battle, u: UnitId, at: Option<i64>) {
    let was = aloft(&b.units[u]).is_some();
    let own = b.units[u].piloting;
    let w = wing_mut(b, u);
    w.at = at;
    if was != at.is_some() {
        let other = std::mem::replace(&mut w.other_piloting, own);
        b.units[u].piloting = other;
    }
}

fn ground_level(info: &Hex) -> i64 {
    info.surface_level.unwrap_or(info.level)
}

fn here(b: &Battle, u: UnitId) -> Option<&Hex> {
    b.units[u].hex.as_ref().and_then(|h| b.board.hexes.get(h))
}

/// One elevation above whatever it is over.
pub fn follow(b: &mut Battle, u: UnitId) {
    let level = here(b, u).map_or(0, ground_level) + 1;
    set_level(b, u, Some(level));
}

/// A new battle: one that starts as an AirMech starts in the air, the hex it comes onto the map by the first of its five.
pub fn ready(board: &crate::board_parser::Board, m: &mut Mech) {
    if !air(m) || aloft(m).is_some() || m.turn_number > 0 {
        return;
    }
    let level = m.hex.as_deref().and_then(|h| board.hexes.get(h)).map_or(0, ground_level) + 1;
    let entering = i64::from(m.hex.is_none());
    let own = m.piloting;
    let w = m.shift.as_mut().unwrap().wing.as_mut().unwrap();
    (w.at, w.flies, w.flown) = (Some(level), true, entering);
    m.piloting = std::mem::replace(&mut w.other_piloting, own);
}

// ------------------------------------------------------------------ its MP

/// AirMech Cruising MP: three for each Jumping MP it was built with, one less for each jump jet lost (IO pp.108, 110); none without both side torsos.
pub fn cruise(m: &Mech) -> i64 {
    if ["Left Torso", "Right Torso"].iter().any(|t| m.locations[*t].destroyed) {
        return 0;
    }
    (3 * m.base_jump_mp - m.destroyed_jump_jet_ids.len() as i64).max(0)
}

fn half_more(mp: i64) -> i64 {
    (mp * 3 + 1) / 2
}

/// (Walking or Cruising MP, Running or Flank MP) for this turn, where a LAM's differ from a 'Mech's. `legs`: what its legs give it.
pub fn mp(m: &Mech, legs: (i64, i64)) -> Option<(i64, i64)> {
    let w = wing(m)?;
    let own = if flying(m) {
        (cruise(m), half_more(cruise(m)))
    } else if air(m) {
        let walk = (legs.0 + 2) / 3; // (a third, rounded up: IO p.108)
        (walk, half_more(walk))
    } else if w.turning {
        legs
    } else {
        return None;
    };
    Some(if w.turning { (own.0 / 2, own.1 / 2) } else { own }) // half its MP in the turn of a change (IO p.106)
}

/// The attacker's modifier for its own movement on the jets (IO p.112).
pub fn attacker_modifier(m: &Mech, mode: &str) -> Option<i64> {
    match mode {
        "Walk" if flying(m) || flew(m) => Some(CRUISED),
        "Run" if flying(m) || flew(m) => Some(FLANKED),
        _ => None,
    }
}

/// A third of the MP it spent on its jets, rounded to the nearest (IO p.113).
fn jet_heat(mp: i64) -> i64 {
    (2 * mp + 3) / 6
}

/// The heat of a flight, before its MP are known (the bots' plans count hexes) and after.
pub fn movement_heat(m: &Mech, mode: &str, hexes: i64) -> Option<i64> {
    (flying(m) && matches!(mode, "Walk" | "Run")).then(|| jet_heat(hexes))
}

/// The move is known: what it really cost.
pub fn settle_heat(m: &mut Mech) {
    if flying(m) {
        m.movement_heat = jet_heat(m.mp_spent);
    }
}

// ------------------------------------------------------------------ how it moves

/// Hexes it must go straight on before it may turn without a roll, for a move of `mp` (TO:AR p.23).
pub fn turn_mode(m: &Mech, mp: i64) -> i64 {
    (mp / 5 - i64::from(m.mass.unwrap_or(0) <= LIGHT_TONS)).max(0)
}

/// Its ground: on its jets the air over it, on its legs that of every 'Mech (None).
pub fn ground_limit(m: &Mech) -> Option<GroundLimit> {
    if !flying(m) {
        return None;
    }
    let w = wing(m).unwrap();
    let straight = (turn_mode(m, ms::compute_running_mp(m)), w.boxed_in);
    let mover = match w.at {
        // one that means to be a 'Mech again must come down (IO p.108)
        Some(_) => Mover::Skimmer { climb: 0, need: if w.turning { i64::MAX } else if w.took_off { 0 } else { STAY_UP - w.flown }, legs: Some(straight) },
        None => Mover::Skimmer { climb: TAKE_OFF, need: 0, legs: Some(straight) },
    };
    Some(GroundLimit { value: 1, mover, ..crate::terrain_rules::max_level_change(false, false) })
}

/// Where it sets down of its own accord: ground a 'Mech walks on without a roll or a loss. (It may land in water, a swamp or a wood too: IO p.108.)
pub fn may_land_on(info: &Hex) -> bool {
    !info.impassable && !info.building && info.depth.unwrap_or(0) < 1 && !["swamp", "magma", "hazardous_liquid", "ice"].iter().any(|f| info.features.has(f))
}

/// Can it go straight ahead for as long as its turn mode asks?
fn boxed_in(b: &Battle, u: UnitId) -> bool {
    let m = &b.units[u];
    let (Some(mut at), Some(dir)) = (m.hex.clone(), hex_geometry::compass_to_facing(&m.facing).ok()) else { return false };
    let taken = |h: &str| b.units.iter().enumerate().any(|(o, x)| o != u && !x.destroyed && x.hex.as_deref() == Some(h));
    for _ in 0..turn_mode(m, ms::compute_running_mp(m)).max(1) {
        let Some(next) = ma::neighbour(&at, dir) else { return true };
        let Some(to) = b.board.hexes.get(&next) else { return true };
        if taken(&next) || crate::flight::skim_cost(b.board.hexes.get(&at), to, false, false).is_none() {
            return true;
        }
        at = next;
    }
    false
}

/// May it change form this turn (IO pp.106-107)? Not with a damaged gyro (the first hit on a heavy-duty one does not count) or arm, not standing in
/// water, and not lying down (MegaMek).
pub fn may_change(b: &Battle, u: UnitId) -> bool {
    let m = &b.units[u];
    let Some(w) = wing(m) else { return false };
    let arms = m.destroyed_slot_info.iter().any(|((l, _), i)| l.ends_with("Arm") && matches!(i.name.as_str(), "Shoulder" | "Upper Arm Actuator" | "Lower Arm Actuator"));
    let gyro = m.gyro_hits - i64::from(ms::has_hd_gyro(m)) > 0;
    !w.bimodal && !w.turning && !arms && !gyro && !m.prone && !ms::is_immobile(m) && !ms::pilot_unconscious(m) && here(b, u).is_some_and(|i| i.depth.unwrap_or(0) < 1)
}

/// STUB for every bot: which form does it want? The AirMech is fast and hard to hit but fires at +3 or worse and cannot turn its torso; the 'Mech is the
/// better fighter. So it flies while the enemy is far off and stands on its legs once it is near. (A person's: `types_choice`.)
fn stub_form(b: &Battle, u: UnitId) -> Form {
    const FAR: i64 = 12;
    const NEAR: i64 = 7;
    let m = &b.units[u];
    let now = m.shift.as_ref().unwrap().form;
    let at = hex_geometry::parse_hex_label(m.hex.as_deref().unwrap()).unwrap();
    let foes = b.units.iter().filter(|e| e.team != m.team && !e.destroyed).filter_map(|e| hex_geometry::parse_hex_label(e.hex.as_deref()?).ok());
    match foes.map(|e| crate::los::hex_distance(at, e)).min() {
        Some(d) if d <= NEAR => Form::Mech,
        Some(d) if d > FAR && cruise(m) >= TAKE_OFF => Form::Air,
        Some(_) => now,
        None => now,
    }
}

/// The start of its move: a change of form is announced, and an AirMech takes to its jets or its legs.
pub fn choose(b: &mut Battle, u: UnitId, turn: i64) {
    b.units[u].turn_number = turn;
    let w = wing_mut(b, u);
    (w.took_off, w.hovered, w.turning, w.boxed_in, w.missed) = (false, false, false, false, 0);
    let want = if crate::types_choice::person(b, u) { b.units[u].shift.as_ref().unwrap().form } else { stub_form(b, u) };
    if want != b.units[u].shift.as_ref().unwrap().form && may_change(b, u) {
        begin_change(b, u);
    }
    take_to_the_air_or_not(b, u);
}

/// It announces the change (IO p.106).
pub fn begin_change(b: &mut Battle, u: UnitId) {
    let line = begin_change_now(b, u);
    b.log(line);
}

/// A person's choice (`types_choice`): the other form, and what that does to its jets.
pub fn change_now(b: &mut Battle, u: UnitId) -> Option<String> {
    let line = begin_change_now(b, u);
    take_to_the_air_or_not(b, u);
    Some(line)
}

/// A person's AirMech that stands on the ground uses its legs this turn.
pub fn stay_on_legs(b: &mut Battle, u: UnitId) {
    wing_mut(b, u).flies = false;
}

fn begin_change_now(b: &mut Battle, u: UnitId) -> String {
    let turn = b.units[u].turn_number;
    wing_mut(b, u).turning = true;
    let s = b.units[u].shift.as_mut().unwrap();
    s.changed = Some(turn);
    let into = if s.form == Form::Air { "'Mech mode" } else { "AirMech mode" };
    let nm = b.units[u].name_of();
    format!("  [Movement] {}: begins to convert to {} (half its MP this turn, its own attacks +{}; done at the end of its move; IO p.106).", nm, into, crate::convert::CONVERTING_MODIFIER)
}

fn take_to_the_air_or_not(b: &mut Battle, u: UnitId) {
    if !air(&b.units[u]) {
        return;
    }
    let up = aloft(&b.units[u]).is_some();
    wing_mut(b, u).flies = true;
    let tight = boxed_in(b, u);
    let m = &b.units[u];
    let wet = here(b, u).is_some_and(|i| i.depth.unwrap_or(0) >= 1);
    // from the ground only with the MP for it and room ahead: else it uses its legs to face another way
    let flies = up || !(wing(m).is_some_and(|w| w.turning) || m.prone || wet || tight || ms::compute_running_mp(m) <= TAKE_OFF);
    let w = wing_mut(b, u);
    (w.flies, w.boxed_in) = (flies, tight);
}

/// It is about to move, `spent` MP in all this turn.
pub fn start_move(b: &mut Battle, u: UnitId, spent: i64) {
    if spent == 0 || !flying(&b.units[u]) {
        return;
    }
    wing_mut(b, u).flew = Some(b.units[u].turn_number);
    if aloft(&b.units[u]).is_some() {
        return;
    }
    follow(b, u);
    wing_mut(b, u).took_off = true;
    let nm = b.units[u].name_of();
    b.log(format!("  [Movement] {}: takes off ({} MP; IO p.108).", nm, TAKE_OFF));
}

/// Its move is taken up again with `moved` hexes behind it.
pub fn go_on(b: &mut Battle, u: UnitId, moved: i64) {
    if flying(&b.units[u]) {
        let tight = boxed_in(b, u);
        let w = wing_mut(b, u);
        (w.flown, w.boxed_in) = (moved, tight && !w.fishtailed);
        w.fishtailed = false;
    }
}

/// The end of its Movement Phase turn: it stays up after five hexes or a take-off, or hovers, or lands; then the change of form is done.
pub fn end_move(b: &mut Battle, u: UnitId) {
    if b.is_destroyed(u) || b.units[u].hex.is_none() {
        return;
    }
    settle_heat(&mut b.units[u]);
    let (took_off, turning) = wing(&b.units[u]).map(|w| (w.took_off, w.turning)).unwrap();
    if aloft(&b.units[u]).is_some() {
        follow(b, u);
        let moved = b.units[u].move_fc;
        if turning || !(moved >= STAY_UP || took_off) {
            if turning || !hover(b, u) {
                land(b, u, moved);
            }
        }
    }
    wing_mut(b, u).flown = 0;
    if turning && !b.is_destroyed(u) {
        finish_change(b, u);
    }
    wing_mut(b, u).turning = false;
}

/// STUB for every bot: it pays to hover where setting down would ask for a roll or put it in bad ground, and lands everywhere else.
fn hover(b: &mut Battle, u: UnitId) -> bool {
    let m = &b.units[u];
    let spent = m.mp_spent + HOVER;
    if spent > ms::compute_running_mp(m) || (landing_items(m).is_empty() && here(b, u).is_some_and(may_land_on)) {
        return false;
    }
    let mode = if m.move_mode != "Run" && spent <= ms::compute_walk_mp(m) { "Walk" } else { "Run" };
    let m = &mut b.units[u];
    (m.mp_spent, m.move_mode) = (spent, mode.to_string());
    settle_heat(m);
    let (nm, heat) = (m.name_of(), m.movement_heat);
    let turn = b.units[u].turn_number;
    let w = wing_mut(b, u);
    (w.hovered, w.flew) = (true, Some(turn));
    b.log(format!("  [Movement] {}: hovers for {} MP more ({}, {} MP, {} heat; IO p.108).", nm, HOVER, crate::unit_kind::mode_word(&b.units[u], mode), spent, heat));
    true
}

/// What makes a landing hard: a damaged gyro is in every one of its rolls already; its legs count only here (IO p.110; a leg gone is MegaMek's 5).
fn landing_items(m: &Mech) -> Parts {
    let mut p: Parts = Vec::new();
    let mut legs = 0;
    for l in &m.leg_locations {
        if m.locations[l.as_str()].destroyed {
            legs += 5;
        } else {
            let hip = i64::from(m.destroyed_hip_locations.contains(l));
            legs += hip + m.destroyed_leg_actuators.get(l).copied().unwrap_or(0);
        }
    }
    put(&mut p, "damaged legs", legs);
    if m.gyro_hits - i64::from(ms::has_hd_gyro(m)) > 0 {
        p.push(("a damaged gyro asks for the roll".into(), 0));
    }
    p
}

/// It sets down where it is (IO pp.108, 114): a Control Roll only with a damaged gyro or leg.
fn land(b: &mut Battle, u: UnitId, moved: i64) {
    let (nm, at) = (b.units[u].name_of(), b.units[u].hex.clone().unwrap());
    let why = if wing(&b.units[u]).is_some_and(|w| w.turning) { "to become a 'Mech" } else { "fewer than five" };
    let hard = landing_items(&b.units[u]);
    if !hard.is_empty() {
        let extra: i64 = hard.iter().map(|(_, v)| v).sum();
        if !control_roll(b, u, &[("damaged legs", extra)], &format!("[Movement] {}: landing at {} with damage (IO p.108)", nm, at)) {
            return;
        }
    }
    b.log(format!("  [Movement] {} entered {} hex{} and LANDS at {} ({}; IO p.108).", nm, moved, if moved == 1 { "" } else { "es" }, at, why));
    set_level(b, u, None);
    crate::domino::fell_into_occupied(b, u, None);
}

/// The change is complete (IO p.106). Whoever clings to it is thrown off.
fn finish_change(b: &mut Battle, u: UnitId) {
    let s = b.units[u].shift.as_mut().unwrap();
    s.form = if s.form == Form::Air { Form::Mech } else { Form::Air };
    let w = s.wing.as_mut().unwrap();
    (w.flies, w.turning) = (false, false);
    let (nm, what) = (b.units[u].name_of(), crate::convert::form_name(&b.units[u]));
    b.log(format!("  [Movement] {}: is now in {} (IO p.106).", nm, what));
    if crate::anti_mech::host_converts(b, u) | crate::carriers::carrier_converts(b, u) {
        let platoon = b.units.iter().any(|m| m.is_platoon() && crate::anti_mech::thrown_now(m) && m.hex == b.units[u].hex);
        let loc = crate::physical::location(b, "standard", "front", u);
        b.log(format!("    Its moving parts catch on them: a critical roll at its {} (IO p.106).", loc));
        crate::damage_resolution::check_critical(b, u, &loc, false, if platoon { -2 } else { 0 });
    }
}

// ------------------------------------------------------------------ Control Rolls

/// What makes its rolls harder in the air (IO p.110): gyro, avionics, and the pilot's hits.
pub fn flight_items(m: &Mech, gyro_hits: i64) -> Parts {
    let mut p: Parts = Vec::new();
    let gyro = if ms::has_hd_gyro(m) { [0, 1, 3, 6][gyro_hits.clamp(0, 3) as usize] } else { [0, 3, 6][gyro_hits.clamp(0, 2) as usize] };
    put(&mut p, "gyro hits taken earlier", gyro);
    let avionics = m.destroyed_slot_info.values().filter(|i| i.name == "Avionics").count();
    put(&mut p, "avionics hits", [0, 1, 2, 5][avionics.min(3)]);
    p
}

/// One hit on the pilot, one harder, in every mode (IO p.110).
pub fn pilot_items(m: &Mech) -> i64 {
    if wing(m).is_some() { m.pilot_hits } else { 0 }
}

/// A Control Roll. Failed, it loses as many elevations as it missed by; it flies at one, so it crashes (IO p.114).
fn control_roll(b: &mut Battle, u: UnitId, extras: &[(&str, i64)], what: &str) -> bool {
    if let Some(why) = pr::psr_auto_fail(&b.units[u]) {
        b.log(format!("  {}: no roll ({}).", what, why));
        crash(b, u, why, 5);
        return false;
    }
    let modifier = pr::preexisting_modifier(&b.units[u]) + pr::special_case_modifier(&b.units[u]) + extras.iter().map(|e| e.1).sum::<i64>();
    pr::name_psr(b, u, extras);
    let margin = b.with_piloting(u, |b| pr::roll_psrs_margin(b, 1, modifier, what));
    if margin >= 0 {
        return true;
    }
    crash(b, u, "failed Control Roll", -margin);
    false
}

/// A roll of the unit on the dice failed by this much.
pub fn note_miss(b: &mut Battle, by: i64) {
    if let Some(u) = b.psr_unit.filter(|&u| aloft(&b.units[u]).is_some()) {
        wing_mut(b, u).missed = by;
    }
}

pub fn missed(m: &Mech) -> i64 {
    wing(m).map_or(1, |w| w.missed.max(1))
}

/// Whatever would make a 'Mech fall brings it down: with the ground one elevation below, every failed roll is a crash (IO p.114). The fall is that of the
/// elevations it drops, into water to the bottom, and it slides on unless it hovered.
pub fn crash(b: &mut Battle, u: UnitId, cause: &str, margin: i64) {
    let Some(at) = aloft(&b.units[u]) else { return };
    let (nm, moved) = (b.units[u].name_of(), b.units[u].move_fc);
    let hovered = wing(&b.units[u]).is_some_and(|w| w.hovered);
    let floor = here(b, u).map_or(at - 1, |i| i.level);
    let hex = b.units[u].hex.clone().unwrap_or_default();
    b.log(format!("    {} CRASHES at {} ({}; IO p.114).", nm, hex, cause));
    set_level(b, u, None);
    b.with_piloting(u, |b| pr::resolve_fall(b, u, &format!("crash: {}", cause), (at - floor).max(1), None));
    if hovered || moved < 1 || b.is_destroyed(u) || b.units[u].hex.is_none() {
        return;
    }
    let dir = hex_geometry::compass_to_facing(&b.units[u].facing).unwrap_or(0);
    slide(b, u, dir, margin.max(moved / 2), moved);
    crate::domino::fell_into_occupied(b, u, Some(dir));
}

/// It skids (IO p.113): `far` hexes the way it was going, half its falling damage for each, a quarter in water.
fn slide(b: &mut Battle, u: UnitId, dir: i64, far: i64, moved: i64) {
    let nm = b.units[u].name_of();
    let fall = pr::fall_damage(&b.units[u]);
    b.log(format!("    {} SKIDS up to {} hex{} (IO p.113).", nm, far, if far == 1 { "" } else { "es" }));
    let (mut quarters, mut slid) = (0, 0);
    let mut drop_after = 0;
    while slid < far {
        let from = b.units[u].hex.clone().unwrap();
        let Some(next) = ma::neighbour(&from, dir).filter(|n| b.board.hexes.contains_key(n)) else {
            crate::vehicle_move::off_board(b, u);
            return;
        };
        let (h, n) = (b.board.hexes[&from].clone(), b.board.hexes[&next].clone());
        if n.level > h.level || (n.building && !h.building) || n.impassable {
            b.log(format!("    Higher ground at {} stops it.", next));
            break;
        }
        if let Some(other) = crate::domino::occupant(b, &next, &[u]) {
            if crate::vehicle_move::collide(b, u, other, moved + slid) {
                break;
            }
            if b.is_destroyed(u) {
                return;
            }
        }
        b.units[u].hex = Some(next.clone());
        slid += 1;
        let wet = n.depth.unwrap_or(0) >= 1;
        quarters += if wet { fall } else { 2 * fall };
        b.log(format!("    {} slides into {}.", nm, next));
        crate::hazards::enter_hex(b, u, &next, false, Some(&format!("slid into {}", next)), false);
        if b.is_destroyed(u) {
            return;
        }
        if wet || h.level - n.level > 1 {
            drop_after = h.level - n.level; // over an edge, or to the bottom: the slide ends in a drop
            break;
        }
    }
    let hurt = (quarters + 3) / 4;
    if hurt > 0 {
        b.log(format!("    {} hex{} of skidding: {} damage.", slid, if slid == 1 { "" } else { "es" }, hurt));
        ma::apply_groups(b, u, hurt, "standard", "front", "Skid", false, None);
    }
    if drop_after > 0 && !b.is_destroyed(u) {
        b.with_piloting(u, |b| pr::resolve_fall(b, u, "slid over an edge", drop_after, None));
    }
}

/// A sideslip has brought it against ground more than one level higher, trees or a wall in `next` (IO p.113): two levels up it skids, three or more (or
/// anything it cannot fly over) it runs into and comes down in front of.
pub fn hits_ground(b: &mut Battle, u: UnitId, dir: i64, next: &str, moved: i64) {
    let nm = b.units[u].name_of();
    let rise = here(b, u).map_or(0, |h| ground_level(&b.board.hexes[next]) - ground_level(h));
    let info = &b.board.hexes[next];
    if rise == 2 && !info.building && !info.impassable && crate::flight::top_of(info) == ground_level(info) {
        b.units[u].hex = Some(next.to_string());
        set_level(b, u, None);
        b.units[u].prone = true;
        b.log(format!("    {} strikes the slope at {}, two levels up (IO p.113).", nm, next));
        crate::anti_mech::host_fell(b, u);
        slide(b, u, dir, (moved / 2).max(1), moved);
        crate::domino::fell_into_occupied(b, u, Some(dir));
        return;
    }
    let tons = b.units[u].mass.unwrap_or(0);
    let hurt = (moved * tons + 9) / 10;
    b.log(format!("    {} COLLIDES with {}: {} hexes x {} tons / 10 = {} damage (IO p.113).", nm, next, moved, tons, hurt));
    let side = crate::vehicle_move::struck_side(b, u, dir);
    ma::apply_groups(b, u, hurt, "standard", side, "Collision", false, None);
    if !b.is_destroyed(u) {
        wing_mut(b, u).hovered = true; // it has stopped: no skid
        crash(b, u, "collision", 1);
    }
}

/// A phase is over: nobody at the controls, no power, or no wing brings it down (IO p.114; an unconscious pilot: MegaMek).
pub fn check(b: &mut Battle, u: UnitId) {
    if aloft(&b.units[u]).is_none() || b.is_destroyed(u) {
        return;
    }
    let m = &b.units[u];
    let why = if m.shutdown {
        "shut down"
    } else if ms::all_crew_unconscious(m) {
        "nobody at the controls"
    } else if ["Left Torso", "Right Torso"].iter().any(|t| m.locations[*t].destroyed) {
        "a side torso is gone"
    } else {
        return;
    };
    crash(b, u, why, 5);
}

// ------------------------------------------------------------------ turn modes

/// What a turn made too early comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// it turns as it meant to
    Made,
    /// it goes on the way it was heading
    Failed,
    /// it turns one hexside more than it meant to; true: and its move is over
    Over(bool),
    /// it slides this many hexes the way it was heading, and its move is over
    Skids(i64),
}

/// It turns after `straight` hexes in a line, in a move of `total` MP (TO:AR pp.23-24; a LAM always plays by it, IO p.108).
pub fn turn_roll(b: &mut Battle, u: UnitId, straight: i64, total: i64, moved: i64, at: &str) -> Turn {
    let mode = turn_mode(&b.units[u], total);
    let short = mode - straight;
    if short < 1 {
        return Turn::Made;
    }
    let nm = b.units[u].name_of();
    let extras = [("hexes short of its turn mode", short)];
    let modifier = pr::preexisting_modifier(&b.units[u]) + pr::special_case_modifier(&b.units[u]) + short;
    pr::name_psr(b, u, &extras);
    let margin = b.with_piloting(u, |b| pr::roll_psrs_margin(b, 1, modifier, &format!("[Movement] {}: turn at {} after {} straight hex{}, turn mode {} (TO:AR p.23)", nm, at, straight, if straight == 1 { "" } else { "es" }, mode)));
    if margin >= 0 {
        return Turn::Made;
    }
    let light = i64::from(b.units[u].mass.unwrap_or(0) <= LIGHT_TONS);
    let die = b.roll_2d6();
    let roll = die - margin + light;
    let (turn, word) = match roll {
        ..=7 => (Turn::Failed, "a minor fishtail, it does not turn"),
        8..=9 => (Turn::Over(false), "a moderate fishtail, one hexside further"),
        10..=11 => (Turn::Over(true), "a serious fishtail, one hexside further, and its move is over"),
        SPINS_OUT.. => (Turn::Skids((-margin).min(moved)), "it does not turn but slides on, and its move is over"),
    };
    wing_mut(b, u).fishtailed = matches!(turn, Turn::Failed | Turn::Over(false));
    b.log(format!("    Failed maneuver: {} + {} missed by{} = {}: {} (TO:AR p.24).", die, -margin, if light > 0 { " + 1 light" } else { "" }, roll, word));
    turn
}
