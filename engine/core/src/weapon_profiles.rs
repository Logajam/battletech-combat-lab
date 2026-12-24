// Translated from INTEGRATION__weapon_profiles.py (session 22): weapons whose damage / Cluster column / heat is not
// one fixed number in equipment.json.
use crate::battle::{Battle, UnitId};
use crate::equipment::{ItemId, Slot};
use crate::weapon_rules::{canon, canonical_name};

pub const HEAVY_GAUSS_DAMAGE: [(&str, i64); 3] = [("short", 25), ("medium", 20), ("long", 10)];
pub const HAG_GROUPING: i64 = 5;
pub const MGA_CLUSTER: i64 = 2;
pub const MGA_MAX_GUNS: usize = 4;
pub const RIFLE_VS_MECH: i64 = -3;
pub const ARROW_DAMAGE: i64 = 20;
pub const ARROW_SPLASH: i64 = 10;
pub const ARROW_TN: i64 = 4;
pub const HOMING_AE: i64 = 5;
pub const HOMING_TN: i64 = 4;
pub const HOMING_REACH: i64 = 17;
pub const ARROW_RANGE: (i64, i64) = (7, 17);
pub const AREA_GROUPING: i64 = 5;
pub const OUTSIDE_HEAT_CAP: i64 = 15;

/// {bracket: damage} for a variable-damage weapon.
pub fn variable_damage(b: &mut Battle, u: UnitId, w: ItemId) -> Option<[(&'static str, i64); 3]> {
    let f = canon(b, u, w);
    if f.heavy_gauss {
        return Some(HEAVY_GAUSS_DAMAGE);
    }
    f.variable.map(|i| VARIABLE_DAMAGE[i].1)
}

/// The row of `VARIABLE_DAMAGE` a canonical name belongs to.
pub fn variable_of(n: &str) -> Option<usize> {
    VARIABLE_DAMAGE.iter().position(|(frag, _)| n.contains(frag))
}

const VARIABLE_DAMAGE: [(&str, [(&str, i64); 3]); 4] = [
    ("SMALLVSP", [("short", 5), ("medium", 4), ("long", 3)]),
    ("MEDIUMVSP", [("short", 9), ("medium", 7), ("long", 5)]),
    ("LARGEVSP", [("short", 11), ("medium", 9), ("long", 7)]),
    ("SNPPC", [("short", 10), ("medium", 8), ("long", 5)]),
];

/// Bombast laser: kind -> (damage, TN, heat).
/// A CHARGED laser's kind carries a "c" ("8c"): same damage and heat, but no extra to-hit number (Core p.185).
pub fn bombast(kind: &str) -> (i64, i64, i64) {
    let charged = kind.ends_with('c');
    let (d, tn, h) = match kind.trim_end_matches('c') {
        "8" => (8, 0, 6),
        "12" => (12, 1, 9),
        "16" => (16, 2, 12),
        other => panic!("KeyError: {}", other),
    };
    (d, if charged { 0 } else { tn }, h)
}

pub const BOMBAST_KINDS: [&str; 3] = ["8", "12", "16"];
pub const BOMBAST_CHARGED_KINDS: [&str; 3] = ["8c", "12c", "16c"];

pub fn hag_cluster_by_bracket(bracket: &str) -> i64 {
    match bracket {
        "short" => 2,
        "medium" => 0,
        "long" => -2,
        other => panic!("KeyError: {}", other),
    }
}

pub fn mpod_column_by_bracket(bracket: &str) -> i64 {
    match bracket {
        "short" => 15,
        "medium" => 10,
        "long" => 5,
        other => panic!("KeyError: {}", other),
    }
}

pub fn is_heavy_gauss(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    canon(b, u, w).heavy_gauss
}

pub fn is_hag(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    canon(b, u, w).hag
}

/// The Silver Bullet Gauss Rifle (Core p.184, type C1/15, p.181): always a Cluster weapon of size 15 whose pellets strike one point at a time.
pub fn is_silver_bullet(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    canon(b, u, w).silver_bullet
}

/// The first run of digits in the canonical name.
pub fn hag_size(b: &mut Battle, u: UnitId, w: ItemId) -> i64 {
    let n = canonical_name(b, u, w);
    let digits: String = n.chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().expect("digits in a HAG name")
}

pub fn is_mpod(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    canon(b, u, w).mpod
}

pub fn is_infantry_pod(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    let n = canonical_name(b, u, w);
    n.contains("APOD") || n.contains("BPOD")
}

pub fn is_mga(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    canon(b, u, w).mga
}

/// Is this item name a bombast laser (when no `Battle` is at hand)?
pub fn name_is_bombast(name: &str) -> bool {
    name.to_uppercase().replace([' ', '-'], "").contains("BOMBAST")
}

pub fn is_bombast(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    canonical_name(b, u, w).contains("BOMBAST")
}

pub fn is_rifle(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    let n = canonical_name(b, u, w);
    n.ends_with("RIFLE") && !["GAUSS", "PLASMA"].iter().any(|k| n.contains(k))
}

/// "ARROWIV" / "SNIPER" / "THUMPER" for a weapon fired by the Arrow IV rules, else None.
pub fn artillery_kind(b: &mut Battle, u: UnitId, w: ItemId) -> Option<&'static str> {
    canon(b, u, w).artillery
}

