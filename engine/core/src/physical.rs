// Translated from INTEGRATION__physical.py (session 22). Part 1: the location tables; the Physical Attack Phase follows.
use crate::battle::{Battle, UnitId};
use crate::hit_location::resolve_hit_location;
use crate::mech_state::has_torso_cockpit;


/// (1-3, 4-6), p.81
pub fn kick_table(side: &str) -> (&'static str, &'static str) {
    match side {
        "left" => ("Left Leg", "Left Leg"),
        "right" => ("Right Leg", "Right Leg"),
        "front" | "rear" => ("Right Leg", "Left Leg"),
        other => panic!("KeyError: {}", other),
    }
}

pub fn punch_table(side: &str) -> [&'static str; 6] {
    match side {
        "left" => ["Left Torso", "Left Torso", "Center Torso", "Left Arm", "Left Arm", "Head"],
        "right" => ["Right Torso", "Right Torso", "Center Torso", "Right Arm", "Right Arm", "Head"],
        "front" | "rear" => ["Right Arm", "Right Torso", "Center Torso", "Left Torso", "Left Arm", "Head"],
        other => panic!("KeyError: {}", other),
    }
}

/// Quad 'Mech Kick Location Table (Core p.239), 1D6: the 'Mech's own side takes its front leg on 1-3 and its rear leg on 4-6; from the front or
/// rear the right-hand legs come up on 1-3 and the left-hand legs on 4-6 (front legs for a front attack, rear legs for a rear one).
pub fn quad_kick_location(side: &str, die: i64) -> &'static str {
    let low = die <= 3;
    match (side, low) {
        ("left", true) => "Front Left Leg",
        ("left", false) => "Rear Left Leg",
        ("right", true) => "Front Right Leg",
        ("right", false) => "Rear Right Leg",
        ("rear", true) => "Rear Right Leg",
        ("rear", false) => "Rear Left Leg",
        (_, true) => "Front Right Leg",
        (_, false) => "Front Left Leg",
    }
}

/// Quad 'Mech Punch Location Table (Core p.239), 1D6. The side tables hold both legs of that side (4 front, 5 rear); the front / rear table
/// holds the right leg on 1 and the left leg on 5, both of the attacked end. (Cause of the old gap: the biped table's arms were turned into
/// front legs, so a rear leg could not be hit by a side punch and a rear punch struck front legs.)
pub fn quad_punch_location(side: &str, die: i64) -> &'static str {
    match (side, die) {
        (_, 3) => "Center Torso",
        (_, 6) => "Head",
        ("left", 1 | 2) => "Left Torso",
        ("right", 1 | 2) => "Right Torso",
        ("left", 4) => "Front Left Leg",
        ("left", _) => "Rear Left Leg",
        ("right", 4) => "Front Right Leg",
        ("right", _) => "Rear Right Leg",
        ("rear", 1) => "Rear Right Leg",
        ("rear", 5) => "Rear Left Leg",
        (_, 1) => "Front Right Leg",
        (_, 5) => "Front Left Leg",
        (_, 2) => "Right Torso",
        _ => "Left Torso",
    }
}

/// The part of the quad's Punch Location Table that is legs: two results of six, from every side.
pub const QUAD_PUNCH_LEGS: f64 = 2.0 / 6.0;

fn is_quad(mech_type: &str) -> bool {
    mech_type == "quad" || mech_type == "quadvee"
}

/// The location a physical attack's hit strikes: the standard table (2D6), or the kick / punch table (1D6).
pub fn location(b: &mut Battle, table: &str, side: &str, target: UnitId) -> String {
    if table == "standard" {
        let roll = b.roll_2d6();
        return resolve_hit_location(b, target, roll, side);
    }
    let die = b.pick_number(6);
    let quad = is_quad(&b.units[target].mech_type);
    if table == "kick" {
        if quad {
            return quad_kick_location(side, die).to_string();
        }
        let k = kick_table(side);
        return (if die <= 3 { k.0 } else { k.1 }).to_string();
    }
    let punch = |die: i64| -> String { if quad { quad_punch_location(side, die).to_string() } else { punch_table(side)[(die - 1) as usize].to_string() } };
    let mut loc = punch(die);
    while loc == "Head" && b.units[target].locations["Head"].destroyed && has_torso_cockpit(&b.units[target]) {
        let die = b.pick_number(6);
        loc = punch(die);
    }
    loc
}

// =============================================================================================================
// Options (what a mech could do), Reach, base TN
// =============================================================================================================
use crate::fasthash::HashSet;

use crate::fasthash::IndexMap;

use crate::arcs;
use crate::attack_resolution::weapon_locations;
use crate::equipment::{ItemId, Slot};
use crate::mech_state::*;
use crate::physical_gear as gear;
use crate::pyfmt::Num;

pub const ARMS: [&str; 2] = ["Left Arm", "Right Arm"];
pub const PUNCH_MOD: i64 = -1;
pub const KICK_MOD: i64 = -1;
pub const AES_PHYSICAL_MOD: i64 = -1;
pub const FLAIL_FUMBLE_ROLL: i64 = 2;
pub const FLAIL_FUMBLE_DAMAGE: i64 = 5;
pub const WHIP_TRIP_PSR: i64 = 3;
pub const WHIP_TSM_BONUS: i64 = -2;
pub const PUSH_PSR_MODIFIER: i64 = 0;
pub const PUSH_MOD: i64 = -1;
pub const PUSH_SHOULDER_MOD: i64 = 2;
pub const CLUB_MOD: i64 = -1;
pub const CLUB_CLAW_MOD: i64 = 2;
pub const CLUB_ACTUATOR_MOD: i64 = 2;

/// One physical attack option (a dict in the Python).
#[derive(Clone, Debug, PartialEq)]
pub struct PhysOption {
    pub name: String,
    pub mod_: i64,
    pub damage: Num,
    pub table: String,
    pub limb: Vec<String>,
    pub kick: bool,
    pub club: bool,
    pub weapon: bool,
    pub lance: bool,
    pub heat: i64,
    pub blade: Option<String>,
    pub flail: bool,
    pub whip: bool,
    pub push: bool,
    pub fumble: bool,
    pub tn: Option<i64>,
    /// it strikes above its target's partial cover: `mod_` takes the cover's +1 back out of the base number (`over_cover`)
    pub over_cover: bool,
    /// its target's legs are behind water for it: a hit on one is ignored (Core p.77; set as the attack is declared, `Cover::hides_legs`)
    pub legs_hidden: bool,
    /// the attack's own target when it is not the one the unit was asked about: a person's punch at a SECONDARY target (the owner,
    /// 2026-11-26; Core p.82: each arm may punch a target in its own side arc). The bots never set it.
    pub target: Option<UnitId>,
    /// CORE_BUILDINGS / HYBRID_BUILDINGS: a person's blow at the building in this hex, not at a unit (Core p.135, TW p.171)
    pub building: Option<String>,
}

impl PhysOption {
    pub fn new(name: String, mod_: i64, damage: i64, table: &str, limb: Vec<String>) -> PhysOption {
        PhysOption { name, mod_, damage: Num::I(damage), table: table.to_string(), limb, kick: false, club: false, weapon: false, lance: false, heat: 0, blade: None, flail: false, whip: false, push: false, fumble: false, tn: None, over_cover: false, legs_hidden: false, target: None, building: None }
    }
}

fn norm(name: &str) -> String {
    name.replace([' ', '-'], "").to_uppercase()
}

/// Core p.81 footnote 4: declaring a physical weapon's attack on the Punch or Kick Location Table
pub const PHYSICAL_WEAPON_TABLE_CHOICE: i64 = 4;

/// Physical Weapon Attacks Table, p.81: (TN modifier, tons per point or None = fixed, +damage, table)
type PhysicalSpec = (i64, Option<i64>, i64, &'static str);

const PHYSICAL_WEAPONS: [(&str, PhysicalSpec); 9] = [
    ("CLAW", (0, Some(7), 0, "punch")),
    ("HATCHET", (-1, Some(5), 0, "standard")),
    ("LANCE", (1, Some(5), 0, "standard")),
    ("MACE", (1, Some(4), 0, "standard")),
    ("RETRACTABLEBLADE", (-2, Some(10), 0, "standard")),
    ("SWORD", (-2, Some(10), 1, "standard")),
    ("VIBROBLADE", (-2, Some(10), 1, "standard")),
    ("FLAIL", (0, None, 9, "standard")),
    ("CHAINWHIP", (-2, None, 3, "standard")),
];

/// The row of `PHYSICAL_WEAPONS` an item belongs to, by its name (upper case, no spaces); None for anything else.
pub fn physical_weapon_row(n: &str) -> Option<usize> {
    PHYSICAL_WEAPONS.iter().position(|(frag, _)| n.contains(frag))
}

fn physical_weapon_spec(item: &crate::equipment::Equipment) -> Option<PhysicalSpec> {
    item.facts().physical.map(|row| PHYSICAL_WEAPONS[row].1)
}

fn weapon_kind(m: &Mech, slot: &Slot) -> Option<(i64, Option<i64>, i64, &'static str)> {
    match slot {
        Slot::Item(i) => physical_weapon_spec(&m.items[*i]),
        _ => None,
    }
}

/// [(probability, location)] of the Punch (1D6) or Kick (1D6: 1-3 / 4-6) Location Table, None for the standard table.
pub fn table_rolls(table: &str, side: &str, target: &Mech) -> Option<Vec<(f64, &'static str)>> {
    if target.kind_data.is_some() {
        return None; // its one table serves every attack (`structure_weight::hit_spread`)
    }
    if is_quad(&target.mech_type) {
        return match table {
            "punch" => Some((1..=6).map(|d| (1.0 / 6.0, quad_punch_location(side, d))).collect()),
            "kick" => Some(vec![(0.5, quad_kick_location(side, 1)), (0.5, quad_kick_location(side, 4))]),
            _ => None,
        };
    }
    match table {
        "punch" => Some(punch_table(side).iter().map(|l| (1.0 / 6.0, *l)).collect()),
        "kick" => {
            let k = kick_table(side);
            Some(vec![(0.5, k.0), (0.5, k.1)])
        }
        _ => None,
    }
}

fn has_part(m: &Mech, loc: &str, part: &str) -> bool {
    m.crits.get(loc).into_iter().flatten().any(|s| s.is_name(part)) || m.destroyed_slot_info.iter().any(|((l, _), i)| l == loc && i.name == part)
}

fn lost(m: &Mech, loc: &str, part: &str) -> bool {
    m.destroyed_slot_info.iter().any(|((l, _), i)| l == loc && i.name == part)
}

fn arm_aes(m: &Mech, arm: &str) -> i64 {
    if arm_aes_working(m, arm) { AES_PHYSICAL_MOD } else { 0 }
}
fn both_arms_aes(m: &Mech) -> i64 {
    if ARMS.iter().all(|a| arm_aes_working(m, a)) { AES_PHYSICAL_MOD } else { 0 }
}
fn leg_aes(m: &Mech) -> i64 {
    if leg_aes_working(m) { AES_PHYSICAL_MOD } else { 0 }
}

fn limb_fired(m: &Mech, loc: &str, fired: &HashSet<ItemId>) -> bool {
    if fired.is_empty() {
        return false;
    }
    let locs = weapon_locations(m);
    fired.iter().any(|w| locs.get(w).is_some_and(|l| l.iter().any(|x| x == loc)))
}

/// Where an adjacent target sits for this attacker's physical attacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Reach {
    pub left_arm_ok: bool,
    pub right_arm_ok: bool,
    pub kick_ok: bool,
    pub club_ok: bool,
    pub mule_ok: bool,
}

