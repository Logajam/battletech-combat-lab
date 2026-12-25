// Translated from INTEGRATION__electronics.py (session 22): Artemis IV / V, Narc pods, ECM. (pod_value, which prices
// with the Planner, and log_controls come with fire_modes.)
use crate::fasthash::HashSet;

use crate::battle::{Battle, UnitId};
use crate::equipment::{ItemId, Slot};
use crate::equipment_systems::active_stealth;
use crate::mech_state::{Mech, NarcPod};
use crate::weapon_rules::{is_ams, is_cluster, is_streak, canonical_name};

pub fn artemis_bonus(kind: i64) -> (i64, i64) {
    if kind == 5 { (-1, 3) } else { (0, 2) }
}
pub const ATM_CLUSTER: i64 = 2;
pub const NARC_TN: i64 = -1;
pub const NARC_CLUSTER: i64 = 2;
pub const SINGLE_MISSILE_KILL_CHANCE: f64 = 0.5;

/// electronics.FireControl
#[derive(Clone, Debug, PartialEq)]
pub struct FireControl {
    pub munition: String,
    pub tn: i64,
    pub cluster: i64,
    pub streak_lock: bool,
    pub note: String,
}

impl FireControl {
    pub fn plain() -> FireControl {
        FireControl { munition: "standard".into(), tn: 0, cluster: 0, streak_lock: true, note: String::new() }
    }
}

fn norm(name: &str) -> String {
    name.replace([' ', '-'], "").to_uppercase()
}

/// Items that do nothing now: destroyed, or ("Activated", Core p.180) switched off. Artemis / Apollo links, ECM suites and C3 all ask here.
pub fn dead(mech: &Mech) -> HashSet<ItemId> {
    let mut d: HashSet<ItemId> = mech.destroyed_slot_info.values().filter_map(|i| i.instance_id).collect();
    for k in &mech.systems_off {
        if let Some(id) = k.strip_prefix("item:").and_then(|n| n.parse::<ItemId>().ok()) {
            d.insert(id);
        }
    }
    d
}

pub fn is_narc(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    canonical_name(b, u, w).contains("NARC")
}

pub fn is_atm(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    crate::weapon_rules::canon(b, u, w).atm
}

fn artemis_kind_of(m: &Mech, slot: ItemId) -> Option<i64> {
    let it = &m.items[slot];
    if it.category.as_deref() == Some("ammo") {
        return None;
    }
    let n = norm(&it.name);
    if n.contains("ARTEMISV") {
        Some(5)
    } else if n.contains("ARTEMISIV") {
        Some(4)
    } else {
        None
    }
}

fn is_ecm(m: &Mech, slot: ItemId) -> bool {
    let it = &m.items[slot];
    if it.category.as_deref() == Some("ammo") {
        return false;
    }
    let n = norm(&it.name);
    n.contains("ECM") || n.contains("WATCHDOG") || n.contains("NOVACEWS") || n.contains("CLNCEWS") || n.contains("ELECTRONICWARFARE")
}

/// Once per battle (fresh clone): link Artemis FCS to launchers, find the ECM suites, clear the pods.
pub fn attach(b: &mut Battle, u: UnitId) {
    b.units[u].narc_pods = Vec::new();
    b.units[u].ecm_suites = Vec::new();
    let mut seen: HashSet<ItemId> = HashSet::default();
    let mut fcs_by_loc: crate::fasthash::IndexMap<String, Vec<(ItemId, i64)>> = crate::fasthash::IndexMap::default();
    let mut launchers_by_loc: crate::fasthash::IndexMap<String, Vec<ItemId>> = crate::fasthash::IndexMap::default();
    let locs: Vec<String> = b.units[u].crits.keys().cloned().collect();
    for loc in &locs {
        let slots: Vec<ItemId> = b.units[u].crits[loc].iter().filter_map(|s| if let Slot::Item(i) = s { Some(*i) } else { None }).collect();
        for slot in slots {
            if !seen.insert(slot) {
                continue;
            }
            if let Some(kind) = artemis_kind_of(&b.units[u], slot) {
                fcs_by_loc.entry(loc.clone()).or_default().push((slot, kind));
            } else if is_ecm(&b.units[u], slot) {
                b.units[u].ecm_suites.push(slot);
            } else if b.units[u].items[slot].category.as_deref() == Some("weapon")
                && is_cluster(b, u, slot)
                && !is_streak(b, u, slot)
                && !is_narc(b, u, slot)
                && !is_atm(b, u, slot)
                && !is_ams(b, u, slot)
            {
                launchers_by_loc.entry(loc.clone()).or_default().push(slot);
            }
        }
    }
    attach_laser_insulators(b, u, &locs);
    let mut leftover_fcs: Vec<(ItemId, i64)> = Vec::new();
    let mut leftover_launchers: Vec<ItemId> = Vec::new();
    for loc in &locs {
        let fcs = fcs_by_loc.get(loc).cloned().unwrap_or_default();
        let launchers = launchers_by_loc.get(loc).cloned().unwrap_or_default();
        for ((slot, kind), w) in fcs.iter().zip(launchers.iter()) {
            b.units[u].items[*w].artemis = Some((*slot, *kind));
        }
        leftover_fcs.extend(fcs.iter().skip(launchers.len()).cloned());
        leftover_launchers.extend(launchers.iter().skip(fcs.len()).cloned());
    }
    for ((slot, kind), w) in leftover_fcs.iter().zip(leftover_launchers.iter()) {
        b.units[u].items[*w].artemis = Some((*slot, *kind));
    }
}

