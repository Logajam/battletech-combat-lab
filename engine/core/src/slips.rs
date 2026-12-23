//! What a sideslip may cost, for the bots (TW pp.67-68): a VTOL, a WiGE, a hovercraft or an AirMech that turns at Flank speed and then goes on may slide
//! the way it was heading before the turn.
//!
//! The owner, 2026-12-23: "Skid would be handled like standing on the edge of the map in pushing distnace. Odds of instantly losing all of its hit
//! points worth of damage to move that way in that hex.", for "A skid that destroys the unit. since running into things also does that, as does going
//! off the map." So a slip that ends the unit costs all the life it has left, one it lives through costs the damage of what it runs into, and a slip
//! over open ground costs nothing (its hexes even count for the target movement modifier). Every price is times the odds of slipping that far.
//!
//! The price is asked inside the route search (`pathfinder.rs`), because the same end hex can often be reached by a turn that risks the edge and by one
//! that does not: the search takes the cheaper way, and the walk then follows that very route.
//!
//! Left out: running into another UNIT (rare, and it hurts the other one as much), and skids on pavement (the `SKIDDING` setting, off at the owner's word).
use crate::battle::{Battle, UnitId};
use crate::board_parser::{Board, Hex};
use crate::hex_geometry::FACING_DELTAS;
use crate::terrain_rules::{is_paved, GroundLimit, Mover, WOODS_FEATURES};
use crate::unit_kind::{Chassis, Motive, Slide};

/// What the price needs to know of the unit. Part of its `GroundLimit`, so a kept search is never read for a unit it does not fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Risk {
    /// the Driving Skill Roll it needs
    needs: i64,
    tons: i64,
    /// all it has left to lose, in the bots' coin (`move_select::effective_hp`)
    life: i64,
    /// the hexes behind it when this move began (it goes on after a slip or a mine)
    pub behind: i64,
    /// a LAM in AirMech mode: what stops a WiGE hurts it, and does not end it
    airmech: bool,
}

/// Stuck in the woods for good (TW p.63), a hovercraft can still shoot, but everyone hits it at -4: worth half of what it was.
const STUCK: f64 = 0.5;

/// The bots that count slips. Duke stays as its author wrote it; Princess and CASPAR have MegaMek's own way (a roll that may fail is a fall that may
/// happen, wherever it is); Hydra waits for its own turn.
fn counts(bot: &str) -> bool {
    bot == "gladiator"
}

/// `mech_state::ground_limit`, with what a slip would cost this unit where its bot counts that.
pub fn ground_limit(b: &Battle, u: UnitId) -> GroundLimit {
    let m = &b.units[u];
    let limit = crate::mech_state::ground_limit(m);
    let slides = match limit.mover {
        Mover::Flyer { .. } | Mover::Skimmer { .. } => m.infantry().is_none(),
        Mover::Vehicle(motive, _) => motive.slides() == Slide::Sideslip,
        _ => false,
    };
    if !slides || !counts(&m.bot) || !on(b, u) || crate::types_choice::person(b, u) {
        return limit;
    }
    let needs = m.piloting + crate::piloting_rolls::preexisting_modifier(m) + crate::piloting_rolls::special_case_modifier(m);
    let behind = if goes_on(b, u) { m.move_fc } else { 0 };
    let risk = Risk { needs, tons: m.mass.unwrap_or(0), life: crate::move_select::effective_hp(b, u).round().max(1.0) as i64, behind, airmech: m.vehicle().is_none() };
    GroundLimit { slips: Some(risk), ..limit }
}

/// The `BOTS_COUNT_SLIPS` setting of the unit's own team. The route is searched again when it is walked, outside the bot's own settings
/// (`team_settings.rs`), and has to be the one it chose.
fn on(b: &Battle, u: UnitId) -> bool {
    let own = b.team_cfgs.iter().find(|(t, _)| b.units[u].team.as_deref() == Some(t)).and_then(|(_, c)| c.as_ref());
    let cfg = own.unwrap_or(&b.cfg);
    !cfg.has("BOTS_COUNT_SLIPS") || cfg.b("BOTS_COUNT_SLIPS")
}

/// Is it going on with a move that something broke off?
fn goes_on(b: &Battle, u: UnitId) -> bool {
    b.stand_walk.is_some_and(|x| x.0 == u)
}

/// The hexes behind a unit that goes on with its move after a slip: they count for its target movement modifier, the slipped ones too (TW p.67), so
/// where it goes next is weighed with them. 0 for a bot that does not count slips.
pub fn behind(b: &Battle, u: UnitId) -> i64 {
    if goes_on(b, u) { ground_limit(b, u).slips.map_or(0, |r| r.behind) } else { 0 }
}