impl Reach {
    pub fn new(mech: &Mech, facing: i64, action: &ArcAction, pair: &[i64; 6]) -> Reach {
        let torso_arc = pair[(facing + action.twist).rem_euclid(6) as usize];
        let tripod = mech.mech_type == "tripod";
        let flipped = action.flip;
        let arm_ok = |arm: &str| -> bool {
            if flipped {
                false
            } else if tripod {
                torso_arc == arcs::FORWARD
            } else {
                torso_arc == arcs::FORWARD || torso_arc == if arm == "Left Arm" { arcs::LEFT } else { arcs::RIGHT }
            }
        };
        Reach {
            left_arm_ok: arm_ok("Left Arm"),
            right_arm_ok: arm_ok("Right Arm"),
            kick_ok: (if tripod { torso_arc } else { pair[facing as usize] }) == arcs::FORWARD,
            club_ok: !flipped && torso_arc == arcs::FORWARD,
            mule_ok: (mech.mech_type == "quad" || mech.mech_type == "quadvee") && pair[facing as usize] == arcs::REAR,
        }
    }
    pub fn arm_ok(&self, arm: &str) -> bool {
        if arm == "Left Arm" { self.left_arm_ok } else { self.right_arm_ok }
    }
}

fn strength(m: &Mech, per_tons: i64, plus: i64) -> i64 {
    let dmg = -((-m.mass.unwrap_or(0)).div_euclid(per_tons)) + plus;
    dmg * if m.tsm_active { 2 } else { 1 }
}

fn punch_options(m: &Mech, rel: &Reach, fired: &HashSet<ItemId>, table: Option<&str>) -> Vec<PhysOption> {
    let mut out = Vec::new();
    for arm in ARMS {
        if !m.locations.contains_key(arm) || m.locations[arm].destroyed || !rel.arm_ok(arm) {
            continue;
        }
        if lost(m, arm, "Shoulder") || limb_fired(m, arm, fired) {
            continue;
        }
        let claw = m.crits[arm].iter().any(|s| weapon_kind(m, s).is_some_and(|k| k.3 == "punch"));
        let bash = gear::shield_bash(m, arm);
        let (mut md, dmg) = if claw { (0, strength(m, 7, bash)) } else { (PUNCH_MOD, strength(m, 10, bash)) };
        let mut halves = 0;
        if !claw && (!has_part(m, arm, "Hand Actuator") || lost(m, arm, "Hand Actuator")) {
            md += 1;
        }
        for part in ["Lower Arm Actuator", "Upper Arm Actuator"] {
            if (part == "Lower Arm Actuator" && !has_part(m, arm, part)) || lost(m, arm, part) {
                md += 2;
                halves += 1;
            }
        }
        md += arm_aes(m, arm);
        out.push(PhysOption::new(format!("{} ({})", if claw { "claw" } else { "punch" }, arm), md, dmg.div_euclid(1 << halves), table.unwrap_or("punch"), vec![arm.to_string()]));
    }
    out
}

/// The arms a 'Mech may sweep with at a swarm (TW p.221): none that fired this turn or carries a physical attack weapon. With what a punch's own damage
/// and build put on the number, and the punch's damage.
pub fn free_arms(m: &Mech) -> Vec<(String, i64, i64)> {
    let fired = m.weapons_fired_this_turn.clone().map(|f| f.iter().copied().collect()).unwrap_or_default();
    let reach = Reach { left_arm_ok: true, right_arm_ok: true, kick_ok: false, club_ok: false, mule_ok: false };
    punch_options(m, &reach, &fired, None).into_iter().filter(|o| !m.crits[&o.limb[0]].iter().any(|s| weapon_kind(m, s).is_some())).map(|o| (o.limb[0].clone(), o.mod_ - PUNCH_MOD, o.damage.f() as i64)).collect()
}

const QUAD_FRONT_LEGS: [&str; 2] = ["Front Left Leg", "Front Right Leg"];
const QUAD_REAR_LEGS: [&str; 2] = ["Rear Left Leg", "Rear Right Leg"];

fn quad_kick_options(m: &Mech, rel: &Reach, fired: &HashSet<ItemId>, table: Option<&str>) -> Vec<PhysOption> {
    let (pair, what): ([&str; 2], &str) = if rel.kick_ok {
        (QUAD_FRONT_LEGS, "kick")
    } else if rel.mule_ok && !QUAD_FRONT_LEGS.iter().any(|l| m.locations[*l].destroyed) {
        (QUAD_REAR_LEGS, "mule kick")
    } else {
        return vec![];
    };
    if pair.iter().any(|l| m.locations[*l].destroyed || m.destroyed_hip_locations.contains(*l)) {
        return vec![];
    }
    let (mut md, mut halves) = (KICK_MOD + leg_aes(m), 0);
    for leg in pair {
        if lost(m, leg, "Foot Actuator") {
            md += 1;
        }
        for part in ["Lower Leg Actuator", "Upper Leg Actuator"] {
            if lost(m, leg, part) {
                md += 2;
                halves += 1;
            }
        }
    }
    let mut out = Vec::new();
    for leg in pair {
        if limb_fired(m, leg, fired) {
            continue;
        }
        let mut dmg = strength(m, 5, 0).div_euclid(1 << halves);
        if gear::talon_legs(m).iter().any(|l| l == leg) {
            dmg = gear::with_talons(dmg);
        }
        let mut o = PhysOption::new(format!("{} ({})", what, leg), md, dmg, table.unwrap_or("kick"), vec![leg.to_string()]);
        o.kick = true;
        out.push(o);
    }
    out
}

fn kick_options(m: &Mech, rel: &Reach, fired: &HashSet<ItemId>, table: Option<&str>) -> Vec<PhysOption> {
    // a Bola Narc pod in the legs: no kick the turn it hits (TO:AUE p.180)
    if m.bola_hit_turn == Some(m.turn_number) {
        return vec![];
    }
    if matches!(&m.stuck, Some(Some(_))) {
        return vec![];
    }
    if m.mech_type == "quad" || m.mech_type == "quadvee" {
        return quad_kick_options(m, rel, fired, table);
    }
    if !rel.kick_ok || !m.destroyed_hip_locations.is_empty() {
        return vec![];
    }
    let legs: Vec<&String> = m.leg_locations.iter().filter(|l| !m.locations[l.as_str()].destroyed).collect();
    if legs.len() < m.leg_locations.len() {
        return vec![];
    }
    let (mut md, mut halves) = (KICK_MOD + leg_aes(m), 0);
    for leg in &m.leg_locations {
        if lost(m, leg, "Foot Actuator") {
            md += 1;
        }
        for part in ["Lower Leg Actuator", "Upper Leg Actuator"] {
            if lost(m, leg, part) {
                md += 2;
                halves += 1;
            }
        }
    }
    let mut out = Vec::new();
    for leg in legs {
        if limb_fired(m, leg, fired) {
            continue;
        }
        let mut dmg = strength(m, 5, 0).div_euclid(1 << halves);
        if gear::talon_legs(m).iter().any(|l| l == leg) {
            dmg = gear::with_talons(dmg);
        }
        let mut o = PhysOption::new(format!("kick ({})", leg), md, dmg, table.unwrap_or("kick"), vec![leg.clone()]);
        o.kick = true;
        out.push(o);
    }
    out
}

fn weapon_options(b: &mut Battle, u: UnitId, rel: &Reach, fired: &HashSet<ItemId>, table: Option<&str>) -> Vec<PhysOption> {
    let mut out = Vec::new();
    for arm in ARMS {
        let m = &b.units[u];
        if !m.locations.contains_key(arm) || m.locations[arm].destroyed || !rel.arm_ok(arm) {
            continue;
        }
        if lost(m, arm, "Shoulder") || limb_fired(m, arm, fired) {
            continue;
        }
        let mut seen: Vec<ItemId> = Vec::new();
        // a physical weapon with any slot hit is destroyed (Core p.90: a critical hit destroys the equipment)
        let dead: HashSet<ItemId> = m.destroyed_slot_info.values().filter_map(|i| i.instance_id).collect();
        for s in &m.crits[arm] {
            if let Slot::Item(i) = s {
                if weapon_kind(m, s).is_some() && !seen.contains(i) && !dead.contains(i) {
                    seen.push(*i);
                }
            }
        }
        for slot in seen {
            let (tn_mod, per, plus, wtable) = physical_weapon_spec(&b.units[u].items[slot]).unwrap();
            let m = &b.units[u];
            let sname = m.items[slot].name.clone();
            let n = norm(&sname);
            if wtable == "punch" {
                continue;
            }
            if lost(m, arm, "Hand Actuator") && !n.contains("RETRACTABLEBLADE") {
                continue;
            }
            let mut md = tn_mod;
            for part in ["Lower Arm Actuator", "Upper Arm Actuator"] {
                if (part == "Lower Arm Actuator" && !has_part(m, arm, part)) || lost(m, arm, part) {
                    md += 2;
                }
            }
            md += arm_aes(m, arm);
            let (mut damage, mut heat, mut active) = (match per { None => plus, Some(p) => strength(m, p, plus) }, 0, false);
            if n.contains("VIBROBLADE") {
                let ded = -((-m.mass.unwrap_or(0)).div_euclid(per.unwrap())) + plus;
                let tsm = m.tsm_active;
                let r = gear::vibro_attack(b, u, slot, ded, tsm);
                damage = r.0;
                heat = r.1;
                active = r.2;
            }
            let mut o = PhysOption::new(format!("{} ({}){}", sname, arm, if active { " activated" } else { "" }), md, damage, table.unwrap_or("standard"), vec![arm.to_string()]);
            o.weapon = true;
            o.lance = n.contains("LANCE");
            o.heat = heat;
            o.blade = if active { Some(sname.clone()) } else { None };
            o.flail = n.contains("FLAIL");
            o.whip = n.contains("CHAINWHIP");
            // Core p.81 footnote 4 (code review G-B1): a hatchet, mace, retractable blade, sword or vibroblade may instead be declared on
            // the Punch or Kick Location Table at +4. Not when the levels already force a table (p.77): then no +4 and no choice.
            let option_table = ["HATCHET", "MACE", "RETRACTABLEBLADE", "SWORD", "VIBROBLADE"].iter().any(|k| n.contains(k));
            let alts: Vec<PhysOption> = if option_table && table.is_none() {
                ["punch", "kick"]
                    .iter()
                    .map(|t| {
                        let mut a = o.clone();
                        a.name = format!("{} on the {} table", o.name, t);
                        a.mod_ += PHYSICAL_WEAPON_TABLE_CHOICE;
                        a.table = t.to_string();
                        a
                    })
                    .collect()
            } else {
                Vec::new()
            };
            out.push(o);
            out.extend(alts);
        }
    }
    out
}

fn club_options(m: &Mech, rel: &Reach, fired: &HashSet<ItemId>, table: &str) -> Vec<PhysOption> {
    if !matches!(&m.club, Some(Some(_))) || !rel.club_ok || !crate::clubs::can_wield(m) {
        return vec![];
    }
    if ARMS.iter().any(|a| limb_fired(m, a, fired)) {
        return vec![];
    }
    let mut md = CLUB_MOD + CLUB_ACTUATOR_MOD * ARMS.iter().flat_map(|a| ["Upper Arm Actuator", "Lower Arm Actuator"].into_iter().map(move |p| (*a, p))).filter(|(a, p)| lost(m, a, p)).count() as i64;
    if ARMS.iter().any(|a| m.crits.get(*a).into_iter().flatten().any(|s| matches!(s, Slot::Item(i) if norm(&m.items[*i].name).contains("CLAW")))) {
        md += CLUB_CLAW_MOD;
    }
    md += both_arms_aes(m);
    let club = if let Some(Some(c)) = &m.club { c.clone() } else { unreachable!() };
    let mut o = PhysOption::new(format!("{} club", club), md, strength(m, 5, 0), table, ARMS.iter().map(|s| s.to_string()).collect());
    o.club = true;
    vec![o]
}

