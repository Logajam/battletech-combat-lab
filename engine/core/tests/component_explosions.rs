//! Component explosions follow Core p.96: an explosive item that malfunctions or takes its first critical hit deals 2 damage per slot
//! it fills, in the location hit (not the older per-weapon numbers of Tactical Operations). Pins the three Gauss rifles the owner
//! asked about (Magshot 2 slots = 4, Silver Bullet 7 = 14, Improved Heavy 11 = 22), and that NO explosive non-ammo item in the
//! equipment table carries a per-weapon number of its own.
use btsim_core::equipment::{Equipment, EquipmentDb};

fn dmg(key: &str) -> i64 {
    let db = EquipmentDb::shared();
    let e = db.lookup_equipment(key).unwrap_or_else(|| panic!("{key} is not in the equipment table"));
    assert!(e.flag("explosive"), "{key} should be explosive");
    Equipment::simple(key, e.slots(), true, e.opt_i64("explosion_damage"), true).explosion_damage
}

#[test]
fn gauss_component_explosions_are_two_per_slot() {
    assert_eq!(dmg("ismagshotgr"), 4);
    assert_eq!(dmg("issbgr"), 14);
    assert_eq!(dmg("isimprovedheavygaussrifle"), 22);
}

#[test]
fn no_explosive_item_has_its_own_damage_number() {
    let db = EquipmentDb::shared();
    for (k, e) in db.entries.iter() {
        let ammo = e.category().map(|c| c.to_lowercase().contains("ammo")).unwrap_or(false) || k.ends_with("ammo");
        if ammo || !e.flag("explosive") { continue; }
        if let Some(n) = e.opt_i64("explosion_damage") {
            assert!(n == 2 * e.slots(), "{k}: explosion_damage {n} is not 2 x {} slots (Core p.96)", e.slots());
        }
    }
}

/// The owner, 2026-12-19: "Not explosive" (Magshot Gauss ammo). Like the other Gauss ammo, a critical hit to its slot destroys it quietly.
#[test]
fn magshot_gauss_ammo_is_not_explosive() {
    let db = EquipmentDb::shared();
    for k in ["ismagshotgrammo", "gaussrifle(magshot)ammo", "isgaussammo", "isimprovedheavygaussammo"] {
        let e = db.lookup_equipment(k).unwrap_or_else(|| panic!("{k} missing"));
        assert!(!e.flag("explosive"), "{k} must not explode");
    }
}
