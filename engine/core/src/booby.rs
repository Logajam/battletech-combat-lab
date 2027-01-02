// Booby trap (TO:AUE p.109; the owner, 2026-12-10: "All of those need to be built"). A one-shot device, set off in the Ranged or Physical Attack
// Phase: the unit is destroyed completely, and the blast is area-effect damage like an artillery burst: the unit's Engine Rating in its own
// hex, half of it (rounded up) 1 hex away, a quarter 2 away, an eighth 3 away, nothing past that. Friends are hurt like foes.
// Not built: the fire the blast starts; the pilot's ejection try at +4 (backlog); the Rating of a unit with no engine (cruise MP x tonnage).
use crate::attack_resolution as ar;
use crate::battle::{Battle, UnitId};
use crate::{hex_geometry, los};

/// The unit's Engine Rating: the number in its engine line ("300 XL Engine(IS)" -> 300); walk MP x tonnage when it has none.
pub fn engine_rating(b: &Battle, u: UnitId) -> i64 {
    let m = &b.units[u];
    let digits: String = m.engine_desc.as_deref().unwrap_or("").trim().chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<i64>().unwrap_or_else(|_| (m.base_walk_mp * m.mass.unwrap_or(0)).min(500))
}

pub fn has_trap(b: &Battle, u: UnitId) -> bool {
    let dead = crate::electronics::dead(&b.units[u]);
    b.units[u].crits.values().flatten().any(|s| {
        let crate::equipment::Slot::Item(id) = s else { return false };
        let it = &b.units[u].items[*id];
        !dead.contains(id) && it.category.as_deref() != Some("ammo") && crate::equipment_systems::norm(&it.name).contains("BOOBYTRAP")
    })
}

/// Set the trap off.
pub fn detonate(b: &mut Battle, u: UnitId) {
    let Some(label) = b.units[u].hex.clone() else { return };
    let centre = hex_geometry::parse_hex_label(&label).unwrap();
    let rating = engine_rating(b, u);
    let name = b.units[u].side_name.clone().unwrap_or_default();
    b.log(format!("  [BOOBY TRAP] {} sets off its booby trap in {}: destroyed completely; blast {} (Engine Rating) in its hex (TO:AUE p.109).", name, label, rating));
    let base = b.units[u].height().rides.base(&b.board.hexes[&label]);
    b.units[u].destroyed = true;
    b.units[u].cause_of_death = Some("Booby trap".into());
    b.ev("BOOBY_TRAP").unit(u).n(rating).emit(b);
    b.ev("BLAST").unit(u).sub("big").what(&label).n(3).emit(b); // the explosion graphic: one blast out to the damage radius (3 hexes)
    for o in 0..b.units.len() {
        if o == u || b.is_destroyed(o) || crate::carriers::aboard(b, o) {
            continue;
        }
        let Some(h) = b.units[o].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok()) else { continue };
        let d = los::hex_distance(centre, h);
        if d > 3 {
            continue;
        }
        let Some(cover) = crate::artillery::blast_hits(b, centre, base, o) else { continue }; // (Core p.181)
        let dmg = (rating as f64 / f64::from(1 << d)).ceil() as i64;
        let facing = hex_geometry::compass_to_facing(&b.units[o].facing).unwrap();
        let side = ar::attack_side_on(b, o, centre, h, facing, ar::standing(), ar::standing());
        let oname = b.units[o].side_name.clone().unwrap_or_default();
        let oh = b.units[o].hex.clone().unwrap_or_default();
        b.log(format!("      {} in {} is at radius {} from the blast in {} ({}): {} area-effect damage.", oname, oh, d, label, ["the same hex, full damage", "adjacent, half", "two hexes, a quarter", "three hexes, an eighth"][d as usize], dmg));
        ar::resolve_area(b, o, dmg, side, cover);
    }
}

/// Bots arm the trap (it goes off after the phase's attacks, `fire_armed`) when the unit is finished: the front armour of its centre torso is gone and an enemy stands within 3 hexes, so
/// the blast reaches it. Bot setup, not a rule choice.
pub fn bot_launch(b: &mut Battle) {
    for u in 0..b.units.len() {
        if b.is_destroyed(u) || b.units[u].hex.is_none() || b.units[u].shutdown || !has_trap(b, u) {
            continue;
        }
        let open = |l: &str| b.units[u].locations.get(l).is_some_and(|x| x.armor.f() <= 0.0);
        let finished = if b.units[u].vehicle().is_some() { b.units[u].locations.keys().any(|l| open(l)) } else { open(if b.units[u].proto().is_some() { crate::proto::TORSO } else { "Center Torso" }) };
        if !finished {
            continue;
        }
        if crate::forces::enemies_of(b, u).into_iter().any(|e| !b.is_destroyed(e) && b.units[e].hex.is_some() && crate::forces::distance(b, u, e).is_some_and(|d| d <= 3)) {
            arm(b, u, true);
        }
    }
}

/// The booby trap box of a person's declaration / physical question: None without a working trap.
pub fn box_json(b: &Battle, u: UnitId) -> Option<serde_json::Value> {
    if !has_trap(b, u) || b.units[u].hex.is_none() {
        return None;
    }
    let name = b.units[u].items.iter().find(|it| it.category.as_deref() != Some("ammo") && crate::equipment_systems::norm(&it.name).contains("BOOBYTRAP")).map(|it| it.name.clone()).unwrap_or_default();
    Some(serde_json::json!({"name": name, "rating": engine_rating(b, u), "armed": b.chaff.armed.contains(&u)}))
}

/// A person's answer: arm (true) or put away the trap for the end of this phase.
pub fn arm(b: &mut Battle, u: UnitId, on: bool) {
    b.chaff.armed.retain(|x| *x != u);
    if on && has_trap(b, u) {
        b.chaff.armed.push(u);
    }
}

/// After the phase's attacks are resolved (all attacks are simultaneous): every armed trap goes off.
pub fn fire_armed(b: &mut Battle) {
    let armed = std::mem::take(&mut b.chaff.armed);
    for u in armed {
        if !b.is_destroyed(u) && has_trap(b, u) {
            detonate(b, u);
        }
    }
}

/// A person's answer: arm or put away the trap only when the answer says so (a later answer that leaves the key out keeps it as it is).
pub fn arm_if_asked(b: &mut Battle, u: UnitId, answer: &serde_json::Value) {
    if let Some(on) = answer["booby"].as_bool() {
        arm(b, u, on);
    }
}
