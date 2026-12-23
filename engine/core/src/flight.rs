//! Rotor craft in the air (TW pp.54, 67-68, 196-198) and WiGEs over the ground (pp.55-56, 199): how high they fly, where that lets them go, their
//! sideslips, crashes and landings.
//!
//! A VTOL climbs or descends first and then flies level, which is a legal move every time but not every legal move. The bots fly at one elevation for the
//! whole battle, clear of every hilltop, tree, roof and 'Mech on the map (`cruising_level`); hiding behind terrain is on the backlog.

use crate::battle::{Battle, UnitId};
use crate::board_parser::{Board, Hex};
use crate::movement_attacks as ma;
use crate::piloting_rolls as pr;
use crate::terrain_rules::{is_paved, Mover, ULTRA_HEAVY_DENSITY, WOODS_FEATURES};
use crate::unit_kind::{Chassis, Flight, Motive, VehicleData};

/// A WiGE takes off for 5 MP, and lands after a move of fewer than five hexes (TW p.55).
pub const TAKE_OFF: i64 = 5;
pub const STAY_UP: i64 = 5;

/// The highest it may ever fly (TW p.54).
pub const CEILING: i64 = 500;

/// The level a flyer must be above to be in this hex: its ground or roof, over trees the treetops (TW p.54).
pub fn top_of(info: &Hex) -> i64 {
    let ground = info.surface_level.unwrap_or(info.level);
    let wooded = WOODS_FEATURES.iter().find_map(|w| info.features.get(*w));
    match wooded {
        Some(p) if p.first().map(|s| s.as_str()) == Some(ULTRA_HEAVY_DENSITY) => ground + crate::los::ULTRA_HEAVY_HEIGHT,
        Some(_) => ground + crate::los::woods_height(info),
        None => ground,
    }
}

/// The lowest elevation that clears the whole map and every unit standing on it (`body` levels tall).
fn cruising_level(board: &Board, body: i64) -> i64 {
    board.hexes.values().map(|h| (top_of(h) + 1).max(h.surface_level.unwrap_or(h.level) + body)).max().unwrap_or(1).min(CEILING)
}

/// Puts every VTOL and WiGE of a new battle in the air, a VTOL at its cruising level. A battle taken up again keeps what it has.
pub fn ready(board: &Board, units: &mut [crate::mech_state::Mech]) {
    for m in units.iter_mut().filter(|m| m.shift.is_some()) {
        crate::airmech::ready(board, m);
    }
    let flies = |m: &crate::mech_state::Mech| m.infantry().is_some_and(|d| d.craft.is_some_and(|c| !c.water && c.at.is_none()));
    if !units.iter().any(|m| flies(m) || m.vehicle().is_some_and(|v| v.flight.is_some_and(|f| f.plan.is_none()))) {
        return;
    }
    let body = units.iter().filter(|m| m.vehicle().is_none()).map(|m| m.height_when(false).levels).max().unwrap_or(1);
    let level = cruising_level(board, body);
    for m in units {
        if flies(m) {
            let c = m.infantry_mut().unwrap().craft.as_mut().unwrap();
            (c.at, c.plan) = (Some(level), level);
            continue;
        }
        let entering = m.hex.is_none();
        let rotor = m.vehicle().is_some_and(|v| v.motive.rotor());
        let under = m.hex.as_deref().and_then(|h| board.hexes.get(h)).map_or(0, |h| h.surface_level.unwrap_or(h.level));
        if let Some(f) = m.vehicle_mut().and_then(|v| v.flight.as_mut()) {
            if f.plan.is_none() && !rotor {
                // the hex it comes onto the map by is the first of its five
                (f.plan, f.at, f.flown) = (Some(1), Some(under + 1), i64::from(entering));
            } else if f.plan.is_none() {
                (f.plan, f.at) = (Some(level), Some(level));
            }
        }
    }
}

/// How it moves now: level flight where it is, or from the ground a climb first, as high as half its Cruising MP takes it and no higher than it means to.
pub fn mover(f: &Flight, v: &VehicleData) -> Mover {
    if !v.motive.rotor() {
        return match f.at {
            Some(_) => Mover::Skimmer { climb: 0, need: if f.took_off { 0 } else { STAY_UP - f.flown }, legs: None },
            None if crawls(v) => Mover::Vehicle(Motive::Hover, v.chassis),
            None => Mover::Skimmer { climb: TAKE_OFF, need: 0, legs: None },
        };
    }
    let cruise = v.cruise_mp;
    if let Some(level) = f.change {
        return Mover::Flyer { level, climb: (level - f.at.unwrap_or(f.ground)).abs() }; // a person's choice
    }
    match f.at {
        Some(level) => Mover::Flyer { level, climb: 0 },
        None => {
            let climb = (f.plan.unwrap_or(f.ground + 1) - f.ground).clamp(1, (cruise / 2).max(1));
            Mover::Flyer { level: f.ground + climb, climb }
        }
    }
}

