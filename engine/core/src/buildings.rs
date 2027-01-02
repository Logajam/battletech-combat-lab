//! BUILDINGS BY THE CORE RULES (Core Rulebook pp.130-137, quads p.239, superheavies p.241), switch CORE_BUILDINGS, off by default (the owner,
//! 2026-12-22: "Core rule compliant, which works with mechs only, with other units not being able to enter buildings"). With the switch off
//! a building is what it was: high ground nobody enters and nothing damages (`terrain_rules::prepare_board`, PASSIVE_BUILDINGS).
//!
//! WHERE A 'MECH IS. A building's hex holds two places: its ROOF, which is the hex itself ("0810", at the roof's level, as before), and its
//! INSIDE, a place of its own ("0810i", at ground level: `hex_geometry::INSIDE_X`, `Hex::interior`), because the rules themselves count the two
//! as separate hexes for stacking (p.132). A unit's `hex` says which. So everything that asks for a unit's level, who stands where or which
//! places a move can end in works for both without knowing about buildings. More floors (the later house rule) are more such places.
//!
//! WHAT HAPPENS TO A BUILDING. It has no damage record: whoever does its Threshold or more to it in one phase rolls a DESTROY CHECK (p.135), and so
//! does a failed forced entry (p.132), a displacement into it (p.133) and a 'Mech too heavy for the roof (p.134). A check that succeeds brings the
//! hex down: at once in the Movement Phase or by displacement, at the end of the phase for an attack (p.137).
//!
//! THE MAP FILES give a Total Warfare type and Construction Factor, not a Core class: `class_of` (switch BUILDING_CLASSES).
use crate::battle::{Battle, UnitId};
use crate::board_parser::{Board, Hex};
use crate::hex_geometry::{self, ground_label, inside_label, is_inside_label};
use crate::los::Height;
use crate::mech_state::*;
use crate::piloting_rolls as pr;
use serde_json::{json, Value};

/// More MP to enter any building at ground level (p.132); a superheavy does not pay it (p.241).
pub const ENTRY_MP: i64 = 1;
/// The forced entry roll's own modifier (p.132).
pub const ENTRY_PSR: i64 = 1;
/// To hit a target wholly inside a building (p.136).
pub const INSIDE_MODIFIER: i64 = 2;
/// Each weight class a 'Mech is over a roof's support limit, on the Destroy Check roll (p.134).
pub const OVERLOAD_PER_CLASS: i64 = 2;
/// A civilian building this high leaves rubble (p.136).
pub const CIVILIAN_RUBBLE_LEVELS: i64 = 4;

/// The Core classes (p.130), weakest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Class {
    Civilian,
    Light,
    Medium,
    Heavy,
    Hardened,
    CastleBrian,
}

impl Class {
    pub const ALL: [Class; 6] = [Class::Civilian, Class::Light, Class::Medium, Class::Heavy, Class::Hardened, Class::CastleBrian];

    /// 0 civilian, 1 light ... 4 hardened, 5 Castle Brian: also the heaviest weight class its roof holds (Buildings Table, p.131: light 1 ...
    /// assault 4, superheavy 5; a civilian roof holds nobody) and the lightest one that can force its way in (none into a Castle Brian).
    pub fn rank(self) -> i64 {
        self as i64
    }
    /// Damage from one attacker in one phase that calls for a Destroy Check (p.131); a civilian building falls to any (p.130).
    pub fn threshold(self) -> i64 {
        [1, 8, 10, 14, 16, 20][self as usize]
    }
    /// Destroy Check target number (p.131).
    pub fn destroy_tn(self) -> i64 {
        [2, 7, 9, 10, 11, 13][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["civilian", "light", "medium", "heavy", "hardened", "Castle Brian"][self as usize]
    }
    pub fn from_name(s: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.name() == s)
    }
}

/// The building on a hex. The same on the hex and on the place inside it; taken off both when it is destroyed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Building {
    pub class: Class,
    /// its own height in levels, without the ground's
    pub levels: i64,
    /// a wall or turret hex: the roof as any other, but nobody walks into it at ground level (p.131)
    pub wall: bool,
    /// the map file's Total Warfare type, 1 light to 4 hardened: what its walls keep from infantry inside (HYBRID_BUILDINGS, TW p.172)
    pub kind: i64,
}

impl Building {
    /// May a 'Mech whose forced entry reaches class `entry` walk in (p.131, `Limit::entry`)? A civilian building always (it falls, p.132);
    /// never a wall (p.131) or a Castle Brian (p.133).
    pub fn can_be_forced(&self, entry: i64) -> bool {
        !self.wall && self.class != Class::CastleBrian && self.class.rank() <= entry
    }
    pub fn to_json(&self) -> Value {
        json!({"class": self.class.name(), "levels": self.levels, "wall": self.wall, "kind": self.kind})
    }
    pub fn from_json(v: &Value) -> Building {
        Building { class: Class::from_name(v["class"].as_str().unwrap()).unwrap(), levels: v["levels"].as_i64().unwrap(), wall: v["wall"].as_bool().unwrap_or(false), kind: v["kind"].as_i64().unwrap_or(1) }
    }
    /// "medium building" / "hardened wall"
    pub fn text(&self) -> String {
        format!("{} {}", self.class.name(), if self.wall { "wall" } else { "building" })
    }
}

