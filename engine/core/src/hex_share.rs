// Several units in one hex (TW pp.57-59; the spec's S1-S4): two a side and four in all at each elevation, one 'Mech among them at most; entering an
// enemy's hex ends the move. 'Mechs alone keep Core's rule (p.49): one 'Mech to a hex.
use crate::battle::{Battle, UnitId};
use crate::hex_geometry;
use crate::terrain_rules::Mover;

/// In a unit's list of closed hexes (`Mech::blocked_hex`) a hex it may enter but not leave this move stands this far to the right of its true place.
pub const STOP: i64 = 100_000;

/// The most units of one side, and of all sides, at one elevation of a hex (TW p.57).
const A_SIDE: usize = 2;
const IN_ALL: usize = 4;

/// What stacking asks of a unit: a 'Mech, a vehicle (a ProtoMech counts as one), or infantry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Mech,
    Vehicle,
    Infantry,
}

/// Only 'Mechs in this battle: today's rule, and none of the work below.
pub fn mechs_only(b: &Battle) -> bool {
    b.units.iter().all(|m| m.kind_data.is_none())
}

fn xy(label: &str) -> Option<(i64, i64)> {
    hex_geometry::parse_hex_label(label).ok()
}

/// The levels `u` takes up at `label` with what it means to do now: a flyer at its elevation, a WiGE one level up, anything else on the ground there.
fn levels(b: &Battle, u: UnitId, label: &str, moving: bool) -> std::ops::Range<i64> {
    let m = &b.units[u];
    let tall = m.height().levels.max(1);
    if moving {
        if let Some(c) = m.infantry().and_then(|d| d.craft).filter(|c| c.on) {
            let base = if c.water { crate::los::Rides::Sunk(c.plan).base(&b.board.hexes[label]) } else { c.plan };
            return base..base + tall;
        }
        if let Some(d) = m.vehicle().and_then(|v| v.dive) {
            let base = crate::los::Rides::Sunk(d.plan).base(&b.board.hexes[label]);
            return base..base + tall;
        }
        match m.vehicle().and_then(|v| v.flight.as_ref().map(|f| crate::flight::mover(f, v))).or_else(|| crate::airmech::ground_limit(m).map(|l| l.mover)) {
            Some(Mover::Flyer { level, .. }) => return level..level + tall,
            Some(Mover::Skimmer { .. }) => {
                let base = crate::los::Rides::Skim.base(&b.board.hexes[label]);
                return base..base + tall;
            }
            _ => {}
        }
    }
    // (on its way into a building it comes in on the ground floor, hybrid_buildings.rs)
    let base = if moving && m.indoors && m.floor > 0 && m.hex.as_deref() != Some(label) { crate::los::Rides::Floor(0).base(&b.board.hexes[label]) } else { b.level_at(u, label) };
    base..base + tall
}

/// The place `u` stands in when it is in the hex of `label`: with HYBRID_BUILDINGS the roof and the inside of a building are one hex, told apart by level.
fn place(b: &Battle, u: UnitId, label: &str) -> Option<String> {
    let h = b.units[u].hex.as_deref()?;
    (h == label || crate::hybrid_buildings::on(b) && hex_geometry::ground_label(h) == hex_geometry::ground_label(label)).then(|| h.to_string())
}

/// Would `unit`, where it stands now, find room at `label`?
pub fn has_room(b: &mut Battle, unit: UnitId, label: &str) -> bool {
    let m = met(b, unit, label, false);
    fits(b, unit, &m)
}

/// The standing units `unit` would share `label` with, elevation for elevation. `moving`: with the height its move now takes it to.
fn met(b: &mut Battle, unit: UnitId, label: &str, moving: bool) -> Vec<UnitId> {
    if !b.board.hexes.contains_key(label) {
        return Vec::new();
    }
    let mine = levels(b, unit, label, moving);
    let there: Vec<UnitId> = (0..b.units.len()).filter(|&u| u != unit && place(b, u, label).is_some() && !crate::carriers::attached(b, u) && crate::tow::takes_room(b, u) && crate::tow::tractor_of(&b.units[u]) != Some(unit)).collect();
    let up: Vec<UnitId> = there.into_iter().filter(|&u| !b.is_destroyed(u)).collect();
    up.into_iter().filter(|&u| { let r = levels(b, u, &place(b, u, label).unwrap(), false); r.start < mine.end && mine.start < r.end }).collect()
}

