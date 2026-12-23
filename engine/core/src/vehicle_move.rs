//! How a ground vehicle drives (spec T2, T3): what each hex costs it and which hexes bar it, the road bonus, skids, and what a drop or a barred hex
//! does to it. A vehicle never falls and never makes a 'Mech's piloting rolls (TW p.59): only the ones here.

use crate::battle::{Battle, UnitId};
use crate::board_parser::Hex;
use crate::mech_state::DamageType;
use crate::hex_geometry;
use crate::mech_state::{compute_running_mp, compute_walk_mp, Mech};
use crate::movement_attacks as ma;
use crate::piloting_rolls as pr;
use crate::terrain_rules::{self, is_paved, GroundLimit, Mover, MAGMA_LIQUID};
use crate::unit_kind::{Chassis, Motive, Slide, VehicleData};

/// A ground vehicle pays this for each level, on a road as off it (TW p.49; Core p.142 says the same of its vehicles on roads).
pub const LEVEL_COST: i64 = 2;

/// What `mech` may cross and at what price, for `terrain_rules::step_cost`.
pub fn ground_limit(v: &VehicleData) -> GroundLimit {
    let mover = match &v.flight {
        None if v.dive.is_some() => crate::dive::mover(v.dive.unwrap(), v),
        Some(f) => crate::flight::mover(f, v),
        // a tracked tractor goes only where its wheeled trailers can go too (TM p.98)
        None => Mover::Vehicle(if v.tow.wheels && v.motive == Motive::Tracked { Motive::Wheeled } else { v.motive }, v.chassis),
    };
    GroundLimit { value: 1, mover, ..terrain_rules::max_level_change(false, false) }
}

/// The terrain's price on top of the hex's 1 MP, or None where this vehicle may not go (TW p.52; Core's prices for its own vehicles on mud, sand,
/// swamp, ice and snow, pp.122-127; magma TO:AR p.52). None for water covers "over the surface" too: a hovercraft pays nothing extra there.
pub fn terrain_cost(info: &Hex, motive: Motive, chassis: Chassis) -> Option<i64> {
    let f = &info.features;
    let has = |names: &[&str]| names.iter().map(|n| i64::from(f.has(n))).sum::<i64>();
    let wet = info.depth.unwrap_or(0) >= 1;
    if terrain_rules::magma_state(f) == Some(MAGMA_LIQUID) {
        return None;
    }
    if wet && chassis.wades {
        return terrain_rules::terrain_cost(f, false).ok(); // as a 'Mech wades (IO p.133)
    }
    let wooded = terrain_rules::WOODS_FEATURES.iter().any(|w| f.has(w));
    let light_woods = f.first_param("woods") == Some("1") && !f.has("jungle");
    if wooded && !light_woods {
        return None;
    }
    match motive {
        Motive::Wheeled => {
            if wet {
                return if chassis.floats { Some(1) } else { None };
            }
            if f.has("rough") || f.has("rubble") || (wooded && !chassis.cycle) || terrain_rules::magma_state(f).is_some() {
                return None;
            }
            let loose = if chassis.dune_buggy { 0 } else { has(&["sand"]) } + if chassis.snowmobile { 0 } else { has(&["snow"]) };
            Some(i64::from(wooded) + has(&["swamp", "mud", "ice"]) + loose + i64::from(chassis.road_bound))
        }
        Motive::Hover => if wooded && !chassis.cycle { None } else { Some(i64::from(wooded) + has(&["rough", "rubble", "swamp"])) },
        Motive::Tracked => {
            if wet {
                return if chassis.floats { Some(1) } else { None };
            }
            Some(i64::from(wooded) + has(&["rough", "rubble", "swamp", "mud"]) + if chassis.snowmobile { 0 } else { has(&["snow"]) })
        }
        Motive::Naval | Motive::Hydrofoil | Motive::Submarine => if wet { Some(0) } else { None },
        // it does not drive: this is where it may come down (TW pp.54-55)
        Motive::Vtol | Motive::Wige => if crate::flight::may_land_on(info, motive, chassis) { Some(0) } else { None },
    }
}

