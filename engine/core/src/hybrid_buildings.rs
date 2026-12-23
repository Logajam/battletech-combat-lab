//! BUILDINGS FOR EVERY UNIT, a house rule, switch HYBRID_BUILDINGS, off by default (the owner, 2026-12-22: "Core/TW hybrid in the house rule section.
//! Turning on one turns off the other."). Everything of CORE_BUILDINGS (buildings.rs) holds: the classes, the Threshold and the Destroy Check, a
//! 'Mech's way in. This file is what the other units add, from Total Warfare and the owner's notes of 2026-12-23
//! (INTEGRATION__BUILDINGS_PLAN.md Sections 5 to 7): ground vehicles force their way in as far as their weight class goes; infantry and ProtoMechs walk
//! in and take a FLOOR (`Mech::floor`, 0 the ground); infantry inside is shot at like any unit, at +2, and the walls keep a share of the damage out.
//!
//! WHERE A UNIT IS. A building's inside stays one place ("0810i"). A floor is a height in it: `los::Rides::Floor`, so whatever asks for a unit's level
//! (sight, stacking, falls) knows about floors already.
use crate::battle::{Battle, UnitId};
use crate::buildings::{self, Class};
use crate::hex_geometry::{ground_label, inside_label, is_inside_label};
use crate::infantry;
use crate::mech_state::*;
use crate::piloting_rolls as pr;

/// The most levels a shot may go up or down within one building (TW p.175: no sight past two floors between).
pub const FLOORS_SEEN: i64 = 3;

/// Hands the switch to every unit of a new battle.
pub fn ready(cfg: &crate::config::Config, units: &mut [Mech]) {
    let on = cfg.has("HYBRID_BUILDINGS") && cfg.b("HYBRID_BUILDINGS");
    for m in units {
        m.indoors = on;
    }
}

/// Is the house rule on in this battle, on a map with buildings?
#[inline]
pub fn on(b: &Battle) -> bool {
    b.board.interiors && b.units.first().is_some_and(|m| m.indoors)
}

/// Infantry and ProtoMechs: no roll at the door, and floors.
pub fn climbs(m: &Mech) -> bool {
    m.indoors && (m.infantry().is_some_and(|d| d.craft.is_none()) || m.proto().is_some())
}

/// Does this unit, no 'Mech on its legs, go into buildings? Tracks, wheels and hovercraft (TW p.167: no rotor craft, WiGEs or ships), infantry on the
/// ground and ProtoMechs. NOT BUILT: large support vehicles, trains, QuadVees on their tracks (a QuadVee can walk in).
pub fn goes_in(m: &Mech) -> bool {
    use crate::unit_kind::Motive;
    m.indoors && (climbs(m) || m.vehicle().is_some_and(|v| matches!(v.motive, Motive::Tracked | Motive::Wheeled | Motive::Hover) && !v.large_support()))
}

/// MP for the door and for each floor: a mechanized platoon and a ProtoMech pay double (TW pp.168-169).
pub fn floor_mp(m: &Mech) -> i64 {
    if m.proto().is_some() || m.infantry().is_some_and(|d| d.mechanized.is_some()) { 2 } else { 1 }
}

/// The MP down to the ground floor, where every way out is, for a unit that stands on an upper one.
pub fn way_down(m: &Mech) -> i64 {
    if m.floor > 0 && climbs(m) && m.hex.as_deref().is_some_and(is_inside_label) { m.floor * floor_mp(m) } else { 0 }
}

/// What the unit's height is counted from: its floor, for whoever has one.
pub fn rides(m: &Mech, plain: crate::los::Rides) -> crate::los::Rides {
    if !climbs(m) {
        return plain;
    }
    let inside = m.hex.as_deref().is_some_and(is_inside_label);
    if inside {
        crate::los::Rides::Floor(m.floor)
    } else if m.infantry().is_some() {
        crate::los::Rides::Floor(0)
    } else {
        plain
    }
}

/// Is `u` infantry inside a building?
pub fn sheltered(b: &Battle, u: UnitId) -> bool {
    on(b) && b.units[u].infantry().is_some() && b.units[u].hex.as_deref().is_some_and(is_inside_label) && !crate::carriers::attached(b, u)
}

