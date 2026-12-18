//! Chain whip grapple (TO:AUE p.101; the owner's rules audit F-16, 2026-12-18).
//!
//! A chain whip arm hit that lands on a 'Mech's ARM, without destroying it, lets the whip's owner try a bonus attack in the same Physical
//! Attack Phase to entangle that arm. If it succeeds the two are grappled: neither unit may move from its hex the next turn, every attack
//! either makes on the other takes -2, and the whip's arm and the entangled arm cannot fire or strike. Each later turn the grapple roll
//! is made again (not the first to-hit roll); a miss frees the target. The whip or the entangled arm being destroyed also ends it.
//!
//! Own choices (flagged in the Change Record): the roll's target number is kept from the first roll (both units stand still, so little changes),
//! and the holder never chooses to release by spending MP - the grapple ends only by a failed roll or a destroyed limb (a person's release
//! button is a wish for later; BACKLOG).
use crate::battle::Battle;
use crate::equipment::ItemId;
use crate::fasthash::HashSet;
use crate::mech_state::Mech;

/// The to-hit modifier on every attack between the two grappled units (TO:AUE p.101).
pub const GRAPPLE_ATTACK_MODIFIER: i64 = -2;

#[derive(Clone, Debug, PartialEq)]
pub struct Grapple {
    pub partner: usize,
    /// True on the whip's owner, false on the entangled unit.
    pub holder: bool,
    pub whip_arm: String,
    pub held_arm: String,
    /// The target number of the grapple roll (kept from the first roll).
    pub tn: i64,
    /// The turn the grapple was made (its first maintenance roll is the next turn).
    pub made_turn: i64,
}

/// Weight class for the grapple modifier: Light 1, Medium 2, Heavy 3, Assault 4, Superheavy 5 (the ProtoMech class below Light is 0).
pub fn weight_class(mass: i64) -> i64 {
    match mass {
        m if m >= 105 => 5,
        m if m >= 80 => 4,
        m if m >= 60 => 3,
        m if m >= 40 => 2,
        m if m >= 20 => 1,
        _ => 0,
    }
}

/// The target number's change for the weights: -1 for each class the whip's owner outweighs its target, +1 for each class it is outweighed.
pub fn weight_modifier(attacker_mass: i64, defender_mass: i64) -> i64 {
    weight_class(defender_mass) - weight_class(attacker_mass)
}

/// Are `a` and `b` grappled to each other?
pub fn are_grappled(b: &Battle, a: usize, other: usize) -> bool {
    b.units[a].grapple.as_ref().is_some_and(|g| g.partner == other)
}

/// The to-hit modifier an attack from `attacker` on `target` takes for the grapple (TO:AUE p.101): -2 if they are grappled to each other.
pub fn attack_modifier(b: &Battle, attacker: usize, target: usize) -> i64 {
    if are_grappled(b, attacker, target) { GRAPPLE_ATTACK_MODIFIER } else { 0 }
}

/// The arm `attacker` cannot attack `target` with: the whip's own arm (the holder) or the entangled arm (the held unit), if they are grappled.
pub fn blocked_arm(b: &Battle, attacker: usize, target: usize) -> Option<String> {
    let g = b.units[attacker].grapple.as_ref().filter(|g| g.partner == target)?;
    Some(if g.holder { g.whip_arm.clone() } else { g.held_arm.clone() })
}

/// The weapons `attacker` cannot fire at `target` for the grapple: those mounted in the blocked arm.
pub fn blocked_weapon_ids(b: &Battle, attacker: usize, target: usize) -> HashSet<ItemId> {
    let Some(arm) = blocked_arm(b, attacker, target) else { return HashSet::default() };
    let locs = crate::attack_resolution::weapon_locations(&b.units[attacker]);
    crate::damage_resolution::get_weapons(&b.units[attacker]).into_iter().filter(|w| locs.get(w).is_some_and(|l| l.iter().any(|x| *x == arm))).collect()
}

