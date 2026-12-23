//! Submarines under water (TW pp.56, 99, 102, 108-109, 138, 198). A boat's depth is counted in levels from the surface: 0 is afloat, and at the depth of
//! its hex it rests on the bottom, where it can neither move nor turn. It changes depth first, 1 MP a level, and then moves level, which is a legal
//! move every time but not every legal move (the arrows of the page will give a person the others).

use crate::battle::{Battle, UnitId};
use crate::board_parser::{Board, Hex};
use crate::equipment::ItemId;
use crate::mech_state::Mech;
use crate::terrain_rules::Mover;
use crate::unit_kind::VehicleData;

/// Where a submarine is, and where its next move takes it, in levels under the surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dive {
    pub at: i64,
    pub plan: i64,
}

/// How it moves: a change of depth first when it means to make one.
pub fn mover(d: Dive, v: &VehicleData) -> Mover {
    if d == Dive::default() { Mover::Vehicle(v.motive, v.chassis) } else { Mover::Diver { depth: d.plan, climb: (d.plan - d.at).abs() } }
}

/// 1 MP into any hex deep enough to keep it off the bottom, forward or back (TW pp.49, 56).
pub fn step_cost(from: Option<&Hex>, to: &Hex, depth: i64) -> Option<i64> {
    let clear = |h: &Hex| h.depth.unwrap_or(0) > depth;
    if to.impassable || !clear(to) || from.is_some_and(|f| f.depth.unwrap_or(0) >= 1 && !clear(f)) { None } else { Some(1) }
}

/// Is all of it under water?
pub fn sunk(m: &Mech) -> bool {
    m.vehicle().is_some_and(|v| v.dive.is_some_and(|d| d.at > 0)) || m.infantry().is_some_and(|d| d.craft.is_some_and(|c| c.depth().is_some_and(|x| x > 0)))
}

/// Is `u` a ship or a boat, afloat or under water, or a 'Mech standing wholly under water? One of these can see another through the surface.
fn in_the_water(b: &Battle, u: UnitId) -> bool {
    matches!(crate::water::fire_state(b, u), crate::water::AFLOAT | crate::water::SUBMERGED)
}

/// Hexes a boat one level down could reach from `start`: how much room it has there.
fn room(board: &Board, start: &str, depth: i64) -> usize {
    let deep = |l: &str| board.hexes.get(l).is_some_and(|h| h.depth.unwrap_or(0) > depth && !h.impassable);
    if !deep(start) {
        return 0;
    }
    let mut seen = std::collections::BTreeSet::from([start.to_string()]);
    let mut todo = vec![start.to_string()];
    while let Some(h) = todo.pop() {
        for n in (0..6).filter_map(|d| crate::movement_attacks::neighbour(&h, d)) {
            if deep(&n) && seen.insert(n.clone()) {
                todo.push(n);
            }
        }
    }
    seen.len()
}

/// Open water it needs around it before it goes down.
const ROOM: usize = 12;

/// Is an enemy of `u` in the water?
pub fn prey(b: &mut Battle, u: UnitId) -> bool {
    crate::forces::enemies_of(b, u).into_iter().any(|e| b.units[e].hex.is_some() && in_the_water(b, e))
}

/// STUB for every bot: at what depth does it mean to be? One level down when there is room to move there, it has something that works under water, and an
/// enemy is in the water; otherwise on the surface, from where all its weapons bear. (A person's: `types_choice`.)
pub fn stub_depth(b: &mut Battle, u: UnitId) -> i64 {
    let Some(hex) = b.units[u].hex.clone() else { return 0 };
    let armed = crate::damage_resolution::get_weapons(&b.units[u]).into_iter().any(|w| crate::weapon_rules::is_torpedo(&b.units[u], w) || range(&b.units[u], w).is_some()) || b.units[u].is_platoon();
    i64::from(armed && prey(b, u) && room(&b.board, &hex, 1) >= ROOM)
}

/// The start of its move: the depth it means to go to.
pub fn choose(b: &mut Battle, u: UnitId) {
    crate::craft::choose(b, u);
    if b.units[u].vehicle().is_none_or(|v| v.dive.is_none()) {
        return;
    }
    let plan = if crate::types_choice::person(b, u) { None } else if crate::mech_state::compute_walk_mp(&b.units[u]) > 0 { Some(stub_depth(b, u)) } else { None };
    let d = b.units[u].vehicle_mut().unwrap().dive.as_mut().unwrap();
    d.plan = plan.unwrap_or(d.at);
}