/// 4 / 5 for a live linked FCS, else None.
pub fn artemis_kind(mech: &Mech, weapon: ItemId) -> Option<i64> {
    let (slot, kind) = mech.items[weapon].artemis?;
    if dead(mech).contains(&slot) { None } else { Some(kind) }
}

pub fn live_ecm(mech: &Mech) -> Vec<ItemId> {
    let d = dead(mech);
    mech.ecm_suites.iter().copied().filter(|s| !d.contains(s)).collect()
}

/// Does this mech's ECM jam its enemies right now?
pub fn hostile_field(mech: &Mech) -> bool {
    if mech.shutdown || live_ecm(mech).is_empty() {
        return false;
    }
    !active_stealth(mech).iter().any(|k| *k != "chameleon")
}

/// How far this unit's ECM reaches: 6 hexes (p.200), but 3 when every working suite is a Nova CEWS (the owner, 2026-12-09) or an Electronic Warfare
/// Equipment (TO:AUE p.123: 3 hexes for its probe and its ECM).
pub fn field_radius(mech: &Mech) -> i64 {
    // battle armor's suite screens the squad's own hex only (TW p.228)
    if mech.infantry().is_some() {
        return 0;
    }
    let live = live_ecm(mech);
    if !live.is_empty() && live.iter().all(|s| crate::equipment_systems::is_nova(&mech.items[*s]) || crate::equipment_systems::is_ew_equipment(&mech.items[*s])) { crate::equipment_systems::NOVA_RANGE } else { 6 }
}

pub fn angel_field(mech: &Mech) -> bool {
    hostile_field(mech) && live_ecm(mech).iter().any(|s| norm(&mech.items[*s].name).contains("ANGEL"))
}

pub fn as_if_jammed(mech: &Mech) -> bool {
    active_stealth(mech).iter().any(|k| *k == "stealth_armor" || *k == "void_signature") || crate::advanced_weapons::as_if_jammed(mech)
}

/// Is unit `at` standing within the radius of working ECM that is hostile to unit `to` (Core p.200)? Any ECM carrier of the other team counts, so a
/// unit next to an ECM carrier is covered too (the owner, 2026-12-10: "The engine should always follow the book ... the guy next to the guy with ECM gets
/// protection too"). Before this the engine only asked whether the TARGET itself carried ECM.
pub fn in_ecm_hostile_to(b: &mut Battle, to: UnitId, at: UnitId) -> bool {
    if ecm_pod_hostile_to(b, to, at) || crate::chaff::unit_in_cloud(b, at) {
        return true; // a chaff cloud is a one-hex ECM field that nothing takes down, hostile to friend and foe (TO:AUE p.111)
    }
    for e in 0..b.units.len() {
        if !b.units[e].ecm_suites.is_empty() && b.units[e].team != b.units[to].team {
            b.is_destroyed(e); // a carrier that died since the last look is marked before its field is read
        }
    }
    in_field_hostile_to(b, to, at, false)
}

/// Is unit `at` within the radius of a working suite carried by any unit hostile to `to` (Core p.200)? `angel`: only an Angel suite counts, the one
/// kind that stops a Streak lock (p.187) and a Bloodhound probe (p.197). The carrier need not be the target: a neighbour's field covers it too, and
/// the attacker may be the one standing in it (certification 2026-12-22: the Streak and probe rules asked only whether the target carried a suite).
pub fn in_field_hostile_to(b: &Battle, to: UnitId, at: UnitId, angel: bool) -> bool {
    let xy = |u: UnitId| b.units[u].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok());
    let Some(p) = xy(at) else { return false };
    let team = &b.units[to].team;
    (0..b.units.len()).any(|e| {
        let m = &b.units[e];
        !m.ecm_suites.is_empty() && &m.team != team && !m.destroyed && (if angel { angel_field(m) } else { hostile_field(m) }) && xy(e).is_some_and(|q| crate::los::hex_distance(q, p) <= field_radius(m))
    })
}

