//! Hydra keeps the range (INTEGRATION__HYDRA.md "Keeping the range"; the owner, 2026-12-23, of fast VTOLs lost to Hetzers: "They have both range and
//! speed vs the tanks. They should just be sitting out of range sniping at them until the tanks die"). Switch HYDRA_KEEP_RANGE, ON by default
//! [false: as before 2026-12-23]. Any unit, 'Mechs too: nothing here asks what kind of unit it is.
//!
//! THE FAULT WAS IN WHAT A TYPICAL TURN IS. The Mover rates a spot by (d0 + gain) / (r0 + cost): d0 and r0 are what the side deals and takes in a
//! typical turn, so r0 / d0 is what a point taken is worth in points dealt. Both were read off the guns at their best range, as if the two sides
//! always stood where every gun bears. For six light VTOLs with PPCs against twelve AC/20s that says "we take 38 for the 11 we deal", so a trade at
//! three for one read as better than usual and a VTOL flew up to four tanks for a better shot; with each VTOL lost it cared less. But a side that is
//! faster and shoots further need not take that turn. Its typical turn is the one it can keep: a little less dealt, next to nothing taken. Against
//! that, a trade has to be nearly free to be worth making, and when nothing is free the best trade on offer is still taken, so the battle is fought.
//!
//! The second fault: only the three nearest units still to move were given an answer to a spot (`hydra::playout`); the rest counted from where they
//! stood. With twelve tanks, spots priced as safe were driven up to and shot at from the next hex. A side that keeps the range now asks every enemy
//! that could come (`wary`, and more responders).
use crate::battle::{Battle, UnitId};
use crate::fasthash::HashMap;
use crate::hydra::Entry;
use crate::mech_state::is_immobile;
use crate::move_select::{self, DirectProfile};

/// One unit against one enemy: can it stay where the enemy cannot answer?
#[derive(Clone, Copy, Debug, Default)]
pub struct Standoff {
    /// 0 to 1: how surely it holds the range (`KEPT_AT`)
    pub hold: f64,
    /// the part of its best fire it still has from out of the enemy's reach. Half the time the enemy has yet to move, and reach is its move and its
    /// guns; half the time it has moved, and reach is its guns
    pub keeps: f64,
}

/// What this file works out once a phase: per (unit, enemy, how the two are), the stand-off; per (enemy, unit, how they are), the enemy's fire by range.
#[derive(Default)]
pub struct RangeMemo {
    pairs: HashMap<(UnitId, UnitId, u64), Standoff>,
    fire: HashMap<(UnitId, UnitId, u64), DirectProfile>,
}

/// A unit half as fast again as the enemy holds the range for sure; one no faster never does, for the enemy walks it into a corner.
const KEPT_AT: f64 = 1.5;
/// A unit left with less than this part of its fire from out there does not hold the range: it has to go in.
const LEAST_FIRE: f64 = 0.1;
/// How much of an enemy's fire still comes through on a side that holds the range for sure: corners, the map's edge, the odd turn it guesses wrong.
const LEAK: f64 = 0.1;

pub fn is_on(b: &Battle) -> bool {
    !(b.cfg.has("HYDRA_KEEP_RANGE") && !b.cfg.b("HYDRA_KEEP_RANGE"))
}

/// The most MP a unit has for a turn, on its feet, wheels, rotors or jets.
pub fn fastest(b: &Battle, u: UnitId) -> i64 {
    let m = &b.units[u];
    if is_immobile(m) { 0 } else { crate::mech_state::compute_running_mp(m).max(crate::mech_state::compute_jump_mp(m)).max(0) }
}

/// Can this enemy still move this turn, and shoot after it?
pub fn may_come(b: &Battle, e: UnitId) -> bool {
    let m = &b.units[e];
    m.hex.is_some() && !m.moved_this_turn && !m.shutdown && !is_immobile(m)
}

/// How unit `u` stands to enemy `e`, from the two sides' damage by range (`move_select::range_profiles`) and their speed.
pub fn standoff(b: &mut Battle, u: UnitId, e: UnitId) -> Standoff {
    let key = (u, e, move_select::fd_fingerprint(b, u, e));
    if let Some(s) = b.hydra.range.pairs.get(&key) {
        return *s;
    }
    let mine = move_select::range_profiles(b, u, e, 0..1).pop().unwrap_or_default();
    let its = move_select::range_profiles(b, e, u, 0..1).pop().unwrap_or_default();
    let most = |fire: &[f64]| fire.iter().copied().fold(0.0, f64::max);
    let best = most(&mine);
    let mut s = Standoff::default();
    if best > 0.0 {
        let (fast, its_fast) = (fastest(b, u) as f64, fastest(b, e));
        s.keeps = match its.iter().rposition(|x| *x > 0.0) {
            None => 1.0, // it cannot shoot at all
            Some(reach) => {
                let past = |d: usize| mine.get(d + 1..).map_or(0.0, most);
                (past(reach) + past(reach + its_fast as usize)) / 2.0 / best
            }
        };
        let faster = if its_fast > 0 { ((fast / its_fast as f64 - 1.0) / (KEPT_AT - 1.0)).clamp(0.0, 1.0) } else if fast > 0.0 { 1.0 } else { 0.0 };
        s.hold = if s.keeps >= LEAST_FIRE { faster } else { 0.0 };
    }
    b.hydra.range.pairs.insert(key, s);
    s
}