/// May it only cruise into this hex (TW p.53: of the ground vehicles only hovercraft enter water of Depth 1 or more at Flank speed)?
pub fn cruise_only(limit: GroundLimit, from: Option<&Hex>, to: &Hex) -> bool {
    matches!(limit.mover, Mover::Vehicle(m, c) if m != Motive::Hover && !m.ship() && !c.wades) && to.depth.unwrap_or(0) >= 1 && !(from.is_some_and(is_paved) && is_paved(to))
}

/// A vehicle's own level in a hex: on the ground, on water the surface.
const SURFACE: crate::los::Rides = crate::los::Rides::Surface;

/// `terrain_rules::step_cost` for a vehicle: MP to drive from one hex into the next, or None. A road crosses barred ground (TW p.61); buildings stay
/// roofs stay closed, and their insides are for HYBRID_BUILDINGS; no level change going backward (TW p.48).
pub fn step_cost(from: Option<&Hex>, to: &Hex, limit: GroundLimit, motive: Motive, chassis: Chassis, backward: bool) -> Option<i64> {
    if to.impassable || to.building || from.is_some_and(|f| f.building) || (limit.paved_only && !is_paved(to)) {
        return None;
    }
    // a QuadVee drives along the bottom, everything else crosses the surface
    let change = from.map_or(0, |f| if chassis.wades { to.level - f.level } else { SURFACE.base(to) - SURFACE.base(f) }.abs());
    if change > limit.value || (backward && change != 0) {
        return None;
    }
    let ground = if from.is_some_and(is_paved) && is_paved(to) && !motive.ship() { 0 } else { terrain_cost(to, motive, chassis)? };
    // (into a building, HYBRID_BUILDINGS: Core's +1 of any class, p.132; a mechanized platoon's 2 MP, TW p.168, are the same)
    let door = if to.interior { crate::buildings::ENTRY_MP } else { 0 };
    Some(1 + ground + LEVEL_COST * change + door)
}

/// The road bonus (TW p.61): the limit of a move that keeps to pavement, which has 1 MP more, for a vehicle that starts on pavement and can move.
pub fn paved_limit(m: &Mech, start: Option<&Hex>, own: GroundLimit) -> Option<GroundLimit> {
    let limit = match m.vehicle() {
        Some(v) if !v.motive.flies() => ground_limit(v),
        Some(_) => return None,
        // (one that changed form this turn has not driven all of it on the road: MegaMek)
        None if !crate::convert::changing(m) && !crate::airmech::flying(m) => crate::convert::ground_limit(m)?,
        None => return None,
    };
    if compute_walk_mp(m) < 1 || !start.is_some_and(is_paved) {
        return None;
    }
    Some(GroundLimit { paved_only: true, behind: own.behind, slips: own.slips, ..limit })
}

/// Skidding on pavement is left out (the owner, 2026-12-22: "leave out skidding on roads. Side slips for hovercraft, wige's and vtols is ok."). The book's
/// rule (TW pp.62-64) stays behind the `SKIDDING` setting, off by default; this hands the setting to every vehicle of a new battle.
pub fn ready(cfg: &crate::config::Config, units: &mut [Mech]) {
    let on = cfg.has("SKIDDING") && cfg.b("SKIDDING");
    for v in units.iter_mut().filter_map(|m| m.vehicle_mut()) {
        v.chassis.skids = on;
    }
}