/// End the grapple on both units.
pub fn end(b: &mut Battle, u: usize, why: &str) {
    let Some(g) = b.units[u].grapple.take() else { return };
    if b.units[g.partner].grapple.as_ref().is_some_and(|p| p.partner == u) {
        b.units[g.partner].grapple = None;
    }
    let (a, p) = (b.units[u].side_name.clone().unwrap_or_default(), b.units[g.partner].side_name.clone().unwrap_or_default());
    b.log(format!("    The chain whip grapple between {} and {} ends: {} (TO:AUE p.101).", a, p, why));
}

fn limb_gone(m: &Mech, arm: &str) -> bool {
    m.locations.get(arm).is_none_or(|l| l.destroyed)
}

/// Does anything end this grapple on its own (the whip's arm or the entangled arm destroyed, a unit destroyed)? Called at the start of
/// each unit's movement and of the Physical Attack Phase.
pub fn check_broken(b: &mut Battle, u: usize) {
    let Some(g) = b.units[u].grapple.clone() else { return };
    let (holder, held) = if g.holder { (u, g.partner) } else { (g.partner, u) };
    let (whip_arm, held_arm) = (g.whip_arm.clone(), g.held_arm.clone());
    if b.is_destroyed(holder) || b.is_destroyed(held) {
        end(b, u, "a unit is destroyed");
    } else if limb_gone(&b.units[holder], &whip_arm) {
        end(b, u, "the whip's arm is destroyed");
    } else if limb_gone(&b.units[held], &held_arm) {
        end(b, u, "the entangled arm is destroyed");
    }
}

/// The bonus attack after a whip hit on `target`'s arm `held_arm`: roll for the grapple at `base_tn` (the whip attack's number, less the
/// weight modifier and the Triple-Strength Myomer rule, p.101). Returns true if the two are now grappled.
pub fn try_grapple(b: &mut Battle, attacker: usize, target: usize, whip_arm: &str, held_arm: &str, base_tn: i64) -> bool {
    if b.units[attacker].grapple.is_some() || b.units[target].grapple.is_some() {
        return false;
    }
    let tn = base_tn + weight_modifier(b.units[attacker].mass.unwrap_or(0), b.units[target].mass.unwrap_or(0));
    let roll = b.roll_2d6();
    let ok = roll >= tn;
    let (an, tname) = (b.units[attacker].side_name.clone().unwrap_or_default(), b.units[target].side_name.clone().unwrap_or_default());
    b.log(format!("    Chain whip grapple attack on the {}: needs {}, rolled {} -> {} (TO:AUE p.101).", held_arm, tn, roll, if ok { "grappled" } else { "miss" }));
    if ok {
        let turn = b.units[attacker].turn_number;
        b.units[attacker].grapple = Some(Grapple { partner: target, holder: true, whip_arm: whip_arm.to_string(), held_arm: held_arm.to_string(), tn, made_turn: turn });
        b.units[target].grapple = Some(Grapple { partner: attacker, holder: false, whip_arm: whip_arm.to_string(), held_arm: held_arm.to_string(), tn, made_turn: turn });
        b.log(format!("    {} and {} are grappled: neither may move from its hex next turn, attacks between them take {}.", an, tname, GRAPPLE_ATTACK_MODIFIER));
    }
    ok
}

/// Start of the Physical Attack Phase for unit `u`: a holder whose grapple was made on an earlier turn rolls to keep it.
pub fn maintain(b: &mut Battle, u: usize) {
    check_broken(b, u);
    let Some(g) = b.units[u].grapple.clone() else { return };
    if !g.holder || g.made_turn >= b.units[u].turn_number {
        return;
    }
    let roll = b.roll_2d6();
    let ok = roll >= g.tn;
    b.log(format!("    Chain whip grapple roll to keep hold: needs {}, rolled {} -> {} (TO:AUE p.101).", g.tn, roll, if ok { "holds" } else { "the target is freed" }));
    if !ok {
        end(b, u, "the grapple roll failed");
    }
}