/// 1 MP into any hex it clears, forward or back (TW pp.49, 54).
pub fn step_cost(to: &Hex, level: i64) -> Option<i64> {
    if to.impassable || top_of(to) >= level { None } else { Some(1) }
}

/// A WiGE on the ground whose Flank speed no longer pays for a take-off: it has 1 Ground MP, as a hovercraft (TW p.55).
pub fn crawls(v: &VehicleData) -> bool {
    v.motive == Motive::Wige && v.airborne().is_none() && (v.cruise_mp * 3 + 1) / 2 < TAKE_OFF
}

/// A WiGE's step from hex to hex (TW pp.55-56): 1 MP over any ground and any drop, up one level at most, no woods but along a road, never backward.
/// (Holding its height over a drop for 2 MP a hex, and flying over buildings, are on the backlog.) `over_roofs`, HYBRID_BUILDINGS: a building one level up or
/// down is ground like any other, and it keeps its 1 level above it (the owner, 2026-12-23).
pub fn skim_cost(from: Option<&Hex>, to: &Hex, backward: bool, over_roofs: bool) -> Option<i64> {
    let level = |h: &Hex| h.surface_level.unwrap_or(h.level);
    let road = from.is_some_and(is_paved) && is_paved(to);
    let wooded = WOODS_FEATURES.iter().any(|w| to.features.has(w));
    if backward || to.impassable || (to.building && !over_roofs) || (wooded && !road) || from.is_some_and(|f| level(to) - level(f) > 1) {
        return None;
    }
    Some(1)
}

/// Where it may set down of its own accord: clear or paved ground or a roof, and on water a WiGE or a hull that floats (TW pp.54-55).
pub fn may_land_on(info: &Hex, motive: Motive, chassis: Chassis) -> bool {
    let floats = chassis.floats || motive == Motive::Wige;
    if info.depth.unwrap_or(0) >= 1 && !is_paved(info) {
        return floats;
    }
    // (shallows of Depth 0 are water too: clear ground to a hull that floats)
    is_paved(info) || !(info.features.has("rough") || BROKEN.iter().any(|f| info.features.has(f) && !(floats && *f == "water")))
}

/// Anything but clear ground, a road or a roof.
pub fn rough_or_broken(info: &Hex) -> bool {
    info.features.has("rough") || broken(info)
}

/// Ground that is neither clear, paved, rough nor a roof.
fn broken(info: &Hex) -> bool {
    BROKEN.iter().any(|f| info.features.has(f))
}
const BROKEN: [&str; 11] = ["woods", "jungle", "water", "rubble", "swamp", "mud", "ice", "snow", "sand", "magma", "hazardous_liquid"];

/// Does `u` take up elevation `level` in its hex?
fn in_the_way(b: &Battle, u: UnitId, level: i64) -> bool {
    let Some(h) = b.units[u].hex.as_deref().filter(|h| b.board.hexes.contains_key(*h)) else { return false };
    let base = b.level_at(u, h);
    (base..base + b.units[u].height().levels).contains(&level)
}

fn name(b: &Battle, u: UnitId) -> String {
    b.units[u].side_name.clone().unwrap_or_default()
}

fn flight(b: &mut Battle, u: UnitId) -> &mut Flight {
    b.units[u].vehicle_mut().and_then(|v| v.flight.as_mut()).expect("a VTOL")
}