/// What the levels between two units allow depends on the target's build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Frame {
    Usual,
    /// three levels tall (Core p.240)
    Superheavy,
    /// in the attacker's own hex: kicks alone (TW p.147)
    OwnHex { men: bool },
    /// infantry in a hex beside it: a kick is 3 harder (TW p.144)
    Men,
    /// a VTOL in the air (TW p.198): its elevation against the level of the attacker's hex
    Airborne,
}

pub fn frame_of(target: &Mech) -> Frame {
    if target.infantry().is_some() {
        Frame::Men
    } else if target.airborne().is_some() {
        Frame::Airborne
    } else if is_superheavy(target) {
        Frame::Superheavy
    } else {
        Frame::Usual
    }
}

/// a prone 'Mech among infantry, and its one punch at a vehicle in its hex (TW p.151)
const THRASH: &str = "thrash";
const ONE_FIST: &str = "prone punch";
/// what being prone puts on that punch (TW p.117)
const PRONE_PUNCH: i64 = 2;

/// Can a physical attack span this level difference (target minus attacker)?
pub fn reachable(diff: i64, frame: Frame) -> bool {
    match frame {
        Frame::Usual | Frame::Men => diff.abs() <= 1,
        Frame::OwnHex { .. } => diff == 0,
        Frame::Superheavy => (-2..=1).contains(&diff),
        Frame::Airborne => (0..=3).contains(&diff),
    }
}

pub type Opts = IndexMap<&'static str, Vec<PhysOption>>;

fn keep(opts: Opts) -> Opts {
    opts.into_iter().filter(|(_, v)| !v.is_empty()).collect()
}

fn superheavy_options(b: &mut Battle, u: UnitId, rel: &Reach, diff: i64, target_prone: bool, fired: &HashSet<ItemId>) -> Opts {
    let plan: &[(&str, Option<&str>)] = if !target_prone {
        match diff {
            1 => &[("punch", Some("kick")), ("weapon", Some("kick")), ("club", Some("kick"))],
            -1 => &[("punch", None), ("kick", None), ("weapon", None), ("club", Some("standard"))],
            -2 => &[("kick", Some("punch")), ("weapon", Some("punch")), ("club", Some("punch"))],
            _ => &[],
        }
    } else {
        match diff {
            1 => &[("punch", None), ("weapon", None), ("club", Some("standard"))],
            -1 => &[("punch", None), ("kick", Some("standard")), ("weapon", None), ("club", Some("standard"))],
            _ => &[],
        }
    };
    keep(build_opts(b, u, rel, fired, plan))
}
/// The options of each kind in `plan` (kind, table), in that order. The punch, kick and club lists read the Mech borrowed, before
/// the weapon list is made (it takes the battle mutably), so they see it exactly as the copy they were once given did (code
/// review E2: the whole Mech was cloned on every call).
fn build_opts(b: &mut Battle, u: UnitId, rel: &Reach, fired: &HashSet<ItemId>, plan: &[(&str, Option<&str>)]) -> Opts {
    let mut made: Vec<(&'static str, Vec<PhysOption>)> = Vec::with_capacity(plan.len());
    let mut weapon_at = None;
    {
        let m = &b.units[u];
        for (i, &(k, t)) in plan.iter().enumerate() {
            let (name, v) = match k {
                "punch" => ("punch", punch_options(m, rel, fired, t)),
                "kick" => ("kick", kick_options(m, rel, fired, t)),
                "club" => ("club", club_options(m, rel, fired, t.unwrap_or("standard"))),
                _ => {
                    weapon_at = Some((i, t));
                    ("weapon", Vec::new())
                }
            };
            made.push((name, v));
        }
    }
    if let Some((i, t)) = weapon_at {
        made[i].1 = weapon_options(b, u, rel, fired, t);
    }
    made.into_iter().collect()
}
/// What the blow itself puts on the number, named: its own modifier, and the 3 more of a kick at infantry (TW p.144).
pub fn own_parts(p: &mut crate::tn_parts::Parts, target: &Mech, o: &PhysOption) {
    let men = if target.infantry().is_some() && o.limb.iter().any(|l| l.contains("Leg")) && (o.name.starts_with("kick") || o.name.starts_with("mule kick")) { crate::infantry_fire::KICK_AT_INFANTRY } else { 0 };
    if o.over_cover {
        p.retain(|x| x.0 != "partial cover");
    }
    crate::tn_parts::put(p, &format!("{}: its own modifier", o.name), o.mod_ - men + i64::from(o.over_cover));
    crate::tn_parts::put(p, "kick at infantry", men);
}

pub fn options(b: &mut Battle, u: UnitId, rel: &Reach, diff: i64, target_prone: bool, fired: &HashSet<ItemId>, frame: Frame) -> Opts {
    let mut opts = options_plain(b, u, rel, diff, target_prone, fired, frame);
    if matches!(frame, Frame::Men | Frame::OwnHex { men: true }) {
        for o in opts.get_mut("kick").into_iter().flatten() {
            o.mod_ += crate::infantry_fire::KICK_AT_INFANTRY;
        }
    }
    opts
}

fn options_plain(b: &mut Battle, u: UnitId, rel: &Reach, diff: i64, target_prone: bool, fired: &HashSet<ItemId>, frame: Frame) -> Opts {
    if !b.units[u].can_punch_kick() {
        return IndexMap::default(); // a vehicle only charges (TW p.144)
    }
    if frame == Frame::Superheavy && diff != 0 {
        return superheavy_options(b, u, rel, diff, target_prone, fired);
    }
    if let Frame::OwnHex { .. } = frame {
        return keep(build_opts(b, u, rel, fired, &[("kick", None)]));
    }
    if frame == Frame::Airborne {
        let plan: &[(&str, Option<&str>)] = match diff {
            0 => &[("kick", None), ("weapon", None), ("club", Some("standard"))],
            1 | 2 => &[("punch", None), ("weapon", None), ("club", Some("standard"))],
            3 => &[("weapon", None), ("club", Some("standard"))],
            _ => &[],
        };
        return keep(build_opts(b, u, rel, fired, plan));
    }
    let plan: &[(&str, Option<&str>)] = if target_prone {
        match diff {
            0 => &[("kick", Some("standard")), ("weapon", None), ("club", Some("standard"))],
            1 => &[("punch", None), ("weapon", None), ("club", Some("standard"))],
            _ => &[],
        }
    } else if diff == 0 {
        &[("punch", None), ("kick", None), ("weapon", None), ("club", Some("standard"))]
    } else if diff == 1 {
        &[("punch", Some("kick")), ("weapon", Some("kick")), ("club", Some("kick"))]
    } else {
        &[("kick", Some("punch")), ("weapon", Some("punch")), ("club", Some("punch"))]
    };
    let opts = build_opts(b, u, rel, fired, plan);
    let mut opts = keep(opts);
    // a Bola pod in an arm: +1 to hit with that arm's attacks (TO:AUE p.180)
    for list in opts.values_mut() {
        for o in list.iter_mut() {
            if crate::tac_munitions::weapon_modifier(b, u, &o.limb) > 0 {
                o.mod_ += 1;
            }
        }
    }
    opts
}

/// Can no blow on the Punch Location Table find a leg of this target? So for a 'Mech on two legs or three; a quad's table has its front legs (Core pp.81, 239).
/// (A unit of another kind has one table of its own for every attack.)
pub fn punch_finds_no_leg(target: &Mech) -> bool {
    target.kind_data.is_none() && !is_quad(&target.mech_type)
}

/// PARTIAL COVER AGAINST A BLOW. The base number of a physical attack holds the +1 of its target's partial cover, which next to it can only be Depth 1 water
/// or a Level 1 building it stands in. Which blows that cover does nothing against, and what it does besides the +1:
///   * `punches`: an attack whose hit location table has no leg in it, such as a punch at a 'Mech on two legs (Core p.66; for water p.77 says so again). It is
///     the TABLE that counts: a kick at a 'Mech one level lower is on the Punch Location Table too (p.77, Different Levels Table). A quad keeps its cover (p.238).
///   * `kicks`: a blow on the Kick Location Table that starts under water (p.77; quads p.238), so a kick by a 'Mech whose legs are in the water themselves. A
///     punch on that table, up at a 'Mech one level higher, starts above it and pays. (Whoever is wholly under water meets no cover at all, p.66: los.rs.)
///   * `legs`: where water does cover, a hit on a leg is ignored, but for one off the Kick Location Table (p.77).
/// Charges and deaths from above have their own numbers and no cover (pp.78, 80).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cover {
    pub punches: bool,
    pub kicks: bool,
    pub legs: bool,
}

impl Cover {
    /// `covered`: the line counts a partial cover; the two states are those of `water.rs`.
    pub fn of(covered: bool, a_water: &str, t_water: &str, target: &Mech) -> Cover {
        use crate::water::{PARTIAL, WADING};
        if !covered {
            return Cover::default();
        }
        let wet = t_water == PARTIAL;
        Cover { punches: punch_finds_no_leg(target), kicks: wet && (a_water == PARTIAL || a_water == WADING), legs: wet }
    }

    /// Does this blow go over (or under) the cover?
    fn misses(&self, o: &PhysOption) -> bool {
        self.punches && o.table == "punch" || self.kicks && o.kick && o.table == "kick"
    }

    /// Is this blow's hit on a leg ignored?
    pub fn hides_legs(&self, o: &PhysOption) -> bool {
        self.legs && o.table != "kick" && !o.over_cover
    }
}

/// The blows the target's cover does nothing against get the +1 that the base number holds for it back.
pub fn over_cover(mut opts: Opts, cover: Cover) -> Opts {
    if cover.punches || cover.kicks {
        for o in opts.values_mut().flatten().filter(|o| cover.misses(o) && !o.over_cover) {
            o.mod_ -= 1;
            o.over_cover = true;
        }
    }
    opts
}

/// The target's partial cover against the attacker's blows, from where both stand.
pub fn cover_from(b: &Battle, attacker: UnitId, target: UnitId) -> Cover {
    let (Some(a), Some(t)) = (crate::forces::hex_xy(b, attacker), crate::forces::hex_xy(b, target)) else { return Cover::default() };
    let covered = b.board.info_xy(t.0, t.1).is_some_and(|i| i.depth.unwrap_or(0) > 0 || i.interior)
        && crate::los::trace_los_path(a, t, &b.board, crate::attack_resolution::standing(), stands_as(&b.units[target])).is_ok_and(|l| l.steps.last().is_some_and(|s| s.partial_cover > 0));
    Cover::of(covered, crate::water::state(b, attacker), crate::water::state(b, target), &b.units[target])
}

/// opts without the attack kinds the water rules out; allowed None = no restriction.
pub fn water_filter(opts: Opts, allowed: Option<&[&str]>) -> Opts {
    match allowed {
        None => opts,
        Some(a) => opts.into_iter().filter(|(k, _)| a.contains(k)).collect(),
    }
}

/// attack_options for an attacker standing on a_hex facing a_facing against a target on t_hex.
#[allow(clippy::too_many_arguments)]
pub fn options_at(b: &mut Battle, u: UnitId, a_hex: (i64, i64), a_facing: i64, a_level: i64, t_hex: (i64, i64), t_level: i64, target_prone: bool, fired: &HashSet<ItemId>, action: &ArcAction, frame: Frame) -> Opts {
    if crate::los::hex_distance(a_hex, t_hex) != i64::from(!matches!(frame, Frame::OwnHex { .. })) {
        return IndexMap::default();
    }
    let diff = t_level - a_level;
    if !reachable(diff, frame) {
        return IndexMap::default();
    }
    let pair = arcs::arcs_between(a_hex, t_hex);
    let rel = Reach::new(&b.units[u], a_facing, action, &pair);
    options(b, u, &rel, diff, target_prone, fired, frame)
}

