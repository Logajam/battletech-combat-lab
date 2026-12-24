//! ProtoMechs (TW pp.184-187; construction IO p.101 and TM). They play as 'Mechs unless this file says otherwise: no heat, no Piloting Skill Rolls, one
//! level tall, one hit location table without direction, and damage that crosses off boxes instead of destroying slots.
//!
//! The body is `Mech::locations`: "Head", "Torso", "Right Arm", "Left Arm", "Legs" (both), "Main Gun" (only on those that have one); a quad has no arms.
//! Its weapons sit in `Mech::crits` one slot each, in the order of the file, which is the order of the record sheet's Weapons Inventory (Torso Weapon A,
//! B...). Its ammunition is in "Body", which nothing can hit: a ProtoMech's ammunition does not explode.

use serde_json::{json, Value};

use crate::battle::{Battle, UnitId};
use crate::blk_parser::{block, first, number};
use crate::damage_resolution::{apply_damage, get_weapons, mark_all_crits_destroyed};
use crate::equipment::{EquipmentDb, ItemId, Slot};
use crate::fasthash::{HashSet, IndexMap};
use crate::mech_state::{ArmorType, DamageType, Location, Mech, StructureType};
use crate::pyfmt::Num;
use crate::tn_parts::{put, Parts};
use crate::unit_kind::KindData;

pub const HEAD: &str = "Head";
pub const TORSO: &str = "Torso";
pub const RIGHT_ARM: &str = "Right Arm";
pub const LEFT_ARM: &str = "Left Arm";
pub const LEGS: &str = "Legs";
pub const MAIN_GUN: &str = "Main Gun";
/// where the ammunition is: in `crits` only
const BODY: &str = "Body";
/// the locations with boxes, in the order `ProtoData::boxes` keeps them
const BOXED: [&str; 5] = [HEAD, TORSO, RIGHT_ARM, LEFT_ARM, LEGS];

/// Ten tons and more is an ultraheavy ProtoMech (IO pp.98-101).
const ULTRAHEAVY_TONS: i64 = 10;
/// What a partial wing adds to its Jumping MP in a standard atmosphere (TO:AUE p.105).
pub const WING_JUMP: i64 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct ProtoData {
    pub tons: i64,
    pub quad: bool,
    /// a Myomer Booster (TW p.187): Running MP is twice Walking MP
    pub booster: bool,
    /// the ProtoMech quad melee system (IO): a harder frenzy
    pub melee_system: bool,
    /// a partial wing (TO:AUE p.105): `WING_JUMP` is in its Jumping MP already; its Battle Value leaves it out (MegaMek)
    pub wing: bool,
    /// critical hit boxes crossed off, in the order of `BOXED`
    pub boxes: [i64; 5],
    /// this attack has already cost the pilot a point (TW p.185: one an attack)
    pub shaken: bool,
    /// inferno missiles that hit it this phase (TW p.142)
    pub burning: i64,
    /// the Point it belongs to: its members move and declare fire together (TW p.184)
    pub point: Option<i64>,
    /// a magnetic clamp: it rides any 'Mech (IO p.66)
    pub clamps: bool,
    /// the 'Mech it rides and whether on its back; see carriers.rs
    pub aboard: Option<(usize, bool)>,
    /// the turn it came off its carrier, when it does nothing more
    pub thrown: Option<i64>,
    /// electric discharge armor (IO pp.64-65), and the turns its capacitors still need before the next discharge
    pub edp: bool,
    pub charging: i64,
    /// a glider's flight (IO pp.99-100): it flies the whole battle at the level that clears the map, as flying infantry does; None: not a glider, or
    /// a glider brought down
    pub glider: Option<crate::craft::Craft>,
}

/// The WiGE MP a glider needs to stay up (IO p.99).
const GLIDER_STALL: i64 = 4;

/// Turns the capacitors take to charge after a discharge.
const RECHARGE: i64 = 6;

impl ProtoData {
    pub fn to_json(&self) -> Value {
        let mut v = json!({"kind": "proto", "tons": self.tons, "quad": self.quad, "booster": self.booster, "melee_system": self.melee_system, "wing": self.wing, "boxes": self.boxes,
            "shaken": self.shaken, "burning": self.burning, "point": self.point});
        // only a ProtoMech that can ride writes these
        if self.clamps {
            (v["clamps"], v["aboard"], v["thrown"]) = (json!(true), json!(self.aboard), json!(self.thrown));
        }
        if let Some(c) = self.glider {
            v["glider"] = c.to_json();
        }
        if self.edp {
            (v["edp"], v["charging"]) = (json!(true), json!(self.charging));
        }
        v
    }
    pub fn from_json(v: &Value) -> ProtoData {
        let flag = |k: &str| v[k].as_bool().unwrap_or(false);
        let mut boxes = [0; 5];
        for (i, x) in v["boxes"].as_array().into_iter().flatten().take(5).enumerate() {
            boxes[i] = x.as_i64().unwrap_or(0);
        }
        ProtoData {
            tons: v["tons"].as_i64().expect("a saved ProtoMech's tons"),
            quad: flag("quad"),
            booster: flag("booster"),
            melee_system: flag("melee_system"),
            wing: flag("wing"),
            boxes,
            shaken: flag("shaken"),
            burning: v["burning"].as_i64().unwrap_or(0),
            point: v["point"].as_i64(),
            clamps: flag("clamps"),
            aboard: v["aboard"].as_array().and_then(|a| Some((a[0].as_u64()? as usize, a[1].as_bool()?))),
            thrown: v["thrown"].as_i64(),
            glider: crate::craft::Craft::from_json(&v["glider"]),
            edp: flag("edp"),
            charging: v["charging"].as_i64().unwrap_or(0),
        }
    }
    /// Boxes crossed off at a location (the main gun has none).
    pub fn crossed(&self, loc: &str) -> i64 {
        BOXED.iter().position(|l| *l == loc).map_or(0, |i| self.boxes[i])
    }
    fn ultraheavy(&self) -> bool {
        self.tons >= ULTRAHEAVY_TONS
    }
}