/// It is about to move, `spent` MP in all this turn: from the ground it takes off first, and past its plain Flank speed the jet booster is on.
pub fn start_move(b: &mut Battle, u: UnitId, mode: &str, spent: i64) {
    crate::airmech::start_move(b, u, spent);
    let Some(v) = b.units[u].vehicle() else { return };
    let Some(f) = v.flight else { return };
    let plain = (crate::mech_state::compute_walk_mp(&b.units[u]) * 3 + 1) / 2;
    flight(b, u).boosting = f.jet_booster && spent > plain;
    let v = b.units[u].vehicle().unwrap();
    if let (Some(from), Some(level)) = (f.at, f.change.filter(|_| spent > 0)) {
        let nm = name(b, u);
        let f = flight(b, u);
        (f.at, f.change) = (Some(level), None);
        b.log(format!("  [Movement] {}: {} to elevation {} ({} MP; TW p.54).", nm, if level > from { "climbs" } else { "comes down" }, level, (level - from).abs()));
        return;
    }
    if f.at.is_some() || spent == 0 || mode == "Jump" {
        return;
    }
    let nm = name(b, u);
    if let Mover::Skimmer { climb, .. } = mover(&f, v) {
        flight(b, u).took_off = true;
        follow(b, u);
        b.log(format!("  [Movement] {}: takes off ({} MP; TW p.55).", nm, climb));
        return;
    }
    let Mover::Flyer { level, climb } = mover(&f, v) else { return };
    (flight(b, u).at, flight(b, u).change) = (Some(level), None);
    b.log(format!("  [Movement] {}: takes off and climbs to elevation {} ({} MP; TW p.54).", nm, level, climb));
}

/// The ground, roof or water under it.
fn under(b: &Battle, u: UnitId) -> i64 {
    b.units[u].hex.as_deref().and_then(|h| b.board.hexes.get(h)).map_or(0, |i| i.surface_level.unwrap_or(i.level))
}

/// A WiGE in the air keeps 1 level above whatever it is over (TW p.55).
fn follow(b: &mut Battle, u: UnitId) {
    if crate::airmech::aloft(&b.units[u]).is_some() {
        return crate::airmech::follow(b, u);
    }
    let level = under(b, u) + 1;
    flight(b, u).at = Some(level);
}

/// Its move is taken up again with `moved` hexes behind it (after a sideslip).
pub fn go_on(b: &mut Battle, u: UnitId, moved: i64) {
    crate::airmech::go_on(b, u, moved);
    if let Some(f) = b.units[u].vehicle_mut().and_then(|v| v.flight.as_mut()) {
        f.flown = moved;
    }
}

/// The end of its Movement Phase turn, moved or not: a WiGE in the air that entered fewer than five hexes, and did not take off this turn, lands, which
/// is a crash where it cannot (TW p.55).
pub fn end_move(b: &mut Battle, u: UnitId) {
    set_down(b, u);
    let Some(v) = b.units[u].vehicle().filter(|v| v.motive == Motive::Wige) else { return };
    if b.units[u].destroyed || b.units[u].hex.is_none() {
        return;
    }
    let (moved, chassis) = (b.units[u].move_fc, v.chassis);
    let (up, took_off) = (v.airborne().is_some(), v.flight.is_some_and(|f| f.took_off));
    let f = flight(b, u);
    (f.flown, f.took_off) = (0, false);
    if !up {
        return;
    }
    if b.units[u].move_mode == "Jump" {
        touch_down(b, u); // a jump ends on the ground (TO:AUE p.161)
        return;
    }
    follow(b, u);
    if moved >= STAY_UP || took_off {
        return;
    }
    let (nm, at) = (name(b, u), b.units[u].hex.clone().unwrap());
    if may_land_on(&b.board.hexes[&at], Motive::Wige, chassis) {
        b.log(format!("  [Movement] {} entered {} hex{} and LANDS at {} (fewer than five; TW p.55).", nm, moved, if moved == 1 { "" } else { "es" }, at));
        touch_down(b, u);
    } else {
        b.log(format!("  [Movement] {} entered {} hex{} and must land at {}, where it cannot (TW p.55).", nm, moved, if moved == 1 { "" } else { "es" }, at));
        crash(b, u, "front", moved);
    }
}

/// A person's VTOL that means to land does it where its move ends, if it still can (after a sideslip it may be elsewhere).
fn set_down(b: &mut Battle, u: UnitId) {
    if !crate::types_choice::person(b, u) || !crate::types_choice::lands(b, u) || b.is_destroyed(u) || b.units[u].airborne().is_none() {
        return;
    }
    let (Some(hex), nm) = (b.units[u].hex.clone(), name(b, u)) else { return };
    let (mode, spent) = (b.units[u].move_mode.clone(), b.units[u].mp_spent);
    match crate::types_choice::landing(b, u, &hex, if mode == "Stand Still" { "Walk" } else { &mode }, spent) {
        Ok(down) => {
            if mode == "Stand Still" {
                b.units[u].move_mode = "Walk".to_string();
            }
            b.units[u].mp_spent += down;
            b.log(format!("  [Movement] {} lands at {} ({} MP; TW p.54).", nm, hex, down));
            touch_down(b, u);
        }
        Err(why) => b.log(format!("  [Movement] {} does not land: {}.", nm, why)),
    }
}