/// p.76: Piloting + AMM + TMM + terrain + prone / immobile target; torso-cockpit sensor hits, a tripod's pilot.
pub fn base_tn(attacker: &Mech, amm: i64, target_tmm: i64, los_modifier: i64, target_prone_modifier: i64) -> i64 {
    let skill = attacker.proto().map_or(attacker.piloting, |d| crate::proto::FRENZY_TN + d.crossed(crate::proto::HEAD));
    skill + amm + target_tmm + los_modifier + target_prone_modifier + crate::advanced_weapons::own_attack_modifier(attacker, true) + torso_cockpit_sensor_penalty(attacker) + physical_attacker_modifier(attacker)
}

/// Weapons that may not fire if `limbs` make physical attacks this turn.
pub fn limb_weapon_ids(mech: &Mech, limbs: &[String]) -> HashSet<ItemId> {
    weapon_locations(mech).into_iter().filter(|(_, where_)| where_.iter().any(|l| limbs.contains(l))).map(|(w, _)| w).collect()
}

/// The push the attacker could make (p.83), as an option, or None when the rules forbid it. `value` is what the displacement does to the target (0 on
/// ordinary ground, where only the target's Piloting roll follows): the option's damage, which a bot weighs; it never decides whether a push is allowed.
#[allow(clippy::too_many_arguments)]
pub fn push_option(b: &mut Battle, attacker: UnitId, a_xy: (i64, i64), a_facing: i64, a_level: i64, target: UnitId, t_label: &str, t_level: i64, fired: &HashSet<ItemId>, value: &mut dyn FnMut(&mut Battle, &str, i64) -> f64) -> Option<PhysOption> {
    let t = &b.units[target];
    if t.prone || t.kind_data.is_some() || !b.units[attacker].can_punch_kick() || t_level != a_level || t.charging.is_some() || t.dfa.is_some() {
        return None;
    }
    // p.83: the target of only one charge, DFA or push a turn
    if b.pushed_this_phase.contains(&target) || crate::movement_attacks::already_charged_or_dfad(b, target) {
        return None;
    }
    let t_xy = crate::hex_geometry::parse_hex_label(t_label).unwrap();
    if crate::los::hex_distance(a_xy, t_xy) != 1 || crate::combat::direction_facing(a_xy, t_xy).unwrap() != a_facing {
        return None;
    }
    let a = &b.units[attacker];
    if ARMS.iter().any(|arm| !a.locations.contains_key(*arm) || a.locations[*arm].destroyed) {
        return None;
    }
    if !fired.is_empty() && ARMS.iter().any(|arm| limb_fired(a, arm, fired)) {
        return None;
    }
    let v = value(b, t_label, a_facing);
    let a = &b.units[attacker];
    let md = PUSH_MOD + PUSH_SHOULDER_MOD * ARMS.iter().filter(|arm| lost(a, arm, "Shoulder")).count() as i64 + both_arms_aes(a);
    let mut o = PhysOption::new("push".into(), md, 0, "displacement", ARMS.iter().map(|s| s.to_string()).collect());
    o.damage = Num::F(v);
    o.push = true;
    Some(o)
}

// =============================================================================================================
// The Physical Attack Phase
// =============================================================================================================
use crate::attack_resolution::SideReport;
use crate::charge::{self, Triggers};
use crate::damage_resolution::apply_damage;
use crate::hex_geometry;
use crate::movement_attacks as ma;

/// What the Physical Attack Phase asks of a bot (stages 7-8; Stage 6 reads decisions.json).
pub trait PhysicalBot {
    /// A person's shield question (p.195): `Some(arm)` raises it, `Some(None)`... see `PlayCtl`. Default: no opinion (bots follow STUB_RAISE_SHIELD).
    fn raise_shield(&mut self, _b: &mut Battle, _u: UnitId, _arms: &[String], _phase: &str) -> Option<Option<String>> {
        None
    }
    /// The one enemy a unit attacks (None: nobody to hit).
    fn target_of(&mut self, b: &mut Battle, attacker: UnitId) -> Option<UnitId>;
    /// bots.choose_physical: (base TN, picked options, arc action) or None.
    fn choose_physical(&mut self, b: &mut Battle, attacker: UnitId, target: UnitId) -> Option<(i64, Vec<PhysOption>, crate::mech_state::ArcAction)>;
    /// Nobody to hit: a person's blows at a building beside the unit (`building_options`). Default: none (no bot sets out to bring one down).
    fn strike_building(&mut self, _b: &mut Battle, _attacker: UnitId) -> Vec<PhysOption> {
        Vec::new()
    }
    /// See `BotSet::choose_sweep`.
    fn choose_sweep(&mut self, b: &mut Battle, u: UnitId, arms: &[crate::anti_mech::Sweep]) -> Vec<String> {
        crate::anti_mech::stub_brush(b, u, arms)
    }
    /// A unit whose attack is declared before the others' (a meddle in the physical phase names one). Default: none.
    fn declare_first(&self, _b: &Battle) -> Option<UnitId> {
        None
    }
    /// One physical attack has been resolved: a step of the replay record (REC layer). Default: nothing.
    fn step_done(&mut self, _b: &mut Battle, _label: &str) {}
}

/// Blows at a building hit by themselves (Core p.135, TW p.171): no roll, and none that goes wrong.
fn declare_blows(b: &mut Battle, attacker: UnitId, picks: Vec<PhysOption>, blows: &mut Vec<(UnitId, PhysOption)>) {
    for o in picks {
        let Some(bl) = o.building.as_deref().and_then(|l| crate::buildings::at(&b.board, l)) else { continue };
        if let Some(blade) = o.blade.clone().filter(|_| o.heat != 0) {
            crate::stubs::stub_vibroblade(b, &name_of(b, attacker), &blade, true);
        }
        let line = format!("  [Physical] {} -> the {} in {}: {} hits by itself ({} dmg; Core p.135).", name_of(b, attacker), bl.text(), o.building.as_deref().unwrap(), o.name, o.damage.py_str());
        b.log(line);
        blows.push((attacker, o));
    }
}

/// What the unit could do to each building beside it: (its hex, the attacks by kind). A kick meets the levels the feet stand on, an arm or what it holds those
/// or the level above; a unit on the ground, and one that only charges, does none. Never the building it is in itself: nobody but infantry attacks into its
/// own hex (the owner, 2026-12-23).
pub fn building_options(b: &mut Battle, u: UnitId) -> Vec<(String, Opts)> {
    let Some(here) = b.units[u].hex.clone().filter(|_| b.board.interiors) else { return Vec::new() };
    if is_immobile(&b.units[u]) || b.is_destroyed(u) || b.units[u].prone || !b.units[u].can_punch_kick() || crate::water::state(b, u) == "submerged" {
        return Vec::new();
    }
    let (a_xy, level) = (hex_geometry::parse_hex_label(&here).unwrap(), b.level_at(u, &here));
    let facing = hex_geometry::compass_to_facing(&b.units[u].facing).unwrap();
    let fired: HashSet<ItemId> = b.units[u].weapons_fired_this_turn.clone().map(|s| s.into_iter().collect()).unwrap_or_default();
    let act = arcs::current_action(&b.units[u]);
    let held = gear::raised_blocks(&b.units[u]);
    let mut out = Vec::new();
    for dir in 0..6 {
        let Some(l) = ma::neighbour(hex_geometry::ground_label(&here), dir) else { continue };
        let (Some(bl), Some(foot)) = (crate::buildings::at(&b.board, &l), b.board.hexes.get(&l).and_then(|h| h.ground_level)) else { continue };
        let meets = |at: i64| foot <= at && at < foot + bl.levels;
        let (feet, arms) = (meets(level), meets(level) || meets(level + 1));
        if !arms {
            continue;
        }
        let t_xy = hex_geometry::parse_hex_label(&l).unwrap();
        let mut opts = options_at(b, u, a_xy, facing, level, t_xy, level, false, &fired, &act, Frame::Usual);
        opts.retain(|k, v| {
            v.retain(|o| !o.limb.iter().any(|x| held.contains(x)));
            (*k != "kick" || feet) && *k != "push" && !v.is_empty()
        });
        for o in opts.values_mut().flatten() {
            o.building = Some(l.clone());
        }
        if !opts.is_empty() {
            out.push((l, opts));
        }
    }
    out
}

fn name_of(b: &Battle, u: UnitId) -> String {
    b.units[u].side_name.clone().unwrap_or_default()
}

fn add_trigger(t: &mut Triggers, who: &str, why: &str, m: i64) {
    t.entry(who.to_string()).or_default().push((why.to_string(), m));
}

/// Successful pushes (p.83): the target moves one hex straight on, the pusher into its hex, then the target makes a PSR.
fn hp_of(b: &Battle, u: UnitId) -> f64 {
    match crate::attack_resolution::total_hp(&b.units[u]) {
        Num::I(i) => i as f64,
        Num::F(f) => f,
    }
}

/// The Lab's per-weapon statistics for a physical attack, as the ranged attacks keep theirs (attack_resolution run_ranged_phase:
/// attacks, hits, damage dealt, turns used, kills): bug 24a, the owner 2026-11-22: "Physical attack damage should be recorded in the
/// \"Per weapon\" stats in results." Read only: nothing here touches the dice or the rules. `before`: the target's (HP, destroyed)
/// before the attack's damage (None: no damage of its own, a push).
fn tally_physical(b: &mut Battle, attacker: UnitId, target: UnitId, what: &str, hit: bool, before: Option<(f64, bool)>) {
    b.tally.fit(b.units.len());
    let turn_now = b.units[attacker].turn_number;
    let (dealt, killed) = before.map_or((0.0, false), |(hp0, dead0)| ((hp0 - hp_of(b, target)).max(0.0), !dead0 && b.is_destroyed(target)));
    let ws = b.tally.weapons[attacker].entry(what.to_string()).or_insert([0.0; 5]);
    ws[0] += 1.0;
    if hit {
        ws[1] += 1.0;
    }
    ws[2] += dealt;
    if ws[4] != turn_now as f64 {
        ws[3] += 1.0;
        ws[4] = turn_now as f64;
    }
    if killed {
        b.tally.kills[attacker] += 1;
    }
}