/// How many boxes a location has (TW p.186).
fn boxes_of(loc: &str) -> i64 {
    match loc {
        HEAD | RIGHT_ARM | LEFT_ARM => 2,
        TORSO | LEGS => 3,
        _ => 0,
    }
}

/// Is the `n`th box of the location a shaded one, which costs the pilot a point (the record sheet, TW p.34)?
fn shaded(loc: &str, n: i64) -> bool {
    match loc {
        HEAD | RIGHT_ARM | LEFT_ARM => n == 2,
        TORSO => true,
        LEGS => n >= 2,
        _ => false,
    }
}

// ---- the file -----------------------------------------------------------------------------------------------------------
/// Internal structure (IO p.101): head, torso, each arm, a biped's legs, a quad's legs, main gun, by tons from 2.
const STRUCTURE: [[i64; 6]; 14] = [
    [1, 2, 1, 2, 4, 1],
    [1, 3, 1, 2, 4, 1],
    [1, 4, 1, 3, 5, 1],
    [1, 5, 1, 3, 5, 1],
    [2, 6, 2, 4, 8, 1],
    [2, 7, 2, 4, 8, 1],
    [2, 8, 2, 5, 9, 1],
    [2, 9, 2, 5, 9, 1],
    [3, 10, 3, 6, 12, 2],
    [3, 11, 3, 6, 12, 2],
    [3, 12, 3, 7, 13, 2],
    [3, 13, 3, 7, 13, 2],
    [4, 14, 4, 8, 14, 2],
    [4, 15, 4, 8, 14, 2],
];

/// The file's name of an item and the "(N)" after it: the rounds of a bin.
fn bin_line(line: &str) -> (String, Option<i64>) {
    let line = line.trim();
    if let Some((name, n)) = line.strip_suffix(')').and_then(|l| l.rsplit_once('(')) {
        if let Ok(n) = n.trim().parse::<i64>() {
            return (name.trim().to_string(), Some(n));
        }
    }
    (line.to_string(), None)
}

/// The name of a bin as `ammo` links it to its weapon: "Clan Ammo ProtoMech LRM-3" feeds the "Clan LRM 3".
fn bin_name(name: &str) -> String {
    let n = name.replace(" - Proto", "").replace("ProtoMech LRM", "LRM");
    match n.strip_prefix("Clan Ammo ") {
        Some(rest) => format!("Clan {} Ammo", rest.replace('-', " ")),
        None => n,
    }
}

