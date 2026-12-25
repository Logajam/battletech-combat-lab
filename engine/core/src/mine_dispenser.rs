// Vehicular mine dispenser (TO:AUE pp.136-137; the owner, 2026-12-10: "All of those need to be built"). A ground unit lays a minefield in its
// own hex at the start or end of its Movement Phase; a dispenser holds 2 shots and every shot is worth 10 damage whatever the mine type
// (two of the 5-point damage groupings of the Core minefield, p.156). It has no ammunition to explode and makes no heat.
// The kind of mine is chosen before play, one for a dispenser's two shots (TO:AUE p.137), and kept as the item's `munition`: conventional,
// command-detonated, active, or a vibrabomb set for a mass ("vibrabomb_50"). How each goes off: hex_munitions.rs. Battle armor: each trooper's
// dispenser is its own, so each may carry a different kind. Not built: EMP mines (TO:AUE p.177).
use crate::battle::{Battle, UnitId};
use crate::equipment::ItemId;

pub const SHOTS_PER_DISPENSER: usize = 2;
/// Damage groupings (5 points each) one shot lays: 10 damage (TO:AUE p.137).
pub const GROUPS_PER_SHOT: i64 = 2;
pub const CONVENTIONAL: &str = "conventional";
/// What a dispenser may be loaded with.
pub const MINE_KINDS: [&str; 12] = ["conventional", "command", "active", "vibrabomb_20", "vibrabomb_30", "vibrabomb_40", "vibrabomb_50", "vibrabomb_60", "vibrabomb_70", "vibrabomb_80", "vibrabomb_90", "vibrabomb_100"];

pub fn loaded(b: &Battle, u: UnitId, id: ItemId) -> &str {
    b.units[u].items[id].munition.as_deref().filter(|m| MINE_KINDS.contains(m)).unwrap_or(CONVENTIONAL)
}

/// "vibrabomb, set for 50 tons" and the like, for the log and the page.
pub fn words(kind: &str) -> String {
    match kind.strip_prefix("vibrabomb_") {
        Some(t) => format!("vibrabomb ({} t)", t),
        None if kind == "command" => "command-detonated".to_string(),
        None => kind.to_string(),
    }
}

pub fn is_dispenser(b: &Battle, u: UnitId, id: ItemId) -> bool {
    let it = &b.units[u].items[id];
    it.category.as_deref() != Some("ammo") && crate::equipment_systems::norm(it.canonical.as_deref().unwrap_or(&it.name)).contains("MINEDISPENSER")
}

/// The unit's working dispensers that still hold a shot.
pub fn ready(b: &Battle, u: UnitId) -> Vec<ItemId> {
    let m = &b.units[u];
    // battle armor lays only on a turn it jumped or flew, and one trooper a turn (TO:AUE p.137)
    if m.infantry().is_some() && !(m.move_mode == "Jump" && m.mp_spent > 0 || m.airborne().is_some()) {
        return Vec::new();
    }
    let dead = crate::electronics::dead(m);
    let mut out: Vec<ItemId> = Vec::new();
    for slots in b.units[u].crits.values() {
        for s in slots {
            let crate::equipment::Slot::Item(id) = s else { continue };
            // a suit's dispenser goes with its trooper
            let carried = m.infantry().is_none_or(|d| d.tools.iter().any(|t| t.item == *id && (t.carriers.is_empty() || t.carriers.iter().any(|x| crate::infantry::suit_alive(m, *x)))));
            if carried && !dead.contains(id) && is_dispenser(b, u, *id) && !out.contains(id) && b.chaff.spent.iter().filter(|x| **x == (u, *id)).count() < SHOTS_PER_DISPENSER {
                out.push(*id);
            }
        }
    }
    out
}

/// Lay one shot from dispenser `id` in `label` (the unit's start or end hex of this move; TO:AUE p.137).
pub fn lay(b: &mut Battle, u: UnitId, id: ItemId, label: &str) {
    b.chaff.spent.push((u, id));
    let name = b.units[u].side_name.clone().unwrap_or_default();
    let owner = b.units[u].team.clone().unwrap_or_default();
    let kind = loaded(b, u, id).to_string();
    b.log(format!("  [MINES] {} lays a {} minefield shot in {} from its mine dispenser (TO:AUE p.137: 10 damage a shot).", name, words(&kind), label));
    // a command-detonated field arms over the rest of this turn and the whole of the next (TO:AR p.177)
    let armed = b.units[u].turn_number + 2;
    crate::hex_munitions::lay_field(b, label, &owner, GROUPS_PER_SHOT, &kind, armed);
    b.ev("MINE_LAID").unit(u).emit(b);
}