/// A Streak launcher gets no lock: the attacker or the target is within a hostile Angel ECM field (Core p.187).
pub fn streak_lock_lost(b: &Battle, attacker: UnitId, target: UnitId) -> bool {
    in_field_hostile_to(b, attacker, attacker, true) || in_field_hostile_to(b, attacker, target, true)
}

/// Artemis IV / V (and an ATM's built-in Artemis) are lost when the attacker or the target stands in ECM hostile to the attacker (p.200); the
/// missiles still fly as plain ones.
pub fn artemis_blocked(b: &mut Battle, attacker: UnitId, target: UnitId) -> bool {
    as_if_jammed(&b.units[attacker]) || in_ecm_hostile_to(b, attacker, attacker) || in_ecm_hostile_to(b, attacker, target)
}

/// A Narc pod's homing is lost while the pod's carrier stands in ECM hostile to the pod's owner (p.200). The launcher itself is not affected.
pub fn narc_blocked(b: &mut Battle, owner: UnitId, target: UnitId) -> bool {
    in_ecm_hostile_to(b, owner, target)
}

/// Does `target` carry a homing pod fired by `attacker` or any unit of its TEAM (Core pp.188, 193: the pod marks the target for every friendly unit's
/// Narc-equipped missiles, not only the launcher's own)? `effective_only`: one that already works (from the phase after it hit).
pub fn friendly_homing_pod(b: &Battle, attacker: UnitId, target: UnitId, effective_only: bool) -> bool {
    let (t, team) = (&b.units[target], &b.units[attacker].team);
    t.narc_pods.iter().any(|p| {
        p.kind == "homing"
            && (p.effective || !effective_only)
            && !t.locations[p.location.as_str()].destroyed
            && b.units.iter().find(|u| u.side_name.as_deref() == Some(p.owner.as_str())).is_some_and(|o| &o.team == team)
    })
}

/// A working homing pod of `attacker`'s team on `target` (p.193).
pub fn homing_working(b: &mut Battle, attacker: UnitId, target: UnitId) -> bool {
    friendly_homing_pod(b, attacker, target, true) && !narc_blocked(b, attacker, target)
}

/// Does `mech` carry a pod of `kind` (ECM, haywire, Nemesis; Core p.193) that has taken effect and sits in a location still standing?
pub fn has_pod(mech: &Mech, kind: &str) -> bool {
    mech.narc_pods.iter().any(|p| p.kind == kind && p.effective && !mech.locations[p.location.as_str()].destroyed)
}

/// An effective ECM pod on unit `at` from a unit hostile to `to` (Core p.193: "treat the target as if within an ECM field hostile to it"; the pod
/// has no radius and works on its carrier only).
pub fn ecm_pod_hostile_to(b: &Battle, to: UnitId, at: UnitId) -> bool {
    pod_hostile_to(b, "ecm", &b.units[to].team, at)
}

/// Does unit `at` carry a working pod of `kind` fired by a unit NOT on `team`?
pub fn pod_hostile_to(b: &Battle, kind: &str, team: &Option<String>, at: UnitId) -> bool {
    b.units[at].narc_pods.iter().any(|p| {
        p.kind == kind
            && p.effective
            && !b.units[at].locations[p.location.as_str()].destroyed
            && b.units.iter().find(|u| u.side_name.as_deref() == Some(p.owner.as_str())).is_some_and(|o| &o.team != team)
    })
}

/// A haywire pod on this unit (Core p.193): +1 to every ranged attack it makes, and it cannot spot for indirect fire.
pub fn haywire_on(mech: &Mech) -> bool {
    has_pod(mech, "haywire")
}

pub fn attach_pod(target: &mut Mech, location: &str, owner_side: &str, kind: &str) {
    target.narc_pods.push(NarcPod { kind: kind.to_string(), effective: false, location: location.to_string(), owner: owner_side.to_string() });
}

/// in the name of every iNarc launcher
const IMPROVED: &str = "INARC";