pub fn resolve_pushes(b: &mut Battle, pushes: &[(UnitId, UnitId)], triggers: &mut Triggers) {
    // Two 'Mechs that push each other and both succeed: neither moves, but both still make the PSR (p.83). Only such a
    // pair cancels; any other push is resolved as usual.
    let mutual = |a: UnitId, t: UnitId| pushes.contains(&(t, a));
    // where each 'Mech stood when the pushes were made (pushes are the first displacements of the phase, p.76)
    let stood: Vec<(Option<String>, Option<String>)> = pushes.iter().map(|&(a, t)| (b.units[a].hex.clone(), b.units[t].hex.clone())).collect();
    for (i, &(attacker, target)) in pushes.iter().enumerate() {
        let (an, tn) = (name_of(b, attacker), name_of(b, target));
        if mutual(attacker, target) {
            b.log(format!("    {} and {} push each other and both succeed - neither moves; {} must make a PSR (p.83).", an, tn, tn));
            add_trigger(triggers, &tn, "pushed", PUSH_PSR_MODIFIER);
            continue;
        }
        // an earlier push already moved one of them: this one moves nobody, the target still makes its PSR (p.76)
        if b.units[attacker].hex != stood[i].0 || b.units[target].hex != stood[i].1 {
            b.log(format!("    {}'s push on {}: one of them was already displaced this phase - no displacement from this push (p.76).", an, tn));
            if !b.is_destroyed(target) {
                add_trigger(triggers, &tn, "pushed", PUSH_PSR_MODIFIER);
            }
            continue;
        }
        let direction = hex_geometry::compass_to_facing(&b.units[attacker].facing).unwrap();
        let here = b.units[target].hex.clone().unwrap();
        let (kind, label, drop) = ma::displacement_of(b, target, &here, direction);
        if kind == "off" {
            b.units[target].destroyed = true;
            b.units[target].cause_of_death = Some("Pushed off the battlefield".into());
            b.log(format!("    {} is pushed off the battlefield - destroyed (p.83).", tn));
            b.units[attacker].hex = b.units[target].hex.clone();
            continue;
        }
        if kind == "blocked" {
            b.log("    The push into a hex 3+ levels up is prohibited - nobody moves (p.83).");
            add_trigger(triggers, &tn, "pushed", PUSH_PSR_MODIFIER);
            continue;
        }
        let mut label = label.unwrap();
        let old = here;
        let mut fell_here = false;
        if crate::domino::occupant(b, &label, &[attacker, target]).is_some() {
            fell_here = crate::domino::displace_into_occupied(b, target, &label, direction, drop, "pushed");
            label = b.units[target].hex.clone().unwrap();
        } else {
            b.units[target].hex = Some(label.clone());
        }
        b.log(format!("    {} is pushed {} -> {}; {} follows into {}.", tn, old, label, an, old));
        let attacker_fell = crate::domino::advance_into(b, attacker, &old, direction, "following its push");
        if !fell_here {
            crate::hazards::enter_hex(b, target, &label, false, Some(&format!("pushed into {}", label)), true);
        }
        if !attacker_fell {
            let ah = b.units[attacker].hex.clone().unwrap();
            crate::hazards::enter_hex(b, attacker, &ah, false, Some(&format!("followed into {}", ah)), true);
        }
        if fell_here {
        } else if drop >= 2 {
            b.log(format!("    {} is pushed {} levels down - automatic fall (p.83).", tn, drop));
            crate::piloting_rolls::resolve_fall(b, target, "pushed down", drop, None);
        } else {
            add_trigger(triggers, &tn, "pushed", PUSH_PSR_MODIFIER);
        }
    }
}

/// A chain whip's bonus trip attack after a leg hit (TO:AUE p.101).
fn whip_trip(b: &mut Battle, attacker: UnitId, target: UnitId, o: &PhysOption, triggers: &mut Triggers) {
    let tn = o.tn.unwrap() + if b.units[attacker].tsm_active && !b.units[target].tsm_active { WHIP_TSM_BONUS } else { 0 };
    let roll = b.roll_2d6();
    let tname = name_of(b, target);
    let text = if roll >= tn { format!("the leg is caught: {} makes a PSR at +3", tname) } else { "miss".to_string() };
    b.log(format!("    Chain whip bonus trip attack: needs {}, rolled {} -> {} (TO:AUE p.101).", tn, roll, text));
    if roll >= tn {
        add_trigger(triggers, &tname, "tripped by a chain whip", WHIP_TRIP_PSR);
    }
}