/// Does a turn made here at Flank speed, `moved` hexes into the move, ask for a Driving Skill Roll before the next hex is entered? Tracks and wheels: on
/// pavement (TW p.62), if `SKIDDING` is on. A hovercraft: anywhere, once it has moved two hexes; its slip is one hex shorter than the way behind it, so before that there is
/// nothing to roll for (p.67).
pub fn turn_risks(limit: GroundLimit, here: &Hex, moved: i64) -> bool {
    match limit.mover {
        Mover::Mech | Mover::Foot(..) | Mover::Diver { .. } => false,
        Mover::Flyer { .. } | Mover::Skimmer { .. } => moved >= 2,
        Mover::Vehicle(m, chassis) => match m.slides() {
            Slide::None => false,
            Slide::Skid => chassis.skids && is_paved(here),
            Slide::Sideslip => moved >= 2,
        },
    }
}

/// The Driving Skill Rolls a route at Flank speed asks for: one before each hex entered after a turn that risks a slip or a skid. Worked out from the
/// route alone, to hold the counts of the searches against (tests/slips.rs; the walk itself with BTSIM_CHECK_CACHES set).
pub fn rolls_on(board: &crate::board_parser::Board, limit: GroundLimit, start: Option<hex_geometry::State>, path: &[(&'static str, hex_geometry::State, i64)]) -> i64 {
    let (mut at, mut moved, mut turned, mut rolls) = (start, limit.behind, false, 0);
    for (step, state, _) in path {
        if *step == "backward" {
            return rolls; // from there on it is no Flank move
        }
        if *step == "turn" {
            turned |= at.and_then(|(x, y, _)| board.info_xy(x, y)).is_some_and(|h| turn_risks(limit, h, moved));
        } else {
            rolls += i64::from(std::mem::take(&mut turned));
            moved += 1;
        }
        at = Some(*state);
    }
    rolls
}

/// The driving modifier for the hexes moved so far this turn (TW p.63).
pub fn skid_modifier(moved: i64) -> i64 {
    match moved {
        ..=2 => -1,
        3..=4 => 0,
        5..=7 => 1,
        8..=10 => 2,
        11..=17 => 4,
        18..=24 => 5,
        _ => 6,
    }
}

/// Did it skid this turn? Attacks against it are at +2 and its own at +1 (TW p.62).
pub fn skidded(m: &Mech) -> bool {
    m.vehicle().is_some_and(|v| v.skidded_turn == Some(m.turn_number))
}

fn name(b: &Battle, u: UnitId) -> String {
    b.units[u].side_name.clone().unwrap_or_default()
}

/// Which way it ends up facing and which side takes the damage (Facing After Fall, TW p.68).
fn spin(b: &mut Battle, u: UnitId) -> &'static str {
    let die = b.pick_number(6);
    let (turn, side) = [(0, "front"), (1, "right"), (2, "right"), (3, "rear"), (4, "left"), (5, "left")][(die - 1) as usize];
    let was = hex_geometry::compass_to_facing(&b.units[u].facing).unwrap();
    b.units[u].facing = hex_geometry::facing_to_compass((was + turn) % 6).unwrap().to_string();
    let (nm, f) = (name(b, u), b.units[u].facing.clone());
    b.log(format!("    {}: facing after the slide: 1D6 {} -> {}, the damage strikes its {} (TW p.68).", nm, die, f, side));
    side
}

pub(crate) fn batter(b: &mut Battle, u: UnitId, damage: i64, side: &str, what: &str) {
    for g in ma::groupings(damage) {
        if b.is_destroyed(u) {
            return;
        }
        let nm = name(b, u);
        b.log(format!("    {}: {} to {}.", what, g, nm));
        crate::vehicle_crits::strike(b, u, g, DamageType::Impact, side, "", Default::default());
    }
    if damage > 0 && what != "Crash" {
        crate::carriers::shaken_about(b, u);
    }
}

/// `piloting_rolls::resolve_fall` for a vehicle, which does not fall: two levels or more down it takes a tenth of its tons for each level and one more
/// (TW p.151); less than that, nothing.
pub fn drop_down(b: &mut Battle, u: UnitId, levels: i64) {
    if levels < 2 || b.is_destroyed(u) {
        return;
    }
    let damage = pr::fall_damage(&b.units[u]) * (levels + 1);
    let nm = name(b, u);
    b.log(format!("    {} drops {} levels: {} damage in 5-point groups (TW p.151).", nm, levels, damage));
    let side = spin(b, u);
    batter(b, u, damage, side, "Drop");
}

/// A vehicle was pushed or slid into `label`: ground that bars it by water or liquid magma is the end of it (TW p.63, TO:AR p.35).
pub fn lost_in(b: &mut Battle, u: UnitId, label: &str) -> bool {
    let Some(v) = b.units[u].vehicle() else { return false };
    let info = &b.board.hexes[label];
    let magma = terrain_rules::magma_state(&info.features) == Some(MAGMA_LIQUID);
    let water = info.depth.unwrap_or(0) >= 1;
    if !(magma || water) || terrain_cost(info, v.motive, v.chassis).is_some() {
        return false;
    }
    let nm = name(b, u);
    b.units[u].destroyed = true;
    b.units[u].cause_of_death = Some(if magma { "Lost in liquid magma" } else { "Lost in deep water" }.into());
    b.log(format!("    {} goes into {} at {} - destroyed ({}).", nm, if magma { "liquid magma" } else { "deep water" }, label, if magma { "TO:AR p.35" } else { "TW p.63" }));
    true
}

/// The Driving Skill Roll for entering a hex after a facing change on pavement at Flank speed (TW p.62). True: it keeps the road.
pub fn skid_roll(b: &mut Battle, u: UnitId, moved: i64, at: &str) -> bool {
    let n = skid_modifier(moved);
    let modifier = pr::preexisting_modifier(&b.units[u]) + pr::special_case_modifier(&b.units[u]) + n;
    let nm = name(b, u);
    pr::name_psr(b, u, &[(&format!("{} hexes moved so far", moved), n)]);
    b.with_piloting(u, |b| pr::roll_psrs(b, 1, modifier, &format!("[Movement] {}: skid roll leaving {} after a turn on pavement (TW p.62)", nm, at)))
}

/// A hovercraft that turned at Flank speed is about to enter a hex (TW p.67): the hexes it sideslips, 0 when it holds its line. The roll has no modifier
/// of its own; the slip is the margin of failure, at most one hex less than it has moved so far.
pub fn sideslip_roll(b: &mut Battle, u: UnitId, moved: i64, at: &str) -> i64 {
    let boost = if b.units[u].vehicle().is_some_and(|v| v.flight.is_some_and(|f| f.boosting)) { 3 } else { 0 };
    let modifier = pr::preexisting_modifier(&b.units[u]) + pr::special_case_modifier(&b.units[u]) + boost;
    let nm = name(b, u);
    pr::name_psr(b, u, &[("jet booster", boost)]);
    let margin = b.with_piloting(u, |b| pr::roll_psrs_margin(b, 1, modifier, &format!("[Movement] {}: sideslip roll leaving {} after a turn at flank speed (TW p.67)", nm, at)));
    (-margin).clamp(0, (moved - 1).max(0))
}

/// The sideslip (TW pp.67-68): `far` hexes the way it was going before the turn, for no MP and no damage unless it hits something. Returns the hexes it
/// slid and whether that ended its move; the unit is left where it stops.
pub fn sideslip(b: &mut Battle, u: UnitId, dir: i64, far: i64, moved: i64) -> (i64, bool) {
    if b.units[u].airborne().is_some() {
        return crate::flight::sideslip(b, u, dir, far, moved);
    }
    let nm = name(b, u);
    b.log(format!("    {} SIDESLIPS {} hex{} (TW p.67).", nm, far, if far == 1 { "" } else { "es" }));
    let mut slid = 0;
    while slid < far {
        let here = b.units[u].hex.clone().unwrap();
        let Some(next) = ma::neighbour(&here, dir).filter(|n| b.board.hexes.contains_key(n)) else {
            off_board(b, u);
            return (slid, true);
        };
        let (h, n) = (b.board.hexes[&here].clone(), b.board.hexes[&next].clone());
        let drop = SURFACE.base(&h) - SURFACE.base(&n);
        if crate::hybrid_buildings::slides_in(b, u, &here, dir) {
            return (slid + 1, true);
        }
        if drop < 0 || (n.building && !h.building) {
            into_higher_ground(b, u, dir, &next);
            return (slid, true);
        }
        if let Some(other) = crate::domino::occupant(b, &next, &[u]) {
            if drop > 1 {
                crate::domino::displace_into_occupied(b, u, &next, dir, drop, "sideslipped");
                return (slid + 1, true);
            }
            if collide(b, u, other, moved) {
                return (slid + i64::from(b.units[u].hex.as_deref() == Some(next.as_str())), true);
            }
        }
        b.units[u].hex = Some(next.clone());
        slid += 1;
        b.log(format!("    {} slips into {}.", nm, next));
        if drop > 1 {
            drop_down(b, u, drop);
            return (slid, true);
        }
        if lost_in(b, u, &next) {
            return (slid, true);
        }
        let (motive, chassis) = b.units[u].vehicle().map(|v| (v.motive, v.chassis)).unwrap();
        if !is_paved(&n) && terrain_cost(&n, motive, chassis).is_none() {
            into_barred_ground(b, u, dir, &next);
            return (slid, true);
        }
        crate::hazards::enter_hex(b, u, &next, false, Some(&format!("slipped into {}", next)), false);
        if b.is_destroyed(u) {
            return (slid, true);
        }
    }
    let at = b.units[u].hex.clone().unwrap();
    let ended = crate::domino::occupant(b, &at, &[u]).is_some();
    if ended {
        crate::domino::fell_into_occupied(b, u, Some(dir));
    }
    (slid, ended)
}

/// It slides off the map, which is the end of it here as for a skid.
pub(crate) fn off_board(b: &mut Battle, u: UnitId) {
    let nm = name(b, u);
    b.units[u].destroyed = true;
    b.units[u].cause_of_death = Some("Skidded off the battlefield".into());
    b.log(format!("    {} slides off the battlefield (Core p.113).", nm));
}

/// It meets higher ground (or a wall) and stops in front of it: 1 point for every 20 tons (TW p.63).
fn into_higher_ground(b: &mut Battle, u: UnitId, dir: i64, next: &str) {
    let hurt = (b.units[u].mass.unwrap_or(0) + 19) / 20;
    let nm = name(b, u);
    b.log(format!("    {} slides into higher ground at {} and stops: {} damage (TW p.63).", nm, next, hurt));
    batter(b, u, hurt, struck_side(b, u, dir), "Collision");
}

/// It has slid into ground it may not enter: 1 point for every 5 tons, and it is stuck there for good (TW p.63).
fn into_barred_ground(b: &mut Battle, u: UnitId, dir: i64, next: &str) {
    let hurt = (b.units[u].mass.unwrap_or(0) + 4) / 5;
    let nm = name(b, u);
    b.log(format!("    {} slides into ground it cannot drive on at {}: {} damage, and it is immobile (TW p.63).", nm, next, hurt));
    batter(b, u, hurt, struck_side(b, u, dir), "Collision");
    if let Some(v) = b.units[u].vehicle_mut() {
        v.motive_gone = true;
        v.cruise_mp = 0;
    }
}

/// The skid (TW pp.62-64): half the hexes moved so far, the way it was going before the turn. Returns the hexes it slid; the unit is left where it stops.
pub fn skid(b: &mut Battle, u: UnitId, dir: i64, moved: i64) -> i64 {
    let nm = name(b, u);
    let turn = b.units[u].turn_number;
    if let Some(v) = b.units[u].vehicle_mut() {
        v.skidded_turn = Some(turn);
    }
    let fall = pr::fall_damage(&b.units[u]);
    let each = (fall + 1) / 2;
    let mut left = (moved + 1) / 2;
    b.log(format!("    {} SKIDS {} hex{} ({} damage, and {} for each hex; TW p.62).", nm, left, if left == 1 { "" } else { "es" }, fall, each));
    let mut owed = fall;
    let mut slid = 0;
    let (motive, chassis) = b.units[u].vehicle().map(|v| (v.motive, v.chassis)).unwrap();
    let mut side: Option<&'static str> = None;
    // what the slide owes so far, all at once (collisions break in on it)
    let mut settle = |b: &mut Battle, owed: &mut i64| {
        if *owed > 0 && !b.is_destroyed(u) {
            let s = *side.get_or_insert_with(|| spin(b, u));
            batter(b, u, *owed, s, "Skid");
        }
        *owed = 0;
    };
    while left > 0 {
        let here = b.units[u].hex.clone().unwrap();
        let Some(next) = ma::neighbour(&here, dir).filter(|n| b.board.hexes.contains_key(n)) else {
            off_board(b, u);
            return slid;
        };
        let (h, n) = (b.board.hexes[&here].clone(), b.board.hexes[&next].clone());
        let drop = SURFACE.base(&h) - SURFACE.base(&n);
        if crate::hybrid_buildings::slides_in(b, u, &here, dir) {
            slid += 1;
            break;
        }
        if drop < 0 || (n.building && !h.building) {
            settle(b, &mut owed);
            into_higher_ground(b, u, dir, &next);
            break;
        }
        if let Some(other) = crate::domino::occupant(b, &next, &[u]) {
            settle(b, &mut owed);
            if b.is_destroyed(u) {
                break;
            }
            if drop > 1 {
                crate::domino::displace_into_occupied(b, u, &next, dir, drop, "skidded");
                slid += 1;
                break;
            }
            if !collide(b, u, other, moved) {
                // it slides through (the hex is entered below)
            } else {
                if !b.is_destroyed(u) && b.units[u].hex.as_deref() == Some(next.as_str()) && !crate::carriers::attached(b, u) {
                    slid += 1;
                    batter(b, u, each, struck_side(b, u, dir), "Skid");
                }
                break;
            }
        }
        b.units[u].hex = Some(next.clone());
        slid += 1;
        if drop > 1 {
            // off the edge: no slide damage for this hex, the drop's instead
            owed += fall * (drop + 1);
            b.log(format!("    {} slides over a drop of {} levels into {}.", nm, drop, next));
            break;
        }
        if lost_in(b, u, &next) {
            return slid;
        }
        owed += each;
        match terrain_cost(&n, motive, chassis) {
            _ if is_paved(&n) => left -= 1,
            Some(extra) => left -= 1 + extra,
            None => {
                settle(b, &mut owed);
                into_barred_ground(b, u, dir, &next);
                break;
            }
        }
        crate::hazards::enter_hex(b, u, &next, false, Some(&format!("slid into {}", next)), false);
        if b.is_destroyed(u) {
            return slid;
        }
    }
    // a slide that ended in a hex another unit still holds: that unit is pushed on (as a 'Mech that falls there does, `domino::fell_into_occupied`)
    settle(b, &mut owed);
    if !b.is_destroyed(u) {
        crate::vehicle_crits::motive_roll(b, u, "front", 0, "it skidded, TW p.62");
        crate::vehicle_crits::end_of_phase(b, u);
        crate::domino::fell_into_occupied(b, u, Some(dir));
    }
    slid
}

/// The side of the vehicle that meets what it slides into, heading `dir` (TW p.63).
pub(crate) fn struck_side(b: &Battle, u: UnitId, dir: i64) -> &'static str {
    let f = hex_geometry::compass_to_facing(&b.units[u].facing).unwrap();
    let r = (dir - f).rem_euclid(6);
    if b.units[u].vehicle().is_some_and(|v| v.six_sided()) { crate::attack_resolution::side_of_six(r) } else { crate::attack_resolution::side_by_relative_hexside(r) }
}