pub fn parse(db: &EquipmentDb, text: &str, out: &mut String) -> Result<Mech, String> {
    let motion = first(text, "motion_type").ok_or("no <motion_type> in the file")?.to_lowercase();
    let quad = match motion.as_str() {
        "biped" => false,
        "quad" => true,
        "wige" => false,
        other => return Err(format!("{} ProtoMechs are not modelled", other)),
    };
    let glides = motion == "wige";
    let whole = |tag: &str| -> Result<i64, String> { Ok(number(text, tag)?.unwrap_or(0.0) as i64) };
    let tons = whole("tonnage")?;
    if !(2..=15).contains(&tons) {
        return Err(format!("a ProtoMech of {} tons", tons));
    }
    let mut edp = false;
    match whole("armor_type")? {
        42 | 0 => {}
        18 => edp = true,
        n => return Err(format!("ProtoMech armor of type {} is not modelled", n)),
    }
    let armor: Vec<i64> = block(text, "armor").ok_or("no <armor> in the file")?.iter().map(|s| s.parse::<i64>().map_err(|_| format!("<armor> holds {:?}", s))).collect::<Result<_, _>>()?;
    if !(5..=6).contains(&armor.len()) {
        return Err(format!("<armor> has {} numbers, not 5 or 6", armor.len()));
    }

    let mut m = Mech::new("biped");
    m.chassis = first(text, "Name").ok_or("no <Name> in the file")?;
    m.model = first(text, "Model").unwrap_or_default();
    m.mass = Some(tons);
    m.engine_desc = Some("Fusion Engine".to_string());
    m.armor_desc = Some("ProtoMech".to_string());
    m.structure_desc = Some("Standard".to_string());
    m.structure_type = StructureType::Standard;
    m.is_industrial = Some(false);
    m.tech_base = first(text, "type");
    m.cockpit_type = Some(String::new());
    m.gyro_type = Some(String::new());
    m.base_walk_mp = whole("cruiseMP")?;
    m.base_jump_mp = whole("jumpingMP")?;
    m.base_heat_sinks = 0;
    m.items.clear();
    m.crits = IndexMap::default();
    m.locations = IndexMap::default();
    // no leg or limb the 'Mech rules could ask about: this file answers for them
    m.leg_locations = Vec::new();
    m.limb_locations = Vec::new();
    m.side_torso_child = IndexMap::default();
    m.destroyed_leg_actuators = IndexMap::default();
    m.initial_sensor_slots = 0;
    m.max_armor = IndexMap::default();
    m.max_rear_armor = IndexMap::default();
    m.max_structure = IndexMap::default();
    m.armor_type = IndexMap::default();
    m.gunnery = 4;
    m.piloting = 5; // it never rolls against it (TM p.307 takes the 5 column of the skill table)

    let s = STRUCTURE[tons as usize - 2];
    let mut body: Vec<(&str, i64, i64)> = vec![(HEAD, armor[0], s[0]), (TORSO, armor[1], s[1])];
    if !quad {
        body.extend([(RIGHT_ARM, armor[2], s[2]), (LEFT_ARM, armor[3], s[2])]);
    }
    body.push((LEGS, armor[4], if quad { s[4] } else { s[3] }));
    if let Some(a) = armor.get(5) {
        body.push((MAIN_GUN, *a, s[5]));
    }
    for (l, a, st) in &body {
        m.locations.insert(l.to_string(), Location { armor: Num::I(*a), rear_armor: None, structure: Num::I(*st), destroyed: false });
        m.max_armor.insert(l.to_string(), *a);
        m.max_structure.insert(l.to_string(), *st);
        m.armor_type.insert(l.to_string(), ArmorType::Standard);
    }

    let mut data = ProtoData { tons, quad, booster: false, melee_system: false, wing: false, boxes: [0; 5], shaken: false, edp, charging: 0, glider: None, burning: 0, point: None, clamps: false, aboard: None, thrown: None };
    let mut special = Default::default();
    let mut unknown: Vec<String> = Vec::new();
    let idle: Vec<String> = Vec::new();
    for (tag, loc) in [
        ("Head Equipment", HEAD),
        ("Torso Equipment", TORSO),
        ("Right Arm Equipment", RIGHT_ARM),
        ("Left Arm Equipment", LEFT_ARM),
        ("Legs Equipment", LEGS),
        ("Main Gun Equipment", MAIN_GUN),
        ("Body Equipment", BODY),
    ] {
        let lines = block(text, tag).unwrap_or_default();
        if loc != BODY && !m.locations.contains_key(loc) {
            if !lines.is_empty() {
                return Err(format!("it has equipment at its {}, which it does not have", loc));
            }
            continue;
        }
        let mut slots: Vec<Slot> = Vec::new();
        for raw in lines {
            let (name, shots) = bin_line(&raw);
            let key: String = name.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            match key.as_str() {
                // the jets are in <jumpingMP>; extended ones make no difference in play (IO)
                "protomechjumpjet" | "extendedjumpjetsystem" => continue,
                "eiinterface" => continue, // the pilot's neural implant: no rules in a battle without the EI rules
                "clmyomerbooster" => {
                    data.booster = true;
                    continue;
                }
                "protoquadmeleesystem" => {
                    data.melee_system = true;
                    continue;
                }
                "protomechpartialwing" => {
                    m.base_jump_mp += WING_JUMP;
                    data.wing = true;
                    continue;
                }
                "protomagneticclamp" => {
                    data.clamps = true;
                    continue;
                }
                "clanelectricdischargeprotomech" | "electricdischargeprotomech" => continue, // the armor itself (`<armor_type>`)
                _ => {}
            }
            let name = if shots.is_some() { bin_name(&name) } else { name };
            let Some(name) = [name.clone(), format!("Clan {}", name)].into_iter().find(|n| db.lookup_equipment(n).is_some()) else {
                unknown.push(raw.clone());
                continue;
            };
            let mut made = crate::mtf_parser::build_crit_list(db, &[name], &mut special, false, &mut m.items, out);
            let slot = made.remove(0);
            if let Slot::Item(id) = slot {
                let it = &mut m.items[id];
                it.heat = it.heat.map(|_| 0); // no heat track (TW p.158)
                it.is_explosive = false; // a critical hit crosses off a box, whatever the weapon is made of (TW p.186)
                if let Some(n) = shots {
                    it.name = format!("{} ({})", it.name, n); // `ammo::attach_ammo` reads the rounds there
                }
            }
            slots.push(slot);
        }
        m.crits.insert(loc.to_string(), slots);
    }
    if glides {
        data.glider = Some(crate::craft::Craft { on: true, ..crate::craft::Craft::new(false, m.base_walk_mp) });
    }
    if !unknown.is_empty() {
        unknown.sort();
        unknown.dedup();
        return Err(format!("unmodeled ProtoMech equipment: {}", unknown.join(", ")));
    }
    if !idle.is_empty() {
        out.push_str(&format!("NOTE: no effect in play yet: {}.\n", idle.join(", ")));
    }
    m.kind_data = Some(Box::new(KindData::Proto(data)));
    crate::mech_state::snapshot_round_capability(&mut m);
    Ok(m)
}

/// How many ProtoMechs a Point of `team` has: the `PROTOS_PER_ACTIVATION` setting, the team's own if it has one, 5 by the book (TW p.184). 1: each is a
/// unit of its own.
fn point_size(cfg: &crate::config::Config, team: &str) -> i64 {
    if let Some(n) = cfg.values.get(crate::team_settings::KEY).and_then(|t| t[team]["PROTOS_PER_ACTIVATION"].as_i64()) {
        return n.max(1);
    }
    if cfg.has("PROTOS_PER_ACTIVATION") { cfg.i("PROTOS_PER_ACTIVATION").max(1) } else { 5 }
}

/// Puts the ProtoMechs of a new battle in Points: each side's, in the order of its list. Points never merge as they lose members (TW p.184).
pub fn muster(cfg: &crate::config::Config, units: &mut [Mech]) {
    let mut seen: Vec<(String, i64)> = Vec::new();
    let mut points = 0;
    let mut current: IndexMap<String, i64> = IndexMap::default();
    for m in units.iter_mut() {
        let Some(team) = m.team.clone() else { continue }; // `Scenario::from_settings` reads the units first and gives them their sides after
        let Some(d) = m.proto_mut() else { continue };
        if d.point.is_some() {
            continue; // a saved battle has its Points
        }
        let i = seen.iter().position(|(t, _)| *t == team).unwrap_or_else(|| {
            seen.push((team.clone(), 0));
            seen.len() - 1
        });
        if seen[i].1 % point_size(cfg, &team) == 0 {
            points += 1;
            current.insert(team.clone(), points);
        }
        seen[i].1 += 1;
        d.point = Some(current[&team]);
    }
}

/// Do these two take their turns together?
pub fn same_point(a: &Mech, b: &Mech) -> bool {
    matches!((a.proto().and_then(|d| d.point), b.proto().and_then(|d| d.point)), (Some(x), Some(y)) if x == y) && a.team == b.team
}

/// How many turns a list of one side's units has: a Point counts once.
pub fn turns(b: &Battle, list: &[UnitId]) -> i64 {
    list.iter().enumerate().filter(|(i, u)| !list[..*i].iter().any(|v| same_point(&b.units[*v], &b.units[**u]))).count() as i64
}