/// A vehicle that neither moved nor fired this turn, its crew not stunned, gets rid of its iNarc pods in the End Phase; a Narc beacon stays for good
/// (TW p.139). A homing pod does not say what fired it: its owner's launcher does.
pub fn shed_pods(b: &mut Battle, u: UnitId) {
    if b.units[u].narc_pods.is_empty() || b.is_destroyed(u) {
        return;
    }
    let m = &b.units[u];
    if !m.vehicle().is_some_and(|v| !v.stunned(m.turn_number)) {
        return;
    }
    if m.mp_spent > 0 || m.move_mode != "Stand Still" || m.weapons_fired_this_turn.as_ref().is_some_and(|f| !f.is_empty()) {
        return;
    }
    let improved = |p: &NarcPod| {
        p.kind != "homing" || b.units.iter().find(|o| o.side_name.as_deref() == Some(p.owner.as_str())).is_some_and(|o| o.items.iter().any(|i| i.category.as_deref() == Some("weapon") && i.name.to_uppercase().replace([' ', '-'], "").contains(IMPROVED)))
    };
    let keep: Vec<NarcPod> = m.narc_pods.iter().filter(|p| !improved(p)).cloned().collect();
    let off = m.narc_pods.len() - keep.len();
    if off > 0 {
        b.units[u].narc_pods = keep;
        b.log(format!("  [End] {}'s crew takes {} iNarc pod{} off: it neither moved nor fired (TW p.139).", b.units[u].name_of(), off, if off == 1 { "" } else { "s" }));
    }
}

/// A NEMESIS POD LYING IN A HEX. The owner, 2026-12-12: "weapons can fire at any target. And in the case of Inarc, Nemesis pods that are fired at a hex
/// still attract fire." The ruling comes from the BattleTech forums, per the owner; the rulebooks say "'Mech" for the tagged unit (Core p.194), and
/// the owner reads that wording as any unit or target ("the writers were lazy and just substituted in mech as the most common case"). An iNarc Nemesis
/// pod that hits a hex stays there for the battle and, from the next phase, draws the missiles of the pod's ENEMIES as a tagged unit would: Narc,
/// Artemis IV and semi-guided missiles whose line runs through the hex, and Arrow IV homing rounds aimed next to it (`nemesis_redirect`,
/// artillery.rs `homing_payload`). Missiles drawn into an empty pod hex strike the ground: no effect (a homing round bursts there, area effect).
/// The owner, 2026-12-12: any pod can technically sit in a hex, but Nemesis is the only one likely to do anything; Narc and ECM pods in a hex
/// "would be edge cases for a set of rules we haven't added yet", so only Nemesis pods are kept here. Drawn missiles doing nothing even with a
/// unit standing in the hex, and pods lasting the whole battle, both stand as built (the owner, 2026-12-12: "Both stand").
#[derive(Clone, Debug, PartialEq)]
pub struct HexPod {
    pub hex: String,
    /// the side that fired it, and that side's team (a pod is hostile to every other team)
    pub owner: String,
    pub team: Option<String>,
    /// works from the phase after it lands, like a pod on a unit (p.193)
    pub effective: bool,
}

/// What a Nemesis pod draws an attack onto: a unit carrying one, or a hex where one lies.
#[derive(Clone, Debug, PartialEq)]
pub enum NemesisPull {
    Unit(UnitId),
    Hex(String),
}

/// An iNarc Nemesis pod hit hex `hex`: it lies there from now on.
pub fn place_hex_pod(b: &mut Battle, attacker: UnitId, hex: &str) {
    let owner = b.units[attacker].side_name.clone().unwrap_or_default();
    let team = b.units[attacker].team.clone();
    b.chaff.hex_pods.push(HexPod { hex: hex.to_string(), owner, team, effective: false });
}

/// The working Nemesis pods lying in hexes that are hostile to `team`.
pub fn hex_pods_hostile_to<'a>(b: &'a Battle, team: &'a Option<String>) -> impl Iterator<Item = &'a HexPod> + 'a {
    b.chaff.hex_pods.iter().filter(move |p| p.effective && &p.team != team)
}

/// End of the Ranged phase: Nemesis pods that landed in hexes this phase take effect from the next one.
pub fn activate_hex_pods(b: &mut Battle) {
    for p in b.chaff.hex_pods.iter_mut() {
        p.effective = true;
    }
}

/// End of the Ranged phase: pods that hit take effect from the next phase (p.193).
pub fn activate_pods(mech: &mut Mech) {
    for p in mech.narc_pods.iter_mut() {
        p.effective = true;
    }
}

/// Munition kinds the weapon can fire right now (live bins with shots), in set order of first appearance.
pub fn munitions(mech: &Mech, weapon: ItemId) -> Vec<String> {
    if !mech.items[weapon].needs_ammo.unwrap_or(false) {
        return vec!["standard".into()];
    }
    let mut out: Vec<String> = Vec::new();
    for bin in crate::ammo::bins_for(mech, weapon) {
        let m = mech.items[bin].munition.clone().unwrap_or_else(|| "standard".into());
        if !out.contains(&m) {
            out.push(m);
        }
    }
    out
}