/// Every unit declares and rolls, then the damage lands, then charges' and DFAs' damage, then every displacement (pushes,
/// charges, DFAs; Core p.76), then PSRs and consciousness checks (p.83). `reports` parallel to `order`.
pub fn run_physical_units(b: &mut Battle, order: &[UnitId], reports: &mut [SideReport], bot: &mut dyn PhysicalBot) {
    let idx = |u: UnitId| order.iter().position(|x| *x == u);
    for &m in order {
        let fired: crate::fasthash::IndexSet<ItemId> = match idx(m) {
            Some(i) => reports[i].fired.iter().copied().collect(),
            None => Default::default(),
        };
        b.units[m].weapons_fired_this_turn = Some(fired);
        crate::piloting_rolls::snapshot_pre_attack_phase(&mut b.units[m]);
        crate::grapple::maintain(b, m);
        if !b.is_destroyed(m) {
            gear::declare_raise(b, m, "Physical", &mut |b, u, a| bot.raise_shield(b, u, a, "Physical"));
        }
    }
    b.pushed_this_phase.clear();
    let mut declared: Vec<(UnitId, UnitId, PhysOption, bool, String)> = Vec::new();
    let mut charges: Vec<(UnitId, UnitId)> = Vec::new();
    let mechs = crate::hex_share::mechs_only(b);
    let mut sweeps: Vec<(UnitId, Vec<crate::anti_mech::Sweep>)> = Vec::new();
    let mut dfas: Vec<(UnitId, UnitId, bool)> = Vec::new();
    let mut blows: Vec<(UnitId, PhysOption)> = Vec::new();
    // SIMULTANEOUS ATTACKS (house rule, the owner 2026-12-21): each side declares its whole list in a row; what is declared counts in the
    // alternating order (`rank`), so the resolution, the log and the page's declaration steps read as if the sides had taken turns
    let simultaneous = b.cfg.has("SIMULTANEOUS_ATTACKS") && b.cfg.b("SIMULTANEOUS_ATTACKS");
    let alternating = crate::attack_resolution::first_of(order, bot.declare_first(b));
    let rank: crate::fasthash::IndexMap<UnitId, usize> = alternating.iter().enumerate().map(|(i, u)| (*u, i)).collect();
    let asked = if simultaneous { crate::attack_resolution::team_blocks(b, &alternating) } else { alternating };
    let feed_from = b.decl_feed.as_ref().map_or(0, |f| f.len());
    for attacker in asked {
        let ev0 = b.log.ev.list.len();
        // a swarmed 'Mech may sweep at the infantry instead (TW p.221): resolved once every attack is declared
        let arms = if mechs { Vec::new() } else { crate::anti_mech::sweeps(b, attacker) };
        if !arms.is_empty() {
            let with = bot.choose_sweep(b, attacker, &arms);
            let with: Vec<_> = arms.into_iter().filter(|a| with.contains(&a.arm)).collect();
            if !with.is_empty() {
                sweeps.push((attacker, with));
                continue;
            }
        }
        let Some(target) = bot.target_of(b, attacker) else {
            if b.board.interiors {
                let picks = bot.strike_building(b, attacker);
                if let Some(i) = idx(attacker) {
                    reports[i].weapon_heat += picks.iter().map(|o| o.heat).sum::<i64>();
                }
                declare_blows(b, attacker, picks, &mut blows);
            }
            continue;
        };
        if b.units[attacker].charging.is_some() {
            match charge::declare(b, attacker, target) {
                charge::Declared::Cancelled => {}
                charge::Declared::Miss => continue,
                charge::Declared::Going(_, hit) => {
                    if hit {
                        charges.push((attacker, target));
                    }
                    continue;
                }
            }
        }
        if b.units[attacker].dfa.is_some() {
            match crate::dfa::declare(b, attacker, target) {
                crate::dfa::Declared::Cancelled => {}
                crate::dfa::Declared::Going(_, hit) => {
                    dfas.push((attacker, target, hit));
                    continue;
                }
            }
        }
        if b.units[target].dfa.is_some() && !b.is_destroyed(target) {
            continue;
        }
        let Some((base, picks, action)) = bot.choose_physical(b, attacker, target) else { continue };
        let (at_walls, picks): (Vec<PhysOption>, Vec<PhysOption>) = picks.into_iter().partition(|o| o.building.is_some());
        if !at_walls.is_empty() {
            if let Some(i) = idx(attacker) {
                reports[i].weapon_heat += at_walls.iter().map(|o| o.heat).sum::<i64>();
            }
            declare_blows(b, attacker, at_walls, &mut blows);
            if picks.is_empty() {
                continue;
            }
        }
        if Some(&action) != Some(&arcs::current_action(&b.units[attacker])) {
            arcs::declare(&mut b.units[attacker], action.clone());
            let line = format!("  [Physical] {} {} to reach {}.", name_of(b, attacker), arcs::describe(&b.units[attacker], &action), name_of(b, target));
            b.log(line);
        }
        let a_hex = hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
        let t_hex = hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap();
        let tf = hex_geometry::compass_to_facing(&b.units[target].facing).unwrap();
        let mut side = crate::attack_resolution::attack_side_on(b, target, a_hex, t_hex, tf, crate::attack_resolution::standing(), crate::attack_resolution::standing()).to_string();
        if crate::hex_share::together(b, attacker, target) {
            side = crate::hex_share::random_side(b, target).to_string();
            b.log(format!("  [Physical] {} and {} share a hex: the blow falls on a random side, the {} (TW p.147).", name_of(b, attacker), name_of(b, target), side));
        }
        if let Some(o) = picks.iter().find(|o| o.push) {
            b.pushed_this_phase.push(o.target.unwrap_or(target));
        }
        for mut o in picks {
            // an attack at another target than the one asked about (a person's secondary punch): its own base number and side
            let target = o.target.unwrap_or(target);
            let (base, side) = if Some(target) == o.target {
                let t_hex = hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap();
                let tf = hex_geometry::compass_to_facing(&b.units[target].facing).unwrap();
                let side = if t_hex == a_hex { crate::hex_share::random_side(b, target) } else { crate::attack_resolution::attack_side_on(b, target, a_hex, t_hex, tf, crate::attack_resolution::standing(), crate::attack_resolution::standing()) };
                (base_tn_for(b, attacker, target), side.to_string())
            } else {
                (base, side.clone())
            };
            let (an, tname) = (name_of(b, attacker), name_of(b, target));
            if o.heat != 0 {
                let blade = o.blade.clone().unwrap();
                crate::stubs::stub_vibroblade(b, &an, &blade, true);
                if let Some(i) = idx(attacker) {
                    reports[i].weapon_heat += o.heat;
                }
                b.log(format!("  [Physical] {} activates its {}: +{} heat (p.196).", an, blade, o.heat));
            }
            let tn = base + o.mod_;
            o.legs_hidden = crate::water::state(b, target) == crate::water::PARTIAL && cover_from(b, attacker, target).hides_legs(&o);
            let roll = b.roll_2d6();
            let mut hit = roll >= tn;
            if o.flail && roll == FLAIL_FUMBLE_ROLL {
                hit = false;
                o.fumble = true;
            }
            // the number in its named items, G.A.T.O.R. order (the owner, 2026-12-10)
            let tn_text = {
                use crate::tn_parts as tp;
                let mut p = base_parts_for(b, attacker, target);
                own_parts(&mut p, &b.units[target], &o);
                tp::text(&tp::close(p, tn, "other"))
            };
            b.log(format!(
                "  [Physical] {} -> {}: {} needs {} ({}), rolled {} -> {} ({} dmg, {} side){}",
                an,
                tname,
                o.name,
                tn,
                tn_text,
                roll,
                if hit { "HIT" } else { "miss" },
                o.damage.py_str(),
                side,
                if o.fumble { " - the flail swings back into its wielder (TO:AUE p.101)" } else { "" }
            ));
            o.tn = Some(tn);
            if b.ev("PHYS_PUSH").live() {
                let kind = if o.push { "PHYS_PUSH" } else if o.kick { "PHYS_KICK" } else if o.club || o.weapon { "PHYS_CLUB" } else { "PHYS_PUNCH" };
                let dmg = match o.damage { Num::I(i) => i as f64, Num::F(f) => f };
                let mut e = b.ev(kind).unit(attacker).other(target).tn(tn).roll(roll).ok(hit).dmg(dmg).what(&o.name);
                if let Some(l) = o.limb.first() {
                    e = e.loc(l);
                }
                e.emit(b);
            }
            declared.push((attacker, target, o, hit, side));
        }
        // the attack as it is declared, for the page (history::decl_item; a unit that makes none is not shown in this phase)
        if b.decl_feed.is_some() {
            let mut on: Vec<UnitId> = Vec::new();
            for d in declared.iter().filter(|d| d.0 == attacker) {
                if !on.contains(&d.1) {
                    on.push(d.1);
                }
            }
            if !on.is_empty() {
                let it = crate::history::decl_item(b, "phys", attacker, &on, true, ev0);
                b.decl_feed.as_mut().unwrap().push(it);
            }
        }
    }
    let mut triggers: Triggers = crate::fasthash::IndexMap::default();
    let mut pushes: Vec<(UnitId, UnitId)> = Vec::new();
    if simultaneous {
        let r = |u: &UnitId| rank.get(u).copied().unwrap_or(usize::MAX);
        declared.sort_by_key(|d| r(&d.0));
        charges.sort_by_key(|c| r(&c.0));
        dfas.sort_by_key(|d| r(&d.0));
        crate::attack_resolution::sort_decl_feed(b, feed_from, &rank);
    }
    for (attacker, target, o, hit, side) in declared {
        if o.push {
            if hit {
                pushes.push((attacker, target));
            }
            tally_physical(b, attacker, target, &o.name, hit, None);
            continue;
        }
        let (an, tname) = (name_of(b, attacker), name_of(b, target));
        let before = (hp_of(b, target), b.is_destroyed(target));
        if hit && o.name == crate::proto::FRENZY && b.units[target].infantry().is_none() {
            crate::proto::discharge(b, attacker, target);
        }
        if b.log.ev.on {
            b.event_actor(Some((attacker, o.name.clone())));
        }
        if hit && b.units[target].infantry().is_some() {
            let mut dmg = o.damage.f() as i64;
            if o.name == crate::proto::FRENZY {
                dmg += crate::proto::discharge(b, attacker, target);
            }
            b.log(format!("    {} hits {} for {}.", o.name, tname, dmg));
            crate::infantry_fire::new_attack(b, target);
            if (o.name == crate::proto::FRENZY || o.name == THRASH) && b.units[target].is_platoon() {
                crate::infantry_fire::frenzied(b, target, dmg, &o.name);
            } else if o.name == THRASH && b.units[target].is_suits() {
                for g in crate::movement_attacks::groupings(dmg) {
                    if !b.is_destroyed(target) {
                        crate::infantry_fire::struck(b, target, g, DamageType::Physical, "", false);
                    }
                }
            } else {
                crate::infantry_fire::struck(b, target, dmg, DamageType::Physical, "", false);
            }
            if o.club {
                crate::clubs::used(b, attacker);
            }
        } else if hit && b.units[target].proto().is_some() {
            // its own table, near misses included (TW p.187)
            let dmg = o.damage.f() as i64;
            b.log(format!("    {} hits {} for {}.", o.name, tname, dmg));
            crate::infantry_fire::new_attack(b, target);
            crate::proto::strike(b, target, dmg, DamageType::Physical, "", false);
            if o.club {
                crate::clubs::used(b, attacker);
            }
        } else if hit && b.units[target].vehicle().is_some() {
            // one hit location table for every attack on a vehicle, its critical and motive rolls included (TW pp.145, 193)
            let dmg = o.damage.f() as i64;
            b.log(format!("    {} hits {} for {}.", o.name, tname, dmg));
            let had = b.units[target].locations.clone();
            let loc = crate::vehicle_crits::strike(b, target, dmg, DamageType::Physical, &side, "", Default::default());
            let (was, now) = (&had[&loc], &b.units[target].locations[&loc]);
            if o.lance && now.armor < was.armor && now.structure == was.structure && !b.is_destroyed(target) {
                gear::lance_ap_check(b, target, &loc, gear::LANCE_AP_TN, &o.name);
            }
            if o.club {
                crate::clubs::used(b, attacker);
            }
            if b.units[target].vehicle().is_some_and(|v| v.motive.rotor()) && !b.is_destroyed(target) {
                b.log(format!("    {}'s rotor is destroyed by the blow, and {} with it (TW pp.197-198).", tname, tname));
                crate::vehicle_crits::wreck(b, target, "Rotor Destroyed");
            }
        } else if hit {
            // CORE_BUILDINGS: half inside a building, a 'Mech's legs are the building's to lose: an attack on the Kick Location Table strikes it, whatever
            // the roll (Core p.136), and so does any other that lands on a leg (p.66)
            let half = crate::buildings::half_inside(b, target);
            let loc = if half && o.table == "kick" { None } else { Some(location(b, &o.table, &side, target)).filter(|l| !(half && b.units[target].leg_locations.contains(l))) };
            let Some(loc) = loc else {
                b.log(format!("    {} strikes the building around {}'s legs (p.136).", o.name, tname));
                let hurt = match o.damage { Num::I(i) => i, Num::F(f) => f as i64 };
                let at = b.units[target].hex.clone().unwrap_or_default();
                crate::buildings::strike(b, attacker, &at, hurt);
                b.event_actor(None);
                tally_physical(b, attacker, target, &o.name, hit, Some(before));
                continue;
            };
            // behind Depth 1 water the hit is ignored: no damage, and nothing that a hit brings with it (Core p.77)
            if o.legs_hidden && b.units[target].leg_locations.contains(&loc) {
                b.log(format!("    {} comes down on {}'s {}, which the water covers: the hit is ignored (p.77).", o.name, tname, loc));
                if o.club {
                    crate::clubs::used(b, attacker);
                }
                b.event_actor(None);
                tally_physical(b, attacker, target, &o.name, hit, Some(before));
                continue;
            }
            let dmg0 = match o.damage {
                Num::I(i) => i,
                Num::F(f) => f as i64,
            };
            let dmg = crate::water::physical_damage(b, target, &loc, dmg0);
            b.log(format!("    {} hits {}'s {} for {}{}.", o.name, tname, loc, dmg, if dmg != dmg0 { " (halved: under water, p.77)" } else { "" }));
            let dmg = crate::anti_mech::share_hit(b, target, &loc, side.starts_with("rear"), dmg, DamageType::Physical);
            let (dmg, spiked) = gear::spike_reduce(b, target, &loc, dmg, &o.name);
            let dmg = gear::shield_absorb(b, target, &loc, dmg, &side);
            if loc == "Head" && head_hit_hurts_pilot(&b.units[target]) {
                pilot_hit(&mut b.units[target], 1, true);
                b.pilot_hit_ev(target, "head hit");
            }
            let before = gear::snapshot(&b.units[target], &loc);
            apply_damage(b, target, &loc, Num::I(dmg), if side == "rear" { "rear_armor" } else { "armor" }, DamageType::Physical);
            if o.lance && gear::armor_only(&b.units[target], &loc, before) {
                gear::lance_ap_check(b, target, &loc, gear::LANCE_AP_TN, &o.name);
            }
            if o.name.starts_with("punch (") && !o.push && o.limb.len() == 1 {
                gear::blade_punch(b, attacker, &o.limb[0].clone(), target, &loc);
            }
            if spiked && !(o.club || o.weapon) {
                let l: Vec<&str> = o.limb.iter().map(|s| s.as_str()).collect();
                gear::spike_retaliation(b, attacker, &l);
            }
            if o.kick {
                add_trigger(&mut triggers, &tname, "kicked", 0);
            }
            if o.club {
                add_trigger(&mut triggers, &tname, "hit by a club", 0);
                crate::clubs::used(b, attacker);
            }
            if o.whip && b.units[target].leg_locations.contains(&loc) && !b.units[target].locations[&loc].destroyed {
                whip_trip(b, attacker, target, &o, &mut triggers);
            }
            // an arm hit that leaves the arm standing: a bonus attack to entangle it (TO:AUE p.101)
            if o.whip && matches!(loc.as_str(), "Left Arm" | "Right Arm") && !b.units[target].locations[&loc].destroyed && !o.limb.is_empty() {
                let tn = o.tn.unwrap() + if b.units[attacker].tsm_active && !b.units[target].tsm_active { WHIP_TSM_BONUS } else { 0 };
                crate::grapple::try_grapple(b, attacker, target, &o.limb[0], &loc, tn);
            }
        } else if o.kick {
            add_trigger(&mut triggers, &an, "missed a kick", 0);
        } else if o.fumble {
            let roll = b.roll_2d6();
            let loc = resolve_hit_location(b, attacker, roll, "front");
            b.log(format!("    The flail hits {}'s own {} for {} (TO:AUE p.101).", an, loc, FLAIL_FUMBLE_DAMAGE));
            apply_damage(b, attacker, &loc, Num::I(FLAIL_FUMBLE_DAMAGE), "armor", DamageType::Physical);
            add_trigger(&mut triggers, &an, "hit itself with a flail", 0);
        }
        b.event_actor(None);
        if o.name == THRASH {
            after_thrash(b, attacker);
        }
        tally_physical(b, attacker, target, &o.name, hit, Some(before));
        if b.log.ev.on {
            b.step_info = Some(serde_json::json!({"k": "phys", "unit": attacker, "target": target}));
            bot.step_done(b, &format!("{} {} {}", an, o.name, tname));
        }
    }
    for (attacker, o) in blows {
        crate::buildings::strike(b, attacker, o.building.as_deref().unwrap(), o.damage.f() as i64);
        if o.club {
            crate::clubs::used(b, attacker);
        }
    }
    for (u, arms) in sweeps {
        crate::anti_mech::sweep(b, u, &arms);
    }
    // Core p.76: every physical attack is made before anyone is displaced - all charge and DFA damage lands from where
    // the 'Mechs stood, then the displacements: pushes, charges, DFAs (each skips a 'Mech an earlier one already moved).
    let charge_hits: Vec<charge::ChargeHit> = charges
        .into_iter()
        .map(|(attacker, target)| {
            let before = (hp_of(b, target), b.is_destroyed(target));
            let h = charge::resolve_damage(b, attacker, target);
            let dealt = before.0 - hp_of(b, target);
            tally_physical(b, attacker, target, "Charge", dealt > 0.0, Some(before));
            h
        })
        .collect();
    let dfa_hits: Vec<crate::dfa::DfaHit> = dfas
        .into_iter()
        .map(|(attacker, target, hit)| {
            let before = (hp_of(b, target), b.is_destroyed(target));
            let h = crate::dfa::resolve_damage(b, attacker, target, hit);
            tally_physical(b, attacker, target, "Death from above", hit, Some(before));
            h
        })
        .collect();
    resolve_pushes(b, &pushes, &mut triggers);
    for h in &charge_hits {
        for (name, extra) in charge::resolve_displacement(b, h) {
            triggers.entry(name).or_default().extend(extra);
        }
    }
    for h in &dfa_hits {
        for (name, extra) in crate::dfa::resolve_displacement(b, h) {
            triggers.entry(name).or_default().extend(extra);
        }
    }
    for &m in order {
        gear::lower(&mut b.units[m]);
    }
    for &m in order {
        let n = name_of(b, m);
        let extra = ma::end_of_movement_triggers(b, m);
        triggers.entry(n).or_default().extend(extra);
    }
    for &m in order {
        let n = name_of(b, m);
        let forced: Vec<(String, i64)> = triggers.get(&n).cloned().unwrap_or_default();
        b.with_piloting(m, |b| crate::piloting_rolls::resolve_attack_phase_psr(b, m, &forced));
        crate::piloting_rolls::resolve_consciousness_checks(b, m, "Physical Attack Phase");
    }
    // the phase is over: next turn's movement scoring may weigh pushes on these 'Mechs again
    b.pushed_this_phase.clear();
}

// =============================================================================================================
// Planning (the bot's side of physical attacks): Worth, plans, the Planner, choose_attack
// =============================================================================================================
use crate::fasthash::HashMap;