/// (guns my side brings to bear, guns it meets) in a typical turn at the range it can keep, or None where standing off is no better than the guns
/// at their best range, or there is no enemy the whole side keeps away from. An enemy's fire counts in full while ANY of my side cannot keep away
/// from it: whoever is left in front of it is shot at in the others' place. (Tried: each unit by its own speed alone. A lance's fast 'Mechs then hung back while its slow ones died: 22 - 37 against today's.)
pub fn typical_turn(b: &mut Battle, mine: &[Entry], theirs: &[Entry]) -> Option<(f64, f64)> {
    let (mut dealt, mut met, mut any_held) = (0.0, 0.0, false);
    for e in theirs {
        let mut held = 1.0f64;
        for m in mine {
            let s = standoff(b, m.unit, e.unit);
            held = held.min(s.hold);
            dealt += m.guns * (s.hold * s.keeps + 1.0 - s.hold) / theirs.len() as f64;
        }
        any_held |= held > 0.0;
        met += e.guns * (1.0 - (1.0 - LEAK) * held);
    }
    let guns = |side: &[Entry]| side.iter().map(|e| e.guns).sum::<f64>();
    // `any_held` and not the products alone: two equal sums can differ in their last bit, and that must not count as keeping the range
    (any_held && dealt * guns(theirs) > guns(mine) * met).then_some((dealt, met))
}

/// The most damage enemy `e` could do this turn to unit `u` at each of `spots` (distance from where `e` stands now, `u`'s movement modifier there),
/// wherever its move may take it: by range alone, the line of sight taken as clear.
pub fn could_do(b: &mut Battle, e: UnitId, u: UnitId, spots: impl Iterator<Item = (i64, i64)>) -> Vec<f64> {
    let key = (e, u, move_select::fd_fingerprint(b, e, u));
    let mut fire = b.hydra.range.fire.remove(&key).unwrap_or_else(|| DirectProfile::new(b, e, u));
    // this turn's move starts where it stands now: jets under water do not lift it (Core p.50)
    let its_move = if is_immobile(&b.units[e]) { 0 } else { crate::mech_state::compute_running_mp(&b.units[e]).max(crate::water::jump_mp(b, e)).max(0) };
    // most spots share a distance and a modifier
    let mut seen: HashMap<(i64, i64), f64> = HashMap::default();
    let out = spots.map(|(d, tmm)| *seen.entry((d, tmm)).or_insert_with(|| fire.within(b, tmm, (d - its_move).max(1), d))).collect();
    b.hydra.range.fire.insert(key, fire);
    out
}

/// THE TYPICAL TURN AS THE FIGHT STANDS (2027-01-01; INTEGRATION__HYDRA.md "The exchange as it stands"). Switch HYDRA_BASE, ON by default ["best": as
/// before]. The owner's run of 36 Hunchbacks (BTTT) against 15 Clan 'Mechs (Hydra) on Kalidasa: read off every gun at its best range, the Clans' typical
/// turn was 192 dealt for 665 taken, so a trade of one for three beat waiting and they walked into the Hunchbacks; Hydra driving the Hunchbacks read
/// 688 for 201, waited for trades of three for one and stood eight to fifteen hexes out while the Clans shot it to pieces. Both are true only at point
/// blank. Here each unit's guns count for the share of its best fire it has at its present distance to the nearest enemy (each side at least `LEAK`
/// of its guns), and that sets the ratio of the two sides' turns; their product stays as at the best range, so one unit's trade weighs as much as
/// before. None while neither side has a tenth of its fire in range: then the guns at their best range, as before.
pub fn present_is_on(b: &Battle) -> bool {
    !(b.cfg.has("HYDRA_BASE") && b.cfg.s("HYDRA_BASE") == "best")
}

/// (guns my side brings to bear, guns it meets) at the ranges the units stand at now, or None (`present_is_on`).
pub fn present_turn(b: &mut Battle, mine: &[Entry], theirs: &[Entry]) -> Option<(f64, f64)> {
    fn side(b: &mut Battle, from: &[Entry], to: &[Entry]) -> (f64, f64) {
        let (mut got, mut all) = (0.0, 0.0);
        for e in from {
            all += e.guns;
            let Some(at) = b.units[e.unit].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok()) else { continue };
            let nearest = to
                .iter()
                .filter_map(|t| b.units[t.unit].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok()).map(|h| (crate::los::hex_distance(at, h), t.unit)))
                .min();
            let Some((d, near)) = nearest else { continue };
            let fire = move_select::range_profiles(b, e.unit, near, 0..1).pop().unwrap_or_default();
            let best = fire.iter().copied().fold(0.0, f64::max);
            if best > 0.0 {
                got += e.guns * fire.get(d.max(1) as usize).copied().unwrap_or(0.0) / best;
            }
        }
        (got, all)
    }
    let (m, m_all) = side(b, mine, theirs);
    let (t, t_all) = side(b, theirs, mine);
    if m_all <= 0.0 || t_all <= 0.0 || (m < LEAK * m_all && t < LEAK * t_all) {
        return None;
    }
    let ratio = m.max(LEAK * m_all) / t.max(LEAK * t_all);
    let product = m_all * t_all;
    Some(((product * ratio).sqrt(), (product / ratio).sqrt()))
}