/// Those `unit` would share `label` with if it stood on the ground there.
fn on_ground(b: &mut Battle, unit: UnitId, label: &str) -> Vec<UnitId> {
    let there: Vec<UnitId> = (0..b.units.len()).filter(|&u| u != unit && b.units[u].hex.as_deref() == Some(label) && b.units[u].airborne().is_none() && !crate::carriers::attached(b, u) && crate::tow::takes_room(b, u) && crate::tow::tractor_of(&b.units[u]) != Some(unit)).collect();
    there.into_iter().filter(|&u| !b.is_destroyed(u)).collect()
}

/// Does it fill its hex (a large support vehicle, TW p.57)?
fn fills(b: &Battle, u: UnitId) -> bool {
    b.units[u].vehicle().is_some_and(|v| v.large_support())
}

/// Is there room for `unit` beside those it would share the hex with (TW p.57)?
fn fits(b: &Battle, unit: UnitId, others: &[UnitId]) -> bool {
    let class = |u: UnitId| b.units[u].class();
    if let Some(&whole) = others.iter().chain([&unit]).find(|&&u| fills(b, u)) {
        // only infantry beside a large support vehicle: one unit of its own side and two of the enemy's (TW p.57)
        let rest: Vec<UnitId> = others.iter().chain([&unit]).copied().filter(|&u| u != whole).collect();
        let friends = rest.iter().filter(|&&u| b.units[u].team == b.units[whole].team).count();
        return rest.iter().all(|&u| class(u) == Class::Infantry) && friends <= 1 && rest.len() - friends <= 2;
    }
    if class(unit) == Class::Mech && others.iter().all(|&u| class(u) == Class::Mech) {
        return others.is_empty();
    }
    let side = others.iter().filter(|&&u| b.units[u].team == b.units[unit].team).count();
    let mechs = others.iter().chain([&unit]).filter(|&&u| class(u) == Class::Mech).count();
    side < A_SIDE && others.len() < IN_ALL && mechs <= 1
}

/// With HYBRID_BUILDINGS, the roof and the inside of every building somebody is in or on.
fn both_places(b: &Battle, v: &mut Vec<String>) {
    if !crate::hybrid_buildings::on(b) {
        return;
    }
    let more: Vec<String> = v.iter().filter(|l| crate::buildings::at(&b.board, l).is_some()).flat_map(|l| { let g = hex_geometry::ground_label(l); [g.to_string(), hex_geometry::inside_label(g)] }).collect();
    v.extend(more);
    v.sort();
    v.dedup();
}

/// Hex labels in which `unit` may not end its move: those with no room for it (a sorted set).
pub fn full_labels(b: &mut Battle, unit: UnitId) -> Vec<String> {
    let mut v: Vec<String> = crate::forces::standing(b).into_iter().filter(|u| *u != unit).filter_map(|u| b.units[u].hex.clone()).collect();
    v.sort();
    v.dedup();
    if mechs_only(b) {
        return v;
    }
    both_places(b, &mut v);
    // (a WiGE may have to land where it ends: there must be room for it on the ground as well)
    let lands = b.units[unit].vehicle().is_some_and(|v| v.motive == crate::unit_kind::Motive::Wige) || crate::airmech::flying(&b.units[unit]);
    v.into_iter()
        .filter(|l| {
            let m = met(b, unit, l, true);
            !fits(b, unit, &m) || (lands && { let g = on_ground(b, unit, l); !fits(b, unit, &g) })
        })
        .collect()
}

/// (x, y) of the hexes closed to `unit`'s steps, and, moved right by `STOP`, those that end its move (a sorted set). An immobile enemy closes nothing
/// (Core p.48), a 'Mech passes through a hex that holds enemy infantry alone (TW p.57).
pub fn closed_or_stop(b: &mut Battle, unit: UnitId) -> Vec<(i64, i64)> {
    let mobile = |b: &Battle, u: UnitId| !crate::mech_state::is_immobile(&b.units[u]);
    let mut v: Vec<(i64, i64)> = if mechs_only(b) {
        crate::forces::enemies_of(b, unit).into_iter().filter(|&u| mobile(b, u)).filter_map(|u| b.units[u].hex.as_deref().and_then(xy)).collect()
    } else {
        let mut labels: Vec<String> = crate::forces::standing(b).into_iter().filter(|u| *u != unit).filter_map(|u| b.units[u].hex.clone()).collect();
        labels.sort();
        labels.dedup();
        both_places(b, &mut labels);
        labels.retain(|l| b.units[unit].hex.as_ref() != Some(l));
        let passes = |b: &Battle, u: UnitId| b.units[unit].class() == Class::Mech && b.units[u].class() == Class::Infantry;
        let mut out = Vec::new();
        for l in labels {
            let there = met(b, unit, &l, true);
            // nothing but infantry goes through a large support vehicle's hex, nor it through theirs (TW p.57)
            let filled = there.iter().any(|&u| fills(b, u) && b.units[unit].class() != Class::Infantry || fills(b, unit) && b.units[u].class() != Class::Infantry);
            if filled {
                out.push(xy(&l).unwrap());
            } else if there.iter().any(|&u| b.units[u].team != b.units[unit].team && mobile(b, u) && !passes(b, u)) {
                let (x, y) = xy(&l).unwrap();
                out.push(if fits(b, unit, &there) { (x + STOP, y) } else { (x, y) });
            }
        }
        out
    };
    v.sort();
    v.dedup();
    v
}