/// What one 'Mech may do with buildings, part of its movement limits (`terrain_rules::GroundLimit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Limit {
    /// the strongest class it can force its way into, as `Class::rank`: its weight class, one more with working triple-strength myomer (p.133)
    pub entry: i64,
    /// its weight class for a roof: a quad counts as one lighter (p.239)
    pub weight: i64,
    pub tons: i64,
    /// HYBRID_BUILDINGS: a WiGE passes over a building as over any ground (hybrid_buildings.rs)
    pub over: bool,
    /// HYBRID_BUILDINGS: the MP down from its floor, paid before its first step out (`hybrid_buildings::way_down`); staying costs nothing
    pub down: i64,
}

/// What a mover that never goes into a building has: no class, not even a civilian one (whose rank is 0).
pub const NEVER: i64 = -1;

impl Default for Limit {
    fn default() -> Limit {
        Limit { entry: NEVER, weight: 0, tons: 0, over: false, down: 0 }
    }
}

/// Does this unit go into buildings at all? Only a 'Mech (the owner, 2026-12-22: "works with mechs only, with other units not being able to enter
/// buildings"). Infantry that clings to a 'Mech is carried in with it, and may be shaken off in there; it walks out like anywhere else.
///
/// With HYBRID_BUILDINGS on, other units too (hybrid_buildings.rs).
pub fn goes_in(m: &Mech) -> bool {
    walks_in(m) || crate::hybrid_buildings::goes_in(m)
}

/// A 'Mech on its legs, which goes in by all of Core's rules (nor a QuadVee on its tracks or an AirMech in the air).
pub fn walks_in(m: &Mech) -> bool {
    !crate::convert::driven(m)
}

/// Does `u` put its weight on what it stands on? Not in the air, and not while it rides on somebody.
fn rests(b: &Battle, u: UnitId) -> bool {
    b.units[u].airborne().is_none() && !crate::carriers::attached(b, u)
}

pub fn limit_of(m: &Mech) -> Limit {
    let tons = m.mass.unwrap_or(0);
    let class = crate::grapple::weight_class(tons).max(1);
    if !goes_in(m) {
        return Limit { entry: NEVER, weight: class, tons, over: m.indoors && m.vehicle().is_some_and(|v| v.motive == crate::unit_kind::Motive::Wige), down: 0 };
    }
    if m.infantry().is_some() || m.proto().is_some() {
        // no weight limit for them (TW p.168), and infantry weighs nothing on a roof (the owner, 2026-12-23)
        return Limit { entry: Class::Hardened.rank(), weight: if m.proto().is_some() { 1 } else { 0 }, tons, over: false, down: crate::hybrid_buildings::way_down(m) };
    }
    Limit { entry: class + if m.tsm_active { 1 } else { 0 }, weight: if is_quad(m) { (class - 1).max(1) } else { class }, tons, over: false, down: 0 }
}

// ---- the map --------------------------------------------------------------------------------------------------------

fn number(h: &Hex, name: &str) -> Option<i64> {
    h.features.first_param(name).and_then(|s| s.trim().parse().ok())
}

/// The Core class of a map file's building. Map files are MegaMek's: a Total Warfare type (1 light, 2 medium, 3 heavy, 4 hardened, 5 wall), a
/// Construction Factor, and sometimes a kind (`bldg_class` 1 hangar, 2 fortress, 3 gun emplacement). The two books' classes of the same NAME are
/// about one step apart in STRENGTH: a Core light roof holds 35 tons, a Total Warfare light building at most 15, and Total Warfare's medium 40.
///
/// `by` "strength": the class whose roof holds what this Construction Factor holds (it is the tons a level bears), so CF 1-15 civilian, 16-40
/// light, 41-65 medium, 66-90 heavy, 91 and up hardened. A fortress stands double (TO:AR p.113: it takes half damage). "name": light is light.
pub fn class_of(h: &Hex, by: &str) -> Class {
    let kind = number(h, "building").unwrap_or(1).clamp(1, 5);
    if by == "name" {
        return [Class::Light, Class::Medium, Class::Heavy, Class::Hardened, Class::Hardened][kind as usize - 1];
    }
    let cf = number(h, "bldg_cf").filter(|c| *c > 0).unwrap_or([15, 40, 90, 120, 120][kind as usize - 1]);
    match cf * if number(h, "bldg_class") == Some(2) { 2 } else { 1 } {
        ..=15 => Class::Civilian,
        16..=40 => Class::Light,
        41..=65 => Class::Medium,
        66..=90 => Class::Heavy,
        _ => Class::Hardened,
    }
}

/// Sets the Core rules up on a board `terrain_rules::prepare_board` has prepared (roofs at their level): each building gets its class, and
/// the place inside it is added after the map's own hexes. A gun emplacement is a turret hex, so a wall (p.131).
pub fn prepare(board: &mut Board, by: &str) {
    let mut places: Vec<(String, Hex)> = Vec::new();
    for (label, h) in board.hexes.iter_mut() {
        let levels = h.level - h.ground_level.unwrap_or(h.level);
        if !h.building || levels < 1 || h.interior {
            continue;
        }
        let bld = Building { class: class_of(h, by), levels, wall: number(h, "building") == Some(5) || number(h, "bldg_class") == Some(3), kind: number(h, "building").unwrap_or(1).clamp(1, 4) };
        h.bld = Some(bld);
        let mut f = h.features.clone();
        f.0.retain(|k, _| !(k.starts_with("bldg_") || matches!(k.as_str(), "building" | "road" | "road_fluff" | "pavement" | "fire")));
        let mut place = Hex::new(h.ground_level.unwrap(), f);
        place.impassable = h.impassable;
        place.bld = Some(bld);
        place.interior = true;
        places.push((inside_label(label), place));
    }
    board.interiors = !places.is_empty();
    board.hexes.extend(places);
    board.grid = Default::default();
    board.psr_terrain = Default::default();
    board.hazard_terrain = Default::default();
}