// ---- movement -----------------------------------------------------------------------------------------------------------
/// Legs: one box -1 Walking MP, two half of it (round up), three none at all (TW p.186).
pub fn walk_mp(m: &Mech) -> i64 {
    let base = m.base_walk_mp;
    let hurt = match m.proto().map_or(0, |d| d.crossed(LEGS)) {
        0 => base,
        1 => base - 1,
        2 => (base + 1) / 2,
        _ => 0,
    };
    (hurt - m.imp_mp.unwrap_or(0)).max(0)
}

pub fn run_mp(m: &Mech) -> i64 {
    let walk = walk_mp(m);
    if m.proto().is_some_and(|d| d.booster) { 2 * walk } else { (3 * walk + 1) / 2 }
}

/// Torso: one box -1 Jumping MP, two half of it (round up); no legs, no jump (TW p.186).
pub fn jump_mp(m: &Mech) -> i64 {
    let Some(d) = m.proto() else { return 0 };
    if d.crossed(LEGS) >= 3 {
        return 0;
    }
    let base = m.base_jump_mp;
    let hurt = match d.crossed(TORSO) {
        0 => base,
        1 => base - 1,
        _ => (base + 1) / 2,
    };
    (hurt - m.imp_mp.unwrap_or(0)).max(0)
}

pub fn legless(m: &Mech) -> bool {
    m.proto().is_some_and(|d| d.crossed(LEGS) >= 3)
}

/// The Myomer Booster was needed for this move: 2D6, on a 2 the pilot takes a point at once (TW p.187).
pub fn after_move(b: &mut Battle, u: UnitId) {
    let m = &b.units[u];
    if !m.proto().is_some_and(|d| d.booster) || m.move_mode != "Run" || m.mp_spent <= (3 * walk_mp(m) + 1) / 2 {
        return;
    }
    let roll = b.roll_2d6();
    let nm = b.units[u].name_of();
    b.log(format!("  [Movement] {}: used its Myomer Booster - 2D6 {}: {} (TW p.187).", nm, roll, if roll == 2 { "the pilot takes 1 point" } else { "no harm" }));
    if roll == 2 {
        hurt_pilot(b, u, "myomer booster");
    }
}

/// Is it without legs, with an arm left to drag itself round by?
pub fn can_drag(m: &Mech) -> bool {
    legless(m) && !crate::mech_state::pilot_unconscious(m) && [RIGHT_ARM, LEFT_ARM].iter().any(|a| m.locations.get(*a).is_some_and(|l| !l.destroyed))
}

/// Without legs but with an arm left it may still turn one hexside in its Movement Phase, which counts as Running (TW p.186): it does when the
/// nearest enemy is outside its front arc.
pub fn drag_round(b: &mut Battle, u: UnitId) {
    let m = &b.units[u];
    if !can_drag(m) {
        return;
    }
    let spot = |v: UnitId| b.units[v].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok());
    let (Some(here), Ok(facing)) = (spot(u), crate::hex_geometry::compass_to_facing(&m.facing)) else { return };
    let foes = (0..b.units.len()).filter(|v| b.units[*v].team != m.team && !b.units[*v].destroyed).filter_map(spot);
    let Some(there) = foes.filter(|h| *h != here).min_by_key(|h| crate::los::hex_distance(here, *h)) else { return };
    let turn = crate::bttt::turn_toward(here, facing, there);
    if turn == 0 {
        return;
    }
    let to = crate::hex_geometry::facing_to_compass((facing + turn).rem_euclid(6)).unwrap().to_string();
    let nm = m.name_of();
    b.log(format!("  [Movement] {}: drags itself round one hexside to face {} - counts as Running (TW p.186).", nm, to));
    b.units[u].facing = to;
    b.units[u].move_mode = "Run".into();
}

// ---- hits ---------------------------------------------------------------------------------------------------------------
/// The location for a 2D6 roll (TW p.185); None: a near miss. `special`: the table for blasts, falls, crashes and collisions, which has none.
pub fn location_for(m: &Mech, roll: i64, special: bool) -> Option<&'static str> {
    let d = m.proto().expect("a ProtoMech");
    let l = match (roll, special) {
        (2, _) => MAIN_GUN,
        (3 | 11, false) => return None,
        (3 | 4 | 10 | 11, true) => LEGS,
        (4, false) | (5, true) => RIGHT_ARM,
        (5 | 9, false) => LEGS,
        (6..=8, _) => TORSO,
        (10, false) | (9, true) => LEFT_ARM,
        (12, _) => HEAD,
        _ => panic!("no ProtoMech hit location for a roll of {}", roll),
    };
    Some(if l == MAIN_GUN && !m.locations.contains_key(MAIN_GUN) {
        TORSO
    } else if d.quad && (l == RIGHT_ARM || l == LEFT_ARM) {
        LEGS // a quad's arms are its front legs (IO p.100)
    } else {
        l
    })
}

/// Where damage goes from a location that is gone (TW p.185): the torso, from the head too.
pub fn transfer(loc: &str) -> Option<&'static str> {
    (loc != TORSO).then_some(TORSO)
}