/// FireControl of `weapon` firing `munition` at `target` now.
pub fn control_for(b: &mut Battle, attacker: UnitId, weapon: ItemId, target: UnitId, munition: &str) -> FireControl {
    if b.units[attacker].items[weapon].damage_type.as_deref() != Some("Missile") {
        // AUTOCANNON MUNITIONS (Core pp.191-192; N10): precision rounds take up to 2 off the target's movement modifier
        return match munition {
            "precision" => {
                let relief = crate::attack_resolution::target_tmm(&b.units[target]).clamp(0, 2);
                FireControl { munition: munition.into(), tn: -relief, note: format!("precision rounds -{}", relief), ..FireControl::plain() }
            }
            "ap" => FireControl { munition: munition.into(), note: "armor-piercing rounds".into(), ..FireControl::plain() },
            "caseless" => FireControl { munition: munition.into(), note: "caseless rounds".into(), ..FireControl::plain() },
            // FLAK (Core p.192): a cluster of the autocannon's rating in 5-point groups (fire_modes.rs); no to-hit change
            "flak" => FireControl { munition: munition.into(), note: "flak rounds".into(), ..FireControl::plain() },
            "smoke" => FireControl { munition: munition.into(), note: "smoke rounds".into(), ..FireControl::plain() },
            "inferno_iv" => FireControl { munition: munition.into(), note: "inferno IV rounds".into(), ..FireControl::plain() },
            "thunder" => FireControl { munition: munition.into(), note: "thunder IV rounds".into(), ..FireControl::plain() },
            _ => FireControl::plain(),
        };
    }
    let lock = !(is_streak(b, attacker, weapon) && streak_lock_lost(b, attacker, target));
    let cluster_weapon = is_cluster(b, attacker, weapon);
    let (mut tn, mut cluster, mut note) = (0, 0, String::new());
    // Core p.70: no Artemis FCS bonus of any kind applies to an indirect fire attack
    let indirect = b.indirect_pairs.contains(&(attacker, target));
    if is_atm(b, attacker, weapon) {
        if !indirect && !artemis_blocked(b, attacker, target) {
            cluster = ATM_CLUSTER;
            note = "ATM Artemis".into();
        }
    } else if munition == "narc" && indirect && homing_working(b, attacker, target) {
        // Core p.70 / p.193: fired indirectly at a Narc pod: no -1 and no +2 cluster, and the spotter's modifiers are left out
        tn = b.narc_indirect.iter().find(|x| (x.0, x.1) == (attacker, target)).map_or(0, |x| x.2);
        note = "Narc homing, indirect (no spotter needed)".into();
    } else if munition == "narc" && homing_working(b, attacker, target) {
        tn = NARC_TN;
        cluster = if cluster_weapon { NARC_CLUSTER } else { 0 };
        note = "Narc homing".into();
    } else if munition == "ax" {
        // ACID (AX) MISSILES (Core p.192): -1 on the Cluster Hits Table; the 3-point damage is in `damage_resolution`
        cluster = if cluster_weapon { -1 } else { 0 };
        note = "acid (AX) missiles: -1 cluster".into();
    } else if munition == "thunder" {
        note = "thunder missiles (lay a minefield)".into();
    } else if munition == "mine_clearance" {
        note = "mine clearance missiles (clear a hex of mines)".into();
    } else if munition == "tandem" {
        note = "tandem-charge warheads".into();
    } else if munition == "magnetic_pulse" {
        note = "magnetic pulse missiles (no damage)".into();
    } else if munition == "incendiary" {
        note = "incendiary missiles (flight 20% smaller)".into();
    } else if crate::tac_munitions::is_swarm(munition) {
        note = if crate::tac_munitions::swarm_works(b, attacker, target, munition) { "swarm: the misses go on to the next target".into() } else { "swarm in hostile ECM: plain LRMs".into() };
    } else if munition == "bola" {
        tn = 1;
        note = "Bola pod +1".into();
    } else if munition == "semiguided" {
        // SEMI-GUIDED LRMs (Core p.193; N10): -1 on the Cluster Hits Table, unless the target is designated by TAG; then, fired
        // directly, they ignore partial cover, take 2 off the target hex's terrain modifier and +2 on the Cluster Hits Table.
        // (Indirect, the owner 2026-12-12: the spotter's modifiers and the target hex's terrain go, below.)
        if b.units[target].tag_designated.is_some() && !indirect {
            let (cover, hex_mod) = semi_guided_relief(b, attacker, target);
            tn = -(cover + hex_mod);
            cluster = if cluster_weapon { 2 } else { 0 };
            note = format!("semi-guided on TAG: -{} to hit, +2 cluster", cover + hex_mod);
        } else if b.units[target].tag_designated.is_some() && indirect {
            // INDIRECT at a TAG-designated target (Core p.193, p.70; the owner, 2026-12-12): the spotter's line, movement and attacking modifiers
            // and the target hex's terrain are ignored (the +1 for indirect fire stays); no cluster bonus, and the -1 is lost too
            let sp_mods = crate::spotting::best_spotter(b, attacker, target).map_or(0, |sp| sp.los_modifier + sp.extra - crate::spotting::INDIRECT_MODIFIER);
            tn = -sp_mods;
            note = format!("semi-guided indirect on TAG: spotter and hex terrain ignored ({:+} to hit)", -sp_mods);
        } else {
            cluster = if cluster_weapon { -1 } else { 0 };
            note = "semi-guided, no TAG: -1 cluster".into();
        }
    } else if munition == "heat_seeking" {
        // HEAT-SEEKING MISSILES (TO:AUE p.181): against a unit that is overheated the to-hit modifier equals its heat movement penalty (a
        // bonus: 12 points over = -2); against a cool one +1. A target standing in a burning hex ("on fire") takes a further -2; a shot fired
        // into or through a burning hex takes +2 as well. (A burning hex is a fire of this engine's `fires`, Core p.123; the aft-hexside
        // clause is for aerospace units, which the engine has none of.)
        let pen = b.units[target].heat_mp_penalty;
        tn = if pen > 0 { -pen } else { 1 };
        let mut parts = vec![if pen > 0 { format!("target's heat movement penalty {} -> {}", pen, tn) } else { "cool target +1".to_string() }];
        if b.units[target].hex.as_ref().is_some_and(|h| b.fires.contains(crate::hex_geometry::ground_label(h))) {
            tn -= 2;
            parts.push("target on fire -2".into());
        }
        if line_crosses_fire(b, attacker, target) {
            tn += 2;
            parts.push("through a burning hex +2".into());
        }
        note = format!("heat-seeking: {}", parts.join(", "));
    } else if munition == "ftl" {
        // FOLLOW-THE-LEADER LRMs (TO:AUE p.180): +2 to hit, +1 on the Cluster Hits Table, and every missile that hits lands in one location
        // (attack_resolution.rs); plain LRMs when they pass into or through hostile ECM (`ftl_plain`).
        if ftl_plain(b, attacker, target) {
            note = "follow-the-leader: hostile ECM, plain LRMs".into();
        } else {
            tn = 2;
            cluster = if cluster_weapon { 1 } else { 0 };
            note = "follow-the-leader: +2 to hit, +1 cluster".into();
        }
    } else if munition == "arad" {
        // ANTI-RADIATION MISSILES (TO:AUE p.180): against a target that uses an active probe, Artemis, Blue Shield, C3, ECM (once, however
        // many) or that a friendly Narc / iNarc homing pod tags: -1 to hit and +1 cluster; against any other target +2 to hit and -2 cluster.
        // They ignore hostile ECM when the target is tagged by a friendly pod, so a pod always counts here, ECM or not. (Communications gear of 3.5 tons or more: `equipment_systems::comms_tons`.)
        // communications gear of 3.5 tons or more counts (TO:AUE p.180)
        let comms = crate::equipment_systems::comms_tons(b, target) >= 3.5;
        let t = &b.units[target];
        let emitter = comms
            || crate::smoke::probe(t).is_some()
            || crate::electronics::hostile_field(t)
            || crate::c3::kind_of(b, target).is_some()
            || crate::equipment_systems::blue_shield_on(t)
            || friendly_homing_pod(b, attacker, target, true)
            || t.items.iter().any(|e| e.category.as_deref() != Some("ammo") && crate::equipment_systems::norm(&e.name).contains("ARTEMIS"));
        if emitter {
            tn = -1;
            cluster = if cluster_weapon { 1 } else { 0 };
            note = "anti-radiation: target emits, -1 to hit, +1 cluster".into();
        } else {
            tn = 2;
            cluster = if cluster_weapon { -2 } else { 0 };
            note = "anti-radiation: no emitter, +2 to hit, -2 cluster".into();
        }
    } else if munition == "artemis4" || munition == "artemis5" {
        let kind: i64 = munition[munition.len() - 1..].parse().unwrap();
        if !indirect && artemis_kind(&b.units[attacker], weapon) == Some(kind) && !artemis_blocked(b, attacker, target) {
            let (t, c) = artemis_bonus(kind);
            tn = t;
            cluster = c;
            note = format!("Artemis {}", if kind == 4 { "IV" } else { "V" });
        }
    }
    if !lock {
        note = format!("{}{}", if note.is_empty() { String::new() } else { format!("{}, ", note) }, "Angel ECM: no Streak lock");
    }
    FireControl { munition: munition.to_string(), tn, cluster, streak_lock: lock, note }
}

