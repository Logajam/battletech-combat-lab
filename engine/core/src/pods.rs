//! A-Pods and B-Pods: what a 'Mech or a vehicle has against infantry in its own hex (TW p.130), as the owner ruled on 2026-12-22 (plan Section 6k): a
//! B-Pod is a weapon like another that goes off before the infantry's own attack; an A-Pod is armed unless it was turned off, and all of them go off at
//! the first leg or swarm attack by a conventional platoon.

use crate::anti_mech::{swarmer_of, Assault};
use crate::battle::{Battle, UnitId};
use crate::equipment::ItemId;
use crate::hex_share::Class;
use crate::infantry_fire::{self, Count};
use crate::mech_state::DamageType;

/// The pods of this kind (`"apod"`, `"bpod"`) on `u` that have not gone off and still can.
pub fn ready(b: &Battle, u: UnitId, kind: &str) -> Vec<ItemId> {
    let mut v: Vec<ItemId> = Vec::new();
    for (loc, slots) in &b.units[u].crits {
        if b.units[u].locations.get(loc).is_none_or(|l| l.destroyed) {
            continue;
        }
        for id in slots.iter().filter_map(|s| if let crate::equipment::Slot::Item(id) = s { Some(*id) } else { None }) {
            let name: String = b.units[u].items[id].name.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            if name.contains(kind) && !v.contains(&id) && !b.chaff.spent.contains(&(u, id)) {
                v.push(id);
            }
        }
    }
    v
}

fn use_up(b: &mut Battle, u: UnitId, id: ItemId) {
    b.chaff.spent.push((u, id));
}

/// Enemy infantry on the ground in `u`'s hex, or clinging to it.
fn infantry_here(b: &mut Battle, u: UnitId) -> Vec<UnitId> {
    let there: Vec<UnitId> = (0..b.units.len()).filter(|&v| b.units[v].class() == Class::Infantry && b.units[v].team != b.units[u].team && b.units[v].hex.is_some() && b.units[v].hex == b.units[u].hex).collect();
    there.into_iter().filter(|&v| !b.is_destroyed(v) && crate::anti_mech::host_of(&b.units[v]).is_none_or(|h| h == u) && !crate::carriers::aboard(b, v)).collect()
}

/// B-Pods, before any leg or swarm attack is rolled. A bot fires one at infantry that attacks it at close quarters or clings to it.
pub fn fire_b_pods(b: &mut Battle, declared: &[(UnitId, UnitId, Assault)]) {
    for u in 0..b.units.len() {
        if b.units[u].class() == Class::Infantry || b.is_destroyed(u) || b.units[u].shutdown || b.units[u].airborne().is_some() && swarmer_of(b, u).is_none() {
            continue;
        }
        let Some(&pod) = ready(b, u, "bpod").first() else { continue };
        let here = infantry_here(b, u);
        let close = |b: &Battle, v: UnitId| swarmer_of(b, u) == Some(v) || declared.iter().any(|d| d.0 == v && d.1 == u);
        if !here.iter().any(|v| close(b, *v)) {
            continue;
        }
        use_up(b, u, pod);
        b.log(format!("  [Ranged] {} fires a B-Pod at the infantry in its hex (TW p.130).", b.units[u].name_of()));
        b.event_actor(Some((u, "B-Pod".to_string())));
        for v in here {
            let full = close(b, v);
            infantry_fire::new_attack(b, v);
            if b.units[v].is_platoon() {
                let die = b.pick_number(6);
                let mechanized = b.units[v].infantry().unwrap().mechanized.is_some();
                let n = if full { die } else { (die / if mechanized { 3 } else { 2 }).max(1) };
                b.log(format!("    {}: 1D6 {} -> {}.", b.units[v].name_of(), die, n));
                infantry_fire::cull(b, v, n as f64, if full { Count::Points } else { Count::Flat }, DamageType::Hazard, "B-Pod");
            } else {
                let groups = if full { 4 } else { 2 };
                b.log(format!("    {}: {} groups of 5.", b.units[v].name_of(), groups));
                for i in 1..=groups {
                    infantry_fire::struck(b, v, 5, DamageType::Hazard, &format!("Group {}/{}: ", i, groups), false);
                }
            }
        }
        if swarmer_of(b, u).is_some() {
            crate::anti_mech::host_fell(b, u); // those left alive are forced off as by a fall
        }
        b.event_actor(None);
    }
}

/// `by` attacks `target` at close quarters: a conventional platoon sets off every A-Pod it carries.
pub fn fire_a_pods(b: &mut Battle, by: UnitId, target: UnitId) {
    if !b.units[by].is_platoon() || b.units[target].shutdown {
        return;
    }
    let pods = ready(b, target, "apod");
    if pods.is_empty() {
        return;
    }
    for pod in pods {
        use_up(b, target, pod);
        let die = b.pick_number(6);
        let n = (die - 1).max(1);
        b.log(format!("  [Ranged] {}'s A-Pod goes off: 1D6 {} - 1 = {} to every platoon in the hex (TW p.130).", b.units[target].name_of(), die, n));
        let hit: Vec<UnitId> = (0..b.units.len()).filter(|&v| b.units[v].is_platoon() && b.units[v].hex == b.units[target].hex).collect();
        for v in hit {
            if !b.is_destroyed(v) {
                infantry_fire::cull(b, v, n as f64, Count::Flat, DamageType::Hazard, "A-Pod");
            }
        }
    }
}
