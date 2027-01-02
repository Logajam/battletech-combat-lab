// Translated from pathfinder/los.py (session 22).
//! Line of sight between two hexes (Core pp.56-58, 66; TO:AR terrain; smoke p.124): the straight-line hex path
//! between their centers, and whether / how it blocks or degrades LOS. Plain (x, y) doubled coordinates, attacker
//! first. Every f64 operation is in the Python's order (RUST_PORT trap 4).

use crate::board_parser::{Board, Hex as HexInfo};
use crate::hex_geometry::hex_label;
use crate::pyfmt::py_round;

pub type Hex = (i64, i64);

/// Target-hex woods to-hit modifier by woods density (p.66).
pub fn target_woods_modifier(density: Option<&str>) -> i64 {
    match density {
        Some("1") => 1,
        Some("2") => 2,
        Some("3") => 3,
        _ => 0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LOSResult {
    pub los: bool,
    pub modifier: i64,
    pub distance: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LOSStep {
    pub index: i64,
    pub hex: Hex,
    pub other_candidate: Option<Hex>,
    pub level: i64,
    pub is_endpoint: bool,
    pub blocked: bool,
    pub woods_contrib: i64,
    pub partial_cover: i64,
    pub cumulative_modifier: i64,
    pub smoke_contrib: i64,
    /// CORE_BUILDINGS, the target's own hex only: +2 for a target wholly inside a building (Core p.136)
    pub building_contrib: i64,
    pub after_block: bool,
}

impl LOSStep {
    fn new(index: i64, hex: Hex) -> LOSStep {
        LOSStep {
            index,
            hex,
            other_candidate: None,
            level: 0,
            is_endpoint: false,
            blocked: false,
            woods_contrib: 0,
            partial_cover: 0,
            cumulative_modifier: 0,
            smoke_contrib: 0,
            building_contrib: 0,
            after_block: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LOSTrace {
    pub steps: Vec<LOSStep>,
    pub result: LOSResult,
    /// the hex in front of the ATTACKER gives it partial cover on this line: its leg weapons cannot fire through that hex (Core p.61).
    /// On a line between two hexes, the side that is worse for the attacker, as for the rest of the line.
    pub own_cover: bool,
}

// ---- cube-coordinate line geometry -------------------------------------------------------------------------------

fn to_cube(h: Hex) -> (f64, f64, f64) {
    let (x, y) = h;
    let q = x as f64;
    let r = (y - x) as f64 / 2.0;
    let s = -q - r;
    (q, r, s)
}

fn from_cube(q: i64, r: i64, _s: i64) -> Hex {
    let x = q;
    let y = 2 * r + x; // round(2 * r + x) of ints
    (x, y)
}

/// Straight-line hex distance between two doubled-coordinate hexes.
pub fn hex_distance(a: Hex, b: Hex) -> i64 {
    let (a, b) = (crate::hex_geometry::ground(a), crate::hex_geometry::ground(b));
    let (aq, ar, as_) = to_cube(a);
    let (bq, br, bs) = to_cube(b);
    let mut m = (aq - bq).abs();
    let r = (ar - br).abs();
    if r > m {
        m = r;
    }
    let s = (as_ - bs).abs();
    if s > m {
        m = s;
    }
    py_round(m)
}

fn cube_round(q: f64, r: f64, s: f64) -> (i64, i64, i64) {
    let (rq, rr, rs) = (py_round(q), py_round(r), py_round(s));
    let (dq, dr, ds) = ((rq as f64 - q).abs(), (rr as f64 - r).abs(), (rs as f64 - s).abs());
    if dq > dr && dq > ds {
        return (-rr - rs, rr, rs);
    }
    if dr > ds {
        return (rq, -rq - rs, rs);
    }
    (rq, rr, -rq - rr)
}

const NUDGE: (f64, f64, f64) = (1e-6, 2e-6, -3e-6);

fn cube_round_candidates(q: f64, r: f64, s: f64) -> Vec<(i64, i64, i64)> {
    let (nq, nr, ns) = NUDGE;
    let first = cube_round(q + nq, r + nr, s + ns);
    let second = cube_round(q - nq, r - nr, s - ns);
    if first == second {
        vec![first]
    } else {
        vec![first, second]
    }
}

/// LINE OF SIGHT's line (Core p.56): the straight line from hex centre to hex centre, one entry per hex it passes through,
/// both hexes where it runs exactly along the edge between them (the target's controller picks one). MegaMek's trace
/// (`mm_line::los_steps`). Session 30 (the owner, 2026-11-19: "a Tier 1 bug"): it was `hex_line_sampled`, which skipped hexes
/// the line clips and took a line crossing an edge at a sample point for one running along it - e.g. 0209 -> 0610 on
/// Scattered Woods crosses heavy 0409 AND light 0410 (blocked), where the sampled line let the target pick one.
pub fn hex_line(a: Hex, b: Hex) -> Vec<Vec<Hex>> {
    hex_line_flat(a, b).to_nested()
}

/// A line of steps held flat: every hex in one array and where each step starts, instead of a small list per step (memory and
/// allocations; stress test CR-STRESS-1, 2026-12-21: the per-offset cache of these lines was 45 % of a big battle's heap).
pub struct HexLine {
    hexes: Vec<Hex>,
    /// step i is hexes[starts[i]..starts[i + 1]]
    starts: std::rc::Rc<[u32]>,
}

impl HexLine {
    pub fn len(&self) -> usize {
        self.starts.len() - 1
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// the hexes of step `i` (one, or two where the line runs along an edge)
    pub fn step(&self, i: usize) -> &[Hex] {
        &self.hexes[self.starts[i] as usize..self.starts[i + 1] as usize]
    }
    pub fn to_nested(&self) -> Vec<Vec<Hex>> {
        (0..self.len()).map(|i| self.step(i).to_vec()).collect()
    }
    fn from_nested(n: Vec<Vec<Hex>>) -> HexLine {
        let mut starts = vec![0u32];
        let mut hexes = Vec::new();
        for step in n {
            hexes.extend(step);
            starts.push(hexes.len() as u32);
        }
        HexLine { hexes, starts: starts.into() }
    }
}

/// One traced line shape, kept compactly: the hexes of every step as (x, y) i16 offsets in one array.
struct Shape {
    xy: Box<[(i16, i16)]>,
    starts: std::rc::Rc<[u32]>,
}

pub fn hex_line_flat(a: Hex, b: Hex) -> HexLine {
    let (a, b) = (crate::hex_geometry::ground(a), crate::hex_geometry::ground(b));
    // this engine's internal (x, y) <-> MegaMek's (column, row) from 0, the arithmetic of hex_label / parse_hex_label
    // without the text (speed: line of sight is on the hot path)
    let to_mm = |h: Hex| -> Option<(i64, i64)> {
        let off = crate::hex_geometry::row_parity_offset(h.0);
        ((h.1 - off).rem_euclid(2) == 0).then(|| (h.0, -(h.1 - off).div_euclid(2)))
    };
    let (Some(ma), Some(mb)) = (to_mm(a), to_mm(b)) else { return HexLine::from_nested(hex_line_sampled(a, b)) };
    let back = |c: (i64, i64)| -> Hex { (c.0, -2 * c.1 + crate::hex_geometry::row_parity_offset(c.0)) };
    // A line's shape depends only on the offset and on whether it starts in an odd column (MegaMek's odd columns sit half a
    // hex lower): traced once per shape from (parity, 0) and moved by an even number of columns (speed only, session 30).
    thread_local! {
        static SHAPES: std::cell::RefCell<crate::fasthash::HashMap<(i64, i64, i64), std::rc::Rc<Shape>>> = Default::default();
    }
    let parity = ma.0 & 1;
    let key = (parity, mb.0 - ma.0, mb.1 - ma.1);
    let shape = SHAPES.with(|c| {
        c.borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let steps = crate::mm_line::los_steps((parity, 0), (parity + key.1, key.2));
                let mut starts = vec![0u32];
                let mut xy: Vec<(i16, i16)> = Vec::new();
                for step in &steps {
                    xy.extend(step.iter().map(|&(x, y)| (x as i16, y as i16)));
                    starts.push(xy.len() as u32);
                }
                std::rc::Rc::new(Shape { xy: xy.into(), starts: starts.into() })
            })
            .clone()
    });
    let (sx, sy) = (ma.0 - parity, ma.1);
    let hexes = shape.xy.iter().map(|&(x, y)| back((x as i64 + sx, y as i64 + sy))).collect();
    HexLine { hexes, starts: shape.starts.clone() }
}

/// The old line: one sampled point per hex step from centre to centre (cube interpolation, from the Python), both hexes
/// where a sample falls on an edge. Kept only for a place off the map's own columns (`hex_line_flat`); line of sight uses `hex_line`, and a jump's
/// path is `combat::jump_path` (any shortest path, not a line). Worked out from (0, 0) to the offset and shifted onto `a`, as the Python does
/// (its cache), because the float arithmetic from a different origin can round differently.
pub fn hex_line_sampled(a: Hex, b: Hex) -> Vec<Vec<Hex>> {
    let (a, b) = (crate::hex_geometry::ground(a), crate::hex_geometry::ground(b));
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let shape = hex_line_direct((0, 0), (dx, dy));
    let (ax, ay) = a;
    shape.into_iter().map(|step| step.into_iter().map(|(x, y)| (ax + x, ay + y)).collect()).collect()
}

pub fn hex_line_direct(a: Hex, b: Hex) -> Vec<Vec<Hex>> {
    let n = hex_distance(a, b);
    let (aq, ar, as_) = to_cube(a);
    let (bq, br, bs) = to_cube(b);
    if n == 0 {
        return vec![vec![a]];
    }
    let mut path = Vec::new();
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let q = aq + (bq - aq) * t;
        let r = ar + (br - ar) * t;
        let s = as_ + (bs - as_) * t;
        let candidates: Vec<Hex> = cube_round_candidates(q, r, s).into_iter().map(|(cq, cr, cs)| from_cube(cq, cr, cs)).collect();
        path.push(candidates);
    }
    path
}

// ---- LOS rules -----------------------------------------------------------------------------------------------------

pub const STANDING_HEIGHT: i64 = 2;
pub const PRONE_HEIGHT: i64 = 1;

/// A 'Mech's LOS height code: Python uses a plain int for a normal 'Mech and the `Height` namedtuple for a
/// superheavy (so their cache entries never share a key). `superheavy` false = the plain int `levels`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Height {
    pub levels: i64,
    pub standing: bool,
    pub superheavy: bool,
    pub rides: Rides,
}

/// What a unit's height is counted from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rides {
    /// the ground, under water the bed ('Mechs)
    Ground,
    /// the ground, but the water's surface over water (vehicles)
    Surface,
    /// one level above that: a WiGE in the air (TW pp.55, 199)
    Skim,
    /// the air: a fixed elevation, whatever the hex below (TW p.196: seen as if from a clear hex at that level)
    Air(i64),
    /// a ship on the surface: as `Surface`, but it and what is under water see each other (TW pp.102, 108)
    Afloat,
    /// a submarine so many levels under the surface (TW p.99)
    Sunk(i64),
    /// HYBRID_BUILDINGS: infantry (and a ProtoMech inside): as `Surface`, and inside a building so many floors up
    Floor(i64),
}

impl Rides {
    /// The level a unit's base is at in this hex.
    #[inline]
    pub fn base(&self, info: &HexInfo) -> i64 {
        match self {
            Rides::Ground => info.level,
            Rides::Surface => info.surface_level.unwrap_or(info.level),
            Rides::Skim => info.surface_level.unwrap_or(info.level) + 1,
            Rides::Air(level) => *level,
            Rides::Afloat => info.surface_level.unwrap_or(info.level),
            Rides::Sunk(depth) => info.surface_level.unwrap_or(info.level) - depth,
            Rides::Floor(n) => info.surface_level.unwrap_or(info.level) + if info.interior { *n } else { 0 },
        }
    }
}

pub const SUPERHEAVY_STANDING: Height = Height { levels: 3, standing: true, superheavy: true, rides: Rides::Ground };
pub const SUPERHEAVY_PRONE: Height = Height { levels: 2, standing: false, superheavy: true, rides: Rides::Ground };
pub const SUPERHEAVY_COVER_STEP: i64 = 2;

impl Height {
    /// Is a unit of this height wholly under water in this hex (Core p.67: lying down at Depth 1, standing at Depth 2; a superheavy one deeper)?
    pub fn submerged(&self, info: &HexInfo) -> bool {
        match self.rides {
            Rides::Sunk(depth) => depth > 0,
            Rides::Ground => info.depth.unwrap_or(0) >= if self.standing { 2 } else { 1 } + i64::from(self.superheavy),
            _ => false,
        }
    }
}

/// How many levels higher the hex beside a 'Mech must be to give it partial cover (Core p.66; a superheavy p.240).
fn cover_step(h: &Height) -> i64 {
    if h.superheavy { SUPERHEAVY_COVER_STEP } else { 1 }
}

/// The LOS height code of a 'Mech (p.57; p.240).
pub fn mech_height(prone: bool, superheavy: bool) -> Height {
    if superheavy {
        return if prone { SUPERHEAVY_PRONE } else { SUPERHEAVY_STANDING };
    }
    let levels = if prone { PRONE_HEIGHT } else { STANDING_HEIGHT };
    Height { levels, standing: levels == STANDING_HEIGHT, superheavy: false, rides: Rides::Ground }
}

pub const STANDING: Height = Height { levels: 2, standing: true, superheavy: false, rides: Rides::Ground };

pub const WOODS_HEIGHT: i64 = 2;

/// How high a hex's woods or jungle rise: 2 levels (Core p.57), or 1 for Level 1 Foliage (TO:AR p.34), which the map marks
/// `foliage_elev 1` and `prepare_board` keeps only while the switch LEVEL_1_FOLIAGE is on. Level 1 foliage never gives a 'Mech
/// partial cover (p.34): partial cover here comes only from the ground level, so nothing more is needed for that.
pub fn woods_height(info: &HexInfo) -> i64 {
    if info.features.first_param("foliage_elev") == Some("1") { 1 } else { WOODS_HEIGHT }
}
pub const WOODS_BLOCK_POINTS: i64 = 3;
pub const WOODS_FEATURES: [&str; 2] = ["woods", "jungle"];
pub const ULTRA_HEAVY: &str = "3";
pub const ULTRA_HEAVY_HEIGHT: i64 = 3;
pub const FIELDS_HEIGHT: i64 = 1;
pub const FIELDS_PER_POINT: i64 = 2;
pub const FIELDS_BLOCK: i64 = 6;
pub const SMOKE_HEIGHT: i64 = 2;
pub const SMOKE_HEX_CAP: i64 = 2;

fn woods_points(density: &str) -> i64 {
    match density {
        "1" => 1,
        "2" => 2,
        _ => 0,
    }
}

fn smoke_points(density: &str) -> i64 {
    match density {
        "1" => 1,
        "2" => 2,
        other => panic!("KeyError: {}", other),
    }
}

/// What a hex's smoke adds to `woods_points`: never past 2 (Core p.124).
pub fn smoke_share(info: &HexInfo, woods_points: i64) -> i64 {
    match &info.smoke {
        None => 0,
        Some(sm) => 0.max(SMOKE_HEX_CAP.min(woods_points + smoke_points(&sm.density)) - woods_points),
    }
}

/// The first of woods / jungle present: its density text (None if present with no params).
pub fn woods_density(info: &HexInfo) -> Option<&str> {
    for name in WOODS_FEATURES {
        if let Some(p) = info.features.get(name) {
            return p.first().map(|s| s.as_str());
        }
    }
    None
}

#[inline]
fn hex_info(board: &Board, h: Hex) -> Option<&HexInfo> {
    board.info_xy(h.0, h.1)
}

fn fmt_hex(h: Hex) -> String {
    format!("({}, {})", h.0, h.1)
}

struct Walked {
    steps: Vec<LOSStep>,
    blocked_at: Option<i64>,
    modifier: i64,
    cover: i64,
    own_cover: bool,
}

fn evaluate(attacker_hex: Hex, target_hex: Hex, board: &Board, attacker_height: Height, target_height: Height) -> Result<LOSTrace, String> {
    evaluate_as(attacker_hex, target_hex, board, attacker_height, target_height, false)
}

/// `hex_target`: the target is the hex itself (its ground level), not a unit in it (Core p.58, "Hexes as Targets"): a hex next to the
/// target hex intervenes only when it is HIGHER than the target hex, not when it is level with it.
fn evaluate_as(attacker_hex: Hex, target_hex: Hex, board: &Board, attacker_height: Height, target_height: Height, hex_target: bool) -> Result<LOSTrace, String> {
    let a_info = hex_info(board, attacker_hex);
    let b_info = hex_info(board, target_hex);
    let a_info = a_info.ok_or_else(|| format!("LOS attacker hex {} is not on the loaded board.", fmt_hex(attacker_hex)))?;
    let b_info = b_info.ok_or_else(|| format!("LOS target hex {} is not on the loaded board.", fmt_hex(target_hex)))?;

    let (a_level, b_level) = (attacker_height.rides.base(a_info), target_height.rides.base(b_info));
    let a_los = a_level + attacker_height.levels;
    let b_los = b_level + target_height.levels;

    // CORE_BUILDINGS (p.135): from inside a building of two levels or more nobody sees the roof of that hex, nor of an adjacent building two
    // levels or more high, and nobody there sees in
    // (whoever flies over the next building is on no roof; over that very building its roof is between them all the same)
    let flies = |h: &Height| matches!(h.rides, Rides::Air(_) | Rides::Skim);
    // (HYBRID_BUILDINGS: infantry goes by Total Warfare's floors instead)
    let floors = matches!(attacker_height.rides, Rides::Floor(_)) || matches!(target_height.rides, Rides::Floor(_));
    let hidden = board.interiors && !floors && !hex_target && crate::buildings::roof_hides(attacker_hex, a_info, target_hex, b_info)
        && (crate::hex_geometry::ground(attacker_hex) == crate::hex_geometry::ground(target_hex) || !(flies(&attacker_height) || flies(&target_height)));
    let path = hex_line_flat(attacker_hex, target_hex);
    let n = path.len() as i64 - 1;
    if n == 0 {
        if hidden {
            let mut st = LOSStep::new(0, attacker_hex);
            st.level = a_level;
            st.is_endpoint = true;
            st.blocked = true;
            return Ok(LOSTrace { steps: vec![st], result: LOSResult { los: false, modifier: 0, distance: 0 }, own_cover: false });
        }
        let mut st = LOSStep::new(0, attacker_hex);
        st.level = a_level;
        st.is_endpoint = true;
        if floors && board.interiors && !hex_target && (a_info.bld.is_some() || b_info.bld.is_some()) {
            // one building: +1 for each floor between them, the target's own counted, and no sight past two between (TW p.175); +2 at whoever is inside
            // (the owner, 2026-12-23)
            let apart = (b_level - (a_los - 1)).max(a_level - (b_los - 1)).max(0);
            let (mut own, mut half) = (0, 0);
            if b_info.interior {
                match crate::buildings::shelter(b_info, target_height) {
                    crate::buildings::Shelter::Inside => own = crate::buildings::INSIDE_MODIFIER,
                    crate::buildings::Shelter::Partial => half = 1,
                    crate::buildings::Shelter::None => {}
                }
            }
            st.level = b_level;
            st.building_contrib = own + apart;
            st.partial_cover = half;
            st.cumulative_modifier = own + apart + half;
            st.blocked = apart > crate::hybrid_buildings::FLOORS_SEEN;
            let result = LOSResult { los: !st.blocked, modifier: own + apart + half, distance: 0 };
            return Ok(LOSTrace { steps: vec![st], result, own_cover: false });
        }
        return Ok(LOSTrace { steps: vec![st], result: LOSResult { los: true, modifier: 0, distance: 0 }, own_cover: false });
    }

    // woods and hills next to the attacker or the target count at their height (p.57): ADJACENT, not the first / last step,
    // since the true line can clip a hex that touches neither (session 30)
    let intervenes = |top: i64, h: Hex| -> bool { (top >= a_los && top >= b_los) || (hex_distance(h, attacker_hex) == 1 && top >= a_los) || (hex_distance(h, target_hex) == 1 && if hex_target { top > b_los } else { top >= b_los }) };

    let mut sides: Vec<Vec<Hex>> = Vec::with_capacity(2);
    for pick in [0usize, 1] {
        let hexes_on: Vec<Hex> = (1..n).map(|i| {
            let c = path.step(i as usize);
            if pick == 0 { c[0] } else { *c.last().unwrap() }
        }).collect();
        if hexes_on.iter().all(|h| hex_info(board, *h).is_some()) {
            sides.push(hexes_on);
        }
        if (1..n).all(|i| path.step(i as usize).len() == 1) {
            break;
        }
    }
    if sides.is_empty() {
        return Err(format!("LOS line {} -> {} runs off the loaded board.", fmt_hex(attacker_hex), fmt_hex(target_hex)));
    }

    // between ships, submarines and what stands under water, the water itself hides nothing (TW pp.102, 108): only the bed and the land do
    let boat = |h: &Height| matches!(h.rides, Rides::Afloat | Rides::Sunk(_));
    let under = |h: &Height, info: &HexInfo| h.rides == Rides::Ground && h.submerged(info);
    let clear_water = boat(&attacker_height) && (boat(&target_height) || under(&target_height, b_info)) || boat(&target_height) && under(&attacker_height, a_info);
    let top_of = |info: &HexInfo| if clear_water && info.depth.unwrap_or(0) >= 1 { info.level } else { info.surface_level.unwrap_or(info.level) };

    let walk = |hexes_on: &Vec<Hex>| -> Walked {
        let mut steps: Vec<LOSStep> = Vec::with_capacity(hexes_on.len() + 2); // both ends included
        let mut first = LOSStep::new(0, attacker_hex);
        first.level = a_level;
        first.is_endpoint = true;
        steps.push(first);
        let (mut woods, mut fields, mut blocked_at): (i64, i64, Option<i64>) = (0, 0, None);
        for (k, h) in hexes_on.iter().enumerate() {
            let i = k as i64 + 1;
            let info = hex_info(board, *h).unwrap();
            let level = info.level;
            let after = blocked_at.is_some();
            let (mut contrib, mut blocks, mut smoke) = (0i64, false, 0i64);
            if !after {
                // a water hex's own level for blocking is its SURFACE, not its bed (Core p.57: in a hex with a level and a depth, the
                // level is the water surface; code review 2026-12-11, A5). Woods, fields and the target's LOS level keep `level`.
                blocks = intervenes(top_of(info), *h);
                let density = woods_density(info);
                if !blocks && density == Some(ULTRA_HEAVY) {
                    blocks = intervenes(level + ULTRA_HEAVY_HEIGHT, *h);
                } else if !blocks && density.is_some() && intervenes(level + woods_height(info), *h) {
                    contrib = woods_points(density.unwrap());
                    woods += contrib;
                    blocks = woods >= WOODS_BLOCK_POINTS;
                }
                if !blocks && info.smoke.is_some() && intervenes(info.surface_level.unwrap_or(level) + SMOKE_HEIGHT, *h) {
                    smoke = smoke_share(info, contrib);
                    contrib += smoke;
                    woods += smoke;
                    blocks = woods >= WOODS_BLOCK_POINTS;
                }
                if !blocks && info.features.has("planted_fields") && intervenes(level + FIELDS_HEIGHT, *h) {
                    fields += 1;
                    contrib += if fields % FIELDS_PER_POINT == 0 { 1 } else { 0 };
                    blocks = fields >= FIELDS_BLOCK;
                }
                if blocks {
                    blocked_at = Some(i);
                }
            }
            let mut st = LOSStep::new(i, *h);
            st.level = level;
            st.blocked = blocks;
            st.woods_contrib = contrib;
            st.cumulative_modifier = woods + fields.div_euclid(FIELDS_PER_POINT);
            st.after_block = after;
            st.smoke_contrib = smoke;
            steps.push(st);
        }
        // the hex next to a standing 'Mech gives it partial cover from someone who does not look down on it (p.66)
        // (a civilian building never covers, Core p.135: `bld` is set with CORE_BUILDINGS only)
        let covers = |h: Hex, who: &Height, level: i64, own: i64, other: i64| -> bool {
            let info = hex_info(board, h).unwrap();
            who.standing && info.level == level + cover_step(who) && info.depth.unwrap_or(0) == 0 && other <= own && !crate::buildings::is_civilian(info)
        };
        let (mut cover, mut own_cover) = (0, false);
        if blocked_at.is_none() {
            own_cover = n >= 2 && covers(hexes_on[0], &attacker_height, a_level, a_los, b_los);
            if target_height.standing {
                let step = cover_step(&target_height);
                if n >= 2 && covers(*hexes_on.last().unwrap(), &target_height, b_level, b_los, a_los) {
                    cover = 1;
                }
                let a_depth = a_info.depth.unwrap_or(0) - if attacker_height.superheavy { 1 } else { 0 };
                let a_submerged = matches!(attacker_height.rides, Rides::Sunk(_)) || attacker_height.rides == Rides::Ground && (a_depth >= 2 || (a_depth >= 1 && !attacker_height.standing));
                if b_info.depth == Some(step) && !a_submerged {
                    cover = 1;
                }
            }
            if n >= 2 {
                let last = steps.last_mut().unwrap();
                last.partial_cover = cover;
                last.cumulative_modifier = woods + fields.div_euclid(FIELDS_PER_POINT) + cover;
            }
        }
        Walked { steps, blocked_at, modifier: woods + fields.div_euclid(FIELDS_PER_POINT) + cover, cover, own_cover }
    };

    let walked: Vec<Walked> = sides.iter().map(walk).collect();
    // The target's choice: a blocked line if it can, else the higher modifier (max keeps the first of equals).
    let mut best = 0usize;
    for k in 1..walked.len() {
        let key_k = (walked[k].blocked_at.is_some(), walked[k].modifier);
        let key_b = (walked[best].blocked_at.is_some(), walked[best].modifier);
        if key_k > key_b {
            best = k;
        }
    }
    // two sides that count the same: the attacker gets the one that stops its leg weapons
    let own_cover = walked.iter().any(|w| w.own_cover && (w.blocked_at.is_some(), w.modifier) == (walked[best].blocked_at.is_some(), walked[best].modifier));
    let Walked { mut steps, blocked_at, mut modifier, mut cover, .. } = walked.into_iter().nth(best).unwrap();
    let blocked_at = if hidden { blocked_at.or(Some(1)) } else { blocked_at };
    if sides.len() > 1 {
        let other_side = &sides[1 - best];
        let count = steps.len().saturating_sub(1).min(other_side.len());
        for k in 0..count {
            if other_side[k] != steps[1 + k].hex {
                steps[1 + k].other_candidate = Some(other_side[k]);
            }
        }
    }

    let (mut target_woods, mut target_smoke) = (0, 0);
    // a hex as the target: the terrain in it adds nothing to an attack on it (Core p.66, "Hexes as Targets")
    // nor does it to a unit in the air above it (TW p.196)
    if blocked_at.is_none() && !hex_target && !matches!(target_height.rides, Rides::Air(_)) {
        // a superheavy is never hidden by Level 1 foliage, even prone (it is 2+ levels tall, Core p.240); woods, jungle and smoke, two
        // levels tall, still count for it (p.240, "Terrain Modifiers")
        let foliage_too_low = target_height.superheavy && woods_height(b_info) < WOODS_HEIGHT;
        target_woods = if foliage_too_low { 0 } else { target_woods_modifier(woods_density(b_info)) };
        target_smoke = smoke_share(b_info, target_woods);
        modifier += target_woods + target_smoke;
    }
    // CORE_BUILDINGS: a target inside a building at least as tall as it is +2 to hit (Core p.136); one that stands taller than it has partial
    // cover from it instead, whatever the attacker's height (pp.66, 136; superheavies p.241)
    let mut target_building = 0;
    if b_info.interior && blocked_at.is_none() && !hex_target {
        match crate::buildings::shelter(b_info, target_height) {
            crate::buildings::Shelter::Inside => target_building = crate::buildings::INSIDE_MODIFIER,
            crate::buildings::Shelter::Partial => {
                modifier += 1 - cover;
                cover = 1;
            }
            crate::buildings::Shelter::None => {}
        }
        modifier += target_building;
    }
    let mut last = LOSStep::new(n, target_hex);
    last.building_contrib = target_building;
    last.level = b_level;
    last.is_endpoint = true;
    last.woods_contrib = target_woods + target_smoke;
    last.smoke_contrib = target_smoke;
    last.partial_cover = cover;
    last.cumulative_modifier = modifier;
    last.after_block = blocked_at.is_some();
    steps.push(last);
    let los = blocked_at.is_none();
    // the range in hexes (the line itself can have more steps than that: it lists every hex it passes through)
    Ok(LOSTrace { steps, result: LOSResult { los, modifier, distance: if los { hex_distance(attacker_hex, target_hex) } else { blocked_at.unwrap() } }, own_cover: los && own_cover })
}

/// The to-hit modifier of the target's own hex alone (woods / jungle, smoke) - indirect fire with no spotter.
pub fn target_hex_modifier(target_hex: Hex, board: &Board) -> Result<i64, String> {
    let label = hex_label(target_hex.0, target_hex.1)?;
    let info = board.hexes.get(&label).ok_or_else(|| format!("KeyError: {}", label))?;
    let woods = target_woods_modifier(woods_density(info));
    Ok(woods + smoke_share(info, woods))
}

pub fn has_los(attacker_hex: Hex, target_hex: Hex, board: &Board, attacker_height: Height, target_height: Height) -> Result<LOSResult, String> {
    Ok(evaluate(attacker_hex, target_hex, board, attacker_height, target_height)?.result)
}

/// Same evaluation as has_los(), with the full per-step trace.
pub fn trace_los_path(attacker_hex: Hex, target_hex: Hex, board: &Board, attacker_height: Height, target_height: Height) -> Result<LOSTrace, String> {
    evaluate(attacker_hex, target_hex, board, attacker_height, target_height)
}

/// The height of a hex as a target: its own ground level, nothing standing on it (hex_attack.rs).
pub const HEX_TARGET: Height = Height { levels: 0, standing: false, superheavy: false, rides: Rides::Ground };

/// Line of sight to a HEX as the target (hex_attack.rs; Core p.58 "Hexes as Targets"): the target's line-of-sight level is the hex's
/// own level, and a hex next to it intervenes only when higher than it.
pub fn trace_los_to_hex(attacker_hex: Hex, target_hex: Hex, board: &Board, attacker_height: Height) -> Result<LOSTrace, String> {
    evaluate_as(attacker_hex, target_hex, board, attacker_height, HEX_TARGET, true)
}