/// `artillery_kind` from the canonical name. Besides the Arrow IV family: the Long Tom, the four cruise missiles and the battle armor tube gun
/// (TO:AR pp.149-152; TO:AUE pp.96-97).
pub fn artillery_of(n: &str) -> Option<&'static str> {
    if n.contains("ARROWIV") {
        return Some("ARROWIV");
    }
    if n.contains("TUBEARTILLERY") && !n.ends_with("AMMO") {
        return Some("BATUBE");
    }
    [("SNIPER", "SNIPER"), ("SNIPER", "SNIPERARTILLERY"), ("THUMPER", "THUMPER"), ("THUMPER", "THUMPERARTILLERY"), ("LONGTOM", "LONGTOM"), ("LONGTOM", "LONGTOMARTILLERY"),
     ("CM50", "CRUISEMISSILE50"), ("CM70", "CRUISEMISSILE70"), ("CM90", "CRUISEMISSILE90"), ("CM120", "CRUISEMISSILE120")]
        .into_iter().find(|(_, end)| n.ends_with(end)).map(|(k, _)| k)
}

/// The artillery (damage, splash) read without changing the battle (the detail sheet's weapon list); None for any other weapon.
pub fn artillery_numbers(b: &Battle, u: UnitId, w: ItemId) -> Option<(i64, i64)> {
    let item = &b.units[u].items[w];
    let n: String = match &item.canonical {
        Some(c) => c.to_string(),
        None => crate::weapon_rules::norm(&b.db.lookup_equipment(&item.name).map(|e| e.canonical_name().to_string()).unwrap_or_else(|| item.name.clone())).to_string(),
    };
    artillery_of(&n).map(|k| scaled(b, u, w, k))
}

/// A cruise missile: a distant shot only, never a direct or close one (TO:AR p.153).
pub fn is_cruise(kind: &str) -> bool {
    kind.starts_with("CM")
}

/// What each artillery piece adds to the target number over the Arrow IV's: a cruise missile is rolled on the indirect artillery's +7 (TO:AR p.150).
pub fn artillery_extra_tn(kind: &str) -> i64 {
    if is_cruise(kind) { 3 } else { 0 }
}

/// Damage two, three... hexes from where the shell lands (TO:AR p.152).
pub fn far_rings(kind: &str) -> &'static [i64] {
    match kind {
        "LONGTOM" => &[5],
        "CM70" => &[20],
        "CM90" => &[40, 15],
        "CM120" => &[70, 45, 20],
        _ => &[],
    }
}

/// The farthest a distant shot of this piece goes. Only the battle armor tube gun's two mapsheets are within reach of a board (TO:AUE p.96).
pub fn distant_reach(kind: &str) -> i64 {
    if kind == "BATUBE" { 34 } else { crate::artillery::DISTANT_REACH }
}

/// The battle armor tube gun is fired by the squad: its damage for each suit firing (TO:AUE p.96).
fn scaled(b: &Battle, u: UnitId, w: ItemId, kind: &str) -> (i64, i64) {
    let (damage, splash) = artillery_profile(kind);
    let guns = if kind == "BATUBE" { crate::infantry_fire::gun(&b.units[u], w).map_or(1, |g| crate::infantry::firing(&b.units[u], g)) } else { 1 };
    (damage * guns, splash * guns)
}

pub fn is_arrow(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    artillery_kind(b, u, w).is_some()
}

fn artillery_profile(kind: &str) -> (i64, i64) {
    match kind {
        "ARROWIV" => (ARROW_DAMAGE, ARROW_SPLASH),
        "SNIPER" => (20, 10),
        "THUMPER" => (15, 5),
        "LONGTOM" => (25, 15),
        "CM50" => (50, 25),
        "CM70" => (70, 45),
        "CM90" => (90, 65),
        "CM120" => (120, 95),
        "BATUBE" => (3, 1),
        other => panic!("KeyError: {}", other),
    }
}

pub fn arrow_damage(b: &mut Battle, u: UnitId, w: ItemId) -> i64 {
    let kind = artillery_kind(b, u, w).expect("an arrow weapon");
    scaled(b, u, w, kind).0
}

/// A round that homes on a TAG-designated target: Arrow IV homing (Core p.190) and Copperhead shells (TO:AUE p.167: "function as Arrow IV homing missiles",
/// the direct-fire damage from the piece that fires them). Not a Narc pod's "homing".
pub fn is_homing_round(m: &str) -> bool {
    m == "homing" || m == "copperhead"
}

pub fn homing_damage(b: &mut Battle, u: UnitId, w: ItemId) -> i64 {
    match artillery_kind(b, u, w).expect("an arrow weapon") {
        "ARROWIV" => 20,
        "SNIPER" => 10,
        _ => 5,
    }
}

