// C3 Emergency Master (TO:AUE p.110; the owner, 2026-12-10: "All of those need to be built"). The unit carries it as a C3 Slave. When the Master
// it is linked to is destroyed, shut down or jammed (standing in hostile ECM), it takes over as the Master of that Master's other Slaves,
// for up to 6 turns in which it works and is not itself in hostile ECM (turns spent in hostile ECM do not count). Once on it cannot be
// switched off; after its 6 turns it shuts down and the network is left without a Master. It cannot act as TAG (tag.rs).
// Not built: a person's choice to start it early; it takes over only when the Master is lost.
use crate::battle::{Battle, UnitId};

pub const OPERATING_TURNS: i64 = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct EmergencyMaster {
    pub unit: UnitId,
    /// turns it has run as Master
    pub turns: i64,
    /// the turn it last counted
    pub last_turn: i64,
    pub active: bool,
    pub spent: bool,
}

pub fn is_active(b: &Battle, u: UnitId) -> bool {
    b.chaff.em.iter().any(|e| e.unit == u && e.active)
}

fn carries(b: &Battle, u: UnitId) -> bool {
    let dead = crate::electronics::dead(&b.units[u]);
    b.units[u].items.iter().enumerate().any(|(id, e)| !dead.contains(&id) && e.category.as_deref() != Some("ammo") && crate::equipment_systems::norm(e.canonical.as_deref().unwrap_or(&e.name)).contains("C3EMERGENCYMASTER"))
}

fn lost(b: &mut Battle, p: UnitId) -> bool {
    b.is_destroyed(p) || b.units[p].hex.is_none() || b.units[p].shutdown || crate::electronics::in_ecm_hostile_to(b, p, p)
}

/// Once a turn, at the start of the Ranged Attack Phase: start an Emergency Master whose Master is lost, count its turns, stop it at 6.
pub fn update(b: &mut Battle, turn: i64) {
    for u in 0..b.units.len() {
        if !carries(b, u) {
            continue;
        }
        let i = match b.chaff.em.iter().position(|e| e.unit == u) {
            Some(i) => i,
            None => {
                b.chaff.em.push(EmergencyMaster { unit: u, turns: 0, last_turn: 0, active: false, spent: false });
                b.chaff.em.len() - 1
            }
        };
        if b.chaff.em[i].spent {
            continue;
        }
        let name = b.units[u].side_name.clone().unwrap_or_default();
        let team = b.units[u].team.clone();
        if !b.chaff.em[i].active {
            let Some(pname) = b.units[u].c3_parent.clone() else { continue };
            let Some(p) = (0..b.units.len()).find(|&o| b.units[o].team == team && b.units[o].side_name.as_deref() == Some(pname.as_str())) else { continue };
            if b.is_destroyed(u) || b.units[u].shutdown || !lost(b, p) {
                continue;
            }
            // take over: the lost Master's other Slaves now answer to this unit
            let others: Vec<UnitId> = (0..b.units.len()).filter(|&o| o != u && b.units[o].team == team && b.units[o].c3_parent.as_deref() == Some(pname.as_str())).collect();
            for o in &others {
                b.units[*o].c3_parent = Some(name.clone());
            }
            b.units[u].c3_parent = None;
            b.chaff.em[i].active = true;
            b.log(format!("  [C3] {}'s Emergency Master takes over from {} ({} Slave(s) now answer to it; up to {} turns; TO:AUE p.110).", name, pname, others.len(), OPERATING_TURNS));
        }
        if b.chaff.em[i].active && b.chaff.em[i].last_turn != turn {
            b.chaff.em[i].last_turn = turn;
            let working = !b.is_destroyed(u) && !b.units[u].shutdown && !crate::electronics::in_ecm_hostile_to(b, u, u);
            if working {
                b.chaff.em[i].turns += 1;
            }
            if b.chaff.em[i].turns >= OPERATING_TURNS {
                b.chaff.em[i].active = false;
                b.chaff.em[i].spent = true;
                for o in 0..b.units.len() {
                    if b.units[o].team == team && b.units[o].c3_parent.as_deref() == Some(name.as_str()) {
                        b.units[o].c3_parent = None;
                    }
                }
                b.log(format!("  [C3] {}'s Emergency Master shuts down after {} turns; its network is left without a Master (TO:AUE p.110).", name, OPERATING_TURNS));
            }
        }
    }
}