/// A homing pod's worth to `owner` (one-turn gain of its Narc-capable launchers).
pub fn pod_value(b: &mut Battle, owner: UnitId, target: UnitId, distance: i64, pre_tn: i64, adjust: &dyn crate::fire_modes::TnAdjust) -> f64 {
    use crate::fire_modes::{Planner, ShotPlan};
    if b.units[target].infantry().is_some() || narc_blocked(b, owner, target) || friendly_homing_pod(b, owner, target, false) {
        return 0.0; // (a pod does nothing to infantry: TW p.139)
    }
    let mut planner = Planner::new(owner, target, adjust, 0.0, Default::default(), None);
    let mut blocked = crate::ammo::unavailable_weapons(&b.units[owner]);
    blocked.extend(crate::fire_modes::jammed_ids(&b.units[owner]));
    let mut total = 0.0;
    for w in crate::damage_resolution::get_weapons(&b.units[owner]) {
        if blocked.contains(&w) || b.units[owner].items[w].damage_type.as_deref() != Some("Missile") || is_narc(b, owner, w) {
            continue;
        }
        let plans = planner.kinds(b, w);
        let narc: Vec<&ShotPlan> = plans.iter().filter(|p| p.munition() == "narc").collect();
        if narc.is_empty() {
            continue;
        }
        let mut now = 0.0f64;
        let mut first = true;
        for p in &plans {
            if let Some(v) = planner.value(b, w, p, distance, pre_tn) {
                if first || v.0 > now {
                    now = v.0;
                    first = false;
                }
            }
        }
        if first {
            now = 0.0;
        }
        let mut homing = narc[0].clone();
        homing.guidance = FireControl { munition: "narc".into(), tn: NARC_TN, cluster: if is_cluster(b, owner, w) { NARC_CLUSTER } else { 0 }, streak_lock: narc[0].guidance.streak_lock, note: "Narc homing".into() };
        if let Some(got) = planner.value(b, w, &homing, distance, pre_tn) {
            total += 0.0f64.max(got.0 - now);
        }
    }
    total
}