/// The building standing in the hex of `label` (its roof or its inside), if any.
pub fn at(board: &Board, label: &str) -> Option<Building> {
    if !board.interiors {
        return None;
    }
    board.hexes.get(ground_label(label)).and_then(|h| h.bld)
}

pub fn is_civilian(h: &Hex) -> bool {
    h.bld.is_some_and(|b| b.class == Class::Civilian)
}

// ---- sight and cover -------------------------------------------------------------------------------------------------

/// Core p.135: a 'Mech inside a building of two levels or more cannot see one on the roof of that hex, or of an adjacent building two levels or
/// more high, nor be seen from there.
pub fn roof_hides(a: (i64, i64), a_info: &Hex, t: (i64, i64), t_info: &Hex) -> bool {
    let tall = |h: &Hex| h.bld.is_some_and(|b| b.levels >= 2);
    a_info.interior != t_info.interior && tall(a_info) && tall(t_info) && crate::los::hex_distance(a, t) <= 1
}

/// What the building it is inside does for a 'Mech of this height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shelter {
    None,
    /// taller than the building: partial cover (p.136, a standing 'Mech in a Level 1 building; p.241, a standing superheavy in a Level 2 one)
    Partial,
    /// wholly inside (p.136)
    Inside,
}

pub fn shelter(h: &Hex, height: Height) -> Shelter {
    match h.bld {
        Some(b) if h.interior && b.levels >= height.levels => Shelter::Inside,
        Some(b) if h.interior && height.standing && b.levels == height.levels - 1 => Shelter::Partial,
        _ => Shelter::None,
    }
}

fn shelter_of(b: &Battle, u: UnitId) -> Shelter {
    match b.units[u].hex.as_ref().filter(|_| b.board.interiors).and_then(|l| b.board.hexes.get(l)) {
        Some(h) => shelter(h, crate::attack_resolution::los_height(&b.units[u])),
        None => Shelter::None,
    }
}

/// The part of `u`'s own building in an attack that does not trace a line to it (indirect with no spotter, p.70): +2 wholly inside.
pub fn inside_modifier(b: &Battle, u: UnitId) -> i64 {
    if shelter_of(b, u) == Shelter::Inside { INSIDE_MODIFIER } else { 0 }
}

/// Does `u` stand half in, half out of the building it is in (partial cover against every attack, indirect ones too: pp.66, 70, 136)?
pub fn half_inside(b: &Battle, u: UnitId) -> bool {
    shelter_of(b, u) == Shelter::Partial
}

// ---- who fits where --------------------------------------------------------------------------------------------------

/// The other place of the same building that `u` standing where it is leaves no room in: a Level 1 building holds one 'Mech, inside or on the
/// roof (p.132), and a superheavy standing inside a Level 1 or 2 building reaches through its roof (p.241).
pub fn also_full(b: &Battle, u: UnitId) -> Option<String> {
    if !rests(b, u) || crowds(b) {
        return None;
    }
    let label = b.units[u].hex.as_deref()?;
    let bl = at(&b.board, label)?;
    let through = is_superheavy(&b.units[u]) && !b.units[u].prone && is_inside_label(label);
    (bl.levels == 1 || (bl.levels == 2 && through)).then(|| if is_inside_label(label) { ground_label(label).to_string() } else { inside_label(label) })
}

/// Do several units share a hex here, by elevation (hex_share.rs)? Then the two places of a building need no rule of their own: a 'Mech inside a Level 1
/// building takes up its roof's level too.
fn crowds(b: &Battle) -> bool {
    crate::hybrid_buildings::on(b) && !crate::hex_share::mechs_only(b)
}

/// The places `u` may not end a move in because of who stands in the other place of the same building (p.132, p.241): the other half of every
/// building another unit fills, and, for a superheavy, the inside of a Level 1 or 2 building with a 'Mech on its roof.
pub fn closed_to(b: &Battle, u: UnitId) -> Vec<String> {
    if crowds(b) || b.units[u].airborne().is_some() || b.units[u].vehicle().is_some_and(|v| v.flight.is_some()) {
        return Vec::new(); // it passes over them (hex_share.rs counts who is at its own elevation)
    }
    let big = is_superheavy(&b.units[u]);
    (0..b.units.len())
        .filter(|&o| o != u && !b.units[o].destroyed)
        .filter_map(|o| {
            let label = b.units[o].hex.as_deref()?;
            also_full(b, o).or_else(|| (big && !is_inside_label(label) && at(&b.board, label).is_some_and(|x| x.levels == 2)).then(|| inside_label(label)))
        })
        .collect()
}

/// May `u` start the battle at hex `label`? Not on a roof that would not hold it (p.134): a unit is placed, it does not test the roof first.
pub fn may_start(b: &Battle, u: UnitId, label: &str) -> bool {
    b.units[u].airborne().is_some() || at(&b.board, label).is_none_or(|bl| bl.class != Class::Civilian && limit_of(&b.units[u]).weight <= bl.class.rank())
}