/// Where the hits of one attack land, with the chance of each; what is missing to 1 is near misses.
pub fn spread(m: &Mech) -> Vec<(f64, &'static str)> {
    let mut out: Vec<(f64, &'static str)> = Vec::with_capacity(6);
    for roll in 2..=12i64 {
        let Some(l) = location_for(m, roll, false) else { continue };
        let p = (6 - (roll - 7).abs()) as f64 / 36.0;
        match out.iter_mut().find(|(_, x)| *x == l) {
            Some(row) => row.0 += p,
            None => out.push((p, l)),
        }
    }
    out
}

/// The damage still needed until it is gone: its torso, or all of it, whichever comes first, near misses included.
pub fn toughness(m: &Mech) -> f64 {
    let left = |l: &str| m.locations.get(l).filter(|e| !e.destroyed).map_or(0.0, |e| e.armor.f().max(0.0) + e.structure.f().max(0.0));
    let rows = spread(m);
    let lands: f64 = rows.iter().map(|r| r.0).sum();
    let straight: f64 = rows.iter().filter(|(_, l)| *l == TORSO || left(l) == 0.0).map(|r| r.0).sum();
    (left(TORSO) / straight.max(0.01)).min(m.locations.keys().map(|l| left(l)).sum::<f64>() / lands)
}

/// A hit of one attack: roll for the location, then the damage. `collision`: a fall, a crash or a unit running into it (no near miss, TW p.185).
pub fn strike(b: &mut Battle, u: UnitId, damage: i64, dtype: DamageType, tag: &str, collision: bool) -> Option<String> {
    let special = collision || dtype == DamageType::AreaEffect;
    let roll = b.roll_2d6();
    let table = if special { "Special ProtoMech Hit Location Table" } else { "ProtoMech Hit Location Table" };
    let Some(loc) = location_for(&b.units[u], roll, special) else {
        b.log(format!("      {}{} roll {}: a near miss - no damage (TW p.185).", tag, table, roll));
        // ...but it finds a glider's wings (IO p.99)
        if b.units[u].proto().is_some_and(|d| d.glider.is_some()) {
            b.units[u].base_walk_mp = (b.units[u].base_walk_mp - 1).max(0);
            b.log("      The wings are hit all the same: 1 MP less (IO p.99).");
            stall(b, u);
        }
        return None;
    };
    b.log(format!("      {}{} roll {}: {}.", tag, table, roll, loc));
    apply_damage(b, u, loc, Num::I(damage), "armor", dtype);
    Some(loc.to_string())
}

/// Damage in 5-point groups on the special table.
pub fn groups(b: &mut Battle, u: UnitId, total: i64, dtype: DamageType, tag: &str) {
    let mut left = total;
    while left > 0 && !b.is_destroyed(u) {
        strike(b, u, left.min(5), dtype, tag, true);
        left -= 5;
    }
}

/// `piloting_rolls::resolve_fall` for a unit that does not fall: a drop of two levels or more does a tenth of its tons for each level and one more
/// (TW p.151), on the special table.
pub fn drop_down(b: &mut Battle, u: UnitId, levels: i64) {
    if levels < 2 || b.is_destroyed(u) {
        return;
    }
    let damage = crate::piloting_rolls::fall_damage(&b.units[u]) * (levels + 1);
    let nm = b.units[u].name_of();
    b.log(format!("    {} drops {} levels: {} damage in 5-point groups (TW p.151).", nm, levels, damage));
    new_attack(b, u);
    groups(b, u, damage, DamageType::Impact, "");
}

/// Several attacks struck: each may cost the pilot a point again.
pub fn new_attack(b: &mut Battle, u: UnitId) {
    if let Some(d) = b.units[u].proto_mut() {
        d.shaken = false;
    }
}

fn hurt_pilot(b: &mut Battle, u: UnitId, why: &str) {
    crate::mech_state::pilot_hit(&mut b.units[u], 1, false);
    b.pilot_hit_ev(u, why);
}

/// Crosses off `n` boxes of a location, left to right, with what each brings (TW p.186). More than it has do nothing.
pub fn cross(b: &mut Battle, u: UnitId, loc: &str, n: i64) {
    let Some(i) = BOXED.iter().position(|l| *l == loc) else { return };
    let mut pilot = false;
    for _ in 0..n {
        let d = b.units[u].proto_mut().unwrap();
        if d.boxes[i] >= boxes_of(loc) {
            b.log(format!("      {}: no box left to cross off - no further effect (TW p.185).", loc));
            break;
        }
        d.boxes[i] += 1;
        let now = d.boxes[i];
        pilot |= shaded(loc, now);
        let effect = match (loc, now) {
            (HEAD, 1) => "sensors damaged, +1 to all its attacks".to_string(),
            (HEAD, _) => "the head is destroyed: +2 to all its attacks and none at long range".to_string(),
            (RIGHT_ARM | LEFT_ARM, 1) => "+1 to hit with that arm's weapons and the main gun".to_string(),
            (RIGHT_ARM | LEFT_ARM, _) => "the arm is destroyed with its weapons; +2 to hit with the main gun".to_string(),
            (LEGS, 3) => "the legs are gone: it cannot move or jump".to_string(),
            (LEGS, _) => format!("Walking MP now {}", walk_mp(&b.units[u])),
            (_, 3) => "engine and ProtoMech destroyed, the pilot killed".to_string(),
            _ => format!("Jumping MP now {}", jump_mp(&b.units[u])),
        };
        b.log(format!("      {} box {} of {}: {} (TW p.186).", loc, now, boxes_of(loc), effect));
        if loc == TORSO && now < 3 {
            torso_weapon(b, u);
        }
        if now == boxes_of(loc) {
            lose(b, u, loc);
        }
    }
    if pilot && !b.units[u].proto().unwrap().shaken {
        b.units[u].proto_mut().unwrap().shaken = true;
        hurt_pilot(b, u, "shaded critical hit box");
        let (nm, h) = (b.units[u].name_of(), b.units[u].pilot_hits);
        b.log(format!("      A shaded box: {}'s pilot takes 1 point ({}/6, TW p.185).", nm, h));
    }
}

/// The location is gone, by its boxes or by its structure.
fn lose(b: &mut Battle, u: UnitId, loc: &str) {
    let l = b.units[u].locations.get_mut(loc).unwrap();
    l.destroyed = true;
    l.structure = Num::I(0);
    mark_all_crits_destroyed(b, u, loc);
}

/// Its structure is gone (`apply_damage`): every box still open is crossed off (TW p.185).
pub fn location_lost(b: &mut Battle, u: UnitId, loc: &str) {
    let open = boxes_of(loc) - b.units[u].proto().unwrap().crossed(loc);
    if open > 0 && loc != TORSO {
        cross(b, u, loc, open);
    } else if open > 0 {
        // the unit is gone with it: no weapon to roll for any more
        b.units[u].proto_mut().unwrap().boxes[1] = 3;
        if !b.units[u].proto().unwrap().shaken {
            hurt_pilot(b, u, "torso destroyed");
        }
    }
}

/// A torso critical hit may take a weapon (TW p.186; ultraheavies and quads IO p.100): Torso Weapon A, B...
fn torso_weapon(b: &mut Battle, u: UnitId) {
    let d = b.units[u].proto().unwrap();
    let (quad, ultra) = (d.quad, d.ultraheavy());
    let die = b.pick_number(6);
    let nth = match (quad, ultra) {
        (false, false) => if die <= 4 { Some((die - 1) / 2) } else { None },
        (false, true) => Some((die - 1) / 2),
        (true, false) => if die <= 4 { Some(die - 1) } else { None },
        (true, true) => Some(die - 1),
    };
    let Some(nth) = nth else {
        b.log(format!("      Torso weapon 1D6 {}: no additional effect.", die));
        return;
    };
    let letter = (b'A' + nth as u8) as char;
    // the weapons as built: a lost one keeps its letter
    let m = &b.units[u];
    let slots = m.crits.get(TORSO).map_or(0, |v| v.len());
    let weapon = |i: usize| -> Option<(ItemId, bool)> {
        match (&m.crits[TORSO][i], m.destroyed_slot_info.get(&(TORSO.to_string(), i))) {
            (_, Some(info)) => info.instance_id.map(|id| (id, true)),
            (Slot::Item(id), None) => Some((*id, false)),
            _ => None,
        }
    };
    let list: Vec<(usize, ItemId, bool)> = (0..slots).filter_map(|i| weapon(i).map(|(id, gone)| (i, id, gone))).filter(|(_, id, _)| m.items[*id].category.as_deref() == Some("weapon")).collect();
    match list.get(nth as usize) {
        Some((slot, id, false)) => {
            let (slot, name) = (*slot, m.items[*id].name.clone());
            b.log(format!("      Torso weapon 1D6 {}: Weapon {}, its {}, is destroyed.", die, letter, name));
            crate::damage_resolution::destroy_slot_quietly(b, u, TORSO, slot);
        }
        Some(_) => b.log(format!("      Torso weapon 1D6 {}: Weapon {} is already gone.", die, letter)),
        None => b.log(format!("      Torso weapon 1D6 {}: it has no Weapon {}.", die, letter)),
    }
}

/// Damage has reached the structure of `loc` and left some: the Determining Critical Hits Table (Core p.91), its results crossed off as boxes. A 12
/// takes a head or a limb off, which is all of its boxes; the torso takes three hits.
pub fn critical_roll(b: &mut Battle, u: UnitId, loc: &str, modifier: i64) {
    let d = b.units[u].proto().unwrap();
    if loc == MAIN_GUN && !(d.quad && d.ultraheavy()) {
        b.log("      The main gun takes no critical hits (TW p.186).");
        return;
    }
    let raw = b.roll_2d6();
    let roll = (raw + modifier).max(2);
    let n = match roll {
        ..=7 => 0,
        8 | 9 => 1,
        10 | 11 => 2,
        _ => 3,
    };
    let shown = if modifier != 0 { format!("{} ({} {:+})", roll, raw, modifier) } else { roll.to_string() };
    b.log(format!("      Critical roll at the {}: {} - {}.", loc, shown, match n { 0 => "none".to_string(), 3 if loc != TORSO => "blown off".to_string(), n => format!("{} critical hit{}", n, if n > 1 { "s" } else { "" }) }));
    if n == 0 {
        return;
    }
    if loc == MAIN_GUN {
        b.log("      The main gun of an ultraheavy quad is destroyed by any critical hit (IO p.100).");
        lose(b, u, loc);
        return;
    }
    cross(b, u, loc, if n == 3 { boxes_of(loc) - b.units[u].proto().unwrap().crossed(loc) } else { n });
    if loc == TORSO && b.units[u].proto().is_some_and(|d| d.edp) && !b.is_destroyed(u) {
        b.log("      Ruptured capacitors: 5 more damage to the Torso (IO p.65).");
        apply_damage(b, u, TORSO, Num::I(5), "armor", DamageType::Energy);
    }
}

/// Is it charging its capacitors this turn? A person may rest them (`charge_pause`), which wakes the energy weapons and stops the count.
fn charging(b: &Battle, u: UnitId) -> bool {
    let m = &b.units[u];
    let paused = m.side_name.as_ref().and_then(|n| b.player.unit(n)).and_then(|c| c.charge_pause) == Some(true);
    !paused && m.proto().is_some_and(|d| d.charging > 0)
}

/// A glider in the air that no longer has the 4 MP to stay there comes down (IO p.100): 8+ to land it, else 2 damage a level in 5-point clusters,
/// and on the ground it has 1 MP (p.99).
pub fn stall(b: &mut Battle, u: UnitId) {
    let Some(level) = b.units[u].proto().and_then(|d| d.glider).and_then(|c| c.aloft()) else { return };
    if walk_mp(&b.units[u]) >= GLIDER_STALL || b.is_destroyed(u) {
        return;
    }
    let ground = b.units[u].hex.as_deref().and_then(|h| b.board.hexes.get(h)).map_or(0, |i| i.surface_level.unwrap_or(i.level));
    let fallen = (level - ground).max(0);
    let legs = b.units[u].proto().unwrap().crossed(LEGS);
    b.units[u].proto_mut().unwrap().glider = None;
    b.units[u].base_walk_mp = 1;
    let roll = b.roll_2d6();
    let down = roll >= 8 && legs < boxes_of(LEGS);
    let nm = b.units[u].name_of();
    b.log(format!("      {} can no longer stay up: landing roll {} (needs 8) - {} (IO p.100).", nm, roll, if down { "it lands" } else { "it crashes" }));
    if !down && fallen > 0 {
        new_attack(b, u);
        groups(b, u, 2 * fallen, DamageType::Impact, "");
    }
}

/// A turn of charging goes by.
pub fn end_turn(b: &mut Battle, u: UnitId) {
    if charging(b, u) {
        if let Some(d) = b.units[u].proto_mut() {
            d.charging -= 1;
        }
    }
}

/// A frenzy that lands with the armor charged: a 'Mech's taser at -2 on its effect roll, or 1 more damage to a platoon (2 to augmented men) (IO p.64).
/// Returns the extra damage.
pub fn discharge(b: &mut Battle, u: UnitId, target: UnitId) -> i64 {
    if !b.units[u].proto().is_some_and(|d| d.edp && d.charging == 0) {
        return 0;
    }
    b.units[u].proto_mut().unwrap().charging = RECHARGE;
    let nm = b.units[u].name_of();
    b.log(format!("    {}'s armor discharges (IO p.64).", nm));
    if b.units[target].is_platoon() {
        return if b.units[target].infantry().is_some_and(|d| d.shunt || d.sharp || d.myomer) { 2 } else { 1 };
    }
    let turn = b.units[u].turn_number;
    crate::advanced_weapons::taser_strike(b, u, target, turn, -2);
    0
}

/// Infernos: every three missiles of the phase take a location, near misses aside (TW p.142).
pub fn infernos(b: &mut Battle, u: UnitId, missiles: i64) {
    let d = b.units[u].proto_mut().unwrap();
    d.burning += missiles;
    let n = d.burning;
    let nm = b.units[u].name_of();
    b.log(format!("      {} is hit by {} inferno missile{}: {} this phase, a location for every 3 once all have landed (TW p.142).", nm, missiles, if missiles == 1 { "" } else { "s" }, n));
}

/// After every phase: what the infernos did, and a fresh page for the pilot.
pub fn end_of_phase(b: &mut Battle, u: UnitId) {
    stall(b, u);
    let Some(d) = b.units[u].proto_mut() else { return };
    d.shaken = false;
    let n = std::mem::take(&mut d.burning) / 3;
    for i in 1..=n {
        if b.is_destroyed(u) {
            return;
        }
        new_attack(b, u);
        let roll = b.roll_2d6();
        let nm = b.units[u].name_of();
        let Some(loc) = location_for(&b.units[u], roll, false) else {
            b.log(format!("    Infernos on {} ({}/{}): roll {}, a near miss - no effect (TW p.142).", nm, i, n, roll));
            continue;
        };
        if b.units[u].locations[loc].destroyed {
            b.log(format!("    Infernos on {} ({}/{}): roll {}, {} - already gone.", nm, i, n, roll, loc));
            continue;
        }
        b.log(format!("    Infernos on {} ({}/{}): roll {}, {} is destroyed (TW p.142).", nm, i, n, roll, loc));
        let l = b.units[u].locations.get_mut(loc).unwrap();
        l.armor = Num::I(0);
        lose(b, u, loc);
        location_lost(b, u, loc);
    }
    if let Some(d) = b.units[u].proto_mut() {
        d.shaken = false;
    }
}

pub fn cause_of_loss(m: &Mech) -> Option<String> {
    let d = m.proto()?;
    if d.crossed(TORSO) >= 3 || m.locations[TORSO].destroyed {
        return Some("Torso Destroyed".into());
    }
    if m.pilot_hits >= 6 {
        return Some("6 Pilot Hits".into());
    }
    if legless(m) && get_weapons(m).is_empty() {
        return Some("Immobile, No Working Weapons".into());
    }
    None
}

/// Does it withdraw (TW p.258)? Its whole Point does, once three or more of the Point are crippled or destroyed (of a Point that took the
/// field with fewer than three, once all of them are).
pub fn withdraws(b: &Battle, u: UnitId) -> bool {
    let point: Vec<UnitId> = (0..b.units.len()).filter(|v| *v == u || same_point(&b.units[*v], &b.units[u])).collect();
    let bad = point.iter().filter(|v| b.units[**v].destroyed || is_crippled(&b.units[**v])).count();
    bad >= point.len().min(3)
}

/// Crippled (TW p.258): no weapon left, or four points on the pilot.
pub fn is_crippled(m: &Mech) -> bool {
    m.pilot_hits >= 4 || get_weapons(m).is_empty()
}

// ---- its fire -----------------------------------------------------------------------------------------------------------
/// The modifiers all its attacks have: the head's boxes (TW p.186), a haywire pod (Core p.193).
pub fn condition_parts(b: &Battle, u: UnitId) -> Parts {
    let mut p: Parts = Vec::new();
    put(&mut p, "damaged sensors", b.units[u].proto().map_or(0, |d| d.crossed(HEAD)));
    put(&mut p, "haywire pod", if crate::electronics::haywire_on(&b.units[u]) { 1 } else { 0 });
    p
}

/// `attack_resolution::firing_conditions`: (to-hit modifier, weapons that cannot fire, the note).
pub fn conditions(b: &Battle, u: UnitId) -> Option<(i64, HashSet<ItemId>, String)> {
    let m = &b.units[u];
    let d = m.proto()?;
    // no attack while riding, nor in the turn it comes off (TW pp.224, 226)
    if crate::carriers::of(m).is_some() || crate::anti_mech::thrown_now(m) {
        return None;
    }
    let mut out: HashSet<ItemId> = HashSet::default();
    if !d.quad && d.crossed(RIGHT_ARM) >= 2 && d.crossed(LEFT_ARM) >= 2 {
        out.extend(at(m, MAIN_GUN)); // nothing left to hold it (TW p.186)
    }
    // the energy weapons are dead while the capacitors charge (IO p.65)
    if charging(b, u) {
        out.extend((0..m.items.len()).filter(|&w| m.items[w].damage_type.as_deref() == Some("Energy")));
    }
    let parts = condition_parts(b, u);
    let note = parts.iter().map(|(l, n)| format!("{} {:+}", l, n)).collect::<Vec<_>>().join(", ");
    Some((parts.iter().map(|x| x.1).sum(), out, note))
}

/// The items mounted at a location.
fn at(m: &Mech, loc: &str) -> Vec<ItemId> {
    m.crits.get(loc).into_iter().flatten().filter_map(|s| if let Slot::Item(i) = s { Some(*i) } else { None }).collect()
}

/// What damaged arms add to this weapon's number (TW p.186): +1 for its own damaged arm; for the main gun +1 a damaged arm and +2 a lost one.
pub fn arm_modifier(m: &Mech, locations: &[String]) -> i64 {
    let Some(d) = m.proto() else { return 0 };
    match locations.first().map(|s| s.as_str()) {
        Some(MAIN_GUN) => d.crossed(RIGHT_ARM) + d.crossed(LEFT_ARM),
        Some(l @ (RIGHT_ARM | LEFT_ARM)) => d.crossed(l).min(1),
        _ => 0,
    }
}

/// Without a head it attacks nothing at long range (TW p.186).
pub fn blind_at(m: &Mech, bracket: Option<&str>) -> bool {
    bracket == Some("long") && m.proto().is_some_and(|d| d.crossed(HEAD) >= 2)
}

/// The arms' weapons may not fire in the same turn as the main gun (TW p.184): of a declaration that has both, the half worth less is dropped.
/// `worth` is what a weapon is expected to do; `fired` what this unit has already declared this turn.
pub fn one_grip(m: &Mech, weapons: &mut Vec<ItemId>, fired: &[ItemId], worth: &mut dyn FnMut(ItemId) -> f64) -> Option<&'static str> {
    m.proto()?;
    let gun = at(m, MAIN_GUN);
    let arms: Vec<ItemId> = [at(m, RIGHT_ARM), at(m, LEFT_ARM)].concat();
    let has = |list: &[ItemId], of: &[ItemId]| list.iter().any(|w| of.contains(w));
    let (gun_now, arms_now) = (has(weapons, &gun), has(weapons, &arms));
    let drop_gun = if has(fired, &arms) {
        gun_now
    } else if has(fired, &gun) {
        false
    } else if gun_now && arms_now {
        let mut sum = |of: &[ItemId]| -> f64 { weapons.iter().filter(|w| of.contains(w)).map(|w| worth(*w)).sum() };
        sum(&gun) < sum(&arms)
    } else {
        return None;
    };
    if drop_gun {
        weapons.retain(|w| !gun.contains(w));
        return Some("main gun");
    }
    if arms_now {
        weapons.retain(|w| !arms.contains(w));
        return Some("arms");
    }
    None
}

