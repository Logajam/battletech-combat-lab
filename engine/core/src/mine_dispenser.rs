// Vehicular mine dispenser (TO:AUE pp.136-137; Daniel, 2026-12-10: "All of those need to be built"). A ground unit lays a minefield in its
// own hex at the start or end of its Movement Phase; a dispenser holds 2 shots and every shot is worth 10 damage whatever the mine type
// (two of the 5-point damage groupings of the Core minefield, p.156). It has no ammunition to explode and makes no heat.
// Only the Core (conventional) minefield exists in the engine, so only that kind is laid. The other kinds (command-detonated, vibrabomb,
// active; TO:AR general rules, on hold since 2026-12-02) wait in the backlog; `MINE_KIND` is where a choice of kind will go.
use crate::battle::{Battle, UnitId};
use crate::equipment::ItemId;

pub const SHOTS_PER_DISPENSER: usize = 2;
/// Damage groupings (5 points each) one shot lays: 10 damage (TO:AUE p.137).
pub const GROUPS_PER_SHOT: i64 = 2;
pub const MINE_KIND: &str = "conventional";

pub fn is_dispenser(b: &Battle, u: UnitId, id: ItemId) -> bool {
    let it = &b.units[u].items[id];
    it.category.as_deref() != Some("ammo") && crate::equipment_systems::norm(it.canonical.as_deref().unwrap_or(&it.name)).contains("MINEDISPENSER")
}

/// The unit's working dispensers that still hold a shot.
pub fn ready(b: &Battle, u: UnitId) -> Vec<ItemId> {
    let dead = crate::electronics::dead(&b.units[u]);
    let mut out: Vec<ItemId> = Vec::new();
    for slots in b.units[u].crits.values() {
        for s in slots {
            let crate::equipment::Slot::Item(id) = s else { continue };
            if !dead.contains(id) && is_dispenser(b, u, *id) && !out.contains(id) && b.chaff.spent.iter().filter(|x| **x == (u, *id)).count() < SHOTS_PER_DISPENSER {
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
    b.log(format!("  [MINES] {} lays a {} minefield shot in {} from its mine dispenser (TO:AUE p.137: 10 damage a shot).", name, MINE_KIND, label));
    crate::hex_munitions::lay_minefield(b, label, &owner, GROUPS_PER_SHOT);
    b.ev("MINE_LAID").unit(u).emit(b);
}