/// `u` walks onto the board from off it at edge hex `label` (Core p.37, p.224): the place it comes to and the MP of that step, or None when it
/// cannot. A building there is entered at ground level, like any other ground move (p.132); its roof is for jumpers. (Without CORE_BUILDINGS a
/// walk-on may land on the roof: the owner, 2026-12-18, `terrain_rules::walk_on_cost`.) Anything but a 'Mech comes on beside a building or over it.
pub fn walk_on(b: &Battle, u: UnitId, label: &str) -> Option<(String, i64)> {
    let place = entry_place(b, u, label)?;
    let cost = crate::terrain_rules::walk_on_cost(b.board.hexes.get(&place)?, entry_limit(&b.units[u]), false)?;
    Some((place, cost))
}

/// `walk_on` for a unit with `run` MP to spend: what it can afford, infantry's Minimum Movement included (`move_options::way_on`).
pub fn way_on(b: &Battle, u: UnitId, label: &str, run: i64) -> Option<(String, i64)> {
    let place = entry_place(b, u, label)?;
    let cost = crate::move_options::way_on(&b.units[u], b.board.hexes.get(&place)?, run)?;
    Some((place, cost))
}

fn entry_place(b: &Battle, u: UnitId, label: &str) -> Option<String> {
    if at(&b.board, label).is_none() || b.units[u].airborne().is_some() {
        return Some(label.to_string());
    }
    goes_in(&b.units[u]).then(|| inside_label(label))
}

/// The label a unit really stands at after a move to `label`: the hex itself once the building it went into is gone.
pub fn settled(b: &Battle, label: &str) -> String {
    if is_inside_label(label) && at(&b.board, label).is_none() { ground_label(label).to_string() } else { label.to_string() }
}

// ---- what a move risks (for the bots' searches) ----------------------------------------------------------------------

fn chance(tn: i64) -> f64 {
    (2..=12).filter(|r| *r >= tn).map(|r: i64| (6 - (7 - r).abs()) as f64 / 36.0).sum()
}

/// The damage to expect from a step onto a roof too weak for the 'Mech (p.134): the chance it gives way times the fall.
pub fn roof_hazard(_from: Option<&Hex>, to: &Hex, limit: &Limit) -> f64 {
    let Some(bl) = to.bld.filter(|_| !to.interior) else { return 0.0 };
    let over = limit.weight - bl.class.rank();
    if bl.class == Class::Civilian || over <= 0 {
        return 0.0;
    }
    chance(bl.class.destroy_tn() - OVERLOAD_PER_CLASS * over) * ((limit.tons + 9).div_euclid(10) * (bl.levels + 1)) as f64
}

// ---- careful entry ---------------------------------------------------------------------------------------------------

/// CAREFUL ENTRY (p.133): the whole move of a 'Mech that runs, into the building hex straight in front of it, any class but a Castle Brian,
/// with no roll. Its state is (inside, same facing, 1 hex, Run, every running MP): a forced entry is never told apart from it at that cost,
/// and never better. None: nothing there to enter so, or not enough MP. A superheavy cannot (p.241).
pub fn careful_entry(b: &Battle, u: UnitId, start: (i64, i64), facing: i64, run: i64) -> Option<crate::move_options::StateKey> {
    if !b.board.interiors || run < 1 || is_superheavy(&b.units[u]) || !walks_in(&b.units[u]) {
        return None;
    }
    let (dx, dy) = hex_geometry::FACING_DELTAS[facing as usize];
    let g = hex_geometry::ground(start);
    let to = b.board.step_xy(start, (g.0 + dx, g.1 + dy));
    let info = b.board.info_xy(to.0, to.1).filter(|h| h.interior && !is_civilian(h))?;
    if crate::ranged_combat::blocked_set(&b.units[u].blocked_hex).contains(&to) {
        return None;
    }
    let mut limit = crate::mech_state::ground_limit(&b.units[u]);
    limit.buildings.entry = Class::Hardened.rank();
    let cost = crate::terrain_rules::step_cost(b.board.info_xy(start.0, start.1), info, limit, false)?;
    (cost <= run).then_some((to.0, to.1, facing, 1, "Run", run))
}

/// Is this pick a careful entry (`careful_entry`)? Only as the whole of a move: not after a stand, a fall or an entry onto the board.
pub fn is_careful(b: &Battle, u: UnitId, pick: &crate::ranged_combat::Pick, whole_move: bool) -> bool {
    if !whole_move || !is_inside_label(&pick.hex) || pick.mode != "Run" || pick.fc != 1 || pick.charge || b.buildings.on_purpose == Some(u) {
        return false;
    }
    let Some((x, y, f)) = b.units[u].hex.as_deref().and_then(|h| hex_geometry::state_from_label(h, &b.units[u].facing).ok()) else { return false };
    careful_entry(b, u, (x, y), f, compute_running_mp(&b.units[u])).is_some_and(|k| {
        Some((k.0, k.1)) == hex_geometry::parse_hex_label(&pick.hex).ok() && hex_geometry::compass_to_facing(&pick.facing) == Ok(k.2) && k.5 == pick.mp_spent
    })
}

// ---- the building's part of a phase ----------------------------------------------------------------------------------