/// Are they in the same hex of the map, one on the roof and one inside included?
pub fn same_hex(b: &Battle, u: UnitId, v: UnitId) -> bool {
    match (&b.units[u].hex, &b.units[v].hex) {
        (Some(x), Some(y)) => x == y || on(b) && ground_label(x) == ground_label(y),
        _ => false,
    }
}

/// Do they stand on the same floor, or a tall one beside a low one (a 'Mech reaches two floors)?
pub fn level_with(b: &Battle, u: UnitId, v: UnitId) -> bool {
    let span = |x: UnitId| {
        let l = b.level_at(x, b.units[x].hex.as_deref().unwrap());
        (l, l + b.units[x].height().levels.max(1))
    };
    !on(b) || b.units[u].hex.is_none() || b.units[v].hex.is_none() || { let (x, y) = (span(u), span(v)); x.0 < y.1 && y.0 < x.1 }
}

/// "non infantry units can not shoot into their own hexes, and I'm not going to make an exception" (the owner, 2026-12-23): the roof and every floor of
/// a building are one hex for this.
pub fn own_hex(b: &Battle, attacker: UnitId, target: UnitId) -> bool {
    b.units[attacker].infantry().is_none() && same_hex(b, attacker, target)
}

/// May `attacker` strike or kick at `target`? Not at infantry inside a building from out of it (TW p.171).
pub fn out_of_reach(b: &Battle, attacker: UnitId, target: UnitId) -> bool {
    sheltered(b, target) && b.units[attacker].hex != b.units[target].hex
}

// ---- what the walls keep out -----------------------------------------------------------------------------------------

/// The part of an attack's damage that reaches infantry in a building of this Total Warfare type (1 light to 4 hardened): shot at from outside (TW
/// p.172), or from inside the same building (p.175).
pub fn share_of(kind: i64, from_inside: bool) -> f64 {
    let k = (kind.clamp(1, 4) - 1) as usize;
    if from_inside { [1.0, 1.0, 0.75, 0.5][k] } else { [0.75, 0.5, 0.25, 0.0][k] }
}

/// One attack on infantry inside a building, while it is resolved: what reaches a squad of battle armor is added up here and dealt out at its end.
#[derive(Clone, Copy, Debug)]
pub struct Walls {
    pub target: UnitId,
    pub share: f64,
    pub from_inside: bool,
    /// battle armor: the attack's damage so far, before the share
    pub sum: i64,
    pub kind: DamageType,
}

/// The walls between them, for an attack with this weapon class ("burst fire" by its dice): None when nothing is in the way.
pub fn walls(b: &Battle, attacker: UnitId, target: UnitId) -> Option<(f64, bool)> {
    if !sheltered(b, target) {
        return None;
    }
    let from_inside = b.units[attacker].hex == b.units[target].hex;
    let kind = buildings::at(&b.board, b.units[target].hex.as_deref()?)?.kind;
    Some((share_of(kind, from_inside), from_inside))
}

/// Points through the walls, halves rounded up (TW p.172).
pub fn through(damage: f64, share: f64) -> i64 {
    (damage * share + 0.5).floor() as i64
}

/// An attack on `target` begins.
/// (`area`: a blast fills the room, "Give it all to them.  But not doubled.", the owner, 2026-12-23)
pub fn attack_begins(b: &mut Battle, attacker: UnitId, target: UnitId, area: bool) {
    if area {
        b.buildings.walls = None;
        return;
    }
    b.buildings.walls = walls(b, attacker, target).map(|(share, from_inside)| Walls { target, share, from_inside, sum: 0, kind: DamageType::Ballistic });
    if let Some(w) = b.buildings.walls {
        let nm = b.units[target].name_of();
        b.log(format!("    {} is inside a building: {:.0}% of the damage gets through (TW p.{}).", nm, w.share * 100.0, if w.from_inside { 175 } else { 172 }));
    }
}

/// The walls round `u` in the attack being resolved.
pub fn between(b: &Battle, u: UnitId) -> Option<Walls> {
    b.buildings.walls.filter(|w| w.target == u)
}