use crate::structure_weight as sw;

/// How much a point of physical damage on each hit table counts against `target` (the table's own armor exposure times
/// the structure bonus). relative=True divides out the standard-table exposure for that side.
pub struct Worth {
    pub target: UnitId,
    pub relative: bool,
    front: f64,
    memo: HashMap<(String, String, u64), f64>,
}

impl Worth {
    pub fn new(b: &Battle, target: UnitId, relative: bool) -> Worth {
        let front = sw::vulnerability(&sw::hit_spread(b, target, "front", None));
        Worth { target, relative, front, memo: HashMap::default() }
    }

    fn exposure(&self, b: &Battle, spread: &sw::Spread) -> f64 {
        if !b.cfg.b("MOVEMENT_EXPOSURE_WEIGHTING") || self.front <= 0.0 {
            return 1.0;
        }
        let v = sw::vulnerability(spread) / self.front;
        b.cfg.f("MOVEMENT_EXPOSURE_MIN").max(b.cfg.f("MOVEMENT_EXPOSURE_MAX").min(v))
    }

    pub fn factor(&mut self, b: &Battle, table: &str, side: &str, damage: f64) -> f64 {
        let t = &b.units[self.target];
        if table == "displacement" {
            if !self.relative || side == "front" {
                return 1.0;
            }
            return 1.0 / self.exposure(b, &sw::hit_spread(b, self.target, side, None));
        }
        let key = (table.to_string(), side.to_string(), damage.to_bits());
        if let Some(g) = self.memo.get(&key) {
            return *g;
        }
        if t.is_platoon() {
            let got = crate::infantry_fire::blow_worth(b, self.target, damage);
            self.memo.insert(key, got);
            return got;
        }
        let rolls = table_rolls(table, side, t);
        let spread = sw::hit_spread(b, self.target, side, rolls.as_deref());
        let mut got = self.exposure(b, &spread);
        if self.relative {
            let standard = if side == "front" { 1.0 } else { self.exposure(b, &sw::hit_spread(b, self.target, side, None)) };
            got /= standard;
        }
        if damage > 0.0 {
            got *= sw::spread_worth(&spread, damage, b.cfg.f("MOVEMENT_STRUCTURE_WEIGHT")) / damage;
        }
        self.memo.insert(key, got);
        got
    }
}

/// Expected damage of the picks; with a Worth, their worth on `side`.
pub fn expected_damage_of(b: &Battle, base: i64, picks: &[PhysOption], worth: Option<&mut Worth>, side: &str) -> f64 {
    match worth {
        None => {
            // Python: sum(...) of floats (here and below)
            crate::pyfmt::py_sum(picks.iter().map(|o| crate::combat::hit_probability(base + o.mod_) * o.damage.f()))
        }
        Some(w) => {
            let mut terms = Vec::new();
            for o in picks {
                terms.push(crate::combat::hit_probability(base + o.mod_) * o.damage.f() * w.factor(b, &o.table, side, o.damage.f()));
            }
            crate::pyfmt::py_sum(terms)
        }
    }
}

/// One planned physical attack: (expected damage, the limbs it uses, the options).
#[derive(Clone, Debug)]
pub struct Plan {
    pub value: f64,
    pub limbs: Vec<String>,
    pub picks: Vec<PhysOption>,
}

/// Every physical attack the mech could plan with these options, best first; the empty plan is always included.
pub fn plans(b: &Battle, options: &Opts, base: i64, mut worth: Option<&mut Worth>, side: &str) -> Vec<Plan> {
    let mut out = vec![Plan { value: 0.0, limbs: vec![], picks: vec![] }];
    for (kind, opts) in options {
        let groups: Vec<Vec<PhysOption>> = if *kind == "punch" {
            let mut g: Vec<Vec<PhysOption>> = opts.iter().map(|o| vec![o.clone()]).collect();
            if opts.len() > 1 {
                g.push(opts.clone());
            }
            g
        } else {
            opts.iter().map(|o| vec![o.clone()]).collect()
        };
        for g in groups {
            let v = expected_damage_of(b, base, &g, worth.as_deref_mut(), side);
            if v > 0.0 {
                let limbs: Vec<String> = g.iter().flat_map(|o| o.limb.clone()).collect();
                out.push(Plan { value: v, limbs, picks: g });
            }
        }
    }
    out.sort_by(|x, y| crate::fcmp::fcmp(-x.value, -y.value));
    out
}

fn push_value(b: &Battle, target: UnitId, label: &str, direction: i64) -> Num {
    crate::movement_attacks::displacement_worth(b, target, label, direction)
}

/// What a prone 'Mech may do to a unit that is no 'Mech and shares its hex (TW p.151): punch a vehicle with one arm while the other holds it up, or
/// thrash about among infantry on clear or paved ground.
fn from_the_ground(b: &mut Battle, attacker: UnitId, target: UnitId) -> Opts {
    let mut out: Opts = IndexMap::default();
    if !b.units[attacker].can_punch_kick() || !crate::hex_share::may_kick_here(b, attacker, target) {
        return out;
    }
    let fired: HashSet<ItemId> = b.units[attacker].weapons_fired_this_turn.clone().map(|s| s.into_iter().collect()).unwrap_or_default();
    if b.units[target].infantry().is_some() {
        let open = b.units[attacker].hex.as_deref().is_some_and(|h| {
            let hex = &b.board.hexes[h];
            crate::terrain_rules::is_paved(hex) || !crate::flight::rough_or_broken(hex)
        });
        if open && fired.is_empty() {
            let tons = b.units[attacker].mass.unwrap_or(0);
            // it succeeds by itself: the modifier that leaves a 2 to roll
            let certain = 2 - base_tn_for(b, attacker, target);
            out.insert(THRASH, vec![PhysOption::new(THRASH.into(), certain, (2 * tons + 3) / 6, "standard", Vec::new())]);
        }
    } else if b.units[target].vehicle().is_some() {
        let m = &b.units[attacker];
        let whole = ARMS.iter().all(|a| m.locations.get(*a).is_some_and(|l| !l.destroyed));
        let both = Reach { left_arm_ok: true, right_arm_ok: true, kick_ok: false, club_ok: false, mule_ok: false };
        let arms = if whole { punch_options(m, &both, &fired, None) } else { Vec::new() };
        if arms.len() == 2 {
            let one = arms.into_iter().map(|mut o| { o.mod_ += PRONE_PUNCH; o }).collect();
            out.insert(ONE_FIST, one);
        }
    }
    out
}

/// A thrash is over: a Piloting roll, or the damage of a failed attempt to stand (TW p.151).
fn after_thrash(b: &mut Battle, u: UnitId) {
    if b.is_destroyed(u) {
        return;
    }
    let base = crate::piloting_rolls::preexisting_modifier(&b.units[u]) + crate::piloting_rolls::special_case_modifier(&b.units[u]);
    let what = format!("[Thrash] {} PSR", name_of(b, u));
    if !b.with_piloting(u, |b| crate::piloting_rolls::roll_psrs(b, 1, base, &what)) {
        crate::piloting_rolls::resolve_fall(b, u, "thrashing about", 0, None);
    }
}

/// attack_options: {"type": [option, ...]} the attacker could make this phase with arc action `action`.
pub fn attack_options(b: &mut Battle, attacker: UnitId, target: UnitId, action: Option<&crate::mech_state::ArcAction>) -> Opts {
    if is_immobile(&b.units[attacker]) || b.is_destroyed(attacker) || b.is_destroyed(target) {
        return IndexMap::default();
    }
    if b.units[attacker].prone {
        return from_the_ground(b, attacker, target);
    }
    if b.units[attacker].proto().is_some() {
        // its frenzy is the only one it has (TW p.187); it goes with whatever way the unit faces
        return crate::proto::frenzy(b, attacker, target).into_iter().map(|o| (crate::proto::FRENZY, vec![o])).collect();
    }
    let a_xy = crate::hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
    let a_facing = crate::hex_geometry::compass_to_facing(&b.units[attacker].facing).unwrap();
    let (ah, th) = (b.units[attacker].hex.clone().unwrap(), b.units[target].hex.clone().unwrap());
    let (a_level, t_level) = (b.level_at(attacker, &ah), b.level_at(target, &th));
    let fired: HashSet<ItemId> = b.units[attacker].weapons_fired_this_turn.clone().map(|s| s.into_iter().collect()).unwrap_or_default();
    let cur = arcs::current_action(&b.units[attacker]);
    let act = action.cloned().unwrap_or_else(|| cur.clone());
    let t_xy = crate::hex_geometry::parse_hex_label(&th).unwrap();
    let prone = b.units[target].lies_low();
    let sup = if crate::hex_share::may_kick_here(b, attacker, target) { Frame::OwnHex { men: b.units[target].infantry().is_some() } } else { frame_of(&b.units[target]) };
    let mut opts = options_at(b, attacker, a_xy, a_facing, a_level, t_xy, t_level, prone, &fired, &act, sup);
    if !act.flip {
        let mut value = |b: &mut Battle, label: &str, direction: i64| push_value(b, target, label, direction).f();
        if let Some(push) = push_option_valued(b, attacker, a_xy, a_facing, a_level, target, &th, t_level, &fired, &mut value) {
            opts.insert("push", vec![push]);
        }
    }
    let allowed = crate::water::physical_allowed(crate::water::state(b, attacker), crate::water::state(b, target));
    opts = over_cover(water_filter(opts, allowed.as_deref()), cover_from(b, attacker, target));
    let mut blocked = gear::raised_blocks(&b.units[attacker]);
    // the whip's arm, or the arm the whip holds, cannot strike the unit it is grappled to (TO:AUE p.101)
    blocked.extend(crate::grapple::blocked_arm(b, attacker, target));
    if !blocked.is_empty() {
        let free = |o: &PhysOption| !o.limb.iter().any(|l| blocked.contains(l));
        opts = opts.into_iter().map(|(k, v)| (k, v.into_iter().filter(|o| free(o)).collect::<Vec<_>>())).filter(|(_, v)| !v.is_empty()).collect();
    }
    opts
}

/// push_option with the displacement value coming from a closure that also reports the exact Num (so an int HP value
/// keeps printing as an int).
#[allow(clippy::too_many_arguments)]
fn push_option_valued(b: &mut Battle, attacker: UnitId, a_xy: (i64, i64), a_facing: i64, a_level: i64, target: UnitId, t_label: &str, t_level: i64, fired: &HashSet<ItemId>, value: &mut dyn FnMut(&mut Battle, &str, i64) -> f64) -> Option<PhysOption> {
    let mut o = push_option(b, attacker, a_xy, a_facing, a_level, target, t_label, t_level, fired, value)?;
    // the option's damage is the displacement worth as the Python computed it (an int total HP stays an int)
    o.damage = push_value(b, target, t_label, a_facing);
    Some(o)
}

/// The height the terrain round the target is judged by: its own, as for every shot at it. A 'Mech that lies down has no partial cover (Core p.66): it is wholly
/// under Depth 1 water (p.67), and wholly inside a Level 1 building (p.136). (Cause of the old fault, 2027-01-02: everybody was taken for a standing 'Mech, so
/// a kick at one that had fallen in the water paid the +1.)
fn stands_as(target: &Mech) -> crate::los::Height {
    target.height()
}

/// base TN of an attack on the adjacent target (p.76), from where the attacker stands.
pub fn base_tn_for(b: &Battle, attacker: UnitId, target: UnitId) -> i64 {
    let a_hex = crate::hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
    let t_hex = crate::hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap();
    let h = crate::attack_resolution::standing();
    let modifier = crate::los::has_los(a_hex, t_hex, &b.board, h, stands_as(&b.units[target])).unwrap().modifier;
    base_tn(
        &b.units[attacker],
        crate::combat::amm_of(&b.units[attacker], &b.units[attacker].move_mode),
        crate::attack_resolution::target_tmm(&b.units[target]) + crate::mech_state::large_target_blow(&b.units[target]),
        modifier,
        crate::attack_resolution::prone_target_modifier(&b.units[target], 1),
    ) + crate::grapple::attack_modifier(b, attacker, target)
}