/// What a battle remembers about its buildings between an attack and the end of its phase, and which have come down.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// this phase's damage: (attacker, hex, damage), in the order it landed
    pub hits: Vec<(UnitId, String, i64)>,
    /// who hit which building in the phase before this one: a person whose weapons did is asked for a blow at it too
    pub last: Vec<(UnitId, String)>,
    /// hexes whose Destroy Check has succeeded, waiting for the end of the phase
    pub doomed: Vec<String>,
    /// hexes that held a building and no longer do (for the page's map)
    pub down: Vec<String>,
    /// whose attack is being resolved, for a leg hit that strikes the target's cover
    pub shooter: Option<UnitId>,
    /// the unit an area-effect round was aimed at, when the caller of `artillery::area_strike` has not dealt with it itself (on a roof or not)
    pub burst_on: Option<UnitId>,
    /// a unit whose player means its forced entries to fail this move, to bring the building down (p.132)
    pub on_purpose: Option<UnitId>,
    /// units thrown this phase against a wall that held: a fall from it is one level deeper (p.131)
    pub at_wall: Vec<UnitId>,
    /// HYBRID_BUILDINGS: the attack being resolved is on infantry inside a building
    pub walls: Option<crate::hybrid_buildings::Walls>,
}

fn name(b: &Battle, u: UnitId) -> String {
    b.units[u].side_name.clone().unwrap_or_default()
}

/// `attacker` does `damage` (or puts heat) to the building in the hex of `label` this phase; what comes of it waits for `end_of_phase`.
pub fn strike(b: &mut Battle, attacker: UnitId, label: &str, damage: i64) {
    let Some(bl) = at(&b.board, label) else { return };
    let label = ground_label(label).to_string();
    b.log(format!("      The {} in {} takes {} damage.", bl.text(), label, damage));
    b.buildings.hits.push((attacker, label, damage));
}

/// A leg hit on `target` strikes its partial cover (p.66): when that cover is a building it takes the damage (pp.135-136).
pub fn cover_struck(b: &mut Battle, target: UnitId, damage: i64) {
    let Some(attacker) = b.buildings.shooter.filter(|_| b.board.interiors) else { return };
    let own = b.units[target].hex.clone().unwrap_or_default();
    if half_inside(b, target) {
        return strike(b, attacker, &own, damage);
    }
    if let Some(l) = covering(b, attacker, target) {
        strike(b, attacker, &l, damage);
    }
}

/// A leg was hit with no cover to stop it: a civilian building standing where a hill would have covered them is destroyed by the shot (p.135).
pub fn leg_hit_uncovered(b: &mut Battle, target: UnitId) {
    let Some(attacker) = b.buildings.shooter.filter(|_| b.board.interiors) else { return };
    if b.units[target].prone {
        return;
    }
    if let Some(l) = covering(b, attacker, target) {
        if at(&b.board, &l).is_some_and(|bl| bl.class == Class::Civilian) {
            b.log(format!("      The shot passed through the civilian building in {}: it comes down at the end of the phase (p.135).", l));
            b.buildings.hits.push((attacker, l, 1));
        }
    }
}

/// The building next to the target, on the line of fire, one level (a superheavy's two) above its feet: what gives it partial cover (p.66).
fn covering(b: &Battle, attacker: UnitId, target: UnitId) -> Option<String> {
    let xy = |u: UnitId| b.units[u].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok());
    let (a, t) = (xy(attacker)?, xy(target)?);
    let (ah, th) = (crate::attack_resolution::los_height(&b.units[attacker]), crate::attack_resolution::los_height(&b.units[target]));
    let trace = crate::los::trace_los_path(a, t, &b.board, ah, th).ok()?;
    let n = trace.steps.len();
    if n < 3 || !trace.result.los {
        return None;
    }
    let near = trace.steps[n - 2].hex;
    let (h, feet) = (b.board.info_xy(near.0, near.1)?, b.board.info_xy(t.0, t.1)?.level);
    (h.bld.is_some() && h.level == feet + th.levels - 1 && b.board.info_xy(a.0, a.1)?.level + ah.levels <= feet + th.levels).then(|| hex_geometry::hex_label(near.0, near.1).ok()).flatten()
}

/// The Destroy Check modifier for one attacker's damage in the phase (p.135): 21-30 +1, 31-40 +2, and so on.
pub fn damage_modifier(damage: i64) -> i64 {
    ((damage - 1).div_euclid(10) - 1).max(0)
}

/// 2D6 + `bonus` against the class's number (p.135). True: the building is destroyed (the caller brings it down).
pub fn destroy_check(b: &mut Battle, label: &str, bonus: i64, why: &str) -> bool {
    let Some(bl) = at(&b.board, label) else { return false };
    let label = ground_label(label).to_string();
    let (tn, roll) = (bl.class.destroy_tn(), b.roll_2d6());
    let gone = roll + bonus >= tn;
    b.log(format!(
        "    [Building] Destroy Check, {} in {} ({}): needs {}, rolled {}{} -> {} (p.135).",
        bl.text(),
        label,
        why,
        tn,
        roll,
        if bonus != 0 { format!(" + {} = {}", bonus, roll + bonus) } else { String::new() },
        if gone { "DESTROYED" } else { "it stands" }
    ));
    b.ev("BUILDING_CHECK").what(&label).tn(tn).roll(roll).ok(gone).sub(bl.class.name()).n(bonus).emit(b);
    gone
}

