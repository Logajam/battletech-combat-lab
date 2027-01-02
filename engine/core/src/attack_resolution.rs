// Translated from INTEGRATION__attack_resolution.py (session 22): the Ranged Attack Phase. The weapon choice itself is
// the bot's (a `DeclChoice` handed in; Stage 7-8 computes it, Stage 6 reads it from decisions.json); everything else is
// here: the to-hit numbers, the rolls, the hits and damage, AMS, ammo, heat. (`stats.*` and `timing.*` only log: skipped.)
use crate::fasthash::{HashMap, HashSet};

use crate::advanced_weapons as adv;
use crate::ammo;
use crate::arcs::{self, ArcKey};
use crate::battle::{Battle, UnitId};
use crate::combat;
use crate::damage_resolution::{apply_damage, check_critical, cluster_hits_count, get_weapons, transfer_of};
use crate::electronics;
use crate::equipment::{ItemId, Slot};
use crate::equipment_systems as equip;
use crate::fire_modes::{self, Planner, ShotPlan, TnAdjust};
use crate::hazards;
use crate::hex_geometry;
use crate::hit_location::resolve_hit_location;
use crate::los::{hex_distance, mech_height, trace_los_path, Height, LOSResult};
use crate::mech_state::*;
use crate::physical_gear as gear;
use crate::pyfmt::Num;
use crate::smoke;
use crate::split_fire::Aim;
use crate::water::{self, WeaponLocs};
use crate::weapon_profiles as wp;
use crate::weapon_rules;
use crate::weapon_selection;

pub const IMMOBILE_TMM: i64 = -4;
pub const AIMED_HEAD_ADJUST: i64 = -IMMOBILE_TMM + 3;
pub const AIMED_SHOT_SUCCESS: i64 = 4;
pub const ARM_LOCATIONS: [&str; 2] = ["Left Arm", "Right Arm"];
pub const PRONE_FIRE_MODIFIER: i64 = 2;
pub const TRIPOD_PRONE_FIRE_MODIFIER: i64 = 1;
pub const PRONE_TARGET_ADJACENT: i64 = -2;
pub const PRONE_TARGET_FAR: i64 = 1;

/// DeclaredAttack.cover: False / True (partial cover) / KICK (Kick Location Table, legs only).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cover {
    No,
    Partial,
    Kick,
}

impl Cover {
    pub fn truthy(&self) -> bool {
        *self != Cover::No
    }
}

#[derive(Clone, Debug)]
pub struct DeclaredAttack {
    pub weapon: ItemId,
    /// the 'Mech this attack is on (split fire: a unit may attack several in a phase, p.64)
    pub target: UnitId,
    pub tn: i64,
    pub roll: i64,
    pub hit: bool,
    pub side: String,
    pub aimed_at: Option<String>,
    pub cover: Cover,
    /// the target's AMS / APDS engaging this hit: items of the TARGET's arena
    pub ams: Option<ItemId>,
    pub apds: Option<ItemId>,
    /// what a battle armor squad's APDS takes off this flight's cluster roll, 0: none (ams.rs `screen`)
    pub screen: i64,
    pub fire: Option<ShotPlan>,
    pub pod_value: f64,
}

#[derive(Clone, Debug, Default)]
pub struct SideReport {
    pub attacks: i64,
    pub hits: i64,
    pub damage_dealt: f64,
    pub weapon_heat: i64,
    pub attacks_list: Vec<DeclaredAttack>,
    /// EVERY weapon this unit fired this phase, whatever at: a unit (`attacks_list`), a hex, or a distant artillery shot that lands next turn. What
    /// "fired this turn" means to the Physical Attack Phase (the limb cannot strike, Core pp.79-83), the spotter's +1, a capacitor and a club.
    pub fired: Vec<ItemId>,
}

/// The owner's HP scalar: armor + rear armor + structure.
pub fn total_hp(mech: &Mech) -> Num {
    let mut sum = Num::I(0);
    for v in mech.locations.values() {
        sum = sum + (v.armor + v.rear_armor.unwrap_or(Num::I(0)) + v.structure);
    }
    sum
}

/// The part of a ranged attack's number that belongs to the TARGET: its movement modifier, state (prone, void signature) and the terrain on the
/// line (woods, smoke, the target's own hex). A swarm flight swaps the first target's part for the next target's (TO:AUE p.183). The line of
/// sight is not needed for the second target: where it is blocked only the woods in the target's hex count.
pub fn target_side_part(b: &Battle, attacker: UnitId, target: UnitId) -> i64 {
    let (Some(a), Some(t)) = (b.units[attacker].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok()), b.units[target].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok())) else { return 0 };
    let distance = hex_distance(a, t);
    let mut part = target_tmm(&b.units[target]) + equip::void_signature_modifier(&b.units[target], None, None) + prone_target_modifier(&b.units[target], distance);
    if a != t {
        if let Ok(trace) = trace_los_path(a, t, &b.board, los_height(&b.units[attacker]), los_height(&b.units[target])) {
            part += if trace.result.los { trace.result.modifier } else { trace.steps.last().map_or(0, |s| s.woods_contrib + s.building_contrib) };
        }
    }
    part
}

/// The target's movement modifier: its TMM for the hexes it moved this turn, plus -4 if it is immobile; stuck / size modifiers.
/// The TMM lasts the whole turn even if the 'Mech goes prone, falls or becomes immobile, and an immobile 'Mech's -4 is ADDED to it
/// (Core p.63, with its example: ran 7 hexes, made immobile in the Ranged Attack Phase, physical attacks take +3 and -4; p.64).
/// (Code review 2026-12-11, A1: the -4 used to REPLACE the TMM, up to 6 points too easy to hit.)
pub fn target_tmm(m: &Mech) -> i64 {
    let stuck = (if hazards::is_stuck(m) { hazards::STUCK_TO_HIT } else { 0 }) + target_size_modifier(m);
    let moved = combat::fc_to_tmm(m.move_fc, m.move_mode == "Jump").unwrap() + if crate::vehicle_move::skidded(m) { 2 } else { 0 };
    // a glider in the air is as hard to hit as anything airborne (IO p.99)
    let glides = i64::from(m.proto().is_some_and(|d| d.glider.is_some_and(|c| c.aloft().is_some())));
    moved + if is_immobile(m) { IMMOBILE_TMM } else { 0 } + stuck + glides
}

pub fn side_by_relative_hexside(r: i64) -> &'static str {
    match r {
        0 => "front",
        1 | 2 => "right",
        3 => "rear",
        _ => "left",
    }
}

/// Partial cover an INDIRECT attack keeps (Core p.70): none, except a target standing partly in water (Depth 1 for a standard 'Mech; p.66)
/// keeps its +1 and its leg protection. Building cover would count too; the engine has no building partial cover. (Code review
/// 2026-12-11, A4: all cover used to be dropped.)
pub fn indirect_cover(b: &Battle, target: UnitId) -> i64 {
    if crate::water::state(b, target) == crate::water::PARTIAL || crate::buildings::half_inside(b, target) { 1 } else { 0 }
}

/// The terrain of the target's own hex, for an indirect attack that has no spotter's line: woods, smoke, and the building it is inside (p.136).
fn own_hex_modifier(b: &Battle, target: UnitId, t_hex: (i64, i64)) -> i64 {
    crate::los::target_hex_modifier(t_hex, &b.board).unwrap() + crate::buildings::inside_modifier(b, target)
}

/// A 'Mech's height for line of sight (p.57).
pub fn los_height(m: &Mech) -> Height {
    m.height()
}

/// Attack direction (Core p.73): the hexside of the target's hex that the line of sight crosses, read against the
/// target's facing.
pub fn attack_side(b: &Battle, a_hex: (i64, i64), t_hex: (i64, i64), target_facing: i64, a_height: Height, t_height: Height) -> &'static str {
    if hex_geometry::ground(a_hex) == hex_geometry::ground(t_hex) {
        // two units in one hex: what strikes there falls on a random side (hex_share.rs); a building's roof and its inside: from straight above or below
        return "front";
    }
    side_by_relative_hexside(entry_hexside(b, a_hex, t_hex, target_facing, a_height, t_height))
}

fn entry_hexside(b: &Battle, a_hex: (i64, i64), t_hex: (i64, i64), target_facing: i64, a_height: Height, t_height: Height) -> i64 {
    let trace = trace_los_path(a_hex, t_hex, &b.board, a_height, t_height).unwrap();
    let entry = trace.steps[trace.steps.len() - 2].hex;
    (combat::direction_facing(t_hex, entry).unwrap() - target_facing).rem_euclid(6)
}

/// `attack_side` for a hit about to land on `target`: a large ground vehicle's flanks have a front and a rear half (TW p.206).
pub fn attack_side_on(b: &Battle, target: UnitId, a_hex: (i64, i64), t_hex: (i64, i64), target_facing: i64, a_height: Height, t_height: Height) -> &'static str {
    let side = attack_side(b, a_hex, t_hex, target_facing, a_height, t_height);
    if a_hex == t_hex || !matches!(side, "left" | "right") || !b.units[target].vehicle().is_some_and(|v| v.six_sided()) {
        return side;
    }
    side_of_six(entry_hexside(b, a_hex, t_hex, target_facing, a_height, t_height))
}

/// The struck side of a large ground vehicle by the relative hexside.
pub fn side_of_six(r: i64) -> &'static str {
    ["front", "front right", "rear right", "rear", "rear left", "front left"][r as usize]
}

pub fn standing() -> Height {
    mech_height(false, false)
}

/// Where a bot aims its shots at an immobile target (Core p.70): the attacker's choice, so a bot decision (PROJECT_MAP
/// Section 6). Center Torso; until 2026-12-03 the setting AIMED_SHOT_LOCATION (the owner: aimed shots are just the rule, not an
/// option). None = no aimed shots is no longer offered.
pub const AIMED_SHOT_LOCATION: &str = "Center Torso";

/// Where aimed shots at `target` go this phase (p.70), or None.
pub fn aimed_shot_location(b: &Battle, target: UnitId, partial_cover: bool) -> Option<String> {
    if b.units[target].proto().is_some() {
        return None; // nobody aims at a part of a ProtoMech (TW p.185)
    }
    if b.units[target].vehicle().is_some() {
        // the location with the least left to shoot away (its loss is the vehicle's, TW p.193); the side facing the attacker is checked by the shot
        let t = &b.units[target];
        let left = |l: &crate::mech_state::Location| (l.armor + l.structure).f();
        return t.locations.iter().filter(|(_, l)| is_immobile(t) && !l.destroyed).min_by(|a, b| left(a.1).total_cmp(&left(b.1))).map(|(n, _)| n.clone());
    }
    let loc = AIMED_SHOT_LOCATION.to_string();
    let t = &b.units[target];
    if !is_immobile(t) || !t.locations.contains_key(&loc) {
        return None;
    }
    if t.locations[&loc].destroyed || (partial_cover && t.leg_locations.contains(&loc)) {
        return None;
    }
    Some(loc)
}

/// The location a person aims at this target (Section 14 I7), if they chose one and the shot is allowed: an immobile target (p.70), a
/// location it still has, and no leg behind partial cover. None for every bot and every simulated battle.
pub fn person_aim(b: &Battle, attacker: UnitId, target: UnitId, partial_cover: bool) -> Option<String> {
    let name = b.units[attacker].side_name.clone()?;
    let (t, loc) = b.player.unit(&name)?.aimed.clone()?;
    let m = &b.units[target];
    // a MOBILE target only with a targeting computer, and never at the head (Core pp.200-201; soon plan Batch 2 item 1, the owner 2026-12-12)
    let allowed = is_immobile(m) || (has_targeting_computer(&b.units[attacker]) && loc != "Head");
    if t != target || !allowed || !m.locations.contains_key(&loc) || m.locations[&loc].destroyed || (partial_cover && m.leg_locations.contains(&loc)) {
        return None;
    }
    Some(loc)
}

pub fn aimed_tn_adjust(aim: &str, cover_modifier: i64, target_immobile: bool) -> i64 {
    // a targeting computer's aimed shot at a MOBILE 'Mech is +3 (Core p.200); at an immobile one the target's -4 stands, except at the head (+3 net)
    -cover_modifier + if aim == "Head" { AIMED_HEAD_ADJUST } else if !target_immobile { AIMED_MOBILE_ADJUST } else { 0 }
}
/// The aimed-shot modifier for a targeting computer's shot at a mobile target (Core p.200).
pub const AIMED_MOBILE_ADJUST: i64 = 3;

/// {weapon: locations its slots sit in} - live and destroyed slots; locations sorted.
pub fn weapon_locations(mech: &Mech) -> WeaponLocs {
    let mut locs: HashMap<ItemId, std::collections::BTreeSet<String>> = HashMap::default();
    for (location, slots) in &mech.crits {
        for slot in slots {
            if let Slot::Item(i) = slot {
                if mech.items[*i].category.as_deref() == Some("weapon") {
                    locs.entry(*i).or_default().insert(location.clone());
                }
            }
        }
    }
    for ((location, _), info) in &mech.destroyed_slot_info {
        if let Some(id) = info.instance_id {
            locs.entry(id).or_default().insert(location.clone());
        }
    }
    locs.into_iter().map(|(k, v)| (k, v.into_iter().collect())).collect()
}

fn destroyed_names<'a>(mech: &'a Mech, location: Option<&str>) -> Vec<&'a str> {
    mech.destroyed_slot_info.iter().filter(|((l, _), _)| location.is_none_or(|x| l == x)).map(|(_, i)| i.name.as_str()).collect()
}

/// Ranged-attack TN modifier from sensor hits, or None if they can't fire.
pub fn sensor_modifier(mech: &Mech) -> Option<i64> {
    let hits = destroyed_names(mech, None).iter().filter(|n| **n == "Sensors").count();
    if mech.torso_cockpit {
        match hits {
            0 => Some(0),
            1 => Some(2),
            2 => Some(4),
            _ => None,
        }
    } else {
        match hits {
            0 => Some(0),
            1 => Some(2),
            _ => None,
        }
    }
}

pub fn arm_actuator_modifier(mech: &Mech, locations: &[String]) -> i64 {
    let mut worst = 0;
    for arm in ARM_LOCATIONS {
        if !locations.iter().any(|l| l == arm) {
            continue;
        }
        let lost = destroyed_names(mech, Some(arm));
        worst = worst.max(if lost.contains(&"Shoulder") { 4 } else if lost.contains(&"Upper Arm Actuator") { 1 } else { 0 });
    }
    worst
}

pub fn arm_aes_modifier(mech: &Mech, locations: &[String]) -> i64 {
    // one location (however many slots), and it is an arm with working AES
    let Some(first) = locations.first() else { return 0 };
    if locations.iter().all(|l| l == first) && ARM_LOCATIONS.contains(&first.as_str()) && arm_aes_working(mech, first) {
        -1
    } else {
        0
    }
}

pub fn has_targeting_computer(mech: &Mech) -> bool {
    let dead: HashSet<ItemId> = mech.destroyed_slot_info.values().filter_map(|i| i.instance_id).collect();
    // nearly every slot is settled by its last letter, without building the upper-case name (speed, 2026-12-22)
    let may_be = |name: &str| name.bytes().rev().find(|c| *c != b' ').is_some_and(|c| !c.is_ascii() || c.eq_ignore_ascii_case(&b'R'));
    mech.crits.values().any(|slots| {
        slots.iter().any(|s| match s {
            Slot::Item(i) => may_be(&mech.items[*i].name) && mech.items[*i].name.replace(' ', "").to_uppercase().ends_with("TARGETINGCOMPUTER") && !dead.contains(i),
            _ => false,
        })
    })
}

pub fn prone_target_modifier(target: &Mech, distance: i64) -> i64 {
    if !target.prone {
        return 0;
    }
    if distance <= 1 { PRONE_TARGET_ADJACENT } else { PRONE_TARGET_FAR }
}

fn weapon_value(b: &Battle, u: UnitId, w: ItemId) -> i64 {
    let it = &b.units[u].items[w];
    let ams = it.memo.is_ams.unwrap_or_else(|| {
        let n = weapon_rules::norm(b.db.lookup_equipment(&it.name).map_or(it.name.as_str(), |e| e.canonical_name()));
        n.contains("ANTIMISSILESYSTEM") || n.contains("APDS")
    });
    if ams { 0 } else { it.damage_per_shot.unwrap_or(0) * it.rack_size.filter(|r| *r != 0).unwrap_or(1) }
}

/// Every weapon with a slot in one of the locations `place` (a weapon split with a torso counts for both).
fn weapons_in(b: &Battle, u: UnitId, place: &[&str]) -> HashSet<ItemId> {
    let locs = weapon_locations(&b.units[u]);
    get_weapons(&b.units[u]).into_iter().filter(|w| locs.get(w).is_some_and(|l| l.iter().any(|x| place.contains(&x.as_str())))).collect()
}

/// The weapons mounted in a leg. They cannot fire through a hex that gives the FIRING 'Mech partial cover (Core p.61): every place that works out what a
/// unit can fire leaves these out when `LOSTrace::own_cover` is set (a unit target, a hex target, TAG, and the bots' movement estimates). Water has its own
/// rule for them (`water::blocked_weapon_ids`, p.67), and an indirect shot goes over the cover.
pub fn leg_weapons(m: &Mech) -> HashSet<ItemId> {
    if m.leg_locations.is_empty() {
        return HashSet::default();
    }
    let locs = weapon_locations(m);
    get_weapons(m).into_iter().filter(|w| locs.get(w).is_some_and(|l| l.iter().any(|x| m.leg_locations.contains(x)))).collect()
}

/// No leg gone and no hip hit: a prone quad then fires as if it stood (Core p.238), a tripod from its legs.
fn legs_sound(m: &Mech) -> bool {
    m.destroyed_hip_locations.is_empty() && !m.leg_locations.iter().any(|l| m.locations[l.as_str()].destroyed)
}

/// The limbs prone `u` could prop itself up on to fire (Core p.67: one arm; p.238: a quad that is missing a leg, one leg, with no more than two legs
/// gone). Empty: it needs none, or it has none and cannot fire.
pub fn prop_limbs(b: &Battle, u: UnitId) -> Vec<String> {
    let m = &b.units[u];
    let quad = m.mech_type == "quad" || m.mech_type == "quadvee";
    if !m.prone || ((quad || m.mech_type == "tripod") && legs_sound(m)) {
        return vec![];
    }
    let all: Vec<String> = if quad { m.leg_locations.clone() } else { ARM_LOCATIONS.iter().map(|a| a.to_string()).collect() };
    let left: Vec<String> = all.iter().filter(|l| m.locations.get(l.as_str()).is_some_and(|x| !x.destroyed)).cloned().collect();
    if quad && all.len() - left.len() > 2 { vec![] } else { left }
}

/// The limb it props itself up on: its player's pick (`UnitChoices::prop`), else the one whose weapons are worth least (the first of equals).
pub fn prop_limb(b: &Battle, u: UnitId) -> Option<String> {
    let limbs = prop_limbs(b, u);
    let pick = b.units[u].side_name.as_deref().and_then(|n| b.player.unit(n)).and_then(|c| c.prop.clone());
    if let Some(p) = pick.filter(|p| limbs.contains(p)) {
        return Some(p);
    }
    limbs.into_iter().min_by_key(|l| weapons_in(b, u, &[l.as_str()]).into_iter().map(|w| weapon_value(b, u, w)).sum::<i64>())
}

/// (TN modifier, weapons that can't fire), or None if a prone mech can't fire at all (p.67, p.231).
pub fn prone_fire(b: &Battle, u: UnitId) -> Option<(i64, HashSet<ItemId>)> {
    let m = &b.units[u];
    if !m.prone {
        return Some((0, HashSet::default()));
    }
    let legs: Vec<&str> = m.leg_locations.iter().map(|s| s.as_str()).collect();
    let quad = m.mech_type == "quad" || m.mech_type == "quadvee";
    if quad && legs_sound(m) {
        return Some((0, HashSet::default()));
    }
    if m.mech_type == "tripod" && legs_sound(m) {
        return Some((TRIPOD_PRONE_FIRE_MODIFIER, weapons_in(b, u, &legs)));
    }
    // (2026-11-20, found by tools/fair_duels.py: a Scorpion with all four legs gone crashed here; with three gone it propped against the rule.)
    let prop = prop_limb(b, u)?;
    let mut place: Vec<&str> = if quad { vec![] } else { legs };
    place.push(&prop);
    Some((PRONE_FIRE_MODIFIER, weapons_in(b, u, &place)))
}

/// Weapons that can't bear on a target seen as `key`.
pub fn arc_unavailable(m: &Mech, key: &ArcKey) -> HashSet<ItemId> {
    arcs::unavailable(m, &get_weapons(m), &weapon_locations(m), key)
}