/// `base_tn_for` in its named items (the owner, 2026-12-10, GATOR: every separate item, none that is nothing; tn_parts.rs). Core p.76.
pub fn base_parts_for(b: &Battle, attacker: UnitId, target: UnitId) -> crate::tn_parts::Parts {
    use crate::tn_parts as tp;
    let a = &b.units[attacker];
    let a_hex = crate::hex_geometry::parse_hex_label(a.hex.as_deref().unwrap()).unwrap();
    let t_hex = crate::hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap();
    let h = crate::attack_resolution::standing();
    let mut p: tp::Parts = match a.proto() {
        None => vec![("piloting skill".to_string(), a.piloting)],
        Some(d) => {
            let mut p = vec![(crate::proto::FRENZY.to_string(), crate::proto::FRENZY_TN)];
            tp::put(&mut p, "damaged sensors", d.crossed(crate::proto::HEAD));
            p
        }
    };
    tp::put(&mut p, &tp::you_moved(a), crate::combat::amm_of(a, &a.move_mode));
    tp::put(&mut p, "target's movement", crate::attack_resolution::target_tmm(&b.units[target]));
    tp::put(&mut p, "large support vehicle", crate::mech_state::large_target_blow(&b.units[target]));
    if let Ok(trace) = crate::los::trace_los_path(a_hex, t_hex, &b.board, h, stands_as(&b.units[target])) {
        p.extend(tp::los_parts(&trace, b, true));
    }
    tp::put(&mut p, "target is prone", crate::attack_resolution::prone_target_modifier(&b.units[target], 1));
    tp::put(&mut p, "grappled by a chain whip", crate::grapple::attack_modifier(b, attacker, target));
    tp::put(&mut p, "taser or implant interference", crate::advanced_weapons::own_attack_modifier(a, true));
    tp::put(&mut p, "damaged torso-cockpit sensors", torso_cockpit_sensor_penalty(a));
    tp::put(&mut p, "tripod pilot or superheavy 'Mech", physical_attacker_modifier(a));
    tp::close(p, base_tn_for(b, attacker, target), "other")
}

/// Pile 4: the arc action (a twist, if it may still declare one) and attack type with the most expected damage,
/// weighted by where each table lands. Returns (base TN, [options], ArcAction) or None.
pub fn choose_attack(b: &mut Battle, attacker: UnitId, target: UnitId) -> Option<(i64, Vec<PhysOption>, crate::mech_state::ArcAction)> {
    if b.is_destroyed(attacker) || b.is_destroyed(target) || crate::hex_share::too_close(b, attacker, target) {
        return None;
    }
    let turret = arcs::current_action(&b.units[attacker]).turret;
    let mut actions: Vec<crate::mech_state::ArcAction> = Vec::new();
    for a in arcs::arc_options(&b.units[attacker], "physical") {
        let a = crate::mech_state::ArcAction { twist: a.twist, flip: a.flip, turret: turret.clone() };
        if !actions.contains(&a) {
            actions.push(a);
        }
    }
    let a_xy = crate::hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
    let t_xy = crate::hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap();
    let tf = crate::hex_geometry::compass_to_facing(&b.units[target].facing).unwrap();
    let side = crate::attack_resolution::attack_side(b, a_xy, t_xy, tf, crate::attack_resolution::standing(), crate::attack_resolution::standing()).to_string();
    let mut worth = Worth::new(b, target, false);
    let mut base: Option<i64> = None;
    let t_water = crate::water::state(b, target);
    let quad = b.units[target].mech_type == "quad" || b.units[target].mech_type == "quadvee";
    let cover = cover_from(b, attacker, target);
    let mut best: Option<(i64, Vec<PhysOption>, crate::mech_state::ArcAction)> = None;
    let value = |b: &Battle, worth: &mut Worth, base: i64, opts: &[PhysOption]| -> f64 {
        if t_water != crate::water::GROUND {
            let scaled: Vec<PhysOption> = opts
                .iter()
                .map(|o| {
                    let mut o = o.clone();
                    o.damage = Num::F(o.damage.f() * crate::water::physical_value_factor_q(quad, t_water, &o.table, &side, cover.hides_legs(&o)));
                    o
                })
                .collect();
            return expected_damage_of(b, base, &scaled, Some(worth), &side);
        }
        expected_damage_of(b, base, opts, Some(worth), &side)
    };
    for action in actions {
        let options = attack_options(b, attacker, target, Some(&action));
        if options.is_empty() {
            continue;
        }
        if base.is_none() {
            base = Some(base_tn_for(b, attacker, target));
        }
        let base = base.unwrap();
        let mut picks_by_kind: Vec<(&'static str, Vec<PhysOption>)> = Vec::new();
        for (k, opts) in &options {
            let pick = if *k == "punch" {
                opts.clone()
            } else {
                let mut best_o = &opts[0];
                let mut best_v = value(b, &mut worth, base, std::slice::from_ref(&opts[0]));
                for o in &opts[1..] {
                    let v = value(b, &mut worth, base, std::slice::from_ref(o));
                    if v > best_v {
                        best_v = v;
                        best_o = o;
                    }
                }
                vec![best_o.clone()]
            };
            picks_by_kind.push((k, pick));
        }
        let mut kind_i = 0;
        let mut kind_v = value(b, &mut worth, base, &picks_by_kind[0].1);
        for (i, (_, p)) in picks_by_kind.iter().enumerate().skip(1) {
            let v = value(b, &mut worth, base, p);
            if v > kind_v {
                kind_v = v;
                kind_i = i;
            }
        }
        let picks = picks_by_kind[kind_i].1.clone();
        let pv = value(b, &mut worth, base, &picks);
        let better = match &best {
            None => true,
            Some((_, bp, _)) => pv > value(b, &mut worth, base, bp) + 1e-12,
        };
        if pv > 0.0 && better {
            best = Some((base, picks, action));
        }
    }
    best
}

// =============================================================================================================
// physical.Planner: physical plans for positions that do not exist yet (movement scoring, the ranged phase's look-ahead)
// =============================================================================================================
pub type PlanCase = (Reach, i64, bool);

/// Physical plans for one mech before anything has fired this turn. The options only depend on the Reach signature,
/// the level difference and whether the target is prone, so they are built once per case.
pub struct PhysPlanner {
    pub mech: UnitId,
    pub worth: Option<Worth>,
    pub frame: Frame,
    options: HashMap<PlanCase, Opts>,
    plans: HashMap<(PlanCase, i64, String, Option<Vec<&'static str>>, Option<&'static str>, Cover), std::rc::Rc<Vec<Plan>>>,
    held: HashMap<Vec<String>, std::rc::Rc<HashSet<ItemId>>>,
    push_target: Option<UnitId>,
    push_values: HashMap<(String, i64), Num>,
}

impl PhysPlanner {
    pub fn new(b: &Battle, mech: UnitId, worth: Option<Worth>) -> PhysPlanner {
        let frame = worth.as_ref().map_or(Frame::Usual, |w| frame_of(&b.units[w.target]));
        PhysPlanner { mech, worth, frame, options: HashMap::default(), plans: HashMap::default(), held: HashMap::default(), push_target: None, push_values: HashMap::default() }
    }

    fn plans_for(&mut self, b: &mut Battle, reach: Reach, diff: i64, target_prone: bool, base: i64, side: &str, allowed: &Option<Vec<&'static str>>, t_water: Option<&'static str>, cover: Cover) -> std::rc::Rc<Vec<Plan>> {
        let case = (reach, diff, target_prone);
        let side = if self.worth.is_some() { side } else { "front" };
        let key = (case, base, side.to_string(), allowed.clone(), t_water, cover);
        if let Some(got) = self.plans.get(&key) {
            return got.clone();
        }
        if !self.options.contains_key(&case) {
            let o = options(b, self.mech, &reach, diff, target_prone, &HashSet::default(), self.frame);
            self.options.insert(case, o);
        }
        let mut opts = over_cover(water_filter(self.options[&case].clone(), allowed.as_deref()), cover);
        if let Some(tw) = t_water {
            if tw != crate::water::GROUND {
                let quad = self.worth.as_ref().is_some_and(|w| {
                    let t = &b.units[w.target];
                    t.mech_type == "quad" || t.mech_type == "quadvee"
                });
                opts = opts
                    .into_iter()
                    .map(|(k, v)| {
                        (
                            k,
                            v.into_iter()
                                .map(|mut o| {
                                    let f = crate::water::physical_value_factor_q(quad, tw, &o.table, side, cover.hides_legs(&o));
                                    o.damage = Num::F(o.damage.f() * f);
                                    o
                                })
                                .collect(),
                        )
                    })
                    .collect();
            }
        }
        let got = std::rc::Rc::new(plans(b, &opts, base, self.worth.as_mut(), side));
        self.plans.insert(key, got.clone());
        got
    }

    /// The distinct (ArcKey, reach signature) pairs `actions` give against an adjacent target.
    pub fn cases(&self, b: &Battle, pair_arcs: &[i64; 6], facing: i64, actions: &[ArcAction], legs: &[(String, i64)]) -> Vec<(arcs::ArcKey, Reach)> {
        let mut out: Vec<(arcs::ArcKey, Reach)> = Vec::new();
        for a in actions {
            let c = (arcs::key_for(pair_arcs, facing, a, legs), Reach::new(&b.units[self.mech], facing, a, pair_arcs));
            if !out.contains(&c) {
                out.push(c);
            }
        }
        out
    }

    pub fn plans_in_case(&mut self, b: &mut Battle, reach: Reach, diff: i64, target_prone: bool, base: i64, side: &str, allowed: &Option<Vec<&'static str>>, t_water: Option<&'static str>, cover: Cover) -> std::rc::Rc<Vec<Plan>> {
        if reachable(diff, self.frame) { self.plans_for(b, reach, diff, target_prone, base, side, allowed, t_water, cover) } else { Default::default() }
    }

    /// [(value, limbs, option)] for the push from this spot, or None.
    #[allow(clippy::too_many_arguments)]
    pub fn push_plan(&mut self, b: &mut Battle, a_xy: (i64, i64), a_facing: i64, a_level: i64, target: UnitId, t_label: &str, t_level: i64, base: i64, side: &str) -> Option<(f64, PhysOption)> {
        if self.push_target != Some(target) {
            self.push_target = Some(target);
            self.push_values.clear();
        }
        let values = &mut self.push_values;
        let mut value_for = |b: &mut Battle, label: &str, direction: i64| -> f64 {
            let key = (label.to_string(), direction);
            if let Some(v) = values.get(&key) {
                return v.f();
            }
            let v = push_value(b, target, label, direction);
            values.insert(key, v);
            v.f()
        };
        let o = push_option_valued(b, self.mech, a_xy, a_facing, a_level, target, t_label, t_level, &HashSet::default(), &mut value_for)?;
        let v = expected_damage_of(b, base, std::slice::from_ref(&o), self.worth.as_mut(), side);
        if v > 0.0 { Some((v, o)) } else { None }
    }

    pub fn held(&mut self, b: &Battle, limbs: &[String]) -> std::rc::Rc<HashSet<ItemId>> {
        if let Some(g) = self.held.get(limbs) {
            return g.clone();
        }
        let g = std::rc::Rc::new(limb_weapon_ids(&b.units[self.mech], limbs));
        self.held.insert(limbs.to_vec(), g.clone());
        g
    }
}