/// Down on the ground where it is.
fn touch_down(b: &mut Battle, u: UnitId) {
    let ground = under(b, u);
    let f = flight(b, u);
    (f.at, f.ground) = (None, ground);
    crate::domino::fell_into_occupied(b, u, None);
}

fn lose(b: &mut Battle, u: UnitId, cause: &str) {
    b.units[u].destroyed = true;
    b.units[u].cause_of_death = Some(cause.into());
}

/// Engine Damage (TW p.197), or no MP left in the air: on the ground it is stuck there; over clear, paved or rough ground or a roof a Driving Skill Roll
/// at +4 sets it down for good; anything else is the end of it. A WiGE (p.199) with no MP left crashes; with a dead engine it rolls with no modifier of
/// its own, and over other ground, or when it fails, it crashes.
pub fn engine_damage(b: &mut Battle, u: UnitId) {
    let nm = name(b, u);
    let v = b.units[u].vehicle_mut().unwrap();
    v.motive_gone = true;
    v.cruise_mp = 0;
    if v.airborne().is_none() {
        b.log("        It is on the ground and cannot move for the rest of the battle (TW p.197).");
        return;
    }
    let Some(at) = b.units[u].hex.clone() else {
        lose(b, u, "Crashed");
        return;
    };
    let info = &b.board.hexes[&at];
    if b.units[u].vehicle().unwrap().motive == Motive::Wige {
        let moved = b.units[u].move_fc;
        let modifier = pr::preexisting_modifier(&b.units[u]) + pr::special_case_modifier(&b.units[u]);
        let hopeless = !b.units[u].vehicle().unwrap().engine_hit || (broken(info) && !is_paved(info));
        if !hopeless {
            pr::name_psr(b, u, &[]);
        }
        if !hopeless && b.with_piloting(u, |b| pr::roll_psrs(b, 1, modifier, &format!("{}: forced landing at {} (TW p.199)", nm, at))) {
            b.log(format!("    {} sets down at {} and cannot move for the rest of the battle (TW p.199).", nm, at));
            touch_down(b, u);
        } else {
            crash(b, u, "front", moved);
        }
        return;
    }
    if broken(info) && !is_paved(info) {
        lose(b, u, "Crashed");
        b.log(format!("    {} comes down over ground it cannot land on at {} - destroyed (TW p.197).", nm, at));
        return;
    }
    let modifier = pr::preexisting_modifier(&b.units[u]) + pr::special_case_modifier(&b.units[u]) + 4;
    pr::name_psr(b, u, &[("forced landing", 4)]);
    if b.with_piloting(u, |b| pr::roll_psrs(b, 1, modifier, &format!("{}: forced landing at {} (TW p.197)", nm, at))) {
        b.log(format!("    {} sets down at {} and cannot move for the rest of the battle (TW p.197).", nm, at));
        touch_down(b, u);
    } else {
        lose(b, u, "Crashed");
        b.log(format!("    {} fails its forced landing at {} - destroyed (TW p.197).", nm, at));
    }
}

/// Pilot Hit (TW p.197): +2 to every later Driving Skill Roll, and one at once or it drops an elevation. A second one kills the crew.
pub fn pilot_hit(b: &mut Battle, u: UnitId) {
    if b.units[u].vehicle().unwrap().driver_hit {
        b.log("        The pilot was already hit: the crew is killed (TW p.197).");
        crate::vehicle_crits::kill_crew(b, u);
        return;
    }
    b.units[u].vehicle_mut().unwrap().driver_hit = true;
    b.log("        +2 to every Driving Skill Roll from now on (TW p.197).");
    let Some(level) = b.units[u].airborne() else { return };
    let nm = name(b, u);
    let modifier = pr::preexisting_modifier(&b.units[u]) + pr::special_case_modifier(&b.units[u]);
    pr::name_psr(b, u, &[]);
    if b.with_piloting(u, |b| pr::roll_psrs(b, 1, modifier, &format!("{}: to hold its elevation with the pilot hit (TW p.197)", nm))) {
        return;
    }
    flight(b, u).at = Some(level - 1);
    b.log(format!("    {} drops to elevation {}.", nm, level - 1));
    let into = b.units[u].hex.as_deref().and_then(|h| b.board.hexes.get(h)).is_some_and(|i| top_of(i) >= level - 1);
    if into {
        let moved = b.units[u].move_fc;
        crash(b, u, "front", moved);
    }
}