// ---- the frenzy ---------------------------------------------------------------------------------------------------------
/// The base number of a frenzy, where a 'Mech has its Piloting Skill (TW p.187).
pub const FRENZY_TN: i64 = 4;
pub const FRENZY: &str = "frenzy";

/// What a frenzy does (TW p.187; 10 tons and more IO p.100), 2 more for each 5 tons with the quad melee system.
pub fn frenzy_damage(d: &ProtoData) -> i64 {
    let base = if d.tons <= 5 { 1 } else if d.tons < ULTRAHEAVY_TONS { 2 } else { 3 };
    base + if d.melee_system { 2 * ((d.tons + 4) / 5) } else { 0 }
}

/// May it go into a frenzy at `target`: a unit on the ground in its own hex?
pub fn may_frenzy(b: &Battle, u: UnitId, target: UnitId) -> bool {
    b.units[u].proto().is_some() && b.units[target].airborne().is_none() && crate::hex_share::together(b, u, target)
}

/// Its one physical attack, on the Kick Location Table of a standing 'Mech, the standard one otherwise.
pub fn frenzy(b: &Battle, u: UnitId, target: UnitId) -> Option<crate::physical::PhysOption> {
    if !may_frenzy(b, u, target) {
        return None;
    }
    let table = if b.units[target].lies_low() { "standard" } else { "kick" };
    Some(crate::physical::PhysOption::new(FRENZY.into(), 0, frenzy_damage(b.units[u].proto()?), table, Vec::new()))
}