/// The end of an attack phase (pp.135, 137): each attacker's damage against each building it hurt, then every building that did not stand
/// comes down. Damage that did not bring it down is gone.
pub fn end_of_phase(b: &mut Battle) {
    if !b.board.interiors {
        return;
    }
    let hits = std::mem::take(&mut b.buildings.hits);
    b.buildings.last = hits.iter().map(|h| (h.0, h.1.clone())).collect();
    let mut sums: Vec<(UnitId, String, i64)> = Vec::new();
    for (a, l, d) in hits {
        match sums.iter_mut().find(|s| s.0 == a && s.1 == l) {
            Some(s) => s.2 += d,
            None => sums.push((a, l, d)),
        }
    }
    for (a, label, dmg) in sums {
        let Some(bl) = at(&b.board, &label) else { continue };
        if b.buildings.doomed.contains(&label) {
            continue;
        }
        let who = name(b, a);
        if bl.class == Class::Civilian {
            b.log(format!("    [Building] {} hit the civilian building in {}: DESTROYED (p.130).", who, label));
            b.buildings.doomed.push(label);
        } else if dmg < bl.class.threshold() {
            b.log(format!("    [Building] {} did {} to the {} in {}, under its Threshold of {}: no check (p.135).", who, dmg, bl.text(), label, bl.class.threshold()));
        } else if destroy_check(b, &label, damage_modifier(dmg), &format!("{} did {} damage", who, dmg)) {
            b.buildings.doomed.push(label);
        }
    }
    for label in std::mem::take(&mut b.buildings.doomed) {
        collapse(b, &label);
    }
    b.buildings.at_wall.clear();
}

// ---- coming down -----------------------------------------------------------------------------------------------------

/// The building in the hex of `label` is destroyed (pp.136-137): the hex is its ground again, with rubble; whoever was inside takes the levels
/// above it, then whoever stood on the roof falls all of them (onto the one inside, when there is one). Fire and smoke in it go out.
pub fn collapse(b: &mut Battle, label: &str) {
    let label = ground_label(label).to_string();
    let Some(bl) = at(&b.board, &label) else { return };
    let within = inside_label(&label);
    let mut inside: Vec<UnitId> = Vec::new();
    let mut roof: Vec<UnitId> = Vec::new();
    for u in 0..b.units.len() {
        if !b.is_destroyed(u) && rests(b, u) {
            match b.units[u].hex.as_deref() {
                Some(h) if h == within => inside.push(u),
                Some(h) if h == label => roof.push(u),
                _ => {}
            }
        }
    }
    let rubble = bl.class != Class::Civilian || bl.levels >= CIVILIAN_RUBBLE_LEVELS;
    {
        let h = b.board.hexes.get_mut(&label).unwrap();
        h.level = h.ground_level.take().unwrap_or(h.level);
        h.building = false;
        h.bld = None;
        h.smoke = None;
        h.features.0.retain(|k, _| !(k == "building" || k.starts_with("bldg_") || k == "fire"));
        if rubble {
            h.features.0.insert("rubble".to_string(), vec!["1".to_string()]);
        }
        let i = b.board.hexes.get_mut(&within).unwrap();
        i.bld = None;
    }
    b.fires.shift_remove(&label);
    b.smoky.shift_remove(&label);
    b.board_changed();
    b.buildings.down.push(label.clone());
    b.log(format!("    [Building] The {} in {} comes down{} (p.136).", bl.text(), label, if rubble { ": rubble" } else { "" }));
    b.ev("BUILDING_DOWN").what(&label).n(bl.levels).sub(bl.class.name()).emit(b);
    let floors: Vec<i64> = inside.iter().map(|&u| std::mem::take(&mut b.units[u].floor)).collect();
    for &u in &inside {
        b.units[u].hex = Some(label.clone());
    }
    if bl.class == Class::Civilian {
        for (&u, &f) in inside.iter().zip(&floors).filter(|_| crate::hybrid_buildings::on(b)).collect::<Vec<_>>() {
            if b.units[u].infantry().is_some() {
                crate::hybrid_buildings::buried(b, u, bl.class, bl.levels, f);
            }
        }
        return; // no harm to a 'Mech (p.136); none can stand on its roof
    }
    for (&u, &f) in inside.iter().zip(&floors) {
        if crate::hybrid_buildings::climbs(&b.units[u]) && b.units[u].infantry().is_some() {
            crate::hybrid_buildings::buried(b, u, bl.class, bl.levels, f);
            continue;
        }
        let above = bl.levels - f - crate::attack_resolution::los_height(&b.units[u]).levels;
        let nm = name(b, u);
        if above <= 0 {
            b.log(format!("      It falls around {}, which is as tall as it was: no damage (p.136).", nm));
            continue;
        }
        let damage = bl.class.threshold() / 2 * above;
        b.log(format!("      {} is under {} level{} of it: {} damage ({} a level, p.137).", nm, above, if above == 1 { "" } else { "s" }, damage, bl.class.threshold() / 2));
        crate::hazards::with_damage_psr(b, u, &mut |b: &mut Battle| rain(b, u, damage));
        if f > 0 && !b.is_destroyed(u) {
            pr::resolve_fall(b, u, "the floor under it came down", f, None);
        }
    }
    for u in roof {
        // (nobody falls on infantry, and infantry falls on nobody: TW p.152)
        let men = |b: &Battle, u: UnitId| crate::hybrid_buildings::on(b) && b.units[u].infantry().is_some();
        let under = inside.iter().copied().find(|i| !men(b, u) && !men(b, *i) && !b.is_destroyed(*i) && b.units[*i].hex.as_deref() == Some(label.as_str()));
        let nm = name(b, u);
        b.log(format!("      {} falls {} level{} with the roof (p.137).", nm, bl.levels, if bl.levels == 1 { "" } else { "s" }));
        match under {
            // one level is no accidental fall from above (that takes two, p.116); nobody is under the roof of a Level 1 building
            Some(t) if bl.levels >= 2 => crate::domino::falls_onto(b, u, t, &label, bl.levels),
            _ => b.with_piloting(u, |b| pr::resolve_fall(b, u, "the building under it came down", bl.levels, None)),
        }
        // more than the hex holds: somebody has to make way (TW p.177)
        if crowds_at(b) && !b.is_destroyed(u) && b.units[u].hex.as_deref() == Some(label.as_str()) {
            crate::domino::fell_into_occupied(b, u, None);
        }
    }
}