/// A hit on battle armor behind walls is only added up. True: that was all.
pub fn held_up(b: &mut Battle, u: UnitId, damage: i64, kind: DamageType) -> bool {
    match &mut b.buildings.walls {
        Some(w) if w.target == u => {
            w.sum += damage;
            w.kind = kind;
            true
        }
        _ => false,
    }
}

/// The attack is over: what got through strikes a squad in groups of 5, each on another trooper (TW p.172).
pub fn attack_ends(b: &mut Battle) {
    let Some(w) = b.buildings.walls.take() else { return };
    if w.sum == 0 || b.is_destroyed(w.target) {
        return;
    }
    let got = through(w.sum as f64, w.share);
    b.log(format!("      {} damage in all, {} through the walls.", w.sum, got));
    for g in crate::movement_attacks::groupings(got) {
        crate::infantry_fire::struck(b, w.target, g, w.kind, "", false);
    }
}

// ---- moving ----------------------------------------------------------------------------------------------------------

/// `buildings::stepped` for a unit that is no 'Mech on its legs.
pub fn stepped(b: &mut Battle, mover: UnitId, label: &str, facing: &str) -> Option<&'static str> {
    let bl = buildings::at(&b.board, label)?;
    let nm = b.units[mover].name_of();
    let ground = ground_label(label).to_string();
    // a WiGE passing over counts as a light unit (the owner, 2026-12-23): only a civilian building cannot bear that
    if b.units[mover].height().rides == crate::los::Rides::Skim && bl.class == Class::Civilian {
        b.log(format!("    [Building] {} passes over the civilian building in {}: it does not bear even a light unit.", nm, ground));
        buildings::collapse(b, label);
        return None;
    }
    if b.units[mover].vehicle().is_none() || b.units[mover].airborne().is_some() || !is_inside_label(label) {
        return None;
    }
    let (was, was_facing) = (b.units[mover].hex.clone(), b.units[mover].facing.clone());
    b.units[mover].hex = Some(label.to_string());
    b.units[mover].facing = facing.to_string();
    let mut down = false;
    if bl.class == Class::Civilian {
        b.log(format!("    [Building] {} drives into the civilian building in {} (p.132).", nm, ground));
        buildings::collapse(b, label);
    } else {
        let base = pr::preexisting_modifier(&b.units[mover]) + pr::special_case_modifier(&b.units[mover]);
        let got_in = if b.buildings.on_purpose == Some(mover) {
            b.log(format!("    [Building] {} means to bring the {} in {} down: it fails on purpose (p.132).", nm, bl.text(), ground));
            false
        } else {
            pr::name_psr(b, mover, &[("forced entry into a building", buildings::ENTRY_PSR)]);
            b.with_piloting(mover, |b| pr::roll_psrs(b, 1, base + buildings::ENTRY_PSR, &format!("[Movement] {}: driving into the {} in {}", nm, bl.text(), ground)))
        };
        b.ev("BUILDING_FORCED").unit(mover).what(&ground).sub("forced").ok(got_in).emit(b);
        if !got_in {
            crate::vehicle_crits::motive_roll_with(b, mover, &[], "driving into a building, TW p.168");
            if !b.is_destroyed(mover) && buildings::destroy_check(b, label, 0, &format!("{}'s forced entry failed", nm)) {
                buildings::collapse(b, label);
                down = true;
            }
        }
    }
    let m = &b.units[mover];
    let stop = if m.destroyed {
        Some("destroyed")
    } else if m.vehicle().is_some_and(|v| v.motive_gone) {
        Some("immobilized driving into a building")
    } else if down {
        Some("stopped by a collapsing building")
    } else {
        None
    };
    if stop.is_none() {
        b.units[mover].hex = was;
        b.units[mover].facing = was_facing;
    }
    stop
}

/// What a bot counts for a door it has to break down, in points of damage: about 1 roll in 4 fails, and then come motive damage and a Destroy Check. A
/// rough figure of ours, no rule: it keeps a vehicle out of buildings it has no use for.
const DOOR_HAZARD: f64 = 3.0;

