// Translated from INTEGRATION__smoke.py (session 22): smoke on the board, and active probes seeing through it.
use crate::battle::{Battle, UnitId};
use crate::board_parser::Smoke;
use crate::los::LOSTrace;
use crate::mech_state::Mech;

pub const LIGHT: &str = "1";
pub const HEAVY: &str = "2";
pub const ECM_RADIUS: i64 = 6;
const PROBE_RANGES: [(&str, i64); 9] = [("IMPROVEDSENSORS", 2), ("ELECTRONICWARFARE", 3), ("NOVACEWS", 3), ("BLOODHOUND", 8), ("BEAGLE", 4), ("CLLIGHTACTIVEPROBE", 3), ("LIGHTACTIVEPROBE", 3), ("WATCHDOG", 5), ("ACTIVEPROBE", 5)];

/// Smoke in `label` until the End Phase of turn `until`.
pub fn add(b: &mut Battle, label: &str, density: &str, until: i64, source: &str) {
    let Some(info) = b.board.hexes.get_mut(label) else { return };
    let old = info.smoke.clone();
    let new = match &old {
        None => Smoke { density: density.to_string(), until, thin_at: 0 },
        Some(o) => Smoke { density: HEAVY.to_string(), until: o.until.max(until), thin_at: o.thin_at },
    };
    info.smoke = Some(new.clone());
    b.board_changed();
    b.smoky.insert(label.to_string());
    if Some(&new) == old.as_ref() {
        return;
    }
    b.log(format!("      {} smoke fills {} (from {}; until the End Phase of turn {}).", if new.density == HEAVY { "Heavy" } else { "Light" }, label, source, new.until));
}

/// SMOKE MADE BY A SHOT WAITS FOR THE END OF THE PHASE (Core p.190: it works from the phase after the round struck). The attacks of a phase are all declared
/// before any is resolved, but here a distant round lands before the phase's declarations and a shot at a hex is resolved in its firer's turn to
/// declare; laying the smoke at once put it in the way of everyone who declared after that (the cause of the old fault, 2027-01-01).
/// Every smoke a weapon makes goes through here: Smoke IV rounds and the Hypervelocity Autocannon's. Not chaff: its pod is fired before the phase.
#[derive(Clone, Debug)]
pub enum ToCome {
    /// a Smoke IV round: the hexes it fills, and the turn it struck
    Arrow { hexes: Vec<String>, turn: i64 },
    /// one hex of heavy smoke until the End Phase of a turn, from what
    Gun { hex: String, until: i64, source: String },
}

/// The phase is over: its smoke is there now.
pub fn settle(b: &mut Battle) {
    for s in std::mem::take(&mut b.smoke_to_come) {
        match s {
            ToCome::Arrow { hexes, turn } => crate::hex_munitions::smoke_rises(b, &hexes, turn),
            ToCome::Gun { hex, until, source } => add(b, &hex, HEAVY, until, &source),
        }
    }
}

/// Clouds whose time is up blow away (printed sorted by label: the Python's set order is hash order).
pub fn end_phase(b: &mut Battle, turn: i64) {
    // light smoke leaves first, then heavy smoke thins (Core p.190: "first remove all light smoke that is leaving play this turn")
    let mut thin: Vec<String> = b.smoky.iter().filter(|l| b.board.hexes[l.as_str()].smoke.as_ref().is_some_and(|s| s.thin_at != 0 && s.thin_at <= turn && s.until > turn && s.density == HEAVY)).cloned().collect();
    thin.sort();
    let leaving: Vec<String> = b.smoky.iter().filter(|l| b.board.hexes[l.as_str()].smoke.as_ref().unwrap().until <= turn).cloned().collect();
    thin.retain(|l| !leaving.contains(l));
    let mut gone: Vec<String> = b.smoky.iter().filter(|l| b.board.hexes[l.as_str()].smoke.as_ref().unwrap().until <= turn).cloned().collect();
    gone.sort();
    // the board's caches are cleared once, after both lists (code review E12)
    let changed = !gone.is_empty() || !thin.is_empty();
    for label in gone {
        b.board.hexes.get_mut(&label).unwrap().smoke = None;
        b.smoky.shift_remove(&label);
        b.log(format!("  [End] The smoke at {} clears.", label));
    }
    for label in thin {
        if let Some(s) = b.board.hexes.get_mut(&label).unwrap().smoke.as_mut() {
            s.density = LIGHT.to_string();
            s.thin_at = 0;
        }
        b.log(format!("  [End] The heavy smoke at {} thins to light.", label));
    }
    if changed {
        b.board_changed();
    }
}

/// (range, is_bloodhound) of a probe by its name (upper case, no spaces), None for anything else.
pub fn probe_of(n: &str) -> Option<(i64, bool)> {
    PROBE_RANGES.iter().find(|(key, _)| n.contains(key)).map(|(key, rng)| (*rng, *key == "BLOODHOUND"))
}

/// (range, is_bloodhound) of the 'Mech's working active probe, or None.
pub fn probe(mech: &Mech) -> Option<(i64, bool)> {
    let dead = crate::electronics::dead(mech);   // destroyed, or switched off (Core p.180: a deactivated probe has no effect)
    let mut best: Option<(i64, bool)> = None;
    for slots in mech.crits.values() {
        for s in slots {
            let crate::equipment::Slot::Item(id) = s else { continue };
            if dead.contains(id) || mech.items[*id].category.as_deref() == Some("ammo") {
                continue;
            }
            if let Some((rng, bloodhound)) = mech.items[*id].facts().probe {
                if best.is_none_or(|b| rng > b.0) {
                    best = Some((rng, bloodhound));
                }
            }
        }
    }
    best
}

/// The probe sees nothing (Core p.197): it or its target is within a hostile ECM field, a Bloodhound's only within an Angel one.
fn jammed(b: &Battle, attacker: UnitId, target: UnitId, bloodhound: bool) -> bool {
    use crate::electronics as el;
    if el::as_if_jammed(&b.units[attacker]) {
        return true;
    }
    if !bloodhound && [attacker, target].iter().any(|&u| el::ecm_pod_hostile_to(b, attacker, u) || crate::chaff::unit_in_cloud(b, u)) {
        return true;
    }
    [attacker, target].iter().any(|&u| el::in_field_hostile_to(b, attacker, u, bloodhound))
}

/// The smoke to-hit points the attacker's probe ignores on this line.
pub fn probe_relief(b: &Battle, attacker: UnitId, target: UnitId, trace: &LOSTrace) -> i64 {
    if b.units[attacker].shutdown || !trace.result.los {
        return 0;
    }
    let Some((rng, bloodhound)) = probe(&b.units[attacker]) else { return 0 };
    if !trace.steps.iter().any(|s| s.smoke_contrib != 0) {
        return 0;
    }
    if jammed(b, attacker, target, bloodhound) {
        return 0;
    }
    trace.steps.iter().filter(|s| 0 < s.index && s.index <= rng).map(|s| s.smoke_contrib).sum()
}