/// Attacker-side ranged conditions: (TN modifier, unavailable weapons, note), or None if it can't make ranged attacks.
pub fn firing_conditions(b: &mut Battle, attacker: UnitId) -> Option<(i64, HashSet<ItemId>, String)> {
    if b.units[attacker].ridden.is_some() {
        // battle armor hangs in front of some of its weapons (TW p.226)
        let (n, mut out, note) = own_firing_conditions(b, attacker)?;
        out.extend(crate::carriers::covered(b, attacker));
        return Some((n, out, note));
    }
    own_firing_conditions(b, attacker)
}

fn own_firing_conditions(b: &mut Battle, attacker: UnitId) -> Option<(i64, HashSet<ItemId>, String)> {
    if b.units[attacker].vehicle().is_some() {
        return crate::vehicle_fire::conditions(b, attacker);
    }
    if b.units[attacker].infantry().is_some() {
        return crate::infantry_fire::conditions(b, attacker);
    }
    if b.units[attacker].proto().is_some() {
        return crate::proto::conditions(b, attacker);
    }
    let sensors = sensor_modifier(&b.units[attacker]);
    let prone = prone_fire(b, attacker);
    let (sensors, prone) = match (sensors, prone) {
        (Some(s), Some(p)) => (s, p),
        _ => return None,
    };
    let mut note: Vec<String> = Vec::new();
    if sensors != 0 {
        note.push(format!("sensors +{}", sensors));
    }
    if prone.0 != 0 || !prone.1.is_empty() {
        note.push(format!("prone +{}", prone.0));
    }
    let gunner = tripod_gunner_modifier(&b.units[attacker]);
    if gunner != 0 {
        note.push(format!("{} +{}", if crate::convert::two_crew(&b.units[attacker]) { "the pilot fires, the gunner is out" } else { "tripod gunner out" }, gunner));
    }
    let converting = crate::convert::firing_modifier(&b.units[attacker]);
    if converting != 0 {
        note.push(format!("converting +{}", converting));
    }
    // a haywire iNarc pod (Core p.193): +1 to every ranged attack
    let haywire = if electronics::haywire_on(&b.units[attacker]) { 1 } else { 0 };
    if haywire != 0 {
        note.push("haywire pod +1".to_string());
    }
    Some((sensors + prone.0 + gunner + converting + haywire, prone.1, note.join(", ")))
}