/// The unintentional charge a slide makes on the unit in its way (TW p.63). True when the slide ends there. (Avoiding it, TW p.64, where the unit
/// struck may take its whole move at once, is not built: BACKLOG.)
pub(crate) fn collide(b: &mut Battle, u: UnitId, other: UnitId, moved: i64) -> bool {
    let (a, t) = (name(b, u), name(b, other));
    let xy = |b: &Battle, x: UnitId| hex_geometry::parse_hex_label(b.units[x].hex.as_deref().unwrap()).unwrap();
    let tmm = crate::attack_resolution::target_tmm(&b.units[other]);
    let terrain = ma::terrain_modifier(b, xy(b, u), xy(b, other));
    let tn = b.units[u].piloting + crate::combat::mode_to_amm("Run") + tmm + terrain + 3;
    let roll = b.roll_2d6();
    let hit = tn <= 12 && roll >= tn;
    b.log(format!("    {} slides at {}: needs {} (driving {} + flank 2 + target {} + terrain {} + 3 unintended), rolled {} -> {} (TW p.63).", a, t, tn, b.units[u].piloting, tmm, terrain, roll, if hit { "HIT" } else { "miss" }));
    if !hit {
        return false;
    }
    b.units[u].move_mode = "Run".into();
    b.units[u].move_fc = moved;
    pr::snapshot_pre_attack_phase(&mut b.units[other]);
    let c = crate::charge::resolve_damage(b, u, other);
    let dead = b.is_destroyed(other);
    let mut triggers = crate::charge::resolve_displacement(b, &c);
    let mine = triggers.shift_remove(&t).unwrap_or_default();
    b.with_piloting(other, |b| pr::resolve_attack_phase_psr(b, other, &mine));
    !dead
}