/// The chance of rolling `n` or less on 2D6.
fn at_most(n: i64) -> f64 {
    const WAYS: [i64; 13] = [0, 0, 1, 3, 6, 10, 15, 21, 26, 30, 33, 35, 36];
    WAYS[n.clamp(0, 12) as usize] as f64 / 36.0
}

/// How a slip ends in the hex it comes to.
enum End {
    Lost,
    Hurt(f64),
    Stuck(f64),
}

/// The expected loss of turning at `at` with `moved` hexes behind it and going on, when it was heading `dir` before the turn. A slip is as long as the roll
/// fails by, at most one hex less than it has moved.
pub fn price(board: &Board, limit: &GroundLimit, risk: &Risk, at: (i64, i64), dir: i64, moved: i64) -> f64 {
    let (dx, dy) = FACING_DELTAS[dir as usize];
    let mut here = at;
    for far in 1..moved {
        let odds = at_most(risk.needs - far); // of slipping this far or farther
        if odds == 0.0 {
            break;
        }
        let next = (here.0 + dx, here.1 + dy);
        let end = match board.info_xy(next.0, next.1) {
            None => Some(End::Lost), // off the map
            Some(to) => meets(limit, risk, board.info_xy(here.0, here.1), to, moved + far),
        };
        let life = risk.life as f64;
        match end {
            None => here = next,
            Some(End::Lost) => return grain(odds * life),
            Some(End::Hurt(damage)) => return grain(odds * knock(damage, life)),
            Some(End::Stuck(damage)) => return grain(odds * (damage + STUCK * life).min(life)),
        }
    }
    0.0
}

/// What a knock of `damage` costs: itself, and the odds that it is the end of the unit, which one weak side is enough for (TW p.193). Those go with the
/// square of its share of the damage that ends it on average: held against 1,368 slips of a Saladin (tests/slips.rs).
fn knock(damage: f64, life: f64) -> f64 {
    let share = (damage * crate::unit_kind::LIFE_PER_DAMAGE / life).min(1.0);
    damage.min(life) + share * share * (life - damage).max(0.0)
}

/// Prices are added up along a route in any order: kept to a grain that adds exactly, so that two equal routes never differ by a rounding.
fn grain(x: f64) -> f64 {
    (x * 1024.0).round() / 1024.0
}

/// What stops a slip from `from` into `to` (`flight::sideslip`, `vehicle_move::sideslip`), None when it goes on. `hexes`: all it has moved by then.
fn meets(limit: &GroundLimit, risk: &Risk, from: Option<&Hex>, to: &Hex, hexes: i64) -> Option<End> {
    let ground = |h: &Hex| h.surface_level.unwrap_or(h.level);
    let twentieth = ((risk.tons + 19) / 20) as f64; // TW p.63
    let crash = ((hexes * risk.tons + 9) / 10) as f64; // TW p.68
    match limit.mover {
        // rotor craft: any structure damage in a crash blows it up, and its rotor has next to no armor (TW p.198)
        Mover::Flyer { level, .. } => (crate::flight::top_of(to) >= level).then_some(End::Lost),
        Mover::Skimmer { .. } => {
            let wooded = WOODS_FEATURES.iter().any(|w| to.features.has(w)) && !is_paved(to);
            if !(to.building || wooded || from.is_some_and(|f| ground(to) - ground(f) > 1)) {
                return None;
            }
            // it is destroyed where it could not have landed (TW p.68)
            Some(if !risk.airmech && !crate::flight::may_land_on(to, Motive::Wige, Chassis::default()) { End::Lost } else { End::Hurt(crash) })
        }
        Mover::Vehicle(motive, chassis) => {
            let drop = from.map_or(0, |f| ground(f) - ground(to));
            if drop < 0 || (to.building && !from.is_some_and(|f| f.building)) {
                return Some(End::Hurt(twentieth));
            }
            if drop > 1 {
                return Some(End::Hurt(((risk.tons + 9) / 10 * (drop + 1)) as f64)); // TW p.151
            }
            if is_paved(to) || crate::vehicle_move::terrain_cost(to, motive, chassis).is_some() {
                return None;
            }
            let magma = crate::terrain_rules::magma_state(&to.features) == Some(crate::terrain_rules::MAGMA_LIQUID);
            Some(if magma { End::Lost } else { End::Stuck(((risk.tons + 4) / 5) as f64) })
        }
        _ => None,
    }
}