pub fn door_hazard(to: &crate::board_parser::Hex) -> f64 {
    if to.interior && to.bld.is_some_and(|bl| bl.class != Class::Civilian) { DOOR_HAZARD } else { 0.0 }
}

/// Where a bot's unit does not go: the civilian buildings its own infantry is in, which come down on them at a touch. A person may.
pub fn own_men_inside(b: &Battle, unit: UnitId) -> Vec<(i64, i64)> {
    let m = &b.units[unit];
    if !on(b) || climbs(m) || m.side_name.as_deref().is_some_and(|n| b.player.is_player(n)) {
        return Vec::new();
    }
    (0..b.units.len())
        .filter(|&u| u != unit && b.units[u].team == m.team && !b.units[u].destroyed && sheltered(b, u))
        .filter_map(|u| b.units[u].hex.clone())
        .filter(|l| buildings::at(&b.board, l).is_some_and(|bl| bl.class == Class::Civilian))
        .flat_map(|l| [ground_label(&l).to_string(), l])
        .filter_map(|l| crate::hex_geometry::parse_hex_label(&l).ok())
        .collect()
}

/// A vehicle that skids or slips at a building is thrown into it as a 'Mech pushed at one is (Core pp.131, 133), and stops there. False: there is none in
/// its way, or the wall holds, and TW's higher ground is what it meets (p.63).
pub fn slides_in(b: &mut Battle, u: UnitId, here: &str, dir: i64) -> bool {
    use crate::movement_attacks as ma;
    let Some(next) = ma::neighbour(here, dir) else { return false };
    let level = |b: &Battle, l: &str| b.board.hexes.get(l).map(|h| h.surface_level.unwrap_or(h.level));
    let (from, to) = (level(b, here), level(b, &inside_label(&next)));
    if !on(b) || !goes_in(&b.units[u]) || b.board.hexes[here].building || to.is_none() || to > from {
        return false;
    }
    let ("moved", Some(label), _) = ma::displacement_of(b, u, here, dir) else { return false };
    let nm = b.units[u].name_of();
    b.log(format!("    {} slides into the building in {}.", nm, ground_label(&label)));
    b.units[u].hex = Some(label.clone());
    crate::hazards::enter_hex(b, u, &label, false, Some(&format!("slid into {}", label)), false);
    if !b.is_destroyed(u) && crate::domino::occupant(b, b.units[u].hex.clone().as_deref().unwrap(), &[u]).is_some() {
        crate::domino::fell_into_occupied(b, u, Some(dir));
    }
    true
}

/// Infantry or a ProtoMech has come to `label` other than by walking there (thrown, landed, set down): on the ground floor.
pub fn set_down(b: &mut Battle, u: UnitId) {
    b.units[u].floor = 0;
}

/// Does `u` fit on floor `f` of the building it is in (`f` = its levels: on the roof)?
fn room_on(b: &mut Battle, u: UnitId, f: i64, levels: i64) -> bool {
    let (hex, floor) = (b.units[u].hex.clone().unwrap(), b.units[u].floor);
    let label = if f == levels { ground_label(&hex).to_string() } else { inside_label(ground_label(&hex)) };
    b.units[u].hex = Some(label.clone());
    b.units[u].floor = if f == levels { 0 } else { f };
    let ok = crate::hex_share::has_room(b, u, &label);
    b.units[u].hex = Some(hex);
    b.units[u].floor = floor;
    ok
}