/// A pick of `mode` that cost `spent` MP used the road bonus (TW p.61).
pub fn uses_road_bonus(m: &Mech, mode: &str, spent: i64) -> bool {
    (m.vehicle().is_some() || crate::convert::rolls(m) && !crate::convert::changing(m)) && spent > if mode == "Walk" { compute_walk_mp(m) } else { compute_running_mp(m) }
}

/// May `m` come down from a jump in this hex? A vehicle only where its motive type could drive (TO:AUE p.161); a 'Mech anywhere it can stand.
pub fn may_land(m: &crate::mech_state::Mech, info: &Hex) -> bool {
    if (info.interior || crate::buildings::is_civilian(info)) && !crate::buildings::walks_in(m) {
        return false; // nobody jumps into a building, and a civilian roof holds nobody (Core p.132)
    }
    if let Some(d) = m.infantry() {
        return crate::infantry::may_stand(d, info);
    }
    m.vehicle().is_none_or(|v| is_paved(info) || terrain_cost(info, v.motive, v.chassis).is_some())
}

/// A jumping vehicle has come down (TO:AUE p.161): every jump asks for a roll on the Motive System Damage Table, with modifiers of its own by motive
/// type instead of the usual ones, and 1 more in rough ground, woods or jungle.
pub fn landing(b: &mut Battle, u: UnitId) {
    let Some(v) = b.units[u].vehicle() else { return };
    let kind = v.motive.jump_landing_modifier();
    let Some(info) = b.units[u].hex.as_ref().and_then(|h| b.board.hexes.get(h)) else { return };
    let hard = ["woods", "jungle", "rough"].iter().any(|f| info.features.has(f));
    crate::vehicle_crits::motive_roll_with(b, u, &[(kind, "landing"), (i64::from(hard), "rough or wooded ground")], "landing from a jump, TO:AUE p.161");
}
