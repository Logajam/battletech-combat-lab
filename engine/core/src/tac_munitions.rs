// Tactical Operations missile rounds (TO:AUE pp.180-184; the owner, 2026-12-10: "All of those need to be built"). One round to a bin, chosen in
// the unit's setup (ammo.rs `bin_choices`). Core's thunder and smoke rounds supersede TO's (the owner: "Not different. Superseded"), so TO's
// smoke LRM / SRM are NOT built. What is here:
//   tandem       SRM (IS, p.184): each warhead that strikes ARMOR also rolls a critical check at -2 (armor-type changes count); a warhead that
//                reaches structure makes the ordinary check only. A bin explodes for 3 a missile. Not built: the infantry / battle-armor rules
//                (the engine has no infantry).
//   swarm        LRM (p.183): the missiles that miss go on to the nearest other unit (friend or foe) beside the last target, again and again;
//   swarm_i      each unit is attacked once. A miss of the first target sends the whole flight on. Swarm-I adds +2 against a friend (unless the
//                friend is in hostile ECM or has a sensor critical); inside hostile ECM Swarm-I flies as Swarm, and Swarm flies as plain LRMs when
//                its target is in hostile ECM. A second target's number swaps in its own movement, state and terrain; its AMS / chaff work as the
//                book says (no -4: the number that attack it is read first, then 8 on that column).
//   magnetic_pulse  LRM / SRM (p.182): no damage; +1 on all the target's weapon attacks until the End Phase of the next turn; and a heat-tracking
//                fusion unit takes +1 heat for every 5 LRM (3 SRM) warheads that hit.
//   incendiary   LRM (p.181): the flight flies as a launcher 20% smaller; the bin explodes by the inferno rules; at a hex its missiles count
//                toward a fire as inferno missiles do (STAND-IN: the TO:AR Starting Fires table, -4 for these, is on hold).
//   mine_clearance  LRM / SRM (p.182): a hex-only attack (like thunder): every minefield in the hex loses the volley's rated damage in density.
//                Not built: the area-effect damage to units with an armor BAR of 6 or less (no such unit in the engine).
//   bola         Narc launcher pod (p.180): +1 to hit, no damage; a 'Mech hit in a leg must make a piloting roll (+1) at the end of the phase,
//                cannot kick that turn and loses 1 MP the next; hit in an arm: +1 to hit with that arm until the End Phase of the next turn.
// The to-hit adjustments are read in attack_resolution.rs (`weapon_modifier`, `emp_modifier`), the end of the effects in orchestrator.rs.
use crate::battle::{Battle, UnitId};
use crate::equipment::ItemId;

pub const ROUNDS: [&str; 7] = ["tandem", "swarm", "swarm_i", "magnetic_pulse", "incendiary", "mine_clearance", "bola"];

pub fn is_swarm(m: &str) -> bool {
    m == "swarm" || m == "swarm_i"
}

/// The Cluster Hits column of an incendiary flight: a launcher 20% smaller, rounded up (p.181).
pub fn incendiary_column(rack: i64) -> i64 {
    (rack * 4 + 4) / 5
}

/// Mine clearance: the hex-only missile rounds of this kind land on a hex (hex_munitions `land`).
pub fn is_hex_missile(m: &str) -> bool {
    m == "thunder" || m == "mine_clearance"
}

// ---- state: a magnetic pulse's +1, a Bola pod's arm and leg effects ------------------------------------------------------------------------
fn turn_of(b: &Battle, u: UnitId) -> i64 {
    b.units[u].turn_number
}

/// +1 on every weapon attack of a unit under a magnetic pulse.
pub fn emp_modifier(b: &Battle, u: UnitId) -> i64 {
    if b.chaff.emp.contains_key(&u) { 1 } else { 0 }
}

/// +1 for a weapon in an arm struck by a Bola pod (all of the weapon's locations are checked).
pub fn weapon_modifier(b: &Battle, u: UnitId, locs: &[String]) -> i64 {
    if b.chaff.bola_arms.iter().any(|(who, loc, _)| *who == u && locs.contains(loc)) { 1 } else { 0 }
}