/// How a floor looks to a bot: the enemies its weapons reach from there, then out of a 'Mech's reach (it stomps on the ground floor only).
fn worth_of(b: &mut Battle, u: UnitId, f: i64, levels: i64) -> f64 {
    let (hex, floor) = (b.units[u].hex.clone().unwrap(), b.units[u].floor);
    b.units[u].hex = Some(if f == levels { ground_label(&hex).to_string() } else { inside_label(ground_label(&hex)) });
    b.units[u].floor = if f == levels { 0 } else { f };
    let here = crate::forces::hex_xy(b, u).unwrap();
    let height = crate::attack_resolution::los_height(&b.units[u]);
    let reach = b.units[u].items.iter().filter_map(|i| i.weapon_range.as_ref()).map(|r| r.long).max().unwrap_or(0);
    let mut sum = 0.0;
    for e in crate::forces::enemies_of(b, u) {
        let Some(there) = crate::forces::hex_xy(b, e) else { continue };
        let far = crate::los::hex_distance(here, there);
        let seen = crate::los::trace_los_path(here, there, &b.board, height, crate::attack_resolution::los_height(&b.units[e])).is_ok_and(|t| t.result.los);
        sum += if !seen { 0.0 } else if far <= reach { 1.0 } else { 0.1 };
        if far <= 3 && b.units[e].class() == crate::hex_share::Class::Mech && f == 0 {
            sum -= 0.5;
        }
    }
    b.units[u].hex = Some(hex);
    b.units[u].floor = floor;
    if f == levels { sum - 1.5 } else { sum } // no walls round it on the roof
}

/// The floors a move that ends at `to` in `mode` for `spent` MP leaves `u` to choose from: (the one it stands on then, each it can reach with the MP that takes;
/// the building's levels = its roof). None: no building there, or it has no choice (TW pp.168-169).
pub fn floors(b: &Battle, u: UnitId, to: &str, mode: &str, spent: i64) -> Option<(i64, Vec<(i64, i64)>)> {
    let m = &b.units[u];
    if !on(b) || !climbs(m) || m.hex.is_none() || crate::carriers::attached(b, u) || crate::carriers::aboard(b, u) {
        return None;
    }
    let bl = buildings::at(&b.board, to).filter(|bl| !bl.wall)?;
    let (inside, stays) = (is_inside_label(to), m.hex.as_deref() == Some(to));
    if mode == "Jump" && inside && !stays {
        let from = m.hex.clone().unwrap();
        let v: Vec<(i64, i64)> = floors_in_sight(b, u, &from, to, m.base_jump_mp).into_iter().map(|f| (f, 0)).collect();
        return v.first().map(|f| f.0).map(|f| (f, v));
    }
    if infantry::moves_or_fires(m) || m.infantry().is_some() && infantry::serves_pieces(m) || crate::anti_mech::thrown_now(m) {
        return None;
    }
    let now = if !inside { bl.levels } else if stays { m.floor } else { 0 };
    let top = if bl.class == Class::Civilian || m.proto().is_some() { bl.levels - 1 } else { bl.levels };
    let (per, left) = (floor_mp(m), if mode == "Jump" { 0 } else { compute_walk_mp(m) - spent });
    Some((now, (0..=top.max(now)).map(|f| (f, (f - now).abs() * per)).filter(|x| x.0 == now || x.1 <= left).collect()))
}

/// The end of a move of infantry or a ProtoMech: what MP it has left take it up or down in the building it is in (TW p.169; the owner, 2026-12-22: "Add
/// floors, use the VTOL up down arrows"). `came`: it entered the building in this move. A person's goes where the arrows say (`types_choice`), a bot's where it
/// sees the most.
pub fn climb(b: &mut Battle, u: UnitId, came: bool) {
    if !on(b) || !climbs(&b.units[u]) || b.is_destroyed(u) || crate::carriers::attached(b, u) || crate::carriers::aboard(b, u) {
        return;
    }
    let Some(hex) = b.units[u].hex.clone() else { return };
    let bl = buildings::at(&b.board, &hex).filter(|bl| !bl.wall);
    let inside = is_inside_label(&hex);
    if bl.is_none() || came && !(inside && b.units[u].move_mode == "Jump") || !inside {
        b.units[u].floor = 0;
    }
    let (Some(bl), false) = (bl, b.units[u].move_mode == "Jump") else { return };
    let (mode, spent) = (b.units[u].move_mode.clone(), b.units[u].mp_spent);
    let Some((now, list)) = floors(b, u, &hex, &mode, spent) else { return };
    let f = if crate::types_choice::person(b, u) {
        let want = crate::types_choice::floor(b, u).unwrap_or(now);
        if want != now && !(list.iter().any(|x| x.0 == want) && room_on(b, u, want, bl.levels)) {
            let line = format!("  [Movement] {} cannot get to {} of the {} in {}.", b.units[u].name_of(), floor_word(want, bl.levels), bl.text(), ground_label(&hex));
            b.log(line);
            return;
        }
        want
    } else {
        let mut best = (now, worth_of(b, u, now, bl.levels));
        for (f, _) in list.iter().filter(|x| x.0 != now) {
            let w = worth_of(b, u, *f, bl.levels) - 0.01 * (f - now).abs() as f64;
            if w > best.1 + 1e-9 && room_on(b, u, *f, bl.levels) {
                best = (*f, w);
            }
        }
        best.0
    };
    if f == now {
        return;
    }
    let mp = (f - now).abs() * floor_mp(&b.units[u]);
    let g = ground_label(&hex).to_string();
    b.units[u].hex = Some(if f == bl.levels { g.clone() } else { inside_label(&g) });
    b.units[u].floor = if f == bl.levels { 0 } else { f };
    b.units[u].mp_spent += mp;
    if b.units[u].move_mode == "Stand Still" {
        b.units[u].move_mode = "Walk".into();
    }
    let nm = b.units[u].name_of();
    b.log(format!("  [Movement] {} goes {} to {} of the {} in {} ({} MP; TW p.169).", nm, if f > now { "up" } else { "down" }, floor_word(f, bl.levels), bl.text(), g, mp));
}