/// Is this a battle where a fallen roof may leave too many in one hex?
fn crowds_at(b: &Battle) -> bool {
    crate::hybrid_buildings::on(b) && !crate::hex_share::mechs_only(b)
}

/// Collapse damage: 5-point groupings on the Hit Location Table, from the front; falling damage and physical damage at once (p.137), which is
/// the armor rules' `Impact`.
fn rain(b: &mut Battle, u: UnitId, damage: i64) {
    if !walks_in(&b.units[u]) {
        // a vehicle or ProtoMech inside (HYBRID_BUILDINGS), or infantry a 'Mech has lost in here: each kind of unit is hurt its own way (movement_attacks.rs)
        crate::movement_attacks::apply_groups(b, u, damage, "standard", "front", "Collapse", false, None);
        return;
    }
    for g in crate::movement_attacks::groupings(damage) {
        if b.is_destroyed(u) {
            return;
        }
        let roll = b.roll_2d6();
        let loc = crate::hit_location::resolve_hit_location(b, u, roll, "front");
        b.log(format!("      Collapse ({} dmg): rolled {} -> {}", g, roll, loc));
        crate::damage_resolution::head_hit_pilot(b, u, &loc, g, "head hit in a collapse");
        crate::damage_resolution::apply_damage(b, u, &loc, crate::pyfmt::Num::I(g), "armor", DamageType::Impact);
    }
}

// ---- going in, and onto the roof -------------------------------------------------------------------------------------