/// One log line naming each fired weapon's shot plan, when it isn't plain.
pub fn log_controls(b: &mut Battle, name: &str, plans: &[(ItemId, crate::fire_modes::ShotPlan)], weapons: &[ItemId], u: UnitId) {
    let mut notes: Vec<String> = Vec::new();
    for w in weapons {
        if let Some((_, p)) = plans.iter().find(|(x, _)| x == w) {
            let n = p.note();
            if !n.is_empty() {
                notes.push(format!("{}: {}", b.units[u].items[*w].name, n));
            }
        }
    }
    notes.sort();
    notes.dedup();
    if !notes.is_empty() {
        b.log(format!("    [{} fire control] {}", name, notes.join("; ")));
    }
}

/// What semi-guided missiles on a TAG-designated target take off (Core p.193): the partial cover modifier of the line, and up
/// to 2 of the target hex's own terrain modifier (N10).
fn semi_guided_relief(b: &Battle, attacker: UnitId, target: UnitId) -> (i64, i64) {
    let xy = |u: UnitId| b.units[u].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok());
    let (Some(a), Some(t)) = (xy(attacker), xy(target)) else { return (0, 0) };
    let h = (crate::attack_resolution::los_height(&b.units[attacker]), crate::attack_resolution::los_height(&b.units[target]));
    let cover = crate::los::trace_los_path(a, t, &b.board, h.0, h.1).ok().and_then(|tr| tr.steps.last().map(|s| s.partial_cover)).unwrap_or(0);
    // (cover from the building the target is half inside is not theirs to ignore, Core p.193)
    let cover = if crate::buildings::half_inside(b, target) { 0 } else { cover };
    let hex_mod = crate::los::target_hex_modifier(t, &b.board).unwrap_or(0).clamp(0, 2);
    (cover, hex_mod)
}