/// The piloting roll a Bola pod in the legs calls for at the end of the Weapon Attack Phase (+1): the forced trigger, once.
pub fn take_bola_psr(b: &mut Battle, u: UnitId) -> Vec<(String, i64)> {
    if let Some(i) = b.chaff.bola_psr.iter().position(|x| *x == u) {
        b.chaff.bola_psr.remove(i);
        return vec![("Bola Narc pod in a leg (TO:AUE p.180)".to_string(), 1)];
    }
    Vec::new()
}

/// End Phase of `turn`: the effects whose time is up end.
pub fn end_phase(b: &mut Battle, turn: i64) {
    b.chaff.emp.retain(|_, until| *until > turn);
    b.chaff.bola_arms.retain(|(_, _, until)| *until > turn);
    for u in 0..b.units.len() {
        if b.units[u].bola_hit_turn.is_some_and(|t| t + 1 <= turn) {
            b.units[u].bola_hit_turn = None;
        }
    }
}

// ---- tandem charge ---------------------------------------------------------------------------------------------------------------------------
/// `hits` tandem warheads strike `target`: each one is its own hit; one that damages armor only also checks for a critical at -2.
#[allow(clippy::too_many_arguments)]
pub fn tandem_hits(b: &mut Battle, target: UnitId, hits: i64, per: i64, dtype: crate::mech_state::DamageType, side: &str, cover: crate::attack_resolution::Cover) {
    for _ in 0..hits {
        if b.is_destroyed(target) {
            return;
        }
        let before = crate::attack_resolution::armor_and_structure(&b.units[target]);
        let loc = crate::attack_resolution::resolve_hit(b, target, per, dtype, side, "TC: ", false, cover, false);
        let Some(loc) = loc else { continue };
        if b.is_destroyed(target) {
            return;
        }
        let after = crate::attack_resolution::armor_and_structure(&b.units[target]);
        let find = |v: &Vec<(String, f64, f64)>| v.iter().find(|x| x.0 == loc).map(|x| (x.1, x.2));
        if let (Some((a0, s0)), Some((a1, s1))) = (find(&before), find(&after)) {
            if a1 < a0 && s1 >= s0 {
                let armor_type = *b.units[target].armor_type.get(&loc).unwrap_or(&crate::mech_state::ArmorType::Standard);
                let m = -2 + crate::armor_rules::crit_roll_modifier(b.units[target].structure_type, Some(armor_type), true);
                b.log(format!("      Tandem charge struck armor in {}: critical check ({:+}, TO:AUE p.184).", loc, m));
                crate::damage_resolution::check_critical(b, target, &loc, b.units[target].locations[loc.as_str()].destroyed, m);
            }
        }
    }
}

// ---- magnetic pulse --------------------------------------------------------------------------------------------------------------------------
/// A magnetic pulse volley hit with `hits` warheads of `per` damage each (1 = LRM, 2 = SRM).
pub fn magnetic_pulse_hit(b: &mut Battle, target: UnitId, hits: i64, per: i64) {
    let turn = turn_of(b, target).max(b.units.iter().map(|u| u.turn_number).max().unwrap_or(0));
    b.chaff.emp.insert(target, turn + 1);
    let name = b.units[target].side_name.clone().unwrap_or_default();
    b.log(format!("      Magnetic pulse: no damage; +1 to all of {}'s weapon attacks through the End Phase of turn {} (TO:AUE p.182).", name, turn + 1));
    let per_heat = if per >= 2 { 3 } else { 5 };
    let heat = hits / per_heat;
    if heat > 0 {
        if crate::advanced_weapons::fusion_engine(&b.units[target]) {
            let hda = crate::attack_resolution::has_heat_dissipating_armor(&b.units[target]);
            crate::advanced_weapons::outside_heat(b, target, heat, "magnetic pulse missiles", hda);
        } else {
            b.log("      Magnetic pulse: not a fusion engine - no heat.".to_string());
        }
    }
}