fn floor_word(f: i64, levels: i64) -> String {
    if f == levels { "the roof".to_string() } else { format!("floor {}", f) }
}

/// What the page's arrows need to offer floors before a destination is chosen: the MP a floor takes, the MP there are, and for every building it could end in
/// the floors open to it (`floors`): walked into or stood in `at`, jumped into `jump`.
pub fn on_offer(b: &Battle, u: UnitId) -> serde_json::Value {
    use serde_json::json;
    let m = &b.units[u];
    let (Some(hex), true, true) = (m.hex.as_deref(), on(b), climbs(m)) else { return serde_json::Value::Null };
    let (walk, reach) = (compute_walk_mp(m), crate::mech_state::compute_running_mp(m).max(m.base_jump_mp));
    let here = crate::forces::hex_xy(b, u);
    let (mut at, mut jump) = (serde_json::Map::new(), serde_json::Map::new());
    for (label, h) in b.board.hexes.iter().filter(|(_, h)| h.bld.is_some()) {
        let xy = crate::hex_geometry::parse_hex_label(label).ok();
        if here.zip(xy).is_none_or(|(p, q)| crate::los::hex_distance(p, q) > reach) {
            continue;
        }
        let _ = h;
        if let Some((now, list)) = floors(b, u, label, "Walk", 0) {
            let top = list.iter().map(|x| x.0).max().unwrap_or(now);
            at.insert(label.clone(), json!([now, top.max(now)]));
        }
        if m.base_jump_mp > 0 && is_inside_label(label) && label != hex {
            if let Some((_, list)) = floors(b, u, label, "Jump", 0) {
                jump.insert(label.clone(), json!(list.iter().map(|x| x.0).collect::<Vec<_>>()));
            }
        }
    }
    if at.is_empty() && jump.is_empty() {
        return serde_json::Value::Null;
    }
    json!({"per": floor_mp(m), "walk": walk, "at": at, "jump": jump})
}

// ---- jumping in ------------------------------------------------------------------------------------------------------

/// The highest floor above the ground `u` can jump to in the building at `label` from where it stands, by its Jumping MP alone (TW p.168).
pub fn jump_floor(b: &Battle, u: UnitId, start: i64, label: &str, jump_mp: i64) -> Option<i64> {
    let bl = buildings::at(&b.board, label).filter(|bl| !bl.wall && bl.class != Class::CastleBrian)?;
    let ground = b.board.hexes.get(&inside_label(ground_label(label)))?.level;
    let top = (bl.levels - 1).min(start + jump_mp - ground);
    (b.units[u].infantry().is_some() && climbs(&b.units[u]) && top >= 1).then_some(top)
}