/// Its move is under way, `spent` MP in all: it is at its new depth. More levels than its Cruising MP strain it: a roll on the motive table (TW p.56).
pub fn start_move(b: &mut Battle, u: UnitId, spent: i64) {
    crate::craft::start_move(b, u, spent);
    let Some(d) = b.units[u].vehicle().and_then(|v| v.dive) else { return };
    if d.at == d.plan || spent == 0 {
        return;
    }
    let far = (d.plan - d.at).abs();
    let cruise = crate::mech_state::compute_walk_mp(&b.units[u]);
    b.units[u].vehicle_mut().unwrap().dive.as_mut().unwrap().at = d.plan;
    let nm = b.units[u].side_name.clone().unwrap_or_default();
    b.log(format!("  [Movement] {}: {} ({} MP; TW p.56).", nm, if d.plan == 0 { "surfaces".to_string() } else { format!("{} to Depth {}", if d.plan > d.at { "dives" } else { "rises" }, d.plan) }, far));
    if far > cruise {
        crate::vehicle_crits::motive_roll_with(b, u, &[], "changing depth by more than its Cruising MP, TW p.56");
    }
}

/// Under water it fires torpedoes, at their own ranges, and the energy weapons of this table (short, medium, long, minimum; TW p.109). None for a weapon
/// that does not work there.
pub fn range(m: &Mech, w: ItemId) -> Option<(i64, i64, i64, i64)> {
    let name: String = m.items[w].name.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let clan = name.starts_with("cl");
    let bare = name.strip_prefix("clan").or_else(|| name.strip_prefix("cl")).or_else(|| name.strip_prefix("is")).unwrap_or(&name);
    Some(match (bare, clan) {
        ("smalllaser" | "ermicrolaser" | "micropulselaser" | "heavysmalllaser" | "smallheavylaser", _) | ("smallpulselaser", false) => (1, 2, 2, 0),
        ("mediumlaser" | "heavymediumlaser" | "mediumheavylaser", _) => (2, 4, 6, 0),
        ("largelaser" | "heavylargelaser" | "largeheavylaser", _) => (3, 6, 9, 0),
        ("lightppc" | "ppc" | "particlecannon" | "heavyppc", _) => (4, 7, 10, 3),
        ("snppc" | "snubnoseppc", _) => (6, 8, 9, 0),
        ("ersmalllaser", true) | ("smallpulselaser", true) => (1, 2, 4, 0),
        ("ersmalllaser", false) => (1, 2, 3, 0),
        ("ermediumlaser", true) => (3, 7, 10, 0),
        ("ermediumlaser", false) => (3, 5, 8, 0),
        ("erlargelaser", true) => (5, 10, 16, 0),
        ("erlargelaser", false) => (3, 9, 12, 0),
        ("erppc", _) => (4, 10, 16, 0),
        ("mediumpulselaser", true) => (3, 5, 8, 0),
        ("mediumpulselaser", false) => (2, 3, 4, 0),
        // battle armor's own names
        ("erlasermicro" | "pulselasermicro" | "lasersmall" | "laserersmall" | "erlasersmall" | "heavylasersmall", _) => (1, 2, 2, 0),
        ("erlasermedium", _) => (3, 5, 8, 0),
        ("largepulselaser", true) => (4, 10, 14, 0),
        ("largepulselaser", false) => (2, 5, 7, 0),
        _ => return None,
    })
}

/// The bracket and the to-hit modifier of `w` at `distance` for a boat under water. None: it is not under water, or `w` is a torpedo launcher (its own
/// ranges); Some(None): out of range, or no weapon for this place.
pub fn bracket(m: &Mech, w: ItemId, distance: i64) -> Option<Option<(&'static str, i64)>> {
    if !sunk(m) || crate::weapon_rules::is_torpedo(m, w) || m.is_platoon() {
        return None;
    }
    let Some((short, medium, long, min)) = range(m, w) else { return Some(None) };
    let near = (min - distance + 1).max(0) * i64::from(min > 0);
    Some(if distance <= short {
        Some(("short", crate::combat::RANGE_MOD_SHORT + near))
    } else if distance <= medium {
        Some(("medium", crate::combat::RANGE_MOD_MEDIUM + near))
    } else if distance <= long {
        Some(("long", crate::combat::RANGE_MOD_LONG))
    } else {
        None
    })
}