/// Does a move that has come to (x, y) end there?
pub fn stops(closed: &crate::fasthash::HashSet<(i64, i64)>, x: i64, y: i64) -> bool {
    closed.contains(&(x + STOP, y))
}

/// Who has to make way when `unit` comes into `label` against its will: nobody while there is room; else one of its own class first, and otherwise
/// one of them at random (TW pp.57, 152-153).
pub fn dislodged(b: &mut Battle, unit: UnitId, label: &str) -> Option<UnitId> {
    if mechs_only(b) {
        return crate::forces::unit_in_hex(b, label, &[unit]);
    }
    let there = met(b, unit, label, false);
    if fits(b, unit, &there) {
        if !there.is_empty() {
            let line = format!("    {} shares {} with {} (TW p.57).", b.units[unit].name_of(), label, there.iter().map(|&u| b.units[u].name_of()).collect::<Vec<_>>().join(", "));
            b.log(line);
        }
        return None;
    }
    let same: Vec<UnitId> = there.iter().copied().filter(|&u| b.units[u].class() == b.units[unit].class()).collect();
    let pool = if same.is_empty() { there } else { same };
    Some(any_of(b, &pool))
}

/// One of them, at random when there are several.
pub fn any_of(b: &mut Battle, pool: &[UnitId]) -> UnitId {
    if pool.len() == 1 { pool[0] } else { pool[b.pick_number(pool.len() as i64) as usize - 1] }
}

/// May `attacker` strike `target` in the hex they share? A 'Mech may kick or stomp a unit that is no 'Mech and stands on the ground there (TW p.147), and a
/// ProtoMech may go into its frenzy at any (TW p.187).
pub fn may_kick_here(b: &Battle, attacker: UnitId, target: UnitId) -> bool {
    if b.units[attacker].proto().is_some() {
        return crate::proto::may_frenzy(b, attacker, target) && !crate::carriers::attached(b, target);
    }
    // (inside a building: on the ground floor, the owner, 2026-12-23)
    together(b, attacker, target) && b.units[target].floor == 0 && b.units[attacker].class() == Class::Mech && b.units[target].class() != Class::Mech && b.units[target].airborne().is_none() && !crate::carriers::attached(b, target)
}

/// In one hex, with nothing either could do to the other there: no weapon attack (TW p.103), and no blow but the one above. Infantry that clings to a
/// unit is out of reach wherever it is (TW p.220).
pub fn too_close(b: &Battle, attacker: UnitId, target: UnitId) -> bool {
    crate::carriers::attached(b, target) || crate::carriers::attached(b, attacker) || crate::tow::in_the_way(b, attacker, target) || (together(b, attacker, target) || crate::hybrid_buildings::same_hex(b, attacker, target)) && !may_kick_here(b, attacker, target) || crate::hybrid_buildings::out_of_reach(b, attacker, target)
}

/// The side a blow struck in the shared hex lands on: any of the four (or a large vehicle's six), at random (TW p.147).
pub fn random_side(b: &mut Battle, target: UnitId) -> &'static str {
    if b.units[target].vehicle().is_some_and(|v| v.six_sided()) {
        return crate::attack_resolution::side_of_six(b.pick_number(6) - 1);
    }
    ["front", "right", "rear", "left"][b.pick_number(4) as usize - 1]
}

/// Are they in the same hex (and in a building on the same floor)?
pub fn together(b: &Battle, u: UnitId, v: UnitId) -> bool {
    b.units[u].hex.is_some() && b.units[u].hex == b.units[v].hex && (!b.units[u].indoors || !b.units[u].hex.as_deref().is_some_and(hex_geometry::is_inside_label) || crate::hybrid_buildings::level_with(b, u, v))
}