// ---- swarm -----------------------------------------------------------------------------------------------------------------------------------
fn sensors_hit(m: &crate::mech_state::Mech) -> bool {
    m.initial_sensor_slots > 0 && m.crits.get("Head").map_or(0, |h| h.iter().filter(|s| s.is_name("Sensors")).count() as i64) < m.initial_sensor_slots
}

/// Does this swarm flight really swarm? Standard Swarm into hostile ECM flies as plain LRMs; Swarm-I fired from inside it flies as Swarm.
pub fn swarm_works(b: &mut Battle, attacker: UnitId, target: UnitId, munition: &str) -> bool {
    let _ = munition;
    !crate::electronics::in_ecm_hostile_to(b, attacker, target)
}

/// The missiles that did not hit `last` go on: `remaining` of them, from `last`, as secondary attacks. `tn` is the first attack's number: for
/// each secondary the first target's own part (movement, state, terrain on the line) is swapped for the secondary's, the range, the attacker's
/// movement and conditions and the weather staying as they were (TO:AUE p.183). An AMS (or a chaff cloud) over a secondary target works as the book says
/// for swarm missiles: no -4 on the cluster roll; the number that attack the target is read off the table, then 8 on THAT column (12 - 4 for each system).
/// One attack on each unit at most; a miss ends the flight.
#[allow(clippy::too_many_arguments)]
pub fn swarm_on(b: &mut Battle, attacker: UnitId, w: ItemId, first: UnitId, tn: i64, remaining: i64, cluster_mod: i64, per: i64, plan: &crate::fire_modes::ShotPlan, cover: crate::attack_resolution::Cover) {
    let munition = plan.munition().to_string();
    let mut remaining = remaining;
    let wname = b.units[attacker].items[w].name.clone();
    let first_part = crate::attack_resolution::target_side_part(b, attacker, first);
    let mut attacked = vec![first];
    let mut last = first;
    let team = b.units[attacker].team.clone();
    while remaining > 0 {
        let Some(lx) = b.units[last].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok()) else { return };
        // the nearest unit in the last target's hex or next to it: ring 0 is the hex itself, then ring 1
        let mut best: Vec<UnitId> = Vec::new();
        let mut best_d = i64::MAX;
        for u in 0..b.units.len() {
            if u == attacker || attacked.contains(&u) || b.is_destroyed(u) || crate::carriers::attached(b, u) {
                continue;
            }
            let Some(ux) = b.units[u].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok()) else { continue };
            let d = crate::los::hex_distance(lx, ux);
            if d > 1 {
                continue;
            }
            if d < best_d {
                best_d = d;
                best.clear();
            }
            if d == best_d {
                best.push(u);
            }
        }
        if best.is_empty() {
            b.log(format!("      {}: {} missile{} find no other target - they miss (TO:AUE p.183).", wname, remaining, if remaining == 1 { "" } else { "s" }));
            return;
        }
        let sec = best[(b.pick_number(best.len() as i64) - 1) as usize];
        attacked.push(sec);
        let sname = b.units[sec].side_name.clone().unwrap_or_default();
        let friend = b.units[sec].team == team;
        let mut tn2 = tn - first_part + crate::attack_resolution::target_side_part(b, attacker, sec);
        let mut note = String::new();
        if munition == "swarm_i" && friend {
            let in_ecm = crate::electronics::in_ecm_hostile_to(b, attacker, sec);
            if !in_ecm && !sensors_hit(&b.units[sec]) {
                tn2 += 2;
                note = " (Swarm-I at a friend +2)".to_string();
            }
        }
        let roll = b.roll_2d6();
        let hit = roll >= tn2;
        b.log(format!("      {}: {} missile{} turn on {}{} - needs {}{}, rolled {}: {}.", wname, remaining, if remaining == 1 { "" } else { "s" }, sname, if friend { " (a friend)" } else { "" }, tn2, note, roll, if hit { "HIT" } else { "miss" }));
        if !hit {
            return;
        }
        let a_hex = crate::hex_geometry::parse_hex_label(b.units[attacker].hex.as_deref().unwrap()).unwrap();
        let facing = crate::hex_geometry::compass_to_facing(&b.units[sec].facing).unwrap();
        let side = crate::attack_resolution::attack_side_on(b, sec, a_hex, crate::hex_geometry::parse_hex_label(b.units[sec].hex.as_deref().unwrap()).unwrap(), facing, crate::attack_resolution::standing(), crate::attack_resolution::standing()).to_string();
        // the target's anti-missile systems engage as they would any hit; a chaff cloud over it counts as one more
        let mut atk = crate::attack_resolution::DeclaredAttack { weapon: w, target: sec, tn: tn2, roll, hit: true, side: side.clone(), aimed_at: None, cover, ams: None, apds: None, screen: 0, fire: Some(plan.clone()), pod_value: 0.0 };
        let mut rep = crate::attack_resolution::SideReport::default();
        crate::ams::engage(b, sec, attacker, std::slice::from_mut(&mut atk), &mut rep);
        let systems = atk.ams.is_some() as i64 + atk.apds.is_some() as i64 + crate::chaff::engages(b, attacker, w, sec) as i64;
        let raw = b.roll_2d6();
        let attacking = crate::damage_resolution::cluster_hits_count(b, remaining, 2.max(12.min(raw + cluster_mod))).unwrap_or(remaining);
        let hits = if systems > 0 { crate::ams::fixed_result(systems).map_or(0, |r| crate::damage_resolution::cluster_hits_count(b, attacking, r).unwrap_or(attacking)) } else { attacking };
        b.log(format!("        cluster roll {} on the {}-column table -> {} attack {}{}: {} connect ({} dmg).", raw, remaining, attacking, sname, if systems > 0 { format!(" (anti-missile: result {} on the {}-column)", crate::ams::fixed_result(systems).map_or("below 2".to_string(), |r| r.to_string()), attacking) } else { String::new() }, hits, hits * per));
        crate::attack_resolution::apply_groups(b, sec, hits * per, 5, crate::mech_state::DamageType::Missile, &side, cover, "Swarm: ");
        remaining -= attacking;
        last = sec;
    }
}

