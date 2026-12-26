//! What the pages show of a unit that is not a plain 'Mech: its kind and its present state, in words and numbers the page can draw without knowing a
//! rule. Both answers are None for a 'Mech, so that a battle of 'Mechs sends and records exactly what it always did (G7).
use crate::battle::{Battle, UnitId};
use crate::mech_state::Mech;
use crate::unit_kind::{type_word, UnitKind};
use serde_json::{json, Value};

/// What never changes: {"type": its type's word, "family": "vehicle" / "infantry" / "armor" / "proto" / "mech", and what the page needs to name and
/// size it}. "large" fills its hex as a 'Mech does.
pub fn fixed(m: &Mech) -> Option<Value> {
    let kind = type_word(m)?;
    let family = match m.kind() {
        UnitKind::BattleMech => "mech",
        UnitKind::Vehicle => "vehicle",
        UnitKind::Infantry => if m.is_suits() { "armor" } else { "infantry" },
        UnitKind::Proto => "proto",
    };
    let mut out = json!({"type": kind, "family": family});
    if let Some(v) = m.vehicle() {
        out["tons"] = json!(v.tons);
        for (key, on) in [("large", v.large), ("support", v.support), ("trailer", v.trailer), ("pulls", v.tow.pulls)] {
            if on {
                out[key] = json!(true);
            }
        }
        if v.troop_space > 0.0 {
            out["troops"] = json!(v.troop_space);
        }
    }
    if let Some(d) = m.infantry() {
        out["strength"] = json!(d.strength);
        out["anti_mech"] = json!(if d.anti_mech { Some(crate::infantry::anti_mech_skill(m)) } else { None });
        if let Some(mv) = d.mechanized {
            out["motive"] = json!(mv.name());
        }
    }
    if let Some(p) = m.proto() {
        out["quad"] = json!(p.quad);
    }
    Some(out)
}

/// Levels above the surface of its hex (below it: negative) for a unit that is not on the ground; None on it.
fn level(b: &Battle, m: &Mech) -> Option<i64> {
    let ground = || m.hex.as_ref().and_then(|h| b.board.hexes.get(h)).map_or(0, |h| h.surface_level.unwrap_or(h.level));
    if let Some(at) = m.airborne() {
        return Some((at - ground()).max(0));
    }
    let depth = m.vehicle().and_then(|v| v.dive).map(|d| d.at).or_else(|| m.infantry()?.craft?.depth())?;
    (depth > 0).then_some(-depth)
}

/// What changes in play. The words in "tags" go on the map beside the unit, those in "hurt" on its Armor tab.
pub fn state(b: &Battle, u: UnitId) -> Option<Value> {
    let m = &b.units[u];
    type_word(m)?;
    let mut out = json!({});
    let mut tags: Vec<String> = Vec::new();
    let mut hurt: Vec<String> = Vec::new();
    if let Some(l) = level(b, m) {
        out["level"] = json!(l);
    }
    if m.indoors && crate::hybrid_buildings::climbs(m) && m.hex.as_deref().is_some_and(crate::hex_geometry::is_inside_label) {
        out["floor"] = json!(m.floor);
    }
    if let Some(v) = m.vehicle() {
        let turn = m.turn_number;
        if v.crew_killed {
            tags.push("CREW KILLED".into());
        } else if crate::mech_state::is_immobile(m) && !v.trailer {
            tags.push("IMMOBILE".into());
        }
        if v.stunned(turn) && !v.crew_killed {
            tags.push("STUNNED".into());
        }
        out["mp"] = json!(v.cruise_mp);
        for (on, word) in [
            (v.motive_gone, "Motive system destroyed"),
            (v.motive_heavy, "Motive system: heavy damage (+3)"),
            (v.motive_moderate, "Motive system: moderate damage (+2)"),
            (v.motive_minor, "Motive system: minor damage (+1)"),
            (v.engine_hit, "Engine hit"),
            (v.crew_killed, "Crew killed"),
            (v.driver_hit, if v.motive.rotor() { "Pilot hit (+2)" } else { "Driver hit (+2)" }),
            (v.commander_hit, "Commander hit (+1)"),
            (v.flight.is_some_and(|f| f.co_pilot_hit), "Co-pilot hit (+1 to hit)"),
            (v.flight.is_some_and(|f| f.stabilizer_hit), "Flight stabilizer hit (+3)"),
        ] {
            if on {
                hurt.push(word.to_string());
            }
        }
        if v.sensor_hits > 0 {
            hurt.push(format!("Sensors hit (+{} to hit)", v.sensor_hits));
        }
        hurt.extend(v.stabilizers.iter().map(|l| format!("{} stabilizer hit", l)));
        hurt.extend(v.malfunctions.iter().map(|w| format!("{} jammed", m.items[*w].name)));
        if !v.turrets.is_empty() {
            out["turrets"] = json!(v.turrets.iter().map(|t| json!([t.location, t.pointing, if t.locked { "locked" } else if t.jammed { "jammed" } else { "" }])).collect::<Vec<_>>());
            hurt.extend(v.turrets.iter().filter(|t| t.locked || t.jammed).map(|t| format!("{} {}", t.location, if t.locked { "locked" } else { "jammed" })));
        }
        if let Some(t) = v.tow.tractor {
            out["host"] = json!([t, "towed"]);
        }
    }
    if let Some(d) = m.infantry() {
        out["men"] = json!(crate::infantry::alive(m));
        // infantry has no facing (TW p.214) unless it serves field guns or an artillery piece, which point one way (TO:AUE p.123): only then does its base show a front
        if crate::infantry::serves_pieces(m) {
            out["faces"] = json!(true);
            if let Some(f) = d.gun_facing.and_then(|f| crate::hex_geometry::facing_to_compass(f).ok()) {
                out["gun_facing"] = json!(f);
            }
        }
        if let Some((host, _)) = d.swarming {
            out["host"] = json!([host, "swarm"]);
        }
    }
    // (infantry, and a ProtoMech clamped on)
    if let Some(a) = crate::carriers::of(m) {
        out["host"] = json!([a.carrier, if a.outside { "rides" } else { "inside" }]);
    }
    if m.proto().is_some() {
        if crate::mech_state::is_immobile(m) {
            tags.push("IMMOBILE".into());
        }
        out["point"] = json!(m.proto().unwrap().point);
    }
    if let Some(s) = &m.shift {
        out["form"] = json!(match s.form {
            crate::convert::Form::Mech => "'Mech",
            crate::convert::Form::Vehicle => "Vehicle",
            crate::convert::Form::Air => "AirMech",
        });
        if s.gunner_hits > 0 {
            out["gunner_hits"] = json!(s.gunner_hits);
        }
    }
    if !tags.is_empty() {
        out["tags"] = json!(tags);
    }
    if !hurt.is_empty() {
        out["hurt"] = json!(hurt);
    }
    Some(out)
}