/// LASER INSULATORS (TO:AUE p.134): an insulator is mated to a standard laser in its own location. The laser's heat drops by 1 (never below 1;
/// several insulators on one laser add nothing), and an unmodified attack roll of 2 risks a critical hit on it (`attack_resolution`). The heat
/// is lowered here, once per battle, the way the PPC capacitor sets its own; Battle Value has its own count (`battle_value.rs`).
fn attach_laser_insulators(b: &mut Battle, u: UnitId, locs: &[String]) {
    for loc in locs {
        let slots: Vec<ItemId> = b.units[u].crits[loc].iter().filter_map(|s| if let Slot::Item(i) = s { Some(*i) } else { None }).collect();
        let mut seen: HashSet<ItemId> = HashSet::default();
        let (mut insulators, mut lasers) = (0usize, Vec::new());
        for slot in slots {
            if !seen.insert(slot) {
                continue;
            }
            let it = &b.units[u].items[slot];
            let n = norm(&it.name);
            if it.category.as_deref() == Some("weapon") {
                if it.damage_type.as_deref() == Some("Energy") && n.contains("LASER") && !n.contains("TAG") && !n.contains("ANTIMISSILE") && !n.contains("AMS") {
                    lasers.push(slot);
                }
            } else if n.contains("LASERINSULATOR") {
                insulators += 1;
            }
        }
        for w in lasers.into_iter().take(insulators) {
            let it = &mut b.units[u].items[w];
            it.insulated = Some(true);
            if let Some(h) = it.heat {
                it.heat = Some((h - 1).max(1.min(h)));
            }
        }
    }
}

/// NEMESIS PODS (Core p.194): an attack with Artemis IV-equipped, Narc-equipped or semi-guided missiles strikes a unit FRIENDLY to the attacker that
/// carries an enemy Nemesis pod instead of its intended target, when that unit stands on the line of sight between the two and the attacker has
/// line of sight to it. The nearest such unit is taken (a tie is rolled for). Returns the unit the attack really hits.
pub fn nemesis_redirect(b: &mut Battle, attacker: UnitId, target: UnitId, munition: &str) -> Option<NemesisPull> {
    if !matches!(munition, "narc" | "artemis4" | "semiguided") {
        return None;
    }
    let team = b.units[attacker].team.clone();
    let mut carriers: Vec<UnitId> = Vec::new();
    for u in 0..b.units.len() {
        if u != attacker && u != target && b.units[u].team == team && !b.is_destroyed(u) && pod_hostile_to(b, "nemesis", &team, u) {
            carriers.push(u);
        }
    }
    // Nemesis pods lying in hexes (the owner, 2026-12-12, a forum ruling: see `HexPod`)
    let pod_hexes: Vec<String> = hex_pods_hostile_to(b, &team).map(|p| p.hex.clone()).collect();
    if carriers.is_empty() && pod_hexes.is_empty() {
        return None;
    }
    let (Some(a), Some(t)) = (b.units[attacker].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok()), b.units[target].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok())) else { return None };
    let line: HashSet<(i64, i64)> = crate::los::hex_line(a, t).into_iter().flatten().collect();
    let mut found: Vec<(i64, NemesisPull)> = Vec::new();
    let places: Vec<(Option<(i64, i64)>, NemesisPull)> = carriers
        .into_iter()
        .map(|u| (b.units[u].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok()), NemesisPull::Unit(u)))
        .chain(pod_hexes.into_iter().map(|h| (crate::hex_geometry::parse_hex_label(&h).ok(), NemesisPull::Hex(h))))
        .collect();
    for (p, pull) in places {
        let Some(p) = p else { continue };
        if p == a || p == t || !line.contains(&p) || found.iter().any(|f| f.1 == pull) {
            continue;
        }
        if crate::los::trace_los_path(a, p, &b.board, crate::attack_resolution::standing(), crate::attack_resolution::standing()).map(|tr| tr.result.los).unwrap_or(false) {
            found.push((crate::los::hex_distance(a, p), pull));
        }
    }
    let nearest = found.iter().map(|f| f.0).min()?;
    let mut tied: Vec<NemesisPull> = found.into_iter().filter(|f| f.0 == nearest).map(|f| f.1).collect();
    let k = if tied.len() > 1 { (b.pick_number(tied.len() as i64) - 1) as usize } else { 0 };
    Some(tied.swap_remove(k))
}

/// Do follow-the-leader LRMs fly as plain ones: the shot passes into or through hostile ECM (the attacker or the target in a hostile field).
pub fn ftl_plain(b: &mut Battle, attacker: UnitId, target: UnitId) -> bool {
    in_ecm_hostile_to(b, attacker, attacker) || in_ecm_hostile_to(b, attacker, target)
}

/// Does the line from attacker to target run into or through a burning hex (the target's own hex included)?
fn line_crosses_fire(b: &Battle, attacker: UnitId, target: UnitId) -> bool {
    if b.fires.is_empty() {
        return false;
    }
    let (Some(a), Some(t)) = (b.units[attacker].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok()), b.units[target].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok())) else { return false };
    crate::los::hex_line(a, t).into_iter().flatten().any(|h| h != crate::hex_geometry::ground(a) && crate::hex_geometry::hex_label(h.0, h.1).is_ok_and(|l| b.fires.contains(&l)))
}