/// The floors `u` can jump to there and sees from where it stands.
fn floors_in_sight(b: &Battle, u: UnitId, from: &str, label: &str, jump_mp: i64) -> Vec<i64> {
    let start = b.level_at(u, from);
    let Some(top) = jump_floor(b, u, start, label, jump_mp) else { return Vec::new() };
    let xy = |l: &str| crate::hex_geometry::parse_hex_label(l).unwrap();
    let seen = |f: i64| {
        let spot = crate::los::Height { rides: crate::los::Rides::Floor(f), ..b.units[u].height() };
        crate::los::trace_los_path(xy(from), xy(label), &b.board, b.units[u].height(), spot).is_ok_and(|t| t.result.los)
    };
    (1..=top).filter(|f| seen(*f)).collect()
}

/// The places inside buildings a jump of `u` can end in, with the hexes jumped.
pub fn jump_ins(b: &Battle, u: UnitId, start: (i64, i64), jump_mp: i64) -> Vec<((i64, i64), i64)> {
    let from = crate::hex_geometry::hex_label(start.0, start.1).unwrap();
    if !on(b) || b.units[u].infantry().is_none() || !climbs(&b.units[u]) || is_inside_label(&from) {
        return Vec::new();
    }
    let mut v = Vec::new();
    for (label, h) in b.board.hexes.iter().filter(|(_, h)| h.interior && h.bld.is_some()) {
        let to = crate::hex_geometry::parse_hex_label(label).unwrap();
        let far = crate::los::hex_distance(start, to);
        if far >= 1 && far <= jump_mp && !h.impassable && !floors_in_sight(b, u, &from, label, jump_mp).is_empty() {
            v.push((to, far));
        }
    }
    v
}

/// The Target Number of the roll for jumping in, and the hit when it fails (TW p.168).
fn jump_in_roll(b: &Battle, u: UnitId, kind: i64) -> (i64, i64) {
    let k = (kind.clamp(1, 4) - 1) as usize;
    (infantry::anti_mech_skill(&b.units[u]) + [0, 1, 2, 5][k], [2, 3, 4, 5][k])
}

/// What that roll costs on average, for the bots.
pub fn jump_in_hazard(b: &Battle, u: UnitId, to: (i64, i64)) -> f64 {
    let Some(bl) = b.board.info_xy(to.0, to.1).and_then(|h| h.bld) else { return 0.0 };
    let (tn, hurt) = jump_in_roll(b, u, bl.kind);
    let miss = if tn > 12 { 1.0 } else { 1.0 - crate::combat::hit_probability(tn) };
    let each = if b.units[u].is_platoon() { crate::unit_kind::life(&b.units[u]) / infantry::alive(&b.units[u]).max(1) as f64 } else { 1.0 };
    miss * hurt as f64 * each
}

/// It has jumped into the building at its hex from `from`: the best floor it saw, and an Anti-'Mech Skill roll by the building's type; failed, one hit of 2
/// to 5 (TW p.168).
pub fn jumped_in(b: &mut Battle, u: UnitId, from: &str) {
    let hex = b.units[u].hex.clone().unwrap();
    let Some(bl) = buildings::at(&b.board, &hex) else { return };
    let jump = b.units[u].base_jump_mp;
    b.units[u].hex = Some(from.to_string());
    let floors = floors_in_sight(b, u, from, &hex, jump);
    let chosen = self::floors(b, u, &hex, "Jump", 0);
    b.units[u].hex = Some(hex.clone());
    let mut best: Option<(i64, f64)> = None;
    for f in floors {
        let w = worth_of(b, u, f, bl.levels);
        if best.is_none_or(|x| w > x.1) && room_on(b, u, f, bl.levels) {
            best = Some((f, w));
        }
    }
    let mut f = best.map_or(1.min(bl.levels - 1), |x| x.0);
    if let (true, Some((low, open))) = (crate::types_choice::person(b, u), chosen) {
        // a person's: where the arrows say, else the lowest it saw
        f = crate::types_choice::floor(b, u).filter(|w| open.iter().any(|x| x.0 == *w)).unwrap_or(low);
    }
    b.units[u].floor = f;
    let (tn, hurt) = jump_in_roll(b, u, bl.kind);
    let roll = b.roll_2d6();
    let nm = b.units[u].name_of();
    b.log(format!("    [Building] {} jumps in at floor {} of the {} in {}: needs {}, rolled {} (Anti-'Mech Skill, TW p.168).", nm, f, bl.text(), ground_label(&hex), tn, roll));
    if roll < tn {
        b.log(format!("      It hits the wall: one hit of {}.", hurt));
        if b.units[u].is_platoon() {
            infantry::lose(b, u, hurt, DamageType::Impact);
        } else {
            crate::infantry_fire::struck(b, u, hurt, DamageType::Impact, "", false);
        }
    }
}