/// attack_resolution.tn_adjuster (and water.range_adjuster around it): the per-weapon TN change.
#[derive(Clone)]
pub struct Adjuster {
    pub attacker: UnitId,
    pub stealth: [(&'static str, i64); 3],
    /// -1 for infantry firing at battle armor (`infantry_fire::size_relief`)
    pub size_relief: i64,
    pub aim: Option<String>,
    pub aim_adjust: i64,
    /// the aim is a targeting computer's at a MOBILE target: only weapons the computer serves aim, pulse weapons do not, and its -1 is not taken
    pub aim_mobile: bool,
    pub tc: bool,
    pub locs: std::rc::Rc<WeaponLocs>,
    pub underwater: Option<HashSet<ItemId>>,
    /// C3 (p.198; c3.rs): the closest network member's distance to the target and whether hostile ECM degrades the link
    pub c3: Option<(i64, bool)>,
    /// 'MECH MORTARS fired indirectly (TO:AUE p.136): what changes on a mortar's number against its direct-fire one (its +3 is in the
    /// weapon's own modifier): with no spotter +0 (indirect +1 and no spotter +2 = the +3), through a spotter -3 (the spotter's modifiers are
    /// in the base number), and, for a mortar that SEES the target, the spotter's line against its own when that is lower (the owner, 2026-12-03)
    pub mortar: i64,
    /// The chain whip grapple modifier between attacker and target (TO:AUE p.101): -2, else 0.
    pub grapple: i64,
    /// what AES in the left / right arm is worth, looked up once (`arm_aes`)
    pub aes: std::cell::OnceCell<[i64; 2]>,
}

pub fn tn_adjuster(b: &Battle, attacker: UnitId, target: UnitId, aim: Option<&str>, cover_modifier: i64) -> Adjuster {
    let a = &b.units[attacker];
    adjuster_with(b, attacker, target, aim, cover_modifier, has_targeting_computer(a), std::rc::Rc::new(weapon_locations(a)))
}

fn adjuster_with(b: &Battle, attacker: UnitId, target: UnitId, aim: Option<&str>, cover_modifier: i64, tc: bool, locs: std::rc::Rc<WeaponLocs>) -> Adjuster {
    Adjuster {
        attacker,
        stealth: if b.units[attacker].kind_data.is_some() || b.units[target].kind_data.is_some() { crate::infantry_fire::stealth(b, attacker, target) } else { equip::range_stealth_bonus(&b.units[target]) },
        size_relief: crate::infantry_fire::size_relief(b, attacker, target),
        aim: aim.map(|s| s.to_string()),
        aim_adjust: aim.map_or(0, |a| aimed_tn_adjust(a, cover_modifier, is_immobile(&b.units[target]))),
        aim_mobile: aim.is_some() && !is_immobile(&b.units[target]),
        tc,
        locs,
        underwater: None,
        c3: None,
        mortar: 0,
        grapple: crate::grapple::attack_modifier(b, attacker, target),
        aes: Default::default(),
    }
}

impl Adjuster {
    /// `arm_aes_modifier`, reading each arm's slots once (speed, 2026-12-22).
    fn arm_aes(&self, mech: &Mech, locations: &[String]) -> i64 {
        let arm = locations.first().and_then(|l| ARM_LOCATIONS.iter().position(|a| a == l));
        let got = match arm {
            Some(i) if locations.iter().all(|l| *l == locations[0]) => self.aes.get_or_init(|| ARM_LOCATIONS.map(|l| if arm_aes_working(mech, l) { -1 } else { 0 }))[i],
            _ => 0,
        };
        if crate::fasthash::check_caches() {
            assert_eq!(got, arm_aes_modifier(mech, locations), "an arm's AES changed under a shot's numbers (unit {})", self.attacker);
        }
        got
    }

    /// The weapon's change to the number, item by item (the owner, 2026-12-10: every separate item): `emit(label, value)` is called for each
    /// nonzero item, in the order they are added. `adjust` is their sum, so the two can never differ.
    pub fn parts(&self, b: &mut Battle, w: ItemId, bracket: Option<&str>, plan: Option<&ShotPlan>, emit: &mut dyn FnMut(&str, i64)) {
        let a = self.attacker;
        let empty: Vec<String> = Vec::new();
        let locs = self.locs.get(&w).unwrap_or(&empty);
        let mut put = |label: &str, v: i64| {
            if v != 0 {
                emit(label, v);
            }
        };
        put(
            "target's stealth armor at this range",
            match bracket {
                Some(br) if !br.is_empty() => self.stealth.iter().find(|(k, _)| *k == br).map_or(0, |(_, v)| *v),
                _ => 0,
            },
        );
        put("infantry against battle armor", self.size_relief);
        put("grappled by a chain whip", self.grapple);
        if b.units[a].infantry().is_some() {
            put("pop-up mine: its own number", crate::infantry_fire::mine_number(&b.units[a], w));
        }
        let wm = weapon_rules::weapon_tn_modifier(b, a, w, bracket);
        if wm != 0 {
            let label = format!("{}'s own modifier", b.units[a].items[w].name);
            put(&label, wm);
        }
        if b.units[a].proto().is_some() {
            put("damaged arm", crate::proto::arm_modifier(&b.units[a], weapon_locations(&b.units[a]).get(&w).map_or(&[], |v| v.as_slice())));
        }
        if self.mortar != 0 && adv::is_mortar(b, a, w) {
            put("mortar fired indirectly", self.mortar);
        }
        put("damaged arm actuators", arm_actuator_modifier(&b.units[a], locs));
        put("stabilizer hit: your movement counts twice", crate::vehicle_fire::stabilizer_modifier(&b.units[a], locs));
        put("arm AES", self.arm_aes(&b.units[a], locs));
        let aiming = self.aim.is_some() && match plan {
            Some(p) => fire_modes::aimable(b, a, w, p) && (!self.aim_mobile || (fire_modes::tc_eligible(b, a, w, p) && !weapon_rules::is_pulse(b, a, w))),
            None => !weapon_rules::is_cluster(b, a, w) && (!self.aim_mobile || (weapon_rules::targeting_computer_eligible(b, a, w) && !weapon_rules::is_pulse(b, a, w))),
        };
        if aiming {
            put(if self.aim_mobile { "aimed shot at a moving target (targeting computer)" } else { "aimed shot" }, self.aim_adjust);
        }
        let eligible = match plan {
            Some(p) => fire_modes::tc_eligible(b, a, w, p),
            None => weapon_rules::targeting_computer_eligible(b, a, w),
        };
        if self.tc && eligible && !(aiming && (self.aim_mobile || self.aim.as_deref() == Some("Head") || weapon_rules::is_pulse(b, a, w))) {
            put("targeting computer", -1);
        }
        // C3 (p.198): the range modifier is read at the closest network member's distance, the weapon still in range at its
        // own; hostile ECM adds +1 for each bracket C3 gained (p.199)
        if let (Some((c3_distance, ecm)), Some(br)) = (self.c3, bracket) {
            let rank = |s: &str| match s {
                "short" => Some(crate::combat::RANGE_MOD_SHORT),
                "medium" => Some(crate::combat::RANGE_MOD_MEDIUM),
                "long" => Some(crate::combat::RANGE_MOD_LONG),
                _ => None,
            };
            if let (Some(own), Some(net)) = (rank(br), weapon_selection::range_bracket(b, a, w, c3_distance).and_then(rank)) {
                if net < own {
                    put("C3 network range", -(own - net));
                    if ecm {
                        put("enemy ECM on the C3 link", (own - net) / (crate::combat::RANGE_MOD_MEDIUM - crate::combat::RANGE_MOD_SHORT));
                    }
                }
            }
        }
        if let Some(under) = &self.underwater {
            if under.contains(&w) {
                if let Some(br) = bracket {
                    put("firing from under water", water::underwater_bracket_tn(br));
                }
            }
        }
    }
}

impl TnAdjust for Adjuster {
    fn adjust(&self, b: &mut Battle, w: ItemId, bracket: Option<&str>, plan: Option<&ShotPlan>) -> i64 {
        let mut tn = 0;
        self.parts(b, w, bracket, plan, &mut |_, v| tn += v);
        tn
    }
    fn underwater_ids(&self) -> Option<&HashSet<ItemId>> {
        self.underwater.as_ref()
    }
}

/// water.range_adjuster: marks the weapons in submerged locations on the adjuster.
pub fn with_range_adjuster(mut adj: Adjuster, attacker: &Mech, a_state: &str) -> Adjuster {
    adj.underwater = water::submerged_weapon_ids(attacker, &adj.locs, a_state);
    adj
}

/// (TN, weapon, note) of the easiest standard ranged attack with one of `weapons` from where the attacker stands, or
/// None when none can be made (TAG's use).
pub fn single_attack_tn(b: &mut Battle, attacker: UnitId, target: UnitId, weapons: &[ItemId], at_hex: bool) -> Option<(i64, ItemId, String)> {
    let (tns, distance, cond_note) = weapon_attack_tns(b, attacker, target, weapons, at_hex)?;
    let mut best: Option<(i64, ItemId, String)> = None;
    for (w, tn) in tns {
        if best.as_ref().is_none_or(|x| tn < x.0) {
            best = Some((tn, w, format!("range {}{}", distance, if cond_note.is_empty() { String::new() } else { format!(", {}", cond_note) })));
        }
    }
    best
}

/// The parts of `weapon_attack_tns`'s number for one weapon, named, in the order they are added (they sum to that number);
/// None when that weapon cannot make the attack. For a person's report (TAG's line, bug B16): read only, nothing rolled.
pub fn weapon_attack_parts(b: &mut Battle, attacker: UnitId, target: UnitId, w: ItemId, at_hex: bool) -> Option<Vec<(String, i64)>> {
    use crate::tn_parts as tp;
    let (tns, distance, _) = weapon_attack_tns(b, attacker, target, &[w], at_hex)?;
    let tn = tns.first()?.1;
    let a_hex = hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
    let t_hex = hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap();
    let heights = (los_height(&b.units[attacker]), los_height(&b.units[target]));
    let trace = trace_los_path(a_hex, t_hex, &b.board, heights.0, heights.1).unwrap();
    let cover = if at_hex { 0 } else { trace.steps.last().unwrap().partial_cover };
    let mut p: tp::Parts = vec![("gunnery skill".to_string(), b.units[attacker].gunnery)];
    let a = &b.units[attacker];
    tp::put(&mut p, &tp::you_moved(a), combat::amm_of(a, &a.move_mode));
    if at_hex {
        tp::put(&mut p, "a hex is an immobile target", IMMOBILE_TMM);
    } else {
        tp::put(&mut p, "target's movement", target_tmm(&b.units[target]));
    }
    // a hex as the target: the terrain in the target's own hex adds nothing (p.66)
    let terrain = tp::los_parts(&trace, b, true);
    p.extend(terrain.into_iter().filter(|(l, _)| !(at_hex && l.ends_with("in the target's hex"))));
    tp::put(&mut p, "your heat", b.units[attacker].heat_fire_modifier);
    tp::put(&mut p, "your own stealth equipment", equip::own_attack_modifier(&b.units[attacker]));
    let cond = tp::condition_parts(b, attacker);
    p.extend(cond);
    if !at_hex {
        let t = &b.units[target];
        tp::put(&mut p, equip::hidden_by(t), equip::void_signature_modifier(t, None, None));
        tp::put(&mut p, "target is prone", prone_target_modifier(t, distance));
    }
    let rm = weapon_selection::weapon_range_mod(b, attacker, w, distance).unwrap_or(0);
    let br = weapon_selection::range_bracket(b, attacker, w, distance);
    let band = match br { Some("medium") => combat::RANGE_MOD_MEDIUM, Some("long") => combat::RANGE_MOD_LONG, _ => combat::RANGE_MOD_SHORT };
    tp::put(&mut p, match br { Some("medium") => "medium range", Some("long") => "long range", _ => "short range" }, band);
    tp::put(&mut p, "inside the weapon's minimum range", rm - band);
    let a_water = water::state(b, attacker);
    let adjust = with_range_adjuster(tn_adjuster(b, attacker, target, None, cover), &b.units[attacker], a_water);
    let mut own: Vec<(String, i64)> = Vec::new();
    adjust.parts(b, w, br, None, &mut |l, v| own.push((l.to_string(), v)));
    p.extend(own);
    tp::put(&mut p, "area weapon against an immobile hex", if at_hex && wp::is_art_cannon(b, attacker, w) { -IMMOBILE_TMM } else { 0 });
    Some(tp::close(p, tn, "other"))
}

/// The standard ranged attack TN of each of `weapons` that could fire at the target from where the attacker stands, in
/// the given order (a weapon out of range, out of arc or otherwise unable is left out), with the range and the firing
/// conditions' note; None when no attack can be made at all (no line of sight, or the attacker cannot fire). `at_hex`:
/// aimed at the hex (no target movement, prone or partial cover modifier). Shared by `single_attack_tn` (TAG) and the
/// Princess / CASPAR deployment's damage estimate (`princess_deploy`, MegaMek's getDeployDamage).
pub fn weapon_attack_tns(b: &mut Battle, attacker: UnitId, target: UnitId, weapons: &[ItemId], at_hex: bool) -> Option<(Vec<(ItemId, i64)>, i64, String)> {
    weapon_attack_tns_by(b, attacker, target, weapons, at_hex, None)
}

/// What a unit fires with, wherever it stands and whatever it fires at: it changes only with damage or a turned turret.
#[derive(Clone, Debug, PartialEq)]
pub struct Gunner {
    pub weapons: Vec<ItemId>,
    locs: std::rc::Rc<WeaponLocs>,
    legs: Vec<(String, i64)>,
    tc: bool,
}

impl Gunner {
    pub fn of(m: &Mech) -> Gunner {
        Gunner { weapons: get_weapons(m), locs: std::rc::Rc::new(weapon_locations(m)), legs: arcs::leg_offsets(m), tc: has_targeting_computer(m) }
    }
}

/// `weapon_attack_tns`, with the attacker's `Gunner` when the caller keeps it (a bot that tries many places and torso twists).
pub fn weapon_attack_tns_by(b: &mut Battle, attacker: UnitId, target: UnitId, weapons: &[ItemId], at_hex: bool, gunner: Option<&Gunner>) -> Option<(Vec<(ItemId, i64)>, i64, String)> {
    let a_hex = hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
    let t_hex = hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap();
    let own_hex = a_hex == t_hex || crate::hybrid_buildings::same_hex(b, attacker, target);
    if own_hex && b.units[attacker].infantry().is_none() || !at_hex && crate::tow::in_the_way(b, attacker, target) {
        return None;
    }
    let heights = (los_height(&b.units[attacker]), los_height(&b.units[target]));
    let trace = trace_los_path(a_hex, t_hex, &b.board, heights.0, heights.1).unwrap();
    let cover = if at_hex { 0 } else { trace.steps.last().unwrap().partial_cover };
    let conditions = firing_conditions(b, attacker);
    if !trace.result.los || conditions.is_none() {
        return None;
    }
    let (cond_mod, unavailable, cond_note) = conditions.unwrap();
    let a_water = water::fire_state(b, attacker);
    let t_water = water::fire_state(b, target);
    let read;
    let gunner = match gunner {
        Some(g) => g,
        None => {
            read = Gunner::of(&b.units[attacker]);
            &read
        }
    };
    let blocked = water::blocked_weapon_ids(&b.units[attacker], &gunner.weapons, &gunner.locs, a_water, t_water, false)?;
    let a_facing = hex_geometry::compass_to_facing(&b.units[attacker].facing).unwrap();
    let key = arcs::key_for(&arcs::arcs_between(a_hex, t_hex), a_facing, &arcs::current_action(&b.units[attacker]), &gunner.legs);
    let mut unavailable = unavailable;
    unavailable.extend(blocked);
    if trace.own_cover {
        unavailable.extend(leg_weapons(&b.units[attacker]));
    }
    if own_hex {
        unavailable.extend(crate::infantry_fire::barred_here(&b.units[attacker]));
    }
    unavailable.extend(arcs::unavailable(&b.units[attacker], &gunner.weapons, &gunner.locs, &key));
    unavailable.extend(shielded_weapon_ids(&b.units[attacker]));
    unavailable.extend(crate::grapple::blocked_weapon_ids(b, attacker, target));
    let distance = hex_distance(a_hex, t_hex);
    // AIMED AT THE HEX (Core p.64-66): a hex is an immobile target (-4), and the terrain in the target hex adds nothing (its woods
    // and smoke come back out of the line-of-sight sum); area-effect weapons never take the -4 (p.180). Engine pass, 2026-11-24
    // (the owner's session 35 work order): before this, a TAG aimed at a hex had no -4 and paid for the woods it stood in.
    let los_mod = if at_hex { trace.result.modifier - trace.steps.last().map_or(0, |st| st.woods_contrib) } else { trace.result.modifier };
    let own = if at_hex {
        IMMOBILE_TMM
    } else {
        target_tmm(&b.units[target]) + equip::void_signature_modifier(&b.units[target], None, None) + prone_target_modifier(&b.units[target], distance)
    };
    let a = &b.units[attacker];
    let pre_tn = a.gunnery + combat::amm_of(a, &a.move_mode) + los_mod + a.heat_fire_modifier + equip::own_attack_modifier(a) + cond_mod + own;
    let adjust = with_range_adjuster(adjuster_with(b, attacker, target, None, cover, gunner.tc, gunner.locs.clone()), &b.units[attacker], a_water);
    let mut tns = Vec::new();
    for &w in weapons {
        let rm = weapon_selection::weapon_range_mod(b, attacker, w, distance);
        if unavailable.contains(&w) || rm.is_none() {
            continue;
        }
        let br = weapon_selection::range_bracket(b, attacker, w, distance);
        let area_fix = if at_hex && wp::is_art_cannon(b, attacker, w) { -IMMOBILE_TMM } else { 0 };
        let n = pre_tn + rm.unwrap() + adjust.adjust(b, w, br, None) + area_fix;
        tns.push((w, crate::infantry_fire::flat_number(&b.units[attacker], w).unwrap_or(n)));
    }
    Some((tns, distance, cond_note))
}

/// True when some weapon of the attacker could fire at the target, with any torso twist / arm flip it may declare.
pub fn weapons_can_bear(b: &Battle, attacker: UnitId, target: UnitId) -> bool {
    let a_hex = hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
    let t_hex = hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap();
    if a_hex == t_hex || crate::hybrid_buildings::same_hex(b, attacker, target) {
        return b.units[attacker].infantry().is_some();
    }
    let a = &b.units[attacker];
    let pair = arcs::arcs_between(a_hex, t_hex);
    let choices = arcs::arc_keys(&pair, hex_geometry::compass_to_facing(&a.facing).unwrap(), &arcs::arc_options(a, "ranged"), &arcs::leg_offsets(a));
    let total = get_weapons(a).len();
    choices.iter().any(|(key, _)| arc_unavailable(a, key).len() < total)
}

// =============================================================================================================
// Resolution
// =============================================================================================================
pub fn damage_type_for(b: &mut Battle, u: UnitId, w: ItemId) -> DamageType {
    match b.units[u].items[w].damage_type.as_deref() {
        Some("Energy") => DamageType::Energy,
        Some("Ballistic") => DamageType::Ballistic,
        Some("Missile") => DamageType::Missile,
        _ => stub_unknown_damage_type(b, u, w),
    }
}

fn stub_unknown_damage_type(b: &mut Battle, u: UnitId, w: ItemId) -> DamageType {
    let name = b.cfg.s("STUB_UNKNOWN_DAMAGE_TYPE").to_string();
    let dt = DamageType::from_name(&name);
    let wn = b.units[u].items[w].name.clone();
    b.warn_stub("unknown_damage_type", &format!("{} has damage_type null - treated as {}", wn, dt.name()));
    dt
}

pub fn has_heat_dissipating_armor(m: &Mech) -> bool {
    m.armor_type.values().any(|t| *t == ArmorType::HeatDissipating)
}

/// Heat-dissipating armor (p.202): damage from a heat-causing weapon to a location armored with it is halved, rounding up.
fn heat_armor_damage(b: &mut Battle, target: UnitId, loc: &str, damage: i64, heat_weapon: bool) -> i64 {
    if heat_weapon && b.units[target].armor_type.get(loc) == Some(&ArmorType::HeatDissipating) && damage != 0 {
        let halved = -((-damage).div_euclid(2));
        b.log(format!("      Heat-dissipating armor at {}: {} -> {} (p.202).", loc, damage, halved));
        return halved;
    }
    damage
}

/// Weapons behind a raised shield this phase (p.195): none of them fires, rear-mounted ones aside.
pub fn shielded_weapon_ids(mech: &Mech) -> HashSet<ItemId> {
    let blocked = gear::raised_blocks(mech);
    if blocked.is_empty() {
        return HashSet::default();
    }
    let locs = weapon_locations(mech);
    get_weapons(mech).into_iter().filter(|w| locs.get(w).is_some_and(|l| l.iter().any(|x| blocked.contains(x))) && !mech.items[*w].rear_mounted).collect()
}

/// Damage that reaches `loc` after the target's shield (p.195) and then its heat-dissipating armor (p.202).
fn protected(b: &mut Battle, target: UnitId, loc: &str, damage: i64, side: &str, heat_weapon: bool) -> i64 {
    let d = gear::shield_absorb(b, target, loc, damage, side);
    heat_armor_damage(b, target, loc, d, heat_weapon)
}

fn d6(b: &mut Battle, n: i64) -> i64 {
    (0..n).map(|_| b.pick_number(6)).sum()
}

/// A heat-causing weapon's hit (flamers, plasma): outside heat on the target (at most 15 a turn) in its Heat Phase.
pub fn target_heat(b: &mut Battle, target: UnitId, attacker: UnitId, weapon: ItemId) {
    let mut roll = |b: &mut Battle, n: i64| d6(b, n);
    let got = wp::target_heat(b, attacker, weapon, &mut roll);
    let wn = b.units[attacker].items[weapon].name.clone();
    let tn = b.units[target].side_name.clone().unwrap_or_default();
    if got != 0 && has_heat_dissipating_armor(&b.units[target]) {
        b.log(format!("      {}: heat-dissipating armor - no heat to {} (p.202).", wn, tn));
        return;
    }
    if got != 0 {
        let t = &mut b.units[target];
        t.outside_heat = Some(t.outside_heat.unwrap_or(0) + got);
        b.log(format!("      {}: +{} heat to {} (outside heat, p.102).", wn, got, tn));
    }
}

/// hit-location roll, head-hit pilot damage, floating TAC on a 2, then apply_damage(). Returns the location struck.
#[allow(clippy::too_many_arguments)]
pub fn resolve_hit(b: &mut Battle, target: UnitId, damage: i64, damage_type: DamageType, side: &str, tag: &str, reroll_legs: bool, cover: Cover, heat_weapon: bool) -> Option<String> {
    if b.units[target].vehicle().is_some() {
        return Some(crate::vehicle_crits::strike(b, target, damage, damage_type, side, tag, crate::vehicle_crits::Shot { armor_piercing: b.shot_ap, torpedo: b.shot_torpedo }));
    }
    if b.units[target].infantry().is_some() {
        return crate::infantry_fire::struck(b, target, damage, damage_type, tag, heat_weapon);
    }
    if b.units[target].proto().is_some() {
        return crate::proto::strike(b, target, damage, damage_type, tag, false);
    }
    let armor_field = if side == "rear" { "rear_armor" } else { "armor" };
    if cover == Cover::Kick {
        let loc = crate::physical::location(b, "kick", side, target);
        b.log(format!("      {}Kick Location Table ({}; legs only under water, p.67): {}.", tag, side, loc));
        let d = protected(b, target, &loc, damage, side, heat_weapon);
        apply_damage(b, target, &loc, Num::I(d), armor_field, damage_type);
        return Some(loc);
    }
    let mut loc_roll = b.roll_2d6();
    let mut loc = resolve_hit_location(b, target, loc_roll, side);
    b.log(format!("      {}Hit location roll {} ({} table): {}.", tag, loc_roll, side, loc));
    while reroll_legs && b.units[target].leg_locations.contains(&loc) {
        loc_roll = b.roll_2d6();
        loc = resolve_hit_location(b, target, loc_roll, side);
        b.log(format!("      {}Legs behind partial cover - re-rolled {}: {}.", tag, loc_roll, loc));
    }
    if cover.truthy() && b.units[target].leg_locations.contains(&loc) {
        b.log(format!("      {}Leg hit strikes the partial cover - no damage (p.66).", tag));
        crate::buildings::cover_struck(b, target, damage);
        return None;
    }
    if b.buildings.shooter.is_some() && b.units[target].leg_locations.contains(&loc) {
        crate::buildings::leg_hit_uncovered(b, target);
    }
    let damage = crate::anti_mech::share_hit(b, target, &loc, side.starts_with("rear"), damage, damage_type);
    if damage == 0 {
        return Some(loc);
    }
    if loc == "Head" && head_hit_hurts_pilot(&b.units[target]) {
        pilot_hit(&mut b.units[target], 1, true);
        b.pilot_hit_ev(target, "head hit");
        let ph = b.units[target].pilot_hits;
        b.log(format!("      Head hit - pilot takes 1 hit ({}/6), regardless of armor.", ph));
    }
    let floating = b.cfg.b("FLOATING_CRITICALS");
    // (the first roll's location may already be destroyed: the re-roll says where the shot goes, Core p.95; code review B10)
    if loc_roll == 2 && floating {
        b.log("      Roll of 2 - Through-Armor Critical (floating) triggered.");
        let tac_side = side;
        let mut tac_roll = b.roll_2d6();
        let mut tac_loc = resolve_hit_location(b, target, tac_roll, tac_side);
        let tac_armor_field = if tac_side == "rear" { "rear_armor" } else { "armor" };
        b.log(format!("      Floating TAC re-roll: {} -> {}", tac_roll, tac_loc));
        while cover.truthy() && b.units[target].leg_locations.contains(&tac_loc) {
            tac_roll = b.roll_2d6();
            tac_loc = resolve_hit_location(b, target, tac_roll, tac_side);
            b.log(format!("      Legs behind partial cover - re-rolled {}: {}.", tac_roll, tac_loc));
        }
        if tac_loc == "Head" && head_hit_hurts_pilot(&b.units[target]) {
            pilot_hit(&mut b.units[target], 1, true);
        b.pilot_hit_ev(target, "head hit");
            let ph = b.units[target].pilot_hits;
            b.log(format!("      Head hit - pilot takes 1 hit ({}/6), regardless of armor.", ph));
        }
        // the critical goes where the damage lands: inward past locations already destroyed (p.94), and it passes inward again if
        // this hit destroys that location (as the standard TAC below; code review 2026-12-11, B10)
        let mut crit_loc = tac_loc.clone();
        while b.units[target].locations[crit_loc.as_str()].destroyed {
            match transfer_of(&b.units[target], &crit_loc) {
                Some(n) => crit_loc = n.to_string(),
                None => break,
            }
        }
        let d = protected(b, target, &tac_loc, damage, tac_side, heat_weapon);
        let armor_before = armor_left(b, target, &crit_loc, tac_armor_field);
        apply_damage(b, target, &tac_loc, Num::I(d), tac_armor_field, damage_type);
        b.log(format!("      Additional critical hit due to TAC{}.", if crit_loc != tac_loc { format!(" (at {}: {} was already destroyed)", crit_loc, tac_loc) } else { String::new() }));
        // a floating critical aimed at a location a shield protects is dealt to the shield instead (Core p.196)
        if gear::floating_crit(b, target, &crit_loc) {
            return Some(tac_loc);
        }
        let destroyed = b.units[target].locations[crit_loc.as_str()].destroyed;
        tac_check(b, target, &crit_loc, damage_type, destroyed, armor_before, d);
        return Some(tac_loc);
    }
    let mut tac_loc: Option<String> = None;
    if loc_roll == 2 && !floating && damage >= 1 {
        let mut t = Some(loc.clone());
        while let Some(l) = &t {
            if b.units[target].locations[l.as_str()].destroyed {
                t = transfer_of(&b.units[target], l).map(|s| s.to_string());
            } else {
                break;
            }
        }
        tac_loc = t;
    }
    let d = protected(b, target, &loc, damage, side, heat_weapon);
    // the armor standing when the hit is applied decides the armor-type effects on a TAC (p.201: "at the time the hit is applied")
    let armor_before = tac_loc.as_ref().map(|tl| armor_left(b, target, tl, armor_field)).unwrap_or(Num::I(0));
    apply_damage(b, target, &loc, Num::I(d), armor_field, damage_type);
    if let Some(tl) = tac_loc {
        b.log(format!("      Roll of 2 - Through-Armor Critical: extra critical-hit check at {}.", tl));
        let destroyed = b.units[target].locations[tl.as_str()].destroyed;
        tac_check(b, target, &tl, damage_type, destroyed, armor_before, d);
    }
    Some(loc)
}

/// Armor standing at `loc` on the struck side (rear armor on a rear hit to a torso).
fn armor_left(b: &Battle, target: UnitId, loc: &str, armor_field: &str) -> Num {
    let st = &b.units[target].locations[loc];
    if armor_field == "rear_armor" && st.rear_armor.is_some() { st.rear_armor.unwrap() } else { st.armor }
}

/// The Through-Armor Critical's own critical-hit check at `loc` (p.91). `armor_before` is the armor standing when the hit was
/// applied and `dmg` the damage dealt: armor-type effects ask about that moment, not the armor left after the hit.
pub fn tac_check(b: &mut Battle, target: UnitId, loc: &str, damage_type: DamageType, location_destroyed: bool, armor_before: Num, dmg: i64) {
    let armor_type = if crate::armor_rules::ignores_armor_type(damage_type) { ArmorType::Standard } else { *b.units[target].armor_type.get(loc).unwrap_or(&ArmorType::Standard) };
    let present = armor_before > Num::I(0);
    if crate::armor_rules::ignores_tac(armor_type, present) {
        b.log(format!("      Anti-penetrative ablation armor at {}: the through-armor critical is ignored (p.201).", loc));
        return;
    }
    // ferro-lamellor (p.202): an attack cut to zero damage cannot make a through-armor critical
    if present && crate::armor_rules::effective_damage(armor_type, damage_type, Num::I(dmg), armor_before) <= Num::I(0) {
        b.log(format!("      Damage reduced to zero by {} armor at {}: no through-armor critical (p.202).", armor_type.name(), loc));
        return;
    }
    let modifier = crate::armor_rules::crit_roll_modifier(b.units[target].structure_type, Some(armor_type), present);
    check_critical(b, target, loc, location_destroyed, modifier);
}

/// One hit of an ordinary attack: a flat hit, or a Cluster Hits Table roll and one hit per damage group. (HYBRID_BUILDINGS: a building's walls keep a part
/// of it from infantry inside.)
pub fn resolve_one_attack(b: &mut Battle, attacker: UnitId, target: UnitId, attack: &DeclaredAttack) {
    let area = attack.fire.as_ref().is_some_and(|p| p.kind == "artillery") || wp::is_art_cannon(b, attacker, attack.weapon);
    crate::hybrid_buildings::attack_begins(b, attacker, target, area);
    resolve_hit_of(b, attacker, target, attack);
    crate::hybrid_buildings::attack_ends(b);
}

fn resolve_hit_of(b: &mut Battle, attacker: UnitId, target: UnitId, attack: &DeclaredAttack) {
    let w = attack.weapon;
    let wname = b.units[attacker].items[w].name.clone();
    let tname = b.units[target].side_name.clone().unwrap_or_default();
    // NEMESIS PODS (Core p.194): the missiles strike a friendly 'Mech tagged by an enemy Nemesis pod on the line instead
    if let Some(m) = attack.fire.as_ref().map(|f| f.munition().to_string()) {
        if let Some(pull) = electronics::nemesis_redirect(b, attacker, target, &m) {
            let nem = match pull {
                electronics::NemesisPull::Unit(u) => u,
                electronics::NemesisPull::Hex(h) => {
                    // a Nemesis pod lying in a hex (the owner, 2026-12-12, a forum ruling: electronics.rs `HexPod`): the missiles go into the ground there
                    b.log(format!("    {}: a Nemesis pod lying in hex {} (on the line to {}) draws the missiles - they strike the ground there: no effect (p.194).", wname, h, tname));
                    return;
                }
            };
            let nname = b.units[nem].side_name.clone().unwrap_or_default();
            b.log(format!("    {}: a Nemesis pod on {} (on the line to {}) draws the missiles - they strike {} instead (p.194).", wname, nname, tname, nname));
            let facing = hex_geometry::compass_to_facing(&b.units[nem].facing).unwrap();
            let a_hex = hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
            let n_hex = hex_geometry::parse_hex_label(b.units[nem].hex.as_deref().unwrap()).unwrap();
            let side = attack_side_on(b, nem, a_hex, n_hex, facing, standing(), standing()).to_string();
            let redirected = DeclaredAttack { target: nem, side, cover: Cover::No, ams: None, apds: None, screen: 0, aimed_at: None, ..attack.clone() };
            resolve_one_attack(b, attacker, nem, &redirected);
            return;
        }
    }
    crate::infantry_fire::new_attack(b, target);
    if crate::infantry_fire::gun(&b.units[attacker], w).is_some() && !wp::is_arrow(b, attacker, w) {
        crate::infantry_fire::volley(b, attacker, target, attack);
        return;
    }
    if electronics::is_narc(b, attacker, w) {
        resolve_pod(b, attacker, target, attack);
        return;
    }
    let plan = attack.fire.clone().unwrap_or_else(ShotPlan::plain);
    if b.units[target].tracks_heat() {
        target_heat(b, target, attacker, w);
    }
    let tag_hex = b.units[target].tag_designated.as_deref() == Some("hex");
    if plan.kind == "homing" && tag_hex {
        b.log(format!("    {} homing missile hits the TAG-designated hex: {} area-effect damage to {} in it (p.190).", wname, wp::HOMING_AE, tname));
        b.ev("HOMING_HIT").unit(attacker).other(target).sub("hex").what(&wname).dmg(wp::HOMING_AE as f64).emit(b);
        homing_blast(b, attacker, target);
        resolve_area(b, target, wp::HOMING_AE, &attack.side, attack.cover);
        return;
    }
    if plan.kind == "homing" {
        let dmg = wp::homing_damage(b, attacker, w);
        b.log(format!("    {} homing missile hits the TAG-designated {}: {} direct-fire ballistic damage (p.190):", wname, tname, dmg));
        b.ev("HOMING_HIT").unit(attacker).other(target).sub("mech").what(&wname).dmg(dmg as f64).emit(b);
        homing_blast(b, attacker, target);
        resolve_hit(b, target, dmg, DamageType::Ballistic, &attack.side, "", false, attack.cover, false);
        return;
    }
    if fire_modes::is_hex_effect(&plan) {
        let at = hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap();
        crate::hex_munitions::land(b, attacker, w, plan.munition(), at);
        return;
    }
    if plan.kind == "artillery" || wp::is_art_cannon(b, attacker, w) {
        let dmg = fire_modes::damage_per(b, attacker, w, &plan).unwrap_or(0);
        b.log(format!("    {} hits {}'s hex: {} area-effect damage (pp.182-183).", wname, tname, dmg));
        resolve_area(b, target, dmg, &attack.side, attack.cover);
        // the rest of the hex and the hexes next to it, friend or foe (pp.182-183; artillery.rs)
        let (from, at) = (hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap(), hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap());
        let splash = wp::splash(b, attacker, w);
        crate::artillery::wide_blast(b, attacker, w);
        crate::artillery::area_strike(b, attacker, from, at, dmg, splash, Some(target));
        return;
    }
    if b.units[target].is_platoon() {
        crate::infantry_fire::on_platoon(b, attacker, target, attack, &plan);
        return;
    }
    if !b.units[target].tracks_heat() && crate::vehicle_fire::plasma_hit(b, attacker, target, w, attack) {
        return;
    }
    if adv::is_nail_gun(b, attacker, w) {
        resolve_nail(b, target, attack, &wname);
        return;
    }
    let mut per = fire_modes::damage_per(b, attacker, w, &plan).unwrap_or(0);
    let inferno = fire_modes::is_inferno(&plan);
    if per == 0 && !inferno {
        b.log(format!("    {} hit - zero damage weapon, no damage resolution.", wname));
        return;
    }
    let side = attack.side.clone();
    let col = fire_modes::column(b, attacker, w, &plan);
    let streak = weapon_rules::is_streak(b, attacker, w) && plan.guidance.streak_lock;
    let mut modi = fire_modes::cluster_modifier(b, attacker, w, &plan);
    let pn = plan.note();
    let note = if pn.is_empty() { String::new() } else { format!(" ({})", pn) };
    let dtype = damage_type_for(b, attacker, w);
    let dtype = if plan.munition() == "ax" { DamageType::Acid } else { dtype };
    let engaged: Vec<ItemId> = [attack.ams, attack.apds].into_iter().flatten().collect();
    let screened = i64::from(attack.screen != 0);
    let tgt_name = |b: &Battle, i: ItemId| b.units[target].items[i].name.clone();
    // a chaff cloud over the target engages the hit as one more anti-missile system (TO:AUE p.111)
    let chaff = crate::chaff::engages(b, attacker, w, target);
    if chaff && col.is_none() {
        let die = b.pick_number(6);
        if die >= crate::ams::SINGLE_MISSILE_KILL {
            b.log(format!("    {} hit - the chaff cloud rolls 1D6 {}: missile destroyed, no damage (TO:AUE p.111).", wname, die));
            return;
        }
        b.log(format!("    {} hit - the chaff cloud rolls 1D6 {}: the missile gets through.", wname, die));
    }
    if screened > 0 && engaged.is_empty() && col.is_none() {
        // a single missile past a squad's APDS: destroyed on 4+ in its own hex, a point harder at 1-2 hexes and two at 3 (IO p.92)
        let die = b.pick_number(6);
        let need = crate::ams::SINGLE_MISSILE_KILL + if attack.screen <= -4 { 0 } else if attack.screen >= -1 { 2 } else { 1 };
        if die >= need {
            b.log(format!("    {} hit - a battle armor APDS rolls 1D6 {}: missile destroyed, no damage (IO p.92).", wname, die));
            return;
        }
        b.log(format!("    {} hit - a battle armor APDS rolls 1D6 {}: the missile gets through.", wname, die));
    }
    if !engaged.is_empty() && col.is_none() {
        for system in &engaged {
            let die = b.pick_number(6);
            let sn = tgt_name(b, *system);
            if die >= crate::ams::SINGLE_MISSILE_KILL {
                b.log(format!("    {} hit - {} rolls 1D6 {}: missile destroyed, no damage (p.206).", wname, sn, die));
                return;
            }
            b.log(format!("    {} hit - {} rolls 1D6 {}: the missile gets through.", wname, sn, die));
        }
    }
    if attack.aimed_at.is_some() {
        resolve_aimed_hit(b, attacker, target, w, per, dtype, &side, attack);
        return;
    }
    let Some(col) = col else {
        per = equip::blue_shield_damage(b, target, attacker, w, per);
        b.log(format!("    {} hit for {}{}:", wname, per, note));
        let hc = wp::heat_causing(b, attacker, w);
        resolve_hit(b, target, per, dtype, &side, "", false, attack.cover, hc);
        return;
    };
    if col == 0 {
        b.log(format!("    {} hit - no guns left to fire.", wname));
        return;
    }
    let mut names: Vec<String> = engaged.iter().map(|i| tgt_name(b, *i)).collect();
    if chaff {
        names.push("chaff cloud".to_string());
    }
    if screened > 0 {
        names.push("battle armor APDS".to_string());
    }
    let n_engaged = engaged.len() as i64 + chaff as i64 + screened;
    let mut swarm_attacking: Option<i64> = None;
    let names = names.join(" + ");
    let hits: i64;
    if streak && n_engaged > 0 {
        let result = 2.max(12 - crate::ams::STREAK_CUT * n_engaged);
        hits = cluster_hits_count(b, col, result).unwrap();
        b.log(format!("    {} hit: Streak engaged by {} - result {} on the {}-column table -> {} connect ({} dmg).", wname, names, result, col, hits, hits * per));
    } else if streak {
        hits = col;
        b.log(format!("    {} hit: Streak - all {} missiles hit ({} dmg).", wname, hits, hits * per));
    } else if n_engaged > 0 && crate::tac_munitions::is_swarm(plan.munition()) && crate::tac_munitions::swarm_works(b, attacker, target, plan.munition()) {
        // SWARM against an anti-missile system (TO:AUE p.183): no -4; the number that attack this target comes off the table first (the rest fly on),
        // then 8 on THAT column (12 less 4 for each system)
        let raw = b.roll_2d6();
        let attacking = cluster_hits_count(b, col, 2.max(12.min(raw + modi))).unwrap();
        let result = crate::ams::fixed_result(n_engaged);
        hits = result.map_or(0, |r| cluster_hits_count(b, attacking, r).unwrap());
        let result = result.map_or("below 2".to_string(), |r| r.to_string());
        swarm_attacking = Some(attacking);
        b.log(format!("    {} hit: swarm, cluster roll {} on the {}-column -> {} attack this target; {} engages: result {} on the {}-column -> {} connect ({} dmg).", wname, raw, col, attacking, names, result, attacking, hits, hits * per));
    } else if n_engaged > 0 {
        let raw = b.roll_2d6();
        modi += crate::ams::CLUSTER_MODIFIER * (n_engaged - screened) + attack.screen;
        if raw + modi < 2 {
            b.log(format!("    {} hit: cluster roll {} {:+} (AMS {}){} = {} - below 2, every missile destroyed, no damage.", wname, raw, modi, names, note, raw + modi));
            return;
        }
        hits = cluster_hits_count(b, col, 12.min(raw + modi)).unwrap();
        b.log(format!("    {} hit: cluster roll {} {:+} (AMS {}){} on the {}-column table -> {} connect ({} dmg).", wname, raw, modi, names, note, col, hits, hits * per));
    } else {
        let raw = b.roll_2d6();
        let cluster_roll = 2.max(12.min(raw + modi));
        hits = cluster_hits_count(b, col, cluster_roll).unwrap();
        b.log(format!(
            "    {} hit: cluster roll {}{}{} on the {}-column table -> {} connect ({} dmg).",
            wname,
            raw,
            if modi != 0 { format!(" {:+}", modi) } else { String::new() },
            note,
            col,
            hits,
            hits * per
        ));
    }
    if inferno && b.units[target].vehicle().is_some() {
        crate::vehicle_crits::inferno_hit(b, target, hits, &side);
        return;
    }
    if inferno && b.units[target].proto().is_some() {
        crate::proto::infernos(b, target, hits);
        return;
    }
    if inferno && b.units[target].is_suits() {
        let hits = crate::hybrid_buildings::between(b, target).map_or(hits, |w| crate::hybrid_buildings::through(hits as f64, w.share)); // (TW p.142)
        crate::infantry_fire::infernos_on_suits(b, target, hits);
        return;
    }
    if inferno {
        adv::inferno_hit(b, target, hits, &format!("{} infernos", wname), has_heat_dissipating_armor(&b.units[target]));
        return;
    }
    // TACTICAL OPERATIONS ROUNDS (tac_munitions.rs): a magnetic pulse does no damage; tandem charges check for a critical per warhead
    if plan.munition() == "magnetic_pulse" {
        crate::tac_munitions::magnetic_pulse_hit(b, target, hits, per);
        return;
    }
    if plan.munition() == "tandem" {
        crate::tac_munitions::tandem_hits(b, target, hits, per, dtype, &side, attack.cover);
        return;
    }
    if plan.kind == "imp" {
        let turn = b.units[attacker].turn_number;
        adv::imp_hit(b, target, hits, turn, has_heat_dissipating_armor(&b.units[target]));
    }
    let total = hits * per;
    if wp::is_mga(b, attacker, w) {
        let loc = resolve_hit(b, target, per, dtype, &side, "Array: ", false, attack.cover, false);
        for _ in 0..(hits - 1) {
            if loc.is_none() || b.units[target].destroyed {
                break;
            }
            let l = loc.as_ref().unwrap().clone();
            if crate::hybrid_buildings::held_up(b, target, per, dtype) {
                continue;
            }
            if b.units[target].infantry().is_some() {
                // the array strikes one trooper; what is over when that one is dead is lost (TW pp.137, 219)
                if !crate::infantry::suit_alive(&b.units[target], crate::infantry::suit_number(&l)) {
                    break;
                }
                crate::infantry::hurt_suit(b, target, crate::infantry::suit_number(&l), per, dtype);
                continue;
            }
            if b.units[target].vehicle().is_some() {
                crate::vehicle_crits::strike_at(b, target, &l, crate::vehicle_tables::Extra::None, per, dtype, &side, Default::default());
                continue;
            }
            if l == "Head" && head_hit_hurts_pilot(&b.units[target]) {
                pilot_hit(&mut b.units[target], 1, true);
        b.pilot_hit_ev(target, "head hit");
            }
            let d = protected(b, target, &l, per, &side, false);
            apply_damage(b, target, &l, Num::I(d), if side == "rear" { "rear_armor" } else { "armor" }, dtype);
        }
        return;
    }
    // follow-the-leader missiles all strike one location instead of 5-point groups (TO:AUE p.180), unless they flew as plain LRMs in ECM
    if plan.munition() == "ftl" && total > 0 && !crate::electronics::ftl_plain(b, attacker, target) {
        resolve_hit(b, target, total, dtype, &side, "FTL: ", false, attack.cover, false);
        return;
    }
    let size = fire_modes::grouping(b, attacker, w, &plan);
    // SEMI-GUIDED missiles at a TAG-designated target ignore partial cover (Core p.193), so a leg hit is not lost to it (the partial-cover leg
    // rule, p.66; the owner, 2026-12-12). Unlike the line's to-hit part (`electronics::semi_guided_relief`), this reaches the location roll.
    let cover = if plan.munition() == "semiguided" && b.units[target].tag_designated.is_some() && attack.cover == Cover::Partial && !crate::buildings::half_inside(b, target) { Cover::No } else { attack.cover };
    apply_groups(b, target, total, size, dtype, &side, cover, "");
    // SWARM (TO:AUE p.183): the missiles that did not hit go on to the next unit
    if crate::tac_munitions::is_swarm(plan.munition()) && col > swarm_attacking.unwrap_or(hits) && crate::tac_munitions::swarm_works(b, attacker, target, plan.munition()) {
        crate::tac_munitions::swarm_on(b, attacker, w, target, attack.tn, col - swarm_attacking.unwrap_or(hits), modi, per, &plan, attack.cover);
    }
}

/// A nail / rivet gun hit (MegaMek's rule): 1D6 to a location with no armor left.
fn resolve_nail(b: &mut Battle, target: UnitId, attack: &DeclaredAttack, wname: &str) {
    let side = attack.side.as_str();
    if b.units[target].infantry().is_some() {
        let dmg = b.pick_number(adv::NAIL_DIE);
        b.log(format!("    {} hit for {}.", wname, dmg));
        crate::infantry_fire::struck(b, target, dmg, DamageType::Ballistic, "", false);
        return;
    }
    if b.units[target].vehicle().is_some() {
        let roll = b.roll_2d6();
        let (loc, _) = crate::vehicle_crits::locate(b, target, roll, side, "");
        if b.units[target].locations[&loc].armor > Num::I(0) {
            b.log(format!("      {} still has armor - the nails do nothing (MegaMek: armor BAR 5+).", loc));
            return;
        }
        let dmg = b.pick_number(adv::NAIL_DIE);
        crate::vehicle_crits::strike_at(b, target, &loc, crate::vehicle_tables::Extra::None, dmg, DamageType::Ballistic, side, Default::default());
        return;
    }
    let mut field = if side == "rear" { "rear_armor" } else { "armor" };
    let loc_roll = b.roll_2d6();
    let near = b.units[target].proto().map(|_| crate::proto::location_for(&b.units[target], loc_roll, false));
    if near == Some(None) {
        b.log(format!("    {} hit - hit location roll {}: a near miss (TW p.185).", wname, loc_roll));
        return;
    }
    let mut loc: Option<String> = Some(near.flatten().map_or_else(|| resolve_hit_location(b, target, loc_roll, side), |l| l.to_string()));
    b.log(format!("    {} hit - hit location roll {} ({} table): {}.", wname, loc_roll, side, loc.as_ref().unwrap()));
    if attack.cover.truthy() && b.units[target].leg_locations.contains(loc.as_ref().unwrap()) {
        b.log("      Leg hit strikes the partial cover - no damage (p.66).");
        return;
    }
    while let Some(l) = &loc {
        if b.units[target].locations[l.as_str()].destroyed {
            loc = transfer_of(&b.units[target], l).map(|s| s.to_string());
            field = "armor";
        } else {
            break;
        }
    }
    let Some(loc) = loc else { return };
    let armored = |b: &Battle, name: &str, key: &str| -> bool {
        let here = &b.units[target].locations[name];
        let modular = b.units[target].modular_armor.iter().any(|s| {
            let it = &b.units[target].items[*s];
            it.modular_points.unwrap_or(0) > 0 && it.modular_location.as_deref().unwrap_or(name) == name
        });
        let a = if key == "rear_armor" { here.rear_armor.unwrap_or(here.armor) } else { here.armor };
        a > Num::I(0) || modular
    };
    if armored(b, &loc, field) {
        b.log(format!("      {} still has armor - the nails do nothing (MegaMek: armor BAR 5+).", loc));
        return;
    }
    let mut dmg = b.pick_number(adv::NAIL_DIE);
    let structure = b.units[target].locations[loc.as_str()].structure;
    let nxt = transfer_of(&b.units[target], &loc);
    let nxt_ok = nxt.is_some_and(|n| !b.units[target].locations[n].destroyed && armored(b, n, "armor"));
    if Num::I(dmg) > structure && nxt_ok {
        b.log(format!("      1D6 = {}; only {} can land - the rest would transfer into armor.", dmg, structure.py_str()));
        dmg = match structure {
            Num::I(i) => i,
            Num::F(f) => f as i64,
        };
    } else {
        b.log(format!("      1D6 = {} damage to the bare {}.", dmg, loc));
    }
    if loc == "Head" && dmg > 0 && head_hit_hurts_pilot(&b.units[target]) {
        pilot_hit(&mut b.units[target], 1, true);
        b.pilot_hit_ev(target, "head hit");
        let ph = b.units[target].pilot_hits;
        b.log(format!("      Head hit - pilot takes 1 hit ({}/6).", ph));
    }
    apply_damage(b, target, &loc, Num::I(dmg), field, DamageType::Ballistic);
}

/// `total` damage in `size`-point groupings, the remainder last (p.87).
pub fn apply_groups(b: &mut Battle, target: UnitId, total: i64, size: i64, dtype: DamageType, side: &str, cover: Cover, label: &str) {
    let full = total.div_euclid(size);
    let mut groups: Vec<i64> = vec![size; full as usize];
    if total.rem_euclid(size) != 0 {
        groups.push(total - size * full);
    }
    let n = groups.len();
    for (i, dmg) in groups.into_iter().enumerate() {
        resolve_hit(b, target, dmg, dtype, side, &format!("{}Group {}/{}: ", label, i + 1, n), false, cover, false);
    }
}

/// Area-effect damage on a 'Mech in the hex: 5-point groupings, standard hit location table.
pub fn resolve_area(b: &mut Battle, target: UnitId, damage: i64, side: &str, cover: Cover) {
    if b.units[target].infantry().is_some() {
        crate::infantry_fire::blast(b, target, damage);
        return;
    }
    apply_groups(b, target, damage, wp::AREA_GROUPING, DamageType::AreaEffect, side, cover, "AE ");
}

/// An AIRBURST mortar volley's damage to one unit in the hex (TO:AUE p.185): one point a shell, delivered in 1-point clusters.
pub fn resolve_airburst(b: &mut Battle, target: UnitId, shells: i64, side: &str, cover: Cover) {
    if b.units[target].is_platoon() {
        crate::infantry_fire::blast(b, target, shells);
        return;
    }
    apply_groups(b, target, shells, 1, DamageType::AreaEffect, side, cover, "AB ");
}

pub fn in_firing_arc(b: &Battle, attacker: UnitId, weapon: ItemId, xy: (i64, i64)) -> bool {
    let a = &b.units[attacker];
    let key = arcs::key_for(
        &arcs::arcs_between(hex_geometry::parse_hex_label(a.hex.as_deref().unwrap()).unwrap(), xy),
        hex_geometry::compass_to_facing(&a.facing).unwrap(),
        &arcs::current_action(a),
        &arcs::leg_offsets(a),
    );
    !arc_unavailable(a, &key).contains(&weapon)
}

/// A missed Arrow IV / artillery cannon scatters (pp.182-183).
fn resolve_area_miss(b: &mut Battle, attacker: UnitId, target: UnitId, attack: &DeclaredAttack) {
    let w = attack.weapon;
    let wname = b.units[attacker].items[w].name.clone();
    let tname = b.units[target].side_name.clone().unwrap_or_default();
    let mof = attack.tn - attack.roll;
    let dist = -((-mof).div_euclid(2));
    let direction = b.pick_number(6) - 1;
    let (tx, ty) = hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap();
    let (dx, dy) = hex_geometry::FACING_DELTAS[direction as usize];
    let (tx, ty) = hex_geometry::ground((tx, ty));
    let mut steps = 0;
    while steps < dist && in_firing_arc(b, attacker, w, (tx + dx * (steps + 1), ty + dy * (steps + 1))) {
        steps += 1;
    }
    let impact = (tx + dx * steps, ty + dy * steps);
    let held = if steps < dist { format!(" (held to {} by the firing arc, pp.182-183)", steps) } else { String::new() };
    if steps == 0 {
        let plan = attack.fire.clone().unwrap_or_else(ShotPlan::plain);
        if fire_modes::is_hex_effect(&plan) {
            b.log(format!("    {} missed by {}: the firing arc holds it in {}'s hex.", wname, mof, tname));
            crate::hex_munitions::land(b, attacker, w, plan.munition(), (tx, ty));
            return;
        }
        let dmg = fire_modes::damage_per(b, attacker, w, &plan).unwrap_or(0);
        b.log(format!(
            "    {} missed by {}: scatters {} hex{} (direction {}), but the firing arc holds it in {}'s hex: {} area-effect damage (pp.182-183).",
            wname,
            mof,
            dist,
            if dist > 1 { "es" } else { "" },
            direction + 1,
            tname,
            dmg
        ));
        resolve_area(b, target, dmg, &attack.side, attack.cover);
        let from = hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
        let splash = wp::splash(b, attacker, w);
        crate::artillery::wide_blast(b, attacker, w);
        crate::artillery::area_strike(b, attacker, from, (tx, ty), dmg, splash, Some(target));
        return;
    }
    if fire_modes::is_hex_effect(&attack.fire.clone().unwrap_or_else(ShotPlan::plain)) {
        let on_board = hex_geometry::hex_label(impact.0, impact.1).ok().is_some_and(|l| b.board.hexes.contains_key(&l));
        b.log(format!("    {} missed by {}: scatters {} hex{} (direction {}){}.", wname, mof, dist, if dist > 1 { "es" } else { "" }, direction + 1, held));
        if on_board {
            let munition = attack.fire.clone().unwrap().munition().to_string();
            crate::hex_munitions::land(b, attacker, w, &munition, impact);
        } else {
            b.log("    It lands off the board: no effect.");
        }
        return;
    }
    if wp::splash(b, attacker, w) == 0 {
        b.log(format!("    {} missed - the shell lands {} hex{} away from {}{} (no splash).", wname, steps, if steps > 1 { "es" } else { "" }, tname, held));
        return;
    }
    let label = hex_geometry::hex_label(impact.0, impact.1).ok();
    let on_board = label.as_ref().is_some_and(|l| b.board.hexes.contains_key(l));
    b.log(format!(
        "    {} missed by {}: scatters {} hex{} (direction {}){} to {}{}.",
        wname,
        mof,
        dist,
        if dist > 1 { "es" } else { "" },
        direction + 1,
        held,
        label.clone().unwrap_or_else(|| "off the board".to_string()),
        if on_board { "" } else { " - off the board, no effect" }
    ));
    if on_board {
        // every unit in the hex it lands in takes the full damage, every unit next to it the splash (pp.182-183)
        let plan = attack.fire.clone().unwrap_or_else(ShotPlan::plain);
        let dmg = fire_modes::damage_per(b, attacker, w, &plan).unwrap_or(0);
        let from = hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
        let splash = wp::splash(b, attacker, w);
        b.blast_aim((tx, ty));
        crate::artillery::wide_blast(b, attacker, w);
        crate::artillery::area_strike(b, attacker, from, impact, dmg, splash, None);
    }
}

/// A Narc / iNarc beacon hit (pp.188, 193).
/// Is the hex the target stands in spotted for `attacker`'s artillery: a friend's hex spot there, or the unit hit by TAG (spotting::best_hex_spotter)?
pub fn hex_spotted_for_artillery(b: &mut Battle, attacker: UnitId, target: UnitId) -> bool {
    let Some(hex) = b.units[target].hex.clone() else { return false };
    if crate::spotting::best_hex_spotter(b, attacker, &hex).is_some() {
        return true;
    }
    // A spotter's single spot is of ONE thing, a unit (LRM indirect fire) or a hex (artillery): the owner, 2026-12-21: "Bot would have to spot the hex, not just the
    // unit. (Can't have one spot covering both LRM indirect fire and artillery IF.)" So no unit spot, a bot's or a person's, makes its hex a spotted hex.
    false
}

/// A spotter whose slot ended with no attack of its own spots without the Spotter Attacking modifiers (p.70) for the friends who fire after it.
pub fn spotter_holds_fire(b: &mut Battle, spotter: UnitId) {
    for s in b.spots.iter_mut().filter(|s| s.spotter == spotter && !s.tag) {
        s.fires = false;
    }
    for s in b.hex_spots.iter_mut().filter(|s| s.spotter == spotter && !s.tag) {
        s.fires = false;
    }
}

/// The explosion graphic of a homing round that strikes (play page): one big blast on the target's hex. `other` names the target: the page
/// showed this blast when the attack arrow arrived (from the ATTACK event), so it does not play it again from here.
fn homing_blast(b: &mut Battle, attacker: UnitId, target: UnitId) {
    if let Some(hex) = b.units[target].hex.clone() {
        b.ev("BLAST").unit(attacker).other(target).sub("big").what(&hex).n(0).emit(b);
    }
}

fn resolve_pod(b: &mut Battle, attacker: UnitId, target: UnitId, attack: &DeclaredAttack) {
    let w = attack.weapon;
    let wname = b.units[attacker].items[w].name.clone();
    let tname = b.units[target].side_name.clone().unwrap_or_default();
    let munition = attack.fire.clone().unwrap_or_else(ShotPlan::plain).guidance.munition;
    for system in [attack.ams, attack.apds].into_iter().flatten() {
        let die = b.pick_number(6);
        let sn = b.units[target].items[system].name.clone();
        if die >= crate::ams::SINGLE_MISSILE_KILL {
            b.log(format!("    {} hit - {} rolls 1D6 {}: pod destroyed (p.206).", wname, sn, die));
            return;
        }
        b.log(format!("    {} hit - {} rolls 1D6 {}: the pod gets through.", wname, sn, die));
    }
    if munition == "explosive" {
        let key = b.units[attacker].items[w].ammo_key.clone().unwrap_or_default();
        let dmg = ammo::explosive_pod_damage(&key).unwrap_or(0);
        b.log(format!("    {} hit: explosive pod for {}:", wname, dmg));
        resolve_hit(b, target, dmg, DamageType::Missile, &attack.side, "", false, attack.cover, false);
        return;
    }
    if b.units[target].infantry().is_some() {
        b.log(format!("    {} hit: such a pod does nothing to infantry (TW p.139).", wname));
        return;
    }
    let roll = b.roll_2d6();
    let vehicle = b.units[target].vehicle().is_some();
    let proto = b.units[target].proto().is_some();
    if proto && crate::proto::location_for(&b.units[target], roll, false).is_none() {
        b.log(format!("    {} hit: location roll {}, a near miss - the pod is lost (TW p.185).", wname, roll));
        return;
    }
    let mut loc = if proto { crate::proto::location_for(&b.units[target], roll, false).unwrap().to_string() } else if vehicle { crate::vehicle_crits::locate(b, target, roll, &attack.side, "").0 } else { resolve_hit_location(b, target, roll, &attack.side) };
    if attack.cover == Cover::Kick {
        loc = crate::physical::location(b, "kick", &attack.side, target);
    } else if attack.cover.truthy() && b.units[target].leg_locations.contains(&loc) {
        b.log(format!("    {} hit: location roll {} -> {}, behind partial cover - the pod strikes the cover.", wname, roll, loc));
        return;
    }
    if munition == "bola" {
        b.log(format!("    {} hit: Bola pod, location roll {} -> {}.", wname, roll, loc));
        crate::tac_munitions::bola_hit(b, target, &loc);
        return;
    }
    let owner = b.units[attacker].side_name.clone().unwrap_or_default();
    electronics::attach_pod(&mut b.units[target], &loc, &owner, if matches!(munition.as_str(), "ecm" | "haywire" | "nemesis") { &munition } else { "homing" });
    let blocked = electronics::narc_blocked(b, attacker, target);
    b.log(format!(
        "    {} hit: {} pod attached to {}'s {} (location roll {}); works from the next phase{}.",
        wname,
        if matches!(munition.as_str(), "ecm" | "haywire" | "nemesis") { munition.as_str() } else { "homing" },
        tname,
        loc,
        roll,
        if blocked { " - but its ECM blocks it" } else { "" }
    ));
}

/// p.70: 1D6 4+ puts the hit on the aimed location; otherwise roll normally.
#[allow(clippy::too_many_arguments)]
fn resolve_aimed_hit(b: &mut Battle, attacker: UnitId, target: UnitId, weapon: ItemId, damage: i64, dtype: DamageType, side: &str, attack: &DeclaredAttack) {
    let wname = b.units[attacker].items[weapon].name.clone();
    let aimed = attack.aimed_at.clone().unwrap();
    let die = b.pick_number(6);
    let hc = wp::heat_causing(b, attacker, weapon);
    if die < AIMED_SHOT_SUCCESS {
        b.log(format!("    {} hit for {}: aimed at {}, 1D6 {} - rolls for location.", wname, damage, aimed, die));
        resolve_hit(b, target, damage, dtype, side, "", attack.cover.truthy(), Cover::No, hc);
        return;
    }
    b.log(format!("    {} hit for {}: aimed at {}, 1D6 {} - on target.", wname, damage, aimed, die));
    if b.units[target].vehicle().is_some() {
        let shot = crate::vehicle_crits::Shot { armor_piercing: b.shot_ap, torpedo: b.shot_torpedo };
        crate::vehicle_crits::strike_at(b, target, &aimed, crate::vehicle_tables::Extra::None, damage, dtype, side, shot);
        return;
    }
    if aimed == "Head" && head_hit_hurts_pilot(&b.units[target]) {
        pilot_hit(&mut b.units[target], 1, true);
        b.pilot_hit_ev(target, "head hit");
        let ph = b.units[target].pilot_hits;
        b.log(format!("      Head hit - pilot takes 1 hit ({}/6), regardless of armor.", ph));
    }
    let d = protected(b, target, &aimed, damage, side, hc);
    apply_damage(b, target, &aimed, Num::I(d), if side == "rear" { "rear_armor" } else { "armor" }, dtype);
}

// =============================================================================================================
// Declaration
// =============================================================================================================
/// Everything `_declare` works out before the weapon choice - and the choice needs, and the log line after it prints.
pub struct DeclCtx {
    pub attacker: UnitId,
    pub target: UnitId,
    pub a_hex: (i64, i64),
    pub t_hex: (i64, i64),
    pub indirect: bool,
    /// the friendly spotter of an indirect attack (None: direct fire, or a mortar firing with no spotter)
    pub spotter: Option<UnitId>,
    /// a secondary target of split fire (p.64): +1, the weapons left, the twist already declared
    pub secondary: bool,
    pub los_modifier: i64,
    pub cover: i64,
    pub a_facing: i64,
    pub pair_arcs: [i64; 6],
    pub arc_choices: Vec<(ArcKey, crate::mech_state::ArcAction)>,
    /// The arc actions that `arc_choices` left out because another action gives the same arcs for this target (a twist that changes nothing here).
    /// The bots never see them; a person's manual torso-twist arrows do (the owner, 2026-12-01: only one arrow was offered).
    pub arc_extra: Vec<(ArcKey, crate::mech_state::ArcAction)>,
    pub distance: i64,
    pub amm: i64,
    pub tmm: i64,
    pub heat_mod: i64,
    pub stealth_mod: i64,
    pub cond_note: String,
    pub unavailable: HashSet<ItemId>,
    pub w_locs: WeaponLocs,
    pub kick_ids: HashSet<ItemId>,
    pub prone_mod: i64,
    pub pre_tn: i64,
    pub aim: Option<String>,
    /// T16 step 3: a Princess-family shooter's aim: armor + structure of the aimed location (see `bot_aimed_shots`)
    pub aim_destruction: Option<i64>,
    pub adjust: Adjuster,
    pub side: String,
    pub sel_pre_tn: i64,
    pub pod_values: HashMap<ItemId, f64>,
    pub hex_offset: i64,
    pub ams_share: f64,
    pub dissipation: i64,
    pub other: i64,
    /// the base number in its named items, GATOR order, nothing that is zero (tn_parts.rs)
    pub parts: crate::tn_parts::Parts,
}

pub use crate::mech_state::ArcAction;

/// The bot's choice: (value, (weapons, expected damage, weapon heat), arc key, arc action, the physical attack planned
/// alongside, its value, the limbs' weapons held back). THE decision of a declaration (RUST PORT stage 0b).
#[derive(Clone, Debug)]
pub struct DeclChoice {
    pub weapons: Vec<ItemId>,
    pub exp_dmg: f64,
    pub weapon_heat: i64,
    pub key_torso_arc: i64,
    pub action: ArcAction,
    pub phys_names: Vec<String>,
    pub phys_value: f64,
    pub held: HashSet<ItemId>,
}

pub enum Prep {
    /// returned early (the reason is in the log)
    Done,
    Ready(Box<DeclCtx>),
}

/// `_declare` up to the weapon choice. dry: nothing is changed or logged (the caller wraps it in a quiet block).
pub fn prepare_declaration(b: &mut Battle, attacker: UnitId, target: UnitId, dry: bool) -> Prep {
    let a_name = b.units[attacker].side_name.clone().unwrap_or_default();
    let t_name = b.units[target].side_name.clone().unwrap_or_default();
    if b.units[attacker].shutdown {
        b.log(format!("  [Ranged] {}: shut down - no attacks.", a_name));
        b.ev("HOLD_FIRE").unit(attacker).other(target).what("shut down").emit(b);
        return Prep::Done;
    }
    // Core p.117: nobody awake, no attack
    if all_crew_unconscious(&b.units[attacker]) {
        b.log(format!("  [Ranged] {}: nobody awake in the cockpit - no attacks (p.117).", a_name));
        b.ev("HOLD_FIRE").unit(attacker).other(target).what("crew unconscious").emit(b);
        return Prep::Done;
    }
    if b.units[attacker].charging.is_some() || b.units[attacker].dfa.is_some() {
        let what = if b.units[attacker].charging.is_some() { "charging" } else { "in a death from above on" };
        b.log(format!("  [Ranged] {}: {} {} - no ranged attacks this turn (pp.78-79).", a_name, what, t_name));
        b.ev("HOLD_FIRE").unit(attacker).other(target).what("charging or death from above").emit(b);
        return Prep::Done;
    }
    if let Some(s) = crate::spotting::spot_of(b, attacker) {
        if !s.fires {
            let s_name = b.units[s.target].side_name.clone().unwrap_or_default();
            b.log(format!("  [Ranged] {}: spots {} for indirect fire - holds its own fire.", a_name, s_name));
            b.ev("HOLD_FIRE").unit(attacker).other(target).what("spotting for indirect fire").emit(b);
            return Prep::Done;
        }
    }
    if let Some(s) = crate::spotting::hex_spot_of(b, attacker) {
        if !s.fires {
            b.log(format!("  [Ranged] {}: spots hex {} for indirect fire - holds its own fire.", a_name, s.hex));
            b.ev("HOLD_FIRE").unit(attacker).other(target).what("spotting for indirect fire").emit(b);
            return Prep::Done;
        }
    }
    // SPLIT FIRE (p.64; split_fire.rs): a target after the primary is a secondary one
    let secondary = crate::split_fire::is_secondary(b, attacker, target);
    if secondary {
        if let Some(why) = crate::split_fire::refusal(b, attacker, target) {
            b.log(format!("  [Ranged] {}: no secondary attack on {} - {}.", a_name, t_name, why));
            b.ev("HOLD_FIRE").unit(attacker).other(target).what("no secondary attack").emit(b);
            return Prep::Done;
        }
    }
    if crate::carriers::attached(b, target) {
        b.log(format!("  [Ranged] {}: {} clings to another unit and is no target (TW p.220).", a_name, t_name));
        return Prep::Done;
    }
    let a_hex = hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
    let t_hex = hex_geometry::parse_hex_label(b.units[target].hex.as_deref().unwrap()).unwrap();
    if crate::tow::in_the_way(b, attacker, target) {
        b.log(format!("  [Ranged] {}: no attack on {} - another part of the train is in the way (TW p.205).", a_name, t_name));
        return Prep::Done;
    }
    if (a_hex == t_hex || crate::hybrid_buildings::own_hex(b, attacker, target)) && b.units[attacker].infantry().is_none() {
        b.log(format!("  [Ranged] {}: same hex as target - no weapon attack{}.", a_name, if b.units.iter().all(|m| m.kind_data.is_none()) { " (undefined)" } else { " (TW p.103)" }));
        return Prep::Done;
    }
    if !dry {
        crate::stubs::stub_unconfirmed_weapon_data(b, attacker);
    }
    let heights = (los_height(&b.units[attacker]), los_height(&b.units[target]));
    let trace = trace_los_path(a_hex, t_hex, &b.board, heights.0, heights.1).unwrap();
    let mut los = trace.result;
    let mut cover = trace.steps.last().unwrap().partial_cover;
    let mut indirect = false;
    // INDIRECT FIRE (Core p.70; spotting.rs): with no line of sight, the weapons that can fire indirectly may, through a
    // friendly spotter of this target; with no spotter only 'Mech mortars may (TO:AUE p.136, +2 more).
    let mut spotter: Option<crate::spotting::SpotterUse> = None;
    let mut indirect_ok: Vec<ItemId> = Vec::new();
    let mut narc_alone = false;
    if !los.los {
        let mut capable = crate::spotting::indirect_capable(b, attacker);
        // AN ARROW IV (OR ARTILLERY CANNON) IS FIRED AT A HEX (Core p.182), so a spotted UNIT does not make its hex a spotted hex (the owner, 2026-12-20:
        // "Standard arrow IV is being allowed to fire indirectly without the hex being spotted. (The unit in the hex is spotted. Not the same thing.)"): at
        // a unit's hex such a weapon needs the hex spotted itself (the Hex page's "Spot this hex") or the unit hit by TAG. Bots too (the owner, 2026-12-21): the hex itself must be
        // spotted (`hex_spotted_for_artillery`); a homing round has its own rule (a TAG-designated target, p.190).
        let a_pname = b.units[attacker].side_name.clone().unwrap_or_default();
        if !hex_spotted_for_artillery(b, attacker, target) && b.units[target].tag_designated.is_none() {
            capable.retain(|w| !(crate::weapon_profiles::is_arrow(b, attacker, *w) || crate::weapon_profiles::is_art_cannon(b, attacker, *w)));
        }
        if !capable.is_empty() {
            spotter = crate::spotting::best_spotter(b, attacker, target);
        }
        // NARC (Core p.70, p.193; code review G-A2): Narc-equipped missiles that can fire indirectly may do so at a target carrying a
        // working Narc homing pod with no spotter, ignoring the spotter's line, movement and attacking modifiers (indirect +1 and the
        // target hex's own terrain stay); they lose the direct -1 and +2 cluster bonuses.
        let narc_ids: Vec<ItemId> = if capable.is_empty() || !crate::electronics::homing_working(b, attacker, target) {
            Vec::new()
        } else {
            capable.iter().copied().filter(|w| crate::electronics::munitions(&b.units[attacker], *w).iter().any(|m| m == "narc")).collect()
        };
        if !narc_ids.is_empty() {
            let alone = crate::spotting::INDIRECT_MODIFIER + own_hex_modifier(b, target, t_hex);
            let delta = spotter.as_ref().map_or(0, |sp| alone - (sp.los_modifier + sp.extra));
            b.narc_indirect.retain(|x| (x.0, x.1) != (attacker, target));
            b.narc_indirect.push((attacker, target, delta, spotter.is_none()));
        }
        if spotter.is_none() && !narc_ids.is_empty() {
            indirect = true;
            indirect_ok = narc_ids;
            cover = indirect_cover(b, target);
            los = LOSResult { los: true, modifier: own_hex_modifier(b, target, t_hex) + cover, distance: hex_distance(a_hex, t_hex) };
            narc_alone = true;
            b.log(format!("  [Ranged] {}: no LOS to {} - its Narc missiles fire indirectly at the Narc pod with no spotter (indirect +1, target hex terrain only; p.70).", a_name, t_name));
        } else if let Some(sp) = &spotter {
            indirect = true;
            indirect_ok = capable;
            cover = indirect_cover(b, target);
            los = LOSResult { los: true, modifier: sp.los_modifier + cover, distance: hex_distance(a_hex, t_hex) };
            b.log(format!("  [Ranged] {}: no LOS to {} - fires indirectly ({}; p.70).", a_name, t_name, sp.note));
            if !dry && !b.units[attacker].is_princess_family() {
                // The owner, 2026-11-20: stub markers for what Gladiator / Hydra can't do yet. They take an indirect shot
                // when one is there, but their movement never plans for one (or for spotting): a counted reminder.
                b.warn_stub("indirect_unplanned", &format!("{} fires indirectly at {}: Gladiator / Hydra movement does not plan for indirect fire or spotting yet", a_name, t_name));
            }
        } else {
            let mortars = adv::indirect_weapons(b, attacker);
            if mortars.is_empty() {
                b.log(format!("  [Ranged] {}: no LOS to {} - holds fire.", a_name, t_name));
                b.ev("HOLD_FIRE").unit(attacker).other(target).what("no line of sight").emit(b);
                return Prep::Done;
            }
            indirect = true;
            indirect_ok = mortars;
            cover = indirect_cover(b, target);
            los = LOSResult { los: true, modifier: own_hex_modifier(b, target, t_hex) + cover, distance: hex_distance(a_hex, t_hex) };
            b.log(format!(
                "  [Ranged] {}: no LOS to {} - only its mortars may fire, indirectly (+{}: indirect +1, no spotter +2; target hex terrain only).",
                a_name,
                t_name,
                adv::MORTAR_INDIRECT_MODIFIER
            ));
        }
        if !b.indirect_pairs.contains(&(attacker, target)) {
            b.indirect_pairs.push((attacker, target));
        }
    }
    // A 'MECH MORTAR THAT SEES ITS TARGET may still fire indirectly through a spotter (TO:AUE p.136: no blocked line of sight needed; the owner,
    // 2026-12-03): the spotter's line and modifiers replace its own line and the direct +3 when that gives the lower number (the rules let
    // the firer choose; the lower is the better pick). Partial cover is left as it is (a known simplification).
    let mortar_spot: Option<(i64, String)> = if !indirect && los.los && !adv::indirect_weapons(b, attacker).is_empty() {
        crate::spotting::best_spotter(b, attacker, target).and_then(|sp| {
            let d = sp.los_modifier + sp.extra - los.modifier - adv::MORTAR_DIRECT_MODIFIER;
            (d < 0).then(|| (d, sp.note.clone()))
        })
    } else {
        None
    };
    if let (Some((d, note)), false) = (&mortar_spot, dry) {
        b.log(format!("  [Ranged] {}: its mortars fire at {} indirectly through the spotter ({}; {} against direct fire; TO:AUE p.136).", a_name, t_name, note, d));
    }
    let a_facing = hex_geometry::compass_to_facing(&b.units[attacker].facing).unwrap();
    let pair_arcs = arcs::arcs_between(a_hex, t_hex);
    // a secondary target keeps the twist / flip the primary declaration chose (one per turn, p.64 / p.62)
    let options = if secondary { vec![arcs::current_action(&b.units[attacker])] } else { arcs::arc_options(&b.units[attacker], "ranged") };
    let arc_choices = arcs::arc_keys(&pair_arcs, a_facing, &options, &arcs::leg_offsets(&b.units[attacker]));
    let arc_extra: Vec<(ArcKey, crate::mech_state::ArcAction)> = {
        let legs = arcs::leg_offsets(&b.units[attacker]);
        options.iter().filter(|a| !arc_choices.iter().any(|(_, c)| c == *a)).map(|a| (arcs::key_for(&pair_arcs, a_facing, a, &legs), a.clone())).collect()
    };
    let total_weapons = get_weapons(&b.units[attacker]).len();
    if arc_choices.iter().all(|(key, _)| arc_unavailable(&b.units[attacker], key).len() == total_weapons) {
        b.log(format!("  [Ranged] {}: no weapon can bear on {} ({} arc) - can't fire.", a_name, t_name, arcs::arc_name(pair_arcs[a_facing as usize])));
        b.ev("HOLD_FIRE").unit(attacker).other(target).what("no weapon can bear").emit(b);
        return Prep::Done;
    }

    let distance = hex_distance(a_hex, t_hex);
    let amm = combat::amm_of(&b.units[attacker], &b.units[attacker].move_mode);
    let tmm = target_tmm(&b.units[target]);
    let heat_mod = b.units[attacker].heat_fire_modifier;
    let stealth_mod = equip::void_signature_modifier(&b.units[target], None, None) + equip::own_attack_modifier(&b.units[attacker]);
    let Some((cond_mod, mut unavailable, mut cond_note)) = firing_conditions(b, attacker) else {
        let why = crate::vehicle_fire::silent(&b.units[attacker]).or_else(|| crate::infantry_fire::silent(&b.units[attacker])).unwrap_or("sensors destroyed, or prone with no arm to prop on");
        b.log(format!("  [Ranged] {}: can't make ranged attacks ({}).", a_name, why));
        return Prep::Done;
    };
    unavailable.extend(ammo::unavailable_weapons(&b.units[attacker]));
    let t_label = b.units[target].hex.clone().unwrap();
    unavailable.extend(crate::infantry_fire::barred(b, attacker, &t_label));
    unavailable.extend(crate::infantry_fire::mines_barred(b, attacker, target));
    unavailable.extend(crate::infantry_fire::bombs_barred(b, attacker, target));
    if b.units[target].infantry().is_some() {
        unavailable.extend(crate::infantry_fire::pods(&b.units[attacker])); // Narc pods do nothing to infantry (TW p.139)
    }
    unavailable.extend(crate::c3rs::launchers(b, attacker)); // a C3 Remote Sensor Launcher targets a hex only (TO:AUE p.111)
    unavailable.extend(fire_modes::jammed_ids(&b.units[attacker]));
    unavailable.extend(wp::array_gun_ids(b, attacker));
    unavailable.extend(shielded_weapon_ids(&b.units[attacker]));
    unavailable.extend(crate::grapple::blocked_weapon_ids(b, attacker, target));
    unavailable.extend(adv::no_effect_ids(b, attacker));
    if secondary {
        // weapons already fired at another target this phase
        unavailable.extend(crate::split_fire::state_of(b, attacker).map(|s| s.used.clone()).unwrap_or_default());
    }
    if indirect {
        let ind: HashSet<ItemId> = indirect_ok.iter().copied().collect();
        for w in get_weapons(&b.units[attacker]) {
            if !ind.contains(&w) {
                unavailable.insert(w);
            }
        }
    }
    let a_water = water::fire_state(b, attacker);
    let t_water = water::fire_state(b, target);
    let w_locs = weapon_locations(&b.units[attacker]);
    let all_w = get_weapons(&b.units[attacker]);
    let torpedo_line = a_water != water::GROUND && t_water != water::GROUND && {
        let (al, tl) = (b.units[attacker].hex.clone().unwrap(), b.units[target].hex.clone().unwrap());
        water::water_line(&b.board, &al, &tl)
    };
    let Some(water_blocked) = water::blocked_weapon_ids(&b.units[attacker], &all_w, &w_locs, a_water, t_water, torpedo_line) else {
        b.log(format!("  [Ranged] {} ({}) can't attack {} ({}) across the water line (p.62) - holds fire.", a_name, a_water, t_name, t_water));
        b.ev("HOLD_FIRE").unit(attacker).other(target).what("water line").emit(b);
        return Prep::Done;
    };
    unavailable.extend(water_blocked);
    if !indirect && trace.own_cover {
        unavailable.extend(leg_weapons(&b.units[attacker]));
    }
    let kick_ids = water::kick_table_weapon_ids(&b.units[attacker], &all_w, &w_locs, a_water, t_water);
    let prone_mod = prone_target_modifier(&b.units[target], distance);
    // p.70: a spotter that also attacks takes +1 on its own attacks; an indirect attack adds the spotter's modifiers
    let spot_own = crate::spotting::own_attack_modifier(b, attacker) + crate::tac_munitions::emp_modifier(b, attacker);
    let spot_extra = spotter.as_ref().map_or(if narc_alone { crate::spotting::INDIRECT_MODIFIER } else { 0 }, |s| s.extra);
    if spot_own != 0 {
        cond_note = if cond_note.is_empty() { format!("spotting {}", spot_own) } else { format!("{} + spotting {}", cond_note, spot_own) };
    }
    if spot_extra != 0 {
        cond_note = if cond_note.is_empty() { format!("indirect {}", spot_extra) } else { format!("{} + indirect {}", cond_note, spot_extra) };
    }
    let sec_mod = if secondary { crate::split_fire::modifier(b, attacker) } else { 0 };
    if sec_mod != 0 {
        cond_note = if cond_note.is_empty() { format!("secondary target {}", sec_mod) } else { format!("{} + secondary target {}", cond_note, sec_mod) };
    }
    let other_mod = cond_mod + prone_mod + spot_own + spot_extra + sec_mod;
    let probe_mod = if indirect { 0 } else { -smoke::probe_relief(b, attacker, target, &trace) };
    if probe_mod != 0 {
        b.log(format!("  [Ranged] {}'s active probe sees through the smoke on the line ({}).", a_name, probe_mod));
    }
    let pre_tn = b.units[attacker].gunnery + amm + tmm + los.modifier + heat_mod + stealth_mod + other_mod + probe_mod;
    // the same number in its named items (the owner, 2026-12-10: GATOR, every item, none that is nothing)
    let parts = {
        use crate::tn_parts as tp;
        let mut p: tp::Parts = vec![("gunnery skill".to_string(), b.units[attacker].gunnery)];
        tp::put(&mut p, &tp::you_moved(&b.units[attacker]), amm);
        tp::put(&mut p, "target's movement", tmm);
        if !indirect {
            p.extend(tp::los_parts(&trace, b, true));
        } else if let Some(sp) = &spotter {
            tp::put(&mut p, "terrain on the spotter's line", sp.los_modifier);
            tp::put(&mut p, "target's partial cover in water", cover);
        } else {
            tp::put(&mut p, "terrain in the target's hex", los.modifier - cover);
            tp::put(&mut p, "target's partial cover in water", cover);
        }
        tp::put(&mut p, "your heat", heat_mod);
        tp::put(&mut p, "target is prone", prone_mod);
        tp::put(&mut p, equip::hidden_by(&b.units[target]), equip::void_signature_modifier(&b.units[target], None, None));
        tp::put(&mut p, "your own stealth equipment", equip::own_attack_modifier(&b.units[attacker]));
        let cond = tp::condition_parts(b, attacker);
        p.extend(cond);
        tp::put(&mut p, "you also spotted this turn", crate::spotting::own_attack_modifier(b, attacker));
        tp::put(&mut p, "EMP", crate::tac_munitions::emp_modifier(b, attacker));
        tp::put(&mut p, if narc_alone { "indirect fire at a Narc pod" } else { "indirect fire through a spotter" }, spot_extra);
        tp::put(&mut p, "secondary target", sec_mod);
        tp::put(&mut p, "active probe sees through the smoke", probe_mod);
        tp::close(p, pre_tn, "other")
    };

    let side = attack_side_on(b, target, a_hex, t_hex, hex_geometry::compass_to_facing(&b.units[target].facing).unwrap(), heights.0, heights.1).to_string();
    let mut aim: Option<String> = None;
    let mut aim_destruction: Option<i64> = None;
    if indirect {
        // p.70: an indirect fire attack cannot also be an aimed shot
    } else if b.units[attacker].is_princess_family() {
        // T16 step 3: Princess / CASPAR choose the location themselves (MegaMek Princess.calculateAimedShotLocation)
        if let Some((loc, destruction)) = crate::bot_aimed_shots::aimed_location(b, target, side == "rear", cover > 0) {
            aim = Some(loc);
            aim_destruction = Some(destruction);
        }
    } else if let Some(loc) = person_aim(b, attacker, target, cover > 0) {
        // a person's own aimed shot (Section 14 I7)
        aim = Some(loc);
    } else if is_immobile(&b.units[target]) {
        aim = aimed_shot_location(b, target, cover > 0);
    }
    let mut adjust = with_range_adjuster(tn_adjuster(b, attacker, target, aim.as_deref(), cover), &b.units[attacker], a_water);
    adjust.mortar = match (indirect, &spotter) {
        (true, None) => adv::MORTAR_INDIRECT_MODIFIER - adv::MORTAR_DIRECT_MODIFIER,
        // through a spotter the spotter's terms are in the base number; a mortar may ignore a spotter that is worse than firing alone
        // (indirect +1, no spotter +2, the target hex's own terrain: TO:AUE p.136; the owner, 2026-12-03: a jumping spotter behind a tree)
        (true, Some(sp)) => {
            let alone = adv::MORTAR_INDIRECT_MODIFIER + own_hex_modifier(b, target, t_hex);
            let gap = (alone - (sp.los_modifier + sp.extra)).min(0);
            if gap < 0 && !dry && !adv::indirect_weapons(b, attacker).is_empty() {
                b.log(format!("  [Ranged] {}: its mortars ignore the spotter and fire alone at {} (+{} against the spotter's +{}; TO:AUE p.136).", a_name, t_name, alone, sp.los_modifier + sp.extra));
            }
            gap - adv::MORTAR_DIRECT_MODIFIER
        }
        (false, _) => mortar_spot.as_ref().map_or(0, |m| m.0),
    };
    // C3 (p.198; c3.rs): not for indirect fire (p.70)
    if !indirect {
        adjust.c3 = crate::c3::best(b, attacker, target);
        if let (Some((d, ecm)), false) = (adjust.c3, dry) {
            b.log(format!("  [C3] {}: range to {} read at {} hexes through its network{} (p.198).", a_name, t_name, d, if ecm { "; hostile ECM degrades the link (p.199)" } else { "" }));
        }
    }
    let sel_pre_tn = weapon_selection::PRE_TN_MIN.max(weapon_selection::PRE_TN_MAX.min(pre_tn));
    let usable: Vec<ItemId> = get_weapons(&b.units[attacker]).into_iter().filter(|w| !unavailable.contains(w)).collect();
    let k = if crate::ams::can_engage(&b.units[target]) {
        let cov = crate::ams::covering(b, target, a_hex, None);
        crate::ams::engagement_capacity(&b.units[target], &cov)
    } else {
        0
    };
    let mut pod_values: HashMap<ItemId, f64> = HashMap::default();
    let narcs: Vec<ItemId> = usable.iter().copied().filter(|w| electronics::is_narc(b, attacker, *w)).collect();
    if !narcs.is_empty() {
        let worth = electronics::pod_value(b, attacker, target, distance, sel_pre_tn, &adjust);
        for w in narcs {
            pod_values.insert(w, worth);
        }
    }
    // Hydra weighs where to aim at an immobile target once everything else about the attack is known (hydra_gear.rs); a person's unit keeps the person's aim
    if b.units[attacker].bot == "hydra" && !indirect && !b.units[attacker].side_name.as_deref().is_some_and(|n| b.player.is_player(n)) {
        let weighed = crate::team_settings::with_unit(b, attacker, |b| crate::hydra_gear::aims(b, attacker, target, &usable, distance, sel_pre_tn, &side, cover, &adjust));
        if let Some(chosen) = weighed {
            adjust.aim_adjust = aimed_tn_adjust(&chosen, cover, true);
            adjust.aim = Some(chosen.clone());
            aim = Some(chosen);
        }
    }
    let hex_offset = -(tmm + prone_mod + equip::void_signature_modifier(&b.units[target], None, None));
    let share = fire_modes::ams_share(b, attacker, k, &usable);
    let dissipation = compute_heat_dissipation(&b.units[attacker]) + water::dissipation_bonus(b, attacker, None);
    // a secondary declaration counts the weapon heat already committed this phase
    let other = crate::heat::other_heat(b, attacker) + if secondary { crate::split_fire::state_of(b, attacker).map_or(0, |s| s.heat) } else { 0 };
    Prep::Ready(Box::new(DeclCtx {
        attacker,
        target,
        a_hex,
        t_hex,
        indirect,
        spotter: spotter.map(|s| s.spotter),
        secondary,
        los_modifier: los.modifier,
        cover,
        a_facing,
        pair_arcs,
        arc_choices,
        arc_extra,
        distance,
        amm,
        tmm,
        heat_mod,
        stealth_mod,
        cond_note,
        unavailable,
        w_locs,
        kick_ids,
        prone_mod,
        pre_tn,
        aim,
        aim_destruction,
        adjust,
        side,
        sel_pre_tn,
        pod_values,
        hex_offset,
        ams_share: share,
        dissipation,
        other,
        parts,
    }))
}

/// About how much damage the chosen weapons deal (expected, no heat or utility terms) - a special weapon by its
/// planner, the rest by the table.
pub fn plan_damage(b: &mut Battle, attacker: UnitId, weapons: &[ItemId], planner: &mut Planner, distance: i64, pre_tn: i64) -> f64 {
    let mut damage = 0.0;
    for &w in weapons {
        if fire_modes::special(b, attacker, w) {
            damage += planner.plan_for(b, w, distance, pre_tn).map_or(0.0, |g| g.0);
        } else {
            damage += table_value(b, attacker, w, distance, pre_tn).unwrap_or(0.0);
        }
    }
    damage
}

/// weapon_selection.build_expected_damage_table(attacker)[weapon][distance][pre_tn], or None when the table has no row.
pub fn table_value(b: &mut Battle, attacker: UnitId, w: ItemId, distance: i64, pre_tn: i64) -> Option<f64> {
    if b.units[attacker].items[w].damage_per_shot.is_none() || weapon_rules::is_ams(b, attacker, w) {
        return None;
    }
    let rm = weapon_selection::weapon_range_mod(b, attacker, w, distance)?;
    let ed = crate::expected_damage::expected_damage_per_hit(b, attacker, w, 0).ok()?;
    let ed = match ed {
        Num::I(i) => i as f64,
        Num::F(f) => f,
    };
    Some(ed * combat::hit_probability(pre_tn + rm))
}

fn choice_note(b: &mut Battle, attacker: UnitId, weapons: &[ItemId], value: f64, planner: &mut Planner, distance: i64, pre_tn: i64) -> String {
    if !b.units[attacker].is_princess_family() {
        return format!("expected dmg {}", crate::pyfmt::Fx(value, 2));
    }
    let damage = plan_damage(b, attacker, weapons, planner, distance, pre_tn);
    format!("Princess plan utility {}, about {} expected dmg", crate::pyfmt::Fx(value, 2), crate::pyfmt::Fx(damage, 2))
}

/// `_declare` after the choice: declares the arc action, logs the attack line, rolls to hit for each selected weapon
/// and fills `report`. `record_damage`: Princess's damage map (called with the plan's expected damage) or None.
/// A weapon's place in the firing order: (the most damage one hit puts into one location, the size of its cluster). A missile
/// rack puts its grouping (SRM 2, LRM 5...) into a location at a time, any other weapon its whole damage; the cluster size is
/// the rack (0 for a weapon that is not a cluster). Larger first on both counts.
pub fn salvo_key(b: &mut Battle, attacker: UnitId, w: ItemId, plan: &ShotPlan) -> (i64, i64) {
    if weapon_rules::is_cluster(b, attacker, w) {
        (fire_modes::grouping(b, attacker, w, plan), b.units[attacker].items[w].rack_size.unwrap_or(0))
    } else {
        (fire_modes::damage_per(b, attacker, w, plan).unwrap_or(0), 0)
    }
}

/// A ProtoMech's choice with either its arms' weapons or its main gun taken out (`proto::one_grip`); a platoon's with either its field guns or its own arms.
fn one_grip(b: &mut Battle, ctx: &DeclCtx, choice: &DeclChoice, fired: &[ItemId]) -> DeclChoice {
    let mut out = choice.clone();
    let worth: Vec<(ItemId, f64)> = out.weapons.iter().map(|w| (*w, table_value(b, ctx.attacker, *w, ctx.distance, ctx.sel_pre_tn).unwrap_or(0.0))).collect();
    let mut price = |w: ItemId| worth.iter().find(|x| x.0 == w).map_or(0.0, |x| x.1);
    if let Some(what) = crate::infantry_fire::one_crew(&b.units[ctx.attacker], &mut out.weapons, &mut price) {
        out.exp_dmg = out.weapons.iter().map(|w| price(*w)).sum();
        let nm = b.units[ctx.attacker].side_name.clone().unwrap_or_default();
        b.log(format!("  [Ranged] {}: its {} stay silent - a platoon makes one kind of attack in a turn (TO:AUE pp.116, 123).", nm, what));
        return out;
    }
    let dropped = crate::proto::one_grip(&b.units[ctx.attacker], &mut out.weapons, fired, &mut price);
    if let Some(what) = dropped {
        out.exp_dmg = out.weapons.iter().map(|w| worth.iter().find(|x| x.0 == *w).map_or(0.0, |x| x.1)).sum();
        let nm = b.units[ctx.attacker].side_name.clone().unwrap_or_default();
        b.log(format!("  [Ranged] {}: its {} stay silent - arm weapons and main gun do not fire in the same turn (TW p.184).", nm, if what == "arms" { "arm weapons" } else { "main gun's shots" }));
    }
    out
}

pub fn finish_declaration(
    b: &mut Battle,
    ctx: &DeclCtx,
    planner: &mut Planner,
    choice: &DeclChoice,
    report: &mut SideReport,
    record_damage: Option<&mut dyn FnMut(&mut Battle, f64)>,
) {
    let (attacker, target) = (ctx.attacker, ctx.target);
    let a_name = b.units[attacker].side_name.clone().unwrap_or_default();
    let t_name = b.units[target].side_name.clone().unwrap_or_default();
    let gripped: DeclChoice;
    let choice = if b.units[attacker].proto().is_some() || crate::infantry::one_of_two(&b.units[attacker]) {
        gripped = one_grip(b, ctx, choice, &report.fired);
        &gripped
    } else {
        choice
    };
    let weapons = &choice.weapons;
    let mut chosen = choice.action.clone();
    if weapons.is_empty() {
        let cur = arcs::current_action(&b.units[attacker]);
        chosen = ArcAction { twist: cur.twist, flip: cur.flip, turret: chosen.turret.clone() };
    }
    arcs::declare(&mut b.units[attacker], chosen.clone());
    let desc = arcs::describe(&b.units[attacker], &chosen);
    if !desc.is_empty() && !weapons.is_empty() {
        if ctx.secondary {
            b.log(format!("  [Ranged] {} keeps its declared twist / flip ({} is in its {} {} arc).", a_name, t_name, if b.units[attacker].vehicle().is_some() { "turret's" } else { "torso's" }, arcs::arc_name(choice.key_torso_arc)));
        } else {
            b.log(format!("  [Ranged] {} {} ({} is in its {} {} arc after that).", a_name, desc, t_name, if b.units[attacker].vehicle().is_some() { "turret's" } else { "torso's" }, arcs::arc_name(choice.key_torso_arc)));
        }
    }
    let mut held_names: Vec<String> = Vec::new();
    for w in get_weapons(&b.units[attacker]) {
        if choice.held.contains(&w) && !ctx.unavailable.contains(&w) && !weapon_rules::is_ams(b, attacker, w) {
            held_names.push(b.units[attacker].items[w].name.clone());
        }
    }
    held_names.sort();
    held_names.dedup();
    if !choice.phys_names.is_empty() && !held_names.is_empty() {
        b.log(format!(
            "  [Ranged] {} holds {} back for the Physical phase (plans {}, expected {}).",
            a_name,
            crate::damage_resolution::py_str_list(&held_names),
            choice.phys_names.join(", "),
            crate::pyfmt::Fx(choice.phys_value, 2)
        ));
    }
    if let Some(rec) = record_damage {
        if !weapons.is_empty() {
            let d = plan_damage(b, attacker, weapons, planner, ctx.distance, ctx.sel_pre_tn);
            rec(b, d);
        }
    }
    let movement_heat = b.units[attacker].movement_heat;
    let budget = crate::heat::weapon_heat_budget(b, attacker, movement_heat);
    let surcharge = if weapons.is_empty() { 0 } else { crate::heat::weapon_fire_surcharge(&b.units[attacker]) };
    let note_c = choice_note(b, attacker, weapons, choice.exp_dmg, planner, ctx.distance, ctx.sel_pre_tn);
    let distant_only = ctx.distance >= crate::artillery::DISTANT_MIN && !weapons.is_empty() && weapons.iter().all(|w| wp::is_arrow(b, attacker, *w));
    {
        let a = &b.units[attacker];
        let names: Vec<String> = weapons.iter().map(|w| a.items[*w].name.clone()).collect();
        let firing = if names.is_empty() { "nothing".to_string() } else { crate::damage_resolution::py_str_list(&names) };
        // an Arrow IV shot at 18+ hexes is a DISTANT shot: its target is secret until it lands (Core p.182), and every viewer reads this line, so it names
        // neither the target nor the range nor the number (the landing line names the hex)
        let mut line = if distant_only {
            format!("  [Ranged] {} -> a secret target (a distant shot", a_name)
        } else {
            format!("  [Ranged] {} -> {}: range {}, base TN {} ({}", a_name, t_name, ctx.distance, ctx.pre_tn, crate::tn_parts::text(&ctx.parts))
        };
        line += &format!("); firing {}", firing);
        if let Some(aim) = &ctx.aim {
            line += &format!(" (aimed at {})", aim);
        }
        if !a.tracks_heat() {
            line += &format!(" ({})", note_c);
        } else {
        line += &format!(" (weapon heat {}", choice.weapon_heat);
        if surcharge != 0 {
            line += &format!(" +{} damaged radical", surcharge);
        }
        line += &format!(
            " of budget {} = max {} + sink {} - current {} - movement {} - other {}; {})",
            budget, a.max_heat, ctx.dissipation, a.current_heat, a.movement_heat, ctx.other, note_c
        );
        }
        b.log(line);
    }
    // The decisions themselves (stubs warn here): each special weapon's ammunition / rate.
    let mut plans: Vec<(ItemId, ShotPlan)> = Vec::new();
    for &w in weapons {
        if fire_modes::special(b, attacker, w) {
            let p = planner.declare(b, w, ctx.distance, ctx.sel_pre_tn);
            plans.push((w, p));
        }
    }
    electronics::log_controls(b, &a_name, &plans, weapons, attacker);

    report.weapon_heat += choice.weapon_heat + surcharge;
    report.fired.extend(weapons);
    crate::split_fire::record(b, attacker, target, weapons, choice.weapon_heat + surcharge);
    let t_dir = combat::direction_facing(ctx.a_hex, ctx.t_hex).unwrap_or(ctx.a_facing); // (infantry may fire at its own hex, TW p.214)
    // FIRING ORDER (the owner, 2026-11-14: "fire the weapons that deal the most damage to one location first, then in descending
    // order of cluster size - the AC/20 before the SRM-6 even if the unit lists the SRM-6 first"). The salvo is one
    // simultaneous attack; this is the order its to-hit rolls are made and its hits applied, so a big hit that opens a
    // location comes before the small ones that follow it. It is simply the rule, not a setting. Only the frozen Python's saved
    // fixtures (`Scenario::load`, which marks them _FIRE_ORDER_LISTED) keep the unit's own order, so the answer-key comparisons
    // still mean something.
    let sorted: Vec<ItemId>;
    let weapons: &Vec<ItemId> = if !b.cfg.has("_FIRE_ORDER_LISTED") && weapons.len() > 1 {
        let mut keyed: Vec<(ItemId, i64, i64)> = Vec::with_capacity(weapons.len());
        for &w in weapons {
            let plan = plans.iter().find(|(x, _)| *x == w).map(|(_, p)| p.clone()).unwrap_or_else(ShotPlan::plain);
            let (per_location, cluster) = salvo_key(b, attacker, w, &plan);
            keyed.push((w, per_location, cluster));
        }
        keyed.sort_by(|x, y| y.1.cmp(&x.1).then(y.2.cmp(&x.2))); // stable: equal keys keep the listed order
        sorted = keyed.into_iter().map(|k| k.0).collect();
        if sorted != *weapons {
            let names: Vec<String> = sorted.iter().map(|w| b.units[attacker].items[*w].name.clone()).collect();
            b.log(format!("  [Ranged] {} fires in order: {}.", a_name, crate::damage_resolution::py_str_list(&names)));
        }
        &sorted
    } else {
        weapons
    };
    for &w in weapons {
        let plan = plans.iter().find(|(x, _)| *x == w).map(|(_, p)| p.clone()).unwrap_or_else(ShotPlan::plain);
        let special = fire_modes::special(b, attacker, w);
        let mut ammo_note = String::new();
        if crate::infantry_fire::gun(&b.units[attacker], w).is_some() {
            ammo_note = crate::infantry_fire::fire(b, attacker, w);
        } else if wp::is_mga(b, attacker, w) {
            ammo_note = fire_modes::take_array_rounds(b, attacker, w, plan.shots);
        } else if !weapon_rules::is_streak(b, attacker, w) {
            let kind: Option<String> = if !special || ["8", "12", "16", "8c", "12c", "16c"].contains(&plan.kind.as_str()) || ["saturation", "artillery", "distant", "homing"].contains(&plan.kind.as_str()) { None } else { Some(plan.kind.clone()) };
            let mut last = String::new();
            for _ in 0..plan.shots {
                last = ammo::take(b, attacker, w, Some(plan.munition()), kind.as_deref()).0;
            }
            ammo_note = last;
        }
        let range_mod;
        let mut extra;
        // the same sums again as named items for the log line (the owner, 2026-12-10, GATOR): the bracket the adjuster was asked with, the plan it was
        // asked with, and the two lumps added beside it
        let (band_label, adj_br, adj_plan, hex_off, area_fix): (Option<&'static str>, Option<&'static str>, bool, i64, i64);
        if special && plan.hex_attack() {
            range_mod = fire_modes::range_mod(b, attacker, w, &plan, ctx.distance);
            band_label = fire_modes::bracket(b, attacker, w, &plan, ctx.distance);
            (adj_br, adj_plan, hex_off, area_fix) = (None, true, ctx.hex_offset, 0);
            extra = ctx.hex_offset + ctx.adjust.adjust(b, w, None, Some(&plan)) + plan.tn();
        } else if special {
            range_mod = fire_modes::range_mod(b, attacker, w, &plan, ctx.distance);
            let br = fire_modes::bracket(b, attacker, w, &plan, ctx.distance);
            band_label = br;
            area_fix = fire_modes::area_immobile_fix(b, attacker, w, target);
            (adj_br, adj_plan, hex_off) = (br, true, 0);
            extra = ctx.adjust.adjust(b, w, br, Some(&plan)) + plan.tn() + area_fix;
        } else {
            range_mod = weapon_selection::weapon_range_mod(b, attacker, w, ctx.distance);
            let br = weapon_selection::range_bracket(b, attacker, w, ctx.distance);
            band_label = br;
            (adj_br, adj_plan, hex_off, area_fix) = (br, false, 0, 0);
            extra = ctx.adjust.adjust(b, w, br, None);
        }
        let bola = crate::tac_munitions::weapon_modifier(b, attacker, ctx.w_locs.get(&w).map(|v| v.as_slice()).unwrap_or(&[]));
        // a Bola pod in this weapon's arm: +1 (TO:AUE p.180)
        extra += bola;
        let mut range_mod = range_mod.expect("a selected weapon is in range");
        let mut w_aim = if ctx.aim.is_some() && fire_modes::aimable(b, attacker, w, &plan) && (is_immobile(&b.units[target]) || (fire_modes::tc_eligible(b, attacker, w, &plan) && !weapon_rules::is_pulse(b, attacker, w))) { ctx.aim.clone() } else { None };
        let kick_cover = if ctx.kick_ids.contains(&w) { ctx.cover } else { 0 };
        if ctx.kick_ids.contains(&w) {
            extra -= ctx.cover;
            w_aim = None;
        }
        let flat = crate::infantry_fire::flat_number(&b.units[attacker], w);
        let mut tn = flat.unwrap_or(ctx.pre_tn + range_mod + extra);
        // the number in its named items (tn_parts.rs): base items, the range band and a minimum-range penalty, the weapon's own changes, the round's own
        let (tn_text, tn_closed) = {
            use crate::tn_parts as tp;
            if let Some(n) = flat {
                let p = vec![("bomb drop: Gunnery Skill alone".to_string(), n)];
                (tp::text(&p), p)
            } else if plan.kind == "homing" {
                let p = vec![("homing missile: flat number".to_string(), wp::HOMING_TN)];
                (tp::text(&p), p)
            } else {
                let mut p = ctx.parts.clone();
                let band = match band_label { Some("medium") => crate::combat::RANGE_MOD_MEDIUM, Some("long") => crate::combat::RANGE_MOD_LONG, _ => crate::combat::RANGE_MOD_SHORT };
                tp::put(&mut p, match band_label { Some("medium") => "medium range", Some("long") => "long range", _ => "short range" }, band);
                tp::put(&mut p, "inside the weapon's minimum range", range_mod - band);
                tp::put(&mut p, "a hex target has no movement or terrain", hex_off);
                let mut own: Vec<(String, i64)> = Vec::new();
                ctx.adjust.parts(b, w, adj_br, if adj_plan { Some(&plan) } else { None }, &mut |l, v| own.push((l.to_string(), v)));
                p.extend(own);
                if adj_plan {
                    tp::put(&mut p, &format!("ammunition: {}", plan.label()), plan.tn());
                }
                tp::put(&mut p, "area weapon against an immobile target", area_fix);
                tp::put(&mut p, "Bola pod in the arm", bola);
                tp::put(&mut p, "firing at a unit behind partial cover (kick table)", -kick_cover);
                let p = tp::close(p, tn, "other");
                (tp::text(&p), p)
            }
        };
        // the declared number in its items, for the board's information box (never the roll)
        let wnm = b.units[attacker].items[w].name.clone();
        // a distant shot's target is secret until it lands (Core p.182: the player "secretly" records the hex): it is no declared attack the other side's page may draw
        if plan.kind != "distant" {
            b.decl_math.push((attacker, crate::battle::DeclTarget::Unit(target), wnm, tn, tn_closed));
        }
        if plan.kind == "homing" {
            range_mod = 0;
            extra = 0;
            tn = wp::HOMING_TN;
        }
        if plan.kind == "distant" {
            // p.182: a distant artillery shot is announced now (ammo and heat spent this turn) and rolled next turn
            let _ = (range_mod, extra);
            let dmg = fire_modes::damage_per(b, attacker, w, &plan).unwrap_or(0);
            let splash = wp::splash(b, attacker, w);
            crate::artillery::announce(b, attacker, w, target, tn, dmg, splash);
            continue;
        }
        // (a mortar fired indirectly: its change of number is in `ctx.adjust`, Adjuster::mortar)
        // T16 step 3 (MegaMek setAttackAsAimedOrCalled): a weapon whose number is too high fires unaimed. Against an
        // immobile target the aim costs nothing (not the head), so the number is the same either way.
        if let (Some(_), Some(destruction)) = (&w_aim, ctx.aim_destruction) {
            let damage = b.units[attacker].items[w].damage_per_shot.unwrap_or(0);
            if !crate::bot_aimed_shots::gate(tn, damage, destruction) {
                w_aim = None;
            }
        }
        let roll = b.roll_2d6();
        let mut hit = roll >= tn;
        let wname = b.units[attacker].items[w].name.clone();
        b.log(format!(
            "    {}{}: needs {} ({}){}, rolled {} -> {}{}",
            wname,
            if plan.shots > 1 { format!(" x{}", plan.shots) } else { String::new() },
            tn,
            tn_text,
            w_aim.as_ref().map_or(String::new(), |a| format!(" aimed at {}", a)),
            roll,
            if hit { "HIT" } else { "miss" },
            if ammo_note.is_empty() { String::new() } else { format!(" [{}]", ammo_note) }
        ));
        if b.ev("ATTACK").live() {
            let family = crate::events::weapon_family(&b.units[attacker], w, plan.kind.as_str());
            b.ev("ATTACK").unit(attacker).other(target).sub(family).what(&wname).tn(tn).roll(roll).ok(hit).n(plan.shots).emit(b);
            if ctx.indirect {
                b.ev("INDIRECT_FIRE").unit(attacker).other(target).what(&wname).emit(b);
            }
        }
        let empty: Vec<String> = Vec::new();
        let wl = ctx.w_locs.get(&w).unwrap_or(&empty).clone();
        arcs::note_mech_turret_fire(&mut b.units[attacker], w, &wl, t_dir - ctx.a_facing);
        let first_loc = if wl.is_empty() { "Center Torso".to_string() } else { wl[0].clone() };
        let turn = b.units[attacker].turn_number;
        if adv::is_hvac(b, attacker, w) {
            adv::hvac_smoke(b, attacker, target, turn);
            if roll == adv::HVAC_MISFEED_ROLL && b.units[attacker].infantry().is_none() {
                adv::hvac_misfeed(b, attacker, w, &first_loc);
            }
        }
        if adv::is_tsemp(b, attacker, w) && !adv::tsemp_fired(b, attacker, w, roll, turn, &first_loc) {
            hit = false;
        }
        // CASELESS AMMO (Core pp.191-192; N10): on an attack roll of 2 the feed breaks - the shot misses, the gun is useless
        // for the rest of the battle, and a critical hit check is made, its hits going to the gun
        if plan.munition() == "caseless" && roll == 2 && b.units[attacker].infantry().is_none() {
            hit = false;
            b.units[attacker].items[w].jammed = Some(true);
            let crit = b.roll_2d6();
            b.log(format!("      {} caseless feed breaks (roll 2, p.192): the gun is useless for the rest of the battle; critical check {} -> {}.", wname, crit, if crit >= 8 { "the gun is wrecked" } else { "no critical" }));
            if crit >= 8 {
                adv::destroy_all_slots(b, attacker, w);
            }
        }
        // LASER INSULATOR (TO:AUE p.134): an insulated laser's unmodified attack roll of 2 calls for 2D6; 8 or more is a critical hit on the laser
        if roll == 2 && b.units[attacker].items[w].insulated == Some(true) && !b.is_destroyed(attacker) {
            let crit = b.roll_2d6();
            b.log(format!("      {} insulator: unmodified 2 (TO:AUE p.134), check {} -> {}.", wname, crit, if crit >= 8 { "critical hit: the laser is wrecked" } else { "no damage" }));
            if crit >= 8 {
                adv::destroy_all_slots(b, attacker, w);
            }
        }
        let jam_at = if fire_modes::is_rotary(b, attacker, w) { fire_modes::jam_threshold(&plan) } else { 0 };
        if roll <= jam_at && b.units[attacker].infantry().is_none() { // (field guns do not jam: TO:AUE p.123)
            b.units[attacker].items[w].jammed = Some(true);
            b.log(format!("      {} JAMS (roll {} with {} shots, p.183) - the shots still fire.", wname, roll, plan.shots));
        }
        if weapon_rules::is_streak(b, attacker, w) {
            if hit {
                let note = ammo::spend(b, attacker, w, Some(plan.munition()), Some(plan.kind.as_str()));
                if !note.is_empty() {
                    b.log(format!("      [{}]", note));
                }
            } else {
                report.weapon_heat -= b.units[attacker].items[w].heat.unwrap_or(0);
                b.log("      Streak missed - launcher doesn't fire: no heat, no ammo.");
            }
        }
        report.attacks += 1;
        report.attacks_list.push(DeclaredAttack {
            weapon: w,
            target,
            tn,
            roll,
            hit,
            side: ctx.side.clone(),
            aimed_at: w_aim,
            cover: if ctx.kick_ids.contains(&w) { Cover::Kick } else if ctx.cover > 0 { Cover::Partial } else { Cover::No },
            ams: None,
            apds: None,
            screen: 0,
            fire: Some(plan),
            pod_value: ctx.pod_values.get(&w).copied().unwrap_or(0.0),
        });
    }
}

// =============================================================================================================
// The phase
// =============================================================================================================
/// What the Ranged Attack Phase asks of a bot: whom each unit fires at, and the weapon / twist choice itself
/// (`choose` is THE decision of a declaration; Stage 6 reads it from decisions.json, Stages 7-8 compute it).
pub trait RangedBot {
    /// Princess's damage map starts the phase empty.
    fn reset_assigned(&mut self, _b: &mut Battle) {}
    /// A unit whose declaration is made before the others' (a meddle in the fire phase names one: timeline.rs). Default: none.
    fn declare_first(&self, _b: &Battle) -> Option<UnitId> {
        None
    }
    /// A person's fire selection (Core p.56): see `BotSet::fire_slot`. Default: the slot's own unit.
    fn fire_slot(&mut self, _b: &mut Battle, slot: UnitId, _tail: &[UnitId]) -> UnitId {
        slot
    }
    /// The one enemy a unit fires at (None: nothing to shoot), picked as each unit's turn comes.
    fn target_of(&mut self, b: &mut Battle, attacker: UnitId) -> Option<UnitId>;
    fn choose(&mut self, b: &mut Battle, ctx: &DeclCtx, planner: &mut Planner, attacker: UnitId, target: UnitId) -> DeclChoice;
    fn records_declared_damage(&self, _b: &Battle, _attacker: UnitId) -> bool {
        false
    }
    fn assign_damage(&mut self, _b: &mut Battle, _attacker: UnitId, _target: UnitId, _dmg: f64) {}
    /// See `BotSet::choose_assault`.
    fn choose_assault(&mut self, b: &mut Battle, u: UnitId, offers: &[crate::anti_mech::Offer]) -> Option<usize> {
        crate::anti_mech::stub_assault(b, u, offers)
    }
    /// Does this unit spot for indirect fire this turn: (target, it also fires)? (spotting.rs; default STUB_SPOT)
    fn choose_spot(&mut self, b: &mut Battle, u: UnitId) -> Option<(UnitId, bool)> {
        crate::stubs::stub_spot(b, u)
    }
    /// A PERSON'S split fire (p.64): the next secondary target after the primary and the ones in `done`. `None` = this unit is not asked
    /// (a bot: the STUB_SPLIT_FIRE policy decides); `Some(None)` = no more targets; `Some(Some(t))` = declare on `t` next.
    fn next_secondary(&mut self, _b: &mut Battle, _attacker: UnitId, _primary: UnitId, _done: &[UnitId]) -> Option<Option<UnitId>> {
        None
    }
    /// The unit's primary target as a unit OR A HEX (hex_attack.rs; Core p.56). A bot's is its unit target; a person aims at a hex, and Hydra its artillery.
    fn aim_of(&mut self, b: &mut Battle, attacker: UnitId) -> Option<Aim> {
        self.target_of(b, attacker).map(Aim::Unit)
    }
    /// `next_secondary` for any target, a hex included (a person's). Default: a unit primary asks `next_secondary`; a hex primary, nothing more.
    fn next_secondary_aim(&mut self, b: &mut Battle, attacker: UnitId, primary: &Aim, done: &[Aim]) -> Option<Option<Aim>> {
        match primary {
            Aim::Unit(p) => {
                let units: Vec<UnitId> = done.iter().filter_map(|a| a.unit()).collect();
                self.next_secondary(b, attacker, *p, &units).map(|o| o.map(Aim::Unit))
            }
            Aim::Hex(_) => Some(None),
        }
    }
    /// The weapons at a targeted hex (hex_attack.rs): a person's, or Hydra's launchers. Any other bot: nothing.
    fn hex_declaration(&mut self, _b: &mut Battle, _ctx: &crate::hex_attack::HexCtx) -> crate::hex_attack::HexChoice {
        crate::hex_attack::HexChoice::default()
    }
    /// Which TAG-designated target a homing round goes to when several are in reach (artillery.rs `homing_payload`): the index into `cands`
    /// (nearest first), `number` of `of` rounds being assigned. A bot always takes the nearest (the owner, 2026-12-06); a person is asked.
    fn homing_target(&mut self, _b: &mut Battle, _attacker: UnitId, _weapon: ItemId, _cands: &[crate::artillery::HomingCand], _number: usize, _of: usize) -> usize {
        0
    }
    /// A person's shield question (p.195): `Some(arm)` raises it, `Some(None)`... see `PlayCtl`. Default: no opinion (bots follow STUB_RAISE_SHIELD).
    fn raise_shield(&mut self, _b: &mut Battle, _u: UnitId, _arms: &[String], _phase: &str) -> Option<Option<String>> {
        None
    }
    /// `choose_spot` for any target, a hex included (a person's spot of a hex; spotting.rs).
    fn choose_spot_aim(&mut self, b: &mut Battle, u: UnitId) -> Option<(Aim, bool)> {
        self.choose_spot(b, u).map(|(t, f)| (Aim::Unit(t), f))
    }
    /// One attacker's attacks have just been resolved (damage landed): a step of the replay record (the REC layer's sub-phases). Default: nothing.
    fn step_done(&mut self, _b: &mut Battle, _label: &str) {}
}

/// Step 2 for one attacker. Rolls to-hit for every selected weapon and fills `report`.
pub fn declare_attacks(b: &mut Battle, attacker: UnitId, target: UnitId, report: &mut SideReport, bot: &mut dyn RangedBot) {
    let Prep::Ready(ctx) = prepare_declaration(b, attacker, target, false) else { return };
    b.ev("TARGET_CHOSEN").unit(attacker).other(target).emit(b);
    let mut planner = Planner::new(attacker, target, &ctx.adjust, ctx.ams_share, ctx.pod_values.clone(), Some(ctx.hex_offset));
    let choice = bot.choose(b, &ctx, &mut planner, attacker, target);
    let records = bot.records_declared_damage(b, attacker) && !choice.weapons.is_empty();
    if records {
        let mut rec = |b: &mut Battle, d: f64| bot.assign_damage(b, attacker, target, d);
        finish_declaration(b, &ctx, &mut planner, &choice, report, Some(&mut rec));
    } else {
        finish_declaration(b, &ctx, &mut planner, &choice, report, None);
    }
}

/// Whole phase for any number of units: `order` is the units in declaration / resolution order. Returns the reports,
/// parallel to `order`.
/// `order` with `first` (if it is in it) moved to the front: the declaration order of a phase with a meddle (the others keep their places).
/// The declaration order with each team's units together (teams in the order they first appear): a player's whole list in a row.
pub fn team_blocks(b: &Battle, seq: &[UnitId]) -> Vec<UnitId> {
    let mut teams: Vec<Option<String>> = Vec::new();
    for u in seq {
        let t = b.units[*u].team.clone();
        if !teams.contains(&t) {
            teams.push(t);
        }
    }
    teams.iter().flat_map(|t| seq.iter().copied().filter(move |u| &b.units[*u].team == t)).collect()
}

/// The declaration steps made since `from`, put back in the alternating order (stable, so one unit's own steps keep their order).
pub fn sort_decl_feed(b: &mut Battle, from: usize, rank: &crate::fasthash::IndexMap<UnitId, usize>) {
    let names: Vec<(String, usize)> = rank.iter().filter_map(|(u, r)| b.units[*u].side_name.clone().map(|n| (n, *r))).collect();
    let Some(feed) = b.decl_feed.as_mut() else { return };
    if feed.len() <= from {
        return;
    }
    feed[from..].sort_by_key(|it| {
        let n = it["step"]["unit"].as_str().unwrap_or("");
        names.iter().find(|(m, _)| m == n).map_or(usize::MAX, |(_, r)| *r)
    });
}

pub fn first_of(order: &[UnitId], first: Option<UnitId>) -> Vec<UnitId> {
    let mut v = order.to_vec();
    if let Some(f) = first {
        if let Some(i) = v.iter().position(|x| *x == f) {
            let u = v.remove(i);
            v.insert(0, u);
        }
    }
    v
}
pub fn run_ranged_phase(b: &mut Battle, order: &[UnitId], bot: &mut dyn RangedBot) -> Vec<SideReport> {
    let mut reports: Vec<SideReport> = order.iter().map(|_| SideReport::default()).collect();
    let idx = |u: UnitId| order.iter().position(|x| *x == u).unwrap();
    bot.reset_assigned(b);
    for &m in order {
        b.units[m].ams_used = Some(serde_json::json!({}));
    }
    // spotting for indirect fire is settled before any attack is rolled (spotting.rs)
    b.indirect_pairs.clear();
    b.narc_indirect.clear();
    b.split_fire.clear();
    b.ranged_acted.clear();
    crate::spotting::declare_spotting(b, order, bot);
    // distant artillery announced last turn lands now (p.182; artillery.rs)
    let turn_now = order.first().map_or(0, |u| b.units[*u].turn_number);
    crate::artillery::resolve_pending(b, turn_now);
    for &m in order {
        snapshot_round_capability(&mut b.units[m]);
        crate::piloting_rolls::snapshot_pre_attack_phase(&mut b.units[m]);
        // a person's unit: engine hits now, so the End Phase knows which engine heat came after the flush was chosen (heat.rs)
        let side = b.units[m].side_name.clone().unwrap_or_default();
        if b.player.is_player(&side) {
            let (hits, outside) = (b.units[m].engine_hits, b.units[m].outside_heat.unwrap_or(0));
            let c = b.player.unit_mut(&side);
            c.fire_engine_hits = Some(hits);
            c.fire_outside_heat = Some(outside);
        }
        if !b.is_destroyed(m) {
            gear::declare_raise(b, m, "Ranged", &mut |b, u, a| bot.raise_shield(b, u, a, "Ranged"));
        }
    }
    let mut pairs: Vec<(UnitId, UnitId)> = Vec::new();
    // The declaration order is the phase's own (loser of initiative first, sides alternating: forces::fire_order); a person's side may put
    // ANY of its units that has not declared at each of its slots (Core p.56), so each slot asks `fire_slot` as its turn comes.
    let mut seq = first_of(order, bot.declare_first(b));
    // SIMULTANEOUS ATTACKS (house rule, the owner 2026-12-21): each side is asked for its whole list in a row; the order the declarations
    // COUNT in (resolution, the log, the page's declaration steps) stays the alternating one, `rank`
    let simultaneous = b.cfg.has("SIMULTANEOUS_ATTACKS") && b.cfg.b("SIMULTANEOUS_ATTACKS");
    let rank: crate::fasthash::IndexMap<UnitId, usize> = seq.iter().enumerate().map(|(i, u)| (*u, i)).collect();
    if simultaneous {
        seq = team_blocks(b, &seq);
    }
    let feed_from = b.decl_feed.as_ref().map_or(0, |f| f.len());
    let mut next = 0;
    while next < seq.len() {
        let pick = bot.fire_slot(b, seq[next], &seq[next..]);
        if pick != seq[next] {
            let j = seq[next..].iter().position(|x| *x == pick).expect("fire_slot must name a unit still to declare") + next;
            seq.swap(next, j);
        }
        let attacker = seq[next];
        next += 1;
        let ev0 = b.log.ev.list.len();
        // infantry at close quarters attacks the legs or swarms instead of firing (anti_mech.rs)
        if b.units[attacker].infantry().is_some() && crate::anti_mech::declare(b, attacker, &mut |b, u, o| bot.choose_assault(b, u, o)) {
            if b.decl_feed.is_some() {
                let it = crate::history::decl_item(b, "fire", attacker, &[], false, ev0);
                b.decl_feed.as_mut().unwrap().push(it);
            }
            b.ranged_acted.push(attacker);
            continue;
        }
        // the primary target: a unit, or a hex (a person's; hex_attack.rs)
        let Some(aim) = bot.aim_of(b, attacker) else {
            // a slot that holds fire is still a turn of the declarations (the owner, 2026-12-16: "I don't fire 1. It fires 1."; history::decl_item)
            if b.decl_feed.is_some() {
                let it = crate::history::decl_item(b, "fire", attacker, &[], false, ev0);
                b.decl_feed.as_mut().unwrap().push(it);
            }
            b.ranged_acted.push(attacker);
            // THE SPOTTER THAT HOLDS FIRE TAKES NO +1 (p.70: the Spotter Attacking modifier is for a spotter that attacks). The spot is declared as one that also
            // fires; this slot, a hold, did not reach the clearing below, so the friends firing through it paid an extra +1 ("Indirect fire through a spotter +2")
            spotter_holds_fire(b, attacker);
            // a unit that holds fire still has its distant homing rounds arrive (the owner, 2026-12-06)
            crate::artillery::resolve_homing(b, turn_now, Some(attacker), &mut |b, a, w, c, n, of| bot.homing_target(b, a, w, c, n, of));
            continue;
        };
        let mut rep = std::mem::take(&mut reports[idx(attacker)]);
        match &aim {
            Aim::Unit(target) => {
                let target = *target;
                pairs.push((attacker, target));
                // statistics only: how far the attacker is from the unit it declared on
                if let Some(d) = crate::forces::distance(b, attacker, target) {
                    b.tally.fit(b.units.len());
                    b.tally.track[attacker][4] += d as f64;
                    b.tally.track[attacker][5] += 1.0;
                }
                declare_attacks(b, attacker, target, &mut rep, bot);
            }
            Aim::Hex(h) => { crate::hex_attack::declare(b, attacker, h, &mut rep, bot); },
        }
        // split fire (p.64): further targets with the weapons left, each a secondary target (+1)
        if crate::split_fire::state_of(b, attacker).is_some() {
            let mut done: Vec<Aim> = vec![aim.clone()];
            let mut asked = bot.next_secondary_aim(b, attacker, &aim, &done);
            let secs = match (asked.is_none(), aim.unit()) {
                (true, Some(target)) => crate::stubs::stub_split_fire(b, attacker, target),
                _ => Vec::new(),
            };
            // the primary declaration's twist / flip stands for the secondary targets (one per turn): held locked while
            // they are declared, then put back (an unlocked "no twist" may still twist in the Physical phase)
            let was_locked = b.units[attacker].arc_action_locked;
            b.units[attacker].arc_action_locked = Some(true);
            for sec in secs {
                if Some(sec) == aim.unit() || pairs.contains(&(attacker, sec)) {
                    continue;
                }
                pairs.push((attacker, sec));
                declare_attacks(b, attacker, sec, &mut rep, bot);
            }
            // a person is asked for each further target in turn until they say no more
            while let Some(Some(sec)) = asked {
                done.push(sec.clone());
                match &sec {
                    Aim::Unit(s) => {
                        if !pairs.contains(&(attacker, *s)) {
                            pairs.push((attacker, *s));
                            declare_attacks(b, attacker, *s, &mut rep, bot);
                        }
                    }
                    Aim::Hex(h) => { crate::hex_attack::declare(b, attacker, h, &mut rep, bot); },
                }
                asked = bot.next_secondary_aim(b, attacker, &aim, &done);
            }
            b.units[attacker].arc_action_locked = was_locked;
        }
        let firing: Vec<ItemId> = rep.fired.clone();
        let fired = !firing.is_empty();
        // what this unit declared, for the board's arrows: weapons and target numbers only (the rolls and results come after every declaration)
        let mut targets: Vec<UnitId> = Vec::new();
        for a in &rep.attacks_list {
            if !targets.contains(&a.target) {
                targets.push(a.target);
            }
        }
        for t in targets {
            let ws: Vec<(String, i64)> = rep.attacks_list.iter().filter(|a| a.target == t).map(|a| (b.units[attacker].items[a.weapon].name.clone(), a.tn)).collect();
            b.fire_declared.push((attacker, t, ws));
        }
        reports[idx(attacker)] = rep;
        crate::clubs::maybe_pick_up(b, attacker, fired);
        let can_act = !(b.is_destroyed(attacker) || b.units[attacker].shutdown || all_crew_unconscious(&b.units[attacker]));
        crate::capacitor::declare(b, attacker, &firing, can_act);
        crate::bombast::declare(b, attacker, &firing, can_act);
        b.ranged_acted.push(attacker);
        // this slot's declaration, for the page as it is made (history::decl_item): the units it declared on, in order
        if b.decl_feed.is_some() {
            let mut on: Vec<UnitId> = Vec::new();
            for a in &reports[idx(attacker)].attacks_list {
                if !on.contains(&a.target) {
                    on.push(a.target);
                }
            }
            let it = crate::history::decl_item(b, "fire", attacker, &on, fired, ev0);
            b.decl_feed.as_mut().unwrap().push(it);
        }
        // distant homing rounds this unit fired on an earlier turn arrive now, after its fire plan is committed (the owner, 2026-12-06)
        crate::artillery::resolve_homing(b, turn_now, Some(attacker), &mut |b, a, w, c, n, of| bot.homing_target(b, a, w, c, n, of));
        // p.70: the Spotter Attacking +1 applies only if the spotter attacks this phase; a spotter that did not fire spots with no +1 for
        // the friends who fire after it (the owner, 2026-12-03: the spot is a toggle, the +1 follows from firing)
        if !fired {
            spotter_holds_fire(b, attacker);
        }
    }
    if simultaneous {
        pairs.sort_by_key(|(a, _)| rank.get(a).copied().unwrap_or(usize::MAX));
        sort_decl_feed(b, feed_from, &rank);
    }
    // a homing round whose firer had no slot (not in this phase's order) still arrives
    crate::artillery::resolve_homing(b, turn_now, None, &mut crate::artillery::nearest_pick);
    // AMS (p.206): engaged right after the attack rolls, before any damage lands.
    for &(attacker, target) in &pairs {
        // only this target's share of the attacker's attacks (split fire)
        let all = std::mem::take(&mut reports[idx(attacker)].attacks_list);
        let (mut mine, rest): (Vec<DeclaredAttack>, Vec<DeclaredAttack>) = all.into_iter().partition(|a| a.target == target);
        let mut trep = std::mem::take(&mut reports[idx(target)]);
        crate::ams::engage(b, target, attacker, &mut mine, &mut trep);
        reports[idx(target)] = trep;
        // put the list back in its declared order
        let mut merged: Vec<DeclaredAttack> = Vec::with_capacity(mine.len() + rest.len());
        let (mut m, mut r) = (mine.into_iter().peekable(), rest.into_iter().peekable());
        for t in pairs.iter().filter(|(a, _)| *a == attacker).map(|(_, t)| *t) {
            if t == target {
                merged.extend(m.by_ref());
            } else {
                while r.peek().is_some_and(|x| x.target == t) {
                    merged.push(r.next().unwrap());
                }
            }
        }
        merged.extend(r);
        reports[idx(attacker)].attacks_list = merged;
    }
    crate::anti_mech::resolve(b);
    for &(attacker, target) in &pairs {
        let hp_before = total_hp(&b.units[target]);
        let attacks: Vec<DeclaredAttack> = reports[idx(attacker)].attacks_list.iter().filter(|a| a.target == target).cloned().collect();
        for attack in &attacks {
            let w = attack.weapon;
            let wname = b.units[attacker].items[w].name.clone();
            if b.log.ev.on {
                b.event_actor(Some((attacker, wname.clone())));
            }
            let tname = b.units[target].side_name.clone().unwrap_or_default();
            // the Lab's tallies: what this shot did to the target (read-only: nothing here touches the dice or the rules)
            let hp_num = |n: Num| match n { Num::I(i) => i as f64, Num::F(f) => f };
            let (hp0, dead0) = (hp_num(total_hp(&b.units[target])), b.is_destroyed(target));
            // whose attack the lines below resolve (bug B17, the owner 2026-11-22: report each hit where it happens): the play report
            // puts them under that attack's roll. A known change from the answer key (its test `stage6_battles.rs` was removed 2026-11-24).
            let homing_miss = !attack.hit && attack.fire.as_ref().is_some_and(|f| f.kind == "homing");
            let area_miss = !attack.hit && (attack.fire.as_ref().is_some_and(|f| f.kind == "artillery") || wp::is_art_cannon(b, attacker, w));
            let bomb = crate::infantry_fire::is_bomb(&b.units[attacker], w);
            if attack.hit || homing_miss || area_miss || bomb {
                let a_name = b.units[attacker].side_name.clone().unwrap_or_default();
                b.log(format!("  [Resolve] {} -> {}: {}", a_name, tname, wname));
            }
            if attack.hit {
                reports[idx(attacker)].hits += 1;
                if adv::is_tsemp(b, attacker, w) {
                    b.log(format!("    {} hit:", wname));
                    let turn = b.units[attacker].turn_number;
                    adv::tsemp_hit(b, attacker, target, turn);
                    continue;
                }
                // ARMOR-PIERCING AMMO (Core p.191; N10): a hit that damages only armor makes a critical check, -3 / -2 / -1 by
                // the autocannon's size
                let ap = attack.fire.as_ref().is_some_and(|f| f.munition() == "ap");
                let vehicle = b.units[target].vehicle().is_some();
                b.shot_torpedo = vehicle && crate::weapon_rules::is_torpedo(&b.units[attacker], w);
                b.shot_below = vehicle && water::fire_state(b, attacker) == water::SUBMERGED;
                if ap && vehicle {
                    // every armor-piercing hit on a vehicle rolls on its critical column (TW p.192), at the round's own modifier (Core p.191)
                    let dmg = b.units[attacker].items[w].damage_per_shot.unwrap_or(0);
                    b.shot_ap = Some(if dmg <= 2 { -3 } else if dmg <= 5 { -2 } else { -1 });
                }
                let before: Vec<(String, f64, f64)> = if ap { armor_and_structure(&b.units[target]) } else { Vec::new() };
                b.buildings.shooter = b.board.interiors.then_some(attacker);
                resolve_one_attack(b, attacker, target, attack);
                b.buildings.shooter = None;
                b.shot_ap = None;
                (b.shot_torpedo, b.shot_below) = (false, false);
                if ap && (b.units[target].kind_data.is_none() || b.units[target].proto().is_some()) && !b.is_destroyed(target) {
                    let after = armor_and_structure(&b.units[target]);
                    let structure_hit = before.iter().zip(after.iter()).any(|(x, y)| y.2 < x.2);
                    let armor_hit = before.iter().zip(after.iter()).find(|(x, y)| y.1 < x.1).map(|(x, _)| x.0.clone());
                    if let (false, Some(loc)) = (structure_hit, armor_hit) {
                        let dmg = b.units[attacker].items[w].damage_per_shot.unwrap_or(0);
                        let modifier = if dmg <= 2 { -3 } else if dmg <= 5 { -2 } else { -1 };
                        let hardened = matches!(b.units[target].armor_type.get(&loc), Some(crate::mech_state::ArmorType::Hardened) | Some(crate::mech_state::ArmorType::AntiPenetrativeAblation));
                        if hardened {
                            b.log("      Armor-piercing round against hardened or ablation armor: no armor-piercing check (pp.191, 201).");
                        } else {
                            b.log(format!("      Armor-piercing round damaged only armor in {}: armor-piercing check ({:+}, p.191).", loc, modifier));
                            crate::damage_resolution::check_critical(b, target, &loc, false, modifier);
                        }
                    }
                }
                if adv::is_taser(b, attacker, w) {
                    let turn = b.units[attacker].turn_number;
                    adv::taser_hit(b, attacker, target, turn);
                }
            } else if bomb {
                crate::infantry_fire::drop_bomb(b, attacker, w, false);
            } else if attack.fire.as_ref().is_some_and(|f| f.kind == "homing") {
                b.log(format!("    {} homing missile misses (rolled {}): it strikes {}'s hex for {} area-effect damage (p.190).", wname, attack.roll, tname, wp::HOMING_AE));
                resolve_area(b, target, wp::HOMING_AE, &attack.side, attack.cover);
            } else if attack.fire.as_ref().is_some_and(|f| f.kind == "artillery") || wp::is_art_cannon(b, attacker, w) {
                resolve_area_miss(b, attacker, target, attack);
            } else if let Some(plan) = attack.fire.clone().filter(|f| crate::tac_munitions::is_swarm(f.munition())) {
                // a swarm flight that missed its target goes on to those beside it (TO:AUE p.183)
                if crate::tac_munitions::swarm_works(b, attacker, target, plan.munition()) {
                    let col = fire_modes::column(b, attacker, w, &plan).unwrap_or(0);
                    let per = fire_modes::damage_per(b, attacker, w, &plan).unwrap_or(1);
                    let modi = fire_modes::cluster_modifier(b, attacker, w, &plan);
                    let a_name = b.units[attacker].side_name.clone().unwrap_or_default();
                    b.log(format!("  [Resolve] {} -> {}: {} (missed; the swarm flies on)", a_name, tname, wname));
                    crate::tac_munitions::swarm_on(b, attacker, w, target, attack.tn, col, modi, per, &plan, attack.cover);
                }
            }
            b.tally.fit(b.units.len());
            let turn_now = b.units[attacker].turn_number;
            let ws = b.tally.weapons[attacker].entry(wname.clone()).or_insert([0.0; 5]);
            ws[0] += 1.0;
            if attack.hit { ws[1] += 1.0; }
            ws[2] += (hp0 - hp_num(total_hp(&b.units[target]))).max(0.0);
            if ws[4] != turn_now as f64 { ws[3] += 1.0; ws[4] = turn_now as f64; }
            if !dead0 && b.is_destroyed(target) { b.tally.kills[attacker] += 1; }
        }
        b.event_actor(None);
        let dealt = hp_before - total_hp(&b.units[target]);
        reports[idx(attacker)].damage_dealt += match dealt {
            Num::I(i) => i as f64,
            Num::F(f) => f,
        };
        // a replay step per declared attack, in declaration order (REC layer): the state with this attacker's damage landed
        if b.log.ev.on {
            b.step_info = Some(serde_json::json!({"k": "fire", "unit": attacker, "target": target}));
            let label = format!("{} fires at {}", b.units[attacker].side_name.clone().unwrap_or_default(), b.units[target].side_name.clone().unwrap_or_default());
            bot.step_done(b, &label);
        }
    }
    for &m in order {
        b.units[m].ams_used = Some(serde_json::Value::Null);
        gear::lower(&mut b.units[m]);
        electronics::activate_pods(&mut b.units[m]);
        fire_modes::resolve_unjams(b, m);
        crate::capacitor::end_phase(b, m);
        crate::bombast::end_phase(b, m);
    }
    electronics::activate_hex_pods(b);
    // hexes that took enough heat or inferno missiles this phase catch fire at its end (Core p.123; hex_attack.rs)
    if !b.hex_ignition.is_empty() {
        crate::hex_attack::ignite(b);
    }
    // and the smoke its shots made is there from the next phase on (Core p.190)
    smoke::settle(b);
    for &m in order {
        let forced_bola = crate::tac_munitions::take_bola_psr(b, m);
        b.with_piloting(m, |b| crate::piloting_rolls::resolve_weapon_phase_psr(b, m, &forced_bola));
        crate::piloting_rolls::resolve_consciousness_checks(b, m, "Attack Phase");
    }
    // this phase's declarations end with it: next turn's firing order is worked out before its phase begins, and must not
    // see them (split fire's primaries would make its dry runs secondary attacks)
    b.split_fire.clear();
    b.indirect_pairs.clear();
    b.narc_indirect.clear();
    b.fire_declared.clear();
    b.decl_math.clear();
    // the heat of AMS that engaged an Apollo saturation salvo at a hex (Core p.206: an AMS shot makes its heat; hex_attack.rs)
    for (u, h) in std::mem::take(&mut b.ams_heat_owed) {
        reports[idx(u)].weapon_heat += h;
    }
    reports
}

/// (location, armor front + rear, structure) of every location: what an armor-piercing hit changed (N10).
pub fn armor_and_structure(m: &Mech) -> Vec<(String, f64, f64)> {
    let f = |n: Num| match n {
        Num::I(i) => i as f64,
        Num::F(x) => x,
    };
    m.locations.iter().map(|(l, v)| (l.clone(), f(v.armor) + v.rear_armor.map_or(0.0, f), f(v.structure))).collect()
}
