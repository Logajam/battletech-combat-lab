// BOMBAST LASER CHARGING (Core p.185; the owner, 2026-12-10: "bombast charge and capacitor are mode options too. Give an auto charge option that
// activates whenever you don't fire the weapon as well").
//
// THE RULE: instead of firing a bombast laser, a 'Mech may CHARGE it if it is uncharged. On any later turn it may fire the charged laser at any of
// its three Damage Values with NO extra laser Target Number modifier (an uncharged one takes +0 / +1 / +2 for 8 / 12 / 16); the charge then
// dissipates. A bombast laser may begin the game charged. A charged laser that takes a critical hit in a phase it was NOT fired explodes
// (component explosion, p.96: 2 per slot of the laser).
//
// HOW IT RUNS HERE (mirrors `capacitor.rs`): the person's choice is the weapon's Charge button (`UnitChoices::charge`, by name) or its Auto-charge
// button (`UnitChoices::auto_charge`: charge whenever the weapon is not fired and is not charged yet). `declare` runs once a unit's fire is
// committed, `end_phase` at the end of the Ranged Attack Phase. A charged laser fires only in its charged form (kinds "8c" / "12c" / "16c",
// `fire_modes::kind_options`). Charging costs no heat (the rule gives none). NOT BUILT: starting the game charged (no setting yet).
use crate::battle::{Battle, UnitId};
use crate::equipment::ItemId;

/// Is this item a bombast laser? By its name, so that asking never fills in the item's cached canonical name (the bridge's state
/// snapshots must stay as they were).
pub fn is_bombast_item(b: &Battle, u: UnitId, w: ItemId) -> bool {
    crate::weapon_profiles::name_is_bombast(&b.units[u].items[w].name)
}

pub fn charged(b: &Battle, u: UnitId, w: ItemId) -> bool {
    b.units[u].items[w].charged == Some(true)
}

/// A unit's bombast lasers (live weapons).
fn lasers(b: &Battle, u: UnitId) -> Vec<ItemId> {
    crate::damage_resolution::get_weapons(&b.units[u]).into_iter().filter(|&w| is_bombast_item(b, u, w)).collect()
}

/// Once per battle: set each bombast laser charged or not (a stub, `STUB_BOMBAST_START`; the book lets it begin charged).
pub fn attach(b: &mut Battle, u: UnitId) {
    for w in lasers(b, u) {
        let name = b.units[u].side_name.clone().unwrap_or_default();
        let wname = b.units[u].items[w].name.clone();
        let on = crate::stubs::stub_bombast_start(b, &name, &wname);
        b.units[u].items[w].charged = Some(on);
        b.units[u].items[w].firing = Some(false);
        b.units[u].items[w].charging = Some(false);
    }
}

/// After the unit's weapons are declared: a charged laser that fires uses its charge; an idle uncharged one may charge.
pub fn declare(b: &mut Battle, u: UnitId, firing_weapons: &[ItemId], can_act: bool) {
    for w in lasers(b, u) {
        let is_charged = charged(b, u, w);
        let fires = firing_weapons.contains(&w);
        b.units[u].items[w].firing = Some(is_charged && fires);
        b.units[u].items[w].charging = Some(false);
        if can_act && !is_charged && !fires {
            let name = b.units[u].side_name.clone().unwrap_or_default();
            let wname = b.units[u].items[w].name.clone();
            let want = b.player.unit(&name).is_some_and(|c| c.charge.contains(&wname) || c.auto_charge.contains(&wname));
            if want {
                b.units[u].items[w].charging = Some(true);
                b.log(format!("  {} charges the {} instead of firing it (p.185).", name, wname));
            }
        }
    }
}

/// End of the Ranged Attack Phase: the charges spent or stored.
pub fn end_phase(b: &mut Battle, u: UnitId) {
    for w in lasers(b, u) {
        let (firing, charging) = (b.units[u].items[w].firing == Some(true), b.units[u].items[w].charging == Some(true));
        if firing {
            b.units[u].items[w].charged = Some(false);
        } else if charging {
            b.units[u].items[w].charged = Some(true);
        }
        b.units[u].items[w].firing = Some(false);
        b.units[u].items[w].charging = Some(false);
    }
}

/// A critical hit to a bombast laser (p.185): a charged one that was not fired this phase explodes for 2 per slot of the laser (p.96).
pub fn crit_hit(b: &mut Battle, u: UnitId, location: &str, w: ItemId) {
    if !is_bombast_item(b, u, w) || !charged(b, u, w) {
        return;
    }
    if b.units[u].items[w].firing == Some(true) {
        let n = b.units[u].items[w].name.clone();
        b.log(format!("      The {} was declared firing this phase - its charge is spent, no explosion (p.185).", n));
        return;
    }
    b.units[u].items[w].charged = Some(false);
    let slots = b.units[u].items[w].slots_occupied.max(1);
    b.units[u].items[w].explosion_damage = 2 * slots;
    let n = b.units[u].items[w].name.clone();
    b.log(format!("      Charged bombast laser hit: the {} explodes (p.185).", n));
    crate::damage_resolution::apply_explosion(b, u, w, location);
}