/// `mover`, walking or running, has just stepped to `label` (inside a building, or on a roof). Its `hex` is set here while its player's rolls
/// are made. Returns why the move stops there, or None when it goes on.
pub fn stepped(b: &mut Battle, mover: UnitId, label: &str, facing: &str, careful: bool) -> Option<&'static str> {
    if b.units[mover].indoors && !walks_in(&b.units[mover]) {
        return crate::hybrid_buildings::stepped(b, mover, label, facing);
    }
    if !rests(b, mover) {
        return None;
    }
    let bl = at(&b.board, label)?;
    let (was, was_facing) = (b.units[mover].hex.clone(), b.units[mover].facing.clone());
    b.units[mover].hex = Some(label.to_string());
    b.units[mover].facing = facing.to_string();
    let nm = name(b, mover);
    let ground = ground_label(label).to_string();
    let mut down = false;
    if !is_inside_label(label) {
        down = overloads(b, mover, label);
    } else if bl.class == Class::Civilian {
        b.log(format!("    [Building] {} walks into the civilian building in {} (p.132).", nm, ground));
        collapse(b, label);
    } else if careful {
        b.log(format!("    [Building] {} enters the {} in {} with care: no roll (p.133).", nm, bl.text(), ground));
        b.ev("BUILDING_FORCED").unit(mover).what(&ground).sub("careful").ok(true).emit(b);
    } else {
        let forced = if is_superheavy(&b.units[mover]) {
            b.log(format!("    [Building] {} is a superheavy: its forced entry into the {} in {} fails (p.241).", nm, bl.text(), ground));
            false
        } else if b.buildings.on_purpose == Some(mover) {
            b.log(format!("    [Building] {} means to bring the {} in {} down: its forced entry fails on purpose (p.132).", nm, bl.text(), ground));
            false
        } else {
            let base = pr::preexisting_modifier(&b.units[mover]) + pr::special_case_modifier(&b.units[mover]);
            pr::name_psr(b, mover, &[("forced entry into a building", ENTRY_PSR)]);
            b.with_piloting(mover, |b| pr::roll_psrs_as(b, 1, base + ENTRY_PSR, &format!("[Movement] {}: forced entry into the {} in {}", nm, bl.text(), ground), "it hits the structure hard: a Destroy Check, no fall (p.132).", "it is in."))
        };
        b.ev("BUILDING_FORCED").unit(mover).what(&ground).sub("forced").ok(forced).emit(b);
        if !forced && destroy_check(b, label, 0, &format!("{}'s forced entry failed", nm)) {
            collapse(b, label);
            down = true;
        }
    }
    if is_inside_label(label) {
        crate::carriers::brush_in_building(b, mover, label);
    }
    let stop = if b.is_destroyed(mover) {
        Some("destroyed")
    } else if b.units[mover].prone {
        Some("fell")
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

/// A 'Mech on the roof at `label` that is too heavy for it makes a Destroy Check at once (p.134). True when the building came down.
fn overloads(b: &mut Battle, u: UnitId, label: &str) -> bool {
    let Some(bl) = at(&b.board, label) else { return false };
    // HYBRID_BUILDINGS: everybody on the roof counts together, by weight class (the owner, 2026-12-23: "add up the weight classes on the roof")
    let beside: i64 = if crate::hybrid_buildings::on(b) {
        (0..b.units.len()).filter(|&o| o != u && b.units[o].hex.as_deref() == Some(label) && !b.units[o].destroyed && rests(b, o)).map(|o| limit_of(&b.units[o]).weight).sum()
    } else {
        0
    };
    let over = limit_of(&b.units[u]).weight + beside - bl.class.rank();
    if over <= 0 || limit_of(&b.units[u]).weight == 0 {
        return false;
    }
    let nm = if beside > 0 { format!("{} with the others there", name(b, u)) } else { name(b, u) };
    let gone = destroy_check(b, label, OVERLOAD_PER_CLASS * over, &format!("{} is {} weight class{} too heavy for the roof", nm, over, if over == 1 { "" } else { "es" }));
    if gone {
        collapse(b, label);
    }
    gone
}

/// `u` has come to `label` other than by walking there: landed a jump, or been displaced (`hazards::enter_hex`). A jump into a civilian building
/// ends on its ground with the building gone (p.132); any other roof must hold it (p.134); being pushed, or coming down in a charge or a death
/// from above, inside is a forced entry that always gets in and always strains the building (pp.78, 133, 136).
pub fn arrived(b: &mut Battle, u: UnitId, label: &str, jumped: bool) {
    let Some(bl) = at(&b.board, label) else { return };
    if b.is_destroyed(u) || !rests(b, u) {
        return;
    }
    let nm = name(b, u);
    if crate::hybrid_buildings::climbs(&b.units[u]) && (is_inside_label(label) || b.units[u].infantry().is_some()) {
        return crate::hybrid_buildings::set_down(b, u); // they harm no building by walking or being thrown in (TW p.168; the ProtoMech's 1 point is left out)
    }
    if bl.class == Class::Civilian {
        b.log(format!("    [Building] {} comes down through the civilian building in {} (p.132).", nm, ground_label(label)));
        let fell = !jumped && !is_inside_label(label);
        b.units[u].hex = Some(inside_label(label));
        collapse(b, label);
        if fell {
            b.with_piloting(u, |b| pr::resolve_fall(b, u, "the civilian roof gave way", bl.levels, None));
        }
    } else if is_inside_label(label) {
        // a wall it is inside of has given way already (`thrown`); anything else is checked now
        if bl.wall || destroy_check(b, label, 0, &format!("{} was forced into it", nm)) {
            collapse(b, label);
        }
    } else {
        overloads(b, u, label);
    }
}

/// Is a civilian building too tall for a jump of `jump_mp` from `from` to pass over, so that it goes through it?
fn too_tall_from(board: &Board, from: (i64, i64), jump_mp: i64) -> Option<impl Fn(&Hex) -> bool> {
    let reach = board.info_xy(from.0, from.1)?.level + jump_mp + crate::combat::JUMP_BLOCK_MARGIN;
    Some(move |i: &Hex| is_civilian(i) && i.level >= reach)
}

/// The path a jump takes, of those it may take (p.51; the player's pick): the one that breaks the fewest civilian buildings, then the straightest.
pub fn jump_route(board: &Board, from: (i64, i64), to: (i64, i64), jump_mp: i64) -> Option<Vec<(i64, i64)>> {
    let too_tall = too_tall_from(board, from, jump_mp)?;
    crate::combat::jump_path(board, from, to, jump_mp, &|_, i| i64::from(too_tall(i)))
}

/// A jump passes over buildings lower than it can reach and is stopped by higher ones, but goes straight THROUGH a civilian building it cannot
/// clear, which destroys it (p.132). The hexes it breaks on the way from `from` to `to` (labels), the landing hex not included.
pub fn jump_breaks(board: &Board, from: &str, to: &str, jump_mp: i64) -> Vec<String> {
    let (Ok(a), Ok(t)) = (hex_geometry::parse_hex_label(from), hex_geometry::parse_hex_label(to)) else { return Vec::new() };
    if !board.interiors {
        return Vec::new();
    }
    let (Some(path), Some(too_tall)) = (jump_route(board, a, t, jump_mp), too_tall_from(board, a, jump_mp)) else { return Vec::new() };
    let between = path.iter().take(path.len().saturating_sub(1)).skip(1);
    between.filter(|h| board.info_xy(h.0, h.1).is_some_and(&too_tall)).filter_map(|h| hex_geometry::hex_label(h.0, h.1).ok()).collect()
}

/// May `u`, no 'Mech, jump from `from` to `to`? Only a 'Mech crashes through a civilian building it cannot clear (p.132); to anybody else it is a building
/// like any other, in the way when it is too high.
pub fn clears(b: &Battle, u: UnitId, from: (i64, i64), to: (i64, i64), jump_mp: i64) -> bool {
    if !b.board.interiors || walks_in(&b.units[u]) {
        return true;
    }
    let label = |h: (i64, i64)| hex_geometry::hex_label(h.0, h.1).unwrap_or_default();
    jump_breaks(&b.board, &label(from), &label(to), jump_mp).is_empty()
}

/// `u` is thrown at a wall at ground level (p.131): an immediate Destroy Check. True: the wall gives way, and the 'Mech is in its hex as it comes
/// down (`arrived` does that). False: it holds, nobody moves, and a fall from the same cause is one level deeper.
pub fn breaks_wall(b: &mut Battle, u: UnitId, label: &str) -> bool {
    let nm = name(b, u);
    let gone = destroy_check(b, label, 0, &format!("{} was thrown against it", nm));
    if !gone {
        b.buildings.at_wall.push(u);
    }
    gone
}

/// The levels a fall of `u` gains from a wall it was just thrown against (p.131); asked once per fall.
pub fn wall_levels(b: &mut Battle, u: UnitId) -> i64 {
    match b.buildings.at_wall.iter().position(|x| *x == u) {
        Some(i) => {
            b.buildings.at_wall.remove(i);
            1
        }
        None => 0,
    }
}