pub fn is_art_cannon(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    let n = canonical_name(b, u, w);
    n.ends_with("CANNON") && ["THUMPER", "SNIPER", "LONGTOM"].iter().any(|k| n.contains(k))
}

/// Damage to the hexes next to where an area-effect shell lands.
pub fn splash(b: &mut Battle, u: UnitId, w: ItemId) -> i64 {
    if let Some(k) = artillery_kind(b, u, w) {
        return scaled(b, u, w, k).1;
    }
    if canonical_name(b, u, w).contains("LONGTOMCANNON") {
        10
    } else {
        0
    }
}

/// Heat a hit puts on the target (outside heat), or 0. `roll_d6(n)` rolls nD6.
pub fn target_heat(b: &mut Battle, u: UnitId, w: ItemId, roll_d6: &mut dyn FnMut(&mut Battle, i64) -> i64) -> i64 {
    let n = canonical_name(b, u, w);
    if n.contains("FLAMER") {
        return if n.contains("ERFLAMER") { 1 } else { b.units[u].items[w].damage_per_shot.unwrap_or(0) };
    }
    if n.contains("PLASMACANNON") {
        return roll_d6(b, 2);
    }
    if n.contains("PLASMARIFLE") {
        if n.contains("HEAVY") {
            return roll_d6(b, 2);
        }
        if n.contains("LIGHT") {
            return crate::pyfmt::py_floordiv(roll_d6(b, 1) + 1, 2);
        }
        return roll_d6(b, 1);
    }
    0
}

/// Average heat a hit puts on the target.
pub fn expected_target_heat(b: &mut Battle, u: UnitId, w: ItemId) -> f64 {
    let n = canonical_name(b, u, w);
    if n.contains("FLAMER") {
        return if n.contains("ERFLAMER") { 1.0 } else { b.units[u].items[w].damage_per_shot.unwrap_or(0) as f64 };
    }
    if n.contains("PLASMACANNON") || (n.contains("PLASMARIFLE") && n.contains("HEAVY")) {
        return 7.0;
    }
    if n.contains("PLASMARIFLE") {
        return if n.contains("LIGHT") { 2.0 } else { 3.5 };
    }
    0.0
}

pub fn heat_causing(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    expected_target_heat(b, u, w) > 0.0
}

/// The live machine guns `array` fires.
pub fn mga_guns(b: &Battle, u: UnitId, array: ItemId) -> Vec<ItemId> {
    let live = crate::damage_resolution::get_weapons(&b.units[u]);
    b.units[u].items[array].mga_guns.clone().unwrap_or_default().into_iter().filter(|g| live.contains(g)).collect()
}

/// Once per battle: each machine gun array takes up to 4 machine guns of its type in its own location.
pub fn link_arrays(b: &mut Battle, u: UnitId) {
    let mut seen: Vec<ItemId> = Vec::new();
    let locs: Vec<String> = b.units[u].crits.keys().cloned().collect();
    for loc in locs {
        let mut arrays: Vec<ItemId> = Vec::new();
        let mut guns: Vec<ItemId> = Vec::new();
        for s in b.units[u].crits[&loc].clone() {
            let id = match s {
                Slot::Item(id) => id,
                _ => continue,
            };
            if b.units[u].items[id].category.as_deref() != Some("weapon") || seen.contains(&id) {
                continue;
            }
            seen.push(id);
            if is_mga(b, u, id) {
                arrays.push(id);
            } else {
                let n = canonical_name(b, u, id);
                if n.contains("MACHINEGUN") || n.ends_with("MG") {
                    guns.push(id);
                }
            }
        }
        for a in arrays {
            let an = canonical_name(b, u, a);
            let kind = if an.contains("LIGHT") || an.contains("LMGA") {
                "LIGHT"
            } else if an.contains("HEAVY") || an.contains("HMGA") {
                "HEAVY"
            } else {
                ""
            };
            let mut mine: Vec<ItemId> = Vec::new();
            for g in &guns {
                let gn = canonical_name(b, u, *g);
                if gn.contains(kind) && !(kind.is_empty() && (gn.contains("LIGHT") || gn.contains("HEAVY"))) {
                    mine.push(*g);
                }
            }
            mine.truncate(MGA_MAX_GUNS);
            b.units[u].items[a].mga_guns = Some(mine.clone());
            guns.retain(|g| !mine.contains(g));
        }
    }
}

/// Machine guns fired by a live array (they can't fire on their own).
pub fn array_gun_ids(b: &mut Battle, u: UnitId) -> Vec<ItemId> {
    let mut out: Vec<ItemId> = Vec::new();
    for w in crate::damage_resolution::get_weapons(&b.units[u]) {
        if is_mga(b, u, w) {
            for g in b.units[u].items[w].mga_guns.clone().unwrap_or_default() {
                if !out.contains(&g) {
                    out.push(g);
                }
            }
        }
    }
    out
}