// ---- blasts, fire ----------------------------------------------------------------------------------------------------

/// The part of a blast that burst on floor `at` that reaches `u` on its own floor: all of it there, half a floor up or down (TW p.173).
pub fn blast_share(b: &Battle, u: UnitId, at: i64, amount: i64) -> i64 {
    let feet = b.units[u].floor;
    let head = feet + b.units[u].height().levels.max(1) - 1;
    match (feet - at).max(at - head).max(0) {
        0 => amount,
        1 => (amount + 1) / 2,
        _ => 0,
    }
}

/// Infantry that ends its Movement Phase in a burning building is destroyed unless it rolls 8 or more (TO:AR p.43; the owner, 2026-12-23: "follow normal
/// rules for being in a hex thats on fire").
pub fn in_the_fire(b: &mut Battle, u: UnitId) {
    if !on(b) || b.units[u].infantry().is_none() || b.is_destroyed(u) || crate::carriers::attached(b, u) || crate::carriers::aboard(b, u) {
        return;
    }
    let Some(hex) = b.units[u].hex.clone() else { return };
    if buildings::at(&b.board, &hex).is_none() || !b.fires.contains(ground_label(&hex)) || b.units[u].infantry().unwrap().fireproof {
        return;
    }
    let roll = b.roll_2d6();
    let nm = b.units[u].name_of();
    b.log(format!("    [Building] {} is in the burning building in {}: needs 8, rolled {} (TO:AR p.43).", nm, ground_label(&hex), roll));
    if roll < 8 {
        wipe(b, u, "Burned in a building");
    }
}

/// The whole unit is lost.
pub fn wipe(b: &mut Battle, u: UnitId, cause: &str) {
    let nm = b.units[u].name_of();
    b.log(format!("    {} is destroyed.", nm));
    b.units[u].destroyed = true;
    b.units[u].cause_of_death = Some(cause.into());
}

// ---- coming down -----------------------------------------------------------------------------------------------------

/// The building has come down round `u`, infantry on floor `floor` of `levels`: Core's damage for each level above it, a trooper a point, and the fall from
/// its floor (the owner, 2026-12-23: "Core's amount for each level above their floor, + a fall."). A civilian building kills a platoon, and hurts
/// battle armor by 5 a level if it is four levels high or more (Core p.146).
pub fn buried(b: &mut Battle, u: UnitId, class: Class, levels: i64, floor: i64) {
    let above = (levels - floor - 1).max(0);
    let nm = b.units[u].name_of();
    let platoon = b.units[u].is_platoon();
    if class == Class::Civilian && platoon {
        b.log(format!("      {} is inside a civilian building as it falls (Core p.146).", nm));
        return wipe(b, u, "Buried in a building");
    }
    let each = if class == Class::Civilian { if levels >= buildings::CIVILIAN_RUBBLE_LEVELS { 5 } else { 0 } } else { class.threshold() / 2 };
    let damage = each * above;
    b.log(format!("      {} is on floor {}, under {} level{}: {} damage ({} a level).", nm, floor, above, if above == 1 { "" } else { "s" }, damage, each));
    if damage > 0 && platoon {
        infantry::lose(b, u, damage, DamageType::Impact);
    } else if damage > 0 {
        crate::infantry_fire::new_attack(b, u);
        for g in crate::movement_attacks::groupings(damage) {
            crate::infantry_fire::struck(b, u, g, DamageType::Impact, "", false);
        }
    }
    if !b.is_destroyed(u) && class != Class::Civilian {
        crate::infantry_fire::drop_down(b, u, floor);
    }
}