// ---- the log ------------------------------------------------------------------------------------------------------------
pub fn status(b: &mut Battle, u: UnitId) -> String {
    let gone = b.is_destroyed(u);
    let m = &b.units[u];
    let d = m.proto().expect("a ProtoMech");
    let mut flags: Vec<String> = BOXED.iter().enumerate().filter(|(i, _)| d.boxes[*i] > 0).map(|(i, l)| format!("{} {}/{}", l, d.boxes[i], boxes_of(l))).collect();
    if m.pilot_hits > 0 {
        flags.push(format!("pilot {}/6", m.pilot_hits));
    }
    if crate::mech_state::pilot_unconscious(m) {
        flags.push("pilot unconscious".into());
    }
    if m.locations.get(MAIN_GUN).is_some_and(|l| l.destroyed) {
        flags.push("main gun gone".into());
    }
    if gone {
        flags.push(format!("DESTROYED ({})", m.cause_of_death.clone().unwrap_or_else(|| "None".into())));
    }
    format!(
        "{} @ {} {}: HP {}, walk {} / run {} / jump {}{}",
        m.name_of(),
        m.hex.clone().unwrap_or_else(|| "None".into()),
        m.facing,
        crate::pyfmt::py_fmt_g(crate::attack_resolution::total_hp(m).f()),
        walk_mp(m),
        run_mp(m),
        jump_mp(m),
        if flags.is_empty() { String::new() } else { format!(" [{}]", flags.join(", ")) }
    )
}

// ---- Battle Value ---------------------------------------------------------------------------------------------------------
/// Kilograms a shot weighs (MegaMek's AmmoType: a ProtoMech's rounds are counted by weight, TM p.306), by the bin's weapon and its rack.
pub fn shot_weight(ammo_type: &str, rack: f64) -> f64 {
    match ammo_type {
        "LRM" | "LRM_STREAK" => 8.33 * rack,
        "SRM" => 10.0 * rack,
        "SRM_STREAK" => if rack == 2.0 { 10.0 } else { 10.0 * rack }, // (as MegaMek has it)
        "MG" | "MG_LIGHT" => 5.0,
        "MG_HEAVY" => 10.0,
        "APGAUSS" => 25.0,
        "CHEMICAL_LASER" => 33.33,
        "PLASMA" => 100.0,
        "AC_LBX" => 20.0,
        _ => 1000.0 / 40.0,
    }
}