// ---- Bola Narc pod ---------------------------------------------------------------------------------------------------------------------------
/// A Bola pod hit `target` at `loc` (the location roll is made by the caller).
pub fn bola_hit(b: &mut Battle, target: UnitId, loc: &str) {
    let name = b.units[target].side_name.clone().unwrap_or_default();
    let turn = b.units.iter().map(|u| u.turn_number).max().unwrap_or(0);
    if b.units[target].leg_locations.contains(&loc.to_string()) {
        b.units[target].bola_hit_turn = Some(turn);
        b.chaff.bola_psr.push(target);
        b.log(format!("      Bola pod in {}'s {}: a piloting roll (+1) at the end of the phase, no kick this turn, -1 MP next turn (TO:AUE p.180).", name, loc));
    } else if loc.contains("Arm") {
        b.chaff.bola_arms.push((target, loc.to_string(), turn + 1));
        b.log(format!("      Bola pod in {}'s {}: +1 to hit with that arm through the End Phase of turn {} (TO:AUE p.180).", name, loc, turn + 1));
    } else {
        b.log(format!("      Bola pod strikes {}'s {}: no effect on the head or torso (TO:AUE p.180).", name, loc));
    }
}

// ---- mine clearance --------------------------------------------------------------------------------------------------------------------------
/// A mine clearance volley lands on `label`: each minefield there loses `rated` points of density (a damage grouping is 5 points).
pub fn clear_mines(b: &mut Battle, label: &str, rated: i64) {
    let mut any = false;
    for m in b.minefields.iter_mut().filter(|m| m.hex == label) {
        any = true;
        let points = (m.clusters * 5 - rated).max(0);
        m.clusters = (points + 4) / 5;
    }
    b.minefields.retain(|m| m.clusters > 0);
    if any {
        b.log(format!("      Mine clearance: the minefields in {} lose {} points of density (TO:AUE p.182).", label, rated));
    } else {
        b.log(format!("      Mine clearance strikes {}: no minefield there.", label));
    }
}