/// It flies into the ground, trees or a wall in the hex it is now in (TW p.68): hexes moved x tons / 10 on the side that hit. Any structure damage blows it
/// up (p.198); if it lives and could have landed there, it has.
pub fn crash(b: &mut Battle, u: UnitId, side: &str, moved: i64) {
    let nm = name(b, u);
    let at = b.units[u].hex.clone().unwrap_or_default();
    let tons = b.units[u].mass.unwrap_or(0);
    let damage = (moved * tons + 9) / 10;
    b.log(format!("    {} CRASHES at {}: {} hexes x {} tons / 10 = {} damage to its {} (TW p.68).", nm, at, moved, tons, damage, side));
    let inside = |b: &Battle| b.units[u].locations.values().map(|l| l.structure.f()).sum::<f64>();
    let before = inside(b);
    let turn = b.units[u].turn_number;
    flight(b, u).crashed_turn = Some(turn);
    crate::vehicle_move::batter(b, u, damage, side, "Crash");
    if b.is_destroyed(u) {
        return;
    }
    if inside(b) < before && b.units[u].vehicle().unwrap().motive.rotor() {
        b.log(format!("    {} took structure damage in the crash and EXPLODES (TW p.198).", nm));
        crate::vehicle_crits::wreck(b, u, "Exploded in a Crash");
        return;
    }
    let (motive, chassis) = b.units[u].vehicle().map(|v| (v.motive, v.chassis)).unwrap();
    if may_land_on(&b.board.hexes[&at], motive, chassis) {
        b.log(format!("    {} is down in one piece at {} (TW p.68).", nm, at));
        touch_down(b, u);
        crate::carriers::crashed(b, u);
    } else {
        lose(b, u, "Crashed");
        b.log(format!("    {} cannot land in that ground - destroyed (TW p.68).", nm));
    }
}

/// `vehicle_move::sideslip` in the air: level, into whatever is at its elevation. Returns the hexes it slid and whether that ended its move.
pub fn sideslip(b: &mut Battle, u: UnitId, dir: i64, far: i64, moved: i64) -> (i64, bool) {
    let nm = name(b, u);
    let skims = !b.units[u].aloft();
    if skims {
        follow(b, u);
    }
    let mut level = b.units[u].airborne().expect("in the air");
    b.log(format!("    {} SIDESLIPS {} hex{} at elevation {} (TW p.67).", nm, far, if far == 1 { "" } else { "es" }, level));
    let mut slid = 0;
    while slid < far {
        let here = b.units[u].hex.clone().unwrap();
        let Some(next) = ma::neighbour(&here, dir).filter(|n| b.board.hexes.contains_key(n)) else {
            crate::vehicle_move::off_board(b, u);
            return (slid, true);
        };
        let info = &b.board.hexes[&next];
        let ground = info.surface_level.unwrap_or(info.level);
        // a WiGE rises one level with the ground by itself; woods and anything higher stop it (TW p.55)
        let hits = if skims { ground > level || (info.building && !b.units[u].indoors) || (top_of(info) > ground && !is_paved(info)) } else { top_of(info) >= level };
        if skims {
            level = ground + 1;
        }
        if hits && b.units[u].vehicle().is_none() {
            crate::airmech::hits_ground(b, u, dir, &next, moved + slid + 1);
            return (slid, true);
        }
        if hits {
            b.units[u].hex = Some(next);
            let side = crate::vehicle_move::struck_side(b, u, dir);
            crash(b, u, side, moved + slid + 1);
            return (slid + 1, true);
        }
        let met = crate::forces::standing(b).into_iter().find(|&o| o != u && !crate::carriers::attached(b, o) && b.units[o].hex.as_deref() == Some(next.as_str()) && in_the_way(b, o, level));
        if let Some(other) = met {
            if crate::vehicle_move::collide(b, u, other, moved + slid) {
                return (slid + i64::from(b.units[u].hex.as_deref() == Some(next.as_str())), true);
            }
            if b.is_destroyed(u) {
                return (slid, true);
            }
        }
        b.units[u].hex = Some(next.clone());
        if skims {
            follow(b, u);
        }
        slid += 1;
        b.log(format!("    {} slips into {}.", nm, next));
    }
    (slid, false)
}
